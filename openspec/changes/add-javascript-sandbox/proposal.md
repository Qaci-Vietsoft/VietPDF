# Đề xuất: Chạy JavaScript trong PDF khi người dùng cho phép, trong môi trường cách ly (`add-javascript-sandbox`)

## Vì sao (Why)

MVP tắt hẳn JavaScript để an toàn. Một số biểu mẫu cần JavaScript để tính tổng, kiểm tra dữ liệu. Upstream có sandbox `boa` không truy cập máy (`js_off`, `the_sandbox_has_no_host_access`).

## Thay đổi chính (What Changes)

- **Hỏi người dùng** khi tệp có JavaScript: chạy một lần, luôn chạy cho tệp này, hoặc không chạy.
- **Chạy trong sandbox** không truy cập tệp, mạng, clipboard của máy.
- **Nhớ tệp tin cậy** theo dấu vân tay nội dung; tệp bị sửa thì hỏi lại.

### Không làm (Out of scope)

- XFA động (vẫn không chạy).
- JavaScript truy cập mạng hoặc tệp.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Bảo mật.
- Dòng VS-FEAT-01: PDF-25.1 (Chạy JavaScript có hỏi, trong môi trường cách ly · M · GA).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `javascript-sandbox-prompt`: Hỏi trước khi chạy JavaScript, chạy trong sandbox, nhớ tệp tin cậy theo nội dung.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-js` (sandbox `boa`), `pdfcraft-engine` (`js_off` theo từng tệp), `pdfcraft-ui-egui` (hộp thoại hỏi).
