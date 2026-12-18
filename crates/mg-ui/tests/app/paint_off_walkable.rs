//! Placeables off walkable ground (a builder's question: "I can't paint
//! objects onto anywhere that doesn't have a walkable path"). The game
//! keeps a placeable wherever its file puts it (`engine_off_walkable`);
//! Aurora places, pastes and drags placeables onto what it draws, a lake's
//! water 2.4 m above its walkmesh's bed (`aurora_off_walkable`). The
//! owner's rulings (BR81): a placeable over drawn water stands on its
//! surface, put down by the brush, the palette, a paste or a drag; and a
//! dab of the brush lays on ground of the kind under its middle (walked
//! on or not), so it neither climbs a building's block from the street nor
//! spills off a lake onto the shore.

use crate::common::*;
use glam::{Vec2, Vec3};
use mg_area::ObjectKind;

/// Rural's water (`ttr01` tile 20), at column 1, row 1 (10 to 20 m both
/// ways): every face of its walkmesh `DeepWater` (not walked on), 3.4 m
/// down, its drawn water 1 m down.
const WATER: i32 = 20;

/// Tile 72 of Medieval City 2 (`tcm02_b32_01`), at column 1, row 1: a
/// building whose block is a walkmesh face up to 8.45 m high, the street
/// at 5 m.
const BUILDING: i32 = 72;

/// A tile that is not in the tileset, at column 1, row 1: no model, no
/// walkmesh (a hole, as an old hand-made tileset has).
const NO_TILE: i32 = 9999;

/// The area's placeables' positions.
fn placeables(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<Vec3> {
    objects(h, area, "Placeable List")
}

fn objects(h: &mut Harness<'_, Moonglow>, area: ResRef, list: &str) -> Vec<Vec3> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let at = |p: &mg_gff::Struct, x: &str, y: &str, z: &str| {
        Vec3::new(p.float(x).unwrap(), p.float(y).unwrap(), p.float(z).unwrap())
    };
    (git.root.list(list).unwrap_or(&[]).iter())
        .map(|p| match list {
            "Creature List" => at(p, "XPosition", "YPosition", "ZPosition"),
            _ => at(p, "X", "Y", "Z"),
        })
        .collect()
}

/// The view looking down on `at`, nearly from above, snapping off.
fn look_at(h: &mut Harness<'_, Moonglow>, area: ResRef, at: Vec3) {
    let app = h.state_mut();
    app.settings.snapping.set_grid(None);
    app.area_views.get_mut(&area).unwrap().orbit =
        Some(mg_ui::area_view::Orbit { target: at, yaw: -2.2, pitch: 1.2, distance: 24.0 });
    settle(h);
}

/// The brush chosen (barrels, a 3 m circle, dense) and the view on `at`.
fn brush(h: &mut Harness<'_, Moonglow>, area: ResRef, at: Vec3) {
    let barrel = ResKey::parse("plc_barrel", ResType::UTP).unwrap();
    let app = h.state_mut();
    app.palette.tiles = false;
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.selected = Some(barrel);
    app.palette.chosen = Vec::new();
    app.paint = true;
    app.settings.paint = mg_ui::settings::PaintSettings {
        radius_cm: 300,
        density: 40,
        spacing_cm: 80,
        flow: 100,
        turn_spread: 0,
        ..Default::default()
    };
    look_at(h, area, at);
}

/// The ground point under `p`'s place on the screen.
fn ground_under(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) -> Vec3 {
    let at = screen(h, area, p);
    h.hover_at(at);
    h.run_steps(2);
    h.state().area_views[&area].pointer.expect("on the ground")
}

/// The view saved as `name`, with `MG_SHOT`.
fn shot(h: &mut Harness<'_, Moonglow>, name: &str) {
    if let Some(dir) = shot_dir(&format!("paint-off-walkable-{name}")) {
        h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
    }
}

/// A click at `p` (a point on the screen).
fn click(h: &mut Harness<'_, Moonglow>, p: egui::Pos2) {
    h.hover_at(p);
    h.run_steps(2);
    press(h, p, true, egui::Modifiers::NONE);
    press(h, p, false, egui::Modifiers::NONE);
    settle(h);
}

