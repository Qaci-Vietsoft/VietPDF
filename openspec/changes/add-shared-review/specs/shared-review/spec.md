# Spec Delta: shared-review

## Purpose

Cho phép nhiều người dùng VietPDF cùng góp ý một tài liệu và thấy bình luận của nhau.

## ADDED Requirements

### Requirement: Mời và đồng bộ bình luận
Hệ thống SHALL cho chủ tài liệu mời người khác bằng tài khoản Viet Dragon AI và đồng bộ bình luận, trả lời giữa những người tham gia.

#### Scenario: Hai người cùng góp ý
- **GIVEN** chủ tài liệu đã mời người dùng B vào đợt xem xét
- **WHEN** người dùng B thêm một bình luận tiếng Việt và có mạng
- **THEN** chủ tài liệu thấy bình luận của B kèm tên và thời gian sau khi đồng bộ

#### Scenario: Góp ý khi mất mạng
- **GIVEN** người dùng B đang trong đợt xem xét và mất mạng
- **WHEN** B thêm 2 bình luận rồi có mạng trở lại
- **THEN** 2 bình luận được gửi lên và hiển thị cho người tham gia khác, không bị trùng

### Requirement: Chỉ gửi dữ liệu khi người dùng chủ động
Hệ thống MUST chỉ gửi tài liệu hoặc bình luận lên máy chủ sau khi chủ tài liệu chủ động bắt đầu đợt xem xét, và hiển thị rõ dữ liệu nào được gửi.

#### Scenario: Mở tài liệu thường
- **GIVEN** người dùng mở một tài liệu chưa bắt đầu đợt xem xét
- **WHEN** người dùng thêm bình luận và lưu
- **THEN** không có dữ liệu nào được gửi lên máy chủ

### Requirement: Kết thúc đợt xem xét
Hệ thống SHALL cho chủ tài liệu kết thúc đợt xem xét; sau đó người tham gia không thêm bình luận được và chủ tài liệu lưu được tệp có đủ bình luận.

#### Scenario: Kết thúc và lưu
- **GIVEN** đợt xem xét có 6 bình luận của 3 người
- **WHEN** chủ tài liệu chọn Kết thúc đợt xem xét và lưu
- **THEN** tệp lưu chứa đủ 6 bình luận; người tham gia nhận thông báo đợt đã kết thúc và không thêm được bình luận mới
