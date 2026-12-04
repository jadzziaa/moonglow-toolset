//! The area view's Ruler (the owner's request): M or the shelf takes it,
//! a click sets the first point and a second the second, each on the
//! ground under the pointer; the chips say the distance, level distance,
//! height, slope and bearing; the measure stays until Escape (a second
//! Escape puts the Ruler down), the next click (a new first point) or
//! another tool; Ctrl+C copies it; nothing in the area changes.

use crate::common::*;
use glam::Vec3;
use mg_ui::area_view::ruler::Measure;

/// The area with tile 5 (column 1, row 1) raised one step: its floor at
/// 5 m (ttr01's transition height), the others' at 0.
fn raised(m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef) {
    let key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&key).unwrap().unwrap();
    if let Some(mg_gff::Value::List(tiles)) = are.root.get_mut("Tile_List") {
        tiles[5].set("Tile_Height", mg_gff::Value::Int(1));
    }
    m.set_gff(key, &are).unwrap();
}

/// A click at ground point `p`, the pointer brought there first.
fn click(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) {
    let at = screen(h, area, p);
    h.hover_at(at);
    h.run_steps(2);
    for pressed in [true, false] {
        press(h, at, pressed, egui::Modifiers::NONE);
    }
    h.run_steps(2);
}

fn ruler(h: &Harness<'_, Moonglow>, area: ResRef) -> Option<mg_ui::area_view::ruler::Ruler> {
    h.state().area_views[&area].ruler
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 0.05
}

/// M takes the Ruler; two clicks on flat ground measure 5 m to the
/// north-north-east; the second end follows the pointer until it is set;
/// Ctrl+C copies the measure; a third click begins a new one; Escape
/// clears it, a second Escape puts the Ruler down; nothing is changed.
#[test]
fn two_clicks_measure_between_two_points() {
    let Some((mut h, area)) = area_harness("ruler") else { return };
    let (a, b) = (Vec3::new(25.0, 25.0, 0.0), Vec3::new(28.0, 29.0, 0.0));
    h.hover_at(screen(&h, area, a));
    h.run_steps(2);
    h.key_press(egui::Key::M);
    h.run_steps(2);
    assert!(h.state().area_views[&area].ruler_on, "M takes the Ruler");
    assert!(h.state().status_said().iter().any(|s| s == "Ruler"), "{:?}", h.state().status_said());
    click(&mut h, area, a);
    let r = ruler(&h, area).expect("a first point");
    assert!(close(r.from, a) && r.to.is_none(), "{r:?}");
    assert!(h.state().status_said().iter().any(|s| s.contains("Second point")));
    // (The second end follows the pointer: drawn, not set.)
    h.hover_at(screen(&h, area, b));
    h.run_steps(2);
    assert!(ruler(&h, area).unwrap().to.is_none());
    click(&mut h, area, b);
    let r = ruler(&h, area).expect("a measure");
    assert!(close(r.to.expect("a second point"), b), "{r:?}");
    let m = r.measure().unwrap();
    assert!((m.distance - 5.0).abs() < 0.05 && (m.level - 5.0).abs() < 0.05, "{m:?}");
    assert!(m.height.abs() < 0.01 && m.slope.abs() < 0.1, "{m:?}");
    assert!((m.bearing.unwrap() - 36.87).abs() < 0.5, "{m:?}");
    assert!(h.state().status_said().iter().any(|s| s.contains("Copy the measure")));
    if let Some(dir) = shot_dir("ruler") {
        h.render().expect("render").save(dir.join("flat.png")).unwrap();
    }
    let (copied, _) = press_now(&mut h, egui::Modifiers::COMMAND, egui::Key::C);
    let text = r.text().unwrap();
    assert_eq!(copied, std::slice::from_ref(&text));
    assert!(text.contains("Distance 5.00 m") && text.contains("(NE)"), "{text}");
    h.run_steps(1);
    // A third click: a new first point.
    click(&mut h, area, b);
    let r = ruler(&h, area).unwrap();
    assert!(close(r.from, b) && r.to.is_none(), "{r:?}");
    // Escape clears the measure, the Ruler kept; again, it is put down.
    h.hover_at(screen(&h, area, a));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(ruler(&h, area).is_none() && h.state().area_views[&area].ruler_on);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().area_views[&area].ruler_on, "put down");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None, "nothing was changed");
}

