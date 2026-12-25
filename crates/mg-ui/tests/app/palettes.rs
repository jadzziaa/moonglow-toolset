//! The palettes: categories, finding, favorites, the gallery, and
//! blueprints added to them and instances updated from them.

use crate::common::*;

/// A blueprint's Category lists its type's categories made once, not read
/// and parsed every frame: again when the module changes, or they are
/// asked for by name.
#[test]
fn a_blueprint_s_categories_are_made_once() {
    use mg_module::palette::BlueprintKind;
    use mg_ui::palette_view::categories;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-categories-kept");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let first = categories(&mut app, BlueprintKind::Creature);
    assert!(!first.is_empty(), "the game's creature categories");
    assert!(std::sync::Arc::ptr_eq(&first, &categories(&mut app, BlueprintKind::Creature)));
    assert!(!std::sync::Arc::ptr_eq(&first, &categories(&mut app, BlueprintKind::Item)));
    // By name: made again, the same categories in another order.
    app.settings.categories_by_name = !app.settings.categories_by_name;
    let by_name = categories(&mut app, BlueprintKind::Creature);
    assert!(!std::sync::Arc::ptr_eq(&first, &by_name));
    let rows = |c: &[mg_rules::Choice]| {
        let mut rows: Vec<usize> = c.iter().map(|c| c.row).collect();
        rows.sort();
        rows
    };
    assert_eq!(rows(&first), rows(&by_name));
    // The module changed: made again.
    let key = ResKey::parse("mg_cat_kept", ResType::NSS).unwrap();
    let edit = mg_edit::Edit::SetResource { key, data: Some(b"void main() {}".to_vec()) };
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("Script", vec![edit])).unwrap();
    assert!(!std::sync::Arc::ptr_eq(&by_name, &categories(&mut app, BlueprintKind::Creature)));
}

/// Saving writes the custom palettes with their blueprints' names as the
/// game reads them: the bytes the names have in the module (an accent in
/// the game's codepage, a color token's bytes), not UTF-8, which the DM's
/// Creator in the game showed as "HipÃ³lito".
#[test]
fn a_saved_module_s_custom_palette_has_names_in_the_game_s_bytes() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-bytes");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let name: &[u8] = b"Hip\xf3lito <c\xfe\x81\x01>rojo</c>";
    let key = ResKey::parse("mg_book", ResType::UTI).unwrap();
    {
        let game = app.game.as_deref().unwrap();
        let torch = game.resman.get_named("nw_it_torch001", ResType::UTI).unwrap();
        let mut g = Gff::read(&torch).unwrap();
        let named = mg_core::LocString::from_text(Language::ENGLISH, mg_core::Gender::Male, name);
        g.root.set("LocalizedName", mg_gff::Value::LocString(named));
        g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
        let data = g.to_bytes().unwrap();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
            "book",
            vec![mg_edit::Edit::SetResource { key, data: Some(data) }],
        )));
    }
    let mut h = window_harness(app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    // The file on disk, read apart from the toolset's own palette reader.
    let saved = Module::open(&path).unwrap();
    let palette = saved.gff(&ResKey::parse("itempalcus", ResType::ITP).unwrap()).unwrap().unwrap();
    fn leaves(list: &[mg_gff::Struct], out: &mut Vec<(String, Vec<u8>)>) {
        for node in list {
            if let Some(r) = node.resref("RESREF") {
                out.push((r.to_string(), node.string("NAME").unwrap_or_default().to_vec()));
            }
            leaves(node.list("LIST").unwrap_or(&[]), out);
        }
    }
    let mut found = Vec::new();
    leaves(palette.root.list("MAIN").unwrap(), &mut found);
    let book = found.iter().find(|(r, _)| r == "mg_book").expect("the book in the palette");
    assert_eq!(book.1, name, "{:?}", String::from_utf8_lossy(&book.1));

    // A module saved by 1.19.3 has the names as UTF-8 in its palette:
    // opened and saved, with nothing changed, it keeps its palette as it
    // is (a save changes the entries of the blueprints changed alone, as
    // Aurora's does); Build's Palettes makes them right.
    let mut broken = Module::open(&path).unwrap();
    let palcus = ResKey::parse("itempalcus", ResType::ITP).unwrap();
    let mut palette = broken.gff(&palcus).unwrap().unwrap();
    fn spoil(list: &mut [mg_gff::Struct]) {
        for node in list {
            if node.resref("RESREF").is_some()
                && let Some(name) = node.string("NAME").map(<[u8]>::to_vec)
            {
                // (As 1.19.3 wrote them: the text, read as Windows-1252, in UTF-8.)
                let text = mg_core::Codepage::WINDOWS_1252.decode(&name).into_owned();
                node.set("NAME", mg_gff::Value::String(text.into_bytes()));
            }
            if let Some(mg_gff::Value::List(children)) = node.get_mut("LIST") {
                spoil(children);
            }
        }
    }
    if let Some(mg_gff::Value::List(main)) = palette.root.get_mut("MAIN") {
        spoil(main);
    }
    broken.set_gff(palcus, &palette).unwrap();
    broken.save().unwrap();
    let mut found = Vec::new();
    let spoiled = Module::open(&path).unwrap().gff(&palcus).unwrap().unwrap();
    leaves(spoiled.root.list("MAIN").unwrap(), &mut found);
    assert_ne!(found.iter().find(|(r, _)| r == "mg_book").unwrap().1, name, "spoiled");
    h.state_mut().open_module(&path);
    h.run();
    assert!(!h.state().ws.as_ref().unwrap().is_modified());
    let spoiled_bytes = Module::open(&path).unwrap().get(&palcus).unwrap().to_vec();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    let mut saved = Module::open(&path).unwrap();
    assert_eq!(saved.get(&palcus).unwrap(), &spoiled_bytes[..], "a plain save leaves it");
    let game = h.state().game.clone().unwrap();
    mg_module::palette::rebuild_custom_palettes(&mut saved, &game).unwrap();
    let mut found = Vec::new();
    let repaired = saved.gff(&palcus).unwrap().unwrap();
    leaves(repaired.root.list("MAIN").unwrap(), &mut found);
    let book = found.iter().find(|(r, _)| r == "mg_book").expect("the book in the palette");
    assert_eq!(book.1, name, "built: {:?}", String::from_utf8_lossy(&book.1));
}

/// The custom palette shows what the module's palette lists, as Aurora's
/// does: the entries of the hak's blueprints (a talk-table name read from
/// the talk table), of the override folder's and of one there is no more;
/// such an entry is viewed, not edited. A save after a new blueprint adds
/// its entry and leaves every other as it was (El Grillo's and Jasperre's
/// report: entries of their haks' blueprints deleted, STRREFs turned into
/// names). The module is the Aurora palette probe's
/// (`crates/mg-corpus-tests/tests/aurora_palettes.rs`).
#[test]
fn the_custom_palette_keeps_the_entries_of_hak_blueprints() {
    let root = mg_testkit::corpus!();
    let probe = mg_testkit::aurora_capture!("palettes/before.mod");
    let hak = mg_testkit::aurora_capture!("palettes/mgpal.hak");
    let dir = mg_testkit::scratch_dir("ui-palette-haks");
    let user = user_folder(&dir, &["hak"]);
    std::fs::copy(&hak, user.join("hak/mgpal.hak")).unwrap();
    let path = dir.join("palette_probe.mod");
    std::fs::copy(&probe, &path).unwrap();
    let palcus = ResKey::parse("itempalcus", ResType::ITP).unwrap();
    let before = Module::open(&path).unwrap().gff(&palcus).unwrap().unwrap();
    let mut app = game_app(&root, Some(user));
    app.open_module(&path);
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Item;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = "Drow".into();
    let mut h = harness(app, 900.0, 700.0);
    h.run_steps(4);
    // The hak's blueprint, named from the talk table (its entry's STRREF).
    // (The menu bar has a View and an Edit of its own.)
    let count = |h: &Harness<'_, Moonglow>, label: &str| h.query_all_by_label(label).count();
    let menus = ["View", "Edit", "Delete", "Edit Copy…"].map(|l| count(&h, l));
    h.get_by_label("Drow Full Plate +1").click_secondary();
    h.run_steps(4);
    let now = ["View", "Edit", "Delete", "Edit Copy…"].map(|l| count(&h, l));
    assert_eq!(now, [menus[0] + 1, menus[1], menus[2], menus[3] + 1], "viewed, not edited");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    for (filter, shown) in [("Ghost", "Ghost Sword"), ("Override", "Override Sword")] {
        h.state_mut().palette.filter = filter.into();
        h.run_steps(4);
        assert!(h.query_by_label(shown).is_some(), "{shown} listed");
        // Remove from Palette, on an entry whose blueprint isn't the
        // module's: the entry goes (the blueprint isn't the module's to
        // delete); Undo puts it back.
        h.get_by_label(shown).click_secondary();
        h.run_steps(4);
        assert!(h.query_by_label("Delete").is_none(), "not the module's to delete");
        h.get_by_label("Remove from Palette").click();
        h.run_steps(4);
        assert!(h.query_by_label(shown).is_none(), "{shown} taken out");
        assert!(h.state().ws.as_ref().unwrap().is_modified());
        h.state_mut().actions.push(mg_ui::Action::Undo);
        h.run_steps(4);
        assert!(h.query_by_label(shown).is_some(), "{shown} back");
    }
    // The module's own blueprint has no Remove from Palette (Delete
    // takes its entry with it).
    h.state_mut().palette.filter = "Potion".into();
    h.run_steps(4);
    let potion = h.query_all_by_label_contains("Potion").next().unwrap().accesskit_node().label();
    h.get_by_label(potion.unwrap().as_str()).click_secondary();
    h.run_steps(4);
    assert!(h.query_by_label("Remove from Palette").is_none());
    h.key_press(egui::Key::Escape);
    h.run_steps(4);

    // A new blueprint, then Save: its entry added, every other as it was.
    {
        let game = h.state().game.clone().unwrap();
        let torch = game.resman.get_named("nw_it_torch001", ResType::UTI).unwrap();
        let mut g = Gff::read(&torch).unwrap();
        let named = mg_core::LocString::from_text(Language::ENGLISH, mg_core::Gender::Male, "Axe");
        g.root.set("LocalizedName", mg_gff::Value::LocString(named));
        g.root.set("PaletteID", mg_gff::Value::Byte(36));
        let key = ResKey::parse("mg_axe", ResType::UTI).unwrap();
        g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
        let data = g.to_bytes().unwrap();
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
            "axe",
            vec![mg_edit::Edit::SetResource { key, data: Some(data) }],
        )));
    }
    h.run_steps(4);
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(4);
    let mut saved = Module::open(&path).unwrap().gff(&palcus).unwrap().unwrap();
    fn take(list: &mut Vec<mg_gff::Struct>, resref: &str) -> Option<mg_gff::Struct> {
        let at =
            list.iter().position(|n| n.resref("RESREF").is_some_and(|r| r.to_string() == resref));
        match at {
            Some(i) => Some(list.remove(i)),
            None => list.iter_mut().find_map(|n| take(n.list_mut("LIST")?, resref)),
        }
    }
    let axe = take(saved.root.list_mut("MAIN").unwrap(), "mg_axe").expect("the axe's entry");
    assert_eq!(axe.string("NAME"), Some(&b"Axe"[..]));
    // Every other entry as it was (the category the axe went into put in
    // order by name, as Aurora's save puts it).
    fn entries(list: &[mg_gff::Struct], out: &mut Vec<String>) {
        for n in list {
            match n.resref("RESREF") {
                Some(_) => out.push(format!("{n:?}")),
                None => entries(n.list("LIST").unwrap_or(&[]), out),
            }
        }
    }
    let (mut now, mut was) = (Vec::new(), Vec::new());
    entries(saved.root.list("MAIN").unwrap(), &mut now);
    entries(before.root.list("MAIN").unwrap(), &mut was);
    now.sort();
    was.sort();
    assert!(now == was, "every other entry as it was");
}

/// A blueprint copied with a tag another blueprint has is said in the
/// Copy window (not stopping it) and in the log, as a paste's tags are
/// weighed: with Options › General › Show duplicate tags warning on, a
/// tag typed there; the original's kept asks nothing (as Aurora's Edit
/// Copy); where the project wants it unique, or warns of any tag, either.
#[test]
fn a_blueprint_copied_with_another_s_tag_is_said() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-copy-tag");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.settings.warn_duplicate_tags = true;
    // Two waypoint blueprints of the module's: one tagged KZ_GATE.
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get(&ResKey::parse("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let mut edits = Vec::new();
    for (name, tag) in [("kz_gate", "KZ_GATE"), ("kz_well", "KZ_WELL")] {
        let mut g = Gff::read(&data).unwrap();
        g.root.set("TemplateResRef", mg_gff::Value::resref(ResRef::from_str(name).unwrap()));
        g.root.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
        let key = ResKey::parse(name, ResType::UTW).unwrap();
        edits.push(mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) });
    }
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    let well = ResKey::parse("kz_well", ResType::UTW).unwrap();
    let said = |h: &mut Harness<'_, Moonglow>, tag: &str| {
        use egui_kittest::kittest::NodeT;
        h.state_mut().copy_as.as_mut().unwrap().tag = Some(tag.into());
        h.run();
        h.query_by_label_contains("what is placed from either has it").map(|n| {
            n.accesskit_node().label().or_else(|| n.accesskit_node().value()).unwrap_or_default()
        })
    };
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(well));
    h.run();
    assert_eq!(said(&mut h, "KZ_WELL"), None, "the original's kept");
    assert_eq!(
        said(&mut h, "KZ_GATE").as_deref(),
        Some("KZ_GATE is kz_gate.utw's tag too: what is placed from either has it")
    );
    assert_eq!(said(&mut h, "KZ_NEW"), None, "a tag of its own");
    // Where the project wants it unique, the original's kept too.
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.unique =
        mg_module::project_file::Patterns::new(&["KZ_*"]).unwrap();
    assert_eq!(
        said(&mut h, "KZ_WELL").as_deref(),
        Some(
            "KZ_WELL is kz_well.utw's tag too: what is placed from either has it (the project \
             wants KZ_* unique)"
        )
    );
    // Not stopping the copy (Enter makes it); said in the log once made.
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let copy = h.state().log.entries.iter().any(|e| e.1.contains("kz_well.utw's tag too"));
    assert!(copy, "in the log");
    assert!(h.state().copy_as.is_none(), "copied");
}

#[test]
fn palette_edit_copy_and_delete() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    show_palette(&mut app);
    // The standard waypoints: the "Tavern" waypoint (nw_wp_tavern).
    let tavern = app.game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    app.palette.tiles = false;
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    // Seen collapsed first, as a builder opening the palette would; finding
    // it opens its categories.
    assert!(h.query_by_label(&tavern).is_none());
    h.state_mut().palette.filter = "nw_wp_tavern".into();
    h.run();
    h.get_by_label(&tavern).click_secondary();
    h.run();
    // View opens the game's own to look at: a change made there isn't kept
    // and the module doesn't get the blueprint.
    let stock = ResKey::parse("nw_wp_tavern", ResType::UTW).unwrap();
    // (The palette's View: the menu bar has a View too.)
    h.get_all_by_label("View").last().unwrap().click();
    h.run();
    assert!(h.state().dock.find_tab(&Tab::Blueprint(stock)).is_some());
    assert!(h.query_by_label_contains("the game's blueprint").is_some());
    let set = mg_edit::Edit::SetField {
        key: stock,
        path: mg_edit::GffPath::root(),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(b"MINE".to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![set])));
    h.run();
    let ws = h.state().ws.as_ref().unwrap();
    assert!(!ws.module.contains(&stock) && !ws.is_modified(), "nothing of it is the module's");
    close_windows(&mut h);
    h.run();
    // Edit Copy asks for the copy's ResRef and Tag, offering a free one.
    h.get_by_label(&tavern).click_secondary();
    h.run();
    h.get_by_label("Edit Copy…").click();
    h.run();
    let draft = h.state().copy_as.clone().expect("the Copy window");
    // As Aurora's Edit Copy names it: without `nw_`, numbered past it.
    assert_eq!(draft.resref, "wp_tavern001");
    let tag = draft.tag.expect("a waypoint has a tag");
    h.state_mut().copy_as.as_mut().unwrap().tag = Some("MY_TAVERN".into());
    h.get_by_label("Create Copy").click();
    settle(&mut h);
    // A copy in the module, shown in the Custom palette.
    let copy = ResKey::parse("wp_tavern001", ResType::UTW).unwrap();
    let gff = h.state_mut().ws.as_mut().unwrap().doc(&copy).unwrap().clone();
    assert_eq!(gff.root.resref("TemplateResRef").unwrap().to_string(), "wp_tavern001");
    assert_eq!(gff.root.string("Tag"), Some(&b"MY_TAVERN"[..]), "not {tag}");
    assert!(h.state().palette.custom);
    // Custom palettes list blueprints under their own names.
    let name = mg_module::palette::blueprint_name(
        mg_module::palette::BlueprintKind::Waypoint,
        &gff.root,
        h.state().game.as_deref().unwrap(),
    );
    // (The copy's editor, opened in a window, closed first; the filter
    // finds the copy, which has no `nw_`.)
    close_windows(&mut h);
    h.state_mut().palette.filter = "wp_tavern001".into();
    h.run();
    palette_row(&h, &name).click_secondary();
    h.run();
    h.get_by_label("Delete").click();
    h.run();
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&copy));
    // Undo brings it back.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&copy));
}

/// Edit Copy's copy opens in its window, and the window's Cancel (or
/// Escape) takes the copy back with what was changed in it, as one step:
/// no copy and no palette entry, as Aurora's Edit Copy, which makes the
/// copy at OK, leaves (captured, `edit-copy-cancel/`); Undo brings it back
/// with its changes. OK keeps it (a builder trying properties to see the
/// cost, 2026-11-04).
#[test]
fn edit_copy_s_cancel_takes_the_copy_back() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-copy-cancel");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    show_palette(&mut app);
    let tavern = app.game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    app.palette.tiles = false;
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    // Edit Copy of the standard Tavern waypoint, its copy made: its key.
    let copy = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().palette.custom = false;
        h.state_mut().palette.filter = "nw_wp_tavern".into();
        h.run();
        palette_row(h, &tavern).click_secondary();
        h.run();
        h.get_by_label("Edit Copy…").click();
        h.run();
        let draft = h.state_mut().copy_as.as_mut().expect("the Copy window");
        draft.tag = Some("MY_TAVERN".into());
        let key = ResKey::parse(&draft.resref, ResType::UTW).unwrap();
        h.get_by_label("Create Copy").click();
        h.run_steps(3);
        assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "made");
        assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_some(), "its window opened");
        key
    };
    let has = |h: &Harness<'_, Moonglow>, key: &ResKey| {
        h.state().ws.as_ref().unwrap().module.contains(key)
    };
    let open = |h: &Harness<'_, Moonglow>, key| h.state().dock.find_tab(&Tab::Blueprint(key));
    // The custom palette's entries found by the copy's resref.
    let listed = |h: &mut Harness<'_, Moonglow>, key: &ResKey| {
        h.state_mut().palette.custom = true;
        h.state_mut().palette.filter = key.resref.to_string();
        h.run();
        h.query_by_label("MY_TAVERN").is_some() || h.query_by_label(&tavern).is_some()
    };

    // Cancel, with the copy's tag changed in its window: no copy.
    let key = copy(&mut h);
    assert_eq!(key.resref.to_string(), "wp_tavern001");
    h.get_all_by_value("MY_TAVERN").find(is_input).expect("the tag's field").click();
    h.run();
    h.key_press(egui::Key::End);
    h.get_all_by_value("MY_TAVERN").find(is_input).unwrap().type_text("_X");
    h.run();
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(!has(&h, &key), "Cancel takes the copy back");
    assert!(open(&h, key).is_none(), "and closes its window");
    assert!(h.state().palette.selected.is_none(), "nothing of it is left to place");
    assert!(!listed(&mut h, &key), "nor in the custom palette");
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.can_undo(), Some("Cancel Changes"), "one step");
    // Undo brings it back, with the tag typed.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(has(&h, &key), "Undo brings it back");
    let tag = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().root.string("Tag");
    assert_eq!(tag.map(<[u8]>::to_vec), Some(b"MY_TAVERN_X".to_vec()), "with its change");
    assert!(listed(&mut h, &key), "and its entry");

    // Escape is the window's Cancel.
    let key = copy(&mut h);
    assert_eq!(key.resref.to_string(), "wp_tavern002", "the first is there again");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!has(&h, &key) && open(&h, key).is_none(), "Escape takes it back");

    // OK keeps it, and so does closing its tab.
    let key = copy(&mut h);
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert!(has(&h, &key) && open(&h, key).is_none(), "OK keeps it");
    assert!(listed(&mut h, &key));
    let key = copy(&mut h);
    close_windows(&mut h);
    h.run_steps(3);
    assert!(has(&h, &key), "its tab closed keeps it");
    let key = copy(&mut h);
    click_tab_close(&mut h, &Tab::Blueprint(key));
    h.run_steps(3);
    assert!(has(&h, &key) && open(&h, key).is_none(), "and so does its close button");

    // With "Closing a window cancels its changes", its close button is its Cancel:
    // no copy (as Aurora's close button leaves none), back with Undo.
    h.state_mut().settings.close_cancels = true;
    let key = copy(&mut h);
    click_tab_close(&mut h, &Tab::Blueprint(key));
    h.run_steps(3);
    assert!(!has(&h, &key) && open(&h, key).is_none(), "its close button takes the copy back");
    assert!(h.state().palette.selected.is_none(), "nothing of it is left to place");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Cancel Changes"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(has(&h, &key), "Undo brings it back");
}

#[test]
fn palette_finds_by_tag_keeps_favorites_and_moves_between_categories() {
    use mg_edit::{Command, Edit};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-more");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    // Gate A (tag MG_SECRET_GATE) in Waypoints, Gate B in Custom 1.
    let keys: Vec<ResKey> = ["mg_gate_a", "mg_gate_b"]
        .iter()
        .map(|n| ResKey::parse(n, ResType::UTW).unwrap())
        .collect();
    let edits = keys
        .iter()
        .zip([("Gate A", "MG_SECRET_GATE", 5u8), ("Gate B", "MG_PLAIN", 0)])
        .map(|(k, (name, tag, cat))| {
            let mut g = base.clone();
            g.root.set("TemplateResRef", mg_gff::Value::resref(k.resref));
            let ls = LocString::from_text(Language::ENGLISH, Gender::Male, name);
            g.root.set("LocalizedName", mg_gff::Value::LocString(ls));
            g.root.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
            g.root.set("PaletteID", mg_gff::Value::Byte(cat));
            Edit::SetResource { key: *k, data: Some(g.to_bytes().unwrap()) }
        })
        .collect();
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    app.palette.tiles = false;
    app.palette.custom = true;
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    // Found by its tag, a word at a time.
    h.state_mut().palette.filter = "secret gate".into();
    h.run();
    h.get_by_label("Gate A");
    assert!(h.query_by_label("Gate B").is_none());
    // Letters in order, when nothing has the words.
    h.state_mut().palette.filter = "gtb".into();
    h.run();
    h.get_by_label("No exact matches: close ones");
    h.get_by_label("Gate B");
    assert!(h.query_by_label("Gate A").is_none());
    // A favorite, shown first. (The search cleared, the categories are
    // closed again, as they were: Expand All opens them.)
    h.state_mut().palette.filter.clear();
    h.run();
    assert!(h.query_by_label("Gate A").is_none(), "closed again");
    // (The palette's, under its search: the module tree has one too.)
    let search = search_rect(&h, "Search name, tag, resref");
    let below = |n: &egui_kittest::Node<'_>| (n.rect().top() - search.bottom()).abs();
    let expand = h
        .get_all_by_label("Expand All")
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .min_by(|a, b| below(a).total_cmp(&below(b)));
    expand.expect("Expand All").click();
    h.run();
    h.get_by_label("Gate A").click_secondary();
    h.run();
    h.get_by_label("Add to Favorites").click();
    h.run();
    assert_eq!(h.state().settings.palette_favorites, ["utw:mg_gate_a"]);
    h.get_by_label("Favorites (1)");
    // Dragged onto Custom 1, it moves there (one undoable step).
    // (Expand All opened the categories; they stay open.)
    if h.query_by_label("Custom 1 (1)").is_none() {
        h.get_by_label("Special").click();
        h.run();
    }
    // (Marked with a bookmark before its name: the favorite's row.)
    let marked = |n: &egui_kittest::Node<'_>| icon_drawn(&h, mg_uikit::Icon::Bookmark, n.rect());
    let from = h.get_all_by_label("Gate A").filter(marked).last().expect("its bookmarked row");
    let from = from.rect().center();
    let to = h.get_by_label("Custom 1 (1)").rect().center();
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    h.hover_at(from + egui::vec2(10.0, 4.0));
    h.run();
    h.hover_at(to);
    h.run();
    h.drop_at(to);
    h.run();
    h.run();
    let category = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&keys[0]).unwrap().root.integer("PaletteID")
    };
    assert_eq!(category(&mut h), Some(0));
    h.get_by_label("Custom 1 (2)");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(category(&mut h), Some(5));
}

