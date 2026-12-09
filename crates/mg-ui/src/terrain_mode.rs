//! The area viewer's terrain mode: painting with the tileset palette's
//! brushes (the Palette panel's Tiles, as Aurora's Terrain tab).
//!
//! - A terrain brush or Raise/Lower acts on the lattice corner nearest the
//!   pointer (the right button lowers); the cursor is the square of the four
//!   tiles around it, red where Aurora would refuse the stroke. Dragged, it
//!   marks the corners the pointer passes (run back, it lets them go; with
//!   Shift, the rectangle from the first to the pointer's) and paints them
//!   all, as one command, when the button is let go.
//! - A crosser brush is dragged: the crosser goes on the edge of every
//!   quarter of a tile the pointer passes through (the quarter nearest that
//!   edge), as Aurora draws it. A click puts it on the edge of the quarter
//!   clicked (a doorway in a wall), as Aurora's does; the cursor, that
//!   quarter, is red where no tile fits it.
//!   A right click on a quarter the crosser already crosses takes that
//!   crosser off the tile, as the Eraser would, leaving other crossers.
//! - The Eraser acts on the tile under the pointer: it removes its crossers
//!   (and those that then fit nothing), or chooses it again; with Shift it
//!   steps through the tiles that fit, in Aurora's order. Dragged, it marks
//!   the tiles the pointer passes, as a terrain brush marks corners, and
//!   erases them all when the button is let go.
//!
//! - A tile chosen from a terrain's or a crosser's pictures (the palette's
//!   Gallery) is placed as it is, turned as a group is (a right click turns
//!   it), the tiles around fitted to it; dragged, it goes in every tile
//!   the pointer passes. With the palette's Exact tile switch on
//!   (`Settings::exact_tiles`, issue #29) it goes in alone, at the height
//!   of the tile it replaces, nothing around it fitted to it
//!   (`Grid::set_exact`, as the plugin API's `set_tile`), over a group of
//!   one tile too (a staircase); a group chosen goes in as it is the same
//!   way (`Grid::place_group_exact`).
//! - Refine Tile steps a tile to the next that fits there (in Aurora's
//!   order, Shift + right click's: each tile's turns, then the next tile's),
//!   or with a tile chosen in the Gallery makes it that one where it fits.
//!   Dragged, it does so to the first tile, and every tile passed where
//!   that tile fits (the same kind: its terrain and crossers) becomes it
//!   too; others are left.
//! - Next and Previous Tile Appearance give the tile clicked another tile
//!   of its kind, turned as it was where that fits; Rotate Tile turns it a
//!   quarter (Shift: the other way) where it still fits its neighbours,
//!   keeping its lights. The tile menu has the same three. With tiles
//!   selected in Select Tiles, a click on one of the three in the palette
//!   steps the selected tiles at once instead (`tile_select::step_tiles`,
//!   as the tile menu's): nothing is chosen, Select Tiles and the
//!   selection stay, and another click steps them again.
//! - A right click with a terrain, the Eraser, Refine Tile or the tools
//!   above opens the tile menu (`tile_select::context_menu`) for the tile
//!   under the pointer; the brush stays chosen (Escape, or the menu's Put
//!   Down, lets it go). Raise/Lower, a crosser, a group and a tile keep
//!   their own right click.
//!
//! - A group or a feature is one thing: none of the above changes a tile
//!   of one, no group goes over another (the tiles in the way flash red),
//!   and the Eraser takes the whole of it away; the status line says how.
//!   Options › Area › Allow editing tiles of groups and features
//!   (`Grid::free_groups`) lets each tile of one change alone, with a
//!   warning on the status line when a group is left part changed.
//!
//! Every stroke is one undoable command on the ARE (`mg_tiles::paint`,
//! `mg_area::terrain`).

use std::sync::Arc;

use egui::{Color32, Pos2, Stroke as Line};
use glam::Vec3;
use mg_area::terrain::{Brush, PaletteItem, TilesetPalette, grid, tile_edits};
use mg_core::text::Needle;
use mg_core::{ResRef, ResType};
use mg_edit::Command;
use mg_resman::ResKey;
use mg_set::Tileset;
use mg_tiles::paint::{Grid, Rules, Stroke, next_fit};
use mg_tiles::{Placement, TileIndex};

use crate::Moonglow;
use crate::area_view::AreaView;
use crate::tile_select::TileStep;

/// The tileset brush chosen in the palette.
#[derive(Debug, Clone, PartialEq)]
pub struct TileBrush {
    pub tileset: ResRef,
    pub label: String,
    pub brush: Brush,
    /// Refine Tile's tile to make of those it acts on, chosen in the
    /// palette's Gallery (`None`: the next that fits).
    pub target: Option<u32>,
    /// A tile or group chosen in the Gallery goes in as it is: the palette's
    /// Exact tile switch (`Settings::exact_tiles`), which [`active`] reads
    /// as the brush is used (false as the palette keeps it).
    pub exact: bool,
}

/// Tile `tile` as it fits cell `(x, y)` of `grid` (turned and raised to
/// fit), if it does there: turned as the tile there now is, where it fits
/// so too.
fn fit_of(tools: &Tools, grid: &Grid, (x, y): (u32, u32), tile: u32) -> Option<Placement> {
    let fits = mg_tiles::paint::fits_in_order(&tools.index, &grid.lattice.get_cell(x, y)?);
    let now = grid.get_tile(x, y)?;
    (fits.iter().find(|p| p.tile == tile && p.orientation == now.orientation))
        .or_else(|| fits.iter().find(|p| p.tile == tile))
        .copied()
}

/// What Refine Tile makes of the tile in `cell`: the brush's target tile
/// where it fits, else the next tile that fits there.
fn refined(tools: &Tools, grid: &Grid, brush: &TileBrush, (x, y): (u32, u32)) -> Option<Placement> {
    if grid.locked(&tools.index, x, y) {
        return None;
    }
    match brush.target {
        Some(t) => fit_of(tools, grid, (x, y), t),
        None => next_fit(&tools.index, &grid.lattice.get_cell(x, y)?, grid.get_tile(x, y)?),
    }
}

#[derive(Debug)]
struct PaletteFilterCache {
    palette: std::sync::Weak<TilesetPalette>,
    filter: String,
    gallery: bool,
    shown: usize,
    visible: std::collections::HashMap<usize, bool>,
    folder_counts: std::collections::HashMap<usize, usize>,
    gallery_tiles: std::collections::HashMap<usize, Vec<u32>>,
}

/// What painting an area's tiles needs from its tileset.
#[derive(Debug)]
pub struct Tools {
    pub tileset: ResRef,
    pub set: Arc<Tileset>,
    pub index: TileIndex,
    pub rules: Rules,
    folded_models: Vec<String>,
    terrain_tiles: Vec<Vec<u32>>,
    crosser_tiles: Vec<Vec<u32>>,
    palette_cache: std::cell::RefCell<Option<PaletteFilterCache>>,
}

impl Tools {
    pub fn new(tileset: ResRef, set: Arc<Tileset>) -> Tools {
        let index = TileIndex::new(&set);
        let rules = Rules::new(&index, &set);
        let folded_models = set.tiles.iter().map(|t| mg_core::text::fold(&t.model)).collect();
        let terrain_tiles = (0..set.terrains.len())
            .map(|t| {
                let terrain = mg_tiles::Terrain(t as u16);
                index.tiles_where(|c| c.corners.iter().any(|k| k.terrain == terrain))
            })
            .collect();
        let crosser_tiles = (0..set.crossers.len())
            .map(|x| {
                let crosser = Some(mg_tiles::Crosser(x as u16));
                index.tiles_where(|c| c.edges.contains(&crosser))
            })
            .collect();
        Tools {
            tileset,
            set,
            index,
            rules,
            folded_models,
            terrain_tiles,
            crosser_tiles,
            palette_cache: std::cell::RefCell::new(None),
        }
    }

    fn brush_tiles_slice(&self, brush: Brush) -> &[u32] {
        match brush {
            Brush::Terrain(t) => self.terrain_tiles.get(t.0 as usize).map_or(&[], Vec::as_slice),
            Brush::Crosser(x) => self.crosser_tiles.get(x.0 as usize).map_or(&[], Vec::as_slice),
            _ => &[],
        }
    }

    fn ensure_palette_cache(
        &self,
        palette: &Arc<TilesetPalette>,
        raw_filter: &str,
        filter: &Needle,
        gallery: bool,
    ) -> usize {
        {
            let guard = self.palette_cache.borrow();
            if let Some(cache) = guard.as_ref()
                && cache.palette.as_ptr() == Arc::as_ptr(palette)
                && cache.palette.strong_count() > 0
                && cache.filter == raw_filter
                && cache.gallery == gallery
            {
                return cache.shown;
            }
        }
        let cache = PaletteFilterCache::build(palette, self, raw_filter, filter, gallery);
        let shown = cache.shown;
        *self.palette_cache.borrow_mut() = Some(cache);
        shown
    }
}

impl PaletteFilterCache {
    fn build(
        palette: &Arc<TilesetPalette>,
        tools: &Tools,
        raw_filter: &str,
        filter: &Needle,
        gallery: bool,
    ) -> PaletteFilterCache {
        let mut cache = PaletteFilterCache {
            palette: Arc::downgrade(palette),
            filter: raw_filter.to_string(),
            gallery,
            shown: 0,
            visible: std::collections::HashMap::new(),
            folder_counts: std::collections::HashMap::new(),
            gallery_tiles: std::collections::HashMap::new(),
        };
        cache.shown = cache.walk(&palette.branches, tools, filter, gallery).0;
        cache
    }

    fn walk(
        &mut self,
        items: &[PaletteItem],
        tools: &Tools,
        filter: &Needle,
        gallery: bool,
    ) -> (usize, usize, bool) {
        let mut shown = 0;
        let mut visible_children = 0;
        let mut any_visible = false;
        let searching = !filter.is_empty();
        for item in items {
            let ptr = item as *const PaletteItem as usize;
            let (item_shown, item_visible) = match item {
                PaletteItem::Folder { items: children, .. } => {
                    let (child_shown, child_vis_count, child_any) =
                        self.walk(children, tools, filter, gallery);
                    self.folder_counts
                        .insert(ptr, if searching { child_vis_count } else { children.len() });
                    (child_shown, child_any)
                }
                PaletteItem::Brush { label, brush: Brush::Group(g) } => {
                    let vis = filter.finds(label) || group_found(tools, *g, filter);
                    (usize::from(vis), vis)
                }
                PaletteItem::Brush { label, brush } => {
                    let tiles = tools.brush_tiles_slice(*brush);
                    let label_match = filter.finds(label);
                    let need_found = (gallery && !tiles.is_empty()) || !label_match;
                    let found = if need_found {
                        found_tiles(tools, label, tiles, filter)
                    } else {
                        Vec::new()
                    };
                    let vis = label_match || !found.is_empty();
                    let s = match (gallery && !tiles.is_empty(), label_match) {
                        (true, _) => found.len(),
                        (false, true) => 1,
                        (false, false) => usize::from(!found.is_empty()),
                    };
                    if gallery && !tiles.is_empty() {
                        self.gallery_tiles.insert(ptr, found);
                    }
                    (s, vis)
                }
            };
            self.visible.insert(ptr, item_visible);
            shown += item_shown;
            if item_visible {
                visible_children += 1;
                any_visible = true;
            }
        }
        (shown, visible_children, any_visible)
    }
}

/// Where the pointer is, for the brushes: the nearest lattice corner, the
/// tile under it and the edge of that tile it is nearest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub corner: (u32, u32),
    pub cell: (u32, u32),
    pub edge: usize,
    /// Near the tile's centre, where the quarters meet: a drag passing
    /// there stays in the quarter it was in.
    pub centre: bool,
    /// How far in from that edge (tiles: 0 on it, 0.5 at the centre).
    pub depth: f32,
    pub point: Vec3,
}

/// How near a side's edge (in tiles) a crosser drag must come, within a
/// tile, to turn into that side's quarter: the quarters are triangles
/// meeting at the centre, so a drag straight across a tile that is a little
/// off its middle would otherwise clip a side one.
const SIDE_REACH: f32 = 0.25;

/// Moonglow's own tools in the tiles palette, beside the Eraser: their
/// names and brushes.
const TOOLS: [(&str, Brush); 4] = [
    ("Refine Tile", Brush::Refine),
    ("Next Tile Appearance", Brush::Appearance { back: false }),
    ("Previous Tile Appearance", Brush::Appearance { back: true }),
    ("Rotate Tile", Brush::Rotate),
];

/// What a tile tool does to the tiles selected in Select Tiles, its row
/// in the tiles palette clicked or its key pressed: the tool works on
/// them, Select Tiles and the selection staying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnSelection {
    /// Next and Previous Tile Appearance and Rotate Tile: each tile its
    /// own step, as the tile menu's items.
    Step(TileStep),
    /// Refine Tile: as its drag over them, in the order chosen (the first
    /// the next tile that fits there, the others of its kind made that
    /// tile too); with a tile chosen in the Gallery, that tile wherever
    /// it fits.
    Refine { target: Option<u32> },
    /// The Eraser: what Delete does to them.
    Erase,
}

/// What `brush` does to the tiles selected (`shift`: held, Rotate Tile
/// turning the other way; `target`: Refine Tile's tile chosen in the
/// Gallery); `None` for a brush that is only chosen.
fn on_selection(brush: Brush, target: Option<u32>, shift: bool) -> Option<OnSelection> {
    match brush {
        Brush::Appearance { back } => Some(OnSelection::Step(TileStep::Appearance { back })),
        Brush::Rotate => Some(OnSelection::Step(TileStep::Rotate { back: shift })),
        Brush::Refine => Some(OnSelection::Refine { target }),
        Brush::Eraser => Some(OnSelection::Erase),
        _ => None,
    }
}

/// Does `what` to the tiles selected in `view`, as one command; where
/// nothing could be done, the status line says why and the tiles flash
/// red.
pub(crate) fn act_on_selection(app: &mut Moonglow, view: &mut AreaView, what: OnSelection) {
    let cells = view.tile_selection.clone();
    if cells.is_empty() {
        return;
    }
    match what {
        OnSelection::Step(step) => crate::tile_select::step_tiles(app, view, &cells, step),
        OnSelection::Erase => crate::tile_select::delete(app, view),
        OnSelection::Refine { target } => {
            let Some(mut g) = current_grid(app, view) else { return };
            let Some(tools) = view.terrain.as_ref() else { return };
            let brush = TileBrush {
                tileset: tools.tileset,
                label: String::new(),
                brush: Brush::Refine,
                target,
                exact: false,
            };
            let before = g.clone();
            let (changes, label, left) = refine_cells(tools, &mut g, &brush, &cells);
            let grouped = cells.iter().any(|&(x, y)| before.locked(&tools.index, x, y));
            let why = |n: usize| match (grouped, target) {
                (true, _) => format!("{label}: {n} left as they were: {GROUP_LOCKED}"),
                (false, Some(_)) => {
                    format!("{label}: {n} left as they were, where the tile chosen doesn't fit")
                }
                (false, None) => format!("{label}: {n} of another kind left as they were"),
            };
            if changes.is_empty() {
                view.notice = Some(match (grouped, target) {
                    (true, _) => format!("{label}: {GROUP_LOCKED}"),
                    (false, Some(_)) => format!("{label}: the tile chosen fits none of them"),
                    (false, None) => "No other tile fits there".to_string(),
                });
                // (A group's tile: its whole group in red, as the other
                // tools show it.)
                let shown = if grouped {
                    crate::tile_select::locked_groups(tools, &before, &cells)
                } else {
                    cells
                };
                view.refused = Some((shown, std::time::Instant::now()));
                return;
            }
            view.notice = None;
            tile_command(app, view, &before, &changes, &label);
            if left > 0 {
                view.notice = Some(why(left));
            }
        }
    }
}

