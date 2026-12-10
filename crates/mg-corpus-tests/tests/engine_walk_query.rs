//! Where creatures may walk, by the server's own reading: Moonglow's
//! [`mg_area::walk::Walkable`] (what a game client asks to stop its
//! character at walls as it drives it by the keys) against the engine.
//!
//! Two areas of one module (`walkable_ground_by_the_engine`), and two more
//! modules on how a tile's faces go on into each other:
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
//! - **Steps** (`steps_by_the_engine`): a tile walkmesh of our own, every
//!   tile of open ground, of corridors whose faces meet in the ways a
//!   builder may leave them (welded, ends of their own at one place or a
//!   hair apart, a step up or down, a T-junction, a steep welded ramp, a
//!   seam 1 m high between tiles), each walked along.
//! - **T** (`a_stock_t_junction_by_the_engine`): a T-junction of the
//!   game's own tiles, walked across.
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
    let mut game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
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

/// How the faces below and above a row of [`CORRIDORS`] meet.
#[derive(Clone, Copy, PartialEq)]
enum Join {
    /// They share the row's two vertices.
    Welded,
    /// Each has vertices of its own there (at the same places where the
    /// two heights are equal).
    Apart,
    /// The face above has a third vertex in the middle of the row (a
    /// T-junction): the two ends shared.
    T,
    /// As `Apart`, the face above's vertices that much further along y.
    Shifted(f32),
}

/// A corridor of [`steps_by_the_engine`]'s tile: its rows along y (tile
/// space, -5 to 5), each `(y, z below it, z above it, how they meet)`.
type Rows = &'static [(f32, f32, f32, Join)];

use Join::{Apart, T, Welded};

/// The corridors, 1.1 m wide at tile x -4 to 4, 1.6 m apart, Nonwalk
/// between. `welded` and `unwelded` rise 1 m along the tile, so where
/// one meets the next tile's (at the tile's edge) the two are 1 m apart;
/// `miss` rises 0.97 mm at y -1 and 0.99 mm more at y 1.
const CORRIDORS: [(&str, Rows); 6] = [
    (
        "welded",
        &[
            (-5.0, 0.0, 0.0, Welded),
            (-1.0, 0.4, 0.4, Welded),
            (1.0, 0.6, 0.6, Welded),
            (5.0, 1.0, 1.0, Welded),
        ],
    ),
    ("unwelded", &[(-5.0, 0.0, 0.0, Welded), (-1.0, 0.4, 0.4, Apart), (5.0, 1.0, 1.0, Welded)]),
    ("t_junction", &[(-5.0, 0.0, 0.0, Welded), (-1.0, 0.0, 0.0, T), (5.0, 0.0, 0.0, Welded)]),
    (
        "step_001",
        &[
            (-5.0, 0.0, 0.0, Welded),
            (-1.0, 0.0, 0.01, Apart),
            (1.0, 0.01, 0.0, Apart),
            (5.0, 0.0, 0.0, Welded),
        ],
    ),
    (
        "miss",
        &[
            (-5.0, 0.0, 0.0, Welded),
            (-1.0, 0.0, 0.00097, Apart),
            (1.0, 0.00097, 0.00196, Apart),
            (5.0, 0.00196, 0.00196, Welded),
        ],
    ),
    (
        "ramp_100",
        &[
            (-5.0, 0.0, 0.0, Welded),
            (-1.0, 0.0, 0.0, Welded),
            (-0.9, 1.0, 1.0, Welded),
            (0.9, 1.0, 1.0, Welded),
            (1.0, 0.0, 0.0, Welded),
            (5.0, 0.0, 0.0, Welded),
        ],
    ),
];

/// Corridor `k`'s middle, in tile space.
fn corridor_x(k: usize) -> f32 {
    -4.0 + 1.6 * k as f32
}

