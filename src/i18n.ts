import { invoke } from "@tauri-apps/api/core";
import { CLEANER_EN, TWEAKS_EN, translateAlertEn } from "./i18n_data";
import type { CleanTargetInfo, TweakStatus } from "./types";

export type Lang = "vi" | "en";

const STORAGE_KEY = "lntram_lang";

const DICT: Record<Lang, Record<string, string>> = {
  vi: {
    tab_overview: "Tổng quan",
    tab_optimizer: "Tối ưu",
    tab_scheduler: "CPU & Freeze",
    tab_services: "App khởi động",
    tab_cleaner: "Dọn ổ đĩa",
    tab_backup: "Khôi phục",
    checking: "Đang kiểm tra",
    admin_ok: "Admin",
    admin_missing: "Chưa có Admin",
    btn_admin: "Chạy quyền Admin",
    btn_refresh: "Làm mới",
    mem_in_use: "Bộ nhớ đang dùng",
    ram_free_prefix: "Trống",
    btn_trim_light: "Giải phóng nhẹ",
    btn_trim_light_busy: "Đang giải phóng",
    btn_trim_deep: "Xả sâu (RAMMap)",
    btn_trim_deep_busy: "Đang xả sâu",
    target_title: "Ngưỡng tự xả Auto-Guard",
    guard_label: "Auto-Guard (Khay hệ thống, tắt WebView2 ~6 MB)",
    guard_trigger: "Kiểu",
    trig_ram: "Theo mức RAM",
    trig_timer: "Theo thời gian",
    guard_threshold: "Ngưỡng",
    guard_interval: "Lặp",
    guard_mode: "Mức",
    sec_unit: "giây",
    min_unit: "phút",
    mode_light: "Nhẹ",
    mode_deep: "Xả sâu",
    guard_off: "Đang tắt (0 MB nền)",
    hw_os: "Hệ điều hành",
    hw_gpu: "Đồ họa / GPU",
    hw_disk: "Ổ đĩa C:",
    hw_power: "Chế độ CPU / Nhiệt",
    pwr_default: "Mặc định",
    pwr_igpu: "Cân bằng iGPU",
    pwr_perf: "Hiệu năng",
    pwr_cool: "Mát máy (tắt Boost)",
    state_on: "Đang bật",
    state_running: "Đang chạy",
    state_off: "Đã tắt",
    hw_alerts: "Lưu ý phần cứng",
    top_apps: "Ứng dụng dùng nhiều RAM",
    procs_unit: "tiến trình",
    col_app: "Ứng dụng",
    col_procs: "Tiến trình",
    col_mem: "Bộ nhớ",
    prof_safe: "An toàn",
    prof_multi: "Cân bằng",
    prof_full: "Hiệu năng tối đa",
    cat_all: "Tất cả",
    cat_ram_sys: "RAM & Hệ thống",
    cat_gpu_vram: "iGPU & VRAM",
    cat_cpu_disk: "CPU & Ổ đĩa",
    cat_advanced: "Nâng cao",
    grp_toggle_all: "Chọn nhóm",
    grp_clear_all: "Bỏ nhóm",
    btn_widgets: "Tắt Widgets",
    btn_apply: "Áp dụng",
    btn_apply_busy: "Đang áp dụng",
    est_done: "Chưa chọn mục mới",
    est_prefix: "Ước tính",
    chip_applied: "Đã áp dụng",
    btn_revert: "Hoàn tác",
    chip_warn: "Cảnh báo",
    chip_reboot: "Cần Restart",
    chip_instant: "Ăn ngay",
    startup_head: "Tự khởi động cùng Windows",
    items_unit: "mục",
    col_name: "Tên",
    col_loc: "Nhánh",
    col_path: "Đường dẫn",
    startup_empty: "Không có ứng dụng tự khởi động nào.",
    btn_disable: "Tắt",
    svc_head: "Dịch vụ nền & OEM (bật/tắt lẻ)",
    col_svc: "Dịch vụ",
    col_status: "Trạng thái",
    col_start: "Khởi động",
    col_role: "Vai trò",
    btn_to_manual: "Chuyển Manual",
    btn_to_auto: "Bật Auto",
    all_drives: "Tất cả ổ",
    drive_prefix: "Ổ",
    not_scanned: "Chưa quét",
    btn_ssd_trim: "SSD TRIM",
    btn_winsxs: "Dọn WinSxS",
    btn_scan: "Quét rác",
    btn_scan_busy: "Đang quét",
    btn_clean: "Dọn mục đã chọn",
    btn_clean_busy: "Đang dọn",
    col_junk: "Hạng mục rác",
    col_drive: "Ổ đĩa",
    col_files: "Số file",
    col_size: "Dung lượng",
    clean_placeholder: 'Bấm "Quét rác" để kiểm tra toàn bộ các ổ đĩa.',
    clean_found: "Phát hiện",
    clean_empty: "Không có hạng mục rác nào trên ổ",
    backup_head: "Bản sao lưu gốc",
    backup_empty: "Chưa có bản sao lưu. Bản sao lưu tự tạo khi bạn áp dụng tối ưu lần đầu.",
    ram_before: "RAM trước tối ưu",
    ram_now: "RAM hiện tại",
    backed_up: "Đã sao lưu",
    btn_restore: "Khôi phục nguyên bản",
    btn_restore_busy: "Đang khôi phục",
    upd_head: "Cập nhật phần mềm",
    upd_desc: "Tự động kiểm tra và tải bản mới từ GitHub Releases.",
    btn_upd_busy: "Đang kiểm tra",
    btn_install_now: "Cài đặt ngay",
    loading: "Đang tải...",
    sched_master: "Smart CPU Scheduler (Tự động ưu tiên cửa sổ đang dùng, ~0% CPU)",
    sched_k_bg: "App nền đang kiểm soát",
    sched_k_spike: "Chặn giật CPU (ProBalance)",
    sched_k_hybrid: "CPU Hybrid (P+E Core)",
    sched_k_boost: "Auto Game / Heavy Mode",
    sched_engines: "Các cơ chế thời gian thực (tự trả về gốc khi tắt app)",
    sched_eco_t: "Auto-EcoQoS + I/O Very Low cho app nền",
    sched_eco_d: "Hạ ưu tiên CPU & SSD của app nền để cửa sổ đang dùng luôn mượt; tự bảo vệ dwm.exe và âm thanh audiodg.exe.",
    sched_spike_t: "CPU Spike Guard (ProBalance mini)",
    sched_spike_d: "Tự hạ ưu tiên 10 giây nếu có tiến trình nền vọt trên 25% CPU liên tục 2 giây — chống đơ chuột và rè tiếng.",
    sched_ecore_t: "Ghim app nền sang E-Core (CPU Hybrid Gen 12+)",
    sched_ecore_d: "Đẩy tiến trình nền sang nhân tiết kiệm E-Core, giữ sạch nhân mạnh P-Core cho app chính.",
    sched_boost_t: "Auto Game / Heavy App Mode",
    sched_boost_d: "Tự chuyển sang chế độ Hiệu năng + xả nhẹ RAM 1 lần khi mở game/app nặng; đóng app tự trả về chế độ cũ.",
    sched_lists_head: "Danh sách tùy chỉnh (nhập tên tiến trình cách nhau bằng dấu phẩy)",
    sched_reset: "Mặc định",
    sched_save: "Lưu danh sách",
    sched_wl_lbl: "Whitelist miễn trừ (nhạc, call, quay màn hình, tải file — không bị giảm ưu tiên)",
    sched_ba_lbl: "Game & App nặng kích hoạt Auto Boost",
    net_title: "Mạng & DNS nhanh",
    dns_dhcp: "Mặc định (ISP)",
    freeze_head: "Smart Freeze (Đóng băng app nền khóa cứng RAM, bấm lại rã đông < 1ms)",
    freeze_resume_all: "Rã đông tất cả",
    freeze_idle_lbl: "Tự đóng băng sau",
    freeze_now: "Đóng băng ngay",
    freeze_save: "Lưu miễn trừ",
    freeze_exempt_lbl: "Miễn trừ không đóng băng (trình duyệt chính, nghe nhạc, call, tải file)",
    opt_autostart: "Chạy cùng Windows (ẩn khay)",
    uwp_head: "Gỡ App rác Windows cài sẵn (UWP Bloatware)",
    uwp_scan: "Quét app rác",
    uwp_remove: "Gỡ mục đã chọn",
    uwp_empty: 'Bấm "Quét app rác" để kiểm tra các ứng dụng cài sẵn có thể gỡ an toàn.',
    cmode_junk: "Dọn rác",
    cmode_map: "Phân tích thư mục (WizTree)",
    dm_scan: "Phân tích ngay",
    dm_up: "↑ Thư mục cha",
    dm_col_folder: "Thư mục / Tệp lớn nhất (Top 25)",
    dm_empty: 'Bấm "Phân tích ngay" để tìm thư mục chiếm nhiều dung lượng nhất.',
    preset_label: "Chế độ 1-Click",
    pre_office: "Văn phòng / Mát máy",
    pre_multi: "Đa nhiệm",
    pre_gaming: "Gaming",
    pre_battery: "Tiết kiệm Pin",
    col_quick: "Thao tác nhanh",
  },
  en: {
    tab_overview: "Overview",
    tab_optimizer: "Optimizer",
    tab_scheduler: "CPU & Freeze",
    tab_services: "Startup & Services",
    tab_cleaner: "Disk Cleaner",
    tab_backup: "Restore",
    checking: "Checking",
    admin_ok: "Admin",
    admin_missing: "No Admin",
    btn_admin: "Run as Admin",
    btn_refresh: "Refresh",
    mem_in_use: "Memory in use",
    ram_free_prefix: "Free",
    btn_trim_light: "Light Trim",
    btn_trim_light_busy: "Trimming",
    btn_trim_deep: "Deep Purge (RAMMap)",
    btn_trim_deep_busy: "Purging",
    target_title: "Auto-Guard threshold",
    guard_label: "Auto-Guard (System Tray, closes WebView2 ~6 MB)",
    guard_trigger: "Trigger",
    trig_ram: "By RAM %",
    trig_timer: "By Timer",
    guard_threshold: "Threshold",
    guard_interval: "Interval",
    guard_mode: "Mode",
    sec_unit: "s",
    min_unit: "min",
    mode_light: "Light",
    mode_deep: "Deep",
    guard_off: "Disabled (0 MB idle)",
    hw_os: "Operating System",
    hw_gpu: "Graphics / GPU",
    hw_disk: "Drive C:",
    hw_power: "CPU / Thermal Mode",
    pwr_default: "Default",
    pwr_igpu: "iGPU Balance",
    pwr_perf: "Performance",
    pwr_cool: "Cool (Boost Off)",
    state_on: "Enabled",
    state_running: "Running",
    state_off: "Disabled",
    hw_alerts: "Hardware Notes",
    top_apps: "Top Memory Processes",
    procs_unit: "processes",
    col_app: "Application",
    col_procs: "Processes",
    col_mem: "Memory",
    prof_safe: "Safe",
    prof_multi: "Balanced",
    prof_full: "Maximum",
    cat_all: "All",
    cat_ram_sys: "RAM & System",
    cat_gpu_vram: "iGPU & VRAM",
    cat_cpu_disk: "CPU & Disk",
    cat_advanced: "Advanced",
    grp_toggle_all: "Select group",
    grp_clear_all: "Clear group",
    btn_widgets: "Widgets Settings",
    btn_apply: "Apply",
    btn_apply_busy: "Applying",
    est_done: "No new tweaks selected",
    est_prefix: "Est.",
    chip_applied: "Applied",
    btn_revert: "Revert",
    chip_warn: "Caution",
    chip_reboot: "Reboot",
    chip_instant: "Instant",
    startup_head: "Windows Startup Apps",
    items_unit: "items",
    col_name: "Name",
    col_loc: "Source",
    col_path: "Command / Path",
    startup_empty: "No startup applications found.",
    btn_disable: "Disable",
    svc_head: "Background & OEM Services (individual toggle)",
    col_svc: "Service",
    col_status: "Status",
    col_start: "Startup",
    col_role: "Description",
    btn_to_manual: "Set Manual",
    btn_to_auto: "Set Auto",
    all_drives: "All Drives",
    drive_prefix: "Drive",
    not_scanned: "Not scanned",
    btn_ssd_trim: "SSD TRIM",
    btn_winsxs: "Clean WinSxS",
    btn_scan: "Scan Junk",
    btn_scan_busy: "Scanning",
    btn_clean: "Clean Selected",
    btn_clean_busy: "Cleaning",
    col_junk: "Category",
    col_drive: "Drive",
    col_files: "Files",
    col_size: "Size",
    clean_placeholder: 'Click "Scan Junk" to inspect all local drives.',
    clean_found: "Found",
    clean_empty: "No junk items found on drive",
    backup_head: "Original Snapshot Backup",
    backup_empty: "No backup yet. A snapshot is created automatically on your first Apply.",
    ram_before: "RAM Before",
    ram_now: "Current RAM",
    backed_up: "Backed Up",
    btn_restore: "Restore Defaults",
    btn_restore_busy: "Restoring",
    upd_head: "Software Update",
    upd_desc: "Automatically check and download the latest version from GitHub Releases.",
    btn_upd_busy: "Checking",
    btn_install_now: "Install Now",
    loading: "Loading...",
    sched_master: "Smart CPU Scheduler (Auto foreground boost, ~0% idle CPU)",
    sched_k_bg: "Managed Background",
    sched_k_spike: "CPU Spikes Caught",
    sched_k_hybrid: "Hybrid CPU (P+E)",
    sched_k_boost: "Auto Game / Heavy Mode",
    sched_engines: "Realtime Engines (auto-reverts all processes on exit)",
    sched_eco_t: "Auto-EcoQoS + I/O Very Low for Background Apps",
    sched_eco_d: "Throttles background CPU & disk I/O so your active window stays silky smooth; protects dwm.exe & audiodg.exe.",
    sched_spike_t: "CPU Spike Guard (ProBalance mini)",
    sched_spike_d: "Temporarily lowers background apps exceeding 25% CPU for 2s to eliminate mouse & audio stutter.",
    sched_ecore_t: "Pin Background Apps to E-Cores (Gen 12+ Hybrid CPUs)",
    sched_ecore_d: "Routes idle background processes to Efficiency cores, keeping Performance cores clear for active work.",
    sched_boost_t: "Auto Game / Heavy App Mode",
    sched_boost_d: "Automatically switches to Performance power + light RAM trim when a game/heavy app runs; restores on close.",
    sched_lists_head: "Custom Process Lists (comma-separated process names)",
    sched_reset: "Defaults",
    sched_save: "Save Lists",
    sched_wl_lbl: "Protected Whitelist (music, voice calls, recording, downloaders — never throttled)",
    sched_ba_lbl: "Games & Heavy Apps triggering Auto Boost",
    net_title: "Network & Fast DNS",
    dns_dhcp: "Default (ISP)",
    freeze_head: "Smart Freeze (Suspend idle apps to lock RAM, < 1ms auto-resume on click)",
    freeze_resume_all: "Resume All",
    freeze_idle_lbl: "Auto-freeze after",
    freeze_now: "Freeze Now",
    freeze_save: "Save Exempt",
    freeze_exempt_lbl: "Never freeze (main browsers, music, voice calls, downloaders)",
    opt_autostart: "Start with Windows (tray)",
    uwp_head: "Remove Preinstalled Bloatware (UWP Apps)",
    uwp_scan: "Scan Bloatware",
    uwp_remove: "Uninstall Selected",
    uwp_empty: 'Click "Scan Bloatware" to list removable preinstalled Windows apps.',
    cmode_junk: "Junk Cleaner",
    cmode_map: "Folder Space Analyzer (WizTree)",
    dm_scan: "Analyze Now",
    dm_up: "↑ Parent Folder",
    dm_col_folder: "Largest Folders / Files (Top 25)",
    dm_empty: 'Click "Analyze Now" to find the heaviest folders on this drive.',
    preset_label: "1-Click Presets",
    pre_office: "Office / Cool",
    pre_multi: "Multitask",
    pre_gaming: "Gaming",
    pre_battery: "Battery Saver",
    col_quick: "Quick Actions",
  },
};

