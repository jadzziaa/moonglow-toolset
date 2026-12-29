//! Visual effects in the area (the animated objects proposal's M4): a
//! `visualeffects.2da` row applied to a keyed object or at a location
//! (`AreaScene::apply_effect`, `apply_effect_at`), its models hung on the
//! object's hooks and playing `impact` then `duration`, removed through
//! their `cessation` (`Live::remove_effect`), an instant one gone by itself
//! (`Notice::EffectEnded`), the ground's model by the object's size, a
//! lighting effect's light, the shadows of its models and its particles
//! started with nothing run ahead.

use std::collections::HashMap;

use glam::{Mat4, Vec3};
use mg_area::values::{Area, Look, Object, Tile};
use mg_area::{
    AreaModel, AreaScene, EffectDuration, EffectError, EffectKey, Live, Notice, ObjectKey,
    ObjectKind, Projectile, View,
};

/// Applied for a while (`DURATION_TYPE_PERMANENT`).
const KEPT: EffectDuration = EffectDuration::Lasting;
use mg_core::ResType;
use mg_preview::Preview;
use mg_preview::vfx::Hook;
use mg_render::particles::ParticleBatch;
use mg_render::{Instance, Scene};
use mg_resman::{MemContainer, ResKey};
use mg_rules::GameData;

use crate::gpu;

/// An animation `name` of `model` of `length` seconds keying nothing.
fn still(model: &str, name: &str, length: f32) -> String {
    format!(
        "newanim {name} {model}\n  length {length}\n  transtime 0\n  animroot {model}\n\
         node dummy {model}\n  parent NULL\nendnode\ndoneanim {name} {model}\n"
    )
}

/// An effect model: a small triangle at its origin, playing `anims`.
fn effect_model(model: &str, anims: &[String]) -> String {
    format!(
        "newmodel {model}\nsetsupermodel {model} NULL\nclassification effect\n\
         beginmodelgeom {model}\nnode dummy {model}\n  parent NULL\nendnode\n\
         node trimesh {model}_mesh\n  parent {model}\n  bitmap white\n  shadow 1\n  verts 3\n    0 0 0\n    0.5 0 0\n    0 0.5 0\n\
         faces 1\n    0 1 2 1 0 0 0 1\nendnode\n\
         endmodelgeom {model}\n{}donemodel {model}\n",
        anims.concat()
    )
}

/// A 2DA of `columns` with `rows` (each its number and cells).
fn table(columns: &[&str], rows: &[(u32, Vec<&str>)]) -> String {
    let mut t = format!("2DA V2.0\n\n {}\n", columns.join(" "));
    for r in 0..=rows.iter().map(|r| r.0).max().unwrap_or(0) {
        let none = vec!["****"; columns.len()];
        let cells = rows.iter().find(|x| x.0 == r).map_or(&none, |x| &x.1);
        t += &format!("{r} {}\n", cells.join(" "));
    }
    t
}

/// The effects' rows: 0 a duration effect on the head (`tst_vhd`:
/// `impact` 0.5 s, `duration` 1 s, `cessation` 0.5 s), 1 an instant burst
/// on the medium ground (`tst_vburst`, an emitter, `impact` 1 s), 2 a
/// duration effect on the small ground alone (`tst_vroot`), 3 a white
/// light of 10 m (progfx.2da 7, type 4: `tst_light`'s `Whi_10m`), 4 a
/// duration effect whose model is nowhere, 5 a duration effect on the
/// head turning with it; ...; 9 a duration burst on the medium ground
/// (`tst_vburst`), 10 a duration effect there whose model has an emitter
/// and a `cessation` (`tst_vcess`: `impact` 0.5 s, `cessation` 0.5 s),
/// 11 a duration effect of three models (`tst_vhd` on the head,
/// `tst_vroot` on the impact point, `tst_vburst` on the medium ground),
/// 12 one of two (`tst_vroot` on the impact point, `tst_vburst` on the
/// medium ground), 13 a duration effect on the head whose model's
/// dangly strip its own animation swings (`tst_vdang`: its node at the
/// origin in `impact`, a metre east in `duration`), 14 a beam whose
/// strikes are three seconds apart, 16 a moving fountain on the ground.
const COLUMNS: [&str; 9] = [
    "Label",
    "Type_FD",
    "OrientWithObject",
    "Imp_HeadCon_Node",
    "Imp_Impact_Node",
    "Imp_Root_S_Node",
    "Imp_Root_M_Node",
    "Imp_Root_L_Node",
    "ProgFX_Duration",
];

