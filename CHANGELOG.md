# Nhật ký thay đổi VietPDF

## 0.2.6 (29/12/2026)

Bản dựng cho cả Windows, macOS và Linux; app không đổi so với 0.2.5:

- GitHub Actions (workflow Desktop release) tự dựng khi đẩy tag: `VietPDF-v0.2.6-windows-x64.zip`,
  `vietpdf-0.2.6-macos-aarch64.zip` và `.dmg` (Mac chip Apple), `VietPDF-v0.2.6-linux-x64.zip`, kèm
  `SHA256SUMS.txt`, và đăng lên trang phát hành.
- Mọi bản dựng đều có giao diện tiếng Việt (dừng nếu thiếu bản dịch).
- Bản macOS chưa được ký: lần đầu mở, bấm chuột phải vào VietPDF rồi chọn Open.

## 0.2.5 (28/12/2026)

Sửa các lỗi của đợt kiểm thử 25/12/2026 trên bản 0.2.4, và giao diện tiếng Việt mặc định:

- Giao diện mở ở tiếng Việt khi chưa chọn ngôn ngữ, kể cả trên Windows tiếng Anh và máy từng cài bản cũ
  (khóa cài đặt mới); Tùy chọn vẫn cho chọn Tự động hoặc English.
- Hủy hộp Đánh số Bates, Đầu trang và chân trang, Hình mờ, Nền không còn để lại mã Bates hay phạm vi trang
  cho lần mở sau.
- Báo mật khẩu sai bằng tiếng Việt.
- Hộp ký số: "chứng thư số" thay cho "Digital ID", ngày hết hạn dd/mm/yyyy, chứng thư hết hạn có nhãn "Đã hết
  hạn" và không được chọn sẵn.
- Dịch phần còn tiếng Anh: tooltip Tìm tiếp / Tìm lùi, tên trợ năng (hình thu nhỏ, thanh cuộn, thước…), dòng
  thành phần trong Giới thiệu, hộp Phím tắt ("Tóm tắt…"), hộp In ("(mặc định)"), tên tab "(trích xuất)", lỗi
  mở tệp không còn trên đĩa.
- Tooltip công cụ không còn lộ mã lệnh; nút bị tắt ghi đúng lý do; Thuộc tính trường nhắc chọn trường.
- Đám mây, Con dấu không còn nhãn "M5"; bỏ nhãn "Sẵn sàng" che tên công cụ; chân bảng Xóa nội dung nhạy cảm
  đọc được hai nút ("Xóa tất cả", "Áp dụng xóa"); tiêu đề mục hộp In không bị cắt; menu giữ dấu "&".
- Quét & OCR ghi đúng số trang hiện tại; chữ "Đ", "Ệ" trên con dấu nét đậm như các chữ khác.

## 0.2.4 (24/12/2026)

Sửa các lỗi của đợt kiểm thử toàn diện 24/12/2026 (116 test trên bản 0.2.3):

- JavaScript trong tài liệu tắt mặc định trên mọi máy, kể cả máy từng cài bản cũ (khóa cài đặt mới).
- Nén dưới dung lượng nhận mục tiêu dưới 1 MB (0,1 MB trở lên); tên tệp gợi ý "(đã nén)".
- Ô kiểm và nút radio hiện dấu tick / chấm khi tệp biểu mẫu để hình trạng thái rỗng.
- Ngày mặc định dd/mm/yyyy (Điền & Ký, Đầu trang và chân trang); dấu động ghi "tên, dd/mm/yyyy HH:mm".
- In: máy in mặc định khổ Letter thì VietPDF chọn A4.
- Con dấu mẫu tiếng Việt đủ dấu: ĐÃ DUYỆT, MẬT, ĐÃ NHẬN, ĐÃ XEM, ĐÃ SỬA, CHẤP THUẬN, TỪ CHỐI, KÝ TẠI ĐÂY…
- Dịch phần còn tiếng Anh: menu chế độ hiển thị trang, tooltip và tên trợ năng, bảng lệnh Ctrl+K, hộp Phím
  tắt, Tùy chọn, hộp khôi phục, thông báo in, lỗi phạm vi trang, tên tệp mặc định (Ảnh.pdf, Tệp kết hợp.pdf,
  "(trang 1-5)"), hộp trang, chứng thư số, thông báo thiếu VietWord; bỏ chữ "PDFCRAFT_MODELS", "GNOME".
- Chân bảng Xóa nội dung nhạy cảm không còn bị che ở cửa sổ hẹp.
- Ctrl+Y làm lại; "Áp dụng cho tất cả" khi thoát còn nhiều tệp chưa lưu; ô tìm trong bảng Bình luận; kéo để
  vẽ đường thẳng (Điền & Ký); thông báo Làm sạch kể rõ đã xóa gì; xem trước chữ ký gõ bằng phông viết tay;
  đầu khung chat AI chỉ đổi công cụ khi Lưu cấu hình.
