//! Resize Area at the edges that include the south: what is in the area
//! keeps its place against its tiles, the doors on the west wall too.
//! (A builder's report: growing an interior southwards deleted a door in
//! its west wall. The area was turned to grow at the north and east,
//! which put the door on the east edge, where "outside" began.)

use crate::common::*;
use glam::Vec3;

/// Tile 7 of tic01 (a castle room) has a door hook on its west side; at
/// column 0, row 1 that is on the area's west edge, facing 90°.
const WEST_HOOK: Vec3 = Vec3::new(0.0, 15.03, 0.0);

/// The castle room at column 0, row 1, a door on its west hook, a chest
/// against the area's east edge and the module's start location at
/// (25, 5).
fn west_door(m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef) {
    use mg_module::instances::{Placement, Placing, instance};
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let bp = |name: &str, t: ResType| {
        let key = ResKey::parse(name, t).unwrap();
        mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap()
    };
    let at = |p: Vec3, rotation: f32| Placement { position: p.to_array(), rotation };
    let are_key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&are_key).unwrap().unwrap();
    let t = &mut are.root.list_mut("Tile_List").unwrap()[4];
    t.set("Tile_ID", mg_gff::Value::Int(7));
    t.set("Tile_Orientation", mg_gff::Value::Int(0));
    m.set_gff(are_key, &are).unwrap();
    let door = bp("nw_door_normal", ResType::UTD);
    let half = std::f32::consts::FRAC_PI_2;
    let door = instance(&placing, ResType::UTD, &door.root, at(WEST_HOOK, half), &[]).unwrap();
    let chest = bp("plc_chest1", ResType::UTP);
    let chest =
        instance(&placing, ResType::UTP, &chest.root, at(Vec3::new(40.0, 25.0, 0.0), 0.0), &[])
            .unwrap();
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    git.root.set("Door List", mg_gff::Value::List(vec![door]));
    git.root.set("Placeable List", mg_gff::Value::List(vec![chest]));
    m.set_gff(key, &git).unwrap();
    let key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut ifo = m.gff(&key).unwrap().unwrap();
    ifo.root.set("Mod_Entry_Area", mg_gff::Value::resref(area));
    for (l, v) in [("Mod_Entry_X", 25.0), ("Mod_Entry_Y", 5.0), ("Mod_Entry_Z", 0.0)] {
        ifo.root.set(l, mg_gff::Value::Float(v));
    }
    m.set_gff(key, &ifo).unwrap();
}

/// Where the module's start location is.
fn start(h: &mut Harness<'_, Moonglow>) -> (f32, f32) {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let ifo = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    (ifo.root.float("Mod_Entry_X").unwrap(), ifo.root.float("Mod_Entry_Y").unwrap())
}

/// Where the area's objects of GIT list `list` stand, and their facings.
fn placed(h: &mut Harness<'_, Moonglow>, area: ResRef, list: &str) -> Vec<(f32, f32, f32)> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let [xl, yl] = if list == "WaypointList" { ["XPosition", "YPosition"] } else { ["X", "Y"] };
    git.root
        .list(list)
        .unwrap_or(&[])
        .iter()
        .map(|s| (s.float(xl).unwrap(), s.float(yl).unwrap(), s.float("Bearing").unwrap_or(0.0)))
        .collect()
}

/// The camera above the area, looking down on all of it.
fn overview(h: &mut Harness<'_, Moonglow>, area: ResRef) {
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let model = view.model.as_ref().unwrap();
    let mut orbit = mg_ui::area_view::Orbit::overview(model);
    orbit.pitch = 1.45;
    view.orbit = Some(orbit);
    settle(h);
}

/// A picture of the window, with `MG_SHOT` set.
fn shot(h: &mut Harness<'_, Moonglow>, name: &str) {
    if std::env::var_os("MG_SHOT").is_some() {
        let dir = mg_testkit::output_dir("resize-area-south");
        h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
    }
}

