# Đề xuất: Chú thích PDF, nhúng font tiếng Việt và tìm kiếm bình luận (`add-annotations`)

## Vì sao (Why)

Người dùng Việt Nam thường xuyên đánh dấu tài liệu, ghi chú hộp chữ và trao đổi nhận xét trực tiếp trong tệp PDF. Khảo sát `storytold/pdfcraft` (`docs/upstream-audit.md`, dòng 10–12 và 36) cho thấy `pdfcraft-annot` đã có sẵn các công cụ chú thích cơ bản (highlight, gạch chân/ngang, sticky note, hình khối, nét vẽ, luồng trả lời, xuất/nhập XFDF), nhưng hộp chữ (`text_box`) đang dùng Helvetica chuẩn WinAnsi nên ký tự tiếng Việt ngoài bảng mã (`ư`, `ơ`, `ạ`, `ễ`, `đ`…) không nhúng được font và hiển thị sai trên trình đọc khác, đồng thời bảng tìm kiếm chú thích chưa hỗ trợ tìm không dấu.

## Thay đổi chính (What Changes)

- **Kiểm chứng và chuẩn hóa công cụ chú thích MVP**: Highlight, gạch chân, gạch ngang, gạch sóng, sticky note, hộp chữ, hình khối (hình chữ nhật, elip, đường thẳng/mũi tên), nét vẽ tự do, bình luận theo luồng (trả lời, đánh dấu hoàn thành/trạng thái kiểm duyệt, khóa, ẩn), và lưu trực tiếp trong tệp PDF hoặc xuất/nhập XFDF (chia sẻ bậc S1 ở MVP).
- **Bổ sung nhúng font tiếng Việt có dấu cho hộp chữ và chú thích văn bản**: thay thế việc phụ thuộc Helvetica WinAnsi bằng nhúng tập con font (subset TrueType/Type 0/Type 3 có `ToUnicode`) phủ đầy đủ tiếng Việt NFC/NFD, bảo đảm mở đúng nguyên văn ở Adobe Acrobat, Foxit, Edge và Chrome.
- **Mở rộng danh sách chú thích với lọc và tìm kiếm không dấu**: hỗ trợ lọc theo trang/tác giả/loại/trạng thái và tìm kiếm không dấu tiếng Việt ngay trong bảng danh sách chú thích (kể cả nội dung trả lời).
- **Chia sẻ bậc S1 (chú thích nằm trong file)**: người nhận mở tệp PDF hoặc nhập tệp XFDF là thấy đủ chú thích và luồng trả lời, không cần máy chủ.

### Không làm (Out of scope)

- Con dấu mẫu tiếng Việt "Đã duyệt", "Đã xem", dấu riêng (PDF-02.2, đợt Beta).
- Xuất tóm tắt chú thích (phần sau của PDF-02.3, đợt Beta).
- Bình luận chung qua máy chủ (phần sau của PDF-26.1, đợt Beta).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Comment, Chia sẻ.
- Dòng VS-FEAT-01: PDF-02.1 (Sticky note, Highlight, Underline, Strikethrough, Text box, Drawing, Shapes; hộp chữ nhúng font có dấu · C+V · MVP · Must), PDF-02.3 (Danh sách chú thích, lọc, tìm không dấu · C+V · MVP · Must), PDF-26.1 (Chia sẻ: chú thích trong file S1 · M · MVP · Must).
- Nhóm việc WBS: 4.3 Comment (2 ngày công), 4.16 Chia sẻ (2 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: không có. Dùng chung giải pháp nhúng font tiếng Việt với `add-forms-security`.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-annotations`: Tạo, chỉnh sửa, vẽ, trả lời theo luồng, lưu vào PDF và xuất/nhập XFDF các loại chú thích chuẩn PDF.
- `annotation-vietnamese-font`: Nhúng font tiếng Việt có dấu vào appearance stream của hộp chữ và chú thích văn bản để hiển thị đúng trên các trình đọc PDF phổ biến.
- `comment-panel-search-vi`: Quản lý danh sách chú thích với chức năng lọc, sắp xếp và tìm kiếm tiếng Việt không dấu.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- **Crate upstream dự kiến ảnh hưởng** (chỉ định hướng khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-annot`: `crates/annot/src/appearance.rs`, `crates/annot/src/draw.rs`, `crates/annot/src/text_style.rs`, `crates/annot/src/info.rs`.
  - `pdfcraft-fonts`: cơ chế nhúng subset font tiếng Việt / `ToUnicode` dùng chung (liên thông với `add-forms-security`).
  - `pdfcraft-ui-egui`: `crates/ui-egui/src/tools/comments/`, bảng danh sách chú thích và luồng nhập/chỉnh sửa hộp chữ.
- **Giấy phép tài sản font**: cần kiểm duyệt giấy phép font dùng nhúng (ví dụ họ font OFL-1.1 / `craft-fonts` hoặc font hệ thống hợp lệ theo quy định F-Eco).
