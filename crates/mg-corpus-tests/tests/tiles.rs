//! Tile grids of every shipped area: with orientation as counter-clockwise
//! quarter turns, neighbouring tiles agree about the corners and edges they
//! share, and the terrain they describe is fitted by the tileset's tiles.

use std::collections::HashMap;

use mg_core::{Codepage, ResType};
use mg_gff::Gff;
use mg_resman::ResKey;
use mg_schema::{StructExt, are};
use mg_set::Tileset;
use mg_testkit::corpus;

use crate::area_common::each_module;
use mg_tiles::{Lattice, Placement, TileIndex};

#[test]
fn shipped_tile_grids_are_consistent() {
    let root = corpus!();
    let mut indexes: HashMap<String, Option<TileIndex>> = HashMap::new();
    let (mut areas, mut cells, mut mismatched, mut unfitted) = (0, 0, 0, 0);
    let (mut area_seams, mut group_seams) = (Vec::new(), 0);
    let mut worst: Vec<(f64, String)> = Vec::new();
    each_module(&root, |opened| {
        let (path, m, rm, haks) = (&opened.path, &opened.module, &opened.game.resman, &opened.haks);
        for area in m.areas().unwrap() {
            let Ok(data) = rm.get(&ResKey::new(area, ResType::ARE)) else { continue };
            let g = Gff::read(&data).unwrap();
            let (w, h) = (g.root.read(&are::WIDTH) as u32, g.root.read(&are::HEIGHT) as u32);
            let tileset = g.root.read(&are::TILESET).to_lowercase().to_string();
            let key = format!("{}:{tileset}", haks.join(","));
            let index = indexes.entry(key).or_insert_with(|| {
                let data = rm.get(&ResKey::parse(&tileset, ResType::SET)?).ok()?;
                Some(TileIndex::new(&Tileset::parse(&data, Codepage::WINDOWS_1252).ok()?))
            });
            let Some(index) = index else { continue };
            let tiles: Vec<Placement> = g
                .root
                .items(&are::TILE_LIST)
                .iter()
                .map(|t| Placement {
                    tile: t.read(&are::tile_list::TILE_ID) as u32,
                    orientation: t.read(&are::tile_list::TILE_ORIENTATION) as u8,
                    height: t.read(&are::tile_list::TILE_HEIGHT),
                })
                .collect();
            let Some((lattice, bad)) = Lattice::from_tiles(index, w, h, &tiles) else { continue };
            areas += 1;
            cells += tiles.len();
            mismatched += bad.len();
            let seams = mg_tiles::seams(index, w, h, &tiles);
            group_seams += seams.groups.len();
            let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let file = file.trim_start_matches("Neverwinter Nights - ").to_string();
            for seam in seams.area {
                area_seams.push(format!("{file}:{area} {:?}-{:?}", seam.cell, seam.neighbor));
            }
            for y in 0..h {
                for x in 0..w {
                    if index.fits(&lattice.cell(x, y)).is_empty() {
                        unfitted += 1;
                    }
                }
            }
            worst.push((
                bad.len() as f64 / tiles.len() as f64,
                format!("{}:{area}", path.display()),
            ));
        }
    });
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    eprintln!(
        "{areas} areas, {cells} tiles: {mismatched} disagree with a neighbour, {unfitted} cells fit no free tile; worst {:?}",
        &worst[..worst.len().min(5)]
    );
    eprintln!("seams: {group_seams} a group's own, the area's {area_seams:?}");
    // 1,462 areas, 102,182 tiles: 69 seams (0.07%), and 103 cells (group
    // tiles) that no free tile fits. Ignoring Tile_Height gives 6% seams.
    assert!(areas > mg_testkit::at_least(1000, 6));
    assert!((mismatched as f64) < cells as f64 * 0.001, "{mismatched} of {cells}");
    assert!((unfitted as f64) < cells as f64 * 0.002, "{unfitted} of {cells}");
    // Verify's tile-seam: of 75 neighbors that disagree (the 69 cells),
    // 66 are a group's own (ttu01's 299 and 300 disagree with each other;
    // trs02's path is on one group's tile alone), and nine the area's,
    // where tiles that fit are in the tileset: Tyrants of the Moonsea's
    // ship puts its plain deck (tile 0) beside a group's gangplank, where
    // tiles 392 to 403 are the same deck with one; Darkness over
    // Daggerford ends a sandbank at a cliff tile. The game loads them as
    // they are.
    const SHIPPED: [&str; 9] = [
        "Darkness over Daggerford.nwm:c1ar2000_northco (2, 5)-(3, 5)",
        "Tyrants of the Moonsea.nwm:moonseablockade (14, 7)-(15, 7)",
        "Tyrants of the Moonsea.nwm:moonseablockade (12, 11)-(13, 11)",
        "Tyrants of the Moonsea.nwm:moonseablockade (15, 11)-(16, 11)",
        "Tyrants of the Moonsea.nwm:moonseablockade (17, 14)-(18, 14)",
        "Tyrants of the Moonsea.nwm:moonseablockade (17, 17)-(17, 18)",
        "Tyrants of the Moonsea.nwm:moonseabattle (15, 11)-(16, 11)",
        "Tyrants of the Moonsea.nwm:moonseabattle (21, 15)-(22, 15)",
        "Tyrants of the Moonsea.nwm:moonseabattle (17, 17)-(17, 18)",
    ];
    let new: Vec<&String> = area_seams.iter().filter(|s| !SHIPPED.contains(&s.as_str())).collect();
    assert!(new.is_empty(), "seams in shipped areas beside the known nine: {new:?}");
}

