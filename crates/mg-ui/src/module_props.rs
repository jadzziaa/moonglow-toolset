//! Module Properties (module.ifo), with Aurora's tabs: Basic, Events,
//! Advanced, Description and Custom Content. Every change is one undoable
//! command.

use egui::Ui;
use mg_core::ResRef;
use mg_edit::{Command, Edit, GffPath};
use mg_gff::{Struct, Value};
use mg_resman::{GameInstall, ResKey};
use mg_schema::{ExoString, Field, GffValue, StructExt, ifo};
use mg_uikit::Controls as _;
use mg_uikit::scrolling::NestedScroll as _;

use crate::blueprint::Form;
use crate::{Action, Moonglow};

pub(crate) fn info_key() -> ResKey {
    mg_module::Module::info_key()
}

/// A command setting one module-info field.
fn set<T: GffValue>(label: &str, f: &Field<T>, v: T) -> Action {
    Action::Apply(Command::new(
        label,
        vec![Edit::SetField {
            key: info_key(),
            path: GffPath::root(),
            label: f.label.to_string(),
            value: Some(v.into_value()),
        }],
    ))
}

/// The width under which the hak list's commands take two rows.
const HAK_CONTROLS_ROW: f32 = 600.0;

/// The dialog's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Basic,
    Events,
    Advanced,
    Variables,
    /// The project's described variables as fields (`variables.toml`'s
    /// `form = true`): listed only where one goes on the module.
    ProjectVariables,
    Description,
    CustomContent,
}

/// The dialog's tabs and their names.
pub(crate) const PAGES: [(Page, &str); 6] = [
    (Page::Basic, "Basic"),
    (Page::Events, "Events"),
    (Page::Advanced, "Advanced"),
    (Page::Variables, "Variables"),
    (Page::Description, "Description"),
    (Page::CustomContent, "Custom Content"),
];

/// The dialog's tabs for the open module: [`PAGES`], with Project
/// Variables after Variables where the project gives the module one.
pub(crate) fn pages_of(app: &Moonglow) -> Vec<(Page, &'static str)> {
    let mut pages = PAGES.to_vec();
    if crate::blueprint::project_vars::applies(app, mg_module::var_desc::Owner::Module) {
        let at = pages.iter().position(|(p, _)| *p == Page::Variables).map_or(0, |i| i + 1);
        pages.insert(at, (Page::ProjectVariables, crate::blueprint::project_vars::PAGE));
    }
    pages
}

/// Module events in Aurora's order, with its labels. Aurora hides
/// OnModuleStart; it is shown here only when set.
pub(crate) const EVENTS: [(&str, &str); 22] = [
    ("OnClientEnter", "Mod_OnClientEntr"),
    ("OnModuleLoad", "Mod_OnModLoad"),
    ("OnHeartbeat", "Mod_OnHeartbeat"),
    ("OnUserDefined", "Mod_OnUsrDefined"),
    ("OnClientLeave", "Mod_OnClientLeav"),
    ("OnActivateItem", "Mod_OnActvtItem"),
    ("OnAcquireItem", "Mod_OnAcquirItem"),
    ("OnUnAcquireItem", "Mod_OnUnAqreItem"),
    ("OnPlayerDeath", "Mod_OnPlrDeath"),
    ("OnPlayerDying", "Mod_OnPlrDying"),
    ("OnPlayerRespawn", "Mod_OnSpawnBtnDn"),
    ("OnPlayerRest", "Mod_OnPlrRest"),
    ("OnPlayerLevelUp", "Mod_OnPlrLvlUp"),
    ("OnCutsceneAbort", "Mod_OnCutsnAbort"),
    ("OnPlayerEquipItem", "Mod_OnPlrEqItm"),
    ("OnPlayerUnEquipItem", "Mod_OnPlrUnEqItm"),
    ("OnPlayerChat", "Mod_OnPlrChat"),
    ("OnNuiEvent", "Mod_OnNuiEvent"),
    ("OnPlayerGuiEvent", "Mod_OnPlrGuiEvt"),
    ("OnPlayerTarget", "Mod_OnPlrTarget"),
    ("OnPlayerTileAction", "Mod_OnPlrTileAct"),
    ("OnModuleStart", "Mod_OnModStart"),
];

/// Module Properties, under its header with OK and Cancel at its right
/// end (`blueprint::ok_cancel_header`).
pub(crate) fn ui(app: &mut Moonglow, ui: &mut Ui) {
    let targets = [(info_key(), mg_edit::GffPath::root())];
    let pressed = match &mut app.ws {
        Some(ws) => {
            let name = ws.doc(&info_key()).ok().map(|g| g.root.read(&ifo::MOD_NAME));
            let name =
                name.map(|n| crate::tree::shown(app.game.as_deref(), &n)).unwrap_or_default();
            let title = crate::blueprint::Title {
                header: "Module Properties header".into(),
                icon: mg_uikit::Icon::Module,
                name: if name.trim().is_empty() { "Module Properties" } else { name.trim() },
                sub: "module.ifo",
            };
            let tips = crate::blueprint::OK_CANCEL_TIPS;
            crate::blueprint::ok_cancel_header(ui, &title, false, tips)
        }
        None => None,
    };
    let pending = app.actions.len();
    pages(app, ui);
    let tab = crate::Tab::ModuleProperties;
    crate::blueprint::window_drawn(app, pending, &tab, &targets, pressed);
}

