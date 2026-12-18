//! VietPDF's window layout, from the VietSoft design ("V-Launcher — layout desktop - VietPDF"): a
//! navigation rail at the start (Home, Tools, Files, Ask AI; Help and Settings at the foot), a
//! ribbon of the document's tasks with Save, the command search in the title bar and the page
//! controls in a bar under the page. On only in the desktop app (`PdfCraftApp::vietpdf_layout`),
//! so the framework's own layout stays what its tests describe.

use std::borrow::Cow;

use craft::behavior::{DisplayOrder, IconId, ItemSource, SelectionChange};
use craft::theme::variant::Variant;
use craft::ui::bars::{Bar, BarKind};
use craft::ui::buttons::{Button, IconButton};
use craft::ui::contract::{CollectionEvent, Props as _, Show as _, ShowCollection as _, ShowContainer as _};
use craft::ui::tabs::{Tab, TabKind, TabStrip};

use crate::PdfCraftApp;

/// Width of the navigation rail.
pub(crate) const RAIL_WIDTH: f32 = 76.0;

/// The ribbon's tasks: the label and the tool group each opens (`None`: the page alone).
const RIBBON: [(&str, Option<&str>); 6] = [
    ("View", None),
    ("Annotate", Some("comment")),
    ("Edit", Some("edit")),
    ("Pages", Some("organize")),
    ("Form", Some("form")),
    ("Sign", Some("fill_sign")),
];

/// One item of the rail: its icon over its name, both clickable. Returns whether it was clicked.
fn rail_item(ui: &mut egui::Ui, icon: &'static str, label: &'static str, selected: bool, dark: bool) -> bool {
    // The design's crimson for the chosen item, grey for the others, in the app's appearance.
    let rgb = egui::Color32::from_rgb;
    let (accent, muted) = if dark { (rgb(0xe2, 0x57, 0x7b), rgb(0xae, 0xae, 0xb6)) } else { (rgb(0xac, 0x25, 0x48), rgb(0x5e, 0x5e, 0x66)) };
    ui.push_id(("vietpdf-rail", icon), |ui| {
        ui.vertical_centered(|ui| {
            let button = IconButton::new(IconId::new(icon)).label(label).selected(selected).show(ui).clicked();
            let text = egui::RichText::new(label).size(12.0).color(if selected { accent } else { muted });
            // The name is clicked by where the pointer is, not as a widget of its own: a pass that lays the
            // rail out twice (a dialog changing size) would give a clickable label a second id and flash
            // egui's red id-clash warning over the rail.
            let name = ui.add(egui::Label::new(text).selectable(false));
            let clicked = name.contains_pointer() && ui.input(|i| i.pointer.primary_clicked());
            if name.contains_pointer() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.add_space(6.0);
            button || clicked
        })
        .inner
    })
    .inner
}

/// The navigation rail.
pub(super) fn nav_rail(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let home = app.active.is_none() && !app.combine_showing();
    let dark = app.appears_dark(ui.ctx());
    let tools = app.left_open();
    ui.add_space(8.0);
    if rail_item(ui, "home", tl!("Home"), home, dark) {
        app.active = None;
        app.combine_tab.focused = false;
    }
    if rail_item(ui, "layout_grid", tl!("Tools"), tools, dark) {
        app.all_tools_full = false;
        app.set_left_open(!tools);
    }
    if rail_item(ui, "folder", tl!("Files"), false, dark) {
        app.open_dialog();
    }
    let ai_open = app.ai.open || app.right() == Some(crate::RightPanel::Ai);
    if rail_item(ui, "sparkles", tl!("Ask AI"), ai_open, dark) {
        if app.right() == Some(crate::RightPanel::Ai) {
            app.choose_right_panel(None);
        } else {
            // The chat beside an open document; the dialog on Home, or when a layout saved before the
            // chat existed has no room for it.
            let chat = app.active_ids().is_some() && crate::side_panels::try_show_panel(app, crate::side_panels::PanelId::Ai);
            if !chat {
                crate::workflows::ai_assistant::open(app);
            }
        }
    }
    // Help and Settings at the foot of the rail.
    let foot = 2.0 * 66.0 + 8.0;
    let spare = ui.available_height() - foot;
    if spare > 0.0 {
        ui.add_space(spare);
    }
    if rail_item(ui, "circle-help", tl!("Help"), false, dark) {
        app.execute(ui.ctx(), "help.shortcuts");
    }
    if rail_item(ui, "settings", tl!("Settings"), false, dark) {
        app.open_preferences();
    }
    // The rail is always there, so the command palette (Ctrl+K) is drawn from here.
    super::mode_bar::palette(app, ui);
}

/// The ribbon's tabs, keyed by position.
struct RibbonTabs;

impl DisplayOrder<usize> for RibbonTabs {
    fn len(&self) -> usize {
        RIBBON.len()
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < RIBBON.len()).then_some(*key)
    }

    fn text(&self, at: usize) -> Option<Cow<'_, str>> {
        RIBBON.get(at).map(|(label, _)| Cow::Borrowed(tl!(*label)))
    }
}

impl ItemSource<usize> for RibbonTabs {}

/// The ribbon over an open document: the panel toggle and the tasks, then Print and Save.
pub(super) fn ribbon(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let mut chosen = None;
    let mut toggle_panel = false;
    let panel_open = app.left_open();
    let shown = app.ribbon_tab.min(RIBBON.len() - 1);
    Bar::new(tl!("Ribbon"), BarKind::Tool)
        .trailing(|ui, _| {
            IconButton::command(IconId::new("printer"), "print.dialog").show(ui);
            Button::command("file.save").label(tl!("Save")).variant(Variant::PRIMARY).icon(IconId::new("save")).show(ui);
        })
        .show(ui, |ui, _| {
            if IconButton::new(IconId::new("panel-left")).label(tl!("Show or hide the side panel")).selected(panel_open).show(ui).clicked() {
                toggle_panel = true;
            }
            let out = TabStrip::new(tl!("Document tasks"))
                .kind(TabKind::Text)
                .natural_height(true)
                .shown(shown)
                .show_items(ui, &RibbonTabs, &mut |key, _| Tab::new(tl!(RIBBON[*key % RIBBON.len()].0)).text_role(craft::theme::TypeRole::Label));
            for event in out.response.events {
                if let CollectionEvent::Selection(SelectionChange::Set(keys)) = event
                    && let Some(&at) = keys.last()
                {
                    chosen = Some(at);
                }
            }
        });
    if toggle_panel {
        app.set_left_open(!panel_open);
    }
    if let Some(at) = chosen.filter(|at| *at < RIBBON.len()) {
        app.ribbon_tab = at;
        match RIBBON[at].1 {
            Some(group) => app.select_tool(ui.ctx(), group),
            None => app.set_left_open(false),
        }
    }
}

/// VietPDF's page bar: the page and zoom controls, centred under the page (the dock's rail leaves them out).
pub(super) fn page_bar(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center).with_main_justify(false), |ui| {
        let width = ui.available_width();
        // Centred: the controls take about 420 points.
        ui.add_space(((width - 420.0) / 2.0).max(0.0));
        super::view_rail::show_top(app, ui);
    });
}
