//! An inventory's lists as one stop of Tab each (the forms plan's C): the
//! palette's tree, the contents; the arrows inside, with Shift and Ctrl
//! more rows; Delete, Space and Shift+F10 for the rows' own buttons.

use crate::common::*;

/// Places a chest holding three longswords tagged `ITEM_A`, `ITEM_B` and
/// `ITEM_C` in `area`, its window open on its Inventory: the chest's
/// path.
fn chest_open(h: &mut Harness<'_, Moonglow>, area: ResRef) -> mg_edit::GffPath {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let game = h.state().game.clone().unwrap();
    let read = |name: &str, t: ResType| {
        Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
    };
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [12.0, 12.0, 0.0], rotation: 0.0 };
    let mut chest =
        instance(&placing, ResType::UTP, &read("plc_chest1", ResType::UTP), at, &[]).unwrap();
    let items = ["ITEM_A", "ITEM_B", "ITEM_C"]
        .into_iter()
        .enumerate()
        .map(|(i, tag)| {
            let mut sword = read("nw_wswls001", ResType::UTI);
            sword.id = i as u32;
            sword.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
            sword.set("Repos_PosX", mg_gff::Value::Word(i as u16));
            sword.set("Repos_Posy", mg_gff::Value::Word(0));
            sword
        })
        .collect();
    chest.set("HasInventory", mg_gff::Value::Byte(1));
    chest.set("ItemList", mg_gff::Value::List(items));
    let placed = Edit::InsertItem {
        key: ResKey::new(area, ResType::GIT),
        path: GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: chest,
    };
    let path = GffPath::root().item("Placeable List", 0);
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    h.run_steps(3);
    h.get_by_label("Inventory…").click();
    h.run_steps(2);
    fold_palette(h.state_mut());
    settle(h);
    path
}

/// The tags of the chest's items.
fn tags(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<String> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let chest = git.root.list("Placeable List").unwrap()[0].clone();
    (chest.list("ItemList").unwrap_or(&[]).iter())
        .map(|i| String::from_utf8_lossy(i.string("Tag").unwrap_or(b"")).into_owned())
        .collect()
}

/// The first row of the contents (its name, not its icon).
fn first_row(h: &Harness<'_, Moonglow>) -> Option<egui::Rect> {
    (h.query_all_by_label("Longsword").map(|n| n.rect()))
        .filter(|r| r.width() > 100.0)
        .min_by(|a, b| a.top().total_cmp(&b.top()))
}

/// A click at `at`.
fn click(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    h.hover_at(at);
    press(h, at, true, egui::Modifiers::NONE);
    press(h, at, false, egui::Modifiers::NONE);
}

/// A letter typed, then Space as a keyboard sends it while a name is
/// typed: the key in one frame, its text with it or in the next (`split`).
fn type_then_space(h: &mut Harness<'_, Moonglow>, letter: &str, split: bool) {
    h.event(egui::Event::Text(letter.into()));
    h.run_steps(1);
    let key = |pressed| egui::Event::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(key(true));
    if split {
        h.run_steps(1);
    }
    h.event(egui::Event::Text(" ".into()));
    h.run_steps(1);
    h.event(key(false));
    settle(h);
}

/// The control with the keys: its name and rectangle.
fn focused(h: &Harness<'_, Moonglow>) -> (String, egui::Rect) {
    h.query(egui_kittest::kittest::by().predicate(|n| n.is_focused()))
        .map(|n| (n.accesskit_node().label().unwrap_or_default().to_string(), n.rect()))
        .unwrap_or((String::new(), egui::Rect::NOTHING))
}

