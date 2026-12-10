pub mod catalog;
pub mod oem_scanner;
pub mod reg_ops;
pub mod svc_ops;

use serde::Serialize;
use sysinfo::System;
use tauri::{AppHandle, Emitter};

use crate::models::{ApplyResult, RegBackupEntry, ServiceBackupEntry, TweakStatus};
use crate::snapshot;
use catalog::{TweakDef, TWEAKS};

const SVCHOST_PATH: &str = r"SYSTEM\CurrentControlSet\Control";
const SVCHOST_KEY: &str = "SvcHostSplitThresholdInKB";

#[derive(Clone, Serialize)]
pub struct ProgressEvent {
    pub step: usize,
    pub total: usize,
    pub label: String,
}

fn emit_progress(app: &AppHandle, step: usize, total: usize, label: &str) {
    let _ = app.emit(
        "work-progress",
        ProgressEvent {
            step,
            total,
            label: label.to_string(),
        },
    );
}

fn compute_svchost_threshold_kb(sys: &System) -> u32 {
    let total_kb = (sys.total_memory() / 1024) as u64;
    let target = total_kb.saturating_add(4 * 1024 * 1024);
    target.clamp(8 * 1024 * 1024, 64 * 1024 * 1024) as u32
}

fn is_tweak_applied(def: &TweakDef, sys: &System, oem_found: &[String], hv_mode: &str) -> bool {
    let regs_ok = def
        .reg_writes
        .iter()
        .all(|(r, p, n, target)| reg_ops::read_dword(r, p, n) == Some(*target));
    let svcs_ok = def.disable_services.iter().all(|svc| {
        let start = svc_ops::read_service_start_type(svc);
        start.eq_ignore_ascii_case("Disabled") || start.eq_ignore_ascii_case("NotFound")
    });
    let dyn_ok = match def.dynamic_kind {
        Some("svchost_split") => {
            let min_kb = (sys.total_memory() / 1024) as u32;
            reg_ops::read_dword("HKLM", SVCHOST_PATH, SVCHOST_KEY)
                .map(|v| v >= min_kb && v > 4_194_304)
                .unwrap_or(false)
        }
        Some("oem_on_demand") => oem_found.is_empty(),
        Some("hypervisor_off") => hv_mode.eq_ignore_ascii_case("off"),
        _ => true,
    };
    regs_ok && svcs_ok && dyn_ok
}

pub fn list_tweaks() -> Vec<TweakStatus> {
    let mut sys = System::new();
    sys.refresh_memory();
    let oem_found = oem_scanner::detect_auto_oem_services();
    let hv_mode = svc_ops::read_hypervisor_launch_type();

    TWEAKS
        .iter()
        .map(|d| {
            let desc = if d.dynamic_kind == Some("oem_on_demand") && !oem_found.is_empty() {
                format!("Chuyển {} dịch vụ OEM sang Manual ({}).", oem_found.len(), oem_found.join(", "))
            } else {
                d.description.to_string()
            };
            TweakStatus {
                id: d.id.to_string(),
                name: d.name.to_string(),
                category: d.category.to_string(),
                profile: d.profile.to_string(),
                risk: d.risk.to_string(),
                est_ram_mb: d.est_ram_mb,
                applied: is_tweak_applied(d, &sys, &oem_found, &hv_mode),
                requires_admin: d.requires_admin,
                requires_reboot: d.requires_reboot,
                description: desc,
                limitation: d.limitation.to_string(),
            }
        })
        .collect()
}

pub fn toggle_single_service(name: &str, mode: &str) -> Result<(), String> {
    let mut sys = System::new();
    sys.refresh_memory();
    let ram_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    let running_set = svc_ops::list_running_service_names();
    let backup = svc_ops::backup_service(name, &running_set);
    svc_ops::set_service_mode(name, mode)?;
    let _ = snapshot::merge_and_save_snapshot(ram_mb, &[], Vec::new(), vec![backup], None);
    Ok(())
}

