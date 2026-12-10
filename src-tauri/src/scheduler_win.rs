use std::ffi::c_void;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

const PROCESS_SET_INFORMATION: u32 = 0x0200;
const PROCESS_SUSPEND_RESUME: u32 = 0x0800;
const PROCESS_POWER_THROTTLING: u32 = 4;
const PROCESS_POWER_THROTTLING_CURRENT_VERSION: u32 = 1;
const PROCESS_POWER_THROTTLING_EXECUTION_SPEED: u32 = 1;
const PROCESS_IO_PRIORITY: u32 = 33;

pub const IO_PRIORITY_VERY_LOW: u32 = 0;
pub const IO_PRIORITY_NORMAL: u32 = 2;

pub const PRIORITY_NORMAL: u32 = 0x0000_0020;
pub const PRIORITY_BELOW_NORMAL: u32 = 0x0000_4000;
pub const PRIORITY_ABOVE_NORMAL: u32 = 0x0000_8000;

#[repr(C)]
struct ProcessPowerThrottlingState {
    version: u32,
    control_mask: u32,
    state_mask: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn SetProcessInformation(
        hprocess: HANDLE,
        process_information_class: u32,
        process_information: *const c_void,
        process_information_size: u32,
    ) -> i32;

    fn SetPriorityClass(hprocess: HANDLE, dw_priority_class: u32) -> i32;
    fn SetProcessAffinityMask(hprocess: HANDLE, dw_process_affinity_mask: usize) -> i32;
    fn GetSystemCpuSetInformation(
        information: *mut u8,
        buffer_length: u32,
        returned_length: *mut u32,
        process: HANDLE,
        flags: u32,
    ) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSetInformationProcess(
        process_handle: HANDLE,
        process_information_class: u32,
        process_information: *const c_void,
        process_information_length: u32,
    ) -> i32;
    fn NtSuspendProcess(process_handle: HANDLE) -> i32;
    fn NtResumeProcess(process_handle: HANDLE) -> i32;
}

#[derive(Debug, Clone, Copy)]
pub struct CpuTopology {
    pub has_hybrid_cores: bool,
    pub e_core_mask: usize,
    pub all_core_mask: usize,
    pub e_core_count: u32,
}

/// Probes real P-Core vs E-Core topology via Windows GetSystemCpuSetInformation API.
pub fn detect_cpu_topology() -> CpuTopology {
    let mut needed: u32 = 0;
    unsafe {
        GetSystemCpuSetInformation(null_mut(), 0, &mut needed, null_mut(), 0);
    }
    if needed == 0 || needed > 256 * 1024 {
        return CpuTopology {
            has_hybrid_cores: false,
            e_core_mask: 0,
            all_core_mask: 0,
            e_core_count: 0,
        };
    }

    let mut buf = vec![0u8; needed as usize];
    let mut returned: u32 = 0;
    let ok = unsafe {
        GetSystemCpuSetInformation(buf.as_mut_ptr(), needed, &mut returned, null_mut(), 0)
    };
    if ok == 0 || returned == 0 {
        return CpuTopology {
            has_hybrid_cores: false,
            e_core_mask: 0,
            all_core_mask: 0,
            e_core_count: 0,
        };
    }

    let mut entries: Vec<(u8, u8)> = Vec::new();
    let mut offset = 0usize;
    let limit = (returned as usize).min(buf.len());
    while offset + 20 <= limit {
        let size = u32::from_le_bytes([
            buf[offset],
            buf[offset + 1],
            buf[offset + 2],
            buf[offset + 3],
        ]) as usize;
        if size < 20 || offset + size > limit {
            break;
        }
        let info_type = u32::from_le_bytes([
            buf[offset + 4],
            buf[offset + 5],
            buf[offset + 6],
            buf[offset + 7],
        ]);
        let group = u16::from_le_bytes([buf[offset + 12], buf[offset + 13]]);
        let logical_idx = buf[offset + 14];
        let eff_class = buf[offset + 18];
        if info_type == 0 && group == 0 && (logical_idx as usize) < usize::BITS as usize {
            entries.push((logical_idx, eff_class));
        }
        offset += size;
    }

    if entries.is_empty() {
        return CpuTopology {
            has_hybrid_cores: false,
            e_core_mask: 0,
            all_core_mask: 0,
            e_core_count: 0,
        };
    }

    let min_eff = entries.iter().map(|(_, e)| *e).min().unwrap_or(0);
    let max_eff = entries.iter().map(|(_, e)| *e).max().unwrap_or(0);
    let mut all_mask = 0usize;
    let mut e_mask = 0usize;
    let mut e_count = 0u32;

    for (idx, eff) in &entries {
        let bit = 1usize << (*idx as usize);
        all_mask |= bit;
        if *eff == min_eff {
            e_mask |= bit;
            e_count += 1;
        }
    }

    let is_hybrid = max_eff > min_eff && e_mask != 0 && e_mask != all_mask;
    CpuTopology {
        has_hybrid_cores: is_hybrid,
        e_core_mask: if is_hybrid { e_mask } else { 0 },
        all_core_mask: all_mask,
        e_core_count: if is_hybrid { e_count } else { 0 },
    }
}

