//! Palette Categories: the categories a module's blueprints of a type go
//! in. The game's are its palette skeleton (`<type>pal.itp`); a module that
//! adds, renames or removes one gets a skeleton of its own, kept in the
//! module, by which Moonglow sorts its custom palette (and builds the
//! `<type>palcus.itp` the game's DM client reads). Content packs do the
//! same with a skeleton in a hak.
//!
//! A name is written out (in the game's text for its language) or a
//! talk-table string (`STRREF`, as the game's own are), which each
//! player's talk table shows in their language. Removing a category the
//! module's blueprints are in moves them to another, chosen, with the
//! window's OK: one step to undo, with the skeleton.

use std::collections::{BTreeMap, BTreeSet};

use egui::Ui;
use mg_gff::{Gff, Struct};
use mg_module::palette::{self, BlueprintKind, NodePath};
use mg_resman::ResKey;

use mg_core::StrRef;

use crate::talk_view::Pending;
use crate::{Action, Moonglow};

/// The Palette Categories window's state.
#[derive(Debug, Clone)]
pub struct PaletteCategories {
    pub kind: BlueprintKind,
    /// The skeleton as edited.
    pub skeleton: Gff,
    /// The module has a skeleton of its own (else this began as the
    /// game's).
    pub own: bool,
    pub selected: Option<NodePath>,
    /// The name typed, for a new group or category, or the selected one's.
    pub name: String,
    /// The talk-table string typed, to name the selected one by.
    pub strref: String,
    pub error: Option<String>,
    changed: bool,
    /// The module's blueprints to move, to the category of each (those of
    /// a category removed), as OK keeps the skeleton.
    moves: BTreeMap<ResKey, u8>,
    /// A category the module's blueprints are in, asked about before it
    /// is removed.
    removing: Option<Removing>,
    /// Names moved to the talk table (Move Name to Talk Table), added at
    /// OK where a node still names them: added at the click, Cancel left
    /// them in the table, named by nothing.
    pending: Pending,
    /// The Name field takes the keyboard and the one chosen is scrolled to,
    /// as the window is drawn next (Add Category…).
    here: bool,
}

/// Where Add Category… puts a new one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Place {
    Top,
    /// In the group of the category of this ID, beside it.
    Beside(u8),
    /// In the group of these names from the top, with these categories
    /// (which tell it from another of the same names).
    In(Vec<String>, Vec<u8>),
}

/// A removal waiting for the category its blueprints go to.
#[derive(Debug, Clone)]
struct Removing {
    /// The skeleton without it, and the blueprints in it.
    without: Gff,
    blueprints: Vec<ResKey>,
    /// The category they go to.
    to: Option<u8>,
}

/// Opens the window for `kind`, on the module's skeleton or the game's.
pub(crate) fn open(app: &mut Moonglow, kind: BlueprintKind) {
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else { return };
    if let Err(e) = ws.flush() {
        app.log.error(e.to_string());
        return;
    }
    let own = ws.module.contains(&kind.skeleton_key());
    match palette::skeleton(&ws.module, game, kind) {
        Ok(mut skeleton) => {
            // The game's categories show by name; the module's own, once
            // it has them, in the order they are given here.
            if !own {
                let name = |s: u32| game.string(mg_core::StrRef(s)).unwrap_or_default();
                palette::sort_by_name(&mut skeleton, &name);
            }
            app.palette_categories = Some(PaletteCategories {
                kind,
                skeleton,
                own,
                selected: None,
                name: String::new(),
                strref: String::new(),
                error: None,
                changed: false,
                moves: BTreeMap::new(),
                removing: None,
                pending: Pending::default(),
                here: false,
            });
        }
        Err(e) => app.log.error(format!("Palette categories: {e}")),
    }
}

/// Opens the window for `kind` with the keyboard in Name, for a new
/// category at `place` (at the top where the skeleton has no such place).
/// The window up on that kind keeps its changes (a name typed and not
/// added goes: it would be the new one's), and one with changes to
/// another kind stays.
pub(crate) fn add_at(app: &mut Moonglow, kind: BlueprintKind, place: &Place) {
    let up = app.palette_categories.as_ref().filter(|w| w.kind == kind || w.changed);
    match up.map(|w| w.kind) {
        Some(other) if other != kind => {
            let label = other.label();
            app.log.warn(format!("Palette Categories has changes to {label}: OK or Cancel it"));
            return;
        }
        Some(_) => {}
        None => open(app, kind),
    }
    let Some(game) = app.game.clone() else { return };
    // (Another kind's, where this one's could not be opened.)
    let Some(w) = app.palette_categories.as_mut().filter(|w| w.kind == kind) else { return };
    w.selected = find(&w.skeleton, &|n| palette::node_name(n).text(&game), place);
    w.name.clear();
    w.here = true;
}

/// Whether a category of one of `ids` is in `nodes` or under them.
fn has_any(nodes: &[Struct], ids: &[u8]) -> bool {
    nodes.iter().any(|n| {
        n.integer("ID").is_some_and(|id| ids.iter().any(|&i| i64::from(i) == id))
            || n.list("LIST").is_some_and(|under| has_any(under, ids))
    })
}

/// The node of `skeleton` chosen so that a new one goes to `place`.
fn find(skeleton: &Gff, name: &dyn Fn(&Struct) -> String, place: &Place) -> Option<NodePath> {
    let mut found = Vec::new();
    let mut lists = vec![(Vec::new(), skeleton.root.list("MAIN")?)];
    while let Some((at, list)) = lists.pop() {
        for (i, n) in list.iter().enumerate() {
            let path: NodePath = at.iter().copied().chain([i]).collect();
            let id = n.integer("ID");
            let this = match place {
                Place::Top => false,
                Place::Beside(want) => id == Some(i64::from(*want)),
                Place::In(names, _) => {
                    let named = names
                        .get(at.len())
                        .is_some_and(|want| !palette::is_placeholder(n) && name(n) == *want);
                    if !named {
                        continue;
                    }
                    id.is_none() && path.len() == names.len()
                }
            };
            if let Some(children) = n.list("LIST") {
                lists.push((path.clone(), children));
            }
            if this {
                found.push(path);
            }
        }
    }
    if let Place::In(_, ids) = place
        && found.len() > 1
    {
        // (Groups of one name: the one with these categories.)
        found.retain(|path| {
            let nodes = node(skeleton, path).and_then(|n| n.list("LIST")).unwrap_or(&[]);
            has_any(nodes, ids)
        });
    }
    (found.len() == 1).then(|| found.swap_remove(0))
}

