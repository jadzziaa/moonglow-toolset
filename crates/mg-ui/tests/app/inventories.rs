//! Inventories: what creatures, placeables and stores hold, and held
//! items' windows.

use crate::common::*;

/// Two longswords pasted into a store that has no weapons page: one page
/// made for both, each at a place of its own, as one step (the store added
/// each its own way: a page each, both at the same place).
#[test]
fn items_pasted_into_a_store_share_the_page_they_make() {
    let Some((mut h, key)) = blueprint_harness("nw_storebar01", "store_paste", ResType::UTM) else {
        return;
    };
    h.run();
    // A store of one page, Miscellaneous, holding one item.
    let misc = {
        let s = field(&mut h, &key);
        let pages = s.list("StoreList").unwrap();
        let item = pages.iter().find_map(|p| p.list("ItemList")?.first().cloned()).unwrap();
        let mut p = mg_gff::Struct::new(1);
        p.set("ItemList", mg_gff::Value::List(vec![item]));
        p
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "setup",
        vec![mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "StoreList".into(),
            value: Some(mg_gff::Value::List(vec![misc])),
        }],
    )));
    // (Copied from a blueprint's inventory: entries naming the blueprint.)
    let mut sword = mg_gff::Struct::new(0);
    sword.set("InventoryRes", mg_gff::Value::resref(ResRef::from_str("nw_wswls001").unwrap()));
    h.state_mut().item_clip = vec![sword.clone(), sword];
    h.run();
    h.get_by_label("Inventory…").click();
    h.run();
    // (The store's page that holds the item: the Inventory page was in
    // view, and chose its first, before the store was set up.)
    h.get_by_label_contains("Miscellaneous (").click();
    h.run();
    let rows: Vec<egui::Rect> = h.get_all_by_label_contains(" gp").map(|n| n.rect()).collect();
    let row = *rows.iter().max_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
    h.hover_at(row.center());
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row.center(),
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    h.get_by_label("Paste (2)").click();
    h.run();
    let s = field(&mut h, &key);
    let pages = s.list("StoreList").unwrap();
    assert_eq!(pages.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 4], "one weapons page");
    let swords = pages[1].list("ItemList").unwrap();
    let at: Vec<_> = swords
        .iter()
        .map(|i| (i.integer("Repos_PosX").unwrap(), i.integer("Repos_Posy").unwrap()))
        .collect();
    assert_eq!(swords.len(), 2);
    assert_ne!(at[0], at[1], "each at a place of its own");
    assert!(swords.iter().all(|i| i.integer("Infinite") == Some(0)));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paste 2 items"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(field(&mut h, &key).list("StoreList").unwrap().len(), 1, "one step");
}

#[test]
fn placeable_editor_fills_its_inventory() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_copy", ResType::UTP) else {
        return;
    };
    h.run();
    h.get_by_label("Inventory…").click();
    h.run();
    type_into_hint(&mut h, "Find", "nw_it_torch001");
    let torch = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::Button && n.label().is_some_and(|l| l == "Torch")
    };
    h.get(egui_kittest::kittest::by().predicate(torch)).click();
    h.run();
    for _ in 0..2 {
        h.get_by_label("Add Item").click();
        h.run();
    }
    // Torches are 1×3: the second goes beside the first.
    let items = field(&mut h, &key).list("ItemList").unwrap().to_vec();
    let at: Vec<_> = items
        .iter()
        .map(|i| {
            (
                i.resref("InventoryRes").unwrap().to_string(),
                i.integer("Repos_PosX").unwrap(),
                i.integer("Repos_Posy").unwrap(),
            )
        })
        .collect();
    assert_eq!(at, [("nw_it_torch001".into(), 0, 0), ("nw_it_torch001".into(), 1, 0)]);

    // Another item, to tell the rows apart: a potion.
    let potion = {
        let game = h.state().game.as_deref().unwrap();
        let key = ResKey::parse("nw_it_mpotion001", ResType::UTI).unwrap();
        let uti = Gff::read(&game.resman.get(&key).unwrap()).unwrap();
        game.locstring(uti.root.locstring("LocalizedName").unwrap()).unwrap()
    };
    let typed =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value("nw_it_torch001").find(typed).unwrap().click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("nw_it_torch001").find(typed).unwrap().type_text("nw_it_mpotion001");
    h.run();
    // (The palette's row is the leftmost of that name; the list's rows are
    // right of it or under it, top to bottom.)
    let named = |h: &Harness<'_, Moonglow>, name: &str| -> Vec<egui::Rect> {
        let mut rects: Vec<egui::Rect> = h
            .get_all_by_label(name)
            .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .map(|n| n.rect())
            .collect();
        rects.sort_by(|a, b| a.left().total_cmp(&b.left()).then(a.top().total_cmp(&b.top())));
        rects
    };
    let at = named(&h, &potion)[0].center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run();
    h.get_by_label("Add Item").click();
    h.run();
    let held = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let items = field(h, &key).list("ItemList").unwrap().to_vec();
        items.iter().map(|i| i.resref("InventoryRes").unwrap().to_string()).collect()
    };
    assert_eq!(held(&mut h), ["nw_it_torch001", "nw_it_torch001", "nw_it_mpotion001"]);
    // Copy, from its row's menu; Paste, from the list's heading: another.
    let row = *named(&h, &potion).last().unwrap();
    h.hover_at(row.center());
    h.event(egui::Event::PointerButton {
        pos: row.center(),
        button: egui::PointerButton::Secondary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.event(egui::Event::PointerButton {
        pos: row.center(),
        button: egui::PointerButton::Secondary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
    // The row's menu ends with Properties, as Aurora's menus do (Jasperre's
    // ask).
    assert_eq!(
        menu_items(&h, "Properties"),
        [
            "Find in Palette",
            "Cut Ctrl+X",
            "Copy Ctrl+C",
            "Paste Ctrl+V",
            "Remove Delete",
            "Properties"
        ]
    );
    h.get_by_label("Copy Ctrl+C").click();
    h.run();
    assert_eq!(h.state().item_clip.len(), 1);
    h.get_by_label("Paste (1)").click();
    h.run();
    assert_eq!(held(&mut h).len(), 4);
    assert_eq!(held(&mut h)[3], "nw_it_mpotion001", "pasted");
    // The last row dragged onto the first: it takes that place (one step).
    let last = *named(&h, &potion).last().unwrap();
    // (The palette shows the potion alone: the torches are the list's.)
    let first = (named(&h, "Torch").into_iter())
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the list's torch");
    let (from, to) = (last.center(), first.center());
    h.hover_at(from);
    h.run_steps(1);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for k in 1..=5 {
        h.hover_at(from + (to - from) * (k as f32 / 5.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let order = held(&mut h);
    assert_eq!(order, ["nw_it_mpotion001", "nw_it_torch001", "nw_it_torch001", "nw_it_mpotion001"]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(held(&mut h)[0], "nw_it_torch001", "one undo puts it back");
    // An older blueprint's portrait is a resref (po_ and the portraits.2da
    // base resref); without a repute.fac, the standard factions.
    page(&mut h, "Advanced");
    h.run();
    assert!(h.query_by_value("PLC_A08_").is_some());
    assert!(h.query_by_value("Hostile").is_some());
    // A static placeable holds nothing: Has inventory is disabled.
    page(&mut h, "Basic");
    h.run();
    h.get_by_label("Static").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("Static"), Some(1));
    assert!(h.get_by_label("Has inventory").accesskit_node().is_disabled());
    // Without an inventory, the Inventory page names the box as it reads
    // (M5's W7: it said "Has Inventory").
    h.get_by_label("Static").click();
    h.run();
    h.get_by_label("Has inventory").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("HasInventory"), Some(0));
    page(&mut h, "Inventory");
    h.run();
    h.get_by_label("The placeable has no inventory (Basic › Has inventory).");
}

#[test]
fn placed_chest_holds_whole_items() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("held") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
        let mut chest = Gff::read(&data).unwrap().root;
        chest.set("HasInventory", mg_gff::Value::Byte(1));
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
        let path = mg_edit::GffPath::root().item("Placeable List", 0);
        app.actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path }));
    }
    h.run_steps(3);
    h.get_by_label("Inventory…").click();
    h.run_steps(2);
    // The chest's item palette, not the Palettes pane's.
    fold_palette(h.state_mut());
    h.run_steps(2);
    type_into_hint(&mut h, "Find", "nw_it_torch001");
    let torch = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::Button && n.label().is_some_and(|l| l == "Torch")
    };
    h.get(egui_kittest::kittest::by().predicate(torch)).click();
    h.run_steps(2);
    for _ in 0..2 {
        h.get_by_label("Add Item").click();
        h.run_steps(2);
    }
    let ws = h.state_mut().ws.as_mut().unwrap();
    let chest = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap()[0].clone();
    let items = chest.list("ItemList").unwrap();
    let at: Vec<_> = items
        .iter()
        .map(|i| {
            (
                i.id,
                i.resref("TemplateResRef").unwrap().to_string(),
                i.integer("BaseItem").is_some(),
                i.integer("Repos_PosX").unwrap(),
                i.float("XPosition"),
            )
        })
        .collect();
    let whole = |id, x| (id, "nw_it_torch001".to_string(), true, x, Some(-1.0));
    assert_eq!(at, [whole(0, 0), whole(1, 1)], "whole items, as Aurora holds them");
    assert!(h.query_all_by_label("Torch").count() >= 2, "named by the items themselves");
}

#[test]
fn equipping_without_the_feat_asks_to_add_it() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_unskilled", ResType::UTC)
    else {
        return;
    };
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "FeatList".into(),
        value: Some(mg_gff::Value::List(Vec::new())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("no feats", vec![edit])));
    h.run();
    page(&mut h, "Inventory");
    h.run();
    assert!(h.query_by_label_contains("The game may unequip items").is_some(), "the notice");
    type_into_hint(&mut h, "Find", "nw_waxbt001");
    h.get_by_label("Battleaxe").click();
    h.run();
    let primary = |h: &mut Harness<'_, Moonglow>| {
        let s = field(h, &key);
        let list = s.list("Equip_ItemList").unwrap_or(&[]).to_vec();
        list.iter().find(|s| s.id == 0x10).map(|s| s.resref("EquippedRes").unwrap().to_string())
    };
    let feats = |h: &mut Harness<'_, Moonglow>| -> Vec<i64> {
        let s = field(h, &key);
        s.list("FeatList").unwrap_or(&[]).iter().filter_map(|f| f.integer("Feat")).collect()
    };
    let before = primary(&mut h);
    // The Primary Weapon slot's Equip (the sixth: the palette's Equip is first): No leaves it as it was.
    h.get_all_by_label("Equip").nth(5).unwrap().click();
    h.run();
    assert!(h.query_by_label_contains("Weapon Proficiency (martial)").is_some());
    h.get_by_label("No").click();
    h.run();
    assert_eq!(primary(&mut h), before);
    assert!(feats(&mut h).is_empty());
    // Escape is No too, and the Properties window stays.
    h.get_all_by_label("Equip").nth(5).unwrap().click();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Missing Feats").is_none(), "answered");
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_some(), "the window stays");
    assert!(feats(&mut h).is_empty());
    // Yes adds the first feat and equips it, one undoable step.
    h.get_all_by_label("Equip").nth(5).unwrap().click();
    h.run();
    h.get_by_label("Yes").click();
    h.run();
    assert_eq!(primary(&mut h).as_deref(), Some("nw_waxbt001"));
    assert_eq!(feats(&mut h), [45]);
    // The slot shows the axe's icon.
    let image = egui::accesskit::Role::Image;
    assert!(h.get_all_by_label("Battleaxe").any(|n| n.accesskit_node().role() == image));
    // (Rendering opens a GPU device.)
    if let Some(dir) = shot_dir("ui-inventory-icons") {
        mg_testkit::gpu::hold();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("inventory.png"));
        }
    }
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(feats(&mut h).is_empty());
    assert_eq!(primary(&mut h), before);
    // Always do this: Options' choice, and not asked again (a builder's
    // ask: a question always given the same answer).
    use mg_ui::settings::MissingFeats;
    h.get_all_by_label("Equip").nth(5).unwrap().click();
    h.run();
    h.get_by_label("Always do this").click();
    h.run();
    h.get_by_label("Yes").click();
    h.run();
    assert_eq!(h.state().settings.missing_feats, MissingFeats::Add);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(feats(&mut h).is_empty());
    h.get_all_by_label("Equip").nth(5).unwrap().click();
    h.run();
    assert!(h.query_by_label("Missing Feats").is_none(), "not asked");
    assert_eq!((primary(&mut h).as_deref(), feats(&mut h)), (Some("nw_waxbt001"), vec![45]));
}

