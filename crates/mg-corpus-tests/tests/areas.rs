//! Every shipped area as the area editor shows it: its tileset and every
//! tile's model load; every creature, door, item and placeable has a
//! preview; objects stand on the ground its walkmeshes make (sounds 1.5 m
//! above it); and, with a GPU, every model loads and the area renders.
//!
//! Some shipped placeables show nothing in the game either: Wyvern Crown of
//! Cormyr's hak blanks the placeables.2da rows its trees and benches use,
//! and Doom of Icewind Dale places a reserved row (model `USER`). A
//! placeable without a preview must be one of those: its row names no
//! model, or one that does not exist.

use std::collections::HashMap;
use std::time::Instant;

use mg_area::{AreaModel, AreaScene, ObjectKind, View, overview};
use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct};
use mg_render::Renderer;
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_set::Tileset;
use mg_testkit::corpus;

use crate::area_common::{each_module, gpu, shared_game, shared_gpu};

#[test]
fn every_shipped_area_opens_and_renders() {
    let root = corpus!();
    let gpu = gpu();
    if gpu.is_none() {
        eprintln!("no GPU: models and rendering not checked");
    }
    let mut renderer = gpu.as_ref().map(|g| Renderer::new(g, wgpu::TextureFormat::Rgba8Unorm, 1));
    let mut failures = Vec::new();
    let (mut areas, mut tiles, mut objects, mut rendered, mut invisible) = (0, 0, 0, 0, 0);
    let start = Instant::now();
    let mut standing: std::collections::BTreeMap<ObjectKind, (usize, usize)> = Default::default();
    let mut hooked = (0usize, 0usize);
    each_module(&root, |opened| {
        let (module_name, m, game) = (&opened.name, &opened.module, &opened.game);
        let missing_haks = &opened.missing_haks;
        assert!(missing_haks.is_empty(), "{module_name}: haks missing: {missing_haks:?}");
        if let Some(r) = &mut renderer {
            r.clear_textures();
        }
        let mut tilesets: HashMap<ResRef, Option<Tileset>> = HashMap::new();
        for area in m.areas().unwrap() {
            let at = format!("{module_name}/{area}");
            let gff = |t: ResType| {
                let data = game.resman.get(&ResKey::new(area, t)).ok()?;
                Gff::read(&data).ok()
            };
            let (Some(are), Some(git)) = (gff(ResType::ARE), gff(ResType::GIT)) else {
                failures.push(format!("{at}: ARE or GIT missing or unreadable"));
                continue;
            };
            let tileset = are.root.resref("Tileset").and_then(|r| {
                tilesets.entry(r).or_insert_with(|| mg_area::tileset(game, r).ok()).clone()
            });
            let model = AreaModel::read(game, &are.root, &git.root, tileset.as_ref());
            areas += 1;
            tiles += model.tiles.len();
            objects += model.objects.len();
            for p in &model.problems {
                failures.push(format!("{at}: {p}"));
            }
            // Objects stand on the ground: the walkmesh under them is at
            // their height.
            let ground = mg_area::walk::Ground::new(game, &model);
            for o in &model.objects {
                if o.kind.has_outline() {
                    continue;
                }
                let e = standing.entry(o.kind).or_insert((0, 0));
                e.1 += 1;
                // Sounds stand 1.5 m above it.
                let lift = if o.kind == ObjectKind::Sound { mg_area::SOUND_HEIGHT } else { 0.0 };
                let h = ground.height(o.position.truncate(), o.position.z - lift);
                if h.is_some_and(|z| (z + lift - o.position.z).abs() < 0.02) {
                    e.0 += 1;
                }
            }
            // Doors stand on the tiles' door hooks, turned as the hook is
            // (or the other way: a doorway has a hook on each side, and
            // Reverse Door turns a door round).
            for o in model.objects.iter().filter(|o| o.kind == ObjectKind::Door) {
                hooked.1 += 1;
                let turn = |a: f32, b: f32| {
                    let d = (a - b).rem_euclid(std::f32::consts::PI);
                    d.min(std::f32::consts::PI - d)
                };
                if model.hooks_at(o.position).any(|h| turn(h.bearing, o.rotation) < 0.01) {
                    hooked.0 += 1;
                }
            }
            let placeables = git.root.list(ObjectKind::Placeable.list()).unwrap_or(&[]);
            for o in &model.objects {
                let Some(p) = &o.problem else { continue };
                if o.kind == ObjectKind::Placeable && shows_nothing(game, &placeables[o.index]) {
                    invisible += 1;
                    continue;
                }
                failures.push(format!("{at}: {:?} {} ({:?}): {p}", o.kind, o.index, o.tag));
            }
            let (Some(gpu), Some(r)) = (&gpu, &mut renderer) else { continue };
            let loaded = AreaScene::new(gpu, game, &model);
            if !loaded.missing.is_empty() {
                failures.push(format!("{at}: models not found: {:?}", loaded.missing));
            }
            let scene = loaded.scene(&model, &View { fog: false, ..View::of(&model) });
            let img = r.render_image(gpu, &game.resman, &scene, &overview(&model), 96, 72);
            let first = &img.data[..4];
            if img.data.chunks(4).all(|p| p == first) {
                failures.push(format!("{at}: renders blank"));
            }
            rendered += 1;
        }
    });
    eprintln!(
        "{areas} areas ({tiles} tiles, {objects} objects, {invisible} placeables the data leaves \
         invisible), {rendered} rendered, in {:.0?}",
        start.elapsed()
    );
    // Creatures, waypoints and stores are placed on the ground; sounds
    // above it; placeables, doors and items are often lifted (onto tables,
    // walls) or on door hooks at the area's edge.
    // (The shares are the whole game's: a sample of its modules gets some
    // slack.)
    let slack = if mg_testkit::full_corpus() { 0.0 } else { 0.05 };
    for (kind, (on, all)) in &standing {
        let share = *on as f64 / *all as f64;
        eprintln!("{kind:?}: {on} of {all} on the ground ({:.1}%)", share * 100.0);
        let least = match kind {
            ObjectKind::Creature | ObjectKind::Waypoint | ObjectKind::Store => 0.95,
            ObjectKind::Sound => 0.7,
            _ => 0.6,
        };
        assert!(share >= least - slack, "{kind:?}: only {:.1}% on the ground", share * 100.0);
    }
    let share = hooked.0 as f64 / hooked.1 as f64;
    eprintln!("doors on hooks: {} of {} ({:.1}%)", hooked.0, hooked.1, share * 100.0);
    assert!(share > 0.9 - slack, "only {:.1}% of the doors stand on hooks", share * 100.0);
    assert!(areas > mg_testkit::at_least(1000, 6), "only {areas} areas");
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// Whether the game shows nothing for a placeable: its placeables.2da row
/// names no model, or a model that does not exist.
fn shows_nothing(game: &GameData, placeable: &Struct) -> bool {
    let Ok(table) = game.table("placeables") else { return false };
    let row = placeable.integer("Appearance").unwrap_or(-1);
    let model = usize::try_from(row).ok().and_then(|r| table.get(r, "ModelName"));
    match model.map(str::trim) {
        None | Some("" | "****") => true,
        Some(m) => game.resman.get_named(m, ResType::MDL).is_err(),
    }
}

/// An area read again after an edit of some of its objects alone reads
/// just those (`AreaModel::changed_objects`, `read_objects`; where they
/// were only moved or locked, `place_objects`, their looks kept), and is then
/// what reading it whole gives: an object moved, given another
/// appearance, a variable, its lock; an edit of anything else of the GIT
/// (an object added, the area's music) asks for it to be read whole, and
/// a GIT as it was changes nothing. Held on the most crowded area of the
/// first shipped module.
#[test]
fn an_area_reads_again_only_the_objects_an_edit_changed() {
    use mg_gff::Value;
    let root = corpus!();
    let mut done = false;
    each_module(&root, |opened| {
        if done {
            return;
        }
        done = true;
        let game = &opened.game;
        let gff = |a: ResRef, t: ResType| -> Option<Gff> {
            Gff::read(&game.resman.get(&ResKey::new(a, t)).ok()?).ok()
        };
        let count = |g: &Gff| -> usize {
            ObjectKind::ALL.iter().map(|k| g.root.list(k.list()).map_or(0, <[Struct]>::len)).sum()
        };
        let (area, are, git) = opened
            .module
            .areas()
            .unwrap()
            .into_iter()
            .filter_map(|a| Some((a, gff(a, ResType::ARE)?, gff(a, ResType::GIT)?)))
            .max_by_key(|(_, _, git)| count(git))
            .expect("an area");
        let set = are.root.resref("Tileset").and_then(|r| mg_area::tileset(game, r).ok());
        let was = AreaModel::read(game, &are.root, &git.root, set.as_ref());
        let kinds: Vec<ObjectKind> =
            [ObjectKind::Placeable, ObjectKind::Creature, ObjectKind::Door]
                .into_iter()
                .filter(|k| git.root.list(k.list()).is_some_and(|l| l.len() > 1))
                .collect();
        assert!(!kinds.is_empty(), "{area}: objects to edit");
        eprintln!("{}/{area}: {} objects, editing {kinds:?}", opened.name, count(&git));
        // An edit of the GIT: the object `i` of `kind` changed by `change`.
        let edited = |kind: ObjectKind, i: usize, change: &dyn Fn(&mut Struct)| -> Gff {
            let mut g = git.clone();
            change(&mut g.root.list_mut(kind.list()).unwrap()[i]);
            g
        };
        // (Named, each an edit of an object's struct.)
        type Change<'a> = (&'a str, &'a dyn Fn(&mut Struct));
        let edits: [Change; 4] = [
            ("moved", &|s: &mut Struct| {
                let x = s.float("X").or(s.float("XPosition")).unwrap_or(0.0);
                s.set(if s.contains("X") { "X" } else { "XPosition" }, Value::Float(x + 1.5));
            }),
            ("another appearance", &|s: &mut Struct| {
                let a = s.integer("Appearance").unwrap_or(0);
                s.set("Appearance", Value::Dword(u32::try_from(a + 1).unwrap_or(1)));
            }),
            ("a variable", &|s: &mut Struct| {
                let mut v = Struct::new(0);
                v.set("Name", Value::String(b"mg_test".to_vec()));
                v.set("Type", Value::Dword(1));
                v.set("Value", Value::Int(7));
                let mut list = s.list("VarTable").map(<[Struct]>::to_vec).unwrap_or_default();
                list.push(v);
                s.set("VarTable", Value::List(list));
            }),
            ("locked", &|s: &mut Struct| s.set(mg_area::LOCKED, Value::Byte(1))),
        ];
        for kind in &kinds {
            let last = git.root.list(kind.list()).unwrap().len() - 1;
            for (what, change) in &edits {
                for i in [0, last] {
                    let now = edited(*kind, i, *change);
                    let changed = AreaModel::changed_objects(&git.root, &now.root);
                    assert_eq!(changed, Some(vec![(*kind, i)]), "{kind:?} {i} {what}");
                    let mut read = was.clone();
                    read.read_objects(game, &now.root, &changed.unwrap());
                    let whole = AreaModel::read(game, &are.root, &now.root, set.as_ref());
                    assert!(read.objects == whole.objects, "{kind:?} {i} {what}: as read whole");
                    // Moved or locked: its look kept, the rest read again.
                    if matches!(*what, "moved" | "locked") {
                        let mut placed = was.clone();
                        placed.place_objects(&now.root, &[(*kind, i)]);
                        assert!(placed.objects == whole.objects, "{kind:?} {i} {what}: placed");
                    }
                }
            }
        }
        // Several at once.
        let kind = kinds[0];
        let mut now = edited(kind, 0, edits[0].1);
        now.root.list_mut(kind.list()).unwrap()[1].set(mg_area::LOCKED, Value::Byte(1));
        let changed = AreaModel::changed_objects(&git.root, &now.root).unwrap();
        assert_eq!(changed, [(kind, 0), (kind, 1)]);
        let mut read = was.clone();
        read.read_objects(game, &now.root, &changed);
        let whole = AreaModel::read(game, &are.root, &now.root, set.as_ref());
        assert!(read.objects == whole.objects, "two at once");
        // The rest: read whole.
        let mut added = git.clone();
        let copy = added.root.list(kind.list()).unwrap()[0].clone();
        added.root.list_mut(kind.list()).unwrap().push(copy);
        assert_eq!(AreaModel::changed_objects(&git.root, &added.root), None, "an object added");
        let mut music = git.clone();
        let mut props = Struct::new(100);
        props.set("MusicDay", Value::Int(3));
        music.root.set("AreaProperties", Value::Struct(props));
        assert_eq!(AreaModel::changed_objects(&git.root, &music.root), None, "the area's music");
        assert_eq!(AreaModel::changed_objects(&git.root, &git.root), Some(Vec::new()));
    });
}

/// A waypoint is drawn as the flag of its appearance (waypoint.2da: blue,
/// red, green, yellow); one without an appearance has none, and no problem.
#[test]
fn waypoints_show_their_flags() {
    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let flag = |appearance: u8| {
        let mut w = mg_module::instances::walk_waypoint(b"WP", [0.0; 3]);
        w.set("Appearance", mg_gff::Value::Byte(appearance));
        let o = mg_area::AreaObject::read(&game, ObjectKind::Waypoint, 0, &w);
        assert_eq!(o.problem, None);
        o.preview.map(|p| p.base.model)
    };
    let flags: Vec<Option<String>> = (1..=4).map(flag).collect();
    let names = ["gi_waypoint01", "gi_waypoint02", "gi_waypoint03", "gi_waypoint04"];
    assert_eq!(flags, names.map(|n| Some(n.to_string())));
    assert_eq!(flag(0), None);
    assert_eq!(flag(200), None);
}

/// A store is drawn as the game's marker for one (`gi_store`), a model
/// in the scene, so that what stands in front of it hides it.
#[test]
fn stores_show_their_marker() {
    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let store = Struct::new(0);
    let o = mg_area::AreaObject::read(&game, ObjectKind::Store, 0, &store);
    assert_eq!(o.problem, None);
    assert_eq!(o.preview.map(|p| p.base.model).as_deref(), Some("gi_store"));
    assert!(ObjectKind::Store.is_marker() && !ObjectKind::Placeable.is_marker());
}

/// A sound is drawn as the game's marker for its kind: heard everywhere in
/// the area, from a random position, or from where it stands.
#[test]
fn sounds_show_their_markers() {
    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let marker = |positional: u8, random: u8| {
        let mut s = Struct::new(0);
        s.set("Positional", mg_gff::Value::Byte(positional));
        s.set("RandomPosition", mg_gff::Value::Byte(random));
        let o = mg_area::AreaObject::read(&game, ObjectKind::Sound, 0, &s);
        assert_eq!(o.problem, None);
        o.preview.map(|p| p.base.model)
    };
    assert_eq!(marker(0, 0).as_deref(), Some("gi_sound_area"));
    assert_eq!(marker(1, 1).as_deref(), Some("gi_sound_rndm"));
    assert_eq!(marker(1, 0).as_deref(), Some("gi_sound_pos"));
    // Sounds have no arrow to fall back to; stores and waypoints do.
    assert!(ObjectKind::Sound.is_marker() && !ObjectKind::Sound.has_arrow());
    assert!(ObjectKind::Store.has_arrow() && ObjectKind::Waypoint.has_arrow());
}

/// The area view's Animations switch: off, a placed creature holds the
/// pose its idle animation starts with, whatever the time.
#[test]
fn placed_objects_hold_still_when_not_animated() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Still", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Field".into(), tileset, width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let key = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    let bandit = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
    let items = |r: ResRef| {
        Gff::read(&game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?).ok().map(|g| g.root)
    };
    let placing = Placing { game: &game, item: &items };
    let at = Placement { position: [10.0, 10.0, 0.0], rotation: 0.0 };
    let placed = instance(&placing, ResType::UTC, &bandit, at, &[]).unwrap();
    let mut git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    git.root.set(ObjectKind::Creature.list(), mg_gff::Value::List(vec![placed]));
    let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    let model = AreaModel::read(&game, &are.root, &git.root, Some(&set));
    assert_eq!(model.objects.len(), 1);
    let loaded = AreaScene::new(&gpu, &game, &model);
    // The poses of what is drawn where the creature stands.
    let poses = |time: f32, animate: bool| -> Vec<Vec<glam::Mat4>> {
        let view = View { time, animate, fog: false, ..View::of(&model) };
        let here = glam::Vec3::new(10.0, 10.0, 0.0);
        let scene = loaded.scene(&model, &view);
        let stands = scene
            .instances
            .iter()
            .filter(|i| i.transform.transform_point3(glam::Vec3::ZERO).distance(here) < 0.01);
        stands.filter_map(|i| i.pose.as_deref().cloned()).collect()
    };
    assert!(!poses(0.0, true).is_empty(), "the creature is posed");
    assert_ne!(poses(0.4, true), poses(1.3, true), "animated, its pose changes with the time");
    assert_eq!(poses(0.4, false), poses(1.3, false), "still, it doesn't");
    assert_eq!(poses(1.3, false), poses(0.0, true), "it holds its animation's start");
}

