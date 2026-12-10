//! The area view's snapping (a builder's request, Discord): Snap and Turn
//! are on and off buttons in the area header, each with its list of
//! values; Q and E turn by the Turn list's angle, on or off; V held
//! during a drag flips the snapping for that drag, Shift held or not, and
//! the Status Bar says so (Ctrl in 5.15.0, which moves the camera again
//! since; F in 5.15.1, which is Focus Selection's alone again). (The
//! header's room for them: `area_header.rs`; the settings of an older
//! Moonglow: `settings.rs`.)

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

/// V pressed (`down`) or let go, with `modifiers` held.
pub(crate) fn v_key(h: &mut Harness<'_, Moonglow>, down: bool, modifiers: egui::Modifiers) {
    h.event(egui::Event::Key {
        key: egui::Key::V,
        physical_key: Some(egui::Key::V),
        pressed: down,
        repeat: false,
        modifiers,
    });
}

/// A drag of waypoint 0 begun, led 6 steps east, then V pressed (with
/// `modifiers` held from then on) and the drag led as far again: the
/// Status Bar says `says_now` while V is held; let go with V still down.
/// The camera stays where it was.
fn drag_with_v(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    modifiers: egui::Modifiers,
    says_now: &[&str],
) {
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
    h.event(egui::Event::ModifiersChanged(modifiers));
    v_key(h, true, modifiers);
    for k in 7..=12 {
        h.hover_at(from + step * k as f32);
        h.step();
    }
    says(h, says_now, &[]);
    assert_eq!(target(h, area), camera, "V during the drag leaves the camera");
    press(h, from + step * 12.0, false, modifiers);
    v_key(h, false, modifiers);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(h);
}

/// Snap to Grid and Snap to Angle: each an on and off button that says which to a screen
/// reader, off at first with 1 m and 15° chosen; a value chosen in the
/// list leaves the button as it was.
#[test]
fn snap_and_turn_are_on_and_off_buttons() {
    let Some((mut h, _area)) = area_ui_harness("snap-toggles") else { return };
    settle(&mut h);
    let s = h.state().settings.snapping;
    assert_eq!((s.grid, s.grid_on, s.angle, s.angle_on), (100, false, 15, false), "the defaults");
    for name in ["Snap to Grid", "Snap to Angle"] {
        assert_eq!(toggled(&h, name), Some(Toggled::False), "{name}: off");
        h.get_by_label("Area header").get_by_label(name).click();
        h.run_steps(2);
        assert_eq!(toggled(&h, name), Some(Toggled::True), "{name}: on");
    }
    let s = h.state().settings.snapping;
    assert!(s.grid_on && s.angle_on, "both on in the settings");
    assert_eq!((s.grid, s.angle), (100, 15), "the values kept");
    h.get_by_label("Area header").get_by_label("Snap to Grid").click();
    h.run_steps(2);
    assert_eq!(toggled(&h, "Snap to Grid"), Some(Toggled::False), "Snap to Grid: off again");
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

/// V held during a drag: with Snap off, the drag snaps to the grid
/// chosen; with it on, it moves freely; with Shift held too, the same.
/// The Status Bar says which, and the camera does not move.
#[test]
fn v_during_a_drag_flips_the_snapping() {
    let Some((mut h, area)) = area_harness("snap-v") else { return };
    settle(&mut h);
    let none = egui::Modifiers::NONE;
    // Off: snapped while V is held.
    drag_with_v(&mut h, area, none, &["Snap 1 m", "V: Snapping"]);
    let (at, _) = placed(&h, area, 0);
    assert!(at.x > 20.5, "moved east: {at}");
    let on_grid = |v: f32| (v - v.round()).abs() < 1e-3;
    assert!(on_grid(at.x) && on_grid(at.y), "on the 1 m grid: {at}");
    // On: free while V is held.
    h.state_mut().settings.snapping.grid_on = true;
    h.state_mut().settings.snapping.grid = 500;
    settle(&mut h);
    let was = placed(&h, area, 0).0;
    drag_with_v(&mut h, area, none, &["V: Free"]);
    assert!(!h.state().status_said().iter().any(|s| s == "Snap 5 m"), "no snap said");
    let (at, _) = placed(&h, area, 0);
    assert!(at.x > was.x + 0.5, "moved east: {at}");
    assert!(!(at.x / 5.0 - (at.x / 5.0).round()).abs().lt(&1e-3), "off the 5 m grid: {at}");
    // Off again, Shift and V held: snapped.
    h.state_mut().settings.snapping.grid_on = false;
    h.state_mut().settings.snapping.grid = 100;
    settle(&mut h);
    drag_with_v(&mut h, area, egui::Modifiers::SHIFT, &["V: Snapping"]);
    let (at, _) = placed(&h, area, 0);
    assert!(on_grid(at.x) && on_grid(at.y), "with Shift, on the 1 m grid: {at}");
}

/// A drag says how to flip its snapping (V). Ctrl is the camera's: at a
/// drag's start, and pressed during a move too (as before 5.15.0, when it
/// was the flip). F is Focus Selection's alone.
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
    says(&mut h, &["V: Snap"], &["Snap 1 m"]);
    // Ctrl pressed during the move: the camera moves with the pointer.
    let camera = target(&h, area);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
    for k in 7..=12 {
        h.hover_at(from + egui::vec2(8.0 * k as f32, 0.0));
        h.step();
    }
    assert_ne!(target(&h, area), camera, "Ctrl during the move moves the camera");
    assert!(!h.state().status_said().iter().any(|s| s.contains("Snapping")), "no flip");
    press(&h, from + egui::vec2(96.0, 0.0), false, egui::Modifiers::COMMAND);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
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
    // F with no drag: Focus Selection, the camera brought to the waypoint.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.hover_at(screen(&h, area, at));
    h.step();
    h.key_press(egui::Key::F);
    settle(&mut h);
    let t = target(&h, area);
    assert!((t.truncate() - at.truncate()).length() < 0.5, "focused on {at}: {t}");
}

