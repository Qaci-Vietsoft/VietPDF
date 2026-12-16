# Báo cáo kiểm thử: add-page-organization

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.**
- Lệnh chung: `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Trừ chỗ ghi khác, mọi lệnh trả mã thoát 0.
- CLI thử: `pdfcraft-cli` bản debug cùng commit.
- Quy ước: **Đạt** = có bằng chứng máy kiểm cho phần chính của THEN. **Đạt một phần** = test đạt nhưng chỉ kiểm một phần THEN. **Chưa có test** = không có test tự động.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Ẩn một lớp nội dung | `tests::printing_keeps_hidden_layers_hidden`, `raster::tests::layer_override_hides_content`, `automation::layers_and_hidden_comments_change_what_page_render_draws` | `pdfcraft-engine --lib`, `pdfcraft-render --lib`, `pdfcraft-automation --test it` | Đạt một phần | 3 × `1 passed; 0 failed` | Ẩn một layer, layer khác vẫn còn. Chưa kiểm bảng Layers trên giao diện, tên layer tiếng Việt, 200 ms |
| 2 | Đính kèm tệp tên tiếng Việt | `automation::attaching_and_deleting_files_through_the_tools`, `pickers::attachment_save_preserves_bytes_metadata_and_selected_destination` | `pdfcraft-automation --test it`, `pdfcraft-ui-egui --test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Lưu ra khớp từng byte. Chưa có test dùng tên "Phụ lục đính kèm.txt" |
| 3 | Thuộc tính tài liệu tiếng Việt | `tests::document_info_edits_round_trip_with_unicode` | `pdfcraft-organize --lib` | Đạt một phần | `1 passed; 0 failed` + thử CLI | Test dùng chuỗi Unicode khác (không phải tiếng Việt). CLI `edit --title "Báo cáo tổng kết — Quý IV" --author "Nguyễn Minh Trí"` rồi `info`: hai chuỗi đọc lại đúng, rc=0. Chưa kiểm bảng Thuộc tính trên giao diện |
| 4 | Thay trang giữ chú thích, có Undo | `tests::replace_pages_swaps_content_but_keeps_annotations`, `editing::replace_pages_dialog_swaps_page_content` | `pdfcraft-organize --lib`, `pdfcraft-ui-egui --test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Thay nội dung và giữ chú thích (1 chú thích). **Chưa test bấm Undo rồi kiểm trang khôi phục 100%** |
| 5 | Gộp 3 tệp có bookmark đa cấp | `tests::combine_nests_source_bookmarks_and_keeps_attachments` | `pdfcraft-organize --lib` | Đạt một phần | `1 passed; 0 failed` + thử CLI | Test: 2 tệp, bookmark 2 cấp, đích bù trang đúng. CLI `combine "Phần một.pdf" "Phần hai.pdf" "Tài liệu 10 trang.pdf"`: rc=0, 12 trang (=1+1+10), 3 bookmark. Chưa có test 3 tệp × 2 cấp |
| 6 | Tách tệp 10 trang theo mỗi 3 trang | `tests::split_ranges_cover_every_page_once`, `split::a_missing_out_dir_is_created` + thử CLI | `pdfcraft-organize --lib`, `pdfcraft-cli --test it` | Đạt | 2 × `1 passed; 0 failed`. CLI `split "Tài liệu 10 trang.pdf" --every 3 --out-dir "Đầu ra tách"`: rc=0, 4 tệp có `pages` 3, 3, 3, 1; SHA-256 tệp gốc không đổi | 2.000 ms không đo riêng (CLI chạy tức thì) |
| 7 | Giữ cấu hình trang in sau khi hủy | `print::paper_choice_survives_cancel_and_settings_restore` | `pdfcraft-ui-egui --test it` | Đạt một phần | `1 passed; 0 failed` | Giữ A4 sau khi Hủy. Chưa in thật ra "Microsoft Print to PDF"; test dùng phạm vi "1" |
| 8 | In ra PDF trên macOS | `print::print_dialog_prints_the_selected_pages` | `pdfcraft-ui-egui --test it` | Chưa có test | Test liên quan đạt (`1 passed`), nhưng chỉ in bằng Save as PDF trong app | Chưa thử macOS và hộp thoại in hệ thống |
| 9 | Lưu nguyên tử khi lỗi ghi giữa chừng | `automation::a_root_less_write_output_is_atomic_too` (đạt); `tests::a_failed_save_sync_keeps_the_document_dirty_and_can_be_retried` (**không biên dịch**) | `pdfcraft-automation --test it`; `pdfcraft-automation --lib` | Đạt một phần | `--test it`: `1 passed; 0 failed`. `--lib`: **rc=101**, `error[E0063]: missing field max_bytes in initializer of batch::Recipe` (crates/automation/src/batch.rs:399) | Test chính cho lỗi ghi giữa chừng không chạy được vì bộ test lib không biên dịch. Chưa thử đĩa đầy thật hay tệp 2 MB |
| 10 | Khôi phục sau khi tắt đột ngột | `recovery::a_crashed_session_is_offered_and_recovered_unsaved`, `tests::recovered_documents_reopen_unsaved_at_their_original_path` | `pdfcraft-ui-egui --test it`, `pdfcraft-engine --lib` | Đạt một phần | 2 × `1 passed; 0 failed` | Phát hiện bản khôi phục và mở lại chỉnh sửa (giả lập bằng drop app). Hộp hỏi chỉ kiểm bằng tiếng Anh; 2.000 ms không đo; chưa kill tiến trình thật |

Tổng 10 scenario: **Đạt 1 · Đạt một phần 8 · Không đạt 0 · Chưa có test 1**.

## Lỗi tìm thấy

- **L-01 (Cao)**: bộ test đơn vị `pdfcraft-automation --lib` không biên dịch.
  - Tái hiện: `cargo test -j 2 -p pdfcraft-automation --lib`.
  - Kết quả: mã thoát 101, `error[E0063]: missing field 'max_bytes' in initializer of 'batch::Recipe<'_>'` tại `crates/automation/src/batch.rs:399` (test `batch_log_names_failed_file_step_and_reason`).
  - Hậu quả: mọi test đơn vị của crate không chạy, kể cả test lưu nguyên tử của scenario #9. Một lệnh `cargo test` cho cả workspace cũng sẽ thất bại.
- **L-02 (Trung bình)**: #4 thiếu test Undo khôi phục trang; #8 chưa kiểm được trên macOS.

## Ngoài spec đã thử (CLI, thư mục `Thư mục thử`)

- `edit` chèn 9 trang trắng, đặt Title/Author tiếng Việt: rc=0, `info` đọc đúng.
- `split --every 3` vào `Đầu ra tách`: tạo 4 tệp tên tiếng Việt `Tài liệu 10 trang-p1-3.pdf` … `-p10.pdf`, tệp gốc không đổi.
- `combine` 3 tệp tên tiếng Việt: 12 trang, rc=0.

## Kết luận

**Đạt có điều kiện.** Không test nào chạy được mà thất bại. Tuy vậy lỗi L-01 (mức Cao) làm bộ test đơn vị của `pdfcraft-automation` không biên dịch, nên cần sửa trước khi chốt M1. #8 cần thử trên macOS.

## Cần người duyệt chéo chạy lại

- Chạy `cargo test -j 2 -p pdfcraft-automation --lib` để xác nhận L-01, rồi chạy lại sau khi sửa.
- Kiểm thủ công: Undo sau khi Thay trang; in ra "Microsoft Print to PDF" phạm vi 1-3; in ra PDF trên macOS.
