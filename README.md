# LNTRAM

Công cụ tối ưu Windows 10 & Windows 11 dành cho laptop 4–8 GB RAM, xây dựng bằng **Rust + Tauri v2 + HTML5/CSS/TypeScript thuần**.

## Tính năng chính
- **Tổng quan & Giải phóng RAM tức thì:**
  - Theo dõi RAM, tiến trình gom theo ứng dụng và chẩn đoán phần cứng (SSD/HDD, HVCI, SysMain).
  - **Giải phóng nhẹ:** Thu hồi RAM các tiến trình nền rảnh + xả `LowPriorityStandbyList` (bỏ qua cửa sổ đang dùng).
  - **Xả sâu (RAMMap):** Gọi trực tiếp `ntdll.dll` (`MemoryEmptyWorkingSets` → `SetSystemFileCacheSize` → `MemoryFlushModifiedList` → `MemoryPurgeStandbyList`).
  - **Hybrid Auto-Guard (tùy chọn):** Mặc định **tắt (0 MB nền)**; khi bật, đóng cửa sổ sẽ hủy hẳn WebView2 và chỉ giữ lõi Rust (~6 MB) dưới khay hệ thống để tự xả theo ngưỡng RAM (%) & chu kỳ người dùng chọn.
- **Tối ưu cấu hình gốc Windows (12 mục độc lập, 3 Profile):**
  - Chặn gợi ý/quảng cáo nền, chặn Web Search trong Start, tắt Transparency/Mica (giữ mịn chữ), bật Chrome/Edge Memory Saver & tắt chạy nền.
  - Gộp `svchost.exe` tự thích ứng theo RAM thực (`SvcHostSplitThresholdInKB`), chuyển dịch vụ OEM thừa đa hãng (ASUS, Dell, HP, Lenovo, Acer, MSI...) sang `Manual` (tự bảo vệ driver Audio/Touchpad/Storage/Wi-Fi và bỏ qua dịch vụ Store đóng gói).
  - Tách riêng Telemetry (`DiagTrack`), Xbox & Game DVR, `SysMain`, `HVCI`, và tùy chọn nâng cao `Hypervisor (bcdedit)`.
- **App khởi động & Dịch vụ lẻ:** Quét đủ 5 nguồn Startup (`HKCU`, `HKLM`, `HKLM32`, `Folder-User`, `Folder-All`) và bật/tắt `Auto ↔ Manual` từng dịch vụ riêng lẻ.
- **Dọn ổ đĩa đa ổ (Rust đa luồng):** Quét song song 10 nhóm rác chuẩn Windows Disk Cleanup + Thùng rác (`$Recycle.Bin`) riêng từng ổ đĩa (`C:`, `D:`, `E:`...); người dùng toàn quyền chọn mục cần xóa.
- **Backup Snapshot & Restore 1-Click + Tự động cập nhật:**
  - Tự lưu trạng thái Registry, Service và Hypervisor nguyên bản vào `%LOCALAPPDATA%\LNTRAM\snapshot_origin.json` để khôi phục 1-click.
  - Tự nhúng UAC Manifest (`requireAdministrator`) ở bản Release và hỗ trợ 1 nút **Update** trực tiếp từ GitHub Releases.

## Tự build từ mã nguồn
```powershell
npm install
npx tauri build --no-bundle
```
File thực thi sẽ nằm tại `src-tauri/target/release/lntram.exe`.
