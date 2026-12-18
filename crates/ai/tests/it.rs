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
        Provider::OpenAi => json!({ "choices": [{ "message": { "role": "assistant", "content": ANSWER } }] }),
        Provider::Gemini => json!({ "candidates": [{ "content": { "role": "model", "parts": [{ "text": ANSWER }] } }] }),
        Provider::ClaudeCode | Provider::Codex | Provider::GeminiCli => json!({ "text": ANSWER }),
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
            Provider::Gemini => {
                assert_eq!(request.path, format!("/v1beta/models/{model}:generateContent"));
                assert_eq!(request.header("x-goog-api-key"), Some("khoa-thu-123"));
                assert!(request.body["systemInstruction"]["parts"][0]["text"].as_str().unwrap().contains("[Trang N]"));
                assert!(request.body["contents"][0]["parts"][0]["text"].as_str().unwrap().contains("[Trang 18]"));
            }
            Provider::ClaudeCode | Provider::Codex | Provider::GeminiCli => unreachable!("no key, no service"),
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

/// The user's keys are kept per provider, forgotten on request; the desktop app keeps them in the
/// system's key store (`Keys::system`), whose round trip is `system_key_store_round_trip` below.
#[test]
fn keys_are_kept_per_provider_and_forgotten() {
    let mut keys = pdfcraft_ai::Keys::default();
    assert_eq!(keys.get(Provider::Claude), None);
    keys.set(Provider::Claude, "sk-ant-thu").unwrap();
    keys.set(Provider::Gemini, "gemini-thu").unwrap();
    assert_eq!(keys.get(Provider::Claude).as_deref(), Some("sk-ant-thu"));
    assert_eq!(keys.get(Provider::OpenAi), None);
    keys.forget(Provider::Claude).unwrap();
    assert_eq!(keys.get(Provider::Claude), None);
    assert_eq!(keys.get(Provider::Gemini).as_deref(), Some("gemini-thu"));
}

/// The real store on this machine (Windows Credential Manager, macOS Keychain). It writes to the
/// user's store, so it runs only when asked: `cargo test -p pdfcraft-ai -- --ignored system_key`.
#[test]
#[ignore]
fn system_key_store_round_trip() {
    let mut keys = pdfcraft_ai::Keys::system();
    keys.set(Provider::Gemini, "khoa-thu-he-thong").unwrap();
    assert_eq!(keys.get(Provider::Gemini).as_deref(), Some("khoa-thu-he-thong"));
    keys.forget(Provider::Gemini).unwrap();
    assert_eq!(keys.get(Provider::Gemini), None);
}

/// An AI tool signed in on this computer needs no key: one text goes on stdin, the instructions
/// first, then the chosen pages and the question.
#[test]
fn an_ai_tool_needs_no_key_and_gets_one_text_with_the_instructions_and_pages() {
    for provider in Provider::CLI {
        assert!(!provider.needs_key() && provider.is_cli());
        let config = Config { provider, api_key: String::new(), model: String::new(), base_url: None };
        let (chosen, request) = prepare(&config, &document(), "Giá thuê kho là bao nhiêu?").unwrap();
        assert_eq!(chosen, [17, 41]);
        let prompt = request.body["prompt"].as_str().unwrap();
        assert!(prompt.starts_with("Bạn là trợ lý đọc tài liệu PDF của VietPDF"), "{provider:?}");
        assert!(prompt.contains("[Trang 18]") && prompt.contains("[Trang 42]") && !prompt.contains("[Trang 1]"));
    }
}

