//! Painted terrain, in the engine: an area painted with Moonglow's brushes
//! (`mg_tiles::paint`, written by `mg_area::terrain`) loads in `nwserver`
//! with the ground where the strokes put it: a corner raised twice stands
//! two height steps up (the corners around it one), a pond painted with
//! four water corners is not grass, and a placed tile group's doors are
//! there. A tile's own `Tile_Height` (Tile Properties' Height) stands it
//! that many steps up or down, whatever its neighbors'.

use std::time::Duration;

use mg_area::terrain::{Brush, TilesetPalette, door_edits, grid, tile_edits};
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Workspace};
use mg_gff::Gff;
use mg_module::ModuleLocation;
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_resman::{GameInstall, ResKey};
use mg_schema::{StructExt, ifo};
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};
use mg_tiles::TileIndex;
use mg_tiles::paint::{Grid, Rules, Stroke};

use crate::common;
use common::compile;

fn r(s: &str) -> ResRef {
    ResRef::from_str(s).unwrap()
}

#[test]
fn painted_terrain_stands_where_the_engine_puts_it() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_terrain");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(&game, "Painted", &mut rng).unwrap();
    let spec = AreaSpec { name: "Painted".into(), tileset: r("ttr01"), width: 6, height: 6 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    let set = mg_area::tileset(&game, r("ttr01")).unwrap();
    let index = TileIndex::new(&set);
    let rules = Rules::new(&index, &set);
    let palette = TilesetPalette::read(&game, r("ttr01"), &set, &index);
    let water = index.terrain("Water").unwrap();
    let Some(Brush::Group(barn)) = palette.brush("Barn 1 2x2") else { panic!("no barn") };

    // The strokes, each one command as the viewer makes them.
    let mut ws = Workspace::new(m);
    enum Do {
        Raise(u32, u32),
        Water(u32, u32),
        Barn(u32, u32),
    }
    let strokes = [
        Do::Raise(4, 4),
        Do::Raise(4, 4),
        Do::Water(1, 4),
        Do::Water(2, 4),
        Do::Water(1, 5),
        Do::Water(2, 5),
        Do::Barn(0, 0),
    ];
    let stroke = |g: &Grid, d: &Do| -> Option<Stroke> {
        match *d {
            Do::Raise(x, y) => g.raise(&index, &rules, x, y, true),
            Do::Water(x, y) => g.paint(&index, &rules, x, y, water),
            Do::Barn(x, y) => g.place_group(&index, &set.groups[barn], x, y, 0),
        }
    };
    let read = |r: ResRef| {
        let data = game.resman.get(&ResKey::new(r, ResType::UTD)).ok()?;
        Gff::read(&data).ok().map(|g| g.root)
    };
    for (i, d) in strokes.iter().enumerate() {
        let label = format!("Stroke {i}");
        let are = ws.doc(&are_key).unwrap().root.clone();
        let git = ws.doc(&git_key).unwrap().root.clone();
        let mut g = grid(&are, &index).unwrap();
        let before = g.clone();
        let s = stroke(&g, d).unwrap_or_else(|| panic!("{label}: refused"));
        let changes = g.apply(&index, s, &mut rng);
        let mut edits = tile_edits(are_key, &are, &set, &changes, &mut || [0, 0, 0]);
        let old = |(x, y): (u32, u32)| before.tile(x, y);
        let step = set.general.transition;
        edits.extend(door_edits(&game, git_key, &git, &set, step, &old, &changes, &read));
        ws.apply(Command::new(label, edits)).unwrap();
    }
    ws.flush().unwrap();
    let mut m = ws.module;
    let tag = m
        .gff(&are_key)
        .unwrap()
        .unwrap()
        .root
        .string("Tag")
        .map(|t| String::from_utf8_lossy(t).into_owned())
        .unwrap();

    let probe = format!(
        r#"
string F(float f) {{ return FloatToString(f, 0, 2); }}

void main()
{{
    object a = GetObjectByTag("{tag}");
    WriteTimestampedLogEntry("MG_AT top|" + F(GetGroundHeight(Location(a, Vector(40.0, 40.0, 0.0), 0.0))));
    WriteTimestampedLogEntry("MG_AT ring|" + F(GetGroundHeight(Location(a, Vector(30.0, 30.0, 0.0), 0.0))));
    WriteTimestampedLogEntry("MG_AT flat|" + F(GetGroundHeight(Location(a, Vector(55.0, 15.0, 0.0), 0.0))));
    WriteTimestampedLogEntry("MG_AT pond|" + IntToString(GetSurfaceMaterial(Location(a, Vector(15.0, 45.0, 0.0), 0.0))));
    WriteTimestampedLogEntry("MG_AT grass|" + IntToString(GetSurfaceMaterial(Location(a, Vector(55.0, 15.0, 0.0), 0.0))));
    int n;
    for (n = 0; n < 3; n++)
    {{
        object d = GetObjectByTag("Barn1Door", n);
        vector v = GetPosition(d);
        WriteTimestampedLogEntry("MG_AT door|" + IntToString(GetIsObjectValid(d)) + "|" + F(v.x) + "|" + F(v.y));
    }}
    WriteTimestampedLogEntry("MG_DONE");
}}
"#
    );
    let ncs = compile(&dir, "mg_probe", &probe);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), ncs);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_painted.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_painted", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let got = run.values("MG_AT");
    // Two steps of 5 m up at the top, one around it, none far away; grass
    // (surfacemat.2da row 3) on flat ground and not in the pond (deep
    // water has no walkmesh face); the barn's two doors, on the hooks of
    // tiles 144 and 146 (as Aurora placed them, `aurora_terrain.rs`).
    let want = [
        "top|10.00",
        "ring|5.00",
        "flat|0.00",
        "grass|3",
        "door|1|3.21|13.49",
        "door|1|16.80|13.50",
        "door|0|0.00|0.00",
    ];
    for e in want {
        assert!(
            got.contains(&e.to_string()),
            "expected {e}; the engine reported:\n{}",
            got.join("\n")
        );
    }
    assert!(!got.contains(&"pond|3".to_string()), "the pond is grass:\n{}", got.join("\n"));
}

