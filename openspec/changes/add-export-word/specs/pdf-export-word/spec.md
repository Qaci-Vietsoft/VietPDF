# Spec Delta: pdf-export-word

## Purpose

Cho phép người dùng chuyển nội dung PDF sang tệp Word để tiếp tục chỉnh sửa.

## ADDED Requirements

### Requirement: Xuất sang Word giữ cấu trúc và chữ tiếng Việt
Hệ thống SHALL xuất tài liệu PDF có lớp chữ thành tệp `.docx` giữ thứ tự đoạn, tiêu đề, bảng đơn giản và ảnh, với chữ tiếng Việt ở dạng NFC đủ dấu.

#### Scenario: Xuất văn bản hành chính có bảng
- **GIVEN** tệp PDF 3 trang tiếng Việt gồm tiêu đề, 6 đoạn văn và 1 bảng 4×3
- **WHEN** người dùng chọn Xuất sang Word
- **THEN** tệp `.docx` mở được bằng VietWord và Microsoft Word, có đủ 6 đoạn theo đúng thứ tự, bảng 4×3 nằm trong một bảng Word, và chữ tiếng Việt khớp 100% bản gốc ở dạng NFC

#### Scenario: Trang chưa có lớp chữ
- **GIVEN** tệp PDF gồm các trang scan chưa có lớp chữ
- **WHEN** người dùng chọn Xuất sang Word
- **THEN** hệ thống không tạo tệp rỗng và báo bằng tiếng Việt rằng cần chạy nhận dạng chữ (OCR) trước

### Requirement: Tôn trọng quyền cấm sao chép khi xuất
Hệ thống MUST từ chối xuất sang Word với tài liệu đặt quyền cấm sao chép nội dung khi người dùng không có mật khẩu chủ sở hữu.

#### Scenario: Tài liệu cấm sao chép
- **GIVEN** tệp PDF mã hóa có quyền cấm sao chép, mở bằng mật khẩu người dùng
- **WHEN** người dùng chọn Xuất sang Word
- **THEN** hệ thống không tạo tệp và báo bằng tiếng Việt rằng tài liệu không cho phép trích nội dung