/// Raise/Lower dragged with Shift over a rectangle of corners (the area
/// view's `paint_corners`: each corner raised in turn, row by row, on
/// what the last left) makes a plateau a step up, its edges fitted, in
/// every shipped tileset with heights but Frozen Wastes (tti01), whose
/// open ground has no tiles for a plateau's edges.
#[test]
fn a_rectangle_raised_corner_by_corner_is_a_plateau() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_resman::GameInstall;

    use mg_tiles::paint::Rules;

    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Plateau", &mut rng).unwrap();
    let (mut tried, mut wrong) = (0, Vec::new());
    for tileset in game.resman.list(ResType::SET) {
        let Ok(set) = mg_area::tileset(&game, tileset) else { continue };
        if !set.general.has_height_transition || tileset.to_string() == "tti01" {
            continue;
        }
        let spec = AreaSpec { name: format!("p {tileset}"), tileset, width: 8, height: 8 };
        let Ok(area) = add_area(&mut m, &game, &spec, &mut rng) else { continue };
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap().root;
        let index = TileIndex::new(&set);
        let rules = Rules::new(&index, &set);
        let Some(mut g) = mg_area::terrain::grid(&are, &index) else { continue };
        tried += 1;
        // Corners 3 to 5 each way, clear of the area's border.
        let rect: Vec<(u32, u32)> = (3..=5).flat_map(|y| (3..=5).map(move |x| (x, y))).collect();
        let mut refused = 0;
        for &(x, y) in &rect {
            match g.raise(&index, &rules, x, y, true) {
                Some(s) => drop(g.apply(&index, s, &mut rng)),
                None => refused += 1,
            }
        }
        let corners = || (0..=8).flat_map(|y| (0..=8).map(move |x| (x, y)));
        let plateau = corners()
            .all(|(x, y)| g.lattice.corner(x, y).height == i32::from(rect.contains(&(x, y))));
        let seams = mg_tiles::seams(&index, 8, 8, &g.tiles);
        let seams = seams.area.len() + seams.groups.len();
        if refused > 0 || !plateau || seams > 0 {
            wrong.push(format!("{tileset}: {refused} refused, plateau {plateau}, {seams} seams"));
        }
    }
    assert!(tried >= 10, "{tried} tilesets with heights");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Shift Height with Keep connections (BR94) on every shipped tileset
