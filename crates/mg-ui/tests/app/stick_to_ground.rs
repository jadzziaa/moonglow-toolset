//! Stick to Ground (a builder's request of 12 December 2026): the area
//! header's toggle beside Onto Objects. On, a drag sets each placeable,
//! door, item and store it moves on the floor under it, as Drop to Ground
//! does (the hand-lift mark taken away); with Onto Objects on too, on the
//! top of the placeable under it. A sunk one keeps its depth, waypoints
//! and sounds their height. Off, a drag keeps each object's height above
//! the floor, as before. On Medieval City 2's plaza (`tcm02_p03_01`): the
//! street at 5 m, the gravel at 4 m, the steps a 1 m ramp between.
//! Pictures (with `MG_SHOT` set) in
//! `target/test-output/ui-stick-to-ground/`.

use crate::common::*;
use glam::{Vec2, Vec3};
use mg_area::ObjectKind;

/// The plaza's quarter with the steps: tile 1719 of `tcm02`, at column
/// 1, row 1 (10 to 20 m both ways). The gravel is at 4 m from x = 13.
const PLAZA: i32 = 1719;

/// A module whose area holds a lamp post at each of `posts`, a chest at
/// each of `chests` (after the posts in the list) and a waypoint at each
/// of `waypoints`.
pub(super) fn objects(
    posts: &'static [Vec3],
    chests: &'static [Vec3],
    waypoints: &'static [Vec3],
) -> impl Fn(&mut mg_module::Module, &mg_rules::GameData, ResRef) {
    move |m, game, area| {
        use mg_module::instances::{Placement, Placing, instance};
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let list = |name: &str, kind: ResType, at: &[Vec3]| -> Vec<mg_gff::Struct> {
            let bp = ResKey::parse(name, kind).unwrap();
            let bp = mg_gff::Gff::read(&game.resman.get(&bp).unwrap()).unwrap();
            at.iter()
                .map(|p| {
                    let at = Placement { position: p.to_array(), rotation: 0.0 };
                    instance(&placing, kind, &bp.root, at, &[]).unwrap()
                })
                .collect()
        };
        let mut placeables = list("plc_lamppost", ResType::UTP, posts);
        placeables.extend(list("plc_chest1", ResType::UTP, chests));
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(placeables));
        let waypoints = list("nw_waypoint001", ResType::UTW, waypoints);
        git.root.set("WaypointList", mg_gff::Value::List(waypoints));
        m.set_gff(key, &git).unwrap();
    }
}

/// The plaza with `posts`, `chests` and `waypoints`, snapping off, the
/// turning ring off (a post held by its pole near its foot took the ring
/// round it, and turned), the camera over the steps.
fn harness(
    name: &str,
    posts: &'static [Vec3],
    chests: &'static [Vec3],
    waypoints: &'static [Vec3],
) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let prepare = objects(posts, chests, waypoints);
    let (mut h, area) = area_harness_with(name, "tcm02", Some(PLAZA), 4, None, &prepare)?;
    h.state_mut().settings.snapping.set_grid(None);
    h.state_mut().settings.no_turn_ring = true;
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.orbit = Some(mg_ui::area_view::Orbit {
        target: Vec3::new(13.0, 14.5, 4.5),
        yaw: -2.2,
        pitch: 0.7,
        distance: 14.0,
    });
    settle(&mut h);
    Some((h, area))
}

/// The positions of the objects in `list` of the area's GIT, and whether
/// each is marked lifted by hand (`MG_Lifted`).
pub(super) fn placed(h: &mut Harness<'_, Moonglow>, area: ResRef, list: &str) -> Vec<(Vec3, bool)> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let (x, y, z) = match list {
        "WaypointList" => ("XPosition", "YPosition", "ZPosition"),
        _ => ("X", "Y", "Z"),
    };
    let list = git.root.list(list).unwrap();
    list.iter()
        .map(|p| {
            let at = Vec3::new(p.float(x).unwrap(), p.float(y).unwrap(), p.float(z).unwrap());
            (at, p.byte(mg_area::LIFTED) == Some(1))
        })
        .collect()
}