fn pages(app: &mut Moonglow, ui: &mut Ui) {
    let Some(ws) = &mut app.ws else {
        ui.label("No module is open.");
        return;
    };
    let root: Struct = match ws.doc(&info_key()) {
        Ok(g) => g.root.clone(),
        Err(e) => {
            ui.colored_label(ui.visuals().error_fg_color, e.to_string());
            return;
        }
    };
    // (The pages one after another on one scroll, the list at their left:
    // `module_page` keeps the page at the top.)
    let pages = pages_of(app);
    let names: Vec<&'static str> = pages.iter().map(|(_, n)| *n).collect();
    let asked = app.module_page;
    let mut top = pages.iter().position(|(p, _)| *p == asked).unwrap_or(0);
    let id = egui::Id::unique("module-properties-pages");
    let mut listed = crate::form_pages::list(ui, id, mg_uikit::pages::PAGES, &names, &mut top);
    let narrow = crate::form_pages::narrow(listed.body.available_width());
    let scroll = crate::form_pages::scroll(
        id,
        &names,
        !narrow,
        listed.chosen,
        crate::form_pages::page_columns(listed.body.available_width()),
    );
    scroll.show(&mut listed.body, &mut top, |ui, i| {
        let page = pages[i].0;
        // (The module's fields as a blueprint's are: `blueprint::Form`'s,
        // their typing kept, a tag of 32 characters, a slider's drag one
        // change.)
        if page == Page::CustomContent {
            return custom_content(app, ui, &root);
        }
        let key = info_key();
        let mut f = Form {
            app,
            key,
            path: GffPath::root(),
            also: Default::default(),
            root: root.clone(),
            together: Default::default(),
            own_tab: false,
            hidden: Vec::new(),
        };
        match page {
            Page::Basic => basic(&mut f, ui),
            Page::Events => events(&mut f, ui),
            Page::Advanced => advanced(&mut f, ui),
            Page::Variables => f.variables_page(ui),
            Page::ProjectVariables => {
                let target = crate::widgets::FieldTarget::new(key, GffPath::root(), "VarTable");
                f.project_variables(ui, target, mg_module::var_desc::Owner::Module);
            }
            Page::Description => f.locstring_memo(ui, "Description", ifo::MOD_DESCRIPTION.label),
            Page::CustomContent => {}
        }
    });
    // (Unless a page asked for another while it was drawn: brought to the
    // top in the next frame.)
    match app.module_page == asked {
        true => app.module_page = pages[top].0,
        false => ui.ctx().request_repaint(),
    }
}

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    egui::Grid::new("ifo-basic").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Name");
        f.locstring(ui, "Module name", ifo::MOD_NAME.label);
        ui.end_row();

        crate::widgets::field_label(ui, "Tag");
        f.tag(ui, "Module tag", ifo::MOD_TAG.label);
        ui.end_row();

        // Set by placing the start location in an area, as in Aurora.
        crate::widgets::field_label(ui, "Start area");
        ui.label(f.root.read(&ifo::MOD_ENTRY_AREA).to_string());
        ui.end_row();
        crate::widgets::field_label(ui, "Start location");
        ui.label(format!(
            "{:.2}, {:.2}, {:.2}",
            f.root.read(&ifo::MOD_ENTRY_X),
            f.root.read(&ifo::MOD_ENTRY_Y),
            f.root.read(&ifo::MOD_ENTRY_Z)
        ));
        ui.end_row();
    });
}

fn events(f: &mut Form<'_>, ui: &mut Ui) {
    egui::Grid::new("ifo-events").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
        for (label, field) in EVENTS {
            if field == "Mod_OnModStart" && f.root.resref(field).is_none_or(|r| r.is_empty()) {
                continue;
            }
            crate::widgets::field_label(ui, label);
            f.script(ui, label, field);
            ui.end_row();
        }
    });
}

fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    egui::Grid::new("ifo-advanced").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        let rows: [(&str, &Field<u8>, std::ops::RangeInclusive<i64>); 6] = [
            ("Starting month", &ifo::MOD_START_MONTH, 1..=12),
            ("Starting day", &ifo::MOD_START_DAY, 1..=31),
            ("Starting hour", &ifo::MOD_START_HOUR, 0..=23),
            ("Minutes per hour", &ifo::MOD_MIN_PER_HOUR, 1..=240),
            ("Dawn start hour", &ifo::MOD_DAWN_HOUR, 0..=23),
            ("Dusk start hour", &ifo::MOD_DUSK_HOUR, 0..=23),
        ];
        for (label, field, range) in rows {
            crate::widgets::field_label(ui, label);
            f.spin(ui, label, field.label, range);
            ui.end_row();
        }
        crate::widgets::field_label(ui, "Starting year");
        f.spin(ui, "Starting year", ifo::MOD_START_YEAR.label, 0..=30000);
        ui.end_row();

        crate::widgets::field_label(ui, "XP scale");
        f.slider(ui, "Experience scale", ifo::MOD_XP_SCALE.label, 0..=200);
        ui.end_row();

        crate::widgets::field_label(ui, "Starting movie");
        let movie = f.root.read(&ifo::MOD_START_MOVIE);
        let shown = if movie.is_empty() { "(none)".to_string() } else { movie.to_string() };
        // (Read only while the list is used: open, or with the keys.)
        let movies = || {
            let names = (f.app.install.as_ref())
                .map(|i| GameInstall::file_names(&i.movie_dirs(), "bik"))
                .unwrap_or_default();
            let movies = names.iter().filter_map(|m| ResRef::from_str(m).ok());
            std::iter::once(ResRef::EMPTY).chain(movies).collect::<Vec<_>>()
        };
        let mut pick = movie;
        crate::widgets::dropdown("ifo-movie").selected_text(shown).show_with(
            ui,
            &mut pick,
            movies,
            |ui, pick| {
                for m in movies() {
                    let name = if m.is_empty() { "(none)".to_string() } else { m.to_string() };
                    ui.selectable_value(pick, m, name);
                }
            },
        );
        if pick != movie {
            f.app.actions.push(set("Starting movie", &ifo::MOD_START_MOVIE, pick));
        }
        ui.end_row();

        crate::widgets::field_label(ui, "Variables");
        f.variables(ui);
        ui.end_row();
    });
}

/// The hak list of Module Properties › Custom Content: the rows chosen,
/// and where the keys are.
#[derive(Debug, Default)]
pub struct HakList {
    pub selected: std::collections::BTreeSet<usize>,
    /// The row clicked last: Shift + click and Shift + the arrows choose
    /// from it.
    anchor: Option<usize>,
    /// The row the arrow keys are at.
    cursor: Option<usize>,
    /// The cursor's row is to be brought into view.
    reveal: bool,
    /// The haks in the hak folders ([`haks_on_disk`]), and when they were
    /// read (egui's time).
    on_disk: Option<(f64, std::sync::Arc<Vec<String>>)>,
}

