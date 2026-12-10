//! A generic editor for any GFF resource: its field tree with every value
//! editable. The fallback before (and beside) the dedicated editors.
//!
//! A number that is a row of a 2DA (an area's music, a creature's feats,
//! an item's base item, an item property's subtype and value…), a
//! faction or a conversation line's animation is shown with its name
//! beside it, and a list to choose another by name; a talk-table string
//! held as a plain number with its text (`mg_rules::rows::meaning`, which
//! `mg gff --names` reads too).

use std::collections::HashMap;

use egui::Ui;

use mg_edit::{Command, Edit, GffPath, Step};
use mg_gff::{Struct, Value};
use mg_resman::ResKey;
use mg_rules::GameData;
use mg_rules::rows::{Meaning, list_item_name, meaning};

use crate::text::{decode, encode, to_editor, with_edited_text};
use crate::{Action, Moonglow};

struct Ctx<'a> {
    key: ResKey,
    /// The file's type (`GIT `, `UTC `…): what its fields mean.
    file_type: String,
    game: Option<&'a GameData>,
    /// The module's factions' names, by their places (`repute.fac`).
    factions: Vec<String>,
    actions: &'a mut Vec<Action>,
    buffers: &'a mut HashMap<egui::Id, String>,
    /// The project's names for door, placeable, and creature fields
    /// (`[fields.<type>]`), shown beside their GFF labels.
    fields: std::sync::Arc<mg_module::project_file::FieldRules>,
}

/// The labels of the fields and lists a path goes through.
fn labels(path: &GffPath) -> Vec<&str> {
    path.0
        .iter()
        .map(|s| match s {
            Step::Field(l) | Step::Item(l, _) => l.as_str(),
        })
        .collect()
}

/// `n` as a value of `like`'s type, if it fits.
fn of_type(like: &Value, n: i64) -> Option<Value> {
    Some(match like {
        Value::Byte(_) => Value::Byte(u8::try_from(n).ok()?),
        Value::Char(_) => Value::Char(i8::try_from(n).ok()?),
        Value::Word(_) => Value::Word(u16::try_from(n).ok()?),
        Value::Short(_) => Value::Short(i16::try_from(n).ok()?),
        Value::Dword(_) => Value::Dword(u32::try_from(n).ok()?),
        Value::Int(_) => Value::Int(i32::try_from(n).ok()?),
        Value::Dword64(_) => Value::Dword64(u64::try_from(n).ok()?),
        Value::Int64(_) => Value::Int64(n),
        _ => return None,
    })
}

/// `text` on one line, cut to `max` characters (with an ellipsis).
fn shortened(text: &str, max: usize) -> String {
    let line = text.lines().next().unwrap_or_default();
    if line.chars().count() <= max && line.len() == text.trim_end().len() {
        line.to_string()
    } else {
        format!("{}…", line.chars().take(max).collect::<String>())
    }
}

/// What a field's number is called, as the field view shows it beside
/// the number: its name, or that it names nothing there (a row the table
/// lacks).
pub(crate) fn meaning_text(
    game: Option<&GameData>,
    factions: &[String],
    meaning: &Meaning,
    value: i64,
) -> String {
    let name = match game {
        Some(g) => g.meaning_name(meaning, factions, value),
        None => mg_rules::rows::plain_name(meaning, factions, value),
    };
    name.unwrap_or_else(|| match meaning {
        Meaning::Faction => format!("(no faction {value} in repute.fac)"),
        Meaning::Animation => format!("(animation {value})"),
        Meaning::StrRef => format!("(no string {value})"),
        m => format!("(no row {value} in {}.2da)", m.table().map_or("?", |t| t.0)),
    })
}

/// The module's factions' names, by their places in `repute.fac`; without
/// one, the standard factions every module starts with (as the blueprint
/// editors' lists have them).
fn faction_names(ws: &mut mg_edit::Workspace) -> Vec<String> {
    let key = ResKey::parse("repute", mg_core::ResType::FAC).expect("valid");
    let Ok(fac) = ws.doc(&key) else {
        return mg_module::factions::STANDARD.iter().map(|n| n.to_string()).collect();
    };
    let list = fac.root.list("FactionList").unwrap_or(&[]);
    list.iter().map(|f| decode(f.string("FactionName").unwrap_or_default())).collect()
}

