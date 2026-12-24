//! The AI assistant (VietPDF, add-ai-plugin, WBS 4.14): a question about the open document,
//! answered by the Claude Code, Codex or Gemini CLI the user signed in to on this computer, no key,
//! or by Claude, OpenAI or Gemini with the user's own API key ([`pdfcraft_ai`]). The answer cites
//! pages as `[Trang N]`; each is a button that goes to that page.
//!
//! The settings follow VietSlide's AI settings (the VietSoft design): the AI accounts first, each
//! with what it needs next (Install, Sign in, Use), then the API keys under Other options, a
//! connection check, and Save. The key is kept in the system's key store, never in the settings
//! file. Nothing is sent until Ask is pressed, and then only the question and at most five pages' text.

use std::sync::mpsc;

use craft::behavior::IconId;
use craft::theme::TypeRole;
use craft::theme::variant::{Tone, Variant};
use craft::ui::buttons::{Button, IconButton};
use craft::ui::choice::{Radio, RadioGroup};
use craft::ui::contract::{Bind, Gap, Outcome as _, Pad, Props as _, Show as _, ShowContainer as _};
use craft::ui::controls::disclosure::Disclosure;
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

/// What the settings know of one AI tool (Claude Code, Codex, Gemini CLI).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ToolState {
    #[default]
    Unchecked,
    Checking,
    Missing,
    SignedOut,
    SignedIn,
    /// Installed; whether it's signed in shows only when asked (Gemini CLI).
    Installed,
    Installing,
    SigningIn,
}

impl ToolState {
    fn busy(&self) -> bool {
        matches!(self, ToolState::Installing | ToolState::SigningIn)
    }
}

/// One AI tool's row in the settings: its state, and why the last Install or Sign in failed.
#[derive(Clone, Debug, Default)]
pub struct ToolRow {
    pub state: ToolState,
    pub error: Option<String>,
}

enum ToolEvent {
    State(ToolState),
    Failed(String),
}

type ToolEvents = (mpsc::Sender<(Provider, ToolEvent)>, mpsc::Receiver<(Provider, ToolEvent)>);

/// The assistant's state, kept while the app runs so the key and the last answer survive closing
/// the window.
#[derive(Default)]
pub struct AiAssistant {
    pub open: bool,
    /// The settings dialog, opened from the chat panel (accounts, keys and model; no question).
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
    /// What the last look found, shown in the chat's connection card.
    pub tool_note: Option<Result<String, String>>,
    /// The AI tools in the settings, in [`Provider::CLI`] order.
    pub tools: [ToolRow; 3],
    tool_events: Option<ToolEvents>,
    /// The settings as they were when the dialog opened: Cancel puts them back.
    before: Option<(Option<Provider>, String, String)>,
    /// Whether "Other options: API key" is open; `None` until the user opens or closes it, open
    /// then for a provider that takes a key.
    api_open: Option<bool>,
    /// The connection check running, and what the last one found.
    checking: Option<mpsc::Receiver<Result<(), String>>>,
    pub check: Option<Result<String, String>>,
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

