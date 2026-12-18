# Hướng dẫn sử dụng VietPDF

VietPDF là trình xem và chỉnh sửa PDF tiếng Việt của VietSoft (Viện QACI). App chạy offline trên máy
bạn, không cần tài khoản. Chỉ Trợ lý AI gửi dữ liệu ra ngoài, và chỉ khi bạn bấm **Hỏi**.

## 1. Cài đặt và mở app

1. Mở **VietLauncher**, vào cửa hàng, tìm **VietPDF**, bấm **Cài đặt**.
2. Bấm **Mở** trong VietLauncher. VietLauncher cũng tự cập nhật và gỡ VietPDF.
3. Đổi ngôn ngữ giao diện: **Cài đặt** (góc dưới thanh bên trái) ▸ Ngôn ngữ. Tiếng Việt nằm đầu danh sách.
   Sáng/tối: **Cài đặt** ▸ Giao diện ▸ Chế độ hiển thị.

Yêu cầu: Windows 10/11 64-bit. Bản macOS đang được kiểm thử.

## 2. Làm quen với giao diện

| Vùng | Nội dung |
|---|---|
| Thanh điều hướng bên trái | **Trang chủ**, **Công cụ**, **Tệp**, **Hỏi AI**; ở dưới cùng là **Trợ giúp**, **Cài đặt** |
| Ribbon trên cùng (khi mở tệp) | Các thẻ **Xem**, **Chú thích**, **Chỉnh sửa**, **Trang**, **Biểu mẫu**, **Ký**; nút In và nút **Lưu** |
| Ô tìm trên thanh tiêu đề (Ctrl+K) | Tìm mọi công cụ và lệnh theo tên, gõ không dấu cũng được (`nen` ra "Nén") |
| Thanh dưới trang | Ô số trang, trang trước/sau, phóng to/thu nhỏ, xoay, toàn màn hình |
| Thanh biểu tượng bên phải | Bình luận, Dấu trang, Hình thu nhỏ, Lớp, Tệp đính kèm, Chữ ký, Thẻ, Trợ lý AI |

**Mở tệp:** trên **Trang chủ**, kéo thả tệp PDF vào ô màu hồng hoặc bấm **Mở tệp**. Mỗi tệp mở trong một
thẻ riêng trên thanh tiêu đề. Bấm **+ Mở…** để mở thêm tệp.

## 3. Xem và tìm kiếm

- **Tìm không dấu:** mở tìm kiếm (thẻ **Xem**, hoặc Ctrl+K rồi gõ `tim`) và gõ không dấu. Ví dụ
  `bach dang` tìm được "Bạch Đằng", `nguyen` tìm được "Nguyễn". Các kết quả được tô sáng trên trang.
- **Đi tới trang:** gõ số trang vào ô ở thanh dưới, hoặc bấm hình thu nhỏ ở thanh bên phải.
- **PDF scan chưa có lớp chữ:** chạy nhận dạng chữ (OCR) trước (Ctrl+K, gõ `ocr`), sau đó mới tìm và hỏi AI được.

## 4. Chú thích

Thẻ **Chú thích** có các công cụ tô sáng, gạch chân, ghi chú, hình vẽ và hộp chữ tiếng Việt có dấu.
Xem và trả lời bình luận ở thanh **Bình luận** bên phải. Để chia sẻ bình luận với người khác, xuất ra
tệp XFDF.

## 5. Điền biểu mẫu và ký

1. Thẻ **Biểu mẫu**: bấm vào ô trong biểu mẫu PDF để điền. Chữ có dấu hiển thị đầy đủ.
2. Thẻ **Ký** ▸ Chữ ký: gõ tên (ví dụ "Nguyễn Minh Trí"), chọn kiểu chữ, bấm **Áp dụng**.
3. Kéo chữ ký tới chỗ cần ký trên trang. Bấm **Khóa ngay** trên thanh thông báo để người khác không di
   chuyển được chữ ký.
4. Bấm **Lưu**.

## 6. Sắp xếp trang

Thẻ **Trang** (hoặc Ctrl+K, gõ `sap xep`) mở màn hình sắp xếp. Tại đây bạn kéo để đổi thứ tự trang;
xoay, xóa, chèn hoặc thay trang từ tệp khác; tách hoặc gộp tệp.

## 7. Nén, tạo PDF, xuất ảnh, bảo vệ

Tìm các công cụ này trong **Công cụ** trên thanh trái, hoặc bằng Ctrl+K:

