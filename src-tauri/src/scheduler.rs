use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::models::SchedulerConfig;
use crate::ram_trim;
use crate::scheduler_win::{
    self, CpuTopology, IO_PRIORITY_NORMAL, IO_PRIORITY_VERY_LOW, PRIORITY_ABOVE_NORMAL,
    PRIORITY_BELOW_NORMAL, PRIORITY_NORMAL,
};
use crate::tweaks::hw_ops;

const CRITICAL_PROCS: &[&str] = &[
    "system",
    "registry",
    "memory compression",
    "smss",
    "csrss",
    "wininit",
    "services",
    "lsass",
    "lsaiso",
    "winlogon",
    "svchost",
    "dwm",
    "audiodg",
    "explorer",
    "sihost",
    "shellhost",
    "fontdrvhost",
    "shellexperiencehost",
    "startmenuexperiencehost",
    "textinputhost",
    "searchhost",
    "searchapp",
    "searchindexer",
    "runtimebroker",
    "msedgewebview2",
    "applicationframehost",
    "dllhost",
    "taskhostw",
    "conhost",
    "windowsterminal",
    "smartscreen",
    "chxsmartscreen",
    "lockapp",
    "dashost",
    "sppsvc",
    "wudfhost",
    "wmiprvse",
    "ctfmon",
    "unikeynt",
    "evkey",
    "evkey64",
    "msmpeng",
    "mpdefendercoreservice",
    "securityhealthservice",
    "lntram",
    "win-lean",
    "winlean",
];

const BROWSER_PROCS: &[&str] = &["chrome", "msedge", "brave", "firefox", "opera", "vivaldi", "arc"];

pub struct SchedulerState {
    pub config: Mutex<SchedulerConfig>,
    pub managed_pids: Mutex<HashSet<u32>>,
    pub prev_power_before_boost: Mutex<Option<String>>,
    pub topo: CpuTopology,
    enabled_flag: AtomicBool,
    pub stop_flag: AtomicBool,
    pub config_rev: AtomicU64,
}

impl SchedulerState {
    pub fn new() -> Arc<Self> {
        let topo = scheduler_win::detect_cpu_topology();
        let mut cfg = load_config();
        let init_en = cfg.enabled;
        cfg.hybrid_cpu_detected = topo.has_hybrid_cores;
        cfg.e_core_count = topo.e_core_count;
        cfg.throttled_count = 0;
        cfg.active_boost_app = None;
        Arc::new(Self {
            config: Mutex::new(cfg),
            managed_pids: Mutex::new(HashSet::new()),
            prev_power_before_boost: Mutex::new(None),
            topo,
            enabled_flag: AtomicBool::new(init_en),
            stop_flag: AtomicBool::new(false),
            config_rev: AtomicU64::new(0),
        })
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled_flag.load(Ordering::Relaxed)
    }

    pub fn get_config(&self) -> SchedulerConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn update_config(&self, mut cfg: SchedulerConfig) -> Result<SchedulerConfig, String> {
        cfg.whitelist = normalize_name_list(cfg.whitelist);
        cfg.boost_apps = normalize_name_list(cfg.boost_apps);
        cfg.hybrid_cpu_detected = self.topo.has_hybrid_cores;
        cfg.e_core_count = self.topo.e_core_count;
        self.enabled_flag.store(cfg.enabled, Ordering::SeqCst);
        if let Ok(mut cur) = self.config.lock() {
            cfg.throttled_count = if cfg.enabled { cur.throttled_count } else { 0 };
            cfg.spikes_caught = cur.spikes_caught;
            cfg.active_boost_app = if cfg.enabled {
                cur.active_boost_app.clone()
            } else {
                None
            };
            *cur = cfg.clone();
        }
        self.config_rev.fetch_add(1, Ordering::SeqCst);
        if !cfg.enabled {
            self.restore_all_now();
        }
        save_config(&cfg)?;
        Ok(cfg)
    }

