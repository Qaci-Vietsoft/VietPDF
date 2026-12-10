# Đề xuất: Kiểm tra và chuyển PDF/A, nhúng font tiếng Việt (`add-pdfa-preflight`)

## Vì sao (Why)

Lưu trữ điện tử và nộp hồ sơ công thường yêu cầu PDF/A. Upstream kiểm tra và chuyển được PDF/A-2b, 3b (một phần) nhưng chưa nhúng font khi chuyển, nên tài liệu tiếng Việt dùng font hệ thống không đạt.

## Thay đổi chính (What Changes)

- **Kiểm tra PDF/A-2b, 3b** với báo cáo tiếng Việt.
- **Chuyển sang PDF/A** có nhúng font (kể cả font tiếng Việt từ máy).

### Không làm (Out of scope)

- PDF/UA.
- PDF/A-1, PDF/A-4.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: PDF Standards / Preflight.
- Dòng VS-FEAT-01: PDF-21.1 (Kiểm tra, chuyển PDF/A · C? , khảo sát: C một phần · GA · Could).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdfa-preflight-vi`: Kiểm tra và chuyển PDF/A-2b, 3b có nhúng font, báo cáo tiếng Việt.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-preflight` (`optimize.pdfa-validate`, `pdfa-convert`), `pdfcraft-fonts`.