- **Nén tệp:** chọn dung lượng mục tiêu, ví dụ dưới 10 MB để nộp cổng dịch vụ công.
- **Tạo PDF:** từ ảnh, hoặc từ tài liệu VietWord, VietCell, VietSlide (máy cần cài app tương ứng).
- **Xuất ảnh:** xuất từng trang thành PNG hoặc JPEG.
- **Bảo vệ:** đặt mật khẩu mở tệp (mã hóa AES-256) và giới hạn quyền in, sao chép.
- **In:** bấm nút máy in trên ribbon.

**An toàn:** JavaScript và XFA trong PDF tắt sẵn để mở tệp lạ không bị chạy mã. Bạn có thể bật lại
trong Cài đặt nếu tin nguồn tệp.

## 8. Trợ lý AI

1. Mở tài liệu, bấm **Hỏi AI** trên thanh trái. Khung chat mở bên phải, cạnh trang PDF, nên bạn vừa đọc
   vừa hỏi được. Bấm lại **Hỏi AI** để đóng.
2. **Lần đầu:** trên khung chat bấm **Thiết lập tự động** (dùng tài khoản AI đã đăng nhập trên máy), hoặc
   **Tùy chọn khác** để mở **Cấu hình Trợ lý AI**: chọn tài khoản AI, hoặc mở **Tùy chọn khác: khóa API**,
   chọn dịch vụ (Gemini, Claude hoặc OpenAI), dán khóa API, rồi bấm **Lưu cấu hình**.
3. Gõ câu hỏi, hoặc bấm gợi ý **Tóm tắt tài liệu** / **Liệt kê số liệu chính**, rồi bấm **Hỏi**.
4. Câu trả lời có chip **Trang N**: bấm vào để tới trang nguồn. Bấm **Sao chép** để chép câu trả lời,
   **Xóa** để bắt đầu cuộc trò chuyện mới.

**Lấy khóa API:**

| Dịch vụ | Trang lấy khóa |
|---|---|
| Gemini | aistudio.google.com (có gói miễn phí) |
| Claude | console.anthropic.com |
| OpenAI | platform.openai.com |

**Khóa và dữ liệu:**

- Khóa được giữ trong kho bảo mật của máy (Windows Credential Manager hoặc macOS Keychain), không ghi
  vào tệp cài đặt. Mở app lần sau không phải nhập lại.
- Muốn gỡ khóa khỏi máy: **Tùy chọn khác** ▸ **Tùy chọn khác: khóa API** ▸ **Quên khóa**.
- Mỗi lần hỏi, VietPDF chỉ gửi câu hỏi và tối đa 5 trang liên quan nhất. Mở app hay mở tệp không gửi gì.
- Câu trả lời do AI tạo. Hãy đối chiếu với trang được trích dẫn.

**Không có khóa API?** Dùng tài khoản Claude, ChatGPT hoặc Google: bấm **Tùy chọn khác** trên khung chat,
bấm **Cài đặt** cạnh công cụ (VietPDF tự cài, cả Node.js nếu máy chưa có), rồi **Đăng nhập** (trình duyệt
mở ra để bạn đăng nhập), rồi **Dùng** và **Lưu cấu hình**. Lần sau chỉ cần **Thiết lập tự động**. Chi
tiết xem [ai-assistant.md](ai-assistant.md).

**Dùng AI bên ngoài (Claude, Gemini, GPT) qua MCP**, dành cho người dùng kỹ thuật: chạy
`pdfcraft-cli mcp --root <thư mục>` (cài theo [mcp.md](mcp.md)). AI chỉ đọc và ghi được tệp trong thư
mục đó.

## 9. Lưu tệp

Bấm **Lưu** (Ctrl+S) để ghi đè tệp, hoặc chọn Lưu thành ở mục **Tệp** để lưu thành tệp mới. Dấu chấm
cạnh tên tệp trên thẻ cho biết tệp còn thay đổi chưa lưu.

## 10. Gặp sự cố

| Hiện tượng | Cách xử lý |
|---|---|
| Không tìm được chữ trong bản scan | Chạy OCR trước |
| AI báo lỗi khóa | Kiểm tra lại khóa trong **Tùy chọn khác** (nút **Kiểm tra kết nối**), hoặc chọn dịch vụ khác |
| Tạo PDF từ VietWord/VietCell/VietSlide không được | Cài app tương ứng qua VietLauncher |
| Báo lỗi hay góp ý | Gửi PIC Nguyễn Minh Trí (Viện QACI), kèm ảnh màn hình |
