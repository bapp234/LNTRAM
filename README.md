<div align="center">

<img src="./assets/banner.svg" alt="LNTRAM — Lightweight Windows 10/11 RAM Optimizer, Debloater & Disk Cleaner" width="100%" />

<br />

[![Latest Release](https://img.shields.io/github/v/release/bapp234/LNTRAM?style=for-the-badge&logo=github&color=3B82F6&labelColor=141821)](https://github.com/bapp234/LNTRAM/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/bapp234/LNTRAM/total?style=for-the-badge&logo=windows&color=22C55E&labelColor=141821)](https://github.com/bapp234/LNTRAM/releases)
[![Stars](https://img.shields.io/github/stars/bapp234/LNTRAM?style=for-the-badge&logo=starship&color=F59E0B&labelColor=141821)](https://github.com/bapp234/LNTRAM/stargazers)
[![License: MIT](https://img.shields.io/badge/License-MIT-A855F7?style=for-the-badge&labelColor=141821)](./LICENSE)

[![Built with Rust](https://img.shields.io/badge/Rust-Native_Win32-EA580C?style=flat-square&logo=rust&logoColor=white&labelColor=181C24)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-06B6D4?style=flat-square&logo=tauri&logoColor=white&labelColor=181C24)](https://v2.tauri.app/)
[![Platform](https://img.shields.io/badge/Windows-10_%2F_11_(x64)-0078D6?style=flat-square&logo=windows11&logoColor=white&labelColor=181C24)](#download)
[![Portable](https://img.shields.io/badge/Portable-Single_7.7_MB_EXE-22C55E?style=flat-square&labelColor=181C24)](https://github.com/bapp234/LNTRAM/releases/latest)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-64748B?style=flat-square&labelColor=181C24)](#safety--restore)

<p>
  <strong>Lightweight Windows 10 &amp; Windows 11 RAM Optimizer, Debloater, Startup Manager &amp; Multi-Drive Disk Cleaner</strong><br />
  <em>Tối ưu RAM, giảm tiến trình nền &amp; dọn rác đa ổ đĩa cho laptop Windows 10/11 (4 GB – 8 GB RAM)</em>
</p>

<p>
  <a href="https://github.com/bapp234/LNTRAM/releases/latest"><strong>⬇ Download LNTRAM.exe</strong></a>
  &nbsp;·&nbsp;
  <a href="#english-guide"><strong>English Guide</strong></a>
  &nbsp;·&nbsp;
  <a href="#huong-dan-tieng-viet"><strong>Hướng dẫn Tiếng Việt</strong></a>
  &nbsp;·&nbsp;
  <a href="#comparison"><strong>Why LNTRAM?</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/bapp234/LNTRAM/issues"><strong>Report Bug</strong></a>
</p>

</div>

---

## Real-World Benchmark

<p align="center">
  <img src="./assets/benchmark.svg" alt="LNTRAM Benchmark on 8GB RAM Windows 11 24H2 Laptop" width="100%" />
</p>

## Live System Tray `% RAM` Monitor

<p align="center">
  <img src="./assets/tray-preview.svg" alt="LNTRAM Live System Tray RAM Percentage Icon" width="100%" />
</p>

## Hybrid Architecture

<p align="center">
  <img src="./assets/architecture.svg" alt="LNTRAM Hybrid Architecture — 0 MB Idle and 6 MB Optional Tray" width="100%" />
</p>

---

<a id="comparison"></a>
## Why LNTRAM? (Comparison)

| Feature | **LNTRAM (Rust + Tauri v2)** | Mem Reduct | Sysinternals RAMMap | Generic Debloat Scripts |
| :--- | :---: | :---: | :---: | :---: |
| **Portable Single EXE (No Installer)** | ✅ `~7.7 MB` | ✅ | ✅ | ❌ Scripts |
| **Static OS RAM Reduction (`svchost` + OEM Bloat)** | ✅ Permanent | ❌ | ❌ | ⚠️ Risky |
| **Native Kernel Memory Purge (RAMMap-class)** | ✅ Light & Deep | ✅ | ✅ Manual | ❌ |
| **Live Color-Coded `% RAM` Tray Icon** | ✅ Optional (~6 MB) | ✅ | ❌ | ❌ |
| **0 MB Background RAM When Disabled** | ✅ Default | ❌ Resident | ✅ | ✅ |
| **Multi-Drive Parallel Disk Cleaner (`C:`, `D:`, `E:`...)** | ✅ | ❌ | ❌ | ❌ |
| **Safe 1-Click Snapshot Restore (Undo All)** | ✅ Automatic | — | — | ❌ Rare |
| **1-Click Online Auto-Update via GitHub** | ✅ Built-in | ❌ | ❌ | ❌ |

---

<a id="download"></a>
## Download & Quick Start

1. Download **`LNTRAM.exe`** from **[GitHub Releases](https://github.com/bapp234/LNTRAM/releases/latest)**.
2. Double-click **`LNTRAM.exe`** and click **Yes** on the UAC Administrator prompt (required for Win32 memory privileges, service optimization, and disk cleanup).
3. No installation, no runtime dependencies, no background service forced on your PC.

> [!TIP]
> If you enjoy **LNTRAM**, drop a ⭐ **Star** on this repository — it helps other 4 GB / 8 GB Windows laptop users discover the tool!

---

<a id="english-guide"></a>
## English Guide — Core Features

### 1. Overview (`Tổng quan`) — Instant RAM Purge & Optional Auto-Guard
- **Light Trim (`Giải phóng nhẹ`):** Trims idle background processes (`≥ 20 MB`) and purges low-priority standby memory while **skipping your active foreground window** so typing, browsing, or gaming never stutters.
- **Deep Purge (`Xả sâu RAMMap`):** Executes native Windows kernel memory calls (`NtSetSystemInformation` + `SetSystemFileCacheSize`) to flush working sets, standby lists, modified page lists, and system file cache — ideal right before launching heavy apps, games, or emulators.
- **Optional Auto-Guard (System Tray):**
  - **OFF by default** → closing the window exits completely (**0 MB RAM**).
  - **When ON** → closing the window completely destroys the WebView2 UI and leaves only a **~6 MB pure-Rust tray core** showing a live color-coded **`% RAM` tray icon** (Green `< 70%`, Amber `70–84%`, Red `≥ 85%`) with customizable RAM threshold (`%`), cooldown interval (minutes), and trim mode (Light / Deep).

### 2. Optimizer (`Tối ưu`) — Permanent Windows 10 / 11 RAM Reduction
Choose from 3 curated presets or toggle individual tweaks:
- **Safe (`An toàn`):** Disables Windows tips/suggestions & background ad delivery, turns off Mica/Acrylic transparency (keeps ClearType sharp), enables Chrome & Edge Memory Saver.
- **Multitasking 4–8 GB (`Đa nhiệm 4–8GB`):** Merges `svchost.exe` hosts (`SvcHostSplitThresholdInKB`), switches unnecessary OEM bloatware services (ASUS, Dell, HP, Lenovo, Acer, MSI, Telemetry, Xbox background) to `Manual`, disables `SysMain` on SSDs — **strictly whitelists Touchpad, Audio, Wi-Fi, Storage, and Windows Defender**.
- **Maximum (`Tối đa ≤ 3GB`):** Optional opt-in toggles for `Memory Integrity (HVCI)` and `Hypervisor` (`bcdedit`) for users who do **not** run WSL2, Docker, or Hyper-V emulators.

### 3. Startup Apps & Services (`App khởi động`)
- Scans all **5 Windows startup locations** (`HKCU`, `HKLM`, `HKLM32`, User Startup folder, All-Users Startup folder) with instant 1-click enable/disable.
- Toggle individual non-essential OEM/background services between `Auto` and `Manual` on demand.

### 4. Multi-Drive Disk Cleaner (`Dọn ổ đĩa`)
- Multi-threaded pure-Rust scanner across **all local drives (`C:`, `D:`, `E:`...)**.
- Detects Windows Temp, User Temp, Windows Update cache, Delivery Optimization, DirectX Shader cache, Thumbnails, Crash Dumps, Browser caches, and per-drive `$Recycle.Bin`.
- **User stays in full control:** Browser caches and Recycle Bin are unchecked by default; locked files are safely skipped.

<a id="safety--restore"></a>
### 5. Safety, 1-Click Restore & GitHub Updater (`Khôi phục`)
- **Automatic Pre-Change Snapshot:** Saves original Registry values, service start types, and Hypervisor config to `%LOCALAPPDATA%\LNTRAM\snapshot_origin.json` before modifying anything.
- **1-Click Restore:** Reverts every change back to your original Windows state anytime.
- **Built-in Online Updater:** Click **Update** to check GitHub Releases, verify the PE binary signature (`MZ`), and self-update `LNTRAM.exe` in one click.
- **Zero-Compromise Safety:** Never disables Windows Defender, never disables Pagefile, never bypasses Windows security drivers (`UCPD.sys`).

---

<a id="huong-dan-tieng-viet"></a>
## Hướng dẫn sử dụng (Tiếng Việt)

<details open>
<summary><strong>Xem hướng dẫn chi tiết từng tab trên LNTRAM</strong></summary>

1. **Tab `Tổng quan` (Xem RAM & Xả RAM tức thì):**
   - **Giải phóng nhẹ:** Thu hồi RAM thừa từ các app nền đang rảnh, bỏ qua cửa sổ đang dùng nên không gây giật lag.
   - **Xả sâu (RAMMap):** Xả mạnh bộ nhớ chờ (Standby List) và cache hệ thống tương đương Microsoft RAMMap — nên bấm trước khi mở game, giả lập hoặc nhiều tab trình duyệt.
   - **Auto-Guard (Khay hệ thống):** Mặc định **Tắt** (đóng cửa sổ = 0 MB RAM). Khi bật, đóng cửa sổ sẽ giải phóng toàn bộ giao diện WebView2, chỉ giữ lõi Rust ~6 MB kèm **icon hiển thị trực tiếp `% RAM`** (xanh `< 70%`, vàng `70–84%`, đỏ `≥ 85%`) và tự xả theo `% ngưỡng` + `chu kỳ phút` bạn chọn.

2. **Tab `Tối ưu` (Giảm RAM nền cố định của Windows):**
   - **An toàn:** Tắt gợi ý/quảng cáo nền, tắt hiệu ứng kính mờ, bật tiết kiệm RAM Chrome/Edge.
   - **Đa nhiệm 4–8GB:** Gộp tiến trình `svchost.exe`, đưa dịch vụ thừa của hãng máy (ASUS, Dell, HP, Lenovo, Acer, MSI...) về `Manual`, tắt `SysMain` trên SSD, tắt `Telemetry` & `Xbox nền` *(bảo vệ tuyệt đối Touchpad, Loa, Wi-Fi và Windows Defender)*.
   - **Tối đa (≤ 3GB):** Tùy chọn nâng cao tắt `HVCI` và `Hypervisor` *(chỉ nên bật nếu không chạy WSL2, Docker hay giả lập Hyper-V)*.
   - *Mục gắn nhãn **Ăn ngay** có tác dụng liền; mục **Cần Restart** áp dụng đầy đủ sau khi khởi động lại máy.*

3. **Tab `App khởi động`:** Tắt nhanh app tự chạy lúc mở máy (không xóa app) và chuyển `Auto ↔ Manual` cho từng dịch vụ lẻ.

4. **Tab `Dọn ổ đĩa`:** Bấm **Quét rác** để quét song song tất cả các ổ (`C:`, `D:`, `E:`...), tự tick mục cần dọn *(Thùng rác và Cache trình duyệt mặc định bỏ tick)* rồi bấm **Dọn mục đã chọn**.

5. **Tab `Khôi phục`:** Bấm **Khôi phục nguyên bản** để hoàn tác 100% về trạng thái gốc ban đầu, hoặc bấm **Update** để tự cập nhật bản `LNTRAM.exe` mới nhất từ GitHub.

</details>

---

## Build from Source

```bash
# Prerequisites: Rust (MSVC toolchain) + Node.js 20+
git clone https://github.com/bapp234/LNTRAM.git
cd LNTRAM
npm install
npx tauri build --no-bundle
```

---

## License

Released under the **[MIT License](./LICENSE)** © 2026 [bapp234](https://github.com/bapp234).

<details>
<summary><sub>Keywords &amp; Search Tags</sub></summary>
<sub>
windows 11 ram optimizer · windows 10 memory cleaner · low ram laptop optimizer · 4gb ram 8gb ram windows optimizer · windows 11 debloater · portable ram cleaner · mem reduct alternative · sysinternals rammap alternative · rust tauri windows utility · system tray ram monitor · multi-drive disk cleaner · svchost reducer · oem bloatware remover · free open source windows optimizer · phan mem toi uu ram windows 11 · don rac o dia c rust
</sub>
</details>
