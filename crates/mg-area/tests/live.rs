//! Objects playing at run time (`mg_area::Live`, the animated objects
//! proposal's M2): keyed objects on their own clocks, what they are asked
//! to play blended in, the notices of a one-shot's end and of events, a
//! door's state set through its `AnimationReplace`, particles and picks
//! following the key, and an empty `Live` drawing today's scene.

use std::collections::HashMap;

use glam::{Mat4, Vec3};
use mg_area::pick::Ray;
use mg_area::values::{Area, Look, Object, Tile};
use mg_area::{AreaModel, AreaScene, Live, Notice, ObjectKey, ObjectKind, View};
use mg_core::ResType;
use mg_preview::Preview;
use mg_preview::play::{Mode, Play, Then};
use mg_render::{Instance, Scene};
use mg_resman::{MemContainer, ResKey};
use mg_rules::GameData;

use crate::gpu;

/// An animation of `model` named `name` putting node `node` at x = `from`
/// at its start and `to` at its end (`length` seconds), with `extra`
/// (events) and the `transtime` given.
fn slide(
    model: &str,
    name: &str,
    node: &str,
    (from, to): (f32, f32),
    length: f32,
    transtime: f32,
    extra: &str,
) -> String {
    format!(
        "newanim {name} {model}\n  length {length}\n  transtime {transtime}\n  animroot {model}\n{extra}\
         node dummy {model}\n  parent NULL\nendnode\n\
         node dummy {node}\n  parent {model}\n  positionkey 2\n    0 {from} 0 0\n    {length} {to} 0 0\nendnode\n\
         doneanim {name} {model}\n"
    )
}

/// A model of a dummy `node` carrying a small triangle, playing `anims`.
fn moving(model: &str, node: &str, anims: &[String]) -> String {
    format!(
        "newmodel {model}\nsetsupermodel {model} NULL\nclassification character\n\
         beginmodelgeom {model}\nnode dummy {model}\n  parent NULL\nendnode\n\
         node dummy {node}\n  parent {model}\n  position 0 0 0\nendnode\n\
         node trimesh {model}_mesh\n  parent {node}\n  bitmap white\n  verts 3\n    0 0 0\n    0.5 0 0\n    0 0.5 0\n\
         faces 1\n    0 1 2 1 0 0 0 1\nendnode\n\
         endmodelgeom {model}\n{}donemodel {model}\n",
        anims.concat()
    )
}

/// Game data of a tile, a door (`closed` at x 0, `opened1` at 5,
/// `opened2` at −5, `opening1` from 0 to 5 in 1 s with an event `hit` at
/// 0.5 s; blends in over 0.5 s), a creature (`cpause1` from x 0 to 2 in 2
/// s, `crun` at 10) and a fire (an emitter).
fn game() -> GameData {
    let mut c = MemContainer::new();
    let mut add = |name: &str, text: String| {
        c.insert(ResKey::parse(name, ResType::MDL).unwrap(), text.into_bytes());
    };
    add(
        "tst_tile",
        "newmodel tst_tile\nsetsupermodel tst_tile NULL\nclassification tile\n\
         beginmodelgeom tst_tile\nnode dummy tst_tile\n  parent NULL\nendnode\n\
         endmodelgeom tst_tile\ndonemodel tst_tile\n"
            .into(),
    );
    let d = |name, at, length, transtime, extra| {
        slide("tst_door", name, "hinge", at, length, transtime, extra)
    };
    add(
        "tst_door",
        moving(
            "tst_door",
            "hinge",
            &[
                d("closed", (0.0, 0.0), 1.0, 0.5, ""),
                d("opened1", (5.0, 5.0), 1.0, 0.5, ""),
                d("opened2", (-5.0, -5.0), 1.0, 0.5, ""),
                d("opening1", (0.0, 5.0), 1.0, 0.0, "  event 0.5 hit\n"),
                d("opening3", (0.0, 5.0), 0.75, 0.0, ""),
                d("swing", (0.0, 4.0), 1.0, 0.0, "  event 0.25 left\n  event 0.75 right\n"),
            ],
        ),
    );
    // A creature model whose supermodel has `sup_only`, `crun` and a
    // `walk` it overrides; and a door with a second opening.
    let sup = |name, length| slide("tst_sup", name, "body", (0.0, 1.0), length, 0.0, "");
    add(
        "tst_sup",
        moving(
            "tst_sup",
            "body",
            &[sup("sup_only", 2.5), sup("crun", 1.5), sup("walk", 9.0), sup("cpause1", 7.0)],
        ),
    );
    let kid = |name, length| slide("tst_kid", name, "body", (0.0, 1.0), length, 0.0, "");
    add(
        "tst_kid",
        moving("tst_kid", "body", &[kid("walk", 3.5), kid("cpause1", 2.0)]).replacen(
            "setsupermodel tst_kid NULL",
            "setsupermodel tst_kid tst_sup",
            1,
        ),
    );
    let p = |name, x| slide("tst_chest", name, "lid", (x, x), 1.0, 0.0, "");
    add(
        "tst_chest",
        moving("tst_chest", "lid", &[p("default", 0.0), p("open", 3.0), p("close", -3.0)]),
    );
    let k = |name, at, length| slide("tst_crit", name, "body", at, length, 0.0, "");
    add(
        "tst_crit",
        moving("tst_crit", "body", &[k("cpause1", (0.0, 2.0), 2.0), k("crun", (10.0, 10.0), 1.0)]),
    );
    // A creature wearing a strip of dangly mesh 1 m long hung from a node
    // 2 m up, fixed at its top (constraint 0) and swinging at its foot
    // (128), the node still in its idle and a metre east in `step`.
    let arm = |x: f32| {
        format!(
            "node dummy tst_cape\n  parent NULL\nendnode\nnode dummy tst_cape_arm\n  \
             parent tst_cape\n  positionkey 1\n    0 {x} 0 2\nendnode\n"
        )
    };
    add(
        "tst_cape",
        format!(
            "newmodel tst_cape\nsetsupermodel tst_cape NULL\nclassification character\n\
             beginmodelgeom tst_cape\nnode dummy tst_cape\n  parent NULL\nendnode\n\
             node dummy tst_cape_arm\n  parent tst_cape\n  position 0 0 2\nendnode\n\
             node danglymesh tst_cape_strip\n  parent tst_cape_arm\n  bitmap white\n  \
             displacement 1\n  tightness 3\n  period 4\n  verts 4\n    0 0 0\n    0.2 0 0\n    \
             0 0 -1\n    0.2 0 -1\n  faces 2\n    0 2 1 1 0 0 0 1\n    1 2 3 1 0 0 0 1\n  \
             constraints 4\n    0\n    0\n    128\n    128\nendnode\nendmodelgeom tst_cape\n\
             newanim cpause1 tst_cape\n  length 1\n  transtime 0\n  animroot tst_cape\n{}\
             doneanim cpause1 tst_cape\n\
             newanim step tst_cape\n  length 1\n  transtime 0\n  animroot tst_cape\n{}\
             doneanim step tst_cape\ndonemodel tst_cape\n",
            arm(0.0),
            arm(1.0)
        ),
    );
    add(
        "tst_fire",
        "newmodel tst_fire\nsetsupermodel tst_fire NULL\nclassification EFFECT\n\
         beginmodelgeom tst_fire\nnode dummy tst_fire\n  parent NULL\nendnode\n\
         node emitter fire\n  parent tst_fire\n  xsize 30\n  ysize 30\n  velocity 0.5\n  \
         lifeExp 4\n  sizeStart 1\n  sizeEnd 1\n  birthrate 20\n  update Fountain\n  \
         render Normal\n  blend Normal\nendnode\n\
         endmodelgeom tst_fire\ndonemodel tst_fire\n"
            .into(),
    );
    add(
        "tst_burst",
        "newmodel tst_burst\nsetsupermodel tst_burst NULL\nclassification EFFECT\n\
         beginmodelgeom tst_burst\nnode dummy tst_burst\n  parent NULL\nendnode\n\
         node emitter flash\n  parent tst_burst\n  update Explosion\n  render Normal\n\
           blend Normal\n  birthrate 1\n  lifeExp 0.25\n  sizeStart 1\n  sizeEnd 1\nendnode\n\
         endmodelgeom tst_burst\nnewanim pulse tst_burst\n  length 1\n  animroot tst_burst\n\
         node dummy tst_burst\n  parent NULL\nendnode\n\
         node emitter flash\n  parent tst_burst\n  detonatekey 1\n    0.25\nendnode\n\
         doneanim pulse tst_burst\nnewanim flash tst_burst\n  length 1\n  animroot tst_burst\n\
         node dummy tst_burst\n  parent NULL\nendnode\n\
         node emitter flash\n  parent tst_burst\n  detonatekey 1\n    0\nendnode\n\
         doneanim flash tst_burst\ndonemodel tst_burst\n"
            .into(),
    );
    let mut rm = mg_resman::ResMan::new();
    rm.add(mg_resman::priority::KEY, "game", mg_resman::LayerClass::Key, c);
    GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
}

