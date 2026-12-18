# Công việc triển khai (Tasks) — `add-ai-plugin`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-ai-plugin --strict` đạt. `design.md` phải tuân theo ADR-0012 và chốt việc dùng `vs-ai-client` / Shield AI trước task 2.1.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-24.1 · WBS 4.14 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Không đạt**; 4 scenario: 2 Đạt, 1 Đạt một phần, 1 Không đạt (scenario Ollama; PIC chốt bỏ Ollama ngày 17/12/2026, spec đã sửa: còn BYOK và MCP, cần kiểm lại theo spec mới). Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/ai-provider-byok-local`, `specs/ai-local-rag-qa`; dùng máy chủ mock tại `127.0.0.1` thay cho nhà cung cấp AI thật, không dùng khóa API thật.
  Xác minh: toàn bộ test mới chưa đạt (tính năng làm mới hoàn toàn). PIC đã đọc test.

## 2. Tầng cấu hình nhà cung cấp AI (BYOK) và MCP

- [x] 2.1 Tạo module/crate `pdfcraft-ai` (hoặc tích hợp `vs-ai-client` của VietSoft theo `design.md`) hỗ trợ cấu hình BYOK (Claude, OpenAI, Gemini), không chứa luồng OAuth hãng AI; kèm unit test. (Phạm vi chốt 17/12/2026: bỏ Ollama, LM Studio.)
  Xác minh: unit test cấu hình và chuyển đổi payload request/response mock cho cả 3 nhà cung cấp đạt 100% pass.
  Kết quả (15/12/2026): crate `crates/ai` (Claude, OpenAI, Gemini; BYOK, chưa có Ollama/LM Studio theo phạm vi PIC chốt). `cargo test -p pdfcraft-ai` 9/9 với máy chủ giả 127.0.0.1.
- [x] 2.2 Lưu API key bằng kho bảo mật hệ điều hành (Windows Credential Manager, macOS Keychain) và bảo đảm khởi chạy app / mở PDF không tự ý gọi mạng tới AI; kèm test.
  Xác minh: tệp cấu hình trên đĩa không chứa chuỗi API key dạng rõ và số request mạng phát sinh khi mở PDF là `0`.
  Kết quả (17/12/2026): khóa hỏi thành công được lưu qua `keyring` (mục "VietPDF AI"), có Quên khóa. `cargo test -p pdfcraft-ui-egui --test it ai_assistant` 10/10 (gồm `a_key_that_worked_is_kept_and_can_be_forgotten`: khóa không có trong `settings_snapshot`; `nothing_is_sent_without_a_key_and_the_key_is_not_saved`); `cargo test -p pdfcraft-ai` 11 đạt, 1 bỏ qua (`system_key_store_round_trip` chạy tay với kho thật).
- [x] 2.3 AI bên ngoài (Claude, Gemini, GPT) điều khiển VietPDF qua MCP stdio (`pdfcraft-cli mcp`), có giới hạn thư mục; kèm test.
  Xác minh: phiên MCP qua stdio liệt kê và gọi được công cụ, từ chối tệp ngoài thư mục được phép, thoát mã `0` khi đóng stdin.
  Kết quả (17/12/2026): `cargo test -p pdfcraft-automation --test it mcp_session_over_stdio` 1/1; giới hạn thư mục kiểm ở add-batch-cli-mcp (test-report.md).
- [x] 2.4 Nhà cung cấp không cần API key: Claude Code, Codex, Gemini CLI đã đăng nhập trên máy (tìm công cụ, kiểm tra đăng nhập, chạy tiến trình con qua stdin trong thư mục tạm rỗng, đọc kết quả, báo lỗi tiếng Việt), nút Thiết lập tự động; kèm test. (PIC bổ sung 18/12/2026.)
  Xác minh: test đọc kết quả của cả 3 công cụ (gồm lỗi chưa đăng nhập, mô hình bị từ chối), chạy công cụ giả qua tiến trình con nhận câu hỏi qua stdin, báo lệnh cài khi thiếu công cụ.
  Kết quả (18/12/2026): `cargo test -p pdfcraft-ai` (`an_ai_tool_needs_no_key_and_gets_one_text_with_the_instructions_and_pages`, `each_ai_tool_answer_is_read_from_its_own_output`, `a_signed_in_ai_tool_is_run_with_the_question_on_stdin`, `a_missing_ai_tool_says_how_to_install_it`).
- [x] 2.5 Refine UI AI theo giao diện AI của VietSlide (màu VietPDF): hộp Cấu hình Trợ lý AI xếp tài khoản AI trước với trạng thái và nút Cài đặt / Đăng nhập / Dùng, khóa API trong Tùy chọn khác, Kiểm tra kết nối, Hủy / Lưu cấu hình; Cài đặt tự cài công cụ bằng npm và Node.js bằng winget khi thiếu; Đăng nhập mở lệnh đăng nhập của công cụ rồi tự nhận khi xong; thẻ Kết nối AI một chạm / AI đã kết nối trong khung chat. (PIC bổ sung 18/12/2026.)
  Xác minh: test giao diện mở cấu hình từ khung chat, Lưu giữ khóa, Dùng chọn tài khoản đã đăng nhập, Hủy trả lại cấu hình cũ.
  Kết quả (18/12/2026): `cargo test -p pdfcraft-ui-egui --test it ai_assistant::` (`other_options_in_the_ai_chat_opens_the_settings_and_save_keeps_them`, `use_picks_a_signed_in_ai_account_and_cancel_puts_the_settings_back`).

## 3. Bộ lọc trang cục bộ (Local RAG) và trích dẫn số trang

- [x] 3.1 Triển khai bộ chấm điểm/lọc trang cục bộ (dùng gập dấu tiếng Việt từ `pdfcraft-render`) giới hạn mặc định `≤ 5` trang liên quan cho mỗi câu hỏi, kèm phân tích thẻ trích dẫn `[Trang N]`; kèm unit test.
  Xác minh: unit test trên tài liệu mẫu 100 trang (chỉ trang 18 và 42 chứa từ khóa) xác nhận payload chỉ gồm trang 18 và 42 và parser trích đúng `[Trang 18]`.
  Kết quả (15/12/2026): `relevant_pages` (≤ 5 trang, gập dấu), `citations`; test 100 trang chỉ gửi trang 18 và 42 đạt.
- [x] 3.2 Kết nối bảng Trợ lý AI trong `pdfcraft-ui-egui` (nhập câu hỏi, nút Tóm tắt, bấm trích dẫn nhảy trang, cảnh báo tài liệu scan chưa có lớp chữ); câu trả lời gắn nhãn "do AI tạo"; kèm test tích hợp.
  Xác minh: test với máy chủ giả ở `127.0.0.1` trả lời tiếng Việt và bấm `[Trang 18]` đưa khung nhìn tới trang 18 trong ≤ 200 ms.
  Kết quả (16/12/2026): cửa sổ Trợ lý AI (`tools.ai_assistant`), nhãn "Nội dung do AI tạo", nút Trang N; test `ai_assistant` 2/2 đạt (bấm Trang 18 tới trang trong ≤ 200 ms). Bổ sung 17/12/2026: Trợ lý AI dạng chat bên phải có nút Tóm tắt tài liệu và Liệt kê số liệu chính (`the_ai_chat_panel_asks_a_suggestion_and_keeps_the_answer`).

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-ai-plugin`, commit riêng và ghi ngày archive vào sheet Tracking change.
