//! Fill Tiles (builder request BR96; `docs/fill-tiles-proposal.md`, the
//! owner's rulings FI-1 to FI-8 of 2026-12-09): Edit › Fill Selected
//! Tiles and the tile menu's rows, with the terrain, tile or group chosen
//! last in the palette or with the copied tiles; Select All Tiles by its
//! key and from the tile menu; one step of Undo; the tiles kept and why;
//! what stands on the tiles staying where it is.

use glam::Vec3;
use mg_area::terrain::Brush;
use mg_tiles::Placement;
use mg_ui::terrain_mode::TileBrush;

use crate::common::*;

/// The area's grid (its corners and tiles) as its ARE has them.
fn grid(h: &mut Harness<'_, Moonglow>, area: ResRef, tileset: &str) -> mg_tiles::paint::Grid {
    let set = h.state().tileset(ResRef::from_str(tileset).unwrap()).expect("the tileset");
    let index = mg_tiles::TileIndex::new(&set);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
    mg_area::terrain::grid(&are.root, &index).expect("the area's grid")
}

/// The tileset's index, as the tests read it.
fn index(
    h: &Harness<'_, Moonglow>,
    tileset: &str,
) -> (std::sync::Arc<mg_set::Tileset>, mg_tiles::TileIndex) {
    let set = h.state().tileset(ResRef::from_str(tileset).unwrap()).expect("the tileset");
    let index = mg_tiles::TileIndex::new(&set);
    (set, index)
}

/// `brush` chosen in the palette, then put down: what a fill takes.
fn choose(h: &mut Harness<'_, Moonglow>, tileset: &str, label: &str, brush: Brush) {
    let tileset = ResRef::from_str(tileset).unwrap();
    let b = TileBrush { tileset, label: label.into(), brush, target: None, exact: false };
    let app = h.state_mut();
    app.palette.tile_brush = Some(b);
    mg_ui::tile_fill::remember(app);
    app.palette.tile_brush = None;
}

/// Select Tiles on, with `cells` selected.
fn select(h: &mut Harness<'_, Moonglow>, area: ResRef, cells: &[(u32, u32)]) {
    if !h.state().area_views[&area].tile_mode {
        area_click(h, "Select Tiles");
        settle(h);
    }
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = cells.to_vec();
    h.run_steps(2);
}

fn last_log(h: &Harness<'_, Moonglow>) -> String {
    h.state().log.entries.last().map(|e| e.1.clone()).unwrap_or_default()
}

fn depth(h: &Harness<'_, Moonglow>) -> usize {
    h.state().ws.as_ref().unwrap().undo_depth()
}

fn undo(h: &mut Harness<'_, Moonglow>) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(h);
}

