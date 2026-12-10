# Spec Delta: printing-and-safe-save

## Purpose

Bảo đảm người dùng in tài liệu ổn định trên Windows và macOS và dữ liệu biên tập không bao giờ bị hỏng hay mất trắng nhờ lưu tăng dần, ghi nguyên tử, tự lưu định kỳ và khôi phục sau sự cố.

## ADDED Requirements

### Requirement: In tài liệu và lưu thiết lập trang in trên Windows và macOS
Hệ thống SHALL mở hộp thoại in, cho phép chọn máy in, phạm vi trang, khổ giấy, hướng giấy, tỷ lệ co giãn và giữ lại lựa chọn của người dùng giữa các lần mở hộp thoại trong phiên làm việc.

#### Scenario: Lưu cấu hình trang in sau khi hủy và mở lại hộp thoại In
- **GIVEN** tài liệu PDF 5 trang đang mở trên Windows
- **WHEN** người dùng mở hộp thoại In, đổi khổ giấy sang `A4`, phạm vi trang `1-3`, sau đó hủy hoặc thực hiện in ra máy in ảo (`Microsoft Print to PDF`)
- **THEN** lệnh in hoàn tất không lỗi (khi bấm In) hoặc giữ nguyên cấu hình khổ giấy `A4` khi mở lại hộp thoại In ngay sau đó.

#### Scenario: In tài liệu tiếng Việt ra PDF trên macOS
- **GIVEN** tài liệu PDF 5 trang có chữ tiếng Việt đang mở trên macOS
- **WHEN** người dùng mở hộp thoại In, chọn phạm vi trang `1-3` và chọn lưu thành PDF trong hộp thoại in của hệ thống
- **THEN** tệp PDF tạo ra có đúng `3` trang và chữ tiếng Việt hiển thị đủ dấu như bản gốc.

### Requirement: Lưu tăng dần và ghi tệp nguyên tử có kiểm chứng
Hệ thống MUST dùng cơ chế ghi tệp tạm rồi đổi tên thay thế (atomic save), hỗ trợ lưu tăng dần (incremental save) cho tệp đã chỉnh sửa, và kiểm tra tệp ghi ra có thể mở hợp lệ trước khi thay thế tệp đích.

#### Scenario: Lưu nguyên tử khi xảy ra lỗi ghi giữa chừng
- **GIVEN** tệp PDF gốc hợp lệ kích thước 2 MB đang mở và có chỉnh sửa chưa lưu
- **WHEN** quá trình ghi tệp tạm gặp lỗi thiếu dung lượng đĩa hoặc bị ngắt giữa chừng
- **THEN** tệp PDF gốc trên đĩa vẫn giữ nguyên kích thước 2 MB và mở lại được bình thường, không bị cắt cụt hay hỏng cấu trúc.

### Requirement: Tự lưu định kỳ và khôi phục sau tắt đột ngột
Hệ thống SHALL tự động chụp bản sao khôi phục định kỳ tối đa mỗi 60 giây khi tài liệu có thay đổi chưa lưu và đề xuất khôi phục nguyên trạng ngay khi người dùng mở lại ứng dụng sau sự cố tắt đột ngột.

#### Scenario: Khôi phục tài liệu có chỉnh sửa sau khi quá trình bị chấm dứt đột ngột
- **GIVEN** tài liệu đang mở có ít nhất 1 thao tác xoay trang hoặc thêm ghi chú chưa bấm Lưu và đã qua chu kỳ tự lưu (≤ 60 giây)
- **WHEN** quá trình ứng dụng bị chấm dứt đột ngột và người dùng khởi động lại VietPDF
- **THEN** ứng dụng phát hiện bản khôi phục trong ≤ 2.000 ms, hỏi người dùng bằng tiếng Việt và khi đồng ý khôi phục sẽ mở lại tài liệu kèm đầy đủ chỉnh sửa trước lúc tắt.
