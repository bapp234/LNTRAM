# Project Rules — LNTRAM (Rust + Tauri v2)

## 1. Hard Limit: Tối đa 500 dòng code thực (SLOC) mỗi file
- **Mọi file mã nguồn (`.rs`, `.ts`, `.js`, `.css`, `.html`) tuyệt đối không được vượt quá 500 dòng code thực (không tính dòng trống và dòng comment).**
- Nếu một file có nguy cơ chạm dòng **501**, **bắt buộc** phải tách ngay thành các module/file con rõ trách nhiệm trước khi thêm tính năng mới.
- Trước khi hoàn thành mỗi nhánh, chạy kiểm tra SLOC tất cả file trong `src/` và `src-tauri/src/`.

## 2. Kiến trúc & Stack cố định
- **Backend:** Rust + Tauri v2 (gọi Win32 API / Registry / SCM trực tiếp, tránh phụ thuộc PowerShell nặng trừ nơi WMI/CIM bắt buộc và có kế hoạch thay bằng Win32 thuần).
- **Frontend:** Thuần **HTML5 + CSS3 + TypeScript nhẹ** (Vite bundle), không cài framework UI nặng (React/Vue/Angular).
- **Triết lý vận hành:** **Apply Once · 0 MB chạy nền** (không tạo daemon/tray chạy ngầm 24/7).

## 3. Quy tắc an toàn hệ thống (Windows 10/11)
- Mọi thao tác thay đổi Registry, Service hoặc Scheduled Task **bắt buộc** phải lưu trạng thái ban đầu vào file Backup Snapshot JSON trước khi áp dụng để hỗ trợ **Restore 1-Click**.
- Không tự ý tắt Windows Defender ngầm và không tắt Pagefile trên máy 4–8 GB RAM.
- Với **VBS / HVCI (Memory Integrity)**: luôn tách riêng và yêu cầu xác nhận rõ trade-off bảo mật + nhắc khởi động lại.