/// A right click on the tile at ground point `p`: the tile menu.
fn tile_menu(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) {
    let at = screen(h, area, p);
    for pressed in [true, false] {
        let (button, modifiers) = (egui::PointerButton::Secondary, Default::default());
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(2);
}

/// From the Edit menu: Fill Selected Tiles can't be chosen until a
/// terrain was chosen in the palette; then an L of three tiles is filled
/// with water, every corner of the three water and the ring of tiles
/// around them the transitions (FI-3 A), the tiles two away and the
/// waypoints as they were (FI-8 A), as one step of Undo named for the
/// terrain, which one Undo takes back.
#[test]
fn fill_selected_tiles_with_a_terrain() {
    let prepare = hills(&[], &[[15.0, 15.0], [45.0, 45.0]]);
    let Some((mut h, area)) =
        area_ui_harness_with("fill-terrain", "ttr01", None, 6, None, &prepare)
    else {
        return;
    };
    let cells = [(1, 1), (2, 1), (1, 2)];
    select(&mut h, area, &cells);
    h.get_by_label("Top Bar").get_by_label("Edit").click();
    settle(&mut h);
    let row = menu_row(&h, "Fill Selected Tiles").expect("the row");
    assert_eq!(row.0, "Fill Selected Tiles");
    assert!(h.get_by_label("Fill Selected Tiles").accesskit_node().is_disabled(), "no brush");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    let water = index(&h, "ttr01").1.terrain("Water").expect("water");
    choose(&mut h, "ttr01", "Water", Brush::Terrain(water));
    select(&mut h, area, &cells);
    let before = (grid(&mut h, area, "ttr01"), waypoints(&mut h, area));
    let was = depth(&h);
    menu_command(&mut h, "Edit", "Fill Selected Tiles");
    assert_eq!(depth(&h), was + 1, "one step");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Fill Tiles with Water"));
    let g = grid(&mut h, area, "ttr01");
    for (x, y) in cells {
        assert!(g.lattice.cell(x, y).corners.iter().all(|c| c.terrain == water), "({x}, {y})");
    }
    for ring in [(0, 0), (2, 2), (3, 1), (1, 3)] {
        let c = g.lattice.cell(ring.0, ring.1).corners;
        assert!(c.iter().any(|c| c.terrain == water), "{ring:?}: the transition");
        assert!(!c.iter().all(|c| c.terrain == water), "{ring:?}");
    }
    for far in [(5, 5), (4, 0), (0, 4)] {
        assert_eq!(g.tile(far.0, far.1), before.0.tile(far.0, far.1), "{far:?} kept its tile");
    }
    assert_eq!(waypoints(&mut h, area), before.1, "what stands on the tiles stays");
    let log = last_log(&h);
    assert!(log.contains("Fill Tiles with Water: 3 of 3 selected tiles"), "{log}");
    undo(&mut h);
    assert_eq!(grid(&mut h, area, "ttr01"), before.0, "one Undo: all back");
}

/// A whole area filled after Select All Tiles (Ctrl+A in Select Tiles) on
/// tcn01, whose Border terrain is a building: the area's outer corners
/// are painted where a tile fits (FI-7 A), the rest kept and reported,
/// the tiles in the way flashing red; the inside is all water.
#[test]
fn select_all_tiles_by_key_and_fill_the_area() {
    let Some((mut h, area)) = area_harness_with("fill-area", "tcn01", None, 6, None, &|_, _, _| {})
    else {
        return;
    };
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    let over = screen(&h, area, Vec3::new(30.0, 30.0, 0.0));
    h.hover_at(over);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].tile_selection.len(), 36, "every tile");
    let water = index(&h, "tcn01").1.terrain("Water").expect("water");
    choose(&mut h, "tcn01", "Water", Brush::Terrain(water));
    let before = grid(&mut h, area, "tcn01");
    let was = depth(&h);
    menu_command(&mut h, "Edit", "Fill Selected Tiles");
    assert_eq!(depth(&h), was + 1, "one step");
    let g = grid(&mut h, area, "tcn01");
    for y in 1..6 {
        for x in 1..6 {
            assert_eq!(g.lattice.corner(x, y).terrain, water, "corner ({x}, {y})");
        }
    }
    let log = last_log(&h);
    assert!(log.contains("Fill Tiles with Water: "), "{log}");
    assert!(log.contains("kept (no tile fits"), "the outer corners refused: {log}");
    // (The tiles in the way flash red for a moment, gone by now on a
    // busy machine: the kept outer corners are the area's Border still.)
    let border = before.lattice.corner(0, 0).terrain;
    let outer = (0..=6).flat_map(|i| [(i, 0), (0, i), (i, 6), (6, i)]);
    assert!(outer.clone().any(|(x, y)| g.lattice.corner(x, y).terrain == border), "some kept");
    assert!(outer.clone().any(|(x, y)| g.lattice.corner(x, y).terrain == water), "some painted");
}

