# Spec Delta: javascript-sandbox-prompt

## Purpose

Cho phép người dùng dùng biểu mẫu cần JavaScript mà máy vẫn an toàn.

## ADDED Requirements

### Requirement: Hỏi trước khi chạy JavaScript
Hệ thống SHALL hỏi người dùng trước khi chạy JavaScript của một tệp và chỉ chạy khi người dùng đồng ý.

#### Scenario: Đồng ý chạy một lần
- **GIVEN** tệp biểu mẫu có JavaScript tính tổng
- **WHEN** người dùng mở tệp và chọn Chạy lần này
- **THEN** ô tổng được tính khi nhập số; lần mở sau hệ thống hỏi lại

#### Scenario: Từ chối chạy
- **GIVEN** tệp có JavaScript
- **WHEN** người dùng chọn Không chạy
- **THEN** không lệnh JavaScript nào được thực thi và biểu mẫu vẫn điền tay được

### Requirement: JavaScript chạy cách ly
Hệ thống MUST chạy JavaScript trong sandbox không truy cập được tệp, mạng và clipboard của máy.

#### Scenario: Script đòi truy cập mạng
- **GIVEN** tệp có JavaScript gọi gửi dữ liệu ra một địa chỉ mạng
- **WHEN** người dùng cho phép chạy
- **THEN** lệnh gửi bị chặn, số yêu cầu mạng là `0`, và hệ thống báo script đã bị chặn thao tác không cho phép

### Requirement: Nhớ tệp tin cậy theo nội dung
Hệ thống SHALL nhớ lựa chọn "Luôn chạy cho tệp này" theo dấu vân tay nội dung tệp và hỏi lại khi nội dung thay đổi.

#### Scenario: Tệp tin cậy bị sửa
- **GIVEN** người dùng đã chọn Luôn chạy cho tệp A
- **WHEN** tệp A bị sửa nội dung rồi mở lại
- **THEN** hệ thống hỏi lại trước khi chạy JavaScript
