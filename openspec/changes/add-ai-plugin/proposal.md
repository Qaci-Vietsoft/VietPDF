# Đề xuất: Plug-in AI tóm tắt và hỏi đáp có dẫn trang (`add-ai-plugin`)

## Vì sao (Why)

Định hướng chung của bộ phần mềm VietSoft là Agentic AI, giúp người dùng tóm tắt nhanh tài liệu dài và hỏi đáp chính xác nội dung PDF bằng tiếng Việt có trích dẫn số trang. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 34), `pdfcraft` đã có cổng MCP nhưng **chưa có tính năng AI Assistant (`misc.ai-provider`, `ai-summary`, `ai-ask` đều ở trạng thái `planned`)** — do đó đây là phần **làm mới (`M`)** hoàn toàn theo chuẩn ADR-0012 của VietSoft.

## Thay đổi chính (What Changes)

- **Bổ sung tầng cấu hình Plug-in AI theo ADR-0012**:
  - Phạm vi PIC chốt 17/12/2026: người dùng tự nhập API key (BYOK: Claude, OpenAI, Gemini), giữ trong kho bảo mật của hệ điều hành (Windows Credential Manager, macOS Keychain), không ghi vào tệp cấu hình; và AI bên ngoài (Claude, Gemini, GPT) điều khiển VietPDF qua cổng MCP (`pdfcraft-cli mcp`). Mô hình chạy trên máy (Ollama, LM Studio) không thuộc phạm vi.
  - **Không** có chức năng "Đăng nhập bằng Claude" (OAuth tài khoản Anthropic) và **không** tự động gửi dữ liệu tài liệu khi người dùng chưa yêu cầu.
- **Bổ sung trợ lý tóm tắt & hỏi đáp tiếng Việt có trích dẫn trang (RAG cục bộ)**:
  - Trích xuất và tìm kiếm trên máy trước (tái sử dụng chuẩn hóa không dấu tiếng Việt từ `pdfcraft-render`) để chọn ra tối đa các trang liên quan nhất, **chỉ gửi các trang liên quan** (thay vì toàn bộ file PDF) tới nhà cung cấp AI đã chọn.
  - Trả lời bằng tiếng Việt kèm liên kết số trang chính xác; bấm vào số trang trong câu trả lời sẽ cuộn ngay tới trang tương ứng trong khung xem.

- **Cho agent bên ngoài điều khiển qua cổng MCP**: Plug-in AI nối với VietPDF qua cổng MCP của upstream (theo PDF-24.1); phần cổng MCP đặc tả ở `add-batch-cli-mcp`.

### Không làm (Out of scope)

- Đăng nhập bằng tài khoản hãng AI (OAuth), theo ADR-0012.
- AI nêu điều khoản thay đổi giữa hai bản hợp đồng (thuộc Compare Files, PDF-20.1, đợt GA).
- Hỏi đáp trên PDF scan chưa có lớp chữ (cần OCR tiếng Việt, PDF-15.1, đợt Beta); MVP chỉ cảnh báo.

### Điểm cần người duyệt chốt

- Dùng thư viện AI dùng chung `vs-ai-client` của VietSoft hay adapter riêng; cách gửi dữ liệu qua Shield AI trước khi gọi AI đám mây.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: AI Assistant.
- Dòng VS-FEAT-01: PDF-24.1 (Tóm tắt, hỏi đáp có dẫn trang; tìm trên máy trước rồi chỉ gửi trang liên quan; nối qua cổng MCP · M · MVP · Must).
- Nhóm việc WBS: 4.14 AI Assistant (2 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: ADR-0012 (Plug-in AI: BYOK, mô hình trên máy, không OAuth hãng).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `ai-provider-byok-local`: Trợ lý AI bằng API key tự cấp (BYOK: Claude, OpenAI, Gemini), khóa giữ trong kho bảo mật của hệ điều hành; AI bên ngoài điều khiển VietPDF qua MCP.
- `ai-local-rag-qa`: Tìm kiếm lọc trang liên quan trên máy trước, tóm tắt tài liệu và hỏi đáp tiếng Việt có trích dẫn số trang tương tác được.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate / module dự kiến bổ sung** (chỉ thiết kế ở mức hợp đồng, chưa viết code):
  - Tạo crate hoặc module mới (ví dụ `pdfcraft-ai` / `crates/ai` theo ADR chung) tách rời khỏi nhân `pdfcraft-render` và `pdfcraft-engine` để giữ nguyên ranh giới offline cho app lõi.
  - `pdfcraft-ui-egui`: bảng bên phải Trợ lý AI (AI Assistant panel) và mục cài đặt nhà cung cấp AI trong Preferences.
- **Ràng buộc bảo mật & giấy phép**: API key lưu qua keyring hệ điều hành (không ghi vào tệp cấu hình hay nhật ký); thư viện HTTP/keyring dùng giấy phép nằm trong danh sách cho phép của F-Eco; tôn trọng quyền cấm trích xuất hoặc cảnh báo rõ với tài liệu bảo mật nội bộ.
