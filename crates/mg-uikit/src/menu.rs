//! A menu's parts beyond its rows (the mock's `.menu-pop`, `.popover`):
//! the popover's own padding, 4 px above and below its rows and none at
//! their sides ([`MENU_MARGIN`], which [`crate::menu_style`] gives the
//! frame of every menu whose style it is: the menus of a menu bar given
//! it, an [`IconButton::menu`](crate::IconButton::menu), a
//! [`menu_button`](crate::menu_button), a [`context_menu`] and their
//! submenus), so that a row's fill reaches the popover's edges; and, since
//! nothing else in such a menu has a margin of its own,
//!
//! - [`menu_heading`]: a group's heading (`.pop-h`: padding 6 10 2,
//!   `text-3`);
//! - [`menu_note`]: a line saying something, not to be chosen (`text-3`,
//!   10 px in, a row's height for one line);
//! - [`menu_separator`]: a 1 px `line-soft` line with 4 px above and
//!   below it (`.pop-sep`, `.menu-sep`), egui's separator being a 6 px
//!   band;
//! - [`menu_check`] and [`menu_radio`]: a check box or radio as a row of
//!   the menu, its box where a row's icon or tick goes;
//! - [`MenuKeys`] and [`menu_row_with_keys`]: a row's keys at its right,
//!   in `on-fill` where the row is lit (egui draws a row's shortcut text
//!   weak, which does not read on `accent-fill`);
//! - [`menu_form`]: a menu that holds a form (`.pop-body`: padding
//!   4 10 6, a gap of 6 between its parts);
//! - [`menu_groups`] and [`MenuGroup`]: a context menu's rows in the one
//!   order of groups every menu has them, its separators put between the
//!   groups by one rule (`docs/style-guide.md`, Context Menus).
//!
//! Where no theme was applied to the context, each is egui's own (a
//! weak label, a separator, a check box, a radio, a button's shortcut
//! text) and a form is laid out as it comes.

use std::sync::Arc;

