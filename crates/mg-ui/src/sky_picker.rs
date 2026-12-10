//! Area Properties' sky box as pictures (RulesOfOverwatch's ask: "the same
//! gallery previews you get for placeable appearances"): each row's day
//! sky beside the row the pointer rests on in the Sky Box list, and Select
//! Sky Box, every skyboxes.2da row as a picture, the one chosen at each
//! time of day beside them. Aurora's Sky Box is a plain list
//! (`TdlgEnvironment`'s `cbSkyBox`).
//!
//! A picture is the sky's model seen from inside, toward its horizon, as
//! an area's view draws it ([`Pictured::Sky`]).

use egui::Ui;
use mg_core::ResType;
use mg_gff::FieldType;
use mg_resman::ResKey;
use mg_rules::Choice;

use crate::Moonglow;
use crate::blueprint::Form;
use crate::model_view::Pictured;

/// skyboxes.2da's columns, a time of day each, as Select Sky Box shows
/// them; the area's view draws `DAY` and `NIGHT`, the game all four.
const TIMES: [(&str, &str); 4] =
    [("DAWN", "Dawn"), ("DAY", "Day"), ("DUSK", "Dusk"), ("NIGHT", "Night")];

/// The skybox model a skyboxes.2da row names for a time of day (its
/// `column`); `None` for none (row 0, "(None)").
pub(crate) fn model(app: &Moonglow, row: usize, column: &str) -> Option<ResKey> {
    let t = app.game.as_deref()?.table("skyboxes").ok()?;
    let name = t.get(row, column).map(str::trim).filter(|m| !m.is_empty() && *m != "****")?;
    ResKey::parse(&name.to_ascii_lowercase(), ResType::MDL)
}

/// The Sky Box's rows by name, as Aurora sorts them, whatever the list's
/// length (the owner's ruling SB-1 A): case and accents aside, a hyphen
/// or an apostrophe passed over as Windows' word sort passes them (Aurora
/// put a `-` row before "(None)", which sorts with the rest), rows of one
/// name in the table's order. Made once for a list, not every frame.
pub(crate) fn sorted(
    ctx: &egui::Context,
    list: &std::sync::Arc<Vec<Choice>>,
) -> std::sync::Arc<Vec<Choice>> {
    type Kept = (std::sync::Arc<Vec<Choice>>, std::sync::Arc<Vec<Choice>>);
    let id = egui::Id::unique("sky-box-sorted");
    if let Some((from, made)) = ctx.data(|d| d.get_temp::<Kept>(id))
        && std::sync::Arc::ptr_eq(&from, list)
    {
        return made;
    }
    let made = std::sync::Arc::new(by_aurora(list));
    ctx.data_mut(|d| d.insert_temp::<Kept>(id, (list.clone(), made.clone())));
    made
}

/// [`sorted`]'s order.
fn by_aurora(list: &[Choice]) -> Vec<Choice> {
    let mut rows = list.to_vec();
    rows.sort_by_cached_key(|c| {
        let words: String = c.text.chars().filter(|ch| !matches!(ch, '-' | '\'')).collect();
        (mg_core::text::fold(&words), c.text.clone(), c.row)
    });
    rows
}

/// How large a picture beside the list's row is, points.
const BESIDE: f32 = 180.0;

/// A row's day sky beside the Sky Box list's row the pointer rests on.
pub(crate) fn beside_row(app: &mut Moonglow, ui: &mut Ui, row: usize) {
    let Some(key) = model(app, row, "DAY") else {
        ui.weak("No sky box");
        return;
    };
    match app.thumbnails.get(Pictured::Sky(key)) {
        Some(Some(id)) => {
            ui.add(egui::Image::new((id, egui::vec2(BESIDE, BESIDE))));
        }
        Some(None) => {
            ui.weak("(no picture)");
        }
        None => {
            ui.weak("…");
        }
    }
}

/// Select Sky Box's state, while it is open.
#[derive(Debug, Clone, Default)]
struct SkyPick {
    open: bool,
    chosen: Option<usize>,
    /// Scrolled to the one chosen (and its grid given the keys), once.
    placed: bool,
}

