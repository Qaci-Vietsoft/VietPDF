# Spec Delta: qa-findings-vi

## Purpose

Giữ các hành vi mặc định an toàn và quen thuộc với người dùng Việt Nam mà đợt kiểm thử 24/12/2026 kiểm tra.

## ADDED Requirements

### Requirement: JavaScript tắt mặc định
Hệ thống SHALL khởi động với JavaScript trong tài liệu bị tắt, kể cả khi tệp cài đặt của bản trước 0.2.1 còn ghi `javascript = true`, cho tới khi người dùng tự bật trong Tùy chọn.

#### Scenario: Máy từng cài bản cũ
- **GIVEN** tệp cài đặt có khóa `javascript = true` do bản cũ ghi
- **WHEN** người dùng mở VietPDF 0.2.4 và vào Tùy chọn ▸ JavaScript
- **THEN** ô "Bật Acrobat JavaScript" không được đánh dấu

### Requirement: Nén dưới dung lượng nhận mục tiêu dưới 1 MB
Hệ thống SHALL nhận dung lượng mục tiêu có phần thập phân từ 0,1 MB và MUST báo cho người dùng khi bản nén không đạt mục tiêu trước khi hỏi nơi lưu.

#### Scenario: Mục tiêu 0,2 MB không đạt
- **GIVEN** tệp 257,7 KB không nén được dưới 230 KB
- **WHEN** người dùng chọn Nén dưới dung lượng với mục tiêu 0,2 MB
- **THEN** hệ thống báo không đạt mục tiêu và cho chọn lưu bản 230 KB hoặc hủy

### Requirement: Ô kiểm hiện dấu khi được đánh dấu
Hệ thống SHALL vẽ dấu tick của ô kiểm và chấm của nút radio đang bật khi hình của trạng thái bật trong tệp là luồng rỗng.

#### Scenario: Biểu mẫu trỏ mọi trạng thái vào một luồng rỗng
- **GIVEN** ô kiểm `agree` có `/AS /Yes` và cả `/Yes`, `/Off` trỏ tới cùng một luồng rỗng
- **WHEN** tài liệu được hiển thị
- **THEN** ô kiểm hiện dấu tick, còn nút radio đang tắt vẫn để trống

### Requirement: Ngày và khổ giấy theo thói quen Việt Nam
Hệ thống SHALL dùng ngày `dd/mm/yyyy` mặc định cho Điền & Ký, Đầu trang và chân trang, dấu động, và MUST chọn khổ A4 khi máy in mặc định khổ Letter mà người dùng chưa chọn khổ giấy.

#### Scenario: Thêm ngày bằng Điền & Ký
- **GIVEN** người dùng chưa từng chọn định dạng ngày
- **WHEN** người dùng đặt Ngày lên trang vào ngày 24/12/2026
- **THEN** trang hiện `24/12/2026`

#### Scenario: In ra Microsoft Print to PDF
- **GIVEN** máy in Microsoft Print to PDF có khổ mặc định Letter
- **WHEN** người dùng mở hộp In lần đầu
- **THEN** khổ giấy được chọn là A4

### Requirement: Con dấu mẫu tiếng Việt
Hệ thống SHALL in chữ tiếng Việt lên con dấu mẫu ("ĐÃ DUYỆT", "MẬT", "ĐÃ NHẬN", "ĐÃ XEM", "TỪ CHỐI", "KÝ TẠI ĐÂY"…) đủ dấu, không có `?`, và dòng phụ của dấu động có dạng `tên, dd/mm/yyyy HH:mm`.

#### Scenario: Đóng dấu Đã duyệt
- **GIVEN** tên người dùng là `Nguyễn Minh Trí`
- **WHEN** người dùng đóng dấu động Đã duyệt lúc 10:17 ngày 24/12/2026
- **THEN** dấu hiện `ĐÃ DUYỆT` và `Nguyễn Minh Trí, 24/12/2026 10:17` đủ dấu

### Requirement: Giao diện tiếng Việt ở các chỗ đã kiểm
Hệ thống SHALL hiển thị bằng tiếng Việt nhãn lệnh (menu chế độ hiển thị trang, tooltip, bảng lệnh), các thông báo tạo ở luồng nền (thiếu VietWord), hộp Phím tắt, Tùy chọn, hộp khôi phục, tên tệp mặc định và thông báo in khi giao diện là Tiếng Việt.

#### Scenario: Menu chế độ hiển thị trang
- **GIVEN** giao diện là Tiếng Việt
- **WHEN** người dùng mở nút chế độ hiển thị trang ở thanh dưới
- **THEN** các mục hiện "Một trang", "Hai trang"…, không còn "Single page"

#### Scenario: Mở tệp Word khi chưa cài VietWord
- **GIVEN** máy chưa cài VietWord và giao diện là Tiếng Việt
- **WHEN** người dùng mở tệp `.docx`
- **THEN** thông báo lỗi bằng tiếng Việt
