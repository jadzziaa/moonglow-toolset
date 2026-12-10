//! Fill Tiles (builder request BR96, `docs/fill-tiles-proposal.md`, the
//! owner's rulings of 2026-12-09): the selected tiles filled with a
//! terrain, painted corner by corner as a Shift + drag of the terrain
//! brush paints them, or with a block of tiles (a tile, a group, the
//! copied tiles) repeated over them in one [`Grid::place_tiles`].

use std::collections::BTreeSet;

use super::{Grid, Refusal, cell_corners};
use crate::{EAST, NE, NORTH, NW, Placement, SE, SOUTH, SW, Terrain, TileIndex, WEST};

/// What a fill made of its target: the cells that changed and their new
/// tiles, the target's cells filled and kept (left as they were), the
/// cells in the way (shown in red) and why the first of them was.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filled {
    pub changes: Vec<((u32, u32), Placement)>,
    pub filled: Vec<(u32, u32)>,
    pub kept: Vec<(u32, u32)>,
    pub blockers: Vec<(u32, u32)>,
    pub why: Option<Refusal>,
    /// A block fill: which of the block's tiles (its index in the block
    /// given) each cell filled took, for what a copied tile brings with
    /// it (lights, loops).
    pub from: Vec<((u32, u32), usize)>,
    /// A block fill: the height its copies stand at (FI-5 B).
    pub height: Option<i32>,
}

/// The sides of a block that do not match, so that copies of it side by
/// side would not fit (FI-4 A): refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seam {
    /// Its east side does not match its west side.
    EastWest,
    /// Its north side does not match its south side.
    NorthSouth,
}

