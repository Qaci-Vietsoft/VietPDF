# Công việc triển khai (Tasks) — `add-read-aloud-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-read-aloud-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-01.4.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/read-aloud-vi`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Đọc to

- [ ] 2.1 Chọn thư viện TTS đa nền tảng có giấy phép hợp lệ (ví dụ crate `tts`, MIT) và ghi vào `design.md`.
  Xác minh: `design.md` có quyết định thư viện, `cargo deny check licenses` đạt.
- [ ] 2.2 Cài đặt đọc trang/vùng chọn theo thứ tự đọc, tô sáng câu đang đọc, phát hiện thiếu giọng tiếng Việt; kèm unit test tách câu tiếng Việt.
  Xác minh: unit test tách câu và chọn giọng `vi` đạt; thử thủ công trên Windows và macOS có giọng Việt.
- [ ] 2.3 Thanh điều khiển phát (phát, tạm dừng, dừng, tốc độ) trong `pdfcraft-ui-egui`; kèm test tích hợp với TTS giả lập.
  Xác minh: test tích hợp tạm dừng/tiếp tục và đổi tốc độ đạt.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-read-aloud-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
