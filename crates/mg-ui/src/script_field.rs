//! Script fields, as Aurora has them (builders' request, 5.13.0): a name
//! typed in a box whose drop list offers the module's and its haks'
//! scripts, narrowed as the name is typed; "…" opens Select Resource
//! (Resources to Show, Resource Name, Name Filter); Edit opens the script,
//! or, with the field empty, an untitled one whose Save asks its name and
//! fills the field. Edit on a game's or a hak's script warns first that
//! the module's copy will take its place, then opens it to be edited.
//!
//! Every host of a script field draws it through [`script_field`]: the
//! blueprint and object forms (`Form::script`: area and module events,
//! the Scripts pages, traps) and the conversation editor (a line's Action
//! and condition, the conversation's end scripts).
//!
//! Where Moonglow's list differs from Aurora's (said in the manual,
//! Scripts): Aurora's lists every script there is, the game's too, and
//! completes the name typed without narrowing the list; Moonglow's lists
//! the module's and its haks' scripts alone (`.nss`; a name of a compiled
//! script alone may still be typed) and narrows as the name is typed.

use std::sync::Arc;

use egui::Ui;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit, GffPath};
use mg_gff::Value;
use mg_resman::ResKey;

use crate::script_tools::{ScriptFrom, ScriptsShown};
use crate::script_view::{NEW_CONDITION, NEW_SCRIPT, ScriptBuffer, ScriptSave};
use crate::{Action, Moonglow, Tab};

/// How many names the drop list shows at once (Aurora's 8).
pub const DROP_ROWS: usize = 8;

/// The drop arrow's name (for the accessibility tree).
pub const SHOW_LIST: &str = "Show the scripts";

/// Edit's tip with the field empty.
pub const EDIT_NEW_TIP: &str = "Write a new script for this event";

/// What a script field gave this frame.
#[derive(Debug, Default)]
pub(crate) struct Field {
    /// A name taken: typed, chosen in the drop list or in Select Resource
    /// (`ResRef::EMPTY`: cleared).
    pub picked: Option<ResRef>,
    /// Edit clicked: the name in the field, `ResRef::EMPTY` for none (an
    /// untitled script: [`Moonglow::open_untitled_script`]).
    pub edit: Option<ResRef>,
}

/// The drop list's state, kept in the field's memory between frames.
#[derive(Debug, Clone, Default)]
struct Drop {
    open: bool,
    /// Narrowed by what is typed (opened by typing), or the whole list
    /// (opened by the arrow or Down).
    narrowed: bool,
    /// The row the keys moved to.
    highlighted: Option<usize>,
    /// The first row in sight, which the keys keep the highlight within.
    top: usize,
    /// Scrolled to `top` in the next frame.
    scroll: bool,
    /// The field's place, drawn last frame: where the list hangs.
    field: Option<egui::Rect>,
    /// The rows narrowed, and the names and the text typed they were made
    /// of: made again as either changes, not at each frame. (The names
    /// held, so that a new list is never at the old one's address.)
    kept: Option<(Names, String, Names)>,
}

/// A drop list's names, shared.
type Names = Arc<Vec<ResRef>>;

/// Where a drop list open in the frame before says so: an Escape then
/// is the list's, not the window's it is in ([`drop_open_now`]).
fn open_id() -> egui::Id {
    egui::Id::unique("script-drop-open")
}

/// Whether a script field's drop list was open in the frame before: the
/// window it is in leaves this frame's Escape to it (as to a popup).
pub(crate) fn drop_open_now(ctx: &egui::Context) -> bool {
    let at = ctx.data(|d| d.get_temp::<u64>(open_id()));
    at.is_some_and(|at| at + 1 >= ctx.cumulative_pass_nr())
}

/// A script field: the name in a box with a drop arrow, "…" (Select
/// Resource) and Edit. `id` is the box's (a host may give it the
/// keyboard), `current` the field's value; the box is as wide as a resref
/// field's ([`crate::widgets::resref_box_width`]).
pub(crate) fn script_field(
    app: &mut Moonglow,
    ui: &mut Ui,
    id: egui::Id,
    current: ResRef,
) -> Field {
    // (Edit after the box and "…", not in a row with them: where a host's
    // row wraps, in a narrow dock, Edit goes onto the next line.)
    let mut out = ui.horizontal(|ui| draw(app, ui, id, current)).inner;
    // Edit: the name typed (taken as the click leaves the box), or a new
    // script with none.
    let name =
        app.buffers.get(&id).and_then(|b| ResRef::from_str(b.trim()).ok()).unwrap_or(current);
    let key = ResKey::new(name, ResType::NSS);
    let found = || {
        app.ws.as_ref().is_some_and(|w| w.module.contains(&key))
            || app.game.as_deref().is_some_and(|g| g.resman.contains(&key))
    };
    let can = app.ws.is_some() && !mg_uikit::is_read_only(ui);
    let r = ui.add_enabled(can || !name.is_empty(), egui::Button::new("Edit").small());
    let r = if name.is_empty() {
        r.on_hover_text(EDIT_NEW_TIP)
    } else if found() {
        r
    } else {
        r.on_hover_text(format!("Choose Edit to create the missing script '{name}' in this module"))
    };
    if r.clicked() {
        out.edit = Some(name);
    }
    out
}

