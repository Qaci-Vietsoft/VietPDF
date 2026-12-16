# Công việc triển khai (Tasks) — `add-page-organization`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-page-organization --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-03.1, PDF-10.1, PDF-17.1, PDF-18.1 · WBS 4.4, 4.9, 4.11, 4.12 · Mốc M1 18/12/2026.

> Kiểm thử 17/12/2026 (agent kiểm thử phiên riêng, commit `393497d`, Windows 11): **Đạt có điều kiện**; 10 scenario: 1 Đạt, 8 Đạt một phần, 1 Chưa có test; test đơn vị pdfcraft-automation không biên dịch (đã sửa sau báo cáo). Chi tiết và lệnh chạy lại: `test-report.md`. Mục 1.1 chưa tick: agent kiểm thử đối chiếu test có sẵn, chưa viết test trước khi cài đặt. Chưa thử macOS; cần người duyệt chéo chạy lại.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/page-organization`, `specs/layers-attachments-properties`, `specs/printing-and-safe-save`; tên test nhắc tên scenario.
  Xác minh: phần lớn scenario đã có sẵn trong upstream nên đạt ngay, được ghi chú trong `test-report.md`; scenario chưa đạt được liệt kê làm việc cần sửa. PIC đã đọc test.

## 2. Kiểm chứng Organize Pages, Gộp và Tách

- [ ] 2.1 Chạy bộ test của `pdfcraft-organize` (`replace_pages_swaps_content_but_keeps_annotations`, `rotate_repeated_indices_accumulate_from_the_current_page_value`, `combine`, `split`) và bổ sung test tích hợp gộp bookmark đa cấp + tên tệp tiếng Việt trên Windows và macOS.
  Xác minh: chạy `cargo test -p pdfcraft-organize` đạt 100% pass, gộp 3 PDF giữ đủ cây bookmark lồng nhau và tách 10 trang mỗi 3 trang cho 4 tệp (3, 3, 3, 1).
- [ ] 2.2 Kiểm chứng Undo/Redo và giao diện lưới trang (`ui-egui` organize / combine workflows) với đường dẫn tiếng Việt.
  Xác minh: chạy `cargo test -p pdfcraft-ui-egui --test it` cho các test organize/combine đạt pass và Undo khôi phục nguyên trạng trang đã thay.

## 3. Kiểm chứng Layers, File đính kèm và Thuộc tính tài liệu

- [ ] 3.1 Kiểm chứng bật/tắt layer (`layer_override_hides_content`), thêm/lưu/xóa tệp đính kèm tên tiếng Việt và lưu thuộc tính tài liệu có dấu; bổ sung unit test cho phần còn thiếu.
  Xác minh: chạy `cargo test -p pdfcraft-render -p pdfcraft-organize` và kiểm tra SHA-256 tệp đính kèm trích xuất khớp 100% tệp gốc.

## 4. Kiểm chứng In và Lưu an toàn / Khôi phục

- [ ] 4.1 Kiểm chứng hộp thoại in trên Windows (`ui-egui/tests/it/print.rs::paper_choice_survives_cancel_and_settings_restore`) và in thử tài liệu có tiếng Việt ra `Microsoft Print to PDF` (Windows) và lưu thành PDF từ hộp thoại in (macOS).
  Xác minh: test `paper_choice_survives_cancel_and_settings_restore` pass và bản PDF in ra trên cả hai hệ điều hành hiển thị đúng dấu tiếng Việt.
- [ ] 4.2 Kiểm chứng `save_bytes`, `check_save`, atomic save và crash recovery (`ui-egui/tests/it/recovery.rs::a_crashed_session_is_offered_and_recovered_unsaved`), đồng thời kiểm tra thư mục autosave tương thích `FECO_APP_DATA_DIR` trên Windows và macOS.
  Xác minh: test `recovery` pass, giả lập lỗi ghi giữa chừng không làm hỏng tệp gốc 2 MB, và tắt đột ngột khôi phục đầy đủ chỉnh sửa khi mở lại.

## 5. Hồi quy và nghiệm thu change

- [ ] 5.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 5.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-page-organization`, commit riêng và ghi ngày archive vào sheet Tracking change.
