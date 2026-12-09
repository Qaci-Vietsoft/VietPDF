# Spec Delta: vietnamese-search-copy

## Purpose

Cho phép người dùng tìm kiếm văn bản tiếng Việt nhanh và chính xác kể cả khi nhập không dấu, đồng thời chọn và sao chép chữ từ PDF theo thứ tự đọc với đầu ra luôn được chuẩn hóa Unicode NFC.

## ADDED Requirements

### Requirement: Tìm kiếm văn bản thời gian thực và điều hướng kết quả
Hệ thống SHALL cung cấp thanh tìm nhanh (`Ctrl+F`) và bảng tìm kiếm nâng cao (`Ctrl+Shift+F`) tự động tìm theo từ khóa đang gõ, hiển thị tổng số kết quả, trích đoạn ngữ cảnh và cho phép chuyển tới/lui giữa từng kết quả khớp.

#### Scenario: Tìm kiếm xuyên trang trên thanh tìm nhanh và bảng nâng cao
- **GIVEN** tài liệu PDF 50 trang chứa từ khóa mục tiêu xuất hiện 12 lần rải rác trên nhiều trang
- **WHEN** người dùng mở thanh tìm nhanh hoặc bảng tìm kiếm nâng cao và nhập từ khóa đó
- **THEN** hệ thống hiển thị đủ `12` kết quả khớp với thời gian hoàn tất cho các trang đã nạp ≤ 500 ms, tô sáng toàn bộ vị trí khớp và nhảy tới kết quả kế tiếp hoặc trước đó khi người dùng bấm nút điều hướng.

### Requirement: Tìm kiếm tiếng Việt không dấu và bất biến tổ hợp Unicode
Hệ thống MUST hỗ trợ tìm kiếm không dấu tiếng Việt trên cả thanh tìm nhanh và bảng tìm kiếm nâng cao, sao cho truy vấn không dấu khớp với văn bản có dấu ở cả dạng NFC và NFD (bao gồm các ký tự `đ`, `Đ`, `ă`, `â`, `ê`, `ô`, `ơ`, `ư` và 5 dấu thanh).

#### Scenario: Tìm cụm từ tiếng Việt không dấu trên nội dung NFC và NFD
- **GIVEN** trang PDF chứa đồng thời chuỗi `"Nguyễn Văn Đạt — Đường số 1"` ở dạng Unicode NFC và chuỗi `"Cộng hòa Xã hội"` ở dạng Unicode NFD (tách dấu tổ hợp)
- **WHEN** người dùng nhập truy vấn không dấu `"nguyen van dat"` hoặc `"duong so 1"` hoặc `"cong hoa xa hoi"` ở chế độ mặc định (không bật phân biệt dấu)
- **THEN** hệ thống tìm thấy đủ 100% các vị trí tương ứng (`"Nguyễn Văn Đạt"`, `"Đường số 1"`, `"Cộng hòa Xã hội"`) và tô sáng chính xác phạm vi ký tự gốc trên trang.

#### Scenario: Kết hợp tìm không dấu với tùy chọn Toàn từ (Whole words only)
- **GIVEN** trang PDF chứa các từ `"đang"`, `"đảng"`, `"đăng"` và `"đăng ký"`
- **WHEN** người dùng nhập `"dang"` và bật tùy chọn `Chỉ khớp toàn từ`
- **THEN** hệ thống khớp các từ đơn `"đang"`, `"đảng"`, `"đăng"` và phần từ `"đăng"` trong `"đăng ký"`, không khớp chuỗi con nằm giữa một từ khác như `"khẳng định"` (từ `"định"`).

### Requirement: Chọn chữ theo thứ tự đọc và sao chép chuẩn hóa Unicode NFC
Hệ thống MUST chọn văn bản theo đúng thứ tự đọc (kể cả bố cục nhiều cột) và chuẩn hóa mọi chuỗi sao chép sang dạng Unicode NFC trước khi ghi vào clipboard, áp dụng cho cả sao chép vùng chọn, sao chép toàn tài liệu (`Ctrl+A`, `Ctrl+C`) và bản sao plain text đi kèm rich copy.

#### Scenario: Sao chép văn bản PDF bị tách dấu NFD cho kết quả NFC
- **GIVEN** trang PDF chứa chuỗi NFD `"Tiếng Việt cộng hòa"` (mỗi nguyên âm mang dấu tách rời ở dạng combining diacritic, độ dài lớn hơn số ký tự dựng sẵn)
- **WHEN** người dùng quét chọn đoạn chữ đó (hoặc dùng chọn toàn tài liệu) và thực hiện lệnh Sao chép (`Ctrl+C`)
- **THEN** nội dung plain text ghi vào clipboard khớp 100% với chuỗi NFC `"Tiếng Việt cộng hòa"` (tổng số code point bằng đúng 19 ký tự dựng sẵn, không còn combining marks dư thừa).

#### Scenario: Tôn trọng quyền cấm sao chép của tài liệu được bảo vệ
- **GIVEN** tài liệu PDF được mã hóa và thiết lập cờ không cho phép trích xuất/sao chép nội dung
- **WHEN** người dùng thực hiện lệnh Sao chép (`Ctrl+C`) trên vùng văn bản đang chọn
- **THEN** hệ thống không ghi bất kỳ ký tự nào của tài liệu vào clipboard và hiển thị thông báo tiếng Việt giải thích tài liệu không cho phép sao chép.
