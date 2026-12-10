# Spec Delta: remote-ca-signing

## Purpose

Cho phép người dùng ký số bằng chứng thư lưu ở máy chủ của CA, xác nhận trên điện thoại.

## ADDED Requirements

### Requirement: Ký từ xa chỉ gửi giá trị băm
Hệ thống SHALL ký tài liệu qua dịch vụ ký từ xa của CA bằng cách chỉ gửi giá trị băm của tài liệu và nhận lại chữ ký để nhúng vào tệp.

#### Scenario: Ký từ xa thành công
- **GIVEN** người dùng đã đăng nhập tài khoản ký số từ xa của CA
- **WHEN** người dùng chọn Ký từ xa và xác nhận trên ứng dụng điện thoại của CA
- **THEN** tệp PDF có chữ ký PAdES B-B hợp lệ, và dữ liệu gửi đi chỉ gồm giá trị băm, không có nội dung tài liệu

#### Scenario: Người dùng từ chối trên điện thoại
- **GIVEN** yêu cầu ký đã gửi tới điện thoại
- **WHEN** người dùng bấm Từ chối trên ứng dụng của CA
- **THEN** hệ thống không ký, tệp gốc giữ nguyên và báo đã bị từ chối bằng tiếng Việt

#### Scenario: Hết thời gian chờ xác nhận
- **GIVEN** yêu cầu ký đã gửi tới điện thoại
- **WHEN** người dùng không xác nhận trong thời gian CA quy định
- **THEN** hệ thống hủy yêu cầu, tệp gốc giữ nguyên và báo hết thời gian chờ

### Requirement: Không lưu mật khẩu tài khoản CA
Hệ thống MUST không lưu mật khẩu tài khoản ký số của CA; mã đăng nhập (token) nếu được lưu phải nằm trong kho bảo mật của hệ điều hành.

#### Scenario: Kiểm tra tệp cấu hình
- **GIVEN** người dùng đã đăng nhập và ký từ xa một lần
- **WHEN** kiểm tra tệp cấu hình và log của VietPDF trên đĩa
- **THEN** không có mật khẩu hay mã đăng nhập dạng rõ
