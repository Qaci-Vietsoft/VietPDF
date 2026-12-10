# Đề xuất: Xác minh chữ ký số theo danh sách CA Việt Nam, báo bằng tiếng Việt (`add-signature-validation-vi`)

## Vì sao (Why)

Người nhận văn bản cần biết chữ ký có hợp lệ và tài liệu có bị sửa sau khi ký. Upstream đã xác minh chữ ký và phát hiện sửa sau khi ký (`sign.validate-all`, `sign.changes-after-signing`, shipped), nhưng chưa tin cậy sẵn chứng thư gốc của CA Việt Nam và thông báo còn tiếng Anh.

## Thay đổi chính (What Changes)

- **Tin cậy chứng thư gốc** của Root CA quốc gia và các CA công cộng Việt Nam được cấp phép.
- **Bảng chữ ký tiếng Việt**: hợp lệ, không hợp lệ, không xác định; người ký, thời điểm ký, tài liệu có bị sửa sau khi ký.

### Không làm (Out of scope)

- Kiểm tra thu hồi trực tuyến (OCSP/CRL) — thuộc change GA `add-pades-long-term`.

### Điểm cần người duyệt chốt

- Nguồn và cách cập nhật danh sách chứng thư gốc CA Việt Nam (đóng gói theo bản phát hành).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Use a Certificate.
- Dòng VS-FEAT-01: PDF-11.1 (xác minh chữ ký · C+V · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `signature-validation-vi`: Xác minh chữ ký số với chứng thư gốc CA Việt Nam và báo kết quả bằng tiếng Việt.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-sign` (kho tin cậy), `pdfcraft-ui-egui` (bảng chữ ký tiếng Việt), catalog `vi`.
