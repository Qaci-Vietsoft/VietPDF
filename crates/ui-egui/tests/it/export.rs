//! Export a PDF ▸ Image and Text from the real shell (egui_kittest).

use std::path::Path;
use std::sync::Arc;

use crate::support::AppHarness as _;
use craft::host::{ManualJobs, Picked, ScriptedFiles};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const FIXTURE: &[u8] = b"%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /MediaBox [0 0 200 100] >> endobj
3 0 obj << /Type /Page /Parent 2 0 R >> endobj
4 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 100 200] >> endobj
trailer << /Root 1 0 R >>
%%EOF";

#[test]
fn export_dialogs_write_images_and_text() {
    let files = Arc::new(ScriptedFiles::answering((0..3).map(|_| Picked::Paths(vec!["/out".into()]))));
    let jobs = Arc::new(ManualJobs::new());
    let host = crate::support::host_with(jobs.clone(), files.clone());
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::support::test_app(host);
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app.open_bytes(&egui::Context::default(), "doc.pdf", None, FIXTURE.to_vec()).unwrap();
            app
        }
    });
    h.run_steps(4);
    assert!(h.execute("export.image"));
    h.run_steps(2);
    h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Export to Image");
    h.get_by_label("Export").click();
    h.run_steps(4);
    jobs.run_all();
    h.run_steps(4);
    let first = files.file(Path::new("/out/doc_page_1.png")).expect("page 1 written");
    let second = files.file(Path::new("/out/doc_page_2.png")).expect("page 2 written");
    assert_ne!(first, second, "one file per page");
    h.get_by_label_contains("Exported 2 images");
    assert!(h.execute("export.text"));
    h.run_steps(2);
    h.get_by_label("Export").click();
    h.run_steps(4);
    jobs.run_all();
    h.run_steps(4);
    assert!(files.file(Path::new("/out/doc.txt")).is_some());
    // Export all images: this document has none, and says so.
    assert!(h.execute("export.all_images"));
    h.run_steps(2);
    h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Export All Images");
    h.get_by_label("Export").click();
    h.run_steps(4);
    jobs.run_all();
    h.run_steps(4);
    h.get_by_label_contains("Exported 0 images");
}

/// add-compress-create-export, scenario "Xuất phạm vi trang ra ảnh PNG ở 150 DPI": pages 2–4 of a
/// 10-page document, at 150 pixels/inch, into a folder with a Vietnamese name.
#[test]
fn exporting_pages_2_to_4_at_150_dpi_writes_three_pngs_into_a_vietnamese_folder() {
    let mut pdf = String::from("%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n");
    let kids: Vec<String> = (0..10).map(|i| format!("{} 0 R", 3 + i)).collect();
    pdf += &format!("2 0 obj << /Type /Pages /Kids [{}] /Count 10 /MediaBox [0 0 288 144] >> endobj\n", kids.join(" "));
    for i in 0..10 {
        pdf += &format!("{} 0 obj << /Type /Page /Parent 2 0 R >> endobj\n", 3 + i);
    }
    pdf += "trailer << /Root 1 0 R >>\n%%EOF";
    let folder = "/Xuất ảnh/Trang chọn";
    let files = Arc::new(ScriptedFiles::answering([Picked::Paths(vec![folder.into()])]));
    let jobs = Arc::new(ManualJobs::new());
    let host = crate::support::host_with(jobs.clone(), files.clone());
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::support::test_app(host);
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "Báo cáo.pdf", None, pdf.into_bytes()).unwrap();
        app.export_draft.dpi = 150.0;
        app.export_draft.range = craft::pages::PageRange { scope: craft::pages::PageScope::Range, from: 2, to: Some(4), ..Default::default() };
        app
    });
    h.run_steps(4);
    assert!(h.execute("export.image"));
    h.run_steps(2);
    h.get_by_label("Export").click();
    h.run_steps(4);
    let started = std::time::Instant::now();
    jobs.run_all();
    assert!(started.elapsed() < std::time::Duration::from_millis(3000), "{:?}", started.elapsed());
    h.run_steps(4);
    h.get_by_label_contains("Exported 3 images");
    for page in [1, 5, 10] {
        assert!(files.file(&Path::new(folder).join(format!("Báo cáo_page_{page}.png"))).is_none(), "page {page} is outside the range");
    }
    for page in 2..=4 {
        let png = files.file(&Path::new(folder).join(format!("Báo cáo_page_{page}.png"))).unwrap_or_else(|| panic!("page {page} written"));
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "page {page} is a PNG");
        // IHDR: width and height, big-endian, right after the signature and the chunk header.
        let size = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
        // 288 x 144 pt is 4 x 2 inches: 600 x 300 px at 150 pixels/inch.
        assert_eq!((size(16), size(20)), (600, 300), "page {page}");
    }
}
