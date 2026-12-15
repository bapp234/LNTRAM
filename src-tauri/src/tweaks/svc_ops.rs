use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use winreg::enums::*;
use winreg::RegKey;

use crate::models::{ServiceBackupEntry, ServiceItem, StartupItem};
use crate::tweaks::oem_scanner;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const SERVICES_ROOT: &str = r"SYSTEM\CurrentControlSet\Services";
static HV_CACHE: OnceLock<Mutex<Option<String>>> = OnceLock::new();

/// Reads service Start type directly from Registry (< 0.1ms, zero PowerShell spawn).
pub fn read_service_start_type(name: &str) -> String {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = format!("{SERVICES_ROOT}\\{name}");
    let Ok(key) = hklm.open_subkey(&path) else {
        return "NotFound".to_string();
    };
    match key.get_value::<u32, _>("Start") {
        Ok(2) => "Auto".to_string(),
        Ok(3) => "Manual".to_string(),
        Ok(4) => "Disabled".to_string(),
        Ok(0) => "Boot".to_string(),
        Ok(1) => "System".to_string(),
        _ => "Unknown".to_string(),
    }
}

pub fn list_running_service_names() -> HashSet<String> {
    let mut running = HashSet::new();
    let out = Command::new("sc")
        .args(["query", "type=", "service", "state=", "active"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    if let Ok(o) = out {
        let text = String::from_utf8_lossy(&o.stdout);
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("SERVICE_NAME:") {
                running.insert(rest.trim().to_lowercase());
            }
        }
    }
    running
}

pub fn query_service_fast(name: &str, running_set: &HashSet<String>) -> (String, String) {
    let start_type = read_service_start_type(name);
    if start_type == "NotFound" {
        return ("NotFound".to_string(), "NotFound".to_string());
    }
    let status = if running_set.contains(&name.to_lowercase()) {
        "Running".to_string()
    } else {
        "Stopped".to_string()
    };
    (status, start_type)
}

pub fn backup_service(name: &str, running_set: &HashSet<String>) -> ServiceBackupEntry {
    let (status, start_mode) = query_service_fast(name, running_set);
    ServiceBackupEntry {
        name: name.to_string(),
        prev_start_type: start_mode,
        was_running: status.eq_ignore_ascii_case("Running"),
    }
}

pub fn set_service_mode(name: &str, mode: &str) -> Result<(), String> {
    let start_arg = match mode.to_lowercase().as_str() {
        "auto" => "auto",
        "manual" | "demand" => "demand",
        "disabled" => "disabled",
        _ => return Err(format!("Chế độ không hợp lệ: {mode}")),
    };
    let cfg = Command::new("sc")
        .args(["config", name, "start=", start_arg])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("sc config {name}: {e}"))?;
    if !cfg.status.success() {
        return Err(format!("Không đổi được {name} sang {mode} (cần Admin)"));
    }
    if start_arg == "auto" {
        let _ = Command::new("sc")
            .args(["start", name])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    } else {
        let _ = Command::new("sc")
            .args(["stop", name])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
    Ok(())
}

pub fn disable_service(name: &str) -> Result<(), String> {
    set_service_mode(name, "disabled")
}

pub fn set_service_manual(name: &str) -> Result<(), String> {
    set_service_mode(name, "demand")
}

pub fn restore_service(entry: &ServiceBackupEntry) -> Result<(), String> {
    let start_arg = match entry.prev_start_type.to_lowercase().as_str() {
        "auto" | "automatic" => "auto",
        "disabled" => "disabled",
        _ => "demand",
    };
    let cfg = Command::new("sc")
        .args(["config", &entry.name, "start=", start_arg])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("sc restore {}: {e}", entry.name))?;
    if !cfg.status.success() {
        return Err(format!("Không khôi phục được {}", entry.name));
    }
    if entry.was_running {
        let _ = Command::new("sc")
            .args(["start", &entry.name])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
    Ok(())
}

pub fn read_hypervisor_launch_type() -> String {
    let cell = HV_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cell.lock() {
        if let Some(cached) = guard.as_ref() {
            return cached.clone();
        }
    }
    let mut result = "Auto".to_string();
    let out = Command::new("bcdedit")
        .args(["/enum", "{current}"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    if let Ok(o) = out {
        let text = String::from_utf8_lossy(&o.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.to_lowercase().starts_with("hypervisorlaunchtype") {
                if let Some(val) = trimmed.split_whitespace().last() {
                    result = val.to_string();
                    break;
                }
            }
        }
    }
    if let Ok(mut guard) = cell.lock() {
        *guard = Some(result.clone());
    }
    result
}

pub fn set_hypervisor_launch_type(mode: &str) -> Result<(), String> {
    let clean = match mode.to_lowercase().as_str() {
        "off" => "off",
        _ => "auto",
    };
    let out = Command::new("bcdedit")
        .args(["/set", "hypervisorlaunchtype", clean])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("bcdedit: {e}"))?;
    if !out.status.success() {
        return Err("bcdedit thất bại (cần quyền Admin).".to_string());
    }
    let cell = HV_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = cell.lock() {
        *guard = Some(if clean == "off" { "Off" } else { "Auto" }.to_string());
    }
    Ok(())
}

fn startup_folder_path(location: &str) -> Option<std::path::PathBuf> {
    match location {
        "Folder-User" => std::env::var("APPDATA").ok().map(|a| {
            std::path::PathBuf::from(a).join(r"Microsoft\Windows\Start Menu\Programs\Startup")
        }),
        "Folder-All" => Some(std::path::PathBuf::from(
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Startup",
        )),
        _ => None,
    }
}

pub fn list_startup_items() -> Vec<StartupItem> {
    let mut items = Vec::new();
    let run_path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let wow_path = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";

    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(run_path) {
        for (name, val) in key.enum_values().flatten() {
            items.push(StartupItem { name, command: val.to_string(), location: "HKCU".to_string() });
        }
    }
    if let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(run_path) {
        for (name, val) in key.enum_values().flatten() {
            items.push(StartupItem { name, command: val.to_string(), location: "HKLM".to_string() });
        }
    }
    if let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(wow_path) {
        for (name, val) in key.enum_values().flatten() {
            items.push(StartupItem { name, command: val.to_string(), location: "HKLM32".to_string() });
        }
    }
    for loc in ["Folder-User", "Folder-All"] {
        if let Some(dir) = startup_folder_path(loc) {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let fname = entry.file_name().to_string_lossy().to_string();
                    if fname.eq_ignore_ascii_case("desktop.ini") {
                        continue;
                    }
                    items.push(StartupItem {
                        name: fname,
                        command: entry.path().to_string_lossy().to_string(),
                        location: loc.to_string(),
                    });
                }
            }
        }
    }
    items
}

