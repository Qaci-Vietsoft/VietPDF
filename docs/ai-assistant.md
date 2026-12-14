# Trợ lý AI (VietPDF)

Hỏi đáp về tài liệu đang mở bằng Claude, OpenAI hoặc Gemini, với **khóa API của chính bạn**
(ADR-0012, BYOK). VietPDF không có tài khoản AI riêng và không tính phí AI.

## Cách dùng

1. Mở tài liệu PDF (cần có lớp chữ; bản scan thì nhận dạng chữ OCR trước).
2. Mở **Trợ lý AI…** từ bảng lệnh (tìm "Trợ lý AI").
3. Chọn dịch vụ, dán khóa API, để trống **Mô hình** để dùng mô hình mặc định
   (`claude-sonnet-5-5`, `gpt-5-mini`, `gemini-2.5-flash`) hoặc gõ tên mô hình khác.
4. Gõ câu hỏi, bấm **Hỏi**. Câu trả lời ghi trang nguồn dạng `[Trang N]`; bấm nút **Trang N**
   để tới trang đó. Câu trả lời luôn kèm nhãn "Nội dung do AI tạo".

Lấy khóa: Claude tại console.anthropic.com, OpenAI tại platform.openai.com, Gemini tại
aistudio.google.com.

## Dữ liệu gửi đi

- Không gửi gì khi mở app hay mở PDF; chỉ gửi khi bấm **Hỏi**.
- Gửi câu hỏi và **tối đa 5 trang** liên quan nhất, chọn ngay trên máy bằng cách so từ khóa
  (không phân biệt dấu: `thue kho` tìm được `thuê kho`). Mỗi trang tối đa 6.000 ký tự.
- Khóa API chỉ giữ trong bộ nhớ của phiên làm việc, không ghi vào tệp cài đặt, không in ra log.
  Đóng app là phải dán lại.

## Chưa làm

- Lưu khóa trong kho bảo mật của hệ điều hành (Windows Credential Manager, macOS Keychain).
- Mô hình chạy trên máy (Ollama, LM Studio); nút Tóm tắt riêng; hỏi tài liệu scan chưa có chữ.
- Chưa có trên bản web.

## Cho lập trình viên

- Crate `crates/ai` (`pdfcraft-ai`): `relevant_pages`, `build_request`, `parse_reply`,
  `citations`, `ask`. Test dùng máy chủ giả ở `127.0.0.1`, không dùng khóa thật:
  `cargo test -p pdfcraft-ai`.
- Cửa sổ: `crates/ui-egui/src/workflows/ai_assistant.rs`, lệnh `tools.ai_assistant`;
  test `cargo test -p pdfcraft-ui-egui --test it ai_assistant`.
