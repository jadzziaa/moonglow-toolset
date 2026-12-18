//! The Resize Area and Rotate Area windows (Aurora's Edit menu): the
//! area shown last, resized at two of its edges or turned a
//! multiple of 90°, as one undoable command (`mg_area::reshape`); and
//! Shift Height, its tiles (or the selected ones) raised or lowered with
//! what stands on them (`mg_area::edit::shift_height_edits`).

use mg_core::{ResRef, ResType};
use mg_edit::Command;
use mg_resman::ResKey;
use mg_tiles::TileIndex;
use mg_uikit::Controls as _;

use crate::{Action, Moonglow};

/// The Resize Area window's values.
#[derive(Debug, Clone, PartialEq)]
pub struct ResizeDraft {
    pub area: ResRef,
    pub rows: u32,
    pub columns: u32,
    /// The two edges rows and columns come and go at: an index into
    /// [`EDGES`] (0: north and east, as in Aurora).
    pub edges: u8,
}

/// The pairs of edges an area is resized at, in the order
/// `mg_area::reshape::resize_at` counts them.
const EDGES: [&str; 4] = ["North and east", "East and south", "South and west", "West and north"];

/// The Rotate Area window's choice: quarter turns counter-clockwise.
#[derive(Debug, Clone, PartialEq)]
pub struct RotateDraft {
    pub area: ResRef,
    pub turns: u8,
}

/// Aurora's size presets.
const PRESETS: [(&str, u32); 4] = mg_module::new::AREA_SIZES;

/// Opens Resize Area for `area`, with its size.
pub(crate) fn open_resize(app: &mut Moonglow, area: ResRef) {
    let Some(ws) = app.ws.as_mut() else { return };
    let Ok(are) = ws.doc(&ResKey::new(area, ResType::ARE)) else { return };
    let size = |l: &str| are.root.integer(l).unwrap_or(2).clamp(2, 32) as u32;
    app.resize_area =
        Some(ResizeDraft { area, rows: size("Height"), columns: size("Width"), edges: 0 });
}

pub(crate) fn windows(app: &mut Moonglow, ctx: &egui::Context) {
    resize_window(app, ctx);
    rotate_window(app, ctx);
    shift_window(app, ctx);
    crate::tile_heights::flatten_window(app, ctx);
    tileset_window(app, ctx);
}

fn resize_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut d) = app.resize_area.take() else { return };
    let mut open = true;
    let footed = crate::widgets::dialog(ctx, "Resize Area", &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ctx, |ui| {
            ui.horizontal(|ui| {
                egui::Grid::new("resize").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    crate::widgets::field_label(ui, "Rows");
                    crate::widgets::spin_draft(ui, &mut d.rows, 2..=32, 1.0, |d| d)
                        .on_hover_text("Number of rows in the area");
                    ui.end_row();
                    crate::widgets::field_label(ui, "Columns");
                    crate::widgets::spin_draft(ui, &mut d.columns, 2..=32, 1.0, |d| d)
                        .on_hover_text("Number of columns in the area");
                    ui.end_row();
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.label("Defaults");
                    mg_uikit::list_rows(ui);
                    for (name, size) in PRESETS {
                        if ui.selectable_label(d.rows == size && d.columns == size, name).clicked()
                        {
                            (d.rows, d.columns) = (size, size);
                        }
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label("Rows and columns come and go at the edges");
                let edges: Vec<u8> = (0..EDGES.len() as u8).collect();
                crate::widgets::dropdown("resize-edges")
                    .selected_text(EDGES[usize::from(d.edges % 4)])
                    .show(ui, &mut d.edges, &edges, |e| EDGES[usize::from(*e % 4)])
                    .on_hover_text(
                        "The edges that move. What is in the area keeps its place against the \
                         others.",
                    );
            });
            let foot =
                crate::widgets::Foot::new().main("OK", true).tip("Accept changes").cancel_discard();
            ((), foot)
        });
    let (ok, cancel) = footed.map_or((false, false), |f| (f.pressed.main(), f.pressed.cancelled()));
    if ok {
        resize(app, &d);
    } else if open && !cancel {
        app.resize_area = Some(d);
    }
}

