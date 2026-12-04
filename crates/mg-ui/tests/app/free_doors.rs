//! Doors placed anywhere: on a door hook within reach (snapped, facing as
//! it does), else freely where the pointer is, turned by Q and E; with
//! Alt held, freely near a hook too. (Aurora places doors on hooks alone:
//! a divergence the parity checklist records.)

use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind;

/// Far from every door hook of the castle tile's area.
const FREE: Vec3 = Vec3::new(25.5, 24.5, 0.0);
/// Near the castle tile's east hook (at 20, 15, facing 270°), inside the
/// tile.
const NEAR_HOOK: Vec3 = Vec3::new(18.5, 15.5, 0.0);

/// The area's doors, as its GIT has them now.
fn doors(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<mg_gff::Struct> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    git.root.list("Door List").unwrap_or(&[]).to_vec()
}

/// A click at ground point `p` with `modifiers` held (sent before the
/// press, which `common::press` would drop again).
fn click(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3, modifiers: egui::Modifiers) {
    let at = screen(h, area, p);
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.hover_at(at);
    h.run_steps(2);
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(3);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

/// The castle tile's area (tic01, tile 7 at column 1, row 1: three door
/// hooks), seen from the south, a little above its middle.
fn door_harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness_on(name, "tic01", Some(7))?;
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        o.target = Vec3::new(22.0, 20.0, 0.0);
        o.distance = 26.0;
        o.pitch = 0.95;
    }
    h.run_steps(2);
    Some((h, area))
}

/// Steps until the Status Bar says something that begins with `start`.
fn bar_says(h: &mut Harness<'_, Moonglow>, start: &str) {
    let started = std::time::Instant::now();
    while !h.state().status_said().iter().any(|s| s.starts_with(start)) {
        let said = h.state().status_said().to_vec();
        assert!(started.elapsed().as_secs() < 10, "never said {start}: {said:?}");
        h.step();
    }
}

/// Whether the Status Bar has "Page Up or Page Down: Other door hooks
/// here" (`want`), waited for: a door at hooks stacked one above another.
#[track_caller]
fn bar_offers_stacked(h: &mut Harness<'_, Moonglow>, want: bool) {
    const SAYS: &str = "Page Up or Page Down: Other door hooks here";
    let started = std::time::Instant::now();
    while h.state().status_said().iter().any(|s| s == SAYS) != want {
        let said = h.state().status_said().to_vec();
        assert!(started.elapsed().as_secs() < 10, "{SAYS} said: {}: {said:?}", !want);
        h.step();
    }
}

/// The area's view alone, written to `target/test-output/free-doors/`
/// with `MG_SHOT` set (to look at, before and after a change).
fn picture(h: &mut Harness<'_, Moonglow>, area: ResRef, name: &str) {
    if std::env::var_os("MG_SHOT").is_none() {
        return;
    }
    settle(h);
    let rect = h.state().area_views[&area].rect;
    let Ok(img) = h.render() else { return };
    let ppp = h.ctx.pixels_per_point();
    let out = mg_testkit::output_dir("free-doors");
    crop_rect(&img, rect, ppp, 0.0).save(out.join(name)).unwrap();
}

/// The whole window (its Status Bar's hints too), as [`picture`] writes
/// the view.
fn window_picture(h: &mut Harness<'_, Moonglow>, name: &str) {
    if std::env::var_os("MG_SHOT").is_none() {
        return;
    }
    settle(h);
    let Ok(img) = h.render() else { return };
    img.save(mg_testkit::output_dir("free-doors").join(name)).unwrap();
}

