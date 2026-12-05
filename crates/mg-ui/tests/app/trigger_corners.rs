//! A trigger's or encounter's corners reshaped in the area view (a
//! builder's request for 5.17.0): a chosen one shows a handle at each
//! corner, which a drag moves over the ground; a double click on an edge
//! adds a corner; Remove Corner (its menu) or Delete over it removes one,
//! three kept. Each change is one undo step, saved in Aurora's order
//! (counterclockwise from the westernmost corner), every corner on the
//! ground, the trigger standing on its first corner (Aurora's way: the
//! points are relative to it, `ZPosition` 0). An edit that would make the
//! outline cross itself is refused, and said why.

use crate::common::*;
use crate::handles::{chips, drag_along};
use crate::snapping::v_key;
use crate::transition_triggers::{draw, on_ground, points, square, triggers, two_areas};
use glam::Vec3;
use mg_area::ObjectKind;
use mg_module::instances::{signed_area, trigger_xy};

/// Points the camera down at `at` from 16 m.
fn look(h: &mut Harness<'_, Moonglow>, area: ResRef, at: Vec3) {
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let o = view.orbit.as_mut().unwrap();
    (o.target, o.yaw, o.pitch, o.distance) = (at, 0.6, 0.95, 16.0);
    h.run_steps(2);
}

/// The module of two areas, tile 1 of the first (10 to 20 m east, 0 to
/// 10 north) a height step up, a generic trigger drawn as a 5 m square
/// from (2, 2) on the low ground (its corners then set exactly, standing
/// at (2, 2): clicks land a little off), selected and looked at, the
/// grid snap on at 1 m: the harness, the area and the trigger's index.
fn chosen_square(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef, usize)> {
    let (mut h, area, _) = two_areas(name, &[1], &[])?;
    let i = draw(&mut h, area, "newgeneric", &square(2.0, 2.0, 5.0));
    exactly(&mut h, area, i, &[(0.0, 0.0), (5.0, 0.0), (5.0, 5.0), (0.0, 5.0)]);
    h.state_mut().settings.snapping.grid_on = true;
    h.state_mut().settings.snapping.grid = 100;
    look(&mut h, area, Vec3::new(7.0, 4.5, 0.0));
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Trigger, i)];
    h.run_steps(3);
    Some((h, area, i))
}

/// Sets trigger `i` of `area` standing at (2, 2), height 0, with
/// `corners` (X and Y against it) exactly, Aurora's lift above 0.
fn exactly(h: &mut Harness<'_, Moonglow>, area: ResRef, i: usize, corners: &[(f32, f32)]) {
    let lift = mg_module::instances::OUTLINE_LIFT;
    let point = |x: f32, y: f32| {
        let mut s = mg_gff::Struct::new(3);
        for (label, v) in [("PointX", x), ("PointY", y), ("PointZ", lift)] {
            s.set(label, mg_gff::Value::Float(v));
        }
        s
    };
    let geometry: Vec<_> = corners.iter().map(|&(x, y)| point(x, y)).collect();
    let path = mg_edit::GffPath::root().item("TriggerList", i);
    let set = |label: &str, value| mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: path.clone(),
        label: label.into(),
        value: Some(value),
    };
    let edits = vec![
        set("XPosition", mg_gff::Value::Float(2.0)),
        set("YPosition", mg_gff::Value::Float(2.0)),
        set("Geometry", mg_gff::Value::List(geometry)),
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Exact", edits)));
    settle(h);
}

/// Where corner `p` (X and Y) is drawn: on the ground there, Aurora's lift
/// above it.
fn on_screen(h: &Harness<'_, Moonglow>, area: ResRef, x: f32, y: f32) -> egui::Pos2 {
    let app = h.state();
    let model = app.area_views[&area].model.as_ref().expect("the area read");
    let ground = mg_area::walk::Ground::new(app.game.as_deref().unwrap(), model);
    let z = ground.height(glam::Vec2::new(x, y), 0.0).expect("ground there");
    screen(h, area, Vec3::new(x, y, z + mg_module::instances::OUTLINE_LIFT))
}

/// The trigger's corners where the game takes them, X and Y, rounded to
/// the centimeter.
fn corners_xy(t: &mg_gff::Struct) -> Vec<(i32, i32)> {
    let cm = |v: f32| (v * 100.0).round() as i32;
    points(t).iter().map(|p| (cm(p.x), cm(p.y))).collect()
}

