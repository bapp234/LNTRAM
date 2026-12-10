use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Once;
use sysinfo::{ProcessesToUpdate, System};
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
    "msmpeng",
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

fn trim_idle_user_working_sets(sys: &System) -> u32 {
    let fg_pid = foreground_pid();
    let self_pid = std::process::id();
    let mut trimmed = 0u32;

    for (pid, proc_info) in sys.processes() {
        let raw_pid = pid.as_u32();
        if raw_pid <= 4 || raw_pid == fg_pid || raw_pid == self_pid {
            continue;
        }
        if proc_info.memory() < 20 * 1024 * 1024 {
            continue;
        }
        let raw_name = proc_info.name().to_string_lossy().to_lowercase();
        let name = raw_name.strip_suffix(".exe").unwrap_or(&raw_name);
        if PROTECTED_PROCS.contains(&name) {
            continue;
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
                }
                CloseHandle(handle);
            }
        }
    }
    trimmed
}

/// Light trim: trims idle background working sets (>=20MB) + purges low-priority standby cache only.
pub fn trim_light() -> TrimResult {
    ensure_memory_privileges();
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let before_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);

    let trimmed = trim_idle_user_working_sets(&sys);
    let _ = call_memory_list_cmd(MEMORY_PURGE_LOW_PRIORITY_STANDBY);

    sys.refresh_memory();
    let after_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    TrimResult {
        mode: "light".to_string(),
        trimmed_count: trimmed,
        freed_mb: (before_mb - after_mb).max(0.0),
        ram_after_mb: after_mb,
    }
}

/// Deep clean (RAMMap equivalent): Empty Working Sets -> Flush File Cache -> Flush Modified -> Purge Standby.
pub fn trim_deep_rammap() -> TrimResult {
    ensure_memory_privileges();
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let before_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);

    let mut steps_ok = 0u32;
    if call_memory_list_cmd(MEMORY_EMPTY_WORKING_SETS) {
        steps_ok += 1;
    } else {
        steps_ok += trim_idle_user_working_sets(&sys);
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

    sys.refresh_memory();
    let after_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    TrimResult {
        mode: "deep".to_string(),
        trimmed_count: steps_ok,
        freed_mb: (before_mb - after_mb).max(0.0),
        ram_after_mb: after_mb,
    }
}
