# Công việc triển khai (Tasks) — `fix-qa-findings-0-2-4`

> Nguồn: báo cáo kiểm thử 24/12/2026 (34 lỗi). Sửa lỗi: test tái hiện trước khi sửa ở chỗ có test đơn vị.

## 1. Lỗi mức Cao

- [x] 1.1 JavaScript tắt mặc định: lưu dưới khóa `javascript_enabled`, bỏ khóa cũ.
- [x] 1.2 Nén dưới dung lượng nhận số MB thập phân; tên tệp gợi ý tiếng Việt.

## 2. Lỗi chức năng

- [x] 2.1 Ô kiểm, nút radio: vẽ lại trạng thái bật có hình rỗng; test `an_on_state_whose_appearance_is_an_empty_stream_is_drawn`.
- [x] 2.2 Ngày `dd/mm/yyyy` mặc định (Điền & Ký, Đầu trang và chân trang, dấu động), khóa cài đặt mới.
- [x] 2.3 Khổ A4 khi máy in mặc định Letter.
- [x] 2.4 Chân bảng Xóa nội dung nhạy cảm: hai nút một hàng.
- [x] 2.5 Phiên bản 0.2.4; trang Người đóng góp chỉ ghi Nguyễn Minh Trí.

## 3. Tiếng Việt

- [x] 3.1 Nhãn lệnh dịch qua tiêu đề trạng thái lệnh; luồng mở tệp dùng ngôn ngữ giao diện; lỗi phạm vi trang của Trích xuất dịch.
- [x] 3.2 Con dấu tiếng Việt vẽ đủ dấu; dòng phụ `tên, dd/mm/yyyy HH:mm`.
- [x] 3.3 Catalog `vi`: chữ của framework, tên tệp, thông báo in, chứng thư số, hộp trang, OCR.

## 4. Lỗi nhỏ

- [x] 4.1 Ctrl+Y làm lại; "Áp dụng cho tất cả" khi thoát; ô tìm Bình luận; kéo vẽ đường thẳng; thông báo làm sạch; phông xem trước chữ ký; đầu khung chat AI.

## 5. Hồi quy và phát hành

- [x] 5.1 Test các crate đã sửa (forms, annot, engine, ui-egui) và `openspec validate --all --strict`.
- [ ] 5.2 Chạy lại bộ kiểm thử VietPDF-test-kit cho các test đã LỖI trên bản 0.2.4.
