# Spec Delta: pdf-content-editing-vi

## Purpose

Cho phép người dùng sửa nội dung trang PDF bằng tiếng Việt mà chữ vẫn hiển thị đúng ở mọi trình đọc.

## ADDED Requirements

### Requirement: Sửa chữ tiếng Việt không mất dấu
Hệ thống SHALL lưu chữ tiếng Việt người dùng sửa trên trang với đủ dấu; khi font gốc của tài liệu thiếu ký tự, hệ thống MUST dùng font tiếng Việt nhúng thay thế cho các ký tự đó.

#### Scenario: Thêm ký tự không có trong font subset
- **GIVEN** đoạn chữ "Cong ty" dùng font subset chỉ chứa chữ không dấu
- **WHEN** người dùng sửa thành "Công ty Cổ phần Đại Việt" và lưu
- **THEN** trang hiển thị đúng "Công ty Cổ phần Đại Việt" ở VietPDF và trình đọc khác, không có `?`, và chữ trích xuất khớp NFC

#### Scenario: Hoàn tác sửa chữ
- **GIVEN** người dùng vừa sửa một dòng chữ
- **WHEN** người dùng chọn Hoàn tác
- **THEN** dòng chữ trở về nội dung trước khi sửa

### Requirement: Thay ảnh trên trang
Hệ thống SHALL thay một ảnh trên trang bằng ảnh PNG/JPEG khác, giữ nguyên vị trí và khung ảnh cũ.

#### Scenario: Thay logo
- **GIVEN** trang 1 có ảnh logo kích thước 120×40 pt
- **WHEN** người dùng chọn Thay ảnh bằng tệp `logo-mới.png`
- **THEN** ảnh mới nằm đúng khung 120×40 pt tại vị trí cũ

#### Scenario: Tệp ảnh hỏng
- **GIVEN** người dùng chọn tệp ảnh bị hỏng
- **WHEN** hệ thống đọc tệp để thay
- **THEN** ảnh cũ giữ nguyên và hệ thống báo lỗi tiếng Việt

### Requirement: Watermark và header/footer tiếng Việt
Hệ thống SHALL thêm watermark chữ hoặc ảnh và header/footer có chữ tiếng Việt và số trang lên phạm vi trang người dùng chọn.

#### Scenario: Footer đánh số trang
- **GIVEN** tệp PDF 10 trang
- **WHEN** người dùng thêm footer `Trang {n}/{N}` cho mọi trang
- **THEN** mỗi trang có footer đúng số, ví dụ trang 3 hiển thị `Trang 3/10`

#### Scenario: Watermark BẢN SAO
- **GIVEN** tệp PDF đang mở
- **WHEN** người dùng thêm watermark chữ `BẢN SAO` xoay 45° độ mờ 30%
- **THEN** watermark hiển thị đủ dấu trên mọi trang đã chọn và không che mất khả năng chọn chữ bên dưới
