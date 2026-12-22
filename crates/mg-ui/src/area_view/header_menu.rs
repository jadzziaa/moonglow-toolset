//! The area header's right-click menus and its list in Options (the
//! toolbar rework's TB-3, the owner's ruling of 2026-12-08): a right click
//! on a control of the header, the tool shelf, or the compass opens that
//! control's menu, in the groups every context menu has
//! (`mg_uikit::menu_groups`, `docs/style-guide.md`): its settings (Edit),
//! **Hide** it (View), and **Customize Header…** (Properties, the last).
//! On the row where it is empty, or on a control that cannot be hidden,
//! the menu has Customize Header… alone, with **Show Every Control** where
//! one is hidden. Customize Header… opens Options › Area › Header, the
//! whole list under headings in the row's order ([`header_list`]).

use egui::Ui;
use mg_uikit::Controls as _;

use super::controls::{CONTROLS, Control, Heading};
use crate::menu::{MenuGroup, menu_groups};

/// The menu row that opens Options › Area › Header.
pub(crate) const CUSTOMIZE: &str = "Customize Header…";
/// The row and the button that bring every hidden control back.
pub(crate) const SHOW_EVERY: &str = "Show Every Control";

/// What a control's menu asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// The control taken off the header.
    Hide(&'static str),
    /// Options › Area › Header opened.
    Customize,
    /// Every hidden control shown again.
    ShowEvery,
}

/// A Hide row's words.
pub(crate) fn hide_label(name: &str) -> String {
    format!("Hide {name}")
}

/// The rows of a control's menu in `group` that every such menu has: in
/// View, Hide `control` (where it can be hidden) or, with none, Show
/// Every Control where any is hidden (`any_hidden`); in Properties,
/// Customize Header…. What was chosen is returned.
pub(crate) fn common_rows(
    ui: &mut Ui,
    group: MenuGroup,
    control: Option<&'static Control>,
    any_hidden: bool,
) -> Option<Ask> {
    match group {
        MenuGroup::View => match control {
            Some(c) => {
                let r = ui
                    .button(hide_label(c.name))
                    .on_hover_text("Remove from the header until restored in Customize Header…");
                r.clicked().then_some(Ask::Hide(c.name))
            }
            None if any_hidden => {
                let r = ui.button(SHOW_EVERY).on_hover_text("Bring back every hidden control");
                r.clicked().then_some(Ask::ShowEvery)
            }
            None => None,
        },
        MenuGroup::Properties => {
            let r = ui
                .button(CUSTOMIZE)
                .on_hover_text("Choose which controls the header, shelf, and compass show");
            r.clicked().then_some(Ask::Customize)
        }
        _ => None,
    }
}

/// A control's whole menu: `edit`, its settings, in the Edit group (none
/// for most), then [`common_rows`]. Closes as a row is chosen.
pub(crate) fn control_menu(
    ui: &mut Ui,
    control: Option<&'static Control>,
    any_hidden: bool,
    mut edit: impl FnMut(&mut Ui),
) -> Option<Ask> {
    let mut asked = None;
    menu_groups(ui, |ui, group| {
        if group == MenuGroup::Edit {
            edit(ui);
        }
        if let Some(a) = common_rows(ui, group, control, any_hidden) {
            asked = Some(a);
        }
    });
    if asked.is_some() {
        ui.close();
    }
    asked
}

/// Does what a menu asked: `hidden` changed, or Options › Area › Header
/// opened (`actions`).
pub(crate) fn apply(ask: Ask, hidden: &mut Vec<String>, actions: &mut Vec<crate::Action>) {
    match ask {
        Ask::Hide(name) => {
            if !hidden.iter().any(|h| h == name) {
                hidden.push(name.to_string());
            }
        }
        Ask::ShowEvery => hidden.clear(),
        Ask::Customize => actions
            .push(crate::Action::OptionsDialogAt(crate::options::OptionsPage::Area, "Header")),
    }
}

/// The control a right click named `name` (a control's accessible name on
/// the row) is the menu of, where it can be hidden: by its name, or by the
/// name of the control it is part of (a combo box of Snap to Grid, Day of
/// Day and Night).
pub(crate) fn control_of(name: &str) -> Option<&'static Control> {
    use super::controls as c;
    let whole = match name {
        super::header::SNAP_GRID => c::SNAP_TO_GRID,
        super::header::SNAP_ANGLE => c::SNAP_TO_ANGLE,
        "Day" | "Night" | "Time of day" => c::DAY_AND_NIGHT,
        "Ground Walkmesh" | "Object Walkmeshes" | super::header::SHOW_WALKMESH => c::WALKMESH,
        "Sun and Moon Shadows" | "Creature Shadows" | "Light Shadows" => c::SHADOWS,
        super::header::SHOW_SHADOWS => c::SHADOWS,
        other => other,
    };
    CONTROLS.iter().find(|c| c.name == whole)
}

/// Options › Area › Header: every control that can be hidden, as check
/// boxes under its heading, in the row's order, and Show Every Control.
pub(crate) fn header_list(ui: &mut Ui, hidden: &mut Vec<String>) {
    // (Columns as many as the width in sight holds: a page that scrolls
    // sideways has room without end.)
    let room = ui.available_width().min(ui.clip_rect().width());
    let columns = ((room / 180.0) as usize).max(1);
    for heading in Heading::ALL {
        ui.add_space(4.0);
        ui.strong(heading.name());
        let controls: Vec<&Control> = CONTROLS.iter().filter(|c| c.heading == heading).collect();
        // (Columns of one width under every heading, so that they line
        // up down the page.)
        let grid = egui::Grid::new(("area-header-list", heading.name()))
            .num_columns(columns)
            .spacing([12.0, 4.0])
            .min_col_width(room / columns as f32 - 12.0);
        grid.show(ui, |ui| {
            for (i, c) in controls.iter().enumerate() {
                let mut shown = !hidden.iter().any(|h| h == c.name);
                if ui.check_box(&mut shown, c.name).changed() {
                    hidden.retain(|h| h != c.name);
                    if !shown {
                        hidden.push(c.name.to_string());
                    }
                }
                if (i + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
    }
    ui.add_space(4.0);
    let every = ui.add_enabled(!hidden.is_empty(), egui::Button::new(SHOW_EVERY));
    if every.on_hover_text("Bring back every hidden control").clicked() {
        hidden.clear();
    }
}
