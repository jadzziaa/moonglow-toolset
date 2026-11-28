//! Every row of the install's `visualeffects.2da` applied in an area
//! (the animated objects proposal's M4): read (`mg_preview::vfx::row`),
//! its models loaded, applied to a medium creature (a bandit), a small
//! one (a halfling, which takes the medium's models as the client does),
//! a placeable (the models its hooks take), the small one's as instant
//! (fired), and a location (where every effect is fired, one model of
//! it: a model with an `impact` plays it and goes), stepped
//! and drawn with its particles until a fired one has played out, and a
//! lasting one a while, then removed through its `cessation`; every one
//! ends, and every model the table names that the install has is loaded.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use glam::{Mat4, Vec3};
use mg_area::values::{Area, Look, Object};
use mg_area::{
    AreaModel, AreaScene, EffectDuration, EffectKey, Live, Notice, ObjectKey, ObjectKind, View,
};
use mg_core::ResType;
use mg_gff::Gff;
use mg_preview::vfx::{self, Kind};
use mg_render::Gpu;
use mg_resman::GameInstall;
use mg_rules::GameData;

fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    let g = Gpu::headless();
    if g.is_none() {
        eprintln!("skipped: no GPU adapter");
    }
    g
}

/// The step, seconds, and how long at most an instant effect plays (with
/// the 3 s a fired model stands after its impact), or a duration effect
/// is left before it is removed and then plays its `cessation`.
const STEP: f32 = 1.0 / 30.0;
const LONGEST: f32 = 25.0;
const LASTING: f32 = 2.0;

#[test]
fn every_visual_effect_plays_out_in_an_area() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let table = game.table("visualeffects").unwrap();
    let rows: Vec<vfx::VisualEffect> =
        (0..table.len() as u32).filter_map(|r| vfx::row(&game, r)).collect();
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for r in &rows {
        *kinds.entry(format!("{:?}", r.kind)).or_default() += 1;
    }
    let with_models: Vec<vfx::VisualEffect> =
        rows.iter().filter(|r| r.has_model()).cloned().collect();
    let lights = rows.iter().filter(|r| vfx::light(&game, r).is_some()).count();
    eprintln!(
        "visualeffects.2da: {} rows, {} labeled ({kinds:?}), {} with a model, {lights} lighting effects",
        table.len(),
        rows.len(),
        with_models.len()
    );
    assert!(with_models.len() >= 450, "the install's effects with models: {}", with_models.len());
    let swept = mg_testkit::sweep(with_models, 4);
    let read = |name: &str| {
        let data = game.resman.get_named(name, ResType::UTC).unwrap();
        Look::read(&game, ObjectKind::Creature, &Gff::read(&data).unwrap().root)
    };
    let objects = vec![
        Object {
            key: Some(ObjectKey(1)),
            ..Object::new(ObjectKind::Creature, Vec3::new(5.0, 5.0, 0.0), 0.0, read("nw_bandit001"))
        },
        Object {
            key: Some(ObjectKey(2)),
            ..Object::new(
                ObjectKind::Creature,
                Vec3::new(10.0, 5.0, 0.0),
                0.0,
                read("nw_halfling001"),
            )
        },
        Object {
            key: Some(ObjectKey(3)),
            ..Object::new(
                ObjectKind::Placeable,
                Vec3::new(15.0, 5.0, 0.0),
                0.0,
                Look::placeable(&game, 0, 0, false),
            )
        },
    ];
    let values = Area { width: 2, height: 1, objects, ..Area::default() };
    let area = AreaModel::from_values(&game, values, None);
    let mut scene = AreaScene::new(&gpu, &game, &area);
    assert!((0..3).all(|i| scene.draws(&area, i)), "the three objects drawn: {:?}", scene.missing);
    let sizes: Vec<_> =
        area.objects.iter().map(|o| o.preview.as_ref().and_then(|p| p.size)).collect();
    assert_eq!(sizes, [Some(3), Some(2), None], "a bandit medium, a halfling small");
    let view = View { lit: true, ..View::of(&area) };
    let at = Mat4::from_translation(Vec3::new(5.0, 9.0, 0.0));
    let (mut applied, mut drawn_models, mut particles) = (0, 0, 0);
    let mut missing: BTreeSet<String> = BTreeSet::new();
    let mut unended = Vec::new();
    let mut longest = (0.0f32, String::new());
    for fx in &swept {
        let mut live = Live::default();
        for k in 1..=3 {
            live.add(ObjectKey(k));
        }
        for k in 1..=3 {
            let m = scene.apply_effect(
                &gpu,
                &game,
                &area,
                &mut live,
                ObjectKey(k),
                EffectKey(k),
                fx.row,
                // (The halfling's fired, as instant.)
                if k == 2 { EffectDuration::Instant } else { EffectDuration::Lasting },
            );
            missing.extend(m.unwrap_or_else(|e| panic!("{}: {e}", fx.label)));
        }
        missing.extend(
            scene.apply_effect_at(&gpu, &game, &mut live, EffectKey(4), fx.row, at).unwrap(),
        );
        applied += 4;
        let lasting = fx.kind == Kind::Duration;
        let (mut t, mut sims, mut ended) = (0.0f32, HashMap::new(), 0);
        let mut removed = false;
        while t < LONGEST + LASTING && live.effects().count() > 0 {
            if lasting && !removed && t >= LASTING {
                for k in 1..=3 {
                    live.remove_effect(ObjectKey(k), EffectKey(k));
                }
                live.remove_effect_at(EffectKey(4));
                removed = true;
            }
            let notices = scene.step(&area, &mut live, STEP);
            ended += notices.iter().filter(|n| matches!(n, Notice::EffectEnded { .. })).count();
            t += STEP;
            let frame = scene.scene_live(&area, &view, &live);
            let models = frame.instances.iter().filter(|i| i.object.is_none() && !i.tile);
            drawn_models = drawn_models.max(models.count());
            let (batches, _) =
                scene.particles_live(&area, &view, &live, &mut sims, STEP, Mat4::IDENTITY);
            particles += batches.iter().map(|b| b.vertices.len()).sum::<usize>();
        }
        // (The particles a cessation left live out, and are let go.)
        let mut after = 0.0;
        while live.leftovers() > 0 && after < 31.0 {
            scene.step(&area, &mut live, STEP);
            scene.particles_live(&area, &view, &live, &mut sims, STEP, Mat4::IDENTITY);
            after += STEP;
        }
        if live.leftovers() > 0 {
            unended.push(format!("{}: {} leftovers kept", fx.label, live.leftovers()));
        }
        let played = if lasting { t - LASTING } else { t };
        if played > longest.0 {
            longest = (played, fx.label.clone());
        }
        if ended != 4 || live.effects().count() > 0 {
            unended.push(format!("{} ({:?}): {ended} of 4 ended in {t:.1} s", fx.label, fx.kind));
        }
    }
    // (A model the table names that the install has is loaded: those
    // missing are nowhere.)
    let failed: Vec<&String> =
        missing.iter().filter(|m| game.resman.get_named(m, ResType::MDL).is_ok()).collect();
    eprintln!(
        "{} effects swept ({applied} applied), at most {drawn_models} models drawn at once, \
         {particles} particle vertices; models named and nowhere: {} {missing:?}; \
         the longest to play out: {longest:?}",
        swept.len(),
        missing.len()
    );
    assert!(failed.is_empty(), "models the install has, not loaded: {failed:?}");
    assert!(unended.is_empty(), "{} effects did not end: {unended:#?}", unended.len());
    assert!(drawn_models > 0 && particles > 0);
}
