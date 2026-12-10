use winreg::enums::*;
use winreg::RegKey;

const SERVICES_ROOT: &str = r"SYSTEM\CurrentControlSet\Services";
/// Windows service type flag for packaged MSIX/Store services (ACL locked to StateRepository).
const SERVICE_PKG_FLAG: u32 = 0x200;

/// Safe-to-set-Manual OEM bloat, telemetry, and non-critical auto-start services across Win 10/11 brands.
const OEM_MANUAL_PATTERNS: &[&str] = &[
    // ASUS (never touches AsusPTPService touchpad)
    "asussystemanalysis",
    "asussystemdiagnosis",
    "asussoftwaremanager",
    "asusswitch",
    "asusappservice",
    "asusoptimization",
    // Dell
    "dellclientmanagementservice",
    "supportassistagent",
    "ddvcollectorsvcapi",
    "ddvdatacollector",
    "ddvrulesprocessor",
    // HP
    "hptouchpointanalyticsservice",
    "hpapphelpercap",
    "hpdiagscap",
    "hpsysinfocap",
    "hpnetworkcap",
    // Lenovo / Acer / MSI
    "lenovovantageservice",
    "imcontrollerservice",
    "aceruserexperienceimprovement",
    "msi_central_service",
    // GPU Companion UI & Telemetry (non-packaged only)
    "igccservice",
    "nvtelemetrycontainer",
    "amd crash defender service",
    // Office / SQL / Third-party updaters & telemetry
    "clicktorunsvc",
    "ssastelemetry",
    "sqltelemetry",
    "adobearmservice",
    "gupdate",
    "edgeupdate",
    "mapsbroker",
    "phonesvc",
];

/// Hard safety deny-list: NEVER touch core hardware, audio, touchpad, storage, network, or security.
const PROTECTED_KEYWORDS: &[&str] = &[
    "ptp", "touchpad", "synap", "elan", "audio", "rtk", "realtek", "dts", "dolby",
    "rstmw", "iastor", "nvme", "wlan", "dhcp", "dnscache", "windefend", "defender",
    "security", "mpssvc", "bfe", "rpc", "dcom", "plugplay", "power",
];

fn is_protected(name_lower: &str) -> bool {
    PROTECTED_KEYWORDS.iter().any(|kw| name_lower.contains(kw))
}

fn is_oem_bloat_candidate(name_lower: &str) -> bool {
    if is_protected(name_lower) {
        return false;
    }
    OEM_MANUAL_PATTERNS.iter().any(|pat| name_lower == *pat)
}

/// Pure-Rust Registry scan (< 5ms, zero PowerShell). Skips Store packaged services (Type & 0x200).
pub fn detect_auto_oem_services() -> Vec<String> {
    scan_oem_services(true)
}

/// Returns all installed non-packaged OEM/bloat services regardless of Start mode (for per-item toggling).
pub fn detect_all_oem_services() -> Vec<String> {
    scan_oem_services(false)
}

fn scan_oem_services(only_auto: bool) -> Vec<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(root) = hklm.open_subkey(SERVICES_ROOT) else {
        return Vec::new();
    };

    let mut found = Vec::new();
    for svc_name in root.enum_keys().flatten() {
        let lower = svc_name.to_lowercase();
        if !is_oem_bloat_candidate(&lower) {
            continue;
        }
        let Ok(svc_key) = root.open_subkey(&svc_name) else {
            continue;
        };
        if only_auto && svc_key.get_value::<u32, _>("Start").unwrap_or(99) != 2 {
            continue;
        }
        let svc_type = svc_key.get_value::<u32, _>("Type").unwrap_or(0);
        if (svc_type & SERVICE_PKG_FLAG) != 0 {
            continue;
        }
        let img = svc_key.get_value::<String, _>("ImagePath").unwrap_or_default();
        if img.to_lowercase().contains("windowsapps") {
            continue;
        }
        found.push(svc_name);
    }
    found.sort();
    found
}
