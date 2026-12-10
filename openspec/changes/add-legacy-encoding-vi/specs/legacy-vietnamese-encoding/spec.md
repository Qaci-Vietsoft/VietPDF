# Spec Delta: legacy-vietnamese-encoding

## Purpose

Cho phép người dùng sao chép và tìm đúng chữ tiếng Việt trong PDF tạo từ font TCVN3 hoặc VNI.

## ADDED Requirements

### Requirement: Sao chép chữ TCVN3/VNI ra Unicode
Hệ thống SHALL chuyển chữ thuộc font TCVN3 hoặc VNI sang Unicode NFC khi người dùng sao chép.

#### Scenario: Sao chép chữ font .VnTime
- **GIVEN** trang PDF có dòng "Céng hßa x· héi chñ nghÜa ViÖt Nam" theo mã TCVN3 với font `.VnTime`
- **WHEN** người dùng chọn dòng đó và sao chép
- **THEN** clipboard nhận đúng "Cộng hòa xã hội chủ nghĩa Việt Nam" ở dạng NFC

#### Scenario: Chữ Unicode không bị chuyển nhầm
- **GIVEN** trang PDF dùng font Unicode thường (Times New Roman)
- **WHEN** người dùng sao chép một đoạn
- **THEN** nội dung clipboard giống hệt chữ gốc, không bị chuyển đổi

### Requirement: Tìm chữ TCVN3/VNI bằng Unicode
Hệ thống SHALL tìm được chữ thuộc font TCVN3 hoặc VNI khi người dùng gõ từ khóa Unicode, kể cả tìm không dấu.

#### Scenario: Tìm trong văn bản VNI
- **GIVEN** trang PDF dùng font `VNI-Times` có chữ "Việt Nam"
- **WHEN** người dùng tìm `viet nam`
- **THEN** hệ thống tìm thấy và tô sáng đúng vị trí

### Requirement: Tắt chuyển đổi
Hệ thống SHALL cho phép tắt chuyển đổi TCVN3/VNI trong cài đặt; khi tắt, chữ được sao chép đúng như mã gốc.

#### Scenario: Tắt chuyển đổi rồi sao chép
- **GIVEN** người dùng tắt chuyển đổi TCVN3/VNI
- **WHEN** người dùng sao chép dòng chữ font `.VnTime`
- **THEN** clipboard nhận chuỗi mã gốc không chuyển đổi
