use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::process::Command;

use crate::models::{UwpAppItem, UwpRemoveResult};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct UwpCatalogEntry {
    package: &'static str,
    label_vi: &'static str,
    label_en: &'static str,
    note_vi: &'static str,
    note_en: &'static str,
    store_query: &'static str,
}

/// Curated safe-to-remove Windows 10/11 UWP bloatware allowlist.
/// Strictly excludes Store, Settings, Calculator, Photos, Paint, Snipping Tool, Notepad, Terminal, Defender.
const UWP_CATALOG: &[UwpCatalogEntry] = &[
    UwpCatalogEntry {
        package: "Microsoft.Copilot",
        label_vi: "Microsoft Copilot",
        label_en: "Microsoft Copilot",
        note_vi: "Trợ lý AI chạy nền WebView2 ăn RAM",
        note_en: "Background WebView2 AI assistant",
        store_query: "Copilot",
    },
    UwpCatalogEntry {
        package: "Microsoft.BingNews",
        label_vi: "Microsoft News (Bing News)",
        label_en: "Microsoft News (Bing News)",
        note_vi: "Tin tức cài sẵn chạy nền",
        note_en: "Preinstalled background news app",
        store_query: "Microsoft News",
    },
    UwpCatalogEntry {
        package: "Microsoft.BingWeather",
        label_vi: "Thời tiết (Bing Weather)",
        label_en: "MSN Weather (Bing Weather)",
        note_vi: "App thời tiết mặc định chạy nền",
        note_en: "Preinstalled background weather app",
        store_query: "MSN Weather",
    },
    UwpCatalogEntry {
        package: "Microsoft.BingSearch",
        label_vi: "Bing Search Integration",
        label_en: "Bing Search Integration",
        note_vi: "Gói tìm kiếm web Bing cài sẵn",
        note_en: "Bundled Bing web search package",
        store_query: "Bing",
    },
    UwpCatalogEntry {
        package: "Clipchamp.Clipchamp",
        label_vi: "Clipchamp Video Editor",
        label_en: "Clipchamp Video Editor",
        note_vi: "Trình dựng video web cài sẵn trên Win 11",
        note_en: "Preinstalled Win 11 web video editor",
        store_query: "Clipchamp",
    },
    UwpCatalogEntry {
        package: "Microsoft.MicrosoftSolitaireCollection",
        label_vi: "Microsoft Solitaire Collection",
        label_en: "Microsoft Solitaire Collection",
        note_vi: "Game bài cài sẵn kèm quảng cáo",
        note_en: "Preinstalled ad-supported card game",
        store_query: "Solitaire",
    },
    UwpCatalogEntry {
        package: "MSTeams",
        label_vi: "Microsoft Teams (Bản cá nhân)",
        label_en: "Microsoft Teams (Personal)",
        note_vi: "Bản Teams mặc định Win 11 ăn RAM nền",
        note_en: "Bundled Win 11 Teams client",
        store_query: "Microsoft Teams",
    },
    UwpCatalogEntry {
        package: "Microsoft.GamingApp",
        label_vi: "Xbox App (GamingApp)",
        label_en: "Xbox App (GamingApp)",
        note_vi: "Chỉ cần nếu dùng Xbox Game Pass PC",
        note_en: "Only needed for Xbox Game Pass PC",
        store_query: "Xbox",
    },
    UwpCatalogEntry {
        package: "Microsoft.XboxGamingOverlay",
        label_vi: "Xbox Game Bar Overlay",
        label_en: "Xbox Game Bar Overlay",
        note_vi: "Lớp phủ quay màn hình Game Bar",
        note_en: "In-game overlay & background recorder",
        store_query: "Game Bar",
    },
    UwpCatalogEntry {
        package: "Microsoft.PowerAutomateDesktop",
        label_vi: "Power Automate Desktop",
        label_en: "Power Automate Desktop",
        note_vi: "Công cụ tự động hóa doanh nghiệp cài sẵn",
        note_en: "Preinstalled enterprise RPA tool",
        store_query: "Power Automate",
    },
    UwpCatalogEntry {
        package: "Microsoft.549981C3F5F10",
        label_vi: "Cortana (Cũ)",
        label_en: "Cortana (Legacy)",
        note_vi: "Trợ lý ảo cũ đã ngừng hỗ trợ",
        note_en: "Deprecated legacy voice assistant",
        store_query: "Cortana",
    },
    UwpCatalogEntry {
        package: "Microsoft.Getstarted",
        label_vi: "Microsoft Tips (Mẹo sử dụng)",
        label_en: "Microsoft Tips",
        note_vi: "App gợi ý hướng dẫn mặc định",
        note_en: "Bundled Windows tips app",
        store_query: "Microsoft Tips",
    },
    UwpCatalogEntry {
        package: "Microsoft.GetHelp",
        label_vi: "Get Help (Hỗ trợ Microsoft)",
        label_en: "Get Help",
        note_vi: "App gửi yêu cầu hỗ trợ Microsoft",
        note_en: "Microsoft support assistant app",
        store_query: "Get Help",
    },
    UwpCatalogEntry {
        package: "Microsoft.WindowsFeedbackHub",
        label_vi: "Feedback Hub",
        label_en: "Feedback Hub",
        note_vi: "App gửi báo lỗi & phản hồi về Microsoft",
        note_en: "Microsoft feedback & diagnostics app",
        store_query: "Feedback Hub",
    },
    UwpCatalogEntry {
        package: "Microsoft.YourPhone",
        label_vi: "Phone Link (Liên kết điện thoại)",
        label_en: "Phone Link",
        note_vi: "Đồng bộ điện thoại chạy nền (tắt nếu không dùng)",
        note_en: "Background phone sync (safe if unused)",
        store_query: "Phone Link",
    },
    UwpCatalogEntry {
        package: "Microsoft.MicrosoftOfficeHub",
        label_vi: "Microsoft 365 (Office Hub)",
        label_en: "Microsoft 365 (Office Hub)",
        note_vi: "App quảng bá Office 365 web (không xóa Word/Excel cài rời)",
        note_en: "Office 365 web launcher (does not touch desktop Office)",
        store_query: "Microsoft 365",
    },
    UwpCatalogEntry {
        package: "Microsoft.OutlookForWindows",
        label_vi: "Outlook (New — WebView2)",
        label_en: "Outlook (New — WebView2)",
        note_vi: "Bản Outlook mới chạy web cài sẵn trên Win 11",
        note_en: "Preinstalled WebView2 Outlook client",
        store_query: "Outlook for Windows",
    },
    UwpCatalogEntry {
        package: "Microsoft.Windows.DevHome",
        label_vi: "Dev Home",
        label_en: "Dev Home",
        note_vi: "Bảng điều khiển lập trình viên cài sẵn Win 11",
        note_en: "Preinstalled Win 11 Dev Home dashboard",
        store_query: "Dev Home",
    },
];

