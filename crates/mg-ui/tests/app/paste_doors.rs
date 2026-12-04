//! A pasted door goes as a door placed from the palette goes: on the door
//! hook in reach, facing as the hook does; freely with Alt held or no
//! hook in reach. Among other objects too, which keep their places around
//! the first. (A pasted door floated where the pointer was, as a
//! placeable: the owner's report.)
//! At hooks stacked one above another, Page Up and Page Down choose the
//! first door's.

use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind;

/// Far from every door hook of the castle tile's area: where the door and
/// the chest are copied from.
const DOOR: Vec3 = Vec3::new(25.5, 24.5, 0.0);
const CHEST: Vec3 = Vec3::new(27.5, 24.5, 0.0);
/// Near the castle tile's east hook (at 20, 15, facing 270°), inside the
/// tile.
const NEAR_HOOK: Vec3 = Vec3::new(18.5, 15.5, 0.0);
/// Far from every hook, where a paste goes freely.
const FREE: Vec3 = Vec3::new(25.5, 26.5, 0.0);

/// A door (turned 0.3) and a chest, off the hooks.
fn door_and_chest(m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef) {
    use mg_module::instances::{Placement, Placing, instance};
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let bp = |name: &str, t: ResType| {
        let key = ResKey::parse(name, t).unwrap();
        mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap()
    };
    let at = |p: Vec3, rotation: f32| Placement { position: p.to_array(), rotation };
    let door = bp("nw_door_normal", ResType::UTD);
    let door = instance(&placing, ResType::UTD, &door.root, at(DOOR, 0.3), &[]).unwrap();
    let chest = bp("plc_chest1", ResType::UTP);
    let chest = instance(&placing, ResType::UTP, &chest.root, at(CHEST, 0.0), &[]).unwrap();
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    git.root.set("Door List", mg_gff::Value::List(vec![door]));
    git.root.set("Placeable List", mg_gff::Value::List(vec![chest]));
    m.set_gff(key, &git).unwrap();
}

/// The castle tile's area (tic01, tile 7 at column 1, row 1: three door
/// hooks) with [`door_and_chest`], seen from the south, snapping off.
fn harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness_with(name, "tic01", Some(7), 4, None, &door_and_chest)?;
    h.state_mut().settings.snapping.set_grid(None);
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        o.target = Vec3::new(22.0, 22.0, 0.0);
        o.distance = 30.0;
        o.pitch = 0.95;
    }
    settle(&mut h);
    Some((h, area))
}

/// The positions and turns of the area's objects in GIT list `list`.
fn placed(h: &mut Harness<'_, Moonglow>, area: ResRef, list: &str) -> Vec<(Vec3, f32)> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    git.root
        .list(list)
        .unwrap_or(&[])
        .iter()
        .map(|s| {
            let p = Vec3::new(s.float("X").unwrap(), s.float("Y").unwrap(), s.float("Z").unwrap());
            (p, s.float("Bearing").unwrap_or(0.0))
        })
        .collect()
}

/// Copies `selection`, pastes it and clicks at ground point `p` with
/// `modifiers` held (sent before the press).
fn paste_at(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    selection: Vec<(ObjectKind, usize)>,
    p: Vec3,
    modifiers: egui::Modifiers,
) {
    h.state_mut().area_views.get_mut(&area).unwrap().selection = selection;
    // (The keys go to the view under the pointer.)
    h.hover_at(screen(h, area, p));
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    let at = screen(h, area, p);
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.hover_at(at);
    h.run_steps(3);
    if std::env::var_os("MG_SHOT").is_some() && modifiers.is_none() {
        let dir = mg_testkit::output_dir("paste-doors");
        let name = format!("ghost-{:.0}-{:.0}.png", p.x, p.y);
        h.render().expect("render").save(dir.join(name)).unwrap();
    }
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(3);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(h);
}

/// The castle tile's east hook.
fn east_hook(h: &Harness<'_, Moonglow>, area: ResRef) -> mg_area::DoorHook {
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    assert!(model.hook_near(FREE, 4.0).is_none() && model.hook_near(DOOR, 4.0).is_none());
    *model.hook_near(NEAR_HOOK, 4.0).expect("the east hook")
}

/// A door pasted near a hook goes on it, facing as it does, as one placed
/// from the palette; the Status Bar says so. Far from the hooks, it goes
/// where the pointer is, turned as the original was.
#[test]
fn a_pasted_door_goes_on_the_hook_in_reach() {
    let Some((mut h, area)) = harness("paste-door") else { return };
    let hook = east_hook(&h, area);
    paste_at(&mut h, area, vec![(ObjectKind::Door, 0)], NEAR_HOOK, egui::Modifiers::NONE);
    let doors = placed(&mut h, area, "Door List");
    assert_eq!(doors.len(), 2, "{doors:?}");
    assert!((doors[1].0 - hook.position).length() < 1e-3, "on the hook: {doors:?}");
    assert!((doors[1].1 - hook.bearing).abs() < 1e-4, "facing as the hook does: {doors:?}");
    // (The paste is still in hand: the Status Bar says where doors go.)
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(
        h.state().status_said().iter().any(|s| s.starts_with("Doors go on the door hooks")),
        "{:?}",
        h.state().status_said()
    );
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    paste_at(&mut h, area, vec![(ObjectKind::Door, 0)], FREE, egui::Modifiers::NONE);
    let doors = placed(&mut h, area, "Door List");
    assert_eq!(doors.len(), 3, "{doors:?}");
    let (p, turn) = doors[2];
    assert!((p - FREE).truncate().length() < 0.1, "where the pointer is: {p}");
    assert!((turn - 0.3).abs() < 1e-4, "turned as the original: {turn}");
}