/// A walker of [`walk_corridors`]: its name, corridor, the area y it
/// starts at and the one it is sent to, and where the engine stops it
/// (`None`: it gets there).
type Walker = (&'static str, usize, f32, f32, Option<f32>);

/// The walkers: each one's name, corridor, the area y it starts at and the
/// one it is sent to, and where the engine stops it (`None`: it gets
/// there). Tile row 2 is y 20 to 30, so tile y -1 is area y 24 there.
/// `ramp_100`'s walker is put on the ramp's top in tile row 3 by the
/// engine (it is sent to start on the ground at y 39, and is put at 35.7),
/// goes down it, across the seam and up the ramp of row 2.
const WALKERS: [Walker; 8] = [
    ("welded", 0, 21.0, 28.0, None),
    ("seam_down", 0, 36.0, 44.0, None),
    ("unwelded", 1, 21.0, 28.0, None),
    ("seam_up", 1, 44.0, 36.0, None),
    ("t_junction", 2, 21.0, 28.0, Some(24.0)),
    ("step_001", 3, 21.0, 28.0, Some(24.0)),
    ("miss", 4, 21.0, 28.0, Some(26.0)),
    ("ramp_100", 5, 39.0, 25.0, None),
];

/// A tile walkmesh (`.wok`) of the corridors, named `model`, its faces'
/// AABB tree written out as the game's own are.
fn corridors_wok(model: &str, corridors: &[(&str, Rows)]) -> Vec<u8> {
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let mut keys: Vec<([i64; 3], u32)> = Vec::new();
    let mut faces: Vec<([usize; 3], u32)> = Vec::new();
    // (A vertex of a place shared in its group, 0 or one of a row's own.)
    let mut vertex = |p: [f32; 3], group: u32| -> usize {
        let key = (p.map(|c| (c * 1e5).round() as i64), group);
        if let Some(i) = keys.iter().position(|k| *k == key) {
            return i;
        }
        keys.push(key);
        verts.push(p);
        verts.len() - 1
    };
    let mut group = 1u32;
    let half = 0.55;
    for (k, (_, rows)) in corridors.iter().enumerate() {
        let cx = corridor_x(k);
        let (x0, x1) = (cx - half, cx + half);
        for pair in rows.windows(2) {
            let ((y0, _, z0, join), (y1, z1, _, _)) = (pair[0], pair[1]);
            let g0 = if matches!(join, Apart | Join::Shifted(_)) { group } else { 0 };
            let y0 = if let Join::Shifted(by) = join { y0 + by } else { y0 };
            group += 1;
            let a = vertex([x0, y0, z0], g0);
            let b = vertex([x1, y0, z0], g0);
            let c = vertex([x1, y1, z1], 0);
            let d = vertex([x0, y1, z1], 0);
            // (Counterclockwise from above: faces facing up.)
            if join == T {
                let m = vertex([cx, y0, z0], group);
                faces.extend([([a, m, d], 1), ([m, c, d], 1), ([m, b, c], 1)]);
            } else {
                faces.extend([([a, b, c], 1), ([a, c, d], 1)]);
            }
        }
    }
    // The Nonwalk strips between and beside them (to the tile's edges).
    let mut edges: Vec<f32> = vec![-5.0];
    for k in 0..corridors.len() {
        let cx = corridor_x(k);
        edges.push(cx - half);
        edges.push(cx + half);
    }
    edges.push(5.0);
    for s in edges.chunks(2) {
        let (x0, x1) = (s[0], s[1]);
        let a = vertex([x0, -5.0, 0.0], 0);
        let b = vertex([x1, -5.0, 0.0], 0);
        let c = vertex([x1, 5.0, 0.0], 0);
        let d = vertex([x0, 5.0, 0.0], 0);
        faces.extend([([a, b, c], 7), ([a, c, d], 7)]);
    }
    // The AABB tree, in pre-order: each box split across its longest side.
    let boxes: Vec<([f32; 3], [f32; 3], usize)> = (faces.iter().enumerate())
        .map(|(i, (f, _))| {
            let p = f.map(|v| verts[v]);
            let lo = [0, 1, 2].map(|k| p[0][k].min(p[1][k]).min(p[2][k]));
            let hi = [0, 1, 2].map(|k| p[0][k].max(p[1][k]).max(p[2][k]));
            (lo, hi, i)
        })
        .collect();
    fn tree(b: &mut [([f32; 3], [f32; 3], usize)], depth: usize, out: &mut String) {
        let lo = [0, 1, 2].map(|k| b.iter().map(|x| x.0[k]).fold(f32::MAX, f32::min));
        let hi = [0, 1, 2].map(|k| b.iter().map(|x| x.1[k]).fold(f32::MIN, f32::max));
        let leaf = if b.len() == 1 { b[0].2 as i64 } else { -1 };
        let pad = " ".repeat(4 + depth);
        let head = if depth == 0 { "aabb " } else { "" };
        out.push_str(&format!(
            "{pad}{head}{:.5} {:.5} {:.5} {:.5} {:.5} {:.5} {leaf}\n",
            lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
        ));
        if b.len() == 1 {
            return;
        }
        let axis = (0..3).fold(0, |a, k| if hi[k] - lo[k] > hi[a] - lo[a] { k } else { a });
        b.sort_by(|x, y| (x.0[axis] + x.1[axis]).total_cmp(&(y.0[axis] + y.1[axis])));
        let (l, r) = b.split_at_mut(b.len() / 2);
        tree(l, depth + 1, out);
        tree(r, depth + 1, out);
    }
    let mut boxes = boxes;
    let mut aabb = String::new();
    tree(&mut boxes, 0, &mut aabb);
    let mut out = format!(
        "#MAXWALKMESH ASCII\nbeginwalkmeshgeom {model}\nnode aabb {model}_wg\n  parent {model}\n  \
         position 0.0 0.0 0.0\n  orientation 0.0 0.0 0.0 0.0\n  verts {}\n",
        verts.len()
    );
    for v in &verts {
        out.push_str(&format!("    {:.5} {:.5} {:.5}\n", v[0], v[1], v[2]));
    }
    out.push_str(&format!("  faces {}\n", faces.len()));
    for (f, m) in &faces {
        out.push_str(&format!("    {} {} {} 1 0 0 0 {m}\n", f[0], f[1], f[2]));
    }
    out.push_str(&aabb);
    out.push_str(&format!("endnode\nendwalkmeshgeom {model}\n"));
    out.into_bytes()
}

/// Whether the engine's walkable surface goes by the walkmesh's edges or by
/// heights: a tile walkmesh of our own (every tile of the area's open
/// ground; a tile's `.wok` is text, which the engine reads as the game's
/// own tiles' are) of six corridors of `Dirt` between strips of `Nonwalk`
/// (`CORRIDORS`), walked along (`WALKERS`). Faces of a tile go on into
/// each other across an edge whose two ends are both theirs: at whatever
/// slope, and with ends 0.97 mm apart at a whole metre, not 0.99 mm, nor
/// 1 cm (how near: `welds_by_the_engine`), nor at a T-junction. Tiles go on into each
/// other at their edges whatever the height (1 m, up and down). The query
/// does the same.
#[test]
fn steps_by_the_engine() {
    walk_corridors("steps", &CORRIDORS, &WALKERS);
}

/// When the engine takes the ends of two faces' edges as one
/// (`WELD_CORRIDORS`): not by how near they are. A coordinate within
/// about 1 mm of a whole metre is that metre (0.9 mm above 2 m and 0.8 mm
/// below are one, and so in y), and elsewhere only equal ones are one
/// (0.01 mm apart at 0.5 m aren't).
#[test]
fn welds_by_the_engine() {
    walk_corridors("welds", &WELD_CORRIDORS, &WELD_WALKERS);
}

/// The corridors of [`welds_by_the_engine`], each with one row of ends
/// apart at y -1 (or about it).
const WELD_CORRIDORS: [(&str, Rows); 6] = [
    (
        "z_either_side_of_2",
        &[
            (-5.0, 2.00090, 2.00090, Welded),
            (-1.0, 2.00090, 1.99920, Apart),
            (5.0, 1.99920, 1.99920, Welded),
        ],
    ),
    (
        "z_at_half",
        &[
            (-5.0, 0.50000, 0.50000, Welded),
            (-1.0, 0.50000, 0.50001, Apart),
            (5.0, 0.50001, 0.50001, Welded),
        ],
    ),
    (
        "y_either_side_of_-1",
        &[
            (-5.0, 0.0, 0.0, Welded),
            (-1.00080, 0.0, 0.0, Join::Shifted(0.00150)),
            (5.0, 0.0, 0.0, Welded),
        ],
    ),
    (
        "z_beside_1mm",
        &[
            (-5.0, 0.00100, 0.00100, Welded),
            (-1.0, 0.00100, 0.00110, Apart),
            (5.0, 0.00110, 0.00110, Welded),
        ],
    ),
    (
        "z_down_1cm",
        &[
            (-5.0, 0.01000, 0.01000, Welded),
            (-1.0, 0.01000, 0.00000, Apart),
            (5.0, 0.00000, 0.00000, Welded),
        ],
    ),
    (
        "y_off_-1",
        &[
            (-5.0, 0.0, 0.0, Welded),
            (-0.99950, 0.0, 0.0, Join::Shifted(0.00110)),
            (5.0, 0.0, 0.0, Welded),
        ],
    ),
];

/// The walkers of [`welds_by_the_engine`].
const WELD_WALKERS: [Walker; 6] = [
    ("z_either_side_of_2", 0, 21.0, 28.0, None),
    ("z_at_half", 1, 21.0, 28.0, Some(24.0)),
    ("y_either_side_of_-1", 2, 21.0, 28.0, None),
    ("z_beside_1mm", 3, 21.0, 28.0, Some(24.0)),
    ("z_down_1cm", 4, 21.0, 28.0, Some(24.0)),
    ("y_off_-1", 5, 21.0, 28.0, Some(24.0005)),
];

/// A server's log, written where a failing test ends, beside the test's
/// scratch folder, which the next run empties.
struct LogOnFailure<'a> {
    name: &'a str,
    log: &'a str,
}

