//! The AI assistant (VietPDF, add-ai-plugin task 3.2, WBS 4.14) against a mock service at
//! 127.0.0.1: never a real provider, never a real key.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use serde_json::{Value, json};

/// `pages` pages of Helvetica text, one line each.
fn text_pages(pages: &[String]) -> Vec<u8> {
    let n = pages.len();
    let font = 3 + 2 * n;
    let mut objs = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Kids [{}] /Count {n} >>", (0..n).map(|i| format!("{} 0 R", 3 + 2 * i)).collect::<Vec<_>>().join(" ")),
    ];
    for (i, text) in pages.iter().enumerate() {
        let content = format!("BT /F1 12 Tf 20 150 Td ({text}) Tj ET");
        objs.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 200] /Contents {} 0 R /Resources << /Font << /F1 {font} 0 R >> >> >>",
            4 + 2 * i
        ));
        objs.push(format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()));
    }
    objs.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_owned());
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

/// A service at 127.0.0.1 answering one request as Claude does; its address, and the body it received.
fn mock_claude(answer: &str) -> (String, mpsc::Receiver<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let reply = json!({ "content": [{ "type": "text", "text": answer }] }).to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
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
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        tx.send(serde_json::from_slice(&body).unwrap()).unwrap();
        write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len())
            .unwrap();
    });
    (address, rx)
}

fn until(h: &mut Harness<'static, PdfCraftApp>, what: &str, done: impl Fn(&Harness<'static, PdfCraftApp>) -> bool) {
    let start = Instant::now();
    while !done(h) {
        assert!(start.elapsed() < Duration::from_secs(20), "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
        h.run_steps(1);
    }
}

#[test]
fn the_assistant_answers_in_vietnamese_from_the_pages_it_sent_and_a_citation_goes_to_its_page() {
    let pages: Vec<String> = (1..=30)
        .map(|n| if n == 18 { "Gia thue kho la 50 trieu dong moi thang.".to_owned() } else { format!("Trang {n}: quy dinh chung ve an toan.") })
        .collect();
    let (base, received) = mock_claude("Giá thuê kho là 50 triệu đồng mỗi tháng [Trang 18].");
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.open_bytes(&egui::Context::default(), "Hợp đồng thuê kho.pdf", None, text_pages(&pages)).unwrap();
        app.ai.base_url = Some(base.clone());
        app.ai.provider = Some(pdfcraft_ai::Provider::Claude);
        app
    });
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().run_command(&ctx, "tools.ai_assistant");
    h.run_steps(2);
    assert!(h.state().ai.open && h.query_all_by_label("Trợ lý AI").next().is_some(), "the assistant is open");
    // What the user types: the key (masked), and a question with diacritics the PDF's text lacks.
    h.state_mut().ai.api_key = "khoa-thu".into();
    h.state_mut().ai.question = "Giá thuê kho mỗi tháng là bao nhiêu?".into();
    h.run_steps(2);
    h.get_by_label("Hỏi").click();
    h.run_steps(1);
    until(&mut h, "the answer", |h| h.state().ai.answer.is_some());
    h.run_steps(2);
    let sent = received.recv_timeout(Duration::from_secs(5)).unwrap();
    let message = sent["messages"][0]["content"].as_str().unwrap();
    assert!(message.contains("[Trang 18]") && message.contains("Gia thue kho"), "{message}");
    assert_eq!(message.matches("[Trang ").count(), 1, "only page 18 was sent: {message}");
    h.get_by_label_contains("Giá thuê kho là 50 triệu đồng");
    h.get_by_label("Nội dung do AI tạo. Hãy đối chiếu với các trang được trích dẫn.");
    assert_eq!(h.state().views[0].view.current, 0);
    let start = Instant::now();
    h.get_by_label("Trang 18").click();
    h.run_steps(1);
    assert_eq!(h.state().views[0].view.current, 17, "the citation goes to page 18");
    assert!(start.elapsed() <= Duration::from_millis(200), "took {:?}", start.elapsed());
}