/// Find in Palette on an equipped item chooses its blueprint in the
/// page's item palette, opens its branch, scrolls its row into view and
/// clears a search that hid it. It does the same for a backpack item. For
/// an item whose blueprint is in neither palette, it is disabled.
/// Properties on the palette row opens the blueprint.
#[test]
fn find_in_palette_chooses_an_item_s_blueprint() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_find", ResType::UTC) else {
        return;
    };
    // Give the backpack a torch and an item with no blueprint.
    let entry = |id: u32, resref: &str| {
        let mut s = mg_gff::Struct::new(id);
        s.set("InventoryRes", mg_gff::Value::resref(ResRef::from_str(resref).unwrap()));
        s.set("Repos_PosX", mg_gff::Value::Word(id as u16));
        s.set("Repos_Posy", mg_gff::Value::Word(0));
        s
    };
    let pack = vec![entry(0, "nw_it_torch001"), entry(1, "mg_gone")];
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "ItemList".into(),
        value: Some(mg_gff::Value::List(pack)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("pack", vec![edit])));
    // Make the window tall enough for the slots and the backpack below them.
    h.set_size(egui::vec2(1000.0, 1600.0));
    h.run();
    own_window(&mut h, &Tab::Blueprint(key), egui::pos2(20.0, 40.0), egui::vec2(960.0, 1500.0));
    page(&mut h, "Inventory");
    settle(&mut h);
    // The equipped item, and the name its slot shows.
    let worn =
        field(&mut h, &key).list("Equip_ItemList").unwrap()[0].resref("EquippedRes").unwrap();
    let name = |h: &Harness<'_, Moonglow>, resref: ResRef| {
        let game = h.state().game.as_deref().unwrap();
        let uti = game.resman.get(&ResKey::new(resref, ResType::UTI)).unwrap();
        let uti = Gff::read(&uti).unwrap();
        game.locstring(uti.root.locstring("LocalizedName").unwrap()).unwrap()
    };
    let worn_name = name(&h, worn);
    // Whether a blueprint is chosen: the chosen item is shown under the palette.
    let chosen = |h: &Harness<'_, Moonglow>, resref: ResRef| {
        h.query_by_label_contains(&format!("· {resref}")).is_some()
    };
    // An item's row in the palette, if it is in view: a button left of the
    // slots and the backpack, between the palette's Find field and its Add
    // to Backpack button.
    let palette_row = |h: &Harness<'_, Moonglow>, name: &str| -> Option<egui::Rect> {
        // The Find field is the text field below Standard Palette.
        let tabs = h.get_by_label("Standard Palette").rect();
        let by = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::TextInput
        };
        let top = h
            .query_all(egui_kittest::kittest::by().predicate(by))
            .map(|n| n.rect())
            .filter(|r| r.left() < tabs.right() && r.top() >= tabs.bottom())
            .min_by(|a, b| a.top().total_cmp(&b.top()))
            .expect("the palette's Find")
            .bottom();
        let bottom = h.get_by_label("Add to Backpack").rect().top();
        let buttons = || {
            h.query_all_by_label(name)
                .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .map(|n| n.rect())
        };
        let slot = buttons().max_by(|a, b| a.left().total_cmp(&b.left()))?;
        buttons().find(|r| r.right() < slot.left() && r.top() >= top && r.bottom() <= bottom)
    };
    // Search for something else, which hides the item. Find in Palette
    // should clear this search.
    type_into_hint(&mut h, "Find", "nw_it_mpotion001");
    assert!(!chosen(&h, worn));
    assert!(palette_row(&h, &worn_name).is_none(), "its branch is closed, so its row is not shown");
    // An item's slot or backpack cell: the rightmost button with its name.
    let slot = |h: &Harness<'_, Moonglow>, name: &str| {
        h.query_all_by_label(name)
            .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .map(|n| n.rect().center())
            .max_by(|a, b| a.x.total_cmp(&b.x))
            .unwrap_or_else(|| panic!("no {name}"))
    };
    let open_menu = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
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
    };
    let at = slot(&h, &worn_name);
    open_menu(&mut h, at);
    assert_eq!(
        menu_items(&h, "Properties"),
        ["Find in Palette", "To Backpack", "Cut", "Copy", "Remove Delete", "Properties"]
    );
    h.get_by_label("Find in Palette").click();
    settle(&mut h);
    assert!(chosen(&h, worn), "the equipped item's blueprint is chosen");
    let typed =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    assert!(
        h.query_all_by_value("nw_it_mpotion001").find(typed).is_none(),
        "the search is cleared"
    );
    assert!(palette_row(&h, &worn_name).is_some(), "its row is in view in the palette");

    // Find the torch in the backpack the same way.
    let torch = name(&h, ResRef::from_str("nw_it_torch001").unwrap());
    let at = slot(&h, &torch);
    open_menu(&mut h, at);
    h.get_by_label("Find in Palette").click();
    settle(&mut h);
    assert!(chosen(&h, ResRef::from_str("nw_it_torch001").unwrap()), "the torch is chosen");
    assert!(palette_row(&h, &torch).is_some(), "its row is in view in the palette");

    // For an item with no blueprint, Find in Palette is shown but disabled.
    let at = slot(&h, "mg_gone");
    open_menu(&mut h, at);
    assert!(h.get_by_label("Find in Palette").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    h.run();

    // Properties on the palette row opens the torch's blueprint (the
    // game's, so it can only be viewed).
    let row = palette_row(&h, &torch).unwrap();
    open_menu(&mut h, row.center());
    let items = menu_items(&h, "Properties");
    assert_eq!(items.last().map(String::as_str), Some("Properties"), "{items:?}");
    popup_item(&h, "Properties").click();
    settle(&mut h);
    let uti = ResKey::parse("nw_it_torch001", ResType::UTI).unwrap();
    assert!(
        h.state().dock.find_tab(&Tab::Blueprint(uti)).is_some(),
        "the torch's blueprint is open"
    );
}

/// An item equipped that the creature may not wear (the game takes it off
/// as it loads the creature) is marked in its slot: the bandit's
/// longsword once it has no feats; given Martial Weapon Proficiency, not.
#[test]
fn what_the_game_takes_off_is_marked() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_marked", ResType::UTC)
    else {
        return;
    };
    let feats = |list: Vec<u16>| {
        let list = list
            .into_iter()
            .map(|f| {
                let mut s = mg_gff::Struct::new(1);
                s.set("Feat", mg_gff::Value::Word(f));
                s
            })
            .collect();
        mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "FeatList".into(),
            value: Some(mg_gff::Value::List(list)),
        }
    };
    let apply = |h: &mut Harness<'_, Moonglow>, e| {
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("feats", vec![e])));
        h.run();
    };
    page(&mut h, "Inventory");
    h.run();
    // (Marked off with a warning icon before its name.)
    let marked = |h: &Harness<'_, Moonglow>| {
        let beside = |n: &egui_kittest::Node<'_>| {
            icon_drawn(h, mg_uikit::Icon::Warning, n.rect().expand2(egui::vec2(24.0, 4.0)))
        };
        h.query_all_by_label("Longsword").any(|n| beside(&n))
    };
    assert!(!marked(&h), "a bandit wears its sword");
    apply(&mut h, feats(Vec::new()));
    assert!(marked(&h), "without its feats, not");
    apply(&mut h, feats(vec![45]));
    assert!(!marked(&h));
}

#[test]
fn creature_items_can_be_dropable_and_pickpocketable() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_flags", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Inventory");
    h.run();
    let flag = |h: &mut Harness<'_, Moonglow>, label: &str| {
        field(h, &key).list("Equip_ItemList").unwrap()[0].integer(label)
    };
    assert_eq!(flag(&mut h, "Dropable"), None, "unset, as the game's blueprints leave it");
    h.get_by_label_contains("Selected Item: none");
    // Aurora's checkboxes are there before an item is selected, grayed.
    for label in ["Dropable", "Pickpocketable"] {
        assert!(h.get_by_label(label).accesskit_node().is_disabled(), "{label}");
    }
    // Select the armor (its name, not its icon), as in Aurora's inventory.
    let image = egui::accesskit::Role::Image;
    let pick = |h: &mut Harness<'_, Moonglow>, label: &str, modifiers: egui::Modifiers| {
        let node = h.get_all_by_label(label).find(|n| n.accesskit_node().role() != image);
        node.unwrap().click_modifiers(modifiers);
        h.run();
    };
    pick(&mut h, "Padded Armor", egui::Modifiers::NONE);
    h.get_by_label("Selected Item: Padded Armor");
    h.get_by_label("Dropable").click();
    h.run();
    assert_eq!(flag(&mut h, "Dropable"), Some(1));
    h.get_by_label("Dropable").click();
    h.run();
    assert_eq!(flag(&mut h, "Dropable"), None, "cleared: left out again");
    h.get_by_label("Pickpocketable").click();
    h.run();
    assert_eq!(flag(&mut h, "Pickpocketable"), Some(1));
    // With the sword too (Ctrl), Pickpocketable is mixed; a click sets
    // both, as one step.
    pick(&mut h, "Longsword", egui::Modifiers::COMMAND);
    h.get_by_label("Selected Items: 2");
    let toggled = |h: &mut Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(label).accesskit_node().toggled()
    };
    use egui::accesskit::Toggled;
    assert_eq!(toggled(&mut h, "Pickpocketable"), Some(Toggled::Mixed));
    assert_eq!(toggled(&mut h, "Dropable"), Some(Toggled::False));
    let both = |h: &mut Harness<'_, Moonglow>, label: &str| -> Vec<Option<i64>> {
        let s = field(h, &key);
        s.list("Equip_ItemList").unwrap().iter().map(|e| e.integer(label)).collect()
    };
    h.get_by_label("Pickpocketable").click();
    h.run();
    assert_eq!(both(&mut h, "Pickpocketable"), [Some(1), Some(1)]);
    assert_eq!(toggled(&mut h, "Pickpocketable"), Some(Toggled::True));
    h.get_by_label("Dropable").click();
    h.run();
    assert_eq!(both(&mut h, "Dropable"), [Some(1), Some(1)]);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(both(&mut h, "Dropable"), [None, None], "both taken back by one Undo");
    // Saved: the bytes in the file.
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    let file = h.state().ws.as_ref().unwrap().module.location.as_ref().unwrap().path().to_owned();
    let saved = Module::open(&file).unwrap().gff(&key).unwrap().unwrap().root;
    let items = saved.list("Equip_ItemList").unwrap();
    let byte = |i: usize, label: &str| items[i].get(label).cloned();
    assert_eq!(byte(0, "Pickpocketable"), Some(mg_gff::Value::Byte(1)));
    assert_eq!(byte(1, "Pickpocketable"), Some(mg_gff::Value::Byte(1)));
    assert_eq!((byte(0, "Dropable"), byte(1, "Dropable")), (None, None));
}