/// Game data of a tile, a creature whose head (1.5 m above its body)
/// moves with its idle (`cpause1`: the body from x 0 to 2 in 2 s), a
/// placeable, the effects' models and their rows ([`COLUMNS`]).
fn game() -> GameData {
    let mut c = MemContainer::new();
    let mut add = |name: &str, kind: ResType, text: String| {
        c.insert(ResKey::parse(name, kind).unwrap(), text.into_bytes());
    };
    add(
        "tst_tile",
        ResType::MDL,
        "newmodel tst_tile\nsetsupermodel tst_tile NULL\nclassification tile\n\
         beginmodelgeom tst_tile\nnode dummy tst_tile\n  parent NULL\nendnode\n\
         endmodelgeom tst_tile\ndonemodel tst_tile\n"
            .into(),
    );
    add(
        "tst_hooked",
        ResType::MDL,
        "newmodel tst_hooked\nsetsupermodel tst_hooked NULL\nclassification character\n\
         beginmodelgeom tst_hooked\nnode dummy tst_hooked\n  parent NULL\nendnode\n\
         node dummy body\n  parent tst_hooked\n  position 0 0 0\nendnode\n\
         node dummy head\n  parent body\n  position 0 0 1.5\nendnode\n\
         node trimesh tst_hooked_mesh\n  parent body\n  bitmap white\n  verts 3\n    0 0 0\n    0.5 0 0\n    0 0.5 0\n\
         faces 1\n    0 1 2 1 0 0 0 1\nendnode\n\
         endmodelgeom tst_hooked\n\
         newanim cpause1 tst_hooked\n  length 2\n  transtime 0\n  animroot tst_hooked\n\
         node dummy tst_hooked\n  parent NULL\nendnode\n\
         node dummy body\n  parent tst_hooked\n  positionkey 2\n    0 0 0 0\n    2 2 0 0\nendnode\n\
         doneanim cpause1 tst_hooked\ndonemodel tst_hooked\n"
            .into(),
    );
    // (A placeable's ground hook: its name less its first four letters,
    // `_ground`.)
    let tst_box =
        effect_model("tst_box", &[]).replace("classification effect", "classification character");
    add(
        "tst_box",
        ResType::MDL,
        tst_box.replace(
            "endmodelgeom",
            "node dummy box_ground\n  parent tst_box\n  position 0 0 0.25\nendnode\nendmodelgeom",
        ),
    );
    let vhd = [
        still("tst_vhd", "impact", 0.5),
        still("tst_vhd", "duration", 1.0),
        still("tst_vhd", "cessation", 0.5),
    ];
    add("tst_vhd", ResType::MDL, effect_model("tst_vhd", &vhd));
    add(
        "tst_beam",
        ResType::MDL,
        effect_model("tst_beam", &[still("tst_beam", "pulse", 1.0)]).replace(
            "endmodelgeom",
            "node emitter bolt\n  parent tst_beam\n  position 0 1 0\n  update Lightning\n  \
             render Linked\n  blend Lighten\n  birthrate 3\n  lightningDelay 3\n  \
             lightningScale 0.2\n  lightningRadius 1\n  sizeStart 0.1\nendnode\n\
             node reference far\n  parent bolt\n  position 0 6 0\nendnode\nendmodelgeom",
        ),
    );
    add(
        "tst_shot",
        ResType::MDL,
        effect_model("tst_shot", &[still("tst_shot", "travel01", 0.5), still("tst_shot", "impact", 1.0)]).replace(
            "endmodelgeom",
            "node emitter trail\n  parent tst_shot\n  lifeExp 4\n  sizeStart 0.1\n  \
             birthrate 20\n  update Fountain\n  render Normal\n  blend Normal\nendnode\nendmodelgeom",
        ),
    );
    add(
        "tst_vroot",
        ResType::MDL,
        effect_model("tst_vroot", &[still("tst_vroot", "duration", 1.0)]),
    );
    add(
        "tst_vburst",
        ResType::MDL,
        effect_model("tst_vburst", &[still("tst_vburst", "impact", 1.0)]).replace(
            "endmodelgeom",
            "node emitter burst\n  parent tst_vburst\n  xsize 30\n  ysize 30\n  velocity 0.5\n  \
             lifeExp 4\n  sizeStart 1\n  sizeEnd 1\n  birthrate 20\n  update Fountain\n  \
             render Normal\n  blend Normal\nendnode\nendmodelgeom",
        ),
    );
    add(
        "tst_debris",
        ResType::MDL,
        effect_model("tst_debris", &[]).replace(
            "endmodelgeom",
            "node emitter dust\n  parent tst_debris\n  update Fountain\n  render Normal\n  \
             birthrate 3.5\n  lifeExp 4\n  xsize 10\nendnode\n\
             node emitter stones\n  parent tst_debris\n  update Fountain\n  render Normal\n  \
             chunkName tst_box\n  birthrate 4\n  lifeExp 4\n  velocity 1\n  xsize 30\nendnode\nendmodelgeom",
        ),
    );
    add(
        "tst_vcess",
        ResType::MDL,
        effect_model(
            "tst_vcess",
            &[still("tst_vcess", "impact", 0.5), still("tst_vcess", "cessation", 0.5)],
        )
        .replace(
            "endmodelgeom",
            "node emitter burst\n  parent tst_vcess\n  xsize 30\n  ysize 30\n  velocity 0.5\n  \
             lifeExp 4\n  sizeStart 1\n  sizeEnd 1\n  birthrate 20\n  update Fountain\n  \
             render Normal\n  blend Normal\nendnode\nendmodelgeom",
        ),
    );
    // (A strip of dangly mesh hung from a node its `impact` holds at the
    // origin and its `duration` a metre east: top fixed, foot 128.)
    let arm = |name: &str, x: f32| {
        format!(
            "newanim {name} tst_vdang\n  length 1\n  transtime 0\n  animroot tst_vdang\n\
             node dummy tst_vdang\n  parent NULL\nendnode\nnode dummy arm\n  parent tst_vdang\n  \
             positionkey 1\n    0 {x} 0 0\nendnode\ndoneanim {name} tst_vdang\n"
        )
    };
    add(
        "tst_vdang",
        ResType::MDL,
        format!(
            "newmodel tst_vdang\nsetsupermodel tst_vdang NULL\nclassification effect\n\
             beginmodelgeom tst_vdang\nnode dummy tst_vdang\n  parent NULL\nendnode\n\
             node dummy arm\n  parent tst_vdang\nendnode\n\
             node danglymesh strip\n  parent arm\n  bitmap white\n  displacement 1\n  \
             tightness 3\n  period 4\n  verts 4\n    0 0 0\n    0.2 0 0\n    0 0 -1\n    \
             0.2 0 -1\n  faces 2\n    0 2 1 1 0 0 0 1\n    1 2 3 1 0 0 0 1\n  constraints 4\n    \
             0\n    0\n    128\n    128\nendnode\nendmodelgeom tst_vdang\n{}{}donemodel tst_vdang\n",
            arm("impact", 0.0),
            arm("duration", 1.0)
        ),
    );
    add(
        "tst_light",
        ResType::MDL,
        "newmodel tst_light\nsetsupermodel tst_light NULL\nclassification effect\n\
         beginmodelgeom tst_light\nnode dummy tst_light\n  parent NULL\nendnode\n\
         node light lamp\n  parent tst_light\n  position 0 0 0\n  color 1 1 1\n  radius 10\n  \
         multiplier 1\n  ambientonly 0\nendnode\nendmodelgeom tst_light\n"
            .to_string()
            + &still("tst_light", "Whi_10m", 1.0)
            + "donemodel tst_light\n",
    );
    // A narrow fountain crosses the host's feet twice per loop. Its
    // particles stay where they were born, relative to the host.
    let sweep = |clip: &str, length: f32| {
        format!(
            "newanim {clip} tst_sweep\n  length {length}\n  transtime 0\n  animroot tst_sweep\n\
             node dummy tst_sweep\n  parent NULL\nendnode\nnode dummy arm\n  parent tst_sweep\n  \
             positionkey 3\n    0 -1 0 0\n    {} 1 0 0\n    {length} -1 0 0\nendnode\n\
             doneanim {clip} tst_sweep\n",
            length * 0.5
        )
    };
    add(
        "tst_sweep",
        ResType::MDL,
        effect_model(
            "tst_sweep",
            &[sweep("impact", 0.125), sweep("duration", 0.5), sweep("cessation", 0.25)],
        )
        .replace(
            "endmodelgeom",
            "node dummy arm\n  parent tst_sweep\nendnode\n\
             node emitter spark\n  parent arm\n  update Fountain\n  render Normal\n  texture spark\n  \
             blend Lighten\n  inherit_local 1\n  birthrate 60\n  lifeExp 0.375\n  sizeStart 0.2\n  \
             sizeEnd 0.05\nendnode\nendmodelgeom",
        ),
    );
    let r = |cells: [&'static str; 9]| cells.to_vec();
    let effects = table(
        &COLUMNS,
        &[
            (0, r(["VFX_DUR_HEAD", "D", "0", "tst_vhd", "****", "****", "****", "****", "****"])),
            (
                1,
                r([
                    "VFX_FNF_BURST",
                    "F",
                    "0",
                    "****",
                    "****",
                    "****",
                    "tst_vburst",
                    "****",
                    "****",
                ]),
            ),
            (
                2,
                r(["VFX_DUR_SMALL", "D", "0", "****", "****", "tst_vroot", "****", "****", "****"]),
            ),
            (3, r(["VFX_DUR_LIGHT", "D", "0", "****", "****", "****", "****", "****", "7"])),
            (
                4,
                r([
                    "VFX_DUR_GONE",
                    "D",
                    "0",
                    "****",
                    "tst_nothere",
                    "****",
                    "****",
                    "****",
                    "****",
                ]),
            ),
            (5, r(["VFX_DUR_TURNS", "D", "1", "tst_vhd", "****", "****", "****", "****", "****"])),
            (
                6,
                r(["VFX_DUR_LARGE", "D", "0", "****", "****", "****", "****", "tst_vroot", "****"]),
            ),
            (
                7,
                r([
                    "VFX_DUR_MEDIUM",
                    "D",
                    "0",
                    "****",
                    "****",
                    "****",
                    "tst_vroot",
                    "****",
                    "****",
                ]),
            ),
            (
                8,
                r([
                    "VFX_DUR_HIT",
                    "****",
                    "0",
                    "****",
                    "tst_vroot",
                    "****",
                    "****",
                    "****",
                    "****",
                ]),
            ),
            (
                9,
                r([
                    "VFX_DUR_BURST",
                    "D",
                    "0",
                    "****",
                    "****",
                    "****",
                    "tst_vburst",
                    "****",
                    "****",
                ]),
            ),
            (
                10,
                r([
                    "VFX_DUR_CESSATION",
                    "D",
                    "0",
                    "****",
                    "****",
                    "****",
                    "tst_vcess",
                    "****",
                    "****",
                ]),
            ),
            (
                11,
                r([
                    "VFX_DUR_THREE",
                    "D",
                    "0",
                    "tst_vhd",
                    "tst_vroot",
                    "****",
                    "tst_vburst",
                    "****",
                    "****",
                ]),
            ),
            (
                12,
                r([
                    "VFX_DUR_TWO",
                    "D",
                    "0",
                    "****",
                    "tst_vroot",
                    "****",
                    "tst_vburst",
                    "****",
                    "****",
                ]),
            ),
            (
                13,
                r([
                    "VFX_DUR_DANGLY",
                    "D",
                    "0",
                    "tst_vdang",
                    "****",
                    "****",
                    "****",
                    "****",
                    "****",
                ]),
            ),
            (14, r(["VFX_BEAM", "B", "0", "****", "****", "****", "****", "****", "8"])),
            (15, r(["VFX_BAD_BEAM", "B", "0", "****", "****", "****", "****", "****", "7"])),
            (16, r(["SWEEP", "D", "0", "****", "****", "****", "tst_sweep", "****", "****"])),
        ],
    );
    add("visualeffects", ResType::TWODA, effects);
    let progfx = table(
        &["Label", "Type", "Param1", "Param2", "Param3", "Param7"],
        &[
            (7, vec!["LightWhite10m", "4", "Whi_10m", "****", "0", "tst_light"]),
            (8, vec!["Beam", "7", "TST_BEAM", "Pulse", "****", "****"]),
        ],
    );
    add("progfx", ResType::TWODA, progfx);
    add("spells", ResType::TWODA, table(&["Label", "ProjModel"], &[(5, vec!["Shot", "TST_SHOT"])]));
    let mut rm = mg_resman::ResMan::new();
    rm.add(mg_resman::priority::KEY, "game", mg_resman::LayerClass::Key, c);
    GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
}

/// The creature at x = `x`, facing `rotation`, of size `size`, keyed `key`.
fn creature(x: f32, rotation: f32, size: Option<u32>, key: u64) -> Object {
    let preview = Preview { idle: Some("cpause1".into()), size, ..Preview::model("tst_hooked") };
    let at = Vec3::new(x, 5.0, 0.0);
    Object {
        key: Some(ObjectKey(key)),
        ..Object::new(ObjectKind::Creature, at, rotation, Look::Model(preview))
    }
}

fn placeable(x: f32, key: u64) -> Object {
    let look = Look::Model(Preview::model("tst_box"));
    let at = Vec3::new(x, 5.0, 0.0);
    Object { key: Some(ObjectKey(key)), ..Object::new(ObjectKind::Placeable, at, 0.0, look) }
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

fn view(area: &AreaModel) -> View {
    View { fog: false, shadows: false, ..View::of(area) }
}

/// The effects' instances of `scene`: those of no object and no tile.
fn effects(scene: &Scene) -> Vec<&Instance> {
    scene.instances.iter().filter(|i| i.object.is_none() && !i.tile).collect()
}

/// Where an instance's model's origin is drawn.
fn at(i: &Instance) -> Vec3 {
    i.transform.w_axis.truncate()
}

const FX: EffectKey = EffectKey(40);

/// A duration effect on a creature's head: its model hung where the head
/// is as the creature's idle moves it, playing `impact` then looping
/// `duration`; removed, it plays its `cessation` and is gone, heard once.
#[test]
fn an_effect_hangs_on_its_hook_and_plays_through_its_cessation() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, None, 1)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    let missing =
        scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), FX, 0, KEPT).unwrap();
    assert!(missing.is_empty());
    assert_eq!(live.effects().collect::<Vec<_>>(), [(Some(ObjectKey(1)), FX, 0)]);
    let v = view(&area);
    let playing = |live: &Live| {
        live.effect_player(Some(ObjectKey(1)), FX, 0)
            .unwrap()
            .now()
            .map(|(a, t)| (a.to_string(), t))
    };
    scene.step(&area, &mut live, 0.25);
    assert_eq!(playing(&live), Some(("impact".into(), 0.25)));
    let drawn = scene.scene_live(&area, &v, &live);
    let fx = effects(&drawn);
    assert_eq!(fx.len(), 1, "the effect's model");
    // (The head 1.5 m above the body, which the idle moves a metre a
    // second.)
    let want = Vec3::new(3.0 + 0.25, 5.0, 1.5);
    assert!(at(fx[0]).distance(want) < 1e-4, "{} at the head {want}", at(fx[0]));
    for _ in 0..10 {
        assert!(scene.step(&area, &mut live, 0.25).is_empty(), "a duration effect lasts");
    }
    assert_eq!(playing(&live).unwrap().0, "duration");
    let head = at(effects(&scene.scene_live(&area, &v, &live))[0]);
    assert!((head.x - (3.0 + 2.75 % 2.0)).abs() < 1e-4, "still on the head: {head}");
    live.remove_effect(ObjectKey(1), FX);
    assert!(scene.step(&area, &mut live, 0.25).is_empty(), "its cessation plays");
    assert_eq!(playing(&live).unwrap().0, "cessation");
    assert_eq!(effects(&scene.scene_live(&area, &v, &live)).len(), 1);
    let notices = scene.step(&area, &mut live, 0.3);
    assert_eq!(notices, [Notice::EffectEnded { object: Some(ObjectKey(1)), effect: FX }]);
    assert_eq!(live.effects().count(), 0);
    assert!(effects(&scene.scene_live(&area, &v, &live)).is_empty(), "gone");
    assert!(scene.step(&area, &mut live, 0.3).is_empty(), "heard once");
}