/// The tile tools' keys (Options › Keyboard, the area view's): with tiles
/// selected in Select Tiles, the tool on them, as its row in the tiles
/// palette; else the tool chosen as a brush, or put down if it is the one
/// in hand.
pub(crate) fn tool_keys(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView) {
    use crate::keys::Cmd;
    let Some(tileset) = view.terrain.as_ref().map(|t| t.tileset) else { return };
    let keys = [
        (Cmd::Eraser, Brush::Eraser, false),
        (Cmd::RefineTile, Brush::Refine, false),
        (Cmd::NextTileAppearance, Brush::Appearance { back: false }, false),
        (Cmd::PreviousTileAppearance, Brush::Appearance { back: true }, false),
        (Cmd::RotateTile, Brush::Rotate, false),
        (Cmd::RotateTileClockwise, Brush::Rotate, true),
    ];
    let Some(&(_, brush, shift)) =
        keys.iter().find(|(cmd, ..)| ui.input(|i| app.keymap.pressed(i, *cmd)))
    else {
        return;
    };
    take_tool(app, view, tileset, brush, shift);
}

/// The tile tool `brush` as its key takes it: on the tiles selected in
/// Select Tiles, else chosen as a brush, or put down if it is the one in
/// hand (the header's Eraser with Terrain in hand too).
pub(crate) fn take_tool(
    app: &mut Moonglow,
    view: &mut AreaView,
    tileset: ResRef,
    brush: Brush,
    shift: bool,
) {
    let target = if brush == Brush::Refine { app.palette.tile_choice } else { None };
    if view.tile_mode && !view.tile_selection.is_empty() {
        if let Some(what) = on_selection(brush, target, shift) {
            act_on_selection(app, view, what);
        }
        return;
    }
    // As a click on its row in the palette.
    let label = tool_label(app, view, brush);
    let on = app.palette.tile_brush.as_ref().is_some_and(|b| b.label == label && b.brush == brush);
    app.palette.tile_brush =
        (!on).then_some(TileBrush { tileset, label, brush, target, exact: false });
    if brush != Brush::Refine {
        app.palette.tile_choice = None;
    }
    if !on {
        // (A brush chosen: out of Select Tiles, which it would sit on top
        // of, and no blueprint to place.)
        app.palette.selected = None;
        if view.tile_mode {
            view.tile_mode = false;
            view.selection.clear();
            view.tile_selection.clear();
        }
    }
}

/// The tile tools' keys as Options › Keyboard has them, as their tips
/// name them (`Key: R; Shift+R: clockwise`); none for a tool without.
fn tool_key_names(app: &Moonglow, ctx: &egui::Context) -> Vec<(Brush, String)> {
    use crate::keys::Cmd;
    let key = |cmd: Cmd| app.keymap.label(cmd, ctx);
    let rotate = match (key(Cmd::RotateTile), key(Cmd::RotateTileClockwise)) {
        (k, c) if k.is_empty() && c.is_empty() => String::new(),
        (k, c) if c.is_empty() => format!("Key: {k}"),
        (k, c) if k.is_empty() => format!("Key: {c} (clockwise)"),
        (k, c) => format!("Key: {k}; {c}: clockwise"),
    };
    let key = |cmd: Cmd| match key(cmd) {
        k if k.is_empty() => k,
        k => format!("Key: {k}"),
    };
    vec![
        (Brush::Eraser, key(Cmd::Eraser)),
        (Brush::Refine, key(Cmd::RefineTile)),
        (Brush::Appearance { back: false }, key(Cmd::NextTileAppearance)),
        (Brush::Appearance { back: true }, key(Cmd::PreviousTileAppearance)),
        (Brush::Rotate, rotate),
    ]
}

/// The tile tools' keys as Options › Keyboard has them, shown after
/// their rows' names (the AreaTiles board's `X` beside the Eraser; Rotate
/// Tile's first key alone); none for a tool without.
fn tool_caps(app: &Moonglow, ctx: &egui::Context) -> Vec<(Brush, String)> {
    use crate::keys::Cmd;
    let key = |cmd: Cmd| app.keymap.label(cmd, ctx);
    vec![
        (Brush::Eraser, key(Cmd::Eraser)),
        (Brush::Refine, key(Cmd::RefineTile)),
        (Brush::Appearance { back: false }, key(Cmd::NextTileAppearance)),
        (Brush::Appearance { back: true }, key(Cmd::PreviousTileAppearance)),
        (Brush::Rotate, key(Cmd::RotateTile)),
    ]
}

/// The name of a tile tool's row in the tiles palette (the Eraser's is
/// the tileset palette's own, in the game's language: read here if the
/// palette has not been shown yet).
fn tool_label(app: &mut Moonglow, view: &AreaView, brush: Brush) -> String {
    fn find(items: &[PaletteItem], brush: Brush) -> Option<&str> {
        items.iter().find_map(|i| match i {
            PaletteItem::Brush { label, brush: b } if *b == brush => Some(label.as_str()),
            PaletteItem::Folder { items, .. } => find(items, brush),
            _ => None,
        })
    }
    if let Some((label, _)) = TOOLS.iter().find(|(_, b)| *b == brush) {
        return (*label).to_string();
    }
    let Some(tools) = view.terrain.as_ref() else { return "Eraser".into() };
    let palette = match app.palette.tile_palettes.get(&tools.tileset) {
        Some(p) => Some(p.clone()),
        None => app.game.as_deref().map(|game| {
            let p = Arc::new(TilesetPalette::read(game, tools.tileset, &tools.set, &tools.index));
            app.palette.tile_palettes.insert(tools.tileset, p.clone());
            p
        }),
    };
    palette.as_ref().and_then(|p| find(&p.branches, brush)).unwrap_or("Eraser").to_string()
}

/// Whether the Exact tile switch applies to `brush`: a tile or a group
/// chosen in the Gallery.
fn exactable(brush: Brush) -> bool {
    matches!(brush, Brush::Tile(_) | Brush::Group(_))
}

/// The tiles palette's Exact tile switch's name.
pub(crate) const EXACT_TILE: &str = "Exact Tile";

/// The tiles palette's Select Tiles row's name.
const SELECT_TILES: &str = "Select Tiles";

/// What a tile tool's click does (`shift`: held, Rotate Tile turning the
/// other way); `None` for other brushes.
fn tile_step(brush: &TileBrush, shift: bool) -> Option<TileStep> {
    match brush.brush {
        Brush::Appearance { back } => Some(TileStep::Appearance { back }),
        Brush::Rotate => Some(TileStep::Rotate { back: shift }),
        _ => None,
    }
}

/// Whether a right click with `brush` opens the tile menu: those with no
/// right click of their own (Raise/Lower lowers, a crosser is taken off,
/// a group or a tile is turned).
pub(crate) fn menu_on_right_click(brush: &TileBrush) -> bool {
    matches!(
        brush.brush,
        Brush::Terrain(_)
            | Brush::Eraser
            | Brush::Refine
            | Brush::Appearance { .. }
            | Brush::Rotate
    )
}

/// A terrain brush (or Raise/Lower, or the Eraser) dragged across the
/// area: the corners (the Eraser's tiles) it has marked, in order, to paint
/// when it is let go.
#[derive(Debug, Clone, Default)]
pub(crate) struct TerrainDrag {
    /// Where the pointer was last seen.
    at: Option<Vec3>,
    /// The corners passed (the path), or the tiles.
    corners: Vec<(u32, u32)>,
    /// The corner (or tile) under the pointer.
    here: Option<(u32, u32)>,
    /// It marks tiles, not corners (the Eraser).
    tiles: bool,
    /// Shift is held: the drag marks the rectangle from its first corner
    /// to the one under the pointer, not its path.
    fill: bool,
}

impl TerrainDrag {
    /// The corners (or tiles) to paint, in order: the path, or with Shift
    /// the rectangle from the first to the pointer's, row by row.
    fn marked(&self) -> Vec<(u32, u32)> {
        match (self.fill, self.corners.first(), self.here) {
            (true, Some(&(x0, y0)), Some((x1, y1))) => (y0.min(y1)..=y0.max(y1))
                .flat_map(|y| (x0.min(x1)..=x0.max(x1)).map(move |x| (x, y)))
                .collect(),
            _ => self.corners.clone(),
        }
    }

    /// What the drag marks at spot `s`: its corner, or its tile.
    fn mark(&self, s: Spot) -> (u32, u32) {
        if self.tiles { s.cell } else { s.corner }
    }

    /// The pointer reaching corner `c`: marked if new; back at the corner
    /// before the last, the last is let go (the drag run back).
    fn reach(&mut self, c: (u32, u32)) {
        let n = self.corners.len();
        if n >= 2 && self.corners[n - 2] == c {
            self.corners.pop();
        } else if !self.corners.contains(&c) {
            self.corners.push(c);
        }
    }
}

/// The spot at ground point `p` of a `width` × `height` area.
pub fn spot(p: Vec3, width: u32, height: u32) -> Option<Spot> {
    if width == 0 || height == 0 {
        return None;
    }
    let (u, v) = (p.x / mg_area::TILE_SIZE, p.y / mg_area::TILE_SIZE);
    if u < -0.5 || v < -0.5 || u > width as f32 + 0.5 || v > height as f32 + 0.5 {
        return None;
    }
    let corner =
        (u.round().clamp(0.0, width as f32) as u32, v.round().clamp(0.0, height as f32) as u32);
    let cell = (
        u.floor().clamp(0.0, (width - 1) as f32) as u32,
        v.floor().clamp(0.0, (height - 1) as f32) as u32,
    );
    let (fu, fv) = (u - cell.0 as f32, v - cell.1 as f32);
    // The nearest edge: south, east, north, west.
    let distances = [fv, 1.0 - fu, 1.0 - fv, fu];
    let edge = (0..4).min_by(|&a, &b| distances[a].total_cmp(&distances[b])).unwrap_or(0);
    let centre = (fu - 0.5).abs().max((fv - 0.5).abs()) < 0.1;
    Some(Spot { corner, cell, edge, centre, depth: distances[edge], point: p })
}

/// The brush that applies to `view`'s area, if one is chosen for its
/// tileset.
pub(crate) fn active(app: &Moonglow, view: &AreaView) -> Option<TileBrush> {
    // (None on a read-only area: its tiles aren't changed.)
    if view.read_only.is_some() {
        return None;
    }
    let mut b = app.palette.tile_brush.clone()?;
    let tools = view.terrain.as_ref()?;
    b.exact = app.settings.exact_tiles && exactable(b.brush);
    (tools.tileset == b.tileset).then_some(b)
}

/// The area's grid as the workspace has it.
pub(crate) fn current_grid(app: &mut Moonglow, view: &AreaView) -> Option<Grid> {
    let tools = view.terrain.as_ref()?;
    let free = app.settings.edit_group_tiles;
    let ws = app.ws.as_mut()?;
    let are = ws.doc(&ResKey::new(view.area, ResType::ARE)).ok()?;
    let mut g = grid(&are.root, &tools.index)?;
    g.free_groups = free;
    Some(g)
}

/// Why a stroke of a group's tiles is refused, after its label.
pub(crate) const GROUP_LOCKED: &str = "tiles of a group or feature (in red) change only with \
     it whole: the Eraser takes all of it away, or Options › Area › Allow editing tiles of groups \
     and features";

/// The status line for a stroke `label` refused at `blocked` (the tiles
/// in the way, flashing red; `at`, the tile clicked, when none is).
pub(crate) fn refusal(
    tools: &Tools,
    grid: &Grid,
    label: &str,
    blocked: &[(u32, u32)],
    at: Option<(u32, u32)>,
) -> String {
    let locked = |&(x, y): &(u32, u32)| grid.locked(&tools.index, x, y);
    if blocked.iter().any(locked) || (blocked.is_empty() && at.as_ref().is_some_and(locked)) {
        format!("{label}: {GROUP_LOCKED}")
    } else if blocked.is_empty() {
        format!("{label}: no tile fits there")
    } else {
        format!("{label}: no tile fits the tiles shown in red")
    }
}

/// The tiles to flash red for a refused stroke: those in its way, or
/// where none is, the group of the tile clicked (`at`), if it is one's.
fn refused_cells(tools: &Tools, grid: &Grid, at: Option<(u32, u32)>) -> Vec<(u32, u32)> {
    let blocked = grid.blocked();
    match at {
        Some((x, y)) if blocked.is_empty() && grid.locked(&tools.index, x, y) => {
            grid.group_cells(&tools.index, x, y).unwrap_or_else(|| vec![(x, y)])
        }
        _ => blocked,
    }
}

/// The warning after a change with tiles of groups free to edit, where it
/// left `n` groups part changed.
fn broken_warning(label: &str, n: usize) -> String {
    let groups = if n == 1 { "a group or feature".to_string() } else { format!("{n} groups") };
    format!(
        "{label}: {groups} left part changed (Allow editing tiles of groups and features is on; \
         Undo puts it back)"
    )
}