fn look(model: &str, idle: &str) -> Look {
    Look::Model(Preview { idle: Some(idle.into()), ..Preview::model(model) })
}

fn object(kind: ObjectKind, x: f32, look: Look, key: Option<u64>) -> Object {
    Object { key: key.map(ObjectKey), ..Object::new(kind, Vec3::new(x, 5.0, 0.0), 0.0, look) }
}

fn area(game: &GameData, objects: Vec<Object>) -> AreaModel {
    let tiles = (0..4).map(|_| Tile::new(0));
    let values = Area { width: 2, height: 2, tiles: tiles.collect(), objects, ..Area::default() };
    let mut area = AreaModel::from_values(game, values, None);
    for t in &mut area.tiles {
        t.model = Some("tst_tile".into());
    }
    area
}

fn view(area: &AreaModel, time: f32) -> View {
    View { fog: false, shadows: false, time, ..View::of(area) }
}

/// What a scene draws of the objects (`Instance::object`), in order:
/// where, the nodes, the meshes' state played or not.
type Drawn = Vec<(Option<u32>, Mat4, Option<Vec<Mat4>>, bool)>;

fn drawn(scene: &Scene) -> Drawn {
    let objects = scene.instances.iter().filter(|i| i.object.is_some());
    objects
        .map(|i| (i.object, i.transform, i.pose.as_deref().cloned(), i.state.is_some()))
        .collect()
}

/// Object `n`'s instances in `scene`.
fn of(scene: &Scene, n: usize) -> Vec<&Instance> {
    scene.instances.iter().filter(|i| i.object == Some(n as u32)).collect()
}

/// Where object `n`'s node 1 (the door's hinge, the creature's body) is
/// drawn, in its model's space.
fn node_x(scene: &Scene, n: usize) -> f32 {
    let i = of(scene, n)[0];
    i.pose.as_ref().unwrap()[1].w_axis.x
}

#[test]
fn an_empty_live_draws_the_scene() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(
        &game,
        vec![
            object(ObjectKind::Door, 2.0, look("tst_door", "closed"), Some(1)),
            object(ObjectKind::Creature, 6.0, look("tst_crit", "cpause1"), None),
            object(ObjectKind::Creature, 9.0, look("tst_crit", "cpause1"), Some(2)),
            object(ObjectKind::Placeable, 12.0, look("tst_fire", "default"), Some(3)),
        ],
    );
    let scene = AreaScene::new(&gpu, &game, &area);
    for t in [0.0, 0.7, 3.1] {
        let v = view(&area, t);
        let today = scene.scene(&area, &v);
        assert_eq!(drawn(&scene.scene_live(&area, &v, &Live::default())), drawn(&today), "{t}");
        // A key alone changes nothing drawn: the objects not added are as
        // the area view draws them.
        let mut live = Live::default();
        live.add(ObjectKey(99));
        assert_eq!(drawn(&scene.scene_live(&area, &v, &live)), drawn(&today), "{t}");
    }
}