/// A model that breaks what builds it is left out, the failure noted, and
/// the rest of the area drawn: one model can't take the toolset down.
#[test]
fn a_model_that_fails_is_left_out_and_the_area_still_drawn() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    // Alone across this test because mg_render::guard::fail_on is process-global.
    mg_testkit::gpu::alone();
    let Some(gpu) = shared_gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Fails", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Field".into(), tileset, width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [10.0, 10.0, 0.0], rotation: 0.0 };
    let placed = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
    let mut git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    git.root.set(ObjectKind::Placeable.list(), mg_gff::Value::List(vec![placed]));
    let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    let model = AreaModel::read(&game, &are.root, &git.root, Some(&set));
    let name = model.objects[0].preview.as_ref().expect("the chest's model").base.model.clone();
    let here = glam::Vec3::new(10.0, 10.0, 0.0);
    let drawn_here = |scene: &AreaScene| {
        let view = View { fog: false, ..View::of(&model) };
        let frame = scene.scene(&model, &view);
        let at = |i: &&mg_render::scene::Instance| {
            i.transform.transform_point3(glam::Vec3::ZERO).distance(here) < 0.01
        };
        (frame.instances.iter().filter(at).count(), frame.instances.len())
    };
    // As it should be: the chest is drawn.
    let sound = AreaScene::new(&gpu, &game, &model);
    let (chest_drawn, all) = drawn_here(&sound);
    assert!(chest_drawn > 0 && all > chest_drawn);
    let _ = mg_render::guard::take_failures();

    // (Back to no failing model, whatever the test does.)
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            mg_render::guard::fail_on(None);
        }
    }
    // (gpu::alone() was acquired at the start of this test before creating Gpu.)
    let _reset = Reset;
    mg_render::guard::fail_on(Some(&name));
    let broken = AreaScene::new(&gpu, &game, &model);
    let (chest_drawn, tiles) = drawn_here(&broken);
    assert_eq!(chest_drawn, 0, "the chest is left out");
    assert_eq!(tiles, all - 1, "the tiles are drawn as before");
    let failures = mg_render::guard::take_failures();
    assert_eq!(failures, [format!("{name}: made to fail")]);
    assert!(mg_render::guard::take_failures().is_empty(), "told once");
}

