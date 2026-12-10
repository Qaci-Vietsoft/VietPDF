# Thiết kế sơ bộ (Preliminary Design) — `add-ocr-vi`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

Engine mặc định của upstream (`ocrs`) không nhận dấu tiếng Việt và vướng giấy phép CC-BY-SA; Tesseract nhận tiếng Việt khá tốt với dữ liệu `vie`.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- OCR tiếng Việt offline trong bản cài.

**Không thuộc phạm vi:**
- Chữ viết tay.

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Engine
- **Phương án sơ bộ:** Tesseract (Apache-2.0) và `vie.traineddata` (`tessdata_best` hoặc `tessdata_fast` tùy dung lượng), chạy trong `pdfcraft-ocr-worker` tách tiến trình.
- **Cần chốt:** Chọn `best` hay `fast` theo dung lượng bản cài và độ chính xác đo được.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Bản cài tăng dung lượng]** → **Giảm thiểu:** Cho tải gói ngôn ngữ riêng qua V-Launcher nếu dung lượng vượt giới hạn.
