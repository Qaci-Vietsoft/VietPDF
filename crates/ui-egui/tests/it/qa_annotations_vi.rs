//! Test bổ sung của agent kiểm thử (kiểm lần 2, 17/12/2026) cho add-annotations, scenario
//! "Tự động xuống dòng chính xác với chữ có dấu trong hộp chữ".

use egui::{Pos2, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use pdfcraft_render::{PageRenderer, RenderRequest, RequestKind};
use pdfcraft_ui_egui::PdfCraftApp;

use crate::support::AppHarness as _;

const PAGE: (f32, f32) = (420.0, 300.0);
const SCALE: f32 = 4.0;

fn harness() -> Harness<'static, PdfCraftApp> {
    let blank = pdfcraft_engine::Session::new().create_blank(PAGE.0.into(), PAGE.1.into(), 1).unwrap();
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app.open_bytes(&egui::Context::default(), "hop-chu.pdf", None, blank.to_vec()).expect("opens");
            app.set_option(&egui::Context::default(), "left", "closed").unwrap();
            app.set_option(&egui::Context::default(), "author", "Tester").unwrap();
            // Không viền, để chỉ đếm mực của chữ.
            app.comment_prefs.set_width(pdfcraft_ui_egui::comments::CommentTool::TextBox, 0.0);
            app
        }
    });
    h.run_steps(4);
    crate::support::settle(&mut h);
    h
}

/// The screen point of page point (x, y) (user space, origin bottom-left).
fn at(h: &Harness<'static, PdfCraftApp>, x: f32, y: f32) -> Pos2 {
    let r = h.state().views[0].page_screen_rect(0).expect("page 1 on screen");
    pos2(r.left() + x / PAGE.0 * r.width(), r.top() + (PAGE.1 - y) / PAGE.1 * r.height())
}

fn drag(h: &mut Harness<'static, PdfCraftApp>, from: Pos2, to: Pos2) {
    h.hover_at(from);
    h.run_steps(1);
    h.drag_at(from);
    h.run_steps(1);
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
        h.run_steps(1);
    }
    h.drop_at(to);
    h.run_steps(3);
}

fn text_box(h: &mut Harness<'static, PdfCraftApp>, from: (f32, f32), to: (f32, f32), text: &str) -> [f32; 4] {
    h.set_option("quick", "freetext").unwrap();
    let (a, b) = (at(h, from.0, from.1), at(h, to.0, to.1));
    drag(h, a, b);
    h.query_all_by(|n| n.placeholder() == Some("Type text")).next().expect("the text box composer").type_text(text);
    h.run_steps(2);
    h.get_by_label("Post").click();
    h.run_steps(3);
    let s = h.state();
    let all = &s.session.get(s.views[0].id).unwrap().info.annotations;
    let mine: Vec<_> = all.iter().filter(|a| a.contents.as_deref() == Some(text)).collect();
    mine.last().unwrap_or_else(|| panic!("no text box {text:?}: {all:?}")).rect
}

/// The number of inked pixels of the 4× page raster inside page rect `r` (user space), and their
/// bounding box in page points.
fn ink(rgba: &[u8], width: u32, height: u32, r: [f32; 4]) -> (usize, Option<[f32; 4]>) {
    let (x0, x1) = ((r[0] * SCALE).floor().max(0.0) as u32, ((r[2] * SCALE).ceil() as u32).min(width));
    let (y0, y1) = (((PAGE.1 - r[3]) * SCALE).floor().max(0.0) as u32, (((PAGE.1 - r[1]) * SCALE).ceil() as u32).min(height));
    let mut n = 0;
    let mut b: Option<[u32; 4]> = None;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * width + x) * 4) as usize;
            if rgba[i] < 160 || rgba[i + 1] < 160 || rgba[i + 2] < 160 {
                n += 1;
                b = Some(b.map_or([x, y, x, y], |[a, c, d, e]| [a.min(x), c.min(y), d.max(x), e.max(y)]));
            }
        }
    }
    (n, b.map(|[a, c, d, e]| [a as f32 / SCALE, PAGE.1 - (e + 1) as f32 / SCALE, (d + 1) as f32 / SCALE, PAGE.1 - c as f32 / SCALE]))
}