/// The stroke `brush` makes at `spot`, and a label for it.
fn stroke(
    tools: &Tools,
    grid: &Grid,
    brush: &TileBrush,
    spot: Spot,
    lower: bool,
    cycle: bool,
    turns: u8,
) -> (Option<Stroke>, String) {
    let (x, y) = spot.corner;
    let label = format!("Paint {}", brush.label);
    // (A spot past the grid's edges, as a larger area had it: nothing.)
    if !grid.lattice.has_corner(x, y) || !grid.lattice.has_cell(spot.cell.0, spot.cell.1) {
        return (None, label);
    }
    match brush.brush {
        // Shift + click on a corner of the brush's terrain: the tiles
        // around it each step to their next variant, in Aurora's order.
        Brush::Terrain(t) if cycle && grid.lattice.corner(x, y).terrain == t => {
            let mut fixed = Vec::new();
            let (w, h) = (grid.lattice.width(), grid.lattice.height());
            for (dx, dy) in [(-1i64, -1i64), (0, -1), (-1, 0), (0, 0)] {
                let (cx, cy) = (i64::from(x) + dx, i64::from(y) + dy);
                if cx < 0 || cy < 0 || cx >= i64::from(w) || cy >= i64::from(h) {
                    continue;
                }
                let (cx, cy) = (cx as u32, cy as u32);
                if grid.locked(&tools.index, cx, cy) {
                    continue;
                }
                if let Some(p) =
                    next_fit(&tools.index, &grid.lattice.cell(cx, cy), grid.tile(cx, cy))
                {
                    fixed.push(((cx, cy), p));
                }
            }
            let s = Stroke { lattice: grid.lattice.clone(), cells: Vec::new(), fixed };
            (Some(s), "Next tiles".into())
        }
        Brush::Terrain(t) => (grid.paint(&tools.index, &tools.rules, x, y, t), label),
        Brush::RaiseLower => {
            let what = if lower { "Lower terrain" } else { "Raise terrain" };
            (grid.raise(&tools.index, &tools.rules, x, y, !lower), what.into())
        }
        Brush::Eraser if cycle => (next_tile(tools, grid, spot), "Next tile".into()),
        Brush::Refine => {
            let st = refined(tools, grid, brush, spot.cell).map(|_| Stroke {
                lattice: grid.lattice.clone(),
                cells: vec![spot.cell],
                fixed: Vec::new(),
            });
            (st, "Refine tile".into())
        }
        Brush::Appearance { .. } | Brush::Rotate => {
            let step = tile_step(brush, cycle);
            let st = step.and_then(|step| step.of(tools, grid, spot.cell)).map(|_| Stroke {
                lattice: grid.lattice.clone(),
                cells: vec![spot.cell],
                fixed: Vec::new(),
            });
            (st, step.map_or("", TileStep::label).into())
        }
        // Exact tile: in its cell alone, at the height of the tile there,
        // nothing around it fitted to it (as the plugin API's `set_tile`).
        Brush::Tile(t) if brush.exact => {
            let (cx, cy) = spot.cell;
            let height = grid.tile(cx, cy).height;
            let p = Placement { tile: t, orientation: turns % 4, height };
            let label = format!("Exact Tile {}", brush.label);
            (grid.set_exact(&tools.index, cx, cy, p), label)
        }
        Brush::Tile(t) => {
            let p = Placement { tile: t, orientation: turns % 4, height: 0 };
            let (cx, cy) = spot.cell;
            (grid.place_tiles(&tools.index, &[((0, 0), Some(p))], cx, cy), label)
        }
        Brush::Eraser => (grid.erase(&tools.index, spot.cell.0, spot.cell.1), "Erase tile".into()),
        Brush::Crosser(c) => {
            (grid.lay_crosser(&tools.index, &[(spot.cell, spot.edge)], &[], c).0, label)
        }
        // Exact tile with a group: its tiles as they are, nothing around
        // fitted to them (a staircase among walls).
        // (A group the tileset no longer has, after its file changed
        // and was read again: no stroke.)
        Brush::Group(g) if g >= tools.set.groups.len() => (None, label),
        Brush::Group(g) if brush.exact => {
            let group = &tools.set.groups[g];
            let (cx, cy) = spot.cell;
            let st = grid.place_group_exact(&tools.index, group, cx, cy, turns);
            (st, format!("Exact {}", brush.label))
        }
        Brush::Group(g) => {
            let group = &tools.set.groups[g];
            let (cx, cy) = spot.cell;
            (grid.place_group(&tools.index, group, cx, cy, turns), format!("Place {}", brush.label))
        }
    }
}

/// The stroke choosing the tile under `spot` again (the next that fits
/// there, which the commit picks); `None` when no other fits, or it is a
/// group's.
fn next_tile(tools: &Tools, grid: &Grid, spot: Spot) -> Option<Stroke> {
    next_of(tools, grid, spot.cell).map(|_| Stroke {
        lattice: grid.lattice.clone(),
        cells: vec![spot.cell],
        fixed: Vec::new(),
    })
}

/// The next tile that fits cell `(x, y)` in Aurora's order (Shift + right
/// click's), unless the tile there is a group's.
pub(crate) fn next_of(tools: &Tools, grid: &Grid, (x, y): (u32, u32)) -> Option<Placement> {
    if grid.locked(&tools.index, x, y) {
        return None;
    }
    next_fit(&tools.index, &grid.lattice.get_cell(x, y)?, grid.get_tile(x, y)?)
}

/// Cells a stroke changed, and their new tiles.
type Changes = Vec<((u32, u32), Placement)>;

/// Puts a stroke into the ARE as one command; `pick` chooses each cell's
/// tile (at random among those that fit, if `None`).
fn commit(
    app: &mut Moonglow,
    view: &mut AreaView,
    mut grid: Grid,
    stroke: Option<Stroke>,
    label: &str,
    pick: Option<Placement>,
) {
    let Some(tools) = view.terrain.as_ref() else { return };
    let Some(stroke) = stroke else {
        // The tiles in the way flash red, as in Aurora (a group's tile
        // clicked, its group).
        let at = view.spot.map(|s| s.cell);
        view.notice = Some(refusal(tools, &grid, label, &grid.blocked(), at));
        view.refused = Some((refused_cells(tools, &grid, at), std::time::Instant::now()));
        return;
    };
    let before = grid.clone();
    // The tiles the preview showed; the next preview chooses anew.
    let changes = changes(tools, &mut grid, stroke, pick, view.preview_seed);
    view.preview_seed = fastrand::u64(..);
    view.notice = None;
    tile_command(app, view, &before, &changes, label);
}

/// What `stroke` (or `pick`, the tile chosen for its one cell) makes of
/// `grid`'s tiles, choosing among those that fit by `seed`: the cells
/// changed and their new tiles.
fn changes(
    tools: &Tools,
    grid: &mut Grid,
    stroke: Stroke,
    pick: Option<Placement>,
    seed: u64,
) -> Changes {
    match pick {
        Some(p) => {
            let Some(&(x, y)) = stroke.cells.first().filter(|c| grid.lattice.has_cell(c.0, c.1))
            else {
                return Vec::new();
            };
            let w = grid.lattice.width();
            grid.tiles[(y * w + x) as usize] = p;
            vec![((x, y), p)]
        }
        None => grid.apply(&tools.index, stroke, &mut fastrand::Rng::with_seed(seed)),
    }
}

/// What a click with `brush` at `s` does (Shift held or not; `lower`: the
/// right button with Raise/Lower; `turns`: a group's): its stroke and
/// label, and for a click that only steps a tile, the tile it steps to.
fn click(
    tools: &Tools,
    g: &Grid,
    brush: &TileBrush,
    s: Spot,
    shift: bool,
    lower: bool,
    turns: u8,
) -> (Option<Stroke>, String, Option<Placement>) {
    // (A brush's stroke reads only what is its own of `lower`, `cycle` and
    // `turns`.)
    let refine = brush.brush == Brush::Refine;
    let cycle = refine || shift && matches!(brush.brush, Brush::Eraser | Brush::Terrain(_));
    // (Rotate Tile's Shift: the other way round.)
    let cycle = cycle || shift && brush.brush == Brush::Rotate;
    let (st, label) = stroke(tools, g, brush, s, lower, cycle, turns);
    let pick = if refine {
        refined(tools, g, brush, s.cell)
    } else if let Some(step) = tile_step(brush, cycle) {
        step.of(tools, g, s.cell)
    } else if cycle && brush.brush == Brush::Eraser {
        next_of(tools, g, s.cell)
    } else {
        None
    };
    (st, label, pick)
}

/// What a click would make of the tiles under the pointer (Shift held or
/// not), or a drag going on if let go now, to show before it: the changed
/// tiles, as the area's with their new tile, and their indices. Nothing
/// for a stroke that changes nothing.
pub(crate) fn preview(app: &mut Moonglow, view: &mut AreaView, shift: bool) -> Option<Preview> {
    // (Nothing is painted while other tiles show.)
    if view.swaps.showing() {
        return None;
    }
    // Worked out anew only when what it depends on changes, not every frame.
    let key = preview_key(app, view, shift);
    if let Some((k, p)) = &view.preview_cache
        && *k == key
    {
        return p.clone();
    }
    let p = work_out_preview(app, view, shift);
    view.preview_cache = Some((key, p.clone()));
    p
}

/// What a tile preview shows: the changed tiles, and the indices of those
/// they replace. (Shared: the one worked out is handed out every frame
/// it is shown, a thousand tiles of a rectangle over a whole area.)
pub(crate) type Preview = (Arc<Vec<mg_area::AreaTile>>, Arc<Vec<usize>>);

/// What a tile preview (and the brush's cursor) depends on, with Shift
/// held or not.
fn preview_key(app: &Moonglow, view: &AreaView, shift: bool) -> PreviewKey {
    PreviewKey {
        brush: active(app, view),
        // (Where in it the pointer is, to the millimetre, changes nothing.)
        spot: view.spot.map(|s| Spot { point: Vec3::ZERO, ..s }),
        shift,
        turns: view.group_turns,
        seed: view.preview_seed,
        revision: app.ws.as_ref().map(|ws| ws.revision()),
        marked: view.terrain_drag.as_ref().map(TerrainDrag::marked),
        crossing: crossing_shown(view),
        free_groups: app.settings.edit_group_tiles,
    }
}

/// What a tile preview depends on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PreviewKey {
    brush: Option<TileBrush>,
    spot: Option<Spot>,
    shift: bool,
    turns: u8,
    seed: u64,
    revision: Option<u64>,
    marked: Option<Vec<(u32, u32)>>,
    crossing: Vec<((u32, u32), usize)>,
    /// Options › Area › Allow editing tiles of groups and features.
    free_groups: bool,
}

fn work_out_preview(app: &mut Moonglow, view: &AreaView, shift: bool) -> Option<Preview> {
    let brush = active(app, view)?;
    let mut g = current_grid(app, view)?;
    let (model, tools) = (view.model.as_ref()?, view.terrain.as_ref()?);
    let seed = view.preview_seed;
    let changed = if let Some(drag) = &view.terrain_drag {
        // A drag: what letting go now would paint.
        let size = (model.width, model.height);
        paint_corners(tools, &mut g, &brush, drag, size, seed, view.group_turns).0
    } else if let (false, Brush::Crosser(c)) = (view.crossing.is_empty(), brush.brush) {
        let st = crosser_stroke(tools, &g, crossing_shown(view), c);
        changes(tools, &mut g, st?, None, seed)
    } else {
        let s = view.spot?;
        let (st, _, pick) = click(tools, &g, &brush, s, shift, false, view.group_turns);
        changes(tools, &mut g, st?, pick, seed)
    };
    let (mut tiles, mut hidden) = (Vec::new(), Vec::new());
    for ((x, y), p) in changed {
        let i = (y * model.width + x) as usize;
        let Some(old) = model.tiles.get(i) else { continue };
        let mut t = old.clone();
        t.id = i64::from(p.tile);
        t.model = tools.set.tiles.get(p.tile as usize).map(|t| t.model.to_ascii_lowercase());
        t.orientation = p.orientation;
        t.height = p.height;
        t.position.z = p.height as f32 * model.height_step;
        tiles.push(t);
        hidden.push(i);
    }
    (!tiles.is_empty()).then(|| (Arc::new(tiles), Arc::new(hidden)))
}

/// One command putting `changes` (cells and their new tiles) into the
/// area, with fresh lights, and the doors the tiles bring and take. Where
/// it leaves a group part changed (tiles of groups free to edit), the
/// status line warns.
pub(crate) fn tile_command(
    app: &mut Moonglow,
    view: &mut AreaView,
    before: &Grid,
    changes: &[((u32, u32), Placement)],
    label: &str,
) {
    tile_command_keeping(app, view, before, changes, label, &[]);
}

/// [`tile_command`], the cells of `kept` keeping those tile structs'
/// lights and animation loops (pasted tiles).
pub(crate) fn tile_command_keeping(
    app: &mut Moonglow,
    view: &mut AreaView,
    before: &Grid,
    changes: &[((u32, u32), Placement)],
    label: &str,
    kept: &[((u32, u32), mg_gff::Struct)],
) {
    tile_command_with(app, view, before, changes, label, kept, Vec::new());
}

/// [`tile_command_keeping`], with `extra` edits in the same command (what
/// stands on a tile raised or lowered, moved with it).
pub(crate) fn tile_command_with(
    app: &mut Moonglow,
    view: &mut AreaView,
    before: &Grid,
    changes: &[((u32, u32), Placement)],
    label: &str,
    kept: &[((u32, u32), mg_gff::Struct)],
    extra: Vec<mg_edit::Edit>,
) {
    if let Some(command) = tile_command_made(app, view, before, changes, label, kept, extra) {
        app.actions.push(crate::Action::Apply(command));
    }
}

/// What a cell's tile keeps of the struct it comes from, after
/// `mg_area::terrain::tile_edits` gave it fresh lights: the lights, the
/// animation loops and the replacement texture of the struct kept for it
/// (`kept`: a tile pasted, stepped or turned), by the one list of them
/// ([`crate::tile_select::FIELDS`]). The replacement texture is a row of
/// the tileset's table that goes with the tile it was set on: a cell
/// whose kept struct has none loses the one its old tile had, and so
/// does a cell given another tile with nothing kept for it (one painted
/// over). `root` is the ARE's as it is, `width` its tiles across.
fn kept_edits(
    key: ResKey,
    root: &mg_gff::Struct,
    width: u32,
    changes: &[((u32, u32), Placement)],
    kept: &[((u32, u32), mg_gff::Struct)],
) -> Vec<mg_edit::Edit> {
    const REPLACE: &str = "Tile_ReplaceTex";
    let place = |(x, y): (u32, u32)| (y * width + x) as usize;
    let now = |cell: (u32, u32)| root.list("Tile_List").and_then(|l| l.get(place(cell)));
    let set =
        |cell: (u32, u32), label: &str, value: Option<mg_gff::Value>| mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root().item("Tile_List", place(cell)),
            label: label.into(),
            value,
        };
    let mut edits = Vec::new();
    for (cell, copied) in kept {
        for label in crate::tile_select::FIELDS {
            match copied.get(label) {
                Some(v) => edits.push(set(*cell, label, Some(v.clone()))),
                None if label == REPLACE && now(*cell).is_some_and(|t| t.get(label).is_some()) => {
                    edits.push(set(*cell, label, None));
                }
                None => {}
            }
        }
    }
    for &(cell, p) in changes {
        if kept.iter().any(|(k, _)| *k == cell) {
            continue;
        }
        let Some(tile) = now(cell).filter(|t| t.get(REPLACE).is_some()) else { continue };
        if tile.integer("Tile_ID") != Some(i64::from(p.tile)) {
            edits.push(set(cell, REPLACE, None));
        }
    }
    edits
}

