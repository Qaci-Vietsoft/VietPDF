# Đề xuất: Con dấu tiếng Việt và xuất tóm tắt chú thích (`add-vietnamese-stamps-summary`)

## Vì sao (Why)

Văn phòng Việt Nam quen đóng dấu "Đã duyệt", "Đã xem" lên văn bản và cần in danh sách góp ý để họp. Upstream đã có con dấu chuẩn, động, tự tạo (`comment.stamps-*`) và tóm tắt chú thích bố cục "chỉ chú thích" (`comment.summarize`, một phần), nhưng chưa có mẫu dấu tiếng Việt và chữ Việt trên dấu vướng lỗi font như hộp chữ.

## Thay đổi chính (What Changes)

- **Bộ dấu mẫu tiếng Việt**: "Đã duyệt", "Đã xem", "Không duyệt", "Bản nháp", "Mật"; dấu động ghi tên người đóng và ngày giờ theo định dạng `dd/mm/yyyy HH:mm`.
- **Dấu riêng**: người dùng tạo dấu từ ảnh hoặc chữ tiếng Việt và dùng lại.
- **Xuất tóm tắt chú thích** ra PDF tiếng Việt đúng dấu: trang, loại, tác giả, thời gian, nội dung, các trả lời; theo bộ lọc đang chọn.

### Không làm (Out of scope)

- Dấu có chữ ký số (thuộc nhóm ký số).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Comment.
- Dòng VS-FEAT-01: PDF-02.2 (Stamps · C+V · Beta · Should), PDF-02.3 (xuất tóm tắt chú thích · C? · Beta).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `vietnamese-stamps`: Bộ dấu mẫu tiếng Việt, dấu động có tên và ngày giờ, dấu riêng.
- `comment-summary-export`: Xuất tóm tắt chú thích ra PDF tiếng Việt theo bộ lọc đang chọn.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-annot` (dấu, `comment.stamps-*`), `pdfcraft-ui-egui` (bảng dấu, xuất tóm tắt).
- Dùng bộ nhúng font tiếng Việt dùng chung từ `add-annotations`.
