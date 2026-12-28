# Spec Delta: qa-findings-0-2-5

## Purpose

Giữ các hành vi và chữ hiển thị mà đợt kiểm thử VietPDF 0.2.4 ngày 25/12/2026 kiểm tra.

## ADDED Requirements

### Requirement: Hủy hộp dấu trang không để lại thay đổi
Hệ thống SHALL trả lại nội dung các hộp Đầu trang và chân trang, Đánh số Bates, Hình mờ, Nền như trước khi mở khi người dùng bấm Hủy, nhấn Esc hoặc đóng hộp; chỉ khi bấm OK thì nội dung đã nhập MUST được giữ cho lần mở sau.

#### Scenario: Hủy Đánh số Bates
- **GIVEN** ô chân trang phải của hộp Đầu trang và chân trang đang trống
- **WHEN** người dùng mở Đánh số Bates, bấm Hủy, rồi mở Đầu trang và chân trang
- **THEN** ô chân trang phải vẫn trống, không có `<<Bates Number#6#1##>>`

#### Scenario: Hủy sau khi gõ chữ
- **GIVEN** người dùng mở Hình mờ và đổi phạm vi trang thành `2-3`
- **WHEN** người dùng bấm Hủy rồi mở Nền
- **THEN** phạm vi trang của hộp Nền là giá trị trước khi mở Hình mờ

#### Scenario: Bấm OK ở Đánh số Bates
- **GIVEN** một tài liệu 3 trang đang mở
- **WHEN** người dùng mở Đánh số Bates và bấm OK
- **THEN** các trang có số Bates, và lần mở sau hộp vẫn hiện mã Bates đã dùng

### Requirement: Thông báo mật khẩu bằng tiếng Việt
Hệ thống SHALL báo "Mật khẩu không đúng. Hãy thử lại." khi người dùng nhập sai mật khẩu mở tệp hoặc mật khẩu quyền, và MUST cho nhập lại.

#### Scenario: Nhập sai mật khẩu mở tệp
- **GIVEN** giao diện là Tiếng Việt và tệp được bảo vệ bằng mật khẩu
- **WHEN** người dùng nhập mật khẩu sai
- **THEN** hộp mật khẩu vẫn mở và hiện "Mật khẩu không đúng. Hãy thử lại."

### Requirement: Tooltip và tên trợ năng tiếng Việt
Hệ thống SHALL hiển thị tooltip và tên trợ năng bằng tiếng Việt khi giao diện là Tiếng Việt, gồm nút tìm tiếp, tìm lùi, nút về tất cả công cụ, nút cỡ hình thu nhỏ, thanh cuộn và ô góc trong hộp tham số; tooltip công cụ MUST NOT hiện mã lệnh nội bộ.

#### Scenario: Rê chuột nút mũi tên trong ô tìm
- **GIVEN** giao diện là Tiếng Việt và thanh tìm đang mở
- **WHEN** người dùng rê chuột lên nút mũi tên xuống
- **THEN** tooltip là "Tìm tiếp (Ctrl+G)", không còn "Find Next"

#### Scenario: Rê chuột công cụ Thuộc tính trường
- **GIVEN** bảng Chuẩn bị biểu mẫu đang mở
- **WHEN** người dùng rê chuột lên công cụ Thuộc tính trường
- **THEN** tooltip không chứa `form.field.properties`

### Requirement: Lý do nút bị tắt đúng với tình huống
Hệ thống SHALL ghi lý do đúng khi một lệnh bị tắt trong lúc đã có tài liệu đang mở, và MUST NOT ghi "Hãy mở một tài liệu trước" khi đã có tài liệu.

#### Scenario: Chưa có chế độ xem tiếp theo
- **GIVEN** một tài liệu đang mở và người dùng chưa quay lại chế độ xem nào
- **WHEN** người dùng rê chuột lên nút Chế độ xem tiếp theo
- **THEN** tooltip báo không có chế độ xem tiếp theo

