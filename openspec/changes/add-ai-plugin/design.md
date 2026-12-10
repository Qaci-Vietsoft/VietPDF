# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (chỉ định hình kiến trúc Plug-in AI theo ADR-0012, chờ System Design chung của VietSoft chốt giao diện plug-in, crate HTTP/keyring và chính sách prompt/RAG).

## Bối cảnh (Context)

Upstream `pdfcraft` chưa có module AI (`parity/acrobat-features.toml` để `misc.ai-* = planned`), chỉ có sẵn lớp trích xuất chữ `pdfcraft-render::PageText` và cổng điều khiển MCP trong `pdfcraft-automation`. VietPDF cần dựng Plug-in AI tuân thủ ADR-0012 của bộ VietSoft.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Tách bạch hoàn toàn module AI (`pdfcraft-ai` dự kiến) để app đọc PDF lõi vẫn chạy offline 100% và không mang phụ thuộc mạng nếu người dùng không kích hoạt AI.
- Chia sẻ logic tìm kiếm từ khóa tiếng Việt không dấu (từ `add-viewing-search-vi`) để làm bước lọc/chấm điểm trang cục bộ (local retrieval) nhanh và tiết kiệm token.
- Chuẩn hóa đầu ra câu trả lời có thẻ trích dẫn trang (`[Trang N]`) liên kết trực tiếp với `DocView::go_to_page`.

**Không thuộc phạm vi:**
- Tự huấn luyện hoặc đóng gói trọng số LLM/embedding nặng hàng GB vào bộ cài VietPDF MVP.
- Tích hợp đăng nhập tài khoản Claude hoặc tài khoản đám mây trả phí của bên thứ ba.

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Kiến trúc Adapter đa nhà cung cấp (BYOK & Local)
- **Phương án sơ bộ:** Định nghĩa trait chung (ví dụ `AiProvider`) với các adapter chuẩn hóa cho OpenAI-compatible (`/v1/chat/completions`, dùng chung được cho OpenAI, LM Studio và nhiều gateway), Anthropic Messages API (`/v1/messages`), Gemini API và Ollama (`/api/chat`). Cấu hình lưu trong Preferences, còn API key lưu qua `keyring` của Windows Credential Manager.
- **Chờ system design chốt:** Có dùng chung thư viện/crate AI của toàn bộ VietSoft (chia sẻ với VietWord/VietCell) hay viết adapter riêng trong VietPDF.

### 2. Chiến lược RAG cục bộ trên máy trước (Local-first Retrieval)
- **Phương án sơ bộ:**
  - Đối với **Hỏi đáp (`ai-ask`)**: tách từ khóa truy vấn (bỏ stop-word tiếng Việt + gập dấu không dấu), chấm điểm BM25/TF-IDF nhẹ trên từng trang của `PageText`, lấy Top-$K$ trang (mặc định $K = 5$) kèm số trang 1-based ghép vào prompt có yêu cầu trích dẫn dạng `[Trang N]`.
  - Đối với **Tóm tắt (`ai-summary`)**: nếu tài liệu ngắn (≤ ngưỡng token), gửi theo lô; nếu dài, tóm tắt phân cấp theo từng chương/nhóm trang (dựa vào cây bookmark nếu có) rồi tổng hợp kèm chỉ số trang.
- **Chờ system design chốt:** Giới hạn token mặc định cho mỗi nhà cung cấp và tùy chọn gửi ảnh trang (vision) cho PDF scan trước khi có OCR ở Beta.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: PDF scan chưa có lớp chữ nên tìm kiếm từ khóa cục bộ không ra trang liên quan]** → **Giảm thiểu:** Kiểm tra tỷ lệ trang có chữ; nếu tài liệu toàn ảnh chưa có lớp text, thông báo rõ bằng tiếng Việt (và gợi ý tính năng OCR khi có ở Beta, hoặc cho người dùng tự chọn trang muốn hỏi).
- **[Rủi ro: Rò rỉ API key hoặc lộ tài liệu mật lên cloud ngoài ý muốn]** → **Giảm thiểu:** Chỉ lưu key ở kho bảo mật hệ điều hành (Windows Credential Manager, macOS Keychain); hiển thị rõ tên nhà cung cấp (Cloud vs. Local Ollama) và số trang sắp gửi trước khi gửi lần đầu trong phiên.
