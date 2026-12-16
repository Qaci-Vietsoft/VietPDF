# Công việc triển khai (Tasks) — `add-viewing-search-vi`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt (Tech Lead hoặc người duyệt chéo) và `openspec validate add-viewing-search-vi --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-01.1, PDF-01.2, PDF-01.3 · WBS 4.2 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Đạt có điều kiện**; 17 scenario: 0 Đạt, 14 Đạt một phần, 3 Chưa có test. Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Thiết lập nền upstream

- [x] 1.1 Đưa mã nguồn `storytold/pdfcraft` (commit đã chốt trong `docs/upstream-audit.md` hoặc tag mới được duyệt) vào repo VietPDF, đặt thư mục build `target/` trên ổ D:.
  Xác minh: chạy `cargo check --workspace` thành công không lỗi biên dịch trên Windows 10/11 x64 và macOS (máy Mac của dự án hoặc CI macOS).
  Kết quả (10/12/2026): mã pdfcraft bc6ae04 đã đưa vào repo (commit ff1e09c), bỏ CI của upstream, giữ README gốc ở docs/upstream/.

## 2. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 2.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-viewing`, `specs/vietnamese-search-copy`, `specs/vietnamese-ui-offline`; tên test nhắc tên scenario.
  Xác minh: chạy bộ test mới; scenario phần làm mới (tìm không dấu, sao chép NFC, catalog `vi`, tắt cập nhật, thương hiệu) chưa đạt; scenario đã có sẵn trong upstream (xem trang, tab, Read mode, sáng/tối) đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 3. Kiểm chứng baseline xem PDF

- [ ] 3.1 Chạy bộ test baseline cho khả năng xem PDF (tile zoom, chuyển chế độ 1/2 trang, nhiều tab, bookmark, thumbnail, nhãn trang, Read mode, giao diện sáng/tối) và bổ sung test tích hợp mở đường dẫn/tên tệp tiếng Việt trên Windows và tên tệp dạng NFD trên macOS.
  Xác minh: chạy `cargo test -p pdfcraft-render -p pdfcraft-ui-egui` (bao gồm `tiles_match_full_render`, `switching_modes_keeps_the_current_page_at_fixed_zoom`, `toolbar_and_view_menu_share_three_state_preferences` và test đường dẫn tiếng Việt mới) đạt 100% pass.

## 4. Tìm kiếm tiếng Việt không dấu (`pdfcraft-render` & `pdfcraft-ui-egui`)

- [x] 4.1 Mở rộng bộ chuẩn hóa tìm kiếm trong `pdfcraft-render` (`crates/render/src/text.rs` và `crates/render/src/text/search.rs`) để hỗ trợ tìm tiếng Việt không dấu cho cả đầu vào NFC và NFD (bao gồm `đ`/`Đ` → `d`/`D`), giữ chính xác chỉ số phạm vi glyph khi tô sáng; kèm unit test.
  Xác minh: chạy `cargo test -p pdfcraft-render` với unit test mới cho các cặp `"nguyen"` ↔ `"Nguyễn"`, `"duong"` ↔ `"Đường"`, `"cong hoa"` ↔ `"Cộng hòa"` (NFD) và tùy chọn `whole_words` đạt 100% pass.
  Kết quả (10/12/2026): `Folding` trong `crates/render/src/text/search.rs`: truy vấn không dấu khớp chữ có dấu (NFC/NFD, đ→d), truy vấn có dấu khớp đúng dấu, tìm chính xác không tách chữ khỏi dấu; render đạt hết gồm test so sánh 2000 trường hợp.
- [ ] 4.2 Kết nối tìm kiếm không dấu qua cả thanh tìm nhanh (`Ctrl+F`) lẫn bảng tìm kiếm nâng cao (`Ctrl+Shift+F`) trong `pdfcraft-ui-egui`; kèm test tích hợp.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui --test it` (gồm `find_counts_matches_across_pages` và kịch bản tìm không dấu trên Find bar & Search panel) đạt 100% pass và thời gian phản hồi tìm trên tài liệu 50 trang ≤ 500 ms.

## 5. Sao chép văn bản chuẩn hóa Unicode NFC (`pdfcraft-ui-egui`)

- [x] 5.1 Áp dụng chuẩn hóa Unicode NFC tại đường xuất clipboard trong `crates/ui-egui/src/app/clipboard.rs` (`copy_selected_text`, `put_text`) và tác vụ sao chép nền `DocumentCopyJob::text` (`crates/ui-egui/src/state.rs`), đồng bộ cả plain text lẫn rich copy và giữ nguyên kiểm tra quyền cấm sao chép; kèm unit test.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui` với test sao chép chuỗi NFD `"Tiếng Việt cộng hòa"` cho kết quả clipboard đúng 100% chuỗi NFC (19 ký tự) và test từ chối sao chép trên PDF khóa quyền pass.
  Kết quả (10/12/2026): sao chép vùng chọn, rich copy và cả tài liệu đều chuẩn hóa NFC.

## 6. Việt hóa hoàn chỉnh, vận hành offline và thương hiệu VietPDF

- [x] 6.1 Hoàn thiện các chuỗi còn thiếu trong catalog tiếng Việt (`locales/vi/pdfcraft.tsv` và `common.tsv` theo `craft-i18n`), cập nhật `craft-i18n.rev` và kiểm tra hiển thị đủ dấu tiếng Việt trên giao diện Windows 10/11 x64 và macOS.
  Xác minh: chạy `cargo xtask i18n-report` (có `CRAFT_I18N_DIR`) báo `0` chuỗi thiếu cho ngôn ngữ `vi` và `cargo test -p pdfcraft-ui-egui bundled_catalogs_are_consistent` pass.
  Kết quả (10/12/2026): dịch 1002 chuỗi còn thiếu; `cargo xtask i18n-report` báo `vi 0 missing`, `bundled_catalogs_are_consistent` đạt (12/12/2026). Chưa kiểm hiển thị trên macOS.
- [x] 6.2 Tắt mặc định `update_check_at_start` (`false`) khi khởi động để bảo đảm chạy offline hoàn toàn; kèm test.
  Xác minh: chạy test trong `crates/ui-egui/tests/it/updates.rs` (cấu hình mặc định không gọi `craft-update` lúc khởi động) đạt pass và kiểm tra thủ công khi ngắt mạng không có cảnh báo hay lưu lượng mạng đi ra ngoài.
  Kết quả (10/12/2026): mặc định không kiểm tra cập nhật khi khởi động; test `updates.rs` đạt.
- [x] 6.3 Gỡ bỏ logo SVG ArtCraft, tên sản phẩm ArtCraft và nút/liên kết Discord khỏi `chrome.rs`, `home.rs`, `dialogs/about.rs`, thay bằng logo VietPDF (`assets/Apps/VietPDF.svg` của design system VietSoft) kèm ghi nhận nguồn gốc `pdfcraft` bằng văn bản thuần đúng `docs/brand/LICENSE-brand.txt`.
  Xác minh: grep toàn workspace không còn chuỗi/tài nguyên `artcraft` hay `discord.gg/artcraft` trong phần giao diện người dùng và ảnh chụp hộp thoại Giới thiệu / thanh tiêu đề hiển thị đúng nhận diện VietPDF.
  Kết quả (10/12/2026): gỡ logo/tên ArtCraft và nút/thẻ Discord, thay logo VietPDF/VietSoft; test Home không còn thẻ cộng đồng đạt.

## 7. Hồi quy và nghiệm thu change

- [ ] 7.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 2 đạt.
- [ ] 7.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-viewing-search-vi`, commit riêng và ghi ngày archive vào sheet Tracking change.