/// A placed creature's items (whole items in the area's GIT) have
/// Aurora's Dropable and Pickpocketable too, set on the item the creature
/// holds there.
#[test]
fn a_placed_creature_s_items_can_be_dropable_and_pickpocketable() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("held-flags") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let bandit = {
        let game = h.state().game.clone().unwrap();
        let read = |name: ResRef, t: ResType| {
            let data = game.resman.get(&ResKey::new(name, t)).ok()?;
            Some(Gff::read(&data).ok()?.root)
        };
        let items = |r: ResRef| read(r, ResType::UTI);
        let placing = Placing { game: &game, item: &items };
        let at = Placement { position: [12.0, 12.0, 0.0], rotation: 0.0 };
        let utc = read(ResRef::from_str("nw_bandit001").unwrap(), ResType::UTC).unwrap();
        instance(&placing, ResType::UTC, &utc, at, &[]).unwrap()
    };
    let placed = Edit::InsertItem {
        key: git,
        path: GffPath::root(),
        list: "Creature List".into(),
        index: 0,
        item: bandit,
    };
    h.state_mut().settings.no_inventory_warning = true;
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    let path = GffPath::root().item("Creature List", 0);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Inventory");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    h.run_steps(6);
    // (A window wide enough for the slots' items to show.)
    let tab = Tab::Instance { area, path: path.clone() };
    let at = h.state().dock.find_tab(&tab).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(20.0, 60.0)).set_size(egui::vec2(1000.0, 700.0));
    }
    h.run_steps(4);
    let image = egui::accesskit::Role::Image;
    h.get_all_by_label("Padded Armor")
        .find(|n| n.accesskit_node().role() != image)
        .unwrap()
        .click();
    h.run_steps(2);
    h.get_by_label("Selected Item: Padded Armor");
    h.get_by_label("Pickpocketable").click();
    h.run_steps(2);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let creature = path.get(&ws.doc(&git).unwrap().root).cloned().unwrap();
    let armor = creature.list("Equip_ItemList").unwrap().iter().find(|e| e.id == 0x2).unwrap();
    assert_eq!(armor.get("Pickpocketable"), Some(&mg_gff::Value::Byte(1)));
    assert_eq!(armor.get("Dropable"), None);
    assert!(armor.integer("BaseItem").is_some(), "the whole item the creature holds");
}

/// Properties on an item in a placed object's inventory opens that item's
/// own Properties (the item as the object holds it), as in Aurora; what is
/// changed there is changed in the object's inventory.
#[test]
fn a_held_item_s_properties_open_from_the_inventory() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("held-item") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = {
        let game = h.state().game.clone().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let at = Placement { position: [12.0, 12.0, 0.0], rotation: 0.0 };
        let mut chest =
            instance(&placing, ResType::UTP, &read("plc_chest1", ResType::UTP), at, &[]).unwrap();
        let mut sword = read("nw_wswls001", ResType::UTI);
        sword.set("Repos_PosX", mg_gff::Value::Word(0));
        sword.set("Repos_Posy", mg_gff::Value::Word(0));
        chest.set("HasInventory", mg_gff::Value::Byte(1));
        chest.set("ItemList", mg_gff::Value::List(vec![sword]));
        chest
    };
    let placed = Edit::InsertItem {
        key: git,
        path: GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: chest,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    let path = GffPath::root().item("Placeable List", 0);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Inventory");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    h.run_steps(6);
    // (The one held, right of the one in the palette beside it.)
    let row = h
        .query_all_by_label("Longsword")
        .map(|n| n.rect().center())
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap();
    h.hover_at(row);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    apart(&h, "Properties").click();
    h.run_steps(6);
    let held = path.item("ItemList", 0);
    let tab = Tab::Instance { area, path: held.clone() };
    assert!(h.state().dock.find_tab(&tab).is_some(), "{:?}", h.state().log.entries);
    // An item's pages, for the item the chest holds.
    assert!(h.query_all_by_label("Appearance").count() >= 1);
    // Its looks, but no Scale: one held has none.
    h.state_mut().blueprint_pages.insert((git, held.clone()), "Appearance");
    // (Until the page's parts are drawn.)
    let started = std::time::Instant::now();
    while h.query_all_by_label("Bottom").next().is_none() {
        assert!(started.elapsed() < SETTLE_TIME, "the page's parts");
        settle(&mut h);
    }
    assert!(h.query_by_label("ScaleX: One More").is_none(), "no Scale for one held");
    // Changed there, it is changed in the chest.
    let set = Edit::SetField {
        key: git,
        path: held.clone(),
        label: "Charges".into(),
        value: Some(mg_gff::Value::Byte(7)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Charges", vec![set])));
    h.run_steps(4);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let item = held.get(&ws.doc(&git).unwrap().root).cloned().unwrap();
    assert_eq!(item.integer("Charges"), Some(7));
    assert!(item.integer("Cost").is_some());
}

/// Places a chest holding three longswords tagged `ITEM_A`, `ITEM_B` and
/// `ITEM_C` in the harness's area: its path.
fn chest_of_three(h: &mut Harness<'_, Moonglow>, area: ResRef) -> mg_edit::GffPath {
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
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    h.run_steps(2);
    GffPath::root().item("Placeable List", 0)
}

/// Whether a field shows `tag` (the Tag of an item's General page).
fn shows_tag(h: &Harness<'_, Moonglow>, tag: &str) -> bool {
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(tag)
    };
    h.query(egui_kittest::kittest::by().predicate(is)).is_some()
}

/// The window of a held item open (`area`'s, at `path`) and showing the
/// item tagged `tag` (its Tag field): where it is.
fn held_window(h: &Harness<'_, Moonglow>, area: ResRef, tag: &str) -> mg_edit::GffPath {
    let found = h.state().dock.iter_all_tabs().find_map(|(_, t)| match t {
        Tab::Instance { area: a, path } if *a == area && path.0.len() > 1 => Some(path.clone()),
        _ => None,
    });
    let path = found.expect("the item's window is open");
    assert!(shows_tag(h, tag), "it shows {tag}");
    path
}

/// A held item's Properties follow the item (Undo and Redo too) as items
/// are added, removed or moved before it in its inventory, and close
/// when it is removed; their Cancel sets back the item where it went.
#[test]
fn a_held_item_s_properties_follow_the_item() {
    use mg_edit::{Command, Edit};
    let Some((mut h, area)) = area_ui_harness("held-follow") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_of_three(&mut h, area);
    let open = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let path = chest.item("ItemList", i);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path }));
        h.run_steps(4);
    };
    let apply = |h: &mut Harness<'_, Moonglow>, what: &str, edits: Vec<Edit>| {
        h.state_mut().actions.push(mg_ui::Action::Apply(Command::new(what, edits)));
        h.run_steps(4);
    };
    let held = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        chest.get(&ws.doc(&git).unwrap().root).unwrap().list("ItemList").unwrap().to_vec()
    };
    let at = |i: usize| chest.item("ItemList", i);
    let remove = |i: usize| Edit::remove_item(git, chest.clone(), "ItemList", i);
    open(&mut h, 1);
    assert_eq!(held_window(&h, area, "ITEM_B"), at(1));
    // Changed in its window (for its Cancel, below).
    h.get_by_label("Plot item").click();
    h.run_steps(3);
    assert_eq!(held(&mut h)[1].integer("Plot"), Some(1));
    // The one before it removed: the window follows it up the list.
    apply(&mut h, "Remove Item", vec![remove(0)]);
    assert_eq!(held_window(&h, area, "ITEM_B"), at(0));
    assert!(!shows_tag(&h, "ITEM_C"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert_eq!(held_window(&h, area, "ITEM_B"), at(1), "undone");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run_steps(4);
    assert_eq!(held_window(&h, area, "ITEM_B"), at(0), "redone");
    // One added before it, and it moved to the end (as Move item does).
    let mut added = held(&mut h)[1].clone();
    added.set("Tag", mg_gff::Value::String(b"ITEM_D".to_vec()));
    apply(&mut h, "Add item", vec![Edit::insert_item(git, chest.clone(), "ItemList", 0, added)]);
    assert_eq!(held_window(&h, area, "ITEM_B"), at(1));
    let b = held(&mut h)[1].clone();
    let moved = vec![remove(1), Edit::insert_item(git, chest.clone(), "ItemList", 2, b)];
    apply(&mut h, "Move item", moved);
    assert_eq!(held_window(&h, area, "ITEM_B"), at(2), "moved");
    // Cancel sets back the item it shows, where it is now, and no other.
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    let items = held(&mut h);
    let tags: Vec<_> = items.iter().map(|s| s.string("Tag").unwrap().to_vec()).collect();
    assert_eq!(tags, [&b"ITEM_D"[..], b"ITEM_C", b"ITEM_B"]);
    assert_eq!(items[2].integer("Plot"), Some(0), "set back");
    assert_eq!(items[1].integer("Plot"), items[0].integer("Plot"), "the others as they were");
    assert!(!shows_tag(&h, "ITEM_B"), "closed");
    // Removed, its window closes (as a placed object's when the object is
    // deleted).
    open(&mut h, 2);
    held_window(&h, area, "ITEM_B");
    apply(&mut h, "Remove Item", vec![remove(2)]);
    let open_items = h.state().dock.iter_all_tabs().filter(
        |(_, t)| matches!(t, Tab::Instance { area: a, path } if *a == area && path.0.len() > 1),
    );
    assert_eq!(open_items.count(), 0, "closed with its item");
}

/// A placed object's Properties closed by the tab's close button, with Options'
/// "Closing a window cancels its changes" on: what was changed is set
/// back as by Cancel, which Undo takes back; off, it is kept.
#[test]
fn a_placed_object_s_properties_closed_cancel_when_asked() {
    let Some((mut h, area)) = area_ui_harness("held-close") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_of_three(&mut h, area);
    let path = chest.item("ItemList", 1);
    let tab = Tab::Instance { area, path: path.clone() };
    let plot = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        path.get(&ws.doc(&git).unwrap().root).unwrap().integer("Plot")
    };
    let try_plot = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        h.run_steps(4);
        held_window(h, area, "ITEM_B");
        h.get_by_label("Plot item").click();
        h.run_steps(3);
        click_tab_close(h, &tab);
        h.run_steps(4);
        assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    };
    let was = plot(&mut h);
    // Off: kept.
    try_plot(&mut h);
    assert_ne!(plot(&mut h), was, "kept");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(plot(&mut h), was);
    // On: set back, as one step Undo takes back.
    h.state_mut().settings.close_cancels = true;
    try_plot(&mut h);
    assert_eq!(plot(&mut h), was, "set back");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Cancel Changes"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_ne!(plot(&mut h), was, "Undo brings it back");
}

