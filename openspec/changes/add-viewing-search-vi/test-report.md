# Báo cáo kiểm thử: add-viewing-search-vi

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`, cây làm việc sạch).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.**
- Người kiểm: agent kiểm thử (chỉ đọc spec, proposal và bản build; không đọc design/tasks).
- Lệnh chung (Git Bash, sau khi nạp môi trường build): `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Cột "Lệnh" ghi `<gói> <đích> <bộ lọc>`. Mọi lệnh dưới đây trả mã thoát 0.
- Log từng lệnh: thư mục scratchpad của phiên kiểm (`qa/logs/V*.log`).

Quy ước kết quả:
- **Đạt**: test có sẵn chạy đạt và kiểm đủ phần chính của THEN.
- **Đạt một phần**: test chạy đạt nhưng chỉ kiểm một phần THEN (phần chưa kiểm ghi ở cột Ghi chú). Cần người duyệt hoặc bổ sung test.
- **Chưa có test**: không có test tự động nào kiểm hành vi này.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Mở tệp PDF tên tiếng Việt trên Windows | (không có test UI) | — | Chưa có test | Ngoài spec: CLI `info` mở được `Thư mục thử/Tài liệu 10 trang.pdf`, rc=0 | Thiếu test mở từ đĩa đường dẫn tiếng Việt, tên trên tab, 1.500 ms, 0 yêu cầu mạng |
| 2 | Mở tệp tên tiếng Việt dạng NFD trên macOS | (không có) | — | Chưa có test | — | Chưa thử macOS; không test nào dùng tên NFD và mục Tệp gần đây |
| 3 | Từ chối tệp hỏng hoặc không phải PDF | `ui::garbage_input_is_rejected_without_panicking`, `pickers::a_broken_late_startup_file_reports_its_error_without_changing_the_active_document`, `viewer::damaged_files_say_they_were_repaired` | `pdfcraft-ui-egui --test it` + tên test | Đạt một phần | 3 lệnh, mỗi lệnh `test result: ok. 1 passed; 0 failed` | Không kiểm thông báo tiếng Việt (test chạy ở `en`) và mốc 2.000 ms |
| 4 | Chuyển chế độ hiển thị giữ đúng trang | `view::switching_modes_keeps_the_current_page_at_fixed_zoom`, `view::page_display_commands_switch_layouts`, `view::preferences_with_always_default_view_on_toggling_continuous_preserves_custom_zoom` | `pdfcraft-ui-egui --test it` + tên test | Đạt một phần | 3 × `1 passed; 0 failed` | Chưa có test chuyển cuộn liên tục → 2 trang/1 trang mà kiểm cùng lúc trang 5 và 125%; 200 ms không đo |
| 5 | Nhiều tài liệu trên nhiều tab | `viewer::each_document_keeps_its_own_scroll_position` | `pdfcraft-ui-egui --test it` | Đạt một phần | `1 passed; 0 failed` | Chỉ 2 tab, chỉ kiểm vị trí trang; chưa kiểm thu phóng, chế độ xem, 100 ms |
| 6 | Phóng to sâu không tràn bộ nhớ | `raster::tests::tiles_match_full_render` | `pdfcraft-render --lib tiles_match_full_render` | Đạt một phần | `2 passed; 0 failed` | Chỉ kiểm ô dựng khớp ảnh toàn trang; không kiểm ≥400%, 500 ms, RAM ≤256 MB |
| 7 | Nhảy trang bằng bookmark, thumbnail, nhãn trang | `view::bookmark_destinations_scroll_to_their_position`, `viewer::page_label_input_resolves_labels_numbers_and_restores_invalid_input`, `viewer::a_short_page_gone_to_from_the_pages_panel_stays_current` | `pdfcraft-ui-egui --test it` + tên test | Đạt một phần | 3 × `1 passed; 0 failed` | Nhãn `ii` có kiểm; bookmark chỉ 1 cấp; 200 ms không đo |
| 8 | Chế độ đọc và chủ đề Sáng/Tối | `theme::toolbar_and_view_menu_share_three_state_preferences`, `ui::read_mode_*` | `pdfcraft-ui-egui --test it theme::… / ui::read_mode_` | Đạt một phần | `1 passed` và `3 passed; 0 failed` | Không kiểm màu thật của khung, thanh trạng thái, nền khung đọc; không kiểm kết hợp đọc + tối; 100 ms |
| 9 | Tìm xuyên trang, thanh nhanh và bảng nâng cao | `viewer::find_*` (2 test), `viewer::advanced_search_lists_results_with_context`, `ui::find_counts_matches_across_pages` | `pdfcraft-ui-egui --test it` + bộ lọc | Đạt một phần | `2 passed`, `1 passed`, `1 passed`; 0 failed | Không có tệp 50 trang/12 kết quả; không đo 500 ms; chưa kiểm tô sáng mọi vị trí |
| 10 | Tìm không dấu trên NFC và NFD | `text::tests::vietnamese_search_ignores_marks_only_when_the_query_has_none` | `pdfcraft-render --lib` + tên test | Đạt một phần | `1 passed; 0 failed` | Mức engine: "nguyen"→"Nguyễn", "duong"→"Đường", "cong hoa"→NFD. Chưa kiểm đủ cụm "nguyen van dat", "cong hoa xa hoi", chưa kiểm trên thanh tìm UI |
| 11 | Không dấu + Chỉ khớp toàn từ | cùng test #10 | như #10 | Đạt một phần | `1 passed; 0 failed` | Chỉ kiểm "đang", "đăng"; chưa kiểm "đảng", "đăng ký", "khẳng định" |
| 12 | Sao chép NFD cho kết quả NFC | (không có) | — | Chưa có test | Test gần nhất `text_select::selected_text_copy_preserves_unicode_and_page_clipboard` (1 passed) dùng chuỗi đã NFC | Cần test chép chuỗi NFD "Tiếng Việt cộng hòa" và kiểm 19 code point |
| 13 | Tôn trọng quyền cấm sao chép | `editing::copying_out_of_a_document_honours_its_security`, `text_select::selected_text_copy_*` (8 test) | `pdfcraft-ui-egui --test it` + bộ lọc | Đạt một phần | `1 passed`, `8 passed; 0 failed` | Clipboard trống, có thông báo; thông báo chỉ kiểm bằng tiếng Anh |
| 14 | Độ phủ catalog tiếng Việt 100% | `i18n::tests::translation_gaps_report` | `pdfcraft-ui-egui --lib translation_gaps_report --nocapture` | Đạt một phần | `1 passed`; in ra `vi 0 missing, 48 kept in English` trên 5339 chuỗi | Test chỉ in báo cáo, không bao giờ thất bại; chưa kiểm placeholder `{n}`, `{p}` cho `vi`; 48 chuỗi giữ tiếng Anh cần người xem |
| 15 | Hiển thị đủ chữ tiếng Việt trên giao diện | `fonts::primary_ui_fonts_cover_latin_and_cyrillic_catalogs` | `pdfcraft-ui-egui --test it` | Đạt một phần | `1 passed`; chạy `--nocapture` không có dòng "skipping" (catalog đã nhúng) | Kiểm phông Inter/JetBrainsMono có glyph cho mọi chữ của catalog vi; chưa kiểm màn hình thật |
| 16 | Khởi động offline hoàn toàn | `updates::*` (6 test) | `pdfcraft-ui-egui --test it updates::` | Đạt một phần | `6 passed; 0 failed` | Kiểm tra cập nhật mặc định tắt, 0 lần gọi nguồn cập nhật; chưa đo toàn bộ lưu lượng mạng/telemetry |
| 17 | Nhận diện thương hiệu VietPDF | `links::*` (50 test), `ai_assistant::the_interface_never_says_pdfcraft` | `pdfcraft-ui-egui --test it links:: / ai_assistant::…` | Đạt một phần | `50 passed`, `1 passed`; 0 failed | Chưa kiểm logo ArtCraft vắng mặt và nút Discord trên thanh tiêu đề ở chế độ thường. Xem lỗi L-02 |

