//! Shift Height (builder Lokey's request; the owner's ruling "Tile
//! heights: B"): the tile menu's and Edit menu's command, its window
//! (By so many steps; Tiles: Selected or All), one step of Undo, and what
//! stands on the tiles moved with them.

use glam::Vec3;
use mg_ui::area_reshape::ShiftDraft;

use crate::common::*;

/// The area's tiles' heights.
fn heights(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<i64> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
    let list = are.root.list("Tile_List").unwrap();
    list.iter().map(|t| t.integer("Tile_Height").unwrap_or(0)).collect()
}

/// The area's waypoints' heights.
fn waypoint_z(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<f32> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    git.root.list("WaypointList").unwrap().iter().map(|w| w.float("ZPosition").unwrap()).collect()
}

/// A right click at `at`: the menu there opened.
fn right_click_at(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    for pressed in [true, false] {
        let (button, modifiers) = (egui::PointerButton::Secondary, Default::default());
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(2);
}

/// The window, as it is open.
fn draft<'a>(h: &'a mut Harness<'_, Moonglow>) -> &'a mut ShiftDraft {
    h.state_mut().shift_height.as_mut().expect("Shift Height is open")
}

/// The area's tileset's height step.
fn step(h: &Harness<'_, Moonglow>) -> f32 {
    let set = h.state().tileset(ResRef::from_str("ttr01").unwrap()).expect("ttr01");
    set.general.transition
}

/// From the tile menu on a selected tile: the window opens on the
/// selection (Selected chosen), and OK raises those tiles alone, two
/// steps each from its own height, and the waypoint standing on one of
/// them, as one step that one Undo takes back whole; the log (and the
/// status line) says the selection's border is left with steps. Tile Properties, open
/// on the tile, reads its new height.
#[test]
fn shift_height_from_the_tile_menu_on_the_selection() {
    let Some((mut h, area)) = area_harness("shift-height-menu") else { return };
    let step = step(&h);
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    // Tile (2, 2), where the first waypoint stands (20, 20), and (1, 2).
    let at = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = vec![(2, 2), (1, 2)];
    h.run_steps(2);
    let before = (heights(&mut h, area), waypoint_z(&mut h, area));
    let depth = h.state().ws.as_ref().unwrap().undo_depth();
    right_click_at(&mut h, at);
    popup_item(&h, "Shift Height…").click();
    settle(&mut h);
    {
        let d = draft(&mut h);
        assert_eq!((d.area, d.cells.clone(), d.selected), (area, vec![(2, 2), (1, 2)], true));
        d.by = 2;
    }
    h.run_steps(1);
    h.get_by_label("OK").click();
    settle(&mut h);
    assert!(h.state().shift_height.is_none(), "closed");
    let mut want = before.0.clone();
    for i in [10, 9] {
        want[i] += 2;
    }
    assert_eq!(heights(&mut h, area), want);
    assert_eq!(waypoint_z(&mut h, area), [before.1[0] + 2.0 * step, before.1[1]]);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), depth + 1, "one step");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Shift Height"));
    let notice = h.state().log.entries.last().map(|e| e.1.clone()).unwrap_or_default();
    assert!(notice.contains("Steps (gaps) are left at the selection's border"), "{notice}");
    // Tile Properties on the tiles: their height, as they stand now.
    right_click_at(&mut h, at);
    popup_item(&h, "Tile Properties").click();
    settle(&mut h);
    assert_eq!(h.state().tile_props.as_ref().and_then(|p| p.height), Some(want[10] as i32));
    // One Undo: tiles and waypoint as they were.
    h.state_mut().tile_props = None;
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!((heights(&mut h, area), waypoint_z(&mut h, area)), before);
}

