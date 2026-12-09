# Spec Delta: javascript-xfa-guard

## Purpose

Ngăn chặn nguy cơ bảo mật từ mã thực thi nhúng trong PDF bằng cách tắt mặc định hoàn toàn JavaScript và XFA động ở giai đoạn MVP, đồng thời cảnh báo minh bạch cho người dùng bằng tiếng Việt.

## ADDED Requirements

### Requirement: Chặn mặc định Acrobat JavaScript và XFA ở MVP
Hệ thống MUST tắt mặc định thực thi Acrobat JavaScript (`js_off = true`) và không dựng hoặc thực thi biểu mẫu XFA động trong giai đoạn MVP.

#### Scenario: Mở PDF chứa OpenAction JavaScript không thực thi mã
- **GIVEN** tệp PDF có gắn script tự động chạy khi mở (`OpenAction` / script trường form thay đổi giá trị hoặc gọi `app.alert`) ở cấu hình mặc định lần đầu khởi chạy
- **WHEN** người dùng mở tệp PDF đó
- **THEN** có `0` câu lệnh JavaScript được thực thi, giá trị trang/trường không bị script tự ý sửa và không có hộp thoại `app.alert` nào bật lên.

### Requirement: Cảnh báo người dùng khi tài liệu chứa JavaScript hoặc XFA
Hệ thống SHALL kiểm tra sự hiện diện của JavaScript hoặc XFA trong tài liệu khi mở và hiển thị thanh thông báo bằng tiếng Việt cho người dùng biết nội dung script/XFA đã bị vô hiệu hóa ở chế độ an toàn MVP.

#### Scenario: Hiển thị thông báo tiếng Việt khi mở tệp chứa JavaScript hoặc XFA
- **GIVEN** một tệp PDF có chứa `/JS` / `/JavaScript` hoặc gói `/XFA`
- **WHEN** người dùng mở tệp trong VietPDF
- **THEN** thanh thông báo tiếng Việt xuất hiện trong ≤ 500 ms sau khi mở tệp với nội dung nêu rõ tài liệu chứa JavaScript hoặc XFA và tính năng này đã được tắt để bảo vệ an toàn.