/// A placed store's items open their own Properties too (a page's item,
/// right click › Properties), which follow the item as the page changes.
#[test]
fn a_placed_store_s_items_open_their_properties_and_follow_them() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("held-store") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let store = {
        let game = h.state().game.clone().unwrap();
        let read = |name: ResRef, t: ResType| {
            let data = game.resman.get(&ResKey::new(name, t)).ok()?;
            Some(Gff::read(&data).ok()?.root)
        };
        let items = |r: ResRef| read(r, ResType::UTI);
        let placing = Placing { game: &game, item: &items };
        let at = Placement { position: [12.0, 12.0, 0.0], rotation: 0.0 };
        let utm = read(ResRef::from_str("nw_storebar01").unwrap(), ResType::UTM).unwrap();
        instance(&placing, ResType::UTM, &utm, at, &[]).unwrap()
    };
    // The page with the bar's drinks, and the second of them.
    let (page, items) = store
        .list("StoreList")
        .unwrap()
        .iter()
        .enumerate()
        .find_map(|(i, p)| Some((i, p.list("ItemList").filter(|l| l.len() > 1)?.to_vec())))
        .unwrap();
    assert!(items[1].integer("BaseItem").is_some(), "a placed store holds whole items");
    let tag = String::from_utf8_lossy(items[1].string("Tag").unwrap()).into_owned();
    let game = h.state().game.clone().unwrap();
    let name = game.locstring(items[1].locstring("LocalizedName").unwrap()).unwrap();
    let placed = Edit::InsertItem {
        key: git,
        path: GffPath::root(),
        list: "StoreList".into(),
        index: 0,
        item: store,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    let path = GffPath::root().item("StoreList", 0);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Inventory");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    h.run_steps(6);
    let row = h
        .query_all_by_label_contains(&name)
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect().center())
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap();
    h.hover_at(row);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    apart(&h, "Properties").click();
    h.run_steps(6);
    let page = path.item("StoreList", page);
    assert_eq!(
        held_window(&h, area, &tag),
        page.item("ItemList", 1),
        "{:?}",
        h.state().log.entries
    );
    assert!(h.query_all_by_label("Appearance").count() >= 1, "an item's pages");
    // The first of the page's items removed: the window follows.
    let remove = Edit::remove_item(git, page.clone(), "ItemList", 0);
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Remove Item", vec![remove])));
    h.run_steps(4);
    assert_eq!(held_window(&h, area, &tag), page.item("ItemList", 0));
}

/// A placed creature's Properties open about 480 points wide beside the
/// area: on its Inventory page, the slots' items are in sight at that
/// width (once they were laid out past the window's right edge; Sacha's
/// report on 2.5.4).
#[test]
fn a_placed_creature_s_equipment_is_in_sight_in_a_narrow_window() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("equipment-narrow") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let bandit = {
        let game = h.state().game.clone().unwrap();
        let read = |name: ResRef, t: ResType| {
            let data = game.resman.get(&ResKey::new(name, t)).ok()?;
            Some(Gff::read(&data).ok()?.root)
        };
        let items = |r: ResRef| read(r, ResType::UTI);
        let placing = Placing { game: &game, item: &items };
        let at = Placement { position: [12.0, 12.0, 0.0], rotation: 0.0 };
        let utc = read(ResRef::from_str("nw_bandit001").unwrap(), ResType::UTC).unwrap();
        instance(&placing, ResType::UTC, &utc, at, &[]).unwrap()
    };
    let placed = Edit::InsertItem {
        key: git,
        path: GffPath::root(),
        list: "Creature List".into(),
        index: 0,
        item: bandit,
    };
    h.state_mut().settings.no_inventory_warning = true;
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    let path = GffPath::root().item("Creature List", 0);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Inventory");
    let tab = Tab::Instance { area, path };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(6);
    let window = egui::Rect::from_min_size(egui::pos2(20.0, 60.0), egui::vec2(480.0, 672.0));
    let at = h.state().dock.find_tab(&tab).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(window.min).set_size(window.size());
    }
    h.run_steps(4);
    for item in ["Padded Armor", "Longsword"] {
        let name = h
            .get_all_by_label(item)
            .find(|n| n.accesskit_node().role() != egui::accesskit::Role::Image)
            .unwrap()
            .rect();
        assert!(name.right() < window.right(), "{item} at {name:?}, in a window at {window:?}");
        // (Beside the page list's rail, the room is under the 440 the
        // palette and the slots stand side by side from: the slots under
        // the palette, whole.)
        assert!(name.left() > window.left(), "{item}: in the window");
    }
}

/// Places a bandit (armor and longsword equipped) holding `held` in its
/// backpack in the harness's area, and opens its Properties on the
/// Inventory page, in a window at the left: its path. `held` is given the
/// game and makes the backpack's items.
fn bandit_holding(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    held: &dyn Fn(&mg_rules::GameData) -> Vec<mg_gff::Struct>,
) -> mg_edit::GffPath {
    // (The windows' forms alone, laid side by side by their sizes: no
    // Preview pane beside them in their windows, M4's U11.)
    h.state_mut().palette_dock = false;
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let game = h.state().game.clone().unwrap();
    let mut bandit = {
        let read = |name: ResRef, t: ResType| {
            let data = game.resman.get(&ResKey::new(name, t)).ok()?;
            Some(Gff::read(&data).ok()?.root)
        };
        let items = |r: ResRef| read(r, ResType::UTI);
        let placing = Placing { game: &game, item: &items };
        let at = Placement { position: [12.0, 12.0, 0.0], rotation: 0.0 };
        let utc = read(ResRef::from_str("nw_bandit001").unwrap(), ResType::UTC).unwrap();
        instance(&placing, ResType::UTC, &utc, at, &[]).unwrap()
    };
    bandit.set("ItemList", mg_gff::Value::List(held(&game)));
    let placed = Edit::InsertItem {
        key: ResKey::new(area, ResType::GIT),
        path: GffPath::root(),
        list: "Creature List".into(),
        index: 0,
        item: bandit,
    };
    h.state_mut().settings.no_inventory_warning = true;
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    let path = GffPath::root().item("Creature List", 0);
    let git = ResKey::new(area, ResType::GIT);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Inventory");
    let tab = Tab::Instance { area, path: path.clone() };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.set_size(egui::vec2(1500.0, 1400.0));
    h.run_steps(6);
    place_window(h, &tab, egui::pos2(10.0, 40.0), egui::vec2(900.0, 1320.0));
    path
}

/// Puts the window `tab` is in at `at`, `size` big.
fn place_window(h: &mut Harness<'_, Moonglow>, tab: &Tab, at: egui::Pos2, size: egui::Vec2) {
    let found = h.state().dock.find_tab(tab).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(found.surface) {
        w.set_position(at).set_size(size);
    }
    h.run_steps(4);
}

/// A whole item of blueprint `resref` as a placed creature's backpack
/// holds one, item `id` of it, its own: tagged `tag`, named `name`,
/// dropable and pickpocketable, with a field the game doesn't know.
fn own_item(
    game: &mg_rules::GameData,
    resref: &str,
    id: u32,
    (tag, name): (&str, &str),
) -> mg_gff::Struct {
    let read = |r: ResRef| {
        let data = game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?;
        Some(Gff::read(&data).ok()?.root)
    };
    let placing = mg_module::instances::Placing { game, item: &read };
    let bp = read(ResRef::from_str(resref).unwrap()).unwrap();
    let mut item = mg_module::instances::held(&placing, &bp, id);
    item.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
    let name = LocString::from_text(Language::ENGLISH, Gender::Male, name);
    item.set("LocalizedName", mg_gff::Value::LocString(name));
    item.set("Dropable", mg_gff::Value::Byte(1));
    item.set("Pickpocketable", mg_gff::Value::Byte(1));
    item.set("MG_Probe", mg_gff::Value::Int(7));
    item.set("Repos_PosX", mg_gff::Value::Word(id as u16));
    item.set("Repos_Posy", mg_gff::Value::Word(0));
    item
}

/// Opens the context menu of the button labeled `label` farthest left
/// (the creature window's, at the left) and clicks its item `choice`.
fn menu_of(h: &mut Harness<'_, Moonglow>, label: &str, choice: &str) {
    let row = h
        .query_all_by_label(label)
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect().center())
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap_or_else(|| panic!("no {label} to click"));
    menu_of_at(h, row, choice);
}

/// The two lists of the creature at `path` in `area`'s GIT: its equipment
/// and its backpack.
fn creature_items(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    path: &mg_edit::GffPath,
) -> (Vec<mg_gff::Struct>, Vec<mg_gff::Struct>) {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let c = path.get(&git.root).unwrap();
    let list = |l: &str| c.list(l).unwrap_or(&[]).to_vec();
    (list("Equip_ItemList"), list("ItemList"))
}

/// `item` without where it is held (struct id, place in the grid), to
/// compare an item moved with itself.
fn as_held_anywhere(item: &mg_gff::Struct) -> mg_gff::Struct {
    let mut s = item.clone();
    s.id = 0;
    s.remove("Repos_PosX");
    s.remove("Repos_Posy");
    s
}

/// A placed creature's own item equipped from its backpack, and put back
/// in it, stays as it is (Aurora moves the item itself: its own name,
/// tag, flags, fields Moonglow keeps besides), one step each; its
/// Properties window follows it. An item no blueprint is left of moves
/// too.
#[test]
fn a_held_item_moved_to_a_slot_and_back_stays_as_it_is() {
    let Some((mut h, area)) = area_ui_harness("held-equip") else { return };
    let held = |game: &mg_rules::GameData| {
        let mut gone = own_item(game, "nw_it_mring022", 1, ("MG_NOWHERE", "Nowhere Probe"));
        gone.set("TemplateResRef", mg_gff::Value::resref(ResRef::from_str("mg_gone").unwrap()));
        vec![own_item(game, "nw_it_mneck020", 0, ("MG_OWN", "Moved Probe")), gone]
    };
    let bandit = bandit_holding(&mut h, area, &held);
    let (_, pack) = creature_items(&mut h, area, &bandit);
    let own = pack[0].clone();
    // Its own Properties open beside the creature's.
    let at = bandit.item("ItemList", 0);
    let tab = Tab::Instance { area, path: at.clone() };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(6);
    own_window(&mut h, &tab, egui::pos2(920.0, 40.0), egui::vec2(560.0, 1320.0));
    assert_eq!(held_window(&h, area, "MG_OWN"), at);
    // Equip (its row's menu): in the amulet's slot, itself.
    menu_of(&mut h, "Moved Probe", "Equip");
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    assert!(!pack.iter().any(|s| s.string("Tag") == Some(b"MG_OWN")), "out of the backpack");
    let i = worn.iter().position(|s| s.id == 0x200).expect("in the amulet's slot");
    assert_eq!(worn[i].get("Repos_PosX"), None, "no place in the grid");
    assert_eq!(as_held_anywhere(&worn[i]), as_held_anywhere(&own), "every field kept");
    assert_eq!(held_window(&h, area, "MG_OWN"), bandit.item("Equip_ItemList", i), "followed");
    // One step: Undo puts it back where it was.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    let (_, pack) = creature_items(&mut h, area, &bandit);
    assert_eq!(pack[0], own, "undone");
    assert_eq!(held_window(&h, area, "MG_OWN"), at, "followed back");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run_steps(4);
    // To Backpack (its slot's menu): at the backpack's end, at a free place.
    menu_of(&mut h, "Moved Probe", "To Backpack");
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    assert!(!worn.iter().any(|s| s.id == 0x200), "out of its slot");
    let last = pack.last().unwrap();
    assert_eq!(as_held_anywhere(last), as_held_anywhere(&own));
    assert_eq!(last.id as usize, pack.len() - 1);
    assert!(last.get("Repos_PosX").is_some() && last.get("Repos_Posy").is_some());
    assert_eq!(held_window(&h, area, "MG_OWN"), bandit.item("ItemList", pack.len() - 1));
    // An item whose blueprint is gone: equipped as it is.
    let gone = pack[0].clone();
    assert_eq!(gone.string("Tag"), Some(&b"MG_NOWHERE"[..]));
    menu_of(&mut h, "Nowhere Probe", "Equip");
    let (worn, _) = creature_items(&mut h, area, &bandit);
    let ring = worn.iter().find(|s| s.string("Tag") == Some(b"MG_NOWHERE"));
    let ring = ring.unwrap_or_else(|| panic!("equipped: {:?}", h.state().log.entries));
    assert!(ring.id == 0x80 || ring.id == 0x100, "a ring's slot");
    assert_eq!(as_held_anywhere(ring), as_held_anywhere(&gone));
}

