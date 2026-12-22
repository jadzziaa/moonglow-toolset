//! Choosing blueprints from a palette (the encounter's creatures, a store's
//! items), and what the editors need to know about the chosen ones.

use mg_uikit::scrolling::NestedScroll as _;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use egui::Ui;
use egui::collapsing_header::CollapsingState;
use mg_core::ResRef;
use mg_gff::{Gff, Struct};
use mg_module::palette::{BlueprintKind, Palette, PaletteNode};
use mg_resman::ResKey;

use super::Form;
use crate::list_keys::{ListKeys, TreeRow, branch_row, tree_at, tree_keys};
use crate::menu::{self, MenuGroup};
use crate::palette_view;

impl Form<'_> {
    /// A blueprint's fields, as [`blueprint`] reads them, kept until the
    /// module changes ([`Kept`]).
    pub(crate) fn kept_blueprint(
        &mut self,
        kind: BlueprintKind,
        resref: ResRef,
    ) -> Option<Arc<Struct>> {
        let key = ResKey::new(resref, kind.restype());
        let revision = self.app.ws.as_ref().map(mg_edit::Workspace::revision);
        let kept = &mut self.app.palette.kept;
        if kept.revision != revision {
            kept.revision = revision;
            kept.blueprints.clear();
        }
        if let Some(b) = kept.blueprints.get(&key) {
            return b.clone();
        }
        let b = blueprint(self.app, kind, resref).map(Arc::new);
        self.app.palette.kept.blueprints.insert(key, b.clone());
        b
    }

    /// The names of a type's blueprints, from the standard and the custom
    /// palette; kept while the palettes are the same.
    pub(crate) fn blueprint_names(&mut self, kind: BlueprintKind) -> Arc<HashMap<ResRef, String>> {
        fn walk(n: &PaletteNode, game: &mg_rules::GameData, out: &mut HashMap<ResRef, String>) {
            for b in &n.blueprints {
                out.insert(b.resref, b.name.text(game));
            }
            for c in &n.children {
                walk(c, game, out);
            }
        }
        let palettes = [false, true].map(|custom| palette_view::palette(self.app, kind, custom));
        let same = |a: &Option<Arc<Palette>>, b: &Option<Arc<Palette>>| match (a, b) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if let Some((from, names)) = self.app.palette.kept.names.get(&kind)
            && same(&from[0], &palettes[0])
            && same(&from[1], &palettes[1])
        {
            return names.clone();
        }
        let mut out = HashMap::new();
        let Some(game) = self.app.game.as_deref() else { return Arc::new(out) };
        for p in palettes.iter().flatten() {
            for n in &p.nodes {
                walk(n, game, &mut out);
            }
        }
        let out = Arc::new(out);
        self.app.palette.kept.names.insert(kind, (palettes, out.clone()));
        out
    }

    /// The blueprint chosen (clicked) in a type's palette picker.
    pub(crate) fn palette_chosen(&self, ui: &Ui, kind: BlueprintKind) -> Option<ResRef> {
        let state_id = self.id(&format!("picker-{}", kind.name()));
        ui.data(|d| d.get_temp::<(bool, String, Option<ResRef>)>(state_id)).and_then(|s| s.2)
    }

    /// Find in Palette: asks the palette picker for `kind` to choose the
    /// blueprint `resref`, open the branches above it and scroll the tree
    /// to it. This happens the next time the picker is drawn
    /// ([`palette_picker`]).
    pub(crate) fn find_in_palette(&self, ui: &Ui, kind: BlueprintKind, resref: ResRef) {
        let state_id = self.id(&format!("picker-{}", kind.name()));
        ui.data_mut(|d| d.insert_temp(reveal_id(state_id), Reveal { resref, at: None, frames: 0 }));
    }

    /// A palette to choose blueprints from: Standard or Custom, a filter and
    /// the tree; a click chooses, a double-click or `add` takes it. The
    /// blueprint taken. `height`: the tree's at most.
    pub(crate) fn palette_picker(
        &mut self,
        ui: &mut Ui,
        kind: BlueprintKind,
        add: &str,
        height: Option<f32>,
    ) -> Option<ResRef> {
        let state_id = self.id(&format!("picker-{}", kind.name()));
        palette_picker(self.app, ui, kind, add, state_id, height)
    }

    /// [`palette_picker`](Self::palette_picker) with `below` drawn under
    /// it and kept in sight: the tree ends above it, however much of it is
    /// opened out (scrolling inside), rather than push it out of the pane.
    pub(crate) fn palette_picker_over(
        &mut self,
        ui: &mut Ui,
        kind: BlueprintKind,
        add: &str,
        below: impl FnOnce(&mut Self, &mut Ui),
    ) -> Option<ResRef> {
        let state_id = self.id(&format!("picker-{}", kind.name()));
        // (As tall as it was drawn last.)
        let room_id = state_id.with("below");
        let room: f32 = ui.data(|d| d.get_temp(room_id)).unwrap_or(0.0);
        let button = ui.spacing().interact_size.y + 2.0 * ui.spacing().item_spacing.y;
        // (Under Standard and Custom, and Find.)
        let top = ui.cursor().top() + 2.0 * button;
        let height = (ui.clip_rect().bottom() - top - button - room).max(120.0);
        // (Stacked over an inventory's contents: no more than its share of
        // the view, the contents in sight under it.)
        let height = super::inventory::stacked_tree(ui).map_or(height, |most| height.min(most));
        let taken = palette_picker(self.app, ui, kind, add, state_id, Some(height));
        let drawn = ui.scope(|ui| below(self, ui)).response.rect.height();
        let room = if drawn > 0.0 { drawn + ui.spacing().item_spacing.y } else { 0.0 };
        ui.data_mut(|d| d.insert_temp(room_id, room));
        taken
    }
}