/// A tile whose model fails is left out with its grass: the tufts that
/// grow on its walkmesh would stand over ground not drawn (the renderer
/// watch counts what they draw as the area's ground).
#[test]
fn a_tile_that_fails_is_left_out_with_its_grass() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    // Alone across this test because mg_render::guard::fail_on is process-global.
    mg_testkit::gpu::alone();
    let Some(gpu) = shared_gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Fails", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Field".into(), tileset, width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    let (id, tile) = set.tiles.iter().enumerate().find(|(_, t)| !t.model.is_empty()).unwrap();
    let name = tile.model.to_ascii_lowercase();
    let mut are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    for t in are.root.list_mut("Tile_List").unwrap() {
        t.set("Tile_ID", mg_gff::Value::Int(id as i32));
    }
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let model = AreaModel::read(&game, &are.root, &git.root, Some(&set));
    let camera = mg_render::Camera {
        eye: glam::Vec3::new(10.0, -10.0, 25.0),
        target: glam::Vec3::new(10.0, 10.0, 0.0),
        fov_y: 0.8,
        near: 0.1,
        far: 200.0,
    };
    let grass = |scene: &AreaScene| {
        let sight = mg_area::Sight::of(&camera, 4.0 / 3.0);
        let view = View { fog: false, grass: Some(sight), ..View::of(&model) };
        let frame = scene.scene(&model, &view);
        frame.instances.iter().filter(|i| i.grass).count()
    };
    let sound = AreaScene::new(&gpu, &game, &model);
    assert!(grass(&sound) > 0, "grass grows on {name}");
    let _ = mg_render::guard::take_failures();
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            mg_render::guard::fail_on(None);
        }
    }
    let _reset = Reset;
    mg_render::guard::fail_on(Some(&name));
    let broken = AreaScene::new(&gpu, &game, &model);
    assert_eq!(broken.failed_tiles(&model, &[]).len(), 4, "the tiles failed");
    assert_eq!(grass(&broken), 0, "no grass over the tiles left out");
}

