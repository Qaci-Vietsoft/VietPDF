# Spec Delta: vietnamese-stamps

## Purpose

Cho phép người dùng đóng dấu duyệt bằng tiếng Việt lên tài liệu, hiển thị đúng dấu ở mọi trình đọc PDF.

## ADDED Requirements

### Requirement: Đóng dấu mẫu tiếng Việt
Hệ thống SHALL cung cấp các dấu mẫu "Đã duyệt", "Đã xem", "Không duyệt", "Bản nháp", "Mật" và lưu dấu vào PDF với chữ tiếng Việt hiển thị đủ dấu.

#### Scenario: Đóng dấu Đã duyệt và mở ở trình đọc khác
- **GIVEN** tệp PDF đang mở
- **WHEN** người dùng đóng dấu "Đã duyệt" lên trang 1, lưu tệp và mở bằng trình đọc PDF khác
- **THEN** dấu hiển thị đúng chữ "Đã duyệt" đủ dấu, không có ký tự `?` hay ô vuông, ở cả VietPDF và trình đọc khác

### Requirement: Dấu động ghi tên và ngày giờ
Hệ thống SHALL điền tên người đóng dấu và ngày giờ theo định dạng `dd/mm/yyyy HH:mm` vào dấu động tại thời điểm đóng.

#### Scenario: Dấu động lấy tên có dấu
- **GIVEN** tên người dùng trong cài đặt là `Trần Văn Đức`
- **WHEN** người dùng đóng dấu động "Đã xem" lúc 14:05 ngày 03/02/2027
- **THEN** dấu hiển thị `Trần Văn Đức` và `03/02/2027 14:05`

#### Scenario: Chưa đặt tên người dùng
- **GIVEN** tên người dùng trong cài đặt để trống
- **WHEN** người dùng chọn dấu động
- **THEN** hệ thống yêu cầu nhập tên trước khi đóng dấu và không đóng dấu thiếu tên

### Requirement: Tạo và dùng lại dấu riêng
Hệ thống SHALL cho phép tạo dấu riêng từ ảnh PNG/JPEG hoặc từ chữ tiếng Việt và giữ lại để dùng cho các tài liệu sau.

#### Scenario: Dấu riêng từ chữ tiếng Việt
- **GIVEN** người dùng tạo dấu riêng với chữ `Phòng Hành chính – Đã tiếp nhận`
- **WHEN** người dùng mở tài liệu khác và chọn dấu đó
- **THEN** dấu có trong danh sách và hiển thị đúng chữ đủ dấu khi đóng lên trang
