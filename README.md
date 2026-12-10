# VietPDF

Trình xem và chỉnh sửa PDF tiếng Việt thuộc bộ VietSoft (Viet Dragon AI 2027), chạy trên Windows và macOS, dữ liệu ở lại trên máy.

VietPDF dựa trên [storytold/pdfcraft](https://github.com/storytold/pdfcraft) (MIT OR Apache-2.0), commit `bc6ae04`. README gốc của upstream: [docs/upstream/pdfcraft-README.md](docs/upstream/pdfcraft-README.md). Kết quả khảo sát upstream: [docs/upstream-audit.md](docs/upstream-audit.md).

## Cấu trúc

| Thư mục | Nội dung |
|---|---|
| `apps/` | `pdfcraft` (ứng dụng desktop), `pdfcraft-cli` (CLI và MCP server) |
| `crates/` | Các crate của workspace (render, engine, annot, forms, organize, ui-egui…) |
| `vendor/craft-i18n/` | Catalog giao diện lấy từ storytold/craft-i18n (revision trong `UPSTREAM-REV`), gồm tiếng Việt |
| `openspec/` | Spec và các change OpenSpec của VietPDF |
| `docs/quy-trinh/` | Quy trình phát triển VietSoft (SDD với OpenSpec) |

## Build

Cần Rust stable (MSVC trên Windows). Máy 16 GB RAM nên giới hạn số luồng biên dịch để tránh hết bộ nhớ:

```
cargo build -j 2 -p pdfcraft
cargo test -j 2 -p <crate>
```

`.cargo/config.toml` tự trỏ `CRAFT_I18N_DIR` vào `vendor/craft-i18n`, nên bản build có sẵn giao diện tiếng Việt.

## Quy trình

Mỗi thay đổi hành vi đi qua một change trong `openspec/changes/`. Xem `docs/quy-trinh/README.md`. Phiên bản OpenSpec: 2.x (`openspec --version`).

## Giấy phép

Mã nguồn: MIT OR Apache-2.0, theo upstream (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`). Không dùng tên và logo ArtCraft (`docs/brand/LICENSE-brand.txt`).
