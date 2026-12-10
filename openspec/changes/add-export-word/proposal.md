# Đề xuất: Xuất PDF sang Word giữ đoạn, bảng và chữ tiếng Việt (`add-export-word`)

## Vì sao (Why)

Người dùng thường cần lấy lại nội dung PDF để sửa trong trình soạn thảo. Upstream có xuất `.docx` nhưng tự đánh giá là một phần và mất bố cục (`create.export-docx`, #773); chữ tiếng Việt chưa được kiểm.

## Thay đổi chính (What Changes)

- **Xuất `.docx`** giữ thứ tự đoạn, tiêu đề, danh sách, bảng đơn giản và ảnh; chữ tiếng Việt chuẩn NFC đủ dấu.
- **Mở được bằng VietWord và Microsoft Word** không báo lỗi tệp.
- **Tôn trọng quyền tài liệu**: từ chối xuất tài liệu cấm sao chép; báo cần OCR khi trang chưa có lớp chữ.

### Không làm (Out of scope)

- Giữ bố cục giống hệt bản PDF (vị trí tuyệt đối từng dòng).
- Xuất sang PowerPoint.
- Xuất sang Excel (change GA `add-export-excel`).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Export PDF.
- Dòng VS-FEAT-01: PDF-06.1 (Sang Word · C một phần + V · Beta).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-export-word`: Xuất nội dung PDF có lớp chữ sang tệp Word giữ cấu trúc và chữ tiếng Việt.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-export` (`export/src`, đường `.docx`), `pdfcraft-ui-egui` (hộp thoại xuất).
