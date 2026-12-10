//! Fill Tiles (builder request BR96, `docs/fill-tiles-proposal.md`, the
//! owner's rulings of 2026-12-09): the tiles selected in Select Tiles
//! filled with the terrain, tile or group chosen last in the palette, or
//! with the copied tiles repeated (`mg_tiles::paint::Grid::fill_terrain`,
//! `Grid::fill_block`). One Undo step; what stands on the tiles stays
//! where it is (FI-8 A).

use mg_area::terrain::Brush;
use mg_core::ResRef;
use mg_tiles::Placement;
use mg_tiles::paint::{Filled, Seam};

use crate::Moonglow;
use crate::area_view::AreaView;
use crate::terrain_mode::TileBrush;

/// The command's name, before what it fills with: "Fill Tiles with Water".
pub const FILL_TILES: &str = "Fill Tiles";

/// The Edit menu's item, and its tip.
pub const FILL_ITEM: &str = "Fill Selected Tiles";
pub const FILL_TIP: &str =
    "Fill the selected tiles with the terrain, tile, or group chosen last in the palette";

/// The item that fills with the copied tiles, and its tip.
pub const COPIED_ITEM: &str = "Fill Selected Tiles with Copied Tiles";
pub const COPIED_TIP: &str = "Repeat the copied tiles over the selected tiles";

/// Select All Tiles, and its tip.
pub const SELECT_ALL_ITEM: &str = "Select All Tiles";
pub const SELECT_ALL_TIP: &str = "Select every tile of the area";

/// Why a fill is not offered: no brush chosen yet.
pub const NO_BRUSH: &str = "Choose a terrain, a tile, or a group in the palette first";

/// What a fill takes its tiles from.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// The terrain, tile or group chosen last in the palette, with the
    /// view's quarter turns for a tile or a group.
    Brush(TileBrush),
    /// The copied tiles (Ctrl+C in Select Tiles).
    Copied,
}

/// The cells a fill changes and those in the way, shown in the view while
/// the menu item is under the pointer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FillPreview {
    pub area: Option<ResRef>,
    pub changed: Vec<(u32, u32)>,
    pub blocked: Vec<(u32, u32)>,
    /// The pass it was last asked for: shown while it is asked for.
    pub pass: u64,
    /// What it was worked out for: the area's revision, the source's
    /// label, the selection, the turns and whether groups are free.
    key: Option<PreviewKey>,
}

/// What a [`FillPreview`] depends on.
type PreviewKey = (Option<u64>, String, Vec<(u32, u32)>, u8, bool);

/// The palette's brush to remember for a fill: a terrain, a tile, or a
/// group, chosen in the palette (kept after it is put down, as Select
/// Tiles puts it down).
pub fn remember(app: &mut Moonglow) {
    if let Some(b) = &app.palette.tile_brush
        && matches!(b.brush, Brush::Terrain(_) | Brush::Tile(_) | Brush::Group(_))
    {
        app.palette.fill_brush = Some(b.clone());
    }
}

/// The brush a fill of the area of `view` takes: the one remembered, if
/// it is of the area's tileset.
pub(crate) fn brush_for(app: &Moonglow, view: &AreaView) -> Option<TileBrush> {
    let tileset = view.terrain.as_ref()?.tileset;
    app.palette.fill_brush.clone().filter(|b| b.tileset == tileset)
}

/// Whether the copied tiles can fill the area of `view` (of its tileset).
pub(crate) fn copied_for(app: &Moonglow, view: &AreaView) -> bool {
    let tileset = view.terrain.as_ref().map(|t| t.tileset);
    app.tile_clip.as_ref().is_some_and(|c| Some(c.tileset) == tileset)
}

/// The label of the fill with `source`: "Fill Tiles with Water".
pub(crate) fn label(source: &Source) -> String {
    match source {
        Source::Brush(b) => format!("{FILL_TILES} with {}", b.label),
        Source::Copied => format!("{FILL_TILES} with Copied Tiles"),
    }
}

/// The tile menu's item for a fill with `source`: "Fill Selected Tiles
/// with Water".
pub(crate) fn item(source: &Source) -> String {
    match source {
        Source::Brush(b) => format!("{FILL_ITEM} with {}", b.label),
        Source::Copied => COPIED_ITEM.into(),
    }
}

/// Selects every tile of the area of `view` (in Select Tiles).
pub fn select_all(view: &mut AreaView) {
    let Some(model) = view.model.as_ref() else { return };
    let (w, h) = (model.width, model.height);
    view.tile_mode = true;
    view.selection.clear();
    view.tile_selection = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).collect();
}

