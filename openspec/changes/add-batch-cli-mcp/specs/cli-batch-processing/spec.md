# Spec Delta: cli-batch-processing

## Purpose

Cho phép người dùng xử lý hàng loạt hàng chục tới hàng trăm tệp PDF trong một thư mục (gộp, nén, OCR, chuyển đổi) bằng giao diện dòng lệnh hoặc giao diện batch an toàn trên Windows, hỗ trợ tên tệp tiếng Việt và báo cáo lỗi tiếng Việt rõ ràng.

## ADDED Requirements

### Requirement: Xử lý hàng loạt theo thư mục bảo toàn đường dẫn và tệp gốc
Hệ thống SHALL hỗ trợ chạy tác vụ hàng loạt đệ quy trên một thư mục (bao gồm chuyển đổi ảnh → PDF, gộp và nén PDF, kể cả nén theo dung lượng mục tiêu) với đường dẫn tiếng Việt, giữ nguyên cấu trúc thư mục con ở thư mục đích và không bao giờ ghi đè tệp đầu vào hoặc tệp đầu ra đã tồn tại.

#### Scenario: Nén hàng loạt thư mục chứa tệp tiếng Việt và 1 tệp hỏng
- **GIVEN** thư mục nguồn chứa 5 tệp trong các thư mục con có tên tiếng Việt: `4` tệp PDF hợp lệ và `1` tệp `.pdf` bị hỏng cấu trúc
- **WHEN** người dùng chạy tác vụ batch nén vào một thư mục đích riêng (không chọn dừng khi gặp lỗi)
- **THEN** hệ thống nén thành công đúng `4` tệp hợp lệ vào đúng cấu trúc thư mục con tương ứng ở đích, bỏ qua an toàn `1` tệp hỏng và ghi báo cáo tổng kết tiếng Việt nêu rõ `4 thành công, 1 lỗi` kèm tên tệp hỏng; các tệp nguồn giữ nguyên 100%.

### Requirement: OCR hàng loạt tạo lớp chữ ẩn cho cả thư mục
Hệ thống SHALL cho phép chọn bước OCR trong tác vụ hàng loạt để tạo lớp chữ ẩn tìm kiếm được cho các trang chưa có chữ, bỏ qua trang đã có lớp chữ khi người dùng chọn, và giữ nguyên hình ảnh hiển thị của trang.

#### Scenario: OCR thư mục tệp scan
- **GIVEN** thư mục nguồn chứa `3` tệp PDF scan chỉ có ảnh (không có lớp chữ), tên tệp tiếng Việt
- **WHEN** người dùng chạy tác vụ batch với bước OCR vào một thư mục đích riêng
- **THEN** thư mục đích có đúng `3` tệp kết quả, mỗi trang có lớp chữ tìm kiếm được, hình ảnh trang khi hiển thị giống bản gốc, tệp nguồn giữ nguyên `SHA-256`, và báo cáo tổng kết tiếng Việt ghi `3 thành công, 0 lỗi`.

#### Scenario: Bỏ qua trang đã có lớp chữ
- **GIVEN** một tệp PDF gồm `2` trang đã có lớp chữ và `1` trang chỉ có ảnh
- **WHEN** người dùng chạy bước OCR với tùy chọn bỏ qua trang đã có chữ
- **THEN** chỉ trang chỉ có ảnh được OCR; nội dung chữ của `2` trang còn lại giữ nguyên như bản gốc.

#### Scenario: Thiếu dữ liệu ngôn ngữ OCR
- **GIVEN** người dùng chọn ngôn ngữ OCR mà máy chưa có dữ liệu nhận dạng
- **WHEN** người dùng chạy tác vụ batch có bước OCR
- **THEN** hệ thống không ghi tệp kết quả nào cho bước OCR, không thay đổi tệp nguồn và báo lỗi tiếng Việt nêu rõ ngôn ngữ còn thiếu.

### Requirement: Không ghi đè tệp đích khi chạy lại batch và thông báo tiếng Việt trên CLI
Hệ thống MUST kiểm tra va chạm tên tệp ở thư mục đầu ra trước khi ghi, từ chối ghi đè tệp đã có sẵn (hoặc tệp nguồn nếu trùng đường dẫn) và hiển thị thông báo hướng dẫn/báo cáo tóm tắt bằng tiếng Việt cho các lệnh batch của người dùng.

#### Scenario: Từ chối ghi đè tệp đầu ra đã tồn tại
- **GIVEN** thư mục đích đã có sẵn tệp `Báo cáo.pdf` trùng tên với một kết quả dự kiến của lệnh batch
- **WHEN** lệnh batch chạy tới tệp đó
- **THEN** hệ thống không ghi đè tệp `Báo cáo.pdf` có sẵn (`SHA-256` giữ nguyên) và ghi nhận cảnh báo trùng tệp vào nhật ký chạy batch bằng tiếng Việt.