/// The Sky Box list's Gallery… and, while it is open, Select Sky Box: a
/// click chooses, OK (or a double click, Enter) gives the area (and those
/// edited with it) the one chosen, one edit to undo.
pub(crate) fn gallery(f: &mut Form<'_>, ui: &mut Ui, choices: &[Choice]) {
    let pick_id = f.id("sky-pick");
    let current = usize::try_from(f.int("SkyBox")).ok();
    if ui.button("Gallery…").on_hover_text("Every sky box as a picture").clicked() {
        let state = SkyPick { open: true, chosen: current, placed: false };
        ui.data_mut(|d| d.insert_temp(pick_id, state));
    }
    let mut state: SkyPick = ui.data(|d| d.get_temp(pick_id)).unwrap_or_default();
    if !state.open {
        return;
    }
    let picked = window(f.app, ui, pick_id, choices, &mut state);
    ui.data_mut(|d| d.insert_temp(pick_id, state));
    // (Given where it differs from the first's, or the areas edited with
    // it differ among themselves: OK makes them all this one.)
    if let Some(row) = picked
        && (current != Some(row) || f.differs("SkyBox"))
    {
        f.set_int("Sky box", "SkyBox", row as i64, FieldType::Byte);
    }
}

/// The side of a picture of the one chosen, a time of day each, points.
const PREVIEW: f32 = 116.0;
const PREVIEW_GAP: f32 = 8.0;

