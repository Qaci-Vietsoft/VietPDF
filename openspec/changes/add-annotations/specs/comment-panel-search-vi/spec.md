# Spec Delta: comment-panel-search-vi

## Purpose

Giúp người dùng rà soát nhanh số lượng lớn chú thích trong tài liệu thông qua bảng danh sách chú thích hỗ trợ lọc đa tiêu chí và tìm kiếm tiếng Việt không dấu.

## ADDED Requirements

### Requirement: Liệt kê và lọc danh sách chú thích
Hệ thống SHALL hiển thị bảng danh sách toàn bộ chú thích trong tài liệu kèm thông tin trang, loại, tác giả, thời gian, trạng thái và hỗ trợ lọc theo các tiêu chí này.

#### Scenario: Lọc chú thích theo loại và trạng thái
- **GIVEN** tài liệu có 10 chú thích gồm 4 Highlight, 3 Hộp chữ và 3 Sticky note (trong đó 2 chú thích có trạng thái `Completed`)
- **WHEN** người dùng mở bảng Chú thích và bật bộ lọc chỉ chọn loại `Hộp chữ` hoặc chỉ chọn trạng thái `Completed`
- **THEN** danh sách cập nhật trong ≤ 150 ms và hiển thị chính xác đúng `3` hoặc `2` mục tương ứng; bấm vào một mục sẽ cuộn ngay tới trang chứa chú thích đó.

### Requirement: Tìm kiếm tiếng Việt không dấu trong bảng chú thích
Hệ thống MUST hỗ trợ tìm kiếm không dấu tiếng Việt trên nội dung chú thích, bình luận trả lời, tên tác giả và trạng thái trong bảng danh sách chú thích.

#### Scenario: Tìm bình luận tiếng Việt có dấu bằng truy vấn không dấu
- **GIVEN** một chú thích ở trang 4 có phản hồi chứa cụm từ `"Đã kiểm tra phương án dự phòng"` do tác giả `"Trần Minh Tuấn"` tạo
- **WHEN** người dùng gõ `"phuong an du phong"` hoặc `"tran minh tuan"` vào ô tìm kiếm của bảng Chú thích
- **THEN** chú thích ở trang 4 xuất hiện trong danh sách kết quả khớp với thời gian phản hồi ≤ 200 ms.
