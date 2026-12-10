# Thiết kế sơ bộ (Preliminary Design) — chờ system design

> **Trạng thái:** Phương án sơ bộ — **chờ system design** (chỉ áp dụng sau khi system design chung và hợp đồng IPC/CLI giữa VietPDF và VietWord/VietCell/VietSlide được duyệt).

## Bối cảnh (Context)

`pdfcraft-optimize`, `pdfcraft-create` và `pdfcraft-export` đã đáp ứng sẵn phần lõi nén một nút, tạo PDF từ ảnh và xuất ảnh trang (`docs/upstream-audit.md` dòng 14–16). Hai phần cần thiết kế mới ở MVP là thuật toán nén theo mục tiêu dung lượng và cầu nối gọi VietWord/VietCell/VietSlide.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Tận dụng `pdfcraft_optimize` (tái nén ảnh, gộp đối tượng trùng, `audit_space`, kiểm tra không lớn hơn bản gốc) và bọc thêm vòng tìm kiếm tham số cho chế độ "dưới $N$ MB".
- Giữ `pdfcraft-create` làm nền cho Ảnh → PDF; bổ sung adapter gọi VietWord/VietCell/VietSlide theo chuẩn cài đặt F-Launcher.

**Không thuộc phạm vi:**
- Xuất sang Word (Beta) và xuất sang Excel qua OCR bảng (GA).
- Tự xây engine đọc/render `.docx/.xlsx/.pptx` bên trong VietPDF.

## Các quyết định thiết kế sơ bộ (Decisions — chờ system design)

### 1. Thuật toán nén theo dung lượng mục tiêu ("dưới N MB")
- **Phương án sơ bộ:** Trước tiên chạy bước thu gọn phi tổn hao (loại đối tượng thừa, object stream compression, gộp tài nguyên trùng). Nếu vẫn vượt mục tiêu, thực hiện tìm kiếm nhị phân (tối đa 4–5 vòng lặp trên các cấu hình `(target_ppi, jpeg_quality)` giảm dần, giới hạn dưới ví dụ `72 ppi`, `quality 40` để không làm vỡ chữ ảnh quá mức) cho đến khi đạt `size <= target_bytes` với chất lượng cao nhất có thể.
- **Chờ system design chốt:** Ngưỡng tối thiểu `ppi`/`quality` cho phép trước khi báo người dùng "không thể nén thêm dưới $N$ MB".

### 2. Kết nối VietWord / VietCell / VietSlide → PDF
- **Phương án sơ bộ:** Mở rộng `crates/create/src/office.rs` để tìm vị trí cài đặt của VietWord/VietCell/VietSlide (thông qua registry/F-Launcher app path hoặc biến cấu hình), gọi ở chế độ headless xuất PDF tạm cục bộ rồi mở trong VietPDF; giữ LibreOffice làm đường dự phòng nếu phát hiện sẵn trên máy.
- **Chờ system design chốt:** Tham số dòng lệnh chuẩn (`--export-pdf <out>` hoặc tương đương) thống nhất giữa VietWord, VietCell, VietSlide.
- **Giao thức tạm đã cài đặt (10/12/2026, chờ PIC VietWord/VietCell/VietSlide xác nhận):**
  - Lệnh: `<app> --headless --export-pdf <đường dẫn PDF ra> <tệp vào>`; app thoát mã 0 khi đã ghi xong PDF.
  - Phân app theo đuôi tệp: Word/Writer/RTF → VietWord; Excel/Calc → VietCell; PowerPoint/Impress → VietSlide.
  - Tìm app theo thứ tự: biến môi trường `VIETPDF_VIETWORD` / `VIETPDF_VIETCELL` / `VIETPDF_VIETSLIDE`, rồi `PATH` (`vietword[.exe]`…), rồi thư mục cài mặc định (Windows `%ProgramFiles%\VietSoft\<App>\<app>.exe`, `%LOCALAPPDATA%\VietSoft\…`; macOS `/Applications/<App>.app`).
  - Thiếu app VietSoft thì dùng LibreOffice nếu có; thiếu cả hai thì báo tiếng Việt, nêu tên app cần cài.
  - Tệp vào có tên cố định trong thư mục tạm riêng, tên tài liệu gốc không đi vào dòng lệnh; vẫn giữ giới hạn thời gian 120 giây và giới hạn dung lượng PDF như nhánh LibreOffice.
  - Nếu PIC ba app chốt giao thức khác, chỉ cần sửa `Converter::VietSoft` trong `crates/create/src/office.rs`.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Tệp PDF có bảng/chữ ở dạng ảnh quét bị mờ khi hạ DPI quá thấp để ép dưới 10 MB]** → **Giảm thiểu:** Ưu tiên giảm ảnh màu/ảnh nền trước, giữ độ phân giải ảnh đen trắng (`mono.target_ppi`) cao hơn (giống `batch.rs` của upstream) và đặt ngưỡng sàn chất lượng.
- **[Rủi ro: Chạy nhiều vòng nén thử làm chậm UI]** → **Giảm thiểu:** Chạy trên worker nền với thanh tiến trình và nút Hủy (`Cancel`), dùng `audit_space` ước lượng tỷ trọng ảnh trước khi thử các bước giảm ppi.
