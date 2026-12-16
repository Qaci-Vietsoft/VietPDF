//! Home tab: recommended tools, pinned tools, recent files and pinned folders (local only, never
//! another app's list), on the framework's start screen.

use std::cell::RefCell;

use craft::behavior::IconId;
use craft::behavior::{DisplayOrder, ItemSource, SizeHint};
use craft::keymap::CommandRef;
use craft::theme::TypeRole;
use craft::theme::variant::{Tone, Variant};
use craft::ui::buttons::Button;
use craft::ui::contract::Gap;
use craft::ui::contract::{ActivateOn, CollectionEvent, Pad, Props as _, Show as _, ShowCollection as _, ShowContainer as _};
use craft::ui::display::Text;
use craft::ui::layout_components::{Row, Stack};
use craft::ui::notices::Notice;
use craft::ui::runtime::env::Env;
use craft::ui::sections::{HeaderStrength, Section};
use craft::ui::shell::{RecentFile, StartAction, StartPlace, StartScreen};
use craft::ui::style::{DataColor, SurfaceKind};
use craft::ui::tile_grid::{CaptionPlace, GridZoom, Tile, TileGrid, TilePartEvent};
use pdfcraft_engine::catalog::{self, ToolGroup};

use crate::{PdfCraftApp, panels::human_size};

pub mod folders_ui;

/// VietPDF's Home tools (the VietSoft design's "VietPDF — Trang chủ"): the group, its name on Home and
/// one line on what it does.
const RECOMMENDED: [(&str, &str, &str); 8] = [
    ("edit", "Edit PDF", "Edit text, images, links"),
    ("fill_sign", "Fill & sign", "Sign by hand or with a certificate"),
    ("organize", "Organize pages", "Rotate, delete, reorder"),
    ("combine", "Combine files", "Merge several PDFs into one"),
    ("export", "Convert", "To Word, Excel, images"),
    ("scan", "Scan & OCR", "Recognize text in scanned images"),
    ("compress", "Compress PDF", "Make the file smaller"),
    ("protect", "Protect", "Password, remove sensitive content"),
];

/// The Home name and line of tool group `id`.
fn home_text(id: &str) -> Option<(&'static str, &'static str)> {
    RECOMMENDED.iter().find(|(g, _, _)| *g == id).map(|&(_, name, line)| (name, line))
}

