# Spec Delta: annotation-vietnamese-font

## Purpose

Bảo đảm mọi chú thích chứa văn bản hiển thị trên trang (đặc biệt là hộp chữ và callout) nhúng đầy đủ font tiếng Việt có dấu vào appearance stream để không bị mất dấu hoặc biến thành ký tự thay thế khi mở trên trình đọc PDF khác.

## ADDED Requirements

### Requirement: Nhúng font tiếng Việt có dấu cho hộp chữ
Hệ thống MUST nhúng tập con font (kèm ánh xạ `ToUnicode`) hỗ trợ đầy đủ tiếng Việt có dấu (bao gồm `đ`, `Đ`, `ă`, `â`, `ê`, `ô`, `ơ`, `ư` và 5 dấu thanh ở cả NFC/NFD) vào appearance stream (`/AP /N`) của hộp chữ, không thay ký tự ngoài WinAnsi bằng `?` hoặc từ chối ghi.

#### Scenario: Tạo hộp chữ tiếng Việt và kiểm tra xuất ra trình đọc chuẩn
- **GIVEN** trang PDF trắng đang mở trong VietPDF
- **WHEN** người dùng tạo một hộp chữ (Text box) có nội dung `"Đề nghị chỉnh sửa mục 3 — Phương án tối ưu hóa (đợt 1)"` và lưu tệp PDF
- **THEN** tệp PDF lưu ra có chứa stream `/AP /N` và font nhúng hợp lệ cho toàn bộ chuỗi, không có ký tự `?` thay thế nào, và văn bản trích xuất lại từ appearance/contents khớp 100% chuỗi gốc sau khi chuẩn hóa NFC.

#### Scenario: Tự động xuống dòng chính xác với chữ có dấu trong hộp chữ
- **GIVEN** một hộp chữ có chiều rộng cố định 180 pt chứa đoạn văn tiếng Việt dài 3 dòng có dấu thanh xếp chồng (ví dụ `ệ`, `ự`, `ở`, `ẫ`)
- **WHEN** hệ thống tính toán ngắt dòng và chiều cao vùng chứa
- **THEN** chiều cao dòng và lề trên/dưới bao trọn các dấu thanh trên cùng và nét móc dưới cùng, có `0` dấu bị cắt xén khỏi khung hộp chữ.
