//! Test bổ sung của agent kiểm thử (kiểm lần 2, 17/12/2026) cho add-viewing-search-vi, các
//! scenario "Chưa có test":
//!
//! - #1 "Mở tệp PDF tên tiếng Việt trên Windows" (mở từ đĩa và kéo thả).
//! - #2 "Mở tệp tên tiếng Việt dạng tổ hợp (NFD) trên macOS": chạy trên Windows với tên tệp NFD
//!   ghi thẳng lên NTFS (NTFS giữ nguyên dạng NFD). Chưa chạy trên macOS/APFS và Finder.
//! - #12 "Sao chép văn bản PDF bị tách dấu NFD cho kết quả NFC".

use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use unicode_normalization::UnicodeNormalization;

use crate::support;
use crate::support::{AppHarness as _, RecordingClipboard};

/// A temporary folder with a Vietnamese name, removed when dropped.
struct VietDir(std::path::PathBuf);

impl VietDir {
    fn new(test: &str, folder: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("vietpdf-qa-{test}-{}", std::process::id())).join(folder);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for VietDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

/// A one-page PDF whose page reads `text`, made by the engine with its bundled face.
fn vietnamese_pdf(title: &str, text: &str) -> Vec<u8> {
    pdfcraft_engine::Session::new().create_from_text(title, text).unwrap().as_ref().clone()
}

fn empty_harness() -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "vi").unwrap();
            app
        }
    });
    h.run_steps(3);
    h
}

/// Steps until the first page of the newest tab is drawn and its text layer is in, then the time it took.
fn wait_first_page(h: &mut Harness<'static, PdfCraftApp>, started: Instant, tabs: usize) -> Duration {
    for _ in 0..1500 {
        h.run_steps(1);
        let ready = {
            let app = h.state();
            app.views.len() == tabs && app.views.last().is_some_and(|v| v.glyph_screen_pos(0, 0).is_some()) && !app.render_pending()
        };
        if ready {
            return started.elapsed();
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("trang đầu chưa hiển thị sau {:?}", started.elapsed());
}

fn tab_name(app: &PdfCraftApp, tab: usize) -> String {
    app.session.get(app.views[tab].id).unwrap().name.clone()
}

fn tab_path(app: &PdfCraftApp, tab: usize) -> Option<String> {
    app.session.get(app.views[tab].id).unwrap().path.clone()
}

/// A file dropped on the window, as the windowing layer hands it over.
#[derive(Debug)]
struct Dropped {
    path: std::path::PathBuf,
    bytes: Vec<u8>,
}

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.path
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(self.bytes.clone())
    }
}

