//! The keys of a single-choice list, as Aurora's list boxes have them
//! (Windows'): the arrows, Page Up and Page Down, Home and End move the
//! selection, and letters typed in quick succession go to the first row
//! whose name begins with them ([`crate::dialog_view::type_ahead`]: the
//! same letter again goes round the rows that begin with it). Every
//! wizard's and form's list shares it (the forms plan's C): the wizards'
//! lists, the palettes' trees ([`ListKeys::tree`], [`branch_row`],
//! [`tree_keys`]), an inventory's contents ([`ListKeys::many`]: Shift and
//! Ctrl with the arrows), the lists of check boxes ([`CheckKeys`]: Space)
//! and the lists of one choice ([`choice_list`]).
//!
//! The list is one widget to the keyboard (one Tab stop, named `id`): its
//! rows are no stops ([`mg_uikit::list_row`], [`grid_row`], sensed
//! `Sense::CLICK`; egui's `Sense::click()` and `Sense::drag()` are
//! focusable, each row a stop of its own), and
//! the keys are its own only while it has the focus: a click on a row
//! gives it, as does [`ListKeys::autofocus`] where the page has no text
//! field, so typing in a field never moves the list. From a field beside
//! it ([`ListKeys::begin`]'s `from`), the keys that move up and down
//! (and not the letters) hand the focus to the list, as in the resource
//! browser's Filter.
//!
//! Use: [`ListKeys::begin`] before the rows (it says the row the keys went
//! to, [`ListKeys::to`]), [`ListKeys::row`] for each row as it is drawn,
//! and [`ListKeys::end`] after the list with its visible rectangle.

use egui::{Id, Key, Modifiers, Rect, Response, Sense, Ui};

/// Where the list that has the keyboard is told (for [`has_keyboard`]).
fn focused_list() -> Id {
    Id::unique("list-keys-focused")
}

/// Whether the keyboard is a list's (one of these): Enter in a dialog is
/// still the dialog's main button then, as a double click on a row is.
pub(crate) fn has_keyboard(ctx: &egui::Context) -> bool {
    let list: Option<Id> = ctx.data(|d| d.get_temp(focused_list()));
    list.is_some() && ctx.memory(|m| m.focused()) == list
}

/// Says the list `id` (one of its own making, not a [`ListKeys`]) has
/// the keyboard this frame, for [`has_keyboard`].
pub(crate) fn mark_keyboard(ctx: &egui::Context, id: Id) {
    ctx.data_mut(|d| d.insert_temp(focused_list(), id));
}

/// The ring round a list (or the row at a list's cursor) while it has
/// the keyboard: the accent, as the kit's focus ring is (egui's selection
/// stroke is white, unseen on the light theme's panels).
pub(crate) fn ring(ui: &Ui) -> egui::Stroke {
    ring_of(ui.ctx())
}

fn ring_of(ctx: &egui::Context) -> egui::Stroke {
    egui::Stroke::new(1.0, mg_uikit::tokens(ctx).accent)
}

/// A key's step in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Move {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

/// The keys and what they do; the first four are the ones a text field
/// beside the list hands to it.
const KEYS: [(Key, Move); 6] = [
    (Key::ArrowUp, Move::Up),
    (Key::ArrowDown, Move::Down),
    (Key::PageUp, Move::PageUp),
    (Key::PageDown, Move::PageDown),
    (Key::Home, Move::Home),
    (Key::End, Move::End),
];
const FROM_FIELD: usize = 4;

/// The row a key goes to among `count`, from the one at `at` (none
/// chosen: the first, or the last for End), a page of `page` rows for the
/// page keys. None where there are no rows. The ends stop it: no wrap.
pub(crate) fn step(at: Option<usize>, count: usize, by: Move, page: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let page = page.max(1);
    let Some(at) = at.map(|a| a.min(last)) else {
        return Some(if by == Move::End { last } else { 0 });
    };
    Some(match by {
        Move::Up => at.saturating_sub(1),
        Move::Down => (at + 1).min(last),
        Move::PageUp => at.saturating_sub(page),
        Move::PageDown => (at + page).min(last),
        Move::Home => 0,
        Move::End => last,
    })
}