impl Ctx<'_> {
    fn set(&mut self, path: &GffPath, label: &str, value: Value) {
        self.actions.push(Action::Apply(Command::new(
            format!("Set {label}"),
            vec![Edit::SetField {
                key: self.key,
                path: path.clone(),
                label: label.to_string(),
                value: Some(value),
            }],
        )));
    }

    /// A text box that commits on focus loss; text with line breaks gets a
    /// multi-line box and keeps its line-end style.
    fn text(&mut self, ui: &mut Ui, id: egui::Id, current: &str) -> Option<String> {
        // (As the editor shows it: a lone CR is a line break there too.)
        let rows = to_editor(current).0.contains('\n').then_some(3);
        crate::widgets::commit_text_in(self.buffers, ui, id, current, rows, 280.0, None)
    }

    /// [`Ctx::text`] for a localized string's text (its line ends as
    /// Aurora's: [`crate::widgets::commit_loc_text`]).
    fn loc_text(&mut self, ui: &mut Ui, id: egui::Id, current: &str) -> Option<String> {
        let rows = to_editor(current).0.contains('\n').then_some(3);
        crate::widgets::commit_loc_text_in(self.buffers, ui, id, current, rows, 280.0, None)
    }
}

/// The field tree of `key`, over its OK and Cancel, as a Properties
/// window's (`blueprint::ok_cancel`): every change is the module's at
/// once, and Cancel sets back what the window changed since it opened.
pub(crate) fn ui(app: &mut Moonglow, ui: &mut Ui, key: ResKey) {
    let targets = [(key, GffPath::root())];
    let pressed = app.ws.is_some().then(|| crate::blueprint::ok_cancel(ui, &targets[0], false));
    let pending = app.actions.len();
    fields(app, ui, key);
    let tab = crate::Tab::Gff(key);
    crate::blueprint::window_drawn(app, pending, &tab, &targets, pressed.flatten());
}

fn fields(app: &mut Moonglow, ui: &mut Ui, key: ResKey) {
    let Moonglow { ws, actions, buffers, game, .. } = app;
    let Some(ws) = ws else { return };
    let factions = faction_names(ws);
    let project_fields = ws.module.project_file.fields.clone();
    let doc = match ws.doc(&key) {
        Ok(d) => d,
        Err(e) => {
            ui.colored_label(ui.visuals().error_fg_color, e.to_string());
            return;
        }
    };
    ui.horizontal(|ui| {
        ui.strong(key.to_string());
        ui.weak(format!("{} file", doc.file_type_str()));
    });
    ui.separator();
    let file_type = doc.file_type_str();
    let game = game.as_deref();
    let mut ctx = Ctx { key, file_type, game, factions, actions, buffers, fields: project_fields };
    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        // (A table of fields: rows 22 apart, a line between.)
        mg_uikit::table_rows(ui);
        struct_ui(&mut ctx, ui, &doc.root, &GffPath::root());
    });
}

/// The kind of object the struct at `path` of a file of `file_type` is:
/// a blueprint's root, or an object an area's GIT places.
fn object_at(file_type: &str, path: &GffPath) -> Option<mg_rules::ObjectKind> {
    use mg_rules::ObjectKind;
    match path.0.as_slice() {
        [] => ObjectKind::from_restype(mg_core::ResType::from_extension(file_type.trim())?),
        [Step::Item(list, _)] if file_type.trim() == "GIT" => ObjectKind::from_list(list),
        _ => None,
    }
}