/// A door chosen in the palette, clicked far from every hook, is placed
/// there freely, turned by Q as its ghost was; near a hook it still goes
/// on the hook, facing as it does; with Alt held near a hook, freely
/// where clicked, turned by Q and E, not by the hook.
#[test]
fn doors_go_on_hooks_in_reach_and_freely_elsewhere() {
    let Some((mut h, area)) = door_harness("free-doors") else { return };
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    assert!(model.hook_near(FREE, 4.0).is_none() && model.hook_near(NEAR_HOOK, 4.0).is_some());
    h.state_mut().palette.selected = ResKey::parse("nw_door_normal", ResType::UTD);
    h.hover_at(screen(&h, area, FREE));
    h.run_steps(3);
    // The ghost follows the pointer, and Q turns it (a free door turns).
    let ghost = h.state().area_views[&area].ghost_shown.clone().expect("a ghost off the hooks");
    assert!((ghost.position - FREE).truncate().length() < 0.6, "{:?}", ghost.position);
    h.key_press(egui::Key::Q);
    h.run_steps(2);
    let turn = h.state().area_views[&area].ghost_shown.as_ref().unwrap().rotation;
    assert!(turn.abs() > 0.1, "Q turned the free door's ghost: {turn}");
    bar_says(&mut h, "Free: no door hook in reach");
    picture(&mut h, area, "ghost_free.png");
    // Shift: placed, and the brush kept for the next ones.
    click(&mut h, area, FREE, egui::Modifiers::SHIFT);
    let placed = doors(&mut h, area);
    assert_eq!(placed.len(), 1, "placed off the hooks");
    let d = &placed[0];
    let at = Vec3::new(d.float("X").unwrap(), d.float("Y").unwrap(), d.float("Z").unwrap());
    assert!((at - FREE).truncate().length() < 0.6, "where clicked: {at:?}");
    assert!((d.float("Bearing").unwrap() - turn).abs() < 1e-4, "turned by Q");
    assert!(
        !h.state().log.entries.iter().any(|(_, m)| m.contains("door hooks")),
        "no warning: {:?}",
        h.state().log.entries
    );
    picture(&mut h, area, "placed_free.png");
    // Near the east hook: on the hook, turned as it is (Q's turn left out).
    h.hover_at(screen(&h, area, NEAR_HOOK));
    bar_says(&mut h, "On a door hook");
    bar_offers_stacked(&mut h, false);
    picture(&mut h, area, "ghost_on_hook.png");
    click(&mut h, area, NEAR_HOOK, egui::Modifiers::SHIFT);
    let placed = doors(&mut h, area);
    assert_eq!(placed.len(), 2);
    let d = &placed[1];
    assert_eq!((d.float("X"), d.float("Y"), d.float("Z")), (Some(20.0), Some(15.0), Some(0.0)));
    assert!((d.float("Bearing").unwrap() + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    // With Alt near the hook: the ghost is free, and so is the door.
    // (Nothing selected, as most often: an Alt press is then the camera's
    // where it drags, not where it clicks.)
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::ALT));
    h.hover_at(screen(&h, area, NEAR_HOOK));
    h.run_steps(3);
    let ghost = h.state().area_views[&area].ghost_shown.clone().expect("a ghost with Alt");
    assert!((ghost.position - NEAR_HOOK).truncate().length() < 0.6, "{:?}", ghost.position);
    bar_says(&mut h, "Free: Alt keeps it off the door hook");
    picture(&mut h, area, "ghost_alt_near_hook.png");
    click(&mut h, area, NEAR_HOOK, egui::Modifiers::ALT);
    let placed = doors(&mut h, area);
    assert_eq!(placed.len(), 3);
    let d = &placed[2];
    let at = Vec3::new(d.float("X").unwrap(), d.float("Y").unwrap(), 0.0);
    assert!((at - NEAR_HOOK).truncate().length() < 0.6, "where clicked: {at:?}");
    assert!((d.float("Bearing").unwrap() - turn).abs() < 1e-4, "turned by Q, not the hook");
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Door, 2)]);
}

