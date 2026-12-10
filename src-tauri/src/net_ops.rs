use std::os::windows::process::CommandExt;
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

use crate::models::NetworkStatus;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TCPIP_IFACES: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";

fn run_netsh(args: &[&str]) -> Result<String, String> {
    let out = Command::new("netsh")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("netsh lỗi: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            stdout.trim().to_string()
        } else {
            stderr
        });
    }
    Ok(stdout)
}

/// Finds the primary active connected IPv4 network interface (Wi-Fi or Ethernet).
fn detect_active_adapter() -> Option<String> {
    let out = run_netsh(&["interface", "ipv4", "show", "interfaces"]).ok()?;
    let mut best: Option<String> = None;
    for line in out.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        if !lower.contains("connected") || lower.contains("disconnected") || lower.contains("loopback") {
            continue;
        }
        // Format: Idx  Met  MTU  State  Name (name may have spaces)
        if let Some(pos) = lower.find("connected") {
            let name = trimmed[pos + "connected".len()..].trim();
            if name.is_empty() || name.to_lowercase().contains("vethernet") {
                continue;
            }
            if name.to_lowercase().contains("wi-fi") || name.to_lowercase().contains("ethernet") {
                return Some(name.to_string());
            }
            if best.is_none() {
                best = Some(name.to_string());
            }
        }
    }
    best
}

fn read_adapter_dns(adapter: &str) -> (String, String) {
    let Ok(out) = run_netsh(&["interface", "ipv4", "show", "dnsservers", &format!("name={adapter}")]) else {
        return ("Auto (DHCP)".to_string(), "dhcp".to_string());
    };
    let lower = out.to_lowercase();
    if lower.contains("dhcp") && !out.contains("1.1.1.1") && !out.contains("8.8.8.8") && !out.contains("9.9.9.9") {
        return ("Auto (DHCP)".to_string(), "dhcp".to_string());
    }
    let mut ips = Vec::new();
    for token in out.split_whitespace() {
        let clean = token.trim_matches(|c: char| !c.is_ascii_digit() && c != '.');
        if clean.split('.').count() == 4 && clean.split('.').all(|p| p.parse::<u8>().is_ok()) {
            if !ips.contains(&clean.to_string()) {
                ips.push(clean.to_string());
            }
        }
    }
    let joined = if ips.is_empty() {
        "Auto (DHCP)".to_string()
    } else {
        ips.join(", ")
    };
    let preset = if joined.contains("1.1.1.1") {
        "cloudflare"
    } else if joined.contains("8.8.8.8") {
        "google"
    } else if joined.contains("9.9.9.9") {
        "quad9"
    } else {
        "dhcp"
    };
    (joined, preset.to_string())
}

fn active_tcpip_interface_guids() -> Vec<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(root) = hklm.open_subkey_with_flags(TCPIP_IFACES, KEY_READ) else {
        return Vec::new();
    };
    let mut guids = Vec::new();
    for name in root.enum_keys().flatten() {
        let Ok(sub) = root.open_subkey_with_flags(&name, KEY_READ) else {
            continue;
        };
        let dhcp_ip = sub.get_value::<String, _>("DhcpIPAddress").unwrap_or_default();
        let static_ip = sub
            .get_value::<Vec<String>, _>("IPAddress")
            .ok()
            .and_then(|v| v.into_iter().next())
            .unwrap_or_default();
        let ip = if !dhcp_ip.is_empty() && dhcp_ip != "0.0.0.0" {
            dhcp_ip
        } else {
            static_ip
        };
        if !ip.is_empty() && ip != "0.0.0.0" {
            guids.push(name);
        }
    }
    guids
}

fn is_tcp_nodelay_enabled() -> bool {
    let guids = active_tcpip_interface_guids();
    if guids.is_empty() {
        return false;
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    guids.iter().any(|g| {
        let path = format!(r"{TCPIP_IFACES}\{g}");
        hklm.open_subkey_with_flags(&path, KEY_READ)
            .ok()
            .and_then(|k| k.get_value::<u32, _>("TCPNoDelay").ok())
            == Some(1)
    })
}

pub fn get_network_status() -> NetworkStatus {
    let adapter = detect_active_adapter().unwrap_or_else(|| "Wi-Fi".to_string());
    let (current_dns, dns_preset) = read_adapter_dns(&adapter);
    NetworkStatus {
        adapter_name: adapter,
        current_dns,
        dns_preset,
        tcp_nodelay: is_tcp_nodelay_enabled(),
    }
}

pub fn flush_dns() -> Result<String, String> {
    let out = Command::new("ipconfig")
        .args(["/flushdns"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("ipconfig lỗi: {e}"))?;
    if !out.status.success() {
        return Err("Flush DNS thất bại.".to_string());
    }
    Ok("Đã làm sạch bộ nhớ đệm DNS (Flush DNS).".to_string())
}

/// Switches active adapter DNS to Cloudflare (1.1.1.1), Google (8.8.8.8), Quad9 (9.9.9.9), or DHCP.
pub fn set_dns_preset(preset: &str) -> Result<NetworkStatus, String> {
    let adapter = detect_active_adapter()
        .ok_or_else(|| "Không tìm thấy kết nối mạng (Wi-Fi / Ethernet) đang hoạt động.".to_string())?;
    let name_arg = format!("name={adapter}");

    match preset {
        "cloudflare" => {
            run_netsh(&["interface", "ipv4", "set", "dnsservers", &name_arg, "static", "1.1.1.1", "primary"])?;
            let _ = run_netsh(&["interface", "ipv4", "add", "dnsservers", &name_arg, "1.0.0.1", "index=2"]);
        }
        "google" => {
            run_netsh(&["interface", "ipv4", "set", "dnsservers", &name_arg, "static", "8.8.8.8", "primary"])?;
            let _ = run_netsh(&["interface", "ipv4", "add", "dnsservers", &name_arg, "8.8.4.4", "index=2"]);
        }
        "quad9" => {
            run_netsh(&["interface", "ipv4", "set", "dnsservers", &name_arg, "static", "9.9.9.9", "primary"])?;
            let _ = run_netsh(&["interface", "ipv4", "add", "dnsservers", &name_arg, "149.112.112.112", "index=2"]);
        }
        _ => {
            run_netsh(&["interface", "ipv4", "set", "dnsservers", &name_arg, "dhcp"])?;
        }
    }

    let _ = flush_dns();
    Ok(get_network_status())
}

/// Enables or disables TCPNoDelay + TcpAckFrequency (disables Nagle's Algorithm) on active NICs.
pub fn set_tcp_nodelay(enable: bool) -> Result<NetworkStatus, String> {
    let guids = active_tcpip_interface_guids();
    if guids.is_empty() {
        return Err("Không tìm thấy card mạng đang hoạt động để chỉnh TCPNoDelay.".to_string());
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for g in guids {
        let path = format!(r"{TCPIP_IFACES}\{g}");
        let key = hklm
            .open_subkey_with_flags(&path, KEY_SET_VALUE)
            .map_err(|e| format!("Cần quyền Admin để chỉnh TCPNoDelay ({e})"))?;
        if enable {
            key.set_value("TCPNoDelay", &1u32).map_err(|e| e.to_string())?;
            key.set_value("TcpAckFrequency", &1u32).map_err(|e| e.to_string())?;
        } else {
            let _ = key.delete_value("TCPNoDelay");
            let _ = key.delete_value("TcpAckFrequency");
        }
    }
    Ok(get_network_status())
}
