# Đề xuất: Gửi tài liệu cho nhiều người ký theo thứ tự (`add-request-esignatures`)

## Vì sao (Why)

Hợp đồng, tờ trình thường cần nhiều người ký nháy rồi người có thẩm quyền ký chính theo thứ tự. Upstream không có (`sign.request-esignatures` = na); cần máy chủ điều phối.

## Thay đổi chính (What Changes)

- **Lập luồng ký**: danh sách người ký theo thứ tự, vai trò ký nháy hoặc ký chính, vị trí ký.
- **Thông báo và theo dõi** trạng thái từng người qua tài khoản Viet Dragon AI.
- **Tài liệu cuối** có đủ chữ ký theo thứ tự, ai mở cũng xác minh được.

### Không làm (Out of scope)

- Ký song song không theo thứ tự.
- Người ký ngoài hệ sinh thái Viet Dragon AI.

### Điểm cần người duyệt chốt

- Máy chủ điều phối luồng ký thuộc hạ tầng Viet Dragon AI; cần thống nhất với đội nền tảng (có thể dùng chung với `add-shared-review`).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Request e-signatures.
- Dòng VS-FEAT-01: PDF-12.1 (Gửi nhiều người ký theo thứ tự · M · GA · Could).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `request-esignatures`: Lập luồng ký nhiều người theo thứ tự (ký nháy, ký chính) qua máy chủ của hệ sinh thái.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- Máy chủ điều phối của hệ sinh thái (ngoài repo VietPDF), `pdfcraft-sign` (ký tăng dần nhiều chữ ký).
