# Đề xuất: Tự gắn thẻ cấu trúc cho tài liệu tiếng Việt (`add-autotag`)

## Vì sao (Why)

Tài liệu chưa gắn thẻ không đọc được đúng thứ tự bằng trình đọc màn hình. Upstream có tự gắn thẻ ở mức một phần (`a11y.autotag`, có xem trước không sửa tệp).

## Thay đổi chính (What Changes)

- **Tự gắn thẻ** tiêu đề, đoạn, danh sách, bảng, ảnh; đặt ngôn ngữ `vi`.
- **Xem trước** kết quả và chỉnh trước khi ghi vào tệp.

### Không làm (Out of scope)

- Gắn thẻ công thức toán.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Accessibility.
- Dòng VS-FEAT-01: PDF-22.1 (Autotag · M, khảo sát: C một phần · GA).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-autotag-vi`: Tự gắn thẻ cấu trúc có xem trước, ngôn ngữ tiếng Việt.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-a11y` (`a11y.autotag`).