/// add-annotations / annotation-vietnamese-font, scenario "Tự động xuống dòng chính xác với chữ
/// có dấu trong hộp chữ".
///
/// GIVEN hộp chữ rộng cố định 180 pt chứa đoạn tiếng Việt dài nhiều dòng (4 dòng ở 180 pt) có dấu xếp chồng (ệ, ự, ở, ẫ,
/// cả chữ hoa Ẫ Ỗ Ự); WHEN hệ thống ngắt dòng và tính chiều cao hộp; THEN 0 dấu bị cắt khỏi khung.
/// Cách kiểm: cùng đoạn chữ đặt vào hộp thứ hai cùng rộng 180 pt nhưng cao dư; nếu hộp do app tính
/// cao cắt mất dấu trên cùng hay nét móc dưới cùng thì số điểm mực trong hộp ít hơn hộp cao dư.
#[test]
fn scenario_tu_dong_xuong_dong_chu_co_dau_trong_hop_chu_180pt() {
    let text = "Ẫ Ỗ Ự nghiệp vụ ổn định, lực lượng ở đâu cũng sẵn sàng; dẫn đầu mọi việc, giữ đủ dấu ở từng dòng.";
    let mut h = harness();
    // Hộp do app tính chiều cao: kéo 180 pt × 10 pt, chữ tràn thì hộp giãn xuống.
    let fitted = text_box(&mut h, (20.0, 290.0), (200.0, 280.0), text);
    // Hộp đối chứng cao dư: cùng 180 pt rộng, cao 200 pt.
    let tall = text_box(&mut h, (220.0, 290.0), (400.0, 90.0), text);
    assert!((fitted[2] - fitted[0] - 180.0).abs() < 1.5, "hộp giữ rộng 180 pt: {fitted:?}");
    assert!((tall[2] - tall[0] - 180.0).abs() < 1.5, "hộp đối chứng rộng 180 pt: {tall:?}");
    let height = fitted[3] - fitted[1];
    eprintln!("hộp app tính: {fitted:?} (cao {height} pt); hộp đối chứng: {tall:?}");

    let state = h.state();
    let bytes = state.session.save_bytes(state.views[0].id).unwrap();
    let mut r = PageRenderer::new(bytes, Default::default());
    let page = r.render(RenderRequest { page: 0, kind: RequestKind::Pixels, scale: SCALE, ..Default::default() });
    assert!(page.error.is_none(), "{:?}", page.error);
    let (w, hgt) = (page.width, page.height);
    let (n_fit, box_fit) = ink(&page.rgba, w, hgt, fitted);
    let (n_tall, box_tall) = ink(&page.rgba, w, hgt, tall);
    eprintln!("mực trong hộp app tính: {n_fit} điểm, khung mực {box_fit:?}; hộp đối chứng: {n_tall} điểm, khung mực {box_tall:?}");
    let (box_fit, box_tall) = (box_fit.expect("có chữ trong hộp"), box_tall.expect("có chữ trong hộp đối chứng"));
    // Nhiều dòng: chiều cao mực ở hộp đối chứng ít nhất 3 dòng (khoảng cách dòng 12 pt × 1,2) và
    // không quá 4 dòng (đoạn này ngắt thành 4 dòng ở 180 pt với phông tiếng Việt).
    let ink_height = box_tall[3] - box_tall[1];
    assert!(ink_height > 2.0 * 14.4 && ink_height < 4.0 * 14.4 + 12.0, "đoạn chữ chiếm 3–4 dòng: mực cao {ink_height} pt");
    // Cùng một khối chữ ở hai hộp: cùng chiều cao mực, cùng số điểm mực.
    assert!(((box_fit[3] - box_fit[1]) - ink_height).abs() < 0.5, "không mất phần trên hay dưới: {box_fit:?} vs {box_tall:?}");
    assert!(n_fit.abs_diff(n_tall) * 200 <= n_tall, "0 dấu bị cắt: {n_fit} vs {n_tall} điểm mực");
    // Mực nằm trọn trong khung hộp, kể cả dấu trên cùng và nét móc dưới cùng.
    assert!(box_fit[3] <= fitted[3] && box_fit[1] >= fitted[1], "mực {box_fit:?} trong khung {fitted:?}");
    // Không có mực tràn ngay dưới hộp (chữ bị đẩy ra ngoài khung).
    let below = [fitted[0], fitted[1] - 20.0, fitted[2], fitted[1]];
    assert_eq!(ink(&page.rgba, w, hgt, below).0, 0, "không có chữ tràn ra dưới khung");
}