fn draw(app: &mut Moonglow, ui: &mut Ui, id: egui::Id, current: ResRef) -> Field {
    let width = crate::widgets::resref_box_width(ui);
    let mut out = Field { picked: app.take_pick(id).filter(|r| *r != current), edit: None };
    let shown = current.to_string();
    let drop_id = id.with("script-drop");
    let mut drop: Drop = ui.data(|d| d.get_temp(drop_id)).unwrap_or_default();
    let focused = ui.memory(|m| m.has_focus(id));
    let typed_now = app.buffers.get(&id).cloned().unwrap_or_else(|| shown.clone());
    let names = if drop.open { app.script_names() } else { Arc::default() };
    let rows = rows_of(&mut drop, &names, &typed_now);
    if drop.open && rows.is_empty() && drop.narrowed {
        drop.open = false;
    }

    // The list's keys, before the box sees them: Down opens it or moves,
    // Up moves, Enter takes the row moved to, Escape closes it.
    let mut take: Option<ResRef> = None;
    if focused {
        let key = |k| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
        if !drop.open {
            if key(egui::Key::ArrowDown) {
                drop = Drop { open: true, field: drop.field, ..Default::default() };
            }
        } else {
            let last = rows.len().saturating_sub(1);
            if key(egui::Key::ArrowDown) {
                drop.highlighted = Some(drop.highlighted.map_or(0, |h| (h + 1).min(last)));
                drop.scroll = true;
            }
            if key(egui::Key::ArrowUp) {
                drop.highlighted = Some(drop.highlighted.map_or(0, |h| h.saturating_sub(1)));
                drop.scroll = true;
            }
            if let Some(h) = drop.highlighted
                && key(egui::Key::Enter)
            {
                take = rows.get(h).copied();
            }
        }
    }
    // The list itself, under the box as it was last drawn (before the box,
    // so that a row pressed is taken before the box, losing the keyboard to
    // the press, sets what was typed).
    let mut over_list = false;
    if drop.open
        && take.is_none()
        && let Some(at) = drop.field
    {
        let (list, picked) = drop_list(ui, drop_id, at, &rows, &mut drop);
        over_list = list;
        take = take.or(picked);
    }
    if let Some(name) = take {
        app.buffers.insert(id, name.to_string());
        out.picked = Some(name).filter(|r| *r != current);
        drop.open = false;
    }

    // The box, with room at its right end for the arrow.
    let arrow = ui.spacing().interact_size.y;
    let end_id = egui::Id::unique(crate::blueprint::FIELD_END_ROOM);
    let was_end = ui.data(|d| d.get_temp::<f32>(end_id));
    ui.data_mut(|d| d.insert_temp(end_id, arrow));
    let (typed, field) =
        crate::widgets::commit_resref_field(&mut app.buffers, ui, id, &shown, width);
    ui.data_mut(|d| {
        if let Some(e) = was_end {
            d.insert_temp(end_id, e);
        } else {
            d.remove::<f32>(end_id);
        }
    });
    if let Some(text) = typed {
        match ResRef::from_str(text.trim()) {
            Ok(v) => out.picked = Some(v).filter(|r| *r != current).or(out.picked),
            Err(e) => app.log.error(e.to_string()),
        }
    }
    if field.changed() {
        drop.open = true;
        drop.narrowed = true;
        drop.highlighted = None;
        drop.top = 0;
        drop.scroll = true;
    }
    let arrow_rect = egui::Rect::from_min_max(
        egui::pos2(field.rect.right() - arrow, field.rect.top()),
        field.rect.right_bottom(),
    );
    let arrow_r = ui
        .interact(arrow_rect, id.with("script-drop-arrow"), egui::Sense::click())
        .on_hover_text("The module's and its haks' scripts");
    arrow_r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, SHOW_LIST));
    let look = *ui.style().interact(&arrow_r);
    mg_uikit::combo_icon(ui, arrow_rect, &look, drop.open);
    if arrow_r.clicked() {
        drop = Drop { open: !drop.open, field: drop.field, ..Default::default() };
        ui.memory_mut(|m| m.request_focus(id));
    }
    // (Closed by a press elsewhere, or the keyboard gone elsewhere: an
    // Escape takes it from the box, and `drop_open_now` keeps the
    // window's Escape from that one.)
    let pressed = ui.input(|i| i.pointer.any_pressed());
    let on_field = field.contains_pointer() || arrow_r.contains_pointer();
    if drop.open && pressed && !on_field && !over_list {
        drop.open = false;
    }
    if drop.open && !field.has_focus() && !arrow_r.clicked() && !over_list {
        drop.open = false;
    }
    drop.field = Some(field.rect);
    if !drop.open {
        drop.kept = None;
    }
    if drop.open {
        let pass = ui.ctx().cumulative_pass_nr();
        ui.data_mut(|d| d.insert_temp(open_id(), pass));
    }
    ui.data_mut(|d| d.insert_temp(drop_id, drop));

    // "…": Select Resource.
    let side = ui.spacing().interact_size.y;
    let dots = ui
        .add(egui::Button::new("…").min_size(egui::vec2(side, side)))
        .on_hover_text("Select a script");
    if dots.clicked() {
        let name = app.buffers.get(&id).cloned().unwrap_or(shown);
        app.open_script_picker(Purpose::Select(id), name.trim());
    }

    out
}

/// The names of `names` that begin with `typed` (case aside).
fn narrowed(names: &[ResRef], typed: &str) -> Vec<ResRef> {
    let typed = typed.trim();
    names.iter().filter(|n| begins_with(n.as_bytes(), typed)).copied().collect()
}

/// Whether a name (`name`, its bytes) begins with `typed`, case aside:
/// the drop list's narrowing and Select Resource's Resource Name.
fn begins_with(name: &[u8], typed: &str) -> bool {
    name.get(..typed.len()).is_some_and(|start| start.eq_ignore_ascii_case(typed.as_bytes()))
}

