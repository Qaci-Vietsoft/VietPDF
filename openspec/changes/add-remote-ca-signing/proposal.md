# Đề xuất: Ký số từ xa qua dịch vụ của CA Việt Nam (`add-remote-ca-signing`)

## Vì sao (Why)

Nhiều CA Việt Nam cung cấp ký số từ xa (chứng thư lưu ở máy chủ HSM của CA, xác thực bằng ứng dụng điện thoại), giúp người dùng ký mà không cần USB token. Upstream không có tính năng này.

## Thay đổi chính (What Changes)

- **Ký từ xa** qua API của CA: người dùng đăng nhập tài khoản ký số của CA, xác nhận trên điện thoại, VietPDF chỉ gửi giá trị băm của tài liệu.
- **Chữ ký PAdES B-B** nhúng vào tài liệu giống ký bằng token, dùng chung mẫu hiển thị.

### Không làm (Out of scope)

- Lưu mật khẩu tài khoản CA trong VietPDF.
- Gửi toàn bộ tài liệu lên máy chủ CA.

### Điểm cần người duyệt chốt

- CA đầu tiên hỗ trợ và hợp đồng API (tài liệu kỹ thuật, môi trường thử).
- Cách lưu token đăng nhập (kho bảo mật hệ điều hành).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Use a Certificate.
- Dòng VS-FEAT-01: PDF-11.1 (ký từ xa qua API của CA · M · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `remote-ca-signing`: Ký số PAdES B-B qua dịch vụ ký từ xa của CA, chỉ gửi giá trị băm của tài liệu.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- Module mới trong `pdfcraft-sign` cho ký từ xa (chữ ký tách rời từ giá trị băm), adapter theo từng CA.
