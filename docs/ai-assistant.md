# Trợ lý AI (VietPDF)

Hỏi đáp về tài liệu đang mở, trích dẫn số trang. Phạm vi PIC chốt 17/12/2026, hai cách:

- **Trợ lý AI trong app** bằng khóa API của bạn (BYOK, ADR-0012): Gemini (mặc định), Claude hoặc OpenAI.
- **AI bên ngoài** (Claude, Gemini, GPT) điều khiển VietPDF qua cổng MCP: `pdfcraft-cli mcp`
  (stdio, giới hạn thư mục được phép).

## Cách dùng

1. Mở tài liệu PDF (cần có lớp chữ; bản scan thì nhận dạng chữ OCR trước).
2. Bấm **Hỏi AI** trên thanh điều hướng trái (hoặc Ctrl+K, gõ `tro ly`): khung chat mở bên phải,
   cạnh trang PDF. Bấm lại **Hỏi AI** để đóng.
3. Lần đầu bấm **Nhập khóa** (hoặc **Thay đổi** dưới ô hỏi): chọn dịch vụ, dán khóa API, để trống
   **Mô hình** để dùng mô hình mặc định (`gemini-2.5-flash`, `claude-sonnet-5-5`, `gpt-5-mini`).
4. Gõ câu hỏi hoặc bấm gợi ý **Tóm tắt tài liệu** / **Liệt kê số liệu chính**, bấm **Hỏi**. Câu trả
   lời ghi trang nguồn; bấm chip **Trang N** để tới trang đó, **Sao chép** để chép câu trả lời. Câu
   trả lời luôn kèm nhãn "Nội dung do AI tạo".

Lấy khóa: Gemini tại aistudio.google.com, Claude tại console.anthropic.com, OpenAI tại
platform.openai.com.

## Khóa API và dữ liệu gửi đi

- Khóa đã hỏi thành công được giữ trong kho bảo mật của máy (Windows Credential Manager, macOS
  Keychain; mục "VietPDF AI"), không ghi vào tệp cài đặt, không in ra log. Mở app lần sau không phải
  nhập lại. **Quên khóa** xóa khóa khỏi kho.
- Không gửi gì khi mở app hay mở PDF; chỉ gửi khi bấm **Hỏi**.
- Gửi câu hỏi và **tối đa 5 trang** liên quan nhất, chọn ngay trên máy bằng cách so từ khóa
  (không phân biệt dấu: `thue kho` tìm được `thuê kho`). Mỗi trang tối đa 6.000 ký tự.

## Ngoài phạm vi

- Mô hình chạy trên máy (Ollama, LM Studio), AI qua tài khoản VietSoft: bỏ theo phạm vi chốt 17/12/2026.
- Hỏi tài liệu scan chưa có lớp chữ (OCR trước); bản web giữ khóa trong bộ nhớ phiên.

## Cho lập trình viên

- Crate `crates/ai` (`pdfcraft-ai`): `relevant_pages`, `build_request`, `parse_reply`,
  `citations`, `ask`, `Keys` (kho khóa: `Keys::system()` ở app desktop, bộ nhớ trong test). Test
  dùng máy chủ giả ở `127.0.0.1`, không dùng khóa thật: `cargo test -p pdfcraft-ai`
  (`-- --ignored system_key` thử kho khóa thật của máy).
- Khung chat và cửa sổ cấu hình: `crates/ui-egui/src/workflows/ai_assistant.rs`, lệnh
  `tools.ai_assistant`; test `cargo test -p pdfcraft-ui-egui --test it ai_assistant`.