/// The walkmesh's height under `p` (one face everywhere on the plaza).
fn face(h: &Harness<'_, Moonglow>, area: ResRef, p: Vec2) -> f32 {
    let game = h.state().game.clone().unwrap();
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    mg_area::walk::Ground::new(&game, model).height(p, 4.5).expect("the plaza's walkmesh")
}

/// `selection` dragged by `by`, held at `grab` (a point on one of its
/// objects' models): the ground point under the pointer led as far; with
/// `shot`, the view mid-way saved there.
fn drag_by(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    selection: &[(ObjectKind, usize)],
    (grab, by): (Vec3, Vec2),
    shot: Option<&std::path::Path>,
) {
    h.state_mut().area_views.get_mut(&area).unwrap().selection = selection.to_vec();
    settle(h);
    let a = screen(h, area, grab);
    h.hover_at(a);
    h.run_steps(2);
    let under = h.state().area_views[&area].pointer.expect("the ground under the pointer");
    let to = under.truncate() + by;
    let b = screen(h, area, to.extend(face(h, area, to)));
    press(h, a, true, egui::Modifiers::NONE);
    for step in 1..=8 {
        h.hover_at(a + (b - a) * (step as f32 / 8.0));
        h.step();
    }
    if let Some(path) = shot {
        h.run_steps(3);
        h.render().expect("render").save(path).unwrap();
    }
    press(h, b, false, egui::Modifiers::NONE);
    settle(h);
}

/// A point on the pole of the lamp post at `at`, to hold it by.
fn pole(at: Vec3) -> Vec3 {
    at + Vec3::Z * 1.0
}

/// The toggle is in the header's Placing group, off by default; a click
/// turns it on in the settings (kept, as Onto Objects is), and its tip
/// says what it does.
#[test]
fn the_toggle_is_in_the_header_and_kept_in_the_settings() {
    let Some((mut h, _)) = harness("stick-toggle", &[], &[], &[]) else { return };
    assert!(!h.state().settings.stick_to_ground, "off by default");
    let toggled = |h: &Harness<'_, Moonglow>| {
        let header = h.get_by_label(AREA_HEADER);
        let node = header.get_by_label("Stick to Ground");
        node.accesskit_node().toggled()
    };
    assert_eq!(toggled(&h), Some(egui::accesskit::Toggled::False));
    h.get_by_label(AREA_HEADER).get_by_label("Stick to Ground").click();
    h.run_steps(3);
    assert!(h.state().settings.stick_to_ground, "on");
    assert_eq!(toggled(&h), Some(egui::accesskit::Toggled::True), "shown on");
    let saved = h.state().settings.saved_text();
    assert!(saved.contains("stick_to_ground:true"), "kept: {saved}");
    let (read, unread) = mg_ui::settings::Settings::read_fields(&saved).expect("it reads");
    assert!(unread.is_empty() && read.stick_to_ground, "read back on");
    h.get_by_label(AREA_HEADER).get_by_label("Stick to Ground").click();
    h.run_steps(3);
    assert!(!h.state().settings.stick_to_ground, "off again");
}

/// The first placeable's position, and how high above the floor under
/// it it stands.
fn post(h: &mut Harness<'_, Moonglow>, area: ResRef) -> (Vec3, f32) {
    let (q, _) = placed(h, area, "Placeable List")[0];
    (q, q.z - face(h, area, q.truncate()))
}

/// Westward up the steps from the gravel onto the street, and back.
const UP: Vec2 = Vec2::new(-4.0, 0.0);