/// Leads the pointer from `from` to `to` (window points) in six steps
/// with the primary button held, and lets go there.
fn drag(h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2) {
    let path: Vec<egui::Pos2> = (0..=6).map(|k| from.lerp(to, k as f32 / 6.0)).collect();
    drag_along(h, &path, egui::Modifiers::NONE);
    press(h, to, false, egui::Modifiers::NONE);
    h.run_steps(2);
    settle(h);
}

/// Redraw Polygon on trigger `i`: a click at each of `clicks`, a double
/// click on the last; then the trigger chosen again.
fn redraw_by_clicks(h: &mut Harness<'_, Moonglow>, area: ResRef, i: usize, clicks: &[Vec3]) {
    h.state_mut().area_views.get_mut(&area).unwrap().redraw = Some((ObjectKind::Trigger, i));
    let (last, rest) = clicks.split_last().unwrap();
    for p in rest {
        let at = screen(h, area, *p);
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
    }
    let at = screen(h, area, *last);
    h.hover_at(at);
    for _ in 0..2 {
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
    }
    h.run_steps(3);
    settle(h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Trigger, i)];
    h.run_steps(2);
}

/// A right click at `at` (window points).
fn right_click(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    h.hover_at(at);
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
}

/// Asserts trigger `t` saved in Aurora's order (counterclockwise from its
/// westernmost corner), standing on that first corner, `first` (X and
/// Y; its corners relative to it), at height 0, every corner on the
/// ground.
fn saved_as_aurora(
    h: &Harness<'_, Moonglow>,
    area: ResRef,
    t: &mg_gff::Struct,
    first: (f32, f32),
    what: &str,
) {
    let xy = trigger_xy(t.list("Geometry").unwrap());
    assert!(signed_area(&xy) > 0.0, "{what}: counterclockwise {xy:?}");
    let least = xy.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
    assert_eq!(xy[0][0], least, "{what}: from a westernmost corner {xy:?}");
    assert_eq!(xy[0], [0.0, 0.0], "{what}: the first corner where the trigger stands {xy:?}");
    let (x, y) = (t.float("XPosition").unwrap(), t.float("YPosition").unwrap());
    let near = (x - first.0).abs() < 0.01 && (y - first.1).abs() < 0.01;
    assert!(near, "{what}: the trigger on its first corner {first:?}: {x}, {y}");
    assert_eq!(t.float("ZPosition"), Some(0.0), "{what}: at height 0");
    on_ground(h, area, t, what);
}

/// Undoes the last step (named `label`): the trigger as `before`; redoes
/// it: as `after`.
fn undo_redo(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    i: usize,
    label: &str,
    (before, after): (&mg_gff::Struct, &mg_gff::Struct),
) {
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some(label));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(h);
    assert_eq!(&triggers(h, area)[i], before, "{label} undone whole");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(h);
    assert_eq!(&triggers(h, area)[i], after, "{label} redone whole");
}

/// A chosen trigger shows a handle at each corner: the one under the
/// pointer lit, named in its chip ("Move Corner"), the pointer an open
/// hand, the Status Bar saying what a drag, Delete and a right click do
/// there; on an edge, what a double click does. With MG_SHOT set, the
/// pictures (`corners.png` and `edge.png` in
/// `target/test-output/trigger-corners/`).
#[test]
fn a_chosen_trigger_s_corners_are_handles() {
    let Some((mut h, area, _)) = chosen_square("tc-handles") else { return };
    h.hover_at(on_screen(&h, area, 7.0, 7.0));
    h.run_steps(3);
    let named: Vec<String> = chips(&h).into_iter().map(|c| c.0).collect();
    assert!(named.iter().any(|c| c == "Move Corner"), "its name chip: {named:?}");
    assert_eq!(h.output().platform_output.cursor_icon, egui::CursorIcon::Grab);
    let said = h.state().status_said();
    for s in ["Drag: Move corner", "Delete or Right Click: Remove corner"] {
        assert!(said.iter().any(|w| w == s), "the Status Bar says {s}: {said:?}");
    }
    // (One folder for both: `shot_dir` empties it.)
    let dir = shot_dir("trigger-corners");
    if let Some(dir) = &dir {
        h.render().expect("render").save(dir.join("corners.png")).unwrap();
    }
    // On the middle of an edge: a double click adds a corner there.
    h.hover_at(on_screen(&h, area, 4.5, 7.0));
    h.run_steps(3);
    let said = h.state().status_said();
    assert!(said.iter().any(|w| w == "Double Click: Add corner"), "on an edge: {said:?}");
    assert!(!said.iter().any(|w| w.contains("Move corner")), "not a corner: {said:?}");
    if let Some(dir) = &dir {
        h.render().expect("render").save(dir.join("edge.png")).unwrap();
    }
}