/// The drop list's rows: every name, or ([`Drop::narrowed`]) those that
/// begin with what is typed, kept in `drop` while neither changes.
fn rows_of(drop: &mut Drop, names: &Names, typed: &str) -> Names {
    // (Closed, its names are none.)
    if !drop.open || !drop.narrowed {
        return names.clone();
    }
    let typed = typed.trim();
    if let Some((n, t, rows)) = &drop.kept
        && Arc::ptr_eq(n, names)
        && t == typed
    {
        return rows.clone();
    }
    let rows = Arc::new(narrowed(names, typed));
    drop.kept = Some((names.clone(), typed.to_string(), rows.clone()));
    rows
}

/// The drop list under the box (`at`): [`DROP_ROWS`] rows high,
/// scrolling past them. Whether the pointer is over it, and the row
/// pressed.
fn drop_list(
    ui: &Ui,
    id: egui::Id,
    at: egui::Rect,
    rows: &[ResRef],
    drop: &mut Drop,
) -> (bool, Option<ResRef>) {
    let mut picked = None;
    let area = egui::Area::new(id.with("list"))
        .order(egui::Order::Foreground)
        .fixed_pos(at.left_bottom())
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(at.width().max(160.0));
                mg_uikit::list_rows(ui);
                let (_, pitch) = mg_uikit::row_metrics(ui);
                if let Some(h) = drop.highlighted {
                    if h < drop.top {
                        drop.top = h;
                    } else if h >= drop.top + DROP_ROWS {
                        drop.top = h + 1 - DROP_ROWS;
                    }
                }
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt(id.with("scroll"))
                    .max_height(pitch * DROP_ROWS as f32)
                    .auto_shrink([false, true]);
                if std::mem::take(&mut drop.scroll) {
                    scroll = scroll.vertical_scroll_offset(pitch * drop.top as f32);
                }
                let pressed = ui.input(|i| i.pointer.primary_pressed());
                let shown = mg_uikit::show_rows(scroll, ui, rows.len(), |ui, range| {
                    // (Each row across the list, its name at the left.)
                    let across = egui::Layout::top_down_justified(egui::Align::LEFT);
                    ui.with_layout(across, |ui| {
                        for i in range {
                            let row = egui::Button::selectable(
                                drop.highlighted == Some(i),
                                rows[i].to_string(),
                            )
                            .min_size(egui::vec2(0.0, mg_uikit::row_height(ui)));
                            let r = ui.add(row);
                            if r.hovered() && pressed {
                                picked = Some(rows[i]);
                            }
                        }
                    });
                });
                // (Scrolled by the wheel: the keys go on from what is in
                // sight.)
                drop.top = (shown.state.clamped_offset().y / pitch.max(1.0)).round() as usize;
            });
        });
    (area.response.contains_pointer(), picked)
}

/// What Select Resource is open for.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Purpose {
    /// A script field's "…": the name chosen goes to the field `id`.
    Select(egui::Id),
    /// An untitled script's Save (Save Resource): the name it is saved
    /// as, then `then` (Save, Compile, To Scratch); `close`: its tab
    /// closes once saved (the closing question's Save).
    Save { untitled: ResKey, then: ScriptSave, close: bool },
}

/// Select Resource for scripts (Aurora's `TdlgResOpen`), or Save Resource
/// for an untitled script: the scripts listed, which of them to show (it
/// opens on the module's alone every time), a name typed (narrowing the
/// list to the names it begins), and a Name Filter (`rrf_nss.2da`'s rows,
/// the module's own table first).
#[derive(Debug, Clone)]
pub struct ScriptPicker {
    pub(crate) purpose: Purpose,
    pub shown: ScriptsShown,
    pub name: String,
    /// The Name Filter's row chosen (0: the blank row).
    pub filter: usize,
    /// The Name Filter's rows: (label, filter).
    pub filters: Vec<(String, String)>,
    pub(crate) scripts: Vec<(ResKey, ScriptFrom)>,
    pub selected: Option<ResRef>,
    /// What is listed, and what it was made for.
    listed: Vec<ResRef>,
    listed_for: Option<(ScriptsShown, usize, String)>,
    /// The name's text selected as it opens.
    select_name: bool,
    /// A name of a script open with unsaved changes in another editor,
    /// asked about: Save Resource's button then says Replace, and a second
    /// press replaces them (review 5.16 SC1).
    pub confirm: Option<ResRef>,
}

impl ScriptPicker {
    /// The names listed now.
    pub fn listed(&mut self) -> &[ResRef] {
        let now = (self.shown, self.filter, self.name.trim().to_ascii_lowercase());
        if self.listed_for.as_ref() != Some(&now) {
            let filter = self.filter.checked_sub(1).and_then(|i| self.filters.get(i));
            let (shown, typed) = (self.shown, &now.2);
            self.listed = (self.scripts.iter())
                .filter(|(_, from)| match shown {
                    ScriptsShown::All => true,
                    ScriptsShown::Module => *from == ScriptFrom::Module,
                    ScriptsShown::Haks => *from == ScriptFrom::Hak,
                })
                .map(|(k, _)| k.resref)
                .filter(|r| {
                    let name = match r.as_str() {
                        Some(s) => std::borrow::Cow::Borrowed(s),
                        None => std::borrow::Cow::Owned(r.to_string()),
                    };
                    begins_with(name.as_bytes(), typed)
                        && filter.is_none_or(|(_, f)| mg_resman::name_filter_takes(&name, f))
                })
                .collect();
            self.listed_for = Some(now);
        }
        &self.listed
    }
}

