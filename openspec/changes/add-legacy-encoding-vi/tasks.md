# Công việc triển khai (Tasks) — `add-legacy-encoding-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-legacy-encoding-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-16.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/legacy-vietnamese-encoding`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Chuyển mã

- [ ] 2.1 Bảng chuyển TCVN3 và VNI sang Unicode NFC, nhận biết theo tên font; kèm unit test cho đủ 134 ký tự có dấu.
  Xác minh: unit test chuyển đủ ký tự có dấu và không đổi chữ Unicode thường.
- [ ] 2.2 Áp dụng ở sao chép, tìm kiếm (kể cả không dấu) và công tắc trong cài đặt; kèm test tích hợp với PDF mẫu.
  Xác minh: test tích hợp sao chép, tìm `viet nam` và tắt chuyển đổi đạt.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-legacy-encoding-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