fn struct_ui(ctx: &mut Ctx<'_>, ui: &mut Ui, s: &Struct, path: &GffPath) {
    // The field that puts the object in the PC faction, as Verify warns of
    // it (`pc-faction`): said beside it.
    let pc_faction =
        object_at(&ctx.file_type, path).and_then(|k| mg_rules::objects::pc_faction(k, s));
    // (The project's names for the fields of a door, placeable or
    // creature: a blueprint's, an object's of an area's GIT, at their top
    // level, in a struct, or a list's column.)
    let path_labels = labels(path);
    egui::Grid::new(("gff", ctx.key, path.to_string())).num_columns(3).striped(true).show(
        ui,
        |ui| {
            for f in &s.fields {
                let label = f.label.to_string_lossy();
                let id = egui::Id::unique(("gff", ctx.key, path.to_string(), &label));
                let project = crate::project_fields::gff_beside(
                    &ctx.fields,
                    &ctx.file_type,
                    &path_labels,
                    &label,
                );
                match &f.value {
                    Value::Struct(child) => {
                        label_cell(ui, &label, project.as_deref());
                        ui.weak(format!("struct {}", child.id));
                        let child_path = path.field(&label);
                        egui::CollapsingHeader::new(format!("{} fields", child.fields.len()))
                            .icon(mg_uikit::collapsing_icon)
                            .id_salt(id)
                            .show(ui, |ui| struct_ui(ctx, ui, child, &child_path));
                    }
                    Value::List(items) => {
                        label_cell(ui, &label, project.as_deref());
                        ui.weak("list");
                        egui::CollapsingHeader::new(format!("{} items", items.len()))
                            .icon(mg_uikit::collapsing_icon)
                            .id_salt(id)
                            .show(ui, |ui| {
                                // An item that stands for a row of a table
                                // (a creature's skills), or a store's page:
                                // each named.
                                let labels = labels(path);
                                let mut items_ui = ItemsInSight::new(ui, id, items.len());
                                while let Some(i) = items_ui.next(ui) {
                                    let item = &items[i];
                                    let item_path = path.item(&label, i);
                                    let at = (i, item.id);
                                    let name = list_item_name(
                                        ctx.game,
                                        &ctx.file_type,
                                        &labels,
                                        &label,
                                        at,
                                    )
                                    .map(|n| format!("  {n}"))
                                    .unwrap_or_default();
                                    let shown = egui::CollapsingHeader::new(format!(
                                        "[{i}] struct {}{name}",
                                        item.id
                                    ))
                                    .icon(mg_uikit::collapsing_icon)
                                    .id_salt((id, i))
                                    .show(ui, |ui| struct_ui(ctx, ui, item, &item_path));
                                    items_ui.drawn(i, shown.openness > 0.0);
                                }
                                items_ui.end(ui);
                            });
                    }
                    v => {
                        label_cell(ui, &label, project.as_deref());
                        ui.weak(v.field_type().json_name());
                        // What the number stands for: a row of a table
                        // (with the game's data), a faction, an animation,
                        // a talk-table string.
                        let sibling = |l: &str| s.integer(l);
                        let means = v.as_integer().and_then(|n| {
                            let m =
                                meaning(ctx.game, &ctx.file_type, &labels(path), &label, &sibling)?;
                            let needs_game = !matches!(m, Meaning::Faction | Meaning::Animation);
                            (ctx.game.is_some() || !needs_game).then_some((m, n))
                        });
                        let warned = pc_faction == Some(label.as_str());
                        if means.is_none() && !warned {
                            value_ui(ctx, ui, id, path, &label, v);
                        } else {
                            ui.horizontal(|ui| {
                                value_ui(ctx, ui, id, path, &label, v);
                                if let Some((m, n)) = &means {
                                    meaning_ui(ctx, ui, id, (path, &label), v, m, *n);
                                }
                                if warned {
                                    let warn = ui.visuals().warn_fg_color;
                                    let text = egui::RichText::new(PC_FACTION_WARNING).color(warn);
                                    mg_uikit::icon_label(
                                        ui,
                                        mg_uikit::Icon::Warning,
                                        Some(warn),
                                        text,
                                    )
                                    .on_hover_text(PC_FACTION_HOVER);
                                }
                            });
                        }
                    }
                }
                ui.end_row();
            }
        },
    );
}

/// A field's GFF label, and the project's name for it beside it, quieter
/// (`project_fields::beside_label`).
fn label_cell(ui: &mut Ui, label: &str, project: Option<&str>) {
    match project {
        Some(project) => {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.weak(project);
            });
        }
        None => {
            ui.label(label);
        }
    }
}

/// Beside an object's faction field of 0 (what Verify's `pc-faction`
/// warns of).
const PC_FACTION_WARNING: &str = "The PC faction: the players' alone";
const PC_FACTION_HOVER: &str = "Faction 0 is the players' own: the game puts a creature of it in \
                                Hostile. Pick another.";

