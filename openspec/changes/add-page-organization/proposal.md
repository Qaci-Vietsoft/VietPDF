# Đề xuất: Tổ chức trang, tài nguyên tài liệu, in và lưu an toàn (`add-page-organization`)

## Vì sao (Why)

Quản lý cấu trúc tài liệu (xoay, xóa, chèn, trích, tách, thay trang, gộp tệp giữ mục lục) và độ tin cậy khi lưu/in/khôi phục là nhóm thao tác cốt lõi của người dùng văn phòng Việt Nam. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 13, 20, 27, 28), `pdfcraft-organize`, `pdfcraft-print` và `pdfcraft-engine` đã có sẵn phần lớn tính năng này (kể cả `replace_pages` mà bảng cũ từng đánh dấu `C?`), nhưng cần đặc tả rõ chuẩn nghiệm thu tiếng Việt, bảo toàn dữ liệu khi gộp/tách và cơ chế lưu an toàn/khôi phục khi mất điện trên Windows và macOS.

## Thay đổi chính (What Changes)

- **Chuẩn hóa bộ thao tác Organize Pages**: lưới trang thu nhỏ cho phép xoay, xóa, chèn trang trắng hoặc trang từ PDF khác, kéo thả sắp xếp lại, trích trang, thay trang (`replace_pages` giữ annotation/link), gộp nhiều tệp giữ cây bookmark lồng nhau/link/form/layer/đính kèm, tách tệp (theo mỗi $N$ trang, tại trang chọn, theo dung lượng hoặc bookmark) và Undo/Redo đầy đủ.
- **Quản lý Layer, File đính kèm và Thuộc tính tài liệu**: bật/tắt layer (OCG), mở/trích xuất/thêm/xóa file đính kèm (hỗ trợ tên tiếng Việt) và xem/sửa metadata tài liệu (Title, Author, Subject, Keywords có dấu tiếng Việt).
- **In và Lưu an toàn**: in PDF qua hộp thoại in của hệ thống (Windows, macOS) giữ cấu hình trang in; lưu tăng dần (incremental save), ghi tệp nguyên tử kèm kiểm tra mở lại trước khi thay tệp gốc, tự lưu định kỳ mỗi phút và khôi phục bản chưa lưu khi ứng dụng tắt đột ngột.

### Không làm (Out of scope)

- Sửa chữ, thay ảnh, watermark, header/footer (PDF-07.1, đợt Beta).
- Bates numbering (không ưu tiên).

### Điểm cần kiểm chứng

- Xử lý xung đột tên trường form khi gộp hai PDF có trường trùng tên, và tiêu đề/thông báo tiếng Việt trên hộp thoại in Windows và macOS: kiểm chứng trên bản dựng Windows 10/11 x64 và macOS.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Organize Pages, Layers/Attachments, Print, Save.
- Dòng VS-FEAT-01: PDF-03.1 (Insert, Delete, Extract, Rotate, Split, Reorder, Replace; Combine Files · C · MVP · Must), PDF-10.1 (Layers, file đính kèm, thuộc tính tài liệu · C · MVP · Must), PDF-17.1 (Print, Page setup · C · MVP · Must), PDF-18.1 (Lưu, tự lưu, khôi phục · C · MVP · Must).
- Nhóm việc WBS: 4.4 Organize Pages (0,25), 4.9 Layers, Attachments (0,25), 4.11 Print (0,25), 4.12 Save (0,25 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: không có.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `page-organization`: Xoay, xóa, chèn, trích, tách, sắp xếp, thay trang, gộp nhiều tệp giữ bookmark/tài nguyên và Undo/Redo.
- `layers-attachments-properties`: Bật/tắt layer, quản lý tệp đính kèm và chỉnh sửa thuộc tính tài liệu.
- `printing-and-safe-save`: In tài liệu trên Windows và macOS và lưu an toàn (lưu tăng dần, ghi nguyên tử, tự lưu mỗi phút, khôi phục sau sự cố).

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate upstream liên quan** (chỉ khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-organize`: `crates/organize/src/import.rs`, `outline.rs`, `attachments.rs`, `labels.rs`.
  - `pdfcraft-engine`: `crates/engine/src/session/save.rs` (`save_bytes`, `check_save`, `mark_saved`), `crates/engine/src/history/`, `crates/engine/src/print*`.
  - `pdfcraft-print` và `pdfcraft-ui-egui`: `workflows/combine_ui/`, `workflows/print_ui/`, `recovery`.