/// A corner dragged lands on the grid (1 m) and on the ground under it,
/// a height step up on tile 1; saved in Aurora's order with the trigger
/// on its first corner; one undo step. With V held the drag takes no
/// snap; a corner led west of the first becomes the first, and the
/// trigger follows it.
#[test]
fn a_corner_dragged_moves_on_the_ground() {
    let Some((mut h, area, i)) = chosen_square("tc-drag") else { return };
    let before = triggers(&mut h, area)[i].clone();
    let from = on_screen(&h, area, 7.0, 2.0);
    let to = on_screen(&h, area, 12.8, 3.2);
    drag(&mut h, from, to);
    let t = triggers(&mut h, area)[i].clone();
    assert_eq!(corners_xy(&t), [(200, 200), (1300, 300), (700, 700), (200, 700)], "snapped");
    saved_as_aurora(&h, area, &t, (2.0, 2.0), "dragged onto the step");
    let raised = points(&t)[1].z;
    assert!(raised > 1.0, "on the raised tile's ground: {raised}");
    undo_redo(&mut h, area, i, "Move Corner", (&before, &t));
    // V held: where the pointer is, off the grid; the north-west corner
    // led west of the first, which comes first now, the trigger with it.
    let from = on_screen(&h, area, 2.0, 7.0);
    let path: Vec<egui::Pos2> =
        (0..=6).map(|k| from.lerp(on_screen(&h, area, 1.37, 8.61), k as f32 / 6.0)).collect();
    drag_along(&mut h, &path[..3], egui::Modifiers::NONE);
    v_key(&mut h, true, egui::Modifiers::NONE);
    for p in &path[3..] {
        h.hover_at(*p);
        h.run_steps(1);
    }
    h.run_steps(2);
    let said = h.state().status_said();
    assert!(said.iter().any(|w| w.contains("Free")), "V held frees it: {said:?}");
    press(&h, path[6], false, egui::Modifiers::NONE);
    v_key(&mut h, false, egui::Modifiers::NONE);
    h.run_steps(2);
    settle(&mut h);
    let t = triggers(&mut h, area)[i].clone();
    let (x, y) = points(&t).first().map(|p| (p.x, p.y)).unwrap();
    assert!((x - 1.37).abs() < 0.1 && (y - 8.61).abs() < 0.1, "free, and first: {x}, {y}");
    assert!((x - x.round()).abs() > 0.05, "off the grid: {x}");
    assert_eq!(corners_xy(&t)[1..], [(200, 200), (1300, 300), (700, 700)], "the rest after it");
    let at = (t.float("XPosition").unwrap(), t.float("YPosition").unwrap());
    assert!((at.0 - 1.37).abs() < 0.1 && (at.1 - 8.61).abs() < 0.1, "the trigger follows: {at:?}");
    saved_as_aurora(&h, area, &t, (x, y), "dragged freely");
}

/// A double click on an edge puts a corner there, saved in Aurora's order;
/// one undo step. The object's Properties do not open.
#[test]
fn a_double_click_on_an_edge_adds_a_corner() {
    let Some((mut h, area, i)) = chosen_square("tc-add") else { return };
    let before = triggers(&mut h, area)[i].clone();
    let shown = h.state().right_dock_shows();
    assert_ne!(shown, Some(mg_ui::Panel::Properties), "Properties not in front before");
    let at = on_screen(&h, area, 4.5, 2.0);
    h.hover_at(at);
    h.run_steps(2);
    for _ in 0..2 {
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
    }
    h.run_steps(3);
    settle(&mut h);
    let t = triggers(&mut h, area)[i].clone();
    let xy = corners_xy(&t);
    assert_eq!(xy.len(), 5, "a corner more: {xy:?}");
    assert_eq!(xy[0], (200, 200));
    assert_eq!(xy[2], (700, 200), "after the new one, the south edge's end: {xy:?}");
    assert!((xy[1].0 - 450).abs() <= 10 && xy[1].1 == 200, "on the south edge: {xy:?}");
    saved_as_aurora(&h, area, &t, (2.0, 2.0), "a corner added");
    let selection = &h.state().area_views[&area].selection;
    assert_eq!(selection, &[(ObjectKind::Trigger, i)], "still selected");
    assert_eq!(h.state().right_dock_shows(), shown, "the Properties panel not brought up");
    undo_redo(&mut h, area, i, "Add Corner", (&before, &t));
}