/// The Tile Border: with it on, the scene holds the tileset's edge tiles
/// past the area's edge (ttr01's grass, five deep on each side and five
/// by five past each corner) in the material the client gives them, half
/// the sun's diffuse; off, nothing past the edge; the area's own the same
/// either way. A city's (tcn01) has its edge tiles too, and an
/// interior's walls (tic01's `Wall`) the wall's black cap
/// (`tic01_o20_01`), as the client draws black past them. Past the border
/// is the fog's color, as the client clears to it.
#[test]
fn the_tile_border_is_drawn_past_the_edge_when_asked_for() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Border", &mut rng).unwrap();
    // (Three by three: three tiles a side, five deep, and four corners'
    // squares of 25.)
    let expected = 4 * 3 * 5 + 4 * 25;
    for name in ["ttr01", "tcn01", "tic01"] {
        let tileset = ResRef::from_str(name).unwrap();
        let spec = AreaSpec { name: name.into(), tileset, width: 3, height: 3 };
        let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
        let objects = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
        let set = mg_area::tileset(&game, tileset).unwrap();
        let model = AreaModel::read(&game, &are.root, &objects.root, Some(&set));
        assert_eq!(model.border.len(), expected, "{name}: its border's tiles");
        if name == "tic01" {
            assert!(model.border.iter().all(|b| b.model == "tic01_o20_01"), "the wall's cap");
        }
        let loaded = AreaScene::new(&gpu, &game, &model);
        let outside = |i: &&mg_render::scene::Instance| {
            let at = i.transform.w_axis;
            !(0.0..=30.0).contains(&at.x) || !(0.0..=30.0).contains(&at.y)
        };
        let view = |border: bool| View { fog: false, border, ..View::of(&model) };
        let off = loaded.scene(&model, &view(false));
        let on = loaded.scene(&model, &view(true));
        assert_eq!(
            off.instances.iter().filter(outside).count(),
            0,
            "{name}: nothing past the edge"
        );
        let past: Vec<_> = on.instances.iter().filter(outside).collect();
        assert_eq!(past.len(), expected, "{name}: the border drawn");
        let material = mg_area::border::material(on.area.diffuse);
        assert!(past.iter().all(|i| i.material == Some(material) && i.tile), "{name}");
        assert_eq!(on.instances.len() - past.len(), off.instances.len(), "{name}: the area's own");
        // Past it, the fog's color, as the client clears to it (with the
        // fog itself not shown); black with the border off, as in Aurora.
        let fog = mg_area::fog(&model.lighting, view(true).night).color.to_array();
        assert_eq!(on.background, fog, "{name}: the fog's color past the border");
        assert_eq!(off.background, [0.0; 3], "{name}: black without it");
    }
}