/// A tile's `Tile_Height`, set alone (Tile Properties' Height): the engine
/// stands the tile's ground at `Tile_Height` × the tileset's height step,
/// whatever its neighbors' heights: below 0 (-1, -3) and far above what
/// the game's areas have (up to 1000 steps, 5 km), its walkmesh with it.
#[test]
fn a_tile_s_own_height_stands_where_the_engine_puts_it() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_tile_height");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Heights", &mut rng).unwrap();
    let spec = AreaSpec { name: "Heights".into(), tileset: r("ttr01"), width: 4, height: 4 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let are_key = ResKey::new(area, ResType::ARE);
    // One flat grass tile in every probed cell, each at its own height.
    let heights: [((u32, u32), i32); 8] = [
        ((0, 0), -1),
        ((1, 0), -3),
        ((2, 0), 2),
        ((3, 0), 19),
        ((0, 2), 50),
        ((1, 2), 255),
        ((2, 2), 1000),
        ((3, 3), 0),
    ];
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let flat = are.root.list("Tile_List").unwrap()[5].integer("Tile_ID").unwrap();
    for &((x, y), h) in &heights {
        let t = &mut are.root.list_mut("Tile_List").unwrap()[(y * 4 + x) as usize];
        t.set("Tile_ID", mg_gff::Value::Int(flat as i32));
        t.set("Tile_Orientation", mg_gff::Value::Int(0));
        t.set("Tile_Height", mg_gff::Value::Int(h));
    }
    m.set_gff(are_key, &are).unwrap();
    let tag = are.root.string("Tag").map(|t| String::from_utf8_lossy(t).into_owned()).unwrap();
    let mut lines = String::new();
    for &((x, y), h) in &heights {
        let (cx, cy) = (x as f32 * 10.0 + 5.0, y as f32 * 10.0 + 5.0);
        let at = format!("Location(a, Vector({cx:.1}, {cy:.1}, 0.0), 0.0)");
        lines += &format!(
            "    WriteTimestampedLogEntry(\"MG_AT {h}|\" + F(GetGroundHeight({at})) + \"|\" + \
             IntToString(GetSurfaceMaterial({at})));\n"
        );
    }
    let probe = format!(
        "string F(float f) {{ return FloatToString(f, 0, 2); }}\n\nvoid main()\n{{\n    object a \
         = GetObjectByTag(\"{tag}\");\n{lines}    WriteTimestampedLogEntry(\"MG_DONE\");\n}}\n"
    );
    let ncs = compile(&dir, "mg_probe", &probe);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), ncs);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_heights.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_heights", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let got = run.values("MG_AT");
    // Each tile's ground `Tile_Height` × 5 m (Rural's step), walkable
    // grass (surfacemat.2da row 3): below 0, and far above the 19 steps
    // the game's own areas reach, as well as between.
    for &(_, h) in &heights {
        let want = format!("{h}|{:.2}|3", h as f32 * 5.0);
        assert!(got.contains(&want), "expected {want}; the engine reported:\n{}", got.join("\n"));
    }
}

