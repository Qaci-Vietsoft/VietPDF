# Công việc triển khai (Tasks) — `add-export-word`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-export-word --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-06.1 (phần xuất sang Word).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-export-word`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Xuất Word

- [ ] 2.1 Đánh giá đầu ra `.docx` hiện có trên bộ 10 tài liệu tiếng Việt mẫu, ghi các lỗi bố cục và chữ vào `design.md`.
  Xác minh: `design.md` có bảng kết quả đánh giá 10 tài liệu.
- [ ] 2.2 Sửa đường xuất `.docx`: chuẩn hóa NFC, gom dòng thành đoạn, nhận bảng đơn giản; kèm unit test.
  Xác minh: unit test đoạn/bảng tiếng Việt đạt; tệp mở được bằng VietWord và Word.
- [ ] 2.3 Chặn xuất với tài liệu cấm sao chép và trang chưa có lớp chữ, thông báo tiếng Việt; kèm test tích hợp.
  Xác minh: test tích hợp hai trường hợp lỗi đạt.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-export-word`, commit riêng và ghi ngày archive vào sheet Tracking change.
