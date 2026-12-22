//! Resize Area and Rotate Area, as Aurora does them (captured:
//! `aurora_terrain.rs`, `resize_and_rotate_match_aurora` and
//! `resize_keeps_and_takes_the_edges_objects_as_aurora`).
//!
//! - Resizing keeps the south-west corner: rows and columns come and go at
//!   the north and east. New tiles continue the terrain at the old edge
//!   (each new corner is the nearest old one, each new edge the nearest old
//!   edge across), chosen at random among the tiles that fit. Objects go
//!   with the tiles they stand on (on the line between two, the one north
//!   or east of it), and so do groups the new edge cuts: their remaining
//!   tiles become terrain tiles, and the doors on their hooks go.
//! - Resizing at other edges ([`resize_at`]) turns the tiles to resize
//!   them at the north and east and turns them back; the objects are not
//!   turned, but move by the rows and columns that come or go at the south
//!   and west.
//! - Rotating turns every tile and object about the area, a quarter turn
//!   counter-clockwise at a time: tile (x, y) of an area `h` tiles high
//!   goes to (h − 1 − y, x), turned once more; points turn about the
//!   origin and move east by the new width; facings turn with them.

use std::f32::consts::{FRAC_PI_2, PI};

use mg_edit::{Edit, GffPath};
use mg_gff::{Struct, Value};
use mg_resman::ResKey;
use mg_set::Tileset;
use mg_tiles::paint::Grid;
use mg_tiles::{Lattice, TileIndex};

use crate::{ObjectKind, TILE_SIZE};

/// What resizing does: the edits, how many objects it deleted, and how
/// far what stays moved east and north (by the rows and columns that came
/// or went at the south and west).
#[derive(Debug, Clone, PartialEq)]
pub struct Reshaped {
    pub edits: Vec<Edit>,
    pub deleted: usize,
    pub moved: [f32; 2],
}

/// The placed groups in a grid: the group and the cells of its tiles, by
/// the painting grid's own rule for which group stands in a cell
/// ([`Grid::groups`], `TileIndex::group_at`: from any of its tiles, turned
/// and raised as one).
pub fn groups_in(index: &TileIndex, grid: &Grid) -> Vec<(usize, Vec<(u32, u32)>)> {
    grid.groups(index)
}

/// Where an object stands (its position fields).
fn position(kind: ObjectKind, s: &Struct) -> (f32, f32) {
    let [x, y, _] = mg_module::placement::position_fields(kind);
    (s.float(x).unwrap_or(0.0), s.float(y).unwrap_or(0.0))
}

/// Resizing the area (its ARE `are`, GIT `git`) to `width` by `height`
/// tiles at its north and east edges, as Aurora does; `lights` gives each
/// new tile's lights. `None` when the size is outside Aurora's 2 to 32,
/// the area's tiles are not the tileset's, or it has none (a width or
/// height of 0).
#[allow(clippy::too_many_arguments)]
pub fn resize(
    are_key: ResKey,
    git_key: ResKey,
    are: &Struct,
    git: &Struct,
    set: &Tileset,
    index: &TileIndex,
    width: u32,
    height: u32,
    rng: &mut fastrand::Rng,
    lights: &mut dyn FnMut() -> [u8; 3],
) -> Option<Reshaped> {
    resize_at(are_key, git_key, are, git, set, index, width, height, 0, rng, lights)
}

/// How far past the area's edge an object may stand and still be in it.
const ON_EDGE: f32 = 1e-3;

/// [`resize`] at other edges than the north and east ones too: `turns`
/// says which two the rows and columns come and go at (0 north and east,
/// 1 east and south, 2 south and west, 3 west and north). The tiles are
/// turned that many quarters, resized and turned back, so what stays
/// keeps its place against the two edges that stay.
///
/// The objects are not turned: each moves as it is, by the rows and
/// columns that come or go at the south and west. (Turned, those on the
/// west or south edge stood on the east or north one, where "outside"
/// began, and went: a door in the west wall of an interior grown at the
/// south, a builder's report.) An object goes with the tile it stands
/// on, as in Aurora: on the line between two tiles, the one north or east
/// of it; on the area's own edge, the tile inside. So growing keeps
/// everything, and shrinking takes what stood on the tiles cut away, those
/// on the new edge too (captured: `aurora_terrain.rs`,
/// `resize_keeps_and_takes_the_edges_objects_as_aurora`). Objects outside
/// the area go too.
#[allow(clippy::too_many_arguments)]
pub fn resize_at(
    are_key: ResKey,
    git_key: ResKey,
    are: &Struct,
    git: &Struct,
    set: &Tileset,
    index: &TileIndex,
    width: u32,
    height: u32,
    turns: u8,
    rng: &mut fastrand::Rng,
    lights: &mut dyn FnMut() -> [u8; 3],
) -> Option<Reshaped> {
    let turns = turns % 4;
    // Only the tiles need turning. Keep the same shifts to compare door
    // positions to the cut groups' hooks without cloning and turning a GIT.
    let mut source = std::borrow::Cow::Borrowed(are);
    let shifts: Vec<_> = (0..turns).map(|_| rotate_tiles(source.to_mut())).collect();
    let (w, h) = if turns % 2 == 1 { (height, width) } else { (width, height) };
    let (mut resized, hooks) = resize_tiles(&source, set, index, w, h, rng, lights)?;
    for _ in 0..(4 - turns) % 4 {
        rotate_tiles(&mut resized);
    }
    let mut edits = tile_fields(are_key, resized);
    let [dx, dy] = moved_by(are, width, height, turns);
    let mut deleted = 0;
    for kind in ObjectKind::ALL {
        let Some(objects) = git.list(kind.list()) else { continue };
        let mut kept = Vec::with_capacity(objects.len());
        let mut removed = Vec::new();
        for (i, s) in objects.iter().enumerate() {
            let pos = position(kind, s);
            let on_cut = kind == ObjectKind::Door && !hooks.is_empty() && {
                let (x, y) = shifts.iter().fold(pos, |(x, y), shift| (shift - y, x));
                hooks.iter().any(|&(hx, hy)| (hx - x).abs() < 0.05 && (hy - y).abs() < 0.05)
            };
            if !on_cut && point_after(are, width, height, turns, pos).is_some() {
                kept.push(s);
            } else {
                removed.push(i);
            }
        }
        let gone = objects.len() - kept.len();
        if gone > 0 || dx != 0.0 || dy != 0.0 {
            // Remove by the original indices before moving the survivors.
            // Their new coordinates no longer identify their GIC rows.
            edits.extend(
                removed
                    .into_iter()
                    .rev()
                    .map(|i| Edit::remove_item(git_key, GffPath::root(), kind.list(), i)),
            );
            deleted += gone;
            let kept = kept.into_iter().map(|s| moved(kind, s, dx, dy)).collect();
            edits.push(set_field(git_key, kind.list(), Value::List(kept)));
        }
    }
    Some(Reshaped { edits, deleted, moved: [dx, dy] })
}

