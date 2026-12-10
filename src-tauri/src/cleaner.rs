use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::Disks;

use crate::models::{CleanRunResult, CleanSummary, CleanTargetInfo, DriveSpaceInfo};

struct CleanSpec {
    id: String,
    drive: String,
    label: String,
    path: PathBuf,
    note: String,
    default_checked: bool,
    filter_prefix: Option<&'static str>,
}

fn list_local_drives() -> Vec<DriveSpaceInfo> {
    let disks = Disks::new_with_refreshed_list();
    let mut drives = Vec::new();
    for d in disks.list() {
        let mp = d.mount_point().to_string_lossy().to_uppercase();
        if mp.len() >= 2 && mp.as_bytes()[1] == b':' {
            let letter = mp[..2].to_string();
            if !drives.iter().any(|x: &DriveSpaceInfo| x.letter == letter) {
                drives.push(DriveSpaceInfo {
                    letter,
                    free_gb: d.available_space() as f64 / (1024.0 * 1024.0 * 1024.0),
                    total_gb: d.total_space() as f64 / (1024.0 * 1024.0 * 1024.0),
                });
            }
        }
    }
    drives.sort_by(|a, b| a.letter.cmp(&b.letter));
    drives
}

fn build_clean_specs(drives: &[DriveSpaceInfo]) -> Vec<CleanSpec> {
    let mut specs = Vec::new();

    if let Ok(temp) = std::env::var("TEMP") {
        let drive = temp.get(..2).unwrap_or("C:").to_uppercase();
        specs.push(CleanSpec {
            id: "user_temp".into(),
            drive,
            label: "Tệp tạm người dùng (%TEMP%)".into(),
            path: PathBuf::from(temp),
            note: "An toàn — tự bỏ qua file đang dùng".into(),
            default_checked: true,
            filter_prefix: None,
        });
    }

    specs.push(CleanSpec {
        id: "win_temp".into(),
        drive: "C:".into(),
        label: "Tệp tạm hệ thống (Windows\\Temp)".into(),
        path: PathBuf::from(r"C:\Windows\Temp"),
        note: "An toàn — rác phát sinh từ cài đặt & Windows".into(),
        default_checked: true,
        filter_prefix: None,
    });

    specs.push(CleanSpec {
        id: "wu_cache".into(),
        drive: "C:".into(),
        label: "Cache Windows Update cũ".into(),
        path: PathBuf::from(r"C:\Windows\SoftwareDistribution\Download"),
        note: "An toàn — bộ cài cập nhật đã cài xong".into(),
        default_checked: true,
        filter_prefix: None,
    });

    specs.push(CleanSpec {
        id: "delivery_opt".into(),
        drive: "C:".into(),
        label: "Cache Delivery Optimization".into(),
        path: PathBuf::from(r"C:\Windows\SoftwareDistribution\DeliveryOptimization\Cache"),
        note: "An toàn — tệp chia sẻ bản cập nhật P2P".into(),
        default_checked: true,
        filter_prefix: None,
    });

    specs.push(CleanSpec {
        id: "wer_logs".into(),
        drive: "C:".into(),
        label: "Báo cáo lỗi Windows (WER)".into(),
        path: PathBuf::from(r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive"),
        note: "An toàn — lịch sử crash report cũ".into(),
        default_checked: true,
        filter_prefix: None,
    });

    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let local_path = PathBuf::from(&local);
        specs.push(CleanSpec {
            id: "dx_shader".into(),
            drive: "C:".into(),
            label: "DirectX Shader Cache".into(),
            path: local_path.join("D3DSCache"),
            note: "An toàn — Windows tự tạo lại khi cần".into(),
            default_checked: true,
            filter_prefix: None,
        });
        specs.push(CleanSpec {
            id: "thumb_cache".into(),
            drive: "C:".into(),
            label: "Thumbnail Cache (ảnh xem trước)".into(),
            path: local_path.join(r"Microsoft\Windows\Explorer"),
            note: "An toàn — chỉ xóa file thumbcache_*.db".into(),
            default_checked: true,
            filter_prefix: Some("thumbcache_"),
        });
        specs.push(CleanSpec {
            id: "crash_dumps".into(),
            drive: "C:".into(),
            label: "File CrashDumps ứng dụng".into(),
            path: local_path.join("CrashDumps"),
            note: "An toàn — file dump lỗi đã cũ".into(),
            default_checked: true,
            filter_prefix: None,
        });
        let chrome_cache = local_path.join(r"Google\Chrome\User Data\Default\Cache\Cache_Data");
        if chrome_cache.exists() {
            specs.push(CleanSpec {
                id: "chrome_cache".into(),
                drive: "C:".into(),
                label: "Cache trình duyệt Chrome".into(),
                path: chrome_cache,
                note: "Chỉ xóa cache ảnh/JS — giữ nguyên mật khẩu & cookie".into(),
                default_checked: false,
                filter_prefix: None,
            });
        }
        let edge_cache = local_path.join(r"Microsoft\Edge\User Data\Default\Cache\Cache_Data");
        if edge_cache.exists() {
            specs.push(CleanSpec {
                id: "edge_cache".into(),
                drive: "C:".into(),
                label: "Cache trình duyệt Edge".into(),
                path: edge_cache,
                note: "Chỉ xóa cache ảnh/JS — giữ nguyên mật khẩu & cookie".into(),
                default_checked: false,
                filter_prefix: None,
            });
        }
        let brave_cache = local_path.join(r"BraveSoftware\Brave-Browser\User Data\Default\Cache\Cache_Data");
        if brave_cache.exists() {
            specs.push(CleanSpec {
                id: "brave_cache".into(),
                drive: "C:".into(),
                label: "Cache trình duyệt Brave".into(),
                path: brave_cache,
                note: "Chỉ xóa cache ảnh/JS — giữ nguyên mật khẩu & cookie".into(),
                default_checked: false,
                filter_prefix: None,
            });
        }
        let vendor_shaders: &[(&str, &str, PathBuf)] = &[
            ("intel_shader", "Intel GPU Shader Cache", local_path.join(r"Intel\ShaderCache")),
            ("nvidia_dxcache", "NVIDIA DirectX Shader Cache", local_path.join(r"NVIDIA\DXCache")),
            ("nvidia_glcache", "NVIDIA OpenGL Shader Cache", local_path.join(r"NVIDIA\GLCache")),
            ("amd_dxcache", "AMD GPU Shader Cache", local_path.join(r"AMD\DxCache")),
        ];
        for (id, label, path) in vendor_shaders {
            if path.exists() {
                specs.push(CleanSpec {
                    id: (*id).into(),
                    drive: "C:".into(),
                    label: (*label).into(),
                    path: path.clone(),
                    note: "An toàn — giảm khựng hình do shader cũ, driver tự tạo lại".into(),
                    default_checked: true,
                    filter_prefix: None,
                });
            }
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let intel_low = PathBuf::from(profile).join(r"AppData\LocalLow\Intel\ShaderCache");
            if intel_low.exists() {
                specs.push(CleanSpec {
                    id: "intel_shader_low".into(),
                    drive: "C:".into(),
                    label: "Intel Shader Cache (LocalLow)".into(),
                    path: intel_low,
                    note: "An toàn — giảm khựng hình trên Intel UHD/Iris Xe".into(),
                    default_checked: true,
                    filter_prefix: None,
                });
            }
        }
    }

    // Multi-drive Recycle Bin scan across EVERY fixed drive (C:, D:, E:, ...)
    for drv in drives {
        let rb_path = PathBuf::from(format!("{}\\$Recycle.Bin", drv.letter));
        if rb_path.exists() {
            specs.push(CleanSpec {
                id: format!("recycle_{}", drv.letter.trim_end_matches(':').to_lowercase()),
                drive: drv.letter.clone(),
                label: format!("Thùng rác ổ {}", drv.letter),
                path: rb_path,
                note: "Xóa vĩnh viễn tệp đang nằm trong Thùng rác ổ này".into(),
                default_checked: false,
                filter_prefix: None,
            });
        }
    }

    specs
}