/// A head effect stays level, turned as its object is, unless its row
/// turns it with the hook (`OrientWithObject`); the ground's by size.
#[test]
fn an_effect_turns_as_its_row_says_and_takes_its_object_s_size() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let turn = std::f32::consts::FRAC_PI_2;
    let area = area(
        &game,
        vec![
            creature(3.0, turn, None, 1),
            creature(8.0, 0.0, Some(1), 2),
            placeable(12.0, 3),
            creature(16.0, 0.0, Some(4), 4),
        ],
    );
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let (a, b) = (EffectKey(1), EffectKey(2));
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), a, 0, KEPT).unwrap();
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), b, 5, KEPT).unwrap();
    scene.step(&area, &mut live, 0.0);
    let v = view(&area);
    let drawn = scene.scene_live(&area, &v, &live);
    let fx = effects(&drawn);
    assert_eq!(fx.len(), 2);
    for i in &fx {
        let x = i.transform.x_axis.truncate();
        assert!(x.distance(Vec3::Y) < 1e-4, "turned as the creature is: {x}");
    }
    // The ground's model by size, as the client takes it: S never, L on
    // a large creature alone, M where its own is empty, a placeable
    // medium.
    let models = |live: &Live, k: u64, key: EffectKey| live.effect_models(Some(ObjectKey(k)), key);
    let (s, l, m) = (EffectKey(3), EffectKey(4), EffectKey(5));
    for k in 2..=4 {
        for (key, row) in [(s, 2), (l, 6), (m, 7)] {
            scene
                .apply_effect(&gpu, &game, &area, &mut live, ObjectKey(k), key, row, KEPT)
                .unwrap();
        }
    }
    assert_eq!([s, l, m].map(|e| models(&live, 2, e)), [0, 0, 1], "size 1: M alone");
    assert_eq!([s, l, m].map(|e| models(&live, 3, e)), [0, 0, 1], "a placeable: medium");
    assert_eq!([s, l, m].map(|e| models(&live, 4, e)), [0, 1, 1], "size 4: L, else M");
    scene.step(&area, &mut live, 0.1);
    let drawn = scene.scene_live(&area, &v, &live);
    assert_eq!(effects(&drawn).len(), 2 + 4);
    let on_box =
        effects(&drawn).iter().filter(|i| at(i).x == 12.0).map(|i| at(i).z).collect::<Vec<_>>();
    assert_eq!(on_box, [0.25], "on the placeable's `box_ground`");
    assert_eq!(live.effects().count(), 2 + 9, "those of no model last all the same");
    // A hook the object lacks: no model (the creature has no `impact`),
    // and a row of no Type_FD kept as a D is.
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), EffectKey(6), 8, KEPT).unwrap();
    assert_eq!(models(&live, 1, EffectKey(6)), 0);
    scene.step(&area, &mut live, 5.0);
    assert!(live.effects().any(|(o, e, _)| o == Some(ObjectKey(1)) && e == EffectKey(6)));
    // What it could not load, and what it could not apply.
    let missing =
        scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(2), EffectKey(9), 4, KEPT);
    assert_eq!(missing, Ok(vec!["tst_nothere".to_string()]));
    let no_row = scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(2), FX, 99, KEPT);
    assert_eq!(no_row, Err(EffectError::NoRow(99)));
    let no_one = scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(7), FX, 0, KEPT);
    assert_eq!(no_one, Err(EffectError::NoObject(ObjectKey(7))));
    // Forgotten, its object's effects go with it.
    live.forget(ObjectKey(1));
    assert!(live.effects().all(|(o, _, _)| o != Some(ObjectKey(1))));
}

/// An instant effect at a location plays its impact and stands held at
/// its end 3 s, its emitters going on, then is gone by itself, its
/// particles with it (as the client's: `reading_fired_effect_lifetimes`);
/// its particles start as it does, nothing run ahead (an object's
/// emitters run 20 s ahead as they are first seen).
#[test]
fn an_instant_effect_ends_by_itself_its_particles_begun_with_it() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let here = Mat4::from_translation(Vec3::new(5.0, 5.0, 0.0));
    scene.apply_effect_at(&gpu, &game, &mut live, FX, 1, here).unwrap();
    let v = view(&area);
    let mut sims = HashMap::new();
    scene.step(&area, &mut live, 0.1);
    let fx = effects(&scene.scene_live(&area, &v, &live)).iter().map(|i| at(i)).collect::<Vec<_>>();
    assert_eq!(fx, [Vec3::new(5.0, 5.0, 0.0)], "at the location");
    let (batches, _) = scene.particles_live(&area, &v, &live, &mut sims, 0.1, Mat4::IDENTITY);
    let vertices: usize = batches.iter().map(|b| b.vertices.len()).sum();
    // (20 a second for a tenth of one: a few, where 20 s ahead are 80.)
    assert!(sims.len() == 1 && vertices <= 6 * 6, "{vertices} vertices");
    let drawn = |scene: &AreaScene, live: &Live, sims: &mut HashMap<_, _>| {
        let (batches, _) = scene.particles_live(&area, &v, live, sims, 0.1, Mat4::IDENTITY);
        batches.iter().map(|b| b.vertices.len()).sum::<usize>() / 6
    };
    // (Its impact a second, then held: the model stands, still making
    // particles.)
    let (mut t, mut ended, mut counts) = (0.1f32, None, Vec::new());
    while t < 6.0 && ended.is_none() {
        let notices = scene.step(&area, &mut live, 0.1);
        t += 0.1;
        if !notices.is_empty() {
            assert_eq!(notices, [Notice::EffectEnded { object: None, effect: FX }]);
            ended = Some(t);
        } else {
            assert_eq!(effects(&scene.scene_live(&area, &v, &live)).len(), 1, "at {t}");
        }
        counts.push(drawn(&scene, &live, &mut sims));
    }
    let ended = ended.expect("ended by itself");
    assert!((3.9..=4.2).contains(&ended), "its impact and 3 s: {ended}");
    let before = &counts[..counts.len() - 1];
    assert!(
        before.windows(2).any(|w| w[1] > w[0]) && before[30..].iter().all(|&n| n > 40),
        "born on while it stands: {counts:?}"
    );
    assert!(effects(&scene.scene_live(&area, &v, &live)).is_empty());
    assert_eq!(counts.last(), Some(&0), "its particles gone with it");
    assert!(sims.is_empty() && live.leftovers() == 0);
}

#[test]
fn a_placed_emitter_starts_empty_for_one_draw_without_restarting_its_effect() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let burst = |x, key| Object {
        key,
        look: Look::Model(Preview::model("tst_vburst")),
        ..creature(x, 0., None, 0)
    };
    let a = ObjectKey(1);
    let area =
        area(&game, vec![burst(2., Some(a)), burst(7., Some(ObjectKey(2))), burst(12., None)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let v = view(&area);
    let mut live = Live::default();
    live.add(a);
    scene.apply_effect(&gpu, &game, &area, &mut live, a, FX, 10, KEPT).unwrap();
    scene.apply_effect_at(&gpu, &game, &mut live, FX, 1, Mat4::IDENTITY).unwrap();
    let mut sims = HashMap::new();
    let mut control = HashMap::new();
    // 2.5 births a step. A restart clears the fractional particle too.
    let dt = 0.125;
    for (i, want) in [0, 2, 5, 0, 2, 0, 2].into_iter().enumerate() {
        if i == 5 {
            assert!(live.finish_effect(a, FX));
        }
        scene.step(&area, &mut live, dt);
        let normal = scene.particles_live(&area, &v, &live, &mut control, dt, Mat4::IDENTITY).0;
        let (drawn, _) = if want == 0 {
            scene.particles_live_restarting(&area, &v, &live, &mut sims, dt, Mat4::IDENTITY, &[a])
        } else {
            scene.particles_live(&area, &v, &live, &mut sims, dt, Mat4::IDENTITY)
        };
        // Nearest first, then the other keyed object, the unkeyed one and the effects.
        assert_eq!(sims.len(), 5);
        assert!(normal[0].vertices.len() >= 80 * 6);
        assert_eq!(normal.len(), 5);
        assert_eq!(drawn.len(), normal.len() - usize::from(want == 0), "draw {i}");
        assert_eq!(drawn[usize::from(want > 0)..], normal[1..], "peers and effect on draw {i}");
        if want > 0 {
            assert_eq!(drawn[0].vertices.len(), want * 6);
        }
    }
}

#[test]
fn restarting_a_placed_emitter_keeps_chunks_of_the_same_model() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let debris = Object { look: Look::Model(Preview::model("tst_debris")), ..placeable(3., 1) };
    let area = area(&game, vec![debris]);
    let scene = AreaScene::new(&gpu, &game, &area);
    let v = view(&area);
    let live = Live::default();
    let mut sims = HashMap::new();
    let mut control = HashMap::new();
    let keys = [ObjectKey(1), ObjectKey(1), ObjectKey(99)];
    // Dust and stones use the same random stream. The restart shifts
    // the first dust birth past the next stone's, and mustn't move it.
    for i in 0..16 {
        let start = i % 4 == 0;
        let dt = if start { 0.25 } else { 0.125 };
        let (_, normal) = scene.particles_live(&area, &v, &live, &mut control, dt, Mat4::IDENTITY);
        let (dust, chunks) = if start {
            scene.particles_live_restarting(&area, &v, &live, &mut sims, dt, Mat4::IDENTITY, &keys)
        } else {
            scene.particles_live(&area, &v, &live, &mut sims, dt, Mat4::IDENTITY)
        };
        assert!(normal.len() >= 16, "chunks warm up as usual");
        assert!(
            chunks.iter().map(|c| c.transform).eq(normal.iter().map(|c| c.transform)),
            "draw {i}"
        );
        assert_eq!(dust.is_empty(), i % 4 < 3);
        assert_eq!(sims.len(), 1);
        assert_eq!(sims.values().next().unwrap().count(), chunks.len() + dust.len());
    }
    let mut hidden = v;
    hidden.show[ObjectKind::Placeable.index()] = false;
    scene.particles_live_restarting(&area, &hidden, &live, &mut sims, 0.1, Mat4::IDENTITY, &keys);
    assert!(sims.is_empty());
    let (dust, _) = scene.particles_live(&area, &v, &live, &mut sims, 0.1, Mat4::IDENTITY);
    assert!(dust[0].vertices.len() >= 14 * 6, "no restart queued while hidden");
}

