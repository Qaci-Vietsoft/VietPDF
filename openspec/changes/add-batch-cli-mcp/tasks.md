# Công việc triển khai (Tasks) — `add-batch-cli-mcp`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-batch-cli-mcp --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-23.1 · WBS 4.13 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Không đạt**; 7 scenario: 2 Đạt, 2 Đạt một phần, 2 Không đạt (lỗi OCR và cảnh báo trùng tên chưa có tiếng Việt, đã sửa sau báo cáo, chờ kiểm lại), 1 Chưa có test. Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/cli-batch-processing`, `specs/mcp-agent-bridge`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới (nén theo mục tiêu, thông báo tiếng Việt) chưa đạt; scenario đã có sẵn trong upstream (đệ quy, không ghi đè, OCR, MCP stdio, giới hạn thư mục) đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. Kiểm chứng và mở rộng xử lý hàng loạt (`batch`)

- [ ] 2.1 Chạy bộ test baseline của `pdfcraft-automation` (`batch_recurses_preserves_paths_continues_errors_and_never_replaces_outputs`, `creating_and_reducing_through_tools`) và `pdfcraft-cli`.
  Xác minh: chạy `cargo test -p pdfcraft-automation -p pdfcraft-cli` đạt 100% pass.
- [x] 2.2 Bổ sung nén theo dung lượng mục tiêu và tác vụ gộp vào `batch` (`crates/automation/src/batch.rs`, `apps/pdfcraft-cli/src/batch.rs`), thêm thông báo tóm tắt tiếng Việt; kèm unit test và test đường dẫn tiếng Việt trên Windows và macOS.
  Xác minh: test xử lý thư mục 5 tệp (4 hợp lệ + 1 hỏng) có tên tiếng Việt cho ra đúng 4 tệp ở đích, giữ nguyên tệp gốc, không ghi đè tệp trùng tên có sẵn và in tổng kết `4 thành công, 1 lỗi`.
  Kết quả (15/12/2026): `--max-mb`/`max_mb`, tổng kết tiếng Việt; test `batch_compresses_a_vietnamese_folder_to_a_size_and_sums_up_in_vietnamese` đạt, batch automation 19/19, CLI batch 13/13. Chưa thử trên macOS.
- [ ] 2.3 Kiểm chứng bước `ocr` của `batch` (tham số `dpi`, `language`, `skip_text_pages`) với engine OCR được phép đóng gói, Việt hóa thông báo lỗi thiếu dữ liệu ngôn ngữ; kèm test tích hợp.
  Xác minh: test OCR thư mục 3 tệp scan tên tiếng Việt tạo lớp chữ tìm kiếm được, bỏ qua trang đã có chữ khi bật `skip_text_pages`, và báo lỗi tiếng Việt khi thiếu dữ liệu ngôn ngữ mà không ghi tệp kết quả.

## 3. Kiểm chứng cổng MCP và phân quyền thư mục

- [ ] 3.1 Chạy test baseline MCP (`mcp_session_over_stdio`), kiểm chứng `text_find` qua MCP tìm được tiếng Việt không dấu, kiểm chứng cô lập `--automation-read-root` / `--automation-write-root` và gỡ tham chiếu `"ArtCraft Launcher"` trong UI Preferences.
  Xác minh: chạy `cargo test -p pdfcraft-automation --all-features` đạt 100% pass; phiên MCP từ chối truy cập tệp ngoài `read-root` (trả `isError: true`) và thoát mã `0` khi đóng `stdin`.

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-batch-cli-mcp`, commit riêng và ghi ngày archive vào sheet Tracking change.
