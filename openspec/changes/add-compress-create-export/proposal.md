# Đề xuất: Nén theo mục tiêu dung lượng, tạo PDF và xuất ảnh trang (`add-compress-create-export`)

## Vì sao (Why)

Sinh viên, giảng viên và nhân viên văn phòng Việt Nam thường xuyên cần nén PDF dưới ngưỡng dung lượng nộp bài (như `< 10 MB` cho hệ thống LMS hoặc cổng dịch vụ công), tạo PDF từ ảnh chụp/tài liệu VietSoft và xuất trang PDF thành ảnh để chèn vào báo cáo. Theo [upstream-audit.md](../../../docs/upstream-audit.md) (dòng 14–16), `pdfcraft-optimize`, `pdfcraft-create` và `pdfcraft-export` đã có sẵn nén một nút (không lưu nếu file to hơn), tạo PDF từ ảnh và xuất PNG/JPEG, nhưng **chưa có chế độ nén theo dung lượng mục tiêu ("dưới N MB")** và phần **Office → PDF cần kết nối với bộ VietWord/VietCell/VietSlide** thay vì phụ thuộc vào LibreOffice.

## Thay đổi chính (What Changes)

- **Bổ sung chế độ nén theo dung lượng mục tiêu (`Compress`)**: kế thừa `pdfcraft-optimize` (giảm độ phân giải ảnh, tái nén luồng Flate/JPEG/CCITT G4/JBIG2 lossless, gộp đối tượng trùng, giữ lớp chữ/bookmark/mã hóa và không xuất file lớn hơn bản gốc), thêm tùy chọn nhập dung lượng tối đa mong muốn (ví dụ `10 MB`) để hệ thống tự lặp điều chỉnh mức nén ảnh đạt dưới ngưỡng mà vẫn giữ chất lượng chữ.
- **Chuẩn hóa tạo PDF (`Create PDF`)**:
  - Ảnh → PDF (PNG, JPEG, TIFF nhiều trang, giữ hướng EXIF, hỗ trợ đường dẫn tiếng Việt).
  - Office → PDF: định nghĩa giao diện tích hợp gọi bộ chuyển đổi của **VietWord, VietCell, VietSlide** trên máy người dùng (và hỗ trợ fallback LibreOffice nếu người dùng có sẵn).
- **Chuẩn hóa xuất PDF ở MVP (`Export PDF`)**: xuất trang PDF ra ảnh PNG/JPEG theo độ phân giải (DPI) và phạm vi trang tùy chọn. *(Xuất sang Word thuộc Beta; xuất sang Excel qua OCR bảng thuộc GA — nằm ngoài phạm vi change MVP này.)*

### Không làm (Out of scope)

- Xuất sang Word (phần sau của PDF-06.1, đợt Beta); xuất sang Excel qua OCR bảng (đợt GA).
- Quét trực tiếp từ máy scan: người dùng dùng app scan của hệ điều hành rồi mở bằng VietPDF (theo PDF-05.1).

### Điểm cần người duyệt chốt

- Giao thức gọi chuyển đổi Office → PDF giữa VietPDF và VietWord/VietCell/VietSlide (dòng lệnh hoặc IPC), thống nhất với PIC ba app đó.
- Change này gộp 3 nhóm việc WBS (tổng 5 ngày công), vượt cỡ 2–3 ngày của quy trình. Đề xuất tách thành `add-compress-target` (4.5) và `add-create-export` (4.6, 4.7) nếu người duyệt yêu cầu.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Compress / Optimize, Create PDF, Export PDF.
- Dòng VS-FEAT-01: PDF-04.1 (Nén theo mục tiêu, không tạo file lớn hơn bản gốc · M · MVP · Must), PDF-05.1 (Tạo PDF từ ảnh, từ Word/Excel/PowerPoint qua VietWord/VietCell/VietSlide · M · MVP · Must), PDF-06.1 (Xuất ảnh trang PNG/JPEG · V · MVP · Must).
- Nhóm việc WBS: 4.5 Compress / Optimize (2), 4.6 Create PDF (2), 4.7 Export PDF (1 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: không có.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-compression-target`: Giảm dung lượng PDF theo mức cài đặt sẵn hoặc dung lượng mục tiêu (ví dụ dưới 10 MB), bảo toàn lớp chữ/bookmark/mã hóa và không xuất file lớn hơn bản gốc.
- `pdf-creation`: Tạo PDF từ ảnh cục bộ và kết nối xuất PDF từ tài liệu VietWord, VietCell, VietSlide.
- `pdf-image-export`: Xuất một phần hoặc toàn bộ trang PDF thành ảnh PNG/JPEG theo cấu hình DPI.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate upstream liên quan** (chỉ khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-optimize`: `crates/optimize/src/lib.rs`, `images.rs`, `audit.rs` và `crates/ui-egui/src/workflows/optimize_ui.rs`.
  - `pdfcraft-create`: `crates/create/src/lib.rs`, `office.rs`.
  - `pdfcraft-export` / `pdfcraft-render`: luồng xuất ảnh trang `ui-egui/src/workflows/export*`.
- **Liên kết liên ứng dụng VietSoft**: cần thống nhất giao diện CLI/IPC của VietWord, VietCell, VietSlide trong System Design chung của VietSoft.
