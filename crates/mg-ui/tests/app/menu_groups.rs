//! The right-click menus of the module tree, the tabs and the palette
//! have their rows in the one order of groups every menu has
//! (`mg_uikit::MENU_GROUPS`, `docs/style-guide.md`, Context Menus): what
//! opens the thing first, then what changes it, its kind's own commands,
//! the clipboard, New, how it is shown, Export, the plugins', Delete, and
//! Properties last.

use crate::common::*;

/// The rows of the open menu whose last row is `last`, top to bottom,
/// without Open in Moonglow Viewer (offered only where a Viewer is found
/// on this machine: `open_in_viewer.rs` tests it).
fn rows(h: &Harness<'_, Moonglow>, last: &str) -> Vec<String> {
    let mut items = menu_items(h, last);
    items.retain(|i| i != "Open in Moonglow Viewer");
    items
}

/// A right click on `at` (the pointer brought to it first, as a
/// builder's is), and the frames that open its menu.
pub(crate) fn right_click_at(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    h.hover_at(at);
    h.run_steps(1);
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

fn close_menu(h: &mut Harness<'_, Moonglow>) {
    for _ in 0..2 {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
}

/// A module of two areas (the module's area list names neither) and a
/// creature blueprint.
fn tree_module(dir: &std::path::Path) -> std::path::PathBuf {
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let gff = |sig: &[u8; 4]| Gff::new(*sig).to_bytes().unwrap();
    for name in ["area_1", "area_2"] {
        m.set(ResKey::parse(name, ResType::ARE).unwrap(), gff(b"ARE "));
        m.set(ResKey::parse(name, ResType::GIT).unwrap(), gff(b"GIT "));
    }
    m.set(ResKey::parse("guard", ResType::UTC).unwrap(), gff(b"UTC "));
    let path = dir.join("groups.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    path
}

/// The module tree's menus: a creature blueprint's row, an area's row,
/// several areas chosen and the Areas group's header, each in the
/// groups' order.
#[test]
fn the_module_tree_s_menus_are_in_the_groups_order() {
    let dir = mg_testkit::scratch_dir("ui-menu-groups-tree");
    let path = tree_module(&dir);
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1400.0, 900.0);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    settle(&mut h);
    let right_click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        let at = tree_row(h, label).rect().center();
        right_click_at(h, at);
    };
    // A creature blueprint: Edit, Preview and Find References; Rename…;
    // Edit Copy…; New Creature… after the row's own commands; Export;
    // Delete….
    h.get_by_label("Creatures (1)").click();
    settle(&mut h);
    right_click(&mut h, "guard.utc");
    assert_eq!(
        rows(&h, "Delete…"),
        [
            "Edit",
            "Preview",
            "Find References",
            "Rename…",
            "Edit Copy…",
            "New Creature…",
            "Export",
            "Delete…"
        ]
    );
    close_menu(&mut h);
    // An area: Edit (its view) first, Properties last.
    right_click(&mut h, "area_1");
    assert_eq!(
        rows(&h, "Properties"),
        [
            "Edit",
            "Edit Areas Together…",
            "Find References",
            "Fields",
            "Add to the Module's Area List",
            "Rename…",
            "Placeables",
            "Edit Copy…",
            "New Area…",
            "Export",
            "Delete…",
            "Properties"
        ]
    );
    // Its Export: the three of every resource, then an area's own.
    assert_eq!(
        submenu_items(&mut h, "Export", "Export…"),
        [
            "Export…",
            "Export as Files…",
            "Copy to Scratch Folder",
            "Export Model Files…",
            "Export Minimap…",
            "Export Minimap with Map Notes…"
        ]
    );
    close_menu(&mut h);
    // Edit opens the area's view, as View Area did.
    right_click(&mut h, "area_1");
    popup_item(&h, "Edit").click();
    settle(&mut h);
    let area = ResRef::from_str("area_1").unwrap();
    assert!(h.state().dock.find_tab(&Tab::Area(area)).is_some(), "the area's view opened");
    // Both areas chosen: what is done to them together, Export in the
    // same order as one's (without Export Model Files…).
    tree_row(&h, "area_1").click();
    h.run_steps(2);
    tree_row(&h, "area_2").click_modifiers(egui::Modifiers::SHIFT);
    h.run_steps(2);
    assert_eq!(h.state().tree_selected.len(), 2, "both areas chosen");
    right_click(&mut h, "area_2");
    assert_eq!(rows(&h, "Delete…"), ["Edit 2 Together", "Placeables", "Export", "Delete…"]);
    assert!(h.query_by_label("2 resources chosen").is_some(), "the menu says what it is on");
    assert_eq!(
        submenu_items(&mut h, "Export", "Export…"),
        [
            "Export…",
            "Export as Files…",
            "Copy to Scratch Folder",
            "Export Minimaps…",
            "Export Minimaps with Map Notes…"
        ]
    );
    close_menu(&mut h);
    // The Areas group's header: New Area… first (a container's), then
    // its commands for every area, then its height.
    let header = h.get_by_label("Areas (2)").rect().center();
    right_click_at(&mut h, header);
    assert_eq!(
        rows(&h, "Areas Group Height"),
        [
            "New Area…",
            "Make Placeables Static in Every Area",
            "Make Placeables Dynamic in Every Area",
            "Areas Group Height"
        ]
    );
}

/// A placed object's row in the module tree: Go To and what finds it
/// first, Adjust Location…, Copy, Export as Blueprint…, Delete, then
/// Variables… and Properties last.
#[test]
fn a_placed_object_s_row_has_its_menu_in_the_groups_order() {
    let Some((mut h, _area)) = area_ui_harness("menu-groups-placed") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    tall_tree(&mut h);
    h.get_by_label_contains("Placed Objects in ").click();
    h.run_steps(3);
    h.get_by_label("Waypoints (2)").click();
    h.run_steps(3);
    let row = h.query_all_by_label("NW_WAYPOINT001").next().expect("a waypoint's row").rect();
    right_click_at(&mut h, row.center());
    assert_eq!(
        rows(&h, "Properties"),
        [
            "Go To",
            "Find in Palette",
            // (Nothing leads to it: in sight, gray.)
            "Go to What Leads Here",
            "Adjust Location…",
            "Copy",
            "Export as Blueprint…",
            "Delete",
            "Variables…",
            "Properties"
        ]
    );
}

/// A document tab's menu: Show in Module Tree, Rename…, Move to New
/// Window (where egui_dock put its Eject last), then the closes; and Move
/// to New Window moves the tab into a window of its own.
#[test]
fn a_tab_s_menu_is_in_the_groups_order_and_moves_it_to_a_window() {
    let dir = mg_testkit::scratch_dir("ui-menu-groups-tab");
    let path = sample_module(&dir);
    let mut app = app_in(Mode::Tabs, Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let script = Tab::Script(ResKey::parse("hello", ResType::NSS).unwrap());
    app.actions.push(mg_ui::Action::OpenTab(script.clone()));
    let mut h = harness(app, 1400.0, 900.0);
    settle(&mut h);
    let in_main =
        |h: &Harness<'_, Moonglow>| h.state().dock.find_tab(&script).map(|p| p.surface.is_main());
    assert_eq!(in_main(&h), Some(true), "docked in As Tabs");
    doc_tab(&h, "hello.nss").click_secondary();
    until(&mut h, "the tab's menu", |h| h.query_by_label("Close All").is_some());
    assert_eq!(
        rows(&h, "Close All"),
        [
            "Show in Module Tree",
            "Rename…",
            "Move to New Window",
            "Close",
            "Close Others",
            "Close Tabs to the Right",
            "Close All"
        ]
    );
    assert!(h.query_by_label("Eject").is_none(), "egui_dock draws no row of its own");
    popup_item(&h, "Move to New Window").click();
    settle(&mut h);
    assert_eq!(in_main(&h), Some(false), "in a window of its own");
    assert!(h.query_by_label("Move to New Window").is_none(), "the menu closed");
}

/// The palette's menus: a custom blueprint of the module's, the game's
/// blueprint, and a category's header in the Custom palette.
#[test]
fn the_palette_s_menus_are_in_the_groups_order() {
    use mg_module::palette::BlueprintKind;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-menu-groups-palette");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let tavern = game.string(mg_core::StrRef(69068)).unwrap();
    let mut g = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let key = ResKey::parse("mg_gate_a", ResType::UTW).unwrap();
    g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
    let name = LocString::from_text(Language::ENGLISH, Gender::Male, "Gate A");
    g.root.set("LocalizedName", mg_gff::Value::LocString(name));
    g.root.set("Tag", mg_gff::Value::String(b"MG_GATE_A".to_vec()));
    g.root.set("PaletteID", mg_gff::Value::Byte(0));
    let made = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("setup", vec![made])).unwrap();
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Waypoint;
    (app.palette.tiles, app.palette.custom) = (false, true);
    app.palette.filter = "Gate A".into();
    let mut h = harness(app, 900.0, 700.0);
    settle(&mut h);
    // The module's blueprint: Edit first; Replace Selected and Update
    // Instances; Copy and Edit Copy…; New Waypoint… after its own
    // commands; Add to Favorites; Export…; Delete last.
    let row = palette_row(&h, "Gate A").rect();
    right_click_at(&mut h, row.center());
    assert_eq!(
        rows(&h, "Delete"),
        [
            "Edit",
            "Find References",
            "Replace Selected",
            "Update Instances",
            "Copy",
            "Edit Copy…",
            "New Waypoint…",
            "Add to Favorites",
            "Export…",
            "Delete"
        ]
    );
    close_menu(&mut h);
    // Its category's header: New Waypoint… and Add Category… first (a
    // container's), then Update Instances.
    let header = (h.get_all_by_role(egui::accesskit::Role::DisclosureTriangle))
        .map(|n| n.rect())
        .filter(|r| r.bottom() <= row.top() + 1.0 && r.left() >= row.left() - 200.0)
        .max_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the blueprint's category");
    right_click_at(&mut h, header.center());
    assert_eq!(
        rows(&h, "Update Instances"),
        ["New Waypoint…", "Add Category…", "Update Instances"]
    );
    close_menu(&mut h);
    // The game's blueprint, in the Standard palette: View first, and
    // nothing that changes or takes away the game's.
    h.state_mut().palette.custom = false;
    h.state_mut().palette.filter = "nw_wp_tavern".into();
    settle(&mut h);
    let row = palette_row(&h, &tavern).rect();
    right_click_at(&mut h, row.center());
    assert_eq!(
        rows(&h, "Add to Favorites"),
        [
            "View",
            "Find References",
            "Replace Selected",
            "Copy",
            "Edit Copy…",
            "New Waypoint…",
            "Add to Favorites"
        ]
    );
}

/// The context menu's key (Shift+F10, or the Menu key with `menu`), a
/// press, the frames that open the menu with Shift still held, and the
/// release.
pub(crate) fn press_menu_key(h: &mut Harness<'_, Moonglow>, menu: bool) {
    let (key, modifiers) = if menu {
        (egui::Key::Menu, egui::Modifiers::NONE)
    } else {
        (egui::Key::F10, egui::Modifiers::SHIFT)
    };
    // (Shift held over the frames that open the menu, and let go after
    // F10, as a hand does.)
    let event =
        |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.event(event(true));
    h.run_steps(4);
    h.event(event(false));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

/// The rows of the menu open, whichever it is (none: empty).
fn open_rows(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let button =
        |n: &egui_kittest::kittest::AccessKitNode<'_>| n.role() == egui::accesskit::Role::Button;
    // (Not the menu bar's names, which are a menu's to a screen reader.)
    let bar = |n: &egui_kittest::Node<'_>| {
        std::iter::successors(n.accesskit_node().parent(), |p| p.parent())
            .any(|p| p.label().as_deref() == Some("Top Bar"))
    };
    let mut buttons = h.query_all_by(button).filter(|n| in_menu(n) && !bar(n));
    let row = buttons.find_map(|n| n.accesskit_node().label());
    row.map(|r| rows(h, &r)).unwrap_or_default()
}

/// The label of what has the keyboard.
pub(crate) fn focused_label(h: &Harness<'_, Moonglow>) -> Option<String> {
    let found = h.query_all(egui_kittest::kittest::by()).find(|n| n.accesskit_node().is_focused());
    found.and_then(|n| n.accesskit_node().label())
}

/// The module tree with the keys: Shift+F10 and the Menu key open the
/// cursor's row's menu, the rows a right click on it gives, its first
/// row with the keyboard; Escape closes it and the keys are the tree's
/// again (Up goes on to the row before). A group's header opens its own;
/// with no cursor the key opens nothing, then or later.
#[test]
fn the_module_tree_s_menus_open_by_the_keys() {
    let dir = mg_testkit::scratch_dir("ui-menu-groups-tree-keys");
    let path = tree_module(&dir);
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1400.0, 900.0);
    unfold_left_dock(&mut h);
    settle(&mut h);
    // The rows by a right click, to compare.
    h.get_by_label("Creatures (1)").click();
    settle(&mut h);
    let at = tree_row(&h, "guard.utc").rect().center();
    right_click_at(&mut h, at);
    let clicked = rows(&h, "Delete…");
    close_menu(&mut h);
    for menu in [false, true] {
        // A click on the header: the tree has the keys, its cursor there;
        // Down to the creature.
        h.get_by_label("Creatures (1)").click();
        settle(&mut h);
        h.get_by_label("Creatures (1)").click();
        settle(&mut h);
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        press_menu_key(&mut h, menu);
        assert_eq!(rows(&h, "Delete…"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Delete…").next().is_none(), "closed");
        let at = h.state().tree_cursor;
        assert!(at.is_some(), "the tree's cursor kept");
        h.key_press(egui::Key::ArrowUp);
        settle(&mut h);
        assert_ne!(h.state().tree_cursor, at, "the tree's keys again: Up moved its cursor");
    }
    // A group's header: its own menu, as a right click gives.
    let at = h.get_by_label("Creatures (1)").rect().center();
    right_click_at(&mut h, at);
    let header = open_rows(&h);
    assert!(!header.is_empty(), "the header's menu");
    close_menu(&mut h);
    h.get_by_label("Creatures (1)").click();
    settle(&mut h);
    h.get_by_label("Creatures (1)").click();
    settle(&mut h);
    press_menu_key(&mut h, false);
    assert_eq!(open_rows(&h), header, "the header's");
    close_menu(&mut h);
    // With no cursor, the key opens nothing, then or later at a row the
    // cursor comes to.
    h.get_by_label("Creatures (1)").click();
    settle(&mut h);
    let header_at = h.state().tree_cursor.clone();
    assert!(header_at.is_some(), "the header's cursor");
    h.state_mut().tree_cursor = None;
    settle(&mut h);
    press_menu_key(&mut h, false);
    settle(&mut h);
    h.state_mut().tree_cursor = header_at;
    settle(&mut h);
    assert!(open_rows(&h).is_empty(), "no menu: {:?}", open_rows(&h));
    assert!(focused_label(&h).is_none(), "nothing in a menu with the keyboard");
}

/// The palette with the keys: the context menu's key opens the cursor's
/// row's menu as a right click does (a blueprint's, then its category
/// header's, Up from it); Escape leaves the keys the palette's.
#[test]
fn the_palette_s_menus_open_by_the_keys() {
    use mg_module::palette::BlueprintKind;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-menu-groups-palette-keys");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let mut g = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let key = ResKey::parse("mg_gate_a", ResType::UTW).unwrap();
    g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
    let name = LocString::from_text(Language::ENGLISH, Gender::Male, "Gate A");
    g.root.set("LocalizedName", mg_gff::Value::LocString(name));
    g.root.set("PaletteID", mg_gff::Value::Byte(0));
    let made = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("setup", vec![made])).unwrap();
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Waypoint;
    (app.palette.tiles, app.palette.custom) = (false, true);
    app.palette.filter = "Gate A".into();
    let mut h = harness(app, 900.0, 700.0);
    settle(&mut h);
    let row = palette_row(&h, "Gate A").rect();
    right_click_at(&mut h, row.center());
    let clicked = rows(&h, "Delete");
    close_menu(&mut h);
    for menu in [false, true] {
        // A click on the row: the palette has the keys, its cursor there.
        palette_row(&h, "Gate A").click();
        settle(&mut h);
        press_menu_key(&mut h, menu);
        assert_eq!(rows(&h, "Delete"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Edit Copy…").next().is_none(), "closed");
        // (The keys still the palette's: the key opens it again.)
        press_menu_key(&mut h, menu);
        assert_eq!(rows(&h, "Delete"), clicked, "again, menu key {menu}");
        close_menu(&mut h);
    }
    // Its category's header, the row above: Up to it, its own menu.
    let gate = palette_row(&h, "Gate A").rect();
    let above = egui::pos2(gate.center().x, gate.top() - gate.height() / 2.0);
    right_click_at(&mut h, above);
    let header = open_rows(&h);
    assert!(!header.is_empty() && header != clicked, "the header's menu: {header:?}");
    close_menu(&mut h);
    palette_row(&h, "Gate A").click();
    settle(&mut h);
    h.key_press(egui::Key::ArrowUp);
    settle(&mut h);
    press_menu_key(&mut h, false);
    assert_eq!(open_rows(&h), header, "the header's, by the key");
    close_menu(&mut h);
}

/// The Resources list with the keys: the context menu's key opens the
/// cursor's row's menu, the rows a right click gives; Escape closes it
/// and the keys stay the list's (Down moves its cursor, the dock's
/// Escape not taken by the menu's).
#[test]
fn the_resources_list_s_menus_open_by_the_keys() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-menu-groups-resources-keys");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.settings.no_last_area = true;
    app.open_module(&path);
    show_resources(&mut app);
    app.browser.filter = "nw_it_t".into();
    let mut h = harness(app, 1280.0, 800.0);
    settle(&mut h);
    // (The list's first row: the cursor's after Down from the Filter.)
    let torches = h.query_all_by(|n| n.label().is_some_and(|l| l.starts_with("nw_it_t")));
    let first = torches.map(|n| n.rect()).min_by(|a, b| a.top().total_cmp(&b.top()));
    let at = first.expect("torches").center();
    right_click_at(&mut h, at);
    let clicked = rows(&h, "Save As…");
    close_menu(&mut h);
    for menu in [false, true] {
        // Down from the Filter: the list has the keys, its first row.
        h.get_by_label("Filter Resources").click();
        settle(&mut h);
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        assert_eq!(h.state().browser.cursor, Some(0));
        press_menu_key(&mut h, menu);
        assert_eq!(rows(&h, "Save As…"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        assert_eq!(h.state().browser.cursor, Some(0), "Down in the menu is the menu's");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Save As…").next().is_none(), "closed");
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        assert_eq!(h.state().browser.cursor, Some(1), "the list's keys again");
    }
}

/// Every context menu of the app goes through the kit's
/// (`mg_uikit::context_menu` and its keyed forms), whose rule opens it by
/// the context menu's key (Shift+F10, the Menu key) where its widget has
/// the keyboard: no egui context menu of its own in `mg-ui`, which would
/// open by a right click alone.
#[test]
fn every_context_menu_goes_through_the_kit_s_rule() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut dirs = vec![root.clone()];
    let (mut files, mut found) = (0, Vec::new());
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            for (i, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap_or_default();
                if ["Popup::context_menu(", ".context_menu(|"].iter().any(|o| code.contains(o)) {
                    found.push(format!("{}:{}", path.display(), i + 1));
                }
            }
        }
    }
    assert!(files > 100, "the sources found: {files}");
    assert!(found.is_empty(), "context menus not the kit's:\n{}", found.join("\n"));
}