/// Remove Corner from a corner's menu, and Delete with the pointer on a
/// corner, remove it (the trigger stays in the list); at three corners the menu's item
/// is off and Delete removes nothing, the Status Bar saying why. Each one
/// undo step.
#[test]
fn a_corner_removed_by_its_menu_or_delete_three_kept() {
    let Some((mut h, area, i)) = chosen_square("tc-remove") else { return };
    // A fifth corner first, on the north edge.
    let mut c = square(2.0, 2.0, 5.0);
    c.insert(3, Vec3::new(4.5, 8.0, 0.0));
    redraw_by_clicks(&mut h, area, i, &c);
    let five = triggers(&mut h, area)[i].clone();
    assert_eq!(corners_xy(&five).len(), 5, "{:?}", corners_xy(&five));
    // By its menu.
    let corner = on_screen(&h, area, 4.5, 8.0);
    right_click(&mut h, corner);
    h.get_by_label("Remove Corner").click();
    h.run_steps(2);
    settle(&mut h);
    let four = triggers(&mut h, area)[i].clone();
    assert_eq!(corners_xy(&four), [(200, 200), (700, 200), (700, 700), (200, 700)], "removed");
    saved_as_aurora(&h, area, &four, (2.0, 2.0), "removed by the menu");
    undo_redo(&mut h, area, i, "Remove Corner", (&five, &four));
    // By Delete, the pointer on it.
    let n = triggers(&mut h, area).len();
    h.hover_at(on_screen(&h, area, 7.0, 7.0));
    h.run_steps(2);
    h.key_press(egui::Key::Delete);
    h.run_steps(2);
    settle(&mut h);
    let three = triggers(&mut h, area)[i].clone();
    assert_eq!(triggers(&mut h, area).len(), n, "the trigger stays");
    assert_eq!(corners_xy(&three), [(200, 200), (700, 200), (200, 700)], "deleted");
    saved_as_aurora(&h, area, &three, (2.0, 2.0), "removed by Delete");
    undo_redo(&mut h, area, i, "Remove Corner", (&four, &three));
    // Three: Delete removes nothing, and says why.
    h.hover_at(on_screen(&h, area, 7.0, 2.0));
    h.run_steps(2);
    let said = h.state().status_said();
    assert!(said.iter().any(|w| w.contains("at least three corners")), "{said:?}");
    h.key_press(egui::Key::Delete);
    h.run_steps(2);
    settle(&mut h);
    assert_eq!(triggers(&mut h, area).len(), n, "the trigger stays");
    assert_eq!(triggers(&mut h, area)[i], three, "no corner removed");
    let said = h.state().status_said();
    let why = "Corner not removed: a trigger keeps at least three corners";
    assert!(said.iter().any(|w| w == why), "said why: {said:?}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Remove Corner"), "no step");
    // And its menu's item is off.
    let corner = on_screen(&h, area, 7.0, 2.0);
    right_click(&mut h, corner);
    let item = h.get_by_label("Remove Corner");
    assert!(item.accesskit_node().is_disabled(), "off at three corners");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
}

/// A corner dragged across the far edge, where the outline would cross
/// itself: said beside it while it is led, and the drop refused (put
/// back, no step), the Status Bar saying why.
#[test]
fn a_corner_dragged_across_an_edge_is_refused() {
    let Some((mut h, area, i)) = chosen_square("tc-cross") else { return };
    let before = triggers(&mut h, area)[i].clone();
    let from = on_screen(&h, area, 7.0, 7.0);
    let to = on_screen(&h, area, 5.0, 0.5);
    let path: Vec<egui::Pos2> = (0..=6).map(|k| from.lerp(to, k as f32 / 6.0)).collect();
    drag_along(&mut h, &path, egui::Modifiers::NONE);
    let named: Vec<String> = chips(&h).into_iter().map(|c| c.0).collect();
    assert!(named.iter().any(|c| c == "Crosses itself"), "said while led: {named:?}");
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(2);
    settle(&mut h);
    assert_eq!(triggers(&mut h, area)[i], before, "put back");
    assert_ne!(h.state().ws.as_ref().unwrap().can_undo(), Some("Move Corner"), "no step");
    let said = h.state().status_said();
    let why = "Corner not moved: the outline would cross itself";
    assert!(said.iter().any(|w| w == why), "said why: {said:?}");
}