/// A node's name as shown (`pending`: the lines on their way to the talk
/// table, by their text).
fn name_of(app: &Moonglow, pending: &Pending, node: &Struct) -> String {
    // (As the game reads text in its language; UTF-8 as Moonglow wrote
    // names before 1.19.4.)
    let codepage = app.game.as_deref().map_or_else(Default::default, |g| g.codepage());
    // (By the one reading of a node's name, Aurora's: its STRREF before a
    // NAME written out, `palette::node_name`. This read the NAME first.)
    match palette::node_name(node) {
        palette::PaletteName::Text(t) => palette::text_of(&t, codepage),
        palette::PaletteName::StrRef(r) => (pending.text(r).map(str::to_string))
            .or_else(|| app.game.as_deref()?.string(StrRef(r)))
            .unwrap_or_else(|| format!("(StrRef {r})")),
    }
}

/// The skeleton's categories (not groups), each by its name and the
/// groups it is in: what blueprints can be put in.
fn categories(app: &Moonglow, pending: &Pending, skeleton: &Gff) -> Vec<(u8, String)> {
    type Out = Vec<(u8, String)>;
    fn walk(app: &Moonglow, p: &Pending, list: &[Struct], within: &str, out: &mut Out) {
        for node in list.iter().filter(|n| !palette::is_placeholder(n)) {
            let name = match within {
                "" => name_of(app, p, node),
                g => format!("{g} › {}", name_of(app, p, node)),
            };
            if let Some(id) = node.integer("ID").and_then(|i| u8::try_from(i).ok()) {
                out.push((id, name.clone()));
            }
            if let Some(children) = node.list("LIST") {
                walk(app, p, children, &name, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(app, pending, skeleton.root.list("MAIN").unwrap_or(&[]), "", &mut out);
    out
}

/// Every talk-table string the skeleton's nodes are named by.
fn strrefs(skeleton: &Gff) -> BTreeSet<u32> {
    fn walk(list: &[Struct], out: &mut BTreeSet<u32>) {
        for node in list {
            if let palette::PaletteName::StrRef(r) = palette::node_name(node) {
                out.insert(r);
            }
            walk(node.list("LIST").unwrap_or(&[]), out);
        }
    }
    let mut out = BTreeSet::new();
    walk(skeleton.root.list("MAIN").unwrap_or(&[]), &mut out);
    out
}

/// Names each node named by a StrRef of `took`'s first by its second
/// instead (a line that took another number than it was shown with).
fn renumber(skeleton: &mut Gff, took: &[(StrRef, StrRef)]) {
    fn walk(list: &mut [Struct], took: &[(StrRef, StrRef)]) {
        for node in list {
            if let palette::PaletteName::StrRef(r) = palette::node_name(node)
                && let Some((_, to)) = took.iter().find(|(shown, _)| shown.0 == r)
            {
                node.set("STRREF", mg_gff::Value::Dword(to.0));
            }
            if let Some(children) = node.list_mut("LIST") {
                walk(children, took);
            }
        }
    }
    if let Some(main) = skeleton.root.list_mut("MAIN") {
        walk(main, took);
    }
}

/// The module's blueprints in the categories `ids` once the window's OK
/// has moved those it moves.
fn blueprints_in(app: &Moonglow, w: &PaletteCategories, ids: &[u8]) -> Vec<ResKey> {
    let Some(ws) = app.ws.as_ref() else { return Vec::new() };
    let now = palette::blueprints_of(&ws.module, w.kind, ids);
    let staying = now.into_iter().map(|(k, _)| k).filter(|k| !w.moves.contains_key(k));
    let coming = w.moves.iter().filter(|(_, to)| ids.contains(to)).map(|(k, _)| *k);
    staying.chain(coming).collect()
}

/// Where a dragged row is let go on another.
#[derive(Debug, Clone, PartialEq)]
struct Drop {
    from: NodePath,
    /// The group it goes in, and its place there.
    parent: NodePath,
    index: usize,
}

/// The skeleton's tree: each node a row, the one chosen highlighted. A row
/// is dragged onto another to move it: on a row's upper half, before it;
/// on its lower half, after it, or into it if it is a group.
#[allow(clippy::too_many_arguments)]
fn rows(
    app: &Moonglow,
    pending: &Pending,
    ui: &mut Ui,
    list: &[Struct],
    at: &mut NodePath,
    selected: &mut Option<NodePath>,
    name: &mut String,
    drop: &mut Option<Drop>,
    reveal: bool,
) {
    for (i, node) in list.iter().enumerate() {
        if palette::is_placeholder(node) {
            continue;
        }
        at.push(i);
        let shown = name_of(app, pending, node);
        let children = node.list("LIST");
        let group = node.integer("ID").is_none();
        let label = match node.integer("ID") {
            Some(id) => format!("{shown}  (category {id})"),
            None => format!("{shown}  (group)"),
        };
        let chosen = selected.as_ref() == Some(at);
        // (No tooltip on the rows: one under a resting pointer would take
        // the wheel from the list.)
        let r =
            ui.add(egui::Button::selectable(chosen, label).sense(egui::Sense::click_and_drag()));
        if reveal && chosen {
            r.scroll_to_me(Some(egui::Align::Center));
        }
        if r.clicked() {
            *selected = Some(at.clone());
            *name = shown;
        }
        if r.drag_started() {
            r.dnd_set_drag_payload(at.clone());
        }
        // Where a row dragged over this one would go, and a line there.
        let over = r.dnd_hover_payload::<NodePath>().filter(|from| **from != *at);
        if let Some(from) = over {
            let upper = ui.ctx().pointer_hover_pos().is_none_or(|p| p.y < r.rect.center().y);
            let (parent, index, y) = match (upper, group) {
                (true, _) => (at[..at.len() - 1].to_vec(), i, r.rect.top()),
                (false, true) => (at.clone(), 0, r.rect.bottom()),
                (false, false) => (at[..at.len() - 1].to_vec(), i + 1, r.rect.bottom()),
            };
            let indent = if !upper && group { ui.spacing().indent } else { 0.0 };
            let stroke = egui::Stroke::new(2.0, ui.visuals().selection.bg_fill);
            ui.painter().hline((r.rect.left() + indent)..=r.rect.right().max(260.0), y, stroke);
            if r.dnd_release_payload::<NodePath>().is_some() {
                *drop = Some(Drop { from: (*from).clone(), parent, index });
            }
        }
        if let Some(children) = children {
            ui.indent(("palette-category", at.clone()), |ui| {
                rows(app, pending, ui, children, at, selected, name, drop, reveal);
            });
        }
        at.pop();
    }
}

/// A row dragged near the top or the bottom of the list scrolls it, the
/// faster the nearer the edge, so that it can be taken to a row out of
/// sight.
fn scroll_while_dragging(ui: &mut Ui) {
    /// How near an edge the list starts to scroll, and how far a frame at
    /// the edge itself, points.
    const EDGE: f32 = 36.0;
    const STEP: f32 = 14.0;
    if !egui::DragAndDrop::has_payload_of_type::<NodePath>(ui.ctx()) {
        return;
    }
    let seen = ui.clip_rect();
    let Some(pointer) = ui.ctx().pointer_latest_pos() else { return };
    if pointer.x < seen.left() || pointer.x > seen.right() {
        return;
    }
    // The wheel scrolls it too: a scroll area takes no wheel while
    // something is dragged, so it is passed on here.
    let wheel = ui.input(|i| i.smooth_scroll_delta.y);
    if wheel != 0.0 {
        ui.scroll_with_delta(egui::vec2(0.0, wheel));
        ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
        ui.ctx().request_repaint();
    }
    // (Above or below the list counts as at its edge.)
    let near = |distance: f32| (1.0 - distance.max(0.0) / EDGE).clamp(0.0, 1.0);
    let (up, down) = (near(pointer.y - seen.top()), near(seen.bottom() - pointer.y));
    let by = (up - down) * STEP;
    if by != 0.0 {
        ui.scroll_with_delta(egui::vec2(0.0, by));
        ui.ctx().request_repaint();
    }
}

/// The node at `path`.
fn node<'a>(skeleton: &'a Gff, path: &[usize]) -> Option<&'a Struct> {
    let (first, rest) = path.split_first()?;
    let mut node = skeleton.root.list("MAIN")?.get(*first)?;
    for i in rest {
        node = node.list("LIST")?.get(*i)?;
    }
    Some(node)
}

pub(crate) fn window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut w) = app.palette_categories.take() else { return };
    let mut open = true;
    let title = format!("Palette Categories: {}", w.kind.label());
    let window = crate::widgets::dialog(ctx, &title, &mut open)
        .default_width(420.0)
        .resizable(false)
        .collapsible(false);
    let mut new_palette = false;
    let footed = window.show_foot(ctx, |ui| {
        ui.label(if w.own {
            "This module's own categories, kept in the module."
        } else {
            "The game's categories. A change gives the module categories of its own."
        });
        if ui
            .button("New Palette…")
            .on_hover_text("Start the categories again: from nothing, the game's, or a file")
            .clicked()
        {
            new_palette = true;
        }
        ui.weak("Drag a row to move it: before or after another, or into a group.");
        egui::ScrollArea::vertical().max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
            mg_uikit::list_rows(ui);
            let list = w.skeleton.root.list("MAIN").unwrap_or(&[]).to_vec();
            let (mut at, mut drop) = (Vec::new(), None);
            let p = &w.pending;
            rows(app, p, ui, &list, &mut at, &mut w.selected, &mut w.name, &mut drop, w.here);
            scroll_while_dragging(ui);
            if let Some(d) = drop {
                match palette::move_category(&mut w.skeleton, &d.from, &d.parent, d.index) {
                    Ok(now) => {
                        w.selected = Some(now);
                        w.error = None;
                        w.changed = true;
                        w.removing = None;
                    }
                    Err(e) => w.error = Some(e),
                }
            }
        });
        ui.separator();
        // (A name is written as the game reads text in its language.)
        let codepage = app.game.as_deref().map_or_else(Default::default, |g| g.codepage());
        // Where a new one goes: in the group chosen, beside the
        // category chosen, else at the top.
        let chosen = w.selected.clone();
        let chosen_node = chosen.as_deref().and_then(|p| node(&w.skeleton, p));
        let is_group = chosen_node.is_some_and(|n| n.integer("ID").is_none());
        let parent: NodePath = match &chosen {
            Some(p) if is_group => p.clone(),
            Some(p) => p[..p.len() - 1].to_vec(),
            None => Vec::new(),
        };
        ui.horizontal(|ui| {
            crate::widgets::field_label(ui, "Name");
            let r = ui.add(
                mg_uikit::text_field(&mut w.name)
                    .desired_width(220.0)
                    .hint_text("a category's or group's name"),
            );
            if std::mem::take(&mut w.here) {
                r.request_focus();
            }
        });
        let mut result: Option<Result<Option<NodePath>, String>> = None;
        ui.horizontal_wrapped(|ui| {
            let where_ = if parent.is_empty() { "at the top" } else { "in the group chosen" };
            if ui
                .button("Add Category")
                .on_hover_text(format!("A new category of that name, {where_}"))
                .clicked()
            {
                let added = palette::add_category(&mut w.skeleton, &parent, &w.name, codepage);
                result = Some(added.map(|(path, _)| Some(path)));
            }
            if ui
                .button("Add Group")
                .on_hover_text(format!("A new group to hold categories, {where_}"))
                .clicked()
            {
                let added = palette::add_group(&mut w.skeleton, &parent, &w.name, codepage);
                result = Some(added.map(Some));
            }
            if ui
                .add_enabled(chosen.is_some(), egui::Button::new("Rename"))
                .on_hover_text("Give the one chosen that name (its blueprints stay in it)")
                .clicked()
                && let Some(path) = &chosen
            {
                let renamed = palette::rename_category(&mut w.skeleton, path, &w.name, codepage);
                result = Some(renamed.map(|()| Some(path.clone())));
            }
            if ui
                .add_enabled(chosen.is_some(), egui::Button::new("Remove"))
                .on_hover_text("Remove the one chosen, a group with what is in it")
                .clicked()
                && let Some(path) = &chosen
            {
                match remove(app, &mut w, path) {
                    Ok(true) => result = Some(Ok(None)),
                    Ok(false) => {}
                    Err(e) => result = Some(Err(e)),
                }
            }
        });
        // A talk-table string for the name (shown in each player's
        // language): a StrRef typed, or the name typed put into the
        // module's own talk table as a new line.
        ui.horizontal(|ui| {
            crate::widgets::field_label(ui, "StrRef");
            ui.add(
                mg_uikit::text_field(&mut w.strref)
                    .desired_width(100.0)
                    .hint_text("a talk-table line"),
            );
            let typed = w.strref.trim().parse::<u32>().ok();
            let text = typed.and_then(|n| {
                let pending = w.pending.text(n).map(|t| format!("{t} (added with OK)"));
                pending.or_else(|| app.game.as_deref()?.string(StrRef(n)))
            });
            if let Some(text) = text {
                ui.weak(text);
            }
            if ui
                .add_enabled(
                    chosen.is_some() && typed.is_some(),
                    egui::Button::new("Name by StrRef"),
                )
                .on_hover_text(
                    "Name the one chosen by that talk-table line, shown in each player's language",
                )
                .clicked()
                && let (Some(path), Some(n)) = (&chosen, typed)
            {
                let named = palette::name_by_strref(&mut w.skeleton, path, n);
                result = Some(named.map(|()| Some(path.clone())));
            }
        });
        let movable = crate::talk_view::can_add(app).is_some();
        if ui
            .add_enabled(
                chosen.is_some() && movable && !w.name.trim().is_empty(),
                egui::Button::new("Move Name to Talk Table"),
            )
            .on_hover_text("Name the one chosen by a new talk-table line, added with OK")
            .on_disabled_hover_text(
                "Needs the module's own talk table, a name typed and one chosen",
            )
            .clicked()
            && let Some(path) = &chosen
        {
            let line = mg_module::talk::Line {
                text: w.name.trim().to_string(),
                feminine: None,
                sound: String::new(),
                sound_length: 0.0,
            };
            // (Added at OK, where a node still names it.)
            result = Some(match w.pending.push(app, line) {
                Ok(strref) => {
                    w.strref = strref.0.to_string();
                    palette::name_by_strref(&mut w.skeleton, path, strref.0)
                        .map(|()| Some(path.clone()))
                }
                Err(e) => Err(format!("Move to Talk Table: {e}")),
            });
        }
        // (Anything else done meanwhile asks again: the list changed.)
        if result.is_some() {
            w.removing = None;
        }
        match result {
            Some(Ok(selected)) => {
                w.selected = selected;
                w.error = None;
                w.changed = true;
            }
            Some(Err(e)) => w.error = Some(e),
            None => {}
        }
        // A category the module's blueprints are in: where they go.
        let mut asked = None;
        if let Some(r) = &mut w.removing {
            let n = r.blueprints.len();
            let s = if n == 1 { " is" } else { "s are" };
            let left = categories(app, &w.pending, &r.without);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label(format!("{n} of the module's blueprint{s} in it. Move them to:"));
                let shown =
                    r.to.and_then(|id| left.iter().find(|c| c.0 == id))
                        .map_or("choose a category", |c| &c.1);
                crate::widgets::dropdown("palette-category-to")
                    .width(260.0)
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        mg_uikit::list_rows(ui);
                        for (id, name) in &left {
                            ui.selectable_value(&mut r.to, Some(*id), name);
                        }
                    });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(r.to.is_some(), egui::Button::new("Move and Remove"))
                        .on_hover_text("Moves them there, and removes it, as OK keeps the list")
                        .clicked()
                    {
                        asked = Some(true);
                    }
                    if ui.button("Keep It").clicked() {
                        asked = Some(false);
                    }
                });
            });
        }
        match (asked, w.removing.take()) {
            (Some(true), Some(r)) => {
                let to = r.to.expect("chosen");
                w.skeleton = r.without;
                w.moves.extend(r.blueprints.into_iter().map(|k| (k, to)));
                w.selected = None;
                w.error = None;
                w.changed = true;
            }
            (Some(_), _) => {}
            (None, r) => w.removing = r,
        }
        if let Some(e) = &w.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let foot = crate::widgets::Foot::new()
            .main("OK", w.changed)
            .button("Use the Game's Categories", w.own)
            .tip(
                "Drop the module's own categories. Blueprints in one the game lacks leave the \
                 palette.",
            )
            .cancel();
        ((), foot)
    });
    let done = match &footed {
        Some(f) if f.pressed.main() => Some(Done::Keep),
        Some(f) if f.pressed.clicked("Use the Game's Categories") => Some(Done::Revert),
        Some(f) if f.pressed.cancelled() => Some(Done::Cancel),
        _ => None,
    };
    // New Palette…: not over changes this window would lose (its OK would
    // overwrite the new list, as for Delete Category).
    if new_palette {
        if w.changed {
            w.error = Some("This window has changes: OK or Cancel them first".into());
            let label = w.kind.label();
            app.log.warn(format!("Palette Categories has changes to {label}: OK or Cancel it"));
        } else {
            open_new(app, w.kind);
            return;
        }
    }
    let key = w.kind.skeleton_key();
    // The names moved to the talk table that nodes still name are added
    // now, each node named by the line it took. (Not added: the window
    // stays, saying why.)
    let mut stay = false;
    let mut done = done;
    if let Some(Done::Keep) = done
        && !w.pending.is_empty()
    {
        let named = strrefs(&w.skeleton);
        let (took, added) = w.pending.add(app, |s| named.contains(&s.0));
        renumber(&mut w.skeleton, &took);
        if let Err(e) = added {
            w.error = Some(format!("Move to Talk Table: {e}"));
            (done, stay) = (None, true);
        }
    }
    match done {
        Some(Done::Keep) => match w.skeleton.to_bytes() {
            Ok(data) => {
                // (The blueprints of a category removed into the one
                // chosen: the same step.)
                let mut edits = vec![mg_edit::Edit::SetResource { key, data: Some(data) }];
                for (blueprint, to) in &w.moves {
                    edits.push(mg_edit::Edit::SetField {
                        key: *blueprint,
                        path: mg_edit::GffPath::root(),
                        label: w.kind.palette_field().to_string(),
                        value: Some(mg_gff::Value::Byte(*to)),
                    });
                }
                let command = mg_edit::Command::new("Palette categories", edits);
                app.actions.push(Action::Apply(command));
            }
            Err(e) => app.log.error(format!("Palette categories: {e}")),
        },
        Some(Done::Revert) => {
            let edit = mg_edit::Edit::SetResource { key, data: None };
            let command = mg_edit::Command::new("Use the game's palette categories", vec![edit]);
            app.actions.push(Action::Apply(command));
        }
        Some(Done::Cancel) => {}
        None if open || stay => app.palette_categories = Some(w),
        None => {}
    }
}

