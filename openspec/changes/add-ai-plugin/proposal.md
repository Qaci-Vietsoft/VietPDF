# Đề xuất: Plug-in AI tóm tắt và hỏi đáp có dẫn trang (`add-ai-plugin`)

## Vì sao (Why)

Định hướng chung của bộ phần mềm VietSoft là Agentic AI, giúp người dùng tóm tắt nhanh tài liệu dài và hỏi đáp chính xác nội dung PDF bằng tiếng Việt có trích dẫn số trang. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 34), `pdfcraft` đã có cổng MCP nhưng **chưa có tính năng AI Assistant (`misc.ai-provider`, `ai-summary`, `ai-ask` đều ở trạng thái `planned`)** — do đó đây là phần **làm mới (`M`)** hoàn toàn theo chuẩn ADR-0012 của VietSoft.

## Thay đổi chính (What Changes)

- **Bổ sung tầng cấu hình Plug-in AI theo ADR-0012**:
  - Hỗ trợ người dùng tự nhập API key (BYOK: Claude, OpenAI, Gemini…) lưu trong kho bảo mật cục bộ của hệ điều hành (Windows Credential Manager) hoặc cấu hình đầu cuối cục bộ (Ollama, LM Studio) chạy hoàn toàn offline.
  - **Không** có chức năng "Đăng nhập bằng Claude" (OAuth tài khoản Anthropic) và **không** tự động gửi dữ liệu tài liệu khi người dùng chưa yêu cầu.
- **Bổ sung trợ lý tóm tắt & hỏi đáp tiếng Việt có trích dẫn trang (RAG cục bộ)**:
  - Trích xuất và tìm kiếm trên máy trước (tái sử dụng chuẩn hóa không dấu tiếng Việt từ `pdfcraft-render`) để chọn ra tối đa các trang liên quan nhất, **chỉ gửi các trang liên quan** (thay vì toàn bộ file PDF) tới nhà cung cấp AI đã chọn.
  - Trả lời bằng tiếng Việt kèm liên kết số trang chính xác; bấm vào số trang trong câu trả lời sẽ cuộn ngay tới trang tương ứng trong khung xem.

### Lưu ý lệch với WBS của PM (chờ người duyệt quyết định)

- `VIETPDF_BRIEF.md` (mục 5) ghi nhận rõ: file `Vietsoft_WBS_Timeline` **chưa có Plug-in AI**, trong khi brief đặt Plug-in AI vào **MVP** theo ADR-0012 của VietSoft. Người duyệt cần xác nhận đưa Plug-in AI vào Wave 1/Wave 2 hay tách thành module plug-in độc lập để không làm chậm nhóm Xem/Chú thích/Lưu cơ bản.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `ai-provider-byok-local`: Cấu hình nhà cung cấp AI bằng API key tự cấp (BYOK) hoặc mô hình cục bộ (Ollama/LM Studio), lưu key an toàn và vận hành offline hoàn toàn khi dùng mô hình cục bộ.
- `ai-local-rag-qa`: Tìm kiếm lọc trang liên quan trên máy trước, tóm tắt tài liệu và hỏi đáp tiếng Việt có trích dẫn số trang tương tác được.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate / module dự kiến bổ sung** (chỉ thiết kế ở mức hợp đồng, chưa viết code):
  - Tạo crate hoặc module mới (ví dụ `pdfcraft-ai` / `crates/ai` theo ADR chung) tách rời khỏi nhân `pdfcraft-render` và `pdfcraft-engine` để giữ nguyên ranh giới offline cho app lõi.
  - `pdfcraft-ui-egui`: bảng bên phải Trợ lý AI (AI Assistant panel) và mục cài đặt nhà cung cấp AI trong Preferences.
- **Ràng buộc bảo mật & giấy phép**: API key lưu qua keyring hệ điều hành (không lưu plain text vào file cấu hình); thư viện HTTP/keyring dùng giấy phép nằm trong danh sách cho phép của F-Eco; tôn trọng quyền cấm trích xuất hoặc cảnh báo rõ với tài liệu bảo mật nội bộ.
