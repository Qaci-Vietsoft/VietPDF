# Công việc triển khai (Tasks) — `add-request-esignatures`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-request-esignatures --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-12.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/request-esignatures`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Luồng ký

- [ ] 2.1 Thống nhất API máy chủ điều phối với đội nền tảng, ghi `design.md`.
  Xác minh: `design.md` có API đã được xác nhận.
- [ ] 2.2 Giao diện lập luồng ký và trạng thái; client gọi máy chủ; kèm test tích hợp với máy chủ giả lập.
  Xác minh: test thứ tự chuyển ký và từ chối ký đạt.
- [ ] 2.3 Kiểm chứng ký tăng dần nhiều chữ ký giữ hiệu lực chữ ký trước; kèm unit test.
  Xác minh: unit test 3 chữ ký liên tiếp đều hợp lệ.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-request-esignatures`, commit riêng và ghi ngày archive vào sheet Tracking change.