/// A post raised 1.5 m above the gravel: off, a drag up the steps onto
/// the street keeps it 1.5 m above it (as before); on, the same drag sets
/// it on the street, one undo puts it back up in the air, and a drag back
/// down the steps keeps it on the floor. Pictures before, during and
/// after the drag with it on.
#[test]
fn a_raised_post_dragged_with_it_on_comes_down_to_the_floor() {
    const POSTS: &[Vec3] = &[Vec3::new(15.0, 13.0, 5.5)];
    let Some((mut h, area)) = harness("stick-raised", POSTS, &[], &[]) else { return };
    let shots = shot_dir("ui-stick-to-ground");
    let sel = [(ObjectKind::Placeable, 0)];
    // Off: its height above the floor kept.
    drag_by(&mut h, area, &sel, (pole(POSTS[0]), UP), None);
    let (q, lift) = post(&mut h, area);
    assert!(q.x < 12.0, "moved onto the street: {q}");
    assert!((lift - 1.5).abs() < 0.01, "off: kept 1.5 m up, {q}");
    drag_by(&mut h, area, &sel, (pole(q), -UP), None);
    let (q, lift) = post(&mut h, area);
    assert!(q.x > 14.0 && (lift - 1.5).abs() < 0.01, "off: back, 1.5 m up, {q}");
    // On: set on the street, the drag one command.
    h.state_mut().settings.stick_to_ground = true;
    if let Some(dir) = &shots {
        h.state_mut().area_views.get_mut(&area).unwrap().selection = sel.to_vec();
        settle(&mut h);
        h.render().expect("render").save(dir.join("before.png")).unwrap();
    }
    let before = h.state().ws.as_ref().unwrap().undo_depth();
    let during = shots.as_ref().map(|d| d.join("during.png"));
    drag_by(&mut h, area, &sel, (pole(q), UP), during.as_deref());
    if let Some(dir) = &shots {
        h.render().expect("render").save(dir.join("after.png")).unwrap();
    }
    let (on, lift) = post(&mut h, area);
    assert!(on.x < 12.0, "moved onto the street: {on}");
    assert!(lift.abs() < 0.01, "on: on the street, {on}");
    assert!(!placed(&mut h, area, "Placeable List")[0].1, "not marked lifted");
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.undo_depth(), before + 1, "one undo step");
    assert_eq!(ws.can_undo(), Some("Move"));
    // Undone: back up in the air where it was.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    settle(&mut h);
    let (back, _) = post(&mut h, area);
    assert!((back - q).length() < 0.01, "undone: {back}, was {q}");
    // From the street down the steps onto the gravel: on it.
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run_steps(3);
    settle(&mut h);
    drag_by(&mut h, area, &sel, (pole(on), -UP), None);
    let (q, lift) = post(&mut h, area);
    assert!(q.x > 14.0 && lift.abs() < 0.01, "on the gravel: {q}");
}

/// A post set 0.1 m up by hand (marked `MG_Lifted`): with it on, a drag
/// sets it on the floor and takes the mark away, as Drop to Ground does.
/// A post sunk 0.4 m into the gravel, dragged with it, keeps its depth
/// up the steps.
#[test]
fn a_hand_lift_is_taken_away_and_a_sunk_post_keeps_its_depth() {
    const POSTS: &[Vec3] = &[Vec3::new(15.0, 13.0, 4.1), Vec3::new(15.0, 15.0, 3.6)];
    let Some((mut h, area)) = harness("stick-hand-sunk", POSTS, &[], &[]) else { return };
    // (The first post's 0.1 m marked as set by hand: Adjust Location's.)
    let git = ResKey::new(area, ResType::GIT);
    let mark = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("Placeable List", 0),
        label: mg_area::LIFTED.into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    let setup = mg_edit::Command::new("Setup", vec![mark]);
    h.state_mut().actions.push(mg_ui::Action::Apply(setup));
    h.run_steps(3);
    settle(&mut h);
    assert!(placed(&mut h, area, "Placeable List")[0].1, "marked");
    h.state_mut().settings.stick_to_ground = true;
    let both = [(ObjectKind::Placeable, 0), (ObjectKind::Placeable, 1)];
    drag_by(&mut h, area, &both, (pole(POSTS[0]), UP), None);
    let p = placed(&mut h, area, "Placeable List");
    let lift = |q: Vec3| q.z - face(&h, area, q.truncate());
    assert!(p[0].0.x < 12.0 && p[1].0.x < 12.0, "both moved: {p:?}");
    assert!(lift(p[0].0).abs() < 0.01, "the hand lift: on the street, {p:?}");
    assert!(!p[0].1, "its mark taken away");
    assert!((lift(p[1].0) + 0.4).abs() < 0.01, "the sunk one: 0.4 m deep still, {p:?}");
}