fn measure_dir(path: &Path, filter_prefix: Option<&str>) -> (u64, u64) {
    let mut files = 0u64;
    let mut bytes = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let fname = entry.file_name().to_string_lossy().to_lowercase();
        if fname == "desktop.ini" {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_file() {
            if let Some(pref) = filter_prefix {
                if !fname.starts_with(pref) {
                    continue;
                }
            }
            files += 1;
            bytes += meta.len();
        } else if meta.is_dir() && filter_prefix.is_none() {
            let (f, b) = measure_dir(&entry.path(), None);
            files += f;
            bytes += b;
        }
    }
    (files, bytes)
}

fn clean_dir_safe(path: &Path, filter_prefix: Option<&str>, depth: u32) -> (u64, u64, u64) {
    let mut deleted = 0u64;
    let mut freed_bytes = 0u64;
    let mut skipped = 0u64;

    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0, 0);
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let fname = entry.file_name().to_string_lossy().to_lowercase();
        if fname == "desktop.ini" {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_file() {
            if let Some(pref) = filter_prefix {
                if !fname.starts_with(pref) {
                    continue;
                }
            }
            let len = meta.len();
            if fs::remove_file(&p).is_ok() {
                deleted += 1;
                freed_bytes += len;
            } else {
                skipped += 1;
            }
        } else if meta.is_dir() && filter_prefix.is_none() {
            let (d, b, s) = clean_dir_safe(&p, None, depth + 1);
            deleted += d;
            freed_bytes += b;
            skipped += s;
            // Keep top-level SID folders inside $Recycle.Bin intact
            let in_recycle_root = depth == 0 && path.to_string_lossy().contains("$Recycle.Bin");
            if !in_recycle_root {
                let _ = fs::remove_dir(&p);
            }
        }
    }
    (deleted, freed_bytes, skipped)
}

