# Đề xuất: Tạo biểu mẫu với tên trường và giá trị tiếng Việt (`add-prepare-form-vi`)

## Vì sao (Why)

Văn phòng cần biến tờ khai, đơn từ thành biểu mẫu điền được. Sheet ghi "upstream chỉ điền form", nhưng khảo sát cho thấy upstream đã có thêm trường các loại (`form.add-*`, shipped) và tự nhận diện trường (`form.auto-detect-fields`, một phần); phần còn thiếu là tiếng Việt.

## Thay đổi chính (What Changes)

- **Thêm trường** ô chữ, hộp kiểm, radio, danh sách, trường chữ ký; đặt tên, chú thích, giá trị mặc định tiếng Việt hiển thị đủ dấu.
- **Tự nhận diện trường** trên biểu mẫu hành chính Việt Nam (dòng kẻ chấm, ô vuông) để gợi ý vị trí trường.

### Không làm (Out of scope)

- JavaScript tính toán trong biểu mẫu (xem change `add-javascript-sandbox`).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Prepare Form.
- Dòng VS-FEAT-01: PDF-09.1 (Tạo form · M, khảo sát: C · GA · Could).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `form-preparation-vi`: Thêm và tự nhận diện trường biểu mẫu, tên và giá trị tiếng Việt hiển thị đủ dấu.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-forms` (`form.add-*`, `auto-detect-fields`), bộ nhúng font tiếng Việt dùng chung.