/// Select Sky Box's window: the rows as pictures, the one chosen at each
/// time of day beside them. The row given by OK.
fn window(
    app: &mut Moonglow,
    ui: &mut Ui,
    pick_id: egui::Id,
    choices: &[Choice],
    state: &mut SkyPick,
) -> Option<usize> {
    let count = choices.len();
    let preview = 2.0 * PREVIEW + PREVIEW_GAP;
    // Most of the screen's width (80%, 480 to 900), the grid 55% of its
    // height (320 to 640), the preview's column beside it. (No wider than
    // the body's room: at the least window it would run past its edges.)
    let wide = (ui.ctx().content_rect().width() * 0.8)
        .clamp(480.0, 900.0)
        .min(crate::widgets::body_room_width(ui.ctx()));
    let tall = (ui.ctx().content_rect().height() * 0.55).clamp(320.0, 640.0);
    let side = crate::appearance_gallery::tile_side(app);
    let grid_id = pick_id.with("pictures");
    let window = crate::widgets::modal(ui.ctx(), "Select Sky Box")
        .id(pick_id.with("modal"))
        .close_as_cancel();
    // (OK as the grid gives it: a double click, Enter on a picture.)
    let mut ok_flag = false;
    let mut shown_keys = Vec::new();
    let footed = window.show_foot(ui.ctx(), |ui| {
        let ok = &mut ok_flag;
        ui.set_width(wide);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let size = egui::vec2(wide - preview - 12.0, tall);
            let current = choices.iter().position(|c| state.chosen == Some(c.row));
            // (Not while a menu or popup is open over it: the dialog is
            // itself what has the keys.)
            let keys = !egui::Popup::is_any_open(ui.ctx());
            let grid = mg_uikit::gallery::GalleryGrid::new(grid_id, count, side)
                .cursor(current)
                .keys_allowed(keys)
                .name("Sky Boxes");
            let pad = egui::Margin { left: 8, right: 4, top: 6, bottom: 8 };
            let ready = &app.thumbnails;
            let pictured = |row: usize| model(app, row, "DAY").map(Pictured::Sky);
            let shown = crate::widgets::picture_well(ui, grid_id.with("well"), size, pad, |ui| {
                let out = grid.show(ui, |ui, i, rect, tile, r, cell| {
                    let c = &choices[i];
                    // ((None), row 0: an empty tile, no icon, no "No
                    // picture". A named row with no sky, a hak's reserved
                    // one: "No picture", not a tile as empty as (None)'s,
                    // BR95.)
                    let (picture, icon) = match pictured(c.row) {
                        Some(k) => (crate::widgets::cell_picture(ready.made(k)), true),
                        None if c.row == 0 => (mg_uikit::gallery::Picture::Making, false),
                        None => (mg_uikit::gallery::Picture::Missing, true),
                    };
                    let mut cell_ui = mg_uikit::gallery::GalleryCell::new(&c.text, picture)
                        .selected(state.chosen == Some(c.row));
                    if icon {
                        cell_ui = cell_ui.kind(mg_uikit::Icon::Sun);
                    }
                    cell_ui.paint(ui, rect, tile, cell, r);
                    let r =
                        r.clone().on_hover_text(format!("{} (skyboxes.2da row {})", c.text, c.row));
                    if r.double_clicked() {
                        state.chosen = Some(c.row);
                        *ok = true;
                    } else if r.clicked() {
                        state.chosen = Some(c.row);
                    }
                });
                // (Those in sight and a row ahead: made if they aren't yet,
                // a few a frame.)
                for i in out.ahead.clone() {
                    shown_keys.extend(pictured(choices[i].row));
                }
                // (The keys choose as they move, a picker's; Enter on the
                // grid is OK.)
                if let Some(i) = out.moved.or(out.activated) {
                    state.chosen = Some(choices[i].row);
                }
                if out.activated.is_some() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    *ok = true;
                }
                out
            });
            // (Opened at the one chosen, once, where the grid put it; the
            // grid given the keys.)
            if !state.placed {
                state.placed = match current {
                    Some(at) => crate::widgets::open_gallery_at(ui.ctx(), &shown, &shown.inner, at),
                    None => true,
                };
                ui.memory_mut(|m| m.request_focus(grid_id));
            }
            ui.vertical(|ui| {
                ui.set_width(preview);
                let Some(row) = state.chosen else { return };
                // (A row the list leaves out, an area's all the same: its
                // number, `(7)`, as the list's box shows it.)
                ui.strong(mg_rules::choice_text(choices, row as i64));
                if model(app, row, "DAY").is_none() && model(app, row, "NIGHT").is_none() {
                    ui.weak("No sky box");
                    return;
                }
                egui::Grid::new(pick_id.with("times")).spacing([PREVIEW_GAP, PREVIEW_GAP]).show(
                    ui,
                    |ui| {
                        for (i, (column, time)) in TIMES.iter().enumerate() {
                            ui.vertical(|ui| {
                                let made = model(app, row, column)
                                    .map_or(Some(None), |k| app.thumbnails.get(Pictured::Sky(k)));
                                let size = egui::vec2(PREVIEW, PREVIEW);
                                match made {
                                    Some(Some(id)) => {
                                        ui.add(egui::Image::new((id, size)).alt_text(*time));
                                    }
                                    _ => {
                                        let (rect, _) =
                                            ui.allocate_exact_size(size, egui::Sense::hover());
                                        let t = mg_uikit::tokens(ui.ctx());
                                        ui.painter().rect_filled(rect, 3, t.thumb_bg);
                                    }
                                }
                                ui.label(*time);
                            });
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    },
                );
            });
        });
        let any = state.chosen.is_some();
        let note = format!("{count} sky boxes");
        ((), crate::widgets::picker_footer(Some(note), any))
    });
    app.thumbnails.show(shown_keys);
    let pressed = footed.map(|f| f.pressed).unwrap_or_default();
    let ok = ok_flag || pressed.main();
    if ok || pressed.cancelled() {
        state.open = false;
    }
    if ok { state.chosen } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The order Aurora 8193.37 showed an authored skyboxes.2da's rows in
    /// (BR95, on the oracle), from the table's order.
    #[test]
    fn sky_boxes_sort_as_aurora_sorts_them() {
        let table = [
            "(None)",
            "Grass_Clear",
            "Reserved",
            "Bad Strref",
            "BadStrRef(16777216)",
            "Short",
            "Barbarians",
            "-",
            "Zeta_Sky",
            "Alpha_Sky",
        ];
        let list: Vec<Choice> =
            table.iter().enumerate().map(|(row, t)| Choice { row, text: (*t).into() }).collect();
        let got: Vec<String> = by_aurora(&list).into_iter().map(|c| c.text).collect();
        let aurora = [
            "-",
            "(None)",
            "Alpha_Sky",
            "Bad Strref",
            "BadStrRef(16777216)",
            "Barbarians",
            "Grass_Clear",
            "Reserved",
            "Short",
            "Zeta_Sky",
        ];
        assert_eq!(got, aurora);
    }
}
