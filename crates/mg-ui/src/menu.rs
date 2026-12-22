//! The right-click menus' shared parts (`docs/style-guide.md`, Context
//! Menus): the groups every menu has its rows in and their order (the
//! kit's [`menu_groups`]), the one label a command has in every menu
//! ([`labels`]), the rows several menus have ([`preview`],
//! [`find_in_palette`], [`delete`], [`properties`]...), a row's keys at
//! its right ([`keyed`]), and the owner's rulings on the menus as
//! switches ([`rulings`]).
//!
//! A menu is built as
//!
//! ```ignore
//! mg_uikit::context_menu(&response, |ui| {
//!     menu::menu_groups(ui, |ui, group| match group {
//!         MenuGroup::Open => { /* Edit, Preview, Go To... */ }
//!         MenuGroup::Delete => { /* Delete */ }
//!         _ => {}
//!     });
//! });
//! ```
//!
//! and draws no separator between its groups itself.

use egui::{Button, Response, Ui};

pub(crate) use mg_uikit::{MenuGroup, menu_groups};

/// The owner's rulings on the context menus
/// (`docs/context-menus-proposal.md`, Rulings), each a switch here: what
/// is built is the recommendation, and another answer is a change of
/// the one line. (CM-1, the place of Delete among the groups, is the
/// order of `mg_uikit::MENU_GROUPS`; CM-2, CM-3 and CM-8 are the words of
/// [`super::labels`].)
pub(crate) mod rulings {
    use mg_uikit::MenuGroup;

    /// CM-4. A row that cannot apply to what the menu was opened on (a
    /// command for several objects, with one selected) is left out, not
    /// grayed. A row that applies and cannot run now is still grayed, with
    /// a tooltip that says why. `false`: such rows are grayed, as before.
    pub(crate) const LEAVE_OUT_WHAT_CANNOT_APPLY: bool = true;

    /// CM-5. Where New X… stands in the menu of a row (a resource of the
    /// module tree, a blueprint of the palette): in the New group, after
    /// the row's own commands. `MenuGroup::About`: first and set apart,
    /// as before.
    pub(crate) const NEW_ON_A_ROW: MenuGroup = MenuGroup::New;

    /// Where New X… stands in the menu of a container (a group's header,
    /// a category, the empty room of a list): first, as its main command.
    pub(crate) const NEW_IN_A_CONTAINER: MenuGroup = MenuGroup::Open;

    /// CM-6. The area view's menu has Cut, Copy and Paste for the
    /// selection (the Edit menu's, with their keys). `false`: it has
    /// none, as before.
    pub(crate) const AREA_CLIPBOARD_ROWS: bool = true;

    /// CM-7. A conversation line's menu in the menus' own order (Cut,
    /// Copy, Paste, Paste As Link, then Add, Bookmark, then Delete).
    /// `true`: in Aurora's order, as before (Add, Copy, Cut, Paste, Paste
    /// As Link, Delete, then Bookmark).
    pub(crate) const CONVERSATION_IN_AURORA_ORDER: bool = false;

    /// CM-9. In the area view's menu opened on the ground while objects
    /// or the start location are selected, the tile's commands are in a
    /// submenu named for the tile. `false`: they are the menu's first rows under a heading, as
    /// before.
    pub(crate) const TILE_SUBMENU_WITH_A_SELECTION: bool = true;
}

/// The label a command has in every menu it is in.
pub(crate) mod labels {
    /// CM-2. Opens a thing that can be changed, in its editor: what a
    /// double-click does (Aurora's word).
    pub(crate) const EDIT: &str = "Edit";
    /// CM-2. Opens a thing that can only be looked at (the game's, a
    /// hak's, a read-only area's).
    pub(crate) const VIEW: &str = "View";
    pub(crate) const PREVIEW: &str = "Preview";
    pub(crate) const GO_TO: &str = "Go To";
    pub(crate) const FIND_IN_PALETTE: &str = "Find in Palette";
    pub(crate) const FIND_REFERENCES: &str = "Find References";
    pub(crate) const RENAME: &str = "Rename…";
    pub(crate) const CUT: &str = "Cut";
    pub(crate) const COPY: &str = "Copy";
    pub(crate) const PASTE: &str = "Paste";
    /// CM-3. A copy of a resource in the module under a name asked for,
    /// opened in its editor (Aurora's words).
    pub(crate) const EDIT_COPY: &str = "Edit Copy…";
    /// Takes the thing away at once (Undo brings it back), or asks only
    /// where something depends on it.
    pub(crate) const DELETE: &str = "Delete";
    /// Takes the thing away after a dialog that always asks first.
    pub(crate) const DELETE_ASKS: &str = "Delete…";
    pub(crate) const VARIABLES: &str = "Variables…";
    pub(crate) const PROPERTIES: &str = "Properties";
    /// CM-8. A tab into a window of its own (egui_dock's "Eject").
    pub(crate) const MOVE_TO_NEW_WINDOW: &str = "Move to New Window";
}