/// A click at `at` (a point of the area).
fn click_on(h: &mut Harness<'_, Moonglow>, area: ResRef, at: Vec3) {
    let p = screen(h, area, at);
    click(h, p);
}

/// A drag from `from` to `to` (points of the area).
fn drag_on(h: &mut Harness<'_, Moonglow>, area: ResRef, from: Vec3, to: Vec3) {
    let (a, b) = (screen(h, area, from), screen(h, area, to));
    drag(h, a, b);
}

/// A click of the brush at `at`, the picture after it as `name`.
fn dab(h: &mut Harness<'_, Moonglow>, area: ResRef, at: Vec3, name: &str) {
    let p = screen(h, area, at);
    click(h, p);
    shot(h, name);
}

/// A dab on a lake lays barrels on its drawn water (1 m down), where they
/// show, not on its walkmesh's bed 3.4 m down under the water.
#[test]
fn a_dab_on_water_lays_placeables_on_its_drawn_surface() {
    let Some((mut h, area)) = area_harness_on("paint-water", "ttr01", Some(WATER)) else {
        return;
    };
    // The point of the water at (15, 15): the brush is centered there.
    let center = Vec3::new(15.0, 15.0, -1.0);
    brush(&mut h, area, center);
    // (The position line shows the drawn water, where the brush lays.)
    let line = ground_under(&mut h, area, center);
    assert!((line.z + 1.0).abs() < 0.01, "the brush on the drawn water: {line}");
    dab(&mut h, area, center, "water");
    let laid = placeables(&mut h, area);
    assert!(laid.len() >= 5, "a dab on the water: {laid:?}");
    for p in &laid {
        assert!(p.truncate().distance(center.truncate()) <= 3.05, "{p} in the circle");
        assert!((p.z + 1.0).abs() < 0.01, "{p} on the drawn water");
    }
}

/// A dab on the street at the foot of a building's wall lays on the
/// street only: not on the building's block, which is not walked on, nor
/// on a face under the street.
#[test]
fn a_dab_at_the_foot_of_a_wall_keeps_to_the_street() {
    let Some((mut h, area)) = area_harness_on("paint-wall", "tcm02", Some(BUILDING)) else {
        return;
    };
    brush(&mut h, area, Vec3::new(17.0, 11.0, 5.0));
    let at = ground_under(&mut h, area, Vec3::new(17.0, 11.0, 5.0));
    assert!((at.z - 5.0).abs() < 0.01, "the street: {at}");
    dab(&mut h, area, at, "wall");
    let laid = placeables(&mut h, area);
    assert!(laid.len() >= 5, "{laid:?}");
    assert!(laid.iter().all(|p| (p.z - 5.0).abs() < 0.01), "on the street: {laid:?}");
}

/// On a lake's shore, a dab whose middle is on the water lays on the
/// water only (on its drawn surface), and one whose middle is on the grass
/// on the grass only.
#[test]
fn a_dab_on_the_shore_keeps_to_the_kind_under_its_middle() {
    let Some((mut h, area)) = area_harness_on("paint-shore", "ttr01", Some(WATER)) else {
        return;
    };
    brush(&mut h, area, Vec3::new(10.0, 15.0, -1.0));
    let (g, walk) = walk_ground(&h, area);
    let at = ground_under(&mut h, area, Vec3::new(11.0, 15.0, -1.0));
    dab(&mut h, area, at, "shore-water");
    let on_water = placeables(&mut h, area);
    assert!(on_water.len() >= 5, "{on_water:?}");
    for p in &on_water {
        assert!(on_kind(&g, &walk, *p, false), "{p}: on ground not walked on");
    }
    let at = ground_under(&mut h, area, Vec3::new(8.0, 15.0, 0.0));
    dab(&mut h, area, at, "shore-grass");
    let on_grass: Vec<Vec3> = placeables(&mut h, area).split_off(on_water.len());
    assert!(on_grass.len() >= 3, "{on_grass:?}");
    for p in &on_grass {
        assert!(on_kind(&g, &walk, *p, true), "{p}: on ground walked on");
    }
}