use egui::{
    Atom, Button, Galley, IdSalt, InnerResponse, IntoAtoms, Margin, Rect, Response, Role, Sense,
    TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::controls::{self, BOX, Look};
use crate::metrics;
use crate::theme::{self, TokensExt as _};

/// A menu's padding (`.menu-pop`, `.popover`: `padding: 4px 0`): its rows
/// run from edge to edge, inside the popover's border.
pub const MENU_MARGIN: Margin = Margin::symmetric(0, 4);
/// A menu separator's height: its 1 px line and 4 px above and below
/// (`.pop-sep`: `height: 1px; margin: 4px 0`).
pub const MENU_SEPARATOR: f32 = 9.0;
/// A menu heading's padding (`.pop-h`: `padding: 6px 10px 2px`).
pub const MENU_HEADING_MARGIN: Margin = Margin { left: 10, right: 10, top: 6, bottom: 2 };
/// A menu note's padding: 10 px in at each side, as a heading's, and a
/// line of it as high as a row (4 above and below the 16 px line).
pub const MENU_NOTE_MARGIN: Margin = Margin { left: 10, right: 10, top: 4, bottom: 4 };
/// A form's padding in a menu (`.pop-body`: `padding: 4px 10px 6px`).
pub const MENU_FORM_MARGIN: Margin = Margin { left: 10, right: 10, top: 4, bottom: 6 };
/// The gap between a menu form's parts (`.pop-body`: `gap: 6px`).
pub const MENU_FORM_GAP: f32 = 6.0;

/// Whether `e` presses the key that opens the context menu of what has
/// the keyboard: Shift+F10, or the Menu key (the Apps key, by the right
/// Ctrl), alone or with Shift.
pub fn is_menu_key(e: &egui::Event) -> bool {
    match e {
        egui::Event::Key { key: egui::Key::F10, pressed: true, modifiers, .. } => {
            modifiers.shift_only()
        }
        egui::Event::Key { key: egui::Key::Menu, pressed: true, modifiers, .. } => {
            modifiers.is_none() || modifiers.shift_only()
        }
        _ => false,
    }
}

/// Whether the context menu's key ([`is_menu_key`]) was pressed this
/// frame, left for others.
pub fn menu_key_pressed(i: &egui::InputState) -> bool {
    i.events.iter().any(is_menu_key)
}

/// The context menu's key ([`is_menu_key`]) pressed this frame: taken,
/// so that nothing else opens a menu for it too (the menu bar's F10 among
/// them).
pub fn take_menu_key(i: &mut egui::InputState) -> bool {
    let Some(at) = i.events.iter().position(is_menu_key) else { return false };
    i.events.remove(at);
    true
}

/// A context menu (`response.context_menu(add)`) in the menu's style
/// ([`crate::menu_style`]) where the theme was applied: egui's own gives
/// its popover egui's menu style, which [`crate::menu_rows`] inside it
/// cannot change the padding of (the frame is made before the rows).
/// Its submenus take the same.
///
/// The context menu's key ([`is_menu_key`]: Shift+F10, the Menu key)
/// opens it too while `response` has the keyboard
/// ([`context_menu_keyed`]).
pub fn context_menu<R>(
    response: &Response,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let keyed = response.has_focus() && response.ctx.input_mut(take_menu_key);
    context_menu_keyed(response, keyed, add)
}

/// Where a context menu opened by the keys ([`context_menu_keyed`]) is
/// put, what had the keyboard before it, and whether its first row is
/// yet to take the keyboard.
#[derive(Clone, Copy)]
struct Keyed {
    pass: u64,
    at: egui::Pos2,
    owner: egui::Id,
    back: Option<egui::Id>,
    first: bool,
    /// The menu's layer, once shown.
    layer: Option<egui::LayerId>,
    /// Closed: the keyboard to go back next frame (egui takes it from
    /// what has it at an Escape, after this frame's request).
    give_back: bool,
}

impl Keyed {
    // A document can move while its menu is open. The title's widget id
    // names a slot that may now belong to another document. Only follow
    // the owner when it had focus, leaving an editor or field its own id.
    fn return_to(self, response: &Response) -> Option<egui::Id> {
        self.back.map(|id| if id == self.owner { response.id } else { id })
    }
}

/// [`context_menu`], opened also where `keyed` (the context menu's key
/// pressed for `response`'s row: a list that keeps the keyboard itself
/// says which row is its own): under the row's start, not at the
/// pointer, with its first row given the keyboard (the arrows then go
/// through its rows, Right and Left in and out of a submenu). Escape, or
/// a row chosen, gives the keyboard back to what had it.
pub fn context_menu_keyed<R>(
    response: &Response,
    keyed: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    context_menu_keyed_at(response, keyed.then(|| response.rect.left_bottom()), add)
}

/// [`context_menu_keyed`] put at `keyed` where the context menu's key
/// opens it: a view's menu at what is selected in it, not under its
/// whole rectangle.
pub fn context_menu_keyed_at<R>(
    response: &Response,
    keyed: Option<egui::Pos2>,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let popup = egui::Popup::context_menu(response);
    keyed_menu(popup, response, response.secondary_clicked(), keyed, add)
}

/// [`context_menu`] under a popup id of its own, `id`: where egui's for
/// a context menu is another popup's of the same widget (a color
/// button's picker).
pub fn context_menu_id<R>(
    response: &Response,
    id: egui::Id,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let keyed = response.has_focus() && response.ctx.input_mut(take_menu_key);
    context_menu_id_at(response, id, keyed.then(|| response.rect.left_bottom()), add)
}

/// [`context_menu_keyed_at`] with a popup id of its own, for a widget
/// whose id names a position rather than the document it holds.
pub fn context_menu_id_at<R>(
    response: &Response,
    id: egui::Id,
    at: Option<egui::Pos2>,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let popup = egui::Popup::context_menu(response).id(id);
    keyed_menu(popup, response, response.secondary_clicked(), at, add)
}

/// `popup`, a context menu of `response`'s (opened by a right click,
/// `secondary`), opened also at `keyed` by the context menu's key, its
/// first row given the keyboard and the keyboard given back as it
/// closes ([`context_menu_keyed`]); in the menu's style, through
/// [`menu_scroll`]. For a menu egui's `Popup` makes otherwise (one a
/// press held opens too).
pub fn keyed_menu<R>(
    mut popup: egui::Popup<'_>,
    response: &Response,
    secondary: bool,
    keyed: Option<egui::Pos2>,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let ctx = response.ctx.clone();
    let state_id = popup.get_id().with("mg-uikit-menu-keyed");
    // A closed tab can leave its widget id to a later occupant. Never
    // give focus back on behalf of a menu no longer drawn.
    let pass = ctx.cumulative_pass_nr();
    let mut state =
        ctx.data(|d| d.get_temp::<Keyed>(state_id)).filter(|s| pass.saturating_sub(s.pass) <= 1);
    // (Closed by Escape the frame before: egui takes the keyboard from
    // what has it at an Escape, after that frame's request.)
    if let Some(s) = state.filter(|s| s.give_back) {
        if let Some(back) = s.return_to(response) {
            ctx.memory_mut(|m| m.request_focus(back));
        }
        state = None;
    }
    if let Some(at) = keyed {
        let back = ctx.memory(|m| m.focused());
        state = Some(Keyed {
            pass,
            at,
            owner: response.id,
            back,
            first: true,
            layer: None,
            give_back: false,
        });
        popup = popup.open_memory(Some(egui::SetOpenCommand::Bool(true)));
    } else if secondary {
        state = None;
    }
    let was_open = popup.is_open();
    if !was_open && keyed.is_none() {
        // (Closed by a row chosen, the frame before: the keyboard back
        // where it was, unless the row gave it to something else.)
        if let Some(s) = state.filter(|s| s.layer.is_some()) {
            let focused = ctx.memory(|m| m.focused());
            let layer_of = |id| ctx.viewport(|v| v.prev_pass.widgets.order(id).map(|(l, _)| l));
            if let Some(back) = s.return_to(response)
                // (Left in the menu or its submenus: popups, of the
                // foreground.)
                && focused.is_none_or(|id| {
                    layer_of(id).is_none_or(|l| Some(l) == s.layer || l.order == egui::Order::Foreground)
                })
            {
                ctx.memory_mut(|m| m.request_focus(back));
            }
        }
        state = None;
    }
    if let Some(s) = state {
        popup = popup.at_position(s.at);
    }
    let escape = was_open && ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let shown = popup.style(crate::menu_style).show_menu(|ui| {
        let inner = add(ui);
        // (Its first row, once laid out: a popup's first frame is its
        // sizing pass.)
        if let Some(s) = state.as_mut().filter(|_| !ui.is_sizing_pass()) {
            let layer = ui.layer_id();
            s.layer = Some(layer);
            if std::mem::take(&mut s.first) {
                let first = ui.ctx().viewport(|v| {
                    (v.this_pass.widgets.get_layer(layer))
                        .find(|w| w.enabled && w.sense.is_focusable())
                        .map(|w| w.id)
                });
                if let Some(first) = first {
                    ui.memory_mut(|m| m.request_focus(first));
                }
            }
        }
        inner
    });
    if let Some(s) = state.as_mut()
        && escape
    {
        s.give_back = true;
        // (The menu's Escape: not the list's too, which would let go of
        // its keys; egui has already taken the keyboard's focus from the
        // menu's row at it.)
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        ctx.request_repaint();
    }
    match state {
        Some(s) => ctx.data_mut(|d| {
            d.insert_temp(state_id, Keyed { pass, ..s });
        }),
        None => ctx.data_mut(|d| {
            d.remove::<Keyed>(state_id);
        }),
    }
    shown
}

/// A menu's rows, `add`, scrolled where they are taller than the window
/// (less the menu's frame): every menu's body goes through it (a menu
/// bar's menus, a context menu, a submenu, a popup menu), as the kit's
/// own menus do. A menu that fits is laid out as it comes, with nothing
/// around it; one that did not fit the frame before is put in a vertical
/// scroll area as high as the window lets it be, which the mouse wheel
/// scrolls and which keeps the row the keys chose in view (egui moves the
/// focus to it, and its rows stay focusable where they are scrolled out
/// of sight). It opens at its top. A click on its scroll bar does not
/// close the menu.
pub fn menu_scroll<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.scope_id().with("mg-uikit-menu-scroll");
    let room = menu_room(ui);
    let tall = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if !tall {
        let top = ui.min_rect().top();
        let inner = add(ui);
        let high = ui.min_rect().bottom() - top;
        if high > room + 0.5 {
            ui.data_mut(|d| d.insert_temp(id, true));
            ui.ctx().request_discard("a menu taller than the window, now scrolled");
        }
        return inner;
    }
    let mut scroll = egui::ScrollArea::vertical().id_salt(id).max_height(room);
    // (Opened again: at its top, not where it was scrolled to before. A
    // popup's first frame is its sizing pass.)
    if ui.is_sizing_pass() {
        scroll = scroll.vertical_scroll_offset(0.0);
    }
    let output = scroll.show(ui, |ui| {
        let inner = add(ui);
        keep_focus_in_view(ui, id);
        inner
    });
    if output.content_size.y <= room - 0.5 {
        ui.data_mut(|d| d.remove::<bool>(id));
    }
    keep_open_on_scroll_bar(ui, output.id);
    output.inner
}

