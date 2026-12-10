# LNTRAM — Tối ưu RAM & Hệ thống cho Windows 10 / 11

**LNTRAM** là phần mềm tối ưu gọn nhẹ giúp laptop Windows 10/11 (đặc biệt các máy **RAM 4–8 GB**) chạy mượt hơn khi mở nhiều tab trình duyệt, làm việc đa nhiệm hoặc chơi game.

- **Không cần cài đặt:** Chỉ 1 file `LNTRAM.exe` duy nhất (~7–8 MB), mở lên dùng ngay.
- **Mặc định 0 MB chạy nền:** Áp dụng tối ưu 1 lần rồi tắt app — không chiếm RAM ngầm.
- **An toàn & Có khôi phục 1-Click:** Tự động sao lưu toàn bộ cấu hình gốc trước khi sửa để bạn hoàn tác bất cứ lúc nào.

---

## Tải về
Vào mục **[Releases](https://github.com/bapp234/LNTRAM/releases/latest)** ở cột bên phải, tải file **`LNTRAM.exe`** mới nhất và mở trực tiếp *(bấm **Yes** khi Windows hỏi quyền Administrator)*.

---

## Hướng dẫn sử dụng nhanh

### 1. Tab `Tổng quan` — Xem RAM & Giải phóng tức thì
- **Giải phóng nhẹ:** Thu hồi RAM thừa từ các tiến trình nền đang rảnh (bỏ qua cửa sổ bạn đang làm việc → mượt, không khựng).
- **Xả sâu (RAMMap):** Xả mạnh bộ nhớ tạm, bộ nhớ chờ và cache hệ thống (tương đương công cụ RAMMap của Microsoft) — nên bấm ngay trước khi mở game, giả lập hoặc nhiều tab nặng.
- **Auto-Guard (Khay hệ thống):**
  - Mặc định **Tắt** (đóng cửa sổ là thoát hẳn, 0 MB RAM nền).
  - Nếu muốn tự động canh RAM: bật **Auto-Guard**, chọn **Ngưỡng (%)**, **Chu kỳ lặp (phút)** và **Mức xả (Nhẹ / Xả sâu)**. Khi đóng cửa sổ, phần mềm tự hủy giao diện và chỉ hiện **icon `% RAM` trực tiếp dưới khay hệ thống** *(xanh < 70%, vàng 70–84%, đỏ ≥ 85%, chỉ tốn ~6 MB RAM)*. Chuột phải vào icon để giải phóng nhanh hoặc thoát hẳn.

### 2. Tab `Tối ưu` — Giảm mức RAM nền cố định của Windows
Chọn nhanh 1 trong 3 mức hoặc tick riêng từng mục theo nhu cầu:
- **An toàn:** Tắt gợi ý/quảng cáo nền, tắt hiệu ứng kính mờ (vẫn giữ mịn chữ), bật chế độ tiết kiệm RAM cho Chrome & Edge.
- **Đa nhiệm 4–8GB:** Gộp tiến trình `svchost.exe`, chuyển dịch vụ thừa của hãng máy (ASUS, Dell, HP, Lenovo, Acer, MSI...) sang chạy thủ công, tắt `SysMain`, `Telemetry`, `Xbox nền` *(không ảnh hưởng Touchpad, Âm thanh, Wi-Fi hay Defender)*.
- **Tối đa (≤ 3GB):** Tùy chọn nâng cao tắt `Memory Integrity (HVCI)` và `Hypervisor` *(chỉ bật nếu bạn không dùng giả lập Hyper-V, Docker hay WSL2)*.

> **Lưu ý:** Mục gắn nhãn **Ăn ngay** có tác dụng lập tức; mục gắn nhãn **Cần Restart** sẽ áp dụng đủ sau lần khởi động lại máy tiếp theo.

### 3. Tab `App khởi động` — Quản lý ứng dụng & dịch vụ lẻ
- **Tự khởi động cùng Windows:** Tắt bớt các app tự mở lúc bật máy (không xóa app, lúc cần vẫn mở bình thường).
- **Dịch vụ nền & OEM:** Bấm **Chuyển Manual** hoặc **Bật Auto** riêng lẻ cho từng dịch vụ.

### 4. Tab `Dọn ổ đĩa` — Dọn rác toàn bộ các ổ `C:`, `D:`, `E:`...
1. Bấm **Quét rác** để kiểm tra dung lượng rác trên tất cả các ổ đĩa (tệp tạm Windows, cache Windows Update cũ, DirectX Shader, Thumbnail, cache trình duyệt, Thùng rác từng ổ).
2. Tự tick chọn các mục muốn dọn *(Thùng rác và Cache trình duyệt mặc định bỏ tick để bạn tự quyết)* rồi bấm **Dọn mục đã chọn**.

### 5. Tab `Khôi phục` — Hoàn tác 1-Click & Cập nhật trực tuyến
- **Khôi phục nguyên bản:** Trả lại toàn bộ Registry, dịch vụ và Hypervisor về đúng trạng thái ban đầu trước khi tối ưu.
- **Update:** Bấm 1 nút để tự kiểm tra và cập nhật lên phiên bản `LNTRAM.exe` mới nhất trực tiếp từ GitHub.

---

## Câu hỏi thường gặp
- **Tối ưu xong có bị mất dữ liệu hay hỏng phần mềm không?** Không. LNTRAM không xóa file cá nhân, không tắt Windows Defender, không tắt Pagefile và luôn sao lưu trạng thái gốc trước khi thay đổi.
- **Tại sao Windows 11 bấm xả RAM xong lát sau vẫn tăng lại?** Đó là cơ chế bình thường của Windows khi bạn mở thêm app/tab mới; phần tối ưu ở tab **Tối ưu** giúp hạ vĩnh viễn mức RAM nền của hệ điều hành, còn nút **Xả sâu** giúp dọn RAM tức thời khi cần chạy tác vụ nặng.
