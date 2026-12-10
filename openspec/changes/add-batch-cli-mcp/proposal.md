# Đề xuất: Xử lý hàng loạt, CLI và cổng MCP cho agent (`add-batch-cli-mcp`)

## Vì sao (Why)

Người dùng nâng cao, văn phòng hành chính và các AI agent (như Claude Desktop, Cursor, hoặc tác vụ nội bộ của VietSoft) cần tự động hóa thao tác trên nhiều tệp PDF cùng lúc (gộp, nén hàng loạt cả thư mục) hoặc điều khiển VietPDF không qua giao diện đồ họa. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 33), `pdfcraft-automation` và `apps/pdfcraft-cli` đã có sẵn CLI (`info`, `render`, `text`, `edit`, `combine`, `extract`, `split`, `batch`, `run`) và MCP server qua stdio, nhưng cần bổ sung gộp/nén mục tiêu hàng loạt theo thư mục, xử lý ổn định đường dẫn tiếng Việt trên Windows và Việt hóa thông báo trả về cho người dùng cuối mà không làm gãy schema máy đọc.

## Thay đổi chính (What Changes)

- **Hoàn thiện CLI và xử lý hàng loạt cho cả thư mục (`pdfcraft-cli` / `pdfcraft-automation`)**:
  - Hỗ trợ xử lý đệ quy cả thư mục đầu vào (gộp theo thư mục/danh sách, nén hàng loạt theo cấu hình hoặc dung lượng mục tiêu, và OCR hàng loạt tạo lớp chữ ẩn bằng engine OCR sẵn có của upstream — bước `ocr` trong `batch`).
  - Bảo đảm đọc/ghi ổn định đường dẫn và tên tệp tiếng Việt trên Windows và macOS, giữ nguyên cấu trúc thư mục con đầu ra, không bao giờ ghi đè tệp gốc hoặc tệp đích đang tồn tại khi chạy batch, và tiếp tục xử lý các tệp khác kèm báo cáo tổng kết tiếng Việt khi có tệp hỏng.
- **Chuẩn hóa cổng MCP cho agent (`pdfcraft-cli mcp`)**:
  - Cung cấp máy chủ MCP qua stdio JSON-RPC 2.0 (chế độ opt-in, không tự mở cổng mạng), giới hạn phạm vi đọc/ghi theo thư mục được cấp phép (`--automation-read-root` / `--automation-write-root`), giữ nguyên command id và JSON Schema tiếng Anh cho agent nhưng Việt hóa nhãn mô tả/thông báo hiển thị tới người dùng Việt Nam khi kết nối cửa sổ UI.

### Không làm (Out of scope)

- Gói dữ liệu OCR tiếng Việt (`vie`), đóng gói chạy offline và đo độ chính xác trên văn bản Việt (PDF-15.1, đợt Beta). Ở MVP, bước OCR hàng loạt dùng engine và ngôn ngữ đang có trong upstream; khi gói `vie` có ở Beta thì `batch` dùng được ngay qua tham số ngôn ngữ.

### Điểm cần người duyệt chốt

- Giấy phép model OCR mặc định của upstream (`ocrs`, CC-BY-SA-4.0) khi đóng gói phát hành qua Viet Dragon AI; nếu không được phép thì bước OCR dùng engine Tesseract tùy chọn.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Action Wizard.
- Dòng VS-FEAT-01: PDF-23.1 (Xử lý hàng loạt cho cả thư mục: gộp, nén, OCR; Việt hóa thông báo; CLI, MCP server · C+V · MVP · Must).
- Nhóm việc WBS: 4.13 Action Wizard (1 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: không có.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `cli-batch-processing`: Thực thi tác vụ CLI và xử lý hàng loạt cả thư mục (gộp, nén, OCR, chuyển đổi) hỗ trợ đường dẫn tiếng Việt, an toàn dữ liệu và xuất báo cáo kết quả.
- `mcp-agent-bridge`: Cung cấp cổng MCP (stdio JSON-RPC 2.0) cho phép agent bên ngoài đọc, tìm và thao tác tài liệu có kiểm soát phạm vi thư mục đọc/ghi.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate / app upstream liên quan** (chỉ khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-automation`: `crates/automation/src/batch.rs`, `mcp.rs`, `tools.rs`, `file_access.rs`.
  - `apps/pdfcraft-cli`: `apps/pdfcraft-cli/src/main.rs`, `batch.rs`, `agents.rs`, `run.rs`.
  - `pdfcraft-ui-egui`: thông báo UI khi agent kết nối qua control channel (`dialogs/preferences.rs` — thay chuỗi nhắc "ArtCraft Launcher" thành VietPDF / F-Launcher).
