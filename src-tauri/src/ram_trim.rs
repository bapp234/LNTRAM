use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Once;
use std::time::Duration;
use sysinfo::{MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SET_QUOTA,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::models::TrimResult;

const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;
const MEMORY_EMPTY_WORKING_SETS: u32 = 2;
const MEMORY_FLUSH_MODIFIED_LIST: u32 = 3;
const MEMORY_PURGE_STANDBY_LIST: u32 = 4;
const MEMORY_PURGE_LOW_PRIORITY_STANDBY: u32 = 5;

#[link(name = "ntdll")]
extern "system" {
    fn NtSetSystemInformation(
        system_information_class: u32,
        system_information: *mut c_void,
        system_information_length: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn SetSystemFileCacheSize(
        minimum_file_cache_size: usize,
        maximum_file_cache_size: usize,
        flags: u32,
    ) -> i32;
}

const PROTECTED_PROCS: &[&str] = &[
    "system",
    "registry",
    "memory compression",
    "smss",
    "csrss",
    "wininit",
    "services",
    "lsass",
    "winlogon",
    "dwm",
    "sihost",
    "shellhost",
    "svchost",
    "fontdrvhost",
    "explorer",
    "shellexperiencehost",
    "startmenuexperiencehost",
    "textinputhost",
    "searchhost",
    "searchapp",
    "runtimebroker",
    "msedgewebview2",
    "applicationframehost",
    "ctfmon",
    "unikeynt",
    "evkey",
    "evkey64",
    "msmpeng",
    "mpdefendercoreservice",
    "securityhealthservice",
    "audiodg",
    "win-lean",
    "winlean",
    "lntram",
];

static PRIV_INIT: Once = Once::new();

fn enable_privilege(name: &str) {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return;
        }
        let mut luid = LUID {
            LowPart: 0,
            HighPart: 0,
        };
        if LookupPrivilegeValueW(null_mut(), wide.as_ptr(), &mut luid) != 0 {
            let tp = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            AdjustTokenPrivileges(token, 0, &tp, 0, null_mut(), null_mut());
        }
        CloseHandle(token);
    }
}

fn ensure_memory_privileges() {
    PRIV_INIT.call_once(|| {
        enable_privilege("SeDebugPrivilege");
        enable_privilege("SeProfileSingleProcessPrivilege");
        enable_privilege("SeIncreaseQuotaPrivilege");
    });
}

fn call_memory_list_cmd(cmd: u32) -> bool {
    let mut val = cmd;
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            (&mut val as *mut u32).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        )
    };
    status == 0
}

fn foreground_pid() -> u32 {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return 0;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid
    }
}

fn normalize_proc_name(raw: &str) -> String {
    let lower = raw.to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

fn is_protected_name(name: &str) -> bool {
    name.starts_with("lntram") || name.starts_with("win-lean") || PROTECTED_PROCS.contains(&name)
}

fn fast_refresh_ram(sys: &mut System) {
    sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
}

fn fast_refresh_proc_mem(sys: &mut System) {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );
}