/// with heights: a block of cells raised a step gives the lattice the
/// corner-by-corner raise gives (the plateau above), with the cells' own
/// tiles kept and no seams; Flatten Tiles (BR93) on the same cells at 0
/// takes the area back to flat ground, moving no corner outside them.
#[test]
fn keep_connections_on_a_rectangle_is_the_plateau() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_resman::GameInstall;

    use mg_tiles::paint::Rules;

    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Plateau", &mut rng).unwrap();
    let (mut tried, mut wrong) = (0, Vec::new());
    for tileset in game.resman.list(ResType::SET) {
        let Ok(set) = mg_area::tileset(&game, tileset) else { continue };
        if !set.general.has_height_transition || tileset.to_string() == "tti01" {
            continue;
        }
        let spec = AreaSpec { name: format!("k {tileset}"), tileset, width: 8, height: 8 };
        let Ok(area) = add_area(&mut m, &game, &spec, &mut rng) else { continue };
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap().root;
        let index = TileIndex::new(&set);
        let rules = Rules::new(&index, &set);
        let Some(g) = mg_area::terrain::grid(&are, &index) else { continue };
        tried += 1;
        // The plateau, corner by corner (corners 3 to 5 each way).
        let mut plateau = g.clone();
        for y in 3..=5 {
            for x in 3..=5 {
                if let Some(s) = plateau.raise(&index, &rules, x, y, true) {
                    plateau.apply(&index, s, &mut rng);
                }
            }
        }
        // The same block of cells, raised at once.
        let cells = [(3, 3), (4, 3), (3, 4), (4, 4)];
        let Some(s) = g.shift_heights(&index, &rules, &cells, 1) else {
            wrong.push(format!("{tileset}: Keep connections refused at {:?}", g.blocked()));
            continue;
        };
        if s.lattice != plateau.lattice {
            wrong.push(format!("{tileset}: Keep connections is not the plateau"));
            continue;
        }
        let mut kept = g.clone();
        kept.apply(&index, s, &mut rng);
        let seams = mg_tiles::seams(&index, 8, 8, &kept.tiles);
        let seams = seams.area.len() + seams.groups.len();
        if seams > 0 {
            wrong.push(format!("{tileset}: {seams} seams after Keep connections"));
        }
        // Flattened back to 0: flat ground again.
        let f = kept.flatten(&index, &rules, &cells, 0);
        match f.stroke {
            Some(s) if s.lattice == g.lattice => {}
            Some(_) => wrong.push(format!("{tileset}: Flatten did not take the plateau back")),
            None => wrong.push(format!("{tileset}: Flatten refused: {:?}", f.why)),
        }
    }
    assert!(tried >= 10, "{tried} tilesets with heights");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Change Tileset (`mg_area::retile`): a rural area with a plateau and a
