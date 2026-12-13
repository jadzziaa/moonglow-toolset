//! Ordinary placeable drags at the east edge of a four-tile area.

use crate::common::*;
use crate::stick_to_ground::{objects, placed};
use glam::Vec3;
use mg_area::ObjectKind;

const CHEST: Vec3 = Vec3::new(37.0, 20.0, 0.75);
const EAST: Vec3 = Vec3::new(43.0, 20.0, 0.0);
const FIRST: (ObjectKind, usize) = (ObjectKind::Placeable, 0);

fn edge(
    name: &str,
    chests: &'static [Vec3],
    waypoints: &'static [Vec3],
) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let prepare = objects(&[], chests, waypoints);
    let (mut h, area) = area_harness_with(name, "ttr01", None, 4, None, &prepare)?;
    h.state_mut().settings.no_turn_ring = true;
    h.state_mut().settings.snapping.set_grid(Some(100));
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.orbit = Some(mg_ui::area_view::Orbit {
        target: Vec3::new(40.0, 20.0, 0.0),
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: 1.0,
        distance: 14.0,
    });
    view.selection = vec![FIRST];
    settle(&mut h);
    Some((h, area))
}

fn lead(h: &mut Harness<'_, Moonglow>, area: ResRef, chest: Vec3, to: Vec3) -> egui::Pos2 {
    let from = screen(h, area, chest + Vec3::Z * 0.35);
    let to = screen(h, area, to);
    let rect = h.state().area_views[&area].rect;
    assert!(rect.contains(from) && rect.contains(to));
    h.hover_at(from);
    settle(h);
    press(h, from, true, egui::Modifiers::NONE);
    for step in 1..=8 {
        h.hover_at(from.lerp(to, step as f32 / 8.0));
        h.step();
    }
    to
}

fn release(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    press(h, at, false, egui::Modifiers::NONE);
    settle(h);
}

#[test]
fn a_drag_still_stops_at_the_edge_by_default() {
    let Some((mut h, area)) = edge("drag-edge", &[CHEST], &[]) else { return };
    let at = lead(&mut h, area, CHEST, EAST);
    release(&mut h, at);
    if let Some(dir) = shot_dir("ui-drag-edge") {
        h.render().unwrap().save(dir.join("edge.png")).unwrap();
    }
    let p = placed(&mut h, area, "Placeable List")[0].0;
    assert_eq!(p.x, 40.0, "{p}");
}

#[test]
fn a_placeable_can_cross_the_edge_and_come_back() {
    let Some((mut h, area)) = edge("drag-outside", &[CHEST], &[]) else { return };
    h.state_mut().settings.drag_outside_area = true;
    let shots = shot_dir("ui-drag-outside");
    let at = lead(&mut h, area, CHEST, EAST);
    let preview = h.state().area_views[&area].dragged()[0].1;
    if let Some(dir) = &shots {
        settle(&mut h);
        h.render().unwrap().save(dir.join("preview.png")).unwrap();
    }
    release(&mut h, at);
    if let Some(dir) = &shots {
        h.render().unwrap().save(dir.join("after.png")).unwrap();
    }
    let out = placed(&mut h, area, "Placeable List")[0].0;
    assert_eq!(out, preview);
    assert_eq!((out.x, out.z), (43.0, CHEST.z), "{out}");
    h.state_mut().settings.stick_to_ground = true;
    let at = lead(&mut h, area, out, CHEST.with_z(0.0));
    release(&mut h, at);
    let back = placed(&mut h, area, "Placeable List")[0].0;
    assert_eq!(back.x, CHEST.x, "{back}");
    assert!(back.z.abs() < 0.01, "back on the floor: {back}");
}

#[test]
fn stick_to_ground_keeps_both_heights_off_the_tiles_and_the_group_undoes_together() {
    const NEXT: Vec3 = Vec3::new(35.25, 21.5, 1.25);
    let Some((mut h, area)) = edge("drag-group", &[CHEST, NEXT], &[]) else { return };
    h.state_mut().settings.drag_outside_area = true;
    h.state_mut().settings.stick_to_ground = true;
    h.state_mut().area_views.get_mut(&area).unwrap().selection.push((ObjectKind::Placeable, 1));
    let before = h.state().ws.as_ref().unwrap().undo_depth();
    // At x = 41 only the first chest is off the tiles. The other
    // follows its floor until its own center crosses the edge.
    lead(&mut h, area, CHEST, EAST.with_x(41.0));
    let preview = h.state().area_views[&area].dragged();
    assert_eq!((preview[0].1.x, preview[0].1.z), (41.0, CHEST.z));
    assert!(preview[1].1.x < 40.0 && preview[1].1.z.abs() < 0.01, "{preview:?}");
    let at = screen(&h, area, EAST);
    h.hover_at(at);
    h.step();
    if let Some(dir) = shot_dir("ui-drag-group") {
        settle(&mut h);
        h.render().unwrap().save(dir.join("group.png")).unwrap();
    }
    release(&mut h, at);
    let group = placed(&mut h, area, "Placeable List");
    let (a, b) = (group[0].0, group[1].0);
    assert_eq!(a.x, 43.0, "first snapped: {a}");
    assert_eq!(a.z, CHEST.z);
    assert_eq!(b - a, NEXT - CHEST);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), before + 1);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    let group = placed(&mut h, area, "Placeable List");
    assert_eq!((group[0].0, group[1].0), (CHEST, NEXT));
}

