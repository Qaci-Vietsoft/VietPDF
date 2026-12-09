# Công việc triển khai (Tasks) — `add-page-organization`

> **Lưu ý:** Chỉ triển khai sau khi tài liệu **system design** được duyệt.

## 1. Kiểm chứng Organize Pages, Gộp và Tách

- [ ] 1.1 Chạy bộ test của `pdfcraft-organize` (`replace_pages_swaps_content_but_keeps_annotations`, `rotate_repeated_indices_accumulate_from_the_current_page_value`, `combine`, `split`) và bổ sung test cho gộp bookmark đa cấp + tên tệp tiếng Việt trên Windows.
  Xác minh: chạy `cargo test -p pdfcraft-organize` đạt 100% pass, gộp 3 PDF giữ đủ cây bookmark lồng nhau và tách 10 trang mỗi 3 trang cho 4 tệp (3, 3, 3, 1).
- [ ] 1.2 Kiểm chứng Undo/Redo và giao diện lưới trang (`ui-egui` organize / combine workflows) với đường dẫn tiếng Việt.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui --test it` cho các test organize/combine đạt pass và Undo khôi phục nguyên trạng trang đã thay.

## 2. Kiểm chứng Layers, File đính kèm và Thuộc tính tài liệu

- [ ] 2.1 Kiểm chứng bật/tắt layer (`layer_override_hides_content`), thêm/lưu/xóa tệp đính kèm tên tiếng Việt và lưu thuộc tính tài liệu có dấu.
  Xác minh: chạy `cargo test -p pdfcraft-render -p pdfcraft-organize` và kiểm tra SHA-256 tệp đính kèm trích xuất khớp 100% tệp gốc.

## 3. Kiểm chứng In và Lưu an toàn / Khôi phục

- [ ] 3.1 Kiểm chứng hộp thoại in trên Windows (`ui-egui/tests/it/print.rs::paper_choice_survives_cancel_and_settings_restore`) và in thử tài liệu có tiếng Việt ra `Microsoft Print to PDF`.
  Xác minh: test `paper_choice_survives_cancel_and_settings_restore` pass và bản PDF in ra hiển thị đúng dấu tiếng Việt.
- [ ] 3.2 Kiểm chứng `save_bytes`, `check_save`, atomic save và crash recovery (`ui-egui/tests/it/recovery.rs::a_crashed_session_is_offered_and_recovered_unsaved`), đồng thời kiểm tra thư mục autosave tương thích `FECO_APP_DATA_DIR`.
  Xác minh: test `recovery` pass, giả lập lỗi ghi giữa chừng không làm hỏng tệp gốc 2 MB, và tắt đột ngột khôi phục đầy đủ chỉnh sửa khi mở lại.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để cập nhật `openspec/specs/`.