/// The creature window's Cancel sets its lists back whole: the window of
/// an item it had equipped follows the item back into the backpack.
#[test]
fn a_held_item_s_window_follows_it_when_its_list_is_set_back() {
    let Some((mut h, area)) = area_ui_harness("held-cancel") else { return };
    let held = |game: &mg_rules::GameData| {
        vec![own_item(game, "nw_it_mneck020", 0, ("MG_OWN", "Moved Probe"))]
    };
    let bandit = bandit_holding(&mut h, area, &held);
    let at = bandit.item("ItemList", 0);
    let tab = Tab::Instance { area, path: at.clone() };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(6);
    own_window(&mut h, &tab, egui::pos2(920.0, 40.0), egui::vec2(560.0, 1320.0));
    menu_of(&mut h, "Moved Probe", "Equip");
    assert_ne!(held_window(&h, area, "MG_OWN"), at, "equipped");
    // The creature window's Cancel (at the left).
    let cancel = h
        .query_all_by_label("Cancel")
        .map(|n| n.rect().center())
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap();
    click_pos(&h, cancel);
    h.run_steps(6);
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    assert!(!worn.iter().any(|s| s.id == 0x200), "set back");
    assert_eq!(pack[0].string("Tag"), Some(&b"MG_OWN"[..]));
    assert_eq!(held_window(&h, area, "MG_OWN"), at, "followed back");
}

/// A held item's window that follows its item keeps its page as it was:
/// what is typed in a field, not yet set, stays typed, in the field.
#[test]
fn a_held_item_s_window_keeps_what_is_typed_as_it_follows() {
    use mg_edit::{Command, Edit};
    let Some((mut h, area)) = area_ui_harness("held-typed") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_of_three(&mut h, area);
    let at = chest.item("ItemList", 1);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: at.clone() }));
    h.run_steps(6);
    held_window(&h, area, "ITEM_B");
    let is_tag = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some("ITEM_B")
    };
    let field = h.query(egui_kittest::kittest::by().predicate(is_tag)).unwrap().rect().center();
    click_pos(&h, field);
    h.run_steps(2);
    h.event(egui::Event::Key {
        key: egui::Key::End,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.event(egui::Event::Text("_TYPED".into()));
    h.run_steps(3);
    assert!(shows_tag(&h, "ITEM_B_TYPED"), "typed");
    // The item before it taken out: the window follows, still typing.
    let remove = Edit::remove_item(git, chest.clone(), "ItemList", 0);
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Remove Item", vec![remove])));
    h.run_steps(4);
    assert!(shows_tag(&h, "ITEM_B_TYPED"), "still typed where it went");
    let ws = h.state_mut().ws.as_mut().unwrap();
    let items = chest.get(&ws.doc(&git).unwrap().root).unwrap().list("ItemList").unwrap();
    assert_eq!(items[0].string("Tag"), Some(&b"ITEM_B"[..]), "not set yet");
}

/// A drag from `from` to `to` with the pointer's first button.
fn drag_pos(h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2) {
    h.hover_at(from);
    h.run_steps(1);
    press(h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for k in 1..=5 {
        h.hover_at(from + (to - from) * (k as f32 / 5.0));
        h.run_steps(1);
    }
    press(h, to, false, egui::Modifiers::NONE);
    h.run_steps(4);
}

/// An item dragged from a placed chest's window into a placed creature's
/// backpack is carried there as it is, taken from the chest in the same
/// step; its own window follows it from the chest to the creature.
#[test]
fn a_held_item_dragged_to_another_object_is_carried_as_it_is() {
    let Some((mut h, area)) = area_ui_harness("held-carried") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_of_three(&mut h, area);
    // (The chest is the first placeable, the bandit the first creature.)
    let bandit = bandit_holding(&mut h, area, &|_| Vec::new());
    let ws = h.state_mut().ws.as_mut().unwrap();
    let taken = chest.item("ItemList", 1).get(&ws.doc(&git).unwrap().root).unwrap().clone();
    let tab = Tab::Instance { area, path: chest.clone() };
    h.state_mut().blueprint_pages.insert((git, chest.clone()), "Inventory");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(6);
    // (Tall enough for the palette and the chest's three rows under it.)
    own_window(&mut h, &tab, egui::pos2(920.0, 40.0), egui::vec2(560.0, 780.0));
    let item = Tab::Instance { area, path: chest.item("ItemList", 1) };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(item.clone()));
    h.run_steps(6);
    own_window(&mut h, &item, egui::pos2(920.0, 830.0), egui::vec2(560.0, 560.0));
    assert_eq!(held_window(&h, area, "ITEM_B"), chest.item("ItemList", 1));
    // The chest's second sword (its rows at the right, top to bottom), onto
    // the creature's backpack (under its heading, at the left).
    let mut rows: Vec<egui::Rect> = h
        .query_all_by_label("Longsword")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect())
        .filter(|r| r.left() > 920.0 && r.top() < 820.0 && r.width() > 80.0)
        .collect();
    rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
    assert_eq!(rows.len(), 3, "the chest's three swords");
    let heading = h
        .query_all_by_label("Backpack")
        .map(|n| n.rect())
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap();
    drag_pos(&mut h, rows[1].center(), heading.left_bottom() + egui::vec2(80.0, 40.0));
    let (_, pack) = creature_items(&mut h, area, &bandit);
    assert_eq!(pack.len(), 1, "carried: {:?}", h.state().log.entries);
    assert_eq!(as_held_anywhere(&pack[0]), as_held_anywhere(&taken), "as it is");
    assert_eq!(pack[0].id, 0);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let left = chest.get(&ws.doc(&git).unwrap().root).unwrap().list("ItemList").unwrap().to_vec();
    let tags: Vec<_> = left.iter().map(|s| s.string("Tag").unwrap().to_vec()).collect();
    assert_eq!(tags, [&b"ITEM_A"[..], b"ITEM_C"], "taken from the chest");
    assert_eq!(held_window(&h, area, "ITEM_B"), bandit.item("ItemList", 0), "followed");
    // One step: Undo puts it back in the chest, and its window with it.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert!(creature_items(&mut h, area, &bandit).1.is_empty());
    assert_eq!(held_window(&h, area, "ITEM_B"), chest.item("ItemList", 1), "back");
}

/// Equipping a held item the creature lacks the feat for asks first: No
/// leaves the item in the backpack as it was (it was once taken out
/// before the question); Yes adds the feat and equips the item itself,
/// one step that Undo takes back whole.
#[test]
fn a_held_item_needing_a_feat_stays_in_the_backpack_on_no() {
    use mg_edit::{Command, Edit};
    let Some((mut h, area)) = area_ui_harness("held-feat") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let held = |game: &mg_rules::GameData| {
        vec![own_item(game, "nw_wswls001", 0, ("MG_SWORD", "Sword Probe"))]
    };
    let bandit = bandit_holding(&mut h, area, &held);
    let featless = Edit::SetField {
        key: git,
        path: bandit.clone(),
        label: "FeatList".into(),
        value: Some(mg_gff::Value::List(Vec::new())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("No feats", vec![featless])));
    h.run_steps(4);
    let feats = |h: &mut Harness<'_, Moonglow>| -> Vec<i64> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let c = bandit.get(&ws.doc(&git).unwrap().root).unwrap().clone();
        c.list("FeatList").unwrap_or(&[]).iter().filter_map(|f| f.integer("Feat")).collect()
    };
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    let sword = pack[0].clone();
    menu_of(&mut h, "Sword Probe", "Equip");
    assert!(h.query_by_label_contains("Weapon Proficiency (martial)").is_some(), "asked");
    h.get_by_label("No").click();
    h.run_steps(4);
    assert_eq!(
        creature_items(&mut h, area, &bandit),
        (worn.clone(), vec![sword.clone()]),
        "as it was"
    );
    assert!(feats(&mut h).is_empty());
    // Yes: the feat added, the sword itself in the free weapon slot.
    menu_of(&mut h, "Sword Probe", "Equip");
    h.get_by_label("Yes").click();
    h.run_steps(4);
    let (now, pack) = creature_items(&mut h, area, &bandit);
    assert!(pack.is_empty(), "out of the backpack");
    let it = now.iter().find(|s| s.string("Tag") == Some(b"MG_SWORD")).expect("equipped");
    assert_eq!(it.id, 0x20, "the secondary weapon's slot, the primary's taken");
    assert_eq!(as_held_anywhere(it), as_held_anywhere(&sword));
    assert_eq!(feats(&mut h), [45]);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert_eq!(creature_items(&mut h, area, &bandit), (worn, vec![sword]), "undone whole");
    assert!(feats(&mut h).is_empty());
}

/// An item dropped on a slot that is taken: what the slot held goes to
/// the backpack as it is (once it was deleted), in the same step.
#[test]
fn an_item_dropped_on_a_taken_slot_sends_its_item_to_the_backpack() {
    use mg_edit::{Command, Edit};
    let Some((mut h, area)) = area_ui_harness("taken-slot") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let held = |game: &mg_rules::GameData| {
        vec![own_item(game, "nw_it_mneck020", 0, ("MG_NEW", "New Probe"))]
    };
    let bandit = bandit_holding(&mut h, area, &held);
    // An amulet of its own worn (after the armor and the sword).
    let game = h.state().game.clone().unwrap();
    let old = own_item(&game, "nw_it_mneck020", 0, ("MG_OLD", "Old Probe"));
    let old = mg_module::instances::equipped_item(&old, 0x200);
    let worn = Edit::insert_item(git, bandit.clone(), "Equip_ItemList", 2, old.clone());
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Worn", vec![worn])));
    h.run_steps(4);
    let before = creature_items(&mut h, area, &bandit);
    let new = before.1[0].clone();
    // The backpack's amulet (its row's name) onto the amulet's slot (its
    // name, in the creature window).
    let row = h
        .query_all_by_label("New Probe")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect().center())
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap();
    let slot = h
        .query_all_by_label("Amulet")
        .map(|n| n.rect())
        .filter(|r| r.left() > 270.0 && r.right() < 900.0)
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap();
    drag_pos(&mut h, row, slot.center());
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    let on = worn.iter().find(|s| s.id == 0x200).expect("the slot holds one");
    assert_eq!(on.string("Tag"), Some(&b"MG_NEW"[..]), "{:?}", h.state().log.entries);
    assert_eq!(as_held_anywhere(on), as_held_anywhere(&new));
    assert_eq!(pack.len(), 1, "the one it held in the backpack");
    assert_eq!(as_held_anywhere(&pack[0]), as_held_anywhere(&old), "as it was");
    assert_eq!(pack[0].id, 0);
    assert!(pack[0].get("Repos_PosX").is_some() && pack[0].get("Repos_Posy").is_some());
    // One step.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert_eq!(creature_items(&mut h, area, &bandit), before, "undone whole");
}