/// The command [`tile_command_with`] applies, made against the area as
/// the workspace has it now, for a caller that applies it at once (Tile
/// Properties, whose own step goes over it); `None` when nothing changes.
pub(crate) fn tile_command_made(
    app: &mut Moonglow,
    view: &mut AreaView,
    before: &Grid,
    changes: &[((u32, u32), Placement)],
    label: &str,
    kept: &[((u32, u32), mg_gff::Struct)],
    extra: Vec<mg_edit::Edit>,
) -> Option<Command> {
    if view.swaps.showing() {
        view.notice = Some(crate::swaps::HELD.into());
        return None;
    }
    let broken = view.terrain.as_ref().map_or(0, |t| before.groups_broken(&t.index, changes).len());
    if broken > 0 {
        view.notice = Some(broken_warning(label, broken));
    }
    let (Some(ws), Some(game), Some(tools)) =
        (app.ws.as_mut(), app.game.as_deref(), view.terrain.as_ref())
    else {
        return None;
    };
    let key = ResKey::new(view.area, ResType::ARE);
    let Ok(are) = ws.doc(&key) else { return None };
    let root = are.root.clone();
    let scheme = root
        .integer("LightingScheme")
        .and_then(|row| mg_module::new::Scheme::read(game, row.max(0) as usize).ok());
    let mut lights_rng = fastrand::Rng::new();
    let mut lights = || scheme.as_ref().map_or([0; 3], |s| s.tile_lights(&mut lights_rng));
    let mut edits = tile_edits(key, &root, &tools.set, changes, &mut lights);
    let width = root.integer("Width").unwrap_or(0).max(0) as u32;
    edits.extend(kept_edits(key, &root, width, changes, kept));
    let git_key = ResKey::new(view.area, ResType::GIT);
    if let Ok(git) = ws.doc(&git_key) {
        let git = git.root.clone();
        let read =
            |r: ResRef| mg_module::gff_root(Some(&ws.module), game, &ResKey::new(r, ResType::UTD));
        let step = tools.set.general.transition;
        let old = |(x, y): (u32, u32)| before.tile(x, y);
        edits.extend(mg_area::terrain::door_edits(
            game, git_key, &git, &tools.set, step, &old, changes, &read,
        ));
    }
    // (The extra edits first: they name the area's objects as they are,
    // before the doors the tiles take are removed.)
    let mut all = extra;
    all.extend(edits);
    (!all.is_empty()).then(|| Command::new(label, all))
}

/// Terrain mode's input; `false` when no tileset brush applies to the area
/// (the view then selects and moves objects).
pub(crate) fn input(
    app: &mut Moonglow,
    ui: &egui::Ui,
    view: &mut AreaView,
    response: &egui::Response,
) -> bool {
    let Some(brush) = active(app, view) else {
        view.crossing.clear();
        view.crossing_at = None;
        view.crossing_outline = None;
        view.terrain_drag = None;
        return false;
    };
    let (Some(model), Some(_)) = (view.model.as_ref(), view.terrain.as_ref()) else { return true };
    let (w, h) = (model.width, model.height);
    let at = |view: &AreaView, pos: Pos2| view.ground_at(pos, 0.0).and_then(|p| spot(p, w, h));
    view.spot = response.hover_pos().and_then(|p| at(view, p));
    let shift = ui.input(|i| i.modifiers.shift);
    // (Escape alone: a right click is the tile menu's.)
    if crate::area_view::escaped(ui, response) {
        app.palette.tile_brush = None;
        view.crossing.clear();
        view.crossing_outline = None;
        view.terrain_drag = None;
        return true;
    }
    // With a tile or a group in hand, a primary press begun on what
    // object mode would take (an object seen under the pointer, a handle
    // of the selection) is the objects': decided as it is pressed and held
    // until it is let go, so that a click selects, a drag moves, and a
    // stroke begun on the ground stays a stroke over an object. The brush
    // stays chosen; only this press passes it by.
    if object_press(app, ui, view, response, &brush, shift) {
        view.spot = None;
        view.terrain_drag = None;
        return false;
    }
    // A press that is the camera's (begun with Ctrl or Alt held: Ctrl +
    // drag, Alt + drag move the view): the brush paints nothing with it,
    // during it or when it is let go.
    if view.camera_press {
        return true;
    }
    match brush.brush {
        Brush::Crosser(c) => {
            let press = ui.input(|i| i.pointer.press_origin());
            if response.drag_started_by(egui::PointerButton::Primary)
                && view.crossing.is_empty()
                && let Some(s) = press.and_then(|p| at(view, p))
            {
                view.crossing = vec![(s.cell, s.edge)];
                view.crossing_at = Some(s.point);
            }
            if view.held.by(egui::PointerButton::Primary)
                && let Some(s) = view.spot
                && let Some(from) = view.crossing_at
            {
                // Every metre of the way, so that no quarter is skipped.
                let steps = (s.point - from).truncate().length().ceil().max(1.0) as u32;
                for k in 1..=steps {
                    let p = from.lerp(s.point, k as f32 / steps as f32);
                    if let Some(q) = spot(p, w, h) {
                        pass(&mut view.crossing, q);
                    }
                }
                view.crossing_at = Some(s.point);
                view.crossing_outline = shift.then_some(s.cell);
            }
            if !view.held.by(egui::PointerButton::Primary) && !view.crossing.is_empty() {
                view.crossing_at = None;
                let edges = crossing_shown(view);
                view.crossing.clear();
                view.crossing_outline = None;
                if let Some(g) = current_grid(app, view) {
                    let tools = view.terrain.as_ref().expect("checked");
                    let s = crosser_stroke(tools, &g, edges, c);
                    commit(app, view, g, s, &format!("Paint {}", brush.label), None);
                }
            } else if response.clicked()
                && let Some(s) = view.spot
                && let Some(g) = current_grid(app, view)
            {
                let tools = view.terrain.as_ref().expect("checked");
                let (st, label, pick) = click(tools, &g, &brush, s, shift, false, 0);
                commit(app, view, g, st, &label, pick);
            } else if response.secondary_clicked()
                && let Some(s) = view.spot
                && let Some(g) = current_grid(app, view)
                && g.lattice
                    .get_cell(s.cell.0, s.cell.1)
                    .is_some_and(|t| t.edges[s.edge] == Some(c))
            {
                // A right click where the crosser is (the cursor blue):
                // the Eraser's click on that tile for this crosser alone
                // (the road, not the stream it crosses), the brush kept.
                let tools = view.terrain.as_ref().expect("checked");
                let st = g.erase_only(&tools.index, s.cell.0, s.cell.1, Some(c));
                commit(app, view, g, st, &format!("Erase {}", brush.label), None);
            }
        }
        Brush::Group(_) => {
            // Right click turns the group a quarter, as in Aurora.
            if response.secondary_clicked() {
                view.group_turns = (view.group_turns + 1) % 4;
            } else if response.clicked()
                && let Some(s) = view.spot
                && let Some(g) = current_grid(app, view)
            {
                let tools = view.terrain.as_ref().expect("checked");
                let (st, label, pick) = click(tools, &g, &brush, s, shift, false, view.group_turns);
                // (It stays chosen, to place another.)
                commit(app, view, g, st, &label, pick);
            }
        }
        // A right click turns a tile chosen alone a quarter, as a group.
        Brush::Tile(_) if response.secondary_clicked() => {
            view.group_turns = (view.group_turns + 1) % 4;
        }
        Brush::Terrain(_) | Brush::RaiseLower | Brush::Eraser | Brush::Refine | Brush::Tile(_)
            if terrain_drag(app, view, response, &brush) => {}
        // The tile tools: a click steps the tile under the pointer, as the
        // tile menu's items do.
        Brush::Appearance { .. } | Brush::Rotate => {
            if response.clicked()
                && let Some(s) = view.spot
                && let Some(step) = tile_step(&brush, shift)
            {
                crate::tile_select::step_tiles(app, view, &[s.cell], step);
            }
        }
        _ => {
            let lower = response.secondary_clicked() && brush.brush == Brush::RaiseLower;
            if (response.clicked() || lower)
                && let Some(s) = view.spot
                && let Some(g) = current_grid(app, view)
            {
                let tools = view.terrain.as_ref().expect("checked");
                let turns = view.group_turns;
                let (st, label, pick) = click(tools, &g, &brush, s, shift, lower, turns);
                commit(app, view, g, st, &label, pick);
            }
            // (Other brushes' right click: the tile menu, which the area
            // view opens. Raise/Lower's lowers: where it finds no ground to
            // lower, a cliff face or past the area's edge, it does nothing.
            // Dropped there, the next click was the object's under the
            // pointer: its menu, or selected.)
        }
    }
    true
}

/// Whether a press on an object is the object's with `brush` in hand: a
/// tile or a group, Exact Tile on or off (the owner's rulings of
/// 2026-11-11 and 2026-11-12). The painting brushes (terrains, crossers,
/// Raise/Lower, the Eraser, Refine Tile and the tile tools) take every
/// press. The press, the hover and the status line all ask this.
pub(crate) fn objects_keep_their_presses(brush: &TileBrush) -> bool {
    matches!(brush.brush, Brush::Tile(_) | Brush::Group(_))
}

/// Whether a tile or group brush ([`objects_keep_their_presses`]) leaves
/// this frame's input to the objects ([`AreaView::object_press`]): a
/// primary press begun over what [`crate::area_view::object_takes_press`]
/// says object mode takes, from its press until it is let go (the release
/// frame included: a click and a drag's end are read then), so that
/// neither the tile's stroke nor the group's click placement sees it.
/// Sets [`AreaView::over_object`] for the hover: nothing is promised
/// there. Any other brush keeps every press, as ever.
fn object_press(
    app: &mut Moonglow,
    ui: &egui::Ui,
    view: &mut AreaView,
    response: &egui::Response,
    brush: &TileBrush,
    shift: bool,
) -> bool {
    let leaves = objects_keep_their_presses(brush);
    let (pressed, down, released, origin) = ui.input(|i| {
        let p = &i.pointer;
        (p.primary_pressed(), p.primary_down(), p.primary_released(), p.press_origin())
    });
    if pressed {
        view.object_press = leaves
            && response.hovered()
            && origin.is_some_and(|p| crate::area_view::object_takes_press(app, view, p, shift));
    } else if !down && !released {
        view.object_press = false;
    }
    view.over_object = leaves
        && !down
        && response
            .hover_pos()
            .is_some_and(|p| crate::area_view::object_takes_press(app, view, p, shift));
    if view.over_object {
        view.spot = None;
    }
    view.object_press
}

/// A terrain brush (or Raise/Lower) dragged with the primary button: it
/// marks the corners the pointer passes (the Eraser, the tiles), and when
/// it is let go paints them, in order, as one command; whether a drag is
/// going on.
fn terrain_drag(
    app: &mut Moonglow,
    view: &mut AreaView,
    response: &egui::Response,
    brush: &TileBrush,
) -> bool {
    let Some(model) = view.model.as_ref() else { return false };
    let (w, h) = (model.width, model.height);
    if response.drag_started_by(egui::PointerButton::Primary) && view.terrain_drag.is_none() {
        let press = response.ctx.input(|i| i.pointer.press_origin());
        let from = press.and_then(|p| view.ground_at(p, 0.0));
        let tiles = matches!(brush.brush, Brush::Eraser | Brush::Refine | Brush::Tile(_));
        view.terrain_drag = Some(TerrainDrag { at: from, tiles, ..Default::default() });
    }
    let Some(mut drag) = view.terrain_drag.take() else { return false };
    // Every metre of the way, so that no corner is skipped.
    if let Some(to) = view.spot.map(|s| s.point) {
        let from = drag.at.unwrap_or(to);
        let steps = (to - from).truncate().length().ceil().max(1.0) as u32;
        for k in 0..=steps {
            if let Some(s) = spot(from.lerp(to, k as f32 / steps as f32), w, h) {
                drag.reach(drag.mark(s));
            }
        }
        drag.at = Some(to);
        drag.here = view.spot.map(|s| drag.mark(s));
    }
    if view.held.by(egui::PointerButton::Primary) {
        drag.fill = response.ctx.input(|i| i.modifiers.shift);
        view.terrain_drag = Some(drag);
        return true;
    }
    // Let go: each corner's stroke on the tiles the last one left.
    let (Some(mut g), Some(tools)) = (current_grid(app, view), view.terrain.as_ref()) else {
        return true;
    };
    let before = g.clone();
    // The tiles the drag's preview showed; the next chooses anew.
    let turns = view.group_turns;
    let (changes, label, refused) =
        paint_corners(tools, &mut g, brush, &drag, (w, h), view.preview_seed, turns);
    view.preview_seed = fastrand::u64(..);
    // (A group's tiles among those marked, or around a corner marked.)
    let locked = |&(x, y): &(u32, u32)| {
        let cells = if drag.tiles {
            vec![(x, y)]
        } else {
            [(0, 0), (1, 0), (0, 1), (1, 1)]
                .iter()
                .filter(|&&(dx, dy)| x >= dx && y >= dy && x - dx < w && y - dy < h)
                .map(|&(dx, dy)| (x - dx, y - dy))
                .collect()
        };
        cells.iter().any(|&(cx, cy)| before.locked(&tools.index, cx, cy))
    };
    let grouped = brush.brush != Brush::Eraser && drag.marked().iter().any(locked);
    view.notice = None;
    tile_command(app, view, &before, &changes, &label);
    let what = if drag.tiles { "tiles" } else { "corners" };
    if refused > 0 {
        view.notice = Some(match brush.brush {
            _ if grouped => format!("{label}: {refused} {what} left as they were: {GROUP_LOCKED}"),
            Brush::Refine => format!("{label}: {refused} {what} of another kind left as they were"),
            _ => format!("{label}: no tile fits at {refused} {what}"),
        });
    }
    true
}

/// A crosser drag's stroke along `edges` (its quarters; one alone, a
/// click's: the crosser on that quarter's edge, as Aurora's click), laid
/// as Aurora lays it: what no tile fits passed over, the rest laid
/// (`Grid::lay_crosser`).
fn crosser_stroke(
    tools: &Tools,
    g: &Grid,
    mut edges: Vec<((u32, u32), usize)>,
    c: mg_tiles::Crosser,
) -> Option<Stroke> {
    edges.dedup();
    if edges.is_empty() {
        return None;
    }
    g.lay_crosser(&tools.index, &edges, &[], c).0
}

/// A terrain drag's strokes, corner (or tile) by corner in order, each on
/// the tiles the last left, choosing among those that fit by `seed`: the
/// cells changed and their new tiles, the command's label, and how many
/// corners no tile fitted.
fn paint_corners(
    tools: &Tools,
    g: &mut Grid,
    brush: &TileBrush,
    drag: &TerrainDrag,
    (w, h): (u32, u32),
    seed: u64,
    turns: u8,
) -> (Changes, String, usize) {
    if brush.brush == Brush::Refine {
        return refine_cells(tools, g, brush, &drag.marked());
    }
    let mut rng = fastrand::Rng::with_seed(seed);
    // (The cells changed, in the order they first were, each once: asked
    // of a set, not of the list, for every cell of every stroke.)
    let mut changed: Vec<(u32, u32)> = Vec::new();
    let mut seen: std::collections::HashSet<(u32, u32)> = Default::default();
    let (mut label, mut refused) = (format!("Paint {}", brush.label), 0);
    // A tile's spot is its middle.
    let middle = if drag.tiles { 0.5 } else { 0.0 };
    for (x, y) in drag.marked() {
        let at = Vec3::new(
            (x as f32 + middle) * mg_area::TILE_SIZE,
            (y as f32 + middle) * mg_area::TILE_SIZE,
            0.0,
        );
        let Some(s) = spot(at, w, h) else { continue };
        let s = if drag.tiles { s } else { Spot { corner: (x, y), ..s } };
        let (st, l) = stroke(tools, g, brush, s, false, false, turns);
        match st {
            Some(st) => {
                label = l;
                for (cell, _) in g.apply(&tools.index, st, &mut rng) {
                    if seen.insert(cell) {
                        changed.push(cell);
                    }
                }
            }
            None => refused += 1,
        }
    }
    let changes = changed.iter().map(|&(x, y)| ((x, y), g.tile(x, y))).collect();
    (changes, label, refused)
}