/// [`menu_scroll`] for a popup menu built with egui's `Popup` (`menu`,
/// `context_menu`, `from_response`): `popup.show_menu(add)` in place of
/// `popup.show(add)`, so that the menu scrolls where it is taller than
/// the window. A test of the app holds its menus to it.
pub trait PopupMenu {
    /// Shows the popup with `add` as its menu's rows, through
    /// [`menu_scroll`].
    fn show_menu<R>(self, add: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>>;
}

impl PopupMenu for egui::Popup<'_> {
    fn show_menu<R>(self, add: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        self.show(|ui| menu_scroll(ui, add))
    }
}

/// How high a menu's rows may be: the window's height less the menu's
/// frame (its padding above and below and its border).
fn menu_room(ui: &Ui) -> f32 {
    let frame = ui.spacing().menu_margin.sum().y + 2.0 * ui.visuals().window_stroke.width;
    (ui.ctx().content_rect().height() - frame).max(metrics::MENU_ROW)
}

/// Scrolls the row that took the focus into view, once, when the focus
/// moved to another row of this menu (so it does not fight the wheel).
fn keep_focus_in_view(ui: &Ui, id: egui::Id) {
    let key = id.with("focus");
    let focused = ui.memory(|m| m.focused());
    let before = ui.data(|d| d.get_temp::<Option<egui::Id>>(key)).flatten();
    if focused == before {
        return;
    }
    ui.data_mut(|d| d.insert_temp(key, focused));
    let row = focused.and_then(|f| ui.ctx().read_response(f));
    if let Some(row) = row.filter(|r| r.layer_id == ui.layer_id()) {
        ui.scroll_to_rect(row.rect, None);
    }
}

