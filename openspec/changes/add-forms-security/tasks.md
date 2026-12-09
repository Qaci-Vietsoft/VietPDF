# Công việc triển khai (Tasks) — `add-forms-security`

> **Lưu ý:** Chỉ triển khai sau khi tài liệu **system design** (và quyết định Wave 1/2 WBS) được duyệt.

## 1. Điền AcroForm với font tiếng Việt có dấu

- [ ] 1.1 Chạy test baseline của `pdfcraft-forms` và `ui-egui/tests/it/forms.rs` (`typing_into_a_text_field_and_tabbing_on`).
  Xác minh: chạy `cargo test -p pdfcraft-forms` và `cargo test -p pdfcraft-ui-egui --test it forms` đạt 100% pass.
- [ ] 1.2 Cập nhật `crates/forms/src/appearance.rs` sử dụng bộ nhúng font tiếng Việt dùng chung (từ `pdfcraft-fonts`) khi giá trị ô chữ hoặc danh sách chứa ký tự ngoài WinAnsi thay vì vẽ `?`.
  Xác minh: chạy unit test mới điền `"Nguyễn Thị Ánh Tuyết — Phố Huế, Đống Đa"` vào ô AcroForm Helvetica mặc định, kiểm tra appearance stream không chứa `?` và trích xuất `/V` khớp 100% NFC.

## 2. Bảo mật mật khẩu tiếng Việt và AES-256

- [ ] 2.1 Chạy test baseline `ui-egui/tests/it/protect.rs` (`protecting_for_viewing_requires_matching_passwords_and_saves_encrypted`) và bổ sung unit test trong `pdfcraft-crypt` / `pdfcraft-engine` cho mật khẩu tiếng Việt có dấu dạng NFC và NFD trên AES-256 + quyền cấm sao chép.
  Xác minh: chạy `cargo test -p pdfcraft-crypt -p pdfcraft-engine` và `protect` test đạt pass; đặt mật khẩu NFC `"MậtKhẩu@2026"` mở thành công bằng cả chuỗi NFC và NFD, và bản sửa trên file mã hóa giữ nguyên mã hóa.

## 3. Chặn mặc định JavaScript / XFA và cảnh báo tiếng Việt

- [ ] 3.1 Đổi mặc định `js_off = true` trong `Session` / `AppPreferences`, bảo đảm `open.rs` không chạy XFA động ở MVP và bổ sung cờ + thông báo banner tiếng Việt khi tài liệu chứa `/JS` hoặc `/XFA`.
  Xác minh: chạy `cargo test -p pdfcraft-engine the_open_action_does_not_run_with_javascript_off` và integration test UI kiểm tra mở file có JS/XFA không thực thi script (`0` lệnh chạy) và hiển thị cảnh báo tiếng Việt trong ≤ 500 ms.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để cập nhật `openspec/specs/`.