/// The resized tiles and the door hooks of groups cut by the new edge.
fn resize_tiles(
    are: &Struct,
    set: &Tileset,
    index: &TileIndex,
    width: u32,
    height: u32,
    rng: &mut fastrand::Rng,
    lights: &mut dyn FnMut() -> [u8; 3],
) -> Option<(Struct, Vec<(f32, f32)>)> {
    if !(2..=32).contains(&width) || !(2..=32).contains(&height) {
        return None;
    }
    let old = crate::terrain::grid(are, index)?;
    let (ow, oh) = (old.lattice.width(), old.lattice.height());
    // (An area of no tiles has no edge to continue.)
    if ow == 0 || oh == 0 {
        return None;
    }
    // The terrain, continued past the old edges.
    let fill = old.lattice.corner(0, 0);
    let mut lattice = Lattice::new(width, height, fill);
    for y in 0..=height {
        for x in 0..=width {
            lattice.set_corner(x, y, old.lattice.corner(x.min(ow), y.min(oh)));
        }
    }
    // Edges along x (row `ey`, from column `ex`) and along y (column `ex`,
    // from row `ey`) of the old lattice.
    let x_edge = |ex: u32, ey: u32| {
        if ey < oh {
            old.lattice.cell(ex, ey).edges[mg_tiles::SOUTH]
        } else {
            old.lattice.cell(ex, oh - 1).edges[mg_tiles::NORTH]
        }
    };
    let y_edge = |ex: u32, ey: u32| {
        if ex < ow {
            old.lattice.cell(ex, ey).edges[mg_tiles::WEST]
        } else {
            old.lattice.cell(ow - 1, ey).edges[mg_tiles::EAST]
        }
    };
    for y in 0..height {
        for x in 0..width {
            let (cx, cy) = (x.min(ow - 1), y.min(oh - 1));
            lattice.set_edge(x, y, mg_tiles::SOUTH, x_edge(cx, y.min(oh)));
            lattice.set_edge(x, y, mg_tiles::NORTH, x_edge(cx, (y + 1).min(oh)));
            lattice.set_edge(x, y, mg_tiles::WEST, y_edge(x.min(ow), cy));
            lattice.set_edge(x, y, mg_tiles::EAST, y_edge((x + 1).min(ow), cy));
        }
    }
    // Groups the new edge cuts.
    let cut: Vec<(u32, u32)> = groups_in(index, &old)
        .into_iter()
        .filter(|(_, cells)| cells.iter().any(|&(x, y)| x >= width || y >= height))
        .flat_map(|(_, cells)| cells)
        .filter(|&(x, y)| x < width && y < height)
        .collect();
    let old_list = are.list("Tile_List").unwrap_or(&[]);
    let mut list = Vec::with_capacity((width * height) as usize);
    let default = index.terrain(&set.general.default);
    for y in 0..height {
        for x in 0..width {
            let kept = x < ow && y < oh && !cut.contains(&(x, y));
            if kept && let Some(s) = old_list.get((y * ow + x) as usize) {
                list.push(s.clone());
                continue;
            }
            let fits = index.fits(&lattice.cell(x, y));
            let p = match fits.len() {
                0 => {
                    // Nothing continues the edge here: the Default terrain.
                    let d = default.map(|t| mg_tiles::Corner { terrain: t, height: 0 });
                    let plain = d.map(|c| mg_tiles::Cell { corners: [c; 4], edges: [None; 4] });
                    *plain.and_then(|c| index.fits(&c).first().copied()).as_ref()?
                }
                n => fits[rng.usize(..n)],
            };
            let [main1, main2, source] = lights();
            list.push(crate::terrain::tile_struct(set, p, [main1, main2, source, source]));
        }
    }
    let mut resized = Struct::new(0);
    resized.set("Width", Value::Int(width as i32));
    resized.set("Height", Value::Int(height as i32));
    resized.set("Tile_List", Value::List(list));
    let hooks: Vec<(f32, f32)> = cut
        .iter()
        .flat_map(|&(x, y)| crate::terrain::typed_hooks(set, (x, y), old.tile(x, y), 0.0))
        .map(|(_, at, _)| (at.x, at.y))
        .collect();
    Some((resized, hooks))
}