/// Beside a number that stands for something: its name, in a list to
/// choose another by name (a row of the table, a faction, an animation);
/// a talk-table string's text.
fn meaning_ui(
    ctx: &mut Ctx<'_>,
    ui: &mut Ui,
    id: egui::Id,
    (path, label): (&GffPath, &str),
    v: &Value,
    meaning: &Meaning,
    value: i64,
) {
    let shown = meaning_text(ctx.game, &ctx.factions, meaning, value);
    if *meaning == Meaning::StrRef {
        ui.weak(shortened(&shown, 48)).on_hover_text(&shown);
        return;
    }
    let choices = match ctx.game {
        Some(g) => g.meaning_choices(meaning, &ctx.factions),
        None => std::sync::Arc::new(mg_rules::rows::plain_choices(meaning, &ctx.factions)),
    };
    let hover = match meaning {
        Meaning::Faction => format!("Faction {value} of the module's (repute.fac)"),
        Meaning::Animation => format!("Animation {value}, as Aurora lists them"),
        m => format!("Row {value} of {}.2da", m.table().map_or("?", |t| t.0)),
    };
    let picked = crate::widgets::row_choice(id.with("row"), &choices, value)
        .width(220.0)
        .numbered()
        .shown(shown)
        .hover_text(hover)
        .show(ui);
    if let Some(value) = picked.and_then(|p| of_type(v, p)) {
        ctx.set(path, label, value);
    }
}

fn value_ui(ctx: &mut Ctx<'_>, ui: &mut Ui, id: egui::Id, path: &GffPath, label: &str, v: &Value) {
    macro_rules! number {
        ($x:expr, $variant:ident) => {{
            if let Some(n) = crate::widgets::drag_number(ui, *$x, |d| d) {
                ctx.set(path, label, Value::$variant(n));
            }
        }};
    }
    match v {
        Value::Byte(x) => number!(x, Byte),
        Value::Char(x) => number!(x, Char),
        Value::Word(x) => number!(x, Word),
        Value::Short(x) => number!(x, Short),
        Value::Dword(x) => number!(x, Dword),
        Value::Int(x) => number!(x, Int),
        Value::Dword64(x) => number!(x, Dword64),
        Value::Int64(x) => number!(x, Int64),
        Value::Float(x) => {
            if let Some(n) = crate::widgets::drag_number(ui, *x, |d| d.speed(0.01)) {
                ctx.set(path, label, Value::Float(n));
            }
        }
        Value::Double(x) => {
            if let Some(n) = crate::widgets::drag_number(ui, *x, |d| d.speed(0.01)) {
                ctx.set(path, label, Value::Double(n));
            }
        }
        Value::String(b) => {
            if let Some(t) = ctx.text(ui, id, &decode(b)) {
                ctx.set(path, label, Value::String(encode(&t)));
            }
        }
        Value::ResRef(b) => {
            // Resrefs longer than 16 characters are not accepted; the field
            // shows the stored value again.
            if let Some(t) = ctx.text(ui, id, &decode(b))
                && t.len() <= 16
            {
                ctx.set(path, label, Value::ResRef(encode(&t)));
            }
        }
        Value::LocString(ls) => {
            ui.horizontal(|ui| {
                if !ls.strref.is_none() {
                    // The talk table's string, when the game's data is at
                    // hand: what the number stands for.
                    let text = ctx.game.and_then(|g| g.string(ls.strref));
                    let r = ui.weak(format!("StrRef {}", ls.strref.0));
                    if let Some(text) = text {
                        r.on_hover_text(&text);
                        ui.weak(shortened(&text, 48));
                    }
                }
                // The text in the language edited (Options › Language), which
                // is the one `with_edited_text` writes: the box showed the
                // English text whatever was edited, so with another
                // language what was typed replaced that language's text
                // and the box went back to the English, as if refused.
                let current = crate::text::edited_text(ls);
                if let Some(t) = ctx.loc_text(ui, id, &current) {
                    ctx.set(path, label, Value::LocString(with_edited_text(ls.clone(), &t)));
                }
                // (Named by the label: after a long talk-table string the
                // box stands too far from it to be named by it.)
                crate::widgets::name_node(ui, id, label);
            });
        }
        Value::Void(b) => {
            ui.weak(format!("{} bytes", b.len()));
        }
        Value::Struct(_) | Value::List(_) => {}
    }
}

