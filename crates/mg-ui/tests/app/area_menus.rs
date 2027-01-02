//! The area view's right-click menus in the groups every menu has
//! (`docs/style-guide.md`, Context Menus; `mg_uikit::menu_groups`): the
//! order of their rows for each thing a menu is opened on, the rows that
//! cannot apply left out, Cut, Copy and Paste, and the tile's submenu.

use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind;

/// Opens the area view's menu at `p` (a right click, the pointer there).
fn right_click(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) {
    let at = screen(h, area, p);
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
}

/// Closes the menus open.
fn close(h: &mut Harness<'_, Moonglow>) {
    for _ in 0..2 {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
}

/// The area harness with a chest at 12, 30, a door at 30, 30 and a
/// badger at 28, 10 placed (each the first of its list), beside its two
/// waypoints at 20, 20 and 30, 20.
fn placed_harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    use mg_module::instances::{Placement, Placing, instance};
    let (mut h, area) = area_harness(name)?;
    let git = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut edits = Vec::new();
        for (name, t, x, y) in [
            ("plc_chest1", ResType::UTP, 12.0, 30.0),
            ("nw_door_normal", ResType::UTD, 30.0, 30.0),
            ("nw_badger", ResType::UTC, 28.0, 10.0),
        ] {
            let at = Placement { position: [x, y, 0.0], rotation: 0.0 };
            let item = instance(&placing, t, &read(name, t), at, &[]).unwrap();
            let (list, _) = mg_module::instances::git_list(t).unwrap();
            edits.push(mg_edit::Edit::InsertItem {
                key: git,
                path: mg_edit::GffPath::root(),
                list: list.into(),
                index: 0,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    settle(&mut h);
    Some((h, area))
}

/// The rows of the area view's menu, group by group in the one order
/// (Open, Edit, Kind, Clipboard, New, View, Export, Plugins, Delete,
/// Properties), for one placeable, one door, one creature, several
/// objects, the ground with nothing selected, and the ground with a
/// selection (the tile's rows in a submenu named for the tile, CM-9);
/// what cannot apply left out (CM-4: Arrange with one object, Preview of
/// a waypoint, Find in Palette with several).
#[test]
fn the_area_menu_s_rows_are_in_the_groups_order() {
    let Some((mut h, area)) = placed_harness("menu-groups") else { return };
    // (The rows, and what the right click selected: Escape lets it go.)
    let menu_on = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        right_click(h, area, p);
        let items = menu_items(h, "Set Start Location Here");
        let selected = h.state().area_views[&area].selection.clone();
        close(h);
        (items, selected)
    };
    // (Rows every object's menu has: the clipboard's, then where it was
    // opened, then Reuse, Delete.)
    let clipboard = ["Cut Ctrl+X", "Copy Ctrl+C", "Paste Ctrl+V"];
    let here = ["Add Light Here", "Set Start Location Here", "Test"];
    let rows = |groups: &[&[&str]]| -> Vec<String> {
        groups.iter().flat_map(|g| g.iter().map(|r| r.to_string())).collect()
    };
    // One placeable (the chest).
    let (chest, on) = menu_on(&mut h, Vec3::new(12.0, 30.0, 0.3));
    assert_eq!(on, [(ObjectKind::Placeable, 0)]);
    let open = ["Preview", "Inventory", "Find in Palette", "Focus Selection F"];
    let edit = ["Adjust Location…", "Position", "Lock"];
    let kind = ["Make Static", "Initial State", "Setup Store…", "Add Popup Text…"];
    let end = ["Reuse", "Delete Delete", "Variables…", "Properties"];
    assert_eq!(chest, rows(&[&open, &edit, &kind, &clipboard, &here, &end]));
    assert!(!chest.contains(&"Arrange".to_string()), "one object: no Arrange");
    // One door.
    let (door, on) = menu_on(&mut h, Vec3::new(30.0, 30.0, 1.0));
    assert_eq!(on, [(ObjectKind::Door, 0)]);
    let open = ["Preview", "Find in Palette", "Go to What Leads Here", "Focus Selection F"];
    let kind = ["Reverse Door", "Initial State"];
    assert_eq!(door, rows(&[&open, &edit, &kind, &clipboard, &here, &end]));
    // One creature.
    let (badger, on) = menu_on(&mut h, Vec3::new(28.0, 10.0, 0.3));
    assert_eq!(on, [(ObjectKind::Creature, 0)]);
    let open = ["Preview", "Inventory", "Find in Palette", "Focus Selection F"];
    let kind = ["Levelup Wizard…", "Setup Store…"];
    let here = ["Add Light Here", "Create Waypoint", "Set Start Location Here", "Test"];
    assert_eq!(badger, rows(&[&open, &edit, &kind, &clipboard, &here, &end]));
    // Both waypoints: Arrange; no Preview (a waypoint has no model), no
    // Find in Palette or Variables… (one at a time).
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    h.run_steps(2);
    let (several, _) = menu_on(&mut h, Vec3::new(20.0, 20.0, 0.0));
    let open = ["Focus Selection F"];
    let edit = ["Adjust Location…", "Position", "Arrange", "Lock"];
    let here = ["Add Light Here", "Set Start Location Here", "Test"];
    let end = ["Reuse", "Delete Delete", "Properties"];
    assert_eq!(several, rows(&[&open, &edit, &["Create Set…"], &clipboard, &here, &end]));
    // The ground, nothing selected: the tile's steps (Kind), Paste and
    // what acts here (New), Show Another Tile… (View), Tile Properties
    // last; none of the selection's.
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.run_steps(2);
    let (ground, _) = menu_on(&mut h, Vec3::new(15.0, 15.0, 0.0));
    let steps = [
        "Next Tile Appearance",
        "Previous Tile Appearance",
        "Rotate Tile",
        "Shift Height…",
        "Flatten Tiles…",
    ];
    let tile = ["Show Another Tile…", "Tile Properties"];
    assert_eq!(ground, rows(&[&steps, &["Paste Ctrl+V"], &here, &tile]));
    // The ground, a waypoint selected: the tile's rows in its submenu,
    // first of the New group.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    let (both, _) = menu_on(&mut h, Vec3::new(15.0, 15.0, 0.0));
    if let Some(dir) = shot_dir("ui-area-menu-groups") {
        right_click(&mut h, area, Vec3::new(15.0, 12.0, 0.0));
        h.render().unwrap().save(dir.join("ground-selected.png")).unwrap();
        close(&mut h);
        h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
        right_click(&mut h, area, Vec3::new(15.0, 12.0, 0.0));
        h.render().unwrap().save(dir.join("ground.png")).unwrap();
        close(&mut h);
    }
    let open = ["Find in Palette", "Go to What Leads Here", "Focus Selection F"];
    let edit = ["Adjust Location…", "Position", "Lock"];
    let here = ["Tile (1, 1)", "Add Light Here", "Set Start Location Here", "Test"];
    let end = ["Reuse", "Delete Delete", "Variables…", "Properties"];
    assert_eq!(both, rows(&[&open, &edit, &["Create Set…"], &clipboard, &here, &end]));
}

/// With objects selected, a right click on the ground has the tile's
/// rows in a submenu named for the tile (CM-9), in the groups of the
/// ground's own menu; they act on that tile, the selection kept until
/// Tile Properties takes Select Tiles.
#[test]
fn the_tile_s_rows_are_a_submenu_with_a_selection() {
    let Some((mut h, area)) = area_harness("menu-tile-submenu") else { return };
    let before = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[5].clone()
    };
    let was = before(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    h.run_steps(2);
    right_click(&mut h, area, Vec3::new(15.0, 15.0, 0.0));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)], "kept");
    // (The pointer on the menu's first row: where the menu has no room
    // below the pointer it stands beside it, and the row under it may be
    // the tile's, its submenu open.)
    h.hover_at(popup_item(&h, "Find in Palette").rect().center());
    h.run_steps(4);
    let items = menu_items(&h, "Properties");
    assert!(!items.iter().any(|i| i.contains("Tile ") && i != "Tile (1, 1)"), "{items:?}");
    let rows = submenu_items(&mut h, "Tile (1, 1)", "Tile Properties");
    if let Some(dir) = shot_dir("ui-area-menu-tile") {
        h.render().unwrap().save(dir.join("submenu.png")).unwrap();
    }
    assert_eq!(
        rows,
        [
            "Next Tile Appearance",
            "Previous Tile Appearance",
            "Rotate Tile",
            "Shift Height…",
            "Flatten Tiles…",
            "Show Another Tile…",
            "Tile Properties"
        ]
    );
    // Its Rotate Tile turns the tile clicked.
    popup_item(&h, "Rotate Tile").click();
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Rotate tile"));
    assert_ne!(before(&mut h), was, "turned");
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);
    // Its Tile Properties: Select Tiles, with that tile.
    right_click(&mut h, area, Vec3::new(15.0, 15.0, 0.0));
    open_submenu(&mut h, "Tile (1, 1)");
    popup_item(&h, "Tile Properties").click();
    h.run_steps(2);
    assert!(h.state().area_views[&area].tile_mode, "Select Tiles taken");
    assert_eq!(h.state().area_views[&area].tile_selection, [(1, 1)]);
}

