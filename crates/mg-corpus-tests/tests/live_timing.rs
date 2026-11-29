//! What a game client's creatures cost a frame through `mg_area::Live`
//! (the animated objects proposal's M3): M0's measure
//! (`mg-preview`'s `posing_stock_creatures_costs_a_frame`) on the path a
//! client drives, each frame `AreaScene::step_seen`, `scene_live` and the
//! draw.

use std::time::{Duration, Instant};

use glam::Vec3;
use mg_area::values::{Area, Look, Object};
use mg_area::{AreaModel, AreaScene, Live, ObjectKey, ObjectKind, Sight, View};
use mg_core::ResType;
use mg_gff::Gff;
use mg_render::{Camera, Gpu, Renderer};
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

/// 50, 150 and 300 of the game's creature blueprints (spread evenly over
/// every one) and of its bodies of parts, keyed and added to a `Live`,
/// each idling at a phase of its own, on a grid the camera sees whole, at
/// the development machine's screen (3440 by 1440, 4x MSAA, the game's
/// shaders), at 144 frames a second (a budget of 6.94 ms). Prints, as the
/// median of the frames, what `step_seen` took (the posing), `scene_live`
/// (the scene's instances), the draws' encoding and the whole frame, and
/// how many objects were posed (`Usage::posed`) and how many are drawn
/// with their dangly meshes swung (`Live::swing`). Then, for 300 bodies of
/// parts: all of them paused (still playbacks: posed once), and the camera
/// near (most of them out of its sight, `View::sight`).
/// `LIVE_COUNTS=50,150,300` (the default) sets the counts, `LIVE_FRAMES`
/// the frames timed (300), `LIVE_SETS=bodies` or `=game` one set alone.
/// Needs the game and a GPU; run in release, under the quiet lock:
/// `cargo test --release -p mg-corpus-tests --test areas live_creatures
/// -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, run by hand"]
fn live_creatures_cost_a_frame() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rm = &game.resman;
    let counts: Vec<usize> = std::env::var("LIVE_COUNTS")
        .unwrap_or_else(|_| "50,150,300".into())
        .split(',')
        .filter_map(|c| c.trim().parse().ok())
        .collect();
    let frames: usize =
        std::env::var("LIVE_FRAMES").ok().and_then(|f| f.parse().ok()).unwrap_or(300);
    let only = std::env::var("LIVE_SETS").unwrap_or_default();
    let most = counts.iter().copied().max().unwrap_or(0);
    let mut names = rm.list(ResType::UTC);
    names.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    let looks: Vec<Look> = names
        .iter()
        .filter_map(|n| {
            let gff = Gff::read(&rm.get_named(n.as_str()?, ResType::UTC).ok()?).ok()?;
            Some(Look::read(&game, ObjectKind::Creature, &gff.root))
        })
        .filter(|l| matches!(l, Look::Model(_)))
        .collect();
    let parts = |l: &Look| matches!(l, Look::Model(p) if !p.parts.is_empty());
    let spread = |of: Vec<&Look>| -> Vec<Look> {
        let step = (of.len() / most.max(1)).max(1);
        of.into_iter().step_by(step).take(most).cloned().collect()
    };
    let sets = [
        ("the game's creatures", spread(looks.iter().collect())),
        ("bodies of parts", spread(looks.iter().filter(|l| parts(l)).collect())),
    ];
    let (width, height) = (3440, 1440);
    let aspect = width as f32 / height as f32;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let dt = 1.0 / 144.0;
    // (What a frame of a set costs: `still` pauses every creature, `near`
    // puts the camera close.)
    let time = |what: &str, chosen: &[Look], still: bool, near: bool| {
        let n = chosen.len();
        let side = (n as f32).sqrt().ceil() as usize;
        let spacing = 2.5f32;
        let objects = (chosen.iter().enumerate()).map(|(i, look)| {
            let at = Vec3::new((i % side) as f32 * spacing, (i / side) as f32 * spacing, 0.0);
            let o = Object::new(ObjectKind::Creature, at, 0.0, look.clone());
            Object { key: Some(ObjectKey(i as u64)), ..o }
        });
        let values = Area { width: 1, height: 1, objects: objects.collect(), ..Area::default() };
        let area = AreaModel::from_values(&game, values, None);
        let mut scene = AreaScene::default();
        scene.update(&gpu, &game, &area);
        let middle = Vec3::new(side as f32 * spacing / 2.0, side as f32 * spacing / 2.0, 1.0);
        let far = side as f32 * spacing * 1.1 + 6.0;
        let camera =
            Camera::orbit(middle, if near { 6.0 } else { far }, -std::f32::consts::FRAC_PI_2, 0.85);
        let sight = Sight::of(&camera, aspect);
        let view = View {
            fog: false,
            shadows: false,
            creature_shadows: false,
            light_shadows: false,
            sight: Some(sight),
            ..View::of(&area)
        };
        // (Each its own phase: added one after another, a third of a second
        // apart.)
        let mut live = Live::default();
        for i in 0..n {
            live.add(ObjectKey(i as u64));
            scene.step_seen(&area, &mut live, 0.37, None);
        }
        if still {
            for i in 0..n {
                live.pause(ObjectKey(i as u64), true);
            }
        }
        let mut renderer = Renderer::new(&gpu, format, 4);
        renderer.game_shaders = true;
        let targets = mg_render::Targets::new(&gpu, format, 4, width, height);
        let (mut step, mut made, mut encode, mut whole) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut posed, mut instances, mut swung) = (0, 0, 0);
        let mut last: Option<wgpu::SubmissionIndex> = None;
        for frame in 0..frames + 4 {
            let t0 = Instant::now();
            scene.step_seen(&area, &mut live, dt, Some(&sight));
            let t1 = Instant::now();
            let s = scene.scene_live(&area, &view, &live);
            let t2 = Instant::now();
            posed = scene.usage().posed;
            instances = s.instances.len();
            swung = (0..n as u64)
                .filter(|&i| live.swing(ObjectKey(i)).is_some_and(|s| s.swung()))
                .count();
            // (One frame drawn while the next is posed and encoded.)
            if let Some(index) = last.take() {
                let _ = gpu.device.poll(wgpu::PollType::Wait {
                    submission_index: Some(index),
                    timeout: Some(Duration::from_secs(10)),
                });
            }
            let t3 = Instant::now();
            renderer.render_targets(&gpu, rm, &s, &camera, &targets);
            let t4 = Instant::now();
            last = Some(gpu.queue.submit([]));
            if frame >= 4 {
                step.push(t1 - t0);
                made.push(t2 - t1);
                encode.push(t4 - t3);
                whole.push((t2 - t0) + (t4 - t3));
            }
        }
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let ms = |mut v: Vec<Duration>| {
            v.sort();
            v.get(v.len() / 2).copied().unwrap_or_default().as_secs_f64() * 1000.0
        };
        println!(
            "  {what}, {n:3}{}{} ({instances} instances, {posed} posed, {swung} swinging): stepped {:5.2} ms, \
             scene {:5.2} ms, draws encoded {:5.2} ms, the frame {:5.2} ms; budget 6.94 ms",
            if still { ", paused" } else { "" },
            if near { ", camera near" } else { "" },
            ms(step),
            ms(made),
            ms(encode),
            ms(whole),
        );
    };
    for (what, set) in sets.iter().filter(|(what, _)| only.is_empty() || what.contains(&only)) {
        for &count in &counts {
            // (Every so many of the most, so that each count is as mixed.)
            let every = (set.len() / count.max(1)).max(1);
            let chosen: Vec<Look> = set.iter().step_by(every).take(count).cloned().collect();
            time(what, &chosen, false, false);
        }
    }
    if only.is_empty() || "bodies of parts".contains(&only) {
        let set = &sets[1].1;
        let every = (set.len() / most.max(1)).max(1);
        let chosen: Vec<Look> = set.iter().step_by(every).take(most).cloned().collect();
        time("bodies of parts", &chosen, true, false);
        time("bodies of parts", &chosen, false, true);
    }
}