/// Options › General › Hide empty categories in the palettes leaves out
/// the categories with no blueprint in them or under them, a search's
/// matches still shown; off, every category is listed, as Aurora lists
/// them (the owner's ask, 2026-11-07).
#[test]
fn empty_palette_categories_are_hidden_when_asked() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-hide-empty");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let mut g = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let key = ResKey::parse("mg_gate", ResType::UTW).unwrap();
    g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
    let ls = LocString::from_text(Language::ENGLISH, Gender::Male, "Gate");
    g.root.set("LocalizedName", mg_gff::Value::LocString(ls));
    // (Custom 1, under Special.)
    g.root.set("PaletteID", mg_gff::Value::Byte(0));
    let edit = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("setup", vec![edit])).unwrap();
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    app.palette.tiles = false;
    app.palette.custom = true;
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    let search = search_rect(&h, "Search name, tag, resref");
    let below = |n: &egui_kittest::Node<'_>| (n.rect().top() - search.bottom()).abs();
    let expand = h
        .get_all_by_label("Expand All")
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .min_by(|a, b| below(a).total_cmp(&below(b)));
    expand.expect("Expand All").click();
    h.run();
    h.get_by_label("Custom 1 (1)");
    assert!(h.query_by_label("Custom 2").is_some(), "an empty category, listed");
    h.state_mut().settings.palette_hides_empty = true;
    h.run();
    assert!(h.query_by_label("Custom 2").is_none(), "left out");
    h.get_by_label("Custom 1 (1)");
    h.get_by_label("Gate");
    // (Special holds Custom 1: it stays.)
    assert!(h.query_by_label_contains("Special").is_some());
    // A search shows its matches as before.
    h.state_mut().palette.filter = "gate".into();
    h.run();
    h.get_by_label("Gate");
    h.state_mut().palette.filter.clear();
    h.state_mut().settings.palette_hides_empty = false;
    h.run();
    assert!(h.query_by_label("Custom 2").is_some(), "listed again");
}

/// GitHub issue 16: the palette's header. The types are one row of icons
/// (a dropdown in a pane too narrow for it), the one shown named under
/// it; the search says what it looks in and has a button to clear it; the
/// list's toolbar counts its blueprints and keeps the rarer commands
/// under "more".
#[test]
fn the_palette_s_header() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-palette-header");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, 1800.0, 900.0);
    h.run_steps(3);
    // The row of icons: a click on the door shows the doors, named.
    // (All of it inside the Right Dock, at the width it has at first.)
    let pane = right_dock_rect(&h);
    let last = h.get_by_label("Palette types").get_by_label("Prefabs").rect();
    assert!(last.right() <= pane.right() && last.left() > pane.left(), "{last:?} in {pane:?}");
    palette_type(&mut h, "Doors");
    h.run_steps(2);
    assert_eq!(h.state().palette.kind, mg_module::palette::BlueprintKind::Door);
    // Named above the list: the heading, the one "Doors" outside the
    // types' row and the area toolbar (whose filter is "Show Doors").
    let in_types = |n: &egui_kittest::Node<'_>| in_group(n, "Palette types");
    let headings: Vec<_> = h.query_all_by_label("Doors").filter(|n| !in_types(n)).collect();
    assert_eq!(headings.len(), 1, "the doors, named in the heading");
    assert_eq!(headings[0].accesskit_node().role(), egui::accesskit::Role::Label);
    assert!(headings[0].rect().top() > last.bottom(), "under the types");
    // How many the list has; a search that finds none, and cleared.
    let count = |h: &Harness<'_, Moonglow>| -> usize {
        let counts = h.query_all_by_label_contains(" item").filter_map(|n| {
            let node = n.accesskit_node();
            let text = node.value().or(node.label()).unwrap_or_default();
            text.split(' ').next()?.parse().ok()
        });
        { counts }.next().expect("the count")
    };
    let all = count(&h);
    assert!(all > 10, "{all} doors");
    assert!(h.query_by_label("Clear").is_none());
    type_into_hint(&mut h, "Find", "zzzzqq");
    h.run_steps(2);
    assert!(count(&h) < 5);
    h.get_by_label("Clear").click();
    h.run_steps(2);
    assert!(h.state().palette.filter.is_empty());
    assert_eq!(count(&h), all);
    // The rarer commands are under "more".
    assert!(h.query_by_label("Categories…").is_none());
    palette_more(&h).click();
    h.run();
    h.get_by_label("Categories…");
}

/// The arrow keys step through a blueprint's palette category too, as
/// through any list of choices (the list once had them alone).
#[test]
fn arrow_keys_step_through_a_palette_category() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "category_arrows", ResType::UTP)
    else {
        return;
    };
    h.run();
    let category = |h: &mut Harness<'_, Moonglow>| field(h, &key).integer("PaletteID");
    let before = category(&mut h);
    // The Category dropdown: the one beside its label.
    let line = h.get_by_label("Category").rect().center().y;
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .map(|n| n.rect().center())
        .find(|c| (c.y - line).abs() < 6.0)
        .expect("the Category dropdown");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run();
    // (The chest's may be the last category: then Up is the one to try.)
    let (mut step, mut back) = (egui::Key::ArrowDown, egui::Key::ArrowUp);
    h.key_press(step);
    h.run();
    if category(&mut h) == before {
        (step, back) = (back, step);
        h.key_press(step);
        h.run();
    }
    assert_ne!(category(&mut h), before, "another category, by {step:?}");
    h.key_press(back);
    h.run();
    assert_eq!(category(&mut h), before, "and back, by {back:?}");
}

/// Palette › Categories…: a category of the module's own, which its
/// blueprints can then be given; one with blueprints in it isn't removed.
#[test]
fn a_module_gets_palette_categories_of_its_own() {
    use mg_module::palette::BlueprintKind;
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_cat", ResType::UTP) else {
        return;
    };
    h.run();
    let skeleton = BlueprintKind::Placeable.skeleton_key();
    let own = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&skeleton).ok().map(mg_module::palette::Palette::read)
    };
    assert!(own(&mut h).is_none(), "the game's categories, to begin with");
    {
        let app = h.state_mut();
        // (The chest's editor, a window, would lie over the palette.)
        close_tab(app, &Tab::Blueprint(key));
        show_palette(app);
        app.palette.kind = BlueprintKind::Placeable;
        app.palette.tiles = false;
        app.palette.custom = true;
    }
    h.run();
    palette_more(&h).click();
    h.run();
    h.get_by_label("Categories…").click();
    h.run();
    h.get_by_label("The game's categories. A change gives the module categories of its own.");
    // Nothing to keep yet.
    type_into_hint(&mut h, "a category's or group's name", "Ruins");
    h.get_by_label("Add Category").click();
    h.run();
    let ruins = h.state().palette_categories.as_ref().unwrap().selected.clone().expect("chosen");
    // With a row chosen and the pointer resting on it, the wheel still
    // scrolls the list.
    let top_of = |h: &Harness<'_, Moonglow>, label: &str| {
        h.query_all_by_label_contains("  (")
            .find(|n| n.accesskit_node().label().is_some_and(|l| l == label))
            .map(|n| n.rect().top())
    };
    let (third, third_rect) = {
        let mut rows: Vec<(String, egui::Rect)> = h
            .query_all_by_label_contains("  (")
            .filter_map(|n| Some((n.accesskit_node().label()?, n.rect())))
            .collect();
        rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        rows[2].clone()
    };
    let chosen = h.state().palette_categories.as_ref().unwrap().selected.clone();
    h.hover_at(third_rect.center());
    h.event(egui::Event::PointerButton {
        pos: third_rect.center(),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.event(egui::Event::PointerButton {
        pos: third_rect.center(),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    // (Long enough for a tooltip, had the row one.)
    h.run_steps(90);
    assert_ne!(h.state().palette_categories.as_ref().unwrap().selected, chosen, "chosen");
    let was = top_of(&h, &third).unwrap();
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -120.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(30);
    let now = top_of(&h, &third).unwrap();
    assert!(now < was - 40.0, "the list scrolled: {was} to {now}");
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 400.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(30);
    // (The category added last is chosen again, for what follows.)
    h.state_mut().palette_categories.as_mut().unwrap().selected = chosen;
    h.run();

    // A row dragged onto the upper half of the first goes before it.
    let rows = |h: &Harness<'_, Moonglow>| -> Vec<(String, egui::Rect)> {
        let mut rows: Vec<(String, egui::Rect)> = h
            .query_all_by_label_contains("  (")
            .filter_map(|n| Some((n.accesskit_node().label()?, n.rect())))
            .collect();
        rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        rows
    };
    let before = rows(&h);
    // (The second of the list: the new category is at its end, out of
    // sight until the list is scrolled.)
    let (moved, dragged) = before[1].clone();
    let first = before[0].1;
    let button = egui::PointerButton::Primary;
    let modifiers = egui::Modifiers::NONE;
    let (from, to) = (dragged.center(), first.center() - egui::vec2(0.0, first.height() * 0.3));
    h.hover_at(from);
    h.run();
    h.event(egui::Event::PointerButton { pos: from, button, pressed: true, modifiers });
    h.run_steps(2);
    // (Held near the list's edge, a dragged row keeps it scrolling: frames
    // are counted, not waited out.)
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
        h.run_steps(2);
    }
    h.event(egui::Event::PointerButton { pos: to, button, pressed: false, modifiers });
    h.run_steps(3);

    // Dragged to the list's lower edge and held there, a row scrolls the
    // list: what was out of sight below comes up.
    let seen = |h: &Harness<'_, Moonglow>| top_of(h, &third).unwrap();
    let (top, grab) = {
        let r = rows(&h);
        (seen(&h), r[1].1.center())
    };
    let edge = egui::pos2(grab.x, grab.y + 400.0);
    h.hover_at(grab);
    h.run_steps(2);
    h.event(egui::Event::PointerButton { pos: grab, button, pressed: true, modifiers });
    h.run_steps(2);
    for k in 1..=4 {
        h.hover_at(grab + (edge - grab) * (k as f32 / 4.0));
        h.run_steps(2);
    }
    h.run_steps(20);
    assert!(seen(&h) < top - 60.0, "the list scrolled as the row was held at its edge");
    // Still held, away from the edges, the wheel scrolls the list too.
    let middle = egui::pos2(grab.x, grab.y + 150.0);
    h.hover_at(middle);
    h.run_steps(3);
    let scrolled = seen(&h);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 200.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers,
    });
    h.run_steps(20);
    assert!(seen(&h) > scrolled + 40.0, "the wheel scrolls the list while a row is held");
    // (Let go where nothing takes it: the order stays.)
    h.key_press(egui::Key::Escape);
    h.event(egui::Event::PointerButton { pos: middle, button, pressed: false, modifiers });
    h.run_steps(3);
    let after = rows(&h);
    assert_eq!(after[0].0, moved, "moved to the top");
    assert_eq!(after[1].0, before[0].0);
    let first_category = moved.split("  (").next().unwrap().to_string();
    h.get_by_label("OK").click();
    h.run();
    let palette = own(&mut h).expect("the module has its own skeleton now");
    let game = h.state().game.clone().unwrap();
    let categories = palette.categories(&game);
    let id = categories.iter().find(|(_, name)| name == "Ruins").expect("the new category").0;
    assert_eq!(categories[0].1, first_category, "the Category lists follow the order given");
    assert!(categories.iter().any(|(_, name)| name.ends_with("Custom 1")), "the game's stay");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Palette categories"));

    // The chest, given the category: listed under it in the custom palette.
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "PaletteID".into(),
        value: Some(mg_gff::Value::Byte(id)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Category", vec![edit])));
    h.run();
    assert!(h.query_by_label("Ruins (1)").is_some(), "the custom palette has the category");

    // With a blueprint in it, Remove asks where the blueprint goes;
    // Keep It keeps it, Cancel moves nothing.
    let reopen = |h: &mut Harness<'_, Moonglow>| {
        palette_more(h).click();
        h.run();
        h.get_by_label("Categories…").click();
        h.run();
        h.get_by_label("This module's own categories, kept in the module.");
        h.state_mut().palette_categories.as_mut().unwrap().selected = Some(ruins.clone());
        h.run();
        h.get_by_label("Remove").click();
        h.run();
        h.get_by_label("1 of the module's blueprint is in it. Move them to:");
    };
    let category_of = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&key).unwrap().root.integer("PaletteID")
    };
    reopen(&mut h);
    assert!(h.get_by_label("Move and Remove").accesskit_node().is_disabled(), "none chosen");
    h.get_by_label("Keep It").click();
    h.run();
    assert!(h.query_by_label("Move and Remove").is_none());
    h.get_by_label("Remove").click();
    h.run();
    h.get_by_label("Move and Remove");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(own(&mut h).unwrap().ids().contains(&id));
    assert_eq!(category_of(&mut h), Some(i64::from(id)), "nothing moved");
    // Moved to the category chosen, and removed: one step with the list,
    // which Undo takes back whole.
    reopen(&mut h);
    let target = categories[0].clone();
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let unchosen = |n: &egui_kittest::Node<'_>| {
        n.accesskit_node().value().is_some_and(|v| v == "choose a category")
    };
    h.query_all(combo).find(unchosen).expect("the categories' dropdown").click();
    h.run();
    h.get_all_by_label(&target.1).last().unwrap().click();
    h.run();
    h.get_by_label("Move and Remove").click();
    h.run();
    assert!(h.query_by_label("Ruins  (category 0)").is_none());
    h.get_by_label("OK").click();
    h.run();
    assert!(!own(&mut h).unwrap().ids().contains(&id), "removed");
    assert_eq!(category_of(&mut h), Some(i64::from(target.0)), "the chest moved");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Palette categories"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(own(&mut h).unwrap().ids().contains(&id), "back");
    assert_eq!(category_of(&mut h), Some(i64::from(id)), "and the chest in it");
}

/// Add Category… on the Custom palette's right-click menus: Palette
/// Categories opens with the keyboard in an empty Name and the new one's
/// place chosen, a category's and a group's and, in the room under the
/// list, the top. Nothing changes until it is added and OK; a window up
/// keeps its changes. The Standard palette, a blueprint's row and a
/// project's groupings have none.
#[test]
fn add_category_opens_the_window_at_its_place() {
    use mg_module::palette::BlueprintKind;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-add-category");
    let path = sample_module(&dir);
    std::fs::write(dir.join("sample.moonglow.toml"), GROUPINGS).unwrap();
    std::fs::write(dir.join("palette_kinds.toml"), "").unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let mut g = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let key = ResKey::parse("mg_gate", ResType::UTW).unwrap();
    g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
    let ls = LocString::from_text(Language::ENGLISH, Gender::Male, "Gate");
    g.root.set("LocalizedName", mg_gff::Value::LocString(ls));
    g.root.set("PaletteID", mg_gff::Value::Byte(0));
    let edit = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("setup", vec![edit])).unwrap();
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Waypoint;
    app.palette.tiles = false;
    app.palette.custom = true;
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    let fold = |h: &mut Harness<'_, Moonglow>, button: &str| {
        let search = search_rect(h, "Search name, tag, resref");
        let below = |n: &egui_kittest::Node<'_>| (n.rect().top() - search.bottom()).abs();
        let all = h
            .get_all_by_label(button)
            .filter(|n| n.accesskit_node().bounding_box().is_some())
            .min_by(|a, b| below(a).total_cmp(&below(b)));
        all.expect(button).click();
        settle(h);
    };
    let expand = |h: &mut Harness<'_, Moonglow>| fold(h, "Expand All");
    expand(&mut h);
    const ADD: &str = "Add Category…";
    let menu = |h: &mut Harness<'_, Moonglow>, row: &str| {
        // (Not the window's rows, which say what they are.)
        let mut rows = headers(h, row).into_iter().filter(|r| !r.0.contains("  ("));
        let label = rows.next().expect("the row").0;
        palette_row(h, &label).click_secondary();
        h.run();
    };
    let dismiss = |h: &mut Harness<'_, Moonglow>| {
        h.key_press(egui::Key::Escape);
        settle(h);
    };
    // The window at its place: the node chosen, as named in its list.
    let chosen = |h: &Harness<'_, Moonglow>| {
        let w = h.state().palette_categories.as_ref().expect("the window");
        assert_eq!(w.name, "");
        let mut list = w.skeleton.root.list("MAIN").unwrap();
        let mut ids = Vec::new();
        for &i in w.selected.iter().flatten() {
            ids.push(list[i].integer("ID"));
            list = list[i].list("LIST").unwrap_or(&[]);
        }
        ids
    };
    let typed_in = |h: &Harness<'_, Moonglow>| {
        let focused = egui_kittest::kittest::by()
            .predicate(|n: &egui_kittest::kittest::AccessKitNode<'_>| n.is_focused());
        h.query_all(focused)
            .next()
            .and_then(|n| n.accesskit_node().placeholder().map(str::to_owned))
    };
    let shot = |h: &mut Harness<'_, Moonglow>, name: &str, scales: &[f32]| {
        let Some(dir) = shot_dir("ui-add-category") else { return };
        mg_testkit::gpu::hold();
        let dir = dir.parent().unwrap().join("ui-add-category-kept");
        std::fs::create_dir_all(&dir).unwrap();
        for &ppp in scales {
            h.set_pixels_per_point(ppp);
            h.run();
            let _ = h.render().map(|img| img.save(dir.join(format!("{name}-{ppp}x.png"))));
        }
    };
    let name_hint = "a category's or group's name";

    // (A menu closes as the scale changes: it is opened at each.)
    if shot_dir("ui-add-category").is_some() {
        for ppp in [2.0, 1.0] {
            h.set_pixels_per_point(ppp);
            settle(&mut h);
            menu(&mut h, "Custom 1 (");
            shot(&mut h, "menu", &[ppp]);
            dismiss(&mut h);
        }
    }

    // A category: beside it.
    menu(&mut h, "Custom 1 (");
    h.get_by_label(ADD).click();
    settle(&mut h);
    assert_eq!(chosen(&h).last(), Some(&Some(0)));
    assert!(chosen(&h).len() > 1, "in its group");
    assert_eq!(typed_in(&h).as_deref(), Some(name_hint), "the keyboard is in Name");
    shot(&mut h, "window", &[2.0, 1.0]);
    // Enter adds nothing, and the keyboard is not held there.
    let skeleton = h.state().palette_categories.as_ref().unwrap().skeleton.clone();
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(typed_in(&h), None, "taken once");
    assert!(
        h.state().palette_categories.as_ref().unwrap().skeleton.to_bytes().unwrap()
            == skeleton.to_bytes().unwrap()
    );
    // Up with a category added: another place, what was added kept.
    type_into_hint(&mut h, name_hint, "Ruins");
    h.get_by_label("Add Category").click();
    settle(&mut h);
    let ruins = h.state().palette_categories.as_ref().unwrap().selected.clone().unwrap();
    menu(&mut h, "Special");
    h.get_by_label(ADD).click();
    settle(&mut h);
    assert_eq!(chosen(&h), [None], "the group");
    assert_eq!(
        ruins[..ruins.len() - 1],
        h.state().palette_categories.as_ref().unwrap().selected.clone().unwrap()[..]
    );
    h.get_by_label_contains("Ruins  (category ");
    assert_eq!(typed_in(&h).as_deref(), Some(name_hint));
    // Another kind, with changes here: they stay.
    h.state_mut().palette.kind = BlueprintKind::Store;
    settle(&mut h);
    expand(&mut h);
    menu(&mut h, "Special");
    h.get_by_label(ADD).click();
    settle(&mut h);
    assert_eq!(h.state().palette_categories.as_ref().unwrap().kind, BlueprintKind::Waypoint);
    // Cancel leaves nothing.
    h.state_mut().palette.kind = BlueprintKind::Waypoint;
    settle(&mut h);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().palette_categories.is_none());
    let own = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&BlueprintKind::Waypoint.skeleton_key()).is_ok()
    };
    assert!(!own(&mut h), "nothing written");

    // A blueprint's row has none; the room under the list, the top.
    palette_row(&h, "Gate").click_secondary();
    h.run();
    h.get_by_label("New Waypoint…");
    assert!(h.query_by_label(ADD).is_none(), "a blueprint's row");
    dismiss(&mut h);
    let dock = right_dock_rect(&h);
    // (At the list's end, over the Properties: under its last row.)
    let room = egui::pos2(dock.center().x, 490.0);
    let secondary = |h: &mut Harness<'_, Moonglow>| {
        h.hover_at(room);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: room,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run();
    };
    // Another kind's that can't be opened (its skeleton is no GFF): the
    // window up stays as it is.
    menu(&mut h, "Special");
    h.get_by_label(ADD).click();
    settle(&mut h);
    type_into_hint(&mut h, name_hint, "Typed");
    let was = h.state().palette_categories.as_ref().unwrap().selected.clone();
    h.state_mut().palette.kind = BlueprintKind::Store;
    settle(&mut h);
    expand(&mut h);
    let broken = BlueprintKind::Store.skeleton_key();
    let set = |h: &mut Harness<'_, Moonglow>, data| {
        let edit = mg_edit::Edit::SetResource { key: broken, data };
        h.state_mut()
            .ws
            .as_mut()
            .unwrap()
            .apply(mg_edit::Command::new("broken", vec![edit]))
            .unwrap();
        settle(h);
    };
    set(&mut h, Some(b"no GFF".to_vec()));
    // (From the room: without a skeleton the palette has no rows.)
    secondary(&mut h);
    h.get_by_label(ADD).click();
    settle(&mut h);
    let w = h.state().palette_categories.as_ref().unwrap();
    assert_eq!((w.kind, &w.name[..], &w.selected), (BlueprintKind::Waypoint, "Typed", &was));
    set(&mut h, None);
    h.state_mut().palette.kind = BlueprintKind::Waypoint;
    settle(&mut h);
    h.get_by_label("Cancel").click();
    settle(&mut h);

    secondary(&mut h);
    h.get_by_label(ADD).click();
    settle(&mut h);
    assert!(chosen(&h).is_empty(), "the top");
    // The whole of it, as a builder does it: a name, Add Category, OK.
    type_into_hint(&mut h, name_hint, "Camps");
    h.get_by_label("Add Category").click();
    settle(&mut h);
    h.get_by_label("OK").click();
    settle(&mut h);
    assert!(own(&mut h));
    assert!(!headers(&h, "Camps").is_empty(), "shown in the palette");

    // The Standard palette has none.
    h.state_mut().palette.custom = false;
    settle(&mut h);
    expand(&mut h);
    let row = headers(&h, "Waypoints (").first().expect("the category").0.clone();
    palette_row(&h, &row).click_secondary();
    h.run();
    assert!(h.query_by_label(ADD).is_none(), "the Standard palette's row");
    dismiss(&mut h);
    // (Folded, its rows end over the room.)
    fold(&mut h, "Collapse All");
    secondary(&mut h);
    assert!(h.query_by_label("New Waypoint…").is_some(), "the room's menu");
    assert!(h.query_by_label(ADD).is_none(), "the Standard palette's room");
    dismiss(&mut h);

    // A project's grouping: none on its groups, the categories in them as
    // ever.
    h.state_mut().palette.custom = true;
    h.state_mut().settings.palette_group_by.insert("utw".into(), "kind".into());
    settle(&mut h);
    expand(&mut h);
    menu(&mut h, "Gates (");
    h.get_by_label("New Waypoint…");
    assert!(h.query_by_label(ADD).is_none(), "a project's group");
    dismiss(&mut h);
    menu(&mut h, "Custom 1 (");
    h.get_by_label(ADD).click();
    settle(&mut h);
    assert_eq!(chosen(&h).last(), Some(&Some(0)));
    h.get_by_label("Cancel").click();
    settle(&mut h);

    // The Gallery's rows have it as the List's.
    h.state_mut().settings.palette_group_by.clear();
    h.state_mut().settings.palette_gallery = true;
    settle(&mut h);
    expand(&mut h);
    menu(&mut h, "Custom 1 (");
    h.get_by_label(ADD);
    dismiss(&mut h);

    // The brush's palette has none.
    h.state_mut().settings.palette_gallery = false;
    h.state_mut().palette.kind = BlueprintKind::Placeable;
    for brush in [false, true] {
        h.state_mut().paint = brush;
        settle(&mut h);
        fold(&mut h, "Collapse All");
        menu(&mut h, "Battlefield");
        h.get_by_label("Update Instances");
        assert_eq!(h.query_by_label(ADD).is_some(), !brush, "the brush {brush}");
        dismiss(&mut h);
    }
}

