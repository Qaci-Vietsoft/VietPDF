# Công việc triển khai (Tasks) — `add-redact-pii-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-redact-pii-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-14.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/redaction-pii-vi`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Gợi ý và áp dụng che

- [ ] 2.1 Bộ phát hiện CCCD/SĐT/STK Việt Nam (regex + kiểm tra ngữ cảnh) chạy trên máy; kèm unit test dương tính và âm tính.
  Xác minh: unit test 3 trường hợp đúng và 2 trường hợp không gợi ý nhầm đạt.
- [ ] 2.2 Bảng duyệt gợi ý và áp dụng che thật bằng `protect.apply-redactions`; kèm test tích hợp.
  Xác minh: test xác nhận chữ trong vùng che không còn trích xuất được, vùng bỏ chọn giữ nguyên.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-redact-pii-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