/// The tile menu (a right click on a selected tile): Select All Tiles
/// selects every tile; a Gallery tile chosen last fills a selection that
/// is not a rectangle, each of its tiles that tile; the copied tiles
/// repeated fill another, with their lights; a tile with a road on one
/// side only is refused where it would repeat across it, the message
/// naming the sides.
#[test]
fn fill_from_the_tile_menu() {
    let Some((mut h, area)) = area_harness_with("fill-menu", "ttr01", None, 6, None, &|_, _, _| {})
    else {
        return;
    };
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    select(&mut h, area, &[(2, 2)]);
    tile_menu(&mut h, area, Vec3::new(25.0, 25.0, 0.0));
    popup_item(&h, "Select All Tiles Ctrl+A").click();
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].tile_selection.len(), 36, "every tile");
    // A plain tile, as the Gallery chooses one.
    let before = grid(&mut h, area, "ttr01");
    let (set, index) = index(&h, "ttr01");
    let plain = before.tile(0, 5).tile;
    let other = (0..set.tiles.len() as u32)
        .find(|&t| {
            t != plain
                && !index.is_grouped(t)
                && index.cell(Placement { tile: t, orientation: 0, height: 0 })
                    == index.cell(Placement { tile: plain, orientation: 0, height: 0 })
        })
        .unwrap_or(plain);
    choose(&mut h, "ttr01", "the tile", Brush::Tile(other));
    let l = [(1, 1), (2, 1), (1, 2)];
    select(&mut h, area, &l);
    tile_menu(&mut h, area, Vec3::new(15.0, 15.0, 0.0));
    popup_item(&h, "Fill Selected Tiles with the tile").click();
    settle(&mut h);
    let g = grid(&mut h, area, "ttr01");
    for (x, y) in l {
        assert_eq!(g.tile(x, y).tile, other, "({x}, {y})");
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Fill Tiles with the tile"));
    // The copied tiles (two, with their lights) over a row of four.
    select(&mut h, area, &[(1, 4), (2, 4)]);
    let lights = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[i].integer("Tile_MainLight1")
    };
    let copied = (lights(&mut h, 4 * 6 + 1), lights(&mut h, 4 * 6 + 2));
    let over = screen(&h, area, Vec3::new(15.0, 45.0, 0.0));
    h.hover_at(over);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(2);
    assert!(h.state().tile_clip.is_some(), "copied");
    let row = [(1, 0), (2, 0), (3, 0), (4, 0)];
    select(&mut h, area, &row);
    tile_menu(&mut h, area, Vec3::new(15.0, 5.0, 0.0));
    popup_item(&h, "Fill Selected Tiles with Copied Tiles").click();
    settle(&mut h);
    let g = grid(&mut h, area, "ttr01");
    let pattern = (g.tile(1, 4), g.tile(2, 4));
    assert_eq!((g.tile(1, 0), g.tile(2, 0)), pattern);
    assert_eq!((g.tile(3, 0), g.tile(4, 0)), pattern);
    assert_eq!((lights(&mut h, 3), lights(&mut h, 4)), copied, "the copied lights");
    // A road on one side only: not repeated across it.
    let road = (0..set.tiles.len() as u32).find(|&t| {
        let c = index.cell(Placement { tile: t, orientation: 0, height: 0 }).unwrap();
        !index.is_grouped(t)
            && c.edges[mg_tiles::NORTH].is_some()
            && c.edges[mg_tiles::SOUTH].is_none()
    });
    let road = road.expect("a tile with a crosser on its north side alone");
    choose(&mut h, "ttr01", "the road", Brush::Tile(road));
    let column = [(5, 1), (5, 2), (5, 3)];
    select(&mut h, area, &column);
    let was = (depth(&h), grid(&mut h, area, "ttr01"));
    tile_menu(&mut h, area, Vec3::new(55.0, 25.0, 0.0));
    popup_item(&h, "Fill Selected Tiles with the road").click();
    settle(&mut h);
    let log = last_log(&h);
    assert!(
        log.contains("the road does not repeat: the north side does not match the south side"),
        "{log}"
    );
    assert_eq!((depth(&h), grid(&mut h, area, "ttr01")), was, "nothing changed");
}

