# Thiết kế sơ bộ (Preliminary Design) — `add-legacy-encoding-vi`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

TCVN3 và VNI là bảng mã 8-bit đặt chữ có dấu vào vùng ký tự Latin-1; PDF tạo từ font này không có ToUnicode đúng.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Chuyển khi đọc chữ, không sửa tệp.

**Không thuộc phạm vi:**
- Ghi lại lớp chữ vào PDF.

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Nhận biết
- **Phương án sơ bộ:** Theo tiền tố tên font (`.Vn`, `VNI-`) trong từ điển font của đoạn chữ.
- **Cần chốt:** Có thêm nhận biết theo thống kê ký tự khi tên font bị đổi không.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Chuyển nhầm chữ Latin-1 thật]** → **Giảm thiểu:** Chỉ chuyển khi tên font khớp; có công tắc tắt.