impl Drop for LogOnFailure<'_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            return;
        }
        let file = format!("engine_walk_query_{}_failed_{}.log", self.name, std::process::id());
        let path = mg_testkit::test_output().join(file);
        match std::fs::write(&path, self.log) {
            Ok(()) => eprintln!("the server's log is kept: {}", path.display()),
            Err(e) => eprintln!("the server's log is not kept ({}): {e}", path.display()),
        }
    }
}

/// Every tile of an area's open ground made of `corridors` (6 at most),
/// `walkers` sent along them, and where each stopped against where the
/// query's walk ends.
fn walk_corridors(name: &str, corridors: &[(&str, Rows)], walkers: &[Walker]) {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir(&format!("engine_walk_query_{name}"));
    let mut game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(31);
    let mut m = new_module(&game, "Walk Steps", &mut rng).unwrap();
    let spec = AreaSpec { name: "Steps".into(), tileset: r("ttr01"), width: 8, height: 6 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    open_ground(&mut m, &game, area);
    let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let set = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let model = mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&set)).tiles[0]
        .model
        .clone()
        .unwrap();
    let wok = corridors_wok(&model, corridors);
    std::fs::write(dir.join(format!("{model}.wok")), &wok).unwrap();
    m.set(ResKey::new(r(&model), ResType::WOK), wok);
    // A placeable to find the area by.
    let barrel = Gff::read(&game.resman.get(&ResKey::new(r("plc_barrel"), ResType::UTP)).unwrap())
        .unwrap()
        .root;
    let mut s = barrel.clone();
    s.set("Tag", Value::String(b"MG_STEPS".to_vec()));
    s.set("Plot", Value::Byte(1));
    tile_area_objects(&mut m, &game, area, &[(ResType::UTP, s, [75.0, 55.0])]);
    m.set_gff(ResKey::new(r("mg_walker"), ResType::UTC), &walker(&game)).unwrap();

    // Corridor k in tile column k + 1.
    let x = |k: usize| 10.0 * (k + 1) as f32 + 5.0 + corridor_x(k);
    let mut walks = String::new();
    for &(name, k, y0, y1, _) in walkers {
        walks += &format!(
            "    DelayCommand(2.0, Walk(oArea, \"{name}\", {:.2}, {y0:.1}, {y1:.1}));\n",
            x(k)
        );
    }
    let script = format!(
        r#"
void Log(string s) {{ WriteTimestampedLogEntry(s); }}
string F(float f) {{ return FloatToString(f, 0, 3); }}

void Track(object o, string sLane, int n)
{{
    vector v = GetPosition(o);
    Log("MG_AT " + sLane + "|" + IntToString(n) + "|" + F(v.x) + "|" + F(v.y) + "|" + F(v.z));
    if (n < 40) DelayCommand(0.5, Track(o, sLane, n + 1));
}}

void Walk(object oArea, string sLane, float x, float y0, float y1)
{{
    object o = CreateObject(OBJECT_TYPE_CREATURE, "mg_walker",
        Location(oArea, Vector(x, y0, 0.0), 90.0), FALSE, "MW_" + sLane);
    SetAILevel(o, AI_LEVEL_NORMAL);
    AssignCommand(o, ActionMoveToLocation(Location(oArea, Vector(x, y1, 0.0), 90.0)));
    Track(o, sLane, 0);
}}

void main()
{{
    object oArea = GetArea(GetObjectByTag("MG_STEPS"));
{walks}    DelayCommand(24.0, Log("MG_DONE"));
}}
"#
    );
    let probe = compile(&dir, "mg_probe", &script);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), probe);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_steps.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_steps", "MG_DONE", Duration::from_secs(180)).unwrap();
    let _kept = LogOnFailure { name, log: &run.log };
    assert!(run.finished, "the server did not finish:\n{}", run.log);

    // The query's walks along the same corridors.
    game.resman.add(
        mg_resman::priority::MODULE,
        mg_resman::MODULE_LABEL,
        mg_resman::LayerClass::Erf,
        m.container(),
    );
    let model = mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&set));
    let ground = mg_area::walk::Ground::new(&game, &model);
    let walk = Walkable::new(&game, &model);
    for &(name, k, y0, y1, stop) in walkers {
        let path: Vec<(f32, f32)> = (run.values("MG_AT").iter())
            .filter_map(|v| {
                let f: Vec<&str> = v.split('|').collect();
                (f[0] == name).then(|| (f[2].parse().unwrap(), f[3].parse().unwrap()))
            })
            .collect();
        let last = path.last().unwrap_or_else(|| panic!("{name}: not walked\n{}", run.log)).1;
        let from = Vec2::new(x(k), y0);
        let at = walk.point(&ground, from, 0.0).unwrap();
        let ours = walk.segment(&ground, from.extend(at.height), Vec2::new(x(k), y1));
        eprintln!("{name}: the engine's walker ended at y {last}, ours {:?}", ours.wall);
        match stop {
            None => {
                assert!((last - y1).abs() < 0.05, "{name}: stopped at {last}: {path:?}");
                assert_eq!(ours.wall, None, "{name}");
            }
            Some(stop) => {
                let short = (y1 - y0).signum() * (stop - last);
                assert!((-0.002..0.05).contains(&short), "{name}: stopped at {last}: {path:?}");
                let wall = ours.wall.unwrap_or_else(|| panic!("{name}: no wall of ours"));
                assert_eq!(wall.by, Blocker::Edge, "{name}");
                assert!((wall.at.y - stop).abs() < 0.01, "{name}: {wall:?}");
                assert!(wall.normal.y * (y1 - y0) < -0.99 * (y1 - y0).abs(), "{name}: {wall:?}");
            }
        }
    }
}

