# Đề xuất: Che thông tin cá nhân với gợi ý CCCD, số điện thoại, số tài khoản (`add-redact-pii-vi`)

## Vì sao (Why)

Văn bản gửi ra ngoài thường phải che số CCCD, số điện thoại, số tài khoản theo Nghị định 13/2023/NĐ-CP về bảo vệ dữ liệu cá nhân. Upstream có che thật (xóa nội dung bên dưới), che theo mẫu/regex và làm sạch (`protect.apply-redactions`, `redact-patterns`, `redact-regex`, `sanitize`, shipped), nhưng chưa có mẫu cho dữ liệu Việt Nam (`redact-pattern-locales` planned).

## Thay đổi chính (What Changes)

- **Gợi ý che** số CCCD (12 chữ số), số điện thoại Việt Nam (`0…`, `+84…`), số tài khoản ngân hàng (có từ khóa ngữ cảnh) bằng bộ phát hiện chạy trên máy (PII Shield).
- **Người dùng duyệt từng gợi ý** trước khi áp dụng.
- **Áp dụng che thật** và làm sạch metadata, nội dung ẩn.

### Không làm (Out of scope)

- Gửi tài liệu lên dịch vụ đám mây để phát hiện thông tin.

### Điểm cần người duyệt chốt

- Dùng khối Shield AI dùng chung của VietSoft hay bộ quy tắc riêng trong VietPDF.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Redact.
- Dòng VS-FEAT-01: PDF-14.1 (Redact, Sanitize; gợi ý che bằng PII Shield · C+V · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `redaction-pii-vi`: Gợi ý che thông tin cá nhân Việt Nam trên máy, người dùng duyệt rồi áp dụng che thật.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-redact` (mẫu theo locale `vi`), `pdfcraft-ui-egui` (bảng duyệt gợi ý).
