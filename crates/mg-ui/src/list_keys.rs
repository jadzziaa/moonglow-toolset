//! The keys of a single-choice list, as Aurora's list boxes have them
//! (Windows'): the arrows, Page Up and Page Down, Home and End move the
//! selection, and letters typed in quick succession go to the first row
//! whose name begins with them ([`crate::dialog_view::type_ahead`]: the
//! same letter again goes round the rows that begin with it). The wizards'
//! lists (the Area Wizard's tilesets, the Creature Wizard's races and
//! factions, the Blueprint Wizard's item types, the Store Wizard's stores)
//! share it.
//!
//! The list is one widget to the keyboard (one Tab stop, named `id`), and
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
}

impl ListKeys {
    /// The keys of the list `id` (named `name` to a screen reader) over
    /// `names`, the shown rows' names, `at` the row chosen among them.
    /// `from` is a text field beside it, if there is one.
    pub(crate) fn begin(
        ui: &Ui,
        id: Id,
        name: &str,
        names: &[&str],
        at: Option<usize>,
        from: Option<&Response>,
    ) -> ListKeys {
        let mut keys =
            ListKeys { id, name: name.to_string(), to: None, pitch: 0.0, clicked: false };
        let handed = from.is_some_and(|f| f.has_focus())
            && ui.input(|i| KEYS[..FROM_FIELD].iter().any(|(k, _)| i.key_pressed(*k)));
        if handed {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let own = handed || ui.memory(|m| m.has_focus(id));
        if !own || ui.ctx().dragged_id().is_some() {
            return keys;
        }
        let page = ui.data(|d| d.get_temp::<usize>(id.with("page"))).unwrap_or(8);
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
        let seek = |from: Option<usize>, typed: &str| {
            let texts: Vec<String> = names.iter().map(|n| mg_core::text::fold(n)).collect();
            let from = from.unwrap_or(texts.len().saturating_sub(1));
            crate::dialog_view::type_ahead(&texts, from, &mg_core::text::fold(typed))
        };
        if !names.is_empty()
            && let Some(row) = crate::tree::typed_row(ui, id.with("typed"), cursor, &seek)
        {
            keys.to = Some(row);
        }
        keys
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
                horizontal_arrows: false,
                vertical_arrows: true,
                tab: false,
                escape: false,
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(self.id, keep));
            ui.data_mut(|d| d.insert_temp(focused_list(), self.id));
            ui.painter().rect_stroke(
                shown,
                2.0,
                ui.visuals().selection.stroke,
                egui::StrokeKind::Inside,
            );
        }
        if self.pitch > 0.0 {
            let rows = (shown.height() / self.pitch).floor() as usize;
            ui.data_mut(|d| d.insert_temp(self.id.with("page"), rows.saturating_sub(1).max(1)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
