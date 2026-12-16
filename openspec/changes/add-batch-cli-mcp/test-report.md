# Báo cáo kiểm thử: add-batch-cli-mcp

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.**
- Lệnh chung: `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Trừ chỗ ghi khác, mọi lệnh trả mã thoát 0.
- CLI thử: `pdfcraft-cli` bản debug cùng commit.
- **Máy kiểm không cài dữ liệu OCR.** Các test OCR tự bỏ qua (in `skipped: OCR models not installed`).
- Quy ước: **Đạt** = có bằng chứng máy kiểm cho phần chính của THEN. **Đạt một phần** = test đạt nhưng chỉ kiểm một phần THEN. **Không đạt** = bản build làm khác spec. **Chưa có test** = không có test tự động chạy thật.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Nén hàng loạt thư mục tiếng Việt có 1 tệp hỏng | `batch::batch_compresses_a_vietnamese_folder_to_a_size_and_sums_up_in_vietnamese`, `batch::batch_recurses_preserves_paths_continues_errors_and_never_replaces_outputs` + thử CLI | `pdfcraft-automation --test it` | Đạt | 2 × `1 passed; 0 failed; 510 filtered out`. CLI `batch Nguồn --steps optimize --recursive --out-dir Đích`: giữ cấu trúc `Đích/Thư mục con/Báo cáo.pdf`, nhật ký có tên `Hỏng.pdf` và dòng `Kết quả: 2 thành công, 1 lỗi, 0 bỏ qua`, rc=1 (có tệp lỗi) | Test đã kiểm 4 thành công, 1 lỗi. Các dòng nhật ký từng tệp vẫn bằng tiếng Anh |
| 2 | OCR thư mục tệp scan | `ocr::recognize_text_in_multiple_files_writes_searchable_copies` | `pdfcraft-ui-egui --test it` | Chưa có test | `1 passed`, nhưng `--nocapture` in `skipped: OCR models not installed` | Test tự bỏ qua trên máy này; không có test batch với 3 tệp scan tên tiếng Việt |
| 3 | Bỏ qua trang đã có lớp chữ | `ocr::tests::page_skip_leaves_text_pages_alone_and_a_rerun_is_a_noop`, `ocr::tests::page_by_page_skips_text_pages_without_an_engine` | `pdfcraft-engine --lib` | Đạt một phần | 2 × `1 passed; 0 failed` | Dùng bộ nhận dạng giả. Chưa có tệp trộn 2 trang chữ + 1 trang ảnh |
| 4 | Thiếu dữ liệu ngôn ngữ OCR | `batch::batch_ocr_uses_existing_models_or_reports_the_missing_models_per_file`, `batch::invalid_batch_arguments_and_outside_paths_write_nothing` + thử CLI | `pdfcraft-automation --test it` | **Không đạt** | 2 test đạt (`1 passed`). CLI `batch "Hợp đồng.pdf" --steps ocr --language vie --out-dir "Đích OCR"`: rc=1, không ghi tệp nào, nhưng lỗi là **tiếng Anh**: `unsupported language "vie" (supported: en)` | Đạt ở phần không ghi tệp và không đổi nguồn; sai ở yêu cầu "báo lỗi tiếng Việt" |
| 5 | Từ chối ghi đè tệp đã tồn tại | test #1 (`batch.rs:304`), `batch::batch_output_collisions_are_safe_under_concurrent_writers` + thử CLI | `pdfcraft-automation --test it` | **Không đạt** | Test `1 passed`. CLI chạy batch lần 2: SHA-256 của `Đích/Thư mục con/Báo cáo.pdf` không đổi, bản mới ghi thành `Báo cáo (2).pdf`; nhật ký **không có cảnh báo trùng tệp** (chỉ đường dẫn đầu ra và dòng tổng kết) | Đạt ở phần không ghi đè; thiếu "cảnh báo trùng tệp bằng tiếng Việt trong nhật ký" |
| 6 | Phiên MCP: liệt kê công cụ, tìm văn bản | `automation::mcp_session_over_stdio`, `automation_roots::both_spellings_confine_the_server` (CLI thật), `find_text::*` | `pdfcraft-automation --test it`, `pdfcraft-cli --test it` | Đạt một phần | `1 passed`, `1 passed; 107 filtered out`, `1 passed`; 0 failed | Có initialize, tools/list, doc_open và thoát mã 0 khi đóng stdin. Chưa có phiên gồm `text_find` không dấu tiếng Việt; lệnh tên `pdfcraft-cli mcp`, không phải `vietpdf-cli mcp` |
| 7 | Từ chối tệp ngoài thư mục được cấp phép | `automation_roots::*` (10 test) | `pdfcraft-automation --test it automation_roots::` | Đạt | `10 passed; 0 failed; 501 filtered out` | Đường dẫn ngoài, `..`, thư mục anh em trùng tiền tố: `isError`, không rò nội dung |

Tổng 7 scenario: **Đạt 2 · Đạt một phần 2 · Không đạt 2 · Chưa có test 1**.

## Lỗi tìm thấy

- **L-01 (Cao)**: bộ test đơn vị `pdfcraft-automation --lib` không biên dịch.
  - Tái hiện: `cargo test -j 2 -p pdfcraft-automation --lib`.
  - Kết quả: rc=101, `error[E0063]: missing field 'max_bytes' in initializer of 'batch::Recipe<'_>'` tại `crates/automation/src/batch.rs:399` (test `batch_log_names_failed_file_step_and_reason`). Chính test nhật ký batch của change này không chạy được.
