//! Test bổ sung của agent kiểm thử (kiểm lần 2, 17/12/2026) cho các scenario "Chưa có test":
//!
//! - add-forms-security, "Mở tệp đã ký bằng trình đọc khác": phần tự động hóa được (vị trí, kích
//!   thước chữ ký ảnh giữ nguyên sau khi lưu và mở lại; tệp không mang chữ ký số). Phần mở bằng
//!   Acrobat Reader, Edge hoặc Chrome vẫn là kiểm thủ công.
//! - add-batch-cli-mcp, "OCR thư mục tệp scan": máy có dữ liệu OCR thì kiểm đủ THEN; máy không có
//!   thì kiểm báo lỗi tiếng Việt, không ghi tệp và tệp nguồn không đổi.

use pdfcraft_automation::{Automation, Content};
use pdfcraft_engine::Session;
use serde_json::{Value, json};

fn encode_png(w: u32, h: u32, layout: craft_image_codecs::ChannelLayout, data: Vec<u8>) -> Vec<u8> {
    let img = craft_image_codecs::Image::from_u8(w, h, layout, data).unwrap();
    craft_image_codecs::encode(&img, craft_image_codecs::Format::Png, &craft_image_codecs::EncodeOptions::default()).unwrap()
}

fn decode_rgba(data: &[u8]) -> (u32, u32, Vec<u8>) {
    let img = craft_image_codecs::decode(data).unwrap();
    (img.width(), img.height(), img.to_rgba8())
}

fn ok(a: &mut Automation, tool: &str, args: Value) -> Value {
    match a.call(tool, &args) {
        Ok(mut c) => match c.remove(0) {
            Content::Json(v) => v,
            other => panic!("{tool}: expected JSON, got {other:?}"),
        },
        Err(e) => panic!("{tool} {args}: {e}"),
    }
}

fn render(a: &mut Automation, doc: u64, dpi: u32) -> (u32, u32, Vec<u8>) {
    let output = a.call("page_render", &json!({ "doc": doc, "page": 1, "dpi": dpi })).unwrap();
    let Content::Png { data, .. } = &output[0] else { panic!("page_render gives a PNG") };
    decode_rgba(data)
}

fn png_of(a: &mut Automation, doc: u64, dpi: u32) -> Vec<u8> {
    let output = a.call("page_render", &json!({ "doc": doc, "page": 1, "dpi": dpi })).unwrap();
    let Content::Png { data, .. } = &output[0] else { panic!("page_render gives a PNG") };
    data.clone()
}

/// The bounding box [x0, y0, x1, y1] (pixels, top-left origin, x1/y1 exclusive) of the dark pixels.
fn ink_box(w: u32, rgba: &[u8]) -> Option<[u32; 4]> {
    let mut b: Option<[u32; 4]> = None;
    for (i, px) in rgba.chunks_exact(4).enumerate() {
        if px[0] < 128 && px[1] < 128 && px[2] < 128 {
            let (x, y) = (i as u32 % w, i as u32 / w);
            b = Some(match b {
                None => [x, y, x + 1, y + 1],
                Some([x0, y0, x1, y1]) => [x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)],
            });
        }
    }
    b
}

