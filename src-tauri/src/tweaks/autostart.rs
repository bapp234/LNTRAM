use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicU8, Ordering};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TASK_NAME: &str = "LNTRAM_AutoStart";

// 0 = uncached, 1 = false, 2 = true
static AUTOSTART_CACHE: AtomicU8 = AtomicU8::new(0);

/// Checks whether the elevated ONLOGON Task Scheduler entry exists (cached after first check).
pub fn is_autostart_enabled() -> bool {
    match AUTOSTART_CACHE.load(Ordering::Relaxed) {
        1 => return false,
        2 => return true,
        _ => {}
    }
    let out = Command::new("schtasks")
        .args(["/Query", "/TN", TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let enabled = matches!(out, Ok(o) if o.status.success());
    AUTOSTART_CACHE.store(if enabled { 2 } else { 1 }, Ordering::Relaxed);
    enabled
}

/// Creates or removes a Windows Task Scheduler ONLOGON task with `/RL HIGHEST`
/// so elevated LNTRAM.exe boots cleanly straight into the ~6 MB tray without UAC prompt.
pub fn set_autostart(enable: bool) -> Result<bool, String> {
    if !enable {
        let _ = Command::new("schtasks")
            .args(["/Delete", "/TN", TASK_NAME, "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        AUTOSTART_CACHE.store(1, Ordering::Relaxed);
        return Ok(false);
    }

    let exe = std::env::current_exe()
        .map_err(|e| format!("Không xác định được đường dẫn LNTRAM.exe: {e}"))?;
    let exe_str = exe.to_string_lossy();
    let tr = format!("\"{exe_str}\" --minimized");

    let out = Command::new("schtasks")
        .args([
            "/Create",
            "/TN",
            TASK_NAME,
            "/TR",
            &tr,
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/F",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Không chạy được schtasks: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Cần quyền Administrator để bật Khởi động cùng Windows.".to_string()
        } else {
            err
        });
    }
    AUTOSTART_CACHE.store(2, Ordering::Relaxed);
    Ok(true)
}
