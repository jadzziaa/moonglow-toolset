//! Flatten Tiles (builder request BR93) and Shift Height's Keep
//! connections (BR94): heights of a group of selected tiles set through
//! Raise/Lower's own corner propagation (`mg_tiles::paint::Grid::flatten`,
//! `Grid::shift_heights`), so the ground stays joined to the tiles around
//! (`docs/tile-heights-proposal.md`, the owner's rulings of 2026-12-09).
//! What stands on a changed tile moves by the change of the ground under
//! it (OB-1 C), read from the old and the new tiles' walkmeshes; the tiles
//! and the objects are one Undo step.

use egui::Color32;
use glam::{Vec2, Vec3};
use mg_area::walk::Ground;
use mg_area::{AreaModel, edit::nearest_tile};
use mg_core::{ResRef, ResType};
use mg_resman::ResKey;
use mg_tiles::Placement;
use mg_tiles::paint::{Flattened, Grid, Refusal, Stroke};

use crate::Moonglow;
use crate::area_view::AreaView;

/// The command's name, and its window's title.
pub const FLATTEN_TILES: &str = "Flatten Tiles";

/// The tile menu's and Edit menu's item, and its tip.
pub const FLATTEN_ITEM: &str = "Flatten Tiles…";
pub const FLATTEN_TIP: &str =
    "Bring the selected tiles to one height and keep them joined to the tiles around";

/// Shift Height's check box, and its tip.
pub const KEEP_CONNECTIONS: &str = "Keep connections";
pub const KEEP_TIP: &str = "Raise or lower the tiles around too, so the ground stays joined";

/// Why a command is not offered: the tileset has no heights.
pub const NO_HEIGHTS: &str = "The area's tileset has no heights: the palette has no Raise/Lower";

/// What a height command would change, shown before OK: the cells that
/// get new tiles, those in the way, and (Flatten) how many of the
/// selected are flattened and kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeightPreview {
    /// The cells that change: outlined in the view.
    pub changed: Vec<(u32, u32)>,
    /// The cells in the way: marked in the error color.
    pub blocked: Vec<(u32, u32)>,
    /// Of the selected tiles, those flattened (or shifted).
    pub done: usize,
    /// Of the selected tiles, those kept as they are.
    pub kept: usize,
    /// Why some or all were refused.
    pub why: Option<String>,
    /// What the preview was worked out for: the area's revision, the
    /// height (or steps) and whether groups are free.
    key: (Option<u64>, i32, bool),
}

/// The Flatten Tiles window's values.
#[derive(Debug, Clone, PartialEq)]
pub struct FlattenDraft {
    pub area: ResRef,
    pub cells: Vec<(u32, u32)>,
    /// The height asked for, steps (the median filled in).
    pub height: i32,
    /// What OK would do.
    pub preview: Option<HeightPreview>,
    /// Why the last OK did nothing, shown in the window.
    pub refused: Option<String>,
}

/// Whether the palette offers Raise/Lower for the tileset of the area
/// `view` shows: the height commands are offered where it is.
pub(crate) fn offered(view: &AreaView) -> bool {
    view.terrain.as_ref().is_some_and(|t| mg_module::tileset::has_heights(&t.set))
}

/// Why a height command can't act on the area of `view` now; `None`
/// when it can.
fn not_now(view: &AreaView) -> Option<&'static str> {
    if view.read_only.is_some() {
        Some("The area cannot be changed here (read only)")
    } else if view.swaps.showing() {
        Some(crate::swaps::HELD)
    } else if !offered(view) {
        Some(NO_HEIGHTS)
    } else {
        None
    }
}

/// Opens Flatten Tiles on `cells` of `area`, the median of their heights
/// filled in.
pub fn open_flatten(app: &mut Moonglow, area: ResRef, cells: Vec<(u32, u32)>) {
    let Some(view) = app.area_views.remove(&area) else { return };
    open_on(app, &view, cells);
    app.area_views.insert(area, view);
}

