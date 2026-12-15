use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::models::{FreezeConfig, FrozenAppInfo};
use crate::scheduler_win;

const NEVER_FREEZE: &[&str] = &[
    "system",
    "registry",
    "memory compression",
    "smss",
    "csrss",
    "wininit",
    "services",
    "lsass",
    "winlogon",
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
    "ctfmon",
    "unikeynt",
    "evkey",
    "evkey64",
    "svchost",
    "conhost",
    "windowsterminal",
    "cmd",
    "powershell",
    "pwsh",
    "taskmgr",
    "msmpeng",
    "mpdefendercoreservice",
    "securityhealthservice",
    "lntram",
    "win-lean",
    "winlean",
    "antigravity",
    "code",
];

#[derive(Debug, Clone)]
struct FrozenGroup {
    pids: Vec<u32>,
    saved_mb: f64,
}

pub struct FreezerState {
    pub config: Mutex<FreezeConfig>,
    frozen: Mutex<HashMap<String, FrozenGroup>>,
    enabled_flag: AtomicBool,
    has_frozen_flag: AtomicBool,
    pub stop_flag: AtomicBool,
}

impl FreezerState {
    pub fn new() -> Arc<Self> {
        let mut cfg = load_config();
        let init_en = cfg.enabled;
        cfg.frozen_apps.clear();
        cfg.total_saved_mb = 0.0;
        Arc::new(Self {
            config: Mutex::new(cfg),
            frozen: Mutex::new(HashMap::new()),
            enabled_flag: AtomicBool::new(init_en),
            has_frozen_flag: AtomicBool::new(false),
            stop_flag: AtomicBool::new(false),
        })
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled_flag.load(Ordering::Relaxed)
    }

    pub fn has_frozen(&self) -> bool {
        self.has_frozen_flag.load(Ordering::Relaxed)
    }

