# Spec Delta: mcp-agent-bridge

## Purpose

Cung cấp cổng giao tiếp chuẩn Model Context Protocol (MCP) qua stdio JSON-RPC 2.0 để các AI agent được phép có thể đọc, tìm kiếm và thao tác PDF an toàn trong phạm vi thư mục được cấp quyền.

## ADDED Requirements

### Requirement: Khởi chạy máy chủ MCP qua stdio không mở cổng mạng
Hệ thống SHALL cung cấp lệnh chạy máy chủ MCP (`mcp`) giao tiếp hoàn toàn qua `stdin`/`stdout` theo chuẩn JSON-RPC 2.0 (chế độ opt-in khi agent khởi chạy), không tự mở cổng mạng lắng nghe trái phép và tự thoát sạch khi `stdin` đóng.

#### Scenario: Phiên MCP liệt kê công cụ và thực hiện tìm kiếm văn bản
- **GIVEN** agent khởi chạy tiến trình con `vietpdf-cli mcp` với thư mục đọc được cấp phép chứa tệp `Tài liệu.pdf`
- **WHEN** agent gửi tuần tự các thông điệp JSON-RPC `initialize`, `tools/list`, `doc_open` và `text_find`
- **THEN** máy chủ phản hồi đúng chuẩn JSON-RPC 2.0 trong ≤ 1.000 ms, thực thi thành công `doc_open` và `text_find` (bao gồm tìm không dấu tiếng Việt) và thoát với mã `0` khi `stdin` đóng.

### Requirement: Kiểm soát chặt phạm vi thư mục đọc ghi của MCP agent
Hệ thống MUST cô lập quyền truy cập tệp của agent theo tham số thư mục đọc (`--automation-read-root`) và thư mục ghi (`--automation-write-root`), từ chối mọi thao tác đọc hoặc ghi nằm ngoài cây thư mục cho phép (bao gồm symlink trỏ ra ngoài).

#### Scenario: Từ chối truy cập tệp ngoài thư mục được cấp phép
- **GIVEN** máy chủ MCP được khởi chạy với `--automation-read-root` chỉ trỏ tới thư mục `D:\ChoPhep`
- **WHEN** agent gọi `doc_open` với đường dẫn `D:\BiMat\NoiBo.pdf` hoặc đường dẫn có `..\` thoát ra ngoài `D:\ChoPhep`
- **THEN** máy chủ từ chối mở tệp, trả về kết quả lỗi MCP (`isError: true`) và không rò rỉ bất kỳ byte nội dung nào của tệp ngoài vùng cho phép.
