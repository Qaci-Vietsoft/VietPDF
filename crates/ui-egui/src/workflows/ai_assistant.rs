//! The AI assistant (VietPDF, add-ai-plugin, WBS 4.14): a question about the open document,
//! answered by Claude, OpenAI or Gemini with the user's own API key, or by the Claude Code, Codex
//! or Gemini CLI the user signed in to on this computer, no key ([`pdfcraft_ai`]). The answer
//! cites pages as `[Trang N]`; each is a button that goes to that page.
//!
//! The key is kept in the system's key store, never in the settings file. Nothing is sent until
//! Ask is pressed, and then only the question and at most five pages' text.

use std::sync::mpsc;

use craft::behavior::IconId;
use craft::theme::TypeRole;
use craft::theme::variant::{Tone, Variant};
use craft::ui::buttons::Button;
use craft::ui::choice::{Radio, RadioGroup};
use craft::ui::contract::{Bind, Gap, Outcome as _, Pad, Props as _, Show as _, ShowContainer as _};
use craft::ui::dialog::Dialog;
use craft::ui::display::{Elide, Shade, Text};
use craft::ui::form::Field;
use craft::ui::layout_components::{Row, Stack};
use craft::ui::notices::Notice;
use craft::ui::primitives::Span;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::style::SurfaceKind;
use craft::ui::text::TextField;
use pdfcraft_ai::{Answer, Config, Keys, Provider};
use pdfcraft_engine::DocId;

use crate::PdfCraftApp;

/// Default AI provider when none has been chosen yet.
const DEFAULT_PROVIDER: Provider = Provider::Gemini;

/// The assistant's state, kept while the app runs so the key and the last answer survive closing
/// the window.
#[derive(Default)]
pub struct AiAssistant {
    pub open: bool,
    /// Settings-only dialog opened from "Change" in the chat panel (provider, key, model only).
    pub settings_open: bool,
    pub provider: Option<Provider>,
    pub api_key: String,
    /// Empty for the provider's default model.
    pub model: String,
    pub question: String,
    /// The service's address in place of its public one; tests point it at a local server.
    pub base_url: Option<String>,
    /// The last answer or why there was none, and the document it was about.
    pub answer: Option<(DocId, Result<Answer, String>)>,
    pending: Option<(DocId, mpsc::Receiver<Result<Answer, String>>)>,
    /// The question being asked.
    asked: Option<String>,
    /// The chat beside the page: each question and its answer, oldest first.
    pub history: Vec<(String, Result<Answer, String>)>,
    /// Where the user's keys are kept between sessions: the system's key store in the desktop app
    /// ([`Keys::system`]), memory elsewhere. Never the settings file.
    pub keys: Keys,
    /// The provider whose kept key is in `api_key`.
    loaded: Option<Provider>,
    /// "Set up automatically" looking for a signed-in AI tool, off the UI thread.
    detecting: Option<mpsc::Receiver<Result<Provider, String>>>,
    /// What the last look found, shown under the service.
    pub tool_note: Option<Result<String, String>>,
}

impl AiAssistant {
    pub fn asking(&self) -> bool {
        self.pending.is_some()
    }

    pub fn selected_provider(&self) -> Provider {
        self.provider.unwrap_or(DEFAULT_PROVIDER)
    }

    /// The chosen provider's kept key in the key field, once each time the provider changes.
    fn load_key(&mut self) {
        let provider = self.selected_provider();
        if self.loaded != Some(provider) {
            if let Some(kept) = self.keys.get(provider) {
                self.api_key = kept;
            } else if self.loaded.is_some() {
                self.api_key.clear();
            }
            self.loaded = Some(provider);
        }
    }

    /// Forgets the chosen provider's key, in the field and in the key store.
    pub fn forget_key(&mut self) {
        let provider = self.selected_provider();
        let _ = self.keys.forget(provider);
        self.api_key.clear();
    }