fn tile_fields(key: ResKey, mut are: Struct) -> Vec<Edit> {
    ["Width", "Height", "Tile_List"]
        .into_iter()
        .filter_map(|label| Some(set_field(key, label, are.remove(label)?)))
        .collect()
}

/// How far what stays moves east and north when [`resize_at`] resizes
/// the area of `are` to `width` by `height` at the edges `turns` names:
/// by the rows and columns that come (or go) at the south and west.
fn moved_by(are: &Struct, width: u32, height: u32, turns: u8) -> [f32; 2] {
    let west =
        if turns % 4 >= 2 { i64::from(width) - are.integer("Width").unwrap_or(0) } else { 0 };
    let south = if matches!(turns % 4, 1 | 2) {
        i64::from(height) - are.integer("Height").unwrap_or(0)
    } else {
        0
    };
    [west as f32 * TILE_SIZE, south as f32 * TILE_SIZE]
}

/// Where point `(x, y)` of the area of `are` is once [`resize_at`] has
/// resized it to `width` by `height` at the edges `turns` names; `None`
/// where it goes: the tile it stands on is cut away (on the line between
/// two tiles, the one north or east of it; on the area's edge, the tile
/// inside), or it is outside the area.
pub fn point_after(
    are: &Struct,
    width: u32,
    height: u32,
    turns: u8,
    (x, y): (f32, f32),
) -> Option<(f32, f32)> {
    let (ow, oh) = (are.integer("Width").unwrap_or(0), are.integer("Height").unwrap_or(0));
    let (nw, nh) = (i64::from(width), i64::from(height));
    let [dx, dy] = moved_by(are, width, height, turns);
    let (west, south) = ((dx / TILE_SIZE) as i64, (dy / TILE_SIZE) as i64);
    // The column or row it stands in, of `n`.
    let cell = |v: f32, n: i64| ((v / TILE_SIZE).floor() as i64).clamp(0, (n - 1).max(0));
    let (cx, cy) = (cell(x, ow) + west, cell(y, oh) + south);
    let (nx, ny) = (x + dx, y + dy);
    let (wm, hm) = (nw as f32 * TILE_SIZE + ON_EDGE, nh as f32 * TILE_SIZE + ON_EDGE);
    let cut_away = cx < 0 || cy < 0 || cx >= nw || cy >= nh;
    let outside = nx < -ON_EDGE || ny < -ON_EDGE || nx > wm || ny > hm;
    (!(cut_away || outside)).then_some((nx, ny))
}

/// Object `s` of `kind` moved `dx` east and `dy` north: its position and
/// an encounter's spawn points (a trigger's and an encounter's outline is
/// its own, about its position). An axis it does not move along is left
/// as it was.
fn moved(kind: ObjectKind, s: &Struct, dx: f32, dy: f32) -> Struct {
    let mut s = s.clone();
    let shift = |s: &mut Struct, l: &str, d: f32| {
        if d != 0.0 {
            s.set(l, Value::Float(s.float(l).unwrap_or(0.0) + d));
        }
    };
    let [xl, yl, _] = mg_module::placement::position_fields(kind);
    shift(&mut s, xl, dx);
    shift(&mut s, yl, dy);
    for p in s.list_mut("SpawnPointList").into_iter().flatten() {
        shift(p, "X", dx);
        shift(p, "Y", dy);
    }
    s
}

fn set_field(key: ResKey, label: &str, value: Value) -> Edit {
    Edit::SetField { key, path: GffPath::root(), label: label.into(), value: Some(value) }
}

/// An angle turned a quarter counter-clockwise, in [−π, π) (Aurora turns a
/// door facing west to −π).
fn turned(a: f32) -> f32 {
    let mut b = a + FRAC_PI_2;
    if b >= PI - 1e-5 {
        b -= 2.0 * PI;
    }
    b
}

/// Rotating the area `quarter_turns` quarter turns counter-clockwise.
pub fn rotate(
    are_key: ResKey,
    git_key: ResKey,
    are: &Struct,
    git: &Struct,
    quarter_turns: u8,
) -> Vec<Edit> {
    let mut are = are.clone();
    let original = git;
    let mut git = git.clone();
    for _ in 0..quarter_turns % 4 {
        rotate_once(&mut are, &mut git);
    }
    let mut edits = tile_fields(are_key, are);
    for kind in ObjectKind::ALL {
        // A turn may exchange two otherwise identical objects' positions.
        // Change their fields at the original indices, never reorder them.
        let list = kind.list();
        let old = original.list(list).unwrap_or_default();
        for (i, item) in git.list(list).unwrap_or_default().iter().enumerate() {
            let [x, y, _] = mg_module::placement::position_fields(kind);
            for label in
                [x, y, "Bearing", "XOrientation", "YOrientation", "Geometry", "SpawnPointList"]
            {
                if let Some(value) = item.get(label)
                    && old[i].get(label) != Some(value)
                {
                    edits.push(Edit::SetField {
                        key: git_key,
                        path: GffPath::root().item(list, i),
                        label: label.into(),
                        value: Some(value.clone()),
                    });
                }
            }
        }
    }
    edits
}

