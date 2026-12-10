# Spec Delta: pdf-export-excel

## Purpose

Cho phép người dùng lấy số liệu bảng trong PDF ra bảng tính để xử lý tiếp.

## ADDED Requirements

### Requirement: Xuất bảng có lớp chữ sang Excel
Hệ thống SHALL nhận diện bảng trên trang có lớp chữ và xuất mỗi bảng thành một sheet `.xlsx` giữ đúng hàng, cột và ô gộp.

#### Scenario: Bảng báo cáo tài chính
- **GIVEN** trang PDF có một bảng 10 hàng × 5 cột, có một ô tiêu đề gộp 5 cột
- **WHEN** người dùng chọn Xuất sang Excel
- **THEN** tệp `.xlsx` mở được bằng VietCell và Excel, có một sheet 10 × 5 với ô tiêu đề gộp 5 cột, chữ tiếng Việt đủ dấu

#### Scenario: Trang không có bảng
- **GIVEN** trang chỉ có văn bản
- **WHEN** người dùng chọn Xuất sang Excel
- **THEN** hệ thống không tạo tệp và báo không tìm thấy bảng

### Requirement: Chuyển số kiểu Việt Nam thành giá trị số
Hệ thống SHALL chuyển chuỗi số viết theo kiểu Việt Nam (dấu chấm ngăn nghìn, dấu phẩy thập phân) thành giá trị số trong ô Excel.

#### Scenario: Số tiền có phần thập phân
- **GIVEN** ô bảng chứa `1.234.567,89`
- **WHEN** người dùng xuất bảng sang Excel
- **THEN** ô Excel tương ứng có giá trị số 1234567.89

### Requirement: Xuất bảng từ trang scan
Hệ thống SHALL nhận dạng chữ tiếng Việt cho bảng trên trang scan trước khi xuất, và đánh dấu ô có độ tin cậy thấp.

#### Scenario: Bảng scan
- **GIVEN** trang scan 300 dpi có một bảng 6 × 4
- **WHEN** người dùng chọn Xuất sang Excel
- **THEN** tệp `.xlsx` có bảng 6 × 4; các ô nhận dạng tin cậy thấp được tô màu để người dùng kiểm tra