/// Lists installed safe-to-remove UWP bloatware packages on this machine.
pub fn scan_uwp_bloat() -> Result<Vec<UwpAppItem>, String> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-AppxPackage | Select-Object -ExpandProperty Name",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Không chạy được Get-AppxPackage: {e}"))?;

    if !out.status.success() {
        return Err("Không đọc được danh sách UWP AppX.".to_string());
    }

    let installed: HashSet<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut found = Vec::new();
    for entry in UWP_CATALOG {
        if installed.contains(&entry.package.to_lowercase()) {
            found.push(UwpAppItem {
                package: entry.package.to_string(),
                label_vi: entry.label_vi.to_string(),
                label_en: entry.label_en.to_string(),
                note_vi: entry.note_vi.to_string(),
                note_en: entry.note_en.to_string(),
                store_query: entry.store_query.to_string(),
            });
        }
    }
    Ok(found)
}

/// Removes selected UWP packages (strictly validated against UWP_CATALOG allowlist).
pub fn remove_uwp_packages(packages: Vec<String>) -> UwpRemoveResult {
    let mut removed = Vec::new();
    let mut failed = Vec::new();

    for req in packages {
        let Some(entry) = UWP_CATALOG
            .iter()
            .find(|c| c.package.eq_ignore_ascii_case(req.trim()))
        else {
            failed.push(format!("{req}: không nằm trong danh sách gỡ an toàn"));
            continue;
        };

        let ps = format!(
            "Get-AppxPackage -Name '{}' | Remove-AppxPackage -ErrorAction Stop",
            entry.package
        );
        let out = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        match out {
            Ok(o) if o.status.success() => removed.push(entry.package.to_string()),
            Ok(o) => {
                let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                let short = err.lines().next().unwrap_or("Remove-AppxPackage failed");
                failed.push(format!("{}: {short}", entry.label_en));
            }
            Err(e) => failed.push(format!("{}: {e}", entry.label_en)),
        }
    }

    UwpRemoveResult { removed, failed }
}
