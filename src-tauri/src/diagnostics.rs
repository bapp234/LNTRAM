use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sysinfo::{CpuRefreshKind, DiskKind, Disks, MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::models::{DiagnosticIssue, DiagnosticReport, ProcessBottleneck};
use crate::tweaks::{hw_ops, reg_ops, svc_ops};

/// Chạy quét chẩn đoán nhanh (~1.2s) để phát hiện nguyên nhân gây đơ lag & ngốn RAM.
pub fn run_system_diagnostics() -> DiagnosticReport {
    let mut sys = System::new();

    // Mẫu 1: khởi tạo bộ đếm CPU & Process
    sys.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
    sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );

    // Chờ ngắn để đo delta CPU chính xác thay vì đọc tức thời (luôn = 0%)
    std::thread::sleep(Duration::from_millis(900));

    // Mẫu 2: đọc số liệu thực tế
    sys.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
    sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );

    let ram_used_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    let ram_total_mb = (sys.total_memory().max(1)) as f64 / (1024.0 * 1024.0);
    let ram_used_pct = (ram_used_mb / ram_total_mb) * 100.0;
    let cpu_avg_pct = sys.global_cpu_usage();
    let num_cpus = sys.cpus().len().max(1) as f32;
    let total_processes = sys.processes().len();

    let (disk_type, c_free_gb) = probe_c_disk();
    let startup_count = svc_ops::list_startup_items().len();
    let is_admin = reg_ops::is_elevated_admin();

    let top_processes = collect_top_processes(&sys, num_cpus);
    let (health_score, issues) = analyze_bottlenecks(
        ram_used_pct,
        ram_total_mb / 1024.0,
        cpu_avg_pct,
        &disk_type,
        c_free_gb,
        startup_count,
        &top_processes,
    );

    let scanned_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    DiagnosticReport {
        scanned_at_ms,
        health_score,
        ram_used_mb,
        ram_total_mb,
        ram_used_pct,
        cpu_avg_pct,
        disk_type,
        c_free_gb,
        total_processes,
        startup_count,
        is_admin,
        issues,
        top_processes,
    }
}

fn probe_c_disk() -> (String, f64) {
    let disks = Disks::new_with_refreshed_list();
    for d in disks.list() {
        if d.mount_point().to_string_lossy().to_uppercase().starts_with("C:") {
            let free_gb = d.available_space() as f64 / (1024.0 * 1024.0 * 1024.0);
            let dtype = match d.kind() {
                DiskKind::HDD => "HDD",
                DiskKind::SSD => "SSD",
                _ => "Unknown",
            };
            return (dtype.to_string(), free_gb);
        }
    }
    ("SSD".to_string(), 0.0)
}

fn collect_top_processes(sys: &System, num_cpus: f32) -> Vec<ProcessBottleneck> {
    let mut grouped: HashMap<String, (u32, u64, f32)> = HashMap::new();
    for p in sys.processes().values() {
        let raw = p.name().to_string_lossy().to_lowercase();
        let name = raw.strip_suffix(".exe").unwrap_or(&raw).to_string();
        if name.is_empty() {
            continue;
        }
        let entry = grouped.entry(name).or_insert((0, 0, 0.0));
        entry.0 += 1;
        entry.1 += p.memory();
        entry.2 += p.cpu_usage() / num_cpus;
    }

    let mut list: Vec<ProcessBottleneck> = grouped
        .into_iter()
        .map(|(name, (count, mem, cpu))| ProcessBottleneck {
            name,
            count,
            memory_mb: mem as f64 / (1024.0 * 1024.0),
            cpu_pct: cpu,
        })
        .collect();

    list.sort_by(|a, b| {
        let score_a = a.memory_mb + (a.cpu_pct as f64 * 40.0);
        let score_b = b.memory_mb + (b.cpu_pct as f64 * 40.0);
        score_b.total_cmp(&score_a)
    });
    list.truncate(12);
    list
}