/// Delete over a corner whose removal would make the outline cross
/// itself (a notch toward it): refused, the outline unchanged, no step,
/// the Status Bar saying why.
#[test]
fn a_corner_removal_that_would_cross_is_refused() {
    let Some((mut h, area, i)) = chosen_square("tc-remove-cross") else { return };
    // (2, 2) (7, 2) (7, 7) (4.5, 3) (2, 7): without (2, 2), the edge from
    // (2, 7) to (7, 2) crosses the one from (7, 7) to (4.5, 3).
    exactly(&mut h, area, i, &[(0.0, 0.0), (5.0, 0.0), (5.0, 5.0), (2.5, 1.0), (0.0, 5.0)]);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Trigger, i)];
    h.run_steps(3);
    let before = triggers(&mut h, area)[i].clone();
    h.hover_at(on_screen(&h, area, 2.0, 2.0));
    h.run_steps(2);
    h.key_press(egui::Key::Delete);
    h.run_steps(2);
    settle(&mut h);
    assert_eq!(triggers(&mut h, area)[i], before, "the outline unchanged");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Exact"), "no step");
    let said = h.state().status_said();
    let why = "Corner not removed: the outline would cross itself";
    assert!(said.iter().any(|w| w == why), "said why: {said:?}");
}

/// Redraw Polygon puts the trigger on its first click, as Aurora's does
/// (captures 36 and `encounter-redraw`), though that is not the
/// westernmost corner: the corners saved relative to it, in Aurora's
/// order, from the westernmost.
#[test]
fn a_redrawn_trigger_stands_on_its_first_click() {
    let Some((mut h, area, i)) = chosen_square("tc-redraw") else { return };
    let clicks =
        [(7.0, 7.0), (2.0, 7.0), (2.0, 2.0), (7.0, 2.0)].map(|(x, y)| Vec3::new(x, y, 0.0));
    redraw_by_clicks(&mut h, area, i, &clicks);
    let t = triggers(&mut h, area)[i].clone();
    let at = (t.float("XPosition").unwrap(), t.float("YPosition").unwrap());
    assert!((at.0 - 7.0).abs() < 0.1 && (at.1 - 7.0).abs() < 0.1, "on the first click: {at:?}");
    assert_eq!(t.float("ZPosition"), Some(0.0), "at height 0");
    let xy = trigger_xy(t.list("Geometry").unwrap());
    assert!(xy.iter().any(|p| p[0] == 0.0 && p[1] == 0.0), "the first click among them {xy:?}");
    assert!(signed_area(&xy) > 0.0, "counterclockwise {xy:?}");
    // (Clicks land a little off the grid, so one of the two at X 2 is
    // west of the other: no tie.)
    let least = xy.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
    assert_eq!(xy[0][0], least, "from the westernmost corner {xy:?}");
    on_ground(&h, area, &t, "redrawn");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Redraw Polygon"));
}

/// An outline as Aurora saves one with two westernmost corners (from the
/// earlier clicked, here the north one: `encounter-redraw`'s TRG_TWO)
/// keeps that first corner through a corner moved elsewhere, and the
/// trigger moves onto it.
#[test]
fn a_corner_moved_keeps_aurora_s_first_of_two_westernmost() {
    let Some((mut h, area, i)) = chosen_square("tc-tied") else { return };
    exactly(&mut h, area, i, &[(0.0, 5.0), (0.0, 0.0), (5.0, 0.0), (5.0, 5.0)]);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Trigger, i)];
    h.run_steps(3);
    let from = on_screen(&h, area, 7.0, 7.0);
    let to = on_screen(&h, area, 6.2, 8.1);
    drag(&mut h, from, to);
    let t = triggers(&mut h, area)[i].clone();
    assert_eq!(corners_xy(&t), [(200, 700), (200, 200), (700, 200), (600, 800)], "{t:?}");
    saved_as_aurora(&h, area, &t, (2.0, 7.0), "the north-west corner first");
}

