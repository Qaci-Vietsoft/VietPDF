# Spec Delta: signature-validation-vi

## Purpose

Cho phép người dùng biết chữ ký số trên tài liệu có hợp lệ và tài liệu có bị sửa sau khi ký.

## ADDED Requirements

### Requirement: Xác minh chữ ký với chứng thư gốc CA Việt Nam
Hệ thống SHALL xác minh mọi chữ ký trong tài liệu khi mở, dùng danh sách chứng thư gốc CA Việt Nam đi kèm, và hiển thị kết quả bằng tiếng Việt.

#### Scenario: Chữ ký hợp lệ của CA Việt Nam
- **GIVEN** tệp PDF ký bằng chứng thư của một CA công cộng Việt Nam, chưa bị sửa sau khi ký
- **WHEN** người dùng mở tệp
- **THEN** bảng chữ ký báo "Chữ ký hợp lệ", tên người ký và thời điểm ký

#### Scenario: Chứng thư không thuộc CA tin cậy
- **GIVEN** tệp PDF ký bằng chứng thư tự cấp
- **WHEN** người dùng mở tệp
- **THEN** bảng chữ ký báo "Không xác định được người ký" và nêu lý do chứng thư không thuộc CA tin cậy

### Requirement: Báo tài liệu bị sửa sau khi ký
Hệ thống MUST báo rõ khi nội dung tài liệu bị thay đổi sau thời điểm ký.

#### Scenario: Sửa nội dung sau khi ký
- **GIVEN** tệp PDF đã ký sau đó bị thêm một trang bằng lưu tăng dần
- **WHEN** người dùng mở tệp
- **THEN** bảng chữ ký báo "Tài liệu đã bị sửa sau khi ký" và cho xem phiên bản tại thời điểm ký