/// How long the hak folders' listing is kept before they are read again
/// (a hak copied in meanwhile shows then): not read every frame.
const ON_DISK_KEPT: f64 = 2.0;

/// The haks in the hak folders, by the names a module names them by
/// ([`GameInstall::hak_names`]): the list read at most [`ON_DISK_KEPT`]
/// seconds ago, else read now. `None` without a game install.
fn haks_on_disk(app: &mut Moonglow, now: f64) -> Option<std::sync::Arc<Vec<String>>> {
    let install = app.install.as_ref()?;
    match &app.hak_list.on_disk {
        Some((read, haks)) if (0.0..ON_DISK_KEPT).contains(&(now - read)) => Some(haks.clone()),
        _ => {
            let haks = std::sync::Arc::new(install.hak_names());
            app.hak_list.on_disk = Some((now, haks.clone()));
            Some(haks)
        }
    }
}

/// A row of the hak list being dragged.
#[derive(Debug, Clone, Copy, PartialEq)]
struct HakDrag(usize);

/// How fast (points a second; up positive, as `Ui::scroll_with_delta`
/// takes it) a list seen over `seen` scrolls for a row dragged with the
/// pointer at `y`: within a row's height of an edge, faster the nearer,
/// and fastest a few rows past it; elsewhere not at all.
pub(crate) fn edge_scroll(seen: egui::Rangef, y: f32, row: f32) -> f32 {
    // (Eight rows a second at the edge.)
    let rows_a_second = 8.0 * row;
    let depth = |into: f32| (into / row).clamp(0.0, 3.0);
    if y < seen.min + row {
        rows_a_second * depth(seen.min + row - y)
    } else if y > seen.max - row {
        -rows_a_second * depth(y - (seen.max - row))
    } else {
        0.0
    }
}

/// The order of `n` rows with those `chosen` moved together to stand
/// before row `before` (as the rows are numbered now; `n`: at the end),
/// in their order among themselves; and where they stand then.
pub(crate) fn moved(
    n: usize,
    chosen: &std::collections::BTreeSet<usize>,
    before: usize,
) -> (Vec<usize>, std::collections::BTreeSet<usize>) {
    let rest: Vec<usize> = (0..n).filter(|i| !chosen.contains(i)).collect();
    let at = rest.iter().filter(|i| **i < before).count();
    let mut order = rest[..at].to_vec();
    order.extend(chosen.iter().copied().filter(|i| *i < n));
    let end = order.len();
    order.extend(&rest[at..]);
    (order, (at..end).collect())
}

