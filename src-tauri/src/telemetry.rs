use std::collections::HashMap;
use sysinfo::{DiskKind, Disks, MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::models::{HardwareProfile, ProcessMemInfo, SystemSnapshot};
use crate::tweaks::{hw_ops, reg_ops, svc_ops};

pub fn build_system_snapshot() -> SystemSnapshot {
    let mut sys = System::new();
    let (ram_used_mb, ram_total_mb, total_processes, top_processes, has_mem_comp) =
        collect_memory_and_processes(&mut sys);
    let ram_used_pct = if ram_total_mb > 0.0 {
        (ram_used_mb / ram_total_mb) * 100.0
    } else {
        0.0
    };

    let hardware = collect_hardware_profile(&mut sys);
    let total_gb = ram_total_mb / 1024.0;
    let alerts = compute_health_alerts(total_gb, ram_used_pct, has_mem_comp, &hardware);

    SystemSnapshot {
        ram_used_mb,
        ram_total_mb,
        ram_used_pct,
        total_processes,
        is_admin: reg_ops::is_elevated_admin(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        hardware,
        top_processes,
        alerts,
    }
}

fn collect_memory_and_processes(sys: &mut System) -> (f64, f64, usize, Vec<ProcessMemInfo>, bool) {
    sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );

    let used_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    let total_mb = sys.total_memory() as f64 / (1024.0 * 1024.0);
    let total_processes = sys.processes().len();

    let mut has_mem_comp = false;
    let mut grouped: HashMap<String, (u32, u64)> = HashMap::new();
    for proc_info in sys.processes().values() {
        let raw = proc_info.name().to_string_lossy().to_lowercase();
        let key = raw.strip_suffix(".exe").unwrap_or(&raw).to_string();
        if key == "memory compression" {
            has_mem_comp = true;
        }
        let mem = proc_info.memory();
        if mem == 0 {
            continue;
        }
        let entry = grouped.entry(key).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += mem;
    }

    let mut top: Vec<ProcessMemInfo> = grouped
        .into_iter()
        .map(|(name, (count, bytes))| ProcessMemInfo {
            name,
            count,
            memory_mb: bytes as f64 / (1024.0 * 1024.0),
        })
        .collect();
    top.sort_by(|a, b| b.memory_mb.total_cmp(&a.memory_mb));
    top.truncate(10);

    (used_mb, total_mb, total_processes, top, has_mem_comp)
}

fn compute_health_alerts(
    total_gb: f64,
    used_pct: f64,
    has_mem_comp: bool,
    hw: &HardwareProfile,
) -> Vec<String> {
    let mut alerts = Vec::new();
    if hw.disk_type.contains("HDD") {
        alerts.push("Ổ C là HDD cơ — ưu tiên tắt SysMain để tránh 100% Disk.".to_string());
    }
    if hw.c_free_gb > 0.0 && hw.c_free_gb < 20.0 {
        alerts.push(format!(
            "Ổ C còn {:.1} GB trống — nên dọn rác để Pagefile không bị nghẽn.",
            hw.c_free_gb
        ));
    }
    if hw_ops::is_pagefile_disabled() {
        alerts.push("Pagefile đang bị tắt — dễ crash app khi đầy RAM, nên bật lại Pagefile.".to_string());
    }
    let dwm_lean_on = reg_ops::read_dword(
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "TaskbarAnimations",
    ) == Some(0)
        && reg_ops::read_dword("HKCU", r"Software\Microsoft\Windows\DWM", "EnableAeroPeek") == Some(0);

    if (hw.gpu_kind == "igpu_intel" || hw.gpu_kind == "igpu_amd" || hw.gpu_kind == "none")
        && (!dwm_lean_on || hw.power_mode == "default")
    {
        alerts.push(format!(
            "Phát hiện {} (dùng chung băng thông RAM) — nên bật DWM Lean & Cân bằng iGPU.",
            hw.gpu_name
        ));
    } else if hw.has_dual_gpu && !hw_ops::is_dual_gpu_pref_applied() {
        alerts.push(format!(
            "Máy 2 GPU ({}) — nên bật gán app nền sang iGPU để chừa VRAM GPU rời.",
            hw.gpu_name
        ));
    }
    if !has_mem_comp && total_gb <= 8.5 && used_pct >= 75.0 {
        alerts.push("Memory Compression đang tắt khi đa nhiệm nặng ≤ 8GB — bật lại sẽ giảm khựng SSD Pagefile.".to_string());
    }
    if hw.vbs_running {
        alerts.push("Memory Integrity (HVCI) đang bật — có thể tắt ở Full Mode để giảm thêm RAM.".to_string());
    }
    if hw.sysmain_running && total_gb <= 8.5 {
        alerts.push("SysMain đang chạy trên máy ≤ 8GB RAM — nên tắt.".to_string());
    }
    let browser_saver_on = reg_ops::read_dword(
        "HKLM",
        r"SOFTWARE\Policies\Google\Chrome",
        "HighEfficiencyModeEnabled",
    ) == Some(1);
    if used_pct >= 80.0 && !browser_saver_on {
        alerts.push(format!("RAM đang ở mức {:.0}% — nên bật Memory Saver cho Chrome/Edge.", used_pct));
    }
    alerts
}

/// Pure-Rust hardware probe (< 15ms, zero PowerShell spawn).
fn collect_hardware_profile(sys: &mut System) -> HardwareProfile {
    sys.refresh_cpu_list(sysinfo::CpuRefreshKind::everything());
    let os_name = System::long_os_version().unwrap_or_else(|| "Windows".to_string());
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown CPU".to_string());
    let is_hybrid_cpu = hw_ops::detect_is_hybrid_cpu(&cpu_name, sys.cpus().len());
    let gpu = hw_ops::detect_gpu_profile();
    let power_mode = hw_ops::read_saved_power_mode();

    let disks = Disks::new_with_refreshed_list();
    let (mut c_free_gb, mut c_total_gb) = (0.0, 0.0);
    let mut disk_type = "SSD".to_string();
    for d in disks.list() {
        if d.mount_point().to_string_lossy().to_uppercase().starts_with("C:") {
            c_free_gb = d.available_space() as f64 / (1024.0 * 1024.0 * 1024.0);
            c_total_gb = d.total_space() as f64 / (1024.0 * 1024.0 * 1024.0);
            disk_type = match d.kind() {
                DiskKind::HDD => "HDD".to_string(),
                DiskKind::SSD => "SSD".to_string(),
                _ => "Unknown".to_string(),
            };
            break;
        }
    }

    let hvci_enabled = reg_ops::read_dword(
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
        "Enabled",
    ) == Some(1);
    let sysmain_running = svc_ops::list_running_service_names().contains("sysmain");

    HardwareProfile {
        os_name,
        cpu_name,
        is_hybrid_cpu,
        gpu_name: gpu.gpu_name,
        gpu_kind: gpu.gpu_kind,
        has_dual_gpu: gpu.has_dual_gpu,
        power_mode,
        ram_slots: 0,
        disk_type,
        c_free_gb,
        c_total_gb,
        vbs_running: hvci_enabled,
        sysmain_running,
    }
}
