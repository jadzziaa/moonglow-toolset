//! Objects pasted and dragged across steps (the owner's report: two lamp
//! posts copied and pasted across a sunken plaza's steps floated above
//! the gravel). On Medieval City 2's plaza (`tcm02_p03_01`) the street is
//! at 5 m, the gravel at 4 m, and the steps a 1 m ramp of the walkmesh.
//! An object up to [`ON_GROUND`] above the floor under it counts as
//! standing on it: a paste and a drag put it on the face under it. Higher,
//! it keeps its height above the floor (raised with Alt).

use crate::common::*;
use glam::{Vec2, Vec3};
use mg_area::ObjectKind;

/// The plaza's quarter with the steps: tile 1719 of `tcm02`, at column
/// 1, row 1 (10 to 20 m both ways). The gravel is at 4 m from x = 13.
const PLAZA: i32 = 1719;

/// How high above the floor an object still stands on it (the owner's
/// rule, 5.16.0).
const ON_GROUND: f32 = 0.25;

/// A module whose area holds a lamp post at each of `at`.
fn posts(at: &'static [Vec3]) -> impl Fn(&mut mg_module::Module, &mg_rules::GameData, ResRef) {
    move |m, game, area| {
        use mg_module::instances::{Placement, Placing, instance};
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let post = ResKey::parse("plc_lamppost", ResType::UTP).unwrap();
        let post = mg_gff::Gff::read(&game.resman.get(&post).unwrap()).unwrap();
        let list = at
            .iter()
            .map(|p| {
                let at = Placement { position: p.to_array(), rotation: 0.0 };
                instance(&placing, ResType::UTP, &post.root, at, &[]).unwrap()
            })
            .collect();
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(list));
        m.set_gff(key, &git).unwrap();
    }
}

/// The area's placeables' positions.
fn placeables(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<Vec3> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let list = git.root.list("Placeable List").unwrap();
    list.iter()
        .map(|p| Vec3::new(p.float("X").unwrap(), p.float("Y").unwrap(), p.float("Z").unwrap()))
        .collect()
}

/// The plaza with lamp posts at `at`, all selected, snapping off, the
/// camera over the steps, tilted as the owner's.
fn harness(name: &str, at: &'static [Vec3]) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness_with(name, "tcm02", Some(PLAZA), 4, None, &posts(at))?;
    h.state_mut().settings.snapping.set_grid(None);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = (0..at.len()).map(|i| (ObjectKind::Placeable, i)).collect();
    view.orbit = Some(mg_ui::area_view::Orbit {
        target: Vec3::new(13.0, 14.5, 4.5),
        yaw: -2.2,
        pitch: 0.7,
        distance: 14.0,
    });
    settle(&mut h);
    Some((h, area))
}

/// The walkmesh's height under `p` (one face everywhere on the plaza).
fn face(h: &Harness<'_, Moonglow>, area: ResRef, p: Vec2) -> f32 {
    let game = h.state().game.clone().unwrap();
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    mg_area::walk::Ground::new(&game, model).height(p, 4.5).expect("the plaza's walkmesh")
}

/// Copies the selection (the pointer over the view).
fn copy(h: &mut Harness<'_, Moonglow>, area: ResRef) {
    let mid = screen(h, area, Vec3::new(15.0, 15.0, 4.0));
    h.hover_at(mid);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    assert!(h.state().object_clip.is_some(), "copied");
}

/// Pastes the clipboard with its first object at `to` (on the ground);
/// with `shot`, the paste in hand saved there first.
fn paste(h: &mut Harness<'_, Moonglow>, area: ResRef, to: Vec3, shot: Option<&std::path::Path>) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    let at = screen(h, area, to);
    h.hover_at(at);
    h.run_steps(4);
    if let Some(path) = shot {
        h.render().expect("render").save(path).unwrap();
    }
    press(h, at, true, egui::Modifiers::NONE);
    press(h, at, false, egui::Modifiers::NONE);
    settle(h);
}

/// Seen from low and close, `target` in the middle: a post's foot
/// against the gravel.
fn low_shot(h: &mut Harness<'_, Moonglow>, area: ResRef, target: Vec3, path: &std::path::Path) {
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let above = view.orbit;
    view.selection.clear();
    view.orbit = Some(mg_ui::area_view::Orbit {
        target: target + Vec3::Z * 0.3,
        yaw: 0.6,
        pitch: 0.15,
        distance: 3.0,
    });
    settle(h);
    h.render().expect("render").save(path).unwrap();
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = above;
    settle(h);
}

/// Two lamp posts on the gravel, each a little above it (0.15 m, as a
/// placement on the steps' drawn treads or another program leaves one),
/// copied together and pasted so that the pair spans the steps, at many
/// places: every copy stands on the face under it, on the gravel, on the
/// steps and on the street. (They floated 0.15 m above it, the owner's
/// report.)
#[test]
fn two_posts_pasted_across_the_steps_stand_on_the_ground() {
    const AT: &[Vec3] = &[Vec3::new(15.0, 13.0, 4.15), Vec3::new(16.5, 14.5, 4.15)];
    let Some((mut h, area)) = harness("paste-steps", AT) else { return };
    copy(&mut h, area);
    let shots = shot_dir("paste-steps");
    let mut off = Vec::new();
    for (k, x) in [12.6f32, 10.6, 11.6, 12.2, 12.9, 13.4, 14.2].into_iter().enumerate() {
        let to = Vec3::new(x, 12.0, face(&h, area, Vec2::new(x, 12.0)));
        paste(&mut h, area, to, None);
        if let Some(dir) = shots.as_ref().filter(|_| k == 0) {
            // (The first pair alone: one copy at the foot of the steps,
            // the other on the gravel.)
            let p = placeables(&mut h, area);
            low_shot(&mut h, area, p[p.len() - 1], &dir.join("pasted.png"));
        }
        let p = placeables(&mut h, area);
        assert_eq!(p.len(), 2 * (k + 2), "{p:?}");
        for q in &p[p.len() - 2..] {
            let f = face(&h, area, q.truncate());
            if (q.z - f).abs() > 0.01 {
                off.push((to, *q, f));
            }
        }
    }
    assert!(off.is_empty(), "copies off the ground (pasted at, copy, face): {off:?}");
}