/// [`open_flatten`] on the area `view` shows (a view taken out of the
/// app, as the tile menu has it).
pub(crate) fn open_on(app: &mut Moonglow, view: &AreaView, cells: Vec<(u32, u32)>) {
    if cells.is_empty() {
        return;
    }
    if let Some(why) = not_now(view) {
        app.log.warn(format!("{FLATTEN_TILES}: {why}"));
        return;
    }
    let height =
        crate::terrain_mode::current_grid(app, view).and_then(|g| g.flatten_height(&cells));
    let height = height.unwrap_or(0).max(0);
    let area = view.area;
    app.flatten = Some(FlattenDraft { area, cells, height, preview: None, refused: None });
}

/// The area's grid, its tileset's tools and the revision, with the view
/// taken out for `f` and put back.
fn with_grid<R>(
    app: &mut Moonglow,
    area: ResRef,
    f: impl FnOnce(&mut Moonglow, &mut AreaView, Grid) -> Option<R>,
) -> Option<R> {
    let mut view = app.area_views.remove(&area)?;
    let out = crate::terrain_mode::current_grid(app, &view).and_then(|g| f(app, &mut view, g));
    app.area_views.insert(area, view);
    out
}

/// The cells a stroke changes: those chosen again and those given a tile.
fn stroke_cells(s: &Stroke) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = s.cells.clone();
    out.extend(s.fixed.iter().map(|f| f.0).filter(|c| !s.cells.contains(c)));
    out
}

/// Why a height command was refused, in words.
pub(crate) fn why_text(why: Option<Refusal>) -> String {
    match why {
        Some(Refusal::BelowZero) => {
            "a corner would go below height 0, which Raise/Lower does not allow".into()
        }
        Some(Refusal::Gap { steps }) => {
            let way = if steps > 0 { "higher" } else { "lower" };
            format!("a corner of the tiles around is {} steps {way}", steps.abs())
        }
        Some(Refusal::Rule) => {
            "a rule of the tileset would change a corner of the tiles around".into()
        }
        Some(Refusal::Group) => crate::terrain_mode::GROUP_LOCKED.into(),
        Some(Refusal::NoTile) | None => "no tile fits the tiles shown in red".into(),
    }
}

/// Flatten's preview for `d`, worked out again when the area, the height
/// or the group setting changed.
fn flatten_preview(app: &mut Moonglow, d: &mut FlattenDraft) {
    let key = (app.ws.as_ref().map(|ws| ws.revision()), d.height, app.settings.edit_group_tiles);
    if d.preview.as_ref().is_some_and(|p| p.key == key) {
        return;
    }
    let (cells, height) = (d.cells.clone(), d.height);
    d.preview = with_grid(app, d.area, |_, view, g| {
        let tools = view.terrain.as_ref()?;
        let f = g.flatten(&tools.index, &tools.rules, &cells, height);
        Some(HeightPreview {
            changed: f.stroke.as_ref().map(stroke_cells).unwrap_or_default(),
            blocked: f.blockers.clone(),
            done: f.flattened.len(),
            kept: f.kept.len(),
            why: (!f.kept.is_empty()).then(|| why_text(f.why)),
            key,
        })
    });
}

pub(crate) fn flatten_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut d) = app.flatten.take() else { return };
    flatten_preview(app, &mut d);
    let mut open = true;
    let footed = crate::widgets::dialog(ctx, FLATTEN_TILES, &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ctx, |ui| {
            egui::Grid::new("flatten-tiles").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                crate::widgets::field_label(ui, "Height");
                ui.horizontal(|ui| {
                    let before = d.height;
                    let limit = mg_area::edit::SHIFT_LIMIT;
                    crate::widgets::spin_draft(ui, &mut d.height, 0..=limit, 1.0, |v| v)
                        .on_hover_text("The height of the tiles, in steps (the median of theirs)");
                    ui.label("steps");
                    if d.height != before {
                        d.refused = None;
                    }
                });
                ui.end_row();
                crate::widgets::field_label(ui, "Tiles");
                ui.label(counts_text(&d));
                ui.end_row();
            });
            let can = d.preview.as_ref().is_some_and(|p| p.done > 0 && !p.changed.is_empty());
            let mut foot = crate::widgets::Foot::new()
                .main("OK", can)
                .tip("Flatten the tiles, with what stands on them")
                .cancel_discard();
            if let Some(why) = &d.refused {
                foot = foot.error_note(why.clone());
            }
            ((), foot)
        });
    let (ok, cancel) = footed.map_or((false, false), |f| (f.pressed.main(), f.pressed.cancelled()));
    if ok {
        match flatten(app, &d) {
            Ok(()) => return,
            Err(why) => d.refused = Some(why),
        }
    }
    if open && !cancel {
        app.flatten = Some(d);
    }
}

