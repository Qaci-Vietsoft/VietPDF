# Thiết kế sơ bộ (Preliminary Design) — `add-shared-review`

> **Trạng thái:** Phương án sơ bộ cho đợt sau MVP; chốt lại khi change được đưa vào kế hoạch tuần.

## Bối cảnh (Context)

Upstream có xuất/nhập XFDF, phù hợp làm định dạng đồng bộ bình luận. Đăng nhập dùng tài khoản Viet Dragon AI của V-Launcher.

## Mục tiêu / Không thuộc phạm vi (Goals / Non-Goals)

**Mục tiêu:**
- Đồng bộ bình luận, hàng đợi offline.

**Không thuộc phạm vi:**
- Soạn thảo cùng lúc nội dung.

## Các quyết định thiết kế sơ bộ (Decisions)

### 1. Định dạng đồng bộ
- **Phương án sơ bộ:** Mỗi bình luận là một bản ghi có id ổn định, trao đổi dạng XFDF rút gọn.
- **Cần chốt:** Hạ tầng máy chủ và nơi lưu dữ liệu.

## Rủi ro và cách giảm thiểu (Risks / Trade-offs)

- **[Rủi ro: Dữ liệu rời khỏi máy]** → **Giảm thiểu:** Chỉ gửi sau khi người dùng bắt đầu đợt xem xét; ghi rõ trong giao diện.