pub fn apply_tweaks(app: &AppHandle, ids: Vec<String>) -> Result<ApplyResult, String> {
    let total = ids.len().max(1);
    emit_progress(app, 0, total, "Đang sao lưu cấu hình gốc...");

    let mut sys = System::new();
    sys.refresh_memory();
    let ram_before_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    let running_set = svc_ops::list_running_service_names();

    let mut reg_backups: Vec<RegBackupEntry> = Vec::new();
    let mut svc_backups: Vec<ServiceBackupEntry> = Vec::new();
    let mut prev_hv: Option<String> = None;
    let mut applied_ids: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let mut reboot_required = false;

    for (idx, id) in ids.iter().enumerate() {
        let Some(def) = TWEAKS.iter().find(|t| t.id == id) else {
            failed.push(format!("{id}: không tồn tại"));
            continue;
        };
        emit_progress(app, idx + 1, total, def.name);

        let mut tweak_regs: Vec<RegBackupEntry> = Vec::new();
        let mut tweak_svcs: Vec<ServiceBackupEntry> = Vec::new();
        let mut ok = true;
        let mut any_changed = false;

        for (root, path, name, val) in def.reg_writes {
            let backup = reg_ops::backup_reg_dword(root, path, name);
            match reg_ops::write_dword(root, path, name, *val) {
                Ok(()) => {
                    tweak_regs.push(backup);
                    any_changed = true;
                }
                Err(e) => {
                    failed.push(format!("{}: {e}", def.name));
                    ok = false;
                }
            }
        }
        for svc in def.disable_services {
            let backup = svc_ops::backup_service(svc, &running_set);
            match svc_ops::disable_service(svc) {
                Ok(()) => {
                    tweak_svcs.push(backup);
                    any_changed = true;
                }
                Err(e) => {
                    failed.push(format!("{}: {e}", def.name));
                    ok = false;
                }
            }
        }

        match def.dynamic_kind {
            Some("svchost_split") => {
                let target_kb = compute_svchost_threshold_kb(&sys);
                let backup = reg_ops::backup_reg_dword("HKLM", SVCHOST_PATH, SVCHOST_KEY);
                match reg_ops::write_dword("HKLM", SVCHOST_PATH, SVCHOST_KEY, target_kb) {
                    Ok(()) => {
                        tweak_regs.push(backup);
                        any_changed = true;
                    }
                    Err(e) => {
                        failed.push(format!("{}: {e}", def.name));
                        ok = false;
                    }
                }
            }
            Some("oem_on_demand") => {
                for svc in oem_scanner::detect_auto_oem_services() {
                    let backup = svc_ops::backup_service(&svc, &running_set);
                    match svc_ops::set_service_manual(&svc) {
                        Ok(()) => {
                            tweak_svcs.push(backup);
                            any_changed = true;
                        }
                        Err(e) => {
                            failed.push(format!("{svc}: {e}"));
                            ok = false;
                        }
                    }
                }
            }
            Some("hypervisor_off") => {
                let prev = svc_ops::read_hypervisor_launch_type();
                match svc_ops::set_hypervisor_launch_type("off") {
                    Ok(()) => {
                        prev_hv = Some(prev);
                        any_changed = true;
                    }
                    Err(e) => {
                        failed.push(format!("{}: {e}", def.name));
                        ok = false;
                    }
                }
            }
            _ => {}
        }

        if any_changed {
            reg_backups.extend(tweak_regs);
            svc_backups.extend(tweak_svcs);
        }
        if ok {
            applied_ids.push(def.id.to_string());
            if def.requires_reboot {
                reboot_required = true;
            }
        }
    }

    let snap_path = if !reg_backups.is_empty() || !svc_backups.is_empty() || prev_hv.is_some() {
        snapshot::merge_and_save_snapshot(ram_before_mb, &applied_ids, reg_backups, svc_backups, prev_hv)?
    } else {
        snapshot::snapshot_file_path().to_string_lossy().to_string()
    };

    emit_progress(app, total, total, "Hoàn tất");
    Ok(ApplyResult {
        applied_ids,
        failed,
        reboot_required,
        snapshot_path: snap_path,
    })
}

pub fn restore_backup(app: &AppHandle) -> Result<ApplyResult, String> {
    let snap = snapshot::load_snapshot()
        .ok_or_else(|| "Chưa có bản sao lưu để khôi phục.".to_string())?;

    let extra = usize::from(snap.prev_hypervisor_launch.is_some());
    let total = (snap.registry_entries.len() + snap.service_entries.len() + extra).max(1);
    let mut step = 0usize;
    let mut failed = Vec::new();

    for entry in &snap.registry_entries {
        step += 1;
        emit_progress(app, step, total, &format!("Khôi phục {}", entry.name));
        if let Err(e) = reg_ops::restore_reg_entry(entry) {
            failed.push(e);
        }
    }
    for svc in &snap.service_entries {
        step += 1;
        emit_progress(app, step, total, &format!("Khôi phục {}", svc.name));
        if let Err(e) = svc_ops::restore_service(svc) {
            failed.push(e);
        }
    }
    if let Some(prev_hv) = &snap.prev_hypervisor_launch {
        step += 1;
        emit_progress(app, step, total, "Khôi phục Hypervisor");
        if let Err(e) = svc_ops::set_hypervisor_launch_type(prev_hv) {
            failed.push(e);
        }
    }

    let snap_path = snapshot::snapshot_file_path().to_string_lossy().to_string();
    if failed.is_empty() {
        snapshot::clear_snapshot_file();
    }

    emit_progress(app, total, total, "Đã khôi phục");
    Ok(ApplyResult {
        applied_ids: snap.applied_tweak_ids,
        failed,
        reboot_required: true,
        snapshot_path: snap_path,
    })
}
