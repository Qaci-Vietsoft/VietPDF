# Spec Delta: read-aloud-vi

## Purpose

Cho phép người dùng nghe nội dung tài liệu PDF bằng giọng tiếng Việt có sẵn trên máy, không cần mạng.

## ADDED Requirements

### Requirement: Đọc to trang hoặc vùng chọn bằng giọng tiếng Việt
Hệ thống SHALL đọc to chữ của trang hiện tại hoặc vùng chữ đang chọn theo thứ tự đọc, bằng giọng tiếng Việt của hệ điều hành.

#### Scenario: Đọc vùng chữ đang chọn
- **GIVEN** tệp PDF có lớp chữ tiếng Việt đang mở và máy đã cài giọng tiếng Việt
- **WHEN** người dùng chọn một đoạn chữ và chọn Đọc to
- **THEN** hệ thống đọc đúng đoạn đã chọn từ đầu đến cuối bằng giọng tiếng Việt và tô sáng câu đang đọc

#### Scenario: Trang có hai cột
- **GIVEN** trang PDF trình bày hai cột chữ
- **WHEN** người dùng chọn Đọc to trang này
- **THEN** hệ thống đọc hết cột trái rồi mới sang cột phải, theo cùng thứ tự với khi sao chép chữ

#### Scenario: Máy không có giọng tiếng Việt
- **GIVEN** hệ điều hành chưa cài giọng đọc tiếng Việt
- **WHEN** người dùng chọn Đọc to
- **THEN** hệ thống không phát âm thanh, báo bằng tiếng Việt rằng máy chưa có giọng tiếng Việt và chỉ cách cài trong cài đặt hệ điều hành

### Requirement: Điều khiển phát và tốc độ đọc
Hệ thống SHALL cho phép tạm dừng, tiếp tục, dừng và đổi tốc độ đọc trong khoảng 0,5 đến 2 lần tốc độ thường khi đang đọc.

#### Scenario: Tạm dừng rồi tiếp tục
- **GIVEN** hệ thống đang đọc câu thứ ba của trang
- **WHEN** người dùng chọn Tạm dừng rồi chọn Tiếp tục
- **THEN** hệ thống dừng đọc ngay khi bấm Tạm dừng và đọc tiếp từ câu thứ ba khi bấm Tiếp tục

#### Scenario: Trang không có lớp chữ
- **GIVEN** trang PDF là ảnh scan chưa có lớp chữ
- **WHEN** người dùng chọn Đọc to trang này
- **THEN** hệ thống không phát âm thanh và báo bằng tiếng Việt rằng trang chưa có chữ, cần chạy nhận dạng chữ (OCR) trước

### Requirement: Đọc to không cần mạng
Hệ thống MUST đọc to mà không gửi nội dung tài liệu ra mạng.

#### Scenario: Đọc khi mất mạng
- **GIVEN** máy không có kết nối Internet và đã cài giọng tiếng Việt
- **WHEN** người dùng đọc to một trang
- **THEN** hệ thống đọc bình thường và số yêu cầu mạng phát sinh là `0`
