//! The area header's Traps overlay (a builder's request: show trapped
//! doors and placeables as the game shows a trap a player has found):
//! off at first; on, each trapped door and placeable (`TrapFlag` 1) is
//! boxed in the game's red for a found trap, as the selection is boxed,
//! and the readout at the view's foot names the trap under the pointer,
//! on a line of its own that fits the view.
//! The choice is remembered for the views opened after it.

use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind;

#[test]
fn a_trap_brush_marks_the_pointer_until_placement_ends() {
    let Some((mut h, area)) = area_harness("trigger-pointer") else { return };
    let p = screen(&h, area, Vec3::new(16.0, 14.0, 0.0));
    let q = screen(&h, area, Vec3::new(25.0, 16.0, 0.0));
    let check = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2, on: bool| {
        h.hover_at(at);
        settle(h);
        let cross = h.output().platform_output.cursor_icon == egui::CursorIcon::Crosshair;
        let label = painted_texts(h).iter().any(|(s, r)| {
            s.starts_with("Trap: ") && r.distance_to_pos(at) < 32.0 && !r.contains(at)
        });
        assert_eq!((cross, label), (on, on), "at {at:?}");
    };
    h.state_mut().palette.selected = ResKey::parse("newgeneric", ResType::UTT);
    check(&mut h, p, false);
    h.state_mut().palette.selected = ResKey::parse("x0_trapavg_shuri", ResType::UTT);
    check(&mut h, p, true);
    press(&h, p, true, egui::Modifiers::NONE);
    press(&h, p, false, egui::Modifiers::NONE);
    settle(&mut h);
    check(&mut h, q, true);
    check(&mut h, egui::pos2(10.0, 10.0), false);
    // Finish a rectangle. A redraw uses the placed trigger even after
    // the brush is gone. Changing its type drops the cue immediately.
    let alt = egui::Modifiers::ALT;
    check(&mut h, q, true);
    press(&h, q, true, alt);
    press(&h, q, false, alt);
    settle(&mut h);
    check(&mut h, q, false);
    assert!(h.state().palette.selected.is_none());
    h.state_mut().area_views.get_mut(&area).unwrap().redraw = Some((ObjectKind::Trigger, 0));
    check(&mut h, p, true);
    let kind = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item(ObjectKind::Trigger.list(), 0),
        label: "Type".into(),
        value: Some(mg_gff::Value::Int(0)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Generic", vec![kind])));
    settle(&mut h);
    check(&mut h, p, false);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    check(&mut h, p, true);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    check(&mut h, p, false);
}

/// A trapped chest, a chest with no trap, and a trapped door.
const TRAPPED: Vec3 = Vec3::new(18.0, 20.0, 0.0);
const PLAIN: Vec3 = Vec3::new(24.0, 20.0, 0.0);
const DOOR: Vec3 = Vec3::new(21.0, 26.0, 0.0);

/// The trap set on `s`: traps.2da row 5, detect DC 20, disarm DC 25.
fn trap(s: &mut mg_gff::Struct) {
    use mg_gff::Value::Byte;
    for (label, v) in [("TrapFlag", 1), ("TrapType", 5), ("TrapDetectDC", 20), ("TrapDisarmDC", 25)]
    {
        s.set(label, Byte(v));
    }
}

fn chests_and_door(m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef) {
    use mg_module::instances::{Placement, Placing, instance};
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let bp = |name: &str, t: ResType| {
        let key = ResKey::parse(name, t).unwrap();
        mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap()
    };
    let at = |p: Vec3| Placement { position: p.to_array(), rotation: 0.0 };
    let chest = bp("plc_chest1", ResType::UTP);
    let mut trapped = instance(&placing, ResType::UTP, &chest.root, at(TRAPPED), &[]).unwrap();
    trap(&mut trapped);
    let plain = instance(&placing, ResType::UTP, &chest.root, at(PLAIN), &[]).unwrap();
    let door = bp("nw_door_normal", ResType::UTD);
    let mut door = instance(&placing, ResType::UTD, &door.root, at(DOOR), &[]).unwrap();
    trap(&mut door);
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    git.root.set("Placeable List", mg_gff::Value::List(vec![trapped, plain]));
    git.root.set("Door List", mg_gff::Value::List(vec![door]));
    m.set_gff(key, &git).unwrap();
}

fn harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness_with(name, "ttr01", None, 4, None, &chests_and_door)?;
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.distance, o.pitch) = (Vec3::new(21.0, 22.0, 0.0), 18.0, 0.9);
    }
    settle(&mut h);
    Some((h, area))
}

/// The red boxes in the area's picture.
fn red_boxes(h: &Harness<'_, Moonglow>, area: ResRef) -> usize {
    let boxes = h.state().area_views[&area].picture_boxes();
    boxes.iter().filter(|b| b.line.color[..3] == [1.0, 0.0, 0.0]).count()
}