/// Each keyed object stands in its idle on its own clock from when it is
/// added (the client's: two creatures listed 0.6 s apart stay 0.6 s
/// apart), drawn as the area view draws its idle at that time.
#[test]
fn each_object_keeps_its_own_clock() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let crit = |x, k| object(ObjectKind::Creature, x, look("tst_crit", "cpause1"), Some(k));
    let area = area(&game, vec![crit(3.0, 1), crit(6.0, 2)]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    scene.step(&area, &mut live, 0.6);
    live.add(ObjectKey(2));
    scene.step(&area, &mut live, 0.5);
    let drawn_live = scene.scene_live(&area, &view(&area, 100.0), &live);
    for (n, clock) in [(0, 1.1), (1, 0.5)] {
        let today = scene.scene(&area, &view(&area, clock));
        let x = node_x(&drawn_live, n);
        assert!((x - node_x(&today, n)).abs() < 1e-5, "object {n}: {x}");
        assert!((x - clock).abs() < 1e-4, "cpause1 moves 1 m a second: {x} at {clock}");
    }
    // Steps of 0.5 and 0.5 pose as one of 1.
    let (mut a, mut b) = (Live::default(), Live::default());
    for live in [&mut a, &mut b] {
        live.add(ObjectKey(1));
        live.add(ObjectKey(2));
        live.play(ObjectKey(2), Play::new("run", Mode::Once(Then::Idle)));
    }
    scene.step(&area, &mut a, 0.5);
    scene.step(&area, &mut a, 0.5);
    scene.step(&area, &mut b, 1.0);
    let v = view(&area, 0.0);
    assert_eq!(drawn(&scene.scene_live(&area, &v, &a)), drawn(&scene.scene_live(&area, &v, &b)));
}

/// Two copies of one model can move in opposite directions and return
/// to the same idle over different intervals.
#[test]
fn loop_direction_and_stop_blend_are_per_object() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let door = |x, k| object(ObjectKind::Door, x, look("tst_door", "closed"), Some(k));
    let area = area(&game, vec![door(3.0, 1), door(9.0, 2)]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let (a, b) = (ObjectKey(1), ObjectKey(2));
    let contact =
        |object, name: &str| Notice::Event { object, animation: "swing".into(), name: name.into() };
    for key in [a, b] {
        live.play(key, Play::new("swing", Mode::Loop));
    }
    assert_eq!(scene.step(&area, &mut live, 0.5), [contact(a, "left"), contact(b, "left")]);
    live.set_speed(a, -1.25);
    live.set_speed(b, 1.25);
    assert_eq!(
        scene.step(&area, &mut live, 1.0),
        [
            contact(a, "left"),
            contact(a, "right"),
            contact(a, "left"),
            contact(b, "right"),
            contact(b, "left"),
            contact(b, "right"),
        ]
    );
    assert_eq!(live.playing(a), Some(("swing", 0.25)));
    assert_eq!(live.playing(b), Some(("swing", 0.75)));
    let poses = |live: &Live| {
        let drawn = scene.scene_live(&area, &view(&area, 0.0), live);
        [node_x(&drawn, 0), node_x(&drawn, 1)]
    };
    assert_eq!(poses(&live), [1.0, 3.0]);
    live.stop_with_blend_cap(a, 0.125);
    live.stop(b);
    assert!(scene.step(&area, &mut live, 0.125).is_empty());
    let (first, second) = (live.player(a).unwrap(), live.player(b).unwrap());
    assert_eq!((first.time(), second.time()), (0.125, 0.125));
    assert_eq!((first.blend_weight(), second.blend_weight()), (None, Some(0.25)));
    assert_eq!(poses(&live), [0.0, 2.25]);

    // Interrupting the stop starts a normal blend from the last drawn pose.
    live.play(a, Play::new("opened1", Mode::Loop));
    scene.step(&area, &mut live, 0.5);
    live.stop_with_blend_cap(a, 0.125);
    scene.step(&area, &mut live, 0.0625);
    assert_eq!(poses(&live), [2.5, 0.0]);
    live.play(a, Play::new("opened1", Mode::Loop));
    scene.step(&area, &mut live, 0.125);
    assert_eq!(poses(&live), [3.125, 0.0]);
    live.stop_with_blend_cap(a, 0.0);
    scene.step(&area, &mut live, 0.0);
    assert_eq!(poses(&live), [0.0, 0.0]);
}

/// A door asked to open plays `opening1` once and holds it; its end and
/// its event are heard; set open (`set_state(1)`) and stopped, it blends
/// into its new idle, `opened1`, and stands as a door saved open does.
#[test]
fn a_door_opens_is_heard_and_is_set_open() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let mut area =
        area(&game, vec![object(ObjectKind::Door, 2.0, look("tst_door", "closed"), Some(7))]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let door = ObjectKey(7);
    let mut live = Live::default();
    live.add(door);
    live.play(door, Play::new("opening1", Mode::Once(Then::Hold)));
    let v = view(&area, 0.0);
    let mut notices = scene.step(&area, &mut live, 0.25);
    assert!((node_x(&scene.scene_live(&area, &v, &live), 0) - 1.25).abs() < 1e-4);
    notices.extend(scene.step(&area, &mut live, 0.5));
    assert_eq!(
        notices,
        [Notice::Event { object: door, animation: "opening1".into(), name: "hit".into() }]
    );
    let notices = scene.step(&area, &mut live, 0.5);
    assert_eq!(notices, [Notice::Ended { object: door, animation: "opening1".into() }]);
    // Held at its end.
    assert!((node_x(&scene.scene_live(&area, &v, &live), 0) - 5.0).abs() < 1e-4);
    assert_eq!(live.playing(door).map(|p| p.0), Some("opening1"));

    // Its caller sets it open and lets it go back to its idle.
    let i = area.position_of(door).unwrap();
    area.objects[i].set_state(1);
    assert_eq!(
        (area.objects[i].state, area.objects[i].preview.as_ref().unwrap().idle.as_deref()),
        (1, Some("opened1"))
    );
    scene.update_objects(&gpu, &game, &area, &[i]);
    live.stop(door);
    // (Mid-blend from the held end, x 5, into opened1, x 5: no jump.)
    scene.step(&area, &mut live, 0.2);
    assert!((node_x(&scene.scene_live(&area, &v, &live), 0) - 5.0).abs() < 1e-4);
    scene.step(&area, &mut live, 1.0);
    let open = scene.scene_live(&area, &v, &live);
    let saved_open = scene.scene(&area, &v);
    assert!((node_x(&open, 0) - node_x(&saved_open, 0)).abs() < 1e-4);

    // Asked to stand closed: the blend passes from open to closed over
    // `closed`'s 0.5 s transtime.
    live.play(door, Play::new("closed", Mode::Loop));
    scene.step(&area, &mut live, 0.25);
    let x = node_x(&scene.scene_live(&area, &v, &live), 0);
    assert!(x > 0.5 && x < 4.5, "halfway between open and closed: {x}");
    scene.step(&area, &mut live, 0.5);
    assert!(node_x(&scene.scene_live(&area, &v, &live), 0).abs() < 1e-4);
}

