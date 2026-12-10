# Đề xuất: Kiểm tra trợ năng với báo cáo tiếng Việt (`add-accessibility-check-vi`)

## Vì sao (Why)

Cơ quan nhà nước cần tài liệu đọc được bằng trình đọc màn hình. Upstream đã có Accessibility Checker (`a11y.checker`, shipped) nhưng báo cáo tiếng Anh và chưa kiểm ngôn ngữ tài liệu tiếng Việt.

## Thay đổi chính (What Changes)

- **Chạy kiểm tra trợ năng** và hiển thị báo cáo bằng tiếng Việt, mỗi lỗi kèm cách sửa.
- **Kiểm và đặt ngôn ngữ tài liệu** là `vi` để trình đọc màn hình dùng giọng Việt.

### Không làm (Out of scope)

- Tự gắn thẻ cấu trúc (change GA `add-autotag`).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Accessibility.
- Dòng VS-FEAT-01: PDF-22.1 (Accessibility Checker · C · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `accessibility-check-vi`: Kiểm tra trợ năng với báo cáo tiếng Việt và đặt ngôn ngữ tài liệu.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-a11y` (checker), catalog `vi` cho thông báo kiểm tra.