/// Off at first: no red box. On (Overlays › Traps), the trapped chest and
/// door are boxed in red, the plain chest is not; the choice is kept in
/// the settings; Overlays' switch hides them with the other overlays.
#[test]
fn traps_box_the_trapped_doors_and_placeables_in_red() {
    let Some((mut h, area)) = harness("traps") else { return };
    assert!(!h.state().settings.area_traps && !h.state().area_views[&area].traps, "off at first");
    assert_eq!(red_boxes(&h, area), 0);
    let shots = shot_dir("traps");
    if let Some(dir) = &shots {
        h.render().expect("render").save(dir.join("before.png")).unwrap();
    }
    area_click(&mut h, "Traps");
    settle(&mut h);
    assert!(h.state().area_views[&area].traps && h.state().settings.area_traps, "on, and kept");
    assert_eq!(red_boxes(&h, area), 2, "the trapped chest and the trapped door");
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let trapped: Vec<_> =
        model.objects.iter().filter(|o| o.trap.is_some()).map(|o| (o.kind, o.index)).collect();
    assert_eq!(trapped, vec![(ObjectKind::Door, 0), (ObjectKind::Placeable, 0)]);
    // The readout names the trap under the pointer, on a line of its own
    // above the coordinates, inside the view.
    let at = screen(&h, area, TRAPPED + Vec3::new(0.0, 0.0, 0.4));
    h.hover_at(at);
    h.run_steps(3);
    let game = h.state().game.clone().unwrap();
    let said = h.state().area_views[&area].trap_under(&game, at).expect("a trap under the pointer");
    assert!(said.long().starts_with("Trap: "), "{said:?}");
    assert!(said.long().ends_with(" · detect DC 20 · disarm DC 25"), "{said:?}");
    assert!(said.short().ends_with(" · DC 20 / 25"), "{said:?}");
    let plain = screen(&h, area, PLAIN + Vec3::new(0.0, 0.0, 0.4));
    assert_eq!(h.state().area_views[&area].trap_under(&game, plain), None, "no trap");
    // A locked chest, which a click passes by, is named all the same: its
    // red box is drawn (review 5.16 AV3).
    {
        let model = h.state_mut().area_views.get_mut(&area).unwrap().model.as_mut().unwrap();
        let chest = (model.objects.iter_mut())
            .find(|o| o.kind == ObjectKind::Placeable && o.trap.is_some())
            .unwrap();
        chest.locked = true;
    }
    assert_eq!(h.state().area_views[&area].pick(at), None, "a click passes it by");
    assert_eq!(h.state().area_views[&area].trap_under(&game, at), Some(said.clone()), "locked");
    {
        let model = h.state_mut().area_views.get_mut(&area).unwrap().model.as_mut().unwrap();
        model.objects.iter_mut().for_each(|o| o.locked = false);
    }
    h.hover_at(at);
    h.run_steps(3);
    let fits = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        let readout = view.readout_rect.expect("a readout");
        assert!(readout.height() > 30.0, "two lines: {readout:?}");
        let right = view.map_rect.map_or(view.rect.right(), |m| m.left());
        assert!(readout.right() <= right, "{readout:?} inside the view, before {right}");
    };
    fits(&h);
    if let Some(dir) = &shots {
        h.render().expect("render").save(dir.join("after.png")).unwrap();
    }
    // Narrow: the short form, still inside the view.
    let size = h.ctx.content_rect().size();
    h.set_size(egui::vec2(600.0, size.y));
    settle(&mut h);
    let at = screen(&h, area, TRAPPED + Vec3::new(0.0, 0.0, 0.4));
    h.hover_at(at);
    h.run_steps(3);
    fits(&h);
    if let Some(dir) = &shots {
        h.render().expect("render").save(dir.join("after-narrow.png")).unwrap();
    }
    h.set_size(size);
    settle(&mut h);
    // Selected, the trapped chest is boxed as the selection; the door
    // still in red.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    settle(&mut h);
    assert_eq!(red_boxes(&h, area), 1, "the door");
    // Overlays off: none, Traps still checked.
    h.state_mut().area_views.get_mut(&area).unwrap().hide_overlays = true;
    settle(&mut h);
    assert_eq!(red_boxes(&h, area), 0);
    assert!(h.state().area_views[&area].traps, "still checked");
}

/// A trap set in Properties (the GIT changed) is boxed at once, and one
/// taken off is not.
#[test]
fn a_trap_set_or_taken_off_shows_at_once() {
    let Some((mut h, area)) = harness("traps-edit") else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().traps = true;
    settle(&mut h);
    assert_eq!(red_boxes(&h, area), 2);
    let edit = |h: &mut Harness<'_, Moonglow>, index: usize, flag: u8| {
        let edit = mg_edit::Edit::SetField {
            key: ResKey::new(area, ResType::GIT),
            path: mg_edit::GffPath::root().item("Placeable List", index),
            label: "TrapFlag".into(),
            value: Some(mg_gff::Value::Byte(flag)),
        };
        let cmd = mg_edit::Command::new("Trap", vec![edit]);
        h.state_mut().actions.push(mg_ui::Action::Apply(cmd));
        h.run_steps(3);
    };
    edit(&mut h, 1, 1);
    settle(&mut h);
    assert_eq!(red_boxes(&h, area), 3, "the plain chest trapped");
    edit(&mut h, 0, 0);
    edit(&mut h, 1, 0);
    settle(&mut h);
    assert_eq!(red_boxes(&h, area), 1, "the door alone");
}