/// A list's items drawn as headers that open, those closed and out of
/// sight passed over: each takes a closed header's room, and a run of
/// them is passed over in one step. Which are open is kept here, from
/// the items drawn (an open one is always drawn, at its own height), so
/// the items out of sight are not each looked up in egui's memory (an
/// area's 3,000 placeables, 3,000 lookups a frame). The first frame of a
/// list asks egui's memory of each, once (headers opened before, in a
/// window closed since).
pub(crate) struct ItemsInSight {
    /// What the open items are kept under.
    id: egui::Id,
    /// The open ones, by their places (in order), as the last frame drew
    /// them, and as this frame does.
    open: std::sync::Arc<Vec<usize>>,
    now_open: Vec<usize>,
    /// Not kept yet: asked of egui's memory this frame.
    asked: bool,
    /// The next item, how many there are, and the next of `open` at or
    /// after it.
    at: usize,
    len: usize,
    next_open: usize,
    /// A closed header's room, and the room from one to the next.
    height: f32,
    step: f32,
}

impl ItemsInSight {
    /// The items of the list known by `list` (the salt of its headers'
    /// ids: `(list, i)`), `len` of them.
    pub(crate) fn new(ui: &Ui, list: egui::Id, len: usize) -> ItemsInSight {
        let id = list.with("open items");
        let kept = ui.data(|d| d.get_temp::<std::sync::Arc<Vec<usize>>>(id));
        let asked = kept.is_none();
        let open = kept.unwrap_or_else(|| {
            let open = (0..len)
                .filter(|&i| {
                    // (As `CollapsingHeader` makes its id of the salt it is
                    // given, in a child of `ui`'s: the id `closed_out_of_sight`
                    // made, with `ui`'s alone, was never a header's, and an
                    // open item out of sight was taken for closed.)
                    let child = ui.scope_id().with(egui::IdSalt::new("child"));
                    let id = child.with(egui::IdSalt::new((list, i)));
                    egui::collapsing_header::CollapsingState::load(ui.ctx(), id)
                        .is_some_and(|state| state.is_open())
                })
                .collect();
            std::sync::Arc::new(open)
        });
        let height = ui.spacing().interact_size.y;
        ItemsInSight {
            id,
            open,
            now_open: Vec::new(),
            asked,
            at: 0,
            len,
            next_open: 0,
            height,
            step: height + ui.spacing().item_spacing.y,
        }
    }