impl Move {
    /// What `key` does in a list, if it is one of the six.
    pub(crate) fn of(key: Key) -> Option<Move> {
        KEYS.iter().find(|(k, _)| *k == key).map(|(_, m)| *m)
    }
}

/// The first of the six keys pressed this frame, not taken.
pub(crate) fn pressed_move(i: &egui::InputState) -> Option<Move> {
    KEYS.into_iter().find(|(k, _)| i.key_pressed(*k)).map(|(_, m)| m)
}

/// The first of the six keys pressed this frame with no modifier, taken
/// (egui has no other use of it then).
pub(crate) fn take_move(ui: &Ui) -> Option<Move> {
    ui.input_mut(|i| KEYS.into_iter().find(|(k, _)| i.consume_key(Modifiers::NONE, *k)))
        .map(|(_, m)| m)
}

/// The rows Page Up and Page Down move in a list `seen` points tall in
/// sight, its rows `pitch` apart: the rows in sight less one (as Windows'
/// lists, the row at the edge stays in sight), at least one. Every list's
/// page keys go by it (the owner's ruling on review 5.16's WG1).
pub(crate) fn page_rows(seen: f32, pitch: f32) -> usize {
    if pitch.is_nan() || pitch <= 0.0 || !seen.is_finite() {
        return 1;
    }
    ((seen / pitch).floor() as usize).saturating_sub(1).max(1)
}

/// The page of the list `id` as it was last drawn ([`keep_page`]), for a
/// list whose keys are read before its rows are drawn; `fallback` before
/// it was ever drawn.
pub(crate) fn kept_page(ctx: &egui::Context, id: Id, fallback: usize) -> usize {
    ctx.data(|d| d.get_temp::<usize>(id.with("page"))).unwrap_or(fallback)
}

/// Keeps the page of the list `id`, `seen` points tall in sight with its
/// rows `pitch` apart ([`page_rows`]), for [`kept_page`].
pub(crate) fn keep_page(ctx: &egui::Context, id: Id, seen: f32, pitch: f32) {
    ctx.data_mut(|d| d.insert_temp(id.with("page"), page_rows(seen, pitch)));
}

fn handoff(ui: &Ui, from: Option<&Response>) -> bool {
    from.is_some_and(|f| f.has_focus())
        && ui.input(|i| KEYS[..FROM_FIELD].iter().any(|(k, _)| i.key_pressed(*k)))
}

/// A tree needs its flat list of rows only for keyboard input. Even
/// between repeats, held letters still belong to it rather than the camera.
pub(crate) fn tree_input(ui: &Ui, id: Id, from: Option<&Response>) -> bool {
    if ui.ctx().dragged_id().is_some() {
        return false;
    }
    if !ui.memory(|m| m.has_focus(id)) {
        return handoff(ui, from);
    }
    crate::palette_view::take_letters(ui.ctx());
    ui.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. }))
    })
}

/// A list's keys for a frame.
pub(crate) struct ListKeys {
    id: Id,
    name: String,
    /// The row (among those shown) the keys went to this frame.
    to: Option<usize>,
    /// A row's height and the gap under it, as the first row drawn had it.
    pitch: f32,
    /// A row was clicked this frame.
    clicked: bool,
    /// A tree's list ([`ListKeys::tree`]): Left and Right are its own.
    tree: bool,
    /// Right (true) or Left (false) pressed in a tree this frame.
    fold: Option<bool>,
    /// The row chosen as the frame began, and how many there are.
    at: Option<usize>,
    count: usize,
    /// The row the keys went to was found by the letters typed (not an
    /// arrow, page key, Home or End): chosen alone, Shift or Ctrl held
    /// or not (a capital letter is typed with Shift).
    typed: bool,
    /// Letters are being typed (within the type-ahead's pause, this
    /// frame's included): a space is the name's, not Space's action.
    typing: bool,
    /// The context menu's key was pressed with the list's keyboard: the
    /// chosen row's menu opens ([`ListKeys::menu`]).
    menu: bool,
}