/// With Alt held, a door pasted near a hook goes where the pointer is.
#[test]
fn alt_keeps_a_pasted_door_off_the_hook() {
    let Some((mut h, area)) = harness("paste-door-alt") else { return };
    east_hook(&h, area);
    paste_at(&mut h, area, vec![(ObjectKind::Door, 0)], NEAR_HOOK, egui::Modifiers::ALT);
    let doors = placed(&mut h, area, "Door List");
    assert_eq!(doors.len(), 2, "{doors:?}");
    let (p, turn) = doors[1];
    assert!((p - NEAR_HOOK).truncate().length() < 0.1, "where the pointer is: {p}");
    assert!((turn - 0.3).abs() < 1e-4, "turned as the original: {turn}");
}

/// A door pasted with a chest, the door first: the door goes on the hook,
/// the chest where it stands from the pointer (2 m east), as it stood
/// from the door.
#[test]
fn a_door_pasted_among_placeables_goes_on_the_hook() {
    let Some((mut h, area)) = harness("paste-door-chest") else { return };
    let hook = east_hook(&h, area);
    let both = vec![(ObjectKind::Door, 0), (ObjectKind::Placeable, 0)];
    paste_at(&mut h, area, both, NEAR_HOOK, egui::Modifiers::NONE);
    let doors = placed(&mut h, area, "Door List");
    let chests = placed(&mut h, area, "Placeable List");
    assert_eq!((doors.len(), chests.len()), (2, 2), "{doors:?} {chests:?}");
    assert!((doors[1].0 - hook.position).length() < 1e-3, "on the hook: {doors:?}");
    assert!((doors[1].1 - hook.bearing).abs() < 1e-4, "{doors:?}");
    let want = NEAR_HOOK + (CHEST - DOOR);
    assert!((chests[1].0 - want).truncate().length() < 0.1, "{chests:?}, {want}");
}

/// A door far from every hook of `trm02`'s two-floor tile 331, to copy.
fn lone_door(m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef) {
    use mg_module::instances::{Placement, Placing, instance};
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let key = ResKey::parse("nw_door_normal", ResType::UTD).unwrap();
    let door = mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap();
    let at = Placement { position: LONE.to_array(), rotation: 0.0 };
    let door = instance(&placing, ResType::UTD, &door.root, at, &[]).unwrap();
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    git.root.set("Door List", mg_gff::Value::List(vec![door]));
    m.set_gff(key, &git).unwrap();
}

/// Where [`lone_door`] stands.
const LONE: Vec3 = Vec3::new(35.5, 35.5, 0.0);

/// A door pasted at hooks stacked one above another (`trm02`'s tile 331,
/// doorways at 5.9 m and 9.9 m) takes the lower one at first; Page Up
/// takes the upper one, lit, and the Status Bar offers the keys; the
/// click puts the door there.
#[test]
fn page_up_chooses_the_upper_of_stacked_hooks_for_a_pasted_door() {
    let made = area_harness_with("paste-stack", "trm02", Some(331), 4, None, &lone_door);
    let Some((mut h, area)) = made else { return };
    h.state_mut().settings.snapping.set_grid(None);
    let (low, high) = {
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        assert!(model.hook_near(LONE, 4.0).is_none(), "the door to copy is off the hooks");
        let hook = *model.hooks.iter().find(|h| model.hook_stack(h).len() > 1).expect("a stack");
        let stack = model.hook_stack(&hook);
        (*stack[0], *stack[stack.len() - 1])
    };
    assert!(high.position.z - low.position.z > 3.0);
    // From the doorways' side, level with the lower one.
    let toward = glam::Vec2::from_angle(low.bearing).extend(0.0);
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        o.target = low.position + Vec3::Z * 2.0;
        o.distance = 16.0;
        o.yaw = toward.y.atan2(toward.x);
        o.pitch = 0.25;
    }
    settle(&mut h);
    // (Copied with the pointer on the area: the keys go to the view under it.)
    let front = low.position + toward;
    let at = screen(&h, area, front);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Door, 0)];
    h.hover_at(at);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    h.hover_at(at + egui::vec2(1.0, 0.0));
    h.run_steps(3);
    let hook = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].ghost_hook();
    assert_eq!(hook(&h), Some(low), "the hook of the floor under the pointer");
    let offered = |h: &Harness<'_, Moonglow>| {
        let said = h.state().status_said();
        said.iter().any(|s| s == "Page Up or Page Down: Other door hooks here")
    };
    assert!(offered(&h), "{:?}", h.state().status_said());
    h.key_press(egui::Key::PageUp);
    h.run_steps(3);
    assert_eq!(hook(&h), Some(high), "Page Up: the hook above");
    if std::env::var_os("MG_SHOT").is_some() {
        settle(&mut h);
        let dir = mg_testkit::output_dir("paste-doors");
        h.render().expect("render").save(dir.join("stacked-high.png")).unwrap();
    }
    let at = at + egui::vec2(1.0, 0.0);
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        let modifiers = egui::Modifiers::NONE;
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    settle(&mut h);
    let doors = placed(&mut h, area, "Door List");
    assert_eq!(doors.len(), 2, "{doors:?}");
    assert!((doors[1].0 - high.position).length() < 1e-3, "on the upper hook: {doors:?}");
    assert!((doors[1].1 - high.bearing).abs() < 1e-4, "facing as it does: {doors:?}");
}
