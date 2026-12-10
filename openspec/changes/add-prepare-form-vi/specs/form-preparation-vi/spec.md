# Spec Delta: form-preparation-vi

## Purpose

Cho phép người dùng tạo biểu mẫu điền được từ tài liệu PDF tiếng Việt.

## ADDED Requirements

### Requirement: Thêm trường với giá trị mặc định tiếng Việt
Hệ thống SHALL cho phép thêm trường biểu mẫu các loại và đặt giá trị mặc định tiếng Việt, hiển thị đủ dấu ở mọi trình đọc PDF.

#### Scenario: Ô chữ có giá trị mặc định có dấu
- **GIVEN** tài liệu PDF chưa có trường
- **WHEN** người dùng thêm ô chữ tên `Họ và tên` với giá trị mặc định `Nguyễn Văn A` rồi lưu
- **THEN** mở tệp bằng VietPDF và trình đọc khác, ô hiển thị `Nguyễn Văn A` đủ dấu, không có `?`

#### Scenario: Trùng tên trường
- **GIVEN** biểu mẫu đã có trường tên `ho_ten`
- **WHEN** người dùng thêm trường mới cùng tên `ho_ten`
- **THEN** hệ thống báo trùng tên bằng tiếng Việt và đề nghị tên khác

### Requirement: Tự nhận diện trường trên biểu mẫu hành chính
Hệ thống SHALL gợi ý vị trí trường trên các dòng kẻ chấm và ô vuông của biểu mẫu, người dùng chấp nhận hoặc bỏ từng gợi ý.

#### Scenario: Đơn có dòng kẻ chấm
- **GIVEN** trang đơn có 5 dòng "Họ và tên: ........" và 2 ô vuông
- **WHEN** người dùng chọn Tự nhận diện trường
- **THEN** hệ thống gợi ý 5 ô chữ và 2 hộp kiểm đúng vị trí; chỉ các gợi ý được chấp nhận trở thành trường
