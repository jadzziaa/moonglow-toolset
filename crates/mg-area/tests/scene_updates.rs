//! An area's scene following its objects as a game client moves, adds and
//! takes them out (`AreaScene::update_objects`, `AreaScene::remove_object`,
//! `AreaScene::remove_objects`,
//! `AreaObject::move_to`), held to the scene built afresh of the same area:
//! the same instances, no model read again, the tiles not built again.
//!
//! Its cost on a large area is timed by hand:
//! `cargo test --release -p mg-area --test area scene_updates:: -- --ignored --nocapture`.

use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use glam::Vec3;
use mg_area::values::{Area, Look, Object, Tile};
use mg_area::walk::Ground;
use mg_area::{AreaModel, AreaObject, AreaScene, ObjectKind, View};
use mg_core::ResType;
use mg_preview::Preview;
use mg_render::{Gpu, Scene};
use mg_resman::{Container, MemContainer, ResError, ResKey};
use mg_rules::GameData;

use crate::gpu;

/// A container that counts the resources read from it.
#[derive(Debug)]
struct Counting {
    inner: MemContainer,
    reads: Arc<AtomicUsize>,
}

impl Container for Counting {
    fn contains(&self, key: &ResKey) -> bool {
        self.inner.contains(key)
    }
    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.inner.read(key)
    }
    fn read_start(&self, key: &ResKey, n: usize) -> Result<Cow<'_, [u8]>, ResError> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.inner.read_start(key, n)
    }
    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        self.inner.keys()
    }
    fn len(&self) -> usize {
        self.inner.len()
    }
}

/// A model of one square mesh `size` metres across, named `name`.
fn square(name: &str, size: f32) -> String {
    let h = size / 2.0;
    format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
node trimesh {name}_mesh\n  parent {name}\n  bitmap white\n  verts 4\n    -{h} -{h} 0\n    \
{h} -{h} 0\n    {h} {h} 0\n    -{h} {h} 1\n  faces 2\n    0 1 2 1 0 1 2 1\n    0 2 3 1 0 2 3 1\n\
endnode\nendmodelgeom {name}\ndonemodel {name}\n"
    )
}

/// Game data of a tile model and three object models, and the count of
/// what is read from it.
fn game() -> (GameData, Arc<AtomicUsize>) {
    let mut c = MemContainer::new();
    for (name, size) in [
        ("tst_tile", 10.0),
        ("tst_tile2", 10.0),
        ("tst_box", 1.0),
        ("tst_pole", 0.5),
        ("tst_crate", 2.0),
    ] {
        c.insert(ResKey::parse(name, ResType::MDL).unwrap(), square(name, size).into_bytes());
    }
    // A tile that plays its `tiledefault` (it moves as the clock goes), and
    // one whose mesh fades (Fade Geometry hides it).
    let anim = "newanim tiledefault tst_anim\n  length 1.0\n  transtime 0.0\n  animroot tst_anim\n\
node dummy tst_anim\n  parent NULL\nendnode\nnode trimesh tst_anim_mesh\n  parent tst_anim\n  \
positionkey 2\n    0.0 0 0 0\n    1.0 0 0 1\nendnode\ndoneanim tiledefault tst_anim\n";
    let animated = square("tst_anim", 10.0).replace("donemodel", &format!("{anim}donemodel"));
    let fading =
        square("tst_fade", 10.0).replace("  bitmap white\n", "  bitmap white\n  tilefade 1\n");
    // Both chimneys have an emitter called smoke. Day changes only the right one.
    let chimney = |side: &str, keys: &str| {
        format!(
            "node dummy {side}\nparent tst_smoke\nendnode\n\
                 node emitter smoke\nparent {side}\n{keys}\nendnode\n"
        )
    };
    let smoke = "xsize 30\nysize 30\nvelocity 0.5\nlifeExp 4\nsizeStart 1\nsizeEnd 1\n\
                 birthrate 20\nupdate Fountain\nrender Normal\nblend Normal";
    let both = chimney("left", smoke) + &chimney("right", smoke);
    let clip = |name: &str, tracks: String| {
        format!(
            "newanim {name} tst_smoke\nlength 1\nanimroot tst_smoke\n\
                 node dummy tst_smoke\nparent NULL\nendnode\n{tracks}doneanim {name} tst_smoke\n"
        )
    };
    let keyed = |side, alpha| chimney(side, &format!("alphaStart {alpha}\nalphaEnd {alpha}"));
    let base = clip("tiledefault", keyed("right", 0.5) + &keyed("left", 0.25));
    let day = clip("day", keyed("right", 0.75));
    let smoking = square("tst_smoke", 10.0)
        .replace("endmodelgeom", &format!("{both}endmodelgeom"))
        .replace("donemodel", &format!("{base}{day}donemodel"));
    // A tile with a source light's node (`sl1`), and the flame that burns
    // there: `fx_flame01`, whose animation `2` (a source light's value)
    // moves its node as the clock goes.
    let torch = square("tst_torch", 10.0).replace(
        "endmodelgeom",
        "node dummy tst_torchsl1\n  parent tst_torch\n  position 1 2 3\nendnode\nendmodelgeom",
    );
    let flame = "newmodel fx_flame01\nsetsupermodel fx_flame01 NULL\nclassification effect\n\
beginmodelgeom fx_flame01\nnode dummy fx_flame01\n  parent NULL\nendnode\nnode dummy flame\n  \
parent fx_flame01\nendnode\nendmodelgeom fx_flame01\nnewanim 2 fx_flame01\n  length 1.0\n  \
transtime 0.0\n  animroot fx_flame01\nnode dummy fx_flame01\n  parent NULL\nendnode\n\
node dummy flame\n  parent fx_flame01\n  positionkey 2\n    0.0 0 0 0\n    1.0 0 0 1\nendnode\n\
doneanim 2 fx_flame01\ndonemodel fx_flame01\n"
        .to_string();
    for (name, text) in [
        ("tst_anim", animated),
        ("tst_fade", fading),
        ("tst_smoke", smoking),
        ("tst_torch", torch),
        ("fx_flame01", flame),
        // (A tile drawn with the tile's replacement texture.)
        ("tst_retex", square("tst_retex", 10.0).replace("bitmap white", "bitmap replace_tex")),
    ] {
        c.insert(ResKey::parse(name, ResType::MDL).unwrap(), text.into_bytes());
    }
    let reads = Arc::new(AtomicUsize::new(0));
    let mut rm = mg_resman::ResMan::new();
    let counting = Counting { inner: c, reads: reads.clone() };
    rm.add(mg_resman::priority::KEY, "game", mg_resman::LayerClass::Key, counting);
    (GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH)), reads)
}

