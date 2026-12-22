//! Flatten Tiles (builder request BR93; `docs/tile-heights-proposal.md`,
//! the owner's rulings FL-1 B, FL-2 B, FL-3 A and OB-1 C): the Edit
//! menu's and the tile menu's command, its window (the median filled in,
//! the counts, the preview), one step of Undo, the tiles kept and why,
//! and what stands on the tiles moved with the ground under it.

use glam::Vec3;
use mg_ui::tile_heights::FlattenDraft;

use crate::common::*;

/// The area's corners as its tiles make them.
fn lattice(h: &mut Harness<'_, Moonglow>, area: ResRef) -> mg_tiles::Lattice {
    let set = h.state().tileset(ResRef::from_str("ttr01").unwrap()).expect("ttr01");
    let index = mg_tiles::TileIndex::new(&set);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
    mg_area::terrain::grid(&are.root, &index).expect("the area's grid").lattice
}

/// The window, as it is open.
fn draft<'a>(h: &'a mut Harness<'_, Moonglow>) -> &'a mut FlattenDraft {
    h.state_mut().flatten.as_mut().expect("Flatten Tiles is open")
}

/// The last line of the log.
fn last_log(h: &Harness<'_, Moonglow>) -> String {
    h.state().log.entries.last().map(|e| e.1.clone()).unwrap_or_default()
}

/// The undo depth now.
fn depth(h: &Harness<'_, Moonglow>) -> usize {
    h.state().ws.as_ref().unwrap().undo_depth()
}

/// From the Edit menu, on a hill (a corner raised twice): with no tile
/// selected the command can't be chosen; with four selected around the
/// hilltop the window opens at their median height (1), shows that all
/// four are flattened and four tiles change, and OK makes them one flat
/// block at height 1, the corners outside where they were, as one step
/// of Undo. The waypoint on the slope ends on the new ground under it
/// (it moves by the change of the walkmesh there, not of the tile's
/// height, which stays 1); those on tiles that did not change stay. One
/// Undo takes the tiles and the waypoint back.
#[test]
fn flatten_tiles_from_the_edit_menu() {
    let prepare = hills(&[(3, 3), (3, 3)], &[[27.0, 27.0], [5.0, 5.0], [45.0, 45.0]]);
    let Some((mut h, area)) =
        area_ui_harness_with("flatten-tiles-edit", "ttr01", None, 6, None, &prepare)
    else {
        return;
    };
    let before = (lattice(&mut h, area), waypoints(&mut h, area));
    assert_eq!(before.0.corner(3, 3).height, 2, "the hill");
    // Nothing selected: not offered.
    open_menu_submenu(&mut h, "Edit", "Tile Heights");
    let command = h.get_by_label("Flatten Tiles…");
    assert!(command.accesskit_node().is_disabled());
    assert!(command.accesskit_node().description().is_some());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    let cells = vec![(2, 2), (3, 2), (2, 3), (3, 3)];
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.tile_selection = cells.clone();
    // Other tiles can be shown over a selection. The commands that
    // cannot change them should say why before the builder tries.
    let real = mg_ui::swaps::Swap { id: 0, turn: 0, height: 0 };
    view.swaps.set(0, real, mg_ui::swaps::Swap { turn: 1, ..real });
    settle(&mut h);
    open_menu_submenu(&mut h, "Edit", "Tile Heights");
    let rect = h.get_by_label("Flatten Tiles…").rect();
    let tip = tip_at(&mut h, rect);
    if let Some(dir) = shot_dir("flatten-disabled") {
        mg_testkit::gpu::hold();
        h.render().unwrap().save(dir.join("menu.png")).unwrap();
    }
    let command = h.get_by_label("Flatten Tiles…");
    assert!(command.accesskit_node().is_disabled());
    assert_eq!(command.accesskit_node().description(), tip);
    assert_eq!(tip.as_deref(), Some(mg_ui::swaps::HELD));
    use mg_ui::commands::Id;
    for id in [Id::FlattenTiles, Id::FillTiles, Id::FillWithCopied] {
        assert_eq!(id.why_disabled(h.state()), mg_ui::swaps::HELD, "{id:?}");
    }
    h.key_press(egui::Key::Escape);
    h.state_mut().area_views.get_mut(&area).unwrap().swaps.show(false);
    settle(&mut h);
    assert_eq!(Id::FlattenTiles.why_disabled(h.state()), "");
    h.state_mut().area_views.get_mut(&area).unwrap().swaps.clear();
    menu_sub_command(&mut h, "Edit", "Tile Heights", "Flatten Tiles…");
    {
        let d = draft(&mut h);
        assert_eq!((d.area, d.cells.clone(), d.height), (area, cells.clone(), 1), "the median");
        let p = d.preview.as_ref().expect("the preview");
        assert_eq!((p.done, p.kept, p.changed.len(), p.blocked.len()), (4, 0, 4, 0));
    }
    assert!(h.query_by_label("4 selected: 4 flattened; 4 tiles change").is_some());
    let was = depth(&h);
    h.get_by_label("OK").click();
    settle(&mut h);
    assert!(h.state().flatten.is_none(), "closed");
    assert_eq!(depth(&h), was + 1, "one step");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Flatten Tiles"));
    let l = lattice(&mut h, area);
    for y in 0..=6 {
        for x in 0..=6 {
            let inside = (2..=4).contains(&x) && (2..=4).contains(&y);
            let want = if inside { 1 } else { before.0.corner(x, y).height };
            assert_eq!(l.corner(x, y).height, want, "({x}, {y})");
        }
    }
    let log = last_log(&h);
    assert!(log.contains("Flatten Tiles: 4 of 4 selected tiles at height 1"), "{log}");
    let now = waypoints(&mut h, area);
    let ground = ground_at(&h, area, now[0]);
    assert!((now[0].z - ground).abs() < 1e-3, "on the new ground: {} against {ground}", now[0].z);
    assert!(now[0].z < before.1[0].z - 0.5, "down the hill: {} from {}", now[0].z, before.1[0].z);
    assert_eq!(&now[1..], &before.1[1..], "the tiles that did not change keep theirs");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!((lattice(&mut h, area), waypoints(&mut h, area)), before, "one Undo: all back");
}