/// From the Edit menu: with nothing selected, All is the only choice and
/// every tile goes down a step with both waypoints; a shift past the
/// heights Moonglow reads is refused in the window, which stays open
/// saying which tile and why, with nothing written; with tiles selected,
/// the window opens on them, and All still takes every tile.
#[test]
fn shift_height_from_the_edit_menu_all_tiles_and_refused() {
    let Some((mut h, area)) = area_ui_harness("shift-height-edit") else { return };
    let step = step(&h);
    let before = (heights(&mut h, area), waypoint_z(&mut h, area));
    let open = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("Edit").click();
        h.run_steps(2);
        h.get_by_label("Shift Height…").click();
        settle(h);
    };
    open(&mut h);
    {
        let d = draft(&mut h);
        assert!(d.cells.is_empty() && !d.selected, "All, with nothing selected");
        d.by = -1;
    }
    h.run_steps(1);
    assert!(h.get_by_label("Selected").accesskit_node().is_disabled(), "Selected can't be chosen");
    h.get_by_label("OK").click();
    settle(&mut h);
    let down: Vec<i64> = before.0.iter().map(|v| v - 1).collect();
    assert_eq!(heights(&mut h, area), down);
    assert_eq!(waypoint_z(&mut h, area), before.1.iter().map(|z| z - step).collect::<Vec<_>>());
    let notice = h.state().log.entries.last().map(|e| e.1.clone()).unwrap_or_default();
    assert!(notice.contains("all 16 tiles of the area lowered 1 step"), "{notice}");
    // Past the limit: refused, said, nothing written, the window open.
    let depth = h.state().ws.as_ref().unwrap().undo_depth();
    open(&mut h);
    draft(&mut h).by = 2000;
    h.run_steps(1);
    h.get_by_label("OK").click();
    settle(&mut h);
    let why = draft(&mut h).refused.clone().expect("refused");
    assert!(why.contains("Tile (0, 0) (and 15 other tiles) would stand at 1999 steps"), "{why}");
    assert!(h.query_by_label_contains("past the ±1024 Moonglow reads").is_some(), "shown");
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), depth, "nothing written");
    assert_eq!(heights(&mut h, area), down);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().shift_height.is_none());
    // With tiles selected in Select Tiles: Selected, and All taken too.
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = vec![(0, 0)];
    h.run_steps(2);
    open(&mut h);
    assert_eq!((draft(&mut h).cells.clone(), draft(&mut h).selected), (vec![(0, 0)], true));
    h.get_by_label("All").click();
    h.run_steps(1);
    draft(&mut h).by = 1;
    h.run_steps(1);
    h.get_by_label("OK").click();
    settle(&mut h);
    assert_eq!((heights(&mut h, area), waypoint_z(&mut h, area)), before, "all back up");
}