/// A block fill stands at the median of the selected tiles' heights
/// (FI-5 B, Flatten Tiles' rule); a group among them is kept and the rest
/// filled (FI-6 B), the log saying so and the group flashing red; the
/// waypoint on a tile whose ground moved stays where it was (FI-8 A).
#[test]
fn a_block_fill_at_the_median_keeps_a_group() {
    let hill = hills(&[(2, 2), (3, 2), (2, 3), (3, 3)], &[[25.0, 25.0]]);
    let prepare = move |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        hill(m, game, area);
        place_group(m, game, area, (5, 5));
    };
    let Some((mut h, area)) = area_ui_harness_with("fill-median", "ttr01", None, 8, None, &prepare)
    else {
        return;
    };
    let (_, index) = index(&h, "ttr01");
    let group_cells = grid(&mut h, area, "ttr01").group_cells(&index, 5, 5).expect("placed");
    let plain = grid(&mut h, area, "ttr01").tile(0, 0).tile;
    choose(&mut h, "ttr01", "the tile", Brush::Tile(plain));
    // Four on the hill (base 1), one flat at the south-west, the group's.
    let mut cells = vec![(0, 0), (2, 2), (3, 2), (2, 3), (3, 3)];
    cells.extend(&group_cells);
    select(&mut h, area, &cells);
    let before = (grid(&mut h, area, "ttr01"), waypoints(&mut h, area));
    menu_command(&mut h, "Edit", "Fill Selected Tiles");
    let g = grid(&mut h, area, "ttr01");
    let median = before.0.flatten_height(&cells).unwrap();
    for (x, y) in [(0, 0), (2, 2), (3, 3)] {
        assert_eq!(g.tile(x, y).height, median, "({x}, {y}) at the median");
    }
    for &(x, y) in &group_cells {
        assert_eq!(g.tile(x, y), before.0.tile(x, y), "the group kept");
    }
    let log = last_log(&h);
    let n = cells.len();
    let filled = n - group_cells.len();
    let want = format!(
        "Fill Tiles with the tile: {filled} of {n} selected tiles at height {median}; {} kept (tiles of a group",
        group_cells.len()
    );
    assert!(log.contains(&want), "{log}\nwanted {want}");
    let refused = h.state().area_views[&area].refused.clone().expect("flashing").0;
    assert!(group_cells.iter().all(|c| refused.contains(c)), "{refused:?}");
    assert_eq!(waypoints(&mut h, area), before.1, "the waypoint stays");
    undo(&mut h);
    assert_eq!(grid(&mut h, area, "ttr01"), before.0, "one Undo");
}

/// A `prepare`: the tileset's first group of up to four tiles, each one
/// there, placed with its first tile at `at`.
fn place_group(m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef, at: (u32, u32)) {
    let key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&key).unwrap().unwrap();
    let set = mg_area::tileset(game, are.root.resref("Tileset").unwrap()).unwrap();
    let index = mg_tiles::TileIndex::new(&set);
    let mut g = mg_area::terrain::grid(&are.root, &index).unwrap();
    let group = (set.groups.iter())
        .find(|g| g.rows * g.columns <= 4 && g.tiles.iter().all(|t| t.is_some()))
        .expect("a small group");
    let s = g.place_group(&index, group, at.0, at.1, 0).expect("the group fits");
    g.apply(&index, s, &mut fastrand::Rng::with_seed(1));
    let list = are.root.list_mut("Tile_List").unwrap();
    for (i, p) in g.tiles.iter().enumerate() {
        for (label, value) in mg_area::terrain::tile_fields(&set, *p, [0; 4]) {
            if ["Tile_ID", "Tile_Orientation", "Tile_Height"].contains(&label) {
                list[i].set(label, value);
            }
        }
    }
    m.set_gff(key, &are).unwrap();
}