/// A walker sent from `from` to `to` in the middle tile of 3 × 3 of
/// `tileset`'s tile `model_name`: where it went, and the wall the query's
/// walk meets. `None`: no game, or no server for this platform. The walker
/// is followed for 18 s: the longest walk (`tds01_s15_01`'s, 20 m and more) was
/// just ending at 12 s, or still under way.
fn stock_walk(
    root: &std::path::Path,
    tileset: &str,
    model_name: &str,
    from: Vec2,
    to: Vec2,
) -> Option<(Vec<Vec2>, mg_area::walk::Wall)> {
    if server_binary(root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return None;
    }
    let dir = scratch_dir(&format!("engine_walk_query_{model_name}"));
    let mut game = crate::shared_game::open_install(&GameInstall::new(root, None, "en"));
    let mut rng = fastrand::Rng::with_seed(37);
    let mut m = new_module(&game, "Walk T", &mut rng).unwrap();
    let spec = AreaSpec { name: "T".into(), tileset: r(tileset), width: 3, height: 3 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let are_key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let set = mg_area::tileset(&game, r(tileset)).unwrap();
    let id = set.tiles.iter().position(|t| t.model == model_name).expect("the tile") as i32;
    let Some(Value::List(tiles)) = are.root.get_mut("Tile_List") else { panic!("no Tile_List") };
    for t in tiles.iter_mut() {
        t.set("Tile_ID", Value::Int(id));
        t.set("Tile_Orientation", Value::Int(0));
    }
    m.set_gff(are_key, &are).unwrap();
    let barrel = Gff::read(&game.resman.get(&ResKey::new(r("plc_barrel"), ResType::UTP)).unwrap())
        .unwrap()
        .root;
    let mut b = barrel.clone();
    b.set("Tag", Value::String(b"MG_T".to_vec()));
    b.set("Plot", Value::Byte(1));
    tile_area_objects(&mut m, &game, area, &[(ResType::UTP, b, [5.0, 5.0])]);
    m.set_gff(ResKey::new(r("mg_walker"), ResType::UTC), &walker(&game)).unwrap();
    let script = format!(
        r#"
void Log(string s) {{ WriteTimestampedLogEntry(s); }}
string F(float f) {{ return FloatToString(f, 0, 3); }}

void Track(object o, int n)
{{
    vector v = GetPosition(o);
    Log("MG_AT " + IntToString(n) + "|" + F(v.x) + "|" + F(v.y) + "|" + F(v.z));
    if (n < 45) DelayCommand(0.4, Track(o, n + 1));
}}

void main()
{{
    object oArea = GetArea(GetObjectByTag("MG_T"));
    object o = CreateObject(OBJECT_TYPE_CREATURE, "mg_walker",
        Location(oArea, Vector({fx:.2}, {fy:.2}, 0.0), 90.0), FALSE, "MW_T");
    SetAILevel(o, AI_LEVEL_NORMAL);
    AssignCommand(o, ActionMoveToLocation(Location(oArea, Vector({tx:.2}, {ty:.2}, 0.0), 90.0)));
    Track(o, 0);
    DelayCommand(19.0, Log("MG_DONE"));
}}
"#,
        fx = from.x,
        fy = from.y,
        tx = to.x,
        ty = to.y
    );
    let probe = compile(&dir, "mg_probe", &script);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), probe);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_t.mod"))).unwrap();
    let run = run_server(root, &user, "mg_t", "MG_DONE", Duration::from_secs(180)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let path: Vec<Vec2> = (run.values("MG_AT").iter())
        .map(|v| {
            let f: Vec<f32> = v.split('|').skip(1).map(|x| x.parse().unwrap()).collect();
            Vec2::new(f[0], f[1])
        })
        .collect();
    eprintln!("the walker: {path:?}");
    game.resman.add(
        mg_resman::priority::MODULE,
        mg_resman::MODULE_LABEL,
        mg_resman::LayerClass::Erf,
        m.container(),
    );
    let are = m.gff(&are_key).unwrap().unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let model = mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&set));
    let ground = mg_area::walk::Ground::new(&game, &model);
    let walk = Walkable::new(&game, &model);
    let at = walk.point(&ground, from, 0.0).unwrap();
    let wall = walk.segment(&ground, from.extend(at.height), to).wall.expect("a wall");
    eprintln!("{model_name}: ours {wall:?}");
    Some((path, wall))
}

