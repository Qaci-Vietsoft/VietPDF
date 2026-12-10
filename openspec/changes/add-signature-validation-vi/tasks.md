# Công việc triển khai (Tasks) — `add-signature-validation-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-signature-validation-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-11.1 (xác minh chữ ký, báo tài liệu bị sửa sau khi ký).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/signature-validation-vi`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Xác minh

- [ ] 2.1 Đóng gói danh sách chứng thư gốc CA Việt Nam và nạp vào kho tin cậy khi xác minh; kèm unit test.
  Xác minh: unit test chữ ký của chứng thư con thuộc Root CA quốc gia (dữ liệu thử) báo hợp lệ.
- [ ] 2.2 Việt hóa bảng chữ ký và các trạng thái; kiểm chứng `sign.changes-after-signing` với tệp sửa sau ký; kèm test tích hợp.
  Xác minh: test tích hợp hai scenario lỗi đạt; `i18n-report` không còn chuỗi thiếu ở bảng chữ ký.

## 3. Hồi quy và nghiệm thu change

- [ ] 3.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 3.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-signature-validation-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