impl ListKeys {
    /// The keys of the list `id` (named `name` to a screen reader) over
    /// `names`, the shown rows' names, `at` the row chosen among them.
    /// `from` is a text field beside it, if there is one.
    pub(crate) fn begin(
        ui: &Ui,
        id: Id,
        name: &str,
        names: impl IntoIterator<Item: AsRef<str>, IntoIter: ExactSizeIterator + Clone>,
        at: Option<usize>,
        from: Option<&Response>,
    ) -> ListKeys {
        let names = names.into_iter();
        let mut keys = ListKeys {
            id,
            name: name.to_string(),
            to: None,
            pitch: 0.0,
            clicked: false,
            tree: false,
            fold: None,
            at,
            count: names.len(),
            typed: false,
            typing: false,
            menu: false,
        };
        let handed = handoff(ui, from);
        if handed {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let own = handed || ui.memory(|m| m.has_focus(id));
        if !own || ui.ctx().dragged_id().is_some() {
            return keys;
        }
        keys.menu = !handed && ui.input_mut(mg_uikit::take_menu_key);
        let page = kept_page(ui.ctx(), id, 8);
        let allowed = if handed { FROM_FIELD } else { KEYS.len() };
        let mut cursor = at;
        for (key, by) in KEYS[..allowed].iter().copied() {
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                cursor = step(cursor, names.len(), by, page);
                keys.to = cursor;
            }
        }
        if handed {
            return keys;
        }
        // Only typing needs the names. An inventory can pass a lazy
        // iterator, even when a held arrow key is moving through it.
        let folded = std::cell::OnceCell::new();
        let seek = |from: Option<usize>, typed: &str| {
            let texts: &Vec<String> = folded
                .get_or_init(|| names.clone().map(|n| mg_core::text::fold(n.as_ref())).collect());
            let from = from.unwrap_or(texts.len().saturating_sub(1));
            crate::dialog_view::type_ahead(texts, from, &mg_core::text::fold(typed))
        };
        if names.len() != 0
            && let Some(row) = crate::tree::typed_row(ui, id.with("typed"), cursor, &seek)
        {
            keys.to = Some(row);
            keys.typed = true;
        }
        keys.typing = crate::tree::typing_ahead(ui, id.with("typed"));
        keys
    }

    /// Whether the context menu's key was pressed for the list this
    /// frame: the chosen row (the cursor's) opens its menu
    /// (`mg_uikit::context_menu_keyed`).
    pub(crate) fn menu(&self) -> bool {
        self.menu
    }

    /// Whether this frame's row was found by the letters typed
    /// ([`ListKeys::to`]): a host that selects several chooses it alone.
    pub(crate) fn typed(&self) -> bool {
        self.typed
    }

    /// Whether letters are being typed: Space then goes on with the name
    /// typed, and its action (a tick, Infinite) waits.
    pub(crate) fn typing(&self) -> bool {
        self.typing
    }

    /// The list takes the keyboard when it is first drawn (or shown again
    /// after a frame without it), where nothing else has it: for a page
    /// with no text field to type in. (Asked for every frame until it
    /// has it: a window's first pass is drawn unseen, and what is asked
    /// for there is lost.)
    pub(crate) fn autofocus(self, ui: &Ui) -> ListKeys {
        let (seen, got) = (self.id.with("autofocus"), self.id.with("autofocus-got"));
        let pass = ui.ctx().cumulative_pass_nr();
        let last: Option<u64> = ui.data(|d| d.get_temp(seen));
        ui.data_mut(|d| d.insert_temp(seen, pass));
        if last.is_none_or(|l| l + 1 < pass) {
            ui.data_mut(|d| d.insert_temp(got, false));
        }
        if !ui.data(|d| d.get_temp::<bool>(got)).unwrap_or(false) {
            if ui.memory(|m| m.has_focus(self.id)) {
                ui.data_mut(|d| d.insert_temp(got, true));
            } else if ui.memory(|m| m.focused()).is_none() {
                ui.memory_mut(|m| m.request_focus(self.id));
            }
        }
        self
    }

