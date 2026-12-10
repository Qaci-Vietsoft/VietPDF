# Đề xuất: So sánh hai bản PDF và AI nêu điều khoản thay đổi (`add-compare-files-ai`)

## Vì sao (Why)

Pháp chế, kinh doanh cần biết hai bản hợp đồng khác nhau ở đâu. Upstream đã có so sánh chữ, hình và báo cáo (`misc.compare-*`, shipped); phần AI nêu điều khoản thay đổi là mới.

## Thay đổi chính (What Changes)

- **So sánh chữ và hình** giữa hai bản, chữ tiếng Việt so theo NFC (không báo khác khi chỉ khác dạng dựng sẵn/tổ hợp).
- **AI tóm tắt thay đổi theo điều khoản** qua plug-in AI (`add-ai-plugin`), chỉ gửi các đoạn khác nhau, kèm số trang của cả hai bản.

### Không làm (Out of scope)

- So sánh tệp Word với PDF.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Compare Files.
- Dòng VS-FEAT-01: PDF-20.1 (So sánh chữ và hình; AI nêu điều khoản thay đổi · M, khảo sát: C + M · GA · Could).
- Đợt: GA. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt GA.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-compare-vi`: So sánh chữ và hình giữa hai bản PDF, chữ tiếng Việt so theo NFC.
- `ai-contract-diff`: AI tóm tắt thay đổi theo điều khoản, chỉ gửi các đoạn khác nhau.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-compare`, plug-in AI từ `add-ai-plugin` (BYOK hoặc mô hình trên máy theo ADR-0012).
