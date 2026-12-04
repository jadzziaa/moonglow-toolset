//! The area view's snapping (a builder's request, Discord): Snap and Turn
//! are on and off buttons in the area header, each with its list of
//! values; Q and E turn by the Turn list's angle, on or off; Ctrl held
//! after a drag begins flips the snapping for that drag, and the Status
//! Bar says so. (The header's room for them: `area_header.rs`; the
//! settings of an older Moonglow: `settings.rs`.)

use crate::common::*;
use egui::accesskit::Toggled;
use mg_area::ObjectKind;

/// Whether the area header's button `name` says it is on.
fn toggled(h: &Harness<'_, Moonglow>, name: &str) -> Option<Toggled> {
    h.get_by_label("Area header").get_by_label(name).accesskit_node().toggled()
}

/// Where waypoint `index` of `area` is drawn, and which way it faces
/// (radians).
fn placed(h: &Harness<'_, Moonglow>, area: ResRef, index: usize) -> (glam::Vec3, f32) {
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let mut waypoints = model.objects.iter().filter(|o| o.kind == ObjectKind::Waypoint);
    let o = waypoints.nth(index).unwrap();
    (o.position, o.rotation)
}

/// The camera's target in `area`.
fn target(h: &Harness<'_, Moonglow>, area: ResRef) -> glam::Vec3 {
    h.state().area_views[&area].orbit.unwrap().target
}

/// A drag of waypoint 0 begun, led `steps` steps east, then Ctrl pressed
/// and the drag led as far again: the Status Bar says `says` while Ctrl
/// is held; let go with Ctrl still down. The camera stays where it was.
fn drag_with_ctrl(h: &mut Harness<'_, Moonglow>, area: ResRef, says_now: &[&str]) {
    let (at, _) = placed(h, area, 0);
    let from = screen(h, area, at);
    h.hover_at(from);
    h.step();
    press(h, from, true, egui::Modifiers::NONE);
    // (One step a move: a drag starts past egui's threshold.)
    let step = egui::vec2(7.3, 2.1);
    for k in 1..=6 {
        h.hover_at(from + step * k as f32);
        h.step();
    }
    let camera = target(h, area);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
    for k in 7..=12 {
        h.hover_at(from + step * k as f32);
        h.step();
    }
    says(h, says_now, &[]);
    assert_eq!(target(h, area), camera, "Ctrl during the drag leaves the camera");
    press(h, from + step * 12.0, false, egui::Modifiers::COMMAND);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(h);
}

/// Snap and Turn: each an on and off button that says which to a screen
/// reader, off at first with 1 m and 15° chosen; a value chosen in the
/// list leaves the button as it was.
#[test]
fn snap_and_turn_are_on_and_off_buttons() {
    let Some((mut h, _area)) = area_harness("snap-toggles") else { return };
    settle(&mut h);
    let s = h.state().settings.snapping;
    assert_eq!((s.grid, s.grid_on, s.angle, s.angle_on), (100, false, 15, false), "the defaults");
    for name in ["Snap", "Turn"] {
        assert_eq!(toggled(&h, name), Some(Toggled::False), "{name}: off");
        h.get_by_label("Area header").get_by_label(name).click();
        h.run_steps(2);
        assert_eq!(toggled(&h, name), Some(Toggled::True), "{name}: on");
    }
    let s = h.state().settings.snapping;
    assert!(s.grid_on && s.angle_on, "both on in the settings");
    assert_eq!((s.grid, s.angle), (100, 15), "the values kept");
    h.get_by_label("Area header").get_by_label("Snap").click();
    h.run_steps(2);
    assert_eq!(toggled(&h, "Snap"), Some(Toggled::False), "Snap: off again");
    assert!(!h.state().settings.snapping.grid_on);
}

/// Q and E turn by the Turn list's angle with Turn off too.
#[test]
fn q_turns_by_the_chosen_angle_with_turn_off() {
    let Some((mut h, area)) = area_harness("snap-q") else { return };
    h.state_mut().settings.snapping.angle = 45;
    settle(&mut h);
    assert!(!h.state().settings.snapping.angle_on);
    let (at, before) = placed(&h, area, 0);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.hover_at(screen(&h, area, at));
    h.run_steps(1);
    h.key_press(egui::Key::Q);
    h.run_steps(2);
    rest_turn_keys(&mut h, area);
    settle(&mut h);
    let turned = placed(&h, area, 0).1 - before;
    assert!((turned - 45f32.to_radians()).abs() < 1e-4, "turned by {}°", turned.to_degrees());
}

/// Ctrl pressed after a drag began: with Snap off, the drag snaps to the
/// grid chosen; with it on, it moves freely. The Status Bar says which,
/// and the camera does not move.
#[test]
fn ctrl_after_a_drag_begins_flips_the_snapping() {
    let Some((mut h, area)) = area_harness("snap-ctrl") else { return };
    settle(&mut h);
    // Off: snapped while Ctrl is held.
    drag_with_ctrl(&mut h, area, &["Snap 1 m", "Ctrl: Snapping for this drag"]);
    let (at, _) = placed(&h, area, 0);
    assert!(at.x > 20.5, "moved east: {at}");
    let on_grid = |v: f32| (v - v.round()).abs() < 1e-3;
    assert!(on_grid(at.x) && on_grid(at.y), "on the 1 m grid: {at}");
    // On: free while Ctrl is held.
    h.state_mut().settings.snapping.grid_on = true;
    h.state_mut().settings.snapping.grid = 500;
    settle(&mut h);
    let was = placed(&h, area, 0).0;
    drag_with_ctrl(&mut h, area, &["Ctrl: Free for this drag"]);
    assert!(!h.state().status_said().iter().any(|s| s == "Snap 5 m"), "no snap said");
    let (at, _) = placed(&h, area, 0);
    assert!(at.x > was.x + 0.5, "moved east: {at}");
    assert!(!(at.x / 5.0 - (at.x / 5.0).round()).abs().lt(&1e-3), "off the 5 m grid: {at}");
}

/// Without Ctrl, a drag says how to flip its snapping; Ctrl at its start
/// is still the camera's.
#[test]
fn a_drag_says_how_to_flip_its_snapping() {
    let Some((mut h, area)) = area_harness("snap-hint") else { return };
    settle(&mut h);
    let (at, _) = placed(&h, area, 0);
    let from = screen(&h, area, at);
    h.hover_at(from);
    h.step();
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=6 {
        h.hover_at(from + egui::vec2(8.0 * k as f32, 0.0));
        h.step();
    }
    says(&mut h, &["Ctrl: Hold to snap"], &["Snap 1 m"]);
    press(&h, from + egui::vec2(48.0, 0.0), false, egui::Modifiers::NONE);
    settle(&mut h);
    // Ctrl from the start: the camera moves, the waypoint does not.
    let (at, _) = placed(&h, area, 0);
    let camera = target(&h, area);
    let from = screen(&h, area, at);
    h.hover_at(from);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
    h.step();
    press(&h, from, true, egui::Modifiers::COMMAND);
    for k in 1..=6 {
        h.hover_at(from + egui::vec2(8.0 * k as f32, 0.0));
        h.step();
    }
    press(&h, from + egui::vec2(48.0, 0.0), false, egui::Modifiers::COMMAND);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(&mut h);
    assert_eq!(placed(&h, area, 0).0, at, "the waypoint stays");
    assert_ne!(target(&h, area), camera, "the camera moved");
}
