# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (chờ ADR dùng chung font tiếng Việt với `add-annotations` và quyết định WBS về thứ tự form/mật khẩu/ký số).

## Bối cảnh (Context)

`pdfcraft-forms`, `pdfcraft-crypt`, `pdfcraft-js` và `pdfcraft-xfa` đã có sẵn phần lớn logic xử lý nhưng chưa phù hợp trực tiếp cho người dùng Việt Nam ở 3 điểm (`docs/upstream-audit.md` dòng 18, 23, 35): thiếu nhúng font tiếng Việt trong `forms/src/appearance.rs`, chưa kiểm chứng mật khẩu tiếng Việt NFD/NFC qua SASLprep, và mặc định đang bật JavaScript (`js_off: bool` mặc định `false`).

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Dùng chung giải pháp nhúng font tiếng Việt (`pdfcraft-fonts`) từ change `add-annotations` cho `crates/forms/src/appearance.rs`.
- Kiểm chứng mật khẩu tiếng Việt với chuẩn hóa NFC/SASLprep theo ISO 32000-2 (AES-256).
- Tái sử dụng chữ ký hình ảnh và initials sẵn có của upstream (`CustomStamp` tên `Signature`/`Initials`, `/Name /PCCustomSignature`, `/PCCustomInitials` trong `crates/annot/src/create.rs`, `lookup.rs`); chữ ký gõ tên dùng bộ nhúng font tiếng Việt dùng chung để không mất dấu.
- Đảo mặc định `js_off = true`, không dựng XFA động ở MVP và bổ sung cờ phát hiện + thanh thông báo trên `ui-egui`.

**Không thuộc phạm vi:**
- Tạo trường form mới (`Prepare Form` tuy có sẵn một phần trong upstream nhưng VS-FEAT-01 xếp GA).
- Ký số bằng chứng thư (PDF-11.1, Beta).
- Chạy JavaScript có hỏi trong sandbox ở MVP (dành cho GA).

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Vẽ chữ tiếng Việt trong AcroForm (`appearance.rs`)
- **Phương án sơ bộ:** Khi trường form dùng Helvetica (hoặc `/DA` font không chứa hết ký tự người dùng nhập), thay vì vẽ `?` như upstream hiện tại, gọi bộ nhúng subset font tiếng Việt dùng chung trong `pdfcraft-fonts`, ghi font resource vào `/AcroForm /DR` (hoặc appearance XObject `/Resources`) và đặt appearance stream `/AP /N` hoàn chỉnh kèm `/NeedAppearances false` (hoặc phù hợp chuẩn Acrobat).
- **Chờ system design chốt:** Cách đặt tên font trong `/DR` tránh xung đột với font sẵn có của biểu mẫu gốc và chính sách `/NeedAppearances`.

### 2. Chặn JS & XFA mặc định ở MVP
- **Phương án sơ bộ:** Khởi tạo `Session::default()` với `js_off: true` (hoặc cấu hình `AppPreferences` mặc định tắt JS ở MVP), đồng thời kiểm tra trong `crates/engine/src/open.rs` để chặn dựng XFA động và trả về cờ `has_javascript` / `has_xfa` cho `ui-egui` hiển thị banner cảnh báo tiếng Việt.
- **Chờ system design chốt:** Có ẩn hoàn toàn checkbox "Enable Acrobat JavaScript" trong Preferences ở bản MVP hay để khóa (disabled) kèm chú thích "Chế độ an toàn MVP".

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Tệp PDF có chữ ký số hoặc biểu mẫu khóa /DR không cho chỉnh sửa cấu trúc form]** → **Giảm thiểu:** Tôn trọng cờ tài liệu đã ký (`doc.is_signed()`) và thông báo rõ nếu form bị khóa bởi chữ ký.
- **[Rủi ro: Mật khẩu tiếng Việt gõ bằng bộ gõ khác nhau (NFC vs NFD) không mở chéo nhau được]** → **Giảm thiểu:** Kiểm chứng luồng `SASLprep` trong `pdfcraft-crypt` (vốn theo NFKC) bằng test đối xứng NFC và NFD cho cả User/Owner password.