/// A press on the selection's door at screen point `from`, led to `to`
/// and let go, with Alt pressed once the drag has begun (Alt held at the
/// press raises the selection instead) when `alt`.
fn drag_door(h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2, alt: bool) {
    h.hover_at(from);
    h.run_steps(2);
    h.drag_at(from);
    h.run_steps(1);
    let modifiers = if alt { egui::Modifiers::ALT } else { egui::Modifiers::NONE };
    for step in 1..=8 {
        if step == 4 && alt {
            let moving = h.state().area_views.values().any(|v| v.door_drag_hooked().is_some());
            assert!(moving, "a door's move under way before Alt");
            h.event(egui::Event::ModifiersChanged(modifiers));
        }
        h.hover_at(from + (to - from) * (step as f32 / 8.0));
        h.run_steps(1);
    }
    h.drop_at(to);
    h.run_steps(3);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

/// Where the area's first door stands and how it faces.
fn first_door(h: &mut Harness<'_, Moonglow>, area: ResRef) -> (Vec3, f32) {
    let d = &doors(h, area)[0];
    let at = Vec3::new(d.float("X").unwrap(), d.float("Y").unwrap(), d.float("Z").unwrap());
    (at, d.float("Bearing").unwrap())
}

/// A door placed freely and dragged within reach of a hook goes onto it,
/// facing as it does (the Status Bar saying so while it is held); dragged
/// with Alt held, it goes where the pointer leads it, off the hook, and
/// keeps its facing.
#[test]
fn a_placed_door_snaps_to_hooks_in_reach_and_alt_keeps_it_free() {
    let Some((mut h, area)) = door_harness("free-door-drag") else { return };
    h.state_mut().palette.selected = ResKey::parse("nw_door_normal", ResType::UTD);
    click(&mut h, area, FREE, egui::Modifiers::NONE);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Door, 0)]);
    assert_eq!(h.state().palette.selected, None, "the brush let go");
    let (at, facing) = first_door(&mut h, area);
    assert!((at - FREE).truncate().length() < 0.6, "{at:?}");
    assert!(facing.abs() < 1e-4, "unturned: {facing}");
    // Onto the east hook.
    let grip = h.state().area_views[&area].move_grip(0).expect("a grip on the door");
    let offset = screen(&h, area, at) - grip;
    let to = screen(&h, area, NEAR_HOOK) - offset;
    drag_door(&mut h, grip, to, false);
    let (at, facing) = first_door(&mut h, area);
    assert!((at.truncate() - glam::Vec2::new(20.0, 15.0)).length() < 1e-4, "on the hook: {at:?}");
    assert!((facing + std::f32::consts::FRAC_PI_2).abs() < 1e-5, "facing as it: {facing}");
    // With Alt, off it again, 1.5 m west of the hook: where led, facing
    // as it did.
    let off = Vec3::new(18.5, 15.0, 0.0);
    let grip = h.state().area_views[&area].move_grip(0).expect("a grip on the door");
    let offset = screen(&h, area, at) - grip;
    let to = screen(&h, area, off) - offset;
    drag_door(&mut h, grip, to, true);
    let (now, facing) = first_door(&mut h, area);
    assert!((now - at).truncate().length() > 0.5, "moved off the hook: {now:?}");
    assert!((now - off).truncate().length() < 0.6, "where led: {now:?}");
    assert!((facing + std::f32::consts::FRAC_PI_2).abs() < 1e-5, "its facing kept: {facing}");
    // Alt let go after the drag opened no menu (Alt alone does), and Q
    // turns the free door, as any object.
    assert!(!egui::Popup::is_any_open(&h.ctx), "no menu opened");
    h.hover_at(screen(&h, area, Vec3::new(25.0, 25.0, 0.0)));
    h.run_steps(3);
    h.key_press(egui::Key::Q);
    h.run_steps(2);
    rest_turn_keys(&mut h, area);
    let (_, turned) = first_door(&mut h, area);
    assert!((turned - facing).abs() > 0.1, "Q turned the free door: {turned}");
    picture(&mut h, area, "dragged_off_hook.png");
}

/// The door hooks of `trm02`'s tile 331 (a tile of two floors: a doorway
/// at 5.9 m and another 4 m above it), lowest first.
fn stacked_hooks(h: &Harness<'_, Moonglow>, area: ResRef) -> Vec<mg_area::DoorHook> {
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let stacked = (model.hooks.iter())
        .map(|hook| model.hook_stack(hook))
        .find(|s| s.len() >= 2)
        .expect("stacked door hooks");
    stacked.into_iter().copied().collect()
}

/// The hook the door about to be placed goes on, as the view shows it.
fn ghost_hook(h: &Harness<'_, Moonglow>, area: ResRef) -> Option<mg_area::DoorHook> {
    h.state().area_views[&area].ghost_hook()
}

