# Spec Delta: pdf-viewing

## Purpose

Cung cấp trải nghiệm mở, hiển thị, điều hướng, thu phóng và quản lý nhiều tab tài liệu PDF trên máy tính để bàn hoàn toàn offline, hỗ trợ đường dẫn tiếng Việt và chế độ đọc tối ưu.

## ADDED Requirements

### Requirement: Mở tệp PDF kể cả đường dẫn tiếng Việt
Hệ thống MUST mở và hiển thị trang đầu tiên của tệp PDF hợp lệ từ đĩa cục bộ (bao gồm đường dẫn và tên tệp chứa ký tự tiếng Việt có dấu trên Windows 10/11 x64 và macOS) mà không phụ thuộc kết nối mạng.

#### Scenario: Mở tệp PDF tên tiếng Việt trên Windows
- **GIVEN** tệp `Tài liệu hướng dẫn (mẫu) — số 01.pdf` (dung lượng ≤ 20 MB) nằm trong thư mục có tên tiếng Việt trên ổ đĩa cục bộ
- **WHEN** người dùng mở tệp bằng thao tác chọn tệp hoặc kéo thả vào cửa sổ ứng dụng
- **THEN** trang đầu tiên hiển thị đầy đủ nội dung trong thời gian ≤ 1.500 ms, tên tệp trên thanh tab giữ nguyên dấu tiếng Việt đúng dạng Unicode và không phát sinh yêu cầu mạng.

#### Scenario: Mở tệp tên tiếng Việt dạng tổ hợp (NFD) trên macOS
- **GIVEN** tệp `Báo cáo tổng kết.pdf` nằm trong thư mục có tên tiếng Việt trên macOS, tên tệp do hệ thống lưu ở dạng Unicode tổ hợp (NFD)
- **WHEN** người dùng mở tệp bằng thao tác chọn tệp, kéo thả vào cửa sổ ứng dụng hoặc mở từ Finder
- **THEN** trang đầu tiên hiển thị đầy đủ nội dung, tên tệp trên thanh tab hiển thị đủ dấu không bị tách dấu, và mục Tệp gần đây mở lại được đúng tệp đó.

#### Scenario: Từ chối tệp hỏng hoặc không phải PDF một cách an toàn
- **GIVEN** một tệp có phần mở rộng `.pdf` nhưng nội dung bị cắt cụt hoặc sai cấu trúc header
- **WHEN** người dùng mở tệp đó
- **THEN** ứng dụng không treo hoặc văng quá trình trong vòng 2.000 ms và hiển thị thông báo lỗi bằng tiếng Việt cho phép đóng thông báo để tiếp tục dùng các tab khác.

### Requirement: Chế độ hiển thị trang và quản lý nhiều tab
Hệ thống SHALL hỗ trợ chuyển đổi giữa chế độ cuộn liên tục, 1 trang, 2 trang và toàn màn hình, đồng thời mở và chuyển đổi đồng thời nhiều tài liệu trên các tab độc lập.

#### Scenario: Chuyển chế độ hiển thị vẫn giữ đúng trang đang đọc
- **GIVEN** tài liệu gồm tối thiểu 10 trang đang mở ở trang số 5 với mức thu phóng cố định 125%
- **WHEN** người dùng chuyển từ chế độ cuộn liên tục sang chế độ 2 trang hoặc 1 trang
- **THEN** khung nhìn tiếp tục hiển thị trang số 5 và mức thu phóng 125% được giữ nguyên trong thời gian phản hồi ≤ 200 ms.

#### Scenario: Mở nhiều tài liệu trên nhiều tab độc lập
- **GIVEN** người dùng mở đồng thời ít nhất 3 tệp PDF khác nhau trên cùng một cửa sổ
- **WHEN** người dùng chuyển qua lại giữa các tab
- **THEN** mỗi tab giữ nguyên vị trí trang, mức thu phóng và trạng thái chế độ xem của riêng tài liệu đó với độ trễ chuyển tab ≤ 100 ms.

### Requirement: Phóng to sâu và điều hướng theo ngữ cảnh
Hệ thống SHALL hỗ trợ phóng to sâu theo từng ô dựng hình, điều hướng qua bảng ảnh thu nhỏ (thumbnail), cây mục lục (bookmark) và hiển thị đúng nhãn trang (page label) của tài liệu.

#### Scenario: Phóng to sâu chi tiết trang PDF không tràn bộ nhớ
- **GIVEN** một trang PDF khổ A4 chứa bản vẽ hoặc văn bản mật độ cao đang mở
- **WHEN** người dùng phóng to lên mức ≥ 400% và kéo xem một vùng chi tiết
- **THEN** vùng đang xem được dựng sắc nét theo ô với thời gian cập nhật ≤ 500 ms và mức sử dụng RAM tăng thêm cho ô hiển thị ≤ 256 MB.

#### Scenario: Nhảy trang bằng bookmark, thumbnail và nhãn trang
- **GIVEN** tài liệu có cây bookmark tối thiểu 2 cấp và nhãn trang tùy chỉnh (ví dụ `i`, `ii`, `1`, `2`)
- **WHEN** người dùng chọn một mục trong panel bookmark, bấm một ô trong panel thumbnail hoặc nhập nhãn trang `ii` vào ô nhảy trang
- **THEN** khung nhìn cuộn chính xác tới trang đích tương ứng (chỉ số 1-based hoặc nhãn trang khớp) trong thời gian ≤ 200 ms.

### Requirement: Chế độ đọc tập trung và giao diện sáng tối
Hệ thống SHALL cung cấp chế độ đọc (Read mode) ẩn các thanh công cụ biên tập và hỗ trợ chuyển đổi giao diện giữa Sáng, Tối và Theo hệ thống.

#### Scenario: Chuyển đổi chế độ đọc và chủ đề giao diện
- **GIVEN** tài liệu đang mở ở giao diện mặc định
- **WHEN** người dùng bật chế độ đọc và chuyển chủ đề từ Sáng sang Tối qua menu hoặc thanh công cụ
- **THEN** toàn bộ khung cửa sổ, thanh trạng thái và nền khung đọc chuyển sang bảng màu tối tương ứng và đồng bộ trạng thái giữa menu và thanh công cụ trong ≤ 100 ms.