/// The position line at the bottom left over a lake: with nothing to
/// place, the ground under the pointer (the walkmesh, the lake's bed);
/// with a placeable about to be placed (a palette ghost, a paste), the
/// height that it would be placed at (the drawn water).
#[test]
fn the_position_line_shows_where_a_placeable_would_go() {
    let Some((mut h, area)) = area_harness_on("line-water", "ttr01", Some(WATER)) else {
        return;
    };
    look_at(&mut h, area, Vec3::new(18.0, 18.0, 0.0));
    let water = Vec3::new(15.0, 15.0, -1.0);
    let line = |h: &mut Harness<'_, Moonglow>| {
        let p = screen(h, area, water);
        h.hover_at(p);
        h.run_steps(3);
        h.state().area_views[&area].pointer.expect("over the area")
    };
    // Nothing to place: the walkmesh.
    let plain = line(&mut h);
    shot(&mut h, "line-plain");
    // A barrel from the palette: its ghost and the line on the water.
    h.state_mut().palette.selected = Some(ResKey::parse("plc_barrel", ResType::UTP).unwrap());
    h.run_steps(2);
    let ghost = line(&mut h);
    shot(&mut h, "line-ghost");
    let shown = h.state().area_views[&area].ghost_shown.as_ref().map(|o| o.position);
    assert!((plain.z + 3.4).abs() < 0.01, "nothing to place: the walkmesh: {plain}");
    assert!((ghost.z + 1.0).abs() < 0.01, "a placeable to place: the drawn water: {ghost}");
    assert!(shown.is_some_and(|p| (p.z - ghost.z).abs() < 0.01), "as the ghost: {shown:?}");
    assert!(ghost.truncate().distance(water.truncate()) < 0.05, "under the pointer: {ghost}");
    // Placed, the blueprint let go: the walkmesh again.
    click_on(&mut h, area, water);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(h.state().palette.selected.is_none(), "the blueprint let go");
    let after = line(&mut h);
    assert!((after.z + 3.4).abs() < 0.01, "nothing to place: {after}");
    // Copied and pasting: the drawn water.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    assert!(h.state().area_views[&area].pasting);
    let pasting = line(&mut h);
    assert!((pasting.z + 1.0).abs() < 0.01, "a placeable to paste: the drawn water: {pasting}");
}

/// A placeable put on a lake from the palette, pasted there and dragged
/// there stands on its drawn water; dragged back onto the grass, it
/// stands on the grass; raised and dropped (G), on the water again. A
/// creature put there stands on the walkmesh (the engine puts it on ground
/// it walks on).
#[test]
fn a_placeable_put_on_water_stands_on_its_drawn_surface() {
    let Some((mut h, area)) = area_harness_on("place-water", "ttr01", Some(WATER)) else {
        return;
    };
    look_at(&mut h, area, Vec3::new(18.0, 18.0, 0.0));
    let (g, _) = walk_ground(&h, area);
    let water = Vec3::new(15.0, 15.0, -1.0);
    // From the palette.
    h.state_mut().palette.selected = Some(ResKey::parse("plc_barrel", ResType::UTP).unwrap());
    h.run_steps(2);
    click_on(&mut h, area, water);
    let placed = placeables(&mut h, area);
    assert_eq!(placed.len(), 1);
    assert!((placed[0].z + 1.0).abs() < 0.01, "placed on the drawn water: {placed:?}");
    assert!(placed[0].truncate().distance(water.truncate()) < 0.2, "where clicked: {placed:?}");
    // Dragged onto the grass and back.
    let grass_xy = Vec2::new(25.0, 25.0);
    let grass = grass_xy.extend(g.height(grass_xy, 0.0).expect("grass"));
    drag_on(&mut h, area, placed[0] + Vec3::Z * 0.3, grass);
    let p = placeables(&mut h, area)[0];
    assert!((p.z - g.height(p.truncate(), 0.0).unwrap()).abs() < 0.01, "on the grass: {p}");
    drag_on(&mut h, area, p + Vec3::Z * 0.3, water);
    let p = placeables(&mut h, area)[0];
    assert!((p.z + 1.0).abs() < 0.01, "dragged onto the drawn water: {p}");
    // Copied and pasted beside it.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    {
        let p = screen(&h, area, water);
        h.hover_at(p);
    }
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    click_on(&mut h, area, Vec3::new(13.0, 16.0, -1.0));
    let both = placeables(&mut h, area);
    assert_eq!(both.len(), 2);
    assert!((both[1].z + 1.0).abs() < 0.01, "pasted on the drawn water: {both:?}");
    shot(&mut h, "place-water");
    // Raised 2 m (by hand), then dropped to the ground.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 1)];
    let raised = both[1] + Vec3::Z * 2.0;
    let git = ResKey::new(area, ResType::GIT);
    let raise = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("Placeable List", 1),
        label: "Z".into(),
        value: Some(mg_gff::Value::Float(raised.z)),
    };
    let cmd = mg_edit::Command::new("Raise", vec![raise]);
    h.state_mut().actions.push(mg_ui::Action::Apply(cmd));
    settle(&mut h);
    {
        let p = screen(&h, area, water);
        h.hover_at(p);
    }
    h.run_steps(1);
    h.key_press(egui::Key::G);
    settle(&mut h);
    let dropped = placeables(&mut h, area)[1];
    assert!((dropped.z + 1.0).abs() < 0.01, "dropped onto the drawn water: {dropped}");
    // A creature: on the walkmesh, under the water.
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.state_mut().palette.selected = Some(ResKey::parse("nw_bandit001", ResType::UTC).unwrap());
    h.run_steps(2);
    click_on(&mut h, area, Vec3::new(17.0, 13.0, -1.0));
    let creatures = objects(&mut h, area, "Creature List");
    assert_eq!(creatures.len(), 1, "{creatures:?}");
    assert!((creatures[0].z + 3.4).abs() < 0.01, "a creature on the walkmesh: {creatures:?}");
}