    /// The list is a tree's: Right opens the branch at the cursor and Left
    /// folds it (or goes to the branch a row is in), as the module tree
    /// has them; [`ListKeys::fold`] says which was pressed.
    pub(crate) fn tree(mut self, ui: &Ui) -> ListKeys {
        self.tree = true;
        if ui.memory(|m| m.has_focus(self.id)) && ui.ctx().dragged_id().is_none() {
            let none = Modifiers::NONE;
            if ui.input_mut(|i| i.consume_key(none, Key::ArrowRight)) {
                self.fold = Some(true);
            } else if ui.input_mut(|i| i.consume_key(none, Key::ArrowLeft)) {
                self.fold = Some(false);
            }
        }
        self
    }

    /// A list that selects several: Ctrl (Cmd) with the arrows, the page
    /// keys, Home and End moves too ([`ListKeys::to`]), as Shift with them
    /// does; the host reads the modifiers held, as for a click (Shift: the
    /// rows from the one chosen last; Ctrl: the row added or taken away).
    pub(crate) fn many(mut self, ui: &Ui) -> ListKeys {
        if !ui.memory(|m| m.has_focus(self.id)) || ui.ctx().dragged_id().is_some() {
            return self;
        }
        let page = kept_page(ui.ctx(), self.id, 8);
        let mut cursor = self.to.or(self.at);
        for (key, by) in KEYS {
            if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key)) {
                cursor = step(cursor, self.count, by, page);
                self.to = cursor;
            }
        }
        self
    }

    /// In a tree, Right (open: true) or Left (fold: false) this frame.
    pub(crate) fn fold(&self) -> Option<bool> {
        self.fold
    }

    /// Whether the list has the keyboard (as this frame began).
    pub(crate) fn owns(&self, ui: &Ui) -> bool {
        ui.memory(|m| m.has_focus(self.id))
    }

    /// The row (among those shown) a key went to this frame, if one did.
    pub(crate) fn to(&self) -> Option<usize> {
        self.to
    }

    /// A row as it is drawn, `chosen` if it is the row chosen (after the
    /// keys): a click gives the list the keyboard, and the row a key went
    /// to is scrolled into sight.
    pub(crate) fn row(&mut self, ui: &Ui, row: &Response, chosen: bool) {
        if self.pitch == 0.0 {
            self.pitch = row.rect.height() + ui.spacing().item_spacing.y;
        }
        // (The list's own widget is made at the end, and egui takes the
        // focus from a widget the pointer clicked beside: the keyboard is
        // given then.)
        self.clicked |= row.clicked();
        if chosen && self.to.is_some() {
            row.scroll_to_me(None);
        }
    }

    /// The end of the list, `shown` the rectangle its rows scroll in:
    /// the list as one widget the keyboard can be given to, with a ring
    /// round it while it has the keyboard, and the rows a page holds kept
    /// for Page Up and Page Down.
    pub(crate) fn end(self, ui: &Ui, shown: Rect) {
        let list = ui.interact(shown, self.id, Sense::focusable_noninteractive());
        if self.clicked {
            ui.memory_mut(|m| m.request_focus(self.id));
        }
        let name = self.name;
        list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::List, true, &name));
        if self.clicked || list.has_focus() {
            let keep = egui::EventFilter {
                horizontal_arrows: self.tree,
                vertical_arrows: true,
                tab: false,
                escape: false,
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(self.id, keep));
            ui.data_mut(|d| d.insert_temp(focused_list(), self.id));
            ui.painter().rect_stroke(shown, 2.0, ring(ui), egui::StrokeKind::Inside);
        }
        if self.pitch > 0.0 {
            keep_page(ui.ctx(), self.id, shown.height(), self.pitch);
        }
    }
}

