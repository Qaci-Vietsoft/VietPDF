# Spec Delta: pdf-compare-vi

## Purpose

Cho phép người dùng thấy chính xác chỗ khác nhau giữa hai bản PDF.

## ADDED Requirements

### Requirement: So sánh chữ tiếng Việt không báo nhầm dạng Unicode
Hệ thống SHALL chuẩn hóa NFC trước khi so sánh chữ, chỉ báo khác biệt về nội dung.

#### Scenario: Hai bản chỉ khác dạng Unicode
- **GIVEN** bản A lưu chữ dạng NFC, bản B cùng nội dung nhưng dạng NFD
- **WHEN** người dùng so sánh A và B
- **THEN** hệ thống báo hai bản giống nhau về chữ

#### Scenario: Sửa một con số
- **GIVEN** bản B đổi `30 ngày` thành `45 ngày` ở trang 4
- **WHEN** người dùng so sánh A và B
- **THEN** hệ thống báo đúng một thay đổi ở trang 4 của cả hai bản