/// Keeps a menu that closes on any click open where the click was on its
/// scroll bar (`scroll`, the scroll area's id): egui closes such a menu on
/// a click whose press began while it was open, a flag kept under the
/// popup's id, which is its layer's.
fn keep_open_on_scroll_bar(ui: &Ui, scroll: egui::Id) {
    // (egui's id of a scroll area's vertical bar: its id with the axis.)
    let bar = ui.ctx().read_response(scroll.with(1));
    if bar.is_some_and(|b| b.clicked() || b.drag_stopped() || b.is_pointer_button_down_on()) {
        let flag = ui.layer_id().id.with("press_started_while_open");
        ui.ctx().data_mut(|d| d.remove::<bool>(flag));
    }
}

/// A menu's separator: a 1 px `line-soft` line across the menu, 4 px
/// above and below it (`.pop-sep`). egui's own where no theme was
/// applied.
pub fn menu_separator(ui: &mut Ui) -> Response {
    if theme::applied(ui.ctx()).is_none() {
        return ui.separator();
    }
    let t = ui.tokens();
    // (As egui's separator: nothing to widen a menu by while it is sized.)
    let width = if ui.is_sizing_pass() { 0.0 } else { ui.available_width() };
    let response = ui.allocate_response(vec2(width, MENU_SEPARATOR), Sense::hover());
    let rect = response.rect;
    if ui.is_rect_visible(rect) {
        let y = (rect.top() + 4.0).round();
        let line = Rect::from_min_max(pos2(rect.left(), y), pos2(rect.right(), y + 1.0));
        ui.painter().rect_filled(line, 0.0, t.line_soft);
    }
    response
}

/// Words in a menu, `margin` around them, in `text-3`, wrapping as a
/// label does in `ui`, each line [`metrics::LINE_HEIGHT`] high (the
/// mock's 16 px line: the font's own is a little less, with the leading
/// split above and below it); named by the words for a screen reader.
fn menu_text(ui: &mut Ui, text: WidgetText, margin: Margin) -> Response {
    let t = ui.tokens();
    let room = (ui.available_width() - margin.sum().x).max(0.0);
    let galley = text.into_galley(ui, None, room, TextStyle::Body);
    let lines = galley.rows.len().max(1) as f32;
    let high = galley.size().y.max(lines * metrics::LINE_HEIGHT);
    let size = vec2(galley.size().x, high) + margin.sum();
    let response = ui.allocate_response(size, Sense::hover());
    let words = galley.text().to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
    if ui.is_rect_visible(response.rect) {
        let leading = ((high - galley.size().y) / (2.0 * lines)).round();
        let at = response.rect.min + vec2(margin.leftf(), margin.topf() + leading);
        ui.painter().galley(at, galley, t.text_3);
    }
    response
}

/// A heading of a group of a menu's rows (`.pop-h`: `padding: 6px 10px
/// 2px`, `text-3`), the body's size, wrapping at the menu's width. A
/// weak label where no theme was applied.
pub fn menu_heading(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    if theme::applied(ui.ctx()).is_none() {
        return ui.label(text.into().weak());
    }
    menu_text(ui, text.into(), MENU_HEADING_MARGIN)
}

/// A line in a menu that says something and is not to be chosen ("None
/// saved yet", "3 objects chosen"): `text-3`, 10 px in as a heading, a
/// line of it as high as a row, wrapping at the menu's width. A weak
/// label where no theme was applied.
pub fn menu_note(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    if theme::applied(ui.ctx()).is_none() {
        return ui.label(text.into().weak());
    }
    menu_text(ui, text.into(), MENU_NOTE_MARGIN)
}

/// The id of a menu row's mark's room (a check box's, a radio's).
fn mark_id() -> IdSalt {
    IdSalt::new("mg-uikit-menu-mark")
}

/// A row of a menu with a mark's room (an icon's, 16 px) before its
/// words: the row as `ui.button` makes it in a menu, and where its mark
/// goes.
fn marked_row<'a>(ui: &mut Ui, atoms: impl IntoAtoms<'a>) -> (Response, Option<Rect>) {
    let mut atoms = atoms.into_atoms();
    atoms.push_left(Atom::custom(mark_id(), Vec2::splat(metrics::ICON)));
    let laid = Button::new(atoms).atom_ui(ui);
    let room = laid.rect(mark_id());
    (laid.response, room)
}

/// Whether a menu's row is lit (filled `accent-fill`): under the pointer,
/// pressed or holding the keyboard's focus, as egui's menu style fills
/// it, and enabled.
pub fn menu_row_lit(response: &Response) -> bool {
    response.enabled()
        && (response.hovered()
            || response.highlighted()
            || response.has_focus()
            || response.is_pointer_button_down_on())
}

/// Whether a menu's row is drawn lit: [`menu_row_lit`], or its state's
/// fill is the menu's lit one whatever the pointer does (a sheet's row
/// drawn as hovered).
fn drawn_lit(ui: &Ui, response: &Response) -> bool {
    let lit_fill = theme::applied_tokens(ui.ctx()).map(|t| t.accent_fill);
    menu_row_lit(response)
        || (response.enabled() && Some(ui.style().interact(response).weak_bg_fill) == lit_fill)
}