/// Draw just the visible rows of a fixed-height list and, if needed,
/// one more to scroll to it. Leave the other rows' space and widget IDs.
pub(crate) fn virtual_rows(
    ui: &mut Ui,
    count: usize,
    reveal: Option<usize>,
    mut draw: impl FnMut(&mut Ui, usize),
) {
    let top = ui.cursor().top();
    let clip = ui.clip_rect();
    let pitch = mg_uikit::row_pitch(ui).max(1.0);
    let first = (((clip.top() - top) / pitch).floor() as usize).min(count);
    let end =
        (((clip.bottom() - top) / pitch).ceil() as usize).saturating_add(1).min(count).max(first);
    let skip = |ui: &mut Ui, n: usize| {
        if n > 0 {
            ui.allocate_space(egui::vec2(1.0, n as f32 * pitch - ui.spacing().item_spacing.y));
            ui.skip_ahead_auto_ids(n - 1);
        }
    };
    let mut next = 0;
    let before = reveal.filter(|&i| i < first);
    let after = reveal.filter(|&i| (end..count).contains(&i));
    for i in before.into_iter().chain(first..end).chain(after) {
        skip(ui, i - next);
        draw(ui, i);
        next = i + 1;
    }
    skip(ui, count - next);
}

/// What a vertical scroll area that shrinks to its rows (egui's default
/// `auto_shrink`) takes on the page, for [`ListKeys::end`]: egui's
/// `inner_rect` is the room it was given, its whole `max_height`, and the
/// list's outline drawn there ran past a short list's rows, over what is
/// under it. An area that does not shrink takes `inner_rect` itself.
pub(crate) fn taken<R>(out: &egui::scroll_area::ScrollAreaOutput<R>) -> Rect {
    let r = out.inner_rect;
    Rect::from_min_size(r.min, egui::vec2(r.width(), r.height().min(out.content_size.y)))
}

/// A row of a list laid out in a grid (a cell, not the room's width):
/// the look of egui's `selectable_label`, clicked but no Tab stop.
pub(crate) fn grid_row(ui: &mut Ui, on: bool, text: impl Into<egui::WidgetText>) -> Response {
    ui.add(egui::Button::selectable(on, text).sense(Sense::CLICK))
}

/// The keys of a list of check boxes (a creature's feats, its spells) or
/// of rows a click acts on (Special Abilities' to add): one Tab stop, the
/// arrows, the page keys, Home, End and the letters typed moving a cursor
/// (ringed) while it has the keyboard; Space acts on the row at it as a
/// click does ([`CheckKeys::space`]). The rows' boxes are no Tab stops
/// (`Checkbox::tab_stop(false)`). For rows drawn by `show_rows`, out of
/// sight ones not drawn: [`CheckKeys::scroll`] brings the cursor's in.
pub(crate) struct CheckKeys {
    keys: ListKeys,
    cursor: Option<usize>,
    cursor_id: Id,
    keyed: Option<usize>,
    space: Option<usize>,
    owns: bool,
}

impl CheckKeys {
    /// The keys of the list `id`, named `name`, over the rows `names`.
    pub(crate) fn begin(ui: &Ui, id: Id, name: &str, names: &[&str]) -> CheckKeys {
        let cursor_id = id.with("cursor");
        let cursor = ui.data(|d| d.get_temp::<usize>(cursor_id)).filter(|&c| c < names.len());
        let keys = ListKeys::begin(ui, id, name, names, cursor, None);
        let owns = keys.owns(ui);
        let keyed = keys.to();
        let cursor = keyed.or(cursor);
        // (Taken during a type-ahead too, doing nothing: "Improved C" ticks
        // no feat.)
        let pressed = owns && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space));
        let space = (pressed && !keys.typing()).then_some(cursor).flatten();
        CheckKeys { keys, cursor, cursor_id, keyed, space, owns }
    }

    /// The row Space acted on this frame, if any.
    pub(crate) fn space(&self) -> Option<usize> {
        self.space
    }

    /// In `show_rows`' rows `range` (each `mg_uikit::row_height` high, the
    /// first at the cursor): the row a key went to, out of those drawn,
    /// scrolled to.
    pub(crate) fn scroll(&self, ui: &Ui, range: &std::ops::Range<usize>) {
        if let Some(p) = self.keyed.filter(|p| !range.contains(p)) {
            let height = mg_uikit::row_height(ui);
            let top = ui.cursor().top() + (p as f32 - range.start as f32) * height;
            ui.scroll_to_rect(
                Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=top + height),
                None,
            );
        }
    }

    /// Row `k` as it is drawn: a click puts the cursor there; the cursor's
    /// ringed while the list has the keyboard.
    pub(crate) fn row(&mut self, ui: &Ui, k: usize, r: &Response) {
        if r.clicked() {
            self.cursor = Some(k);
        }
        self.keys.row(ui, r, self.cursor == Some(k));
        if self.owns && self.cursor == Some(k) {
            let stroke = ring(ui);
            ui.painter().rect_stroke(r.rect, 2.0, stroke, egui::StrokeKind::Inside);
        }
    }

    /// The end of the list, `shown` the rectangle its rows scroll in.
    pub(crate) fn end(self, ui: &Ui, shown: Rect) {
        self.keys.end(ui, shown);
        match self.cursor {
            Some(c) => {
                ui.data_mut(|d| d.insert_temp(self.cursor_id, c));
            }
            None => ui.data_mut(|d| d.remove::<usize>(self.cursor_id)),
        }
    }
}

