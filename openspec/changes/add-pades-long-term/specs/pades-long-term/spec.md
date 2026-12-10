# Spec Delta: pades-long-term

## Purpose

Cho phép chữ ký số trên tài liệu kiểm được lâu dài, kể cả sau khi chứng thư hết hạn.

## ADDED Requirements

### Requirement: Ký kèm dấu thời gian
Hệ thống SHALL lấy dấu thời gian từ máy chủ TSA đã cấu hình khi ký và nhúng vào chữ ký theo PAdES B-T.

#### Scenario: Ký có dấu thời gian
- **GIVEN** máy có mạng và TSA mặc định hoạt động
- **WHEN** người dùng ký số với tùy chọn Dấu thời gian
- **THEN** chữ ký có dấu thời gian của TSA; Acrobat hiển thị thời điểm ký theo dấu thời gian

#### Scenario: Không có mạng khi cần dấu thời gian
- **GIVEN** máy không có mạng
- **WHEN** người dùng ký với tùy chọn Dấu thời gian
- **THEN** hệ thống báo không lấy được dấu thời gian và hỏi có ký không kèm dấu thời gian; không tự ký thiếu mà không hỏi

### Requirement: Nhúng dữ liệu thu hồi cho B-LT
Hệ thống SHALL tự lấy dữ liệu thu hồi OCSP hoặc CRL cho chuỗi chứng thư và nhúng vào tài liệu theo PAdES B-LT.

#### Scenario: Ký B-LT
- **GIVEN** chứng thư của CA Việt Nam có điểm OCSP hoạt động
- **WHEN** người dùng ký với mức B-LT
- **THEN** tài liệu có DSS chứa dữ liệu thu hồi của chuỗi chứng thư; mở khi không có mạng vẫn xác minh được trạng thái thu hồi
