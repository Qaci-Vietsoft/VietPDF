# Báo cáo kiểm thử: add-annotations

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.**
- Lệnh chung: `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Cột "Lệnh" ghi `<gói> <đích>`. Mọi lệnh trả mã thoát 0.
- Quy ước: **Đạt** = test có sẵn chạy đạt và kiểm đủ phần chính của THEN. **Đạt một phần** = test đạt nhưng chỉ kiểm một phần THEN. **Chưa có test** = không có test tự động.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Hộp chữ tiếng Việt, xuất ra trình đọc chuẩn | `tests::a_vietnamese_text_box_is_drawn_from_the_bundled_face_and_copies_back` | `pdfcraft-annot --lib` | Đạt một phần | `1 passed; 0 failed; 215 filtered out` | Kiểm /Contents đúng sau mở lại, /AP không có `?`, ToUnicode có Đ ề ư ợ. Chuỗi trong test ngắn hơn chuỗi spec; chưa trích lại toàn bộ chữ từ appearance để so 100% |
| 2 | Tự xuống dòng với chữ có dấu trong hộp chữ | (không có test tiếng Việt) | — | Chưa có test | Test gần nhất `comments::a_dragged_text_box_wraps_inside_its_border` đạt (1 passed) nhưng dùng chữ không dấu | Cần test rộng 180 pt, chữ ệ ự ở ẫ, kiểm chiều cao dòng không cắt dấu |
| 3 | Lọc chú thích theo loại và trạng thái | `comments::the_panel_shows_each_reviewers_status_and_only_my_checkmark`, `comments::the_panel_preserves_threads_source_order_and_unfiltered_page_counts`, `comments::sidebar_comment_centres_the_annotation_at_high_zoom` | `pdfcraft-ui-egui --test it` | Đạt một phần | 3 × `1 passed; 0 failed` | Lọc theo trạng thái và bấm mục để cuộn có kiểm. **Lọc theo loại (Hộp chữ) chưa có test**; 150 ms không đo |
| 4 | Tìm bình luận có dấu bằng truy vấn không dấu | `panels::comments_panel::tests::the_comment_search_finds_vietnamese_without_its_marks`, `comments::search_finds_a_comment_by_the_status_set_on_one_of_its_replies` | `pdfcraft-ui-egui --lib` / `--test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Hàm so khớp không dấu kiểm cả NFD và tên tác giả; chưa kiểm trên bảng với phản hồi ở trang 4; 200 ms |
| 5 | Highlight + Sticky note, lưu và mở lại | `round_trip::several_comments_keep_order_indices_and_page_ownership`, `round_trip::sticky_note_and_its_popup_survive_every_save_path`, `comments::dragging_over_text_with_the_highlighter_highlights_it` | `pdfcraft-annot --test it` / `pdfcraft-ui-egui --test it` | Đạt một phần | 3 × `1 passed; 0 failed` | Đã kiểm /Annots và tọa độ sau lưu và mở lại; chưa có một luồng UI liền mạch; 1.000 ms không đo |
| 6 | Trả lời bình luận, đổi trạng thái theo luồng | `round_trip::reply_threads_and_the_delete_cascade_survive_every_save_path`, `comments::panel_and_card_actions_become_engine_edits`, `tests::vietnamese_comments_and_replies_are_shared_through_xfdf_and_survive_saving` | `pdfcraft-annot --test it` / `pdfcraft-ui-egui --test it` / `pdfcraft-engine --lib` | Đạt một phần | 3 × `1 passed; 0 failed` | Trạng thái Completed giữ sau khi lưu (engine). Chưa kiểm 2 phản hồi lồng theo thứ tự thời gian trên giao diện |
| 7 | Xuất XFDF, nhập sang bản PDF thứ hai | `tests::xfdf_round_trips_comments_and_values`, `tests::vietnamese_comments_and_replies_are_shared_through_xfdf_and_survive_saving` | `pdfcraft-xfdf --lib` / `pdfcraft-engine --lib` | Đạt | `1 passed; 0 failed; 140 filtered out`; `1 passed; 0 failed; 889 filtered out` | Xuất rồi nhập vào bản trống, danh sách chú thích và phản hồi khớp nguồn; nội dung tiếng Việt giữ sau lưu. Test dùng 4 chú thích thay vì 5 |

Tổng 7 scenario: **Đạt 1 · Đạt một phần 5 · Không đạt 0 · Chưa có test 1**.

## Lỗi tìm thấy

- **L-01 (Trung bình)**: scenario #2 (xuống dòng chữ có dấu, không cắt dấu) chưa có test.
- **L-02 (Trung bình)**: lọc theo **loại** chú thích (#3) không có test nào. Cần người xác nhận bảng Chú thích có bộ lọc loại.
- Không có test nào thất bại.

## Ngoài spec đã thử

- Không thử thêm qua CLI: CLI không có lệnh tạo chú thích.

## Kết luận

**Đạt có điều kiện.** Mọi test liên quan đều đạt. #2 chưa có test và phần lọc theo loại của #3 chưa được kiểm, nên cần kiểm thủ công hai điểm này trước M1.

## Cần người duyệt chéo chạy lại

- Chạy lại các lệnh trong bảng trên `393497d`.
- Kiểm thủ công: tạo hộp chữ 180 pt có chữ ệ ự ở ẫ, lưu, mở bằng Acrobat/Edge; lọc bảng Chú thích theo loại Hộp chữ.
