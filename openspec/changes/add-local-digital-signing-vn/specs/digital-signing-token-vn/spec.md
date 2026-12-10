# Spec Delta: digital-signing-token-vn

## Purpose

Cho phép người dùng ký số tài liệu PDF bằng chứng thư của CA Việt Nam lưu trên USB token.

## ADDED Requirements

### Requirement: Ký bằng chứng thư trên USB token
Hệ thống SHALL liệt kê chứng thư trên USB token (qua PKCS#11 hoặc kho chứng thư hệ điều hành), yêu cầu nhập PIN và tạo chữ ký PAdES B-B vào tài liệu.

#### Scenario: Ký thành công bằng token
- **GIVEN** USB token CA Việt Nam đã cắm, chứng thư còn hạn
- **WHEN** người dùng chọn Ký số, chọn chứng thư, nhập đúng PIN và lưu
- **THEN** tệp PDF có chữ ký PAdES B-B; mở bằng VietPDF và Adobe Acrobat đều báo chữ ký hợp lệ và tài liệu chưa bị sửa sau khi ký

#### Scenario: Nhập sai PIN
- **GIVEN** USB token đã cắm
- **WHEN** người dùng nhập sai PIN
- **THEN** hệ thống không ký, không thay đổi tệp, báo sai PIN bằng tiếng Việt và cho nhập lại; không lưu PIN xuống đĩa

#### Scenario: Rút token khi đang ký
- **GIVEN** người dùng đã nhập PIN và hệ thống đang ký
- **WHEN** USB token bị rút ra
- **THEN** hệ thống hủy thao tác ký, tệp gốc giữ nguyên và báo lỗi tiếng Việt

#### Scenario: Chứng thư hết hạn
- **GIVEN** chứng thư trên token đã hết hạn
- **WHEN** người dùng chọn chứng thư đó để ký
- **THEN** hệ thống không ký và báo chứng thư đã hết hạn kèm ngày hết hạn

### Requirement: Mẫu hiển thị chữ ký theo thể thức hành chính
Hệ thống SHALL vẽ phần hiển thị chữ ký gồm ảnh chữ ký (nếu có), họ tên, cơ quan và thời gian ký `dd/mm/yyyy HH:mm:ss` bằng chữ tiếng Việt đủ dấu.

#### Scenario: Hiển thị tên cơ quan có dấu
- **GIVEN** chứng thư có tên chủ thể `CÔNG TY CỔ PHẦN ĐẠI VIỆT`
- **WHEN** người dùng ký với mẫu hiển thị mặc định
- **THEN** khung chữ ký hiển thị đúng `CÔNG TY CỔ PHẦN ĐẠI VIỆT` và thời gian ký, không có `?`
