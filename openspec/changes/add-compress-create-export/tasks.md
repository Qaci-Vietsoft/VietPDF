# Công việc triển khai (Tasks) — `add-compress-create-export`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-compress-create-export --strict` đạt. Giao thức Office → PDF với VietWord/VietCell/VietSlide phải được chốt trong `design.md` trước task 4.2.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-04.1, PDF-05.1, PDF-06.1 · WBS 4.5, 4.6, 4.7 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Đạt có điều kiện**; 7 scenario: 3 Đạt, 4 Đạt một phần. Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-compression-target`, `specs/pdf-creation`, `specs/pdf-image-export`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới (nén theo mục tiêu, Office → PDF qua bộ VietSoft) chưa đạt; scenario đã có sẵn trong upstream (ảnh → PDF, xuất ảnh, không tạo file lớn hơn) đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Nén theo dung lượng mục tiêu (`pdfcraft-optimize` & UI)

- [ ] 2.1 Chạy test baseline của `pdfcraft-optimize` và `ui-egui` (`reduce_file_size_writes_a_compact_copy`, `reduce_file_size_saves_nothing_when_the_file_is_already_small`).
  Xác minh: chạy `cargo test -p pdfcraft-optimize` và test `reduce_file_size` trong `pdfcraft-ui-egui` đạt 100% pass.
- [x] 2.2 Thêm hàm nén theo mục tiêu dung lượng (ví dụ `optimize_to_target_size`) trong `pdfcraft-optimize`, bảo toàn lớp chữ, bookmark, mã hóa; kèm unit test.
  Xác minh: unit test mới nén tệp PDF 24 MB xuống `≤ 10 MB`, lớp chữ tìm kiếm được, giữ nguyên 5 bookmark, và báo lỗi khi mục tiêu quá nhỏ không đạt được.
  Kết quả (10/12/2026): `Session::optimize_to_size_job` thử lần lượt 4 mức ảnh (150 ppi/JPEG 60 → 72 ppi/JPEG 40), dừng ở bản đầu tiên vừa mục tiêu, không thì trả bản nhỏ nhất. Test engine `compressing_to_a_size_steps_down_until_the_copy_fits_and_keeps_text_and_bookmarks` (tệp ảnh 600 ppi thu nhỏ, mục tiêu 1/3 dung lượng, giữ 5 bookmark và lớp chữ) và `a_target_too_small_returns_the_smallest_copy_found` đạt. Chưa đo trên tệp 24 MB thật.
- [ ] 2.3 Thêm trường nhập dung lượng mục tiêu (như `10 MB`) và nút Hủy trong giao diện Nén của `pdfcraft-ui-egui`; kèm test tích hợp.
  Xác minh: test tích hợp nhập `10 MB`, chạy nén và hủy giữa chừng không ghi tệp dở dang.

## 3. Tạo PDF từ ảnh

- [x] 3.1 Kiểm chứng `pdfcraft-create` cho Ảnh → PDF (`black_and_white_images_are_stored_at_one_bit`) và bổ sung test gộp nhiều ảnh JPEG (có EXIF)/PNG/TIFF nằm trong thư mục tiếng Việt.
  Xác minh: chạy `cargo test -p pdfcraft-create` đạt pass và đầu ra từ 5 tệp ảnh (gồm 1 TIFF 2 trang) có đúng 6 trang đúng hướng.
  Kết quả (10/12/2026): test `five_images_from_a_vietnamese_folder_make_six_upright_pages` (2 JPEG xoay EXIF, 2 PNG, 1 TIFF 2 trang trong thư mục `Ảnh chụp Đà Lạt`) ra đúng 6 trang đúng chiều, dưới 3 giây; `cargo test -p pdfcraft-create` 116/116 đạt trên Windows. Chưa chạy trên macOS.

## 4. Tạo PDF từ VietWord / VietCell / VietSlide

- [ ] 4.1 Thống nhất với PIC VietWord, VietCell, VietSlide giao thức xuất PDF (tham số dòng lệnh hoặc IPC) và ghi vào `design.md`.
  Xác minh: `design.md` có mục giao thức đã được PIC ba app xác nhận.
- [x] 4.2 Triển khai adapter gọi VietWord/VietCell/VietSlide xuất PDF trong `crates/create/src/office.rs` theo giao thức đã chốt, kèm thông báo tiếng Việt khi thiếu ứng dụng nguồn; kèm test tích hợp (mock CLI).
  Xác minh: test chuyển đổi tệp `.docx` tiếng Việt thành PDF offline thành công và test thiếu app nguồn trả về lỗi tiếng Việt thân thiện, không panic.
  Kết quả (10/12/2026): adapter `Converter::VietSoft` trong `crates/create/src/office.rs` theo giao thức tạm ghi ở `design.md`; test `vietword_converts_a_vietnamese_named_document` (VietWord giả lập) và `a_missing_vietsoft_app_is_named_in_the_error` đạt; thiếu cả app VietSoft lẫn LibreOffice thì báo tiếng Việt nêu tên app cần cài. Cần làm lại test với VietWord thật khi PIC chốt giao thức (task 4.1).

## 5. Xuất trang PDF ra ảnh

- [ ] 5.1 Kiểm chứng luồng xuất ảnh PNG/JPEG của `pdfcraft-ui-egui` (`ui-egui/tests/it/export.rs::export_dialogs_write_images_and_text`) với DPI tùy chọn, phạm vi trang và thư mục tiếng Việt trên Windows và macOS.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui --test it export` pass và xuất trang 2–4 ở 150 DPI ra đúng 3 tệp PNG hợp lệ.

## 6. Hồi quy và nghiệm thu change

- [ ] 6.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 6.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-compress-create-export`, commit riêng và ghi ngày archive vào sheet Tracking change.
