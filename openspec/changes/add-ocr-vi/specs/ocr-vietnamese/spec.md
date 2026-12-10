# Spec Delta: ocr-vietnamese

## Purpose

Cho phép người dùng biến PDF scan tiếng Việt thành tài liệu tìm kiếm và sao chép được, không cần mạng.

## ADDED Requirements

### Requirement: Nhận dạng chữ tiếng Việt có dấu offline
Hệ thống SHALL nhận dạng chữ tiếng Việt có dấu trên trang ảnh bằng engine đóng gói sẵn, chạy không cần mạng, và tạo lớp chữ ẩn ở dạng NFC.

#### Scenario: OCR trang scan văn bản hành chính
- **GIVEN** trang PDF scan 300 dpi của văn bản in tiếng Việt, máy không có mạng
- **WHEN** người dùng chọn Nhận dạng chữ với ngôn ngữ Tiếng Việt
- **THEN** trang có lớp chữ ẩn; tìm `Cộng hòa xã hội chủ nghĩa` ra đúng vị trí; chữ sao chép ra ở dạng NFC; số yêu cầu mạng là `0`

#### Scenario: Đạt ngưỡng độ chính xác
- **GIVEN** bộ mẫu 20 trang văn bản in tiếng Việt 300 dpi có bản chữ chuẩn
- **WHEN** chạy nhận dạng toàn bộ bộ mẫu
- **THEN** tỉ lệ lỗi ký tự so với bản chuẩn không vượt ngưỡng đã chốt (đề xuất 5%)

### Requirement: Báo vùng tin cậy thấp
Hệ thống SHALL đánh dấu các từ có độ tin cậy nhận dạng thấp để người dùng kiểm tra và sửa trước khi lưu.

#### Scenario: Trang mờ
- **GIVEN** trang scan 150 dpi bị mờ một góc
- **WHEN** người dùng chạy nhận dạng chữ
- **THEN** các từ ở góc mờ được đánh dấu tin cậy thấp trên màn hình kiểm tra

#### Scenario: Thiếu dữ liệu ngôn ngữ
- **GIVEN** gói dữ liệu tiếng Việt bị xóa khỏi thư mục cài đặt
- **WHEN** người dùng chọn Nhận dạng chữ tiếng Việt
- **THEN** hệ thống không chạy, không thay đổi tệp và báo bằng tiếng Việt rằng thiếu dữ liệu ngôn ngữ