/// From flat ground at 0 to the middle of a tile raised to 5 m: the
/// height, the slope and the bearing say so (+5 m, +19.5°, 45° NE).
#[test]
fn a_measure_onto_a_raised_tile_has_its_height_and_slope() {
    let Some((mut h, area)) = area_harness_with("ruler-raised", "ttr01", None, 4, None, &raised)
    else {
        return;
    };
    let (a, b) = (Vec3::new(5.0, 5.0, 0.0), Vec3::new(15.0, 15.0, 5.0));
    h.hover_at(screen(&h, area, b));
    h.run_steps(2);
    let floor = h.state().area_views[&area].pointer.expect("the raised floor");
    assert!((floor.z - 5.0).abs() < 0.05, "raised: {floor}");
    h.key_press(egui::Key::M);
    h.run_steps(2);
    click(&mut h, area, a);
    click(&mut h, area, b);
    let m: Measure = ruler(&h, area).and_then(|r| r.measure()).expect("a measure");
    assert!((m.height - 5.0).abs() < 0.05, "{m:?}");
    assert!((m.level - 200f32.sqrt()).abs() < 0.05 && (m.distance - 15.0).abs() < 0.05, "{m:?}");
    assert!((m.slope - 19.47).abs() < 0.2 && (m.bearing.unwrap() - 45.0).abs() < 0.3, "{m:?}");
    if let Some(dir) = shot_dir("ruler-raised") {
        h.render().expect("render").save(dir.join("raised.png")).unwrap();
    }
    // M again puts it down, with its measure.
    h.key_press(egui::Key::M);
    h.run_steps(2);
    let view = &h.state().area_views[&area];
    assert!(!view.ruler_on && view.ruler.is_none());
}

/// In another builder's area (read-only), the shelf's Ruler is taken (it
/// changes nothing); a click on the chest there sets the point on its
/// top, not on the ground under it; the next, on the ground beside it,
/// measures down from there.
#[test]
fn the_ruler_measures_from_a_placeable_s_top_in_a_read_only_area() {
    let Some((mut h, area)) = read_only_area_harness("ruler-read-only") else { return };
    let chest = Vec3::new(12.0, 20.0, 0.0);
    // (Close, from above and a little south: the chest's top in front.)
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(mg_ui::area_view::Orbit {
        target: chest,
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: 1.2,
        distance: 8.0,
    });
    settle(&mut h);
    h.get_by_label(AREA_TOOLS).get_by_label("Ruler").click();
    h.run_steps(3);
    assert!(h.state().area_views[&area].ruler_on, "the shelf's Ruler, read-only too");
    click(&mut h, area, chest);
    let top = ruler(&h, area).expect("a first point").from;
    assert!(top.z > 0.3, "on the chest's top: {top}");
    click(&mut h, area, Vec3::new(14.0, 20.0, 0.0));
    let m = ruler(&h, area).and_then(|r| r.measure()).expect("a measure");
    assert!((m.height + top.z).abs() < 0.05, "down to the ground: {m:?}, from {top}");
}