#[test]
fn a_mixed_selection_keeps_the_edge() {
    const WAY: Vec3 = Vec3::new(35.0, 22.0, 0.0);
    let Some((mut h, area)) = edge("drag-mixed", &[CHEST], &[WAY]) else { return };
    h.state_mut().settings.drag_outside_area = true;
    h.state_mut().area_views.get_mut(&area).unwrap().selection.push((ObjectKind::Waypoint, 0));
    let at = lead(&mut h, area, CHEST, EAST);
    release(&mut h, at);
    let chest = placed(&mut h, area, "Placeable List")[0].0;
    let way = placed(&mut h, area, "WaypointList")[0].0;
    assert_eq!(chest.x, 40.0);
    assert_eq!((way - chest).truncate(), (WAY - CHEST).truncate());
}

#[test]
fn escape_cancels_a_free_drag_outside() {
    let Some((mut h, area)) = edge("drag-escape", &[CHEST], &[]) else { return };
    h.state_mut().settings.drag_outside_area = true;
    h.state_mut().settings.snapping.set_grid(None);
    let depth = h.state().ws.as_ref().unwrap().undo_depth();
    let at = lead(&mut h, area, CHEST, EAST.with_x(43.25));
    let preview = h.state().area_views[&area].dragged()[0].1;
    assert!(preview.x > 43.0 && preview.x < 44.0, "unsnapped: {preview}");
    h.key_press(egui::Key::Escape);
    h.step();
    release(&mut h, at);
    assert_eq!(placed(&mut h, area, "Placeable List")[0].0, CHEST);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), depth);
}

#[test]
fn a_ray_to_the_horizon_never_carries_the_selection_kilometers_away() {
    const LOW: Vec3 = Vec3::new(37.0, 20.0, 0.0);
    let Some((mut h, area)) = edge("drag-horizon", &[LOW], &[]) else { return };
    let orbit = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
    orbit.pitch = 0.26;
    orbit.distance = 20.0;
    settle(&mut h);
    for outside in [false, true] {
        h.state_mut().settings.drag_outside_area = outside;
        lead(&mut h, area, LOW, EAST);
        let east = h.state().area_views[&area].dragged()[0].1;
        assert_eq!(east.x, if outside { 43.0 } else { 40.0 }, "{east}");
        if outside {
            // A 40 m area plus the five-tile border reaches y = 90.
            h.hover_at(screen(&h, area, Vec3::new(37.0, 89.0, 0.0)));
            h.step();
            let near = h.state().area_views[&area].dragged()[0].1;
            assert!(near.y > 85.0, "the full border is usable: {near}");
            h.hover_at(screen(&h, area, Vec3::new(37.0, 91.0, 0.0)));
            h.step();
            assert_eq!(h.state().area_views[&area].dragged()[0].1, near);
            h.hover_at(screen(&h, area, EAST));
            h.step();
            assert_eq!(h.state().area_views[&area].dragged()[0].1, east, "tracking resumes");
        }
        let far = screen(&h, area, Vec3::new(37.0, 4000.0, 0.0));
        h.hover_at(far);
        h.step();
        let view = &h.state().area_views[&area];
        assert!(view.pointer.unwrap().y > 3000.0, "ray near the horizon: {:?}", view.pointer);
        let preview = view.dragged()[0].1;
        if outside {
            assert_eq!(preview, east, "keep the last safe position");
        } else {
            assert!((35.0..=40.0).contains(&preview.y), "led to the north edge: {preview}");
        }
        release(&mut h, far);
        assert_eq!(placed(&mut h, area, "Placeable List")[0].0, preview);
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
    }
}

#[test]
fn the_area_option_takes_effect_on_ok() {
    const LABEL: &str = "Allow dragging outside area";
    let mut h = harness(app_with(Vec::new()), 1100.0, 700.0);
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    settle(&mut h);
    h.state_mut().options.as_mut().unwrap().page = mg_ui::OptionsPage::Area;
    settle(&mut h);
    h.get_by_label(LABEL).scroll_to_me();
    settle(&mut h);
    h.get_by_label(LABEL).click();
    settle(&mut h);
    assert!(!h.state().settings.drag_outside_area);
    if let Some(dir) = shot_dir("ui-drag-options") {
        mg_testkit::gpu::hold();
        h.render().unwrap().save(dir.join("options.png")).unwrap();
    }
    h.get_by_label("OK").click();
    settle(&mut h);
    assert!(h.state().settings.drag_outside_area);
}
