# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (chỉ áp dụng sửa đổi/bổ sung sau khi system design chung và quy ước đường dẫn/dữ liệu trên F-Eco được duyệt).

## Bối cảnh (Context)

`pdfcraft-organize`, `pdfcraft-print` và `pdfcraft-engine` đã triển khai sẵn hầu hết yêu cầu tổ chức trang, lớp/đính kèm, in và lưu an toàn (xem `docs/upstream-audit.md` dòng 13, 20, 27, 28). Change này chủ yếu kiểm chứng trên Windows 10/11 x64 với tên file tiếng Việt và bổ sung định hướng lưu trữ bản khôi phục vào thư mục dữ liệu ứng dụng theo chuẩn F-Eco (`FECO_APP_DATA_DIR`).

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Tận dụng nguyên vẹn engine `pdfcraft-organize` (flat page tree copy-on-write, `replace_pages`, `combine`, `split`), `pdfcraft-print` (`craft-print`/`winprint`) và `Session::save_bytes` / `check_save` / `RecoverySnapshot`.
- Xác định đường dẫn lưu tự động/khôi phục phù hợp với F-Launcher (`FECO_APP_DATA_DIR` khi mở từ launcher hoặc AppData cục bộ khi chạy độc lập).

**Không thuộc phạm vi:**
- Chia sẻ/đồng bộ thư mục làm việc qua mạng.
- Sửa kiến trúc rendering/spooler in ngoài phạm vi Windows 10/11 x64 và macOS ở MVP.

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Vị trí lưu bản chụp tự lưu & khôi phục (`autosave` / `recovery`)
- **Phương án sơ bộ:** Kế thừa `craft::platform::autosave` với thư mục gốc ưu tiên `FECO_APP_DATA_DIR` (nếu có trong môi trường F-Launcher) hoặc thư mục AppData chuẩn Windows, bảo đảm giữ nguyên bản khôi phục qua các lần cập nhật app.
- **Chờ system design chốt:** Chính sách mã hóa bản tạm khi tài liệu gốc có mật khẩu (upstream hiện có `core.encrypted-autosave`) và ngưỡng giữ số bản chụp tối đa.

### 2. Xử lý xung đột tên trường form khi gộp tệp
- **Phương án sơ bộ:** Sử dụng sẵn `combine_field_conflicts` / `combine_grouped` của `pdfcraft-organize` và kiểm chứng thông điệp tiếng Việt trong hộp thoại Combine.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Trình điều khiển máy in Windows thu nhỏ ảnh lớn (> $2^{22}$ pixel)]** → **Giảm thiểu:** Upstream đã có `pdfcraft_optimize::tile_large_images` cho luồng in Windows; cần kiểm thử thực tế với bản scan khổ lớn qua `Microsoft Print to PDF`.
- **[Rủi ro: Tên tệp đính kèm / thuộc tính dùng encoding cũ khi mở PDF Việt Nam lâu năm]** → **Giảm thiểu:** Giữ nguyên byte gốc nếu không sửa và chuẩn hóa UTF-16BE / UTF-8 khi người dùng nhập giá trị mới.