/// The window's count line: how many tiles are flattened and kept, and
/// how many change in all.
fn counts_text(d: &FlattenDraft) -> String {
    let n = d.cells.len();
    let Some(p) = &d.preview else { return format!("{n} selected") };
    let mut s = format!("{n} selected: {} flattened", p.done);
    if p.kept > 0 {
        s += &format!(", {} kept ({})", p.kept, p.why.as_deref().unwrap_or(""));
    }
    let changed = p.changed.len();
    s += &format!("; {changed} tile{} change", if changed == 1 { "" } else { "s" });
    s
}

/// Flatten Tiles as `d` asks: one command, the tiles that can be
/// flattened at the height and the tiles around that must change, and
/// what stands on them moved with the ground; the tiles kept flash red.
fn flatten(app: &mut Moonglow, d: &FlattenDraft) -> Result<(), String> {
    let (cells, height) = (d.cells.clone(), d.height);
    let result = with_grid(app, d.area, |app, view, g| {
        if let Some(why) = not_now(view) {
            return Some(Err(why.to_string()));
        }
        let tools = view.terrain.as_ref()?;
        let f: Flattened = g.flatten(&tools.index, &tools.rules, &cells, height);
        let Some(stroke) = f.stroke.clone() else {
            view.refused = Some((f.blockers.clone(), std::time::Instant::now()));
            return Some(Err(format!("No tile can be flattened: {}", why_text(f.why))));
        };
        let n = cells.len();
        let s = if n == 1 { "" } else { "s" };
        let mut said = format!(
            "{FLATTEN_TILES}: {} of {n} selected tile{s} at height {height}, with what stands on them",
            f.flattened.len()
        );
        if !f.kept.is_empty() {
            said += &format!("; {} kept ({})", f.kept.len(), why_text(f.why));
            view.refused = Some((f.blockers.clone(), std::time::Instant::now()));
        }
        commit(app, view, g, stroke, FLATTEN_TILES);
        app.log.info(said.clone());
        view.notice = Some(said);
        Some(Ok(()))
    });
    result.unwrap_or_else(|| Err("The area is not open".into()))
}

/// Shift Height with Keep connections on the selected `cells` of `area`,
/// `by` steps: one command, the tiles around changed as far as they must
/// for the ground to stay joined, what stands on them moved with it.
/// Refused whole, the tiles in the way flashing red, where a tile can't
/// follow (KC-2 A).
pub(crate) fn shift_keeping(
    app: &mut Moonglow,
    area: ResRef,
    cells: &[(u32, u32)],
    by: i32,
) -> Result<(), String> {
    let result = with_grid(app, area, |app, view, g| {
        if let Some(why) = not_now(view) {
            return Some(Err(why.to_string()));
        }
        let tools = view.terrain.as_ref()?;
        let Some(stroke) = g.shift_heights(&tools.index, &tools.rules, cells, by) else {
            view.refused = Some((g.blocked(), std::time::Instant::now()));
            let why = format!("{KEEP_CONNECTIONS}: {}", why_text(g.refusal()));
            view.notice = Some(why.clone());
            return Some(Err(why));
        };
        let around = stroke_cells(&stroke).iter().filter(|c| !cells.contains(c)).count();
        let n = cells.len();
        let way = if by > 0 { "raised" } else { "lowered" };
        let steps = by.unsigned_abs();
        let (s, step_s) = (if n == 1 { "" } else { "s" }, if steps == 1 { "" } else { "s" });
        let around_s = if around == 1 { "" } else { "s" };
        let said = format!(
            "{}: {n} selected tile{s} {way} {steps} step{step_s}, with what stands on them; \
             {around} tile{around_s} around changed to keep the ground joined.",
            crate::area_reshape::SHIFT_HEIGHT
        );
        commit(app, view, g, stroke, crate::area_reshape::SHIFT_HEIGHT);
        app.log.info(said.clone());
        view.notice = Some(said);
        Some(Ok(()))
    });
    result.unwrap_or_else(|| Err("The area is not open".into()))
}

