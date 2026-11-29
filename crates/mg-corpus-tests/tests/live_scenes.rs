//! The shipped areas' objects as a game client draws them through
//! `mg_area::Live` (the animated objects proposal's M2): with every object
//! keyed and none added, each area's scene is the area view's; with each
//! added and stepped to a time, each stands in its idle as the area view
//! draws it at that time (its dangly meshes swung as its idle moves them,
//! which the area view does not); and a door's look made as a client makes it
//! (`Look::door`) is the look read of it.

use std::collections::HashMap;

use mg_area::values::Look;
use mg_area::{AreaModel, AreaScene, Live, ObjectKey, View};
use mg_core::{ResRef, ResType};
use mg_gff::Gff;
use mg_render::{Gpu, Scene};
use mg_resman::ResKey;
use mg_set::Tileset;
use mg_testkit::corpus;

use crate::area_common::each_module;

fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    static BASE: std::sync::OnceLock<Option<Gpu>> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU adapter");
        }
        g
    });
    base.as_ref().map(|g| Gpu::new(g.device.clone(), g.queue.clone()))
}

/// What is drawn of an object: which instance (its object, model and
/// whether its meshes' state is played, a dangly mesh's swing aside) and its numbers (where, its
/// nodes); and the lights, where they are.
type Drawn = Vec<(String, Vec<f32>)>;

fn objects(scene: &Scene) -> Drawn {
    let instances = scene.instances.iter().filter(|i| i.object.is_some()).map(|i| {
        let mut numbers = i.transform.to_cols_array().to_vec();
        for m in i.pose.as_deref().into_iter().flatten() {
            numbers.extend(m.to_cols_array());
        }
        // (A dangly mesh's vertices are not counted: `Live` swings them
        // as an object's animation moves them, the area view does not.)
        let played = i.state.as_ref().is_some_and(|s| {
            s.meshes.iter().enumerate().any(|(k, m)| {
                let dangly = (i.model.mesh_data(k))
                    .is_some_and(|d| matches!(d.extra, mg_mdl::MeshExtra::Dangly(_)));
                m.alpha.is_some()
                    || m.selfillum.is_some()
                    || m.hidden
                    || (m.vertices.is_some() && !dangly)
            })
        });
        let which = format!("{:?} {} {played}", i.object, i.model.model.name);
        (which, numbers)
    });
    let lights = scene.lights.iter().map(|l| ("light".to_string(), l.position.to_array().to_vec()));
    instances.chain(lights).collect()
}

/// Where `a` and `b` differ past a thousandth (the time stepped in tenths
/// is not exactly the view's): the first such instance.
fn differ(a: &Drawn, b: &Drawn) -> Option<String> {
    if a.len() != b.len() {
        return Some(format!("{} instances and lights against {}", a.len(), b.len()));
    }
    let near = |x: &[f32], y: &[f32]| {
        x.len() == y.len() && x.iter().zip(y).all(|(x, y)| (x - y).abs() <= 1e-3 * (1.0 + y.abs()))
    };
    let (x, y) = a.iter().zip(b).find(|(x, y)| x.0 != y.0 || !near(&x.1, &y.1))?;
    let worst = (x.1.iter().zip(&y.1).enumerate())
        .map(|(i, (a, b))| (i, (a - b).abs(), *a, *b))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    Some(format!("{} against {} (of {} numbers, the farthest {worst:?})", x.0, y.0, x.1.len()))
}

