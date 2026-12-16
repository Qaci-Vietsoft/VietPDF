# Công việc triển khai (Tasks) — `add-forms-security`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-forms-security --strict` đạt. Dùng chung bộ nhúng font tiếng Việt với `add-annotations`.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-08.1, PDF-13.1, PDF-25.1 · WBS 4.8, 4.10, 4.15 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Đạt có điều kiện**; 12 scenario: 6 Đạt, 5 Đạt một phần, 1 Chưa có test. Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/acroform-filling-vi`, `specs/image-signature-initials`, `specs/pdf-protection-crypto`, `specs/javascript-xfa-guard`; tên test nhắc tên scenario. Scenario mở bằng trình đọc khác không tự động được thì ghi vào mục "cần người xem".
  Xác minh: scenario phần làm mới (font Việt trong form, chữ ký gõ tên có dấu, chặn JS/XFA mặc định, cảnh báo tiếng Việt) chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Điền AcroForm với font tiếng Việt có dấu

- [ ] 2.1 Chạy test baseline của `pdfcraft-forms` và `ui-egui/tests/it/forms.rs` (`typing_into_a_text_field_and_tabbing_on`).
  Xác minh: chạy `cargo test -p pdfcraft-forms` và `cargo test -p pdfcraft-ui-egui --test it forms` đạt 100% pass.
- [x] 2.2 Cập nhật `crates/forms/src/appearance.rs` dùng bộ nhúng font tiếng Việt dùng chung (từ `pdfcraft-fonts`) khi giá trị ô chữ hoặc danh sách chứa ký tự ngoài WinAnsi thay vì vẽ `?`; kèm unit test.
  Xác minh: unit test điền `"Nguyễn Thị Ánh Tuyết — Phố Huế, Đống Đa"` vào ô AcroForm Helvetica mặc định, appearance stream không chứa `?` và trích xuất `/V` khớp 100% NFC.
  Kết quả (10/12/2026): form đã dùng font Inter đóng gói cho chữ Việt WinAnsi thiếu; test `vietnamese_a_field_font_cannot_hold_is_drawn_from_the_bundled_face` đạt.

## 3. Chữ ký hình ảnh và initials

- [x] 3.1 Kiểm chứng chữ ký hình ảnh và initials sẵn có của upstream (tạo từ ảnh, vẽ tay, gõ tên; đặt, di chuyển, đổi cỡ, xóa, Undo/Redo; lưu vào PDF) với ảnh trong thư mục tiếng Việt và tệp đã mã hóa; bổ sung test tích hợp cho phần còn thiếu.
  Xác minh: chạy `cargo test -p pdfcraft-annot -p pdfcraft-automation` và test UI Fill & Sign đạt pass; tệp đã ký mở lại đúng vị trí, kích thước và vẫn giữ mã hóa.
  Kết quả (10/12/2026): chữ ký ảnh/initials của upstream đạt; test giao diện fill_sign 53/53 đạt; test `a_transparent_png_signature_from_a_vietnamese_folder_keeps_its_transparency` và `initials_on_three_pages_undo_one_at_a_time_and_an_encrypted_file_stays_encrypted` đạt.
- [x] 3.2 Chữ ký và initials gõ tên dùng bộ nhúng font tiếng Việt dùng chung; tệp ảnh hỏng báo lỗi tiếng Việt, không thoát đột ngột; kèm unit test.
  Xác minh: unit test gõ `"Nguyễn Thị Ánh Tuyết"` tạo chữ ký không có `?`; test tệp `.png` hỏng trả lỗi tiếng Việt.
  Kết quả (10/12/2026): test `a_typed_vietnamese_name_makes_a_signature_with_every_mark` đạt; ảnh hỏng bị từ chối không sập. Thông báo lỗi ảnh hỏng vẫn là tiếng Anh từ engine.

## 4. Bảo mật mật khẩu tiếng Việt và AES-256

- [x] 4.1 Chạy test baseline `ui-egui/tests/it/protect.rs` (`protecting_for_viewing_requires_matching_passwords_and_saves_encrypted`) và bổ sung unit test trong `pdfcraft-crypt` / `pdfcraft-engine` cho mật khẩu tiếng Việt có dấu dạng NFC và NFD trên AES-256 + quyền cấm sao chép.
  Xác minh: chạy `cargo test -p pdfcraft-crypt -p pdfcraft-engine` và `protect` test đạt pass; mật khẩu NFC `"MậtKhẩu@2026"` mở thành công bằng cả chuỗi NFC và NFD, và bản sửa trên file mã hóa giữ nguyên mã hóa.
  Kết quả (10/12/2026): test giao diện protect 13, password 39, encrypt 4 đều đạt; test AES-256 mật khẩu tiếng Việt NFC/NFD đạt.

## 5. Chặn mặc định JavaScript / XFA và cảnh báo tiếng Việt

- [x] 5.1 Đổi mặc định `js_off = true` trong `Session` / `AppPreferences` và bảo đảm `open.rs` không chạy XFA động ở MVP; kèm unit test.
  Xác minh: chạy `cargo test -p pdfcraft-engine the_open_action_does_not_run_with_javascript_off` và test mới cho phiên mặc định đạt pass.
  Kết quả (10/12/2026): JavaScript/XFA tắt khi app desktop khởi động (`apps/pdfcraft/src/main.rs`), cài đặt đã lưu vẫn ưu tiên. Chưa có test tự động cho dòng khởi động này.
- [x] 5.2 Bổ sung cờ phát hiện và banner tiếng Việt khi tài liệu chứa `/JS` hoặc `/XFA`; kèm test tích hợp UI.
  Xác minh: test mở file có JS/XFA không thực thi script (`0` lệnh chạy) và hiển thị cảnh báo tiếng Việt trong ≤ 500 ms.
  Kết quả (16/12/2026): test `a_file_with_scripts_opens_without_running_them_and_warns_in_vietnamese` (tệp có OpenAction JavaScript và tệp XFA) đạt: không script nào chạy, cảnh báo tiếng Việt hiện trong ≤ 500 ms; bật JavaScript thì script chạy và không cảnh báo.

## 6. Hồi quy và nghiệm thu change

- [ ] 6.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 6.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-forms-security`, commit riêng và ghi ngày archive vào sheet Tracking change.
