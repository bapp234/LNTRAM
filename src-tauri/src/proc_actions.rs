use std::sync::Arc;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::freezer::FreezerState;
use crate::guard::GuardState;
use crate::ram_trim;
use crate::scheduler::SchedulerState;
use crate::scheduler_win::{self, IO_PRIORITY_VERY_LOW};
use crate::tweaks::hw_ops;

const PROTECTED_APP_ACTIONS: &[&str] = &[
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
    "svchost",
    "msmpeng",
    "lntram",
    "win-lean",
];

fn normalize_name(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

/// Trims working sets of all processes matching `app_name` and returns estimated MB freed.
pub fn trim_app_by_name(app_name: &str) -> Result<f64, String> {
    let target = normalize_name(app_name);
    if target.is_empty() || PROTECTED_APP_ACTIONS.contains(&target.as_str()) {
        return Err("Không thao tác trực tiếp lên tiến trình hệ thống quan trọng.".to_string());
    }
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let mut pids = Vec::new();
    let mut before = 0u64;
    for (pid, info) in sys.processes() {
        if normalize_name(&info.name().to_string_lossy()) == target {
            let raw = pid.as_u32();
            if scheduler_win::trim_single_process_ws(raw) {
                before += info.memory();
                pids.push(raw);
            }
        }
    }
    if pids.is_empty() {
        return Err(format!("Không thể xả RAM cho \"{target}\" (có thể bị hệ thống bảo vệ)."));
    }
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let after: u64 = pids
        .iter()
        .filter_map(|&p| sys.process(Pid::from_u32(p)).map(|i| i.memory()))
        .sum();
    Ok(before.saturating_sub(after) as f64 / (1024.0 * 1024.0))
}

/// Applies EcoQoS (Efficiency Mode) + Very Low I/O priority to all processes matching `app_name`.
pub fn eco_qos_app_by_name(app_name: &str) -> Result<u32, String> {
    let target = normalize_name(app_name);
    if target.is_empty() || PROTECTED_APP_ACTIONS.contains(&target.as_str()) {
        return Err("Không hạ ưu tiên tiến trình hệ thống quan trọng.".to_string());
    }
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let mut count = 0u32;
    for (pid, info) in sys.processes() {
        if normalize_name(&info.name().to_string_lossy()) == target {
            let raw = pid.as_u32();
            let ok_eco = scheduler_win::set_process_eco_qos(raw, true);
            let ok_io = scheduler_win::set_process_io_priority(raw, IO_PRIORITY_VERY_LOW);
            if ok_eco || ok_io {
                count += 1;
            }
        }
    }
    if count == 0 {
        return Err(format!("Không thể bật EcoQoS cho \"{target}\"."));
    }
    Ok(count)
}

/// Applies a coordinated 1-click scenario preset across Power, Auto-Guard, Scheduler, and Smart Freeze.
pub fn apply_scenario_preset(
    preset: &str,
    guard: &Arc<GuardState>,
    sched: &Arc<SchedulerState>,
    freezer: &Arc<FreezerState>,
) -> Result<String, String> {
    let mut g = guard.get_config();
    let mut s = sched.get_config();
    let mut f = freezer.get_config();

    match preset {
        "office" => {
            let _ = hw_ops::apply_power_mode("igpu_balance");
            g.enabled = true;
            g.trigger_mode = "threshold".to_string();
            g.threshold_pct = 80;
            g.cooldown_secs = 60;
            g.mode = "light".to_string();

            s.enabled = true;
            s.eco_qos_bg = true;
            s.spike_guard = true;
            s.ecore_pin_bg = true;
            s.auto_boost_heavy = false;

            f.enabled = false;
        }
        "multitask" => {
            let _ = hw_ops::apply_power_mode("igpu_balance");
            g.enabled = true;
            g.trigger_mode = "threshold".to_string();
            g.threshold_pct = 75;
            g.cooldown_secs = 60;
            g.mode = "deep".to_string();

            s.enabled = true;
            s.eco_qos_bg = true;
            s.spike_guard = true;
            s.ecore_pin_bg = true;
            s.auto_boost_heavy = true;

            f.enabled = true;
            f.idle_mins = 5;
        }
        "gaming" => {
            let _ = hw_ops::apply_power_mode("performance");
            g.enabled = true;
            g.trigger_mode = "threshold".to_string();
            g.threshold_pct = 88;
            g.cooldown_secs = 120;
            g.mode = "light".to_string();

            s.enabled = true;
            s.eco_qos_bg = true;
            s.spike_guard = true;
            s.ecore_pin_bg = true;
            s.auto_boost_heavy = true;

            f.enabled = false;
            let _ = ram_trim::trim_light();
        }
        "battery" => {
            let _ = hw_ops::apply_power_mode("cool");
            g.enabled = true;
            g.trigger_mode = "threshold".to_string();
            g.threshold_pct = 80;
            g.cooldown_secs = 120;
            g.mode = "light".to_string();

            s.enabled = true;
            s.eco_qos_bg = true;
            s.spike_guard = true;
            s.ecore_pin_bg = true;
            s.auto_boost_heavy = false;

            f.enabled = true;
            f.idle_mins = 3;
        }
        _ => return Err(format!("Preset không hợp lệ: {preset}")),
    }

    guard.update_config(g)?;
    sched.update_config(s)?;
    freezer.update_config(f)?;
    Ok(preset.to_string())
}