/// A waypoint 1.5 m above the gravel dragged with a raised post, it on:
/// the post comes down to the street, the waypoint keeps its 1.5 m and
/// gets no mark.
#[test]
fn a_waypoint_keeps_its_height() {
    const POSTS: &[Vec3] = &[Vec3::new(15.0, 13.0, 5.5)];
    const WAYPOINTS: &[Vec3] = &[Vec3::new(15.0, 14.0, 5.5)];
    let Some((mut h, area)) = harness("stick-waypoint", POSTS, &[], WAYPOINTS) else { return };
    h.state_mut().settings.stick_to_ground = true;
    let both = [(ObjectKind::Placeable, 0), (ObjectKind::Waypoint, 0)];
    drag_by(&mut h, area, &both, (pole(POSTS[0]), UP), None);
    let (post, lift) = post(&mut h, area);
    let (wp, wp_lifted) = placed(&mut h, area, "WaypointList")[0];
    assert!(post.x < 12.0 && wp.x < 12.0, "both moved: {post} {wp}");
    assert!(lift.abs() < 0.01, "the post: on the street, {post}");
    let wp_lift = wp.z - face(&h, area, wp.truncate());
    assert!((wp_lift - 1.5).abs() < 0.01, "the waypoint: 1.5 m up still, {wp}");
    assert!(!wp_lifted, "no mark on the waypoint");
}

/// With Onto Objects on too, a post dragged over a chest stands on the
/// chest's top (not on its own: the selection is no surface); off the
/// chest again, on the floor. Onto Objects alone leaves a drag as it was.
#[test]
fn with_onto_objects_it_stands_on_the_chest_under_it() {
    const POSTS: &[Vec3] = &[Vec3::new(15.0, 13.0, 5.5)];
    const CHESTS: &[Vec3] = &[Vec3::new(16.0, 16.0, 4.0)];
    let Some((mut h, area)) = harness("stick-onto", POSTS, CHESTS, &[]) else { return };
    let sel = [(ObjectKind::Placeable, 0)];
    let over = CHESTS[0].truncate() - POSTS[0].truncate();
    // Onto Objects alone: the drag keeps its 1.5 m.
    h.state_mut().settings.place_onto_objects = true;
    drag_by(&mut h, area, &sel, (pole(POSTS[0]), over), None);
    let (q, lift) = post(&mut h, area);
    assert!((lift - 1.5).abs() < 0.01, "Onto Objects alone: kept, {q}");
    drag_by(&mut h, area, &sel, (pole(q), -over), None);
    // Both: on the chest's top, then on the gravel.
    h.state_mut().settings.stick_to_ground = true;
    let (q, _) = post(&mut h, area);
    drag_by(&mut h, area, &sel, (pole(q), over), None);
    let (q, _) = post(&mut h, area);
    assert!((q.truncate() - CHESTS[0].truncate()).length() < 0.3, "over the chest: {q}");
    assert!(q.z > 4.3 && q.z < 5.5, "on the chest's top: {q}");
    drag_by(&mut h, area, &sel, (pole(q), -over), None);
    let (q, lift) = post(&mut h, area);
    assert!(lift.abs() < 0.01, "off it, on the gravel: {q}");
    // (The chest never moved.)
    let (c, _) = placed(&mut h, area, "Placeable List")[1];
    assert!((c - CHESTS[0]).length() < 0.01, "{c}");
}