/// Tiles in the way are kept (FL-2 B): on a hill three steps high, of a
/// flat tile and a tile on the hill's foot, both to height 1, the first
/// is flattened and the second kept, as the window says before OK and
/// the log and the view's notice after, with the tile in the way
/// flashing red; a height at which nothing can be flattened can't be
/// chosen.
#[test]
fn flatten_tiles_keeps_what_is_in_the_way() {
    let prepare = hills(&[(4, 4), (4, 4), (4, 4)], &[[5.0, 5.0]]);
    let Some((mut h, area)) =
        area_ui_harness_with("flatten-tiles-kept", "ttr01", None, 8, None, &prepare)
    else {
        return;
    };
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    mg_ui::tile_heights::open_flatten(h.state_mut(), area, vec![(0, 0), (2, 2)]);
    settle(&mut h);
    assert_eq!(draft(&mut h).height, 0, "of 0 and 1, as many corners each way: the lower");
    draft(&mut h).height = 1;
    settle(&mut h);
    let want = "2 selected: 1 flattened, 1 kept (a corner of the tiles around is 2 steps \
                higher); 4 tiles change";
    assert!(h.query_by_label(want).is_some(), "{:?}", draft(&mut h).preview);
    assert_eq!(draft(&mut h).preview.as_ref().unwrap().blocked, [(3, 3)]);
    let before = waypoints(&mut h, area);
    h.get_by_label("OK").click();
    settle(&mut h);
    let log = last_log(&h);
    assert!(
        log.contains(
            "Flatten Tiles: 1 of 2 selected tiles at height 1, with what stands on them; 1 kept \
             (a corner of the tiles around is 2 steps higher)"
        ),
        "{log}"
    );
    let view = &h.state().area_views[&area];
    assert_eq!(view.refused.as_ref().map(|r| r.0.clone()), Some(vec![(3, 3)]), "flashing");
    let l = lattice(&mut h, area);
    assert_eq!((l.corner(0, 0).height, l.corner(3, 3).height), (1, 2));
    let now = waypoints(&mut h, area);
    assert!((now[0].z - ground_at(&h, area, now[0])).abs() < 1e-3);
    assert!(now[0].z > before[0].z, "a step up with its tile");
    // Nothing can be flattened: OK can't be pressed.
    mg_ui::tile_heights::open_flatten(h.state_mut(), area, vec![(2, 2)]);
    settle(&mut h);
    draft(&mut h).height = 0;
    settle(&mut h);
    let p = draft(&mut h).preview.clone().unwrap();
    assert_eq!((p.done, p.kept), (0, 1));
    assert!(h.get_by_label("OK").accesskit_node().is_disabled());
}