/// A kept effect removed: a model without a `cessation` goes at once,
/// its particles with it; one with a `cessation` plays it and goes, the
/// effect ending as it does, and its particles live out under a key the
/// effect no longer owns (`remove_effect` doesn't cut them), born no
/// more, then let go.
#[test]
fn a_removed_effect_s_particles_go_with_it_or_live_out_its_cessation() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, None, 1)]);
    let v = view(&area);
    let drawn = |scene: &AreaScene, live: &Live, sims: &mut HashMap<_, _>| {
        let (batches, _) = scene.particles_live(&area, &v, live, sims, 0.1, Mat4::IDENTITY);
        batches.iter().map(|b| b.vertices.len()).sum::<usize>() / 6
    };
    // (No cessation.)
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), FX, 9, KEPT).unwrap();
    let mut sims = HashMap::new();
    for _ in 0..10 {
        scene.step(&area, &mut live, 0.1);
        drawn(&scene, &live, &mut sims);
    }
    live.remove_effect(ObjectKey(1), FX);
    let notices = scene.step(&area, &mut live, 0.1);
    assert_eq!(notices, [Notice::EffectEnded { object: Some(ObjectKey(1)), effect: FX }]);
    assert!(effects(&scene.scene_live(&area, &v, &live)).is_empty(), "the model gone");
    assert_eq!(drawn(&scene, &live, &mut sims), 0, "its particles with it");
    assert!(sims.is_empty() && live.leftovers() == 0);
    // (A cessation.)
    let mut live = Live::default();
    live.add(ObjectKey(1));
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), FX, 10, KEPT).unwrap();
    let mut sims = HashMap::new();
    for _ in 0..10 {
        scene.step(&area, &mut live, 0.1);
        drawn(&scene, &live, &mut sims);
    }
    live.remove_effect(ObjectKey(1), FX);
    let mut notices = Vec::new();
    for _ in 0..6 {
        notices.extend(scene.step(&area, &mut live, 0.1));
        drawn(&scene, &live, &mut sims);
    }
    assert_eq!(notices, [Notice::EffectEnded { object: Some(ObjectKey(1)), effect: FX }]);
    assert!(effects(&scene.scene_live(&area, &v, &live)).is_empty(), "the model gone");
    assert_eq!(live.leftovers(), 1);
    let mut counts = vec![drawn(&scene, &live, &mut sims)];
    assert_eq!(sims.len(), 1, "kept, under a key of its own");
    for _ in 0..45 {
        scene.step(&area, &mut live, 0.1);
        counts.push(drawn(&scene, &live, &mut sims));
    }
    assert!(counts[0] > 10 && counts.windows(2).all(|w| w[1] <= w[0]), "none born: {counts:?}");
    assert!(sims.is_empty() && counts.last() == Some(&0), "lived out (4 s): {counts:?}");
    scene.step(&area, &mut live, 0.1);
    assert_eq!(live.leftovers(), 0, "let go");
}

#[test]
fn finishing_one_attachment_skips_cessation_and_leaves_its_particles_to_expire() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, None, 1), creature(8.0, 0.0, None, 2)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let (a, b) = (ObjectKey(1), ObjectKey(2));
    for object in [a, b] {
        live.add(object);
        scene.apply_effect(&gpu, &game, &area, &mut live, object, FX, 10, KEPT).unwrap();
    }
    let mut sims = HashMap::new();
    let v = view(&area);
    let draw = |live: &Live, sims: &mut HashMap<_, _>| {
        scene.particles_live(&area, &v, live, sims, 0.1, Mat4::IDENTITY);
    };
    for _ in 0..10 {
        scene.step(&area, &mut live, 0.1);
        draw(&live, &mut sims);
    }
    assert_eq!(sims.len(), 2);
    assert!(live.finish_effect(a, FX));
    assert!(!live.finish_effect(a, FX));
    assert_eq!(effects(&scene.scene_live(&area, &v, &live)).len(), 1);
    draw(&live, &mut sims);
    assert!(sims.values().any(|s| s.stopped() && s.live()));
    assert_eq!(
        scene.step(&area, &mut live, 0.1),
        [Notice::EffectEnded { object: Some(a), effect: FX }]
    );
    assert_eq!(live.effect_models(Some(a), FX), 0);
    assert_eq!(live.effect_models(Some(b), FX), 1);
    for _ in 0..45 {
        assert!(scene.step(&area, &mut live, 0.1).is_empty());
        draw(&live, &mut sims);
    }
    assert_eq!(live.leftovers(), 0);
    assert_eq!(sims.len(), 1);
    assert!(sims.values().all(|s| s.live() && !s.stopped()));
    live.remove_effect(b, FX);
    assert!(!live.finish_effect(b, FX), "removal already started");
    assert!(scene.step(&area, &mut live, 0.1).is_empty());
    assert_eq!(live.effect_player(Some(b), FX, 0).unwrap().now().unwrap().0, "cessation");
}

/// A moving emitter sampled at the end of a long draw would put every
/// birth in the same place. Keep the 30 Hz trail even across clip changes.
#[test]
fn an_attachment_samples_the_same_trail_at_equal_ages() {
    let Some(gpu) = gpu() else { return };
    let game = game();
    let host = ObjectKey(1);
    let a = area(&game, vec![creature(3., 0., None, host.0)]);
    let v = view(&a);
    let mut scene = AreaScene::new(&gpu, &game, &a);
    const TICK: f32 = 1. / 30.;
    let mut run = |fixed: bool, pieces: &[f32], count: usize| {
        let mut live = Live::default();
        live.add(host);
        let missing = scene.apply_effect(&gpu, &game, &a, &mut live, host, FX, 16, KEPT).unwrap();
        assert!(missing.is_empty());
        if fixed {
            assert!(live.set_effect_particle_step(host, FX, true));
        }
        let mut sims = HashMap::new();
        let mut step = |dt| {
            assert!(scene.step(&a, &mut live, dt).is_empty());
            let (batches, _) = scene.particles_live(&a, &v, &live, &mut sims, dt, Mat4::IDENTITY);
            batches
        };
        if pieces[0] <= TICK {
            assert!(step(0.).is_empty());
        }
        (0..count)
            .map(|_| {
                let mut frame = Vec::new();
                for &dt in pieces {
                    frame = step(dt);
                }
                frame
            })
            .collect::<Vec<_>>()
    };
    let control = run(false, &[TICK], 36);
    assert_eq!(control[0][0].vertices.len(), 12);
    let center = |i: usize| {
        let vs = &control[1][0].vertices;
        (vs[i].pos[0] + vs[i + 2].pos[0]) * 0.5
    };
    assert!((center(0) - center(12)).abs() > 0.4, "two distinct sample positions");
    for (pieces, ticks) in [
        (&[TICK][..], 1),
        (&[TICK / 4.; 4], 1),
        (&[TICK / 8., TICK / 4., TICK / 2., TICK / 8.], 1),
        // Ten 30 ms draws cross tick boundaries and finish at the ninth.
        (&[0.03; 10], 9),
        // The first draw can span more than the ordinary 0.25 s clamp.
        (&[0.4], 12),
    ] {
        for (i, frame) in run(true, pieces, control.len() / ticks).iter().enumerate() {
            let tick = (i + 1) * ticks;
            let reference = &control[tick - 1];
            assert_eq!(frame.len(), 1);
            let (a, b) = (&frame[0].vertices, &reference[0].vertices);
            assert_eq!(a.len(), b.len(), "births at tick {tick} in {pieces:?}");
            for (p, q) in a.iter().zip(b) {
                assert!(
                    Vec3::from(p.pos).abs_diff_eq(Vec3::from(q.pos), 1e-5),
                    "tick {tick} in {pieces:?}: {:?} vs {:?}",
                    p.pos,
                    q.pos
                );
            }
        }
    }
}