/// Turn only the tile list and return the distance to shift rotated points.
fn rotate_tiles(are: &mut Struct) -> f32 {
    let w = are.integer("Width").unwrap_or(0).max(0) as u32;
    let h = are.integer("Height").unwrap_or(0).max(0) as u32;
    let old = are.list("Tile_List").unwrap_or(&[]);
    // Work backwards from the destination. A short list keeps any slot
    // whose source is missing. Never walk a corrupt header's entire grid.
    let list = old
        .iter()
        .enumerate()
        .map(|(i, current)| {
            let (w, h, i) = (u64::from(w), u64::from(h), i as u64);
            if i >= w * h {
                return current.clone();
            }
            let source = (h - 1 - i % h) * w + i / h;
            let Some(tile) = usize::try_from(source).ok().and_then(|i| old.get(i)) else {
                return current.clone();
            };
            let mut tile = tile.clone();
            let o = tile.integer("Tile_Orientation").unwrap_or(0) & 3;
            tile.set("Tile_Orientation", Value::Int(((o + 1) & 3) as i32));
            tile
        })
        .collect();
    are.set("Width", Value::Int(h as i32));
    are.set("Height", Value::Int(w as i32));
    are.set("Tile_List", Value::List(list));
    h as f32 * TILE_SIZE
}