/// A chest's Inventory, Tab from the palette's Find: the tree (one stop),
/// Add Item where it is on, then the contents (one stop), never a row, a row's Remove or
/// a branch of the tree, and never back up the page (but for the step to
/// the contents' column beside the palette, where the page is wide enough
/// for the two side by side).
#[test]
fn a_chest_s_inventory_is_a_stop_a_list() {
    let Some((mut h, area)) = area_ui_harness("c-inventory-tab") else { return };
    chest_open(&mut h, area);
    let find = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get(egui_kittest::kittest::by().predicate(find)).click();
    h.run_steps(2);
    let mut stops: Vec<(String, egui::Rect)> = Vec::new();
    for _ in 0..4 {
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        stops.push(focused(&h));
    }
    let names: Vec<&str> = stops.iter().map(|s| s.0.as_str()).collect();
    // (Add Item is off with nothing chosen in the palette: no stop.)
    assert_eq!(names[..2], ["Palette", "Items"], "the stops from Find: {names:?}");
    // (One step up the page alone, from the palette's column to the
    // contents' beside it: never up again, nor up within a column.)
    let mut up = 0;
    for w in stops.windows(2) {
        if w[1].1.top() < w[0].1.top() - 1.0 {
            up += 1;
            let palette_to_contents = w[0].0 == "Palette" && w[1].0 == "Items";
            assert!(palette_to_contents, "up the page only into the contents: {stops:?}");
            assert!(w[1].1.left() >= w[0].1.right() - 1.0, "the contents beside: {stops:?}");
        }
    }
    assert!(up <= 1, "never back up the page again: {stops:?}");
    assert!(!["Remove", "Longsword"].contains(&names[2]), "past the rows: {names:?}");
}

/// Shift with the arrows selects more rows of the contents, Delete takes
/// those selected out as one step; Ctrl with an arrow adds a row; Space,
/// on a chest, does nothing.
#[test]
fn the_contents_keys_select_and_delete_rows() {
    let Some((mut h, area)) = area_ui_harness("c-inventory-delete") else { return };
    chest_open(&mut h, area);
    assert_eq!(tags(&mut h, area), ["ITEM_A", "ITEM_B", "ITEM_C"]);
    // (The first row clicked: the list has the keys.)
    let first = first_row(&h);
    click(&mut h, first.expect("a row").center());
    settle(&mut h);
    assert_eq!(focused(&h).0, "Items", "a click gives the contents the keys");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Space);
    settle(&mut h);
    assert_eq!(tags(&mut h, area), ["ITEM_A", "ITEM_B", "ITEM_C"], "Space: no Infinite here");
    h.key_press(egui::Key::Delete);
    settle(&mut h);
    assert_eq!(tags(&mut h, area), ["ITEM_C"], "the two selected taken out");
    // (Ctrl+Z, the list still with the keyboard: the module's Undo.)
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!(tags(&mut h, area), ["ITEM_A", "ITEM_B", "ITEM_C"], "as one step");
    // Ctrl with Down adds the next row to the one chosen.
    let first = first_row(&h);
    click(&mut h, first.expect("a row").center());
    settle(&mut h);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Delete);
    settle(&mut h);
    assert_eq!(tags(&mut h, area), ["ITEM_A"], "Down to the second, Ctrl+Down adds the third");
}

/// A capital letter typed (Shift held) goes to the next row of that name
/// and chooses it alone: no range from the row chosen before, so Delete
/// then takes that row alone.
#[test]
fn a_capital_letter_chooses_one_row_not_a_range() {
    let Some((mut h, area)) = area_ui_harness("c-inventory-capital") else { return };
    chest_open(&mut h, area);
    let first = first_row(&h);
    click(&mut h, first.expect("a row").center());
    settle(&mut h);
    assert_eq!(focused(&h).0, "Items");
    // (Shift held over frames, as a hand holds it: the letter typed in a
    // frame with it down.)
    let key = |pressed| egui::Event::Key {
        key: egui::Key::L,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::SHIFT,
    };
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.run_steps(1);
    h.event(key(true));
    h.event(egui::Event::Text("L".into()));
    h.run_steps(1);
    h.event(key(false));
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(&mut h);
    h.key_press(egui::Key::Delete);
    settle(&mut h);
    assert_eq!(tags(&mut h, area), ["ITEM_A", "ITEM_C"], "the second alone, not the first two");
}

