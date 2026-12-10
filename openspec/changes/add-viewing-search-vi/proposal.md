# Đề xuất: Xem PDF, tìm kiếm tiếng Việt không dấu và Việt hóa giao diện (`add-viewing-search-vi`)

## Vì sao (Why)

VietPDF cần hoàn thiện trải nghiệm đọc PDF cơ bản trên desktop Windows 10/11 x64 và macOS ở trạng thái **offline hoàn toàn** và tối ưu cho tiếng Việt trước khi phát triển các nhóm tính năng chỉnh sửa, chú thích hay AI. Kết quả khảo sát upstream `storytold/pdfcraft` (commit `bc6ae04`, xem [upstream-audit.md](../../../docs/upstream-audit.md)) cho thấy phần lớn chức năng xem PDF và 98,4% chuỗi giao diện tiếng Việt (`vi`) đã có sẵn, nhưng còn thiếu hai khả năng cốt lõi cho người dùng Việt Nam (**tìm không dấu** và **chuẩn hóa NFC khi sao chép**), đồng thời còn bật mặc định kiểm tra cập nhật qua mạng lúc khởi động và mang thương hiệu ArtCraft.

## Thay đổi chính (What Changes)

- **Kiểm chứng và chuẩn hóa khả năng xem PDF trên nền `pdfcraft`**: mở file (gồm đường dẫn/tên file tiếng Việt trên Windows và macOS, kể cả tên tệp dạng NFD của macOS), phóng to sâu theo ô, chế độ xem liên tục / 1 trang / 2 trang / toàn màn hình, chế độ đọc (Read mode), nhiều tab, panel bookmark và thumbnail, nhãn trang, giao diện sáng / tối / theo hệ thống.
- **Bổ sung tìm kiếm tiếng Việt không dấu**: mở rộng cơ chế tìm kiếm trong cả thanh tìm nhanh (`Ctrl+F`) và bảng tìm kiếm nâng cao (`Ctrl+Shift+F`) để truy vấn không dấu (ví dụ `nguyen`, `duong`, `dinh`) khớp được văn bản có dấu tiếng Việt (`Nguyễn`, `đường`, `Đinh`) ở cả dạng Unicode dựng sẵn (NFC) lẫn tổ hợp (NFD), vẫn giữ tương thích với tùy chọn phân biệt hoa/thường và toàn từ.
- **Bổ sung chuẩn hóa Unicode NFC khi sao chép chữ**: mọi thao tác sao chép chữ từ vùng chọn, chọn toàn tài liệu hoặc sao chép rich text (HTML + plain text) đều chuẩn hóa đầu ra về dạng NFC trước khi ghi vào clipboard, bảo đảm dán sang VietWord, Word, trình duyệt không bị lỗi tách dấu.
- **Hoàn thiện Việt hóa giao diện và thích ứng offline / F-Eco**:
  - Bổ sung phần chuỗi còn thiếu của catalog tiếng Việt (`vi`, hiện 2.851/2.897 chuỗi theo thống kê `cargo xtask i18n-report` trong `docs/localization-parity.md`) và định hướng mặc định ưu tiên tiếng Việt khi chạy ở môi trường người dùng Việt Nam.
  - Tắt mặc định kiểm tra cập nhật qua GitHub khi khởi động (`update_check_at_start`) để tuân thủ ràng buộc offline và nhường cơ chế cập nhật cho F-Launcher.
  - Gỡ bỏ thương hiệu ArtCraft (tên, logo SVG, liên kết cộng đồng Discord trên thanh tiêu đề và hộp thoại Giới thiệu) theo yêu cầu của `docs/brand/LICENSE-brand.txt`, thay bằng nhận diện VietPDF.

### Không làm (Out of scope)

- Đọc to bằng giọng tiếng Việt (PDF-01.4, đợt Beta).
- Chuyển chữ mã cũ TCVN3/VNI sang Unicode khi sao chép, tìm (PDF-16.1, đợt Beta).
- Khung giao diện chung VietSoft (theme từ token, thanh tiêu đề, thanh trạng thái): ngoài việc thay thương hiệu ArtCraft ở change này, phần còn lại để change riêng.

### Điểm cần người duyệt chốt

- Cơ chế cập nhật (V-Launcher thay cho `craft-update`) và chiến lược fork/đồng bộ `craft-i18n` (fork riêng hay gửi PR ngược về `storytold/craft-i18n`).

## Liên kết

- App: VietPDF. Tab VS-FEAT-01: Xem.
- Dòng VS-FEAT-01: PDF-01.1 (Mở, phóng to, 1/2 trang, thu nhỏ, bookmark; Việt hóa giao diện · C+V · MVP · Must), PDF-01.2 (Tìm, chọn và sao chép chữ; tìm không dấu, sao chép NFC · C+V · MVP · Must), PDF-01.3 (Reading mode, chế độ tối · C · MVP · Must).
- Nhóm việc WBS: 4.2 Xem (2,25 ngày công). Mốc: M1 · 18/12/2026.
- ADR liên quan: không có.

## Năng lực (Capabilities)

### Năng lực mới (New Capabilities)

- `pdf-viewing`: Mở, hiển thị, điều hướng, thu phóng và quản lý nhiều tab tài liệu PDF trên desktop offline (bao gồm chế độ đọc, giao diện sáng/tối và đường dẫn tiếng Việt).
- `vietnamese-search-copy`: Tìm kiếm chữ thời gian thực (thanh tìm nhanh và bảng tìm kiếm nâng cao) hỗ trợ tiếng Việt không dấu, cùng chọn và sao chép văn bản theo thứ tự đọc chuẩn hóa Unicode NFC.
- `vietnamese-ui-offline`: Giao diện người dùng tiếng Việt đầy đủ, cấu hình mặc định offline không gọi mạng lúc khởi động và nhận diện thương hiệu VietPDF độc lập khỏi ArtCraft.

### Năng lực sửa đổi (Modified Capabilities)

- *(Không có — đây là change đầu tiên của dự án, `openspec/specs/` hiện chưa có spec nền.)*

## Tác động (Impact)

- **Crate/module upstream dự kiến ảnh hưởng** (chỉ định hướng khảo sát, chưa sửa code ở giai đoạn spec):
  - `pdfcraft-render`: `crates/render/src/text.rs` (`fold_case`), `crates/render/src/text/search.rs` (`find`, `find_in_text`).
  - `pdfcraft-ui-egui`: `crates/ui-egui/src/app/clipboard.rs` (`copy_selected_text`), `crates/ui-egui/src/state.rs` (`DocumentCopyJob::text`), `crates/ui-egui/src/canvas/find.rs`, `crates/ui-egui/src/panels/search_ui.rs`, `crates/ui-egui/src/i18n.rs`, `crates/ui-egui/src/app.rs` (`update_check_at_start`), `crates/ui-egui/src/chrome.rs`, `crates/ui-egui/src/dialogs/about.rs`, `crates/ui-egui/src/dialogs/preferences.rs`.
  - Repo phụ thuộc ngoài: `storytold/craft-i18n` (`locales/vi/common.tsv`, `locales/vi/pdfcraft.tsv` được ghim bởi `craft-i18n.rev`).
- **Ràng buộc ngoài**: Không telemetry, không kết nối mạng lúc khởi động, tuân thủ danh sách giấy phép F-Eco (`MIT OR Apache-2.0` của `pdfcraft`, xác minh thêm giấy phép font đi kèm `epaint_default_fonts` / `craft-fonts` khi đóng gói), sẵn sàng đóng gói phát hành qua F-Eco (`f-app.toml`).