/// add-viewing-search-vi #1, scenario "Mở tệp PDF tên tiếng Việt trên Windows".
///
/// GIVEN `Tài liệu hướng dẫn (mẫu) — số 01.pdf` trong thư mục tên tiếng Việt; WHEN mở bằng chọn tệp
/// (đường dẫn) hoặc kéo thả; THEN trang đầu hiển thị trong ≤ 1.500 ms, tên trên tab giữ đúng dấu
/// (NFC như trên đĩa), không mở URL nào. Ghi chú: đo trên bản debug, gồm cả thời gian dựng khung;
/// "không yêu cầu mạng" chỉ kiểm qua lệnh mở URL của app, không bắt gói tin.
#[test]
fn scenario_mo_tep_pdf_ten_tieng_viet_tren_windows() {
    let dir = VietDir::new("open-vi", "Thư mục tài liệu tiếng Việt");
    let name = "Tài liệu hướng dẫn (mẫu) — số 01.pdf";
    assert!(name.nfc().eq(name.chars()), "tên trong spec là NFC");
    let path = dir.0.join(name);
    let pdf = vietnamese_pdf("Hướng dẫn", "Trang một: Cộng hòa Xã hội Chủ nghĩa Việt Nam");
    std::fs::write(&path, &pdf).unwrap();
    assert!(pdf.len() <= 20 * 1024 * 1024);

    // Chọn tệp: cùng đường dẫn hộp thoại Mở trả về.
    let mut h = empty_harness();
    let started = Instant::now();
    h.state_mut().open_path(&path.to_string_lossy());
    let took = wait_first_page(&mut h, started, 1);
    eprintln!("mở bằng đường dẫn: trang đầu sau {} ms", took.as_millis());
    assert_eq!(tab_name(h.state(), 0), name, "tên tab giữ nguyên dấu, đúng Unicode");
    assert_eq!(tab_path(h.state(), 0).as_deref(), Some(&*path.to_string_lossy()), "đúng tệp trên đĩa");
    h.get_by_role_and_label(Role::Tab, name);
    let urls = support::step_collecting_urls(&mut h, 10);
    assert!(urls.is_empty(), "không mở URL nào: {urls:?}");
    assert!(took <= Duration::from_millis(1500), "trang đầu hiển thị trong ≤ 1.500 ms, đo được {} ms", took.as_millis());

    // Kéo thả tệp từ đĩa vào cửa sổ.
    let mut h = empty_harness();
    let file: egui::DroppedFileHandle = std::sync::Arc::new(Dropped { path: path.clone(), bytes: Vec::new() });
    let started = Instant::now();
    support::input::drop_files(&mut h, [file]);
    let took = wait_first_page(&mut h, started, 1);
    eprintln!("mở bằng kéo thả: trang đầu sau {} ms", took.as_millis());
    assert_eq!(tab_name(h.state(), 0), name, "kéo thả: tên tab giữ nguyên dấu");
    h.get_by_role_and_label(Role::Tab, name);
    let doc = h.state().session.get(h.state().views[0].id).unwrap();
    assert_eq!(doc.bytes.as_slice(), pdf.as_slice(), "kéo thả: đọc đúng tệp trên đĩa");
    assert!(took <= Duration::from_millis(1500), "kéo thả: trang đầu trong ≤ 1.500 ms, đo được {} ms", took.as_millis());
}