/// An object's `AnimationReplace` holds through a state change and for
/// what it is asked to play, as in the game client (Q4): a door whose
/// `opened1` is `closed` stands shut when set open, and asked for
/// `opened1` plays `closed`.
#[test]
fn a_replaced_animation_stays_replaced() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let replaced = Preview {
        idle: Some("closed".into()),
        animation_replace: vec![("opened1".into(), "closed".into())],
        ..Preview::model("tst_door")
    };
    let mut area = area(&game, vec![object(ObjectKind::Door, 2.0, Look::Model(replaced), Some(1))]);
    area.objects[0].set_state(1);
    assert_eq!(area.objects[0].preview.as_ref().unwrap().idle.as_deref(), Some("closed"));
    area.objects[0].set_state(2);
    assert_eq!(area.objects[0].preview.as_ref().unwrap().idle.as_deref(), Some("opened2"));
    area.objects[0].set_state(1);
    let scene = AreaScene::new(&gpu, &game, &area);
    let v = view(&area, 0.0);
    assert!(node_x(&scene.scene(&area, &v), 0).abs() < 1e-4, "set open, stands shut");
    let mut live = Live::default();
    live.play(ObjectKey(1), Play::new("opened1", Mode::Loop));
    live.play(ObjectKey(1), Play::new("opened1", Mode::Loop));
    scene.step(&area, &mut live, 1.0);
    assert!(node_x(&scene.scene_live(&area, &v, &live), 0).abs() < 1e-4, "opened1 is closed");
    live.play(ObjectKey(1), Play::new("opened2", Mode::Loop));
    scene.step(&area, &mut live, 1.0);
    assert!((node_x(&scene.scene_live(&area, &v, &live), 0) + 5.0).abs() < 1e-4, "opened2 is not");
}

/// A chest (a dynamic placeable) whose `open` is `close`, as Q4's C2:
/// set open (1), it stands as `close`; asked to `open`, it plays `close`;
/// set back to rest (0), its `default`.
#[test]
fn a_chest_s_replaced_open_stays_shut() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let chest = Preview {
        idle: Some("default".into()),
        animation_replace: vec![("open".into(), "close".into())],
        ..Preview::model("tst_chest")
    };
    let mut area =
        area(&game, vec![object(ObjectKind::Placeable, 2.0, Look::Model(chest), Some(4))]);
    area.objects[0].set_state(1);
    assert_eq!(area.objects[0].state, 1);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let v = view(&area, 0.0);
    assert!((node_x(&scene.scene(&area, &v), 0) + 3.0).abs() < 1e-4, "set open, stands shut");
    let mut live = Live::default();
    live.play(ObjectKey(4), Play::new("open", Mode::Once(Then::Hold)));
    let notices = scene.step(&area, &mut live, 1.5);
    assert_eq!(notices, [Notice::Ended { object: ObjectKey(4), animation: "open".into() }]);
    assert!((node_x(&scene.scene_live(&area, &v, &live), 0) + 3.0).abs() < 1e-4, "open is close");
    area.objects[0].set_state(0);
    scene.update_objects(&gpu, &game, &area, &[0]);
    live.stop(ObjectKey(4));
    scene.step(&area, &mut live, 0.1);
    assert!(node_x(&scene.scene_live(&area, &v, &live), 0).abs() < 1e-4, "at rest");
}

/// An animation's authored length as the object plays it: its model's own,
/// a supermodel's (a creature's `crun` is asked as `run`), a replaced
/// name's replacement's; `None` for a name or index nothing has; and the
/// time a one-shot of it takes to end.
#[test]
fn an_animations_length_is_what_playing_it_takes() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let mut kid = Preview::model("tst_kid");
    kid.idle = Some("cpause1".into());
    let mut swapped = Preview::model("tst_door");
    swapped.idle = Some("closed".into());
    swapped.animation_replace = vec![("opened1".into(), "opening3".into())];
    let area = area(
        &game,
        vec![
            object(ObjectKind::Door, 1.0, look("tst_door", "closed"), Some(1)),
            object(ObjectKind::Creature, 2.0, Look::Model(kid), Some(2)),
            object(ObjectKind::Door, 3.0, Look::Model(swapped), None),
        ],
    );
    let scene = AreaScene::new(&gpu, &game, &area);
    let near = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 1e-5);
    assert!(near(scene.animation_length(&area, 0, "opening1"), 1.0), "the base's own");
    assert!(near(scene.animation_length(&area, 0, "OPENING1"), 1.0), "any case");
    assert!(near(scene.animation_length(&area, 1, "walk"), 3.5), "its own over the super's");
    assert!(near(scene.animation_length(&area, 1, "cpause1"), 2.0), "its own");
    assert!(near(scene.animation_length(&area, 1, "sup_only"), 2.5), "only the supermodel's");
    assert!(near(scene.animation_length(&area, 1, "run"), 1.5), "crun, as asked");
    assert!(near(scene.animation_length(&area, 2, "opened1"), 0.75), "the replacement's");
    assert!(near(scene.animation_length(&area, 2, "opening3"), 0.75), "itself");
    assert_eq!(scene.animation_length(&area, 0, "nothing"), None);
    assert_eq!(scene.animation_length(&area, 0, "run"), None);
    assert_eq!(scene.animation_length(&area, 9, "closed"), None);
    // What playing it to its end takes (the creature's `walk`, 3.5 s).
    let mut live = Live::default();
    live.play(ObjectKey(2), Play::new("walk", Mode::Once(Then::Hold)));
    let length = scene.animation_length(&area, 1, "walk").unwrap();
    assert!(scene.step(&area, &mut live, length - 0.01).is_empty());
    let notices = scene.step(&area, &mut live, 0.02);
    assert!(notices.contains(&Notice::Ended { object: ObjectKey(2), animation: "walk".into() }));
}