    /// Whether Ask can go: a key for a service, nothing for an AI tool on this computer.
    pub fn ready(&self) -> bool {
        !self.selected_provider().needs_key() || !self.api_key.trim().is_empty()
    }

    /// Looks for a signed-in AI tool (Claude Code, Codex, Gemini CLI) and chooses the first one.
    pub fn detect_tool(&mut self, ctx: &egui::Context) {
        if self.detecting.is_some() || cfg!(target_arch = "wasm32") {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(detect());
            ctx.request_repaint();
        });
        self.detecting = Some(rx);
        self.tool_note = None;
    }

    /// Takes what the look found.
    fn detect_poll(&mut self) {
        let Some(rx) = &self.detecting else { return };
        match rx.try_recv() {
            Ok(Ok(provider)) => {
                self.provider = Some(provider);
                let note = crate::i18n::fmt(tl!("Using {tool}, signed in on this computer."), &[("tool", provider.label())]);
                self.tool_note = Some(Ok(note));
                self.detecting = None;
            }
            Ok(Err(why)) => {
                self.tool_note = Some(Err(why));
                self.detecting = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => self.detecting = None,
        }
    }

    fn config(&self) -> Config {
        Config {
            provider: self.selected_provider(),
            api_key: self.api_key.trim().to_owned(),
            model: self.model.clone(),
            base_url: self.base_url.clone(),
        }
    }
}