function detectDefaultLang(): Lang {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved === "vi" || saved === "en") return saved;
  return navigator.language.toLowerCase().startsWith("vi") ? "vi" : "en";
}

let currentLang: Lang = detectDefaultLang();

export function getLang(): Lang {
  return currentLang;
}

export function isEn(): boolean {
  return currentLang === "en";
}

export function t(key: string): string {
  return DICT[currentLang][key] ?? DICT.vi[key] ?? key;
}

export function setLang(lang: Lang): void {
  currentLang = lang;
  localStorage.setItem(STORAGE_KEY, lang);
  applyStaticI18n();
  void invoke("set_tray_language", { lang }).catch(() => {});
}

export function applyStaticI18n(): void {
  document.documentElement.lang = currentLang;
  document.querySelectorAll<HTMLElement>("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n ?? "";
    if (key) el.textContent = t(key);
  });
  const targetMark = document.getElementById("ram-bar-target");
  if (targetMark) targetMark.title = t("target_title");

  const btnLang = document.getElementById("btn-lang");
  if (btnLang) {
    btnLang.textContent = currentLang === "vi" ? "EN" : "VI";
    btnLang.title = currentLang === "vi" ? "Switch to English" : "Chuyển sang Tiếng Việt";
  }
}

const CAT_EN: Record<string, string> = {
  "Giao diện": "UI & Shell",
  "Trình duyệt": "Browser",
  "Đồ họa / iGPU": "Graphics / iGPU",
  "Đồ họa / VRAM": "Graphics / VRAM",
  "CPU & Nhiệt": "CPU & Thermal",
  "Ổ đĩa": "Disk & SSD",
  "Hệ thống": "System",
  "Dịch vụ": "Services",
  "Nâng cao": "Advanced",
};

export function localizeTweak(tw: TweakStatus): TweakStatus {
  if (currentLang === "vi") return tw;
  const en = TWEAKS_EN[tw.id];
  const category = CAT_EN[tw.category] ?? tw.category;
  if (!en) return { ...tw, category };
  return { ...tw, category, name: en.name, description: en.description, limitation: en.limitation };
}

export function localizeCleanTarget(item: CleanTargetInfo): CleanTargetInfo {
  if (currentLang === "vi") return item;
  if (item.id.startsWith("recycle_")) {
    return {
      ...item,
      label: `Recycle Bin (${item.drive})`,
      note: "Permanently deletes files in this drive's Recycle Bin",
    };
  }
  const en = CLEANER_EN[item.id];
  return en ? { ...item, label: en.label, note: en.note } : item;
}

export function localizeAlert(msg: string): string {
  return currentLang === "en" ? translateAlertEn(msg) : msg;
}