enum Done {
    Keep,
    Cancel,
    Revert,
}

/// Removes the group or category at `path`; where blueprints of the
/// module are in it (or in a category of the group), asks first where
/// they go (`Ok(false)`: asked, not removed yet).
fn remove(app: &mut Moonglow, w: &mut PaletteCategories, path: &[usize]) -> Result<bool, String> {
    let mut trial = w.skeleton.clone();
    let ids = palette::remove_category(&mut trial, path)?;
    let blueprints = blueprints_in(app, w, &ids);
    if blueprints.is_empty() {
        w.skeleton = trial;
        return Ok(true);
    }
    if categories(app, &w.pending, &trial).is_empty() {
        return Err("the module's blueprints are in it, and there is no other category".into());
    }
    w.removing = Some(Removing { without: trial, blueprints, to: None });
    Ok(false)
}

/// The categories of `kind` the builder made, which Delete Category
/// takes: those of the module's own skeleton that the skeleton the game
/// and the haks give lacks (none without a skeleton of the module's).
pub(crate) fn builders(
    module: &mg_module::Module,
    game: &mg_rules::GameData,
    kind: BlueprintKind,
) -> Vec<u8> {
    let Some(Ok(own)) = module.gff(&kind.skeleton_key()) else { return Vec::new() };
    palette::builders_categories(&own, palette::game_skeleton(game, kind).as_ref())
}

