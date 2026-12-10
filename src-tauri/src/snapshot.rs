use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::{BackupInfo, BackupSnapshot, RegBackupEntry, ServiceBackupEntry};

pub fn snapshot_file_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("LNTRAM").join("snapshot_origin.json")
}

pub fn load_snapshot() -> Option<BackupSnapshot> {
    let path = snapshot_file_path();
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str::<BackupSnapshot>(&content).ok()
}

pub fn get_backup_info() -> BackupInfo {
    let path = snapshot_file_path();
    let path_str = path.to_string_lossy().to_string();
    if let Some(snap) = load_snapshot() {
        BackupInfo {
            exists: true,
            path: path_str,
            created_at_unix: snap.created_at_unix,
            ram_used_mb_before: snap.ram_used_mb_before,
            tweak_count: snap.applied_tweak_ids.len(),
            reg_count: snap.registry_entries.len(),
            service_count: snap.service_entries.len(),
        }
    } else {
        BackupInfo {
            exists: false,
            path: path_str,
            created_at_unix: 0,
            ram_used_mb_before: 0.0,
            tweak_count: 0,
            reg_count: 0,
            service_count: 0,
        }
    }
}

pub fn merge_and_save_snapshot(
    ram_used_mb_before: f64,
    new_tweak_ids: &[String],
    new_regs: Vec<RegBackupEntry>,
    new_svcs: Vec<ServiceBackupEntry>,
    prev_hypervisor: Option<String>,
) -> Result<String, String> {
    let path = snapshot_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Tạo thư mục backup lỗi: {e}"))?;
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut snap = load_snapshot().unwrap_or(BackupSnapshot {
        created_at_unix: now,
        ram_used_mb_before,
        applied_tweak_ids: Vec::new(),
        registry_entries: Vec::new(),
        service_entries: Vec::new(),
        prev_hypervisor_launch: None,
    });

    if snap.prev_hypervisor_launch.is_none() && prev_hypervisor.is_some() {
        snap.prev_hypervisor_launch = prev_hypervisor;
    }

    for id in new_tweak_ids {
        if !snap.applied_tweak_ids.contains(id) {
            snap.applied_tweak_ids.push(id.clone());
        }
    }

    for entry in new_regs {
        let already = snap.registry_entries.iter().any(|r| {
            r.root == entry.root && r.path == entry.path && r.name == entry.name
        });
        if !already {
            snap.registry_entries.push(entry);
        }
    }

    for svc in new_svcs {
        let already = snap.service_entries.iter().any(|s| s.name == svc.name);
        if !already {
            snap.service_entries.push(svc);
        }
    }

    let json = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("Ghi snapshot lỗi: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

pub fn clear_snapshot_file() {
    let _ = fs::remove_file(snapshot_file_path());
}