/// Palette › Categories…: a category named by a talk-table string, shown
/// in each player's language as the game's own are: by a StrRef typed,
/// or by the name typed, moved into the module's own talk table.
#[test]
fn a_palette_category_is_named_by_a_talk_table_string() {
    use mg_module::palette::{BlueprintKind, PaletteName, node_name};
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_strref", ResType::UTP) else {
        return;
    };
    h.run();
    {
        let app = h.state_mut();
        close_tab(app, &Tab::Blueprint(key));
        show_palette(app);
        app.palette.kind = BlueprintKind::Placeable;
        app.palette.tiles = false;
        app.palette.custom = true;
    }
    h.run();
    palette_more(&h).click();
    h.run();
    h.get_by_label("Categories…").click();
    h.run();
    type_into_hint(&mut h, "a category's or group's name", "Ruins");
    h.get_by_label("Add Category").click();
    h.run();
    let path = h.state().palette_categories.as_ref().unwrap().selected.clone().unwrap();
    let name_of = |h: &Harness<'_, Moonglow>| {
        let w = h.state().palette_categories.as_ref().unwrap();
        let mut node = &w.skeleton.root.list("MAIN").unwrap()[path[0]];
        for i in &path[1..] {
            node = &node.list("LIST").unwrap()[*i];
        }
        node_name(node)
    };
    assert!(matches!(name_of(&h), PaletteName::Text(_)));
    // A StrRef typed: the game's talk table's line 5, its text shown
    // beside it.
    type_into_hint(&mut h, "a talk-table line", "5");
    let game = h.state().game.clone().unwrap();
    let five = game.string(mg_core::StrRef(5)).unwrap();
    h.get_by_label(&five);
    h.get_by_label("Name by StrRef").click();
    h.run();
    assert_eq!(name_of(&h), PaletteName::StrRef(5));
    h.get_by_label(&format!("{five}  (category {})", {
        let w = h.state().palette_categories.as_ref().unwrap();
        let mut node = &w.skeleton.root.list("MAIN").unwrap()[path[0]];
        for i in &path[1..] {
            node = &node.list("LIST").unwrap()[*i];
        }
        node.integer("ID").unwrap()
    }));
    // Without the module's own talk table, Move Name to Talk Table is off.
    assert!(h.get_by_label("Move Name to Talk Table").accesskit_node().is_disabled());
    // Kept: the skeleton's node has the StrRef and no name written out.
    h.get_by_label("OK").click();
    h.run();
    let skeleton = BlueprintKind::Placeable.skeleton_key();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let doc = ws.doc(&skeleton).unwrap();
    let palette = mg_module::palette::Palette::read(doc);
    let names: Vec<PaletteName> = palette.nodes.iter().map(|n| n.name.clone()).collect();
    assert!(names.contains(&PaletteName::StrRef(5)), "{names:?}");
}

#[test]
fn add_to_palette_create_waypoint_and_set() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("palette-add") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let items = |r: ResRef| {
            Gff::read(&game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?).ok().map(|g| g.root)
        };
        let placing = Placing { game, item: &items };
        let mut edits = Vec::new();
        for (name, t, x) in
            [("plc_chest1", ResType::UTP, 12.0), ("nw_bandit001", ResType::UTC, 28.0)]
        {
            let at = Placement { position: [x, 30.0, 0.0], rotation: 0.0 };
            let item = instance(&placing, t, &read(name, t), at, &[]).unwrap();
            let (list, _) = mg_module::instances::git_list(t).unwrap();
            edits.push(mg_edit::Edit::InsertItem {
                key: git_key,
                path: mg_edit::GffPath::root(),
                list: list.into(),
                index: 0,
                item,
            });
        }
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let right_click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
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
    };
    let git = |h: &mut Harness<'_, Moonglow>| -> mg_gff::Struct {
        h.state_mut().ws.as_mut().unwrap().doc(&git_key).unwrap().root.clone()
    };

    // Add to Palette on the chest: a new blueprint, which the chest names.
    right_click(&mut h, Vec3::new(12.0, 30.0, 0.3));
    open_submenu(&mut h, "Reuse");
    h.get_by_label("Add to Palette").click();
    h.run_steps(3);
    let chest = git(&mut h).list("Placeable List").unwrap()[0].clone();
    let new = chest.resref("TemplateResRef").unwrap();
    // (`plc_` left off where `chest1` is free, as Aurora names it.)
    assert_eq!(new.to_string(), "chest1");
    let key = ResKey::new(new, ResType::UTP);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "the new blueprint");
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_some(), "its editor opens");
    // Its window's Cancel takes it back, and the chest names its own
    // again, as Aurora's (which makes it at OK) leaves them (captured,
    // `edit-copy-cancel/`); Undo brings both back.
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&key), "taken back");
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_none(), "its editor closed");
    let chest_now = git(&mut h).list("Placeable List").unwrap()[0].clone();
    assert_eq!(chest_now.resref("TemplateResRef").unwrap().to_string(), "plc_chest1");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "Undo brings it back");
    assert_eq!(git(&mut h).list("Placeable List").unwrap()[0], chest, "and names it");
    // Options › General › Open a new blueprint's Properties changes
    // nothing here: its Properties open either way, as Aurora's do.
    h.state_mut().settings.open_new_blueprints = true;
    right_click(&mut h, Vec3::new(12.0, 30.0, 0.3));
    open_submenu(&mut h, "Reuse");
    h.get_by_label("Add to Palette").click();
    h.run_steps(3);
    let again = git(&mut h).list("Placeable List").unwrap()[0].resref("TemplateResRef").unwrap();
    let again = ResKey::new(again, ResType::UTP);
    assert_ne!(again, key, "a second blueprint");
    let open = crate::new_blueprint_properties::opened(&h);
    assert_eq!(open, [again], "its editor opens too, once");
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    h.state_mut().settings.open_new_blueprints = false;

    // Create Waypoint on the bandit, where the menu was opened.
    close_windows(&mut h);
    h.run_steps(3);
    right_click(&mut h, Vec3::new(28.0, 30.0, 0.9));
    h.get_by_label("Create Waypoint").click();
    h.run_steps(3);
    let tag = String::from_utf8_lossy(
        git(&mut h).list("Creature List").unwrap()[0].string("Tag").unwrap(),
    )
    .into_owned();
    let waypoints = git(&mut h).list("WaypointList").unwrap().to_vec();
    assert_eq!(waypoints.len(), 3);
    assert_eq!(waypoints[2].string("Tag").unwrap(), format!("WP_{tag}_01").as_bytes());

    // Create Set on the first two waypoints: Patrol_01, Patrol_02.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    right_click(&mut h, Vec3::new(20.0, 20.0, 0.9));
    h.get_by_label("Create Set…").click();
    h.run_steps(2);
    type_into_hint(&mut h, "set name", "Patrol");
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    let waypoints = git(&mut h).list("WaypointList").unwrap().to_vec();
    assert_eq!(waypoints[0].string("Tag"), Some(&b"Patrol_01"[..]));
    assert_eq!(waypoints[1].string("Tag"), Some(&b"Patrol_02"[..]));
}

#[test]
fn update_instances_remakes_placed_sounds() {
    use mg_edit::{Command, Edit, GffPath};
    let Some((mut h, area)) = area_ui_harness("update-instances") else { return };
    // A custom sound blueprint (a copy of hawkcry) placed twice, then its
    // volume changed.
    let game = h.state().game.as_deref().unwrap();
    let data = game.resman.get(&ResKey::parse("hawkcry", ResType::UTS).unwrap()).unwrap();
    let mut bp = Gff::read(&data).unwrap();
    let key = ResKey::parse("mg_hawk", ResType::UTS).unwrap();
    bp.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
    let none = |_: ResRef| None;
    let placing = mg_module::instances::Placing { game, item: &none };
    let placed: Vec<mg_gff::Struct> = [[10.0, 10.0], [30.0, 20.0]]
        .map(|p| {
            let at = mg_module::instances::Placement { position: [p[0], p[1], 1.5], rotation: 0.0 };
            mg_module::instances::instance(&placing, ResType::UTS, &bp.root, at, &[]).unwrap()
        })
        .to_vec();
    let bytes = bp.to_bytes().unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.apply(Command::new(
        "setup",
        vec![
            Edit::SetResource { key, data: Some(bytes) },
            Edit::SetField {
                key: git,
                path: GffPath::root(),
                label: "SoundList".into(),
                value: Some(mg_gff::Value::List(placed)),
            },
            Edit::SetField {
                key,
                path: GffPath::root(),
                label: "Volume".into(),
                value: Some(mg_gff::Value::Byte(17)),
            },
        ],
    ))
    .unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::for_resource(key).unwrap()));
    h.run_steps(3);
    h.get_by_label("Advanced").click();
    h.run_steps(2);
    h.get_by_label("Update Instances").click();
    h.run_steps(3);
    // The window lists both, every area chosen.
    let draft = h.state().update_draft.clone().expect("the Update Instances window");
    assert_eq!(draft.objects.len(), 2);
    h.get_by_label("Update 2").click();
    h.run_steps(3);
    assert!(h.state().update_draft.is_none());
    let ws = h.state_mut().ws.as_mut().unwrap();
    let sounds = ws.doc(&git).unwrap().root.list("SoundList").unwrap().to_vec();
    assert_eq!(sounds.len(), 2);
    for (s, p) in sounds.iter().zip([[10.0, 10.0], [30.0, 20.0]]) {
        assert_eq!(s.integer("Volume"), Some(17), "made again from the blueprint");
        assert_eq!(
            (s.float("XPosition"), s.float("YPosition")),
            (Some(p[0]), Some(p[1])),
            "where it stood"
        );
    }
}

#[test]
fn palette_updates_the_instances_of_a_selection_and_a_category() {
    use mg_edit::{Command, Edit};
    use mg_module::instances::{Placement, Placing, instance};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-bulk-update");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    // Two trigger blueprints, each placed once with an outline.
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("trackstrigger", ResType::UTT).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let mut edits = Vec::new();
    let mut placed = Vec::new();
    for (i, name) in ["mg_trig_a", "mg_trig_b"].into_iter().enumerate() {
        let key = ResKey::parse(name, ResType::UTT).unwrap();
        let mut bp = base.clone();
        bp.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
        let at = Placement { position: [10.0 + 10.0 * i as f32, 10.0, 0.0], rotation: 0.0 };
        let outline = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0]];
        placed.push(instance(&placing, ResType::UTT, &bp.root, at, &outline).unwrap());
        // The blueprint changes after placing.
        bp.root.set("Tag", mg_gff::Value::String(format!("NEW_{i}").into_bytes()));
        edits.push(Edit::SetResource { key, data: Some(bp.to_bytes().unwrap()) });
    }
    let mut git = Gff::new(*b"GIT ");
    git.root.set("TriggerList", mg_gff::Value::List(placed));
    let git_key = ResKey::parse("start", ResType::GIT).unwrap();
    edits.push(Edit::SetResource { key: git_key, data: Some(git.to_bytes().unwrap()) });
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Trigger;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = "mg_trig".into();
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    let triggers = |h: &mut Harness<'_, Moonglow>| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("TriggerList").unwrap().to_vec()
    };
    let tag = |s: &mg_gff::Struct| String::from_utf8_lossy(s.string("Tag").unwrap()).into_owned();
    let before = triggers(&mut h);
    // Both chosen (Ctrl+click), the second object unticked: one updated.
    // The blueprints' name in the palette, and their category's title.
    let (a, title) = {
        let app = h.state();
        let game = app.game.as_deref().unwrap();
        let kind = mg_module::palette::BlueprintKind::Trigger;
        let gff = mg_module::palette::rebuild_custom_palette(
            &app.ws.as_ref().unwrap().module,
            game,
            kind,
        )
        .unwrap();
        let palette = mg_module::palette::Palette::read(&gff);
        fn find(
            nodes: &[mg_module::palette::PaletteNode],
        ) -> Option<&mg_module::palette::PaletteNode> {
            nodes.iter().find_map(|n| {
                if n.blueprints.iter().any(|b| b.resref.to_string() == "mg_trig_a") {
                    Some(n)
                } else {
                    find(&n.children)
                }
            })
        }
        let category = find(&palette.nodes).unwrap();
        let names: Vec<String> = category.blueprints.iter().map(|b| b.name.text(game)).collect();
        assert_eq!(names[0], names[1], "copies of one blueprint share its name");
        let title = format!("{} ({})", category.name.text(game), category.blueprints.len());
        (names[0].clone(), title)
    };
    let buttons: Vec<_> = h.get_all_by_label(&a).collect();
    assert_eq!(buttons.len(), 2);
    buttons[0].click();
    h.run();
    let buttons: Vec<_> = h.get_all_by_label(&a).collect();
    buttons[1].click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    assert_eq!(h.state().palette.chosen.len(), 1);
    h.get_all_by_label(&a).next().unwrap().click_secondary();
    h.run();
    h.get_by_label("Update Instances of 2").click();
    h.run();
    let draft = h.state().update_draft.clone().expect("the window");
    assert_eq!(draft.objects.len(), 2);
    h.get_all_by_label_contains("(mg_trig_b)").next().unwrap().click();
    h.run();
    h.get_by_label("Update 1").click();
    h.run();
    let after = triggers(&mut h);
    assert_eq!((tag(&after[0]), tag(&after[1])), ("NEW_0".to_string(), tag(&before[1])));
    // The log says which were updated: the one ticked, by its area, kind,
    // tag and blueprint; not the one left out.
    let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    assert!(log.iter().any(|l| l == "Updated 1 object from 2 blueprints:"), "{log:?}");
    let listed: Vec<&String> = log.iter().filter(|l| l.starts_with("  ")).collect();
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert!(listed[0].contains("trigger") && listed[0].contains("(mg_trig_a)"), "{listed:?}");
    // Its outline and place are kept.
    assert_eq!(after[0].get("Geometry"), before[0].get("Geometry"));
    assert_eq!(after[0].float("XPosition"), Some(10.0));
    // The whole category, from its menu. (Waited for: the pointer, where
    // the menu was, rests on a blueprint's row, whose picture is made.)
    h.get_by_label(&title).click_secondary();
    settle(&mut h);
    h.get_by_label("Update Instances").click();
    settle(&mut h);
    h.get_by_label("Update 2").click();
    settle(&mut h);
    let after = triggers(&mut h);
    assert_eq!((tag(&after[0]), tag(&after[1])), ("NEW_0".to_string(), "NEW_1".to_string()));
    // One undo step.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(tag(&triggers(&mut h)[1]), tag(&before[1]));
    // Edit › Update All Instances…: every blueprint of the module, the
    // objects placed from them listed (silentrocks' ask after 3.1.3).
    h.get_by_label("Edit").click();
    h.run();
    h.get_by_label("Update All Instances…").click();
    h.run();
    let draft = h.state().update_draft.clone().expect("the window");
    let named = |r: &str| draft.blueprints.iter().any(|k| k.resref.to_string() == r);
    assert!(named("mg_trig_a") && named("mg_trig_b"), "{:?}", draft.blueprints);
    let labels: Vec<&str> = draft.objects.iter().map(|o| o.label.as_str()).collect();
    assert_eq!(labels.len(), 2, "{labels:?}");
    assert!(labels.iter().any(|l| l.ends_with("(mg_trig_b)")), "{labels:?}");
    // The count follows None and All (kept between the ticks' changes).
    h.get_by_label("None").click();
    h.run();
    assert!(h.query_by_label("Update 0").is_some_and(|b| b.accesskit_node().is_disabled()));
    h.get_by_label("All").click();
    h.run();
    h.get_by_label("Update 2").click();
    h.run();
    let after = triggers(&mut h);
    assert_eq!((tag(&after[0]), tag(&after[1])), ("NEW_0".to_string(), "NEW_1".to_string()));
}

/// Shift+click chooses the custom blueprints from the one selected to the
/// one clicked (Ctrl+Shift+click adds them to those chosen), for Update
/// Instances of N and the other bulk edits.
#[test]
fn shift_click_chooses_a_range_of_custom_blueprints() {
    use mg_edit::{Command, Edit};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-range");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("trackstrigger", ResType::UTT).unwrap()).unwrap();
    let names = ["mg_trig_a", "mg_trig_b", "mg_trig_c", "mg_trig_d"];
    let mut edits = Vec::new();
    for name in names {
        let key = ResKey::parse(name, ResType::UTT).unwrap();
        let mut bp = base.clone();
        bp.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
        edits.push(Edit::SetResource { key, data: Some(bp.to_bytes().unwrap()) });
    }
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    app.settings.name_resrefs = true;
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Trigger;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = "mg_trig".into();
    let mut h = harness(app, 900.0, 700.0);
    h.run();
    let chosen = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let mut c: Vec<String> =
            h.state().palette.chosen.iter().map(|k| k.resref.to_string()).collect();
        c.sort();
        c
    };
    h.get_by_label_contains("mg_trig_b").click();
    h.run();
    h.get_by_label_contains("mg_trig_d").click_modifiers(egui::Modifiers::SHIFT);
    h.run();
    let selected = h.state().palette.selected.map(|k| k.resref.to_string());
    assert_eq!(selected.as_deref(), Some("mg_trig_b"), "the range starts where it was");
    assert_eq!(chosen(&h), ["mg_trig_c", "mg_trig_d"]);
    // Upwards, in place of those chosen.
    h.get_by_label_contains("mg_trig_a").click_modifiers(egui::Modifiers::SHIFT);
    h.run();
    assert_eq!(chosen(&h), ["mg_trig_a"]);
    // With Ctrl, added to them.
    let both = egui::Modifiers::SHIFT | egui::Modifiers::COMMAND;
    h.get_by_label_contains("mg_trig_c").click_modifiers(both);
    h.run();
    assert_eq!(chosen(&h), ["mg_trig_a", "mg_trig_c"]);
    // The menu offers the bulk edits for all of them.
    h.get_by_label_contains("mg_trig_c").click_secondary();
    h.run();
    assert!(h.query_by_label("Update Instances of 3").is_some());
}

/// A palette's row is one line however narrow the pane: a name too long
/// for it is cut short, not wrapped onto a second line (which made the
/// list hard to read), and the pointer over it shows the whole.
#[test]
fn a_palette_row_too_long_for_the_pane_stays_one_line() {
    use mg_module::palette::BlueprintKind;
    let Some((mut h, _)) = area_harness("palette-one-line") else { return };
    h.state_mut().palette.kind = BlueprintKind::Waypoint;
    h.state_mut().palette.tiles = false;
    h.state_mut().palette.custom = false;
    // (ResRefs beside the names: longer than the pane is wide.)
    h.state_mut().settings.name_resrefs = true;
    h.run_steps(3);
    h.get_by_label_contains("(13)").click();
    h.run_steps(4);
    let rows: Vec<egui::Rect> =
        h.query_all_by_label_contains("Beholder AI Exit").map(|n| n.rect()).collect();
    assert_eq!(rows.len(), 2, "both waypoints of the name are listed");
    let line = h.get_by_label_contains("Waypoints (13)").rect().height();
    for r in &rows {
        assert!(r.height() <= line + 2.0, "one line: {r:?} against {line}");
    }
    // One under the other, a line apart.
    assert!((rows[1].top() - rows[0].top()) < line * 1.5, "{rows:?}");
}

/// The arrow keys move through the palette's tree after a click in it, as
/// in Aurora: Up and Down through its rows, Left to the category a
/// blueprint is in and then closing it, Right opening it and going in.
/// They do not move the camera meanwhile, until the pointer is back in
/// the area's view.
#[test]
fn the_arrow_keys_move_through_the_palette_after_a_click_in_it() {
    use mg_module::palette::BlueprintKind;
    let Some((mut h, area)) = area_harness("palette-arrows") else { return };
    h.state_mut().palette.kind = BlueprintKind::Waypoint;
    h.state_mut().palette.tiles = false;
    h.state_mut().palette.custom = false;
    h.run_steps(3);
    let target = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().target;
    let selected = |h: &Harness<'_, Moonglow>| h.state().palette.selected;
    let press = |h: &mut Harness<'_, Moonglow>, key: egui::Key| {
        h.key_press(key);
        h.run_steps(4);
    };
    // The pointer in the area's view: the arrows are its camera's.
    let centre = screen(&h, area, glam::Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(centre);
    h.run_steps(2);
    // The standard waypoints are one category: clicked, it opens, and the
    // arrow keys are the palette's.
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    assert!(h.query_by_label(&tavern).is_none());
    h.get_by_label_contains("(13)").click();
    h.run_steps(4);
    h.get_by_label(&tavern);
    assert_eq!(selected(&h), None);
    let start = target(&h);
    // Down: into the category, a blueprint at a time, each selected.
    press(&mut h, egui::Key::ArrowDown);
    let first = selected(&h).expect("the first waypoint");
    press(&mut h, egui::Key::ArrowDown);
    let second = selected(&h).expect("the second");
    assert_ne!(first, second);
    press(&mut h, egui::Key::ArrowUp);
    assert_eq!(selected(&h), Some(first));
    // Enter opens the blueprint, as a double click does.
    let tabs: Vec<Tab> = h.state().dock.iter_all_tabs().map(|(_, t)| t.clone()).collect();
    press(&mut h, egui::Key::Enter);
    let opened: Vec<Tab> = h
        .state()
        .dock
        .iter_all_tabs()
        .map(|(_, t)| t.clone())
        .filter(|t| !tabs.contains(t))
        .collect();
    assert_eq!(opened.len(), 1, "{opened:?}");
    let at = h.state().dock.find_tab(&opened[0]).unwrap();
    h.state_mut().dock.remove_tab(at);
    h.run_steps(3);
    // Right does nothing on a blueprint. Left: to its category (the
    // blueprint stays in hand), then the category closes.
    press(&mut h, egui::Key::ArrowRight);
    assert_eq!(selected(&h), Some(first));
    press(&mut h, egui::Key::ArrowLeft);
    assert!(h.state().palette.at_category());
    assert_eq!(selected(&h), Some(first));
    h.get_by_label(&tavern);
    press(&mut h, egui::Key::ArrowLeft);
    assert!(h.query_by_label(&tavern).is_none(), "closed");
    // Enter on a category opens and closes it.
    press(&mut h, egui::Key::Enter);
    h.get_by_label(&tavern);
    press(&mut h, egui::Key::Enter);
    assert!(h.query_by_label(&tavern).is_none(), "closed by Enter");
    // Right: it opens, then the cursor goes in.
    press(&mut h, egui::Key::ArrowRight);
    h.get_by_label(&tavern);
    h.state_mut().palette.selected = None;
    press(&mut h, egui::Key::ArrowRight);
    assert_eq!(selected(&h), Some(first));
    // A blueprint clicked, then Left (as a builder described Aurora's): to
    // its category.
    h.get_by_label(&tavern).click();
    h.run_steps(3);
    let tavern_key = ResKey::parse("nw_wp_tavern", ResType::UTW);
    assert_eq!(selected(&h), tavern_key);
    assert!(!h.state().palette.at_category());
    press(&mut h, egui::Key::ArrowLeft);
    assert!(h.state().palette.at_category());
    assert_eq!(selected(&h), tavern_key, "still in hand");
    // With the pointer elsewhere (the log, under the area), the keys are
    // the palette's still: they are until the pointer is in an area's
    // view (GitHub issue 12).
    let palette_at = palette_row(&h, &tavern).rect().center();
    h.hover_at(egui::pos2(300.0, 700.0));
    h.run_steps(2);
    press(&mut h, egui::Key::ArrowDown);
    assert!(!h.state().palette.at_category(), "the keys are the palette's off it too");
    press(&mut h, egui::Key::ArrowLeft);
    assert!(h.state().palette.at_category());
    h.hover_at(palette_at);
    h.run_steps(2);
    // None of that moved the camera, nor does an arrow held down.
    let hold = |h: &mut Harness<'_, Moonglow>, key: egui::Key| {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        h.event(event(true));
        h.run_steps(4);
        h.event(event(false));
        h.run_steps(1);
    };
    hold(&mut h, egui::Key::ArrowUp);
    assert_eq!(target(&h), start, "the arrows are the palette's");
    // W still does (the pointer was in this area's view last).
    hold(&mut h, egui::Key::W);
    let moved = target(&h);
    assert!((moved - start).length() > 0.1, "W moves the view all along");
    // The pointer back in the area's view: the arrows are the camera's.
    h.hover_at(centre);
    h.run_steps(2);
    let was = selected(&h);
    hold(&mut h, egui::Key::ArrowUp);
    assert!((target(&h) - moved).length() > 0.1, "the arrow moves the view again");
    assert_eq!(selected(&h), was, "and the palette stays");
    // The search's keys, as the module tree's Filter has them (GitHub
    // issue 12): Ctrl+F from the list goes to it, Escape clears it, and
    // Down goes into the list at its first row.
    h.get_by_label(&tavern).click();
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run_steps(3);
    assert!(h.ctx.egui_wants_keyboard_input(), "the search has the keyboard");
    h.event(egui::Event::Text("zzz".into()));
    h.run_steps(3);
    assert_eq!(h.state().palette.filter, "zzz");
    press(&mut h, egui::Key::Escape);
    assert_eq!(h.state().palette.filter, "", "Escape clears what is typed");
    assert!(h.ctx.egui_wants_keyboard_input(), "and stays in the search");
    press(&mut h, egui::Key::ArrowDown);
    assert!(!h.ctx.egui_wants_keyboard_input(), "Down leaves it for the list");
    press(&mut h, egui::Key::ArrowDown);
    assert_eq!(selected(&h), Some(first), "at the list's first row, then on");
    // Escape in an empty search goes back to the list too.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run_steps(3);
    assert!(h.ctx.egui_wants_keyboard_input());
    press(&mut h, egui::Key::Escape);
    assert!(!h.ctx.egui_wants_keyboard_input());
    press(&mut h, egui::Key::ArrowDown);
    assert!(selected(&h).is_some_and(|s| s != first), "the keys are the list's again");
}