/// A creature asked to `run` plays its model's `crun`, as the creature
/// models name theirs; a static placeable plays nothing asked of it.
#[test]
fn run_is_a_creature_model_s_crun_and_a_static_placeable_stands_still() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let mut still = object(ObjectKind::Placeable, 8.0, look("tst_crit", "cpause1"), Some(2));
    still.is_static = true;
    let area = area(
        &game,
        vec![object(ObjectKind::Creature, 3.0, look("tst_crit", "cpause1"), Some(1)), still],
    );
    let scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    for k in [1, 2] {
        live.play(ObjectKey(k), Play::new("run", Mode::Loop));
    }
    let notices = scene.step(&area, &mut live, 0.5);
    assert!(notices.is_empty(), "{notices:?}");
    let drawn = scene.scene_live(&area, &view(&area, 0.0), &live);
    assert!((node_x(&drawn, 0) - 10.0).abs() < 1e-4);
    assert!(node_x(&drawn, 1).abs() < 1e-4, "a static placeable at its idle's start");
}

/// A keyed object is picked as it is drawn, in its pose (the client picks
/// a lying creature against its lying pose: Q6); one not added, at rest.
#[test]
fn a_keyed_object_is_picked_by_its_pose() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area =
        area(&game, vec![object(ObjectKind::Door, 2.0, look("tst_door", "closed"), Some(1))]);
    let scene = AreaScene::new(&gpu, &game, &area);
    // Straight down onto where the opened door's triangle is (x 2 + 5).
    let ray = Ray { origin: Vec3::new(7.1, 5.1, 10.0), dir: Vec3::NEG_Z };
    let ray_at_rest = Ray { origin: Vec3::new(2.1, 5.1, 10.0), dir: Vec3::NEG_Z };
    let mut live = Live::default();
    live.add(ObjectKey(1));
    scene.step(&area, &mut live, 0.1);
    assert_eq!(scene.ray_hit_live(&area, 0, &ray, &live), Some(None));
    assert!(matches!(scene.ray_hit_live(&area, 0, &ray_at_rest, &live), Some(Some(_))));
    let closed = scene.prepare_pick_live(&area, 0, &live).unwrap();
    assert!(scene.prepare_pick_live(&area, 1, &live).is_none());
    live.play(ObjectKey(1), Play::new("opened1", Mode::Loop));
    scene.step(&area, &mut live, 1.0);
    assert!(matches!(scene.ray_hit_live(&area, 0, &ray, &live), Some(Some(_))));
    assert_eq!(scene.ray_hit_live(&area, 0, &ray_at_rest, &live), Some(None));
    // Not as it stands at rest.
    assert_eq!(scene.ray_hit(&area, 0, &ray), Some(None));
    let (min, max) = scene.bounds_live(&area, 0, &live);
    let opened = scene.prepare_pick_live(&area, 0, &live).unwrap();
    assert_eq!(opened.bounds(), (min, max));
    for r in [ray, ray_at_rest] {
        assert_eq!(Some(opened.ray_hit(&r)), scene.ray_hit_live(&area, 0, &r, &live));
        assert_eq!(Some(closed.ray_hit(&r)), scene.ray_hit(&area, 0, &r));
    }
    assert!(min.x > 4.0 && max.x < 6.0, "{min} {max}");
}