/// A store's Inventory: Tab from Find goes to the tree and on to the
/// contents, never to a row, its Remove or its Infinite; Space turns
/// Infinite on and off for the row chosen, as its check box does, and for
/// several rows chosen in one step of Undo.
#[test]
fn a_store_s_contents_are_one_stop_and_space_toggles_infinite() {
    let Some((mut h, key)) = blueprint_harness("nw_storebar01", "c_store_keys", ResType::UTM)
    else {
        return;
    };
    settle(&mut h);
    h.get_by_label("Inventory…").click();
    settle(&mut h);
    fold_palette(h.state_mut());
    settle(&mut h);
    let find = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get(egui_kittest::kittest::by().predicate(find)).click();
    h.run_steps(2);
    let mut names = Vec::new();
    for _ in 0..8 {
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        names.push(focused(&h).0);
    }
    assert_eq!(names[0], "Palette", "the tree first: {names:?}");
    let items = names.iter().position(|n| n == "Items").expect("the contents a stop");
    for n in &names[..items] {
        assert!(!n.contains(" gp") && n != "Remove" && n != "Infinite", "no row: {names:?}");
    }
    // (The page shown first: the first with items.)
    let infinite = |h: &mut Harness<'_, Moonglow>| -> Vec<i64> {
        let s = field(h, &key);
        let pages = s.list("StoreList").unwrap();
        let page = pages.iter().find_map(|p| p.list("ItemList").filter(|l| l.len() >= 2));
        page.unwrap().iter().map(|i| i.integer("Infinite").unwrap_or(0)).collect()
    };
    let before = infinite(&mut h);
    let mut rows: Vec<egui::Rect> = h
        .query_all_by_label_contains(" gp")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect())
        .collect();
    rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
    click(&mut h, rows[0].center());
    settle(&mut h);
    assert_eq!(focused(&h).0, "Items");
    // (Space as a keyboard sends it: the key and its text.)
    h.key_press(egui::Key::Space);
    h.event(egui::Event::Text(" ".into()));
    settle(&mut h);
    let after = infinite(&mut h);
    assert_eq!(after[0], 1 - before[0].min(1), "Space turned the first row's Infinite: {after:?}");
    assert_eq!(after[1..], before[1..], "the others as they were");
    // A space typed in a name ("long sword") turns no Infinite.
    for split in [false, true] {
        type_then_space(&mut h, "l", split);
        assert_eq!(infinite(&mut h), after, "a space in a name typed (split {split})");
    }
    // Space on two rows chosen (Shift+Down from the first) sets both, one
    // step: one Ctrl+Z undoes both.
    h.key_press(egui::Key::Home);
    settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Space);
    h.event(egui::Event::Text(" ".into()));
    settle(&mut h);
    let both = infinite(&mut h);
    let on = 1 - after[0].min(1);
    assert_eq!(both[..2], [on, on], "Space set both rows chosen: {both:?}");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!(infinite(&mut h), after, "one Ctrl+Z undid both");
    // Shift+F10 opens the row's menu, as a right click does.
    assert!(!has_menu_row(&h, "Cut"), "no menu yet");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
    settle(&mut h);
    assert!(has_menu_row(&h, "Cut"), "Shift+F10: the row's menu");
}

/// A creature's feats and known spells are one stop each: a click on a row
/// gives the list the keys, Space ticks the row at the cursor again (as
/// its check box does), and Tab leaves the list, never for a row.
#[test]
fn feats_and_spells_are_one_stop_and_space_ticks() {
    let Some((mut h, key)) = blueprint_harness("db_tanarukk_do", "c_feat_keys", ResType::UTC)
    else {
        return;
    };
    h.run();
    page(&mut h, "Feats");
    h.run();
    let has_alertness = |h: &mut Harness<'_, Moonglow>| {
        field(h, &key).list("FeatList").unwrap().iter().any(|f| f.integer("Feat") == Some(0))
    };
    let had = has_alertness(&mut h);
    type_into_hint(&mut h, "Find", "Alertness");
    h.get_all_by_label("Alertness").next().unwrap().click();
    settle(&mut h);
    assert_eq!(has_alertness(&mut h), !had, "the click ticks it");
    assert_eq!(focused(&h).0, "Feats", "a click gives the list the keys");
    h.key_press(egui::Key::Space);
    h.event(egui::Event::Text(" ".into()));
    settle(&mut h);
    assert_eq!(has_alertness(&mut h), had, "Space ticks the row at the cursor again");
    // A space typed in a name ("Improved C") ticks nothing.
    for split in [false, true] {
        type_then_space(&mut h, "a", split);
        assert_eq!(has_alertness(&mut h), had, "a space in a name typed (split {split})");
    }
    h.key_press(egui::Key::Tab);
    settle(&mut h);
    assert!(!["Feats", "Alertness"].contains(&focused(&h).0.as_str()), "Tab leaves the list");
    // A known spell for the sorcerer (level 1: Magic Missile).
    page(&mut h, "Spells");
    h.run();
    let known = |h: &mut Harness<'_, Moonglow>| {
        let classes = field(h, &key).list("ClassList").unwrap().to_vec();
        let sorcerer = classes.iter().find(|c| c.integer("Class") == Some(9)).unwrap();
        sorcerer.list("KnownList1").map_or(0, <[_]>::len)
    };
    let before = known(&mut h);
    type_into_hint(&mut h, "Find", "Magic Missile");
    h.get_by_label("Magic Missile").click();
    settle(&mut h);
    assert_eq!(known(&mut h), before + 1);
    assert_eq!(focused(&h).0, "Spells", "a click gives the list the keys");
    h.key_press(egui::Key::Space);
    settle(&mut h);
    assert_eq!(known(&mut h), before, "Space takes it away again");
}

