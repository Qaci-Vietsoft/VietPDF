# Báo cáo kiểm thử: add-ai-plugin

- Ngày chạy: 17/12/2026. Commit: `393497d` (nhánh `mvp-wave1`).
- Máy: Windows 11 Home 10.0.26300, x64. **Chưa thử macOS.** Mọi test dùng dịch vụ giả tại 127.0.0.1; không gọi AI thật.
- Lệnh chung: `cargo test -j 2 -p <gói> <đích> -- <bộ lọc>`. Mọi lệnh trả mã thoát 0.
- Quy ước: **Đạt** = test có sẵn chạy đạt và kiểm đủ phần chính của THEN. **Đạt một phần** = test đạt nhưng chỉ kiểm một phần THEN. **Không đạt** = bản build làm khác spec. **Chưa có test** = không có test tự động.

## Bảng kết quả

| # | Scenario | Test | Lệnh | Kết quả | Bằng chứng | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | Tài liệu 100 trang chỉ gửi trang khớp | `only_the_pages_about_the_question_are_chosen_with_or_without_diacritics`, `only_the_chosen_pages_are_sent_each_under_its_page_number` | `pdfcraft-ai --test it only_the_` | Đạt | `2 passed; 0 failed; 10 filtered out` | 100 trang, chỉ trang 18 và 42 được chọn và gửi, có dấu hay không dấu. Test dùng cụm "giá thuê kho" thay cho "hạn mức bảo lãnh"; 1.000 ms không đo |
| 2 | Bấm trích dẫn nhảy tới trang nguồn | `ai_assistant::the_assistant_answers_in_vietnamese_from_the_pages_it_sent_and_a_citation_goes_to_its_page`, `citations_are_read_back` | `pdfcraft-ui-egui --test it`, `pdfcraft-ai --test it` | Đạt | 2 × `1 passed; 0 failed` | Đang ở trang 1, bấm "Trang 18" thì tới trang 18 trong ≤ 200 ms |
| 3 | Kết nối Ollama cục bộ khi offline | (không có) | — | **Không đạt** | `grep -rniE "ollama\|11434" crates apps --include=*.rs` → 0 dòng; `enum Provider` trong `crates/ai/src/lib.rs` chỉ có `VietSoft, Claude, OpenAi, Gemini` | Bản build không có nhà cung cấp Ollama. Test gần nhất `vietsoft_ai_asks_the_ai_vietlauncher_provides_without_a_key` (1 passed) dùng AI cục bộ của VietLauncher qua 127.0.0.1, không phải Ollama 11434 |
| 4 | API key không lộ, không tự gọi mạng | `ai_assistant::nothing_is_sent_without_a_key_and_the_key_is_not_saved`, `nothing_is_sent_without_a_key_a_question_or_text_and_the_key_is_never_printed` | `pdfcraft-ui-egui --test it`, `pdfcraft-ai --test it` | Đạt một phần | 2 × `1 passed; 0 failed` | Khóa không có trong bản chụp cài đặt và không bị in ra; không gửi gì khi chưa hỏi. Chưa đọc tệp Preferences thật trên đĩa; chưa theo dõi lưu lượng khi mở tệp mới |

Tổng 4 scenario: **Đạt 2 · Đạt một phần 1 · Không đạt 1 · Chưa có test 0**.

## Lỗi tìm thấy

- **L-01 (Cao)**: không có nhà cung cấp Ollama (#3).
  - Spec đòi chọn `Ollama`, gửi tới `127.0.0.1:11434` khi máy không có Internet.
  - Trong bản build, danh sách nhà cung cấp chỉ có VietSoft AI, Claude, OpenAI, Gemini.
  - Nếu chế độ "AI cục bộ qua VietLauncher" được coi là thay thế Ollama, cần PIC sửa spec; người kiểm không tự quyết.
- **L-02 (Thấp)**: #4 chưa kiểm tệp cấu hình trên đĩa. Đề nghị thêm test đọc tệp Preferences sau khi lưu và tìm chuỗi khóa.

## Ngoài spec đã thử

- Không thử thêm (không gọi dịch vụ AI thật theo quy tắc).

## Kết luận

**Không đạt** vì #3 (lỗi Cao L-01). Các phần chọn trang gửi đi và trích dẫn trang đều đạt.

## Cần người duyệt chéo chạy lại

- Chạy lại các lệnh trong bảng trên `393497d`.
- PIC xác nhận phạm vi Ollama ở M1. Nếu giữ trong spec, cần cài đặt rồi kiểm lại trên máy có Ollama chạy, rút mạng.
