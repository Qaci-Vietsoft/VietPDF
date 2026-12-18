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

/// A PDF string of `s` in UTF-16BE, as PDF text strings with Vietnamese letters are written.
fn utf16(s: &str) -> String {
    let mut hex = String::from("<FEFF");
    for unit in s.encode_utf16() {
        hex.push_str(&format!("{unit:04X}"));
    }
    hex.push('>');
    hex
}

/// One page with a layer ("Ghi chú nháp") and an attached file ("Biên bản họp.txt").
fn layers_and_attachments() -> Vec<u8> {
    let content = "BT /F1 18 Tf 72 720 Td (Hop dong dich vu - ban nhap) Tj ET\n/OC /L1 BDC BT /F1 12 Tf 72 690 Td (Draft) Tj ET EMC\n";
    let note = "Biên bản họp ngày 12/12/2026";
    let objs: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R /OCProperties << /OCGs [5 0 R 8 0 R] /D << /ON [5 0 R 8 0 R] /Order [5 0 R 8 0 R] >> >> /Names << /EmbeddedFiles << /Names [(a) 7 0 R] >> >> >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 595 842] >>".into(),
        "<< /Type /Page /Parent 2 0 R /Contents 9 0 R /Resources << /Font << /F1 4 0 R >> /Properties << /L1 5 0 R >> >> >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
        format!("<< /Type /OCG /Name {} >>", utf16("Ghi chú nháp")),
        format!("<< /Type /EmbeddedFile /Length {} >>\nstream\n{note}\nendstream", note.len()),
        format!("<< /Type /Filespec /F (bien-ban-hop.txt) /UF {} /Desc {} /EF << /F 6 0 R >> >>", utf16("Biên bản họp.txt"), utf16("Biên bản họp phòng sản phẩm")),
        format!("<< /Type /OCG /Name {} >>", utf16("Chữ ký và con dấu")),
        format!("<< /Length {} >>\nstream\n{content}endstream", content.len()),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offs = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offs.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let x = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offs {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{x}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

/// The app in Vietnamese with `name` open from `bytes`.
fn harness_with(name: &'static str, bytes: Vec<u8>, panel: Option<&'static str>) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(SIZE).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.open_bytes(&egui::Context::default(), name, None, bytes.clone()).unwrap();
        if let Some(panel) = panel {
            app.set_option(&egui::Context::default(), "panel", panel).unwrap();
        }
        app
    });
    h.run_steps(6);
    h
}

/// `VIETPDF_DEMO_PDF=<file>` writes the sample report the screenshots show, for a live demo.
#[test]
fn vietpdf_demo_pdf() {
    let Some(path) = std::env::var_os("VIETPDF_DEMO_PDF") else { return };
    std::fs::write(path, Session::new().create_from_text("Báo cáo tiến độ", REPORT).unwrap().as_slice()).unwrap();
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

    // Create PDF from images: three of the screenshots above become a three-page PDF.
    let images: Vec<(String, Vec<u8>)> = ["01-trang-chu", "03-tim-khong-dau", "08-nen-duoi-dung-luong"]
        .iter()
        .map(|n| (format!("{n}.png"), std::fs::read(dir.join(format!("{n}.png"))).unwrap()))
        .collect();
    let created = Session::new().create_from_images(&images).unwrap().to_vec();
    let mut h = harness_with("Ảnh chụp màn hình VietPDF.pdf", created, None);
    assert!(h.execute("page.organize"));
    save(&mut h, &dir, "13-tao-pdf-tu-anh");

    // Layers and attachments of a document that has them.
    let mut h = harness_with("Hợp đồng dịch vụ.pdf", layers_and_attachments(), Some("layers"));
    save(&mut h, &dir, "14-lop");
    let mut h = harness_with("Hợp đồng dịch vụ.pdf", layers_and_attachments(), Some("attachments"));
    save(&mut h, &dir, "15-tep-dinh-kem");

    // Save: closing an edited document asks whether to save it.
    let mut h = harness(true);
    comment(&mut h, 0, Shape::TextBox { rect: [80.0, 380.0, 340.0, 440.0], font_size: 14.0 }, "Đã duyệt nội dung");
    assert!(h.execute("file.close"));
    h.run_steps(3);
    save(&mut h, &dir, "16-luu");
}