/// A Refine Tile drag over `cells`, in order: the first becomes what a
/// click would make of it (the next tile that fits there, or the brush's
/// target tile), and every other where that tile fits as it stands (the
/// same kind of tile: its terrain and crossers) becomes it too, turned to
/// fit; the rest, and a group's tiles, are left. The cells changed and
/// their new tiles, the label, and how many were left.
fn refine_cells(
    tools: &Tools,
    g: &mut Grid,
    brush: &TileBrush,
    cells: &[(u32, u32)],
) -> (Changes, String, usize) {
    let label = "Refine tiles".to_string();
    let Some(&first) = cells.first() else { return (Vec::new(), label, 0) };
    // (With a target, the tiles where it fits, the first among them.)
    let first_made = refined(tools, g, brush, first);
    let Some(tile) = brush.target.or(first_made.map(|p| p.tile)) else {
        return (Vec::new(), label, cells.len());
    };
    let w = g.lattice.width();
    let (mut changes, mut left) = (Vec::new(), 0);
    for &(x, y) in cells {
        let made = if (x, y) == first {
            first_made
        } else if g.locked(&tools.index, x, y) {
            None
        } else {
            fit_of(tools, g, (x, y), tile)
        };
        match made {
            Some(p) if p != g.tile(x, y) => {
                g.tiles[(y * w + x) as usize] = p;
                changes.push(((x, y), p));
            }
            Some(_) => {}
            None => left += 1,
        }
    }
    (changes, label, left)
}

/// The quarters a crosser drag has marked: its path, or with Shift the
/// outline of the rectangle from its first tile to the pointer's.
fn crossing_shown(view: &AreaView) -> Vec<((u32, u32), usize)> {
    match (view.crossing.first(), view.crossing_outline) {
        (Some(&(from, _)), Some(to)) => outline(from, to),
        _ => view.crossing.clone(),
    }
}

/// The quarters (both sides of each edge crossed) of a crosser along the
/// outline of the rectangle of tiles from `a` to `b`: round its ring of
/// tiles, or straight along a rectangle one tile wide; the tile alone when
/// they are one.
fn outline(a: (u32, u32), b: (u32, u32)) -> Vec<((u32, u32), usize)> {
    let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    let cells: Vec<(u32, u32)> = if x0 == x1 || y0 == y1 {
        (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))).collect()
    } else {
        let mut ring: Vec<(u32, u32)> = (x0..=x1).map(|x| (x, y0)).collect();
        ring.extend((y0 + 1..=y1).map(|y| (x1, y)));
        ring.extend((x0..x1).rev().map(|x| (x, y1)));
        ring.extend((y0..y1).rev().map(|y| (x0, y)));
        ring
    };
    if cells.len() == 1 {
        return vec![(cells[0], mg_tiles::SOUTH)];
    }
    cells
        .windows(2)
        .flat_map(|w| {
            let there = mg_tiles::paint::path_edges(&[w[0], w[1]]).unwrap_or_default();
            let back = mg_tiles::paint::path_edges(&[w[1], w[0]]).unwrap_or_default();
            there.into_iter().chain(back)
        })
        .collect()
}

/// A crosser drag reaching spot `q`: its quarter joins the path when it is
/// a new one, and back in the one before, the last is let go (a drag run
/// back). Near a tile's centre, where the quarters meet, the drag stays in
/// its quarter, or enters by the edge it came across; within a tile it
/// turns into a side quarter only near that side's edge ([`SIDE_REACH`]).
fn pass(path: &mut Vec<((u32, u32), usize)>, q: Spot) {
    let Some(&(last, last_edge)) = path.last() else { return };
    let side = last == q.cell && (last_edge + q.edge) % 2 == 1;
    if side && !q.centre && q.depth > SIDE_REACH {
        return;
    }
    let quarter = if q.centre {
        if last == q.cell {
            return;
        }
        let (dx, dy) = (last.0 as i64 - q.cell.0 as i64, last.1 as i64 - q.cell.1 as i64);
        match (dx, dy) {
            (0, -1) => (q.cell, mg_tiles::SOUTH),
            (1, 0) => (q.cell, mg_tiles::EAST),
            (0, 1) => (q.cell, mg_tiles::NORTH),
            (-1, 0) => (q.cell, mg_tiles::WEST),
            _ => return,
        }
    } else {
        (q.cell, q.edge)
    };
    // Back into the quarter it came from: the drag is run back, and the
    // quarter it leaves is let go.
    if path.len() >= 2 && path[path.len() - 2] == quarter {
        path.pop();
    } else if path.last() != Some(&quarter) {
        path.push(quarter);
    }
}

/// The quarter a crosser drag along `path` takes at spot `q` (the cursor
/// shows it): the one [`pass`] would add, else the drag's last; before a
/// drag, the quarter under the pointer.
fn next_quarter(path: &[((u32, u32), usize)], q: Spot) -> ((u32, u32), usize) {
    let mut next = path.to_vec();
    pass(&mut next, q);
    next.last().copied().unwrap_or((q.cell, q.edge))
}

/// The cursor's colour where a click chooses tiles again (steps through
/// the tiles that fit) rather than paints: the blue of a blueprint about
/// to be placed.
pub const CYCLE: Color32 = Color32::from_rgb(120, 230, 255);

/// The brush's cursor over the view: the square of tiles around the corner
/// (red where the stroke would be refused), the tile for the Eraser, the
/// quarters a crosser drag has passed; blue ([`CYCLE`]) where a click
/// chooses tiles again rather than paints.
pub(crate) fn overlay(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView) {
    let shift = ui.input(|i| i.modifiers.shift);
    // Worked out anew only when what it depends on changes.
    let key = preview_key(app, view, shift);
    let shapes = match view.cursor_cache.take() {
        Some((k, shapes)) if k == key => shapes,
        _ => cursor(app, view, shift),
    };
    view.cursor_cache = Some((key, shapes.clone()));
    let painter = ui.painter_at(view.rect);
    for (points, color) in shapes.iter() {
        let screen: Vec<Pos2> = points.iter().filter_map(|p| view.screen_pos(*p)).collect();
        if screen.len() == points.len() {
            crate::area_view::outline(&painter, &screen, Line::new(2.0, *color));
        }
    }
    view.brush_cursor = shapes;
}

/// The brush's cursor ([`overlay`]), with Shift held or not: its outlines,
/// on the ground, and their colours.
fn cursor(app: &mut Moonglow, view: &AreaView, shift: bool) -> crate::area_view::CursorShapes {
    let shapes = std::cell::RefCell::new(Vec::new());
    cursor_shapes(app, view, shift, &shapes);
    shapes.into_inner().into()
}

fn cursor_shapes(
    app: &mut Moonglow,
    view: &AreaView,
    shift: bool,
    shapes: &std::cell::RefCell<Vec<(Vec<Vec3>, Color32)>>,
) {
    let Some(brush) = active(app, view) else { return };
    let (Some(model), Some(tools)) = (view.model.as_ref(), view.terrain.as_ref()) else { return };
    let step = model.height_step;
    let Some(g) = current_grid(app, view) else { return };
    let z = |x: u32, y: u32| g.lattice.get_corner(x, y).map_or(0.0, |c| c.height as f32 * step);
    let point =
        |x: f32, y: f32, z: f32| Vec3::new(x * mg_area::TILE_SIZE, y * mg_area::TILE_SIZE, z);
    // On the ground the pointer picks.
    let polygon = |points: &[Vec3], color: Color32| {
        shapes.borrow_mut().push((view.on_ground(points), color));
    };
    let quarter = |(cx, cy): (u32, u32), edge: usize, color: Color32| {
        let (x, y) = (cx as f32, cy as f32);
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let (a, b) = (corners[edge], corners[(edge + 1) % 4]);
        let h = z(cx, cy) + 0.05;
        polygon(
            &[point(x + 0.5, y + 0.5, h), point(x + a.0, y + a.1, h), point(x + b.0, y + b.1, h)],
            color,
        );
    };
    let ok = Color32::from_rgb(80, 220, 80);
    let refused = Color32::from_rgb(230, 60, 60);
    // A crosser drag's quarters, red where no tile fits them: letting go
    // passes over those and lays the rest.
    let crossing = crossing_shown(view);
    let passed = match (crossing.is_empty(), brush.brush) {
        (false, Brush::Crosser(c)) => g.lay_crosser(&tools.index, &crossing, &[], c).1,
        _ => Vec::new(),
    };
    for (cell, edge) in crossing {
        let red = passed.contains(&(cell, edge));
        quarter(cell, edge, if red { refused } else { Color32::from_rgb(240, 200, 60) });
    }
    // A terrain drag's marked corners (the squares round them), or tiles.
    if let Some(drag) = &view.terrain_drag {
        let o = if drag.tiles { 0.0 } else { -0.5 };
        for (x, y) in drag.marked() {
            let (fx, fy) = (x as f32 + o, y as f32 + o);
            let h = z(x, y) + 0.05;
            let square = crate::area_view::tile_square(fx, fy, h);
            polygon(&square, Color32::from_rgb(240, 200, 60));
        }
    }
    let Some(s) = view.spot else { return };
    match brush.brush {
        Brush::Crosser(c) => {
            // (With Shift, the outline is the drag's.)
            if view.crossing_outline.is_none() {
                let (cell, edge) = next_quarter(&view.crossing, s);
                // Before a drag, over a quarter the crosser already crosses,
                // a click only chooses the tile again; elsewhere a click
                // lays it on the quarter's edge, red where nothing fits it.
                let there =
                    g.lattice.get_cell(cell.0, cell.1).is_some_and(|t| t.edges[edge] == Some(c));
                let color = if !view.crossing.is_empty() {
                    ok
                } else if there {
                    CYCLE
                } else if g.lay_crosser(&tools.index, &[(cell, edge)], &[], c).0.is_none() {
                    refused
                } else {
                    ok
                };
                quarter(cell, edge, color);
            }
        }
        Brush::Group(gi) => {
            let (st, _) = stroke(tools, &g, &brush, s, false, false, view.group_turns);
            let color = if st.is_some() { ok } else { refused };
            let Some(group) = tools.set.groups.get(gi) else { return };
            for k in 0..group.tiles.len() {
                let (c, r) = mg_tiles::group_slot(k, group.columns, view.group_turns);
                let (x, y) = ((s.cell.0 as i64 + c) as f32, (s.cell.1 as i64 + r) as f32);
                let h = if x >= 0.0
                    && y >= 0.0
                    && (x as u32) < model.width
                    && (y as u32) < model.height
                {
                    z(x as u32, y as u32) + 0.05
                } else {
                    0.05
                };
                let square = crate::area_view::tile_square(x, y, h);
                polygon(&square, color);
            }
        }
        Brush::Appearance { .. } | Brush::Rotate => {
            let (x, y) = (s.cell.0 as f32, s.cell.1 as f32);
            let h = z(s.cell.0, s.cell.1) + 0.05;
            let square = crate::area_view::tile_square(x, y, h);
            let (st, _) = stroke(tools, &g, &brush, s, false, shift, 0);
            polygon(&square, if st.is_some() { CYCLE } else { refused });
        }
        Brush::Eraser | Brush::Refine => {
            let (x, y) = (s.cell.0 as f32, s.cell.1 as f32);
            let h = z(s.cell.0, s.cell.1) + 0.05;
            let square = crate::area_view::tile_square(x, y, h);
            // Refine Tile, and the Eraser with Shift, step the tile through
            // those that fit (in a drag, Shift fills a rectangle); Refine
            // Tile's target tile is refused where it does not fit.
            let cycle = shift && view.terrain_drag.is_none() || brush.brush == Brush::Refine;
            let fits = brush.target.is_none() || refined(tools, &g, &brush, s.cell).is_some();
            polygon(
                &square,
                if !fits {
                    refused
                } else if cycle {
                    CYCLE
                } else {
                    ok
                },
            );
        }
        Brush::Tile(_) => {
            let (st, _) = stroke(tools, &g, &brush, s, false, false, view.group_turns);
            let (x, y) = (s.cell.0 as f32, s.cell.1 as f32);
            let h = z(s.cell.0, s.cell.1) + 0.05;
            let square = crate::area_view::tile_square(x, y, h);
            polygon(&square, if st.is_some() { ok } else { refused });
        }
        _ => {
            // A click on a corner of the brush's own terrain adds none: it
            // chooses the tiles around it again (with Shift, the next that
            // fit).
            let own = matches!(brush.brush, Brush::Terrain(t)
                if g.lattice.get_corner(s.corner.0, s.corner.1).is_some_and(|c| c.terrain == t));
            let (st, _) = stroke(tools, &g, &brush, s, false, shift && own, 0);
            let cycle = own;
            let (x, y) = (s.corner.0 as f32, s.corner.1 as f32);
            let h = z(s.corner.0, s.corner.1) + 0.05;
            let square = [
                point(x - 0.5, y - 0.5, h),
                point(x + 0.5, y - 0.5, h),
                point(x + 0.5, y + 0.5, h),
                point(x - 0.5, y + 0.5, h),
            ];
            let color = match (st.is_some(), cycle) {
                (false, _) => refused,
                (true, true) => CYCLE,
                (true, false) => ok,
            };
            polygon(&square, color);
        }
    }
}

/// The tile under the pointer as the Status Bar's counts show it while a
/// brush is in hand: "Tile (3, 4) tcn01_a01_01".
pub(crate) fn spot_text(view: &AreaView) -> Option<String> {
    let s = view.spot?;
    let model = view.model.as_ref()?;
    view.terrain.as_ref()?;
    let tile = model.tiles.get((s.cell.1 * model.width + s.cell.0) as usize)?;
    Some(format!("Tile ({}, {}) {}", s.cell.0, s.cell.1, tile.model.as_deref().unwrap_or("?")))
}

