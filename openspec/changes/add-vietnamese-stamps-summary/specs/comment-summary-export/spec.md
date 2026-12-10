# Spec Delta: comment-summary-export

## Purpose

Cho phép người dùng xuất danh sách chú thích và trả lời thành tệp PDF để in hoặc gửi họp.

## ADDED Requirements

### Requirement: Xuất tóm tắt chú thích tiếng Việt
Hệ thống SHALL xuất các chú thích đang hiển thị theo bộ lọc thành tệp PDF mới, mỗi chú thích có số trang, loại, tác giả, thời gian, nội dung và các trả lời, chữ tiếng Việt đủ dấu.

#### Scenario: Xuất tóm tắt theo bộ lọc tác giả
- **GIVEN** tài liệu có 12 chú thích, trong đó 5 chú thích của tác giả `Lê Thị Hoa`
- **WHEN** người dùng lọc theo tác giả `Lê Thị Hoa` và chọn Xuất tóm tắt
- **THEN** tệp PDF tạo ra liệt kê đúng 5 chú thích kèm trả lời, chữ tiếng Việt đủ dấu, và tài liệu gốc không thay đổi

#### Scenario: Không có chú thích để xuất
- **GIVEN** bộ lọc hiện tại không khớp chú thích nào
- **WHEN** người dùng chọn Xuất tóm tắt
- **THEN** hệ thống không tạo tệp và báo bằng tiếng Việt rằng không có chú thích nào để xuất