- Giới thiệu ghi đúng phiên bản; trang Người đóng góp chỉ ghi Nguyễn Minh Trí.

## 0.2.3 (18/12/2026)

- **Refine UI AI** (theo giao diện AI của VietSlide, màu VietPDF): hộp Cấu hình Trợ lý AI xếp tài khoản AI
  trước (Claude Code, Codex, Gemini CLI, mỗi dòng có trạng thái và nút Cài đặt / Đăng nhập / Dùng), khóa API
  trong mục Tùy chọn khác, Kiểm tra kết nối, Hủy và Lưu cấu hình. Cài đặt tự cài công cụ bằng npm, tự cài
  Node.js bằng winget khi máy chưa có (Windows); Đăng nhập mở cửa sổ đăng nhập của công cụ, trình duyệt tự
  mở, VietPDF tự nhận khi đăng nhập xong. Khung chat có thẻ Kết nối AI một chạm / AI đã kết nối và nút cấu
  hình ở đầu khung.
- Trợ lý AI không cần khóa: dùng Claude Code, Codex hoặc Gemini CLI đã đăng nhập trên máy (nút Thiết lập
  tự động), chạy trong thư mục tạm rỗng, tắt công cụ đọc tệp và chạy lệnh của AI.
- Sửa chữ đỏ "First use of widget ID…" nhấp nháy ở thanh điều hướng trái khi gõ mật khẩu (Bảo vệ) hoặc khi
  hộp thoại đổi kích thước; dịch "Strength" thành "Độ mạnh".
- Bỏ các tùy chọn không có tác dụng trong bố cục VietPDF: ô chọn giao diện sáng/tối (thay bằng Chế độ hiển
  thị: Theo hệ thống, Sáng, Tối), phía bảng công cụ, phía thanh điều hướng, vị trí điều khiển chuyển trang,
  kiểm tra cập nhật khi khởi động (VietLauncher cập nhật app); ẩn các lệnh tương ứng khỏi Ctrl+K.

## 0.2.2 (17/12/2026)

Giao diện theo thiết kế VietSoft ("V-Launcher — layout desktop - VietPDF"), bật ở app desktop:

- Thanh điều hướng bên trái: Trang chủ, Công cụ, Tệp, Hỏi AI; Trợ giúp, Cài đặt ở dưới.
- Ribbon khi mở tài liệu: Xem, Chú thích, Chỉnh sửa, Trang, Biểu mẫu, Ký; In và nút Lưu.
- Ô tìm công cụ và lệnh trên thanh tiêu đề; thanh chuyển trang và phóng to dưới trang.
- Trang chủ: ô thả tệp nền hồng viền đứt (Tạo PDF mới, Mở tệp), 8 thẻ công cụ có dòng mô tả.
- Trợ lý AI dạng chat bên phải, song song với trang (gợi ý Tóm tắt tài liệu, Liệt kê số liệu chính,
  chip trang, Sao chép); câu trả lời hiển thị đậm/nghiêng/gạch đầu dòng, không còn ký tự `**`.
- Trợ lý AI theo phạm vi chốt: khóa API của bạn (Gemini mặc định, Claude, OpenAI) giữ trong kho bảo mật
  của máy (Windows Credential Manager, macOS Keychain), có Quên khóa; AI bên ngoài qua MCP. Bỏ VietSoft AI.
- Sửa lỗi "Khu neo không cho phép thay đổi đó với bảng này" với bố cục đã lưu từ bản cũ.
- Tiếng Việt đứng đầu danh sách ngôn ngữ; ẩn thanh công cụ nhanh trùng lặp.
- Gói macOS mang tên VietPDF (VietPDF.app, DMG và zip cho VietLauncher), build bằng tay qua workflow macOS.

Xem `docs/design-vietsoft.md` cho phần thiết kế đã làm và chưa làm.

## 0.2.1 (16/12/2026)

- Trợ lý AI: VietSoft AI qua V-SDK (`fsdk::ai`, tài khoản VietSoft khi VietLauncher mở app), hoặc khóa API
  Claude, OpenAI, Gemini; trích dẫn `[Trang N]` bấm để tới trang.
- Sửa theo rà soát V-Eco: JavaScript/XFA tắt khi khởi động (có test), dữ liệu trong `FECO_APP_DATA_DIR`,
  giao diện không còn tên PdfCraft, V-Launcher đổi thành VietLauncher.
- Màu VietPDF #AC2548, Trang chủ và hộp thoại Trợ lý AI mới.
- Chia sẻ bình luận tiếng Việt qua XFDF; sửa lỗi mất chữ không dấu khi tìm trong một số PDF (hayro-cmap).
- Nén cả thư mục theo dung lượng (`--max-mb`), tổng kết tiếng Việt.