#[test]
fn nothing_is_sent_without_a_key_and_the_key_is_not_saved() {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.open_bytes(&egui::Context::default(), "a.pdf", None, text_pages(&["thue kho".to_owned()])).unwrap();
        // Nothing listens here: a request would be a connection error, not this one.
        app.ai.base_url = Some("http://127.0.0.1:9".into());
        app.ai.provider = Some(pdfcraft_ai::Provider::Claude);
        app
    });
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().run_command(&ctx, "tools.ai_assistant");
    h.state_mut().ai.question = "thuê kho".into();
    h.run_steps(2);
    h.get_by_label("Hỏi").click();
    h.run_steps(1);
    until(&mut h, "the answer", |h| h.state().ai.answer.is_some());
    h.run_steps(2);
    h.get_by_label("Chưa nhập khóa API cho Claude (Anthropic).");
    h.state_mut().ai.api_key = "sk-ant-bi-mat".into();
    let saved = format!("{:?}", h.state().settings_snapshot());
    assert!(!saved.contains("bi-mat"), "the key is not in the settings");
}

/// VietPDF: the upstream name is rewritten in what every language shows, English included.
#[test]
fn the_interface_never_says_pdfcraft() {
    use pdfcraft_ui_egui::i18n::{Lang, rebrand, tr};
    assert_eq!(rebrand("About PdfCraft"), "About VietPDF");
    assert_eq!(rebrand("PDF"), "PDF");
    assert!(std::ptr::eq(rebrand("Reinstall PdfCraft."), rebrand("Reinstall PdfCraft.")), "kept once");
    for lang in [Lang::EN, Lang::from_code("vi").unwrap(), Lang::from_code("de").unwrap(), Lang::from_code("ja").unwrap()] {
        let about = tr(lang, "About PdfCraft");
        assert!(!about.contains("PdfCraft") && about.contains("VietPDF"), "{lang:?}: {about}");
    }
}

/// A key that got an answer is kept (in memory here; the system's key store in the desktop app) and
/// comes back when the assistant opens again; Forget key removes it.
#[test]
fn a_key_that_worked_is_kept_and_can_be_forgotten() {
    let (base, _received) = mock_claude("Giá thuê kho là 50 triệu đồng [Trang 1].");
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.open_bytes(&egui::Context::default(), "a.pdf", None, text_pages(&["Gia thue kho la 50 trieu dong.".to_owned()])).unwrap();
        app.ai.base_url = Some(base.clone());
        app.ai.provider = Some(pdfcraft_ai::Provider::Claude);
        app
    });
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().run_command(&ctx, "tools.ai_assistant");
    h.run_steps(2);
    h.state_mut().ai.api_key = "sk-ant-giu-lai".into();
    h.state_mut().ai.question = "Giá thuê kho?".into();
    h.run_steps(1);
    h.get_by_label("Hỏi").click();
    h.run_steps(1);
    until(&mut h, "the answer", |h| h.state().ai.answer.is_some());
    assert_eq!(h.state().ai.keys.get(pdfcraft_ai::Provider::Claude).as_deref(), Some("sk-ant-giu-lai"), "kept after it worked");
    // Another service, then back: its kept key fills the field again.
    h.state_mut().ai.provider = Some(pdfcraft_ai::Provider::Gemini);
    h.run_steps(2);
    assert_eq!(h.state().ai.api_key, "", "Gemini has no key kept");
    h.state_mut().ai.provider = Some(pdfcraft_ai::Provider::Claude);
    h.run_steps(2);
    assert_eq!(h.state().ai.api_key, "sk-ant-giu-lai", "Claude's kept key comes back");
    h.get_by_label("Quên khóa").click();
    h.run_steps(2);
    assert_eq!(h.state().ai.api_key, "");
    assert_eq!(h.state().ai.keys.get(pdfcraft_ai::Provider::Claude), None, "forgotten in the key store too");
    let saved = format!("{:?}", h.state().settings_snapshot());
    assert!(!saved.contains("sk-ant-giu-lai"), "never in the settings");
}

/// VietPDF's layout (the VietSoft design): the navigation rail, the ribbon over a document and Save.
#[test]
fn the_vietpdf_layout_has_the_rail_and_the_ribbon() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.set_left_open(false);
        app
    });
    h.run_steps(4);
    for item in ["Trang chủ", "Công cụ", "Tệp", "Hỏi AI", "Trợ giúp", "Cài đặt"] {
        assert!(h.query_all_by_label(item).next().is_some(), "the rail shows {item}");
    }
    h.query_all_by_label("Hỏi AI").next().unwrap().click();
    h.run_steps(2);
    assert!(h.state().ai.open, "Ask AI opens the assistant");
    h.state_mut().ai.open = false;
    let ctx = h.ctx.clone();
    h.state_mut().open_bytes(&ctx, "a.pdf", None, text_pages(&["thue kho".to_owned()])).unwrap();
    h.run_steps(4);
    for tab in ["Xem", "Chú thích", "Chỉnh sửa", "Trang", "Biểu mẫu", "Ký"] {
        assert!(h.query_all_by_label(tab).next().is_some(), "the ribbon shows {tab}");
    }
    assert!(h.query_all_by_label("Lưu").next().is_some(), "Save is on the ribbon");
    assert!(!h.state().left_open());
    h.query_all_by_label("Chú thích").next().unwrap().click();
    h.run_steps(3);
    assert!(h.state().left_open(), "a ribbon task opens its tools");
}