fn rotate_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut d) = app.rotate_area.take() else { return };
    let mut open = true;
    let footed = crate::widgets::dialog(ctx, "Rotate Area", &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ctx, |ui| {
            egui::Grid::new("rotations").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                // Counter-clockwise 90, 180, 270 and clockwise 90, 180, 270:
                // as quarter turns counter-clockwise.
                for (ccw, cw) in [(1, 3), (2, 2), (3, 1)] {
                    let degrees = 90 * u32::from(ccw);
                    ui.radio_choice(&mut d.turns, ccw, format!("CounterClockwise {degrees}"));
                    ui.radio_choice(&mut d.turns, cw + 4, format!("Clockwise {degrees}"));
                    ui.end_row();
                }
            });
            let foot =
                crate::widgets::Foot::new().main("OK", true).tip("Accept changes").cancel_discard();
            ((), foot)
        });
    let (ok, cancel) = footed.map_or((false, false), |f| (f.pressed.main(), f.pressed.cancelled()));
    if ok {
        rotate(app, &d);
    } else if open && !cancel {
        app.rotate_area = Some(d);
    }
}

fn resize(app: &mut Moonglow, d: &ResizeDraft) {
    let (are_key, git_key) = (ResKey::new(d.area, ResType::ARE), ResKey::new(d.area, ResType::GIT));
    let Some(Ok(are)) = app.ws.as_mut().map(|ws| ws.doc(&are_key).map(|g| g.root.clone())) else {
        return;
    };
    let tileset = are.resref("Tileset").unwrap_or(ResRef::EMPTY);
    let set = app.tileset(tileset);
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else { return };
    let git = ws.doc(&git_key).map(|g| g.root.clone()).unwrap_or_default();
    let Some(set) = set else {
        app.log.error(format!("Resize Area: tileset {tileset} not found"));
        return;
    };
    let index = TileIndex::new(&set);
    let scheme = are
        .integer("LightingScheme")
        .and_then(|row| mg_module::new::Scheme::read(game, row.max(0) as usize).ok());
    let mut lights_rng = fastrand::Rng::new();
    let mut lights = || scheme.as_ref().map_or([0; 3], |s| s.tile_lights(&mut lights_rng));
    let mut rng = fastrand::Rng::new();
    let reshaped = mg_area::reshape::resize_at(
        are_key,
        git_key,
        &are,
        &git,
        &set,
        &index,
        d.columns,
        d.rows,
        d.edges,
        &mut rng,
        &mut lights,
    );
    let Some(mut r) = reshaped else {
        app.log.error("Resize Area: the area's tiles are not its tileset's");
        return;
    };
    // The module's start location, in this area, moves with its tile. On
    // a tile cut away it is left where it was, and said (Aurora then
    // refuses to save the module).
    if let Some((at, _)) = crate::area_view::start_location(app, d.area) {
        let (w, h, edges) = (d.columns, d.rows, d.edges);
        match mg_area::reshape::point_after(&are, w, h, edges, (at.x, at.y)) {
            Some((x, y)) if r.moved != [0.0; 2] => {
                r.edits.extend(crate::area_view::start_at(glam::Vec3::new(x, y, at.z)));
            }
            Some(_) => {}
            None => app.log.warn(
                "Resize Area: the module's start location stood on a tile that was cut away. \
                 Place it again in the area.",
            ),
        }
    }
    // (One held for an answer says so in its window.)
    if let Err(e) = app.apply(Command::new("Resize Area", r.edits)) {
        if !std::mem::take(&mut app.claims.held) {
            app.log.error(e.to_string());
        }
        return;
    }
    // The camera stays over the same tiles: rows and columns that come at
    // the south and west move them north and east in the area. Undo and
    // Redo move it back and again (`follow`).
    if r.moved != [0.0; 2] {
        move_camera(app, d.area, r.moved, 1.0);
        if let Some(step) = app.ws.as_ref().and_then(|w| w.last_step()) {
            app.resize_steps.push((step, d.area, r.moved));
        }
    }
    if r.deleted > 0 {
        app.log.warn(format!(
            "Some objects were deleted as a result of this operation ({}). \
             You may recover these objects by undoing the previous action.",
            r.deleted
        ));
    }
}

/// Area `area`'s camera moved `by` east and north, `sign` times.
fn move_camera(app: &mut Moonglow, area: ResRef, by: [f32; 2], sign: f32) {
    if let Some(o) = app.area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target += glam::Vec3::new(by[0], by[1], 0.0) * sign;
    }
}

