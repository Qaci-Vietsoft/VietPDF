@AGENTS.md

## VietPDF

Repo này là VietPDF, bản phát triển từ pdfcraft cho bộ VietSoft. `AGENTS.md` là quy tắc của upstream; khi khác với phần dưới thì theo phần dưới.

- Build và test với `-j 2` (máy 16 GB RAM bị hết bộ nhớ khi biên dịch song song nhiều luồng).
- Catalog giao diện nằm ở `vendor/craft-i18n/locales/` và được sửa trực tiếp trong repo này (không gửi sang storytold/craft-i18n).
- Không dùng tên, logo ArtCraft hay liên kết Discord trong giao diện.

## Quy trình phát triển (VietSoft, SDD với OpenSpec)
Repo này làm theo quy trình ở `docs/quy-trinh/` (đọc `README.md` trong đó trước). Tóm tắt các quy tắc bắt buộc:

- Mọi thay đổi về hành vi đi qua một change OpenSpec trong `openspec/changes/<tên-change>/`. Không sửa code tính năng khi chưa có change.
- Tên change: chữ thường, gạch ngang, bắt đầu bằng động từ (`add-…`, `update-…`, `fix-…`, `remove-…`).
- `proposal.md` ghi tab và dòng VS-FEAT-01, mã nhóm việc WBS, phần không làm.
- Spec viết tiếng Việt, giữ từ khóa Requirement, Scenario, SHALL, MUST, GIVEN, WHEN, THEN. Cách làm ghi ở `design.md`, không ghi trong spec.
- Test theo scenario do agent kiểm thử viết từ spec. Agent viết code không sửa, không xóa, không tắt các test đó; thấy test sai so với spec thì báo người dùng.
- Sửa lỗi: viết test tái hiện lỗi trước, rồi mới sửa.
- Khi code cần khác spec: sửa tài liệu của change trước, báo người dùng, rồi mới sửa code.
- Trước khi báo xong: build, bộ test của các crate đã sửa, `openspec validate --all --strict` đều đạt; mọi ô trong `tasks.md` đã đánh dấu.
- Dữ liệu người dùng ở lại trên máy; không thêm lời gọi AI đám mây nếu dữ liệu chưa qua Shield AI. Không đưa khóa bí mật vào repo.
- Cuối phiên, nhắc người dùng ghi sheet Daily, Tracking change và Kiểm thử.
