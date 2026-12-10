use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::OnceLock;
use winreg::enums::*;
use winreg::RegKey;

use crate::models::RegBackupEntry;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
static ADMIN_CACHE: OnceLock<bool> = OnceLock::new();

pub fn is_elevated_admin() -> bool {
    *ADMIN_CACHE.get_or_init(|| {
        let out = Command::new("net")
            .args(["session"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        matches!(out, Ok(o) if o.status.success())
    })
}

fn open_root(root: &str) -> Result<RegKey, String> {
    match root {
        "HKCU" => Ok(RegKey::predef(HKEY_CURRENT_USER)),
        "HKLM" => Ok(RegKey::predef(HKEY_LOCAL_MACHINE)),
        _ => Err(format!("Unsupported registry root: {root}")),
    }
}

pub fn read_dword(root: &str, path: &str, name: &str) -> Option<u32> {
    let hive = open_root(root).ok()?;
    let key = hive.open_subkey(path).ok()?;
    key.get_value::<u32, _>(name).ok()
}

pub fn backup_reg_dword(root: &str, path: &str, name: &str) -> RegBackupEntry {
    let prev = read_dword(root, path, name);
    RegBackupEntry {
        root: root.to_string(),
        path: path.to_string(),
        name: name.to_string(),
        existed: prev.is_some(),
        prev_dword: prev,
    }
}

pub fn write_dword(root: &str, path: &str, name: &str, value: u32) -> Result<(), String> {
    let hive = open_root(root)?;
    let key = match hive.open_subkey_with_flags(path, KEY_SET_VALUE) {
        Ok(k) => k,
        Err(_) => hive
            .create_subkey_with_flags(path, KEY_SET_VALUE)
            .map(|(k, _)| k)
            .map_err(|e| format!("Reg open/create {root}\\{path}: {e}"))?,
    };
    key.set_value(name, &value)
        .map_err(|e| format!("Reg write {root}\\{path}\\{name}: {e}"))
}

pub fn relaunch_as_admin() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Không lấy được đường dẫn exe: {e}"))?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let ps_cmd = format!("Start-Process -FilePath '{}' -Verb RunAs", exe_str);
    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Không gọi được UAC: {e}"))?;
    if !status.success() {
        return Err("Người dùng đã hủy UAC hoặc không nâng quyền được.".to_string());
    }
    Ok(())
}

pub fn restore_reg_entry(entry: &RegBackupEntry) -> Result<(), String> {
    let hive = open_root(&entry.root)?;
    if entry.existed {
        if let Some(val) = entry.prev_dword {
            return write_dword(&entry.root, &entry.path, &entry.name, val);
        }
    } else if let Ok(key) = hive.open_subkey_with_flags(&entry.path, KEY_SET_VALUE) {
        let _ = key.delete_value(&entry.name);
    }
    Ok(())
}
