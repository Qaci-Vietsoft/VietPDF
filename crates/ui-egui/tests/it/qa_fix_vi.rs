//! Test tái hiện các lỗi trong báo cáo kiểm thử VietPDF 0.2.4 (25/12/2026), change `fix-loi-0-2-4`.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;

use crate::support::AppHarness as _;

/// A one-page PDF with the word "needle" three times.
fn three_needles() -> Vec<u8> {
    let body = "BT /F1 14 Tf 60 700 Td (needle) Tj ET BT /F1 14 Tf 60 500 Td (needle) Tj ET BT /F1 14 Tf 60 300 Td (needle) Tj ET";
    format!(
        "%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj\n\
         4 0 obj << /Length {} >>\nstream\n{body}\nendstream\nendobj\n5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
         trailer << /Root 1 0 R >>\n%%EOF",
        body.len()
    )
    .into_bytes()
}

/// The app in `lang` with `bytes` open as `name`.
fn app_with(lang: &'static str, name: &'static str, bytes: Vec<u8>) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", lang).unwrap();
            app.open_bytes(&egui::Context::default(), name, None, bytes).unwrap();
            app
        }
    });
    h.run_steps(4);
    h
}

/// Opens the find bar on "needle" and waits for its three matches.
fn find_needles(h: &mut Harness<'static, PdfCraftApp>) {
    h.state_mut().views[0].open_find();
    h.state_mut().views[0].find.as_mut().unwrap().query = "needle".into();
    h.state_mut().views[0].rerun_find();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while std::time::Instant::now() < deadline && h.state().views[0].find.as_ref().unwrap().matches.len() < 3 {
        h.run_steps(1);
    }
    assert_eq!(h.state().views[0].find.as_ref().unwrap().matches.len(), 3);
    h.run_steps(2);
}

fn any_label_starts(h: &Harness<'static, PdfCraftApp>, prefix: &str) -> bool {
    h.query_all_by(|n| n.label().is_some_and(|l| l.starts_with(prefix))).next().is_some()
}

/// C-02 (lỗi 1): the find bar's arrow buttons step through the matches one at a time, as Enter and F3 do. (QA
/// asked for a check by hand; here the arrows already worked before the fix round, so no code was changed for it.)
#[test]
fn find_bar_arrows_step_through_the_matches() {
    let mut h = app_with("en", "find.pdf", three_needles());
    find_needles(&mut h);
    let current = |h: &Harness<'static, PdfCraftApp>| h.state().views[0].find.as_ref().unwrap().matches.current();
    let arrow = |h: &Harness<'static, PdfCraftApp>, name: &str| {
        let name = name.to_string();
        h.get_by(move |n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(&name))).click();
    };
    arrow(&h, "Find Next");
    h.run_steps(3);
    let first = current(&h);
    arrow(&h, "Find Next");
    h.run_steps(3);
    let first = first.expect("a current match");
    assert_eq!(current(&h), Some((first + 1) % 3), "the down arrow goes to the next match, one step");
    arrow(&h, "Find Previous");
    h.run_steps(3);
    assert_eq!(current(&h), Some(first), "the up arrow goes back one step");
}

/// M-08 (lỗi 4): the find bar's arrows are named in Vietnamese.
#[test]
fn find_bar_arrows_are_named_in_vietnamese() {
    let mut h = app_with("vi", "tìm.pdf", three_needles());
    find_needles(&mut h);
    assert!(!any_label_starts(&h, "Find Next") && !any_label_starts(&h, "Find Previous"));
    assert!(any_label_starts(&h, "Tìm tiếp") && any_label_starts(&h, "Tìm lùi"));
}

/// M-06 (lỗi 3): the About window's line of parts is in Vietnamese and keeps the licences.
#[test]
fn about_window_names_its_parts_in_vietnamese() {
    let mut h = app_with("vi", "doc.pdf", three_needles());
    h.set_option("dialog", "about").unwrap();
    h.run_steps(4);
    assert!(h.query_by_label_contains("Rendering:").is_none());
    assert!(h.query_by_label_contains("bootstrap").is_none());
    h.get_by_label_contains("Kết xuất: hayro");
    h.get_by_label_contains("(OFL)");
}

/// Ngôn ngữ (báo thêm 28/12): ô Ngôn ngữ giao diện ở "Tự động" xổ ra các ngôn ngữ khác và chọn được.
#[test]
fn interface_language_dropdown_lists_the_languages_from_auto() {
    if crate::support::skip_without_catalogs("interface_language_dropdown_lists_the_languages_from_auto") {
        return;
    }
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "auto").unwrap();
            app.set_option(&egui::Context::default(), "dialog", "preferences").unwrap();
            app
        }
    });
    h.run_steps(4);
    h.get_by_role_and_label(Role::ComboBox, "Interface language").click();
    h.run_steps(3);
    for name in ["Tiếng Việt", "English", "Deutsch"] {
        assert!(h.query_all_by_label(name).next().is_some(), "the open list shows {name}");
    }
    h.get_by_label("Tiếng Việt").click();
    h.run_steps(3);
    assert_eq!(h.get_by_role_and_label(Role::ComboBox, "Ngôn ngữ giao diện").value().as_deref(), Some("Tiếng Việt"));
}