/// Only one application uses fixed steps. Its model and the host still
/// move between samples. The two views keep separate particle histories.
#[test]
fn an_attachment_does_not_step_its_neighbors_or_outlive_its_key() {
    let Some(gpu) = gpu() else { return };
    let game = game();
    let debris = Object { look: Look::Model(Preview::model("tst_debris")), ..placeable(12., 3) };
    let a = area(&game, vec![creature(3., 0., None, 1), creature(8., 0., None, 2), debris]);
    let v = view(&a);
    let mut scene = AreaScene::new(&gpu, &game, &a);
    let (host, other) = (ObjectKey(1), ObjectKey(2));
    let mut setup = || {
        let mut live = Live::default();
        live.add(host);
        live.add(other);
        scene.apply_effect_at(&gpu, &game, &mut live, FX, 1, Mat4::IDENTITY).unwrap();
        assert!(!live.set_effect_particle_step(host, FX, true));
        for (who, key, row) in [(host, FX, 16), (host, SECOND, 9), (other, FX, 9)] {
            scene.apply_effect(&gpu, &game, &a, &mut live, who, key, row, KEPT).unwrap();
        }
        live
    };
    let mut live = setup();
    let mut ordinary = setup();
    let mut sims = HashMap::new();
    let mut second = HashMap::new();
    let mut control = HashMap::new();
    let camera = Mat4::IDENTITY;
    let half = 1. / 60.;
    let selected = |b: &ParticleBatch| b.texture.as_deref() == Some("spark");
    let mut previous = Vec::new();
    for i in 1..=13 {
        assert!(live.set_effect_particle_step(host, FX, true));
        let dt = if i == 8 { 0. } else { half };
        assert_eq!(scene.step(&a, &mut live, dt), scene.step(&a, &mut ordinary, dt));
        assert_eq!(live.player(host), ordinary.player(host));
        assert_eq!(
            live.effect_player(Some(host), FX, 0),
            ordinary.effect_player(Some(host), FX, 0)
        );
        let restart = if i == 6 { &[ObjectKey(3)][..] } else { &[] };
        let draw = |l, sims| scene.particles_live_restarting(&a, &v, l, sims, dt, camera, restart);
        let (actual, chunks) = draw(&live, &mut sims);
        let (normal, others) = draw(&ordinary, &mut control);
        assert!(actual.iter().filter(|b| !selected(b)).eq(normal.iter().filter(|b| !selected(b))));
        assert!(!others.is_empty());
        assert!(chunks.iter().map(|x| x.transform).eq(others.iter().map(|x| x.transform)));
        if i == 1 {
            assert!(!actual.iter().any(selected));
            assert!(normal.iter().any(selected));
            assert_eq!(live.effect_player(Some(host), FX, 0).unwrap().time(), half);
        }
        let sparks = |b: Vec<ParticleBatch>| b.into_iter().filter(selected).collect::<Vec<_>>();
        let here = sparks(actual);
        if dt == 0. {
            assert_eq!(here, previous);
        }
        // The second view sometimes skips an update. It must pick up
        // the missed sample without advancing the first view again.
        if i == 4 {
            let paused = scene.particles_live(&a, &v, &live, &mut second, 0., camera);
            assert_ne!(here, previous);
            assert_eq!(sparks(paused.0), previous, "keep the other view's last sampled pose");
        } else {
            assert_eq!(sparks(draw(&live, &mut second).0), here);
        }
        if i == 3 {
            // Reorient the billboards for a camera-only draw, then return.
            let mut turn = |cam| sparks(scene.particles_live(&a, &v, &live, &mut sims, 0., cam).0);
            assert_eq!(here[0].vertices.len(), 12);
            assert_ne!(turn(Mat4::from_rotation_y(1.)), here);
            assert_eq!(turn(camera), here);
        }
        previous = here;
    }
    assert!(live.finish_effect(host, FX));
    assert!(!live.set_effect_particle_step(host, FX, true));
    // A new view with no history cannot end either existing trail.
    scene.particles_live(&a, &v, &live, &mut HashMap::new(), 0., camera);
    assert_eq!(
        scene.step(&a, &mut live, 0.),
        [Notice::EffectEnded { object: Some(host), effect: FX }]
    );
    scene.apply_effect(&gpu, &game, &a, &mut live, host, FX, 16, KEPT).unwrap();
    scene.step(&a, &mut live, half);
    let (batches, _) = scene.particles_live(&a, &v, &live, &mut sims, half, camera);
    let old = sims.values().find(|s| s.stopped()).unwrap();
    assert_eq!(old.count(), 12);
    let counts =
        batches.into_iter().filter(selected).map(|b| b.vertices.len() / 6).collect::<Vec<_>>();
    assert_eq!(counts, [1, 12], "only the new attachment uses the ordinary interval");
    // The first view advances through expiry. The other is still paused.
    for _ in 0..2 {
        scene.step(&a, &mut live, 0.25);
        scene.particles_live(&a, &v, &live, &mut sims, 0.25, camera);
    }
    assert!(!sims.values().any(|s| s.stopped()));
    scene.step(&a, &mut live, 0.);
    scene.particles_live(&a, &v, &live, &mut second, 0., camera);
    assert_eq!(second.values().find(|s| s.stopped()).unwrap().count(), 12);
    drop(second);
    scene.step(&a, &mut live, 0.);
    assert_eq!(live.leftovers(), 0);
}

/// A 0.25 s cessation crosses seven complete ticks. A single draw can
/// span the whole clip. All views must still see the same dying trail.
#[test]
fn an_attachment_samples_the_last_clip_before_stopping() {
    let Some(gpu) = gpu() else { return };
    let game = game();
    let host = ObjectKey(1);
    let a = area(&game, vec![creature(3., 0., None, host.0)]);
    let v = view(&a);
    let mut scene = AreaScene::new(&gpu, &game, &a);
    let mut run = |pieces: &[f32]| {
        let mut live = Live::default();
        scene.apply_effect(&gpu, &game, &a, &mut live, host, FX, 16, KEPT).unwrap();
        assert!(live.set_effect_particle_step(host, FX, true));
        let mut sims = HashMap::new();
        let mut other = HashMap::new();
        scene.step(&a, &mut live, 0.);
        for view in [&mut sims, &mut other] {
            scene.particles_live(&a, &v, &live, view, 0., Mat4::IDENTITY);
        }
        live.remove_effect(host, FX);
        assert!(!live.set_effect_particle_step(host, FX, false));
        let mut notices = Vec::new();
        let mut last = Vec::new();
        for &dt in pieces {
            notices.extend(scene.step(&a, &mut live, dt));
            last = scene.particles_live(&a, &v, &live, &mut sims, dt, Mat4::IDENTITY).0;
        }
        assert_eq!(notices, [Notice::EffectEnded { object: Some(host), effect: FX }]);
        let count = |b: &[ParticleBatch]| b.iter().map(|p| p.vertices.len() / 6).sum::<usize>();
        assert_eq!(count(&last), 14, "{pieces:?}");
        assert!(sims.values().all(|s| s.stopped()));
        let dt = pieces.iter().sum();
        // Reading this camera while paused consumes no pending steps.
        let (paused, _) = scene.particles_live(&a, &v, &live, &mut other, 0., Mat4::IDENTITY);
        assert!(paused.is_empty());
        let late = scene.particles_live(&a, &v, &live, &mut other, dt, Mat4::IDENTITY).0;
        assert_eq!(count(&late), 14, "view drawn only at the end");
        last
    };
    let control = run(&[1. / 30.; 8]);
    for pieces in [&[0.25, 1. / 60.][..], &[0.1, 0.1, 1. / 15.], &[8. / 30.]] {
        let drawn = run(pieces);
        for (p, q) in drawn[0].vertices.iter().zip(&control[0].vertices) {
            assert!(
                Vec3::from(p.pos).abs_diff_eq(Vec3::from(q.pos), 1e-5),
                "{pieces:?}: {:?} vs {:?}",
                p.pos,
                q.pos
            );
        }
    }
}

#[test]
fn an_attachment_starts_a_new_view_cold_and_follows_a_returning_host() {
    let Some(gpu) = gpu() else { return };
    let game = game();
    let host = ObjectKey(1);
    let mut a = area(&game, vec![creature(3., 0., None, host.0)]);
    let v = view(&a);
    let mut scene = AreaScene::new(&gpu, &game, &a);
    let mut live = Live::default();
    scene.apply_effect(&gpu, &game, &a, &mut live, host, FX, 16, KEPT).unwrap();
    assert!(live.set_effect_particle_step(host, FX, true));
    let mut sims = HashMap::new();
    let half = 1. / 60.;
    let mut draw = |a: &AreaModel, elapsed, dt| {
        assert!(scene.step(a, &mut live, elapsed).is_empty());
        scene.particles_live(a, &v, &live, &mut sims, dt, Mat4::IDENTITY).0
    };
    // First seen on a camera-only draw after a long step.
    assert!(draw(&a, 0.4, 0.).is_empty());
    assert!(draw(&a, half, half).is_empty());
    assert_eq!(draw(&a, half, half)[0].vertices.len(), 12);
    // Temporarily losing the host must not discard elapsed animation.
    draw(&a, half, half);
    a.objects[0].key = None;
    assert!(draw(&a, half, half).is_empty());
    a.objects[0].key = Some(host);
    let frame = draw(&a, half * 2., half * 2.);
    // At 0.5 s, duration has played for 0.375 s. The moving arm is
    // centered exactly above the host again.
    let vs = &frame[0].vertices;
    let x = (vs[0].pos[0] + vs[2].pos[0]) * 0.5;
    assert!((x - 3.0).abs() < 1e-5, "{x}");
}

/// A lighting effect lights its object while it lasts: at a creature's
/// `headconjure` (here its origin) and offset as a held light is, at a
/// placeable's origin; and an effect's model casts the sun's shadows
/// where what moves does.
#[test]
fn a_lighting_effect_lights_and_effect_models_cast_shadows() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, None, 1), placeable(12.0, 2)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let v = View { lit: true, ..view(&area) };
    let lights = |scene: &AreaScene, live: &Live| scene.scene_live(&area, &v, live).lights.len();
    let none = lights(&scene, &live);
    for k in 1..=2 {
        scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(k), FX, 3, KEPT).unwrap();
    }
    scene.step(&area, &mut live, 0.1);
    let lit = scene.scene_live(&area, &v, &live);
    assert_eq!(lit.lights.len(), none + 2, "one each");
    let near = |x: f32| lit.lights.iter().any(|l| (l.position.x - x).abs() < 1.0);
    assert!(near(3.0) && near(12.0));
    live.remove_effect(ObjectKey(1), FX);
    scene.step(&area, &mut live, 0.1);
    assert_eq!(lights(&scene, &live), none + 1, "removed, its light goes");
    assert!(live.finish_effect(ObjectKey(2), FX));
    assert_eq!(lights(&scene, &live), none, "the light goes before the next step");
    // Shadows: as what moves casts them.
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), FX, 0, KEPT).unwrap();
    scene.step(&area, &mut live, 0.1);
    for (creature_shadows, casts) in [(true, true), (false, false)] {
        let v = View { creature_shadows, ..view(&area) };
        let drawn = scene.scene_live(&area, &v, &live);
        assert!(effects(&drawn).iter().all(|i| i.casts_shadows == casts), "{creature_shadows}");
    }
}

/// A duration effect fired at a location, as the client fires every
/// effect there: a model with an `impact` plays it once, stands held 3 s
/// and is gone; one with only a `duration` stays, looping it, until it
/// is removed.
#[test]
fn a_duration_effect_at_a_location_is_fired() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let here = Mat4::from_translation(Vec3::new(5.0, 5.0, 0.0));
    let (impact, stays) = (EffectKey(1), EffectKey(2));
    scene.apply_effect_at(&gpu, &game, &mut live, impact, 0, here).unwrap();
    scene.apply_effect_at(&gpu, &game, &mut live, stays, 7, here).unwrap();
    let playing =
        |live: &Live, e| live.effect_player(None, e, 0).unwrap().now().map(|(a, _)| a.to_string());
    scene.step(&area, &mut live, 0.25);
    assert_eq!(playing(&live, impact).as_deref(), Some("impact"));
    assert_eq!(playing(&live, stays).as_deref(), Some("duration"));
    for _ in 0..6 {
        assert!(scene.step(&area, &mut live, 0.5).is_empty(), "played, then held");
    }
    assert_eq!(playing(&live, impact).as_deref(), Some("impact"));
    let notices = scene.step(&area, &mut live, 0.5);
    assert_eq!(notices, [Notice::EffectEnded { object: None, effect: impact }], "its impact once");
    for _ in 0..20 {
        assert!(scene.step(&area, &mut live, 0.5).is_empty(), "the other stays");
    }
    assert_eq!(effects(&scene.scene_live(&area, &view(&area), &live)).len(), 1);
    live.remove_effect_at(stays);
    assert_eq!(
        scene.step(&area, &mut live, 0.1),
        [Notice::EffectEnded { object: None, effect: stays }]
    );
}

