# Spec Delta: redaction-pii-vi

## Purpose

Cho phép người dùng tìm và che thật thông tin cá nhân Việt Nam trong tài liệu trước khi chia sẻ.

## ADDED Requirements

### Requirement: Gợi ý che thông tin cá nhân Việt Nam
Hệ thống SHALL quét lớp chữ của tài liệu trên máy và đánh dấu gợi ý che cho số CCCD, số điện thoại Việt Nam và số tài khoản ngân hàng.

#### Scenario: Tìm CCCD và số điện thoại
- **GIVEN** tài liệu có số CCCD `001203004567`, số điện thoại `0912 345 678` và `+84 912345678`
- **WHEN** người dùng chọn Gợi ý che thông tin cá nhân
- **THEN** hệ thống đánh dấu đúng 3 vùng gợi ý, mỗi vùng ghi loại thông tin

#### Scenario: Không gợi ý nhầm số thường
- **GIVEN** tài liệu có dãy số `2026` và mã hồ sơ `HS-12345`
- **WHEN** người dùng chọn Gợi ý che thông tin cá nhân
- **THEN** hệ thống không đánh dấu hai dãy số này

#### Scenario: Quét không cần mạng
- **GIVEN** máy không có kết nối Internet
- **WHEN** người dùng chạy gợi ý che
- **THEN** hệ thống vẫn đưa ra gợi ý và số yêu cầu mạng là `0`

### Requirement: Duyệt và áp dụng che thật
Hệ thống MUST chỉ che các gợi ý người dùng đã chấp nhận, và khi áp dụng phải xóa nội dung bên dưới vùng che khỏi tệp.

#### Scenario: Bỏ một gợi ý rồi áp dụng
- **GIVEN** có 3 gợi ý che
- **WHEN** người dùng bỏ chọn 1 gợi ý và chọn Áp dụng che rồi lưu
- **THEN** 2 vùng được che thật; chữ trong 2 vùng đó không còn trích xuất hay tìm được trong tệp; vùng bị bỏ chọn giữ nguyên
