# Công việc triển khai (Tasks) — `add-shared-review`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-shared-review --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-26.1 (bình luận chung qua máy chủ).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/shared-review`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Xem xét chung

- [ ] 2.1 Thống nhất API máy chủ đồng bộ với đội nền tảng, ghi vào `design.md`.
  Xác minh: `design.md` có API đã được đội nền tảng xác nhận.
- [ ] 2.2 Client đồng bộ bình luận (XFDF) có hàng đợi offline; kèm unit test hợp nhất không trùng.
  Xác minh: unit test gửi lại sau mất mạng không trùng bình luận đạt.
- [ ] 2.3 Giao diện mời, trạng thái đồng bộ, kết thúc đợt; kèm test tích hợp với máy chủ giả lập.
  Xác minh: test tích hợp ba requirement đạt.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-shared-review`, commit riêng và ghi ngày archive vào sheet Tracking change.