/// Growing the castle area two rows at the south, at the edges east and
/// south and at south and west, keeps the door on its west wall's hook and
/// every other object and the module's start location, each two tiles
/// further north against the area's south-west corner, as its tiles are;
/// nothing is deleted, and the log says nothing of it. The camera moves
/// with the tiles, back on Undo and again on Redo.
#[test]
fn growing_at_the_south_keeps_the_west_wall_s_door() {
    let Some((mut h, area)) = area_harness_with("resize-south", "tic01", None, 4, None, &west_door)
    else {
        return;
    };
    overview(&mut h, area);
    shot(&mut h, "before");
    let doors = placed(&mut h, area, "Door List");
    let chests = placed(&mut h, area, "Placeable List");
    let waypoints = placed(&mut h, area, "WaypointList");
    assert_eq!(doors.len(), 1);
    let up =
        |v: &[(f32, f32, f32)]| v.iter().map(|&(x, y, b)| (x, y + 20.0, b)).collect::<Vec<_>>();
    for (edges, name) in [(2u8, "south-and-west"), (1, "east-and-south")] {
        let warnings = h.state().log.entries.len();
        let view_target = h.state().area_views[&area].orbit.as_ref().unwrap().target;
        menu(&h, "Edit").click();
        h.run_steps(2);
        h.get_by_label("Resize Area…").click();
        h.run_steps(2);
        let d = h.state_mut().resize_area.as_mut().expect("the window is open");
        (d.columns, d.rows, d.edges) = (4, 6, edges);
        h.run_steps(1);
        h.get_by_label("OK").click();
        settle(&mut h);
        // The camera stays over the same tiles (seen from where it was, the
        // area's tiles had seemed to move north as it grew at the south).
        shot(&mut h, &format!("{name}-same-view"));
        let target = h.state().area_views[&area].orbit.as_ref().unwrap().target;
        overview(&mut h, area);
        shot(&mut h, name);
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        assert_eq!((model.width, model.height), (4, 6));
        assert_eq!(placed(&mut h, area, "Door List"), up(&doors), "{name}: the door kept");
        assert_eq!(placed(&mut h, area, "Placeable List"), up(&chests), "{name}: the chest");
        assert_eq!(placed(&mut h, area, "WaypointList"), up(&waypoints), "{name}: waypoints");
        assert_eq!(start(&mut h), (25.0, 25.0), "{name}: the start location");
        assert_eq!(target, view_target + Vec3::new(0.0, 20.0, 0.0), "{name}: the view");
        let said = &h.state().log.entries[warnings..];
        assert!(!said.iter().any(|(_, s)| s.contains("deleted")), "{name}: {said:?}");
        // The castle room two rows further north, its door on its hook.
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        let tile = &are.root.list("Tile_List").unwrap()[3 * 4];
        assert_eq!(tile.integer("Tile_ID"), Some(7), "{name}: the room at (0, 3)");
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        let hook = model.hook_near(WEST_HOOK + Vec3::new(0.0, 20.0, 0.0), 0.1);
        assert!(hook.is_some(), "{name}: the room's west hook under the door");
        // Undo takes the tiles back south and the camera with them, Redo
        // brings both again: what is on the screen stays there.
        let target = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().target;
        let seen = target(&h);
        let north = Vec3::new(0.0, 20.0, 0.0);
        for (action, by) in [(mg_ui::Action::Undo, -north), (mg_ui::Action::Redo, Vec3::ZERO)] {
            h.state_mut().actions.push(action.clone());
            settle(&mut h);
            assert_eq!(target(&h), seen + by, "{name}: the view after {action:?}");
        }
        assert_eq!(start(&mut h), (25.0, 25.0), "{name}: redone");
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
        assert_eq!(placed(&mut h, area, "Door List"), doors, "{name}: undone");
        assert_eq!(target(&h), seen - north, "{name}: the view undone");
    }
}