/// Phân tích số liệu hệ thống và chấm điểm sức khỏe (0..=100).
fn analyze_bottlenecks(
    ram_used_pct: f64,
    ram_total_gb: f64,
    cpu_avg_pct: f32,
    disk_type: &str,
    c_free_gb: f64,
    startup_count: usize,
    top_processes: &[ProcessBottleneck],
) -> (u32, Vec<DiagnosticIssue>) {
    let mut score: i32 = 100;
    let mut issues: Vec<DiagnosticIssue> = Vec::new();

    // Kiểm tra nền tối thiểu để UI có dữ liệu ngay
    if ram_used_pct >= 85.0 {
        score -= 30;
        issues.push(DiagnosticIssue {
            id: "ram_critical".to_string(),
            category: "RAM".to_string(),
            severity: "critical".to_string(),
            title: format!("RAM đang quá tải ({:.0}% / {:.0} GB)", ram_used_pct, ram_total_gb),
            detail: "Mức RAM cao buộc Windows đẩy dữ liệu sang Pagefile trên ổ đĩa, gây khựng khi chuyển cửa sổ.".to_string(),
            recommendation: "Đóng bớt tab/app nền hoặc dùng Smart Trim (không xóa Standby List).".to_string(),
        });
    } else if ram_used_pct >= 72.0 {
        score -= 15;
        issues.push(DiagnosticIssue {
            id: "ram_high".to_string(),
            category: "RAM".to_string(),
            severity: "warning".to_string(),
            title: format!("RAM sử dụng khá cao ({:.0}%)", ram_used_pct),
            detail: "Các ứng dụng nền đang chiếm phần lớn bộ nhớ trống.".to_string(),
            recommendation: "Kiểm tra danh sách tiến trình ngốn RAM bên dưới.".to_string(),
        });
    }

    if hw_ops::is_pagefile_disabled() {
        score -= 20;
        issues.push(DiagnosticIssue {
            id: "pagefile_off".to_string(),
            category: "RAM".to_string(),
            severity: "critical".to_string(),
            title: "Pagefile đang bị tắt".to_string(),
            detail: "Tắt Pagefile dễ làm văng ứng dụng đột ngột và gây nghẽn bộ nhớ ảo.".to_string(),
            recommendation: "Bật lại Pagefile do Windows tự quản lý.".to_string(),
        });
    }

     let cpu_culprit = top_processes.iter().find(|p| p.cpu_pct >= 25.0);

    if cpu_avg_pct >= 80.0 {
        score -= 25;

        let detail = match cpu_culprit {
            Some(p) => format!(
                "Process {} đang dùng {:.1}% CPU, là thủ phạm chính gây quá tải.",
                p.name, p.cpu_pct
            ),
            None => "CPU quá tải nhưng không có process đơn lẻ nào vượt 25%, tải đang chia đều cho nhiều tiến trình.".to_string(),
        };

        issues.push(DiagnosticIssue {
            id: "cpu_critical".to_string(),
            category: "CPU".to_string(),
            severity: "critical".to_string(),
            title: format!("CPU đang quá tải ({:.0}%)", cpu_avg_pct),
            detail,
            recommendation: "Đóng hoặc giới hạn process ngốn CPU nhất, kiểm tra tab trình duyệt và extension.".to_string(),
        });
    } else if cpu_avg_pct >= 55.0 {
        score -= 12;

        let detail = match cpu_culprit {
            Some(p) => format!(
                "Process {} đang dùng {:.1}% CPU, chiếm phần lớn tải hiện tại.",
                p.name, p.cpu_pct
            ),
            None => "CPU đang cao do nhiều tiến trình nền cùng hoạt động.".to_string(),
        };

        issues.push(DiagnosticIssue {
            id: "cpu_high".to_string(),
            category: "CPU".to_string(),
            severity: "warning".to_string(),
            title: format!("CPU sử dụng khá cao ({:.0}%)", cpu_avg_pct),
            detail,
            recommendation: "Kiểm tra danh sách tiến trình ngốn CPU bên dưới.".to_string(),
        });
    }

    // Bước 2: Ổ đĩa C:
    if disk_type == "HDD" {
        score -= 15;
        issues.push(DiagnosticIssue {
            id: "disk_hdd".to_string(),
            category: "Disk".to_string(),
            severity: "warning".to_string(),
            title: "Ổ C: đang dùng HDD".to_string(),
            detail: "HDD đọc/ghi chậm làm Pagefile và cache ứng dụng bị nghẽn, gây đơ khi mở hoặc chuyển app.".to_string(),
            recommendation: "Cân nhắc tắt SysMain, hoặc nâng cấp SSD NVMe cho ổ C:.".to_string(),
        });
    }

    if c_free_gb > 0.0 && c_free_gb < 15.0 {
        score -= 20;
        issues.push(DiagnosticIssue {
            id: "disk_c_full".to_string(),
            category: "Disk".to_string(),
            severity: "critical".to_string(),
            title: format!("Ổ C: sắp đầy (còn {:.1} GB)", c_free_gb),
            detail: "Ổ C: đầy làm Pagefile không có chỗ mở rộng, Windows dễ khựng và văng ứng dụng.".to_string(),
            recommendation: "Dọn ổ C: còn trống ít nhất 15–20 GB, xóa file tạm và app không dùng.".to_string(),
        });
    }

    // Bước 3: Startup
    if startup_count >= 10 {
        score -= 10;
        issues.push(DiagnosticIssue {
            id: "startup_many".to_string(),
            category: "Startup".to_string(),
            severity: "warning".to_string(),
            title: format!("Nhiều app khởi động cùng Windows ({})", startup_count),
            detail: "Quá nhiều app startup làm máy chậm sau khi đăng nhập và chiếm RAM nền.".to_string(),
            recommendation: "Tắt bớt app không cần thiết trong Startup apps.".to_string(),
        });
    }

    // Bước 4: Trạng thái ổn định
    if issues.is_empty() {
        issues.push(DiagnosticIssue {
            id: "system_ok".to_string(),
            category: "System".to_string(),
            severity: "ok".to_string(),
            title: "Hệ thống đang mượt".to_string(),
            detail: "Không phát hiện nghẽn RAM, CPU, ổ đĩa hay startup.".to_string(),
            recommendation: "Không cần tối ưu thêm.".to_string(),
        });
    }

    // Sort critical -> warning -> ok
    issues.sort_by_key(|issue| match issue.severity.as_str() {
        "critical" => 0,
        "warning" => 1,
        _ => 2,
    });

    (score.clamp(0, 100) as u32, issues)
}
