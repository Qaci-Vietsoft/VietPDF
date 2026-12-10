# Spec Delta: accessibility-check-vi

## Purpose

Cho phép người dùng biết tài liệu có đọc được bằng trình đọc màn hình không và sửa các lỗi cơ bản.

## ADDED Requirements

### Requirement: Báo cáo kiểm tra trợ năng tiếng Việt
Hệ thống SHALL chạy kiểm tra trợ năng và hiển thị kết quả bằng tiếng Việt, mỗi lỗi có mô tả và cách sửa.

#### Scenario: Tài liệu thiếu văn bản thay thế cho ảnh
- **GIVEN** tài liệu có 2 ảnh không có văn bản thay thế
- **WHEN** người dùng chạy Kiểm tra trợ năng
- **THEN** báo cáo tiếng Việt liệt kê đúng 2 lỗi thiếu văn bản thay thế kèm trang và cách sửa

### Requirement: Đặt ngôn ngữ tài liệu tiếng Việt
Hệ thống SHALL báo khi tài liệu chưa khai ngôn ngữ và cho phép đặt ngôn ngữ tài liệu là `vi`.

#### Scenario: Tài liệu chưa khai ngôn ngữ
- **GIVEN** tài liệu tiếng Việt không có khóa `/Lang`
- **WHEN** người dùng chạy kiểm tra rồi chọn sửa thành Tiếng Việt và lưu
- **THEN** tệp lưu có `/Lang (vi)` và lần kiểm tra sau không còn lỗi ngôn ngữ