/// What [`choice_list`] was told this frame: the row a key or a click
/// went to, and the row double-clicked.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Picked {
    pub(crate) to: Option<usize>,
    pub(crate) double: Option<usize>,
}

/// A list of `names` to choose one of (`at` the one chosen), named
/// `name`: [`mg_uikit::list_row`]s in `area` (none: in place; with
/// whether it shrinks to its rows, as its `auto_shrink` says), one Tab
/// stop with the arrows, the page keys, Home, End and the letters typed
/// inside ([`ListKeys`]). `from` is a text field beside it whose Down
/// hands it the keyboard.
pub(crate) fn choice_list(
    ui: &mut Ui,
    id: Id,
    name: &str,
    names: &[&str],
    at: Option<usize>,
    from: Option<&Response>,
    area: Option<(egui::ScrollArea, bool)>,
) -> Picked {
    let mut keys = ListKeys::begin(ui, id, name, names, at, from);
    let mut picked = Picked { to: keys.to(), double: None };
    let on = picked.to.or(at);
    let mut rows = |ui: &mut Ui| {
        mg_uikit::list_rows(ui);
        for (i, n) in names.iter().enumerate() {
            let r = mg_uikit::list_row(ui, on == Some(i), *n);
            keys.row(ui, &r, on == Some(i));
            if r.clicked() {
                picked.to = Some(i);
            }
            if r.double_clicked() {
                picked.double = Some(i);
            }
        }
    };
    let shown = match area {
        Some((area, shrinks)) => {
            use mg_uikit::scrolling::NestedScroll as _;
            let out = area.show_nested(ui, |ui| rows(ui));
            if shrinks { taken(&out) } else { out.inner_rect }
        }
        None => ui.vertical(|ui| rows(ui)).response.rect,
    };
    keys.end(ui, shown);
    picked
}

/// A tree's branch as a row of its list ([`ListKeys::tree`]): its
/// chevron and name, `chosen` filled, as wide as the room; a click opens
/// or folds it. No Tab stop: the tree is one. `state` is its fold
/// (egui's, shown under it with `show_body_indented`).
pub(crate) fn branch_row(
    ui: &mut Ui,
    state: &mut egui::collapsing_header::CollapsingState,
    chosen: bool,
    name: &str,
) -> Response {
    let icon = ui.spacing().icon_width;
    let mark = egui::IdSalt::new("branch-chevron");
    let chevron = egui::Atom::custom(mark, egui::vec2(icon, icon));
    let row = egui::Button::selectable(chosen, (chevron, name, egui::Atom::grow()))
        .min_size(egui::vec2(ui.available_width(), 0.0))
        .truncate()
        .sense(Sense::CLICK);
    let drawn = row.atom_ui(ui);
    let chevron = drawn.rect(mark);
    let r = drawn.response;
    if r.clicked() {
        state.toggle(ui);
    }
    if let Some(rect) = chevron {
        let openness = state.openness(ui.ctx());
        let mut at = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        mg_uikit::collapsing_icon(&mut at, openness, &r.clone().with_new_rect(rect));
    }
    r
}