/// A creature's own Inventory page shows its armor with the icons of its
/// Gender, as the game's inventory does (a woman's `ipf_`, seen in the
/// client: `reading_inventory_icons`), whatever Options › General's Show
/// armor on a woman says.
#[test]
fn a_creature_s_inventory_shows_the_icons_of_its_gender() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_gender", ResType::UTC)
    else {
        return;
    };
    let drawn = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let mut names: Vec<String> = h
            .ctx
            .tex_manager()
            .read()
            .allocated()
            .map(|(_, meta)| meta.name.clone())
            .filter(|n| n.starts_with("ipm_") || n.starts_with("ipf_"))
            .collect();
        names.sort();
        names
    };
    assert!(!h.state().settings.armor_on_woman, "on a man, by default");
    h.run();
    page(&mut h, "Inventory");
    h.run_steps(4);
    let his = drawn(&mut h);
    assert!(!his.is_empty() && his.iter().all(|n| n.starts_with("ipm_")), "{his:?}");
    // Made a woman: her armor's icons are a woman's.
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Gender".into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("woman", vec![edit])));
    h.run_steps(4);
    let hers: Vec<String> = drawn(&mut h).into_iter().filter(|n| n.starts_with("ipf_")).collect();
    assert_eq!(hers.len(), his.len(), "{hers:?} against {his:?}");
    assert!(!h.state().settings.armor_on_woman, "the setting as it was");
}

/// A weapon dropped on the secondary weapon slot while the primary is
/// free goes in the primary, as Aurora puts it (seen with a longsword, a
/// dagger and a hand axe, 2026-10-30); a torch, which goes in the
/// secondary alone, in the secondary; with the primary taken, in the
/// secondary; and the primary's own dragged there stays in the primary.
#[test]
fn a_weapon_dropped_on_the_secondary_slot_takes_a_free_primary() {
    use mg_edit::{Command, Edit};
    let Some((mut h, area)) = area_ui_harness("secondary-slot") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let held = |game: &mg_rules::GameData| {
        vec![
            own_item(game, "nw_wswdg001", 0, ("MG_ONE", "First Dagger")),
            own_item(game, "nw_wswdg001", 1, ("MG_TWO", "Second Dagger")),
            own_item(game, "nw_it_torch001", 2, ("MG_TORCH", "Probe Torch")),
        ]
    };
    let bandit = bandit_holding(&mut h, area, &held);
    // Its longsword taken off: the primary free.
    let (worn, _) = creature_items(&mut h, area, &bandit);
    let index = worn.iter().position(|s| s.id == 0x10).unwrap();
    let list = "Equip_ItemList".into();
    let off = Edit::RemoveItem { key: git, path: bandit.clone(), list, index };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Off", vec![off])));
    h.run_steps(4);
    let drop = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let row = h
            .query_all_by_label(name)
            .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .map(|n| n.rect().center())
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .unwrap();
        let slot = h
            .query_all_by_label("Secondary Weapon or Shield")
            .map(|n| n.rect())
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .unwrap();
        drag_pos(h, row, slot.center());
    };
    let tag_in = |h: &mut Harness<'_, Moonglow>, bit: u32| {
        let (worn, _) = creature_items(h, area, &bandit);
        let on = worn.iter().find(|s| s.id == bit)?;
        Some(String::from_utf8_lossy(on.string("Tag")?).into_owned())
    };
    let take_off = |h: &mut Harness<'_, Moonglow>, bit: u32| {
        let (worn, _) = creature_items(h, area, &bandit);
        let index = worn.iter().position(|s| s.id == bit).unwrap();
        let list = "Equip_ItemList".into();
        let off = Edit::RemoveItem { key: git, path: bandit.clone(), list, index };
        h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Off", vec![off])));
        h.run_steps(4);
    };
    drop(&mut h, "Probe Torch");
    assert_eq!(tag_in(&mut h, 0x20).as_deref(), Some("MG_TORCH"), "a torch: the secondary");
    assert_eq!(tag_in(&mut h, 0x10), None);
    take_off(&mut h, 0x20);
    drop(&mut h, "First Dagger");
    assert_eq!(tag_in(&mut h, 0x10).as_deref(), Some("MG_ONE"), "{:?}", h.state().log.entries);
    assert_eq!(tag_in(&mut h, 0x20), None);
    drop(&mut h, "Second Dagger");
    assert_eq!(tag_in(&mut h, 0x20).as_deref(), Some("MG_TWO"), "the primary taken");
    assert_eq!(tag_in(&mut h, 0x10).as_deref(), Some("MG_ONE"));
    // The secondary free again, the primary's dagger dragged onto it stays
    // in the primary.
    take_off(&mut h, 0x20);
    drop(&mut h, "First Dagger");
    assert_eq!(tag_in(&mut h, 0x10).as_deref(), Some("MG_ONE"), "stays in the primary");
    assert_eq!(tag_in(&mut h, 0x20), None);
}

/// Drags between two objects' windows the other ways: a creature's worn
/// item onto a chest's list (taken off, held by the chest as it is), and a
/// chest's item onto a creature's taken slot (worn as it is, the slot's
/// own item to the backpack), each one step.
#[test]
fn items_dragged_between_a_creature_s_slots_and_a_chest() {
    let Some((mut h, area)) = area_ui_harness("slots-and-chest") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_of_three(&mut h, area);
    let bandit = bandit_holding(&mut h, area, &|_| Vec::new());
    let tab = Tab::Instance { area, path: chest.clone() };
    h.state_mut().blueprint_pages.insert((git, chest.clone()), "Inventory");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(6);
    // (Tall enough for the palette and the chest's three rows under it.)
    own_window(&mut h, &tab, egui::pos2(920.0, 40.0), egui::vec2(560.0, 780.0));
    let in_chest = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = &ws.doc(&git).unwrap().root;
        chest.get(root).unwrap().list("ItemList").unwrap_or(&[]).to_vec()
    };
    // Buttons labeled `label`, the creature window's (left) or the chest's.
    let rows = |h: &Harness<'_, Moonglow>, label: &str, right: bool| -> Vec<egui::Rect> {
        let mut rows: Vec<egui::Rect> = h
            .query_all_by_label(label)
            .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .map(|n| n.rect())
            .filter(|r| (r.left() > 920.0) == right && r.width() > 80.0)
            .collect();
        rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
        rows
    };
    let before = (creature_items(&mut h, area, &bandit), in_chest(&mut h));
    let armor = before.0.0.iter().find(|s| s.id == 0x2).unwrap().clone();

    // The bandit's armor, from its slot onto the chest's last row.
    let from = rows(&h, "Padded Armor", false)[0].center();
    let to = *rows(&h, "Longsword", true).last().unwrap();
    drag_pos(&mut h, from, to.center());
    let held = in_chest(&mut h);
    assert_eq!(held.len(), 4, "held by the chest: {:?}", h.state().log.entries);
    let moved = held.iter().find(|s| s.integer("BaseItem") == Some(16)).expect("the armor");
    assert_eq!(as_held_anywhere(moved), as_held_anywhere(&armor), "as it is");
    let (worn, _) = creature_items(&mut h, area, &bandit);
    assert!(!worn.iter().any(|s| s.id == 0x2), "taken off");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert_eq!((creature_items(&mut h, area, &bandit), in_chest(&mut h)), before, "one step");

    // The chest's first sword onto the bandit's Primary Weapon, which holds
    // its own: worn, and its own to the backpack.
    let first = before.1[0].clone();
    let own = before.0.0.iter().find(|s| s.id == 0x10).unwrap().clone();
    let from = rows(&h, "Longsword", true)[0].center();
    let slot = h
        .query_all_by_label("Primary Weapon")
        .map(|n| n.rect())
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap();
    drag_pos(&mut h, from, slot.center());
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    let on = worn.iter().find(|s| s.id == 0x10).expect("a primary weapon");
    assert_eq!(on.string("Tag"), Some(&b"ITEM_A"[..]), "{:?}", h.state().log.entries);
    assert_eq!(as_held_anywhere(on), as_held_anywhere(&first));
    assert_eq!(pack.len(), 1);
    assert_eq!(as_held_anywhere(&pack[0]), as_held_anywhere(&own), "its own to the backpack");
    let tags: Vec<_> = in_chest(&mut h).iter().map(|s| s.string("Tag").unwrap().to_vec()).collect();
    assert_eq!(tags, [&b"ITEM_B"[..], b"ITEM_C"], "taken from the chest");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert_eq!((creature_items(&mut h, area, &bandit), in_chest(&mut h)), before, "one step");
}

/// A placed object's own item copied and pasted into another placed
/// object is carried as it is (its own tag kept), as a drag carries it;
/// the copy stays where it was.
#[test]
fn a_placed_object_s_item_is_pasted_as_it_is() {
    let Some((mut h, area)) = area_ui_harness("pasted-as-it-is") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_of_three(&mut h, area);
    let bandit = bandit_holding(&mut h, area, &|_| Vec::new());
    let tab = Tab::Instance { area, path: chest.clone() };
    h.state_mut().blueprint_pages.insert((git, chest.clone()), "Inventory");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(6);
    own_window(&mut h, &tab, egui::pos2(920.0, 40.0), egui::vec2(560.0, 640.0));
    let ws = h.state_mut().ws.as_mut().unwrap();
    let copied = chest.item("ItemList", 1).get(&ws.doc(&git).unwrap().root).unwrap().clone();
    // The chest's second sword's menu (its rows at the right): Copy.
    let mut rows: Vec<egui::Rect> = h
        .query_all_by_label("Longsword")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect())
        .filter(|r| r.left() > 920.0 && r.width() > 80.0)
        .collect();
    rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
    let row = rows[1].center();
    h.hover_at(row);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.get_by_label("Copy Ctrl+C").click();
    h.run_steps(2);
    // Pasted into the bandit's backpack (its window at the left).
    let paste = h
        .query_all_by_label("Paste (1)")
        .map(|n| n.rect())
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("the backpack's Paste");
    click_pos(&h, paste.center());
    h.run_steps(3);
    let (_, pack) = creature_items(&mut h, area, &bandit);
    assert_eq!(pack.len(), 1, "pasted: {:?}", h.state().log.entries);
    assert_eq!(pack[0].string("Tag"), Some(&b"ITEM_B"[..]), "its own tag");
    assert_eq!(as_held_anywhere(&pack[0]), as_held_anywhere(&copied), "as it is");
    let ws = h.state_mut().ws.as_mut().unwrap();
    let left = chest.get(&ws.doc(&git).unwrap().root).unwrap().list("ItemList").unwrap().len();
    assert_eq!(left, 3, "a copy: the chest keeps it");
}

/// A store's item has Find in Palette in its menu too, which chooses its
/// blueprint in the palette beside it.
#[test]
fn a_store_s_item_is_found_in_the_palette() {
    let Some((mut h, key)) = blueprint_harness("nw_storebar01", "store_find", ResType::UTM) else {
        return;
    };
    h.run();
    let item = {
        let s = field(&mut h, &key);
        let pages = s.list("StoreList").unwrap();
        pages.iter().find_map(|p| p.list("ItemList")?.first()?.resref("InventoryRes")).unwrap()
    };
    h.get_by_label("Inventory…").click();
    h.run();
    let rows: Vec<egui::Rect> = h.get_all_by_label_contains(" gp").map(|n| n.rect()).collect();
    let row = *rows.iter().max_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
    h.hover_at(row.center());
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row.center(),
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    let shown = h.get_all_by_label_contains(" gp").count();
    assert!(shown > 0);
    h.get_by_label("Find in Palette").click();
    settle(&mut h);
    // The first row's item, or another of the page's: one is chosen.
    let s = field(&mut h, &key);
    let items: Vec<ResRef> = (s.list("StoreList").unwrap().iter())
        .flat_map(|p| p.list("ItemList").into_iter().flatten())
        .filter_map(|i| i.resref("InventoryRes"))
        .collect();
    assert!(items.contains(&item));
    let chosen = items.iter().any(|r| h.query_by_label_contains(&format!("· {r}")).is_some());
    assert!(chosen, "an item's blueprint is chosen in the palette");
}