pub fn foreground_pid() -> u32 {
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

/// Enables or disables Windows EcoQoS (Efficiency Mode) for a process.
pub fn set_process_eco_qos(pid: u32, enable: bool) -> bool {
    let state = ProcessPowerThrottlingState {
        version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        control_mask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        state_mask: if enable {
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED
        } else {
            0
        },
    };
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let ok = SetProcessInformation(
            handle,
            PROCESS_POWER_THROTTLING,
            (&state as *const ProcessPowerThrottlingState).cast::<c_void>(),
            std::mem::size_of::<ProcessPowerThrottlingState>() as u32,
        ) != 0;
        CloseHandle(handle);
        ok
    }
}

/// Sets process I/O priority (0 = Very Low, 2 = Normal).
pub fn set_process_io_priority(pid: u32, priority: u32) -> bool {
    let val = priority;
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let status = NtSetInformationProcess(
            handle,
            PROCESS_IO_PRIORITY,
            (&val as *const u32).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
        CloseHandle(handle);
        status == 0
    }
}

/// Sets Win32 CPU priority class (e.g. BELOW_NORMAL, NORMAL, ABOVE_NORMAL).
pub fn set_process_priority(pid: u32, priority_class: u32) -> bool {
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let ok = SetPriorityClass(handle, priority_class) != 0;
        CloseHandle(handle);
        ok
    }
}

/// Pins a process to a logical CPU bitmask (used for E-Core pinning on hybrid CPUs).
pub fn set_process_affinity(pid: u32, mask: usize) -> bool {
    if mask == 0 {
        return false;
    }
    unsafe {
        let handle = OpenProcess(
            PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
            0,
            pid,
        );
        if handle.is_null() {
            return false;
        }
        let ok = SetProcessAffinityMask(handle, mask) != 0;
        CloseHandle(handle);
        ok
    }
}

/// Suspends all threads of a process (0% CPU, 0% Disk, RAM stays locked after trim).
pub fn suspend_process(pid: u32) -> bool {
    unsafe {
        let handle = OpenProcess(PROCESS_SUSPEND_RESUME, 0, pid);
        if handle.is_null() {
            return false;
        }
        let status = NtSuspendProcess(handle);
        CloseHandle(handle);
        status == 0
    }
}

/// Resumes a suspended process in < 1ms.
pub fn resume_process(pid: u32) -> bool {
    unsafe {
        let handle = OpenProcess(PROCESS_SUSPEND_RESUME, 0, pid);
        if handle.is_null() {
            return false;
        }
        let status = NtResumeProcess(handle);
        CloseHandle(handle);
        status == 0
    }
}

/// Empties working set of a single process (used right after suspend to lock low RAM).
pub fn trim_single_process_ws(pid: u32) -> bool {
    unsafe {
        let handle = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
            0,
            pid,
        );
        if handle.is_null() {
            return false;
        }
        let ok = K32EmptyWorkingSet(handle) != 0;
        CloseHandle(handle);
        ok
    }
}