    pub fn get_config(&self) -> FreezeConfig {
        self.sync_stats();
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn update_config(&self, mut cfg: FreezeConfig) -> Result<FreezeConfig, String> {
        cfg.idle_mins = cfg.idle_mins.clamp(1, 60);
        cfg.exempt = normalize_list(cfg.exempt);
        self.enabled_flag.store(cfg.enabled, Ordering::SeqCst);
        if let Ok(mut cur) = self.config.lock() {
            cfg.frozen_apps = cur.frozen_apps.clone();
            cfg.total_saved_mb = cur.total_saved_mb;
            *cur = cfg.clone();
        }
        if !cfg.enabled {
            self.resume_all_now();
        }
        save_config(&cfg)?;
        Ok(self.get_config())
    }

    pub fn freeze_app_by_name(&self, raw_name: &str) -> Result<FreezeConfig, String> {
        let target = normalize_name(raw_name);
        if target.is_empty()
            || target.starts_with("lntram")
            || target.starts_with("win-lean")
            || NEVER_FREEZE.contains(&target.as_str())
        {
            return Err("Không thể đóng băng tiến trình hệ thống quan trọng này.".to_string());
        }

        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        let fg_pid = scheduler_win::foreground_pid();
        let self_pid = std::process::id();

        let mut pids = Vec::new();
        let mut before_bytes = 0u64;
        for (pid, info) in sys.processes() {
            let raw = pid.as_u32();
            if raw <= 4 || raw == self_pid || raw == fg_pid {
                continue;
            }
            if normalize_name(&info.name().to_string_lossy()) == target {
                if scheduler_win::suspend_process(raw) {
                    before_bytes += info.memory();
                    let _ = scheduler_win::trim_single_process_ws(raw);
                    pids.push(raw);
                }
            }
        }
        if pids.is_empty() {
            return Err(format!("Không tìm thấy tiến trình nền hợp lệ cho \"{target}\"."));
        }

        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        let after_bytes: u64 = pids
            .iter()
            .filter_map(|&p| sys.process(Pid::from_u32(p)).map(|i| i.memory()))
            .sum();
        let saved_mb = before_bytes.saturating_sub(after_bytes) as f64 / (1024.0 * 1024.0);

        if let Ok(mut map) = self.frozen.lock() {
            let entry = map.entry(target).or_insert(FrozenGroup {
                pids: Vec::new(),
                saved_mb: 0.0,
            });
            for p in pids {
                if !entry.pids.contains(&p) {
                    entry.pids.push(p);
                }
            }
            entry.saved_mb += saved_mb;
        }
        Ok(self.get_config())
    }

    pub fn resume_app_by_name(&self, raw_name: &str) -> FreezeConfig {
        let target = normalize_name(raw_name);
        if let Ok(mut map) = self.frozen.lock() {
            if let Some(grp) = map.remove(&target) {
                for pid in grp.pids {
                    let _ = scheduler_win::resume_process(pid);
                }
            }
        }
        self.get_config()
    }

    /// Immediately resumes every frozen process (< 1ms per process).
    pub fn resume_all_now(&self) {
        if let Ok(mut map) = self.frozen.lock() {
            for (_, grp) in map.drain() {
                for pid in grp.pids {
                    let _ = scheduler_win::resume_process(pid);
                }
            }
        }
        self.sync_stats();
    }

    fn resume_if_pid_frozen(&self, pid: u32) {
        let mut to_resume: Option<String> = None;
        if let Ok(map) = self.frozen.lock() {
            for (name, grp) in map.iter() {
                if grp.pids.contains(&pid) {
                    to_resume = Some(name.clone());
                    break;
                }
            }
        }
        if let Some(name) = to_resume {
            let _ = self.resume_app_by_name(&name);
        }
    }

    fn sync_stats(&self) {
        let (list, total) = if let Ok(map) = self.frozen.lock() {
            self.has_frozen_flag.store(!map.is_empty(), Ordering::Relaxed);
            let mut items: Vec<FrozenAppInfo> = map
                .iter()
                .map(|(name, g)| FrozenAppInfo {
                    name: name.clone(),
                    pid_count: g.pids.len() as u32,
                    saved_mb: g.saved_mb,
                })
                .collect();
            items.sort_by(|a, b| b.saved_mb.total_cmp(&a.saved_mb));
            let sum: f64 = items.iter().map(|i| i.saved_mb).sum();
            (items, sum)
        } else {
            (Vec::new(), 0.0)
        };
        if let Ok(mut cfg) = self.config.lock() {
            cfg.frozen_apps = list;
            cfg.total_saved_mb = total;
        }
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("LNTRAM").join("freeze_config.json")
}

fn normalize_name(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

fn normalize_list(items: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        let norm = normalize_name(&item);
        if !norm.is_empty() && !out.contains(&norm) {
            out.push(norm);
        }
    }
    out
}

fn load_config() -> FreezeConfig {
    let Ok(text) = fs::read_to_string(config_path()) else {
        return FreezeConfig::default();
    };
    let mut cfg = serde_json::from_str::<FreezeConfig>(&text).unwrap_or_default();
    cfg.idle_mins = cfg.idle_mins.clamp(1, 60);
    cfg.exempt = normalize_list(cfg.exempt);
    cfg
}

fn save_config(cfg: &FreezeConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

/// Fast foreground unfreeze watcher (~150ms, 0% CPU) + idle auto-freeze scanner (every 5s).
pub fn spawn_freezer_thread(state: Arc<FreezerState>) {
    std::thread::spawn(move || {
        let mut sys = System::new();
        let mut last_seen_fg: HashMap<String, Instant> = HashMap::new();
        let mut last_scan = Instant::now();
        let self_pid = std::process::id();

        loop {
            if state.stop_flag.load(Ordering::SeqCst) {
                state.resume_all_now();
                break;
            }

            // Lock-free 150ms foreground check: zero mutexes or allocations when idle!
            let has_frz = state.has_frozen();
            if has_frz {
                let fg_pid = scheduler_win::foreground_pid();
                if fg_pid > 4 {
                    state.resume_if_pid_frozen(fg_pid);
                }
            }

            if !state.is_enabled() && !has_frz {
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }

            if last_scan.elapsed() >= Duration::from_secs(5) {
                last_scan = Instant::now();
                let fg_pid = scheduler_win::foreground_pid();
                let cfg = state.get_config();
                sys.refresh_processes_specifics(
                    ProcessesToUpdate::All,
                    true,
                    ProcessRefreshKind::nothing().with_memory(),
                );

                // Resolve active foreground family and update its last-active timestamp
                let fg_family = if fg_pid > 4 {
                    sys.process(Pid::from_u32(fg_pid))
                        .map(|p| normalize_name(&p.name().to_string_lossy()))
                } else {
                    None
                };
                if let Some(ref fam) = fg_family {
                    last_seen_fg.insert(fam.clone(), Instant::now());
                    if state.has_frozen() {
                        let _ = state.resume_app_by_name(fam);
                    }
                }

                // Prune dead PIDs from frozen map
                let alive: HashSet<u32> = sys.processes().keys().map(|p| p.as_u32()).collect();
                if let Ok(mut map) = state.frozen.lock() {
                    map.retain(|_, grp| {
                        grp.pids.retain(|p| alive.contains(p));
                        !grp.pids.is_empty()
                    });
                }

                if cfg.enabled {
                    let idle_limit = Duration::from_secs((cfg.idle_mins as u64) * 60);
                    let mut totals: HashMap<String, u64> = HashMap::new();
                    for (pid, info) in sys.processes() {
                        if pid.as_u32() <= 4 || pid.as_u32() == self_pid {
                            continue;
                        }
                        let name = normalize_name(&info.name().to_string_lossy());
                        *totals.entry(name).or_insert(0) += info.memory();
                    }

                    for (name, total_bytes) in totals {
                        if total_bytes < 45 * 1024 * 1024
                            || name.starts_with("lntram")
                            || name.starts_with("win-lean")
                            || NEVER_FREEZE.contains(&name.as_str())
                            || fg_family.as_deref() == Some(name.as_str())
                            || cfg.exempt.iter().any(|e| e == &name)
                        {
                            continue;
                        }
                        let already_frozen = state
                            .frozen
                            .lock()
                            .map(|m| m.contains_key(&name))
                            .unwrap_or(false);
                        if already_frozen {
                            continue;
                        }
                        let last_active = last_seen_fg.entry(name.clone()).or_insert_with(Instant::now);
                        if last_active.elapsed() >= idle_limit {
                            let _ = state.freeze_app_by_name(&name);
                        }
                    }
                }
                state.sync_stats();
            }

            std::thread::sleep(Duration::from_millis(150));
        }
    });
}