/// A duration row applied to an object as `DURATION_TYPE_INSTANT` is
/// fired, as the client fires it (`client_render`'s
/// `reading_effect_model_pairs` and `reading_fired_effect_lifetimes`): a
/// model with an `impact` plays it and stands held 3 s, gone at 4 s; one
/// with only a `duration` plays nothing, stands still and is gone as
/// soon; applied for a while, the same rows stay.
#[test]
fn a_duration_effect_applied_as_instant_is_fired() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, Some(3), 1)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    let v = view(&area);
    let o = Some(ObjectKey(1));
    let (impact, still, kept) = (EffectKey(1), EffectKey(2), EffectKey(3));
    let instant = EffectDuration::Instant;
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), impact, 9, instant).unwrap();
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), still, 7, instant).unwrap();
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), kept, 7, KEPT).unwrap();
    let playing =
        |live: &Live, e| live.effect_player(o, e, 0).unwrap().now().map(|(a, _)| a.to_string());
    scene.step(&area, &mut live, 0.1);
    assert_eq!(playing(&live, impact).as_deref(), Some("impact"));
    assert_eq!(playing(&live, still), None, "its duration not played");
    assert_eq!(playing(&live, kept).as_deref(), Some("duration"));
    let (mut t, mut ended) = (0.1f32, Vec::new());
    while t < 8.0 {
        for n in scene.step(&area, &mut live, 0.1) {
            ended.push((n, t + 0.1));
        }
        t += 0.1;
        let drawn = effects(&scene.scene_live(&area, &v, &live)).len();
        let standing = 1 + usize::from(t < 3.95) * 2;
        if !(3.95..=4.15).contains(&t) {
            assert_eq!(drawn, standing, "at {t}");
        }
    }
    assert_eq!(ended.len(), 2, "{ended:?}");
    for (n, at) in &ended {
        assert!(matches!(n, Notice::EffectEnded { object: Some(ObjectKey(1)), .. }));
        assert!((3.9..=4.2).contains(at), "its impact and 3 s, or 4 s still: {at}");
    }
    assert_eq!(live.effects().map(|(_, e, _)| e).collect::<Vec<_>>(), [kept], "the kept stays");
}

/// A row of several models fired at a location draws one of them, as the
/// client's (`client_render`'s `reading_effect_model_pairs`): the head's,
/// else the impact point's, else the ground's; on an object, every one
/// its hooks take.
#[test]
fn a_location_draws_one_model_of_a_row() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, Some(3), 1)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    let here = Mat4::from_translation(Vec3::new(5.0, 5.0, 0.0));
    let (three, two) = (EffectKey(1), EffectKey(2));
    scene.apply_effect_at(&gpu, &game, &mut live, three, 11, here).unwrap();
    scene.apply_effect_at(&gpu, &game, &mut live, two, 12, here).unwrap();
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), three, 11, KEPT).unwrap();
    assert_eq!(live.effect_models(None, three), 1);
    assert_eq!(live.effect_models(None, two), 1);
    // (On the creature: the head's and the ground's, it has no impact
    // node.)
    assert_eq!(live.effect_models(Some(ObjectKey(1)), three), 2);
    scene.step(&area, &mut live, 0.1);
    let playing = |e| {
        let p = live.effect_player(None, e, 0).unwrap();
        p.now().map(|(a, _)| a.to_string())
    };
    // (The head's `tst_vhd` its impact; the impact point's `tst_vroot`,
    // with only a duration, its duration.)
    assert_eq!(playing(three).as_deref(), Some("impact"));
    assert_eq!(playing(two).as_deref(), Some("duration"));
    let v = view(&area);
    let at_location = effects(&scene.scene_live(&area, &v, &live))
        .iter()
        .filter(|i| at(i).distance(Vec3::new(5.0, 5.0, 0.0)) < 1e-4)
        .count();
    assert_eq!(at_location, 2, "one of each row");
}

/// An effect model's dangly mesh swings as its own animation moves its
/// node (its `impact` ending, `duration` puts it a metre east), and
/// comes to rest drawn as its model has it.
#[test]
fn an_effect_s_dangly_mesh_swings_as_its_animation_moves_it() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(3.0, 0.0, None, 1)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(ObjectKey(1));
    scene.apply_effect(&gpu, &game, &area, &mut live, ObjectKey(1), FX, 13, KEPT).unwrap();
    let v = view(&area);
    let swung = |scene: &AreaScene, live: &Live| {
        let drawn = scene.scene_live(&area, &v, live);
        effects(&drawn).iter().any(|i| {
            i.state.as_ref().is_some_and(|s| s.meshes.iter().any(|m| m.vertices.is_some()))
        })
    };
    scene.step(&area, &mut live, 0.5);
    assert!(!swung(&scene, &live), "its impact holds the node still");
    // (Into its duration: the node a metre east.)
    scene.step(&area, &mut live, 0.6);
    assert!(swung(&scene, &live), "the strip swings");
    for _ in 0..1200 {
        scene.step(&area, &mut live, 1.0 / 60.0);
    }
    assert!(!swung(&scene, &live), "at rest");
}

/// A model put into the view by a layer, not the area's: drawn to the
/// pixel as the same model placed, turned and scaled too; on a hook where
/// an effect's hangs; one there is none of not drawn, nor one on an object
/// that isn't there; and let go with its last holder.
#[test]
fn a_model_put_down_by_a_layer_is_drawn_as_a_placed_one() {
    let Some(gpu) = gpu() else { return };
    let game = game();
    let mut object = placeable(12.0, 1);
    object.rotation = 0.6;
    object.visual =
        Some(mg_area::VisualTransform { scale: Vec3::splat(2.0), ..Default::default() });
    let with = area(&game, vec![object.clone()]);
    let without = area(&game, Vec::new());
    let v = View { lit: false, ..view(&with) };
    let placed = AreaScene::new(&gpu, &game, &with).scene(&with, &v);
    let mut scene = AreaScene::new(&gpu, &game, &without);
    let bare = scene.scene(&without, &v);
    let c = scene.placed_model(&gpu, &game, "TST_BOX").expect("the model");
    let again = scene.placed_model(&gpu, &game, "tst_box").expect("the model");
    assert!(std::sync::Arc::ptr_eq(&c, &again), "loaded once");
    drop(again);
    assert!(scene.placed_model(&gpu, &game, "tst_nothere").is_none());
    let at = Mat4::from_translation(Vec3::new(12.0, 5.0, 0.0))
        * Mat4::from_rotation_z(0.6)
        * Mat4::from_scale(Vec3::splat(2.0));
    let mut r = mg_render::Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 4);
    let camera = mg_area::overview(&without);
    let mut draw =
        |scene: &Scene| r.render_image(&gpu, &game.resman, scene, &camera, 256, 192).data;
    let mut added = scene.scene(&without, &v);
    added.instances.extend(mg_area::placed_models(&v, &[(c.clone(), at)]));
    assert!(draw(&added) == draw(&placed), "as a placed one");
    assert!(draw(&added) != draw(&bare), "drawn at all");
    let moved = mg_area::placed_models(&v, &[(c, at * Mat4::from_rotation_z(0.5))]);
    let mut other = scene.scene(&without, &v);
    other.instances.extend(moved);
    assert!(draw(&other) != draw(&placed), "its turn shows");

    let scene = AreaScene::new(&gpu, &game, &with);
    let fx = mg_preview::vfx::row(&game, 7).unwrap();
    let hook = scene.placed_hook(&with, 0, &fx, mg_preview::vfx::Hook::Root).expect("its ground");
    let (_, turn, at) = hook.to_scale_rotation_translation();
    assert!(at.distance(Vec3::new(12.0, 5.0, 0.5)) < 1e-5, "box_ground, scaled: {at}");
    assert!(turn.angle_between(glam::Quat::from_rotation_z(0.6)) < 1e-3);
    assert!(scene.placed_hook(&with, 0, &fx, mg_preview::vfx::Hook::Head).is_none());
    assert!(scene.placed_hook(&with, 9, &fx, mg_preview::vfx::Hook::Root).is_none());
}

const SECOND: EffectKey = EffectKey(41);
const SOURCE: (ObjectKey, Hook) = (ObjectKey(1), Hook::Head);
const TARGET: (ObjectKey, Hook) = (ObjectKey(2), Hook::Head);

/// Midpoints of the first and last edges of the drawn lightning strip.
fn ends(batch: &ParticleBatch) -> [Vec3; 2] {
    let v = &batch.vertices;
    let middle = |i: usize| (Vec3::from(v[i].pos) + Vec3::from(v[i + 1].pos)) * 0.5;
    [middle(0), middle(v.len() - 2)]
}