/// The area view's menu's Paste over a lake puts a placeable where
/// Ctrl+V and a click at the same point of the screen do: on the drawn
/// water under the pointer, not over the point of the bed seen through
/// it (CM-6).
#[test]
fn the_menu_s_paste_on_water_goes_where_the_key_s_does() {
    let Some((mut h, area)) = area_harness_on("menu-paste-water", "ttr01", Some(WATER)) else {
        return;
    };
    look_at(&mut h, area, Vec3::new(18.0, 18.0, 0.0));
    // A barrel on the lake, copied.
    h.state_mut().palette.selected = Some(ResKey::parse("plc_barrel", ResType::UTP).unwrap());
    h.run_steps(2);
    click_on(&mut h, area, Vec3::new(17.0, 17.0, -1.0));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    let at = screen(&h, area, Vec3::new(14.0, 14.0, -1.0));
    h.hover_at(at);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    // Ctrl+V and a click.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    click(&mut h, at);
    let key = placeables(&mut h, area)[1];
    // That copy deleted (the right click would select it), then the
    // menu's Paste at the same point of the screen.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 1)];
    h.hover_at(at);
    h.key_press(egui::Key::Delete);
    settle(&mut h);
    assert_eq!(placeables(&mut h, area).len(), 1);
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.state().area_views[&area].selection.is_empty(), "opened on the water");
    popup_item(&h, "Paste Ctrl+V").click();
    settle(&mut h);
    let all = placeables(&mut h, area);
    assert_eq!(all.len(), 2, "{all:?}");
    let menu = all[1];
    assert!((menu.z + 1.0).abs() < 0.01, "on the drawn water: {menu}");
    assert!(menu.distance(key) < 0.01, "the menu's {menu} where the key's is, {key}");
    shot(&mut h, "menu-paste-water");
}

#[test]
fn lights_over_water_follow_the_pointer_on_the_drawn_surface() {
    let Some((mut h, area)) = area_harness_on("lights-water", "ttr01", Some(WATER)) else {
        return;
    };
    look_at(&mut h, area, Vec3::new(18.0, 18.0, 0.0));
    let surface = Vec3::new(14.0, 14.0, -1.0);
    let at = screen(&h, area, surface);
    let open = |h: &mut Harness<'_, Moonglow>| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
        h.get_by_label_contains("Add Light Here").hover();
        h.run_steps(3);
    };
    open(&mut h);
    h.get_by_label("White").click();
    settle(&mut h);
    shot(&mut h, "light-over-water");
    // The ray meets the lake bed at a different X and Y, too.
    let expected = surface + 1.5 * Vec3::Z;
    let actual = placeables(&mut h, area)[0];
    assert!(actual.distance(expected) < 0.05, "menu light at {actual}, expected {expected}");
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    settle(&mut h);
    assert!(placeables(&mut h, area).is_empty());

    h.state_mut().palette.placing_light = Some(15112);
    click(&mut h, at);
    let actual = placeables(&mut h, area)[0];
    assert!(actual.distance(expected) < 0.05, "palette light at {actual}");
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    settle(&mut h);

    h.state_mut().settings.generated_lights = true;
    open(&mut h);
    h.get_by_label("Custom Light…").click();
    h.run_steps(3);
    let draft = h.state().light_draft.as_ref().unwrap();
    assert!(draft.at.unwrap().distance(surface) < 0.05, "draft at {:?}", draft.at);
}

