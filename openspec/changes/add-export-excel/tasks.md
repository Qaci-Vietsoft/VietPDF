# Công việc triển khai (Tasks) — `add-export-excel`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-export-excel --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-06.1 (phần xuất sang Excel).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-export-excel`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Xuất Excel

- [ ] 2.1 Nhận diện bảng từ vị trí chữ và đường kẻ, ghi `.xlsx`; kèm unit test bảng có ô gộp.
  Xác minh: unit test bảng 10×5 có ô gộp đạt; tệp mở được bằng VietCell và Excel.
- [ ] 2.2 Chuyển số kiểu Việt Nam thành số; kèm unit test.
  Xác minh: unit test `1.234.567,89` → 1234567.89 đạt.
- [ ] 2.3 Nối OCR tiếng Việt cho trang scan và tô ô tin cậy thấp; kèm test tích hợp.
  Xác minh: test tích hợp bảng scan 6×4 đạt.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-export-excel`, commit riêng và ghi ngày archive vào sheet Tracking change.
