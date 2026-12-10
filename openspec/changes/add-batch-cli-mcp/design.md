# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (chờ chốt tên binary CLI chính thức `vietpdf-cli`, cấu trúc gói trong `f-app.toml` và công tắc phân quyền MCP của F-Launcher).

## Bối cảnh (Context)

`pdfcraft-automation` và `apps/pdfcraft-cli` đã triển khai sẵn bộ tool JSON Schema, runner `batch.rs` (hỗ trợ `convert`, `ocr`, `optimize`, chống ghi đè, giữ cây thư mục) và máy chủ `mcp.rs` qua stdio (`docs/upstream-audit.md` dòng 33).

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Tái sử dụng kiến trúc headless của `pdfcraft-automation` và `pdfcraft-cli` để giữ một nguồn chân lý (single tool table) cho cả CLI `run`, `batch` và MCP server.
- Bổ sung bước gộp (`combine`) và nén theo mục tiêu dung lượng (`target_bytes` từ `add-compress-create-export`) vào pipeline `batch`.
- Kiểm chứng và Việt hóa bước `ocr` sẵn có của `batch` (`crates/automation/src/batch.rs`, tham số `dpi`, `language`, `skip_text_pages`), dùng engine OCR mà bản phát hành được phép đóng gói.
- Thay thế mọi tham chiếu `"ArtCraft Launcher"` trong hướng dẫn MCP/UI Preferences bằng tên F-Launcher / VietPDF.

**Không thuộc phạm vi:**
- Gói dữ liệu OCR tiếng Việt `vie` và đo độ chính xác trên văn bản Việt (chờ change Beta `add-ocr-vi`, PDF-15.1).
- Cung cấp MCP qua HTTP/WebSocket từ xa (chỉ dùng stdio cục bộ ở MVP để đảm bảo an toàn offline).

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Mở rộng pipeline `batch`
- **Phương án sơ bộ:** Mở rộng `Recipe` trong `crates/automation/src/batch.rs` để hỗ trợ thêm tham số `target_bytes` cho bước `optimize` và chế độ gộp theo thư mục con / danh sách tệp, giữ nguyên các giới hạn an toàn (`MAX_ENTRIES`, `MAX_INPUT`, `write_atomic` không ghi đè đích).
- **Chờ system design chốt:** Tên binary đóng gói trong `f-app.toml` (`vietpdf-cli.exe` trên Windows, `vietpdf-cli` trong gói `.app` trên macOS) và định dạng báo cáo batch (JSON + tóm tắt tiếng Việt trên stdout/UI).

### 2. Ranh giới điều khiển cửa sổ UI qua MCP
- **Phương án sơ bộ:** Giữ cơ chế opt-in qua cờ/Preferences và tôn trọng `--automation-read-root` / `--automation-write-root` (dựa trên `AutomationRoots` sẵn có), thay chuỗi nhắc `"ArtCraft Launcher › Settings › AI agents"` bằng thiết lập cục bộ của VietPDF / F-Launcher.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Đường dẫn Windows có dấu tiếng Việt hoặc ký tự đặc biệt khi truyền qua đối số CLI / JSON-RPC]** → **Giảm thiểu:** Dùng UTF-8 chuẩn hóa qua `PathBuf`/`OsString` trên Windows, xử lý tên tệp dạng NFD trên macOS, và bổ sung test batch/MCP với tên thư mục và tệp tiếng Việt trên cả hai hệ điều hành.
- **[Rủi ro: Tên tiếng Việt cho lỗi CLI làm gãy script tự động hóa]** → **Giảm thiểu:** Giữ nguyên mã lỗi/tên trường JSON Schema cho chế độ `--report` và MCP, chỉ Việt hóa phần thông báo tóm tắt hiển thị cho người dùng (`human-readable`).