/// A module whose area has [`NO_TILE`] at column 1, row 1.
fn holed(m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef) {
    let key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&key).unwrap().unwrap();
    let tiles = are.root.list_mut("Tile_List").unwrap();
    tiles[5].set("Tile_ID", mg_gff::Value::Int(NO_TILE));
    m.set_gff(key, &are).unwrap();
}

/// Over a tile with no walkmesh, where Aurora places nothing and a drag
/// takes an object to the area's corner, and the game keeps a placeable
/// as it is put: Moonglow puts one on the tile's floor (its height, 0
/// here) from the brush, the palette and a paste, and a drag leaves it at
/// its height where it is let go.
#[test]
fn over_a_tile_with_no_walkmesh_placeables_go_on_its_floor() {
    let Some((mut h, area)) = area_harness_with("place-hole", "ttr01", None, 4, None, &holed)
    else {
        return;
    };
    let (g, _) = walk_ground(&h, area);
    assert!(g.height(Vec2::new(15.0, 15.0), 0.0).is_none(), "no walkmesh at column 1, row 1");
    brush(&mut h, area, Vec3::new(15.0, 15.0, 0.0));
    let at = ground_under(&mut h, area, Vec3::new(15.0, 15.0, 0.0));
    assert!(at.z.abs() < 0.01, "the tile's floor: {at}");
    dab(&mut h, area, at, "hole");
    let laid = placeables(&mut h, area);
    assert!(laid.len() >= 5, "a dab over the hole: {laid:?}");
    assert!(laid.iter().all(|p| p.z.abs() < 0.01), "on the tile's floor: {laid:?}");
    let n = laid.len();
    // From the palette.
    h.state_mut().paint = false;
    h.run_steps(2);
    click_on(&mut h, area, Vec3::new(11.0, 18.5, 0.0));
    let placed = placeables(&mut h, area);
    assert_eq!(placed.len(), n + 1);
    assert!(placed[n].z.abs() < 0.01, "placed on the floor: {:?}", placed[n]);
    // A barrel on the grass dragged into the hole: where it is let go, at
    // its height (not to the area's corner, as Aurora takes it).
    h.state_mut().palette.selected = Some(ResKey::parse("plc_barrel", ResType::UTP).unwrap());
    h.run_steps(2);
    let grass_xy = Vec2::new(22.0, 22.0);
    let grass = grass_xy.extend(g.height(grass_xy, 0.0).expect("grass"));
    click_on(&mut h, area, grass);
    let before = placeables(&mut h, area)[n + 1];
    let to = Vec3::new(18.5, 11.5, 0.0);
    drag_on(&mut h, area, before + Vec3::Z * 0.3, to);
    let after = placeables(&mut h, area)[n + 1];
    assert!(after.truncate().distance(to.truncate()) < 1.0, "where let go: {after}");
    assert!((after.z - before.z).abs() < 0.01, "at its height: {before} {after}");
    // Pasted into the hole: on the floor.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Placeable, n + 1)];
    {
        let p = screen(&h, area, to);
        h.hover_at(p);
    }
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    click_on(&mut h, area, Vec3::new(12.0, 12.0, 0.0));
    let pasted = *placeables(&mut h, area).last().unwrap();
    assert!(pasted.truncate().distance(Vec2::new(12.0, 12.0)) < 0.5, "{pasted}");
    assert!((pasted.z - (after.z - g.height(grass_xy, 0.0).unwrap())).abs() < 0.01, "{pasted}");
    shot(&mut h, "hole-placed");
}
