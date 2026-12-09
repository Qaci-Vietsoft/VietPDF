# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (ADR kiến trúc tổng thể được duyệt mới chốt chi tiết module và bắt đầu viết code, theo mục 6 và mục 7 của `VIETPDF_BRIEF.md`).

## Bối cảnh (Context)

Change `add-viewing-search-vi` kế thừa trực tiếp năng lực đọc PDF, hiển thị đa tab, giao diện `egui` và hệ thống i18n có sẵn của upstream `storytold/pdfcraft` (`bc6ae04`), đồng thời bổ sung các phần còn thiếu cho tiếng Việt, offline và thương hiệu VietPDF (xem động lực tại [proposal.md](proposal.md) và kết quả khảo sát mã nguồn tại `docs/upstream-audit.md`).

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Tận dụng tối đa các crate có sẵn của `pdfcraft` (`pdfcraft-render`, `pdfcraft-engine`, `pdfcraft-ui-egui`) cho xem, cuộn, phóng to theo ô, bookmark, thumbnail, Read mode và sáng/tối.
- Định hình điểm chèn tối thiểu cho tìm kiếm tiếng Việt không dấu (chuẩn hóa + gập dấu ngay trong tầng tìm chữ `pdfcraft-render`) để cả Find bar (`Ctrl+F`) lẫn Advanced Search (`Ctrl+Shift+F`) tự động dùng chung một luồng.
- Chuẩn hóa NFC tập trung tại điểm xuất clipboard trong `pdfcraft-ui-egui` (cho cả sao chép vùng chọn tức thời và `DocumentCopyJob` nền).
- Bổ sung chuỗi `vi` còn thiếu, tắt mặc định `update_check_at_start`, và thay tài sản thương hiệu ArtCraft bằng VietPDF.

**Không thuộc phạm vi (ở change này):**
- Không xử lý chú thích/hộp chữ tiếng Việt (`add-annotations`), điền form (`add-forms-security`), nén/tạo/xuất (`add-compress-create-export`) hay chuyển chữ mã cũ TCVN3/VNI (Beta).
- Không viết tài liệu hướng dẫn người dùng (User Manual) tiếng Việt hoàn chỉnh ở bước này; tập trung phủ 100% chuỗi giao diện ứng dụng.
- Không sửa code ứng dụng trong giai đoạn viết spec.

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Tìm kiếm tiếng Việt không dấu tại tầng `pdfcraft-render`
- **Phương án sơ bộ:** Mở rộng chuẩn hóa truy vấn và văn bản trang trong `crates/render/src/text.rs` (`fold_case` hoặc hàm `fold_search` chuyên biệt gọi từ `crates/render/src/text/search.rs::find` và `find_in_text`), dùng `unicode-normalization` tách NFD, loại bỏ Unicode combining marks (`\u{0300}..=\u{036F}`, `\u{1AB0}..=\u{1AFF}`, `\u{1DC0}..=\u{1DFF}`, `\u{FE20}..=\u{FE2F}` hoặc kiểm tra `is_combining_mark` tổng quát), ánh xạ `đ`/`Đ` → `d` (hoặc `D` khi `sensitive = true`), rồi giữ nguyên ánh xạ độ dài glyph gốc để tô sáng đúng phạm vi ký tự trên trang.
- **Lựa chọn thay thế:** Chỉ thêm tùy chọn tìm không dấu ở tầng UI (`canvas/find.rs`) hoặc tách thành chỉ mục phụ riêng. Phương án nằm ở `pdfcraft-render` gọn hơn vì tái sử dụng cho cả Find bar, Search panel, `find_in_text` (Edit text) và automation/MCP sau này.
- **Chờ system design chốt:** Có cần tách công tắc UI riêng ("Khớp dấu tiếng Việt" / "Match diacritics") hay mặc định tìm không dấu khi tắt `Match case` / hoặc luôn bật khi người dùng gõ không dấu (smart-case cho dấu: gõ không dấu → khớp cả có dấu; gõ có dấu → khớp chính xác dấu)? Cần chốt quy tắc UX này trong system design.

