# Đề xuất: Dấu thời gian và dữ liệu thu hồi cho chữ ký dài hạn PAdES B-LT (`add-pades-long-term`)

## Vì sao (Why)

Hợp đồng, văn bản lưu trữ lâu năm cần chữ ký còn kiểm được sau khi chứng thư hết hạn. Upstream có B-T và LTV một phần, dữ liệu thu hồi phải do người gọi cung cấp (`sign.pades-bt`, `sign.ltv`, `sign.ocsp-crl`, partial).

## Thay đổi chính (What Changes)

- **Dấu thời gian** từ máy chủ TSA của CA Việt Nam khi ký (PAdES B-T).
- **Tự lấy dữ liệu thu hồi** OCSP/CRL của CA Việt Nam và nhúng vào tài liệu (PAdES B-LT).
- **Báo rõ** khi không có mạng để lấy dấu thời gian hoặc dữ liệu thu hồi.

### Không làm (Out of scope)

- PAdES B-LTA (dấu thời gian lưu trữ định kỳ).

### Điểm cần người duyệt chốt

- Danh sách máy chủ TSA mặc định và việc người dùng tự cấu hình TSA.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Use a Certificate.
- Dòng VS-FEAT-01: PDF-11.1 (PAdES B-LT: dấu thời gian, dữ liệu kiểm tra thu hồi · C một phần + V · GA).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pades-long-term`: Ký PAdES B-T với dấu thời gian và B-LT với dữ liệu thu hồi tự lấy từ CA Việt Nam.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-sign` (TSA client, lấy OCSP/CRL), cấu hình mạng khi ký (chỉ khi người dùng chọn).