/// Why the selected tiles of `view` can't be filled now; `None` when they
/// can.
fn not_now(view: &AreaView) -> Option<&'static str> {
    if view.read_only.is_some() {
        Some("The area cannot be changed here (read only)")
    } else if view.swaps.showing() {
        Some(crate::swaps::HELD)
    } else if view.tile_selection.is_empty() {
        Some("No tiles are selected (Select Tiles)")
    } else {
        None
    }
}

/// What a block fill with `source` repeats: its tiles at their offsets,
/// and for the copied tiles, their structs (lights, loops); `None` for a
/// terrain.
type Block = (Vec<((i64, i64), Option<Placement>)>, Vec<mg_gff::Struct>);

fn block_of(app: &Moonglow, view: &AreaView, source: &Source) -> Option<Block> {
    let turns = view.group_turns % 4;
    match source {
        Source::Brush(b) => match b.brush {
            Brush::Tile(t) => {
                let p = Placement { tile: t, orientation: turns, height: 0 };
                Some((vec![((0, 0), Some(p))], Vec::new()))
            }
            Brush::Group(gi) => {
                let group = view.terrain.as_ref()?.set.groups.get(gi)?;
                let tiles = (group.tiles.iter().enumerate())
                    .map(|(k, tile)| {
                        let at = mg_tiles::group_slot(k, group.columns, turns);
                        (at, tile.map(|t| Placement { tile: t, orientation: turns, height: 0 }))
                    })
                    .collect();
                Some((tiles, Vec::new()))
            }
            _ => None,
        },
        Source::Copied => {
            let clip = app.tile_clip.as_ref()?;
            let tiles = clip.tiles.iter().map(|(o, p, _)| (*o, Some(*p))).collect();
            Some((tiles, clip.tiles.iter().map(|(_, _, s)| s.clone()).collect()))
        }
    }
}

/// The fill of the selected tiles of `view` with `source`, worked out
/// (not applied), and the structs the copied tiles bring; `Err` where
/// the block does not repeat.
fn work_out(
    app: &mut Moonglow,
    view: &AreaView,
    source: &Source,
    rng: &mut fastrand::Rng,
) -> Option<(Result<Filled, Seam>, Vec<mg_gff::Struct>)> {
    let g = crate::terrain_mode::current_grid(app, view)?;
    let tools = view.terrain.as_ref()?;
    let cells = &view.tile_selection;
    if let Source::Brush(TileBrush { brush: Brush::Terrain(t), .. }) = source {
        let f = g.fill_terrain(&tools.index, &tools.rules, cells, *t, rng);
        return Some((Ok(f), Vec::new()));
    }
    let (block, structs) = block_of(app, view, source)?;
    Some((g.fill_block(&tools.index, cells, &block, rng), structs))
}

/// Why a block does not repeat, in words.
fn seam_text(source: &Source, seam: Seam) -> String {
    let what = match source {
        Source::Copied => "The copied tiles do not".to_string(),
        Source::Brush(b) => format!("{} does not", b.label),
    };
    let (a, b) = match seam {
        Seam::EastWest => ("east", "west"),
        Seam::NorthSouth => ("north", "south"),
    };
    format!("{what} repeat: the {a} side does not match the {b} side")
}

/// Fills the selected tiles of `view` with `source` as one command: the
/// tiles that can be filled and the tiles around that must change; the
/// tiles kept flash red, and the log and the view's notice say how many.
pub fn fill(app: &mut Moonglow, view: &mut AreaView, source: &Source) {
    let label = label(source);
    if let Some(why) = not_now(view) {
        say(app, view, format!("{label}: {why}"), true);
        return;
    }
    let Some(before) = crate::terrain_mode::current_grid(app, view) else { return };
    let Some((made, structs)) = work_out(app, view, source, &mut fastrand::Rng::new()) else {
        return;
    };
    let f = match made {
        Ok(f) => f,
        Err(seam) => {
            say(app, view, format!("{label}: {}", seam_text(source, seam)), true);
            return;
        }
    };
    let n = view.tile_selection.len();
    let s = if n == 1 { "" } else { "s" };
    if f.filled.is_empty() || f.changes.is_empty() && !f.kept.is_empty() {
        view.refused = Some((f.blockers.clone(), std::time::Instant::now()));
        let why = crate::tile_heights::why_text(f.why);
        say(app, view, format!("{label}: none of the {n} selected tile{s} filled ({why})"), true);
        return;
    }
    let kept: Vec<((u32, u32), mg_gff::Struct)> = (f.from.iter())
        .filter(|(c, _)| f.changes.iter().any(|(d, _)| d == c))
        .filter_map(|&(c, i)| Some((c, structs.get(i)?.clone())))
        .collect();
    crate::terrain_mode::tile_command_keeping(app, view, &before, &f.changes, &label, &kept);
    let mut said = format!("{label}: {} of {n} selected tile{s}", f.filled.len());
    if let Some(h) = f.height {
        said += &format!(" at height {h}");
    }
    if !f.kept.is_empty() {
        said += &format!("; {} kept ({})", f.kept.len(), crate::tile_heights::why_text(f.why));
        view.refused = Some((f.blockers.clone(), std::time::Instant::now()));
    }
    say(app, view, said, false);
}