/// The start location selected is a selection (CM-9): a right click on
/// the ground has its Focus Selection and Adjust Location…, and the
/// tile's rows in the tile's submenu, not among them under the tile's
/// heading. No row of the tile's own menu is lost.
#[test]
fn the_tile_s_rows_are_a_submenu_with_the_start_location_selected() {
    let Some((mut h, area)) = area_harness("menu-tile-start") else { return };
    settle(&mut h);
    let at = Vec3::new(15.0, 12.0, 0.0);
    // The tile's menu, nothing selected.
    right_click(&mut h, area, at);
    let alone = menu_items(&h, "Set Start Location Here");
    close(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().start_selected = true;
    h.run_steps(2);
    right_click(&mut h, area, at);
    assert!(h.state().area_views[&area].start_selected, "kept");
    h.hover_at(popup_item(&h, "Adjust Location…").rect().center());
    h.run_steps(4);
    let top = menu_items(&h, "Set Start Location Here");
    assert_eq!(
        top,
        [
            "Focus Selection F",
            "Adjust Location…",
            "Paste Ctrl+V",
            "Tile (1, 1)",
            "Add Light Here",
            "Set Start Location Here",
            "Test"
        ]
    );
    let named = h.query_all_by_label("Tile (1, 1)").filter(|n| in_menu(n)).count();
    assert_eq!(named, 1, "the submenu's name, and no heading over the menu");
    let tile = submenu_items(&mut h, "Tile (1, 1)", "Tile Properties");
    assert!(tile.contains(&"Show Another Tile…".to_string()), "{tile:?}");
    let lost: Vec<_> = alone.iter().filter(|r| !top.contains(r) && !tile.contains(r)).collect();
    assert!(lost.is_empty(), "lost: {lost:?}");
}

/// Cut, Copy and Paste in the area view's menu (CM-6) do what Ctrl+X,
/// Ctrl+C and Ctrl+V do: Copy puts the selection on the clipboard, Paste
/// puts it where the menu was opened (at once: the point is chosen), Cut
/// copies and deletes. Paste is grayed with nothing copied, saying why;
/// with nothing selected, Cut and Copy are left out (CM-4).
#[test]
fn cut_copy_and_paste_from_the_area_menu() {
    let Some((mut h, area)) = area_harness("menu-clipboard") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let marker = |index| mg_edit::GffPath::root().item("WaypointList", index);
    let id = mg_gff::Value::String(b"fb66eda4-633e-4314-a103-a377f890ee8e".to_vec());
    let assign = |h: &mut Harness<'_, Moonglow>, index, id: &mg_gff::Value| {
        let edit = mg_edit::Edit::SetField {
            key: git,
            path: marker(index),
            label: "UUID".into(),
            value: Some(id.clone()),
        };
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("ID", vec![edit])));
        settle(h);
    };
    assign(&mut h, 0, &id);
    let waypoints = |h: &mut Harness<'_, Moonglow>| -> Vec<(f32, f32)> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let list = git.root.list("WaypointList").unwrap();
        list.iter()
            .map(|w| (w.float("XPosition").unwrap(), w.float("YPosition").unwrap()))
            .collect()
    };
    let clip = |h: &Harness<'_, Moonglow>| h.state().object_clip.as_ref().map(|c| c.objects.len());
    assert_eq!(clip(&h), None);
    // Nothing copied, nothing selected: Paste grayed, no Cut or Copy.
    right_click(&mut h, area, Vec3::new(15.0, 30.0, 0.0));
    let items = menu_items(&h, "Set Start Location Here");
    assert!(!items.iter().any(|i| i.starts_with("Cut") || i.starts_with("Copy")), "{items:?}");
    let paste = popup_item(&h, "Paste Ctrl+V");
    assert!(paste.accesskit_node().is_disabled(), "nothing copied");
    let at = paste.rect().center();
    h.hover_at(at);
    until(&mut h, "its tooltip", |h| h.query_by_label("Nothing copied to paste").is_some());
    close(&mut h);
    // Copy the waypoint at 20, 20.
    right_click(&mut h, area, Vec3::new(20.0, 20.0, 0.0));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 0)]);
    popup_item(&h, "Copy Ctrl+C").click();
    h.run_steps(2);
    assert_eq!(clip(&h), Some(1), "copied");
    assert_eq!(waypoints(&mut h).len(), 2, "nothing placed or taken");
    // Paste on the ground at 15, 30: the copy there, selected.
    right_click(&mut h, area, Vec3::new(15.0, 30.0, 0.0));
    popup_item(&h, "Paste Ctrl+V").click();
    h.run_steps(3);
    let now = waypoints(&mut h);
    assert_eq!(now.len(), 3, "pasted");
    let (x, y) = now[2];
    assert!((x - 15.0).abs() < 0.6 && (y - 30.0).abs() < 0.6, "where it was opened: {x}, {y}");
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 2)]);
    assert!(!h.state().area_views[&area].pasting, "placed at once, no paste in hand");
    let ids = |h: &mut Harness<'_, Moonglow>| {
        let root = field(h, &git);
        root.list("WaypointList")
            .unwrap()
            .iter()
            .map(|s| s.get("UUID").cloned())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&mut h), [Some(id.clone()), None, None]);
    // Cut the copy with its own ID. The first paste moves that identity.
    let new_id = mg_gff::Value::String(b"8c967161-e187-4fae-a2ef-4f98db089c3e".to_vec());
    assign(&mut h, 2, &new_id);
    h.state_mut().object_clip = None;
    right_click(&mut h, area, Vec3::new(x, y, 0.0));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 2)]);
    popup_item(&h, "Cut Ctrl+X").click();
    h.run_steps(3);
    assert_eq!(waypoints(&mut h).len(), 2, "cut");
    assert_eq!(clip(&h), Some(1), "on the clipboard");
    for p in [Vec3::new(15.0, 30.0, 0.0), Vec3::new(16.0, 16.0, 0.0)] {
        right_click(&mut h, area, p);
        popup_item(&h, "Paste Ctrl+V").click();
        settle(&mut h);
    }
    assert_eq!(ids(&mut h), [Some(id), None, Some(new_id), None]);
}