/// The palette's hover says something of a blueprint that has no model to
/// show: an encounter's creatures, here.
#[test]
fn the_palette_s_hover_tells_of_blueprints_without_a_model() {
    let Some(mut h) = game_harness("palette-about") else { return };
    {
        let app = h.state_mut();
        show_palette(app);
        app.palette.kind = mg_module::palette::BlueprintKind::Encounter;
        app.palette.tiles = false;
        app.palette.custom = false;
        app.palette.filter = "nw_verminbeet".into();
    }
    h.run();
    // The one blueprint found: the row under the search's.
    let rows: Vec<_> = h.query_all_by_role(egui::accesskit::Role::Button).collect();
    let row = rows
        .iter()
        .filter(|n| n.accesskit_node().label().is_some_and(|l| l.contains("Beetle")))
        .map(|n| n.rect().center())
        .next_back()
        .expect("the encounter's row");
    assert!(h.query_by_label_contains("Spawns ").is_none());
    h.hover_at(row);
    // (A tooltip waits a moment.)
    h.run();
    h.get_by_label_contains("Spawns ");
    h.get_by_label_contains(" creatures (spawns ");
}

/// Prefabs are found where builders look: a button on the area's toolbar
/// when several objects are selected, and a Prefabs section in the palette
/// that lists them, places them and says how to make one.
#[test]
fn prefabs_are_offered_on_the_toolbar_and_in_the_palette() {
    use mg_area::ObjectKind::Waypoint;
    let Some((mut h, area)) = area_harness("prefab-found") else { return };
    let prefabs = mg_testkit::scratch_dir("ui-prefab-found");
    h.state_mut().prefab_dir = Some(prefabs.clone());
    show_palette(h.state_mut());
    h.run_steps(3);
    // The palette's Prefabs: none yet, and how to make one.
    palette_type(&mut h, "Prefabs");
    h.run_steps(2);
    assert!(h.query_by_label_contains("No prefabs yet").is_some());
    assert!(h.query_by_label_contains("Save 2 as Prefab").is_none());

    // Two objects selected: the toolbar offers to save them.
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Waypoint, 0), (Waypoint, 1)];
    h.run_steps(2);
    // (In the area header's More.)
    area_click(&mut h, "Save 2 as Prefab…");
    let (_, clip) = h.state().prefab_save.clone().expect("the Save as Prefab window");
    assert_eq!(clip.objects.len(), 2);
    h.state_mut().prefab_save = None;
    // The palette's button does the same.
    h.get_by_label("Save Selection as Prefab…").click();
    h.run_steps(2);
    assert!(h.state().prefab_save.is_some());
    h.state_mut().prefab_save = None;
    h.state_mut().save_prefab("Camp", &clip).unwrap();
    h.run_steps(2);

    // Saved, it is listed in the palette; a click takes it up to place.
    assert!(h.query_by_label_contains("No prefabs yet").is_none());
    h.get_by_label("Camp").click();
    h.run_steps(3);
    assert!(h.state().area_views[&area].pasting, "it follows the pointer, to be placed");
    assert!(h.state().log.entries.iter().any(|e| e.1.contains("Prefab Camp: click in the area")));
    // Over the area, its objects show see-through where they would go.
    let over = screen(&h, area, glam::Vec3::new(12.0, 30.0, 0.0));
    h.hover_at(over);
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].pasted_shown, 2);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-prefab-ghost").join("prefab_ghost.png")).unwrap();
    // What it holds shows while the pointer rests on it.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    let holds = mg_ui::prefabs::summary(Some(&prefabs), "Camp").unwrap();
    assert!(holds.starts_with("2 "), "{holds}");
    // Renamed from its menu.
    h.get_by_label("Camp").click_secondary();
    h.run_steps(3);
    h.get_by_label("Rename…").click();
    h.run_steps(3);
    let field = h.get_by(|n| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some("Camp")
    });
    field.type_text(" Site");
    h.run_steps(2);
    h.get_by_label("Rename").click();
    // The frame of the rename lists the new name, not the one renamed
    // (whose file is gone: its hover would read a file not there).
    h.step();
    assert!(prefabs.join("Camp Site.prefab.json").is_file(), "{:?}", h.state().log.entries);
    assert!(h.query_by_label("Camp").is_none(), "the old name listed after the rename");
    assert!(h.query_by_label("Camp Site").is_some());
    h.run_steps(3);
    assert!(prefabs.join("Camp Site.prefab.json").is_file(), "{:?}", h.state().log.entries);
    assert!(!prefabs.join("Camp.prefab.json").exists());
    // Deleted from the palette, and put back by Undo Delete.
    h.get_by_label("Camp Site").click_secondary();
    h.run_steps(3);
    h.get_by_label("Delete").click();
    h.run_steps(3);
    assert!(!prefabs.join("Camp Site.prefab.json").exists());
    assert!(h.query_by_label_contains("No prefabs yet").is_some());
    h.get_by_label("Undo Delete").click();
    h.run_steps(3);
    assert!(prefabs.join("Camp Site.prefab.json").is_file());
    assert!(h.query_by_label("Camp Site").is_some());
    assert!(h.query_by_label("Undo Delete").is_none());
}

/// The Prefabs list by the keyboard: a click on a prefab gives the list the
/// keys (outlined, its cursor on the row); Up, Down, Home and End move the
/// cursor through the rows as they are drawn; Enter places the prefab, as a
/// click does; the context menu's key opens its row's menu.
#[test]
fn the_prefabs_list_is_moved_through_by_the_keys() {
    use mg_area::ObjectKind::Waypoint;
    let Some((mut h, area)) = area_ui_harness("prefab-keys") else { return };
    let prefabs = mg_testkit::scratch_dir("ui-prefab-keys");
    h.state_mut().prefab_dir = Some(prefabs.clone());
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Prefabs");
    h.run_steps(2);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Waypoint, 0), (Waypoint, 1)];
    h.run_steps(2);
    area_click(&mut h, "Save 2 as Prefab…");
    let (_, clip) = h.state().prefab_save.clone().expect("the Save as Prefab window");
    h.state_mut().prefab_save = None;
    for name in ["Alpha", "Bravo", "Charlie", "Delta"] {
        h.state_mut().save_prefab(name, &clip).unwrap();
    }
    settle(&mut h);
    let order = mg_ui::prefabs::list(Some(&prefabs));
    assert_eq!(order, ["Alpha", "Bravo", "Charlie", "Delta"]);
    let cursor = |h: &Harness<'_, Moonglow>| h.state().palette.prefab_cursor().map(String::from);
    let placed = |h: &Harness<'_, Moonglow>, name: &str| {
        let said = format!("Prefab {name}: click in the area to place it");
        h.state().log.entries.iter().filter(|e| e.1.contains(&said)).count()
    };
    assert_eq!(accent_outlines(&h, 100.0), 0, "no keys yet");
    // A click places it, and puts the cursor on its row, the list outlined.
    palette_row(&h, "Bravo").click();
    settle(&mut h);
    assert_eq!(placed(&h, "Bravo"), 1, "the click placed it");
    assert_eq!(cursor(&h).as_deref(), Some("Bravo"));
    assert_eq!(accent_outlines(&h, 100.0), 1, "the list outlined");
    says(&mut h, &["Up or Down: Move in the list", "Enter: Place"], &[]);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_eq!(cursor(&h).as_deref(), Some("Charlie"), "Down");
    h.key_press(egui::Key::ArrowUp);
    h.key_press(egui::Key::ArrowUp);
    settle(&mut h);
    assert_eq!(cursor(&h).as_deref(), Some("Alpha"), "Up, Up");
    h.key_press(egui::Key::ArrowUp);
    settle(&mut h);
    assert_eq!(cursor(&h).as_deref(), Some("Alpha"), "Up from the first");
    h.key_press(egui::Key::End);
    settle(&mut h);
    assert_eq!(cursor(&h).as_deref(), Some("Delta"), "End");
    h.key_press(egui::Key::Home);
    settle(&mut h);
    assert_eq!(cursor(&h).as_deref(), Some("Alpha"), "Home");
    // Enter places the one the cursor is at, not the others.
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(placed(&h, "Bravo"), 2, "Enter placed it");
    assert_eq!(placed(&h, "Alpha") + placed(&h, "Charlie") + placed(&h, "Delta"), 0);
    // The context menu's key opens the cursor's row's menu, a right
    // click's; Escape closes it and the keys are the list's again.
    let at = palette_row(&h, "Bravo").rect().center();
    crate::menu_groups::right_click_at(&mut h, at);
    let clicked = menu_items(&h, "Place");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    palette_row(&h, "Bravo").click();
    settle(&mut h);
    for menu in [false, true] {
        crate::menu_groups::press_menu_key(&mut h, menu);
        assert_eq!(menu_items(&h, "Place"), clicked, "menu key {menu}");
        let focused = crate::menu_groups::focused_label(&h);
        assert_eq!(focused.as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Place").next().is_none(), "closed");
        assert_eq!(cursor(&h).as_deref(), Some("Bravo"));
    }
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_eq!(cursor(&h).as_deref(), Some("Charlie"), "the list's keys again");
}

/// The tiles palette by the keyboard: Down in its search goes to its first
/// row (Features); Up and Down follow the rows as they are drawn, a
/// closed heading's rows not among them; Right and Left open and close a
/// heading, Left from a row goes to the heading it is in; Enter does what
/// a click does (a brush chosen, a heading opened or closed); the list is
/// outlined while it has the keys.
#[test]
fn the_tiles_palette_is_moved_through_by_the_keys() {
    let Some((mut h, _)) = area_ui_harness("tiles-palette-keys") else { return };
    h.state_mut().palette.tiles = true;
    h.state_mut().palette.filter.clear();
    h.state_mut().settings.palette_gallery = false;
    show_palette(h.state_mut());
    settle(&mut h);
    let cursor = |h: &Harness<'_, Moonglow>| h.state().palette.tile_cursor();
    let hint = search_rect(&h, "Search name, model");
    let rows = |h: &Harness<'_, Moonglow>| -> Vec<(f32, String)> {
        let mut rows: Vec<(f32, String)> = palette_labels(h, hint)
            .into_iter()
            .filter_map(|l| {
                let r =
                    h.query_all_by_label(&l).map(|n| n.rect()).find(|r| r.top() > hint.bottom())?;
                Some((r.top(), l))
            })
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        rows
    };
    // The rows as drawn: the headings (Terrain open, with the tools and the
    // terrains in it; Features and Groups closed), top down.
    let list = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let all = rows(h).into_iter().map(|r| r.1);
        all.skip_while(|l| l != "Features").collect()
    };
    let drawn = list(&h);
    assert_eq!(&drawn[..4], ["Features", "Groups", "Terrain", "Select Tiles"], "{drawn:?}");
    assert_eq!(drawn.last().map(String::as_str), Some("Water"), "{drawn:?}");
    assert_eq!(accent_outlines(&h, 100.0), 0, "no keys yet");
    let key = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        settle(h);
    };
    // Down in the search: the first row, the list outlined.
    h.get(egui_kittest::kittest::by().predicate(|n| n.placeholder() == Some("Search name, model")))
        .click();
    settle(&mut h);
    assert_eq!(cursor(&h), None);
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some("Features"), "Down in the search");
    assert_eq!(accent_outlines(&h, 100.0), 1, "the list outlined");
    says(&mut h, &["Up or Down: Move in the list", "Left or Right: Close or open a heading"], &[]);
    // Down follows the rows drawn: past Features and Groups, closed, to
    // Terrain and into it.
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some("Groups"));
    key(&mut h, egui::Key::ArrowDown);
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some("Select Tiles"), "into the open Terrain");
    key(&mut h, egui::Key::End);
    assert_eq!(cursor(&h).as_deref(), Some("Water"), "End");
    key(&mut h, egui::Key::ArrowUp);
    assert_eq!(cursor(&h).as_deref(), Some("Wall 2"), "Up");
    key(&mut h, egui::Key::Home);
    assert_eq!(cursor(&h).as_deref(), Some("Features"), "Home");
    // Right opens a closed heading (the cursor stays), Down goes into it;
    // Left goes out to its heading, again closes it, and Down is past it.
    key(&mut h, egui::Key::ArrowRight);
    assert_eq!(cursor(&h).as_deref(), Some("Features"), "opened, the cursor stays");
    let opened = list(&h);
    assert!(opened.len() > drawn.len(), "its rows drawn: {opened:?}");
    let inside = opened[1].clone();
    assert_ne!(inside, "Groups", "{opened:?}");
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some(inside.as_str()), "Down goes into it");
    key(&mut h, egui::Key::ArrowLeft);
    assert_eq!(cursor(&h).as_deref(), Some("Features"), "Left goes out to its heading");
    key(&mut h, egui::Key::ArrowLeft);
    assert_eq!(list(&h), drawn, "Left again closes it");
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some("Groups"), "past its closed rows");
    // Enter does what a click does: a heading opens and closes, a brush is
    // chosen (and put down by another Enter).
    key(&mut h, egui::Key::Enter);
    assert!(list(&h).len() > drawn.len(), "Enter opened Groups");
    key(&mut h, egui::Key::Enter);
    assert_eq!(list(&h), drawn, "and closed it");
    key(&mut h, egui::Key::End);
    key(&mut h, egui::Key::PageUp);
    let at = cursor(&h).expect("a row");
    assert_ne!(at, "Water", "Page Up");
    palette_row(&h, "Raise/Lower").click();
    settle(&mut h);
    assert_eq!(
        h.state().palette.tile_brush.as_ref().map(|b| b.label.as_str()),
        Some("Raise/Lower")
    );
    assert_eq!(cursor(&h).as_deref(), Some("Raise/Lower"), "a click puts the cursor there");
    key(&mut h, egui::Key::ArrowUp);
    assert_eq!(cursor(&h).as_deref(), Some("Rotate Tile"));
    key(&mut h, egui::Key::Enter);
    assert_eq!(
        h.state().palette.tile_brush.as_ref().map(|b| b.label.as_str()),
        Some("Rotate Tile"),
        "Enter chose it"
    );
    key(&mut h, egui::Key::Enter);
    assert!(h.state().palette.tile_brush.is_none(), "again put it down");
}

/// The tiles palette's Gallery: its headings (and a terrain's, with its
/// pictures under it) are rows for the keys too, Right opens one and Enter
/// chooses the brush.
#[test]
fn the_tiles_palette_s_gallery_headings_take_the_keys() {
    let Some((mut h, _)) = area_ui_harness("tiles-gallery-keys") else { return };
    h.state_mut().palette.tiles = true;
    h.state_mut().palette.filter.clear();
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    settle(&mut h);
    let cursor = |h: &Harness<'_, Moonglow>| h.state().palette.tile_cursor();
    let key = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        settle(h);
    };
    h.get(egui_kittest::kittest::by().predicate(|n| n.placeholder() == Some("Search name, model")))
        .click();
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some("Features"), "Down in the search");
    key(&mut h, egui::Key::ArrowDown);
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(cursor(&h).as_deref(), Some("Terrain"));
    key(&mut h, egui::Key::ArrowDown);
    key(&mut h, egui::Key::ArrowDown);
    let at = cursor(&h).expect("a row");
    key(&mut h, egui::Key::Enter);
    let brush = h.state().palette.tile_brush.as_ref().map(|b| b.label.clone());
    assert_eq!(brush.as_deref(), Some(at.as_str()), "Enter chose {at}");
}

/// A picture grid in the tiles palette's Gallery with the keyboard's focus
/// keeps its arrow keys: the list's cursor stays where it was and the
/// Status Bar says nothing of the list, while the grid's own cursor moves.
#[test]
fn a_picture_grid_in_the_tiles_palette_keeps_its_keys() {
    use egui::accesskit::Role;
    let Some((mut h, _)) = area_ui_harness("tiles-grid-busy") else { return };
    h.set_size(egui::vec2(1600.0, 1400.0));
    h.state_mut().palette.tiles = true;
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    settle(&mut h);
    h.state_mut().palette.filter = "wall".into();
    settle(&mut h);
    let grid = |h: &Harness<'_, Moonglow>| {
        h.query_all_by(|n| n.role() == Role::List && n.label().as_deref() == Some("Tiles")).count()
    };
    assert!(grid(&h) > 0, "a grid of tiles under a heading");
    let list = |h: &Harness<'_, Moonglow>| h.state().palette.tile_cursor();
    // The list's cursor on its first row, by Down in the search.
    h.get_by(|n| n.role() == Role::TextInput && n.value().as_deref() == Some("wall")).click();
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    let at = list(&h);
    assert!(at.is_some(), "the list's cursor");
    says(&mut h, &["Up or Down: Move in the list"], &[]);
    // A picture clicked: its grid has the focus.
    let count = h
        .query_all_by(|n| n.role() == Role::List && n.label().as_deref() == Some("Tiles"))
        .next()
        .and_then(|g| g.accesskit_node().data().size_of_set())
        .expect("a grid");
    h.get_by(|n| {
        n.role() != Role::List
            && n.data().size_of_set() == Some(count)
            && n.data().position_in_set() == Some(1)
    })
    .click();
    settle(&mut h);
    let cell = crate::gallery_keys::grid_cursor(&h, "Tiles").map(|c| c.1);
    h.key_press(egui::Key::ArrowRight);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_eq!(list(&h), at, "the list's cursor stays");
    let moved = crate::gallery_keys::grid_cursor(&h, "Tiles").map(|c| c.1);
    assert_ne!(moved, cell, "the grid's cursor moved");
    says(&mut h, &[], &["Up or Down: Move in the list"]);
}

/// The palettes come with a module, as in Aurora: the Right Dock on the
/// Palette panel, 320 points wide at first (the board's), on the area's
/// tiles. Folded, Tools › Palettes brings them back; folded with every
/// tab of the editor area closed, the same.
#[test]
fn the_palette_opens_with_a_module_in_the_right_dock() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-palette-opens");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    assert!(palette_shown(h.state()));
    // The Right Dock's default width, 320 points (its line counted in).
    let w = right_dock_rect(&h).width();
    let want = mg_uikit::metrics::RIGHT_DOCK;
    assert!((w - want).abs() <= 2.0, "the Right Dock is {w} points wide, not {want}");
    // On the area's tiles.
    assert!(h.state().palette.tiles);
    // With every tab closed and the dock folded, Tools › Palettes shows it.
    close_tab(h.state_mut(), &Tab::ModuleProperties);
    fold_palette(h.state_mut());
    settle(&mut h);
    assert!(!palette_shown(h.state()) && h.state().settings.hide_palettes);
    menu_command(&mut h, "Tools", "Palettes");
    settle(&mut h);
    assert!(palette_shown(h.state()) && !h.state().settings.hide_palettes);
    h.get_by_label("Palette types");
}

/// The palette shown last is the one the palettes open on at the next
/// start: its type is kept in the settings when chosen.
#[test]
fn the_palette_shown_last_is_remembered() {
    use mg_module::palette::BlueprintKind;
    let Some((mut h, _)) = plugin_harness("ui-palette-remembered", true) else { return };
    h.state_mut().palette_dock = true;
    h.run_steps(3);
    assert_eq!(h.state().settings.palette_type, None);
    palette_type(&mut h, "Doors");
    h.run_steps(2);
    assert_eq!(h.state().settings.palette_type.as_deref(), Some("utd"));
    // A category opened, and what is typed in the search: kept too (a
    // category a search opens is not).
    let first = h.state().settings.palette_open.clone();
    // (The doors' standard palette: Tileset Specific and Universal.)
    let header = "Universal".to_string();
    // (Open: its rows under it.)
    let open_now = |h: &Harness<'_, Moonglow>| {
        let at = h.get_by_label(&header).rect();
        let under = |n: &egui_kittest::Node<'_>| {
            let r = n.rect();
            r.top() > at.bottom() && r.top() < at.bottom() + 40.0 && r.left() > at.left()
        };
        // (Its rows: a category's folds, a disclosure triangle in egui 0.37.)
        use egui::accesskit::Role;
        h.query_all_by(|n| matches!(n.role(), Role::Button | Role::DisclosureTriangle))
            .any(|n| under(&n))
    };
    assert!(!open_now(&h), "{header} closed at first");
    h.get_by_label(&header).click();
    h.run_steps(3);
    assert!(open_now(&h), "{header} opened");
    let open = h.state().settings.palette_open.clone();
    assert_eq!(open.len(), first.len() + 1, "{open:?}");
    assert!(open.iter().all(|k| k.starts_with("utd/standard/")), "{open:?}");
    type_into_hint(&mut h, "Find", "zzzz");
    h.run_steps(2);
    assert_eq!(h.state().settings.palette_search, "zzzz");
    assert_eq!(h.state().settings.palette_open, open, "a search opens none for good");
    // Another start with those settings: the doors again, the category
    // open and the search as it was.
    let settings = h.state().settings.clone();
    let Some((mut again, _)) = plugin_harness("ui-palette-remembered-2", true) else { return };
    again.state_mut().settings = settings;
    again.state_mut().palette_dock = true;
    again.run_steps(3);
    assert_eq!(again.state().palette.kind, BlueprintKind::Door);
    assert!(!again.state().palette.tiles);
    assert_eq!(again.state().palette.filter, "zzzz");
    again.state_mut().palette.filter.clear();
    again.run_steps(3);
    assert_eq!(again.state().settings.palette_search, "");
    assert!(open_now(&again), "{header} open at the start");
}

/// A blueprint copied into an open module folder from elsewhere (one
/// another builder sent, copied in as with Aurora), read again: it shows
/// in its custom palette at once, and the palette changed is unsaved
/// work; changed there, its entry follows; the save writes the palette
/// with it in the category its `PaletteID` names; deleted, it leaves; the
/// module's other entry is as it was throughout (Troubletcat's report:
/// the item showed in the module's tree, not in the palette). One opened
/// with the module, the palette not listing it, is put in by More ›
/// Refresh Palette, which Undo takes back. `template`: one of the game's
/// blueprints, copied with another name.
fn a_blueprint_copied_into_the_folder_shows_in_its_palette(
    kind: mg_module::palette::BlueprintKind,
    template: &str,
    shown: &str,
) {
    use mg_gff::Value;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir(&format!("ui-palette-outside-{}", kind.name()));
    let folder = dir.join("module");
    let mut app = game_app(&root, Some(user_folder(&dir, &[])));
    let game = app.game.clone().unwrap();
    let original = game.resman.get_named(template, kind.restype()).unwrap().to_vec();
    let category = Gff::read(&original).unwrap().root.integer(kind.palette_field()).unwrap();
    let blueprint = |resref: &str, name: &str| {
        let mut g = Gff::read(&original).unwrap();
        let named = LocString::from_text(Language::ENGLISH, Gender::Male, name);
        g.root.set(kind.name_field(), Value::LocString(named));
        g.root.set(kind.resref_field(), Value::resref(ResRef::from_str(resref).unwrap()));
        g.to_bytes().unwrap()
    };
    let file = |resref: &str| folder.join(format!("{resref}.{}", kind.restype()));
    // The module's palettes made (with a blueprint of its own), then a
    // blueprint put in while it is closed (its palette doesn't list it).
    let mut m = Module::open(&sample_module(&dir)).unwrap();
    let kept = format!("{shown} Kept");
    m.set(
        ResKey::new(ResRef::from_str("mg_kept").unwrap(), kind.restype()),
        blueprint("mg_kept", &kept),
    );
    mg_module::palette::rebuild_custom_palettes(&mut m, &game).unwrap();
    m.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let palcus = folder.join(format!("{}.itp", kind.custom_key().resref));
    fn entry_of(
        list: &[mg_gff::Struct],
        resref: &str,
        id: Option<i64>,
    ) -> Option<(Option<i64>, mg_gff::Struct)> {
        list.iter().find_map(|node| match node.resref("RESREF") {
            Some(r) => (r.to_string() == resref).then(|| (id, node.clone())),
            None => entry_of(node.list("LIST").unwrap_or(&[]), resref, node.integer("ID")),
        })
    }
    let entry = |resref: &str| {
        let g = Gff::read(&std::fs::read(&palcus).unwrap()).unwrap();
        entry_of(g.root.list("MAIN").unwrap(), resref, None)
    };
    let was = entry("mg_kept").expect("the module's own");
    assert_eq!(was.0, Some(category));
    let closed = format!("{shown} Closed");
    std::fs::write(file("mg_closed"), blueprint("mg_closed", &closed)).unwrap();
    // (Not held here: the window takes the game data to itself.)
    drop(game);
    app.settings.no_last_area = true;
    app.settings.no_mod_beside_folder = true;
    app.settings.palette_gallery = false;
    app.open_module(&folder);
    show_palette(&mut app);
    app.palette.kind = kind;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = shown.into();
    let mut h = harness(app, 900.0, 700.0);
    h.run_steps(4);
    // (A creature's row has its challenge rating after the name.)
    let listed = |h: &Harness<'_, Moonglow>, name: &str| {
        let cr = format!("{name}  (CR");
        (h.query_all_by_label_contains(name))
            .filter_map(|n| n.accesskit_node().label())
            .any(|l| l == name || l.starts_with(&cr))
    };
    let modified = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().is_modified();
    // (Read again with the search left as it was typed: a blueprint it
    // finds that arrives after it opens its category, as typing opens
    // the others.)
    let reload = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().reload_project_files();
        h.run_steps(4);
    };
    let save = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::Save);
        h.run_steps(4);
    };
    assert!(listed(&h, &kept));
    assert!(!listed(&h, shown) && !listed(&h, &closed));
    assert!(!modified(&h));
    // Every category closed (Collapse All) with the search typed: the one
    // a blueprint the search finds arrives in opens again.
    h.get_all_by_label("Collapse All").last().unwrap().click();
    h.run_steps(4);
    assert!(!listed(&h, &kept), "closed");

    // Copied in: listed after the reload.
    std::fs::write(file("mg_outside"), blueprint("mg_outside", shown)).unwrap();
    reload(&mut h);
    assert!(listed(&h, shown), "{shown} in the palette after the reload");
    assert!(modified(&h), "the palette changed is unsaved work");
    // Renamed there: its entry follows.
    let renamed = format!("{shown} Renamed");
    std::fs::write(file("mg_outside"), blueprint("mg_outside", &renamed)).unwrap();
    reload(&mut h);
    assert!(listed(&h, &renamed) && !listed(&h, shown), "renamed");
    // Saved: the file has its entry, in its category.
    save(&mut h);
    assert!(!modified(&h));
    let (id, saved) = entry("mg_outside").expect("written with the palette");
    assert_eq!(id, Some(category));
    let named = saved.string("NAME").map(|n| String::from_utf8_lossy(n).into_owned());
    assert_eq!(named.as_deref(), Some(renamed.as_str()));
    assert!(entry("mg_closed").is_none(), "not refreshed");
    assert_eq!(entry("mg_kept").as_ref(), Some(&was), "the other entry as it was");
    // Deleted there: it leaves.
    std::fs::remove_file(file("mg_outside")).unwrap();
    reload(&mut h);
    assert!(!listed(&h, &renamed), "deleted");
    assert!(listed(&h, &kept));
    save(&mut h);
    assert!(entry("mg_outside").is_none());
    assert_eq!(entry("mg_kept").as_ref(), Some(&was), "the other entry as it was");

    // More › Refresh Palette: the one put in while the module was closed
    // is listed; Undo takes it out again.
    palette_more(&h).click();
    h.run_steps(2);
    h.get_by_label("Refresh Palette").click();
    h.run_steps(4);
    assert!(listed(&h, &closed), "refreshed");
    assert!(modified(&h), "refreshed: to be saved");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert!(!listed(&h, &closed), "undone");
}