/// After Undo (`redo`: Redo) of step `step`: where it was a Resize Area
/// that moved the area's tiles, the camera goes back (or again) with them.
pub(crate) fn follow(app: &mut Moonglow, step: Option<u64>, redo: bool) {
    match &app.ws {
        Some(ws) => app.resize_steps.retain(|(s, ..)| ws.has_step(*s)),
        None => app.resize_steps.clear(),
    }
    let Some(step) = step else { return };
    let Some(&(_, area, by)) = app.resize_steps.iter().find(|(s, ..)| *s == step) else {
        return;
    };
    move_camera(app, area, by, if redo { 1.0 } else { -1.0 });
}

fn rotate(app: &mut Moonglow, d: &RotateDraft) {
    use mg_gff::Value;
    use mg_schema::{StructExt, ifo};

    let Some(ws) = app.ws.as_mut() else { return };
    let (are_key, git_key) = (ResKey::new(d.area, ResType::ARE), ResKey::new(d.area, ResType::GIT));
    let Ok(are) = ws.doc(&are_key).map(|g| g.root.clone()) else { return };
    let git = ws.doc(&git_key).map(|g| g.root.clone()).unwrap_or_default();
    let turns = d.turns % 4;
    let mut edits = mg_area::reshape::rotate(are_key, git_key, &are, &git, turns);
    // The player start belongs to module.ifo, outside the area's GIT.
    // Use the same quarter turns as the objects. Rotate the direction
    // vector directly so its length and the start's height stay intact.
    if let Ok(info) = ws.doc(&crate::module_props::info_key())
        && info.root.read(&ifo::MOD_ENTRY_AREA) == d.area
    {
        let meters = |label| are.integer(label).unwrap_or(0).max(0) as f32 * mg_area::TILE_SIZE;
        let (w, h) = (meters("Width"), meters("Height"));
        for (xl, yl, shifts) in [
            (ifo::MOD_ENTRY_X.label, ifo::MOD_ENTRY_Y.label, [h, w, h]),
            (ifo::MOD_ENTRY_DIR_X.label, ifo::MOD_ENTRY_DIR_Y.label, [0.0; 3]),
        ] {
            let (Some(mut x), Some(mut y)) = (info.root.float(xl), info.root.float(yl)) else {
                continue;
            };
            for shift in shifts.into_iter().take(turns as usize) {
                (x, y) = (shift - y, x);
            }
            edits.push(crate::area_view::start_field(xl, Value::Float(x)));
            edits.push(crate::area_view::start_field(yl, Value::Float(y)));
        }
    }
    app.actions.push(Action::Apply(Command::new("Rotate Area", edits)));
}

/// The Change Tileset window's values: the area, the tileset chosen, and
/// what its terrains and crossers become there.
#[derive(Debug, Clone, PartialEq)]
pub struct TilesetDraft {
    pub area: ResRef,
    /// The area's tileset now.
    pub from: ResRef,
    pub choices: Vec<mg_module::new::TilesetChoice>,
    /// The tilesets the project hides (`[tilesets] hidden`): left out of
    /// the list unless `show_hidden`, but for the area's own.
    pub hidden: Vec<ResRef>,
    pub show_hidden: bool,
    /// The tileset chosen.
    pub to: ResRef,
    /// The mapping for `to` (made when it is chosen), and the new tileset's
    /// terrains and crossers to choose from.
    pub mapping: Option<mg_area::retile::Mapping>,
    terrains: Vec<String>,
    crossers: Vec<String>,
    mapped_for: Option<ResRef>,
}

/// Opens Change Tileset for `area`.
pub(crate) fn open_change_tileset(app: &mut Moonglow, area: ResRef) {
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else { return };
    let Ok(are) = ws.doc(&ResKey::new(area, ResType::ARE)) else { return };
    let from = are.root.resref("Tileset").unwrap_or(ResRef::EMPTY);
    let choices = mg_module::new::tilesets(game);
    let patterns = &ws.module.project_file.hidden_tilesets;
    let hidden =
        (choices.iter()).map(|c| c.resref).filter(|r| patterns.matches(&r.to_string())).collect();
    app.change_tileset = Some(TilesetDraft {
        area,
        from,
        to: from,
        choices,
        hidden,
        show_hidden: false,
        mapping: None,
        terrains: Vec::new(),
        crossers: Vec::new(),
        mapped_for: None,
    });
}

