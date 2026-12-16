//! add-ai-plugin (VietPDF, WBS 4.14): the assistant against a mock service at 127.0.0.1, never a
//! real provider or a real key.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

use pdfcraft_ai::{Config, Error, Provider, ask, citations, fold, prepare, relevant_pages};
use serde_json::{Value, json};

/// A request as the mock service received it.
struct Received {
    path: String,
    headers: Vec<(String, String)>,
    body: Value,
}

impl Received {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

/// A service at 127.0.0.1 answering one request with `status` and `reply`; its address, and
/// what it received.
fn mock(status: u16, reply: Value) -> (String, mpsc::Receiver<Received>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let path = line.split_whitespace().nth(1).unwrap_or_default().to_owned();
        let mut headers = Vec::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            let (k, v) = line.split_once(':').unwrap();
            headers.push((k.trim().to_owned(), v.trim().to_owned()));
        }
        let length: usize =
            headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("content-length")).map(|(_, v)| v.parse().unwrap()).unwrap_or(0);
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let body = serde_json::from_slice(&body).unwrap();
        tx.send(Received { path, headers, body }).unwrap();
        let reply = reply.to_string();
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
            reply.len()
        )
        .unwrap();
    });
    (address, rx)
}

/// A 100-page document where only pages 18 and 42 talk about renting the warehouse.
fn document() -> Vec<String> {
    (1..=100)
        .map(|n| match n {
            18 => "Điều 5. Giá thuê kho là 50 triệu đồng mỗi tháng, thanh toán trước ngày 5.".to_owned(),
            42 => "Phụ lục 2: giá thuê kho tăng 5% từ năm thứ hai của hợp đồng.".to_owned(),
            _ => format!("Trang {n}: quy định chung về an toàn lao động và phòng cháy."),
        })
        .collect()
}

const ANSWER: &str = "Giá thuê kho là 50 triệu đồng mỗi tháng [Trang 18], tăng 5% từ năm thứ hai [Trang 42]. Xem thêm [Trang 99].";

fn reply_of(provider: Provider) -> Value {
    match provider {
        Provider::Claude => json!({ "content": [{ "type": "text", "text": ANSWER }], "stop_reason": "end_turn" }),
        Provider::VietSoft | Provider::OpenAi => json!({ "choices": [{ "message": { "role": "assistant", "content": ANSWER } }] }),
        Provider::Gemini => json!({ "candidates": [{ "content": { "role": "model", "parts": [{ "text": ANSWER }] } }] }),
    }
}

#[test]
fn diacritics_and_case_are_ignored() {
    assert_eq!(fold("Hợp ĐỒNG thuê Kho"), "hop dong thue kho");
    assert_eq!(fold("Điều khoản"), "dieu khoan");
}

#[test]
fn only_the_pages_about_the_question_are_chosen_with_or_without_diacritics() {
    let pages = document();
    assert_eq!(relevant_pages(&pages, "Giá thuê kho là bao nhiêu?", 5), [17, 41]);
    assert_eq!(relevant_pages(&pages, "gia thue kho", 5), [17, 41], "typed without diacritics");
    assert_eq!(relevant_pages(&pages, "là của và", 5), Vec::<usize>::new(), "stop words alone choose nothing");
    // At most the limit, the best scored, in page order.
    let many: Vec<String> = (0..20).map(|n| if n % 2 == 0 { "kho kho kho".into() } else { "kho".into() }).collect();
    assert_eq!(relevant_pages(&many, "kho", 5), [0, 2, 4, 6, 8]);
}

#[test]
fn only_the_chosen_pages_are_sent_each_under_its_page_number() {
    let pages = document();
    let (chosen, request) = prepare(&Config::new(Provider::Claude, "sk-test"), &pages, "Giá thuê kho là bao nhiêu?").unwrap();
    assert_eq!(chosen, [17, 41]);
    let sent = request.body["messages"][0]["content"].as_str().unwrap();
    assert!(sent.contains("[Trang 18]\nĐiều 5. Giá thuê kho") && sent.contains("[Trang 42]\nPhụ lục 2"), "{sent}");
    assert_eq!(sent.matches("[Trang ").count(), 2, "no other page goes: {sent}");
    assert!(!sent.contains("an toàn lao động"));
}