#### Scenario: Thuộc tính trường khi chưa chọn trường
- **GIVEN** tài liệu có trường biểu mẫu và chưa trường nào được chọn
- **WHEN** người dùng chạy lệnh Thuộc tính trường
- **THEN** hệ thống báo "Hãy chọn một trường biểu mẫu trước"

### Requirement: Hộp ký số tiếng Việt và không chọn sẵn chứng thư hết hạn
Hệ thống SHALL gọi Digital ID là "chứng thư số" trong giao diện tiếng Việt, ghi ngày hết hạn dạng `dd/mm/yyyy`, gắn nhãn "Đã hết hạn" cho chứng thư đã quá ngày hết hạn, và MUST NOT chọn sẵn chứng thư hết hạn khi còn chứng thư dùng được và còn hạn.

#### Scenario: Có một chứng thư hết hạn và một chứng thư còn hạn
- **GIVEN** danh sách có chứng thư A hết hạn ngày 07/07/2026 đứng trước chứng thư B còn hạn, hôm nay là 25/12/2026
- **WHEN** người dùng mở hộp ký số
- **THEN** chứng thư B được chọn sẵn, chứng thư A có nhãn "Đã hết hạn" và ngày "07/07/2026"

#### Scenario: Chỉ có chứng thư hết hạn
- **GIVEN** danh sách chỉ có một chứng thư đã hết hạn
- **WHEN** người dùng mở hộp ký số
- **THEN** không chứng thư nào được chọn sẵn và chứng thư đó có nhãn "Đã hết hạn"

#### Scenario: Tiêu đề hộp
- **GIVEN** giao diện là Tiếng Việt
- **WHEN** người dùng mở hộp ký số
- **THEN** không còn chữ "Digital ID" trong hộp

### Requirement: Hộp Giới thiệu tiếng Việt
Hệ thống SHALL hiển thị dòng thành phần trong hộp Giới thiệu bằng tiếng Việt và MUST giữ tên giấy phép của biểu tượng và phông chữ (ISC, OFL).

#### Scenario: Mở Giới thiệu
- **GIVEN** giao diện là Tiếng Việt
- **WHEN** người dùng mở Trợ giúp ▸ Giới thiệu
- **THEN** không còn "Rendering:" hay "(bootstrap)", và dòng thành phần vẫn có "ISC" và "OFL"

### Requirement: Nút tìm tiếp và tìm lùi chạy được
Hệ thống SHALL chuyển tới kết quả tìm kế tiếp khi người dùng bấm nút mũi tên xuống trong thanh tìm, và tới kết quả trước khi bấm nút mũi tên lên.

#### Scenario: Bấm mũi tên xuống
- **GIVEN** thanh tìm đang ở "1 trên 3"
- **WHEN** người dùng bấm nút mũi tên xuống
- **THEN** bộ đếm thành "2 trên 3"

#### Scenario: Bấm mũi tên lên ở kết quả đầu
- **GIVEN** thanh tìm đang ở "1 trên 3"
- **WHEN** người dùng bấm nút mũi tên lên
- **THEN** bộ đếm thành "3 trên 3"

### Requirement: Thông báo và tên tệp tiếng Việt
Hệ thống SHALL dùng tiếng Việt cho tên tab của trang trích xuất, cho lỗi đọc, ghi tệp do hệ điều hành báo (không tìm thấy tệp, không có quyền, đĩa đầy…), cho các chữ của hộp Phím tắt và hộp In, và MUST giữ dấu "&" trong nhãn menu.

#### Scenario: Mở tệp không còn trên đĩa
- **GIVEN** giao diện là Tiếng Việt và mục Gần đây trỏ tới tệp đã bị xóa
- **WHEN** người dùng mở mục đó
- **THEN** thông báo bằng tiếng Việt, không còn "os error 2"

