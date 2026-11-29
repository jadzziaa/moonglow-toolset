//! Where creatures may walk, by the server's own reading: Moonglow's
//! [`mg_area::walk::Walkable`] (what a game client asks to stop its
//! character at walls as it drives it by the keys) against the engine.
//!
//! Two areas of one module:
//!
//! - **Tiles**, 6 × 6 of Rural's own random tiles (rocks, trees, water):
//!   at a grid of points over the area, `GetSurfaceMaterial` and
//!   `GetGroundHeight` (the tile walkmesh's face there and its height, -6
//!   off the area) against [`Walkable::point`]'s material and height; and a
//!   creature jumped (`JumpToLocation`) onto points the query calls
//!   walkable and points it calls not: the engine puts a creature asked
//!   onto ground it may not stand on somewhere else, and leaves one where
//!   it may. A placeable of ours (a 4 m square of `Nonwalk`) and a locked
//!   door stand on it, to see whether the two calls see objects' walkmeshes
//!   (they don't: below).
//! - **Lanes**, on open ground (one tile walkable all over: the area's
//!   rocks and trees turn walkers aside where nothing of ours is, the note
//!   `visual-transforms-dont-move-walkmeshes-engine`), creatures walk
//!   (`ActionMoveToLocation`) lanes from y 13 to 37 across objects at
//!   y 25, the server's pathing the oracle: a walkmesh that keeps creatures
//!   out is gone round, never walked over. A placeable's 4 m square of
//!   `Nonwalk`; one of `Dirt` (a material that walks); one 2 m beside its
//!   lane; the game's generic door shut (and locked: a path goes through a
//!   door, which a walker opens, and stops at a locked one's face); and
//!   that door opened (`ActionOpenDoor`) before anyone walks. Jumps onto
//!   each object's spot as well, and onto the open door's leaf where each
//!   open state puts it.
//!
//! What the server can't say: where exactly a walk driven by the keys
//! stops, and with what normal it slides (a walker's path goes round what
//! it meets, and a creature keeps its own distance from walls: it stopped
//! 0.11 m before a locked door's face); nor how the server takes a client's
//! drive (`InputDriveControl`), which needs a client of its own.

use std::time::Duration;

use glam::Vec2;
use mg_area::walk::{Blocker, Walkable};
use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_mdl::walkmesh::DoorState;
use mg_module::ModuleLocation;
use mg_module::instances::{Placement, Placing, git_list, instance};
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_schema::{StructExt, ifo};
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

use crate::common::compile;
use crate::engine_placeable_walkmesh::{crosses, open_ground, path, r, square_made_of, walker};

/// The grid over the tiles' area: this many points a side, this far
/// apart, from this far in (off the 2 m and 10 m lines faces tend to have
/// edges on).
const GRID: usize = 82;
const SPACING: f32 = 0.73;
const FROM: f32 = 0.31;

/// The tiles' area's placeable (a 4 m square of `Nonwalk`) and door.
const TILES_PWK: [f32; 2] = [30.3, 30.3];
const TILES_DOOR: [f32; 2] = [20.3, 40.3];

/// The lanes: name, x (the object at y 25, the walker from y 13 to 37).
const LANES: [(&str, f32); 5] =
    [("pwk", 12.0), ("pwk_walk", 28.0), ("beside", 44.0), ("door_shut", 60.0), ("door_open", 76.0)];
const LANE_FROM: f32 = 13.0;
const LANE_TO: f32 = 37.0;
/// Where `beside`'s square stands: 4 m east of its lane (2 m clear).
const BESIDE: f32 = 48.0;

/// A point of the grid.
fn grid(i: usize) -> f32 {
    FROM + SPACING * i as f32
}

fn tile_area_objects(
    m: &mut mg_module::Module,
    game: &GameData,
    area: ResRef,
    objects: &[(ResType, Struct, [f32; 2])],
) {
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game, item: &items };
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    for (t, s, at) in objects {
        let (list, _) = git_list(*t).unwrap();
        let mut all = git.root.list(list).unwrap_or(&[]).to_vec();
        let at = Placement { position: [at[0], at[1], 0.0], rotation: 0.0 };
        all.push(instance(&placing, *t, s, at, &[]).unwrap());
        git.root.set(list, Value::List(all));
    }
    m.set_gff(git_key, &git).unwrap();
}