/// The Delete Category question: the category holds the module's
/// blueprints, which move to the category chosen.
#[derive(Debug, Clone)]
pub struct DeleteCategory {
    pub kind: BlueprintKind,
    /// The category, and its name with its groups.
    pub id: u8,
    pub name: String,
    pub blueprints: usize,
    /// The categories left, each with its name with its groups.
    pub choices: Vec<(u8, String)>,
    /// Where the blueprints go: at first, the first category left in its
    /// group, else the first category left.
    pub to: Option<u8>,
}

/// The palette's Delete Category: takes the builder's category `id` of
/// `kind` out of the module's skeleton, as one step to undo. Where the
/// module's blueprints are in it, they move to `to`; with `to` not given,
/// it asks first ([`DeleteCategory`]). (A category holds no other: a
/// group is no category, and Palette Categories removes those.)
pub(crate) fn delete(app: &mut Moonglow, kind: BlueprintKind, id: u8, to: Option<u8>) {
    // (Palette Categories on this kind: its OK would put back its list.)
    let up = app.palette_categories.as_ref().filter(|w| w.kind == kind).map(|w| w.changed);
    if up == Some(true) {
        let label = kind.label();
        app.log.warn(format!("Palette Categories has changes to {label}: OK or Cancel it"));
        return;
    }
    match deleted(app, kind, id, to) {
        Ok(Deleted::Done(command)) => {
            // (Its list would be the one before the delete.)
            if up.is_some() {
                app.palette_categories = None;
            }
            app.actions.push(Action::Apply(command));
        }
        Ok(Deleted::Ask(question)) => app.palette_category_delete = Some(question),
        Err(e) => app.log.error(format!("Delete Category: {e}")),
    }
}