/// Keep connections' preview: what Shift Height by `by` on `cells` would
/// change, worked out again when the area, the steps or the group
/// setting changed (`was`, the one before).
pub(crate) fn keep_preview(
    app: &mut Moonglow,
    area: ResRef,
    cells: &[(u32, u32)],
    by: i32,
    was: Option<HeightPreview>,
) -> Option<HeightPreview> {
    let key = (app.ws.as_ref().map(|ws| ws.revision()), by, app.settings.edit_group_tiles);
    if was.as_ref().is_some_and(|p| p.key == key) {
        return was;
    }
    with_grid(app, area, |_, view, g| {
        let tools = view.terrain.as_ref()?;
        let p = match g.shift_heights(&tools.index, &tools.rules, cells, by) {
            Some(s) => {
                HeightPreview { changed: stroke_cells(&s), done: cells.len(), ..Default::default() }
            }
            None => HeightPreview {
                blocked: g.blocked(),
                kept: cells.len(),
                why: Some(why_text(g.refusal())),
                ..Default::default()
            },
        };
        Some(HeightPreview { key, ..p })
    })
}

/// Puts `stroke` into the area as one command `label`: the tiles it
/// changes (a tile that still fits keeps its lights and look), and what
/// stands on them moved by the change of the ground under it (OB-1 C),
/// the module's start location too.
fn commit(app: &mut Moonglow, view: &mut AreaView, before: Grid, stroke: Stroke, label: &str) {
    let Some(tools) = view.terrain.as_ref() else { return };
    let set = tools.set.clone();
    let mut after = before.clone();
    let mut rng = fastrand::Rng::new();
    let changes = after.apply(&tools.index, stroke, &mut rng);
    let (are_key, git_key) =
        (ResKey::new(view.area, ResType::ARE), ResKey::new(view.area, ResType::GIT));
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.clone()) else { return };
    let Ok(are) = ws.doc(&are_key).map(|d| d.root.clone()) else { return };
    let git = ws.doc(&git_key).map(|d| d.root.clone()).unwrap_or_default();
    // (A tile kept, a step up or down: its lights and look with it.)
    let list = are.list("Tile_List").unwrap_or(&[]);
    let width = before.lattice.width();
    let kept: Vec<((u32, u32), mg_gff::Struct)> = changes
        .iter()
        .filter(|&&((x, y), p)| {
            let was = before.tile(x, y);
            (was.tile, was.orientation) == (p.tile, p.orientation)
        })
        .filter_map(|&((x, y), _)| Some(((x, y), list.get((y * width + x) as usize)?.clone())))
        .collect();
    let up = ground_change(&game, &are, &set, &before, &after, &changes);
    let mut extra = mg_area::edit::rise_edits(git_key, &git, &up);
    if let Some((at, _)) = crate::area_view::start_location(app, view.area) {
        let by = up(at);
        if by != 0.0 {
            extra.extend(crate::area_view::start_at(at + Vec3::Z * by));
        }
    }
    crate::terrain_mode::tile_command_with(app, view, &before, &changes, label, &kept, extra);
}