/// VietPDF's layout puts the page controls once, in the bar under the page (not also in the rail).
#[test]
fn the_vietpdf_page_bar_holds_the_page_controls_once() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.vietpdf_layout = true;
        app.open_bytes(&egui::Context::default(), "a.pdf", None, text_pages(&["one".to_owned(), "two".to_owned()])).unwrap();
        app
    });
    h.run_steps(6);
    let zoom_in = h.query_all_by_label("Zoom in").count();
    assert_eq!(zoom_in, 1, "one Zoom in, in the page bar");
    h.query_all_by_label("Zoom in").next().unwrap().click();
    h.run_steps(2);
}

/// VietPDF's Home (the VietSoft design): the drop zone, and tool cards with a line each that open their tool.
#[test]
fn the_vietpdf_home_has_the_drop_zone_and_described_tools() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.set_left_open(false);
        app
    });
    h.run_steps(4);
    for text in ["Thả tệp PDF vào đây", "Sửa chữ, ảnh, liên kết", "Gộp nhiều PDF thành một"] {
        assert!(h.query_all_by_label(text).next().is_some(), "Home shows {text}");
    }
    assert!(!h.state().left_open());
    h.query_all_by_role_and_label(egui::accesskit::Role::Button, "Sắp xếp trang").next().expect("the card is a button").click();
    h.run_steps(3);
    assert!(h.state().left_open(), "a tool card opens its tool");
}

/// VietPDF's AI chat beside the page (the VietSoft design's "Hỏi AI trong panel"): Ask AI on the rail opens
/// it over a document, a suggestion asks its question, and the answer stays in the chat with its pages.
#[test]
fn the_ai_chat_panel_asks_a_suggestion_and_keeps_the_answer() {
    let pages: Vec<String> = (1..=3).map(|n| if n == 2 { "Tong doanh thu nam la 12 ty dong.".to_owned() } else { format!("Muc {n}: gioi thieu chung.") }).collect();
    let (base, received) = mock_claude("Tổng doanh thu năm là 12 tỷ đồng [Trang 2].");
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.open_bytes(&egui::Context::default(), "Báo cáo.pdf", None, text_pages(&pages)).unwrap();
        app.ai.base_url = Some(base.clone());
        app.ai.provider = Some(pdfcraft_ai::Provider::Claude);
        app.ai.api_key = "khoa-thu".into();
        app
    });
    h.run_steps(4);
    h.query_all_by_label("Hỏi AI").next().unwrap().click();
    h.run_steps(4);
    assert!(!h.state().ai.open, "over a document the chat opens, not the dialog");
    h.query_all_by_label("Tóm tắt tài liệu").next().expect("the suggestion shows").click();
    h.run_steps(1);
    until(&mut h, "the answer", |h| !h.state().ai.history.is_empty());
    h.run_steps(3);
    let sent = received.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(sent["messages"][0]["content"].as_str().unwrap().contains("Tóm tắt tài liệu này"), "the suggestion's question is asked");
    let (question, answer) = &h.state().ai.history[0];
    assert_eq!(question, "Tóm tắt tài liệu này, ghi rõ trang.");
    assert_eq!(answer.as_ref().unwrap().cited, [2]);
    assert!(h.query_all_by_label("Trang 2").next().is_some(), "the page it cites is a button in the chat");
}

#[test]
fn summarize_command_in_vietpdf_layout_opens_side_chat_instead_of_modal_popup() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.open_bytes(&egui::Context::default(), "a.pdf", None, text_pages(&["noi dung".to_owned()])).unwrap();
        app
    });
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().run_command(&ctx, "tools.ai_assistant");
    h.run_steps(4);
    assert!(!h.state().ai.open, "over a document, tools.ai_assistant opens the side panel, not the modal dialog");
    assert_eq!(crate::support::right(h.state()), Some(pdfcraft_ui_egui::RightPanel::Ai));
    assert_eq!(h.state().ai.selected_provider(), pdfcraft_ai::Provider::Gemini, "Gemini is the default provider");
}

