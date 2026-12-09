# Spec Delta: ai-provider-byok-local

## Purpose

Cho phép người dùng kết nối trợ lý AI trong VietPDF bằng API key cá nhân (BYOK) hoặc mô hình chạy trực tiếp trên máy (Ollama, LM Studio) tuân thủ ADR-0012, bảo mật khóa và chạy được offline với mô hình cục bộ.

## ADDED Requirements

### Requirement: Hỗ trợ cấu hình BYOK và mô hình cục bộ, không dùng OAuth hãng
Hệ thống SHALL cho phép chọn nhà cung cấp AI thuộc nhóm BYOK (Claude, OpenAI, Gemini qua API key do người dùng nhập) hoặc nhóm cục bộ (Ollama, LM Studio qua địa chỉ máy chủ cục bộ), và MUST NOT cung cấp luồng đăng nhập OAuth tài khoản Claude hay các hãng AI.

#### Scenario: Kết nối mô hình cục bộ Ollama ở chế độ offline
- **GIVEN** máy tính đang ngắt kết nối Internet và có dịch vụ Ollama chạy ở `http://127.0.0.1:11434`
- **WHEN** người dùng chọn nhà cung cấp `Ollama`, chọn tên mô hình cục bộ và đặt một câu hỏi trên tài liệu PDF đang mở
- **THEN** hệ thống gửi yêu cầu tới địa chỉ cục bộ `127.0.0.1:11434` thành công, nhận câu trả lời và phát sinh `0` kết nối ra mạng Internet.

### Requirement: Lưu trữ API key an toàn và chỉ gửi dữ liệu khi người dùng thao tác
Hệ thống MUST lưu API key trong kho bảo mật của hệ điều hành (không ghi dạng văn bản rõ vào tệp cấu hình) và chỉ gửi trích đoạn trang khi người dùng chủ động gửi lệnh tóm tắt hoặc hỏi đáp.

#### Scenario: API key không lộ trong tệp cấu hình và không tự ý gọi mạng
- **GIVEN** người dùng nhập một API key thử nghiệm và lưu cài đặt nhà cung cấp AI
- **WHEN** kiểm tra tệp cấu hình Preferences trên đĩa và theo dõi lưu lượng mạng lúc mở một tệp PDF mới mà chưa bấm Tóm tắt/Hỏi
- **THEN** API key không xuất hiện dưới dạng văn bản rõ trong tệp cấu hình và có `0` yêu cầu mạng gửi tới API AI.
