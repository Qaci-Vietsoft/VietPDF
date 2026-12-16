# Báo cáo kiểm thử: add-compress-create-export

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.**
- Lệnh chung: `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Mọi lệnh trả mã thoát 0.
- Quy ước: **Đạt** = test có sẵn chạy đạt và kiểm đủ phần chính của THEN. **Đạt một phần** = test đạt nhưng chỉ kiểm một phần THEN. **Chưa có test** = không có test tự động.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Nén tệp PDF chứa ảnh xuống dưới 10 MB | `tests::compressing_to_a_size_steps_down_until_the_copy_fits_and_keeps_text_and_bookmarks` | `pdfcraft-engine --lib` | Đạt | `1 passed; 0 failed; 889 filtered out` (0,43 s) | Thu nhỏ quy mô: ảnh 600 ppi nén còn ≤1/3, giữ 5 bookmark, chữ tìm được, dưới 30 s. Chưa thử tệp 24 MB thật |
| 2 | Báo trung thực khi không đạt dung lượng mục tiêu | `tests::a_target_too_small_returns_the_smallest_copy_found` | `pdfcraft-engine --lib` | Đạt một phần | `1 passed; 0 failed` | Trả bản nhỏ nhất tìm được và cho hủy. Chưa kiểm thông báo tiếng Việt và lựa chọn Lưu/Hủy trên giao diện |
| 3 | Tệp đã tối ưu không bị phình | `create::reduce_file_size_saves_nothing_when_the_file_is_already_small`, `automation::creating_and_reducing_through_tools` | `pdfcraft-ui-egui --test it`, `pdfcraft-automation --test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Không ghi bản lớn hơn, có thông báo; test chỉ kiểm câu tiếng Anh "already as small as it can be made" |
| 4 | Gộp 5 ảnh thành một tệp PDF | `tests::five_images_from_a_vietnamese_folder_make_six_upright_pages` | `pdfcraft-create --lib` | Đạt | `1 passed; 0 failed; 119 filtered out` | 2 JPEG có EXIF xoay, 2 PNG, 1 TIFF 2 trang, thư mục tên tiếng Việt → 6 trang đúng chiều, < 3.000 ms |
| 5 | Chuyển .docx qua VietWord | `office::tests::native::vietword_converts_a_vietnamese_named_document`, `tests::office_documents_convert_through_libreoffice_or_explain_why_not` | `pdfcraft-create --lib`, `pdfcraft-engine --lib` | Đạt một phần | 2 × `1 passed; 0 failed` | Dùng VietWord giả (script). Chưa kiểm mở kết quả ở tab mới; test engine cũng đạt khi máy không có ứng dụng |
| 6 | Báo rõ khi thiếu ứng dụng nguồn | `office::tests::native::a_missing_vietsoft_app_is_named_in_the_error` | `pdfcraft-create --lib` | Đạt một phần | `1 passed; 0 failed` | Báo lỗi, không sập. Lỗi ở tầng crate là tiếng Anh ("couldn't start VietWord"); hướng dẫn tiếng Việt trên giao diện chưa được kiểm |
| 7 | Xuất trang 2-4 ra PNG 150 DPI | `export::exporting_pages_2_to_4_at_150_dpi_writes_three_pngs_into_a_vietnamese_folder` | `pdfcraft-ui-egui --test it` | Đạt | `1 passed; 0 failed` | 3 PNG, kích thước khớp 150 DPI, thư mục "Xuất ảnh/Trang chọn", < 3.000 ms. Thử CLI: `render --page 2 --dpi 150` → 1275×1650 px (đúng cho trang 8,5×11 in), rc=0 |

Tổng 7 scenario: **Đạt 3 · Đạt một phần 4 · Không đạt 0 · Chưa có test 0**.

## Lỗi tìm thấy

- Không có test nào thất bại.
- **L-01 (Thấp, cần người xem)**: các thông báo của #2, #3 và #6 chỉ được kiểm bằng tiếng Anh. Cần người mở giao diện `vi` để xác nhận câu tiếng Việt. Catalog `vi` báo 0 chuỗi thiếu, xem báo cáo add-viewing-search-vi.

## Ngoài spec đã thử

- CLI `batch --steps optimize` trên thư mục tiếng Việt: tệp 1.744 byte giảm còn 992 byte. Xem báo cáo add-batch-cli-mcp.
- CLI `render` ra thư mục `Xuất ảnh`, tên tệp `trang 2.png`: rc=0, tệp 10.068 byte.

## Kết luận

**Đạt có điều kiện.** Mọi test đạt. Cần người xem thông báo tiếng Việt của #2, #3, #6 trên giao diện, và thử nén một tệp 24 MB thật.

## Cần người duyệt chéo chạy lại

- Chạy lại các lệnh trong bảng trên `393497d`.
- Kiểm thủ công: nén tệp 24 MB xuống 10 MB; máy chưa cài VietWord chọn chuyển .docx, xem hướng dẫn tiếng Việt.
