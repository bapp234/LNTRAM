use crate::models::{ApplyResult, RegBackupEntry};
use crate::snapshot;
use crate::tweaks::catalog::TWEAKS;
use crate::tweaks::{hw_ops, reg_ops, svc_ops};

const SVCHOST_PATH: &str = r"SYSTEM\CurrentControlSet\Control";
const SVCHOST_KEY: &str = "SvcHostSplitThresholdInKB";

fn fallback_default_dword(name: &str) -> Option<u32> {
    match name {
        "EnableTransparency"
        | "EnableAeroPeek"
        | "TaskbarAnimations"
        | "ListviewAlphaSelect"
        | "GameDVR_Enabled"
        | "OptedIn"
        | "BingSearchEnabled"
        | "SystemPaneSuggestionsEnabled"
        | "SoftLandingEnabled"
        | "SubscribedContent-338388Enabled"
        | "SubscribedContent-338389Enabled" => Some(1),
        "HwSchMode" | "Win32PrioritySeparation" => Some(2),
        "SystemResponsiveness" => Some(20),
        "NetworkThrottlingIndex" => Some(10),
        "VisualFXSetting" | "GlobalUserDisabled" => Some(0),
        _ => None,
    }
}

fn revert_reg_target(
    root: &str,
    path: &str,
    name: &str,
    backups: &[RegBackupEntry],
) -> Result<(), String> {
    if let Some(entry) = backups
        .iter()
        .find(|e| e.root == root && e.path == path && e.name == name)
    {
        return reg_ops::restore_reg_entry(entry);
    }
    if let Some(def_val) = fallback_default_dword(name) {
        return reg_ops::write_dword(root, path, name, def_val);
    }
    let synthetic = RegBackupEntry {
        root: root.to_string(),
        path: path.to_string(),
        name: name.to_string(),
        existed: false,
        prev_dword: None,
    };
    reg_ops::restore_reg_entry(&synthetic)
}

/// Reverts a single applied tweak using the original snapshot entry when available,
/// or restores the safe Windows default.
pub fn revert_single_tweak(id: &str) -> Result<ApplyResult, String> {
    let def = TWEAKS
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("{id}: không tồn tại"))?;

    let snap = snapshot::load_snapshot();
    let reg_backups = snap
        .as_ref()
        .map(|s| s.registry_entries.as_slice())
        .unwrap_or(&[]);
    let svc_backups = snap
        .as_ref()
        .map(|s| s.service_entries.as_slice())
        .unwrap_or(&[]);

    let mut failed = Vec::new();

    for (root, path, name, _) in def.reg_writes {
        if let Err(e) = revert_reg_target(root, path, name, reg_backups) {
            failed.push(format!("{}: {e}", def.name));
        }
    }

    for svc in def.disable_services {
        if let Some(entry) = svc_backups.iter().find(|s| s.name.eq_ignore_ascii_case(svc)) {
            if let Err(e) = svc_ops::restore_service(entry) {
                failed.push(format!("{svc}: {e}"));
            }
        } else if let Err(e) = svc_ops::set_service_mode(svc, "auto") {
            failed.push(format!("{svc}: {e}"));
        }
    }

    match def.dynamic_kind {
        Some("svchost_split") => {
            if let Err(e) = revert_reg_target("HKLM", SVCHOST_PATH, SVCHOST_KEY, reg_backups) {
                failed.push(format!("{}: {e}", def.name));
            }
        }
        Some("oem_on_demand") => {
            for entry in svc_backups {
                if !["SysMain", "DiagTrack", "XblAuthManager", "XblGameSave", "XboxNetApiSvc"]
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(&entry.name))
                {
                    if let Err(e) = svc_ops::restore_service(entry) {
                        failed.push(format!("{}: {e}", entry.name));
                    }
                }
            }
        }
        Some("hypervisor_off") => {
            let target = snap
                .as_ref()
                .and_then(|s| s.prev_hypervisor_launch.as_deref())
                .unwrap_or("auto");
            if let Err(e) = svc_ops::set_hypervisor_launch_type(target) {
                failed.push(format!("{}: {e}", def.name));
            }
        }
        Some("power_igpu_balance") => {
            if let Err(e) = hw_ops::apply_power_mode("default") {
                failed.push(format!("{}: {e}", def.name));
            }
        }
        Some("dual_gpu_pref") => {
            if let Some(s) = &snap {
                hw_ops::restore_dual_gpu_preferences(&s.gpu_pref_keys);
            }
        }
        Some("ntfs_last_access") => {
            let prev = snap
                .as_ref()
                .and_then(|s| s.prev_ntfs_last_access)
                .unwrap_or(false);
            if let Err(e) = hw_ops::set_ntfs_last_access(prev) {
                failed.push(format!("{}: {e}", def.name));
            }
        }
        _ => {}
    }

    Ok(ApplyResult {
        applied_ids: vec![def.id.to_string()],
        failed,
        reboot_required: def.requires_reboot,
        snapshot_path: snapshot::snapshot_file_path().to_string_lossy().to_string(),
    })
}