pub fn scan_junk() -> CleanSummary {
    let drives = list_local_drives();
    let specs = build_clean_specs(&drives);
    let mut targets = Vec::new();
    let mut total_bytes = 0u64;

    // Parallel scan across targets using std::thread::scope for fast Rust speed
    let results: Vec<(CleanSpec, u64, u64)> = std::thread::scope(|s| {
        let handles: Vec<_> = specs
            .into_iter()
            .map(|spec| {
                s.spawn(move || {
                    let (files, bytes) = measure_dir(&spec.path, spec.filter_prefix);
                    (spec, files, bytes)
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });

    for (spec, files, bytes) in results {
        total_bytes += bytes;
        targets.push(CleanTargetInfo {
            id: spec.id,
            drive: spec.drive,
            label: spec.label,
            path: spec.path.to_string_lossy().to_string(),
            note: spec.note,
            default_checked: spec.default_checked,
            files,
            size_mb: bytes as f64 / (1024.0 * 1024.0),
        });
    }

    CleanSummary {
        drives,
        targets,
        total_mb: total_bytes as f64 / (1024.0 * 1024.0),
    }
}

pub fn run_clean(ids: Vec<String>) -> CleanRunResult {
    let drives = list_local_drives();
    let specs = build_clean_specs(&drives);
    let mut total_deleted = 0u64;
    let mut total_freed = 0u64;
    let mut total_skipped = 0u64;

    for spec in specs {
        if !ids.iter().any(|x| x == &spec.id) {
            continue;
        }
        let (d, b, s) = clean_dir_safe(&spec.path, spec.filter_prefix, 0);
        total_deleted += d;
        total_freed += b;
        total_skipped += s;
    }

    CleanRunResult {
        freed_mb: total_freed as f64 / (1024.0 * 1024.0),
        deleted_files: total_deleted,
        skipped_locked: total_skipped,
    }
}
