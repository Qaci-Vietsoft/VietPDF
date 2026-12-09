# Spec Delta: pdf-creation

## Purpose

Cho phép người dùng tạo tệp PDF mới từ một hoặc nhiều tệp ảnh cục bộ (hỗ trợ tên tệp tiếng Việt) và chuyển đổi tài liệu văn phòng sang PDF thông qua các ứng dụng VietWord, VietCell, VietSlide.

## ADDED Requirements

### Requirement: Tạo PDF từ ảnh cục bộ
Hệ thống SHALL chuyển đổi một hoặc nhiều ảnh (PNG, JPEG, TIFF một trang hoặc nhiều trang) thành tệp PDF hợp lệ, giữ đúng chiều xoay EXIF của ảnh và hỗ trợ đường dẫn/tên tệp tiếng Việt.

#### Scenario: Gộp 5 ảnh thành một tệp PDF
- **GIVEN** 5 tệp ảnh (`2` JPEG có cờ xoay EXIF, `2` PNG, `1` TIFF 2 trang) nằm trong thư mục tên tiếng Việt
- **WHEN** người dùng chọn Tạo PDF từ ảnh theo thứ tự đã sắp xếp
- **THEN** hệ thống tạo tệp PDF gồm đúng `6` trang đúng chiều hiển thị trong thời gian ≤ 3.000 ms và không báo lỗi đường dẫn tiếng Việt.

### Requirement: Chuyển đổi tài liệu văn phòng sang PDF qua bộ VietSoft
Hệ thống SHALL tích hợp gọi bộ chuyển đổi của VietWord, VietCell và VietSlide (khi đã cài trên máy) để tạo PDF từ tài liệu `.docx`, `.xlsx`, `.pptx` hoặc định dạng riêng của VietSoft hoàn toàn offline.

#### Scenario: Mở và chuyển đổi tệp văn bản từ VietWord sang PDF
- **GIVEN** máy tính đã cài VietWord (hoặc trình chuyển đổi được cấu hình trong VietSoft) và có tệp `Đề xuất.docx`
- **WHEN** người dùng chọn Tạo PDF từ tệp Office trên VietPDF
- **THEN** hệ thống gọi đúng ứng dụng nguồn offline, nhận tệp PDF kết quả và mở ngay trong tab mới mà không cần tải tệp lên máy chủ mạng.

#### Scenario: Thông báo rõ khi thiếu ứng dụng nguồn để chuyển đổi Office
- **GIVEN** máy tính chưa cài VietWord/VietCell/VietSlide (và không có LibreOffice fallback)
- **WHEN** người dùng chọn chuyển đổi tệp `.docx` sang PDF
- **THEN** ứng dụng không bị lỗi sập và hiển thị hướng dẫn tiếng Việt cho biết cần cài ứng dụng VietSoft tương ứng (hoặc xuất PDF trực tiếp từ ứng dụng đó).
