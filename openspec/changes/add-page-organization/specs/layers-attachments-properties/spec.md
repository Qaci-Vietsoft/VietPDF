# Spec Delta: layers-attachments-properties

## Purpose

Cho phép người dùng kiểm soát hiển thị các lớp nội dung (OCG Layers), quản lý tệp đính kèm và xem/sửa thuộc tính tài liệu tiếng Việt trực tiếp trong VietPDF.

## ADDED Requirements

### Requirement: Bật và tắt lớp hiển thị (Layers / OCG)
Hệ thống SHALL liệt kê các lớp nội dung (Optional Content Groups) có trong tài liệu và cho phép bật/tắt hiển thị từng lớp theo thời gian thực.

#### Scenario: Ẩn một lớp nội dung trên trang PDF
- **GIVEN** tài liệu PDF chứa ít nhất 2 layer (ví dụ `"Nền"` và `"Ghi chú kỹ thuật"`)
- **WHEN** người dùng bỏ chọn hiển thị layer `"Ghi chú kỹ thuật"` trong bảng Layers
- **THEN** nội dung thuộc layer đó biến mất khỏi vùng hiển thị trang trong thời gian ≤ 200 ms và không ảnh hưởng tới các layer còn lại.

### Requirement: Mở, trích xuất, thêm và xóa tệp đính kèm
Hệ thống SHALL liệt kê các tệp đính kèm trong PDF và hỗ trợ lưu ra đĩa cục bộ (kể cả tên tệp tiếng Việt), thêm tệp đính kèm mới hoặc xóa tệp đính kèm hiện có.

#### Scenario: Lưu và thêm tệp đính kèm tên tiếng Việt
- **GIVEN** tệp PDF đang mở và một tệp cục bộ tên `"Phụ lục đính kèm.txt"`
- **WHEN** người dùng đính kèm tệp này vào PDF, lưu tài liệu, sau đó mở lại và lưu tệp đính kèm ra một thư mục mới
- **THEN** tệp lưu ra khớp từng byte (SHA-256 giống nhau 100%) với tệp gốc và tên tệp giữ nguyên dấu tiếng Việt.

### Requirement: Xem và chỉnh sửa thuộc tính tài liệu
Hệ thống SHALL hiển thị và cho phép chỉnh sửa các trường thuộc tính tài liệu (Tiêu đề, Tác giả, Chủ đề, Từ khóa) bằng Unicode tiếng Việt có dấu.

#### Scenario: Lưu thuộc tính tài liệu tiếng Việt có dấu
- **GIVEN** tài liệu PDF đang mở
- **WHEN** người dùng sửa Tiêu đề thành `"Báo cáo tổng kết — Quý IV"` và Tác giả thành `"Nguyễn Minh Trí"` rồi lưu tài liệu
- **THEN** khi mở lại tài liệu, bảng Thuộc tính hiển thị đúng nguyên vẹn cả hai chuỗi tiếng Việt trên.
