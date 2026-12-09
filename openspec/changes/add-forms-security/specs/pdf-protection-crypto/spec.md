# Spec Delta: pdf-protection-crypto

## Purpose

Bảo vệ tài liệu PDF bằng mật khẩu mở tệp, mật khẩu chủ sở hữu, phân quyền in/sao chép ở mức mã hóa AES-256 (hỗ trợ cả mật khẩu tiếng Việt có dấu) và bảo toàn mã hóa khi chỉnh sửa.

## ADDED Requirements

### Requirement: Mở tệp mã hóa và bảo toàn mã hóa khi lưu bản sửa
Hệ thống SHALL mở được tệp PDF mã hóa từ RC4 40-bit đến AES-256 khi nhập đúng mật khẩu và giữ nguyên mức mã hóa khi lưu các thay đổi hợp lệ (như thêm chú thích hoặc điền form nếu được cấp quyền).

#### Scenario: Lưu bản sửa trên tệp AES-256 vẫn giữ nguyên mã hóa
- **GIVEN** tệp PDF được mã hóa AES-256 với mật khẩu mở và cho phép thêm chú thích
- **WHEN** người dùng mở tệp bằng mật khẩu đúng, thêm 1 Sticky note và bấm Lưu
- **THEN** tệp PDF sau khi lưu vẫn yêu cầu đúng mật khẩu đó khi mở lại (kiểm tra bằng thao tác mở không mật khẩu bị từ chối 100%) và giữ nguyên chú thích vừa thêm.

### Requirement: Thiết lập mật khẩu mở, mật khẩu chủ sở hữu và phân quyền
Hệ thống SHALL cho phép đặt mật khẩu mở tài liệu, mật khẩu chủ sở hữu và bật/tắt quyền in, quyền sao chép nội dung bằng chuẩn mã hóa AES-256, bao gồm mật khẩu chứa ký tự tiếng Việt có dấu (NFC và NFD).

#### Scenario: Đặt mật khẩu tiếng Việt và kiểm chứng phân quyền cấm sao chép
- **GIVEN** một tệp PDF chưa mã hóa đang mở
- **WHEN** người dùng bảo vệ tệp bằng thuật toán `AES-256`, đặt mật khẩu mở chứa tiếng Việt (ví dụ `"MậtKhẩu@2026"` dạng NFC) và tắt quyền sao chép chữ
- **THEN** tệp mới mở được khi nhập chuỗi mật khẩu `"MậtKhẩu@2026"` (kể cả khi hệ thống nhập ở dạng NFD hoặc NFC) trong ≤ 1.000 ms, và khi mở ở quyền người dùng thường thì thao tác `Ctrl+C` bị chặn hoàn toàn.
