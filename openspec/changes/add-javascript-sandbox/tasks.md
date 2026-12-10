# Công việc triển khai (Tasks) — `add-javascript-sandbox`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-javascript-sandbox --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-25.1 (chạy JavaScript có hỏi, cách ly).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/javascript-sandbox-prompt`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. JavaScript có hỏi

- [ ] 2.1 Hộp thoại hỏi và lưu lựa chọn theo dấu vân tay nội dung; kèm unit test.
  Xác minh: unit test tệp bị sửa thì hỏi lại đạt.
- [ ] 2.2 Kiểm chứng sandbox chặn tệp, mạng, clipboard (`the_sandbox_has_no_host_access`) và bổ sung test chặn gửi mạng.
  Xác minh: test chặn mạng đạt, số yêu cầu mạng `0`.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-javascript-sandbox`, commit riêng và ghi ngày archive vào sheet Tracking change.
