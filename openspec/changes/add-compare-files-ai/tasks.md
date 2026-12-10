# Công việc triển khai (Tasks) — `add-compare-files-ai`

> **Cổng G1:** chỉ apply sau khi proposal và delta spec được duyệt và `openspec validate add-compare-files-ai --strict` đạt.
> Test theo scenario do agent kiểm thử viết ở phiên riêng (`docs/quy-trinh/mau/agent-kiem-thu.md`). Agent viết code không sửa, không xóa, không tắt các test đó.
> VS-FEAT-01: PDF-20.1.

## 1. Test theo scenario (agent kiểm thử, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử viết test tự động cho mọi `#### Scenario:` trong `specs/pdf-compare-vi`, `specs/ai-contract-diff`; tên test nhắc tên scenario.
  Xác minh: scenario phần làm mới chưa đạt; scenario đã có sẵn trong upstream đạt ngay và được ghi chú trong `test-report.md`. PIC đã đọc test.

## 2. So sánh

- [ ] 2.1 Chuẩn hóa NFC trong so sánh chữ của `pdfcraft-compare`; kèm unit test.
  Xác minh: unit test NFC/NFD giống nhau và đổi `30`→`45` đạt.

## 3. AI tóm tắt

- [ ] 3.1 Gửi đoạn khác biệt qua plug-in AI, hiển thị tóm tắt có số trang và nhãn "do AI tạo"; kèm test với AI giả lập.
  Xác minh: test xác nhận payload chỉ chứa đoạn khác nhau.

## 4. Hồi quy và nghiệm thu change

- [ ] 4.1 Chạy toàn bộ bộ test (hồi quy) trên Windows và macOS, `cargo clippy`, `cargo deny check licenses` và `openspec validate --all --strict`.
  Xác minh: tất cả lệnh đạt, không phát sinh lỗi hay cảnh báo mới; mọi test theo scenario ở mục 1 đạt.
- [ ] 4.2 Chạy verify của OpenSpec, xử lý hết mục CRITICAL; nhắc PIC chạy agent kiểm thử trên bản build của nhánh để lập `test-report.md`, người duyệt chéo duyệt báo cáo.
  Xác minh: verify không còn CRITICAL; `test-report.md` có bằng chứng cho từng scenario; PIC ghi sheet Kiểm thử, Daily và Tracking change.

## Workflow follow-up

- Sau khi PR merge: chạy `/openspec-archive-change add-compare-files-ai`, commit riêng và ghi ngày archive vào sheet Tracking change.