impl Grid {
    /// Fills `cells` with `terrain`: every corner of them painted, row by
    /// row from the south-west, as the terrain brush paints each (the
    /// tileset's rules, the tiles around taking the transitions: FI-3 A),
    /// the area's outer corners too (FI-7 A). A corner whose stroke is
    /// refused (no tile fits, a group's tile) is left, and the rest
    /// painted (FI-6 B). A cell whose corners and edges come back as they
    /// were keeps its tile. `kept`: the cells of `cells` not wholly the
    /// terrain after.
    pub fn fill_terrain(
        &self,
        index: &TileIndex,
        rules: &super::Rules,
        cells: &[(u32, u32)],
        terrain: Terrain,
        rng: &mut fastrand::Rng,
    ) -> Filled {
        let targets = self.targets(cells);
        let mut g = self.clone();
        let (mut blockers, mut group) = (Vec::new(), false);
        for (x, y) in cell_corners(&self.lattice, &targets) {
            match g.paint(index, rules, x, y, terrain) {
                Some(s) => drop(g.apply(index, s, rng)),
                None => {
                    for (cx, cy) in g.blocked() {
                        group |= g.locked(index, cx, cy);
                        if !blockers.contains(&(cx, cy)) {
                            blockers.push((cx, cy));
                        }
                    }
                }
            }
        }
        let w = self.lattice.width();
        let mut changes = Vec::new();
        for y in 0..self.lattice.height() {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if self.lattice.cell(x, y) == g.lattice.cell(x, y) {
                    g.tiles[i] = self.tiles[i];
                } else if g.tiles[i] != self.tiles[i] {
                    changes.push(((x, y), g.tiles[i]));
                }
            }
        }
        let (filled, kept): (Vec<_>, Vec<_>) = targets.iter().partition(|&&(x, y)| {
            g.lattice.cell(x, y).corners.iter().all(|c| c.terrain == terrain)
        });
        let why =
            (!kept.is_empty()).then_some(if group { Refusal::Group } else { Refusal::NoTile });
        self.blocked.borrow_mut().clone_from(&blockers);
        Filled { changes, filled, kept, blockers, why, from: Vec::new(), height: None }
    }

    /// Fills `cells` with `block` repeated (each tile at its offset, from
    /// the south-west corner of the cells' bounding rectangle), in one
    /// [`Grid::place_tiles`]: the copies at the median of the cells' base
    /// heights, as Flatten Tiles takes it (FI-5 B), each tile its own steps
    /// above that, and the tiles around fitted to them. `None` offsets are
    /// matched like terrain. A copy cut where the cells end leaves out a
    /// group of the block it would split. Refused (`Err`) where the block
    /// is repeated across a side that does not match its opposite one
    /// (FI-4 A). Where the cells are refused (a group's tile in the way,
    /// a tile around with nothing to fit), those in the way leave the
    /// target and the rest is tried again (FI-6 B).
    pub fn fill_block(
        &self,
        index: &TileIndex,
        cells: &[(u32, u32)],
        block: &[((i64, i64), Option<Placement>)],
        rng: &mut fastrand::Rng,
    ) -> Result<Filled, Seam> {
        let targets = self.targets(cells);
        let (Some(dx0), Some(dy0)) =
            (block.iter().map(|b| b.0.0).min(), block.iter().map(|b| b.0.1).min())
        else {
            return Ok(Filled::default());
        };
        // (The block from (0, 0): a group turned has offsets below it.)
        let slots: Vec<((i64, i64), usize)> =
            block.iter().enumerate().map(|(i, b)| ((b.0.0 - dx0, b.0.1 - dy0), i)).collect();
        let bw = slots.iter().map(|s| s.0.0).max().unwrap_or(0) + 1;
        let bh = slots.iter().map(|s| s.0.1).max().unwrap_or(0) + 1;
        let slot = |c: i64, r: i64| slots.iter().find(|s| s.0 == (c, r)).map(|s| s.1);
        let tile = |c: i64, r: i64| slot(c, r).and_then(|i| block[i].1);
        let Some(&(x0, _)) = targets.iter().min_by_key(|c| c.0) else {
            return Ok(Filled::default());
        };
        let y0 = targets.iter().map(|c| c.1).min().unwrap_or(0);
        let x1 = targets.iter().map(|c| c.0).max().unwrap_or(0);
        let y1 = targets.iter().map(|c| c.1).max().unwrap_or(0);
        let cell = |p: Option<Placement>| p.and_then(|p| index.cell(p));
        if i64::from(x1 - x0) + 1 > bw {
            for r in 0..bh {
                if let (Some(w), Some(e)) = (cell(tile(0, r)), cell(tile(bw - 1, r)))
                    && (e.corners[SE] != w.corners[SW]
                        || e.corners[NE] != w.corners[NW]
                        || e.edges[EAST] != w.edges[WEST])
                {
                    return Err(Seam::EastWest);
                }
            }
        }
        if i64::from(y1 - y0) + 1 > bh {
            for c in 0..bw {
                if let (Some(s), Some(n)) = (cell(tile(c, 0)), cell(tile(c, bh - 1)))
                    && (n.corners[NW] != s.corners[SW]
                        || n.corners[NE] != s.corners[SE]
                        || n.edges[NORTH] != s.edges[SOUTH])
                {
                    return Err(Seam::NorthSouth);
                }
            }
        }
        let height = self.flatten_height(&targets).unwrap_or(0).max(0);
        // (`place_tiles` raises each tile by the ground under its anchor.)
        let base = self.base_height(x0, y0).unwrap_or(0);
        let mut left = targets.clone();
        let mut out = Filled { height: Some(height), ..Filled::default() };
        while !left.is_empty() {
            let inside: BTreeSet<(u32, u32)> = left.iter().copied().collect();
            let mut tiles = Vec::with_capacity(left.len());
            let mut from = Vec::with_capacity(left.len());
            for &(x, y) in &left {
                let (ox, oy) = (i64::from(x - x0), i64::from(y - y0));
                let (c, r) = (ox % bw, oy % bh);
                // (A group of the block this copy cuts: left out whole.)
                let cut = tile(c, r).filter(|p| index.is_grouped(p.tile)).is_some_and(|_| {
                    let at = |u: i64, v: i64| {
                        (u >= 0 && v >= 0 && u < bw && v < bh).then(|| tile(u, v)).flatten()
                    };
                    index.group_found_at(&at, c as u32, r as u32).is_some_and(|(_, group)| {
                        group.iter().any(|&(u, v)| {
                            let (gx, gy) = (ox - c + i64::from(u), oy - r + i64::from(v));
                            !inside.contains(&(
                                x0.saturating_add(gx as u32),
                                y0.saturating_add(gy as u32),
                            ))
                        })
                    })
                });
                let p = tile(c, r).filter(|_| !cut);
                let p = p.map(|p| Placement { height: p.height + height - base, ..p });
                if p.is_some()
                    && let Some(i) = slot(c, r)
                {
                    from.push(((x, y), i));
                }
                tiles.push(((ox, oy), p));
            }
            if let Some(stroke) = self.place_tiles(index, &tiles, x0, y0) {
                let mut g = self.clone();
                out.changes = g
                    .apply(index, stroke, rng)
                    .into_iter()
                    .filter(|&((x, y), p)| self.tile(x, y) != p)
                    .collect();
                out.from = from;
                break;
            }
            let blocked = self.blocked();
            if out.why.is_none() || out.why == Some(Refusal::NoTile) {
                let group = blocked.iter().any(|&(x, y)| self.locked(index, x, y));
                out.why = Some(if group { Refusal::Group } else { Refusal::NoTile });
            }
            let before = left.len();
            left.retain(|&cell| {
                let near = |b: &(u32, u32)| {
                    b.0.abs_diff(cell.0) <= 1 && b.1.abs_diff(cell.1) <= 1 && !inside.contains(b)
                };
                !blocked.contains(&cell) && !blocked.iter().any(near)
            });
            for b in blocked {
                if !out.blockers.contains(&b) {
                    out.blockers.push(b);
                }
            }
            if left.len() == before {
                left.clear();
            }
        }
        out.kept = targets.iter().copied().filter(|c| !left.contains(c)).collect();
        out.filled = left;
        if out.kept.is_empty() {
            out.why = None;
        }
        self.blocked.borrow_mut().clone_from(&out.blockers);
        Ok(out)
    }

    /// The cells of `cells` inside the grid, each once, row by row from
    /// the south-west.
    fn targets(&self, cells: &[(u32, u32)]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> =
            cells.iter().copied().filter(|&(x, y)| self.lattice.has_cell(x, y)).collect();
        out.sort_unstable_by_key(|&(x, y)| (y, x));
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::Rules;
    use mg_core::Codepage;
    use mg_set::Tileset;

    /// Terrains A and B with every mix of the two, A's slopes a step up,
    /// a road tile on each of two sides, and a group of two tiles.
    const SET: &str = "[GENERAL]\nName=TST02\nInterior=0\nTransition=3\nDisplayName=-1\nHasHeightTransition=1\nBorder=A\nDefault=A\nFloor=A\n\
[TERRAIN TYPES]\nCount=2\n[TERRAIN0]\nName=A\n[TERRAIN1]\nName=B\n[CROSSER TYPES]\nCount=1\n[CROSSER0]\nName=Road\n\
[PRIMARY RULES]\nCount=0\n[SECONDARY RULES]\nCount=0\n\
[TILES]\nCount=14\n\
[TILE0]\nModel=t0\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE1]\nModel=t1\nTopLeft=A\nTopRight=A\nBottomLeft=B\nBottomRight=A\n\
[TILE2]\nModel=t2\nTopLeft=A\nTopRight=A\nBottomLeft=B\nBottomRight=B\n\
[TILE3]\nModel=t3\nTopLeft=A\nTopRight=B\nBottomLeft=B\nBottomRight=A\n\
[TILE4]\nModel=t4\nTopLeft=B\nTopRight=A\nBottomLeft=B\nBottomRight=B\n\
[TILE5]\nModel=t5\nTopLeft=B\nTopRight=B\nBottomLeft=B\nBottomRight=B\n\
[TILE6]\nModel=t6\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nBottomLeftHeight=1\n\
[TILE7]\nModel=t7\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nBottomLeftHeight=1\nBottomRightHeight=1\n\
[TILE8]\nModel=t8\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nBottomLeftHeight=1\nTopRightHeight=1\n\
[TILE9]\nModel=t9\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nTopLeftHeight=1\nBottomLeftHeight=1\nBottomRightHeight=1\n\
[TILE10]\nModel=t10\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nTop=Road\n\
[TILE11]\nModel=t11\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nRight=Road\n\
[TILE12]\nModel=g0\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE13]\nModel=g1\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[GROUPS]\nCount=1\n[GROUP0]\nName=G\nRows=1\nColumns=2\nTile0=12\nTile1=13\n";

    fn tools(text: &str) -> (TileIndex, Rules) {
        let set = Tileset::parse(text.as_bytes(), Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let rules = Rules::new(&index, &set);
        (index, rules)
    }

    fn flat(index: &TileIndex, w: u32, h: u32) -> Grid {
        let p = Placement { tile: 0, orientation: 0, height: 0 };
        Grid::new(index, w, h, vec![p; (w * h) as usize]).unwrap()
    }

    fn rng() -> fastrand::Rng {
        fastrand::Rng::with_seed(7)
    }

    fn put(g: &mut Grid, changes: &[((u32, u32), Placement)], index: &TileIndex) {
        for &((x, y), p) in changes {
            g.tiles[(y * g.lattice.width() + x) as usize] = p;
        }
        *g = Grid::new(index, g.lattice.width(), g.lattice.height(), g.tiles.clone()).unwrap();
    }

    fn tile(n: u32) -> Option<Placement> {
        Some(Placement { tile: n, orientation: 0, height: 0 })
    }

    /// An L of three tiles filled with B: each is B at every corner, the
    /// ring around takes the transitions (FI-3 A), and the result is the
    /// lattice the brush gives painting the same corners one by one.
    #[test]
    fn a_terrain_fill_makes_the_ring_around_the_transitions() {
        let (index, rules) = tools(SET);
        let b = index.terrain("B").unwrap();
        let g = flat(&index, 5, 5);
        let cells = [(1, 1), (2, 1), (1, 2)];
        let f = g.fill_terrain(&index, &rules, &cells, b, &mut rng());
        assert_eq!(f.filled.len(), 3, "{f:?}");
        assert!(f.kept.is_empty() && f.why.is_none());
        let mut after = g.clone();
        put(&mut after, &f.changes, &index);
        for (x, y) in cells {
            assert!(after.lattice.cell(x, y).corners.iter().all(|c| c.terrain == b));
        }
        // The concave corner's tile and the ring are mixes of A and B.
        let mixed = |x: u32, y: u32| {
            let c = after.lattice.cell(x, y).corners;
            c.iter().any(|c| c.terrain == b) && !c.iter().all(|c| c.terrain == b)
        };
        for ring in [(0, 0), (2, 2), (3, 1), (1, 3), (0, 2), (3, 2)] {
            assert!(mixed(ring.0, ring.1), "{ring:?}");
        }
        // Tiles two away keep their tile.
        assert!(f.changes.iter().all(|((x, y), _)| *x <= 3 && *y <= 3), "{:?}", f.changes);
        let mut brush = g.clone();
        for (x, y) in cell_corners(&g.lattice, &cells) {
            let s = brush.paint(&index, &rules, x, y, b).unwrap();
            brush.apply(&index, s, &mut rng());
        }
        assert_eq!(brush.lattice, after.lattice);
    }

    /// The tileset's primary rules apply as the brush applies them: B
    /// painted next to A makes the A corner B, so the ring is B too.
    #[test]
    fn a_terrain_fill_keeps_the_tileset_s_rules() {
        let text = SET.replace(
            "[PRIMARY RULES]\nCount=0\n",
            "[PRIMARY RULES]\nCount=1\n[PRIMARY RULE0]\nPlaced=B\nPlacedHeight=0\nAdjacent=A\nAdjacentHeight=0\nChanged=B\nChangedHeight=0\n",
        );
        assert_ne!(text, SET);
        let (index, rules) = tools(&text);
        let b = index.terrain("B").unwrap();
        let g = flat(&index, 5, 5);
        let f = g.fill_terrain(&index, &rules, &[(2, 2)], b, &mut rng());
        let mut after = g.clone();
        put(&mut after, &f.changes, &index);
        for y in 1..=4 {
            for x in 1..=4 {
                assert_eq!(after.lattice.corner(x, y).terrain, b, "corner ({x}, {y})");
            }
        }
        assert_ne!(after.lattice.corner(0, 0).terrain, b);
    }

    /// A whole-area fill paints the area's outer corners as any other
    /// (FI-7 A).
    #[test]
    fn a_whole_area_fill_paints_the_outer_corners() {
        let (index, rules) = tools(SET);
        let b = index.terrain("B").unwrap();
        let g = flat(&index, 4, 3);
        let all: Vec<_> = (0..3).flat_map(|y| (0..4).map(move |x| (x, y))).collect();
        let f = g.fill_terrain(&index, &rules, &all, b, &mut rng());
        assert_eq!(f.filled.len(), 12);
        let mut after = g.clone();
        put(&mut after, &f.changes, &index);
        for y in 0..=3 {
            for x in 0..=4 {
                assert_eq!(after.lattice.corner(x, y).terrain, b, "corner ({x}, {y})");
            }
        }
    }

    /// A group in the target is left as it is, and the rest filled; the
    /// fill says how many were kept and why (FI-6 B).
    #[test]
    fn a_fill_leaves_a_group_and_reports_it() {
        let (index, rules) = tools(SET);
        let b = index.terrain("B").unwrap();
        let mut g = flat(&index, 6, 4);
        let set = Tileset::parse(SET.as_bytes(), Codepage::WINDOWS_1252).unwrap();
        let s = g.place_group(&index, &set.groups[0], 2, 1, 0).unwrap();
        g.apply(&index, s, &mut rng());
        let all: Vec<_> = (0..4).flat_map(|y| (0..6).map(move |x| (x, y))).collect();
        let f = g.fill_terrain(&index, &rules, &all, b, &mut rng());
        assert!(f.kept.contains(&(2, 1)) && f.kept.contains(&(3, 1)), "{f:?}");
        assert_eq!(f.why, Some(Refusal::Group));
        assert!(!f.filled.is_empty());
        assert!(f.changes.iter().all(|(c, _)| *c != (2, 1) && *c != (3, 1)));
        let block = [((0, 0), tile(0))];
        let f = g.fill_block(&index, &all, &block, &mut rng()).unwrap();
        assert!(f.kept.contains(&(2, 1)) && f.kept.contains(&(3, 1)), "{f:?}");
        assert_eq!(f.why, Some(Refusal::Group));
        assert_eq!((f.filled.len(), f.kept.len()), (22, 2), "the rest filled on a retry");
        assert!(f.blockers.contains(&(2, 1)));
    }

    /// A block whose opposite sides differ is refused where it would be
    /// repeated across them, naming the side (FI-4 A).
    #[test]
    fn a_block_that_does_not_repeat_is_refused() {
        let (index, _) = tools(SET);
        let g = flat(&index, 5, 5);
        let column = [(1, 1), (1, 2), (1, 3)];
        let row = [(1, 1), (2, 1), (3, 1)];
        let north_road = [((0, 0), tile(10))];
        let east_road = [((0, 0), tile(11))];
        assert_eq!(g.fill_block(&index, &column, &north_road, &mut rng()), Err(Seam::NorthSouth));
        assert_eq!(g.fill_block(&index, &row, &east_road, &mut rng()), Err(Seam::EastWest));
        // Not repeated across that side: no seam to match.
        assert!(g.fill_block(&index, &row, &north_road, &mut rng()).is_ok());
        assert!(g.fill_block(&index, &column, &east_road, &mut rng()).is_ok());
    }

    /// One tile repeated over a selection that is not a rectangle: every
    /// cell of it that tile, the cells outside fitted, and nothing else
    /// changed.
    #[test]
    fn a_tile_fills_a_selection_that_is_not_a_rectangle() {
        let (index, _) = tools(SET);
        let mut g = flat(&index, 6, 6);
        let b = index.terrain("B").unwrap();
        let rules = Rules::default();
        let f = g.fill_terrain(&index, &rules, &[(0, 0), (1, 0), (0, 1), (1, 1)], b, &mut rng());
        put(&mut g, &f.changes, &index);
        let cells = [(2, 2), (3, 2), (2, 3), (4, 4)];
        let f = g.fill_block(&index, &cells, &[((0, 0), tile(5))], &mut rng()).unwrap();
        assert_eq!(f.filled.len(), 4, "{f:?}");
        let mut after = g.clone();
        put(&mut after, &f.changes, &index);
        for (x, y) in cells {
            assert_eq!(after.tile(x, y).tile, 5, "({x}, {y})");
        }
        assert_eq!(f.from.len(), 4);
        assert!(f.changes.iter().all(|((x, y), _)| *x >= 1 && *y >= 1));
    }

    /// A block fill stands at the median of the target's base heights, as
    /// Flatten Tiles takes it (FI-5 B, one rule: \`flatten_height\`).
    #[test]
    fn a_block_fill_stands_at_the_median_height() {
        let (index, rules) = tools(SET);
        let mut g = flat(&index, 7, 7);
        let plateau: Vec<_> = (2..=4).flat_map(|y| (2..=4).map(move |x| ((x, y), 1))).collect();
        let s = g.set_heights(&index, &rules, &plateau, super::super::Hold::None, false).unwrap();
        g.apply(&index, s, &mut rng());
        // Four cells on the plateau, one on the flat ground at the
        // target's south-west (where Paste would take the height): 1.
        let cells = [(0, 0), (2, 2), (3, 2), (2, 3), (3, 3)];
        assert_eq!(g.flatten_height(&cells), Some(1));
        assert_eq!(g.base_height(0, 0), Some(0));
        let f = g.fill_block(&index, &cells, &[((0, 0), tile(0))], &mut rng()).unwrap();
        assert_eq!(f.height, Some(1), "{f:?}");
        assert_eq!(f.filled.len(), 5, "{f:?}");
        let mut after = g.clone();
        put(&mut after, &f.changes, &index);
        for (x, y) in f.filled {
            assert_eq!(after.base_height(x, y), Some(1), "({x}, {y})");
        }
    }

    /// A group repeated: where the target cuts a copy, that copy's group
    /// is left out whole and the cells it would have held match the
    /// ground.
    #[test]
    fn a_cut_copy_leaves_its_group_out() {
        let (index, _) = tools(SET);
        let g = flat(&index, 6, 3);
        let block = [((0, 0), tile(12)), ((1, 0), tile(13))];
        let f = g.fill_block(&index, &[(0, 1), (1, 1), (2, 1)], &block, &mut rng()).unwrap();
        let mut after = g.clone();
        put(&mut after, &f.changes, &index);
        assert_eq!((after.tile(0, 1).tile, after.tile(1, 1).tile), (12, 13));
        assert!(!index.is_grouped(after.tile(2, 1).tile), "{:?}", after.tile(2, 1));
        assert_eq!(f.from, vec![((0, 1), 0), ((1, 1), 1)]);
    }
}