/// The skybox and its fade stand on the ground where the camera looks
/// (`View::ground`), as the client's do: a field raised whole by a level
/// (5 m), seen from a camera raised with it, draws the same sky as the
/// field where it was, rows of sky and fade alike (the client's two
/// pictures are the same to the pixel: `sky_under_fog_matches_the_client`
/// in `client_render`); a sky left at 0 under the raised camera shows
/// its fade's band lower.
#[test]
fn the_sky_stands_on_the_ground_the_camera_looks_at() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Sky", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Sky".into(), tileset, width: 4, height: 4 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let mut are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let objects = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    are.root.set("SkyBox", mg_gff::Value::Byte(1));
    are.root.set("SunFogColor", mg_gff::Value::Dword(0xFF));
    let set = mg_area::tileset(&game, tileset).unwrap();
    let field = |level: i32| {
        let mut are = are.clone();
        for t in are.root.list_mut("Tile_List").unwrap() {
            t.set("Tile_Height", mg_gff::Value::Int(level));
        }
        AreaModel::read(&game, &are.root, &objects.root, Some(&set))
    };
    let (low, high) = (field(0), field(1));
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let feet = glam::Vec3::new(20.0, 5.0, 0.0);
    // The game's camera over the player looking north, pitched towards
    // the horizon: the picture's top rows are the sky and its fade.
    let camera = |z: f32| {
        let at = feet + glam::Vec3::Z * z;
        mg_render::Camera::game(at, 90.0, 20.0, 65.0, mg_render::Camera::GAME_FOCUS, 45.0)
    };
    let mut top = |model: &AreaModel, ground: f32, z: f32| {
        let loaded = AreaScene::new(&gpu, &game, model);
        let scene = loaded.scene(model, &View { fog: true, ground, ..View::of(model) });
        let sky = scene.sky.as_ref().expect("a skybox");
        assert_eq!(sky.transform.w_axis.z, ground, "the sky on the ground");
        assert_eq!(scene.sky_fade.as_ref().unwrap().0.transform.w_axis.z, ground, "its fade");
        let img = r.render_image(&gpu, &game.resman, &scene, &camera(z), 256, 192);
        img.data[..256 * 24 * 4].to_vec()
    };
    let level = 5.0;
    let field_sky = top(&low, 0.0, 0.0);
    let raised_sky = top(&high, level, level);
    let differs = |a: &[u8], b: &[u8]| {
        a.iter().zip(b).map(|(x, y)| f64::from(x.abs_diff(*y))).sum::<f64>() / a.len() as f64
    };
    assert!(differs(&field_sky, &raised_sky) < 0.5, "{}", differs(&field_sky, &raised_sky));
    let left_at_0 = top(&high, 0.0, level);
    assert!(differs(&field_sky, &left_at_0) > 2.0, "{}", differs(&field_sky, &left_at_0));
}

