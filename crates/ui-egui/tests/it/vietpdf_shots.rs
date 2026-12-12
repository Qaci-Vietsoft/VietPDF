//! VietPDF: screenshots of the main screens in the Vietnamese interface, for reports and the UI
//! design review. Runs only with `VIETPDF_UI_SHOTS=<folder>`; otherwise it does nothing.
//!
//! `VIETPDF_UI_SHOTS=out cargo test -p pdfcraft-ui-egui --test it vietpdf_shots -- --nocapture`

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use pdfcraft_engine::{Edit, NewAnnotation, Session, Shape, Style};
use pdfcraft_ui_egui::PdfCraftApp;

use crate::support::AppHarness as _;

const SIZE: egui::Vec2 = egui::vec2(1440.0, 900.0);

const REPORT: &str = "BÁO CÁO TIẾN ĐỘ DỰ ÁN VIETPDF\n\
Đơn vị: Công ty Cổ phần VietSoft — Phòng Phát triển Sản phẩm\n\
Người lập: Nguyễn Minh Trí · Ngày 12/12/2026\n\n\
1. Mục tiêu\n\
VietPDF là trình xem và chỉnh sửa PDF tiếng Việt chạy hoàn toàn offline, thuộc bộ ứng dụng Viet Dragon AI 2027.\n\n\
2. Tiến độ tuần này\n\
- Tìm kiếm không dấu: gõ \"nguyen\" tìm được \"Nguyễn\", \"phuong an\" tìm được \"phương án\".\n\
- Hộp chữ, chữ ký và biểu mẫu hiển thị đủ dấu tiếng Việt.\n\
- Nén tệp dưới dung lượng mục tiêu (ví dụ dưới 10 MB để nộp cổng dịch vụ công).\n\
- Tạo PDF từ ảnh và từ tài liệu VietWord, VietCell, VietSlide.\n\
- Tắt JavaScript mặc định để an toàn khi mở tệp lạ.\n\n\
3. Kế hoạch\n\
Mốc M1 ngày 18/12/2026: VietPDF cùng VietCell và VietSlide lên Viet Dragon AI.\n\
\u{c}PHỤ LỤC A — DANH SÁCH TÍNH NĂNG MVP\n\n\
Xem, tìm kiếm, chú thích, sắp xếp trang, nén, tạo PDF, xuất ảnh, điền và ký, bảo vệ, in, lưu.\n\
Ông Nguyễn Văn An đã kiểm tra phương án dự phòng.\n\
\u{c}PHỤ LỤC B — GHI CHÚ\n\n\
Trang này dùng để minh họa sắp xếp trang.";

/// The app in Vietnamese with the sample report open, or `None` when no folder is asked for.
fn shots() -> Option<std::path::PathBuf> {
    let dir = std::path::PathBuf::from(std::env::var_os("VIETPDF_UI_SHOTS")?);
    std::fs::create_dir_all(&dir).unwrap();
    Some(dir)
}

fn harness(open: bool) -> Harness<'static, PdfCraftApp> {
    let report = Session::new().create_from_text("Báo cáo tiến độ", REPORT).unwrap().to_vec();
    let mut h = Harness::builder().with_size(SIZE).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.comment_prefs.author = "Nguyễn Minh Trí".into();
        if open {
            app.open_bytes(&egui::Context::default(), "Báo cáo tiến độ VietPDF.pdf", None, report.clone()).unwrap();
        }
        app
    });
    h.run_steps(6);
    h
}

fn save(h: &mut Harness<'static, PdfCraftApp>, dir: &std::path::Path, name: &str) {
    h.run_steps(4);
    let _gpu = crate::gpu();
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    println!("saved {name}.png");
}

/// The screen point of the user-space point (`x`, `y`) on page 1.
fn page_point(h: &Harness<'static, PdfCraftApp>, x: f32, y: f32) -> egui::Pos2 {
    let s = h.state();
    let page = &s.session.get(s.views[0].id).unwrap().info.pages[0];
    let xf = pdfcraft_ui_egui::canvas::PageXform {
        rect: s.views[0].page_screen_rect(0).expect("on screen"),
        rot: s.views[0].view.rotation,
        pw: page.width,
        ph: page.height,
    };
    let p = page.user_to_view(x, y);
    xf.norm_to_screen(p[0] / xf.pw, p[1] / xf.ph)
}

fn comment(h: &mut Harness<'static, PdfCraftApp>, page: usize, shape: Shape, text: &str) {
    let id = h.state().views[0].id;
    let style = Style::default_for(&shape);
    let edit = Edit::AddAnnotation(NewAnnotation { page, shape, style, contents: text.into(), author: "Nguyễn Minh Trí".into() });
    h.state_mut().session.apply(id, edit).unwrap();
    h.run_steps(2);
}

#[test]
fn vietpdf_shots() {
    let Some(dir) = shots() else { return };

    let mut h = harness(false);
    save(&mut h, &dir, "01-trang-chu");

    let mut h = harness(true);
    save(&mut h, &dir, "02-xem-tai-lieu");

    // Search without marks: "nguyen" finds "Nguyễn".
    let mut h = harness(true);
    assert!(h.execute("edit.advanced_search"));
    h.run_steps(2);
    h.state_mut().views[0].find.as_mut().expect("the search opens").query = "nguyen".into();
    crate::support::wait_until(&mut h, "the pages are searched", |app| app.views[0].find.as_ref().is_some_and(|f| !f.matches.is_empty()));
    h.state_mut().views[0].rerun_find();
    save(&mut h, &dir, "03-tim-khong-dau");

    // Comments in Vietnamese: a text box and a note, with the Comments panel.
    let mut h = harness(true);
    comment(&mut h, 0, Shape::TextBox { rect: [80.0, 380.0, 340.0, 440.0], font_size: 14.0 }, "Đề nghị chỉnh sửa — Phương án (đợt 1)");
    comment(&mut h, 0, Shape::Note { at: [360.0, 430.0], icon: pdfcraft_engine::NoteIcon::Comment }, "Đã kiểm tra phương án dự phòng");
    assert!(h.execute("comment.list"));
    save(&mut h, &dir, "04-binh-luan");

    let mut h = harness(true);
    assert!(h.execute("page.organize"));
    save(&mut h, &dir, "05-sap-xep-trang");

    // Fill & Sign: the signature pad with the author's Vietnamese name, then the signature placed.
    let mut h = harness(true);
    assert!(h.execute("sign.fill.signature"));
    h.run_steps(3);
    save(&mut h, &dir, "06-tao-chu-ky");
    h.get_by_label("Áp dụng").click();
    h.run_steps(3);
    let p = page_point(&h, 100.0, 380.0);
    h.hover_at(p);
    h.run_steps(1);
    h.drag_at(p);
    h.run_steps(1);
    h.drop_at(p);
    h.run_steps(3);
    assert!(
        h.state().session.get(h.state().views[0].id).unwrap().info.annotations.iter().any(|a| a.subtype == "Stamp"),
        "the typed signature is on the page"
    );
    save(&mut h, &dir, "06-dien-va-ky");

    for (command, name) in [
        ("protect.password", "07-bao-ve-mat-khau"),
        ("optimize.target", "08-nen-duoi-dung-luong"),
        ("export.image", "09-xuat-anh"),
        ("print.dialog", "10-in"),
        ("app.preferences", "11-tuy-chon"),
        ("help.about", "12-gioi-thieu"),
    ] {
        let mut h = harness(true);
        assert!(h.execute(command), "{command}");
        h.run_steps(3);
        save(&mut h, &dir, name);
    }
}
