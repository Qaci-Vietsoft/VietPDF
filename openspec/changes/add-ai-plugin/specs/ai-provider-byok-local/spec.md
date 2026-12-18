# Spec Delta: ai-provider-byok-local

## Purpose

Cho phép người dùng dùng AI với VietPDF theo hai cách đã chốt (PIC, 17/12/2026): trợ lý AI trong app bằng API key cá nhân (BYOK: Claude, OpenAI, Gemini), và AI bên ngoài (Claude, Gemini, GPT) điều khiển VietPDF qua cổng MCP. Tuân thủ ADR-0012, khóa lưu trong kho bảo mật của hệ điều hành, không gọi mạng khi người dùng chưa hỏi. Mô hình chạy trên máy (Ollama, LM Studio) không thuộc phạm vi.

## ADDED Requirements

### Requirement: Trợ lý AI bằng API key cá nhân, không dùng OAuth hãng
Hệ thống SHALL cho phép chọn nhà cung cấp AI Claude, OpenAI hoặc Gemini và nhập API key do người dùng cấp, và MUST NOT cung cấp luồng đăng nhập OAuth tài khoản Claude, ChatGPT hay Gemini.

#### Scenario: Hỏi bằng API key của người dùng
- **GIVEN** một tài liệu PDF đang mở và người dùng đã chọn nhà cung cấp (Claude, OpenAI hoặc Gemini) và nhập API key
- **WHEN** người dùng đặt một câu hỏi và bấm Hỏi
- **THEN** hệ thống gửi yêu cầu theo đúng định dạng API của nhà cung cấp đó, kèm API key trong tiêu đề xác thực của nhà cung cấp, nhận câu trả lời và hiển thị kèm trích dẫn trang; khóa sai thì báo lỗi bằng tiếng Việt.

### Requirement: AI bên ngoài điều khiển VietPDF qua MCP
Hệ thống SHALL cung cấp máy chủ MCP qua stdio (`pdfcraft-cli mcp`) để ứng dụng AI bên ngoài (Claude, Gemini, GPT) mở tài liệu, tìm chữ và gọi công cụ của VietPDF, trong giới hạn thư mục người dùng cho phép.

#### Scenario: Ứng dụng AI bên ngoài kết nối và gọi công cụ
- **GIVEN** một ứng dụng AI bên ngoài khởi chạy `pdfcraft-cli mcp` qua stdio với thư mục được phép
- **WHEN** ứng dụng gửi `initialize`, liệt kê công cụ và gọi một công cụ trên tệp PDF trong thư mục đó
- **THEN** máy chủ trả danh sách công cụ và kết quả gọi công cụ đúng giao thức MCP, từ chối tệp ngoài thư mục được phép (`isError: true`) và thoát mã `0` khi đóng stdin.

### Requirement: API key lưu trong kho bảo mật và chỉ gửi dữ liệu khi người dùng thao tác
Hệ thống MUST lưu API key trong kho bảo mật của hệ điều hành (Windows Credential Manager, macOS Keychain), không ghi vào tệp cấu hình hay nhật ký, và chỉ gửi trích đoạn trang khi người dùng chủ động gửi lệnh tóm tắt hoặc hỏi đáp.

#### Scenario: API key không lộ trong tệp cấu hình và không tự ý gọi mạng
- **GIVEN** người dùng nhập một API key thử nghiệm trong trợ lý AI
- **WHEN** kiểm tra cài đặt được lưu ra đĩa và theo dõi yêu cầu mạng lúc mở một tệp PDF mà chưa bấm Tóm tắt hay Hỏi
- **THEN** API key không xuất hiện trong cài đặt được lưu và có `0` yêu cầu mạng gửi tới API AI.

### Requirement: Trợ lý AI bằng công cụ AI đã đăng nhập trên máy, không cần API key
Hệ thống SHALL cho phép chọn Claude Code, Codex hoặc Gemini CLI đã cài và đăng nhập trên máy người dùng làm nhà cung cấp, gửi câu hỏi qua stdin của tiến trình con chạy trong thư mục tạm rỗng với công cụ đọc tệp/chạy lệnh của AI bị tắt, và MUST NOT đọc, in hay lưu token đăng nhập của các công cụ đó (PIC bổ sung 18/12/2026).

#### Scenario: Hỏi bằng công cụ AI đã đăng nhập
- **GIVEN** một tài liệu PDF đang mở và người dùng chọn Claude Code, Codex hoặc Gemini CLI (hoặc bấm Thiết lập tự động) mà không nhập API key
- **WHEN** người dùng đặt một câu hỏi và bấm Hỏi
- **THEN** hệ thống chạy công cụ đó với câu hỏi và tối đa 5 trang liên quan qua stdin, đọc câu trả lời từ đầu ra của công cụ và hiển thị kèm trích dẫn trang; công cụ chưa cài thì báo lệnh cài, chưa đăng nhập thì báo lệnh đăng nhập, bằng tiếng Việt.

#### Scenario: Cài và đăng nhập công cụ AI từ trong app
- **GIVEN** hộp Cấu hình Trợ lý AI đang mở và một công cụ AI chưa cài hoặc chưa đăng nhập
- **WHEN** người dùng bấm Cài đặt hoặc Đăng nhập cạnh công cụ đó
- **THEN** hệ thống cài công cụ bằng npm (cài Node.js trước bằng winget nếu máy Windows chưa có), hoặc mở lệnh đăng nhập chính thức của công cụ để công cụ mở trình duyệt, rồi tự kiểm tra lại và hiện Đã đăng nhập; hệ thống MUST NOT tự hiện màn đăng nhập riêng hay đọc token của công cụ.