/// The area view's Sky (`View::sky`): a skybox is drawn with it on or
/// with the tile border on, with its fade and the fog's color past
/// everything; with both off, none, and black, as in Aurora. An area
/// with no skybox draws none either way, black past its edge.
#[test]
fn the_sky_is_drawn_with_sky_or_the_tile_border() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(6);
    let mut m = new_module(&game, "Sky switch", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Sky".into(), tileset, width: 3, height: 3 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let mut are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let objects = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    let bare = AreaModel::read(&game, &are.root, &objects.root, Some(&set));
    are.root.set("SkyBox", mg_gff::Value::Byte(1));
    let model = AreaModel::read(&game, &are.root, &objects.root, Some(&set));
    let fog = mg_area::fog(&model.lighting, View::of(&model).night).color.to_array();
    let loaded = AreaScene::new(&gpu, &game, &model);
    let scene = |sky: bool, border: bool| {
        loaded.scene(&model, &View { fog: false, sky, border, ..View::of(&model) })
    };
    for (sky, border) in [(true, false), (false, true), (true, true)] {
        let s = scene(sky, border);
        assert!(s.sky.is_some() && s.sky_fade.is_some(), "sky {sky}, border {border}");
        assert_eq!(s.background, fog, "sky {sky}, border {border}: the fog's color past it");
    }
    let off = scene(false, false);
    assert!(off.sky.is_none() && off.sky_fade.is_none(), "neither: no sky");
    assert_eq!(off.background, [0.0; 3], "neither: black");
    // No skybox: Sky changes nothing.
    let loaded = AreaScene::new(&gpu, &game, &bare);
    let s = loaded.scene(&bare, &View { fog: false, sky: true, border: false, ..View::of(&bare) });
    assert!(s.sky.is_none());
    assert_eq!(s.background, [0.0; 3], "no skybox: black past the edge");
}

