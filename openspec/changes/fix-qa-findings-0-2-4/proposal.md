# Đề xuất: Sửa lỗi kiểm thử toàn diện bản 0.2.3 (`fix-qa-findings-0-2-4`)

## Vì sao (Why)

Ngày 24/12/2026, bộ kiểm thử toàn diện (116 test, chạy bằng Claude computer use) trên VietPDF 0.2.3 ghi 82 ĐẠT, 23 LỖI, 6 CHẶN, 5 BỎ QUA, với 34 lỗi. Có hai lỗi mức Cao:
- JavaScript bật sẵn với máy đã từng chạy bản cũ.
- Nén dưới dung lượng không nhận mục tiêu dưới 1 MB.

Còn lại là lỗi chức năng (dấu tick không hiện, ngày kiểu Mỹ, khổ giấy Letter, nút bị che) và nhiều chỗ còn chữ tiếng Anh. Bản 0.2.4 sửa các lỗi này.

## Thay đổi chính (What Changes)

- **JavaScript** mặc định tắt trên mọi máy: lựa chọn lưu dưới khóa mới `javascript_enabled`; khóa `javascript` các bản trước 0.2.1 ghi sẵn không còn được đọc.
- **Nén dưới dung lượng** nhận số MB có phần thập phân (từ 0,1 MB); không đạt thì báo và cho chọn lưu hay hủy. Tên tệp gợi ý tiếng Việt ("(đã nén)").
- **Ô kiểm, nút radio**: trạng thái bật có hình rỗng được vẽ lại, dấu tick hiện ra.
- **Ngày** mặc định `dd/mm/yyyy` ở Điền & Ký, Đầu trang và chân trang; dấu động ghi `tên, dd/mm/yyyy HH:mm`. Khóa cũ `date_format` (bản cũ luôn ghi `m/d/yyyy`) không còn được đọc.
- **Khổ giấy in**: máy in mặc định Letter thì bắt đầu ở A4.
- **Con dấu tiếng Việt**: "ĐÃ DUYỆT", "MẬT", "ĐÃ NHẬN", "ĐÃ XEM", "TỪ CHỐI", "KÝ TẠI ĐÂY"…, vẽ đủ dấu (phông Inter nhúng cho chữ Helvetica không có).
- **Giao diện tiếng Việt**: nhãn lệnh (menu, tooltip, bảng lệnh) được dịch; thông báo từ luồng nền dùng ngôn ngữ giao diện; bổ sung bản dịch cho chữ của framework (phím tắt, Tùy chọn, khôi phục, bảng lệnh, ghi công). Bỏ chữ "PDFCRAFT_MODELS", "GNOME".
- Lỗi nhỏ:
  - Ctrl+Y làm lại.
  - Chân bảng Xóa nội dung nhạy cảm xếp một hàng.
  - "Áp dụng cho tất cả" khi thoát còn nhiều tệp chưa lưu.
  - Ô tìm trong bảng Bình luận.
  - Kéo để vẽ đường thẳng (Điền & Ký).
  - Thông báo làm sạch kể rõ đã xóa gì.
  - Xem trước chữ ký gõ bằng phông viết tay.
  - Đầu khung chat AI chỉ đổi khi Lưu cấu hình.
- Phiên bản 0.2.4; trang Người đóng góp chỉ ghi Nguyễn Minh Trí.

### Không làm (Out of scope)

- OCR tiếng Việt và đóng gói mô hình nhận dạng (thuộc `add-ocr-vi`); bản này chỉ sửa thông báo.
- Chuyển Word sang PDF khi chưa cài VietWord (chỉ dịch thông báo).
- Bảng lệnh nhảy vị trí theo số kết quả và lệch khung khi xoay nhanh (nằm trong framework craft-libs).
- Mã Bates `<<Bates Number…>>` là cú pháp macro, giữ nguyên.

## Liên kết

- App: VietPDF. Báo cáo kiểm thử: `VietPDF-test-kit/ket-qua/BAO-CAO.md` (24/12/2026).
- Dòng VS-FEAT-01: sửa lỗi chung, không thêm dòng mới. Nhóm việc WBS: kiểm thử và sửa lỗi sau M1.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `qa-findings-vi`: Các hành vi mặc định và chữ hiển thị mà đợt kiểm thử 24/12 yêu cầu.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- Các crate bị sửa:
  - `pdfcraft-ui-egui`: cài đặt, lệnh, in, ký, bình luận, AI, phông.
  - `pdfcraft-forms`: hình ô kiểm.
  - `pdfcraft-annot`: con dấu.
  - `pdfcraft-engine`: dòng ngày của dấu.
- Cũng sửa catalog `vendor/craft-i18n/locales/vi` và `Cargo.toml` (0.2.4).