fn custom_content(app: &mut Moonglow, ui: &mut Ui, root: &Struct) {
    use std::collections::BTreeSet;
    let items = root.items(&ifo::MOD_HAK_LIST);
    // (A hak's name is its file's bytes, read as the game data's layering
    // reads them, not by the module's codepage: `mg_resman::file_name_text`.)
    let haks: Vec<String> = (items.iter())
        .map(|h| mg_resman::file_name_text(h.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()))
        .collect();
    let n = haks.len();
    let list = || ifo::MOD_HAK_LIST.label.to_string();
    let command = |edits: Vec<Edit>, label: &str| Action::Apply(Command::new(label, edits));
    // The haks there are to attach, and those of the module's that are not
    // among them: not found, which the game will not load the module with.
    let on_disk = haks_on_disk(app, ui.ctx().input(|i| i.time));
    // (By the game's rule: on Linux a name in another case is another file.)
    let listed = |h: &str| on_disk.as_ref().map(|all| mg_resman::listed(all, h));
    let mut state = std::mem::take(&mut app.hak_list);
    state.selected.retain(|i| *i < n);
    state.cursor = state.cursor.filter(|c| *c < n);
    state.anchor = state.anchor.filter(|a| *a < n);
    // What is asked of the list this frame: the chosen rows moved to stand
    // before a row, or removed. One undoable step each.
    let mut move_to: Option<usize> = None;
    let mut remove = false;

    ui.horizontal(|ui| {
        // (The heading's rule stops short of the note at its right.)
        let note = "Top overrides lower";
        let font = egui::TextStyle::Body.resolve(ui.style());
        let room = ui
            .fonts_mut(|f| f.layout_no_wrap(note.into(), font, egui::Color32::PLACEHOLDER))
            .size()
            .x
            + 2.0 * ui.spacing().item_spacing.x;
        ui.scope(|ui| {
            ui.set_max_width((ui.available_width() - room).max(0.0));
            crate::widgets::section_heading(ui, format!("Hak Files ({n})"));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.weak(note).on_hover_text(
                "Where two haks have the same resource, the game takes the higher one's",
            );
        });
    });
    let row_height = ui.spacing().interact_size.y;
    let frame = egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let tall = mg_uikit::row_metrics(ui).1 * 14.0;
        let mut rects = Vec::with_capacity(n);
        egui::ScrollArea::vertical().id_salt("ifo-haks").max_height(tall).show_nested(ui, |ui| {
            ui.set_width(ui.available_width());
            mg_uikit::list_rows(ui);
            // (An older module's single hak, `Mod_Hak`, read where it has
            // no list: the haks layered, `mg_module::haks_of`.)
            match mg_module::haks_of(root).first().filter(|_| n == 0) {
                Some(old) => {
                    _ = ui.weak(format!(
                        "No list of haks: the module names its hak, {old}, in the older single \
                     field (Mod_Hak), which is read where there is no list. A hak added here \
                     starts the list in its place: add {old} to it too, to keep it."
                    ))
                }
                None if n == 0 => _ = ui.weak("No haks: the module uses the game's own resources."),
                None => {}
            }
            for (i, h) in haks.iter().enumerate() {
                let row = ui.horizontal(|ui| {
                    // The handle to drag the row by: two columns of dots.
                    let (grip, handle) =
                        ui.allocate_exact_size(egui::vec2(12.0, row_height), egui::Sense::DRAG);
                    let dot = ui.visuals().weak_text_color();
                    for (dx, dy) in [
                        (-2.5, -4.0),
                        (2.5, -4.0),
                        (-2.5, 0.0),
                        (2.5, 0.0),
                        (-2.5, 4.0),
                        (2.5, 4.0),
                    ] {
                        ui.painter().circle_filled(grip.center() + egui::vec2(dx, dy), 1.2, dot);
                    }
                    let handle = handle.on_hover_cursor(egui::CursorIcon::Grab);
                    let number = egui::RichText::new(format!("{:>2}", i + 1)).weak().monospace();
                    ui.label(number);
                    let chosen = state.selected.contains(&i);
                    let name = ui.add(
                        egui::Button::selectable(chosen, egui::RichText::new(h).monospace())
                            .sense(egui::Sense::CLICK | egui::Sense::DRAG),
                    );
                    match listed(h) {
                        Some(mg_resman::Listed::Missing) => {
                            let warn = ui.visuals().warn_fg_color;
                            ui.colored_label(warn, "not found").on_hover_text(
                                "No hak of this name is in the hak folders: the game won't load \
                                 the module",
                            );
                        }
                        Some(mg_resman::Listed::OtherCase(file)) => {
                            let warn = ui.visuals().warn_fg_color;
                            ui.colored_label(warn, format!("not found: the file is {file}.hak"))
                                .on_hover_text(format!(
                                    "The game needs the hak's exact name, case and all. Rename \
                                     {file}.hak to {h}.hak, or attach {file}."
                                ));
                        }
                        Some(mg_resman::Listed::Found) | None => {}
                    }
                    if state.reveal && state.cursor == Some(i) {
                        name.scroll_to_me(None);
                        // (Once: asked every frame after an arrow key, it
                        // pulled the row back against the wheel.)
                        state.reveal = false;
                    }
                    if name.clicked() {
                        let (command, shift) =
                            ui.input(|i| (i.modifiers.command, i.modifiers.shift));
                        // The rule of every list of several (Ctrl+Shift
                        // adds the range, as Windows' lists do).
                        let listed: Vec<usize> = (0..n).collect();
                        crate::widgets::select_in_list(
                            &mut state.selected,
                            &mut state.anchor,
                            &listed,
                            i,
                            command,
                            shift,
                        );
                        state.cursor = Some(i);
                        // (The arrow keys are the list's now, not a camera's.)
                        crate::palette_view::give_keys(ui.ctx(), crate::palette_view::Keys::List);
                        // (Given after the list's widget is made: egui takes
                        // the focus from a widget clicked beside.)
                        ui.data_mut(|d| d.insert_temp(haks_keys_id().with("give"), true));
                    }
                    if name.drag_started() || handle.drag_started() {
                        // A row not among those chosen is dragged alone.
                        if !state.selected.contains(&i) {
                            state.selected = BTreeSet::from([i]);
                            state.anchor = Some(i);
                            state.cursor = Some(i);
                        }
                        egui::DragAndDrop::set_payload(ui.ctx(), HakDrag(i));
                    }
                });
                rects.push(row.response.rect);
            }
            // A row dragged near the list's top or bottom edge, or past
            // it, scrolls the list, faster the nearer (as list controls
            // do): to put it among rows out of sight.
            if egui::DragAndDrop::has_payload_of_type::<HakDrag>(ui.ctx())
                && let Some(pointer) = ui.ctx().pointer_latest_pos()
            {
                let seen = ui.clip_rect();
                let speed = edge_scroll(seen.y_range(), pointer.y, row_height);
                if speed != 0.0 && seen.x_range().contains(pointer.x) {
                    let dt = ui.input(|i| i.stable_dt).min(0.1);
                    ui.scroll_with_delta(egui::vec2(0.0, speed * dt));
                    ui.ctx().request_repaint();
                }
            }
            // A row dragged: the line where it would go, and there when
            // it is let go.
            if egui::DragAndDrop::has_payload_of_type::<HakDrag>(ui.ctx())
                && let Some(pointer) = ui.ctx().pointer_latest_pos()
                && let (Some(first), Some(last)) = (rects.first(), rects.last())
                && (first.top() - row_height..=last.bottom() + row_height).contains(&pointer.y)
            {
                let before = rects.iter().position(|r| pointer.y < r.center().y).unwrap_or(n);
                let y = rects.get(before).map_or(last.bottom(), |r| r.top());
                let stroke = egui::Stroke::new(2.0, ui.visuals().selection.bg_fill);
                ui.painter().hline(first.left()..=ui.clip_rect().right(), y, stroke);
                if ui.input(|i| i.pointer.any_released()) {
                    egui::DragAndDrop::clear_payload(ui.ctx());
                    move_to = Some(before);
                }
            }
        });
    });
    // The keys, after a click in the list and with the pointer over it:
    // Up and Down choose (with Shift, more), Alt + Up and Down move what is
    // chosen, Delete removes it, Home and End go to the ends.
    // The list is one Tab stop too (the forms plan's C): the same keys
    // while it has the keyboard, a ring round it; with Ctrl, Up and Down
    // add the row to those chosen or take it away.
    let hak_list =
        ui.interact(frame.response.rect, haks_keys_id(), egui::Sense::focusable_noninteractive());
    hak_list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::List, true, "Haks in use"));
    if ui.data_mut(|d| d.remove_temp::<bool>(haks_keys_id().with("give"))).unwrap_or(false) {
        hak_list.request_focus();
    }
    let focused = hak_list.has_focus();
    if focused {
        crate::list_keys::mark_keyboard(ui.ctx(), hak_list.id);
        let keep = egui::EventFilter { vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(hak_list.id, keep));
        let stroke = crate::list_keys::ring(ui);
        ui.painter().rect_stroke(frame.response.rect, 2.0, stroke, egui::StrokeKind::Inside);
    }
    let over = ui.rect_contains_pointer(frame.response.rect);
    let typing = ui.ctx().egui_wants_keyboard_input();
    if n > 0 && ((over && !typing && crate::palette_view::has_arrows(ui.ctx())) || focused) {
        use egui::Key;
        let (up, down, home, end, delete, alt, shift, command) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::Home),
                i.key_pressed(Key::End),
                i.key_pressed(Key::Delete) && !i.modifiers.shift,
                i.modifiers.alt,
                i.modifiers.shift,
                i.modifiers.command,
            )
        });
        let (low, high) = (state.selected.first().copied(), state.selected.last().copied());
        if alt && (up || down) {
            match (up, low, high) {
                (true, Some(low), _) if low > 0 => move_to = Some(low - 1),
                (false, _, Some(high)) if high + 1 < n => move_to = Some(high + 2),
                _ => {}
            }
        } else if up || down || home || end {
            let at = state.cursor.or(if up { low } else { high });
            let to = match (home, end, at) {
                (true, ..) => 0,
                (_, true, _) => n - 1,
                (_, _, None) => 0,
                (_, _, Some(at)) if up => at.saturating_sub(1),
                (_, _, Some(at)) => (at + 1).min(n - 1),
            };
            match state.anchor.filter(|_| shift) {
                Some(a) => state.selected = (a.min(to)..=a.max(to)).collect(),
                None if command => {
                    if !state.selected.remove(&to) {
                        state.selected.insert(to);
                    }
                    state.anchor = Some(to);
                }
                None => {
                    state.selected = BTreeSet::from([to]);
                    state.anchor = Some(to);
                }
            }
            state.cursor = Some(to);
            state.reveal = true;
            ui.ctx().request_repaint();
        } else if delete && !state.selected.is_empty() {
            remove = true;
        }
    } else {
        state.reveal = false;
    }

    let available: Vec<&String> = (on_disk.iter().flat_map(|all| all.iter()))
        // (Those the module names not: on Linux, one in another case is another.)
        .filter(|h| mg_resman::listed(&haks, h) != mg_resman::Listed::Found)
        .collect();
    // The list's commands, under it: what adds to it and checks it, and
    // what is done with the rows chosen. (In a narrow window, the latter
    // on a row of their own: at their row's right end they stood over the
    // first.)
    let narrow = ui.available_width() < HAK_CONTROLS_ROW;
    let commands = |ui: &mut Ui| {
        // (Commands, not a choice: the arrows move along them, Enter adds.)
        // (A Filter field over a long list: a builder's hundreds of haks.)
        let long = available.len() > crate::widgets::FILTERED_CHOICES;
        crate::widgets::dropdown("ifo-add-hak")
            .name("Add hak")
            .selected_text("Add hak…")
            .filtered(long)
            .show_menu(ui, |ui, keys| {
                for h in &available {
                    if !keys.shows(h) {
                        continue;
                    }
                    let r = ui.selectable_label(false, h.as_str());
                    if keys.row(&r) || r.clicked() {
                        let mut item = ifo::MOD_HAK_LIST.new_item();
                        let name = mg_resman::file_name_bytes(h);
                        item.write(&ifo::mod_hak_list::MOD_HAK, ExoString(name));
                        let insert = Edit::insert_item(
                            info_key(),
                            GffPath::root(),
                            list(),
                            haks.len(),
                            item,
                        );
                        app.actions.push(command(vec![insert], "Add hak"));
                    }
                }
            });
        if ui
            .button("Add Haks and Talk Table…")
            .on_hover_text(
                "Copy haks and a talk table from anywhere into your folders and attach them",
            )
            .clicked()
        {
            start_attach(app);
        }
        if ui.add_enabled(!haks.is_empty(), egui::Button::new("Check for Conflicts…")).clicked() {
            app.actions.push(Action::HakReport);
        }
        if narrow {
            ui.end_row();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (low, high) = (state.selected.first().copied(), state.selected.last().copied());
            let some = !state.selected.is_empty();
            if ui
                .add_enabled(some, egui::Button::new("Remove"))
                .on_hover_text("Take the haks chosen off the list (Delete)")
                .clicked()
            {
                remove = true;
            }
            let can_down = high.is_some_and(|h| h + 1 < n);
            if ui
                .add_enabled(
                    can_down,
                    crate::widgets::icon_only(mg_uikit::Icon::ArrowDown, "Move Down"),
                )
                .on_hover_text("Move the haks chosen down (Alt+Down)")
                .clicked()
            {
                move_to = high.map(|h| h + 2);
            }
            let can_up = low.is_some_and(|l| l > 0);
            if ui
                .add_enabled(can_up, crate::widgets::icon_only(mg_uikit::Icon::ArrowUp, "Move Up"))
                .on_hover_text("Move the haks chosen up (Alt+Up)")
                .clicked()
            {
                move_to = low.map(|l| l - 1);
            }
        });
    };
    match narrow {
        true => ui.horizontal_wrapped(commands),
        false => ui.horizontal(commands),
    };
    ui.weak(
        "Drag rows to reorder them (Ctrl or Shift + click chooses more), or click the list and \
         use the keys: Up and Down, Alt + Up and Down to move, Delete to remove.",
    );
    // One undoable step for a move or a removal, of all the rows chosen.
    let rewritten = |order: &[usize]| Edit::SetField {
        key: info_key(),
        path: GffPath::root(),
        label: list(),
        value: Some(Value::List(order.iter().map(|i| items[*i].clone()).collect())),
    };
    if let Some(before) = move_to.filter(|_| !state.selected.is_empty()) {
        let (order, now) = moved(n, &state.selected, before);
        if order.iter().copied().ne(0..n) {
            let what = if state.selected.len() == 1 { "Move hak" } else { "Move haks" };
            app.actions.push(command(vec![rewritten(&order)], what));
            state.cursor = now.first().copied();
            state.anchor = state.cursor;
            state.selected = now;
            state.reveal = true;
        }
    } else if remove {
        let kept: Vec<usize> = (0..n).filter(|i| !state.selected.contains(i)).collect();
        let what = if state.selected.len() == 1 { "Remove hak" } else { "Remove haks" };
        app.actions.push(command(vec![rewritten(&kept)], what));
        // (The row after those removed is at hand.)
        let next = state.selected.first().copied().filter(|i| *i < kept.len());
        state.selected = next.into_iter().collect();
        state.cursor = next;
        state.anchor = next;
    }
    app.hak_list = state;

    ui.add_space(crate::widgets::SECTION_GAP);
    crate::widgets::section_heading(ui, "Talk Table");
    ui.horizontal(|ui| {
        crate::widgets::field_label(ui, "Custom TLK");
        // (A table's name is its file's bytes, as a hak's:
        // `mg_resman::file_name_text`.)
        let tlk = mg_resman::file_name_text(root.read(&ifo::MOD_CUSTOM_TLK).as_bytes());
        let shown = if tlk.is_empty() { "(none)".to_string() } else { tlk.clone() };
        // (Read only while the list is used: open, or with the keys.) The
        // game reads talk tables from haks and the module too. The one
        // chosen as the module names it.
        let tlks = || {
            // (The folders' files by their exact names; a hak's or the
            // module's table is a resource, found by its name in any case.)
            let mut tlks = app.install.as_ref().map(GameInstall::tlk_names).unwrap_or_default();
            if let Some(game) = &app.game {
                let named = |t: String| if t.eq_ignore_ascii_case(&tlk) { tlk.clone() } else { t };
                let resources = game.resman.list(mg_core::ResType::TLK);
                tlks.extend(resources.iter().map(|r| named(r.to_string())));
            }
            tlks.sort();
            tlks.dedup();
            std::iter::once(String::new()).chain(tlks).collect::<Vec<_>>()
        };
        let mut pick = tlk.clone();
        crate::widgets::dropdown("ifo-tlk").selected_text(shown).show_with(
            ui,
            &mut pick,
            tlks,
            |ui, pick| {
                for t in tlks() {
                    let name = if t.is_empty() { "(none)".to_string() } else { t.clone() };
                    ui.selectable_value(pick, t, name);
                }
            },
        );
        if pick != tlk {
            let name = ExoString(mg_resman::file_name_bytes(&pick));
            app.actions.push(set("Custom TLK", &ifo::MOD_CUSTOM_TLK, name));
        }
        let label = if tlk.is_empty() { "New…" } else { "Edit…" };
        if ui.button(label).on_hover_text("Tools › Talk Table").clicked() {
            app.actions.push(Action::ShowModuleTalk);
        }
    });
    typed_lines(app, ui);
}