enum Deleted {
    Done(mg_edit::Command),
    Ask(DeleteCategory),
}

fn deleted(
    app: &mut Moonglow,
    kind: BlueprintKind,
    id: u8,
    to: Option<u8>,
) -> Result<Deleted, String> {
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else {
        return Err("no module is open".into());
    };
    ws.flush().map_err(|e| e.to_string())?;
    if !builders(&ws.module, game, kind).contains(&id) {
        return Err("only a category of the module's own can be deleted".into());
    }
    let key = kind.skeleton_key();
    let skeleton = palette::skeleton(&ws.module, game, kind)?;
    let path = palette::skeleton_path(&skeleton, id).ok_or("there is no such category")?;
    let mut without = skeleton.clone();
    let ids = palette::remove_category(&mut without, &path)?;
    let blueprints: Vec<ResKey> =
        palette::blueprints_of(&ws.module, kind, &ids).into_iter().map(|(k, _)| k).collect();
    let pending = Pending::default();
    let named = categories(app, &pending, &skeleton);
    let name = named.iter().find(|c| c.0 == id).map_or_else(String::new, |c| c.1.clone());
    let choices = categories(app, &pending, &without);
    let mut edits = vec![mg_edit::Edit::SetResource {
        key,
        data: Some(without.to_bytes().map_err(|e| e.to_string())?),
    }];
    if !blueprints.is_empty() {
        let Some(to) = to else {
            if choices.is_empty() {
                return Err(
                    "the module's blueprints are in it, and there is no other category".into()
                );
            }
            // (Its group's first category left, as the group holds no
            // blueprints: else the first.)
            let (_, group) = path.split_last().expect("a path");
            let siblings = match group {
                [] => without.root.list("MAIN"),
                g => node(&without, g).and_then(|n| n.list("LIST")),
            };
            let sibling = siblings.unwrap_or(&[]).iter().find_map(|n| n.integer("ID"));
            let sibling = sibling.and_then(|i| u8::try_from(i).ok());
            let to = sibling.filter(|s| choices.iter().any(|c| c.0 == *s)).or(Some(choices[0].0));
            let n = blueprints.len();
            return Ok(Deleted::Ask(DeleteCategory { kind, id, name, blueprints: n, choices, to }));
        };
        if !choices.iter().any(|c| c.0 == to) {
            return Err("the category they were to go to is no more".into());
        }
        edits.extend(blueprints.into_iter().map(|blueprint| mg_edit::Edit::SetField {
            key: blueprint,
            path: mg_edit::GffPath::root(),
            label: kind.palette_field().to_string(),
            value: Some(mg_gff::Value::Byte(to)),
        }));
    }
    Ok(Deleted::Done(mg_edit::Command::new(format!("Delete category {name}"), edits)))
}

