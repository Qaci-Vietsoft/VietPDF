# Thiết kế (Design) — `fix-loi-0-2-4`

## Bối cảnh (Context)

Mỗi lỗi trong báo cáo 25/12/2026 đã được truy tới dòng code. Đường dẫn tính từ gốc repo. `CL` là framework craft-libs (`D:\rust\cargo\git\checkouts\craft-libs-…\9888a58\crates`); repo không sửa được phần này.

Framework tra chữ của nó theo hàng `@id` rồi tới hàng tiếng Anh đúng từng chữ hoa/thường. Vì vậy chữ thiếu của framework được bổ sung bằng hàng thường `\t<English>\t<Tiếng Việt>` trong `pdfcraft.tsv` hoặc `common.tsv`. Hàng `@id` trong `pdfcraft.tsv` bị test `unused_id_rows` coi là mã lệnh.

## Quyết định (Decisions)

### 1. M-09: hủy hộp dấu trang (lỗi 6)
- **Gốc:**
  - `edit.bates` ghi mã Bates thẳng vào `marks_draft` trước khi mở hộp (`crates/ui-egui/src/commands.rs:803-810`).
  - `marks_pass` chép giá trị đang sửa vào `marks_draft` mỗi khung hình (`crates/ui-egui/src/dialogs/marks_ui.rs:1433-1435`).
  - Khi Hủy, không có gì được trả lại (`marks_ui.rs:1359-1363`).
  - Vì vậy Hủy ở Hình mờ hoặc Nền cũng để lại phạm vi trang và tệp đã chọn.
- **Cách sửa:**
  - Lưu bản sao `marks_draft` lúc mở hộp (trước khi chèn mã Bates).
  - OK thì bỏ bản sao. Kết quả khác (Hủy, Esc, đóng) thì trả lại bản sao.

### 2. I-02: mật khẩu sai (lỗi 2)
- **Gốc:** chuỗi cứng tại `crates/ui-egui/src/app/files.rs:335,373,917`, hiện qua `Label::from(error)` (không dịch).
- **Cách sửa:** bọc bằng `tl!`; catalog đã có hàng.
- **Chỗ cùng loại:**
  - `workflows/combine_ui/session.rs:346` ("the password is wrong");
  - lỗi `OpenError` hiện ở `files.rs:350`.

### 3. M-08: tooltip và tên trợ năng (lỗi 4, 5, 15)
- **Tìm tiếp / Tìm lùi:**
  - Nhãn của `FindStep` lấy từ registry của framework, không dịch (CL `text/src/ui/find/bar.rs:24-28`, CL `ui-contract/.../board.rs:801`).
  - Sửa: thêm trạng thái lệnh chỉ đặt tiêu đề cho `find.next` / `find.previous` trong `command_input` (`crates/ui-egui/src/commands/catalog.rs`). Không đi qua `state_of`, vì mã lạ ở đó bị tắt.
- **Mã lệnh trong tooltip:**
  - `crates/ui-egui/src/panels/tools.rs:180` tự ghép `"{nhãn} — {mã}"`.
  - Sửa: tooltip chỉ còn tên công cụ.
- **Tên trợ năng:**
  - "Back to all tools": `panels/side_panels.rs:552` thiếu `.label(..)`.
  - Các chữ khác là chữ của framework chưa có hàng catalog. Thêm hàng: "Smaller/Larger Thumbnails" (chữ T hoa), "Select {name}", "Vertical/Horizontal scroll bar", "Scroll left/right/up/down", "Pasteboard", "Scroll bars", "Page text", "Page {page} of {count}", "{name} in degrees".
- **Lý do nút bị tắt:**
  - `disabled_reason` (`crates/ui-egui/src/commands.rs:372-409`) chỉ xét `spec.needs`, nên lệnh bị tắt theo mã rơi vào "Hãy mở một tài liệu trước".
  - Sửa: thêm nhánh theo mã cho `view.next_view`, `view.previous_view`, `comment.copy`, `comment.paste`.

### 4. H-07: hộp ký số (lỗi 10)
- **Thuật ngữ:** dùng "chứng thư số" cho mọi hàng vi đang ghi "Digital ID", "ID số" hoặc "ID kỹ thuật số". Code không đổi.
- **Ngày hết hạn:**
  - `crates/ui-egui/src/tools/sign_ui.rs:248` lưu `YYYY.MM.DD` vào cài đặt.
  - Sửa: đổi sang `dd/mm/yyyy` lúc hiển thị (`sign_ui/dialog.rs`), không đổi dữ liệu đã lưu, để mục cũ vẫn đọc được.
- **Hết hạn:**
  - So `expires` với ngày hôm nay lấy từ `session.signing_date()`.
  - Chọn sẵn chứng thư đầu tiên dùng được và còn hạn (`sign_ui.rs:149`).
  - Chứng thư hết hạn có nhãn "Đã hết hạn". Người dùng vẫn chọn tay được (giữ hành vi cũ ở bước ký; trình kiểm chữ ký sẽ báo).