fn tempdir(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("vietpdf-qa-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// add-forms-security / image-signature-initials, scenario "Mở tệp đã ký bằng trình đọc khác".
///
/// GIVEN chữ ký hình ảnh đặt trên trang 1 rồi lưu; WHEN mở lại; THEN chữ ký ở đúng vị trí và kích
/// thước như lúc đặt, và tệp không có chữ ký số. Kiểm được tự động: mở lại bằng VietPDF (vị trí,
/// kích thước, điểm ảnh), cấu trúc tệp không có trường chữ ký số (`/FT /Sig`, `/ByteRange`,
/// `/SigFlags`, `/Perms`) nên trình đọc khác không có gì để báo là chữ ký số. Hiển thị trên
/// Acrobat Reader, Edge, Chrome: kiểm thủ công.
#[test]
fn scenario_mo_tep_da_ky_anh_bang_trinh_doc_khac_giu_vi_tri_kich_thuoc_khong_co_chu_ky_so() {
    let dir = tempdir("image-signature-other-reader").join("Hồ sơ ký");
    std::fs::create_dir_all(&dir).unwrap();
    // 120×40 px, nền trong suốt, nét mực đen ở x 40..80, y 10..30.
    let rgba: Vec<u8> = (0..40)
        .flat_map(|y| (0..120).flat_map(move |x| if (40..80).contains(&x) && (10..30).contains(&y) { [0, 0, 0, 255] } else { [0, 0, 0, 0] }))
        .collect();
    std::fs::write(dir.join("Chữ ký Nguyễn Văn Đạt.png"), encode_png(120, 40, craft_image_codecs::ChannelLayout::Rgba, rgba)).unwrap();
    let mut a = Automation::new().with_root(&dir).unwrap();
    let doc = ok(&mut a, "doc_create", json!({ "from": "blank", "width": 200, "height": 300 }))["doc"].as_u64().unwrap();
    // Mép trái x = 20 pt, tâm dọc y = 60 pt (tính từ trên). Ảnh 3:1 vừa khung 150 × 32 pt: 96 × 32 pt.
    ok(&mut a, "fill_sign_add", json!({ "doc": doc, "page": 1, "type": "signature", "at": [20, 60], "path": "Chữ ký Nguyễn Văn Đạt.png" }));
    let placed = ok(&mut a, "comment_list", json!({ "doc": doc }));
    let rect_placed = placed["comments"][0]["rect"].clone();
    let want = [20.0, 44.0, 116.0, 76.0];
    let got: Vec<f64> = rect_placed.as_array().unwrap_or_else(|| panic!("rect in {placed}")).iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.5), "đặt ở [20, 44, 116, 76] pt (từ trên trái): {got:?}");
    let (w, _, before) = render(&mut a, doc, 72);
    let ink_before = ink_box(w, &before).expect("có mực chữ ký");
    // Nét mực chiếm 1/3 giữa chiều rộng và 1/2 giữa chiều cao của ảnh: x 52..84, y 52..68 (pt = px ở 72 dpi).
    let expect_ink = [52, 52, 84, 68];
    assert!(ink_before.iter().zip(expect_ink).all(|(g, w)| g.abs_diff(w) <= 1), "mực ở đúng chỗ: {ink_before:?}");
    let png_before = png_of(&mut a, doc, 144);

    ok(&mut a, "doc_save", json!({ "doc": doc, "path": "Đơn đã ký ảnh.pdf" }));
    let bytes = std::fs::read(dir.join("Đơn đã ký ảnh.pdf")).unwrap();

    // Mở lại: cùng vị trí, kích thước, cùng điểm ảnh ở hai độ phân giải.
    let reopened = ok(&mut a, "doc_open", json!({ "path": "Đơn đã ký ảnh.pdf" }))["doc"].as_u64().unwrap();
    let after = ok(&mut a, "comment_list", json!({ "doc": reopened }));
    assert_eq!(after["count"], 1, "{after}");
    assert_eq!(after["comments"][0]["rect"], rect_placed, "vị trí và kích thước giữ nguyên sau khi lưu");
    let (w2, _, again) = render(&mut a, reopened, 72);
    assert_eq!(ink_box(w2, &again), Some(ink_before), "mực ở cùng chỗ sau khi mở lại");
    assert_eq!(again, before, "ảnh trang 72 dpi giống hệt");
    assert_eq!(png_of(&mut a, reopened, 144), png_before, "ảnh trang 144 dpi giống hệt");

    // Không có chữ ký số: VietPDF không liệt kê trường chữ ký nào.
    let sigs = ok(&mut a, "sign_list", json!({ "doc": reopened }));
    assert_eq!((sigs["count"].as_u64(), sigs["signed"].as_u64()), (Some(0), Some(0)), "{sigs}");
    // Và trong cấu trúc tệp không có gì để trình đọc khác coi là chữ ký số.
    // Đọc từng đối tượng (kể cả trong object stream) bằng lớp COS, không qua lớp chữ ký của VietPDF.
    let cos = pdfcraft_cos::Document::open(std::sync::Arc::new(bytes.clone())).expect("tệp lưu ra mở được");
    let mut objects = 0;
    for (r, obj) in cos.scan_objects() {
        objects += 1;
        let Some(d) = obj.as_dict() else { continue };
        assert_ne!(d.name(b"FT"), Some(&b"Sig"[..]), "{r:?}: có trường chữ ký số /FT /Sig");
        assert_ne!(d.name(b"Type"), Some(&b"Sig"[..]), "{r:?}: có từ điển chữ ký /Type /Sig");
        for key in [&b"ByteRange"[..], b"SigFlags", b"Perms", b"DocMDP"] {
            assert!(d.get(key).is_none(), "{r:?}: có khóa /{}", String::from_utf8_lossy(key));
        }
    }
    assert!(objects > 3, "đã đọc {objects} đối tượng");
    // Mã hóa SHA-256 của tệp đã lưu không đổi khi chỉ mở lại để xem.
    use sha2::Digest as _;
    let sha = |b: &[u8]| sha2::Sha256::digest(b).to_vec();
    assert_eq!(sha(&std::fs::read(dir.join("Đơn đã ký ảnh.pdf")).unwrap()), sha(&bytes), "mở lại không ghi vào tệp");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// A page image with dark "text" lines on white, as a scanner gives it.
fn scan_png(seed: u32) -> Vec<u8> {
    let (w, h) = (600u32, 800u32);
    let rgb: Vec<u8> = (0..h)
        .flat_map(|y| {
            (0..w).flat_map(move |x| {
                let line = (100..700).contains(&y) && (y / 20) % 3 == 0 && (80..520).contains(&x) && ((x + seed * 7) / 9) % 4 != 0;
                if line { [10, 10, 10] } else { [250, 250, 250] }
            })
        })
        .collect();
    encode_png(w, h, craft_image_codecs::ChannelLayout::Rgb, rgb)
}

/// add-batch-cli-mcp / cli-batch-processing, scenario "OCR thư mục tệp scan".
///
/// GIVEN thư mục có 3 tệp PDF scan chỉ có ảnh, tên tiếng Việt; WHEN chạy batch bước OCR vào thư mục
/// đích riêng. Máy có dữ liệu OCR: THEN đúng 3 tệp kết quả, mỗi trang có lớp chữ, hình ảnh trang
/// giống bản gốc, tệp nguồn giữ nguyên, báo cáo `3 thành công, 0 lỗi`. Máy không có dữ liệu OCR:
/// không ghi tệp kết quả nào, tệp nguồn giữ nguyên, báo lỗi bằng tiếng Việt.
#[test]
fn scenario_ocr_thu_muc_tep_scan() {
    let dir = tempdir("batch-ocr-folder");
    let input = dir.join("Bản scan tháng 12");
    std::fs::create_dir_all(&input).unwrap();
    let names = ["Hóa đơn điện.pdf", "Biên bản bàn giao.pdf", "Giấy đề nghị tạm ứng.pdf"];
    let mut originals = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let pdf = Session::new().create_from_images(&[("trang.png".to_string(), scan_png(i as u32))]).unwrap();
        std::fs::write(input.join(name), pdf.as_slice()).unwrap();
        originals.push(pdf.as_ref().clone());
    }
    let mut a = Automation::new().with_root(&dir).unwrap();
    // Tệp scan thật sự không có lớp chữ.
    for name in names {
        let doc = ok(&mut a, "doc_open", json!({ "path": format!("Bản scan tháng 12/{name}") }))["doc"].as_u64().unwrap();
        let text = ok(&mut a, "text_extract", json!({ "doc": doc }));
        assert!(text["pages"].as_array().unwrap().iter().all(|p| p["text"].as_str().unwrap().trim().is_empty()), "{name}: {text}");
        ok(&mut a, "doc_close", json!({ "doc": doc }));
    }
    let run = a.call("doc_batch", &json!({ "paths": ["Bản scan tháng 12"], "steps": ["ocr"], "out_dir": "Đã OCR" }));
    let out = dir.join("Đã OCR");
    let written = |out: &std::path::Path| -> Vec<String> {
        std::fs::read_dir(out).map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default()
    };
    for (name, original) in names.iter().zip(&originals) {
        assert_eq!(&std::fs::read(input.join(name)).unwrap(), original, "{name}: tệp nguồn giữ nguyên từng byte");
    }
    if pdfcraft_engine::ocr::available() {
        let report = match run.expect("batch OCR chạy được").remove(0) {
            Content::Json(v) => v,
            other => panic!("{other:?}"),
        };
        assert_eq!((report["completed"].as_u64(), report["failed"].as_u64()), (Some(3), Some(0)), "{report}");
        assert!(report["log"].as_str().unwrap_or_default().contains("3 thành công, 0 lỗi"), "{report}");
        let mut got = written(&out);
        got.sort();
        let mut want: Vec<String> = names.iter().map(ToString::to_string).collect();
        want.sort();
        assert_eq!(got, want, "đúng 3 tệp kết quả");
        for name in names {
            let doc = ok(&mut a, "doc_open", json!({ "path": format!("Đã OCR/{name}") }))["doc"].as_u64().unwrap();
            let text = ok(&mut a, "text_extract", json!({ "doc": doc }));
            assert!(text["pages"].as_array().unwrap().iter().all(|p| !p["text"].as_str().unwrap().trim().is_empty()), "{name}: lớp chữ {text}");
            let src = ok(&mut a, "doc_open", json!({ "path": format!("Bản scan tháng 12/{name}") }))["doc"].as_u64().unwrap();
            assert_eq!(render(&mut a, doc, 72), render(&mut a, src, 72), "{name}: hình ảnh trang giống bản gốc");
        }
    } else {
        eprintln!("skipped phần có dữ liệu OCR: OCR models not installed; chỉ kiểm phần báo lỗi");
        let message = match run {
            Err(e) => e.to_string(),
            Ok(mut c) => match c.remove(0) {
                Content::Json(v) => {
                    assert_eq!(v["completed"].as_u64(), Some(0), "không tệp nào thành công khi thiếu dữ liệu OCR: {v}");
                    v.to_string()
                }
                other => format!("{other:?}"),
            },
        };
        eprintln!("thông báo khi thiếu dữ liệu OCR: {message}");
        assert!(written(&out).iter().all(|n| !n.ends_with(".pdf")), "không ghi tệp kết quả nào: {:?}", written(&out));
        assert!(
            message.contains("dữ liệu") && (message.contains("nhận dạng") || message.contains("OCR")),
            "báo lỗi tiếng Việt nêu thiếu dữ liệu nhận dạng: {message}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
