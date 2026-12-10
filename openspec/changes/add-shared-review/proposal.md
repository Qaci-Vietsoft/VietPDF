# Đề xuất: Xem xét tài liệu chung, đồng bộ bình luận qua máy chủ (`add-shared-review`)

## Vì sao (Why)

Nhóm làm việc cần nhiều người cùng góp ý một tài liệu và thấy bình luận của nhau mà không phải gửi tệp qua lại. Upstream không có (`comment.shared-review` = na). MVP chỉ có chia sẻ qua tệp (S1).

## Thay đổi chính (What Changes)

- **Mời người xem xét** bằng tài khoản Viet Dragon AI; mọi người thấy bình luận và trả lời của nhau.
- **Đồng bộ khi có mạng**, làm việc offline rồi gửi khi có mạng lại.
- **Chủ tài liệu kết thúc đợt xem xét** và gộp bình luận vào tệp.

### Không làm (Out of scope)

- Soạn thảo cùng lúc nội dung trang.
- Lưu tệp trên máy chủ của bên thứ ba ngoài hệ sinh thái.

### Điểm cần người duyệt chốt

- Máy chủ đồng bộ thuộc hạ tầng Viet Dragon AI (Team Casan) và chính sách lưu dữ liệu; cần ADR hoặc thống nhất với đội nền tảng trước khi propose chi tiết.
- Chỉ đồng bộ bình luận (XFDF) hay cả tệp PDF.

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Chia sẻ.
- Dòng VS-FEAT-01: PDF-26.1 (Share, Review cùng nhau: bình luận chung qua máy chủ · M · Beta).
- Đợt: Beta. Nhóm việc WBS: chưa có (WBS hiện chỉ lập cho đợt MVP, mốc M1 18/12/2026); PM bổ sung khi lập kế hoạch đợt Beta.
- Phụ thuộc: các change MVP đã archive (nền upstream trong repo, bộ nhúng font tiếng Việt dùng chung).

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `shared-review`: Mời người xem xét và đồng bộ bình luận qua máy chủ của hệ sinh thái.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có.)*

## Tác động (Impact)

- Máy chủ đồng bộ của hệ sinh thái (ngoài repo VietPDF), đăng nhập tài khoản Viet Dragon AI, `pdfcraft-xfdf` làm định dạng trao đổi.
