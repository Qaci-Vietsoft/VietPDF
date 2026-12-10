# Đề xuất: Điền form tiếng Việt, bảo mật mật khẩu và chặn JavaScript/XFA (`add-forms-security`)

## Vì sao (Why)

Hồ sơ, biểu mẫu hành chính và tài liệu nội bộ tại Việt Nam thường dùng AcroForm, cần đặt mật khẩu bảo vệ và tiềm ẩn rủi ro nếu tự động chạy JavaScript hoặc XFA nhúng sẵn khi mở tệp lạ. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 18, 23, 35):
1. `crates/forms/src/appearance.rs` hiện ghi rõ mọi ký tự trường form không nằm trong WinAnsi của Helvetica (tức phần lớn chữ Việt có dấu) bị vẽ thành **`?`** kèm `/NeedAppearances`.
2. `pdfcraft-crypt` đã hỗ trợ RC4/AES-256 và chuẩn hóa SASLprep nhưng chưa có kiểm chứng riêng cho mật khẩu tiếng Việt có dấu (NFC/NFD).
3. `pdfcraft-js` (sandbox `boa`) và `pdfcraft-xfa` đã có công tắc `js_off`, nhưng **đang mặc định bật JavaScript (`js_off = false`)** — trái với yêu cầu an toàn MVP trong `VIETPDF_BRIEF.md`.

## Thay đổi chính (What Changes)

- **Điền AcroForm với font tiếng Việt có dấu**: hỗ trợ điền mọi loại trường (ô chữ một/nhiều dòng/comb, checkbox, radio, dropdown, listbox) và hiển thị trường chữ ký; nhúng font tiếng Việt có dấu vào appearance stream của trường form thay cho `?`.
- **Chữ ký hình ảnh và initials (Fill & Sign)**: người dùng tạo chữ ký hoặc chữ viết tắt từ ảnh, nét vẽ tay hoặc gõ tên tiếng Việt có dấu, đặt lên trang, di chuyển, đổi cỡ, xóa và lưu vào PDF. Upstream đã có nền (`PCCustomSignature`, `PCCustomInitials` trong `pdfcraft-annot`); change này đặc tả và kiểm chứng cho người dùng Việt. Đây là chữ ký hình ảnh, không phải ký số.
- **Bảo mật mật khẩu và phân quyền (`Protect`)**: mở tệp mã hóa RC4 40-bit đến AES-256, đặt mật khẩu mở (User) và mật khẩu chủ sở hữu (Owner), phân quyền in/sao chép, giữ nguyên mã hóa khi lưu bản chỉnh sửa và chuẩn hóa kiểm chứng mật khẩu tiếng Việt (NFC/NFD tương thích SASLprep).
- **Chặn mặc định JavaScript và XFA ở MVP**: đổi mặc định hệ thống sang tắt JavaScript (`js_off = true`) ngay từ phiên mới và không dựng/chạy XFA động ở MVP; hiển thị thông báo cảnh báo tiếng Việt rõ ràng khi người dùng mở tệp PDF có chứa JavaScript hoặc XFA.

### Không làm (Out of scope)

- Ký số bằng chứng thư, USB token PKCS#11, ký từ xa, xác minh chữ ký (PDF-11.1, đợt Beta).
- Tạo trường form mới (PDF-09.1, đợt GA).
- Chạy JavaScript có hỏi trong môi trường cách ly (phần sau của PDF-25.1, đợt GA).
- Che thông tin (Redact) và gợi ý che bằng PII Shield (PDF-14.1, đợt Beta).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Fill & Sign, Protect, Bảo mật.
- Dòng VS-FEAT-01: PDF-08.1 (Điền form, chữ ký hình ảnh, initials; giá trị tiếng Việt bằng font có dấu nhúng · C+V · MVP · Must), PDF-13.1 (Mật khẩu mở, quyền in/sao chép, mã hóa · C · MVP · Must), PDF-25.1 (Không chạy JavaScript và XFA, báo người dùng · M · MVP · Must).
- Nhóm việc WBS: 4.8 Fill & Sign (1), 4.10 Protect (0,25), 4.15 Bảo mật (2 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: không có. Dùng chung giải pháp nhúng font tiếng Việt với `add-annotations`.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `acroform-filling-vi`: Điền các loại trường AcroForm và sinh appearance stream nhúng font tiếng Việt có dấu chính xác, không thay bằng `?`.
- `image-signature-initials`: Tạo, đặt, chỉnh và lưu chữ ký hình ảnh và initials trên trang PDF.
- `pdf-protection-crypto`: Mở tệp mã hóa, thiết lập mật khẩu mở/chủ sở hữu (hỗ trợ tiếng Việt NFC/NFD), phân quyền in/sao chép và giữ mã hóa AES-256 khi lưu.
- `javascript-xfa-guard`: Tắt mặc định thực thi JavaScript và XFA ở MVP, đồng thời cảnh báo bằng tiếng Việt khi tài liệu có chứa script hoặc XFA.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate upstream dự kiến ảnh hưởng** (chỉ khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-forms`: `crates/forms/src/appearance.rs` (thay thế fallback `?` cho chữ Việt ngoài WinAnsi bằng font nhúng tiếng Việt dùng chung với `pdfcraft-annot`).
  - `pdfcraft-crypt`: kiểm chứng SASLprep / NFC-NFD cho mật khẩu tiếng Việt ở `pdfcraft-cos` / `pdfcraft-crypt`.
  - `pdfcraft-engine` & `pdfcraft-ui-egui`: `crates/engine/src/session.rs` (`js_off` mặc định `true`), `crates/engine/src/open.rs`, `crates/ui-egui/src/app/prefs.rs` và thanh thông báo cảnh báo JS/XFA.
