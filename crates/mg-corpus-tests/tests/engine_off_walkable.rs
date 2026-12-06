//! Where the server puts objects whose position in the GIT is off the
//! walkable ground: on a face that is not walked on, or where there is no
//! walkmesh at all. Settles how freely the area view may put them down
//! (the Paint brush, placing, paste and drag).
//!
//! One area of Rural's tiles, 2 × 2: Rural's water (tile 20, every face of
//! its walkmesh `DeepWater`, which surfacemat.2da does not walk on) at
//! (0..10, 0..10), a tile with no walkmesh at (10..20, 0..10) (a copy of
//! the tileset in a hak whose tile 101 names no model, as
//! `engine_tileset_holes` reads it), and Rural's open ground above them.
//! Each kind of object stands at the middle of the water, of the hole, of
//! the open ground (the measure) and off the area (x 25), at the height of
//! the face there (0 where there is none) and 3 m above it. The module's
//! load script logs where each one is (`GetPosition`).
//!
//! Everything but a creature stays exactly where its file puts it (on the
//! water's face, 3 m above it, over the hole, off the area). A creature is
//! put on ground it walks on; over the hole it stays (the server reads
//! grass at the tile's height, 0, where there is no walkmesh).
//! `aurora_off_walkable` holds what Aurora does with the same module.

use std::time::Duration;

use glam::Vec2;
use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_module::ModuleLocation;
use mg_module::instances::{Placement, Placing, git_list, instance};
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_schema::{StructExt, ifo};
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

use crate::common::compile;
use crate::engine_placeable_walkmesh::{r, walker};

/// The kinds placed: the letter in their tags, their list's type and the
/// blueprint.
const KINDS: [(char, ResType, &str); 7] = [
    ('P', ResType::UTP, "plc_barrel"),
    ('S', ResType::UTP, "plc_barrel"),
    ('C', ResType::UTC, "mg_walker"),
    ('W', ResType::UTW, "nw_waypoint001"),
    ('M', ResType::UTM, "nw_storebar01"),
    ('N', ResType::UTS, "ailingmen"),
    ('I', ResType::UTI, "nw_wswls001"),
];

/// The spots: the letter in the tags and where.
/// R and G are found on the open ground's tile by its faces' materials.
const SPOTS: [char; 5] = ['W', 'R', 'H', 'G', 'O'];

/// How far the creatures' spots are from the others'.
const APART: f32 = 2.5;

/// How far above the face the second of each stands.
const ABOVE: f32 = 3.0;

/// Logs each object's tag, whether it is there, its position and the
/// surface material and ground height the server reads at it.
const PROBE: &str = r#"
void main()
{
    string sKinds = "PSCWMNI";
    string sSpots = "WRHGO";
    int k, s, h;
    for (k = 0; k < 7; k++)
        for (s = 0; s < 5; s++)
            for (h = 0; h < 2; h++)
            {
                string sTag = "MGX_" + GetSubString(sKinds, k, 1) + GetSubString(sSpots, s, 1)
                    + IntToString(h);
                object o = GetObjectByTag(sTag);
                vector v = GetPosition(o);
                location l = GetLocation(o);
                WriteTimestampedLogEntry("MG_AT " + sTag + "|" + IntToString(GetIsObjectValid(o))
                    + "|" + IntToString(GetIsObjectValid(GetArea(o)))
                    + "|" + FloatToString(v.x, 0, 3) + "|" + FloatToString(v.y, 0, 3)
                    + "|" + FloatToString(v.z, 0, 3)
                    + "|" + IntToString(GetSurfaceMaterial(l))
                    + "|" + FloatToString(GetGroundHeight(l), 0, 3));
            }
    WriteTimestampedLogEntry("MG_DONE");
}
"#;

/// One object as the server logged it.
#[derive(Debug, Clone, PartialEq)]
struct At {
    tag: String,
    found: bool,
    in_area: bool,
    pos: [f32; 3],
    material: i32,
    ground: f32,
}

fn parse(line: &str) -> At {
    let v: Vec<&str> = line.split('|').collect();
    let f = |i: usize| v[i].trim().parse::<f32>().unwrap();
    At {
        tag: v[0].to_string(),
        found: v[1] == "1",
        in_area: v[2] == "1",
        pos: [f(3), f(4), f(5)],
        material: v[6].parse().unwrap(),
        ground: f(7),
    }
}