fn rotate_once(are: &mut Struct, git: &mut Struct) {
    // Points turn about the origin and move east by the new width.
    let shift = rotate_tiles(are);
    let point = |x: f32, y: f32| (shift - y, x);
    let float = |s: &Struct, l: &str| s.float(l).unwrap_or(0.0);
    for kind in ObjectKind::ALL {
        let Some(objects) = git.list_mut(kind.list()) else { continue };
        for s in objects {
            let [xl, yl, _] = mg_module::placement::position_fields(kind);
            let (x, y) = point(float(s, xl), float(s, yl));
            s.set(xl, Value::Float(x));
            s.set(yl, Value::Float(y));
            if s.contains("Bearing") {
                s.set("Bearing", Value::Float(turned(float(s, "Bearing"))));
            }
            if s.contains("XOrientation") && s.contains("YOrientation") {
                let (ox, oy) = (float(s, "XOrientation"), float(s, "YOrientation"));
                s.set("XOrientation", Value::Float(-oy));
                s.set("YOrientation", Value::Float(ox));
            }
            // A trigger's points are `PointX`/`PointY`, an encounter's `X`/`Y`.
            if let Some([pxl, pyl, _]) = mg_module::placement::point_fields(kind)
                && let Some(points) = s.list_mut("Geometry")
            {
                for p in points {
                    let (px, py) = (float(p, pxl), float(p, pyl));
                    p.set(pxl, Value::Float(-py));
                    p.set(pyl, Value::Float(px));
                }
            }
            if let Some(spawns) = s.list_mut("SpawnPointList") {
                for p in spawns {
                    let (x, y) = point(float(p, "X"), float(p, "Y"));
                    p.set("X", Value::Float(x));
                    p.set("Y", Value::Float(y));
                    if p.contains("Orientation") {
                        p.set("Orientation", Value::Float(turned(float(p, "Orientation"))));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One terrain; tile 0 is open ground, tiles 1 to 3 a group of 2 by 2
    /// whose first slot (the south-west one) is empty.
    const SET: &str = "[GENERAL]\nName=TST01\nInterior=0\nTransition=5\nDisplayName=-1\n\
Border=A\nDefault=A\nFloor=A\n[TERRAIN TYPES]\nCount=1\n[TERRAIN0]\nName=A\n\
[CROSSER TYPES]\nCount=0\n[PRIMARY RULES]\nCount=0\n[SECONDARY RULES]\nCount=0\n\
[TILES]\nCount=4\n\
[TILE0]\nModel=t0\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE1]\nModel=t1\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE2]\nModel=t2\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE3]\nModel=t3\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[GROUPS]\nCount=1\n[GROUP0]\nName=L\nRows=2\nColumns=2\nTile0=-1\nTile1=1\nTile2=2\nTile3=3\n";

    /// An area `width` by `height` of the tiles `tile` gives each cell.
    fn area(width: u32, height: u32, tile: impl Fn(u32, u32) -> i32) -> Struct {
        let mut are = Struct::new(0);
        are.set("Width", Value::Int(width as i32));
        are.set("Height", Value::Int(height as i32));
        let cells = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let tiles = cells.map(|(x, y)| {
            let mut t = Struct::new(1);
            t.set("Tile_ID", Value::Int(tile(x, y)));
            t.set("Tile_Orientation", Value::Int(0));
            t.set("Tile_Height", Value::Int(0));
            t
        });
        are.set("Tile_List", Value::List(tiles.collect()));
        are
    }

    fn resized(are: &Struct, width: u32, height: u32) -> Option<Reshaped> {
        let set = Tileset::parse(SET.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let key = |t| ResKey::parse("a", t).unwrap();
        let (are_key, git_key) = (key(mg_core::ResType::ARE), key(mg_core::ResType::GIT));
        let mut rng = fastrand::Rng::with_seed(1);
        let git = Struct::new(0);
        let lights = &mut || [0; 3];
        resize(are_key, git_key, are, &git, &set, &index, width, height, &mut rng, lights)
    }

    /// A group whose first slot is empty is a group all the same: one the
    /// new edge cuts leaves terrain tiles, not a part of itself (the copy
    /// of "which group stands here" this file had looked for a group's
    /// first tile alone).
    #[test]
    fn a_group_with_an_empty_first_slot_is_cut_whole() {
        // The group's tiles at (3, 1), (2, 2) and (3, 2) of a 4 by 4 area.
        let group = |x, y| match (x, y) {
            (3, 1) => 1,
            (2, 2) => 2,
            (3, 2) => 3,
            _ => 0,
        };
        let are = area(4, 4, group);
        let set = Tileset::parse(SET.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let grid = crate::terrain::grid(&are, &index).unwrap();
        assert_eq!(groups_in(&index, &grid), [(0, vec![(3, 1), (2, 2), (3, 2)])]);
        // Three wide: the column with two of its tiles goes, and the one
        // that stays, at (2, 2), is open ground.
        let r = resized(&are, 3, 4).unwrap();
        let Some(Edit::SetField { value: Some(Value::List(tiles)), .. }) = r
            .edits
            .iter()
            .find(|e| matches!(e, Edit::SetField { label, .. } if label == "Tile_List"))
        else {
            panic!("no tile list: {:?}", r.edits)
        };
        let ids: Vec<_> = tiles.iter().map(|t| t.integer("Tile_ID").unwrap()).collect();
        assert_eq!(ids, [0; 12]);
        // Left whole, it stays.
        let r = resized(&are, 5, 4).unwrap();
        let Some(Edit::SetField { value: Some(Value::List(tiles)), .. }) = r.edits.get(2) else {
            panic!("no tile list: {:?}", r.edits)
        };
        assert_eq!(tiles[2 * 5 + 2].integer("Tile_ID"), Some(2));
    }

    /// A cut group's tiles take the doors on their typed hooks with them;
    /// a door placed freely on one of those tiles, off its hooks, stays.
    #[test]
    fn a_cut_group_takes_its_hooks_doors_and_leaves_free_ones() {
        // The group's tile at (2, 2) has a typed hook 3 m north of its
        // middle: at (25, 28).
        let text = SET.replace(
            "[TILE2]\nModel=t2\n",
            "[TILE2]\nModel=t2\nDoors=1\n[TILE2DOOR0]\nType=1\nX=0\nY=3\nZ=0\n\
             Orientation=0\n",
        );
        let set = Tileset::parse(text.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let group = |x, y| match (x, y) {
            (3, 1) => 1,
            (2, 2) => 2,
            (3, 2) => 3,
            _ => 0,
        };
        let are = area(4, 4, group);
        let door = |x: f32, y: f32| {
            let mut d = Struct::new(8);
            d.set("X", Value::Float(x));
            d.set("Y", Value::Float(y));
            d
        };
        let mut git = Struct::new(0);
        git.set("Door List", Value::List(vec![door(25.0, 28.0), door(22.0, 22.0)]));
        let key = |t| ResKey::parse("a", t).unwrap();
        let (are_key, git_key) = (key(mg_core::ResType::ARE), key(mg_core::ResType::GIT));
        let mut rng = fastrand::Rng::with_seed(1);
        let lights = &mut || [0; 3];
        let r = resize(are_key, git_key, &are, &git, &set, &index, 3, 4, &mut rng, lights).unwrap();
        let Some(Edit::SetField { value: Some(Value::List(doors)), .. }) = r
            .edits
            .iter()
            .find(|e| matches!(e, Edit::SetField { label, .. } if label == "Door List"))
        else {
            panic!("no door list: {:?}", r.edits)
        };
        let left: Vec<_> = doors.iter().map(|d| (d.float("X"), d.float("Y"))).collect();
        assert_eq!(left, [(Some(22.0), Some(22.0))], "the free door stays");
        assert_eq!(r.deleted, 1);
    }

    /// An ARE a tool wrote with no tiles has nothing to continue: no
    /// resize, and no panic (`0 - 1` in the old edge's place).
    #[test]
    fn an_area_of_no_tiles_is_not_resized() {
        assert_eq!(resized(&area(0, 0, |_, _| 0), 4, 4), None);
        assert_eq!(resized(&area(0, 3, |_, _| 0), 4, 4), None);
        assert_eq!(resized(&area(3, 0, |_, _| 0), 4, 4), None);
    }

    #[test]
    fn rotation_is_bounded_by_the_tiles_present() {
        let mut a = area(2, 1, |x, _| x as i32);
        let mut g = Struct::new(0);
        a.list_mut("Tile_List").unwrap()[0].set("Tile_Orientation", Value::Int64(i64::MAX));
        rotate_once(&mut a, &mut g);
        assert_eq!(a.list("Tile_List").unwrap()[0].integer("Tile_Orientation"), Some(0));
        a.set("Width", Value::Int(2));
        a.set("Height", Value::Dword(u32::MAX));
        let before = a.list("Tile_List").unwrap().to_vec();
        rotate_once(&mut a, &mut g);
        assert_eq!(a.list("Tile_List").unwrap(), before);
    }

    #[test]
    fn rotating_four_times_is_the_identity() {
        let mut are = Struct::new(0);
        are.set("Width", Value::Int(3));
        are.set("Height", Value::Int(2));
        let tiles: Vec<Struct> = (0..6)
            .map(|i| {
                let mut t = Struct::new(1);
                t.set("Tile_ID", Value::Int(i));
                t.set("Tile_Orientation", Value::Int(0));
                t
            })
            .collect();
        are.set("Tile_List", Value::List(tiles));
        let mut git = Struct::new(0);
        let mut door = Struct::new(8);
        door.set("X", Value::Float(25.0));
        door.set("Y", Value::Float(5.0));
        door.set("Bearing", Value::Float(0.0));
        git.set("Door List", Value::List(vec![door]));
        // An encounter 10 by 4, lying west to east: its points are `X`/`Y`.
        let mut encounter = Struct::new(7);
        encounter.set("XPosition", Value::Float(10.0));
        encounter.set("YPosition", Value::Float(5.0));
        let outline = [(0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (0.0, 4.0)].map(|(x, y)| {
            let mut p = Struct::new(1);
            p.set("X", Value::Float(x));
            p.set("Y", Value::Float(y));
            p.set("Z", Value::Float(0.0));
            p
        });
        encounter.set("Geometry", Value::List(outline.to_vec()));
        git.set("Encounter List", Value::List(vec![encounter]));
        let (mut a, mut g) = (are.clone(), git.clone());
        rotate_once(&mut a, &mut g);
        // The encounter's outline turns with it, in its own fields.
        let e = &g.list("Encounter List").unwrap()[0];
        let points = e.list("Geometry").unwrap();
        assert!(points.iter().all(|p| !p.contains("PointX") && !p.contains("PointY")));
        assert_eq!((points[1].float("X"), points[1].float("Y")), (Some(0.0), Some(10.0)));
        assert_eq!((points[2].float("X"), points[2].float("Y")), (Some(-4.0), Some(10.0)));
        // 3 by 2 becomes 2 by 3; tile 0 at (0, 0) goes to (1, 0), turned.
        assert_eq!((a.integer("Width"), a.integer("Height")), (Some(2), Some(3)));
        let t = &a.list("Tile_List").unwrap()[1];
        assert_eq!((t.integer("Tile_ID"), t.integer("Tile_Orientation")), (Some(0), Some(1)));
        let d = &g.list("Door List").unwrap()[0];
        assert_eq!((d.float("X"), d.float("Y")), (Some(15.0), Some(25.0)));
        assert!((d.float("Bearing").unwrap() - FRAC_PI_2).abs() < 1e-6);
        for _ in 0..3 {
            rotate_once(&mut a, &mut g);
        }
        assert_eq!(a.list("Tile_List"), are.list("Tile_List"));
        let d = &g.list("Door List").unwrap()[0];
        assert!(
            (d.float("X").unwrap() - 25.0).abs() < 1e-4
                && (d.float("Y").unwrap() - 5.0).abs() < 1e-4
        );
        let e = &g.list("Encounter List").unwrap()[0];
        for (now, was) in e.list("Geometry").unwrap().iter().zip(&outline) {
            assert!(!now.contains("PointX"), "no field is added to a point");
            for l in ["X", "Y"] {
                assert!((now.float(l).unwrap() - was.float(l).unwrap()).abs() < 1e-4);
            }
        }
    }

    /// Shrunk, the area takes what stood on the tiles cut away, the
    /// objects on the new edge too (on the line between two tiles, an
    /// object stands on the one north or east of it), and keeps those on
    /// the edges that stay, as Aurora does (the points of its capture,
    /// `resize_keeps_and_takes_the_edges_objects_as_aurora`). At the south
    /// and west, the same, mirrored: an object on the new edge was on a
    /// tile that stays.
    #[test]
    fn shrinking_takes_what_stood_on_the_tiles_cut_away() {
        let set = Tileset::parse(SET.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let key = |t| ResKey::parse("a", t).unwrap();
        let (are_key, git_key) = (key(mg_core::ResType::ARE), key(mg_core::ResType::GIT));
        let are = area(4, 4, |_, _| 0);
        let shrunk = |at: &[(f32, f32)], turns: u8| {
            let git = every_kind_at(at);
            let mut rng = fastrand::Rng::with_seed(1);
            let r = resize_at(
                are_key,
                git_key,
                &are,
                &git,
                &set,
                &index,
                3,
                3,
                turns,
                &mut rng,
                &mut || [0; 3],
            )
            .unwrap();
            let (_, g) = applied(&are, &git, &r.edits);
            let left: Vec<_> = ObjectKind::ALL
                .into_iter()
                .map(|kind| {
                    let left: Vec<_> =
                        g.list(kind.list()).unwrap().iter().map(|s| position(kind, s)).collect();
                    (kind, left)
                })
                .collect();
            (left, r.deleted)
        };
        let kept = [(0.0, 0.0), (0.0, 15.0), (15.0, 0.0), (29.9, 25.0)];
        let gone = [(30.0, 25.0), (25.0, 30.0), (30.1, 25.0), (40.0, 15.0), (40.0, 40.0)];
        let (left, deleted) = shrunk(&[&kept[..], &gone[..]].concat(), 0);
        for (kind, left) in left {
            assert_eq!(left, kept, "{kind:?} at the north and east");
        }
        assert_eq!(deleted, 5 * 9);
        // At the south and west, column 0 and row 0 go: what stood on the
        // line at x = 10 or y = 10 was on column 1 or row 1, and stays, on
        // the new edge.
        let kept = [(10.0, 25.0), (25.0, 10.0), (40.0, 40.0), (10.1, 10.0)];
        let gone = [(9.9, 25.0), (0.0, 15.0), (15.0, 0.0), (25.0, 9.99)];
        let (left, deleted) = shrunk(&[&kept[..], &gone[..]].concat(), 2);
        let moved: Vec<_> = kept.iter().map(|&(x, y)| (x - 10.0, y - 10.0)).collect();
        for (kind, left) in left {
            assert_eq!(left, moved, "{kind:?} at the south and west");
        }
        assert_eq!(deleted, 4 * 9);
    }

    /// The ARE and GIT `edits` make of `are` and `git`.
    fn applied(are: &Struct, git: &Struct, edits: &[Edit]) -> (Struct, Struct) {
        let (mut a, mut g) = (are.clone(), git.clone());
        for e in edits {
            if let Edit::RemoveItem { list, index, .. } = e {
                g.list_mut(list).unwrap().remove(*index);
                continue;
            }
            let Edit::SetField { key, label, value: Some(v), .. } = e else { panic!("{e:?}") };
            let of = if key.restype == mg_core::ResType::ARE { &mut a } else { &mut g };
            of.set(label, v.clone());
        }
        (a, g)
    }

    /// One object of every kind at each point of `at`: facings, outlines
    /// and spawn points with odd values, which a resize must keep as they
    /// are.
    fn every_kind_at(at: &[(f32, f32)]) -> Struct {
        let mut git = Struct::new(0);
        for kind in ObjectKind::ALL {
            let [xl, yl, zl] = mg_module::placement::position_fields(kind);
            let objects = at.iter().map(|&(x, y)| {
                let mut s = Struct::new(kind.struct_id());
                s.set(xl, Value::Float(x));
                s.set(yl, Value::Float(y));
                s.set(zl, Value::Float(0.25));
                if kind.has_bearing() {
                    s.set("Bearing", Value::Float(3.1));
                } else if mg_module::placement::faces(kind) {
                    s.set("XOrientation", Value::Float(0.6));
                    s.set("YOrientation", Value::Float(-0.8));
                }
                if let Some([px, py, _]) = mg_module::placement::point_fields(kind) {
                    let point = |u: f32, v: f32| {
                        let mut p = Struct::new(0);
                        p.set(px, Value::Float(u));
                        p.set(py, Value::Float(v));
                        p
                    };
                    let outline = vec![point(0.0, 0.0), point(1.7, 0.3), point(0.9, -2.3)];
                    s.set("Geometry", Value::List(outline));
                }
                if kind == ObjectKind::Encounter {
                    let mut p = Struct::new(0);
                    p.set("X", Value::Float(x + 0.5));
                    p.set("Y", Value::Float(y - 0.5));
                    p.set("Orientation", Value::Float(1.3));
                    s.set("SpawnPointList", Value::List(vec![p]));
                }
                s
            });
            git.set(kind.list(), Value::List(objects.collect()));
        }
        git
    }

    /// A builder's report: growing an area at any two edges keeps every object
    /// of every kind, those on the area's edges and corners too, where it
    /// stood against its tiles: it moves only by the rows and columns that
    /// came at the south and west, and its facing and outline stay as
    /// they were. (A door on the west wall of an interior went when the
    /// area grew at the south: the area was turned to grow at the north
    /// and east, which put the door on the east edge, where "outside"
    /// began.) Every tile stays where it was against them too.
    #[test]
    fn growing_at_any_edges_keeps_every_object_and_tile_in_place() {
        let set = Tileset::parse(SET.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let key = |t| ResKey::parse("a", t).unwrap();
        let (are_key, git_key) = (key(mg_core::ResType::ARE), key(mg_core::ResType::GIT));
        let mut are = area(3, 3, |_, _| 0);
        for (i, t) in are.list_mut("Tile_List").unwrap().iter_mut().enumerate() {
            t.set("Tile_Orientation", Value::Int((i % 4) as i32));
            t.set("Tile_MainLight1", Value::Int(i as i32));
        }
        let at = [
            (0.0, 12.25),
            (30.0, 17.75),
            (13.5, 0.0),
            (16.5, 30.0),
            (0.0, 0.0),
            (30.0, 0.0),
            (0.0, 30.0),
            (30.0, 30.0),
            (23.456_789, 7.123_457),
        ];
        let git = every_kind_at(&at);
        let mut failures = Vec::new();
        for turns in 0..4u8 {
            for (dc, dr) in [(1, 0), (0, 1), (2, 3)] {
                let what = format!("edges {turns}, {dc} columns and {dr} rows more");
                let mut rng = fastrand::Rng::with_seed(1);
                let r = resize_at(
                    are_key,
                    git_key,
                    &are,
                    &git,
                    &set,
                    &index,
                    3 + dc,
                    3 + dr,
                    turns,
                    &mut rng,
                    &mut || [0; 3],
                )
                .unwrap();
                if r.deleted != 0 {
                    failures.push(format!("{what}: {} deleted", r.deleted));
                }
                let (a, g) = applied(&are, &git, &r.edits);
                // Columns come at the west for edges 2 and 3, rows at the
                // south for edges 1 and 2.
                let west = if matches!(turns, 2 | 3) { dc } else { 0 };
                let south = if matches!(turns, 1 | 2) { dr } else { 0 };
                let (dx, dy) = (west as f32 * TILE_SIZE, south as f32 * TILE_SIZE);
                if r.moved != [dx, dy] {
                    failures.push(format!("{what}: moved {:?}", r.moved));
                }
                let tiles = a.list("Tile_List").unwrap();
                for (i, was) in are.list("Tile_List").unwrap().iter().enumerate() {
                    let (x, y) = (i as u32 % 3 + west, i as u32 / 3 + south);
                    if tiles.get((y * (3 + dc) + x) as usize) != Some(was) {
                        failures.push(format!("{what}: tile {i} is not at ({x}, {y})"));
                    }
                }
                for kind in ObjectKind::ALL {
                    let [xl, yl, _] = mg_module::placement::position_fields(kind);
                    let now = g.list(kind.list()).unwrap();
                    let was = git.list(kind.list()).unwrap();
                    if now.len() != was.len() {
                        failures.push(format!("{what}: {kind:?} {} of {}", now.len(), was.len()));
                        continue;
                    }
                    for (n, w) in now.iter().zip(was) {
                        let mut moved = w.clone();
                        moved.set(xl, Value::Float(w.float(xl).unwrap() + dx));
                        moved.set(yl, Value::Float(w.float(yl).unwrap() + dy));
                        if let Some(spawns) = moved.list_mut("SpawnPointList") {
                            for p in spawns {
                                p.set("X", Value::Float(p.float("X").unwrap() + dx));
                                p.set("Y", Value::Float(p.float("Y").unwrap() + dy));
                            }
                        }
                        if *n != moved {
                            failures.push(format!("{what}: {kind:?} {n:?}, not {moved:?}"));
                        }
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
    #[test]
    fn turning_twins_and_cutting_the_west_column_keep_sound_rows() {
        use mg_core::ResType;
        use mg_edit::{Command, Workspace};
        use mg_gff::Gff;
        let key = |t| ResKey::parse("twins", t).unwrap();
        let (are, git, gic) = (key(ResType::ARE), key(ResType::GIT), key(ResType::GIC));
        let mut m = mg_module::Module::new();
        let mut a = Gff::new(*b"ARE ");
        a.root = area(4, 4, |_, _| 0);
        let mut g = Gff::new(*b"GIT ");
        let mut c = Gff::new(*b"GIC ");
        let list = ObjectKind::Sound.list();
        let twin = |v| {
            let mut s = Struct::new(6);
            let [x, y, _] = mg_module::placement::position_fields(ObjectKind::Sound);
            for label in [x, y] {
                s.set(label, Value::Float(v));
            }
            s.set("Comment", Value::String(b"first".to_vec()));
            let mut field = s.fields.last().unwrap().clone();
            field.value = Value::String(b"second".to_vec());
            s.fields.push(field);
            s
        };
        g.root.set(list, Value::List(vec![twin(5.), twin(35.)]));
        let notes = [0, 1].map(|i| {
            let mut s = Struct::new(6);
            s.set("Comment", Value::String(vec![b'A' + i]));
            s.set("PlayInToolset", Value::Byte(i));
            s
        });
        c.root.set(list, Value::List(notes.to_vec()));
        for (k, doc) in [(are, &a), (git, &g), (gic, &c)] {
            m.set_gff(k, doc).unwrap();
        }
        let mut ws = Workspace::new(m);
        ws.apply(Command::new("Rotate", rotate(are, git, &a.root, &g.root, 2))).unwrap();
        assert_eq!(ws.doc(&git).unwrap().root.list(list).unwrap(), [twin(35.), twin(5.)]);
        assert_eq!(ws.doc(&gic).unwrap(), &c);
        ws.undo().unwrap();
        let set = Tileset::parse(SET.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let r = resize_at(
            are,
            git,
            &a.root,
            &g.root,
            &set,
            &index,
            3,
            4,
            3,
            &mut fastrand::Rng::with_seed(1),
            &mut || [0; 3],
        )
        .unwrap();
        ws.apply(Command::new("Cut", r.edits)).unwrap();
        assert_eq!(ws.doc(&gic).unwrap().root.list(list).unwrap(), &notes[1..]);
        ws.undo().unwrap();
        assert_eq!(ws.doc(&gic).unwrap(), &c);
        ws.redo().unwrap();
        assert_eq!(ws.doc(&gic).unwrap().root.list(list).unwrap(), &notes[1..]);
    }
}