/// The tileset palette of the area shown last, in the Palette panel:
/// Features, Groups and Terrain, each brush to choose.
pub(crate) fn palette_ui(app: &mut Moonglow, ui: &mut egui::Ui) {
    let Some(area) = app.palette.area else {
        ui.label("Open an area to paint its tiles.");
        return;
    };
    let tileset = app.area_views.get(&area).and_then(|v| v.terrain.as_ref().map(|t| t.tileset));
    crate::trace::changed_key(
        "tile palette",
        &(area, app.area_views.contains_key(&area), tileset),
        || {
            format!(
                "area {area}, its view {}, tileset {tileset:?}",
                if app.area_views.contains_key(&area) { "open" } else { "not open" }
            )
        },
    );
    let Some(tileset) = tileset else {
        ui.label("The area's tileset could not be read.");
        return;
    };
    let palette = match app.palette.tile_palettes.get(&tileset) {
        Some(p) => p.clone(),
        None => {
            let (Some(game), Some(view)) = (app.game.as_deref(), app.area_views.get(&area)) else {
                return;
            };
            let tools = view.terrain.as_ref().expect("checked");
            let p = Arc::new(TilesetPalette::read(game, tileset, &tools.set, &tools.index));
            app.palette.tile_palettes.insert(tileset, p.clone());
            p
        }
    };
    // The row over the list, as the blueprint palettes have it: every
    // heading opened or closed, how many there are (of the search, if
    // any), names or pictures, and the pictures' size.
    let filter = mg_core::text::Needle::new(&app.palette.filter);
    let gallery = app.settings.palette_gallery;
    let shown = {
        let Some(tools) = app.area_views.get(&area).and_then(|v| v.terrain.as_ref()) else {
            return;
        };
        tools.ensure_palette_cache(&palette, &app.palette.filter, &filter, gallery)
    };
    let mut fold = None;
    // (In the Gallery, as the GalleryTiles board has it: the switch, Exact
    // Tile and the size slider first, the slider taking the room left, and
    // the fold arrows and the count at the row's end; in the List, as the
    // AreaTiles board: those first.)
    let said = format!("{tileset}/{}", app.palette.filter);
    let found = !filter.is_empty();
    ui.horizontal_wrapped(|ui| {
        if !gallery {
            fold = fold_and_count(ui, &app.keymap, shown, found, &said).0;
            ui.separator();
        }
        let list = mg_uikit::IconButton::new(crate::icons::LIST, "List").icon_only(true);
        if ui.add(list.selected(!gallery)).on_hover_text("Show the brushes by name").clicked() {
            app.settings.palette_gallery = false;
        }
        let pictures = mg_uikit::IconButton::new(crate::icons::GALLERY, "Gallery").icon_only(true);
        if ui
            .add(pictures.selected(gallery))
            .on_hover_text("Show each terrain's and crosser's tiles as pictures, to choose by eye")
            .clicked()
        {
            app.settings.palette_gallery = true;
        }
        // Beside them, for the Gallery's tiles (and a tile chosen from it,
        // the List shown since): an explicit switch, not a key held, as
        // Shift, Ctrl and Alt already do things with a brush (#29).
        // (Always there, as the AreaTiles board draws it: grayed in the
        // List with no tile chosen from the pictures.)
        let tile_chosen = app.palette.tile_brush.as_ref().is_some_and(|b| exactable(b.brush));
        let applies = gallery || tile_chosen;
        let exact = &mut app.settings.exact_tiles;
        let button = mg_uikit::IconButton::new(crate::icons::EXACT_TILE, EXACT_TILE);
        let tip = "Put a tile or group chosen from the pictures in as it is. The tiles around \
                   aren't changed to fit.";
        let r = ui.add_enabled(applies, button.selectable(*exact && applies));
        crate::icons::toggled(r, exact).on_hover_text(tip).on_disabled_hover_text(format!(
            "{tip} (In the Gallery, or with a tile chosen from it)"
        ));
        if gallery {
            // (The fold arrows' and the count's width as drawn last time:
            // the slider's room is what is left before them.)
            let tail_id = egui::Id::unique("tile-palette-toolbar-tail");
            let tail = ui.data(|d| d.get_temp::<f32>(tail_id)).unwrap_or(150.0);
            let room = ui.available_size_before_wrap().x - tail - ui.spacing().item_spacing.x;
            let here = room >= crate::palette_view::SLIDER_LEAST;
            if here {
                ui.scope(|ui| {
                    ui.spacing_mut().slider_width = room;
                    crate::appearance_gallery::size_slider(app, ui);
                });
            }
            let (folded, drawn) = fold_and_count(ui, &app.keymap, shown, found, &said);
            fold = folded;
            if drawn.width() > 0.0 && (drawn.width() - tail).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(tail_id, drawn.width()));
                ui.ctx().request_discard("the tiles palette's toolbar measured");
            }
            if !here {
                ui.end_row();
                ui.scope(|ui| {
                    ui.spacing_mut().slider_width = ui.available_size_before_wrap().x.max(40.0);
                    crate::appearance_gallery::size_slider(app, ui);
                });
            }
        }
    });
    ui.separator();
    let mut chosen = app.palette.tile_brush.clone();
    let mut choice = app.palette.tile_choice;
    // (The arrow keys' cursor in the rows: moved on the rows as they were
    // drawn last, then the rows drawn again.)
    let mut list = std::mem::take(&mut app.palette.tile_list);
    list.keys(ui);
    let side = crate::appearance_gallery::tile_side(app);
    let ready = &app.thumbnails;
    let Some(view) = app.area_views.get(&area) else { return };
    let was_tile_mode = view.tile_mode;
    let mut tile_mode = was_tile_mode;
    let selected = if was_tile_mode { view.tile_selection.len() } else { 0 };
    let Some(tools) = view.terrain.as_ref() else { return };
    let mut at = Place {
        tileset,
        tools,
        chosen: &mut chosen,
        choice: &mut choice,
        tile_mode: &mut tile_mode,
        selected,
        stepped: None,
        keys: tool_key_names(app, ui.ctx()),
        caps: tool_caps(app, ui.ctx()),
        // (Its key in its tip, as the tool shelf's has it: its words and
        // its name are "Select Tiles".)
        select_tiles: app.keymap.titled(
            "Select tiles rather than objects",
            crate::keys::Cmd::SelectTiles,
            ui.ctx(),
        ),
        fold: fold.or(app.palette.fold),
        filter: &filter,
        gallery: gallery.then_some(Pictures { side, ready }),
        exact: app.settings.exact_tiles,
        shown: Vec::new(),
        open: None,
        list: &mut list,
        left: 0.0,
    };
    // (A scroll place of its own: not the blueprint palettes' list's.)
    let filter_cache = tools.palette_cache.borrow();
    let scrolled = egui::ScrollArea::vertical()
        .id_salt("palette-tiles-list")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            at.left = ui.max_rect().left();
            // (Rows 22 apart; a gallery's pictures keep their gaps.)
            if at.gallery.is_none() {
                mg_uikit::list_rows(ui);
            }
            let cache = filter_cache.as_ref();
            for item in &palette.branches {
                show_item(ui, item, &mut at, cache, 0);
            }
        });
    drop(filter_cache);
    let (shown, open, stepped) = (std::mem::take(&mut at.shown), at.open, at.stepped);
    list.end(scrolled.inner_rect.height());
    app.palette.tile_list = list;
    crate::palette_view::keys_outline(ui, scrolled.inner_rect, crate::palette_view::Keys::Palette);
    app.thumbnails.show(shown);
    // A tile tool clicked with tiles selected: the tool on them (Select
    // Tiles and the selection staying).
    if let Some(what) = stepped
        && let Some(mut view) = app.area_views.remove(&area)
    {
        act_on_selection(app, &mut view, what);
        app.area_views.insert(area, view);
    }
    if let Some(tile) = open {
        app.actions.push(crate::Action::OpenTab(crate::Tab::Tile { tileset, tile }));
    }
    app.palette.tile_choice = choice;
    use crate::area_view::tools::{AreaTool, choose_in};
    let mut taken = false;
    if chosen != app.palette.tile_brush {
        taken = chosen.is_some();
        app.palette.tile_brush = chosen;
        crate::tile_fill::remember(app);
        if taken {
            app.palette.selected = None;
            // (A brush chosen: the tool in hand is Terrain, out of Paint
            // and of tile mode, which it would sit on top of: one path,
            // the shelf's.)
            choose_in(app, area, AreaTool::Terrain);
            tile_mode = false;
        }
    }
    // (Put off by a brush just taken: done, the brush kept.)
    if tile_mode != was_tile_mode && !(taken && !tile_mode) {
        // As the view's own Select Tiles (the shelf's): what was selected
        // lets go, the brush and Paint are put down.
        if tile_mode {
            app.palette.selected = None;
        }
        choose_in(app, area, if tile_mode { AreaTool::Tiles } else { AreaTool::Select });
    }
}

/// The tiles palette's Select Tiles: the area view's tile mode (its
/// tool shelf's Select Tiles, F10), on or off, beside the tools.
fn select_tiles_row(ui: &mut egui::Ui, at: &mut Place, depth: usize) {
    let slot = at.list.slot(TileRow::Select, depth);
    let button = mg_uikit::IconButton::new(crate::icons::SELECT_TILES, SELECT_TILES);
    let tip = format!("{}. Right-click a tile for its menu.", at.select_tiles);
    let r = ui.add(button.selectable(*at.tile_mode)).on_hover_text(tip);
    at.list.seen(ui, slot, r.rect, None, false);
    if r.clicked() {
        at.list.click(ui.ctx(), slot);
    }
    if r.clicked() || at.list.asked(slot).0 {
        *at.tile_mode = !*at.tile_mode;
        if *at.tile_mode {
            *at.chosen = None;
        }
    }
}

/// A tile or a group dragged from the tiles palette's Gallery: dropped in
/// an area of its tileset, it is placed where it is dropped.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DraggedTile {
    pub tileset: ResRef,
    /// [`Brush::Tile`] or [`Brush::Group`].
    pub brush: Brush,
    pub label: String,
}

/// A tile or a group from the tiles palette dropped in an area view:
/// placed in the tile under the pointer, turned as the brush is, as a
/// click places it.
pub(crate) fn drop_tile(
    app: &mut Moonglow,
    view: &mut AreaView,
    response: &egui::Response,
    dropped: &DraggedTile,
) {
    let (Some(model), Some(tools)) = (view.model.as_ref(), view.terrain.as_ref()) else { return };
    if tools.tileset != dropped.tileset {
        return;
    }
    let (w, h) = (model.width, model.height);
    let Some(s) = response
        .hover_pos()
        .or_else(|| response.ctx.pointer_latest_pos())
        .and_then(|p| view.ground_at(p, 0.0))
        .and_then(|p| spot(p, w, h))
    else {
        return;
    };
    let Some(g) = current_grid(app, view) else { return };
    let tools = view.terrain.as_ref().expect("checked");
    let brush = TileBrush {
        tileset: dropped.tileset,
        label: dropped.label.clone(),
        brush: dropped.brush,
        target: None,
        exact: app.settings.exact_tiles && exactable(dropped.brush),
    };
    let (st, label) = stroke(tools, &g, &brush, s, false, false, view.group_turns);
    commit(app, view, g, st, &label, None);
}

/// How many entries the palette shows under `filter`: brushes, or in the
/// Gallery tiles.
/// The tiles palette's fold arrows (and their keys, while the keys are the
/// palette's) and its count of `shown` items (`found`: of a search): what
/// they ask (every heading opened or closed), and where they were drawn
/// (empty where they stand on two rows). A search typed (`said`, the
/// tileset and the search) opens every heading with a match, as it is
/// typed (as the blueprint palettes' categories): closed after, they stay
/// closed. (So does another tileset shown with the search there.)
fn fold_and_count(
    ui: &mut egui::Ui,
    keymap: &crate::keys::Keymap,
    shown: usize,
    found: bool,
    said: &str,
) -> (Option<bool>, egui::Rect) {
    let start = ui.cursor().min;
    let mut fold = crate::palette_view::fold_icons(ui, "heading", keymap);
    let keys = crate::palette_view::Keys::Palette;
    if fold.is_none()
        && crate::palette_view::keys_are(ui.ctx(), keys)
        && !ui.ctx().egui_wants_keyboard_input()
    {
        fold = crate::palette_view::fold_keys(ui, keymap);
    }
    let count = ui
        .weak(format!("{shown} item{}", if shown == 1 { "" } else { "s" }))
        .on_hover_text(if found { "Found" } else { "In this tileset's palette" });
    let typed = crate::widgets::text_changed(ui, egui::Id::unique("tile-palette-filter"), said);
    if typed && found {
        fold = fold.or(Some(true));
    }
    let one_row = count.rect.bottom() - start.y < 1.5 * ui.spacing().interact_size.y;
    let drawn = match one_row {
        true => egui::Rect::from_min_max(start, count.rect.max),
        false => egui::Rect::NOTHING,
    };
    (fold, drawn)
}

/// The tiles of a brush the search finds: all of them where the brush's
/// name has every word, else those whose model's name has the words its
/// name has not.
fn found_tiles(tools: &Tools, label: &str, tiles: &[u32], filter: &Needle) -> Vec<u32> {
    if filter.is_empty() {
        return tiles.to_vec();
    }
    let label = mg_core::text::fold(label);
    if filter.finds_folded(&label) {
        return tiles.to_vec();
    }
    tiles
        .iter()
        .copied()
        .filter(|&t| {
            tools.folded_models.get(t as usize).is_some_and(|m| filter.finds_in(&[&label, m]))
        })
        .collect()
}

/// Whether a palette entry has something the search finds: its name, or
/// the model of a tile it makes or a group has.
fn has_found(item: &PaletteItem, tools: &Tools, filter: &Needle) -> bool {
    match item {
        PaletteItem::Folder { items, .. } => items.iter().any(|i| has_found(i, tools, filter)),
        PaletteItem::Brush { label, brush: Brush::Group(g) } => {
            filter.finds(label) || group_found(tools, *g, filter)
        }
        PaletteItem::Brush { label, brush } => {
            filter.finds(label)
                || !found_tiles(tools, label, tools.brush_tiles_slice(*brush), filter).is_empty()
        }
    }
}

/// Whether the search finds the model of one of group `g`'s tiles (#35: a
/// tile only a group has is found by its group). Each model is searched
/// alone, not with the group's name: "Inn 1" is not found in Inn 2 by its
/// tiles' 1s. (The group stays one entry, one picture in the Gallery, and
/// no heading of its tiles: [`Tools::brush_tiles_slice`] has none for it.)
fn group_found(tools: &Tools, g: usize, filter: &Needle) -> bool {
    let Some(group) = tools.set.groups.get(g) else { return false };
    group
        .tiles
        .iter()
        .flatten()
        .any(|&t| tools.folded_models.get(t as usize).is_some_and(|m| filter.finds_folded(m)))
}

/// The tiles palette's Gallery: its pictures' size, and those made.
struct Pictures<'a> {
    side: f32,
    ready: &'a crate::model_view::Thumbnails,
}

/// What the tiles palette's entries are drawn with, and what they change:
/// the brush chosen, the tile chosen among the pictures, the pictures in
/// sight and the tile whose view a double click asked for.
struct Place<'a> {
    tileset: ResRef,
    tools: &'a Tools,
    chosen: &'a mut Option<TileBrush>,
    choice: &'a mut Option<u32>,
    /// The area view's tile mode (the palette's Select Tiles).
    tile_mode: &'a mut bool,
    /// How many tiles are selected in it (0 out of it): with any, the tile
    /// tools (the Eraser, Refine Tile, Next and Previous Tile Appearance
    /// and Rotate Tile) work on them rather than being chosen.
    selected: usize,
    /// What one of those tools was clicked for, on the selection.
    stepped: Option<OnSelection>,
    /// The tile tools' keys, for their tips ([`tool_key_names`]).
    keys: Vec<(Brush, String)>,
    /// The tile tools' keys as their rows show them after their names
    /// (the AreaTiles board's X beside the Eraser: [`tool_caps`]).
    caps: Vec<(Brush, String)>,
    /// The Select Tiles row's tip, with its key.
    select_tiles: String,
    fold: Option<bool>,
    filter: &'a Needle,
    gallery: Option<Pictures<'a>>,
    /// The Exact tile switch is on.
    exact: bool,
    shown: Vec<crate::model_view::Pictured>,
    open: Option<u32>,
    /// The rows drawn, and the arrow keys' cursor in them.
    list: &'a mut crate::palette_view::FlatList<TileRow>,
    /// The left edge of the list's rows: a picture grid indented under its
    /// heading keeps as much room on its right ([`centered`]).
    left: f32,
}