/// The first signed-in AI tool, or why there is none.
#[cfg(not(target_arch = "wasm32"))]
fn detect() -> Result<Provider, String> {
    use pdfcraft_ai::cli;
    match cli::detect() {
        Some((provider, status)) if status.usable() => Ok(provider),
        Some((provider, _)) => Err(crate::i18n::fmt(
            tl!("{tool} is installed but not signed in. Open a terminal and run: {login}"),
            &[("tool", provider.label()), ("login", cli::login_command(provider))],
        )),
        None => {
            Err(tl!("No Claude Code, Codex or Gemini CLI found. Install one (needs Node.js), for example: npm install -g @google/gemini-cli, then sign in.")
                .to_string())
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn detect() -> Result<Provider, String> {
    Err(tl!("The AI assistant isn't available in the web version yet.").to_string())
}

/// Opens the assistant dialog.
pub(crate) fn open(app: &mut PdfCraftApp) {
    app.ai.open = true;
}

impl PdfCraftApp {
    /// Asks the assistant's question about the active document, off the UI thread.
    pub fn ai_ask(&mut self, ctx: &egui::Context) {
        if self.ai.asking() {
            return;
        }
        if cfg!(target_arch = "wasm32") {
            self.notify_tr("The AI assistant isn't available in the web version yet.");
            return;
        }
        let Some((_, id)) = self.active_ids() else {
            self.ai.answer = None;
            self.notify_tr("Open a document first.");
            return;
        };
        let Some(doc) = self.session.get(id) else { return };
        let source = doc.export_source();
        let config = self.ai.config();
        let question = self.ai.question.clone();
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let pages = source.page_texts();
            let _ = tx.send(pdfcraft_ai::ask(&config, &pages, &question).map_err(|e| e.to_string()));
            ctx.request_repaint();
        });
        self.ai.answer = None;
        self.ai.asked = Some(self.ai.question.clone());
        self.ai.pending = Some((id, rx));
    }

    /// Takes an answer that arrived.
    fn ai_poll(&mut self) {
        let Some((id, rx)) = &self.ai.pending else { return };
        match rx.try_recv() {
            Ok(result) => {
                // A key that got an answer is kept for the next session.
                if result.is_ok() && self.ai.selected_provider().needs_key() && !self.ai.api_key.trim().is_empty() {
                    let provider = self.ai.selected_provider();
                    let key = self.ai.api_key.trim().to_owned();
                    let _ = self.ai.keys.set(provider, &key);
                }
                let question = self.ai.asked.take().unwrap_or_default();
                if result.is_ok() && self.ai.question == question {
                    self.ai.question.clear();
                }
                self.ai.history.push((question, result.clone()));
                self.ai.answer = Some((*id, result));
                self.ai.pending = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.ai.answer = Some((*id, Err(tl!("The assistant stopped before answering.").to_string())));
                self.ai.pending = None;
            }
        }
    }

    /// Goes to `page` (1-based) of the document the answer was about.
    pub fn ai_go_to(&mut self, id: DocId, page: u32) {
        if let Some(index) = self.views.iter().position(|v| v.id == id) {
            self.active = Some(index);
            self.views[index].go_to_page(page.saturating_sub(1) as usize);
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Ask,
    Close,
}

/// Shared service, API key and model fields used by both the full dialog and the settings-only popup.
fn show_provider_settings(ai: &mut AiAssistant, ui: &mut egui::Ui) {
    let service = tl!("AI service").to_string();
    Field::new(service.clone()).show(ui, |ui, _| {
        let mut provider = ai.selected_provider();
        RadioGroup::new(service.clone(), Bind::bound(&mut provider)).show(ui, |ui, _| {
            Row::new().wrap(true).show(ui, |ui, _| {
                for p in Provider::ALL {
                    Radio::new(p).label(p.label().to_string()).show(ui);
                }
            });
        });
        ai.provider = Some(provider);
    });
    ai.load_key();
    ai.detect_poll();
    let provider = ai.selected_provider();
    let mut detect = false;
    Row::new().wrap(true).show(ui, |ui, _| {
        let label = if ai.detecting.is_some() { tl!("Looking…") } else { tl!("Set up automatically") };
        if Button::new(label).id_salt("ai-detect-tool").icon(IconId::new("sparkles")).show(ui).response().clicked() {
            detect = true;
        }
        Text::new(tl!("Uses Claude Code, Codex or Gemini CLI signed in on this computer: no API key."))
            .role(TypeRole::Caption)
            .shade(Shade::Muted)
            .show(ui);
    });
    if detect {
        ai.detect_tool(ui.ctx());
    }
    match &ai.tool_note {
        Some(Ok(note)) => {
            Text::new(note.clone()).tone(Tone::Good).role(TypeRole::Caption).show(ui);
        }
        Some(Err(why)) => {
            Text::new(why.clone()).tone(Tone::Warn).role(TypeRole::Caption).show(ui);
        }
        None => {}
    }
    if provider.needs_key() {
        let mut forget = false;
        Row::new().wrap(true).show(ui, |ui, _| {
            TextField::new(tl!("API key"), Bind::bound(&mut ai.api_key)).masked().placeholder(tl!("Paste your own key")).show(ui);
            TextField::new(tl!("Model"), Bind::bound(&mut ai.model)).placeholder(provider.default_model()).show(ui);
            if !ai.api_key.is_empty()
                && Button::new(tl!("Forget key")).id_salt("ai-forget-key").variant(Variant::GHOST).show(ui).response().clicked()
            {
                forget = true;
            }
        });
        if forget {
            ai.forget_key();
        }
        Text::new(tl!(
            "Your key is kept in this computer's secure store (Windows Credential Manager or macOS Keychain), never in VietPDF's settings. Asking sends the question and at most 5 pages of this document to the service you chose."
        ))
        .shade(Shade::Muted)
        .show(ui);
    } else {
        TextField::new(tl!("Model"), Bind::bound(&mut ai.model)).placeholder(tl!("The tool's default")).show(ui);
        Text::new(crate::i18n::fmt(
            tl!("No key needed: VietPDF asks {tool} signed in on this computer, with your own plan. Asking sends the question and at most 5 pages of this document through it. Not installed: {install}. Not signed in: {login}."),
            &[("tool", provider.label()), ("install", cli_install(provider)), ("login", cli_login(provider))],
        ))
        .shade(Shade::Muted)
        .show(ui);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn cli_install(provider: Provider) -> &'static str {
    pdfcraft_ai::cli::install_command(provider)
}

#[cfg(not(target_arch = "wasm32"))]
fn cli_login(provider: Provider) -> &'static str {
    pdfcraft_ai::cli::login_command(provider)
}

#[cfg(target_arch = "wasm32")]
fn cli_install(_: Provider) -> &'static str {
    ""
}

#[cfg(target_arch = "wasm32")]
fn cli_login(_: Provider) -> &'static str {
    ""
}

/// Shows the settings-only popup for changing AI service, API key and model (no question form).
fn show_settings(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    if !app.ai.settings_open {
        return;
    }
    let mut open = true;
    let buttons = vec![FooterButton::new(tl!("Done"), DialogRole::Cancel)];
    let shown = Dialog::new(tl!("AI Assistant settings")).opened(Bind::bound(&mut open)).buttons(buttons).show(ui, |ui, _| {
        show_provider_settings(&mut app.ai, ui);
    });
    if shown.output.picked.is_some() {
        open = false;
    }
    app.ai.settings_open = open;
}

/// Shows the assistant (and settings popup when open).
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    app.ai_poll();
    show_settings(app, ui);
    if !app.ai.open {
        return;
    }
    if app.ai.asking() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    let actions = [
        (Action::Ask, FooterButton::new(tl!("Ask"), DialogRole::Accept).stays_open(true)),
        (Action::Close, FooterButton::new(tl!("Close"), DialogRole::Cancel)),
    ];
    let buttons: Vec<FooterButton> = actions.iter().map(|(_, b)| b.clone()).collect();
    let mut open = true;
    let mut submitted = false;
    let mut go_to = None;
    // The design's subtitle: which document the questions are about.
    let about = app.active_ids().and_then(|(_, id)| app.session.get(id)).map(|doc| doc.display_name());
    let ai = &mut app.ai;
    let shown = Dialog::new(tl!("AI Assistant")).opened(Bind::bound(&mut open)).buttons(buttons).show(ui, |ui, _cx| {
        if let Some(name) = &about {
            Text::new(crate::i18n::fmt(tl!("Asking about {name}"), &[("name", name)])).shade(Shade::Muted).show(ui);
        }
        show_provider_settings(ai, ui);
        let input = TextField::new(tl!("Question"), Bind::bound(&mut ai.question))
            .lines(3)
            .submits()
            .placeholder(tl!("e.g. What is the monthly rent?"))
            .show(ui);
        submitted = input.submitted;
        if ai.asking() {
            Text::new(tl!("Asking…")).shade(Shade::Muted).show(ui);
        }
        match &ai.answer {
            Some((id, Ok(answer))) => {
                let id = *id;
                // The answer card: the text, the pages it cites as chips, and the AI notice.
                Stack::new().label(tl!("Answer")).fill_width().surface(SurfaceKind::Raised).pad(Pad::Regular).show(ui, |ui, _| {
                    Text::new(tl!("Answer")).role(TypeRole::Heading).show(ui);
                    Text::styled(markdown_spans(&answer.text)).show(ui);
                    let mut copy = false;
                    Row::new().wrap(true).show(ui, |ui, _| {
                        for &page in &answer.cited {
                            if Button::new(format!("{} {page}", tl!("Page"))).icon(IconId::new("file")).show(ui).response().clicked() {
                                go_to = Some((id, page));
                            }
                        }
                        if Button::new(tl!("Copy"))
                            .id_salt("ai-dialog-copy")
                            .icon(IconId::new("copy"))
                            .variant(Variant::GHOST)
                            .show(ui)
                            .response()
                            .clicked()
                        {
                            copy = true;
                        }
                    });
                    if copy {
                        ui.ctx().copy_text(plain_answer_text(&answer.text));
                    }
                    let _ = Notice::new(Tone::Warn, tl!("Generated by AI. Check it against the pages cited.").to_string()).show(ui);
                });
            }
            Some((_, Err(message))) => {
                Text::new(message.clone()).show(ui);
            }
            None => {}
        }
    });
    let picked = shown.output.picked.and_then(|at| actions.get(at)).map(|(a, _)| *a);
    let ctx = ui.ctx().clone();
    match picked {
        Some(Action::Ask) => app.ai_ask(&ctx),
        Some(Action::Close) => open = false,
        None if submitted => app.ai_ask(&ctx),
        None => {}
    }
    if let Some((id, page)) = go_to {
        app.ai_go_to(id, page);
    }
    app.ai.open = open;
}

