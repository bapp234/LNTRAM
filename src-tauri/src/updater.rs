use std::fs;
use std::os::windows::process::CommandExt;
use std::process::Command;

use serde_json::Value;

use crate::models::UpdateCheckResult;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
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

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn encode_ps_utf16le_base64(script: &str) -> String {
    let mut utf16 = Vec::with_capacity(script.len() * 2);
    for u in script.encode_utf16() {
        utf16.extend_from_slice(&u.to_le_bytes());
    }
    encode_base64(&utf16)
}

fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

pub fn check_github_update() -> Result<UpdateCheckResult, String> {
    let repo = DEFAULT_GITHUB_REPO.to_string();
    let current = env!("CARGO_PKG_VERSION").to_string();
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
        return Err(format!("GitHub: {msg}"));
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

/// Downloads latest LNTRAM.exe, validates PE "MZ" header, then launches a UTF-16LE PowerShell
/// updater that:
/// 1. Waits cleanly for this PID to exit (no race).
/// 2. Normalizes filename to `LNTRAM.exe` in-place (cleaning up stale versioned exe names).
/// 3. Preserves & repoints ALL Desktop / Start Menu shortcuts (.lnk) and Task Scheduler autostart
///    so shortcuts are NEVER deleted or broken (even on Vietnamese Unicode user paths).
pub fn download_and_apply_update(download_url: &str) -> Result<(), String> {
    if !download_url.starts_with("https://github.com/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("URL tải bản cập nhật không thuộc tên miền GitHub hợp lệ.".to_string());
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Không xác định được file exe hiện tại: {e}"))?;
    let target_exe = current_exe.with_file_name("LNTRAM.exe");
    let temp_dir = std::env::temp_dir();
    let payload_exe = temp_dir.join("lntram_update_payload.exe");
    let payload_str = payload_exe.to_string_lossy().to_string();

    let status = Command::new("curl.exe")
        .args([
            "-sS",
            "-L",
            "--max-time",
            "120",
            "-H",
            "User-Agent: LNTRAM-Updater",
            "-o",
            &payload_str,
            download_url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Lỗi tải bản cập nhật: {e}"))?;

    if !status.success() {
        let _ = fs::remove_file(&payload_exe);
        return Err("Tải file cập nhật thất bại.".to_string());
    }

    let bytes = fs::read(&payload_exe).map_err(|e| format!("Không đọc được file mới: {e}"))?;
    if bytes.len() < 512 * 1024 || &bytes[..2] != b"MZ" {
        let _ = fs::remove_file(&payload_exe);
        return Err("File tải về không phải tệp .exe hợp lệ (hủy cập nhật).".to_string());
    }

    let pid = std::process::id();
    let cur_ps = ps_escape(&current_exe.to_string_lossy());
    let dst_ps = ps_escape(&target_exe.to_string_lossy());
    let src_ps = ps_escape(&payload_str);
    let work_dir = target_exe
        .parent()
        .map(|p| ps_escape(&p.to_string_lossy()))
        .unwrap_or_default();

    let ps_script = format!(
        r#"
$oldPid = {pid}
$src = '{src_ps}'
$cur = '{cur_ps}'
$dst = '{dst_ps}'
$dir = '{work_dir}'
Wait-Process -Id $oldPid -Timeout 12 -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 350
$copied = $false
for ($i = 0; $i -lt 25; $i++) {{
  try {{
    [System.IO.File]::Copy($src, $dst, $true)
    $copied = $true
    break
  }} catch {{
    Start-Sleep -Milliseconds 350
  }}
}}
if ($copied) {{
  Remove-Item -LiteralPath $src -Force -ErrorAction SilentlyContinue
  if ($cur.ToLower() -ne $dst.ToLower() -and (Test-Path -LiteralPath $cur)) {{
    Remove-Item -LiteralPath $cur -Force -ErrorAction SilentlyContinue
  }}
  try {{
    $wsh = New-Object -ComObject WScript.Shell
    $roots = @(
      [Environment]::GetFolderPath('Desktop'),
      [Environment]::GetFolderPath('CommonDesktopDirectory'),
      (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs')
    ) | Where-Object {{ $_ -and (Test-Path $_) }}
    foreach ($r in $roots) {{
      Get-ChildItem -LiteralPath $r -Filter '*.lnk' -Recurse -ErrorAction SilentlyContinue | ForEach-Object {{
        try {{
          $sc = $wsh.CreateShortcut($_.FullName)
          $tp = ($sc.TargetPath + '').ToLower()
          if ($tp -like '*lntram*.exe') {{
            $sc.TargetPath = $dst
            $sc.WorkingDirectory = $dir
            $sc.IconLocation = "$dst,0"
            $sc.Save()
            if ($_.Name -match 'LNTRAM-v') {{
              $cleanName = Join-Path $_.DirectoryName 'LNTRAM.lnk'
              if (-not (Test-Path -LiteralPath $cleanName)) {{
                Rename-Item -LiteralPath $_.FullName -NewName 'LNTRAM.lnk' -ErrorAction SilentlyContinue
              }}
            }}
          }}
        }} catch {{}}
      }}
    }}
  }} catch {{}}
  $chk = schtasks /Query /TN 'LNTRAM_AutoStart' 2>$null
  if ($LASTEXITCODE -eq 0) {{
    schtasks /Create /TN 'LNTRAM_AutoStart' /TR "`"$dst`" --minimized" /SC ONLOGON /RL HIGHEST /F 2>$null | Out-Null
  }}
  Start-Process -FilePath $dst -WorkingDirectory $dir
}} else {{
  Start-Process -FilePath $cur -WorkingDirectory $dir
}}
"#
    );

    let encoded = encode_ps_utf16le_base64(&ps_script);
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Không khởi chạy được trình cập nhật: {e}"))?;

    Ok(())
}
