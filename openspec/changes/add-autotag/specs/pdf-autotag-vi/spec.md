# Spec Delta: pdf-autotag-vi

## Purpose

Cho phép người dùng làm tài liệu đọc được bằng trình đọc màn hình mà không gắn thẻ bằng tay.

## ADDED Requirements

### Requirement: Tự gắn thẻ có xem trước
Hệ thống SHALL đề xuất cây thẻ cấu trúc cho tài liệu chưa gắn thẻ, cho xem trước mà không sửa tệp, và chỉ ghi khi người dùng chấp nhận.

#### Scenario: Văn bản có tiêu đề và danh sách
- **GIVEN** tài liệu tiếng Việt chưa gắn thẻ có 2 cấp tiêu đề và 1 danh sách
- **WHEN** người dùng chọn Tự gắn thẻ rồi chấp nhận và lưu
- **THEN** tệp có cây thẻ với `H1`, `H2`, `L`, ngôn ngữ `vi`, và lần kiểm tra trợ năng không còn lỗi thiếu thẻ

#### Scenario: Hủy ở bước xem trước
- **GIVEN** người dùng đang xem trước cây thẻ
- **WHEN** người dùng chọn Hủy
- **THEN** tệp không thay đổi
