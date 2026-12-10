export interface TweakText {
  name: string;
  description: string;
  limitation: string;
}

export const TWEAKS_EN: Record<string, TweakText> = {
  disable_content_delivery: {
    name: "Disable Suggestions & Background Ads",
    description: "Stops Windows from silently installing suggested apps and promotional content.",
    limitation: "On Win 11 24H2, Widgets button is toggled in Taskbar Settings due to UCPD lock.",
  },
  disable_start_web_search: {
    name: "Disable Start Menu Web Search",
    description: "Turns off Bing & Search Highlights while keeping local file search intact.",
    limitation: "Requires restart; Win 11 24H2 still keeps the base SearchHost shell.",
  },
  disable_transparency: {
    name: "Disable Transparency Effects",
    description: "Reduces dwm.exe shared VRAM usage on iGPUs while keeping ClearType fonts sharp.",
    limitation: "Instant effect; disables translucent glass on Taskbar and windows.",
  },
  browser_memory_saver: {
    name: "Chrome & Edge Memory Saver",
    description: "Enables tab sleeping, disables preloading and background persistence when closed.",
    limitation: "Takes effect after restarting Chrome/Edge; no Windows reboot needed.",
  },
  consolidate_svchost: {
    name: "Consolidate svchost.exe Processes",
    description: "Merges ~75 svchost processes down to ~30 based on RAM size without disabling services.",
    limitation: "Requires restart because services.exe reads the threshold only at boot.",
  },
  oem_services_on_demand: {
    name: "Set Non-Essential OEM Services to Manual",
    description: "Stops & switches vendor bloat services to Manual (or toggle individually in Startup tab).",
    limitation: "Safely skips packaged Store services and Touchpad/Audio/Wi-Fi drivers.",
  },
  disable_uwp_background: {
    name: "Block Store Apps in Background",
    description: "Prevents UWP Store apps from auto-launching in the background at login.",
    limitation: "Some Microsoft Store apps will not send notifications while closed.",
  },
  disable_sysmain: {
    name: "Disable SysMain (Superfetch)",
    description: "Stops immediately; reduces aggressive 85–95% RAM pinning on 4–8GB machines.",
    limitation: "Instant effect; first cold app launch on an HDD may be ~0.3s slower.",
  },
  disable_telemetry: {
    name: "Disable Telemetry (DiagTrack)",
    description: "Stops Microsoft diagnostics & telemetry collection service immediately.",
    limitation: "Instant effect; isolated tweak that does not affect Xbox or other apps.",
  },
  disable_xbox_gamedvr: {
    name: "Disable Xbox Background & Game DVR",
    description: "Stops background GameDVR recording and Xbox Live background services.",
    limitation: "Instant effect; re-enable only if you use Xbox Game Pass PC.",
  },
  disable_vbs_hvci: {
    name: "Disable Memory Integrity (HVCI)",
    description: "Turns off HVCI kernel integrity checks to reduce overhead for emulators/games.",
    limitation: "Reduces one kernel security layer; requires restart.",
  },
  disable_hypervisor: {
    name: "Disable Hypervisor at Boot (bcdedit)",
    description: "Cuts ~400–450 MB Non-paged pool on PCs that do not run emulators/WSL2.",
    limitation: "Requires restart; Hyper-V emulators, Docker & WSL2 won't run until Restored.",
  },
};

export const CLEANER_EN: Record<string, { label: string; note: string }> = {
  user_temp: {
    label: "User Temporary Files (%TEMP%)",
    note: "Safe — automatically skips files currently in use",
  },
  win_temp: {
    label: "Windows System Temp (Windows\\Temp)",
    note: "Safe — leftover installer and Windows temp files",
  },
  wu_cache: {
    label: "Windows Update Download Cache",
    note: "Safe — old update packages already installed",
  },
  delivery_opt: {
    label: "Delivery Optimization Cache",
    note: "Safe — P2P update sharing cache files",
  },
  wer_logs: {
    label: "Windows Error Reports (WER)",
    note: "Safe — archived crash report logs",
  },
  dx_shader: {
    label: "DirectX Shader Cache",
    note: "Safe — Windows rebuilds automatically when needed",
  },
  thumb_cache: {
    label: "Thumbnail Cache",
    note: "Safe — deletes only thumbcache_*.db files",
  },
  crash_dumps: {
    label: "Application Crash Dumps",
    note: "Safe — old crash dump files",
  },
  chrome_cache: {
    label: "Google Chrome Cache",
    note: "Deletes only image/JS cache — keeps passwords & cookies",
  },
  edge_cache: {
    label: "Microsoft Edge Cache",
    note: "Deletes only image/JS cache — keeps passwords & cookies",
  },
};

export function translateAlertEn(msg: string): string {
  if (msg.includes("HDD")) {
    return "Drive C: is an HDD — disabling SysMain is recommended to prevent 100% Disk usage.";
  }
  const freeMatch = msg.match(/([\d.]+)\s*GB/);
  if (msg.includes("Pagefile") && freeMatch) {
    return `Drive C: has ${freeMatch[1]} GB free — clean junk files so the Pagefile isn't constrained.`;
  }
  if (msg.includes("HVCI")) {
    return "Memory Integrity (HVCI) is enabled — can be disabled in Maximum mode to save more RAM.";
  }
  if (msg.includes("SysMain")) {
    return "SysMain is running on a ≤ 8GB RAM system — disabling it is recommended.";
  }
  const pctMatch = msg.match(/(\d+)%/);
  if (msg.includes("Memory Saver") && pctMatch) {
    return `RAM usage is at ${pctMatch[1]}% — enable Memory Saver for Chrome/Edge.`;
  }
  return msg;
}