/// The log line and the view's notice.
fn say(app: &mut Moonglow, view: &mut AreaView, text: String, warn: bool) {
    if warn {
        app.log.warn(text.clone());
    } else {
        app.log.info(text.clone());
    }
    view.notice = Some(text);
}

/// The fill's preview while its menu item is under the pointer: worked
/// out again when the area, the source or the selection changed.
pub fn hover(app: &mut Moonglow, view: &AreaView, source: &Source, pass: u64) {
    let key = Some((
        app.ws.as_ref().map(|ws| ws.revision()),
        label(source),
        view.tile_selection.clone(),
        view.group_turns,
        app.settings.edit_group_tiles,
    ));
    let same = app.fill_preview.key == key && app.fill_preview.area == Some(view.area);
    if !same {
        let made = work_out(app, view, source, &mut fastrand::Rng::with_seed(1));
        let (changed, blocked) = match made {
            Some((Ok(f), _)) => (f.changes.iter().map(|c| c.0).collect(), f.blockers),
            Some((Err(_), _)) => (Vec::new(), view.tile_selection.clone()),
            None => (Vec::new(), Vec::new()),
        };
        app.fill_preview = FillPreview { area: Some(view.area), changed, blocked, pass, key };
    }
    app.fill_preview.pass = pass;
}

/// The tile menu's fill rows (in Select Tiles): with the brush chosen
/// last, with the copied tiles, and Select All Tiles.
pub(crate) fn menu_items(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui) {
    let pass = ui.ctx().cumulative_pass_nr();
    let open = view.read_only.is_none();
    let brush = brush_for(app, view).map(Source::Brush);
    let shown = brush.as_ref().map_or(FILL_ITEM.to_string(), item);
    let row = ui.add_enabled(open && brush.is_some(), egui::Button::new(shown));
    let tip = if brush.is_some() { FILL_TIP } else { NO_BRUSH };
    let row = row.on_hover_text(tip).on_disabled_hover_text(tip);
    if let Some(source) = &brush {
        if row.hovered() {
            hover(app, view, source, pass);
        }
        if row.clicked() {
            fill(app, view, source);
            ui.close();
        }
    }
    let copied = copied_for(app, view);
    let row = ui.add_enabled(open && copied, egui::Button::new(COPIED_ITEM));
    let tip = if copied { COPIED_TIP } else { "Copy tiles of this tileset first (Ctrl+C)" };
    let row = row.on_hover_text(tip).on_disabled_hover_text(tip);
    if row.hovered() && copied {
        hover(app, view, &Source::Copied, pass);
    }
    if row.clicked() {
        fill(app, view, &Source::Copied);
        ui.close();
    }
    let key = app.keymap.label(crate::keys::Cmd::SelectAllTiles, ui.ctx());
    if crate::menu::keyed(ui, SELECT_ALL_ITEM, &key).on_hover_text(SELECT_ALL_TIP).clicked() {
        select_all(view);
        ui.close();
    }
}

/// What Edit › Fill Selected Tiles (with `copied`, with Copied Tiles)
/// acts on: the area shown last, with tiles selected and the source to
/// fill them with.
pub(crate) fn fill_on(app: &Moonglow, copied: bool) -> Option<(ResRef, Source)> {
    let a = crate::commands::shown_area(app)?;
    let v = app.area_views.get(&a).filter(|v| v.tile_mode && !v.tile_selection.is_empty())?;
    if v.read_only.is_some() {
        return None;
    }
    let source = if copied {
        copied_for(app, v).then_some(Source::Copied)?
    } else {
        Source::Brush(brush_for(app, v)?)
    };
    Some((a, source))
}

/// Edit › Fill Selected Tiles (with `copied`, with Copied Tiles).
pub(crate) fn fill_from_menu(app: &mut Moonglow, copied: bool) {
    let Some((area, source)) = fill_on(app, copied) else { return };
    let Some(mut view) = app.area_views.remove(&area) else { return };
    fill(app, &mut view, &source);
    app.area_views.insert(area, view);
}