/// The T-junction of `a_stock_t_junction_by_the_engine` in its area (the
/// tile's middle is (15, 15)), by the tile's walkmesh (`tcn01_r02_01.wok`,
/// whose corners the test holds these to): its line, the slope's west end
/// on it, and the street's edge, where a walk straight across would pass.
const T_LINE: f32 = 15.0 - 2.90198;
const SLOPE_WEST: f32 = 15.0 - 2.15616;
const STREET_WEST: f32 = 15.0 + 0.33563;
const STREET_EAST: f32 = 15.0 + 1.9815;

/// No crossing of the T-junction's line may lie east of this, however long
/// its leg: 1.16 m past the slope's west end, 1.34 m short of the street's
/// edge.
const CROSSED_CAP: f32 = 14.0;

/// Where `path` crosses the T-junction's line, each with the most it may
/// be; `Err` where one lies further east (or is none), or none crosses.
///
/// A path is sampled (each 0.4 s, some 0.7 m), and the straight line
/// between two samples cuts the corner the walker went round, so where it
/// crosses is not where the walker did: it may lie up to the leg's own
/// length past the slope's west end. It is never let past
/// [`CROSSED_CAP`]: a leg as long as you like straight across the street's
/// edge, which the T-junction blocks, is told apart from one round the
/// end.
fn gone_round(path: &[Vec2]) -> Result<Vec<(f32, f32)>, String> {
    let mut crossed = Vec::new();
    for s in path.windows(2) {
        if (s[0].y - T_LINE) * (s[1].y - T_LINE) > 0.0 || s[0].y == s[1].y {
            continue;
        }
        let x = s[0].x + (s[1].x - s[0].x) * (T_LINE - s[0].y) / (s[1].y - s[0].y);
        let most = (SLOPE_WEST + s[0].distance(s[1])).min(CROSSED_CAP);
        // (A NaN is none, so no `x > most`.)
        if x.is_nan() || x > most {
            return Err(format!("crossed it at x {x}, at most {most}"));
        }
        crossed.push((x, most));
    }
    if crossed.is_empty() { Err("never crossed it".into()) } else { Ok(crossed) }
}