/// One burst at 0.25, lasting a quarter second of real time.
#[test]
fn detonations_follow_the_direction_of_each_loop() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let actor = |x, k| object(ObjectKind::Creature, x, look("tst_burst", "pulse"), Some(k));
    let area = area(&game, vec![actor(3.0, 1), actor(12.0, 2)]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let (a, b) = (ObjectKey(1), ObjectKey(2));
    let mut sims = HashMap::new();
    let v = view(&area, 0.0);
    let mut frame = |live: &mut Live, dt| {
        scene.step(&area, live, dt);
        let (batches, _) = scene.particles_live(&area, &v, live, &mut sims, dt, Mat4::IDENTITY);
        assert_eq!(sims.len(), 2);
        let mut counts = [0, 0];
        for batch in batches {
            for quad in batch.vertices.as_chunks::<6>().0 {
                counts[usize::from(quad[0].pos[0] > 7.0)] += 1;
            }
        }
        counts
    };
    live.play(a, Play { speed: -1.0, ..Play::new("flash", Mode::Loop) });
    live.play(b, Play::new("flash", Mode::Loop));
    assert_eq!(frame(&mut live, 0.0), [1, 1], "warmup must not consume a key at zero");
    assert_eq!(frame(&mut live, 0.25), [0, 0]);
    live.play(a, Play { start: 0.5, speed: -1.0, ..Play::new("pulse", Mode::Loop) });
    live.play(b, Play::new("pulse", Mode::Loop));
    assert_eq!(frame(&mut live, 0.0), [0, 0]);
    assert_eq!(frame(&mut live, 0.125), [0, 0], "neither reached the key");
    assert_eq!(frame(&mut live, 0.125), [1, 1], "both arrived at the key");
    live.set_speed(a, 1.0);
    live.pause(b, true);
    assert_eq!(frame(&mut live, 0.125), [1, 1], "turning on a key does not repeat it");
    assert_eq!(frame(&mut live, 0.125), [0, 0], "particles age even while paused");
    live.set_speed(a, -1.0);
    assert_eq!(frame(&mut live, 0.125), [0, 0]);
    assert_eq!(frame(&mut live, 0.25), [1, 0], "crossed 0.25 on the way to 0.125");
    assert_eq!(frame(&mut live, 0.25), [0, 0], "wrapped to 0.875 without crossing");
    live.set_speed(a, -3.0);
    assert_eq!(frame(&mut live, 0.25), [1, 0], "crossed again before the wrap");
    live.set_speed(a, -3.5);
    assert_eq!(frame(&mut live, 0.25), [1, 0], "wrapped back onto the key");
    live.set_speed(a, -4.0);
    assert_eq!(frame(&mut live, 0.25), [1, 0], "a full round ended at the same key");
    live.pause(a, true);
    assert_eq!(frame(&mut live, 0.25), [0, 0], "a paused round does not repeat");

    // Reuse both simulations. The old samples (0.3125 and 0.1875)
    // must not turn the first short step into a trip around the loop.
    live.pause(a, false);
    live.pause(b, false);
    live.play(a, Play { start: 0.3125, speed: 0.0, ..Play::new("pulse", Mode::Loop) });
    live.play(b, Play::new("pulse", Mode::Loop));
    assert_eq!(frame(&mut live, 0.1875), [0, 0]);
    live.play(a, Play { start: 0.5, speed: -1.0, ..Play::new("pulse", Mode::Loop) });
    live.restart(b);
    assert_eq!(frame(&mut live, 0.125), [0, 0], "the previous play ended elsewhere");
    assert_eq!(frame(&mut live, 0.125), [1, 1], "the first real crossing");

    // An initial key fires exactly once in either direction, including
    // on a restart before the old particles have died.
    live.play(a, Play { speed: -1.0, ..Play::new("flash", Mode::Loop) });
    live.play(b, Play::new("flash", Mode::Loop));
    assert_eq!(frame(&mut live, 0.25), [1, 1], "the key at zero");
    assert_eq!(frame(&mut live, 0.0), [1, 1], "the same sample");
    live.restart(b);
    assert_eq!(frame(&mut live, 0.0625), [1, 2], "only the restarted actor fires");

    // Clearing the particles just before a key keeps the last sample on
    // both clocks. The next step crosses it in each direction.
    live.play(a, Play { start: 0.5, speed: -1.0, ..Play::new("pulse", Mode::Loop) });
    live.play(b, Play::new("pulse", Mode::Loop));
    let (dt, camera) = (0.125, Mat4::IDENTITY);
    scene.step(&area, &mut live, dt);
    let (empty, _) =
        scene.particles_live_restarting(&area, &v, &live, &mut sims, dt, camera, &[a, b]);
    assert!(empty.is_empty());
    scene.step(&area, &mut live, dt);
    let (bursts, _) = scene.particles_live(&area, &v, &live, &mut sims, dt, camera);
    assert_eq!(bursts.len(), 2);
}

