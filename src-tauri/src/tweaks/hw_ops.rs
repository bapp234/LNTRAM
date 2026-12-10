use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const SUB_PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
const PERF_BOOST_MODE: &str = "be337238-0d82-4146-a960-4f3749d470c7";
const PERF_EPP: &str = "36687f9e-e3a5-4dbf-b1dc-15eb381c50ef";
const GPU_CLASS_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
const GPU_PREF_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

#[derive(Debug, Clone)]
pub struct GpuProfile {
    pub gpu_name: String,
    pub gpu_kind: String,
    pub has_dual_gpu: bool,
}

fn is_virtual_adapter(lower: &str) -> bool {
    ["parsec", "virtual", "spacedesk", "idd", "citrix", "indirect", "mirror", "luminon"]
        .iter()
        .any(|k| lower.contains(k))
}

fn classify_adapter(lower: &str) -> &'static str {
    if lower.contains("microsoft basic") {
        return "none";
    }
    if lower.contains("nvidia")
        || lower.contains("geforce")
        || lower.contains("quadro")
        || lower.contains("rtx")
        || lower.contains("gtx")
        || lower.contains("radeon rx")
        || lower.contains("radeon pro")
        || lower.contains("arc a")
    {
        return "dgpu";
    }
    if lower.contains("intel") {
        return "igpu_intel";
    }
    if lower.contains("amd") || lower.contains("radeon") || lower.contains("vega") {
        return "igpu_amd";
    }
    "igpu_intel"
}

pub fn detect_gpu_profile() -> GpuProfile {
    let mut igpus: Vec<(String, &'static str)> = Vec::new();
    let mut dgpus: Vec<String> = Vec::new();
    let mut basic_found = false;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(root) = hklm.open_subkey_with_flags(GPU_CLASS_KEY, KEY_READ) {
        for idx in 0..16 {
            let sub = format!("{idx:04}");
            let Ok(k) = root.open_subkey_with_flags(&sub, KEY_READ) else {
                continue;
            };
            let Ok(desc) = k.get_value::<String, _>("DriverDesc") else {
                continue;
            };
            let name = desc.trim().to_string();
            if name.is_empty() {
                continue;
            }
            let lower = name.to_lowercase();
            if is_virtual_adapter(&lower) {
                continue;
            }
            match classify_adapter(&lower) {
                "none" => basic_found = true,
                "dgpu" => {
                    if !dgpus.iter().any(|x| x == &name) {
                        dgpus.push(name);
                    }
                }
                kind => {
                    if !igpus.iter().any(|(x, _)| x == &name) {
                        igpus.push((name, kind));
                    }
                }
            }
        }
    }

    if !igpus.is_empty() && !dgpus.is_empty() {
        GpuProfile {
            gpu_name: format!("{} + {}", igpus[0].0, dgpus[0]),
            gpu_kind: "hybrid".to_string(),
            has_dual_gpu: true,
        }
    } else if !dgpus.is_empty() {
        GpuProfile {
            gpu_name: dgpus[0].clone(),
            gpu_kind: "dgpu".to_string(),
            has_dual_gpu: false,
        }
    } else if !igpus.is_empty() {
        GpuProfile {
            gpu_name: igpus[0].0.clone(),
            gpu_kind: igpus[0].1.to_string(),
            has_dual_gpu: false,
        }
    } else {
        GpuProfile {
            gpu_name: if basic_found {
                "Microsoft Basic Display (CPU)".to_string()
            } else {
                "CPU-Only / Unknown GPU".to_string()
            },
            gpu_kind: "none".to_string(),
            has_dual_gpu: false,
        }
    }
}

pub fn detect_is_hybrid_cpu(cpu_brand: &str, logical_cores: usize) -> bool {
    let lower = cpu_brand.to_lowercase();
    let is_intel_hybrid = lower.contains("intel")
        && (lower.contains("12th")
            || lower.contains("13th")
            || lower.contains("14th")
            || lower.contains("core ultra")
            || lower.contains("-12")
            || lower.contains("-13")
            || lower.contains("-14"));
    is_intel_hybrid && logical_cores >= 8
}

fn power_mode_file() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("LNTRAM").join("power_mode.txt")
}

pub fn read_saved_power_mode() -> String {
    fs::read_to_string(power_mode_file())
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| matches!(s.as_str(), "default" | "igpu_balance" | "performance" | "cool"))
        .unwrap_or_else(|| "default".to_string())
}

fn save_power_mode(mode: &str) {
    let path = power_mode_file();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, mode);
}

fn run_powercfg(args: &[&str]) -> Result<(), String> {
    let out = Command::new("powercfg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("powercfg lỗi: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("powercfg thất bại ({:?})", args)
        } else {
            err
        });
    }
    Ok(())
}