/// add-viewing-search-vi #2, scenario "Mở tệp tên tiếng Việt dạng tổ hợp (NFD) trên macOS".
///
/// Chạy trên Windows: tên thư mục và tên tệp được ghi ở dạng NFD (như APFS/HFS+ trả về). THEN
/// trang đầu hiển thị, tên trên tab đủ dấu không bị tách dấu (dạng dựng sẵn NFC), và mục Tệp gần
/// đây mở lại đúng tệp đó. CHƯA chạy trên macOS (Finder, APFS).
#[test]
fn scenario_mo_tep_ten_nfd_kieu_macos_hien_du_dau_va_mo_lai_tu_tep_gan_day() {
    let folder_nfd: String = "Báo cáo năm".nfd().collect();
    let name_nfc = "Báo cáo tổng kết.pdf";
    let name_nfd: String = name_nfc.nfd().collect();
    assert_ne!(name_nfd, name_nfc, "tên NFD khác tên NFC theo code point");
    let dir = VietDir::new("open-nfd", &folder_nfd);
    let path = dir.0.join(&name_nfd);
    std::fs::write(&path, vietnamese_pdf("Báo cáo", "Báo cáo tổng kết năm 2026")).unwrap();
    // Tên trên đĩa đúng là NFD (NTFS không chuẩn hóa).
    let on_disk: Vec<String> = std::fs::read_dir(&dir.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(on_disk, [name_nfd.clone()], "tệp trên đĩa mang tên NFD");

    let mut h = empty_harness();
    let started = Instant::now();
    h.state_mut().open_path(&path.to_string_lossy());
    wait_first_page(&mut h, started, 1);
    let shown = tab_name(h.state(), 0);
    assert_eq!(shown.nfc().collect::<String>(), name_nfc, "tab là đúng tệp đó");
    assert!(
        !shown.chars().any(|c| ('\u{300}'..='\u{36F}').contains(&c)),
        "tên trên tab không bị tách dấu (không còn dấu tổ hợp rời): {:?}",
        shown.chars().map(|c| format!("U+{:04X}", c as u32)).collect::<Vec<_>>()
    );
    h.get_by_role_and_label(Role::Tab, name_nfc);

    // Tệp gần đây: đóng tab rồi mở lại từ danh sách.
    let (recent_name, recent_path) =
        h.state().recent.first().map(|r| (r.name.clone(), r.path.clone())).expect("tệp vào danh sách Tệp gần đây");
    assert_eq!(recent_name.nfc().collect::<String>(), name_nfc, "mục gần đây đúng tên: {recent_name:?}");
    assert!(recent_name.chars().all(|c| !('\u{300}'..='\u{36F}').contains(&c)), "mục gần đây không tách dấu: {recent_name:?}");
    assert!(h.execute("file.close"));
    h.run_steps(3);
    assert!(h.state().views.is_empty(), "đã đóng tab");
    let started = Instant::now();
    h.state_mut().open_recent(&recent_path);
    wait_first_page(&mut h, started, 1);
    let reopened = tab_path(h.state(), 0).expect("mở lại từ đĩa");
    assert_eq!(std::fs::canonicalize(&reopened).unwrap(), std::fs::canonicalize(&path).unwrap(), "Tệp gần đây mở lại đúng tệp NFD trên đĩa");
}

/// A Helvetica page whose `/ToUnicode` gives every vowel with its marks as separate combining
/// characters (NFD): "Tiếng Việt cộng hòa" in 19 shown characters, 26 code points.
fn nfd_text_pdf() -> Vec<u8> {
    let cmap = "/CIDInit /ProcSet findresource begin
12 dict begin
begincmap
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def
/CMapName /QA-NFD def
/CMapType 2 def
1 begincodespacerange
<00> <FF>
endcodespacerange
1 beginbfrange
<20> <7E> <0020>
endbfrange
4 beginbfchar
<80> <006503020301>
<81> <006503230302>
<82> <006F03230302>
<83> <006F0300>
endbfchar
endcmap
CMapName currentdict /CMap defineresource pop
end
end";
    let content = r"BT /F1 14 Tf 20 150 Td (Ti\200ng Vi\201t c\202ng h\203a) Tj ET";
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding /ToUnicode 6 0 R >>".to_string(),
        format!("<< /Length {} >>\nstream\n{cmap}\nendstream", cmap.len()),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

/// add-viewing-search-vi #12, scenario "Sao chép văn bản PDF bị tách dấu NFD cho kết quả NFC".
///
/// GIVEN trang có chuỗi NFD "Tiếng Việt cộng hòa"; WHEN chọn toàn bộ chữ rồi Sao chép; THEN
/// clipboard nhận đúng chuỗi NFC, 19 code point, không còn dấu tổ hợp.
#[test]
fn scenario_sao_chep_van_ban_nfd_cho_ket_qua_nfc() {
    let want = "Ti\u{1EBF}ng Vi\u{1EC7}t c\u{1ED9}ng h\u{F2}a";
    assert_eq!(want.chars().count(), 19);
    let source: String = want.nfd().collect();
    assert_eq!(source.chars().count(), 26, "chuỗi nguồn trên trang là NFD, dài hơn 19");
    let clipboard = RecordingClipboard::default();
    let app_clipboard = clipboard.clone();
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::support::app_with_clipboard(app_clipboard);
            app.set_option(&egui::Context::default(), "language", "vi").unwrap();
            app.open_bytes(&egui::Context::default(), "nfd.pdf", None, nfd_text_pdf()).unwrap();
            app
        }
    });
    let mut loaded = false;
    for _ in 0..300 {
        h.run_steps(2);
        if h.state_mut().views[0].select_all() {
            loaded = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(loaded, "lớp chữ của trang đã nạp");
    let selected = h.state().views[0].selected_text().unwrap_or_default();
    assert_eq!(selected.nfc().collect::<String>(), want, "lớp chữ đọc đúng chuỗi trên trang (đã kiểm ToUnicode NFD)");
    assert!(h.execute("edit.copy"));
    h.step();
    let copied = clipboard.copied().expect("clipboard có nội dung");
    let points: Vec<String> = copied.chars().map(|c| format!("U+{:04X}", c as u32)).collect();
    assert_eq!(copied, want, "clipboard là chuỗi NFC: {points:?}");
    assert_eq!(copied.chars().count(), 19, "19 code point dựng sẵn: {points:?}");
    assert!(!copied.chars().any(|c| ('\u{300}'..='\u{36F}').contains(&c)), "không còn dấu tổ hợp: {points:?}");
}