/// Fade Geometry: a tile's fading meshes (`tilefade` 1: an interior's
/// upper walls) are given no alpha, so they aren't drawn; the others stay,
/// the black strips of `tilefade` 4 too, as Aurora draws them (its Fade
/// Geometry Always kept `ttr01_b06_01`'s `Object654`, 2026-10-30).
#[test]
fn fade_geometry_leaves_out_the_fading_meshes() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Fade", &mut rng).unwrap();
    let tileset = ResRef::from_str("tin01").unwrap();
    let spec = AreaSpec { name: "Room".into(), tileset, width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let mut are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    // A walled tile in the first place (a new area's floor has nothing
    // that fades).
    let walled = set.tiles.iter().position(|t| t.model.eq_ignore_ascii_case("tin01_a01_01"));
    let walled = walled.expect("the tileset's first tile");
    are.root.list_mut("Tile_List").unwrap()[0].set("Tile_ID", mg_gff::Value::Int(walled as i32));
    let model = AreaModel::read(&game, &are.root, &git.root, Some(&set));
    let loaded = AreaScene::new(&gpu, &game, &model);
    // (meshes left out, meshes in all)
    let count = |fade: bool| -> (usize, usize) {
        let view = View { fade, ..View::of(&model) };
        let scene = loaded.scene(&model, &view);
        let gone = |i: &mg_render::scene::Instance| {
            i.state.as_ref().map_or(0, |s| s.meshes.iter().filter(|m| m.hidden).count())
        };
        (
            scene.instances.iter().map(gone).sum(),
            scene.instances.iter().map(|i| i.model.meshes.len()).sum(),
        )
    };
    let (shown, all) = count(false);
    let (faded, all_faded) = count(true);
    assert_eq!((shown, all), (0, all_faded), "nothing left out unless asked");
    assert!(faded > 0 && faded < all, "{faded} of {all} meshes fade");
    // The walled tile's meshes that fade are exactly those of tilefade 1
    // (it has a 4, `Line773`, which stays).
    let mdl = game.resman.get_named("tin01_a01_01", ResType::MDL).unwrap();
    let mdl = mg_mdl::Model::read(&mdl).unwrap();
    let tilefade = |node: usize| match &mdl.nodes[node].kind {
        mg_mdl::NodeKind::Mesh(mesh) => mesh.tilefade,
        _ => 0,
    };
    let view = View { fade: true, ..View::of(&model) };
    let scene = loaded.scene(&model, &view);
    let walled = scene
        .instances
        .iter()
        .find(|i| i.state.as_ref().is_some_and(|s| s.meshes.iter().any(|m| m.hidden)));
    let walled = walled.expect("the walled tile");
    let state = walled.state.as_ref().unwrap();
    let mut by_fade: Vec<(u32, bool)> = walled
        .model
        .meshes
        .iter()
        .zip(&state.meshes)
        .map(|(m, s)| (tilefade(m.node), s.hidden))
        .collect();
    by_fade.sort();
    by_fade.dedup();
    assert!(by_fade.contains(&(4, false)), "a tilefade 4 mesh, kept: {by_fade:?}");
    assert!(by_fade.iter().all(|&(fade, gone)| gone == (fade == 1)), "{by_fade:?}");
}

/// A tile's emitters emit as its animation loops have them: a chimney's
/// smoke with Tile Properties' first loop on, none with it off (a builder
/// saw placeables' particles and not the tiles').
#[test]
fn a_tile_s_emitters_follow_its_animation_loops() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Smoke", &mut rng).unwrap();
    let tileset = ResRef::from_str("tcn01").unwrap();
    let spec = AreaSpec { name: "Street".into(), tileset, width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    let smoking = set.tiles.iter().position(|t| t.model.eq_ignore_ascii_case("tcn01_c01_03"));
    let smoking = smoking.expect("the tile with a chimney") as i32;
    let particles = |on: u8| -> usize {
        let mut are = are.clone();
        // (Every tile the chimney's, so nothing else emits.)
        for tile in are.root.list_mut("Tile_List").unwrap() {
            tile.set("Tile_ID", mg_gff::Value::Int(smoking));
            tile.set("Tile_AnimLoop1", mg_gff::Value::Byte(on));
        }
        let model = AreaModel::read(&game, &are.root, &git.root, Some(&set));
        let loaded = AreaScene::new(&gpu, &game, &model);
        let mut sims = std::collections::HashMap::new();
        let mut view = View::of(&model);
        let mut drawn = Vec::new();
        for _ in 0..40 {
            view.time += 0.1;
            drawn = loaded.particles(&model, &view, &mut sims, 0.1, glam::Mat4::IDENTITY);
        }
        drawn.iter().map(|b| b.vertices.len() / 4).sum()
    };
    assert_eq!(particles(0), 0, "the loop off: no smoke");
    assert!(particles(1) > 0, "the loop on: smoke");
}