/// Each tool's output read as the guide says: Claude Code's JSON `result`, Codex's answer file,
/// Gemini CLI's JSON `response` after other text; a tool that isn't signed in says how to sign in.
#[test]
fn each_ai_tool_answer_is_read_from_its_own_output() {
    use pdfcraft_ai::cli::parse_output;
    let claude = json!({ "type": "result", "is_error": false, "result": ANSWER }).to_string();
    assert_eq!(parse_output(Provider::ClaudeCode, &claude, "", None).unwrap(), ANSWER);
    assert_eq!(parse_output(Provider::Codex, "", "", Some(&format!("{ANSWER}\n"))).unwrap(), ANSWER);
    let gemini = format!("Loaded cached credentials.\n{}", json!({ "response": ANSWER, "stats": {} }));
    assert_eq!(parse_output(Provider::GeminiCli, &gemini, "", None).unwrap(), ANSWER);

    let signed_out = json!({ "is_error": true, "result": "Invalid API key · Please run /login" }).to_string();
    let error = parse_output(Provider::ClaudeCode, &signed_out, "", None).unwrap_err();
    assert_eq!(error, Error::SignedOut { provider: "Claude Code", login: "claude auth login" });
    assert!(error.to_string().contains("chưa đăng nhập"));
    let codex = parse_output(Provider::Codex, "", r#"ERROR: {"message":"The 'gpt-9' model is not supported"}"#, None).unwrap_err();
    assert!(matches!(&codex, Error::Refused { message, .. } if message.contains("not supported")), "{codex:?}");
    let quota = json!({ "error": { "message": "Quota exceeded" } }).to_string();
    assert!(matches!(parse_output(Provider::GeminiCli, &quota, "", None), Err(Error::Refused { .. })));
    assert_eq!(parse_output(Provider::GeminiCli, "", "", None), Err(Error::Refused { provider: "Gemini CLI", status: 0, message: String::new() }));
}

/// A stand-in for Claude Code, run as a real child process: it gets the question on stdin in an
/// empty folder, and its answer comes back with the pages it cites.
#[cfg(windows)]
#[test]
fn a_signed_in_ai_tool_is_run_with_the_question_on_stdin() {
    let dir = std::env::temp_dir().join(format!("vietpdf-ai-fake-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let seen = dir.join("stdin.txt");
    let tool = dir.join("claude.cmd");
    let reply = json!({ "is_error": false, "result": ANSWER }).to_string();
    std::fs::write(&tool, format!("@echo off\r\nmore > \"{}\"\r\necho {}\r\n", seen.display(), reply.replace('%', "%%"))).unwrap();
    let config = Config { provider: Provider::ClaudeCode, api_key: String::new(), model: String::new(), base_url: Some(tool.display().to_string()) };
    let answer = ask(&config, &document(), "Giá thuê kho là bao nhiêu?").unwrap();
    assert_eq!(answer.text, ANSWER);
    assert_eq!(answer.cited, [18, 42]);
    let stdin = std::fs::read(&seen).unwrap();
    assert!(String::from_utf8_lossy(&stdin).contains("Trang 18"), "the pages went on stdin");
    std::fs::remove_dir_all(&dir).ok();
}

/// No tool installed: the message says how to install it.
#[test]
fn a_missing_ai_tool_says_how_to_install_it() {
    let config = Config {
        provider: Provider::Codex,
        api_key: String::new(),
        model: String::new(),
        base_url: Some("Z:/khong-co/codex.exe".into()),
    };
    let error = ask(&config, &document(), "thuê kho").unwrap_err();
    assert!(matches!(error, Error::Network { .. }), "{error:?}");
    let install = Error::NoTool { provider: "Codex (ChatGPT)", install: pdfcraft_ai::cli::install_command(Provider::Codex) };
    assert!(install.to_string().contains("npm install -g @openai/codex"));
}

/// Install and Sign in are only for the AI tools: a service that takes a key has nothing to install,
/// and signing in to a tool that isn't there says why without opening anything.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn only_an_ai_tool_is_installed_or_signed_in() {
    use pdfcraft_ai::cli::{self, InstallError};
    for provider in [Provider::Claude, Provider::OpenAi, Provider::Gemini] {
        assert_eq!(cli::install(provider).unwrap_err(), InstallError::Failed(String::new()), "{provider:?}");
    }
    // On Windows the tool opens in a window of its own; macOS hands the line to Terminal, which can't fail here.
    if cfg!(windows) {
        let missing = std::path::Path::new("Z:/khong-co/codex-khong-ton-tai.exe");
        assert!(cli::login(Provider::Codex, missing).is_err(), "a program that isn't there can't open a sign-in");
    }
}