/// The script: the tiles' grid (`MG_G i|j|material|height`) and its
/// objects' spots (`MG_O`), the jumps (`MG_J k|x|y`, where each jumper
/// ended), the lanes' walkers (`MG_AT`, as `engine_placeable_walkmesh`'s)
/// and whether the open door is open (`MG_OPEN`).
fn probe(jumps: &[(&str, f32, f32)]) -> String {
    // (Each jump reported starts the next: on a fixed clock, a report came
    // after the next jump under a busy server.)
    let mut next = String::new();
    for (k, (area, x, y)) in jumps.iter().enumerate() {
        next += &format!(
            "    {}if (k == {k}) Jump(GetArea(GetObjectByTag(\"{area}\")), {k}, {x:.3}, {y:.3});\n",
            if k == 0 { "" } else { "else " }
        );
    }
    next += "    else DelayCommand(1.0, Log(\"MG_DONE\"));\n";
    let lanes: String = LANES
        .iter()
        .map(|(name, x)| {
            format!(
                "    DelayCommand(3.0, Walk(oLanes, \"{name}\", {x:.1}, {LANE_FROM:.1}, {LANE_TO:.1}));\n"
            )
        })
        .collect();
    format!(
        r#"
void Log(string s) {{ WriteTimestampedLogEntry(s); }}
string F(float f) {{ return FloatToString(f, 0, 3); }}
void Next(int k);

void Row(object oArea, int j)
{{
    float y = {FROM:.3} + {SPACING:.3} * IntToFloat(j);
    int i;
    for (i = 0; i < {GRID}; i++)
    {{
        float x = {FROM:.3} + {SPACING:.3} * IntToFloat(i);
        location l = Location(oArea, Vector(x, y, 0.0), 0.0);
        Log("MG_G " + IntToString(i) + "|" + IntToString(j) + "|"
            + IntToString(GetSurfaceMaterial(l)) + "|" + F(GetGroundHeight(l)));
    }}
    if (j + 1 < {GRID}) DelayCommand(0.05, Row(oArea, j + 1));
}}

void Spot(object oArea, string sName, float x, float y)
{{
    location l = Location(oArea, Vector(x, y, 0.0), 0.0);
    Log("MG_SPOT " + sName + "|" + IntToString(GetSurfaceMaterial(l)) + "|" + F(GetGroundHeight(l)));
}}

void Report(object o, int k)
{{
    vector v = GetPosition(o);
    Log("MG_LANDED " + IntToString(k) + "|" + F(v.x) + "|" + F(v.y));
    DelayCommand(0.1, Next(k + 1));
}}

void Jump(object oArea, int k, float x, float y)
{{
    object o = GetObjectByTag("MG_JUMPER_" + GetTag(oArea));
    if (!GetIsObjectValid(o)) Log("MG_NOJUMPER " + GetTag(oArea));
    AssignCommand(o, ClearAllActions());
    AssignCommand(o, JumpToLocation(Location(oArea, Vector(x, y, 0.0), 0.0)));
    DelayCommand(0.5, Report(o, k));
}}

void Next(int k)
{{
{next}}}

void Track(object o, string sLane, int n)
{{
    vector v = GetPosition(o);
    Log("MG_AT " + sLane + "|" + IntToString(n) + "|" + F(v.x) + "|" + F(v.y));
    if (n < 80) DelayCommand(0.5, Track(o, sLane, n + 1));
}}

void Walk(object oArea, string sLane, float x, float y0, float y1)
{{
    object o = CreateObject(OBJECT_TYPE_CREATURE, "mg_walker",
        Location(oArea, Vector(x, y0, 0.0), 90.0), FALSE, "MW_" + sLane);
    SetAILevel(o, AI_LEVEL_NORMAL);
    AssignCommand(o, ActionMoveToLocation(Location(oArea, Vector(x, y1, 0.0), 90.0)));
    Track(o, sLane, 0);
}}

void Jumper(object oArea, float x, float y)
{{
    object o = CreateObject(OBJECT_TYPE_CREATURE, "mg_walker",
        Location(oArea, Vector(x, y, 0.0), 0.0), FALSE, "MG_JUMPER_" + GetTag(oArea));
    SetAILevel(o, AI_LEVEL_NORMAL);
}}

void main()
{{
    object oTiles = GetArea(GetObjectByTag("MG_TILES_PWK"));
    object oLanes = GetArea(GetObjectByTag("MG_pwk"));
    Spot(oTiles, "pwk", {px:.3}, {py:.3});
    Spot(oTiles, "door", {dx:.3}, {dy:.3});
    Spot(oTiles, "off", -1.0, 30.0);
    Row(oTiles, 0);
    Jumper(oTiles, 1.0, 1.0);
    Jumper(oLanes, 100.0, 50.0);
    object oDoor = GetObjectByTag("MG_door_open");
    AssignCommand(oDoor, ActionOpenDoor(oDoor));
    DelayCommand(2.0, Log("MG_OPEN " + IntToString(GetIsOpen(oDoor))));
{lanes}    DelayCommand(8.0, Next(0));
}}
"#,
        px = TILES_PWK[0],
        py = TILES_PWK[1],
        dx = TILES_DOOR[0],
        dy = TILES_DOOR[1],
    )
}

