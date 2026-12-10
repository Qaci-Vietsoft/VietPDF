# Đề xuất: Xuất bảng trong PDF sang Excel, kể cả bảng scan (`add-export-excel`)

## Vì sao (Why)

Kế toán, văn phòng thường nhận báo cáo dạng PDF và cần đưa số liệu vào bảng tính. Upstream chưa có xuất Excel (`create.export-xlsx` planned).

## Thay đổi chính (What Changes)

- **Nhận diện bảng** trên trang có lớp chữ và xuất ra `.xlsx`, mỗi bảng một sheet, giữ hàng, cột, ô gộp.
- **Bảng trên trang scan**: nhận dạng bằng OCR tiếng Việt rồi xuất.
- **Số theo kiểu Việt Nam** (`1.234.567,89`) được chuyển thành giá trị số trong Excel.

### Không làm (Out of scope)

- Giữ định dạng màu, viền chi tiết.
- Công thức Excel.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Export PDF.
- Dòng VS-FEAT-01: PDF-06.1 (Sang Excel qua OCR bảng · M · GA).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-export-excel`: Nhận diện bảng trong PDF (có lớp chữ hoặc scan) và xuất ra Excel với số kiểu Việt Nam.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-export` (đường `.xlsx` mới), `pdfcraft-ocr` (dùng OCR tiếng Việt từ `add-ocr-vi`).