/// Pictures of Fill Tiles, before and after, on ttr01 (8 × 8): an L
/// filled with water, the same L with a Gallery tile, the whole area
/// after Select All Tiles, a group repeated over a block, a road tile
/// refused (it does not repeat north and south), and a fill that keeps
/// a group (its preview, with the tiles in the way in red, then the
/// result). Writes `target/br96/*.png`; run by hand (`--ignored`). The
/// pictures are made from the game's tiles and are not committed.
#[test]
#[ignore]
fn look_fill_tiles() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/br96");
    std::fs::create_dir_all(&out).unwrap();
    let prepare = move |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        place_group(m, game, area, (5, 5));
    };
    let Some((mut h, area)) = area_harness_with("br96-look", "ttr01", None, 8, None, &prepare)
    else {
        return;
    };
    h.set_size(egui::vec2(1400.0, 900.0));
    let shot = |h: &mut Harness<'_, Moonglow>, what: &str| {
        {
            let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
            (o.target, o.yaw, o.pitch, o.distance) = (Vec3::new(40.0, 40.0, 0.0), -2.3, 0.85, 95.0);
        }
        settle(h);
        for _ in 0..200 {
            h.run_steps(1);
            let r = &h.state().viewport.as_ref().unwrap().renderer;
            if r.drawn.game_pending == 0 && r.drawn.textures_pending == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(4);
        h.render().expect("render").save(out.join(format!("{what}.png"))).unwrap();
        eprintln!("{what}: {}", last_log(h));
    };
    let (set, index) = index(&h, "ttr01");
    let water = index.terrain("Water").expect("water");
    let l = [(1, 1), (2, 1), (3, 1), (1, 2), (1, 3)];
    select(&mut h, area, &l);
    shot(&mut h, "1-l-before");
    choose(&mut h, "ttr01", "Water", Brush::Terrain(water));
    select(&mut h, area, &l);
    menu_command(&mut h, "Edit", "Fill Selected Tiles");
    shot(&mut h, "2-l-water");
    undo(&mut h);
    // A Gallery tile: a tree tile of the rural set, where one repeats.
    let g = grid(&mut h, area, "ttr01");
    let tree = (0..set.tiles.len() as u32)
        .find(|&t| {
            let p = Placement { tile: t, orientation: 0, height: 0 };
            let c = index.cell(p).unwrap();
            !index.is_grouped(t)
                && t != g.tile(0, 0).tile
                && c.corners.iter().all(|k| k.terrain == index.terrain("Trees").unwrap_or(water))
        })
        .unwrap_or(g.tile(0, 0).tile);
    choose(&mut h, "ttr01", "the tile", Brush::Tile(tree));
    select(&mut h, area, &l);
    menu_command(&mut h, "Edit", "Fill Selected Tiles");
    shot(&mut h, "3-l-gallery-tile");
    undo(&mut h);
    // The whole area, after Select All Tiles.
    choose(&mut h, "ttr01", "Water", Brush::Terrain(water));
    select(&mut h, area, &[(0, 0)]);
    mg_ui::tile_fill::select_all(h.state_mut().area_views.get_mut(&area).unwrap());
    h.run_steps(2);
    menu_command(&mut h, "Edit", "Fill Selected Tiles");
    shot(&mut h, "4-whole-area-water");
    undo(&mut h);
    // A group repeated over a block of 4 × 4 (two by two of a 2 × 2 one).
    let gi = (set.groups.iter())
        .position(|g| g.rows == 2 && g.columns == 2 && g.tiles.iter().all(|t| t.is_some()));
    if let Some(gi) = gi {
        choose(&mut h, "ttr01", &set.groups[gi].name, Brush::Group(gi));
        let block: Vec<_> = (0..4).flat_map(|y| (0..4).map(move |x| (x, y))).collect();
        select(&mut h, area, &block);
        menu_command(&mut h, "Edit", "Fill Selected Tiles");
        shot(&mut h, "5-group-repeated");
        undo(&mut h);
    }
    // A road on one side only: refused.
    let road = (0..set.tiles.len() as u32).find(|&t| {
        let c = index.cell(Placement { tile: t, orientation: 0, height: 0 }).unwrap();
        !index.is_grouped(t)
            && c.edges[mg_tiles::NORTH].is_some()
            && c.edges[mg_tiles::SOUTH].is_none()
    });
    if let Some(road) = road {
        choose(&mut h, "ttr01", "the road", Brush::Tile(road));
        select(&mut h, area, &[(2, 1), (2, 2), (2, 3)]);
        menu_command(&mut h, "Edit", "Fill Selected Tiles");
        shot(&mut h, "6-road-refused");
    }
    // Kept: a fill over the group placed at (5, 5).
    choose(&mut h, "ttr01", "Water", Brush::Terrain(water));
    let around: Vec<_> = (4..8).flat_map(|y| (4..8).map(move |x| (x, y))).collect();
    select(&mut h, area, &around);
    let source = mg_ui::tile_fill::Source::Brush(h.state().palette.fill_brush.clone().unwrap());
    let mut view = h.state_mut().area_views.remove(&area).unwrap();
    let pass = h.ctx.cumulative_pass_nr();
    mg_ui::tile_fill::hover(h.state_mut(), &view, &source, pass + 1000);
    h.state_mut().area_views.insert(area, view);
    shot(&mut h, "7-kept-preview");
    view = h.state_mut().area_views.remove(&area).unwrap();
    mg_ui::tile_fill::fill(h.state_mut(), &mut view, &source);
    h.state_mut().area_views.insert(area, view);
    h.state_mut().fill_preview = Default::default();
    shot(&mut h, "8-kept-after");
}