/// The lines typed text takes (`crate::talk_typed`): the project's range
/// (`moonglow.toml`'s `[talk] lines`), set here, each builder's part of
/// it, and how many are left.
fn typed_lines(app: &mut Moonglow, ui: &mut Ui) {
    use mg_module::project_file::ProjectFile;
    use mg_module::talk_range::{Allowed, Lines};
    // (The table opened, to say how much of it is left.)
    crate::talk_view::load(app);
    let Some(ws) = &app.ws else { return };
    let pf = &ws.module.project_file;
    let rules = pf.talk.clone();
    let allowed = pf.talk_allowed();
    let code = pf.user.builder_code.clone();
    let place = ws.module.location.as_ref().and_then(ProjectFile::place_to_write);
    let file = place
        .as_ref()
        .map_or_else(|| mg_module::project_file::FILE_NAME.to_string(), |p| p.team_name());
    // (Its lines as kept while the file is as it was: not read again.)
    let map = crate::talk_typed::map_lines(app);
    let id = egui::Id::unique("typed-lines");
    let shown = |l: Option<Lines>| {
        l.map_or((String::new(), String::new()), |l| (l.from.to_string(), l.to.to_string()))
    };
    let mut draft: (String, String, Option<Lines>) = ui
        .data_mut(|d| d.get_temp(id))
        .filter(|d: &(String, String, Option<Lines>)| d.2 == rules.lines)
        .unwrap_or_else(|| {
            let (a, b) = shown(rules.lines);
            (a, b, rules.lines)
        });
    ui.horizontal(|ui| {
        crate::widgets::field_label(ui, "Typed text lines");
        ui.add(mg_uikit::text_field(&mut draft.0).desired_width(80.0).hint_text("from"));
        ui.label("to");
        ui.add(mg_uikit::text_field(&mut draft.1).desired_width(80.0).hint_text("to"));
        let typed = format!("{}-{}", draft.0.trim(), draft.1.trim());
        let parsed = match (draft.0.trim(), draft.1.trim()) {
            ("", "") => Ok(None),
            _ => Lines::parse(&typed).map(Some),
        };
        let can = place.is_some() && parsed.as_ref().is_ok_and(|l| *l != rules.lines);
        let tip = match (&place, &parsed) {
            (None, _) => "Save the module first: the range is kept in its project's file".into(),
            (_, Err(e)) => e.clone(),
            (Some(_), Ok(_)) => format!(
                "Kept in {file} ([talk] lines) for every builder of the project. Empty: the \
                 table's end."
            ),
        };
        if ui
            .add_enabled(can, egui::Button::new("Set"))
            .on_hover_text(&tip)
            .on_disabled_hover_text(&tip)
            .clicked()
            && let (Some(place), Ok(lines)) = (&place, &parsed)
        {
            match ProjectFile::set_talk_lines(place, *lines) {
                Ok(()) => {
                    match lines {
                        Some(l) => app.log.info(format!(
                            "Text typed takes lines {l} of the talk table (StrRefs {} to {}), \
                             kept in {file}",
                            l.from | mg_core::StrRef::CUSTOM_FLAG,
                            l.to | mg_core::StrRef::CUSTOM_FLAG
                        )),
                        None => app.log.info(format!(
                            "Text typed goes at the talk table's end (no lines in {file})"
                        )),
                    }
                    if let Some(ws) = app.ws.as_mut() {
                        let had = ws.module.project_file.found;
                        if ws.module.reread_project_file() {
                            app.log_project_file(true, had);
                        }
                    }
                }
                Err(e) => app.log.error(format!("{file}: {e}")),
            }
        }
        if let Err(e) = &parsed {
            ui.colored_label(ui.visuals().warn_fg_color, e);
        }
    });
    ui.data_mut(|d| d.insert_temp(id, draft));
    // Each builder's own part, as the project's file says.
    if !rules.builders.is_empty() {
        let parts: Vec<String> = rules.builders.iter().map(|(c, l)| format!("{c} {l}")).collect();
        ui.weak(format!("Builders' own lines ({file} [talk.builders]): {}", parts.join(", ")));
    }
    // Where the next one goes, and how many are left.
    // (Kept while the table, the range and the map are as they were: the
    // used part of the range was gone through twice a frame.)
    let said = match crate::talk_typed::room(app) {
        None => None,
        Some((next, left)) => Some(match (next, left) {
            (Err(e), _) => (e, true),
            (Ok(row), Some((free, total))) => (
                format!(
                    "Next: line {row} (StrRef {}); {free} of {total} left{}",
                    mg_module::talk::Table::strref(row).0,
                    match (&allowed, code.as_deref()) {
                        (Allowed::Range { but, .. }, _) if !but.is_empty() => {
                            " (the others' parts passed over)".to_string()
                        }
                        (_, Some(c)) if rules.builders.contains_key(c) => {
                            format!(" of your own ({c})")
                        }
                        _ => String::new(),
                    }
                ),
                free * 10 <= total,
            ),
            (Ok(row), None) => (
                format!(
                    "Next: line {row} (StrRef {}), at the table's end",
                    mg_module::talk::Table::strref(row).0
                ),
                false,
            ),
        }),
    };
    match said {
        Some((text, true)) => {
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
        Some((text, false)) => {
            ui.weak(text);
        }
        None => {}
    }
    if let Err(e) = &map {
        ui.colored_label(ui.visuals().warn_fg_color, e);
    }
    match (rules.typed, app.settings.talk_typed) {
        (Some(true), _) => {
            ui.weak(format!("On for everyone: {file} says so ([talk] typed = true)"));
        }
        (Some(false), _) => {
            ui.weak(format!(
                "Off for everyone: {file} says so ([talk] typed = false); text typed is the \
                 field's own, as Aurora writes it"
            ));
        }
        (None, false) => {
            ui.weak(
                "Off: text typed is the field's own, as Aurora writes it (Options › Language › \
                 Talk Table puts it here)",
            );
        }
        (None, true) => {}
    }
}

/// Add Haks and Talk Table: the files chosen, where each goes, and whether
/// to replace other files of the same names there.
#[derive(Debug, Clone)]
pub struct AttachDraft {
    pub placements: Vec<mg_module::attach::Placement>,
    pub replace: bool,
}

fn start_attach(app: &mut Moonglow) {
    let folders = app.install.as_ref().and_then(|i| i.user_folder("hak").zip(i.user_folder("tlk")));
    let Some((hak_dir, tlk_dir)) = folders else {
        app.log.error("Adding haks needs the game's user folder (Tools › Options)");
        return;
    };
    let files = app.dialogs.open_files(crate::dialogs::FileKind::Content, None);
    if files.is_empty() {
        return;
    }
    // (As a job: an archive's haks are listed, and each file is compared
    // with the one of its name in the user folder, gigabytes of them.)
    app.start_job(
        ATTACH,
        move |cx| {
            cx.progress.say("Looking at the files chosen");
            mg_module::attach::placements(&hak_dir, &tlk_dir, &files)
        },
        |app, placements| match placements {
            Ok(placements) => app.attach = Some(AttachDraft { placements, replace: false }),
            Err(e) => app.log.error(format!("{ATTACH}: {e}")),
        },
    );
}

/// Add Haks and Talk Table's name, its window's and its jobs'.
const ATTACH: &str = "Add Haks and Talk Table";

/// The Add Haks and Talk Table window: the haks in their order (highest
/// first), the talk table, and what's copied where.
pub(crate) fn attach_window(app: &mut Moonglow, ctx: &egui::Context) {
    use mg_module::attach::There;
    let Some(mut draft) = app.attach.take() else { return };
    let mut done = None;
    let footed = crate::widgets::modal(ctx, "Add Haks and Talk Table").show_foot(ctx, |ui| {
        ui.label("Haks go at the top of the module's list, highest priority first:");
        let n = draft.placements.len();
        let mut swap = None;
        for (i, p) in draft.placements.iter().enumerate() {
            // (Wrapped where the window is narrow: its Move Down ran past
            // the least window's edge.)
            ui.horizontal_wrapped(|ui| {
                ui.monospace(if p.is_tlk {
                    format!("{}.tlk", p.name)
                } else {
                    format!("{}.hak", p.name)
                });
                let folder = if p.is_tlk { "tlk" } else { "hak" };
                let what = match p.there {
                    There::Nothing => format!("copied to your {folder} folder"),
                    There::Same => format!("already in your {folder} folder"),
                    There::Different => format!("a different one is in your {folder} folder"),
                };
                let from = match &p.entry {
                    Some(entry) => format!("{entry} in {}", p.from.display()),
                    None => p.from.display().to_string(),
                };
                ui.weak(what).on_hover_text(format!(
                    "{from}
-> {}",
                    p.to.display()
                ));
                if !p.is_tlk {
                    let next_hak = (i + 1..n).find(|&j| !draft.placements[j].is_tlk);
                    let prev_hak = (0..i).rev().find(|&j| !draft.placements[j].is_tlk);
                    if ui
                        .add_enabled(prev_hak.is_some(), egui::Button::new("Move Up").small())
                        .clicked()
                    {
                        swap = prev_hak.map(|j| (i, j));
                    }
                    if ui
                        .add_enabled(next_hak.is_some(), egui::Button::new("Move Down").small())
                        .clicked()
                    {
                        swap = next_hak.map(|j| (i, j));
                    }
                } else {
                    ui.weak("(the module's talk table)");
                }
            });
        }
        if let Some((a, b)) = swap {
            draft.placements.swap(a, b);
        }
        if draft.placements.iter().any(|p| p.there == There::Different) {
            ui.check_box(&mut draft.replace, "Replace the files of the same names that are there");
        }
        ((), crate::widgets::Foot::new().main("OK", true).cancel())
    });
    if let Some(f) = footed {
        if f.pressed.main() {
            done = Some(true);
        } else if f.pressed.cancelled() {
            done = Some(false);
        }
    }
    match done {
        None => app.attach = Some(draft),
        Some(false) => {}
        Some(true) => attach(app, &draft),
    }
}

/// Copies the files (as a job: haks of gigabytes were copied inside the
/// frame, with how far it is by bytes and Cancel) and attaches them, as
/// one undoable step (the copies stay). Canceled, the module is as it was
/// and nothing of the copy is left in the user folder (each file was
/// written beside its place, and is moved there only once all are); a
/// Cancel that comes as the last is written is too late, and they are
/// attached.
fn attach(app: &mut Moonglow, draft: &AttachDraft) {
    let draft = draft.clone();
    let copying = draft.clone();
    app.start_module_job_to_its_end(
        ATTACH,
        move |cx| {
            cx.progress.say("Copying into the user folder");
            let progress = cx.progress.clone();
            mg_module::attach::copy_with(
                &copying.placements,
                copying.replace,
                move |done, total| crate::hak_view::written(&progress, done, total),
            )
        },
        move |app, copied| match copied {
            Ok(Some(copied)) => attached(app, &draft, copied),
            Ok(None) => app.log.info(format!("{ATTACH}: canceled, nothing was copied")),
            Err(e) => app.log.error(format!("{ATTACH}: {e}")),
        },
    );
}

/// The files copied: the module's hak list and talk table set, as one
/// undoable step.
fn attached(app: &mut Moonglow, draft: &AttachDraft, copied: usize) {
    let Some(ws) = &mut app.ws else { return };
    let Ok(info) = ws.doc(&info_key()) else { return };
    let haks: Vec<String> =
        draft.placements.iter().filter(|p| !p.is_tlk).map(|p| p.name.clone()).collect();
    let mut edits = Vec::new();
    if !haks.is_empty() {
        edits.push(Edit::SetField {
            key: info_key(),
            path: GffPath::root(),
            label: ifo::MOD_HAK_LIST.label.to_string(),
            value: Some(mg_module::attach::hak_list(&info.root, &haks)),
        });
    }
    if let Some(t) = draft.placements.iter().find(|p| p.is_tlk) {
        edits.push(Edit::SetField {
            key: info_key(),
            path: GffPath::root(),
            label: ifo::MOD_CUSTOM_TLK.label.to_string(),
            value: Some(ExoString(mg_resman::file_name_bytes(&t.name)).into_value()),
        });
    }
    app.log.info(format!("Copied {copied} files into the user folder"));
    app.actions.push(Action::Apply(Command::new("Add haks and talk table", edits)));
}

/// The id of the haks in use as one widget to the keyboard.
fn haks_keys_id() -> egui::Id {
    egui::Id::unique("ifo-haks-keys")
}

#[cfg(test)]
mod tests {
    /// Rows chosen move together to stand before another, in their order.
    #[test]
    fn chosen_rows_move_together() {
        use std::collections::BTreeSet;
        let set = |rows: &[usize]| rows.iter().copied().collect::<BTreeSet<usize>>();
        // One row up, down, to the top and to the end.
        assert_eq!(super::moved(4, &set(&[2]), 1), (vec![0, 2, 1, 3], set(&[1])));
        assert_eq!(super::moved(4, &set(&[1]), 3), (vec![0, 2, 1, 3], set(&[2])));
        assert_eq!(super::moved(4, &set(&[3]), 0), (vec![3, 0, 1, 2], set(&[0])));
        assert_eq!(super::moved(4, &set(&[0]), 4), (vec![1, 2, 3, 0], set(&[3])));
        // Two that are apart: together, where they are let go.
        assert_eq!(super::moved(5, &set(&[0, 3]), 2), (vec![1, 0, 3, 2, 4], set(&[1, 2])));
        // Let go on itself: as it was.
        assert_eq!(super::moved(4, &set(&[1, 2]), 2).0, [0, 1, 2, 3]);
        assert_eq!(super::moved(4, &set(&[1]), 1).0, [0, 1, 2, 3]);
        assert_eq!(super::moved(4, &set(&[1]), 2).0, [0, 1, 2, 3]);
    }

    /// A row dragged near an edge of the list scrolls it that way, faster
    /// the nearer and past it, up to a most.
    #[test]
    fn a_drag_near_an_edge_scrolls() {
        let seen = egui::Rangef::new(100.0, 400.0);
        let speed = |y| super::edge_scroll(seen, y, 20.0);
        assert_eq!(speed(250.0), 0.0, "in the middle");
        assert_eq!(speed(120.0), 0.0, "a row from the top");
        assert!(speed(110.0) > 0.0, "near the top: up");
        assert!(speed(395.0) < 0.0, "near the bottom: down");
        assert!(speed(100.0) > speed(110.0), "faster at the edge");
        assert!(speed(60.0) > speed(100.0), "and past it");
        assert_eq!(speed(0.0), speed(-500.0), "up to a most");
        assert_eq!(speed(395.0), -speed(105.0));
    }

    /// The hak folders are listed for Custom Content once a couple of
    /// seconds, not every frame: a hak copied in shows then.
    #[test]
    fn the_hak_folders_are_read_again_after_a_while() {
        let dir = mg_testkit::scratch_dir("ui-hak-folders");
        let user = dir.join("user");
        std::fs::create_dir_all(user.join("hak")).unwrap();
        std::fs::write(user.join("hak/first.hak"), "").unwrap();
        let mut app = crate::Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        assert!(super::haks_on_disk(&mut app, 0.0).is_none(), "no install");
        app.install = Some(mg_resman::GameInstall::new(dir.join("game"), Some(user.clone()), "en"));
        let listed =
            |app: &mut crate::Moonglow, now| super::haks_on_disk(app, now).unwrap().to_vec();
        assert_eq!(listed(&mut app, 1.0), ["first"]);
        std::fs::write(user.join("hak/second.hak"), "").unwrap();
        assert_eq!(listed(&mut app, 2.5), ["first"], "kept a while");
        assert_eq!(listed(&mut app, 3.0), ["first", "second"]);
    }
}