/// The Delete Category question, when it is asked.
pub(crate) fn delete_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut q) = app.palette_category_delete.take() else { return };
    let footed = crate::widgets::modal(ctx, "Delete Category").show_foot(ctx, |ui| {
        ui.set_max_width(460.0);
        ui.label(format!("Delete the category {}?", q.name));
        let n = q.blueprints;
        let s = if n == 1 { " is" } else { "s are" };
        ui.label(format!("{n} of the module's blueprint{s} in it. They move to:"));
        let shown = q.to.and_then(|id| q.choices.iter().find(|c| c.0 == id)).map(|c| &c.1);
        crate::widgets::dropdown("palette-category-delete-to")
            .width(320.0)
            .selected_text(shown.map_or("choose a category", |s| s.as_str()))
            .show_ui(ui, |ui| {
                mg_uikit::list_rows(ui);
                for (id, name) in &q.choices {
                    ui.selectable_value(&mut q.to, Some(*id), name);
                }
            });
        ui.weak("Edit › Undo brings back the category, and the blueprints to it.");
        ((), crate::widgets::Foot::new().main("Delete", q.to.is_some()).cancel())
    });
    match footed {
        Some(f) if f.pressed.main() => delete(app, q.kind, q.id, q.to),
        Some(f) if f.pressed.cancelled() => {}
        _ => app.palette_category_delete = Some(q),
    }
}

/// Where New Palette starts, as the window offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    Nothing,
    Game,
    File,
}

/// The New Palette window (Palette Categories' New Palette…): a type's
/// skeleton made anew, from nothing, from the game's categories, or from a
/// skeleton file, and the module's blueprints whose category it lacks
/// moved into its first category, as one step to undo.
#[derive(Debug, Clone)]
pub struct NewPaletteWindow {
    pub kind: BlueprintKind,
    pub start: Start,
    /// The first category's name, from nothing.
    pub name: String,
    /// The skeleton file chosen, and its bytes (or why it cannot be used).
    pub file: Option<(std::path::PathBuf, Result<Vec<u8>, String>)>,
    /// The module has a skeleton of its own for the type, which this
    /// replaces.
    pub own: bool,
    /// Make was clicked over the module's own: asked whether to replace
    /// it.
    pub asking: bool,
    /// What Make would do, made again as what it is made from changes.
    plan: Option<(PlanKey, Result<palette::NewPalette, String>)>,
    /// Why Make did not make it (the window stays, saying so).
    error: Option<String>,
}

/// What a plan is made from.
type PlanKey = (Start, String, Option<std::path::PathBuf>);

/// Opens New Palette for `kind` (closing Palette Categories, which has no
/// changes).
pub(crate) fn open_new(app: &mut Moonglow, kind: BlueprintKind) {
    let Some(ws) = app.ws.as_mut() else { return };
    if let Err(e) = ws.flush() {
        app.log.error(e.to_string());
        return;
    }
    let own = ws.module.contains(&kind.skeleton_key());
    app.palette_categories = None;
    app.palette_new = Some(NewPaletteWindow {
        kind,
        start: Start::Nothing,
        name: "Unsorted".into(),
        file: None,
        own,
        asking: false,
        plan: None,
        error: None,
    });
}

impl NewPaletteWindow {
    fn plan_key(&self) -> PlanKey {
        let file = self.file.as_ref().map(|(p, _)| p.clone());
        (self.start, self.name.clone(), file)
    }

    /// Where it starts from, as `palette::new_palette` takes it.
    fn new_start(&self) -> Result<palette::NewStart, String> {
        Ok(match self.start {
            Start::Nothing => palette::NewStart::Nothing(self.name.clone()),
            Start::Game => palette::NewStart::Game,
            Start::File => match &self.file {
                Some((_, Ok(bytes))) => palette::NewStart::File(bytes.clone()),
                Some((_, Err(e))) => return Err(e.clone()),
                None => return Err("choose a skeleton file".into()),
            },
        })
    }
}

/// What New Palette makes for `w`, against the module as it is now.
fn plan(app: &Moonglow, w: &NewPaletteWindow) -> Result<palette::NewPalette, String> {
    let (Some(ws), Some(game)) = (app.ws.as_ref(), app.game.as_deref()) else {
        return Err("no module is open".into());
    };
    palette::new_palette(&ws.module, game, w.kind, &w.new_start()?)
}