/// How far the ground moves at a point (metres; given the point and its
/// height): on a cell `changes` gave a new tile, by the change of the
/// walkmesh height under it, the old tile's read near the point's height
/// and the new tile's near that plus the cell's own change; where either
/// tile has no walkmesh there, by the change of the cell's lowest corner.
/// Elsewhere (a tile not changed) 0. A point past the area's edge goes
/// with the edge tile nearest it, as Shift Height's do.
fn ground_change(
    game: &mg_rules::GameData,
    are: &mg_gff::Struct,
    set: &mg_set::Tileset,
    before: &Grid,
    after: &Grid,
    changes: &[((u32, u32), Placement)],
) -> impl Fn(Vec3) -> f32 + use<> {
    let empty = mg_gff::Struct::new(0);
    let old = Ground::new(game, &AreaModel::read(game, are, &empty, Some(set)));
    let mut new_are = are.clone();
    let width = before.lattice.width();
    if let Some(list) = new_are.list_mut("Tile_List") {
        for &((x, y), p) in changes {
            let Some(t) = list.get_mut((y * width + x) as usize) else { continue };
            for (label, value) in mg_area::terrain::tile_fields(set, p, [0; 4]) {
                if label.ends_with("Height") || label.ends_with("Orientation") || label == "Tile_ID"
                {
                    t.set(label, value);
                }
            }
        }
    }
    let new = Ground::new(game, &AreaModel::read(game, &new_are, &empty, Some(set)));
    let step = set.general.transition;
    let tiles = (before.lattice.width() * before.lattice.height()) as usize;
    let mut base: Vec<Option<f32>> = vec![None; tiles];
    for &((x, y), _) in changes {
        let (Some(a), Some(b)) = (before.base_height(x, y), after.base_height(x, y)) else {
            continue;
        };
        base[(y * width + x) as usize] = Some((b - a) as f32 * step);
    }
    move |p: Vec3| -> f32 {
        let Some(i) = nearest_tile(width as usize, tiles, p.x, p.y) else { return 0.0 };
        let Some(by) = base[i] else { return 0.0 };
        let at = Vec2::new(p.x, p.y);
        match old.height(at, p.z) {
            Some(was) => new.height(at, was + by).map_or(by, |now| now - was),
            None => by,
        }
    }
}

/// The height commands' preview over the view, while one's window is
/// open on its area: the cells that change outlined, those in the way
/// filled in the error color.
pub(crate) fn overlay(app: &Moonglow, ui: &egui::Ui, view: &AreaView) {
    let flatten =
        app.flatten.as_ref().filter(|d| d.area == view.area).and_then(|d| d.preview.as_ref());
    let shift =
        app.shift_height.as_ref().filter(|d| d.area == view.area).and_then(|d| d.preview.as_ref());
    let pass = ui.ctx().cumulative_pass_nr();
    let fill = Some(&app.fill_preview)
        .filter(|p| p.area == Some(view.area) && p.pass + 1 >= pass)
        .map(|p| (&p.changed, &p.blocked));
    let Some((changed, blocked)) = flatten.or(shift).map(|p| (&p.changed, &p.blocked)).or(fill)
    else {
        return;
    };
    let Some(model) = view.model.as_ref() else { return };
    let painter = ui.painter_at(view.rect);
    let (line, error) = (ui.visuals().selection.stroke.color, ui.visuals().error_fg_color);
    let draw = |cells: &[(u32, u32)], color: Color32, fill: bool| {
        for &(x, y) in cells {
            let i = (y * model.width + x) as usize;
            let Some(t) = model.tiles.get(i) else { continue };
            // (On the tile's ground, where it has a walkmesh: a hill's top
            // stands above its tile's own height.)
            let z = view.ground().and_then(|g| g.tile_level(i)).unwrap_or(t.position.z);
            let Some(screen) = view.square_on_screen(x as f32, y as f32, z) else {
                continue;
            };
            if fill {
                let fill = color.gamma_multiply(0.35);
                painter.add(egui::Shape::convex_polygon(screen.clone(), fill, egui::Stroke::NONE));
            }
            crate::area_view::outline(&painter, &screen, egui::Stroke::new(2.0, color));
        }
    };
    draw(changed, line, false);
    draw(blocked, error, true);
}
