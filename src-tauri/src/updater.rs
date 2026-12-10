use std::fs;
use std::os::windows::process::CommandExt;
use std::process::Command;

use serde_json::Value;

use crate::models::UpdateCheckResult;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Đổi thành "username/ten-repo" sau khi bạn tạo repo GitHub và đăng Releases chứa WinLean.exe.
pub const DEFAULT_GITHUB_REPO: &str = "bapp234/LNTRAM";

fn parse_semver(ver: &str) -> (u32, u32, u32) {
    let clean = ver.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn is_newer(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

pub fn check_github_update() -> Result<UpdateCheckResult, String> {
    let repo = DEFAULT_GITHUB_REPO.to_string();
    let current = env!("CARGO_PKG_VERSION").to_string();

    if repo.contains("your-github-user") || !repo.contains('/') {
        return Err(
            "Chưa gắn repo GitHub phát hành (sửa DEFAULT_GITHUB_REPO trong updater.rs rồi build lại)."
                .to_string(),
        );
    }

    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let out = Command::new("curl.exe")
        .args([
            "-sS",
            "-L",
            "--max-time",
            "12",
            "-H",
            "User-Agent: LNTRAM-Updater",
            "-H",
            "Accept: application/vnd.github+json",
            &url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Không chạy được curl.exe: {e}"))?;

    if !out.status.success() {
        return Err("Không kết nối được GitHub Releases API.".to_string());
    }

    let json: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Phản hồi GitHub không hợp lệ: {e}"))?;

    if let Some(msg) = json.get("message").and_then(|v| v.as_str()) {
        return Err(format!("GitHub: {msg} (kiểm tra lại tên repo hoặc tạo Release trước)"));
    }

    let latest = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&current)
        .to_string();
    let release_notes = json
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(280)
        .collect::<String>();

    let download_url = json
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|arr| {
            arr.iter().find_map(|item| {
                let name = item.get("name")?.as_str()?.to_lowercase();
                if name.ends_with(".exe") {
                    item.get("browser_download_url")
                        .and_then(|u| u.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                }
            })
        });

    Ok(UpdateCheckResult {
        has_update: is_newer(&latest, &current) && download_url.is_some(),
        current_version: current,
        latest_version: latest,
        download_url,
        release_notes,
        repo,
    })
}

/// Downloads the new WinLean.exe from GitHub Release, validates PE "MZ" header, and launches a self-replace helper.
pub fn download_and_apply_update(download_url: &str) -> Result<(), String> {
    if !download_url.starts_with("https://github.com/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("URL tải bản cập nhật không thuộc tên miền GitHub hợp lệ.".to_string());
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Không xác định được file exe hiện tại: {e}"))?;
    let temp_dir = std::env::temp_dir();
    let new_exe = temp_dir.join("lntram_update_payload.exe");
    let new_exe_str = new_exe.to_string_lossy().to_string();

    let status = Command::new("curl.exe")
        .args([
            "-sS",
            "-L",
            "--max-time",
            "120",
            "-H",
            "User-Agent: LNTRAM-Updater",
            "-o",
            &new_exe_str,
            download_url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Lỗi tải bản cập nhật: {e}"))?;

    if !status.success() {
        let _ = fs::remove_file(&new_exe);
        return Err("Tải file cập nhật thất bại.".to_string());
    }

    let bytes = fs::read(&new_exe).map_err(|e| format!("Không đọc được file mới: {e}"))?;
    if bytes.len() < 512 * 1024 || &bytes[..2] != b"MZ" {
        let _ = fs::remove_file(&new_exe);
        return Err("File tải về không phải tệp .exe hợp lệ (hủy cập nhật).".to_string());
    }

    // Overwrite in-place via `copy /Y /B` (with UTF-8 chcp 65001 & retry loop) so the existing
    // NTFS File ID, Desktop/Start Menu shortcuts (.lnk), and Taskbar Pins stay 100% intact.
    let bat_path = temp_dir.join("lntram_self_update.cmd");
    let cur_str = current_exe.to_string_lossy();
    let script = format!(
        "@echo off\r\nchcp 65001 >nul\r\nset \"SRC={new_exe_str}\"\r\nset \"DST={cur_str}\"\r\nfor /L %%i in (1,1,24) do (\r\n  copy /Y /B \"%SRC%\" \"%DST%\" >nul 2>&1 && goto :done\r\n  ping -n 1 -w 400 127.0.0.1 >nul\r\n)\r\n:done\r\ndel /F /Q \"%SRC%\" >nul 2>&1\r\nstart \"\" \"%DST%\"\r\ndel \"%~f0\"\r\n"
    );
    fs::write(&bat_path, script).map_err(|e| format!("Không tạo được script cập nhật: {e}"))?;

    Command::new("cmd")
        .args(["/C", &bat_path.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Không khởi chạy được quá trình thay thế: {e}"))?;

    Ok(())
}
