use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TASK_NAME: &str = "LNTRAM_AutoStart";

/// Checks whether the elevated ONLOGON Task Scheduler entry exists.
pub fn is_autostart_enabled() -> bool {
    let out = Command::new("schtasks")
        .args(["/Query", "/TN", TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    matches!(out, Ok(o) if o.status.success())
}

/// Creates or removes a Windows Task Scheduler ONLOGON task with `/RL HIGHEST`
/// so elevated LNTRAM.exe boots cleanly straight into the ~6 MB tray without UAC prompt.
pub fn set_autostart(enable: bool) -> Result<bool, String> {
    if !enable {
        let _ = Command::new("schtasks")
            .args(["/Delete", "/TN", TASK_NAME, "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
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
    Ok(true)
}
