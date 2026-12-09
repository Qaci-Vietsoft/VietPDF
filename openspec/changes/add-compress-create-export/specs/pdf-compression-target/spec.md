# Spec Delta: pdf-compression-target

## Purpose

Cho phép người dùng giảm dung lượng tệp PDF xuống dưới một ngưỡng dung lượng mục tiêu (như dưới 10 MB để nộp LMS) mà vẫn giữ nguyên lớp chữ tìm kiếm, bookmark, mã hóa và không bao giờ tạo tệp lớn hơn bản gốc.

## ADDED Requirements

### Requirement: Nén theo dung lượng mục tiêu và bảo toàn cấu trúc
Hệ thống SHALL cung cấp chế độ nén theo dung lượng mục tiêu (ví dụ `10 MB`) bằng cách lặp điều chỉnh tỷ lệ/chất lượng ảnh và tái nén luồng dữ liệu, giữ nguyên lớp văn bản, bookmark và mã hóa hiện có.

#### Scenario: Nén tệp PDF chứa ảnh xuống dưới 10 MB
- **GIVEN** một tệp PDF có kích thước `24 MB` chứa ảnh độ phân giải cao (≥ 300 ppi) kèm lớp văn bản tìm kiếm được và cây bookmark 5 mục
- **WHEN** người dùng chọn Nén với mục tiêu `≤ 10 MB`
- **THEN** tệp kết quả đạt dung lượng `≤ 10 MB`, giữ nguyên toàn bộ 5 bookmark, lớp văn bản vẫn tìm kiếm được 100% và thời gian xử lý trên tệp 24 MB không vượt quá 30 giây.

#### Scenario: Thông báo trung thực khi không thể đạt dung lượng mục tiêu
- **GIVEN** một tệp PDF toàn văn bản hoặc chỉ gồm ảnh đã nén tối đa có kích thước `12 MB` không thể giảm xuống dưới `2 MB` mà không làm hỏng khả năng đọc
- **WHEN** người dùng đặt mục tiêu `2 MB`
- **THEN** hệ thống thông báo rõ bằng tiếng Việt dung lượng tối ưu đạt được thực tế và để người dùng chọn lưu bản nhỏ nhất tìm được hoặc hủy.

### Requirement: Không tạo tệp đầu ra lớn hơn bản gốc
Hệ thống MUST so sánh dung lượng tệp sau khi nén với tệp gốc và không ghi đè hoặc xuất bản nén có dung lượng lớn hơn hay bằng bản gốc khi dùng chế độ giảm dung lượng một nút.

#### Scenario: Tệp đã tối ưu sẵn không bị làm phình dung lượng
- **GIVEN** tệp PDF kích thước `450 KB` đã được nén tối ưu trước đó
- **WHEN** người dùng chạy chức năng Giảm dung lượng tệp (Reduce File Size)
- **THEN** hệ thống phát hiện bản kết quả không nhỏ hơn bản gốc (`450 KB`), không ghi bản lớn hơn và thông báo bằng tiếng Việt rằng tệp đã tối ưu.