/// Shift Height on a whole area (`mg_area::edit::shift_height_edits`, the
/// area editor's command): three steps up, a creature, a waypoint and a
/// placeable with it. The server loads the area with its ground 15 m up
/// (Rural's step is 5 m) and the three standing on it, where the shifted
/// files put them.
#[test]
fn a_shifted_area_stands_where_the_engine_puts_it() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_shift_height");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Shifted", &mut rng).unwrap();
    let spec = AreaSpec { name: "Shifted".into(), tileset: r("ttr01"), width: 4, height: 4 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    // Flat grass everywhere (as tile 5 is), at 0.
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let flat = are.root.list("Tile_List").unwrap()[5].integer("Tile_ID").unwrap();
    for t in are.root.list_mut("Tile_List").unwrap() {
        t.set("Tile_ID", mg_gff::Value::Int(flat as i32));
        t.set("Tile_Orientation", mg_gff::Value::Int(0));
        t.set("Tile_Height", mg_gff::Value::Int(0));
    }
    m.set_gff(are_key, &are).unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let blueprint = |name: &str, t: ResType| {
        Gff::read(&game.resman.get_named(name, t).expect("the blueprint")).unwrap().root
    };
    let mut put = |list: &str, name: &str, t: ResType, at: [f32; 3], tag: &str| {
        let at = Placement { position: at, rotation: 0.0 };
        let mut s = instance(&placing, t, &blueprint(name, t), at, &[]).unwrap();
        s.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
        let mut items = git.root.list(list).map(<[_]>::to_vec).unwrap_or_default();
        items.push(s);
        git.root.set(list, mg_gff::Value::List(items));
    };
    put("Creature List", "nw_badger", ResType::UTC, [15.0, 15.0, 0.0], "MG_CREATURE");
    put("WaypointList", "nw_waypoint001", ResType::UTW, [25.0, 15.0, 0.0], "MG_WAYPOINT");
    put("Placeable List", "plc_armoire", ResType::UTP, [25.0, 25.0, 0.0], "MG_PLACEABLE");
    m.set_gff(git_key, &git).unwrap();
    // The shift, as the command makes it.
    let files = mg_area::edit::AreaFiles {
        are: are_key,
        are_root: &are.root,
        git: git_key,
        git_root: &git.root,
    };
    let edits = mg_area::edit::shift_height_edits(&files, 5.0, None, 3).unwrap();
    let mut ws = Workspace::new(m);
    ws.apply(Command::new("Shift Height", edits)).unwrap();
    let mut m = ws.snapshot().unwrap();
    let tag = are.root.string("Tag").map(|t| String::from_utf8_lossy(t).into_owned()).unwrap();
    let probe = format!(
        "string F(float f) {{ return FloatToString(f, 0, 2); }}\n\
         void Say(string tag) {{ object o = GetObjectByTag(tag);\n\
         WriteTimestampedLogEntry(\"MG_AT \" + tag + \"|\" + F(GetPosition(o).z) + \"|\" + \
         F(GetGroundHeight(GetLocation(o)))); }}\n\
         void main()\n{{\n    object a = GetObjectByTag(\"{tag}\");\n\
         WriteTimestampedLogEntry(\"MG_AT ground|\" + \
         F(GetGroundHeight(Location(a, Vector(5.0, 35.0, 0.0), 0.0))));\n\
         Say(\"MG_CREATURE\"); Say(\"MG_WAYPOINT\"); Say(\"MG_PLACEABLE\");\n\
         WriteTimestampedLogEntry(\"MG_DONE\");\n}}\n"
    );
    let ncs = compile(&dir, "mg_probe", &probe);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), ncs);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_shifted.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_shifted", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let got = run.values("MG_AT");
    for want in [
        "ground|15.00",
        "MG_CREATURE|15.00|15.00",
        "MG_WAYPOINT|15.00|15.00",
        "MG_PLACEABLE|15.00|15.00",
    ] {
        assert!(
            got.iter().any(|g| g == want),
            "expected {want}; the engine reported:\n{}",
            got.join("\n")
        );
    }
}