/// A palette to choose blueprints from (see [`Form::palette_picker`]), its
/// state kept under `state_id`; its tree `height` points tall, or (`None`)
/// down to the bottom of what shows, its button below.
pub(crate) fn palette_picker(
    app: &mut crate::Moonglow,
    ui: &mut Ui,
    kind: BlueprintKind,
    add: &str,
    state_id: egui::Id,
    height: Option<f32>,
) -> Option<ResRef> {
    // (custom palette, filter, chosen blueprint)
    let (mut custom, mut filter, mut chosen): (bool, String, Option<ResRef>) =
        ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
    let (mut taken, mut viewed) = (None, None);
    // Find in Palette: look for the blueprint in the standard palette,
    // then in the custom one, and choose it in the first that has it.
    // Clear the search if it hides the blueprint.
    let mut reveal: Option<Reveal> = ui.data(|d| d.get_temp(reveal_id(state_id)));
    if let Some(r) = reveal.as_mut().filter(|r| r.at.is_none()) {
        let found = [false, true].into_iter().find_map(|c| {
            let p = palette_view::palette(app, kind, c)?;
            path_to(&p, r.resref).map(|path| (c, p, path))
        });
        match (found, app.game.as_deref()) {
            (Some((c, p, path)), Some(game)) => {
                custom = c;
                chosen = Some(r.resref);
                let searched = !mg_core::text::Needle::new(&filter).is_empty();
                if searched && !Found::new(&p, game, &filter).blueprints.contains(&r.resref) {
                    filter.clear();
                }
                r.at = Some(path);
            }
            _ => reveal = None,
        }
    }
    super::row(ui, |ui| {
        ui.selectable_value(&mut custom, false, "Standard Palette");
        ui.selectable_value(&mut custom, true, "Custom Palette");
    });
    let find =
        crate::widgets::SearchField::new(state_id.with("find"), &mut filter).hint("Find").show(ui);
    let palette = palette_view::palette(app, kind, custom);
    let game = app.game.as_deref();
    let button = ui.spacing().interact_size.y + 2.0 * ui.spacing().item_spacing.y;
    let height =
        height.unwrap_or_else(|| (ui.clip_rect().bottom() - ui.cursor().top() - button).max(200.0));
    // What the search finds, kept while the palette and the search are the
    // same: it was worked out again a level of the tree at a time, every
    // frame (8 ms over 8,000 blueprints).
    let searched = !mg_core::text::Needle::new(&filter).is_empty();
    let found = match (&palette, game) {
        (Some(p), Some(game)) if searched => {
            let kept = app.palette.kept.found.get(&(kind, custom));
            Some(match kept {
                Some((from, search, f)) if Arc::ptr_eq(from, p) && *search == filter => f.clone(),
                _ => {
                    let f = Arc::new(Found::new(p, game, &filter));
                    let keep = (p.clone(), filter.clone(), f.clone());
                    app.palette.kept.found.insert((kind, custom), keep);
                    f
                }
            })
        }
        _ => None,
    };
    // The branches' folds while a search is there are their own: cleared,
    // the tree is folded as it was before, as the palette's is. A change of
    // the search (or of the palette shown with it) opens the branches it
    // finds in, once: they fold again after, as the palette's and the
    // module tree's do. (Held open, a click on a branch was undone the next
    // frame, as a builder reported of the item's Available Properties.)
    let folds = if searched { state_id.with("searched") } else { state_id };
    let said = format!("{custom}/{filter}/{}", found.is_some());
    if crate::widgets::text_changed(ui, state_id.with("find-typed"), &said)
        && let Some(f) = &found
    {
        for path in f.branches.keys() {
            let mut state =
                CollapsingState::load_with_default_open(ui.ctx(), branch_id(folds, path), false);
            state.set_open(true);
            state.store(ui.ctx());
        }
    }
    let game = app.game.as_deref();
    // The tree is one Tab stop: the arrows, Home and End and the letters
    // typed move along its rows (branches and blueprints) while it has
    // the keyboard (a click, or Down from Find), Right and Left open and
    // fold. Its rows, as they show, are listed only when a key needs them.
    let tree_id = state_id.with("tree-keys");
    let cursor_id = tree_id.with("cursor");
    let mut cursor: Option<Vec<usize>> = ui.data(|d| d.get_temp(cursor_id)).flatten();
    let shows = reveal.as_ref().and_then(|r| Some((r.at.as_deref()?, r.resref)));
    if shows.is_some() {
        cursor = None;
    }
    let owns = ui.memory(|m| m.has_focus(tree_id));
    let find_focused = find.response.has_focus();
    let need = if owns || find_focused { KeyNeed::of(ui) } else { KeyNeed::default() };
    let need_rows = (owns && (need.nav || need.fold || need.type_ahead))
        || (find_focused && !owns && need.handoff);
    let need_names = owns && need.type_ahead;
    let mut rows: Vec<TreeRow<ResRef>> = Vec::new();
    let mut owned_names: Vec<String> = Vec::new();
    if need_rows && let (Some(p), Some(game)) = (&palette, game) {
        let mut path = Vec::new();
        for (i, node) in p.nodes.iter().enumerate() {
            path.push(i);
            flatten(
                ui,
                &mut rows,
                need_names.then_some(&mut owned_names),
                node,
                game,
                found.as_deref(),
                shows,
                folds,
                &mut path,
            );
            path.pop();
        }
    }
    let non_empty = palette.as_ref().is_some_and(|p| match &found {
        Some(f) => !f.branches.is_empty(),
        None => !p.nodes.is_empty(),
    });
    let placeholders: Vec<&str> =
        if need_rows && !need_names { vec![""; rows.len()] } else { Vec::new() };
    let shown_owned: Vec<&str> = owned_names.iter().map(String::as_str).collect();
    let names: &[&str] = if need_names {
        &shown_owned
    } else if need_rows {
        &placeholders
    } else if owns && non_empty {
        &[""]
    } else {
        &[]
    };
    let at = if need_rows { tree_at(&rows, cursor.as_deref(), chosen.as_ref()) } else { None };
    let mut keys =
        ListKeys::begin(ui, tree_id, "Palette", names, at, Some(&find.response)).tree(ui);
    let to = tree_keys(ui, &keys, &rows, at, |p| branch_id(folds, p));
    let keyed = to.is_some();
    match to.and_then(|i| rows.get(i)) {
        Some(TreeRow::Branch(p, _)) => cursor = Some(p.clone()),
        Some(TreeRow::Leaf(_, b)) => {
            chosen = Some(*b);
            cursor = None;
        }
        None => {}
    }
    let list = egui::ScrollArea::vertical().id_salt(state_id.with("tree")).max_height(height);
    let mut shown = false;
    let out = list.auto_shrink([false, true]).show_nested(ui, |ui| {
        mg_uikit::list_rows(ui);
        if let (Some(p), Some(game)) = (palette, game) {
            let mut at = Tree {
                game,
                found: found.as_deref(),
                chosen: &mut chosen,
                taken: &mut taken,
                viewed: &mut viewed,
                reveal: shows,
                shown: &mut shown,
                cursor: &mut cursor,
                owns,
                keyed,
                keys: &mut keys,
            };
            let mut path = Vec::new();
            for (i, node) in p.nodes.iter().enumerate() {
                path.push(i);
                at.branch(ui, node, folds, &mut path, (kind, add));
                path.pop();
            }
        }
    });
    keys.end(ui, crate::list_keys::taken(&out));
    ui.data_mut(|d| d.insert_temp(cursor_id, cursor));
    if ui.add_enabled(chosen.is_some(), egui::Button::new(add)).clicked() {
        taken = chosen;
    }
    if let Some(r) = viewed {
        palette_view::view_blueprint(app, ResKey::new(r, kind.restype()));
    }
    // Keep the request until the blueprint's row is in view. The branches
    // above it take a few frames to open, and the tree scrolls as they do.
    // Give up after 60 frames (about a second) if the row never appears.
    match reveal {
        Some(mut r) if !shown && r.frames < 60 => {
            r.frames += 1;
            ui.data_mut(|d| d.insert_temp(reveal_id(state_id), r));
            ui.ctx().request_repaint();
        }
        _ => ui.data_mut(|d| d.remove::<Reveal>(reveal_id(state_id))),
    }
    ui.data_mut(|d| d.insert_temp(state_id, (custom, filter, chosen)));
    taken
}