    /// The next item to draw, those before it that are closed and out of
    /// sight passed over; `None` at the end.
    pub(crate) fn next(&mut self, ui: &mut Ui) -> Option<usize> {
        while self.at < self.len {
            while self.open.get(self.next_open).is_some_and(|&o| o < self.at) {
                self.next_open += 1;
            }
            // (Kept from the last frame: past the end of a list that shrank
            // since, the end.)
            let open_at = self.open.get(self.next_open).copied().unwrap_or(self.len).min(self.len);
            // (Open, as last drawn: drawn.)
            if open_at == self.at {
                self.at += 1;
                return Some(self.at - 1);
            }
            // A run of closed ones up to the next open one (or the end):
            // those above the view in one step, then those below it.
            let run = (open_at - self.at) as f32;
            let top = ui.cursor().min.y;
            let clip = ui.clip_rect();
            let above = ((clip.top() - self.height - top) / self.step).ceil().clamp(0.0, run);
            let passed = if above >= 1.0 {
                above as usize
            } else if top > clip.bottom() {
                open_at - self.at
            } else {
                let room = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(1.0, self.height));
                if ui.is_rect_visible(room) {
                    self.at += 1;
                    return Some(self.at - 1);
                }
                1
            };
            ui.add_space(passed as f32 * self.step);
            self.at += passed;
        }
        None
    }

    /// Item `i` was drawn, and is open (or opening, or closing).
    pub(crate) fn drawn(&mut self, i: usize, open: bool) {
        if open {
            self.now_open.push(i);
        }
    }

    /// Keeps which are open, for the next frame.
    pub(crate) fn end(self, ui: &Ui) {
        if self.asked || *self.open != self.now_open {
            ui.data_mut(|d| d.insert_temp(self.id, std::sync::Arc::new(self.now_open)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of 3,000 items in a view 200 points tall: those in sight
    /// drawn, and one open far below it, the rest passed over in blocks,
    /// each closed header's room taken (the list as tall as when every
    /// item was drawn); which are open asked of egui's memory in the first
    /// frame alone, and an item opened in sight kept open.
    #[test]
    fn a_long_lists_items_out_of_sight_are_passed_over() {
        let ctx = egui::Context::default();
        let list = egui::Id::unique("a list");
        // (`open`: item 2,000 opened, as a window closed since had it,
        // and nothing drawn; `open_one`: item 1 opened by its header.)
        let frame = |ctx: &egui::Context, open: bool, open_one: bool| {
            let mut drawn = Vec::new();
            let mut height = 0.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                ..Default::default()
            };
            let out = ctx.run_ui(input, |ui| {
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    if open {
                        let header = egui::CollapsingHeader::new("[2000]")
                            .id_salt((list, 2_000usize))
                            .open(Some(true));
                        header.show(ui, |ui| ui.label("a field"));
                        return;
                    }
                    let top = ui.cursor().min.y;
                    let mut items = ItemsInSight::new(ui, list, 3_000);
                    while let Some(i) = items.next(ui) {
                        let mut header =
                            egui::CollapsingHeader::new(format!("[{i}]")).id_salt((list, i));
                        if open_one && i == 1 {
                            header = header.open(Some(true));
                        }
                        let shown = header.show(ui, |ui| ui.label("a field"));
                        items.drawn(i, shown.openness > 0.0);
                        drawn.push(i);
                    }
                    items.end(ui);
                    height = ui.cursor().min.y - top;
                });
            });
            { out }.textures_delta.clear();
            (drawn, height)
        };
        let _ = frame(&ctx, true, false);
        let (drawn, height) = frame(&ctx, false, false);
        assert!(drawn.len() < 20, "only those in sight and the open one: {drawn:?}");
        assert!(drawn.contains(&0) && drawn.contains(&2_000), "{drawn:?}");
        let style = ctx.global_style();
        let step = style.spacing.interact_size.y + style.spacing.item_spacing.y;
        assert!(height > 2_999.0 * step, "each item's room taken: {height} of {}", 3_000.0 * step);
        // Item 1 opened in sight: kept open, and drawn with 2,000.
        let _ = frame(&ctx, false, true);
        let (drawn, _) = frame(&ctx, false, false);
        assert!(drawn.contains(&1) && drawn.contains(&2_000), "{drawn:?}");
        assert!(drawn.len() < 20, "{drawn:?}");
    }

    /// A list that shrank while an item far down was open (item 2,500 of
    /// 3,000 kept open, then 100 items after an Undo or a reload): as tall
    /// as its 100 items, no blank room past its end, no item past it drawn
    /// (review 5.16's ED7).
    #[test]
    fn a_list_that_shrank_past_an_open_item_is_as_tall_as_its_items() {
        let ctx = egui::Context::default();
        let list = egui::Id::unique("a shrunk list");
        ctx.data_mut(|d| {
            d.insert_temp(list.with("open items"), std::sync::Arc::new(vec![2_500usize]))
        });
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            ..Default::default()
        };
        let (mut drawn, mut height) = (Vec::new(), 0.0);
        let out = ctx.run_ui(input, |ui| {
            egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                let top = ui.cursor().min.y;
                let mut items = ItemsInSight::new(ui, list, 100);
                while let Some(i) = items.next(ui) {
                    let shown = egui::CollapsingHeader::new(format!("[{i}]"))
                        .id_salt((list, i))
                        .show(ui, |ui| ui.label("a field"));
                    items.drawn(i, shown.openness > 0.0);
                    drawn.push(i);
                }
                items.end(ui);
                height = ui.cursor().min.y - top;
            });
        });
        { out }.textures_delta.clear();
        assert!(drawn.iter().all(|i| *i < 100), "{drawn:?}");
        let style = ctx.global_style();
        let step = style.spacing.interact_size.y + style.spacing.item_spacing.y;
        assert!(height <= 100.0 * step + 1.0, "its 100 items' room: {height} of {}", 100.0 * step);
    }

    #[test]
    fn a_chosen_row_keeps_the_fields_type() {
        assert_eq!(of_type(&Value::Int(1), 57), Some(Value::Int(57)));
        assert_eq!(of_type(&Value::Byte(1), 200), Some(Value::Byte(200)));
        assert_eq!(of_type(&Value::Word(1), 9000), Some(Value::Word(9000)));
        // A row the type can't hold, and a field that isn't a number.
        assert_eq!(of_type(&Value::Byte(1), 300), None);
        assert_eq!(of_type(&Value::Float(1.0), 3), None);
    }

    #[test]
    fn long_strings_are_shown_cut() {
        assert_eq!(shortened("Rural Day 1", 48), "Rural Day 1");
        assert_eq!(shortened("A long description", 6), "A long…");
        assert_eq!(shortened("Two\nlines", 48), "Two…");
    }
}