/// `add` (a picture grid) in `ui` as wide as leaves the same margin on
/// its right as its indent from the list's `left` edge: the grid in the
/// middle of the list, not flush with its right edge (br88).
fn centered<R>(ui: &mut egui::Ui, left: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let width = mg_uikit::gallery::centered_room(ui, left);
    ui.allocate_ui(egui::vec2(width, ui.available_height()), add).inner
}

/// A row of the tiles palette, for the arrow keys' cursor to be at: Select
/// Tiles, a folder (its depth and name) or a brush (its name and what it
/// does).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TileRow {
    Select,
    Folder(usize, String),
    Brush(String, Brush),
}

fn item_visible(item: &PaletteItem, at: &Place, cache: Option<&PaletteFilterCache>) -> bool {
    cache
        .and_then(|c| c.visible.get(&(item as *const PaletteItem as usize)).copied())
        .unwrap_or_else(|| has_found(item, at.tools, at.filter))
}

fn show_item(
    ui: &mut egui::Ui,
    item: &PaletteItem,
    at: &mut Place,
    cache: Option<&PaletteFilterCache>,
    depth: usize,
) {
    let tileset = at.tileset;
    let searching = !at.filter.is_empty();
    if searching && !item_visible(item, at, cache) {
        return;
    }
    let ptr = item as *const PaletteItem as usize;
    match item {
        PaletteItem::Folder { label, items } => {
            // (What the search finds shows, opened out as it is typed,
            // through `fold`, as the blueprint palettes' categories: they
            // can be closed again after.)
            // (Its own while a search is typed: the search cleared, the
            // heading is open or closed as it was before.)
            // (Its count at the row's end: the tileset's own items in it,
            // or those the search finds.)
            let count =
                cache.and_then(|c| c.folder_counts.get(&ptr).copied()).unwrap_or_else(|| {
                    match searching {
                        true => items.iter().filter(|i| item_visible(i, at, cache)).count(),
                        false => items.len(),
                    }
                });
            // (Its folder after the chevron, closed or open, as the
            // AreaTiles board's Features, Groups and Terrain have theirs:
            // room kept before its name, the icon painted there once it is
            // drawn, U30's #7. Its name for a screen reader its words.)
            let mut title = egui::text::LayoutJob::default();
            let format = egui::TextFormat {
                font_id: egui::TextStyle::Button.resolve(ui.style()),
                color: egui::Color32::PLACEHOLDER,
                ..Default::default()
            };
            title.append(label, mg_uikit::metrics::ICON + FOLDER_GAP, format);
            let slot = at.list.slot(TileRow::Folder(depth, label.clone()), depth);
            let fold = at.list.asked(slot).1.or(at.fold);
            let shown = egui::CollapsingHeader::new(title)
                .icon(mg_uikit::collapsing_icon)
                .id_salt((tileset, depth, label.as_str(), searching))
                .default_open(
                    searching
                        || depth == 0
                            && items.iter().any(|i| {
                                matches!(i, PaletteItem::Brush { brush: Brush::Eraser, .. })
                            }),
                )
                .open(fold)
                .show(ui, |ui| {
                    // The tools first (where tilesets list them varies),
                    // with Moonglow's Refine Tile beside the Eraser, then
                    // the rest in the palette's order.
                    let tools = TOOLS
                        .map(|(label, brush)| PaletteItem::Brush { label: label.into(), brush });
                    let mut items: Vec<&PaletteItem> = items.iter().collect();
                    let has_tools = items
                        .iter()
                        .any(|i| matches!(i, PaletteItem::Brush { brush: Brush::Eraser, .. }));
                    if has_tools {
                        // Select Tiles first: not a brush, the view's mode.
                        if !searching || at.filter.finds(SELECT_TILES) {
                            select_tiles_row(ui, at, depth + 1);
                        }
                        items.extend(tools.iter());
                    }
                    items.sort_by_key(|i| match i {
                        PaletteItem::Brush { brush: Brush::Eraser, .. } => 0,
                        PaletteItem::Brush { brush: Brush::Refine, .. } => 1,
                        PaletteItem::Brush { brush: Brush::Appearance { back: false }, .. } => 2,
                        PaletteItem::Brush { brush: Brush::Appearance { back: true }, .. } => 3,
                        PaletteItem::Brush { brush: Brush::Rotate, .. } => 4,
                        PaletteItem::Brush { brush: Brush::RaiseLower, .. } => 5,
                        _ => 6,
                    });
                    // In the Gallery, a folder's groups (its features, its
                    // buildings) are pictures, as many across as fit, as a
                    // category's blueprints are.
                    let mut groups: Vec<(&str, usize)> = Vec::new();
                    for i in items {
                        match i {
                            PaletteItem::Brush { label, brush: Brush::Group(g) }
                                if at.gallery.is_some() =>
                            {
                                if !searching || item_visible(i, at, cache) {
                                    groups.push((label.as_str(), *g));
                                }
                            }
                            _ => {
                                group_pictures(ui, &std::mem::take(&mut groups), at);
                                show_item(ui, i, at, cache, depth + 1);
                            }
                        }
                    }
                    group_pictures(ui, &groups, at);
                });
            let row = shown.header_response.rect;
            let is_open =
                egui::collapsing_header::CollapsingState::load(ui.ctx(), shown.header_response.id)
                    .is_some_and(|s| s.is_open());
            at.list.seen(ui, slot, row, Some(is_open), true);
            if shown.header_response.clicked() {
                at.list.click(ui.ctx(), slot);
            }
            let icon = match shown.openness > 0.5 {
                true => mg_uikit::Icon::FolderOpen,
                false => mg_uikit::Icon::Folder,
            };
            let side = mg_uikit::metrics::ICON;
            let at_x = row.left() + ui.spacing().indent;
            let square = egui::Rect::from_min_size(
                egui::pos2(at_x, row.center().y - side / 2.0),
                egui::vec2(side, side),
            );
            if ui.is_rect_visible(square) {
                icon.paint(ui.painter(), square, mg_uikit::tokens(ui.ctx()).text_2);
            }
            row_count(ui, row, count);
        }
        PaletteItem::Brush { label, brush } => {
            let fallback: Vec<u32>;
            let tiles: &[u32] = match (at.gallery.is_some(), cache) {
                (false, _) => &[],
                (true, Some(c)) => c.gallery_tiles.get(&ptr).map_or(&[], Vec::as_slice),
                (true, None) => {
                    fallback =
                        found_tiles(at.tools, label, at.tools.brush_tiles_slice(*brush), at.filter);
                    &fallback
                }
            };
            let slot = at.list.slot(TileRow::Brush(label.clone(), *brush), depth);
            if tiles.is_empty() {
                brush_row(ui, label, *brush, at, (slot, None));
                return;
            }
            // In the Gallery, a terrain or crosser is a heading its tiles
            // open and close under, as a category of blueprints; its name
            // chooses the brush.
            // (Its own while a search is typed, as a folder's.)
            let id = ui.make_persistent_id((tileset, "tile-heading", label.as_str(), searching));
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                searching,
            );
            if let Some(open) = at.fold {
                state.set_open(open);
            }
            if let Some(open) = at.list.asked(slot).1 {
                state.set_open(open);
            }
            let open = Some(state.is_open());
            // (`show_header` as egui has it, with the kit's chevron in place
            // of egui's triangle, as the folders above have: U30's #8.)
            let header = ui.horizontal(|ui| {
                let spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.x = 0.0;
                state.show_toggle_button(ui, mg_uikit::collapsing_icon);
                ui.spacing_mut().item_spacing = spacing;
                brush_row(ui, label, *brush, at, (slot, open));
            });
            state.show_body_indented(&header.response, ui, |ui| tile_pictures(ui, tiles, at));
            row_count(ui, header.response.rect, tiles.len());
        }
    }
}

/// The room between a palette folder's icon and its name (the board's
/// `.tree-row` gap).
const FOLDER_GAP: f32 = 4.0;

/// A heading's count at the end of its row (`row`), in `text-3`, as the
/// blueprint palettes' categories have theirs (the AreaTiles board's
/// Features 48, the GalleryTiles board's Cobble 359).
fn row_count(ui: &egui::Ui, row: egui::Rect, count: usize) {
    let t = mg_uikit::tokens(ui.ctx());
    let right = ui.max_rect().right() - 4.0;
    let font = egui::TextStyle::Body.resolve(ui.style());
    ui.painter().text(
        egui::pos2(right, row.center().y),
        egui::Align2::RIGHT_CENTER,
        count.to_string(),
        font,
        t.text_3,
    );
}