- **L-02 (Trung bình)**: thiếu dữ liệu OCR thì báo lỗi tiếng Anh (#4).
  - Tái hiện: `pdfcraft-cli batch <tệp.pdf> --steps ocr --language vie --out-dir <đích>`.
  - Mong đợi: lỗi tiếng Việt nêu ngôn ngữ còn thiếu.
  - Thực tế: `unsupported language "vie" (supported: en)`.
- **L-03 (Trung bình)**: trùng tên đầu ra thì không ghi cảnh báo vào nhật ký (#5). Tệp cũ được giữ (đúng), bản mới ghi `(2)` mà không có cảnh báo, trong khi spec đòi cảnh báo tiếng Việt.
- **L-04 (Thấp)**: dòng nhật ký từng tệp bằng tiếng Anh và đường dẫn mang tiền tố `\\?\`. Trong JSON, trường `log` bị thoát gạch chéo hai lần và cắt giữa ký tự UTF-8 ("Hợp đ�"), xem đầu ra lệnh batch.
- **L-05 (Thấp)**: tên lệnh là `pdfcraft-cli`, spec ghi `vietpdf-cli mcp`. `--help` còn dòng `https://discord.gg/artcraft`.
- **L-06 (Cần người xem)**: máy kiểm không có dữ liệu OCR, nên #2 chưa kiểm được.

## Ngoài spec đã thử

- Thư mục nguồn có thư mục con tiếng Việt `Nguồn/Thư mục con`, tệp `Hỏng.pdf` cắt cụt: batch không dừng, tệp nguồn không đổi.
- Chạy lại batch vào cùng đích: không ghi đè, ghi `Hợp đồng (2).pdf`, `Báo cáo (2).pdf`.
- `--language vie`: bị từ chối trước khi ghi.

## Kết luận

**Không đạt** ở mốc hiện tại:
- 2 scenario lệch spec (#4, #5, mức Trung bình).
- Lỗi Cao L-01: bộ test lib của `pdfcraft-automation` không biên dịch.
- #2 chưa kiểm được vì thiếu dữ liệu OCR.

Sau khi sửa L-01, L-02, L-03 và kiểm #2 trên máy có dữ liệu OCR, có thể xét lại thành "Đạt có điều kiện".

## Cần người duyệt chéo chạy lại

- `cargo test -j 2 -p pdfcraft-automation --lib` (xác nhận L-01) và `--test it -- batch:: automation_roots::`.
- Thử CLI ở mục "Ngoài spec đã thử" trên một máy khác, và trên máy có dữ liệu OCR cho #2 và #3.