#[test]
fn an_item_copied_into_the_folder_shows_in_its_palette() {
    let kind = mg_module::palette::BlueprintKind::Item;
    a_blueprint_copied_into_the_folder_shows_in_its_palette(kind, "nw_wswls001", "Outside Sword");
}

#[test]
fn a_creature_copied_into_the_folder_shows_in_its_palette() {
    let kind = mg_module::palette::BlueprintKind::Creature;
    a_blueprint_copied_into_the_folder_shows_in_its_palette(kind, "nw_chicken", "Outside Hen");
}

#[test]
fn a_placeable_copied_into_the_folder_shows_in_its_palette() {
    let kind = mg_module::palette::BlueprintKind::Placeable;
    a_blueprint_copied_into_the_folder_shows_in_its_palette(kind, "plc_chest1", "Outside Chest");
}

/// The palette's Gallery shows a category's blueprints as pictures: a
/// click on one chooses it to place, as a click on its name does.
#[test]
fn the_palette_s_gallery_shows_blueprints_as_pictures() {
    let Some((mut h, _area)) = area_harness("gallery") else { return };
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Placeable;
        (p.tiles, p.custom) = (false, false);
        p.filter = "chest".into();
    }
    h.state_mut().settings.palette_gallery = true;
    // (A few are made a frame.)
    h.run_steps(30);
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let name = {
        let game = h.state().game.as_deref().unwrap();
        let utp = Gff::read(&game.resman.get(&chest).unwrap()).unwrap();
        game.locstring(utp.root.locstring("LocName").unwrap()).unwrap()
    };
    let tile = h.get_all_by_label(&name).next().expect("the chest's picture");
    let size = tile.rect().size();
    assert!(size.x > 80.0 && size.y > size.x, "a picture over a name: {size:?}");
    tile.click();
    h.run_steps(3);
    assert!(h.state().palette.selected.is_some(), "chosen, to place");
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-gallery").join("gallery.png")).unwrap();
    // List goes back to the names, and Gallery to the pictures.
    h.get_by_label("List").click();
    h.run_steps(3);
    assert!(!h.state().settings.palette_gallery);
    let row = h.get_all_by_label(&name).next().expect("the chest's row").rect().size();
    assert!(row.y < 30.0, "a row of the list: {row:?}");
    h.get_by_label("Gallery").click();
    h.run_steps(3);
    assert!(h.state().settings.palette_gallery);
}

/// A gallery's pictures are made a few a frame and kept while they are in
/// sight, however many: more of them than are kept out of sight aren't let
/// go and made again frame after frame. An edit that leaves the blueprints
/// looking as they did draws none of them anew; and those gone out of
/// sight go, down to how many are kept.
#[test]
fn a_gallery_s_pictures_are_made_once_and_kept_while_in_sight() {
    let Some((mut h, area)) = area_harness("gallery-kept") else { return };
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Placeable;
        (p.tiles, p.custom) = (false, false);
        p.filter = "a".into();
    }
    h.state_mut().settings.palette_gallery = true;
    h.state_mut().settings.gallery_tile = Some(64);
    // (Few kept out of sight, for the test: fewer than are in sight.)
    h.state_mut().thumbnails.keep = Some(4);
    let settle = |h: &mut Harness<'static, Moonglow>| {
        for _ in 0..400 {
            h.run_steps(1);
            if h.state().thumbnails.waiting() == 0 {
                break;
            }
        }
        h.run_steps(2);
        assert_eq!(h.state().thumbnails.waiting(), 0, "every picture in sight is made");
    };
    settle(&mut h);
    let (kept, drawn) = (h.state().thumbnails.kept(), h.state().thumbnails.drawn);
    assert!(kept > 4, "all those in sight are kept: {kept}");
    assert_eq!(drawn, kept as u64, "each drawn once");
    h.run_steps(10);
    assert_eq!(h.state().thumbnails.drawn, drawn, "none drawn again");
    assert_eq!(h.state().thumbnails.kept(), kept);
    // An edit elsewhere (a waypoint's tag): the pictures are looked at
    // again, found to be of what the blueprints still look like, and kept.
    let set = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item("WaypointList", 0),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String("moved".into())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![set])));
    h.run_steps(2);
    settle(&mut h);
    assert_eq!(h.state().thumbnails.drawn, drawn, "none drawn anew after an edit");
    // Other pictures in sight: the first ones, out of sight, go.
    h.state_mut().palette.filter = "chest".into();
    settle(&mut h);
    h.run_steps(3);
    let (now, more) = (h.state().thumbnails.kept(), h.state().thumbnails.drawn - drawn);
    assert!(more > 0, "the chests' pictures are drawn");
    assert!(
        (now as u64) < kept as u64 + more && now as u64 <= more + 4,
        "those out of sight are let go, but for four: {now} kept of {kept} and {more} more"
    );
}

/// A gallery's pictures, made with one of the shaders, are made anew with
/// the other when the Shaders switch is flipped (they were kept as they
/// were drawn, until asked for anew); a flip that changes nothing (the
/// switch set as it is) keeps them.
#[test]
fn a_gallery_s_pictures_are_made_anew_when_the_shaders_switch() {
    let Some((mut h, _)) = area_harness("gallery-shaders") else { return };
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Placeable;
        (p.tiles, p.custom) = (false, false);
        p.filter = "chest".into();
    }
    h.state_mut().settings.palette_gallery = true;
    h.state_mut().settings.gallery_tile = Some(64);
    let settle = |h: &mut Harness<'static, Moonglow>| {
        for _ in 0..400 {
            h.run_steps(1);
            let t = &h.state().thumbnails;
            let game = h.state().viewport.as_ref().unwrap().renderer.drawn.game_pending;
            if t.waiting() == 0 && game == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.run_steps(2);
        assert_eq!(h.state().thumbnails.waiting(), 0, "every picture in sight is made");
    };
    settle(&mut h);
    assert!(!h.state().game_shaders(), "the area tests' own shader");
    let (kept, drawn) = (h.state().thumbnails.kept(), h.state().thumbnails.drawn);
    assert!(kept > 0);
    // As it is: nothing let go.
    h.state_mut().set_game_shaders(false);
    settle(&mut h);
    assert_eq!(h.state().thumbnails.drawn, drawn, "none drawn anew");
    // On: each made again, with the game's shaders.
    h.state_mut().set_game_shaders(true);
    assert_eq!(h.state().thumbnails.kept(), 0, "the pictures let go at once");
    settle(&mut h);
    let again = h.state().thumbnails.drawn - drawn;
    assert!(again >= kept as u64, "each drawn anew: {again} of {kept}");
    // And off: again.
    let drawn = h.state().thumbnails.drawn;
    h.state_mut().set_game_shaders(false);
    settle(&mut h);
    assert!(h.state().thumbnails.drawn - drawn >= kept as u64);
}

/// Where the window keeps going (`background_jobs`, as the desktop app
/// runs), a gallery's pictures have their models and textures read apart
/// from the window and are drawn in a later frame, each once: the gallery
/// looks as it does with them made in the frame (a picture of a model with
/// large textures took a frame of 7 to 9 ms so).
#[test]
fn a_gallery_s_pictures_are_read_apart_and_look_the_same() {
    for shaders in [false, true] {
        with_game_shaders(shaders, a_gallery_s_pictures_are_read_apart_and_look_the_same_in);
    }
}

fn a_gallery_s_pictures_are_read_apart_and_look_the_same_in() {
    let gallery = |apart: bool| {
        let (mut h, _area) = area_harness(if apart { "gallery-apart" } else { "gallery-here" })?;
        game_shaders_ready(&mut h);
        {
            let app = h.state_mut();
            app.background_jobs = apart;
            app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
            (app.palette.tiles, app.palette.custom) = (false, false);
            app.palette.filter = "chest".into();
            app.settings.palette_gallery = true;
        }
        let mut read_apart = 0;
        for _ in 0..2000 {
            h.run_steps(1);
            let t = &h.state().thumbnails;
            read_apart = read_apart.max(t.reading());
            if t.waiting() == 0 && t.reading() == 0 && t.kept() > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        h.run_steps(2);
        let t = &h.state().thumbnails;
        assert_eq!((t.waiting(), t.reading()), (0, 0), "every picture in sight made");
        assert_eq!(t.drawn, t.kept() as u64, "each drawn once");
        assert_eq!(read_apart > 0, apart, "read apart only where the window keeps going");
        // The palette's pictures, as drawn: the area view left out, and
        // the log and the status bar under it, which name the module's
        // path (another for each harness, and cut where the checkout's
        // path makes it reach).
        let ppp = h.ctx.pixels_per_point();
        // (The dock: its type is named by a dropdown in the narrow dock.)
        let palette = right_dock_rect(&h);
        let log = h.get_all_by_label("Copy Log").next().expect("the log's Copy").rect();
        let image = h.render().expect("render");
        let x = ((palette.min.x * ppp) as u32).min(image.width());
        let bottom = ((log.min.y * ppp) as u32).min(image.height());
        Some(image::imageops::crop_imm(&image, x, 0, image.width() - x, bottom).to_image())
    };
    let Some(apart) = gallery(true) else { return };
    let here = gallery(false).unwrap();
    let differ = apart.pixels().zip(here.pixels()).filter(|(a, b)| a != b).count();
    // (Both kept, to look at: target/test-output/gallery-apart.)
    let dir = mg_testkit::output_dir("gallery-apart");
    apart.save(dir.join("apart.png")).unwrap();
    here.save(dir.join("here.png")).unwrap();
    assert!(differ < 50, "{differ} pixels differ");
}

/// Replace Selected with This, on a blueprint in the palette: the selected
/// object of its type becomes one of that blueprint, where it stands; the
/// others stay; one undo.
#[test]
fn the_palette_replaces_the_selected_object() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("replace") else { return };
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    {
        let app = h.state_mut();
        app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.palette.filter = "nw_wp_tavern".into();
        app.area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    }
    h.run_steps(5);
    let read = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let w = &git.root.list("WaypointList").unwrap()[i];
        (
            w.resref("TemplateResRef").map(|r| r.to_string()),
            w.float("XPosition"),
            w.float("YPosition"),
        )
    };
    let (first, second) = (read(&mut h, 0), read(&mut h, 1));
    h.get_by_label(&tavern).click_secondary();
    h.run_steps(2);
    open_submenu(&mut h, "Replace Selected");
    h.get_by_label("Replace Selected with This").click();
    h.run_steps(3);
    let now = read(&mut h, 0);
    assert_eq!(now.0.as_deref(), Some("nw_wp_tavern"));
    assert_eq!((now.1, now.2), (first.1, first.2), "where it stood");
    assert_eq!(read(&mut h, 1), second, "the other is untouched");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(read(&mut h, 0), first, "one undo");
    // Keeping its tag (and name, scripts, variables): the placeholder's.
    let tag = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let w = &git.root.list("WaypointList").unwrap()[0];
        (w.string("Tag").map(<[u8]>::to_vec), w.get("LocalizedName").cloned())
    };
    let own = tag(&mut h);
    h.get_by_label(&tavern).click_secondary();
    h.run_steps(2);
    open_submenu(&mut h, "Replace Selected");
    h.get_by_label("Replace Selected, Keeping Tags and Scripts").click();
    h.run_steps(3);
    assert_eq!(read(&mut h, 0).0.as_deref(), Some("nw_wp_tavern"), "of the blueprint");
    assert_eq!(tag(&mut h), own, "with its own tag and name");
}

fn ground_beside_gallery(h: &Harness<'_, Moonglow>, area: ResRef) -> egui::Pos2 {
    let window = h
        .state()
        .dock
        .iter_leaves()
        .find(|(p, _)| !p.surface.is_main())
        .map(|(_, leaf)| leaf.rect)
        .unwrap();
    // (In the area's pane, clear of its toolbar.)
    let at_area = h.state().dock.find_tab(&Tab::Area(area)).unwrap();
    let pane = h
        .state()
        .dock
        .iter_leaves()
        .find(|(p, _)| p.surface == at_area.surface && p.node == at_area.node)
        .map(|(_, leaf)| leaf.viewport)
        .unwrap();
    let pane = egui::Rect::from_min_max(
        pane.min + egui::vec2(10.0, 200.0),
        pane.max - egui::vec2(10.0, 10.0),
    );
    let spots = (0..=20).flat_map(|x| (0..=20).map(move |y| (x as f32 * 2.0, y as f32 * 2.0)));
    spots
        .map(|(x, y)| screen(h, area, glam::Vec3::new(x, y, 0.0)))
        .find(|p| !window.expand(8.0).contains(*p) && pane.contains(*p))
        .expect("ground beside the gallery")
}

/// The Waypoints palette opens its own gallery. A click takes a flag to
/// place and its menu gives it only to the waypoints in the selection.
#[test]
fn waypoint_gallery_places_drags_and_gives_flags() {
    use mg_area::ObjectKind::Waypoint;
    use mg_gff::Value;
    use mg_ui::appearance_gallery::Kind;
    let Some((mut h, area)) = area_harness("waypoint-gallery") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let list =
        |h: &mut Harness<'_, Moonglow>| field(h, &git).list(Waypoint.list()).unwrap().to_vec();
    let mut before = list(&mut h);
    before[0].set("Appearance", Value::Byte(2));
    before[1].set("Appearance", Value::Byte(1));
    before[1].set("Tag", Value::String(b"WP_WATCH_01".to_vec()));
    before[1].set("HasMapNote", Value::Byte(1));
    before[1].set("MapNoteEnabled", Value::Byte(1));
    before[1].set(
        "MapNote",
        Value::LocString(LocString::from_text(Language::ENGLISH, Gender::Male, "Gate")),
    );
    let set = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root(),
        label: Waypoint.list().into(),
        value: Some(Value::List(before.clone())),
    };
    let app = h.state_mut();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("flags", vec![set])));
    app.settings.window_sizes = vec![("placeable-gallery".into(), [360, 470])];
    show_palette(app);
    let game = app.game.as_deref().unwrap();
    let flags = game.table("waypoint").unwrap();
    let name = game
        .string(mg_core::StrRef(flags.get_int(2, "STRREF").unwrap() as u32))
        .unwrap()
        .to_string();
    settle(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Waypoint, 0), (Waypoint, 1)];
    palette_type(&mut h, "Waypoints");
    settle(&mut h);
    palette_more(&h).click();
    settle(&mut h);
    h.get_by_label("All Appearances…").click();
    settle(&mut h);
    assert_eq!(h.state().placeable_gallery.as_ref().unwrap().kind, Kind::Waypoint);
    let tile = |n: &egui_kittest::Node<'_>| n.rect().height() > 60.0;
    h.get_all_by_label(&name).find(tile).unwrap().click_secondary();
    settle(&mut h);
    h.get_by_label("Give to the Selection").click();
    settle(&mut h);
    let mut expected = before.clone();
    expected[1].set("Appearance", Value::Byte(2));
    assert_eq!(list(&mut h), expected);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(list(&mut h), before);
    let from = h.get_all_by_label(&name).find(tile).unwrap().rect().center();
    click_pos(&h, from);
    settle(&mut h);
    let taken = h.state().palette.placing_appearance.as_ref().unwrap();
    assert_eq!((taken.kind, taken.row), (Kind::Waypoint, 2));
    let to = ground_beside_gallery(&h, area);
    h.hover_at(to);
    settle(&mut h);
    let ghost = h.state().area_views[&area].ghost_shown.as_ref().unwrap();
    assert_eq!(ghost.kind, Waypoint);
    assert_eq!(
        ghost.preview.as_ref().unwrap().base.model,
        flags.get(2, "RESREF").unwrap().to_lowercase()
    );
    press(&h, to, true, egui::Modifiers::SHIFT);
    press(&h, to, false, egui::Modifiers::SHIFT);
    settle(&mut h);
    assert!(h.state().palette.placing_appearance.is_some());
    assert_eq!(list(&mut h).len(), 3);
    click_pos(&h, to);
    settle(&mut h);
    assert!(h.state().palette.placing_appearance.is_none());
    assert_eq!(list(&mut h).len(), 4);
    drag(&mut h, from, to);
    settle(&mut h);
    let placed = list(&mut h);
    assert_eq!(placed.len(), 5);
    for item in &placed[2..] {
        assert_eq!(item.get("Appearance"), Some(&Value::Byte(2)));
        assert_eq!(item.string("Tag").unwrap(), mg_module::blueprints::tag(&name).as_bytes());
    }
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(list(&mut h), placed[..4]);
}

/// The Placeable Gallery (Tools, and the palette's All Appearances…) is
/// open without a placeable's Properties: a click on a picture takes the
/// appearance to place, as the palette's click does (the owner's ask), its
/// ghost over the area and a click there placing it; a picture's menu
/// gives it to the placeables selected in the area; a double click makes
/// a blueprint of it with the Placeable Wizard. Models that are only an
/// effect have pictures too.
#[test]
fn the_placeable_gallery_places_gives_and_makes_an_appearance() {
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("placeable-gallery") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
        // (A small window, so some of the area shows beside it.)
        app.settings.window_sizes = vec![("placeable-gallery".into(), [330, 430])];
        app.actions.push(mg_ui::Action::PlaceableGallery);
    }
    h.run_steps(5);
    assert!(h.query_by_label_contains("Click to place a new object").is_some());
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Placeable, 0)];
    h.state_mut().placeable_gallery.as_mut().unwrap().filter = "Flame".into();
    h.run_steps(40);
    assert!(
        h.query_by_label_contains("right-click for Give to the Selection (1 placeable)").is_some()
    );
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-placeable-gallery").join("gallery.png")).unwrap();
    let appearance = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&git_key).unwrap();
        git.root.list("Placeable List").unwrap()[0].integer("Appearance").unwrap()
    };
    let count = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().len()
    };
    let was = appearance(&mut h);
    let tile = |n: &egui_kittest::Node<'_>| n.rect().height() > 90.0;
    // Its menu: given to the selection.
    h.get_all_by_label("Flame").find(tile).expect("a flame's picture").click_secondary();
    h.run_steps(2);
    h.get_by_label("Give to the Selection").click();
    h.run_steps(3);
    let now = appearance(&mut h);
    assert_ne!(now, was, "the chest is a flame");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Appearance"));
    // A click: taken to place, nothing changed yet; a click in the area
    // places it there.
    h.get_all_by_label("Flame").find(tile).unwrap().click();
    h.run_steps(2);
    assert!(h.state().palette.placing_appearance.is_some(), "taken to place");
    assert_eq!(count(&mut h), 1);
    let from = h.get_all_by_label("Flame").find(tile).unwrap().rect().center();
    let to = ground_beside_gallery(&h, area);
    h.hover_at(to);
    h.run_steps(3);
    let ghost = h.state().area_views[&area].ghost_shown.clone().expect("its ghost, at once");
    assert_eq!(ghost.kind, ObjectKind::Placeable);
    press(&h, to, true, egui::Modifiers::NONE);
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(count(&mut h), 2, "placed with a click");
    assert!(h.state().palette.placing_appearance.is_none(), "put down after one");
    // Dragged into the area's view (beside the gallery's window), a picture
    // places a placeable of that appearance there.
    h.hover_at(from);
    h.run_steps(1);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
        h.run_steps(1);
    }
    // Over the area it shows, see-through, where it would go.
    let ghost = h.state().area_views[&area].ghost_shown.clone().expect("its ghost");
    assert_eq!(ghost.kind, ObjectKind::Placeable);
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(count(&mut h), 3, "a third placeable");
    let ws = h.state_mut().ws.as_mut().unwrap();
    let list = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
    for placed in &list[1..] {
        assert_eq!(placed.integer("Appearance"), Some(now), "of the flame");
        assert_eq!(placed.integer("Static"), Some(1));
    }
    // A double click: the Placeable Wizard, making a blueprint of it.
    // (Both clicks in one frame: the harness gives each event it queues a
    // frame of its own, a quarter of a second, past a double click's time;
    // and a while after the clicks before, or it is a triple.)
    let at = h.get_all_by_label("Flame").find(tile).unwrap().rect().center();
    h.hover_at(at);
    h.run_steps(60);
    for pressed in [true, false, true, false] {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    h.run_steps(3);
    let w = h.state().blueprint_wizard.clone().expect("the Placeable Wizard");
    assert_eq!(w.kind, mg_module::palette::BlueprintKind::Placeable);
    assert!(
        w.given.iter().any(|(l, v)| *l == "Appearance" && *v == mg_gff::Value::Dword(now as u32))
    );
    assert!(w.name.contains("Flame"), "named for it: {}", w.name);
}

/// An appearance is given to every object selected that lacks it: with
/// the first selected already of it, the gallery gave it to none of the
/// others (the review's B18).
#[test]
fn the_gallery_gives_an_appearance_the_first_selected_has_to_the_others() {
    use mg_area::ObjectKind;
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("gallery-gives-all") else { return };
    let git_key = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let chest = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let edits = [12.0, 16.0]
            .map(|x| {
                let at = Placement { position: [x, 20.0, 0.0], rotation: 0.0 };
                let item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
                mg_edit::Edit::insert_item(
                    git_key,
                    mg_edit::GffPath::root(),
                    "Placeable List",
                    0,
                    item,
                )
            })
            .to_vec();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
        app.settings.window_sizes = vec![("placeable-gallery".into(), [330, 430])];
        app.actions.push(mg_ui::Action::PlaceableGallery);
    }
    h.run_steps(5);
    h.state_mut().placeable_gallery.as_mut().unwrap().filter = "Flame".into();
    let appearances = |h: &mut Harness<'_, Moonglow>| -> Vec<i64> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let list = ws.doc(&git_key).unwrap().root.list("Placeable List").unwrap().to_vec();
        list.iter().map(|s| s.integer("Appearance").unwrap()).collect()
    };
    let chest = appearances(&mut h)[0];
    let give = |h: &mut Harness<'_, Moonglow>, selection: &[usize]| {
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            selection.iter().map(|&i| (ObjectKind::Placeable, i)).collect();
        h.run_steps(40);
        let tile = |n: &egui_kittest::Node<'_>| n.rect().height() > 90.0;
        h.get_all_by_label("Flame").find(tile).expect("a flame's picture").click_secondary();
        h.run_steps(2);
        h.get_by_label("Give to the Selection").click();
        h.run_steps(3);
    };
    // The first alone, then both, the first selected first.
    give(&mut h, &[0]);
    let flame = appearances(&mut h)[0];
    assert_ne!(flame, chest);
    assert_eq!(appearances(&mut h), [flame, chest]);
    give(&mut h, &[0, 1]);
    assert_eq!(appearances(&mut h), [flame, flame], "the second too");
}

