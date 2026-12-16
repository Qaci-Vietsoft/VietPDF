//! The AI assistant (VietPDF, add-ai-plugin, WBS 4.14): a question about the open document,
//! answered by Claude, OpenAI or Gemini with the user's own API key ([`pdfcraft_ai`]). The
//! answer cites pages as `[Trang N]`; each is a button that goes to that page.
//!
//! The key is kept in memory for this session only, never in the settings file. Nothing is sent
//! until Ask is pressed, and then only the question and at most five pages' text.

use std::sync::mpsc;

use craft::ui::buttons::Button;
use craft::ui::choice::{Radio, RadioGroup};
use craft::ui::contract::{Bind, Outcome as _, Props as _, Show as _, ShowContainer as _};
use craft::ui::dialog::Dialog;
use craft::ui::display::{Shade, Text};
use craft::ui::form::Field;
use craft::behavior::IconId;
use craft::theme::TypeRole;
use craft::theme::variant::Tone;
use craft::ui::contract::Pad;
use craft::ui::layout_components::{Row, Stack};
use craft::ui::notices::Notice;
use craft::ui::style::SurfaceKind;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::text::{SelectableText, TextField};
use pdfcraft_ai::{Answer, Config, Provider};
use pdfcraft_engine::DocId;

use crate::PdfCraftApp;

/// The assistant's state, kept while the app runs so the key and the last answer survive closing
/// the window.
#[derive(Default)]
pub struct AiAssistant {
    pub open: bool,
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
}

impl AiAssistant {
    pub fn asking(&self) -> bool {
        self.pending.is_some()
    }

    fn config(&self) -> Config {
        Config {
            provider: self.provider.unwrap_or(Provider::VietSoft),
            api_key: self.api_key.trim().to_owned(),
            model: self.model.clone(),
            base_url: self.base_url.clone(),
        }
    }
}

/// Opens the assistant.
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
                let question = self.ai.asked.take().unwrap_or_default();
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

/// Shows the assistant when it is open.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    app.ai_poll();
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
        let service = tl!("AI service").to_string();
        Field::new(service.clone()).show(ui, |ui, _| {
            let mut provider = ai.provider.unwrap_or(Provider::VietSoft);
            RadioGroup::new(service.clone(), Bind::bound(&mut provider)).show(ui, |ui, _| {
                // Side by side, as the design lays the services out.
                Row::new().show(ui, |ui, _| {
                    for p in Provider::ALL {
                        Radio::new(p).label(p.label().to_string()).show(ui);
                    }
                });
            });
            ai.provider = Some(provider);
        });
        let provider = ai.provider.unwrap_or(Provider::VietSoft);
        if provider.needs_key() {
            Row::new().show(ui, |ui, _| {
                TextField::new(tl!("API key"), Bind::bound(&mut ai.api_key)).masked().placeholder(tl!("Paste your own key")).show(ui);
                TextField::new(tl!("Model"), Bind::bound(&mut ai.model)).placeholder(provider.default_model()).show(ui);
            });
            Text::new(tl!(
                "Your key stays on this computer for this session only. Asking sends the question and at most 5 pages of this document to the service you chose."
            ))
            .shade(Shade::Muted)
            .show(ui);
        } else {
            Text::new(tl!(
                "No key needed: VietSoft AI uses your VietSoft account when VietLauncher opens VietPDF. Asking sends the question and at most 5 pages of this document to the AI your account chose (VietSoft's server or this computer)."
            ))
            .shade(Shade::Muted)
            .show(ui);
        }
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
                    SelectableText::new(tl!("Answer"), &answer.text).multiline().show(ui);
                    if !answer.cited.is_empty() {
                        Row::new().show(ui, |ui, _| {
                            for &page in &answer.cited {
                                if Button::new(format!("{} {page}", tl!("Page"))).icon(IconId::new("file")).show(ui).response().clicked() {
                                    go_to = Some((id, page));
                                }
                            }
                        });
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
    let (mut ask, mut settings, mut go_to, mut suggestion) = (false, false, None, None);
    let ai = &mut app.ai;
    if let Some(name) = &about {
        Text::new(crate::i18n::fmt(tl!("Asking about {name}"), &[("name", name)])).shade(Shade::Muted).show(ui);
    }
    let room = (ui.available_height() - 170.0).max(120.0);
    egui::ScrollArea::vertical().id_salt("vietpdf-ai-chat").max_height(room).stick_to_bottom(true).show(ui, |ui| {
        for (at, (question, answer)) in ai.history.iter().enumerate() {
            let _ = Notice::new(Tone::Accent, question.clone()).show(ui);
            match answer {
                Ok(answer) => {
                    SelectableText::new(tl!("Answer"), &answer.text).multiline().show(ui);
                    if !answer.cited.is_empty() {
                        Row::new().show(ui, |ui, _| {
                            for &page in &answer.cited {
                                let label = format!("{} {page}", tl!("Page"));
                                if Button::new(label).id_salt(("ai-chat-page", at, page)).icon(IconId::new("file")).show(ui).response().clicked() {
                                    go_to = Some(page);
                                }
                            }
                        });
                    }
                }
                Err(message) => {
                    let _ = Notice::new(Tone::Bad, message.clone()).show(ui);
                }
            }
        }
        if ai.asking() {
            Text::new(tl!("Asking…")).shade(Shade::Muted).show(ui);
        }
        if !ai.history.is_empty() {
            let _ = Notice::new(Tone::Warn, tl!("Generated by AI. Check it against the pages cited.").to_string()).show(ui);
        }
    });
    Row::new().show(ui, |ui, _| {
        for (label, question) in SUGGESTIONS {
            if Button::new(tl!(label)).id_salt(("ai-suggestion", label)).show(ui).response().clicked() {
                suggestion = Some(tl!(question).to_string());
            }
        }
    });
    let input = TextField::new(tl!("Question"), Bind::bound(&mut ai.question)).lines(2).submits().placeholder(tl!("Ask about this document…")).show(ui);
    Row::new().show(ui, |ui, _| {
        if Button::new(tl!("Ask")).id_salt("ai-chat-ask").variant(craft::theme::variant::Variant::PRIMARY).show(ui).response().clicked() {
            ask = true;
        }
        let provider = ai.provider.unwrap_or(Provider::VietSoft);
        Text::new(provider.label()).shade(Shade::Muted).show(ui);
        if Button::new(tl!("Change")).id_salt("ai-chat-change").variant(craft::theme::variant::Variant::GHOST).show(ui).response().clicked() {
            settings = true;
        }
    });
    let ctx = ui.ctx().clone();
    if let Some(question) = suggestion {
        app.ai.question = question;
        ask = true;
    }
    if ask || input.submitted {
        app.ai_ask(&ctx);
    }
    if settings {
        app.ai.open = true;
    }
    if let (Some(page), Some((_, id))) = (go_to, app.active_ids()) {
        app.ai_go_to(id, page);
    }
}