/// A tree's row as its keys see it, in the order shown: a branch (its
/// path, and whether it is open) or a row in the branch at a path.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TreeRow<K> {
    /// A branch, its path, and whether it is open.
    Branch(Vec<usize>, bool),
    /// A row in the branch at the path.
    Leaf(Vec<usize>, K),
}

impl<K> TreeRow<K> {
    pub(crate) fn path(&self) -> &[usize] {
        match self {
            TreeRow::Branch(p, _) | TreeRow::Leaf(p, _) => p,
        }
    }
}

/// What Left or Right does at row `at` of a tree's `rows`: open or fold
/// a branch (`Fold(row, open)`), or move to a row (`To(row)`): Right on
/// an open branch to its first row, Left on a folded branch or a row to
/// the branch it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Folded {
    Fold(usize, bool),
    To(usize),
}

/// The row of a tree's `rows` its cursor is on: the branch `cursor`, or
/// (none) the row `chosen`.
pub(crate) fn tree_at<K: PartialEq>(
    rows: &[TreeRow<K>],
    cursor: Option<&[usize]>,
    chosen: Option<&K>,
) -> Option<usize> {
    rows.iter().position(|r| match (r, cursor) {
        (TreeRow::Branch(p, _), Some(c)) => p.as_slice() == c,
        (TreeRow::Leaf(_, k), None) => chosen == Some(k),
        _ => false,
    })
}

/// A tree's keys for a frame, after [`ListKeys::begin`] (with
/// [`ListKeys::tree`]): the row the arrows or Left and Right went to, if
/// any; Right and Left open and fold the branch at `at` (its fold's id
/// `fold_id` of its path).
pub(crate) fn tree_keys<K>(
    ui: &Ui,
    keys: &ListKeys,
    rows: &[TreeRow<K>],
    at: Option<usize>,
    fold_id: impl Fn(&[usize]) -> Id,
) -> Option<usize> {
    let (Some(open), Some(at)) = (keys.fold(), at) else { return keys.to() };
    match fold_step(rows, at, open) {
        Some(Folded::Fold(i, open)) => {
            let id = fold_id(rows[i].path());
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                false,
            );
            state.set_open(open);
            state.store(ui.ctx());
            keys.to()
        }
        Some(Folded::To(i)) => Some(i),
        None => keys.to(),
    }
}