#[test]
fn citations_are_read_back() {
    assert_eq!(citations("A [Trang 18], B [Trang 42] và lại [Trang 18]."), [18, 42]);
    assert_eq!(citations("[trang 3, 5] [Trang 0] [Hình 2] [Trang x]"), [3, 5]);
    assert_eq!(citations("không trích dẫn"), Vec::<u32>::new());
}

#[test]
fn each_provider_is_asked_in_its_own_format_and_its_answer_cites_the_pages_sent() {
    for provider in Provider::ALL.into_iter().filter(|p| p.needs_key()) {
        let (base, received) = mock(200, reply_of(provider));
        let config = Config { provider, api_key: "khoa-thu-123".into(), model: String::new(), base_url: Some(base) };
        let answer = ask(&config, &document(), "Giá thuê kho là bao nhiêu?").unwrap();
        assert_eq!(answer.text, ANSWER, "{provider:?}");
        assert_eq!(answer.sent, [18, 42]);
        assert_eq!(answer.cited, [18, 42], "{provider:?}: page 99 was never sent, so it is not a citation");
        let request = received.recv().unwrap();
        let model = provider.default_model();
        match provider {
            Provider::Claude => {
                assert_eq!(request.path, "/v1/messages");
                assert_eq!(request.header("x-api-key"), Some("khoa-thu-123"));
                assert_eq!(request.header("anthropic-version"), Some("2023-06-01"));
                assert_eq!(request.body["model"], model);
                assert!(request.body["system"].as_str().unwrap().contains("[Trang N]"));
                assert!(request.body["messages"][0]["content"].as_str().unwrap().contains("[Trang 18]"));
            }
            Provider::OpenAi => {
                assert_eq!(request.path, "/v1/chat/completions");
                assert_eq!(request.header("authorization"), Some("Bearer khoa-thu-123"));
                assert_eq!(request.body["model"], model);
                assert_eq!(request.body["messages"][0]["role"], "system");
                assert!(request.body["messages"][1]["content"].as_str().unwrap().contains("[Trang 42]"));
            }
            Provider::VietSoft => unreachable!("VietSoft AI needs no key"),
            Provider::Gemini => {
                assert_eq!(request.path, format!("/v1beta/models/{model}:generateContent"));
                assert_eq!(request.header("x-goog-api-key"), Some("khoa-thu-123"));
                assert!(request.body["systemInstruction"]["parts"][0]["text"].as_str().unwrap().contains("[Trang N]"));
                assert!(request.body["contents"][0]["parts"][0]["text"].as_str().unwrap().contains("[Trang 18]"));
            }
        }
    }
}

#[test]
fn a_model_entered_by_the_user_is_the_one_asked() {
    let (base, received) = mock(200, reply_of(Provider::OpenAi));
    let config = Config { provider: Provider::OpenAi, api_key: "k".into(), model: " gpt-4o ".into(), base_url: Some(base) };
    ask(&config, &document(), "thuê kho").unwrap();
    assert_eq!(received.recv().unwrap().body["model"], "gpt-4o");
}

#[test]
fn a_rejected_key_says_so_in_vietnamese() {
    for provider in Provider::ALL.into_iter().filter(|p| p.needs_key()) {
        let (base, _received) = mock(401, json!({ "error": { "type": "authentication_error", "message": "invalid x-api-key" } }));
        let config = Config { provider, api_key: "sai".into(), model: String::new(), base_url: Some(base) };
        let error = ask(&config, &document(), "thuê kho").unwrap_err();
        assert_eq!(error, Error::Refused { provider: provider.label(), status: 401, message: "invalid x-api-key".into() });
        assert!(error.to_string().contains("từ chối yêu cầu (mã 401)"), "{error}");
    }
}

#[test]
fn nothing_is_sent_without_a_key_a_question_or_text_and_the_key_is_never_printed() {
    let pages = document();
    // No service is running: any of these reaching the network would fail differently.
    let unreachable = Some("http://127.0.0.1:9".to_owned());
    let config = |key: &str| Config { provider: Provider::Claude, api_key: key.into(), model: String::new(), base_url: unreachable.clone() };
    assert_eq!(ask(&config(""), &pages, "thuê kho"), Err(Error::NoKey("Claude (Anthropic)")));
    assert_eq!(ask(&config("k"), &pages, "  "), Err(Error::NoQuestion));
    let scan = vec![String::new(); 3];
    let error = ask(&config("k"), &scan, "thuê kho").unwrap_err();
    assert_eq!(error, Error::NoText);
    assert!(error.to_string().contains("bản scan"));
    let printed = format!("{:?}", config("sk-ant-bi-mat"));
    assert!(!printed.contains("bi-mat") && printed.contains("***"), "{printed}");
}

