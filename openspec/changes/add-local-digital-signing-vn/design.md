# Thiết kế sơ bộ (Preliminary Design) — `add-local-digital-signing-vn`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

Upstream ký được PAdES B-B qua kho chứng thư Windows (CNG). Token có minidriver CNG có thể ký qua đường này; token khác cần PKCS#11.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Ký PAdES B-B bằng token PKCS#11 và kho chứng thư hệ điều hành.
- Mẫu hiển thị chữ ký tiếng Việt.

**Không thuộc phạm vi:**
- Ký từ xa, B-T/B-LT, nhiều người ký.

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Nạp PKCS#11
- **Phương án sơ bộ:** Dùng crate `cryptoki` (Apache-2.0) nạp động thư viện của token do người dùng chọn hoặc tự dò theo đường dẫn mặc định của các CA.
- **Cần chốt:** Danh sách đường dẫn thư viện token mặc định theo CA.

### 2. PIN
- **Phương án sơ bộ:** Chỉ giữ PIN trong bộ nhớ trong thời gian ký, không ghi đĩa, không ghi log.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Không có token thật để kiểm thử]** → **Giảm thiểu:** Dùng SoftHSM cho test tự động; mượn token thật cho kiểm thử bản phát hành.