pub(crate) fn fold_step<K>(rows: &[TreeRow<K>], at: usize, open: bool) -> Option<Folded> {
    let row = rows.get(at)?;
    let parent = |path: &[usize]| {
        rows.iter().position(|r| matches!(r, TreeRow::Branch(p, _) if p.as_slice() == path))
    };
    match (row, open) {
        (TreeRow::Branch(_, false), true) => Some(Folded::Fold(at, true)),
        (TreeRow::Branch(_, true), true) => (at + 1 < rows.len()).then_some(Folded::To(at + 1)),
        (TreeRow::Branch(_, true), false) => Some(Folded::Fold(at, false)),
        (TreeRow::Branch(p, false), false) => {
            let up = p.split_last().map(|(_, up)| up)?;
            (!up.is_empty()).then(|| parent(up)).flatten().map(Folded::To)
        }
        (TreeRow::Leaf(p, _), false) => parent(p).map(Folded::To),
        (TreeRow::Leaf(..), true) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ring stands out from the panels and windows it is drawn on,
    /// in both themes: it is the one sign that a list has the keyboard.
    #[test]
    fn the_ring_is_seen_on_both_themes() {
        let apart = |a: egui::Color32, b: egui::Color32| {
            let d = |x: u8, y: u8| i32::from(x).abs_diff(i32::from(y));
            d(a.r(), b.r()) + d(a.g(), b.g()) + d(a.b(), b.b())
        };
        for theme in [mg_uikit::Theme::Dark, mg_uikit::Theme::Light] {
            let ctx = egui::Context::default();
            mg_uikit::apply(&ctx, theme);
            let ring = ring_of(&ctx).color;
            let v = ctx.global_style().visuals.clone();
            for (what, under) in [
                ("panel", v.panel_fill),
                ("window", v.window_fill),
                ("text field", v.extreme_bg_color),
            ] {
                assert!(
                    apart(ring, under) > 90,
                    "{theme:?}: the ring {ring:?} on the {what} {under:?}"
                );
            }
        }
    }

    #[test]
    fn left_and_right_fold_open_and_climb_a_tree() {
        use TreeRow::{Branch, Leaf};
        let rows = vec![
            Branch(vec![0], true),
            Branch(vec![0, 0], false),
            Leaf(vec![0], 'a'),
            Branch(vec![1], false),
        ];
        assert_eq!(fold_step(&rows, 0, false), Some(Folded::Fold(0, false)), "fold an open one");
        assert_eq!(fold_step(&rows, 0, true), Some(Folded::To(1)), "into an open one");
        assert_eq!(fold_step(&rows, 1, true), Some(Folded::Fold(1, true)), "open a folded one");
        assert_eq!(fold_step(&rows, 1, false), Some(Folded::To(0)), "up from a folded one");
        assert_eq!(fold_step(&rows, 2, false), Some(Folded::To(0)), "up from a row");
        assert_eq!(fold_step(&rows, 2, true), None);
        assert_eq!(fold_step(&rows, 3, false), None, "a folded top branch: nowhere up");
    }

    /// Every list's page (review 5.16's WG1): the rows in sight less one,
    /// at least one, whatever the height; the six keys and no others.
    #[test]
    fn a_page_is_the_rows_in_sight_less_one() {
        assert_eq!(page_rows(240.0, 24.0), 9);
        assert_eq!(page_rows(250.0, 24.0), 9, "a row cut off is not in sight");
        assert_eq!(page_rows(24.0, 24.0), 1);
        assert_eq!(page_rows(0.0, 24.0), 1);
        assert_eq!(page_rows(-30.0, 24.0), 1);
        assert_eq!(page_rows(240.0, 0.0), 1);
        assert_eq!(page_rows(f32::INFINITY, 24.0), 1);
        assert_eq!(page_rows(f32::NAN, 24.0), 1);
        assert_eq!(Move::of(Key::PageDown), Some(Move::PageDown));
        assert_eq!(Move::of(Key::End), Some(Move::End));
        assert_eq!(Move::of(Key::ArrowLeft), None);
        assert_eq!(Move::of(Key::Enter), None);
    }

    #[test]
    fn the_keys_step_and_stop_at_the_ends() {
        let s = |at, by| step(at, 10, by, 4);
        assert_eq!(s(Some(3), Move::Down), Some(4));
        assert_eq!(s(Some(3), Move::Up), Some(2));
        assert_eq!(s(Some(0), Move::Up), Some(0));
        assert_eq!(s(Some(9), Move::Down), Some(9));
        assert_eq!(s(Some(3), Move::PageDown), Some(7));
        assert_eq!(s(Some(8), Move::PageDown), Some(9));
        assert_eq!(s(Some(3), Move::PageUp), Some(0));
        assert_eq!(s(Some(6), Move::PageUp), Some(2));
        assert_eq!(s(Some(5), Move::Home), Some(0));
        assert_eq!(s(Some(5), Move::End), Some(9));
    }

    #[test]
    fn with_none_chosen_a_key_goes_to_the_first_and_end_to_the_last() {
        for by in [Move::Up, Move::Down, Move::PageUp, Move::PageDown, Move::Home] {
            assert_eq!(step(None, 5, by, 3), Some(0), "{by:?}");
        }
        assert_eq!(step(None, 5, Move::End, 3), Some(4));
    }

    #[test]
    fn no_rows_no_step_and_a_row_gone_past_the_end_is_the_last() {
        assert_eq!(step(None, 0, Move::Down, 3), None);
        assert_eq!(step(Some(2), 0, Move::End, 3), None);
        assert_eq!(step(Some(40), 5, Move::Up, 3), Some(3));
        assert_eq!(step(Some(1), 5, Move::PageDown, 0), Some(2), "a page is a row at least");
    }
}