/// The rows of a list drawn in the page `name`: its check boxes (a
/// spell's) or its selectable rows (an ability's to add), top to bottom.
fn list_rows(h: &Harness<'_, Moonglow>, name: &str, role: egui::accesskit::Role) -> Vec<String> {
    let mut rows: Vec<(f32, String)> = (in_page(h, name)
        .query_all(egui_kittest::kittest::by().role(role)))
    .filter(|n| n.accesskit_node().toggled().is_some())
    .filter_map(|n| Some((n.rect().top(), n.accesskit_node().label()?.to_string())))
    .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, l)| l).collect()
}

/// Space on the cursor's row of a creature's Spells and of its Special
/// Abilities to add, after the wheel has scrolled the row out of view (so
/// the list does not draw it), acts on it as it does in view.
#[test]
fn space_acts_on_the_cursor_s_row_scrolled_out_of_view() {
    use egui::accesskit::Role;
    let Some((mut h, key)) = blueprint_harness("db_tanarukk_do", "c_space_unseen", ResType::UTC)
    else {
        return;
    };
    h.run();
    // Space at the first row in view, then with it scrolled away.
    let space_in_and_out = |h: &mut Harness<'_, Moonglow>, name: &str, role: Role| {
        let first = list_rows(h, name, role);
        let row = in_page(h, name)
            .query_all(egui_kittest::kittest::by().role(role).label(first[0].as_str()))
            .next()
            .unwrap()
            .rect();
        // (The click gives the list the keys and acts on the row once.)
        in_page(h, name)
            .query_all(egui_kittest::kittest::by().role(role).label(first[0].as_str()))
            .next()
            .unwrap()
            .click();
        settle(h);
        h.key_press(egui::Key::Home);
        settle(h);
        let in_view = list_rows(h, name, role);
        let home = in_view[0].clone();
        h.hover_at(row.center());
        for _ in 0..40 {
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -1.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(3);
        }
        // (The pointer away: the keys are the list's by its focus.)
        h.hover_at(egui::pos2(5.0, 5.0));
        settle(h);
        assert!(!list_rows(h, name, role).contains(&home), "{name}: {home} scrolled out of view");
        assert_eq!(
            focused(h).0,
            name.split(' ').next_back().unwrap(),
            "{name}: the list keeps the keys"
        );
        home
    };
    // Spells: the sorcerer's known spells, every level.
    page(&mut h, "Spells");
    h.run();
    let known = |h: &mut Harness<'_, Moonglow>| {
        let classes = field(h, &key).list("ClassList").unwrap().to_vec();
        let sorcerer = classes.iter().find(|c| c.integer("Class") == Some(9)).unwrap();
        (0..10)
            .map(|l| sorcerer.list(&format!("KnownList{l}")).map_or(0, <[_]>::len))
            .sum::<usize>()
    };
    let home = space_in_and_out(&mut h, "Spells", Role::CheckBox);
    let before = known(&mut h);
    h.key_press(egui::Key::Space);
    settle(&mut h);
    let after = known(&mut h);
    assert_eq!(after.abs_diff(before), 1, "Space ticked {home} out of view: {before} to {after}");
    // Special Abilities: a use more of the ability at the cursor.
    page(&mut h, "Special Abilities");
    h.run();
    let uses =
        |h: &mut Harness<'_, Moonglow>| field(h, &key).list("SpecAbilityList").unwrap().to_vec();
    space_in_and_out(&mut h, "Special Abilities", Role::Button);
    let before = uses(&mut h);
    h.key_press(egui::Key::Space);
    settle(&mut h);
    let after = uses(&mut h);
    assert_eq!(after.len(), before.len() + 1, "Space added a use out of view");
}