/// The Missing Feats question doesn't block: with an item before the one
/// asked about removed from the backpack behind it, Yes took out whatever
/// stood at the place by then and equipped the copy it kept, one item
/// twice and one gone (the review's B11). The question goes when its item
/// is no longer where it was, and is not asked again of what is there.
#[test]
fn the_missing_feats_question_goes_when_its_item_has_moved() {
    use mg_edit::{Command, Edit};
    let Some((mut h, area)) = area_ui_harness("held-feat-moved") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let held = |game: &mg_rules::GameData| {
        vec![
            own_item(game, "nw_it_torch001", 0, ("MG_TORCH", "Torch Probe")),
            own_item(game, "nw_wswls001", 1, ("MG_SWORD", "Sword Probe")),
            own_item(game, "nw_it_torch001", 2, ("MG_LAST", "Last Probe")),
        ]
    };
    let bandit = bandit_holding(&mut h, area, &held);
    let featless = Edit::SetField {
        key: git,
        path: bandit.clone(),
        label: "FeatList".into(),
        value: Some(mg_gff::Value::List(Vec::new())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("No feats", vec![featless])));
    h.run_steps(4);
    let (worn, pack) = creature_items(&mut h, area, &bandit);
    menu_of(&mut h, "Sword Probe", "Equip");
    assert!(h.query_by_label("Missing Feats").is_some(), "asked");
    // The torch before it removed behind the question: the sword is the
    // first now.
    let gone = Edit::remove_item(git, bandit.clone(), "ItemList", 0);
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Remove", vec![gone])));
    h.run_steps(4);
    assert!(h.query_by_label("Missing Feats").is_none(), "the question went with its place");
    let left = vec![pack[1].clone(), pack[2].clone()];
    assert_eq!(creature_items(&mut h, area, &bandit), (worn, left), "the last item still held");
}

/// The buttons labeled `label` (rows' names, wider than their icons) in
/// the creature's window at the left, or the chest's at the right, top to
/// bottom.
fn named_rows(h: &Harness<'_, Moonglow>, label: &str, right: bool) -> Vec<egui::Rect> {
    let mut rows: Vec<egui::Rect> = h
        .query_all_by_label(label)
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect())
        .filter(|r| (r.left() > 920.0) == right && r.width() > 80.0)
        .collect();
    rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
    rows
}

/// A click at `at` with `modifiers` held (Ctrl, Shift: a row added to
/// those selected).
fn click_with(h: &mut Harness<'_, Moonglow>, at: egui::Pos2, modifiers: egui::Modifiers) {
    h.hover_at(at);
    press(h, at, true, modifiers);
    press(h, at, false, modifiers);
    settle(h);
}

/// [`drag_pos`], and whether `label` showed while the pointer was held
/// at `to`.
fn drag_seeing(
    h: &mut Harness<'_, Moonglow>,
    from: egui::Pos2,
    to: egui::Pos2,
    label: &str,
) -> bool {
    h.hover_at(from);
    h.run_steps(1);
    press(h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for k in 1..=5 {
        h.hover_at(from + (to - from) * (k as f32 / 5.0));
        h.run_steps(1);
    }
    let seen = h.query_by_label(label).is_some();
    press(h, to, false, egui::Modifiers::NONE);
    settle(h);
    seen
}

/// The bandit's backpack and the chest's list (beside it, at the right),
/// with the chest's items and the bandit's lists, for the tests of several
/// items at once.
struct Several {
    h: Harness<'static, Moonglow>,
    area: ResRef,
    git: ResKey,
    chest: mg_edit::GffPath,
    bandit: mg_edit::GffPath,
}

impl Several {
    fn new(name: &str, held: &dyn Fn(&mg_rules::GameData) -> Vec<mg_gff::Struct>) -> Option<Self> {
        let (mut h, area) = area_ui_harness(name)?;
        let git = ResKey::new(area, ResType::GIT);
        let chest = chest_of_three(&mut h, area);
        let bandit = bandit_holding(&mut h, area, held);
        let tab = Tab::Instance { area, path: chest.clone() };
        h.state_mut().blueprint_pages.insert((git, chest.clone()), "Inventory");
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        settle(&mut h);
        // (Tall enough for the palette and the chest's rows under it.)
        own_window(&mut h, &tab, egui::pos2(920.0, 40.0), egui::vec2(560.0, 1000.0));
        settle(&mut h);
        Some(Several { h, area, git, chest, bandit })
    }

    fn in_chest(&mut self) -> Vec<mg_gff::Struct> {
        let ws = self.h.state_mut().ws.as_mut().unwrap();
        let root = &ws.doc(&self.git).unwrap().root;
        self.chest.get(root).unwrap().list("ItemList").unwrap_or(&[]).to_vec()
    }

    fn tags_in_chest(&mut self) -> Vec<String> {
        self.in_chest().iter().map(tag).collect()
    }

    fn creature(&mut self) -> (Vec<mg_gff::Struct>, Vec<mg_gff::Struct>) {
        creature_items(&mut self.h, self.area, &self.bandit)
    }

    fn all(&mut self) -> ((Vec<mg_gff::Struct>, Vec<mg_gff::Struct>), Vec<mg_gff::Struct>) {
        (self.creature(), self.in_chest())
    }

    /// The step Undo would take back.
    fn last_step(&self) -> Option<&str> {
        self.h.state().ws.as_ref().unwrap().can_undo()
    }

    fn undo(&mut self) {
        self.h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut self.h);
    }

    /// The chest's row `n` (from the top).
    fn chest_row(&self, n: usize) -> egui::Pos2 {
        named_rows(&self.h, "Longsword", true)[n].center()
    }

    /// Where the creature's backpack takes a drop: under its heading.
    fn backpack(&self) -> egui::Pos2 {
        let heading = self
            .h
            .query_all_by_label("Backpack")
            .map(|n| n.rect())
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .unwrap();
        heading.left_bottom() + egui::vec2(80.0, 40.0)
    }

    /// The creature's slot named `slot`.
    fn slot(&self, slot: &str) -> egui::Pos2 {
        let r = self.h.query_all_by_label(slot).map(|n| n.rect());
        r.min_by(|a, b| a.left().total_cmp(&b.left())).unwrap().center()
    }
}

/// An item's tag.
fn tag(item: &mg_gff::Struct) -> String {
    String::from_utf8_lossy(item.string("Tag").unwrap_or_default()).into_owned()
}

/// Several of a creature's items selected (its armor, then two of its
/// backpack's, with Ctrl) and dragged onto a chest's list go in all,
/// in their order (the slots', then the backpack's), each as it is, taken
/// from the creature in one step, "Move 3 items"; the count shows beside
/// the pointer while they are dragged. A row not selected is dragged
/// alone, as before.
#[test]
fn several_items_dragged_onto_a_chest_go_in_their_order() {
    let held = |game: &mg_rules::GameData| {
        vec![
            own_item(game, "nw_it_mneck020", 0, ("MG_AMULET", "Amulet Probe")),
            own_item(game, "nw_it_torch001", 1, ("MG_TORCH", "Torch Probe")),
            own_item(game, "nw_it_mring022", 2, ("MG_RING", "Ring Probe")),
        ]
    };
    let Some(mut s) = Several::new("several-to-chest", &held) else { return };
    let before = s.all();
    let armor = before.0.0.iter().find(|i| i.id == 0x2).unwrap().clone();
    let (amulet, ring) = (before.0.1[0].clone(), before.0.1[2].clone());
    let armor_row = named_rows(&s.h, "Padded Armor", false)[0].center();
    click_with(&mut s.h, armor_row, egui::Modifiers::NONE);
    for name in ["Ring Probe", "Amulet Probe"] {
        let at = named_rows(&s.h, name, false)[0].center();
        click_with(&mut s.h, at, egui::Modifiers::COMMAND);
    }
    s.h.get_by_label("Selected Items: 3");
    // Dragged by the ring onto the chest's last row.
    let from = named_rows(&s.h, "Ring Probe", false)[0].center();
    let to = s.chest_row(2);
    assert!(drag_seeing(&mut s.h, from, to, "3 items"), "the count beside the pointer");
    let held = s.in_chest();
    assert_eq!(held.len(), 6, "all three: {:?}", s.h.state().log.entries);
    for (moved, was) in held[3..].iter().zip([&armor, &amulet, &ring]) {
        assert_eq!(as_held_anywhere(moved), as_held_anywhere(was), "as it is, in order");
    }
    let (worn, pack) = s.creature();
    assert!(!worn.iter().any(|i| i.id == 0x2), "the armor taken off");
    assert_eq!(pack.iter().map(tag).collect::<Vec<_>>(), ["MG_TORCH"], "the two taken out");
    assert_eq!(s.last_step(), Some("Move 3 items"));
    s.undo();
    assert_eq!(s.all(), before, "one step");
    // A row not among those selected: dragged alone.
    let armor_row = named_rows(&s.h, "Padded Armor", false)[0].center();
    click_with(&mut s.h, armor_row, egui::Modifiers::NONE);
    let at = named_rows(&s.h, "Amulet Probe", false)[0].center();
    click_with(&mut s.h, at, egui::Modifiers::COMMAND);
    let from = named_rows(&s.h, "Torch Probe", false)[0].center();
    let to = s.chest_row(2);
    assert!(!drag_seeing(&mut s.h, from, to, "2 items"), "one item: no count");
    assert_eq!(s.tags_in_chest(), ["ITEM_A", "ITEM_B", "ITEM_C", "MG_TORCH"]);
    assert_eq!(s.last_step(), Some("Move item"));
}

/// The other way, between the two windows: a chest's rows selected (a
/// click, then Shift) and dragged into a creature's backpack go in, in
/// their order, as they are, taken from the chest in one step; dragged
/// within the chest onto a row, they move before it together.
#[test]
fn several_chest_items_dragged_into_a_backpack() {
    let Some(mut s) = Several::new("several-to-backpack", &|_| Vec::new()) else { return };
    let before = s.all();
    // Within the chest: the second and third before the first.
    let (b, c) = (s.chest_row(1), s.chest_row(2));
    click_with(&mut s.h, b, egui::Modifiers::NONE);
    click_with(&mut s.h, c, egui::Modifiers::SHIFT);
    let (from, to) = (s.chest_row(2), s.chest_row(0));
    drag_seeing(&mut s.h, from, to, "2 items");
    assert_eq!(s.tags_in_chest(), ["ITEM_B", "ITEM_C", "ITEM_A"], "moved together");
    assert_eq!(s.last_step(), Some("Move 2 items"));
    s.undo();
    assert_eq!(s.all(), before, "one step");
    // Into the bandit's backpack.
    let (a, c) = (s.chest_row(0), s.chest_row(2));
    click_with(&mut s.h, a, egui::Modifiers::NONE);
    click_with(&mut s.h, c, egui::Modifiers::COMMAND);
    let (from, to) = (s.chest_row(2), s.backpack());
    assert!(drag_seeing(&mut s.h, from, to, "2 items"));
    let (_, pack) = s.creature();
    assert_eq!(pack.len(), 2, "carried: {:?}", s.h.state().log.entries);
    for (moved, was) in pack.iter().zip([&before.1[0], &before.1[2]]) {
        assert_eq!(as_held_anywhere(moved), as_held_anywhere(was), "as it is, in order");
    }
    // Each at a place of its own in the grid.
    let place = |i: &mg_gff::Struct| (i.integer("Repos_PosX"), i.integer("Repos_Posy"));
    assert_ne!(place(&pack[0]), place(&pack[1]));
    assert_eq!(s.tags_in_chest(), ["ITEM_B"], "taken from the chest");
    assert_eq!(s.last_step(), Some("Move 2 items"));
    s.undo();
    assert_eq!(s.all(), before, "one step");
}