/// The paths the engine's walker took in earlier runs of
/// `a_stock_t_junction_by_the_engine`, whole (the last sample, and how
/// many times over it was read).
/// The first crossed at x 13.000435, by a line rounded to y 12.098, where
/// the bound was a fixed 13.0.
#[rustfmt::skip]
const PATHS_READ: [(&[(f32, f32)], usize); 8] = [
    // the path that failed, by the tile's walkmesh
    (&[(16.0, 11.5), (15.495, 11.07), (14.79, 11.05), (14.078, 11.109), (13.425, 11.364), (12.822, 11.732), (13.037, 12.173), (13.709, 12.36), (14.392, 12.551), (15.076, 12.742), (15.662, 12.906), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.49, 11.069), (14.791, 11.05), (14.088, 11.108), (13.441, 11.355), (12.835, 11.707), (13.016, 12.167), (13.679, 12.352), (14.357, 12.541), (15.036, 12.731), (15.633, 12.898), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.493, 11.069), (14.795, 11.05), (14.092, 11.107), (13.447, 11.352), (12.838, 11.7), (13.007, 12.164), (13.67, 12.349), (14.349, 12.539), (15.03, 12.729), (15.629, 12.896), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.49, 11.069), (14.793, 11.05), (14.09, 11.108), (13.444, 11.353), (12.836, 11.704), (13.013, 12.166), (13.676, 12.351), (14.355, 12.541), (15.034, 12.73), (15.632, 12.897), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.49, 11.069), (14.788, 11.05), (14.083, 11.108), (13.433, 11.359), (12.83, 11.716), (13.03, 12.171), (13.696, 12.357), (14.38, 12.548), (15.063, 12.738), (15.656, 12.904), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.488, 11.068), (14.786, 11.05), (14.08, 11.109), (13.432, 11.36), (12.828, 11.719), (13.028, 12.17), (13.691, 12.355), (14.37, 12.545), (15.047, 12.734), (15.64, 12.899), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.491, 11.069), (14.793, 11.05), (14.09, 11.108), (13.444, 11.353), (12.836, 11.705), (13.014, 12.166), (13.676, 12.351), (14.353, 12.54), (15.031, 12.729), (15.629, 12.897), (16.0, 13.0)], 20),
    // a path the engine's walker took in an earlier run
    (&[(16.0, 11.5), (15.49, 11.069), (14.79, 11.05), (14.083, 11.108), (13.435, 11.359), (12.829, 11.718), (13.028, 12.17), (13.694, 12.356), (14.375, 12.546), (15.052, 12.735), (15.646, 12.901), (16.0, 13.0)], 20),
];