/// Water moves: the game ripples its texture by a procedure (`arturo`),
/// and the same area drawn two seconds apart differs where it is water. A
/// builder saw it flat and still.
#[test]
fn water_ripples_with_time() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let game = shared_game(&root);
    let mut rng = fastrand::Rng::with_seed(3);
    let mut m = new_module(&game, "Water", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Lake".into(), tileset, width: 2, height: 2 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let set = mg_area::tileset(&game, tileset).unwrap();
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    // How many pixels differ between the area at 0 and at 2 seconds.
    let mut moved = |tile: Option<&str>| -> usize {
        let mut are = are.clone();
        if let Some(name) = tile {
            let id = set.tiles.iter().position(|t| t.model.eq_ignore_ascii_case(name)).unwrap();
            for t in are.root.list_mut("Tile_List").unwrap() {
                t.set("Tile_ID", mg_gff::Value::Int(id as i32));
            }
        }
        let model = AreaModel::read(&game, &are.root, &git.root, Some(&set));
        let loaded = AreaScene::new(&gpu, &game, &model);
        let mut shot = |time: f32| {
            let view = View { time, ..View::of(&model) };
            let scene = loaded.scene(&model, &view);
            r.render_image(&gpu, &game.resman, &scene, &overview(&model), 96, 72)
        };
        let (a, b) = (shot(0.0), shot(2.0));
        // (To look at: target/test-output/water/.)
        if tile.is_some() {
            let view = View { time: 2.0, ..View::of(&model) };
            let big = r.render_image(
                &gpu,
                &game.resman,
                &loaded.scene(&model, &view),
                &overview(&model),
                480,
                360,
            );
            let file =
                std::fs::File::create(mg_testkit::scratch_dir("water").join("water.png")).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), big.width, big.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(&big.data).unwrap();
        }
        a.data.chunks(4).zip(b.data.chunks(4)).filter(|(x, y)| x != y).count()
    };
    assert_eq!(moved(None), 0, "grass holds still");
    let water = moved(Some("ttr01_b20_01"));
    assert!(water > 500, "water moves: {water} pixels changed");
}

/// Chapter 1's prison floors' light shadows, by night, are drawn by a
/// renderer that drew the Prelude first as by a fresh one. (The Prelude's
/// `m0q1b` casts 106 maps; the lights' atlas kept the tiles of 256 texels
/// it took for them, and `prisonmainfloor` and `prisonsecondflr` differed
/// from a fresh renderer's by 24 and 17 pixels at 512 by 384.)
#[test]
fn light_shadows_after_a_big_area_are_drawn_as_by_a_fresh_renderer() {
    use mg_module::Module;
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let install = GameInstall::new(&root, None, "en");
    let open = |name: &str| {
        let module = Module::open(&root.join("data/nwm").join(name)).unwrap();
        let mut game = shared_game(&root);
        let _ = module.stack_onto(&mut game.resman, &install);
        (module, game)
    };
    let model = |game: &GameData, area: ResRef| {
        let gff = |t: ResType| Gff::read(&game.resman.get(&ResKey::new(area, t)).unwrap()).unwrap();
        let (are, git) = (gff(ResType::ARE), gff(ResType::GIT));
        let set = are.root.resref("Tileset").and_then(|r| mg_area::tileset(game, r).ok());
        AreaModel::read(game, &are.root, &git.root, set.as_ref())
    };
    let view = |m: &AreaModel| View {
        night: true,
        shadows: true,
        creature_shadows: true,
        light_shadows: true,
        ..View::of(m)
    };
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let mut used = Renderer::new(&gpu, fmt, 1);
    let (pm, pg) = open("Prelude.nwm");
    let mut most = 0;
    for area in pm.areas().unwrap() {
        let md = model(&pg, area);
        let loaded = AreaScene::new(&gpu, &pg, &md);
        let scene = loaded.scene(&md, &view(&md));
        used.render_image(&gpu, &pg.resman, &scene, &overview(&md), 512, 384);
        most = most.max(used.drawn.light_maps_drawn);
    }
    assert!(most > 64, "an area of more than 64 maps first: {most}");
    used.clear_textures();
    let (_, cg) = open("Chapter1.nwm");
    let (mut differ, mut drawn) = (Vec::new(), 0);
    for area in ["prisonmainfloor", "prisonsecondflr", "prisonthirdfloor"] {
        let area = ResRef::from_str(area).unwrap();
        let md = model(&cg, area);
        let loaded = AreaScene::new(&gpu, &cg, &md);
        let scene = loaded.scene(&md, &view(&md));
        let a = used.render_image(&gpu, &cg.resman, &scene, &overview(&md), 512, 384);
        let mut fresh = Renderer::new(&gpu, fmt, 1);
        let b = fresh.render_image(&gpu, &cg.resman, &scene, &overview(&md), 512, 384);
        drawn += used.drawn.light_maps_drawn;
        let d = a.data.chunks(4).zip(b.data.chunks(4)).filter(|(x, y)| x != y).count();
        if d > 0 {
            differ.push(format!("{area}: {d} pixels"));
        }
    }
    assert!(drawn > 0, "light shadows drawn");
    assert!(differ.is_empty(), "differ from a fresh renderer's: {differ:?}");
}