/// The palette's pictures of items are kept by the body armor is shown on
/// (Options › General): on a woman, hers are made; on a man again, his are
/// there, not made again.
#[test]
fn the_palette_s_item_pictures_are_kept_by_who_wears_them() {
    let Some((mut h, _)) = blueprint_harness("nw_aarcl001", "gallery_gender", ResType::UTI) else {
        return;
    };
    {
        let app = h.state_mut();
        app.settings.palette_gallery = true;
        app.palette.kind = mg_module::palette::BlueprintKind::Item;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.palette.filter = "nw_aarcl001".into();
        show_palette(app);
    }
    // (Each time until the pictures asked for are made: `settle` waits
    // for them, however many frames that takes.)
    settle(&mut h);
    let drawn = |h: &Harness<'_, Moonglow>| h.state().thumbnails.drawn;
    let his = drawn(&h);
    assert!(his > 0, "the man's pictures");
    h.state_mut().settings.armor_on_woman = true;
    settle(&mut h);
    let hers = drawn(&h);
    assert!(hers > his, "the woman's, made");
    h.state_mut().settings.armor_on_woman = false;
    settle(&mut h);
    assert_eq!(drawn(&h), hers, "the man's, kept");
    h.state_mut().settings.armor_race = Some(0);
    settle(&mut h);
    let dwarf = drawn(&h);
    assert!(dwarf > hers, "a dwarf's, made");
    h.state_mut().settings.armor_race = None;
    settle(&mut h);
    assert_eq!(drawn(&h), dwarf, "the human's, kept");
    h.state_mut().settings.armor_phenotype = 2;
    settle(&mut h);
    let large = drawn(&h);
    assert!(large > dwarf, "a large human's, made");
    h.state_mut().settings.armor_phenotype = 0;
    h.state_mut().settings.armor_race = Some(9999);
    settle(&mut h);
    assert_eq!(drawn(&h), large, "a race the game lacks is shown as a human: kept ones");
}

/// Next Pane (F6) to the palettes puts the palette's cursor at its first
/// row (GitHub issue 12): Right opens it there, with no arrow pressed
/// first.
#[test]
fn next_pane_puts_the_palette_s_cursor_at_its_first_row() {
    use mg_module::palette::BlueprintKind;
    let Some((mut h, _)) = area_harness("palette-next-pane") else { return };
    h.state_mut().palette.kind = BlueprintKind::Waypoint;
    h.state_mut().palette.tiles = false;
    h.state_mut().palette.custom = false;
    h.run_steps(3);
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    assert!(h.query_by_label(&tavern).is_none(), "the category closed");
    // (The keys nowhere yet are taken as the middle's, the area's: the
    // palettes next.)
    h.key_press(egui::Key::F6);
    h.run_steps(3);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(4);
    assert!(h.query_by_label(&tavern).is_some(), "opened from the first row");
}

/// The palette's Gallery marks a blueprint whose appearance has no model
/// (dansen9191's report: such a blueprint showed an empty picture, and
/// nothing said why): the standard chest, its placeables.2da row made to
/// name a model no one has (the module's copy of the table), shows "No
/// model" in a red frame; another chest, whose row is as it was, doesn't.
/// The picture goes to `target/test-output/ui-gallery-no-model/`.
#[test]
fn the_palette_s_gallery_marks_a_blueprint_with_no_model() {
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, _: ResRef| {
        let utp = Gff::read(&game.resman.get(&chest).unwrap()).unwrap();
        let row = utp.root.integer("Appearance").unwrap();
        let table = game.table("placeables").unwrap();
        let model = table.get(row as usize, "ModelName").unwrap().to_ascii_lowercase();
        let text = game.resman.get_named("placeables", ResType::TWODA).unwrap();
        let text = String::from_utf8_lossy(&text);
        let lines: Vec<String> = text
            .split("\r\n")
            .flat_map(|l| l.split('\n'))
            .map(|line| {
                if line.split_whitespace().next() != Some(&row.to_string()) {
                    return line.to_string();
                }
                (line.split(' ').map(|w| {
                    if w.eq_ignore_ascii_case(&model) {
                        "plc_x99".to_string()
                    } else {
                        w.to_string()
                    }
                }))
                .collect::<Vec<_>>()
                .join(" ")
            })
            .collect();
        m.set(
            ResKey::parse("placeables", ResType::TWODA).unwrap(),
            lines.join("\r\n").into_bytes(),
        );
    };
    let Some((mut h, _area)) =
        area_harness_with("gallery-no-model", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Placeable;
        (p.tiles, p.custom) = (false, false);
        p.filter = "plc_chest".into();
    }
    h.state_mut().settings.palette_gallery = true;
    h.state_mut().settings.gallery_tile = Some(64);
    // (A few are made a frame.)
    h.run_steps(40);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-gallery-no-model").join("gallery.png")).unwrap();
    assert!(h.state().thumbnails.blueprint_has_no_model(chest), "the chest is marked");
    // (Another chest of another row is not.)
    let game = h.state().game.clone().unwrap();
    let row = |key: ResKey| {
        let data = game.resman.get(&key).unwrap();
        Gff::read(&data).unwrap().root.integer("Appearance")
    };
    let others = ["plc_chest2", "plc_chest3", "plc_chest4", "plc_chest5"]
        .map(|r| ResKey::parse(r, ResType::UTP).unwrap())
        .into_iter()
        .filter(|k| game.resman.contains(k) && row(*k) != row(chest))
        .collect::<Vec<_>>();
    assert!(!others.is_empty());
    for other in others {
        assert!(!h.state().thumbnails.blueprint_has_no_model(other), "{other} is not marked");
    }
}

/// A blueprint's menu in the palette copies its ResRef and its Tag, the
/// game's as the module's, without opening it (Troubletcat's ask after
/// 3.1.0: they opened the game's blueprints to copy them for a script).
#[test]
fn a_blueprint_s_resref_and_tag_are_copied_from_the_palette() {
    let Some(mut h) = game_harness("palette-copy") else { return };
    let torch = ResKey::parse("nw_it_torch001", ResType::UTI).unwrap();
    let tag = {
        let game = h.state().game.clone().unwrap();
        let g = Gff::read(&game.resman.get(&torch).unwrap()).unwrap();
        String::from_utf8(g.root.string("Tag").unwrap().to_vec()).unwrap()
    };
    {
        let app = h.state_mut();
        show_palette(app);
        app.palette.kind = mg_module::palette::BlueprintKind::Item;
        app.palette.tiles = false;
        app.palette.custom = false;
        app.palette.filter = "Torch".into();
    }
    settle(&mut h);
    let copied = |h: &mut Harness<'_, Moonglow>, label: &str| -> Vec<String> {
        h.get_all_by_label("Torch").next().expect("the torch listed").click_secondary();
        h.run_steps(3);
        open_submenu(h, "Copy");
        h.get_by_label(label).click();
        h.step();
        let out: Vec<String> = (h.output().platform_output.commands.iter())
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        h.run_steps(2);
        out
    };
    assert_eq!(copied(&mut h, "Copy ResRef"), ["nw_it_torch001"]);
    assert_eq!(copied(&mut h, "Copy Tag"), [tag]);
}

/// A blueprint's menu in the palette keeps its related commands in
/// submenus of one level (the owner's ask after 3.1.4, as the area
/// toolbar's Shadows and Walkmesh… keep theirs behind one button): the two
/// Replace Selected and the two Copy, every command still offered.
#[test]
fn the_palette_s_blueprint_menu_groups_its_commands_in_submenus() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-submenus");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let mut g = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let key = ResKey::parse("mg_gate_a", ResType::UTW).unwrap();
    g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
    let name = LocString::from_text(Language::ENGLISH, Gender::Male, "Gate A");
    g.root.set("LocalizedName", mg_gff::Value::LocString(name));
    g.root.set("Tag", mg_gff::Value::String(b"MG_GATE_A".to_vec()));
    let made = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("setup", vec![made])).unwrap();
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    (app.palette.tiles, app.palette.custom) = (false, true);
    app.palette.filter = "Gate A".into();
    let mut h = harness(app, 900.0, 700.0);
    settle(&mut h);
    h.get_by_label("Gate A").click_secondary();
    h.run_steps(3);
    let top = menu_items(&h, "Delete");
    // (The type's wizard in the New group, after the row's own commands.)
    assert!(top[6].starts_with("New "), "the type's wizard: {top:?}");
    assert_eq!(
        [&top[..6], &top[7..]].concat(),
        [
            "Edit",
            "Find References",
            "Replace Selected",
            "Update Instances",
            "Copy",
            "Edit Copy…",
            "Add to Favorites",
            "Export…",
            "Delete"
        ],
        "{top:?}"
    );
    assert_eq!(
        submenu_items(&mut h, "Replace Selected", "Replace Selected with This"),
        ["Replace Selected with This", "Replace Selected, Keeping Tags and Scripts"]
    );
    assert_eq!(submenu_items(&mut h, "Copy", "Copy Tag"), ["Copy ResRef", "Copy Tag"]);
    // An item of a submenu does what it did, and closes the menu.
    h.get_by_label("Copy Tag").click();
    h.step();
    let copied: Vec<String> = (h.output().platform_output.commands.iter())
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(copied, ["MG_GATE_A"]);
    h.run_steps(2);
    assert!(h.query_by_label("Copy ResRef").is_none(), "the menu closed");
    assert!(h.query_by_label("Edit Copy…").is_none(), "the menu closed");
}

/// Where the palette's search field is, with `hint` in it (nothing typed).
fn search_rect(h: &Harness<'_, Moonglow>, hint: &str) -> egui::Rect {
    let by_hint = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some(hint);
    h.get(egui_kittest::kittest::by().predicate(by_hint)).rect()
}

/// What the palette's list shows: the labels under its search field (at
/// `search`), in its column (categories, rows and pictures; open ones'
/// too).
fn palette_labels(
    h: &Harness<'_, Moonglow>,
    search: egui::Rect,
) -> std::collections::BTreeSet<String> {
    // (On the screen: the categories far out of sight are not built.)
    let bottom = h.ctx.content_rect().bottom();
    h.query_all_by_label_contains("")
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .filter(|n| {
            let r = n.rect();
            r.top() > search.bottom() && r.left() >= search.left() - 30.0 && r.top() < bottom
        })
        .filter_map(|n| n.accesskit_node().label())
        .collect()
}

/// A search opens the categories with a match as it is typed; cleared,
/// each category is open or closed again as it was before the search
/// (the builder's report on 3.1.4: every category stayed open, which the
/// Gallery's pictures made plain). One opened before it stays open.
#[test]
fn a_search_cleared_leaves_the_categories_as_they_were() {
    let Some((mut h, _area)) = area_ui_harness("palette-search-folds") else { return };
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Placeable;
        (p.tiles, p.custom) = (false, false);
        p.filter.clear();
    }
    h.state_mut().settings.palette_gallery = true;
    settle(&mut h);
    let hint = search_rect(&h, "Search name, tag, resref");
    let first = palette_labels(&h, hint);
    // A category opened: its rows under it.
    let header = first
        .iter()
        .find(|l| l.ends_with(')') && l.contains(" ("))
        .expect("a category with blueprints")
        .clone();
    h.get_by_label(&header).click();
    settle(&mut h);
    let before = palette_labels(&h, hint);
    assert!(before.iter().any(|l| !first.contains(l)), "{header} opened: {before:?}");
    h.state_mut().palette.filter = "chest".into();
    settle(&mut h);
    let found = palette_labels(&h, hint);
    assert!(found.iter().any(|l| !before.contains(l)), "the search opens others: {found:?}");
    h.state_mut().palette.filter.clear();
    settle(&mut h);
    assert_eq!(palette_labels(&h, hint), before, "every category as it was before the search");
    // The List as well.
    h.state_mut().settings.palette_gallery = false;
    settle(&mut h);
    let listed = palette_labels(&h, hint);
    h.state_mut().palette.filter = "chest".into();
    settle(&mut h);
    h.state_mut().palette.filter.clear();
    settle(&mut h);
    assert_eq!(palette_labels(&h, hint), listed, "in the List too");
}

/// A search that finds blueprints in every category, scrolled through in
/// the List and the Gallery: the categories out of sight take the room
/// they took when last drawn (not built), so every category in sight moves
/// by the wheel's distance, none jumping as one comes into sight, and the
/// last is reached.
#[test]
fn a_search_s_categories_out_of_sight_keep_their_room() {
    let Some((mut h, _area)) = area_harness("palette-search-rooms") else { return };
    for gallery in [false, true] {
        {
            let p = &mut h.state_mut().palette;
            p.kind = mg_module::palette::BlueprintKind::Placeable;
            (p.tiles, p.custom) = (false, false);
            p.filter.clear();
        }
        h.state_mut().settings.palette_gallery = gallery;
        settle(&mut h);
        let hint = search_rect(&h, "Search name, tag, resref");
        h.state_mut().palette.filter = "e".into();
        settle(&mut h);
        let bottom = h.ctx.content_rect().bottom();
        let headers = |h: &Harness<'_, Moonglow>| -> Vec<(String, f32)> {
            let mut v: Vec<(String, f32)> = h
                .query_all_by_label_contains(" (")
                .filter(|n| n.accesskit_node().bounding_box().is_some())
                .filter(|n| {
                    n.accesskit_node().role() == egui::accesskit::Role::Button
                        || n.accesskit_node().label().is_some_and(|l| l.ends_with(')'))
                })
                .filter_map(|n| {
                    let (label, r) = (n.accesskit_node().label()?, n.rect());
                    let shown = r.top() > hint.bottom() && r.bottom() < bottom - 4.0;
                    (shown && r.left() >= hint.left() - 30.0 && label.ends_with(')'))
                        .then_some((label, r.top()))
                })
                .collect();
            v.sort_by(|a, b| a.1.total_cmp(&b.1));
            v
        };
        let at = egui::pos2(hint.center().x, hint.bottom() + 120.0);
        // (A step of the wheel: the Gallery's categories are many pictures
        // tall.)
        let step = if gallery { 300.0 } else { 200.0 };
        let (mut was, mut seen) = (headers(&h), std::collections::BTreeSet::new());
        assert!(!was.is_empty(), "categories found");
        let (mut moved, mut wheel, mut ended) = (0, None, false);
        for _ in 0..200 {
            h.hover_at(at);
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -step),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            settle(&mut h);
            let now = headers(&h);
            // (Each in sight before and after moved by as much, the wheel's
            // step, or less at the end: all by the same.)
            let steps: Vec<f32> = (now.iter())
                .filter_map(|(l, y)| was.iter().find(|(m, _)| m == l).map(|(_, w)| w - y))
                .collect();
            if let Some(&first) = steps.first() {
                assert!(
                    steps.iter().all(|s| (s - first).abs() < 0.5),
                    "gallery {gallery}: {steps:?} {was:?} {now:?}"
                );
                // (As far as the wheel's first move, every one, until the
                // end, where it moves less once and then not at all.)
                let wheel = *wheel.get_or_insert(first);
                match ended {
                    false if first < wheel - 0.5 => ended = true,
                    false => assert!((first - wheel).abs() < 0.5, "moved {first} of {wheel}"),
                    true => assert!(first.abs() < 0.5, "moved {first} past the end"),
                }
                moved += (first > 0.5) as usize;
            }
            seen.extend(now.iter().map(|(l, _)| l.clone()));
            was = now;
        }
        // (In the Gallery a category's pictures may fill the view: fewer
        // steps have two headers to compare.)
        assert!(moved > 1, "gallery {gallery}: scrolled {moved} times");
        assert!(seen.len() > 4, "gallery {gallery}: categories seen {seen:?}");
    }
}

/// The tiles palette's search opens the headings with a match, in the
/// Gallery a terrain's pictures too; cleared, each heading is again as it
/// was before the search.
#[test]
fn the_tiles_palette_s_search_cleared_leaves_its_headings_as_they_were() {
    let Some((mut h, _area)) = area_ui_harness("tiles-search-folds") else { return };
    h.state_mut().palette.tiles = true;
    h.state_mut().palette.filter.clear();
    h.state_mut().settings.palette_gallery = true;
    settle(&mut h);
    let hint = search_rect(&h, "Search name, model");
    let before = palette_labels(&h, hint);
    h.state_mut().palette.filter = "water".into();
    settle(&mut h);
    let found = palette_labels(&h, hint);
    assert!(found.iter().any(|l| !before.contains(l)), "the search opens headings: {found:?}");
    h.state_mut().palette.filter.clear();
    settle(&mut h);
    assert_eq!(palette_labels(&h, hint), before, "every heading as it was before the search");
}

/// Two groupings, as TDoD's project has them: `kind` among placeables
/// and waypoints (a group of its own for each, by its `types`), with a
/// list beside the project file; `role` among the items alone.
const GROUPINGS: &str = r#"
[palette.kind]
types = ["utp", "utw"]
from = "palette_kinds.toml"
[[palette.kind.group]]
name = "Chests"
types = ["utp"]
names = ["chest"]
[[palette.kind.group]]
name = "Gates"
types = ["utw"]
names = ["gate"]
[palette.role]
title = "Role"
types = ["uti"]
"#;

/// The palette's headers whose labels begin with `start`, top down.
fn headers(h: &Harness<'_, Moonglow>, start: &str) -> Vec<(String, f32)> {
    let mut found: Vec<(String, f32)> = h
        .query_all_by_label_contains(start)
        .filter_map(|n| Some((n.accesskit_node().label()?, n.rect().top())))
        .filter(|(l, _)| l.starts_with(start))
        .collect();
    found.sort_by(|a, b| a.1.total_cmp(&b.1));
    found
}

/// Group by (the project's `[palette.*]`): a grouping shows a palette's
/// blueprints under its groups, each with the categories in it (Then by
/// Category) or in a list, Other last; a blueprint in two groups shows
/// under both, and its rows are keyed by their place (the click and the
/// arrow keys go from the row clicked); the search is within the
/// grouping; each grouping keeps its groups open; Group by is each
/// palette type's, shown only where the project offers a grouping; the
/// Custom palette as the Standard.
#[test]
fn the_palette_groups_blueprints_by_the_project_s_groupings() {
    use mg_edit::{Command, Edit};
    use mg_module::palette::BlueprintKind;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-groupings");
    let path = sample_module(&dir);
    std::fs::write(dir.join("sample.moonglow.toml"), GROUPINGS).unwrap();
    std::fs::write(dir.join("palette_kinds.toml"), "\"Treasure\" = [\"plc_chest1\"]\n").unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    assert!(app.ws.as_ref().unwrap().module.project_file.warnings.is_empty());
    // Two gates of the module's.
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let edits = ["mg_gate_a", "mg_gate_b"]
        .iter()
        .map(|n| {
            let key = ResKey::parse(n, ResType::UTW).unwrap();
            let mut g = base.clone();
            g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
            let name = format!("Gate {}", n.chars().last().unwrap().to_ascii_uppercase());
            let ls = LocString::from_text(Language::ENGLISH, Gender::Male, name.as_str());
            g.root.set("LocalizedName", mg_gff::Value::LocString(ls));
            Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }
        })
        .collect();
    app.ws.as_mut().unwrap().apply(Command::new("gates", edits)).unwrap();
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter.clear();
    app.settings.name_resrefs = true;
    let mut h = harness(app, 900.0, 1000.0);
    settle(&mut h);

    // By Category, until Group by is chosen: Kind and nothing else among
    // the placeables (Role is the items').
    h.get_by_label("Group by");
    assert!(headers(&h, "Chests (").is_empty());
    let line = h.get_by_label("Group by").rect().center().y;
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = (h.query_all(combo).map(|n| n.rect().center()))
        .find(|c| (c.y - line).abs() < 8.0)
        .expect("Group by's box");
    click_pos(&h, at);
    settle(&mut h);
    assert!(h.query_by_label("Role").is_none(), "not offered among the placeables");
    h.get_by_label("Kind").click();
    settle(&mut h);
    assert_eq!(h.state().settings.palette_group_by.get("utp").map(String::as_str), Some("kind"));
    let tops: Vec<String> = ["Chests (", "Treasure (", "Other ("]
        .iter()
        .map(|s| headers(&h, s).first().map(|x| x.0.clone()).unwrap_or_default())
        .collect();
    assert_eq!(tops[1], "Treasure (1)", "the list's group: {tops:?}");
    let place = |s: &str| headers(&h, s)[0].1;
    assert!(place("Chests (") < place("Treasure (") && place("Treasure (") < place("Other ("));
    assert!(headers(&h, "Gates").is_empty(), "the waypoints' group");

    // Searched within the grouping: plc_chest1 under both its groups,
    // Other gone.
    h.state_mut().palette.filter = "plc_chest1".into();
    settle(&mut h);
    assert!(headers(&h, "Other (").is_empty());
    let rows: Vec<egui::Rect> =
        h.query_all_by_label("Chest (plc_chest1)").map(|n| n.rect()).collect();
    assert_eq!(rows.len(), 2, "under Chests and Treasure");
    assert!(h.query_all_by_label_contains("Containers & Switches").next().is_some(), "nested");
    // The second clicked: it is selected, the cursor at its row (in
    // Treasure, the second group); the keys go on from there.
    let lower = rows.iter().max_by(|a, b| a.top().total_cmp(&b.top())).unwrap();
    click_pos(&h, lower.center());
    settle(&mut h);
    let selected = h.state().palette.selected.unwrap();
    assert_eq!(selected.resref.to_string(), "plc_chest1");
    let in_group = |h: &Harness<'_, Moonglow>| {
        let row = h.state().palette.cursor_row();
        row.map_or((None, false), |(p, b)| (p.first().copied(), b.is_some()))
    };
    assert_eq!(in_group(&h), (Some(1), true));
    h.key_press(egui::Key::ArrowUp);
    settle(&mut h);
    assert_eq!(in_group(&h), (Some(1), false), "up to its category's row, in Treasure");
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_eq!(in_group(&h), (Some(1), true), "and back to the row in Treasure");
    assert_eq!(h.state().palette.selected, Some(selected));

    // Then by Category off: a group's blueprints in a list.
    h.get_by_label("Then by Category").click();
    settle(&mut h);
    assert_eq!(h.state().settings.palette_flat, ["utp"]);
    assert!(h.query_all_by_label_contains("Containers & Switches").next().is_none(), "flat");
    assert_eq!(h.query_all_by_label("Chest (plc_chest1)").count(), 2);

    // The search cleared, a group opened is kept open: the grouping's.
    h.state_mut().palette.filter.clear();
    settle(&mut h);
    let open = |h: &Harness<'_, Moonglow>| h.state().settings.palette_open.clone();
    if !open(&h).iter().any(|k| k == "utp/standard/@kind/Treasure") {
        h.get_by_label("Treasure (1)").click();
        settle(&mut h);
    }
    assert!(open(&h).iter().any(|k| k == "utp/standard/@kind/Treasure"), "{:?}", open(&h));
    assert!(!open(&h).iter().any(|k| k.starts_with("utp/standard/0")), "no category's");

    // Each palette type its own: the doors have none of the project's
    // groupings (Group by offers Category and the built-in Source alone);
    // the waypoints are by Category until asked.
    h.state_mut().palette.kind = BlueprintKind::Door;
    settle(&mut h);
    let rows: Vec<bool> =
        h.query_all_by_value("Category").map(|n| n.accesskit_node().is_disabled()).collect();
    assert_eq!(rows, [false], "among the doors, Group by has Source to offer");
    h.state_mut().palette.kind = BlueprintKind::Waypoint;
    h.state_mut().palette.custom = true;
    settle(&mut h);
    h.get_by_label("Group by");
    assert!(headers(&h, "Gates (").is_empty(), "by Category");
    h.state_mut().settings.palette_group_by.insert("utw".into(), "kind".into());
    settle(&mut h);
    // The Custom palette's gates, under Gates, a row of each that is
    // edited as any.
    let gates = headers(&h, "Gates (");
    assert_eq!(gates.first().map(|g| g.0.as_str()), Some("Gates (2)"), "{gates:?}");
    // (Expand All: the palette's, under its search.)
    let search = search_rect(&h, "Search name, tag, resref");
    let below = |n: &egui_kittest::Node<'_>| (n.rect().top() - search.bottom()).abs();
    let expand = h
        .get_all_by_label("Expand All")
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .min_by(|a, b| below(a).total_cmp(&below(b)));
    expand.expect("Expand All").click();
    settle(&mut h);
    let menus = h.query_all_by_label("Edit").count();
    h.get_by_label("Gate A (mg_gate_a)").click_secondary();
    settle(&mut h);
    assert_eq!(h.query_all_by_label("Edit").count(), menus + 1, "its menu has Edit");
    h.query_all_by_label("Edit Copy…").next().expect("and Edit Copy");
}

