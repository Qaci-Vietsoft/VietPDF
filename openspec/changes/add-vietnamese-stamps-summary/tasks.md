# Công việc triển khai (Tasks) — `add-vietnamese-stamps-summary`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-vietnamese-stamps-summary --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-02.2, PDF-02.3 (phần xuất tóm tắt).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/vietnamese-stamps`, `specs/comment-summary-export`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Con dấu tiếng Việt

- [ ] 2.1 Thêm bộ dấu mẫu tiếng Việt và dấu động định dạng ngày Việt Nam, vẽ bằng font tiếng Việt nhúng; kèm unit test appearance.
  Xác minh: unit test dấu "Đã duyệt" không có `?`, chữ trích xuất khớp NFC; test định dạng `dd/mm/yyyy HH:mm` đạt.
- [ ] 2.2 Kiểm chứng tạo/dùng lại dấu riêng từ ảnh và chữ tiếng Việt (`ui-egui/tests/it/stamps.rs::creating_placing_and_keeping_custom_stamps`) và bổ sung test chữ có dấu.
  Xác minh: test stamps đạt trên Windows và macOS.

## 3. Xuất tóm tắt chú thích

- [ ] 3.1 Mở rộng `comment.summarize` xuất theo bộ lọc đang chọn, chữ tiếng Việt đủ dấu; kèm test tích hợp.
  Xác minh: test xuất 5/12 chú thích theo tác giả đạt, tệp gốc giữ nguyên SHA-256.

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-vietnamese-stamps-summary`, commit riêng và ghi ngày archive vào sheet Tracking change.