/// The rule on both sides: up to 0.25 m above the floor, a post pasted
/// and dragged stands on the face under it; at 0.3 m, it keeps its height
/// above the floor, up and down the steps (raised with Alt).
#[test]
fn up_to_a_quarter_meter_stands_on_the_ground_and_higher_keeps_its_lift() {
    for (lift, kept) in [(ON_GROUND, 0.0), (0.3, 0.3)] {
        let at: &'static [Vec3] = Box::leak(Box::new([Vec3::new(15.0, 13.0, 4.0 + lift)]));
        let name = format!("paste-steps-lift-{}", (lift * 100.0) as u32);
        let Some((mut h, area)) = harness(&name, at) else { return };
        // Pasted on the street and on the steps.
        copy(&mut h, area);
        for x in [11.0f32, 12.7] {
            let to = Vec3::new(x, 12.0, face(&h, area, Vec2::new(x, 12.0)));
            paste(&mut h, area, to, None);
            let q = *placeables(&mut h, area).last().unwrap();
            let f = face(&h, area, q.truncate());
            assert!((q.z - f - kept).abs() < 0.01, "lift {lift}, pasted at {to}: {q}, face {f}");
        }
        // The original dragged up the steps onto the street, then back
        // down onto the gravel.
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![(ObjectKind::Placeable, 0)];
        settle(&mut h);
        for to in [Vec3::new(11.0, 13.0, 5.0), Vec3::new(14.5, 12.5, 4.0)] {
            let from = placeables(&mut h, area)[0];
            let (a, b) = (screen(&h, area, from), screen(&h, area, to));
            drag(&mut h, a, b);
            settle(&mut h);
            let q = placeables(&mut h, area)[0];
            assert!((q.truncate() - from.truncate()).length() > 1.0, "moved: {from} to {q}");
            let f = face(&h, area, q.truncate());
            assert!((q.z - f - kept).abs() < 0.01, "lift {lift}, dragged to {q}, face {f}");
        }
    }
}

/// The owner's ruling on review 5.16's AV4: a small height above the
/// floor set by hand is kept. A post raised 0.1 m with Adjust Location's
/// Z is marked so (`MG_Lifted`): a paste and a drag keep its 0.1 m, up and
/// down the steps. Drop to Ground puts it on the floor and takes the mark
/// away, and a drag then keeps it on the floor.
#[test]
fn a_small_lift_set_by_hand_is_kept() {
    let at: &'static [Vec3] = Box::leak(Box::new([Vec3::new(15.0, 13.0, 4.0)]));
    let Some((mut h, area)) = harness("paste-steps-hand-lift", at) else { return };
    let lifted = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let list = git.root.list("Placeable List").unwrap();
        list.iter().map(|p| p.byte(mg_area::LIFTED) == Some(1)).collect::<Vec<_>>()
    };
    {
        let app = h.state_mut();
        app.adjust = mg_ui::area_tools::adjust(&app.area_views[&area]);
        let a = app.adjust.as_mut().unwrap();
        a.position.z = 4.1;
        a.changed[2] = true;
    }
    h.run_steps(2);
    h.get_by_label("OK").click();
    h.run_steps(3);
    settle(&mut h);
    assert!((placeables(&mut h, area)[0].z - 4.1).abs() < 1e-4);
    assert_eq!(lifted(&mut h), [true], "marked lifted by hand");
    // Pasted on the street and on the steps: 0.1 m above the face.
    copy(&mut h, area);
    for x in [11.0f32, 12.7] {
        let to = Vec3::new(x, 12.0, face(&h, area, Vec2::new(x, 12.0)));
        paste(&mut h, area, to, None);
        let q = *placeables(&mut h, area).last().unwrap();
        let f = face(&h, area, q.truncate());
        assert!((q.z - f - 0.1).abs() < 0.01, "pasted at {to}: {q}, face {f}");
    }
    assert_eq!(lifted(&mut h), [true, true, true], "the copies keep the mark");
    // Dragged up the steps onto the street: 0.1 m above it.
    let drag_to = |h: &mut Harness<'_, Moonglow>, to: Vec3| {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![(ObjectKind::Placeable, 0)];
        settle(h);
        let from = placeables(h, area)[0];
        let (a, b) = (screen(h, area, from), screen(h, area, to));
        drag(h, a, b);
        settle(h);
        let q = placeables(h, area)[0];
        assert!((q.truncate() - from.truncate()).length() > 1.0, "moved: {from} to {q}");
        q.z - face(h, area, q.truncate())
    };
    let lift = drag_to(&mut h, Vec3::new(11.0, 13.0, 5.0));
    assert!((lift - 0.1).abs() < 0.01, "dragged: {lift}");
    // Drop to Ground (G): on the floor, the mark taken away.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    let middle = h.state().area_views[&area].rect.center();
    h.hover_at(middle);
    h.key_press(egui::Key::G);
    h.run_steps(3);
    settle(&mut h);
    assert_eq!(lifted(&mut h)[0], false, "on the ground, not marked");
    let lift = drag_to(&mut h, Vec3::new(14.5, 12.5, 4.0));
    assert!(lift.abs() < 0.01, "on the ground still: {lift}");
}
