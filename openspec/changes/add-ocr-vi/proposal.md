# Đề xuất: Nhận dạng chữ tiếng Việt có dấu, chạy offline (`add-ocr-vi`)

## Vì sao (Why)

Phần lớn tài liệu giấy ở Việt Nam được scan thành PDF ảnh. Upstream có OCR đầy đủ quy trình (xoay, chỉnh nghiêng, khử nhiễu, màn hình kiểm tra theo độ tin cậy), nhưng engine mặc định `ocrs` chỉ nhận chữ Latin không dấu và model dùng giấy phép CC-BY-SA; Tesseract chỉ là engine phụ dùng bản đã cài trên máy.

## Thay đổi chính (What Changes)

- **Đóng gói engine nhận dạng tiếng Việt** (Tesseract với dữ liệu `vie`, Apache-2.0) chạy offline, không cần người dùng tự cài.
- **Lớp chữ ẩn tiếng Việt chuẩn NFC**, tìm và sao chép được.
- **Đo độ chính xác** trên bộ văn bản Việt mẫu và hiển thị vùng tin cậy thấp để người dùng kiểm tra.

### Không làm (Out of scope)

- Nhận dạng chữ viết tay.
- OCR bảng sang Excel (change GA `add-export-excel`).

### Điểm cần người duyệt chốt

- Ngưỡng độ chính xác nghiệm thu (đề xuất: tỉ lệ lỗi ký tự ≤ 5% trên bộ 20 trang văn bản in 300 dpi).
- Có giữ `ocrs` làm engine phụ không, xét giấy phép CC-BY-SA.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Scan & OCR.
- Dòng VS-FEAT-01: PDF-15.1 (OCR thêm dữ liệu tiếng Việt, đóng gói offline, đo độ chính xác · C+V · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `ocr-vietnamese`: Nhận dạng chữ tiếng Việt có dấu offline, tạo lớp chữ ẩn NFC và báo vùng tin cậy thấp.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-ocr`, `apps/pdfcraft-ocr-worker` (đóng gói Tesseract và `vie.traineddata`), bộ cài Windows và macOS (tăng dung lượng).
