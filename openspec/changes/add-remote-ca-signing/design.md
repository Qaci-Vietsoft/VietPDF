# Thiết kế sơ bộ (Preliminary Design) — `add-remote-ca-signing`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

Ký từ xa của CA Việt Nam theo mô hình: ứng dụng tính băm, gửi lên dịch vụ, người dùng xác nhận trên điện thoại, dịch vụ trả chữ ký CMS.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Chỉ gửi giá trị băm.
- Dùng chung đường nhúng chữ ký với `add-local-digital-signing-vn`.

**Không thuộc phạm vi:**
- Lưu mật khẩu tài khoản CA.

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Kiến trúc adapter
- **Phương án sơ bộ:** Trait `RemoteSigner` với một adapter cho mỗi CA, cấu hình URL dịch vụ theo môi trường thử/thật.
- **Cần chốt:** CA nào làm trước.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: API mỗi CA một kiểu]** → **Giảm thiểu:** Tách adapter theo CA, test bằng máy chủ giả lập.