#[test]
fn a_beam_waits_for_both_poses_and_tracks_their_hooks_between_strikes() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let mut area = area(&game, vec![creature(3., 0., None, 1), creature(9., 0., None, 2)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let mut sims = HashMap::new();
    let mut bolts = |area: &AreaModel, scene: &AreaScene, live: &Live| {
        scene.particles_live(area, &view(area), live, &mut sims, 0.1, Mat4::IDENTITY).0
    };
    let offset = Some(Mat4::from_translation(Vec3::Z * 0.25));
    scene.apply_beam(&gpu, &game, &mut live, FX, 14, SOURCE, TARGET, offset).unwrap();
    live.add(SOURCE.0);
    scene.step(&area, &mut live, 0.25);
    assert!(live.has_effect(FX));
    assert_eq!(live.effect_models(None, FX), 0);
    assert!(effects(&scene.scene_live(&area, &view(&area), &live)).is_empty());
    assert!(bolts(&area, &scene, &live).is_empty());

    live.add(TARGET.0);
    scene.step(&area, &mut live, 0.25);
    assert_eq!(live.effect_player(None, FX, 0).unwrap().now(), Some(("pulse", 0.0)));
    let a = bolts(&area, &scene, &live);
    assert_eq!(a.len(), 1);
    let [start, end] = ends(&a[0]);
    assert!(start.distance(Vec3::new(3.5, 5., 1.75)) < 1e-5, "{start}");
    assert!(end.distance(Vec3::new(9.25, 5., 1.5)) < 1e-5, "{end}");

    // Both actors keep playing outside the view. Move the target as well.
    let away = mg_render::Camera {
        eye: Vec3::new(5., 5., 10.),
        target: Vec3::new(5., 6., 30.),
        fov_y: 0.6,
        near: 0.1,
        far: 100.,
    };
    area.objects[1].position.x -= 1.0;
    scene.step_seen(&area, &mut live, 0.25, Some(&mg_area::Sight::of(&away, 1.0)));
    let b = bolts(&area, &scene, &live);
    let [new_start, new_end] = ends(&b[0]);
    assert!(new_start.distance(start + Vec3::X * 0.25) < 1e-5);
    assert!(new_end.distance(end - Vec3::X * 0.75) < 1e-5);
    assert_eq!(live.effect_player(None, FX, 0).unwrap().now(), Some(("pulse", 0.25)));

    // A second beam on the same target is another occurrence.
    scene.apply_beam(&gpu, &game, &mut live, SECOND, 14, SOURCE, TARGET, None).unwrap();
    scene.step(&area, &mut live, 0.);
    assert_eq!(bolts(&area, &scene, &live).len(), 2);
    assert!(live.cancel_effect(FX));
    assert!(!live.cancel_effect(FX));
    assert_eq!(live.effects().collect::<Vec<_>>(), [(None, SECOND, 14)]);
    assert_eq!(bolts(&area, &scene, &live).len(), 1);
    live.forget(TARGET.0);
    assert!(!live.has_effect(SECOND));
    assert!(bolts(&area, &scene, &live).is_empty());
}

#[test]
fn beams_cannot_flash_or_reattach_to_replacements() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let mut area = area(&game, vec![creature(2., 0., None, 1), placeable(6., 2)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let root = (TARGET.0, Hook::Root);
    let beam = |scene: &mut AreaScene, live: &mut Live| {
        scene.apply_beam(&gpu, &game, live, FX, 14, SOURCE, root, None).unwrap();
    };
    beam(&mut scene, &mut live);
    live.add(TARGET.0);
    scene.step(&area, &mut live, 0.1);
    assert!(live.has_effect(FX));
    live.add(TARGET.0);
    assert!(!live.has_effect(FX), "target replaced while waiting for the source");
    beam(&mut scene, &mut live);
    scene.step(&area, &mut live, 0.1);
    live.forget(SOURCE.0);
    assert!(!live.has_effect(FX), "even the end that has never been listed");
    beam(&mut scene, &mut live);
    live.remove_effect_at(FX);
    live.add(SOURCE.0);
    assert!(scene.step(&area, &mut live, 0.1).is_empty());
    assert!(effects(&scene.scene_live(&area, &view(&area), &live)).is_empty());
    let mut sims = HashMap::new();
    let mut bolts = |area: &AreaModel, scene: &AreaScene, live: &Live| {
        scene.particles_live(area, &view(area), live, &mut sims, 0.1, Mat4::IDENTITY).0
    };
    assert!(bolts(&area, &scene, &live).is_empty());
    beam(&mut scene, &mut live);
    scene.step(&area, &mut live, 0.1);
    assert!(live.cancel_effect(FX), "after posing but before drawing");
    assert!(effects(&scene.scene_live(&area, &view(&area), &live)).is_empty());
    assert!(bolts(&area, &scene, &live).is_empty());
    for key in [SOURCE.0, TARGET.0] {
        beam(&mut scene, &mut live);
        scene.step(&area, &mut live, 0.1);
        assert!(ends(&bolts(&area, &scene, &live)[0])[1].distance(Vec3::new(6., 5., 0.25)) < 1e-5);
        live.add(key);
        assert!(!live.has_effect(FX));
        assert!(bolts(&area, &scene, &live).is_empty());
    }
    let ended = [Notice::EffectEnded { object: None, effect: FX }];
    scene.apply_beam(&gpu, &game, &mut live, FX, 14, SOURCE, TARGET, None).unwrap();
    assert_eq!(scene.step(&area, &mut live, 0.1), ended, "missing head hook");
    assert!(bolts(&area, &scene, &live).is_empty());
    beam(&mut scene, &mut live);
    scene.step(&area, &mut live, 0.1);
    area.objects[1].preview = Some(Preview::model("tst_hooked"));
    scene.update_objects(&gpu, &game, &area, &[1]);
    assert_eq!(scene.step(&area, &mut live, 0.1), ended, "the look changed");
    area.objects[1].preview = Some(Preview::model("tst_box"));
    scene.update_objects(&gpu, &game, &area, &[1]);
    beam(&mut scene, &mut live);
    scene.step(&area, &mut live, 0.1);
    area.objects.remove(0);
    scene.remove_object(&area, 0);
    assert_eq!(scene.step(&area, &mut live, 0.1), ended);
    assert!(scene.step(&area, &mut live, 0.1).is_empty());
    assert!(bolts(&area, &scene, &live).is_empty());
}

#[test]
fn identical_flights_have_independent_clocks_and_no_automatic_impact() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, Vec::new());
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let v = view(&area);
    let mut live = Live::default();
    let (start, end) = (Vec3::new(1., 2., 1.), Vec3::new(7., 4., 3.));
    let mut sims = HashMap::new();
    let mut trails = |scene: &AreaScene, live: &Live, dt| {
        scene.particles_live(&area, &v, live, &mut sims, dt, Mat4::IDENTITY).0
    };
    for (key, shot) in [(FX, Projectile::Model("tst_shot")), (SECOND, Projectile::Spell(5))] {
        scene.apply_projectile(&gpu, &game, &mut live, key, shot, start, end, 0.708).unwrap();
    }
    assert!(scene.step(&area, &mut live, 30.).is_empty());
    let frame = scene.scene_live(&area, &v, &live);
    let flights = effects(&frame);
    assert_eq!(flights.len(), 2);
    for shot in flights {
        assert_eq!(at(shot), start);
        assert!(shot.transform.y_axis.truncate().distance((end - start).normalize()) < 1e-5);
    }
    assert!(trails(&scene, &live, 30.).is_empty(), "no particles before launch");
    assert!(scene.step(&area, &mut live, 0.354).is_empty());
    assert_eq!(trails(&scene, &live, 0.354).len(), 2);
    assert!(live.cancel_effect(FX));
    assert_eq!(trails(&scene, &live, 0.).len(), 1);
    let frame = scene.scene_live(&area, &v, &live);
    let flights = effects(&frame);
    assert_eq!(flights.len(), 1);
    assert_eq!(at(flights[0]), (start + end) * 0.5);
    assert_eq!(live.effect_player(None, SECOND, 0).unwrap().now(), Some(("travel01", 0.354)));
    assert_eq!(
        scene.step(&area, &mut live, 0.354),
        [Notice::EffectEnded { object: None, effect: SECOND }]
    );
    assert!(!live.has_effect(SECOND));
    assert!(effects(&scene.scene_live(&area, &v, &live)).is_empty());
    assert!(trails(&scene, &live, 0.354).is_empty());
    assert!(scene.step(&area, &mut live, 1.).is_empty());
    let hit = Vec3::new(12., 9., 0.);
    scene.apply_effect_at(&gpu, &game, &mut live, FX, 0, Mat4::from_translation(hit)).unwrap();
    scene.step(&area, &mut live, 0.1);
    assert_eq!(at(effects(&scene.scene_live(&area, &v, &live))[0]), hit);
    assert_eq!(live.effect_player(None, FX, 0).unwrap().now(), Some(("impact", 0.1)));
    // A later flight has no authority over an impact already playing.
    scene
        .apply_projectile(&gpu, &game, &mut live, SECOND, Projectile::Spell(5), start, end, 0.708)
        .unwrap();
    scene.step(&area, &mut live, 0.1);
    assert_eq!(effects(&scene.scene_live(&area, &v, &live)).len(), 2);
    assert!(live.cancel_effect(SECOND));
    assert_eq!(live.effect_player(None, FX, 0).unwrap().now(), Some(("impact", 0.2)));
    assert_eq!(at(effects(&scene.scene_live(&area, &v, &live))[0]), hit);
}

#[test]
fn reuse_and_same_area_resets_discard_old_particles_and_pending_work() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![creature(2., 0., None, 1), creature(8., 0., None, 2)]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    let mut sims = HashMap::new();
    let mut draw = |scene: &AreaScene, live: &Live| {
        scene.particles_live(&area, &view(&area), live, &mut sims, 0.2, Mat4::IDENTITY).0
    };
    let shot = |scene: &mut AreaScene, live: &mut Live| {
        scene
            .apply_projectile(&gpu, &game, live, FX, Projectile::Spell(5), Vec3::ZERO, Vec3::X, 1.)
            .unwrap();
    };
    // Hold the model so reusing its key also reuses the same GPU data.
    let _held = scene.placed_model(&gpu, &game, "tst_shot").unwrap();
    for reset in [false, true] {
        live.add(SOURCE.0);
        live.add(TARGET.0);
        shot(&mut scene, &mut live);
        scene.step(&area, &mut live, 0.);
        assert!(draw(&scene, &live).is_empty());
        scene.step(&area, &mut live, 0.2);
        assert_eq!(draw(&scene, &live).len(), 1);
        if reset {
            scene.apply_beam(&gpu, &game, &mut live, SECOND, 14, SOURCE, TARGET, None).unwrap();
            scene
                .apply_beam(
                    &gpu,
                    &game,
                    &mut live,
                    EffectKey(42),
                    14,
                    SOURCE,
                    (ObjectKey(3), Hook::Root),
                    None,
                )
                .unwrap();
            scene
                .apply_effect_at(&gpu, &game, &mut live, EffectKey(43), 0, Mat4::IDENTITY)
                .unwrap();
            scene.step(&area, &mut live, 0.2);
            assert_eq!(draw(&scene, &live).len(), 2);
            live.reset();
            assert!(live.is_empty() && !live.has_effect(FX) && live.effects().next().is_none());
            assert_eq!(live.leftovers(), 0);
            live.add(SOURCE.0);
            live.add(TARGET.0);
        }
        shot(&mut scene, &mut live);
        assert!(scene.step(&area, &mut live, 1.5).is_empty());
        assert!(draw(&scene, &live).is_empty());
        assert_eq!(effects(&scene.scene_live(&area, &view(&area), &live)).len(), 1);
        live.reset();
        assert!(draw(&scene, &live).is_empty());
    }
    shot(&mut scene, &mut live);
    assert!(live.cancel_effect(FX));
    scene.step(&area, &mut live, 0.1);
    assert!(effects(&scene.scene_live(&area, &view(&area), &live)).is_empty());
}