/// The area's ARE and GIT roots.
fn area_docs(
    app: &mut Moonglow,
    area: ResRef,
) -> Option<(ResKey, ResKey, mg_gff::Struct, mg_gff::Struct)> {
    let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    let ws = app.ws.as_mut()?;
    let are = ws.doc(&are_key).ok()?.root.clone();
    let git = ws.doc(&git_key).map(|g| g.root.clone()).unwrap_or_default();
    Some((are_key, git_key, are, git))
}

/// The mapping for the tileset chosen, made anew when it changes.
fn map_for(app: &mut Moonglow, d: &mut TilesetDraft) {
    if d.mapped_for == Some(d.to) {
        return;
    }
    d.mapped_for = Some(d.to);
    let (old, new) = (app.tileset(d.from), app.tileset(d.to));
    let docs = area_docs(app, d.area);
    let (Some(old), Some(new), Some((_, _, are, _))) = (old, new, docs) else {
        d.mapping = None;
        return;
    };
    let (oi, ni) = (TileIndex::new(&old), TileIndex::new(&new));
    let set = |resref, set, index| mg_area::retile::Set { resref, set, index };
    d.mapping = mg_area::retile::Mapping::of(&set(d.from, &old, &oi), &set(d.to, &new, &ni), &are);
    let lower = |n: &str| n.to_ascii_lowercase();
    d.terrains = ni.terrains().map(|t| lower(ni.terrain_name(t))).collect();
    d.crossers = ni.crossers().map(|c| lower(ni.crosser_name(c))).collect();
}

fn tileset_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut d) = app.change_tileset.take() else { return };
    map_for(app, &mut d);
    let mut open = true;
    let footed = crate::widgets::dialog(ctx, "Change Tileset", &mut open)
        .collapsible(false)
        .show_foot(ctx, |ui| {
            let name = |r: ResRef| {
                (d.choices.iter().find(|c| c.resref == r))
                    .map_or_else(|| r.to_string(), |c| format!("{} ({r})", c.name))
            };
            ui.horizontal(|ui| {
                crate::widgets::field_label(ui, "Tileset");
                // (The project's hidden ones left out, but for the area's own
                // and the one chosen.)
                let all: Vec<ResRef> = (d.choices.iter())
                    .map(|c| c.resref)
                    .filter(|r| {
                        d.show_hidden || !d.hidden.contains(r) || *r == d.from || *r == d.to
                    })
                    .collect();
                crate::widgets::dropdown("change-tileset").selected_text(name(d.to)).show(
                    ui,
                    &mut d.to,
                    &all,
                    |r| name(*r),
                );
            });
            if !d.hidden.is_empty() {
                let label = format!("Show hidden tilesets ({})", d.hidden.len());
                ui.check_box(&mut d.show_hidden, label).on_hover_text(
                "Tilesets the project's moonglow.toml hides. Areas on them still open as usual.",
            );
            }
            ui.weak(
                "The area's tiles are laid anew in this tileset, its layout kept where the tileset \
             has the terrain: each terrain and crosser becomes the one below, the tileset's \
             placement rules fitting the tiles around, and heights where it has them. What \
             stands in the area (objects, sounds), its lighting, variables and scripts stay; \
             doors on the old tiles' hooks go, and the new tiles bring their own. One step to \
             undo. To try a tileset and keep this area, copy it first (the module tree's \
             Copy…).",
            );
            let Some(mapping) = d.mapping.as_mut() else {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    "The area's tiles aren't its tileset's, or a tileset isn't found.",
                );
                return ((), crate::widgets::Foot::new().main("OK", false).cancel_discard());
            };
            egui::Grid::new("tileset-mapping").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                for (i, (from, to)) in mapping.terrains.iter_mut().enumerate() {
                    crate::widgets::field_label(ui, from.as_str());
                    crate::widgets::dropdown(("tileset-terrain", i))
                        .selected_text(to.as_str())
                        .show(ui, to, &d.terrains, |t| t.clone());
                    ui.end_row();
                }
                let crossers: Vec<Option<String>> =
                    std::iter::once(None).chain(d.crossers.iter().cloned().map(Some)).collect();
                let shown = |c: &Option<String>| c.clone().unwrap_or_else(|| "(none)".into());
                for (i, (from, to)) in mapping.crossers.iter_mut().enumerate() {
                    crate::widgets::field_label(ui, format!("{from} (crosser)"));
                    crate::widgets::dropdown(("tileset-crosser", i))
                        .selected_text(shown(to))
                        .show(ui, to, &crossers, shown);
                    ui.end_row();
                }
            });
            let foot = crate::widgets::Foot::new()
                .main("OK", true)
                .tip("Lay the area in the tileset")
                .cancel_discard();
            ((), foot)
        });
    let (ok, cancel) = footed.map_or((false, false), |f| (f.pressed.main(), f.pressed.cancelled()));
    if ok && d.mapping.is_some() {
        change_tileset(app, &d);
    } else if open && !cancel {
        app.change_tileset = Some(d);
    }
}

