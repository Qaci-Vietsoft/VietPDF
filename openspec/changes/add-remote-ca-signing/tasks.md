# Công việc triển khai (Tasks) — `add-remote-ca-signing`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-remote-ca-signing --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-11.1 (ký từ xa qua API của CA).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/remote-ca-signing`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Ký từ xa

- [ ] 2.1 Chốt hợp đồng API với CA đầu tiên, ghi vào `design.md`.
  Xác minh: `design.md` có luồng API đã được CA xác nhận.
- [ ] 2.2 Cài đặt ký tách rời từ giá trị băm và adapter CA đầu tiên; kèm unit test với máy chủ giả lập.
  Xác minh: unit test xác nhận dữ liệu gửi đi chỉ có giá trị băm; chữ ký nhúng hợp lệ.
- [ ] 2.3 Xử lý từ chối, hết thời gian chờ; lưu mã đăng nhập vào kho bảo mật hệ điều hành; kèm test tích hợp.
  Xác minh: test lỗi đạt; tệp cấu hình không chứa bí mật dạng rõ.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-remote-ca-signing`, commit riêng và ghi ngày archive vào sheet Tracking change.
