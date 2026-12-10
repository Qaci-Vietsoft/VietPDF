# Spec Delta: pdfa-preflight-vi

## Purpose

Cho phép người dùng tạo tài liệu PDF/A hợp lệ để lưu trữ.

## ADDED Requirements

### Requirement: Kiểm tra PDF/A với báo cáo tiếng Việt
Hệ thống SHALL kiểm tra tài liệu theo PDF/A-2b hoặc 3b và báo các điểm không đạt bằng tiếng Việt.

#### Scenario: Tài liệu thiếu font nhúng
- **GIVEN** tài liệu dùng font Times New Roman không nhúng
- **WHEN** người dùng kiểm tra theo PDF/A-2b
- **THEN** báo cáo tiếng Việt nêu font chưa nhúng là điểm không đạt

### Requirement: Chuyển sang PDF/A có nhúng font
Hệ thống SHALL chuyển tài liệu sang PDF/A-2b, nhúng các font còn thiếu lấy từ máy, và tệp kết quả phải qua được kiểm tra PDF/A.

#### Scenario: Chuyển tài liệu tiếng Việt
- **GIVEN** tài liệu tiếng Việt dùng font hệ thống không nhúng, máy có font đó
- **WHEN** người dùng chọn Chuyển sang PDF/A-2b
- **THEN** tệp kết quả qua kiểm tra PDF/A-2b của VietPDF và của veraPDF, chữ tiếng Việt hiển thị đủ dấu

#### Scenario: Máy không có font cần nhúng
- **GIVEN** tài liệu dùng font máy không có
- **WHEN** người dùng chọn chuyển
- **THEN** hệ thống không tạo tệp PDF/A sai và báo tên font thiếu
