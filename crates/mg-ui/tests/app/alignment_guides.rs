//! The area view's alignment guides (the header's Overlays › Alignment
//! guides; the owner's request of 3 December 2026): while a placeable is
//! dragged, a line where its box lines up with a nearby placeable's, in
//! the boxes' own frame; a level mark while it is raised; none with the
//! switch off. A hint only: the drop lands where the pointer led it.

use crate::common::*;
use glam::{Vec2, Vec3};
use mg_area::ObjectKind;
use mg_ui::area_view::guides::{Guide, GuideKind};

/// Where the still chest stands (ttr01, 4 by 4 tiles).
const STILL: Vec3 = Vec3::new(18.0, 18.0, 0.0);

/// Along the chests' own X at `degrees`, and across it.
fn frame(degrees: f32) -> (Vec3, Vec3) {
    let along = Vec2::from_angle(degrees.to_radians());
    (along.extend(0.0), along.perp().extend(0.0))
}

/// Where the moved chest starts: 3 m along the still one's X and 1 m
/// across, off its line.
fn start(degrees: f32) -> Vec3 {
    let (along, across) = frame(degrees);
    STILL + along * 3.0 + across
}

/// Two chests, the still one facing `facings.0` and the other, selected,
/// facing `facings.1` at [`start`] of the first's frame; seen from above.
fn guides_harness(name: &str, facings: (f32, f32)) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let prepare = move |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let chest = mg_gff::Gff::read(
            &game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap(),
        )
        .unwrap()
        .root;
        let at = |p: Vec3, degrees: f32| Placement {
            position: p.to_array(),
            rotation: degrees.to_radians(),
        };
        let placed = vec![
            instance(&placing, ResType::UTP, &chest, at(STILL, facings.0), &[]).unwrap(),
            instance(&placing, ResType::UTP, &chest, at(start(facings.0), facings.1), &[]).unwrap(),
        ];
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(placed));
        m.set_gff(git_key, &git).unwrap();
    };
    let (mut h, area) = area_harness_with(name, "ttr01", None, 4, None, &prepare)?;
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        let o = view.orbit.as_mut().unwrap();
        o.target = STILL + Vec3::new(1.5, 0.5, 0.0);
        o.distance = 14.0;
        o.pitch = 1.2;
        view.selection = vec![(ObjectKind::Placeable, 1)];
    }
    // (The pictures in the light theme with `MG_LIGHT` set, as the
    // screens' are.)
    h.state_mut().settings.light_theme = std::env::var_os("MG_LIGHT").is_some();
    settle(&mut h);
    Some((h, area))
}

/// The moved chest's place in the view's model.
fn moved_place(h: &Harness<'_, Moonglow>, area: ResRef) -> usize {
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    model.objects.iter().position(|o| o.kind == ObjectKind::Placeable && o.index == 1).unwrap()
}

/// Where the moved chest stands, as the view's model has it.
fn moved_at(h: &Harness<'_, Moonglow>, area: ResRef) -> Vec3 {
    let i = moved_place(h, area);
    h.state().area_views[&area].model.as_ref().unwrap().objects[i].position
}

/// The moved chest pressed (by its move grip, or anywhere with `alt`,
/// which raises it) and led `by` meters, held: the guides shown then.
/// Let go with [`let_go`].
fn hold_drag(h: &mut Harness<'_, Moonglow>, area: ResRef, by: Vec3, alt: bool) -> Vec<Guide> {
    let i = moved_place(h, area);
    let at = moved_at(h, area);
    let grip = h.state().area_views[&area].move_grip(i).expect("a grip on the chest");
    let to = screen(h, area, at + by) - (screen(h, area, at) - grip);
    let modifiers = if alt { egui::Modifiers::ALT } else { egui::Modifiers::NONE };
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.hover_at(grip);
    h.run_steps(2);
    let button = egui::PointerButton::Primary;
    h.event(egui::Event::PointerButton { pos: grip, button, pressed: true, modifiers });
    h.run_steps(1);
    for step in 1..=8 {
        h.hover_at(grip + (to - grip) * (step as f32 / 8.0));
        h.run_steps(1);
    }
    h.run_steps(2);
    h.state().area_views[&area].guides().to_vec()
}

/// Lets the drag go where the pointer is.
fn let_go(h: &mut Harness<'_, Moonglow>) {
    let pos = h.ctx.input(|i| i.pointer.latest_pos()).unwrap();
    let button = egui::PointerButton::Primary;
    let modifiers = egui::Modifiers::NONE;
    h.event(egui::Event::PointerButton { pos, button, pressed: false, modifiers });
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.run_steps(3);
}

/// The edge guides with the still chest along the frame's axis 1 (the
/// chests side by side along their X: their far and near edges).
fn across(guides: &[Guide]) -> usize {
    let still = (ObjectKind::Placeable, 0);
    let edge = |g: &&Guide| matches!(g.kind, GuideKind::Edge { axis: 1, .. });
    guides.iter().filter(|g| g.with == still).filter(edge).count()
}

