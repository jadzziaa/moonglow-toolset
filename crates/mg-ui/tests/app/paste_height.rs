//! An object's height above the ground (kept by a paste, a drag and the
//! module tree's Copy) measured on the floor it stands on: on Medieval
//! City 2 (`tcm02`), whose street is at 5 m and whose buildings' blocks
//! are walkmesh faces metres above it, a planter set against a wall has
//! its middle over the block, and a paste put it as far below the street
//! (the owner's report: at the bottom of the tileset).

use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind;

/// Tile 72 of `tcm02` (`tcm02_b32_01`), at column 1, row 1: a building
/// whose block is 8.45 m high at (16.25, 13), the street at 5 m 0.3 m
/// east of it.
const BUILDING: i32 = 72;

/// Where a chest stands at the foot of [`BUILDING`]'s wall: on the street,
/// its middle over the block.
const AT_THE_WALL: Vec3 = Vec3::new(16.25, 13.0, 5.0);

/// A module whose area holds a chest at each of `at`.
fn chests(at: &'static [Vec3]) -> impl Fn(&mut mg_module::Module, &mg_rules::GameData, ResRef) {
    move |m, game, area| {
        use mg_module::instances::{Placement, Placing, instance};
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = mg_gff::Gff::read(&game.resman.get(&chest).unwrap()).unwrap();
        let list = at
            .iter()
            .map(|p| {
                let at = Placement { position: p.to_array(), rotation: 0.0 };
                instance(&placing, ResType::UTP, &chest.root, at, &[]).unwrap()
            })
            .collect();
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(list));
        m.set_gff(key, &git).unwrap();
    }
}

/// The area's placeables' positions.
fn placeables(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<Vec3> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    git.root
        .list("Placeable List")
        .unwrap()
        .iter()
        .map(|p| Vec3::new(p.float("X").unwrap(), p.float("Y").unwrap(), p.float("Z").unwrap()))
        .collect()
}

/// The area of `tcm02` with chests at `at` ([`BUILDING`] at column 1, row
/// 1 when `building`), snapping off.
fn harness(
    name: &str,
    building: bool,
    at: &'static [Vec3],
) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let tile = building.then_some(BUILDING);
    let (mut h, area) = area_harness_with(name, "tcm02", tile, 4, None, &chests(at))?;
    h.state_mut().settings.snapping.set_grid(None);
    settle(&mut h);
    Some((h, area))
}

/// The ground point under `p`'s place on the screen.
fn ground_under(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) -> Vec3 {
    let at = screen(h, area, p);
    h.hover_at(at);
    h.run_steps(2);
    h.state().area_views[&area].pointer.expect("on the ground")
}

/// Copies the selection, pastes it and clicks at `to` (on the ground):
/// with `shot`, the view seen from low, the paste in hand, saved there.
fn copy_and_paste(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    to: Vec3,
    shot: Option<&std::path::Path>,
) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    if let Some(path) = shot {
        // (Seen from low, the paste where it would go; then from above
        // again, where nothing stands between the pointer and the street.)
        let above = h.state().area_views[&area].orbit;
        h.state_mut().area_views.get_mut(&area).unwrap().orbit =
            Some(mg_ui::area_view::Orbit { target: to, yaw: -2.2, pitch: 0.55, distance: 14.0 });
        settle(h);
        let at = screen(h, area, to);
        h.hover_at(at);
        h.run_steps(4);
        h.render().expect("render").save(path).unwrap();
        h.state_mut().area_views.get_mut(&area).unwrap().orbit = above;
        settle(h);
    }
    let at = screen(h, area, to);
    h.hover_at(at);
    h.run_steps(4);
    press(h, at, true, egui::Modifiers::NONE);
    press(h, at, false, egui::Modifiers::NONE);
    settle(h);
}