/// A keyed object's particles are its own: they stay with it as an object
/// before it is taken out, and as it is re-dressed with the same base.
#[test]
fn particles_follow_the_key() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let fire = |x, k| object(ObjectKind::Placeable, x, look("tst_fire", "default"), Some(k));
    let mut area = area(&game, vec![fire(2.0, 1), fire(6.0, 2), fire(10.0, 3)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let live = Live::default();
    let mut sims = HashMap::new();
    let v = view(&area, 0.0);
    let frame = |scene: &AreaScene, area: &AreaModel, sims: &mut HashMap<_, _>| {
        scene.particles_live(area, &v, &live, sims, 0.1, Mat4::IDENTITY).0.len()
    };
    assert!(frame(&scene, &area, &mut sims) > 0);
    let keys = |sims: &HashMap<mg_area::SimKey, mg_render::particles::Particles>| {
        let mut k: Vec<_> = sims.keys().map(|k| format!("{k:?}")).collect();
        k.sort();
        k
    };
    let before = keys(&sims);
    assert_eq!(before.len(), 3);
    // The first taken out: the other two keep theirs, at new places.
    area.objects.remove(0);
    scene.remove_object(&area, 0);
    frame(&scene, &area, &mut sims);
    assert_eq!(keys(&sims), before[1..], "the others' own, not begun again");
    // Re-dressed: a part added, the same base keeps its particles.
    let p = area.objects[0].preview.as_mut().unwrap();
    p.parts.push(Preview::model("tst_crit").base);
    scene.update_objects(&gpu, &game, &area, &[0]);
    frame(&scene, &area, &mut sims);
    assert_eq!(keys(&sims), before[1..], "a re-dress keeps the base's");
}

/// What holds still as it was is not posed again (the animated objects
/// proposal's M3): an object paused, held at a one-shot's end, or a static
/// placeable keeps the pose its step made (`Usage::posed` counts those
/// posed anew), and is drawn as it was.
#[test]
fn what_holds_still_is_posed_once() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let crit = |x, k| object(ObjectKind::Creature, x, look("tst_crit", "cpause1"), Some(k));
    let still = Object {
        is_static: true,
        ..object(ObjectKind::Placeable, 9.0, look("tst_chest", "default"), Some(3))
    };
    let area = area(&game, vec![crit(3.0, 1), crit(6.0, 2), still]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    for k in 1..=3 {
        live.add(ObjectKey(k));
    }
    let v = view(&area, 0.0);
    scene.step(&area, &mut live, 0.1);
    assert_eq!(scene.usage().posed, 3, "each posed once at first");
    scene.scene_live(&area, &v, &live);
    scene.step(&area, &mut live, 0.1);
    assert_eq!(scene.usage().posed, 2, "the static placeable stands as it stood");
    // Paused: as it was, the pose the same one.
    live.pause(ObjectKey(1), true);
    scene.step(&area, &mut live, 0.1);
    let before = drawn(&scene.scene_live(&area, &v, &live));
    scene.step(&area, &mut live, 0.1);
    assert_eq!(scene.usage().posed, 1, "the paused one not posed");
    let after = scene.scene_live(&area, &v, &live);
    assert_eq!(drawn(&after)[0], before[0], "drawn as it was");
    assert_ne!(drawn(&after)[1], before[1], "the other plays on");
    // Held at a one-shot's end: posed while it plays, then no more.
    live.play(ObjectKey(2), Play::new("crun", Mode::Once(Then::Hold)));
    scene.step(&area, &mut live, 2.0);
    scene.step(&area, &mut live, 0.1);
    assert_eq!(scene.usage().posed, 0, "held at its end");
    // Asked to play again, posed again.
    live.pause(ObjectKey(1), false);
    scene.step(&area, &mut live, 0.1);
    assert_eq!(scene.usage().posed, 1);
}

/// What the camera does not see is not posed (`View::sight`,
/// `AreaScene::step_seen`), but stays in the scene, so that its shadow
/// falls where it did: a keyed object as its last step in sight left it,
/// its time running on, posed where it is again once seen; another object
/// as it stands at its idle's start.
#[test]
fn what_is_out_of_sight_is_not_posed_and_stays_drawn() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let crit = |x, k| object(ObjectKind::Creature, x, look("tst_crit", "cpause1"), k);
    let area = area(&game, vec![crit(3.0, Some(1)), crit(40.0, Some(2)), crit(60.0, None)]);
    let scene = AreaScene::new(&gpu, &game, &area);
    // (A narrow camera on the first.)
    let camera = mg_render::Camera {
        eye: Vec3::new(3.0, -10.0, 2.0),
        target: Vec3::new(3.0, 5.0, 0.0),
        fov_y: 0.3,
        near: 0.1,
        far: 100.0,
    };
    let sight = mg_area::Sight::of(&camera, 1.0);
    let v = View { sight: Some(sight), ..view(&area, 0.7) };
    let mut live = Live::default();
    live.add(ObjectKey(1));
    live.add(ObjectKey(2));
    scene.step_seen(&area, &mut live, 0.5, Some(&sight));
    assert_eq!(scene.usage().posed, 2, "posed once where it had no pose");
    let at_first = node_x(&scene.scene_live(&area, &v, &live), 1);
    scene.step_seen(&area, &mut live, 0.5, Some(&sight));
    let s = scene.scene_live(&area, &v, &live);
    assert_eq!(scene.usage().posed, 1, "the one in sight posed; the scene posed none");
    assert!((node_x(&s, 0) - 1.0).abs() < 1e-4, "{}", node_x(&s, 0));
    assert_eq!(node_x(&s, 1), at_first, "out of sight: as it was");
    assert_eq!(of(&s, 1).len(), 1, "still drawn");
    assert_eq!(live.player(ObjectKey(2)).map(|p| p.time()), Some(1.0), "its time runs on");
    // The unkeyed one out of sight: at its idle's start, not at the view's
    // time; without the sight, at the view's.
    assert!(node_x(&s, 2).abs() < 1e-6, "{}", node_x(&s, 2));
    let unseen = View { sight: None, ..v };
    assert!((node_x(&scene.scene_live(&area, &unseen, &live), 2) - 0.7).abs() < 1e-4);
    // Without the sight, every object is posed, as `step` does.
    scene.step(&area, &mut live, 0.25);
    assert_eq!(scene.usage().posed, 3, "the two stepped, and the one the last scene posed");
    assert!((node_x(&scene.scene_live(&area, &v, &live), 1) - 1.25).abs() < 1e-4);
}

/// A door runs to the end of its one-shot out of sight. Its held pose
/// should match the one it would have reached in sight.
#[test]
fn an_animation_held_at_its_end_out_of_sight_catches_up_once_seen() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area =
        area(&game, vec![object(ObjectKind::Door, 5.0, look("tst_door", "closed"), Some(1))]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let camera = mg_render::Camera {
        eye: Vec3::new(7.5, 4.0, 10.0),
        target: Vec3::new(7.5, 5.0, 0.0),
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let away = mg_render::Camera { target: Vec3::new(7.5, 5.0, 30.0), ..camera };
    let sight = mg_area::Sight::of(&away, 1.0);
    let v = View { lit: false, ..view(&area, 0.0) };
    let mut r = mg_render::Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 1);
    let mut draw = |live: &Live| {
        let s = scene.scene_live(&area, &v, live);
        r.render_image(&gpu, &game.resman, &s, &camera, 144, 96).data
    };
    let start = || {
        let mut live = Live::default();
        live.add(ObjectKey(1));
        live.play(ObjectKey(1), Play::new("opening1", Mode::Once(Then::Hold)));
        scene.step(&area, &mut live, 0.25);
        live
    };
    let mut visible = start();
    let opening = draw(&visible);
    scene.step(&area, &mut visible, 1.0);
    let open = draw(&visible);
    assert!(opening != open, "the door must be visible and move");

    let mut hidden = start();
    scene.step_seen(&area, &mut hidden, 1.0, Some(&sight));
    assert_eq!(scene.usage().posed, 0);
    scene.step(&area, &mut hidden, 0.1);
    assert!(draw(&hidden) == open, "the door is still partway open");
    scene.step(&area, &mut hidden, 0.1);
    assert_eq!(scene.usage().posed, 0, "a held pose catches up just once");
}