/// A read-only area's menu has the same Open group as an area that may
/// be changed, but Conversation and Inventory (Preview, Find in Palette,
/// Focus Selection...), and Properties; on the ground, the other tiles
/// shown; nothing that changes the area.
#[test]
fn a_read_only_area_s_menu_has_the_open_group() {
    let Some((mut h, area)) = read_only_area_harness("menu-read-only") else { return };
    settle(&mut h);
    right_click(&mut h, area, Vec3::new(12.0, 20.0, 0.3));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Placeable, 0)]);
    // (Why, first: the area's banner says so too.)
    assert!(h.query_all_by_label_contains(": read-only here").any(|n| in_menu(&n)), "why");
    let items = menu_items(&h, "Properties");
    assert_eq!(items, ["Preview", "Find in Palette", "Focus Selection F", "Properties"]);
    close(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.run_steps(2);
    right_click(&mut h, area, Vec3::new(15.0, 15.0, 0.0));
    let items = menu_items(&h, "Show Another Tile…");
    assert_eq!(items, ["Show Another Tile…"]);
}

/// A creature's menu at the least window size (420 by 320) is taller than
/// the window and scrolls (ruling EM-2 A): the menu inside the window, its
/// last row, Properties, brought in by the wheel without the camera
/// moving under it; every row the keys choose in view, Properties among
/// them.
#[test]
fn a_creature_s_menu_scrolls_at_the_least_size() {
    let Some((mut h, area)) = placed_harness("ui-menu-creature-scrolls") else { return };
    h.set_size(egui::vec2(420.0, 320.0));
    settle(&mut h);
    let window = h.ctx.content_rect();
    let badger = Vec3::new(28.0, 10.0, 0.5);
    assert!(window.contains(screen(&h, area, badger)), "the badger in view");
    right_click(&mut h, area, badger);
    settle(&mut h);
    let properties = menu_row(&h, "Properties").expect("the creature's Properties").1;
    assert!(!window.contains_rect(properties), "the menu taller than the window: {properties:?}");
    let first = menu_row(&h, "Preview").expect("the creature's Preview").1;
    assert!(window.contains_rect(first), "the menu's first row in the window: {first:?}");
    let camera = |h: &Harness<'_, Moonglow>| format!("{:?}", h.state().area_views[&area].camera());
    let before = camera(&h);
    assert!(wheel_menu_to(&mut h, "Properties"), "the wheel reaches Properties");
    assert_eq!(camera(&h), before, "the wheel over the menu leaves the camera");
    assert!(menu_row(&h, "Preview").is_none_or(|(_, r)| !window.contains_rect(r)));
    close(&mut h);
    right_click(&mut h, area, badger);
    settle(&mut h);
    // (The pointer, left where it was right-clicked, may rest on a
    // submenu's entry of the menu pushed up into the window: brought to
    // the first row, as a builder's hand would be.)
    let first = menu_row(&h, "Preview").expect("opened at its top").1;
    assert!(window.contains_rect(first), "opened again at its top: {first:?}");
    h.hover_at(first.center());
    h.run_steps(2);
    let walked = walk_menu(&mut h);
    for want in ["Preview", "Cut", "Delete", "Properties"] {
        assert!(walked.iter().any(|l| l.starts_with(want)), "{want} by the keys: {walked:?}");
    }
    close(&mut h);
}

