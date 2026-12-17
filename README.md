# VietPDF

Trình xem và chỉnh sửa PDF tiếng Việt thuộc bộ VietSoft (Viet Dragon AI 2027) của Viện QACI. App chạy trên Windows (macOS đang kiểm thử), dữ liệu ở lại trên máy. Cài và cập nhật qua VietLauncher. PIC: Nguyễn Minh Trí.

**Hướng dẫn sử dụng: [docs/huong-dan-su-dung.md](docs/huong-dan-su-dung.md)** · Nhật ký thay đổi: [CHANGELOG.md](CHANGELOG.md)

![Màn hình VietPDF](docs/store/1-man-hinh-chinh.png)

## Tính năng

- Xem PDF và tìm tiếng Việt không dấu (gõ `bach dang` ra "Bạch Đằng"); OCR cho bản scan.
- Chú thích, điền biểu mẫu, ký bằng chữ có dấu; chia sẻ bình luận qua XFDF.
- Sắp xếp, xoay, xóa, chèn, thay trang; tách và gộp tệp.
- Nén theo dung lượng mục tiêu (cả thư mục), tạo PDF từ ảnh và tài liệu VietWord, VietCell, VietSlide, xuất ảnh.
- Bảo vệ bằng mật khẩu AES-256; JavaScript và XFA trong PDF tắt mặc định.
- Trợ lý AI dạng chat bên cạnh trang, trích dẫn số trang, dùng khóa API của bạn (Gemini, Claude, OpenAI). Khóa giữ trong Windows Credential Manager / macOS Keychain. AI bên ngoài điều khiển VietPDF qua MCP (`pdfcraft-cli mcp`). Chi tiết: [docs/ai-assistant.md](docs/ai-assistant.md).
- Giao diện theo thiết kế VietSoft ([docs/design-vietsoft.md](docs/design-vietsoft.md)), tiếng Việt mặc định.

VietPDF dựa trên [storytold/pdfcraft](https://github.com/storytold/pdfcraft) (MIT OR Apache-2.0), commit `bc6ae04`. README gốc của upstream: [docs/upstream/pdfcraft-README.md](docs/upstream/pdfcraft-README.md). Kết quả khảo sát upstream: [docs/upstream-audit.md](docs/upstream-audit.md).

## Cấu trúc

| Thư mục | Nội dung |
|---|---|
| `apps/` | `pdfcraft` (ứng dụng desktop, đóng gói thành `VietPDF.exe` / `VietPDF.app`), `pdfcraft-cli` (CLI và MCP server) |
| `crates/` | Các crate của workspace (render, engine, annot, forms, organize, ai, ui-egui…) |
| `vendor/craft-i18n/` | Catalog giao diện lấy từ storytold/craft-i18n (revision trong `UPSTREAM-REV`), gồm tiếng Việt |
| `openspec/` | Spec và các change OpenSpec của VietPDF; kết quả kiểm thử trong `test-report.md` của từng change |
| `packaging/macos/` | Đóng gói macOS (VietPDF.app, DMG, zip cho VietLauncher) |
| `docs/store/` | Ảnh cửa hàng VietLauncher |
| `docs/quy-trinh/` | Quy trình phát triển VietSoft (SDD với OpenSpec) |

## Build

Cần Rust stable (MSVC trên Windows) và thư mục font [storytold/craft-fonts](https://github.com/storytold/craft-fonts) (`CRAFT_FONTS_DIR`). Máy 16 GB RAM nên giới hạn số luồng biên dịch để tránh hết bộ nhớ:

```
cargo build -j 2 --release -p pdfcraft
cargo test -j 2 -p <crate>
```

`.cargo/config.toml` tự trỏ `CRAFT_I18N_DIR` vào `vendor/craft-i18n`, nên bản build có sẵn giao diện tiếng Việt.

- **Gói Windows cho VietLauncher:** dựng bằng `integrations/vietpdf/build.sh` trong repo V-Eco (f-ecosystem-software). Repo đó ghim commit VietPDF đã dùng.
- **Gói macOS:** chạy tay workflow **macOS** (Actions ▸ macOS ▸ Run workflow), hoặc chạy `packaging/macos/package.sh --arch aarch64` trên máy Mac.
- **Ảnh cửa hàng:** `VIETPDF_STORE_SHOTS=<thư mục> VIETPDF_SHOT_TEXT=<PDF tiếng Việt> VIETPDF_SHOT_ART=<PDF hình vẽ> cargo test -p pdfcraft-ui-egui --test it vietpdf_store_shots`.

## Quy trình

Mỗi thay đổi hành vi đi qua một change trong `openspec/changes/`. Xem `docs/quy-trinh/README.md`. Phiên bản OpenSpec: 2.x (`openspec --version`).

## Giấy phép

Mã nguồn: MIT OR Apache-2.0, theo upstream (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`). Không dùng tên và logo ArtCraft (`docs/brand/LICENSE-brand.txt`).