/// An encounter's corners are handles too, saved as Aurora saves a
/// redrawn encounter (captures `encounter-redraw`): one dragged lands on
/// the grid, the encounter is put down at height 0 (from 0.5 here) on its
/// first corner, the points relative to it, in Aurora's order
/// (counterclockwise from the westernmost) and Aurora's lift above the
/// ground; one undo step.
#[test]
fn an_encounter_s_corner_dragged() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area, _)) = two_areas("tc-encounter", &[], &[]) else { return };
    crate::transition_triggers::show_area(&mut h, area);
    let git = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("nw_giantevil", ResType::UTE).unwrap();
        let blueprint = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let outline =
            [[-2.0, -2.0, -0.475], [2.0, -2.0, -0.475], [2.0, 2.0, -0.475], [-2.0, 2.0, -0.475]];
        let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
        let mut enc = instance(&placing, ResType::UTE, &blueprint, at, &outline).unwrap();
        enc.set("ZPosition", mg_gff::Value::Float(0.5));
        let edit = mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Encounter List".into(),
            index: 0,
            item: enc,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    settle(&mut h);
    h.state_mut().settings.snapping.grid_on = true;
    h.state_mut().settings.snapping.grid = 100;
    look(&mut h, area, Vec3::new(5.0, 5.0, 0.0));
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Encounter, 0)];
    h.run_steps(3);
    let encounter = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("Encounter List").unwrap()[0].clone()
    };
    let before = encounter(&mut h);
    let from = on_screen(&h, area, 7.0, 7.0);
    let to = on_screen(&h, area, 8.2, 7.9);
    drag(&mut h, from, to);
    let e = encounter(&mut h);
    let f = |s: &mg_gff::Struct, l: &str| s.float(l).unwrap();
    let xyz: Vec<[f32; 3]> =
        e.list("Geometry").unwrap().iter().map(|p| [f(p, "X"), f(p, "Y"), f(p, "Z")]).collect();
    // From (3, 3), counterclockwise: (7, 3), the moved (8, 8), (3, 7).
    let want = [[0.0, 0.0], [4.0, 0.0], [5.0, 5.0], [0.0, 4.0]];
    assert_eq!(xyz.len(), 4, "{xyz:?}");
    let lift = mg_module::instances::OUTLINE_LIFT;
    for (got, want) in xyz.iter().zip(want) {
        let (x, y) = (3.0 + want[0], 3.0 + want[1]);
        let ground = {
            let app = h.state();
            let model = app.area_views[&area].model.as_ref().unwrap();
            let g = mg_area::walk::Ground::new(app.game.as_deref().unwrap(), model);
            g.height(glam::Vec2::new(x, y), 0.0).unwrap()
        };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let ok = near(got[0], want[0]) && near(got[1], want[1]) && near(got[2], ground + lift);
        assert!(ok, "{got:?} against {want:?}, ground {ground}: {xyz:?}");
    }
    assert_eq!((f(&e, "XPosition"), f(&e, "YPosition"), f(&e, "ZPosition")), (3.0, 3.0, 0.0));
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.can_undo(), Some("Move Corner"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(encounter(&mut h), before, "undone whole");
}

/// A waypoint standing on the selected trigger's edge is clicked as
/// itself (the edge takes no press where another object is picked): a
/// click selects it, a double click shows its Properties, and no corner
/// is added.
#[test]
fn an_object_on_an_edge_is_clicked_as_itself() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area, i)) = chosen_square("tc-on-edge") else { return };
    let git = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("nw_waypoint001", ResType::UTW).unwrap();
        let blueprint = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [4.5, 2.0, 0.0], rotation: 0.0 };
        let waypoint = instance(&placing, ResType::UTW, &blueprint, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "WaypointList".into(),
            index: 0,
            item: waypoint,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    settle(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Trigger, i)];
    h.run_steps(3);
    let before = triggers(&mut h, area)[i].clone();
    let at = screen(&h, area, Vec3::new(4.5, 2.0, 0.6));
    h.hover_at(at);
    h.run_steps(2);
    let said = h.state().status_said();
    assert!(!said.iter().any(|w| w.contains("Add corner")), "the edge not offered: {said:?}");
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    let selection = h.state().area_views[&area].selection.clone();
    assert_eq!(selection, [(ObjectKind::Waypoint, 0)], "the click selects the waypoint");
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Trigger, i)];
    h.run_steps(3);
    for _ in 0..2 {
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
    }
    h.run_steps(3);
    settle(&mut h);
    assert_eq!(triggers(&mut h, area)[i], before, "no corner added");
    assert_eq!(h.state().right_dock_shows(), Some(mg_ui::Panel::Properties), "its Properties");
    let selection = &h.state().area_views[&area].selection;
    assert!(selection.contains(&(ObjectKind::Waypoint, 0)), "the waypoint selected: {selection:?}");
}
