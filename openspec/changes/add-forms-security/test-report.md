# Báo cáo kiểm thử: add-forms-security

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.**
- Lệnh chung: `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Mọi lệnh trả mã thoát 0.
- Quy ước: **Đạt** = test có sẵn chạy đạt và kiểm đủ phần chính của THEN. **Đạt một phần** = test đạt nhưng chỉ kiểm một phần THEN. **Chưa có test** = không có test tự động.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Điền liên hoàn các loại trường | `forms::typing_into_a_text_field_and_tabbing_on`, `forms::consecutive_text_fields_keep_keyboard_focus_and_saved_values`, `tests::filling_a_form_shows_saves_and_undoes` | `pdfcraft-ui-egui --test it`, `pdfcraft-engine --lib` | Đạt một phần | 3 × `1 passed; 0 failed` | Ô chữ, hộp kiểm và Tab có kiểm. Chưa có một test điền đủ 4 loại (gồm radio, dropdown) rồi kiểm `/V` sau khi mở lại |
| 2 | Họ tên, địa chỉ tiếng Việt trong ô AcroForm | `tests::vietnamese_a_field_font_cannot_hold_is_drawn_from_the_bundled_face` | `pdfcraft-forms --lib` | Đạt | `1 passed; 0 failed; 365 filtered out` | `/DA` Helvetica, chuỗi "Nguyễn Thị Ánh Tuyết — Phố Huế, Đống Đa", `/V` khớp sau khi mở lại, appearance không có `?` |
| 3 | Gõ tên tiếng Việt để tạo chữ ký | `tests::a_typed_vietnamese_name_makes_a_signature_with_every_mark` | `pdfcraft-engine --lib` | Đạt | `1 passed; 0 failed` | Mọi chữ có glyph (mức engine). Bản xem trước trên giao diện chưa kiểm bằng ảnh |
| 4 | Chữ ký từ PNG nền trong suốt | `tests::a_transparent_png_signature_from_a_vietnamese_folder_keeps_its_transparency`, `fill_sign::image_signatures_and_initials_can_be_imported_placed_and_remembered` | `pdfcraft-engine --lib`, `pdfcraft-ui-egui --test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Giữ kênh alpha, thư mục tên tiếng Việt (engine); có trong danh sách chữ ký (UI, đường dẫn không dấu) |
| 5 | Tệp ảnh không hợp lệ | cùng test engine #4; `automation::image_signatures_through_tools_preserve_transparency_and_survive_save` | `pdfcraft-engine --lib`, `pdfcraft-automation --test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Từ chối, không sập. Chưa kiểm câu lỗi tiếng Việt |
| 6 | Đặt initials nhiều trang rồi hoàn tác | `tests::initials_on_three_pages_undo_one_at_a_time_and_an_encrypted_file_stays_encrypted` | `pdfcraft-engine --lib` | Đạt | `1 passed; 0 failed` | Hoàn tác gỡ trang cuối, làm lại trả về. Vị trí kiểm theo trang, không theo tọa độ |
| 7 | Mở tệp đã ký bằng trình đọc khác | (không có) | — | Chưa có test | Liên quan: test automation #5 kiểm ảnh dựng lại giống sau lưu | Cần mở bằng Acrobat/Edge/Chrome; chưa có assert "không có trường /Sig" |
| 8 | Ký lên tệp đã mã hóa | test engine #6; `automation::image_signature_preview_layers_are_read_only_and_survive_encrypted_save` | `pdfcraft-engine --lib`, `pdfcraft-automation --test it` | Đạt | 2 × `1 passed; 0 failed` | AES-256, mật khẩu "MậtKhẩu@2026": tệp kết quả vẫn mã hóa, mở không mật khẩu bị từ chối, chữ ký còn |
| 9 | Mở PDF có OpenAction JS không chạy mã | `javascript::a_file_with_scripts_opens_without_running_them_and_warns_in_vietnamese`, `javascript::the_desktop_start_turns_javascript_off_unless_the_user_turned_it_on` | `pdfcraft-ui-egui --test it` | Đạt | 2 × `1 passed; 0 failed` | Giá trị trường không đổi, không có `app.alert`; JS tắt mặc định khi khởi động |
| 10 | Thông báo tiếng Việt khi có JS hoặc XFA | `javascript::a_file_with_scripts_opens_without_running_them_and_warns_in_vietnamese` | `pdfcraft-ui-egui --test it` | Đạt | `1 passed; 0 failed` | Câu tiếng Việt, cả tệp JS và tệp XFA, ≤ 500 ms |
| 11 | Lưu bản sửa trên tệp AES-256 vẫn mã hóa | `tests::encrypted_documents_open_edit_and_save_encrypted`, `tests::aes256_vietnamese_passwords_open_precomposed_or_decomposed` | `pdfcraft-engine --lib` | Đạt một phần | 2 × `1 passed; 0 failed` | Sửa (xoay trang, dấu) rồi lưu vẫn mã hóa. Chưa test đúng thao tác thêm Sticky note trên tệp chỉ cho phép chú thích |
| 12 | Mật khẩu tiếng Việt + cấm sao chép | `tests::aes256_vietnamese_passwords_open_precomposed_or_decomposed`, `text_select::selected_text_copy_floating_button_honours_permissions`, `tests::copy_restricted_documents_refuse_extraction_unless_opened_by_the_owner` | `pdfcraft-engine --lib`, `pdfcraft-ui-egui --test it` | Đạt một phần | 3 × `1 passed; 0 failed` | Mật khẩu NFC và NFD đều mở được; cấm sao chép có kiểm. Hai phần kiểm riêng, chưa có test gộp; 1.000 ms không đo |

Tổng 12 scenario: **Đạt 6 · Đạt một phần 5 · Không đạt 0 · Chưa có test 1**.

## Lỗi tìm thấy

- Không có test nào thất bại.
- **L-01 (Trung bình)**: #7 không có test và cần người mở tệp bằng trình đọc khác.
- **L-02 (Thấp)**: lỗi ảnh hỏng (#5) chưa kiểm câu tiếng Việt.

## Ngoài spec đã thử

- CLI `info` trả trường `"javascript": false` và `"xfa": null` cho tệp biểu mẫu mẫu; không thử thêm.

## Kết luận

**Đạt có điều kiện.** Các yêu cầu an toàn (JS/XFA tắt, giữ mã hóa, mật khẩu tiếng Việt) đều có test đạt. Còn #7 cần kiểm thủ công.

## Cần người duyệt chéo chạy lại

- Chạy lại các lệnh trong bảng trên `393497d`.
- Kiểm thủ công: đặt chữ ký ảnh, lưu, mở bằng Acrobat Reader và Edge, so vị trí và kích thước, xác nhận không báo chữ ký số.
