# Trợ lý AI (VietPDF)

Hỏi đáp về tài liệu đang mở, trích dẫn số trang. Ba cách:

- **Trợ lý AI trong app** bằng khóa API của bạn (BYOK, ADR-0012): Gemini (mặc định), Claude hoặc OpenAI.
- **Trợ lý AI trong app, không cần khóa** (PIC bổ sung 18/12/2026): dùng Claude Code, Codex hoặc Gemini CLI
  đã đăng nhập trên máy, tính vào gói Claude / ChatGPT / Google của bạn. Bấm **Thiết lập tự động** để
  VietPDF tìm công cụ đã đăng nhập.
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

## Dùng tài khoản đã đăng nhập (không cần khóa)

1. Trong khung Trợ lý AI bấm **Tùy chọn khác** (hoặc nút cấu hình ở đầu khung). Hộp **Cấu hình Trợ lý AI**
   liệt kê Claude Code, Codex, Gemini CLI với trạng thái từng công cụ:

   | Trạng thái | Nút | VietPDF làm gì |
   |---|---|---|
   | Chưa cài | **Cài đặt** | Chạy ngầm `npm install -g` gói của công cụ. Máy chưa có Node.js thì cài Node.js LTS bằng `winget` trước (Windows hỏi quyền quản trị); trên macOS báo cài Node.js từ nodejs.org. Mất vài phút. |
   | Chưa đăng nhập | **Đăng nhập** | Mở cửa sổ chạy lệnh đăng nhập của công cụ (`claude auth login`, `codex login`, `gemini`); công cụ tự mở trình duyệt. VietPDF kiểm tra lại mỗi 3 giây (tối đa 5 phút) và đổi thành Đã đăng nhập. Gemini CLI: chọn *Login with Google* trong cửa sổ, đăng nhập, rồi gõ `/quit`. |
   | Đã đăng nhập / Đã cài | **Dùng** | Chọn công cụ đó. |

   Lệnh cài tay nếu cần: `npm install -g @anthropic-ai/claude-code`, `npm install -g @openai/codex`,
   `npm install -g @google/gemini-cli`.
2. Bấm **Kiểm tra kết nối** để gửi một câu hỏi thử, rồi **Lưu cấu hình** (**Hủy** để giữ cấu hình cũ).
   Hoặc bấm **Thiết lập tự động** trên khung chat: VietPDF chọn công cụ đầu tiên đã đăng nhập.
3. Hỏi như bình thường. Mỗi câu hỏi chậm hơn vài giây vì VietPDF phải khởi động công cụ.

Khóa API (Gemini, Claude, OpenAI) nằm trong mục **Tùy chọn khác: khóa API** của cùng hộp cấu hình.

Cách chạy: VietPDF chạy công cụ như tiến trình con ẩn, gửi câu hỏi qua stdin, trong một thư mục tạm
rỗng (công cụ không thấy tệp nào của bạn), tắt công cụ đọc tệp/chạy lệnh của AI, dừng sau 180 giây.
VietPDF không đọc hay lưu token đăng nhập của công cụ.

Lưu ý: việc dùng gói thuê bao cá nhân theo cách này phụ thuộc điều khoản của từng hãng; với tổ chức,
nên dùng khóa API.

## Khóa API và dữ liệu gửi đi

- Khóa đã hỏi thành công được giữ trong kho bảo mật của máy (Windows Credential Manager, macOS
  Keychain; mục "VietPDF AI"), không ghi vào tệp cài đặt, không in ra log. Mở app lần sau không phải
  nhập lại. **Quên khóa** xóa khóa khỏi kho.
- Không gửi gì khi mở app hay mở PDF; chỉ gửi khi bấm **Hỏi**.
- Gửi câu hỏi và **tối đa 5 trang** liên quan nhất, chọn ngay trên máy bằng cách so từ khóa
  (không phân biệt dấu: `thue kho` tìm được `thuê kho`). Mỗi trang tối đa 6.000 ký tự.

## Ngoài phạm vi

- Mô hình chạy trên máy (Ollama, LM Studio), AI qua tài khoản VietSoft: bỏ theo phạm vi chốt 17/12/2026.
- Antigravity (không có chế độ dòng lệnh): nối qua MCP (`pdfcraft-cli mcp`).
- Hỏi tài liệu scan chưa có lớp chữ (OCR trước); bản web giữ khóa trong bộ nhớ phiên.

## Cho lập trình viên

- Crate `crates/ai` (`pdfcraft-ai`): `relevant_pages`, `build_request`, `parse_reply`,
  `citations`, `ask`, `Keys` (kho khóa: `Keys::system()` ở app desktop, bộ nhớ trong test), `cli`
  (tìm, kiểm tra đăng nhập và chạy Claude Code / Codex / Gemini CLI, đọc kết quả). Test
  dùng máy chủ giả ở `127.0.0.1`, không dùng khóa thật: `cargo test -p pdfcraft-ai`
  (`-- --ignored system_key` thử kho khóa thật của máy).
- Khung chat và cửa sổ cấu hình: `crates/ui-egui/src/workflows/ai_assistant.rs`, lệnh
  `tools.ai_assistant`; test `cargo test -p pdfcraft-ui-egui --test it ai_assistant`.