/// The Name Filter's rows: `rrf_nss.2da`'s `Label` and `Filter`, from the
/// module's own table, else the one the game loads (a hak's, else its
/// own).
pub fn name_filters(app: &Moonglow) -> Vec<(String, String)> {
    let Some(key) = ResKey::parse("rrf_nss", ResType::TWODA) else { return Vec::new() };
    let own = app.ws.as_ref().and_then(|ws| ws.module.get(&key).map(<[u8]>::to_vec));
    let bytes = own.or_else(|| app.game.as_deref()?.resman.get(&key).ok().map(|b| b.into_owned()));
    let Some(table) =
        bytes.and_then(|b| mg_2da::TwoDa::parse(&b, mg_core::Codepage::default()).ok())
    else {
        return Vec::new();
    };
    (0..table.len())
        .filter_map(|r| {
            let label = table.get(r, "Label")?.trim();
            let filter = table.get(r, "Filter")?.trim();
            (!label.is_empty() && !filter.is_empty())
                .then(|| (label.to_string(), filter.to_string()))
        })
        .collect()
}

/// What an untitled script's Save fills: the field its Edit was clicked
/// beside, as it was then.
#[derive(Debug, Clone)]
pub(crate) struct Fill {
    /// The Undo line's name ("OnEnter script").
    pub what: String,
    pub label: String,
    /// Each object the field is set on: its document and place.
    pub targets: Vec<(ResKey, GffPath)>,
    /// What each document's lists had been rewritten to
    /// ([`mg_edit::Workspace::rewrites`]): an object held by its place in a
    /// list is another once they move.
    rewrites: Vec<u64>,
    /// The field's value on each then.
    was: Vec<ResRef>,
}

impl Fill {
    pub(crate) fn new(
        app: &mut Moonglow,
        what: &str,
        label: &str,
        targets: Vec<(ResKey, GffPath)>,
    ) -> Fill {
        let (rewrites, was) = (targets.iter())
            .map(|(k, path)| {
                let Some(ws) = app.ws.as_mut() else { return (0, ResRef::EMPTY) };
                let value = ws.doc(k).ok().and_then(|d| path.get(&d.root)?.resref(label));
                (ws.rewrites(k), value.unwrap_or(ResRef::EMPTY))
            })
            .unzip();
        Fill { what: what.to_string(), label: label.to_string(), targets, rewrites, was }
    }

    /// Whether every object is still where it was, its field as it was.
    fn holds(&self, app: &mut Moonglow) -> bool {
        let Some(ws) = app.ws.as_mut() else { return false };
        let then = self.targets.iter().zip(self.rewrites.iter().zip(&self.was));
        then.into_iter().all(|((key, path), (rewrites, was))| {
            ws.rewrites(key) == *rewrites
                && ws
                    .doc(key)
                    .ok()
                    .and_then(|d| path.get(&d.root))
                    .is_some_and(|s| s.resref(&self.label).unwrap_or(ResRef::EMPTY) == *was)
        })
    }
}

/// An untitled script's editor: what its Save fills, where it was opened
/// from a field.
#[derive(Debug, Clone, Default)]
pub(crate) struct Untitled {
    pub fill: Option<Fill>,
    /// Its tab was seen open (until then, its editor is kept though no
    /// tab shows it).
    pub shown: bool,
}

/// [`Moonglow::script_names`] kept: the names, and the workspace's
/// identity and revision, the resman's layer count and the load order's
/// changes ([`Moonglow::load_order`]: Reload Resources reads a hak again
/// in place) they were made for.
pub(crate) type NamesKept = ((u64, u64, usize, u64), std::sync::Arc<Vec<ResRef>>);

impl Moonglow {
    /// The drop lists' names: the module's scripts and its haks' (`.nss`),
    /// sorted; made again when the module or the haks change.
    pub(crate) fn script_names(&mut self) -> std::sync::Arc<Vec<ResRef>> {
        let layers = self.game.as_deref().map_or(0, |g| g.resman.layers().len());
        let stamp = (
            self.ws.as_ref().map_or(0, |ws| ws.identity()),
            self.ws.as_ref().map_or(0, |ws| ws.revision()),
            layers,
            self.load_order,
        );
        if let Some((s, names)) = &self.script_names
            && *s == stamp
        {
            return names.clone();
        }
        let mut names: Vec<ResRef> = Vec::new();
        if let Some(ws) = &self.ws {
            names.extend(ws.module.keys_of(ResType::NSS).map(|k| k.resref));
        }
        if let Some(game) = self.game.as_deref() {
            names.extend(
                (game.resman.keys_where(|l| l.label.starts_with("hak:")))
                    .filter(|(_, k)| k.restype == ResType::NSS)
                    .map(|(_, k)| k.resref),
            );
        }
        names.sort_by_key(|r| r.to_string());
        names.dedup();
        let names = std::sync::Arc::new(names);
        self.script_names = Some((stamp, names.clone()));
        names
    }

    /// Opens Select Resource (or, for an untitled script's Save, Save
    /// Resource) on the module's scripts, with `name` typed.
    pub(crate) fn open_script_picker(&mut self, purpose: Purpose, name: &str) {
        let scripts = crate::script_view::every_script(self);
        let filters = name_filters(self);
        self.script_picker = Some(ScriptPicker {
            purpose,
            shown: ScriptsShown::Module,
            name: name.to_string(),
            filter: 0,
            filters,
            scripts,
            selected: None,
            listed: Vec::new(),
            listed_for: None,
            select_name: true,
            confirm: None,
        });
    }

