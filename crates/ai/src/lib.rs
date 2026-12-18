//! pdfcraft-ai — the AI assistant (VietPDF, add-ai-plugin, ADR-0012: bring your own key).
//!
//! A question about a document is answered by Claude, OpenAI or Gemini with the user's own API
//! key. The document never leaves the machine whole: [`relevant_pages`] scores the pages' text
//! locally, diacritics folded so `hop dong` finds `Hợp đồng`, and at most [`MAX_PAGES`] of them
//! are sent, each headed `[Trang N]`. The model is asked to cite them the same way and
//! [`citations`] reads the page numbers back so the viewer can go to them.
//!
//! Nothing here touches the network until [`ask`] is called: opening a PDF or starting the app
//! makes no request. The key is the caller's to keep; this crate neither stores nor logs it.
//!
//! Without a key, the AI tool the user has signed in to on this computer (Claude Code, Codex,
//! Gemini CLI) answers instead: [`cli`] runs it with the question on stdin.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

/// Pages sent with one question, at most.
pub const MAX_PAGES: usize = 5;
/// Characters of one page sent, at most; the rest of a very long page is left out.
pub const MAX_PAGE_CHARS: usize = 6000;

#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
mod keys;
pub use keys::{KeyStore, Keys, MemoryKeys};

/// The AI services the assistant can ask: with the user's own API key, or through the AI tool the
/// user has signed in to on this computer (no key; PIC, 18/12/2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Claude,
    OpenAi,
    Gemini,
    /// Claude Code, signed in with the user's Claude plan.
    ClaudeCode,
    /// Codex, signed in with the user's ChatGPT plan.
    Codex,
    /// Gemini CLI, signed in with the user's Google account.
    GeminiCli,
}

impl Provider {
    pub const ALL: [Provider; 6] =
        [Provider::Gemini, Provider::Claude, Provider::OpenAi, Provider::ClaudeCode, Provider::Codex, Provider::GeminiCli];
    /// The ones that need no key.
    pub const CLI: [Provider; 3] = [Provider::ClaudeCode, Provider::Codex, Provider::GeminiCli];

    /// Whether it is an AI tool on this computer rather than a service asked with a key.
    pub fn is_cli(self) -> bool {
        Provider::CLI.contains(&self)
    }

    /// Whether the user enters an API key for it.
    pub fn needs_key(self) -> bool {
        !self.is_cli()
    }

    /// The name its key is kept under in the system's key store.
    pub fn id(self) -> &'static str {
        match self {
            Provider::Claude => "claude",
            Provider::OpenAi => "openai",
            Provider::Gemini => "gemini",
            Provider::ClaudeCode => "claude-code",
            Provider::Codex => "codex",
            Provider::GeminiCli => "gemini-cli",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::Claude => "Claude (Anthropic)",
            Provider::OpenAi => "OpenAI",
            Provider::Gemini => "Gemini (Google)",
            Provider::ClaudeCode => "Claude Code",
            Provider::Codex => "Codex (ChatGPT)",
            Provider::GeminiCli => "Gemini CLI",
        }
    }

    /// The model used when none is entered; empty for a tool's own default.
    pub fn default_model(self) -> &'static str {
        match self {
            Provider::Claude => "claude-sonnet-5-5",
            Provider::OpenAi => "gpt-5-mini",
            Provider::Gemini => "gemini-2.5-flash",
            Provider::ClaudeCode | Provider::Codex | Provider::GeminiCli => "",
        }
    }

    fn default_base(self) -> &'static str {
        match self {
            Provider::Claude => "https://api.anthropic.com",
            Provider::OpenAi => "https://api.openai.com",
            Provider::Gemini => "https://generativelanguage.googleapis.com",
            Provider::ClaudeCode | Provider::Codex | Provider::GeminiCli => "",
        }
    }
}

/// Which service, which model and whose key.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub provider: Provider,
    pub api_key: String,
    /// Empty for [`Provider::default_model`].
    pub model: String,
    /// The service's address; `None` for its public one. Tests point it at a local server. For an AI
    /// tool, its program in place of looking for it.
    pub base_url: Option<String>,
}

