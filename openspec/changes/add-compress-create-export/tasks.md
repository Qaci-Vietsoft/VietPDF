# Công việc triển khai (Tasks) — `add-compress-create-export`

> **Lưu ý:** Chỉ triển khai sau khi tài liệu **system design** (gồm hợp đồng chuyển đổi Office của VietSoft) được duyệt.

## 1. Nén theo dung lượng mục tiêu (`pdfcraft-optimize` & UI)

- [ ] 1.1 Chạy test baseline của `pdfcraft-optimize` và `ui-egui` (`reduce_file_size_writes_a_compact_copy`, `reduce_file_size_saves_nothing_when_the_file_is_already_small`).
  Xác minh: chạy `cargo test -p pdfcraft-optimize` và test `reduce_file_size` trong `pdfcraft-ui-egui` đạt 100% pass.
- [ ] 1.2 Thêm hàm nén theo mục tiêu dung lượng (ví dụ `optimize_to_target_size`) trong `pdfcraft-optimize` và trường nhập dung lượng mục tiêu (như `10 MB`) trong giao diện Nén của `pdfcraft-ui-egui`, bảo toàn lớp chữ, bookmark, mã hóa và có nút Hủy.
  Xác minh: chạy unit test mới nén tệp PDF 24 MB xuống `≤ 10 MB`, kiểm tra lớp chữ tìm kiếm được, giữ nguyên 5 bookmark, và test thông báo khi mục tiêu quá nhỏ không đạt được.

## 2. Tạo PDF từ ảnh và từ VietWord / VietCell / VietSlide

- [ ] 2.1 Kiểm chứng `pdfcraft-create` cho Ảnh → PDF (`black_and_white_images_are_stored_at_one_bit`) và bổ sung test gộp nhiều ảnh JPEG (có EXIF)/PNG/TIFF nằm trong thư mục tiếng Việt.
  Xác minh: chạy `cargo test -p pdfcraft-create` đạt pass và đầu ra từ 5 tệp ảnh (gồm 1 TIFF 2 trang) có đúng 6 trang đúng hướng.
- [ ] 2.2 Triển khai adapter gọi VietWord/VietCell/VietSlide xuất PDF trong `crates/create/src/office.rs` theo giao thức đã chốt trong system design, kèm xử lý thông báo tiếng Việt khi thiếu ứng dụng nguồn.
  Xác minh: chạy test tích hợp (hoặc mock CLI) chuyển đổi tệp `.docx` tiếng Việt thành PDF offline thành công và test trường hợp thiếu app nguồn trả về lỗi tiếng Việt thân thiện không panic.

## 3. Xuất trang PDF ra ảnh (MVP)

- [ ] 3.1 Kiểm chứng luồng xuất ảnh PNG/JPEG của `pdfcraft-ui-egui` (`ui-egui/tests/it/export.rs::export_dialogs_write_images_and_text`) với DPI tùy chọn, phạm vi trang và thư mục tiếng Việt trên Windows.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui --test it export` pass và xuất trang 2–4 ở 150 DPI ra đúng 3 tệp PNG hợp lệ.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để cập nhật `openspec/specs/`.