fn model(name: &str) -> Look {
    Look::Model(Preview::model(name))
}

/// An area `size` tiles square of the tile model, with `objects`.
fn area(game: &GameData, size: u32, objects: Vec<Object>) -> AreaModel {
    let tiles = (0..size * size).map(|i| Tile { orientation: (i % 4) as u8, ..Tile::new(0) });
    let values =
        Area { width: size, height: size, tiles: tiles.collect(), objects, ..Area::default() };
    let mut area = AreaModel::from_values(game, values, None);
    // (No tileset: the tiles are given their model as a tileset would.)
    for t in &mut area.tiles {
        t.model = Some("tst_tile".into());
    }
    area
}

fn view(area: &AreaModel) -> View {
    View { fog: false, shadows: false, ..View::of(area) }
}

/// What a scene draws, in order: each instance's model and where.
fn drawn(scene: &Scene) -> Vec<String> {
    let at = |m: glam::Mat4| m.to_cols_array().map(|v| (v * 1000.0).round() / 1000.0);
    (scene.instances.iter())
        .map(|i| format!("{} {:?} {}", i.model.model.name, at(i.transform), i.tile))
        .collect()
}

/// The tiles' GPU models a scene draws (to tell they were not built again).
fn tile_models(scene: &Scene) -> Vec<usize> {
    let tiles = scene.instances.iter().filter(|i| i.tile);
    tiles.map(|i| Arc::as_ptr(&i.model) as usize).collect()
}

/// The same instances as a scene built afresh of `area`.
fn as_fresh(gpu: &Gpu, game: &GameData, loaded: &AreaScene, area: &AreaModel, what: &str) {
    let fresh = AreaScene::new(gpu, game, area);
    let (now, then) = (loaded.scene(area, &view(area)), fresh.scene(area, &view(area)));
    assert_eq!(drawn(&now), drawn(&then), "{what}: not as the scene built afresh");
    assert_eq!(loaded.missing, fresh.missing, "{what}");
}

