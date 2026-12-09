# Spec Delta: pdf-image-export

## Purpose

Cho phép người dùng xuất từng trang hoặc toàn bộ tài liệu PDF ra các tệp ảnh PNG hoặc JPEG chất lượng cao ngay trên máy ở giai đoạn MVP.

## ADDED Requirements

### Requirement: Xuất trang PDF thành tệp ảnh PNG và JPEG
Hệ thống SHALL hỗ trợ xuất toàn bộ tài liệu hoặc phạm vi trang tùy chọn thành chuỗi tệp ảnh PNG hoặc JPEG với mức DPI do người dùng chọn, hỗ trợ thư mục đầu ra có dấu tiếng Việt.

#### Scenario: Xuất phạm vi trang ra ảnh PNG ở 150 DPI
- **GIVEN** tài liệu PDF 10 trang đang mở
- **WHEN** người dùng chọn Xuất sang ảnh PNG cho phạm vi trang `2-4` ở mức `150 DPI` vào thư mục `"D:\\Xuất ảnh\\Trang chọn"`
- **THEN** hệ thống tạo ra đúng `3` tệp ảnh `.png` hợp lệ tương ứng trang 2, 3, 4 với kích thước pixel khớp `150 DPI` trong thời gian ≤ 3.000 ms.
