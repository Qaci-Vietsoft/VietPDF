# Spec Delta: cli-batch-processing

## Purpose

Cho phép người dùng xử lý hàng loạt hàng chục tới hàng trăm tệp PDF trong một thư mục (gộp, nén, chuyển đổi) bằng giao diện dòng lệnh hoặc giao diện batch an toàn trên Windows, hỗ trợ tên tệp tiếng Việt và báo cáo lỗi tiếng Việt rõ ràng.

## ADDED Requirements

### Requirement: Xử lý hàng loạt theo thư mục bảo toàn đường dẫn và tệp gốc
Hệ thống SHALL hỗ trợ chạy tác vụ hàng loạt đệ quy trên một thư mục (bao gồm chuyển đổi ảnh → PDF, gộp và nén PDF, kể cả nén theo dung lượng mục tiêu) với đường dẫn tiếng Việt, giữ nguyên cấu trúc thư mục con ở thư mục đích và không bao giờ ghi đè tệp đầu vào hoặc tệp đầu ra đã tồn tại.

#### Scenario: Nén hàng loạt thư mục chứa tệp tiếng Việt và 1 tệp hỏng
- **GIVEN** thư mục nguồn chứa 5 tệp trong các thư mục con có tên tiếng Việt: `4` tệp PDF hợp lệ và `1` tệp `.pdf` bị hỏng cấu trúc
- **WHEN** người dùng chạy tác vụ batch nén vào một thư mục đích riêng (không chọn dừng khi gặp lỗi)
- **THEN** hệ thống nén thành công đúng `4` tệp hợp lệ vào đúng cấu trúc thư mục con tương ứng ở đích, bỏ qua an toàn `1` tệp hỏng và ghi báo cáo tổng kết tiếng Việt nêu rõ `4 thành công, 1 lỗi` kèm tên tệp hỏng; các tệp nguồn giữ nguyên 100%.

### Requirement: Không ghi đè tệp đích khi chạy lại batch và thông báo tiếng Việt trên CLI
Hệ thống MUST kiểm tra va chạm tên tệp ở thư mục đầu ra trước khi ghi, từ chối ghi đè tệp đã có sẵn (hoặc tệp nguồn nếu trùng đường dẫn) và hiển thị thông báo hướng dẫn/báo cáo tóm tắt bằng tiếng Việt cho các lệnh batch của người dùng.

#### Scenario: Từ chối ghi đè tệp đầu ra đã tồn tại
- **GIVEN** thư mục đích đã có sẵn tệp `Báo cáo.pdf` trùng tên với một kết quả dự kiến của lệnh batch
- **WHEN** lệnh batch chạy tới tệp đó
- **THEN** hệ thống không ghi đè tệp `Báo cáo.pdf` có sẵn (`SHA-256` giữ nguyên) và ghi nhận cảnh báo trùng tệp vào nhật ký chạy batch bằng tiếng Việt.