    /// Edit beside an empty script field: a new script in the editor,
    /// untitled (`untitled000`, the first number free), not yet the
    /// module's; its Save asks its name ([`Purpose::Save`]) and then fills
    /// the field (`fill`).
    pub(crate) fn open_untitled_script(
        &mut self,
        fill: Option<Fill>,
        condition: bool,
    ) -> Option<ResKey> {
        let taken = |app: &Moonglow, key: &ResKey| {
            app.scripts.contains_key(key)
                || app.ws.as_ref().is_some_and(|ws| ws.module.contains(key))
                || app.game.as_deref().is_some_and(|g| g.resman.contains(key))
        };
        let key = (0..1000)
            .filter_map(|n| ResKey::parse(&format!("untitled{n:03}"), ResType::NSS))
            .find(|k| !taken(self, k))?;
        let text = if condition { NEW_CONDITION } else { NEW_SCRIPT };
        let mut buffer = ScriptBuffer::read(text.as_bytes(), (0, 0, 0));
        buffer.untitled = true;
        self.scripts.insert(key, buffer);
        self.untitled.insert(key, Untitled { fill, shown: false });
        self.actions.push(Action::OpenTab(Tab::Script(key)));
        Some(key)
    }

    /// Tools › Script Editor: an untitled script in the editor. One it
    /// opened and nothing was typed in is shown again, not another made.
    pub(crate) fn open_script_editor(&mut self) {
        let unused = (self.untitled.iter())
            .find(|(k, u)| u.fill.is_none() && self.scripts.get(k).is_some_and(|b| !b.is_dirty()))
            .map(|(k, _)| *k);
        let key = match unused {
            Some(key) => {
                self.actions.push(Action::OpenTab(Tab::Script(key)));
                Some(key)
            }
            None => self.open_untitled_script(None, false),
        };
        // (The keys are the editor's, on the empty line in `main`.)
        if let Some((key, buf)) = key.and_then(|k| Some((k, self.scripts.get(&k)?))) {
            self.script_tools.jump = Some((key, crate::script_tools::line_start(&buf.text, 2)));
        }
    }

    /// The untitled scripts in editors, by name (for tests).
    #[doc(hidden)]
    pub fn untitled_scripts(&self) -> Vec<ResKey> {
        let mut keys: Vec<ResKey> =
            self.scripts.iter().filter(|(_, b)| b.untitled).map(|(k, _)| *k).collect();
        keys.sort_by_key(|k| k.to_string());
        keys
    }

    /// Whether `key` is a game's or a hak's script open to be edited and
    /// not yet the module's (for tests).
    #[doc(hidden)]
    pub fn editing_game_script(&self, key: &ResKey) -> bool {
        self.scripts.get(key).is_some_and(|b| b.from_game)
    }

    /// An untitled script saved as `name` (Save Resource): put into the
    /// module (an Undo step), its editor and tab moved to the name, then
    /// compiled as `then` and the options say, and its field filled (a
    /// second step), where the object is still where it was and the field
    /// as it was; else the log says the field was left.
    pub(crate) fn save_untitled_as(
        &mut self,
        untitled: ResKey,
        name: ResRef,
        then: ScriptSave,
        close: bool,
    ) {
        let key = ResKey::new(name, ResType::NSS);
        let Some(mut buffer) = self.scripts.remove(&untitled) else { return };
        let info = self.untitled.remove(&untitled).unwrap_or_default();
        buffer.untitled = false;
        let data = buffer.mark_saved();
        if let Some(w) = buffer.unwritable(key) {
            self.log.warn(w);
        }
        let cmd = Command::new(
            format!("New script {key}"),
            vec![Edit::SetResource { key, data: Some(data) }],
        );
        if let Err(e) = self.apply(cmd) {
            // (Not saved: it stays untitled, as it was.)
            buffer.untitled = true;
            self.scripts.insert(untitled, buffer);
            self.untitled.insert(untitled, info);
            self.log.error(e.to_string());
            return;
        }
        // (The script open in another editor gives way: one tab of it,
        // the one saved. Its unsaved changes were asked about.)
        if self.scripts.insert(key, buffer).is_some()
            && let Some(path) = self.dock.find_tab(&Tab::Script(key))
        {
            self.dock.remove_tab(path);
        }
        for (_, tab) in self.dock.iter_all_tabs_mut() {
            if *tab == Tab::Script(untitled) {
                *tab = Tab::Script(key);
            }
        }
        match then {
            ScriptSave::Save if !self.settings.auto_compile => {
                self.script_tools.saved_not_compiled(key)
            }
            ScriptSave::ToScratch => crate::script_view::save_script(self, key, then),
            _ => crate::script_view::save_script(self, key, ScriptSave::Compile),
        }
        if let Some(fill) = info.fill {
            if fill.holds(self) {
                let edits = (fill.targets.iter())
                    .map(|(k, path)| Edit::SetField {
                        key: *k,
                        path: path.clone(),
                        label: fill.label.clone(),
                        value: Some(Value::resref(name)),
                    })
                    .collect();
                if let Err(e) = self.apply(Command::new(fill.what.clone(), edits)) {
                    self.log.error(e.to_string());
                }
            } else {
                self.log.warn(format!(
                    "Saved {key}, but the {} field it was written for is gone or was changed: \
                     it was left as it is",
                    fill.label
                ));
            }
        }
        if close {
            self.actions.push(Action::CloseTab(Tab::Script(key)));
        }
    }

    /// Edit beside a game's or a hak's script: Options › Script Editor
    /// warns first (the module's copy will take its place once saved);
    /// then it opens to be edited.
    pub(crate) fn edit_game_script(&mut self, key: ResKey) {
        if self.scripts.contains_key(&key) {
            self.actions.push(Action::OpenTab(Tab::Script(key)));
        } else if self.settings.no_game_script_warning {
            self.open_game_script(key);
        } else {
            self.game_script_ask = Some(key);
        }
    }

    /// A game's or a hak's script in the editor, to be edited: its Save
    /// puts it into the module, whose copy the game then uses.
    pub(crate) fn open_game_script(&mut self, key: ResKey) {
        if !self.scripts.contains_key(&key) {
            let Some(bytes) = self.game.as_deref().and_then(|g| g.resman.get(&key).ok()) else {
                self.log.warn(format!("Could not read {key} from the game"));
                return;
            };
            let mut buffer = ScriptBuffer::read(&bytes, (0, 0, 0));
            buffer.from_game = true;
            self.scripts.insert(key, buffer);
        }
        self.actions.push(Action::OpenTab(Tab::Script(key)));
    }
}

