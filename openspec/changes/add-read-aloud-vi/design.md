# Thiết kế sơ bộ (Preliminary Design) — `add-read-aloud-vi`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

Upstream chưa có TTS. Hai hệ điều hành mục tiêu đều có giọng tiếng Việt cài được: Windows (giọng "An" của OneCore) và macOS (giọng "Linh").

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Đọc offline bằng giọng hệ điều hành.
- Dùng lại thứ tự đọc của `pdfcraft-render`.

**Không thuộc phạm vi:**
- Giọng đọc AI đám mây.

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Thư viện TTS
- **Phương án sơ bộ:** Dùng crate `tts` bọc WinRT/SAPI và AVFoundation sau một trait nội bộ để thay được về sau.
- **Cần chốt:** Giấy phép và mức hỗ trợ chọn giọng theo ngôn ngữ trên từng hệ điều hành.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Máy người dùng không có giọng tiếng Việt]** → **Giảm thiểu:** Phát hiện trước khi đọc và hướng dẫn cài; không rơi về giọng tiếng Anh.