/// The area view with its Tile Border on, before and after a whole-area
/// shift (`MG_SHIFT_BY`, 3 and -3 by default), looking north past the
/// area's north edge from above its south-west: does the border follow
/// the area? `MG_TILESET` (ttr01). Writes
/// `target/test-output/screens/shift-height-<tileset>-<by>.png` (0: before);
/// run by hand.
#[test]
#[ignore]
fn look_shift_height_border() {
    let tileset = std::env::var("MG_TILESET").unwrap_or_else(|_| "ttr01".into());
    let shifts: Vec<i32> = std::env::var("MG_SHIFT_BY")
        .unwrap_or_else(|_| "3,-3".into())
        .split(',')
        .filter_map(|v| v.trim().parse().ok())
        .collect();
    let Some((mut h, area)) = area_harness_on("shift-height-look", &tileset, None) else { return };
    h.set_size(egui::vec2(1400.0, 900.0));
    h.state_mut().set_game_shaders(true);
    h.state_mut().settings.tile_border = true;
    let step = {
        let set = h.state().tileset(ResRef::from_str(&tileset).unwrap()).expect("the tileset");
        set.general.transition
    };
    let out = mg_testkit::scratch_dir("screens-shift-height").parent().unwrap().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    for by in std::iter::once(0).chain(shifts) {
        if by != 0 {
            mg_ui::area_reshape::open_shift(h.state_mut(), area, Vec::new());
            draft(&mut h).by = by;
            settle(&mut h);
            let ok: Vec<_> = h.query_all_by_label("OK").map(|n| n.rect()).collect();
            assert!(!ok.is_empty(), "Shift Height's OK");
            click_pos(&h, ok[ok.len() - 1].center());
            settle(&mut h);
            assert!(h.state().shift_height.is_none(), "shifted {by}");
        }
        {
            let z = by as f32 * step;
            let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
            (o.target, o.yaw, o.pitch, o.distance) =
                (Vec3::new(20.0, 34.0, z), -std::f32::consts::FRAC_PI_2, 0.45, 42.0);
        }
        for _ in 0..200 {
            h.run_steps(1);
            let r = &h.state().viewport.as_ref().unwrap().renderer;
            if r.drawn.game_pending == 0 && r.drawn.textures_pending == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(4);
        let name = format!("shift-height-{tileset}-{by}.png");
        h.render().expect("render").save(out.join(name)).unwrap();
        if by != 0 {
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
            settle(&mut h);
        }
    }
}

/// Keep connections (builder request BR94; the owner's rulings KC-1 A to
/// KC-3 A and OB-1 C): off by default, a check box under Tiles that only
/// Selected takes; checked, it is kept in the settings (and into the next
/// run). OK on one tile raised a step raises it and the eight tiles
/// around become slopes up to it, as the window says before OK and the
/// log after, one step of Undo; the waypoint on the tile goes a step up,
/// the one on a slope around ends on the new ground under it (its
/// tile's lowest corner stays at 0, but the ground there rose), and the one
/// farther away stays. A shift below height 0 is refused in the window,
/// OK can't be pressed and nothing is written.
#[test]
fn keep_connections_raises_the_tiles_around() {
    let prepare = hills(&[], &[[25.0, 25.0], [18.0, 18.0], [5.0, 5.0]]);
    let Some((mut h, area)) =
        area_ui_harness_with("shift-height-keep", "ttr01", None, 6, None, &prepare)
    else {
        return;
    };
    let step = step(&h);
    assert!(!h.state().settings.keep_connections, "off at first");
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = vec![(2, 2)];
    h.run_steps(2);
    let open = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("Edit").click();
        h.run_steps(2);
        h.get_by_label("Shift Height…").click();
        settle(h);
    };
    open(&mut h);
    assert!(!draft(&mut h).keep);
    h.get_by_label("Keep connections").click();
    settle(&mut h);
    assert!(draft(&mut h).keep && h.state().settings.keep_connections, "kept in the settings");
    assert!(h.query_by_label("8 tiles around change").is_some(), "{:?}", draft(&mut h).preview);
    let before = (tile_heights(&mut h, area), waypoints(&mut h, area));
    let tile = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[2 * 6 + 2].clone()
    };
    let was = tile(&mut h);
    let depth = h.state().ws.as_ref().unwrap().undo_depth();
    h.get_by_label("OK").click();
    settle(&mut h);
    assert!(h.state().shift_height.is_none(), "closed");
    // The tile raised keeps its own tile, turn, lights and look.
    let mut want = was.clone();
    let up = was.integer("Tile_Height").unwrap() + 1;
    want.set("Tile_Height", mg_gff::Value::Int(up as i32));
    assert_eq!(tile(&mut h), want);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), depth + 1, "one step");
    let notice = h.state().log.entries.last().map(|e| e.1.clone()).unwrap_or_default();
    assert!(
        notice.contains(
            "Shift Height: 1 selected tile raised 1 step, with what stands on them; 8 tiles \
             around changed to keep the ground joined."
        ),
        "{notice}"
    );
    let now = waypoints(&mut h, area);
    assert!((now[0].z - (before.1[0].z + step)).abs() < 1e-3, "a step up: {:?}", now[0]);
    let slope = ground_at(&h, area, now[1]);
    assert!((now[1].z - slope).abs() < 1e-3, "on the slope: {} against {slope}", now[1].z);
    // (Its tile's lowest corner stayed at 0: it moved with the ground, as
    // ttr01's bank there rose, not with the tile's own height.)
    assert!(now[1].z > before.1[1].z + 0.1, "{:?} from {:?}", now[1], before.1[1]);
    assert_eq!(now[2], before.1[2], "a tile that did not change");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!((tile_heights(&mut h, area), waypoints(&mut h, area)), before, "one Undo");
    // Open again: still checked. Below 0: refused before OK.
    open(&mut h);
    assert!(draft(&mut h).keep, "remembered");
    draft(&mut h).by = -1;
    settle(&mut h);
    assert!(
        h.query_by_label_contains("Refused: a corner would go below height 0").is_some(),
        "{:?}",
        draft(&mut h).preview
    );
    assert!(h.get_by_label("OK").accesskit_node().is_disabled());
    // All: the box can't be checked.
    h.get_by_label("All").click();
    settle(&mut h);
    assert!(h.get_by_label("Keep connections").accesskit_node().is_disabled());
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert_eq!(tile_heights(&mut h, area), before.0, "nothing written");
    // Saved and read again as the desktop app does.
    let saved = h.state().settings.saved_text();
    assert!(saved.contains("keep_connections:true"), "{saved}");
    let file = mg_testkit::scratch_dir("ui-keep-connections").join("app.ron");
    let map: std::collections::HashMap<String, String> =
        [("moonglow-settings".to_string(), saved)].into_iter().collect();
    std::fs::write(&file, ron::to_string(&map).unwrap()).unwrap();
    let read = mg_ui::Settings::read_eframe(&file, "moonglow-settings");
    assert!(read.settings.keep_connections && read.unread.is_empty());
}
