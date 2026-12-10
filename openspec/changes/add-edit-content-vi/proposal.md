# Đề xuất: Sửa chữ tiếng Việt, thay ảnh, watermark và header/footer (`add-edit-content-vi`)

## Vì sao (Why)

Người dùng cần sửa lỗi chính tả, thay logo hay thêm chữ "BẢN SAO" mà không phải quay về tệp gốc. Upstream có sửa chữ (`edit.text-edit`, một phần, yếu với font subset), thay ảnh, watermark, header/footer, nền (shipped), nhưng chữ tiếng Việt chưa được kiểm và dễ thành `?` khi font nhúng thiếu ký tự.

## Thay đổi chính (What Changes)

- **Sửa chữ tiếng Việt**: khi chữ mới có ký tự không có trong font subset của tài liệu, dùng font tiếng Việt nhúng thay thế gần nhất thay vì `?`.
- **Thay ảnh** trên trang, giữ vị trí và kích thước.
- **Watermark, header/footer** với chữ tiếng Việt và số trang dạng `Trang 1/10`.

### Không làm (Out of scope)

- Đánh số Bates (không ưu tiên).
- Sửa bố cục nhiều cột, chảy chữ qua trang.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Edit PDF.
- Dòng VS-FEAT-01: PDF-07.1 (Sửa chữ, thay ảnh, watermark, header/footer · C?/M · Beta).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-content-editing-vi`: Sửa chữ tiếng Việt, thay ảnh, thêm watermark và header/footer tiếng Việt.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-edit` (`edit.text-edit`, `image-replace`, `watermark-*`, `header-footer-*`), `pdfcraft-fonts` (font thay thế).
