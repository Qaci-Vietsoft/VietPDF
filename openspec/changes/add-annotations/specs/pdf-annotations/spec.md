# Spec Delta: pdf-annotations

## Purpose

Cung cấp đầy đủ công cụ chú thích PDF chuẩn ISO 32000-2 (đánh dấu chữ, ghi chú, hình khối, vẽ tự do), bình luận theo luồng và lưu trữ an toàn trong PDF hoặc XFDF ở giai đoạn MVP.

## ADDED Requirements

### Requirement: Tạo và chỉnh sửa các loại chú thích cơ bản
Hệ thống SHALL hỗ trợ tạo, di chuyển, đổi màu/độ dày nét, đổi kích thước và xóa các loại chú thích: Highlight, Gạch chân, Gạch ngang, Sticky note, Hộp chữ, Hình khối cơ bản và Vẽ tự do (Ink).

#### Scenario: Đánh dấu văn bản và tạo ghi chú phản hồi
- **GIVEN** tài liệu PDF có lớp văn bản đang mở ở chế độ xem
- **WHEN** người dùng chọn công cụ Highlight kéo qua 1 dòng chữ và thêm 1 Sticky note trên cùng trang rồi nhấn Lưu
- **THEN** cả 2 chú thích xuất hiện đúng tọa độ trên trang, tồn tại trong mảng `/Annots` của trang sau khi đóng và mở lại tệp trong thời gian ≤ 1.000 ms.

### Requirement: Bình luận theo luồng và trạng thái kiểm duyệt
Hệ thống SHALL cho phép người dùng trả lời vào một chú thích có sẵn để tạo chuỗi hội thoại, đặt trạng thái kiểm duyệt (Accepted/Rejected/Completed…) và khóa/ẩn chú thích.

#### Scenario: Trả lời bình luận và đổi trạng thái theo luồng
- **GIVEN** một chú thích gốc đang tồn tại ở trang 2
- **WHEN** người dùng thêm 2 bình luận trả lời nối tiếp và đánh dấu trạng thái `Completed` cho chú thích gốc
- **THEN** giao diện hiển thị 2 phản hồi lồng dưới chú thích gốc theo đúng thứ tự thời gian và giữ nguyên trạng thái sau khi lưu tệp.

### Requirement: Lưu chú thích trong PDF và trao đổi qua XFDF
Hệ thống SHALL lưu chú thích trực tiếp vào tệp PDF và hỗ trợ xuất/nhập chú thích dưới định dạng XFDF để chia sẻ qua tệp ở bậc S1 (không cần máy chủ).

#### Scenario: Xuất XFDF và nhập sang bản PDF thứ hai
- **GIVEN** tệp PDF gốc có 5 chú thích (bao gồm cả bình luận trả lời)
- **WHEN** người dùng xuất chú thích ra tệp `.xfdf` rồi nhập tệp đó vào một bản sao chưa có chú thích của cùng tài liệu
- **THEN** toàn bộ 5 chú thích và các phản hồi kèm theo xuất hiện đúng trang và nội dung 100% ở bản sao sau khi nhập.