#[test]
fn the_paths_round_the_t_junction_pass_and_those_across_it_fail() {
    for (k, (path, last)) in PATHS_READ.iter().enumerate() {
        let mut path: Vec<Vec2> = path.iter().map(|p| Vec2::from(*p)).collect();
        path.extend(vec![*path.last().unwrap(); last - 1]);
        assert_eq!(path.len(), 31, "path {k}");
        let crossed = gone_round(&path).unwrap_or_else(|e| panic!("path {k}: {e}"));
        assert_eq!(crossed.len(), 1, "path {k}: {crossed:?}");
        if k == 0 {
            assert!((crossed[0].0 - 13.000435).abs() < 1e-4, "{crossed:?}");
        }
    }
    let straight = [Vec2::new(16.0, 11.5), Vec2::new(16.0, 13.0)];
    assert!(gone_round(&straight).is_err());
    let sampled: Vec<Vec2> =
        (0..=10).map(|k| straight[0].lerp(straight[1], k as f32 / 10.0)).collect();
    assert!(gone_round(&sampled).is_err());
    // Anywhere over the street's edge, by legs short and long, upright and
    // aslant, either way, and stopping on the line.
    for k in 0..=20 {
        let x = STREET_WEST + (STREET_EAST - STREET_WEST) * k as f32 / 20.0;
        for half in [0.01, 0.35, 0.9, 3.0, 20.0, 500.0] {
            for slant in [-2.0, -0.5, 0.0, 0.5, 2.0] {
                let at = Vec2::new(x, T_LINE);
                let d = Vec2::new(slant, 1.0) * half;
                assert!(gone_round(&[at - d, at + d]).is_err(), "{x} {half} {slant}");
                assert!(gone_round(&[at + d, at - d]).is_err(), "{x} {half} {slant} back");
                assert!(gone_round(&[at - d, at]).is_err(), "{x} {half} {slant} onto it");
            }
        }
        // One good crossing doesn't excuse it.
        let round: Vec<Vec2> = PATHS_READ[0].0.iter().map(|p| Vec2::from(*p)).collect();
        let then = [round.as_slice(), &[Vec2::new(x, 13.0), Vec2::new(x, 11.5)]].concat();
        assert!(gone_round(&then).is_err(), "{x}: back across");
    }
    // Short legs may cross little past the west end, long ones no further
    // than the cap.
    let leg =
        |x: f32, half: f32| gone_round(&[Vec2::new(x, T_LINE - half), Vec2::new(x, T_LINE + half)]);
    assert!(leg(SLOPE_WEST + 0.09, 0.05).is_ok() && leg(SLOPE_WEST + 0.11, 0.05).is_err());
    assert!(leg(CROSSED_CAP - 0.01, 9.0).is_ok() && leg(CROSSED_CAP + 0.01, 9.0).is_err());
    assert!(gone_round(&[]).is_err() && gone_round(&straight[..1]).is_err(), "never crossed");
    assert!(gone_round(&[Vec2::new(16.0, 11.5), Vec2::new(f32::NAN, 13.0)]).is_err());
}