#[test]
fn an_unreachable_service_is_a_connection_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let config = Config { provider: Provider::Gemini, api_key: "k".into(), model: String::new(), base_url: Some(address) };
    let error = ask(&config, &document(), "thuê kho").unwrap_err();
    assert!(matches!(error, Error::Network { provider: "Gemini (Google)", .. }), "{error:?}");
}

#[test]
fn a_question_no_page_matches_goes_with_the_first_pages_that_have_text() {
    let mut pages = document();
    pages[0] = String::new();
    let (chosen, request) = prepare(&Config::new(Provider::Claude, "k"), &pages, "Tóm tắt tài liệu này").unwrap();
    assert_eq!(chosen, [1, 2, 3, 4, 5], "page 1 has no text");
    assert!(request.body["messages"][0]["content"].as_str().unwrap().contains("[Trang 2]"));
}

/// VietSoft AI with the AI on this computer that VietLauncher provides (`FECO_AI_MODE=local`,
/// `FECO_AI_URL`, `FECO_AI_KEY`): no API key typed, only the chosen pages sent, pages cited.
#[test]
fn vietsoft_ai_asks_the_ai_vietlauncher_provides_without_a_key() {
    // The SDK reads the process environment, which a test may not change: run the check below in a
    // child process with the variables VietLauncher would set.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/v1/", listener.local_addr().unwrap());
    let served = std::thread::spawn(move || serve_local_ai(listener));
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "vietsoft_ai_in_a_launched_process", "--nocapture"])
        .env("VIETPDF_AI_CHILD", "1")
        .env("FECO_AI_MODE", "local")
        .env("FECO_AI_URL", &base)
        .env("FECO_AI_KEY", "khoa-tai-cho")
        .env_remove("FECO_LAUNCH_CODE")
        .status()
        .unwrap();
    assert!(status.success(), "the launched process asked and got its answer");
    let (path, auth, body) = served.join().unwrap();
    assert!(path.ends_with("chat/completions"), "{path}");
    assert_eq!(auth, "Bearer khoa-tai-cho");
    let user = body["messages"][1]["content"].as_str().unwrap();
    assert!(user.contains("[Trang 18]") && user.contains("[Trang 42]") && !user.contains("an toàn lao động"), "{user}");
}

/// The child of the test above; does nothing in an ordinary run.
#[test]
fn vietsoft_ai_in_a_launched_process() {
    if std::env::var_os("VIETPDF_AI_CHILD").is_none() {
        return;
    }
    let answer = ask(&Config::new(Provider::VietSoft, ""), &document(), "Giá thuê kho là bao nhiêu?").unwrap();
    assert_eq!((answer.sent.as_slice(), answer.cited.as_slice()), ([18, 42].as_slice(), [18, 42].as_slice()));
}

/// VietLauncher's AI on this computer, faked: answers the SDK's check (GET models) and one
/// question (POST chat/completions); returns the question's path, authorization and body.
fn serve_local_ai(listener: TcpListener) -> (String, String, Value) {
    let mut asked = None;
    for stream in listener.incoming().take(2) {
        let mut stream = stream.unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let path = line.split_whitespace().nth(1).unwrap_or_default().to_owned();
        let (mut length, mut auth) = (0, String::new());
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).unwrap();
            let header = header.trim_end();
            if header.is_empty() {
                break;
            }
            let (k, v) = header.split_once(':').unwrap();
            if k.eq_ignore_ascii_case("content-length") {
                length = v.trim().parse().unwrap();
            }
            if k.eq_ignore_ascii_case("authorization") {
                auth = v.trim().to_owned();
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let reply = if path.ends_with("models") {
            json!({ "data": [{ "id": "vietai" }] })
        } else {
            asked = Some((path, auth, serde_json::from_slice::<Value>(&body).unwrap()));
            json!({ "choices": [{ "message": { "role": "assistant", "content": ANSWER } }] })
        }
        .to_string();
        write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len()).unwrap();
    }
    asked.expect("the question was asked")
}