    /// Immediately restores EcoQoS, I/O priority, CPU priority, affinity, and power mode.
    pub fn restore_all_now(&self) {
        if let Ok(mut pids) = self.managed_pids.lock() {
            for &pid in pids.iter() {
                restore_pid(pid, self.topo);
            }
            pids.clear();
        }
        if let Ok(mut prev) = self.prev_power_before_boost.lock() {
            if let Some(mode) = prev.take() {
                let _ = hw_ops::apply_power_mode(&mode);
            }
        }
        if let Ok(mut cfg) = self.config.lock() {
            cfg.throttled_count = 0;
            cfg.active_boost_app = None;
        }
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("LNTRAM").join("scheduler_config.json")
}

fn normalize_name(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

fn normalize_name_list(items: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        let norm = normalize_name(&item);
        if !norm.is_empty() && !out.contains(&norm) {
            out.push(norm);
        }
    }
    out
}

fn load_config() -> SchedulerConfig {
    let Ok(text) = fs::read_to_string(config_path()) else {
        return SchedulerConfig::default();
    };
    let mut cfg = serde_json::from_str::<SchedulerConfig>(&text).unwrap_or_default();
    cfg.whitelist = normalize_name_list(cfg.whitelist);
    cfg.boost_apps = normalize_name_list(cfg.boost_apps);
    cfg
}

fn save_config(cfg: &SchedulerConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

fn restore_pid(pid: u32, topo: CpuTopology) {
    scheduler_win::set_process_eco_qos(pid, false);
    scheduler_win::set_process_io_priority(pid, IO_PRIORITY_NORMAL);
    scheduler_win::set_process_priority(pid, PRIORITY_NORMAL);
    if topo.has_hybrid_cores && topo.all_core_mask != 0 {
        scheduler_win::set_process_affinity(pid, topo.all_core_mask);
    }
}

fn protect_dwm_and_audio(sys: &System, topo: CpuTopology) {
    const HEAL_SHELL: &[&str] = &[
        "dwm",
        "audiodg",
        "svchost",
        "searchhost",
        "startmenuexperiencehost",
        "textinputhost",
        "shellhost",
        "runtimebroker",
        "msedgewebview2",
        "ctfmon",
    ];
    for (pid, info) in sys.processes() {
        let name = normalize_name(&info.name().to_string_lossy());
        if HEAL_SHELL.contains(&name.as_str()) {
            let raw = pid.as_u32();
            scheduler_win::set_process_eco_qos(raw, false);
            scheduler_win::set_process_io_priority(raw, IO_PRIORITY_NORMAL);
            if topo.has_hybrid_cores && topo.all_core_mask != 0 {
                scheduler_win::set_process_affinity(raw, topo.all_core_mask);
            }
        }
    }
}

/// Pure-Rust realtime scheduler loop: Foreground focus boost, Auto-EcoQoS + I/O Very Low,
/// Hybrid P/E-Core affinity, ProBalance CPU Spike Guard, and Auto Game/Heavy App Mode.
pub fn spawn_scheduler_thread(state: Arc<SchedulerState>) {
    std::thread::spawn(move || {
        let mut sys = System::new();
        let num_cpus = std::thread::available_parallelism()
            .map(|n| n.get() as f32)
            .unwrap_or(4.0)
            .max(1.0);
        let self_pid = std::process::id();

        let mut last_fg_family: Option<String> = None;
        let mut bg_throttled: HashSet<u32> = HashSet::new();
        let mut spike_hits: HashMap<u32, u8> = HashMap::new();
        let mut spike_restrained: HashMap<u32, Instant> = HashMap::new();
        let mut active_boost: Option<String> = None;
        let mut protected_once = false;
        let mut seen_rev = state.config_rev.load(Ordering::SeqCst);

        loop {
            if state.stop_flag.load(Ordering::SeqCst) {
                state.restore_all_now();
                break;
            }

            if !state.is_enabled() {
                if !bg_throttled.is_empty() || !spike_restrained.is_empty() || active_boost.is_some() {
                    bg_throttled.clear();
                    spike_hits.clear();
                    spike_restrained.clear();
                    active_boost = None;
                    protected_once = false;
                    state.restore_all_now();
                }
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
            let cfg = state.get_config();

            let cur_rev = state.config_rev.load(Ordering::SeqCst);
            if cur_rev != seen_rev {
                seen_rev = cur_rev;
                for pid in bg_throttled.drain() {
                    restore_pid(pid, state.topo);
                }
            }

            sys.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing().with_cpu().with_memory(),
            );

            if !protected_once {
                protect_dwm_and_audio(&sys, state.topo);
                protected_once = true;
            }

            // 1. Identify active foreground app family and restore its full speed immediately
            let fg_pid = scheduler_win::foreground_pid();
            let fg_family = if fg_pid > 4 {
                sys.process(Pid::from_u32(fg_pid))
                    .map(|p| normalize_name(&p.name().to_string_lossy()))
                    .filter(|n| !n.is_empty())
            } else {
                None
            };

            if fg_family != last_fg_family {
                if let Some(ref fam) = fg_family {
                    for (pid, info) in sys.processes() {
                        let raw = pid.as_u32();
                        if normalize_name(&info.name().to_string_lossy()) == *fam {
                            if bg_throttled.remove(&raw) || spike_restrained.remove(&raw).is_some() {
                                restore_pid(raw, state.topo);
                            }
                        }
                    }
                }
                last_fg_family = fg_family.clone();
            }

            // 2. Auto Game / Heavy App Mode
            let detected_boost = if cfg.auto_boost_heavy {
                sys.processes().values().find_map(|info| {
                    if info.memory() < 45 * 1024 * 1024 {
                        return None;
                    }
                    let name = normalize_name(&info.name().to_string_lossy());
                    if cfg.boost_apps.iter().any(|b| b == &name) {
                        Some(name)
                    } else {
                        None
                    }
                })
            } else {
                None
            };

            if detected_boost != active_boost {
                if let Some(ref app_name) = detected_boost {
                    if active_boost.is_none() {
                        let prev = hw_ops::read_saved_power_mode();
                        if let Ok(mut slot) = state.prev_power_before_boost.lock() {
                            *slot = Some(prev);
                        }
                        let _ = hw_ops::apply_power_mode("performance");
                        let _ = ram_trim::trim_light();
                    }
                    for (pid, info) in sys.processes() {
                        if normalize_name(&info.name().to_string_lossy()) == *app_name {
                            let raw = pid.as_u32();
                            bg_throttled.remove(&raw);
                            scheduler_win::set_process_eco_qos(raw, false);
                            scheduler_win::set_process_io_priority(raw, IO_PRIORITY_NORMAL);
                            scheduler_win::set_process_priority(raw, PRIORITY_ABOVE_NORMAL);
                            if state.topo.has_hybrid_cores && state.topo.all_core_mask != 0 {
                                scheduler_win::set_process_affinity(raw, state.topo.all_core_mask);
                            }
                        }
                    }
                } else if active_boost.is_some() {
                    if let Ok(mut slot) = state.prev_power_before_boost.lock() {
                        if let Some(prev) = slot.take() {
                            let _ = hw_ops::apply_power_mode(&prev);
                        }
                    }
                }
                active_boost = detected_boost;
            }

            // 3. Background Auto-EcoQoS + I/O Very Low + E-Core Pinning & CPU Spike Guard
            let mut alive_pids: HashSet<u32> = HashSet::new();
            let mut new_spikes = 0u32;

            for (pid, info) in sys.processes() {
                let raw = pid.as_u32();
                alive_pids.insert(raw);
                if raw <= 4 || raw == self_pid || raw == fg_pid {
                    continue;
                }
                let name = normalize_name(&info.name().to_string_lossy());
                if name.starts_with("lntram")
                    || name.starts_with("win-lean")
                    || CRITICAL_PROCS.contains(&name.as_str())
                    || fg_family.as_deref() == Some(name.as_str())
                    || active_boost.as_deref() == Some(name.as_str())
                    || cfg.whitelist.iter().any(|w| w == &name)
                {
                    if bg_throttled.remove(&raw) || spike_restrained.remove(&raw).is_some() {
                        restore_pid(raw, state.topo);
                    }
                    continue;
                }

                // Background EcoQoS + I/O Very Low + E-Core Affinity
                // Skip I/O Very Low on browsers so background downloads stay at full speed.
                if (cfg.eco_qos_bg || cfg.ecore_pin_bg)
                    && info.memory() >= 15 * 1024 * 1024
                    && !bg_throttled.contains(&raw)
                {
                    let mut touched = false;
                    let is_browser = BROWSER_PROCS.contains(&name.as_str());
                    if cfg.eco_qos_bg {
                        touched |= scheduler_win::set_process_eco_qos(raw, true);
                        if !is_browser {
                            touched |= scheduler_win::set_process_io_priority(raw, IO_PRIORITY_VERY_LOW);
                        }
                    }
                    if cfg.ecore_pin_bg && state.topo.has_hybrid_cores {
                        touched |= scheduler_win::set_process_affinity(raw, state.topo.e_core_mask);
                    }
                    if touched {
                        bg_throttled.insert(raw);
                    }
                }

                // ProBalance CPU Spike Guard (>25% total CPU for 2s -> temporary Below Normal)
                if cfg.spike_guard {
                    let cpu_pct = info.cpu_usage() / num_cpus;
                    if cpu_pct >= 25.0 {
                        let hits = spike_hits.entry(raw).or_insert(0);
                        *hits = hits.saturating_add(1);
                        if *hits >= 2 && !spike_restrained.contains_key(&raw) {
                            if scheduler_win::set_process_priority(raw, PRIORITY_BELOW_NORMAL) {
                                spike_restrained.insert(raw, Instant::now());
                                new_spikes += 1;
                            }
                        }
                    } else {
                        spike_hits.remove(&raw);
                        if let Some(started) = spike_restrained.get(&raw) {
                            if started.elapsed() >= Duration::from_secs(10) && cpu_pct < 15.0 {
                                scheduler_win::set_process_priority(raw, PRIORITY_NORMAL);
                                spike_restrained.remove(&raw);
                            }
                        }
                    }
                }
            }

            // Prune exited PIDs and sync live telemetry
            bg_throttled.retain(|p| alive_pids.contains(p));
            spike_hits.retain(|p, _| alive_pids.contains(p));
            spike_restrained.retain(|p, _| alive_pids.contains(p));

            if let Ok(mut managed) = state.managed_pids.lock() {
                managed.clear();
                managed.extend(bg_throttled.iter().copied());
                managed.extend(spike_restrained.keys().copied());
            }
            if let Ok(mut cur) = state.config.lock() {
                cur.throttled_count = bg_throttled.len() as u32;
                cur.spikes_caught = cur.spikes_caught.saturating_add(new_spikes);
                cur.active_boost_app = active_boost.clone();
            }

            std::thread::sleep(Duration::from_secs(3));
        }
    });
}