/// A T-junction of the game's own tiles (City Exterior's `tcn01_r02_01`:
/// the street's edge, from x 0.34 to 1.98 at y -2.90, against the long
/// edge of the raised walk's slope, from x -2.16 to 1.98). A walker sent
/// straight across it, from (1, -3.5) to (1, -2), goes round by the
/// slope's west end (by its sampled path: [`gone_round`]); the query's walk
/// stops at it.
#[test]
fn a_stock_t_junction_by_the_engine() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let (from, to) = (Vec2::new(16.0, 11.5), Vec2::new(16.0, 13.0));
    let Some((path, wall)) = stock_walk(&root, "tcn01", "tcn01_r02_01", from, to) else { return };
    assert!(path.last().unwrap().distance(to) < 0.05, "{path:?}");
    let crossed = gone_round(&path).unwrap_or_else(|e| panic!("{e}: {path:?}"));
    eprintln!("crossed the T-junction's line at (x, the most it may be) {crossed:?}");
    // The line, the slope's west end and the street's edge, as the checks
    // above have them, are the walkmesh's own.
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let faces = mg_area::walk::Walkmesh::of_tile(&game, "tcn01_r02_01").unwrap().faces;
    for x in [SLOPE_WEST, STREET_WEST, STREET_EAST] {
        let at = glam::Vec3::new(x - 15.0, T_LINE - 15.0, 0.0);
        let there = faces.iter().flat_map(|f| f.corners).any(|c| c.distance(at) < 1e-3);
        assert!(there, "no corner at {at}");
    }
    assert_eq!(wall.by, Blocker::Edge);
    assert!((wall.at.y - T_LINE).abs() < 1e-3 && wall.normal.y < -0.99, "{wall:?}");
}

/// A hair between two faces of the game's own tiles: `tds01_s15_01`'s
/// floor has an edge from (0, -0.539131) to (5, 2.5), and the face across
/// it from (0, -0.53913), 1 µm off. A walker sent straight across its
/// middle goes all round the block, some 20 m; the query's walk stops at
/// it.
#[test]
fn a_stock_hair_by_the_engine() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let (from, to) = (Vec2::new(18.0, 15.1), Vec2::new(17.0, 16.85));
    let Some((path, wall)) = stock_walk(&root, "tds01", "tds01_s15_01", from, to) else { return };
    let way: f32 = path.windows(2).map(|s| s[0].distance(s[1])).sum();
    assert!(path.last().unwrap().distance(to) < 0.5, "{path:?}");
    assert!(way > 15.0, "straight across ({way} m): {path:?}");
    assert_eq!(wall.by, Blocker::Edge);
    assert!((wall.at.truncate() - Vec2::new(17.5, 15.98)).length() < 0.02, "{wall:?}");
}
