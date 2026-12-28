# Đề xuất: Sửa các lỗi còn lại của bản 0.2.4 (`fix-loi-0-2-4`)

## Vì sao (Why)

Ngày 25/12/2026, bộ kiểm thử toàn diện (116 test) trên VietPDF 0.2.4 ghi 103 ĐẠT, 6 LỖI, 0 CHẶN, 5 BỎ QUA, 2 chờ computer use. Báo cáo (`VietPDF-test-kit/ket-qua/BAO-CAO.md`) còn 17 lỗi, mức Trung bình hoặc Thấp. Lỗi nặng nhất: hủy hộp Đánh số Bates vẫn để mã Bates trong hộp Đầu trang và chân trang, bấm OK thì đánh số nhầm. Các lỗi còn lại là chữ tiếng Anh, hộp ký số chọn sẵn chứng thư hết hạn, nút bị cắt chữ và vài nhãn sai. Bản 0.2.5 sửa các lỗi này.

## Thay đổi chính (What Changes)

- **Hộp Đầu trang và chân trang, Hình mờ, Nền (lỗi 6, M-09):** bấm Hủy thì trả lại nội dung như trước khi mở hộp. Mã Bates chỉ còn khi bấm OK.
- **Mật khẩu sai (lỗi 2, I-02):** báo "Mật khẩu không đúng. Hãy thử lại."
- **Tooltip và tên trợ năng (lỗi 4, 5, 15, M-08):**
  - "Tìm tiếp", "Tìm lùi" dịch sang tiếng Việt.
  - Tooltip công cụ không còn lộ mã lệnh như `form.field.properties`.
  - Dịch các tên trợ năng còn sót: Về tất cả công cụ, Hình thu nhỏ, Thanh cuộn, Vùng nền trang, "… (độ)".
  - "Chế độ xem tiếp theo" báo đúng lý do khi đang mở tài liệu.
- **Hộp ký số (lỗi 10, H-07):**
  - "Digital ID" thống nhất thành "chứng thư số".
  - Ngày hết hạn dạng dd/mm/yyyy.
  - Chứng thư đã hết hạn có nhãn "Đã hết hạn" và không được chọn sẵn.
- **Hộp Giới thiệu (lỗi 3, M-06):** dòng "Rendering: hayro…" thành tiếng Việt. Vẫn giữ tên giấy phép (ISC, OFL).
- **Lỗi nhỏ:**
  - Nút mũi tên trong ô tìm (lỗi 1, C-02): chỉ thêm test. Lỗi không tái hiện được trong test và báo cáo ghi chờ bấm tay xác nhận, nên không sửa code.
  - Tên tab "(trích xuất)"; lỗi mở tệp không còn trên đĩa báo tiếng Việt (lỗi 7).
  - Chân bảng Xóa nội dung nhạy cảm đọc được cả hai nút (lỗi 8, lỗi cũ 22).
  - Nút "Tóm tắt…" và các chữ còn lại của hộp Phím tắt (lỗi 9).
  - Đám mây, Con dấu ghi "Sẵn sàng" thay cho "M5". Mục chưa có ghi "Đã lên kế hoạch", không còn mã "Mx" (lỗi 11).
  - Hộp In: "(mặc định)", tiêu đề mục không bị cắt (lỗi 12).
  - Menu giữ dấu "&" (lỗi 13).
  - Quét & OCR ghi đúng "Trang hiện tại (1)" (lỗi 14).
  - Tên công cụ không bị nhãn "Sẵn sàng" che (lỗi 16).
  - Chữ "Đ", "Ệ" trên con dấu nét đậm như các chữ khác (lỗi 17).
  - "Thuộc tính trường" báo cần chọn trường khi chưa chọn.
- **Giao diện tiếng Việt mặc định** (yêu cầu thêm ngày 28/12/2026): app mở ở tiếng Việt khi người dùng chưa tự chọn ngôn ngữ, kể cả trên Windows tiếng Anh. Lựa chọn lưu dưới khóa mới `ui_language`; khóa `language` các bản cũ ghi ("Tự động") không còn được đọc. Phiên bản 0.2.5.
- **Chuỗi tiếng Anh cùng loại ở chỗ khác:** các thông báo mật khẩu, lỗi đọc/ghi tệp của hệ điều hành, tên tab, chữ trong hộp Phím tắt, hộp In, lưới hình thu nhỏ và khung trang.

### Không làm (Out of scope)

- Những mục báo cáo ghi là bản 0.2.4 cố ý chưa sửa:
  - Bảng lệnh nhảy vị trí khi gõ (lỗi cũ 25, C-07);
  - Khung lệch khi xoay nhanh (lỗi cũ 24, B-05);
  - Vùng trang hẹp ở cửa sổ 1024 px khi mở hai bảng (lỗi cũ 34, M-07);
  - OCR tiếng Việt và ngôn ngữ OCR mặc định (vẫn là Tiếng Anh, thuộc `add-ocr-vi`);
  - Mã macro `<<Bates Number…>>` giữ nguyên cú pháp.
- Test BỎ QUA hoặc chờ kiểm tay: A-01, A-05, L-05, L-06, L-10, L-17, L-18.
- Lỗi của engine truyền thẳng qua `notify_error(e)` (63 chỗ, chữ tiếng Anh của thư viện PDF): cần refactor kiểu lỗi, để change sau.
- Sửa trong framework craft-libs (không sửa được từ repo). Chỗ nào lỗi gốc nằm trong framework thì sửa vòng ở app, ghi trong `design.md`.

## Liên kết

- App: VietPDF. Báo cáo kiểm thử: `VietPDF-test-kit/ket-qua/BAO-CAO.md` (25/12/2026). Change trước: `fix-qa-findings-0-2-4`.
- Dòng VS-FEAT-01: sửa lỗi chung, không thêm dòng mới. Nhóm việc WBS: kiểm thử và sửa lỗi sau M1.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `qa-findings-0-2-5`: Hành vi và chữ hiển thị mà đợt kiểm thử 25/12 yêu cầu.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- `pdfcraft-ui-egui`: hộp dấu trang, mở tệp, lệnh, bảng công cụ, ký số, Giới thiệu, Phím tắt, In, OCR, tìm.
- `pdfcraft-engine`: trạng thái Đám mây, Con dấu trong danh mục công cụ.
- `pdfcraft-fonts`, `pdfcraft-annot`: phông đậm cho chữ tiếng Việt trên con dấu.
- Catalog `vendor/craft-i18n/locales/vi`.