/// The engine's ground and walkable ground against [`Walkable`]'s: at a
/// grid over random tiles, at jumps onto points it calls walkable and not,
/// and by walkers' paths across placeables' and doors' walkmeshes, a door
/// shut and open.
///
/// Read 2026-11-29: over 6,626 points of the grid the engine's height is
/// the query's at every one, and its material at all but the 94 on
/// `Nonwalk` faces, where `GetSurfaceMaterial` says 0 (the only material
/// there that doesn't walk); neither call sees a placeable's or a door's
/// walkmesh (the tile's ground under them). Every jump onto a point the
/// query calls walkable stays put, and every one onto a point it doesn't
/// is put 0.6 to 1.3 m off (40 and 36 of them; on the lanes, 2.1 m off the
/// squares and 0.85 off the shut door). The walkers go round both
/// squares, `Dirt` alike (so an object's walkmesh keeps creatures out
/// whatever its material), straight past the one beside, stop 0.11 m
/// short of the shut door's face (y 24.74, the query's wall at 24.85) and
/// walk through the open door; its leaf keeps creatures off where it
/// swung (`ActionOpenDoor`, no one opening it, opened it the second way,
/// `open2`: a jump onto that leaf is put 0.6 m off, one onto `open1`'s
/// stays). A step and a point over these tiles: 0.54 µs.
#[test]
fn walkable_ground_by_the_engine() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_walk_query");
    let mut game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut rng = fastrand::Rng::with_seed(29);
    let mut m = new_module(&game, "Walk Query", &mut rng).unwrap();
    let tiles_spec = AreaSpec { name: "Tiles".into(), tileset: r("ttr01"), width: 6, height: 6 };
    let tiles = add_area(&mut m, &game, &tiles_spec, &mut rng).unwrap();
    let lanes_spec = AreaSpec { name: "Lanes".into(), tileset: r("ttr01"), width: 12, height: 6 };
    let lanes = add_area(&mut m, &game, &lanes_spec, &mut rng).unwrap();
    open_ground(&mut m, &game, lanes);

    // placeables.2da rows 0 and 1: their models' walkmeshes replaced by a
    // 4 m square, of `Nonwalk` (7) and of `Dirt` (1).
    let table = game.table("placeables").unwrap();
    let model = |row: usize| table.get(row, "ModelName").unwrap().to_ascii_lowercase();
    let (nonwalk, dirt) = (0usize, 1usize);
    for (row, material) in [(nonwalk, 7), (dirt, 1)] {
        let pwk = ResKey::new(r(&model(row)), ResType::PWK);
        assert!(game.resman.contains(&pwk), "{pwk}: the game has one to replace");
        m.set(pwk, square_made_of(&model(row), [0.0, 0.0], 2.0, material));
    }
    let surfaces = game.table("surfacemat").unwrap();
    let walks = |m: u32| surfaces.get(m as usize, "Walk").is_some_and(|w| w == "1");
    assert!(!walks(7) && walks(1), "surfacemat.2da: Nonwalk doesn't walk, Dirt does");

    let barrel = Gff::read(&game.resman.get(&ResKey::new(r("plc_barrel"), ResType::UTP)).unwrap())
        .unwrap()
        .root;
    let placeable = |tag: &str, row: usize| {
        let mut s = barrel.clone();
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        s.set("Appearance", Value::Dword(row as u32));
        s.set("Static", Value::Byte(0));
        s.set("Useable", Value::Byte(0));
        s.set("Plot", Value::Byte(1));
        (ResType::UTP, s)
    };
    let door_utd =
        Gff::read(&game.resman.get(&ResKey::new(r("nw_door_ttr_01"), ResType::UTD)).unwrap())
            .unwrap()
            .root;
    let door = |tag: &str, locked: bool| {
        let mut s = door_utd.clone();
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        s.set("Plot", Value::Byte(1));
        if locked {
            s.set("Locked", Value::Byte(1));
            s.set("KeyRequired", Value::Byte(1));
            s.set("OpenLockDC", Value::Byte(250));
        }
        (ResType::UTD, s)
    };
    let with = |(t, s): (ResType, Struct), at: [f32; 2]| (t, s, at);
    tile_area_objects(
        &mut m,
        &game,
        tiles,
        &[
            with(placeable("MG_TILES_PWK", nonwalk), TILES_PWK),
            with(door("MG_TILES_DOOR", true), TILES_DOOR),
        ],
    );
    tile_area_objects(
        &mut m,
        &game,
        lanes,
        &[
            with(placeable("MG_pwk", nonwalk), [LANES[0].1, 25.0]),
            with(placeable("MG_pwk_walk", dirt), [LANES[1].1, 25.0]),
            with(placeable("MG_beside", nonwalk), [BESIDE, 25.0]),
            with(door("MG_door_shut", true), [LANES[3].1, 25.0]),
            with(door("MG_door_open", false), [LANES[4].1, 25.0]),
        ],
    );
    m.set_gff(ResKey::new(r("mg_walker"), ResType::UTC), &walker(&game)).unwrap();

    // Moonglow's query, of the module's areas as the module has them (its
    // walkmeshes over the game's).
    game.resman.add(
        mg_resman::priority::MODULE,
        mg_resman::MODULE_LABEL,
        mg_resman::LayerClass::Erf,
        m.container(),
    );
    let model_of = |area: ResRef| {
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
        let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
        let set = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).unwrap();
        mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&set))
    };
    let (tiles_model, lanes_model) = (model_of(tiles), model_of(lanes));
    let tiles_ground = mg_area::walk::Ground::new(&game, &tiles_model);
    let tiles_walk = Walkable::new(&game, &tiles_model);
    let lanes_ground = mg_area::walk::Ground::new(&game, &lanes_model);
    let mut lanes_walk = Walkable::new(&game, &lanes_model);
    assert_eq!(lanes_model.objects.len(), 5, "the lanes' objects");

    // The jumps: on the tiles, points the query calls walkable (a metre
    // clear of anything that isn't) and points it calls not, 3 m apart;
    // on the lanes, each object's spot and open ground.
    let spot = |p: Vec2| tiles_walk.point(&tiles_ground, p, 0.0);
    let clear = |p: Vec2| {
        (0..16).all(|k| {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 16.0).sin_cos();
            [0.5, 1.0].iter().all(|r| spot(p + Vec2::new(c, s) * *r).is_some_and(|s| s.walkable))
        })
    };
    let (mut on, mut off): (Vec<Vec2>, Vec<Vec2>) = (Vec::new(), Vec::new());
    for j in 2..GRID - 2 {
        for i in 2..GRID - 2 {
            let p = Vec2::new(grid(i), grid(j));
            let Some(s) = spot(p) else { continue };
            let far = |list: &[Vec2], by: f32| list.iter().all(|q| q.distance(p) > by);
            let every_third = i % 3 == 2 && j % 3 == 2;
            if s.walkable && every_third && on.len() < 40 && far(&on, 3.0) && clear(p) {
                on.push(p);
            } else if !s.walkable && s.object.is_none() && off.len() < 40 && far(&off, 2.0) {
                off.push(p);
            }
        }
    }
    eprintln!("jumps on the tiles: {} walkable, {} not", on.len(), off.len());
    assert!(on.len() >= 20 && off.len() >= 10, "{} {}", on.len(), off.len());
    let tiles_tag = "MG_TILES_PWK";
    let lanes_tag = "MG_pwk";
    let lane_jumps: [(&str, Vec2); 7] = [
        ("pwk", Vec2::new(LANES[0].1, 25.0)),
        ("pwk_walk", Vec2::new(LANES[1].1, 25.0)),
        ("ground", Vec2::new(LANES[0].1, 32.0)),
        ("beside", Vec2::new(BESIDE, 25.0)),
        ("door_shut", Vec2::new(LANES[3].1, 25.0)),
        ("door_open", Vec2::new(LANES[4].1, 25.0)),
        ("door_open_beside", Vec2::new(LANES[4].1 + 3.0, 25.0)),
    ];
    // And the opened door's leaf, opened one way and the other: the middle
    // of each state's walkmesh, where the object puts it.
    let open = (lanes_model.objects.iter())
        .position(|o| (o.position.truncate() - Vec2::new(LANES[4].1, 25.0)).length() < 0.1)
        .unwrap();
    let door_model = lanes_model.objects[open].preview.as_ref().unwrap().base.model.clone();
    let leaf = |state| {
        let w = mg_area::walk::Walkmesh::of_object(&game, &door_model, Some(state)).unwrap();
        let mid = (w.min + w.max) / 2.0;
        lanes_model.objects[open].transform().transform_point3(mid).truncate()
    };
    let leaves =
        [(DoorState::Open1, leaf(DoorState::Open1)), (DoorState::Open2, leaf(DoorState::Open2))];
    eprintln!("the open door's leaves: {leaves:?}");
    let mut jumps: Vec<(&str, f32, f32)> = Vec::new();
    jumps.extend(on.iter().chain(&off).map(|p| (tiles_tag, p.x, p.y)));
    jumps.extend(lane_jumps.iter().map(|(_, p)| (lanes_tag, p.x, p.y)));
    jumps.extend(leaves.iter().map(|(_, p)| (lanes_tag, p.x, p.y)));

    let probe = compile(&dir, "mg_probe", &probe(&jumps));
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), probe);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_walkq.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_walkq", "MG_DONE", Duration::from_secs(300)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);

    // 1. The grid: the engine's material and height against the query's,
    // away from the objects (which neither call sees: below).
    let fields = |v: &str| v.split('|').map(str::to_string).collect::<Vec<_>>();
    let objects_near = |p: Vec2| {
        [TILES_PWK, TILES_DOOR].iter().any(|o| (p - Vec2::from(*o)).abs().max_element() < 2.6)
    };
    let (mut points, mut same, mut nonwalk) = (0, 0, 0);
    let mut ours_by_material: std::collections::BTreeMap<u32, usize> = Default::default();
    for v in run.values("MG_G") {
        let f = fields(&v);
        let (i, j): (usize, usize) = (f[0].parse().unwrap(), f[1].parse().unwrap());
        let (material, height): (u32, f32) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let p = Vec2::new(grid(i), grid(j));
        if objects_near(p) {
            continue;
        }
        points += 1;
        let s = spot(p).unwrap_or_else(|| panic!("{p}: no ground of ours"));
        *ours_by_material.entry(s.material).or_default() += 1;
        assert!((s.height - height).abs() < 0.01, "{p}: the engine's height {height}, ours {s:?}");
        if s.material == material {
            same += 1;
        } else {
            // (The engine's `GetSurfaceMaterial` is 0 on a face that
            // doesn't walk.)
            assert!(
                material == 0 && !walks(s.material),
                "{p}: the engine's {material}, ours {s:?}"
            );
            nonwalk += 1;
        }
    }
    eprintln!(
        "grid: {points} points, {same} of the same material and {nonwalk} that don't walk \
         (the engine's 0), all at the same height; ours by material: {ours_by_material:?}"
    );
    assert!(points as f32 > 0.95 * (GRID * GRID) as f32, "{points} grid points logged");
    assert!(nonwalk >= 30 && same > 20 * nonwalk, "{same} {nonwalk}");
    let spots: std::collections::HashMap<String, (u32, f32)> = (run.values("MG_SPOT").iter())
        .map(|v| {
            let f = fields(v);
            (f[0].clone(), (f[1].parse().unwrap(), f[2].parse().unwrap()))
        })
        .collect();
    // Neither call sees an object's walkmesh: under the placeable and the
    // door, the tile's ground. Off the area, none (0 and -6).
    for (name, at) in [("pwk", TILES_PWK), ("door", TILES_DOOR)] {
        let s = spot(Vec2::from(at)).unwrap();
        eprintln!("{name}: the engine {:?}, ours {s:?}", spots[name]);
        assert!(s.object.is_some() && !s.walkable, "{name}: {s:?}");
        assert_eq!(spots[name].0, s.material, "{name}: the tile's own");
        assert!((spots[name].1 - s.height).abs() < 0.01, "{name}");
    }
    assert_eq!(spots["off"], (0, -6.0));
    assert_eq!(spot(Vec2::new(-1.0, 30.0)), None);

    // What a step costs over Rural's own tiles: a frame's step (7 cm) and
    // a point, all over the area.
    let start = std::time::Instant::now();
    let steps = 50_000;
    for k in 0..steps {
        let t = k as f32 * 0.37;
        let p = Vec2::new(1.0 + (t * 1.3) % 58.0, 1.0 + (t * 0.7) % 58.0);
        let to = p + Vec2::new(t.cos(), t.sin()) * 0.07;
        std::hint::black_box(tiles_walk.segment(&tiles_ground, p.extend(0.0), to));
        std::hint::black_box(tiles_walk.point(&tiles_ground, to, 0.0));
    }
    let each = start.elapsed().as_secs_f64() * 1e6 / f64::from(steps);
    eprintln!("a step and a point over Rural's tiles: {each:.2} µs");
    assert!(each < 50.0, "{each} µs a step");

    // 2. The jumps: each one onto a point the query calls walkable stays
    // there; each one onto a point it doesn't is put elsewhere (0.6 m off
    // and more).
    let landed: std::collections::HashMap<usize, Vec2> = (run.values("MG_LANDED").iter())
        .map(|v| {
            let f = fields(v);
            (f[0].parse().unwrap(), Vec2::new(f[1].parse().unwrap(), f[2].parse().unwrap()))
        })
        .collect();
    let moved = |k: usize| {
        let (_, x, y) = jumps[k];
        let at = landed.get(&k).unwrap_or_else(|| panic!("jump {k}: no MG_LANDED\n{}", run.log));
        at.distance(Vec2::new(x, y))
    };
    for (k, p) in on.iter().enumerate() {
        assert!(moved(k) < 0.01, "a jump onto walkable {p} moved {}", moved(k));
    }
    for (k, p) in off.iter().enumerate() {
        let by = moved(on.len() + k);
        assert!(by > 0.3, "a jump onto {p} (ours: {:?}) moved {by}", spot(*p));
    }
    // The opened door's leaf: the engine keeps a creature off the leaf of
    // the way it opened, not the other's, as the query has that state.
    assert_eq!(run.values("MG_OPEN"), ["1"], "the door was opened");
    let first_leaf = on.len() + off.len() + lane_jumps.len();
    let leaf_moved: Vec<f32> = (0..2).map(|k| moved(first_leaf + k)).collect();
    eprintln!("jumps onto the open door's leaves (open1, open2): moved {leaf_moved:?}");
    let blocked: Vec<bool> = leaf_moved.iter().map(|m| *m > 0.3).collect();
    assert!(leaf_moved.iter().all(|m| *m < 0.01 || *m > 0.3), "{leaf_moved:?}");
    assert_eq!(
        blocked.iter().filter(|b| **b).count(),
        1,
        "one leaf keeps creatures off: {leaf_moved:?}"
    );
    let opened = if blocked[0] { DoorState::Open1 } else { DoorState::Open2 };
    eprintln!("ActionOpenDoor opened it {opened:?}");
    assert!(lanes_walk.set_door(open, opened));
    for (k, (_, p)) in leaves.iter().enumerate() {
        let ours = lanes_walk.point(&lanes_ground, *p, 0.0).unwrap();
        assert_eq!(!ours.walkable, blocked[k], "leaf {k}: {ours:?}, moved {}", leaf_moved[k]);
    }
    assert!(lanes_walk.set_door(open, DoorState::Open1));
    for (k, (name, p)) in lane_jumps.iter().enumerate() {
        let by = moved(on.len() + off.len() + k);
        let ours = lanes_walk.point(&lanes_ground, *p, 0.0).unwrap();
        eprintln!("jump onto {name}: moved {by:.2}; ours {ours:?}");
        assert_eq!(ours.walkable, by < 0.01, "{name}: moved {by}, ours {ours:?}");
        assert!(ours.walkable || by > 0.3, "{name}: moved {by}");
    }

    // 3. The lanes: kept out by the engine (gone round, never walked over;
    // a locked door's face never passed) where the query's walk along the
    // lane meets the object, and walked over where it meets nothing.
    let square = |cx: f32, cy: f32, half: f32| [cx - half, cx + half, cy - half, cy + half];
    let over = |name: &str, rect: [f32; 4]| {
        let path = path(&run, name);
        path.windows(2).any(|s| crosses(s[0], s[1], rect))
    };
    let index = |x: f32| {
        (lanes_model.objects.iter())
            .position(|o| (o.position.truncate() - Vec2::new(x, 25.0)).length() < 0.1)
            .unwrap()
    };
    let walk_of = |name: &str, w: &Walkable| {
        let x = LANES.iter().find(|l| l.0 == name).unwrap().1;
        w.segment(&lanes_ground, glam::Vec3::new(x, LANE_FROM, 0.0), Vec2::new(x, LANE_TO))
    };
    lanes_walk.set_door(open, DoorState::Closed);
    for (name, x) in LANES {
        let p = path(&run, name);
        let aside = p.iter().map(|q| (q.0 - x).abs()).fold(0.0f32, f32::max);
        eprintln!("{name}: {aside:.2} m aside at most, ended at {:?}", p.last());
        if name != "door_shut" {
            assert!((p.last().unwrap().1 - LANE_TO).abs() < 0.5, "{name} didn't get there: {p:?}");
        }
    }
    // The square of `Nonwalk` and the one of `Dirt` alike: gone round.
    for (name, x) in [("pwk", LANES[0].1), ("pwk_walk", LANES[1].1)] {
        assert!(!over(name, square(x, 25.0, 2.0)), "{name}: walked over");
        let wall = walk_of(name, &lanes_walk).wall.unwrap_or_else(|| panic!("{name}: no wall"));
        assert_eq!(wall.by, Blocker::Object { index: index(x) }, "{name}");
        assert!((wall.at.y - 23.0).abs() < 0.01 && wall.normal.y < -0.99, "{name}: {wall:?}");
    }
    // Beside its lane: walked straight past.
    assert!(over("beside", square(LANES[2].1, 25.0, 0.1)), "beside: turned aside");
    assert_eq!(walk_of("beside", &lanes_walk).wall, None);
    // The shut door: its face never passed (the walker 0.12 m short of it:
    // a creature keeps its own distance), where the query's walk meets it.
    let shut = path(&run, "door_shut");
    let stop = shut.last().copied().unwrap();
    let wall = walk_of("door_shut", &lanes_walk).wall.expect("the shut door");
    eprintln!("the shut door: the walker stopped at {stop:?}, ours {wall:?}");
    assert!(shut.iter().all(|p| p.1 < 24.85), "door_shut: passed it: {shut:?}");
    assert_eq!(wall.by, Blocker::Object { index: index(LANES[3].1) });
    assert!((wall.at.y - 24.85).abs() < 0.01 && (wall.at.y - stop.1) < 0.3, "{wall:?} {stop:?}");
    // The open door: walked through, where its shut walkmesh would be; the
    // query's walk meets nothing in either open state, and its shut one
    // when told it was shut.
    assert!(over("door_open", [LANES[4].1 - 1.05, LANES[4].1 + 1.05, 24.85, 25.15]));
    assert!(walk_of("door_open", &lanes_walk).wall.is_some(), "the door told shut");
    for state in [DoorState::Open1, DoorState::Open2] {
        assert!(lanes_walk.set_door(open, state));
        assert_eq!(walk_of("door_open", &lanes_walk).wall, None, "{state:?}");
    }
}