    /// Opens the settings dialog: remembers the settings for Cancel and checks the AI tools again.
    pub fn open_settings(&mut self, ctx: &egui::Context) {
        self.settings_open = true;
        self.before = Some((self.provider, self.api_key.clone(), self.model.clone()));
        self.check = None;
        self.api_open = None;
        self.check_tools(ctx);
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

    fn tool_row(&mut self, provider: Provider) -> Option<&mut ToolRow> {
        let at = Provider::CLI.iter().position(|p| *p == provider)?;
        self.tools.get_mut(at)
    }

    /// Runs `work` for `provider`'s tool off the UI thread; what it sends lands in the tool's row.
    fn tool_work(&mut self, ctx: &egui::Context, provider: Provider, work: impl FnOnce(&dyn Fn(ToolEvent)) + Send + 'static) {
        let tx = self.tool_events.get_or_insert_with(mpsc::channel).0.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            work(&|event| {
                let _ = tx.send((provider, event));
                ctx.request_repaint();
            });
        });
    }

    /// Checks whether each AI tool is installed and signed in, off the UI thread.
    pub fn check_tools(&mut self, ctx: &egui::Context) {
        for provider in Provider::CLI {
            let Some(row) = self.tool_row(provider) else { continue };
            if row.state.busy() {
                continue;
            }
            row.state = ToolState::Checking;
            self.tool_work(ctx, provider, move |send| send(ToolEvent::State(tools::state(provider))));
        }
    }

    /// Installs `provider`'s tool (and Node.js when it's missing), then checks it again.
    fn install_tool(&mut self, ctx: &egui::Context, provider: Provider) {
        if let Some(row) = self.tool_row(provider) {
            *row = ToolRow { state: ToolState::Installing, error: None };
        }
        self.tool_work(ctx, provider, move |send| {
            if let Err(why) = tools::install(provider) {
                send(ToolEvent::Failed(why));
            }
            send(ToolEvent::State(tools::state(provider)));
        });
    }

    /// Opens `provider`'s sign-in, then checks every few seconds until it's signed in (five minutes at most).
    fn sign_in_tool(&mut self, ctx: &egui::Context, provider: Provider) {
        if let Some(row) = self.tool_row(provider) {
            *row = ToolRow { state: ToolState::SigningIn, error: None };
        }
        self.tool_work(ctx, provider, move |send| {
            if let Err(why) = tools::sign_in(provider) {
                send(ToolEvent::Failed(why));
                send(ToolEvent::State(tools::state(provider)));
                return;
            }
            let start = std::time::Instant::now();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let state = tools::state(provider);
                if state == ToolState::SignedIn || start.elapsed() > std::time::Duration::from_secs(300) {
                    send(ToolEvent::State(state));
                    return;
                }
            }
        });
    }

    /// Takes what the AI tools' checks, installs and sign-ins found.
    fn tools_poll(&mut self) {
        let Some((_, rx)) = &self.tool_events else { return };
        let events: Vec<(Provider, ToolEvent)> = rx.try_iter().collect();
        for (provider, event) in events {
            let Some(row) = self.tool_row(provider) else { continue };
            match event {
                ToolEvent::State(state) => row.state = state,
                ToolEvent::Failed(why) => row.error = Some(why),
            }
        }
    }

    /// Sends a one-word question with the settings as they are, off the UI thread.
    fn check_connection(&mut self, ctx: &egui::Context) {
        if self.checking.is_some() {
            return;
        }
        let config = self.config();
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let pages = ["VietPDF".to_owned()];
            let _ = tx.send(pdfcraft_ai::ask(&config, &pages, "Reply with one word: OK").map(drop).map_err(|e| e.to_string()));
            ctx.request_repaint();
        });
        self.checking = Some(rx);
        self.check = None;
    }

    fn check_poll(&mut self) {
        let Some(rx) = &self.checking else { return };
        match rx.try_recv() {
            Ok(result) => {
                let label = self.selected_provider().label();
                self.check = Some(result.map(|()| crate::i18n::fmt(tl!("Connected: {provider} answered."), &[("provider", label)])));
                self.checking = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => self.checking = None,
        }
    }

    /// Keeps the settings: a key for a service goes to the key store.
    fn save_settings(&mut self) {
        let provider = self.selected_provider();
        if provider.needs_key() && !self.api_key.trim().is_empty() {
            let key = self.api_key.trim().to_owned();
            let _ = self.keys.set(provider, &key);
        }
        self.before = None;
        self.settings_open = false;
    }

    /// Puts the settings back as they were when the dialog opened.
    fn cancel_settings(&mut self) {
        if let Some((provider, key, model)) = self.before.take() {
            self.provider = provider;
            self.api_key = key;
            self.model = model;
            self.loaded = Some(self.selected_provider());
        }
        self.settings_open = false;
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

/// The AI tools on this computer, through [`pdfcraft_ai::cli`].
#[cfg(not(target_arch = "wasm32"))]
mod tools {
    use pdfcraft_ai::Provider;
    use pdfcraft_ai::cli::{self, InstallError, Status};

    use super::ToolState;

    pub fn state(provider: Provider) -> ToolState {
        match cli::status(provider, None) {
            Status::Missing => ToolState::Missing,
            Status::SignedOut(_) => ToolState::SignedOut,
            Status::SignedIn(_) => ToolState::SignedIn,
            Status::Unknown(_) => ToolState::Installed,
        }
    }

    pub fn install(provider: Provider) -> Result<(), String> {
        cli::install(provider).map(drop).map_err(|e| match e {
            InstallError::NoNode(why) => crate::i18n::fmt(
                tl!("Node.js is needed and couldn't be installed. Install it from nodejs.org, then press Install again. {why}"),
                &[("why", &why)],
            ),
            InstallError::Failed(why) => crate::i18n::fmt(tl!("Couldn't install {tool}: {why}"), &[("tool", provider.label()), ("why", &why)]),
        })
    }

    pub fn sign_in(provider: Provider) -> Result<(), String> {
        let program = cli::find(provider).ok_or_else(|| crate::i18n::fmt(tl!("{tool} isn't installed."), &[("tool", provider.label())]))?;
        cli::login(provider, &program).map_err(|why| crate::i18n::fmt(tl!("Couldn't open the sign-in: {why}"), &[("why", &why)]))
    }
}

#[cfg(target_arch = "wasm32")]
mod tools {
    use pdfcraft_ai::Provider;

    use super::ToolState;

    pub fn state(_: Provider) -> ToolState {
        ToolState::Missing
    }

    pub fn install(_: Provider) -> Result<(), String> {
        Err(tl!("The AI assistant isn't available in the web version yet.").to_string())
    }

    pub fn sign_in(provider: Provider) -> Result<(), String> {
        install(provider)
    }
}

/// The first signed-in AI tool, or why there is none.
#[cfg(not(target_arch = "wasm32"))]
fn detect() -> Result<Provider, String> {
    use pdfcraft_ai::cli;
    match cli::detect() {
        Some((provider, status)) if status.usable() => Ok(provider),
        Some((provider, _)) => Err(crate::i18n::fmt(
            tl!("{tool} is installed but not signed in. Press Other options, then Sign in."),
            &[("tool", provider.label())],
        )),
        None => Err(tl!("No Claude Code, Codex or Gemini CLI on this computer. Press Other options to install one and sign in.").to_string()),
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

/// A card of the settings and the chat: a raised box the width of its column.
fn card(ui: &mut egui::Ui, label: &str, content: impl FnMut(&mut egui::Ui, &mut craft::ui::contract::BodyCx<'_>)) {
    Stack::new().label(label.to_owned()).fill_width().surface(SurfaceKind::Raised).pad(Pad::Control).gap(Gap::Tight).show(ui, content);
}

fn strong(text: &str) -> Text {
    Text::styled(vec![Span::new(text.to_owned()).strong()])
}

/// What a tool's row says, how, and the button that takes it further.
fn tool_status(state: &ToolState, in_use: bool) -> (String, Option<Tone>, Option<&'static str>) {
    let (text, tone, action) = match state {
        ToolState::Unchecked | ToolState::Checking => (tl!("Checking…"), None, None),
        ToolState::Missing => (tl!("Not installed"), None, Some("Install")),
        ToolState::SignedOut => (tl!("Not signed in"), Some(Tone::Warn), Some("Sign in")),
        ToolState::SignedIn => (tl!("Signed in"), Some(Tone::Good), Some("Use")),
        ToolState::Installed => (tl!("Installed"), None, Some("Use")),
        ToolState::Installing => (tl!("Installing…"), None, None),
        ToolState::SigningIn => (tl!("Signing in…"), Some(Tone::Warn), None),
    };
    if in_use && action == Some("Use") {
        (format!("{text} · {}", tl!("In use")), tone, None)
    } else {
        (text.to_owned(), tone, action)
    }
}

/// The settings, in the settings dialog and in the full assistant dialog: the AI accounts on this
/// computer, the API keys under Other options, and the connection check.
fn settings_body(ai: &mut AiAssistant, ui: &mut egui::Ui) {
    ai.tools_poll();
    ai.detect_poll();
    ai.check_poll();
    let ctx = ui.ctx().clone();
    if ai.tools.iter().all(|row| row.state == ToolState::Unchecked) {
        ai.check_tools(&ctx);
    }
    if ai.tools.iter().any(|row| row.state.busy() || row.state == ToolState::Checking) || ai.checking.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    // The AI accounts.
    let mut check_again = false;
    Row::new().wrap(true).show(ui, |ui, _| {
        strong(tl!("Your AI accounts")).show(ui);
        if Button::new(tl!("Check again")).id_salt("ai-tools-check").variant(Variant::GHOST).show(ui).response().clicked() {
            check_again = true;
        }
    });
    Text::new(tl!(
        "Asking sends the question and at most 5 pages of this document to the account you choose. Nothing changes until you press Save."
    ))
    .role(TypeRole::Caption)
    .shade(Shade::Muted)
    .show(ui);
    let mut picked: Option<(Provider, &'static str)> = None;
    for (at, provider) in Provider::CLI.into_iter().enumerate() {
        let row = ai.tools[at].clone();
        let (status, tone, action) = tool_status(&row.state, ai.provider == Some(provider));
        card(ui, provider.label(), |ui, _| {
            Row::new().wrap(true).show(ui, |ui, _| {
                strong(provider.label()).show(ui);
                let text = Text::new(status.clone()).role(TypeRole::Caption);
                match tone {
                    Some(tone) => text.tone(tone).show(ui),
                    None => text.shade(Shade::Muted).show(ui),
                };
                if let Some(action) = action
                    && Button::new(tl!(action)).id_salt(("ai-tool", provider.id())).variant(Variant::SECONDARY).show(ui).response().clicked()
                {
                    picked = Some((provider, action));
                }
            });
            let hint = match row.state {
                ToolState::Installing => Some(tl!("Installing with npm (Node.js first if it's missing; Windows may ask your permission). This takes a few minutes.")),
                ToolState::SigningIn if provider == Provider::GeminiCli => {
                    Some(tl!("In the window that opened, choose Login with Google and sign in in the browser, then type /quit."))
                }
                ToolState::SigningIn => Some(tl!("Sign in in the browser that opened, then come back here.")),
                _ => None,
            };
            if let Some(hint) = hint {
                Text::new(hint).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
            }
            if let Some(why) = &row.error {
                Text::new(why.clone()).role(TypeRole::Caption).tone(Tone::Bad).show(ui);
            }
        });
    }
    if check_again {
        ai.check_tools(&ctx);
    }
    match picked {
        Some((provider, "Install")) => ai.install_tool(&ctx, provider),
        Some((provider, "Sign in")) => ai.sign_in_tool(&ctx, provider),
        Some((provider, _)) => {
            ai.provider = Some(provider);
            ai.api_open = Some(false);
            ai.check = None;
        }
        None => {}
    }

    // The API keys.
    let provider = ai.selected_provider();
    let mut api_open = ai.api_open.unwrap_or(provider.needs_key());
    let other = tl!("Other options: API key").to_string();
    Row::new().show(ui, |ui, _| {
        Disclosure::new(Bind::bound(&mut api_open)).label(other.clone()).show(ui);
        Text::new(other.clone()).show(ui);
    });
    if ai.api_open.is_some() || api_open != provider.needs_key() {
        ai.api_open = Some(api_open);
    }
    if api_open {
        let service = tl!("AI service").to_string();
        Field::new(service.clone()).show(ui, |ui, _| {
            let mut chosen = provider;
            RadioGroup::new(service.clone(), Bind::bound(&mut chosen)).show(ui, |ui, _| {
                Row::new().wrap(true).show(ui, |ui, _| {
                    for p in Provider::ALL.into_iter().filter(|p| p.needs_key()) {
                        Radio::new(p).label(p.label().to_string()).show(ui);
                    }
                });
            });
            if chosen != provider {
                ai.provider = Some(chosen);
                ai.check = None;
            }
        });
        ai.load_key();
        let provider = ai.selected_provider();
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
            Text::new(tl!("Your key is kept in this computer's secure store (Windows Credential Manager or macOS Keychain), never in VietPDF's settings."))
                .role(TypeRole::Caption)
                .shade(Shade::Muted)
                .show(ui);
        } else {
            Text::new(tl!("Choose a service above to use an API key in place of the account."))
                .role(TypeRole::Caption)
                .shade(Shade::Muted)
                .show(ui);
        }
    }

    // The connection check.
    let mut check = false;
    let checking = ai.checking.is_some();
    card(ui, tl!("Connection"), |ui, _| {
        Row::new().wrap(true).show(ui, |ui, _| {
            match &ai.check {
                _ if checking => Text::new(tl!("Checking the connection…")).shade(Shade::Muted).show(ui),
                Some(Ok(note)) => Text::new(note.clone()).tone(Tone::Good).show(ui),
                Some(Err(why)) => Text::new(why.clone()).tone(Tone::Bad).show(ui),
                None => Text::new(tl!("Connection not checked")).shade(Shade::Muted).show(ui),
            };
            if Button::new(tl!("Check connection")).id_salt("ai-check-connection").loading(checking).show(ui).response().clicked() {
                check = true;
            }
        });
    });
    if check {
        ai.check_connection(&ctx);
    }
}

/// The settings dialog: the settings, then Cancel and Save.
fn show_settings(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    if !app.ai.settings_open {
        return;
    }
    let ai = &mut app.ai;
    if ai.before.is_none() {
        ai.before = Some((ai.provider, ai.api_key.clone(), ai.model.clone()));
    }
    let mut open = true;
    let buttons = vec![FooterButton::new(tl!("Cancel"), DialogRole::Cancel), FooterButton::new(tl!("Save settings"), DialogRole::Accept)];
    let shown = Dialog::new(tl!("AI Assistant settings")).opened(Bind::bound(&mut open)).buttons(buttons).show(ui, |ui, _| {
        Text::new(tl!("Choose an AI account signed in on this computer, or an API key.")).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
        settings_body(ai, ui);
    });
    match shown.output.picked {
        Some(1) => ai.save_settings(),
        Some(_) => ai.cancel_settings(),
        None if !open => ai.cancel_settings(),
        None => {}
    }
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
        settings_body(ai, ui);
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
    let detect = std::cell::Cell::new(false);
    let mut copied_answer: Option<String> = None;
    let mut input_submitted = false;
    let ai = &mut app.ai;
    ai.load_key();
    ai.detect_poll();
    // While the settings are open, the head names the service saved before them: a pick takes
    // effect with Save (VietPDF QA L-07).
    let (provider, model) = match &ai.before {
        Some((provider, _, model)) => (provider.unwrap_or(DEFAULT_PROVIDER), model.as_str()),
        None => (ai.selected_provider(), ai.model.as_str()),
    };
    let model_name = if model.trim().is_empty() { provider.default_model() } else { model.trim() }.to_owned();
    let connected = ai.ready();
    let detecting = ai.detecting.is_some();
    let note = ai.tool_note.clone();
    let asking = ai.asking();
    let history = &ai.history;
    let has_history = !history.is_empty();
    let question = &mut ai.question;

    Stack::new()
        .fill()
        .gap(Gap::Tight)
        .header(|ui, _| {
            Stack::new().fill_width().gap(Gap::Tight).show(ui, |ui, _| {
                // The design's head: what the questions are about, the service in use, settings and Clear.
                Row::new().wrap(true).show(ui, |ui, _| {
                    let using = if model_name.is_empty() { provider.label().to_owned() } else { format!("{} · {model_name}", provider.label()) };
                    let about = about.as_ref().map(|name| crate::i18n::fmt(tl!("Asking about {name}"), &[("name", name)]));
                    Text::new(about.map_or(using.clone(), |about| format!("{about} · {using}"))).role(TypeRole::Caption).shade(Shade::Muted).elide(Elide::End).show(ui);
                    if IconButton::new(IconId::new("settings")).label(tl!("AI Assistant settings")).show(ui).clicked() {
                        settings.set(true);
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
                // The connection card: one tap to use an AI account, or which one answers.
                let (title, line) = if !connected {
                    (tl!("One-tap AI connection"), tl!("Use Codex, Claude Code or Gemini CLI signed in on this computer. No API key needed.").to_owned())
                } else if provider.is_cli() {
                    (tl!("AI connected"), crate::i18n::fmt(tl!("Answers come from your {tool} account on this computer."), &[("tool", provider.label())]))
                } else {
                    (tl!("AI connected"), crate::i18n::fmt(tl!("Answers come from {provider} with your API key."), &[("provider", provider.label())]))
                };
                card(ui, title, |ui, _| {
                    strong(title).show(ui);
                    Text::new(line.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                    Row::new().wrap(true).show(ui, |ui, _| {
                        let first = if connected && !provider.is_cli() {
                            None
                        } else if connected {
                            Some(tl!("Reconnect"))
                        } else {
                            Some(tl!("Set up automatically"))
                        };
                        if let Some(first) = first
                            && Button::new(first).id_salt("ai-chat-detect").variant(Variant::PRIMARY).loading(detecting).show(ui).response().clicked()
                        {
                            detect.set(true);
                        }
                        if Button::new(tl!("Other options")).id_salt("ai-chat-options").show(ui).response().clicked() {
                            settings.set(true);
                        }
                    });
                    match &note {
                        Some(Ok(note)) => Text::new(note.clone()).role(TypeRole::Caption).tone(Tone::Good).show(ui),
                        Some(Err(why)) => Text::new(why.clone()).role(TypeRole::Caption).tone(Tone::Warn).show(ui),
                        None => return,
                    };
                });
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
    if detect.get() {
        app.ai.detect_tool(&ctx);
    }
    if settings.get() {
        app.ai.open_settings(&ctx);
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