/// The area view's own picture, written to
/// `target/test-output/alignment-guides/` with `MG_SHOT` set (in the
/// light theme with `MG_LIGHT` too: `MOONGLOW_TEST_OUTPUT` set to another
/// folder, an absolute path, keeps both).
fn picture(h: &mut Harness<'_, Moonglow>, area: ResRef, name: &str) {
    if std::env::var_os("MG_SHOT").is_none() {
        return;
    }
    let rect = h.state().area_views[&area].rect;
    let Ok(img) = h.render() else { return };
    let ppp = h.ctx.pixels_per_point();
    let out = mg_testkit::output_dir("alignment-guides");
    crop_rect(&img, rect, ppp, 0.0).save(out.join(name)).unwrap();
}

/// Both turned 7° (along a wall off the world's axes): dragged 1 m
/// across, onto the still one's line, the guides show along their edges
/// while it is held, and none once it is let go.
#[test]
fn a_drag_onto_the_line_shows_guides_in_the_objects_own_frame() {
    let Some((mut h, area)) = guides_harness("guides-turned", (7.0, 7.0)) else { return };
    assert!(h.state().area_views[&area].guides().is_empty(), "none at rest");
    let (_, across_axis) = frame(7.0);
    let guides = hold_drag(&mut h, area, -across_axis, false);
    assert_eq!(across(&guides), 2, "both edges line up: {guides:?}");
    // (The line along the wall, at 7°.)
    let (a, b) = guides[0].line;
    let bearing = (b - a).truncate();
    assert!((bearing.y.atan2(bearing.x) - 7f32.to_radians()).abs() < 1e-3, "{a:?} {b:?}");
    picture(&mut h, area, "turned_pair.png");
    // (And at night, over a dark area.)
    if std::env::var_os("MG_SHOT").is_some() {
        h.state_mut().area_views.get_mut(&area).unwrap().night = true;
        h.run_steps(3);
        picture(&mut h, area, "turned_pair_night.png");
    }
    let_go(&mut h);
    assert!(h.state().area_views[&area].guides().is_empty(), "none once let go");
}

/// Led 0.3 m short of the line (past the tolerance, a decimeter at
/// most): no guide.
#[test]
fn off_the_line_by_more_than_the_tolerance_shows_none() {
    let Some((mut h, area)) = guides_harness("guides-off", (7.0, 7.0)) else { return };
    let (_, across_axis) = frame(7.0);
    let guides = hold_drag(&mut h, area, -across_axis * 0.7, false);
    assert!(guides.is_empty(), "{guides:?}");
    let_go(&mut h);
}

/// Facing 30° against 7°: their edges are not parallel, no guide.
#[test]
fn a_different_facing_shows_none() {
    let Some((mut h, area)) = guides_harness("guides-facing", (7.0, 30.0)) else { return };
    let (_, across_axis) = frame(7.0);
    let guides = hold_drag(&mut h, area, -across_axis, false);
    assert!(guides.is_empty(), "{guides:?}");
    let_go(&mut h);
}

/// Raised with Alt (a drag sideways leaves its height): standing level
/// with the still chest, a level mark with it; edges are not asked for
/// then (they don't line up 1 m apart anyway).
#[test]
fn raising_it_shows_where_it_stands_level() {
    let Some((mut h, area)) = guides_harness("guides-level", (0.0, 45.0)) else { return };
    let guides = hold_drag(&mut h, area, Vec3::new(0.5, 0.0, 0.0), true);
    let level: Vec<_> = guides.iter().filter(|g| g.kind == GuideKind::Level).collect();
    assert_eq!(level.len(), 1, "{guides:?}");
    assert_eq!(level[0].with, (ObjectKind::Placeable, 0));
    picture(&mut h, area, "level.png");
    let_go(&mut h);
}