impl std::fmt::Debug for Config {
    // The key never reaches a log or a panic message.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("provider", &self.provider)
            .field("api_key", &if self.api_key.is_empty() { "" } else { "***" })
            .field("model", &self.model)
            .field("base_url", &self.base_url)
            .finish()
    }
}

impl Config {
    pub fn new(provider: Provider, api_key: impl Into<String>) -> Self {
        Config { provider, api_key: api_key.into(), model: String::new(), base_url: None }
    }

    pub fn model(&self) -> &str {
        let model = self.model.trim();
        if model.is_empty() { self.provider.default_model() } else { model }
    }
}

/// Why a question got no answer. The messages are the ones the assistant shows.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("Chưa nhập khóa API cho {0}.")]
    NoKey(&'static str),
    #[error("Hãy nhập câu hỏi.")]
    NoQuestion,
    #[error("Tài liệu chưa có lớp chữ (có thể là bản scan), nên trợ lý không đọc được. Hãy nhận dạng chữ (OCR) trước.")]
    NoText,
    #[error("Không tìm thấy trang nào nói về câu hỏi này trong tài liệu.")]
    NoRelevantPage,
    #[error("{provider} từ chối yêu cầu (mã {status}): {message}")]
    Refused { provider: &'static str, status: u16, message: String },
    #[error("Không kết nối được tới {provider}: {message}")]
    Network { provider: &'static str, message: String },
    #[error("{0} trả về nội dung không đọc được.")]
    BadReply(&'static str),
    #[error("Chưa cài {provider} trên máy này. Cài bằng lệnh: {install} (cần Node.js), rồi đăng nhập.")]
    NoTool { provider: &'static str, install: &'static str },
    #[error("{provider} chưa đăng nhập. Mở cửa sổ dòng lệnh, chạy: {login}, đăng nhập rồi hỏi lại.")]
    SignedOut { provider: &'static str, login: &'static str },
}

/// A request to send: where, with which headers and what body.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Value,
}

/// The instructions every question goes with.
pub const SYSTEM_PROMPT: &str = "Bạn là trợ lý đọc tài liệu PDF của VietPDF. Chỉ trả lời dựa trên các trang được cung cấp, \
bằng tiếng Việt, ngắn gọn. Sau mỗi ý, ghi trang nguồn đúng dạng [Trang N]. Nếu các trang không có thông tin, \
nói rõ tài liệu không đề cập; không tự suy đoán. Trình bày bằng văn bản thuần, không dùng ký hiệu Markdown như **, *, # hay dấu ngoặc ngược.";

/// The request asking `user` with [`SYSTEM_PROMPT`], in the provider's own format.
pub fn build_request(config: &Config, user: &str) -> Request {
    let base = config.base_url.as_deref().unwrap_or(config.provider.default_base()).trim_end_matches('/');
    let model = config.model();
    match config.provider {
        Provider::Claude => Request {
            url: format!("{base}/v1/messages"),
            headers: vec![("x-api-key", config.api_key.clone()), ("anthropic-version", "2023-06-01".into())],
            body: json!({
                "model": model,
                "max_tokens": 2048,
                "system": SYSTEM_PROMPT,
                "messages": [{ "role": "user", "content": user }],
            }),
        },
        Provider::OpenAi => Request {
            url: format!("{base}/v1/chat/completions"),
            headers: vec![("authorization", format!("Bearer {}", config.api_key))],
            body: json!({
                "model": model,
                "messages": [
                    { "role": "system", "content": SYSTEM_PROMPT },
                    { "role": "user", "content": user },
                ],
            }),
        },
        Provider::Gemini => Request {
            url: format!("{base}/v1beta/models/{model}:generateContent"),
            headers: vec![("x-goog-api-key", config.api_key.clone())],
            body: json!({
                "systemInstruction": { "parts": [{ "text": SYSTEM_PROMPT }] },
                "contents": [{ "role": "user", "parts": [{ "text": user }] }],
            }),
        },
        // An AI tool reads one text on stdin: the instructions, then the pages and the question.
        Provider::ClaudeCode | Provider::Codex | Provider::GeminiCli => Request {
            url: base.to_owned(),
            headers: Vec::new(),
            body: json!({ "prompt": format!("{SYSTEM_PROMPT}\n\n{user}") }),
        },
    }
}

/// The answer's text in a successful reply.
pub fn parse_reply(provider: Provider, reply: &Value) -> Result<String, Error> {
    let texts = |parts: Option<&Vec<Value>>, kind: Option<&str>| -> String {
        parts
            .into_iter()
            .flatten()
            .filter(|part| kind.is_none_or(|kind| part["type"] == kind))
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("")
    };
    let text = match provider {
        Provider::Claude => texts(reply["content"].as_array(), Some("text")),
        Provider::OpenAi => reply["choices"][0]["message"]["content"].as_str().unwrap_or_default().to_owned(),
        Provider::Gemini => texts(reply["candidates"][0]["content"]["parts"].as_array(), None),
        Provider::ClaudeCode | Provider::Codex | Provider::GeminiCli => reply["text"].as_str().unwrap_or_default().to_owned(),
    };
    if text.trim().is_empty() { Err(Error::BadReply(provider.label())) } else { Ok(text.trim().to_owned()) }
}

/// `s` lowercased, without diacritics, `đ` as `d`: `Hợp Đồng` → `hop dong`.
pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

/// Folded words that say nothing about a page: they are in almost every Vietnamese sentence.
const STOP_WORDS: &[&str] = &[
    "la", "cua", "va", "co", "nhung", "cac", "cho", "trong", "duoc", "khong", "gi", "nao", "the", "bao", "nhieu", "o", "dau", "nay", "do",
    "voi", "ve", "mot", "thi", "ma", "de", "khi", "tai", "lieu", "hay", "noi", "neu", "sao", "nhu", "ai", "tu", "den", "ra", "vao", "a",
];

fn words(folded: &str) -> impl Iterator<Item = &str> {
    folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

/// The pages, 0-based and in document order, most worth sending with `question`: at most
/// `limit`, scored by how often the question's words occur in them (rarer words count more),
/// diacritics and case ignored. Pages without any of the words are never chosen.
pub fn relevant_pages(pages: &[String], question: &str, limit: usize) -> Vec<usize> {
    let question = fold(question);
    let mut terms: Vec<&str> = words(&question).filter(|w| !STOP_WORDS.contains(w)).collect();
    terms.sort_unstable();
    terms.dedup();
    if terms.is_empty() {
        return Vec::new();
    }
    let folded: Vec<String> = pages.iter().map(|p| fold(p)).collect();
    let counts: Vec<Vec<usize>> =
        folded.iter().map(|page| terms.iter().map(|term| words(page).filter(|w| w == term).count()).collect()).collect();
    let n = pages.len() as f64;
    let weight: Vec<f64> = (0..terms.len())
        .map(|t| {
            let df = counts.iter().filter(|c| c[t] > 0).count() as f64;
            if df == 0.0 { 0.0 } else { (1.0 + n / df).ln() }
        })
        .collect();
    let mut scored: Vec<(usize, f64)> = counts
        .iter()
        .enumerate()
        .map(|(page, c)| (page, c.iter().zip(&weight).map(|(&tf, w)| (1.0 + tf as f64).ln() * w).sum::<f64>()))
        .filter(|&(_, score)| score > 0.0)
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut chosen: Vec<usize> = scored.into_iter().take(limit).map(|(page, _)| page).collect();
    chosen.sort_unstable();
    chosen
}

/// The message sent: the question, then each chosen page's text under `[Trang N]` (1-based).
pub fn user_message(question: &str, pages: &[String], chosen: &[usize]) -> String {
    let mut out = format!("Câu hỏi: {}\n", question.trim());
    for &page in chosen {
        let text: String = pages.get(page).map(|t| t.chars().take(MAX_PAGE_CHARS).collect()).unwrap_or_default();
        out.push_str(&format!("\n[Trang {}]\n{}\n", page + 1, text.trim()));
    }
    out
}

/// The page numbers (1-based) an answer cites as `[Trang N]`, in the order first cited.
/// `[Trang 3, 5]` and `[trang 7]` count too.
pub fn citations(answer: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut rest = answer;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else { break };
        let inside = after[..close].trim();
        if let Some(numbers) = inside.strip_prefix("Trang").or_else(|| inside.strip_prefix("trang")) {
            for n in numbers.split([',', ';']).filter_map(|n| n.trim().parse::<u32>().ok()) {
                if n > 0 && !out.contains(&n) {
                    out.push(n);
                }
            }
        }
        rest = &after[close..];
    }
    out
}

/// An answer, with what was sent to get it.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub text: String,
    /// Pages cited, 1-based, only ones that were sent.
    pub cited: Vec<u32>,
    /// Pages sent, 1-based.
    pub sent: Vec<u32>,
}

/// What [`ask`] would send for `question`: the pages chosen and the request. No network.
pub fn prepare(config: &Config, pages: &[String], question: &str) -> Result<(Vec<usize>, Request), Error> {
    if config.provider.needs_key() && config.api_key.trim().is_empty() {
        return Err(Error::NoKey(config.provider.label()));
    }
    if question.trim().is_empty() {
        return Err(Error::NoQuestion);
    }
    if pages.iter().all(|p| p.trim().is_empty()) {
        return Err(Error::NoText);
    }
    let mut chosen = relevant_pages(pages, question, MAX_PAGES);
    // A question no page's words match ("Tóm tắt tài liệu này", a general one) goes with the
    // first pages that have text, so a summary of a short document still works.
    if chosen.is_empty() {
        chosen = (0..pages.len()).filter(|&p| !pages[p].trim().is_empty()).take(MAX_PAGES).collect();
    }
    let request = build_request(config, &user_message(question, pages, &chosen));
    Ok((chosen, request))
}

/// Asks `question` about the document whose pages' text is `pages` (in page order). Blocks until
/// the service answers; run it off the UI thread.
pub fn ask(config: &Config, pages: &[String], question: &str) -> Result<Answer, Error> {
    let (chosen, request) = prepare(config, pages, question)?;
    let text = if config.provider.is_cli() {
        ask_tool(config, &request)?
    } else {
        let reply = send(config.provider, &request)?;
        parse_reply(config.provider, &reply)?
    };
    let sent: Vec<u32> = chosen.iter().map(|&p| p as u32 + 1).collect();
    let cited = citations(&text).into_iter().filter(|n| sent.contains(n)).collect();
    Ok(Answer { text, cited, sent })
}

#[cfg(target_arch = "wasm32")]
fn ask_tool(config: &Config, _request: &Request) -> Result<String, Error> {
    Err(Error::Network { provider: config.provider.label(), message: "trợ lý AI chưa chạy được trên bản web".into() })
}

#[cfg(not(target_arch = "wasm32"))]
fn ask_tool(config: &Config, request: &Request) -> Result<String, Error> {
    let program = config.base_url.as_deref().filter(|p| !p.trim().is_empty());
    let prompt = request.body["prompt"].as_str().unwrap_or_default();
    cli::ask(config.provider, program, config.model(), prompt)
}

#[cfg(target_arch = "wasm32")]
fn send(provider: Provider, _request: &Request) -> Result<Value, Error> {
    Err(Error::Network { provider: provider.label(), message: "trợ lý AI chưa chạy được trên bản web".into() })
}

#[cfg(not(target_arch = "wasm32"))]
fn send(provider: Provider, request: &Request) -> Result<Value, Error> {
    let name = provider.label();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(120)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut call = agent.post(&request.url).header("content-type", "application/json");
    for (key, value) in &request.headers {
        call = call.header(*key, value);
    }
    let mut response = call
        .send(request.body.to_string().as_bytes())
        .map_err(|e| Error::Network { provider: name, message: e.to_string() })?;
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().map_err(|e| Error::Network { provider: name, message: e.to_string() })?;
    let value: Value = serde_json::from_str(&body).map_err(|_| {
        if (200..300).contains(&status) {
            Error::BadReply(name)
        } else {
            Error::Refused { provider: name, status, message: body.chars().take(300).collect() }
        }
    })?;
    if !(200..300).contains(&status) {
        // All three answer errors as `{"error": {"message": ...}}`.
        let message = value["error"]["message"].as_str().map(str::to_owned).unwrap_or_else(|| body.chars().take(300).collect());
        return Err(Error::Refused { provider: name, status, message });
    }
    Ok(value)
}
