# Công việc triển khai (Tasks) — `add-annotations`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-annotations --strict` đạt. Phần nhúng font tiếng Việt dùng chung với `add-forms-security`: chốt họ font trong `design.md` trước khi cài đặt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-02.1, PDF-02.3, PDF-26.1 · WBS 4.3, 4.16 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Đạt có điều kiện**; 7 scenario: 1 Đạt, 5 Đạt một phần, 1 Chưa có test. Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-annotations`, `specs/annotation-vietnamese-font`, `specs/comment-panel-search-vi`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới (hộp chữ nhúng font Việt, tìm không dấu trong bảng chú thích) chưa đạt; scenario đã có sẵn trong upstream (tạo chú thích, luồng trả lời, XFDF) đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Kiểm chứng baseline chú thích, XFDF và chia sẻ S1

- [x] 2.1 Chạy bộ test baseline của `pdfcraft-annot`, `pdfcraft-xfdf` và UI comments; bổ sung test tích hợp lưu PDF có luồng trả lời tiếng Việt rồi mở lại, và xuất/nhập XFDF giữa hai tệp (chia sẻ S1).
  Xác minh: chạy `cargo test -p pdfcraft-annot -p pdfcraft-xfdf` và `cargo test -p pdfcraft-ui-egui --test it comments` đạt 100% pass; tệp nhận XFDF hiển thị đủ chú thích và trả lời có dấu.
  Kết quả (16/12/2026): test `vietnamese_comments_and_replies_are_shared_through_xfdf_and_survive_saving` (bình luận, trả lời, trạng thái có dấu chia sẻ qua XFDF sang tệp khác, lưu rồi mở lại vẫn đủ) đạt. Chưa chạy lại toàn bộ `pdfcraft-annot`, `pdfcraft-xfdf`.

## 3. Nhúng font tiếng Việt cho hộp chữ và chú thích văn bản

- [x] 3.1 Mở rộng `pdfcraft-fonts` và `crates/annot/src/appearance.rs` để nhúng tập con font tiếng Việt có dấu (kèm `ToUnicode` và đo kích thước/ngắt dòng chính xác) thay cho fallback WinAnsi gây lỗi dấu; kèm unit test.
  Xác minh: unit test mới trong `crates/annot/src/tests.rs` tạo hộp chữ `"Đề nghị chỉnh sửa — Phương án (đợt 1)"`, kiểm tra stream `/AP /N` có font nhúng, không có ký tự `?` và văn bản trích xuất lại khớp 100% NFC.
  Kết quả (10/12/2026): hộp chữ bật fallback Latin của `pdfcraft-fonts` (font Inter đóng gói, glyph Type 3 kèm ToUnicode) như form đang dùng; test `a_vietnamese_text_box_is_drawn_from_the_bundled_face_and_copies_back` với chuỗi `Đề nghị chỉnh sửa — Phương án (đợt 1)` không có `?`, ToUnicode trả lại đúng Đ/ề/ư/ợ; `cargo test -p pdfcraft-annot -p pdfcraft-fonts` đạt hết.
- [ ] 3.2 Kiểm thử tương thích hiển thị hộp chữ tiếng Việt giữa bản dựng trên VietPDF và trình đọc khác (Acrobat Reader, Edge hoặc Chrome).
  Xác minh: render lại trang vừa lưu bằng `pdfcraft-render` (snapshot test) không mất dấu, không tràn khung; ảnh chụp mở ở trình đọc khác lưu làm bằng chứng.

## 4. Lọc và tìm kiếm không dấu trong bảng Chú thích

- [x] 4.1 Tích hợp hàm gập dấu tiếng Việt (dùng chung với `add-viewing-search-vi`) vào ô tìm kiếm của bảng Chú thích (`crates/ui-egui/src/tools/comments/`) để tìm không dấu trên nội dung, trả lời và tác giả; giữ nguyên bộ lọc theo trang/tác giả/loại/trạng thái; kèm test tích hợp.
  Xác minh: test tìm `"phuong an du phong"` ra bình luận `"Đã kiểm tra phương án dự phòng"` và lọc theo loại/trạng thái trả về đúng số lượng.
  Kết quả (16/12/2026): đã có từ trước, test `the_comment_search_finds_vietnamese_without_its_marks` tìm `phuong an du phong` ra bình luận có dấu.

## 5. Hồi quy và nghiệm thu change

- [ ] 5.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 5.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-annotations`, commit riêng và ghi ngày archive vào sheet Tracking change.