/// With group tiles freed (Options › Area), a stroke over one tile of a
/// placed group gives that tile the terrain tile that fits it, and the
/// group's door on it goes with it; the door on the group's tile left as
/// it was stays. In the engine: the one door left, where it was.
#[test]
fn a_freed_group_tile_takes_its_door_with_it() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_freed_group");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(&game, "Freed", &mut rng).unwrap();
    let spec = AreaSpec { name: "Freed".into(), tileset: r("ttr01"), width: 6, height: 6 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    let set = mg_area::tileset(&game, r("ttr01")).unwrap();
    let index = TileIndex::new(&set);
    let rules = Rules::new(&index, &set);
    let palette = TilesetPalette::read(&game, r("ttr01"), &set, &index);
    let Some(Brush::Group(barn)) = palette.brush("Barn 1 2x2") else { panic!("no barn") };
    let read = |r: ResRef| {
        let data = game.resman.get(&ResKey::new(r, ResType::UTD)).ok()?;
        Gff::read(&data).ok().map(|g| g.root)
    };
    let mut ws = Workspace::new(m);
    // The barn at (0, 0); then, the groups freed, the corner between its
    // tile (1, 1) and the tiles beyond it raised.
    for i in 0..2 {
        let are = ws.doc(&are_key).unwrap().root.clone();
        let git = ws.doc(&git_key).unwrap().root.clone();
        let mut g = grid(&are, &index).unwrap();
        g.free_groups = i == 1;
        let before = g.clone();
        let s = if i == 0 {
            g.place_group(&index, &set.groups[barn], 0, 0, 0)
        } else {
            g.raise(&index, &rules, 2, 2, true)
        };
        let changes = g.apply(&index, s.expect("the stroke"), &mut rng);
        let mut edits = tile_edits(are_key, &are, &set, &changes, &mut || [0, 0, 0]);
        let old = |(x, y): (u32, u32)| before.tile(x, y);
        let step = set.general.transition;
        edits.extend(door_edits(&game, git_key, &git, &set, step, &old, &changes, &read));
        ws.apply(Command::new(format!("Stroke {i}"), edits)).unwrap();
    }
    ws.flush().unwrap();
    let mut m = ws.module;
    let are = m.gff(&are_key).unwrap().unwrap();
    let tiles: Vec<i64> = are.root.list("Tile_List").unwrap()[..14]
        .iter()
        .filter_map(|t| t.integer("Tile_ID"))
        .collect();
    let git = m.gff(&git_key).unwrap().unwrap();
    let doors = git.root.list("Door List").map_or(0, <[mg_gff::Struct]>::len);
    let tag = are.root.string("Tag").map(|t| String::from_utf8_lossy(t).into_owned()).unwrap();
    let probe = format!(
        r#"
string F(float f) {{ return FloatToString(f, 0, 2); }}

void main()
{{
    object a = GetObjectByTag("{tag}");
    object o = GetFirstObjectInArea(a);
    while (GetIsObjectValid(o))
    {{
        if (GetObjectType(o) == OBJECT_TYPE_DOOR)
        {{
            vector v = GetPosition(o);
            WriteTimestampedLogEntry("MG_DOOR " + GetTag(o) + "|" + F(v.x) + "|" + F(v.y));
        }}
        o = GetNextObjectInArea(a);
    }}
    WriteTimestampedLogEntry("MG_DONE");
}}
"#
    );
    let ncs = compile(&dir, "mg_probe", &probe);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), ncs);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_freed.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_freed", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    // The barn's tiles 144 to 147 but (1, 1), 146 once, now a terrain
    // tile; its door gone with it, tile 144's (as in the first test) left.
    assert_eq!(&tiles[..2], [145, 147], "the barn's far row");
    assert_eq!(tiles[6], 144, "the barn's tile left as it was");
    assert!(!(144..=147).contains(&tiles[7]), "the freed tile is terrain: {tiles:?}");
    assert_eq!(doors, 1, "one door in the GIT");
    assert_eq!(run.values("MG_DOOR"), ["Barn1Door|3.21|13.49"], "{}", run.log);
}