#[test]
fn objects_move_come_and_go_as_in_a_scene_built_afresh() {
    let (game, reads) = game();
    let Some(gpu) = gpu() else { return };
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let mut area = area(
        &game,
        4,
        vec![
            Object::new(ObjectKind::Creature, p(5.0, 5.0), 0.0, model("tst_pole")),
            Object::new(ObjectKind::Placeable, p(12.0, 7.0), 0.5, model("tst_box")),
            Object::new(ObjectKind::Placeable, p(22.0, 31.0), 1.0, model("tst_box")),
            Object::new(ObjectKind::Placeable, p(35.0, 35.0), 0.0, model("tst_missing")),
        ],
    );
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    assert_eq!(loaded.missing, ["tst_missing"]);
    let tiles = tile_models(&loaded.scene(&area, &view(&area)));
    assert_eq!(tiles.len(), 16);
    let read = |what: &str, since: usize, most: usize| {
        let n = reads.load(Ordering::Relaxed) - since;
        assert!(n <= most, "{what}: {n} resources read");
    };

    // A creature walks: moved in the model, drawn there with no update.
    let before = reads.load(Ordering::Relaxed);
    for step in 0..10 {
        let at = p(5.0 + step as f32 * 0.3, 5.0 + step as f32 * 0.1);
        area.objects[0].move_to(at, step as f32 * 0.2);
        let scene = loaded.scene(&area, &view(&area));
        let creature = scene.instances.iter().find(|i| i.model.model.name == "tst_pole").unwrap();
        assert_eq!(creature.transform, area.objects[0].model_transform());
    }
    read("a creature walking", before, 0);
    as_fresh(&gpu, &game, &loaded, &area, "moved");

    // Its look shown anew (what an update of its look asks for): no model
    // read again, no tile built again.
    let before = reads.load(Ordering::Relaxed);
    loaded.update_objects(&gpu, &game, &area, &[0]);
    read("a look shown anew", before, 0);
    assert_eq!(tile_models(&loaded.scene(&area, &view(&area))), tiles);
    // A look changed to one of a model loaded before, and to a new one.
    area.objects[0].preview = Some(Preview::model("tst_box"));
    loaded.update_objects(&gpu, &game, &area, &[0]);
    read("a look of a model loaded before", before, 0);
    area.objects[0].preview = Some(Preview::model("tst_crate"));
    loaded.update_objects(&gpu, &game, &area, &[0]);
    read("a look of a new model", before, 1);
    as_fresh(&gpu, &game, &loaded, &area, "a new look");

    // Objects come: put at the end of the model's objects, shown by an
    // update of the objects (no tile built again, nothing read again).
    let before = reads.load(Ordering::Relaxed);
    for (n, at) in [p(15.0, 15.0), p(25.0, 5.0)].into_iter().enumerate() {
        let o = Object::new(ObjectKind::Placeable, at, 0.0, model("tst_box"));
        area.objects.push(AreaObject::from_values(10 + n, o));
    }
    loaded.update_objects(&gpu, &game, &area, &[]);
    read("objects added", before, 0);
    assert_eq!(tile_models(&loaded.scene(&area, &view(&area))), tiles);
    as_fresh(&gpu, &game, &loaded, &area, "added");

    // Objects go: taken out of the model and the scene alike.
    let before = reads.load(Ordering::Relaxed);
    area.objects.remove(1);
    loaded.remove_object(&area, 1);
    let missing =
        area.objects.iter().position(|o| o.preview == Some(Preview::model("tst_missing")));
    area.objects.remove(missing.unwrap());
    loaded.remove_object(&area, missing.unwrap());
    read("objects taken out", before, 0);
    assert!(loaded.missing.is_empty(), "the missing model went with its object");
    assert_eq!(tile_models(&loaded.scene(&area, &view(&area))), tiles);
    as_fresh(&gpu, &game, &loaded, &area, "taken out");

    // One taken out of the model alone: the next update of the objects
    // can't tell which, and shows them all anew (nothing read again).
    area.objects.remove(0);
    let before = reads.load(Ordering::Relaxed);
    loaded.update_objects(&gpu, &game, &area, &[]);
    read("objects shown anew", before, 0);
    as_fresh(&gpu, &game, &loaded, &area, "taken out of the model alone");
}

/// Several objects taken out at once (`AreaScene::remove_objects`, a
/// game client's crowd leaving): the same scene as taken out one by one,
/// the scene settled once, not once for each.
#[test]
fn objects_taken_out_at_once_as_one_by_one_settled_once() {
    let (game, _) = game();
    let Some(gpu) = gpu() else { return };
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let objects: Vec<Object> = (0..6)
        .map(|i| {
            let name = ["tst_box", "tst_pole", "tst_crate", "tst_missing"][i % 4];
            Object::new(ObjectKind::Placeable, p(3.0 + 5.0 * i as f32, 7.0), 0.0, model(name))
        })
        .collect();
    let full = area(&game, 4, objects);
    // (Places 1, 3 and 4, given out of order and one twice.)
    let gone = [4, 1, 3, 4];
    let mut left = full.clone();
    for &i in [4, 3, 1].iter() {
        left.objects.remove(i);
    }
    let mut at_once = AreaScene::new(&gpu, &game, &full);
    let before = at_once.settled();
    at_once.remove_objects(&left, &gone);
    assert_eq!(at_once.settled(), before + 1, "settled once");
    let mut one_by_one = AreaScene::new(&gpu, &game, &full);
    let mut shrinking = full.clone();
    let before = one_by_one.settled();
    for i in [4, 3, 1] {
        shrinking.objects.remove(i);
        one_by_one.remove_object(&shrinking, i);
    }
    assert_eq!(one_by_one.settled(), before + 3);
    let (a, b) = (at_once.scene(&left, &view(&left)), one_by_one.scene(&left, &view(&left)));
    assert_eq!(drawn(&a), drawn(&b), "as one by one");
    assert_eq!(at_once.missing, one_by_one.missing);
    as_fresh(&gpu, &game, &at_once, &left, "taken out at once");
}

