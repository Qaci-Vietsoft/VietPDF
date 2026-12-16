# Nhật ký thay đổi VietPDF

## 0.2.2 (17/12/2026)

Giao diện theo thiết kế VietSoft ("V-Launcher — layout desktop - VietPDF"), bật ở app desktop:

- Thanh điều hướng bên trái: Trang chủ, Công cụ, Tệp, Hỏi AI; Trợ giúp, Cài đặt ở dưới.
- Ribbon khi mở tài liệu: Xem, Chú thích, Chỉnh sửa, Trang, Biểu mẫu, Ký; In và nút Lưu.
- Ô tìm công cụ và lệnh trên thanh tiêu đề; thanh chuyển trang và phóng to dưới trang.
- Trang chủ: ô thả tệp nền hồng viền đứt (Tạo PDF mới, Mở tệp), 8 thẻ công cụ có dòng mô tả.
- Trợ lý AI dạng chat bên phải (gợi ý Tóm tắt tài liệu, Liệt kê số liệu chính, chip trang), vẫn giữ
  hộp thoại Trợ lý AI.

Xem `docs/design-vietsoft.md` cho phần thiết kế đã làm và chưa làm.

## 0.2.1 (16/12/2026)

- Trợ lý AI: VietSoft AI qua V-SDK (`fsdk::ai`, tài khoản VietSoft khi VietLauncher mở app), hoặc khóa API
  Claude, OpenAI, Gemini; trích dẫn `[Trang N]` bấm để tới trang.
- Sửa theo rà soát V-Eco: JavaScript/XFA tắt khi khởi động (có test), dữ liệu trong `FECO_APP_DATA_DIR`,
  giao diện không còn tên PdfCraft, V-Launcher đổi thành VietLauncher.
- Màu VietPDF #AC2548, Trang chủ và hộp thoại Trợ lý AI mới.
- Chia sẻ bình luận tiếng Việt qua XFDF; sửa lỗi mất chữ không dấu khi tìm trong một số PDF (hayro-cmap).
- Nén cả thư mục theo dung lượng (`--max-mb`), tổng kết tiếng Việt.