Tổng 17 scenario: **Đạt 0 · Đạt một phần 14 · Không đạt 0 · Chưa có test 3**.

## Lỗi tìm thấy

- **L-01 (Trung bình)**: không có test nào cho 3 scenario (#1, #2, #12). Riêng #12 (chép NFD → NFC) là yêu cầu MUST.
- **L-02 (Thấp)**: `pdfcraft-cli --help` còn dòng `help and feedback: https://discord.gg/artcraft`. Đây là CLI, ngoài phạm vi chữ của scenario #17 (thanh tiêu đề, About), nhưng trái tinh thần gỡ thương hiệu ArtCraft. Tái hiện: `pdfcraft-cli --help | grep -i discord`.
- **L-03 (Thấp)**: test #14 chỉ in báo cáo, không làm hỏng build khi `vi` thiếu chuỗi. Đề nghị thêm assert `missing == 0` cho `vi` và kiểm placeholder.

## Ngoài spec đã thử

- CLI `info` trên tệp trong thư mục tiếng Việt `Thư mục thử/Tài liệu 10 trang.pdf`: rc=0, `title`/`author` tiếng Việt đọc đúng.
- CLI `info` trên tệp cắt cụt (300 byte), tệp văn bản đổi đuôi `.pdf`, tệp rỗng: rc=1, không treo, thông báo tiếng Anh "the file is not a readable PDF…".
- `info` trả `page_labels` chỉ 8 mục cho tệp 10 trang. Có thể là giới hạn hiển thị, cần người xem.

## Kết luận

**Đạt có điều kiện.** Không test nào thất bại. Tuy vậy 3 scenario chưa có test, và 14 scenario chỉ được kiểm một phần. Các ngưỡng thời gian (≤100/200/500/1.500 ms) không được đo ở đâu. Trước khi chốt M1 cần người kiểm thủ công: #1, #2 (macOS), #12, và các ngưỡng thời gian.

## Cần người duyệt chéo chạy lại

- Chạy lại các lệnh trong bảng trên commit `393497d` và chạy bộ UI đầy đủ (`cargo test -j 2 -p pdfcraft-ui-egui --test it`).
- Kiểm thủ công trên Windows: #1, #12. Trên macOS: #2.