#[test]
fn a_southbound_beam_lifts_its_source_and_keeps_the_target_pinned() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let mut area = area(&game, vec![creature(3., 0., None, 1), creature(3., 0., None, 2)]);
    area.objects[0].position = Vec3::new(3., 10., 0.5);
    let start = Vec3::new(3., 10., 2.);
    let end = Vec3::new(3., 5., 1.5);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    live.add(SOURCE.0);
    live.add(TARGET.0);
    let local = Mat4::from_scale_rotation_translation(
        Vec3::new(2., 1., 0.5),
        glam::Quat::from_rotation_y(0.4),
        Vec3::Z * 0.8,
    );
    // A small error in the last row must disappear before composition.
    let mut rounded = local;
    rounded.x_axis.w = f32::EPSILON;
    rounded.w_axis.w -= f32::EPSILON;
    scene.apply_beam(&gpu, &game, &mut live, FX, 14, SOURCE, TARGET, Some(rounded)).unwrap();
    scene
        .apply_projectile(&gpu, &game, &mut live, SECOND, Projectile::Spell(5), start, end, 1.)
        .unwrap();
    scene.step(&area, &mut live, 0.);
    let frame = scene.scene_live(&area, &view(&area), &live);
    let models = effects(&frame);
    let (beam, shot) = (models[0].transform, models[1].transform);
    assert!(
        shot.z_axis.z > 0.99 && shot.y_axis.truncate().distance((end - start).normalize()) < 1e-6
    );
    assert_eq!(beam.row(3), glam::Vec4::W);
    assert!(beam.abs_diff_eq(shot * local, 1e-6));
    let (batches, _) =
        scene.particles_live(&area, &view(&area), &live, &mut HashMap::new(), 0., Mat4::IDENTITY);
    let [from, to] = ends(&batches[0]);
    assert!(from.z > start.z + 0.79 && from.distance(beam.w_axis.truncate()) < 1e-5);
    assert!(to.distance(end) < 1e-5);
}

#[test]
fn an_inverse_affine_location_keeps_its_axes_and_an_exact_last_row() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    // The inverse rounds the bottom right entry to 0.99999994 on x86.
    let inverse = Mat4::from_scale_rotation_translation(
        Vec3::new(1.5, 0.3, 0.49),
        glam::Quat::from_rotation_x(0.31),
        Vec3::new(3., 4., 5.),
    )
    .inverse();
    scene.apply_effect_at(&gpu, &game, &mut live, FX, 0, inverse).unwrap();
    scene.step(&area, &mut live, 0.);
    let frame = scene.scene_live(&area, &view(&area), &live);
    let shown = effects(&frame)[0].transform;
    assert_eq!(shown.row(3), glam::Vec4::W);
    for i in 0..3 {
        assert_eq!(shown.row(i), inverse.row(i));
    }
}

#[test]
fn invalid_replacements_preserve_the_existing_occurrence() {
    let game = game();
    let Some(gpu) = gpu() else { return };
    let area = area(&game, vec![]);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let mut live = Live::default();
    scene.apply_effect_at(&gpu, &game, &mut live, FX, 0, Mat4::IDENTITY).unwrap();
    let mut shot = |model, end, seconds| {
        scene.apply_projectile(&gpu, &game, &mut live, FX, model, Vec3::ZERO, end, seconds)
    };
    for seconds in [0., -1., f32::INFINITY, f32::NAN] {
        assert_eq!(shot(Projectile::Spell(5), Vec3::Y, seconds), Err(EffectError::InvalidDuration));
    }
    assert_eq!(shot(Projectile::Spell(5), Vec3::NAN, 1.), Err(EffectError::InvalidTransform));
    assert_eq!(shot(Projectile::Spell(4), Vec3::Y, 1.), Err(EffectError::NoProjectile(4)));
    assert_eq!(
        shot(Projectile::Model("absent"), Vec3::Y, 1.),
        Err(EffectError::NoModel("absent".into()))
    );
    let mut beam = |row, transform| {
        scene.apply_beam(&gpu, &game, &mut live, FX, row, SOURCE, TARGET, transform)
    };
    assert_eq!(beam(99, None), Err(EffectError::NoRow(99)));
    assert_eq!(beam(3, None), Err(EffectError::NoBeam(3)));
    assert_eq!(beam(15, None), Err(EffectError::NoBeam(15)));
    let mut projective = Mat4::IDENTITY;
    projective.z_axis.w = 0.001;
    let infinite = Mat4::from_translation(Vec3::splat(f32::INFINITY));
    for bad in [Mat4::NAN, infinite, Mat4::ZERO, projective] {
        assert_eq!(
            scene.apply_beam(&gpu, &game, &mut live, FX, 14, SOURCE, TARGET, Some(bad)),
            Err(EffectError::InvalidTransform)
        );
        assert_eq!(
            scene.apply_effect_at(&gpu, &game, &mut live, FX, 1, bad),
            Err(EffectError::InvalidTransform)
        );
    }
    assert_eq!(live.effects().collect::<Vec<_>>(), [(None, FX, 0)]);
}

/// The installed models exercise the full path from rows through live
/// poses to visible pixels. Compare the same frame with and without each
/// effect so the actors' own movement cannot satisfy the test.
#[test]
fn stock_beam_and_projectile_draw_between_posed_creatures() {
    let root = mg_testkit::corpus!();
    let install = mg_resman::GameInstall::new(&root, None, "en");
    let game = GameData::new(
        mg_testkit::shared_resman(&install).unwrap(),
        GameData::open_tlk(&install).unwrap(),
    );
    let Some(gpu) = gpu() else { return };
    let actor = |key, x, angle, model: &str, idle: &str| {
        let look = Preview { idle: Some(idle.into()), ..Preview::model(model) };
        Object {
            key: Some(ObjectKey(key)),
            ..Object::new(ObjectKind::Creature, Vec3::new(x, 5., 0.), angle, Look::Model(look))
        }
    };
    let turn = std::f32::consts::FRAC_PI_2;
    let mut area = area(
        &game,
        vec![
            actor(1, 7.5, -turn, "c_goblina", "pause1"),
            actor(2, 12.5, turn, "c_ogrea", "cpause1"),
        ],
    );
    for tile in &mut area.tiles {
        tile.model = Some("ttr01_p03_01".into());
    }
    area.lighting.sun.ambient = 0x8e7365;
    area.lighting.sun.diffuse = 0x98abc6;
    area.lighting.sun_direction = Some(Vec3::new(-3., -5., 6.).normalize());
    let view = view(&area);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    let camera = mg_render::Camera {
        eye: Vec3::new(10., -2.5, 5.9),
        target: Vec3::new(10., 5., 1.25),
        fov_y: 0.52,
        near: 0.1,
        far: 100.,
    };
    let mut renderer = mg_render::Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 4);
    let mut render =
        |frame: &Scene| renderer.render_image(&gpu, &game.resman, frame, &camera, 640, 360).data;
    let mut live = Live::default();
    live.add(SOURCE.0);
    live.add(TARGET.0);
    let mut sims = HashMap::new();
    scene
        .apply_beam(&gpu, &game, &mut live, FX, 73, SOURCE, (TARGET.0, Hook::Impact), None)
        .unwrap();
    scene.step(&area, &mut live, 0.);
    let first = ends(&scene.particles_live(&area, &view, &live, &mut sims, 0., camera.view()).0[0]);
    scene.step(&area, &mut live, 0.354);
    let mut beam = scene.scene_live(&area, &view, &live);
    beam.particles = scene.particles_live(&area, &view, &live, &mut sims, 0.01, camera.view()).0;
    let mut expected = [Vec3::ZERO; 2];
    for (i, (model, clip, hook)) in
        [("c_goblina", "pause1", Hook::Head), ("c_ogrea", "cpause1", Hook::Impact)]
            .into_iter()
            .enumerate()
    {
        let c = scene.placed_model(&gpu, &game, model).unwrap();
        let pose = c.sample(Some(clip), 0.354);
        let node =
            mg_preview::vfx::hook_node(&c.base().model, mg_preview::vfx::Target::Creature, hook)
                .unwrap()
                .unwrap();
        expected[i] = (area.objects[i].model_transform() * pose.base()[node]).w_axis.truncate();
    }
    let pinned = beam
        .particles
        .iter()
        .filter(|b| {
            let [a, b] = ends(b);
            a.distance(expected[0]) < 1e-4 && b.distance(expected[1]) < 1e-4
        })
        .count();
    assert!(pinned > 0, "no bolt pinned to {expected:?}");
    assert!(first[0].distance(expected[0]) > 1e-4 && first[1].distance(expected[1]) > 1e-4);
    let beam = render(&beam);
    assert!(live.cancel_effect(FX));
    let without = render(&scene.scene_live(&area, &view, &live));
    scene
        .apply_projectile(
            &gpu,
            &game,
            &mut live,
            SECOND,
            Projectile::Spell(58),
            expected[0],
            expected[1],
            0.708,
        )
        .unwrap();
    let mut fire = Vec::new();
    for dt in std::iter::once(0.).chain(std::iter::repeat_n(0.059, 6)) {
        scene.step(&area, &mut live, dt);
        fire = scene.particles_live(&area, &view, &live, &mut sims, dt, camera.view()).0;
    }
    assert!(!fire.is_empty());
    let mut shot = scene.scene_live(&area, &view, &live);
    let glow = render(&shot);
    shot.particles = fire;
    let shot = render(&shot);
    assert!(live.cancel_effect(SECOND));
    assert!(scene.particles_live(&area, &view, &live, &mut sims, 0., camera.view()).0.is_empty());
    let after = render(&scene.scene_live(&area, &view, &live));
    assert!(glow != after, "the travel model lights the scene");
    for (name, with, bare) in [("beam", beam, without), ("shot", shot, glow)] {
        let changed = with
            .as_chunks::<4>()
            .0
            .iter()
            .zip(bare.as_chunks::<4>().0)
            .enumerate()
            .filter(|(i, (a, b))| (270..370).contains(&(i % 640)) && a != b)
            .count();
        eprintln!("{name} changed {changed} pixels in the center strip");
        assert!(changed > 50, "{name} must cross the gap between the two creatures");
    }
}