fn change_tileset(app: &mut Moonglow, d: &TilesetDraft) {
    let (old, new) = (app.tileset(d.from), app.tileset(d.to));
    let Some((are_key, git_key, are, git)) = area_docs(app, d.area) else { return };
    let (Some(old), Some(new), Some(mapping)) = (old, new, d.mapping.as_ref()) else {
        app.log.error(format!("Change Tileset: tileset {} or {} not found", d.from, d.to));
        return;
    };
    let (oi, ni) = (TileIndex::new(&old), TileIndex::new(&new));
    let set = |resref, set, index| mg_area::retile::Set { resref, set, index };
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else { return };
    let read =
        |r: ResRef| mg_module::gff_root(Some(&ws.module), game, &ResKey::new(r, ResType::UTD));
    let mut rng = fastrand::Rng::new();
    let retiled = mg_area::retile::retile(
        game,
        are_key,
        git_key,
        &are,
        &git,
        &set(d.from, &old, &oi),
        &set(d.to, &new, &ni),
        mapping,
        &read,
        &mut rng,
    );
    let Some(r) = retiled else {
        app.log.error(format!(
            "Change Tileset: the area's tiles aren't {}'s, or {} has no tile of its Default terrain",
            d.from, d.to
        ));
        return;
    };
    app.actions.push(Action::Apply(Command::new("Change Tileset", r.edits)));
    let mut said = format!("Change Tileset: {} laid in {}", d.area, d.to);
    if r.corners_missed > 0 || r.crossers_missed > 0 {
        said += &format!(
            "; {} corners' terrain or height and {} crosser edges have no tiles there",
            r.corners_missed, r.crossers_missed
        );
    }
    if r.groups > 0 {
        said += &format!("; {} of the old tileset's groups laid as terrain", r.groups);
    }
    if r.doors_gone + r.doors_new > 0 {
        said += &format!(
            "; {} doors on the old tiles' hooks taken away, {} brought by the new",
            r.doors_gone, r.doors_new
        );
    }
    app.log.info(said);
}

/// The Shift Height window's values: the area, the steps (up; below 0,
/// down), and the tiles: the selected ones (`cells`, the view's tile
/// selection as it opened) or all of the area's.
#[derive(Debug, Clone, PartialEq)]
pub struct ShiftDraft {
    pub area: ResRef,
    pub by: i32,
    pub cells: Vec<(u32, u32)>,
    /// Only the selected tiles (`cells`); all the area's tiles when off,
    /// the only choice when none is selected.
    pub selected: bool,
    /// Keep connections: the tiles around follow, so the ground stays
    /// joined (`tile_heights::shift_keeping`); with Selected only, off by
    /// default and kept in the settings (the owner's ruling KC-3 A).
    pub keep: bool,
    /// What OK would change with Keep connections, shown in the view.
    pub preview: Option<crate::tile_heights::HeightPreview>,
    /// Why the last OK was refused, shown in the window.
    pub refused: Option<String>,
}

/// Why a shift of the selected tiles is refused with a group's tile among
/// them without the rest of its group.
pub const GROUP_PARTIAL: &str = "A tile of a group or feature is selected without the rest of \
     it: select the whole group, or allow editing them in Options › Area";

/// The window's title and the command's name.
pub const SHIFT_HEIGHT: &str = "Shift Height";

/// Opens Shift Height for `area`, on `cells` (the tiles selected; none:
/// all of them).
pub fn open_shift(app: &mut Moonglow, area: ResRef, cells: Vec<(u32, u32)>) {
    let selected = !cells.is_empty();
    let keep = app.settings.keep_connections;
    app.shift_height =
        Some(ShiftDraft { area, by: 1, cells, selected, keep, preview: None, refused: None });
}