/// A chest on the street at the foot of a building's wall, its middle
/// over the building's block (3.45 m higher), pasted on the street beside
/// it stands on the street, level with it (it stood 3.45 m under it).
#[test]
fn a_paste_stands_level_with_the_original_at_the_foot_of_a_wall() {
    let Some((mut h, area)) = harness("paste-at-a-wall", true, &[AT_THE_WALL]) else { return };
    let street = ground_under(&mut h, area, Vec3::new(17.0, 13.0, 5.0));
    assert!((street.z - 5.0).abs() < 0.01, "the street beside the wall: {street}");
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    h.run_steps(2);
    let shot = shot_dir("paste-at-a-wall").map(|d| d.join("paste-at-a-wall.png"));
    copy_and_paste(&mut h, area, street, shot.as_deref());
    let lift = h.state().object_clip.as_ref().unwrap().objects[0].2;
    let p = placeables(&mut h, area);
    assert_eq!(p.len(), 2);
    assert!(lift.abs() < 1e-3, "on the street, not 3.45 m under the block: {lift}");
    assert!((p[1].z - 5.0).abs() < 0.01, "level with the original: {p:?}");
}

/// A chest sunk 0.3 m into the street and one on a table 1 m above it,
/// copied and pasted together, keep their heights above the street.
#[test]
fn a_sunk_object_and_one_on_a_table_keep_their_heights() {
    const AT: &[Vec3] = &[Vec3::new(20.0, 20.0, 4.7), Vec3::new(24.0, 20.0, 6.0)];
    let Some((mut h, area)) = harness("paste-sunk", false, AT) else { return };
    let to = ground_under(&mut h, area, Vec3::new(20.0, 28.0, 5.0));
    assert!((to.z - 5.0).abs() < 0.01, "{to}");
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Placeable, 0), (ObjectKind::Placeable, 1)];
    h.run_steps(2);
    copy_and_paste(&mut h, area, to, None);
    let p = placeables(&mut h, area);
    assert_eq!(p.len(), 4, "{p:?}");
    assert!((p[2].z - 4.7).abs() < 0.01 && (p[3].z - 6.0).abs() < 0.01, "{p:?}");
}

/// The chest at the foot of the wall, dragged a little along it (its
/// middle still over the block), stays on the street: it does not climb
/// onto the block; dragged off it, onto the street alone, it stays on
/// the street too (it sank 3.45 m into it).
#[test]
fn a_drag_at_the_foot_of_a_wall_neither_climbs_nor_sinks() {
    let Some((mut h, area)) = harness("drag-at-a-wall", true, &[AT_THE_WALL]) else { return };
    let along = Vec3::new(16.25, 13.4, 5.0);
    let off = Vec3::new(17.0, 13.4, 5.0);
    // (Close, from above: a drag of 0.4 m is many points long.)
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = vec![(ObjectKind::Placeable, 0)];
    view.orbit = Some(mg_ui::area_view::Orbit {
        target: AT_THE_WALL,
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: 1.5,
        distance: 6.0,
    });
    settle(&mut h);
    // (The building's walkmesh faces at a place: its tile's middle is at
    // (15, 15).)
    let game = h.state().game.clone().unwrap();
    let walk = mg_area::walk::Walkmesh::of_tile(&game, "tcm02_b32_01").unwrap();
    let faces =
        |p: Vec3| -> Vec<f32> { walk.heights(p.truncate() - glam::Vec2::splat(15.0)).collect() };
    assert!(faces(AT_THE_WALL).iter().all(|z| *z > 8.0), "{:?}", faces(AT_THE_WALL));
    for (to, what, street) in [(along, "along the wall", false), (off, "off it", true)] {
        let from = placeables(&mut h, area)[0];
        let (a, b) = (screen(&h, area, from), screen(&h, area, to));
        drag(&mut h, a, b);
        settle(&mut h);
        let p = placeables(&mut h, area)[0];
        assert!((p.truncate() - from.truncate()).length() > 0.1, "{what}: moved to {p}");
        let under = faces(p);
        assert_eq!(under.iter().any(|z| (z - 5.0).abs() < 0.05), street, "{what}: {under:?}, {p}");
        assert!((p.z - 5.0).abs() < 0.01, "{what}: on the street, {p}");
    }
}
