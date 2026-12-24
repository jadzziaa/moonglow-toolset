//! Native file drops. The file list determines what can be dropped.
//! Only the receiving viewport's visible panes determine where it goes.

use std::collections::HashMap;
use std::path::PathBuf;

use egui::{Context, LayerId, Rect, Ui, ViewportId};
use mg_core::ResType;
use mg_uikit::Controls as _;

use super::{Dropped, dropped_to, named};
use crate::{Action, Moonglow, Tab, hak_view, widgets};

#[derive(Default)]
pub(crate) struct State {
    panes: Vec<Pane>,
    drags: HashMap<ViewportId, Drag>,
    choice: Option<Choice>,
}

struct Pane {
    id: u32,
    layer: LayerId,
    rect: Rect,
}

impl State {
    /// A detached window can go away without another pass to consume a
    /// pending question. Its files must never reach the restored editor.
    pub(crate) fn retain_hosts(&mut self, live: impl Fn(ViewportId) -> bool) {
        let present = |id| id == ViewportId::ROOT || live(id);
        self.drags.retain(|&id, _| present(id));
        self.choice.take_if(|c| !present(c.host));
    }

    pub(crate) fn pane(&mut self, ui: &Ui, id: u32) {
        if self.choice.is_none()
            && ui.input(|i| i.raw.hovered_files.is_empty() && i.raw.dropped_files.is_empty())
        {
            return;
        }
        let rect = ui.max_rect().intersect(ui.clip_rect());
        if rect.is_positive() && ui.is_visible() {
            self.panes.push(Pane { id, layer: ui.layer_id(), rect });
        }
    }
}

/// Cache the file checks (a folder can require a directory scan), never
/// the result of the hit test. The previous hak can only veto a stale drop.
struct Drag {
    paths: Vec<PathBuf>,
    open: bool,
    usual: Dropped,
    loose: bool,
    last: Option<u32>,
}

