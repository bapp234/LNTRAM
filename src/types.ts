export interface ProcessMemInfo {
  name: string;
  count: number;
  memory_mb: number;
}

export interface HardwareProfile {
  os_name: string;
  cpu_name: string;
  is_hybrid_cpu: boolean;
  gpu_name: string;
  gpu_kind: string;
  has_dual_gpu: boolean;
  power_mode: string;
  ram_slots: number;
  disk_type: string;
  c_free_gb: number;
  c_total_gb: number;
  vbs_running: boolean;
  sysmain_running: boolean;
}

export interface SystemSnapshot {
  ram_used_mb: number;
  ram_total_mb: number;
  ram_used_pct: number;
  total_processes: number;
  is_admin: boolean;
  app_version: string;
  hardware: HardwareProfile;
  top_processes: ProcessMemInfo[];
  alerts: string[];
}

export interface LiveRamStats {
  ram_used_mb: number;
  ram_total_mb: number;
  ram_used_pct: number;
  guard_enabled: boolean;
  trigger_mode: "threshold" | "timer";
  threshold_pct: number;
  cooldown_secs: number;
  auto_runs: number;
  last_auto_freed_mb: number;
}

export interface TweakStatus {
  id: string;
  name: string;
  category: string;
  profile: string;
  risk: string;
  est_ram_mb: number;
  applied: boolean;
  requires_admin: boolean;
  requires_reboot: boolean;
  description: string;
  limitation: string;
}

export interface ApplyResult {
  applied_ids: string[];
  failed: string[];
  reboot_required: boolean;
  snapshot_path: string;
}

export interface BackupInfo {
  exists: boolean;
  path: string;
  created_at_unix: number;
  ram_used_mb_before: number;
  tweak_count: number;
  reg_count: number;
  service_count: number;
}

export interface StartupItem {
  name: string;
  command: string;
  location: string;
}

export interface ServiceItem {
  name: string;
  status: string;
  start_type: string;
  note: string;
  can_toggle: boolean;
}

export interface StartupAndServices {
  startups: StartupItem[];
  services: ServiceItem[];
}

export interface DriveSpaceInfo {
  letter: string;
  free_gb: number;
  total_gb: number;
}

export interface CleanTargetInfo {
  id: string;
  drive: string;
  label: string;
  path: string;
  note: string;
  default_checked: boolean;
  files: number;
  size_mb: number;
}

export interface CleanSummary {
  drives: DriveSpaceInfo[];
  targets: CleanTargetInfo[];
  total_mb: number;
}

export interface CleanRunResult {
  freed_mb: number;
  deleted_files: number;
  skipped_locked: number;
}

export interface TrimResult {
  mode: string;
  trimmed_count: number;
  freed_mb: number;
  ram_after_mb: number;
}

export interface GuardConfig {
  enabled: boolean;
  trigger_mode: "threshold" | "timer";
  threshold_pct: number;
  cooldown_mins: number;
  cooldown_secs: number;
  mode: string;
  auto_runs: number;
  last_auto_freed_mb: number;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  download_url: string | null;
  release_notes: string;
  repo: string;
}

export interface SchedulerConfig {
  enabled: boolean;
  eco_qos_bg: boolean;
  spike_guard: boolean;
  ecore_pin_bg: boolean;
  auto_boost_heavy: boolean;
  whitelist: string[];
  boost_apps: string[];
  throttled_count: number;
  spikes_caught: number;
  active_boost_app: string | null;
  hybrid_cpu_detected: boolean;
  e_core_count: number;
}

export interface FrozenAppInfo {
  name: string;
  pid_count: number;
  saved_mb: number;
}

export interface FreezeConfig {
  enabled: boolean;
  idle_mins: number;
  exempt: string[];
  frozen_apps: FrozenAppInfo[];
  total_saved_mb: number;
}

export interface NetworkStatus {
  adapter_name: string;
  current_dns: string;
  dns_preset: string;
  tcp_nodelay: boolean;
}

export interface DiskMapEntry {
  name: string;
  path: string;
  is_dir: boolean;
  files: number;
  size_mb: number;
  pct: number;
}

export interface DiskMapResult {
  root_path: string;
  parent_path: string | null;
  total_gb: number;
  entries: DiskMapEntry[];
}

export interface UwpAppItem {
  package: string;
  label_vi: string;
  label_en: string;
  note_vi: string;
  note_en: string;
  store_query: string;
}

export interface UwpRemoveResult {
  removed: string[];
  failed: string[];
}
