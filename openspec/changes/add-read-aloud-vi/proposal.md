# Đề xuất: Đọc to tài liệu bằng giọng tiếng Việt của hệ điều hành (`add-read-aloud-vi`)

## Vì sao (Why)

Người dùng muốn nghe nội dung tài liệu dài khi di chuyển hoặc khi mỏi mắt, người khiếm thị cần đọc to để tiếp cận tài liệu. Upstream chưa có tính năng này (`a11y.read-aloud` ở trạng thái `planned`, không có mã TTS).

## Thay đổi chính (What Changes)

- **Đọc to trang hoặc vùng chọn** bằng giọng tiếng Việt cài sẵn của hệ điều hành (Windows, macOS), theo thứ tự đọc của trang, chạy hoàn toàn offline.
- **Điều khiển phát**: phát, tạm dừng, tiếp tục, dừng, đổi tốc độ; tô sáng câu đang đọc và tự cuộn theo.
- **Báo khi máy không có giọng tiếng Việt** kèm hướng dẫn cài giọng, không đọc chữ Việt bằng giọng tiếng Anh.

### Không làm (Out of scope)

- Giọng đọc AI đám mây.
- Xuất bản đọc ra tệp âm thanh.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Xem.
- Dòng VS-FEAT-01: PDF-01.4 (Read Out Loud · M · Beta · Should).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `read-aloud-vi`: Đọc to nội dung PDF bằng giọng tiếng Việt của hệ điều hành, có điều khiển phát và tô sáng câu đang đọc.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- Crate mới hoặc module trong `pdfcraft-ui-egui` gọi TTS của hệ điều hành (SAPI/WinRT trên Windows, AVSpeechSynthesizer trên macOS).
- Dùng thứ tự đọc sẵn có của `pdfcraft-render` (`selected_text`) để lấy chữ theo đúng thứ tự.
