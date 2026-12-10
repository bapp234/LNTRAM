use std::fs;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::models::{DiskMapEntry, DiskMapResult};

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn is_reparse_point(meta: &fs::Metadata) -> bool {
    (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

fn measure_tree(path: &Path, depth: u32) -> (u64, u64) {
    if depth > 48 {
        return (0, 0);
    }
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    let mut files = 0u64;
    let mut bytes = 0u64;

    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if is_reparse_point(&meta) {
            continue;
        }
        if meta.is_file() {
            files += 1;
            bytes = bytes.saturating_add(meta.len());
        } else if meta.is_dir() {
            let (f, b) = measure_tree(&entry.path(), depth + 1);
            files += f;
            bytes = bytes.saturating_add(b);
        }
    }
    (files, bytes)
}

fn normalize_root(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        return PathBuf::from(format!("{trimmed}\\"));
    }
    PathBuf::from(trimmed)
}

/// Multi-threaded Rust folder space analyzer (Mini WizTree): scans immediate children
/// of `root_path` in parallel (skipping reparse points/symlinks) and returns Top 25 heaviest items.
pub fn scan_disk_map(root_path: &str) -> Result<DiskMapResult, String> {
    let root = normalize_root(root_path);
    if !root.exists() || !root.is_dir() {
        return Err(format!("Đường dẫn không tồn tại hoặc không phải thư mục: {}", root.display()));
    }

    let entries = fs::read_dir(&root)
        .map_err(|e| format!("Không đọc được thư mục {}: {e}", root.display()))?;

    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    let mut direct_files: Vec<(String, PathBuf, u64)> = Vec::new();

    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if is_reparse_point(&meta) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        if meta.is_dir() {
            dirs.push((name, path));
        } else if meta.is_file() {
            direct_files.push((name, path, meta.len()));
        }
    }

    // Parallel fan-out across immediate subdirectories using bounded worker chunks
    let worker_count = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 8))
        .unwrap_or(4);
    let chunk_size = (dirs.len() / worker_count).max(1);

    let dir_results: Vec<(String, PathBuf, u64, u64)> = std::thread::scope(|s| {
        let mut handles = Vec::new();
        for chunk in dirs.chunks(chunk_size) {
            handles.push(s.spawn(move || {
                let mut local = Vec::with_capacity(chunk.len());
                for (name, path) in chunk {
                    let (f, b) = measure_tree(path, 0);
                    local.push((name.clone(), path.clone(), f, b));
                }
                local
            }));
        }
        let mut all = Vec::new();
        for h in handles {
            if let Ok(part) = h.join() {
                all.extend(part);
            }
        }
        all
    });

    let mut items: Vec<(String, String, bool, u64, u64)> = Vec::new();
    let mut total_bytes = 0u64;

    for (name, path, files, bytes) in dir_results {
        total_bytes = total_bytes.saturating_add(bytes);
        if bytes > 0 {
            items.push((name, path.to_string_lossy().to_string(), true, files, bytes));
        }
    }
    for (name, path, bytes) in direct_files {
        total_bytes = total_bytes.saturating_add(bytes);
        if bytes >= 1024 * 1024 {
            items.push((name, path.to_string_lossy().to_string(), false, 1, bytes));
        }
    }

    items.sort_by(|a, b| b.4.cmp(&a.4));
    items.truncate(25);

    let total_f = total_bytes.max(1) as f64;
    let mapped: Vec<DiskMapEntry> = items
        .into_iter()
        .map(|(name, path, is_dir, files, bytes)| DiskMapEntry {
            name,
            path,
            is_dir,
            files,
            size_mb: bytes as f64 / (1024.0 * 1024.0),
            pct: (bytes as f64 / total_f) * 100.0,
        })
        .collect();

    let parent_path = root
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .filter(|s| !s.is_empty());

    Ok(DiskMapResult {
        root_path: root.to_string_lossy().to_string(),
        parent_path,
        total_gb: total_bytes as f64 / (1024.0 * 1024.0 * 1024.0),
        entries: mapped,
    })
}

pub fn open_in_explorer(target_path: &str) -> Result<(), String> {
    let p = PathBuf::from(target_path);
    if !p.exists() {
        return Err("Đường dẫn không còn tồn tại.".to_string());
    }
    let mut cmd = Command::new("explorer.exe");
    if p.is_file() {
        cmd.arg(format!("/select,{}", p.to_string_lossy()));
    } else {
        cmd.arg(&p);
    }
    cmd.creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Không mở được Explorer: {e}"))
}
