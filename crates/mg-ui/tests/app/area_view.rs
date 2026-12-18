//! The area view: selecting, placing, moving and turning objects, the
//! camera, copy and paste.

use crate::common::*;

/// GitHub issue 25: Alt + left drag with nothing selected moves the
/// camera, the ground following the pointer, and moves nothing in the
/// area. With a selection it raises it wherever the drag begins, as
/// Aurora's does (a builder's ask: it took a press on the selection).
#[test]
fn alt_and_a_drag_moves_the_camera_or_raises_the_selection() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("alt-pan") else { return };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let revision = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().revision();
    let alt = egui::Modifiers::ALT;
    let drag = |h: &mut Harness<'_, Moonglow>, from: Vec3, to: Vec3| {
        let (a, b) = (screen(h, area, from), screen(h, area, to));
        h.event(egui::Event::ModifiersChanged(alt));
        h.hover_at(a);
        // (Alt held on: the press does not let it go.)
        let button = egui::PointerButton::Primary;
        h.event(egui::Event::PointerButton { pos: a, button, pressed: true, modifiers: alt });
        for k in 1..=6 {
            h.hover_at(a + (b - a) * (k as f32 / 6.0));
            h.step();
        }
        // (Alt let go before the button: the drag goes on as it began.)
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        press(h, b, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    let (before, changed) = (orbit(&h), revision(&h));
    // Nothing selected, on bare ground: the ground follows the pointer.
    // (Six steps of more than egui's drag threshold, 6 points, each: a
    // first step under it is no drag yet, and is lost. Four meters were
    // about 6 points a step, and passed or not as the toolbar wrapped.)
    drag(&mut h, Vec3::new(10.0, 10.0, 0.0), Vec3::new(16.0, 10.0, 0.0));
    let moved = orbit(&h).target - before.target;
    assert!((moved.x + 6.0).abs() < 0.6 && moved.y.abs() < 0.6, "panned: {moved:?}");
    assert_eq!(revision(&h), changed, "nothing in the area moved");
    // A waypoint selected, the drag begun off it: the waypoint raised, the
    // camera where it was.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    let before = orbit(&h);
    drag(&mut h, Vec3::new(5.0, 30.0, 0.0), Vec3::new(5.0, 34.0, 0.0));
    assert!((orbit(&h).target - before.target).length() < 1e-3, "not panned");
    assert_ne!(revision(&h), changed, "the waypoint raised");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Raise"));
}

/// A drag counts from where the button was pressed, not from where egui
/// first calls it a drag (some points on): the ground held follows the
/// pointer all the way, and Alt and a drag raise the selection as far for
/// a drag begun in small steps as for one made at once. A plain click
/// and a press held still past the time a click may take (egui then
/// calls it a drag) move nothing and leave no step to undo.
#[test]
fn a_drag_counts_from_the_press_and_a_still_press_changes_nothing() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("drag-from-press") else { return };
    let revision = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().revision();
    let undo =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(String::from);
    let alt = egui::Modifiers::ALT;
    // Alt and the left button pressed at `a`, the pointer led through
    // `steps` (from `a`), a frame each, and let go at the last.
    let drag = |h: &mut Harness<'_, Moonglow>, a: egui::Pos2, steps: &[egui::Vec2]| {
        h.event(egui::Event::ModifiersChanged(alt));
        h.hover_at(a);
        h.step();
        let button = egui::PointerButton::Primary;
        h.event(egui::Event::PointerButton { pos: a, button, pressed: true, modifiers: alt });
        h.step();
        for step in steps {
            h.hover_at(a + *step);
            h.step();
        }
        let end = a + steps.last().copied().unwrap_or_default();
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        press(h, end, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    // (Steps under egui's drag threshold first: they were lost.)
    let small = |to: egui::Vec2| [to * 0.05, to * 0.1, to * 0.5, to];

    // Nothing selected: the ground held stays under the pointer.
    let ground = Vec3::new(10.0, 10.0, 0.0);
    let a = screen(&h, area, ground);
    let changed = revision(&h);
    drag(&mut h, a, &small(egui::vec2(60.0, 0.0)));
    let now = screen(&h, area, ground);
    let off = (now - (a + egui::vec2(60.0, 0.0))).length();
    assert!(off < 1.5, "the ground held is {off} points from the pointer");
    assert_eq!(revision(&h), changed, "nothing in the area moved");

    // A waypoint selected: raised as far either way.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    let git = ResKey::new(area, ResType::GIT);
    let z = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let doc = ws.doc(&git).unwrap();
        doc.root.list("WaypointList").unwrap()[0].float("ZPosition").unwrap()
    };
    let (z0, a) = (z(&mut h), screen(&h, area, Vec3::new(5.0, 30.0, 0.0)));
    let up = egui::vec2(0.0, -40.0);
    drag(&mut h, a, &[up]);
    let at_once = z(&mut h) - z0;
    assert!(at_once > 0.1, "raised: {at_once}");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert_eq!(z(&mut h), z0, "undone");
    drag(&mut h, a, &small(up));
    let in_steps = z(&mut h) - z0;
    assert!((in_steps - at_once).abs() < 0.01, "raised {in_steps} in steps, {at_once} at once");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);

    // A plain click, and a press held still past a click's time: nothing.
    let (changed, last) = (revision(&h), undo(&h));
    let ground = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(ground);
    press(&h, ground, true, egui::Modifiers::NONE);
    press(&h, ground, false, egui::Modifiers::NONE);
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    // (Alt held at `a` a second by the window's clock: egui then calls it
    // a drag, the raise begun.)
    h.event(egui::Event::ModifiersChanged(alt));
    h.hover_at(a);
    h.step();
    let button = egui::PointerButton::Primary;
    h.event(egui::Event::PointerButton { pos: a, button, pressed: true, modifiers: alt });
    h.step();
    let from = h.ctx.input(|i| i.time);
    while h.ctx.input(|i| i.time) - from < 1.0 {
        h.hover_at(a);
        h.step();
    }
    assert!(h.state().area_views[&area].is_dragging(), "the still press is a drag");
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    press(&h, a, false, egui::Modifiers::NONE);
    settle(&mut h);
    assert_eq!(z(&mut h), z0, "a still press raises nothing");
    assert_eq!((revision(&h), undo(&h)), (changed, last), "and leaves no step to undo");
}

/// A press held still on a selected placeable's handles, the up arrow
/// and the turning ring, past the time a click may take (egui then calls
/// it a drag, and the handle is held): let go where it was taken, the
/// placeable is neither raised nor turned and no step is left to undo (a
/// placeable keeps a bearing, which is written whenever it is placed).
#[test]
fn a_handle_held_still_changes_nothing() {
    use glam::Vec3;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("handle-held-still") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        // (Turned a little: its bearing read back is not quite its own.)
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.3 };
        let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        item.set("Static", mg_gff::Value::Byte(0));
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Placeable, 0)];
    settle(&mut h);
    let chest = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[0].clone()
    };
    let pivot = Vec3::new(12.0, 30.0, 0.0);
    let radius = h.state().area_views[&area].handle_radius_at(pivot).unwrap();
    let was = (chest(&mut h), h.state().ws.as_ref().unwrap().revision());
    for (name, at) in [
        ("the up arrow", pivot + Vec3::Z * radius * 1.45),
        ("the turning ring", pivot + Vec3::new(0.3_f32.cos(), 0.3_f32.sin(), 0.0) * radius),
    ] {
        let at = screen(&h, area, at);
        h.hover_at(at);
        h.step();
        press(&h, at, true, egui::Modifiers::NONE);
        h.step();
        // (Held still a second by the window's clock: past egui's 0.8 s.)
        let from = h.ctx.input(|i| i.time);
        while h.ctx.input(|i| i.time) - from < 1.0 {
            h.hover_at(at);
            h.step();
        }
        assert!(h.state().area_views[&area].is_dragging(), "{name} held: a drag begun");
        press(&h, at, false, egui::Modifiers::NONE);
        settle(&mut h);
        assert!(!h.state().area_views[&area].is_dragging());
        let now = (chest(&mut h), h.state().ws.as_ref().unwrap().revision());
        assert_eq!(now, was, "{name} held still and let go changes nothing");
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Setup"), "{name}: no step");
    }
}

/// GitHub issue 26: a sideways scroll pans the area's view left and right
/// as the screen has it, without zooming; Shift and the wheel (which egui
/// reports sideways) still zoom, finer.
#[test]
fn a_sideways_scroll_pans_the_area_view() {
    let Some((mut h, area)) = area_harness("sideways-scroll") else { return };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let rect = h
        .state()
        .dock
        .iter_leaves()
        .find(|(_, l)| l.tabs.contains(&Tab::Area(area)))
        .map(|(_, l)| l.viewport)
        .unwrap();
    h.hover_at(rect.center());
    h.run_steps(2);
    let before = orbit(&h);
    let wheel = |h: &mut Harness<'_, Moonglow>, delta: egui::Vec2, modifiers: egui::Modifiers| {
        h.event_modifiers(
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers,
            },
            modifiers,
        );
        h.run_steps(30);
    };
    wheel(&mut h, egui::vec2(120.0, 0.0), egui::Modifiers::NONE);
    let after = orbit(&h);
    assert!((after.distance - before.distance).abs() < 1e-3, "no zoom");
    // Looking north (the overview), screen left and right are west and east.
    let moved = after.target - before.target;
    assert!(moved.x.abs() > 0.5 && moved.y.abs() < 0.05, "panned sideways: {moved:?}");
    // The other way, back.
    wheel(&mut h, egui::vec2(-120.0, 0.0), egui::Modifiers::NONE);
    assert!((orbit(&h).target - before.target).length() < 0.05);
    // Shift and the wheel: a zoom, as before. (Shift held through the
    // frames the scroll is spread over.)
    let shift = egui::Modifiers::SHIFT;
    h.event(egui::Event::ModifiersChanged(shift));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 120.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: shift,
    });
    h.run_steps(30);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    let shifted = orbit(&h);
    assert!(shifted.distance < before.distance - 0.1, "zoomed: {}", shifted.distance);
    assert!((shifted.target - before.target).length() < 0.05, "not panned");
    // A pinch on a touchpad zooms, no Ctrl held.
    h.event(egui::Event::Zoom(1.25));
    h.run_steps(3);
    let pinched = orbit(&h);
    assert!(pinched.distance < shifted.distance - 0.1, "pinched: {}", pinched.distance);
}

/// A middle click on the area view, with `modifiers` held.
fn middle_click(h: &mut Harness<'_, Moonglow>, pos: egui::Pos2, modifiers: egui::Modifiers) {
    let button = egui::PointerButton::Middle;
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.hover_at(pos);
    h.run_steps(1);
    // (Held through the frame: `event_modifiers` lets go after the event.)
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
    }
    h.run_steps(2);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

/// The area view's camera set to `orbit`, drawn once.
fn set_orbit(h: &mut Harness<'_, Moonglow>, area: ResRef, orbit: mg_ui::area_view::Orbit) {
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(orbit);
    h.run_steps(2);
}

/// El Grillo's ask (Blender's Alt + middle click): Alt + middle click on
/// the ground puts the camera's focus there, at the ground's height, at
/// once; the distance, the turn and the tilt stay. A plain middle click
/// does nothing (a short middle drag never jumps the view).
#[test]
fn a_middle_click_puts_the_focus_on_the_ground() {
    use glam::Vec3;
    // Tile 5 (column 1, row 1: 10 to 20 m each way) raised a step.
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.list_mut("Tile_List").unwrap()[5].set("Tile_Height", mg_gff::Value::Int(1));
        m.set_gff(key, &are).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("middle-focus", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    // Looking at the area's middle from the south-west, tilted.
    let at = Vec3::new(20.0, 20.0, 0.0);
    set_orbit(
        &mut h,
        area,
        mg_ui::area_view::Orbit { target: at, yaw: -2.2, pitch: 0.7, distance: 45.0 },
    );
    let raised = h.state().area_views[&area].model.as_ref().unwrap().tiles[5].position.z;
    assert!(raised > 0.5, "tile 5 is raised: {raised}");
    let before = orbit(&h);
    // Alt + middle click on the raised tile's middle.
    let on = screen(&h, area, Vec3::new(15.0, 15.0, raised));
    let picked = h.state().area_views[&area].focus_at(on).expect("ground under the pointer");
    assert!((picked - Vec3::new(15.0, 15.0, raised)).length() < 0.6, "on its walkmesh: {picked:?}");
    middle_click(&mut h, on, egui::Modifiers::ALT);
    let after = orbit(&h);
    assert!((after.target - picked).length() < 1e-3, "the focus at {:?}", after.target);
    assert!(after.target.z > 0.5, "at the ground's height: {}", after.target.z);
    assert_eq!(
        (after.distance, after.yaw, after.pitch),
        (before.distance, before.yaw, before.pitch),
        "the distance, the turn and the tilt kept"
    );
    // The point clicked is now the view's middle.
    let rect = h.state().area_views[&area].rect;
    assert!((screen(&h, area, picked) - rect.center()).length() < 1.0);
    // On the flat ground beside it: a plain middle click, or one with
    // Ctrl or Shift held (the middle drag's, up and down), leaves the
    // camera; Alt + middle click puts the focus there, at its height.
    let on = screen(&h, area, Vec3::new(30.0, 25.0, 0.0));
    for held in [
        egui::Modifiers::NONE,
        egui::Modifiers::SHIFT,
        egui::Modifiers::COMMAND | egui::Modifiers::CTRL,
    ] {
        middle_click(&mut h, on, held);
        assert_eq!(orbit(&h), after, "{held:?} + middle click");
    }
    let picked = h.state().area_views[&area].focus_at(on).unwrap();
    assert!(
        picked.z.abs() < 0.6 && (picked.truncate() - glam::Vec2::new(30.0, 25.0)).length() < 0.6
    );
    middle_click(&mut h, on, egui::Modifiers::ALT);
    let again = orbit(&h);
    assert!((again.target - picked).length() < 1e-3, "the focus at {:?}", again.target);
    assert_eq!((again.distance, again.yaw, again.pitch), (after.distance, after.yaw, after.pitch));
    // Nothing in the area changed.
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None);
}

/// Alt + middle click on the sky, or on the ground past the area's edge,
/// leaves the camera where it was.
#[test]
fn a_middle_click_off_the_ground_leaves_the_camera() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("middle-sky") else { return };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    // Low over the area's south edge, looking north: the sky above, the
    // ground past the north edge in sight.
    let low = mg_ui::area_view::Orbit {
        target: Vec3::new(20.0, 10.0, 0.0),
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: 0.25,
        distance: 20.0,
    };
    set_orbit(&mut h, area, low);
    let rect = h.state().area_views[&area].rect;
    let sky = egui::pos2(rect.center().x, rect.min.y + 20.0);
    assert_eq!(h.state().area_views[&area].focus_at(sky), None, "the sky");
    middle_click(&mut h, sky, egui::Modifiers::ALT);
    assert_eq!(orbit(&h), low, "a click on the sky");
    middle_click(&mut h, sky, egui::Modifiers::NONE);
    assert_eq!(orbit(&h), low);
    // Past the area's edge, on the ground's plane (the area is 40 m).
    let beyond = screen(&h, area, Vec3::new(20.0, 70.0, 0.0));
    assert!(rect.contains(beyond), "in sight: {beyond:?}");
    assert_eq!(h.state().area_views[&area].focus_at(beyond), None, "off the area");
    middle_click(&mut h, beyond, egui::Modifiers::ALT);
    assert_eq!(orbit(&h), low, "a click off the area");
}

/// A middle drag still turns the camera and Alt + middle drag still moves
/// it: neither puts the focus where it began. With Options › Area › Middle
/// drag moves the view, the other way round.
#[test]
fn a_middle_drag_turns_and_moves_the_camera_as_before() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("middle-drag") else { return };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let start = mg_ui::area_view::Orbit {
        target: Vec3::new(20.0, 20.0, 0.0),
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: 1.0,
        distance: 40.0,
    };
    let drag = |h: &mut Harness<'_, Moonglow>, modifiers: egui::Modifiers| {
        let from = screen(h, area, Vec3::new(14.0, 14.0, 0.0));
        let to = from + egui::vec2(-90.0, 0.0);
        let button = egui::PointerButton::Middle;
        h.event(egui::Event::ModifiersChanged(modifiers));
        h.hover_at(from);
        h.run_steps(1);
        h.event(egui::Event::PointerButton { pos: from, button, pressed: true, modifiers });
        for k in 1..=6 {
            h.hover_at(from + (to - from) * (k as f32 / 6.0));
            h.run_steps(1);
        }
        h.event(egui::Event::PointerButton { pos: to, button, pressed: false, modifiers });
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(3);
    };
    set_orbit(&mut h, area, start);
    drag(&mut h, egui::Modifiers::NONE);
    let turned = orbit(&h);
    assert!((turned.yaw - start.yaw).abs() > 0.3, "turned: {}", turned.yaw);
    assert_eq!((turned.target, turned.distance), (start.target, start.distance), "not moved");
    set_orbit(&mut h, area, start);
    drag(&mut h, egui::Modifiers::ALT);
    let moved = orbit(&h);
    assert_eq!((moved.yaw, moved.pitch, moved.distance), (start.yaw, start.pitch, start.distance));
    // Looking north, the ground follows the pointer west: the focus east.
    let by = moved.target - start.target;
    assert!(by.x > 2.0 && by.y.abs() < 0.6 && by.z == 0.0, "moved: {by:?}");

    // Options › Area › Middle drag moves the view (a builder's ask): the
    // two swapped, a middle drag moving the camera as Ctrl + drag does
    // and Alt + middle drag turning it.
    h.state_mut().settings.middle_drag_moves = true;
    set_orbit(&mut h, area, start);
    drag(&mut h, egui::Modifiers::NONE);
    let moved = orbit(&h);
    assert_eq!((moved.yaw, moved.pitch, moved.distance), (start.yaw, start.pitch, start.distance));
    let by = moved.target - start.target;
    assert!(by.x > 2.0 && by.y.abs() < 0.6 && by.z == 0.0, "moved: {by:?}");
    set_orbit(&mut h, area, start);
    drag(&mut h, egui::Modifiers::ALT);
    let turned = orbit(&h);
    assert!((turned.yaw - start.yaw).abs() > 0.3, "turned: {}", turned.yaw);
    assert_eq!((turned.target, turned.distance), (start.target, start.distance), "not moved");
    // A right drag still turns it.
    set_orbit(&mut h, area, start);
    let from = screen(&h, area, Vec3::new(14.0, 14.0, 0.0));
    let button = egui::PointerButton::Secondary;
    let modifiers = egui::Modifiers::NONE;
    h.hover_at(from);
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: from, button, pressed: true, modifiers });
    for k in 1..=6 {
        h.hover_at(from + egui::vec2(-15.0 * k as f32, 0.0));
        h.run_steps(1);
    }
    let to = from + egui::vec2(-90.0, 0.0);
    h.event(egui::Event::PointerButton { pos: to, button, pressed: false, modifiers });
    h.run_steps(3);
    let turned = orbit(&h);
    assert!((turned.yaw - start.yaw).abs() > 0.3, "right drag turned: {}", turned.yaw);
    assert_eq!(turned.target, start.target, "not moved");
}

#[test]
fn area_viewer_selects_moves_and_deletes() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("move") else { return };
    let view = &h.state().area_views[&area];
    let model = view.model.as_ref().expect("the area is read");
    assert_eq!((model.width, model.height, model.objects.len()), (4, 4, 2));
    assert!(model.problems.is_empty(), "{:?}", model.problems);
    let (x0, y0, turn) = waypoint(&mut h, area, 0).unwrap();

    // A click on the first waypoint's marker selects it.
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(on);
    press(&h, on, true, egui::Modifiers::NONE);
    press(&h, on, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);

    // Dragged 5 m east (by its feet: the ground under the pointer moves it):
    // one command moves it, its orientation untouched.
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    let to = screen(&h, area, Vec3::new(25.0, 20.0, 0.02));
    press(&h, on, true, egui::Modifiers::NONE);
    for k in 1..=4 {
        h.hover_at(on + (to - on) * (k as f32 / 4.0));
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let (x, y, t) = waypoint(&mut h, area, 0).unwrap();
    assert!((x - 25.0).abs() < 0.05 && (y - y0).abs() < 0.05, "moved to {x}, {y}");
    assert_eq!(t, turn, "the orientation is not rewritten");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(waypoint(&mut h, area, 0).map(|w| (w.0, w.1)), Some((x0, y0)));

    // Ctrl + click adds the second; Delete deletes both.
    let second = screen(&h, area, Vec3::new(30.0, 20.0, 0.9));
    h.hover_at(second);
    press(&h, second, true, egui::Modifiers::COMMAND);
    press(&h, second, false, egui::Modifiers::COMMAND);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection.len(), 2);
    h.key_press(egui::Key::Delete);
    h.run_steps(3);
    assert_eq!(waypoint(&mut h, area, 0), None, "both deleted");
    assert!(h.state().area_views[&area].selection.is_empty());
    // Undo brings them back; the second stays selectable.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(waypoint(&mut h, area, 1).is_some());
    h.hover_at(second);
    press(&h, second, true, egui::Modifiers::NONE);
    press(&h, second, false, egui::Modifiers::NONE);
    h.run_steps(2);
    if let Some(dir) = shot_dir("ui-area-move") {
        let img = h.render().expect("render");
        img.save(dir.join("area_view.png")).unwrap();
    }
}

/// The placeable brush (Paint): two placeables chosen in the palette,
/// painted in one stroke that one Undo takes away; a dab where the circle
/// is full lays nothing; Q turns them; Shift + wheel sizes the circle
/// rather than zooming; Escape puts the brush away.
#[test]
fn area_viewer_paints_placeables() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("paint") else { return };
    let placeables = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("Placeable List").unwrap_or(&[]).to_vec()
    };
    let at = |s: &mg_gff::Struct| glam::Vec2::new(s.float("X").unwrap(), s.float("Y").unwrap());
    let tree = ResKey::parse("plc_tree", ResType::UTP).unwrap();
    let shrub = ResKey::parse("plc_shrub", ResType::UTP).unwrap();
    // B over the view turns Paint on; with nothing chosen, Escape puts it
    // away again.
    h.hover_at(screen(&h, area, Vec3::new(20.0, 20.0, 0.0)));
    h.run_steps(1);
    h.key_press(egui::Key::B);
    h.run_steps(1);
    assert!(h.state().paint, "B turns Paint on");
    h.get_by_label_contains("Paint: choose placeables in the palette");
    h.key_press(egui::Key::Escape);
    h.run_steps(1);
    assert!(!h.state().paint, "Escape puts it away");
    {
        let app = h.state_mut();
        // (The Placeables palette shown, not the tileset's.)
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(tree);
        app.palette.chosen = vec![shrub];
        app.paint = true;
        app.settings.paint = mg_ui::settings::PaintSettings {
            radius_cm: 400,
            density: 20,
            spacing_cm: 100,
            flow: 100,
            turn_spread: 0,
            ..Default::default()
        };
    }
    h.run_steps(2);
    h.get_by_label_contains("Painting 2 placeables");
    // Reach Density in Brush when the pane cannot hold the inline field.
    area_tool(&mut h, "Density");
    close_area_popover(&mut h);
    assert!(h.state().paint, "closing Brush keeps Paint active");

    // A stroke: pressed at 12, 15 and dragged 8 m east, then let go.
    let from = screen(&h, area, Vec3::new(12.0, 15.0, 0.0));
    let to = screen(&h, area, Vec3::new(20.0, 15.0, 0.0));
    h.hover_at(from);
    h.run_steps(1);
    // Before the press, the dab it would lay shows, see-through.
    assert!(h.state().area_views[&area].paint.shown > 0, "the next dab shows");
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=8 {
        h.hover_at(from + (to - from) * (k as f32 / 8.0));
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let painted = placeables(&mut h);
    assert!(painted.len() >= 10, "painted {}", painted.len());
    for (i, p) in painted.iter().enumerate() {
        let q = at(p);
        assert!((7.9..=24.1).contains(&q.x) && (10.9..=19.1).contains(&q.y), "{q} off the stroke");
        let template = p.resref("TemplateResRef");
        assert!(template.is_some_and(|t| t == tree.resref || t == shrub.resref), "{template:?}");
        for o in &painted[i + 1..] {
            assert!(q.distance(at(o)) >= 0.99, "{q} and {} too near", at(o));
        }
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paint Placeables"));
    // One Undo takes the whole stroke away.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(placeables(&mut h).is_empty(), "one stroke, one command");

    // Q turns the brush: a click lays the circle's share (10 of 20 a
    // tile on 50 m²), each turned 15°; a click there again, nothing more.
    let spot = screen(&h, area, Vec3::new(28.0, 28.0, 0.0));
    h.hover_at(spot);
    h.run_steps(1);
    h.key_press(egui::Key::Q);
    h.run_steps(1);
    let click = |h: &mut Harness<'_, Moonglow>| {
        press(h, spot, true, egui::Modifiers::NONE);
        press(h, spot, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    click(&mut h);
    let painted = placeables(&mut h);
    assert_eq!(painted.len(), 10);
    for p in &painted {
        let bearing = p.float("Bearing").unwrap();
        assert!((bearing - 15f32.to_radians()).abs() < 1e-3, "turned {bearing}");
    }
    click(&mut h);
    assert_eq!(placeables(&mut h).len(), 10, "the circle is full");

    // Shift and the wheel, the button held down: a bigger circle, no zoom.
    let distance = h.state().area_views[&area].orbit.unwrap().distance;
    let shift = egui::Modifiers::SHIFT;
    press(&h, spot, true, egui::Modifiers::NONE);
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(shift));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 120.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: shift,
    });
    h.run_steps(30);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    press(&h, spot, false, egui::Modifiers::NONE);
    h.run_steps(1);
    assert!(h.state().settings.paint.radius_cm > 450, "{}", h.state().settings.paint.radius_cm);
    let now = h.state().area_views[&area].orbit.unwrap().distance;
    assert!((now - distance).abs() < 1e-3, "no zoom");

    // Looked at from nearer and lower, the circle around what was painted.
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.target = Vec3::new(27.0, 26.0, 0.0);
        o.distance = 22.0;
        o.pitch = 0.75;
    }
    h.run_steps(2);
    h.hover_at(screen(&h, area, Vec3::new(28.0, 28.0, 0.0)));
    h.run_steps(2);
    if let Some(dir) = shot_dir("ui-area-paint") {
        let img = h.render().expect("render");
        img.save(dir.join("area_view.png")).unwrap();
    }
    // Escape: Paint goes off; the placeables stay chosen.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().paint);
    assert_eq!(h.state().palette.chosen, [shrub]);
}

/// The brush's ghosts (the dab it would lay next, see-through) are drawn
/// again as they change: the pointer moved over the view, the picture is
/// drawn anew with them where it now is (the review's C-14: they no longer
/// make the picture follow the pointer, the brush's own stamp does).
#[test]
fn the_brush_s_ghosts_are_drawn_again_as_they_change() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("c14-ghosts") else { return };
    let tree = ResKey::parse("plc_tree", ResType::UTP).unwrap();
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(tree);
        app.paint = true;
        app.settings.paint = mg_ui::settings::PaintSettings {
            radius_cm: 200,
            density: 20,
            spacing_cm: 100,
            flow: 100,
            turn_spread: 0,
            ..Default::default()
        };
    }
    h.hover_at(screen(&h, area, Vec3::new(12.0, 12.0, 0.0)));
    h.run_steps(3);
    assert!(h.state().area_views[&area].paint.shown > 0, "the next dab shows");
    for spot in [Vec3::new(24.0, 24.0, 0.0), Vec3::new(12.0, 24.0, 0.0)] {
        let before = h.state().area_views[&area].pictures;
        h.hover_at(screen(&h, area, spot));
        h.run_steps(1);
        let now = h.state().area_views[&area].pictures;
        assert!(now > before, "the ghosts at {spot} drawn: {before} -> {now} pictures");
    }
}

/// The placeable brush's Row: a drag lays one placeable end to end along
/// it, each facing the same way, as one step.
#[test]
fn area_viewer_lays_a_row_of_placeables() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("paint-row") else { return };
    let placeables = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("Placeable List").unwrap_or(&[]).to_vec()
    };
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = ResKey::parse("plc_statue1", ResType::UTP);
        app.paint = true;
        app.settings.paint.row = true;
        app.settings.paint.gap_cm = 50;
    }
    h.run_steps(2);
    h.get_by_label_contains("Laying a row of plc_statue1");
    // (Gap in the header's Brush popover, in Row.)
    area_tool(&mut h, "Gap");
    close_area_popover(&mut h);
    let from = screen(&h, area, Vec3::new(8.0, 15.0, 0.0));
    let to = screen(&h, area, Vec3::new(32.0, 15.0, 0.0));
    h.hover_at(from);
    h.run_steps(1);
    assert_eq!(h.state().area_views[&area].paint.shown, 1, "a piece shows before the press");
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
    }
    h.run_steps(1);
    let shown = h.state().area_views[&area].paint.shown;
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let row = placeables(&mut h);
    assert!(row.len() >= 3, "laid {}", row.len());
    assert_eq!(row.len(), shown, "what showed is what is laid");
    let x = |i: usize| row[i].float("X").unwrap();
    let step = x(1) - x(0);
    assert!(step > 0.5, "a piece's length and the gap: {step}");
    for (i, p) in row.iter().enumerate() {
        assert!((p.float("Y").unwrap() - 15.0).abs() < 0.05, "along the drag");
        assert_eq!(p.float("Bearing"), row[0].float("Bearing"), "facing alike");
        if i > 0 {
            assert!((x(i) - x(i - 1) - step).abs() < 0.01, "evenly");
        }
    }
    assert!(x(row.len() - 1) < 32.0 + step, "no further than the drag");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(placeables(&mut h).is_empty(), "one row, one command");
}

/// The placeable brush's Fill: a drag across both axes fills the
/// rectangle with rows and columns of one placeable, as one step (a
/// builder's ask: floors).
#[test]
fn area_viewer_fills_a_rectangle_with_placeables() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("paint-fill") else { return };
    let placeables = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("Placeable List").unwrap_or(&[]).to_vec()
    };
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = ResKey::parse("plc_statue1", ResType::UTP);
        app.paint = true;
    }
    h.run_steps(2);
    // Fill, from the header's left group (Paint's options).
    area_click(&mut h, "Fill");
    h.run_steps(2);
    assert!(h.state().settings.paint.fill && !h.state().settings.paint.row);
    h.get_by_label_contains("Filling with plc_statue1");
    let from = screen(&h, area, Vec3::new(10.0, 10.0, 0.0));
    let to = screen(&h, area, Vec3::new(18.0, 16.0, 0.0));
    h.hover_at(from);
    h.run_steps(1);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
    }
    h.run_steps(1);
    let shown = h.state().area_views[&area].paint.shown;
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let laid = placeables(&mut h);
    assert_eq!(laid.len(), shown, "what showed is what is laid");
    let distinct = |field: &str| {
        let mut v: Vec<i64> =
            laid.iter().map(|p| (p.float(field).unwrap() * 100.0).round() as i64).collect();
        v.sort();
        v.dedup();
        v.len()
    };
    let (columns, rows) = (distinct("X"), distinct("Y"));
    assert!(columns >= 2 && rows >= 2, "{columns} columns, {rows} rows");
    assert_eq!(laid.len(), columns * rows, "a full grid");
    for p in &laid {
        let (x, y) = (p.float("X").unwrap(), p.float("Y").unwrap());
        assert!((9.0..19.5).contains(&x) && (9.0..17.5).contains(&y), "in the rectangle: {x}, {y}");
        assert_eq!(p.float("Bearing"), laid[0].float("Bearing"), "facing alike");
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(placeables(&mut h).is_empty(), "one fill, one command");
}

/// The placeable brush's Lock, Erase and a row of two legs: what Lock
/// paints is locked; Erase takes the chosen blueprint's placeables out of
/// its circle as one step, not locked ones nor another blueprint's; a
/// row begun at the last row's end goes on from it.
#[test]
fn area_viewer_erases_locks_and_goes_on_from_a_row() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("paint-erase") else { return };
    let placeables = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("Placeable List").unwrap_or(&[]).to_vec()
    };
    let tree = ResKey::parse("plc_tree", ResType::UTP).unwrap();
    let shrub = ResKey::parse("plc_shrub", ResType::UTP).unwrap();
    let choose = |h: &mut Harness<'_, Moonglow>, key: ResKey, s: mg_ui::settings::PaintSettings| {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(key);
        app.palette.chosen.clear();
        app.paint = true;
        app.settings.paint = s;
        h.run_steps(2);
    };
    let scatter = mg_ui::settings::PaintSettings {
        radius_cm: 300,
        density: 40,
        spacing_cm: 100,
        flow: 100,
        ..Default::default()
    };
    // (Where on the screen as the view is now.)
    let spot = Vec3::new(20.0, 20.0, 0.0);
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        h.run_steps(1);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    let of = |list: &[mg_gff::Struct], key: ResKey| {
        list.iter().filter(|p| p.resref("TemplateResRef") == Some(key.resref)).count()
    };
    let locked = |p: &mg_gff::Struct| p.integer(mg_area::LOCKED) == Some(1);

    // Shrubs, locked; then trees, not.
    choose(&mut h, shrub, mg_ui::settings::PaintSettings { lock: true, ..scatter });
    let lock = area_tool(&mut h, "Lock");
    assert_eq!(lock.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True), "Lock");
    close_area_popover(&mut h);
    click(&mut h, spot);
    let shrubs = placeables(&mut h);
    assert!(!shrubs.is_empty() && shrubs.iter().all(locked), "painted locked");
    choose(&mut h, tree, mg_ui::settings::PaintSettings { count_all: false, ..scatter });
    click(&mut h, spot);
    let both = placeables(&mut h);
    let trees = of(&both, tree);
    assert!(trees > 0 && both.iter().filter(|p| !locked(p)).count() == trees);

    // Erase, from the header: the trees in the circle go, as one step;
    // the shrubs (locked, and of another blueprint) stay.
    area_click(&mut h, "Erase");
    h.run_steps(2);
    assert!(h.state().settings.paint.erase);
    h.get_by_label_contains("Erasing plc_tree");
    click(&mut h, spot);
    let left = placeables(&mut h);
    assert_eq!((of(&left, tree), of(&left, shrub)), (0, shrubs.len()), "the trees went");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Erase Placeables"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(of(&placeables(&mut h), tree), trees, "one Undo brings them back");
    // A look, from nearer and lower: the eraser's circle over the trees,
    // each it would take out marked.
    let dir = shot_dir("ui-area-paint-erase");
    let orbit = h.state().area_views[&area].orbit;
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        (o.target, o.distance, o.pitch) = (Vec3::new(20.0, 22.0, 0.0), 18.0, 0.8);
    }
    h.run_steps(2);
    h.hover_at(screen(&h, area, spot));
    h.run_steps(2);
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("erase.png")).unwrap();
    }
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = orbit;
    h.run_steps(2);
    // The locked shrubs, chosen: the eraser passes them by.
    choose(&mut h, shrub, mg_ui::settings::PaintSettings { erase: true, ..scatter });
    click(&mut h, spot);
    assert_eq!(of(&placeables(&mut h), shrub), shrubs.len(), "locked ones stay");

    // A row east, then one begun at its end, north: the second's first
    // piece's back at the first's end.
    let statue = ResKey::parse("plc_statue1", ResType::UTP).unwrap();
    choose(&mut h, statue, mg_ui::settings::PaintSettings { row: true, ..Default::default() });
    let before = placeables(&mut h).len();
    let drag = |h: &mut Harness<'_, Moonglow>, from: Vec3, to: Vec3| {
        let (a, b) = (screen(h, area, from), screen(h, area, to));
        h.hover_at(a);
        h.run_steps(1);
        press(h, a, true, egui::Modifiers::NONE);
        for k in 1..=6 {
            h.hover_at(a + (b - a) * (k as f32 / 6.0));
        }
        h.run_steps(1);
        press(h, b, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    drag(&mut h, Vec3::new(8.0, 32.0, 0.0), Vec3::new(16.0, 32.0, 0.0));
    let end = h.state().area_views[&area].paint.row_end.expect("the row's end");
    assert!((end.y - 32.0).abs() < 0.05 && end.x >= 16.0, "{end}");
    let first = placeables(&mut h).len() - before;
    // (Pressed half a meter off the end: it goes on from the end itself.)
    drag(&mut h, end + Vec3::new(0.4, -0.3, 0.0), Vec3::new(end.x, 40.0, 0.0));
    let all = placeables(&mut h);
    let leg = &all[before + first..];
    assert!(!leg.is_empty());
    let x = |p: &mg_gff::Struct| p.float("X").unwrap();
    assert!(leg.iter().all(|p| (x(p) - end.x).abs() < 0.05), "north from the end");
    let y0 = leg.iter().map(|p| p.float("Y").unwrap()).fold(f32::MAX, f32::min);
    assert!(y0 > end.y && y0 < end.y + 3.0, "beginning at the end: {y0}");
    // A look: the two legs, and the second's end, ringed, where a third
    // would go on from.
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        (o.target, o.distance, o.pitch) = (Vec3::new(16.0, 36.0, 0.0), 20.0, 0.9);
    }
    h.run_steps(2);
    h.hover_at(screen(&h, area, Vec3::new(10.0, 38.0, 0.0)));
    h.run_steps(2);
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("row-legs.png")).unwrap();
    }
}

#[test]
fn area_viewer_places_draws_boxes_and_turns() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("place") else { return };
    let git_list = |h: &mut Harness<'_, Moonglow>, list: &str| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list(list).unwrap_or(&[]).to_vec()
    };
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
    };

    // A waypoint from the palette, placed on the ground where clicked.
    h.state_mut().palette.selected = ResKey::parse("nw_waypoint001", ResType::UTW);
    // (The Status Bar says it once the frame after has drawn it.)
    let started = std::time::Instant::now();
    while h.query_by_label_contains("Placing nw_waypoint001").is_none() {
        assert!(started.elapsed().as_secs() < 10, "never: the Status Bar's Placing");
        h.step();
    }
    click(&mut h, Vec3::new(15.0, 30.0, 0.0));
    h.run_steps(1);
    let waypoints = git_list(&mut h, "WaypointList");
    assert_eq!(waypoints.len(), 3);
    let (x, y) =
        (waypoints[2].float("XPosition").unwrap(), waypoints[2].float("YPosition").unwrap());
    assert!((x - 15.0).abs() < 0.1 && (y - 30.0).abs() < 0.1, "placed at {x}, {y}");
    assert_eq!(waypoints[2].float("YOrientation"), Some(1.0), "facing north, as Aurora");
    assert!(h.state().palette.selected.is_none(), "one click, one waypoint");
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 2)]);

    // A trigger, drawn: three corners, a double click on the fourth.
    h.state_mut().palette.selected = ResKey::parse("newgeneric", ResType::UTT);
    h.run_steps(1);
    for p in [[30.0, 30.0], [36.0, 30.0], [36.0, 36.0]] {
        click(&mut h, Vec3::new(p[0], p[1], 0.0));
    }
    let last = screen(&h, area, Vec3::new(30.0, 36.0, 0.0));
    h.hover_at(last);
    for _ in 0..2 {
        press(&h, last, true, egui::Modifiers::NONE);
        press(&h, last, false, egui::Modifiers::NONE);
    }
    h.run_steps(3);
    let triggers = git_list(&mut h, "TriggerList");
    assert_eq!(triggers.len(), 1, "the double click closes it");
    let points = triggers[0].list("Geometry").unwrap();
    assert_eq!(points.len(), 4);
    // It stands at its first corner; its points are relative to it.
    assert!((triggers[0].float("XPosition").unwrap() - 30.0).abs() < 0.1);
    assert_eq!(points[0].float("PointX"), Some(0.0));
    assert!((points[2].float("PointX").unwrap() - 6.0).abs() < 0.1);

    // Another, as a rectangle: one corner, then Alt and a click at the
    // corner opposite.
    h.state_mut().palette.selected = ResKey::parse("newgeneric", ResType::UTT);
    h.run_steps(1);
    click(&mut h, Vec3::new(10.0, 30.0, 0.0));
    let opposite = screen(&h, area, Vec3::new(14.0, 33.0, 0.0));
    h.hover_at(opposite);
    // (The right Alt of many keyboards, AltGr: Ctrl and Alt together, as
    // Windows reports it. The rectangle showed and the click did nothing.)
    let alt_gr = egui::Modifiers::ALT | egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    press(&h, opposite, true, alt_gr);
    press(&h, opposite, false, alt_gr);
    h.run_steps(3);
    let triggers = git_list(&mut h, "TriggerList");
    assert_eq!(triggers.len(), 2, "Alt and a click place the rectangle");
    let points = triggers[1].list("Geometry").unwrap();
    assert_eq!(points.len(), 4);
    assert!((points[2].float("PointX").unwrap() - 4.0).abs() < 0.2);
    assert!((points[2].float("PointY").unwrap() - 3.0).abs() < 0.2);

    // And with Alt pressed and let go before the click: many Linux window
    // managers keep an Alt + click to move the window, so the view never
    // hears of the click, and of Alt no longer. The rectangle stays.
    h.state_mut().palette.selected = ResKey::parse("newgeneric", ResType::UTT);
    h.run_steps(1);
    click(&mut h, Vec3::new(20.0, 10.0, 0.0));
    let opposite = screen(&h, area, Vec3::new(23.0, 12.0, 0.0));
    h.hover_at(opposite);
    h.run_steps(1);
    h.event_modifiers(egui::Event::PointerMoved(opposite), egui::Modifiers::ALT);
    h.run_steps(2);
    press(&h, opposite, true, egui::Modifiers::NONE);
    press(&h, opposite, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let triggers = git_list(&mut h, "TriggerList");
    assert_eq!(triggers.len(), 3, "Alt, let go, and a click place the rectangle");
    let points = triggers[2].list("Geometry").unwrap();
    assert_eq!(points.len(), 4);
    assert!((points[2].float("PointX").unwrap() - 3.0).abs() < 0.2);
    assert!((points[2].float("PointY").unwrap() - 2.0).abs() < 0.2);
    // Alt held to lead the view about (a middle drag) asks for none: the
    // next click is the outline's second corner.
    h.state_mut().palette.selected = ResKey::parse("newgeneric", ResType::UTT);
    h.run_steps(1);
    click(&mut h, Vec3::new(20.0, 20.0, 0.0));
    let (button, alt) = (egui::PointerButton::Middle, egui::Modifiers::ALT);
    for pressed in [true, false] {
        let event = egui::Event::PointerButton { pos: opposite, button, pressed, modifiers: alt };
        h.event_modifiers(event, alt);
    }
    h.run_steps(2);
    click(&mut h, Vec3::new(23.0, 22.0, 0.0));
    assert_eq!(h.state().area_views[&area].outline.len(), 2, "a corner, not a rectangle");
    assert_eq!(git_list(&mut h, "TriggerList").len(), 3);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    // A box around the first two waypoints selects them.
    let (a, b) = (
        screen(&h, area, Vec3::new(17.0, 17.0, 0.0)),
        screen(&h, area, Vec3::new(33.0, 23.0, 0.0)),
    );
    h.hover_at(a);
    press(&h, a, true, egui::Modifiers::NONE);
    for k in 1..=4 {
        h.hover_at(a + (b - a) * (k as f32 / 4.0));
    }
    press(&h, b, false, egui::Modifiers::NONE);
    h.run_steps(2);
    let mut selected = h.state().area_views[&area].selection.clone();
    selected.sort();
    assert_eq!(selected, [(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)]);

    // Alt + right drag turns them: one command, orientations only. With
    // Shift (which shows their handles) a right drag turns the view, as
    // without it.
    let before = git_list(&mut h, "WaypointList");
    let (from, to) = (a, a + egui::vec2(-80.0, 0.0));
    let right_drag = |h: &mut Harness<'_, Moonglow>, modifiers: egui::Modifiers| {
        h.event(egui::Event::ModifiersChanged(modifiers));
        h.hover_at(from);
        let right = |pressed, pos| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers,
        };
        h.event(right(true, from));
        for k in 1..=4 {
            h.hover_at(from + (to - from) * (k as f32 / 4.0));
            h.run_steps(1);
        }
        h.event(right(false, to));
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(3);
    };
    let yaw = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().yaw;
    let (undo, was) = (h.state().ws.as_ref().unwrap().can_undo().map(str::to_string), yaw(&h));
    right_drag(&mut h, egui::Modifiers::SHIFT);
    assert!((yaw(&h) - was).abs() > 0.1, "Shift + right drag turns the view");
    let now = h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    assert_eq!(now, undo, "and nothing else");
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().yaw = was;
    h.run_steps(2);
    right_drag(&mut h, egui::Modifiers::ALT);
    let after = git_list(&mut h, "WaypointList");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Rotate"));
    for i in 0..2 {
        assert_eq!(before[i].float("XPosition"), after[i].float("XPosition"));
        assert_ne!(before[i].float("XOrientation"), after[i].float("XOrientation"), "turned");
    }
    if let Some(dir) = shot_dir("ui-area-place") {
        let img = h.render().expect("render");
        img.save(dir.join("area_view.png")).unwrap();
    }
}

#[test]
fn placed_objects_open_their_properties() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("properties") else { return };
    let tag_of = |h: &mut Harness<'_, Moonglow>, i: usize| -> String {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let w = &git.root.list("WaypointList").unwrap()[i];
        String::from_utf8_lossy(w.string("Tag").unwrap()).into_owned()
    };
    // A double click on the second waypoint shows its Properties in the
    // panel (ruling Q1), whose Open in Tab opens them in a tab.
    let at = screen(&h, area, Vec3::new(30.0, 20.0, 0.02));
    h.run_steps(40);
    for _ in 0..2 {
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
    }
    h.run_steps(3);
    h.get_by_label(mg_ui::properties_panel::OPEN_IN_TAB).click();
    h.run_steps(3);
    let path = mg_edit::GffPath::root().item("WaypointList", 1);
    let tab = Tab::Instance { area, path };
    assert!(h.state().dock.find_tab(&tab).is_some(), "the Properties tab");
    // Its tag, edited there, changes that waypoint only: one command.
    let tag = tag_of(&mut h, 1);
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value(&tag).find(is_input).expect("the tag field").click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value(&tag).find(is_input).unwrap().type_text("WP_PLACED");
    h.run_steps(2);
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    assert_eq!(tag_of(&mut h, 1), "WP_PLACED");
    assert_eq!(tag_of(&mut h, 0), tag, "the other is untouched");
    // The placed waypoint has an area note.
    assert!(h.get_all_by_label("Pages").any(|rail| rail.query_by_label("Comments").is_some()));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(tag_of(&mut h, 1), tag);
}

/// The arrow `name` ("One More" or "One Less") of the field labelled
/// `label`, named with it ("X: One More"), on its row and right of it.
fn arrow_beside(h: &Harness<'_, Moonglow>, label: &str, name: &str) -> egui::Pos2 {
    let at = h.get_by_label(label).rect();
    let c = h.get_by_label(&format!("{label}: {name}")).rect().center();
    assert!((c.y - at.center().y).abs() < 12.0 && c.x > at.right(), "{label}'s {name} at {c:?}");
    c
}

/// A click at `at`, pressed and let go in one frame.
fn click_at(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(2);
}

/// Adjust Location's and Resize Area's numbers have Aurora's arrows after
/// them (a position a tenth of a meter a click, a bearing a degree, rows
/// one), and Up and Down in the field step too.
#[test]
fn adjust_location_and_resize_area_have_arrows() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("adjust-arrows") else { return };
    let at = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    h.hover_at(at);
    let right = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(right(true));
    h.event(right(false));
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    let x = h.state().adjust.as_ref().unwrap().position.x;
    let up = arrow_beside(&h, "X", "One More");
    click_at(&mut h, up);
    click_at(&mut h, up);
    let down = arrow_beside(&h, "Bearing (°)", "One Less");
    let bearing = h.state().adjust.as_ref().unwrap().bearing;
    click_at(&mut h, down);
    let a = h.state().adjust.as_ref().unwrap();
    assert!((a.position.x - (x + 0.2)).abs() < 1e-4, "{} from {x}", a.position.x);
    assert!((a.bearing - (bearing - 1.0).max(0.0)).abs() < 1e-4, "{}", a.bearing);
    assert_eq!(a.changed, [true, false, false, bearing > 0.0], "what the arrows changed");
    h.get_by_label("Cancel").click();
    h.run_steps(2);

    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label("Resize Area…").click();
    h.run_steps(6);
    let d = h.state().resize_area.as_ref().unwrap();
    let (rows, columns) = (d.rows, d.columns);
    let (up, down) =
        (arrow_beside(&h, "Rows", "One More"), arrow_beside(&h, "Columns", "One Less"));
    click_at(&mut h, up);
    click_at(&mut h, down);
    let d = h.state().resize_area.as_ref().unwrap();
    assert_eq!((d.rows, d.columns), (rows + 1, columns - 1));
}

#[test]
fn adjust_location_and_find_instance() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("adjust") else { return };
    let waypoint = |h: &mut Harness<'_, Moonglow>, i: usize| -> mg_gff::Struct {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").unwrap()[i].clone()
    };
    // Select the first waypoint; Adjust Location from its context menu.
    let at = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    h.hover_at(at);
    let right = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(right(true));
    h.event(right(false));
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    let adjust = h.state_mut().adjust.as_mut().expect("the window");
    assert_eq!(adjust.objects, [(ObjectKind::Waypoint, 0)]);
    assert!((adjust.position.x - 20.0).abs() < 1e-3);
    // X to 12.5 and turned to face west (bearing 90): only those change.
    adjust.position.x = 12.5;
    adjust.bearing = 90.0;
    adjust.changed = [true, false, false, true];
    let before = waypoint(&mut h, 0);
    h.get_by_label("OK").click();
    h.run_steps(3);
    let after = waypoint(&mut h, 0);
    assert_eq!(after.float("XPosition"), Some(12.5));
    assert_eq!(after.float("YPosition"), before.float("YPosition"));
    assert!((after.float("XOrientation").unwrap() + 1.0).abs() < 1e-5, "facing west");
    assert!(h.state().adjust.is_none());
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Adjust Location"));

    // Find Instance: waypoints by tag, then go to one.
    let tag = String::from_utf8_lossy(waypoint(&mut h, 1).string("Tag").unwrap()).into_owned();
    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label("Find Instance…").click();
    h.run_steps(2);
    type_into_hint(&mut h, "tag", &tag.to_lowercase());
    h.run_steps(2);
    h.get_by_label("Search").click();
    h.run_steps(2);
    let found = h.state().find_instance.as_ref().unwrap().results.clone();
    assert_eq!(found.len(), 2, "both waypoints share the blueprint's tag");
    assert!(found.iter().all(|f| f.kind == ObjectKind::Waypoint && f.area == area));
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    dock_high(&mut h, 320);
    settle(&mut h);
    // (M4's U28: its rows are Search Results', in the Bottom Dock, made
    // high enough for both.)
    let name = format!("Waypoint {}", found[1].tag);
    let dock = h.state().bottom_dock_rect().expect("open");
    let rows: Vec<egui::Rect> = h.get_all_by_label(&name).map(|n| n.rect()).collect();
    assert!(rows.iter().all(|r| dock.contains_rect(*r)), "{rows:?} in {dock:?}");
    let second = rows.get(1).copied().expect("the second result");
    h.hover_at(second.center());
    for _ in 0..2 {
        press(&h, second.center(), true, egui::Modifiers::NONE);
        press(&h, second.center(), false, egui::Modifiers::NONE);
    }
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 1)]);
    // A tag in the game's codepage (é, one byte in Windows-1252) is found
    // as typed: it was read as UTF-8, and matched nothing.
    let edit = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item("WaypointList", 1),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(b"Caf\xe9".to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![edit])));
    h.run_steps(2);
    let f = h.state_mut().find_instance.as_mut().unwrap();
    f.tag = "café".into();
    h.run_steps(2);
    h.get_by_label("Search").click();
    h.run_steps(2);
    let found = h.state().find_instance.as_ref().unwrap().results.clone();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].index, found[0].tag.as_str()), (1, "Café"));
}

#[test]
fn copy_cut_and_paste_objects() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("paste") else { return };
    // (Options › General › Show duplicate tags warning: off by default.)
    h.state_mut().settings.warn_duplicate_tags = true;
    let waypoints = |h: &mut Harness<'_, Moonglow>| -> Vec<(f32, f32)> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root
            .list("WaypointList")
            .unwrap()
            .iter()
            .map(|w| (w.float("XPosition").unwrap(), w.float("YPosition").unwrap()))
            .collect()
    };
    let notes = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&ResKey::new(area, ResType::GIC))
            .unwrap()
            .root
            .list("WaypointList")
            .unwrap()
            .iter()
            .map(|s| s.string("Comment").unwrap()[0] as char)
            .collect::<String>()
    };
    let edits = b"AB"
        .iter()
        .copied()
        .enumerate()
        .map(|(i, c)| mg_edit::Edit::SetField {
            key: ResKey::new(area, ResType::GIC),
            path: mg_edit::GffPath::root().item("WaypointList", i),
            label: "Comment".into(),
            value: Some(mg_gff::Value::String(vec![c])),
        })
        .collect();
    h.state_mut().ws.as_mut().unwrap().apply(mg_edit::Command::new("Notes", edits)).unwrap();
    // Both waypoints, copied.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    let over = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(over);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    assert_eq!(h.state().object_clip.as_ref().map(|c| c.objects.len()), Some(2));
    // Pasted with the first at (15, 30): the second 10 m east of it.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    // (Where that is now: the toolbar's lines wrap as its readout changes.)
    let over = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(over);
    press(&h, over, true, egui::Modifiers::NONE);
    press(&h, over, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let w = waypoints(&mut h);
    assert_eq!(notes(&mut h), "ABAB");
    assert_eq!(w.len(), 4);
    let close = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.1 && (a.1 - b.1).abs() < 0.1;
    assert!(close(w[2], (15.0, 30.0)) && close(w[3], (25.0, 30.0)), "{w:?}");
    assert_eq!(
        h.state().area_views[&area].selection,
        [(ObjectKind::Waypoint, 2), (ObjectKind::Waypoint, 3)],
        "the copies are selected"
    );
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paste"));
    // The two waypoints' one tag is on four now, but it is their
    // blueprint's own: nothing asked.
    assert!(h.state().tag_clash.is_none());
    // Cut: the copies go (into the clipboard).
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::X);
    h.run_steps(2);
    assert_eq!(waypoints(&mut h).len(), 2);
    assert_eq!(h.state().object_clip.as_ref().map(|c| c.objects.len()), Some(2));
    assert_eq!(notes(&mut h), "AB");
    let clip = h.state().object_clip.as_ref().unwrap();
    let text = mg_ui::prefabs::to_text(clip).unwrap();
    let read = mg_ui::prefabs::from_text(h.state().game.as_ref().unwrap(), &text).unwrap();
    assert_eq!(read.comments, clip.comments);
}

/// An edit of some of an area's objects reads only those again, not the
/// whole area (which took 4 to 15 ms at every edit in an area of a
/// thousand objects: noticed in busy areas, the owner's report), and the
/// view is then as reading it whole gives it: a move, a tag, undo and
/// redo of them, an edit of another resource (nothing read); an object
/// put in or taken out, and the area's own properties, read it whole.
#[test]
fn an_edit_of_some_objects_reads_only_those_again() {
    use mg_edit::{Command, Edit, GffPath};
    let Some((mut h, area)) = area_harness("read-only-those") else { return };
    h.run_steps(3);
    let git = ResKey::new(area, ResType::GIT);
    let are = ResKey::new(area, ResType::ARE);
    let reads = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].whole_reads;
    // The view's objects against the area read whole from the module now.
    let as_whole = |h: &mut Harness<'_, Moonglow>| {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let ws = app.ws.as_mut().unwrap();
        let are = ws.doc(&are).unwrap().clone();
        let git = ws.doc(&git).unwrap().clone();
        let set = are.root.resref("Tileset").and_then(|r| mg_area::tileset(&game, r).ok());
        let whole = mg_area::AreaModel::read(&game, &are.root, &git.root, set.as_ref());
        let view = &h.state().area_views[&area];
        assert!(view.model.as_ref().unwrap().objects == whole.objects, "as read whole");
    };
    let apply = |h: &mut Harness<'_, Moonglow>, label: &str, edits: Vec<Edit>| {
        h.state_mut().actions.push(mg_ui::Action::Apply(Command::new(label, edits)));
        h.run_steps(2);
    };
    let field = |i: usize, label: &str, value: mg_gff::Value| Edit::SetField {
        key: git,
        path: GffPath::root().item("WaypointList", i),
        label: label.into(),
        value: Some(value),
    };
    let before = reads(&h);
    apply(&mut h, "Move", vec![field(1, "XPosition", mg_gff::Value::Float(33.0))]);
    apply(&mut h, "Tag", vec![field(0, "Tag", mg_gff::Value::String(b"MG_ONE".to_vec()))]);
    as_whole(&mut h);
    let o = h.state().area_views[&area]
        .model
        .as_ref()
        .unwrap()
        .object(mg_area::ObjectKind::Waypoint, 1)
        .unwrap()
        .position;
    assert!((o.x - 33.0).abs() < 1e-4, "{o}");
    for action in [mg_ui::Action::Undo, mg_ui::Action::Undo, mg_ui::Action::Redo] {
        h.state_mut().actions.push(action);
        h.run_steps(2);
        as_whole(&mut h);
    }
    // Another resource edited: nothing of the area read.
    let script = ResKey::parse("mg_other", ResType::NSS).unwrap();
    apply(
        &mut h,
        "Script",
        vec![Edit::SetResource { key: script, data: Some(b"void main() {}\n".to_vec()) }],
    );
    assert_eq!(reads(&h), before, "none of these read the area whole");
    // A waypoint put in, and the area's own name: read whole.
    let copy = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("WaypointList").unwrap()[0].clone()
    };
    apply(
        &mut h,
        "Add",
        vec![Edit::InsertItem {
            key: git,
            path: GffPath::root(),
            list: "WaypointList".into(),
            index: 2,
            item: copy,
        }],
    );
    assert_eq!(reads(&h), before + 1, "an object put in");
    as_whole(&mut h);
    apply(
        &mut h,
        "Name",
        vec![Edit::SetField {
            key: are,
            path: GffPath::root(),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"MG_AREA".to_vec())),
        }],
    );
    assert_eq!(reads(&h), before + 2, "the area's own");
    as_whole(&mut h);
}

/// An area without a GIT is not read whole again at a change of another
/// resource made outside the edit history (a compiled script), which the
/// view compares the GIT for: the stand-in it was read with and the one
/// compared were told apart by their roots' ids alone (review C's C-12).
#[test]
fn an_area_without_a_git_is_not_read_whole_at_another_edit() {
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        m.remove(&ResKey::new(area, ResType::GIT));
    };
    let Some((mut h, area)) = area_harness_with("no-git", "ttr01", None, 4, None, &prepare) else {
        return;
    };
    h.run_steps(3);
    let reads = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].whole_reads;
    let before = reads(&h);
    let script = ResKey::parse("mg_other", ResType::NCS).unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.derive(|m| m.set(script, b"NCS V1.0".to_vec())).unwrap();
    h.run_steps(2);
    assert!(before > 0, "read once first");
    assert_eq!(reads(&h), before, "not read whole");
}

/// A paste shows its ghost as soon as Ctrl+V is pressed, the pointer
/// still (it was drawn only once the pointer moved), and Q and E turn it
/// before it is put down, about where it goes, as they turn a blueprint
/// being placed; the selection is not turned (the owner's report).
#[test]
fn a_paste_shows_its_ghost_at_once_and_turns_with_q_and_e() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("paste-turn") else { return };
    let waypoints = |h: &mut Harness<'_, Moonglow>| -> Vec<(glam::Vec2, f32)> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let list = git.root.list("WaypointList").unwrap();
        list.iter()
            .map(|w| {
                let f = |l: &str| w.float(l).unwrap();
                (
                    glam::Vec2::new(f("XPosition"), f("YPosition")),
                    f("YOrientation").atan2(f("XOrientation")),
                )
            })
            .collect()
    };
    let both = vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    h.state_mut().area_views.get_mut(&area).unwrap().selection = both.clone();
    let over = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(over);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    let was = waypoints(&mut h);
    // Ctrl+V, the pointer not moving: its ghosts, at once.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run();
    assert!(h.state().area_views[&area].pasting);
    assert_eq!(h.state().area_views[&area].pasted_shown, 2, "the ghosts, the pointer still");
    // Q twice: 30° to the left, the copies as one about where they go.
    for _ in 0..2 {
        h.key_press(egui::Key::Q);
        h.run_steps(2);
    }
    assert!(!h.state().area_views[&area].key_turning(), "the selection isn't turned");
    assert_eq!(waypoints(&mut h), was);
    let over = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(over);
    press(&h, over, true, egui::Modifiers::NONE);
    press(&h, over, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let w = waypoints(&mut h);
    assert_eq!(w.len(), 4);
    let turn = 30f32.to_radians();
    let offset = was[1].0 - was[0].0;
    let second = glam::Vec2::new(15.0, 30.0) + glam::Vec2::from_angle(turn).rotate(offset);
    assert!((w[2].0 - glam::Vec2::new(15.0, 30.0)).length() < 0.1, "{w:?}");
    assert!((w[3].0 - second).length() < 0.1, "{w:?} {second}");
    for (copy, original) in w[2..].iter().zip(&was) {
        let d = (copy.1 - original.1 - turn).rem_euclid(std::f32::consts::TAU);
        assert!(d < 1e-3 || d > std::f32::consts::TAU - 1e-3, "{copy:?} {original:?}");
    }
    // The next paste starts unturned.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].paste_turn, 0.0);
}

/// The classic clipboard keys in the area view: Ctrl+Insert copies the
/// objects selected, Shift+Insert pastes them, and Shift+Delete cuts them
/// (into the clipboard: Delete alone deletes, and Shift with it must not).
#[test]
fn insert_and_delete_keys_copy_cut_and_paste_objects() {
    use egui::{Key, Modifiers};
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("paste-cua") else { return };
    let waypoints = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").unwrap().len()
    };
    let clip = |h: &Harness<'_, Moonglow>| h.state().object_clip.as_ref().map(|c| c.objects.len());
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    let over = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(over);
    h.run_steps(1);
    press_now(&mut h, Modifiers::COMMAND, Key::Insert);
    assert_eq!(clip(&h), Some(2), "copied");
    // Shift+Insert asks the backend for the clipboard; its paste (the
    // text Moonglow put there) pastes the objects.
    let (_, asked) = press_now(&mut h, Modifiers::SHIFT, Key::Insert);
    assert!(asked);
    h.event(egui::Event::Paste("Moonglow Toolset: 2 objects".into()));
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    let over = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(over);
    press(&h, over, true, egui::Modifiers::NONE);
    press(&h, over, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(waypoints(&mut h), 4);
    // Shift+Delete: the copies cut, into the clipboard (emptied first, to
    // tell a cut from a delete).
    h.state_mut().object_clip = None;
    press_now(&mut h, Modifiers::SHIFT, Key::Delete);
    h.run_steps(2);
    assert_eq!(waypoints(&mut h), 2);
    assert_eq!(clip(&h), Some(2), "cut, not deleted");
}

#[test]
fn context_menu_sets_states_mutes_and_adds_spawn_points() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("menu") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    // A chest, a sound and an encounter, placed.
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let square = [[-2.0, -2.0, 0.0], [2.0, -2.0, 0.0], [2.0, 2.0, 0.0], [-2.0, 2.0, 0.0]];
        let mut edits = Vec::new();
        for (name, t, x, outline) in [
            ("plc_chest1", ResType::UTP, 12.0, &[][..]),
            ("animalcriesday", ResType::UTS, 28.0, &[][..]),
            ("nw_verminbeet", ResType::UTE, 20.0, &square[..]),
        ] {
            let at = Placement { position: [x, 30.0, 0.0], rotation: 0.0 };
            let item = instance(&placing, t, &read(name, t), at, outline).unwrap();
            let (list, _) = mg_module::instances::git_list(t).unwrap();
            edits.push(mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: list.into(),
                index: 0,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let first = |h: &mut Harness<'_, Moonglow>, list: &str| -> mg_gff::Struct {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list(list).unwrap()[0].clone()
    };
    let right_click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    // The chest: Initial State › Opened.
    right_click(&mut h, Vec3::new(12.0, 30.0, 0.3));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Placeable, 0)]);
    h.get_by_label_contains("Initial State").hover();
    h.run_steps(3);
    h.get_by_label("Opened").click();
    h.run_steps(3);
    assert_eq!(first(&mut h, "Placeable List").integer("AnimationState"), Some(1));
    // Inventory opens its Properties at the inventory page.
    right_click(&mut h, Vec3::new(12.0, 30.0, 0.3));
    h.get_by_label("Inventory").click();
    h.run_steps(3);
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    assert!(h.state().dock.find_tab(&Tab::Instance { area, path: path.clone() }).is_some());
    assert_eq!(h.state().blueprint_pages.get(&(git_key, path)), Some(&"Inventory"));
    close_windows(&mut h);
    h.run_steps(3);
    // The sound: Mute.
    right_click(&mut h, Vec3::new(28.0, 30.0, 1.9));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Sound, 0)]);
    h.get_by_label("Mute").click();
    h.run_steps(3);
    assert_eq!(first(&mut h, "SoundList").integer("Active"), Some(0));
    // The encounter: a spawn point where the menu was opened.
    right_click(&mut h, Vec3::new(21.0, 31.0, 0.0));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Encounter, 0)]);
    h.get_by_label("Add Spawn Point").click();
    h.run_steps(3);
    let spawns = first(&mut h, "Encounter List").list("SpawnPointList").unwrap().to_vec();
    assert_eq!(spawns.len(), 1);
    assert_eq!(spawns[0].id, 2);
    assert!((spawns[0].float("X").unwrap() - 21.0).abs() < 0.1);
    assert!((spawns[0].float("Y").unwrap() - 31.0).abs() < 0.1);
    if let Some(dir) = shot_dir("ui-area-menu") {
        let img = h.render().expect("render");
        img.save(dir.join("area_view.png")).unwrap();
    }
}

#[test]
fn several_objects_edited_together() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("multi") else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    let at = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    apart(&h, "Properties").click();
    h.run_steps(3);
    let paths = vec![
        mg_edit::GffPath::root().item("WaypointList", 0),
        mg_edit::GffPath::root().item("WaypointList", 1),
    ];
    assert!(h.state().dock.find_tab(&Tab::instances(area, paths)).is_some());
    h.get_by_label_contains("what you change is set on each");
    h.get_by_label("Advanced").click();
    h.run_steps(2);
    h.get_by_label("Waypoint contains a map note").click();
    h.run_steps(3);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap().root.clone();
    let notes: Vec<_> =
        git.list("WaypointList").unwrap().iter().map(|w| w.integer("HasMapNote")).collect();
    assert_eq!(notes, [Some(1), Some(1)], "both");
    assert_eq!(ws.can_undo(), Some("Waypoint contains a map note"));
}

#[test]
fn walkmesh_overlay_and_area_statistics() {
    let Some((mut h, area)) = area_harness("stats") else { return };
    area_click(&mut h, "Ground Walkmesh");
    h.run_steps(3);
    assert!(h.state().area_views[&area].walkmesh);
    // (Drawn whatever the Overlays switch: Walkmesh is a button of its
    // own, BR91. A view of another size builds it again.)
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    assert!(h.state().area_views[&area].hide_overlays);
    let built = h.state().area_views[&area].overlay_builds[0];
    let size = h.ctx.content_rect().size();
    h.set_size(size + egui::vec2(40.0, 0.0));
    settle(&mut h);
    assert!(h.state().area_views[&area].overlay_builds[0] > built, "the walkmesh drawn");
    h.set_size(size);
    settle(&mut h);
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    h.get_by_label("Build").click();
    h.run_steps(2);
    h.get_by_label("Area Statistics").click();
    h.run_steps(3);
    dock_high(&mut h, 320);
    settle(&mut h);
    // (M4's U28: a Bottom Dock tab, Resources Used, its rows in it.)
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::ResourcesUsed));
    in_dock(&h, "Triangles");
    assert_eq!(in_dock(&h, "Tiles").value().as_deref(), Some("16 (4 by 4)"));
    in_dock(&h, "Close Report").click();
    h.run_steps(2);
    assert!(h.state().area_stats.is_none());
    assert_ne!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::ResourcesUsed));
    if std::env::var_os("MOONGLOW_SCREENS").is_some() {
        let image = h.render().expect("render");
        let out = mg_testkit::output_dir("screens");
        image.save(out.join("walkmesh.png")).unwrap();
    }
}

/// What a paste warns of by default (`paste_warning = "custom"`): a tag a
/// builder set (a door renamed), not a blueprint's own (a barrel as
/// placed from the palette), and never a static placeable's; with
/// `"any"`, the barrel too, the static one still not.
#[test]
fn a_paste_warns_of_builders_tags_not_scenery() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("paste-custom") else { return };
    // (Options › General › Show duplicate tags warning: off by default.)
    h.state_mut().settings.warn_duplicate_tags = true;
    let git = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = |x: f32| Placement { position: [x, 15.0, 0.0], rotation: 0.0 };
        let barrel =
            instance(&placing, ResType::UTP, &read("plc_barrel", ResType::UTP), at(10.0), &[]);
        let mut rock = barrel.clone().unwrap();
        rock.set("Static", mg_gff::Value::Byte(1));
        rock.set("XPosition", mg_gff::Value::Float(20.0));
        rock.set("Tag", mg_gff::Value::String(b"MG_BIG_ROCK".to_vec()));
        let mut door =
            instance(&placing, ResType::UTD, &read("nw_door_normal", ResType::UTD), at(30.0), &[])
                .unwrap();
        door.set("Tag", mg_gff::Value::String(b"KREZK_RENTAL_DOOR".to_vec()));
        let insert = |list: &str, index, item| mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: list.into(),
            index,
            item,
        };
        let edits = vec![
            insert("Placeable List", 0, barrel.unwrap()),
            insert("Placeable List", 1, rock),
            insert("Door List", 0, door),
        ];
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let paste = |h: &mut Harness<'_, Moonglow>, picked: (ObjectKind, usize), at: Vec3| {
        h.state_mut().tag_clash = None;
        h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![picked];
        let over = screen(h, area, at);
        h.hover_at(over);
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
        h.run_steps(2);
        let over = screen(h, area, at);
        h.hover_at(over);
        press(h, over, true, egui::Modifiers::NONE);
        press(h, over, false, egui::Modifiers::NONE);
        settle(h);
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paste"));
        h.state().tag_clash.clone()
    };
    let barrel = (ObjectKind::Placeable, 0);
    let rock = (ObjectKind::Placeable, 1);
    let door = (ObjectKind::Door, 0);
    assert!(paste(&mut h, barrel, Vec3::new(12.0, 30.0, 0.0)).is_none(), "the blueprint's tag");
    assert!(paste(&mut h, rock, Vec3::new(16.0, 30.0, 0.0)).is_none(), "a static placeable");
    let clash = paste(&mut h, door, Vec3::new(20.0, 30.0, 0.0)).expect("a renamed door");
    assert_eq!(clash.clashes[0].sentence(), "KREZK_RENTAL_DOOR is now on two objects");
    // "any": the barrel's too; the static rock's never.
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.paste_warning =
        Some(mg_module::project_file::PasteWarning::Any);
    let clash = paste(&mut h, barrel, Vec3::new(24.0, 30.0, 0.0)).expect("any tag");
    assert!(clash.clashes[0].sentence().ends_with("is now on three objects"), "{clash:?}");
    assert!(paste(&mut h, rock, Vec3::new(28.0, 30.0, 0.0)).is_none(), "a static placeable");
}

/// Every kind is weighed alike (Troubletcat's report, October 2026: the
/// window came up for waypoints and triggers, not for creatures): a
/// creature, a waypoint, a trigger and a store pasted with their
/// blueprint's tag ask nothing, each with a tag set by hand asks (a
/// store's blueprint found by its `ResRef`). With Options › General ›
/// Show duplicate tags warning off (the default), nothing asks unless the
/// project's moonglow.toml says to; the window's Don't warn again turns
/// the option off.
#[test]
fn a_paste_weighs_every_kind_alike_and_the_option_silences_it() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("paste-kinds") else { return };
    assert!(!h.state().settings.warn_duplicate_tags, "off by default");
    h.state_mut().settings.warn_duplicate_tags = true;
    let git = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = |x: f32| Placement { position: [x, 15.0, 0.0], rotation: 0.0 };
        let square = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 3.0, 0.0], [0.0, 3.0, 0.0]];
        // Two of each: the blueprint's tag, and one set by hand.
        let two = |name: &str, t: ResType, x: f32, outline: &[[f32; 3]], tag: &[u8]| {
            let bp = read(name, t);
            let first = instance(&placing, t, &bp, at(x), outline).unwrap();
            let mut second = instance(&placing, t, &bp, at(x + 4.0), outline).unwrap();
            second.set("Tag", mg_gff::Value::String(tag.to_vec()));
            [first, second]
        };
        let creatures = two("nw_bandit001", ResType::UTC, 6.0, &[], b"MG_BANDIT_BOSS");
        let triggers = two("newgeneric", ResType::UTT, 14.0, &square, b"MG_AMBUSH");
        let stores = two("nw_storethief001", ResType::UTM, 24.0, &[], b"MG_FENCE");
        let mut edits = Vec::new();
        for (list, items) in
            [("Creature List", creatures), ("TriggerList", triggers), ("StoreList", stores)]
        {
            for (index, item) in items.into_iter().enumerate() {
                edits.push(mg_edit::Edit::InsertItem {
                    key: git,
                    path: mg_edit::GffPath::root(),
                    list: list.into(),
                    index,
                    item,
                });
            }
        }
        // (The harness's two waypoints have their blueprint's tag; the
        // second one a spawn system's.)
        edits.push(mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item("WaypointList", 1),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"sca_kt_elite_war".to_vec())),
        });
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let paste = |h: &mut Harness<'_, Moonglow>, picked: (ObjectKind, usize), at: Vec3| {
        h.state_mut().tag_clash = None;
        h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![picked];
        let over = screen(h, area, at);
        h.hover_at(over);
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
        h.run_steps(2);
        let over = screen(h, area, at);
        h.hover_at(over);
        press(h, over, true, egui::Modifiers::NONE);
        press(h, over, false, egui::Modifiers::NONE);
        settle(h);
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paste"), "{picked:?}");
        h.state().tag_clash.clone()
    };
    let kinds =
        [ObjectKind::Creature, ObjectKind::Waypoint, ObjectKind::Trigger, ObjectKind::Store];
    for (i, kind) in kinds.into_iter().enumerate() {
        let at = Vec3::new(6.0 + 8.0 * i as f32, 26.0, 0.0);
        assert_eq!(paste(&mut h, (kind, 0), at), None, "{kind:?} with its blueprint's tag");
    }
    let set = ["MG_BANDIT_BOSS", "sca_kt_elite_war", "MG_AMBUSH", "MG_FENCE"];
    for (i, (kind, tag)) in kinds.into_iter().zip(set).enumerate() {
        let at = Vec3::new(6.0 + 8.0 * i as f32, 34.0, 0.0);
        let clash = paste(&mut h, (kind, 1), at).unwrap_or_else(|| panic!("{kind:?}: {tag}"));
        let said: Vec<String> = clash.clashes.iter().map(|c| c.sentence()).collect();
        assert_eq!(said, [format!("{tag} is now on two objects")], "{kind:?}");
        assert!(clash.from_option);
    }
    // The option off: a tag set by hand asks nothing.
    h.state_mut().settings.warn_duplicate_tags = false;
    let creature = (ObjectKind::Creature, 1);
    assert_eq!(paste(&mut h, creature, Vec3::new(6.0, 30.0, 0.0)), None, "the option off");
    // On, the window's Don't warn again turns it off, and says where it is.
    h.state_mut().settings.warn_duplicate_tags = true;
    let waypoint = (ObjectKind::Waypoint, 1);
    assert!(paste(&mut h, waypoint, Vec3::new(14.0, 30.0, 0.0)).is_some());
    h.get_by_label("Don't warn again").click();
    h.run_steps(2);
    assert!(!h.state().settings.warn_duplicate_tags);
    let said =
        |h: &Harness<'_, Moonglow>, s: &str| h.state().log.entries.iter().any(|e| e.1.contains(s));
    assert!(said(&h, "Options › General › Show duplicate tags warning turns it back on"));
    h.get_by_label("Keep Tags").click();
    h.run_steps(2);
    assert!(h.state().tag_clash.is_none());
    assert_eq!(paste(&mut h, waypoint, Vec3::new(22.0, 30.0, 0.0)), None, "not again");
    // The project's moonglow.toml asking for it wins over the option, and
    // the window offers no Don't warn again then.
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.paste_warning =
        Some(mg_module::project_file::PasteWarning::Custom);
    let store = (ObjectKind::Store, 1);
    let clash = paste(&mut h, store, Vec3::new(30.0, 30.0, 0.0)).expect("the project's rule");
    assert!(!clash.from_option);
    assert!(h.query_by_label("Don't warn again").is_none());
    assert!(
        h.query_by_label("The project's moonglow.toml asks for this warning ([tags]).").is_some()
    );
}

/// A paste that puts a tag on a second object says so and offers Retag:
/// the copy's tag with a number, unique in the module, one step to undo.
/// The project file can say to warn of none.
#[test]
fn a_paste_that_doubles_a_tag_offers_retag() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("paste-retag") else { return };
    // (Options › General › Show duplicate tags warning: off by default.)
    h.state_mut().settings.warn_duplicate_tags = true;
    let git = ResKey::new(area, ResType::GIT);
    let tags = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let g = ws.doc(&git).unwrap();
        let list = g.root.list("WaypointList").unwrap();
        list.iter()
            .map(|w| String::from_utf8_lossy(w.string("Tag").unwrap()).into_owned())
            .collect()
    };
    // The second waypoint's tag its own.
    let edit = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("WaypointList", 1),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(b"TDOD_START_KREZK".to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![edit])));
    h.run_steps(2);
    let paste = |h: &mut Harness<'_, Moonglow>, at: Vec3| {
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            vec![(ObjectKind::Waypoint, 1)];
        let over = screen(h, area, at);
        h.hover_at(over);
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
        h.run_steps(2);
        let over = screen(h, area, at);
        h.hover_at(over);
        press(h, over, true, egui::Modifiers::NONE);
        press(h, over, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    paste(&mut h, Vec3::new(15.0, 30.0, 0.0));
    let clash = h.state().tag_clash.clone().expect("the Duplicate Tags window");
    assert_eq!(clash.clashes[0].sentence(), "TDOD_START_KREZK is now on two objects");
    // (In the window, and in the log.)
    assert!(h.query_by_label("• TDOD_START_KREZK is now on two objects").is_some());
    h.get_by_label("Retag").click();
    h.run_steps(2);
    assert!(h.state().tag_clash.is_none());
    let t = tags(&mut h);
    assert_eq!(&t[1..], ["TDOD_START_KREZK", "TDOD_START_KREZK_2"]);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Retag"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(&tags(&mut h)[1..], ["TDOD_START_KREZK", "TDOD_START_KREZK"], "one undo");
    // The project's rules: warn of the unique ones only, and none here.
    {
        let rules = &mut h.state_mut().ws.as_mut().unwrap().module.project_file.tags;
        rules.paste_warning = Some(mg_module::project_file::PasteWarning::Unique);
        rules.unique = mg_module::project_file::Patterns::new(&["TDOD_START_*"]).unwrap();
    }
    h.state_mut().tag_clash = None;
    paste(&mut h, Vec3::new(25.0, 35.0, 0.0));
    let clash = h.state().tag_clash.clone().expect("a unique tag");
    assert_eq!(
        clash.clashes[0].sentence(),
        "TDOD_START_KREZK is now on three objects (the project wants TDOD_START_* unique)"
    );
    h.state_mut().tag_clash = None;
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.paste_warning =
        Some(mg_module::project_file::PasteWarning::Off);
    paste(&mut h, Vec3::new(25.0, 25.0, 0.0));
    assert!(h.state().tag_clash.is_none(), "the project wants no warning");
    assert_eq!(tags(&mut h).len(), 5);
}

/// A tag given otherwise than by a paste is weighed as a paste's is
/// (`tag_clash::made_by`, as each command is applied): typed in
/// Properties (the `SetField` its Tag field makes once the keyboard leaves
/// it), an object placed from the palette (its blueprint's tag: only
/// where the project warns of any tag), Create Set's waypoints (named
/// apart from the other waypoints, not from the area's other objects).
/// An Undo asks nothing, nor a tag set to what it was.
#[test]
fn tags_typed_placed_or_named_by_create_set_are_weighed_as_a_paste_s() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("tags-given") else { return };
    h.state_mut().settings.warn_duplicate_tags = true;
    let git = ResKey::new(area, ResType::GIT);
    let set_tag = |h: &mut Harness<'_, Moonglow>, list: &str, index: usize, tag: &str| {
        h.state_mut().tag_clash = None;
        let edit = mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item(list, index),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(tag.as_bytes().to_vec())),
        };
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![edit])));
        // (The third for the window it opens, laid out unseen at first.)
        h.run_steps(3);
        h.state().tag_clash.clone()
    };
    // Typed: the second waypoint given the first's tag, once the first has
    // one of its own.
    assert_eq!(set_tag(&mut h, "WaypointList", 0, "KZ_GATE"), None, "the only one");
    let clash = set_tag(&mut h, "WaypointList", 1, "KZ_GATE").expect("typed twice");
    assert_eq!(clash.clashes[0].sentence(), "KZ_GATE is now on two objects");
    assert_eq!(clash.what, "“Tag”");
    assert!(h.query_by_label("“Tag” put tags on more than one object of the module:").is_some());
    h.get_by_label("Keep Tags").click();
    h.run_steps(2);
    assert_eq!(set_tag(&mut h, "WaypointList", 1, "KZ_GATE"), None, "the tag it had");
    // An Undo asks nothing.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(h.state().tag_clash.is_none());
    // Placed from the palette: its blueprint's tag asks nothing by the
    // builder's option; where the project warns of any tag, the second.
    let place = |h: &mut Harness<'_, Moonglow>, at: Vec3| {
        h.state_mut().tag_clash = None;
        h.state_mut().palette.selected = ResKey::parse("plc_barrel", ResType::UTP);
        let over = screen(h, area, at);
        h.hover_at(over);
        h.run_steps(2);
        press(h, over, true, egui::Modifiers::NONE);
        press(h, over, false, egui::Modifiers::NONE);
        h.run_steps(3);
        h.state_mut().palette.selected = None;
        h.run_steps(1);
        h.state().tag_clash.clone()
    };
    assert_eq!(place(&mut h, Vec3::new(10.0, 30.0, 0.0)), None);
    assert_eq!(place(&mut h, Vec3::new(14.0, 30.0, 0.0)), None, "the blueprint's tag");
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.paste_warning =
        Some(mg_module::project_file::PasteWarning::Any);
    let clash = place(&mut h, Vec3::new(18.0, 30.0, 0.0)).expect("any tag twice");
    assert!(clash.clashes[0].sentence().ends_with("is now on three objects"), "{clash:?}");
    assert!(clash.what.starts_with("“Place"), "{}", clash.what);
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.paste_warning = None;
    // Create Set names its waypoints apart from the other waypoints: a
    // barrel tagged Patrol_01 is another object with the first's tag.
    assert_eq!(set_tag(&mut h, "Placeable List", 0, "Patrol_01"), None);
    h.state_mut().tag_clash = None;
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    let over = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(over);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: over,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Create Set…").click();
    h.run_steps(2);
    type_into_hint(&mut h, "set name", "Patrol");
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    let clash = h.state().tag_clash.clone().expect("Create Set's first waypoint");
    let said: Vec<String> = clash.clashes.iter().map(|c| c.sentence()).collect();
    assert_eq!(said, ["Patrol_01 is now on two objects"]);
    // Retag gives the waypoint, not the barrel, a tag of its own.
    h.get_by_label("Retag").click();
    h.run_steps(2);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let g = ws.doc(&git).unwrap();
    let tag = |list: &str, i: usize| g.root.list(list).unwrap()[i].string("Tag").unwrap().to_vec();
    assert_eq!(tag("Placeable List", 0), b"Patrol_01");
    assert_eq!(tag("WaypointList", 0), b"Patrol_03", "Patrol_02 is the second's");
}

#[test]
fn the_area_view_plays_the_area_s_sounds() {
    use mg_ui::audio::{Channel, Silence};
    let Some((mut h, area)) = area_harness("sounds") else { return };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    // The first rows of ambientsound.2da and ambientmusic.2da with a sound.
    let first = |table: &str| -> (i32, ResRef) {
        let t = h.state().game.as_deref().unwrap().table(table).unwrap();
        (0..t.len())
            .find_map(|r| {
                let name = ResRef::from_str(t.get(r, "Resource")?).ok()?;
                (!name.is_empty()).then_some((r as i32, name))
            })
            .unwrap()
    };
    let (sound_row, sound) = first("ambientsound");
    let (music_row, music) = first("ambientmusic");
    // A bell 8 m east of where the view looks, full volume within 5 m,
    // nothing past 18 m; the area's ambient sound and music by day.
    let target = h.state().area_views[&area].orbit.as_ref().unwrap().target;
    let key = ResKey::new(area, ResType::GIT);
    let mut git = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    let mut bell = mg_gff::Struct::new(6);
    let mut entry = mg_gff::Struct::new(0);
    entry.set("Sound", mg_gff::Value::resref(ResRef::from_str("as_cv_bell1").unwrap()));
    bell.set("Sounds", mg_gff::Value::List(vec![entry]));
    for (label, v) in [("XPosition", target.x + 8.0), ("YPosition", target.y), ("ZPosition", 0.0)] {
        bell.set(label, mg_gff::Value::Float(v));
    }
    bell.set("MinDistance", mg_gff::Value::Float(5.0));
    bell.set("MaxDistance", mg_gff::Value::Float(18.0));
    for (label, v) in [("Active", 1), ("Positional", 1), ("Continuous", 1), ("Volume", 127)] {
        bell.set(label, mg_gff::Value::Byte(v));
    }
    git.root.set("SoundList", mg_gff::Value::List(vec![bell]));
    let props = git.root.child_mut("AreaProperties").unwrap();
    props.set("AmbientSndDay", mg_gff::Value::Int(sound_row));
    props.set("AmbientSndDayVol", mg_gff::Value::Byte(64));
    props.set("MusicDay", mg_gff::Value::Int(music_row));
    let edit = mg_edit::Edit::SetResource { key, data: git.to_bytes().ok() };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("sounds", vec![edit])));
    h.state_mut().area_views.get_mut(&area).unwrap().night = false;
    // (An area's sounds come up over its first three seconds.)
    h.run_steps(240);
    // Aurora's defaults: the placed sound only, at 1 − (8 − 5) / 13.
    let playing = |c: Channel| speaker.borrow().channels.get(&c).cloned();
    let (name, gain, looped) = playing(Channel::Placed(0)).expect("the bell");
    assert_eq!(name.to_string(), "as_cv_bell1");
    assert!((gain - 10.0 / 13.0).abs() < 1e-3, "{gain}");
    assert!(!looped);
    assert!(playing(Channel::Ambient).is_none() && playing(Channel::Music).is_none());
    // Ambient sound and music on: looped, at the area's and Aurora's volumes.
    h.state_mut().settings.ambient_sound = true;
    h.state_mut().settings.ambient_music = true;
    h.run_steps(2);
    let (a, a_volume, a_looped) = playing(Channel::Ambient).expect("the ambient sound");
    assert_eq!((a, a_looped), (sound, true));
    assert!((a_volume - 64.0 / 127.0).abs() < 1e-4);
    let (m, m_volume, _) = playing(Channel::Music).expect("the music");
    assert_eq!(m, music);
    assert!((m_volume - 92.0 / 127.0).abs() < 1e-4);
    // Placed sounds off; then the view closes and everything stops.
    h.state_mut().settings.no_placed_sounds = true;
    h.run_steps(2);
    assert!(playing(Channel::Placed(0)).is_none());
    let tab = h.state().dock.find_tab(&Tab::Area(area)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    h.run_steps(2);
    assert!(speaker.borrow().channels.is_empty(), "{:?}", speaker.borrow().channels);
}

#[test]
fn blueprints_drag_from_the_module_tree_into_the_area() {
    let Some((mut h, area)) = area_harness("drag-tree") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    // A waypoint blueprint of the module's own (the game's Tavern's copy).
    let key = ResKey::parse("mg_tree_wp", ResType::UTW).unwrap();
    let tavern = ResKey::parse("nw_wp_tavern", ResType::UTW).unwrap();
    let data = h.state().game.as_deref().unwrap().resman.get(&tavern).unwrap().into_owned();
    h.state_mut().ws.as_mut().unwrap().module.set(key, data);
    h.run_steps(2);
    let count = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").map_or(0, <[mg_gff::Struct]>::len)
    };
    let before = count(&mut h);
    h.get_by_label_contains("Waypoints (").click();
    h.run_steps(2);
    let from = h.get_by_label("mg_tree_wp.utw").rect().center();
    let to = screen(&h, area, glam::Vec3::new(25.0, 25.0, 0.0));
    let modifiers = egui::Modifiers::NONE;
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(1);
    press(&h, from, true, modifiers);
    h.run_steps(1);
    for t in [0.1, 0.4, 0.7, 1.0] {
        h.event(egui::Event::PointerMoved(from + (to - from) * t));
        h.run_steps(1);
    }
    // Before it is let go, its ghost shows where it would go; Shift + Q
    // turns it a quarter anticlockwise.
    let ghost = h.state().area_views[&area].ghost_shown.clone().expect("a ghost");
    assert_eq!(ghost.kind, mg_area::ObjectKind::Waypoint);
    let at = ghost.position;
    assert!((at.x - 25.0).abs() < 0.5 && (at.y - 25.0).abs() < 0.5, "the ghost is at {at}");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Q);
    h.run_steps(1);
    let turned = h.state().area_views[&area].ghost_shown.as_ref().unwrap().rotation;
    assert!((turned - ghost.rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    press(&h, to, false, modifiers);
    h.run_steps(3);
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let placed = model
        .objects
        .iter()
        .find(|o| o.kind == mg_area::ObjectKind::Waypoint && o.index == before)
        .expect("the waypoint is placed");
    let d = (placed.rotation - turned).rem_euclid(std::f32::consts::TAU);
    assert!(d < 1e-3 || d > std::f32::consts::TAU - 1e-3, "placed at {}", placed.rotation);
    assert_eq!(count(&mut h), before + 1, "{:?}", h.state().log.entries);
    let (x, y, _) = waypoint(&mut h, area, before).unwrap();
    assert!((x - 25.0).abs() < 0.5 && (y - 25.0).abs() < 0.5, "dropped at {x}, {y}");
    // Placed: no ghost.
    assert!(h.state().area_views[&area].ghost_shown.is_none());
}

#[test]
fn a_placeable_dragged_over_the_area_shows_its_model_where_it_would_go() {
    let Some((mut h, area)) = area_harness("drag-ghost") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    let key = ResKey::parse("mg_ghost_chest", ResType::UTP).unwrap();
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let data = h.state().game.as_deref().unwrap().resman.get(&chest).unwrap().into_owned();
    h.state_mut().ws.as_mut().unwrap().module.set(key, data);
    h.run_steps(2);
    h.get_by_label_contains("Placeables (").click();
    h.run_steps(2);
    let from = h.get_by_label("mg_ghost_chest.utp").rect().center();
    let to = screen(&h, area, glam::Vec3::new(20.0, 22.0, 0.0));
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(1);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for t in [0.1, 0.5, 1.0] {
        h.event(egui::Event::PointerMoved(from + (to - from) * t));
        h.run_steps(1);
    }
    let ghost = h.state().area_views[&area].ghost_shown.clone().expect("a ghost");
    assert!(ghost.preview.is_some(), "the chest has a model to show");
    assert!((ghost.position.x - 20.0).abs() < 0.5 && (ghost.position.y - 22.0).abs() < 0.5);
    assert!(ghost.rotation.abs() < 1e-4);
    // E twice turns it clockwise by 15° each (the selection stays as it is).
    h.key_press(egui::Key::E);
    h.run_steps(1);
    h.key_press(egui::Key::E);
    h.run_steps(1);
    let turned = h.state().area_views[&area].ghost_shown.as_ref().unwrap().rotation;
    assert!((turned + 30f32.to_radians()).abs() < 1e-4, "turned to {}", turned.to_degrees());
    // Moved off the view (onto the module tree), it goes.
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(2);
    assert!(h.state().area_views[&area].ghost_shown.is_none());
    // Back over the view and let go: placed as the ghost was turned.
    h.event(egui::Event::PointerMoved(to));
    h.run_steps(2);
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    // (The last placeable: the copy keeps plc_chest1 as its template.)
    let placed = model
        .objects
        .iter()
        .filter(|o| o.kind == mg_area::ObjectKind::Placeable)
        .max_by_key(|o| o.index)
        .expect("the chest is placed");
    assert!((placed.rotation - turned).abs() < 1e-3, "placed at {}", placed.rotation.to_degrees());
}

/// Sound Ranges draw a sound's random range as Aurora does: a rectangle
/// its `RandomRangeX` wide and `RandomRangeY` deep, about the sound (half
/// each way). Aurora's capture of 2026-10-29: a sound of ranges 6 and 2,
/// distances 3 and 12, had a rectangle 6.2 by 2.1 m about it. The picture
/// goes to `target/test-output/sound-range/` (`MG_SHOT` names it).
#[test]
fn a_sound_s_random_range_is_drawn_its_ranges_wide() {
    use glam::Vec3;
    use mg_module::instances::{Placement, Placing, instance};
    let at = Vec3::new(20.0, 20.0, 1.5);
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::parse("animalcriesday", ResType::UTS).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let place = Placement { position: [at.x, at.y, at.z], rotation: 0.0 };
        let mut sound = instance(&placing, ResType::UTS, &bp.root, place, &[]).unwrap();
        for (label, v) in [
            ("RandomRangeX", 6.0),
            ("RandomRangeY", 2.0),
            ("MinDistance", 3.0),
            ("MaxDistance", 12.0),
        ] {
            sound.set(label, mg_gff::Value::Float(v));
        }
        sound.set("RandomPosition", mg_gff::Value::Byte(1));
        sound.set("Positional", mg_gff::Value::Byte(1));
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("SoundList", mg_gff::Value::List(vec![sound]));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("sound-range", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.sound_ranges = true;
        if let Some(o) = &mut view.orbit {
            o.target = Vec3::new(at.x, at.y, 0.0);
            (o.pitch, o.yaw, o.distance) = (89f32.to_radians(), -90f32.to_radians(), 34.0);
        }
    }
    h.run_steps(4);
    let image = h.render().expect("render");
    let name = std::env::var("MG_SHOT").unwrap_or_else(|_| "after".into());
    image.save(mg_testkit::output_dir("sound-range").join(format!("{name}.png"))).unwrap();
    // The rectangle's orange (240, 150, 60, over the ground) near a point.
    let ppp = h.ctx.pixels_per_point();
    let orange_near = |p: Vec3| {
        let s = screen(&h, area, p);
        let (cx, cy) = ((s.x * ppp) as i64, (s.y * ppp) as i64);
        (-3..=3).any(|dy| {
            (-3..=3).any(|dx| {
                let (x, y) = (cx + dx, cy + dy);
                (0..i64::from(image.width())).contains(&x)
                    && (0..i64::from(image.height())).contains(&y)
                    && {
                        let px = image.get_pixel(x as u32, y as u32);
                        let [r, g, b] = [px[0], px[1], px[2]].map(i32::from);
                        r > 150 && r - g > 35 && r - b > 80
                    }
            })
        })
    };
    // On its long edges, between the sound's marker and its inner circle.
    for side in [1.0, -1.0] {
        let edge = at + Vec3::new(1.5, side, 0.0);
        assert!(orange_near(edge), "the rectangle 2 m deep: an edge 1 m {side} of the sound");
        let twice = at + Vec3::new(1.5, 2.0 * side, 0.0);
        assert!(!orange_near(twice), "not twice as deep ({side})");
    }
    for side in [3.0, -3.0] {
        let wide = at + Vec3::new(2.0 * side, 0.0, 0.0);
        assert!(!orange_near(wide), "not twice as wide ({side})");
    }
    // Pitched, as Aurora's second picture: each distance a dotted sphere.
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        (o.pitch, o.yaw, o.distance) = (25f32.to_radians(), -90f32.to_radians(), 40.0);
    }
    h.run_steps(4);
    if let Some(dir) = shot_dir("sound-range") {
        let image = h.render().expect("render");
        image.save(dir.join(format!("{name}-pitched.png"))).unwrap();
    }
}

/// Sound Ranges' rings follow the area's sounds as they change, though
/// the view keeps the sounds it read while nothing changes: a sound's
/// MaxDistance edited, a sound added, one taken out, that undone, and the
/// selection changed (its rings brighter), each seen in the next picture.
#[test]
fn sound_ranges_follow_each_edit_of_the_sounds() {
    use glam::Vec3;
    use mg_module::instances::{Placement, Placing, instance};
    let sound = |game: &mg_rules::GameData, at: Vec3, min: f32, max: f32| {
        let key = ResKey::parse("animalcriesday", ResType::UTS).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let place = Placement { position: [at.x, at.y, at.z], rotation: 0.0 };
        let mut s = instance(&placing, ResType::UTS, &bp.root, place, &[]).unwrap();
        s.set("MinDistance", mg_gff::Value::Float(min));
        s.set("MaxDistance", mg_gff::Value::Float(max));
        s.set("Positional", mg_gff::Value::Byte(1));
        s
    };
    let (a, b, c) =
        (Vec3::new(14.0, 20.0, 1.0), Vec3::new(26.0, 20.0, 1.0), Vec3::new(20.0, 28.0, 1.0));
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let list = vec![sound(game, a, 3.0, 12.0), sound(game, b, 2.0, 6.0)];
        git.root.set("SoundList", mg_gff::Value::List(list));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("sound-follow", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.sound_ranges = true;
        if let Some(o) = &mut view.orbit {
            o.target = Vec3::new(20.0, 20.0, 0.0);
            (o.pitch, o.yaw, o.distance) = (89f32.to_radians(), -90f32.to_radians(), 70.0);
        }
    }
    settle(&mut h);
    h.run_steps(2);
    // Each sound's rings (its spheres' and circle's sizes and opacities)
    // in the last picture, by its place.
    let rings = |h: &Harness<'_, Moonglow>, at: Vec3| {
        let mut out: Vec<(f32, f32)> = (h.state().area_views[&area].sound_rings.iter())
            .filter(|(p, _, _)| p.truncate().distance(at.truncate()) < 0.1)
            .map(|&(_, size, alpha)| (size, alpha))
            .collect();
        out.sort_by(|x, y| x.0.total_cmp(&y.0));
        out
    };
    let dim = |sizes: &[f32]| sizes.iter().map(|&s| (s, 0.8)).collect::<Vec<_>>();
    assert_eq!(rings(&h, a), dim(&[3.0, 12.0, 12.0]), "as read");
    assert_eq!(rings(&h, b), dim(&[2.0, 6.0, 6.0]), "as read");
    let git = ResKey::new(area, ResType::GIT);
    let step = |h: &mut Harness<'_, Moonglow>, edit: mg_edit::Edit| {
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Edit", vec![edit])));
        settle(h);
        h.run_steps(2);
    };
    step(
        &mut h,
        mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item("SoundList", 0),
            label: "MaxDistance".into(),
            value: Some(mg_gff::Value::Float(9.0)),
        },
    );
    assert_eq!(rings(&h, a), dim(&[3.0, 9.0, 9.0]), "its MaxDistance edited");
    let added = sound(h.state().game.as_deref().unwrap(), c, 1.0, 4.0);
    step(
        &mut h,
        mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "SoundList".into(),
            index: 2,
            item: added,
        },
    );
    assert_eq!(rings(&h, c), dim(&[1.0, 4.0, 4.0]), "a sound added");
    step(
        &mut h,
        mg_edit::Edit::RemoveItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "SoundList".into(),
            index: 1,
        },
    );
    assert_eq!(rings(&h, b), [], "a sound taken out");
    assert_eq!(rings(&h, c), dim(&[1.0, 4.0, 4.0]), "the one after it kept");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    h.run_steps(2);
    assert_eq!(rings(&h, b), dim(&[2.0, 6.0, 6.0]), "taken out, undone");
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Sound, 1)];
    h.run_steps(2);
    let bright = [2.0, 6.0, 6.0].map(|s| (s, 1.0));
    assert_eq!(rings(&h, b), bright, "selected: brighter");
    assert_eq!(rings(&h, a), dim(&[3.0, 9.0, 9.0]), "the others as they were");
}

#[test]
fn a_blueprint_about_to_be_placed_shows_in_the_views_picture() {
    // A dark stone statue, see-through over the ground, shows in the
    // picture: not only in the view's counts, which other tests hold.
    let Some((mut h, area)) = area_harness("ghost-picture") else { return };
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.target = glam::Vec3::new(20.0, 22.0, 1.0);
        (o.pitch, o.yaw, o.distance) = (40f32.to_radians(), -60f32.to_radians(), 8.0);
    }
    h.run_steps(2);
    let at = screen(&h, area, glam::Vec3::new(20.0, 22.0, 0.0));
    let top = screen(&h, area, glam::Vec3::new(20.0, 22.0, 2.0));
    let shot = |h: &mut Harness<'_, Moonglow>, chosen: Option<&str>| {
        h.state_mut().palette.selected = chosen.map(|k| ResKey::parse(k, ResType::UTP).unwrap());
        h.hover_at(at);
        h.run_steps(3);
        (h.render().expect("render"), h.state().area_views[&area].ghost_shown.is_some())
    };
    let (with, shown) = shot(&mut h, Some("plc_statue1"));
    assert!(shown, "the statue's ghost is under the pointer");
    let (without, shown) = shot(&mut h, None);
    assert!(!shown);
    let dir = mg_testkit::scratch_dir("ui-ghost-picture");
    with.save(dir.join("with.png")).unwrap();
    without.save(dir.join("without.png")).unwrap();
    // Around the statue, where it stands up from the ground (not its
    // box's cyan outline): how many pixels it changes, and by how much.
    let ppp = h.ctx.pixels_per_point();
    let (x0, x1) = ((at.x - 30.0) * ppp, (at.x + 30.0) * ppp);
    let (y0, y1) = ((top.y.min(at.y) - 10.0) * ppp, (top.y.max(at.y) + 10.0) * ppp);
    let luma = |p: &image::Rgba<u8>| {
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    };
    let (mut changed, mut most) = (0, 0.0f32);
    for y in y0.max(0.0) as u32..(y1 as u32).min(with.height()) {
        for x in x0.max(0.0) as u32..(x1 as u32).min(with.width()) {
            let p = with.get_pixel(x, y);
            if i32::from(p[2]) - i32::from(p[0]) > 60 {
                continue;
            }
            let d = (luma(p) - luma(without.get_pixel(x, y))).abs();
            most = most.max(d);
            changed += usize::from(d > 12.0);
        }
    }
    // (About 4,300 pixels at 0.8 opaque, 3,300 at 0.6, 1,400 at 0.3;
    // 250, the outline's soft edges, with the statue not drawn.)
    assert!(changed > 2000, "the ghost changed {changed} pixels, {most} at most");
}

#[test]
fn blueprints_drag_from_the_palette_into_the_area() {
    let Some((mut h, area)) = area_harness("drag-place") else { return };
    // The standard Tavern waypoint, in the palette beside the area.
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    h.state_mut().palette.tiles = false;
    h.state_mut().palette.filter = "nw_wp_tavern".into();
    show_palette(h.state_mut());
    h.run_steps(3);
    let count = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").map_or(0, <[mg_gff::Struct]>::len)
    };
    assert_eq!(count(&mut h), 2);
    // Chosen in the palette (a click), then pressed on, dragged over the
    // area, let go there.
    h.get_by_label(&tavern).click();
    h.run_steps(1);
    let from = h.get_by_label(&tavern).rect().center();
    let to = screen(&h, area, glam::Vec3::new(25.0, 25.0, 0.0));
    let modifiers = egui::Modifiers::NONE;
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(1);
    press(&h, from, true, modifiers);
    h.run_steps(1);
    for t in [0.1, 0.4, 0.7, 1.0] {
        h.event(egui::Event::PointerMoved(from + (to - from) * t));
        h.run_steps(1);
    }
    press(&h, to, false, modifiers);
    h.run_steps(3);
    assert_eq!(count(&mut h), 3, "{:?}", h.state().log.entries);
    // Remembered in the palette's Recent.
    assert_eq!(
        h.state().settings.palette_recent.first().map(String::as_str),
        Some("utw:nw_wp_tavern")
    );
    let (x, y, _) = waypoint(&mut h, area, 2).unwrap();
    assert!((x - 25.0).abs() < 0.5 && (y - 25.0).abs() < 0.5, "dropped at {x}, {y}");
    // What was dropped moves at once, like anything else: dragged, not
    // placed again.
    let at = screen(&h, area, glam::Vec3::new(x, y, 0.0));
    let to = screen(&h, area, glam::Vec3::new(30.0, 25.0, 0.0));
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    press(&h, at, true, modifiers);
    h.run_steps(1);
    for t in [0.2, 0.6, 1.0] {
        h.event(egui::Event::PointerMoved(at + (to - at) * t));
        h.run_steps(1);
    }
    press(&h, to, false, modifiers);
    h.run_steps(3);
    assert_eq!(count(&mut h), 3, "moved, not placed again");
    let (x, _, _) = waypoint(&mut h, area, 2).unwrap();
    assert!((x - 30.0).abs() < 0.5, "moved to {x}");
}

#[test]
fn the_start_location_shows_on_raised_ground() {
    // Medieval Rural 2 builds its ground 5 m up; a new module's start
    // location is stored at height 0.
    let Some((mut h, area)) = area_harness_on("start-raised", "trm02", None) else { return };
    h.run_steps(3);
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let stored = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let r = ws.doc(&ifo).unwrap().root.clone();
        (r.read(&ifo::MOD_ENTRY_AREA), r.read(&ifo::MOD_ENTRY_Z))
    };
    assert_eq!(stored(&mut h), (area, 0.0));
    // (The button is at the end of a toolbar's row, which ends at the
    // tab's edge in a window this narrow too.)
    area_click(&mut h, "Go to Start Location");
    h.run_steps(2);
    let target = h.state().area_views[&area].orbit.unwrap().target;
    assert!((target.z - 5.0).abs() < 0.5, "looks at the ground, not under it: {target}");
    assert_eq!(stored(&mut h), (area, 0.0), "the module's start is as it was");
}

/// View › Go to Start Location (today's toolbar's Start) opens the area
/// the module starts in, with its view at the start location (as
/// Aurora's Go to Start Location does).
#[test]
fn go_to_start_location_opens_the_start_s_area() {
    let Some((mut h, area)) = area_harness_on("start-go", "trm02", None) else { return };
    h.run_steps(3);
    let start = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let ifo = ResKey::parse("module", ResType::IFO).unwrap();
        let r = ws.doc(&ifo).unwrap().root.clone();
        glam::Vec2::new(r.read(&ifo::MOD_ENTRY_X), r.read(&ifo::MOD_ENTRY_Y))
    };
    // The view looks elsewhere, and its tab is closed.
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().target =
        glam::Vec3::new(start.x + 25.0, start.y + 25.0, 0.0);
    close_tab(h.state_mut(), &Tab::Area(area));
    h.run_steps(2);
    assert!(h.state().dock.find_tab(&Tab::Area(area)).is_none());
    // (Today's toolbar's Start: View › Go to Start Location, the
    // redesign's M3.)
    menu_command(&mut h, "View", "Go to Start Location");
    h.run_steps(4);
    assert!(h.state().dock.find_tab(&Tab::Area(area)).is_some(), "the area is opened");
    let target = h.state().area_views[&area].orbit.unwrap().target;
    assert!(target.truncate().distance(start) < 0.01, "{target} is not at {start}");
    // (The command is in the View menu and Quick Open too.)
    assert!(mg_ui::commands::Id::all().contains(&mg_ui::commands::Id::GoToStart));
}

/// A trigger's outline drawn as a rectangle by two clicks: the first
/// corner, then Alt and a click at the corner opposite.
#[test]
fn an_outline_is_drawn_as_a_rectangle_by_two_clicks() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("outline-rect") else { return };
    h.run_steps(3);
    let git = ResKey::new(area, ResType::GIT);
    let mut trigger = mg_gff::Struct::new(1);
    for (label, v) in [("XPosition", 10.0), ("YPosition", 10.0), ("ZPosition", 0.0)] {
        trigger.set(label, mg_gff::Value::Float(v));
    }
    trigger.set("Geometry", mg_gff::Value::List(Vec::new()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Trigger",
        vec![mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "TriggerList".into(),
            index: 0,
            item: trigger,
        }],
    )));
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().redraw =
        Some((mg_area::ObjectKind::Trigger, 0));
    h.run_steps(2);
    let (first, opposite) = (Vec3::new(18.0, 18.0, 0.0), Vec3::new(24.0, 21.0, 0.0));
    let click = |h: &mut Harness<'_, Moonglow>, at: Vec3, modifiers: egui::Modifiers| {
        let on = screen(h, area, at);
        h.hover_at(on);
        press(h, on, true, modifiers);
        press(h, on, false, modifiers);
        h.run_steps(3);
    };
    click(&mut h, first, egui::Modifiers::NONE);
    assert!(h.state().area_views[&area].redraw.is_some(), "one corner: not closed");
    click(&mut h, opposite, egui::Modifiers::ALT);
    assert!(h.state().area_views[&area].redraw.is_none(), "closed by the second click");
    let corners: Vec<glam::Vec2> = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let t = ws.doc(&git).unwrap().root.list("TriggerList").unwrap()[0].clone();
        let at = glam::Vec2::new(t.float("XPosition").unwrap(), t.float("YPosition").unwrap());
        t.list("Geometry")
            .unwrap()
            .iter()
            .map(|p| at + glam::Vec2::new(p.float("PointX").unwrap(), p.float("PointY").unwrap()))
            .collect()
    };
    assert_eq!(corners.len(), 4, "{corners:?}");
    let near = |a: glam::Vec2, x: f32, y: f32| a.distance(glam::Vec2::new(x, y)) < 0.2;
    assert!(near(corners[0], 18.0, 18.0) && near(corners[2], 24.0, 21.0), "{corners:?}");
    // Its sides run east and north: the other two corners share theirs.
    assert!(
        (corners[1].y - corners[0].y).abs() < 1e-4 && (corners[1].x - corners[2].x).abs() < 1e-4
    );
    assert!(
        (corners[3].x - corners[0].x).abs() < 1e-4 && (corners[3].y - corners[2].y).abs() < 1e-4
    );
}

/// A picture: the turning ring around a trigger whose outline is on
/// ground built 5 m up while its own place is stored at height 0 (as
/// Aurora stores it), before and after a quarter turn. To
/// `target/test-output/ring-trigger/`. (And held: where the ring is, and
/// that its mark goes round.)
#[test]
fn a_trigger_s_turning_ring_in_a_picture() {
    let Some((mut h, area)) = area_harness_on("ring-trigger", "trm02", None) else { return };
    h.run_steps(3);
    let git = ResKey::new(area, ResType::GIT);
    let mut trigger = mg_gff::Struct::new(1);
    for (label, v) in [("XPosition", 18.0), ("YPosition", 20.0), ("ZPosition", 0.0)] {
        trigger.set(label, mg_gff::Value::Float(v));
    }
    let corner = |x: f32, y: f32| {
        let mut p = mg_gff::Struct::new(3);
        p.set("PointX", mg_gff::Value::Float(x));
        p.set("PointY", mg_gff::Value::Float(y));
        p.set("PointZ", mg_gff::Value::Float(5.0));
        p
    };
    let corners = vec![corner(0.0, 0.0), corner(8.0, 0.0), corner(8.0, 1.5), corner(0.0, 1.5)];
    trigger.set("Geometry", mg_gff::Value::List(corners));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Trigger",
        vec![mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "TriggerList".into(),
            index: 0,
            item: trigger,
        }],
    )));
    h.run_steps(3);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![(mg_area::ObjectKind::Trigger, 0)];
        if let Some(o) = &mut view.orbit {
            o.target = glam::Vec3::new(22.0, 20.75, 5.0);
            o.distance = 22.0;
            o.pitch = 40f32.to_radians();
        }
    }
    h.run_steps(6);
    // The ring is around the outline's middle at the outline's own height
    // (not the trigger's stored 0), marked toward its first corner.
    let rings = h.state().area_views[&area].ring_places();
    assert_eq!(rings.len(), 1);
    let (pivot, mark) = rings[0];
    assert!(pivot.distance(glam::Vec3::new(22.0, 20.75, 5.0)) < 1e-3, "{pivot}");
    let to_first = glam::Vec2::new(18.0 - 22.0, 20.0 - 20.75);
    assert!((mark - to_first.y.atan2(to_first.x)).abs() < 1e-3, "{mark}");
    let dir = shot_dir("ring-trigger");
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("before-turn.png")).unwrap();
    }
    // (The keys are the view's with the pointer over it.)
    h.hover_at(egui::pos2(700.0, 560.0));
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::E);
    h.run_steps(6);
    rest_turn_keys(&mut h, area);
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("after-turn.png")).unwrap();
    }
    // Turned, the mark has gone round with the outline.
    let turned = h.state().area_views[&area].ring_places()[0].1;
    assert!((turned - mark).abs() > 1.0, "{mark} then {turned}");
}

#[test]
fn w_a_s_d_drive_the_camera_like_the_arrows() {
    let Some((mut h, area)) = area_harness("wasd") else { return };
    h.run_steps(3);
    let target = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().target;
    let centre = screen(&h, area, glam::Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(centre);
    h.run_steps(1);
    // Held for a few frames, with modifiers.
    let hold = |h: &mut Harness<'_, Moonglow>, key: egui::Key, modifiers: egui::Modifiers| {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        // The modifiers held down all the while, as a hand holds them.
        h.event(egui::Event::ModifiersChanged(modifiers));
        h.event(event(true));
        h.run_steps(4);
        h.event(event(false));
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(1);
    };
    let none = egui::Modifiers::NONE;
    let start = target(&h);
    hold(&mut h, egui::Key::ArrowUp, none);
    let by_arrow = target(&h) - start;
    assert!(by_arrow.length() > 0.1, "the arrow moves the view");
    let start = target(&h);
    hold(&mut h, egui::Key::W, none);
    let by_w = target(&h) - start;
    assert!((by_w - by_arrow).length() < 0.05 * by_arrow.length(), "{by_w} like {by_arrow}");
    // Ctrl+W is not a move: it is Close Tab, and closes the tab in front,
    // here the Faction Editor's window (before the palettes were the Right
    // Dock's panel, M3 T5, the palettes' tab), the area's view left open
    // under the pointer, its camera where it was.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    settle(&mut h);
    // (Its window over the Left Dock, clear of the view, and in front: as
    // after a click in it.)
    own_window(&mut h, &Tab::Factions, egui::pos2(10.0, 420.0), egui::vec2(240.0, 300.0));
    let at = h.state().dock.find_tab(&Tab::Factions).unwrap();
    let (surface, node) = (at.surface, at.node);
    h.state_mut().dock.set_focused_node_and_surface(egui_dock::NodePath { surface, node });
    h.hover_at(centre);
    settle(&mut h);
    assert_eq!(h.state().front_tab(), Some(Tab::Factions), "the Faction Editor in front");
    let start = target(&h);
    hold(&mut h, egui::Key::W, egui::Modifiers::COMMAND);
    assert!(h.state().dock.find_tab(&Tab::Factions).is_none(), "Ctrl+W closed the editor");
    assert!(h.state().dock.find_tab(&Tab::Area(area)).is_some(), "the area's view still open");
    assert_eq!(target(&h), start, "Ctrl+W moved the camera");
    // W alone still drives it as the arrow does.
    let start = target(&h);
    hold(&mut h, egui::Key::W, none);
    let by_w = target(&h) - start;
    assert!((by_w - by_arrow).length() < 0.05 * by_arrow.length(), "{by_w} like {by_arrow}");
    // The pointer gone to the module tree: the keys still drive the view.
    h.hover_at(egui::pos2(60.0, 300.0));
    h.run_steps(2);
    let start = target(&h);
    hold(&mut h, egui::Key::W, none);
    let off_view = target(&h) - start;
    assert!((off_view - by_w).length() < 0.05 * by_w.length(), "{off_view} like {by_w}");
}

#[test]
fn a_right_drag_turns_the_camera_and_w_a_s_d_fly_while_held() {
    let Some((mut h, area)) = area_harness("right-drag") else { return };
    h.run_steps(3);
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let selection = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.clone();
    let before = orbit(&h);
    let at = screen(&h, area, glam::Vec3::new(20.0, 10.0, 0.0));
    let button = egui::PointerButton::Secondary;
    let modifiers = egui::Modifiers::NONE;
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: at, button, pressed: true, modifiers });
    h.run_steps(1);
    for dx in [20.0, 40.0, 60.0] {
        h.event(egui::Event::PointerMoved(at + egui::vec2(dx, 0.0)));
        h.run_steps(1);
    }
    let turned = orbit(&h);
    assert!((turned.yaw - before.yaw).abs() > 0.3, "turned: {} → {}", before.yaw, turned.yaw);
    // W, with the button still held: the camera moves.
    let key = |pressed| egui::Event::Key {
        key: egui::Key::W,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    h.event(key(true));
    h.run_steps(4);
    h.event(key(false));
    h.run_steps(1);
    assert!((orbit(&h).target - turned.target).length() > 0.1, "moved while turning");
    let end = at + egui::vec2(60.0, 0.0);
    h.event(egui::Event::PointerButton { pos: end, button, pressed: false, modifiers });
    h.run_steps(2);
    assert!(selection(&h).is_empty(), "nothing selected or turned");
    assert!(apart_all(&h, "Properties").next().is_none(), "no context menu after a drag");
}

/// An object held with the left button stays in hand while the middle
/// button swings the camera, and after that button is let go.
#[test]
fn a_held_object_stays_in_hand_through_a_camera_swing() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("held-swing") else { return };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let (x0, y0, _) = waypoint(&mut h, area, 0).unwrap();
    let none = egui::Modifiers::NONE;
    let button = |h: &Harness<'_, Moonglow>, pos, button, pressed| {
        h.event(egui::Event::PointerButton { pos, button, pressed, modifiers: none });
    };
    let (left, middle) = (egui::PointerButton::Primary, egui::PointerButton::Middle);
    let mut at = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    button(&h, at, left, true);
    h.run_steps(1);
    for _ in 0..4 {
        at += egui::vec2(6.0, 0.0);
        h.event(egui::Event::PointerMoved(at));
        h.run_steps(1);
    }
    // The middle button too: a hard swing, to and fro.
    let before = orbit(&h);
    button(&h, at, middle, true);
    h.run_steps(1);
    for step in [egui::vec2(90.0, -40.0), egui::vec2(120.0, -60.0), egui::vec2(-150.0, 70.0)] {
        at += step;
        h.event(egui::Event::PointerMoved(at));
        h.run_steps(1);
    }
    assert!((orbit(&h).yaw - before.yaw).abs() > 0.3, "the camera swung");
    button(&h, at, middle, false);
    h.run_steps(2);
    assert_eq!(waypoint(&mut h, area, 0).map(|w| (w.0, w.1)), Some((x0, y0)), "still held");
    // Still in hand: it goes on following the pointer, and is put down
    // under it when the left button is let go.
    let swung = orbit(&h);
    at += egui::vec2(-30.0, 20.0);
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    assert_eq!(orbit(&h).yaw, swung.yaw, "the camera is let go");
    button(&h, at, left, false);
    h.run_steps(3);
    let (x, y, _) = waypoint(&mut h, area, 0).unwrap();
    let view = &h.state().area_views[&area];
    let model = view.model.as_ref().unwrap();
    let z = model.objects.iter().find(|o| o.index == 0).unwrap().position.z;
    let shown = view.screen_pos(Vec3::new(x, y, z)).expect("in view");
    assert!((shown - at).length() < 3.0, "put down at {shown:?}, the pointer at {at:?}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(waypoint(&mut h, area, 0).map(|w| (w.0, w.1)), Some((x0, y0)), "one move");
}

/// The ring around a selected object: taken anywhere on it (or just off
/// it) and led round, it turns the object with the pointer, as one Rotate.
#[test]
fn the_turning_ring_spins_the_selection() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("turn-ring") else { return };
    let facing = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let w = &git.root.list("WaypointList").unwrap()[0];
        w.float("YOrientation").unwrap().atan2(w.float("XOrientation").unwrap())
    };
    let none = egui::Modifiers::NONE;
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(on);
    press(&h, on, true, none);
    press(&h, on, false, none);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);

    // A place on the ring, away from where the waypoint faces.
    let before = facing(&mut h);
    let view = &h.state().area_views[&area];
    let pivot =
        view.model.as_ref().unwrap().objects.iter().find(|o| o.index == 0).unwrap().position;
    let radius = view.handle_radius_at(pivot).unwrap();
    // (A little outside its line.)
    let ring = |a: f32| pivot + Vec3::new(a.cos(), a.sin(), 0.0) * radius * 1.06;
    let from = before + 2.0;
    let handle = screen(&h, area, ring(from));
    // A click on it keeps the selection.
    h.hover_at(handle);
    press(&h, handle, true, none);
    press(&h, handle, false, none);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);

    // Led a quarter of the way round: the waypoint faces there.
    let quarter = std::f32::consts::FRAC_PI_2;
    press(&h, handle, true, none);
    let mut at = handle;
    for k in 1..=6 {
        at = screen(&h, area, ring(from + quarter * k as f32 / 6.0));
        h.hover_at(at);
    }
    h.run_steps(1);
    if let Some(dir) = shot_dir("ui-area-turn-ring") {
        let img = h.render().expect("render");
        img.save(dir.join("turn_ring.png")).unwrap();
    }
    press(&h, at, false, none);
    h.run_steps(3);
    let after = facing(&mut h);
    let turned = (after - before).rem_euclid(std::f32::consts::TAU);
    assert!((turned - quarter).abs() < 0.03, "turned {turned} from {before} to {after}");
    assert_eq!(waypoint(&mut h, area, 0).map(|w| (w.0, w.1)), Some((20.0, 20.0)), "in place");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Rotate"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!((facing(&mut h) - before).abs() < 1e-4, "one undo");

    // Switched off in Options › Area: the same drag turns nothing.
    h.state_mut().settings.no_turn_ring = true;
    h.run_steps(2);
    h.hover_at(handle);
    press(&h, handle, true, none);
    for k in 1..=6 {
        at = screen(&h, area, ring(from + quarter * k as f32 / 6.0));
        h.hover_at(at);
    }
    press(&h, at, false, none);
    h.run_steps(3);
    assert!((facing(&mut h) - before).abs() < 1e-4, "no ring, no turn");
}

/// With Shift held, the rings for tilting a model: one led round turns
/// the visual transform about its axis, as one Tilt. A static placeable
/// has none.
#[test]
fn a_tilt_ring_tilts_a_placeable_s_model_while_shift_is_held() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("tilt-ring") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        // Two chests: the first static, the second (put before it) not.
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut edits = Vec::new();
        for (x, y, fixed) in [(28.0, 30.0, 1), (12.0, 20.0, 0)] {
            let at = Placement { position: [x, y, 0.0], rotation: 0.0 };
            let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
            item.set("Static", mg_gff::Value::Byte(fixed));
            edits.push(mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: "Placeable List".into(),
                index: 0,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let rotate = |h: &mut Harness<'_, Moonglow>, index: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let chest = &git.root.list("Placeable List").unwrap()[index];
        mg_area::VisualTransform::read(chest).map(|v| v.rotate)
    };
    let look_at = |h: &mut Harness<'_, Moonglow>, index: usize, target: Vec3| {
        // From the east and above: the ring about X faces the camera.
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![(ObjectKind::Placeable, index)];
        let o = view.orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) = (target, 0.3, 0.5, 14.0);
    };
    // Leads the ring about X a twelfth of the way round, Shift held.
    let lead = |h: &mut Harness<'_, Moonglow>, pivot: Vec3, shot: bool| {
        let radius = h.state().area_views[&area].handle_radius_at(pivot).unwrap();
        let ring = |a: f32| pivot + Vec3::new(0.0, a.cos(), a.sin()) * radius;
        let shift = egui::Modifiers::SHIFT;
        h.event(egui::Event::ModifiersChanged(shift));
        let mut at = screen(h, area, ring(1.0));
        h.hover_at(at);
        h.run_steps(1);
        let left = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: shift,
        };
        h.event(left(at, true));
        for k in 1..=6 {
            at = screen(h, area, ring(1.0 + std::f32::consts::FRAC_PI_6 * k as f32 / 6.0));
            h.hover_at(at);
        }
        h.run_steps(1);
        if shot && let Some(dir) = shot_dir("ui-area-tilt-ring") {
            let img = h.render().expect("render");
            img.save(dir.join("tilt_ring.png")).unwrap();
        }
        h.event(left(at, false));
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(3);
    };

    let pivot = Vec3::new(12.0, 20.0, 0.0);
    look_at(&mut h, 0, pivot);
    h.run_steps(2);
    assert_eq!(rotate(&mut h, 0), None, "no visual transform yet");
    lead(&mut h, pivot, true);
    // (About the model's X: Y Rotation, as the game reads it.)
    let tilted = rotate(&mut h, 0).expect("a visual transform");
    assert!((tilted.y - 30.0).abs() < 1.0, "tilted {tilted:?}");
    assert_eq!((tilted.x, tilted.z), (0.0, 0.0), "about X alone");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tilt"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(rotate(&mut h, 0), None, "one undo");

    // The static chest has no rings: the same drag tilts nothing.
    let pivot = Vec3::new(28.0, 30.0, 0.0);
    look_at(&mut h, 1, pivot);
    h.run_steps(2);
    lead(&mut h, pivot, false);
    assert_eq!(rotate(&mut h, 1), None, "a static placeable is not tilted");

    // (Without rings, the drag was the usual one: it moved the chest.)
    if h.state().ws.as_ref().unwrap().can_undo() == Some("Move") {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
    }

    // Its menu makes it dynamic; then it tilts.
    let at = screen(&h, area, pivot + Vec3::Z * 0.3);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.query_by_label("Make Static").is_none(), "it is static");
    h.get_by_label("Make Dynamic").click();
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Make Dynamic"));
    look_at(&mut h, 1, pivot);
    h.run_steps(2);
    lead(&mut h, pivot, false);
    let tilted = rotate(&mut h, 1).expect("a visual transform");
    assert!((tilted.y - 30.0).abs() < 1.0, "tilted {tilted:?}");

    // The arrow over it, Shift held: led up a meter, the chest rises one.
    let height = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("Placeable List").unwrap()[1].float("Z").unwrap()
    };
    let z0 = height(&mut h);
    let radius = h.state().area_views[&area].handle_radius_at(pivot).unwrap();
    let shift = egui::Modifiers::SHIFT;
    let left = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: shift,
    };
    h.event(egui::Event::ModifiersChanged(shift));
    let head = pivot + Vec3::Z * radius * 1.45;
    let mut at = screen(&h, area, head);
    h.hover_at(at);
    h.run_steps(1);
    h.event(left(at, true));
    for k in 1..=5 {
        at = screen(&h, area, head + Vec3::Z * (k as f32 / 5.0));
        h.hover_at(at);
    }
    h.run_steps(1);
    if let Some(dir) = shot_dir("ui-area-tilt-ring") {
        let img = h.render().expect("render");
        img.save(dir.join("height_arrow.png")).unwrap();
    }
    h.event(left(at, false));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(3);
    let z = height(&mut h);
    assert!((z - z0 - 1.0).abs() < 0.03, "raised from {z0} to {z}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Raise"));

    // The green arrow, north of it: led 2 m along, the chest goes north
    // and nowhere else.
    let place = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let chest = &git.root.list("Placeable List").unwrap()[1];
        (chest.float("X").unwrap(), chest.float("Y").unwrap(), chest.float("Z").unwrap())
    };
    let (x0, y0, z0) = place(&mut h);
    let stands = Vec3::new(x0, y0, z0);
    h.event(egui::Event::ModifiersChanged(shift));
    let head = stands + Vec3::Y * radius * 1.45;
    let mut at = screen(&h, area, head);
    h.hover_at(at);
    h.run_steps(2);
    if let Some(dir) = shot_dir("ui-area-shift-tools") {
        let img = h.render().expect("render");
        img.save(dir.join("shift_tools.png")).unwrap();
    }
    h.event(left(at, true));
    for k in 1..=5 {
        at = screen(&h, area, head + Vec3::Y * (2.0 * k as f32 / 5.0));
        h.hover_at(at);
    }
    h.run_steps(1);
    if let Some(dir) = shot_dir("ui-area-tilt-ring") {
        let img = h.render().expect("render");
        img.save(dir.join("axis_arrow.png")).unwrap();
    }
    h.event(left(at, false));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(3);
    let (x, y, z) = place(&mut h);
    assert!((y - y0 - 2.0).abs() < 0.05, "north from {y0} to {y}");
    assert_eq!(x, x0, "not east or west");
    assert!((z - z0).abs() < 1e-3, "as high above the ground as before: {z0} to {z}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move"));
    let pivot = Vec3::new(x, y, 0.0);

    // Dynamic now, its menu makes it static again: the tilt goes.
    let at = screen(&h, area, pivot + Vec3::Z * 1.3);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.query_by_label("Make Dynamic").is_none(), "it is dynamic");
    h.get_by_label("Make Static").click();
    h.run_steps(3);
    assert_eq!(rotate(&mut h, 1), None, "a static placeable has no visual transform");
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&git_key).unwrap();
    let chest = &git.root.list("Placeable List").unwrap()[1];
    assert_eq!(chest.integer("Static"), Some(1));
}

/// An area opens again with its camera where it was left; a tile's view
/// and a load order layer's copy of a resource open again with it.
/// (Tile Properties is the Right Dock's panel since M4's U5, no tab to
/// keep: `an_old_record_s_tile_properties_shows_the_panel`.)
#[test]
fn an_area_opens_again_with_its_camera_and_tile_tools() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("open-tabs-camera") else { return };
    let path = h.state().module_path().expect("saved");
    h.state_mut().open_tabs_dir = Some(mg_testkit::scratch_dir("ui-open-tabs-camera"));
    // The camera turned, tilted and nearer.
    let orbit = {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        let o = view.orbit.as_mut().unwrap();
        o.yaw += 0.7;
        o.pitch = 0.9;
        o.distance = 22.0;
        o.target += Vec3::new(3.0, 2.0, 0.0);
        *o
    };
    let tile = Tab::Tile { tileset: ResRef::from_str("ttr01").unwrap(), tile: 3 };
    let key = ResKey::parse("appearance", ResType::TWODA).unwrap();
    let layer = {
        let rm = &h.state().game.as_ref().unwrap().resman;
        let i = (0..rm.layers().len()).find(|&i| rm.get_in(i, &key).is_ok()).unwrap();
        rm.layers()[i].label.clone()
    };
    let copy = Tab::ResourceCopy { key, layer };
    for tab in [tile.clone(), copy.clone()] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        h.run_steps(2);
    }
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path));
    h.run_steps(8);
    let app = h.state();
    assert!(app.dock.find_tab(&Tab::Area(area)).is_some());
    let now = app.area_views[&area].orbit.expect("drawn");
    assert!((now.target - orbit.target).length() < 0.01, "{now:?} {orbit:?}");
    assert!((now.yaw - orbit.yaw).abs() < 1e-4 && (now.pitch - orbit.pitch).abs() < 1e-4);
    assert!((now.distance - orbit.distance).abs() < 1e-3, "{now:?} {orbit:?}");
    assert!(app.dock.find_tab(&tile).is_some(), "the tile's view");
    assert!(app.dock.find_tab(&copy).is_some(), "the layer's copy");
}

/// A module's kept tabs written before Tile Properties was the Right
/// Dock's panel (M4's U5) name its tab, `tile-properties:AREA:INDICES`:
/// read without error, they open the area in Select Tiles with those
/// tiles selected and show the Right Dock's Tile Properties panel (its
/// header toggle off or on); one of an area the module no longer has is
/// dropped; a record written now keeps neither.
#[test]
fn an_old_record_s_tile_properties_shows_the_panel() {
    let Some((mut h, area)) = area_harness("open-tabs-old-tiles") else { return };
    wide_window(&mut h);
    let path = h.state().module_path().expect("saved");
    let dir = mg_testkit::scratch_dir("ui-open-tabs-old-tiles");
    h.state_mut().open_tabs_dir = Some(dir.clone());
    // (The record written as the tabs are: the area's.)
    let written = |h: &mut Harness<'_, Moonglow>| {
        let mut found = None;
        for _ in 0..40 {
            h.run_steps(2);
            let files = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path());
            if let Some(f) = files.into_iter().next() {
                found = Some(f);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        found.expect("the record written")
    };
    let file = written(&mut h);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("tile-properties"), "none kept now: {text}");
    // An older record: Tile Properties of tiles 5 and 6 (columns 1 and 2
    // of row 1) in a pane of its own, and one past the area's end.
    let mut record: serde_json::Value = serde_json::from_str(&text).unwrap();
    let pane = serde_json::json!({
        "place": "window",
        "tabs": [format!("tile-properties:{area}:5,6,99")],
        "rect": [900.0, 100.0, 316.0, 600.0],
    });
    record["panes"].as_array_mut().unwrap().push(pane);
    // And one of an area the module no longer has: dropped (not kept and
    // written back for ever, nor taking the other's place).
    let gone = serde_json::json!({ "place": "window", "tabs": ["tile-properties:gone:5"] });
    record["panes"].as_array_mut().unwrap().push(gone);
    let old = serde_json::to_string_pretty(&record).unwrap();
    std::fs::write(&file, old).unwrap();
    // (The header's toggle off: the record shows the panel all the same,
    // as the tile menu's Tile Properties does.)
    h.state_mut().settings.hide_tile_properties = true;
    let errors =
        |app: &Moonglow| app.log.entries.iter().filter(|(l, _)| *l == mg_ui::Level::Error).count();
    let errors_before = errors(h.state());
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while h.state().tile_props.is_none() && std::time::Instant::now() < deadline {
        h.run_steps(2);
    }
    let app = h.state();
    let view = &app.area_views[&area];
    assert!(view.tile_mode, "Select Tiles on");
    assert_eq!(view.tile_selection, [(1, 1), (2, 1)], "the tiles the area has");
    assert_eq!(app.tile_props.as_ref().map(|p| p.tiles.clone()), Some(vec![5, 6]));
    assert!(!app.settings.hide_tile_properties, "the toggle turned on");
    assert!(h.query_by_label("Tile Properties, 2 tiles").is_some(), "the panel's header");
    assert_eq!(errors(app), errors_before, "read without error");
    // Written again: neither old tab kept.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut text = std::fs::read_to_string(&file).unwrap();
    while text.contains("tile-properties") && std::time::Instant::now() < deadline {
        h.run_steps(5);
        std::thread::sleep(std::time::Duration::from_millis(100));
        text = std::fs::read_to_string(&file).unwrap();
    }
    assert!(!text.contains("tile-properties"), "the old tabs not written back: {text}");
}

/// Make Placeables Static: those that lose nothing by it, as one command;
/// one with a variable stays dynamic, and the log says why.
#[test]
fn an_area_s_placeables_are_made_static_together() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("static-placeables") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        // Four chests: plain, Useable, tilted, and with a variable.
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut edits = Vec::new();
        for (index, useable) in [(0, 0), (1, 1), (2, 0), (3, 0)] {
            let at = Placement { position: [10.0 + 5.0 * index as f32, 20.0, 0.0], rotation: 0.0 };
            let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
            for (label, value) in [("Static", 0), ("Useable", useable), ("HasInventory", 0)] {
                item.set(label, mg_gff::Value::Byte(value));
            }
            // (The blueprint's scripts would keep it dynamic.)
            let scripts: Vec<String> = item
                .fields
                .iter()
                .filter(|f| matches!(f.value, mg_gff::Value::ResRef(_)))
                .map(|f| f.label.to_string())
                .filter(|l| l.starts_with("On"))
                .collect();
            for label in scripts {
                item.set(&label, mg_gff::Value::resref(ResRef::EMPTY));
            }
            item.set("Conversation", mg_gff::Value::resref(ResRef::EMPTY));
            item.set("AnimationState", mg_gff::Value::Byte(0));
            item.set("TrapFlag", mg_gff::Value::Byte(0));
            item.set("Tag", mg_gff::Value::String(format!("CHEST_{index}").into_bytes()));
            if index == 3 {
                let mut v = mg_gff::Struct::new(0);
                v.set("Name", mg_gff::Value::String(b"tdod_lore".to_vec()));
                v.set("Type", mg_gff::Value::Dword(3));
                v.set("Value", mg_gff::Value::String(b"stone".to_vec()));
                item.set("VarTable", mg_gff::Value::List(vec![v]));
            } else {
                item.remove("VarTable");
            }
            edits.push(mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: "Placeable List".into(),
                index,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let s = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[2].clone();
        let game = h.state().game.as_deref().unwrap();
        let o = mg_area::AreaObject::read(game, mg_area::ObjectKind::Placeable, 2, &s);
        let tilt = mg_area::VisualTransform { rotate: glam::Vec3::X * 20.0, ..Default::default() };
        let edits = mg_area::edit::visual_transform_edits(git_key, &o, &s, tilt);
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tilt", edits)));
    }
    h.run_steps(3);
    let fixed = |h: &mut Harness<'_, Moonglow>| -> Vec<i64> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let list = git.root.list("Placeable List").unwrap();
        list.iter().map(|p| p.integer("Static").unwrap()).collect()
    };
    assert_eq!(fixed(&mut h), [0, 0, 0, 0]);
    h.state_mut().actions.push(mg_ui::Action::StaticPlaceables(vec![area]));
    h.run_steps(3);
    assert_eq!(fixed(&mut h), [1, 0, 0, 0], "the Useable, tilted and noted ones stay dynamic");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Make Placeables Static"));
    let entries = &h.state().log.entries;
    let said = &entries[entries.len() - 2].1;
    assert!(said.starts_with("Made 1 placeable static in 1 area"), "{said}");
    assert!(said.contains("1 Useable, 1 with a visual transform"), "{said}");
    assert!(said.contains("1 with variables"), "{said}");
    let why = &entries.last().unwrap().1;
    assert_eq!(why, &format!("Left dynamic: CHEST_3 in {area}: it has the variable tdod_lore"));
    // A project that names its own variables: this one isn't.
    let p = |g: &[&str]| mg_module::project_file::Patterns::new(g).unwrap();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(fixed(&mut h), [0, 0, 0, 0], "one undo");
    h.state_mut().ws.as_mut().unwrap().module.project_file.make_static.keep_variables = p(&["x_*"]);
    h.state_mut().actions.push(mg_ui::Action::StaticPlaceables(vec![area]));
    h.run_steps(3);
    assert_eq!(fixed(&mut h), [1, 0, 0, 1]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    h.state_mut().ws.as_mut().unwrap().module.project_file = Default::default();

    // And back, every one at once.
    h.state_mut().actions.push(mg_ui::Action::StaticPlaceables(vec![area]));
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::DynamicPlaceables(vec![area]));
    h.run_steps(3);
    assert_eq!(fixed(&mut h), [0, 0, 0, 0]);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Make Placeables Dynamic"));
    assert_eq!(h.state().log.entries.last().unwrap().1, "Made 1 placeable dynamic in 1 area");
}

/// Adjust Location's Visual Transforms (xtul's mirror: Scale 0.46, X
/// Rotation -50.8): Apply writes them and keeps the window open, OK writes
/// what changed since and closes it, each one step to undo; a pasted copy
/// has them too; saved, the module reopened shows them again in the
/// window, and the area view keeps the model upright (X Rotation turns it
/// about its upright axis, as the game does). A static placeable is
/// offered none, and the window says why and that its file's transform
/// is not drawn.
#[test]
fn adjust_location_s_visual_transforms_are_saved_and_reopened() {
    use glam::Vec3;
    use mg_area::{ObjectKind, VisualTransform};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("visual-saved") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let mirror = VisualTransform {
        scale: Vec3::splat(0.46),
        rotate: Vec3::new(-50.8, 0.0, 0.0),
        translate: Vec3::ZERO,
    };
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut edits = Vec::new();
        // (Inserted at 0 each: the dynamic one ends first.)
        for (x, fixed) in [(28.0, 1), (12.0, 0)] {
            let at = Placement { position: [x, 30.0, 0.0], rotation: 1.5643 };
            let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
            item.set("Static", mg_gff::Value::Byte(fixed));
            if fixed == 1 {
                item.set("VisTransformList", mg_area::edit::visual_transform_list(mirror));
            }
            edits.push(mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: "Placeable List".into(),
                index: 0,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let visual = |h: &mut Harness<'_, Moonglow>, index: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        VisualTransform::read(
            &ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[index],
        )
    };
    let open = |h: &mut Harness<'_, Moonglow>, at: Vec3| {
        let at = screen(h, area, at + Vec3::Z * 0.3);
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
        h.get_by_label("Adjust Location…").click();
        h.run_steps(3);
    };
    let dynamic = Vec3::new(12.0, 30.0, 0.0);
    open(&mut h, dynamic);
    assert!(h.query_by_label("Visual Transforms").is_some());
    let a = h.state_mut().adjust.as_mut().expect("the window");
    assert_eq!(a.objects, [(ObjectKind::Placeable, 0)]);
    a.visual = mirror;
    a.visual_changed = mg_ui::area_tools::VisualChanged::all();
    h.get_by_label("Apply").click();
    h.run_steps(3);
    assert_eq!(visual(&mut h, 0), Some(mirror), "Apply wrote it");
    assert!(h.state().adjust.is_some(), "Apply keeps the window open");
    // Then the scale alone, and OK.
    let a = h.state_mut().adjust.as_mut().unwrap();
    a.visual.scale = Vec3::splat(0.5);
    a.visual_changed.scale = true;
    h.get_by_label("OK").click();
    h.run_steps(3);
    let half = VisualTransform { scale: Vec3::splat(0.5), ..mirror };
    assert_eq!(visual(&mut h, 0), Some(half), "OK wrote it");
    assert!(h.state().adjust.is_none());
    // Each a step to undo.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(visual(&mut h, 0), Some(mirror));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(visual(&mut h, 0), None);
    for _ in 0..2 {
        h.state_mut().actions.push(mg_ui::Action::Redo);
        h.run_steps(3);
    }
    assert_eq!(visual(&mut h, 0), Some(half));
    // Drawn upright: X Rotation turns the model about its upright axis.
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let o = model.object(ObjectKind::Placeable, 0).unwrap();
    let up = o.model_transform().transform_vector3(Vec3::Z);
    assert!((up - Vec3::Z * 0.5).length() < 1e-4, "upright, half size: {up}");
    // Copied and pasted: the copy has it too.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    h.hover_at(screen(&h, area, Vec3::new(20.0, 25.0, 0.0)));
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    let over = screen(&h, area, Vec3::new(20.0, 25.0, 0.0));
    h.hover_at(over);
    press(&h, over, true, egui::Modifiers::NONE);
    press(&h, over, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paste"));
    assert_eq!(visual(&mut h, 2), Some(half), "the pasted copy's");

    // Saved, and the module opened again: the window shows them.
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    let path =
        h.state().ws.as_ref().unwrap().module.location.as_ref().unwrap().path().to_path_buf();
    let m = mg_module::Module::open(&path).unwrap();
    let git = m.gff(&git_key).unwrap().unwrap();
    let saved = &git.root.list("Placeable List").unwrap()[0];
    assert_eq!(VisualTransform::read(saved), Some(half), "in the saved module");
    h.state_mut().open_module(&path);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    h.run_steps(3);
    open(&mut h, dynamic);
    assert_eq!(h.state().adjust.as_ref().expect("the window").visual, half);
    h.get_by_label("Cancel").click();
    h.run_steps(2);

    // The static one: none offered, and why.
    open(&mut h, Vec3::new(28.0, 30.0, 0.0));
    assert!(h.query_by_label("Visual Transforms").is_none());
    let note = mg_ui::area_tools::static_note(h.state().adjust.as_ref().unwrap()).unwrap();
    assert!(note.starts_with("This placeable is static"), "{note}");
    assert!(note.contains("which the game doesn't draw"), "{note}");
    assert!(h.query_by_label(&note).is_some(), "the window says so");
    if let Some(dir) = shot_dir("ui-adjust-static") {
        let img = h.render().expect("render");
        img.save(dir.join("window.png")).unwrap();
    }
    h.get_by_label("Cancel").click();
    h.run_steps(2);
    assert_eq!(visual(&mut h, 1), Some(mirror), "its file's transform is kept");
}

/// A file whose `ScaleY` and `ScaleZ` differ from its `ScaleX` (xtul's
/// report: set by hand, or by another tool): Adjust Location's Scale
/// shows `ScaleX`, which the game scales by, and the window says the
/// other two are kept until Scale is changed. A turn alone keeps them;
/// Scale changed writes the three alike, and the note goes.
#[test]
fn adjust_location_says_an_uneven_scale_is_kept() {
    use glam::Vec3;
    use mg_area::VisualTransform;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("visual-uneven") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let uneven = VisualTransform {
        scale: Vec3::new(0.5, 1.5, 1.0),
        rotate: Vec3::ZERO,
        translate: Vec3::ZERO,
    };
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        item.set("Static", mg_gff::Value::Byte(0));
        item.set("VisTransformList", mg_area::edit::visual_transform_list(uneven));
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    let visual = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        VisualTransform::read(&ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[0])
    };
    let at = screen(&h, area, Vec3::new(12.0, 30.0, 0.3));
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    let note = mg_ui::area_tools::scale_note(h.state().adjust.as_ref().unwrap()).expect("a note");
    assert!(note.starts_with("Its file has ScaleX 0.5, ScaleY 1.5 and ScaleZ 1"), "{note}");
    assert!(h.query_by_label(&note).is_some(), "the window says so");
    let dir = shot_dir("ui-adjust-uneven");
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("noted.png")).unwrap();
    }
    // A turn alone: ScaleY and ScaleZ kept.
    let a = h.state_mut().adjust.as_mut().unwrap();
    a.visual.rotate.x = 30.0;
    a.visual_changed.rotate[0] = true;
    h.get_by_label("Apply").click();
    h.run_steps(3);
    let turned = VisualTransform { rotate: Vec3::new(30.0, 0.0, 0.0), ..uneven };
    assert_eq!(visual(&mut h), Some(turned));
    // Scale changed (dragged): the three alike, and no note.
    let scale =
        label_nodes(&h, "Scale").next().unwrap().rect().right_center() + egui::vec2(40.0, 0.0);
    drag(&mut h, scale, scale + egui::vec2(10.0, 0.0));
    h.run_steps(2);
    assert!(h.query_by_label(&note).is_none(), "the note goes");
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("scaled.png")).unwrap();
    }
    h.get_by_label("OK").click();
    h.run_steps(3);
    let v = visual(&mut h).unwrap();
    assert!(v.scale.x != 0.5 && v.scale == Vec3::splat(v.scale.x), "{v:?}");
}

/// Adjust Location shows what an object's visual transforms have beside
/// what it sets (xtul's report): its animation speed, set here too, a
/// lerp in progress (a script's, as the engine saves it) and another
/// scope's transform. A speed set alone keeps the lerp; the notes say
/// what is kept. Picture: `target/test-output/ui-adjust-kept/noted.png`.
#[test]
fn adjust_location_shows_speed_lerps_and_other_scopes() {
    use glam::Vec3;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("adjust-kept") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let axis = |v: f32| {
        let mut a = mg_gff::Struct::new(0);
        a.set("TimerType", mg_gff::Value::Int(0));
        a.set("ValueTo", mg_gff::Value::Float(v));
        a.set("LerpType", mg_gff::Value::Int(0));
        a
    };
    // As the engine saved one (`the_engine_keeps_part_scopes_animation_speed_and_lerps`).
    let mut lerp = axis(90.0);
    lerp.set("TimerType", mg_gff::Value::Int(1));
    lerp.set("LerpType", mg_gff::Value::Int(1));
    lerp.set("ValueFrom", mg_gff::Value::Float(0.0));
    lerp.set("LerpProgress", mg_gff::Value::Float(0.25));
    lerp.set("LerpDuration", mg_gff::Value::Float(60.0));
    lerp.set("BehaviorFlags", mg_gff::Value::Int(0));
    lerp.set("RepeatsRemaining", mg_gff::Value::Int(0));
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        item.set("Static", mg_gff::Value::Byte(0));
        let mg_gff::Value::List(mut list) =
            mg_area::edit::visual_transform_list(Default::default())
        else {
            unreachable!()
        };
        list[0].set("AnimationSpeed", mg_gff::Value::Struct(axis(2.0)));
        list[0].set("RotateX", mg_gff::Value::Struct(lerp.clone()));
        let mut other = list[0].clone();
        other.set("Scope", mg_gff::Value::Int(7));
        other.set("ScaleX", mg_gff::Value::Struct(axis(3.0)));
        other.set("RotateX", mg_gff::Value::Struct(axis(0.0)));
        list.push(other);
        item.set("VisTransformList", mg_gff::Value::List(list));
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    let entry = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let chest = &ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[0];
        chest.list("VisTransformList").unwrap()[0].clone()
    };
    let at = screen(&h, area, Vec3::new(12.0, 30.0, 0.3));
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    let a = h.state().adjust.clone().unwrap();
    assert_eq!(a.speed, 2.0);
    assert_eq!(a.visual.rotate.x, 90.0, "the lerp's end");
    assert_eq!(a.kept.len(), 2, "{:?}", a.kept);
    assert!(a.kept[0].starts_with("Its X rotation is changing"), "{}", a.kept[0]);
    assert!(a.kept[0].contains("from 0 to 90 over 60 s, 25% along"), "{}", a.kept[0]);
    assert!(
        a.kept[1].starts_with("Its scope 7 has a visual transform of its own (scale 3"),
        "{}",
        a.kept[1]
    );
    for note in &a.kept {
        assert!(h.query_by_label(note).is_some(), "the window says so: {note}");
    }
    h.get_by_label("Animation speed");
    if let Some(dir) = shot_dir("ui-adjust-kept") {
        let _ = std::fs::remove_file(dir.join("noted.png"));
        h.render().expect("render").save(dir.join("noted.png")).unwrap();
    }
    // The speed alone: set, the lerp kept.
    let a = h.state_mut().adjust.as_mut().unwrap();
    a.speed = 0.5;
    a.speed_changed = true;
    h.get_by_label("OK").click();
    h.run_steps(3);
    let e = entry(&mut h);
    assert_eq!(e.child("AnimationSpeed").and_then(|x| x.float("ValueTo")), Some(0.5));
    assert_eq!(e.child("RotateX"), Some(&lerp), "the lerp kept");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Adjust Location"));
}

/// Placed objects edited together have their pages of lists, as several
/// blueprints have (`docs/lists-together-proposal.md`): an item pasted
/// into their Inventory goes to each, as a whole item at its own place,
/// in one step. A field is set on each.
#[test]
fn placed_objects_edited_together_have_their_lists_edited_on_each() {
    use mg_module::instances::{Placement, Placing, instance};
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let mut chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        chest.set("HasInventory", mg_gff::Value::Byte(1));
        chest.set("Static", mg_gff::Value::Byte(0));
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let chests: Vec<_> = [12.0, 28.0]
            .map(|x| {
                let at = Placement { position: [x, 30.0, 0.0], rotation: 0.0 };
                instance(&placing, ResType::UTP, &chest, at, &[]).unwrap()
            })
            .into();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(chests));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("together-lists", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let git_key = ResKey::new(area, ResType::GIT);
    let paths: Vec<_> =
        (0..2).map(|i| mg_edit::GffPath::root().item("Placeable List", i)).collect();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::instances(area, paths)));
    h.run_steps(4);
    assert!(h.query_by_label("Basic").is_some(), "the window is open");
    assert!(h.query_by_label_contains("at a time").is_none());
    assert!(!h.get_by_label("Inventory…").accesskit_node().is_disabled());
    h.get_by_label("Plot").click();
    h.run_steps(3);
    let chests = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec()
    };
    let list = chests(&mut h);
    assert_eq!(list.iter().map(|p| p.integer("Plot")).collect::<Vec<_>>(), [Some(1); 2]);
    // The Inventory page: a longsword pasted goes into both, whole.
    h.get_by_label("Inventory…").click();
    h.run_steps(3);
    let mut sword = mg_gff::Struct::new(0);
    sword.set("InventoryRes", mg_gff::Value::resref(ResRef::from_str("nw_wswls001").unwrap()));
    h.state_mut().item_clip = vec![sword];
    h.run_steps(2);
    h.get_by_label("Paste").click();
    h.run_steps(4);
    for chest in chests(&mut h) {
        let items = chest.list("ItemList").unwrap_or(&[]).to_vec();
        assert_eq!(items.len(), 1);
        assert!(items[0].integer("BaseItem").is_some(), "a whole item, as a placed one holds");
        assert_eq!(
            items[0].resref("TemplateResRef").map(|r| r.to_string()).as_deref(),
            Some("nw_wswls001")
        );
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Add item"));
}

/// Static ticked in the Properties of two placed placeables edited
/// together takes their visual transforms off, as Aurora does: one step,
/// which Undo takes back, transforms and all. Unticked, none comes back.
#[test]
fn static_ticked_takes_the_visual_transform_off() {
    use mg_area::VisualTransform;
    use mg_module::instances::{Placement, Placing, instance};
    let tilted = VisualTransform {
        scale: glam::Vec3::splat(0.46),
        rotate: glam::Vec3::new(-50.8, 10.0, 0.0),
        translate: glam::Vec3::ZERO,
    };
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let chests: Vec<_> = [12.0, 28.0]
            .map(|x| {
                let at = Placement { position: [x, 30.0, 0.0], rotation: 0.0 };
                let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
                item.set("Static", mg_gff::Value::Byte(0));
                item.set("VisTransformList", mg_area::edit::visual_transform_list(tilted));
                item
            })
            .into();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(chests));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("static-ticked", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let git_key = ResKey::new(area, ResType::GIT);
    let chests = |h: &mut Harness<'_, Moonglow>| -> Vec<(Option<i64>, Option<VisualTransform>)> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let list = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
        list.iter().map(|p| (p.integer("Static"), VisualTransform::read(p))).collect()
    };
    let paths =
        (0..2).map(|i| mg_edit::GffPath::root().item("Placeable List", i)).collect::<Vec<_>>();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::instances(area, paths)));
    h.run_steps(4);
    let before = chests(&mut h);
    assert_eq!(before, [(Some(0), Some(tilted)); 2]);
    h.get_by_label("Static").click();
    h.run_steps(3);
    assert_eq!(chests(&mut h), [(Some(1), None); 2], "static, and their transforms gone");
    if let Some(dir) = shot_dir("ui-static-ticked") {
        let img = h.render().expect("render");
        img.save(dir.join("properties.png")).unwrap();
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Static"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(chests(&mut h), before, "one undo: dynamic and tilted again");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run_steps(3);
    h.get_by_label("Static").click();
    h.run_steps(3);
    assert_eq!(chests(&mut h), [(Some(0), None); 2], "unticked: no transform comes back");
}

/// From straight above, where a tilt ring is seen edge-on and the up arrow
/// end on, both are still led, by the pointer's travel on screen. Adjust
/// Location offers a static placeable no visual transform. The Lighting
/// switch is kept in the settings.
#[test]
fn rings_and_arrows_are_led_from_straight_above() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("from-above") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut edits = Vec::new();
        for (x, y, fixed) in [(28.0, 30.0, 1), (12.0, 30.0, 0)] {
            let at = Placement { position: [x, y, 0.0], rotation: 0.0 };
            let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
            item.set("Static", mg_gff::Value::Byte(fixed));
            edits.push(mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: "Placeable List".into(),
                index: 0,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let chest = |h: &mut Harness<'_, Moonglow>, index: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[index].clone()
    };
    let adjust = |h: &mut Harness<'_, Moonglow>, at: Vec3| -> bool {
        let at = screen(h, area, at + Vec3::Z * 0.3);
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
        h.get_by_label("Adjust Location…").click();
        h.run_steps(3);
        let offered = h.query_by_label("Visual Transforms").is_some();
        h.get_by_label("Cancel").click();
        h.run_steps(2);
        offered
    };
    assert!(!adjust(&mut h, Vec3::new(28.0, 30.0, 0.0)), "a static placeable has none");
    let pivot = Vec3::new(12.0, 30.0, 0.0);
    assert!(adjust(&mut h, pivot), "a dynamic one has");
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Placeable, 0)]);

    // Shift + the arrow or ring at `from`, led to `to`.
    let lead = |h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2| {
        let shift = egui::Modifiers::SHIFT;
        let left = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: shift,
        };
        h.event(egui::Event::ModifiersChanged(shift));
        h.hover_at(from);
        h.run_steps(1);
        h.event(left(from, true));
        for k in 1..=5 {
            h.hover_at(from + (to - from) * (k as f32 / 5.0));
        }
        h.run_steps(1);
        h.event(left(to, false));
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(3);
    };
    // The camera looks straight down, as the view opens.
    let radius = h.state().area_views[&area].handle_radius_at(pivot).unwrap();

    // The up arrow, end on: up the screen raises the chest.
    let head = screen(&h, area, pivot + Vec3::Z * radius * 1.45);
    lead(&mut h, head, head + egui::vec2(0.0, -40.0));
    let z = chest(&mut h, 0).float("Z").unwrap();
    assert!(z > 0.05, "raised to {z}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Raise"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);

    // The ring about X, edge-on (a line north and south over the chest):
    // led along that line, it tilts the model: Y Rotation, which the game
    // tips a model about its X with.
    let ring = |a: f32| pivot + Vec3::new(0.0, a.cos(), a.sin()) * radius;
    let (from, to) = (screen(&h, area, ring(1.05)), screen(&h, area, ring(0.52)));
    lead(&mut h, from, to);
    let tilted = mg_area::VisualTransform::read(&chest(&mut h, 0)).expect("a visual transform");
    assert!((-40.0..-10.0).contains(&tilted.rotate.y), "tilted {:?}", tilted.rotate);
    assert_eq!((tilted.rotate.x, tilted.rotate.z), (0.0, 0.0));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tilt"));

    // Lighting, switched off, stays off for views opened later.
    assert!(!h.state().settings.unlit_areas);
    area_click(&mut h, "Use Area Lighting");
    h.run_steps(2);
    assert!(h.state().settings.unlit_areas);
}

/// A selected encounter's spawn points: the tip of a point's arrow, led
/// round, turns the way what spawns there faces.
#[test]
fn a_spawn_point_s_arrow_turns_its_facing() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("spawn-facing") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("nw_giantevil", ResType::UTE).unwrap();
        let blueprint = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let outline = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]];
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let mut enc = instance(&placing, ResType::UTE, &blueprint, at, &outline).unwrap();
        let mut point = mg_gff::Struct::new(2);
        for (label, v) in [("X", 12.0), ("Y", 30.0), ("Z", 0.0), ("Orientation", 0.0)] {
            point.set(label, mg_gff::Value::Float(v));
        }
        enc.set("SpawnPointList", mg_gff::Value::List(vec![point]));
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Encounter List".into(),
            index: 0,
            item: enc,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Encounter, 0)];
    h.run_steps(2);
    let facing = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let enc = &git.root.list("Encounter List").unwrap()[0];
        enc.list("SpawnPointList").unwrap()[0].float("Orientation").unwrap()
    };
    let at = Vec3::new(12.0, 30.0, 0.1);
    let tip = |a: f32| at + Vec3::new(a.cos(), a.sin(), 0.0);
    let none = egui::Modifiers::NONE;
    let from = screen(&h, area, tip(0.0));
    h.hover_at(from);
    h.run_steps(1);
    press(&h, from, true, none);
    let mut to = from;
    for k in 1..=6 {
        to = screen(&h, area, tip(std::f32::consts::FRAC_PI_2 * k as f32 / 6.0));
        h.hover_at(to);
    }
    h.run_steps(1);
    press(&h, to, false, none);
    h.run_steps(3);
    let turned = facing(&mut h);
    assert!((turned - std::f32::consts::FRAC_PI_2).abs() < 0.03, "faces {turned}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Turn Spawn Point"));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Encounter, 0)]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(facing(&mut h), 0.0, "one undo");
    // The foot of its post, led over the ground, moves the point alone.
    let place = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let enc = &git.root.list("Encounter List").unwrap()[0];
        let p = &enc.list("SpawnPointList").unwrap()[0];
        let outline = enc.float("XPosition").unwrap();
        (p.float("X").unwrap(), p.float("Y").unwrap(), outline)
    };
    let foot = screen(&h, area, Vec3::new(12.0, 30.0, 0.0));
    h.hover_at(foot);
    h.run_steps(1);
    press(&h, foot, true, none);
    let mut to = foot;
    for k in 1..=6 {
        to = screen(&h, area, Vec3::new(12.0 + 0.4 * k as f32, 30.0 - 0.2 * k as f32, 0.0));
        h.hover_at(to);
        h.run_steps(1);
    }
    press(&h, to, false, none);
    h.run_steps(3);
    let (x, y, encounter) = place(&mut h);
    assert!((x - 14.4).abs() < 0.2 && (y - 28.8).abs() < 0.2, "moved to {x}, {y}");
    assert_eq!(encounter, 12.0, "the encounter stays");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move Spawn Point"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(place(&mut h), (12.0, 30.0, 12.0), "one undo");
    // G on an encounter raised off the ground brings it down, its lowest
    // corner onto the ground there.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Raise",
        vec![mg_edit::Edit::SetField {
            key: git_key,
            path: mg_edit::GffPath::root().item("Encounter List", 0),
            label: "ZPosition".into(),
            value: Some(mg_gff::Value::Float(3.0)),
        }],
    )));
    h.run_steps(2);
    let inside = screen(&h, area, Vec3::new(10.5, 31.5, 0.0));
    h.hover_at(inside);
    h.run_steps(1);
    h.key_press(egui::Key::G);
    h.run_steps(2);
    let z = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("Encounter List").unwrap()[0].float("ZPosition").unwrap()
    };
    assert!(z.abs() < 0.5, "on the ground: {z}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Drop to Ground"));
}

/// The area's menu sets the module's start location where it was opened.
#[test]
fn the_start_location_is_set_from_the_area_s_menu() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("set-start") else { return };
    let entry = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let info = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap().root.clone();
        let f = |label: &str| info.float(label).unwrap();
        (info.resref("Mod_Entry_Area").unwrap(), f("Mod_Entry_X"), f("Mod_Entry_Y"))
    };
    let (_, x0, y0) = entry(&mut h);
    let at = screen(&h, area, Vec3::new(12.0, 31.0, 0.0));
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Set Start Location Here").click();
    h.run_steps(3);
    let (in_area, x, y) = entry(&mut h);
    assert_eq!(in_area, area);
    assert!((x - 12.0).abs() < 0.1 && (y - 31.0).abs() < 0.1, "at {x}, {y}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Set Start Location"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    let (_, x, y) = entry(&mut h);
    assert_eq!((x, y), (x0, y0), "one undo");
}

/// The start location's marker is dragged by its ring and turned by its
/// arrow's tip.
#[test]
fn the_start_location_is_dragged_and_turned_in_the_view() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("drag-start") else { return };
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    {
        let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
            key: ifo,
            path: mg_edit::GffPath::root(),
            label: label.into(),
            value: Some(value),
        };
        let edits = vec![
            set("Mod_Entry_Area", mg_gff::Value::resref(area)),
            set("Mod_Entry_X", mg_gff::Value::Float(12.0)),
            set("Mod_Entry_Y", mg_gff::Value::Float(31.0)),
            set("Mod_Entry_Dir_X", mg_gff::Value::Float(1.0)),
            set("Mod_Entry_Dir_Y", mg_gff::Value::Float(0.0)),
        ];
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let entry = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let r = ws.doc(&ifo).unwrap().root.clone();
        let f = |label: &str| r.float(label).unwrap();
        (f("Mod_Entry_X"), f("Mod_Entry_Y"), f("Mod_Entry_Dir_Y").atan2(f("Mod_Entry_Dir_X")))
    };
    let none = egui::Modifiers::NONE;
    let drag = |h: &mut Harness<'_, Moonglow>, path: &[Vec3]| {
        let from = screen(h, area, path[0]);
        h.hover_at(from);
        h.run_steps(1);
        press(h, from, true, none);
        let mut to = from;
        for p in &path[1..] {
            to = screen(h, area, *p);
            h.hover_at(to);
            h.run_steps(1);
        }
        press(h, to, false, none);
        h.run_steps(3);
    };
    // By the ring's west side, four meters east and north.
    let west = Vec3::new(11.0, 31.0, 0.0);
    let steps: Vec<Vec3> = (0..=4).map(|k| west + Vec3::new(k as f32, k as f32, 0.0)).collect();
    drag(&mut h, &steps);
    let (x, y, facing) = entry(&mut h);
    assert!((x - 16.0).abs() < 0.15 && (y - 35.0).abs() < 0.15, "moved to {x}, {y}");
    assert!(facing.abs() < 1e-3, "faces as it did: {facing}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move Start Location"));
    assert!(h.state().area_views[&area].start_selected, "held, it is selected");
    // A click on the ground lets it go; one on its ring selects it.
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let pos = screen(h, area, p);
        h.hover_at(pos);
        h.run_steps(1);
        press(h, pos, true, none);
        press(h, pos, false, none);
        h.run_steps(2);
    };
    click(&mut h, Vec3::new(x + 6.0, y, 0.0));
    assert!(!h.state().area_views[&area].start_selected);
    click(&mut h, Vec3::new(x - 1.0, y, 0.0));
    assert!(h.state().area_views[&area].start_selected, "selected by a click");
    assert_eq!(entry(&mut h).0, x, "a click moves nothing");
    // By the arrow's tip, a quarter turn to the north (it is selected).
    let middle = Vec3::new(x, y, 0.0);
    let tip = |a: f32| middle + Vec3::new(a.cos(), a.sin(), 0.0) * 0.75;
    let round: Vec<Vec3> =
        (0..=6).map(|k| tip(std::f32::consts::FRAC_PI_2 * k as f32 / 6.0)).collect();
    drag(&mut h, &round);
    let (x1, y1, facing) = entry(&mut h);
    assert_eq!((x1, y1), (x, y), "turned where it is");
    assert!((facing - std::f32::consts::FRAC_PI_2).abs() < 0.05, "faces {facing}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Turn Start Location"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(entry(&mut h).2.abs() < 1e-3, "one undo");
    // With the marker hidden, there is nothing to take hold of.
    h.state_mut().area_views.get_mut(&area).unwrap().show_start = false;
    h.run_steps(2);
    let steps: Vec<Vec3> = (0..=4).map(|k| Vec3::new(15.0 + k as f32, 35.0, 0.0)).collect();
    drag(&mut h, &steps);
    assert_eq!(entry(&mut h).0, x, "not moved");
}

/// The palette's Start Location (Aurora's Paint Start Location): chosen,
/// the start location's marker follows the pointer over the view, and a
/// click puts the module's start location there, in this area, and lets
/// it go; Escape puts it down unplaced. Picture:
/// `target/test-output/ui-area-start-palette/placing.png`.
#[test]
fn the_palette_s_start_location_is_placed_with_a_click() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("start-palette") else { return };
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let entry = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let r = ws.doc(&ifo).unwrap().root.clone();
        let f = |label: &str| r.float(label).unwrap();
        (r.resref("Mod_Entry_Area").unwrap(), f("Mod_Entry_X"), f("Mod_Entry_Y"))
    };
    let was = entry(&mut h);
    palette_type(&mut h, "Start Location");
    h.run_steps(3);
    assert!(h.state().palette.start && h.state().palette.placing_start);
    assert!(h.query_by_label("Place the Start Location").is_some());
    // Escape over the view: put down, nothing set.
    let at = screen(&h, area, Vec3::new(14.0, 26.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().palette.placing_start);
    assert_eq!(entry(&mut h), was);
    // Again, and a click.
    h.get_by_label("Place the Start Location").click();
    h.run_steps(2);
    h.hover_at(at);
    h.run_steps(3);
    if let Some(dir) = shot_dir("ui-area-start-palette") {
        h.render().expect("render").save(dir.join("placing.png")).unwrap();
    }
    click_pos(&h, at);
    h.run_steps(3);
    let (in_area, x, y) = entry(&mut h);
    assert_eq!(in_area, area);
    assert!((x - 14.0).abs() < 0.1 && (y - 26.0).abs() < 0.1, "at {x}, {y}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Set Start Location"));
    assert!(!h.state().palette.placing_start, "let go once placed");
    assert!(h.state().area_views[&area].start_selected, "and selected");
}

/// The start location's marker, selected, takes what an object does: Q
/// and E turn it, and its menu's Adjust Location sets its position and
/// bearing; the pointer is a hand over it.
#[test]
fn the_selected_start_location_takes_the_keys_and_adjust_location() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("keys-start") else { return };
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    {
        let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
            key: ifo,
            path: mg_edit::GffPath::root(),
            label: label.into(),
            value: Some(value),
        };
        let edits = vec![
            set("Mod_Entry_Area", mg_gff::Value::resref(area)),
            set("Mod_Entry_X", mg_gff::Value::Float(12.0)),
            set("Mod_Entry_Y", mg_gff::Value::Float(31.0)),
            set("Mod_Entry_Dir_X", mg_gff::Value::Float(1.0)),
            set("Mod_Entry_Dir_Y", mg_gff::Value::Float(0.0)),
        ];
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let entry = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let r = ws.doc(&ifo).unwrap().root.clone();
        let f = |label: &str| r.float(label).unwrap();
        (f("Mod_Entry_X"), f("Mod_Entry_Y"), f("Mod_Entry_Dir_Y").atan2(f("Mod_Entry_Dir_X")))
    };
    let cursor = |h: &Harness<'_, Moonglow>| h.output().platform_output.cursor_icon;
    // A hand over its ring, none beside it.
    let ring = screen(&h, area, Vec3::new(11.0, 31.0, 0.0));
    h.hover_at(screen(&h, area, Vec3::new(18.0, 31.0, 0.0)));
    h.run_steps(2);
    assert_eq!(cursor(&h), egui::CursorIcon::Default);
    h.hover_at(ring);
    h.run_steps(2);
    assert_eq!(cursor(&h), egui::CursorIcon::Grab);
    // Selected by a click; Q turns it by the snapping angle (15° when
    // free), E back.
    click_pos(&h, ring);
    h.run_steps(2);
    assert!(h.state().area_views[&area].start_selected);
    h.key_press(egui::Key::Q);
    h.run_steps(2);
    let (_, _, facing) = entry(&mut h);
    assert!((facing - 15f32.to_radians()).abs() < 1e-3, "turned to {}", facing.to_degrees());
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Turn Start Location"));
    h.key_press(egui::Key::E);
    h.run_steps(2);
    assert!(entry(&mut h).2.abs() < 1e-3);
    // Its menu (a right click on it) has Adjust Location, for it: its
    // bearing as an object's (facing east is 270°).
    h.hover_at(ring);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: ring,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    let adjust = h.state().adjust.clone().expect("the window");
    assert!(adjust.start && adjust.objects.is_empty());
    assert!((adjust.bearing - 270.0).abs() < 1e-3, "bearing {}", adjust.bearing);
    assert!(h.query_by_label("The module's start location").is_some());
    // X to 20, the bearing to 0 (north), and OK.
    let mut a = adjust;
    (a.position.x, a.bearing, a.changed) = (20.0, 0.0, [true, false, false, true]);
    h.state_mut().adjust = Some(a);
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    let (x, y, facing) = entry(&mut h);
    assert!((x - 20.0).abs() < 1e-3 && (y - 31.0).abs() < 1e-3, "at {x}, {y}");
    assert!((facing - std::f32::consts::FRAC_PI_2).abs() < 1e-3, "faces {facing}");
    assert!(h.state().adjust.is_none());
    // Hiding a selected start also releases it. Neither key can turn
    // the invisible marker, even if the pointer stays over the view.
    assert!(h.state().area_views[&area].start_selected);
    area_tool(&mut h, "Show Start Location").click();
    h.run_steps(3);
    close_area_popover(&mut h);
    h.hover_at(ring);
    h.run_steps(2);
    assert!(!h.state().area_views[&area].show_start);
    if let Some(dir) = shot_dir("ui-hidden-start") {
        h.render().unwrap().save(dir.join("hidden.png")).unwrap();
    }
    for key in [egui::Key::Q, egui::Key::E] {
        h.key_press(key);
        h.run_steps(2);
        assert_eq!(entry(&mut h), (x, y, facing));
    }
    assert!(!h.state().area_views[&area].start_selected);
}

/// What the area view's toolbar hides stays hidden in every area view,
/// as in Aurora (a builder's report): in the other open ones, and in one
/// opened later; not in the next run, as Aurora shows every kind again
/// when it starts.
#[test]
fn what_the_area_toolbar_hides_is_hidden_in_every_area() {
    use mg_area::ObjectKind;
    use mg_module::new::{AreaSpec, add_area};
    let Some((mut h, first)) = area_harness("shown-together") else { return };
    let second = {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let spec = AreaSpec {
            name: "Second".into(),
            tileset: ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        let ws = app.ws.as_mut().unwrap();
        add_area(&mut ws.module, &game, &spec, &mut fastrand::Rng::with_seed(9)).unwrap()
    };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(second)));
    h.run_steps(3);
    let shown = |h: &Harness<'_, Moonglow>, area: ResRef, kind: ObjectKind| {
        h.state().area_views[&area].show[kind.index()]
    };
    assert!(shown(&h, first, ObjectKind::Trigger) && shown(&h, second, ObjectKind::Trigger));
    area_click(&mut h, "Show Triggers");
    h.run_steps(2);
    assert!(!shown(&h, second, ObjectKind::Trigger), "hidden where it was clicked");
    assert!(!shown(&h, first, ObjectKind::Trigger), "and in the other open area");
    assert!(shown(&h, first, ObjectKind::Encounter), "the rest shown");
    assert_eq!(h.state().settings.hidden_in_areas, ["Triggers"]);
    // Not kept for the next run.
    let saved = serde_json::to_string(&h.state().settings).unwrap();
    let next: mg_ui::settings::Settings = serde_json::from_str(&saved).unwrap();
    assert!(next.hidden_in_areas.is_empty(), "the next run shows every kind");
    // An area view made anew (closed and opened again) hides them too.
    h.state_mut().area_views.remove(&first);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(first)));
    h.run_steps(3);
    assert!(!shown(&h, first, ObjectKind::Trigger));
    // Show All: everywhere, and nothing kept hidden.
    area_click(&mut h, "Show All");
    h.run_steps(2);
    assert!(shown(&h, first, ObjectKind::Trigger) && shown(&h, second, ObjectKind::Trigger));
    assert!(h.state().settings.hidden_in_areas.is_empty());
}

/// Delete with a text field holding the keyboard is the field's: the
/// selected objects of the area under the pointer are not deleted too (a
/// code review's finding; the tile selection's Delete had the check).
#[test]
fn delete_typed_in_a_field_deletes_no_object_under_the_pointer() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("delete-typing") else { return };
    let count = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").map_or(0, <[_]>::len)
    };
    assert_eq!(count(&mut h), 2);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    // The module tree's filter takes the keyboard, with text to delete.
    let filter = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap();
    filter.click();
    h.run_steps(2);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("ab");
    h.run_steps(2);
    h.key_press(egui::Key::Home);
    h.run_steps(1);
    // The pointer over the area's view, and Delete.
    let at = screen(&h, area, glam::Vec3::new(25.0, 25.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    h.key_press(egui::Key::Delete);
    h.run_steps(3);
    assert_eq!(count(&mut h), 2, "the waypoint stays");
    // The field let go of, Delete deletes it.
    h.ctx.memory_mut(egui::Memory::stop_text_input);
    h.run_steps(2);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.run_steps(1);
    h.key_press(egui::Key::Delete);
    h.run_steps(3);
    assert_eq!(count(&mut h), 1);
}

/// Every selected object has its turning ring: the ring of any of them,
/// led round, turns them all.
#[test]
fn each_selected_object_has_a_ring_and_any_turns_them_all() {
    use glam::Vec3;
    use mg_area::ObjectKind::Waypoint;
    let Some((mut h, area)) = area_harness("rings-all") else { return };
    let facings = |h: &mut Harness<'_, Moonglow>| -> Vec<f32> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let list = git.root.list("WaypointList").unwrap();
        let facing = |w: &mg_gff::Struct| {
            w.float("YOrientation").unwrap().atan2(w.float("XOrientation").unwrap())
        };
        list.iter().map(facing).collect()
    };
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Waypoint, 0), (Waypoint, 1)];
    h.run_steps(2);
    let before = facings(&mut h);
    // The ring around the second waypoint (the first selected is the
    // other), taken away from where it faces.
    let view = &h.state().area_views[&area];
    let second = view.model.as_ref().unwrap().objects.iter().find(|o| o.index == 1).unwrap();
    let pivot = second.position;
    let radius = view.handle_radius_at(pivot).unwrap();
    let ring = |a: f32| pivot + Vec3::new(a.cos(), a.sin(), 0.0) * radius;
    let from = before[1] + 2.0;
    let quarter = std::f32::consts::FRAC_PI_2;
    let none = egui::Modifiers::NONE;
    let mut at = screen(&h, area, ring(from));
    h.hover_at(at);
    press(&h, at, true, none);
    for k in 1..=6 {
        at = screen(&h, area, ring(from + quarter * k as f32 / 6.0));
        h.hover_at(at);
    }
    h.run_steps(1);
    press(&h, at, false, none);
    h.run_steps(3);
    let after = facings(&mut h);
    for (was, now) in before.iter().zip(&after) {
        let turned = (now - was).rem_euclid(std::f32::consts::TAU);
        assert!((turned - quarter).abs() < 0.03, "turned {turned}: {before:?} to {after:?}");
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Rotate"));
}

/// The wheel over a window that lies on the area view is the window's:
/// the area's camera stays where it is.
#[test]
fn the_wheel_over_a_window_leaves_the_area_s_camera_be() {
    use mg_module::palette::BlueprintKind;
    let Some((mut h, area)) = area_harness("wheel-window") else { return };
    {
        let app = h.state_mut();
        show_palette(app);
        app.palette.kind = BlueprintKind::Placeable;
        app.palette.tiles = false;
    }
    h.run_steps(3);
    // (The palette's More, not the area header's.)
    h.get_all_by_label("More").find(|n| !in_group(n, AREA_HEADER)).unwrap().click();
    h.run();
    h.get_by_label("Categories…").click();
    h.run_steps(3);
    let distance = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().distance;
    let before = distance(&h);
    // (A row of the window, which lies over the area's view.)
    let view = h.state().area_views[&area].rect;
    let row = h
        .query_all_by_label_contains("  (category")
        .map(|n| n.rect().center())
        .find(|p| view.contains(*p))
        .expect("a row over the view");
    h.hover_at(row);
    h.run_steps(3);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -3.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(20);
    assert_eq!(distance(&h), before, "the area isn't zoomed from under the window");
}

/// A click on a locked object picks what is behind it, as the manual says
/// (locked so that you can work around it), for the owner's report: the
/// click was taken by the locked placeable in front and picked nothing.
#[test]
fn a_click_passes_a_locked_object_by_to_the_one_behind_it() {
    use glam::Vec3;
    use mg_area::ObjectKind::Waypoint;
    let Some((mut h, area)) = area_harness("locked-in-front") else { return };
    let git = ResKey::new(area, ResType::GIT);
    // A point of the first waypoint's flag, and where the line from the
    // eye through it reaches the ground: the second waypoint stands
    // between, right behind the first.
    let front = Vec3::new(20.0, 20.0, 1.0);
    let at = screen(&h, area, front);
    let ground = h.state().area_views[&area].focus_at(at).unwrap();
    let behind = front + (ground - front) * 0.4;
    let set = |label: &str, value: f32| mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("WaypointList", 1),
        label: label.into(),
        value: Some(mg_gff::Value::Float(value)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Move",
        vec![set("XPosition", behind.x), set("YPosition", behind.y)],
    )));
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.run_steps(3);
    let click = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
        h.state().area_views[&area].selection.clone()
    };
    assert_eq!(click(&mut h), [(Waypoint, 0)], "the one in front, unlocked");
    // Locked, the one in front is passed by.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Lock",
        vec![mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item("WaypointList", 0),
            label: mg_area::LOCKED.into(),
            value: Some(mg_gff::Value::Byte(1)),
        }],
    )));
    h.run_steps(3);
    assert_eq!(click(&mut h), [(Waypoint, 1)], "the one behind the locked one");
}

/// Q and E while a placeable is dragged (the owner's report: it stuttered
/// and lagged): the turn is seen with the drag at once, nothing is made a
/// command while the button is held, however long the keys rest, and the
/// drag and the turn are one command as it is let go.
#[test]
fn q_and_e_turn_what_is_being_dragged() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("drag-and-turn") else { return };
    let git = ResKey::new(area, ResType::GIT);
    place_tinted_chest(h.state_mut(), git);
    settle(&mut h);
    let chest = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let o = ws.doc(&git).unwrap().root.list("Placeable List").unwrap()[0].clone();
        let f = |l: &str| o.float(l).unwrap_or(0.0);
        (Vec3::new(f("X"), f("Y"), f("Z")), f("Bearing"))
    };
    let (at, bearing) = chest(&mut h);
    let undo = h.state().ws.as_ref().unwrap().undo_depth();
    let from = screen(&h, area, at + Vec3::Z * 0.3);
    let to = screen(&h, area, at + Vec3::new(4.0, 0.0, 0.3));
    h.hover_at(from);
    h.run_steps(2);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 8.0));
        h.run_steps(1);
    }
    for _ in 0..3 {
        h.key_press(egui::Key::E);
        h.run_steps(1);
    }
    let shown = h.state().area_views[&area].dragged();
    assert_eq!(shown.len(), 1, "the chest, dragged");
    let turned = shown[0].2 - bearing;
    assert!(turned.abs() > 0.1, "the turn seen with the drag: {turned}");
    // The keys at rest past their wait, the button still held: nothing yet.
    // (The harness's clock moved on: sleeping moves it no further.)
    hold_clock(&mut h, PAST_KEY_TURN_REST);
    for k in 5..=8 {
        h.hover_at(from + (to - from) * (k as f32 / 8.0));
        h.run_steps(1);
    }
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), undo, "no command while held");
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), undo + 1, "one command");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move"));
    let (now, facing) = chest(&mut h);
    assert!((now - at).truncate().length() > 2.0, "moved: {at} to {now}");
    assert!((facing - bearing - turned).abs() < 1e-3, "turned as shown: {facing}");
    assert!(!h.state().area_views[&area].key_turning(), "the turn went with the drag");
}

/// How the selection is dragged in the tests of Q and E during a drag:
/// moved (a press on it), raised (Alt and a drag) or slid along the east
/// arrow (Shift held).
#[derive(Debug, Clone, Copy, PartialEq)]
enum DragWay {
    Move,
    Lift,
    Slide,
}

/// Longer than Q and E's rest before their turn is made a command
/// (`KEY_TURN_REST`, 0.6 s), seconds.
const PAST_KEY_TURN_REST: f64 = 0.7;

/// Sets the harness's clock (egui's input time) `later` seconds on and
/// holds it there until [`free_clock`]: kittest otherwise steps it a 60th
/// of a second a frame, and a busy machine makes no frame longer.
fn hold_clock(h: &mut Harness<'_, Moonglow>, later: f64) {
    let now = h.ctx.input(|i| i.time);
    h.input_mut().time = Some(now + later);
}

/// Lets the harness's clock go on a frame at a time again.
fn free_clock(h: &mut Harness<'_, Moonglow>) {
    h.input_mut().time = None;
}

/// The first placeable of `git`: where it stands and its bearing.
fn first_placeable(h: &mut Harness<'_, Moonglow>, git: ResKey) -> (glam::Vec3, f32) {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let o = ws.doc(&git).unwrap().root.list("Placeable List").unwrap()[0].clone();
    let f = |l: &str| o.float(l).unwrap_or(0.0);
    (glam::Vec3::new(f("X"), f("Y"), f("Z")), f("Bearing"))
}

/// The left button pressed or let go at `pos` with `m` held (and still
/// held after it: kittest's own presses let the modifiers go).
fn left_button(h: &Harness<'_, Moonglow>, pos: egui::Pos2, pressed: bool, m: egui::Modifiers) {
    let button = egui::PointerButton::Primary;
    h.event(egui::Event::PointerButton { pos, button, pressed, modifiers: m });
}

/// E (Turn Clockwise; with Shift, by 90°) pressed and let go with `m`
/// held, `m` held after it.
fn turn_key(h: &mut Harness<'_, Moonglow>, m: egui::Modifiers) {
    let key = |pressed| egui::Event::Key {
        key: egui::Key::E,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: m,
    };
    h.event(key(true));
    h.event(key(false));
    h.run_steps(1);
}

/// Begins dragging the chest standing at `at` (the first placeable, the
/// selection for a lift or a slide) the way given, and leads it some way:
/// where the pointer is, and the modifiers held from then on (Alt is let
/// go once a lift is under way, as a builder who then turns it does: Alt
/// with E is no turn key).
fn begin_drag(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    at: glam::Vec3,
    way: DragWay,
) -> (egui::Pos2, egui::Modifiers) {
    use glam::Vec3;
    use mg_area::ObjectKind::Placeable;
    let none = egui::Modifiers::NONE;
    match way {
        DragWay::Move => {
            let from = screen(h, area, at + Vec3::Z * 0.3);
            let to = screen(h, area, at + Vec3::new(4.0, 0.0, 0.3));
            h.event(egui::Event::ModifiersChanged(none));
            h.hover_at(from);
            h.run_steps(2);
            left_button(h, from, true, none);
            for k in 1..=6 {
                h.hover_at(from + (to - from) * (k as f32 / 6.0));
                h.step();
            }
            (to, none)
        }
        DragWay::Lift => {
            h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Placeable, 0)];
            h.run_steps(2);
            let from = screen(h, area, at + Vec3::Z * 0.3);
            let to = from - egui::vec2(0.0, 60.0);
            let alt = egui::Modifiers::ALT;
            h.event(egui::Event::ModifiersChanged(alt));
            h.hover_at(from);
            h.run_steps(1);
            left_button(h, from, true, alt);
            for k in 1..=6 {
                h.hover_at(from + (to - from) * (k as f32 / 6.0));
                h.step();
            }
            h.event(egui::Event::ModifiersChanged(none));
            h.run_steps(1);
            (to, none)
        }
        DragWay::Slide => {
            h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Placeable, 0)];
            let shift = egui::Modifiers::SHIFT;
            h.event(egui::Event::ModifiersChanged(shift));
            h.run_steps(3);
            let (centre, east) = (screen(h, area, at), screen(h, area, at + Vec3::X * 2.0));
            let way = (east - centre).normalized();
            let on_arrow = (1..400).rev().map(|k| centre + way * k as f32).find(|&p| {
                let v = &h.state().area_views[&area];
                v.arrow_axis_at(p) == Some(0)
            });
            let from = on_arrow.expect("its east arrow");
            let to = from + way * 60.0;
            h.hover_at(from);
            h.run_steps(1);
            left_button(h, from, true, shift);
            for k in 1..=6 {
                h.hover_at(from + (to - from) * (k as f32 / 6.0));
                h.step();
            }
            (to, shift)
        }
    }
}

/// The 4.1.0 crash (two Windows reports: "cannot convert float seconds
/// to Duration: value is negative"): Q or E pressed while the selection
/// was dragged asked for a frame when the keys would rest, and once the
/// drag had gone on past that rest the wait was negative and the toolset
/// stopped. Now, for a move, a lift and an arrow's slide: the pointer held
/// still past the rest stops nothing and asks for no frame after frame;
/// nothing is a command while the button is held; let go where it is,
/// the drag and the turn are one command, as shown; one Undo takes both
/// back.
#[test]
fn q_or_e_during_a_drag_held_past_their_rest_is_part_of_the_drag() {
    for way in [DragWay::Move, DragWay::Lift, DragWay::Slide] {
        turn_during_a_drag_held_past_its_rest(way);
    }
}

fn turn_during_a_drag_held_past_its_rest(way: DragWay) {
    let name = format!("drag-turn-rest-{way:?}").to_lowercase();
    let Some((mut h, area)) = area_harness(&name) else { return };
    let git = ResKey::new(area, ResType::GIT);
    place_tinted_chest(h.state_mut(), git);
    settle(&mut h);
    let (at, bearing) = first_placeable(&mut h, git);
    let depth = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().undo_depth();
    let undo = depth(&h);
    let (pos, m) = begin_drag(&mut h, area, at, way);
    turn_key(&mut h, m);
    let shown = h.state().area_views[&area].dragged();
    assert_eq!(shown.len(), 1, "{way:?}: the chest, dragged");
    let turned = shown[0].2 - bearing;
    assert!(turned.abs() > 0.1, "{way:?}: the turn seen with the drag: {turned}");
    // The pointer held still past the keys' rest (the clock held there).
    hold_clock(&mut h, PAST_KEY_TURN_REST);
    h.run_steps(2);
    assert!(h.try_run().is_ok(), "{way:?}: frame after frame while the pointer is still");
    let view = &h.state().area_views[&area];
    assert!(view.key_turning(), "{way:?}: the turn waits for the drag");
    assert!((view.dragged()[0].2 - bearing - turned).abs() < 1e-4, "{way:?}: still shown");
    assert_eq!(depth(&h), undo, "{way:?}: no command while the button is held");
    // Let go where it is, the pointer moving no more.
    left_button(&h, pos, false, m);
    h.run_steps(1);
    assert!(h.try_run().is_ok(), "{way:?}: frame after frame after the drag");
    assert_eq!(depth(&h), undo + 1, "{way:?}: one command");
    let label = if way == DragWay::Lift { "Raise" } else { "Move" };
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some(label), "{way:?}");
    assert!(!h.state().area_views[&area].key_turning(), "{way:?}: the turn went with the drag");
    let (now, facing) = first_placeable(&mut h, git);
    if way == DragWay::Lift {
        assert!(now.z - at.z > 0.1, "{way:?}: raised: {at} to {now}");
    } else {
        assert!((now - at).truncate().length() > 0.5, "{way:?}: moved: {at} to {now}");
    }
    assert!((facing - bearing - turned).abs() < 1e-3, "{way:?}: turned as shown: {facing}");
    // One Undo: where it stood and how it faced.
    free_clock(&mut h);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    let (back, faces) = first_placeable(&mut h, git);
    assert!((back - at).length() < 1e-3, "{way:?}: back: {at} to {back}");
    assert!((faces - bearing).abs() < 1e-4, "{way:?}: turned back: {faces}");
    assert_eq!(depth(&h), undo, "{way:?}: one step");
}

/// E before the drag: the press that begins the drag makes the turn a
/// command of its own (what a press does starts from where the turn left
/// the selection), so a drag held past the keys' rest has none waiting;
/// the drag is a second command, and each Undo takes one back.
#[test]
fn q_or_e_before_a_drag_is_a_command_of_its_own() {
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area)) = area_harness("turn-then-drag") else { return };
    let git = ResKey::new(area, ResType::GIT);
    place_tinted_chest(h.state_mut(), git);
    settle(&mut h);
    let (at, bearing) = first_placeable(&mut h, git);
    let depth = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().undo_depth();
    let undo = depth(&h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Placeable, 0)];
    h.hover_at(screen(&h, area, at + glam::Vec3::Z * 0.3));
    h.run_steps(2);
    turn_key(&mut h, egui::Modifiers::NONE);
    assert!(h.state().area_views[&area].key_turning(), "turning, not yet a command");
    let (pos, m) = begin_drag(&mut h, area, at, DragWay::Move);
    assert!(!h.state().area_views[&area].key_turning(), "made a command by the press");
    hold_clock(&mut h, PAST_KEY_TURN_REST);
    h.run_steps(2);
    assert!(h.try_run().is_ok(), "frame after frame while the pointer is still");
    left_button(&h, pos, false, m);
    h.run_steps(1);
    assert!(h.try_run().is_ok());
    free_clock(&mut h);
    settle(&mut h);
    assert_eq!(depth(&h), undo + 2, "the turn, then the move");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move"));
    let (now, facing) = first_placeable(&mut h, git);
    assert!((now - at).truncate().length() > 0.5, "moved: {at} to {now}");
    assert!((facing - bearing).abs() > 0.1, "turned: {facing}");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    let (back, still) = first_placeable(&mut h, git);
    assert!((back - at).length() < 1e-3, "the move undone: {back}");
    assert!((still - facing).abs() < 1e-4, "still turned: {still}");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    let (_, faces) = first_placeable(&mut h, git);
    assert!((faces - bearing).abs() < 1e-4, "the turn undone: {faces}");
}

/// Escape during a drag that Q or E turned, held past the keys' rest:
/// nothing moves or turns and no command is made, let go or not, with the
/// pointer over the view or led off it.
#[test]
fn escape_during_a_turned_drag_drops_the_drag_and_the_turn() {
    for off_the_view in [false, true] {
        let name = if off_the_view { "drag-turn-escape-off" } else { "drag-turn-escape" };
        let Some((mut h, area)) = area_harness(name) else { return };
        let git = ResKey::new(area, ResType::GIT);
        place_tinted_chest(h.state_mut(), git);
        settle(&mut h);
        let (at, bearing) = first_placeable(&mut h, git);
        let undo = h.state().ws.as_ref().unwrap().undo_depth();
        let (mut pos, m) = begin_drag(&mut h, area, at, DragWay::Move);
        turn_key(&mut h, m);
        assert!(h.state().area_views[&area].key_turning());
        if off_the_view {
            // (Above the view: the menu bar.)
            pos = egui::pos2(h.state().area_views[&area].rect.center().x, 4.0);
            h.hover_at(pos);
            h.run_steps(1);
        }
        hold_clock(&mut h, PAST_KEY_TURN_REST);
        h.run_steps(2);
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        let view = &h.state().area_views[&area];
        assert!(!view.key_turning(), "off the view {off_the_view}: the turn dropped");
        assert!(view.dragged().is_empty(), "off the view {off_the_view}: the drag dropped");
        left_button(&h, pos, false, egui::Modifiers::NONE);
        h.run_steps(1);
        free_clock(&mut h);
        settle(&mut h);
        let ws = h.state().ws.as_ref().unwrap();
        let done = ws.can_undo();
        assert_eq!(ws.undo_depth(), undo, "off the view {off_the_view}: no command: {done:?}");
        let (now, facing) = first_placeable(&mut h, git);
        assert!((now - at).length() < 1e-3, "off the view {off_the_view}: not moved: {now}");
        assert!((facing - bearing).abs() < 1e-4, "off the view {off_the_view}: not turned");
    }
}

/// The move arrows (Shift held) of a raised placeable, a builder's
/// reports: a click on an arrow with another placeable behind it keeps
/// the selection (it picked the one behind), and a drag of the east arrow
/// moves it east alone, at its height (it was put back on the ground).
#[test]
fn a_move_arrow_wins_over_what_is_behind_it_and_keeps_the_height() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("arrow-keeps-height") else { return };
    let git = ResKey::new(area, ResType::GIT);
    place_tinted_chest(h.state_mut(), git);
    settle(&mut h);
    // The chest raised 2 m, and a second one just east of it, behind the
    // first's east arrow.
    let set = |h: &mut Harness<'_, Moonglow>, label: &str, v: f32| {
        let edit = mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item("Placeable List", 0),
            label: label.into(),
            value: Some(mg_gff::Value::Float(v)),
        };
        h.state_mut()
            .actions
            .push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
        settle(h);
    };
    set(&mut h, "Z", 2.0);
    place_tinted_chest(h.state_mut(), git);
    settle(&mut h);
    set(&mut h, "X", 13.2);
    set(&mut h, "Z", 2.0);
    let view = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.clone();
    // The first chest (now second in the list) selected.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Placeable, 1)];
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.run_steps(3);
    let first = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let o = ws.doc(&git).unwrap().root.list("Placeable List").unwrap()[1].clone();
        Vec3::new(o.float("X").unwrap(), o.float("Y").unwrap(), o.float("Z").unwrap())
    };
    let at = first(&mut h);
    // A point on its east arrow with the other chest behind it.
    let (centre, east) = (screen(&h, area, at), screen(&h, area, at + Vec3::X * 2.0));
    let way = (east - centre).normalized();
    // (Its head's far end: clear of the scale handle near its foot.)
    let on_arrow = (1..400).rev().map(|k| centre + way * k as f32).find(|&p| {
        let v = &h.state().area_views[&area];
        v.arrow_axis_at(p) == Some(0)
    });
    let on_arrow = on_arrow.expect("its east arrow");
    // The second chest under that point, on the ground below the arrow.
    let along = (on_arrow.x - centre.x) / (east.x - centre.x) * 2.0;
    set(&mut h, "X", at.x + along);
    set(&mut h, "Z", 0.0);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.run_steps(3);
    let behind = h.state().area_views[&area].pick(on_arrow);
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    assert_eq!(behind.map(|i| model.objects[i].index), Some(0), "the other chest behind it");
    // Clicked: the selection kept.
    h.hover_at(on_arrow);
    h.run_steps(2);
    press(&h, on_arrow, true, egui::Modifiers::SHIFT);
    press(&h, on_arrow, false, egui::Modifiers::SHIFT);
    h.run_steps(3);
    assert_eq!(view(&h), vec![(mg_area::ObjectKind::Placeable, 1)], "the selection kept");
    // (Long enough after the click not to be a double click.)
    h.run_steps(40);
    // Dragged east: east alone, at its height. (Shift held throughout.)
    let to = on_arrow + way * 60.0;
    let shift = egui::Modifiers::SHIFT;
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: shift,
    };
    h.event(egui::Event::ModifiersChanged(shift));
    h.hover_at(on_arrow);
    h.run_steps(1);
    h.event(button(on_arrow, true));
    for k in 1..=5 {
        h.hover_at(on_arrow + (to - on_arrow) * (k as f32 / 5.0));
    }
    h.run_steps(1);
    h.event(button(to, false));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(3);
    let now = first(&mut h);
    assert!(now.x - at.x > 0.5, "moved east: {at} to {now}");
    assert!((now.y - at.y).abs() < 1e-3, "not north: {at} to {now}");
    assert!((now.z - 2.0).abs() < 1e-3, "at its height: {now}");
}

#[test]
fn placement_tools_turn_ground_arrange_lock_and_make_prefabs() {
    use glam::Vec3;
    use mg_area::ObjectKind::Waypoint;
    let Some((mut h, area)) = area_harness("placement") else { return };
    // (Options › General › Show duplicate tags warning: off by default.)
    h.state_mut().settings.warn_duplicate_tags = true;
    let prefabs = mg_testkit::scratch_dir("ui-prefabs");
    h.state_mut().prefab_dir = Some(prefabs.clone());
    h.run_steps(3);
    let waypoints = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&ResKey::new(area, ResType::GIT))
            .unwrap()
            .root
            .list("WaypointList")
            .unwrap()
            .to_vec()
    };
    let facing = |s: &mg_gff::Struct| {
        s.float("YOrientation").unwrap().atan2(s.float("XOrientation").unwrap())
    };
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    let a = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    let both = vec![(Waypoint, 0), (Waypoint, 1)];
    h.state_mut().area_views.get_mut(&area).unwrap().selection = both.clone();
    h.hover_at(a);
    h.run_steps(1);

    // Q turns the selection 15° to the left, Shift+E 90° to the right:
    // shown at once, and one command when the keys rest (each press was
    // one, the area read again at each: lag in busy areas while a key was
    // held, the owner's report).
    let before: Vec<f32> = waypoints(&mut h).iter().map(facing).collect();
    let undo =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_owned);
    let was = undo(&h);
    for _ in 0..3 {
        h.key_press(egui::Key::Q);
        h.run_steps(2);
    }
    assert!(h.state().area_views[&area].key_turning(), "turning, not yet a command");
    assert_eq!(undo(&h), was, "the module not changed yet");
    rest_turn_keys(&mut h, area);
    let after: Vec<f32> = waypoints(&mut h).iter().map(facing).collect();
    for (b, a) in before.iter().zip(&after) {
        assert!((a - b - 45f32.to_radians()).abs() < 1e-4, "{b} → {a}");
    }
    assert_eq!(undo(&h).as_deref(), Some("Rotate"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    let undone: Vec<f32> = waypoints(&mut h).iter().map(facing).collect();
    assert_eq!(undone, before, "the three presses, one step of Undo");
    assert_eq!(undo(&h), was);
    h.key_press(egui::Key::Q);
    h.run_steps(2);
    rest_turn_keys(&mut h, area);
    let after: Vec<f32> = waypoints(&mut h).iter().map(facing).collect();
    for (b, a) in before.iter().zip(&after) {
        assert!((a - b - 15f32.to_radians()).abs() < 1e-4, "{b} → {a}");
    }
    // Undo while it is turning takes the turn back, as it is not a
    // command yet; Escape drops it too.
    h.key_press(egui::Key::E);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(!h.state().area_views[&area].key_turning());
    assert_eq!(waypoints(&mut h).iter().map(facing).collect::<Vec<f32>>(), after);
    assert_eq!(undo(&h).as_deref(), Some("Rotate"), "only the pending turn taken back");
    h.key_press(egui::Key::E);
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().area_views[&area].key_turning());
    assert_eq!(h.state().area_views[&area].selection, both, "Escape drops the turn alone");
    assert_eq!(waypoints(&mut h).iter().map(facing).collect::<Vec<f32>>(), after);
    // G while it is turning: the turn made first, then the drop, from
    // where the turn left them.
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::E);
    h.run_steps(1);
    h.key_press(egui::Key::G);
    h.run_steps(3);
    assert!(!h.state().area_views[&area].key_turning());
    let turned: Vec<f32> = waypoints(&mut h).iter().map(facing).collect();
    assert!((after[0] - turned[0] - 90f32.to_radians()).abs() < 1e-4);
    // (On the ground already: G has nothing to drop, the turn its step.)
    assert_eq!(undo(&h).as_deref(), Some("Rotate"));

    // Together: the two turn about their middle as one, each keeping
    // where the other is, seen from the way it faces.
    let seen = |w: &[mg_gff::Struct]| {
        let at = |s: &mg_gff::Struct| {
            glam::Vec2::new(s.float("XPosition").unwrap(), s.float("YPosition").unwrap())
        };
        let to = at(&w[1]) - at(&w[0]);
        (to.y.atan2(to.x) - facing(&w[0])).rem_euclid(std::f32::consts::TAU)
    };
    let was = waypoints(&mut h);
    h.state_mut().settings.turn_together = true;
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::E);
    h.run_steps(2);
    rest_turn_keys(&mut h, area);
    let now = waypoints(&mut h);
    assert!((facing(&was[0]) - facing(&now[0]) - 90f32.to_radians()).abs() < 1e-4, "turned");
    let moved = (was[0].float("XPosition").unwrap() - now[0].float("XPosition").unwrap()).abs()
        + (was[0].float("YPosition").unwrap() - now[0].float("YPosition").unwrap()).abs();
    assert!(moved > 0.1, "led round the middle");
    assert!((seen(&was) - seen(&now)).abs() < 1e-3, "{} → {}", seen(&was), seen(&now));
    h.state_mut().settings.turn_together = false;
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);

    // A trigger turns by its outline: alone about the outline's middle,
    // and Together with the rest about theirs.
    let git = ResKey::new(area, ResType::GIT);
    let mut trigger = mg_gff::Struct::new(1);
    for (label, v) in [("XPosition", 22.0), ("YPosition", 20.0), ("ZPosition", 0.0)] {
        trigger.set(label, mg_gff::Value::Float(v));
    }
    let corner = |x: f32, y: f32| {
        let mut p = mg_gff::Struct::new(3);
        p.set("PointX", mg_gff::Value::Float(x));
        p.set("PointY", mg_gff::Value::Float(y));
        p.set("PointZ", mg_gff::Value::Float(0.0));
        p
    };
    let corners = vec![corner(0.0, 0.0), corner(4.0, 0.0), corner(4.0, 2.0), corner(0.0, 2.0)];
    trigger.set("Geometry", mg_gff::Value::List(corners));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Trigger",
        vec![mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "TriggerList".into(),
            index: 0,
            item: trigger,
        }],
    )));
    h.run_steps(3);
    // The outline's corners in the area, from the GIT.
    let outline = |h: &mut Harness<'_, Moonglow>| -> Vec<glam::Vec2> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let t = ws.doc(&git).unwrap().root.list("TriggerList").unwrap()[0].clone();
        let at = glam::Vec2::new(t.float("XPosition").unwrap(), t.float("YPosition").unwrap());
        t.list("Geometry")
            .unwrap()
            .iter()
            .map(|p| at + glam::Vec2::new(p.float("PointX").unwrap(), p.float("PointY").unwrap()))
            .collect()
    };
    let near = |a: glam::Vec2, b: glam::Vec2| a.distance(b) < 1e-3;
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Trigger, 0)];
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::E);
    h.run_steps(2);
    rest_turn_keys(&mut h, area);
    // (22..26 by 20..22, a quarter turn to the right about 24, 21.)
    let now = outline(&mut h);
    assert!(near(now[0], glam::Vec2::new(23.0, 23.0)), "{now:?}");
    assert!(near(now[2], glam::Vec2::new(25.0, 19.0)), "{now:?}");
    let alone = now;
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Trigger, 0), (Waypoint, 0)];
    h.state_mut().settings.turn_together = true;
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::E);
    h.run_steps(2);
    rest_turn_keys(&mut h, area);
    let together = outline(&mut h);
    let side = |o: &[glam::Vec2]| o[1] - o[0];
    assert!(near(side(&together), -side(&alone).perp()), "{alone:?} → {together:?}");
    h.state_mut().settings.turn_together = false;
    for _ in 0..3 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
    }
    h.state_mut().area_views.get_mut(&area).unwrap().selection = both.clone();
    h.run_steps(2);

    // G drops a raised object to the ground.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Raise",
        vec![mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item("WaypointList", 0),
            label: "ZPosition".into(),
            value: Some(mg_gff::Value::Float(3.0)),
        }],
    )));
    h.run_steps(2);
    h.key_press(egui::Key::G);
    h.run_steps(2);
    let ground = waypoints(&mut h)[0].float("ZPosition").unwrap();
    assert!(ground.abs() < 1.0, "on the ground: {ground}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Drop to Ground"));

    // Arrange › Mirror West–East swaps them.
    right_click(&mut h, a);
    h.get_by_label_contains("Arrange").click();
    h.run_steps(2);
    h.get_by_label("Mirror West–East").click();
    h.run_steps(3);
    let xs: Vec<f32> = waypoints(&mut h).iter().map(|s| s.float("XPosition").unwrap()).collect();
    assert!((xs[0] - 30.0).abs() < 1e-3 && (xs[1] - 20.0).abs() < 1e-3, "{xs:?}");

    // Save as Prefab, then place it again elsewhere.
    let b = screen(&h, area, Vec3::new(30.0, 20.0, 0.02));
    right_click(&mut h, b);
    open_submenu(&mut h, "Reuse");
    h.get_by_label("Save as Prefab…").click();
    h.run_steps(3);
    // The name field has the focus; Enter saves.
    h.event(egui::Event::Text("Two Posts".into()));
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert!(prefabs.join("Two Posts.prefab.json").is_file(), "{:?}", h.state().log.entries);
    h.state_mut().actions.push(mg_ui::Action::PlacePrefab("Two Posts".into()));
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    let c = screen(&h, area, Vec3::new(25.0, 32.0, 0.02));
    h.hover_at(c);
    h.run_steps(2);
    press(&h, c, true, egui::Modifiers::NONE);
    press(&h, c, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(waypoints(&mut h).len(), 4, "{:?}", h.state().log.entries);
    // (The posts' tags are their blueprint's: nothing asked.)
    assert!(h.state().tag_clash.is_none());

    // Lock: clicks pass locked objects by; Unlock All frees them.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = both;
    right_click(&mut h, b);
    h.get_by_label("Lock").click();
    h.run_steps(3);
    let locked = waypoints(&mut h);
    assert!(locked[..2].iter().all(|s| s.byte(mg_area::LOCKED) == Some(1)));
    press(&h, b, true, egui::Modifiers::NONE);
    press(&h, b, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert!(h.state().area_views[&area].selection.is_empty(), "a locked object isn't picked");
    let empty = screen(&h, area, Vec3::new(10.0, 35.0, 0.0));
    right_click(&mut h, empty);
    h.get_by_label("Unlock All (2)").click();
    h.run_steps(3);
    assert!(waypoints(&mut h).iter().all(|s| s.get(mg_area::LOCKED).is_none()));

    // With a 1 m grid, a dragged object lands on whole meters.
    h.state_mut().settings.snapping.set_grid(Some(100));
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Waypoint, 1)];
    let from = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    let to = from + egui::vec2(37.0, 23.0);
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let moved = &waypoints(&mut h)[1];
    let (x, y) = (moved.float("XPosition").unwrap(), moved.float("YPosition").unwrap());
    assert!((x, y) != (20.0, 20.0), "it moved");
    assert!((x - x.round()).abs() < 1e-4 && (y - y.round()).abs() < 1e-4, "on the grid: {x}, {y}");
}

/// A drag begun in a Properties window lying over the area's view (opened
/// by the panel's Open in Tab) moves nothing in the area. (With the
/// panel: `properties_panel::a_drag_on_a_number_field_in_the_panel_moves_nothing_in_the_area`.)
#[test]
fn a_drag_in_a_window_over_the_area_moves_nothing_there() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("drag-over") else { return };
    h.run_steps(40);
    let at = screen(&h, area, Vec3::new(30.0, 20.0, 0.02));
    for _ in 0..2 {
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
    }
    h.run_steps(5);
    // (The panel's Open in Tab: the window over the area.)
    h.get_by_label(mg_ui::properties_panel::OPEN_IN_TAB).click();
    h.run_steps(5);
    let before = (waypoint(&mut h, area, 0), waypoint(&mut h, area, 1));
    // Where the window covers a waypoint: a drag from there.
    let covered = h
        .state()
        .dock
        .iter_leaves()
        .find(|(p, _)| !p.surface.is_main())
        .map(|(_, leaf)| leaf.rect)
        .expect("the Properties window");
    let feet = [Vec3::new(20.0, 20.0, 0.02), Vec3::new(30.0, 20.0, 0.02)];
    let from = feet.map(|p| screen(&h, area, p)).into_iter().find(|p| covered.contains(*p));
    let from = from.unwrap_or_else(|| panic!("no waypoint under {covered:?}"));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=6 {
        h.hover_at(from + egui::vec2(8.0 * k as f32, 0.0));
        h.run_steps(1);
    }
    press(&h, from + egui::vec2(48.0, 0.0), false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!((waypoint(&mut h, area, 0), waypoint(&mut h, area, 1)), before);
}

/// A creature whose head and wings alone have visual transforms (scopes
/// 254 and 252, as `SetObjectVisualTransform(...,
/// OBJECT_VISUAL_TRANSFORM_DATA_SCOPE_CREATURE_HEAD)` saves them): its head
/// is drawn twice the size on its neck and its wings half as large again
/// on its back, and the rest of it as it is (the engine reads its scope 0
/// as untransformed; it was drawn whole at the head's scale). Two winged
/// humans side by side, the one at x 19 transformed. Picture:
/// `target/test-output/ui-area-head-scope/heads.png`.
#[test]
fn a_creature_s_head_scope_is_drawn_on_its_head() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("head-scope") else { return };
    h.set_size(egui::vec2(1400.0, 1000.0));
    // A bandit made a human of parts (appearance 6, head 1), with wings.
    let bandit = {
        let game = h.state().game.as_deref().unwrap();
        let key = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
        let mut c = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let look = mg_preview::CreatureLook { wings: 2, ..mg_preview::CreatureLook::new(6) };
        for f in look.to_utc().fields {
            c.set(&f.label.to_string_lossy(), f.value);
        }
        c
    };
    let axis = |v: f32| {
        let mut a = mg_gff::Struct::new(0);
        a.set("TimerType", mg_gff::Value::Int(0));
        a.set("ValueTo", mg_gff::Value::Float(v));
        a.set("LerpType", mg_gff::Value::Int(0));
        mg_gff::Value::Struct(a)
    };
    let scoped = |scope: i32, scale: f32| {
        let mut e = mg_gff::Struct::new(6);
        e.set("Scope", mg_gff::Value::Int(scope));
        for label in ["ScaleX", "ScaleY", "ScaleZ"] {
            e.set(label, axis(scale));
        }
        e
    };
    let parts = vec![scoped(254, 2.0), scoped(252, 1.5)];
    let mut edits = Vec::new();
    for (i, x) in [19.0f32, 21.0].into_iter().enumerate() {
        let mut c = bandit.clone();
        for (label, v) in [("XPosition", x), ("YPosition", 20.0), ("ZPosition", 0.0)] {
            c.set(label, mg_gff::Value::Float(v));
        }
        c.set("XOrientation", mg_gff::Value::Float(0.0));
        c.set("YOrientation", mg_gff::Value::Float(1.0));
        if i == 0 {
            c.set("VisTransformList", mg_gff::Value::List(parts.clone()));
        }
        edits.push(mg_edit::Edit::InsertItem {
            key: ResKey::new(area, ResType::GIT),
            path: mg_edit::GffPath::root(),
            list: "Creature List".into(),
            index: i,
            item: c,
        });
    }
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Place", edits)));
    h.run_steps(5);
    // From the north, looking at their faces.
    let orbit = mg_ui::area_view::Orbit {
        target: Vec3::new(20.0, 20.0, 1.3),
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: 0.12,
        distance: 6.0,
    };
    set_orbit(&mut h, area, orbit);
    h.run_steps(5);
    if let Some(out) = shot_dir("ui-area-head-scope") {
        let _ = std::fs::remove_file(out.join("heads.png"));
        h.render().expect("render").save(out.join("heads.png")).unwrap();
    }
    let view = h.state().area_views.get(&area).unwrap();
    let model = view.model.as_ref().unwrap();
    let creature = |x: f32| {
        let i = model.objects.iter().position(|o| {
            o.kind == mg_area::ObjectKind::Creature && (o.position.x - x).abs() < 0.1
        });
        view.box_of(i.unwrap()).expect("a box")
    };
    let whole = |x: f32| {
        let o = model.objects.iter().find(|o| (o.position.x - x).abs() < 0.1).unwrap();
        o.visual
    };
    assert_eq!(whole(19.0), None, "the whole of it has no visual transform");
    let scaled_parts = |x: f32| -> Vec<String> {
        let o = model.objects.iter().find(|o| (o.position.x - x).abs() < 0.1).unwrap();
        let p = o.preview.as_ref().unwrap();
        p.parts.iter().filter(|p| p.local.is_some()).map(|p| p.model.clone()).collect()
    };
    let scaled = scaled_parts(19.0);
    assert!(scaled.len() == 2 && scaled.iter().any(|m| m.contains("wing")), "{scaled:?}");
    assert!(scaled_parts(21.0).is_empty());
    let (scaled, plain) = (creature(19.0), creature(21.0));
    let tall = |b: (Vec3, Vec3)| b.1.z - b.0.z;
    assert!(tall(scaled) < tall(plain) * 1.4, "not the whole of it: {scaled:?} {plain:?}");
    assert!(tall(scaled) > tall(plain) + 0.1, "its head larger: {scaled:?} {plain:?}");
}

/// The game's invisible object is selected by the box its model holds
/// undrawn (0.6 m across, 0.18 m tall), as Aurora outlines it: it was a
/// marker's, a metre each way.
#[test]
fn an_invisible_object_is_selected_by_its_own_box() {
    let Some((mut h, area)) = area_harness("invisible-object") else { return };
    h.run_steps(3);
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let mut utp = {
        let game = h.state().game.as_deref().unwrap();
        Gff::read(&game.resman.get(&chest).unwrap()).unwrap().root
    };
    utp.set("Appearance", mg_gff::Value::Dword(157));
    for (label, v) in [("X", 15.0), ("Y", 15.0), ("Z", 0.0), ("Bearing", 0.0)] {
        utp.set(label, mg_gff::Value::Float(v));
    }
    let edit = mg_edit::Edit::InsertItem {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: utp,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Place", vec![edit])));
    h.run_steps(5);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let placeable = |o: &mg_area::AreaObject| o.kind == mg_area::ObjectKind::Placeable;
    let i = view.model.as_ref().unwrap().objects.iter().position(placeable).unwrap();
    view.selection = vec![(mg_area::ObjectKind::Placeable, 0)];
    let (min, max) = view.box_of(i).expect("a box");
    let across = max - min;
    assert!((across.x - 0.6).abs() < 0.05 && (across.y - 0.6).abs() < 0.05, "{across:?}");
    assert!(across.z < 0.3, "{across:?}");
    h.run_steps(3);
    if let Some(dir) = shot_dir("ui-invisible-object") {
        h.render().unwrap().save(dir.join("a.png")).unwrap();
    }
}

/// A right click on the ground offers a light: one of the game's
/// invisible light placeables is put there, a little above the ground,
/// and its menu gives it another color.
#[test]
fn a_light_is_added_from_the_area_s_menu_and_recolored() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("add-light") else { return };
    h.set_size(egui::vec2(1400.0, 1000.0));
    h.run_steps(3);
    let git_key = ResKey::new(area, ResType::GIT);
    let placed = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("Placeable List").map(<[_]>::to_vec).unwrap_or_default()
    };
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    right_click(&mut h, at);
    h.get_by_label_contains("Add Light Here").hover();
    h.run_steps(3);
    h.get_by_label("White").click();
    h.run_steps(3);
    let lights = placed(&mut h);
    assert_eq!(lights.len(), 1);
    assert_eq!(lights[0].integer("Appearance"), Some(15112), "Light, White");
    let (x, z) = (lights[0].float("X").unwrap(), lights[0].float("Z").unwrap());
    assert!((x - 15.0).abs() < 0.5 && (z - 1.5).abs() < 0.3, "at {x}, up {z}");
    assert_eq!(lights[0].integer("Static"), Some(1));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Add Light, White"));
    assert_eq!(h.state().area_views[&area].selection, [(mg_area::ObjectKind::Placeable, 0)]);
    if let Some(dir) = shot_dir("ui-add-light") {
        h.render().unwrap().save(dir.join("a.png")).unwrap();
    }
    // Its own menu: another color.
    let on_it = screen(&h, area, Vec3::new(x, lights[0].float("Y").unwrap(), z + 0.5));
    right_click(&mut h, on_it);
    h.get_by_label_contains("Light Color").hover();
    h.run_steps(3);
    h.get_by_label("Red").click();
    h.run_steps(3);
    assert_eq!(placed(&mut h)[0].integer("Appearance"), Some(15111), "Light, Red");
}

/// The palette's Lights (beside the area's menu's Add Light Here): a
/// light chosen there is put where the view is clicked, as the menu puts
/// one, and let go; with Shift held, more of them; Escape stops. Picture:
/// `target/test-output/ui-area-palette-lights/placed.png`.
#[test]
fn a_light_is_placed_from_the_palette() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("palette-lights") else { return };
    h.set_size(egui::vec2(1400.0, 1000.0));
    h.run_steps(3);
    let git_key = ResKey::new(area, ResType::GIT);
    let placed = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("Placeable List").map(<[_]>::to_vec).unwrap_or_default()
    };
    palette_type(&mut h, "Lights");
    h.run_steps(3);
    assert!(h.state().palette.lights);
    h.get_by_label("Blue").click();
    h.run_steps(2);
    let blue = h.state().palette.placing_light.expect("about to be placed");
    let at = screen(&h, area, Vec3::new(14.0, 26.0, 0.0));
    click_pos(&h, at);
    h.run_steps(3);
    let lights = placed(&mut h);
    assert_eq!(lights.len(), 1);
    assert_eq!(lights[0].integer("Appearance"), Some(blue as i64));
    let (x, y, z) = (
        lights[0].float("X").unwrap(),
        lights[0].float("Y").unwrap(),
        lights[0].float("Z").unwrap(),
    );
    assert!(
        (x - 14.0).abs() < 0.2 && (y - 26.0).abs() < 0.2 && (z - 1.5).abs() < 0.3,
        "{x} {y} {z}"
    );
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Add Light, Blue"));
    assert_eq!(h.state().palette.placing_light, None, "let go once placed");
    // With Shift: placed, and still about to be placed; Escape stops.
    h.get_by_label("Red").click();
    h.run_steps(2);
    let shift = egui::Modifiers::SHIFT;
    h.event(egui::Event::ModifiersChanged(shift));
    for x in [20.0, 24.0] {
        let at = screen(&h, area, Vec3::new(x, 20.0, 0.0));
        h.hover_at(at);
        h.run_steps(1);
        for pressed in [true, false] {
            let button = egui::PointerButton::Primary;
            h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers: shift });
        }
        h.run_steps(3);
    }
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(2);
    assert_eq!(placed(&mut h).len(), 3);
    assert!(h.state().palette.placing_light.is_some(), "Shift: still placing");
    h.hover_at(screen(&h, area, Vec3::new(30.0, 30.0, 0.0)));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().palette.placing_light, None);
    if let Some(dir) = shot_dir("ui-area-palette-lights") {
        h.render().expect("render").save(dir.join("placed.png")).unwrap();
    }
}

/// Custom Light (the lights proposal's way B, behind an option off by
/// default): with the option off the area's menu offers the game's lights
/// alone; on, **Custom Light…** opens a window that writes nothing until
/// a hak is chosen, says what it writes where and that the module's
/// players must have the hak, then writes a model and a placeables.2da
/// row into it (here a new hak, put at the top of the module's list),
/// and places a light of that row, which lights the view by its model's
/// light; Change Light… gives it other settings. Pictures in
/// `target/test-output/ui-custom-light-pictures/`: `menu.png`, `window.png`,
/// `placed.png`.
#[test]
fn a_custom_light_is_written_into_a_chosen_hak_and_placed() {
    use glam::Vec3;
    let user = mg_testkit::scratch_dir("ui-custom-light-user");
    let Some((mut h, area)) =
        area_harness_with("custom-light", "ttr01", None, 4, Some(user.clone()), &|_, _, _| {})
    else {
        return;
    };
    h.set_size(egui::vec2(1400.0, 1000.0));
    h.run_steps(3);
    let out = shot_dir("ui-custom-light-pictures");
    if let Some(ref out) = out {
        for f in ["menu.png", "window.png", "placed.png"] {
            let _ = std::fs::remove_file(out.join(f));
        }
    }
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    // Off (the default): the game's lights alone.
    assert!(!h.state().settings.generated_lights);
    right_click(&mut h, at);
    h.get_by_label_contains("Add Light Here").hover();
    h.run_steps(3);
    assert!(h.query_by_label("Custom Light…").is_none(), "nothing of it with the option off");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().settings.generated_lights = true;
    right_click(&mut h, at);
    h.get_by_label_contains("Add Light Here").hover();
    h.run_steps(3);
    if let Some(ref out) = out {
        h.render().expect("render").save(out.join("menu.png")).unwrap();
    }
    h.get_by_label("Custom Light…").click();
    h.run_steps(3);
    {
        let d = h.state_mut().light_draft.as_mut().expect("the window");
        d.spec.color = [255, 40, 10];
        d.spec.radius = 10.0;
    }
    h.run_steps(2);
    // No hak chosen: nothing to write.
    h.get_by_label("Choose the hak the light goes into");
    assert!(h.get_by_label("Write and Place").accesskit_node().is_disabled());
    h.get_by_label("A new hak:").click();
    h.run_steps(2);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("mg_lights");
    h.run_steps(3);
    let hak = user.join("hak/mg_lights.hak");
    let said = format!("Writes into {}", hak.display());
    h.get_by_label_contains(&said);
    h.get_by_label_contains("The module's players must have this hak");
    assert!(!hak.exists(), "nothing written yet");
    if let Some(ref out) = out {
        h.render().expect("render").save(out.join("window.png")).unwrap();
    }
    h.get_by_label("Write and Place").click();
    h.run_steps(6);
    assert!(hak.is_file(), "the hak written");
    let ws = h.state_mut().ws.as_mut().unwrap();
    let info = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    assert_eq!(mg_module::haks_of(&info.root).first().map(String::as_str), Some("mg_lights"));
    let git_key = ResKey::new(area, ResType::GIT);
    let placed = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
    assert_eq!(placed.len(), 1);
    let row = placed[0].integer("Appearance").unwrap() as usize;
    let game = h.state().game.clone().unwrap();
    let table = game.table("placeables").unwrap();
    let model = table.get(row, "ModelName").unwrap().to_string();
    assert!(mg_module::lights::is_generated(&model), "{model}");
    assert!(
        game.resman
            .origin(&ResKey::parse(&model, ResType::MDL).unwrap())
            .is_some_and(|o| o.contains("mg_lights"))
    );
    // It is a light in the view: a sun, its reach its model's (radius 10:
    // 20 m, as the game's own lights).
    let view = h.state().area_views.get(&area).unwrap();
    let light = view.bare_light(mg_area::ObjectKind::Placeable, 0).expect("a bare light");
    assert!(!light.stock && (light.reach - 20.0).abs() < 0.01, "{light:?}");
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.night = true;
        view.selection = vec![(mg_area::ObjectKind::Placeable, 0)];
    }
    h.run_steps(5);
    if let Some(ref out) = out {
        h.render().expect("render").save(out.join("placed.png")).unwrap();
    }
    // Change Light…: another row, the same hak.
    let on_it = screen(&h, area, Vec3::new(15.0, 15.0, 1.5));
    right_click(&mut h, on_it);
    h.get_by_label("Change Light…").click();
    h.run_steps(3);
    h.state_mut().light_draft.as_mut().unwrap().spec.color = [40, 80, 255];
    h.run_steps(2);
    h.get_by_label("mg_lights.hak").click();
    h.run_steps(3);
    h.get_by_label("Write and Change").click();
    h.run_steps(6);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let placed = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
    assert_eq!(placed[0].integer("Appearance"), Some(row as i64 + 1), "the next row");
    assert_eq!(ws.can_undo(), Some("Change Light"));
}

/// A flickering Custom Light (the deferred list's "Lights placed on the
/// fly, the flicker"): Flicker chosen, the section says the light is
/// placed dynamic; written and placed, its row and its instance are
/// dynamic, and the area view's light from it changes with the time (its
/// model's `default` keys its color, which the view plays on a dynamic
/// placeable); a static copy holds still. Change Light to a steady light
/// makes it static again in the same one command, and one undo gives back
/// both.
#[test]
fn a_flickering_custom_light_is_placed_dynamic_and_flickers_in_the_view() {
    use glam::Vec3;
    let user = mg_testkit::scratch_dir("ui-flicker-light-user");
    let Some((mut h, area)) =
        area_harness_with("flicker-light", "ttr01", None, 4, Some(user.clone()), &|_, _, _| {})
    else {
        return;
    };
    h.set_size(egui::vec2(1600.0, 900.0));
    h.state_mut().settings.generated_lights = true;
    settle(&mut h);
    open_custom_light(&mut h, area);
    assert!(h.query_by_label_contains("placed as a dynamic placeable").is_none(), "steady");
    // Flicker: None, Torch chosen from its list.
    h.get_by_value("None").click();
    settle(&mut h);
    h.get_by_label("Torch").click();
    settle(&mut h);
    let flicker = h.state().light_draft.as_ref().unwrap().spec.flicker;
    assert_eq!(flicker, mg_module::lights::Flicker::Torch);
    h.get_by_label_contains("It is placed as a dynamic placeable");
    h.get_by_label("A new hak:").scroll_to_me();
    settle(&mut h);
    h.get_by_label("A new hak:").click();
    settle(&mut h);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("mg_lights");
    settle(&mut h);
    h.get_by_label("Write and Place").click();
    settle(&mut h);
    let git_key = ResKey::new(area, ResType::GIT);
    // (Placed light `i`'s row, Static and Plot.)
    let light = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let list = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
        let p = &list[i];
        (p.integer("Appearance").unwrap() as usize, p.integer("Static"), p.integer("Plot"))
    };
    let placed = |h: &mut Harness<'_, Moonglow>| {
        let (row, is_static, _) = light(h, 0);
        (row, is_static)
    };
    let (row, is_static, plot) = light(&mut h, 0);
    assert_eq!((is_static, plot), (Some(0), Some(1)), "placed dynamic, and Plot");
    let table = h.state().game.clone().unwrap().table("placeables").unwrap();
    assert_eq!(table.get(row, "Static"), Some("0"));
    assert!(table.get(row, "Label").unwrap().ends_with("torch flicker"));
    // The view's light from it, at two times: the torch's first key, and
    // its fourth (0.7 of the color, 0.45 s in).
    let color_at = |h: &Harness<'_, Moonglow>, t: f32| {
        let lights = h.state().area_views[&area].lights_at(t);
        let near = lights
            .iter()
            .filter(|l| l.position.distance(Vec3::new(15.0, 15.0, 1.5)) < 1.0)
            .map(|l| l.color)
            .collect::<Vec<_>>();
        assert_eq!(near.len(), 1, "{lights:#?}");
        near[0]
    };
    // (0.7 of the color as the model has it, which the view takes as
    // gamma: about 0.45 of the linear light, each channel alike.)
    let (first, fourth) = (color_at(&h, 0.0), color_at(&h, 0.45));
    assert!(first.min_element() > 0.0, "{first}");
    let ratio = fourth / first;
    let even = (ratio.max_element() - ratio.min_element()) < 0.01;
    assert!(even && (0.4..0.5).contains(&ratio.x), "{first} then {fourth}");
    // Change Light to a steady light: static again, in one command.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Placeable, 0)];
    settle(&mut h);
    let on_it = screen(&h, area, Vec3::new(15.0, 15.0, 1.5));
    h.hover_at(on_it);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: on_it,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    settle(&mut h);
    h.get_by_label("Change Light…").click();
    settle(&mut h);
    h.state_mut().light_draft.as_mut().unwrap().spec.flicker = mg_module::lights::Flicker::None;
    settle(&mut h);
    h.get_by_label("mg_lights.hak").scroll_to_me();
    settle(&mut h);
    h.get_by_label("mg_lights.hak").click();
    settle(&mut h);
    h.get_by_label("Write and Change").click();
    settle(&mut h);
    let (steady, is_static) = placed(&mut h);
    assert_ne!(steady, row);
    assert_eq!(is_static, Some(1), "a steady light: static");
    assert_eq!(h.state_mut().ws.as_mut().unwrap().can_undo(), Some("Change Light"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(placed(&mut h), (row, Some(0)), "one undo: both back");
    // Make Placeables Static leaves it dynamic.
    h.state_mut().actions.push(mg_ui::Action::StaticPlaceables(vec![area]));
    settle(&mut h);
    assert_eq!(placed(&mut h), (row, Some(0)), "Make Placeables Static keeps it");
    // A static copy of the flickering row holds still.
    let edit = mg_edit::Edit::SetField {
        key: git_key,
        path: mg_edit::GffPath::root().item("Placeable List", 0),
        label: "Static".into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Static", vec![edit])));
    settle(&mut h);
    assert_eq!(placed(&mut h), (row, Some(1)));
    assert_eq!(color_at(&h, 0.0), color_at(&h, 0.45), "static: no flicker");
    // Change Light on the static one to another flicker: dynamic again.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Placeable, 0)];
    settle(&mut h);
    h.hover_at(on_it);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: on_it,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    settle(&mut h);
    h.get_by_label("Change Light…").click();
    settle(&mut h);
    h.state_mut().light_draft.as_mut().unwrap().spec.flicker = mg_module::lights::Flicker::Pulse;
    settle(&mut h);
    h.get_by_label("mg_lights.hak").scroll_to_me();
    settle(&mut h);
    h.get_by_label("mg_lights.hak").click();
    settle(&mut h);
    h.get_by_label("Write and Change").click();
    settle(&mut h);
    let (pulse, is_static, plot) = light(&mut h, 0);
    assert!(pulse != row && pulse != steady);
    assert_eq!((is_static, plot), (Some(0), Some(1)), "a flicker again: dynamic");
    // A new flickering light written into the listed hak and placed at a
    // point: dynamic, as the one into a new hak.
    open_custom_light(&mut h, area);
    {
        let d = h.state_mut().light_draft.as_mut().unwrap();
        d.spec.flicker = mg_module::lights::Flicker::Fire;
        d.at = Some(Vec3::new(25.0, 25.0, 0.0));
    }
    settle(&mut h);
    h.get_by_label("mg_lights.hak").scroll_to_me();
    settle(&mut h);
    h.get_by_label("mg_lights.hak").click();
    settle(&mut h);
    h.get_by_label("Write and Place").click();
    settle(&mut h);
    let (fire, is_static, plot) = light(&mut h, 1);
    assert!(fire > pulse, "a row of its own");
    assert_eq!((is_static, plot), (Some(0), Some(1)), "into a listed hak: dynamic");
}

/// With Shift held, a selected placeable has a handle that scales its
/// model about its feet: pulled twice as far from the object, twice the
/// size, in one undoable step, the handle following the pointer; Escape
/// drops the drag.
#[test]
fn a_scale_handle_scales_a_placeable_s_model_while_shift_is_held() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("scale-handle") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let pivot = Vec3::new(12.0, 20.0, 0.0);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [pivot.x, pivot.y, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    let scale = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let chest = &git.root.list("Placeable List").unwrap()[0];
        mg_area::VisualTransform::read(chest).map(|v| v.scale)
    };
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![(ObjectKind::Placeable, 0)];
        let o = view.orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) = (pivot, 0.3, 0.5, 14.0);
    }
    h.run_steps(2);
    // The handle: up and to the camera's right of the chest's feet.
    let camera = h.state().area_views[&area].orbit.unwrap().camera();
    let radius = h.state().area_views[&area].handle_radius_at(pivot).unwrap();
    let right = (camera.target - camera.eye).cross(Vec3::Z).normalize();
    let handle = screen(&h, area, pivot + (right + Vec3::Z).normalize() * radius * 1.25);
    let middle = screen(&h, area, pivot);
    let shift = egui::Modifiers::SHIFT;
    let left = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: shift,
    };
    // Pulled to `times` as far from the chest; let go, or dropped.
    let pull = |h: &mut Harness<'_, Moonglow>, times: f32, escape: bool, shot: bool| {
        h.event(egui::Event::ModifiersChanged(shift));
        h.hover_at(handle);
        h.run_steps(1);
        h.event(left(handle, true));
        let to = middle + (handle - middle) * times;
        for k in 1..=6 {
            h.hover_at(handle + (to - handle) * (k as f32 / 6.0));
            h.run_steps(1);
        }
        if shot {
            let img = h.render().expect("render");
            img.save(mg_testkit::scratch_dir("ui-area-scale").join("scale_handle.png")).unwrap();
            // The handle follows the pointer: its white square is drawn
            // where the pointer is (left of the pointer's arrow), not
            // where it was taken.
            let ppp = img.width() as f32 / h.ctx.content_rect().width();
            let white = |at: egui::Pos2, dx: std::ops::RangeInclusive<i32>| {
                let mut n = 0;
                for x in dx {
                    for y in 1..=4 {
                        let (px, py) = ((at.x + x as f32) * ppp, (at.y + y as f32) * ppp);
                        let p = img.get_pixel(px as u32, py as u32);
                        n += usize::from(p[0] > 225 && p[1] > 225 && p[2] > 225);
                    }
                }
                n
            };
            assert!(white(to, -5..=-2) >= 12, "the handle's square at the pointer");
        }
        if escape {
            h.key_press(egui::Key::Escape);
            h.run_steps(1);
        }
        h.event(left(to, false));
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(3);
    };
    assert_eq!(scale(&mut h), None, "no visual transform yet");
    pull(&mut h, 2.0, true, false);
    assert_eq!(scale(&mut h), None, "Escape dropped it");
    pull(&mut h, 2.0, false, true);
    let twice = scale(&mut h).expect("a visual transform");
    assert!((twice.x - 2.0).abs() < 0.05, "scaled {twice:?}");
    assert_eq!((twice.y, twice.z), (twice.x, twice.x), "the same every way");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Scale"));
    // Pushed halfway in: half of that, from what it has.
    pull(&mut h, 0.5, false, false);
    let back = scale(&mut h).unwrap();
    assert!((back.x - 1.0).abs() < 0.05, "scaled back {back:?}");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(scale(&mut h), None, "an undo each");
}

/// An area another builder holds, in a project that keeps those
/// read-only (the builders' proposal, C6): looked at and selected in,
/// its tools off, nothing in it changed and nothing refused in the log.
/// Its objects are picked, not moved, turned or deleted; with Shift held
/// there are no handles; its menu offers what looks at it; Paint and
/// Select Tiles are off; its Properties and its objects' are gray, what
/// is typed in them dropped.
#[test]
fn a_read_only_area_is_looked_at_and_its_tools_are_off() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = read_only_area_harness("read-only") else { return };
    let refused = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().find(|e| e.1.contains("not changed")).map(|e| e.1.clone())
    };
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        let o = view.orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) = (Vec3::new(16.0, 20.0, 0.0), 0.3, 0.5, 18.0);
    }
    h.run_steps(2);
    h.get_by_label_contains("read-only here. Ask them to release it");
    let (x0, y0, turn) = waypoint(&mut h, area, 0).unwrap();
    // A click selects the waypoint.
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(on);
    press(&h, on, true, egui::Modifiers::NONE);
    press(&h, on, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);
    // Dragged, it stays where it is; Q, E and Delete do nothing.
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    let to = screen(&h, area, Vec3::new(25.0, 20.0, 0.02));
    press(&h, on, true, egui::Modifiers::NONE);
    for k in 1..=4 {
        h.hover_at(on + (to - on) * (k as f32 / 4.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    h.hover_at(on);
    h.key_press(egui::Key::Q);
    h.key_press(egui::Key::Delete);
    h.run_steps(3);
    assert_eq!(waypoint(&mut h, area, 0), Some((x0, y0, turn)), "not moved, turned or deleted");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None);
    assert_eq!(refused(&h), None);
    // The chest, selected with Shift held: no rings, arrows or scale
    // handle to take (the picture), and a drag on it moves nothing.
    let chest = screen(&h, area, Vec3::new(12.0, 20.0, 0.3));
    h.hover_at(chest);
    press(&h, chest, true, egui::Modifiers::NONE);
    press(&h, chest, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Placeable, 0)]);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.run_steps(2);
    if let Some(dir) = shot_dir("ui-area-read-only-shot") {
        let img = h.render().expect("render");
        img.save(dir.join("read_only.png")).unwrap();
    }
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
    // Paint and Select Tiles are off.
    for tool in ["Paint", "Select Tiles"] {
        let node = area_tool(&mut h, tool);
        assert!(node.accesskit_node().is_disabled(), "{tool} is off");
    }
    // Its menu: what looks at it, nothing that changes it.
    h.hover_at(chest);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: chest,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label(&format!("{area} is claimed by cd since 2026-10-20: read-only here"));
    // (Delete and the clipboard's rows named with their keys.)
    let changes = ["Delete Delete", "Cut Ctrl+X", "Paste Ctrl+V", "Adjust Location…"];
    for item in changes.into_iter().chain(["Make Static", "Variables…"]) {
        assert!(h.query_by_label(item).is_none(), "no {item}");
    }
    apart(&h, "Properties").click();
    h.run_steps(3);
    // The chest's Properties: gray, Close alone, what is typed dropped.
    // (And settled: a gray form keeps no frames coming.)
    h.run();
    h.get_by_label_contains("read-only here, shown to look at");
    assert!(h.query_by_label("OK").is_none());
    let tag = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let chest = &git.root.list("Placeable List").unwrap()[0];
        String::from_utf8_lossy(chest.string("Tag").unwrap()).into_owned()
    };
    typed_name(&h, &tag).click();
    h.run_steps(1);
    h.event(egui::Event::Text("X".into()));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None);
    assert_eq!(refused(&h), None);
    // The area's Properties too.
    h.get_by_label("Close").click();
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(3);
    h.run();
    h.get_by_label_contains("read-only here, shown to look at");
    h.get_by_label("Close");
    assert_eq!(refused(&h), None);
}

/// The toolbar's Minimap: the area's map in the view's corner, as the
/// game's map draws it, with where the camera looks; a click on it moves
/// the camera's target there and leaves the selection be, and the switch
/// is kept for the views opened after.
#[test]
fn the_minimap_shows_the_area_and_a_click_on_it_looks_there() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("minimap") else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].map_rect, None, "off at first");
    area_click(&mut h, "Minimap");
    h.run_steps(3);
    assert!(h.state().settings.area_minimap, "kept");
    let rect = h.state().area_views[&area].map_rect.expect("the map is shown");
    let view = h.state().area_views[&area].rect;
    assert!((rect.width() - rect.height()).abs() < 0.5, "a 4 by 4 area's is square");
    assert!(view.contains_rect(rect) && rect.right() > view.center().x, "in the view's corner");
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-area-minimap-shot").join("minimap.png")).unwrap();
    // The tiles' pictures, not the black of a tile without one.
    let ppp = img.width() as f32 / h.ctx.content_rect().width();
    let p = img.get_pixel(((rect.left() + 4.0) * ppp) as u32, ((rect.top() + 4.0) * ppp) as u32);
    assert!(p[0] as u32 + p[1] as u32 + p[2] as u32 > 60, "a tile's picture: {p:?}");
    // A click toward its south-east corner: the camera looks at 35, 5.
    let at = rect.min + egui::vec2(rect.width() * 0.875, rect.height() * 0.875);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let target = h.state().area_views[&area].orbit.unwrap().target;
    assert!((target.x - 35.0).abs() < 0.5 && (target.y - 5.0).abs() < 0.5, "{target}");
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);
    assert!(h.ctx.memory(|m| m.focused().is_none()), "the keys stay the view's");
}

/// The area header's controls can be hidden (a builder's ask: a toolbar of
/// what is used): Options › Area › Header, kept in the settings, where
/// every control is listed and ticked back; a right click on the header's
/// Fog leads there by Customize Header…. A hidden control is gone from the
/// row and the original popover. More retains settings for hidden faces.
#[test]
fn the_area_header_s_controls_can_be_hidden() {
    let Some((mut h, _)) = area_harness("toolbar-hidden") else { return };
    settle(&mut h);
    let in_header = |h: &Harness<'_, Moonglow>, name: &str| {
        mg_uikit::header::places(&h.ctx, AREA_HEADER).iter().any(|(n, _)| n == name)
    };
    assert!(in_header(&h, "Day and Night"));
    area_tool(&mut h, "Show Creatures");
    area_tool(&mut h, "Grid");
    area_tool(&mut h, "Ground Walkmesh");
    close_area_popover(&mut h);
    h.state_mut().settings.hidden_area_tools =
        vec!["Day and Night".into(), "Show Creatures".into(), "Grid".into(), "Walkmesh".into()];
    settle(&mut h);
    assert!(!in_header(&h, "Day and Night"), "Day and Night hidden");
    // (In their popovers: gone, the rest there.)
    area_tool(&mut h, "Show Doors");
    assert!(area_tool_shown(&h, "Show Creatures").is_none(), "the creatures' filter hidden");
    close_area_popover(&mut h);
    area_tool(&mut h, "Minimap");
    for gone in ["Grid", "Ground Walkmesh", "Object Walkmeshes"] {
        assert!(area_tool_shown(&h, gone).is_none(), "{gone} hidden in the popover");
    }
    close_area_popover(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("More").click();
    h.run_steps(4);
    let more = h.get_by_label("More in Area header");
    for name in ["Subdivide grid", "Ground Walkmesh", "Object Walkmeshes"] {
        more.get_by_label(name);
    }
    close_area_popover(&mut h);
    // (And from the wide row, where Overlays unfolds into it.)
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let places = mg_uikit::header::places(&h.ctx, AREA_HEADER);
    let overlays = places.iter().find(|(n, _)| n == "Overlays").map(|(_, p)| *p);
    assert_eq!(overlays, Some(mg_uikit::header::Place::Unfolded), "{places:?}");
    assert!(!in_header(&h, "Day and Night"));
    for gone in ["Grid", "Walkmesh"] {
        assert!(
            places.iter().any(|(n, place)| n == gone && *place == mg_uikit::header::Place::More),
            "{gone}: {places:?}"
        );
        assert!(h.get_by_label(AREA_HEADER).query_by_label(gone).is_none());
    }
    assert!(places.iter().any(|(n, _)| n == "Minimap"), "the rest stays: {places:?}");
    // Customize Header… (a control's right-click menu): Options, where
    // every control is listed; Day and Night ticked back.
    h.get_by_label(AREA_HEADER).get_by_label("Fog").click_secondary();
    h.run_steps(3);
    h.get_by_label("Customize Header…").click();
    settle(&mut h);
    let kinds: Vec<String> =
        mg_area::ObjectKind::ALL.iter().map(|k| format!("Show {}", k.label())).collect();
    for name in AREA_CONTROLS.into_iter().chain(kinds.iter().map(String::as_str)) {
        // (Options' own, not a row of the header's popovers.)
        let listed = (h.query_all_by_label(name)).any(|n| {
            n.accesskit_node().role() == egui::accesskit::Role::CheckBox && !in_toolbar(&n)
        });
        assert!(listed, "{name} listed in Options");
    }
    let check = (h.query_all_by_label("Day and Night"))
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::CheckBox)
        .expect("its check box");
    check.scroll_to_me();
    settle(&mut h);
    (h.query_all_by_label("Day and Night"))
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::CheckBox)
        .expect("its check box")
        .click();
    settle(&mut h);
    // (Options edits a draft: kept by OK.)
    h.get_by_label("OK").click();
    settle(&mut h);
    assert_eq!(h.state().settings.hidden_area_tools, ["Show Creatures", "Grid", "Walkmesh"]);
    assert!(in_header(&h, "Day and Night"), "Day and Night shown again");
}

/// A list takes letters (a builder's report: a long one could only be
/// scrolled through): open, or with its box clicked, a letter goes to the
/// first choice that begins with it, the same letter again to the next,
/// and letters typed together go to the one that begins with them all.
#[test]
fn a_dropdown_goes_to_what_is_typed() {
    use mg_ui::area_view::Fade;
    let Some((mut h, area)) = area_harness("typed-dropdown") else { return };
    settle(&mut h);
    // (In the header's Lighting popover, opened.)
    area_tool(&mut h, "Fade Geometry");
    let fade = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].fade;
    assert_eq!(fade(&h), Fade::Never);
    // (Its box, by what it shows: an icon or "Fade Geometry:" before it.)
    let fade_box = |h: &Harness<'_, Moonglow>| {
        h.get_all_by_role(egui::accesskit::Role::ComboBox)
            .find(|n| {
                let node = n.accesskit_node();
                let text = format!("{:?} {:?}", node.label(), node.value());
                text.contains("Never") || text.contains("Fade")
            })
            .expect("the Fade Geometry box")
            .rect()
            .center()
    };
    let at = fade_box(&h);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.event(egui::Event::Text("a".into()));
    h.run_steps(2);
    assert_eq!(fade(&h), Fade::Always, "the first beginning with A");
    h.event(egui::Event::Text("o".into()));
    h.run_steps(2);
    assert_eq!(fade(&h), Fade::Always, "nothing begins with AO: as it was");
    // After a rest: anew.
    h.run_steps(90);
    h.event(egui::Event::Text("O".into()));
    h.run_steps(2);
    assert_eq!(fade(&h), Fade::Objects, "Object Mode Only, case aside");
    h.run_steps(90);
    h.event(egui::Event::Text("n".into()));
    h.run_steps(2);
    assert_eq!(fade(&h), Fade::Never);
}

/// Setup Area Transition picks the door or waypoint a transition leads
/// to on its area's map, as Aurora's `TdlgAreaTransition` does: a click
/// on a waypoint's dot takes it, OK sets Destination Tag and its type;
/// what is clicked in the lists and canceled changes nothing. Its lists
/// name each one beside its tag, and show doors, waypoints or both (a
/// builder's report: no way to tell them by kind, and their names
/// missing).
#[test]
fn setup_area_transition_picks_on_the_target_area_s_map() {
    let prepare = |m: &mut Module, game: &mg_rules::GameData, area: ResRef| {
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        for (w, tag) in
            git.root.list_mut("WaypointList").unwrap().iter_mut().zip(["WP_WEST", "WP_EAST"])
        {
            w.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
        }
        m.set_gff(git_key, &git).unwrap();
        let resref = ResRef::from_str("transit").unwrap();
        let mut utt = mg_module::blueprints::trigger(game, resref, "Transit", 0);
        utt.root.set("Type", mg_gff::Value::Int(1));
        m.set_gff(ResKey::new(resref, ResType::UTT), &utt).unwrap();
    };
    let Some((mut h, _)) = area_harness_with("transition", "ttr01", None, 4, None, &prepare) else {
        return;
    };
    let key = ResKey::parse("transit", ResType::UTT).unwrap();
    let linked = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = &ws.doc(&key).unwrap().root;
        let tag = String::from_utf8_lossy(root.string("LinkedTo").unwrap_or_default()).into_owned();
        (tag, root.integer("LinkedToFlags").unwrap_or(0))
    };
    let before = linked(&mut h);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    h.run_steps(3);
    h.get_all_by_label("Area Transition").next().unwrap().click();
    h.run_steps(2);
    // Clicked in a list and canceled: nothing changes.
    h.get_by_label("Setup Area Transition…").click();
    h.run_steps(3);
    let west = h.get_by_label_contains("WP_WEST").accesskit_node().label().unwrap_or_default();
    assert!(west.len() > "WP_WEST".len(), "its name beside its tag: {west:?}");
    // Doors alone: no waypoint listed; then both again.
    // (The window's, in its group: the palette's types name Doors too.)
    h.get_by_label("Destinations Shown").get_by_label("Doors").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains("WP_WEST").is_none(), "doors alone");
    assert!(h.query_by_label("Available Waypoints:").is_none());
    h.get_by_label("Destinations Shown").get_by_label("All").click();
    h.run_steps(2);
    h.get_by_label_contains("WP_WEST").click();
    h.run_steps(2);
    h.get_by_label("Leads to the waypoint tagged WP_WEST");
    // A blueprint is no one placed object to lead back to: Current To
    // Target alone, and why.
    assert!(h.get_by_label("Both Ways").accesskit_node().is_disabled());
    assert!(h.get_by_label("Target To Current").accesskit_node().is_disabled());
    assert!(!h.get_by_label("Current To Target").accesskit_node().is_disabled());
    h.get_by_label_contains("can't be led back to");
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run_steps(3);
    assert_eq!(linked(&mut h), before);
    // On the map: the east waypoint, at 30, 20 of the area's 40 by 40 m.
    h.get_by_label("Setup Area Transition…").click();
    h.run_steps(3);
    let map = h.get_by_label("The area's map").rect();
    let east = egui::pos2(map.left() + map.width() * 0.75, map.bottom() - map.height() * 0.5);
    h.hover_at(east);
    h.run_steps(2);
    if let Some(dir) = shot_dir("ui-transition-shot") {
        let img = h.render().expect("render");
        img.save(dir.join("setup_transition.png")).unwrap();
    }
    press(&h, east, true, egui::Modifiers::NONE);
    press(&h, east, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.get_by_label("Leads to the waypoint tagged WP_EAST");
    h.get_all_by_label("OK").last().unwrap().click();
    h.run_steps(3);
    assert_eq!(linked(&mut h), ("WP_EAST".to_string(), 2));
    assert!(h.query_by_label("The area's map").is_none(), "closed");
}

/// A look (`MG_SHOT=1`): a dragon selected in an area, its box around it
/// as it stands.
#[test]
fn a_dragon_s_box_in_an_area() {
    use mg_module::instances::{Placement, Placing, instance};
    if std::env::var_os("MG_SHOT").is_none() {
        return;
    }
    let Some((mut h, area)) = area_harness("dragon-box") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("nw_drgred001", ResType::UTC).unwrap();
        let dragon = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [20.0, 20.0, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTC, &dragon, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Creature List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![(mg_area::ObjectKind::Creature, 0)];
        let o = view.orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) =
            (glam::Vec3::new(20.0, 20.0, 2.0), 0.6, 0.45, 28.0);
    }
    h.run_steps(6);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-dragon-box").join("dragon.png")).unwrap();
}

/// Ctrl + wheel over the view scales the selected placeable's model, as
/// Aurora's does: shown as the wheel turns, one command when Ctrl is let
/// go, and Undo takes it back whole (or drops it while it is under way).
/// A static placeable takes no scale; with nothing selected the wheel
/// does nothing, as Aurora's; with the pointer off the selection it
/// zooms (a builder's report: the view moved with Ctrl + drag, the
/// wheel turned to zoom scaled the placeable selected).
#[test]
fn ctrl_and_the_wheel_scale_what_is_selected() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("scale-wheel") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let pivot = Vec3::new(12.0, 20.0, 0.0);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [pivot.x, pivot.y, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    let scale = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let chest = &git.root.list("Placeable List").unwrap()[0];
        mg_area::VisualTransform::read(chest).map(|v| v.scale.x)
    };
    let distance = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().distance;
    let ctrl = egui::Modifiers::COMMAND;
    // The wheel turned with Ctrl held (and still held after).
    let turn = |h: &mut Harness<'_, Moonglow>, by: f32| {
        h.event(egui::Event::ModifiersChanged(ctrl));
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: ctrl,
        });
        h.run_steps(12);
    };
    let let_go = |h: &mut Harness<'_, Moonglow>| {
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(3);
    };
    let over = screen(&h, area, pivot);
    h.hover_at(over);
    h.run_steps(2);
    // Nothing selected: the wheel does nothing, as Aurora's.
    let far = distance(&h);
    turn(&mut h, 200.0);
    let_go(&mut h);
    assert_eq!(distance(&h), far, "the view stays");
    assert_eq!(scale(&mut h), None);
    // The chest selected, the pointer off it: the wheel zooms still.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    h.hover_at(screen(&h, area, pivot) + egui::vec2(160.0, 0.0));
    h.run_steps(2);
    let far = distance(&h);
    turn(&mut h, 200.0);
    let_go(&mut h);
    assert!(distance(&h) < far, "zoomed, the pointer off the chest");
    assert_eq!(scale(&mut h), None, "the chest keeps its size");
    // The pointer on it: it grows as the wheel turns, shown before it is
    // a command, and the view stays where it is.
    h.hover_at(screen(&h, area, pivot));
    h.run_steps(2);
    let far = distance(&h);
    turn(&mut h, 200.0);
    assert_eq!(scale(&mut h), None, "not a command while Ctrl is held");
    assert!(h.query_by_label_contains("Scale 1.").is_some(), "the status line says how large");
    turn(&mut h, 200.0);
    let_go(&mut h);
    let grown = scale(&mut h).expect("a visual transform");
    assert!(grown > 1.2 && grown < 2.0, "scaled {grown}");
    assert_eq!(distance(&h), far, "the wheel was the chest's, not the camera's");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Scale"));
    // One undo for the wheel's whole turn.
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(scale(&mut h), None, "one undo");
    // Turned the other way: smaller. Left to rest, it is a command too.
    turn(&mut h, -200.0);
    h.run_steps(40);
    let shrunk = scale(&mut h).expect("made a command when the wheel rests");
    assert!(shrunk < 0.9, "scaled {shrunk}");
    let_go(&mut h);
    // Saved while a turn is under way: the turn is part of what is saved.
    let_go(&mut h);
    turn(&mut h, 200.0);
    // (The wheel's turning is smoothed over some frames: all of it in.)
    h.run_steps(8);
    assert!(h.state().area_views[&area].wheel_scaling(), "still under way");
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    assert!(!h.state().area_views[&area].wheel_scaling(), "made a command by the save");
    let saved = scale(&mut h).expect("a command before the save");
    assert!(saved > shrunk, "scaled {saved}");
    assert!(!h.state().ws.as_ref().unwrap().is_modified(), "and saved");
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run_steps(3);
    let_go(&mut h);
    assert_eq!(scale(&mut h), Some(shrunk));
    // Undo while a turn is under way drops that, and no more.
    turn(&mut h, 200.0);
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run_steps(3);
    let_go(&mut h);
    assert_eq!(scale(&mut h), Some(shrunk), "the turn under way was dropped");
    // A static placeable takes no scale: the wheel zooms, and the status
    // line says why.
    let set = mg_edit::Edit::SetField {
        key: git_key,
        path: mg_edit::GffPath::root().item("Placeable List", 0),
        label: "Static".into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Static", vec![set])));
    h.run_steps(3);
    let far = distance(&h);
    turn(&mut h, 200.0);
    let_go(&mut h);
    assert!(distance(&h) < far, "zoomed");
    assert!(h.query_by_label_contains("static placeable takes no scale").is_some());
}

/// Replace Selected with This keeps what Update Instances keeps (Aurora's
/// remaking of a placed object): a trigger is replaced with its outline
/// where it was, a tilted placeable keeps its place, facing and visual
/// transform; the tag and the variables are the new blueprint's. Each
/// replacement is one step to undo.
#[test]
fn replaced_objects_keep_their_outline_and_transform() {
    use mg_area::{ObjectKind, VisualTransform};
    use mg_module::instances::{Placement, Placing, instance};
    let tilted = VisualTransform {
        scale: glam::Vec3::splat(0.7),
        rotate: glam::Vec3::new(30.0, 15.0, 0.0),
        translate: glam::Vec3::ZERO,
    };
    let outline = [[0.0, 0.0, 0.025], [6.0, 0.0, 0.025], [6.0, 4.0, 0.025], [0.0, 4.0, 0.025]];
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap()
        };
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut var = mg_gff::Struct::new(0);
        var.set("Name", mg_gff::Value::String(b"nOld".to_vec()));
        var.set("Type", mg_gff::Value::Dword(1));
        var.set("Value", mg_gff::Value::Int(1));
        let old = |mut s: mg_gff::Struct| {
            s.set("Tag", mg_gff::Value::String(b"OLD_ONE".to_vec()));
            s.set("VarTable", mg_gff::Value::List(vec![var.clone()]));
            s
        };
        let at = Placement { position: [10.0, 26.0, 0.0], rotation: 0.0 };
        let trigger = read("newgeneric", ResType::UTT).root;
        let trigger = old(instance(&placing, ResType::UTT, &trigger, at, &outline).unwrap());
        let at = Placement { position: [28.0, 30.0, 0.0], rotation: 1.2 };
        let chest = read("plc_chest1", ResType::UTP).root;
        let mut chest = old(instance(&placing, ResType::UTP, &chest, at, &[]).unwrap());
        chest.set("Static", mg_gff::Value::Byte(0));
        chest.set("VisTransformList", mg_area::edit::visual_transform_list(tilted));
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("TriggerList", mg_gff::Value::List(vec![trigger]));
        git.root.set("Placeable List", mg_gff::Value::List(vec![chest]));
        m.set_gff(git_key, &git).unwrap();
        // The blueprints to replace them with, in the custom palette.
        for (resref, from, t, name, tag) in [
            ("mg_zone", "newgeneric", ResType::UTT, "Mg Zone", "MG_ZONE"),
            ("mg_crate", "plc_chest1", ResType::UTP, "Mg Crate", "MG_CRATE"),
        ] {
            let key = ResKey::parse(resref, t).unwrap();
            let mut g = read(from, t);
            g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
            let label = if t == ResType::UTT { "LocalizedName" } else { "LocName" };
            let ls = LocString::from_text(Language::ENGLISH, Gender::Male, name);
            g.root.set(label, mg_gff::Value::LocString(ls));
            g.root.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
            g.root.set("PaletteID", mg_gff::Value::Byte(0));
            if t == ResType::UTP {
                g.root.set("Static", mg_gff::Value::Byte(0));
            }
            m.set_gff(key, &g).unwrap();
        }
        mg_module::palette::rebuild_custom_palettes(m, game).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("replace-kept", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let git_key = ResKey::new(area, ResType::GIT);
    let placed = |h: &mut Harness<'_, Moonglow>, list: &str| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list(list).unwrap()[0].clone()
    };
    let (trigger, chest) = (placed(&mut h, "TriggerList"), placed(&mut h, "Placeable List"));
    let dir = shot_dir("ui-replace-kept");
    if let Some(ref dir) = dir {
        let before = h.render().expect("render");
        before.save(dir.join("before.png")).unwrap();
    }
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Trigger, 0), (ObjectKind::Placeable, 0)];
    let replace = |h: &mut Harness<'_, Moonglow>, kind, name: &str| {
        let app = h.state_mut();
        app.palette.kind = kind;
        (app.palette.tiles, app.palette.custom) = (false, true);
        app.palette.filter = name.into();
        h.run_steps(3);
        h.get_by_label(name).click_secondary();
        h.run_steps(2);
        open_submenu(h, "Replace Selected");
        h.get_by_label("Replace Selected with This").click();
        h.run_steps(3);
    };
    use mg_module::palette::BlueprintKind;
    replace(&mut h, BlueprintKind::Trigger, "Mg Zone");
    let zone = placed(&mut h, "TriggerList");
    assert_eq!(zone.resref("TemplateResRef").unwrap().to_string(), "mg_zone");
    assert_eq!(zone.string("Tag"), Some(&b"MG_ZONE"[..]), "the blueprint's tag");
    assert!(zone.list("VarTable").unwrap_or(&[]).is_empty(), "the old one's variables go");
    assert_eq!(zone.list("Geometry"), trigger.list("Geometry"), "its outline");
    for f in ["XPosition", "YPosition", "ZPosition"] {
        assert_eq!(zone.float(f), trigger.float(f), "{f}");
    }
    assert_eq!(placed(&mut h, "Placeable List"), chest, "the chest is another type's");
    replace(&mut h, BlueprintKind::Placeable, "Mg Crate");
    let crate_ = placed(&mut h, "Placeable List");
    assert_eq!(crate_.string("Tag"), Some(&b"MG_CRATE"[..]));
    for f in ["X", "Y", "Z", "Bearing"] {
        assert_eq!(crate_.float(f), chest.float(f), "{f}");
    }
    assert_eq!(VisualTransform::read(&crate_), Some(tilted), "its visual transform");
    if let Some(ref dir) = dir {
        let after = h.render().expect("render");
        after.save(dir.join("after.png")).unwrap();
    }
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(placed(&mut h, "Placeable List"), chest, "one undo for the chest");
    assert_eq!(placed(&mut h, "TriggerList"), zone);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(placed(&mut h, "TriggerList"), trigger, "and one for the trigger");
}

/// With Onto Objects on (the toolbar), the see-through copy of what is
/// about to be placed lies on the placeable under the pointer, and is
/// placed there; off, on the ground under it (a builder's report on
/// 1.31.0: the copy lay under the table Drop onto Object would set it
/// on). Pictures in `target/test-output/ui-area-onto/`.
#[test]
fn onto_objects_places_on_the_placeable_under_the_pointer() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("onto") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = {
        let game = h.state().game.clone().unwrap();
        let bp = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
        let bp = Gff::read(&bp).unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let at = Placement { position: [25.0, 25.0, 0.0], rotation: 0.0 };
        instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap()
    };
    let insert = mg_edit::Edit::InsertItem {
        key: git,
        path: mg_edit::GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: chest,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![insert])));
    h.run_steps(6);
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.target = glam::Vec3::new(25.0, 25.0, 0.5);
        (o.pitch, o.yaw, o.distance) = (45f32.to_radians(), -60f32.to_radians(), 6.0);
    }
    h.state_mut().palette.selected = Some(ResKey::parse("plc_chest1", ResType::UTP).unwrap());
    h.run_steps(2);
    let dir = shot_dir("ui-area-onto");
    // On the chest's top, near its middle.
    let at = screen(&h, area, glam::Vec3::new(25.0, 25.0, 0.6));
    let shown_z = |h: &mut Harness<'_, Moonglow>, name: &str| {
        h.hover_at(at);
        h.run_steps(3);
        if let Some(ref dir) = dir {
            h.render().expect("render").save(dir.join(name)).unwrap();
        }
        h.state().area_views[&area].ghost_shown.as_ref().expect("the copy").position.z
    };
    let off = shown_z(&mut h, "off.png");
    assert!(off.abs() < 0.1, "off: on the ground, {off}");
    h.state_mut().settings.place_onto_objects = true;
    let on = shown_z(&mut h, "on.png");
    assert!(on > 0.3 && on < 2.0, "on: on the chest, {on}");
    // Placed where it showed.
    click_pos(&h, at);
    h.run_steps(3);
    let placed = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let list = ws.doc(&git).unwrap().root.list("Placeable List").unwrap().to_vec();
        list.iter().map(|p| p.float("Z").unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(placed.len(), 2, "{placed:?}");
    assert!(placed.iter().any(|z| (z - on).abs() < 0.05), "placed at {placed:?}, shown at {on}");
}

/// Drop onto Object (Shift+G) sets the selection on the placeable below
/// it, by the placeable's model (a builder's ask: a skeleton on an altar);
/// with nothing below, on the ground.
#[test]
fn shift_g_drops_the_selection_onto_the_placeable_below() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("drop-onto") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    tall_tree(&mut h);
    let git = ResKey::new(area, ResType::GIT);
    let chest = {
        let game = h.state().game.clone().unwrap();
        let bp = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
        let bp = Gff::read(&bp).unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let at = Placement { position: [25.0, 25.0, 0.0], rotation: 0.0 };
        instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap()
    };
    let set = |label: &str, value: f32| mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("WaypointList", 0),
        label: label.into(),
        value: Some(mg_gff::Value::Float(value)),
    };
    let edits = vec![
        mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item: chest,
        },
        set("XPosition", 25.0),
        set("YPosition", 25.0),
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    h.run_steps(6);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    let at = screen(&h, area, glam::Vec3::new(25.0, 25.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    let z = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("WaypointList").unwrap()[0].float("ZPosition").unwrap()
    };
    let ground = z(&mut h);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::G);
    h.run_steps(3);
    let top = z(&mut h);
    assert!(top > ground + 0.3 && top < ground + 2.0, "on the chest: {ground} → {top}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Drop onto Object"));
    // Beside it, on the ground.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Away",
        vec![set("XPosition", 15.0), set("ZPosition", 1.5)],
    )));
    h.run_steps(4);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::G);
    h.run_steps(3);
    assert!((z(&mut h) - ground).abs() < 0.3, "on the ground: {}", z(&mut h));
    // The chest's row in the module tree has Preview: the model viewer, as
    // it is placed. (The area opened out there by its arrow: with the
    // Outliner shown the tree does not open it out to follow the
    // selection, the owner's ruling of 2026-11-14.)
    if h.query_by_label("Placeables (1)").is_none() {
        h.get_by_label_contains("Placed Objects in ").click();
        h.run_steps(3);
    }
    h.get_by_label("Placeables (1)").click();
    h.run_steps(6);
    let row = h.get_by_label_contains("Chest").rect().center();
    h.hover_at(row);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    apart(&h, "Preview").click();
    h.run_steps(4);
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    assert!(h.state().dock.find_tab(&Tab::InstanceModel { area, path }).is_some());
}

/// Properties is the last item of every right-click menu that has one,
/// with Variables just before it where the menu has that, as Aurora's
/// menus end (a builder's ask: Jasperre's): a placed object's, a tile's,
/// a placed object's row in the module tree and an area's row there.
#[test]
fn properties_is_the_last_item_of_the_area_and_tree_menus() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("properties-last") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    tall_tree(&mut h);
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    let tail = |items: &[String], n: usize| items[items.len().saturating_sub(n)..].to_vec();
    // A waypoint in the area view.
    let on_it = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    right_click(&mut h, on_it);
    let items = menu_items(&h, "Properties");
    assert_eq!(tail(&items, 2), ["Variables…", "Properties"], "{items:?}");
    assert!(items.contains(&"Delete Delete".to_string()), "{items:?}");
    assert!(items.contains(&"Reuse".to_string()), "{items:?}");
    let reuse = submenu_items(&mut h, "Reuse", "Export as Blueprint…");
    assert!(reuse.contains(&"Export as Blueprint…".to_string()), "{reuse:?}");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // Its row in the module tree.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    h.run_steps(6);
    let row = h.query_all_by_label_contains("WAYPOINT").next().expect("a waypoint's row").rect();
    right_click(&mut h, row.center());
    let items = menu_items(&h, "Properties");
    // (A waypoint has no Preview.)
    assert_eq!(
        items,
        [
            "Go To",
            "Find in Palette",
            // (Nothing leads to it: in sight, gray.)
            "Go to What Leads Here",
            "Adjust Location…",
            "Copy",
            "Export as Blueprint…",
            "Delete",
            "Variables…",
            "Properties"
        ]
    );
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // The area's row in the module tree (left of the area's tab).
    let name = area.to_string();
    let row =
        h.get_all_by_label(&name).map(|n| n.rect()).min_by(|a, b| a.left().total_cmp(&b.left()));
    right_click(&mut h, row.expect("the area's row").center());
    let items = menu_items(&h, "Properties");
    assert_eq!(items.last().map(String::as_str), Some("Properties"), "{items:?}");
    assert_eq!(items.first().map(String::as_str), Some("Edit"), "the area's menu: {items:?}");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // A tile, in tile mode.
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    let tile = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    right_click(&mut h, tile);
    let items = menu_items(&h, "Tile Properties");
    assert_eq!(
        items,
        [
            "Next Tile Appearance N",
            "Previous Tile Appearance Shift+N",
            "Rotate Tile R",
            "Shift Height…",
            "Flatten Tiles…",
            "Fill Selected Tiles",
            "Fill Selected Tiles with Copied Tiles",
            "Select All Tiles Ctrl+A",
            "Show Another Tile…",
            "Delete",
            "Tile Properties"
        ]
    );
}

/// The area view's menu on a placed object and an area's menu in the
/// module tree keep runs of related commands in submenus of one level
/// (the owner's ask after 3.1.4, as the toolbar's Shadows and Walkmesh…
/// keep theirs behind one button): every command still offered, and one
/// of a submenu doing what it did.
#[test]
fn the_area_menus_group_related_commands_in_submenus() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("menu-submenus") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    let close = |h: &mut Harness<'_, Moonglow>| {
        for _ in 0..2 {
            h.key_press(egui::Key::Escape);
            h.run_steps(2);
        }
    };
    // A waypoint in the area view.
    let on_it = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    right_click(&mut h, on_it);
    let top = menu_items(&h, "Properties");
    assert_eq!(
        top,
        [
            // (A waypoint has no Preview, and one object no Arrange:
            // left out.)
            "Find in Palette",
            "Go to What Leads Here",
            "Focus Selection F",
            "Adjust Location…",
            "Position",
            "Lock",
            "Create Set…",
            "Cut Ctrl+X",
            "Copy Ctrl+C",
            "Paste Ctrl+V",
            "Add Light Here",
            "Set Start Location Here",
            "Test",
            "Reuse",
            "Delete Delete",
            "Variables…",
            "Properties"
        ]
    );
    assert_eq!(
        submenu_items(&mut h, "Position", "Random Facing"),
        [
            "Drop to Ground G",
            "Drop onto Object Shift+G",
            "Up to the Next Surface PageUp",
            "Down to the Next Surface PageDown",
            "Random Facing"
        ]
    );
    assert_eq!(
        submenu_items(&mut h, "Reuse", "Save as Prefab…"),
        ["Add to Palette", "Export as Blueprint…", "Save as Prefab…"]
    );
    assert_eq!(
        submenu_items(&mut h, "Test", "Test From Here"),
        ["Test From Here", "Test From Here, Choose Character"]
    );
    // Position › Random Facing turns it, as the item did at the top.
    let git = ResKey::new(area, ResType::GIT);
    let facing = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let w = &ws.doc(&git).unwrap().root.list("WaypointList").unwrap()[0];
        (w.float("XOrientation"), w.float("YOrientation"))
    };
    let before = facing(&mut h);
    open_submenu(&mut h, "Position");
    h.get_by_label("Random Facing").click();
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Random Facing"));
    assert_ne!(facing(&mut h), before);
    assert!(h.query_by_label("Drop to Ground G").is_none(), "the menu closed");
    // Both waypoints: Arrange's six, and Reuse has a prefab of them alone.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0), (mg_area::ObjectKind::Waypoint, 1)];
    h.run_steps(2);
    right_click(&mut h, on_it);
    assert_eq!(submenu_items(&mut h, "Arrange", "Face Alike").len(), 6);
    assert_eq!(submenu_items(&mut h, "Reuse", "Save as Prefab…"), ["Save as Prefab…"]);
    close(&mut h);
    // The area's row in the module tree (left of the area's tab).
    let name = area.to_string();
    let row =
        h.get_all_by_label(&name).map(|n| n.rect()).min_by(|a, b| a.left().total_cmp(&b.left()));
    right_click(&mut h, row.expect("the area's row").center());
    let top = menu_items(&h, "Properties");
    assert_eq!(
        top,
        [
            "Edit",
            "Edit Areas Together…",
            "Find References",
            "Fields",
            "Rename…",
            "Placeables",
            "Edit Copy…",
            "New Area…",
            "Export",
            "Delete…",
            "Properties"
        ]
    );
    assert_eq!(
        submenu_items(&mut h, "Placeables", "Make Placeables Dynamic"),
        ["Make Placeables Static", "Make Placeables Dynamic"]
    );
    let fields = submenu_items(&mut h, "Fields", &format!("Fields of {name}.git"));
    assert_eq!(fields, [format!("Fields of {name}.are"), format!("Fields of {name}.git")]);
    assert_eq!(
        submenu_items(&mut h, "Export", "Copy to Scratch Folder"),
        [
            "Export…",
            "Export as Files…",
            "Copy to Scratch Folder",
            "Export Model Files…",
            "Export Minimap…",
            "Export Minimap with Map Notes…"
        ]
    );
    // Fields › Fields of the .git opens its fields.
    open_submenu(&mut h, "Fields");
    h.get_by_label(&format!("Fields of {name}.git")).click();
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&Tab::Gff(git)).is_some());
}

/// Area Properties' shadow fields show in the view at once (the area read
/// anew at the edit: the sun's shadows as opaque as its Shadow Opacity),
/// and the header's Lighting popover's Sun and moon shadows takes them
/// away, kept for the views opened after.
#[test]
fn the_area_s_shadow_settings_show_at_once_and_the_switch_hides_them() {
    let Some((mut h, area)) = area_harness("shadows") else { return };
    let shadows = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        let model = view.model.as_ref().unwrap();
        let shown = mg_area::View {
            shadows: view.shadows,
            creature_shadows: view.creature_shadows,
            night: view.night,
            ..mg_area::View::of(model)
        };
        shown.shadows_of(&model.lighting)
    };
    h.state_mut().area_views.get_mut(&area).unwrap().night = false;
    let key = ResKey::new(area, ResType::ARE);
    let mut are = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    are.root.set("SunShadows", mg_gff::Value::Byte(1));
    are.root.set("ShadowOpacity", mg_gff::Value::Byte(40));
    let edit = mg_edit::Edit::SetResource { key, data: are.to_bytes().ok() };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("shadows", vec![edit])));
    h.run_steps(3);
    let s = shadows(&h).expect("the sun's shadows");
    assert!((s.opacity - 0.4).abs() < 1e-6, "{s:?}");
    area_click(&mut h, "Sun and Moon Shadows");
    area_click(&mut h, "Creature Shadows");
    h.run_steps(2);
    assert_eq!(shadows(&h), None);
    assert!(h.state().settings.no_shadows);
}

/// The Shadows split button's arrow opens the
/// kinds to choose under a Shadows title, its checkboxes choose them, kept
/// in the settings for the views opened after; a click on its switch
/// turns them all off and on again as they were.
#[test]
fn the_shadows_arrow_hangs_the_kinds_to_choose() {
    let Some((mut h, area)) = area_harness("shadow-kinds") else { return };
    let kinds = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        [v.shadows, v.creature_shadows, v.light_shadows]
    };
    assert_eq!(kinds(&h), [true; 3], "the defaults");
    unfolded_header(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("Shadows").click();
    h.run_steps(3);
    assert!(h.query_by_label("Light Shadows").is_some(), "open");
    let titled =
        h.query_all_by_label("Shadows").any(|g| g.query_by_label("Light Shadows").is_some());
    assert!(titled, "in a popover named Shadows");
    assert_eq!(kinds(&h), [true; 3], "opening it changes nothing");
    h.get_by_label("Light Shadows").click();
    h.run_steps(3);
    h.get_by_label("Creature Shadows").click();
    h.run_steps(3);
    assert_eq!(kinds(&h), [true, false, false]);
    let s = &h.state().settings;
    assert!(!s.no_shadows && s.no_creature_shadows && s.no_light_shadows);
    // A click on the switch: none; another: as they were.
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.query_by_label("Light Shadows").is_none(), "Escape closes it");
    area_click(&mut h, "Show Shadows");
    h.run_steps(2);
    assert_eq!(kinds(&h), [false; 3]);
    area_click(&mut h, "Show Shadows");
    h.run_steps(2);
    assert_eq!(kinds(&h), [true, false, false]);
}

/// The area harness's window made wide enough for the area header to
/// unfold its popovers into its row (section 5.3), and settled.
fn unfolded_header(h: &mut Harness<'_, Moonglow>) {
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(h);
    let places = mg_uikit::header::places(&h.ctx, AREA_HEADER);
    let lighting = places.iter().find(|(n, _)| n == "Lighting").map(|(_, p)| *p);
    assert_eq!(lighting, Some(mg_uikit::header::Place::Unfolded), "{places:?}");
}

/// With Creature shadows unticked, the Shadows menu's Light Shadows
/// is grayed out, its tooltip saying why, and keeps its tick (in the view
/// and the settings); ticking Creature shadows again brings it back as it
/// was (the review's R4, the owner's decision: the game's lights' shadows
/// are the creatures'). Light shadows alone leave the wide header's
/// Shadows switch off.
#[test]
fn light_shadows_are_grayed_out_without_creature_shadows() {
    let Some((mut h, area)) = area_harness("light-shadows-gray") else { return };
    let kinds = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        [v.shadows, v.creature_shadows, v.light_shadows]
    };
    let disabled =
        |h: &Harness<'_, Moonglow>| h.get_by_label("Light Shadows").accesskit_node().is_disabled();
    settle(&mut h);
    area_tool(&mut h, "Light Shadows");
    settle(&mut h);
    assert!(!disabled(&h), "with Creature shadows");
    h.get_by_label("Creature Shadows").click();
    settle(&mut h);
    assert_eq!(kinds(&h), [true, false, true], "Light shadows kept");
    assert!(disabled(&h), "grayed out without Creature shadows");
    assert!(!h.state().settings.no_light_shadows, "and kept in the settings");
    h.get_by_label("Light Shadows").hover();
    settle(&mut h);
    let why = "Check Creature Shadows first: creatures cast these";
    let started = std::time::Instant::now();
    while h.query_by_label(why).is_none() {
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "the tooltip says why");
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // (A click on it changes nothing.)
    h.get_by_label("Light Shadows").click();
    settle(&mut h);
    assert_eq!(kinds(&h), [true, false, true]);
    h.get_by_label("Creature Shadows").click();
    settle(&mut h);
    assert_eq!(kinds(&h), [true; 3], "back as it was");
    assert!(!disabled(&h));
    // Light shadows alone draw nothing: the wide header's Shadows switch
    // is off, and a click turns every kind on.
    h.get_by_label("Sun and Moon Shadows").click();
    settle(&mut h);
    h.get_by_label("Creature Shadows").click();
    settle(&mut h);
    assert_eq!(kinds(&h), [false, false, true]);
    close_area_popover(&mut h);
    unfolded_header(&mut h);
    let shadows = area_tool(&mut h, "Show Shadows").accesskit_node();
    assert_eq!(shadows.toggled(), Some(egui::accesskit::Toggled::False));
    area_click(&mut h, "Show Shadows");
    settle(&mut h);
    assert_eq!(kinds(&h), [true; 3]);
}

/// The shadows' quality: Fast (the shadow map) unless chosen; High in the
/// Shadows menu (as in Options › Area) is kept in the settings, and
/// the view is drawn again with the stencil volumes; Fast again, with
/// the map.
#[test]
fn the_shadows_quality_is_chosen_in_the_shadows_menu() {
    use mg_ui::settings::ShadowQuality;
    let Some((mut h, _area)) = area_harness("shadow-quality") else { return };
    let volumes = |h: &Harness<'_, Moonglow>| {
        h.state().viewport.as_ref().map(|vp| vp.renderer.shadow_volumes)
    };
    h.run_steps(2);
    assert_eq!(h.state().settings.shadow_quality, ShadowQuality::Fast);
    assert_eq!(volumes(&h), Some(false), "the map by default");
    area_tool(&mut h, "High").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.shadow_quality, ShadowQuality::High);
    assert_eq!(volumes(&h), Some(true), "drawn again with the volumes");
    area_tool(&mut h, "Fast").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.shadow_quality, ShadowQuality::Fast);
    assert_eq!(volumes(&h), Some(false));
}

/// What follows the pointer over the view (the coordinates in its corner,
/// the outline of tiles about to be pasted) is not drawn while the
/// pointer is over a window in front of the view: the ground under the
/// window is not where the pointer is. Pictures in
/// `target/test-output/ui-area-under-window/`.
#[test]
fn what_follows_the_pointer_stops_under_a_window() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness_on("under-window", "tic01", None) else { return };
    // Select Tiles first (the shelf's, which the window below may cover:
    // a window held to the screen's height is moved up over it).
    area_click(&mut h, "Select Tiles");
    assert!(h.state().area_views[&area].tile_mode, "Select Tiles");
    // A window of its own (the Faction Editor's: the palettes, the window
    // of before, are the Right Dock's panel and have none), out of the way
    // for now (the view as wide as it will be).
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    h.run_steps(3);
    let size = egui::vec2(300.0, 260.0);
    own_window(&mut h, &Tab::Factions, egui::pos2(10.0, 400.0), size);
    h.run();
    // A tile copied and about to be pasted.
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    click_pos(&h, at);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(1);
    assert!(h.state().area_views[&area].tile_pasting);
    // The pasted tile's gold outline: how much of it is in a picture.
    let gold = |img: &image::RgbaImage| {
        img.pixels()
            .filter(|p| {
                let [r, g, b, _] = p.0;
                r.abs_diff(240) < 24 && g.abs_diff(200) < 24 && b.abs_diff(60) < 40
            })
            .count()
    };
    let dir = mg_testkit::output_dir("ui-area-under-window");
    // Over the bare view: the outline and the coordinates follow.
    let centre = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    h.hover_at(centre);
    h.run_steps(3);
    let img = h.render().expect("render");
    img.save(dir.join("over-the-view.png")).unwrap();
    assert!(gold(&img) > 50, "the outline over the view");
    assert!(h.state().area_views[&area].pointer.is_some(), "the coordinates over the view");
    // The window moved over the view, the pointer on it near its left
    // edge: the tile under the pointer lies partly outside the window.
    own_window(&mut h, &Tab::Factions, centre - egui::vec2(20.0, size.y / 2.0), size);
    h.run();
    h.hover_at(centre + egui::vec2(10.0, 0.0));
    h.run_steps(3);
    h.run();
    let img = h.render().expect("render");
    img.save(dir.join("under-a-window.png")).unwrap();
    assert!(h.state().area_views[&area].pointer.is_none(), "no coordinates under a window");
    // (A few of the start location's marker's pixels are near gold.)
    let left = gold(&img);
    assert!(left < 20, "no outline under a window: {left} pixels of it");
    // Escape over the window is not the view's; over the view it puts
    // the paste down (`area_view::cancelled`, as a right click does).
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(h.state().area_views[&area].tile_pasting, "Escape over the window");
    h.hover_at(centre - egui::vec2(60.0, 0.0));
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().area_views[&area].tile_pasting, "Escape over the view");
}

/// The selection's handles seen from close by (a builder placing fruit
/// on a table, after 3.1.4: the Shift handles ran out of the view): the
/// turning ring, and with Shift the tilt rings, the arrows and the scale
/// handle, keep about the size on screen they have from farther off, all
/// in the view; at a usual distance as large as they were. The pictures
/// are in `target/test-output/ui-area-handles-close/`.
#[test]
fn the_handles_fit_the_view_when_the_camera_is_close() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("handles-close") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let pivot = Vec3::new(20.0, 12.0, 0.0);
    {
        // A chest that isn't static: it has every handle.
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: pivot.to_array(), rotation: 0.0 };
        let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        item.set("Static", mg_gff::Value::Byte(0));
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    let dir = shot_dir("ui-area-handles-close");
    // How far the handles reach from the chest on screen, at each
    // distance, with Shift and without.
    let (mut reach, mut out) = (Vec::new(), Vec::new());
    for (name, distance) in [("usual", 14.0), ("close", 1.2)] {
        {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            view.selection = vec![(ObjectKind::Placeable, 0)];
            let o = view.orbit.as_mut().unwrap();
            (o.target, o.yaw, o.pitch, o.distance) = (pivot + Vec3::Z * 0.4, 0.3, 0.5, distance);
        }
        for shift in [false, true] {
            let modifiers = if shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
            h.event(egui::Event::ModifiersChanged(modifiers));
            h.run_steps(3);
            let shot = format!("{name}_{}.png", if shift { "shift" } else { "ring" });
            if let Some(ref dir) = dir {
                let img = h.render().expect("render");
                img.save(dir.join(&shot)).unwrap();
            }
            let view = &h.state().area_views[&area];
            let (rect, middle) = (view.rect, view.screen_pos(pivot).expect("the chest in view"));
            let points = view.handle_points(shift);
            assert!(!points.is_empty(), "{shot}: the handles shown");
            let mut far = 0.0f32;
            for p in points {
                match p.filter(|p| rect.contains(*p)) {
                    Some(p) => far = far.max(p.distance(middle)),
                    None => out.push(format!("{shot}: a handle at {p:?} out of the view {rect:?}")),
                }
            }
            reach.push((shot, far));
        }
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(1);
    }
    assert!(out.is_empty(), "{} handles out of the view: {:?}", out.len(), out.first());
    // About as large close by as from farther off.
    for k in 0..2 {
        let ((usual, a), (close, b)) = (&reach[k], &reach[k + 2]);
        assert!(*b > a * 0.5 && *b < a * 2.0, "{close} reaches {b}, {usual} {a}");
    }
    // At a usual distance, as large as they were: a fourteenth of the
    // distance, about.
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.orbit.as_mut().unwrap().distance = 14.0;
    }
    h.run_steps(2);
    let view = &h.state().area_views[&area];
    let eye = view.orbit.unwrap().camera().eye;
    let radius = view.handle_radius_at(pivot).unwrap();
    assert!((radius - eye.distance(pivot) * 0.0765).abs() < 1e-3, "{radius} m");
}

/// A builder's report: Adjust Location moved a placeable only when Apply
/// was pressed. The view shows the window's values as they are changed
/// (the chest drawn where X puts it, nothing edited), Cancel puts it back
/// as it was, and Apply makes the edit.
#[test]
fn adjust_location_moves_the_object_as_its_numbers_change() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let chest = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(vec![item]));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("adjust-live", "ttr01", None, 4, None, &chest)
    else {
        return;
    };
    // (Tall: the chest and where it goes show below the window, which
    // opens in the middle.)
    h.set_size(egui::vec2(1500.0, 1200.0));
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = vec![(ObjectKind::Placeable, 0)];
    if let Some(o) = view.orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) = (Vec3::new(10.0, 22.5, 0.5), 12.0, -1.57, 0.9);
    }
    h.run_steps(20);
    let (was, goes) =
        (screen(&h, area, Vec3::new(12.0, 20.0, 0.4)), screen(&h, area, Vec3::new(8.0, 20.0, 0.4)));
    let picture = |h: &mut Harness<'_, Moonglow>| {
        h.run_steps(6);
        h.render().expect("render")
    };
    // How many pixels around `at` differ much between two pictures (the
    // grass's sway, a little).
    let differ = |a: &image::RgbaImage, b: &image::RgbaImage, at: egui::Pos2| {
        let ppp = a.width() as f32 / 1500.0;
        let (cx, cy) = ((at.x * ppp) as i64, (at.y * ppp) as i64);
        let r = (40.0 * ppp) as i64;
        let mut n = 0;
        for y in (cy - r).max(0)..(cy + r).min(a.height() as i64) {
            for x in (cx - r).max(0)..(cx + r).min(a.width() as i64) {
                let (p, q) = (a.get_pixel(x as u32, y as u32), b.get_pixel(x as u32, y as u32));
                if (0..3).any(|c| (i16::from(p[c]) - i16::from(q[c])).abs() > 60) {
                    n += 1;
                }
            }
        }
        n
    };
    // The window as Adjust Location… opens it on the chest.
    let window = |h: &Harness<'_, Moonglow>| {
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        let o = model.object(ObjectKind::Placeable, 0).unwrap();
        Some(mg_ui::area_tools::AdjustLocation {
            area,
            objects: vec![(ObjectKind::Placeable, 0)],
            position: o.position,
            bearing: o.rotation.to_degrees().rem_euclid(360.0),
            changed: [false; 4],
            visual: o.visual.unwrap_or_default(),
            visual_changed: mg_ui::area_tools::VisualChanged::default(),
            speed: 1.0,
            speed_changed: false,
            kept: Vec::new(),
            shaped: o.takes_visual_transform(),
            fixed: 0,
            fixed_shaped: 0,
            uneven: 0,
            start: false,
        })
    };
    let before = picture(&mut h);
    let undo = h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    h.state_mut().adjust = window(&h);
    h.run_steps(3);
    // X moved 4 m west, as typed into the window: drawn there at once.
    {
        let a = h.state_mut().adjust.as_mut().expect("the window");
        a.position.x = 8.0;
        a.changed[0] = true;
    }
    let moved = picture(&mut h);
    // (Both places in the view, clear of the window.)
    let bottom = h.get_by_label("Cancel").rect().bottom() + 12.0;
    let shown = h.state().area_views[&area].rect.shrink(40.0);
    assert!(shown.contains(was) && shown.contains(goes), "{was:?} {goes:?} out of {shown:?}");
    assert!(was.y > bottom && goes.y > bottom, "{was:?} {goes:?} under the window ({bottom})");
    let dir = mg_testkit::scratch_dir("ui-adjust-live");
    before.save(dir.join("before.png")).unwrap();
    moved.save(dir.join("moved.png")).unwrap();
    assert!(
        differ(&before, &moved, was) > 200,
        "gone from where it was: {}",
        differ(&before, &moved, was)
    );
    assert!(
        differ(&before, &moved, goes) > 200,
        "drawn where it goes: {}",
        differ(&before, &moved, goes)
    );
    assert_eq!(
        h.state().ws.as_ref().unwrap().can_undo().map(str::to_string),
        undo,
        "nothing edited"
    );
    // Cancel: back where it was.
    h.state_mut().adjust = None;
    let cancelled = picture(&mut h);
    cancelled.save(dir.join("cancelled.png")).unwrap();
    assert!(differ(&before, &cancelled, was) < 40, "back: {}", differ(&before, &cancelled, was));
    assert!(differ(&before, &cancelled, goes) < 40, "back: {}", differ(&before, &cancelled, goes));
    // Changed again and applied: the edit, and drawn there still.
    h.state_mut().adjust = window(&h);
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.x = 8.0;
        a.changed[0] = true;
    }
    h.run_steps(3);
    h.get_by_label("Apply").click();
    h.run_steps(4);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Adjust Location"));
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let x = model.object(ObjectKind::Placeable, 0).unwrap().position.x;
    assert!((x - 8.0).abs() < 1e-3, "{x}");
    let applied = picture(&mut h);
    assert!(differ(&moved, &applied, goes) < 40, "as shown before Apply");
}

/// A builder's ask: Page Up and Page Down move the selection to the next
/// flat surface above or below the first object selected, other
/// placeables' tops too (fruit dragged to a food stand, then Page Up onto
/// its counter). A chest on the ground at a table's middle goes onto the
/// table's top (its model's tabletop, from 0.8 m up to its edges' 0.9; at
/// the middle 0.85, as the picture shows it), not its underside, which
/// faces down; nothing is higher; Page Down
/// brings it back to the ground. A waypoint selected after it moves with
/// it, by as much.
#[test]
fn page_up_and_down_move_the_selection_to_the_next_surface() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    // A table (Table, placeables.2da row 97) and a chest at its middle.
    let placed = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let mut table = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        table.set("Appearance", mg_gff::Value::Dword(97));
        let chest = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(vec![table, chest]));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("surface-steps", "ttr01", None, 4, None, &placed)
    else {
        return;
    };
    let z = |h: &mut Harness<'_, Moonglow>, list: &str, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let o = &git.root.list(list).unwrap()[i];
        o.float("Z").or_else(|| o.float("ZPosition")).unwrap()
    };
    let (ground, post) = (z(&mut h, "Placeable List", 1), z(&mut h, "WaypointList", 0));
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = vec![(ObjectKind::Placeable, 1), (ObjectKind::Waypoint, 0)];
    h.run_steps(4);
    let over = screen(&h, area, Vec3::new(16.0, 16.0, 0.0));
    h.hover_at(over);
    h.run_steps(2);
    let key = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        h.run_steps(4);
    };
    key(&mut h, egui::Key::PageUp);
    let top = z(&mut h, "Placeable List", 1);
    // (A look from beside the table, low.)
    let dir = shot_dir("ui-surface-steps");
    if let Some(o) = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) = (Vec3::new(12.0, 20.0, 0.8), 4.0, -1.57, 0.25);
    }
    h.run_steps(10);
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("raised.png")).unwrap();
    }
    assert!((0.8..0.9).contains(&(top - ground)), "on the table's top: {top}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Raise to Surface"));
    let by = z(&mut h, "WaypointList", 0) - post;
    assert!((by - (top - ground)).abs() < 1e-4, "the waypoint moved with it: {by}");
    // Nothing higher at the table's middle.
    key(&mut h, egui::Key::PageUp);
    assert_eq!(z(&mut h, "Placeable List", 1), top);
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "No surface above it"));
    // Down: past the tabletop's underside, to the ground.
    key(&mut h, egui::Key::PageDown);
    let down = z(&mut h, "Placeable List", 1);
    assert!((down - ground).abs() < 0.02, "back on the ground: {down} ({ground})");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Lower to Surface"));
    // Ctrl + Page Up is the tab before's, not a step up.
    let before = h.state().ws.as_ref().unwrap().undo_depth();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::PageUp);
    h.run_steps(4);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), before);
}

/// The builder again: Page Up and Page Down move a blueprint about to be
/// placed too, its ghost before it is laid. With a chest chosen in the
/// palette and the pointer at a table's middle, its ghost is on the
/// ground; Page Up puts it on the tabletop (nothing is higher), Page Down
/// back on the ground, and a click places it where the ghost shows it.
#[test]
fn page_up_and_down_move_the_ghost_before_it_is_placed() {
    use glam::Vec3;
    // A table (Table, placeables.2da row 97).
    let placed = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let mut table = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        table.set("Appearance", mg_gff::Value::Dword(97));
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(vec![table]));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("ghost-steps", "ttr01", None, 4, None, &placed)
    else {
        return;
    };
    let ground = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("Placeable List").unwrap()[0].float("Z").unwrap()
    };
    let edits = h.state().ws.as_ref().unwrap().undo_depth();
    h.state_mut().palette.selected = Some(ResKey::parse("plc_chest1", ResType::UTP).unwrap());
    let over = screen(&h, area, Vec3::new(12.0, 20.0, 0.0));
    h.hover_at(over);
    h.run_steps(3);
    let ghost_z = |h: &Harness<'_, Moonglow>| {
        let ghost = h.state().area_views[&area].ghost_shown.clone().expect("a ghost");
        assert!(
            (ghost.position.truncate() - glam::Vec2::new(12.0, 20.0)).length() < 0.3,
            "at the table's middle: {}",
            ghost.position
        );
        ghost.position.z
    };
    assert!((ghost_z(&h) - ground).abs() < 0.02, "on the ground first: {}", ghost_z(&h));
    let key = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        h.run_steps(3);
    };
    key(&mut h, egui::Key::PageUp);
    let top = ghost_z(&h);
    assert!((0.8..0.9).contains(&(top - ground)), "on the table's top: {top}");
    // (A look from beside the table, low: the ghost on it.)
    let dir = shot_dir("ui-ghost-steps");
    let orbit = h.state().area_views[&area].orbit;
    if let Some(o) = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) = (Vec3::new(12.0, 20.0, 0.8), 4.0, -1.57, 0.25);
    }
    h.hover_at(screen(&h, area, Vec3::new(12.0, 20.0, 0.0)));
    h.run_steps(10);
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("ghost-on-the-table.png")).unwrap();
    }
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = orbit;
    h.hover_at(over);
    h.run_steps(3);
    assert!((ghost_z(&h) - top).abs() < 1e-3, "still on it: {}", ghost_z(&h));
    // Nothing higher; nothing is edited by the steps.
    key(&mut h, egui::Key::PageUp);
    assert!((ghost_z(&h) - top).abs() < 1e-3);
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "No surface above it"));
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), edits);
    key(&mut h, egui::Key::PageDown);
    assert!((ghost_z(&h) - ground).abs() < 0.02, "back on the ground: {}", ghost_z(&h));
    key(&mut h, egui::Key::PageUp);
    // Placed where it shows.
    click_at(&mut h, over);
    h.run_steps(4);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let list = git.root.list("Placeable List").unwrap();
    assert_eq!(list.len(), 2, "{:?}", h.state().log.entries);
    let z = list[1].float("Z").unwrap();
    assert!((z - top).abs() < 1e-3, "placed on the table: {z} ({top})");
}

/// One field of waypoint `i` of `area` set, as a command.
fn set_waypoint(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    i: usize,
    label: &str,
    value: mg_gff::Value,
) {
    let edit = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item("WaypointList", i),
        label: label.into(),
        value: Some(value),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(label, vec![edit])));
    h.run_steps(2);
}

/// The review's A7: an object moved in the view, the move undone and the
/// module saved while another tab was in front. The view, shown again,
/// compared the GIT with the one it had read whole (the same again) and
/// kept the object where the move had put it: it has it where the module
/// does.
#[test]
fn an_edit_undone_behind_another_tab_and_saved_is_undone_in_the_view() {
    let Some((mut h, area)) = area_harness("undone-behind") else { return };
    settle(&mut h);
    let x = |h: &Harness<'_, Moonglow>| {
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        model.object(mg_area::ObjectKind::Waypoint, 1).unwrap().position.x
    };
    assert!((x(&h) - 30.0).abs() < 1e-4);
    set_waypoint(&mut h, area, 1, "XPosition", mg_gff::Value::Float(33.0));
    assert!((x(&h) - 33.0).abs() < 1e-4, "moved in the view");
    // (The journal in front of it, in its pane.)
    let app = h.state_mut();
    let at = app.dock.find_tab(&Tab::Area(area)).unwrap();
    app.dock
        .set_focused_node_and_surface(egui_dock::NodePath { surface: at.surface, node: at.node });
    app.dock.push_to_focused_leaf(Tab::Journal);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert_eq!(waypoint(&mut h, area, 1).map(|w| w.0), Some(30.0), "undone in the module");
    let at = h.state().dock.find_tab(&Tab::Area(area)).unwrap();
    h.state_mut().dock.set_active_tab(at).expect("its tab");
    h.run_steps(3);
    assert!((x(&h) - 30.0).abs() < 1e-4, "and in the view: {}", x(&h));
}

/// Waypoint `i` of `area` taken out of its list, as a command made
/// elsewhere (the module tree's Delete, a plugin).
fn remove_waypoint(h: &mut Harness<'_, Moonglow>, area: ResRef, i: usize) {
    let edit = mg_edit::Edit::RemoveItem {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root(),
        list: "WaypointList".into(),
        index: i,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Remove", vec![edit])));
    h.run_steps(3);
}

/// [`area_harness`] with a third waypoint at (10, 20), the three tagged
/// `WP_A`, `WP_B` and `WP_C` in their list's order.
fn three_waypoints(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness(name)?;
    let git = ResKey::new(area, ResType::GIT);
    let mut third = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("WaypointList").unwrap()[0].clone()
    };
    third.set("XPosition", mg_gff::Value::Float(10.0));
    let edit = mg_edit::Edit::InsertItem {
        key: git,
        path: mg_edit::GffPath::root(),
        list: "WaypointList".into(),
        index: 2,
        item: third,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Third", vec![edit])));
    h.run_steps(3);
    for (i, tag) in ["WP_A", "WP_B", "WP_C"].into_iter().enumerate() {
        set_waypoint(&mut h, area, i, "Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
    }
    Some((h, area))
}

/// The tags of the waypoints selected in `area`'s view.
fn selected_tags(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<String> {
    let selection = h.state().area_views[&area].selection.clone();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let list = git.root.list("WaypointList").unwrap();
    (selection.iter())
        .map(|&(_, i)| String::from_utf8_lossy(list[i].string("Tag").unwrap()).into_owned())
        .collect()
}

/// The review's A5: the view's selection is its objects' kinds and places
/// in their lists, and stayed as it was when an object before one of
/// them was taken out or put back (Undo, Redo, a delete made elsewhere):
/// the yellow box jumped to the next object, and Delete or a drag acted
/// on that. The selection follows its objects, and lets go of one that
/// is gone.
#[test]
fn the_selection_follows_its_objects_through_undo_and_redo() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = three_waypoints("selection-follows") else { return };
    // The first deleted; the last (now the second of two) selected; Undo.
    remove_waypoint(&mut h, area, 0);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 1)];
    h.run_steps(2);
    assert_eq!(selected_tags(&mut h, area), ["WP_C"]);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 2)]);
    assert_eq!(selected_tags(&mut h, area), ["WP_C"], "the same waypoint after Undo");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run_steps(3);
    assert_eq!(selected_tags(&mut h, area), ["WP_C"], "and after Redo");
    // The selected one deleted elsewhere: let go of, not the next one.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 2)];
    h.run_steps(2);
    remove_waypoint(&mut h, area, 0);
    assert_eq!(selected_tags(&mut h, area), ["WP_C"]);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 1)]);
}

/// The review's A6: Adjust Location holds its objects by kind and place
/// in their lists too, and with the window open (it shows a live
/// preview, so the view is worked in meanwhile) an object deleted before
/// one of them sent OK's numbers to whatever stood in its place. The
/// window follows its objects, and closes when they are gone. The
/// outline being drawn anew (Redraw Polygon) follows its object alike.
#[test]
fn adjust_location_follows_its_object_when_one_before_it_is_deleted() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = three_waypoints("adjust-follows") else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 1)];
    h.run_steps(2);
    let at = h.state().area_views[&area].model.as_ref().unwrap();
    let at = at.object(ObjectKind::Waypoint, 1).unwrap().position;
    let at = screen(&h, area, at + glam::Vec3::new(0.0, 0.0, 0.02));
    h.hover_at(at);
    let right = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(right(true));
    h.event(right(false));
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    assert_eq!(h.state().adjust.as_ref().expect("the window").objects, [(ObjectKind::Waypoint, 1)]);
    // The first waypoint deleted by a command made elsewhere.
    remove_waypoint(&mut h, area, 0);
    let adjust = h.state_mut().adjust.as_mut().expect("still open");
    assert_eq!(adjust.objects, [(ObjectKind::Waypoint, 0)], "it follows WP_B");
    adjust.position.x = 12.5;
    adjust.changed = [true, false, false, false];
    h.get_by_label("OK").click();
    h.run_steps(3);
    let x_of = |h: &mut Harness<'_, Moonglow>, tag: &str| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let list = git.root.list("WaypointList").unwrap();
        let w = list.iter().find(|w| w.string("Tag") == Some(tag.as_bytes())).unwrap();
        w.float("XPosition").unwrap()
    };
    assert_eq!(x_of(&mut h, "WP_B"), 12.5, "the waypoint it was opened on moved");
    assert_eq!(x_of(&mut h, "WP_C"), 10.0, "not the one that took its place");
    // Opened again on WP_B, and WP_B itself deleted: the window closes.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    let at = screen(&h, area, glam::Vec3::new(12.5, 20.0, 0.02));
    h.hover_at(at);
    let right = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(right(true));
    h.event(right(false));
    h.run_steps(3);
    h.get_by_label("Adjust Location…").click();
    h.run_steps(3);
    assert!(h.state().adjust.is_some());
    h.state_mut().area_views.get_mut(&area).unwrap().redraw = Some((ObjectKind::Waypoint, 1));
    remove_waypoint(&mut h, area, 0);
    assert!(h.state().adjust.is_none(), "closed with its object");
    assert_eq!(
        h.state().area_views[&area].redraw,
        Some((ObjectKind::Waypoint, 0)),
        "an outline being drawn anew follows its object"
    );
    remove_waypoint(&mut h, area, 0);
    assert_eq!(h.state().area_views[&area].redraw, None, "and is let go of with it");
}

/// The review's A13: a Ctrl + wheel scaling still under way when its
/// object is cut (Ctrl+X, within the wheel's rest) was made a command in
/// the next frame, of the object that had taken its place in the list: a
/// Scale step on a placeable never touched. The scaling goes with what
/// is deleted, and the next placeable keeps its size.
#[test]
fn a_wheel_scaling_under_way_is_not_given_to_the_next_object_by_a_cut() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("scale-wheel-cut") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let pivot = Vec3::new(12.0, 20.0, 0.0);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let edits = [pivot.x, 28.0]
            .into_iter()
            .enumerate()
            .map(|(index, x)| {
                let at = Placement { position: [x, pivot.y, 0.0], rotation: 0.0 };
                let item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
                mg_edit::Edit::InsertItem {
                    key: git_key,
                    path: mg_edit::GffPath::root(),
                    list: "Placeable List".into(),
                    index,
                    item,
                }
            })
            .collect();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let chests = |h: &mut Harness<'_, Moonglow>| -> Vec<Option<f32>> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let list = git.root.list("Placeable List").unwrap();
        list.iter().map(|c| mg_area::VisualTransform::read(c).map(|v| v.scale.x)).collect()
    };
    let ctrl = egui::Modifiers::COMMAND;
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    h.hover_at(screen(&h, area, pivot));
    h.run_steps(2);
    h.event(egui::Event::ModifiersChanged(ctrl));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 200.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: ctrl,
    });
    h.run_steps(8);
    assert!(h.state().area_views[&area].wheel_scaling(), "under way");
    let steps = h.state().ws.as_ref().unwrap().undo_depth();
    // Cut, Ctrl still held.
    h.key_press_modifiers(ctrl, egui::Key::X);
    h.run_steps(3);
    assert_eq!(chests(&mut h), [None], "one chest left, the size it had");
    assert!(!h.state().area_views[&area].wheel_scaling(), "the scaling went with its object");
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(40);
    assert_eq!(chests(&mut h), [None], "nor scaled once the wheel has rested");
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!((ws.undo_depth(), ws.can_undo()), (steps + 1, Some("Delete")));
}

/// The tags of `area`'s waypoints, in their list's order.
fn waypoint_tags(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<String> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let list = git.root.list("WaypointList").unwrap();
    list.iter().map(|w| String::from_utf8_lossy(w.string("Tag").unwrap()).into_owned()).collect()
}

/// The review's A8: Update Instances, Find and Replace Text and Find
/// Instance keep what they found by place in a list or by path, and
/// acted on whatever stood there once the module had changed under
/// their windows: an unticked instance was made again from its
/// blueprint, a text replaced in another object's field, a double click
/// went to another object. Each says the module changed and does
/// nothing until it has found again; and an object to go to that is
/// gone is forgotten, not gone to when another gets its place.
#[test]
fn results_found_before_the_module_changed_are_not_acted_on() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = three_waypoints("stale-results") else { return };
    let blueprint = ResKey::parse("nw_waypoint001", ResType::UTW).unwrap();
    // Update Instances: three listed, the last unticked to keep its tag.
    h.state_mut().update_instances_of(vec![blueprint]);
    let mut draft = h.state_mut().update_draft.take().expect("the window");
    assert_eq!(draft.objects.len(), 3);
    draft.objects[2].on = false;
    h.state_mut().update_draft = Some(draft.clone());
    h.run_steps(2);
    assert!(h.query_by_label("Update 2").is_some());
    // Find and Replace Text: the tags with WP_B in them.
    let mut text = mg_ui::bulk::TextReplace::default();
    (text.find, text.with) = ("WP_B".into(), "WP_X".into());
    text.kinds = vec![mg_module::text::TextKind::Tag];
    h.state_mut().find_text(&mut text);
    assert_eq!(text.hits.len(), 1, "{:?}", text.hits);
    // Find Instance: the three waypoints.
    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label("Find Instance…").click();
    h.run_steps(2);
    type_into_hint(&mut h, "tag", "wp_");
    h.run_steps(2);
    h.get_by_label("Search").click();
    h.run_steps(2);
    assert_eq!(h.state().find_instance.as_ref().unwrap().results.len(), 3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.run_steps(3);
    // (Both windows' lists, as they are laid out.)
    if let Some(dir) = shot_dir("ui-area-stale-results") {
        h.render().expect("render").save(dir.join("windows.png")).unwrap();
    }

    // The first waypoint deleted elsewhere, the windows open.
    remove_waypoint(&mut h, area, 0);
    assert_eq!(waypoint_tags(&mut h, area), ["WP_B", "WP_C"]);
    // Update: nothing, though WP_C stands where the ticked WP_B stood.
    assert_eq!(h.state_mut().apply_update(&draft), 0);
    h.run_steps(2);
    assert_eq!(waypoint_tags(&mut h, area), ["WP_B", "WP_C"], "none made again");
    assert!(h.query_by_label("Update 2").is_some_and(|b| b.accesskit_node().is_disabled()));
    let log = |h: &Harness<'_, Moonglow>, part: &str| {
        h.state().log.entries.iter().any(|(_, m)| m.contains(part))
    };
    assert!(log(&h, "Update Instances: Objects were added to or removed from these areas"));
    // (Find Instance's window is over it.)
    h.get_by_label("List Again").click_accesskit();
    h.run_steps(2);
    assert_eq!(h.state().update_draft.as_ref().expect("listed again").objects.len(), 2);
    h.state_mut().update_draft = None;
    // Replace: nothing, though the hit's path leads to WP_C now.
    assert_eq!(h.state_mut().replace_text(&text), 0);
    h.run_steps(2);
    assert_eq!(waypoint_tags(&mut h, area), ["WP_B", "WP_C"]);
    assert!(log(&h, "Replace: the module changed since the text was found"));
    h.state_mut().find_text(&mut text);
    assert_eq!(h.state_mut().replace_text(&text), 1, "found again, it replaces");
    h.run_steps(2);
    assert_eq!(waypoint_tags(&mut h, area), ["WP_X", "WP_C"]);
    // Find Instance: a double click on the last result (WP_C, third as
    // found) goes nowhere, and the results are found again.
    dock_high(&mut h, 320);
    settle(&mut h);
    let rows: Vec<egui::Rect> = h.get_all_by_label("Waypoint WP_C").map(|n| n.rect()).collect();
    let at = rows.last().expect("its row").center();
    h.hover_at(at);
    for _ in 0..2 {
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
    }
    h.run_steps(4);
    assert!(h.state().area_focus.is_none());
    assert!(h.state().area_views[&area].selection.is_empty(), "gone to nothing");
    assert!(log(&h, "Find Instance: objects were added to or removed from"));
    let found = h.state().find_instance.as_ref().unwrap().results.clone();
    assert_eq!(found.len(), 2, "searched again: {found:?}");
    assert_eq!((found[1].index, found[1].tag.as_str()), (1, "WP_C"));
    // An object to go to that the area no longer has is forgotten.
    h.state_mut().area_focus = Some((area, ObjectKind::Waypoint, 7));
    h.run_steps(2);
    assert!(h.state().area_focus.is_none());
}

/// The review's A18: Find Instance laid out every result every frame
/// (four labels a row: with nothing typed, every placed object of the
/// module). Only the rows in sight are laid out, and the count still
/// says how many were found.
#[test]
fn find_instance_lays_out_the_results_in_sight() {
    let dir = mg_testkit::scratch_dir("ui-find-instance-rows");
    let path = sample_module(&dir);
    let mut app = app_with(vec![]);
    app.open_module(&path);
    let mut find = mg_ui::area_tools::FindInstance::default();
    find.results = (0..5000)
        .map(|index| mg_ui::area_tools::Found {
            kind: mg_area::ObjectKind::Placeable,
            index,
            area: ResRef::from_str("start").unwrap(),
            tag: format!("TREE_{index}"),
            template: "mg_tree".into(),
        })
        .collect();
    find.searched = true;
    app.find_instance = Some(find);
    let mut h = harness(app, 1000.0, 700.0);
    settle(&mut h);
    // (M4's U28: in Search Results, opened by its command.)
    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label("Find Instance…").click();
    dock_high(&mut h, 340);
    settle(&mut h);
    in_dock(&h, "5000 objects found");
    in_dock(&h, "Placeable TREE_0");
    let rows = h.query_all_by_label_contains("Placeable TREE_").count();
    assert!((5..60).contains(&rows), "{rows} rows laid out");
    let (from, end) = h.state().search_results.instance_rows_seen();
    assert_eq!(end - from, rows, "the rows seen are those laid out");
}

/// The review's A16: the boxes of a large selection are drawn as one
/// mesh (twelve shapes an object before), and a drag of it poses a copy
/// of the model kept from frame to frame. A hundred and twenty chests
/// selected show their amber boxes; dragged a step at a time, each is
/// drawn where the drag has it, and let go, each has moved by as much.
#[test]
fn a_large_selection_is_boxed_and_dragged_as_a_few_objects_are() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("large-selection") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let at = |i: usize| Vec3::new(6.0 + (i % 12) as f32 * 2.5, 6.0 + (i / 12) as f32 * 2.5, 0.0);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let edits = (0..120)
            .map(|index| {
                let p = at(index);
                let place = Placement { position: [p.x, p.y, 0.0], rotation: 0.0 };
                let item = instance(&placing, ResType::UTP, &chest, place, &[]).unwrap();
                mg_edit::Edit::InsertItem {
                    key: git_key,
                    path: mg_edit::GffPath::root(),
                    list: "Placeable List".into(),
                    index,
                    item,
                }
            })
            .collect();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let all: Vec<_> = (0..120).map(|i| (ObjectKind::Placeable, i)).collect();
    h.state_mut().area_views.get_mut(&area).unwrap().selection = all;
    // (No turning rings: the press below is on a chest, to move them.)
    h.state_mut().settings.no_turn_ring = true;
    settle(&mut h);
    let dir = mg_testkit::scratch_dir("ui-area-large-selection-shots");
    let amber = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let image = h.render().expect("render");
        image.save(dir.join(name)).unwrap();
        // (The selection's amber box, M4's U7: 1 point over a dark edge,
        // the 2 point yellow box it was.)
        image
            .pixels()
            .filter(|p| p.0[0] > 200 && (130..215).contains(&p.0[1]) && p.0[2] < 90)
            .count()
    };
    let boxed = amber(&mut h, "selected.png");
    assert!(boxed > 3000, "the boxes of 120 chests: {boxed} amber pixels");
    // Dragged 5 m east by the first chest's foot, a step a frame.
    let on = screen(&h, area, at(0) + Vec3::Z * 0.02);
    let to = screen(&h, area, at(0) + Vec3::new(5.0, 0.0, 0.02));
    h.hover_at(on);
    h.run_steps(2);
    press(&h, on, true, egui::Modifiers::NONE);
    for k in 1..=5 {
        h.hover_at(on + (to - on) * (k as f32 / 5.0));
        h.run_steps(1);
        let posed = h.state().area_views[&area].dragged();
        assert_eq!(posed.len(), 120, "step {k}");
    }
    assert!(amber(&mut h, "dragged.png") > 3000);
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move"));
    let ws = h.state_mut().ws.as_mut().unwrap();
    let list = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
    for (i, chest) in list.iter().enumerate() {
        let (x, y) = (chest.float("X").unwrap(), chest.float("Y").unwrap());
        let was = at(i);
        assert!((x - was.x - 5.0).abs() < 0.1 && (y - was.y).abs() < 0.1, "chest {i}: {x}, {y}");
    }
}

/// The review's A17: the dab the brush would lay was worked out anew
/// every frame the pointer rested on the view, and every one of its
/// placeables posed see-through, hundreds or thousands of them. It is
/// worked out once while nothing it comes of changes; the first few
/// hundred are drawn, the status line says how many more are laid, and
/// the click lays them all.
#[test]
fn the_next_dab_is_worked_out_once_and_drawn_in_part() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("paint-forest") else { return };
    let shrub = ResKey::parse("plc_shrub", ResType::UTP).unwrap();
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(shrub);
        app.paint = true;
        app.settings.paint = mg_ui::settings::PaintSettings {
            radius_cm: 1500,
            density: 100,
            spacing_cm: 10,
            flow: 100,
            ..Default::default()
        };
    }
    let over = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(over);
    settle(&mut h);
    let paint = |h: &Harness<'_, Moonglow>| {
        let p = &h.state().area_views[&area].paint;
        (p.shown, p.more, p.worked)
    };
    let (shown, more, worked) = paint(&h);
    assert!(shown > 500, "a dab of a forest: {shown}");
    assert_eq!(more, shown - 400, "the first four hundred drawn");
    h.get_by_label_contains(&format!("{more} more are laid than are drawn"));
    // The pointer resting: the same dab, not worked out again.
    h.run_steps(10);
    assert_eq!(paint(&h), (shown, more, worked));
    // Turned (Q), it is another: worked out once more.
    h.key_press(egui::Key::Q);
    h.run_steps(3);
    assert_eq!(paint(&h).2, worked + 1);
    // A click lays all of them.
    press(&h, over, true, egui::Modifiers::NONE);
    press(&h, over, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let laid = git.root.list("Placeable List").map_or(0, <[_]>::len);
    assert!(laid > 500, "{laid} laid");
}

/// The review's A25: Create Set (and Create Waypoint) and Find Instance
/// read every area's GIT into the workspace, where they stayed until the
/// next save. They read the areas not open from the module's copy, and
/// keep no document of them: another area's waypoint still counts (the
/// set goes on from its `Patrol_01`), and is found, and its GIT is not
/// among the workspace's documents after either.
#[test]
fn create_set_and_find_instance_keep_no_other_area_s_document() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let other = ResRef::from_str("elsewhere").unwrap();
    let prepare = |m: &mut Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::new::{AreaSpec, add_area};
        let spec = AreaSpec {
            name: "Elsewhere".into(),
            tileset: ResRef::from_str("ttr01").unwrap(),
            width: 2,
            height: 2,
        };
        let made = add_area(m, game, &spec, &mut fastrand::Rng::with_seed(3)).unwrap();
        // (The first area's waypoint, tagged, as the other area's.)
        let from = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
        let mut waypoint = from.root.list("WaypointList").unwrap()[0].clone();
        waypoint.set("Tag", mg_gff::Value::String(b"Patrol_01".to_vec()));
        let key = ResKey::new(made, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        git.root.set("WaypointList", mg_gff::Value::List(vec![waypoint]));
        m.set_gff(key, &git).unwrap();
        assert_eq!(made, ResRef::from_str("elsewhere").unwrap());
    };
    let Some((mut h, area)) = area_harness_with("other-areas", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let other_git = ResKey::new(other, ResType::GIT);
    let kept =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().loaded(&other_git).is_some();
    assert!(!kept(&h));
    // Create Set on the first waypoint: Patrol_02, after the other area's.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    let over = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(over);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: over,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Create Set…").click();
    h.run_steps(2);
    type_into_hint(&mut h, "set name", "Patrol");
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert_eq!(waypoint_tags(&mut h, area)[0], "Patrol_02");
    assert!(!kept(&h), "the other area's GIT read, not kept");
    // Find Instance finds both, in both areas.
    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label("Find Instance…").click();
    h.run_steps(2);
    type_into_hint(&mut h, "tag", "patrol");
    h.run_steps(2);
    h.get_by_label("Search").click();
    h.run_steps(2);
    let found = h.state().find_instance.as_ref().unwrap().results.clone();
    let places: Vec<(ResRef, &str)> = found.iter().map(|f| (f.area, f.tag.as_str())).collect();
    assert_eq!(places, [(other, "Patrol_01"), (area, "Patrol_02")]);
    assert!(!kept(&h), "nor by the search");
}

/// The review's A11: the pointer over the void around an area is over
/// the ground's plane, which has no end. A drag let go there moved the
/// selection off the area (kilometers, with the view pitched low), a
/// paste clicked there put its objects there, and Set Start Location
/// Here started the module off its walkmesh. Even with placeables free
/// to cross the edge, a waypoint stops there. Nothing is pasted and the
/// area's menu sets no start location on the void.
#[test]
fn the_placeable_drag_option_still_keeps_waypoints_and_pastes_in_the_area() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("off-the-area") else { return };
    h.state_mut().settings.drag_outside_area = true;
    // (The area is 40 m a side: a point 8 m east of it, in the view.)
    let void = screen(&h, area, Vec3::new(48.0, 20.0, 0.0));
    assert!(h.state().area_views[&area].rect.contains(void), "the void is in the view");
    // The first waypoint dragged from (20, 20) out there, and let go.
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(on);
    press(&h, on, true, egui::Modifiers::NONE);
    press(&h, on, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    press(&h, on, true, egui::Modifiers::NONE);
    for k in 1..=5 {
        h.hover_at(on + (void - on) * (k as f32 / 5.0));
        h.run_steps(1);
    }
    press(&h, void, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let (x, y, _) = waypoint(&mut h, area, 0).unwrap();
    assert!((x - 40.0).abs() < 0.05 && (y - 20.0).abs() < 0.5, "at the edge: {x}, {y}");
    // A paste clicked on the void puts nothing down, and goes on.
    let count = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").unwrap().len()
    };
    h.hover_at(screen(&h, area, Vec3::new(15.0, 30.0, 0.0)));
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    h.hover_at(void);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].pasted_shown, 0, "no see-through copy out there");
    press(&h, void, true, egui::Modifiers::NONE);
    press(&h, void, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(count(&mut h), 2, "nothing pasted");
    assert!(h.state().area_views[&area].pasting, "still in hand");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    // The area's menu opened on the void sets no start location there.
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: void,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.query_by_label("Set Start Location Here").is_none());
    // And on the area, it does.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    let inside = screen(&h, area, Vec3::new(30.0, 30.0, 0.0));
    h.hover_at(inside);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: inside,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.query_by_label("Set Start Location Here").is_some());
}

/// The review's A12: a key that changes the mode in the middle of a drag
/// (here Rotate Tile's, which takes the tile tool in hand) left the drag
/// held with nothing reading it: the object stayed drawn where it had
/// been dragged while the module had it where it was, and Escape, putting
/// the tool down, made the move a step then. The drag is let go of as the
/// mode changes: the object is drawn where the module has it, and no
/// step is made, then or later.
#[test]
fn a_drag_is_let_go_of_when_a_key_changes_the_mode() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("drag-then-key") else { return };
    let was = waypoint(&mut h, area, 0).unwrap();
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(on);
    press(&h, on, true, egui::Modifiers::NONE);
    press(&h, on, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);
    let undo = h.state().ws.as_ref().unwrap().undo_depth();
    let on = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    let to = screen(&h, area, Vec3::new(26.0, 20.0, 0.02));
    press(&h, on, true, egui::Modifiers::NONE);
    for k in 1..=3 {
        h.hover_at(on + (to - on) * (k as f32 / 4.0));
        h.run_steps(1);
    }
    assert_eq!(h.state().area_views[&area].dragged().len(), 1, "dragged");
    // Rotate Tile's key, the button still down.
    h.key_press(egui::Key::R);
    h.run_steps(2);
    assert!(h.state().palette.tile_brush.is_some(), "the tile tool in hand");
    assert!(h.state().area_views[&area].dragged().is_empty(), "the drag let go of");
    h.hover_at(to);
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    // The tool put down again: no move made then either.
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().palette.tile_brush.is_none());
    assert!(h.state().area_views[&area].dragged().is_empty());
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), undo, "no step");
    assert_eq!(waypoint(&mut h, area, 0), Some(was));
}

/// The review's A14: Alt + left drag moved the view in the objects' mode
/// only (GitHub issue 25). With Paint on it did nothing, in Select Tiles
/// it dragged a box over the tiles, and with a tile brush in hand it
/// painted. It moves the view in each, and nothing else: one rule, kept
/// by the camera.
#[test]
fn alt_and_a_drag_moves_the_view_in_every_mode() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("alt-pan-modes") else { return };
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let revision = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().revision();
    let alt = egui::Modifiers::ALT;
    // Alt + left drag 6 m east over bare ground: how far the view moved.
    let drag = |h: &mut Harness<'_, Moonglow>| {
        let before = orbit(h);
        let (a, b) = (
            screen(h, area, Vec3::new(10.0, 10.0, 0.0)),
            screen(h, area, Vec3::new(16.0, 10.0, 0.0)),
        );
        h.event(egui::Event::ModifiersChanged(alt));
        h.hover_at(a);
        let button = egui::PointerButton::Primary;
        h.event(egui::Event::PointerButton { pos: a, button, pressed: true, modifiers: alt });
        for k in 1..=6 {
            h.hover_at(a + (b - a) * (k as f32 / 6.0));
            h.step();
        }
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        press(h, b, false, egui::Modifiers::NONE);
        h.run_steps(3);
        let moved = orbit(h).target - before.target;
        h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(before);
        h.run_steps(2);
        moved
    };
    let panned = |moved: Vec3| (moved.x + 6.0).abs() < 0.6 && moved.y.abs() < 0.6;
    let unchanged = revision(&h);
    // Paint on, a placeable chosen.
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(ResKey::parse("plc_shrub", ResType::UTP).unwrap());
        app.paint = true;
    }
    h.run_steps(2);
    let moved = drag(&mut h);
    assert!(panned(moved), "with Paint on: {moved:?}");
    assert_eq!(revision(&h), unchanged, "nothing painted");
    {
        let app = h.state_mut();
        app.paint = false;
        app.palette.selected = None;
    }
    // Select Tiles.
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    assert!(h.state().area_views[&area].tile_mode);
    let moved = drag(&mut h);
    assert!(panned(moved), "in Select Tiles: {moved:?}");
    assert!(h.state().area_views[&area].tile_selection.is_empty(), "no tiles boxed");
    // A terrain brush in hand (the Eraser, by its key: out of Select
    // Tiles).
    h.hover_at(screen(&h, area, Vec3::new(25.0, 25.0, 0.0)));
    h.run_steps(1);
    h.key_press(egui::Key::X);
    h.run_steps(3);
    assert!(h.state().palette.tile_brush.is_some());
    let moved = drag(&mut h);
    assert!(panned(moved), "with a tile brush: {moved:?}");
    assert_eq!(revision(&h), unchanged, "no tile erased");
}

/// The review's A29: objects about to be pasted are shown as see-through
/// copies and as outlines, and each asked where the pointer is on its
/// own: with the pointer over a window in front of the view, the copies
/// stopped and the outlines were still drawn, on the ground under the
/// window. Both go by the pointer over the view itself. Pictures in
/// `target/test-output/ui-area-paste-under-window/`.
#[test]
fn a_paste_s_outlines_stop_under_a_window_as_its_copies_do() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("paste-under-window") else { return };
    // (A window of its own: the Faction Editor's, the palettes' of before
    // being the Right Dock's panel.)
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    h.run_steps(3);
    let size = egui::vec2(300.0, 260.0);
    own_window(&mut h, &Tab::Factions, egui::pos2(10.0, 400.0), size);
    h.run();
    // The two waypoints copied, about to be pasted.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    let centre = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(centre);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(3);
    assert!(h.state().area_views[&area].pasting);
    // The paste's outlines are of their own blue: how much of it shows.
    let blue = |img: &image::RgbaImage| {
        img.pixels()
            .filter(|p| {
                let [r, g, b, _] = p.0;
                r.abs_diff(120) < 24 && g.abs_diff(230) < 24 && b.abs_diff(255) < 24
            })
            .count()
    };
    let dir = mg_testkit::output_dir("ui-area-paste-under-window");
    let img = h.render().expect("render");
    img.save(dir.join("over-the-view.png")).unwrap();
    let over = blue(&img);
    assert!(over > 50, "the outlines over the view: {over}");
    assert_eq!(h.state().area_views[&area].pasted_shown, 2, "and the copies");
    // The window over the view, the pointer on it near its left edge.
    own_window(&mut h, &Tab::Factions, centre - egui::vec2(20.0, size.y / 2.0), size);
    h.run();
    h.hover_at(centre + egui::vec2(10.0, 0.0));
    h.run_steps(3);
    h.run();
    let img = h.render().expect("render");
    img.save(dir.join("under-a-window.png")).unwrap();
    assert_eq!(h.state().area_views[&area].pasted_shown, 0, "no copies under a window");
    let left = blue(&img);
    assert!(left * 10 < over, "nor outlines: {left} pixels of {over}");
}

/// A PCM WAVE a builder might keep as a custom music track: 16-bit stereo,
/// 44.1 kHz, a tenth of a second of two tones.
pub(crate) fn pcm_track() -> Vec<u8> {
    let mut data = Vec::new();
    for i in 0..4410u32 {
        let t = i as f32 / 44100.0;
        for hz in [440.0f32, 660.0] {
            let v = (t * hz * std::f32::consts::TAU).sin() * 0.5;
            data.extend(((v * 32767.0) as i16).to_le_bytes());
        }
    }
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    for n in [1u16, 2] {
        out.extend(n.to_le_bytes());
    }
    for n in [44100u32, 44100 * 4] {
        out.extend(n.to_le_bytes());
    }
    for n in [4u16, 16] {
        out.extend(n.to_le_bytes());
    }
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

/// A channel's track and whether it loops.
type Music = Option<(ResRef, bool)>;

/// What a channel played, what the log said, and the file it was given.
type Heard = (Music, Vec<String>, Option<std::sync::Arc<[u8]>>);

/// What the area view does with an area whose music (`music`) or ambient
/// sound is a custom ambientmusic.2da (ambientsound.2da) row naming
/// `mg_track`, with `files` (names and bytes) in the module: what the
/// channel plays, what the log said, and the file it got. Turning the sound
/// off and on again after the first look is part of it, so that what the
/// log says twice shows.
fn custom_row(name: &str, music: bool, files: Vec<(&'static str, Vec<u8>)>) -> Option<Heard> {
    use mg_ui::audio::{Channel, Silence};
    let (table, labels, channel) = if music {
        ("ambientmusic", ["MusicDay", "MusicNight"], Channel::Music)
    } else {
        ("ambientsound", ["AmbientSndDay", "AmbientSndNight"], Channel::Ambient)
    };
    let prepare = move |m: &mut Module, game: &mg_rules::GameData, area: ResRef| {
        // The game's table with a row added: the second's, naming mg_track.
        let t = game.table(table).unwrap();
        let resource = t.column("Resource").unwrap();
        let cell = |r: usize, c: usize| {
            let cell = t.cell(r, c).unwrap_or("****");
            if cell.contains(' ') { format!("\"{cell}\"") } else { cell.to_string() }
        };
        let mut text = format!("2DA V2.0\n\n   {}\n", t.columns().join(" "));
        for r in 0..t.len() {
            let cells: Vec<String> = (0..t.columns().len()).map(|c| cell(r, c)).collect();
            text += &format!("{r} {}\n", cells.join(" "));
        }
        let mut cells: Vec<String> = (0..t.columns().len()).map(|c| cell(1, c)).collect();
        cells[resource] = "mg_track".into();
        text += &format!("{} {}\n", t.len(), cells.join(" "));
        m.set(ResKey::parse(table, ResType::TWODA).unwrap(), text.into_bytes());
        for (file, data) in &files {
            m.set(ResKey::from_filename(file).unwrap(), data.clone());
        }
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        let props = git.root.child_mut("AreaProperties").unwrap();
        for label in labels {
            props.set(label, mg_gff::Value::Int(t.len() as i32));
        }
        for label in ["AmbientSndDayVol", "AmbientSndNitVol"] {
            props.set(label, mg_gff::Value::Int(100));
        }
        m.set_gff(key, &git).unwrap();
    };
    let (mut h, area) = area_harness_with(name, "ttr01", None, 4, None, &prepare)?;
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    h.state_mut().area_views.get_mut(&area).unwrap().night = false;
    h.state_mut().settings.ambient_music = music;
    h.state_mut().settings.ambient_sound = !music;
    h.run_steps(20);
    let playing = speaker.borrow().channels.get(&channel).cloned();
    let data = speaker.borrow().data.get(&channel).cloned();
    // Off and on again: the same file is not told of twice.
    h.state_mut().settings.ambient_music = false;
    h.state_mut().settings.ambient_sound = false;
    h.run_steps(5);
    h.state_mut().settings.ambient_music = music;
    h.state_mut().settings.ambient_sound = !music;
    h.run_steps(20);
    let said = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    Some((playing.map(|(n, _, looped)| (n, looped)), said, data))
}

/// [`custom_row`] for music: what the Music channel plays and what the log
/// said.
fn custom_music(name: &str, files: Vec<(&'static str, Vec<u8>)>) -> Option<(Music, Vec<String>)> {
    custom_row(name, true, files).map(|(m, said, _)| (m, said))
}

/// The log's lines that are about `mg_track` and the game's silence.
fn silence_lines(said: &[String]) -> Vec<&String> {
    said.iter().filter(|m| m.contains("mg_track") && m.contains("game does not")).collect()
}

/// Moonglow plays this; the game does not (the client test `client_audio.rs`
/// finds that it plays an MP3 as music, in a WAVE too, and no PCM WAVE), and
/// the owner ruled that Moonglow says so in the log, once for the file.
#[test]
fn custom_music_kept_as_a_pcm_wave_named_bmu_plays_and_warns_once() {
    // The builder's report: a WAV renamed .bmu so that the game reads it.
    let files = vec![("mg_track.bmu", pcm_track())];
    let Some((music, said)) = custom_music("music-bmu", files) else { return };
    let (name, looped) = music.unwrap_or_else(|| panic!("no music; the log: {said:?}"));
    assert_eq!((name.to_string(), looped), ("mg_track".into(), true));
    assert!(!said.iter().any(|m| m.starts_with("Sound mg_track")), "{said:?}");
    // (Music was turned off and on again: still one line.)
    assert_eq!(
        silence_lines(&said),
        ["Music mg_track is a WAVE under .bmu, which the game does not play: music must be MP3"],
    );
}

/// Moonglow plays this; the game never looks for a music track named
/// `.wav`: it says so in the log.
#[test]
fn custom_music_kept_as_a_wav_plays_and_warns() {
    let files = vec![("mg_track.wav", pcm_track())];
    let Some((music, said)) = custom_music("music-wav", files) else { return };
    let (name, looped) = music.unwrap_or_else(|| panic!("no music; the log: {said:?}"));
    assert_eq!((name.to_string(), looped), ("mg_track".into(), true));
    assert!(!said.iter().any(|m| m.starts_with("Sound mg_track")), "{said:?}");
    assert_eq!(
        silence_lines(&said),
        [
            "Music mg_track exists only as a .wav, which the game does not look for: music must be a .bmu"
        ],
    );
}

/// With both, the game plays the `.bmu` (it never looks for the `.wav`), and
/// so does Moonglow, without a word.
#[test]
fn custom_music_with_a_bmu_and_a_wav_plays_the_bmu() {
    let files = vec![("mg_track.bmu", mp3_in_wave_track()), ("mg_track.wav", pcm_track())];
    let Some((music, said, data)) = custom_row("music-both", true, files) else { return };
    assert!(music.is_some(), "no music; the log: {said:?}");
    assert_eq!(data.as_deref(), Some(&mp3_in_wave_track()[..]), "the .bmu is played");
    assert!(silence_lines(&said).is_empty(), "{said:?}");
}

/// A PCM WAVE `.wav` is what the game plays as an ambient sound.
#[test]
fn a_pcm_wav_plays_as_an_ambient_sound_without_a_warning() {
    let files = vec![("mg_track.wav", pcm_track())];
    let Some((sound, said, _)) = custom_row("ambient-wav", false, files) else { return };
    let (name, looped) = sound.unwrap_or_else(|| panic!("no sound; the log: {said:?}"));
    assert_eq!((name.to_string(), looped), ("mg_track".into(), true));
    assert!(silence_lines(&said).is_empty(), "{said:?}");
}

/// MP3 under `.wav` is silent as an ambient sound in the game.
#[test]
fn an_mp3_under_wav_plays_as_an_ambient_sound_and_warns_once() {
    let files = vec![("mg_track.wav", mp3_in_wave_track())];
    let Some((sound, said, _)) = custom_row("ambient-mp3-wav", false, files) else { return };
    assert!(sound.is_some(), "no sound; the log: {said:?}");
    assert_eq!(
        silence_lines(&said),
        [
            "Ambient sound mg_track is MP3 under .wav, which the game does not play: it plays a WAVE there"
        ],
    );
}

/// A WAVE under `.bmu` is not played as an ambient sound by the game.
#[test]
fn a_wave_under_bmu_plays_as_an_ambient_sound_and_warns() {
    let files = vec![("mg_track.bmu", pcm_track())];
    let Some((sound, said, _)) = custom_row("ambient-wave-bmu", false, files) else { return };
    assert!(sound.is_some(), "no sound; the log: {said:?}");
    assert_eq!(
        silence_lines(&said),
        [
            "Ambient sound mg_track is a WAVE under .bmu, which the game does not play: it plays MP3 there"
        ],
    );
}

/// A sound that exists only as `.bmu` is not found by the game (a Play
/// button's, a placed sound): Moonglow plays it and says so, once.
#[test]
fn a_preview_of_a_sound_that_is_only_a_bmu_plays_and_warns_once() {
    use mg_ui::audio::{Channel, Silence};
    let prepare = |m: &mut Module, _: &mg_rules::GameData, _: ResRef| {
        m.set(ResKey::from_filename("mg_snd2.bmu").unwrap(), mp3_in_wave_track());
    };
    let Some((mut h, _)) = area_harness_with("preview-bmu", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    let name = ResRef::from_str("mg_snd2").unwrap();
    assert!(h.state_mut().play_sound(Channel::Preview, name, 1.0, false));
    assert!(speaker.borrow().channels.contains_key(&Channel::Preview));
    assert!(h.state_mut().play_sound(Channel::Preview, name, 1.0, false));
    let said: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    let lines: Vec<_> = said.iter().filter(|m| m.contains("mg_snd2")).collect();
    assert_eq!(
        lines,
        [
            "Sound mg_snd2 exists only as a .bmu, which the game does not look for: sounds must be a .wav"
        ],
    );
}

/// A sound `PlaySound` or a placed sound plays as `.wav` must hold a WAVE or
/// MP3 behind the `BMU V1.0` header, as the game's own do: MP3 without the
/// header (here inside a WAVE) plays in Moonglow and warns, once; MP3 with
/// it says nothing.
#[test]
fn a_preview_of_mp3_under_wav_without_the_header_plays_and_warns_once() {
    use mg_ui::audio::{Channel, Silence};
    let bmu_mp3 = [b"BMU V1.0".as_slice(), &mp3_in_wave_track()[58..]].concat();
    assert_eq!(mg_audio::form(&bmu_mp3), Some(mg_audio::Form::BmuMp3));
    let prepare = |m: &mut Module, _: &mg_rules::GameData, _: ResRef| {
        m.set(ResKey::from_filename("mg_snd3.wav").unwrap(), mp3_in_wave_track());
        m.set(ResKey::from_filename("mg_snd4.wav").unwrap(), bmu_mp3.clone());
    };
    let Some((mut h, _)) = area_harness_with("preview-mp3-wav", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    for name in ["mg_snd3", "mg_snd3", "mg_snd4"] {
        let name = ResRef::from_str(name).unwrap();
        assert!(h.state_mut().play_sound(Channel::Preview, name, 1.0, false), "{name}");
    }
    let said: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    let lines: Vec<_> = said.iter().filter(|m| m.contains("mg_snd")).collect();
    assert_eq!(
        lines,
        [
            "Sound mg_snd3 is MP3 under .wav without the BMU V1.0 header, which the game does not play"
        ],
    );
}

/// An MP3 of silent MPEG-1 layer III frames (417 bytes each, 44100 Hz mono)
/// inside a RIFF WAVE with the `fmt ` tag 0x55 (MPEGLAYER3): what the game
/// plays as music from a WAV renamed `.bmu`.
pub(crate) fn mp3_in_wave_track() -> Vec<u8> {
    let mut frame = vec![0xFF, 0xFB, 0x90, 0xC4];
    frame.resize(417, 0);
    let mp3 = frame.repeat(40);
    let mut fmt = Vec::new();
    for n in [0x55u16, 1] {
        fmt.extend(n.to_le_bytes());
    }
    fmt.extend(44100u32.to_le_bytes());
    fmt.extend(16000u32.to_le_bytes());
    for n in [1u16, 0, 12, 1] {
        fmt.extend(n.to_le_bytes());
    }
    fmt.extend(2u32.to_le_bytes());
    for n in [417u16, 1, 1393] {
        fmt.extend(n.to_le_bytes());
    }
    let mut body = b"WAVEfmt ".to_vec();
    body.extend((fmt.len() as u32).to_le_bytes());
    body.extend(fmt);
    body.extend(b"data");
    body.extend((mp3.len() as u32).to_le_bytes());
    body.extend(mp3);
    let mut out = b"RIFF".to_vec();
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(body);
    out
}

#[test]
fn custom_music_kept_as_mp3_in_a_wave_named_bmu_plays() {
    // The report's form: the game plays it as music, and so does Moonglow.
    let files = vec![("mg_track.bmu", mp3_in_wave_track())];
    let Some((music, said)) = custom_music("music-mp3-wave", files) else { return };
    let (name, looped) = music.unwrap_or_else(|| panic!("no music; the log: {said:?}"));
    assert_eq!((name.to_string(), looped), ("mg_track".into(), true));
    assert!(!said.iter().any(|m| m.contains("Sound mg_track")), "{said:?}");
    assert!(silence_lines(&said).is_empty(), "{said:?}");
}

#[test]
fn custom_music_that_is_not_a_sound_does_not_play_and_the_log_says_why() {
    let files = vec![("mg_track.bmu", b"this is a note, not a sound".to_vec())];
    let Some((music, said)) = custom_music("music-text", files) else { return };
    assert!(music.is_none(), "{music:?}");
    let line = said.iter().find(|m| m.starts_with("Sound mg_track")).expect("a line about it");
    assert_eq!(line, "Sound mg_track: not a sound the game plays (neither WAVE nor MP3)");
}

/// The area's view keeps its keys beside a table whose grid had them (M4's
/// U16 review): the table docked in another group, or in its window
/// beside the view; the pointer over the view, its arrow moves the camera
/// and Delete deletes the object selected, and the table's selection and
/// cells are as they were.
#[test]
fn the_area_s_keys_beside_a_table_that_had_the_grid_s() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    for floating in [false, true] {
        let Some((mut h, area)) = area_harness(&format!("grid-beside-{floating}")) else { return };
        h.run_steps(3);
        let dir = mg_testkit::scratch_dir(&format!("ui-grid-beside-area-{floating}"));
        std::fs::write(dir.join("t.2da"), "2DA V2.0\n\n   A  B\n0  a  b\n1  c  d\n2  e  f\n")
            .unwrap();
        if !floating {
            h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
        }
        let id = mg_ui::table_view::open_path(h.state_mut(), &dir.join("t.2da")).unwrap();
        settle(&mut h);
        match floating {
            // (Its window clear of the view.)
            true => {
                let (at, size) = (egui::pos2(10.0, 420.0), egui::vec2(300.0, 300.0));
                own_window(&mut h, &Tab::Table(id), at, size);
            }
            false => h.state_mut().actions.push(mg_ui::Action::SplitEditor),
        }
        settle(&mut h);
        h.get_all_by_label("c").next().unwrap().click();
        settle(&mut h);
        let doc = |h: &Harness<'_, Moonglow>| {
            let d = h.state().tables.iter().find(|d| d.id == id).unwrap();
            (d.selected, d.edit.table().cell(0, 0).map(str::to_string))
        };
        assert_eq!(mg_ui::palette_view::arrow_keys_are(&h.ctx), "Table", "{floating}: the grid's");
        let was = doc(&h);
        assert_eq!(was.0, Some((1, 0)), "{floating}");
        let waypoints = |h: &mut Harness<'_, Moonglow>| {
            let ws = h.state_mut().ws.as_mut().unwrap();
            let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
            git.root.list("WaypointList").unwrap().len()
        };
        let target = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().target;
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            vec![(ObjectKind::Waypoint, 0)];
        let over = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
        h.hover_at(over);
        h.run_steps(2);
        let (start, count) = (target(&h), waypoints(&mut h));
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(3);
        assert!((target(&h) - start).length() > 0.1, "{floating}: the arrow moves the camera");
        h.key_press(egui::Key::Delete);
        h.run_steps(3);
        assert_eq!(waypoints(&mut h), count - 1, "{floating}: Delete deletes the waypoint");
        assert_eq!(doc(&h), was, "{floating}: the table as it was");
    }
}

/// Custom Light is a section of the Right Dock (M4's U29; a window
/// before): Custom Light… shows the hidden dock with it in front and gives
/// it the keys, held over the area's view under the pointer; Escape is its
/// Cancel; Enter, not under a menu, is its main action, also from the new
/// hak's name field; it closes with its area's tab, and with the option
/// turned off.
#[test]
fn custom_light_is_a_right_dock_section_with_its_keys() {
    use glam::Vec3;
    let user = mg_testkit::scratch_dir("ui-custom-light-section-user");
    let Some((mut h, area)) = area_harness_with(
        "custom-light-section",
        "ttr01",
        None,
        4,
        Some(user.clone()),
        &|_, _, _| {},
    ) else {
        return;
    };
    h.set_size(egui::vec2(1400.0, 1000.0));
    h.state_mut().settings.generated_lights = true;
    h.state_mut().settings.hide_palettes = true;
    settle(&mut h);
    assert!(h.state().right_dock_shows().is_none(), "hidden");
    let open = |h: &mut Harness<'_, Moonglow>| {
        let at = screen(h, area, Vec3::new(15.0, 15.0, 0.0));
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
        h.get_by_label_contains("Add Light Here").hover();
        h.run_steps(3);
        h.get_by_label("Custom Light…").click();
        settle(h);
        h.hover_at(screen(h, area, Vec3::new(20.0, 20.0, 0.0)));
        settle(h);
    };
    // At the least window: at rest, and each control Tab reaches in sight.
    h.set_size(mg_ui::LEAST_WINDOW_SIZE);
    settle(&mut h);
    open(&mut h);
    h.try_run().unwrap_or_else(|e| panic!("the section at rest, a frame asks another: {e}"));
    let dock = right_dock_rect(&h);
    let reached = crate::tool_sections::tabbed_in_sight(&mut h, dock, 400);
    assert!(reached >= 4, "Tab reached {reached} of the section's controls");
    h.state_mut().light_draft = None;
    h.set_size(egui::vec2(1400.0, 1000.0));
    settle(&mut h);
    open(&mut h);
    assert_eq!(h.state().right_dock_shows(), Some(mg_ui::Panel::LightMaker));
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().light_draft.is_none(), "Escape: Cancel");
    assert_ne!(h.state().right_dock_shows(), Some(mg_ui::Panel::LightMaker), "the section gone");
    // The option turned off, and its area's tab closed: it closes.
    open(&mut h);
    h.state_mut().settings.generated_lights = false;
    settle(&mut h);
    assert!(h.state().light_draft.is_none(), "with the option off");
    h.state_mut().settings.generated_lights = true;
    open(&mut h);
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Area(area)]));
    settle(&mut h);
    assert!(h.state().light_draft.is_none(), "with its area");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    settle(&mut h);
    // The new hak's name typed; Enter under a menu is the menu's.
    open(&mut h);
    // (Under the section's fields, scrolled to: in a dock of several
    // sections it has the bottom of the column.)
    h.get_by_label("A new hak:").scroll_to_me();
    settle(&mut h);
    h.get_by_label("A new hak:").click();
    settle(&mut h);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("mg_lights");
    settle(&mut h);
    let hak = user.join("hak/mg_lights.hak");
    menu(&h, "View").click();
    settle(&mut h);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(!hak.exists(), "nothing written under the menu");
    assert!(h.state().light_draft.is_some(), "and the section stays");
    // Enter in the name field: Write and Place.
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .click();
    settle(&mut h);
    h.key_press(egui::Key::Enter);
    h.run_steps(6);
    settle(&mut h);
    assert!(hak.is_file(), "Enter: written");
    assert!(h.state().light_draft.is_none());
    let undo = h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    assert!(undo.as_deref().is_some_and(|u| u.starts_with("Add Light")), "placed: {undo:?}");
}

/// Custom Light… from the area's menu, at a point of the ground.
fn open_custom_light(h: &mut Harness<'_, Moonglow>, area: ResRef) {
    use glam::Vec3;
    let at = screen(h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label_contains("Add Light Here").hover();
    h.run_steps(3);
    h.get_by_label("Custom Light…").click();
    settle(h);
    h.hover_at(screen(h, area, Vec3::new(20.0, 20.0, 0.0)));
    settle(h);
}

/// A press on the Right Dock's section over the tool section whose main
/// action is `main` (Properties, at 1600 by 900): 50 points over the
/// action's row, past the tool's painted header.
fn press_over_the_section(h: &mut Harness<'_, Moonglow>, main: &str) {
    let dock = right_dock_rect(h);
    let row = (h.get_all_by_label(main).map(|n| n.rect()))
        .find(|r| dock.contains_rect(*r))
        .unwrap_or_else(|| panic!("no {main} in the dock"));
    click_pos(h, egui::pos2(dock.center().x, row.top() - 50.0));
    settle(h);
}

/// Custom Light's keys as the U29 review ruled (M4): Escape in its hak's
/// name gives up the field alone, the section stays (a second Escape
/// cancels); a press on Properties over it takes its keys, so neither Enter
/// nor Escape is its after it (nothing written, the draft kept, its outline
/// gone).
#[test]
fn custom_light_s_escape_in_a_field_and_a_press_on_properties() {
    let user = mg_testkit::scratch_dir("ui-custom-light-keys-user");
    let Some((mut h, area)) =
        area_harness_with("custom-light-keys", "ttr01", None, 4, Some(user.clone()), &|_, _, _| {})
    else {
        return;
    };
    h.set_size(egui::vec2(1600.0, 900.0));
    h.state_mut().settings.generated_lights = true;
    settle(&mut h);
    open_custom_light(&mut h, area);
    assert!(mg_ui::palette_view::arrow_keys_are(&h.ctx) == "LightMaker", "the section's keys");
    h.get_by_label("A new hak:").scroll_to_me();
    settle(&mut h);
    h.get_by_label("A new hak:").click();
    settle(&mut h);
    let name = |h: &Harness<'_, Moonglow>| {
        let dock = right_dock_rect(h);
        // (The section's, under the Palette's search field.)
        h.get_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| dock.contains_rect(n.rect()))
            .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .unwrap()
            .rect()
    };
    let at = name(&h);
    click_pos(&h, at.center());
    settle(&mut h);
    h.event(egui::Event::Text("mg_half".into()));
    settle(&mut h);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().light_draft.is_some(), "Escape in the field: the section stays");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().light_draft.is_none(), "Escape again: Cancel");
    // A press on Properties over it: its keys gone.
    open_custom_light(&mut h, area);
    h.get_by_label("A new hak:").scroll_to_me();
    settle(&mut h);
    h.get_by_label("A new hak:").click();
    let at = name(&h);
    click_pos(&h, at.center());
    h.event(egui::Event::Text("mg_lights".into()));
    settle(&mut h);
    // (Enter now would write: the field given up first, by a press on a
    // part of the section that is no field.)
    h.get_by_label("Written Into").click();
    settle(&mut h);
    assert_eq!(mg_ui::palette_view::arrow_keys_are(&h.ctx), "LightMaker");
    press_over_the_section(&mut h, "Write and Place");
    assert_ne!(mg_ui::palette_view::arrow_keys_are(&h.ctx), "LightMaker", "Properties took them");
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    settle(&mut h);
    assert!(!user.join("hak/mg_lights.hak").exists(), "Enter: nothing written");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().light_draft.is_some(), "Escape: the draft kept");
    // Held again by a press in it, then a press on the area's view (no
    // pane's own): taken from it as well.
    h.get_by_label("Written Into").click();
    settle(&mut h);
    assert_eq!(mg_ui::palette_view::arrow_keys_are(&h.ctx), "LightMaker");
    // (Mid-view, clear of the docks and the view's own buttons.)
    click_pos(&h, egui::pos2(600.0, 450.0));
    settle(&mut h);
    assert_ne!(mg_ui::palette_view::arrow_keys_are(&h.ctx), "LightMaker", "the view's press");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().light_draft.is_some(), "Escape after the view's press: the draft kept");
}

/// Custom Light's tab where the Right Dock's tabs are icons alone (1280
/// by 720): named to the screen reader, its tip under the pointer (M4's
/// U29 review).
#[test]
fn custom_light_s_tab_has_a_name_and_a_tip_where_tabs_are_icons() {
    let Some((mut h, area)) =
        area_harness_with("custom-light-tab", "ttr01", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    h.set_size(egui::vec2(1280.0, 720.0));
    h.state_mut().settings.generated_lights = true;
    settle(&mut h);
    open_custom_light(&mut h, area);
    crate::tool_sections::tab_named_with_tip(&mut h, "Custom Light");
}

/// Custom Light whole in sight (M4's U29 review): at 1600 by 900 stacked
/// under the Palette and Properties, and at 1280 by 720 in the one tab
/// bar, every control of its section inside it, none cut; why Write and
/// Place is disabled said under its actions; outlined whole while it holds
/// the keys.
#[test]
fn custom_light_is_whole_in_sight_and_says_why_it_is_disabled() {
    for size in [egui::vec2(1600.0, 900.0), egui::vec2(1280.0, 720.0)] {
        let user = mg_testkit::scratch_dir("ui-custom-light-whole-user");
        let Some((mut h, area)) =
            area_harness_with("custom-light-whole", "ttr01", None, 4, Some(user), &|_, _, _| {})
        else {
            return;
        };
        h.set_size(size);
        h.state_mut().settings.generated_lights = true;
        settle(&mut h);
        open_custom_light(&mut h, area);
        let dock = right_dock_rect(&h);
        let section = h.state().right_section_rect(mg_ui::Panel::LightMaker).unwrap_or(dock);
        let roles = [
            egui::accesskit::Role::Button,
            egui::accesskit::Role::CheckBox,
            egui::accesskit::Role::RadioButton,
            egui::accesskit::Role::TextInput,
            egui::accesskit::Role::SpinButton,
            egui::accesskit::Role::ColorWell,
        ];
        let body = section.with_min_y(section.top() + mg_uikit::metrics::DOCK_TABS);
        let mut seen = 0;
        for n in h.query_all_by(|n| roles.contains(&n.role())) {
            let r = n.rect();
            // (Its own: a palette's control over it, clipped at its own
            // section's foot, is reported whole.)
            if !body.contains(r.center()) || n.accesskit_node().bounding_box().is_none() {
                continue;
            }
            seen += 1;
            assert!(
                body.expand(0.5).contains_rect(r),
                "{size:?}: {:?} cut at {r:?} in {body:?}",
                n.accesskit_node().label()
            );
        }
        assert!(seen >= 8, "{size:?}: {seen} controls");
        // Properties' grid: its label column at least the stylesheet's,
        // the check boxes in the fields' column.
        let label = label_nodes(&h, "Multiplier").next().unwrap().rect();
        let shadows = h.get_by_label("Creatures' shadows are cast from it").rect();
        let gap = shadows.left() - label.left();
        assert!(gap >= mg_uikit::metrics::LABEL_WIDTH, "{size:?}: the label column {gap}");
        for whole in ["Written Into", "A new hak:", "Lights creatures and placeables too"] {
            let r = h.get_by_label(whole).rect();
            assert!(body.contains_rect(r), "{size:?}: {whole} at {r:?} in {body:?}");
        }
        let main = (h.get_all_by_label("Write and Place").map(|n| n.rect()))
            .find(|r| body.contains_rect(*r))
            .expect("Write and Place");
        let why = h.get_by_label("Choose the hak the light goes into").rect();
        assert!(
            why.top() >= main.bottom() && why.top() <= main.bottom() + 30.0,
            "{size:?}: why under the row: {why:?}"
        );
        crate::tool_sections::outlined_whole(&mut h, body.with_min_y(main.top() - 6.0));
    }
}

/// Edit Areas Together's keys hold over the area's view under the pointer
/// (an area open, the pointer over its view: Down and Space tick in the
/// section's list, the view's selection kept), until a press elsewhere: a
/// press on Properties over it takes them.
#[test]
fn edit_areas_together_s_keys_hold_over_the_area_s_view() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("together-held") else { return };
    h.set_size(egui::vec2(1600.0, 900.0));
    settle(&mut h);
    menu_command(&mut h, "Edit", "Edit Areas Together…");
    settle(&mut h);
    h.hover_at(screen(&h, area, Vec3::new(20.0, 20.0, 0.0)));
    settle(&mut h);
    let selection = h.state().area_views[&area].selection.clone();
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Space);
    settle(&mut h);
    let (ticked, _) = h.state().areas_together_ticked().expect("open");
    assert_eq!(ticked, vec![area], "Down and Space: the section's, over the view");
    assert_eq!(h.state().area_views[&area].selection, selection, "the view's selection kept");
    press_over_the_section(&mut h, "Open in Tab");
    h.key_press(egui::Key::Space);
    settle(&mut h);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    let (ticked, _) = h.state().areas_together_ticked().expect("Escape not its: still open");
    assert_eq!(ticked, vec![area], "Space not its after the press");
}

/// Custom Light pictured (M4's U29): its section as opened, with a new
/// hak's name typed, and the frame after Write and Place; since the
/// review, Custom Light again with the hak written chosen among the
/// module's (Place: the same light, its row used again), and Change Light
/// on the light placed, its settings as they are (Change) and another
/// color (Write and Change); in both themes at the boards' sizes and the
/// least window. By hand:
/// `MG_U29_PICS=<folder> cargo test -p mg-ui --test app u29_pictures -- --ignored`.
#[test]
#[ignore]
fn u29_pictures_custom_light() {
    use glam::Vec3;
    mg_testkit::gpu::hold();
    for light in [false, true] {
        for size in crate::tool_sections::PICTURE_SIZES {
            let user = mg_testkit::scratch_dir("ui-u29-pics-light-user");
            let Some((mut h, area)) =
                area_harness_with("u29-pics-light", "ttr01", None, 4, Some(user), &|_, _, _| {})
            else {
                return;
            };
            h.set_size(size);
            h.state_mut().settings.generated_lights = true;
            h.state_mut().settings.light_theme = light;
            settle(&mut h);
            let menu_at = |h: &mut Harness<'_, Moonglow>, at: Vec3| {
                let at = screen(h, area, at);
                h.hover_at(at);
                for pressed in [true, false] {
                    h.event(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Secondary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                h.run_steps(3);
            };
            let custom_light = |h: &mut Harness<'_, Moonglow>, at: Vec3| {
                menu_at(h, at);
                h.get_by_label_contains("Add Light Here").hover();
                h.run_steps(3);
                h.get_by_label("Custom Light…").click();
                settle(h);
                h.hover_at(egui::pos2(2.0, 2.0));
            };
            // (The main action in the section, enabled or not.)
            let action = |h: &Harness<'_, Moonglow>, words: &str, enabled: bool| {
                let dock = right_dock_rect(h);
                h.get_all_by_label(words).any(|n| {
                    dock.contains_rect(n.rect()) && n.accesskit_node().is_disabled() != enabled
                })
            };
            custom_light(&mut h, Vec3::new(15.0, 15.0, 0.0));
            crate::tool_sections::picture_of(&mut h, "light-new", "why it is disabled", |h| {
                action(h, "Write and Place", false)
                    && crate::tool_sections::label_in(
                        h,
                        right_dock_rect(h),
                        "Choose the hak the light goes into",
                    )
            });
            h.get_by_label("A new hak:").scroll_to_me();
            settle(&mut h);
            h.get_by_label("A new hak:").click();
            settle(&mut h);
            h.get_all_by_role(egui::accesskit::Role::TextInput)
                .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
                .unwrap()
                .type_text("mg_lights");
            crate::tool_sections::picture_of(&mut h, "light-hak-named", "what it writes", |h| {
                action(h, "Write and Place", true)
                    && crate::tool_sections::shown_in(h, right_dock_rect(h), |n| {
                        crate::tool_sections::words(n).is_some_and(|l| l.contains("Writes into"))
                    })
            });
            h.key_press(egui::Key::Enter);
            h.run_steps(1);
            crate::tool_sections::picture_of(&mut h, "light-placed", "the section closed", |h| {
                h.state().light_draft.is_none()
            });
            settle(&mut h);
            // Custom Light again: the hak written is among the module's.
            custom_light(&mut h, Vec3::new(25.0, 25.0, 0.0));
            h.get_by_label("mg_lights.hak").scroll_to_me();
            settle(&mut h);
            h.get_by_label("mg_lights.hak").click();
            settle(&mut h);
            crate::tool_sections::picture_of(&mut h, "light-existing-hak", "Place", |h| {
                action(h, "Place", true)
                    && crate::tool_sections::label_in(h, right_dock_rect(h), "mg_lights.hak")
            });
            h.key_press(egui::Key::Escape);
            settle(&mut h);
            // Change Light on the light placed.
            h.state_mut().area_views.get_mut(&area).unwrap().selection =
                vec![(mg_area::ObjectKind::Placeable, 0)];
            h.run_steps(2);
            menu_at(&mut h, Vec3::new(15.0, 15.0, 1.5));
            h.get_by_label("Change Light…").click();
            settle(&mut h);
            h.hover_at(egui::pos2(2.0, 2.0));
            h.get_by_label("mg_lights.hak").scroll_to_me();
            settle(&mut h);
            h.get_by_label("mg_lights.hak").click();
            settle(&mut h);
            crate::tool_sections::picture_of(&mut h, "light-change", "Change", |h| {
                action(h, "Change", true)
            });
            h.state_mut().light_draft.as_mut().unwrap().spec.color = [40, 80, 255];
            settle(&mut h);
            crate::tool_sections::picture_of(
                &mut h,
                "light-change-new-row",
                "Write and Change",
                |h| action(h, "Write and Change", true),
            );
        }
    }
}

/// Medieval City 2 builds its ground 5 m above its tiles' height: its
/// area opens looking down at its middle with the target on that ground
/// (M5 V3, the owner's ruling), so the camera is over the ground at the
/// opening distance and at the nearest zoom, and the overview's key puts
/// it back there. (From a target at the tiles' height, a zoom took the
/// camera under the ground, where nothing of it is drawn.)
#[test]
fn a_raised_ground_s_area_opens_with_the_camera_over_its_ground() {
    let Some((mut h, area)) =
        area_harness_with("open-raised", "tcm02", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    settle(&mut h);
    let check = |h: &Harness<'_, Moonglow>, what: &str| {
        let view = &h.state().area_views[&area];
        let o = view.orbit.expect("the view's camera");
        let ground = view.focus_at(view.rect.center()).expect("the ground under the middle");
        assert!(ground.z > 4.0, "{what}: tcm02's ground is raised: {ground}");
        assert!((o.target.z - ground.z).abs() < 0.01, "{what}: {o:?} over {ground}");
        for distance in [o.distance, 1.0] {
            let eye = mg_ui::area_view::Orbit { distance, ..o }.camera().eye;
            assert!(eye.z > ground.z + 0.5, "{what}: at {distance} m the eye is at {eye}");
        }
    };
    check(&h, "as it opens");
    // Moved off and down, then View the Whole Area's key (5).
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.distance) = (glam::Vec3::new(3.0, 3.0, 0.0), 12.0);
    }
    h.hover_at(h.state().area_views[&area].rect.center());
    h.run_steps(2);
    h.key_press(egui::Key::Num5);
    settle(&mut h);
    assert_ne!(h.state().area_views[&area].orbit.unwrap().distance, 12.0, "the overview again");
    check(&h, "the overview again");
}

/// Where the tile under the area's middle has no ground level (no
/// walkmesh), the opening target takes the nearest tile's level that has
/// one (Medieval City 2: 5 m), not 0.
#[test]
fn the_opening_target_takes_the_nearest_tile_s_level_where_the_middle_has_none() {
    let Some((h, area)) = area_harness_with("open-gap", "tcm02", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    let app = h.state();
    let (Some(game), Some(model)) = (app.game.as_deref(), app.area_views[&area].model.as_ref())
    else {
        panic!("the area read")
    };
    let mut gap = model.clone();
    let middle = glam::Vec2::new(gap.width as f32 * 5.0, gap.height as f32 * 5.0);
    let under = mg_area::tile_at(gap.width, gap.tiles.len(), middle.x, middle.y).unwrap();
    gap.tiles[under].model = None;
    let ground = mg_area::walk::Ground::new(game, &gap);
    assert_eq!(ground.level_at(middle), None, "no level under the middle");
    let raised = (0..gap.tiles.len()).filter_map(|i| ground.tile_level(i)).next().unwrap();
    assert!(raised > 4.0, "tcm02's ground is raised: {raised}");
    let o = mg_ui::area_view::Orbit::overview_over(&gap, Some(&ground));
    assert!((o.target.z - raised).abs() < 0.01, "the nearest tile's level: {o:?}");
}

/// 5.1.0 Item 9: Open Adjust Location follows selection changes and auto-saves
/// unapplied edits when switching selection, deselecting, or clicking away;
/// Cancel and Escape still discard unapplied edits.
#[test]
fn adjust_location_follows_selection_and_auto_saves_on_switch_or_click_away() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("adjust-follow") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let wp_x = |h: &mut Harness<'_, Moonglow>, idx: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("WaypointList").unwrap()[idx].float("XPosition").unwrap()
    };
    let wp_y = |h: &mut Harness<'_, Moonglow>, idx: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("WaypointList").unwrap()[idx].float("YPosition").unwrap()
    };
    let click = |h: &mut Harness<'_, Moonglow>, pos: egui::Pos2| {
        h.hover_at(pos);
        press(h, pos, true, egui::Modifiers::NONE);
        press(h, pos, false, egui::Modifiers::NONE);
        settle(h);
    };
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    // Shift target slightly south (keeping overview distance) so waypoints at Y=20..26
    // remain well inside the viewport while staying clear above the centered dialog.
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        o.target = Vec3::new(25.0, 12.0, 0.0);
    }
    h.run_steps(2);
    // Right-click waypoint 0 at (20, 20, 0) and open Adjust Location.
    let wp0_at = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    right_click(&mut h, wp0_at);
    h.get_by_label("Adjust Location…").click();
    settle(&mut h);
    assert_eq!(h.state().adjust.as_ref().unwrap().objects, [(ObjectKind::Waypoint, 0)]);

    // Edit waypoint 0's Y in the open dialog, then click outside the dialog on the
    // bottom status bar -> auto-saves waypoint 0 and keeps it targeted in the dialog.
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.y = 24.0;
        a.changed[1] = true;
    }
    h.run_steps(2);
    click(&mut h, egui::pos2(8.0, 790.0));
    assert!((wp_y(&mut h, 0) - 24.0).abs() < 0.01, "click-away saved Y=24.0");
    let a = h.state().adjust.as_ref().expect("dialog stayed open");
    assert_eq!(a.objects, [(ObjectKind::Waypoint, 0)]);
    assert!(!a.has_changes());

    // Edit Y again to 26.0, then click empty ground in the area view -> auto-saves Y=26.0
    // and transitions the open dialog to its empty disabled state.
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.y = 26.0;
        a.changed[1] = true;
    }
    h.run_steps(2);
    let outside = h.state().area_views[&area].rect.left_bottom() + egui::vec2(12.0, -12.0);
    click(&mut h, outside);
    assert!((wp_y(&mut h, 0) - 26.0).abs() < 0.01, "deselect saved Y=26.0");
    h.get_by_label("Select an object to adjust its location.");
    assert!(h.get_by_label("OK").accesskit_node().is_disabled());
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());

    // Select waypoint 0 at its new location (20, 26, 0.5) -> open dialog retargets to it.
    let wp0_new = screen(&h, area, Vec3::new(20.0, 26.0, 0.5));
    click(&mut h, wp0_new);
    assert_eq!(h.state().adjust.as_ref().unwrap().objects, [(ObjectKind::Waypoint, 0)]);
    assert!(!h.get_by_label("OK").accesskit_node().is_disabled());

    // Edit waypoint 0's X to 22.0, then switch selection to waypoint 1 at (30, 20, 0.5):
    // waypoint 0 auto-saves X=22.0 and dialog retargets to waypoint 1 cleanly.
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.x = 22.0;
        a.changed[0] = true;
    }
    h.run_steps(2);
    let wp1_at = screen(&h, area, Vec3::new(30.0, 20.0, 0.5));
    click(&mut h, wp1_at);
    assert!((wp_x(&mut h, 0) - 22.0).abs() < 0.01, "switching selection saved wp0 X=22.0");
    let a = h.state().adjust.as_ref().expect("dialog stayed open");
    assert_eq!(a.objects, [(ObjectKind::Waypoint, 1)]);
    assert!(!a.has_changes());
    assert!((a.position.x - 30.0).abs() < 0.01);

    // Edit waypoint 1 without changing selection and click Cancel -> discards changes.
    let was_x1 = wp_x(&mut h, 1);
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.x = 37.0;
        a.changed[0] = true;
    }
    h.run_steps(2);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().adjust.is_none());
    assert!((wp_x(&mut h, 1) - was_x1).abs() < 0.01, "Cancel discarded wp1 X edit");
}

/// 5.1.0 Item 10: Shift+click and Shift+box-drag add objects to the current
/// selection rather than replacing it, and Shift+click on empty ground keeps it.
#[test]
fn shift_click_and_shift_box_drag_add_to_selection() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("shift-select") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let blueprint = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let chest = instance(
            &placing,
            ResType::UTP,
            &blueprint,
            Placement { position: [14.0, 20.0, 0.0], rotation: 0.0 },
            &[],
        )
        .unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item: chest,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);
    // Select waypoint 0 with a plain click.
    let wp0 = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(wp0);
    press(&h, wp0, true, egui::Modifiers::NONE);
    press(&h, wp0, false, egui::Modifiers::NONE);
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);

    // Shift+click on empty ground keeps the existing selection.
    let empty = screen(&h, area, Vec3::new(10.0, 10.0, 0.0));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.hover_at(empty);
    press(&h, empty, true, egui::Modifiers::SHIFT);
    press(&h, empty, false, egui::Modifiers::SHIFT);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);

    // Shift+click waypoint 1 adds it without dropping waypoint 0.
    let wp1 = screen(&h, area, Vec3::new(30.0, 20.0, 0.0));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.hover_at(wp1);
    press(&h, wp1, true, egui::Modifiers::SHIFT);
    press(&h, wp1, false, egui::Modifiers::SHIFT);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(&mut h);
    assert_eq!(
        h.state().area_views[&area].selection,
        [(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)]
    );

    // Shift+box-drag around the chest at (14, 20, 0) adds it without clearing waypoints.
    let from = screen(&h, area, Vec3::new(11.0, 17.0, 0.0));
    let to = screen(&h, area, Vec3::new(17.0, 23.0, 0.0));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::SHIFT);
    h.step();
    for k in 1..=5 {
        h.hover_at(from + (to - from) * (k as f32 / 5.0));
        h.step();
    }
    press(&h, to, false, egui::Modifiers::SHIFT);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(&mut h);
    assert_eq!(
        h.state().area_views[&area].selection,
        [(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1), (ObjectKind::Placeable, 0)]
    );
}

/// 5.1.0 Item 11: Focus Selection works with `F` and `.` (even right after
/// clicking an Outliner row) and from the area context menu.
#[test]
fn focus_selection_with_f_and_period_keys() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("focus-key") else { return };
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        o.target = Vec3::new(5.0, 5.0, 0.0);
        o.distance = 40.0;
    }
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.hover_at(h.state().area_views[&area].rect.center());
    h.run_steps(2);
    h.key_press(egui::Key::F);
    settle(&mut h);
    // (On the middle of the waypoint's model, its flag, above where it
    // stands: `focus_frames.rs`.)
    let o = h.state().area_views[&area].orbit.unwrap();
    assert!(camera_on(&h, area, ObjectKind::Waypoint, 0), "F focuses waypoint 0: {o:?}");
    assert!(o.distance <= 25.0);

    // Click waypoint 1 in the Outliner (camera stays put, Outliner gets keys), then press `.`.
    unfold_left_dock(&mut h);
    settle(&mut h);
    if h.get_by_label(mg_ui::OUTLINER).query_all_by_label_contains("tag NW_WAYPOINT001").count() < 2
    {
        h.get_by_label(mg_ui::OUTLINER).get_by_label("2 waypoints").click();
        settle(&mut h);
    }
    let rows = h.get_by_label(mg_ui::OUTLINER);
    let second = rows.query_all_by_label_contains("tag NW_WAYPOINT001").last().unwrap().rect();
    h.hover_at(second.center());
    press(&h, second.center(), true, egui::Modifiers::NONE);
    press(&h, second.center(), false, egui::Modifiers::NONE);
    settle(&mut h);
    let after_click = h.state().area_views[&area].orbit.unwrap();
    assert!((after_click.target - o.target).length() < 0.01, "no auto-zoom");
    let (kind, index) = h.state().area_views[&area].selection[0];
    h.key_press(egui::Key::Period);
    settle(&mut h);
    assert!(
        camera_on(&h, area, kind, index),
        "`.` focuses selected waypoint straight after clicking in the Outliner"
    );
}

/// 5.1.0 Item 12: Overlapping encounters cycle on repeated left-clicks, keep the
/// already-selected encounter on right-click (so Add Spawn Point targets it),
/// focus on the outline bounding-box center (not vertex 0), and render spawn
/// points as 3D wireframe prisms in the overlay.
#[test]
fn overlapping_encounters_cycle_preserve_right_click_focus_bbox_and_wireframe_spawn() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("overlap-enc") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("nw_giantevil", ResType::UTE).unwrap();
        let blueprint = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let outline_a = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]];
        // Encounter B's outline spans X: 18..26, Y: 28..36 -> bbox center (22, 32, 0),
        // clearly distinct from its position/first vertex at (18, 28, 0).
        let outline_b = [[-2.0, -2.0, 0.0], [6.0, -2.0, 0.0], [6.0, 6.0, 0.0], [-2.0, 6.0, 0.0]];
        let enc_a = instance(
            &placing,
            ResType::UTE,
            &blueprint,
            Placement { position: [20.0, 30.0, 0.0], rotation: 0.0 },
            &outline_a,
        )
        .unwrap();
        let mut enc_b = instance(
            &placing,
            ResType::UTE,
            &blueprint,
            Placement { position: [20.0, 30.0, 0.0], rotation: 0.0 },
            &outline_b,
        )
        .unwrap();
        let mut sp = mg_gff::Struct::new(2);
        for (label, v) in [("X", 21.0), ("Y", 31.0), ("Z", 0.0), ("Orientation", 0.0)] {
            sp.set(label, mg_gff::Value::Float(v));
        }
        enc_b.set("SpawnPointList", mg_gff::Value::List(vec![sp]));
        let edits = [enc_a, enc_b]
            .into_iter()
            .enumerate()
            .map(|(index, item)| mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: "Encounter List".into(),
                index,
                item,
            })
            .collect();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    // Count orange wireframe shapes emitted for encounters and spawn points (12d).
    let orange = egui::Color32::from_rgb(230, 120, 40);
    let count_orange_shapes = |h: &mut Harness<'_, Moonglow>| -> usize {
        let rect = h.state().area_views[&area].rect;
        h.output()
            .shapes
            .iter()
            .filter(|cs| rect.intersects(cs.clip_rect))
            .filter(|cs| match &cs.shape {
                egui::Shape::LineSegment { stroke, .. } => stroke.color == orange,
                egui::Shape::Path(p) => p.stroke.color == egui::epaint::ColorMode::Solid(orange),
                _ => false,
            })
            .count()
    };
    let with_markers = count_orange_shapes(&mut h);
    h.state_mut().settings.no_spawn_markers = true;
    h.run_steps(2);
    let without_markers = count_orange_shapes(&mut h);
    assert!(
        with_markers >= without_markers + 9,
        "wireframe prism adds >= 9 orange edges (got {with_markers} vs {without_markers})"
    );
    h.state_mut().settings.no_spawn_markers = false;
    h.run_steps(2);

    // (12a) Repeated plain left-clicks on the overlap cycle Encounter 0 -> Encounter 1 -> Encounter 0.
    let overlap = screen(&h, area, Vec3::new(20.0, 30.0, 0.0));
    h.hover_at(overlap);
    press(&h, overlap, true, egui::Modifiers::NONE);
    press(&h, overlap, false, egui::Modifiers::NONE);
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Encounter, 0)]);
    h.run_steps(30);
    h.hover_at(overlap);
    press(&h, overlap, true, egui::Modifiers::NONE);
    press(&h, overlap, false, egui::Modifiers::NONE);
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Encounter, 1)]);

    // (12c) Right-clicking the overlap while Encounter 1 is selected keeps Encounter 1 selected,
    // so Add Spawn Point adds to Encounter 1 rather than reverting to Encounter 0.
    h.hover_at(overlap);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: overlap,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Encounter, 1)]);
    h.get_by_label("Add Spawn Point").click();
    settle(&mut h);
    {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        let list = git.root.list("Encounter List").unwrap();
        assert_eq!(
            list[0].list("SpawnPointList").map_or(0, <[mg_gff::Struct]>::len),
            0,
            "not enc 0"
        );
        assert_eq!(
            list[1].list("SpawnPointList").map_or(0, <[mg_gff::Struct]>::len),
            2,
            "added to enc 1"
        );
    }

    // (12b) Focus Selection (`F`) frames Encounter 1's bounding box center (22, 32, 0),
    // not vertex 0 (18, 28, 0) or position (20, 30, 0).
    h.key_press(egui::Key::F);
    settle(&mut h);
    let target = h.state().area_views[&area].orbit.unwrap().target;
    assert!((target - Vec3::new(22.0, 32.0, 0.0)).length() < 0.01, "bbox center: {target:?}");
}

/// An encounter 12 m by 12 m with its middle at (20, 20), where
/// [`area_harness`]'s waypoint 0 stands: what stands inside a selected
/// outline is what a press on it acts on.
fn encounter_round_waypoint(h: &mut Harness<'_, Moonglow>, area: ResRef) {
    let outline = [[-6.0, -6.0, 0.0], [6.0, -6.0, 0.0], [6.0, 6.0, 0.0], [-6.0, 6.0, 0.0]];
    let at = [20.0, 20.0, 0.0];
    insert_at(h, area, ("nw_giantevil", ResType::UTE), "Encounter List", at, &outline);
}

/// Places blueprint `of` from the game at `at`, first in the GIT's `list`
/// (with `outline`, for a trigger or an encounter).
fn insert_at(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    of: (&str, ResType),
    list: &str,
    at: [f32; 3],
    outline: &[[f32; 3]],
) {
    use mg_module::instances::{Placement, Placing, instance};
    let app = h.state_mut();
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse(of.0, of.1).unwrap();
    let blueprint = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let at = Placement { position: at, rotation: 0.0 };
    let item = instance(&placing, of.1, &blueprint, at, outline).unwrap();
    let edit = mg_edit::Edit::InsertItem {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root(),
        list: list.into(),
        index: 0,
        item,
    };
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    settle(h);
}

/// 5.1.0's review (F1 round 2, item 7): a double click on an overlapping
/// encounter that is already selected keeps it (its Properties are the
/// ones shown): its first click cycles to the other one, its second goes
/// back.
#[test]
fn a_double_click_on_a_selected_overlapping_outline_keeps_it() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("overlap-double") else { return };
    let square = |r: f32| [[-r, -r, 0.0], [r, -r, 0.0], [r, r, 0.0], [-r, r, 0.0]];
    let encounter = ("nw_giantevil", ResType::UTE);
    insert_at(&mut h, area, encounter, "Encounter List", [20.0, 30.0, 0.0], &square(3.0));
    insert_at(&mut h, area, encounter, "Encounter List", [21.0, 30.0, 0.0], &square(3.0));
    let overlap = screen(&h, area, Vec3::new(20.5, 30.0, 0.0));
    let selection = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.clone();
    for kept in [(ObjectKind::Encounter, 0), (ObjectKind::Encounter, 1)] {
        h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![kept];
        settle(&mut h);
        // (Past the double-click time of any click before.)
        h.run_steps(30);
        h.hover_at(overlap);
        h.step();
        for _ in 0..2 {
            press(&h, overlap, true, egui::Modifiers::NONE);
            press(&h, overlap, false, egui::Modifiers::NONE);
            h.step();
        }
        settle(&mut h);
        assert_eq!(selection(&h), [kept], "a double click on {kept:?}, selected");
    }
}

/// 5.1.0's review (F1 round 2, fault 6): Shift+click on a selected chest
/// standing inside an encounter adds nothing (the chest is what is under
/// the pointer, already selected): it does not add the encounter behind
/// it, as Shift's "add the next one" does among overlapping outlines.
#[test]
fn shift_click_on_a_selected_object_inside_an_outline_adds_nothing() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("outline-shift-inside") else { return };
    encounter_round_waypoint(&mut h, area);
    let chest = ("plc_chest1", ResType::UTP);
    insert_at(&mut h, area, chest, "Placeable List", [23.0, 20.0, 0.0], &[]);
    let (enc, plc) = ((ObjectKind::Encounter, 0), (ObjectKind::Placeable, 0));
    {
        // (Near it: the handles keep their size on screen, the chest is
        // larger than they are.)
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = vec![plc];
        let o = view.orbit.as_mut().unwrap();
        o.target = Vec3::new(23.0, 20.0, 0.5);
        o.distance = 2.5;
    }
    settle(&mut h);
    h.run_steps(30);
    // A point on the chest, the encounter behind it, clear of the handles
    // Shift shows (its arrows, tilt rings and scale handle).
    let at = {
        let view = &h.state().area_views[&area];
        let model = view.model.as_ref().unwrap();
        let i = model.objects.iter().position(|o| (o.kind, o.index) == plc).unwrap();
        let handles: Vec<egui::Pos2> = view.handle_points(true).into_iter().flatten().collect();
        let clear = |p: egui::Pos2| handles.iter().map(|q| q.distance(p)).fold(f32::MAX, f32::min);
        let under = |p: egui::Pos2| {
            let all = view.pick_all(p).into_iter();
            all.map(|j| (model.objects[j].kind, model.objects[j].index)).collect::<Vec<_>>()
        };
        let steps = [-0.5f32, -0.4, -0.3, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3, 0.4, 0.5];
        let points = steps.iter().flat_map(|&x| {
            steps.iter().flat_map(move |&y| {
                [0.1f32, 0.3, 0.5, 0.7, 0.9].map(|z| Vec3::new(23.0 + x, 20.0 + y, z))
            })
        });
        let found = points
            .map(|p| screen(&h, area, p))
            .filter(|&p| view.pick(p) == Some(i) && under(p) == [plc, enc])
            .max_by(|a, b| clear(*a).total_cmp(&clear(*b)));
        found.expect("a point on the chest")
    };
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.hover_at(at);
    h.step();
    press(&h, at, true, egui::Modifiers::SHIFT);
    press(&h, at, false, egui::Modifiers::SHIFT);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection, [plc], "Shift+click on the chest");
}

/// 5.1.0's review (F1 round 2, fault 1): a selected outline's turning ring
/// gives way where an object that is not an outline is under the pointer
/// (a chest in the ring's band is clicked and dragged as itself), and
/// still turns the outline over bare ground.
#[test]
fn a_selected_outline_s_ring_gives_way_to_an_object_under_it() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("outline-ring-gives-way") else { return };
    let square = [[-10.0, -10.0, 0.0], [10.0, -10.0, 0.0], [10.0, 10.0, 0.0], [-10.0, 10.0, 0.0]];
    let encounter = ("nw_giantevil", ResType::UTE);
    insert_at(&mut h, area, encounter, "Encounter List", [20.0, 20.0, 0.0], &square);
    let git_key = ResKey::new(area, ResType::GIT);
    let enc = (ObjectKind::Encounter, 0);
    let wp = (ObjectKind::Waypoint, 0);
    let plc = (ObjectKind::Placeable, 0);
    let select = |h: &mut Harness<'_, Moonglow>, what| {
        h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![what];
        settle(h);
        // (Past the double-click time: the next click is a click of its own.)
        h.run_steps(30);
    };
    // A point on the ring of `what`, selected, toward `toward` from its middle.
    let on_ring = |h: &mut Harness<'_, Moonglow>, what, toward: Vec3| {
        select(h, what);
        let view = &h.state().area_views[&area];
        let pivot = view.ring_places()[0].0;
        pivot + toward.normalize() * view.handle_radius_at(pivot).unwrap()
    };
    let chest = ("plc_chest1", ResType::UTP);
    let chest_on = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        insert_at(h, area, chest, "Placeable List", [p.x, p.y, 0.0], &[]);
    };
    // A chest on area_harness's waypoint 0's ring (the waypoint stands at
    // the encounter's middle), then one on the encounter's: placeable 0.
    let on_waypoint_ring = on_ring(&mut h, wp, Vec3::new(1.0, -1.0, 0.0));
    chest_on(&mut h, on_waypoint_ring);
    let on_encounter_ring = on_ring(&mut h, enc, Vec3::new(-1.0, 1.0, 0.0));
    chest_on(&mut h, on_encounter_ring);
    let selection = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.clone();
    let float = |h: &mut Harness<'_, Moonglow>, list: &str, field: &str| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list(list).unwrap()[0].float(field).unwrap()
    };
    let corner = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let encounters = ws.doc(&git_key).unwrap().root.list("Encounter List").unwrap();
        let point = &encounters[0].list("Geometry").unwrap()[1];
        (point.float("X").unwrap_or(0.0), point.float("Y").unwrap_or(0.0))
    };
    let under = |h: &Harness<'_, Moonglow>, at: egui::Pos2| {
        let view = &h.state().area_views[&area];
        let model = view.model.as_ref().unwrap();
        let all =
            view.pick_all(at).into_iter().map(|i| (model.objects[i].kind, model.objects[i].index));
        all.collect::<Vec<_>>()
    };
    let click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        h.step();
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        settle(h);
    };
    // A selected waypoint's ring (it is not an outline) keeps the click,
    // a chest in front of it or not.
    let at_waypoint_ring = screen(&h, area, on_waypoint_ring);
    select(&mut h, wp);
    assert_eq!(under(&h, at_waypoint_ring)[0], (ObjectKind::Placeable, 1), "on the second chest");
    click(&mut h, at_waypoint_ring);
    assert_eq!(selection(&h), [wp], "a click on a selected waypoint's ring");

    // With the encounter selected, a click on the chest in its ring's band
    // selects the chest.
    let at = screen(&h, area, on_encounter_ring);
    select(&mut h, enc);
    assert_eq!(under(&h, at), [plc, enc], "what is under the first chest");
    click(&mut h, at);
    assert_eq!(selection(&h), [plc], "a click on the chest in the ring's band");

    // With the encounter selected, a drag of it 4 m west moves it.
    select(&mut h, enc);
    let enc_x = float(&mut h, "Encounter List", "XPosition");
    let enc_corner = corner(&mut h);
    let west = on_encounter_ring - Vec3::X * 4.0;
    let to = screen(&h, area, west);
    drag(&mut h, at, to);
    settle(&mut h);
    let chest_x = float(&mut h, "Placeable List", "X");
    assert!((chest_x - west.x).abs() < 0.3, "the chest moved 4 m west: {chest_x}");
    assert_eq!(float(&mut h, "Encounter List", "XPosition"), enc_x, "the encounter stayed");
    assert_eq!(corner(&mut h), enc_corner, "the encounter did not turn");

    // Where the chest stood is bare ground now: a drag there along the
    // ring turns the encounter, and the chest stays.
    select(&mut h, enc);
    assert_eq!(under(&h, at), [enc], "only the encounter where the chest stood");
    let middle = screen(&h, area, h.state().area_views[&area].ring_places()[0].0);
    let out = at - middle;
    drag(&mut h, at, middle + egui::vec2(-out.y, out.x));
    settle(&mut h);
    assert_eq!(selection(&h), [enc], "the encounter stays selected");
    assert_ne!(corner(&mut h), enc_corner, "the ring turned the encounter");
    let chest_after = float(&mut h, "Placeable List", "X");
    assert_eq!(chest_after, chest_x, "the chest stayed");
}

/// 5.1.0's review (F1, faults 1 and 2): a selected encounter lies on the
/// ground under what stands inside it, and does not take the clicks,
/// right-clicks and drags meant for that: a waypoint at its middle is
/// dragged, right-clicked and clicked again as itself.
#[test]
fn a_selected_outline_gives_way_to_what_stands_inside_it() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("outline-gives-way") else { return };
    encounter_round_waypoint(&mut h, area);
    let git_key = ResKey::new(area, ResType::GIT);
    let enc = (ObjectKind::Encounter, 0);
    let wp = (ObjectKind::Waypoint, 0);
    let selection = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.clone();
    let click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2, m: egui::Modifiers| {
        h.event(egui::Event::ModifiersChanged(m));
        h.hover_at(at);
        press(h, at, true, m);
        press(h, at, false, m);
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        settle(h);
        // (Past the double-click time: the next click is a click of its own.)
        h.run_steps(30);
    };
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            let button = egui::PointerButton::Secondary;
            let modifiers = egui::Modifiers::NONE;
            h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        }
        settle(h);
        h.key_press(egui::Key::Escape);
        settle(h);
    };
    let wp_at = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    // (Both are under the pointer there, the waypoint nearer.)
    let under = |h: &Harness<'_, Moonglow>, at: egui::Pos2| {
        let view = &h.state().area_views[&area];
        let model = view.model.as_ref().unwrap();
        let all =
            view.pick_all(at).into_iter().map(|i| (model.objects[i].kind, model.objects[i].index));
        all.collect::<Vec<_>>()
    };
    assert_eq!(under(&h, wp_at), [wp, enc], "what is under the waypoint");
    // The encounter, clicked inside away from the waypoint, is selected.
    let inside = screen(&h, area, Vec3::new(24.0, 16.0, 0.0));
    click(&mut h, inside, egui::Modifiers::NONE);
    assert_eq!(selection(&h), [enc], "a click inside the outline selects the encounter");

    // A click on the waypoint selects it, and a second click on it, already
    // selected, keeps it (it is not an outline: nothing behind it is cycled to).
    click(&mut h, wp_at, egui::Modifiers::NONE);
    assert_eq!(selection(&h), [wp], "a click on the waypoint inside the selected outline");
    click(&mut h, wp_at, egui::Modifiers::NONE);
    assert_eq!(selection(&h), [wp], "a second click on the selected waypoint keeps it");

    // With the encounter selected, a right-click on the waypoint selects
    // the waypoint (the menu's Delete and Adjust Location are its).
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![enc];
    settle(&mut h);
    right_click(&mut h, wp_at);
    assert_eq!(selection(&h), [wp], "right-click on what stands inside");

    // With the encounter selected, a drag of the waypoint 3 m east moves
    // the waypoint, not the encounter.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![enc];
    settle(&mut h);
    let float = |h: &mut Harness<'_, Moonglow>, list: &str, field: &str| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list(list).unwrap()[0].float(field).unwrap()
    };
    let enc_x = float(&mut h, "Encounter List", "XPosition");
    let to = screen(&h, area, Vec3::new(23.0, 20.0, 0.0));
    drag(&mut h, wp_at, to);
    settle(&mut h);
    let wp_x = float(&mut h, "WaypointList", "XPosition");
    assert!((wp_x - 23.0).abs() < 0.3, "the waypoint moved 3 m east: {wp_x}");
    assert_eq!(float(&mut h, "Encounter List", "XPosition"), enc_x, "the encounter stayed");
}

/// 5.1.0's review (F1, fault 6): Adjust Location on an area held
/// read-only does not auto-save (the write would be refused): a click
/// away, or another object selected, keeps the edit in the dialog, whose
/// note says why, and OK and Apply are off.
#[test]
fn adjust_location_on_a_read_only_area_keeps_the_edit() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = read_only_area_harness("adjust-read-only") else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    settle(&mut h);
    let adjust = mg_ui::area_tools::adjust(&h.state().area_views[&area]).unwrap();
    h.state_mut().adjust = Some(adjust);
    settle(&mut h);
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.y = 24.0;
        a.changed[1] = true;
    }
    h.run_steps(2);
    // A click away, on the Status Bar.
    let away = egui::pos2(8.0, h.ctx.content_rect().bottom() - 10.0);
    h.hover_at(away);
    press(&h, away, true, egui::Modifiers::NONE);
    press(&h, away, false, egui::Modifiers::NONE);
    settle(&mut h);
    let a = h.state().adjust.as_ref().expect("the dialog stays open");
    assert!(a.has_changes() && (a.position.y - 24.0).abs() < 0.01, "the edit kept: {a:?}");
    h.get_by_label_contains("read-only here, so what you change is not saved");
    assert!(h.get_by_label("OK").accesskit_node().is_disabled(), "OK off");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled(), "Apply off");
    // Another object selected: the edit is kept, the dialog on the chest.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    settle(&mut h);
    let a = h.state().adjust.as_ref().expect("the dialog stays open");
    assert_eq!(a.objects, [(ObjectKind::Placeable, 0)], "still the chest's");
    assert!(a.has_changes() && (a.position.y - 24.0).abs() < 0.01, "the edit kept: {a:?}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None, "nothing written");
}

/// 5.1.0's review (F1, fault 5): Escape in Adjust Location closes it and
/// takes back what was not applied, as Cancel does.
#[test]
fn escape_in_adjust_location_discards_the_edit() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("adjust-escape") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    let wp_x = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("WaypointList").unwrap()[0].float("XPosition").unwrap()
    };
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    settle(&mut h);
    let adjust = mg_ui::area_tools::adjust(&h.state().area_views[&area]).unwrap();
    h.state_mut().adjust = Some(adjust);
    settle(&mut h);
    let was = wp_x(&mut h);
    {
        let a = h.state_mut().adjust.as_mut().unwrap();
        a.position.x = was + 7.0;
        a.changed[0] = true;
    }
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().adjust.is_none(), "closed");
    assert!((wp_x(&mut h) - was).abs() < 0.01, "the edit taken back");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None, "nothing written");
}

/// Adjust Location open with nothing changed in it follows the object
/// moved in the view: a drag of the waypoint shows in its numbers once it
/// is let go (F1: refreshed when the view's model changes, not every
/// frame).
#[test]
fn adjust_location_follows_a_drag_in_the_view() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("adjust-autosave") else { return };
    // (The waypoint clear above the dialog, in the middle of the window.)
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().target =
        Vec3::new(25.0, 12.0, 0.0);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    settle(&mut h);
    let adjust = mg_ui::area_tools::adjust(&h.state().area_views[&area]).unwrap();
    h.state_mut().adjust = Some(adjust);
    settle(&mut h);
    let x = |h: &Harness<'_, Moonglow>| h.state().adjust.as_ref().unwrap().position.x;
    assert!((x(&h) - 20.0).abs() < 0.01, "at first: {}", x(&h));
    let from = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    let to = screen(&h, area, Vec3::new(23.0, 20.0, 0.0));
    drag(&mut h, from, to);
    settle(&mut h);
    let git_key = ResKey::new(area, ResType::GIT);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let moved =
        ws.doc(&git_key).unwrap().root.list("WaypointList").unwrap()[0].float("XPosition").unwrap();
    assert!((moved - 23.0).abs() < 0.3, "the waypoint was dragged: {moved}");
    assert!((x(&h) - 23.0).abs() < 0.3, "the dialog's X followed the drag: {}", x(&h));
    assert!(!h.state().adjust.as_ref().unwrap().has_changes(), "still clean");
}

/// A placed creature's Scale (its Properties, Appearance): the slider
/// shows in the area's view as it is dragged and is one undoable step when
/// let go; the number sets it on each of several, the rest of each one's
/// own transform left. At 1 nothing is left of it. A blueprint has none,
/// and says so.
#[test]
fn a_placed_creature_s_scale_is_set_in_its_properties() {
    use glam::Vec3;
    use mg_area::ObjectKind::Creature;
    let badgers = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("nw_badger", ResType::UTC).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut items = Vec::new();
        for x in [12.0, 17.0] {
            let at = Placement { position: [x, 20.0, 0.0], rotation: 0.0 };
            items.push(instance(&placing, ResType::UTC, &bp, at, &[]).unwrap());
        }
        let turned =
            mg_area::VisualTransform { rotate: Vec3::new(30.0, 0.0, 0.0), ..Default::default() };
        items[1].set("VisTransformList", mg_area::edit::visual_transform_list(turned));
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Creature List", mg_gff::Value::List(items));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("scale-field", "ttr01", None, 4, None, &badgers)
    else {
        return;
    };
    h.set_size(egui::vec2(1500.0, 1200.0));
    unfold_right_dock(&mut h);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Properties));
    settle(&mut h);
    let git_key = ResKey::new(area, ResType::GIT);
    let list = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("Creature List").unwrap().to_vec()
    };
    let scales = |h: &mut Harness<'_, Moonglow>| -> Vec<f32> {
        list(h).iter().map(mg_area::edit::scale_of).collect()
    };
    let was = list(&mut h);
    let select = |h: &mut Harness<'_, Moonglow>, which: &[usize]| {
        let path = mg_edit::GffPath::root().item("Creature List", which[0]);
        h.state_mut().blueprint_pages.insert((git_key, path), "Appearance");
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = which.iter().map(|&i| (Creature, i)).collect();
        settle(h);
        let at = h.get_by_label("Pages").get_by_label("Appearance").rect().center();
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        settle(h);
        h.run_steps(20);
    };
    if let Some(o) = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) = (Vec3::new(14.0, 20.0, 0.5), 9.0, -1.57, 0.6);
    }
    fn field<'a>(h: &'a Harness<'_, Moonglow>) -> egui_kittest::Node<'a> {
        let slider =
            |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Slider;
        h.get_all_by_label("Scale").find(slider).expect("its slider")
    }
    select(&mut h, &[0]);
    field(&h).scroll_to_me();
    h.run_steps(20);
    let slider = field(&h).rect();
    let at = screen(&h, area, Vec3::new(12.0, 20.0, 1.0));
    let before = h.render().expect("render");
    press(&h, slider.center(), true, egui::Modifiers::NONE);
    h.run_steps(2);
    h.hover_at(slider.center() + egui::vec2(slider.width() * 0.3, 0.0));
    h.run_steps(10);
    assert_eq!(list(&mut h), was, "held: nothing written");
    let held = h.render().expect("render");
    if let Some(dir) = shot_dir("ui-scale-field") {
        before.save(dir.join("before.png")).unwrap();
        held.save(dir.join("held.png")).unwrap();
    }
    let ppp = before.width() as f32 / 1500.0;
    let mut differ = 0;
    for dy in -60..60 {
        for dx in -60..60 {
            let (x, y) = ((at.x * ppp) as i32 + dx, (at.y * ppp) as i32 + dy);
            let (p, q) = (before.get_pixel(x as u32, y as u32), held.get_pixel(x as u32, y as u32));
            differ += i32::from((0..3).any(|c| p[c].abs_diff(q[c]) > 40));
        }
    }
    assert!(differ > 300, "shown larger as it is dragged: {differ} pixels");
    press(
        &h,
        slider.center() + egui::vec2(slider.width() * 0.3, 0.0),
        false,
        egui::Modifiers::NONE,
    );
    settle(&mut h);
    let now = scales(&mut h);
    assert!(now[0] > 1.1 && now[1] == 1.0, "{now:?}");
    assert_eq!(list(&mut h)[1], was[1]);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(list(&mut h), was, "one step");

    // Past the slider's ends (0.25 and 4): shown there, changed by neither
    // looking nor the pointer over it.
    for x in [10.0, 0.1] {
        let (label, value) = mg_area::edit::scale_fields(&was[0], x).remove(0);
        let path = mg_edit::GffPath::root().item("Creature List", 0);
        let edit = mg_edit::Edit::SetField { key: git_key, path, label: label.into(), value };
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("x", vec![edit])));
        settle(&mut h);
        let set = list(&mut h);
        assert_eq!(scales(&mut h)[0], x);
        h.hover_at(field(&h).rect().center());
        h.run_steps(20);
        assert_eq!(list(&mut h), set, "{x}: looked at");
        let shown = format!("{x:.2}");
        assert!(h.get_all_by_value(&shown).next().is_some(), "{shown}");
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
    }
    assert_eq!(list(&mut h), was);
    // Dragged to its end, the slider goes no further.
    let end = slider.right_center() - egui::vec2(1.0, 0.0);
    press(&h, slider.center(), true, egui::Modifiers::NONE);
    h.run_steps(2);
    h.hover_at(end + egui::vec2(30.0, 0.0));
    h.run_steps(4);
    press(&h, end + egui::vec2(30.0, 0.0), false, egui::Modifiers::NONE);
    settle(&mut h);
    assert_eq!(scales(&mut h)[0], 4.0);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);

    // The number, on both, each its own transform.
    select(&mut h, &[0, 1]);
    field(&h).scroll_to_me();
    h.run_steps(20);
    let up = h.get_by_label("ScaleX: One More").rect().center();
    press(&h, up, true, egui::Modifiers::NONE);
    press(&h, up, false, egui::Modifiers::NONE);
    h.run_steps(60);
    settle(&mut h);
    assert_eq!(scales(&mut h), [1.1, 1.1]);
    let turned = |s: &mg_gff::Struct| mg_area::VisualTransform::read(s).unwrap().rotate.x;
    assert_eq!(list(&mut h).iter().map(turned).collect::<Vec<_>>(), [0.0, 30.0]);
    let down = h.get_by_label("ScaleX: One Less").rect().center();
    press(&h, down, true, egui::Modifiers::NONE);
    press(&h, down, false, egui::Modifiers::NONE);
    h.run_steps(60);
    settle(&mut h);
    assert_eq!(list(&mut h)[0], was[0], "nothing left of it at 1");
    assert_eq!(list(&mut h)[1], was[1], "and the other's turn stays");
}

/// A creature's blueprint has no Scale, and its page says why.
#[test]
fn a_creature_s_blueprint_says_it_has_no_scale() {
    let Some((mut h, key)) = blueprint_harness("nw_badger", "scale_blueprint", ResType::UTC) else {
        return;
    };
    h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), "Appearance");
    settle(&mut h);
    assert!(h.query_by_label("ScaleX: One More").is_none());
    assert!(h.query_by_label_contains("A creature's blueprint has no Scale").is_some());
    if let Some(dir) = shot_dir("scale_bp_utc") {
        h.get_by_label_contains("A creature's blueprint has no Scale").scroll_to_me();
        h.run_steps(20);
        h.render().expect("render").save(dir.join("page.png")).unwrap();
    }
}

/// A placeable's and an item's blueprint have Scale, as one step each way
/// and with nothing left at 1; a static placeable's is off and says why; a
/// door's has none.
#[test]
fn a_placeable_s_and_an_item_s_blueprint_have_a_scale() {
    for (name, t, page) in [
        ("plc_chest1", ResType::UTP, "Basic"),
        ("nw_wswss001", ResType::UTI, "Appearance"),
        ("nw_door_ttr_01", ResType::UTD, "Basic"),
    ] {
        let copy = format!("scale_bp_{}", t.extension().unwrap());
        let Some((mut h, key)) = blueprint_harness(name, &copy, t) else { return };
        h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
        settle(&mut h);
        if t == ResType::UTD {
            assert!(h.query_by_label("ScaleX: One More").is_none(), "a door has none");
            continue;
        }
        let root = |h: &mut Harness<'_, Moonglow>| {
            h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().root.clone()
        };
        let was = root(&mut h);
        let step = |h: &mut Harness<'_, Moonglow>, label: &str| {
            h.get_by_label(label).scroll_to_me();
            h.run_steps(20);
            let at = h.get_by_label(label).rect().center();
            press(h, at, true, egui::Modifiers::NONE);
            press(h, at, false, egui::Modifiers::NONE);
            h.run_steps(60);
            settle(h);
        };
        step(&mut h, "ScaleX: One More");
        // (The harness's frames are long: a press there repeats, alike each
        // way.)
        assert!(mg_area::edit::scale_of(&root(&mut h)) > 1.0, "{name}");
        if let Some(dir) = shot_dir(&copy) {
            h.render().expect("render").save(dir.join("page.png")).unwrap();
        }
        step(&mut h, "ScaleX: One Less");
        assert!(!root(&mut h).contains("VisTransformList"), "{name}: nothing left at 1");
        if t == ResType::UTI {
            continue;
        }
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
        assert_eq!(root(&mut h), was, "each one step");
        let edit = mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "Static".into(),
            value: Some(mg_gff::Value::Byte(1)),
        };
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("x", vec![edit])));
        settle(&mut h);
        assert!(h.query_by_label_contains("Uncheck Static to set one.").is_some());
        let off = h.get_by_label("ScaleX: One More").accesskit_node().is_disabled();
        assert!(off, "off for a static one");
        step(&mut h, "ScaleX: One More");
        assert_eq!(mg_area::edit::scale_of(&root(&mut h)), 1.0, "off for a static one");
        if let Some(dir) = shot_dir("scale_bp_static") {
            h.render().expect("render").save(dir.join("page.png")).unwrap();
        }
    }
}

/// A blueprint's three scales with their lock: on where they are alike,
/// where a number sets all three; off, one axis alone; off as the row opens
/// on scales that differ. The lock writes nothing, and each change is one
/// step of Undo, named by the row and by the axis set alone.
#[test]
fn the_scale_s_lock_sets_the_three_axes_together_or_one() {
    use egui::accesskit::Toggled;
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "scale_lock", ResType::UTP) else {
        return;
    };
    settle(&mut h);
    let root = |h: &mut Harness<'_, Moonglow>| field(h, &key);
    let axes = |h: &mut Harness<'_, Moonglow>| mg_area::edit::scale_axes_of(&root(h)).to_array();
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        let at = h.get_by_label(label).rect().center();
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(60);
        settle(h);
    };
    let locked = |h: &Harness<'_, Moonglow>| {
        h.get_by_label("Lock Scale").accesskit_node().toggled() == Some(Toggled::True)
    };
    let was = root(&mut h);
    for name in ["ScaleX", "ScaleY", "ScaleZ"] {
        assert!(h.query_by_label(&format!("{name}: One More")).is_some(), "{name}");
    }
    assert!(locked(&h), "alike: on");
    click(&mut h, "ScaleY: One More");
    let [x, y, z] = axes(&mut h);
    assert!(x > 1.0 && x == y && y == z, "all three: {x} {y} {z}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Scale"));
    let alike = root(&mut h);
    click(&mut h, "Lock Scale");
    assert!(!locked(&h));
    assert_eq!(root(&mut h), alike, "the lock writes nothing");
    click(&mut h, "ScaleZ: One More");
    let [x2, y2, z2] = axes(&mut h);
    assert!((x2, y2) == (x, y) && z2 > z, "ScaleZ alone: {x2} {y2} {z2}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Scale Z"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(root(&mut h), alike, "one step");
    assert!(!locked(&h), "stays as set while the row is shown");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    // Another page and back: the row opens again, its axes unequal.
    for page in ["Lock", "Basic"] {
        h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
        settle(&mut h);
    }
    assert!(!locked(&h), "unequal: off");
    // On over unequal axes writes nothing. The next number sets the three.
    let unequal = root(&mut h);
    click(&mut h, "Lock Scale");
    assert!(locked(&h));
    assert_eq!(root(&mut h), unequal);
    click(&mut h, "ScaleX: One Less");
    let [x, y, z] = axes(&mut h);
    assert!(x == y && y == z, "all three: {x} {y} {z}");
    for _ in 0..3 {
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
    }
    assert_eq!(root(&mut h), was, "each one step");
}

/// Placed placeables edited together, differing in ScaleY alone: that
/// number is marked, the lock opens off as one has unequal axes, and an
/// axis set leaves each object its own other two.
#[test]
fn the_scale_s_axes_edited_together_are_marked_and_set_one_by_one() {
    use egui::accesskit::Toggled;
    use mg_area::ObjectKind::Placeable;
    let uneven = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        scaled_chests(m, game, area);
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        let mut list = git.root.list("Placeable List").unwrap().to_vec();
        let v = mg_area::VisualTransform {
            scale: glam::Vec3::new(2.0, 3.0, 2.0),
            ..Default::default()
        };
        list[1].set("VisTransformList", mg_area::edit::visual_transform_list(v));
        git.root.set("Placeable List", mg_gff::Value::List(list));
        m.set_gff(key, &git).unwrap();
    };
    let Some((mut h, area)) =
        area_ui_harness_with("scale-axes-together", "ttr01", None, 4, None, &uneven)
    else {
        return;
    };
    h.set_size(egui::vec2(1500.0, 1200.0));
    unfold_right_dock(&mut h);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Properties));
    settle(&mut h);
    let git = ResKey::new(area, ResType::GIT);
    let axes = |h: &mut Harness<'_, Moonglow>| -> Vec<[f32; 3]> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let list = ws.doc(&git).unwrap().root.list("Placeable List").unwrap();
        list.iter().map(|s| mg_area::edit::scale_axes_of(s).to_array()).collect()
    };
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    h.state_mut().blueprint_pages.insert((git, path), "Basic");
    let select = |h: &mut Harness<'_, Moonglow>, which: &[usize]| {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = which.iter().map(|&i| (Placeable, i)).collect();
        settle(h);
        h.run_steps(20);
    };
    let marks = |h: &Harness<'_, Moonglow>| -> Vec<f32> {
        h.query_all_by_value("mixed").map(|n| n.rect().center().y).collect()
    };
    let locked = |h: &Harness<'_, Moonglow>| {
        h.get_by_label("Lock Scale").accesskit_node().toggled() == Some(Toggled::True)
    };
    select(&mut h, &[0]);
    assert!(locked(&h), "one with its axes alike");
    // (The same row for another selection opens anew.)
    select(&mut h, &[0, 1]);
    assert!(!locked(&h), "one of them has unequal axes");
    h.get_by_label("ScaleY: One More").scroll_to_me();
    h.run_steps(20);
    // (Whole in a Right Dock at its narrowest, the marks' room and all.)
    right_dock_width(&mut h, 280.0);
    settle(&mut h);
    h.get_by_label("ScaleZ: One More").scroll_to_me();
    h.run_steps(20);
    let (arrow, dock) = (h.get_by_label("ScaleZ: One More").rect(), right_dock_rect(&h));
    if let Some(dir) = shot_dir("scale_axes_together") {
        h.render().expect("render").save(dir.join("dock.png")).unwrap();
    }
    assert!(arrow.right() <= dock.right() - 8.0, "{arrow:?} of {dock:?}");
    // (A number's two arrows meet at its middle: under the upper one.)
    let marked = |h: &Harness<'_, Moonglow>, name: &str| {
        let middle = h.get_by_label(&format!("{name}: One More")).rect().bottom();
        marks(h).iter().any(|at| (at - middle).abs() < 8.0)
    };
    let all = ["ScaleX", "ScaleY", "ScaleZ"].map(|name| marked(&h, name));
    assert_eq!(all, [false, true, false], "ScaleY alone: {:?}", marks(&h));
    let was = axes(&mut h);
    h.get_by_label("ScaleZ: One More").scroll_to_me();
    h.run_steps(10);
    let at = h.get_by_label("ScaleZ: One More").rect().center();
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(60);
    settle(&mut h);
    let now = axes(&mut h);
    for i in 0..2 {
        assert_eq!(now[i][..2], was[i][..2], "{i}: its own ScaleX and ScaleY");
        assert!(now[i][2] > 2.0, "{i}: ScaleZ set");
    }
    assert_eq!(now[0][2], now[1][2]);
    assert_eq!(now[2..], was[2..], "those not selected");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Scale Z"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(axes(&mut h), was, "one step");
}

/// Four chests: one of a plain blueprint, one of a blueprint at 2, one of a
/// blueprint there is none of (the three at 2), and a static one.
fn scaled_chests(m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef) {
    use mg_module::instances::{Placement, Placing, instance};
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let mut plain = Gff::read(&game.resman.get(&chest).unwrap()).unwrap();
    plain.root.set("Static", mg_gff::Value::Byte(0));
    let two = mg_area::VisualTransform { scale: glam::Vec3::splat(2.0), ..Default::default() };
    let list = mg_area::edit::visual_transform_list(two);
    let mut scaled = plain.clone();
    let of = |n: &str| ResKey::parse(n, ResType::UTP).unwrap();
    for (gff, name) in [(&mut plain, "mg_sc_one"), (&mut scaled, "mg_sc_two")] {
        gff.root.set("TemplateResRef", mg_gff::Value::resref(of(name).resref));
    }
    scaled.root.set("VisTransformList", list.clone());
    m.set_gff(of("mg_sc_one"), &plain).unwrap();
    m.set_gff(of("mg_sc_two"), &scaled).unwrap();
    let entry = |n: &str| {
        let mut e = mg_gff::Struct::new(0);
        e.set("NAME", mg_gff::Value::String(n.into()));
        e.set("RESREF", mg_gff::Value::resref(of(n).resref));
        e
    };
    let mut category = mg_gff::Struct::new(0);
    category.set("NAME", mg_gff::Value::String("Chests".into()));
    category.set("ID", mg_gff::Value::Byte(1));
    let chests = ["mg_sc_one", "mg_sc_two"].map(entry);
    category.set("LIST", mg_gff::Value::List(chests.into()));
    let mut palette = Gff::new(*b"ITP ");
    palette.root.set("MAIN", mg_gff::Value::List(vec![category]));
    m.set_gff(ResKey::parse("placeablepalcus", ResType::ITP).unwrap(), &palette).unwrap();
    let sword = ResKey::parse("nw_wswls001", ResType::UTI).unwrap();
    let mut sword = Gff::read(&game.resman.get(&sword).unwrap()).unwrap();
    sword.root.set("VisTransformList", list.clone());
    let at = Placement { position: [14.0, 14.0, 0.0], rotation: 0.0 };
    let sword = instance(&placing, ResType::UTI, &sword.root, at, &[]).unwrap();
    let mut gone = plain.clone();
    gone.root.set("TemplateResRef", mg_gff::Value::resref(of("mg_sc_gone").resref));
    let mut fixed = plain.clone();
    fixed.root.set("Static", mg_gff::Value::Byte(1));
    let mut items = Vec::new();
    for (i, bp) in [&plain, &scaled, &gone, &fixed].into_iter().enumerate() {
        let at = Placement { position: [10.0 + 3.0 * i as f32, 20.0, 0.0], rotation: 0.0 };
        let mut s = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        if i < 3 {
            s.set("VisTransformList", list.clone());
        }
        items.push(s);
    }
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    git.root.set("Placeable List", mg_gff::Value::List(items));
    git.root.set("List", mg_gff::Value::List(vec![sword]));
    m.set_gff(key, &git).unwrap();
}

/// What would be placed is boxed as big as its blueprint's scale draws it.
#[test]
fn a_scaled_blueprint_s_ghost_has_its_box_scaled() {
    let Some((mut h, area)) =
        area_harness_with("scale-ghost", "ttr01", None, 4, None, &scaled_chests)
    else {
        return;
    };
    let sizes: Vec<glam::Vec3> = ["mg_sc_one", "mg_sc_two"]
        .map(|name| {
            show_palette(h.state_mut());
            h.state_mut().palette.selected = ResKey::parse(name, ResType::UTP);
            settle(&mut h);
            let at = screen(&h, area, glam::Vec3::new(14.0, 12.0, 0.0));
            h.hover_at(at);
            h.run_steps(5);
            let (t, (min, max)) = h.state().area_views[&area].ghost_box.expect("a ghost");
            t.transform_vector3(max - min).abs()
        })
        .into();
    assert!(sizes[0].min_element() > 0.1, "{sizes:?}");
    assert!((sizes[1] - sizes[0] * 2.0).length() < 1e-3, "{sizes:?}");
}

/// Pieces of a row stand end to end by the size their blueprint's scale
/// draws them at.
#[test]
fn a_row_s_pieces_stand_by_their_blueprint_s_scale() {
    use glam::Vec3;
    let Some((mut h, area)) =
        area_harness_with("scale-row", "ttr01", None, 4, None, &scaled_chests)
    else {
        return;
    };
    let steps = ["mg_sc_one", "mg_sc_two"].map(|name| {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = ResKey::parse(name, ResType::UTP);
        app.paint = true;
        app.settings.paint.row = true;
        app.settings.paint.gap_cm = 0;
        settle(&mut h);
        let (from, to) = (Vec3::new(8.0, 12.0, 0.0), Vec3::new(30.0, 12.0, 0.0));
        let (from, to) = (screen(&h, area, from), screen(&h, area, to));
        h.hover_at(from);
        h.run_steps(1);
        press(&h, from, true, egui::Modifiers::NONE);
        for k in 1..=6 {
            h.hover_at(from + (to - from) * (k as f32 / 6.0));
        }
        h.run_steps(1);
        press(&h, to, false, egui::Modifiers::NONE);
        h.run_steps(3);
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let x: Vec<f32> = (git.root.list("Placeable List").unwrap().iter().skip(4))
            .map(|s| s.float("X").unwrap())
            .collect();
        assert!(x.len() >= 3, "{name}: {x:?}");
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        x[1] - x[0]
    });
    assert!(steps[0] > 0.5 && (steps[1] - steps[0] * 2.0).abs() < 0.02, "{steps:?}");
}

/// Placed placeables: set on those that aren't static, the rest said;
/// brought to 1, one of a blueprint with a transform keeps an entry at rest
/// and one of a blueprint without it, or of none there is, keeps nothing.
#[test]
fn a_placed_placeable_s_scale_is_set_in_its_properties() {
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area)) =
        area_ui_harness_with("scale-placeables", "ttr01", None, 4, None, &scaled_chests)
    else {
        return;
    };
    h.set_size(egui::vec2(1500.0, 1200.0));
    unfold_right_dock(&mut h);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Properties));
    settle(&mut h);
    let git = ResKey::new(area, ResType::GIT);
    let list = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("Placeable List").unwrap().to_vec()
    };
    let was = list(&mut h);
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    h.state_mut().blueprint_pages.insert((git, path), "Basic");
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        (0..4).map(|i| (Placeable, i)).collect();
    settle(&mut h);
    h.run_steps(20);
    assert!(h.query_by_label_contains("1 of these placeables is static").is_some());
    // (Whole in a Right Dock at its narrowest too.)
    right_dock_width(&mut h, 280.0);
    settle(&mut h);
    let (arrow, dock) = (h.get_by_label("ScaleX: One More").rect(), right_dock_rect(&h));
    assert!(arrow.right() <= dock.right() - 8.0, "{arrow:?} of {dock:?}");
    right_dock_width(&mut h, 470.0);
    settle(&mut h);
    let step = |h: &mut Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(label).scroll_to_me();
        h.run_steps(10);
        let at = h.get_by_label(label).rect().center();
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(60);
        settle(h);
    };
    step(&mut h, "ScaleX: One More");
    let more = list(&mut h);
    assert!(more[..3].iter().all(|s| mg_area::edit::scale_of(s) > 2.0), "set on the rest");
    assert_eq!(more[3], was[3], "the static one untouched");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    // (Ten steps of 0.1 down, from 2 to 1.)
    for _ in 0..10 {
        step(&mut h, "ScaleX: One Less");
    }
    let now = list(&mut h);
    let has: Vec<bool> = now.iter().map(|s| s.contains("VisTransformList")).collect();
    assert_eq!(has, [false, true, false, false], "at rest only over a blueprint that has one");
    assert_eq!(now.iter().map(mg_area::edit::scale_of).collect::<Vec<_>>(), [1.0; 4]);
    assert_eq!(now[3], was[3], "the static one untouched");
    for _ in 0..10 {
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
    }
    assert_eq!(list(&mut h), was, "one step each");
}

/// Pictures of Scale on placed placeables (one, and one static), narrow and
/// wide and at scales 1 and 2, of a scaled blueprint's ghost, of its Preview
/// and of a creature's note.
#[test]
#[ignore]
fn look_object_scale() {
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area)) =
        area_harness_with("look-scale", "ttr01", None, 4, None, &scaled_chests)
    else {
        return;
    };
    let dir = mg_testkit::scratch_dir("look_object_scale");
    unfold_right_dock(&mut h);
    let git = ResKey::new(area, ResType::GIT);
    for scale in [1u16, 2] {
        h.set_size(egui::vec2(1500.0, 1100.0) * f32::from(scale));
        h.state_mut().settings.ui_scale = Some(100 * scale);
        for (name, width) in [("narrow", 280.0), ("wide", 470.0)] {
            h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Properties));
            settle(&mut h);
            right_dock_width(&mut h, width);
            for which in [0usize, 3] {
                let path = mg_edit::GffPath::root().item("Placeable List", which);
                h.state_mut().blueprint_pages.insert((git, path), "Basic");
                let view = h.state_mut().area_views.get_mut(&area).unwrap();
                view.selection = vec![(Placeable, which)];
                settle(&mut h);
                h.run_steps(20);
                let file = format!("{name}-{which}-{scale}.png");
                h.render().expect("render").save(dir.join(file)).unwrap();
            }
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            view.selection = vec![(mg_area::ObjectKind::Item, 0)];
            settle(&mut h);
            h.run_steps(20);
            let at = h.get_by_label("Pages").get_by_label("Appearance").rect().center();
            press(&h, at, true, egui::Modifiers::NONE);
            press(&h, at, false, egui::Modifiers::NONE);
            settle(&mut h);
            h.run_steps(20);
            let file = format!("{name}-item-{scale}.png");
            h.render().expect("render").save(dir.join(file)).unwrap();
        }
    }
    h.state_mut().settings.ui_scale = Some(100);
    h.set_size(egui::vec2(1500.0, 1100.0));
    settle(&mut h);
    if let Some(o) = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) =
            (glam::Vec3::new(14.0, 16.0, 0.5), 12.0, -1.57, 0.6);
    }
    for name in ["mg_sc_one", "mg_sc_two"] {
        let key = ResKey::parse(name, ResType::UTP).unwrap();
        show_palette(h.state_mut());
        h.state_mut().palette.selected = Some(key);
        settle(&mut h);
        let at = screen(&h, area, glam::Vec3::new(14.0, 16.0, 0.0));
        h.hover_at(at);
        h.run_steps(20);
        h.render().expect("render").save(dir.join(format!("ghost-{name}.png"))).unwrap();
        h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
        settle(&mut h);
        h.run_steps(20);
        h.render().expect("render").save(dir.join(format!("preview-{name}.png"))).unwrap();
    }
    let app = h.state_mut();
    app.settings.palette_gallery = true;
    show_palette(app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = "mg_sc".into();
    settle(&mut h);
    h.run_steps(40);
    h.render().expect("render").save(dir.join("palette.png")).unwrap();
}
