# Công việc triển khai (Tasks) — `add-local-digital-signing-vn`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-local-digital-signing-vn --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-11.1 (ký bằng token và kho chứng thư, mẫu hiển thị, PAdES B-B).

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/digital-signing-token-vn`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Ký bằng token

- [ ] 2.1 Thêm nhà cung cấp khóa PKCS#11 (nạp thư viện token, liệt kê chứng thư, ký bằng PIN) sau trait ký sẵn có; kèm unit test với SoftHSM.
  Xác minh: unit test ký bằng SoftHSM tạo chữ ký PAdES B-B hợp lệ.
- [ ] 2.2 Kiểm chứng ký qua kho chứng thư Windows (`signing_with_windows_store_identities`) và macOS Keychain với token thật của ít nhất hai CA.
  Xác minh: Acrobat báo chữ ký hợp lệ trên tệp ký bằng token thật; ảnh chụp lưu làm bằng chứng.
- [ ] 2.3 Xử lý lỗi sai PIN, rút token, chứng thư hết hạn với thông báo tiếng Việt; kèm test.
  Xác minh: test ba trường hợp lỗi đạt, tệp gốc giữ nguyên.

## 3. Mẫu hiển thị

- [ ] 3.1 Mẫu hiển thị theo thể thức hành chính dùng font tiếng Việt nhúng; kèm unit test.
  Xác minh: unit test tên cơ quan có dấu không có `?`.

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-local-digital-signing-vn`, commit riêng và ghi ngày archive vào sheet Tracking change.
