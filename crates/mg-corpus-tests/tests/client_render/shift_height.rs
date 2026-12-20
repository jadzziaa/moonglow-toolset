//! Shift Height as the client draws it: a 4×4 area raised or lowered
//! whole by `mg_area::edit::shift_height_edits` (the area editor's
//! command), its objects with it, beside the same area unshifted. Two
//! questions: whether the client's tile border (past the area's edge)
//! follows the area, and whether shadows and lights are the same after a
//! shift (builder Lokey's question), in a tileset with height transitions
//! (ttr01) and one without (an interior, tic01).
//!
//! The scene: four armoires (one static) north of the player and an ogre
//! between them, the area's sun shadows on, the tiles' main lights lit,
//! on tic01 a lamp post behind the ogre and the tiles' torches; the
//! client's environment and creature shadows on and its tile border on;
//! the camera over the player looking north, past the area's north edge;
//! the fog clip distance lifted so the whole border is drawn. Each run's
//! pictures go to `target/test-output/client_reading_shift_<tileset>_<by>/`
//! (`client.png`, the client's; `moonglow.png` and `moonglow_on.png`,
//! the area view's with its tile border on).
//!
//! Run by hand, on the off-screen display:
//! `MG_SHIFT_TILESET=ttr01 MG_SHIFT_BY=3 cargo test -p mg-corpus-tests --release --test client_render shift_height -- --ignored --nocapture`
//! (`MG_SHIFT_BY` 0 for the picture to compare with).
//!
//! Seen 2026-11-28 (89.8193.37): see `docs/research/notes_tile_border.md`
//! (Shift Height) and `docs/findings.md`.

use super::readings::{INVISIBLE, Reading};
use super::*;
use mg_module::instances::{Placement, Placing, instance};

/// The armoires: where (x, y), and whether static.
const ARMOIRES: [(f32, f32, bool); 4] =
    [(17.0, 24.5, false), (16.0, 23.4, false), (23.0, 24.5, false), (22.0, 23.4, true)];

/// The scene's area of `tileset`, unshifted: the reading, with the
/// armoires, the ogre and (on an interior) a lamp post.
fn scene(name: &str, tileset: &str) -> Reading {
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 2, only_tile: None };
    let mut r = Reading::new(name, tileset, light, &[]);
    for (label, v) in [("SunShadows", 1u8), ("ShadowOpacity", 60)] {
        r.are.root.set(label, Value::Byte(v));
    }
    r.are.root.set("FogClipDist", Value::Float(150.0));
    let interior = tileset != "ttr01";
    if interior {
        for t in r.are.root.list_mut("Tile_List").unwrap() {
            t.set("Tile_SrcLight1", Value::Byte(2));
            t.set("Tile_SrcLight2", Value::Byte(2));
        }
    }
    let armoire = r.game.resman.get_named("plc_armoire", ResType::UTP).unwrap();
    let appearance = Gff::read(&armoire).unwrap().root.integer("Appearance").unwrap_or(0) as u32;
    for &(x, y, is_static) in &ARMOIRES {
        r.place(appearance, [x, y, 0.0], 180.0, &[("Static", Value::Byte(u8::from(is_static)))]);
    }
    let game = &r.game;
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    if interior {
        let mut bp = mg_module::blueprints::placeable(ResRef::EMPTY, "Lamp", 0);
        bp.root.set("Appearance", Value::Dword(73));
        let at = Placement { position: [19.8, 25.5, 0.0], rotation: 0.0 };
        let lamp = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        let mut list = r.git.root.list("Placeable List").map(<[_]>::to_vec).unwrap_or_default();
        list.push(lamp);
        r.git.root.set("Placeable List", Value::List(list));
    }
    let utc = game.resman.get_named("nw_ogre01", ResType::UTC).expect("the ogre's blueprint");
    let mut c = Gff::read(&utc).unwrap().root;
    // (Standing still: no scripts.)
    let scripts: Vec<String> = c
        .fields
        .iter()
        .map(|f| f.label.to_string_lossy())
        .filter(|l| l.starts_with("Script"))
        .collect();
    for label in scripts {
        c.set(&label, Value::resref(ResRef::EMPTY));
    }
    let at = Placement { position: [19.8, 22.6, 0.0], rotation: std::f32::consts::PI };
    let ogre = instance(&placing, ResType::UTC, &c, at, &[]).unwrap();
    r.git.root.set("Creature List", Value::List(vec![ogre]));
    r
}

/// The reading's area shifted `by` steps whole, as Shift Height does it
/// (through a workspace, the command's edits applied), and the module's
/// start location with it.
fn shift(r: &mut Reading, by: i32) {
    let are_key = *r.m.keys_of(ResType::ARE).next().unwrap();
    let git_key = *r.m.keys_of(ResType::GIT).next().unwrap();
    r.m.set_gff(are_key, &r.are).unwrap();
    r.m.set_gff(git_key, &r.git).unwrap();
    let set = mg_area::tileset(&r.game, r.are.root.resref("Tileset").unwrap()).unwrap();
    let step = set.general.transition;
    let files = mg_area::edit::AreaFiles {
        are: are_key,
        are_root: &r.are.root,
        git: git_key,
        git_root: &r.git.root,
    };
    let edits = mg_area::edit::shift_height_edits(&files, step, None, by).expect("taken");
    let mut ws = mg_edit::Workspace::new(r.m.clone());
    ws.apply(mg_edit::Command::new("Shift Height", edits)).unwrap();
    let m = ws.snapshot().unwrap();
    r.are = m.gff(&are_key).unwrap().unwrap();
    r.git = m.gff(&git_key).unwrap().unwrap();
    r.m = m;
    let mut info = r.m.info().unwrap();
    let z: f32 = info.root.read(&ifo::MOD_ENTRY_Z);
    info.root.write(&ifo::MOD_ENTRY_Z, z + by as f32 * step);
    r.m.set_info(&info).unwrap();
}

#[test]
#[ignore]
fn reading_shift_height() {
    let _ = oracle_tool!("nwn_script_comp");
    let tileset = std::env::var("MG_SHIFT_TILESET").unwrap_or_else(|_| "ttr01".into());
    let by: i32 = std::env::var("MG_SHIFT_BY").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    // (`MG_SHIFT_RUN`: a suffix, for a second picture of the same.)
    let run = std::env::var("MG_SHIFT_RUN").unwrap_or_default();
    let mut r = scene(&format!("shift_{tileset}_{by}{run}"), &tileset);
    if by != 0 {
        shift(&mut r, by);
    }
    let step = mg_area::tileset(&r.game, r.are.root.resref("Tileset").unwrap())
        .unwrap()
        .general
        .transition;
    let settings = super::shadows::settings().replace(
        "[graphics.tile-borders]\n\t\tenabled = false",
        "[graphics.tile-borders]\n\t\tenabled = true",
    );
    let (dir, _, _) = super::batch4::shoot_with_limit(
        r,
        INVISIBLE,
        &settings,
        (90.0, 22.0, 60.0),
        Some(200.0),
        &|v, _| {
            v.border = true;
            v.shadows = true;
        },
    );
    // The player stood on the shifted ground (the client's log).
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let stood: Option<f32> =
        log.lines().find_map(|l| l.split("MG_PC ").nth(1)?.split_whitespace().nth(2)?.parse().ok());
    eprintln!("{} (the player at z {stood:?}, the area {} m up)", dir.display(), by as f32 * step);
}