/// The chat's connection card (VietSlide's design): with no key and no AI account, one tap to set one
/// up, and Other options for the settings dialog: the AI accounts first, the API key under Other
/// options, Save and Cancel; no question.
#[test]
fn other_options_in_the_ai_chat_opens_the_settings_and_save_keeps_them() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.open_bytes(&egui::Context::default(), "a.pdf", None, text_pages(&["noi dung".to_owned()])).unwrap();
        app
    });
    h.run_steps(4);
    h.query_all_by_label("Hỏi AI").next().unwrap().click();
    h.run_steps(4);
    assert!(h.query_all_by_label("Kết nối AI một chạm").next().is_some(), "no key yet: the one-tap card shows");
    assert!(h.query_all_by_label("Thiết lập tự động").next().is_some());
    h.query_all_by_label("Tùy chọn khác").next().expect("Other options in the chat").click();
    h.run_steps(3);
    assert!(h.state().ai.settings_open, "the settings open");
    assert!(!h.state().ai.open, "the full Ask dialog stays closed");
    let dialog = h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Cấu hình Trợ lý AI");
    for text in ["Tài khoản AI của bạn", "Claude Code", "Codex (ChatGPT)", "Gemini CLI", "Tùy chọn khác: khóa API", "Kiểm tra kết nối"] {
        assert!(dialog.query_all_by_label(text).next().is_some(), "the settings show {text}");
    }
    assert!(dialog.query_by_label("Mô hình").is_some(), "Gemini takes a key: its fields show");
    assert!(dialog.query_by_label("Khóa API").is_some());
    assert!(dialog.query_by_label("Câu hỏi").is_none(), "no question in the settings");
    h.state_mut().ai.api_key = "khoa-gemini".into();
    h.run_steps(1);
    h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Cấu hình Trợ lý AI").get_by_label("Lưu cấu hình").click();
    h.run_steps(2);
    assert!(!h.state().ai.settings_open, "Save closes the settings");
    assert_eq!(h.state().ai.keys.get(pdfcraft_ai::Provider::Gemini).as_deref(), Some("khoa-gemini"), "Save keeps the key");
    assert!(h.query_all_by_label("AI đã kết nối").next().is_some(), "with a key the card says connected");
}

/// An AI account that is signed in has Use; Cancel puts the settings back as they were.
#[test]
fn use_picks_a_signed_in_ai_account_and_cancel_puts_the_settings_back() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "vi").unwrap();
        app.vietpdf_layout = true;
        app.open_bytes(&egui::Context::default(), "a.pdf", None, text_pages(&["noi dung".to_owned()])).unwrap();
        app
    });
    h.run_steps(4);
    let ctx = h.ctx.clone();
    h.state_mut().ai.open_settings(&ctx);
    use pdfcraft_ui_egui::ToolState;
    // The checks of this computer's tools end first; then Codex is made signed in, Claude Code signed out.
    until(&mut h, "the tool checks", |h| h.state().ai.tools.iter().all(|row| row.state != ToolState::Checking));
    h.state_mut().ai.tools[0].state = ToolState::SignedOut;
    h.state_mut().ai.tools[1].state = ToolState::SignedIn;
    h.state_mut().ai.tools[2].state = ToolState::Missing;
    h.run_steps(2);
    let dialog = h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Cấu hình Trợ lý AI");
    assert!(dialog.query_all_by_label("Chưa đăng nhập").next().is_some());
    assert!(dialog.query_all_by_label("Đã đăng nhập").next().is_some());
    assert!(dialog.query_all_by_label("Chưa cài").next().is_some());
    assert!(dialog.query_all_by_label("Đăng nhập").next().is_some(), "signed out: Sign in");
    assert!(dialog.query_all_by_label("Cài đặt").next().is_some(), "missing: Install");
    dialog.get_by_label("Dùng").click();
    h.run_steps(2);
    assert_eq!(h.state().ai.selected_provider(), pdfcraft_ai::Provider::Codex, "Use picks Codex");
    assert!(h.query_all_by_label("Đã đăng nhập · Đang dùng").next().is_some(), "Codex is in use");
    assert!(h.query_by_label("Khóa API").is_none(), "an AI account needs no key field");
    h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Cấu hình Trợ lý AI").get_by_label("Hủy").click();
    h.run_steps(2);
    assert!(!h.state().ai.settings_open);
    assert_eq!(h.state().ai.selected_provider(), pdfcraft_ai::Provider::Gemini, "Cancel puts Gemini back");
}