/// The key under which a picker stores a pending Find in Palette request.
fn reveal_id(state_id: egui::Id) -> egui::Id {
    state_id.with("reveal")
}

/// A pending Find in Palette request. `at` is the tree path of the branch
/// that holds the blueprint, set once it has been found. `frames` counts
/// the frames the request has waited for the row to come into view.
#[derive(Debug, Clone)]
struct Reveal {
    resref: ResRef,
    at: Option<Vec<usize>>,
    frames: u32,
}

/// The tree path (child indices) of the first branch of `p` that holds
/// `resref`.
fn path_to(p: &Palette, resref: ResRef) -> Option<Vec<usize>> {
    palette_view::path_in(&p.nodes, resref)
}

/// What the editors read of blueprints every frame, kept: blueprints'
/// fields until the module changes (its revision), their names while the
/// palettes they come from are the same; all of it until the game data
/// changes (`PaletteView::forget_game_data`).
#[derive(Debug, Default)]
pub(crate) struct Kept {
    /// The workspace revision `blueprints` were read at.
    revision: Option<u64>,
    blueprints: HashMap<ResKey, Option<Arc<Struct>>>,
    /// By kind: the palettes the names were read from (standard,
    /// custom), and the names.
    #[allow(clippy::type_complexity)]
    names: HashMap<BlueprintKind, ([Option<Arc<Palette>>; 2], Arc<HashMap<ResRef, String>>)>,
    /// By kind and palette (custom or not): what a picker's search found,
    /// with the palette and the search it was found for.
    #[allow(clippy::type_complexity)]
    found: HashMap<(BlueprintKind, bool), (Arc<Palette>, String, Arc<Found>)>,
    /// The workspace revision `targets` were read at.
    pub(super) targets_revision: Option<u64>,
    /// The objects a window of several edits together, as its list pages
    /// take them (`Form::list_targets`).
    #[allow(clippy::type_complexity)]
    pub(super) targets:
        HashMap<(ResKey, mg_edit::GffPath, crate::widgets::Also), Arc<Vec<mg_edit::lists::Target>>>,
    /// The last of `targets` asked for, found again by its objects' list
    /// itself (the same `Arc`): hashing the list of 5,000 objects the
    /// Properties panel edits together took a quarter of its frame.
    #[allow(clippy::type_complexity)]
    pub(super) targets_last: Option<(
        (ResKey, mg_edit::GffPath, crate::widgets::Also),
        Arc<Vec<mg_edit::lists::Target>>,
    )>,
}

