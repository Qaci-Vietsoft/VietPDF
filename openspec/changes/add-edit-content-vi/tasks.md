# Công việc triển khai (Tasks) — `add-edit-content-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-edit-content-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-07.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-content-editing-vi`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Sửa chữ tiếng Việt

- [ ] 2.1 Phát hiện ký tự thiếu trong font subset khi sửa chữ và chèn đoạn chạy bằng font tiếng Việt nhúng; kèm unit test.
  Xác minh: unit test "Công ty Cổ phần Đại Việt" không có `?`, trích xuất khớp NFC.

## 3. Ảnh, watermark, header/footer

- [ ] 3.1 Kiểm chứng thay ảnh, watermark, header/footer upstream (`page_images_move_turn_replace_and_delete`, `watermarks_rotate_fade_and_can_go_behind`) với chữ tiếng Việt và mẫu `Trang {n}/{N}`; bổ sung test.
  Xác minh: `cargo test -p pdfcraft-edit` đạt; test footer 10 trang đạt.

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-edit-content-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