/// What the warning says of a script the module would take the place of.
pub fn game_script_warning(app: &Moonglow, key: &ResKey) -> String {
    let hak = (app.game.as_deref())
        .and_then(|g| g.resman.origin(key))
        .and_then(|o| o.strip_prefix("hak:"))
        .map(str::to_string);
    match hak {
        Some(hak) => format!(
            "{key} is a script of the hak {hak}. Saved, it becomes the module's own, which the \
             game then uses in place of the hak's."
        ),
        None => format!(
            "The file {key} already exists as a standard game resource. If you save it, then \
             this module will use your modified version instead of the global one."
        ),
    }
}

/// Select Resource (or Save Resource) and the game script's warning.
pub(crate) fn windows(app: &mut Moonglow, ctx: &egui::Context) {
    picker_window(app, ctx);
    warning_window(app, ctx);
}

fn warning_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(key) = app.game_script_ask else { return };
    let text = game_script_warning(app, &key);
    let never_id = egui::Id::unique("game-script-never-warn");
    let (never, tip) = crate::widgets::always_now(ctx, never_id, OPTIONS_AT);
    let footed = crate::widgets::modal(ctx, "Game Script").show_foot(ctx, |ui| {
        crate::widgets::fit_min_width(ui, 420.0);
        ui.add(egui::Label::new(text).wrap());
        let foot = crate::widgets::Foot::new()
            .check("Never warn again", never, Some(tip))
            .main("OK", true)
            .main_on_escape();
        ((), foot)
    });
    let Some(f) = footed else { return };
    let never = crate::widgets::always_kept(ctx, never_id, f.pressed.checked);
    if f.pressed.main() || f.pressed.cancelled() {
        if never {
            app.settings.no_game_script_warning = true;
        }
        app.game_script_ask = None;
        app.open_game_script(key);
    }
}

/// Where the warning is turned back on.
const OPTIONS_AT: &str = "Tools › Options › Script Editor";