/// Module Properties' haks in use are one stop of Tab: with the keyboard
/// there and the pointer away, Down chooses the next hak, Ctrl with Down
/// adds the next to those chosen, and Delete takes them out in one step.
#[test]
fn the_haks_in_use_take_the_keys_as_one_stop() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-c-hak-keys");
    let user = user_folder(&dir, &["hak"]);
    for name in ["alpha", "bravo", "charlie"] {
        let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), empty).unwrap();
    }
    let path = sample_module(&dir);
    let mut app = game_app(&root, Some(user));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let info = ResKey::parse("module", ResType::IFO).unwrap();
    let items = ["alpha", "bravo", "charlie"]
        .iter()
        .map(|n| {
            let mut item = ifo::MOD_HAK_LIST.new_item();
            item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(*n));
            item
        })
        .collect();
    let edit = mg_edit::Edit::SetField {
        key: info,
        path: mg_edit::GffPath::root(),
        label: ifo::MOD_HAK_LIST.label.to_string(),
        value: Some(mg_gff::Value::List(items)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Haks", vec![edit])));
    h.run();
    page(&mut h, "Custom Content");
    h.run();
    let haks = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = ws.doc(&info).unwrap().root.clone();
        (root.items(&ifo::MOD_HAK_LIST).iter())
            .map(|i| {
                String::from_utf8_lossy(i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()).into_owned()
            })
            .collect()
    };
    h.get_by_label("alpha").click();
    h.run();
    assert_eq!(focused(&h).0, "Haks in use", "a click gives the list the keys");
    // (The pointer away: the keys are the list's by its focus alone.)
    h.hover_at(egui::pos2(5.0, 795.0));
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::ArrowDown);
    h.run();
    let chosen: Vec<usize> = h.state().hak_list.selected.iter().copied().collect();
    assert_eq!(chosen, [1, 2], "Down to bravo, Ctrl+Down adds charlie");
    h.key_press(egui::Key::Delete);
    h.run();
    assert_eq!(haks(&mut h), ["alpha"], "both taken out");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(haks(&mut h), ["alpha", "bravo", "charlie"], "Ctrl+Z: one step back");
    h.key_press(egui::Key::Tab);
    h.run();
    assert_ne!(focused(&h).0, "Haks in use", "Tab leaves the list");
}

/// The palette beside the contents with the keyboard: the context menu's
/// key opens the chosen blueprint's menu, the rows a right click on it
/// gives, its first row with the keyboard; Escape gives the keyboard back
/// to the palette.
#[test]
fn the_palette_s_chosen_row_opens_its_menu_by_the_keys() {
    use crate::menu_groups::{focused_label, press_menu_key, right_click_at};
    let Some((mut h, area)) = area_ui_harness("c-inventory-palette-menu") else { return };
    chest_open(&mut h, area);
    type_into_hint(&mut h, "Find", "nw_wswss001");
    settle(&mut h);
    let at = h.get_by_label("Short Sword").rect().center();
    right_click_at(&mut h, at);
    let clicked = menu_items(&h, "Properties");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    for menu in [false, true] {
        // (Apart from the click before: no double click, which adds it.)
        h.run_steps(60);
        click(&mut h, at);
        settle(&mut h);
        assert_eq!(focused(&h).0, "Palette", "the palette's keyboard");
        press_menu_key(&mut h, menu);
        assert_eq!(menu_items(&h, "Properties"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Properties").all(|n| !in_menu(&n)), "closed");
        assert_eq!(focused(&h).0, "Palette", "the keyboard back");
    }
}