/// The look of a mark in a row, and whether the row is lit (on
/// `accent-fill`, where the mark takes an `on-fill` border so that a box
/// filled `accent-fill` still shows).
fn lit_look(ui: &Ui, response: &Response, on: bool) -> (Look, bool) {
    let look = Look::of(ui, response, on, response.enabled());
    (look, drawn_lit(ui, response))
}

/// A check box as a row of a menu (the mock's `.pop-row.check` in a
/// menu's rows): as high as a row, lit as one, its box in the room a
/// row's icon or tick takes (16 px, 8 px in), its words after; a click or
/// Space toggles it. A check box to a screen reader, named by its words.
/// egui's check box where no theme was applied.
pub fn menu_check<'a>(ui: &mut Ui, checked: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Response {
    let Some(theme) = theme::applied_tokens(ui.ctx()) else {
        return ui.checkbox(checked, atoms);
    };
    menu_mark_row(
        ui,
        theme,
        Role::CheckBox,
        atoms.into_atoms(),
        |r| {
            if r.clicked() {
                *checked = !*checked;
                r.mark_changed();
            }
            *checked
        },
        |ui, t, room, look, lit| {
            let square = Rect::from_center_size(room.center(), Vec2::splat(BOX));
            controls::paint_check_lit(ui, t, square, look, lit);
        },
    )
}

/// A radio as a row of a menu, on where `selected` (as [`menu_check`]: its
/// circle in the room of a row's icon). A radio button to a screen
/// reader. egui's radio where no theme was applied.
pub fn menu_radio<'a>(ui: &mut Ui, selected: bool, atoms: impl IntoAtoms<'a>) -> Response {
    let Some(theme) = theme::applied_tokens(ui.ctx()) else {
        return ui.radio(selected, atoms);
    };
    menu_mark_row(
        ui,
        theme,
        Role::RadioButton,
        atoms.into_atoms(),
        |_| selected,
        |ui, t, room, look, lit| {
            controls::paint_radio_lit(ui, t, room.center(), look, lit);
        },
    )
}

fn menu_mark_row<'a>(
    ui: &mut Ui,
    t: crate::tokens::Tokens,
    kind: Role,
    atoms: egui::Atoms<'a>,
    state: impl FnOnce(&mut Response) -> bool,
    paint: impl FnOnce(&Ui, &crate::tokens::Tokens, Rect, Look, bool),
) -> Response {
    let text = atoms.text().map(String::from).unwrap_or_default();
    let (mut response, room) = marked_row(ui, atoms);
    let on = state(&mut response);
    let enabled = response.enabled();
    response.widget_info(|| WidgetInfo::selected(kind, enabled, on, &text));
    if let Some(room) = room.filter(|_| ui.is_rect_visible(response.rect)) {
        let (look, lit) = lit_look(ui, &response, on);
        paint(ui, &t, room, look, lit);
    }
    response
}

/// [`menu_radio`] that is on where `*current == alternative`, and
/// clicked, sets it so (as `ui.radio_value`).
pub fn menu_radio_choice<'a, V: PartialEq>(
    ui: &mut Ui,
    current: &mut V,
    alternative: V,
    atoms: impl IntoAtoms<'a>,
) -> Response {
    let mut response = menu_radio(ui, *current == alternative, atoms);
    if response.clicked() && *current != alternative {
        *current = alternative;
        response.mark_changed();
    }
    response
}

/// The id of a menu row's keys' room ([`MenuKeys::atom`]).
fn keys_id() -> IdSalt {
    IdSalt::new("mg-uikit-menu-keys")
}

/// A menu row's keys (`.menu-row .keys`), laid out by the row and painted
/// after it in the color its state gives: `text-3` (egui's weak text) at
/// rest, `on-fill` where the row is lit (`.menu-row.hover .keys`). For a
/// row made by hand: `Button::shortcut_text(keys.atom())`, the row added
/// with `atom_ui`, then [`MenuKeys::paint`]; [`menu_row_with_keys`] does
/// all three.
#[derive(Clone, Debug)]
pub struct MenuKeys {
    galley: Arc<Galley>,
}

impl MenuKeys {
    /// `keys` laid out in `ui`'s button text.
    pub fn new(ui: &Ui, keys: impl Into<String>) -> Self {
        let text = WidgetText::from(keys.into());
        let galley =
            text.into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextStyle::Button);
        MenuKeys { galley }
    }

    /// The keys as a row's atom (for `Button::shortcut_text`): laid out
    /// and named as egui's shortcut text is (the row's accessible name is
    /// its words and keys, "Undo Ctrl+Z"), drawn clear, for
    /// [`Self::paint`] to draw them over in their color.
    pub fn atom(&self) -> Atom<'static> {
        use egui::AtomExt as _;
        let clear = egui::RichText::new(self.galley.text()).color(egui::Color32::TRANSPARENT);
        clear.atom_id(keys_id())
    }

    /// The keys painted in the room `laid` (the row given [`Self::atom`],
    /// added with `atom_ui`) left them: in `on-fill` where `lit` (the row
    /// is lit; [`menu_row_lit`], or chosen by the caller's own keys), else
    /// in the weak text's color. `ui` is the one the row was added to
    /// (a disabled row's keys fade with it).
    pub fn paint(&self, ui: &Ui, laid: &egui::WidgetAtomResponse, lit: bool) {
        let Some(rect) = laid.rect(keys_id()) else { return };
        if !ui.is_rect_visible(rect) {
            return;
        }
        let color = match (lit, theme::applied_tokens(ui.ctx())) {
            (true, Some(theme)) => theme.on_fill,
            _ => ui.visuals().weak_text_color(),
        };
        ui.painter().galley_with_override_text_color(rect.min, self.galley.clone(), color);
    }
}