/// What a section of the page asked for; the page runs it once the screen has been shown.
enum Asked {
    Select(&'static str),
    Open,
    New,
    Unpin(&'static str),
    PinTools,
}

/// Recommended actions use the compact cards, followed by the file picker.
fn recommended_grid(ui: &mut egui::Ui, groups: &[&'static ToolGroup], asked: &RefCell<Vec<Asked>>) {
    let out = TileGrid::<usize>::new(tl!("Recommended tools").to_string())
        .activate(ActivateOn::Click)
        .natural_height(true)
        .card()
        .caption(CaptionPlace::None)
        .aspect(2.0)
        .zoom(GridZoom::Fixed(1.05))
        .show_items(ui, &Tools(groups.len()), &mut |key, _| {
            if let Some(g) = groups.get(*key) {
                let (name, line) = home_text(g.id).unwrap_or((g.label, ""));
                let hue = DataColor::new(egui::Color32::from_rgb(g.hue[0], g.hue[1], g.hue[2]));
                Tile::new(tl!(name).to_string())
                    .icon(IconId::new(g.icon))
                    .hue(hue)
                    .accessible_name(tl!(g.label).to_string())
                    .detail(tl!(line).to_string())
                    .summary_action("")
            } else {
                Tile::new(tl!("Open file").to_string()).icon(IconId::new("folder_open")).summary_action("")
            }
        });
    for event in out.response.events {
        if let CollectionEvent::Activate(key) = event {
            if let Some(g) = groups.get(key) {
                asked.borrow_mut().push(Asked::Select(g.id));
            } else if key == groups.len() {
                asked.borrow_mut().push(Asked::Open);
            }
        }
    }
}

/// Tool tiles keyed by their position in the shown list.
struct Tools(usize);

impl DisplayOrder<usize> for Tools {
    fn len(&self) -> usize {
        self.0
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < self.0).then_some(*key)
    }
}

impl ItemSource<usize> for Tools {
    fn size_hint(&self, _at: usize) -> SizeHint {
        SizeHint::Aspect(1.0)
    }
}

/// The tile of tool group `g`; `unpinnable` adds the hover action that takes it off Home.
fn tool_tile(g: &'static ToolGroup, unpinnable: bool) -> Tile<'static> {
    let hue = DataColor::new(egui::Color32::from_rgb(g.hue[0], g.hue[1], g.hue[2]));
    let tile = Tile::new(tl!(g.label).to_string()).icon(IconId::new(g.icon)).hue(hue);
    if unpinnable { tile.action(IconId::new("close"), CommandRef::new("home.unpin_tool")) } else { tile }
}

/// A grid of the tools `groups`; a click selects a tool and, with `unpinnable`, the hover action unpins it.
///
/// The start page scrolls as a whole, so the grid takes the height of its rows and owns no scroll.
fn tool_grid(ui: &mut egui::Ui, name: &str, groups: &[&'static ToolGroup], unpinnable: bool, asked: &RefCell<Vec<Asked>>) {
    let out = TileGrid::<usize>::new(name.to_string()).activate(ActivateOn::Click).natural_height(true).show_items(
        ui,
        &Tools(groups.len()),
        &mut |key, _| tool_tile(groups[*key], unpinnable),
    );
    for event in out.response.events {
        match event {
            CollectionEvent::Activate(key) => {
                if let Some(g) = groups.get(key) {
                    asked.borrow_mut().push(Asked::Select(g.id));
                }
            }
            CollectionEvent::Item(key, TilePartEvent::Action(0)) => {
                if let Some(g) = groups.get(key) {
                    asked.borrow_mut().push(Asked::Unpin(g.id));
                }
            }
            _ => {}
        }
    }
}

/// Draw the Home page: the welcome text, tools, recent files and pinned folders.
/// The design's colours in the app's appearance (the framework's, not egui's visuals): the crimson, the drop
/// zone's pink, the cards' fill and their edge.
#[derive(Clone, Copy)]
struct Look {
    accent: egui::Color32,
    pink: egui::Color32,
    card: egui::Color32,
    border: egui::Color32,
}

impl Look {
    fn new(dark: bool) -> Self {
        let rgb = egui::Color32::from_rgb;
        if dark {
            Look { accent: rgb(0xe2, 0x57, 0x7b), pink: rgb(0x3a, 0x1c, 0x25), card: rgb(0x2e, 0x2e, 0x33), border: rgb(0x3c, 0x3c, 0x43) }
        } else {
            Look { accent: rgb(0xac, 0x25, 0x48), pink: rgb(0xfb, 0xea, 0xee), card: egui::Color32::WHITE, border: rgb(0xda, 0xda, 0xde) }
        }
    }
}

/// VietPDF's drop zone (the VietSoft design): pink with a dashed crimson edge, New PDF and Open file at its end.
fn vietpdf_drop_zone(ui: &mut egui::Ui, look: Look, asked: &RefCell<Vec<Asked>>) {
    let frame = egui::Frame::new().fill(look.pink).corner_radius(12.0).inner_margin(egui::Margin::symmetric(24, 22)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let _ = craft::ui::display::Icon::new(IconId::new("file-input").into()).show(ui);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                let _ = Text::new(tl!("Drop a PDF here").to_string()).role(TypeRole::Heading).show(ui);
                let _ = Text::new(tl!("or open one from this computer, or make a new PDF from images and text").to_string()).show(ui);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if Button::new(tl!("Open file").to_string())
                    .id_salt("home-open-file")
                    .variant(Variant::PRIMARY)
                    .icon(IconId::new("folder_open"))
                    .show(ui)
                    .clicks
                    > 0
                {
                    asked.borrow_mut().push(Asked::Open);
                }
                if Button::new(tl!("New PDF").to_string()).id_salt("home-new-pdf").icon(IconId::new("plus")).show(ui).clicks > 0 {
                    asked.borrow_mut().push(Asked::New);
                }
            });
        });
    });
    let r = frame.response.rect.shrink(0.5);
    let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    ui.painter().extend(egui::Shape::dashed_line(&corners, egui::Stroke::new(1.2, look.accent), 6.0, 4.0));
}