/// Applies CPU Boost + Intel Speed Shift / AMD CPPC EPP tuning via powercfg.
pub fn apply_power_mode(mode: &str) -> Result<String, String> {
    let (norm, boost, epp_ac, epp_dc) = match mode {
        "igpu_balance" => ("igpu_balance", "4", "25", "55"),
        "performance" => ("performance", "2", "10", "35"),
        "cool" => ("cool", "0", "65", "75"),
        _ => ("default", "2", "50", "50"),
    };

    let _ = run_powercfg(&["/setacvalueindex", "SCHEME_CURRENT", SUB_PROCESSOR, PERF_BOOST_MODE, boost]);
    let _ = run_powercfg(&["/setdcvalueindex", "SCHEME_CURRENT", SUB_PROCESSOR, PERF_BOOST_MODE, boost]);
    let _ = run_powercfg(&["/setacvalueindex", "SCHEME_CURRENT", SUB_PROCESSOR, PERF_EPP, epp_ac]);
    let _ = run_powercfg(&["/setdcvalueindex", "SCHEME_CURRENT", SUB_PROCESSOR, PERF_EPP, epp_dc]);
    run_powercfg(&["/setactive", "SCHEME_CURRENT"])?;

    save_power_mode(norm);
    Ok(norm.to_string())
}

fn candidate_background_exes() -> Vec<String> {
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".to_string());
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();

    let raw = vec![
        format!(r"{pf}\Google\Chrome\Application\chrome.exe"),
        format!(r"{pf86}\Microsoft\Edge\Application\msedge.exe"),
        format!(r"{pf}\BraveSoftware\Brave-Browser\Application\brave.exe"),
        format!(r"{local}\Programs\Zalo\Zalo.exe"),
        format!(r"{local}\Discord\Update.exe"),
        format!(r"{local}\Microsoft\WindowsApps\Spotify.exe"),
    ];
    raw.into_iter().filter(|p| PathBuf::from(p).exists()).collect()
}

pub fn is_dual_gpu_pref_applied() -> bool {
    if !detect_gpu_profile().has_dual_gpu {
        return false;
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey_with_flags(GPU_PREF_KEY, KEY_READ) else {
        return false;
    };
    let exes = candidate_background_exes();
    !exes.is_empty()
        && exes.iter().all(|exe| {
            key.get_value::<String, _>(exe)
                .map(|v| v.contains("GpuPreference=1"))
                .unwrap_or(false)
        })
}

/// On dual-GPU (iGPU + dGPU) laptops, pins browsers/chat apps to Power Saving (iGPU) to reserve dGPU VRAM.
pub fn apply_dual_gpu_preferences() -> Result<Vec<String>, String> {
    if !detect_gpu_profile().has_dual_gpu {
        return Ok(Vec::new());
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey_with_flags(GPU_PREF_KEY, KEY_READ | KEY_SET_VALUE)
        .map_err(|e| format!("Mở UserGpuPreferences lỗi: {e}"))?;

    let mut added = Vec::new();
    for exe in candidate_background_exes() {
        if key.get_value::<String, _>(&exe).is_err() {
            key.set_value(&exe, &"GpuPreference=1;")
                .map_err(|e| format!("Ghi GPU Preference lỗi: {e}"))?;
            added.push(exe);
        }
    }
    Ok(added)
}

pub fn restore_dual_gpu_preferences(keys: &[String]) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey_with_flags(GPU_PREF_KEY, KEY_SET_VALUE) {
        for exe in keys {
            let _ = key.delete_value(exe);
        }
    }
}

pub fn is_ntfs_last_access_disabled() -> bool {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    hklm.open_subkey_with_flags(r"SYSTEM\CurrentControlSet\Control\FileSystem", KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<u32, _>("NtfsDisableLastAccessUpdate").ok())
        .map(|v| (v & 1) == 1)
        .unwrap_or(false)
}

pub fn set_ntfs_last_access(disable: bool) -> Result<(), String> {
    let arg = if disable { "1" } else { "0" };
    let out = Command::new("fsutil")
        .args(["behavior", "set", "disablelastaccess", arg])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("fsutil lỗi: {e}"))?;
    if !out.status.success() {
        return Err("Cần quyền Administrator để chỉnh NTFS LastAccess.".to_string());
    }
    Ok(())
}

pub fn run_ssd_trim() -> Result<String, String> {
    let out = Command::new("defrag")
        .args(["C:", "/L"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("defrag TRIM lỗi: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Không chạy được SSD TRIM (cần quyền Admin và ổ SSD).".to_string()
        } else {
            err
        });
    }
    Ok("Đã tối ưu TRIM ổ C: thành công.".to_string())
}

pub fn run_winsxs_cleanup() -> Result<String, String> {
    let out = Command::new("Dism.exe")
        .args(["/Online", "/Cleanup-Image", "/StartComponentCleanup"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("DISM lỗi: {e}"))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return Err(if msg.is_empty() {
            "DISM StartComponentCleanup thất bại (cần quyền Admin).".to_string()
        } else {
            format!("DISM báo lỗi: {}", msg.lines().last().unwrap_or("failed"))
        });
    }
    Ok("Đã dọn gọn kho thành phần Windows (WinSxS) thành công.".to_string())
}

pub fn is_pagefile_disabled() -> bool {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey_with_flags(
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
        KEY_READ,
    ) else {
        return false;
    };
    match key.get_value::<Vec<String>, _>("PagingFiles") {
        Ok(list) => list.iter().all(|s| s.trim().is_empty()),
        Err(_) => false,
    }
}