/// A menu's row `button` with `keys` at its right (as
/// `button.shortcut_text(keys)`), its keys in `on-fill` while the row is
/// lit ([`menu_row_lit`], or drawn so) and egui's weak text's color
/// otherwise. egui's
/// own shortcut text where no theme was applied; no keys where `keys` is
/// empty.
pub fn menu_row_with_keys<'a>(ui: &mut Ui, button: Button<'a>, keys: &str) -> Response {
    if keys.is_empty() {
        return ui.add(button);
    }
    if theme::applied(ui.ctx()).is_none() {
        return ui.add(button.shortcut_text(keys));
    }
    let keys = MenuKeys::new(ui, keys);
    let laid = button.shortcut_text(keys.atom()).atom_ui(ui);
    keys.paint(ui, &laid, drawn_lit(ui, &laid.response));
    laid.response
}

/// A menu that holds a form rather than rows (a color picker, a field to
/// type a name into, a block of code to copy, an inspector): `add` laid
/// out with the mock's `.pop-body` padding (4 10 6: the menu itself has
/// none at its sides) and a gap of 6 between its parts, in the window's
/// own style rather than the menu's rows' (its buttons, combo boxes and
/// fields framed as in a form, not flat rows 24 high): its controls a
/// control's height or, where a window made its text larger (its style
/// the context's while the menu is drawn), as tall as the window's. `add`
/// itself where no theme was applied.
pub fn menu_form<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    if theme::applied(ui.ctx()).is_none() {
        return add(ui);
    }
    // (A popup's style starts from the context's: the window's own,
    // before the menu's rows made it theirs.)
    let mut style = (*ui.ctx().global_style()).clone();
    style.spacing.item_spacing.y = MENU_FORM_GAP;
    style.spacing.interact_size.y = style.spacing.interact_size.y.max(metrics::CONTROL_HEIGHT);
    egui::Frame::new()
        .inner_margin(MENU_FORM_MARGIN)
        .show(ui, |ui| {
            ui.set_style(style);
            add(ui)
        })
        .inner
}

/// A group of a context menu's rows. Every menu has its groups in the one
/// order of [`MENU_GROUPS`], whatever it was opened on, so that a builder
/// finds a command at the same height in each (`docs/style-guide.md`,
/// Context Menus). A menu leaves out the groups it has no rows for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuGroup {
    /// A line that says what the menu acts on, where that is not the one
    /// thing under the pointer: "3 objects chosen", "Tile 2, 3", why an
    /// area is read-only.
    About,
    /// What opens the thing, looks at it or goes somewhere from it, and
    /// changes nothing: Edit or View (what a double-click does) first,
    /// Preview, Open in Moonglow Viewer, its parts (Conversation,
    /// Inventory), Go To, Find in Palette, Find References.
    Open,
    /// The commands that change the thing, which every thing of its sort
    /// has: Adjust Location…, Position, Arrange, Rename…, Lock.
    Edit,
    /// The commands of this kind of thing alone: a door's Initial State, a
    /// placeable's Make Static, a creature's Levelup Wizard…, an area's
    /// Placeables.
    Kind,
    /// Cut, Copy, Paste and what copies a text of the thing (Copy Name,
    /// Copy ResRef), then Edit Copy… (a copy under a new name).
    Clipboard,
    /// What makes something new here, or acts at the point clicked: New
    /// Creature…, Add Category…, Add Light Here, Set Start Location Here,
    /// Test From Here.
    New,
    /// How the thing is listed, shown or selected, the thing itself left
    /// as it is: Add to Favorites, Hide Column, Bookmark, Select All
    /// Listed, a window's Minimize.
    View,
    /// What writes the thing out or keeps it for another place: Export,
    /// Save As…, Extract…, Reuse.
    Export,
    /// The plugins' commands for the thing.
    Plugins,
    /// What takes the thing away: Delete, Remove, a tab's Close.
    Delete,
    /// Variables… and Properties, which end a menu as they end Aurora's.
    Properties,
}

/// The order of a context menu's groups, top to bottom: the one place
/// that decides it for every menu built with [`menu_groups`].
pub const MENU_GROUPS: [MenuGroup; 11] = [
    MenuGroup::About,
    MenuGroup::Open,
    MenuGroup::Edit,
    MenuGroup::Kind,
    MenuGroup::Clipboard,
    MenuGroup::New,
    MenuGroup::View,
    MenuGroup::Export,
    MenuGroup::Plugins,
    MenuGroup::Delete,
    MenuGroup::Properties,
];

