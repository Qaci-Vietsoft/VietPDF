# Giao diện theo thiết kế VietSoft

Nguồn: bản thiết kế "V-Launcher — layout desktop - VietPDF" (11 màn) và design system VietSoft
(`07-system design/VietSoft.zip`, màu VietPDF #AC2548, logo `assets/Apps/VietPDF.svg`).

Bố cục mới chỉ bật ở app desktop (`PdfCraftApp::vietpdf_layout`, đặt trong
`apply_desktop_settings`). Bộ test của khung craft vẫn chạy trên bố cục gốc; bố cục VietPDF có test
riêng trong `crates/ui-egui/tests/it/ai_assistant.rs` (`the_vietpdf_*`, `the_ai_chat_panel_*`).

## Đã làm

| Màn trong thiết kế | Trong VietPDF | Mã |
|---|---|---|
| Màu, logo | Theme `vietpdf.crimson` (nhấn #AC2548, bản tối #E2577B), logo đúng tệp SVG | `src/vietpdf_theme.json`, `app.rs` |
| Trang chủ | Tiêu đề, dòng ngoại tuyến · riêng tư, ô thả tệp nền hồng viền đứt (Tạo PDF mới, Mở tệp), 8 thẻ công cụ có mô tả | `home.rs` (`vietpdf_drop_zone`, `vietpdf_tools`) |
| Thanh điều hướng | Trang chủ, Công cụ, Tệp, Hỏi AI; Trợ giúp, Cài đặt ở dưới; mục đang chọn màu đỏ | `chrome/vietpdf_shell.rs` (`nav_rail`) |
| Đọc và tìm | Ribbon Xem, Chú thích, Chỉnh sửa, Trang, Biểu mẫu, Ký; In, Lưu; tìm kiếm trên thanh tiêu đề; thanh trang dưới trang | `chrome/vietpdf_shell.rs` (`ribbon`, `page_bar`), `chrome.rs` |
| Hỏi AI trong panel | Panel chat bên phải: lịch sử hỏi đáp, chip trang, gợi ý Tóm tắt tài liệu và Liệt kê số liệu chính, dịch vụ đang dùng và nút Đổi | `workflows/ai_assistant.rs` (`panel`) |
| Modal Trợ lý AI | Tên tệp, dịch vụ theo hàng, khóa và mô hình cạnh nhau, thẻ câu trả lời, nhãn AI | `workflows/ai_assistant.rs` (`show`) |
| Ký, Sắp xếp trang, Bình luận, Dấu trang | Dùng panel và công cụ có sẵn, trong khung mới | |

## Chưa làm và lý do

| Phần | Lý do |
|---|---|
| Thanh trang **nổi** bo tròn trên trang | Thanh trang là một hàng dưới trang (slot của khung craft). Vẽ nổi trên trang cần sửa lớp canvas, rủi ro với các thao tác kéo, chọn trên trang. |
| Logo VietPDF ở góc thanh tiêu đề thay nút Trang chủ | Nút Trang chủ của thanh tiêu đề thuộc khung craft; đã có Trang chủ trên thanh điều hướng. |
| Danh sách Gần đây dạng bảng (số trang, thời gian, menu …) | Khung craft (`StartScreen`) vẽ danh sách; thay toàn bộ cần viết lại màn Gần đây và Thư mục. |
| Cột biểu tượng bên phải đúng bộ biểu tượng trong thiết kế | Dùng cột panel có sẵn (Bình luận, Dấu trang, Trang…); thứ tự và biểu tượng của khung craft. |
| Font Be Vietnam Pro, nền ấm #FAF9F5 | Font giao diện là bộ font của craft-fonts (đủ dấu tiếng Việt); đổi font cần đóng gói và kiểm lại toàn bộ đo chữ. |
| Chế độ tối đúng từng mã màu của thiết kế | Theme có bản tối (nhấn #E2577B); các màu khác theo bản tối của theme graphite. |
| Tab "Tệp" mở màn quản lý tệp | Nút Tệp mở hộp thoại mở tệp; thiết kế chưa có màn Tệp riêng trong bộ 11 màn. |
