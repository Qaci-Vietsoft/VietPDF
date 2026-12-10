# Spec Delta: image-signature-initials

## Purpose

Cho phép người dùng ký nhanh lên tài liệu PDF bằng chữ ký hình ảnh hoặc chữ viết tắt (initials), tạo từ ảnh, nét vẽ tay hoặc tên gõ có dấu tiếng Việt, mà không cần chứng thư số.

## ADDED Requirements

### Requirement: Tạo chữ ký hình ảnh và initials
Hệ thống SHALL cho phép người dùng tạo chữ ký và initials bằng một trong ba cách: chọn tệp ảnh PNG hoặc JPEG, vẽ tay bằng chuột hoặc bút, hoặc gõ tên; chữ ký đã tạo được giữ lại để dùng cho lần ký sau.

#### Scenario: Gõ tên tiếng Việt có dấu để tạo chữ ký
- **GIVEN** người dùng mở công cụ Fill & Sign trên một tệp PDF
- **WHEN** người dùng chọn tạo chữ ký bằng cách gõ tên `"Nguyễn Thị Ánh Tuyết"`
- **THEN** bản xem trước chữ ký hiển thị đủ dấu tiếng Việt, không có ký tự `?` hay ô vuông thay chữ.

#### Scenario: Tạo chữ ký từ ảnh PNG nền trong suốt
- **GIVEN** tệp ảnh `chữ-ký.png` có nền trong suốt nằm trong thư mục có tên tiếng Việt
- **WHEN** người dùng chọn tệp ảnh đó để tạo chữ ký
- **THEN** chữ ký được tạo giữ nguyên nền trong suốt và có trong danh sách chữ ký để chọn.

#### Scenario: Tệp ảnh không hợp lệ
- **GIVEN** người dùng chọn một tệp có đuôi `.png` nhưng nội dung bị hỏng
- **WHEN** hệ thống đọc tệp để tạo chữ ký
- **THEN** hệ thống không tạo chữ ký, không thoát đột ngột và báo lỗi tiếng Việt rằng tệp ảnh không đọc được.

### Requirement: Đặt, chỉnh và xóa chữ ký trên trang
Hệ thống SHALL cho phép đặt chữ ký hoặc initials đã tạo lên vị trí bất kỳ của trang, di chuyển, đổi cỡ giữ tỉ lệ, xóa, và hoàn tác hoặc làm lại các thao tác đó.

#### Scenario: Đặt initials lên nhiều trang rồi hoàn tác
- **GIVEN** tệp PDF 3 trang và một initials đã tạo
- **WHEN** người dùng đặt initials lên góc dưới cả 3 trang rồi chọn Hoàn tác một lần
- **THEN** initials ở trang đặt sau cùng bị gỡ, 2 trang còn lại vẫn giữ initials; chọn Làm lại thì initials trở lại đúng vị trí cũ.

### Requirement: Lưu chữ ký hình ảnh vào PDF hiển thị đúng ở trình đọc khác
Hệ thống MUST lưu chữ ký hình ảnh và initials vào tệp PDF sao cho khi mở bằng trình đọc PDF khác vẫn hiển thị đúng vị trí, kích thước và hình dạng, và không gắn nhãn là chữ ký số.

#### Scenario: Mở tệp đã ký bằng trình đọc khác
- **GIVEN** người dùng đã đặt một chữ ký hình ảnh lên trang 1 và lưu tệp
- **WHEN** tệp được mở lại bằng VietPDF và bằng một trình đọc PDF khác (Acrobat Reader, Edge hoặc Chrome)
- **THEN** chữ ký hiển thị ở đúng vị trí và kích thước như lúc đặt ở cả hai trình đọc, và không trình đọc nào báo tệp có chữ ký số.

#### Scenario: Ký lên tệp đã mã hóa
- **GIVEN** tệp PDF được mã hóa AES-256 và người dùng đã mở bằng mật khẩu đúng
- **WHEN** người dùng đặt chữ ký hình ảnh rồi lưu
- **THEN** tệp kết quả vẫn được mã hóa với cùng mật khẩu và chữ ký hiển thị đúng khi mở lại.
