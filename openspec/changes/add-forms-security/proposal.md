# Đề xuất: Điền form tiếng Việt, bảo mật mật khẩu và chặn JavaScript/XFA (`add-forms-security`)

## Vì sao (Why)

Hồ sơ, biểu mẫu hành chính và tài liệu nội bộ tại Việt Nam thường dùng AcroForm, cần đặt mật khẩu bảo vệ và tiềm ẩn rủi ro nếu tự động chạy JavaScript hoặc XFA nhúng sẵn khi mở tệp lạ. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 18, 23, 35):
1. `crates/forms/src/appearance.rs` hiện ghi rõ mọi ký tự trường form không nằm trong WinAnsi của Helvetica (tức phần lớn chữ Việt có dấu) bị vẽ thành **`?`** kèm `/NeedAppearances`.
2. `pdfcraft-crypt` đã hỗ trợ RC4/AES-256 và chuẩn hóa SASLprep nhưng chưa có kiểm chứng riêng cho mật khẩu tiếng Việt có dấu (NFC/NFD).
3. `pdfcraft-js` (sandbox `boa`) và `pdfcraft-xfa` đã có công tắc `js_off`, nhưng **đang mặc định bật JavaScript (`js_off = false`)** — trái với yêu cầu an toàn MVP trong `VIETPDF_BRIEF.md`.

## Thay đổi chính (What Changes)

- **Điền AcroForm với font tiếng Việt có dấu**: hỗ trợ điền mọi loại trường (ô chữ một/nhiều dòng/comb, checkbox, radio, dropdown, listbox) và hiển thị trường chữ ký; nhúng font tiếng Việt có dấu vào appearance stream của trường form thay cho `?`. *(Chữ ký hình ảnh/initials có sẵn một phần trong upstream; trong brief được xếp mục tiêu Beta nên giữ nguyên sẵn có nhưng không mở rộng ký số ở change này.)*
- **Bảo mật mật khẩu và phân quyền (`Protect`)**: mở tệp mã hóa RC4 40-bit đến AES-256, đặt mật khẩu mở (User) và mật khẩu chủ sở hữu (Owner), phân quyền in/sao chép, giữ nguyên mã hóa khi lưu bản chỉnh sửa và chuẩn hóa kiểm chứng mật khẩu tiếng Việt (NFC/NFD tương thích SASLprep).
- **Chặn mặc định JavaScript và XFA ở MVP**: đổi mặc định hệ thống sang tắt JavaScript (`js_off = true`) ngay từ phiên mới và không dựng/chạy XFA động ở MVP; hiển thị thông báo cảnh báo tiếng Việt rõ ràng khi người dùng mở tệp PDF có chứa JavaScript hoặc XFA.

### Lưu ý lệch với WBS của PM (chờ người duyệt quyết định)

- `VIETPDF_BRIEF.md` (mục 5) lưu ý sự lệch rõ với `Vietsoft_WBS_Timeline`: WBS xếp **Ký số** là `Must / Wave 1` (22/01/2027), còn **Form và Mật khẩu** là `Should / Wave 2` (26/02/2027). Ngược lại, brief đang đặt điền form, mật khẩu và chặn JS ở **MVP**, còn ký số ở **Beta**. Người duyệt cần quyết định giữ theo MVP của brief hay ưu tiên kéo ký số lên song hành Wave 1 trước khi chốt System Design.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `acroform-filling-vi`: Điền các loại trường AcroForm và sinh appearance stream nhúng font tiếng Việt có dấu chính xác, không thay bằng `?`.
- `pdf-protection-crypto`: Mở tệp mã hóa, thiết lập mật khẩu mở/chủ sở hữu (hỗ trợ tiếng Việt NFC/NFD), phân quyền in/sao chép và giữ mã hóa AES-256 khi lưu.
- `javascript-xfa-guard`: Tắt mặc định thực thi JavaScript và XFA ở MVP, đồng thời cảnh báo bằng tiếng Việt khi tài liệu có chứa script hoặc XFA.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate upstream dự kiến ảnh hưởng** (chỉ khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-forms`: `crates/forms/src/appearance.rs` (thay thế fallback `?` cho chữ Việt ngoài WinAnsi bằng font nhúng tiếng Việt dùng chung với `pdfcraft-annot`).
  - `pdfcraft-crypt`: kiểm chứng SASLprep / NFC-NFD cho mật khẩu tiếng Việt ở `pdfcraft-cos` / `pdfcraft-crypt`.
  - `pdfcraft-engine` & `pdfcraft-ui-egui`: `crates/engine/src/session.rs` (`js_off` mặc định `true`), `crates/engine/src/open.rs`, `crates/ui-egui/src/app/prefs.rs` và thanh thông báo cảnh báo JS/XFA.