/// The view with the keys: the context menu's key opens the menu of what
/// is selected, the rows a right click on it gives, at it, its first row
/// with the keyboard; Escape closes it, the selection kept.
#[test]
fn the_context_menu_s_key_opens_the_selection_s_menu() {
    use crate::menu_groups::{focused_label, press_menu_key};
    let Some((mut h, area)) = placed_harness("menu-key-area") else { return };
    let badger = Vec3::new(28.0, 10.0, 0.5);
    right_click(&mut h, area, badger);
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Creature, 0)]);
    let clicked = menu_items(&h, "Properties");
    close(&mut h);
    for menu in [false, true] {
        // (A click on it: selected, the keys the view's.)
        let at = screen(&h, area, badger);
        click_pos(&h, at);
        settle(&mut h);
        h.hover_at(egui::pos2(5.0, 5.0));
        press_menu_key(&mut h, menu);
        assert_eq!(menu_items(&h, "Properties"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        // (At the badger's side: the menu taller than the room under it,
        // moved up into the window.)
        let first = h.query_all_by_label(&clicked[0]).find(in_menu).expect("its first row").rect();
        assert!((first.left() - at.x).abs() < 8.0, "at the badger: {first:?} {at:?}");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(menu_row(&h, "Properties").is_none(), "closed");
        assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Creature, 0)]);
    }
    // Nothing selected: the ground's menu, as a right click on bare
    // ground gives (the key opens the selection's menu, never that of
    // what lies under the view's middle).
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    settle(&mut h);
    right_click(&mut h, area, Vec3::new(5.0, 5.0, 0.0));
    assert!(h.state().area_views[&area].selection.is_empty(), "bare ground");
    let ground = rows_open(&h);
    assert!(!ground.is_empty(), "the ground's menu");
    close(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.hover_at(egui::pos2(5.0, 5.0));
    settle(&mut h);
    press_menu_key(&mut h, true);
    assert_eq!(rows_open(&h), ground, "nothing selected: the ground's");
    close(&mut h);
}