fn trim_idle_user_working_sets(sys: &System, min_bytes: u64, trim_idle_fg_children: bool) -> u32 {
    let fg_pid = foreground_pid();
    let self_pid = std::process::id();
    let fg_family = if fg_pid > 4 {
        sys.process(Pid::from_u32(fg_pid))
            .map(|p| normalize_proc_name(&p.name().to_string_lossy()))
            .filter(|n| !n.is_empty())
    } else {
        None
    };

    let mut trimmed = 0u32;
    for (pid, proc_info) in sys.processes() {
        let raw_pid = pid.as_u32();
        if raw_pid <= 4 || raw_pid == fg_pid || raw_pid == self_pid {
            continue;
        }
        if proc_info.memory() < min_bytes {
            continue;
        }
        let name = normalize_proc_name(&proc_info.name().to_string_lossy());
        if is_protected_name(&name) {
            continue;
        }
        // Protect active foreground app; optionally trim idle (0% CPU) sibling tabs (e.g. hidden Chrome tabs)
        if fg_family.as_deref() == Some(name.as_str()) {
            if !trim_idle_fg_children || proc_info.cpu_usage() > 0.5 {
                continue;
            }
        }
        unsafe {
            let handle = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                0,
                raw_pid,
            );
            if !handle.is_null() {
                if K32EmptyWorkingSet(handle) != 0 {
                    trimmed += 1;
                    if trimmed % 12 == 0 {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
                CloseHandle(handle);
            }
        }
    }
    trimmed
}

/// Light trim: trims idle background working sets (>=12MB) + idle hidden sibling tabs + standby cache.
pub fn trim_light() -> TrimResult {
    ensure_memory_privileges();
    let mut sys = System::new();
    fast_refresh_ram(&mut sys);
    fast_refresh_proc_mem(&mut sys);
    let before_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);

    let trimmed = trim_idle_user_working_sets(&sys, 12 * 1024 * 1024, true);
    let _ = call_memory_list_cmd(MEMORY_PURGE_LOW_PRIORITY_STANDBY);
    let _ = call_memory_list_cmd(MEMORY_PURGE_STANDBY_LIST);

    fast_refresh_ram(&mut sys);
    let after_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    TrimResult {
        mode: "light".to_string(),
        trimmed_count: trimmed,
        freed_mb: (before_mb - after_mb).max(0.0),
        ram_after_mb: after_mb,
    }
}

/// Smooth deep trim for Auto-Guard: trims background apps & idle sibling tabs (>=6MB)
/// + purges Standby lists, without global Modified flush that causes SSD freezes.
pub fn trim_auto_deep() -> TrimResult {
    ensure_memory_privileges();
    let mut sys = System::new();
    fast_refresh_ram(&mut sys);
    fast_refresh_proc_mem(&mut sys);
    let before_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);

    let mut steps_ok = trim_idle_user_working_sets(&sys, 6 * 1024 * 1024, true);
    if call_memory_list_cmd(MEMORY_PURGE_LOW_PRIORITY_STANDBY) {
        steps_ok += 1;
    }
    if call_memory_list_cmd(MEMORY_PURGE_STANDBY_LIST) {
        steps_ok += 1;
    }

    fast_refresh_ram(&mut sys);
    let after_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    TrimResult {
        mode: "deep".to_string(),
        trimmed_count: steps_ok,
        freed_mb: (before_mb - after_mb).max(0.0),
        ram_after_mb: after_mb,
    }
}

/// Manual Deep clean (RAMMap equivalent): Empty Working Sets -> Flush File Cache -> Flush Modified -> Purge Standby.
pub fn trim_deep_rammap() -> TrimResult {
    ensure_memory_privileges();
    let mut sys = System::new();
    fast_refresh_ram(&mut sys);
    let before_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);

    let mut steps_ok = 0u32;
    if call_memory_list_cmd(MEMORY_EMPTY_WORKING_SETS) {
        steps_ok += 1;
    } else {
        fast_refresh_proc_mem(&mut sys);
        steps_ok += trim_idle_user_working_sets(&sys, 8 * 1024 * 1024, true);
    }
    unsafe {
        if SetSystemFileCacheSize(usize::MAX, usize::MAX, 0) != 0 {
            steps_ok += 1;
        }
    }
    if call_memory_list_cmd(MEMORY_FLUSH_MODIFIED_LIST) {
        steps_ok += 1;
    }
    if call_memory_list_cmd(MEMORY_PURGE_STANDBY_LIST) {
        steps_ok += 1;
    }

    fast_refresh_ram(&mut sys);
    let after_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    TrimResult {
        mode: "deep".to_string(),
        trimmed_count: steps_ok,
        freed_mb: (before_mb - after_mb).max(0.0),
        ram_after_mb: after_mb,
    }
}