### 2. Chuẩn hóa NFC khi sao chép tại `pdfcraft-ui-egui`
- **Phương án sơ bộ:** Dùng `unicode_normalization::UnicodeNormalization::nfc` (crate `unicode-normalization` đã có sẵn trong workspace `Cargo.toml` qua `pdfcraft-redact`) chuẩn hóa chuỗi tại hai đường xuất clipboard trong `crates/ui-egui/src/app/clipboard.rs` (`copy_selected_text`, `put_text` hoặc ngay trước khi ghi `Flavor::text` / `drain_text_copies`).
- **Rủi ro cần kiểm:** Kiểm tra phần `rich_copy` (HTML) để đảm bảo phần văn bản thuần trong HTML và bản `Flavor::text` đồng bộ NFC với nhau.

### 3. Hoàn thiện catalog tiếng Việt (`craft-i18n`) và gói font
- **Phương án sơ bộ:** Bổ sung 46 chuỗi thiếu của `locales/vi/pdfcraft.tsv` (và `common.tsv` nếu cần), bảo đảm tỷ lệ phủ 100% theo `cargo xtask i18n-report`. Chưa cần thêm font nặng vì `epaint_default_fonts` (Inter) đã phủ ký tự Latin mở rộng có dấu tiếng Việt (xác nhận trong `docs/localization-parity.md`).
- **Chờ system design chốt:** Mô hình quản lý repo phụ thuộc (`storytold/craft-i18n`, `storytold/craft-libs`): fork nội bộ dưới tổ chức `Qaci-Vietsoft` hay gửi PR ngược về `storytold/craft-i18n` và ghim `craft-i18n.rev` mới.

### 4. Tắt kiểm tra cập nhật offline & thay thế thương hiệu
- **Phương án sơ bộ:** Đặt `update_check_at_start: false` làm mặc định ở `crates/ui-egui/src/app.rs` và `dialogs/preferences.rs` (hoặc ẩn hẳn phần tự cập nhật GitHub khi phát hành qua F-Launcher); thay các tệp `docs/brand/artcraft-*.svg` và nút Discord trong `crates/ui-egui/src/chrome.rs` và `dialogs/about.rs` bằng tài sản thương hiệu VietPDF, giữ ghi nhận nguồn gốc `pdfcraft` bằng văn bản thuần theo đúng `docs/brand/LICENSE-brand.txt`.
- **Chờ system design chốt:** Cấu hình `f-app.toml` và việc có giữ mục Preferences `Check for updates` (ở trạng thái ẩn/khóa) khi đóng gói F-Eco hay không.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Ánh xạ phạm vi glyph khi bỏ dấu làm lệch highlight]** Khi tách NFD để so khớp, 1 ký tự dựng sẵn như `ế` (1 char) tách thành `e` + 2 dấu (3 chars), làm thay đổi chỉ số char nếu không theo dõi ranh giới glyph → **Giảm thiểu:** Giữ nguyên cấu trúc `texts: Vec<String>` theo từng `TextGlyph` giống `search.rs` hiện tại hoặc lập bảng ánh xạ chỉ số ký tự gốc ↔ ký tự đã gập dấu, kiểm thử kỹ bằng unit test với các từ ghép NFD/NFC và `đ/Đ`.
- **[Rủi ro: Hiệu năng tìm kiếm trên PDF lớn]** Tách/gập dấu lặp lại mỗi khung hình gõ phím có thể chậm với tài liệu hàng trăm trang → **Giảm thiểu:** `PageText::find_opts` chỉ chạy lại khi `query` đổi (`case_query != query`) và cache/chuẩn hóa ở mức `TextGlyph` theo trang.
- **[Rủi ro: Chưa chạy được `cargo test` trên máy hiện tại]** Máy khảo sát chưa có toolchain Rust nên hành vi runtime của upstream mới chỉ được đối chiếu qua mã nguồn và tên test → **Giảm thiểu:** Đưa bước cài toolchain và chạy baseline `cargo test` cho `pdfcraft-render` và `pdfcraft-ui-egui` làm task kiểm chứng bắt buộc đầu tiên khi sang giai đoạn triển khai.
