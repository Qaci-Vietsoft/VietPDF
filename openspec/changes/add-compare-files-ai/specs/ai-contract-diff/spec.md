# Spec Delta: ai-contract-diff

## Purpose

Cho phép người dùng đọc nhanh các điều khoản bị thay đổi giữa hai bản hợp đồng.

## ADDED Requirements

### Requirement: AI tóm tắt điều khoản thay đổi
Hệ thống SHALL gửi cho nhà cung cấp AI đã cấu hình chỉ các đoạn khác nhau và ngữ cảnh gần, rồi hiển thị tóm tắt theo điều khoản kèm số trang của cả hai bản.

#### Scenario: Tóm tắt hợp đồng sửa hai điều
- **GIVEN** hai bản hợp đồng khác nhau ở Điều 5 và Điều 9
- **WHEN** người dùng chọn AI tóm tắt thay đổi
- **THEN** tóm tắt nêu Điều 5 và Điều 9 kèm số trang hai bản, gắn nhãn "do AI tạo"; dữ liệu gửi đi không chứa các điều không đổi

#### Scenario: Chưa cấu hình AI
- **GIVEN** người dùng chưa cấu hình nhà cung cấp AI
- **WHEN** người dùng chọn AI tóm tắt thay đổi
- **THEN** hệ thống không gửi dữ liệu và mở phần cài đặt Plug-in AI
