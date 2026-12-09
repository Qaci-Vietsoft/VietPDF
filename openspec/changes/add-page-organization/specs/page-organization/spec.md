# Spec Delta: page-organization

## Purpose

Cung cấp bộ công cụ sắp xếp, chỉnh sửa cấu trúc trang PDF, gộp và tách tệp chính xác mà không làm mất bookmark, liên kết, biểu mẫu hay chú thích, kèm lịch sử Undo/Redo đầy đủ.

## ADDED Requirements

### Requirement: Thao tác trang cơ bản và thay trang
Hệ thống SHALL cho phép xoay, xóa, chèn (trang trắng hoặc trang từ PDF khác), kéo thả sắp xếp lại, trích xuất và thay thế nội dung trang từ tệp khác trong lưới quản lý trang kèm hỗ trợ Undo/Redo.

#### Scenario: Thay trang giữ nguyên chú thích và hỗ trợ Undo
- **GIVEN** tài liệu A (5 trang) có 2 chú thích ở trang 3 và tài liệu B (2 trang)
- **WHEN** người dùng thực hiện Thay trang (Replace) trang 3 của tài liệu A bằng trang 1 của tài liệu B rồi bấm Undo
- **THEN** sau khi thay trang, nội dung trang 3 đổi sang trang 1 của B nhưng 2 chú thích ở trang 3 vẫn giữ nguyên; sau khi bấm Undo, nội dung trang 3 khôi phục 100% về bản gốc của A.

### Requirement: Gộp nhiều tệp giữ bookmark lồng nhau và tài nguyên
Hệ thống SHALL gộp từ 2 tệp PDF trở lên theo thứ tự chọn hoặc ghép xen kẽ, bảo toàn cấu trúc cây bookmark lồng nhau, liên kết nội bộ, trường form, layer và tệp đính kèm của các tệp nguồn.

#### Scenario: Gộp 3 tệp PDF có bookmark đa cấp
- **GIVEN** 3 tệp PDF (mỗi tệp có tối thiểu 2 cấp bookmark và tên tệp tiếng Việt)
- **WHEN** người dùng gộp cả 3 tệp thành một tệp đầu ra
- **THEN** tệp kết quả có tổng số trang bằng tổng số trang của 3 tệp nguồn, cây bookmark chứa đủ 3 nhánh tương ứng và mọi mục bookmark trỏ chính xác tới trang đích mới sau khi bù chỉ số trang.

### Requirement: Tách tài liệu theo số trang, điểm chọn, dung lượng hoặc bookmark
Hệ thống SHALL hỗ trợ tách tài liệu thành nhiều tệp theo mỗi $N$ trang, theo danh sách trang ngắt, theo ngưỡng dung lượng tối đa hoặc theo bookmark cấp cao nhất.

#### Scenario: Tách tài liệu 10 trang theo mỗi 3 trang
- **GIVEN** tệp PDF 10 trang đang mở
- **WHEN** người dùng chọn Tách mỗi `3` trang và lưu vào thư mục đích có tên tiếng Việt
- **THEN** hệ thống tạo ra đúng `4` tệp PDF hợp lệ có số trang lần lượt là `3, 3, 3, 1` trang trong thời gian ≤ 2.000 ms và không làm thay đổi tệp gốc.
