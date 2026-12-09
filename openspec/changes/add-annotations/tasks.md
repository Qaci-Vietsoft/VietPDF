# Công việc triển khai (Tasks) — `add-annotations`

> **Lưu ý:** Chỉ triển khai sau khi tài liệu **system design** (đặc biệt phần nhúng font tiếng Việt dùng chung) được duyệt.

## 1. Kiểm chứng baseline chú thích và XFDF

- [ ] 1.1 Cập nhật `design.md` theo ADR font tiếng Việt đã chốt và chạy bộ test baseline của `pdfcraft-annot`, `pdfcraft-xfdf` và UI comments.
  Xác minh: chạy `cargo test -p pdfcraft-annot -p pdfcraft-xfdf` và `cargo test -p pdfcraft-ui-egui --test it comments` đạt 100% pass.

## 2. Nhúng font tiếng Việt cho hộp chữ và chú thích văn bản

- [ ] 2.1 Mở rộng `pdfcraft-fonts` và `crates/annot/src/appearance.rs` để nhúng tập con font tiếng Việt có dấu (kèm `ToUnicode` và đo kích thước/ngắt dòng chính xác) thay cho fallback WinAnsi gây lỗi dấu.
  Xác minh: chạy unit test mới trong `crates/annot/src/tests.rs` tạo hộp chữ `"Đề nghị chỉnh sửa — Phương án (đợt 1)"`, kiểm tra stream `/AP /N` có font nhúng, không có ký tự `?` và văn bản trích xuất lại khớp 100% NFC.
- [ ] 2.2 Kiểm thử tương thích hiển thị hộp chữ tiếng Việt giữa bản dựng trên VietPDF và trình đọc chuẩn (hoặc trình kiểm tra render `pdfcraft-render`).
  Xác minh: render lại trang vừa lưu bằng `pdfcraft-render` và mở kiểm tra trực quan (hoặc snapshot test) không mất dấu, không tràn khung.

## 3. Lọc và tìm kiếm không dấu trong bảng Chú thích

- [ ] 3.1 Tích hợp hàm gập dấu tiếng Việt vào ô tìm kiếm của bảng Chú thích (`crates/ui-egui/src/tools/comments/`) để tìm không dấu trên nội dung, bình luận trả lời và tác giả; giữ nguyên bộ lọc theo loại/trạng thái.
  Xác minh: chạy integration test UI kiểm tra tìm `"phuong an du phong"` ra bình luận `"Đã kiểm tra phương án dự phòng"` và lọc theo loại/trạng thái trả về đúng số lượng.

## 4. Kiểm tra tích hợp

- [ ] 4.1 Chạy `cargo test -p pdfcraft-annot -p pdfcraft-render -p pdfcraft-ui-egui` và kiểm tra lưu/mở lại PDF có bình luận theo luồng + xuất/nhập XFDF tiếng Việt.
  Xác minh: toàn bộ test suite nhóm chú thích pass 100% và không phát sinh cảnh báo `clippy` mới.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để cập nhật `openspec/specs/`.