pub fn remove_startup_item(location: &str, name: &str) -> Result<(), String> {
    let run_path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let wow_path = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";

    if let Some(dir) = startup_folder_path(location) {
        let target = dir.join(name);
        return std::fs::remove_file(&target)
            .map_err(|e| format!("Không xóa được shortcut '{name}': {e}"));
    }

    let (hive, path) = match location {
        "HKCU" => (RegKey::predef(HKEY_CURRENT_USER), run_path),
        "HKLM" => (RegKey::predef(HKEY_LOCAL_MACHINE), run_path),
        "HKLM32" => (RegKey::predef(HKEY_LOCAL_MACHINE), wow_path),
        _ => return Err("Vị trí không hợp lệ".to_string()),
    };
    let key = hive
        .open_subkey_with_flags(path, KEY_SET_VALUE)
        .map_err(|e| format!("Cần quyền Admin cho {location}: {e}"))?;
    key.delete_value(name)
        .map_err(|e| format!("Không tắt được '{name}': {e}"))
}

pub fn list_tracked_services() -> Vec<ServiceItem> {
    let running_set = list_running_service_names();
    let mut list = Vec::new();
    let core_targets = [
        ("SysMain", "Nạp sẵn app vào RAM (hay làm đầy RAM máy 4–8GB)"),
        ("DiagTrack", "Telemetry gửi dữ liệu Microsoft"),
        ("WSearch", "Lập chỉ mục tìm kiếm ổ đĩa"),
        ("Spooler", "Hàng đợi máy in"),
        ("XblAuthManager", "Đăng nhập Xbox nền"),
        ("XblGameSave", "Đồng bộ lưu game Xbox nền"),
    ];
    for (name, note) in core_targets {
        let (status, start_type) = query_service_fast(name, &running_set);
        if start_type != "NotFound" {
            list.push(ServiceItem {
                name: name.to_string(),
                status,
                start_type,
                note: note.to_string(),
                can_toggle: true,
            });
        }
    }
    for oem in oem_scanner::detect_all_oem_services() {
        if list.iter().any(|s| s.name.eq_ignore_ascii_case(&oem)) {
            continue;
        }
        let (status, start_type) = query_service_fast(&oem, &running_set);
        list.push(ServiceItem {
            name: oem,
            status,
            start_type,
            note: "Dịch vụ OEM / ứng dụng phụ (chuyển Manual khi không cần)".to_string(),
            can_toggle: true,
        });
    }
    list
}