/// The most steps Shift Height asks for at once: twice the heights a
/// tile takes, so that any tile can go from one end to the other.
const SHIFT_RANGE: i32 = 2 * mg_area::edit::SHIFT_LIMIT;

fn shift_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut d) = app.shift_height.take() else { return };
    let heights = app.area_views.get(&d.area).is_some_and(crate::tile_heights::offered);
    let keeping = d.keep && d.selected && heights && !d.cells.is_empty();
    d.preview = if keeping && d.by != 0 {
        crate::tile_heights::keep_preview(app, d.area, &d.cells, d.by, d.preview.take())
    } else {
        None
    };
    let mut open = true;
    let footed = crate::widgets::dialog(ctx, SHIFT_HEIGHT, &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ctx, |ui| {
            egui::Grid::new("shift-height").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                crate::widgets::field_label(ui, "By");
                ui.horizontal(|ui| {
                    let before = d.by;
                    crate::widgets::spin_draft(
                        ui,
                        &mut d.by,
                        -SHIFT_RANGE..=SHIFT_RANGE,
                        1.0,
                        |v| v,
                    )
                    .on_hover_text("Height steps up, or down below 0");
                    ui.label("steps");
                    if d.by != before {
                        d.refused = None;
                    }
                });
                ui.end_row();
                crate::widgets::field_label(ui, "Tiles");
                ui.horizontal(|ui| {
                    let some = !d.cells.is_empty();
                    ui.add_enabled_ui(some, |ui| {
                        let n = d.cells.len();
                        let words =
                            if some { format!("Selected ({n})") } else { "Selected".into() };
                        ui.radio_choice(&mut d.selected, true, words).on_hover_text(
                            "The tiles selected in the area, each from its own height",
                        );
                    });
                    ui.radio_choice(&mut d.selected, false, "All")
                        .on_hover_text("Every tile of the area, each from its own height");
                });
                ui.end_row();
                ui.label("");
                let enabled = d.selected && heights;
                ui.add_enabled_ui(enabled, |ui| {
                    let tip = if heights {
                        crate::tile_heights::KEEP_TIP
                    } else {
                        crate::tile_heights::NO_HEIGHTS
                    };
                    let before = d.keep;
                    ui.check_box(&mut d.keep, crate::tile_heights::KEEP_CONNECTIONS)
                        .on_hover_text(tip)
                        .on_disabled_hover_text(if heights {
                            "Only with Selected: all the tiles of the area keep their connections"
                        } else {
                            crate::tile_heights::NO_HEIGHTS
                        });
                    if d.keep != before {
                        d.refused = None;
                        app.settings.keep_connections = d.keep;
                    }
                });
                ui.end_row();
                if let Some(p) = d.preview.as_ref().filter(|_| keeping) {
                    ui.label("");
                    let around = p.changed.iter().filter(|c| !d.cells.contains(c)).count();
                    match &p.why {
                        Some(why) => {
                            ui.colored_label(ui.visuals().error_fg_color, format!("Refused: {why}"))
                        }
                        None => ui.label(format!(
                            "{around} tile{} around change",
                            if around == 1 { "" } else { "s" }
                        )),
                    };
                    ui.end_row();
                }
            });
            let blocked = keeping && d.preview.as_ref().is_some_and(|p| p.why.is_some());
            let mut foot = crate::widgets::Foot::new()
                .main("OK", d.by != 0 && !blocked)
                .tip("Raise or lower the tiles and what stands on them")
                .cancel_discard();
            if let Some(why) = &d.refused {
                foot = foot.error_note(why.clone());
            }
            ((), foot)
        });
    let (ok, cancel) = footed.map_or((false, false), |f| (f.pressed.main(), f.pressed.cancelled()));
    if ok {
        d.selected &= !d.cells.is_empty();
        match shift(app, &d) {
            Ok(()) => return,
            Err(why) => d.refused = Some(why),
        }
    }
    if open && !cancel {
        app.shift_height = Some(d);
    }
}