/// A tileset of three tiles: 0 of `tst_tile`, 1 of `tst_tile2` with a
/// door hook 5 m east of its middle, 2 a hole (no model); a height step of
/// 5 m.
fn tileset() -> mg_set::Tileset {
    let text = "[GENERAL]\nName=TST01\nInterior=0\nTransition=5\nDisplayName=-1\n\
Border=A\nDefault=A\nFloor=A\n[TERRAIN TYPES]\nCount=1\n[TERRAIN0]\nName=A\n\
[CROSSER TYPES]\nCount=0\n[PRIMARY RULES]\nCount=0\n[SECONDARY RULES]\nCount=0\n\
[TILES]\nCount=3\n\
[TILE0]\nModel=tst_tile\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE1]\nModel=TST_Tile2\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nDoors=1\n\
[TILE1DOOR0]\nType=1\nX=5\nY=0\nZ=0\nOrientation=90\n\
[TILE2]\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[GROUPS]\nCount=0\n";
    mg_set::Tileset::parse(text.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap()
}

/// An area's values `size` tiles square of the tileset's tile 0, each
/// turned by its index, with `objects`.
fn tiled(size: u32, objects: Vec<Object>) -> Area {
    let tiles = (0..size * size).map(|i| Tile { orientation: (i % 4) as u8, ..Tile::new(0) });
    Area {
        tileset: mg_core::ResRef::from_str("tst01").ok(),
        width: size,
        height: size,
        tiles: tiles.collect(),
        objects,
        ..Area::default()
    }
}

/// Tiles set anew in the model (`AreaModel::set_tiles`) make the model
/// `from_values` makes of the values with those tiles: each tile, the door
/// hooks and the problems with the tiles; and only the tiles that changed
/// are said to have.
#[test]
fn tiles_set_anew_make_the_model_from_values_makes() {
    let (game, _) = game();
    let set = tileset();
    let mut values = tiled(4, Vec::new());
    let mut model = AreaModel::from_values(&game, values.clone(), Some(&set));
    assert!(model.hooks.is_empty() && model.problems.is_empty(), "{:?}", model.problems);
    let mut step =
        |model: &mut AreaModel, what: &str, tiles: &[(usize, Tile)], expected: &[usize]| {
            for &(i, t) in tiles {
                if let Some(slot) = values.tiles.get_mut(i) {
                    *slot = t;
                }
            }
            let changed = model.set_tiles(&game, Some(&set), tiles);
            assert_eq!(changed, expected, "{what}: the tiles that changed");
            let fresh = AreaModel::from_values(&game, values.clone(), Some(&set));
            assert_eq!(*model, fresh, "{what}: not as from_values makes it");
        };
    let t = |id: i64, orientation: u8, height: i32| Tile { orientation, height, ..Tile::new(id) };
    step(&mut model, "turned alone", &[(5, t(0, 3, 0))], &[5]);
    step(&mut model, "raised alone", &[(5, t(0, 3, 2))], &[5]);
    step(&mut model, "set as it was", &[(5, t(0, 3, 2))], &[]);
    step(&mut model, "another model, with a door hook", &[(6, t(1, 1, 0))], &[6]);
    assert_eq!(model.hooks.len(), 1);
    assert_eq!(model.tiles[6].model.as_deref(), Some("tst_tile2"));
    step(
        &mut model,
        "two at once, given out of order",
        &[(9, t(1, 0, 1)), (2, t(1, 2, -1))],
        &[2, 9],
    );
    step(&mut model, "a tile the tileset has not", &[(1, t(99, 0, 0))], &[1]);
    assert_eq!(model.problems, ["1 tiles are not in the tileset"]);
    step(&mut model, "a hole", &[(3, t(2, 0, 0))], &[3]);
    assert_eq!(model.problems.len(), 2);
    step(&mut model, "both set back", &[(1, t(0, 1, 0)), (3, t(0, 3, 0))], &[1, 3]);
    assert!(model.problems.is_empty());
    step(&mut model, "one index twice: the last", &[(4, t(1, 0, 0)), (4, t(0, 1, 0))], &[4]);
    step(&mut model, "its lights alone", &[(4, Tile { main_lights: [3, 4], ..t(0, 1, 0) })], &[4]);
    // (Past the grid: left out.)
    assert_eq!(model.set_tiles(&game, Some(&set), &[(16, t(1, 0, 0))]), Vec::<usize>::new());
    assert_eq!(model, AreaModel::from_values(&game, values.clone(), Some(&set)));
    // A tile list of another length than the size says: its problem kept first.
    let mut short = tiled(4, Vec::new());
    short.tiles.truncate(15);
    let mut model = AreaModel::from_values(&game, short.clone(), Some(&set));
    model.set_tiles(&game, Some(&set), &[(0, t(99, 0, 0))]);
    short.tiles[0] = t(99, 0, 0);
    assert_eq!(model, AreaModel::from_values(&game, short, Some(&set)));
}

/// A tile set anew in the scene (`AreaScene::update_tiles`): the scene
/// built afresh of the same area, with only a model no tile had read and
/// built, the other tiles' and the objects' models kept, and a model no
/// tile has any more let go.
#[test]
fn tiles_set_anew_load_only_what_is_new() {
    let (game, reads) = game();
    let Some(gpu) = gpu() else { return };
    let set = tileset();
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let objects = vec![
        Object::new(ObjectKind::Placeable, p(12.0, 7.0), 0.5, model("tst_box")),
        Object::new(ObjectKind::Creature, p(22.0, 31.0), 1.0, model("tst_pole")),
    ];
    let mut area = AreaModel::from_values(&game, tiled(4, objects), Some(&set));
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    let scene = |loaded: &AreaScene, area: &AreaModel| loaded.scene(area, &view(area));
    // Each instance's model (its address), the tiles' by tile.
    let models = |loaded: &AreaScene, area: &AreaModel| -> Vec<usize> {
        let s = scene(loaded, area);
        s.instances.iter().map(|i| Arc::as_ptr(&i.model) as usize).collect()
    };
    let at_first = models(&loaded, &area);
    assert_eq!(at_first.len(), 18, "16 tiles and 2 objects");
    let t = |id: i64, orientation: u8, height: i32| Tile { orientation, height, ..Tile::new(id) };
    // (The ground's walkmeshes, for height and picking: without a WOK, a
    // tile's is read from its model, one read a model.)
    let mut ground = Ground::new(&game, &area);
    // What the scene and the ground read to follow the tiles set.
    let mut set_tiles = |loaded: &mut AreaScene, area: &mut AreaModel, tiles: &[(usize, Tile)]| {
        let before = reads.load(Ordering::Relaxed);
        let changed = area.set_tiles(&game, Some(&set), tiles);
        loaded.update_tiles(&gpu, &game, area, &changed);
        let scene = reads.load(Ordering::Relaxed) - before;
        ground.update_tiles(&game, area, &changed);
        (scene, reads.load(Ordering::Relaxed) - before - scene)
    };

    // Another model, turned and raised: it alone is read; the other tiles
    // and the objects draw the models they drew.
    assert_eq!(
        set_tiles(&mut loaded, &mut area, &[(5, t(1, 1, 1))]),
        (1, 1),
        "tst_tile2 read once"
    );
    as_fresh(&gpu, &game, &loaded, &area, "a tile set to another model");
    let now = models(&loaded, &area);
    let kept = |a: &[usize], b: &[usize], but: &[usize]| {
        (0..a.len()).filter(|i| !but.contains(i)).all(|i| a[i] == b[i])
    };
    assert!(kept(&at_first, &now, &[5]), "the other tiles and the objects kept");
    assert_ne!(now[5], at_first[5]);
    let raised = scene(&loaded, &area).instances[5].transform.w_axis;
    assert_eq!(raised.z, 5.0, "a step up");

    // A second tile of that model, and one turned alone: nothing read.
    assert_eq!(set_tiles(&mut loaded, &mut area, &[(6, t(1, 0, 0)), (7, t(0, 2, 0))]), (0, 0));
    as_fresh(&gpu, &game, &loaded, &area, "a model in use, and a turn");
    let then = models(&loaded, &area);
    assert_eq!(then[6], now[5], "the model shared");
    assert_eq!(then[7], at_first[7], "a turned tile keeps its model");

    // A hole and a tile the tileset has not: nothing drawn there.
    assert_eq!(set_tiles(&mut loaded, &mut area, &[(0, t(2, 0, 0)), (1, t(99, 0, 0))]), (0, 0));
    as_fresh(&gpu, &game, &loaded, &area, "a hole and an unknown tile");
    assert_eq!(models(&loaded, &area).len(), 16);

    // Every tile of tst_tile2 set back: its model let go, and read again
    // when a tile has it again.
    let back = [(0, t(0, 0, 0)), (1, t(0, 1, 0)), (5, t(0, 1, 0)), (6, t(0, 2, 0))];
    assert_eq!(set_tiles(&mut loaded, &mut area, &back), (0, 0));
    as_fresh(&gpu, &game, &loaded, &area, "set back");
    assert_eq!(loaded.usage().tile_models, 1, "tst_tile2 let go");
    assert_eq!(set_tiles(&mut loaded, &mut area, &[(5, t(1, 1, 1))]), (1, 1), "read again");
    as_fresh(&gpu, &game, &loaded, &area, "set again");
    assert!(kept(&at_first, &models(&loaded, &area), &[5, 7]), "the rest kept throughout");
}

/// Times a frame's scene and the updates of one creature on an area of a
/// thousand tiles and two thousand objects.
#[test]
#[ignore = "timed by hand, in release"]
fn one_creature_moved_costs_little() {
    let (game, reads) = game();
    let Some(gpu) = gpu() else { return };
    let names = ["tst_box", "tst_pole", "tst_crate"];
    let objects = (0..2000)
        .map(|i| {
            let at = Vec3::new((i % 320) as f32 + 0.5, (i / 320) as f32 * 40.0 + 2.0, 0.0);
            // (Two hundred looks: the same models, other texture names.)
            let mut look = Preview::model(names[i % 3]);
            look.base.textures.insert("white".into(), format!("look{}", i % 200));
            let kind = if i == 0 { ObjectKind::Creature } else { ObjectKind::Placeable };
            Object::new(kind, at, 0.0, Look::Model(look))
        })
        .collect();
    let mut area = area(&game, 32, objects);
    let t = Instant::now();
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    println!("built: {:.1} ms", ms(t.elapsed()));
    let frames = 200;
    let median = |mut took: Vec<Duration>| {
        took.sort();
        ms(took[took.len() / 2])
    };
    let before = reads.load(Ordering::Relaxed);
    let mut moved = Vec::new();
    let mut scenes = Vec::new();
    let mut updated = Vec::new();
    for f in 0..frames {
        let t = Instant::now();
        area.objects[0].move_to(Vec3::new(5.0 + f as f32 * 0.01, 5.0, 0.0), 0.0);
        moved.push(t.elapsed());
        let t = Instant::now();
        let scene = loaded.scene(&area, &view(&area));
        scenes.push(t.elapsed());
        assert!(!scene.instances.is_empty());
        let t = Instant::now();
        loaded.update_objects(&gpu, &game, &area, &[0]);
        updated.push(t.elapsed());
    }
    // An object put in and taken out, each frame.
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for f in 0..frames {
        let o = Object::new(
            ObjectKind::Placeable,
            Vec3::new(f as f32, 9.0, 0.0),
            0.0,
            model("tst_box"),
        );
        let t = Instant::now();
        area.objects.push(AreaObject::from_values(5000, o));
        loaded.update_objects(&gpu, &game, &area, &[]);
        added.push(t.elapsed());
        let t = Instant::now();
        let last = area.objects.len() - 1;
        area.objects.remove(last);
        loaded.remove_object(&area, last);
        removed.push(t.elapsed());
    }
    println!(
        "an object put in (update_objects): {:.3} ms; taken out (remove_object): {:.3} ms",
        median(added),
        median(removed)
    );
    assert_eq!(reads.load(Ordering::Relaxed), before, "a model read again");
    let t = Instant::now();
    loaded.update(&gpu, &game, &area);
    let whole = t.elapsed();
    println!(
        "one creature moved: {:.4} ms; the frame's scene: {:.2} ms; its look shown anew \
         (update_objects): {:.3} ms; every object and tile (update): {:.2} ms",
        median(moved),
        median(scenes),
        median(updated),
        ms(whole)
    );
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// What a scene draws, in full: each instance's model, place, pose, mesh
/// states and textures replaced, and whether it is a tile and casts and
/// receives shadows; and the lights.
fn in_full(scene: &Scene) -> (Vec<String>, String) {
    let at = |m: &glam::Mat4| m.to_cols_array().map(|v| (v * 1000.0).round() / 1000.0);
    let instances = (scene.instances.iter())
        .map(|i| {
            let pose = i.pose.as_ref().map(|p| p.iter().map(at).collect::<Vec<_>>());
            let textures = i.textures.as_ref().map(|t| {
                let mut t: Vec<_> = t.iter().collect();
                t.sort_by(|a, b| a.0.cmp(b.0));
                format!("{t:?}")
            });
            format!(
                "{} {:?} tile {} casts {} receives {} pose {pose:?} state {:?} textures {textures:?}",
                i.model.model.name,
                at(&i.transform),
                i.tile,
                i.casts_shadows,
                i.receives_shadows,
                i.state,
            )
        })
        .collect();
    (instances, format!("{:?}", scene.lights))
}

/// The tiles' part of the scene is kept from one scene to the next
/// (`AreaScene::counts`: `tiles_remade`, `instances_rebuilt`), and made
/// anew for each change it is made of, each time the same as a scene made
/// afresh: a tile edited, a tile's lights, a tile set to another model
/// (loaded anew), a tile hidden, and the view's shadows, fade and night.
/// The camera's move and the clock keep it: only the tile that plays an
/// animation is posed anew.
#[test]
fn kept_tiles_follow_every_change_as_a_scene_made_afresh() {
    let (game, _) = game();
    let Some(gpu) = gpu() else { return };
    let mut area = area(&game, 3, Vec::new());
    area.tiles[4].model = Some("tst_anim".into());
    area.tiles[5].model = Some("tst_fade".into());
    area.tiles[8].model = Some("tst_retex".into());
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    let mut v = view(&area);
    let mut hidden: Vec<usize> = Vec::new();
    // A scene of the kept tiles: the same as a scene made afresh, and
    // made anew (`remade`) or not.
    let check = |loaded: &AreaScene,
                 area: &AreaModel,
                 v: &View,
                 hidden: &[usize],
                 what: &str,
                 remade: bool| {
        let now = loaded.scene_hiding(area, v, hidden);
        let counts = loaded.counts();
        let fresh = AreaScene::new(&gpu, &game, area).scene_hiding(area, v, hidden);
        assert_eq!(in_full(&now), in_full(&fresh), "{what}: not as a scene made afresh");
        assert_eq!(counts.tiles_remade, usize::from(remade), "{what}: made anew?");
        counts
    };
    let first = check(&loaded, &area, &v, &hidden, "the first scene", true);
    assert_eq!(first.instances_rebuilt, 9);
    // The clock and the camera: kept, the animated tile alone posed anew.
    v.time += 0.25;
    v.camera *= 1.5;
    v.player = Some((Vec3::new(5.0, 5.0, 0.0), 1.0));
    let kept = check(&loaded, &area, &v, &hidden, "the clock and the camera", false);
    assert_eq!((kept.tiles_animated, kept.instances_rebuilt), (1, 1), "{kept:?}");
    v.time += 0.25;
    let kept = check(&loaded, &area, &v, &hidden, "the clock again", false);
    assert_eq!(kept.instances_rebuilt, 1);
    // A tile edited: turned, raised.
    area.tiles[1].orientation = 2;
    area.tiles[2].height = 1;
    area.tiles[2].position.z += area.height_step;
    check(&loaded, &area, &v, &hidden, "tiles turned and raised", true);
    check(&loaded, &area, &v, &hidden, "and kept after", false);
    // A tile's lights and animation loops.
    area.tiles[3].main_lights = [4, 9];
    area.tiles[3].source_lights = [2, 0];
    check(&loaded, &area, &v, &hidden, "a tile's lights", true);
    area.tiles[3].anim_loops = [true, false, false];
    check(&loaded, &area, &v, &hidden, "a tile's animation loop", true);
    // A tile's replacement texture, on a tile that draws it.
    area.tiles[8].replace_texture = Some("tst_other".into());
    check(&loaded, &area, &v, &hidden, "a tile's texture replaced", true);
    check(&loaded, &area, &v, &hidden, "and kept after", false);
    let full = in_full(&loaded.scene_hiding(&area, &v, &hidden)).0;
    assert!(full.iter().any(|i| i.contains("tst_other")), "the texture compared: {full:?}");
    // A tile set to another model: loaded anew.
    area.tiles[6].model = Some("tst_tile2".into());
    loaded.update_tiles(&gpu, &game, &area, &[6]);
    check(&loaded, &area, &v, &hidden, "a tile's model loaded", true);
    check(&loaded, &area, &v, &hidden, "and kept after", false);
    // A tile hidden, and shown again.
    hidden.push(7);
    check(&loaded, &area, &v, &hidden, "a tile hidden", true);
    hidden.clear();
    check(&loaded, &area, &v, &hidden, "shown again", true);
    // The view's switches.
    for (what, switched) in [
        ("shadows", View { shadows: !v.shadows, ..v }),
        ("fade", View { fade: !v.fade, ..v }),
        ("night", View { night: !v.night, ..v }),
    ] {
        check(&loaded, &area, &switched, &hidden, what, true);
        check(&loaded, &area, &switched, &hidden, &format!("{what}, kept after"), false);
        check(&loaded, &area, &v, &hidden, &format!("{what} back"), true);
    }
}

/// A kept tile with a source light burning on it moves as the clock goes,
/// as a tile that plays an animation does: its flame (`fx_flame01` at
/// the tile's `sl1`) is posed anew each scene, as a scene made afresh
/// poses it, with no animation of the tile's own.
#[test]
fn a_kept_tile_s_flame_burns_on_as_the_clock_goes() {
    let (game, _) = game();
    let Some(gpu) = gpu() else { return };
    let mut area = area(&game, 2, Vec::new());
    area.tiles[1].model = Some("tst_torch".into());
    area.tiles[1].source_lights = [2, 0];
    let loaded = AreaScene::new(&gpu, &game, &area);
    let mut v = view(&area);
    let first = loaded.scene(&area, &v);
    let flames =
        |s: &Scene| s.instances.iter().filter(|i| i.model.model.name == "fx_flame01").count();
    assert_eq!(flames(&first), 1, "the flame burns at the torch's sl1");
    assert_eq!(loaded.counts().tiles_remade, 1);
    for step in 1..=3 {
        v.time += 0.25;
        let now = loaded.scene(&area, &v);
        let counts = loaded.counts();
        let fresh = AreaScene::new(&gpu, &game, &area).scene(&area, &v);
        assert_eq!(in_full(&now), in_full(&fresh), "step {step}: not as a scene made afresh");
        assert_eq!(counts.tiles_remade, 0, "step {step}: kept");
        assert_eq!((counts.tiles_animated, counts.tiles_moving), (0, 1), "step {step}");
        assert_eq!(counts.instances_rebuilt, 2, "step {step}: the torch and its flame posed anew");
    }
}

/// The tiles with emitters are found once (`AreaScene::counts`: the
/// nodes looked at, `scan_nodes`) and kept while the tiles and their
/// models are as they were; each frame's particles are those a scene
/// made afresh each frame gives (the same simulations moved on by the
/// same steps), before and after a tile is set to the smoking model and
/// one turned.
#[test]
fn kept_emitters_follow_the_tiles_as_particles_found_afresh() {
    let (game, _) = game();
    let Some(gpu) = gpu() else { return };
    let mut area = area(&game, 3, Vec::new());
    area.tiles[2].model = Some("tst_smoke".into());
    area.tiles[4].model = Some("tst_anim".into());
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    let mut v = view(&area);
    let camera = mg_render::Camera::orbit(Vec3::new(15.0, 15.0, 0.0), 40.0, 0.3, 0.8).view();
    let (mut kept_sims, mut fresh_sims) = (Default::default(), Default::default());
    let batches = |b: &[mg_render::particles::ParticleBatch]| {
        b.iter().map(|b| format!("{:?} {:?}", b.texture, b.vertices)).collect::<Vec<_>>()
    };
    // (Each frame twice, on simulations of their own: as kept, then found
    // afresh, what is kept let go of by an update of no tile. One scene
    // for both: a tile's simulation is told by its model's place.)
    let mut frames = |loaded: &mut AreaScene, area: &AreaModel, v: &mut View, what: &str| {
        let mut scans = Vec::new();
        for _ in 0..5 {
            v.time += 0.1;
            let now = loaded.particles(area, v, &mut kept_sims, 0.1, camera);
            scans.push(loaded.counts().scan_nodes);
            loaded.update_tiles(&gpu, &game, area, &[]);
            let then = loaded.particles(area, v, &mut fresh_sims, 0.1, camera);
            assert!(loaded.counts().scan_nodes > 0, "{what}: found afresh");
            let alpha = now.iter().take(2).map(|b| b.vertices[0].color[3]).collect::<Vec<_>>();
            assert_eq!(alpha, [0.25, if v.night { 0.5 } else { 0.75 }], "{what}: chimney keys");
            assert_eq!(batches(&now), batches(&then), "{what}: not as found afresh");
        }
        scans
    };
    v.night = false;
    let scans = frames(&mut loaded, &area, &mut v, "at first");
    assert!(scans[0] > 0 && scans[1..].iter().all(|&n| n == 0), "found once: {scans:?}");
    // A second smoking tile: found again, once.
    area.tiles[6].model = Some("tst_smoke".into());
    loaded.update_tiles(&gpu, &game, &area, &[6]);
    v.night = true;
    let scans = frames(&mut loaded, &area, &mut v, "a tile set to smoke");
    assert!(scans[0] > 0 && scans[1..].iter().all(|&n| n == 0), "found again: {scans:?}");
    // A tile turned (the area alone edited): found again.
    area.tiles[2].orientation = 1;
    let scans = frames(&mut loaded, &area, &mut v, "a smoking tile turned");
    assert!(scans[0] > 0 && scans[1..].iter().all(|&n| n == 0), "found again: {scans:?}");
}