/// Space pressed (`down`) or let go.
fn space(h: &mut Harness<'_, Moonglow>, down: bool) {
    h.event(egui::Event::Key {
        key: egui::Key::Space,
        physical_key: Some(egui::Key::Space),
        pressed: down,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
}

/// The post dragged up the steps onto the street as [`drag_by`] drags it,
/// Space pressed half-way (after a widget is given the keyboard, with
/// `focus`) and held until the drag is let go: the Status Bar says
/// `before` before Space and `held` while it is held.
fn drag_with_space(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    grab: Vec3,
    focus: bool,
    (before, held): (&[&str], &[&str]),
) {
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    settle(h);
    let a = screen(h, area, grab);
    h.hover_at(a);
    h.run_steps(2);
    let under = h.state().area_views[&area].pointer.expect("the ground under the pointer");
    let to = under.truncate() + UP;
    let b = screen(h, area, to.extend(face(h, area, to)));
    press(h, a, true, egui::Modifiers::NONE);
    for step in 1..=4 {
        h.hover_at(a + (b - a) * (step as f32 / 8.0));
        h.step();
    }
    says(h, before, &[]);
    if focus {
        h.get_by_label(AREA_TOOLS).get_by_label("Select Objects").focus();
        h.run_steps(2);
    }
    space(h, true);
    for step in 5..=8 {
        h.hover_at(a + (b - a) * (step as f32 / 8.0));
        h.step();
    }
    says(h, held, &[]);
    press(h, b, false, egui::Modifiers::NONE);
    h.run_steps(2);
    space(h, false);
    settle(h);
}

/// Space held during a drag flips Stick to Ground for that drag (the
/// owner's ruling, "E key: Space"): off, a raised post comes down onto
/// the street and its drag is one step of Undo; on, it keeps its 1.5 m.
/// The Status Bar says what Space does, and what it does while held.
#[test]
fn space_held_during_a_drag_flips_it() {
    const POSTS: &[Vec3] = &[Vec3::new(15.0, 13.0, 5.5)];
    let Some((mut h, area)) = harness("stick-space", POSTS, &[], &[]) else { return };
    // Off, Space held: on the street.
    let before = h.state().ws.as_ref().unwrap().undo_depth();
    let says_off = (&["Space: Hold to stick to the ground"][..], &["Space: Stick to Ground"][..]);
    drag_with_space(&mut h, area, pole(POSTS[0]), false, says_off);
    let (q, lift) = post(&mut h, area);
    assert!(q.x < 12.0 && lift.abs() < 0.01, "off, Space held: on the street, {q}");
    assert!(!h.state().settings.stick_to_ground, "the setting as it was");
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), before + 1, "one undo step");
    // Back in the air, then on, Space held: its 1.5 m kept.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    settle(&mut h);
    h.state_mut().settings.stick_to_ground = true;
    let says_on =
        (&["Stick to Ground", "Space: Hold to keep heights"][..], &["Space: Heights kept"][..]);
    drag_with_space(&mut h, area, pole(POSTS[0]), false, says_on);
    let (q, lift) = post(&mut h, area);
    assert!(q.x < 12.0 && (lift - 1.5).abs() < 0.01, "on, Space held: kept 1.5 m up, {q}");
    // Off again, Space held while a widget has the keyboard: nothing
    // flipped (Space is the widget's), the height kept.
    h.state_mut().settings.stick_to_ground = false;
    let (q, _) = post(&mut h, area);
    let back = -UP;
    drag_by(&mut h, area, &[(ObjectKind::Placeable, 0)], (pole(q), back), None);
    let (q, lift) = post(&mut h, area);
    assert!(q.x > 14.0 && (lift - 1.5).abs() < 0.01, "back, 1.5 m up: {q}");
    let focused = &["Space: Hold to stick to the ground"][..];
    let says_focused = (focused, focused);
    drag_with_space(&mut h, area, pole(q), true, says_focused);
    let (q, lift) = post(&mut h, area);
    assert!(q.x < 12.0 && (lift - 1.5).abs() < 0.01, "a widget's Space: kept 1.5 m up, {q}");
}