#[test]
fn objects_off_the_walkable_ground_by_the_engine() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_off_walkable");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();

    // The tileset with a hole: tile 101 names no model.
    let set = game.resman.get(&ResKey::new(r("ttr01"), ResType::SET)).unwrap();
    let set = String::from_utf8_lossy(&set).into_owned();
    assert!(set.contains("[TILE20]\r\nModel=ttr01_b20_01\r\n"), "ttr01's tile 20 is its water");
    let holed = set.replacen("Model=ttr01_k01_01\r\n", "", 1);
    assert_ne!(holed, set, "ttr01's tile 101 is ttr01_k01_01");
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    hak.add(r("mgoffw"), ResType::SET, holed.into_bytes()).unwrap();
    std::fs::write(user.join("hak/mg_offw.hak"), hak.to_bytes().unwrap()).unwrap();

    let mut rng = fastrand::Rng::with_seed(11);
    let mut m = new_module(&game, "Off Walkable", &mut rng).unwrap();
    let spec = AreaSpec { name: "Off Walkable".into(), tileset: r("ttr01"), width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let are_key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let tiles = are.root.list_mut("Tile_List").expect("its tiles");
    for (t, id) in tiles.iter_mut().zip([20, 101, 0, 0]) {
        t.set("Tile_ID", Value::Int(id));
        t.set("Tile_Height", Value::Int(0));
        t.set("Tile_Orientation", Value::Int(0));
    }
    m.set_gff(are_key, &are).unwrap();

    // The faces' heights, by Moonglow's reading of the stock tileset (the
    // hak's differs only in tile 101).
    let git_key = ResKey::new(area, ResType::GIT);
    let git = m.gff(&git_key).unwrap().unwrap();
    let ttr01 = mg_area::tileset(&game, r("ttr01")).unwrap();
    let model = mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&ttr01));
    let ground = mg_area::walk::Ground::new(&game, &model);
    // A point of the open ground's tile all of whose faces within 0.5 m
    // are of material `m` (and its height there).
    let only = |p: Vec2, m: u32| -> Option<f32> {
        let around = [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|d| p + d * 0.5);
        let pure = around.iter().all(|q| {
            ground.height_on(*q, 0.0, |k| k == m).is_some()
                && ground.height_on(*q, 0.0, |k| k != m).is_none()
        });
        pure.then(|| ground.height_on(p, 0.0, |k| k == m)).flatten()
    };
    let find = |m: u32, away: Option<[f32; 2]>| -> ([f32; 2], f32) {
        let far = |p: Vec2| away.is_none_or(|a| p.distance(Vec2::from(a)) >= APART);
        (0..16 * 16)
            .map(|i| Vec2::new(1.0 + (i % 16) as f32 * 0.5, 11.0 + (i / 16) as f32 * 0.5))
            .filter(|p| far(*p))
            .find_map(|p| only(p, m).map(|z| (p.to_array(), z)))
            .unwrap_or_else(|| panic!("no face of material {m} alone on the open ground"))
    };
    let deep = |p: [f32; 2]| (p, only(Vec2::from(p), 17).expect("DeepWater"));
    let (rock, open) = (find(7, None), find(3, None));
    // The creatures' spots, apart from the rest (a barrel's walkmesh
    // would push a creature off it).
    let (rock_c, open_c) = (find(7, Some(rock.0)), find(3, Some(open.0)));
    let spot = |s: char, creature: bool| -> ([f32; 2], f32) {
        match (s, creature) {
            ('W', false) => deep([5.0, 5.0]),
            ('W', true) => deep([5.0, 2.0]),
            ('R', false) => rock,
            ('R', true) => rock_c,
            ('G', false) => open,
            ('G', true) => open_c,
            ('H', false) => ([15.0, 5.0], 0.0),
            ('H', true) => ([15.0, 2.0], 0.0),
            (_, false) => ([25.0, 5.0], 0.0),
            (_, true) => ([25.0, 2.0], 0.0),
        }
    };

    // The objects.
    m.set_gff(ResKey::new(r("mg_walker"), ResType::UTC), &walker(&game)).unwrap();
    let mut git = git;
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game: &game, item: &items };
    let mut expected = Vec::new();
    for (k, t, blueprint) in KINDS {
        let bp = match m.gff(&ResKey::new(r(blueprint), t)) {
            Some(g) => g.unwrap().root,
            None => {
                Gff::read(&game.resman.get(&ResKey::new(r(blueprint), t)).unwrap()).unwrap().root
            }
        };
        let (list, _) = git_list(t).unwrap();
        let mut objects = git.root.list(list).unwrap_or(&[]).to_vec();
        for s in SPOTS {
            let (xy, base) = spot(s, k == 'C');
            // (One creature a spot: two push each other apart.)
            for h in 0..if k == 'C' { 1 } else { 2 } {
                let tag = format!("MGX_{k}{s}{h}");
                let mut b = bp.clone();
                b.set("Tag", Value::String(tag.clone().into_bytes()));
                if t == ResType::UTP {
                    b.set("Static", Value::Byte(u8::from(k == 'S')));
                    b.set("Useable", Value::Byte(0));
                    b.set("Plot", Value::Byte(0));
                }
                let z = base + ABOVE * h as f32;
                let at = Placement { position: [xy[0], xy[1], z], rotation: 0.0 };
                objects.push(instance(&placing, t, &b, at, &[]).unwrap());
                expected.push((tag, [xy[0], xy[1], z]));
            }
        }
        git.root.set(list, Value::List(objects));
    }
    m.set_gff(git_key, &git).unwrap();
    are.root.set("Tileset", Value::ResRef(b"mgoffw".to_vec()));
    m.set_gff(are_key, &are).unwrap();

    let probe = compile(&dir, "mg_probe", PROBE);
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), probe);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    let mut entry = Struct::new(8);
    entry.set("Mod_Hak", Value::String(b"mg_offw".to_vec()));
    info.root.set("Mod_HakList", Value::List(vec![entry]));
    m.set_info(&info).unwrap();
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_offw.mod"))).unwrap();
    let run = run_server(&root, &user, "mg_offw", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let seen: Vec<At> = run.values("MG_AT").iter().map(|l| parse(l)).collect();
    let seen: Vec<At> = seen.into_iter().filter(|a| a.found).collect();
    assert_eq!(seen.len(), expected.len(), "{}", run.log);
    let report: String = seen.iter().map(|a| format!("{a:?}\n")).collect();
    let report = format!("rock {rock:?} {rock_c:?}, open {open:?} {open_c:?}\n{report}");
    let moved = |a: &At| {
        let (_, p) = expected.iter().find(|(t, _)| *t == a.tag).expect("placed");
        glam::Vec3::from(a.pos).distance(glam::Vec3::from(*p))
    };
    for a in &seen {
        assert!(a.in_area, "{} is in the area:\n{report}", a.tag);
        let spot = a.tag.as_bytes()[5];
        if a.tag.as_bytes()[4] != b'C' {
            // Everything but a creature stays where it was put, at its
            // height: on a face not walked on, over a tile with no
            // walkmesh, above them, off the area.
            assert!(moved(a) < 0.002, "{} stays put:\n{report}", a.tag);
        } else if spot == b'G' || spot == b'H' {
            // A creature on walkable ground stays, and so does one over a
            // tile with no walkmesh (the server reads grass at 0 there).
            assert!(moved(a) < 0.002, "{} stays put:\n{report}", a.tag);
        } else {
            // In the water, on rock and off the area, it is put on
            // ground it walks on, at its height: the grass beside the
            // rock; the tile with no walkmesh (grass at 0 to the server)
            // beside the water and the area's edge.
            assert!(moved(a) > 0.5, "{} is moved:\n{report}", a.tag);
            assert_eq!(a.material, 3, "{} is on the grass:\n{report}", a.tag);
            assert!((a.pos[2] - a.ground).abs() < 0.01, "{} on the ground:\n{report}", a.tag);
            assert!(a.pos[0] <= 20.0, "{} is put in the area:\n{report}", a.tag);
        }
    }
    // Where there is no walkmesh, the server reads grass at the tile's
    // height (0).
    let hole = seen.iter().find(|a| a.tag == "MGX_PH0").expect("the hole's barrel");
    assert_eq!((hole.material, hole.ground), (3, 0.0), "{report}");
}
