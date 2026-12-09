# Công việc triển khai (Tasks) — `add-batch-cli-mcp`

> **Lưu ý:** Chỉ triển khai sau khi tài liệu **system design** (gồm tên binary CLI trong gói F-Eco và cấu hình công tắc MCP) được duyệt.

## 1. Kiểm chứng và mở rộng xử lý hàng loạt (`batch`)

- [ ] 1.1 Chạy bộ test baseline của `pdfcraft-automation` (`batch_recurses_preserves_paths_continues_errors_and_never_replaces_outputs`, `creating_and_reducing_through_tools`) và `pdfcraft-cli`.
  Xác minh: chạy `cargo test -p pdfcraft-automation -p pdfcraft-cli` đạt 100% pass.
- [ ] 1.2 Bổ sung hỗ trợ nén theo dung lượng mục tiêu và tác vụ gộp vào `batch` (`crates/automation/src/batch.rs` và `apps/pdfcraft-cli/src/batch.rs`), thêm thông báo tóm tắt tiếng Việt và test đường dẫn tiếng Việt trên Windows.
  Xác minh: chạy test mới xử lý thư mục 5 tệp (4 hợp lệ + 1 hỏng) có tên tiếng Việt cho ra đúng 4 tệp ở đích, giữ nguyên tệp gốc, không ghi đè tệp trùng tên có sẵn và in tổng kết `4 thành công, 1 lỗi`.

## 2. Kiểm chứng cổng MCP và phân quyền thư mục

- [ ] 2.1 Chạy test baseline MCP (`mcp_session_over_stdio`), kiểm chứng `text_find` qua MCP tìm được tiếng Việt không dấu, kiểm chứng cô lập `--automation-read-root` / `--automation-write-root` và gỡ tham chiếu `"ArtCraft Launcher"` trong UI Preferences.
  Xác minh: chạy `cargo test -p pdfcraft-automation --all-features` đạt 100% pass; phiên MCP từ chối truy cập tệp ngoài `read-root` (trả `isError: true`) và thoát mã `0` khi đóng `stdin`.

## Workflow follow-up

- Sau khi triển khai và chạy `/openspec-verify-change`, chạy `/openspec-archive-change` để cập nhật `openspec/specs/`.