/// From the tile menu (a right click on a selected tile, in the area's
/// view): Flatten Tiles… under Shift Height… opens the window on the
/// selection.
#[test]
fn flatten_tiles_from_the_tile_menu() {
    let prepare = hills(&[(2, 2)], &[[5.0, 5.0]]);
    let Some((mut h, area)) =
        area_harness_with("flatten-tiles-menu", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    area_click(&mut h, "Select Tiles");
    settle(&mut h);
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = vec![(1, 1), (2, 1)];
    h.run_steps(2);
    for pressed in [true, false] {
        let (button, modifiers) = (egui::PointerButton::Secondary, Default::default());
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(2);
    popup_item(&h, "Flatten Tiles…").click();
    settle(&mut h);
    assert_eq!(draft(&mut h).cells, [(1, 1), (2, 1)]);
}

/// Pictures of the height commands, before and after, on ttr01 and a
/// second tileset (`MG_TILESET`, tts02): Shift Height by 1 on a 2 × 2
/// selection without and with Keep connections, Flatten Tiles on an
/// uneven group, a tile kept (the window open, its preview in the view),
/// and waypoints on the slopes after. Writes `target/br93/<tileset>-*.png`;
/// run by hand (`--ignored`). The pictures are made from the game's tiles
/// and are not committed.
#[test]
#[ignore]
fn look_tile_heights() {
    let second = std::env::var("MG_TILESET").unwrap_or_else(|_| "tts02".into());
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/br93");
    std::fs::create_dir_all(&out).unwrap();
    for tileset in ["ttr01", second.as_str()] {
        let waypoints = &[[25.0, 25.0], [35.0, 35.0], [28.0, 33.0], [38.0, 22.0], [22.0, 38.0]];
        let prepare = hills(&[(3, 3), (3, 3), (3, 3)], waypoints);
        let name = format!("br93-look-{tileset}");
        let Some((mut h, area)) = area_harness_with(&name, tileset, None, 8, None, &prepare) else {
            return;
        };
        h.set_size(egui::vec2(1400.0, 900.0));
        let shot = |h: &mut Harness<'_, Moonglow>, what: &str| {
            {
                let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
                (o.target, o.yaw, o.pitch, o.distance) =
                    (Vec3::new(40.0, 40.0, 5.0), -2.3, 0.75, 70.0);
            }
            settle(h);
            for _ in 0..200 {
                h.run_steps(1);
                let r = &h.state().viewport.as_ref().unwrap().renderer;
                if r.drawn.game_pending == 0 && r.drawn.textures_pending == 0 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            h.run_steps(4);
            h.render().expect("render").save(out.join(format!("{tileset}-{what}.png"))).unwrap();
        };
        let undo = |h: &mut Harness<'_, Moonglow>| {
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
            settle(h);
        };
        area_click(&mut h, "Select Tiles");
        settle(&mut h);
        let block = vec![(5, 1), (6, 1), (5, 2), (6, 2)];
        h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = block.clone();
        shot(&mut h, "0-before");
        // Shift Height by 1, without and with Keep connections.
        for keep in [false, true] {
            mg_ui::area_reshape::open_shift(h.state_mut(), area, block.clone());
            h.state_mut().shift_height.as_mut().unwrap().keep = keep;
            h.state_mut().shift_height.as_mut().unwrap().by = 1;
            settle(&mut h);
            if keep {
                shot(&mut h, "2-keep-connections-preview");
            }
            let ok: Vec<_> = h.query_all_by_label("OK").map(|n| n.rect()).collect();
            click_pos(&h, ok[ok.len() - 1].center());
            settle(&mut h);
            assert!(h.state().shift_height.is_none(), "shifted, keep {keep}");
            shot(&mut h, if keep { "3-keep-connections" } else { "1-shift-selected" });
            undo(&mut h);
        }
        // Flatten the hill's top and its slopes: the waypoints follow.
        let hill = vec![(2, 2), (3, 2), (2, 3), (3, 3)];
        h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = hill.clone();
        mg_ui::tile_heights::open_flatten(h.state_mut(), area, hill.clone());
        settle(&mut h);
        shot(&mut h, "4-flatten-preview");
        let ok: Vec<_> = h.query_all_by_label("OK").map(|n| n.rect()).collect();
        click_pos(&h, ok[ok.len() - 1].center());
        settle(&mut h);
        shot(&mut h, "5-flattened-waypoints");
        undo(&mut h);
        // A tile kept: at 2, the ground around a far tile is in the way.
        let some = vec![(2, 2), (3, 2), (2, 3), (3, 3), (6, 6)];
        h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = some.clone();
        mg_ui::tile_heights::open_flatten(h.state_mut(), area, some);
        h.state_mut().flatten.as_mut().unwrap().height = 2;
        settle(&mut h);
        shot(&mut h, "6-blocked-preview");
        let ok: Vec<_> = h.query_all_by_label("OK").map(|n| n.rect()).collect();
        click_pos(&h, ok[ok.len() - 1].center());
        settle(&mut h);
        let log = h.state().log.entries.last().map(|e| e.1.clone()).unwrap_or_default();
        eprintln!("{tileset}: {log}");
        shot(&mut h, "7-blocked-after");
    }
}
