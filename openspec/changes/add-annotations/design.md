# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (chỉ bắt đầu code sau khi system design và ADR nhúng font tiếng Việt dùng chung được duyệt).

## Bối cảnh (Context)

`pdfcraft-annot` đã hỗ trợ đầy đủ vòng đời chú thích (tạo, sửa, trả lời, khóa, ẩn, XFDF) nhưng hộp chữ trong `crates/annot/src/appearance.rs` chỉ dùng Helvetica WinAnsi và đường Type 3 riêng cho tiếng Thái (`pdfcraft_fonts::shaped_text`), khiến chữ Việt ngoài WinAnsi bị từ chối hoặc mất dấu.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Dùng lại toàn bộ engine chú thích và XFDF của `pdfcraft-annot` và `pdfcraft-xfdf`.
- Thiết kế cơ chế nhúng font tiếng Việt dùng chung cho cả hộp chữ (`pdfcraft-annot`) và điền form (`pdfcraft-forms` ở change `add-forms-security`).
- Tái sử dụng hàm chuẩn hóa/gập dấu tiếng Việt (từ `add-viewing-search-vi`) cho bộ lọc tìm kiếm bảng Chú thích.

**Không thuộc phạm vi:**
- Con dấu tiếng Việt ("Đã duyệt", "Đã xem") và xuất tóm tắt chú thích (Beta).
- Bình luận đồng bộ qua máy chủ S3 (Beta).

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Cơ chế nhúng font tiếng Việt cho appearance stream (`/AP /N`)
- **Phương án sơ bộ:** Mở rộng `pdfcraft-fonts` (tái sử dụng nền `Type 0` / CIDFont `Identity-H` hoặc cơ chế subset TrueType/Type 3 có `ToUnicode` đang dùng trong `pdfcraft-create` / `pdfcraft-edit` / `pdfcraft-fonts`) để `crates/annot/src/appearance.rs` nhúng subset font Latin mở rộng phủ đủ Unicode tiếng Việt khi văn bản chứa ký tự ngoài WinAnsi, đồng thời đo độ rộng/ngắt dòng theo đúng metrics của font đó.
- **Lựa chọn thay thế:** Mở rộng cơ chế `Type 3` glyph riêng tương tự tiếng Thái của upstream. Tuy nhiên Type 0 TrueType subset giúp văn bản chọn/tìm được mượt trên Acrobat/Foxit/Edge và dung lượng nhỏ hơn khi nội dung dài.
- **Chờ system design chốt:** Lựa chọn họ font nhúng mặc định đạt chuẩn giấy phép F-Eco (ví dụ Noto Sans / Inter / Be Vietnam Pro theo OFL-1.1) và quyết định dùng Type 0 TrueType subset hay Type 3 dùng chung với `add-forms-security`.

### 2. Tìm kiếm không dấu trong bảng Chú thích
- **Phương án sơ bộ:** Tái sử dụng hàm gập dấu tiếng Việt (NFD → bỏ combining marks, `đ`/`Đ` → `d`) trong `crates/ui-egui/src/tools/comments/` khi khớp chuỗi lọc nội dung, phản hồi và tác giả.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Tăng dung lượng tệp PDF khi nhúng font mỗi lần thêm hộp chữ]** → **Giảm thiểu:** Dùng subset font (chỉ nhúng glyph thực sự dùng) và chia sẻ một font resource chung trong tài liệu nếu nhiều hộp chữ dùng cùng font.
- **[Rủi ro: Ngắt dòng & khung hộp chữ khác nhau giữa egui khi gõ và appearance khi lưu]** → **Giảm thiểu:** Dùng chung hàm đo chiều rộng + chiều cao (`reach`) giữa trình soạn thảo `ui-egui` và `annot::appearance`.