impl Drag {
    fn new(paths: Vec<PathBuf>, open: bool) -> Self {
        let usual = dropped_to(&paths, open);
        let loose = paths.iter().all(|p| {
            let t = p.extension().and_then(|e| e.to_str()).and_then(ResType::from_extension);
            !matches!(
                t,
                Some(ResType::MOD | ResType::NWM | ResType::HAK | ResType::ERF | ResType::SAV)
            ) && !p.is_dir()
        });
        Self { paths, open, usual, loose, last: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Destination {
    Hak(u32),
    Module(u64),
}

struct Choice {
    host: ViewportId,
    description: String,
    paths: Vec<PathBuf>,
    options: Vec<Destination>,
    selected: Option<Destination>,
}

fn module_name(app: &Moonglow) -> String {
    app.module_path()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "the module".into())
}

fn hak_name(app: &Moonglow, id: u32) -> String {
    let doc = app.haks.iter().find(|h| h.id == id).expect("visible hak");
    let title = doc.title();
    let name = title.trim_end_matches(" *");
    if app.haks.iter().any(|h| h.id != id && h.title().trim_end_matches(" *") == name) {
        doc.hak.path.as_ref().map_or_else(|| format!("{name} {id}"), |p| p.display().to_string())
    } else {
        name.to_owned()
    }
}

fn accept(app: &mut Moonglow, destination: Destination, files: Vec<PathBuf>) {
    match destination {
        Destination::Hak(id) => {
            if let Some(i) = app.haks.iter().position(|h| h.id == id) {
                app.undo_worked = Some(Tab::Hak(id));
                hak_view::add(app, i, files);
            }
        }
        Destination::Module(id) => {
            if app.ws.as_ref().is_some_and(|ws| ws.identity() == id) {
                app.import_files(files);
            }
        }
    }
}

fn choose(app: &mut Moonglow, ctx: &Context, mut choice: Choice) -> ViewportId {
    let host = choice.host;
    let shown = widgets::modal(ctx, "Add Dropped Files").show_foot(ctx, |ui| {
        widgets::fit_min_width(ui, 360.);
        widgets::fit_width(ui, 360.);
        ui.label(&choice.description);
        for &to in &choice.options {
            let label = match to {
                Destination::Module(_) => format!("Import into {}", module_name(app)),
                Destination::Hak(id) => format!("Add to {}", hak_name(app, id)),
            };
            ui.radio_choice(&mut choice.selected, Some(to), label);
        }
        ((), widgets::Foot::new().main("Continue", choice.selected.is_some()).cancel())
    });
    match shown {
        Some(answer) if answer.pressed.cancelled() => {}
        Some(answer) if answer.pressed.main() => {
            if let Some(to) = choice.selected {
                accept(app, to, choice.paths);
                if matches!(to, Destination::Module(_)) {
                    return ViewportId::ROOT;
                }
            }
        }
        _ => app.drops.choice = Some(choice),
    }
    host
}

/// Called after each dock. Return the window that owns the next question,
/// even when the file manager still has keyboard focus.
pub(crate) fn ui(app: &mut Moonglow, ctx: &Context, blocked: bool) -> Option<ViewportId> {
    let host = ctx.viewport_id();
    let mut panes = std::mem::take(&mut app.drops.panes);
    let previous = app.drops.drags.remove(&host);
    let incoming = ctx.input(|i| {
        if !i.raw.dropped_files.is_empty() {
            let files: Vec<_> = i
                .raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect();
            return (!files.is_empty()).then_some((files, true));
        }
        // Some systems give the paths only at the drop.
        (!i.raw.hovered_files.is_empty())
            .then(|| (i.raw.hovered_files.iter().filter_map(|f| f.path.clone()).collect(), false))
    });
    if incoming.is_none() && app.drops.choice.is_none() {
        return None;
    }
    let blocked = blocked
        || app.busy()
        || ctx.input(|i| i.viewport().close_requested() || i.viewport().minimized == Some(true))
        || app.actions.iter().any(|a| {
            crate::desktop::project_action(a)
                || matches!(
                    a,
                    Action::CloseTab(_) | Action::CloseTabs(_) | Action::MinimizeWindow(_, true)
                )
        })
        || !app.side_closing.is_empty()
        || app.confirm_discard.is_some();
    panes.retain(|p| app.haks.iter().any(|h| h.id == p.id));
    if let Some(choice) = app.drops.choice.take_if(|c| c.host == host) {
        if !blocked
            && choice.options.iter().all(|to| match *to {
                Destination::Hak(id) => panes.iter().any(|p| p.id == id),
                Destination::Module(id) => app.ws.as_ref().is_some_and(|ws| ws.identity() == id),
            })
        {
            return Some(choose(app, ctx, choice));
        }
        return None;
    }
    let (paths, dropping) = incoming?;
    if blocked
        || app.drops.choice.is_some()
        || widgets::dialog_open(ctx)
        || widgets::dialog_drawn(ctx)
        || ctx.memory(|m| m.top_modal_layer().is_some())
        || egui::Popup::is_any_open(ctx)
        || app.haks.iter().any(|h| h.adding.is_some())
        || app.import.is_some()
    {
        if dropping {
            app.log.warn("Finish the current operation before you drop files.");
        }
        return None;
    }
    let open = app.ws.is_some();
    let prior = previous.filter(|d| d.paths == paths);
    let last = prior.as_ref().and_then(|d| d.last);
    let mut drag =
        prior.filter(|d| !dropping && d.open == open).unwrap_or_else(|| Drag::new(paths, open));
    let id = egui::Id::unique(("moonglow.file-drop", ctx.viewport_id()));
    let at = ctx.data(|d| d.get_temp::<egui::Pos2>(id)).filter(|p| p.is_finite());
    let target = at.and_then(|pos| {
        let layer = ctx.layer_id_at(pos)?;
        // A visible editor owns its label too. Use only the part of the
        // active tab still in sight when the tab bar scrolls.
        panes.iter().find(|p| {
            p.layer == layer
                && (p.rect.contains(pos)
                    || app
                        .tab_rects
                        .get(&Tab::Hak(p.id))
                        .is_some_and(|(_, shown)| shown.contains(pos)))
        })
    });
    let said = if drag.loose && last.is_some_and(|id| !panes.iter().any(|p| p.id == id)) {
        // Closing or hiding the editor during a drag must not send its
        // files to the module or to a window newly exposed beneath it.
        if dropping {
            app.log.warn("The hak editor is no longer visible. Drop the files again.");
            return None;
        }
        drag.last = last;
        "The hak editor is no longer visible. Drag the files again.".into()
    } else if drag.loose
        && let Some(pane) = target
    {
        if dropping {
            accept(app, Destination::Hak(pane.id), drag.paths);
            ctx.request_repaint();
            return Some(host);
        }
        drag.last = Some(pane.id);
        format!("Drop to add files to {}", hak_name(app, pane.id))
    } else if drag.loose && at.is_none() && !panes.is_empty() {
        if dropping {
            let mut options: Vec<_> = panes.iter().map(|p| Destination::Hak(p.id)).collect();
            if let Some(ws) = &app.ws {
                options.push(Destination::Module(ws.identity()));
            }
            let description = format!("Choose a destination for {}.", named(&drag.paths));
            let choice = Choice { host, description, paths: drag.paths, options, selected: None };
            return Some(choose(app, ctx, choice));
        }
        "Drop to choose a destination".into()
    } else {
        if dropping {
            app.take_dropped(drag.paths);
            ctx.request_repaint_of(ViewportId::ROOT);
            return Some(ViewportId::ROOT);
        }
        drag.last = None;
        match &drag.usual {
            Dropped::Module(p) => {
                format!("Drop to open the module {}", named(std::slice::from_ref(p)))
            }
            Dropped::Hak(p) => {
                format!("Drop to open {} in the hak editor", named(std::slice::from_ref(p)))
            }
            Dropped::Archive(p) => format!(
                "Drop to import {}'s resources into {}",
                named(std::slice::from_ref(p)),
                module_name(app)
            ),
            Dropped::Files => format!(
                "Drop to import into {} (the import window lists them first)",
                module_name(app)
            ),
            Dropped::NoModule => "Open a module first: dropped files are imported into it".into(),
        }
    };
    app.drops.drags.insert(host, drag);
    hint(ctx, said);
    None
}

fn hint(ctx: &egui::Context, said: String) {
    let painter =
        ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("drop-files")));
    let room = ctx.content_rect();
    let visuals = ctx.global_style().visuals.clone();
    painter.rect_filled(room, 0.0, mg_uikit::tokens(ctx).overlay);
    let font = egui::FontId::proportional(20.0);
    let text =
        painter.layout(said, font, visuals.strong_text_color(), (room.width() - 64.).max(1.));
    let plate = egui::Rect::from_center_size(room.center(), text.size() + egui::vec2(48.0, 32.0));
    painter.rect_filled(plate, 8.0, visuals.window_fill);
    let line = egui::Stroke::new(1.0, mg_uikit::tokens(ctx).accent);
    painter.rect_stroke(plate, 8.0, line, egui::StrokeKind::Inside);
    painter.galley(plate.center() - text.size() / 2.0, text, visuals.strong_text_color());
}