fn picker_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut p) = app.script_picker.take() else { return };
    let saving = matches!(p.purpose, Purpose::Save { .. });
    let (title, button) =
        if saving { ("Save Resource", "Save") } else { ("Select Resource", "Open") };
    let module = app.ws.as_ref().map(|w| &w.module);
    // (A script of this name open in another editor with unsaved changes:
    // asked first, the button saying Replace once asked.)
    let unsaved = |app: &Moonglow, r: ResRef| {
        let b = app.scripts.get(&ResKey::new(r, ResType::NSS));
        b.is_some_and(|b| !b.untitled && b.is_dirty())
    };
    let mut target = None;
    let mut double_clicked = false;
    let footed = crate::widgets::modal(ctx, title).id(egui::Id::unique("script-picker")).show_foot(
        ctx,
        |ui| {
            let count = p.listed().len();
            ui.horizontal(|ui| {
                ui.label("List of game resources");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let n = if count == 1 {
                        "1 resource".to_string()
                    } else {
                        format!("{count} resources")
                    };
                    ui.weak(n);
                });
            });
            // (Down and Up move the selection while the name is typed.)
            let mut moved: isize = 0;
            for (key, by) in [(egui::Key::ArrowDown, 1), (egui::Key::ArrowUp, -1)] {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                    moved += by;
                }
            }
            if moved != 0 && count > 0 {
                let at = p.selected.and_then(|s| p.listed.iter().position(|r| *r == s));
                let to = match at {
                    Some(a) => (a as isize + moved).clamp(0, count as isize - 1) as usize,
                    None => 0,
                };
                p.selected = p.listed.get(to).copied();
            }
            let mut picked_row = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                let area =
                    egui::ScrollArea::vertical().max_height(280.0).auto_shrink([false, false]);
                let selected = p.selected;
                let rows = &p.listed;
                mg_uikit::show_rows(area, ui, rows.len(), |ui, range| {
                    ui.set_width(ui.available_width().max(360.0));
                    // (Each row across the list, its name at the left.)
                    let across = egui::Layout::top_down_justified(egui::Align::LEFT);
                    ui.with_layout(across, |ui| {
                        for r in &rows[range] {
                            let row = egui::Button::selectable(selected == Some(*r), r.to_string())
                                .min_size(egui::vec2(0.0, mg_uikit::row_height(ui)));
                            let row = ui.add(row);
                            if moved != 0 && selected == Some(*r) {
                                row.scroll_to_me(None);
                            }
                            if row.clicked() {
                                picked_row = Some((*r, false));
                            }
                            if row.double_clicked() {
                                picked_row = Some((*r, true));
                            }
                        }
                    });
                });
            });
            if let Some((r, take)) = picked_row {
                p.selected = Some(r);
                double_clicked = take;
            }
            ui.add_space(4.0);
            // (Side by side, as Aurora's; one above the other where the
            // window is too narrow for both.)
            let side_by_side = ui.ctx().content_rect().width() >= 560.0;
            let layout = match side_by_side {
                true => egui::Layout::left_to_right(egui::Align::Min),
                false => egui::Layout::top_down(egui::Align::Min),
            };
            ui.with_layout(layout, |ui| {
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Resources to show");
                    for (shown, label) in [
                        (ScriptsShown::All, "All resources"),
                        (ScriptsShown::Module, "Module only"),
                        (ScriptsShown::Haks, "Haks only"),
                    ] {
                        if ui.radio_value(&mut p.shown, shown, label).changed() {
                            p.selected = None;
                        }
                    }
                });
                ui.add_space(12.0);
                egui::Grid::new("script-picker-grid").num_columns(2).spacing([8.0, 4.0]).show(
                    ui,
                    |ui| {
                        crate::widgets::field_label(ui, "Resource name");
                        let name_id = egui::Id::unique("script-picker-name");
                        let field = ui.add(
                            mg_uikit::text_field(&mut crate::widgets::ResRefText(&mut p.name))
                                .id(name_id)
                                .desired_width(180.0),
                        );
                        crate::widgets::labelled_by_its_label(ui.ctx(), name_id);
                        if std::mem::take(&mut p.select_name) {
                            field.request_focus();
                            let mut state =
                                egui::TextEdit::load_state(ui.ctx(), name_id).unwrap_or_default();
                            let all = egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(p.name.chars().count()),
                            );
                            state.cursor.set_char_range(Some(all));
                            state.store(ui.ctx(), name_id);
                        }
                        if field.changed() {
                            p.selected = None;
                        }
                        ui.end_row();
                        crate::widgets::field_label(ui, "Resources of type");
                        let mut kind = "NWScript Source".to_string();
                        ui.add_enabled(false, mg_uikit::text_field(&mut kind).desired_width(180.0));
                        ui.end_row();
                        crate::widgets::field_label(ui, "Name filter");
                        // (The blank row of Aurora's says so, weak.)
                        let weak = ui.visuals().weak_text_color();
                        let label = |i: usize| -> egui::WidgetText {
                            match i.checked_sub(1).and_then(|i| p.filters.get(i)) {
                                Some((l, _)) => l.clone().into(),
                                None => egui::RichText::new("No filter").color(weak).into(),
                            }
                        };
                        let mut filter = p.filter;
                        let rows: Vec<usize> = (0..=p.filters.len()).collect();
                        crate::widgets::dropdown("script-picker-filter")
                            .width(180.0)
                            .name("Name filter")
                            .selected_text(label(filter))
                            .show_with(
                                ui,
                                &mut filter,
                                || rows.clone(),
                                |ui, filter| {
                                    for &i in &rows {
                                        // (Chosen, its row's own color:
                                        // weak on the highlight is lost.)
                                        let text = match i == 0 && *filter == 0 {
                                            true => "No filter".into(),
                                            false => label(i),
                                        };
                                        ui.selectable_value(filter, i, text);
                                    }
                                },
                            );
                        if filter != p.filter {
                            // (As Aurora: the name typed goes.)
                            p.filter = filter;
                            p.name.clear();
                            p.selected = None;
                        }
                        ui.end_row();
                    },
                );
            });
            // A row takes precedence over the prefix typed to find it.
            // Use the same name for the warning, confirmation and write.
            target = p
                .selected
                .or_else(|| ResRef::from_str(p.name.trim()).ok().filter(|r| !r.is_empty()));
            if p.confirm != target {
                p.confirm = None;
            }
            if let Some(r) = p.confirm.filter(|_| saving) {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("{r}.nss has unsaved changes in another editor. Replace them?"),
                );
            } else if saving
                && let (Some(name), Some(module)) = (target, module)
                && module.contains(&ResKey::new(name, ResType::NSS))
            {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("Save replaces {name}.nss in this module."),
                );
            }
            let button = if saving && p.confirm.is_some() { "Replace" } else { button };
            ((), crate::widgets::Foot::new().main(button, target.is_some()).cancel())
        },
    );
    let accept = double_clicked || footed.as_ref().is_some_and(|f| f.pressed.main());
    let chosen = target.filter(|_| accept);
    let cancelled = footed.as_ref().is_some_and(|f| f.pressed.cancelled());
    match (chosen, &p.purpose) {
        (Some(r), Purpose::Select(id)) => {
            app.picked.insert(*id, r);
        }
        (Some(r), Purpose::Save { .. }) if p.confirm != Some(r) && unsaved(app, r) => {
            p.confirm = Some(r);
            app.script_picker = Some(p);
        }
        (Some(r), Purpose::Save { untitled, then, close }) => {
            app.save_untitled_as(*untitled, r, *then, *close);
        }
        (None, _) if !cancelled => app.script_picker = Some(p),
        (None, _) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_gff::Gff;
    use mg_module::{Module, ModuleLocation};

    /// The drop list's rows are those whose names begin with what is
    /// typed, case aside, kept while the names and the text stay, and
    /// made again as either changes (a Reload Resources gives new names:
    /// the rows follow them).
    #[test]
    fn the_drop_list_keeps_its_rows_until_the_names_or_the_text_change() {
        let refs = |names: &[&str]| -> Arc<Vec<ResRef>> {
            Arc::new(names.iter().map(|n| ResRef::from_str(n).unwrap()).collect())
        };
        let shown = |rows: &Arc<Vec<ResRef>>| -> Vec<String> {
            rows.iter().map(ToString::to_string).collect()
        };
        let names = refs(&["at_end", "nw_a", "NW_b", "x"]);
        let mut drop = Drop { open: true, narrowed: true, ..Default::default() };
        let rows = rows_of(&mut drop, &names, " nW ");
        assert_eq!(shown(&rows), ["nw_a", "NW_b"]);
        assert!(Arc::ptr_eq(&rows, &rows_of(&mut drop, &names, " nW ")), "kept");
        assert_eq!(shown(&rows_of(&mut drop, &names, "nw_a")), ["nw_a"]);
        let reloaded = refs(&["nw_a", "nw_c"]);
        assert_eq!(shown(&rows_of(&mut drop, &reloaded, "nw_a")), ["nw_a"]);
        assert_eq!(shown(&rows_of(&mut drop, &reloaded, "nw")), ["nw_a", "nw_c"]);
        drop.narrowed = false;
        assert!(Arc::ptr_eq(&rows_of(&mut drop, &reloaded, "nw"), &reloaded), "every name");
        assert!(!begins_with(b"nw", "nw_a") && begins_with(b"nw_a", ""));
    }

    /// A module of one area whose GIT has three creatures, tagged a, b
    /// and c, opened.
    fn three_creatures(dir: &str) -> (Moonglow, ResKey) {
        let dir = mg_testkit::scratch_dir(dir);
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        let mut git = Gff::new(*b"GIT ");
        let list: Vec<mg_gff::Struct> = ["a", "b", "c"]
            .into_iter()
            .map(|tag| {
                let mut s = mg_gff::Struct::default();
                s.set("Tag", Value::String(tag.as_bytes().to_vec()));
                s
            })
            .collect();
        git.root.set("Creature List", Value::List(list));
        let key = ResKey::parse("field", ResType::GIT).unwrap();
        m.set(key, git.to_bytes().unwrap());
        m.save_as(&ModuleLocation::Archive(dir.join("m.mod"))).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.open_module(&dir.join("m.mod"));
        (app, key)
    }

    fn death_of(app: &mut Moonglow, key: &ResKey, i: usize) -> (String, String) {
        let doc = app.ws.as_mut().unwrap().doc(key).unwrap();
        let s = &doc.root.list("Creature List").unwrap()[i];
        let tag = s.string("Tag").map(|t| String::from_utf8_lossy(t).into_owned());
        (tag.unwrap_or_default(), s.resref("ScriptDeath").unwrap_or(ResRef::EMPTY).to_string())
    }

    /// An untitled script's Save fills the field of the object its Edit
    /// was clicked for, as one more Undo step.
    #[test]
    fn an_untitled_script_s_save_fills_its_field() {
        let (mut app, git) = three_creatures("ui-sf-fill");
        let path = GffPath::root().item("Creature List", 1);
        let fill = Fill::new(&mut app, "OnDeath script", "ScriptDeath", vec![(git, path)]);
        app.open_untitled_script(Some(fill), false);
        let untitled = app.untitled_scripts()[0];
        let name = ResRef::from_str("mg_died").unwrap();
        app.save_untitled_as(untitled, name, ScriptSave::Save, false);
        assert_eq!(death_of(&mut app, &git, 1), ("b".into(), "mg_died".into()));
        assert_eq!(app.ws.as_ref().unwrap().can_undo(), Some("OnDeath script"));
    }

    /// An object held by its place in a list is another once one before
    /// it is deleted: the field is left alone then, and the log says so;
    /// the script is saved all the same.
    #[test]
    fn an_untitled_script_s_save_leaves_a_field_whose_object_moved() {
        let (mut app, git) = three_creatures("ui-sf-moved");
        let path = GffPath::root().item("Creature List", 1);
        let fill = Fill::new(&mut app, "OnDeath script", "ScriptDeath", vec![(git, path)]);
        app.open_untitled_script(Some(fill), false);
        let untitled = app.untitled_scripts()[0];
        let gone = Edit::RemoveItem {
            key: git,
            path: GffPath::root(),
            list: "Creature List".into(),
            index: 0,
        };
        app.apply(Command::new("Delete a", vec![gone])).unwrap();
        let name = ResRef::from_str("mg_died").unwrap();
        app.save_untitled_as(untitled, name, ScriptSave::Save, false);
        assert_eq!(death_of(&mut app, &git, 1), ("c".into(), String::new()), "not c's");
        assert_eq!(death_of(&mut app, &git, 0), ("b".into(), String::new()));
        let key = ResKey::new(name, ResType::NSS);
        assert!(app.ws.as_ref().unwrap().module.contains(&key), "saved all the same");
        let warned = app.log.entries.iter().any(|(_, m)| m.contains("it was left as it is"));
        assert!(warned, "{:?}", app.log.entries);
    }

    /// A game script that can't be read (no game here) opens nothing,
    /// and the log says why.
    #[test]
    fn a_game_script_not_read_is_logged() {
        let (mut app, _) = three_creatures("ui-sf-unread");
        let key = ResKey::parse("nw_c2_default1", ResType::NSS).unwrap();
        app.open_game_script(key);
        assert!(!app.scripts.contains_key(&key));
        let said = "Could not read nw_c2_default1.nss from the game";
        assert!(app.log.entries.iter().any(|(_, m)| m == said), "{:?}", app.log.entries);
    }

    /// Reload Resources reads a hak again in place (as many layers as
    /// before, the module unchanged): the drop lists take its scripts as
    /// they are now. Review 5.16: SC3.
    #[test]
    fn the_script_names_follow_a_hak_read_again() {
        use mg_resman::{LayerClass, MemContainer, ResMan, priority};
        let hak = |name: &str| {
            let mut layer = MemContainer::new();
            layer.insert(ResKey::parse(name, ResType::NSS).unwrap(), b"void main() {}".to_vec());
            let mut rm = ResMan::new();
            rm.add(priority::HAK, "hak:h", LayerClass::Erf, layer);
            mg_rules::GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
        };
        let (mut app, _) = three_creatures("ui-sf-names-reload");
        app.game = Some(std::sync::Arc::new(hak("old_one")));
        let names = |app: &mut Moonglow| -> Vec<String> {
            app.script_names().iter().map(ToString::to_string).collect()
        };
        assert_eq!(names(&mut app), ["old_one"]);
        // (Read again: the same layers, in place.)
        std::sync::Arc::get_mut(app.game.as_mut().unwrap()).unwrap().resman = hak("new_one").resman;
        app.load_order_changed();
        assert_eq!(names(&mut app), ["new_one"]);
    }
}