/// A blueprint's fields: the module's, else the game's.
pub(crate) fn blueprint(
    app: &mut crate::Moonglow,
    kind: BlueprintKind,
    resref: ResRef,
) -> Option<Struct> {
    let key = ResKey::new(resref, kind.restype());
    if let Some(root) = app.ws.as_mut().and_then(|ws| ws.doc(&key).ok().map(|g| g.root.clone())) {
        return Some(root);
    }
    let data = app.game.as_deref()?.resman.get(&key).ok()?;
    Gff::read(&data).ok().map(|g| g.root)
}

/// Set by a page that equips items (a creature's inventory) before its
/// picker is drawn: the rows' menu then offers Equip.
pub(crate) fn can_equip_id() -> egui::Id {
    egui::Id::unique("item-picker-can-equip")
}

/// The item a picker row's Equip was chosen for, for the page to take.
pub(crate) fn equip_asked_id() -> egui::Id {
    egui::Id::unique("item-picker-equip-asked")
}

/// Which keyboard inputs this frame need a `ListKeys` list or tree to build
/// its rows or row names: on idle frames, callers skip flattening the tree or
/// computing off-screen row names while still keeping `ListKeys` active
/// (passing `&[""]` for non-empty focused lists so `tree::typed_row` still
/// blocks held camera keys via `take_letters`).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct KeyNeed {
    /// Any of the four hand-off keys from a neighbouring Find field
    /// (`ArrowUp`, `ArrowDown`, `PageUp`, `PageDown`).
    pub handoff: bool,
    /// Any of the six list navigation keys (`handoff` plus `Home`, `End`).
    pub nav: bool,
    /// Tree fold keys (`ArrowLeft`, `ArrowRight`).
    pub fold: bool,
    /// An event that could feed `tree::typed_row` (non-empty `Event::Text` or
    /// an unmodified single ASCII alphanumeric key press).
    pub type_ahead: bool,
}