/// Store screenshots (VietLauncher banner) from the user's own files, which stay out of the repo:
/// `VIETPDF_STORE_SHOTS=<folder> VIETPDF_SHOT_TEXT=<a Vietnamese PDF> VIETPDF_SHOT_ART=<a drawing PDF>`.
/// The AI answer comes from a mock service at 127.0.0.1, written from the page it cites.
#[test]
fn vietpdf_store_shots() {
    let (Some(dir), Some(text), Some(art)) =
        (std::env::var_os("VIETPDF_STORE_SHOTS"), std::env::var_os("VIETPDF_SHOT_TEXT"), std::env::var_os("VIETPDF_SHOT_ART"))
    else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = std::fs::read(text).unwrap();
    let art = std::fs::read(art).unwrap();
    let open = |name: &'static str, bytes: &Vec<u8>, author: &'static str| {
        let bytes = bytes.clone();
        let mut h = Harness::builder().with_size(SIZE).build_eframe(move |cc| {
            crate::support::install_runtime(&cc.egui_ctx);
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "vi").unwrap();
            app.comment_prefs.author = author.into();
            // The desktop app's layout (rail, ribbon, page bar), as people see it.
            app.vietpdf_layout = true;
            app.set_left_open(false);
            if !name.is_empty() {
                app.open_bytes(&egui::Context::default(), name, None, bytes.clone()).unwrap();
            }
            app
        });
        h.run_steps(8);
        h
    };

    let mut h = open("", &Vec::new(), "Nguyễn Văn An");
    save(&mut h, &dir, "1-man-hinh-chinh");

    // Search without marks: "bach dang" finds "Bạch Đằng".
    let mut h = open("Ba trận Bạch Đằng.pdf", &text, "Nguyễn Văn An");
    assert!(h.execute("edit.advanced_search"));
    h.run_steps(2);
    h.state_mut().views[0].find.as_mut().expect("the search opens").query = "bach dang".into();
    crate::support::wait_until(&mut h, "the pages are searched", |app| app.views[0].find.as_ref().is_some_and(|f| !f.matches.is_empty()));
    h.state_mut().views[0].rerun_find();
    save(&mut h, &dir, "2-tim-khong-dau");

    // The AI assistant answering from the page it cites.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        use std::io::{BufRead, Read, Write};
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line.trim_end().is_empty() {
                break;
            }
            if let Some((k, v)) = line.split_once(':')
                && k.eq_ignore_ascii_case("content-length")
            {
                length = v.trim().parse().unwrap();
            }
        }
        reader.read_exact(&mut vec![0; length]).unwrap();
        let answer = "Năm 938, Ngô Quyền chỉ huy quân dân ta đánh tan quân Nam Hán do Hoằng Tháo làm chủ tướng trên sông Bạch Đằng [Trang 1]. Chiến thắng này chấm dứt hơn một nghìn năm Bắc thuộc, mở ra thời kì độc lập lâu dài của dân tộc [Trang 1].";
        let reply = serde_json::json!({ "content": [{ "type": "text", "text": answer }] }).to_string();
        write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len()).unwrap();
    });
    let mut h = open("Ba trận Bạch Đằng.pdf", &text, "Nguyễn Văn An");
    h.state_mut().ai.base_url = Some(base);
    h.state_mut().ai.provider = Some(pdfcraft_ai::Provider::Claude);
    h.state_mut().ai.api_key = "sk-ant-api03-xxxxxxxxxxxxxxxx".into();
    h.state_mut().ai.question = "Chiến thắng Bạch Đằng năm 938 do ai chỉ huy và có ý nghĩa gì?".into();
    // The chat beside the page (the design's "Hỏi AI trong panel"), opened from the rail.
    h.query_all_by_label("Hỏi AI").next().unwrap().click();
    h.run_steps(4);
    h.query_all_by_role_and_label(egui::accesskit::Role::Button, "Hỏi").last().unwrap().click();
    let start = std::time::Instant::now();
    while h.state().ai.answer.is_none() {
        assert!(start.elapsed() < std::time::Duration::from_secs(30), "the assistant answers");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    save(&mut h, &dir, "3-tro-ly-ai");

    // Fill & Sign on the drawing: the typed Vietnamese signature under the rose.
    let mut h = open("Hoa hồng.pdf", &art, "Nguyễn Minh Trí");
    // The drawing's strokes carry the author name of the computer they were drawn on: keep the Comments panel shut.
    let ctx = h.ctx.clone();
    h.state_mut().set_option(&ctx, "panel", "none").unwrap();
    h.run_steps(2);
    assert!(h.execute("sign.fill.signature"));
    h.run_steps(3);
    h.get_by_label("Áp dụng").click();
    h.run_steps(3);
    let (pw, ph) = { let s = h.state(); let page = &s.session.get(s.views[0].id).unwrap().info.pages[0]; (page.width, page.height) };
    let p = page_point(&h, pw * 0.72, ph * 0.62);
    h.hover_at(p);
    h.run_steps(1);
    h.drag_at(p);
    h.run_steps(1);
    h.drop_at(p);
    h.run_steps(3);
    save(&mut h, &dir, "4-ky-ten");

    let mut h = open("Ba trận Bạch Đằng.pdf", &text, "Nguyễn Văn An");
    assert!(h.execute("page.organize"));
    h.run_steps(20);
    save(&mut h, &dir, "5-sap-xep-trang");

}