/// The suggestions under the chat: the button's label and the question it asks.
const SUGGESTIONS: [(&str, &str); 2] = [
    ("Summarize the document", "Summarize this document, citing pages."),
    ("List the key figures", "List the key figures in this document, citing pages."),
];

/// The assistant as a chat in the side panel (the VietSoft design's "Hỏi AI trong panel"): the questions and
/// answers so far with their pages, the suggestions, the question field and the service in use.
pub(crate) fn panel(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    app.ai_poll();
    if app.ai.asking() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    let about = app.active_ids().and_then(|(_, id)| app.session.get(id)).map(|doc| doc.display_name());
    let (mut ask, mut clear_chat, mut go_to, mut suggestion) = (false, false, None, None);
    let settings = std::cell::Cell::new(false);
    let mut copied_answer: Option<String> = None;
    let mut input_submitted = false;
    let ai = &mut app.ai;
    ai.load_key();
    let provider = ai.selected_provider();
    let model_name = if ai.model.trim().is_empty() { provider.default_model() } else { ai.model.trim() }.to_owned();
    let has_key = ai.ready();
    let asking = ai.asking();
    let history = &ai.history;
    let has_history = !history.is_empty();
    let question = &mut ai.question;

    Stack::new()
        .fill()
        .gap(Gap::Tight)
        .header(|ui, _| {
            Stack::new().fill_width().gap(Gap::Tight).show(ui, |ui, _| {
                if about.is_some() || has_history {
                    Row::new().wrap(true).show(ui, |ui, _| {
                        if let Some(name) = &about {
                            Text::new(crate::i18n::fmt(tl!("Asking about {name}"), &[("name", name)]))
                                .role(TypeRole::Caption)
                                .shade(Shade::Muted)
                                .elide(Elide::End)
                                .show(ui);
                        }
                        if has_history
                            && Button::new(tl!("Clear"))
                                .id_salt("ai-chat-clear")
                                .icon(IconId::new("trash-2"))
                                .variant(Variant::GHOST)
                                .tooltip(tl!("Clear chat"))
                                .show(ui)
                                .response()
                                .clicked()
                        {
                            clear_chat = true;
                        }
                    });
                }
                if !has_key {
                    Row::new().wrap(true).show(ui, |ui, _| {
                        let msg = crate::i18n::fmt(tl!("No API key yet for {provider}."), &[("provider", provider.label())]);
                        Text::new(msg).tone(Tone::Warn).role(TypeRole::Caption).show(ui);
                        if Button::new(tl!("Enter key")).id_salt("ai-chat-enter-key").variant(Variant::GHOST).show(ui).response().clicked() {
                            settings.set(true);
                        }
                    });
                }
            });
        })
        .footer(|ui, _| {
            Stack::new().fill_width().gap(Gap::Tight).show(ui, |ui, _| {
                Row::new().wrap(true).show(ui, |ui, _| {
                    for (label, prompt) in SUGGESTIONS {
                        if Button::new(tl!(label)).id_salt(("ai-suggestion", label)).show(ui).response().clicked() {
                            suggestion = Some(tl!(prompt).to_string());
                        }
                    }
                });
                let input = TextField::new(tl!("Question"), Bind::bound(question))
                    .lines(2)
                    .submits()
                    .placeholder(tl!("Ask about this document…"))
                    .show(ui);
                input_submitted = input.submitted;
                Row::new().wrap(true).show(ui, |ui, _| {
                    if Button::new(tl!("Ask"))
                        .id_salt("ai-chat-ask")
                        .variant(Variant::PRIMARY)
                        .loading(asking)
                        .show(ui)
                        .response()
                        .clicked()
                    {
                        ask = true;
                    }
                    Text::new(if model_name.is_empty() { provider.label().to_owned() } else { format!("{} · {model_name}", provider.label()) }).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                    if Button::new(tl!("Change")).id_salt("ai-chat-change").variant(Variant::GHOST).show(ui).response().clicked() {
                        settings.set(true);
                    }
                });
                if has_history {
                    Text::new(tl!("Generated by AI. Check it against the pages cited."))
                        .role(TypeRole::Caption)
                        .shade(Shade::Faint)
                        .show(ui);
                }
            });
        })
        .show(ui, |ui, _| {
            egui::ScrollArea::vertical().id_salt("vietpdf-ai-chat").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                if !has_history && !asking {
                    Text::new(tl!("Ask anything about this document, or pick a suggestion below.")).shade(Shade::Muted).show(ui);
                }
                for (at, (q, answer)) in history.iter().enumerate() {
                    Stack::new()
                        .label(tl!("You"))
                        .fill_width()
                        .surface(SurfaceKind::Background)
                        .pad(Pad::Control)
                        .gap(Gap::Tight)
                        .show(ui, |ui, _| {
                            Text::new(tl!("You")).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                            Text::new(q.clone()).show(ui);
                        });
                    ui.add_space(4.0);
                    match answer {
                        Ok(answer) => {
                            Stack::new()
                                .label(tl!("Answer"))
                                .fill_width()
                                .surface(SurfaceKind::Raised)
                                .pad(Pad::Control)
                                .gap(Gap::Tight)
                                .show(ui, |ui, _| {
                                    Text::new(tl!("AI Assistant")).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                                    Text::styled(markdown_spans(&answer.text)).show(ui);
                                    Row::new().wrap(true).show(ui, |ui, _| {
                                        for &page in &answer.cited {
                                            let label = format!("{} {page}", tl!("Page"));
                                            if Button::new(label).id_salt(("ai-chat-page", at, page)).icon(IconId::new("file")).show(ui).response().clicked()
                                            {
                                                go_to = Some(page);
                                            }
                                        }
                                        if Button::new(tl!("Copy"))
                                            .id_salt(("ai-chat-copy", at))
                                            .icon(IconId::new("copy"))
                                            .variant(Variant::GHOST)
                                            .show(ui)
                                            .response()
                                            .clicked()
                                        {
                                            copied_answer = Some(answer.text.clone());
                                        }
                                    });
                                });
                        }
                        Err(message) => {
                            let _ = Notice::new(Tone::Bad, message.clone()).show(ui);
                        }
                    }
                    ui.add_space(8.0);
                }
                if asking {
                    Text::new(tl!("Asking…")).shade(Shade::Muted).show(ui);
                }
            });
        });

    if let Some(text) = copied_answer {
        ui.ctx().copy_text(plain_answer_text(&text));
    }
    let ctx = ui.ctx().clone();
    if clear_chat {
        app.ai.history.clear();
        app.ai.answer = None;
    }
    if let Some(prompt) = suggestion {
        app.ai.question = prompt;
        ask = true;
    }
    if ask || input_submitted {
        app.ai_ask(&ctx);
    }
    if settings.get() {
        app.ai.settings_open = true;
    }
    if let (Some(page), Some((_, id))) = (go_to, app.active_ids()) {
        app.ai_go_to(id, page);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct InlineStyle {
    strong: bool,
    italic: bool,
    mono: bool,
    strikethrough: bool,
}

fn push_span(out: &mut Vec<Span<'static>>, text: &str, style: InlineStyle) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut()
        && last.strong == style.strong
        && last.italic == style.italic
        && last.mono == style.mono
        && last.strikethrough == style.strikethrough
    {
        last.text.to_mut().push_str(text);
        return;
    }
    let mut span = Span::new(text.to_owned());
    if style.strong {
        span = span.strong();
    }
    if style.italic {
        span = span.italic();
    }
    if style.mono {
        span = span.mono();
    }
    if style.strikethrough {
        span = span.strikethrough();
    }
    out.push(span);
}

fn find_closing_delim(s: &str, delim: &str) -> Option<usize> {
    let mut chars = s.char_indices();
    while let Some((idx, ch)) = chars.next() {
        if ch == '\\' {
            let _ = chars.next();
            continue;
        }
        if idx > 0 && s[idx..].starts_with(delim) {
            if delim.len() == 1 {
                // Avoid matching a single `*` or `_` inside a `**` or `__` run, or preceded by space.
                let prev = s[..idx].chars().next_back();
                let next = s[idx + delim.len()..].chars().next();
                if prev.is_some_and(char::is_whitespace) || next == Some(ch) {
                    continue;
                }
                if delim == "_" && next.is_some_and(char::is_alphanumeric) {
                    continue;
                }
            }
            return Some(idx);
        }
    }
    None
}

fn parse_inline(s: &str, style: InlineStyle, out: &mut Vec<Span<'static>>) {
    let mut rest = s;
    let mut prev_char: Option<char> = None;
    while !rest.is_empty() {
        if let Some(after_slash) = rest.strip_prefix('\\')
            && let Some(ch) = after_slash.chars().next()
            && matches!(ch, '\\' | '*' | '_' | '`' | '~' | '#' | '[' | ']')
        {
            let mut buf = [0u8; 4];
            let s_ch = ch.encode_utf8(&mut buf);
            push_span(out, s_ch, style);
            prev_char = Some(ch);
            rest = &after_slash[ch.len_utf8()..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
        {
            push_span(out, &after[..end], InlineStyle { mono: true, ..style });
            prev_char = Some('`');
            rest = &after[end + 1..];
            continue;
        }
        if let Some((delim, next_style)) = [
            ("***", InlineStyle { strong: true, italic: true, ..style }),
            ("___", InlineStyle { strong: true, italic: true, ..style }),
            ("**", InlineStyle { strong: true, ..style }),
            ("__", InlineStyle { strong: true, ..style }),
            ("~~", InlineStyle { strikethrough: true, ..style }),
        ]
        .into_iter()
        .find_map(|(d, st)| rest.strip_prefix(d).map(|after| (d, after, st)))
        .and_then(|(d, after, st)| find_closing_delim(after, d).map(|end| (d, (after, end, st))))
        {
            let (after, end, st) = next_style;
            parse_inline(&after[..end], st, out);
            prev_char = delim.chars().next();
            rest = &after[end + delim.len()..];
            continue;
        }
        let single_delim = if rest.starts_with('*') && !rest.starts_with("**") {
            Some('*')
        } else if rest.starts_with('_') && !rest.starts_with("__") && !prev_char.is_some_and(char::is_alphanumeric) {
            Some('_')
        } else {
            None
        };
        if let Some(d) = single_delim {
            let after = &rest[1..];
            let mut buf = [0u8; 4];
            let delim_str = d.encode_utf8(&mut buf);
            if !after.chars().next().is_none_or(char::is_whitespace)
                && let Some(end) = find_closing_delim(after, delim_str)
            {
                parse_inline(&after[..end], InlineStyle { italic: true, ..style }, out);
                prev_char = Some(d);
                rest = &after[end + 1..];
                continue;
            }
        }
        let next_special = rest
            .char_indices()
            .skip(1)
            .find(|&(_, c)| matches!(c, '\\' | '`' | '*' | '_' | '~'))
            .map_or(rest.len(), |(i, _)| i);
        let chunk = &rest[..next_special];
        push_span(out, chunk, style);
        prev_char = chunk.chars().next_back();
        rest = &rest[next_special..];
    }
}

/// Converts Markdown from an LLM reply into rich [`Span`]s (bold, italic, monospace, bullet
/// points) so raw `**` or `*` markers never clutter the UI.
pub(crate) fn markdown_spans(text: &str) -> Vec<Span<'static>> {
    let normalized = text.replace("\r\n", "\n");
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut first_line = true;
    for line in normalized.split('\n') {
        let trimmed_start = line.trim_start();
        if trimmed_start.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !first_line {
            push_span(&mut out, "\n", InlineStyle::default());
        }
        first_line = false;
        if in_fence {
            push_span(&mut out, line, InlineStyle { mono: true, ..InlineStyle::default() });
            continue;
        }
        let hashes = trimmed_start.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && trimmed_start[hashes..].starts_with([' ', '\t']) {
            let heading = trimmed_start[hashes..].trim().trim_end_matches('#').trim_end();
            parse_inline(heading, InlineStyle { strong: true, ..InlineStyle::default() }, &mut out);
            continue;
        }
        let indent = line.len() - trimmed_start.len();
        if let Some(after_bullet) = trimmed_start.strip_prefix("* ").or_else(|| trimmed_start.strip_prefix("- ")).or_else(|| trimmed_start.strip_prefix("+ ")) {
            let bullet = if indent >= 2 { "  • " } else { "• " };
            push_span(&mut out, bullet, InlineStyle::default());
            parse_inline(after_bullet, InlineStyle::default(), &mut out);
            continue;
        }
        parse_inline(line, InlineStyle::default(), &mut out);
    }
    if out.is_empty() {
        out.push(Span::new(""));
    }
    out
}

/// Plain text of a formatted AI answer (for clipboard copy).
pub(crate) fn plain_answer_text(text: &str) -> String {
    markdown_spans(text).into_iter().map(|s| s.text.into_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_formats_bullets_and_bold_without_asterisks() {
        let raw = "Dựa trên tài liệu:\n\n* **Cuộc kháng chiến chống Tống năm 981:** Giúp bảo vệ nền độc lập [Trang 6].\n* **Nguyên nhân:** Thắng lợi của `Trần Hưng Đạo` [Trang 8].";
        let spans = markdown_spans(raw);
        let plain: String = spans.iter().map(|s| s.text.as_ref()).collect();
        assert!(!plain.contains('*'), "no raw asterisks in: {plain}");
        assert!(!plain.contains('`'), "no raw backticks in: {plain}");
        assert!(plain.contains("• Cuộc kháng chiến chống Tống năm 981: Giúp bảo vệ"), "{plain}");
        assert!(spans.iter().any(|s| s.strong && s.text == "Cuộc kháng chiến chống Tống năm 981:"));
        assert!(spans.iter().any(|s| s.mono && s.text == "Trần Hưng Đạo"));
    }

    #[test]
    fn markdown_preserves_math_and_snake_case_while_formatting_headings_and_emphasis() {
        let raw = "### Tóm tắt\nGiá trị 2 * 3 = 6 và biến `ten_bien_1` hoặc ten_bien_2, ***rất quan trọng*** và *ghi chú*.";
        let spans = markdown_spans(raw);
        let plain = plain_answer_text(raw);
        assert!(plain.starts_with("Tóm tắt\n"), "{plain}");
        assert!(plain.contains("2 * 3 = 6"), "{plain}");
        assert!(plain.contains("ten_bien_2"), "{plain}");
        assert!(spans.iter().any(|s| s.strong && s.text == "Tóm tắt"));
        assert!(spans.iter().any(|s| s.strong && s.italic && s.text == "rất quan trọng"));
        assert!(spans.iter().any(|s| s.italic && !s.strong && s.text == "ghi chú"));
    }
}