impl KeyNeed {
    pub(super) fn of(ui: &Ui) -> KeyNeed {
        if ui.ctx().dragged_id().is_some() {
            return KeyNeed::default();
        }
        ui.input(|i| {
            let m = i.modifiers;
            let text_ok = !(m.ctrl || m.alt || m.command || m.mac_cmd);
            let mut need = KeyNeed::default();
            for e in &i.events {
                match e {
                    egui::Event::Text(t) if text_ok && !t.is_empty() => {
                        need.type_ahead = true;
                    }
                    egui::Event::Key { key, pressed: true, .. } => match key {
                        egui::Key::ArrowUp
                        | egui::Key::ArrowDown
                        | egui::Key::PageUp
                        | egui::Key::PageDown => {
                            need.handoff = true;
                            need.nav = true;
                        }
                        egui::Key::Home | egui::Key::End => {
                            need.nav = true;
                        }
                        egui::Key::ArrowLeft | egui::Key::ArrowRight => {
                            need.fold = true;
                        }
                        _ if text_ok && m.is_none() => {
                            let name = key.name();
                            if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() {
                                need.type_ahead = true;
                            }
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
            need
        })
    }
}

/// Draws uniform-height list rows `0..count` inside a vertical `ScrollArea`
/// with `mg_uikit::list_rows`, coalescing off-screen rows into single
/// `allocate_space` blocks (O(visible) on idle frames). If `must_draw` is
/// `Some(i)`, row `i` is drawn even when out of sight so `scroll_to_me` brings
/// it into view on keyboard navigation, context-menu key, or reveal.
pub(super) fn virtual_rows(
    ui: &mut Ui,
    count: usize,
    must_draw: Option<usize>,
    mut draw: impl FnMut(&mut Ui, usize),
) {
    if count == 0 {
        return;
    }
    let height = ui.spacing().interact_size.y;
    let gap = ui.spacing().item_spacing.y;
    let step = (height + gap).max(1.0);
    let clip = ui.clip_rect();
    let x_vis =
        clip.x_range().intersects(egui::Rangef::new(ui.cursor().min.x, ui.cursor().min.x + 1.0));
    let skip_space = |ui: &mut Ui, n: usize| {
        if n > 0 {
            ui.allocate_space(egui::vec2(1.0, n as f32 * step - gap));
        }
    };
    if !x_vis && must_draw.is_none() {
        skip_space(ui, count);
        return;
    }
    let top = ui.cursor().top();
    let first = if x_vis {
        (((clip.top() - height - top) / step).floor().max(0.0) as usize).min(count)
    } else {
        count
    };
    let mut i = 0;
    if let Some(m) = must_draw.filter(|&m| m < first) {
        skip_space(ui, m);
        draw(ui, m);
        i = m + 1;
    }
    skip_space(ui, first - i);
    i = first;
    while i < count {
        if ui.cursor().top() > clip.bottom() {
            break;
        }
        draw(ui, i);
        i += 1;
    }
    if let Some(m) = must_draw.filter(|&m| m >= i && m < count) {
        skip_space(ui, m - i);
        draw(ui, m);
        i = m + 1;
    }
    skip_space(ui, count - i);
}

/// What a search finds in a palette: the blueprints, and the branches
/// that hold one (by their places in the tree, with each branch's own
/// matching blueprint indices).
#[derive(Debug, Default)]
pub(crate) struct Found {
    blueprints: HashSet<ResRef>,
    branches: HashMap<Vec<usize>, Vec<usize>>,
}

impl Found {
    /// Every word of `typed` in a blueprint's name or its ResRef, as the
    /// palettes find them.
    fn new(p: &Palette, game: &mg_rules::GameData, typed: &str) -> Found {
        fn walk(
            n: &PaletteNode,
            path: &mut Vec<usize>,
            finds: &dyn Fn(&str, ResRef) -> bool,
            game: &mg_rules::GameData,
            out: &mut Found,
        ) -> bool {
            let mut matched = Vec::new();
            for (i, b) in n.blueprints.iter().enumerate() {
                if finds(&b.name.text(game), b.resref) {
                    out.blueprints.insert(b.resref);
                    matched.push(i);
                }
            }
            let mut any = !matched.is_empty();
            for (i, c) in n.children.iter().enumerate() {
                path.push(i);
                any |= walk(c, path, finds, game, out);
                path.pop();
            }
            if any {
                out.branches.insert(path.clone(), matched);
            }
            any
        }
        let filter = mg_core::text::Needle::new(typed);
        let finds = |name: &str, resref: ResRef| {
            filter.finds_in(&[&mg_core::text::fold(name), &resref.to_string().to_ascii_lowercase()])
        };
        let mut out = Found::default();
        for (i, n) in p.nodes.iter().enumerate() {
            walk(n, &mut vec![i], &finds, game, &mut out);
        }
        out
    }
}

/// A palette's tree as a picker draws it: what the search found (none:
/// every blueprint), the blueprint chosen and the one taken. It also holds
/// the blueprint opened with Properties, the blueprint Find in Palette is
/// showing (its branch's path and its resref), and whether that
/// blueprint's row is in view.
struct Tree<'a> {
    game: &'a mg_rules::GameData,
    found: Option<&'a Found>,
    chosen: &'a mut Option<ResRef>,
    taken: &'a mut Option<ResRef>,
    viewed: &'a mut Option<ResRef>,
    reveal: Option<(&'a [usize], ResRef)>,
    shown: &'a mut bool,
    /// The branch the keys or a click left the cursor on (none: the
    /// blueprint chosen is the cursor).
    cursor: &'a mut Option<Vec<usize>>,
    /// The tree has the keyboard.
    owns: bool,
    /// A key moved the cursor this frame: its row is drawn, out of sight
    /// too, to be scrolled to.
    keyed: bool,
    keys: &'a mut ListKeys,
}

/// The id of a palette tree's branch's fold, at `path`.
fn branch_id(salt: egui::Id, path: &[usize]) -> egui::Id {
    salt.with(("branch", path))
}

/// A palette tree's rows as they show (the branches folded or open, the
/// search's), with their names when type-ahead needs them (`names.is_some()`).
#[allow(clippy::too_many_arguments)]
fn flatten(
    ui: &Ui,
    rows: &mut Vec<TreeRow<ResRef>>,
    mut names: Option<&mut Vec<String>>,
    node: &PaletteNode,
    game: &mg_rules::GameData,
    found: Option<&Found>,
    reveal: Option<(&[usize], ResRef)>,
    salt: egui::Id,
    path: &mut Vec<usize>,
) {
    let matched = match found {
        Some(f) => match f.branches.get(path.as_slice()) {
            Some(m) => Some(m.as_slice()),
            None => return,
        },
        None => None,
    };
    let forced = reveal.is_some_and(|(at, _)| at.starts_with(path));
    let open = forced
        || CollapsingState::load_with_default_open(ui.ctx(), branch_id(salt, path), false)
            .is_open();
    rows.push(TreeRow::Branch(path.clone(), open));
    if let Some(names) = names.as_deref_mut() {
        names.push(node.name.text(game));
    }
    if !open {
        return;
    }
    for (i, child) in node.children.iter().enumerate() {
        path.push(i);
        flatten(ui, rows, names.as_deref_mut(), child, game, found, reveal, salt, path);
        path.pop();
    }
    let push_leaf = |rows: &mut Vec<TreeRow<ResRef>>,
                     names: &mut Option<&mut Vec<String>>,
                     b: &mg_module::palette::PaletteBlueprint| {
        rows.push(TreeRow::Leaf(path.clone(), b.resref));
        if let Some(names) = names.as_deref_mut() {
            names.push(b.name.text(game));
        }
    };
    match matched {
        Some(indices) => {
            for &idx in indices {
                push_leaf(rows, &mut names, &node.blueprints[idx]);
            }
        }
        None => {
            for b in &node.blueprints {
                push_leaf(rows, &mut names, b);
            }
        }
    }
}

impl Tree<'_> {
    /// A palette branch, at `path` in the tree.
    fn branch(
        &mut self,
        ui: &mut Ui,
        node: &PaletteNode,
        salt: egui::Id,
        path: &mut Vec<usize>,
        (kind, add): (BlueprintKind, &str),
    ) {
        let matched = match self.found {
            Some(f) => match f.branches.get(path.as_slice()) {
                Some(m) => Some(m.as_slice()),
                None => return,
            },
            None => None,
        };
        // Every branch on the way to the blueprint that Find in Palette is
        // showing is open. (A search opens those with a match once, as it
        // is typed: `palette_picker`.)
        let revealing = self.reveal.is_some_and(|(at, _)| at.starts_with(path));
        let mut state =
            CollapsingState::load_with_default_open(ui.ctx(), branch_id(salt, path), false);
        if revealing {
            state.set_open(true);
        }
        let on = self.owns && self.cursor.as_deref() == Some(path.as_slice());
        let r = branch_row(ui, &mut state, on, &node.name.text(self.game));
        if r.clicked() {
            *self.cursor = Some(path.clone());
        }
        self.keys.row(ui, &r, on);
        state.show_body_indented(&r, ui, |ui| {
            for (i, child) in node.children.iter().enumerate() {
                path.push(i);
                self.branch(ui, child, salt, path, (kind, add));
                path.pop();
            }
            let shows = self.reveal.filter(|(at, _)| *at == path.as_slice()).map(|(_, r)| r);
            let special = if (self.keyed && self.cursor.is_none()) || self.keys.menu() {
                *self.chosen
            } else {
                None
            };
            let total = matched.map_or(node.blueprints.len(), <[usize]>::len);
            let bp_at = |i: usize| match matched {
                Some(indices) => &node.blueprints[indices[i]],
                None => &node.blueprints[i],
            };
            let must_draw = shows
                .or(special)
                .and_then(|target| (0..total).position(|i| bp_at(i).resref == target));
            virtual_rows(ui, total, must_draw, |ui, i| {
                let b = bp_at(i);
                self.row(ui, b, (kind, add), shows == Some(b.resref));
            });
        });
    }

    /// A blueprint's row (drawn when visible, or forced by `virtual_rows` for
    /// reveal, keyboard navigation, or context-menu key).
    fn row(
        &mut self,
        ui: &mut Ui,
        b: &mg_module::palette::PaletteBlueprint,
        (kind, add): (BlueprintKind, &str),
        reveal: bool,
    ) {
        let menu = self.keys.menu() && *self.chosen == Some(b.resref);
        let name = b.name.text(self.game);
        let label = match b.cr {
            Some(cr) => format!("{name}  (CR {cr})"),
            None => name,
        };
        let on = *self.chosen == Some(b.resref) && !(self.owns && self.cursor.is_some());
        let r = mg_uikit::list_row_drag(ui, on, label).on_hover_text(b.resref.to_string());
        self.keys.row(ui, &r, on);
        if menu {
            r.scroll_to_me(None);
        }
        if reveal {
            if ui.clip_rect().contains_rect(r.rect) {
                *self.shown = true;
            } else {
                r.scroll_to_me(Some(egui::Align::Center));
            }
        }
        if r.clicked() {
            *self.chosen = Some(b.resref);
            *self.cursor = None;
        }
        if r.double_clicked() {
            *self.taken = Some(b.resref);
        }
        // An item dragged: onto a list of items to add it, onto a
        // creature's slot to equip it.
        if kind == BlueprintKind::Item && r.drag_started() {
            r.dnd_set_drag_payload(super::inventory::Dragged::Palette(b.resref));
        }
        mg_uikit::context_menu_keyed(&r, menu, |ui| {
            menu::menu_groups(ui, |ui, group| {
                match group {
                MenuGroup::Open => {
                    if ui.button(add).clicked() {
                        *self.taken = Some(b.resref);
                        ui.close();
                    }
                }
                // (Where the page equips: a creature's inventory.)
                MenuGroup::Edit => {
                    if ui.data(|d| d.get_temp::<bool>(can_equip_id())).unwrap_or(false)
                        && ui.button("Equip").clicked()
                    {
                        ui.data_mut(|d| d.insert_temp(equip_asked_id(), b.resref));
                        ui.close();
                    }
                }
                // (Last, as in Aurora's menus.)
                MenuGroup::Properties
                    if ui
                        .button(menu::labels::PROPERTIES)
                        .on_hover_text(
                            "Open the blueprint: the module's can be edited, the game's only viewed",
                        )
                        .clicked() =>
                {
                    *self.viewed = Some(b.resref);
                    ui.close();
                }
                _ => {}
            }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_need_classifies_idle_nav_fold_and_type_ahead() {
        let run = |mut events: Vec<egui::Event>, modifiers: egui::Modifiers| {
            let ctx = egui::Context::default();
            if !modifiers.is_none() {
                events.insert(0, egui::Event::ModifiersChanged(modifiers));
            }
            let input = egui::RawInput { events, ..Default::default() };
            let mut got = KeyNeed::default();
            let _ = ctx.run_ui(input, |ui| {
                got = KeyNeed::of(ui);
            });
            got
        };
        let key = |key: egui::Key, modifiers: egui::Modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let idle = run(Vec::new(), egui::Modifiers::NONE);
        assert!(!idle.handoff && !idle.nav && !idle.fold && !idle.type_ahead);

        let down =
            run(vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)], egui::Modifiers::NONE);
        assert!(down.handoff && down.nav && !down.fold && !down.type_ahead);

        let end = run(vec![key(egui::Key::End, egui::Modifiers::NONE)], egui::Modifiers::NONE);
        assert!(!end.handoff && end.nav && !end.fold && !end.type_ahead);

        let left =
            run(vec![key(egui::Key::ArrowLeft, egui::Modifiers::NONE)], egui::Modifiers::NONE);
        assert!(!left.handoff && !left.nav && left.fold && !left.type_ahead);

        let shift_text = run(vec![egui::Event::Text("L".into())], egui::Modifiers::SHIFT);
        assert!(shift_text.type_ahead && !shift_text.nav);

        let bare_letter =
            run(vec![key(egui::Key::A, egui::Modifiers::NONE)], egui::Modifiers::NONE);
        assert!(bare_letter.type_ahead);

        let ctrl_letter =
            run(vec![key(egui::Key::A, egui::Modifiers::COMMAND)], egui::Modifiers::COMMAND);
        assert!(!ctrl_letter.type_ahead);
    }

    #[test]
    fn virtual_rows_keeps_height_and_draws_only_visible_or_forced_rows() {
        let ctx = egui::Context::default();
        let count = 200usize;
        let run = |must_draw: Option<usize>| {
            let mut drawn: Vec<(usize, f32)> = Vec::new();
            let mut content_h = 0.0f32;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300.0, 200.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| {
                egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                    mg_uikit::list_rows(ui);
                    let start = ui.cursor().top();
                    virtual_rows(ui, count, must_draw, |ui, i| {
                        let y = ui.cursor().top() - start;
                        drawn.push((i, y));
                        let _ = mg_uikit::list_row(ui, false, format!("Row {i}"));
                    });
                    content_h = ui.min_rect().height();
                });
            });
            (drawn, content_h)
        };
        let mut plain_h = 0.0f32;
        let mut pitch = 0.0f32;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(300.0, 200.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| {
            egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                mg_uikit::list_rows(ui);
                pitch = ui.spacing().interact_size.y + ui.spacing().item_spacing.y;
                for i in 0..count {
                    let _ = mg_uikit::list_row(ui, false, format!("Row {i}"));
                }
                plain_h = ui.min_rect().height();
            });
        });

        let (idle_drawn, idle_h) = run(None);
        assert!(idle_drawn.len() < 20, "only visible rows drawn: {}", idle_drawn.len());
        assert!((idle_h - plain_h).abs() < 0.5, "height matches: {idle_h} vs {plain_h}");

        let (forced_drawn, forced_h) = run(Some(150));
        assert!((forced_h - plain_h).abs() < 0.5, "height matches with must_draw");
        let (_, y150) = forced_drawn.iter().copied().find(|(i, _)| *i == 150).expect("row 150");
        assert!(
            (y150 - 150.0 * pitch).abs() < 0.5,
            "row 150 at exact y: {y150} vs {}",
            150.0 * pitch
        );
    }
}
