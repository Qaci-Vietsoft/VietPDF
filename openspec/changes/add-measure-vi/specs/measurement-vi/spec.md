# Spec Delta: measurement-vi

## Purpose

Cho phép người dùng đo kích thước thật trên bản vẽ PDF.

## ADDED Requirements

### Requirement: Đo theo tỉ lệ bản vẽ
Hệ thống SHALL tính khoảng cách, chu vi và diện tích theo tỉ lệ bản vẽ người dùng đặt và hiển thị bằng đơn vị đã chọn.

#### Scenario: Đo khoảng cách tỉ lệ 1:100
- **GIVEN** bản vẽ tỉ lệ 1:100, người dùng đặt tỉ lệ 1:100 và đơn vị m
- **WHEN** người dùng đo một đoạn dài 50 mm trên giấy
- **THEN** kết quả hiển thị `5,00 m`

#### Scenario: Đo diện tích đa giác lõm
- **GIVEN** bản vẽ đã hiệu chỉnh tỉ lệ
- **WHEN** người dùng vẽ đa giác lõm quanh một phòng
- **THEN** diện tích hiển thị theo m² với dấu phẩy thập phân và khớp diện tích tính tay trong sai số 0,5%

#### Scenario: Chưa đặt tỉ lệ
- **GIVEN** bản vẽ chưa đặt tỉ lệ
- **WHEN** người dùng bắt đầu đo
- **THEN** hệ thống nhắc đặt tỉ lệ và đo theo đơn vị giấy (mm) cho tới khi đặt
