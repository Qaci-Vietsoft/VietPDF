# Công việc triển khai (Tasks) — `add-ai-plugin`

> **Lưu ý:** Chỉ triển khai sau khi tài liệu **system design** (đặc biệt ADR-0012 dùng chung cho VietSoft) được duyệt.

## 1. Tầng cấu hình nhà cung cấp AI (BYOK & Local)

- [ ] 1.1 Tạo module/crate `pdfcraft-ai` (hoặc tích hợp crate AI dùng chung của VietSoft theo system design) hỗ trợ cấu hình BYOK (Claude, OpenAI, Gemini) và Local (Ollama, LM Studio), không chứa luồng OAuth hãng AI.
  Xác minh: chạy unit test kiểm tra cấu hình và chuyển đổi payload request/response mock cho cả 4 loại adapter đạt 100% pass.
- [ ] 1.2 Tích hợp lưu trữ API key bằng kho bảo mật hệ điều hành (Windows Credential Manager) và bảo đảm khởi chạy app / mở PDF không tự ý gọi mạng tới AI.
  Xác minh: chạy test kiểm tra tệp cấu hình lưu trên đĩa không chứa chuỗi API key dạng rõ và số request mạng phát sinh khi mở PDF là `0`.

## 2. Bộ lọc trang cục bộ (Local RAG) và trích dẫn số trang

- [ ] 2.1 Triển khai bộ chấm điểm/lọc trang cục bộ (hỗ trợ gập dấu tiếng Việt từ `pdfcraft-render`) giới hạn mặc định `≤ 5` trang liên quan cho mỗi câu hỏi, kèm phân tích thẻ trích dẫn `[Trang N]` từ phản hồi AI.
  Xác minh: chạy unit test trên tài liệu mẫu 100 trang (chỉ trang 18 và 42 chứa từ khóa) xác nhận payload gửi đi chỉ gồm trang 18 và 42 (`≤ 5` trang) và parser trích xuất đúng số trang `[Trang 18]`.
- [ ] 2.2 Kết nối bảng giao diện Trợ lý AI trong `pdfcraft-ui-egui` (nhập câu hỏi, nút Tóm tắt, trạng thái offline với Ollama, bấm trích dẫn nhảy trang) và cảnh báo khi tài liệu scan chưa có lớp chữ.
  Xác minh: chạy integration test (với mock HTTP local server giả lập Ollama ở `127.0.0.1`) xác nhận trả lời tiếng Việt và bấm vào thẻ `[Trang 18]` đưa khung nhìn tới trang 18 trong ≤ 200 ms.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để cập nhật `openspec/specs/`.