/// The placeables of `area`'s GIT: each place and bearing.
fn placeables(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<(f32, f32, f32)> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let list = git.root.list("Placeable List").unwrap_or(&[]);
    list.iter()
        .map(|p| (p.float("X").unwrap(), p.float("Y").unwrap(), p.float("Bearing").unwrap()))
        .collect()
}

/// A statue's row in the palette (its Placeables, filtered to it).
fn statue_row(h: &mut Harness<'_, Moonglow>) -> egui::Pos2 {
    show_palette(h.state_mut());
    h.run_steps(3);
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Placeable;
        (p.tiles, p.custom) = (false, false);
        p.filter = "plc_statue1".into();
    }
    h.state_mut().settings.palette_gallery = false;
    h.run_steps(5);
    settle(h);
    let dock = right_dock_rect(h);
    let mut rows = h.query_all_by_label_contains("Statue").map(|n| n.rect().center());
    rows.rfind(|c| dock.contains(*c)).expect("the statue's row in the palette")
}

/// A blueprint dragged from the palette, V pressed on the way: with
/// Snap off, it is placed on the 1 m grid, and the Status Bar says so.
#[test]
fn a_blueprint_dragged_in_snaps_while_v_is_held() {
    let Some((mut h, area)) = area_harness("snap-dnd") else { return };
    let row = statue_row(&mut h);
    let before = placeables(&mut h, area).len();
    let into = screen(&h, area, glam::Vec3::new(18.37, 21.61, 0.0));
    h.hover_at(row);
    h.step();
    press(&h, row, true, egui::Modifiers::NONE);
    h.step();
    for k in 1..=12 {
        h.hover_at(row + (into - row) * (k as f32 / 12.0));
        h.step();
    }
    let camera = target(&h, area);
    v_key(&mut h, true, egui::Modifiers::NONE);
    h.hover_at(into + egui::vec2(1.0, 0.0));
    h.step();
    h.hover_at(into);
    h.step();
    says(&mut h, &["V: Snapping"], &[]);
    press(&h, into, false, egui::Modifiers::NONE);
    v_key(&mut h, false, egui::Modifiers::NONE);
    settle(&mut h);
    let all = placeables(&mut h, area);
    assert_eq!(all.len(), before + 1, "placed");
    let (x, y, _) = all[before];
    let on_grid = |v: f32| (v - v.round()).abs() < 1e-3;
    assert!(on_grid(x) && on_grid(y), "on the 1 m grid: {x}, {y}");
    assert_eq!(target(&h, area), camera, "the camera stays");
}

/// A row painted at a slant, V pressed after it began: with Turn off,
/// its direction snaps to the Turn angle (15°).
#[test]
fn a_painted_row_snaps_its_direction_while_v_is_held() {
    let Some((mut h, area)) = area_harness("snap-row") else { return };
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(ResKey::parse("plc_statue1", ResType::UTP).unwrap());
        app.palette.chosen.clear();
        app.paint = true;
        app.settings.paint = mg_ui::settings::PaintSettings { row: true, ..Default::default() };
    }
    h.run_steps(2);
    settle(&mut h);
    // (About 13° north of east.)
    let (from, to) = (glam::Vec3::new(8.3, 30.2, 0.0), glam::Vec3::new(18.1, 32.5, 0.0));
    let (a, b) = (screen(&h, area, from), screen(&h, area, to));
    h.hover_at(a);
    h.step();
    press(&h, a, true, egui::Modifiers::NONE);
    for k in 1..=3 {
        h.hover_at(a + (b - a) * (k as f32 / 6.0));
        h.step();
    }
    let camera = target(&h, area);
    v_key(&mut h, true, egui::Modifiers::NONE);
    for k in 4..=6 {
        h.hover_at(a + (b - a) * (k as f32 / 6.0));
        h.step();
    }
    says(&mut h, &["V: Snapping"], &[]);
    press(&h, b, false, egui::Modifiers::NONE);
    v_key(&mut h, false, egui::Modifiers::NONE);
    settle(&mut h);
    let laid = placeables(&mut h, area);
    assert!(laid.len() >= 2, "a row: {laid:?}");
    for (x, y, bearing) in &laid {
        let steps = bearing.to_degrees() / 15.0;
        assert!((steps - steps.round()).abs() < 1e-2, "faces a step of 15°: {x}, {y}, {bearing}");
    }
    assert_eq!(target(&h, area), camera, "the camera stays");
}