#### Scenario: Trích xuất trang
- **GIVEN** tài liệu `Báo cáo.pdf` đang mở
- **WHEN** người dùng trích xuất trang 1-3
- **THEN** tab mới tên "Báo cáo (trích xuất).pdf"

#### Scenario: Menu Đầu trang và chân trang
- **GIVEN** giao diện là Tiếng Việt
- **WHEN** người dùng mở menu chứa mục thêm đầu trang và chân trang
- **THEN** mục hiện "Thêm đầu trang & chân trang…"

#### Scenario: Hộp In
- **GIVEN** máy có máy in mặc định
- **WHEN** người dùng mở hộp In
- **THEN** tên máy in mặc định kèm "(mặc định)" và tiêu đề các mục hiện đủ chữ

### Requirement: Bảng công cụ đọc được
Hệ thống SHALL hiện đủ tên công cụ và nút trong bảng công cụ ở độ rộng mặc định, chỉ gắn nhãn trạng thái cho công cụ chưa dùng được, và MUST ghi "Đã lên kế hoạch" thay cho mã đợt nội bộ.

#### Scenario: Đám mây và Con dấu
- **GIVEN** tab Chú thích đang mở
- **WHEN** người dùng xem công cụ Đám mây và Con dấu
- **THEN** cả hai dùng được như các công cụ khác và không có nhãn "M5"

#### Scenario: Chân bảng Xóa nội dung nhạy cảm sau khi đánh dấu
- **GIVEN** bảng Xóa nội dung nhạy cảm đang mở ở độ rộng mặc định
- **WHEN** người dùng đánh dấu một vùng xóa
- **THEN** hai nút ở chân bảng đọc được đủ chữ và khác nhau

### Requirement: Số trang hiện tại đúng trong Quét & OCR
Hệ thống SHALL ghi số trang hiện tại (đánh số từ 1) trong lựa chọn "Trang hiện tại" của hộp Quét & OCR.

#### Scenario: Đang ở trang 1
- **GIVEN** tài liệu đang ở trang 1
- **WHEN** người dùng mở Quét & OCR
- **THEN** lựa chọn ghi "Trang hiện tại (1)"

### Requirement: Giao diện tiếng Việt mặc định
Hệ thống SHALL hiển thị giao diện bằng tiếng Việt khi người dùng chưa tự chọn ngôn ngữ trong Tùy chọn, kể cả khi hệ điều hành dùng tiếng Anh và tệp cài đặt của bản 0.2.4 trở về trước còn ghi ngôn ngữ "Tự động"; lựa chọn người dùng tự đặt từ bản 0.2.5 (Tự động, English…) MUST được giữ qua các lần mở app.

#### Scenario: Máy Windows tiếng Anh từng cài bản 0.2.4
- **GIVEN** hệ điều hành dùng tiếng Anh và tệp cài đặt cũ ghi ngôn ngữ "Tự động"
- **WHEN** người dùng mở VietPDF 0.2.5
- **THEN** giao diện là tiếng Việt và Tùy chọn ▸ Ngôn ngữ giao diện hiện "Tiếng Việt"

#### Scenario: Người dùng chọn English
- **GIVEN** người dùng chọn English trong Tùy chọn của bản 0.2.5
- **WHEN** người dùng đóng rồi mở lại VietPDF
- **THEN** giao diện vẫn là English

### Requirement: Chữ tiếng Việt trên con dấu cùng độ đậm
Hệ thống SHALL vẽ chữ tiếng Việt mà phông Helvetica-Bold không có (như "Đ", "Ệ") trên con dấu bằng phông đậm.

#### Scenario: Đóng dấu ĐÃ DUYỆT
- **GIVEN** người dùng chọn dấu Đã duyệt
- **WHEN** dấu được đặt lên trang
- **THEN** chữ "Đ" và "Ệ" được vẽ bằng phông đậm, không phải phông thường