/// A brush's row: its name, chosen by a click (Refine Tile naming the
/// tile it makes, one chosen in the Gallery).
fn brush_row(
    ui: &mut egui::Ui,
    label: &str,
    brush: Brush,
    at: &mut Place,
    (slot, open): (usize, Option<bool>),
) {
    let on = at.chosen.as_ref().is_some_and(|b| b.label == label && b.brush == brush);
    let target = match brush {
        Brush::Refine => *at.choice,
        _ => None,
    };
    use crate::icons::{ERASER, NEXT_APPEARANCE, PREVIOUS_APPEARANCE, RAISE_LOWER, REFINE, ROTATE};
    let (icon, shown) = match brush {
        Brush::Eraser => (Some(ERASER), label.to_string()),
        Brush::RaiseLower => (Some(RAISE_LOWER), label.to_string()),
        Brush::Refine => {
            let model = target.and_then(|t| at.tools.set.tiles.get(t as usize));
            let to = model.map(|t| format!(" -> {}", t.model)).unwrap_or_default();
            (Some(REFINE), format!("{label}{to}"))
        }
        Brush::Appearance { back: false } => (Some(NEXT_APPEARANCE), label.to_string()),
        Brush::Appearance { back: true } => (Some(PREVIOUS_APPEARANCE), label.to_string()),
        Brush::Rotate => (Some(ROTATE), label.to_string()),
        // (A terrain's or crosser's mountain, as the AreaTiles and GalleryTiles boards
        // draw Bridge, Building, Cobble.)
        Brush::Terrain(_) | Brush::Crosser(_) => (Some(mg_uikit::Icon::Terrain), label.to_string()),
        _ => (None, label.to_string()),
    };
    let tip = match brush {
        Brush::Refine => Some("Click a tile for the next tile that fits there, in Aurora's order"),
        Brush::Appearance { back: false } => {
            Some("Click a tile for another tile of its kind, turned as it was")
        }
        Brush::Appearance { back: true } => Some("Click a tile to step back through them"),
        Brush::Rotate => {
            Some("Click a tile to turn it a quarter counter-clockwise (Shift: clockwise)")
        }
        Brush::Crosser(_) => Some("Click near a tile's side to put it on that edge, or drag"),
        _ => None,
    };
    let tip = tip.map(|tip| match brush {
        Brush::Appearance { .. } | Brush::Rotate => {
            format!("{tip}. With tiles selected, a click steps every one")
        }
        Brush::Refine => format!("{tip}. With tiles selected, a click refines them"),
        _ => tip.to_string(),
    });
    let tip = tip.or_else(|| {
        (brush == Brush::Eraser).then(|| {
            "Click a tile to remove its crossers, or a whole group. With tiles selected, a \
             click deletes them"
                .to_string()
        })
    });
    let key = at.keys.iter().find(|(b, _)| *b == brush).map(|(_, k)| k.as_str());
    let tip = match (tip, key) {
        (Some(tip), Some(k)) if !k.is_empty() => Some(format!("{tip}. {k}")),
        (tip, _) => tip,
    };
    let selecting = *at.tile_mode && at.selected > 0;
    let cap = (at.caps.iter().find(|(b, _)| *b == brush)).map(|(_, k)| k.clone());
    let cap = cap.filter(|k| !k.is_empty());
    let row = |ui: &mut egui::Ui| match icon {
        Some(icon) => ui.add(mg_uikit::IconButton::new(icon, shown).selectable(on)),
        None => ui.selectable_label(on, shown),
    };
    // (Its key after its name, in `text-3`: the board's `.sub`.)
    let mut r = match cap {
        Some(cap) => {
            ui.horizontal(|ui| {
                let r = row(ui);
                // (Painted, no label of its own: its key is in the row's
                // tip, and an "X" label would be one more node of the name.)
                let font = egui::TextStyle::Body.resolve(ui.style());
                let color = mg_uikit::tokens(ui.ctx()).text_3;
                let galley = ui.painter().layout_no_wrap(cap, font, color);
                let (at, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                ui.painter().galley(at.min, galley, color);
                r
            })
            .inner
        }
        None => row(ui),
    };
    if let Some(tip) = tip {
        r = r.on_hover_text(tip);
    }
    // (Enter on the row the keys' cursor is at is a click.)
    at.list.seen(ui, slot, r.rect, open, false);
    let clicked = r.clicked() || at.list.asked(slot).0;
    if r.clicked() {
        at.list.click(ui.ctx(), slot);
    }
    // With tiles selected, a tile tool is a button on them: it works on
    // them at once, nothing chosen (Select Tiles and the selection stay).
    if clicked
        && selecting
        && let Some(what) = on_selection(brush, target, ui.input(|i| i.modifiers.shift))
    {
        at.stepped = Some(what);
    } else if clicked {
        *at.chosen = if on {
            None
        } else {
            Some(TileBrush {
                tileset: at.tileset,
                label: label.to_string(),
                brush,
                target,
                exact: false,
            })
        };
        // (A brush other than Refine Tile lets the tile chosen go.)
        if brush != Brush::Refine {
            *at.choice = None;
        }
    }
}

/// Pictures of a tileset's groups (`(name, index)`), as many across as
/// fit, the kit's cells: a click chooses one (placed as a group is, a
/// right click in the area turning it), and one dragged into the area is
/// placed where it is dropped; the keys choose as they move.
fn group_pictures(ui: &mut egui::Ui, groups: &[(&str, usize)], at: &mut Place) {
    let Some(pictures) = &at.gallery else { return };
    if groups.is_empty() {
        return;
    }
    let (side, ready) = (pictures.side, pictures.ready);
    let tileset = at.tileset;
    let pictured = |g: usize| crate::model_view::Pictured::Group(tileset, g as u32);
    let current = groups.iter().position(|&(label, g)| {
        at.chosen.as_ref().is_some_and(|b| b.label == label && b.brush == Brush::Group(g))
    });
    let choose = |at: &mut Place, label: &str, g: usize| {
        *at.choice = None;
        *at.chosen = Some(TileBrush {
            tileset: at.tileset,
            label: label.to_string(),
            brush: Brush::Group(g),
            target: None,
            exact: false,
        });
    };
    let keys = !crate::shell::keys_blocked(ui.ctx());
    if ui.memory(|m| m.has_focus(ui.scope_id().with("group-pictures"))) {
        at.list.busy();
    }
    let grid = mg_uikit::gallery::GalleryGrid::new(
        ui.scope_id().with("group-pictures"),
        groups.len(),
        side,
    )
    .cursor(current)
    .keys_allowed(keys)
    .name("Groups");
    let left = at.left;
    let out = centered(ui, left, |ui| {
        grid.show(ui, |ui, i, rect, tile, r, cell| {
            let (label, g) = groups[i];
            let brush = Brush::Group(g);
            let made = ready.made(pictured(g));
            let on = at.chosen.as_ref().is_some_and(|b| b.label == label && b.brush == brush);
            mg_uikit::gallery::GalleryCell::new(label, crate::widgets::cell_picture(made))
                .kind(mg_uikit::Icon::Tile)
                .selected(on)
                .paint(ui, rect, tile, cell, r);
            if r.drag_started() {
                choose(at, label, g);
                let label = label.to_string();
                r.dnd_set_drag_payload(DraggedTile { tileset: at.tileset, brush, label });
            }
            if r.clicked() {
                if on {
                    *at.chosen = None;
                } else {
                    choose(at, label, g);
                }
            }
            let size = at.tools.set.groups.get(g).map(|g| (g.columns, g.rows));
            r.clone().on_hover_ui(|ui| {
                ui.strong(label);
                if let Some((columns, rows)) = size {
                    ui.label(format!("A group of {columns} by {rows} tiles"));
                }
                if let Some(Some(id)) = made {
                    ui.image(egui::load::SizedTexture::new(id, egui::vec2(180.0, 180.0)));
                }
                ui.weak("Click to place it, or drag it into the area. Right-click turns it.");
            });
        })
    });
    if let Some(i) = out.moved.or(out.activated) {
        let (label, g) = groups[i];
        choose(at, label, g);
    }
    at.shown.extend(out.ahead.map(|i| pictured(groups[i].1)));
}

/// A terrain's or crosser's tiles as pictures over their models' names
/// (in Hack, one line: Hack 11), as many across as fit, the kit's cells:
/// a click chooses one (it is painted as it is, and Refine Tile chosen
/// after it makes tiles that one), a double click opens its view, and one
/// dragged into the area is placed where it is dropped; the keys choose
/// as they move.
fn tile_pictures(ui: &mut egui::Ui, tiles: &[u32], at: &mut Place) {
    let Some(pictures) = &at.gallery else { return };
    let (side, ready) = (pictures.side, pictures.ready);
    let set = &at.tools.set;
    let pictured = |t: u32| {
        let tile = set.tiles.get(t as usize)?;
        let key = ResKey::parse(&tile.model.to_ascii_lowercase(), ResType::MDL)?;
        Some(crate::model_view::Pictured::Tile(key, 0))
    };
    let current = tiles.iter().position(|t| *at.choice == Some(*t));
    let choose = |at: &mut Place, t: u32| {
        let Some(tile) = at.tools.set.tiles.get(t as usize) else { return };
        *at.choice = Some(t);
        *at.chosen = Some(TileBrush {
            tileset: at.tileset,
            label: tile.model.clone(),
            brush: Brush::Tile(t),
            target: None,
            exact: false,
        });
    };
    let keys = !crate::shell::keys_blocked(ui.ctx());
    if ui.memory(|m| m.has_focus(ui.scope_id().with("tile-pictures"))) {
        at.list.busy();
    }
    let label = mg_uikit::gallery::label_height(false, 1, false);
    let grid =
        mg_uikit::gallery::GalleryGrid::new(ui.scope_id().with("tile-pictures"), tiles.len(), side)
            .label(label)
            .cursor(current)
            .keys_allowed(keys)
            .name("Tiles");
    let left = at.left;
    let out = centered(ui, left, |ui| {
        grid.show(ui, |ui, i, rect, size, r, cell| {
            let t = tiles[i];
            let Some(tile) = at.tools.set.tiles.get(t as usize) else { return };
            let made = pictured(t).and_then(|p| ready.made(p));
            let current = *at.choice == Some(t);
            mg_uikit::gallery::GalleryCell::new(&tile.model, crate::widgets::cell_picture(made))
                .kind(mg_uikit::Icon::Tile)
                .model(true)
                .selected(current)
                .paint(ui, rect, size, cell, r);
            if r.drag_started() {
                // (Chosen too: the area shows where it would go.)
                choose(at, t);
                let (brush, label) = (Brush::Tile(t), tile.model.clone());
                r.dnd_set_drag_payload(DraggedTile { tileset: at.tileset, brush, label });
            }
            if r.double_clicked() {
                at.open = Some(t);
            } else if r.clicked() {
                if current {
                    *at.choice = None;
                    *at.chosen = None;
                } else {
                    choose(at, t);
                }
            }
            r.clone().on_hover_ui(|ui| {
                ui.strong(&tile.model);
                ui.label(format!("Tile {t} of the tileset"));
                if let Some(Some(id)) = made {
                    let size = 180.0;
                    ui.image(egui::load::SizedTexture::new(id, egui::vec2(size, size)));
                }
                ui.weak(if at.exact {
                    "Click to place it alone, double-click for its view, or drag it into the area"
                } else {
                    "Click to paint with it, double-click for its view, or drag it into the area"
                });
            });
        })
    });
    if let Some(i) = out.moved.or(out.activated) {
        choose(at, tiles[i]);
    }
    at.shown.extend(out.ahead.filter_map(|i| pictured(tiles[i])));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_find_the_nearest_corner_tile_and_edge() {
        let s = spot(Vec3::new(34.0, 48.0, 0.0), 10, 10).unwrap();
        assert_eq!((s.corner, s.cell, s.edge), ((3, 5), (3, 4), mg_tiles::NORTH));
        let s = spot(Vec3::new(1.0, 5.0, 0.0), 10, 10).unwrap();
        assert_eq!((s.corner, s.cell, s.edge), ((0, 1), (0, 0), mg_tiles::WEST));
        // The far edge belongs to the last tile.
        let s = spot(Vec3::new(100.0, 99.0, 0.0), 10, 10).unwrap();
        assert_eq!((s.corner, s.cell), ((10, 10), (9, 9)));
        assert!(spot(Vec3::new(-20.0, 5.0, 0.0), 10, 10).is_none());
    }

    #[test]
    fn an_outline_rings_the_rectangle() {
        use mg_tiles::{EAST, NORTH, SOUTH, WEST};
        let ring = outline((2, 2), (0, 0));
        // Eight tiles round, each crossing marked on both sides.
        assert_eq!(ring.len(), 16);
        let has = |cell, edge| ring.contains(&(cell, edge));
        assert!(has((0, 0), EAST) && has((0, 0), NORTH));
        assert!(has((1, 0), WEST) && has((1, 0), EAST) && !has((1, 0), NORTH));
        assert!(has((2, 2), SOUTH) && has((2, 2), WEST));
        assert!(!ring.iter().any(|(c, _)| *c == (1, 1)), "nothing inside");
        // One tile high: a straight run.
        let run = outline((0, 1), (3, 1));
        assert_eq!(run.len(), 6);
        assert!(run.contains(&((0, 1), EAST)) && run.contains(&((3, 1), WEST)));
        assert!(!run.iter().any(|(_, e)| *e == NORTH || *e == SOUTH));
        // One tile: itself.
        assert_eq!(outline((1, 1), (1, 1)).len(), 1);
    }

    /// The review's A1: a group's brush kept while the tileset's file lost
    /// that group (Remove Last Group in the tileset editor, then Reload
    /// Resources) indexed the groups unchecked, and the next frame over
    /// the view panicked. Such a brush makes no stroke.
    #[test]
    fn a_brush_of_a_group_the_tileset_lost_makes_no_stroke() {
        let text = [
            "[GENERAL]\nName=TST01\nInterior=1\nTransition=3\nDisplayName=-1",
            "Border=A\nDefault=A\nFloor=A\n[TERRAIN TYPES]\nCount=1\n[TERRAIN0]\nName=A",
            "[CROSSER TYPES]\nCount=0\n[PRIMARY RULES]\nCount=0\n[SECONDARY RULES]\nCount=0",
            "[TILES]\nCount=2",
            "[TILE0]\nModel=t0\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A",
            "[TILE1]\nModel=t1\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A",
            "[GROUPS]\nCount=1\n[GROUP0]\nName=G\nRows=1\nColumns=1\nTile0=1\n",
        ]
        .join("\n");
        let set = Tileset::parse(text.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let name = ResRef::from_str("tst01").unwrap();
        let tools = Tools::new(name, Arc::new(set));
        let p = Placement { tile: 0, orientation: 0, height: 0 };
        let grid = Grid::new(&tools.index, 2, 2, vec![p; 4]).unwrap();
        let at = spot(Vec3::new(5.0, 5.0, 0.0), 2, 2).unwrap();
        let brush = |g, exact| TileBrush {
            tileset: name,
            label: "G".into(),
            brush: Brush::Group(g),
            target: None,
            exact,
        };
        // (The group it has is placed.)
        assert!(stroke(&tools, &grid, &brush(0, false), at, false, false, 0).0.is_some());
        for exact in [false, true] {
            assert!(stroke(&tools, &grid, &brush(1, exact), at, false, false, 0).0.is_none());
        }
    }

    /// The review's A9: what a cell keeps of a tile's struct was a list
    /// of seven fields here and of eight in Tile Properties: a pasted
    /// tile lost its Replacement Texture (and took the old tile's), and a
    /// tile painted over another inherited the old one's row.
    #[test]
    fn a_tile_keeps_the_replacement_texture_of_the_struct_kept_for_it() {
        use mg_gff::{Struct, Value};
        let tile = |id: i32, replace: Option<u8>| {
            let mut t = Struct::new(1);
            t.set("Tile_ID", Value::Int(id));
            t.set("Tile_MainLight1", Value::Byte(3));
            if let Some(r) = replace {
                t.set("Tile_ReplaceTex", Value::Byte(r));
            }
            t
        };
        let mut root = Struct::new(u32::MAX);
        let tiles = vec![tile(0, Some(2)), tile(0, None), tile(5, Some(7)), tile(5, Some(9))];
        root.set("Tile_List", Value::List(tiles));
        let key = ResKey::parse("area", ResType::ARE).unwrap();
        let p = |tile: u32| Placement { tile, orientation: 0, height: 0 };
        // Cells (0, 0) and (1, 0) pasted from structs with row 4 and with
        // none; (0, 1) painted with another tile, (1, 1) turned (its own).
        let changes = [((0, 0), p(8)), ((1, 0), p(8)), ((0, 1), p(6)), ((1, 1), p(5))];
        let kept = [((0, 0), tile(8, Some(4))), ((1, 0), tile(8, None))];
        let edits = kept_edits(key, &root, 2, &changes, &kept);
        let replace: Vec<(usize, Option<Value>)> = edits
            .iter()
            .filter_map(|e| match e {
                mg_edit::Edit::SetField { path, label, value, .. }
                    if label == "Tile_ReplaceTex" =>
                {
                    let [mg_edit::Step::Item(_, i)] = path.0.as_slice() else { panic!("{path:?}") };
                    Some((*i, value.clone()))
                }
                _ => None,
            })
            .collect();
        // (The pasted one's row; the old tile's taken off where the new
        // one has none; nothing to take off cell (1, 0); the turned tile
        // keeps its own.)
        assert_eq!(replace, [(0, Some(Value::Byte(4))), (2, None)]);
        // The lights of the kept structs are written as before.
        let lights = edits.iter().filter(
            |e| matches!(e, mg_edit::Edit::SetField { label, .. } if label == "Tile_MainLight1"),
        );
        assert_eq!(lights.count(), 2);
        // A cell with the row and a struct kept without it: taken off.
        let edits = kept_edits(key, &root, 2, &changes[..1], &[((0, 0), tile(8, None))]);
        assert!(edits.iter().any(|e| matches!(e,
            mg_edit::Edit::SetField { label, value: None, .. } if label == "Tile_ReplaceTex")));
    }

    /// The quarters a crosser drag through `points` (metres) takes, as the
    /// view steps it.
    fn drag(points: &[(f32, f32)]) -> Vec<((u32, u32), usize)> {
        let at = |&(x, y): &(f32, f32)| Vec3::new(x, y, 0.0);
        let first = spot(at(&points[0]), 10, 10).unwrap();
        let mut path = vec![(first.cell, first.edge)];
        for w in points.windows(2) {
            let (from, to) = (at(&w[0]), at(&w[1]));
            let steps = ((to - from).length() * 4.0).ceil() as u32;
            for k in 1..=steps {
                pass(&mut path, spot(from.lerp(to, k as f32 / steps as f32), 10, 10).unwrap());
            }
        }
        path
    }

    #[test]
    fn a_crosser_drag_across_a_tile_need_not_keep_to_its_middle() {
        use mg_tiles::{EAST, NORTH, SOUTH, WEST};
        // South to north through tile (1, 1), 1.5 m and 2.2 m off its middle,
        // and wandering: no side quarter.
        for x in [16.5, 12.8] {
            assert_eq!(drag(&[(x, 10.5), (x, 19.5)]), [((1, 1), SOUTH), ((1, 1), NORTH)]);
        }
        assert_eq!(
            drag(&[(15.5, 10.5), (17.0, 13.0), (13.5, 16.0), (15.0, 19.5)]),
            [((1, 1), SOUTH), ((1, 1), NORTH)]
        );
        // West to east, the same.
        assert_eq!(drag(&[(10.5, 13.5), (19.5, 13.5)]), [((1, 1), WEST), ((1, 1), EAST)]);
        // A turn still turns: in from the south, out by the east edge.
        assert_eq!(
            drag(&[(15.0, 10.5), (15.0, 15.0), (19.5, 15.0)]),
            [((1, 1), SOUTH), ((1, 1), EAST)]
        );
        // The cursor shows the quarter the drag keeps, not a side one it
        // passes over.
        let path = [((1, 1), SOUTH)];
        let over_east = spot(Vec3::new(16.5, 15.0, 0.0), 10, 10).unwrap();
        assert_eq!(over_east.edge, EAST);
        assert_eq!(next_quarter(&path, over_east), ((1, 1), SOUTH));
        let near_east = spot(Vec3::new(19.0, 15.0, 0.0), 10, 10).unwrap();
        assert_eq!(next_quarter(&path, near_east), ((1, 1), EAST));
        assert_eq!(next_quarter(&[], over_east), ((1, 1), EAST), "before a drag");
        // Run back, a drag lets go of what it passed.
        assert_eq!(drag(&[(15.0, 10.5), (15.0, 19.5), (15.0, 10.5)]), [((1, 1), SOUTH)]);
        assert_eq!(
            drag(&[(15.0, 10.5), (15.0, 15.0), (29.5, 15.0), (21.0, 15.0)]),
            [((1, 1), SOUTH), ((1, 1), EAST), ((2, 1), WEST)]
        );
        assert_eq!(
            drag(&[(15.0, 10.5), (15.0, 15.0), (29.5, 15.0), (15.0, 15.0), (15.0, 10.5)]),
            [((1, 1), SOUTH)]
        );
        // And on into the next tile, by its west quarter.
        assert_eq!(
            drag(&[(15.0, 10.5), (15.0, 15.0), (29.5, 15.0)]),
            [((1, 1), SOUTH), ((1, 1), EAST), ((2, 1), WEST), ((2, 1), EAST)]
        );
    }
}