/// VietPDF's tool cards (the VietSoft design): four to a row, each with its icon, name and one line.
fn vietpdf_tools(ui: &mut egui::Ui, look: Look, groups: &[&'static ToolGroup], asked: &RefCell<Vec<Asked>>) {
    let gap = 12.0;
    let height = 68.0;
    for row in groups.chunks(4) {
        let (row_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
        let width = (row_rect.width() - 3.0 * gap) / 4.0;
        for (i, g) in row.iter().enumerate() {
            let (name, line) = home_text(g.id).unwrap_or((g.label, ""));
            let name = tl!(name);
            let rect = egui::Rect::from_min_size(row_rect.min + egui::vec2(i as f32 * (width + gap), 0.0), egui::vec2(width, height));
            let response = ui.interact(rect, ui.id().with(("vietpdf-tool", g.id)), egui::Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
            let edge = if response.hovered() { look.accent } else { look.border };
            ui.painter().rect(rect, 10.0, look.card, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(14.0, 12.0))), |ui| {
                ui.horizontal(|ui| {
                    let _ = craft::ui::display::Icon::new(IconId::new(g.icon).into()).show(ui);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        let _ = Text::new(name.to_string()).role(TypeRole::Label).show(ui);
                        let _ = Text::new(tl!(line).to_string()).role(TypeRole::Caption).show(ui);
                    });
                });
            });
            if response.clicked() {
                asked.borrow_mut().push(Asked::Select(g.id));
            }
        }
        ui.add_space(gap);
    }
}

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    app.refresh_pinned(ui.input(|i| i.time));

    let files: Vec<RecentFile> = app
        .recent
        .iter()
        .map(|r| {
            let pages = crate::i18n::trn(crate::i18n::current(), r.pages as u64, "{n} page", "{n} pages");
            RecentFile::new(r.path.as_str(), r.name.as_str()).note(format!("{pages} · {}", human_size(r.size)))
        })
        .collect();
    #[cfg(not(target_arch = "wasm32"))]
    let pinned_folders = app.pinned_folders(&Env::of(ui));

    let pinned_tools: Vec<&'static ToolGroup> = app.pinned_tools.iter().filter_map(|id| catalog::group(id)).collect();
    let recommended: Vec<&'static ToolGroup> =
        RECOMMENDED.iter().map(|(id, _, _)| *id).filter(|id| !app.is_tool_pinned(id)).filter_map(catalog::group).collect();
    let asked = RefCell::new(Vec::new());
    let vietpdf = app.vietpdf_layout;
    let look = Look::new(app.appears_dark(ui.ctx()));

    // PLAN: assumed fields `recent_view: RecentView` and `recent_sort: RecentSort` on PdfCraftApp (pdf-hub-w1).
    let (mut view, mut sort) = (app.recent_view, app.recent_sort);
    let mut screen = StartScreen::new(craft::ui::contract::Bind::bound(&mut view), craft::ui::contract::Bind::bound(&mut sort), &files)
        .max_recent(app.recent_limit)
        // Production's start screen: heading-strength section titles (Clear recent beside Recent) and the pinned
        // folders above the recent files.
        .heading_sections()
        .pinned_first()
        .offers_new(false)
        // Open is in the title bar, as in production.
        .offers_open(false)
        .pinned_title(tl!("Folders").to_string())
        .drop_hint(tl!("Files you open in PdfCraft appear here. Drop a PDF anywhere to open it.").to_string())
        .section(StartPlace::BeforeRecent, |ui, _| {
            let _ = Text::new(tl!("What would you like to do with a PDF today?").to_string()).role(TypeRole::Display).show(ui);
            let _ = Text::new(
                tl!("Everything runs on this computer. VietPDF needs no account and sends your files nowhere unless you ask the AI assistant.")
                    .to_string(),
            )
            .show(ui);
            let _ = Notice::new(Tone::Good, tl!("Offline · private").to_string()).show(ui);
            if vietpdf {
                vietpdf_drop_zone(ui, look, &asked);
                let _ = Text::new(tl!("Tools").to_string()).role(TypeRole::Heading).show(ui);
                vietpdf_tools(ui, look, &recommended, &asked);
            } else {
                // The drop zone: a PDF dropped anywhere opens; these two start without one.
                Stack::new().label(tl!("Drop a PDF here")).fill_width().surface(SurfaceKind::Raised).pad(Pad::Regular).show(ui, |ui, _| {
                    let _ = Text::new(tl!("Drop a PDF here").to_string()).role(TypeRole::Heading).show(ui);
                    let _ = Text::new(tl!("or open one from this computer, or make a new PDF from images and text").to_string()).show(ui);
                    Row::new().show(ui, |ui, _| {
                        if Button::new(tl!("New PDF").to_string()).id_salt("home-new-pdf").icon(IconId::new("plus")).show(ui).clicks > 0 {
                            asked.borrow_mut().push(Asked::New);
                        }
                        if Button::new(tl!("Open file").to_string())
                            .id_salt("home-open-file")
                            .variant(Variant::PRIMARY)
                            .icon(IconId::new("folder_open"))
                            .show(ui)
                            .clicks
                            > 0
                        {
                            asked.borrow_mut().push(Asked::Open);
                        }
                    });
                });
                Stack::new().label(tl!("Recommended tools")).fill_width().show(ui, |ui, _| {
                    let _ = Text::new(tl!("Tools").to_string()).role(TypeRole::Heading).show(ui);
                    recommended_grid(ui, &recommended, &asked);
                });
            }
            // The heading is the page's, with "Pin a tool…" at its end, as the framework's own sections show theirs.
            let _ = Section::fixed(tl!("Pinned Tools").to_string())
                .strength(HeaderStrength::Heading)
                .quiet_header()
                .header_gap(Gap::Section)
                .controls(|ui, _| {
                    if Button::new(tl!("Pin a tool…").to_string())
                        .id_salt("pin-a-tool")
                        .variant(Variant::GHOST)
                        .icon(IconId::new("pin"))
                        .show(ui)
                        .clicks
                        > 0
                    {
                        asked.borrow_mut().push(Asked::PinTools);
                    }
                })
                .show(ui, |ui, _| {
                    if pinned_tools.is_empty() {
                        let _ = Notice::new(Tone::Neutral, tl!("Pin your favorite tools here for quick access.").to_string()).show(ui);
                    } else {
                        tool_grid(ui, tl!("Pinned Tools"), &pinned_tools, true, &asked);
                    }
                });
        })
        ;
    #[cfg(not(target_arch = "wasm32"))]
    {
        screen = screen.pinned(&pinned_folders);
    }
    let actions = screen.show(ui).actions;
    app.recent_view = view;
    app.recent_sort = sort;

    for action in actions {
        match action {
            StartAction::Open => app.open_dialog(),
            StartAction::OpenRecent(path) | StartAction::OpenPinnedFile(path) => app.open_recent(&path.to_string_lossy()),
            StartAction::RemoveRecent(path) => {
                let path = path.to_string_lossy();
                app.recent.retain(|r| r.path != path);
            }
            StartAction::ClearRecent => {
                app.execute(ui.ctx(), "file.clear_recent");
            }
            #[cfg(not(target_arch = "wasm32"))]
            StartAction::RevealRecent(path) | StartAction::OpenPinned(path) => crate::menus::tab_context::reveal_on_jobs(app, path),
            StartAction::PinFolder => app.pin_folder_dialog(),
            StartAction::UnpinFolder(path) => app.unpin_folder(&path.to_string_lossy()),
            StartAction::FoldPinned(path) => app.pinned.toggle_collapsed(&path.to_string_lossy()),
            StartAction::ExpandPinned(path) => app.pinned.toggle_expanded(&path.to_string_lossy()),
            _ => {}
        }
    }
    for ask in asked.into_inner() {
        match ask {
            Asked::Select(id) => app.select_tool(ui.ctx(), id),
            Asked::Open => app.open_dialog(),
            Asked::New => {
                app.execute(ui.ctx(), "create.file");
            }
            Asked::Unpin(id) => app.unpin_tool(id),
            // PLAN: assumed `PdfCraftApp::open_pin_tools(&mut self)` (pdf-dialogs-w9).
            Asked::PinTools => app.open_pin_tools(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_pinned_recommended_tools_appear_once() {
        use egui_kittest::kittest::Queryable;
        let label = catalog::group("edit").map_or("", |g| g.label);
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1500.0, 1200.0)).build_eframe(|cc| {
            crate::PdfCraftApp::install_runtime(&cc.egui_ctx);
            {
                let info = craft::host::AppInfo { id: "pdfcraft", name: "PdfCraft", version: "0" };
                let jobs = std::sync::Arc::new(craft::host::ManualJobs::new());
                let host = craft::host::Host::builder(info).jobs(jobs).build();
                let mut app = PdfCraftApp::for_unit_tests_on(std::sync::Arc::new(host));
                app.set_option(&egui::Context::default(), "language", "en").ok();
                app.pinned_tools = vec!["edit".into()];
                app
            }
        });
        h.run_steps(4);
        // The tiles of Home's two tool grids; the All tools panel beside Home lists the tool too.
        let tiles: usize = [tl!("Recommended tools"), tl!("Pinned Tools")]
            .into_iter()
            .filter_map(|grid| h.query_by_role_and_label(egui::accesskit::Role::ListBox, grid))
            .map(|grid| grid.query_all_by_role_and_label(egui::accesskit::Role::ListItem, tl!(label)).count())
            .sum();
        assert_eq!(tiles, 1, "one tile for the tool");
    }
}