/// road, laid in every shipped tileset. Each new layout is the new
/// tileset's tiles, fitted with no seams, as many as the area has; laid
/// in its own tileset again, nothing of the layout is lost.
#[test]
fn an_area_s_layout_is_laid_in_another_tileset() {
    use mg_area::retile::{Mapping, Set, retile};
    use mg_core::ResRef;
    use mg_edit::Edit;
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_resman::GameInstall;

    use mg_tiles::paint::Rules;

    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(&game, "Retile", &mut rng).unwrap();
    let rural = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Field".into(), tileset: rural, width: 8, height: 8 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    let set = mg_area::tileset(&game, rural).unwrap();
    let index = TileIndex::new(&set);
    let rules = Rules::new(&index, &set);
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let mut g = mg_area::terrain::grid(&are.root, &index).unwrap();
    // A plateau, and a road across the area's middle row.
    for (x, y) in (3..=5).flat_map(|y| (3..=5).map(move |x| (x, y))) {
        if let Some(s) = g.raise(&index, &rules, x, y, true) {
            g.apply(&index, s, &mut rng);
        }
    }
    // Trees and water in two corners of it.
    for (name, at) in [("trees", (7, 6)), ("water", (1, 6))] {
        let t = index.terrain(name).unwrap_or_else(|| panic!("ttr01's {name}"));
        if let Some(s) = g.paint(&index, &rules, at.0, at.1, t) {
            g.apply(&index, s, &mut rng);
        }
    }
    let road = index.crosser("road").expect("ttr01's road");
    let edges: Vec<_> = (0..7).map(|x| ((x, 1), mg_tiles::EAST)).collect();
    let (stroke, _) = g.lay_crosser(&index, &edges, &[], road);
    g.apply(&index, stroke.expect("the road laid"), &mut rng);
    let list = are.root.list_mut("Tile_List").unwrap();
    for (i, p) in g.tiles.iter().enumerate() {
        list[i].set("Tile_ID", mg_gff::Value::Int(p.tile as i32));
        list[i].set("Tile_Orientation", mg_gff::Value::Int(i32::from(p.orientation)));
        list[i].set("Tile_Height", mg_gff::Value::Int(p.height));
    }
    let git = m.gff(&git_key).unwrap().map(|g| g.root).unwrap_or_default();
    let old = Set { resref: rural, set: &set, index: &index };
    let none = |_: ResRef| None;
    let (mut tried, mut wrong) = (0, Vec::new());
    for tileset in game.resman.list(ResType::SET) {
        let Ok(new_set) = mg_area::tileset(&game, tileset) else { continue };
        let new_index = TileIndex::new(&new_set);
        let new = Set { resref: tileset, set: &new_set, index: &new_index };
        let Some(mapping) = Mapping::of(&old, &new, &are.root) else { continue };
        let Some(r) =
            retile(&game, are_key, git_key, &are.root, &git, &old, &new, &mapping, &none, &mut rng)
        else {
            continue;
        };
        tried += 1;
        let field = |label: &str| {
            r.edits.iter().find_map(|e| match e {
                Edit::SetField { label: l, value: Some(v), .. } if l == label => Some(v.clone()),
                _ => None,
            })
        };
        let Some(mg_gff::Value::List(tiles)) = field("Tile_List") else { panic!("no tiles") };
        let placed: Vec<mg_tiles::Placement> = tiles
            .iter()
            .map(|t| mg_tiles::Placement {
                tile: t.integer("Tile_ID").unwrap() as u32,
                orientation: t.integer("Tile_Orientation").unwrap() as u8,
                height: t.integer("Tile_Height").unwrap() as i32,
            })
            .collect();
        let foreign = placed.iter().filter(|p| new_index.cell(**p).is_none()).count();
        let seams = mg_tiles::seams(&new_index, 8, 8, &placed);
        let seams = seams.area.len() + seams.groups.len();
        let same_set = field("Tileset") == Some(mg_gff::Value::resref(tileset));
        if placed.len() != 64 || foreign > 0 || seams > 0 || !same_set {
            wrong.push(format!(
                "{tileset}: {} tiles, {foreign} not its own, {seams} seams",
                placed.len()
            ));
        }
        if tileset == rural {
            let terrains: Vec<&str> = mapping.terrains.iter().map(|(o, _)| o.as_str()).collect();
            assert!(terrains.contains(&"trees") && terrains.contains(&"water"), "{terrains:?}");
            assert!(mapping.terrains.iter().all(|(o, n)| o == n), "{mapping:?}");
            assert_eq!(mapping.crossers, [("road".to_string(), Some("road".to_string()))]);
        }
        if tileset == rural && (r.corners_missed > 0 || r.crossers_missed > 0) {
            wrong.push(format!(
                "ttr01 again: {} corners and {} crossers lost",
                r.corners_missed, r.crossers_missed
            ));
        }
        eprintln!(
            "{tileset}: {} corners and {} crosser edges not laid; {:?} {:?}",
            r.corners_missed, r.crossers_missed, mapping.terrains, mapping.crossers
        );
    }
    assert!(tried >= 15, "{tried} tilesets");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Shift Height and an area transition as Aurora draws one along an
/// area's north edge (standing at its first point, on the edge, at
/// height 0; its points on the ground, `OUTLINE_LIFT` up, by their
/// `PointZ`), and one across the edge of a selection: shifted, the
/// selected north row two steps up and then the whole area three down,
/// each stays on the ground the game finds under it (Verify's
/// `transition-hidden` says nothing of either); one point left on a tile
/// not shifted stays on its ground.
#[test]
fn a_shifted_area_s_transitions_stay_on_the_ground() {
    use mg_gff::Value;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let game = crate::shared_game::open_install(&mg_resman::GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Shift", &mut rng).unwrap();
    let tileset = mg_core::ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Shift".into(), tileset, width: 4, height: 4 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let flat = are.root.list("Tile_List").unwrap()[5].integer("Tile_ID").unwrap();
    for t in are.root.list_mut("Tile_List").unwrap() {
        t.set("Tile_ID", Value::Int(flat as i32));
        t.set("Tile_Orientation", Value::Int(0));
        t.set("Tile_Height", Value::Int(0));
    }
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let bp = game.resman.get_named("newtransition", ResType::UTT).expect("newtransition");
    let bp = Gff::read(&bp).unwrap().root;
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let lift = mg_module::instances::OUTLINE_LIFT;
    // Counterclockwise, as Aurora saves one. On the north edge, (12, 40)
    // to (18, 38): on tile 13 (row 3) alone. Across rows 2 and 3, (25, 27)
    // to (28, 33), standing on row 2.
    let trigger = |at: [f32; 2], points: &[[f32; 2]]| {
        let outline: Vec<[f32; 3]> = points.iter().map(|p| [p[0], p[1], lift]).collect();
        let at = Placement { position: [at[0], at[1], 0.0], rotation: 0.0 };
        instance(&placing, ResType::UTT, &bp, at, &outline).unwrap()
    };
    let edge = trigger([12.0, 40.0], &[[0.0, 0.0], [0.0, -2.0], [6.0, -2.0], [6.0, 0.0]]);
    let across = trigger([25.0, 27.0], &[[0.0, 0.0], [3.0, 0.0], [3.0, 6.0], [0.0, 6.0]]);
    git.root.set("TriggerList", Value::List(vec![edge, across]));
    let set = mg_area::tileset(&game, tileset).unwrap();
    let walkable = mg_module::ground::walkable_materials(&game.resman);
    let ground = |are: &mg_gff::Struct| {
        let mut kept = Default::default();
        mg_module::ground::AreaGround::new(&game.resman, are, &set, walkable.as_deref(), &mut kept)
    };
    let hidden = |are: &mg_gff::Struct, git: &mg_gff::Struct| -> Vec<String> {
        let g = ground(are);
        let list = git.list("TriggerList").unwrap();
        list.iter()
            .enumerate()
            .filter_map(|(i, t)| {
                mg_module::doctor::hidden_transition(t, Some(&g)).map(|h| format!("{i}: {h:?}"))
            })
            .collect()
    };
    assert_eq!(hidden(&are.root, &git.root), Vec::<String>::new(), "on the ground at first");
    m.set_gff(are_key, &are).unwrap();
    m.set_gff(git_key, &git).unwrap();
    let mut ws = mg_edit::Workspace::new(m);
    let step = set.general.transition;
    for (tiles, by) in [(Some(vec![12, 13, 14, 15]), 2), (None, -3)] {
        let are = ws.doc(&are_key).unwrap().root.clone();
        let git = ws.doc(&git_key).unwrap().root.clone();
        let files =
            mg_area::edit::AreaFiles { are: are_key, are_root: &are, git: git_key, git_root: &git };
        let edits = mg_area::edit::shift_height_edits(&files, step, tiles.as_deref(), by).unwrap();
        ws.apply(mg_edit::Command::new("Shift Height", edits)).unwrap();
        let are = ws.doc(&are_key).unwrap().root.clone();
        let git = ws.doc(&git_key).unwrap().root.clone();
        assert_eq!(hidden(&are, &git), Vec::<String>::new(), "shifted {by}: {tiles:?}");
        // Each point at its own tile's ground, lifted as Aurora lifts it.
        let g = ground(&are);
        for t in git.list("TriggerList").unwrap() {
            let f = |s: &mg_gff::Struct, l: &str| s.float(l).unwrap();
            for p in t.list("Geometry").unwrap() {
                let (x, y) =
                    (f(t, "XPosition") + f(p, "PointX"), f(t, "YPosition") + f(p, "PointY"));
                let z = f(t, "ZPosition") + f(p, "PointZ");
                let under = g.height(x.min(39.99), y.min(39.99), z).expect("ground under it");
                assert!((z - under - lift).abs() < 1e-3, "({x}, {y}) at {z}, its ground {under}");
            }
        }
    }
}

/// Fill Tiles (BR96) on the shipped tilesets (every third on an everyday
/// run): each terrain filled over a whole new area, the outer corners
/// too (FI-7 A), leaves no seams, every tile filled or kept (FI-6 B); a
/// tile of the area repeated over it, where its sides match (FI-4 A),
/// leaves no seams either, and each tile filled is that tile.
#[test]
fn fill_tiles_leaves_no_seams() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_resman::GameInstall;
    use mg_rules::GameData;
    use mg_tiles::paint::{Grid, Rules};

    let root = corpus!();
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(&game, "Fill", &mut rng).unwrap();
    let (mut tried, mut fills, mut wrong) = (0, 0, Vec::new());
    let tilesets = mg_testkit::sweep(game.resman.list(ResType::SET), 3);
    let total = game.resman.list(ResType::SET).len();
    let side = 10;
    let all: Vec<(u32, u32)> = (0..side).flat_map(|y| (0..side).map(move |x| (x, y))).collect();
    for tileset in tilesets {
        let Ok(set) = mg_area::tileset(&game, tileset) else { continue };
        let spec = AreaSpec { name: format!("f {tileset}"), tileset, width: side, height: side };
        let Ok(area) = add_area(&mut m, &game, &spec, &mut rng) else { continue };
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap().root;
        let index = TileIndex::new(&set);
        let rules = Rules::new(&index, &set);
        let Some(g) = mg_area::terrain::grid(&are, &index) else { continue };
        tried += 1;
        let after = |changes: &[((u32, u32), Placement)]| {
            let mut tiles = g.tiles.clone();
            for &((x, y), p) in changes {
                tiles[(y * side + x) as usize] = p;
            }
            tiles
        };
        let seams = |tiles: &[Placement]| {
            let s = mg_tiles::seams(&index, side, side, tiles);
            s.area.len() + s.groups.len()
        };
        let was = seams(&g.tiles);
        for terrain in &set.terrains {
            let Some(t) = index.terrain(&terrain.name) else { continue };
            let f = g.fill_terrain(&index, &rules, &all, t, &mut rng);
            fills += 1;
            let tiles = after(&f.changes);
            let n = seams(&tiles);
            if n > was || f.filled.len() + f.kept.len() != all.len() {
                wrong.push(format!("{tileset} {}: {n} seams (was {was}), {f:?}", terrain.name));
            }
            if Grid::new(&index, side, side, tiles).is_none() {
                wrong.push(format!("{tileset} {}: a tile the tileset has not", terrain.name));
            }
        }
        let p = g.tile(side / 2, side / 2);
        if let Ok(f) = g.fill_block(&index, &all, &[((0, 0), Some(p))], &mut rng) {
            fills += 1;
            let tiles = after(&f.changes);
            let n = seams(&tiles);
            let other =
                f.filled.iter().any(|&(x, y)| tiles[(y * side + x) as usize].tile != p.tile);
            if n > was || other {
                wrong.push(format!(
                    "{tileset} tile {}: {n} seams (was {was}), other {other}",
                    p.tile
                ));
            }
        }
    }
    assert!(tried >= mg_testkit::at_least(total, 3), "{tried} of {total} tilesets");
    eprintln!("{tried} tilesets, {fills} fills");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
