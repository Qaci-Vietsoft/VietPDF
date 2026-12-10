# Công việc triển khai (Tasks) — `add-prepare-form-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-prepare-form-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-09.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/form-preparation-vi`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Tạo biểu mẫu

- [ ] 2.1 Kiểm chứng thêm trường (`every_field_type_can_be_added_named_and_drawn`, `placing_moving_editing_and_deleting_a_field`) với giá trị mặc định tiếng Việt và font nhúng; bổ sung test.
  Xác minh: test giá trị mặc định có dấu không có `?` đạt.
- [ ] 2.2 Bổ sung mẫu nhận diện dòng kẻ chấm và ô vuông cho biểu mẫu Việt Nam; kèm test tích hợp.
  Xác minh: test đơn 5 dòng + 2 ô vuông gợi ý đúng 7 trường.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-prepare-form-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
