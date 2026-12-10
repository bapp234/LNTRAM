use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ProcessMemInfo {
    pub name: String,
    pub count: u32,
    pub memory_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HardwareProfile {
    pub os_name: String,
    pub cpu_name: String,
    pub is_hybrid_cpu: bool,
    pub gpu_name: String,
    pub gpu_kind: String,
    pub has_dual_gpu: bool,
    pub power_mode: String,
    pub ram_slots: u32,
    pub disk_type: String,
    pub c_free_gb: f64,
    pub c_total_gb: f64,
    pub vbs_running: bool,
    pub sysmain_running: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemSnapshot {
    pub ram_used_mb: f64,
    pub ram_total_mb: f64,
    pub ram_used_pct: f64,
    pub total_processes: usize,
    pub is_admin: bool,
    pub app_version: String,
    pub hardware: HardwareProfile,
    pub top_processes: Vec<ProcessMemInfo>,
    pub alerts: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TweakStatus {
    pub id: String,
    pub name: String,
    pub category: String,
    pub profile: String,
    pub risk: String,
    pub est_ram_mb: u32,
    pub applied: bool,
    pub requires_admin: bool,
    pub requires_reboot: bool,
    pub description: String,
    pub limitation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegBackupEntry {
    pub root: String,
    pub path: String,
    pub name: String,
    pub existed: bool,
    pub prev_dword: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceBackupEntry {
    pub name: String,
    pub prev_start_type: String,
    pub was_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub created_at_unix: u64,
    pub ram_used_mb_before: f64,
    pub applied_tweak_ids: Vec<String>,
    pub registry_entries: Vec<RegBackupEntry>,
    pub service_entries: Vec<ServiceBackupEntry>,
    #[serde(default)]
    pub prev_hypervisor_launch: Option<String>,
    #[serde(default)]
    pub prev_power_tuned: bool,
    #[serde(default)]
    pub prev_ntfs_last_access: Option<bool>,
    #[serde(default)]
    pub gpu_pref_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyResult {
    pub applied_ids: Vec<String>,
    pub failed: Vec<String>,
    pub reboot_required: bool,
    pub snapshot_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupInfo {
    pub exists: bool,
    pub path: String,
    pub created_at_unix: u64,
    pub ram_used_mb_before: f64,
    pub tweak_count: usize,
    pub reg_count: usize,
    pub service_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    pub location: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceItem {
    pub name: String,
    pub status: String,
    pub start_type: String,
    pub note: String,
    pub can_toggle: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartupAndServices {
    pub startups: Vec<StartupItem>,
    pub services: Vec<ServiceItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DriveSpaceInfo {
    pub letter: String,
    pub free_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CleanTargetInfo {
    pub id: String,
    pub drive: String,
    pub label: String,
    pub path: String,
    pub note: String,
    pub default_checked: bool,
    pub files: u64,
    pub size_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CleanSummary {
    pub drives: Vec<DriveSpaceInfo>,
    pub targets: Vec<CleanTargetInfo>,
    pub total_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CleanRunResult {
    pub freed_mb: f64,
    pub deleted_files: u64,
    pub skipped_locked: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrimResult {
    pub mode: String,
    pub trimmed_count: u32,
    pub freed_mb: f64,
    pub ram_after_mb: f64,
}

fn default_trigger_mode() -> String {
    "threshold".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardConfig {
    pub enabled: bool,
    #[serde(default = "default_trigger_mode")]
    pub trigger_mode: String,
    pub threshold_pct: u32,
    pub cooldown_mins: u32,
    #[serde(default)]
    pub cooldown_secs: u32,
    pub mode: String,
    #[serde(default)]
    pub auto_runs: u32,
    #[serde(default)]
    pub last_auto_freed_mb: f64,
}

impl GuardConfig {
    pub fn effective_cooldown_secs(&self) -> u32 {
        if self.cooldown_secs > 0 {
            self.cooldown_secs.clamp(30, 3600)
        } else {
            (self.cooldown_mins.clamp(1, 60)) * 60
        }
    }
}

impl Default for GuardConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            trigger_mode: default_trigger_mode(),
            threshold_pct: 80,
            cooldown_mins: 1,
            cooldown_secs: 60,
            mode: "light".to_string(),
            auto_runs: 0,
            last_auto_freed_mb: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub download_url: Option<String>,
    pub release_notes: String,
    pub repo: String,
}