/// The AI assistant's settings and chat cards (Refine UI AI, after VietSlide's design), for the UI review.
/// Runs only with `VIETPDF_AI_SHOTS=<folder>`. The AI tools' states are set, not this computer's.
#[test]
fn vietpdf_ai_shots() {
    let Some(dir) = std::env::var_os("VIETPDF_AI_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    use pdfcraft_ui_egui::ToolState;
    let report = Session::new().create_from_text("Báo cáo tiến độ", REPORT).unwrap().to_vec();
    let mut h = Harness::builder().with_size(SIZE).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.set_left_open(false);
        app.open_bytes(&egui::Context::default(), "Báo cáo tiến độ VietPDF.pdf", None, report.clone()).unwrap();
        app
    });
    h.run_steps(8);
    h.query_all_by_label("Hỏi AI").next().unwrap().click();
    h.run_steps(4);
    save(&mut h, &dir, "ai-1-ket-noi-mot-cham");

    h.query_all_by_label("Tùy chọn khác").next().unwrap().click();
    crate::support::wait_until(&mut h, "the tool checks", |app| app.ai.tools.iter().all(|row| row.state != ToolState::Checking));
    let set = |h: &mut Harness<'static, PdfCraftApp>, states: [ToolState; 3]| {
        for (row, state) in h.state_mut().ai.tools.iter_mut().zip(states) {
            row.state = state;
            row.error = None;
        }
    };
    set(&mut h, [ToolState::SignedOut, ToolState::SignedIn, ToolState::Missing]);
    h.state_mut().ai.provider = Some(pdfcraft_ai::Provider::Codex);
    h.run_steps(2);
    // An AI account in use: the API keys stay folded away.
    assert!(h.query_by_label("Khóa API").is_none());
    save(&mut h, &dir, "ai-2-cau-hinh");

    set(&mut h, [ToolState::SigningIn, ToolState::SignedIn, ToolState::Installing]);
    save(&mut h, &dir, "ai-3-dang-cai-va-dang-nhap");

    h.query_all_by_label("Tùy chọn khác: khóa API").next().unwrap().click();
    h.state_mut().ai.provider = Some(pdfcraft_ai::Provider::Gemini);
    h.run_steps(2);
    save(&mut h, &dir, "ai-4-khoa-api");

    h.state_mut().ai.provider = Some(pdfcraft_ai::Provider::Codex);
    h.state_mut().ai.settings_open = false;
    save(&mut h, &dir, "ai-5-da-ket-noi");
}
