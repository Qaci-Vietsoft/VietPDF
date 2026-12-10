# Spec Delta: request-esignatures

## Purpose

Cho phép người dùng gửi một tài liệu để nhiều người ký lần lượt và theo dõi tiến độ.

## ADDED Requirements

### Requirement: Lập và gửi luồng ký theo thứ tự
Hệ thống SHALL cho người gửi chọn danh sách người ký theo thứ tự, vai trò và vị trí ký, rồi chỉ chuyển tài liệu cho người kế tiếp khi người trước đã ký.

#### Scenario: Hai người ký nháy, một người ký chính
- **GIVEN** người gửi lập luồng: B ký nháy, C ký nháy, D ký chính
- **WHEN** B ký xong
- **THEN** C nhận yêu cầu ký; D chưa nhận cho tới khi C ký xong

#### Scenario: Một người từ chối ký
- **GIVEN** luồng ký đang chờ C
- **WHEN** C chọn Từ chối và ghi lý do
- **THEN** luồng dừng, người gửi nhận thông báo kèm lý do; D không nhận yêu cầu

### Requirement: Tài liệu cuối đủ chữ ký
Hệ thống MUST tạo tài liệu cuối chứa đủ chữ ký theo đúng thứ tự, mỗi chữ ký xác minh được và không làm mất hiệu lực chữ ký trước.

#### Scenario: Hoàn tất luồng ký
- **GIVEN** B, C, D đã ký lần lượt
- **WHEN** người gửi tải tài liệu cuối và mở bằng Acrobat
- **THEN** tài liệu có 3 chữ ký hợp lệ theo thứ tự B, C, D và không chữ ký nào bị báo tài liệu đã sửa sau khi ký