/// A time kept for days stays as fine as a minute's: a loop comes round at
/// its length, every event heard once; a creature whose base lacks its
/// idle and whose part has it (`invis_cr_030` carrying `c_cat`) comes
/// round at the part's, and a frame's step still moves it a frame on.
#[test]
fn a_time_kept_for_days_stays_fine() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let carried = Preview {
        idle: Some("cpause1".into()),
        parts: vec![mg_preview::Part { animated: true, ..Preview::model("tst_crit").base }],
        ..Preview::model("tst_chest")
    };
    let area = area(
        &game,
        vec![
            object(ObjectKind::Creature, 3.0, Look::Model(carried), Some(1)),
            object(ObjectKind::Door, 8.0, look("tst_door", "closed"), Some(2)),
        ],
    );
    let scene = AreaScene::new(&gpu, &game, &area);
    // (Asked to run, it plays its part's `crun`, for its length.)
    let crun = scene.animation_length(&area, 0, "crun");
    assert!(crun.is_some());
    assert_eq!(scene.animation_length(&area, 0, "run"), crun);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    live.play(ObjectKey(2), Play::new("opening1", Mode::Loop));
    // Three days in steps of a quarter of an hour and a quarter second.
    let (step, steps) = (900.25f32, 288);
    let mut hits = 0;
    for _ in 0..steps {
        hits += scene
            .step(&area, &mut live, step)
            .iter()
            .filter(|n| matches!(n, Notice::Event { .. }))
            .count();
    }
    let days = f64::from(step) * f64::from(steps);
    assert!(days > 3.0 * 86_400.0);
    // (The door's `hit`, half a second into each second.)
    assert_eq!(hits as f64, (days - 0.5).floor() + 1.0, "every event once");
    let (_, door) = live.playing(ObjectKey(2)).unwrap();
    assert!((f64::from(door) - days % 1.0).abs() < 1e-3, "{door}");
    // (The part's `cpause1`: 2 s.)
    let cat = live.player(ObjectKey(1)).unwrap().time();
    assert!(cat < 2.0 && (f64::from(cat) - days % 2.0).abs() < 1e-3, "{cat}");
    let v = view(&area, 0.0);
    let part_x = |live: &Live| {
        of(&scene.scene_live(&area, &v, live), 0)[1].pose.as_ref().unwrap()[1].w_axis.x
    };
    let mut last = part_x(&live);
    for _ in 0..4 {
        scene.step(&area, &mut live, 1.0 / 144.0);
        let x = part_x(&live);
        // (`cpause1` moves the body a metre a second.)
        assert!((x - last - 1.0 / 144.0).abs() < 1e-4, "a frame on: {last} to {x}");
        last = x;
    }
}

/// A keyed creature's dangly mesh swings as its animation moves the
/// node it hangs from (`Composed::swing`, stepped by `step`), not as the
/// creature moves through the world (as the test strips showed in the
/// client, where none could be told): moved a metre
/// east, it is drawn as its model has it; its `step` putting the node a
/// metre east, the strip's foot is drawn left behind, its top on the
/// node; held still, it comes to rest and is drawn as an empty `Live`
/// draws it; out of sight it settles. An unkeyed one never swings.
#[test]
fn a_dangly_mesh_swings_as_its_animation_moves_it() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let cape = |x, k| object(ObjectKind::Creature, x, look("tst_cape", "cpause1"), k);
    let mut area = area(&game, vec![cape(3.0, Some(1)), cape(8.0, None)]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    let v = view(&area, 0.0);
    let foot = |s: &Scene| {
        let state = of(s, 0)[0].state.clone()?;
        let v = state.meshes[0].vertices.clone()?;
        Some((v[0].pos, v[2].pos))
    };
    let dt = 1.0 / 60.0;
    scene.step(&area, &mut live, dt);
    let s = scene.scene_live(&area, &v, &live);
    assert_eq!(foot(&s), None, "standing still: drawn as its model has it");
    assert_eq!(drawn(&s), drawn(&scene.scene_live(&area, &v, &Live::default())));
    // A metre east at once through the world: nothing swings.
    area.objects[0].position.x += 1.0;
    scene.step(&area, &mut live, dt);
    let s = scene.scene_live(&area, &v, &live);
    assert_eq!(foot(&s), None, "moved through the world: drawn as its model has it");
    assert!(!live.swing(ObjectKey(1)).unwrap().swung());
    // Its animation puts the node a metre east at once.
    live.play(ObjectKey(1), Play::new("step", Mode::Loop));
    scene.step(&area, &mut live, dt);
    let s = scene.scene_live(&area, &v, &live);
    let (top, low) = foot(&s).expect("the strip swings");
    assert_eq!(top, [0.0, 0.0, 0.0], "its top is on its node");
    let reach = 1.0 - 128.0 / 255.0;
    assert!(low[0] < -1e-3 && low[0] >= -reach - 1e-4, "its foot lags, within reach: {low:?}");
    assert!(live.swing(ObjectKey(1)).is_some_and(|s| s.swung()));
    assert!(of(&s, 1)[0].state.is_none(), "the unkeyed one stands as it is");
    // Held still, it comes to rest.
    for _ in 0..1200 {
        scene.step(&area, &mut live, dt);
    }
    let s = scene.scene_live(&area, &v, &live);
    assert_eq!(foot(&s), None, "at rest again");
    assert!(!live.swing(ObjectKey(1)).unwrap().swung());
    // Moved by its idle again, then out of sight: it settles, to start on
    // its mesh once seen.
    live.play(ObjectKey(1), Play::new("cpause1", Mode::Loop));
    scene.step(&area, &mut live, dt);
    assert!(live.swing(ObjectKey(1)).unwrap().swung());
    let camera = mg_render::Camera {
        eye: Vec3::new(40.0, -10.0, 2.0),
        target: Vec3::new(40.0, 5.0, 0.0),
        fov_y: 0.3,
        near: 0.1,
        far: 100.0,
    };
    let sight = mg_area::Sight::of(&camera, 1.0);
    scene.step_seen(&area, &mut live, dt, Some(&sight));
    assert!(!live.swing(ObjectKey(1)).unwrap().swung(), "out of sight: settled");
}