/// The command that makes it: the skeleton and the blueprints moved, one
/// step.
fn new_palette_command(kind: BlueprintKind, made: &palette::NewPalette) -> mg_edit::Command {
    let key = kind.skeleton_key();
    let mut edits = vec![mg_edit::Edit::SetResource { key, data: Some(made.skeleton.clone()) }];
    if let Some((to, _)) = &made.first {
        edits.extend(made.moves.iter().map(|blueprint| mg_edit::Edit::SetField {
            key: *blueprint,
            path: mg_edit::GffPath::root(),
            label: kind.palette_field().to_string(),
            value: Some(mg_gff::Value::Byte(*to)),
        }));
    }
    mg_edit::Command::new(format!("New palette of {}", kind.label().to_lowercase()), edits)
}

pub(crate) fn new_window(app: &mut Moonglow, ctx: &egui::Context) {
    use mg_uikit::Controls as _;
    let Some(mut w) = app.palette_new.take() else { return };
    // (Made again only when what it is made from changed: it reads every
    // blueprint of the type.)
    let key = w.plan_key();
    if w.plan.as_ref().is_none_or(|(k, _)| *k != key) {
        w.plan = Some((key, plan(app, &w)));
    }
    let label = w.kind.label();
    let (lower, one) = (label.to_lowercase(), w.kind.name());
    let mut choose_file = false;
    let mut choose_folder = false;
    let title = format!("New Palette: {label}");
    let footed = crate::widgets::modal(ctx, &title).show_foot(ctx, |ui| {
        ui.set_max_width(480.0);
        ui.label("Start from:");
        ui.radio_choice(&mut w.start, Start::Nothing, "Nothing: one category to begin with");
        if w.start == Start::Nothing {
            ui.indent("new-palette-name", |ui| {
                ui.horizontal(|ui| {
                    crate::widgets::field_label(ui, "First category");
                    ui.add(mg_uikit::text_field(&mut w.name).desired_width(200.0));
                });
            });
        }
        ui.radio_choice(&mut w.start, Start::Game, "The game's categories");
        ui.radio_choice(&mut w.start, Start::File, "A skeleton file");
        if w.start == Start::File {
            ui.indent("new-palette-file", |ui| {
                ui.horizontal_wrapped(|ui| {
                    choose_file = ui
                        .button("Choose File…")
                        .on_hover_text("A skeleton (.itp), or a module or hak that has one")
                        .clicked();
                    choose_folder = ui
                        .button("Choose Module Folder…")
                        .on_hover_text("A module kept as a folder of files")
                        .clicked();
                });
                match &w.file {
                    Some((path, Ok(_))) => {
                        ui.weak(path.display().to_string());
                    }
                    Some((path, Err(_))) => {
                        ui.weak(path.display().to_string());
                    }
                    None => {
                        ui.weak(format!(
                            "The {} of a file, a module, or a hak",
                            w.kind.skeleton_key()
                        ));
                    }
                }
            });
        }
        ui.separator();
        let names = |name: &palette::PaletteName| match (name, app.game.as_deref()) {
            (palette::PaletteName::StrRef(r), Some(game)) => {
                game.string(StrRef(*r)).unwrap_or_else(|| format!("(StrRef {r})"))
            }
            (palette::PaletteName::StrRef(r), None) => format!("(StrRef {r})"),
            (palette::PaletteName::Text(t), _) => {
                let codepage = app.game.as_deref().map_or_else(Default::default, |g| g.codepage());
                palette::text_of(t, codepage)
            }
        };
        let made = w.plan.as_ref().map(|(_, p)| p);
        match made {
            Some(Ok(made)) => {
                let n = made.moves.len();
                let first = made.first.as_ref().map(|(_, name)| names(name)).unwrap_or_default();
                ui.label(match n {
                    0 => "No blueprint of the module moves.".to_string(),
                    1 => format!("1 {one} blueprint of the module moves to {first}."),
                    n => format!("{n} {one} blueprints of the module move to {first}."),
                });
                let left = made.leaving.len();
                match left {
                    0 => {}
                    1 => {
                        ui.label(
                            "1 blueprint of the module is in a category the game lacks. It \
                             leaves the custom palette.",
                        );
                    }
                    n => {
                        ui.label(format!(
                            "{n} blueprints of the module are in categories the game lacks. \
                             They leave the custom palette."
                        ));
                    }
                }
            }
            Some(Err(e)) => {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            None => {}
        }
        if w.own {
            ui.label(format!(
                "The module has its own categories for {lower}. New Palette replaces them."
            ));
        }
        ui.weak("Edit › Undo takes it back, with the blueprints moved.");
        if let Some(e) = &w.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let ready = matches!(made, Some(Ok(_)));
        let foot = if w.asking {
            ui.label("Replace the module's own categories?");
            crate::widgets::Foot::new().main("Replace", ready).cancel()
        } else {
            crate::widgets::Foot::new().main("Make", ready).cancel()
        };
        ((), foot)
    });
    if choose_file
        && let Some(path) = app.dialogs.open_file(crate::dialogs::FileKind::PaletteSkeleton, None)
    {
        let read = palette::skeleton_file(&path, w.kind);
        w.file = Some((path, read));
        w.plan = None;
    }
    if choose_folder && let Some(path) = app.dialogs.pick_folder("Choose a Module Folder", None) {
        let read = palette::skeleton_file(&path, w.kind);
        w.file = Some((path, read));
        w.plan = None;
    }
    match footed {
        Some(f) if f.pressed.main() && w.own && !w.asking => {
            w.asking = true;
            app.palette_new = Some(w);
        }
        Some(f) if f.pressed.main() => {
            if let Some(w) = make(app, w) {
                app.palette_new = Some(w);
            }
        }
        Some(f) if f.pressed.cancelled() => {}
        _ => app.palette_new = Some(w),
    }
}

/// Make: the plan made again against the module as it is now, applied as
/// one step; Palette Categories then shows the new list.
/// What changed while the window was open (a Palette Categories window
/// with changes, a skeleton of the module's, other blueprints) stops it:
/// the window stays, showing why or what Make would do now (`Some`).
fn make(app: &mut Moonglow, mut w: NewPaletteWindow) -> Option<NewPaletteWindow> {
    // (Palette Categories on this kind with changes: its OK would put back
    // its list. Another kind's stays as it is.)
    let up = app.palette_categories.as_ref().filter(|c| c.kind == w.kind).map(|c| c.changed);
    if up == Some(true) {
        w.error = Some("Palette Categories has changes: OK or Cancel them first".into());
        return Some(w);
    }
    let ws = app.ws.as_mut()?;
    if let Err(e) = ws.flush() {
        w.error = Some(e.to_string());
        return Some(w);
    }
    let own = ws.module.contains(&w.kind.skeleton_key());
    if own && !w.asking {
        (w.own, w.asking) = (true, true);
        return Some(w);
    }
    let made = match plan(app, &w) {
        Ok(made) => made,
        Err(e) => {
            w.error = Some(e);
            return Some(w);
        }
    };
    // (Not what the window said: it shows what Make does now, for another
    // click.)
    if w.plan.as_ref().is_some_and(|(_, shown)| shown.as_ref() != Ok(&made)) {
        let key = w.plan_key();
        w.plan = Some((key, Ok(made)));
        w.error = Some("The module changed: this is what Make does now".into());
        return Some(w);
    }
    match app.apply(new_palette_command(w.kind, &made)) {
        Ok(()) => {
            if up.is_some() {
                app.palette_categories = None;
            }
            // (Another kind's window stays, with its changes.)
            if app.palette_categories.is_none() {
                open(app, w.kind);
            }
            None
        }
        Err(e) => {
            w.error = Some(format!("New Palette: {e}"));
            Some(w)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Add Category…'s place: a category by its ID, a group by its names
    /// from the top, one of two of the same names by its categories, and
    /// the top where there is none of it.
    #[test]
    fn a_place_is_found_in_the_skeleton() {
        use mg_gff::Value;
        let named = |name: &str, id: Option<u8>, list: Vec<Struct>| {
            let mut s = Struct::new(0);
            s.set("NAME", Value::String(name.as_bytes().to_vec()));
            if let Some(id) = id {
                s.set("ID", Value::Byte(id));
            }
            if !list.is_empty() {
                s.set("LIST", Value::List(list));
            }
            s
        };
        let group = |name: &str, list| named(name, None, list);
        let cat = |name: &str, id| named(name, Some(id), Vec::new());
        let mut g = Gff::new(*b"ITP ");
        let mut placeholder = group("Camps", Vec::new());
        placeholder.set("TYPE", Value::Byte(0));
        let main = vec![
            placeholder,
            group("Camps", vec![cat("Ruins", 3), group("Old", vec![cat("Ruins", 4)])]),
            group("Old", vec![cat("Towns", 5)]),
            group("Camps", vec![group("Empty", Vec::new()), cat("Ships", 6)]),
            group("Bare", Vec::new()),
        ];
        g.root.set("MAIN", Value::List(main));
        let name = |n: &Struct| match palette::node_name(n) {
            palette::PaletteName::Text(t) => String::from_utf8(t).unwrap(),
            palette::PaletteName::StrRef(_) => String::new(),
        };
        let at = |place: Place| find(&g, &name, &place);
        let of = |names: &[&str], ids: &[u8]| {
            Place::In(names.iter().map(|n| n.to_string()).collect(), ids.to_vec())
        };
        assert_eq!(at(Place::Top), None);
        assert_eq!(at(Place::Beside(4)), Some(vec![1, 1, 0]));
        assert_eq!(at(Place::Beside(9)), None);
        assert_eq!(at(of(&["Old"], &[5])), Some(vec![2]), "not the one in Camps");
        assert_eq!(at(of(&["Camps", "Old"], &[4])), Some(vec![1, 1]));
        assert_eq!(at(of(&["Camps"], &[6])), Some(vec![3]));
        assert_eq!(at(of(&["Camps"], &[3, 4])), Some(vec![1]));
        assert_eq!(at(of(&["Camps"], &[4])), Some(vec![1]), "by one under a group in it");
        assert_eq!(at(of(&["Camps"], &[])), None, "not told apart");
        assert_eq!(at(of(&["Bare"], &[])), Some(vec![4]), "nothing in it");
        assert_eq!(at(of(&["Gone"], &[3])), None);
    }
    use mg_gff::Value;

    /// The window names a node as every other reader of a palette does
    /// (`palette::node_name`, Aurora's reading): by its STRREF before a
    /// NAME written out. It read the NAME first (the review's B29).
    #[test]
    fn a_node_is_named_by_its_strref_before_its_name_written_out() {
        let app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let node = |fields: &[(&str, Value)]| {
            let mut s = Struct::new(0);
            for (label, value) in fields {
                s.set(label, value.clone());
            }
            s
        };
        let text = |t: &str| Value::String(t.as_bytes().to_vec());
        let both = node(&[("NAME", text("Sk")), ("STRREF", Value::Dword(6688))]);
        let p = Pending::default();
        assert_eq!(name_of(&app, &p, &both), "(StrRef 6688)", "no talk table here: the number");
        assert_eq!(name_of(&app, &p, &node(&[("NAME", text("Named"))])), "Named");
        assert_eq!(name_of(&app, &p, &node(&[("DELETE_ME", text("Older"))])), "Older");
        let named = node(&[("NAME", text("Named")), ("DELETE_ME", text("Old"))]);
        assert_eq!(name_of(&app, &p, &named), "Named");
        for n in [&both, &named] {
            let codepage = mg_core::Codepage::default();
            let read = match palette::node_name(n) {
                palette::PaletteName::Text(t) => palette::text_of(&t, codepage),
                palette::PaletteName::StrRef(r) => format!("(StrRef {r})"),
            };
            assert_eq!(name_of(&app, &p, n), read, "as the one reading names it");
        }
    }
}
