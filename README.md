<div align="center">

<img src="./assets/banner.svg" alt="LNTRAM — Open-Source Windows 10/11 RAM, CPU, iGPU Optimizer & Smart Freeze Engine" width="100%" />

<br />

[![Latest Release](https://img.shields.io/github/v/release/bapp234/LNTRAM?style=for-the-badge&logo=github&color=3B82F6&labelColor=141821)](https://github.com/bapp234/LNTRAM/releases/latest)
[![CI Verified](https://img.shields.io/github/actions/workflow/status/bapp234/LNTRAM/ci.yml?style=for-the-badge&logo=githubactions&label=CI%20Build&color=22C55E&labelColor=141821)](https://github.com/bapp234/LNTRAM/actions)
[![Downloads](https://img.shields.io/github/downloads/bapp234/LNTRAM/total?style=for-the-badge&logo=windows&color=06B6D4&labelColor=141821)](https://github.com/bapp234/LNTRAM/releases)
[![Stars](https://img.shields.io/github/stars/bapp234/LNTRAM?style=for-the-badge&logo=starship&color=F59E0B&labelColor=141821)](https://github.com/bapp234/LNTRAM/stargazers)
[![License: MIT](https://img.shields.io/badge/License-MIT-A855F7?style=for-the-badge&labelColor=141821)](./LICENSE)

[![Built with Rust](https://img.shields.io/badge/Rust-Native_Win32_%2F_NTDLL-EA580C?style=flat-square&logo=rust&logoColor=white&labelColor=181C24)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-06B6D4?style=flat-square&logo=tauri&logoColor=white&labelColor=181C24)](https://v2.tauri.app/)
[![Platform](https://img.shields.io/badge/Windows-10_%2F_11_(4GB–64GB)-0078D6?style=flat-square&logo=windows11&logoColor=white&labelColor=181C24)](#download)
[![Portable](https://img.shields.io/badge/Portable-Single_8_MB_EXE-22C55E?style=flat-square&labelColor=181C24)](https://github.com/bapp234/LNTRAM/releases/latest)
[![Bilingual](https://img.shields.io/badge/UI-English_%2F_Tiếng_Việt-6366F1?style=flat-square&labelColor=181C24)](#english-guide)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-64748B?style=flat-square&labelColor=181C24)](#safety--restore)

<p>
  <strong>All-in-One Open-Source Windows 10 &amp; 11 Performance Engine: RAM Auto-Guard, Smart CPU Scheduler (EcoQoS / P+E Cores / ProBalance), Smart Freeze, iGPU/VRAM Tuning, Multi-Drive Cleaner &amp; 1-Click DNS</strong><br />
  <em>Tối ưu toàn diện Windows 10/11 (4 GB – 64 GB RAM): Xả RAM chống đơ, EcoQoS + ghim E-Core, đóng băng Smart Freeze khóa RAM, tối ưu iGPU/VRAM, dọn rác đa ổ đĩa &amp; đổi DNS 1-click</em>
</p>

<p>
  <a href="https://github.com/bapp234/LNTRAM/releases/latest"><strong>⬇ Download LNTRAM.exe</strong></a>
  &nbsp;·&nbsp;
  <a href="#comparison"><strong>Why LNTRAM?</strong></a>
  &nbsp;·&nbsp;
  <a href="#english-guide"><strong>English Guide</strong></a>
  &nbsp;·&nbsp;
  <a href="#huong-dan-tieng-viet"><strong>Hướng dẫn Tiếng Việt</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/bapp234/LNTRAM/issues"><strong>Report Bug</strong></a>
</p>

</div>

---

## 4 Native Rust Engines

<p align="center">
  <img src="./assets/engines.svg" alt="LNTRAM 4 Native Rust Engines: RAM Auto-Guard, Smart CPU Scheduler, Smart Freeze, iGPU/Disk/DNS" width="100%" />
</p>

## Real-World Benchmark

<p align="center">
  <img src="./assets/benchmark.svg" alt="LNTRAM Benchmark on 8GB RAM Windows 11 24H2 Laptop" width="100%" />
</p>

## Live System Tray `% RAM` Monitor & Hybrid Architecture

<p align="center">
  <img src="./assets/tray-preview.svg" alt="LNTRAM Live System Tray RAM Percentage Icon" width="100%" />
</p>

<p align="center">
  <img src="./assets/architecture.svg" alt="LNTRAM Hybrid Architecture — 0 MB Idle and 6 MB Optional Tray" width="100%" />
</p>

---

<a id="comparison"></a>
## Why LNTRAM? (Head-to-Head Comparison)

| Feature | **LNTRAM `v0.4` (Rust)** | Process Lasso | Mem Reduct | RAMMap | Debloat Scripts |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **100% Free & Open-Source (MIT + CI-Built)** | ✅ | ❌ Paid Pro | ✅ | ❌ Closed | ✅ |
| **Portable Single EXE (~8 MB, No Installer)** | ✅ | ❌ Installer | ✅ | ✅ | ❌ Scripts |
| **Zero-Freeze RAM Auto-Guard (RAM % or Timer)** | ✅ Foreground-Safe | ❌ | ⚠️ Basic | ❌ Manual | ❌ |
| **Auto-EcoQoS + I/O Very Low + ProBalance** | ✅ Native Win32 | ✅ | ❌ | ❌ | ❌ |
| **Hybrid CPU (Gen 12+) E-Core Background Pinning** | ✅ Auto-Detect | ✅ Paid | ❌ | ❌ | ❌ |
| **Smart Freeze (`NtSuspend`) + `<1ms` Auto-Resume** | ✅ RAM Lock | ❌ | ❌ | ❌ | ❌ |
| **Hardware-Aware iGPU / VRAM / MPO / Power EPP** | ✅ 4–64 GB | ⚠️ Power Only | ❌ | ❌ | ⚠️ Generic |
| **Multi-Drive Junk + Shader Cache + SSD TRIM + WinSxS** | ✅ Parallel Rust | ❌ | ❌ | ❌ | ❌ |
| **1-Click DNS (`1.1.1.1`) + `TCPNoDelay` + Flush DNS** | ✅ | ❌ | ❌ | ❌ | ❌ |
| **0 MB Idle When Off / ~6 MB Live `% RAM` Tray** | ✅ Hybrid | ❌ Resident | ❌ Resident | ✅ | ✅ |
| **Per-Tweak & Full 1-Click Snapshot Restore** | ✅ Automatic | — | — | — | ❌ Rare |
| **In-Place GitHub Auto-Update (Keeps Shortcuts)** | ✅ Built-in | ✅ | ❌ | ❌ | ❌ |

---

<a id="download"></a>
## Download & Quick Start

1. Download **`LNTRAM.exe`** (and optional **`SHA256SUMS.txt`**) from **[GitHub Releases](https://github.com/bapp234/LNTRAM/releases/latest)** — every binary is compiled transparently by **GitHub Actions** directly from this repository.
2. Double-click **`LNTRAM.exe`** and accept the UAC Administrator prompt (required for Win32 memory privileges, EcoQoS/I/O priority, service management, DNS/powercfg, and disk cleanup).
3. No installer, no background service forced on boot, no telemetry. Switch UI language anytime with the **`EN / VI`** button in the header.

> [!TIP]
> If **LNTRAM** makes your Windows laptop noticeably smoother, drop a ⭐ **Star** on this repo so other Windows 10/11 users can discover a truly open-source, no-snake-oil optimizer!

---

<a id="english-guide"></a>
## English Guide — All 6 Tabs

### 1. Overview (`Tổng quan`) — Hardware Probe, Zero-Freeze Auto-Guard & CPU Power
- **Hardware-Aware Strip:** Automatically detects your OS, GPU (`CPU-Only`, `Intel iGPU`, `AMD iGPU`, `dGPU`, or `Dual-GPU Hybrid`), Hybrid P+E CPU, Disk C:, HVCI/SysMain, and generates actionable hardware alerts (auto-hiding alerts once resolved).
- **1-Click CPU / Thermal Mode (`powercfg`):** Instant switch between **Default**, **iGPU Balance** (*Efficient Aggressive Boost + Speed Shift EPP* so CPU bursts don't starve iGPU TDP), **Performance**, and **Cool Mode** (*Turbo Boost Off* for hot laptops).
- **Zero-Freeze RAM Controls:**
  - **Light Trim** & **Smooth Auto-Deep:** Protects the **entire active foreground app family** (all Chrome/Edge/VSCode/game renderer & GPU child PIDs) plus Windows Shell & IME (`explorer`, `dwm`, `audiodg`, `ctfmon`, `evkey`, `unikey`) so typing and scrolling never stutter.
  - **Manual Deep Purge (RAMMap):** Full kernel purge (`NtSetSystemInformation` + `SetSystemFileCacheSize`) when you explicitly click the button.
  - **Dual-Mode Auto-Guard:** Trigger **By RAM %** (`0–100%` custom integer with live marker on the RAM bar + automatic **Panic Bypass ≥ 88%**) OR **By Timer** (`30s–60m` regardless of RAM %).

### 2. Optimizer (`Tối ưu`) — Universal 4–64 GB Tweaks & 1-Click Network/DNS
- **1-Click Network & Fast DNS Bar:** Auto-detects active `Wi-Fi` / `Ethernet`, switches DNS (**ISP DHCP / Cloudflare `1.1.1.1` / Google `8.8.8.8` / Quad9 `9.9.9.9`**) with instant `ipconfig /flushdns`, plus **TCPNoDelay** toggle (`Nagle off`).
- **Smart Hardware Profiles (`Safe` / `Balanced` / `Maximum`):** Scales intelligently from **4 GB to 64 GB** — automatically skips `SysMain` and `HAGS` on 16 GB+ SSD / RTX systems unless manually selected.
- **Grouped Cards + Per-Tweak 1-Click Revert:** Organized into 4 clean collapsible groups (*RAM & Services*, *Graphics / iGPU & VRAM*, *CPU, Thermals & SSD*, *Advanced*) with clear **`Applied`** status and individual **`Revert`** buttons:
  - **iGPU & VRAM:** Lean DWM Visuals (disables heavy animations/Mica while preserving ClearType & thumbnails), Disable MPO (fixes Intel/AMD iGPU video/scroll stutter), Disable HAGS (for low-RAM iGPU), Pin background apps to iGPU on Dual-GPU laptops, Chrome/Edge/Brave aggressive Memory Saver.
  - **CPU & Disk:** Foreground Scheduler tuning (`Win32PrioritySeparation=0x26`, `SystemResponsiveness=10`, `NetworkThrottlingIndex`), `svchost` consolidation, OEM bloat to `Manual`, NTFS `LastAccess` off.

### 3. CPU & Freeze (`CPU & Freeze`) — Realtime Scheduler & Smart Freeze
- **Smart CPU Scheduler (Pure Rust, ~0% idle CPU):**
  - **Auto-EcoQoS + I/O Very Low** for background apps (`SetProcessInformation` + `NtSetInformationProcess`), explicitly protecting `dwm.exe` and `audiodg.exe`.
  - **CPU Spike Guard (ProBalance mini):** Temporarily lowers background processes exceeding `25%` total CPU for 2s to eliminate mouse/audio freezes.
  - **Hybrid E-Core Affinity:** Calls `GetSystemCpuSetInformation` to detect real `EfficiencyClass` cores (Intel Gen 12–14 / Core Ultra) and pins background apps to E-Cores while keeping P-Cores clean.
  - **Auto Game / Heavy App Mode:** Detects games & creative apps (`Valorant`, `CS2`, `Premiere`, `Blender`, `CapCut`, `Android Studio`, custom list) → auto-switches to Performance power + light trim; auto-restores power mode on close.
- **Smart Freeze (`NtSuspendProcess` + Working Set RAM Lock):**
  - Suspends untouched background apps (`1–60 min` auto-idle or instant manual freeze) and trims their working set once → **0% CPU, 0% Disk, RAM stays locked low**.
  - **Instant `< 1ms` Click-to-Resume:** Lightweight foreground watcher resumes frozen apps automatically the moment you click their window or Taskbar icon.
  - **3-Layer Safety Net:** Always exempts critical Windows processes + customizable whitelist, and auto-resumes 100% of frozen apps on toggle off, tray exit, update, or Rust panic hook.

### 4. Startup Apps & Services (`App khởi động`)
- Scans all 5 Windows startup locations with 1-click disable + individual `Auto ↔ Manual` toggles for non-essential OEM/background services.

### 5. Multi-Drive Disk Cleaner (`Dọn ổ đĩa`)
- Parallel Rust scanner across all local drives (`C:`, `D:`, `E:`...): Windows/User Temp, Windows Update, Delivery Optimization, WER, Crash Dumps, Thumbnails, **DirectX / Intel / NVIDIA / AMD Shader Caches**, Chrome/Edge/Brave caches, and per-drive `$Recycle.Bin`.
- Built-in **1-Click `SSD TRIM`** (`defrag C: /L`) and **`Clean WinSxS`** (`DISM /StartComponentCleanup`).

<a id="safety--restore"></a>
### 6. Safety, 1-Click Restore & In-Place Auto-Update (`Khôi phục`)
- **Automatic Pre-Change Snapshot:** Saves original Registry values, service start types, Hypervisor config, Power mode, GPU preferences, and NTFS settings to `%LOCALAPPDATA%\LNTRAM\snapshot_origin.json`.
- **1-Click Full Restore** or **Per-Tweak Revert** anytime.
- **Shortcut-Safe GitHub Updater:** Downloads from GitHub Releases, verifies PE `MZ` header, and overwrites in-place (`copy /Y /B` with UTF-8 `chcp 65001`) so Desktop/Start Menu shortcuts and Taskbar pins never break.
- **Zero Snake Oil:** Never fakes VRAM (`DedicatedSegmentSize`), never disables Windows Defender, never disables Pagefile, never runs risky "Registry cleaners", never bypasses Windows security drivers (`UCPD.sys`).

---

<a id="huong-dan-tieng-viet"></a>
## Hướng dẫn nhanh (Tiếng Việt)

<details open>
<summary><strong>Xem tóm tắt 6 tab trên LNTRAM v0.4.0</strong></summary>

1. **Tab `Tổng quan`:** Xem RAM, GPU thực tế, đổi nhanh **Chế độ CPU / Nhiệt** (`Mặc định` / `Cân bằng iGPU` / `Hiệu năng` / `Mát máy tắt Boost`), bấm xả RAM tay hoặc bật **Auto-Guard** (chọn **Theo mức RAM `0–100%`** kèm vạch động trên thanh RAM + tự xả khẩn cấp `≥ 88%`, hoặc **Theo thời gian `30 giây – 60 phút`**).
2. **Tab `Tối ưu`:** Đổi **DNS 1-click** (`1.1.1.1` / `8.8.8.8` / `9.9.9.9` / `ISP`) + bật **`TCPNoDelay`** + `Flush DNS`. Chọn 1 trong 3 gói chuẩn mọi máy **4–64 GB** (`An toàn` / `Cân bằng` / `Hiệu năng tối đa`) hoặc chọn theo 4 nhóm đóng/mở gọn (*RAM & Dịch vụ*, *iGPU & VRAM*, *CPU & SSD*, *Nâng cao*); mọi mục đã áp dụng đều có nút **Hoàn tác** riêng.
3. **Tab `CPU & Freeze`:**
   - **Smart CPU Scheduler:** Bật **Auto-EcoQoS + I/O Very Low**, **Chống giật CPU ProBalance**, **Ghim app nền sang E-Core** (tự nhận CPU Hybrid Gen 12+), và **Auto Game / Heavy App Mode** (kèm Whitelist miễn trừ nhạc/call/OBS).
   - **Smart Freeze:** Tự động hoặc bấm tay đóng băng app nền để khóa cứng RAM (`0% CPU, 0% Disk`), bấm lại vào cửa sổ tự rã đông `< 1ms`, thoát app tự rã đông 100%.
4. **Tab `App khởi động`:** Tắt app tự chạy khi khởi động Windows và chuyển `Auto ↔ Manual` từng dịch vụ OEM lẻ.
5. **Tab `Dọn ổ đĩa`:** Quét đa luồng tất cả ổ (`C:`, `D:`, `E:`...), dọn rác + **Intel/NVIDIA/AMD/DirectX Shader Cache**, bấm 1-click **SSD TRIM** và **Dọn WinSxS (DISM)**.
6. **Tab `Khôi phục`:** Bấm **Khôi phục nguyên bản** để hoàn tác toàn bộ về gốc Windows, hoặc bấm **Update** để tự cập nhật bản mới từ GitHub Releases mà không mất shortcut.

</details>

---

## Build from Source

```bash
# Prerequisites: Rust (MSVC toolchain) + Node.js 20+
git clone https://github.com/bapp234/LNTRAM.git
cd LNTRAM
npm ci
npx tauri build --no-bundle
```

---

## License

Released under the **[MIT License](./LICENSE)** © 2026 [bapp234](https://github.com/bapp234).

<details>
<summary><sub>Keywords &amp; Search Tags</sub></summary>
<sub>
windows 11 optimizer · windows 10 optimizer · open source process lasso alternative · mem reduct alternative · sysinternals rammap alternative · smart freeze windows apps · suspend background processes windows · windows ecoqos efficiency mode · hybrid cpu e-core affinity · probalance open source · igpu vram optimizer · disable mpo windows 11 · intel speed shift epp powercfg · multi-drive disk cleaner · shader cache cleaner · ssd trim winsxs cleaner · 1-click dns switcher cloudflare · tcpnodelay gaming latency · rust tauri v2 windows utility · portable system tray ram monitor · phan mem toi uu windows 11 rust · dong bang ung dung nen windows
</sub>
</details>