/// With the switch off, the same drag shows nothing, and lands where
/// the drag with it on lands: the guides move nothing.
#[test]
fn the_switch_off_shows_none_and_the_drop_is_the_same() {
    let Some((mut h, area)) = guides_harness("guides-switch", (7.0, 7.0)) else { return };
    let (_, across_axis) = frame(7.0);
    h.state_mut().area_views.get_mut(&area).unwrap().align_guides = false;
    let guides = hold_drag(&mut h, area, -across_axis, false);
    assert!(guides.is_empty(), "{guides:?}");
    let_go(&mut h);
    let off = moved_at(&h, area);
    // (Back again, and the same drag with it on.)
    hold_drag(&mut h, area, across_axis, false);
    let_go(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().align_guides = true;
    let guides = hold_drag(&mut h, area, -across_axis, false);
    assert_eq!(across(&guides), 2, "{guides:?}");
    let_go(&mut h);
    let on = moved_at(&h, area);
    assert!((on - off).length() < 2e-3, "landed alike: {on:?} {off:?}");
}

/// A chest about to be placed from the palette (its ghost, unturned),
/// over the still chest's line: guides with it.
#[test]
fn a_blueprint_about_to_be_placed_shows_guides() {
    let Some((mut h, area)) = guides_harness("guides-ghost", (0.0, 45.0)) else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.state_mut().palette.selected = ResKey::parse("plc_chest1", ResType::UTP);
    let p = screen(&h, area, STILL + Vec3::new(3.0, -2.0, 0.0));
    h.hover_at(p);
    h.run_steps(3);
    assert!(h.state().area_views[&area].ghost_shown.is_some(), "a ghost");
    assert!(h.state().area_views[&area].guides().is_empty(), "off the line");
    let p = screen(&h, area, STILL + Vec3::new(3.0, 0.0, 0.0));
    h.hover_at(p);
    h.run_steps(3);
    let guides = h.state().area_views[&area].guides().to_vec();
    assert_eq!(across(&guides), 2, "{guides:?}");
    picture(&mut h, area, "ghost.png");
}

/// The header's Overlays switch off hides the guides with the other
/// overlays, Alignment guides still checked.
#[test]
fn the_overlays_switch_off_hides_them() {
    let Some((mut h, area)) = guides_harness("guides-overlays", (7.0, 7.0)) else { return };
    let (_, across_axis) = frame(7.0);
    h.state_mut().area_views.get_mut(&area).unwrap().hide_overlays = true;
    let guides = hold_drag(&mut h, area, -across_axis, false);
    assert!(h.state().area_views[&area].align_guides, "still checked");
    assert!(guides.is_empty(), "{guides:?}");
    let_go(&mut h);
}

/// A copy being pasted (Ctrl+C, Ctrl+V) over the still chest's line:
/// guides with it; off the line, none with the still chest.
#[test]
fn a_copy_being_pasted_shows_guides() {
    let Some((mut h, area)) = guides_harness("guides-paste", (7.0, 7.0)) else { return };
    let (along, across_axis) = frame(7.0);
    h.hover_at(screen(&h, area, start(7.0)));
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(3);
    assert!(h.state().area_views[&area].pasting, "the copy in hand");
    h.hover_at(screen(&h, area, STILL + along * 3.0 + across_axis * 2.0));
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].pasted_shown, 1, "its ghost");
    assert_eq!(across(h.state().area_views[&area].guides()), 0, "off the line");
    h.hover_at(screen(&h, area, STILL + along * 5.0));
    h.run_steps(3);
    let guides = h.state().area_views[&area].guides().to_vec();
    assert_eq!(across(&guides), 2, "{guides:?}");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
}

/// Only the placeables shown and in the view: the still chest's kind
/// hidden, or the still chest out of the view (the camera close over
/// the ghost, 15 m from it), no guide with it; seen again, guides.
#[test]
fn only_those_shown_and_in_the_view() {
    let Some((mut h, area)) = guides_harness("guides-shown", (0.0, 45.0)) else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.state_mut().palette.selected = ResKey::parse("plc_chest1", ResType::UTP);
    let on_line = STILL + Vec3::new(3.0, 0.0, 0.0);
    let hover = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let p = screen(h, area, p);
        h.hover_at(p + egui::vec2(1.0, 0.0));
        h.run_steps(2);
        h.hover_at(p);
        h.run_steps(3);
        h.state().area_views[&area].guides().to_vec()
    };
    let placeables = ObjectKind::Placeable.index();
    h.state_mut().area_views.get_mut(&area).unwrap().show[placeables] = false;
    let guides = hover(&mut h, on_line);
    assert!(h.state().area_views[&area].ghost_shown.is_some(), "a ghost");
    assert_eq!(across(&guides), 0, "placeables hidden: {guides:?}");
    h.state_mut().area_views.get_mut(&area).unwrap().show[placeables] = true;
    assert_eq!(across(&hover(&mut h, on_line)), 2, "shown");
    // (15 m east of it, close up: the still chest out of the view.)
    let far = STILL + Vec3::new(15.0, 0.0, 0.0);
    let close = |h: &mut Harness<'_, Moonglow>, distance: f32| {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.distance, o.pitch) = (far, distance, 1.4);
        settle(h);
    };
    close(&mut h, 6.0);
    let guides = hover(&mut h, far);
    let seen = h.state().area_views[&area].screen_pos(STILL);
    let rect = h.state().area_views[&area].rect;
    assert!(!seen.is_some_and(|p| rect.contains(p)), "out of the view: {seen:?}");
    assert_eq!(across(&guides), 0, "out of the view: {guides:?}");
    close(&mut h, 40.0);
    assert_eq!(across(&hover(&mut h, far)), 2, "in the view again");
}