/// A shipped area's objects drawn through an empty `Live` are drawn as
/// the area view draws them, keyed or not; added and stepped 1.3 s (in
/// steps of a frame), each idles as the area view's idle at 1.3 s.
#[test]
fn shipped_areas_draw_through_live_as_the_area_view() {
    let root = corpus!();
    let Some(gpu) = gpu() else { return };
    let (mut areas, mut keyed, mut doors, mut lengths) = (0, 0, 0, 0);
    let mut failures = Vec::new();
    each_module(&root, |opened| {
        let (name, m, game) = (&opened.name, &opened.module, &opened.game);
        let mut tilesets: HashMap<ResRef, Option<Tileset>> = HashMap::new();
        for area in m.areas().unwrap() {
            let gff = |t: ResType| {
                let data = game.resman.get(&ResKey::new(area, t)).ok()?;
                Gff::read(&data).ok()
            };
            let (Some(are), Some(git)) = (gff(ResType::ARE), gff(ResType::GIT)) else { continue };
            let tileset = are.root.resref("Tileset").and_then(|r| {
                tilesets.entry(r).or_insert_with(|| mg_area::tileset(game, r).ok()).clone()
            });
            // A door's look as a client makes it (`Look::door`, of its
            // appearance, generic type and state) is the look read of it.
            for d in git.root.list("Door List").unwrap_or_default() {
                let has = |f: &str| d.get(f).is_some();
                if has("AnimationReplace") || has("TextureReplace") {
                    continue;
                }
                let n = |f: &str| d.integer(f).and_then(|v| u32::try_from(v).ok());
                let generic = n("GenericType_New").or_else(|| n("GenericType")).unwrap_or(0);
                let state = mg_preview::saved_state(mg_area::ObjectKind::Door, d);
                let made = Look::door(game, n("Appearance").unwrap_or(0), generic, state);
                let read = Look::read(game, mg_area::ObjectKind::Door, d);
                if format!("{made:?}") != format!("{read:?}") {
                    failures.push(format!("{name}/{area}: a door: {made:?} against {read:?}"));
                }
                doors += 1;
            }
            let model = AreaModel::read(game, &are.root, &git.root, tileset.as_ref());
            if model.objects.is_empty() {
                continue;
            }
            let scene = AreaScene::new(&gpu, game, &model);
            let at = |t: f32| View { time: t, ..View::of(&model) };
            let mut keys = model.clone();
            for (i, o) in keys.objects.iter_mut().enumerate() {
                o.key = Some(ObjectKey(i as u64 * 3 + 1));
            }
            // (The time thirteen steps of a tenth come to, as a float: an
            // animation's keys at 1.3 s, a frame's start, tell 1.3 from
            // 1.3000001.)
            let clock = (0..13).fold(0.0f32, |t, _| t + 0.1);
            let today = objects(&scene.scene(&model, &at(clock)));
            let not_added = objects(&scene.scene_live(&keys, &at(clock), &Live::default()));
            if not_added != today {
                failures.push(format!(
                    "{name}/{area}: keyed, not added: {:?}",
                    differ(&not_added, &today)
                ));
            }
            let mut live = Live::default();
            for o in &keys.objects {
                live.add(o.key.unwrap());
            }
            for _ in 0..13 {
                scene.step(&keys, &mut live, 0.1);
            }
            // (The view's own time elsewhere: only the objects' own count.)
            let drawn = objects(&scene.scene_live(&keys, &at(7.0), &live));
            if let Some(first) = differ(&drawn, &today) {
                failures.push(format!("{name}/{area}: added, at 1.3 s: {first}"));
            }
            // The authored length of an object's idle (its model's or a
            // supermodel's) is a time, and a creature's `run` is its
            // `crun`.
            for (i, o) in model.objects.iter().enumerate() {
                let Some(p) = o.preview.as_ref() else { continue };
                let idle = p.idle.as_deref().filter(|_| p.animation_replace.is_empty());
                if let Some(l) = idle.and_then(|n| scene.animation_length(&model, i, n)) {
                    if !(l.is_finite() && l >= 0.0) {
                        failures.push(format!("{name}/{area}: object {i}: length {l}"));
                    }
                    lengths += 1;
                }
                if o.kind == mg_area::ObjectKind::Creature && p.animation_replace.is_empty() {
                    let (run, crun) = (
                        scene.animation_length(&model, i, "run"),
                        scene.animation_length(&model, i, "crun"),
                    );
                    if crun.is_some() && run != crun {
                        failures.push(format!("{name}/{area}: object {i}: {run:?} not {crun:?}"));
                    }
                }
            }
            areas += 1;
            keyed += keys.objects.len();
        }
    });
    eprintln!("{areas} areas, {keyed} objects keyed, {doors} doors made, {lengths} lengths");
    assert!(doors > mg_testkit::at_least(4000, 6), "only {doors} doors");
    assert!(lengths > mg_testkit::at_least(1000, 6), "only {lengths} idle lengths");
    assert!(areas > mg_testkit::at_least(800, 6), "only {areas} areas");
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}