/// Two groupings for the Filter: Kind (the chests, the barrels, and
/// plc_chest1 in a group of its own as well) and Ends
/// (the ResRefs ending in 1).
const FILTERED: &str = r#"
[palette.kind]
types = ["utp"]
[[palette.kind.group]]
name = "Chests"
names = ["chest"]
[[palette.kind.group]]
name = "Barrels"
names = ["barrel"]
[[palette.kind.group]]
name = "Firsts"
resrefs = ["plc_chest1"]
[palette.ends]
title = "Ends"
types = ["utp"]
[[palette.ends.group]]
name = "One"
resrefs = ["*1"]
"#;

/// Filter (the owner's ruling of 6 December 2026, "1A 2A 3A 4A 5A 6A 7A
/// 8A"): groups chosen in its popover narrow the palette, OR within a
/// grouping and AND across them; the toolbar says how many of the
/// palette's pass; the search and the keys work within what passes;
/// Favorites hold what passes alone; a chip's cross takes its group out;
/// Group by counts what each group shows, and a blueprint shows under
/// each of its groups; a group that is gone matches nothing, and the list
/// says so, with Clear Filter; the selection stays when its row is
/// filtered out.
#[test]
fn the_palette_s_filter_narrows_by_groups_of_several_groupings() {
    use mg_module::palette::BlueprintKind;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-filter");
    let path = sample_module(&dir);
    std::fs::write(dir.join("sample.moonglow.toml"), FILTERED).unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    assert!(app.ws.as_ref().unwrap().module.project_file.warnings.is_empty());
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter.clear();
    app.settings.name_resrefs = true;
    app.settings.palette_favorites = vec!["utp:plc_chest1".into(), "utp:plc_chest2".into()];
    let mut h = harness(app, 900.0, 1000.0);
    settle(&mut h);
    let chosen = |h: &Harness<'_, Moonglow>| h.state().settings.palette_filter.get("utp").cloned();
    // "N of M items" (filtered) or "N items": N and M.
    let items = |h: &Harness<'_, Moonglow>| -> (usize, Option<usize>) {
        let label = h
            .query_all_by_label_contains(" item")
            .filter_map(|n| n.accesskit_node().label().or_else(|| n.accesskit_node().value()))
            .find(|l| l.ends_with(" items") || l.ends_with(" item"))
            .expect("the toolbar's count");
        let words: Vec<&str> = label.split_whitespace().collect();
        let n = words[0].parse().unwrap();
        (n, (words[1] == "of").then(|| words[2].parse().unwrap()))
    };
    let (all, none) = items(&h);
    assert_eq!(none, None, "no filter yet");
    assert_eq!(headers(&h, "Favorites (").first().map(|x| x.0.as_str()), Some("Favorites (2)"));

    // Kind: Chests, chosen in Filter's popover.
    h.get_by_label("Filter").click();
    settle(&mut h);
    h.get_by_label("Kind: Chests").click();
    settle(&mut h);
    assert_eq!(chosen(&h), Some(vec!["kind/Chests".to_string()]));
    let (chests, of) = items(&h);
    assert_eq!(of, Some(all));
    assert!(chests > 2 && chests < all, "{chests} of {all}");
    // OR within Kind: the barrels as well.
    h.get_by_label("Kind: Barrels").click();
    settle(&mut h);
    let (either, _) = items(&h);
    assert!(either > chests, "{either} against {chests}");
    h.get_by_label("Kind: Barrels").click();
    // AND across groupings: the chests ending in 1.
    h.get_by_label("Ends: One").click();
    settle(&mut h);
    assert_eq!(chosen(&h), Some(vec!["kind/Chests".to_string(), "ends/One".to_string()]));
    let (both, _) = items(&h);
    assert!(both > 0 && both < chests, "{both} of the {chests} chests");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    h.get_by_label("Filter (2)");
    // Favorites: plc_chest1 alone passes.
    assert_eq!(headers(&h, "Favorites (").first().map(|x| x.0.as_str()), Some("Favorites (1)"));

    // The search within it: every row shown a chest ending in 1.
    h.state_mut().palette.filter = "chest".into();
    settle(&mut h);
    let rows = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let mut rows: Vec<(String, f32)> = h
            .query_all_by_label_contains("(plc_")
            .filter_map(|n| Some((n.accesskit_node().label()?, n.rect().top())))
            .collect();
        rows.sort_by(|a, b| a.1.total_cmp(&b.1));
        rows.into_iter().map(|r| r.0).collect()
    };
    let shown = rows(&h);
    assert!(!shown.is_empty());
    assert!(
        shown.iter().all(|r| r.to_lowercase().contains("chest") && r.ends_with("1)")),
        "{shown:?}"
    );
    // The keys go from row to row of those alone.
    h.get_by_label(&shown[0]).click();
    settle(&mut h);
    for _ in 0..3 {
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        let at = h.state().palette.selected.expect("a blueprint selected");
        assert!(at.resref.to_string().ends_with('1'), "{at:?}");
    }
    h.state_mut().palette.filter.clear();
    settle(&mut h);

    // A chip's cross takes its group out.
    h.get_by_label("Remove Ends: One from the filter").click();
    settle(&mut h);
    assert_eq!(chosen(&h), Some(vec!["kind/Chests".to_string()]));
    assert_eq!(items(&h).0, chests);

    // Group by Kind with Ends: One on top: Chests counts what it shows.
    {
        let s = &mut h.state_mut().settings;
        s.palette_group_by.insert("utp".into(), "kind".into());
        s.palette_filter.insert("utp".into(), vec!["ends/One".into()]);
    }
    settle(&mut h);
    let counted = headers(&h, "Chests (").first().map(|x| x.0.clone()).unwrap_or_default();
    assert_eq!(counted, format!("Chests ({both})"));
    // The same grouping in both (ruling 4A): with Kind: Chests chosen,
    // plc_chest1 shows under Firsts too, a group not chosen.
    h.state_mut().settings.palette_filter.insert("utp".into(), vec!["kind/Chests".into()]);
    settle(&mut h);
    let firsts = headers(&h, "Firsts (").first().map(|x| x.0.clone());
    assert_eq!(firsts.as_deref(), Some("Firsts (1)"));
    h.state_mut().settings.palette_group_by.clear();

    // A group gone since: nothing passes, and the list says why. What
    // was selected stays selected, its row out of sight.
    let selected = h.state().palette.selected;
    assert!(selected.is_some());
    h.state_mut().settings.palette_filter.insert("utp".into(), vec!["kind/Desks".into()]);
    settle(&mut h);
    assert_eq!(items(&h), (0, Some(all)));
    assert_eq!(h.state().palette.selected, selected, "the selection kept");
    h.get_by_label("No blueprints in Kind: Desks.");
    h.get_by_label("Clear Filter").click();
    settle(&mut h);
    assert_eq!(chosen(&h), None);
    assert_eq!(items(&h), (all, None));
}

/// How long a Filter change takes in the pane, on TDoD's placeables
/// where `MOONGLOW_HAKS` has `tdod_blueprints.hak` (else the game's),
/// with `palette_combined_filter`'s two groupings: the first frame of a
/// palette filtered (its sorts made), a change of the groups chosen, and
/// a frame with nothing changed. A timing: run it alone, under the quiet
/// lock (`tools/locks.sh hold quiet -- cargo test -p mg-ui --release
/// --test app palette_filter_timing -- --ignored --nocapture`).
#[test]
#[ignore]
fn palette_filter_timing() {
    use mg_module::palette::BlueprintKind;
    use mg_schema::{ExoString, StructExt, ifo};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-filter-timing");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let tdod = (mg_testkit::builder_hak_dirs().into_iter())
        .map(|d| d.join("tdod_blueprints.hak"))
        .find(|h| h.is_file());
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    if let Some(hak) = &tdod {
        mg_testkit::link_or_copy(hak, &user.join("hak/tdod_blueprints.hak")).unwrap();
        let mut item = ifo::MOD_HAK_LIST.new_item();
        item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("tdod_blueprints"));
        info.root.set(ifo::MOD_HAK_LIST.label, mg_gff::Value::List(vec![item]));
    }
    m.set_info(&info).unwrap();
    let path = dir.join("kinds.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let words = r"^.*?:\s*(.*?)\s*(?:,\s*after\b.*?)?\s*(?:\(|\[|$)";
    let kinds = [
        ("Plants", "plant bush fern flower flowers ivy tree grass shrub weed"),
        ("Containers", "chest barrel barrels crate crates box sack basket urn"),
        ("Food", "food bread cheese meat fish fruit apple ham pie"),
        ("Lights", "lamp lantern candle candles torch brazier chandelier"),
        ("Seats", "chair chairs stool bench throne"),
        ("Tables", "table tables desk counter"),
        ("Beds", "bed beds cot bedroll"),
    ];
    let sizes = [
        ("Large", "large big huge long tall"),
        ("Small", "small tiny short"),
        ("Broken", "broken ruined damaged rotten"),
    ];
    let mut toml = String::new();
    for (id, groups) in [("kind", &kinds[..]), ("property", &sizes[..])] {
        toml += &format!("[palette.{id}]\ntypes = [\"utp\"]\nwords_of = '{words}'\n");
        for (name, names) in groups {
            let names: Vec<String> = names.split(' ').map(|n| format!("\"{n}\"")).collect();
            toml += &format!(
                "[[palette.{id}.group]]\nname = \"{name}\"\nnames = [{}]\n",
                names.join(", ")
            );
        }
    }
    std::fs::write(dir.join("kinds.moonglow.toml"), toml).unwrap();
    let mut app = game_app(&root, Some(user));
    app.open_module(&path);
    assert!(app.ws.as_ref().unwrap().module.project_file.warnings.is_empty());
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter.clear();
    let mut h = harness(app, 1400.0, 1000.0);
    settle(&mut h);
    let frame = |h: &mut Harness<'_, Moonglow>, chosen: &[&str]| {
        let specs: Vec<String> = chosen.iter().map(|s| s.to_string()).collect();
        h.state_mut().settings.palette_filter.insert("utp".into(), specs);
        let started = std::time::Instant::now();
        h.step();
        started.elapsed()
    };
    let first = frame(&mut h, &["kind/Tables"]);
    settle(&mut h);
    let picks = [
        &["kind/Tables", "property/Large"][..],
        &["kind/Seats"],
        &["kind/Containers", "kind/Food", "property/Small"],
        &["property/Other"],
    ];
    let mut changes = Vec::new();
    for round in 0..5 {
        for p in picks {
            changes.push(frame(&mut h, p));
            settle(&mut h);
        }
        let _ = round;
    }
    let mut still = Vec::new();
    for _ in 0..20 {
        let started = std::time::Instant::now();
        h.step();
        still.push(started.elapsed());
    }
    changes.sort();
    still.sort();
    let total = h.state().palette.filter.len();
    let _ = total;
    eprintln!(
        "TIMING tdod={} first(sorts+filter)={first:?} change median={:?} max={:?} still median={:?}",
        tdod.is_some(),
        changes[changes.len() / 2],
        changes.last().unwrap(),
        still[still.len() / 2],
    );
}

/// Raise/Lower is offered where the tileset's palette lists it, whatever
/// its SET says, as Aurora offers it: dag01's palette lists it though the
/// SET says `HasHeightTransition=0`, tdm01's doesn't, and a builder's
/// palette for tdm01 that lists it (El Grillo's report: his tdm01 and
/// trf01 have raised tiles and the flag at 0) has it offered and chosen.
/// (Aurora under Wine, 2026-11-28: dag01's Terrain is Black, Eraser,
/// Floor, Raise/Lower; tdm01's has no Raise/Lower.) `MG_SHOT` keeps a
/// picture of each.
#[test]
fn raise_lower_is_offered_where_the_tileset_s_palette_lists_it() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let game = mg_rules::GameData::open(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    // The builder's palette: the game's tdm01 palette with Raise/Lower put
    // into its Terrain, in a user folder's override.
    let dir = mg_testkit::scratch_dir("ui-raise-lower-palette");
    let over = dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    let data = game.resman.get_named("tdm01palstd", mg_core::ResType::ITP).unwrap();
    let mut itp = mg_gff::Gff::read(&data).unwrap();
    for branch in itp.root.list_mut("MAIN").unwrap() {
        if branch.integer("ID") == Some(2) {
            let mut leaf = mg_gff::Struct::new(0);
            leaf.set("STRREF", mg_gff::Value::Dword(63292));
            leaf.set("RESREF", mg_gff::Value::ResRef(b"raiselower".to_vec()));
            branch.list_mut("LIST").unwrap().push(leaf);
        }
    }
    std::fs::write(over.join("tdm01palstd.itp"), itp.to_bytes().unwrap()).unwrap();
    let shots = shot_dir("ui-raise-lower-shots");
    let cases =
        [("dag01", None, true), ("tdm01", None, false), ("tdm01", Some(dir.join("user")), true)];
    for (i, (tileset, user, offered)) in cases.into_iter().enumerate() {
        let name = format!("raise-lower-{tileset}-{i}");
        let Some((mut h, _)) = area_ui_harness_with(&name, tileset, None, 4, user, &|_, _, _| {})
        else {
            return;
        };
        h.state_mut().palette.tiles = true;
        h.state_mut().palette.filter.clear();
        h.state_mut().settings.palette_gallery = false;
        show_palette(h.state_mut());
        settle(&mut h);
        if let Some(dir) = &shots {
            h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        }
        let shown = palette_labels(&h, search_rect(&h, "Search name, model"));
        assert_eq!(shown.contains("Raise/Lower"), offered, "{tileset} ({i}): {shown:?}");
        if offered {
            palette_row(&h, "Raise/Lower").click();
            settle(&mut h);
            let brush = h.state().palette.tile_brush.as_ref().map(|b| b.label.clone());
            assert_eq!(brush.as_deref(), Some("Raise/Lower"), "{tileset} ({i})");
        }
    }
}

/// The palette's Delete of the module's blueprints with objects placed
/// from them: a module of two areas, Field and Second, with the
/// waypoint blueprints `mg_del_gate` ("Del Gate": two in Field, one in
/// Second), `mg_del_post` ("Del Post": one in Second) and `mg_del_lone`
/// ("Del Lone", placed nowhere), the script `mg_del_note`, and the item
/// blueprint `mg_del_torch` ("Del Torch": one lying in Field, one in a
/// chest and one in a store in Second), beside Field's two of the
/// game's `nw_waypoint001`. With `read_only`, Second is another
/// builder's, kept read-only (claims). The waypoints' palette shown.
struct DeleteWorld {
    h: Harness<'static, Moonglow>,
    field: ResRef,
    second: ResRef,
}

fn delete_world(name: &str, read_only: bool) -> Option<DeleteWorld> {
    use mg_gff::{Struct, Value};
    use mg_module::instances::{Placement, Placing, instance};
    let prepare = |m: &mut Module, game: &mg_rules::GameData, field: ResRef| {
        use mg_module::new::{AreaSpec, add_area};
        let mut rng = fastrand::Rng::with_seed(13);
        let spec = AreaSpec {
            name: "Second".into(),
            tileset: ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        let second = add_area(m, game, &spec, &mut rng).unwrap();
        let mut named = |stock: &str, t: ResType, resref: &str, name: &str| {
            let data = game.resman.get(&ResKey::parse(stock, t).unwrap()).unwrap();
            let mut g = Gff::read(&data).unwrap();
            g.root.set("TemplateResRef", Value::resref(ResRef::from_str(resref).unwrap()));
            let text = LocString::from_text(Language::ENGLISH, Gender::Male, name);
            g.root.set("LocalizedName", Value::LocString(text));
            g.root.set("Tag", Value::String(name.to_uppercase().replace(' ', "_").into_bytes()));
            m.set_gff(ResKey::parse(resref, t).unwrap(), &g).unwrap();
            g.root
        };
        let gate = named("nw_waypoint001", ResType::UTW, "mg_del_gate", "Del Gate");
        let post = named("nw_waypoint001", ResType::UTW, "mg_del_post", "Del Post");
        named("nw_waypoint001", ResType::UTW, "mg_del_lone", "Del Lone");
        let torch = named("nw_it_torch001", ResType::UTI, "mg_del_torch", "Del Torch");
        m.set(
            ResKey::parse("mg_del_note", ResType::NSS).unwrap(),
            br#"void main() { string name = "mg_del_post"; }"#.to_vec(),
        );
        // (In the module's custom palettes, as Aurora's Save writes them.)
        use mg_module::palette::{BlueprintKind, rebuild_custom_palette};
        for kind in [BlueprintKind::Waypoint, BlueprintKind::Item] {
            let palette = rebuild_custom_palette(m, game, kind).unwrap();
            m.set_gff(kind.custom_key(), &palette).unwrap();
        }
        let item = |r: ResRef| (r.to_string() == "mg_del_torch").then(|| torch.clone());
        let p = Placing { game, item: &item };
        let at = |x: f32| Placement { position: [x, 10.0, 0.0], rotation: 0.0 };
        let place = |t: ResType, bp: &Struct, x: f32| instance(&p, t, bp, at(x), &[]).unwrap();
        let entry = || {
            let mut e = Struct::new(0);
            e.set("InventoryRes", Value::resref(ResRef::from_str("mg_del_torch").unwrap()));
            e.set("Repos_PosX", Value::Word(0));
            e.set("Repos_Posy", Value::Word(0));
            e
        };
        let chest = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
        let mut chest = Gff::read(&chest).unwrap().root;
        chest.set("ItemList", Value::List(vec![entry()]));
        let mut store = Struct::new(0);
        store.set("ResRef", Value::resref(ResRef::from_str("mg_del_store").unwrap()));
        let mut page = Struct::new(0);
        page.set("ItemList", Value::List(vec![entry()]));
        store.set("StoreList", Value::List(vec![page]));
        let add = |m: &mut Module, area: ResRef, lists: Vec<(&str, Vec<Struct>)>| {
            let key = ResKey::new(area, ResType::GIT);
            let mut git = m.gff(&key).unwrap().unwrap();
            for (list, mut items) in lists {
                let mut all = git.root.list(list).unwrap_or(&[]).to_vec();
                all.append(&mut items);
                git.root.set(list, Value::List(all));
            }
            m.set_gff(key, &git).unwrap();
        };
        let (utw, uti) = (ResType::UTW, ResType::UTI);
        add(
            m,
            field,
            vec![
                ("WaypointList", vec![place(utw, &gate, 5.0), place(utw, &gate, 8.0)]),
                ("List", vec![place(uti, &torch, 12.0)]),
            ],
        );
        add(
            m,
            second,
            vec![
                ("WaypointList", vec![place(utw, &gate, 5.0), place(utw, &post, 8.0)]),
                ("Placeable List", vec![place(ResType::UTP, &chest, 12.0)]),
                ("StoreList", vec![place(ResType::UTM, &store, 16.0)]),
            ],
        );
    };
    let (mut h, field) = area_ui_harness_with(name, "ttr01", None, 4, None, &prepare)?;
    let second = h.state().ws.as_ref()?.module.areas().ok()?.into_iter().find(|a| *a != field)?;
    if read_only {
        // The same module as a project folder whose claims table gives
        // Second to `cd`, the builder being `ab`.
        let mut m = h.state().ws.as_ref()?.module.clone();
        drop(h);
        let dir = mg_testkit::scratch_dir(&format!("ui-area-{name}-project"));
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        let rules = "[claims]\nfile = \"claims.2da\"\nothers = \"read-only\"\n";
        std::fs::write(dir.join("moonglow.toml"), rules).unwrap();
        let table = format!(
            "2DA V2.0\n\n    Area             Builder  Status   Date        Tag\n\
             0   {:<16} cd       claimed  2026-10-20  ****\n",
            second.to_string()
        );
        std::fs::write(dir.join("claims.2da"), table).unwrap();
        mg_module::project_file::ProjectFile::set_builder_code(&dir, Some("ab")).unwrap();
        let root = mg_testkit::nwn_root()?;
        let mut app = game_app(&root, None);
        app.settings.game_shaders = Some(false);
        app.open_module(&dir);
        app.actions.push(mg_ui::Action::OpenTab(Tab::Area(field)));
        h = harness(app, 1160.0, 800.0);
    }
    {
        let app = h.state_mut();
        show_palette(app);
        app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
        (app.palette.tiles, app.palette.custom) = (false, true);
        app.palette.filter = "Del ".into();
    }
    settle(&mut h);
    Some(DeleteWorld { h, field, second })
}

fn del_key(resref: &str, t: ResType) -> ResKey {
    ResKey::parse(resref, t).unwrap()
}

/// The two areas' GITs as the module has them now.
fn both_gits(h: &mut Harness<'_, Moonglow>, areas: [ResRef; 2]) -> Vec<mg_gff::Struct> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    areas.map(|a| ws.doc(&ResKey::new(a, ResType::GIT)).unwrap().root.clone()).to_vec()
}

/// The templates of an area's waypoints, in their order.
fn waypoints_of(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<String> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let list = git.root.list("WaypointList").unwrap_or(&[]);
    list.iter().map(|w| w.resref("TemplateResRef").unwrap().to_string()).collect()
}

/// The palette's Delete on the blueprint named `name` (its row's menu).
fn palette_delete(h: &mut Harness<'static, Moonglow>, name: &str, item: &str) {
    palette_row(h, name).click_secondary();
    h.run();
    h.get_by_label(item).click();
    settle(h);
}

/// A blueprint placed in two areas: Delete asks, counting them (three, in
/// two areas, listed as Update Instances lists them); Delete with 3
/// Instances takes the blueprint and every one of them, the open
/// area's view following, as one command whose Undo puts back each area's
/// objects as they were.
#[test]
fn deleting_a_blueprint_takes_its_instances_in_every_area() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-instances", false) else {
        return;
    };
    let gate = del_key("mg_del_gate", ResType::UTW);
    let before = both_gits(&mut h, [field, second]);
    let shown_before = h.state().area_views[&field].model.as_ref().map(|m| m.objects.len());
    // (A waypoint after the gates selected in the open view: its place in
    // the list is another's once they go.)
    let selected = (mg_area::ObjectKind::Waypoint, 3);
    h.state_mut().area_views.get_mut(&field).unwrap().selection = vec![selected];
    palette_delete(&mut h, "Del Gate", "Delete");
    h.get_by_label("Nothing else in the module names it.");
    assert!(h.query_by_label("Find References").is_none());
    let draft = h.state().palette_delete.clone().expect("the Delete Blueprint window");
    assert_eq!((draft.found.removed(), draft.found.areas()), (3, 2));
    assert!(h.query_by_label("mg_del_gate has 3 instances in 2 areas:").is_some());
    assert_eq!(
        h.get_all_by_label_contains("(mg_del_gate)").count(),
        3,
        "each listed: area › waypoint TAG (blueprint)"
    );
    let in_field = format!("{field} › waypoint DEL_GATE (mg_del_gate)");
    assert_eq!(h.get_all_by_label(&in_field).count(), 2, "{in_field}");
    assert!(h.query_by_label("Items held in inventories and stores are not removed.").is_none());
    h.get_by_label("Delete with 3 Instances").click();
    settle(&mut h);
    assert!(h.state().palette_delete.is_none(), "closed");
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(waypoints_of(&mut h, field), ["nw_waypoint001", "nw_waypoint001"]);
    assert_eq!(waypoints_of(&mut h, second), ["mg_del_post"], "another blueprint's stays");
    // The open area's view lets go of its selection, and shows two fewer.
    assert!(h.state().area_views[&field].selection.is_empty());
    let shown = h.state().area_views[&field].model.as_ref().map(|m| m.objects.len());
    assert_eq!(shown, shown_before.map(|n| n - 2));
    // One step back: the blueprint and every object as they were.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(both_gits(&mut h, [field, second]), before);
}

/// Delete, Keep Instances (the main action) deletes the blueprint alone,
/// its objects left where they are; Cancel (and Escape) changes nothing.
#[test]
fn deleting_a_blueprint_only_or_cancelling_leaves_its_instances() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-only", false) else {
        return;
    };
    let gate = del_key("mg_del_gate", ResType::UTW);
    let before = both_gits(&mut h, [field, second]);
    let revision = h.state().ws.as_ref().unwrap().revision();
    palette_delete(&mut h, "Del Gate", "Delete");
    // (It asks as the module tree's Delete does.)
    h.get_by_label("Delete mg_del_gate.utw?");
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().palette_delete.is_none());
    palette_delete(&mut h, "Del Gate", "Delete");
    assert!(h.state().palette_delete.is_some());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().palette_delete.is_none(), "Escape is Cancel");
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision, "nothing changed");
    assert!(h.state().ws.as_ref().unwrap().module.contains(&gate));
    palette_delete(&mut h, "Del Gate", "Delete");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(h.state().palette_delete.is_none());
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(both_gits(&mut h, [field, second]), before, "its objects stay");
}

