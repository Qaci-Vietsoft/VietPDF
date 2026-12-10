# Đề xuất: Chuyển chữ mã TCVN3/VNI sang Unicode khi sao chép và tìm (`add-legacy-encoding-vi`)

## Vì sao (Why)

Nhiều văn bản cũ ở Việt Nam được soạn bằng font TCVN3 (`.VnTime`) hoặc VNI (`VNI-Times`); khi xuất PDF, sao chép ra thành chữ lỗi và không tìm được. Acrobat không có tính năng này; upstream cũng chưa có (không có mã `tcvn`, `vni`).

## Thay đổi chính (What Changes)

- **Nhận biết đoạn chữ dùng font TCVN3 hoặc VNI** theo tên font trong PDF.
- **Chuyển sang Unicode NFC** khi sao chép, tìm kiếm, đọc to và xuất chữ; không sửa tệp gốc.
- **Công tắc** bật/tắt chuyển đổi, mặc định bật.

### Không làm (Out of scope)

- Ghi đè lớp chữ trong tệp PDF.
- Các bảng mã khác (VIQR, VPS).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Chữ mã cũ.
- Dòng VS-FEAT-01: PDF-16.1 (Chuyển chữ TCVN3/VNI sang Unicode khi sao chép, tìm · M · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `legacy-vietnamese-encoding`: Nhận biết chữ TCVN3/VNI và chuyển sang Unicode khi sao chép, tìm kiếm.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-render` (đường lấy chữ `selected_text`, tìm kiếm), bảng chuyển mã TCVN3/VNI → Unicode.
