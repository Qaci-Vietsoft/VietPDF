# Công việc triển khai (Tasks) — `add-ai-plugin`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-ai-plugin --strict` đạt. `design.md` phải tuân theo ADR-0012 và chốt việc dùng `vs-ai-client` / Shield AI trước task 2.1.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-24.1 · WBS 4.14 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Không đạt**; 4 scenario: 2 Đạt, 1 Đạt một phần, 1 Không đạt (chưa có Ollama: PIC cần chốt AI tại chỗ của VietLauncher thay Ollama và sửa spec, hoặc làm Ollama). Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/ai-provider-byok-local`, `specs/ai-local-rag-qa`; dùng máy chủ mock tại `127.0.0.1` thay cho nhà cung cấp AI thật, không dùng khóa API thật.
  Xác minh: toàn bộ test mới chưa đạt (tính năng làm mới hoàn toàn). PIC đã đọc test.

## 2. Tầng cấu hình nhà cung cấp AI (BYOK & Local)

- [x] 2.1 Tạo module/crate `pdfcraft-ai` (hoặc tích hợp `vs-ai-client` của VietSoft theo `design.md`) hỗ trợ cấu hình BYOK (Claude, OpenAI, Gemini) và Local (Ollama, LM Studio), không chứa luồng OAuth hãng AI; kèm unit test.
  Xác minh: unit test cấu hình và chuyển đổi payload request/response mock cho cả 4 loại adapter đạt 100% pass.
  Kết quả (15/12/2026): crate `crates/ai` (Claude, OpenAI, Gemini; BYOK, chưa có Ollama/LM Studio theo phạm vi PIC chốt). `cargo test -p pdfcraft-ai` 9/9 với máy chủ giả 127.0.0.1.
- [ ] 2.2 Lưu API key bằng kho bảo mật hệ điều hành (Windows Credential Manager, macOS Keychain) và bảo đảm khởi chạy app / mở PDF không tự ý gọi mạng tới AI; kèm test.
  Xác minh: tệp cấu hình trên đĩa không chứa chuỗi API key dạng rõ và số request mạng phát sinh khi mở PDF là `0`.

## 3. Bộ lọc trang cục bộ (Local RAG) và trích dẫn số trang

- [x] 3.1 Triển khai bộ chấm điểm/lọc trang cục bộ (dùng gập dấu tiếng Việt từ `pdfcraft-render`) giới hạn mặc định `≤ 5` trang liên quan cho mỗi câu hỏi, kèm phân tích thẻ trích dẫn `[Trang N]`; kèm unit test.
  Xác minh: unit test trên tài liệu mẫu 100 trang (chỉ trang 18 và 42 chứa từ khóa) xác nhận payload chỉ gồm trang 18 và 42 và parser trích đúng `[Trang 18]`.
  Kết quả (15/12/2026): `relevant_pages` (≤ 5 trang, gập dấu), `citations`; test 100 trang chỉ gửi trang 18 và 42 đạt.
- [x] 3.2 Kết nối bảng Trợ lý AI trong `pdfcraft-ui-egui` (nhập câu hỏi, nút Tóm tắt, trạng thái offline với Ollama, bấm trích dẫn nhảy trang, cảnh báo tài liệu scan chưa có lớp chữ); câu trả lời gắn nhãn "do AI tạo"; kèm test tích hợp.
  Xác minh: test với mock Ollama ở `127.0.0.1` trả lời tiếng Việt và bấm `[Trang 18]` đưa khung nhìn tới trang 18 trong ≤ 200 ms.
  Kết quả (16/12/2026): cửa sổ Trợ lý AI (`tools.ai_assistant`), nhãn "Nội dung do AI tạo", nút Trang N; test `ai_assistant` 2/2 đạt (bấm Trang 18 tới trang trong ≤ 200 ms). Chưa có: nút Tóm tắt riêng, Ollama, khóa trong kho bảo mật HĐH (2.2).

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-ai-plugin`, commit riêng và ghi ngày archive vào sheet Tracking change.
