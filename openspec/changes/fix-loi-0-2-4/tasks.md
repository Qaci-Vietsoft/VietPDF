# Công việc triển khai (Tasks) — `fix-loi-0-2-4`

> Nguồn: báo cáo kiểm thử 25/12/2026 (17 lỗi). Mỗi lỗi: test tái hiện trước, rồi sửa, rồi chạy test; mỗi lỗi một commit ghi mã lỗi.

## 1. Lỗi chính

- [x] 1.1 M-09 (lỗi 6): trả lại nội dung hộp dấu trang khi Hủy; test tích hợp Bates → Hủy → Đầu trang và chân trang, Hình mờ → Hủy → Nền.
- [x] 1.2 I-02 (lỗi 2): thông báo mật khẩu sai qua `tl!`, cùng các thông báo mật khẩu khác; test giao diện vi.
- [x] 1.3 M-08 (lỗi 4, 5, 15): tiêu đề Tìm tiếp / Tìm lùi; bỏ mã lệnh trong tooltip; nhãn nút Về tất cả công cụ; hàng catalog cho tên trợ năng của framework; lý do nút bị tắt theo mã lệnh; Thuộc tính trường báo cần chọn trường; test tooltip, lý do (test đơn vị) và thông báo.
- [x] 1.4 H-07 (lỗi 10): thuật ngữ "chứng thư số" trong catalog; ngày hết hạn `dd/mm/yyyy`; nhãn "Đã hết hạn"; không chọn sẵn chứng thư hết hạn; unit test chọn sẵn và test hiển thị.
- [x] 1.5 M-06 (lỗi 3): dòng thành phần trong Giới thiệu qua `tl!`, giữ ISC/OFL; test giao diện vi.

## 2. Lỗi nhỏ

- [x] 2.1 C-02 (lỗi 1): test bấm nút mũi tên (mỗi lần một kết quả). Test đạt ngay trên code 0.2.4, nên không tái hiện được lỗi; báo cáo ghi lỗi này chờ bấm tay xác nhận, nên không sửa code (sửa vòng có thể làm mỗi lần bấm nhảy hai kết quả).
- [x] 2.2 F-06 (lỗi 7): tên tab trích xuất, bản đã ký, phiên bản; hàm `io_error` cho lỗi hệ điều hành ở luồng mở tệp và khôi phục; unit test `io_error` và catalog. (Các thông báo lưu/ghi tệp truyền lỗi của engine/host, chưa đổi.)
- [x] 2.3 I-06 (lỗi 8): chân bảng Xóa nội dung nhạy cảm; test nút không bị cắt sau khi đánh dấu.
- [x] 2.4 M-06 Phím tắt (lỗi 9): hàng catalog cho chữ của hộp Phím tắt; test giao diện vi.
- [x] 2.5 D-05/D-06 (lỗi 11, 16): Đám mây, Con dấu `Ready`; nhãn "Đã lên kế hoạch" thay cho mã đợt; bỏ nhãn "Sẵn sàng"; test bảng công cụ.
- [x] 2.6 K-01 (lỗi 12): "(mặc định)" và chữ còn thiếu của hộp In; tiêu đề mục viết hoa sẵn; ghi chú rộng hết khung; test hộp In.
- [x] 2.7 M-09 (lỗi 13): giữ "&" trong nhãn menu; test nhãn menu.
- [x] 2.8 J-07 (lỗi 14): số trang hiện tại trong Quét & OCR; test hộp OCR ở trang 1. (Kiểm tra trợ năng không hiện hàng Trang hiện tại, không đổi.)
- [x] 2.9 D-06 (lỗi 17): phông đậm cho chữ dự phòng trên con dấu; unit test trong `pdfcraft-fonts`; test con dấu có sẵn của `pdfcraft-annot` vẫn đạt.

## 3. Ngôn ngữ mặc định (yêu cầu thêm 28/12/2026)

- [x] 3.0 Giao diện tiếng Việt mặc định trên app desktop; lưu lựa chọn dưới khóa `ui_language`, bỏ khóa `language` cũ; unit test.

## 4. Hồi quy

- [x] 4.1 Chạy toàn bộ test của các crate đã sửa (ui-egui, engine, fonts, annot) và `openspec validate --all --strict`.
- [x] 4.2 Build release một lần ở cuối (pdfcraft.exe, 25/12/2026, phiên bản vẫn ghi 0.2.4); build lại bản 0.2.5 sau mục 3.
- [ ] 4.3 Chạy lại bộ VietPDF-test-kit cho các test đã LỖI trên bản 0.2.4 (C-02, H-07, I-02, M-06, M-08, M-09) và các lỗi nhỏ.