### 5. M-06: Giới thiệu (lỗi 3)
- **Gốc:** `crates/ui-egui/src/dialogs/about.rs:29` truyền chuỗi cứng; framework không dịch `Label::Static`.
- **Cách sửa:**
  - Bọc bằng `tl!` và bỏ chữ "(bootstrap)".
  - Hàng vi mới: "Kết xuất: hayro · Giao diện: egui · Biểu tượng: Lucide (ISC) · Phông chữ: Inter, JetBrains Mono, Dancing Script (OFL)".
  - Tab Người đóng góp và giấy phép không đổi.

### 6. Các lỗi nhỏ
- **C-02 (lỗi 1):**
  - Giả thuyết khi khảo sát: nút mũi tên gắn lệnh `FindStep`; framework xóa cờ click và đưa lệnh lên app sau khi thanh tìm đã nhận lệnh (CL `text/src/ui/find/bar.rs:176-213`).
  - Test bấm nút (`qa_fix_vi::find_bar_arrows_step_through_the_matches`) đạt ngay trên code 0.2.4: giả thuyết không đúng trong môi trường test. Không sửa code. Chờ tester bấm tay; nếu vẫn lỗi thì tìm lại nguyên nhân với cách bấm thật.
- **Lỗi 7:**
  - `workflows/files.rs:556` đổi thành `tl!("{stem} (extract).pdf")`.
  - Hàm mới `i18n::io_error` đổi `io::ErrorKind` (NotFound, PermissionDenied, AlreadyExists, InvalidData, StorageFull…) sang câu tiếng Việt; các kiểu khác giữ câu gốc. Dùng cho luồng mở tệp (`platform/open_worker.rs`) và các chỗ "Couldn't save / write / read {name}: {e}" có `io::Error`.
  - Thêm hàng cho mẫu "Couldn't open {name}: {reason}".
- **Lỗi 8:**
  - Chân bảng Xóa nội dung nhạy cảm đặt dòng đếm dấu riêng một hàng, hai nút xếp dọc, mỗi nút rộng hết bảng (`panels/tools.rs:289-315`).
  - Hàng vi "Redact all" rút gọn để hai nút khác nhau từ chữ đầu.
- **Lỗi 9:** thêm hàng catalog cho chữ của hộp Phím tắt: "Summarize…", "Reset All…", "Not assigned"… Riêng "Type…" trong hộp này dùng hàng `@keyboardShortcuts.typeMore` ở `common.tsv`.
- **Lỗi 11:**
  - `crates/engine/src/catalog.rs:244-245` đổi Đám mây, Con dấu sang `Ready`.
  - `panels/tools.rs:174` hiện "Đã lên kế hoạch" thay cho mã đợt "Mx".
- **Lỗi 12:**
  - Thêm hàng "(default)" và các chữ còn thiếu của hộp In.
  - Tiêu đề mục bị cắt vì framework đo chữ thường nhưng vẽ chữ hoa (CL `ui-panels/src/sections/title_row.rs:371,507`). Sửa vòng: truyền tiêu đề đã viết hoa (`workflows/print_ui/body.rs`), cùng nhãn radio trùng tên.
  - Câu về trình điều khiển máy in: cho ghi chú rộng hết khung (`note()` trong `body.rs`). Nếu vẫn bị cắt thì rút gọn câu vi.
- **Lỗi 13:** framework coi `&` là dấu phím tắt. Nhãn menu đổi `&` thành `&&` ở chỗ dựng menu (`panels/edit.rs:125`, `menus.rs`), không đổi tiêu đề lệnh, để tooltip và ribbon không hiện `&&`.
- **Lỗi 14:** `workflows/ocr_ui.rs:499` bỏ `+ 1` (framework đã cộng). Cùng sửa `workflows/a11y_ui.rs:180`.
- **Lỗi 16:** bỏ nhãn "Sẵn sàng" ở mục dùng được (trường hợp bình thường); chỉ giữ nhãn cho mục "Đã lên kế hoạch" và "AI".
- **Lỗi 17:**
  - Con dấu dùng Helvetica-Bold, chữ thiếu rơi về Inter Regular (`crates/fonts/src/shaping.rs:43`).
  - Sửa: thêm bản đậm (Inter SemiBold, đã có trong `assets/fonts`) cho `fallback_appearance_lines` và dùng ở `stamp()`.
  - Các chỗ khác vẫn dùng Regular.
- **Thuộc tính trường:** khi chưa chọn trường, lệnh báo "Hãy chọn một trường biểu mẫu trước". Lệnh vẫn bật (không tắt), vì test có sẵn `every_registered_command_is_implemented` yêu cầu mọi lệnh đã đăng ký đều chạy được.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Sửa vòng ở app khác hành vi khi framework được cập nhật]** → **Giảm thiểu:**
  - Ghi chú tại chỗ sửa.
  - Test tích hợp cho nút mũi tên, tiêu đề hộp In và tooltip tìm để phát hiện khi framework đổi.
- **[Rủi ro: Đổi thuật ngữ "chứng thư số" làm hỏng test so chữ]** → **Giảm thiểu:** test so chữ tiếng Việt được cập nhật theo spec mới. Không nới lỏng test.
- **[Rủi ro: Trả lại `marks_draft` khi Hủy làm mất chữ người dùng muốn giữ]** → **Giảm thiểu:** đây đúng là hành vi Hủy mà spec yêu cầu. OK vẫn lưu như cũ.
