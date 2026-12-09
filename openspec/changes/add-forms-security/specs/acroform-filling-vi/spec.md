# Spec Delta: acroform-filling-vi

## Purpose

Cho phép người dùng điền đầy đủ các loại trường biểu mẫu AcroForm trên PDF với giá trị tiếng Việt có dấu được hiển thị và nhúng font chuẩn xác, không bị biến thành ký tự `?`.

## ADDED Requirements

### Requirement: Điền đầy đủ các loại trường AcroForm
Hệ thống SHALL hỗ trợ nhập, chọn, chuyển trường bằng phím `Tab` và lưu giá trị cho mọi loại trường AcroForm (ô văn bản, hộp kiểm, nút radio, danh sách thả xuống, danh sách chọn) cũng như hiển thị vị trí trường chữ ký có sẵn.

#### Scenario: Điền liên hoàn các loại trường trong biểu mẫu
- **GIVEN** tệp PDF biểu mẫu chứa tối thiểu 1 ô văn bản, 1 hộp kiểm, 1 nhóm radio và 1 danh sách thả xuống
- **WHEN** người dùng điền giá trị cho từng trường, chuyển qua lại bằng phím `Tab` và lưu tệp
- **THEN** tất cả 4 giá trị được ghi vào trường `/V` tương ứng, giữ nguyên trạng thái sau khi đóng và mở lại tệp trong ≤ 1.000 ms.

### Requirement: Nhúng font tiếng Việt có dấu khi vẽ appearance trường form
Hệ thống MUST nhúng hoặc dùng font hỗ trợ đầy đủ tiếng Việt có dấu khi tạo appearance stream cho giá trị trường form có ký tự ngoài WinAnsi, không được thay chữ tiếng Việt bằng ký tự `?`.

#### Scenario: Điền họ tên và địa chỉ tiếng Việt vào ô chữ AcroForm
- **GIVEN** biểu mẫu AcroForm có ô văn bản mặc định dùng `/DA` Helvetica (WinAnsi)
- **WHEN** người dùng nhập `"Nguyễn Thị Ánh Tuyết — Phố Huế, Đống Đa"` và lưu tệp
- **THEN** hình ảnh hiển thị trong ô form trên VietPDF và tệp PDF xuất ra không chứa ký tự `?`, toàn bộ chữ có dấu đọc được nguyên vẹn và trích xuất `/V` khớp 100% chuỗi NFC gốc.