/// The tooltip of Preview wherever it is.
pub(crate) const PREVIEW_TIP: &str = "See it in the 3D viewer";
/// The tooltip of Find in Palette on something placed.
pub(crate) const FIND_IN_PALETTE_TIP: &str = "Find the original blueprint in the palette";
pub(crate) const EDIT_TOGETHER_TIP: &str = "Apply each edit to all selected resources";
/// The tooltip of Find References wherever it is.
pub(crate) const FIND_REFERENCES_TIP: &str = "Find references and placements in this module";

/// The label of the row that opens a thing: [`labels::EDIT`] where it can
/// be changed there, [`labels::VIEW`] where it can only be looked at.
pub(crate) fn open_label(editable: bool) -> &'static str {
    if editable { labels::EDIT } else { labels::VIEW }
}

/// A row with its command's keys at its right, as the menu bar's rows
/// have them (`keys` as `Keymap::label` gives them; none where empty).
pub(crate) fn keyed(ui: &mut Ui, label: impl Into<egui::WidgetText>, keys: &str) -> Response {
    mg_uikit::menu_row_with_keys(ui, Button::new(label.into()), keys)
}

/// A row for a command that needs `applies` (several objects selected, a
/// kind that has a model): left out where it cannot apply
/// ([`rulings::LEAVE_OUT_WHAT_CANNOT_APPLY`]), else grayed there.
pub(crate) fn row_if(ui: &mut Ui, applies: bool, label: &str) -> Option<Response> {
    keyed_if(ui, applies, label, "")
}

/// [`row_if`] with the command's keys at the row's right.
pub(crate) fn keyed_if(ui: &mut Ui, applies: bool, label: &str, keys: &str) -> Option<Response> {
    if !applies && rulings::LEAVE_OUT_WHAT_CANNOT_APPLY {
        return None;
    }
    Some(ui.add_enabled_ui(applies, |ui| keyed(ui, label, keys)).inner)
}

/// Preview, with its tooltip.
pub(crate) fn preview(ui: &mut Ui) -> Response {
    ui.button(labels::PREVIEW).on_hover_text(PREVIEW_TIP)
}

/// Find in Palette, with its tooltip.
pub(crate) fn find_in_palette(ui: &mut Ui) -> Response {
    ui.button(labels::FIND_IN_PALETTE).on_hover_text(FIND_IN_PALETTE_TIP)
}

/// Find References, with its tooltip.
pub(crate) fn find_references(ui: &mut Ui) -> Response {
    ui.button(labels::FIND_REFERENCES).on_hover_text(FIND_REFERENCES_TIP)
}

/// Delete for `n` things: "Delete" for one, "Delete 3" for several; with
/// an ellipsis where a dialog always asks first (`asks`).
pub(crate) fn delete_label(n: usize, asks: bool) -> String {
    let dots = if asks { "…" } else { "" };
    match n {
        0 | 1 => format!("{}{dots}", labels::DELETE),
        n => format!("{} {n}{dots}", labels::DELETE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_labels_of_delete_and_open() {
        assert_eq!(delete_label(1, false), "Delete");
        assert_eq!(delete_label(1, true), labels::DELETE_ASKS);
        assert_eq!(delete_label(3, false), "Delete 3");
        assert_eq!(delete_label(3, true), "Delete 3…");
        assert_eq!(open_label(true), "Edit");
        assert_eq!(open_label(false), "View");
    }
}
