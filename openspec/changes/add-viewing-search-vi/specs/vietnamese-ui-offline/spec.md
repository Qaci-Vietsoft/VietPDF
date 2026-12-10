# Spec Delta: vietnamese-ui-offline

## Purpose

Bảo đảm giao diện VietPDF hiển thị tiếng Việt hoàn chỉnh và rõ dấu trên Windows 10/11 x64 và macOS, vận hành offline hoàn toàn không kiểm tra cập nhật hay gửi telemetry lúc khởi động, và mang nhận diện thương hiệu VietPDF độc lập.

## ADDED Requirements

### Requirement: Phủ kín catalog giao diện tiếng Việt và hiển thị đủ dấu
Hệ thống MUST cung cấp bản dịch tiếng Việt (`vi`) cho 100% khóa chuỗi giao diện đang có trong bộ catalog (bao gồm menu, thanh công cụ, hộp thoại, bảng điều khiển, thông báo và các câu do tầng engine tạo ra) và hiển thị đúng mọi ký tự có dấu tiếng Việt không bị mất dấu hoặc ô vuông thay thế.

#### Scenario: Kiểm tra độ phủ catalog tiếng Việt đạt 100%
- **GIVEN** bản dựng ứng dụng VietPDF ở chế độ ngôn ngữ giao diện `Tiếng Việt (vi)`
- **WHEN** chạy kiểm tra thống kê chuỗi dịch (`i18n-report` và kiểm tra tính nhất quán catalog) trên toàn bộ giao diện nhóm Xem và tìm kiếm
- **THEN** số khóa giao diện còn thiếu bản dịch tiếng Việt là `0` (đạt 100% tổng khóa catalog) và mọi chuỗi có biến `{n}`, `{p}` giữ nguyên đúng tên placeholder.

#### Scenario: Hiển thị đầy đủ bộ chữ tiếng Việt trên giao diện desktop
- **GIVEN** ứng dụng đang mở trên Windows 10/11 x64 hoặc macOS ở ngôn ngữ `vi`
- **WHEN** người dùng mở menu, hộp thoại Cài đặt, thanh tìm kiếm và bảng Kết quả tìm kiếm
- **THEN** tất cả các ký tự đặc thù tiếng Việt (`ă`, `â`, `đ`, `ê`, `ô`, `ơ`, `ư` và 5 dấu thanh) hiển thị nguyên vẹn bằng phông chữ giao diện đi kèm, có `0` ký tự bị thay bằng ô vuông (tofu).

### Requirement: Vận hành offline mặc định và không gọi mạng khi khởi động
Hệ thống MUST tắt mặc định tính năng kiểm tra cập nhật tự động qua mạng khi khởi động và không gửi bất kỳ gói tin telemetry nào ra ngoài trong quá trình mở và đọc PDF.

#### Scenario: Khởi động ứng dụng ở chế độ offline hoàn toàn
- **GIVEN** cấu hình mặc định (lần chạy đầu tiên chưa có tùy chỉnh người dùng) trên máy Windows hoặc macOS không có kết nối Internet
- **WHEN** người dùng khởi động VietPDF và mở một tệp PDF cục bộ trong vòng 10 giây
- **THEN** ứng dụng khởi động thành công không hiển thị cảnh báo mất mạng, số yêu cầu mạng đi ra ngoài phát sinh là `0` và tùy chọn kiểm tra cập nhật khi khởi động ở trạng thái tắt (`false`).

### Requirement: Thay thế thương hiệu ArtCraft bằng nhận diện VietPDF
Hệ thống MUST gỡ bỏ tên, logo SVG và liên kết cộng đồng Discord của ArtCraft khỏi thanh tiêu đề, màn hình chính và hộp thoại Giới thiệu, thay bằng nhận diện VietPDF theo điều khoản giấy phép tài sản thương hiệu của upstream.

#### Scenario: Kiểm tra nhận diện thương hiệu trên giao diện chính và hộp thoại Giới thiệu
- **GIVEN** phiên bản VietPDF đã hoàn thiện Việt hóa và đổi thương hiệu
- **WHEN** người dùng quan sát thanh tiêu đề, màn hình chào mừng và mở hộp thoại Giới thiệu (`About`)
- **THEN** giao diện hiển thị tên `VietPDF` (kèm ghi nhận nguồn gốc `pdfcraft` bằng văn bản thuần theo giấy phép), không còn logo ArtCraft và không còn nút hoặc liên kết `Discord` trên thanh tiêu đề.
