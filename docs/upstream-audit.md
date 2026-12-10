# Khảo sát upstream pdfcraft cho VietPDF

> Giai đoạn: spec (OpenSpec, bước explore). Tài liệu này không sửa code.
> Đối chiếu: sheet **VietPDF** trong `docs/input/feature-doichieu.xlsx` (dòng 6–36).
> Upstream: `storytold/pdfcraft`, nhánh `main`, commit `bc6ae04` (09/12/2026).

## 1. Phạm vi và cách làm

- Clone upstream để đọc (không build, không chạy). Repo `VietPDF` (Qaci-Vietsoft) hiện chỉ có `README.md`, chưa có code pdfcraft.
- Với mỗi dòng của sheet:
  1. tra checklist của chính upstream `parity/acrobat-features.toml` (864 tính năng, mỗi tính năng `shipped` phải dẫn ít nhất một test);
  2. kiểm lại trong code: file, hàm, và **tên test có tồn tại thật** (đã grep `fn <tên_test>` cho mọi test được dẫn dưới đây).
- **Giới hạn:** máy khảo sát chưa có Rust toolchain nên **chưa chạy test**. "Bằng chứng" ở đây nghĩa là code và test có mặt trong repo, chưa phải test đã pass. Cần chạy `cargo test` cho các crate liên quan ở buổi đánh giá A1–A5.
- Sheet ghi mã theo README bản 14/11/2026. Từ đó upstream đã lớn hơn nhiều: workspace hiện có 34 crate (thêm `optimize`, `create`, `export`, `edit`, `measure`, `compare`, `js`, `xfa`, `ocr`, `preflight`, `sign`, `redact`, `a11y`, `print`…), nhiều hơn danh sách 11 crate trong brief.

Mã giữ nguyên quy ước của brief: **C** có sẵn · **C?** phải kiểm · **V** có nhưng phải Việt hóa/mở rộng · **M** làm mới. Thêm ghi chú *(một phần)* khi upstream tự đánh dấu `partial`.

## 2. Tóm tắt thay đổi mã

| Dòng | Tính năng | Mã cũ | Mã đề xuất | Lý do ngắn |
|---|---|---|---|---|
| 12 | Xuất tóm tắt chú thích | C? | **C** *(một phần)* | `comment.summarize` có, mới có bố cục "chỉ chú thích" |
| 13 | Thay trang (Replace) | C? | **C** | `organize.replace-pages` shipped |
| 14 | Nén | M | **C + V** | Reduce File Size và Optimizer có; thiếu chế độ "dưới N MB" |
| 15 | Ảnh → PDF | M | **C** | `create.from-images` shipped |
| 16 | Xuất ảnh trang | V | **C** | `create.export-png`, `export-jpeg-tiff` shipped |
| 16 | Sang Word | M | **C** *(một phần)* **+ V** | `create.export-docx` partial, mất bố cục |
| 17 | Sửa chữ | C? | **C** *(một phần)* **+ V** | `edit.text-edit` partial; tiếng Việt chưa kiểm |
| 17 | Thay ảnh | C? | **C** | `edit.image-replace` shipped |
| 17 | Watermark, header/footer | M | **C** | shipped |
| 18 | Chữ ký hình ảnh, initials | M | **C** | `form.fill-sign-signature` shipped |
| 19 | Tạo trường form | M | **C** | `form.add-*` shipped |
| 21 | PAdES B-LT | M | **C** *(một phần)* **+ V** | có B-T/LTV với dữ liệu thu hồi do người gọi cung cấp |
| 29 | Đo khoảng cách, diện tích | M | **C** | `comment.measure-*` shipped/partial |
| 30 | So sánh chữ và hình | M | **C** (+ M cho phần AI) | `misc.compare-*` shipped |
| 31 | PDF/A | C? | **C** *(một phần)* | verify/convert 2b, 3b |
| 32 | Autotag | M | **C** *(một phần)* | `a11y.autotag` partial |
| 35 | Chặn JavaScript/XFA | M | **C + V** | công tắc có sẵn nhưng **mặc định bật** |
| 36 | Chú thích trong file | M | **C** | chú thích lưu trong PDF, xuất XFDF |
| 6 | Việt hóa giao diện | V | **V nhỏ** | catalog `vi` đã có 98,4% |

