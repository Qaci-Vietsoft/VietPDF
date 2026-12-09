# Spec Delta: ai-local-rag-qa

## Purpose

Thực hiện tóm tắt tài liệu và hỏi đáp tiếng Việt trên nội dung PDF bằng cách tìm kiếm lọc trang liên quan trên máy trước rồi chỉ gửi phần liên quan lên mô hình AI, trả về câu trả lời có dẫn số trang chính xác.

## ADDED Requirements

### Requirement: Tìm kiếm trên máy trước và giới hạn số trang gửi đi
Hệ thống MUST trích xuất và chấm điểm mức độ liên quan từng trang ngay trên máy (hỗ trợ tiếng Việt không dấu và có dấu) trước khi gọi AI, chỉ gửi tối đa số trang liên quan nằm trong giới hạn ngữ cảnh đã cấu hình (mặc định ≤ 5 trang cho mỗi câu hỏi).

#### Scenario: Tài liệu 100 trang chỉ gửi các trang khớp từ khóa hỏi đáp
- **GIVEN** tài liệu PDF 100 trang đang mở, trong đó chỉ trang `18` và trang `42` nhắc tới `"hạn mức bảo lãnh"`
- **WHEN** người dùng đặt câu hỏi `"Hạn mức bảo lãnh là bao nhiêu?"` trên bảng Trợ lý AI
- **THEN** hệ thống lọc cục bộ trên máy trong ≤ 1.000 ms, gói dữ liệu gửi tới nhà cung cấp AI chỉ chứa nội dung trang `18` và `42` (tổng số trang gửi đi `≤ 5` trang, không gửi toàn bộ 100 trang).

### Requirement: Tóm tắt và hỏi đáp kèm trích dẫn số trang bấm được
Hệ thống SHALL trình bày câu trả lời bằng tiếng Việt kèm ít nhất một thẻ trích dẫn số trang (1-based) trỏ tới các trang nguồn đã dùng, và điều hướng khung nhìn PDF tới đúng trang đó khi người dùng bấm vào trích dẫn.

#### Scenario: Bấm vào trích dẫn số trang nhảy tới trang nguồn
- **GIVEN** mô hình AI trả về câu trả lời kèm trích dẫn `[Trang 18]` cho câu hỏi của người dùng khi khung nhìn đang ở trang 1
- **WHEN** người dùng bấm vào thẻ `[Trang 18]`
- **THEN** khung nhìn PDF cuộn chính xác tới trang `18` trong thời gian ≤ 200 ms.