#[test]
fn palette_delete_shows_the_script_and_find_references_leaves_everything_in_place() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-references", false) else {
        return;
    };
    let post = del_key("mg_del_post", ResType::UTW);
    let before = both_gits(&mut h, [field, second]);
    let revision = h.state().ws.as_ref().unwrap().revision();
    palette_delete(&mut h, "Del Post", "Delete");
    h.get_by_label("Spelled out in scripts (1), which may mean it:");
    h.get_by_label_contains("mg_del_note.nss line 1:");
    h.get_by_label("Find References").click();
    settle(&mut h);
    assert!(h.state().palette_delete.is_none());
    assert!(h.state().dock.find_tab(&Tab::References).is_some());
    assert_eq!(h.state().references.query, Some(mg_ui::references::Query::Resource(post)));
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision);
    assert_eq!(both_gits(&mut h, [field, second]), before);
}

#[test]
fn palette_delete_waits_for_new_references_before_either_choice() {
    let Some(DeleteWorld { mut h, .. }) = delete_world("del-reading", false) else { return };
    palette_delete(&mut h, "Del Gate", "Delete");
    h.get_by_label("Nothing else in the module names it.");
    // Change enough resources to need a background read while the question is open.
    let edits = (0..100)
        .map(|i| mg_edit::Edit::SetResource {
            key: del_key(&format!("caller{i}"), ResType::NSS),
            data: Some(br#"void main() { string s = "mg_del_gate"; }"#.to_vec()),
        })
        .collect();
    h.state_mut().background_jobs = true;
    h.state_mut().run(mg_ui::Action::Apply(mg_edit::Command::new("Add callers", edits)));
    let started = std::time::Instant::now();
    let mut reading = false;
    while h.query_by_label("Spelled out in scripts (100), which may mean it:").is_none() {
        assert!(started.elapsed().as_secs() < 30, "references ready in time");
        h.run_steps(1);
        if h.query_by_label("Reading the module's references…").is_some() {
            reading = true;
            for name in ["Delete, Keep Instances", "Delete with 3 Instances"] {
                assert!(h.get_by_label(name).accesskit_node().is_disabled());
            }
            assert!(!h.get_by_label("Cancel").accesskit_node().is_disabled());
            assert!(h.query_by_label("Nothing else in the module names it.").is_none());
        }
    }
    assert!(reading);
    for name in ["Delete, Keep Instances", "Delete with 3 Instances"] {
        assert!(!h.get_by_label(name).accesskit_node().is_disabled());
    }
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().palette_delete.is_none());
    assert!(h.state().ws.as_ref().unwrap().module.contains(&del_key("mg_del_gate", ResType::UTW)));
}

/// Two blueprints chosen (Ctrl+click) and deleted together: one window,
/// their instances counted together, one command.
#[test]
fn deleting_several_blueprints_asks_once_for_them_all() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-several", false) else {
        return;
    };
    let before = both_gits(&mut h, [field, second]);
    palette_row(&h, "Del Gate").click();
    h.run();
    palette_row(&h, "Del Post").click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    use egui::accesskit::Toggled;
    for name in ["Del Gate", "Del Post"] {
        let marked = palette_row(&h, name).accesskit_node().toggled();
        assert_eq!(marked, Some(Toggled::True), "{name} chosen");
    }
    palette_delete(&mut h, "Del Post", "Delete 2");
    let draft = h.state().palette_delete.clone().expect("one window");
    assert_eq!(draft.blueprints.len(), 2);
    h.get_by_label("Delete these 2 blueprints?");
    assert!(h.query_by_label("These 2 blueprints have 4 instances in 2 areas:").is_some());
    h.get_by_label("Spelled out in scripts (1), which may mean them:");
    h.get_by_label_contains("mg_del_note.nss line 1:");
    assert!(h.query_by_label("Find References").is_none());
    h.get_by_label("Delete with 4 Instances").click();
    settle(&mut h);
    let ws = &h.state().ws.as_ref().unwrap().module;
    assert!(!ws.contains(&del_key("mg_del_gate", ResType::UTW)));
    assert!(!ws.contains(&del_key("mg_del_post", ResType::UTW)));
    assert!(waypoints_of(&mut h, second).is_empty());
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(both_gits(&mut h, [field, second]), before, "one step");
}

/// An item blueprint: the window says items held stay, and they do (in
/// a chest, in a store); the one lying in the area goes.
#[test]
fn deleting_an_item_blueprint_leaves_the_items_held() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-item", false) else {
        return;
    };
    let torch = del_key("mg_del_torch", ResType::UTI);
    let held = |h: &mut Harness<'_, Moonglow>, area: ResRef| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let of = |r: ResRef| r.to_string() == "mg_del_torch";
        let held = mg_module::instances::held_items(&git.root, &of).len();
        (held, git.root.list("List").map_or(0, <[_]>::len))
    };
    assert_eq!(held(&mut h, second), (2, 0), "in the chest and the store");
    assert_eq!(held(&mut h, field), (0, 1), "lying in Field");
    h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Item;
    settle(&mut h);
    palette_delete(&mut h, "Del Torch", "Delete");
    assert!(h.query_by_label("mg_del_torch has 1 instance in 1 area:").is_some());
    assert!(h.query_by_label("Items held in inventories and stores are not removed.").is_some());
    h.get_by_label("2 places will still refer to it:");
    h.get_by_label("Delete with 1 Instance").click();
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&torch));
    assert_eq!(held(&mut h, field), (0, 0), "the one lying went");
    assert_eq!(held(&mut h, second), (2, 0), "those held stay");
}

/// A blueprint nothing is placed from is deleted at once, as before: no
/// window, one step.
#[test]
fn deleting_a_blueprint_placed_nowhere_asks_nothing() {
    let Some(DeleteWorld { mut h, .. }) = delete_world("del-nowhere", false) else { return };
    let lone = del_key("mg_del_lone", ResType::UTW);
    palette_delete(&mut h, "Del Lone", "Delete");
    assert!(h.state().palette_delete.is_none(), "no window");
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&lone));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&lone));
}

/// An area read-only here (another builder's): its objects stay, said in
/// the window and counted apart; those of the other area go with the
/// blueprint, the command not refused for it.
#[test]
fn deleting_a_blueprint_leaves_a_read_only_area_s_instances() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-read-only", true) else {
        return;
    };
    let gate = del_key("mg_del_gate", ResType::UTW);
    let second_before = both_gits(&mut h, [second, second]).remove(0);
    // A project reload changes access without editing the module. Both
    // dialogs must count again and update the references that will remain.
    let said = format!("Not removed: 1 instance in {second}, which is read-only here");
    for tree in [true, false] {
        if tree {
            tree_delete(&mut h, &[gate]);
        } else {
            palette_delete(&mut h, "Del Gate", "Delete");
        }
        // A click queued for two must not remove three after the reload.
        h.get_by_label("Delete with 2 Instances").click();
        for (code, n) in [("cd", 3), ("ab", 2)] {
            let m = &mut h.state_mut().ws.as_mut().unwrap().module;
            let mut project = m.project_file.clone();
            project.user.builder_code = Some(code.to_owned());
            m.reread_project_file_as(project);
            settle(&mut h);
            h.get_by_label(&format!("Delete with {n} Instances"));
            assert_eq!(h.query_by_label_contains(&said).is_some(), n == 2);
            assert_eq!(h.query_by_label("1 place will still refer to it:").is_some(), n == 2);
        }
        if tree {
            h.get_by_label("Cancel").click();
            settle(&mut h);
        }
    }

    h.get_by_label("Delete with 2 Instances").click();
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(waypoints_of(&mut h, field), ["nw_waypoint001", "nw_waypoint001"]);
    assert_eq!(both_gits(&mut h, [second, second]).remove(0), second_before, "left as it was");
}

/// The module tree's Delete… of `keys` (one, or those chosen), its window
/// open with what names them read.
fn tree_delete(h: &mut Harness<'static, Moonglow>, keys: &[ResKey]) {
    let action = match keys {
        [key] => mg_ui::Action::DeleteDialog(*key),
        many => mg_ui::Action::DeleteChosenDialog(many.to_vec()),
    };
    h.state_mut().actions.push(action);
    settle(h);
    assert!(h.state().confirm_delete.is_some(), "Delete from Module");
}

/// A store and an item sold there are both selected for deletion. The
/// list of placed instances covers the store, but its stock is a separate
/// reference to the item, even if the builder keeps the placed store.
#[test]
fn delete_reports_the_item_in_a_store_even_when_the_store_is_listed() {
    let Some(DeleteWorld { mut h, .. }) = delete_world("del-store-and-stock", false) else {
        return;
    };
    let torch = del_key("mg_del_torch", ResType::UTI);
    let store = del_key("mg_del_store", ResType::UTM);
    let mut g = Gff::new(*b"UTM ");
    g.root.set("ResRef", mg_gff::Value::resref(store.resref));
    let edit = mg_edit::Edit::SetResource { key: store, data: Some(g.to_bytes().unwrap()) };
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.apply(mg_edit::Command::new("Add Store Blueprint", vec![edit])).unwrap();
    tree_delete(&mut h, &[store, torch]);
    h.get_by_label("Delete with 2 Instances");
    // The chest and the store both hold a torch.
    h.get_by_label("2 places will still refer to them:");
}

/// The module tree's Delete of a blueprint placed in two areas offers
/// what the palette's does: Delete with 3 Instances takes the blueprint
/// and every one of them as one command, which one Undo puts back.
#[test]
fn the_tree_s_delete_takes_a_blueprint_s_instances_in_every_area() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-tree", false) else {
        return;
    };
    let gate = del_key("mg_del_gate", ResType::UTW);
    let before = both_gits(&mut h, [field, second]);
    tree_delete(&mut h, &[gate]);
    assert!(h.query_by_label("mg_del_gate has 3 instances in 2 areas:").is_some());
    assert!(h.query_by_label("Delete").is_none(), "the choice instead");
    // (The objects listed are not said again as places that name it.)
    assert!(h.query_by_label("Nothing else in the module names it.").is_some());
    h.get_by_label("Delete with 3 Instances").click();
    settle(&mut h);
    assert!(h.state().confirm_delete.is_none(), "closed");
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(waypoints_of(&mut h, field), ["nw_waypoint001", "nw_waypoint001"]);
    assert_eq!(waypoints_of(&mut h, second), ["mg_del_post"]);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(both_gits(&mut h, [field, second]), before, "one step");
}

/// The tree's Delete, Keep Instances deletes the blueprint alone; Cancel
/// changes nothing.
#[test]
fn the_tree_s_delete_blueprint_only_or_cancel_leaves_the_instances() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-tree-only", false) else {
        return;
    };
    let gate = del_key("mg_del_gate", ResType::UTW);
    let before = both_gits(&mut h, [field, second]);
    let revision = h.state().ws.as_ref().unwrap().revision();
    tree_delete(&mut h, &[gate]);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().confirm_delete.is_none());
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision, "nothing changed");
    tree_delete(&mut h, &[gate]);
    h.get_by_label("Delete, Keep Instances").click();
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&gate));
    assert_eq!(both_gits(&mut h, [field, second]), before, "its objects stay");
}

/// Resources chosen together in the tree, a blueprint with instances and
/// a script among them: one window, one command, one Undo.
#[test]
fn the_tree_s_delete_of_several_with_a_blueprint_asks_once() {
    let Some(DeleteWorld { mut h, field, second }) = delete_world("del-tree-mixed", false) else {
        return;
    };
    let (gate, note) = (del_key("mg_del_gate", ResType::UTW), del_key("mg_del_note", ResType::NSS));
    let before = both_gits(&mut h, [field, second]);
    tree_delete(&mut h, &[gate, note]);
    h.get_by_label("Delete these 2 resources (mg_del_note.nss with its compiled script)?");
    assert!(h.query_by_label("mg_del_gate has 3 instances in 2 areas:").is_some());
    h.get_by_label("Edit › Undo brings back what is deleted.");
    h.get_by_label("Delete with 3 Instances").click();
    settle(&mut h);
    let gone =
        |h: &Harness<'_, Moonglow>, k: &ResKey| !h.state().ws.as_ref().unwrap().module.contains(k);
    assert!(gone(&h, &gate) && gone(&h, &note));
    assert!(waypoints_of(&mut h, second) == ["mg_del_post"]);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(!gone(&h, &gate) && !gone(&h, &note), "both back");
    assert_eq!(both_gits(&mut h, [field, second]), before, "one step");
}

/// A blueprint placed nowhere: the tree's Delete window as before, its
/// one Delete.
#[test]
fn the_tree_s_delete_of_a_blueprint_placed_nowhere_is_as_before() {
    let Some(DeleteWorld { mut h, .. }) = delete_world("del-tree-nowhere", false) else { return };
    let lone = del_key("mg_del_lone", ResType::UTW);
    tree_delete(&mut h, &[lone]);
    assert!(h.query_by_label("Delete mg_del_lone.utw?").is_some());
    assert!(h.query_by_label_contains("Delete with").is_none());
    assert!(h.query_by_label("Delete, Keep Instances").is_none());
    assert!(h.query_by_label("Don't ask when nothing else names them").is_some());
    h.get_by_label("Delete").click();
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&lone));
}

/// Delete Category, on a category's menu in the Custom palette: only for
/// one the builder made. An empty one goes at once; one the module's
/// blueprints are in asks first, how many and where they go (the first
/// category left in its group), and Cancel changes nothing. One step to
/// undo: the skeleton and every blueprint as they were, byte for byte,
/// and a save after Undo writes the custom palette as it was.
#[test]
fn delete_category_takes_the_builder_s_own() {
    use mg_module::palette::{self, BlueprintKind, Palette};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-palette-delete-category");
    let path = sample_module(&dir);
    std::fs::write(dir.join("palette_kinds.toml"), "").unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let kind = BlueprintKind::Waypoint;
    let skeleton_key = kind.skeleton_key();
    let custom_key = kind.custom_key();
    let game = app.game.as_deref().unwrap();
    let cp = game.codepage();
    // The game's categories, with a group of the builder's: Ruins (empty),
    // Shrines (two waypoints) and Camps.
    let mut skeleton = palette::skeleton(&app.ws.as_ref().unwrap().module, game, kind).unwrap();
    let game_ids = Palette::read(&skeleton).ids();
    let group = palette::add_group(&mut skeleton, &[], "Mine", cp).unwrap();
    let (_, ruins) = palette::add_category(&mut skeleton, &group, "Ruins", cp).unwrap();
    let (_, shrines) = palette::add_category(&mut skeleton, &group, "Shrines", cp).unwrap();
    let (_, camps) = palette::add_category(&mut skeleton, &group, "Camps", cp).unwrap();
    let mut edits = vec![mg_edit::Edit::SetResource {
        key: skeleton_key,
        data: Some(skeleton.to_bytes().unwrap()),
    }];
    let waypoint = game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap().into_owned();
    let mut blueprints = Vec::new();
    for (resref, name) in [("mg_altar", "Altar"), ("mg_idol", "Idol")] {
        let mut g = Gff::read(&waypoint).unwrap();
        let key = ResKey::parse(resref, ResType::UTW).unwrap();
        g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
        let ls = LocString::from_text(Language::ENGLISH, Gender::Male, name);
        g.root.set("LocalizedName", mg_gff::Value::LocString(ls));
        g.root.set("PaletteID", mg_gff::Value::Byte(shrines));
        edits.push(mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) });
        blueprints.push(key);
    }
    app.ws.as_mut().unwrap().apply(mg_edit::Command::new("setup", edits)).unwrap();
    show_palette(&mut app);
    app.palette.kind = kind;
    app.palette.tiles = false;
    app.palette.custom = true;
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    // Saved: the custom palette written with the builder's categories.
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let bytes = |h: &Harness<'_, Moonglow>, key: &ResKey| {
        h.state().ws.as_ref().unwrap().module.get(key).map(<[u8]>::to_vec)
    };
    let on_disk = |key: &ResKey| Module::open(&path).unwrap().get(key).map(<[u8]>::to_vec);
    let saved_palette = on_disk(&custom_key).expect("the custom palette saved");
    let before: Vec<_> = [skeleton_key].iter().chain(&blueprints).map(|k| bytes(&h, k)).collect();
    let now = |h: &Harness<'_, Moonglow>| {
        [skeleton_key].iter().chain(&blueprints).map(|k| bytes(h, k)).collect::<Vec<_>>()
    };
    let ids = |h: &Harness<'_, Moonglow>| {
        let ws = h.state().ws.as_ref().unwrap();
        Palette::read(&ws.module.gff(&skeleton_key).unwrap().unwrap()).ids()
    };

    let search = search_rect(&h, "Search name, tag, resref");
    let below = |n: &egui_kittest::Node<'_>| (n.rect().top() - search.bottom()).abs();
    let expand = |h: &mut Harness<'_, Moonglow>| {
        let all = h
            .get_all_by_label("Expand All")
            .filter(|n| n.accesskit_node().bounding_box().is_some())
            .min_by(|a, b| below(a).total_cmp(&below(b)));
        all.expect("Expand All").click();
        settle(h);
    };
    expand(&mut h);
    const DELETE: &str = "Delete Category";
    let menu = |h: &mut Harness<'_, Moonglow>, row: &str| {
        let Some((label, _)) = headers(h, row).into_iter().next() else {
            let all: Vec<_> = h
                .query_all_by_label_contains(" (")
                .filter_map(|n| n.accesskit_node().label())
                .collect();
            panic!("no row {row}: {all:?}");
        };
        palette_row(h, &label).click_secondary();
        h.run();
    };
    let dismiss = |h: &mut Harness<'_, Moonglow>| {
        h.key_press(egui::Key::Escape);
        settle(h);
    };

    // The game's: not offered.
    let game_row = {
        let ws = h.state().ws.as_ref().unwrap();
        let game = h.state().game.as_deref().unwrap();
        let first = Palette::read(&palette::skeleton(&ws.module, game, kind).unwrap());
        let mut names = Vec::new();
        fn walk(
            n: &[mg_module::palette::PaletteNode],
            out: &mut Vec<(u8, mg_module::palette::PaletteName)>,
        ) {
            for n in n {
                if let Some(id) = n.id {
                    out.push((id, n.name.clone()));
                }
                walk(&n.children, out);
            }
        }
        walk(&first.nodes, &mut names);
        let (_, name) = names.into_iter().find(|(id, _)| game_ids.contains(id)).unwrap();
        name.text(game)
    };
    menu(&mut h, &game_row);
    assert!(h.query_by_label("Add Category…").is_some(), "the menu is up");
    assert!(h.query_by_label(DELETE).is_none(), "not for the game's category {game_row}");
    dismiss(&mut h);

    // An empty one of the builder's: gone at once, one step to undo.
    menu(&mut h, "Ruins");
    h.get_by_label(DELETE).click();
    settle(&mut h);
    assert!(h.state().palette_category_delete.is_none(), "nothing to ask");
    assert!(!ids(&h).contains(&ruins));
    assert!(headers(&h, "Ruins").is_empty(), "the row is gone");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Delete category Mine › Ruins"));
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    settle(&mut h);
    assert_eq!(now(&h), before, "undone as it was");

    // One with blueprints: asked first; Cancel changes nothing.
    let undo_label =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    let last = undo_label(&h);
    menu(&mut h, "Shrines");
    h.get_by_label(DELETE).click();
    settle(&mut h);
    let q = h.state().palette_category_delete.clone().expect("asked");
    assert_eq!((q.id, q.blueprints, q.to), (shrines, 2, Some(ruins)), "to its group's first");
    assert!(q.choices.iter().all(|c| c.0 != shrines));
    h.get_by_label("Delete the category Mine › Shrines?");
    h.get_by_label("2 of the module's blueprints are in it. They move to:");
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().palette_category_delete.is_none());
    assert_eq!(now(&h), before, "Cancel changes nothing");
    assert_eq!(undo_label(&h), last, "no step");

    // Delete: they move to Ruins, as one step.
    menu(&mut h, "Shrines");
    h.get_by_label(DELETE).click();
    settle(&mut h);
    h.get_by_label("Delete").click();
    settle(&mut h);
    assert!(h.state().palette_category_delete.is_none());
    assert!(!ids(&h).contains(&shrines) && ids(&h).contains(&camps));
    for key in &blueprints {
        let ws = h.state().ws.as_ref().unwrap();
        let g = ws.module.gff(key).unwrap().unwrap();
        assert_eq!(g.root.integer("PaletteID"), Some(i64::from(ruins)), "{key} moved");
    }
    assert!(headers(&h, "Ruins (2)").len() == 1, "Ruins holds them");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Delete category Mine › Shrines"));
    // Undo: the skeleton and the blueprints as they were, byte for byte;
    // a save leaves the custom palette as it was. Redo deletes again.
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    settle(&mut h);
    assert_eq!(now(&h), before);
    assert!(headers(&h, "Shrines (2)").len() == 1);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert_eq!(on_disk(&custom_key), Some(saved_palette));
    h.state_mut().ws.as_mut().unwrap().redo().unwrap();
    settle(&mut h);
    assert!(!ids(&h).contains(&shrines));
    assert!(headers(&h, "Ruins (2)").len() == 1);
    // Saved: the custom palette has no Shrines, and its entries in Ruins.
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    fn find(n: &[mg_module::palette::PaletteNode], out: &mut Vec<(u8, Vec<String>)>) {
        for n in n {
            if let Some(id) = n.id {
                out.push((id, n.blueprints.iter().map(|b| b.resref.to_string()).collect()));
            }
            find(&n.children, out);
        }
    }
    let written = || {
        let g = Module::open(&path).unwrap().gff(&custom_key).unwrap().unwrap();
        let mut found = Vec::new();
        find(&Palette::read(&g).nodes, &mut found);
        found
    };
    let in_category = |found: &[(u8, Vec<String>)], id: u8| {
        found.iter().find(|(c, _)| *c == id).map(|(_, b)| b.clone())
    };
    let both = Some(vec!["mg_altar".to_string(), "mg_idol".to_string()]);
    let found = written();
    assert_eq!(in_category(&found, shrines), None, "no Shrines in the palette");
    assert_eq!(in_category(&found, ruins), both);
    // Undone after the save, and saved: the entries back in Shrines.
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    settle(&mut h);
    assert_eq!(now(&h), before);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let found = written();
    assert_eq!(in_category(&found, shrines), both);
    assert_eq!(in_category(&found, ruins), Some(Vec::new()));
}

/// With a tile chosen in the tiles palette (its Gallery's picture or its
/// list's row clicked), W, A, S, and D still move the area's camera: the
/// picture grid's focus keeps the arrows, not the letters (br88).
#[test]
fn wasd_moves_the_camera_with_a_tile_chosen_in_the_tiles_palette() {
    use egui::accesskit::Role;
    let Some((mut h, area)) = area_harness("tiles-gallery-wasd") else { return };
    h.set_size(egui::vec2(1600.0, 1400.0));
    h.state_mut().palette.tiles = true;
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    settle(&mut h);
    h.state_mut().palette.filter = "wall".into();
    settle(&mut h);
    let target = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().target;
    let hold = |h: &mut Harness<'_, Moonglow>, key: egui::Key| {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        h.event(event(true));
        h.run_steps(4);
        h.event(event(false));
        h.run_steps(1);
    };
    // The pointer in the area's view: its camera takes the keys.
    let centre = screen(&h, area, glam::Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(centre);
    h.run_steps(2);
    // A picture of the Gallery clicked: the tile chosen, its grid focused.
    let count = h
        .query_all_by(|n| n.role() == Role::List && n.label().as_deref() == Some("Tiles"))
        .next()
        .and_then(|g| g.accesskit_node().data().size_of_set())
        .expect("a grid of tiles");
    h.get_by(|n| {
        n.role() != Role::List
            && n.data().size_of_set() == Some(count)
            && n.data().position_in_set() == Some(1)
    })
    .click();
    settle(&mut h);
    assert!(h.state().palette.tile_brush.is_some(), "a tile chosen");
    let palette_at = h.ctx.pointer_hover_pos().unwrap();
    for at in [palette_at, centre] {
        h.hover_at(at);
        h.run_steps(2);
        for key in [egui::Key::W, egui::Key::A, egui::Key::S, egui::Key::D] {
            let start = target(&h);
            hold(&mut h, key);
            let moved = target(&h) - start;
            assert!(moved.length() > 0.1, "{key:?} moves the camera (pointer at {at:?})");
        }
    }
    assert!(h.state().palette.tile_brush.is_some(), "the tile still chosen");
    // The arrows stay the grid's while it has the focus.
    let start = target(&h);
    hold(&mut h, egui::Key::ArrowUp);
    assert_eq!(target(&h), start, "the arrows are the grid's");
    // The list: a tile's row clicked, the same.
    h.state_mut().settings.palette_gallery = false;
    settle(&mut h);
    h.query_all_by(|n| {
        n.role() != Role::List && n.label().is_some_and(|l| l.to_lowercase().contains("wall"))
    })
    .find(|n| n.rect().left() > centre.x)
    .expect("a row of the list")
    .click();
    settle(&mut h);
    h.hover_at(centre);
    h.run_steps(2);
    let start = target(&h);
    hold(&mut h, egui::Key::W);
    assert!((target(&h) - start).length() > 0.1, "W moves the camera after the list's click");
}
