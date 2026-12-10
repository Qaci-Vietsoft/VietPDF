# Đề xuất: Đo khoảng cách, chu vi, diện tích theo đơn vị Việt Nam (`add-measure-vi`)

## Vì sao (Why)

Kỹ sư xây dựng, địa chính cần đo trên bản vẽ PDF. Sheet ghi "upstream chưa có", nhưng khảo sát cho thấy upstream đã có đo diện tích, chu vi (shipped) và khoảng cách, tỉ lệ (một phần) trong `pdfcraft-measure`.

## Thay đổi chính (What Changes)

- **Đo khoảng cách, chu vi, diện tích** với hiệu chỉnh tỉ lệ bản vẽ (ví dụ 1:100).
- **Hiển thị theo kiểu Việt Nam**: đơn vị mm, cm, m, m², dấu phẩy thập phân.

### Không làm (Out of scope)

- Đo trên mô hình 3D.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Measure.
- Dòng VS-FEAT-01: PDF-19.1 (Đo khoảng cách, diện tích · M, khảo sát: C · GA · Could).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `measurement-vi`: Đo khoảng cách, chu vi, diện tích theo tỉ lệ bản vẽ, hiển thị đơn vị và số kiểu Việt Nam.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-measure`, catalog `vi`, định dạng số theo locale.
