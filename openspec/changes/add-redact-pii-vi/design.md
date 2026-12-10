# Thiết kế sơ bộ (Preliminary Design) — `add-redact-pii-vi`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

Upstream có che theo regex; thiếu mẫu Việt Nam. Quy trình VietSoft yêu cầu dữ liệu ở lại trên máy.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Phát hiện trên máy, không gọi mạng.

**Không thuộc phạm vi:**
- Mô hình AI nhận dạng tên người, địa chỉ (để đợt sau).

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Bộ phát hiện
- **Phương án sơ bộ:** Regex có kiểm tra độ dài và ngữ cảnh (từ khóa "CCCD", "STK", "tài khoản") trước, thay bằng Shield AI dùng chung khi có.
- **Cần chốt:** Giao diện của Shield AI dùng chung.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Gợi ý nhầm hoặc sót]** → **Giảm thiểu:** Người dùng luôn duyệt trước khi áp dụng; bộ test có cả trường hợp âm tính.
