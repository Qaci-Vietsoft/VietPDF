# Đề xuất: Ký số bằng USB token CA Việt Nam theo PAdES B-B (`add-local-digital-signing-vn`)

## Vì sao (Why)

Văn bản điện tử ở Việt Nam cần ký số bằng chứng thư của CA được cấp phép, phần lớn nằm trên USB token. Upstream có ký CAdES/PAdES B-B và ký qua kho chứng thư Windows (`sign.cades-pades-bb`, `sign.windows-cert-store`, shipped), nhưng PKCS#11 ở trạng thái `planned` và mẫu hiển thị chữ ký chỉ một phần.

## Thay đổi chính (What Changes)

- **Ký bằng USB token** qua PKCS#11 (thư viện của nhà cung cấp token) và qua kho chứng thư hệ điều hành (Windows CNG, macOS Keychain).
- **Mẫu hiển thị chữ ký** theo thể thức văn bản hành chính (Nghị định 30/2020/NĐ-CP): ảnh chữ ký, họ tên, cơ quan, thời gian ký, chữ tiếng Việt đủ dấu.
- **Chuẩn PAdES B-B**, chữ ký hợp lệ khi mở bằng Adobe Acrobat.

### Không làm (Out of scope)

- Ký từ xa qua API của CA (change `add-remote-ca-signing`).
- Dấu thời gian và dữ liệu thu hồi PAdES B-T/B-LT (change GA `add-pades-long-term`).
- Gửi nhiều người ký (change GA `add-request-esignatures`).

### Điểm cần người duyệt chốt

- Danh sách token cần hỗ trợ ở đợt Beta (ví dụ token của VNPT-CA, Viettel-CA, BKAV-CA, FPT-CA) và việc mượn token thật để kiểm thử.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Use a Certificate.
- Dòng VS-FEAT-01: PDF-11.1 (Ký số, token PKCS#11, mẫu NĐ 30, PAdES B-B · C+V · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `digital-signing-token-vn`: Ký số PAdES B-B bằng USB token (PKCS#11) hoặc kho chứng thư hệ điều hành, với mẫu hiển thị theo thể thức văn bản hành chính.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-sign` (thêm PKCS#11, mẫu hiển thị), `pdfcraft-ui-egui` (hộp thoại ký, nhập PIN).
- Thư viện PKCS#11 do nhà cung cấp token cài trên máy; VietPDF chỉ nạp động, không đóng gói.