/// The rows of the menu open (not the menu bar's).
fn rows_open(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let bar = |n: &egui_kittest::Node<'_>| {
        std::iter::successors(n.accesskit_node().parent(), |p| p.parent())
            .any(|p| p.label().as_deref() == Some("Top Bar"))
    };
    let button =
        |n: &egui_kittest::kittest::AccessKitNode<'_>| n.role() == egui::accesskit::Role::Button;
    let mut buttons = h.query_all_by(button).filter(|n| in_menu(n) && !bar(n));
    let row = buttons.find_map(|n| n.accesskit_node().label());
    row.map(|r| menu_items(h, &r)).unwrap_or_default()
}

/// In Select Tiles, the context menu's key opens the menu of the first
/// tile selected, at it: the rows a right click on that tile gives.
#[test]
fn the_context_menu_s_key_opens_the_selected_tile_s_menu() {
    use crate::menu_groups::{focused_label, press_menu_key};
    let Some((mut h, area)) = placed_harness("menu-key-tiles") else { return };
    let ground = Vec3::new(15.0, 15.0, 0.0);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.tile_mode = true;
        view.selection.clear();
        view.tile_selection = vec![(1, 1)];
    }
    settle(&mut h);
    right_click(&mut h, area, ground);
    let row = "Tile Properties";
    let clicked = menu_items(&h, row);
    close(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = vec![(1, 1)];
    settle(&mut h);
    for menu in [false, true] {
        h.hover_at(egui::pos2(5.0, 5.0));
        press_menu_key(&mut h, menu);
        assert_eq!(menu_items(&h, row), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        let first = h.query_all_by_label(&clicked[0]).find(in_menu).unwrap().rect();
        let at = screen(&h, area, ground);
        assert!((first.left() - at.x).abs() < 8.0, "at the tile: {first:?} {at:?}");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label(row).all(|n| !in_menu(&n)), "closed");
    }
}