impl MenuGroup {
    /// Whether the group stands apart from the rows above it whatever
    /// their number: the plugins' commands (not Moonglow's own), what
    /// takes the thing away, and the menu's last rows.
    pub fn set_apart(self) -> bool {
        matches!(self, MenuGroup::Plugins | MenuGroup::Delete | MenuGroup::Properties)
    }
}

/// A context menu's rows, group by group: `add` is called once for each
/// group of [`MENU_GROUPS`], in that order, and adds the rows the menu
/// has for it (none for a group it leaves out), so the order of a menu's
/// rows is the kit's and not the order its code was written in.
///
/// The separators are the kit's too, by one rule: a separator stands
/// above and below every group of two rows or more, below the
/// [`MenuGroup::About`] line, and above the groups set apart
/// ([`MenuGroup::set_apart`]: the plugins' commands, Delete, Properties);
/// groups of one row run together. None begins or ends a menu, and no
/// two meet, since a group with no rows draws nothing. `add` draws no
/// separator between groups itself (one inside a group, between two sets
/// of its rows, is its own).
///
/// Whether a group has several rows is known only once it is drawn, so
/// the separator above one is placed by what the menu's frame before
/// drew (a menu's first frame is its sizing pass, which is not shown).
///
/// For the rows of a menu, a submenu's too (the groups of a submenu are
/// its own): `mg_uikit::context_menu(&r, |ui| mg_uikit::menu_groups(ui,
/// |ui, group| match group { MenuGroup::Open => { … } _ => {} }))`.
pub fn menu_groups(ui: &mut Ui, mut add: impl FnMut(&mut Ui, MenuGroup)) {
    let themed = theme::applied(ui.ctx()).is_some();
    let gap = if themed { MENU_SEPARATOR } else { ui.spacing().item_spacing.y.max(6.0) };
    // The group drawn last, and whether it stands apart from the next
    // (it has several rows, or is the menu's About line).
    let mut above: Option<bool> = None;
    // Which groups had several rows the frame before, and which have now.
    let id = ui.scope_id().with("mg-uikit menu groups");
    let before: [bool; MENU_GROUPS.len()] = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut now = [false; MENU_GROUPS.len()];
    for (at, group) in MENU_GROUPS.into_iter().enumerate() {
        let apart = above.is_some_and(|ends| ends || group.set_apart() || before[at]);
        // The group's rows in a child of the menu, a separator's height
        // down where one would stand: whether the group has rows is known
        // only once `add` has drawn them, and a separator is drawn before
        // them or not at all.
        let room = ui.available_rect_before_wrap();
        let top = room.top() + if apart { gap } else { 0.0 };
        let rows = Rect::from_min_max(pos2(room.left(), top), room.max.max(pos2(room.left(), top)));
        let mut child = ui.new_child(UiBuilder::new().max_rect(rows).layout(*ui.layout()));
        add(&mut child, group);
        let drawn = child.min_rect();
        if drawn.height() <= 0.0 {
            continue;
        }
        if apart && !ui.is_sizing_pass() {
            let color = match themed {
                true => ui.tokens().line_soft,
                false => ui.visuals().widgets.noninteractive.bg_stroke.color,
            };
            let y = (room.top() + (gap - 1.0) / 2.0).round();
            let line = Rect::from_min_max(pos2(room.left(), y), pos2(room.right(), y + 1.0));
            ui.painter().rect_filled(line, 0.0, color);
        }
        ui.allocate_rect(drawn.with_min_y(room.top()), Sense::hover());
        let several = drawn.height() > 1.5 * ui.spacing().interact_size.y;
        now[at] = several;
        above = Some(several || group == MenuGroup::About);
    }
    if now != before {
        ui.data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod keyed_tests {
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    /// A row with a context menu (One, a submenu More with Two, Three),
    /// what was chosen kept.
    fn harness(
        chosen: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
    ) -> egui_kittest::Harness<'static> {
        egui_kittest::Harness::builder().with_size(egui::vec2(400.0, 300.0)).build_ui(move |ui| {
            let row = ui.button("Row");
            super::context_menu(&row, |ui| {
                for name in ["One", "Two"] {
                    if ui.button(name).clicked() {
                        chosen.borrow_mut().push(name);
                        ui.close();
                    }
                }
                ui.menu_button("More", |ui| {
                    super::menu_scroll(ui, |ui| {
                        if ui.button("Three").clicked() {
                            chosen.borrow_mut().push("Three");
                            ui.close();
                        }
                    });
                });
            });
            let _ = ui.button("After");
        })
    }

    fn press(h: &mut egui_kittest::Harness<'_>, key: egui::Key, modifiers: egui::Modifiers) {
        h.key_press_modifiers(modifiers, key);
        h.run();
    }

    fn focused_label(h: &egui_kittest::Harness<'_>) -> Option<String> {
        let found =
            h.query_all(egui_kittest::kittest::by()).find(|n| n.accesskit_node().is_focused());
        found.and_then(|n| n.accesskit_node().label())
    }

    /// Shift+F10 and the Menu key open the menu of the row with the
    /// keyboard, its first row given the keys; Down, Enter choose; Escape
    /// gives the keyboard back to the row; a submenu by Right.
    #[test]
    fn the_menu_key_opens_a_focused_row_s_menu() {
        for key in
            [(egui::Key::F10, egui::Modifiers::SHIFT), (egui::Key::Menu, egui::Modifiers::NONE)]
        {
            let chosen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let mut h = harness(chosen.clone());
            h.run();
            h.get_by_label("Row").focus();
            h.run();
            press(&mut h, key.0, key.1);
            assert!(h.query_by_label("One").is_some(), "{key:?}: open");
            assert_eq!(focused_label(&h).as_deref(), Some("One"), "{key:?}: its first row");
            // (Under the row, not at the pointer.)
            let row = h.get_by_label("Row").rect();
            let one = h.get_by_label("One").rect();
            assert!(
                one.top() >= row.bottom() - 1.0 && (one.left() - row.left()).abs() < 20.0,
                "{row:?} {one:?}"
            );
            press(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
            assert!(h.query_by_label("One").is_none(), "{key:?}: closed");
            assert_eq!(focused_label(&h).as_deref(), Some("Row"), "{key:?}: the keys back");
            // Again: Down, Enter.
            press(&mut h, key.0, key.1);
            press(&mut h, egui::Key::ArrowDown, egui::Modifiers::NONE);
            assert_eq!(focused_label(&h).as_deref(), Some("Two"), "{key:?}");
            press(&mut h, egui::Key::Enter, egui::Modifiers::NONE);
            assert_eq!(*chosen.borrow(), ["Two"], "{key:?}");
            assert!(h.query_by_label("One").is_none(), "{key:?}: closed");
            assert_eq!(focused_label(&h).as_deref(), Some("Row"), "{key:?}: the keys back");
            // A submenu: Right into it, Enter there.
            press(&mut h, key.0, key.1);
            press(&mut h, egui::Key::ArrowDown, egui::Modifiers::NONE);
            press(&mut h, egui::Key::ArrowDown, egui::Modifiers::NONE);
            assert_eq!(focused_label(&h).as_deref(), Some("More"), "{key:?}");
            press(&mut h, egui::Key::ArrowRight, egui::Modifiers::NONE);
            assert_eq!(focused_label(&h).as_deref(), Some("Three"), "{key:?}");
            press(&mut h, egui::Key::Enter, egui::Modifiers::NONE);
            assert_eq!(*chosen.borrow(), ["Two", "Three"], "{key:?}");
            assert_eq!(focused_label(&h).as_deref(), Some("Row"), "{key:?}: the keys back");
        }
    }

    /// At a point given, the menu opens there (an area's selection), and
    /// with an id of its own (two menus on one response) the same rule.
    #[test]
    fn the_menu_key_opens_at_a_point_and_under_an_id_of_its_own() {
        let at = egui::pos2(220.0, 150.0);
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(400.0, 300.0)).build_ui(
            move |ui| {
                let row = ui.button("Row");
                let keyed = row.has_focus() && ui.input_mut(super::take_menu_key);
                super::context_menu_keyed_at(&row, keyed.then_some(at), |ui| {
                    let _ = ui.button("Here");
                });
                let other = ui.button("Other");
                super::context_menu_id(&other, egui::Id::unique("own"), |ui| {
                    let _ = ui.button("Its own");
                });
            },
        );
        h.run();
        h.get_by_label("Row").focus();
        h.run();
        press(&mut h, egui::Key::F10, egui::Modifiers::SHIFT);
        let here = h.get_by_label("Here").rect();
        assert!((here.left() - at.x).abs() < 20.0 && (here.top() - at.y).abs() < 20.0, "{here:?}");
        assert_eq!(focused_label(&h).as_deref(), Some("Here"));
        press(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
        assert!(h.query_by_label("Here").is_none());
        assert_eq!(focused_label(&h).as_deref(), Some("Row"));
        h.get_by_label("Other").focus();
        h.run();
        press(&mut h, egui::Key::Menu, egui::Modifiers::NONE);
        assert_eq!(focused_label(&h).as_deref(), Some("Its own"));
        assert!(h.query_by_label("Here").is_none());
        press(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(focused_label(&h).as_deref(), Some("Other"));
    }

    /// The key with nothing focused, or another widget focused, opens no
    /// menu.
    #[test]
    fn the_menu_key_opens_nothing_without_the_row_s_focus() {
        let chosen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut h = harness(chosen);
        h.run();
        press(&mut h, egui::Key::F10, egui::Modifiers::SHIFT);
        assert!(h.query_by_label("One").is_none());
        h.get_by_label("After").focus();
        h.run();
        press(&mut h, egui::Key::Menu, egui::Modifiers::NONE);
        assert!(h.query_by_label("One").is_none());
    }
}