/// A prefab (or anything else to place) taken while the Ruler is in hand
/// puts the Ruler down: the click places, it sets no point. Seen from
/// low, the second end follows the pointer before it is set.
#[test]
fn something_to_place_puts_the_ruler_down() {
    let Some((mut h, area)) = area_harness("ruler-displaced") else { return };
    let w = Vec3::new(20.0, 20.0, 0.0);
    h.hover_at(screen(&h, area, w));
    h.run_steps(2);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press(egui::Key::M);
    h.run_steps(2);
    // (Low, from the south-west: the line's rise and the readout.)
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(mg_ui::area_view::Orbit {
        target: Vec3::new(22.0, 22.0, 0.0),
        yaw: -2.2,
        pitch: 0.5,
        distance: 22.0,
    });
    settle(&mut h);
    click(&mut h, area, Vec3::new(18.0, 18.0, 0.0));
    h.hover_at(screen(&h, area, Vec3::new(26.0, 24.0, 0.0)));
    h.run_steps(3);
    assert!(ruler(&h, area).is_some_and(|r| r.to.is_none()), "following the pointer");
    if let Some(dir) = shot_dir("ruler-low") {
        h.render().expect("render").save(dir.join("following.png")).unwrap();
    }
    // As Place Prefab and Paste take the copy in hand.
    h.state_mut().area_views.get_mut(&area).unwrap().pasting = true;
    h.run_steps(2);
    let view = &h.state().area_views[&area];
    assert!(!view.ruler_on && view.ruler.is_none(), "put down for the paste");
    let before = h
        .state_mut()
        .ws
        .as_mut()
        .unwrap()
        .doc(&ResKey::new(area, ResType::GIT))
        .unwrap()
        .root
        .list("WaypointList")
        .unwrap()
        .len();
    click(&mut h, area, Vec3::new(30.0, 30.0, 0.0));
    let after = h
        .state_mut()
        .ws
        .as_mut()
        .unwrap()
        .doc(&ResKey::new(area, ResType::GIT))
        .unwrap()
        .root
        .list("WaypointList")
        .unwrap()
        .len();
    assert_eq!(after, before + 1, "the click pasted");
}

/// A press on the first point, a drag (the line following the pointer,
/// the second point not set), a release on the second: a measure, as two
/// clicks make (the owner's report: a click-drag did nothing). A press
/// and release that hardly moves is a click still.
#[test]
fn a_click_drag_measures_from_the_press_to_the_release() {
    let Some((mut h, area)) = area_harness("ruler-drag") else { return };
    let (a, b) = (Vec3::new(22.0, 22.0, 0.0), Vec3::new(26.0, 25.0, 0.0));
    h.hover_at(screen(&h, area, a));
    h.run_steps(2);
    h.key_press(egui::Key::M);
    h.run_steps(2);
    let said = h.state().status_said();
    assert!(said.iter().any(|s| s == "Drag: Measure"), "{said:?}");
    let (pa, pb) = (screen(&h, area, a), screen(&h, area, b));
    press(&h, pa, true, egui::Modifiers::NONE);
    h.step();
    for k in 1..=8 {
        h.hover_at(pa + (pb - pa) * (k as f32 / 8.0));
        h.step();
    }
    let r = ruler(&h, area).expect("a first point at the press");
    assert!(close(r.from, a) && r.to.is_none(), "following the pointer: {r:?}");
    let said = h.state().status_said();
    assert!(said.iter().any(|s| s == "Release: Second point"), "{said:?}");
    if let Some(dir) = shot_dir("ruler-drag") {
        h.render().expect("render").save(dir.join("dragging.png")).unwrap();
    }
    press(&h, pb, false, egui::Modifiers::NONE);
    h.run_steps(2);
    let r = ruler(&h, area).expect("a measure");
    assert!(close(r.from, a) && r.to.is_some_and(|t| close(t, b)), "{r:?}");
    let m = r.measure().unwrap();
    assert!((m.distance - 5.0).abs() < 0.05, "{m:?}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None, "nothing was changed");
    // A press and release 2 points apart: a click, a new first point.
    let pc = screen(&h, area, Vec3::new(30.0, 30.0, 0.0));
    h.hover_at(pc);
    h.step();
    press(&h, pc, true, egui::Modifiers::NONE);
    h.hover_at(pc + egui::vec2(2.0, 0.0));
    h.step();
    press(&h, pc + egui::vec2(2.0, 0.0), false, egui::Modifiers::NONE);
    h.run_steps(2);
    let r = ruler(&h, area).unwrap();
    assert!(r.to.is_none() && (r.from.x - 30.0).abs() < 0.3, "a click: {r:?}");
}