/// Hooks stacked one above another (`trm02`'s tile 331, two floors): of
/// them a door goes on the one nearest the ground the pointer is on;
/// Page Up takes the next one up and Page Down the next one down (the
/// bright hook shows it, and the click places the door there); with none
/// further that way, the keys leave it. The choice stays while the
/// pointer stays at that stack and is let go away from it. A placed door
/// dragged onto the stack takes the next hook up with Page Up too.
#[test]
fn page_up_and_page_down_choose_among_stacked_door_hooks_and_the_bar_says_so() {
    let Some((mut h, area)) = area_harness_on("stacked-hooks", "trm02", Some(331)) else {
        return;
    };
    let hooks = stacked_hooks(&h, area);
    let (low, high) = (hooks[0], hooks[hooks.len() - 1]);
    assert!(high.position.z - low.position.z > 3.0, "{hooks:?}");
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        // From the doorways' side, level with the lower one, so that both
        // show.
        let toward = glam::Vec2::from_angle(low.bearing).extend(0.0);
        o.target = low.position + Vec3::Z * 2.0;
        o.distance = 16.0;
        o.yaw = toward.y.atan2(toward.x);
        o.pitch = 0.25;
    }
    h.run_steps(2);
    h.state_mut().palette.selected = ResKey::parse("nw_door_normal", ResType::UTD);
    // The pointer on the ground in front of the lower doorway: its hook.
    let front = low.position + glam::Vec2::from_angle(low.bearing).extend(0.0) * 1.0;
    let at = screen(&h, area, front);
    h.hover_at(at);
    h.run_steps(3);
    assert_eq!(ghost_hook(&h, area), Some(low), "the hook of the floor under the pointer");
    bar_offers_stacked(&mut h, true);
    picture(&mut h, area, "stacked_low.png");
    window_picture(&mut h, "stacked_low_window.png");
    // Page Up: the one above; again: none above, it stays.
    for _ in 0..2 {
        h.key_press(egui::Key::PageUp);
        h.run_steps(2);
        assert_eq!(ghost_hook(&h, area), Some(high), "Page Up: the hook above");
    }
    bar_says(&mut h, "On a door hook");
    picture(&mut h, area, "stacked_high.png");
    // The pointer moved a little, still at the stack: the choice stays.
    h.hover_at(at + egui::vec2(3.0, 0.0));
    h.run_steps(2);
    assert_eq!(ghost_hook(&h, area), Some(high), "kept at the same stack");
    // Page Down: back to the lower one; Page Up again, and the click
    // places the door on the upper hook, facing as it does.
    h.key_press(egui::Key::PageDown);
    h.run_steps(2);
    assert_eq!(ghost_hook(&h, area), Some(low), "Page Down: the hook below");
    h.key_press(egui::Key::PageUp);
    h.run_steps(2);
    click(&mut h, area, front, egui::Modifiers::SHIFT);
    let (placed, facing) = first_door(&mut h, area);
    assert!((placed - high.position).length() < 1e-3, "on the upper hook: {placed:?}");
    assert!((facing - high.bearing).abs() < 1e-5);
    // Away from the stack (beside it, out of its reach) and back: the
    // nearest again.
    let far = front + glam::Vec2::from_angle(low.bearing).perp().extend(0.0) * 5.0;
    let far_at = screen(&h, area, far);
    assert!(h.state().area_views[&area].rect.contains(far_at), "in sight: {far_at:?}");
    h.hover_at(far_at);
    h.run_steps(2);
    let away = ghost_hook(&h, area);
    assert!(away.is_none_or(|a| !hooks.contains(&a)), "away from the stack: {away:?}");
    if away.is_none() {
        bar_offers_stacked(&mut h, false);
    }
    h.hover_at(at);
    h.run_steps(2);
    assert_eq!(ghost_hook(&h, area), Some(low), "back at the stack: the nearest again");
    picture(&mut h, area, "stacked_placed_high.png");
    // The placed door, dragged a little along its doorway: on the upper
    // hook still (its own floor's); Page Up while held takes none (none
    // above), Page Down the lower one, where it is let go.
    // (From higher up: led along a floor seen at a slant, the drag's
    // offset is meters a pixel.)
    h.state_mut().palette.selected = None;
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().pitch = 1.0;
    h.run_steps(2);
    let grip = h.state().area_views[&area].move_grip(0).expect("a grip on the door");
    h.hover_at(grip);
    h.run_steps(2);
    h.drag_at(grip);
    h.run_steps(1);
    for step in 1..=4 {
        h.hover_at(grip + egui::vec2(3.0 * step as f32, 0.0));
        h.run_steps(1);
    }
    let held = h.state().area_views[&area].door_drag_hooked();
    assert_eq!(held, Some(true), "held on a hook");
    bar_offers_stacked(&mut h, true);
    h.key_press(egui::Key::PageDown);
    h.run_steps(2);
    h.drop_at(grip + egui::vec2(12.0, 0.0));
    h.run_steps(3);
    let (dropped, _) = first_door(&mut h, area);
    assert!((dropped - low.position).length() < 1e-3, "on the lower hook: {dropped:?}");
}