Các dòng còn lại giữ nguyên mã (xem bảng đầy đủ ở mục 3).

## 3. Bảng đối chiếu đầy đủ

Đường dẫn tính từ gốc repo pdfcraft. "ck:" là id trong `parity/acrobat-features.toml`.

| Dòng | Nhóm | Tính năng VietPDF | Mã cũ | Mã đề xuất | Bằng chứng (crate · file · test) | Ghi chú |
|---|---|---|---|---|---|---|
| 6 | Xem | Mở, zoom sâu theo ô, liên tục/1/2 trang, toàn màn hình, nhiều tab, bookmark, thumbnail, nhãn trang; Việt hóa UI | C + V | **C + V nhỏ** | `pdfcraft-ui-egui`, `pdfcraft-render` · ck: `view.layout-*`, `view.document-tabs`, `view.thumbnails-panel`, `view.bookmarks-panel`, `view.page-labels-display` (shipped), `view.deep-zoom-tiles` (partial) · test `render/src/raster/tests.rs::tiles_match_full_render`, `ui-egui/tests/it/view.rs::switching_modes_keeps_the_current_page_at_fixed_zoom` · i18n: `docs/localization.md`, `ui-egui/src/i18n/tests.rs::bundled_catalogs_are_consistent` | **Tiếng Việt đã là ngôn ngữ giao diện** (`vi`, 2.851/2.897 chuỗi = 98,4%, có người bản ngữ review). Catalog nằm ở repo ngoài `storytold/craft-i18n` (`locales/vi/*.tsv`), nhúng lúc build qua `CRAFT_I18N_DIR`. Phần V còn lại: 46 chuỗi thiếu, lỗi engine/OS vẫn tiếng Anh, chưa có trợ giúp tiếng Việt, đổi thương hiệu |
| 7 | Xem | Tìm khi gõ, chọn, sao chép; tìm không dấu; sao chép NFC | C + V | **C + V** (giữ) | `pdfcraft-render`, `pdfcraft-ui-egui` · `render/src/text/search.rs::find`, `render/src/text.rs::fold_case`, `ui-egui/src/canvas/find.rs::rerun_find`, `ui-egui/src/panels/search_ui.rs`, `ui-egui/src/app/clipboard.rs::copy_selected_text` · test `ui-egui/tests/it/ui.rs::find_counts_matches_across_pages`, `ui-egui/tests/it/ui.rs::drag_selects_text_and_copy_returns_it`, `render/tests/it/search.rs::search_matches_reference_for_unicode_gaps_limits_and_word_boundaries` | Xác nhận **chưa có tìm không dấu**: `fold_case` chỉ gập hoa/thường (thêm `İ/ı` và `Σ/σ/ς`) và `ligature_letters` (fi, ffi). **Chưa có chuẩn hóa NFC khi sao chép**: `copy_selected_text` đưa thẳng `selected_text()` (và `DocumentCopyJob::text`) ra clipboard. Crate `unicode-normalization` hiện chỉ dùng trong `pdfcraft-redact` (`redact/src/metadata.rs`) |
| 8 | Xem | Chế độ đọc, giao diện sáng/tối | C | **C** | ck: `view.read-mode`, `view.theme-light-dark`, `view.theme-system` · test `ui-egui/tests/it/theme.rs::toolbar_and_view_menu_share_three_state_preferences` | |
| 9 | Xem | Đọc to bằng giọng tiếng Việt của OS | M | **M** | ck: `a11y.read-aloud` = planned | Không có code TTS |
| 10 | Comment | Highlight, gạch, sticky note, hộp chữ, vẽ, hình khối, luồng trả lời; font có dấu nhúng | C + V | **C + V** (V lớn hơn dự kiến) | `pdfcraft-annot` · ck: `comment.highlight`, `comment.sticky-note`, `comment.pencil`, `comment.reply`… shipped; `comment.text-box` partial · test `ui-egui/tests/it/comments.rs::dragging_over_text_with_the_highlighter_highlights_it`, `annot/src/tests.rs::text_box_text_and_colour_changes_are_drawn` | Hộp chữ vẽ bằng Helvetica (WinAnsi). Chỉ tiếng Thái có đường riêng (glyph Type 3 + ToUnicode). Các chữ Việt ngoài WinAnsi (ư, ơ, ạ, ễ, đ…) **chưa có đường nhúng font**. Phải làm cho change `add-annotations` |
| 11 | Comment | Con dấu "Đã duyệt", "Đã xem", dấu riêng | C + V | **C + V** (giữ) | ck: `comment.stamps-standard`, `stamps-dynamic`, `stamps-custom` shipped · test `ui-egui/tests/it/stamps.rs::creating_placing_and_keeping_custom_stamps` | V = thêm mẫu dấu tiếng Việt (vướng cùng vấn đề font ở dòng 10) |
| 12 | Comment | Danh sách, lọc, tìm không dấu; xuất tóm tắt | C + V; C? | **C + V; C** *(một phần)* | ck: `comment.list-view`, `filter-comments`, `sort-comments` shipped; `search-comments` partial; `summarize` partial · test `ui-egui/tests/it/comments.rs::search_finds_a_comment_by_the_status_set_on_one_of_its_replies`, `ui-egui/tests/it/comments.rs::comments_take_checkmarks_lock_hide_and_summarize` | Tóm tắt: có, chỉ bố cục "chỉ chú thích". Tìm trong panel theo tác giả/nội dung/loại, chưa không dấu |
| 13 | Organize | Xoay, xóa, chèn, di chuyển, trích, tách, gộp giữ bookmark; Undo/Redo; Replace | C; C? | **C** | `pdfcraft-organize`, `pdfcraft-engine` · ck: `organize.*` shipped, `core.undo-redo` · test `organize/src/tests.rs::replace_pages_swaps_content_but_keeps_annotations`, `organize/src/tests.rs::rotate_repeated_indices_accumulate_from_the_current_page_value` | Có thêm tách theo dung lượng và theo bookmark |
| 14 | Compress | Nén theo mục tiêu "dưới 10 MB", không tạo file lớn hơn | M | **C + V** | `pdfcraft-optimize` · ck: `optimize.reduce-file-size` shipped, `optimize.optimizer` partial, `optimize.only-if-smaller` shipped · test `ui-egui/tests/it/create.rs::reduce_file_size_writes_a_compact_copy`, `ui-egui/tests/it/create.rs::reduce_file_size_saves_nothing_when_the_file_is_already_small`, `automation/tests/it/automation.rs::creating_and_reducing_through_tools` | Có nén một nút (ảnh >225 ppi xuống 150 ppi JPEG, CCITT G4, gộp tài nguyên, object streams) và **không lưu bản không nhỏ hơn**. Chưa có chế độ "đạt dưới N MB" (grep `target size` trong `crates/optimize` không thấy) → V |
| 15 | Create | Ảnh → PDF; Office → PDF qua VietWord/VietCell/VietSlide | M | **C; M** | `pdfcraft-create` · ck: `create.from-images`, `create.from-multipage-tiff`, `create.create-multiple` shipped; `create.from-office` partial (sidecar LibreOffice) · test `create/src/tests.rs::black_and_white_images_are_stored_at_one_bit` | Ảnh → PDF có sẵn, kể cả menu chuột phải trong MSI. Office → PDF qua VietWord… vẫn M |
| 16 | Export | Ảnh trang (MVP); Word (Beta); Excel qua OCR bảng (GA) | V; M | **C; C** *(một phần)* **+ V; M** | `pdfcraft-export` · ck: `create.export-png`, `export-jpeg-tiff` shipped; `export-docx`, `export-pptx` partial; `export-xlsx` planned · test `ui-egui/tests/it/export.rs::export_dialogs_write_images_and_text`, `export/src/tests.rs::word_table_cell_widths_follow_the_columns_they_span` | Upstream tự ghi .docx "mất bố cục" (#773) |
| 17 | Edit | Sửa chữ, thay ảnh; watermark, header/footer | C?; M | **C** *(một phần)* **+ V; C** | `pdfcraft-edit` · ck: `edit.text-edit` partial, `edit.image-replace`, `edit.watermark-*`, `edit.header-footer-*`, `edit.background-*` shipped · test `edit/src/tests.rs::page_images_move_turn_replace_and_delete`, `edit/src/tests.rs::watermarks_rotate_fade_and_can_go_behind` | Sửa chữ có sẵn nhưng yếu với font subset; với tiếng Việt chưa kiểm → V. Bates có (partial) |
| 18 | Fill & Sign | Điền AcroForm, font có dấu; chữ ký hình ảnh, initials | C + V; M | **C + V; C** | `pdfcraft-forms` · `forms/src/appearance.rs` (chú thích đầu file) · ck: `form.fill-*`, `form.fill-sign-signature` shipped · test `ui-egui/tests/it/forms.rs::typing_into_a_text_field_and_tabbing_on`, `ui-egui/tests/it/fill_sign.rs::drawn_signatures_resize_from_their_corners` | `appearance.rs` ghi rõ: chữ font trường không chứa được (ngoài WinAnsi với Helvetica) **được vẽ thành `?`** và gắn `/NeedAppearances`. Chữ Việt ngoài WinAnsi sẽ hiện `?` → V bắt buộc. Chữ ký gõ, vẽ, ảnh và initials có sẵn |
| 19 | Prepare Form | Tạo trường form mới | M | **C** | ck: `form.add-text-field`, `add-checkbox`, `add-radio`, `add-dropdown`, `add-listbox`, `add-signature-field` shipped; `form.auto-detect-fields` partial · test `forms/src/tests.rs::every_field_type_can_be_added_named_and_drawn`, `ui-egui/tests/it/prepare.rs::placing_moving_editing_and_deleting_a_field` | Sheet ghi "upstream chỉ điền form": không còn đúng |
| 20 | Layers, Attachments | Layer, đính kèm, thuộc tính | C | **C** | ck: `view.layers-panel`, `view.attachments-panel` shipped · test `render/src/raster/tests.rs::layer_override_hides_content` | |
| 21 | Certificate | Token PKCS#11 CA VN, ký từ xa, mẫu NĐ 30, xác minh; PAdES B-B (Beta), B-LT (GA) | C + V; M | **C + V; M; C** *(một phần)* **+ V** | `pdfcraft-sign` · ck: `sign.cades-pades-bb`, `sign.windows-cert-store`, `sign.validate-all`, `sign.changes-after-signing` shipped; `sign.pkcs11` planned; `sign.pades-bt`, `sign.ltv`, `sign.ocsp-crl` partial; `sign.signature-appearance` partial · test `sign/tests/it/pdf.rs::signing_with_windows_store_identities` | PKCS#11: **M** (đúng). Ký qua kho chứng thư Windows (CNG) có sẵn: token CA VN cài minidriver CNG có thể ký được qua đường này, cần thử với token thật. Ký từ xa qua API CA: M. Mẫu NĐ 30: V |
| 22 | Request e-sign | Nhiều người ký theo thứ tự qua máy chủ | M | **M** | ck: `sign.request-esignatures` = na | |
| 23 | Protect | Mật khẩu mở/chủ, quyền, AES-256; mật khẩu có dấu | C | **C** | `pdfcraft-crypt` · ck: `protect.password-to-open`, `permissions-*`, `encryption-level` shipped · test `ui-egui/tests/it/protect.rs::protecting_for_viewing_requires_matching_passwords_and_saves_encrypted` | README: mật khẩu Unicode chuẩn hóa SASLprep. Vẫn cần test riêng cho mật khẩu tiếng Việt (NFC và NFD) |
| 24 | Redact | Che thật, làm sạch; gợi ý che CCCD/SĐT/STK | C + V | **C + V** (giữ) | `pdfcraft-redact` · ck: `protect.apply-redactions`, `redact-patterns`, `redact-regex`, `sanitize` shipped; `redact-pattern-locales` planned · test `redact/src/tests.rs::hidden_information_is_counted_and_removed` | Có che theo regex: mẫu CCCD/SĐT/STK có thể làm bằng regex, PII Shield là phần V |
| 25 | Scan & OCR | Tesseract + `vie`, offline | C + V | **C + V** (sửa mô tả) | `pdfcraft-ocr`, `apps/pdfcraft-ocr-worker` · ck: `ocr.recognize-*` shipped; `ocr.ocr-languages`, `ocr-engines` partial · test `engine/src/tests.rs::recognize_text_makes_a_scanned_page_searchable` | Engine mặc định là **ocrs** (chỉ chữ Latin **không dấu**). Tesseract là engine phụ, dùng bản đã cài trên máy. Model ocrs giấy phép **CC-BY-SA**, không nằm trong danh sách cho phép của F-Eco → phải hỏi |
| 26 | Chữ mã cũ | TCVN3/VNI → Unicode | M | **M** | grep `tcvn`, `vni` trong `crates/` không có kết quả | |
| 27 | Print | In | C | **C** | `pdfcraft-print` · ck: `print.print-dialog` shipped · test `ui-egui/tests/it/print.rs::paper_choice_survives_cancel_and_settings_restore` | |
| 28 | Save | Lưu tăng dần, nguyên tử, tự lưu, khôi phục | C | **C** | `pdfcraft-engine` · ck: `core.incremental-save`, `core.autosave`, `core.crash-recovery` shipped · test `ui-egui/tests/it/recovery.rs::a_crashed_session_is_offered_and_recovered_unsaved` | |
| 29 | Measure | Đo khoảng cách, diện tích | M | **C** | `pdfcraft-measure` · ck: `comment.measure-area`, `measure-perimeter` shipped; `measure-distance`, `measure-scale` partial · test `measure/src/tests.rs::calibrated_lengths_concave_areas_and_axis_scales` | |
| 30 | Compare | So sánh chữ và hình; AI nêu điều khoản thay đổi | M | **C; M** | `pdfcraft-compare` · ck: `misc.compare-text`, `compare-visual`, `compare-report` shipped · test `compare/src/lib.rs::insertions_deletions_and_replacements` | Phần AI vẫn M |
| 31 | PDF/A | Kiểm tra, chuyển PDF/A | C? | **C** *(một phần)* | `pdfcraft-preflight` · ck: `optimize.pdfa-validate`, `pdfa-convert` partial · test `preflight/src/tests.rs::verify_reports_what_breaks_pdfa` | Mới 2b, 3b; chưa nhúng font khi chuyển |
| 32 | Accessibility | Kiểm tra trợ năng; autotag | C; M | **C; C** *(một phần)* | `pdfcraft-a11y` · ck: `a11y.checker` shipped, `a11y.autotag` partial · test `automation/tests/it/automation.rs::autotag_preview_proposes_text_without_changing_the_pdf` | |
| 33 | Hàng loạt | CLI, MCP; tác vụ cả thư mục (gộp, nén, OCR) | C + V | **C + V** (giữ) | `pdfcraft-automation`, `apps/pdfcraft-cli` · ck: `misc.cli-*`, `misc.mcp-server` shipped; `misc.batch-processing`, `optimize.batch-optimize` partial; `ocr.recognize-multiple` shipped · test `automation/tests/it/automation.rs::mcp_session_over_stdio`, `automation/tests/it/batch.rs::batch_recurses_preserves_paths_continues_errors_and_never_replaces_outputs` | |
| 34 | AI Assistant | Tóm tắt, hỏi đáp có số trang | M | **M** | ck: `misc.ai-provider`, `misc.ai-summary`, `misc.ai-ask` = planned | Cổng MCP có sẵn để nối plug-in |
| 35 | Bảo mật | Không chạy JS/XFA ở MVP; báo khi file có JS | M | **C + V** | `pdfcraft-js` (sandbox boa), `pdfcraft-xfa` · ck: `form.js-security` shipped · `engine/src/js.rs::set_javascript`, `engine/src/session.rs` (`#[derive(Default)]`, `js_off: bool`), `ui-egui/src/app/prefs.rs` (chỉ gọi `set_javascript` khi đã có thiết lập lưu) · test `js/src/tests.rs::the_sandbox_has_no_host_access`, `engine/src/document_actions_tests.rs::the_open_action_does_not_run_with_javascript_off` | Upstream **chạy JS theo mặc định** (`js_off` mặc định `false`). XFA động cũng chỉ được dựng khi JS bật (`engine/src/open.rs`). V = đổi mặc định sang tắt và thêm thông báo khi file có JS (chưa thấy thông báo này) |
| 36 | Chia sẻ | Chú thích trong file (MVP); bình luận chung qua máy chủ (Beta) | M | **C; M** | ck: `comment.export-fdf-xfdf`, `import-fdf-xfdf` shipped; `comment.shared-review` = na | Chú thích lưu trong PDF là tính năng sẵn có |

## 4. Phát hiện ngoài sheet (cần người duyệt biết)

1. **Kiểm tra cập nhật lên mạng khi khởi động.** `update_check_at_start: true` (`ui-egui/src/app.rs`, `dialogs/preferences.rs`) gọi GitHub Releases qua `craft-update`. Trái với ràng buộc offline và với việc F-Launcher lo cập nhật. Đã đưa vào change `add-viewing-search-vi`.
2. **Thương hiệu ArtCraft.** README và `docs/brand/LICENSE-brand.txt` yêu cầu bản fork **gỡ tên và logo ArtCraft**. Thanh tiêu đề có nút Discord (`ui-egui/src/chrome.rs`, `home.rs`, `dialogs/about.rs`). Chứng thư ký mã của upstream là của "Learning Machines": VietPDF phải ký bằng chứng thư riêng.
3. **Phụ thuộc repo ngoài.** `craft-libs` (ghim theo rev), `craft-i18n` (catalog dịch, ghim trong `craft-i18n.rev`) và `craft-fonts` (font OFL-1.1, tùy chọn). Muốn sửa bản dịch tiếng Việt thì phải sửa `craft-i18n`, không phải pdfcraft. Cần quyết định: fork cả ba hay gửi PR ngược về upstream.
4. **Giấy phép.** pdfcraft là MIT OR Apache-2.0 (brief chỉ ghi Apache-2.0). `deny.toml` của upstream chỉ cho phép giấy phép dễ dãi, không có GPL. Hai điểm cần F-Eco duyệt: model OCR ocrs (CC-BY-SA) và font craft-fonts (OFL-1.1).
5. **Chữ Việt ghi vào PDF hiện thành `?`** ở trường form và hộp chữ (dòng 10, 18). Đây là việc lớn nhất của nhóm Comment và Fill & Sign.
6. **Upstream đang ở mức alpha** theo tự đánh giá (`docs/target-app-parity.md`): dựng hình còn mượn crate `hayro`; độ đầy đủ tính năng khoảng 57% (không trọng số).

## 5. Ảnh hưởng tới kế hoạch change

- `add-viewing-search-vi`: phần mới thật sự là tìm không dấu, sao chép NFC, hoàn thiện catalog `vi`, tắt kiểm tra cập nhật, đổi thương hiệu. Phần xem chỉ cần kiểm chứng.
- `add-compress-create-export`: nhỏ hơn dự kiến. Nén chỉ cần thêm chế độ mục tiêu dung lượng; ảnh → PDF có sẵn.
- `add-forms-security`: nhỏ hơn dự kiến về chức năng (tạo form, chữ ký ảnh, công tắc JS đều có), nhưng phải xử lý font tiếng Việt và đổi mặc định JS.
- Beta/GA: đo, so sánh, PDF/A, autotag đã có một phần. Có thể kéo sớm nếu người duyệt muốn.
- Việc tăng giảm phạm vi theo bảng này để người duyệt quyết định. Chưa tự sửa sheet gốc.