/// Shift Height as `d` asks: one command, the tiles each `d.by` steps
/// from its own height and what stands on them (and the module's start
/// location, on one of them) with them. Why not, where it is refused: a
/// tile would go past the heights Moonglow reads, or a group's tile is
/// among the selected without the rest of its group.
fn shift(app: &mut Moonglow, d: &ShiftDraft) -> Result<(), String> {
    if app.area_views.get(&d.area).is_some_and(|v| v.swaps.showing()) {
        return Err(crate::swaps::HELD.into());
    }
    let (are_key, git_key) = (ResKey::new(d.area, ResType::ARE), ResKey::new(d.area, ResType::GIT));
    let free = app.settings.edit_group_tiles;
    let Some(Ok(are)) = app.ws.as_mut().map(|ws| ws.doc(&are_key).map(|g| g.root.clone())) else {
        return Err("The area is not open".into());
    };
    let tileset = are.resref("Tileset").unwrap_or(ResRef::EMPTY);
    let Some(set) = app.tileset(tileset) else {
        return Err(format!("Tileset {tileset} not found"));
    };
    let width = are.integer("Width").unwrap_or(0).max(0) as u32;
    let tiles: Option<Vec<usize>> = d
        .selected
        .then(|| d.cells.iter().map(|&(x, y)| (y * width + x) as usize).collect::<Vec<_>>());
    if d.selected {
        // (As Tile Properties' Height: a group's tile changes height only
        // with the rest of its group.)
        let index = TileIndex::new(&set);
        if let Some(mut g) = mg_area::terrain::grid(&are, &index) {
            g.free_groups = free;
            let partial = d.cells.iter().any(|&(x, y)| {
                g.locked(&index, x, y)
                    && !g
                        .group_cells(&index, x, y)
                        .is_some_and(|group| group.iter().all(|c| d.cells.contains(c)))
            });
            if partial {
                return Err(GROUP_PARTIAL.into());
            }
        }
    }
    if d.selected && d.keep && app.area_views.get(&d.area).is_some_and(crate::tile_heights::offered)
    {
        return crate::tile_heights::shift_keeping(app, d.area, &d.cells, d.by);
    }
    let Some(ws) = app.ws.as_mut() else { return Err("No module is open".into()) };
    let git = ws.doc(&git_key).map(|g| g.root.clone()).unwrap_or_default();
    let step = set.general.transition;
    let files =
        mg_area::edit::AreaFiles { are: are_key, are_root: &are, git: git_key, git_root: &git };
    let mut edits = match mg_area::edit::shift_height_edits(&files, step, tiles.as_deref(), d.by) {
        Ok(edits) => edits,
        Err(r) => return Err(refusal(&r, width)),
    };
    let count =
        tiles.as_ref().map_or_else(|| are.list("Tile_List").map_or(0, <[_]>::len), Vec::len);
    // The module's start location, standing on a tile moved: with it.
    if let Some((at, _)) = crate::area_view::start_location(app, d.area) {
        let list = are.list("Tile_List").unwrap_or(&[]);
        let on = mg_area::edit::nearest_tile(width as usize, list.len(), at.x, at.y);
        if on.is_some_and(|i| tiles.as_ref().is_none_or(|t| t.contains(&i))) {
            edits.extend(crate::area_view::start_at(at + glam::Vec3::Z * (d.by as f32 * step)));
        }
    }
    app.actions.push(Action::Apply(Command::new(SHIFT_HEIGHT, edits)));
    let way = if d.by > 0 { "raised" } else { "lowered" };
    let steps = d.by.unsigned_abs();
    let s = if steps == 1 { "" } else { "s" };
    let tile_s = if count == 1 { "" } else { "s" };
    let said = if d.selected {
        format!(
            "Shift Height: {count} selected tile{tile_s} {way} {steps} step{s}, with what stands \
             on them. Steps (gaps) are left at the selection's border, where the tiles around \
             were not shifted."
        )
    } else {
        format!(
            "Shift Height: all {count} tiles of the area {way} {steps} step{s}, with what stands \
             on them."
        )
    };
    app.log.info(said.clone());
    if let Some(view) = app.area_views.get_mut(&d.area) {
        view.notice = Some(said);
    }
    Ok(())
}

/// Why a shift is refused: the first tile it would take past the heights
/// Moonglow reads (and how many it would).
fn refusal(r: &mg_area::edit::ShiftRefused, width: u32) -> String {
    let width = width.max(1) as usize;
    let (x, y) = (r.tile % width, r.tile / width);
    let others = match r.count {
        1 => String::new(),
        n => format!(" (and {} other tiles)", n - 1),
    };
    format!(
        "Tile ({x}, {y}){others} would stand at {} steps, past the ±{} Moonglow reads",
        r.height,
        mg_area::edit::SHIFT_LIMIT
    )
}
