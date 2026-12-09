# Đề xuất: Chú thích PDF, nhúng font tiếng Việt và tìm kiếm bình luận (`add-annotations`)

## Vì sao (Why)

Người dùng Việt Nam thường xuyên đánh dấu tài liệu, ghi chú hộp chữ và trao đổi nhận xét trực tiếp trong tệp PDF. Khảo sát `storytold/pdfcraft` (`docs/upstream-audit.md`, dòng 10–12 và 36) cho thấy `pdfcraft-annot` đã có sẵn các công cụ chú thích cơ bản (highlight, gạch chân/ngang, sticky note, hình khối, nét vẽ, luồng trả lời, xuất/nhập XFDF), nhưng hộp chữ (`text_box`) đang dùng Helvetica chuẩn WinAnsi nên ký tự tiếng Việt ngoài bảng mã (`ư`, `ơ`, `ạ`, `ễ`, `đ`…) không nhúng được font và hiển thị sai trên trình đọc khác, đồng thời bảng tìm kiếm chú thích chưa hỗ trợ tìm không dấu.

## Thay đổi chính (What Changes)

- **Kiểm chứng và chuẩn hóa công cụ chú thích MVP**: Highlight, gạch chân, gạch ngang, gạch sóng, sticky note, hộp chữ, hình khối (hình chữ nhật, elip, đường thẳng/mũi tên), nét vẽ tự do, bình luận theo luồng (trả lời, đánh dấu hoàn thành/trạng thái kiểm duyệt, khóa, ẩn), và lưu trực tiếp trong tệp PDF hoặc xuất/nhập XFDF (chia sẻ bậc S1 ở MVP).
- **Bổ sung nhúng font tiếng Việt có dấu cho hộp chữ và chú thích văn bản**: thay thế việc phụ thuộc Helvetica WinAnsi bằng nhúng tập con font (subset TrueType/Type 0/Type 3 có `ToUnicode`) phủ đầy đủ tiếng Việt NFC/NFD, bảo đảm mở đúng nguyên văn ở Adobe Acrobat, Foxit, Edge và Chrome.
- **Mở rộng danh sách chú thích với lọc và tìm kiếm không dấu**: hỗ trợ lọc theo trang/tác giả/loại/trạng thái và tìm kiếm không dấu tiếng Việt ngay trong bảng danh sách chú thích (kể cả nội dung trả lời).
- *(Ngoài phạm vi MVP ở change này — dành cho Beta: con dấu tiếng Việt `"Đã duyệt"`, `"Đã xem"` và xuất tóm tắt chú thích nhiều bố cục.)*

### Lưu ý lệch với WBS của PM (chờ người duyệt quyết định)

- `VIETPDF_BRIEF.md` xếp nhóm Comment (hộp chữ có dấu, danh sách lọc không dấu, chia sẻ qua file S1) vào **MVP**, còn con dấu và xuất tóm tắt chú thích vào **Beta**. Trong khi đó WBS chia theo Wave 1 (22/01/2027) và Wave 2 (26/02/2027); người duyệt cần chốt liệu có gộp phần con dấu tiếng Việt (vốn có chung bài toán nhúng font và đã có nền `comment.stamps-*` trong upstream) lên sớm hay giữ ở Beta.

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
