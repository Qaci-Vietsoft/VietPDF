# Công việc triển khai (Tasks) — `add-ocr-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-ocr-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-15.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/ocr-vietnamese`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. OCR tiếng Việt

- [ ] 2.1 Đóng gói Tesseract và `vie.traineddata` vào bản cài Windows và macOS, chọn làm engine mặc định cho tiếng Việt; kiểm giấy phép.
  Xác minh: bản cài chạy OCR tiếng Việt trên máy chưa cài Tesseract; `cargo deny check licenses` đạt.
- [ ] 2.2 Chuẩn hóa NFC cho lớp chữ OCR; kèm unit test.
  Xác minh: unit test đầu ra NFC đạt.
- [ ] 2.3 Lập bộ mẫu 20 trang và công cụ đo tỉ lệ lỗi ký tự; chạy đo và ghi kết quả.
  Xác minh: báo cáo đo có tỉ lệ lỗi ký tự không vượt ngưỡng đã chốt.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-ocr-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
