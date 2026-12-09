# Công việc triển khai (Tasks) — `add-viewing-search-vi`

> **Lưu ý:** Chỉ thực hiện các task cài đặt/viết code sau khi tài liệu **system design** được duyệt và cập nhật vào `design.md` (xem mục 7 của `VIETPDF_BRIEF.md`).

## 1. Thiết lập nền upstream và kiểm chứng baseline xem PDF

- [ ] 1.1 Đưa mã nguồn `storytold/pdfcraft` (commit đã chốt trong `docs/upstream-audit.md` hoặc tag mới được duyệt) vào workspace xây dựng VietPDF và cập nhật `design.md` theo system design đã duyệt.
  Xác minh: chạy `cargo check --workspace` thành công không lỗi biên dịch trên Windows 10/11 x64.
- [ ] 1.2 Chạy bộ test baseline cho khả năng xem PDF (tile zoom, chuyển chế độ 1/2 trang, nhiều tab, bookmark, thumbnail, nhãn trang, Read mode, giao diện sáng/tối) và bổ sung test mở đường dẫn/tên tệp tiếng Việt trên Windows.
  Xác minh: chạy `cargo test -p pdfcraft-render -p pdfcraft-ui-egui` (bao gồm `tiles_match_full_render`, `switching_modes_keeps_the_current_page_at_fixed_zoom`, `toolbar_and_view_menu_share_three_state_preferences` và test đường dẫn tiếng Việt mới) đạt 100% pass.

## 2. Tìm kiếm tiếng Việt không dấu (`pdfcraft-render` & `pdfcraft-ui-egui`)

- [ ] 2.1 Mở rộng bộ chuẩn hóa tìm kiếm trong `pdfcraft-render` (`crates/render/src/text.rs` và `crates/render/src/text/search.rs`) để hỗ trợ tìm tiếng Việt không dấu cho cả đầu vào NFC và NFD (bao gồm `đ`/`Đ` → `d`/`D`), giữ chính xác chỉ số phạm vi glyph khi tô sáng.
  Xác minh: chạy `cargo test -p pdfcraft-render` với unit test mới cho các cặp `"nguyen"` ↔ `"Nguyễn"`, `"duong"` ↔ `"Đường"`, `"cong hoa"` ↔ `"Cộng hòa"` (NFD) và tùy chọn `whole_words` đạt 100% pass.
- [ ] 2.2 Kết nối và kiểm chứng tìm kiếm không dấu qua cả thanh tìm nhanh (`Ctrl+F`) lẫn bảng tìm kiếm nâng cao (`Ctrl+Shift+F`) trong `pdfcraft-ui-egui`.
  Xác minh: chạy integration test UI `cargo test -p pdfcraft-ui-egui --test it` (gồm `find_counts_matches_across_pages` và kịch bản tìm không dấu trên Find bar & Search panel) đạt 100% pass và thời gian phản hồi tìm trên tài liệu 50 trang ≤ 500 ms.

## 3. Sao chép văn bản chuẩn hóa Unicode NFC (`pdfcraft-ui-egui`)

- [ ] 3.1 Áp dụng chuẩn hóa Unicode NFC tại đường xuất clipboard trong `crates/ui-egui/src/app/clipboard.rs` (`copy_selected_text`, `put_text`) và tác vụ sao chép nền `DocumentCopyJob::text` (`crates/ui-egui/src/state.rs`), đồng bộ cả bản plain text lẫn rich copy và giữ nguyên kiểm tra quyền cấm sao chép.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui` với test sao chép chuỗi NFD `"Tiếng Việt cộng hòa"` cho kết quả clipboard đúng 100% chuỗi NFC `"Tiếng Việt cộng hòa"` (19 ký tự) và test từ chối sao chép trên PDF khóa quyền pass.

## 4. Việt hóa hoàn chỉnh, vận hành offline và thương hiệu VietPDF

- [ ] 4.1 Hoàn thiện các chuỗi còn thiếu trong catalog tiếng Việt (`locales/vi/pdfcraft.tsv` và `common.tsv` theo `craft-i18n`), cập nhật `craft-i18n.rev` và kiểm tra hiển thị đủ dấu tiếng Việt trên giao diện Windows 10/11 x64.
  Xác minh: chạy `cargo xtask i18n-report` (có `CRAFT_I18N_DIR`) báo `0` chuỗi thiếu cho ngôn ngữ `vi` và `cargo test -p pdfcraft-ui-egui bundled_catalogs_are_consistent` pass.
- [ ] 4.2 Tắt mặc định `update_check_at_start` (`false`) khi khởi động để bảo đảm chạy offline hoàn toàn và không phát sinh truy vấn mạng ngoài lúc mở app.
  Xác minh: chạy test trong `crates/ui-egui/tests/it/updates.rs` (kiểm tra cấu hình mặc định không gọi `craft-update` lúc khởi động) đạt pass và kiểm tra thủ công khi ngắt mạng không có cảnh báo hay lưu lượng mạng đi ra ngoài.
- [ ] 4.3 Gỡ bỏ logo SVG ArtCraft, tên sản phẩm ArtCraft và nút/liên kết Discord khỏi `chrome.rs`, `home.rs`, `dialogs/about.rs`, thay bằng nhận diện VietPDF kèm ghi nhận nguồn gốc `pdfcraft` bằng văn bản thuần đúng `docs/brand/LICENSE-brand.txt`.
  Xác minh: grep toàn workspace không còn chuỗi/tài nguyên `artcraft` hay `discord.gg/artcraft` trong phần giao diện người dùng và kiểm tra ảnh chụp hộp thoại Giới thiệu / thanh tiêu đề hiển thị đúng nhận diện VietPDF.

## 5. Kiểm tra tích hợp cuối change

- [ ] 5.1 Chạy kiểm tra chất lượng tổng thể (`cargo xtask ci` hoặc `cargo test`, `cargo clippy`, `cargo deny check licenses`) và kiểm tra đối chiếu với các Scenario trong `specs/*/spec.md`.
  Xác minh: toàn bộ test suite, clippy và kiểm tra giấy phép phụ thuộc không phát sinh lỗi mới; mọi Scenario trong 3 spec đều có bằng chứng chạy pass.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để đóng change và cập nhật `openspec/specs/`.