/// Several dropped on a slot: the one the drag began on goes in it where
/// it fits (else the first of them that does), the rest from another
/// object into the backpack after what the slot held, one step; none
/// fitting, nothing changes and the log says so. The Missing Feats
/// question asks about the one for the slot: No leaves all where they
/// were, Yes moves all, one step. The creature's own others stay put.
#[test]
fn several_items_dropped_on_a_slot() {
    use mg_edit::{Command, Edit};
    let held = |game: &mg_rules::GameData| {
        vec![
            own_item(game, "nw_it_mneck020", 0, ("MG_AMULET", "Amulet Probe")),
            own_item(game, "nw_it_mring022", 1, ("MG_RING", "Ring Probe")),
        ]
    };
    let Some(mut s) = Several::new("several-on-a-slot", &held) else { return };
    let featless = Edit::SetField {
        key: s.git,
        path: s.bandit.clone(),
        label: "FeatList".into(),
        value: Some(mg_gff::Value::List(Vec::new())),
    };
    s.h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("No feats", vec![featless])));
    settle(&mut s.h);
    let before = s.all();
    let own_sword = before.0.0.iter().find(|i| i.id == 0x10).unwrap().clone();
    // All three of the chest's selected.
    let (a, c) = (s.chest_row(0), s.chest_row(2));
    click_with(&mut s.h, a, egui::Modifiers::NONE);
    click_with(&mut s.h, c, egui::Modifiers::SHIFT);
    // On the helmet's slot: none goes there.
    let (from, to) = (s.chest_row(1), s.slot("Helmet"));
    drag_seeing(&mut s.h, from, to, "3 items");
    assert_eq!(s.all(), before, "nothing changed");
    let said = s.h.state().log.entries.iter().any(|(_, m)| m.contains("None of the 3 items"));
    assert!(said, "{:?}", s.h.state().log.entries);
    // On the primary weapon's slot: the creature lacks the feat; No.
    let (from, to) = (s.chest_row(1), s.slot("Primary Weapon"));
    drag_seeing(&mut s.h, from, to, "3 items");
    assert!(s.h.query_by_label("Missing Feats").is_some(), "asked");
    settle(&mut s.h);
    assert!(s.h.query_by_label("Missing Feats").is_some(), "still asked a frame later");
    s.h.get_by_label("No").click();
    settle(&mut s.h);
    assert_eq!(s.all(), before, "No: all where they were");
    // Again, Yes: the second sword (the one dragged) worn, the bandit's own
    // to the backpack, the first and third after it.
    let (from, to) = (s.chest_row(1), s.slot("Primary Weapon"));
    drag_seeing(&mut s.h, from, to, "3 items");
    s.h.get_by_label("Yes").click();
    settle(&mut s.h);
    let (worn, pack) = s.creature();
    let on = worn.iter().find(|i| i.id == 0x10).expect("a primary weapon");
    assert_eq!(tag(on), "ITEM_B", "{:?}", s.h.state().log.entries);
    let tags: Vec<_> = pack.iter().map(tag).collect();
    assert_eq!(tags, ["MG_AMULET", "MG_RING", &tag(&own_sword), "ITEM_A", "ITEM_C"]);
    assert_eq!(as_held_anywhere(&pack[2]), as_held_anywhere(&own_sword), "its own, as it is");
    assert!(s.in_chest().is_empty(), "all taken from the chest");
    assert_eq!(s.last_step(), Some("Move 3 items"));
    s.undo();
    assert_eq!(s.all(), before, "one step");
    // The creature's own ring and amulet dragged by the ring onto the
    // amulet's slot: the amulet goes in it, the ring stays.
    let at = named_rows(&s.h, "Amulet Probe", false)[0].center();
    click_with(&mut s.h, at, egui::Modifiers::NONE);
    let at = named_rows(&s.h, "Ring Probe", false)[0].center();
    click_with(&mut s.h, at, egui::Modifiers::COMMAND);
    let (from, to) = (named_rows(&s.h, "Ring Probe", false)[0].center(), s.slot("Amulet"));
    drag_seeing(&mut s.h, from, to, "2 items");
    let (worn, pack) = s.creature();
    let on = worn.iter().find(|i| i.id == 0x200).expect("an amulet");
    assert_eq!(tag(on), "MG_AMULET", "{:?}", s.h.state().log.entries);
    assert_eq!(pack.iter().map(tag).collect::<Vec<_>>(), ["MG_RING"], "the ring stays");
}

/// Copy and Cut carry the rows selected (a row's menu, or Ctrl+X over
/// the list), in their order, as they are; Paste adds them all, in one
/// step, "Paste 2 items". A row's menu on a row not selected copies that
/// row alone. Cut takes them all in one step.
#[test]
fn several_items_copied_cut_and_pasted() {
    let Some(mut s) = Several::new("several-copied", &|_| Vec::new()) else { return };
    let before = s.all();
    let (a, c) = (s.chest_row(0), s.chest_row(2));
    click_with(&mut s.h, a, egui::Modifiers::NONE);
    click_with(&mut s.h, c, egui::Modifiers::COMMAND);
    // Copy, from the third's menu (the chest's rows at the right).
    let row = s.chest_row(2);
    s.h.hover_at(row);
    for pressed in [true, false] {
        s.h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    settle(&mut s.h);
    let menu: Vec<_> = s.h.query_all_by_label("Cut Ctrl+X").map(|n| n.rect()).collect();
    assert!(!menu.is_empty(), "Cut in the row's menu");
    s.h.get_by_label("Copy Ctrl+C").click();
    settle(&mut s.h);
    let clip: Vec<_> = s.h.state().item_clip.iter().map(tag).collect();
    assert_eq!(clip, ["ITEM_A", "ITEM_C"], "both, in their order");
    // Pasted into the bandit's backpack.
    let paste =
        s.h.query_all_by_label("Paste (2)")
            .map(|n| n.rect())
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .expect("the backpack's Paste");
    click_pos(&s.h, paste.center());
    settle(&mut s.h);
    let (_, pack) = s.creature();
    assert_eq!(pack.iter().map(tag).collect::<Vec<_>>(), ["ITEM_A", "ITEM_C"]);
    assert_eq!(as_held_anywhere(&pack[1]), as_held_anywhere(&before.1[2]), "as it is");
    assert_eq!(s.last_step(), Some("Paste 2 items"));
    assert_eq!(s.in_chest().len(), 3, "copies: the chest keeps them");
    s.undo();
    assert_eq!(s.all(), before, "one step");
    // Copy on the second, not selected: that one alone.
    let row = s.chest_row(1);
    menu_of_at(&mut s.h, row, "Copy Ctrl+C");
    let clip: Vec<_> = s.h.state().item_clip.iter().map(tag).collect();
    assert_eq!(clip, ["ITEM_B"]);
    // Cut, from the first's menu: both selected, taken in one step.
    let row = s.chest_row(0);
    menu_of_at(&mut s.h, row, "Cut Ctrl+X");
    assert_eq!(s.tags_in_chest(), ["ITEM_B"], "{:?}", s.h.state().log.entries);
    let clip: Vec<_> = s.h.state().item_clip.iter().map(tag).collect();
    assert_eq!(clip, ["ITEM_A", "ITEM_C"]);
    assert_eq!(s.last_step(), Some("Cut 2 items"));
    // Pasted back into the chest (its Paste, at the right): three rows
    // again, and the places selected before the Cut not selected again
    // (they hold other items now). Copy on the first copies it alone.
    let paste =
        s.h.query_all_by_label("Paste (2)")
            .map(|n| n.rect())
            .max_by(|a, b| a.left().total_cmp(&b.left()))
            .expect("the chest's Paste");
    click_pos(&s.h, paste.center());
    settle(&mut s.h);
    assert_eq!(s.tags_in_chest(), ["ITEM_B", "ITEM_A", "ITEM_C"]);
    let row = s.chest_row(0);
    menu_of_at(&mut s.h, row, "Copy Ctrl+C");
    let clip: Vec<_> = s.h.state().item_clip.iter().map(tag).collect();
    assert_eq!(clip, ["ITEM_B"], "no selection left from before");
    s.undo();
    s.undo();
    assert_eq!(s.all(), before, "one step each");
    // Ctrl+X (the Cut event) over the list: the one selected.
    let b = s.chest_row(1);
    click_with(&mut s.h, b, egui::Modifiers::NONE);
    s.h.hover_at(b);
    s.h.event(egui::Event::Cut);
    settle(&mut s.h);
    assert_eq!(s.tags_in_chest(), ["ITEM_A", "ITEM_C"]);
    assert_eq!(s.last_step(), Some("Cut item"));
    assert!(s.creature().1.is_empty(), "the creature's lists not cut");
}

/// Opens the context menu of the row at `row` and clicks its `choice`
/// (the menu's: not there before it opened; it may open above the row,
/// near the window's foot).
fn menu_of_at(h: &mut Harness<'_, Moonglow>, row: egui::Pos2, choice: &str) {
    let before: Vec<egui::Rect> = h.query_all_by_label(choice).map(|n| n.rect()).collect();
    h.hover_at(row);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    settle(h);
    let item = h
        .query_all_by_label(choice)
        .map(|n| n.rect())
        .filter(|r| !before.contains(r))
        .min_by(|a, b| a.center().distance(row).total_cmp(&b.center().distance(row)))
        .unwrap_or_else(|| panic!("no {choice} in the menu"));
    click_pos(h, item.center());
    settle(h);
}

/// A store's page selects several (a click, then Ctrl) and cuts them
/// together (Ctrl+X over the page): both copied, in their order, taken
/// in one step.
#[test]
fn a_store_s_items_are_cut_together() {
    let Some((mut h, key)) = blueprint_harness("nw_storebar01", "store_cut", ResType::UTM) else {
        return;
    };
    settle(&mut h);
    h.get_by_label("Inventory…").click();
    settle(&mut h);
    let page = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let s = field(h, &key);
        let pages = s.list("StoreList").unwrap();
        pages.iter().find_map(|p| p.list("ItemList").filter(|l| l.len() >= 2)).unwrap().to_vec()
    };
    let before = field(&mut h, &key);
    let held = page(&mut h);
    // (The page shown first: the first with items, which has two or more.)
    let mut rows: Vec<egui::Rect> = h
        .query_all_by_label_contains(" gp")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .map(|n| n.rect())
        .collect();
    rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
    assert!(rows.len() >= 2, "rows: {rows:?}");
    click_with(&mut h, rows[0].center(), egui::Modifiers::NONE);
    click_with(&mut h, rows[1].center(), egui::Modifiers::COMMAND);
    h.hover_at(rows[1].center());
    h.event(egui::Event::Cut);
    settle(&mut h);
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.can_undo(), Some("Cut 2 items"), "{:?}", h.state().log.entries);
    assert_eq!(h.state().item_clip, held[..2].to_vec(), "both, as they are, in order");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(field(&mut h, &key), before, "one step");
}
