//! The blueprint editors' pages (creatures, items, placeables, doors,
//! stores, sounds, triggers, encounters, waypoints) and the wizards that
//! make blueprints.

use crate::common::*;

/// A blueprint's Category list is in the palette's order, or in
/// alphabetical order when Options › General asks (a builder's report:
/// "the dropdown list is not ordered").
#[test]
fn a_blueprint_s_categories_are_listed_alphabetically_if_asked() {
    use mg_module::palette::{BlueprintKind, Palette};
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_category", ResType::UTP) else {
        return;
    };
    h.run();
    let names: Vec<String> = {
        let game = h.state().game.clone().unwrap();
        let skeleton = game.resman.get(&BlueprintKind::Placeable.skeleton_key()).unwrap();
        Palette::read(&Gff::read(&skeleton).unwrap()).categories(&game).into_iter()
    }
    .map(|(_, name)| name)
    .collect();
    let mut sorted = names.clone();
    sorted.sort_by_key(|n| n.to_lowercase());
    assert_ne!(names[0], sorted[0], "the game's palette isn't in alphabetical order");
    let id = field(&mut h, &key).integer("PaletteID").unwrap();
    let game = h.state().game.clone().unwrap();
    let skeleton = game.resman.get(&BlueprintKind::Placeable.skeleton_key()).unwrap();
    let all = Palette::read(&Gff::read(&skeleton).unwrap()).categories(&game);
    let current = all.iter().find(|(c, _)| i64::from(*c) == id).unwrap().1.clone();
    // The first row of the list, opened: the one highest up of those named.
    let first_row = |h: &mut Harness<'_, Moonglow>| {
        h.get_all_by_value(&current).last().expect("the Category list").click();
        h.run();
        let top = |name: &String| {
            h.query_all_by_label(name).map(|n| n.rect().top()).fold(f32::NAN, f32::max)
        };
        let first =
            names.iter().filter(|n| !top(n).is_nan()).min_by(|a, b| top(a).total_cmp(&top(b)));
        let first = first.unwrap().clone();
        h.key_press(egui::Key::Escape);
        h.run();
        first
    };
    assert_eq!(first_row(&mut h), names[0], "the palette's order");
    h.state_mut().settings.categories_by_name = true;
    h.run();
    assert_eq!(first_row(&mut h), sorted[0], "alphabetical");
}

/// Export Files, on a placeable's picture: the files the game draws it
/// with, written into a folder (a chest of the game's own: all of them).
#[test]
fn a_placeable_s_model_files_are_exported() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_files", ResType::UTP) else {
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-export-model-files");
    h.state_mut().dialogs =
        Box::new(NoDialogs { folders: vec![dir.clone()], ..Default::default() });
    h.run();
    // (The button of the model's picture: there is none without a GPU.)
    let source = mg_ui::model_view::Source::Resource(key);
    mg_ui::model_view::export_files(h.state_mut(), &source);
    let mut names: Vec<String> = (std::fs::read_dir(&dir).unwrap().flatten())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    let has = |ext: &str| names.iter().any(|n| n.ends_with(ext));
    assert!(has(".mdl") && has(".pwk"), "{names:?}");
    assert!(has(".dds") || has(".tga"), "{names:?}");
    // The blueprint itself, and its row of placeables.2da, numbered as it
    // is there, naming the model written beside it.
    assert!(names.contains(&format!("{key}")), "{names:?}");
    let row = names.iter().find(|n| n.starts_with("placeables.2da-row-")).expect("its row");
    let text = std::fs::read_to_string(dir.join(row)).unwrap();
    let model = names.iter().find(|n| n.ends_with(".mdl")).unwrap().trim_end_matches(".mdl");
    let number = row.trim_start_matches("placeables.2da-row-").trim_end_matches(".txt");
    let line = text.lines().last().unwrap().to_ascii_lowercase();
    assert!(line.starts_with(&format!("{number} ")) && line.contains(model), "{text}");
    let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    let said = log.iter().find(|m| m.starts_with("Exported ")).expect("said in the log");
    assert!(said.contains(&format!("{} files", names.len())) && said.contains(".mdl ("), "{said}");
    // (Every file is the game's own here: none left out.)
    assert!(!said.contains("left out"), "{said}");

    // Again into the same folder: it asks first. One file changed and one
    // gone: Skip Those writes the one gone and keeps the other.
    let model = names.iter().find(|n| n.ends_with(".mdl")).unwrap();
    let walk = names.iter().find(|n| n.ends_with(".pwk")).unwrap();
    std::fs::write(dir.join(model), b"mine").unwrap();
    std::fs::remove_file(dir.join(walk)).unwrap();
    h.state_mut().dialogs =
        Box::new(NoDialogs { folders: vec![dir.clone()], ..Default::default() });
    mg_ui::model_view::export_files(h.state_mut(), &source);
    h.run();
    assert_eq!(h.state().model_export.as_ref().unwrap().existing.len(), names.len() - 1);
    assert_eq!(std::fs::read(dir.join(model)).unwrap(), b"mine", "nothing written yet");
    h.get_by_label("Skip Those").click();
    h.run();
    assert!(h.state().model_export.is_none());
    assert_eq!(std::fs::read(dir.join(model)).unwrap(), b"mine");
    assert!(dir.join(walk).is_file());
    std::fs::remove_file(dir.join(walk)).unwrap();
    h.state_mut().dialogs =
        Box::new(NoDialogs { folders: vec![dir.clone()], ..Default::default() });
    mg_ui::model_view::export_files(h.state_mut(), &source);
    settle(&mut h);
    std::fs::write(dir.join(walk), b"late").unwrap();
    h.get_by_label("Skip Those").click();
    settle(&mut h);
    assert_eq!(std::fs::read(dir.join(walk)).unwrap(), b"late");
    // Replace writes them all; Cancel none.
    for (button, replaced) in [("Cancel", false), ("Replace", true)] {
        let again = NoDialogs { folders: vec![dir.clone()], ..Default::default() };
        h.state_mut().dialogs = Box::new(again);
        mg_ui::model_view::export_files(h.state_mut(), &source);
        h.run();
        h.get_all_by_label_contains(button).last().unwrap().click();
        h.run();
        assert!(h.state().model_export.is_none());
        assert_eq!(std::fs::read(dir.join(model)).unwrap() != b"mine", replaced, "{button}");
    }
}

/// Export Model Files… of an area (the module tree's menu): its own .are
/// and .git, then what the game draws it with, its tileset and its tiles'
/// models and walkmeshes, and the models of what is placed in it; the log
/// lists them.
#[test]
fn an_area_s_model_files_are_exported() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-export-area-files");
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let out = dir.join("files");
    std::fs::create_dir_all(&out).unwrap();
    let dialogs = NoDialogs { folders: vec![out.clone()], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.settings.no_last_area = true;
    app.open_module(&chess);
    let mut h = window_harness(app);
    h.run();
    let area = ResRef::from_str("chess").unwrap();
    h.state_mut().actions.push(mg_ui::Action::ExportAreaFiles(area));
    h.run();
    let names: Vec<String> = (std::fs::read_dir(&out).unwrap().flatten())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    let has = |ext: &str| names.iter().any(|n| n.ends_with(ext));
    assert!(names.contains(&"chess.are".into()) && names.contains(&"chess.git".into()));
    assert!(has(".set") && has(".wok") && has(".mdl"), "{names:?}");
    let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    let said = log.iter().find(|m| m.starts_with("Exported ")).expect("said in the log");
    assert!(said.contains("area chess") && said.contains("chess.are (the module)"), "{said}");
}

#[test]
fn waypoint_editor_edits_and_renames() {
    let Some((mut h, key)) = blueprint_harness("nw_waypoint001", "waypoint_copy", ResType::UTW)
    else {
        return;
    };
    h.run();
    // Tag (commits when focus leaves).
    let tag = String::from_utf8_lossy(field(&mut h, &key).string("Tag").unwrap()).into_owned();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value(&tag).find(is_input).expect("the tag field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value(&tag).find(is_input).unwrap().type_text("WP_RENAMED");
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    assert_eq!(field(&mut h, &key).string("Tag").unwrap(), b"WP_RENAMED");
    page(&mut h, "Advanced");
    h.run();
    // A map note.
    h.get_by_label("Waypoint contains a map note").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("HasMapNote"), Some(1));
    // Rename: the tab follows.
    h.state_mut().actions.push(mg_ui::Action::RenameBlueprint {
        from: key,
        to: ResRef::from_str("my_waypoint").unwrap(),
    });
    h.run();
    let new = ResKey::parse("my_waypoint", ResType::UTW).unwrap();
    let ws = h.state().ws.as_ref().unwrap();
    assert!(ws.module.contains(&new) && !ws.module.contains(&key));
    assert!(h.state().dock.find_tab(&Tab::Blueprint(new)).is_some());
    assert_eq!(field(&mut h, &new).resref("TemplateResRef").unwrap().to_string(), "my_waypoint");
}

#[test]
fn sound_editor_lists_positions_and_times() {
    let Some((mut h, key)) = blueprint_harness("animalcriesday", "sound_copy", ResType::UTS) else {
        return;
    };
    h.run();
    let before = field(&mut h, &key).list("Sounds").map_or(0, <[_]>::len);
    // Add a sound through the picker.
    h.get_by_label("Add Sounds…").click();
    h.run();
    // One the blueprint does not list yet (its own list shows the others).
    h.state_mut().picker.as_mut().unwrap().filter = "as_cv_".into();
    h.run();
    h.get_all_by_label_contains("as_cv_").next().unwrap().click();
    h.run();
    let sounds = field(&mut h, &key).list("Sounds").unwrap().len();
    assert_eq!(sounds, before + 1);
    // Positioning: a random position sets both fields.
    page(&mut h, "Positioning");
    h.run();
    h.get_by_label("Plays from a random position each time it is played").click();
    h.run();
    let s = field(&mut h, &key);
    assert_eq!((s.integer("Positional"), s.integer("RandomPosition")), (Some(1), Some(1)));
    // Specific hours.
    page(&mut h, "Advanced");
    h.run();
    h.get_by_label("Specific hours").click();
    h.run();
    h.get_by_label("3 PM").click();
    h.run();
    let s = field(&mut h, &key);
    assert_eq!(s.integer("Times"), Some(0));
    assert_ne!(s.integer("Hours").unwrap() & (1 << 15), 0);
}

/// A creature made with a single model keeps no body parts: given a
/// part-based appearance it gets them in the same step (the game draws no
/// body without them, and no head), and one that has parts keeps its own.
#[test]
fn a_part_based_appearance_brings_a_body() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_body", ResType::UTC) else {
        return;
    };
    h.run();
    assert_eq!(field(&mut h, &key).integer("BodyPart_Torso"), None, "the bandit keeps none");
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    // The Appearance dropdown: the one beside Gallery….
    let line = h.get_by_label("Gallery…").rect().center().y;
    let at = h
        .query_all(combo)
        .map(|n| n.rect().center())
        .find(|c| (c.y - line).abs() < 6.0)
        .expect("the Appearance dropdown");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run();
    type_into_hint(&mut h, "Filter", "Human");
    // (Typed in, the list is at its top again: the row is in sight.)
    let row = h.get_by_label("Human").rect().center();
    assert!((row.y - line).abs() < 120.0, "the row is at {row:?}");
    h.hover_at(row);
    press(&h, row, true, egui::Modifiers::NONE);
    press(&h, row, false, egui::Modifiers::NONE);
    h.run();
    let c = field(&mut h, &key);
    assert_eq!(c.integer("Appearance_Type"), Some(6));
    assert_eq!(c.integer("BodyPart_Torso"), Some(1));
    assert_eq!(c.integer("ArmorPart_RFoot"), Some(1));
    assert_eq!(c.integer("Appearance_Head"), Some(1));
    assert_eq!(c.integer("BodyPart_Belt"), Some(0), "a bare body has no belt");
    // One step: Undo takes the parts away with the appearance.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    let c = field(&mut h, &key);
    assert_ne!(c.integer("Appearance_Type"), Some(6));
    assert_eq!(c.integer("BodyPart_Torso"), None);
}

/// The pointer resting on a creature's Appearance list shows the creature
/// as it is in the appearance chosen, drawn (its fields kept to be
/// pictured once the row asks, not written out each frame).
#[test]
fn a_creature_s_appearance_list_shows_it_in_the_appearance() {
    let Some((mut h, _)) = area_harness("ui-bp-creature-appearance") else { return };
    h.set_size(egui::vec2(1600.0, 1000.0));
    let key = ResKey::parse("bandit_look", ResType::UTC).unwrap();
    let game = h.state().game.clone().unwrap();
    let data = game.resman.get_named("nw_bandit001", ResType::UTC).unwrap().into_owned();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "copy",
        vec![mg_edit::Edit::SetResource { key, data: Some(data) }],
    )));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    settle(&mut h);
    assert_eq!(h.state().thumbnails.creature_pictures(), (0, 0), "none before");
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let line = h.get_by_label("Gallery…").rect().center().y;
    let at = (h.query_all(combo).map(|n| n.rect().center()))
        .find(|c| (c.y - line).abs() < 6.0)
        .expect("the Appearance dropdown");
    h.hover_at(at);
    let started = std::time::Instant::now();
    while h.state().thumbnails.creature_pictures().0 == 0 {
        h.run_steps(5);
        assert!(started.elapsed().as_secs() < 60, "never drawn");
    }
    assert_eq!(h.state().thumbnails.creature_pictures().1, 0, "drawn with something to draw");
}

fn appearance_combo<'a>(h: &'a Harness<'_, Moonglow>) -> egui_kittest::Node<'a> {
    let y = h.get_by_label("Gallery…").rect().center().y;
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| (n.rect().center().y - y).abs() < 6.0)
        .expect("the Appearance dropdown")
}

/// Picks appearance `name` in a creature's Basic page's Appearance
/// dropdown (the one beside Gallery…).
fn pick_appearance(h: &mut Harness<'_, Moonglow>, name: &str) {
    appearance_combo(h).click();
    settle(h);
    if h.query_by_label("Clear Appearance Filter").is_none() {
        type_into_hint(h, "Filter", name);
    }
    let row = h.get_by_label(name).rect().center();
    h.hover_at(row);
    press(h, row, true, egui::Modifiers::NONE);
    press(h, row, false, egui::Modifiers::NONE);
    h.run();
}

#[test]
fn appearance_filter_stays_on_the_creature_after_a_pick() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "utc_filter", ResType::UTC) else {
        return;
    };
    settle(&mut h);
    pick_appearance(&mut h, "Minotaur");
    assert_eq!(field(&mut h, &key).integer("Appearance_Type"), Some(120));
    h.get_by_label("Clear Appearance Filter");
    use egui::Key::*;
    for (key, expected) in [
        (ArrowDown, "Minotaur, Chieftain"),
        (PageDown, "Minotaur, Shaman"),
        (End, "Minotaur, Shaman"),
        (Home, "Minotaur"),
        (PageUp, "Minotaur"),
        (ArrowUp, "Minotaur"),
    ] {
        h.key_press(key);
        settle(&mut h);
        assert_eq!(
            appearance_combo(&h).accesskit_node().value().as_deref(),
            Some(expected),
            "{key:?}"
        );
    }
    appearance_combo(&h).click();
    settle(&mut h);
    let filter =
        egui_kittest::kittest::by().role(egui::accesskit::Role::TextInput).value("Minotaur");
    h.get(filter).click();
    settle(&mut h);
    let filter = egui_kittest::kittest::by().predicate(list_filter);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.get(filter.clone()).accesskit_node().value().unwrap_or_default().is_empty());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.query(filter).is_none());
    assert!(h.query_by_label("Clear Appearance Filter").is_none());
    h.get_by_label("Gallery…");
}

#[test]
fn appearance_filter_closing_without_a_pick_and_clearing_make_no_edit() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "utc_no_match", ResType::UTC) else {
        return;
    };
    settle(&mut h);
    let revision = h.state().ws.as_ref().unwrap().revision();
    appearance_combo(&h).click();
    settle(&mut h);
    type_into_hint(&mut h, "Filter", "no such appearance xyz");
    // Click away into another field. Its keys stay there.
    let tag =
        egui_kittest::kittest::by().role(egui::accesskit::Role::TextInput).value("NW_BANDIT001");
    h.get(tag.clone()).click();
    settle(&mut h);
    h.key_press(egui::Key::End);
    settle(&mut h);
    assert!(h.get(tag).is_focused());
    appearance_combo(&h).focus();
    settle(&mut h);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::End);
    settle(&mut h);
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision);
    h.get_by_label("Clear Appearance Filter").click();
    settle(&mut h);
    assert!(h.query_by_label("Clear Appearance Filter").is_none());
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision);
    let original = field(&mut h, &key).integer("Appearance_Type");
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_ne!(field(&mut h, &key).integer("Appearance_Type"), original);
}

/// Options › General › Set a creature's portrait with its appearance: a
/// new appearance brings the portrait its appearance.2da row names
/// (`po_Minotaur`: portraits.2da's `Minotaur_`), in the same step. Off (the
/// default), the portrait is kept.
#[test]
fn an_appearance_brings_its_portrait_when_asked() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_portrait", ResType::UTC)
    else {
        return;
    };
    h.run();
    let portrait = field(&mut h, &key).integer("PortraitId");
    pick_appearance(&mut h, "Minotaur");
    let c = field(&mut h, &key);
    assert_eq!(c.integer("Appearance_Type"), Some(120));
    assert_eq!(c.integer("PortraitId"), portrait, "kept unless asked");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    h.state_mut().settings.appearance_portrait = true;
    pick_appearance(&mut h, "Minotaur");
    let row = field(&mut h, &key).integer("PortraitId").expect("a portrait") as usize;
    let portraits = h.state().game.as_ref().unwrap().table("portraits").unwrap();
    assert_eq!(
        portraits.get(row, "BaseResRef").map(str::to_lowercase).as_deref(),
        Some("minotaur_")
    );
    // One step: Undo takes the portrait back with the appearance.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(field(&mut h, &key).integer("PortraitId"), portrait);
}

/// A creature's Basic page has its Sound Set (after the gender) and its
/// Faction, which Aurora keeps on Advanced: builders choose them with the
/// rest (a builder's ask).
#[test]
fn a_creature_s_sound_set_and_faction_are_on_its_basic_page() {
    let Some((mut h, _)) = blueprint_harness("nw_bandit001", "bandit_basic", ResType::UTC) else {
        return;
    };
    h.run();
    let y = |h: &Harness<'_, Moonglow>, label: &str| label_node(h, label).rect().center().y;
    assert!(y(&h, "Gender") < y(&h, "Sound set"), "after the gender");
    h.get_by_label("Play Sample");
    h.get_by_label("Faction");
    h.get_by_label("Edit Factions");
    page(&mut h, "Advanced");
    h.run();
    assert!(h.query_by_label("Sound set").is_none() && h.query_by_label("Faction").is_none());
    h.get_by_label("Treasure model");
}

/// A creature of a phenotype with no parts of its own (the game's row 1,
/// whose `DefaultPhenoType` is 0: a server's own phenotype on the normal
/// body) wears its default's, as the preview draws it: its Body Parts
/// lists offer the default's numbers. They went by the phenotype's own
/// skeleton alone (`pmh1_chest`) and were empty (the review's M7).
#[test]
fn body_parts_lists_offer_the_default_phenotype_s_parts() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_pheno", ResType::UTC) else {
        return;
    };
    h.run();
    let mut g = Gff::new(*b"UTC ");
    g.root = field(&mut h, &key);
    g.root.set("Appearance_Type", mg_gff::Value::Word(6));
    g.root.set("Phenotype", mg_gff::Value::Int(1));
    g.root.set("Equip_ItemList", mg_gff::Value::List(Vec::new()));
    g.root.set("BodyPart_Torso", mg_gff::Value::Byte(1));
    {
        let game = h.state().game.as_deref().unwrap();
        let has = |name: &str| mg_rules::models::has_model(&game.resman, name);
        assert!(!has("pmh1_chest001") && has("pmh0_chest002"), "the game's parts");
    }
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "phenotype",
        vec![mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }],
    )));
    h.run();
    // (The page's tab: the Basic page has a field of the name below it.)
    let tab = h.get_all_by_label("Appearance").map(|n| n.rect().center());
    let tab = tab.min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    h.hover_at(tab);
    press(&h, tab, true, egui::Modifiers::NONE);
    press(&h, tab, false, egui::Modifiers::NONE);
    h.run();
    // The torso's list: beside its label, on its row. The wheel over it
    // steps to the next part it offers.
    // The gallery precedes the lists in a narrow window.
    label_nodes(&h, "Torso").next().unwrap().scroll_to_me();
    settle(&mut h);
    let label = label_nodes(&h, "Torso").next().unwrap().rect();
    let list = h
        .get_all_by_role(egui::accesskit::Role::ComboBox)
        .map(|n| n.rect())
        .find(|r| r.min.x > label.max.x && (r.center().y - label.center().y).abs() < 6.0)
        .expect("the torso's list");
    h.hover_at(list.center());
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -50.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(2);
    let torso = field(&mut h, &key).integer("BodyPart_Torso");
    assert!(torso.is_some_and(|n| n > 1), "the next of pmh0's chests: {torso:?}");
}

/// An item property's sub-properties are a long list like any other: Cast
/// Spell's hundreds of spells open at the one chosen, with a Filter field
/// to narrow them by name.
#[test]
fn an_item_property_s_spells_have_a_filter() {
    let Some((mut h, key)) = blueprint_harness("nw_it_mpotion001", "potion_filter", ResType::UTI)
    else {
        return;
    };
    let subtype = |h: &mut Harness<'_, Moonglow>| {
        field(h, &key).list("PropertiesList").unwrap()[0].integer("Subtype")
    };
    h.run();
    page(&mut h, "Properties");
    h.run();
    // The potion's Cast Spell, chosen: its parameters show under it.
    h.get_all_by_label_contains("Cure Light Wounds").last().unwrap().click();
    h.run();
    let before = subtype(&mut h);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.contains("Cure Light Wounds")))
        .map(|n| n.rect().center())
        .expect("the Sub-Property dropdown");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run();
    // Opened at the chosen spell (far down the list: Aid, Barkskin… come
    // first), under the Filter field.
    let hint = list_filter;
    let top = h.get(egui_kittest::kittest::by().predicate(hint)).rect().bottom();
    let row = (h.query_all_by_label_contains("Cure Light Wounds"))
        .map(|n| n.rect().center().y)
        .find(|y| *y > top)
        .expect("the chosen spell's row");
    assert!(row - top < 260.0, "the chosen spell is {} under the Filter field", row - top);
    // (A potion's spells: those iprp_spells allows on a potion. Only the
    // rows in sight are laid out: Barkskin, far above, is found by the
    // filter; Escape clears it.)
    assert_eq!(h.query_all_by_label_contains("Barkskin").count(), 0, "out of sight");
    type_into_hint(&mut h, "Filter", "barks");
    assert!(h.query_all_by_label_contains("Barkskin").count() > 0, "the list is whole");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    type_into_hint(&mut h, "Filter", "bull's");
    assert!(h.query_all_by_label_contains("Bull's Strength").count() > 0, "the list is narrowed");
    assert!(h.query_all_by_label_contains("Barkskin").count() == 0, "to the spells that match");
    h.get_all_by_label_contains("Bull's Strength").next().unwrap().click();
    h.run();
    let after = subtype(&mut h);
    assert_ne!(after, before, "Bull's Strength chosen");
    let base = field(&mut h, &key).integer("BaseItem").unwrap() as u32;
    let game = h.state().game.clone().unwrap();
    let spells = game.property_subtypes(&game.property_type(15).unwrap(), base);
    let name = mg_rules::choice_text(&spells, after.unwrap());
    assert!(name.contains("Bull's Strength"), "{name}");
    assert!(h.query(egui_kittest::kittest::by().predicate(hint)).is_none(), "closed");
}

/// Hovering a skill shows what the game says of it (Aurora's F1).
#[test]
fn a_skill_s_description_shows_on_hover() {
    let Some((mut h, _)) = blueprint_harness("nw_bartender", "skill_help", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Skills");
    h.run();
    assert!(h.query_by_label_contains("opposed test").is_none());
    let hide = label_nodes(&h, "Hide").next().unwrap().rect().center();
    h.hover_at(hide);
    // (A tooltip waits a moment.)
    h.run_steps(60);
    assert!(
        h.query_by_label_contains("Spot check").is_some(),
        "the game's description of Hide is shown"
    );
}

#[test]
fn trigger_editor_sets_the_type_and_trap() {
    let Some((mut h, key)) = blueprint_harness("trackstrigger", "trigger_copy", ResType::UTT)
    else {
        return;
    };
    h.run();
    assert_eq!(field(&mut h, &key).integer("Type"), Some(0));
    // Area transition settings apply to transitions only.
    page(&mut h, "Area Transition");
    h.run();
    assert!(h.query_by_label_contains("apply to Area Transition triggers").is_some());
    page(&mut h, "Basic");
    h.run();
    // Trigger Type › Trap (the option in the combo's popup, after the tab).
    h.get_by_value("Generic").click();
    h.run();
    h.get_all_by_label("Trap").last().unwrap().click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("Type"), Some(2));
    page(&mut h, "Trap");
    h.run();
    let trapped = field(&mut h, &key).integer("TrapFlag").unwrap_or(0);
    h.get_by_label("Is trapped").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("TrapFlag"), Some(1 - trapped));
}

/// A short list of a table's rows takes letters too (the encounter's
/// Difficulty, encdifficulty.2da: Very Easy, Easy, Normal, Hard,
/// Impossible): its box clicked, H goes to Hard; after a rest, V to Very
/// Easy.
#[test]
fn a_short_row_list_goes_to_what_is_typed() {
    let Some((mut h, key)) = blueprint_harness("nw_verminbeet", "encounter_typed", ResType::UTE)
    else {
        return;
    };
    settle(&mut h);
    let index = |h: &mut Harness<'_, Moonglow>| field(h, &key).integer("DifficultyIndex");
    let names = ["Very Easy", "Easy", "Normal", "Hard", "Impossible"];
    let shown = |h: &Harness<'_, Moonglow>| {
        h.get_all_by_role(egui::accesskit::Role::ComboBox)
            .find(|n| {
                let node = n.accesskit_node();
                let text = format!("{:?} {:?}", node.label(), node.value());
                names.iter().any(|d| text.contains(d))
            })
            .expect("the Difficulty box")
            .rect()
            .center()
    };
    let at = shown(&h);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.event(egui::Event::Text("h".into()));
    h.run_steps(3);
    assert_eq!(index(&mut h), Some(3), "Hard");
    h.run_steps(90);
    let at = shown(&h);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.event(egui::Event::Text("v".into()));
    h.run_steps(3);
    assert_eq!(index(&mut h), Some(0), "Very Easy");
}

/// An encounter's Unique box keeps the type `SingleSpawn` has in the file
/// (an INT written by another tool stays an INT), as it does when several
/// encounters are edited together.
#[test]
fn an_encounter_s_unique_box_keeps_the_field_s_type() {
    let Some((mut h, key)) = blueprint_harness("nw_verminbeet", "encounter_int", ResType::UTE)
    else {
        return;
    };
    settle(&mut h);
    let path = mg_edit::GffPath::root().item("CreatureList", 0);
    let int = vec![mg_edit::Edit::SetField {
        key,
        path,
        label: "SingleSpawn".into(),
        value: Some(mg_gff::Value::Int(0)),
    }];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("int", int)));
    settle(&mut h);
    page(&mut h, "Creature List");
    settle(&mut h);
    let list = in_page(&h, "Creature List");
    list.get_all_by_role(egui::accesskit::Role::CheckBox).next().expect("a Unique box").click();
    settle(&mut h);
    let first = field(&mut h, &key).list("CreatureList").unwrap()[0].clone();
    assert_eq!(first.get("SingleSpawn"), Some(&mg_gff::Value::Int(1)));
}

#[test]
fn encounter_editor_lists_creatures_and_respawns() {
    let Some((mut h, key)) = blueprint_harness("nw_verminbeet", "encounter_copy", ResType::UTE)
    else {
        return;
    };
    h.run();
    let before = field(&mut h, &key).list("CreatureList").map_or(0, <[_]>::len);
    page(&mut h, "Creature List");
    h.run();
    // Find a badger in the standard palette and add it.
    type_into_hint(&mut h, "Find", "nw_badger");
    let badger = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::Button
            && n.label().is_some_and(|l| l.starts_with("Badger"))
    };
    h.get(egui_kittest::kittest::by().predicate(badger)).click();
    h.run();
    h.get_by_label("Add Creature").click();
    h.run();
    let list = field(&mut h, &key).list("CreatureList").unwrap().to_vec();
    assert_eq!(list.len(), before + 1);
    let added = list.last().unwrap();
    assert_eq!(added.resref("ResRef").unwrap().to_string(), "nw_badger");
    assert!(added.float("CR").unwrap() > 0.0);
    // Remove it again.
    h.get_by_label("Badger").click();
    h.run();
    h.get_by_label("Remove Creature").click();
    h.run();
    assert_eq!(field(&mut h, &key).list("CreatureList").unwrap().len(), before);
    // Infinite respawns. Showing the page changes nothing, though the
    // blueprint's Respawns (0) is outside the field's range.
    let respawns = field(&mut h, &key).integer("Respawns");
    page(&mut h, "Advanced");
    h.run();
    assert_eq!(field(&mut h, &key).integer("Respawns"), respawns);
    assert_ne!(h.state().ws.as_ref().unwrap().can_undo(), Some("Respawns"));
    if field(&mut h, &key).integer("Reset") != Some(1) {
        h.get_by_label("Encounter respawns").click();
        h.run();
    }
    // Infinite is −1; turning it off leaves one respawn.
    let infinite = field(&mut h, &key).integer("Respawns") == Some(-1);
    h.get_by_label("Infinite respawn").click();
    h.run();
    let expected = if infinite { 1 } else { -1 };
    assert_eq!(field(&mut h, &key).integer("Respawns"), Some(expected));
}

#[test]
fn store_editor_stocks_prices_and_restricts() {
    let Some((mut h, key)) = blueprint_harness("nw_storebar01", "store_copy", ResType::UTM) else {
        return;
    };
    h.run();
    // Limited gold (a store without the field has unlimited gold).
    assert!(matches!(field(&mut h, &key).integer("StoreGold"), None | Some(-1)));
    h.get_by_label("Has limited gold").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("StoreGold"), Some(1000));
    // A longsword goes on the weapons page, at the first free place.
    h.get_by_label("Inventory…").click();
    h.run();
    let weapons = |s: &mg_gff::Struct| {
        s.list("StoreList")
            .unwrap()
            .iter()
            .find(|p| p.id == 4)
            .and_then(|p| p.list("ItemList"))
            .map_or(Vec::new(), <[_]>::to_vec)
    };
    let before = weapons(&field(&mut h, &key));
    type_into_hint(&mut h, "Find", "nw_wswls001");
    let sword = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::Button && n.label().is_some_and(|l| l == "Longsword")
    };
    h.get(egui_kittest::kittest::by().predicate(sword)).click();
    h.run();
    // The chosen item's statistics show before it is added.
    h.get_by_label("Chosen in the palette");
    h.get_by_label("Damage");
    h.get_by_label("1d8");
    h.get_by_label("19-20 / x2");
    h.get_by_label("Add Item").click();
    h.run();
    let after = weapons(&field(&mut h, &key));
    assert_eq!(after.len(), before.len() + 1);
    let added = after.last().unwrap();
    assert_eq!(added.resref("InventoryRes").unwrap().to_string(), "nw_wswls001");
    let at = (added.integer("Repos_PosX").unwrap(), added.integer("Repos_Posy").unwrap());
    let at_before: Vec<_> = before
        .iter()
        .map(|i| (i.integer("Repos_PosX").unwrap(), i.integer("Repos_Posy").unwrap()))
        .collect();
    assert!(!at_before.contains(&at), "{at:?} is taken");
    // Each item is listed with what the store sells it for and buys it
    // for: its cost at the store's mark up and mark down, as Aurora shows
    // them (rounded down, 1 gp at the least).
    let (sells, buys) = {
        let store = field(&mut h, &key);
        let percent = |label: &str| store.integer(label).unwrap() as u64;
        let game = h.state().game.as_deref().unwrap();
        let uti = game.resman.get_named("nw_wswls001", ResType::UTI).unwrap();
        let item = mg_gff::Gff::read(&uti).unwrap();
        let cost = u64::from(game.item_cost(&mg_rules::ItemValue::from_gff(&item.root)));
        ((cost * percent("MarkUp") / 100).max(1), (cost * percent("MarkDown") / 100).max(1))
    };
    assert!(sells > 1);
    let listed = format!("Longsword  ·  {sells} gp, buys at {buys} gp");
    assert!(h.query_all_by_label_contains(&listed).next().is_some(), "{listed}");
    // The store will not buy torches, then will only buy them.
    page(&mut h, "Restrictions");
    h.run();
    type_into_hint(&mut h, "Find", "Torch");
    h.get_by_label("Torch").click();
    h.run();
    h.get_by_label("Add").click();
    h.run();
    let bases = |s: &mg_gff::Struct, list: &str| -> Vec<i64> {
        s.list(list).unwrap_or(&[]).iter().filter_map(|i| i.integer("BaseItem")).collect()
    };
    assert_eq!(bases(&field(&mut h, &key), "WillNotBuy"), [15]);
    h.get_by_label("Store will ONLY buy the following items").click();
    h.run();
    let s = field(&mut h, &key);
    assert_eq!((bases(&s, "WillNotBuy"), bases(&s, "WillOnlyBuy")), (vec![], vec![15]));
    assert_eq!(s.list("WillOnlyBuy").unwrap()[0].id, 97869);
}

/// A store page of hundreds of items lays out the rows in sight only (a
/// page of thousands took seconds to show); scrolled to its end, the
/// last row is there, and its menu's Remove takes that item out.
#[test]
fn a_long_store_page_lays_out_the_rows_in_sight() {
    use mg_gff::{Struct, Value};
    let Some((mut h, key)) = blueprint_harness("nw_storebar01", "long_store", ResType::UTM) else {
        return;
    };
    h.run();
    let entry = |i: usize, item: &str| {
        let mut s = Struct::new(i as u32);
        s.set("InventoryRes", Value::resref(ResRef::from_str(item).unwrap()));
        s.set("Repos_PosX", Value::Word((i % 10) as u16));
        s.set("Repos_Posy", Value::Word((i / 10) as u16));
        s.set("Infinite", Value::Byte(0));
        s
    };
    let mut items: Vec<Struct> = (0..299).map(|i| entry(i, "nw_wswls001")).collect();
    items.push(entry(299, "nw_wswss001"));
    let mut page = Struct::new(4);
    page.set("ItemList", Value::List(items));
    let set = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "StoreList".into(),
        value: Some(Value::List(vec![page])),
    };
    h.state_mut().ws.as_mut().unwrap().apply(mg_edit::Command::new("stock", vec![set])).unwrap();
    h.get_by_label("Inventory…").click();
    h.run();
    // (The page of the store's stock: the Inventory page was in view, and
    // chose its first page, before the stock was set.)
    h.get_by_label("Weapons (300)").click();
    h.run();
    let rows = |h: &Harness<'_, Moonglow>| h.query_all_by_label("Remove").count();
    let shown = rows(&h);
    assert!((3..40).contains(&shown), "{shown} rows laid out of 300");
    let last = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::Button
            && n.label().is_some_and(|l| l.contains("  ·  ") && !l.starts_with("Longsword"))
    };
    assert!(h.query(egui_kittest::kittest::by().predicate(last)).is_none());
    // The wheel over the list, to its end (the page's end: the pages
    // after it follow on the window's one scroll).
    let at = h.get_all_by_label("Remove").next().unwrap().rect().center() - egui::vec2(200.0, 0.0);
    h.hover_at(at);
    // (On past the last row's first laying out, which may be the row
    // laid out under the list's foot, out of sight: to the list's end.)
    let mut after = 3;
    for _ in 0..400 {
        if h.query(egui_kittest::kittest::by().predicate(last)).is_some() {
            if after == 0 {
                break;
            }
            after -= 1;
        }
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -300.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(4);
        assert!(rows(&h) < 40, "{} rows laid out", rows(&h));
    }
    h.get(egui_kittest::kittest::by().predicate(last)).click_secondary();
    h.run();
    popup_item(&h, "Remove Delete").click();
    h.run();
    let items =
        field(&mut h, &key).list("StoreList").unwrap()[0].list("ItemList").unwrap().to_vec();
    assert_eq!(items.len(), 299);
    assert!(items.iter().all(|i| i.resref("InventoryRes").unwrap().to_string() == "nw_wswls001"));
}

#[test]
fn showing_blueprint_editors_changes_nothing() {
    // Every page of every editor, on blueprints with values outside the
    // fields' ranges (Respawns 0, missing fields, generic doors).
    for (i, (name, t)) in [
        ("nw_waypoint001", ResType::UTW),
        ("animalcriesday", ResType::UTS),
        ("x0_trapavg_shuri", ResType::UTT),
        ("nw_verminbeet", ResType::UTE),
        ("nw_storebar01", ResType::UTM),
        ("x2_storethief003", ResType::UTM),
        ("nw_door_ttr_01", ResType::UTD),
        ("plc_chest1", ResType::UTP),
        ("nw_wswls001", ResType::UTI),
        ("nw_aarcl001", ResType::UTI),
        ("nw_it_mpotion001", ResType::UTI),
        ("nw_maarcl002", ResType::UTI),
        ("nw_bandit001", ResType::UTC),
        ("nw_bartender", ResType::UTC),
        ("nw_badger", ResType::UTC),
        ("db_tanarukk_do", ResType::UTC),
        ("nw_bandit004", ResType::UTC),
    ]
    .into_iter()
    .enumerate()
    {
        let Some((mut h, key)) = blueprint_harness(name, &format!("copy{i}"), t) else {
            return;
        };
        for page in mg_ui::blueprint::pages(t) {
            h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
            // (Settled, not run: a page's pictures are made a few a frame.)
            settle(&mut h);
            if *page == "Advanced" || (t == ResType::UTI && *page == "General") {
                assert_eq!(
                    h.query_by_label("Generate UUID").is_some(),
                    t != ResType::UTS,
                    "{name}"
                );
            }
        }
        let ws = h.state().ws.as_ref().unwrap();
        assert_eq!(ws.can_undo(), Some("copy"), "{name}");
    }
}

#[test]
fn door_editor_sets_appearance_lock_and_transition() {
    let Some((mut h, key)) = blueprint_harness("nw_door_ttr_01", "door_copy", ResType::UTD) else {
        return;
    };
    h.run();
    // A generic door: its Generic Appearance (and the old byte field).
    let generic = {
        let game = h.state().game.as_deref().unwrap();
        let cols = mg_rules::ChoiceColumns { name: Some("Name"), label: Some("Label") };
        // (Those with a model: Hide rows with no model, on by default,
        // leaves the others out of the list.)
        let door = |row: usize| {
            let mut s = mg_gff::Struct::new(0);
            s.set("Appearance", mg_gff::Value::Int(0));
            s.set("GenericType_New", mg_gff::Value::Int(row as i32));
            s
        };
        let mut all = game.choices("genericdoors", cols).unwrap();
        let kind = mg_rules::ObjectKind::Door;
        all.retain(|c| c.row == 0 || game.appearance_row_problem(kind, &door(c.row)).is_none());
        all
    };
    assert_eq!(field(&mut h, &key).integer("Appearance"), Some(0));
    h.get_by_value(&generic[0].text).click();
    h.run();
    // (A long list, by name, laid out where in sight: the row found by
    // the filter, where the list is long enough to have one.)
    if h.query_by(list_filter).is_some() {
        type_into_hint(&mut h, "Filter", &generic[1].text);
    } else {
        h.get_by_label(&generic[1].text).scroll_to_me();
        h.run();
    }
    h.get_by_label(&generic[1].text).click();
    h.run();
    let s = field(&mut h, &key);
    assert_eq!(s.integer("GenericType_New"), Some(generic[1].row as i64));
    assert_eq!(s.integer("GenericType"), Some(generic[1].row as i64));
    // Lock.
    page(&mut h, "Lock");
    h.run();
    h.get_by_label("Locked").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("Locked"), Some(1));
    // Area transition to a waypoint.
    page(&mut h, "Area Transition");
    h.run();
    h.get_by_label("Waypoint").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("LinkedToFlags"), Some(2));
    // No Interrupt is Interruptable 0.
    page(&mut h, "Advanced");
    h.run();
    h.get_by_label("No interrupt").click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("Interruptable"), Some(0));
}

/// A placeable given an appearance whose model is nowhere is told so under
/// its Appearance Type, naming the model and the table's row (a builder's
/// report: the preview was empty, and nothing said why; Aurora's area view
/// often crashes on one), as is a reserved row (`USER`); one with a model
/// is not.
/// An item's piece whose model isn't there is said under the item's base
/// type, each one (dansen9191's report: the warning left an item's own
/// models out), and so is a body's part under the creature's appearance.
#[test]
fn an_item_s_and_a_body_s_parts_without_models_are_said() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("ui-bp-part-no-model");
    let path = sample_module(&dir);
    let game = game_data(&root);
    let read =
        |name: &str, t: ResType| Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
    // The game's longsword, its blade and pommel numbered past its models.
    let mut sword = read("nw_wswls001", ResType::UTI);
    sword.root.set("ModelPart2", mg_gff::Value::Byte(251));
    sword.root.set("ModelPart3", mg_gff::Value::Byte(250));
    // The game's bandit made a human of parts, his left shin past the body's.
    let mut man = read("nw_bandit001", ResType::UTC);
    man.root.set("Appearance_Type", mg_gff::Value::Word(6));
    man.root.set("BodyPart_LShin", mg_gff::Value::Byte(249));
    drop(game);
    let mut m = Module::open(&path).unwrap();
    let (blade, man_key) = (
        ResKey::parse("my_blade", ResType::UTI).unwrap(),
        ResKey::parse("my_man", ResType::UTC).unwrap(),
    );
    m.set_gff(blade, &sword).unwrap();
    m.set_gff(man_key, &man).unwrap();
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(blade)));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    let mut h = harness(app, 1100.0, 700.0);
    h.run_steps(3);
    let shots = shot_dir("ui-bp-part-no-model-shot");
    if let Some(ref shots) = shots {
        h.render().expect("render").save(shots.join("item.png")).unwrap();
    }
    let said = |piece: &str, field: &str| {
        format!("No model: {piece} (its {field}) isn't in the module, its haks or the game")
    };
    assert!(h.query_by_label(&said("wswls_m_251", "ModelPart2")).is_some(), "the blade");
    assert!(h.query_by_label(&said("wswls_t_250", "ModelPart3")).is_some(), "the pommel");
    assert!(h.query_by_label_contains("wswls_b_").is_none(), "its hilt is there");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(man_key)));
    h.run_steps(3);
    if let Some(ref shots) = shots {
        h.render().expect("render").save(shots.join("creature.png")).unwrap();
    }
    assert!(
        h.query_by_label(&said("pmh0_shinl249", "BodyPart_LShin")).is_some(),
        "the shin under the appearance"
    );
}

#[test]
fn a_placeable_s_appearance_without_a_model_is_said() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    // (With a GPU: the preview beside the fields says it too.)
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-bp-no-model");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    // (The lists and the gallery show the rows with no model, to mark
    // them: Hide rows with no model off.)
    app.settings.show_rows_without_model = true;
    // The game's placeables.2da in the module, with a row more: a model
    // no one has.
    let (chest, row) = {
        let game = app.game.as_deref().unwrap();
        let mut table = game.resman.get_named("placeables", ResType::TWODA).unwrap().into_owned();
        let row = game.table("placeables").unwrap().len();
        if !table.ends_with(b"\n") {
            table.extend_from_slice(b"\r\n");
        }
        table.extend_from_slice(format!("{row} Missing_Thing **** plc_x99\r\n").as_bytes());
        let mut m = Module::open(&path).unwrap();
        m.set(ResKey::parse("placeables", ResType::TWODA).unwrap(), table);
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        (game.resman.get_named("plc_chest1", ResType::UTP).unwrap().into_owned(), row)
    };
    app.open_module(&path);
    let key = ResKey::parse("my_crate", ResType::UTP).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "copy",
        vec![mg_edit::Edit::SetResource { key, data: Some(chest) }],
    )));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    close_tab(&mut app, &Tab::ModuleProperties);
    // (Wide enough for the window's page list, the fields and the Preview
    // in the window's pane beside them, M4's U11.)
    let mut h = gpu_harness(app, rs, 1700.0, 700.0);
    h.run_steps(3);
    let at = h.state().dock.find_tab(&Tab::Blueprint(key)).unwrap();
    let size = egui::vec2(1100.0 + mg_ui::RIGHT_DOCK_LEAST + 1.0, 620.0);
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(40.0, 40.0)).set_size(size);
    }
    h.run_steps(3);
    let shots = shot_dir("ui-bp-no-model-shot");
    if let Some(ref shots) = shots {
        h.render().expect("render").save(shots.join("chest.png")).unwrap();
    }
    let warning = "No model: ";
    assert!(h.query_by_label_contains(warning).is_none(), "the chest has its model");

    // Chosen in the Appearance Type dropdown (it shows "Chest").
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("Chest")))
        .map(|n| n.rect().center())
        .expect("the Appearance Type dropdown");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    // (Typed into its Filter: frames are stepped, as the preview plays.)
    let filter = list_filter;
    h.get(egui_kittest::kittest::by().predicate(filter)).click();
    h.run_steps(2);
    h.get(egui_kittest::kittest::by().predicate(filter)).type_text("Missing_Thing");
    h.run_steps(2);
    // The list marks the row with no model (dansen9191's report).
    if let Some(ref shots) = shots {
        h.render().expect("render").save(shots.join("list.png")).unwrap();
    }
    let marked = format!("Missing_Thing{}", mg_rules::appearance::NO_MODEL);
    let choice = h.get_by_label(&marked).rect().center();
    h.hover_at(choice);
    press(&h, choice, true, egui::Modifiers::NONE);
    press(&h, choice, false, egui::Modifiers::NONE);
    h.run_steps(3);
    if let Some(ref shots) = shots {
        h.render().expect("render").save(shots.join("no-model.png")).unwrap();
    }
    assert_eq!(field(&mut h, &key).integer("Appearance"), Some(row as i64));
    let said = format!(
        "No model: plc_x99 (placeables.2da row {row}, ModelName) isn't in the module, its haks \
         or the game"
    );
    assert!(h.query_by_label(&said).is_some(), "the warning under the field");
    let pane = format!("my_crate.utp: {said}");
    assert!(h.query_by_label(&pane).is_some(), "the preview says it, not the chest");

    // A reserved row (the game's 1000 on are USER), then the chest again.
    let set = |h: &mut Harness<'_, Moonglow>, v: u32| {
        let edit = mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "Appearance".into(),
            value: Some(mg_gff::Value::Dword(v)),
        };
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Set", vec![edit])));
        h.run_steps(3);
    };
    set(&mut h, 1000);
    let reserved = "No model: placeables.2da row 1000 is reserved (its ModelName is USER)";
    assert!(h.query_by_label(reserved).is_some(), "a reserved row is said");
    set(&mut h, 1);
    assert!(h.query_by_label_contains(warning).is_none(), "a row with a model says nothing");
    let pane = h.query_by_label_contains("my_crate.utp: No model");
    assert!(pane.is_none(), "the preview shows the model again");
    // The Appearance Gallery marks the row (a picture to look at).
    h.get_by_label("Gallery…").click();
    h.run_steps(3);
    h.state_mut().placeable_gallery.as_mut().unwrap().filter = "Missing_Thing".into();
    h.run_steps(10);
    if let Some(ref shots) = shots {
        h.render().expect("render").save(shots.join("gallery.png")).unwrap();
    }
    let tile = |n: &egui_kittest::Node<'_>| n.rect().height() > 90.0;
    assert!(h.get_all_by_label("Missing_Thing").any(|n| tile(&n)), "its picture in the gallery");
}

/// A placeable's illumination (`LightState`, which Aurora doesn't show;
/// Jasperre's reports): a brazier without the field is lit, and keeps no
/// field until the box is unticked (0) or ticked again (1), one undoable
/// change each. A chest, whose appearance has no light, shows it on too
/// and can be unticked (its row may gain a light later).
#[test]
fn a_placeable_s_illumination_is_written_only_when_changed() {
    let Some((mut h, key)) = blueprint_harness("plc_brazier", "brazier_light", ResType::UTP) else {
        return;
    };
    h.run();
    page(&mut h, "Advanced");
    h.run();
    let state =
        |h: &Harness<'_, Moonglow>| h.get_by_label("Illuminated").accesskit_node().toggled();
    assert_eq!(state(&h), Some(egui::accesskit::Toggled::True));
    assert!(!h.get_by_label("Illuminated").accesskit_node().is_disabled());
    assert_eq!(field(&mut h, &key).get("LightState"), None, "shown, not written");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("copy"));
    h.get_by_label("Illuminated").click();
    h.run();
    assert_eq!(field(&mut h, &key).get("LightState"), Some(&mg_gff::Value::Byte(0)));
    assert_eq!(state(&h), Some(egui::accesskit::Toggled::False));
    h.get_by_label("Illuminated").click();
    h.run();
    assert_eq!(field(&mut h, &key).get("LightState"), Some(&mg_gff::Value::Byte(1)));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(field(&mut h, &key).get("LightState"), None, "undone, the field is gone");

    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_light", ResType::UTP) else {
        return;
    };
    h.run();
    page(&mut h, "Advanced");
    h.run();
    let node = h.get_by_label("Illuminated");
    assert!(!node.accesskit_node().is_disabled());
    assert_eq!(node.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert_eq!(field(&mut h, &key).get("LightState"), None, "shown, not written");
    h.get_by_label("Illuminated").click();
    h.run();
    assert_eq!(field(&mut h, &key).get("LightState"), Some(&mg_gff::Value::Byte(0)));
}

/// The PC faction is the players' alone (Jasperre's report; the game puts
/// a creature of it in Hostile): an object's faction list doesn't offer
/// it. A creature whose file has it keeps it, shown as such, until
/// another is picked.
#[test]
fn an_object_s_factions_leave_out_the_pc_faction() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "pc_faction", ResType::UTC) else {
        return;
    };
    h.run();
    // (On the Basic page.)
    let shown = field(&mut h, &key).integer("FactionID").unwrap();
    let name = mg_module::factions::STANDARD[shown as usize];
    h.get_by_value(name).click();
    h.run();
    for other in &mg_module::factions::STANDARD[1..] {
        assert!(h.query_by_label(other).is_some(), "{other} is offered");
    }
    assert!(h.query_by_label("PC").is_none(), "PC is not offered");
    h.key_press(egui::Key::Escape);
    h.run();

    // A file with faction 0: kept, and shown as the PC faction.
    let mut g = Gff::new(*b"UTC ");
    g.root = field(&mut h, &key);
    g.root.set("FactionID", mg_gff::Value::Word(0));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "pc",
        vec![mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }],
    )));
    h.run();
    assert_eq!(field(&mut h, &key).integer("FactionID"), Some(0));
    h.get_by_value("PC (not for objects)").click();
    h.run();
    assert!(h.query_by_label("PC").is_none(), "PC is not offered");
    h.get_by_label("Commoner").click();
    h.run();
    assert_eq!(field(&mut h, &key).get("FactionID"), Some(&mg_gff::Value::Word(2)));
    assert!(h.query_by_value("PC (not for objects)").is_none());
}

/// A placeable whose model's material takes a tint (The Domains of
/// Dread's colorways: an MTR declaring `tdodTint`, here one for the
/// chest's rug in the user folder's override) has a Tint section on its Visuals page:
/// the whole object's color and the material's own, each set by its
/// swatch as a local (`tdod_tint`, `tdod_tint_<mtr>`), which the area view
/// draws; Clear takes one out, and a static placeable is said to draw as
/// made.
#[test]
fn a_material_made_tintable_shows_the_tint_section_once_resources_are_read_again() {
    // (The review's B14: what was kept for the game data's address stayed
    // when Reload Resources changed the game data in place.)
    let user = mg_testkit::scratch_dir("ui-bp-chest-tint-later-user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    let Some((mut h, _)) =
        blueprint_harness_with("plc_chest1", "chest_tint_later", ResType::UTP, Some(user.clone()))
    else {
        return;
    };
    h.run();
    page(&mut h, "Visuals");
    h.run();
    assert!(h.query_by_label("Whole object").is_none(), "nothing to tint yet");
    let mtr = "texture0 plc_rugdmtlbrk\nparameter float tdodTint 1.0 1.0 1.0 0.0\n";
    std::fs::write(user.join("override/plc_rugdmtlbrk.mtr"), mtr).unwrap();
    h.state_mut().reload_resources(true);
    settle(&mut h);
    assert!(h.query_by_label("Whole object").is_some(), "the Tint section");
}

#[test]
fn a_tintable_placeable_s_colors_are_picked_on_its_visuals_page() {
    let user = mg_testkit::scratch_dir("ui-bp-chest-tint-user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    let mtr = "texture0 plc_rugdmtlbrk\nparameter float tdodTint 1.0 1.0 1.0 0.0\n";
    std::fs::write(user.join("override/plc_rugdmtlbrk.mtr"), mtr).unwrap();
    let Some((mut h, key)) =
        blueprint_harness_with("plc_chest1", "chest_tint", ResType::UTP, Some(user))
    else {
        return;
    };
    h.run();
    page(&mut h, "Visuals");
    h.run();
    assert!(h.query_by_label("Whole object").is_some(), "the Tint section");
    // (Its row, beside the texture replacements' list of the model's textures.)
    assert!(h.query_all_by_label("plc_rugdmtlbrk").count() >= 2, "the tintable material");
    let swatch = |h: &Harness<'_, Moonglow>, i: usize| {
        let wells: Vec<_> =
            h.get_all_by(|n| n.role() == egui::accesskit::Role::ColorWell).collect();
        wells[i].rect().center()
    };
    let pick = |h: &mut Harness<'_, Moonglow>, i: usize, color: &str| {
        h.hover_at(swatch(h, i));
        h.run();
        h.event(egui::Event::Paste(color.into()));
        h.run();
        h.hover_at(egui::pos2(1.0, 1.0));
        h.run();
    };
    let locals = |h: &mut Harness<'_, Moonglow>| -> Vec<(String, String)> {
        let root = field(h, &key);
        let text = |v: &mg_gff::Struct, l: &str| {
            String::from_utf8_lossy(v.string(l).unwrap()).into_owned()
        };
        root.list("VarTable")
            .unwrap_or(&[])
            .iter()
            .map(|v| (text(v, "Name"), text(v, "Value")))
            .collect()
    };
    pick(&mut h, 0, "#2a4d8f");
    assert_eq!(locals(&mut h), [("tdod_tint".to_string(), "#2a4d8f".to_string())]);
    pick(&mut h, 1, "255, 0, 0");
    assert_eq!(
        locals(&mut h),
        [
            ("tdod_tint".to_string(), "#2a4d8f".to_string()),
            ("tdod_tint_plc_rugdmtlbrk".to_string(), "#ff0000".to_string())
        ]
    );
    if std::env::var_os("MG_SHOT").is_some() {
        mg_testkit::gpu::hold();
        let dir = mg_testkit::scratch_dir("ui-tint-section");
        h.render().unwrap().save(dir.join("tint.png")).unwrap();
    }
    // The area view draws them: the material's own, after the object's.
    let chest = field(&mut h, &key);
    let game = h.state().game.clone().unwrap();
    let none = |_: ResRef| None;
    let shown = mg_preview::of_object(
        &game,
        mg_rules::ObjectKind::Placeable,
        &chest,
        &none,
        Default::default(),
    );
    let values = shown.unwrap().unwrap().base.material_values;
    let names: Vec<_> = values.iter().map(|v| v.material.as_deref()).collect();
    assert_eq!(names, [None, Some("plc_rugdmtlbrk")]);
    // Clear: the whole object's taken out.
    h.get_all_by_label("Clear").next().unwrap().click();
    h.run();
    assert_eq!(locals(&mut h), [("tdod_tint_plc_rugdmtlbrk".to_string(), "#ff0000".to_string())]);
    // The Variables window: a swatch for a color's variable, set or not.
    {
        use mg_ui::widgets::{FieldTarget, VarRow, VarTableEdit};
        let target = FieldTarget::new(key, mg_edit::GffPath::root(), "VarTable");
        let mut edit = VarTableEdit::new(target, &[]);
        edit.rows = vec![
            VarRow::new("tdod_tint", 3, ""),
            VarRow::new("x_note", 3, "#123456"),
            VarRow::new("x_word", 3, "hello"),
        ];
        h.state_mut().var_edit = Some(edit);
        h.run();
        let wells: Vec<_> =
            h.get_all_by(|n| n.role() == egui::accesskit::Role::ColorWell).collect();
        // (The window, not the page's tab of that name.)
        let window = (h.get_all_by_label("Variables").map(|n| n.rect()))
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .unwrap();
        let swatches: Vec<_> = wells
            .iter()
            .map(|w| w.rect().center())
            // (In the window's Value column: the Tint section's own lie
            // behind the window's left part.)
            .filter(|c| window.contains(*c) && c.x > window.center().x)
            .collect();
        // (Two of the Tint section's behind it, two of the window's: none
        // for a word.)
        assert_eq!(wells.len(), 4);
        drop(wells);
        let values = |h: &Harness<'_, Moonglow>| -> Vec<String> {
            h.state().var_edit.as_ref().unwrap().rows.iter().map(|r| r.value.clone()).collect()
        };
        h.hover_at(*swatches.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap());
        h.run();
        h.event(egui::Event::Paste("#2a4d8f".into()));
        h.run();
        assert_eq!(values(&h), ["#2a4d8f", "#123456", "hello"], "the empty tint's swatch sets it");
        h.get_all_by_label("Cancel").last().unwrap().click();
        h.run();
    }
    // A tdodTint stored in the shader parameters: said to be the
    // variables' to set.
    let said = "tdodTint is The Domains of Dread's tint";
    assert!(h.query_by_label_contains(said).is_none());
    let mut e = mg_gff::Struct::new(0);
    e.set("Material", mg_gff::Value::String(b"plc_rugdmtlbrk".to_vec()));
    e.set("Param", mg_gff::Value::String(b"tdodTint".to_vec()));
    e.set("Type", mg_gff::Value::Byte(2));
    let mut material = mg_gff::Struct::new(7);
    material.set("ShaderParams", mg_gff::Value::List(vec![e]));
    let stored = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Material".into(),
        value: Some(mg_gff::Value::Struct(material)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Store", vec![stored])));
    h.run();
    assert!(h.query_by_label_contains(said).is_some());
    // Static: said to draw as made.
    assert!(h.query_by_label_contains("draws a static placeable as made").is_none());
    let set = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Static".into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Static", vec![set])));
    h.run();
    assert!(h.query_by_label_contains("draws a static placeable as made").is_some());
}

#[test]
fn visuals_page_sets_replacements_and_misc_visuals() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_visuals", ResType::UTP) else {
        return;
    };
    h.run();
    page(&mut h, "Visuals");
    h.run();
    // A texture replacement, added from the empty row.
    type_into_hint(&mut h, "Texture", "plc_chest1");
    type_into_hint(&mut h, "Drawn as", "chrome1");
    h.get_all_by_label("Add").next().unwrap().click();
    h.run();
    let tex = |h: &mut Harness<'_, Moonglow>| -> Vec<(String, String)> {
        let root = field(h, &key);
        let list = root.child("TextureReplace").and_then(|s| s.list("TextureReplaceLi"));
        list.unwrap_or(&[])
            .iter()
            .map(|e| {
                let r = |l: &str| e.resref(l).unwrap().to_string();
                (r("OldTexture"), r("NewTexture"))
            })
            .collect()
    };
    assert_eq!(tex(&mut h), [("plc_chest1".to_string(), "chrome1".to_string())]);
    assert_eq!(field(&mut h, &key).child("TextureReplace").unwrap().id, 9, "the game's struct id");
    // The area view and model viewer draw it (a name with a picture:
    // one with none keeps the old texture, as the client does,
    // mg-preview's `a_rename_to_nothing_drawable_keeps_the_old_texture`).
    let chest = field(&mut h, &key);
    let game = h.state().game.as_deref().unwrap();
    let preview = mg_preview::replaced(game, mg_preview::placeable(game, &chest).unwrap(), &chest);
    assert_eq!(preview.base.replaced.get("plc_chest1").map(String::as_str), Some("chrome1"));
    // Reset: the field goes.
    h.get_all_by_label("Reset").next().unwrap().click();
    h.run();
    assert!(field(&mut h, &key).get("TextureReplace").is_none());
    // MiscVisuals: what shows, set apart from the game's choice; the other
    // fields are left to the game. (Under the model's textures, its
    // emitters' too: scrolled to.)
    h.get_by_label("As the game decides").scroll_to_me();
    h.run();
    h.get_by_label("As the game decides").click();
    h.run();
    h.get_by_label("Name with Tab").click();
    h.run();
    let misc = field(&mut h, &key).child("MiscVisuals").cloned().unwrap();
    assert_eq!(misc.integer("UiDiscoverMask"), Some(15 & !8));
    assert_eq!(misc.id, 8);
    assert!(misc.get("VisibleDistance").is_none());
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(
        field(&mut h, &key).child("MiscVisuals").unwrap().integer("UiDiscoverMask"),
        Some(15)
    );
}

/// A replacement: old, new, and whether the entry kept its extra field.
type Entry = (String, String, bool);

/// An object's replacements as the Visuals page writes them: its list's
/// entries (old, new) and the extra field a test puts on the list's
/// struct and on each entry.
fn replacements(
    h: &mut Harness<'_, Moonglow>,
    key: &ResKey,
    (outer, list, old, new): (&str, &str, &str, &str),
) -> Option<(Vec<Entry>, bool)> {
    let root = field(h, key);
    let s = root.child(outer)?;
    let items = s.list(list).unwrap_or(&[]);
    let pairs = items
        .iter()
        .map(|e| {
            let r = |l: &str| e.resref(l).map(|r| r.to_string()).unwrap_or_default();
            (r(old), r(new), e.get("MgKept").is_some())
        })
        .collect();
    Some((pairs, s.get("MgKept").is_some()))
}

const TEXTURES: (&str, &str, &str, &str) =
    ("TextureReplace", "TextureReplaceLi", "OldTexture", "NewTexture");

/// Puts a replacement list on the blueprint: one entry `old` → `new`, the
/// list's struct and the entry each with a field of their own (kept).
fn put_replacement(
    h: &mut Harness<'_, Moonglow>,
    key: ResKey,
    (outer, list, old_label, new_label): (&str, &str, &str, &str),
    id: u32,
    (old, new): (&str, &str),
) {
    use mg_gff::{Struct, Value};
    let mut e = Struct::new(0);
    e.set(old_label, Value::resref(ResRef::from_str(old).unwrap()));
    e.set(new_label, Value::resref(ResRef::from_str(new).unwrap()));
    e.set("MgKept", Value::Int(1));
    let mut s = Struct::new(id);
    s.set(list, Value::List(vec![e]));
    s.set("MgKept", Value::Int(1));
    let mut g = Gff::new(*b"UTP ");
    g.root = field(h, &key);
    g.root.set(outer, Value::Struct(s));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "replacement",
        vec![mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }],
    )));
    h.run();
}

/// GitHub issue 32: the Visuals page lists the textures of the object's
/// model, each with its picture. One picked in Select Texture (searched by
/// name, among the game's textures) is written as the game writes it:
/// after the entries there (one for a texture the model lacks, shown so
/// and kept, with the fields it has), and Reset takes each out again.
#[test]
fn visuals_page_picks_a_texture_in_the_gallery_and_resets_it() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_gallery", ResType::UTP) else {
        return;
    };
    h.run();
    let (own, pick) = {
        let chest = field(&mut h, &key);
        let game = h.state().game.as_deref().unwrap();
        let p = mg_preview::placeable(game, &chest).unwrap();
        let own = mg_preview::replaceable::textures(game, &p);
        // A texture of the game's to draw it with.
        let mut all = game.resman.list(ResType::DDS);
        all.sort();
        let pick = all
            .iter()
            .map(|r| r.to_lowercase().to_string())
            .find(|n| n.starts_with("plc_") && !own.iter().any(|t| t.name == *n))
            .expect("a placeable's texture");
        (own, pick)
    };
    let first = own.first().expect("the chest's model has textures");
    assert!(!first.plt);
    put_replacement(&mut h, key, TEXTURES, 9, ("mg_absent", "mg_other"));
    page(&mut h, "Visuals");
    h.run();
    // The model's textures, and the entry for one it lacks.
    for t in own.iter().map(|t| t.name.as_str()).chain(["mg_absent"]) {
        assert!(h.query_all_by_label(t).next().is_some(), "{t} is listed");
    }
    h.get_by_label("(not in the model)");
    // Select Texture for the model's first texture: its pictures made over
    // a few frames, found by its name, picked.
    h.get_all_by_label("Select Texture…").next().unwrap().click();
    settle(&mut h);
    h.get_by_label("Select Texture");
    let by_hint = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get(egui_kittest::kittest::by().predicate(by_hint)).click();
    settle(&mut h);
    h.get(egui_kittest::kittest::by().predicate(by_hint)).type_text(&pick);
    settle(&mut h);
    h.get_by_label(&pick).click();
    settle(&mut h);
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(h.query_by_label("Select Texture").is_none(), "closed");
    let (pairs, kept) = replacements(&mut h, &key, TEXTURES).unwrap();
    assert_eq!(
        pairs,
        [
            ("mg_absent".to_string(), "mg_other".to_string(), true),
            (first.name.clone(), pick.clone(), false),
        ]
    );
    assert!(kept, "the list's struct keeps its fields");
    assert_eq!(field(&mut h, &key).child("TextureReplace").unwrap().id, 9);
    // Opened again and cancelled: nothing changes.
    h.get_all_by_label("Select Texture…").next().unwrap().click();
    settle(&mut h);
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run();
    assert_eq!(replacements(&mut h, &key, TEXTURES).unwrap().0.len(), 2);
    // Opened and its page left: it closes (and lets go of its pictures,
    // which it kept until its OK or Cancel: the review's B26), and is not
    // there when the page is shown again.
    h.get_all_by_label("Select Texture…").next().unwrap().click();
    settle(&mut h);
    h.get_by_label("Select Texture");
    // (The page out of sight: the window's first page at the top, asked
    // for as Inventory… asks for its page, the picker over the list.)
    h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), "Basic");
    settle(&mut h);
    assert!(h.query_by_label("Visuals page").is_none(), "the Visuals page out of sight");
    assert!(h.query_by_label("Select Texture").is_none());
    page(&mut h, "Visuals");
    h.run();
    assert!(h.query_by_label("Select Texture").is_none(), "left with its page");
    // Reset, the model's texture's (first), then the other's.
    h.get_all_by_label("Reset").next().unwrap().click();
    h.run();
    let (pairs, _) = replacements(&mut h, &key, TEXTURES).unwrap();
    assert_eq!(pairs, [("mg_absent".to_string(), "mg_other".to_string(), true)]);
    h.get_all_by_label("Reset").next().unwrap().click();
    h.run();
    assert!(field(&mut h, &key).get("TextureReplace").is_none());
}

/// The Visuals page lists a mesh's bitmap and an emitter's texture, the
/// emitter's said so, but not the textures of a material the mesh is drawn
/// with (in the game, a replacement of them shows nothing: GitHub issue
/// 59); a texture whose name is longer than a resref is listed with why
/// nothing is offered for it.
#[test]
fn visuals_page_lists_emitters_and_long_names_but_not_materials() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut app = game_app(&root, None);
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let game = app.game.as_deref().unwrap();
    let chest = game.resman.get(&key).unwrap().into_owned();
    let model = {
        let g = Gff::read(&chest).unwrap();
        mg_preview::placeable(game, &g.root).unwrap().base.model
    };
    // The chest's model, the module's own: a mesh drawn with a material,
    // one with a long name, an emitter.
    let mesh = |name: &str, lines: &str| {
        format!(
            "node trimesh {name}\n  parent {model}\n{lines}verts 3\n    0 0 0\n    1 0 0\n    \
             0 1 0\ntverts 3\n    0 0 0\n    1 0 0\n    0 1 0\nfaces 1\n    0 1 2 1 0 1 2 \
             0\nendnode\n"
        )
    };
    let mdl = format!(
        "newmodel {model}\nsetsupermodel {model} NULL\nclassification character\n\
         beginmodelgeom {model}\nnode dummy {model}\n  parent NULL\nendnode\n{}{}\
         node emitter sparks\n  parent {model}\n  texture mg_spark\nendnode\n\
         endmodelgeom {model}\ndonemodel {model}\n",
        mesh("lid", "  bitmap mg_lid\n  materialname mg_lidmat\n"),
        mesh("base", "  bitmap mg_a_very_long_texture_name\n"),
    );
    let mut m = mg_module::Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    m.set(key, chest);
    m.set(ResKey::parse(&model, ResType::MDL).unwrap(), mdl.into_bytes());
    m.set(ResKey::parse("mg_lidmat", ResType::MTR).unwrap(), b"texture0 mg_lidwood\n".to_vec());
    let path = mg_testkit::scratch_dir("ui-visuals-kinds").join("kinds.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.blueprint_pages.insert((key, mg_edit::GffPath::root()), "Visuals");
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    let mut h = harness(app, 1000.0, 800.0);
    h.run_steps(3);
    for name in ["mg_lid", "mg_spark", "mg_a_very_long_texture_name"] {
        assert!(h.query_by_label(name).is_some(), "{name} is listed");
    }
    assert!(h.query_by_label("mg_lidwood").is_none(), "the material's texture is not listed");
    assert!(h.query_by_label("(material mg_lidmat)").is_none());
    assert!(h.query_by_label("(emitter)").is_some());
    assert!(h.query_by_label("(name too long)").is_some());
    let disabled =
        h.get_all_by_label("Select Texture…").filter(|b| b.accesskit_node().is_disabled()).count();
    assert_eq!(disabled, 1, "the long one's");
}

/// Select Texture leaves the interface's pictures (a portrait here) out,
/// unless asked for them.
#[test]
fn select_texture_leaves_the_interface_out() {
    let Some((mut h, _key)) = blueprint_harness("plc_chest1", "chest_interface", ResType::UTP)
    else {
        return;
    };
    h.run();
    page(&mut h, "Visuals");
    h.run();
    h.get_all_by_label("Select Texture…").next().unwrap().click();
    settle(&mut h);
    let by_hint = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get(egui_kittest::kittest::by().predicate(by_hint)).click();
    settle(&mut h);
    h.get(egui_kittest::kittest::by().predicate(by_hint)).type_text("po_hezrou_h");
    settle(&mut h);
    assert!(h.query_by_label("po_hezrou_h").is_none(), "a portrait, left out");
    let count = |h: &Harness<'_, Moonglow>| -> (usize, usize) {
        let label = (h.get_all_by_label_contains(" textures"))
            .filter_map(|n| n.accesskit_node().value())
            .find(|l| l.ends_with(" textures") && l.contains(" of "))
            .expect("how many are listed");
        let words: Vec<&str> = label.split_whitespace().collect();
        (words[0].parse().unwrap(), words[2].parse().unwrap())
    };
    let (none, models) = count(&h);
    assert_eq!(none, 0);
    h.get_by_label("Interface textures too").click();
    settle(&mut h);
    assert!(h.query_by_label("po_hezrou_h").is_some(), "listed when asked for");
    let (one, all) = count(&h);
    assert_eq!(one, 1);
    assert!(all > models + 5000, "{models} of the models', {all} in all");
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run();
}

/// GitHub issue 32: an animation replacement picked from the animations of
/// the object's model and its supermodels, after an entry for one the
/// model lacks (shown so, kept), and Reset.
#[test]
fn visuals_page_picks_an_animation_replacement_and_resets_it() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_anims", ResType::UTP) else {
        return;
    };
    h.run();
    let anims = {
        let chest = field(&mut h, &key);
        let game = h.state().game.as_deref().unwrap();
        let p = mg_preview::placeable(game, &chest).unwrap();
        mg_preview::replaceable::animations(game, &p)
    };
    assert!(anims.len() >= 2, "{anims:?}");
    put_replacement(&mut h, key, ANIMATIONS, 11, ("mg_gone", &anims[0]));
    page(&mut h, "Visuals");
    h.run();
    h.get_by_value("mg_gone (not in the model)");
    // A new one: the model's first animation played as its second.
    h.get_by_value("Choose an animation").click();
    h.run();
    h.get_all_by_label(&anims[0]).last().unwrap().click();
    h.run();
    h.get_by_value("Choose the one to play").click();
    h.run();
    h.get_all_by_label(&anims[1]).last().unwrap().click();
    h.run();
    h.get_all_by_label("Add").nth(1).unwrap().click();
    h.run();
    let (pairs, kept) = replacements(&mut h, &key, ANIMATIONS).unwrap();
    assert_eq!(
        pairs,
        [
            ("mg_gone".to_string(), anims[0].clone(), true),
            (anims[0].clone(), anims[1].clone(), false),
        ]
    );
    assert!(kept);
    assert_eq!(field(&mut h, &key).child("AnimationReplace").unwrap().id, 11);
    // Reset: the entry the model lacks, then the other.
    h.get_all_by_label("Reset").next().unwrap().click();
    h.run();
    let (pairs, _) = replacements(&mut h, &key, ANIMATIONS).unwrap();
    assert_eq!(pairs, [(anims[0].clone(), anims[1].clone(), false)]);
    h.get_all_by_label("Reset").next().unwrap().click();
    h.run();
    assert!(field(&mut h, &key).get("AnimationReplace").is_none());
}

/// A creature of body parts lists its parts' textures, mostly PLTs, which
/// the game replaces as any other (a creature's head drawn with the
/// texture picked: `batch6_replaced_textures` in `client_render.rs`):
/// each with Select Texture to pick one. Its animations are its
/// skeleton's and their supermodels'.
#[test]
fn visuals_page_lists_a_creature_s_plt_textures_with_a_gallery() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_vis", ResType::UTC) else {
        return;
    };
    h.run();
    // A human (appearance.2da row 6: a body of parts), wearing nothing:
    // its own parts, number 1.
    let mut g = Gff::new(*b"UTC ");
    g.root = field(&mut h, &key);
    g.root.set("Appearance_Type", mg_gff::Value::Word(6));
    g.root.set("Equip_ItemList", mg_gff::Value::List(Vec::new()));
    for part in [
        "Torso", "Pelvis", "Belt", "Neck", "LThigh", "RThigh", "LShin", "RShin", "LFoot", "LFArm",
        "RFArm", "LBicep", "RBicep", "LHand", "RHand",
    ] {
        g.root.set(&format!("BodyPart_{part}"), mg_gff::Value::Byte(1));
    }
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "human",
        vec![mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }],
    )));
    h.run();
    page(&mut h, "Visuals");
    h.run();
    let (textures, anims) = {
        let c = field(&mut h, &key);
        let game = h.state().game.as_deref().unwrap();
        let p = mg_preview::creature(game, &c, &|_| None).unwrap();
        let t = mg_preview::replaceable::textures(game, &p);
        (t, mg_preview::replaceable::animations(game, &p))
    };
    let plts = textures.iter().filter(|t| t.plt).count();
    assert!(textures.len() > 5 && plts * 2 > textures.len(), "{textures:?}");
    assert!(textures.iter().any(|t| t.name.contains("chest")), "{textures:?}");
    assert!(anims.len() > 50, "a skeleton's animations: {}", anims.len());
    for t in &textures {
        assert!(h.query_all_by_label(&t.name).next().is_some(), "{} is listed", t.name);
    }
    let buttons: Vec<bool> =
        h.get_all_by_label("Select Texture…").map(|b| b.accesskit_node().is_disabled()).collect();
    assert_eq!(buttons, vec![false; textures.len()], "a PLT has one to pick too");
}

/// A placed placeable's Properties have the same pickers: Reset on its
/// replacement edits the area's GIT entry.
#[test]
fn visuals_page_of_a_placed_placeable_lists_its_model_s_textures() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("placed-visuals") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let own = {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
        let chest = Gff::read(&data).unwrap().root;
        let p = mg_preview::placeable(game, &chest).unwrap();
        let own = mg_preview::replaceable::textures(game, &p);
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let mut item = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        let mut e = mg_gff::Struct::new(0);
        e.set("OldTexture", mg_gff::Value::resref(ResRef::from_str(&own[0].name).unwrap()));
        e.set("NewTexture", mg_gff::Value::resref(ResRef::from_str("mg_gold").unwrap()));
        let mut s = mg_gff::Struct::new(9);
        s.set("TextureReplaceLi", mg_gff::Value::List(vec![e]));
        item.set("TextureReplace", mg_gff::Value::Struct(s));
        let edit = mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
        let path = mg_edit::GffPath::root().item("Placeable List", 0);
        app.blueprint_pages.insert((git, path.clone()), "Visuals");
        app.actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
        (own, path)
    };
    let (own, path) = own;
    h.run_steps(4);
    // (A window clear of the area's own panes.)
    let at = h.state().dock.find_tab(&Tab::Instance { area, path }).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(20.0, 60.0)).set_size(egui::vec2(1000.0, 700.0));
    }
    h.run_steps(4);
    for t in &own {
        assert!(h.query_all_by_label(&t.name).next().is_some(), "{} is listed", t.name);
    }
    assert_eq!(h.query_all_by_label("Select Texture…").count(), own.len());
    let placed = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("Placeable List").unwrap()[0].clone()
    };
    assert!(placed(&mut h).get("TextureReplace").is_some());
    h.get_all_by_label("Reset").next().unwrap().click();
    h.run_steps(3);
    assert!(placed(&mut h).get("TextureReplace").is_none());
}

/// A placed placeable's tint picked on its Variables page (a builder's
/// report: dragged across the swatch's picker, the window froze at each
/// step, a command a step): while the picker is open the area view draws
/// the color being picked, no command made; as it closes, one command
/// sets it.
#[test]
fn a_tint_being_picked_is_drawn_and_set_once_as_the_picker_closes() {
    let Some((mut h, area)) = area_harness("tint-picking") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    place_tinted_chest(h.state_mut(), git);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Variables");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    h.run_steps(4);
    let at = h.state().dock.find_tab(&Tab::Instance { area, path: path.clone() }).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(20.0, 60.0)).set_size(egui::vec2(700.0, 500.0));
    }
    h.run_steps(4);
    let set = |h: &mut Harness<'_, Moonglow>| -> String {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = ws.doc(&git).unwrap().root.clone();
        let chest = path.get(&root).unwrap();
        String::from_utf8_lossy(chest.list("VarTable").unwrap()[0].string("Value").unwrap())
            .into_owned()
    };
    let depth = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().undo_depth();
    let white = vec![1.0, 1.0, 1.0, 1.0];
    assert_eq!(drawn_tint(&h, area), Some(white.clone()), "white, as set");
    let undo = depth(&h);
    let well =
        in_page(&h, "Variables").get_by(|n| n.role() == egui::accesskit::Role::ColorWell).rect();
    in_page(&h, "Variables").get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    drag_picker(&mut h, well, 0.0, 80.0);
    assert_eq!(depth(&h), undo, "no command while picked");
    assert_eq!(set(&mut h), "#ffffff", "not set yet");
    let picked = drawn_tint(&h, area).expect("drawn with a tint");
    assert_ne!(picked, white, "the color being picked, drawn");
    // Closed (a click away from it): set, one command, as drawn.
    click_away(&mut h, egui::pos2(900.0, 700.0));
    assert_eq!(depth(&h), undo + 1, "one command");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Edit variables"));
    assert_ne!(set(&mut h), "#ffffff");
    assert_eq!(drawn_tint(&h, area), Some(picked.clone()), "drawn as set");
    // The Visuals page's Tint section: the same, its whole object's swatch.
    page(&mut h, "Visuals");
    h.run_steps(3);
    let undo = depth(&h);
    let well = in_page(&h, "Visuals")
        .get_all_by(|n| n.role() == egui::accesskit::Role::ColorWell)
        .next()
        .unwrap();
    let well_rect = well.rect();
    well.click();
    h.run_steps(3);
    drag_picker(&mut h, well_rect, 80.0, 20.0);
    assert_eq!(depth(&h), undo, "no command while picked");
    let again = drawn_tint(&h, area).expect("drawn with a tint");
    assert_ne!(again, picked, "the Tint section's color being picked, drawn");
    click_away(&mut h, egui::pos2(900.0, 700.0));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tint"));
    assert_eq!(depth(&h), undo + 1, "one command");
    assert_eq!(drawn_tint(&h, area), Some(again), "drawn as set");
}

/// A placed placeable's tint set in the Variables window (the owner's
/// report: not drawn, even after OK): drawn while its swatch's picker is
/// open, as the page draws it, and as set once OK sets it; Cancel leaves
/// it as it was.
#[test]
fn a_tint_set_in_the_variables_window_is_drawn() {
    use mg_ui::widgets::{FieldTarget, VarTableEdit};
    let Some((mut h, area)) = area_harness("tint-window") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    place_tinted_chest(h.state_mut(), git);
    h.run_steps(4);
    let white = vec![1.0, 1.0, 1.0, 1.0];
    assert_eq!(drawn_tint(&h, area), Some(white.clone()));
    let open = |h: &mut Harness<'_, Moonglow>| {
        let list = {
            let ws = h.state_mut().ws.as_mut().unwrap();
            let root = ws.doc(&git).unwrap().root.clone();
            path.get(&root).unwrap().list("VarTable").unwrap().to_vec()
        };
        let target = FieldTarget::new(git, path.clone(), "VarTable");
        h.state_mut().var_edit = Some(VarTableEdit::new(target, &list));
        settle(h);
    };
    open(&mut h);
    let undo = h.state().ws.as_ref().unwrap().undo_depth();
    let well = h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).rect();
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    drag_picker(&mut h, well, 0.0, 80.0);
    let picked = drawn_tint(&h, area).expect("drawn with a tint");
    assert_ne!(picked, white, "drawn while picked");
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), undo, "nothing set yet");
    // The picker closed, then OK: set, and drawn as set.
    click_away(&mut h, egui::pos2(5.0, 5.0));
    h.get_all_by_label("OK").last().unwrap().click();
    h.run_steps(4);
    assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), undo + 1);
    assert_eq!(drawn_tint(&h, area), Some(picked.clone()), "drawn as set");
    // Picked again and canceled: as it was.
    open(&mut h);
    let well = h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).rect();
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    drag_picker(&mut h, well, 80.0, 10.0);
    assert_ne!(drawn_tint(&h, area), Some(picked.clone()));
    click_away(&mut h, egui::pos2(5.0, 5.0));
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run_steps(4);
    assert_eq!(drawn_tint(&h, area), Some(picked), "as it was");
}

/// The color picker's Hex field (the owner's ask): it shows the color as
/// #rrggbb, and a color typed there sets the picker (and so the tint
/// drawn), the command made as the picker closes.
#[test]
fn a_color_typed_into_the_picker_s_hex_field_is_taken() {
    let Some((mut h, area)) = area_harness("picker-hex") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let path = mg_edit::GffPath::root().item("Placeable List", 0);
    place_tinted_chest(h.state_mut(), git);
    h.state_mut().blueprint_pages.insert((git, path.clone()), "Variables");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    h.run_steps(4);
    let at = h.state().dock.find_tab(&Tab::Instance { area, path: path.clone() }).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(20.0, 60.0)).set_size(egui::vec2(700.0, 500.0));
    }
    settle(&mut h);
    in_page(&h, "Variables").get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    // (The row's own field shows it too: the picker's is the last.)
    let hex = |h: &Harness<'_, Moonglow>, v: &str| h.get_all_by_value(v).count();
    assert!(hex(&h, "#ffffff") >= 2, "the picker's field shows the color");
    h.get_all_by_value("#ffffff").rfind(in_popup).unwrap().click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("#ff0000".into()));
    h.run_steps(3);
    assert_eq!(drawn_tint(&h, area), Some(vec![1.0, 0.0, 0.0, 1.0]), "drawn as typed");
    click_away(&mut h, egui::pos2(900.0, 700.0));
    h.run_steps(3);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let root = ws.doc(&git).unwrap().root.clone();
    let var = &path.get(&root).unwrap().list("VarTable").unwrap()[0];
    assert_eq!(var.string("Value"), Some(&b"#ff0000"[..]));
}

#[test]
fn classes_page_sets_domains_and_associates() {
    let Some((mut h, key)) = blueprint_harness("nw_mumcleric", "cleric_copy", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Classes");
    h.run();
    let cleric = |h: &mut Harness<'_, Moonglow>| -> mg_gff::Struct {
        let root = field(h, &key);
        root.list("ClassList")
            .unwrap()
            .iter()
            .find(|c| c.integer("Class") == Some(2))
            .unwrap()
            .clone()
    };
    // The cleric's first domain, from domains.2da (the blueprint has none:
    // the game decides).
    assert_eq!(cleric(&mut h).integer("Domain1"), None);
    let animal = {
        let game = h.state().game.as_deref().unwrap();
        let t = game.table("domains").unwrap();
        game.string(mg_core::StrRef(t.get_int(1, "Name").unwrap() as u32)).unwrap()
    };
    let current = "Not set";
    h.get_all_by_value(current).next().expect("the domain picker").click();
    h.run();
    h.get_by_label(&animal).click();
    h.run();
    assert_eq!(cleric(&mut h).integer("Domain1"), Some(1));
    // A cleric has neither a familiar nor a companion: the game ignores
    // them, and the page says so.
    assert!(h.query_by_label_contains("a familiar only for a creature with an arcane").is_some());
    assert!(h.query_by_label_contains("companion only for a creature with a divine").is_some());
}

/// A cleric's two domains are on a row of their own under its class, so
/// in a narrow window both are in it (beside the class, the second sat at
/// the window's edge).
#[test]
fn a_cleric_s_domains_fit_a_narrow_window() {
    let Some((mut h, key)) = blueprint_harness("nw_mumcleric", "cleric_narrow", ResType::UTC)
    else {
        return;
    };
    h.run();
    page(&mut h, "Classes");
    h.run();
    let at = h.state().dock.find_tab(&Tab::Blueprint(key)).expect("its window");
    let window = h.state_mut().dock.get_window_state_mut(at.surface).expect("a window");
    window.set_position(egui::pos2(20.0, 60.0)).set_size(egui::vec2(480.0, 600.0));
    h.run_steps(3);
    let right = label_node(&h, "Domains").rect().left() + 470.0;
    let pickers: Vec<egui::Rect> = h.get_all_by_value("Not set").map(|n| n.rect()).collect();
    assert!(pickers.len() >= 2, "both domains");
    let domain_row = label_node(&h, "Domains").rect().center().y;
    let domains: Vec<_> =
        pickers.iter().filter(|r| (r.center().y - domain_row).abs() < 4.0).collect();
    assert_eq!(domains.len(), 2, "both on the Domains row");
    for r in domains {
        assert!(r.right() <= right, "{r:?} in the window (right edge {right})");
    }
}

/// A weapon's parts are chosen from pictures of the part alone: the
/// icon's texture is the whole weapon's size (256 points for a great
/// sword), and three lists of those were more than a window.
#[test]
fn a_weapon_s_parts_are_pictured_alone() {
    let Some((mut h, key)) = blueprint_harness("nw_wswgs001", "sword_copy", ResType::UTI) else {
        return;
    };
    settle(&mut h);
    page(&mut h, "Appearance");
    for part in ["Top", "Middle", "Bottom"] {
        let size = h.get_by_label(&format!("{part} 12")).rect().size();
        assert!(size.y <= 96.0 && size.x <= 64.0, "{part}: {size:?}");
    }
    // A click on one chooses it.
    h.get_by_label("Middle 21").click();
    // (Settled, not run: the part chosen has the pictures made again.)
    settle(&mut h);
    assert_eq!(field(&mut h, &key).integer("ModelPart2"), Some(21));
}

/// A creature's Race lists the racial types that have a name, as Aurora
/// does: not `DELETED` and the like (rows with a label and no name, as
/// CEP's `CEP_RESERVED` are).
#[test]
fn a_creature_s_races_are_those_with_a_name() {
    let Some((mut h, _key)) = blueprint_harness("nw_chicken", "race_list", ResType::UTC) else {
        return;
    };
    h.run();
    h.get_by_value("Animal").click();
    h.run();
    assert!(h.query_by_label("Human").is_some(), "the races are listed");
    assert!(h.query_by_label("Elf").is_some());
    assert!(h.query_by_label("DELETED").is_none(), "a row without a name is not");
    assert!(h.query_by_label("INVALID_RACE").is_none());
}

#[test]
fn item_editor_adds_properties_and_keeps_the_cost() {
    let Some((mut h, key)) = blueprint_harness("nw_wswls001", "sword_copy", ResType::UTI) else {
        return;
    };
    let cost_of = |h: &mut Harness<'_, Moonglow>| {
        let s = field(h, &key);
        let value = mg_rules::ItemValue::from_gff(&s);
        let game = h.state().game.as_deref().unwrap();
        (s.integer("Cost"), Some(i64::from(game.item_cost(&value))))
    };
    h.run();
    page(&mut h, "Properties");
    h.run();
    let before = field(&mut h, &key).list("PropertiesList").map_or(0, <[_]>::len);
    // Far down the list: scrolled to first.
    h.get_by_label("Enhancement Bonus").scroll_to_me();
    h.run();
    h.get_by_label("Enhancement Bonus").click();
    h.run();
    in_page(&h, "Properties").get_by_label("Add").click();
    h.run();
    let props = field(&mut h, &key).list("PropertiesList").unwrap().to_vec();
    assert_eq!(props.len(), before + 1);
    assert_eq!(props.last().unwrap().integer("PropertyName"), Some(6));
    // The stored cost follows the properties.
    let (stored, computed) = cost_of(&mut h);
    assert_eq!(stored, computed);
    let plus_one = stored;
    // The new property is selected: its value, +1, becomes +3.
    // (Under the lists: scrolled to, above the window's OK and Cancel.)
    h.get_by_value("+1").scroll_to_me();
    h.run();
    h.get_by_value("+1").click();
    h.run();
    h.get_by_label("+3").click();
    h.run();
    assert_eq!(
        field(&mut h, &key).list("PropertiesList").unwrap().last().unwrap().integer("CostValue"),
        Some(3)
    );
    let (stored, computed) = cost_of(&mut h);
    assert_eq!(stored, computed);
    assert!(stored > plus_one);
    // One undo takes back the value and its cost.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(cost_of(&mut h).0, plus_one);
    // Search: the kinds and choices that have every word typed, opened
    // out (a builder: Cast Spell alone has hundreds).
    let count = |h: &Harness<'_, Moonglow>, label: &str| h.query_all_by_label(label).count();
    let before = count(&h, "Enhancement Bonus");
    assert!(before >= 1);
    // (Back up the page, to the search field.)
    let search =
        |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Search properties");
    h.get(egui_kittest::kittest::by().predicate(search)).scroll_to_me();
    h.run();
    type_into_hint(&mut h, "Search properties", "cast fireball");
    h.run_steps(2);
    assert_eq!(count(&h, "Cast Spell"), 1);
    assert_eq!(count(&h, "Enhancement Bonus"), before - 1, "not among those found");
    assert!(h.query_all_by_label_contains("Fireball").next().is_some(), "its choices show");
    assert!(h.query_all_by_label_contains("Magic Missile").next().is_none());
    h.get_all_by_value("cast fireball").next().unwrap().type_text(" zzz");
    h.run_steps(2);
    h.get_by_label("No property has that.");
}

/// A property's Parameter 1 lists its table's rows in the table's order,
/// as Aurora's Select Property Parameters does (iprp_damagetype's
/// Bludgeoning, Piercing, Slashing, Magical, Acid...: captured 2026-10-30),
/// where it went by name; the Available Properties list a kind's choices
/// by name, as Aurora's tree does, where they went in the table's order.
#[test]
fn a_property_s_parameters_are_in_the_table_s_order() {
    let Some((mut h, _key)) = blueprint_harness("nw_wswls001", "sword_params", ResType::UTI) else {
        return;
    };
    h.run();
    page(&mut h, "Properties");
    h.run();
    let name = "Damage Bonus vs. Specific Alignment";
    h.get_by_label(name).scroll_to_me();
    h.run();
    h.get_by_label(name).click();
    h.run();
    // Its choices by name, as Aurora's tree has them (the table begins
    // with Lawful Good).
    let at =
        |h: &Harness<'_, Moonglow>, label: &str| h.query_by_label(label).map(|n| n.rect().top());
    let (chaotic, lawful) = (at(&h, "Chaotic Evil"), at(&h, "Lawful Good"));
    assert!(chaotic.is_some() && chaotic < lawful, "by name: {chaotic:?} {lawful:?}");
    h.get_by_label("Chaotic Evil").click();
    h.run();
    in_page(&h, "Properties").get_by_label("Add").click();
    h.run();
    // The new property selected: its parameter, the table's first row.
    h.get_by_value("Bludgeoning").scroll_to_me();
    h.run();
    h.get_by_value("Bludgeoning").click();
    h.run();
    let at = |label: &str| h.query_by_label(label).map(|n| n.rect().top());
    let (piercing, acid) = (at("Piercing"), at("Acid"));
    assert!(piercing.is_some() && acid.is_some(), "the list open: {piercing:?} {acid:?}");
    assert!(piercing < acid, "Piercing (row 1) before Acid (row 6): {piercing:?} {acid:?}");
}

/// The Great Constitution feats' hit points, which the game leaves out of
/// those a creature starts with (`engine_saves.rs`), are kept in its
/// current hit points: given with the feats; a creature without them, or
/// wounded below its base, is left as it is.
#[test]
fn great_constitution_s_hit_points_are_kept_in_the_current_ones() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_great", ResType::UTC) else {
        return;
    };
    h.run();
    let set = |h: &mut Harness<'_, Moonglow>, label: &str, value: mg_gff::Value| {
        let edit = mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: label.into(),
            value: Some(value),
        };
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Set", vec![edit])));
        h.run_steps(3);
    };
    let hit_points = |h: &mut Harness<'_, Moonglow>| {
        let s = field(h, &key);
        (s.integer("HitPoints").unwrap(), s.integer("CurrentHitPoints").unwrap())
    };
    let s = field(&mut h, &key);
    let level: i64 =
        s.list("ClassList").unwrap().iter().filter_map(|c| c.integer("ClassLevel")).sum();
    let (base, current) = hit_points(&mut h);
    assert_eq!(current, base, "as Aurora writes it");
    let mut feats = s.list("FeatList").unwrap().to_vec();
    let without = feats.clone();
    // (Two points of Constitution: a modifier one higher whatever the
    // score's parity.)
    for feat in [774, 775] {
        let mut f = mg_gff::Struct::new(1);
        f.set("Feat", mg_gff::Value::Word(feat));
        feats.push(f);
    }
    set(&mut h, "FeatList", mg_gff::Value::List(feats.clone()));
    assert_eq!(hit_points(&mut h), (base, base + level), "the feats' hit points");
    // (Without them, a creature's current hit points are its own.)
    set(&mut h, "FeatList", mg_gff::Value::List(without));
    assert_eq!(hit_points(&mut h), (base, base + level), "left as they were");
    set(&mut h, "CurrentHitPoints", mg_gff::Value::Short(1));
    set(&mut h, "FeatList", mg_gff::Value::List(feats));
    assert_eq!(hit_points(&mut h), (base, 1), "a wounded creature stays wounded");
}

#[test]
fn creature_editor_levels_and_aligns() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_copy", ResType::UTC) else {
        return;
    };
    let max_hp = |h: &mut Harness<'_, Moonglow>| {
        let s = field(h, &key);
        let sheet = mg_rules::CreatureSheet::from_gff(&s);
        let game = h.state().game.as_deref().unwrap();
        (s.integer("MaxHitPoints"), i64::from(game.creature_stats(&sheet).max_hit_points))
    };
    h.run();
    page(&mut h, "Classes");
    h.run();
    // A second class: one more level, so more hit points from Constitution,
    // stored with the class in one undo step.
    let (before, _) = max_hp(&mut h);
    h.get_by_label("Add Class").click();
    h.run();
    assert_eq!(field(&mut h, &key).list("ClassList").unwrap().len(), 2);
    let (stored, computed) = max_hp(&mut h);
    assert_eq!(stored, Some(computed));
    assert_ne!(stored, before);
    // So is the challenge rating, recalculated as Aurora does on OK.
    let s = field(&mut h, &key);
    let game = h.state().game.as_deref().unwrap();
    let item = |r: ResRef| {
        let data = game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?;
        Gff::read(&data).ok().map(|g| g.root)
    };
    let mut sheet = mg_rules::CreatureSheet::from_gff(&s);
    sheet.gear_value = game.gear_value(&s, &item);
    assert!(sheet.gear_value > 0, "the bandit's gear");
    assert_eq!(s.float("ChallengeRating"), Some(game.challenge(&sheet).rating));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(field(&mut h, &key).list("ClassList").unwrap().len(), 1);
    assert_eq!(max_hp(&mut h).0, before);
    // An alignment preset sets both axes.
    h.get_by_value("Chaotic Neutral").click();
    h.run();
    h.get_by_label("Lawful Good").click();
    h.run();
    let s = field(&mut h, &key);
    assert_eq!((s.integer("GoodEvil"), s.integer("LawfulChaotic")), (Some(100), Some(100)));
}

#[test]
fn creature_editor_lists() {
    let Some((mut h, key)) = blueprint_harness("db_tanarukk_do", "sorc_copy", ResType::UTC) else {
        return;
    };
    let count =
        |h: &mut Harness<'_, Moonglow>, list: &str| field(h, &key).list(list).map_or(0, <[_]>::len);
    h.run();
    // A feat.
    page(&mut h, "Feats");
    h.run();
    // Alertness is feat 0; the checkbox toggles it.
    let has_alertness = |h: &mut Harness<'_, Moonglow>| {
        field(h, &key).list("FeatList").unwrap().iter().any(|f| f.integer("Feat") == Some(0))
    };
    let had = has_alertness(&mut h);
    type_into_hint(&mut h, "Find", "Alertness");
    // (Its checkbox, the first of that name; one it has is listed beside
    // the feats too, under Assigned.)
    assert_eq!(h.query_all_by_label("Alertness").count(), 1 + usize::from(had));
    h.get_all_by_label("Alertness").next().unwrap().click();
    h.run();
    assert_eq!(has_alertness(&mut h), !had);
    assert_eq!(h.query_all_by_label("Alertness").count(), 1 + usize::from(!had));
    h.get_by_label("Assigned");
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
    h.run();
    assert_eq!(known(&mut h), before + 1);
    // A special ability.
    page(&mut h, "Special Abilities");
    h.run();
    let specials = count(&mut h, "SpecAbilityList");
    type_into_hint(&mut h, "Find", "Fireball");
    h.get_all_by_label("Fireball").next().unwrap().click();
    settle(&mut h);
    assert_eq!(count(&mut h, "SpecAbilityList"), specials + 1);
    // Ready as added (the game reads the flags as yes or no: the one
    // switch); switched off, its uses are spent.
    let flags = |h: &mut Harness<'_, Moonglow>| {
        let list = field(h, &key).list("SpecAbilityList").unwrap().to_vec();
        list.last().unwrap().integer("SpellFlags")
    };
    assert_eq!(flags(&mut h), Some(1));
    assert!(h.query_by_label("Unlimited").is_none() && h.query_by_label("Spontaneous").is_none());
    let ready = egui_kittest::kittest::by().role(egui::accesskit::Role::CheckBox);
    in_page(&h, "Special Abilities").query_all(ready.clone()).last().unwrap().click();
    h.run();
    assert_eq!(flags(&mut h), Some(0));
    in_page(&h, "Special Abilities").query_all(ready).last().unwrap().click();
    h.run();
    assert_eq!(flags(&mut h), Some(1));
    // Armor, chosen in the palette, equipped in the armor slot (the second).
    page(&mut h, "Inventory");
    h.run();
    type_into_hint(&mut h, "Find", "nw_aarcl001");
    h.get_by_label("Leather Armor").click();
    h.run();
    // (The Equip under the palette comes first, then each slot's.)
    h.get_all_by_label("Equip").nth(2).unwrap().click();
    h.run();
    let worn = |h: &mut Harness<'_, Moonglow>, slot: u32| {
        let equipped = field(h, &key).list("Equip_ItemList").unwrap().to_vec();
        equipped.iter().find(|s| s.id == slot).map(|s| s.resref("EquippedRes").unwrap().to_string())
    };
    let packed = |h: &mut Harness<'_, Moonglow>| {
        let items = field(h, &key).list("ItemList").unwrap_or(&[]).to_vec();
        items.iter().map(|s| s.resref("InventoryRes").unwrap().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(worn(&mut h, 2).as_deref(), Some("nw_aarcl001"));
    // To Backpack, on the equipped item selected: unequipped and packed, in
    // one step.
    let had = packed(&mut h).len();
    h.get_all_by_label("Leather Armor").last().unwrap().click();
    h.run();
    h.get_by_label("To Backpack").click();
    h.run();
    assert_eq!(worn(&mut h, 2), None);
    assert_eq!(packed(&mut h).last().map(String::as_str), Some("nw_aarcl001"));
    assert_eq!(packed(&mut h).len(), had + 1);
    // The Equip under the palette puts the chosen item in the first free
    // slot it goes in: the armor's, again.
    h.get_all_by_label("Equip").next().unwrap().click();
    h.run();
    assert_eq!(worn(&mut h, 2).as_deref(), Some("nw_aarcl001"), "in the armor slot");
    // Taken, a second can't be equipped: said in the log, nothing changed.
    let said = h.state().log.entries.len();
    h.get_all_by_label("Equip").next().unwrap().click();
    h.run();
    assert!(h.state().log.entries[said..].iter().any(|e| e.1.contains("is taken")));

    // Dragged and dropped. Where things are: the palette's row is the
    // topmost "Leather Armor" left of the equipment, the armor slot's name the rightmost
    // "Armor", the backpack's rows those under its heading.
    let drag = |h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2| {
        h.hover_at(from);
        h.run_steps(1);
        press(h, from, true, egui::Modifiers::NONE);
        h.run_steps(1);
        for k in 1..=5 {
            h.hover_at(from + (to - from) * (k as f32 / 5.0));
            h.run_steps(1);
        }
        press(h, to, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    let places = |h: &Harness<'_, Moonglow>| {
        let rects = |label: &str| -> Vec<egui::Rect> {
            h.get_all_by_label(label).map(|n| n.rect()).collect()
        };
        let slot = rects("Armor").into_iter().max_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
        let heading = h.get_by_label("Backpack").rect();
        let armors = rects("Leather Armor");
        // (The palette's row: left of the equipment, above what it says of
        // the item chosen.)
        let palette = armors
            .iter()
            .copied()
            .filter(|r| r.right() < slot.left())
            .min_by(|a, b| a.top().total_cmp(&b.top()))
            .unwrap();
        // (Its name, right of its icon.)
        let worn = armors
            .iter()
            .copied()
            .filter(|r| r.left() > slot.left() && (r.center().y - slot.center().y).abs() < 12.0)
            .max_by(|a, b| a.left().total_cmp(&b.left()));
        // (Their names, wider than their icons.)
        let packed: Vec<egui::Rect> = armors
            .iter()
            .copied()
            .filter(|r| r.top() > heading.bottom() && r.width() > 80.0)
            .collect();
        (slot, heading, palette, worn, packed)
    };
    // (A window tall enough to show the equipment and the backpack under it.)
    h.set_size(egui::vec2(1000.0, 1600.0));
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::ToggleMaximize(Tab::Blueprint(key)));
    h.run_steps(10);
    // The equipped armor, onto the backpack: off, and packed.
    let had = packed(&mut h).len();
    let (_, heading, _, on, _) = places(&h);
    let backpack = heading.left_bottom() + egui::vec2(80.0, 40.0);
    drag(&mut h, on.expect("the armor worn").center(), backpack);
    assert_eq!(worn(&mut h, 2), None, "dragged off");
    assert_eq!(packed(&mut h).len(), had + 1);
    // A backpack row, onto the armor slot: worn again, out of the backpack.
    let (slot, _, _, _, rows) = places(&h);
    let row = rows.iter().copied().max_by(|a, b| a.width().total_cmp(&b.width())).unwrap();
    drag(&mut h, row.center(), slot.center());
    assert_eq!(worn(&mut h, 2).as_deref(), Some("nw_aarcl001"), "dropped on its slot");
    assert_eq!(packed(&mut h).len(), had);
    // The palette's row, onto the backpack: one more in it.
    let (_, heading, palette, _, _) = places(&h);
    drag(&mut h, palette.center(), heading.left_bottom() + egui::vec2(80.0, 40.0));
    assert_eq!(packed(&mut h).len(), had + 1, "added from the palette");
    // And onto a slot it doesn't go in (the helmet's): refused, in the log.
    let (_, _, palette, _, _) = places(&h);
    let helmet = h
        .get_all_by_label("Helmet")
        .map(|n| n.rect())
        .max_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap();
    let said = h.state().log.entries.len();
    drag(&mut h, palette.center(), helmet.center());
    assert_eq!(worn(&mut h, 1), None);
    assert!(h.state().log.entries[said..].iter().any(|e| e.1.contains("does not go in that slot")));
}

#[test]
fn store_wizard_makes_aurora_s_store() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = game_harness("store") else { return };
    h.state_mut().blueprint_wizard =
        Some(mg_ui::blueprint_wizard::BlueprintWizard::new(BlueprintKind::Store));
    h.run();
    h.get_by_label("Merchants").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    // The suggested name follows the category.
    assert!(h.query_all_by_value("Merchants 001").next().is_some());
    h.get_by_label("Finish").click();
    h.run();
    let made = module_gff(&mut h, "merchants001", ResType::UTM).expect("the store");
    let r = ResRef::from_str("merchants001").unwrap();
    assert_eq!(made, mg_module::blueprints::store(r, "Merchants 001", 5));
    assert!(h.state().blueprint_wizard.is_none());
}

/// Northwind's freeze: every name in a category with an `&` (the standard
/// placeable palette's "Parks & Nature", "Containers & Switches"...)
/// becomes `blueprint001`, so once one was made, the wizard looked for a
/// free name for ever on reaching Assign Palette Category.
#[test]
fn placeable_wizard_names_a_second_blueprint_in_a_category_with_an_ampersand() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = game_harness("placeable-ampersand") else { return };
    for made in ["blueprint001", "blueprint002"] {
        h.state_mut().blueprint_wizard =
            Some(mg_ui::blueprint_wizard::BlueprintWizard::new(BlueprintKind::Placeable));
        h.run();
        h.get_by_label("Parks & Nature").click();
        h.run();
        h.get_by_label("Next >").click();
        h.run();
        assert!(h.query_all_by_value("Parks & Nature 001").next().is_some());
        h.get_by_label("Finish").click();
        h.run();
        assert!(h.state().blueprint_wizard.is_none());
        let g = module_gff(&mut h, made, ResType::UTP).expect("the placeable");
        assert_eq!(g.root.integer("PaletteID"), Some(11), "{made}");
    }
}

#[test]
fn sound_wizard_steps_through_timing_positioning_and_waves() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = game_harness("sound") else { return };
    h.state_mut().blueprint_wizard =
        Some(mg_ui::blueprint_wizard::BlueprintWizard::new(BlueprintKind::Sound));
    h.run();
    h.get_by_label("Civilization").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_by_label("Seamlessly looping").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    // Random positions are for single shots only.
    assert!(h.get_by_label("Random Positional").accesskit_node().is_disabled());
    h.get_by_label("Positional").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_by_label("Add Sounds…").click();
    h.run();
    h.state_mut().picker.as_mut().unwrap().filter = "al_cv_firecamp1".into();
    h.run();
    h.get_all_by_label_contains("al_cv_firecamp1").next().unwrap().click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_by_label("Finish").click();
    h.run();
    let made = module_gff(&mut h, "civilization001", ResType::UTS).expect("the sound");
    let r = ResRef::from_str("civilization001").unwrap();
    let fire = ResRef::from_str("al_cv_firecamp1").unwrap();
    let expected = mg_module::blueprints::sound(
        r,
        "Civilization 001",
        13,
        mg_module::blueprints::SoundStyle::LoopingPositional,
        &[fire],
    );
    assert_eq!(made, expected);
    // Its properties open, as Aurora's Sound Wizard does by default.
    let key = ResKey::parse("civilization001", ResType::UTS).unwrap();
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_some());
    // Made at Finish, it stays when that window is cancelled, as Aurora's
    // wizard's blueprint does (captured, `edit-copy-cancel/`), where Edit
    // Copy's copy is taken back.
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_none());
    assert!(module_gff(&mut h, "civilization001", ResType::UTS).is_some(), "kept");
}

#[test]
fn item_wizard_makes_a_weapon_with_its_cost() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = game_harness("item") else { return };
    h.state_mut().blueprint_wizard =
        Some(mg_ui::blueprint_wizard::BlueprintWizard::new(BlueprintKind::Item));
    h.run();
    h.get_by_label("Bastard Sword").scroll_to_me();
    h.run();
    h.get_by_label("Bastard Sword").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    type_into_hint(&mut h, "Name", "Wizard Sword");
    // Enter is Next, and only Next: it went on and finished at once, in
    // category 0, with the page before the last's Enter.
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(module_gff(&mut h, "wizardsword", ResType::UTI).is_none(), "not finished yet");
    assert!(h.state().blueprint_wizard.is_some());
    for branch in ["Weapons", "Bladed"] {
        h.get_by_label(branch).click();
        h.run();
    }
    h.get_by_label("Bastard Swords").click();
    h.run();
    h.get_by_label("Finish").click();
    h.run();
    let made = module_gff(&mut h, "wizardsword", ResType::UTI).expect("the item");
    assert_eq!(made.root.integer("BaseItem"), Some(3));
    assert_eq!(made.root.integer("Cost"), Some(70));
    assert_eq!(made.root.integer("PaletteID"), Some(33));

    // A second of the same name, with a ResRef and Tag of the builder's
    // own; the ResRef the module has already is refused.
    h.state_mut().blueprint_wizard =
        Some(mg_ui::blueprint_wizard::BlueprintWizard::new(BlueprintKind::Item));
    h.run();
    h.get_by_label("Bastard Sword").scroll_to_me();
    h.run();
    h.get_by_label("Bastard Sword").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    type_into_hint(&mut h, "Name", "Wizard Sword");
    h.state_mut().blueprint_wizard.as_mut().unwrap().resref = "wizardsword".into();
    h.run();
    assert!(h.query_by_label_contains("has a wizardsword.uti already").is_some());
    let w = h.state_mut().blueprint_wizard.as_mut().unwrap();
    (w.resref, w.tag) = ("it_sword_ws2".into(), "IT_WS_TWO".into());
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    // (The categories stay open from the first time.)
    for branch in ["Weapons", "Bladed"] {
        if h.query_by_label("Bastard Swords").is_none() {
            h.get_by_label(branch).click();
            h.run();
        }
    }
    h.get_by_label("Bastard Swords").click();
    h.run();
    h.get_by_label("Finish").click();
    h.run();
    let second = module_gff(&mut h, "it_sword_ws2", ResType::UTI).expect("the second item");
    assert_eq!(second.root.string("Tag"), Some(&b"IT_WS_TWO"[..]));
    assert_eq!(
        second.root.resref("TemplateResRef").map(|r| r.to_string()).as_deref(),
        Some("it_sword_ws2")
    );
}

/// The Item Wizard's Magical, as Aurora's: ticked, the item level and
/// quality are chosen before going on, and the item gets random
/// properties its base item can have, the same for the same seed, and
/// is written unidentified. A torch can't be made magical.
#[test]
fn item_wizard_makes_a_magical_item_of_a_level_and_quality() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = game_harness("item-magic") else { return };
    let make = |h: &mut Harness<'_, Moonglow>, base: &str, name: &str| {
        let mut w = mg_ui::blueprint_wizard::BlueprintWizard::new(BlueprintKind::Item);
        w.seed = 7;
        h.state_mut().blueprint_wizard = Some(w);
        h.run();
        h.get_by_label(base).scroll_to_me();
        h.run();
        h.get_by_label(base).click();
        h.run();
        h.get_by_label("Next >").click();
        h.run();
        type_into_hint(h, "Name", name);
    };
    make(&mut h, "Longsword", "Magic Sword");
    // The level and quality wait for Magical; with it, Next waits for
    // them.
    assert!(h.get_by_label("Godly").accesskit_node().is_disabled());
    h.get_by_label("Magical").click();
    h.run();
    assert!(!h.get_by_label("Godly").accesskit_node().is_disabled());
    assert!(h.get_by_label("Next >").accesskit_node().is_disabled());
    h.get_by_label("16-20").click();
    h.run();
    assert!(h.get_by_label("Next >").accesskit_node().is_disabled());
    h.get_by_label("Godly").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_by_label("Plot Item").click();
    h.run();
    h.get_by_label("Finish").click();
    h.run();
    let made = module_gff(&mut h, "magicsword", ResType::UTI).expect("the item");
    let game = h.state().game.clone().unwrap();
    let props: Vec<mg_rules::ItemProperty> = made
        .root
        .list("PropertiesList")
        .unwrap()
        .iter()
        .map(mg_rules::ItemProperty::from_gff)
        .collect();
    assert!(!props.is_empty());
    let available = game.available_properties(1);
    assert!(props.iter().all(|p| available.iter().any(|a| a.row == p.property)), "{props:?}");
    // 16-20, Godly: a longsword's first property is of the melee
    // table's top tier.
    let melee = game.table("itmwizmelee").unwrap();
    let first = props[0];
    let top = (0..melee.len()).any(|r| {
        melee.get_int(r, "Value") == Some(8)
            && melee.get_int(r, "Prop") == Some(first.property.into())
            && melee.get_int(r, "CostVal").unwrap_or(0) == i32::from(first.cost_value)
    });
    assert!(top, "{first:?}");
    assert_eq!(made.root.integer("Identified"), Some(0));
    let cost = game.item_cost(&mg_rules::ItemValue::from_gff(&made.root));
    assert_eq!(made.root.integer("Cost"), Some(cost.into()));
    assert!(cost > 30000, "a magical sword's cost: {cost}");
    // The same seed, the same properties.
    let plain = mg_module::blueprints::item(&game, ResRef::from_str("x").unwrap(), "X", 1, 0);
    let mut again = plain.clone();
    let m = mg_rules::item_wizard::Magical { level: 3, quality: 3, seed: 7 };
    mg_module::blueprints::make_magical(&game, &mut again, m);
    assert_eq!(again.root.list("PropertiesList"), made.root.list("PropertiesList"));

    // A torch: no Magical.
    make(&mut h, "Torch", "Plain Torch");
    assert!(h.get_by_label("Magical").accesskit_node().is_disabled());
    // Gauntlets: Magical, as Aurora offers it, and made unidentified with
    // no properties, as Aurora makes them.
    make(&mut h, "Gauntlet", "Magic Gauntlets");
    assert!(!h.get_by_label("Magical").accesskit_node().is_disabled());
    h.get_by_label("Magical").click();
    h.run();
    h.get_by_label("1-5").click();
    h.run();
    h.get_by_label("Low").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_by_label("Plot Item").click();
    h.run();
    h.get_by_label("Finish").click();
    h.run();
    let made = module_gff(&mut h, "magicgauntlets", ResType::UTI).expect("the gauntlets");
    assert_eq!(made.root.integer("Identified"), Some(0));
    assert!(made.root.list("PropertiesList").is_none_or(<[_]>::is_empty));
}

#[test]
fn several_blueprints_are_edited_together() {
    use mg_edit::{Command, Edit};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-edit-together");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("plc_chest1", ResType::UTP).unwrap()).unwrap();
    let keys: Vec<ResKey> =
        ["mg_box_a", "mg_box_b"].iter().map(|n| ResKey::parse(n, ResType::UTP).unwrap()).collect();
    let edits = keys
        .iter()
        .map(|k| {
            let mut g = base.clone();
            g.root.set("TemplateResRef", mg_gff::Value::resref(k.resref));
            Edit::SetResource { key: *k, data: Some(g.to_bytes().unwrap()) }
        })
        .collect();
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = "mg_box".into();
    let mut h = harness(app, 1000.0, 800.0);
    h.run();
    let name = {
        let game = h.state().game.as_deref().unwrap();
        mg_module::palette::blueprint_name(
            mg_module::palette::BlueprintKind::Placeable,
            &base.root,
            game,
        )
    };
    let buttons: Vec<_> = h.get_all_by_label(&name).collect();
    assert_eq!(buttons.len(), 2);
    buttons[0].click();
    h.run();
    h.get_all_by_label(&name).nth(1).unwrap().click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    h.get_all_by_label(&name).next().unwrap().click_secondary();
    h.run();
    h.get_by_label("Edit 2 Together").click();
    h.run();
    assert!(h.state().dock.find_tab(&Tab::Blueprints(keys.clone())).is_some());
    assert!(h.query_by_label("Generate UUID").is_none(), "no shared ID");
    // Lists are edited on each too: the Inventory page is offered
    // (`lists_together.rs`).
    assert!(h.query_by_label_contains("at a time").is_none());
    assert!(h.query_by_label("Inventory").is_some());
    h.get_by_label("Plot").click();
    h.run();
    for k in &keys {
        assert_eq!(field(&mut h, k).integer("Plot"), Some(1), "{k}");
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Plot"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    for k in &keys {
        assert_eq!(field(&mut h, k).integer("Plot"), Some(0), "{k}");
    }
}

/// Blueprints edited together mark each field where they differ with
/// "≠", whatever kind of field it is: a name (in several languages), an
/// appearance, hit points, a conversation, a flag, the variables, a memo.
/// Alike, none is marked.
#[test]
fn fields_that_differ_among_blueprints_edited_together_are_marked() {
    use mg_edit::{Command, Edit};
    use mg_gff::Value;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-mixed-marks");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("plc_chest1", ResType::UTP).unwrap()).unwrap();
    let keys: Vec<ResKey> =
        ["mg_box_a", "mg_box_b"].iter().map(|n| ResKey::parse(n, ResType::UTP).unwrap()).collect();
    let mut other = base.clone();
    let name = mg_core::LocString::from_text(Language::ENGLISH, Gender::Male, "Another Box");
    other.root.set("LocName", Value::LocString(name));
    other.root.set("Appearance", Value::Dword(8));
    other.root.set("HP", Value::Short(99));
    other.root.set("Conversation", Value::resref(ResRef::from_str("mg_talk").unwrap()));
    other.root.set("Interruptable", Value::Byte(1));
    other.root.set("Comment", Value::String(b"the other one".to_vec()));
    let mut var = mg_gff::Struct::new(0);
    var.set("Name", Value::String(b"nMine".to_vec()));
    var.set("Type", Value::Dword(1));
    var.set("Value", Value::Int(1));
    other.root.set("VarTable", Value::List(vec![var]));
    let mut misc = mg_gff::Struct::new(8);
    misc.set("MouseCursor", Value::Int(25));
    other.root.set("MiscVisuals", Value::Struct(misc));
    let set = |k: ResKey, g: &Gff| Edit::SetResource { key: k, data: Some(g.to_bytes().unwrap()) };
    let edits = vec![set(keys[0], &base), set(keys[1], &other)];
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprints(keys.clone())));
    let mut h = harness(app, 1000.0, 800.0);
    h.run();
    let marks = |h: &mut Harness<'_, Moonglow>, page: &'static str| {
        h.state_mut().blueprint_pages.insert((keys[0], mg_edit::GffPath::root()), page);
        h.run();
        h.query_all_by_value("mixed").count()
    };
    assert_eq!(marks(&mut h, "Basic"), 3, "the name, the appearance, the hit points");
    // The mark says what it means.
    h.get_all_by_value("mixed").next().unwrap().hover();
    h.run();
    assert!(h.query_by_label_contains("Values differ (showing the first, editing all)").is_some());
    assert_eq!(marks(&mut h, "Advanced"), 3, "the conversation, No Interrupt, the variables");
    assert_eq!(marks(&mut h, "Comments"), 1);
    assert_eq!(marks(&mut h, "Visuals"), 1, "the mouse cursor");
    // A visual set on both: each keeps its other visuals (the second its
    // cursor).
    h.get_by_label("As the game decides").scroll_to_me();
    h.run();
    h.get_by_label("As the game decides").click();
    h.run();
    for k in &keys {
        let misc = field(&mut h, k).child("MiscVisuals").cloned().unwrap();
        assert!(misc.integer("UiDiscoverMask").is_some_and(|m| m >= 0), "{k}");
    }
    let second = field(&mut h, &keys[1]).child("MiscVisuals").cloned().unwrap();
    assert_eq!(second.integer("MouseCursor"), Some(25), "its own cursor kept");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    // Alike: none.
    h.state_mut()
        .ws
        .as_mut()
        .unwrap()
        .apply(Command::new("alike", vec![set(keys[1], &base)]))
        .unwrap();
    for page in ["Basic", "Advanced", "Comments"] {
        assert_eq!(marks(&mut h, page), 0, "{page}");
    }
}

/// Every Properties window has a Variables page (Carcerian's ask on
/// Discord: variables are edited all the time, and the Variables… button
/// is on the Advanced page): the Variables window's list in place, set as
/// the window's other fields are, once a field typed in is let go, one
/// step of Undo; Undo shows it as it was. The Advanced page keeps its
/// button.
#[test]
fn the_variables_page_edits_them_in_place() {
    let Some((mut h, key)) = blueprint_harness("nw_waypoint001", "wp_vars_page", ResType::UTW)
    else {
        return;
    };
    let vars = |h: &mut Harness<'_, Moonglow>| -> Vec<(String, Option<i64>)> {
        (field(h, &key).list("VarTable").map(<[_]>::to_vec).unwrap_or_default())
            .iter()
            .map(|v| {
                (
                    String::from_utf8_lossy(v.string("Name").unwrap()).into_owned(),
                    v.integer("Value"),
                )
            })
            .collect()
    };
    h.run();
    page(&mut h, "Advanced");
    h.run();
    h.get_by_label("Variables (0)…");
    page(&mut h, "Variables");
    h.run();
    h.get_by_label("Add").click();
    h.run();
    // (The row's name, then its value: the last two fields.)
    let field_from_end = |h: &Harness<'_, Moonglow>, back: usize| {
        let all: Vec<_> = h
            .get_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
            .collect();
        all[all.len() - back].click();
    };
    field_from_end(&h, 2);
    h.run();
    h.event(egui::Event::Text("MG_LOOT".into()));
    h.run();
    assert!(vars(&mut h).is_empty(), "not set while typed in");
    field_from_end(&h, 1);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("7".into()));
    h.run();
    // Let go: set, one step.
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(vars(&mut h), [("MG_LOOT".to_string(), Some(7))]);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Edit variables"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(4);
    assert!(vars(&mut h).is_empty());
    assert!(h.query_by_label("Delete").is_none(), "the page shows it as it is");
}

/// A row added and not yet named (not set: it has no name) was kept
/// after its page was left, and shown again, to be set, when the page
/// was next opened (the review of November 2026, S12): a page not drawn
/// (out of sight on the window's one scroll) is forgotten, and shows the
/// list as stored.
#[test]
fn the_variables_page_forgets_what_was_not_set_once_it_is_left() {
    let Some((mut h, key)) = blueprint_harness("nw_waypoint001", "wp_vars_left", ResType::UTW)
    else {
        return;
    };
    h.run();
    page(&mut h, "Variables");
    h.get_by_label("Add").click();
    h.run_steps(3);
    assert!(h.query_by_label("Delete").is_some(), "a row, not yet named");
    // (Out of sight, the last page at the top: not drawn.)
    page(&mut h, "Comments");
    h.run_steps(3);
    assert!(h.query_by_label("Variables page").is_none(), "the Variables page out of sight");
    page(&mut h, "Variables");
    h.run_steps(3);
    assert!(h.query_by_label("Delete").is_none(), "the list as stored: no row");
    assert!(field(&mut h, &key).list("VarTable").is_none_or(<[_]>::is_empty));
}

#[test]
fn variable_sets_are_saved_and_added_elsewhere() {
    let Some((mut h, key)) = blueprint_harness("nw_waypoint001", "waypoint_vars", ResType::UTW)
    else {
        return;
    };
    let sets = mg_testkit::scratch_dir("ui-var-sets").join("sets");
    h.state_mut().var_set_dir = Some(sets.clone());
    h.run();
    page(&mut h, "Advanced");
    h.run();
    h.get_by_label("Variables (0)…").click();
    h.run();
    // Two variables, kept as a set.
    {
        let edit = h.state_mut().var_edit.as_mut().expect("the Variables window");
        edit.rows.push(mg_ui::widgets::VarRow::new("MG_LOOT", 1, "3"));
        edit.rows.push(mg_ui::widgets::VarRow::new("MG_SAY", 3, "Hail"));
    }
    h.run();
    h.get_all_by_label("Save Set…").last().unwrap().click();
    h.run();
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("Loot");
    h.run();
    apart(&h, "Save").click();
    h.run();
    assert!(sets.join("Loot.vars.json").is_file());
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run();
    assert!(field(&mut h, &key).list("VarTable").is_none_or(|l| l.is_empty()), "not applied");
    // Added to the variables (one already named MG_LOOT takes its value).
    h.get_by_label("Variables (0)…").click();
    h.run();
    h.state_mut()
        .var_edit
        .as_mut()
        .unwrap()
        .rows
        .push(mg_ui::widgets::VarRow::new("MG_LOOT", 1, "9"));
    h.run();
    h.get_all_by_label("Add Set").last().unwrap().click();
    h.run();
    h.get_by_label("Loot").click();
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    let vars: Vec<(String, Option<i64>)> = field(&mut h, &key)
        .list("VarTable")
        .unwrap()
        .iter()
        .map(|v| {
            (String::from_utf8_lossy(v.string("Name").unwrap()).into_owned(), v.integer("Value"))
        })
        .collect();
    assert_eq!(vars, [("MG_LOOT".to_string(), Some(3)), ("MG_SAY".to_string(), None)]);
}

/// Add Set's menu manages the saved sets (renamed, deleted and put back,
/// their folder opened) and saves and adds sets in files anywhere.
#[test]
fn variable_sets_are_managed_and_kept_in_files_of_ones_choosing() {
    use mg_ui::widgets::VarRow;
    let Some((mut h, _)) = blueprint_harness("nw_waypoint001", "waypoint_sets", ResType::UTW)
    else {
        return;
    };
    let scratch = mg_testkit::scratch_dir("ui-var-sets-manage");
    let sets = scratch.join("sets");
    mg_ui::var_sets::save(&sets, "Loot", &[VarRow::new("MG_LOOT", 1, "3")]).unwrap();
    mg_ui::var_sets::save(&sets, "Doors", &[VarRow::new("MG_LOCKED", 1, "1")]).unwrap();
    // (A file edited by hand that isn't a set.)
    std::fs::write(sets.join("Broken.vars.json"), "{ \"variables\": [").unwrap();
    h.state_mut().var_set_dir = Some(sets.clone());
    h.run();
    page(&mut h, "Advanced");
    h.run();
    h.get_by_label("Variables (0)…").click();
    h.run();
    // The menu: the sets, then what is done with sets.
    h.get_all_by_label("Add Set").last().unwrap().click();
    h.run();
    let items = menu_items(&h, "Open Sets Folder");
    for label in ["Doors", "Loot", "Add from File…", "Manage Sets…", "Open Sets Folder"] {
        assert!(items.iter().any(|i| i == label), "{label} in {items:?}");
    }
    // The one that isn't a set is said so, and can't be added; what a set
    // holds is its tip.
    assert!(h.get_by_label("Broken (not a set)").accesskit_node().is_disabled());
    h.get_by_label("Loot").hover();
    h.run();
    assert!(h.query_by_label("MG_LOOT (int) = 3").is_some(), "Loot's tip");
    h.get_all_by_label("Manage Sets…").last().unwrap().click();
    h.run();
    assert!(h.query_by_label("Add from File…").is_none(), "the menu closed");
    assert!(h.query_by_label_contains(&sets.display().to_string()).is_some(), "the folder");
    // There too; deleted (it is a file all the same), the rest as they were.
    h.get_by_label("Broken (not a set)");
    h.get_all_by_label("Delete").next().unwrap().click();
    h.run();
    assert_eq!(mg_ui::var_sets::list(Some(&sets)), ["Doors", "Loot"]);
    h.get_by_label("Dismiss").click();
    h.run();
    // Rename… Loot (the second): refused over Doors and a name that isn't
    // a file's, then renamed.
    h.get_all_by_label("Rename…").nth(1).unwrap().click();
    h.run();
    let renaming = |h: &mut Harness<'_, Moonglow>, to: &str| {
        let w = h.state_mut().var_edit.as_mut().unwrap().sets.as_mut().unwrap();
        assert_eq!(w.renaming.as_ref().map(|(n, _)| n.as_str()), Some("Loot"));
        w.renaming = Some(("Loot".into(), to.into()));
    };
    renaming(&mut h, "doors");
    h.run();
    assert!(h.query_by_label("Another set has that name").is_some());
    assert!(h.get_by_label("Rename").accesskit_node().is_disabled());
    renaming(&mut h, "../Loot");
    h.run();
    assert!(h.query_by_label_contains("Letters, digits").is_some());
    assert!(h.get_by_label("Rename").accesskit_node().is_disabled());
    renaming(&mut h, "Treasure");
    h.run();
    h.get_by_label("Rename").click();
    h.run();
    assert_eq!(mg_ui::var_sets::list(Some(&sets)), ["Doors", "Treasure"]);
    // Deleted, and put back.
    h.get_all_by_label("Delete").next().unwrap().click();
    h.run();
    assert_eq!(mg_ui::var_sets::list(Some(&sets)), ["Treasure"]);
    h.get_by_label("Undo Delete").click();
    h.run();
    assert_eq!(mg_ui::var_sets::list(Some(&sets)), ["Doors", "Treasure"]);
    assert_eq!(mg_ui::var_sets::load(&sets, "Doors").unwrap()[0].name, "MG_LOCKED");
    h.get_all_by_label("Close").last().unwrap().click();
    h.run();
    assert!(h.state().var_edit.as_ref().unwrap().sets.is_none(), "closed");
    // Escape closes the Variable Sets window alone, in front of Variables.
    h.get_all_by_label("Add Set").last().unwrap().click();
    h.run();
    h.get_all_by_label("Manage Sets…").last().unwrap().click();
    h.run();
    assert!(h.state().var_edit.as_ref().unwrap().sets.is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    let edit = h.state().var_edit.as_ref().expect("Variables stays open");
    assert!(edit.sets.is_none(), "Escape closed Variable Sets");
    // Save to File…: where the dialog says.
    h.state_mut().var_edit.as_mut().unwrap().rows.push(VarRow::new("MG_LOOT", 1, "9"));
    h.run();
    let file = scratch.join("elsewhere").join("chest.vars.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    h.state_mut().dialogs =
        Box::new(mg_ui::NoDialogs { save: vec![file.clone()], ..Default::default() });
    h.get_all_by_label("Save to File…").last().unwrap().click();
    h.run();
    let saved = mg_ui::var_sets::load_file(&file).unwrap();
    assert_eq!(
        saved.iter().map(|r| (r.name.as_str(), r.value.as_str())).collect::<Vec<_>>(),
        [("MG_LOOT", "9")]
    );
    // Add from File…: merged as Add Set does, several files at once (a
    // later one's variable of a name taking its value).
    std::fs::write(
        &file,
        "{\"variables\": [{\"name\": \"MG_LOOT\", \"type\": \"int\", \"value\": 5}, \
         {\"name\": \"MG_SAY\", \"type\": \"string\", \"value\": \"Hail\"}]}",
    )
    .unwrap();
    let other = scratch.join("elsewhere").join("more.vars.json");
    std::fs::write(
        &other,
        "{\"variables\": [{\"name\": \"MG_SAY\", \"type\": \"string\", \"value\": \"Begone\"}, \
         {\"name\": \"MG_RATE\", \"type\": \"float\", \"value\": 0.5}]}",
    )
    .unwrap();
    let many = vec![vec![file, other]];
    h.state_mut().dialogs = Box::new(mg_ui::NoDialogs { open_many: many, ..Default::default() });
    h.get_all_by_label("Add Set").last().unwrap().click();
    h.run();
    h.get_by_label("Add from File…").click();
    h.run();
    let rows = &h.state().var_edit.as_ref().unwrap().rows;
    assert_eq!(
        rows.iter().map(|r| (r.name.as_str(), r.kind, r.value.as_str())).collect::<Vec<_>>(),
        [("MG_LOOT", 1, "5"), ("MG_SAY", 3, "Begone"), ("MG_RATE", 2, "0.5")]
    );
    // Open Sets Folder makes the folder when it isn't there yet.
    let fresh = scratch.join("fresh");
    h.state_mut().var_set_dir = Some(fresh.clone());
    h.get_all_by_label("Add Set").last().unwrap().click();
    h.run();
    h.get_by_label("Open Sets Folder").click();
    h.run();
    assert!(fresh.is_dir());
}

/// The builder's request, for variables too: one object's variables
/// copied (Copy Set, as a variable set file's text) and pasted in
/// another's Variables window (Paste Set), merged as Add Set merges a
/// saved set (one of the same name taking its type and value), written
/// by OK as one step; text that isn't a set logged and nothing changed;
/// and with no variables, Copy Set can't be pressed.
#[test]
fn variable_sets_are_copied_and_pasted_without_saving_one() {
    use mg_ui::widgets::{FieldTarget, VarRow, VarTableEdit};
    let dir = mg_testkit::scratch_dir("ui-var-sets-copy");
    let path = sample_module(&dir);
    let git = ResKey::parse("start", ResType::GIT).unwrap();
    {
        let mut m = Module::open(&path).unwrap();
        let mut g = Gff::new(*b"GIT ");
        let two = vec![mg_gff::Struct::new(9), mg_gff::Struct::new(9)];
        g.root.set("Placeable List", mg_gff::Value::List(two));
        m.set_gff(git, &g).unwrap();
        m.save().unwrap();
    }
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let placeable = |i| mg_edit::GffPath::root().item("Placeable List", i);
    let open = |h: &mut Harness<'_, Moonglow>, i, rows: Vec<VarRow>| {
        let mut edit = VarTableEdit::new(FieldTarget::new(git, placeable(i), "VarTable"), &[]);
        edit.rows = rows;
        h.state_mut().var_edit = Some(edit);
        h.run();
    };
    let mut h = harness(app, 1000.0, 700.0);
    h.run();
    // Nothing to copy yet.
    open(&mut h, 0, Vec::new());
    assert!(h.get_by_label("Copy Set").accesskit_node().is_disabled());
    // The first placeable's, copied.
    let rows = vec![VarRow::new("MG_LOOT", 1, "3"), VarRow::new("MG_SAY", 3, "Hail")];
    open(&mut h, 0, rows);
    h.get_by_label("Copy Set").click();
    h.step();
    let text = h.output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    });
    let text = text.expect("the variables copied");
    let set = mg_ui::var_sets::from_text(&text).unwrap();
    assert_eq!(
        set.iter().map(|r| (r.name.as_str(), r.kind, r.value.as_str())).collect::<Vec<_>>(),
        [("MG_LOOT", 1, "3"), ("MG_SAY", 3, "Hail")]
    );
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run();
    assert!(h.state().var_edit.is_none());
    // Pasted in the second's, whose MG_LOOT takes the set's value.
    open(&mut h, 1, vec![VarRow::new("MG_LOOT", 1, "9"), VarRow::new("MG_KEEP", 2, "0.5")]);
    let paste = |h: &mut Harness<'_, Moonglow>, text: &str| {
        h.get_by_label("Paste Set").click();
        h.step();
        let asked = (h.output().viewport_output.get(&egui::ViewportId::ROOT))
            .is_some_and(|v| v.commands.contains(&egui::ViewportCommand::RequestPaste));
        assert!(asked, "Paste Set asks for the clipboard");
        h.event(egui::Event::Paste(text.into()));
        h.step();
        h.run();
    };
    let shown = |h: &Harness<'_, Moonglow>| {
        let rows = &h.state().var_edit.as_ref().unwrap().rows;
        rows.iter().map(|r| (r.name.clone(), r.kind, r.value.clone())).collect::<Vec<_>>()
    };
    let merged = vec![
        ("MG_LOOT".to_string(), 1, "3".to_string()),
        ("MG_KEEP".to_string(), 2, "0.5".to_string()),
        ("MG_SAY".to_string(), 3, "Hail".to_string()),
    ];
    paste(&mut h, &text);
    assert_eq!(shown(&h), merged);
    // Not a set: said so, nothing changed.
    paste(&mut h, "MG_LOOT = 3");
    assert_eq!(shown(&h), merged);
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(
        log.iter().any(|l| l.contains("Paste Set") && l.contains("doesn't hold a variable set")),
        "{log:?}"
    );
    // OK writes them, one step of Undo.
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    let vars = |h: &mut Harness<'_, Moonglow>, i| {
        let g = h.state_mut().ws.as_mut().unwrap().doc(&git).unwrap().clone();
        let list = placeable(i).get(&g.root).and_then(|s| s.list("VarTable")).unwrap_or(&[]);
        list.iter()
            .map(|v| String::from_utf8_lossy(v.string("Name").unwrap()).into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(vars(&mut h, 1), ["MG_LOOT", "MG_KEEP", "MG_SAY"]);
    assert!(vars(&mut h, 0).is_empty(), "the first kept its own");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(vars(&mut h, 1).is_empty());
}

#[test]
fn script_sets_save_and_load() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_scripts", ResType::UTC)
    else {
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-script-set");
    let path = dir.join("bandit.ini");
    h.run();
    page(&mut h, "Scripts");
    h.run();
    // Saved in Aurora's layout: [ResRefs], Aurora's event names.
    let spawn = field(&mut h, &key).resref("ScriptSpawn").unwrap();
    h.state_mut().dialogs =
        Box::new(mg_ui::NoDialogs { save: vec![path.clone()], ..Default::default() });
    h.get_by_label("Save Script Set").click();
    h.run();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("[ResRefs]\r\nOnBlocked="), "{text}");
    assert!(text.contains(&format!("OnSpawn={spawn}\r\n")), "{text}");
    assert!(text.contains("OnSpellCast="), "Aurora's name for OnSpellCastAt: {text}");
    // A set that names only OnSpawn: loading it sets OnSpawn and clears
    // the others, in one undoable step.
    std::fs::write(&path, "[ResRefs]\r\nOnSpawn=mg_spawn\r\n").unwrap();
    h.state_mut().dialogs = Box::new(mg_ui::NoDialogs { open: vec![path], ..Default::default() });
    h.get_by_label("Load Script Set").click();
    h.run();
    let s = field(&mut h, &key);
    assert_eq!(s.resref("ScriptSpawn"), Some(ResRef::from_str("mg_spawn").unwrap()));
    assert_eq!(s.resref("ScriptHeartbeat"), Some(ResRef::EMPTY));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(field(&mut h, &key).resref("ScriptSpawn"), Some(spawn));
}

/// The spells.2da row whose label is `label`.
fn spell_row(h: &Harness<'_, Moonglow>, label: &str) -> i64 {
    let game = h.state().game.clone().unwrap();
    let t = game.table("spells").unwrap();
    (0..t.len()).find(|&r| t.get(r, "Label") == Some(label)).unwrap() as i64
}

/// A cleric's spell list `list`: (Spell, SpellMetaMagic, SpellFlags) of each.
fn spell_list(h: &mut Harness<'_, Moonglow>, key: &ResKey, list: &str) -> Vec<(i64, i64, i64)> {
    let classes = field(h, key).list("ClassList").unwrap().to_vec();
    let n = |s: &mg_gff::Struct, l: &str| s.integer(l).unwrap_or(-1);
    // (The cleric's: the mummy is undead first.)
    let cleric = classes.iter().find(|c| c.integer("Class") == Some(2)).unwrap();
    cleric
        .list(list)
        .unwrap_or(&[])
        .iter()
        .map(|s| (n(s, "Spell"), n(s, "SpellMetaMagic"), n(s, "SpellFlags")))
        .collect()
}

/// A cleric's Spells page, laid out as the Feats page: a click on a spell
/// of those to choose from prepares one more of it, each row of those
/// prepared has its count, with arrows, and Remove takes it away; the other
/// entries stay as they were, a metamagic one too. One change each.
#[test]
fn the_spells_page_prepares_spells_beside_those_to_choose_from() {
    use mg_gff::Value;
    let Some((mut h, key)) = blueprint_harness("nw_mumcleric", "cleric_spells", ResType::UTC)
    else {
        return;
    };
    h.run();
    // An Empowered Bless among the level 3 spells (as Aurora writes a spell
    // prepared with metamagic: at its level raised by it).
    let bless = spell_row(&h, "Bless");
    let path = mg_edit::GffPath::root().item("ClassList", 1);
    let mut empowered = mg_gff::Struct::new(3);
    empowered.set("Spell", Value::Word(bless as u16));
    empowered.set("SpellMetaMagic", Value::Byte(1));
    empowered.set("SpellFlags", Value::Byte(1));
    let at = spell_list(&mut h, &key, "MemorizedList3").len();
    let edit = mg_edit::Edit::insert_item(key, path, "MemorizedList3", at, empowered);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("meta", vec![edit])));
    h.run();
    page(&mut h, "Spells");
    h.run();
    let level1 = spell_list(&mut h, &key, "MemorizedList1");
    let level3 = spell_list(&mut h, &key, "MemorizedList3");
    // Bane, which the cleric hasn't prepared: one at level 1, at the end.
    let bane = spell_row(&h, "Bane");
    h.get_by_label("Bane").click();
    h.run();
    let mut more = level1.clone();
    more.push((bane, 0, 1));
    assert_eq!(spell_list(&mut h, &key, "MemorizedList1"), more);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(spell_list(&mut h, &key, "MemorizedList1"), level1);
    // The Empowered Bless is shown, and Remove takes it alone away (its
    // own, named with it, on its row).
    let shown = h.get_by_label("Bless (Empower Spell)").rect();
    let x = h.get_by_label("Remove Bless (Empower Spell)");
    assert!((x.rect().center().y - shown.center().y).abs() < 4.0, "on its row");
    x.click();
    h.run();
    let without: Vec<_> = level3.iter().copied().filter(|e| *e != (bless, 1, 1)).collect();
    assert_eq!(spell_list(&mut h, &key, "MemorizedList3"), without);
    assert_eq!(spell_list(&mut h, &key, "MemorizedList1"), level1, "the others as they were");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(spell_list(&mut h, &key, "MemorizedList3"), level3);
    // Light's count: its arrow up prepares one more, a copy of it.
    let light = spell_row(&h, "Light");
    let level0 = spell_list(&mut h, &key, "MemorizedList0");
    let lights = level0.iter().filter(|e| e.0 == light).count();
    let row = h.get_all_by_label("Light").last().expect("Light among those prepared").rect();
    // (The upper of the two at the field's end, M4's U10, named with it.)
    let up = h.get_by_label("Light prepared: One More").rect();
    assert!((up.center().y - row.center().y).abs() < 8.0, "on its row");
    let up = up.center();
    h.hover_at(up);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: up,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    let after = spell_list(&mut h, &key, "MemorizedList0");
    assert_eq!(after.iter().filter(|e| e.0 == light).count(), lights + 1);
    assert_eq!(after.len(), level0.len() + 1);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(spell_list(&mut h, &key, "MemorizedList0"), level0);
    // How many the cleric may have of each level, as Aurora counts them.
    assert!(h.query_by_label_contains("Level 1: ").is_some());
}

/// Aurora's Meta-Magic: the metamagic feats the creature has, and with one
/// chosen, a spell is prepared with it at its casting level (Bless, level
/// 1, Empowered: level 3), its count is of those, and it is listed as
/// Aurora's summary names it.
#[test]
fn the_spells_page_prepares_with_the_metamagic_chosen() {
    use mg_gff::Value;
    let Some((mut h, key)) = blueprint_harness("nw_mumcleric", "cleric_meta", ResType::UTC) else {
        return;
    };
    h.run();
    // Empower Spell (feat.2da 11).
    let mut feat = mg_gff::Struct::new(1);
    feat.set("Feat", Value::Word(11));
    let feats = field(&mut h, &key).list("FeatList").map_or(0, <[_]>::len);
    let edit = mg_edit::Edit::insert_item(key, mg_edit::GffPath::root(), "FeatList", feats, feat);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("feat", vec![edit])));
    h.run();
    page(&mut h, "Spells");
    h.run();
    // The Meta-Magic list (showing None).
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    h.query_all(combo)
        .find(|n| n.accesskit_node().value() == Some("None".into()))
        .expect("the Meta-Magic list")
        .click();
    h.run();
    h.get_by_label("Empower Spell").click();
    h.run();
    let bless = spell_row(&h, "Bless");
    let level3 = spell_list(&mut h, &key, "MemorizedList3");
    let level1 = spell_list(&mut h, &key, "MemorizedList1");
    // (Those to choose from come first.)
    h.get_all_by_label("Bless").next().expect("Bless to choose").click();
    h.run();
    let mut more = level3.clone();
    more.push((bless, 1, 1));
    assert_eq!(spell_list(&mut h, &key, "MemorizedList3"), more);
    assert_eq!(spell_list(&mut h, &key, "MemorizedList1"), level1);
    assert!(h.query_by_label("Bless (Empower Spell)").is_some());
    assert!(h.query_by_label("Bless  ×1").is_some(), "the count is of the Empowered ones");
}

/// A sorcerer's known spells: ticked among those to choose from, listed
/// by level beside them, Remove to forget one.
#[test]
fn the_spells_page_ticks_known_spells() {
    let Some((mut h, key)) = blueprint_harness("db_tanarukk_do", "sorc_known", ResType::UTC) else {
        return;
    };
    let known = |h: &mut Harness<'_, Moonglow>, l: usize| -> Vec<i64> {
        let classes = field(h, &key).list("ClassList").unwrap().to_vec();
        let sorcerer = classes.iter().find(|c| c.integer("Class") == Some(9)).unwrap().clone();
        let list = sorcerer.list(&format!("KnownList{l}")).unwrap_or(&[]).to_vec();
        list.iter().filter_map(|s| s.integer("Spell")).collect()
    };
    h.run();
    page(&mut h, "Spells");
    h.run();
    let acid_splash = spell_row(&h, "Acid_Splash");
    let was = known(&mut h, 0);
    assert!(!was.contains(&acid_splash));
    h.get_by_label("Acid Splash").click();
    h.run();
    let mut more = was.clone();
    more.push(acid_splash);
    assert_eq!(known(&mut h, 0), more);
    // Listed beside, where its Remove forgets it (named with it, on its
    // row).
    let shown = h.get_all_by_label("Acid Splash").last().unwrap().rect();
    let x = h.get_by_label("Remove Acid Splash");
    assert!((x.rect().center().y - shown.center().y).abs() < 4.0, "on its row");
    x.click();
    h.run();
    assert_eq!(known(&mut h, 0), was);
}

#[test]
fn class_spell_lists_save_clear_and_load() {
    let Some((mut h, key)) = blueprint_harness("db_tanarukk_do", "sorc_lists", ResType::UTC) else {
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-spell-list");
    let path = dir.join("sorcerer.ini");
    let known = |h: &mut Harness<'_, Moonglow>| -> Vec<Vec<i64>> {
        let classes = field(h, &key).list("ClassList").unwrap().to_vec();
        let sorcerer = classes.iter().find(|c| c.integer("Class") == Some(9)).unwrap().clone();
        (0..=9)
            .map(|l| {
                sorcerer
                    .list(&format!("KnownList{l}"))
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|s| s.integer("Spell"))
                    .collect()
            })
            .collect()
    };
    h.run();
    page(&mut h, "Spells");
    h.run();
    let before = known(&mut h);
    assert!(before.iter().any(|l| !l.is_empty()), "the sorcerer knows spells");
    h.state_mut().dialogs =
        Box::new(mg_ui::NoDialogs { save: vec![path.clone()], ..Default::default() });
    h.get_by_label("Save Class Spell List…").click();
    h.run();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("[Spells9]\r\nSpell000="), "{text}");
    h.get_by_label("Clear Class Spell List").click();
    h.run();
    assert!(known(&mut h).iter().all(Vec::is_empty));
    h.state_mut().dialogs = Box::new(mg_ui::NoDialogs { open: vec![path], ..Default::default() });
    h.get_by_label("Load Class Spell List…").click();
    h.run();
    assert_eq!(known(&mut h), before, "each spell back at its level");
}

#[test]
fn setup_store_makes_the_conversation_script_and_store() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let game = game_data(&root);
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Shop", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    // A hostile bandit at (5, 5).
    let bp =
        Gff::read(&game.resman.get(&ResKey::parse("nw_bandit001", ResType::UTC).unwrap()).unwrap())
            .unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let bandit = instance(&placing, ResType::UTC, &bp.root, at, &[]).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![bandit]));
    m.set_gff(git, &g).unwrap();
    let path = mg_testkit::scratch_dir("ui-setup-store").join("shop.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();

    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    mg_ui::store_wizard::open(&mut app, area, "Creature List", 0);
    let mut h = harness(app, 1000.0, 800.0);
    h.run();
    // Aurora's defaults; then a standard store, and Finish.
    let w = h.state().store_wizard.clone().unwrap();
    assert_eq!((w.dialog.as_str(), w.script.as_str()), ("store001", "openstore001"));
    assert!(w.hostile, "the bandit's faction");
    // A name the module has already is said to be replaced, as Add Popup
    // Text says it (the review's B10: Finish replaced the shopkeeper's
    // own conversation without a word).
    let said = "A conversation of that name is replaced.";
    assert!(h.query_by_label(said).is_none());
    let merchant = ResKey::parse("merchant", ResType::DLG).unwrap();
    let data = Gff::new(*b"DLG ").to_bytes().unwrap();
    let made = mg_edit::Edit::SetResource { key: merchant, data: Some(data) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("dlg", vec![made])));
    h.state_mut().store_wizard.as_mut().unwrap().dialog = "merchant".into();
    h.run();
    h.get_by_label(said);
    assert!(h.query_by_label("A script of that name is replaced.").is_none());
    h.state_mut().store_wizard.as_mut().unwrap().dialog = "store001".into();
    h.run();
    assert!(h.query_by_label(said).is_none());
    h.get_by_label("Next >").click();
    h.run();
    type_into_hint(&mut h, "Find a store", "nw_storethief001");
    h.run();
    h.get_by_label_contains("(nw_storethief001)").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_all_by_label("Finish").last().unwrap().click();
    h.run();
    assert!(h.state().store_wizard.is_none(), "{:?}", h.state().log.entries);
    let ws = h.state_mut().ws.as_mut().unwrap();
    for (name, t) in
        [("store001", ResType::DLG), ("openstore001", ResType::NSS), ("openstore001", ResType::NCS)]
    {
        assert!(ws.module.contains(&ResKey::parse(name, t).unwrap()), "{name}.{t:?}");
    }
    let g = ws.doc(&git).unwrap();
    let c = &g.root.list("Creature List").unwrap()[0];
    assert_eq!(c.resref("Conversation"), Some(ResRef::from_str("store001").unwrap()));
    // (As the field is stored, a WORD: the wizard wrote a DWORD, the review's B9.)
    assert_eq!(c.get("FactionID"), Some(&mg_gff::Value::Word(3)), "Merchant");
    let store = &g.root.list("StoreList").unwrap()[0];
    assert_eq!(store.resref("ResRef"), Some(ResRef::from_str("nw_storethief001").unwrap()));
    assert_eq!((store.float("XPosition"), store.float("YPosition")), (Some(5.0), Some(5.0)));
}

#[test]
fn the_levelup_wizard_levels_a_creature_up_as_aurora_does() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_lvl", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Classes");
    h.run();
    h.get_by_label("Levelup Wizard…").click();
    h.run();
    // Fighter 1 to 5, as captured in Aurora (aurora_levelup.rs).
    h.state_mut().levelup.as_mut().expect("the wizard").slots[0].1 = 5;
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(h.state().levelup.is_none());
    let s = field(&mut h, &key);
    let level = s.list("ClassList").unwrap()[0].integer("ClassLevel");
    assert_eq!(level, Some(5));
    assert_eq!((s.integer("HitPoints"), s.integer("MaxHitPoints")), (Some(32), Some(42)));
    let feats: Vec<i64> =
        s.list("FeatList").unwrap().iter().filter_map(|f| f.integer("Feat")).collect();
    assert!(feats.ends_with(&[28, 6, 391]), "{feats:?}");
    // One undo step.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(field(&mut h, &key).list("ClassList").unwrap()[0].integer("ClassLevel"), Some(1));
}

/// A class a file has past level 60 (another tool's): the wizard's level
/// field had a range from 70 to 60, and drawing its arrows panicked (the
/// review's B3).
#[test]
fn the_levelup_wizard_takes_a_class_past_level_sixty() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_70", ResType::UTC) else {
        return;
    };
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "level",
        vec![mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root().item("ClassList", 0),
            label: "ClassLevel".into(),
            value: Some(mg_gff::Value::Short(70)),
        }],
    )));
    h.run();
    page(&mut h, "Classes");
    h.run();
    h.get_by_label("Levelup Wizard…").click();
    h.run();
    assert_eq!(h.state().levelup.as_ref().expect("the wizard").slots[0].1, 70, "as it is");
    // One less comes back to the most the wizard gives; one more does not
    // go further out.
    // (The wizard's arrows, named with the class's row.)
    let arrow = |h: &Harness<'_, Moonglow>, name: &str| {
        let arrow = h.get_by_label(name);
        (arrow.rect().center(), arrow.accesskit_node().is_disabled())
    };
    assert!(arrow(&h, "Fighter: One More").1, "no more than it has");
    let (down, off) = arrow(&h, "Fighter: One Less");
    assert!(!off);
    h.hover_at(down);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: down,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    assert_eq!(h.state().levelup.as_ref().unwrap().slots[0].1, 60);
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(h.state().levelup.is_none());
    let level = field(&mut h, &key).list("ClassList").unwrap()[0].integer("ClassLevel");
    assert_eq!(level, Some(70), "the wizard takes no level away");
}

#[test]
fn the_levelup_wizard_adds_a_class_with_its_spells_and_gear() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_wiz", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Classes");
    h.run();
    h.get_by_label("Levelup Wizard…").click();
    h.run();
    // Wizard 1, as captured in Aurora on a placed bandit.
    h.state_mut().levelup.as_mut().expect("the wizard").slots.push((10, 1, 0));
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    let s = field(&mut h, &key);
    let wizard = &s.list("ClassList").unwrap()[1];
    let cantrips: Vec<i64> =
        wizard.list("MemorizedList0").unwrap().iter().filter_map(|e| e.integer("Spell")).collect();
    assert_eq!(cantrips, [37, 100, 144]);
    let bolts = s.list("Equip_ItemList").unwrap().iter().find(|e| e.id == 0x2000).cloned();
    assert_eq!(
        bolts.and_then(|e| e.resref("EquippedRes")),
        Some(ResRef::from_str("nw_wambo001").unwrap())
    );
    let carried: Vec<(String, i64, i64)> = s
        .list("ItemList")
        .unwrap()
        .iter()
        .map(|e| {
            let res = e.resref("InventoryRes").unwrap().to_string();
            (res, e.integer("Repos_PosX").unwrap(), e.integer("Repos_Posy").unwrap())
        })
        .collect();
    assert_eq!(carried.len(), 11, "{carried:?}");
    assert_eq!(carried[0], ("nw_wswdg001".to_string(), 0, 0));
}

#[test]
fn the_creature_wizard_makes_aurora_s_creature() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-creature-wizard");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = harness(app, 1000.0, 900.0);
    settle(&mut h);
    h.get_by_label("Wizards").click();
    settle(&mut h);
    h.get_by_label_contains("Creature Wizard…").click();
    settle(&mut h);
    // Each page as it comes, nothing drawn over anything else. (Settled,
    // not run: a page's pictures, its portraits, are made a few a frame.)
    let next = |h: &mut Harness<'_, Moonglow>| {
        let over = overlapping(h);
        assert!(over.is_empty(), "drawn over each other: {over:?}");
        h.get_by_label("Next >").click();
        settle(h);
    };
    next(&mut h);
    h.get_by_label("Human").click();
    settle(&mut h);
    next(&mut h);
    // Fighter 1, the Human's default class.
    assert_eq!(h.state().creature_wizard.as_ref().unwrap().classes, [(4, 1)]);
    next(&mut h);
    // The page opens with the first portrait chosen.
    let first = h.state().creature_wizard.as_ref().unwrap().portrait;
    assert!(first.is_some(), "a portrait is chosen when the page opens");
    // The portraits are pictures (named after them once loaded).
    h.get_by_label("po_hu_m_01_").click();
    settle(&mut h);
    next(&mut h);
    next(&mut h); // Hostile
    let w = h.state_mut().creature_wizard.as_mut().unwrap();
    (w.first_name, w.last_name) = ("Hent".into(), "Fynolds".into());
    settle(&mut h);
    next(&mut h);
    // The custom palette's categories, as Aurora's wizard offers them:
    // no Familiars nor Summoned Monsters (the skeleton's `TYPE` 1 nodes).
    assert!(h.query_by_label("Monsters").is_some() && h.query_by_label("NPCs").is_some());
    assert!(h.query_by_label("Familiars").is_none(), "not offered");
    assert!(h.query_by_label("Summoned Monsters").is_none(), "not offered");
    h.get_by_label("Tutorial").click();
    settle(&mut h);
    next(&mut h); // the review
    next(&mut h);
    // The button (the last page's heading is "Finish" too).
    h.query_all_by_label("Finish")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap()
        .click();
    settle(&mut h);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let c = ws.doc(&ResKey::parse("hent", ResType::UTC).unwrap()).unwrap().root.clone();
    assert_eq!((c.integer("HitPoints"), c.integer("MaxHitPoints")), (Some(10), Some(13)));
    let feats: Vec<i64> =
        c.list("FeatList").unwrap().iter().filter_map(|f| f.integer("Feat")).collect();
    assert_eq!(feats, [258, 46, 3, 4, 2, 32, 45, 1089, 28, 106, 10]);
    assert_eq!(c.integer("PortraitId"), Some(93));
}

#[test]
fn creature_names_can_be_random() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_named", ResType::UTC) else {
        return;
    };
    h.run();
    let name = |h: &mut Harness<'_, Moonglow>| {
        let s = field(h, &key);
        let l = s.locstring("FirstName").cloned().unwrap_or_default();
        l.strings.first().map(|(_, b)| String::from_utf8_lossy(b).into_owned())
    };
    let before = name(&mut h);
    h.get_all_by_label("Random Name").next().unwrap().click();
    h.run();
    let after = name(&mut h).expect("a name");
    assert_ne!(Some(after.clone()), before);
    assert!((4..=13).contains(&after.len()), "{after}");
}

#[test]
fn the_spells_page_warns_about_invalid_assignments() {
    use mg_gff::{Struct, Value};
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_wizard", ResType::UTC)
    else {
        return;
    };
    // Wizard 1 with Bull's Strength (level 2) prepared.
    let mut spell = Struct::new(3);
    spell.set("Spell", Value::Word(9));
    spell.set("SpellMetaMagic", Value::Byte(0));
    spell.set("SpellFlags", Value::Byte(1));
    let mut wizard = Struct::new(2);
    wizard.set("Class", Value::Int(10));
    wizard.set("ClassLevel", Value::Short(1));
    wizard.set("MemorizedList2", Value::List(vec![spell]));
    let set = |label: &str, value: Value| mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    let edits = vec![set("ClassList", Value::List(vec![wizard])), set("Int", Value::Byte(18))];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("wizard", edits)));
    h.run();
    page(&mut h, "Spells");
    h.run();
    let warning = "This creature has spells assigned to it that are too high for its current \
                   Wizard level.";
    assert!(h.query_by_label(warning).is_some(), "Aurora's warning, without its question");
    h.get_by_label("Never Warn Again").click();
    h.run();
    assert!(h.state().settings.no_spell_warning);
    assert!(h.query_by_label(warning).is_none());
}

#[test]
fn sound_blueprints_play_their_sounds() {
    use mg_ui::audio::{Channel, Silence};
    let Some((mut h, key)) = blueprint_harness("animalcriesday", "sound_play", ResType::UTS) else {
        return;
    };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    h.run();
    let s = field(&mut h, &key);
    let first = s.list("Sounds").unwrap()[0].resref("Sound").unwrap();
    let volume = s.integer("Volume").unwrap() as f32 / 127.0;
    // Play: the first sound (none selected), at the blueprint's volume.
    h.get_by_label("Play").click();
    h.run();
    assert_eq!(speaker.borrow().channels.get(&Channel::Preview), Some(&(first, volume, false)));
    h.get_by_label("Stop").click();
    h.run();
    assert!(speaker.borrow().channels.is_empty());
    // A sound that is not there goes to the log.
    assert!(!h.state_mut().play_sound(
        Channel::Preview,
        ResRef::from_str("no_such").unwrap(),
        1.0,
        false
    ));
    assert!(h.state().log.entries.iter().any(|(_, m)| m.contains("no_such not found")));
}

/// The Selected slot starts each voice. Each further click plays one
/// distinct, decodable file, in slot order, without editing the creature.
#[test]
fn play_sample_cycles_through_the_creatures_sound_set() {
    use mg_ui::audio::{Channel, Silence};
    let file = |s: &str| ResKey::from_filename(s).unwrap();
    let ssf = |slots: &[(usize, &[u8])]| {
        let blank = mg_ssf::SsfEntry { sound: Vec::new(), strref: mg_core::StrRef::NONE };
        let mut set = mg_ssf::Ssf { entries: vec![blank; 49] };
        for &(slot, sound) in slots {
            set.entries[slot].sound = sound.to_vec();
        }
        set.to_bytes().unwrap()
    };
    let first = crate::area_view::pcm_track();
    let mut selected = first.clone();
    *selected.last_mut().unwrap() ^= 1;
    let mut last = first.clone();
    *last.last_mut().unwrap() ^= 2;
    let mut files = mg_resman::MemContainer::new();
    files.insert(
        file("soundset.2da"),
        b"2DA V2.0\n\n LABEL RESREF\n0 Scout mg_scout\n1 Bard mg_bard\n2 Silent mg_silent\n3 Absent mg_none\n".to_vec(),
    );
    files.insert(
        file("mg_scout.ssf"),
        ssf(&[
            (1, b"mg_first"),
            (21, b"mg_selected\0junk"),
            (22, b"MG_SELECTED"),
            (23, b"mg_missing"),
            (24, b"mg_broken"),
            (25, b"mg_last"),
            (32, b"MG_LAST"),
        ]),
    );
    files.insert(
        file("mg_bard.ssf"),
        ssf(&[(0, b"mg_first"), (21, b"mg_broken"), (22, b"mg_last")]),
    );
    files.insert(file("mg_silent.ssf"), ssf(&[(0, b"mg_missing"), (21, b"mg_broken")]));
    files.insert(file("mg_first.wav"), first.clone());
    files.insert(file("mg_selected.wav"), first.clone());
    files.insert(file("mg_last.bmu"), last.clone());
    files.insert(file("mg_broken.wav"), vec![0; 10]);
    let mut rm = mg_resman::ResMan::new();
    rm.add(mg_resman::priority::KEY, "voices", mg_resman::LayerClass::Key, files);
    let game = mg_rules::GameData::new(rm, mg_tlk::Tlk::new(Language::ENGLISH));
    let mut app = Moonglow::new_with_game(None, Some(game), Box::new(NoDialogs::default()));
    let mut module = Module::new();
    // Preview prefers the module's WAV, even with another copy in the game.
    module.set(file("mg_selected.wav"), selected.clone());
    let (a, b) = (file("scout_a.utc"), file("scout_b.utc"));
    for key in [a, b] {
        let mut creature = Gff::new(*b"UTC ");
        creature.root.set("SoundSetFile", mg_gff::Value::Word(0));
        module.set_gff(key, &creature).unwrap();
    }
    app.ws = Some(mg_edit::Workspace::new(module));
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(a)));
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    app.speaker = Box::new(speaker.clone());
    let mut h = harness(app, 1450.0, 900.0);
    settle(&mut h);
    let history = |h: &Harness<'_, Moonglow>| {
        let ws = h.state().ws.as_ref().unwrap();
        (ws.revision(), ws.can_undo().map(str::to_owned), ws.can_redo().map(str::to_owned))
    };
    let play = |h: &mut Harness<'_, Moonglow>, expected: Option<(&str, &[u8])>| {
        let before = history(h);
        let said = h.state().log.entries.len();
        *speaker.borrow_mut() = Silence::default();
        h.get_by_label("Play Sample").click();
        settle(h);
        let log = &h.state().log.entries[said..];
        if expected.is_none() {
            assert_eq!(log.len(), 1, "{log:?}");
            assert!(log[0].1.contains("No playable sounds"));
        } else {
            // Still warn once if the chosen clip plays only in the preview.
            assert!(
                log.iter().all(|(_, m)| m.contains("mg_last") && m.contains(".bmu")),
                "{log:?}"
            );
        }
        let s = speaker.borrow();
        if let Some((name, bytes)) = expected {
            assert_eq!(s.channels.len(), 1);
            assert_eq!(
                s.channels[&Channel::Preview],
                (ResRef::from_str(name).unwrap(), 1.0, false)
            );
            assert_eq!(s.data[&Channel::Preview].as_ref(), bytes);
        } else {
            assert!(s.channels.is_empty());
        }
        assert_eq!(history(h), before);
    };
    let choose = |h: &mut Harness<'_, Moonglow>, from: &str, to: &str| {
        h.get_by_value(from).click();
        settle(h);
        h.get_by_label(to).click();
        settle(h);
    };
    play(&mut h, Some(("mg_selected", &selected)));
    play(&mut h, Some(("mg_last", &last)));
    play(&mut h, Some(("mg_first", &first)));
    play(&mut h, Some(("mg_selected", &selected)));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(b)));
    settle(&mut h);
    play(&mut h, Some(("mg_selected", &selected)));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(a)));
    settle(&mut h);
    play(&mut h, Some(("mg_selected", &selected)));
    // Leaving the set resets its position even without previewing another.
    choose(&mut h, "Scout", "Bard");
    choose(&mut h, "Bard", "Scout");
    play(&mut h, Some(("mg_selected", &selected)));
    choose(&mut h, "Scout", "Bard");
    play(&mut h, Some(("mg_first", &first)));
    play(&mut h, Some(("mg_last", &last)));
    choose(&mut h, "Bard", "Silent");
    play(&mut h, None);
    choose(&mut h, "Silent", "Absent");
    play(&mut h, None);
    choose(&mut h, "Absent", "Scout");
    play(&mut h, Some(("mg_selected", &selected)));
}

#[test]
fn a_creature_s_sound_set_plays_a_sample() {
    use mg_ui::audio::{Channel, Silence};
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_voice", ResType::UTC) else {
        return;
    };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    h.run();
    // (On the Basic page.)
    h.get_by_label("Play Sample").click();
    h.run();
    let played = speaker.borrow().channels.get(&Channel::Preview).cloned();
    assert!(played.is_some(), "{:?}", h.state().log.entries);
    // Female sound sets only: a male one is no longer offered.
    let name = |h: &Harness<'_, Moonglow>, row: usize| -> Option<String> {
        let game = h.state().game.as_deref().unwrap();
        let strref = game.table("soundset").unwrap().get_int(row, "STRREF")?;
        game.string(mg_core::StrRef(strref as u32))
    };
    let rows = |h: &Harness<'_, Moonglow>, gender: i32| -> Vec<String> {
        let t = h.state().game.as_deref().unwrap().table("soundset").unwrap();
        (0..t.len())
            .filter(|&r| t.get_int(r, "GENDER") == Some(gender))
            .filter_map(|r| name(h, r))
            .collect()
    };
    let (male, female) = (rows(&h, 0), rows(&h, 1));
    let male_only = male.iter().find(|m| !female.contains(m)).unwrap().clone();
    let set = field(&mut h, &key).integer("SoundSetFile").unwrap() as usize;
    let current = name(&h, set).unwrap();
    h.get_by_value("Both").click();
    h.run();
    h.get_by_label("Female").click();
    h.run();
    h.get_by_value(&current).click();
    h.run();
    assert!(h.query_by_label(&male_only).is_none(), "{male_only} offered");
    assert!(female.iter().any(|f| h.query_all_by_label(f).next().is_some()));
}

#[test]
fn portraits_are_chosen_from_their_pictures() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_face", ResType::UTC) else {
        return;
    };
    h.run();
    h.get_by_label("Portraits…").click();
    h.run();
    assert!(h.query_by_label("Select Portrait").is_some());
    let count = |h: &Harness<'_, Moonglow>| -> usize {
        let n = h.get_by_label_contains(" portraits");
        let a = n.accesskit_node();
        let text = a.label().or_else(|| a.value()).unwrap();
        text.split(' ').next().unwrap().parse().unwrap()
    };
    let creatures = count(&h);
    // The first creature portrait is portraits.2da row 1, a dwarf woman:
    // its picture is loaded (its name is the picture's).
    // (The grid opens at the blueprint's own portrait and has the keys:
    // Home brings the first in sight.)
    h.key_press(egui::Key::Home);
    settle(&mut h);
    // (Its cell, the first named so: the preview beside it is too.)
    h.get_all_by_label("po_dw_f_01_").next().unwrap().click();
    h.run();
    // Placeables and doors have their own.
    h.get_by_label("Placeable Objects and Doors").click();
    h.run();
    let things = count(&h);
    assert!(creatures > 100 && things > 100 && creatures != things, "{creatures} {things}");
    assert!(h.query_by_label("po_dw_f_02_").is_none());
    h.get_by_label("Characters and Creatures").click();
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("PortraitId"), Some(1));
    assert!(h.query_by_label("Select Portrait").is_none());
    // A look at the window (ignored test `screens`-style output).
    h.get_by_label("Portraits…").click();
    h.run();
    // (Rendering opens a GPU device.)
    if let Some(dir) = shot_dir("ui-portraits") {
        mg_testkit::gpu::hold();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("select.png"));
        }
    }
    // Escape is the picker's Cancel, no more: the Properties window it was
    // opened from stays open (an `egui::Modal`, the picker let the window
    // under it take the Escape too, as its own Cancel, and closed it).
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Select Portrait").is_none(), "the picker is closed");
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_some(), "its window is not");
}

#[test]
fn items_show_their_icons_and_choose_appearances_by_icon() {
    let Some((mut h, key)) = blueprint_harness("nw_it_gem001", "gem_icons", ResType::UTI) else {
        return;
    };
    h.run();
    page(&mut h, "Appearance");
    h.run();
    h.get_by_label("Icon");
    // (Rendering opens a GPU device.)
    let icons_dir = shot_dir("ui-item-icons");
    if let Some(ref dir) = icons_dir {
        mg_testkit::gpu::hold();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("gem.png"));
        }
    }
    // The grid offers each model by its icon; a click takes it.
    let before = field(&mut h, &key).integer("ModelPart1").unwrap();
    let other = h
        .get_all_by_label_contains("Appearance ")
        .filter_map(|n| n.accesskit_node().label())
        // (Its number: the page's group is "Appearance page".)
        .filter(|l| l.trim_start_matches("Appearance ").parse::<i64>().is_ok())
        .find(|l| l != &format!("Appearance {before}"))
        .expect("another appearance");
    h.get_by_label(&other).click();
    h.run();
    let n: i64 = other.trim_start_matches("Appearance ").parse().unwrap();
    assert_eq!(field(&mut h, &key).integer("ModelPart1"), Some(n));
    // A look at a weapon's and an armor's icons.
    for (bp, name) in [("nw_wswls001", "sword"), ("nw_aarcl001", "armor"), ("nw_arhe001", "helm")] {
        let Some((mut h, _)) = blueprint_harness(bp, &format!("icon_{name}"), ResType::UTI) else {
            return;
        };
        h.run();
        page(&mut h, "Appearance");
        h.run();
        h.get_by_label("Icon");
        if let Some(ref dir) = icons_dir
            && let Ok(img) = h.render()
        {
            let _ = img.save(dir.join(format!("{name}.png")));
        }
    }
}

#[test]
fn colours_are_chosen_from_palette_swatches() {
    let Some((mut h, key)) = blueprint_harness("nw_arhe001", "helm_colours", ResType::UTI) else {
        return;
    };
    h.run();
    page(&mut h, "Appearance");
    h.run();
    let cloth = field(&mut h, &key).integer("Cloth1Color").unwrap();
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_value(&cloth.to_string())
        .find(|n| n.accesskit_node().role() == combo)
        .expect("the Cloth 1 colour")
        .click();
    h.run();
    // (Rendering opens a GPU device.)
    if let Some(dir) = shot_dir("ui-colours") {
        mg_testkit::gpu::hold();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("swatches.png"));
        }
    }
    let pick = if cloth == 5 { 6 } else { 5 };
    h.get_by_label(&format!("Cloth 1 {pick}")).click();
    h.run();
    assert_eq!(field(&mut h, &key).integer("Cloth1Color"), Some(pick));
}

/// A list of colors has a color for each row of its palette, up to 256,
/// the first to the last: 176 of the game's. A part's ends at 254 (255 is
/// none of its own), by the swatches and by the keys.
#[test]
fn color_lists_have_the_palettes_rows() {
    use egui::Key;
    let user = mg_testkit::scratch_dir("ui-color-rows");
    std::fs::create_dir_all(user.join("override")).unwrap();
    let pals = [
        ("pal_cloth01", 256),
        ("pal_leath01", 40),
        ("pal_skin01", 256),
        ("pal_hair01", 1),
        ("pal_tattoo01", 128),
    ];
    for (name, rows) in pals {
        let pal = mg_image::Rgba::new(256, rows);
        let file = user.join(format!("override/{name}.tga"));
        std::fs::write(file, mg_image::write_tga(&pal)).unwrap();
    }
    for (bp, name, kind, lists) in [
        (
            "nw_aarcl001",
            "color_rows",
            ResType::UTI,
            &[
                ("Cloth1Color", 100, "Cloth 1", 255),
                ("APart_7_Col_2", 101, "Torso Cloth 1", 254),
                ("Leather1Color", 12, "Leather 1", 39),
                ("APart_7_Col_0", 13, "Torso Leather 1", 39),
                ("Metal1Color", 102, "Metal 1", 175),
                ("APart_7_Col_4", 103, "Torso Metal 1", 175),
            ][..],
        ),
        (
            "nw_bandit001",
            "color_rows_body",
            ResType::UTC,
            &[
                ("Color_Skin", 100, "Skin color", 255),
                // (Of one row: 101 is past it.)
                ("Color_Hair", 101, "Hair color", 0),
                // (Eight rows of swatches, the most that fit.)
                ("Color_Tattoo1", 102, "Tattoo 1 color", 127),
            ][..],
        ),
    ] {
        let Some((mut h, key)) = blueprint_harness_with(bp, name, kind, Some(user.clone())) else {
            return;
        };
        let set = |h: &mut Harness<'_, Moonglow>, label: &str, v: u8| {
            let edit = mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: label.into(),
                value: Some(mg_gff::Value::Byte(v)),
            };
            let command = mg_edit::Command::new("color", vec![edit]);
            h.state_mut().actions.push(mg_ui::Action::Apply(command));
            settle(h);
        };
        for &(label, v, ..) in lists {
            set(&mut h, label, v);
        }
        page(&mut h, "Appearance");
        for &(label, v, what, last) in lists {
            color_list(&h, &v.to_string()).click();
            settle(&mut h);
            // Its colors, each once and in order.
            let of = format!("{what} ");
            let listed: Vec<u16> = (h.query_all_by(|n| n.role() == egui::accesskit::Role::Button))
                .filter_map(|n| n.accesskit_node().label()?.strip_prefix(&of)?.parse().ok())
                .collect();
            assert_eq!(listed, (0..=last).collect::<Vec<u16>>(), "{what}");
            let at = |h: &Harness<'_, Moonglow>| h.get_by_label(&format!("{what} {last}")).rect();
            let before = at(&h);
            h.get_by_label(&format!("{what} {last}")).scroll_to_me();
            settle(&mut h);
            // (A list of few rows is whole, with nothing to scroll.)
            assert!(last > 127 || at(&h) == before, "{what} scrolled: {before:?} {:?}", at(&h));
            h.get_by_label(&format!("{what} {last}")).click();
            settle(&mut h);
            assert_eq!(field(&mut h, &key).integer(label), Some(last.into()), "{what} clicked");
            // The last by End, and back to the first by Home.
            set(&mut h, label, v);
            color_list(&h, &v.to_string()).focus();
            h.run();
            h.key_press(Key::End);
            settle(&mut h);
            let end = if u16::from(v) > last { v.into() } else { last };
            assert_eq!(field(&mut h, &key).integer(label), Some(end.into()), "{what} End");
            h.key_press(Key::Home);
            settle(&mut h);
            assert_eq!(field(&mut h, &key).integer(label), Some(0), "{what} Home");
        }
    }
}

/// The mouse wheel over a part's list steps through it without opening it
/// (a builder's request): down to the next part, up to the one before.
#[test]
fn the_mouse_wheel_steps_through_an_armor_s_parts() {
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "part_wheel", ResType::UTI) else {
        return;
    };
    page(&mut h, "Appearance");
    let torso = |h: &mut Harness<'_, Moonglow>| field(h, &key).integer("ArmorPart_Torso");
    let before = torso(&mut h).expect("a torso");
    // The torso's list: beside its label, on its row, the first after it
    // (the area's tab under the window has lists on that row too).
    // (The field's label: the part's button under the lists is named so too.)
    let label = label_nodes(&h, "Torso").next().unwrap().rect();
    let list = h
        .get_all_by_role(egui::accesskit::Role::ComboBox)
        .map(|n| n.rect())
        .filter(|r| r.min.x > label.max.x && (r.center().y - label.center().y).abs() < 6.0)
        .min_by(|a, b| a.min.x.total_cmp(&b.min.x))
        .expect("the torso's list");
    let wheel = |h: &mut Harness<'_, Moonglow>, y: f32| {
        h.hover_at(list.center());
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    };
    wheel(&mut h, -50.0);
    let next = torso(&mut h).unwrap();
    assert!(next > before, "down: the next part ({before} → {next})");
    assert!(h.query_by_label(&format!("Torso {next}")).is_none(), "the list stays closed");
    wheel(&mut h, 50.0);
    assert_eq!(torso(&mut h), Some(before), "up: the one before");
    // Away from the list, the wheel scrolls the page and picks nothing.
    h.hover_at(label.center() - egui::vec2(0.0, 30.0));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -50.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(2);
    assert_eq!(torso(&mut h), Some(before));
}

/// An armor's part can be 0, no part (a builder's report: it couldn't be
/// chosen, as the game's parts_bicep.2da leaves row 0's `ACBONUS` blank):
/// chosen in its list, it is saved as 0, its EE twin too.
#[test]
fn an_armor_s_part_can_be_none() {
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "part_none", ResType::UTI) else {
        return;
    };
    page(&mut h, "Appearance");
    settle(&mut h);
    let bicep = |h: &mut Harness<'_, Moonglow>, label: &str| field(h, &key).integer(label);
    assert!(bicep(&mut h, "ArmorPart_LBicep").is_some_and(|n| n > 0), "a bicep to start with");
    let label = label_nodes(&h, "Left bicep").next().unwrap().rect();
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| {
            let r = n.rect();
            r.min.x > label.max.x && (r.center().y - label.center().y).abs() < 6.0
        })
        .expect("the left bicep's list")
        .click();
    settle(&mut h);
    // (The open list's row, over or under the box as there is room; Belt
    // and Robe show it in their boxes.)
    h.get_all_by_label("0 (none)")
        .find(|n| {
            n.accesskit_node().role() != egui::accesskit::Role::ComboBox
                && n.rect().min.x > label.max.x
        })
        .expect("the row of none")
        .click();
    // (Settled, not run: the part changed has its pictures made again, a
    // few a frame.)
    settle(&mut h);
    assert_eq!(bicep(&mut h, "ArmorPart_LBicep"), Some(0));
    let wide = mg_rules::items::wide_label("ArmorPart_LBicep");
    assert_eq!(bicep(&mut h, &wide), Some(0), "its EE twin");
    // The list says so.
    assert!(h.get_all_by_value("0 (none)").next().is_some(), "the list shows none");
}

/// An armor whose torso is 0 (its `ACBONUS` blank, as in most of the
/// game's parts_chest.2da rows) is clothing, as the engine has it
/// (`engine_armor_torso.rs`): the General page shows its weight and armor
/// class 0, and prices it as armor.2da row 0 (a builder's report: no
/// weight, and the price of nothing).
#[test]
fn an_armor_whose_torso_is_0_is_clothing() {
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "torso_none", ResType::UTI) else {
        return;
    };
    let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    let edits = vec![
        set("ArmorPart_Torso", mg_gff::Value::Byte(0)),
        set("PropertiesList", mg_gff::Value::List(Vec::new())),
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Torso", edits)));
    settle(&mut h);
    // Each statistic's value, beside its label on its row.
    let stat = |h: &Harness<'_, Moonglow>, label: &str, value: &str| {
        let at = h.get_by_label(label).rect();
        let beside = h.get_all_by_label(value).any(|n| {
            let r = n.rect();
            r.min.x > at.max.x && (r.center().y - at.center().y).abs() < 8.0
        });
        assert!(beside, "{label}: {value}");
    };
    stat(&h, "Base Weight", "1.0 lbs");
    stat(&h, "Armor Class", "0");
    stat(&h, "Total cost", "1");
}

#[test]
fn an_armor_s_parts_take_colors_of_their_own_and_keep_them() {
    use mg_gff::Value;
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "part_colors", ResType::UTI) else {
        return;
    };
    // A color the armor came with (the left hand's Metal 2), as the game
    // writes it.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "part color",
        vec![mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "APart_17_Col_5".into(),
            value: Some(Value::Byte(171)),
        }],
    )));
    // (Settled, not run: a color changed has the part pictures made again,
    // a few a frame.)
    settle(&mut h);
    page(&mut h, "Appearance");
    // (Rendering opens a GPU device.)
    if let Some(dir) = shot_dir("ui-part-colors") {
        mg_testkit::gpu::hold();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("page.png"));
        }
    }
    // The torso (shown first) has none of its own: each channel shows the
    // armor's. Its Cloth 1 is given one.
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_value("Default")
        .find(|n| n.accesskit_node().role() == combo)
        .expect("the torso's Cloth 1")
        .click();
    h.run();
    h.get_by_label("Torso Cloth 1 33").click();
    settle(&mut h);
    assert_eq!(field(&mut h, &key).get("APart_7_Col_2"), Some(&Value::Byte(33)));

    // Another edit, and a save: both parts' colors are in the saved file.
    let cloth = field(&mut h, &key).integer("Cloth1Color").unwrap();
    // (Its colors' lists are beside their labels, the armor's Cloth 1
    // above the part's; part numbers, some the same, are in the left
    // column.)
    let label = label_nodes(&h, "Cloth 1")
        .map(|n| n.rect())
        .min_by(|a, b| a.min.y.total_cmp(&b.min.y))
        .expect("the armor's Cloth 1 label");
    h.get_all_by_value(&cloth.to_string())
        .filter(|n| n.accesskit_node().role() == combo)
        .filter(|n| n.rect().min.x > label.max.x)
        .find(|n| (n.rect().center().y - label.center().y).abs() < 6.0)
        .expect("the armor's Cloth 1")
        .click();
    h.run();
    let pick = if cloth == 5 { 6 } else { 5 };
    h.get_by_label(&format!("Cloth 1 {pick}")).click();
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let path = mg_testkit::test_output().join("ui-bp-part_colors/sample.mod");
    let saved = mg_module::Module::open(&path).unwrap();
    let uti = saved.gff(&key).unwrap().unwrap().root;
    assert_eq!(uti.integer("Cloth1Color"), Some(pick));
    assert_eq!(uti.get("APart_7_Col_2"), Some(&Value::Byte(33)));
    assert_eq!(uti.get("APart_17_Col_5"), Some(&Value::Byte(171)));

    // Reset: the part takes the armor's color again, and the field goes.
    h.get_by_label("Reset Torso Cloth 1").click();
    settle(&mut h);
    assert_eq!(field(&mut h, &key).get("APart_7_Col_2"), None);
    assert_eq!(field(&mut h, &key).get("APart_17_Col_5"), Some(&Value::Byte(171)));
}

/// The list of a color, by the number it shows.
fn color_list<'a>(h: &'a Harness<'_, Moonglow>, shown: &'a str) -> egui_kittest::Node<'a> {
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_value(shown)
        .find(|n| n.accesskit_node().role() == combo)
        .unwrap_or_else(|| panic!("no list shows {shown}"))
}

/// Colors past the lists' last (175, and 39 in palettes of 40 rows), as
/// another program may set, are shown as their own numbers, and opened,
/// another field edited, OK and saved, are in the file as they were; a
/// part's 255 is none, kept.
#[test]
fn colors_past_the_lists_are_shown_and_kept() {
    use mg_gff::Value;
    let channels = [
        "Leather1Color",
        "Leather2Color",
        "Cloth1Color",
        "Cloth2Color",
        "Metal1Color",
        "Metal2Color",
    ];
    let skins = ["Color_Skin", "Color_Hair", "Color_Tattoo1", "Color_Tattoo2"];
    let armor = |from: u8| -> Vec<(&str, u8)> {
        (channels.into_iter().zip(from..))
            .chain([("APart_7_Col_2", from + 10), ("APart_7_Col_3", 255)])
            .collect()
    };
    let body = |from: u8| -> Vec<(&str, u8)> { skins.into_iter().zip(from..).collect() };
    let short = mg_testkit::scratch_dir("ui-colors-kept-short");
    std::fs::create_dir_all(short.join("override")).unwrap();
    for name in mg_image::plt::PALETTES {
        let file = short.join(format!("override/{name}.tga"));
        std::fs::write(file, mg_image::write_tga(&mg_image::Rgba::new(256, 40))).unwrap();
    }
    let other = "Plot";
    for (bp, name, kind, set, user) in [
        ("nw_aarcl001", "colors_kept", ResType::UTI, armor(200), None),
        ("nw_bandit001", "colors_kept_body", ResType::UTC, body(220), None),
        ("nw_aarcl001", "colors_kept_s", ResType::UTI, armor(60), Some(short.clone())),
        ("nw_bandit001", "colors_kept_bs", ResType::UTC, body(80), Some(short.clone())),
    ] {
        let Some((mut h, key)) = blueprint_harness_with(bp, name, kind, user) else { return };
        let edits = (set.iter())
            .map(|(label, v)| mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: (*label).into(),
                value: Some(Value::Byte(*v)),
            })
            .collect();
        let command = mg_edit::Command::new("colors", edits);
        h.state_mut().actions.push(mg_ui::Action::Apply(command));
        settle(&mut h);
        page(&mut h, "Appearance");
        for (label, v) in &set {
            match v {
                255 => drop(color_list(&h, "Default")),
                _ => drop(color_list(&h, &v.to_string())),
            }
            assert_eq!(field(&mut h, &key).get(label), Some(&Value::Byte(*v)), "{label}");
        }
        let edit = mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: other.into(),
            value: Some(Value::Byte(1)),
        };
        let command = mg_edit::Command::new("other", vec![edit]);
        h.state_mut().actions.push(mg_ui::Action::Apply(command));
        settle(&mut h);
        h.get_all_by_label("OK").last().unwrap().click();
        settle(&mut h);
        h.state_mut().actions.push(mg_ui::Action::Save);
        settle(&mut h);
        let path = mg_testkit::test_output().join(format!("ui-bp-{name}/sample.mod"));
        let saved = mg_module::Module::open(&path).unwrap();
        let root = saved.gff(&key).unwrap().unwrap().root;
        assert_eq!(root.integer(other), Some(1));
        for (label, v) in &set {
            assert_eq!(root.get(label), Some(&Value::Byte(*v)), "{label}");
        }
    }
}

/// The keys on a color past the list: Down, Page Down and End leave it, Up
/// and Page Up go back into the list and Home to its first, for the
/// armor's color and a part's own; a part's Default that shows one stays
/// Default. 175 can be picked over it.
#[test]
fn the_keys_leave_a_color_past_the_list_or_show_the_one_they_go_to() {
    use egui::Key;
    use mg_gff::Value;
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "colors_keys", ResType::UTI) else {
        return;
    };
    let set = |h: &mut Harness<'_, Moonglow>, all: &[(&str, u8)]| {
        let edits = (all.iter())
            .map(|(label, v)| mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: (*label).into(),
                value: Some(Value::Byte(*v)),
            })
            .collect();
        let command = mg_edit::Command::new("colors", edits);
        h.state_mut().actions.push(mg_ui::Action::Apply(command));
        settle(h);
    };
    set(&mut h, &[("Cloth1Color", 200), ("Cloth2Color", 201), ("APart_7_Col_2", 210)]);
    page(&mut h, "Appearance");
    let keyed = |h: &mut Harness<'_, Moonglow>, shown: &str, label: &str, k: Key| {
        color_list(h, shown).focus();
        h.run();
        h.key_press(k);
        settle(h);
        field(h, &key).integer(label)
    };
    for (label, v) in [("Cloth1Color", 200u8), ("APart_7_Col_2", 210)] {
        let shown = v.to_string();
        for (k, to) in [
            (Key::ArrowDown, v),
            (Key::PageDown, v),
            (Key::End, v),
            (Key::ArrowUp, 175),
            // (A page: the rows of the list open, less one.)
            (Key::PageUp, 170),
            (Key::Home, 0),
        ] {
            assert_eq!(keyed(&mut h, &shown, label, k), Some(i64::from(to)), "{label} {k:?}");
            set(&mut h, &[(label, v)]);
        }
    }
    // The parts' Defaults, all past the list: no key gives one a color.
    set(
        &mut h,
        &[
            ("Leather1Color", 203),
            ("Leather2Color", 204),
            ("Metal1Color", 205),
            ("Metal2Color", 206),
        ],
    );
    let combo = egui::accesskit::Role::ComboBox;
    let default = |h: &Harness<'_, Moonglow>| {
        h.get_all_by_value("Default").filter(|n| n.accesskit_node().role() == combo).count()
    };
    let was = default(&h);
    assert!(was > 1, "no part shows Default");
    let before = field(&mut h, &key).clone();
    for i in 0..was {
        let lists = h.get_all_by_value("Default");
        lists.filter(|n| n.accesskit_node().role() == combo).nth(i).unwrap().focus();
        h.run();
        for k in [Key::End, Key::ArrowDown] {
            h.key_press(k);
            settle(&mut h);
        }
        assert_eq!(field(&mut h, &key), before, "Default {i}");
    }
    // Up gives one the list's last, from the armor's own number.
    let mut lists = h.get_all_by_value("Default");
    lists.find(|n| n.accesskit_node().role() == combo).unwrap().focus();
    drop(lists);
    h.run();
    h.key_press(Key::ArrowUp);
    settle(&mut h);
    let given: Vec<_> = (field(&mut h, &key).fields.iter())
        .filter(|f| before.get(&f.label.to_string()).is_none())
        .map(|f| f.value.clone())
        .collect();
    assert_eq!(given, [Value::Byte(175)], "a Default over a color past the list");
    // The list's last over it, which was the number shown before.
    color_list(&h, "200").click();
    h.run();
    // (Rendering opens a GPU device.)
    if let Some(dir) = shot_dir("ui-colors-past") {
        mg_testkit::gpu::hold();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("past.png"));
        }
        h.set_pixels_per_point(2.0);
        h.run();
        if let Ok(img) = h.render() {
            let _ = img.save(dir.join("past-2x.png"));
        }
        h.set_pixels_per_point(1.0);
        h.run();
    }
    h.get_by_label("Cloth 1 175").scroll_to_me();
    h.run();
    h.get_by_label("Cloth 1 175").click();
    settle(&mut h);
    assert_eq!(field(&mut h, &key).integer("Cloth1Color"), Some(175));
}

#[test]
fn sound_play_styles_set_aurora_s_fields_and_priority() {
    let Some((mut h, key)) = blueprint_harness("animalcriesday", "sound_styles", ResType::UTS)
    else {
        return;
    };
    h.run();
    let int = |h: &mut Harness<'_, Moonglow>, l: &str| field(h, &key).integer(l);
    page(&mut h, "Advanced");
    h.run();
    // Four sounds: no seamless looping (Aurora greys it).
    assert!(h.get_by_label("Seamlessly looping").accesskit_node().is_disabled());
    h.get_by_label("Once").click();
    h.run();
    assert_eq!((int(&mut h, "Looping"), int(&mut h, "Continuous")), (Some(0), Some(0)));
    assert_eq!(int(&mut h, "Priority"), Some(20), "a positional single shot");
    page(&mut h, "Positioning");
    h.run();
    h.get_by_label("Plays everywhere in area").click();
    h.run();
    assert_eq!(int(&mut h, "Priority"), Some(19), "an area-wide single shot");
}

#[test]
fn blueprint_editor_pages_draw_nothing_over_anything_else() {
    // Every page of every editor, roomy and narrow (a tab beside the
    // palette and tree).
    let editors = [
        ("nw_bandit001", ResType::UTC),
        ("nw_arhe001", ResType::UTI),
        ("plc_chest1", ResType::UTP),
        ("nw_door_ttr_01", ResType::UTD),
        ("trackstrigger", ResType::UTT),
        ("nw_verminbeet", ResType::UTE),
        ("nw_storebar01", ResType::UTM),
        ("animalcriesday", ResType::UTS),
        ("nw_waypoint001", ResType::UTW),
    ];
    let mut found = Vec::new();
    // (The wheel's turns down the pages: one at least for each page.)
    let mut walked = 0;
    let all: usize = editors.iter().map(|(_, t)| mg_ui::blueprint::pages(*t).len()).sum();
    for (name, t) in editors {
        let copy = format!("over_{}", t.extension().unwrap_or("x"));
        let Some((mut h, key)) = blueprint_harness(name, &copy, t) else { return };
        if t == ResType::UTC {
            // A human of parts (the bandit is one model), for the body
            // parts on the Appearance page.
            h.run();
            h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
                "appearance",
                vec![mg_edit::Edit::SetField {
                    key,
                    path: mg_edit::GffPath::root(),
                    label: "Appearance_Type".into(),
                    value: Some(mg_gff::Value::Word(6)),
                }],
            )));
        }
        for size in [
            egui::vec2(1280.0, 800.0),
            egui::vec2(1000.0, 800.0),
            egui::vec2(800.0, 700.0),
            egui::vec2(600.0, 700.0),
            egui::vec2(3440.0, 1440.0),
        ] {
            h.set_size(size);
            // (At 3440 the window as wide as the screen: its pages side
            // by side in columns, M4's U10.)
            if size.x > 3000.0 {
                let at = h.state().dock.find_tab(&Tab::Blueprint(key)).unwrap();
                if let Some(state) = h.state_mut().dock.get_window_state_mut(at.surface) {
                    state
                        .set_position(egui::pos2(10.0, 40.0))
                        .set_size(size - egui::vec2(20.0, 80.0));
                }
            }
            // Each page brought to the top, then walked down its whole
            // height by the wheel (the pages on one scroll, M4's U9), until
            // the page after it is at the top.
            let pages = mg_ui::blueprint::pages(t);
            for page in pages.iter() {
                let at = |h: &Harness<'_, Moonglow>| {
                    h.state().blueprint_pages.get(&(key, mg_edit::GffPath::root())).copied()
                };
                h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
                settle(&mut h);
                let mut steps = 0;
                let mut prev = None;
                loop {
                    for o in overlapping(&h) {
                        found.push(format!("{t:?} {page} at {}: {o}", size.x));
                    }
                    // (A page walked until the page after it is at the top,
                    // or the scroll goes no further: the last page, or every
                    // page where the pages stand in columns all in view.)
                    let seen = (at(&h) == Some(page)).then(|| in_page(&h, page).rect());
                    let stopped = steps > 0 && seen.is_some() && seen == prev;
                    if seen.is_none() || stopped || steps > 40 {
                        break;
                    }
                    prev = seen;
                    let seen = seen.unwrap();
                    // (In the page's left margin: a list on the page
                    // takes the wheel over it.)
                    // (Near its top: the part of it in sight may be a
                    // sliver at the scroll's top edge.)
                    h.hover_at(egui::pos2(seen.left() + 6.0, seen.top() + 12.0));
                    h.event(egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -(seen.height() * 0.8).max(40.0)),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers: egui::Modifiers::NONE,
                    });
                    h.run_steps(8);
                    steps += 1;
                }
                assert!(steps <= 40, "{t:?} {page} at {}: walked to its end", size.x);
                walked += steps;
            }
        }
    }
    assert!(found.is_empty(), "drawn over each other:\n{}", found.join("\n"));
    assert!(walked >= 5 * all, "every page walked at each size: {walked} turns, {all} pages");
}

/// The Creature Wizard offers the racial types that have a name (not
/// racialtypes.2da's DELETED and INVALID_RACE rows), and a monster's race,
/// whose portraits are of no gender, has portraits to choose from.
#[test]
fn the_creature_wizard_offers_real_races_and_monsters_portraits() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-creature-wizard-races");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    app.creature_wizard = Some(Default::default());
    let mut h = harness(app, 1000.0, 900.0);
    h.run();
    let next = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("Next >").click();
        h.run();
    };
    next(&mut h);
    assert!(h.query_by_label("DELETED").is_none() && h.query_by_label("INVALID_RACE").is_none());
    h.get_by_label("Outsider").click();
    h.run();
    next(&mut h);
    next(&mut h);
    // Appearance and Portrait: one is chosen, and Next goes on.
    let w = h.state().creature_wizard.as_ref().unwrap();
    assert_eq!(w.race, Some(20));
    assert!(w.portrait.is_some() && !w.no_portraits, "an outsider has portraits");
    next(&mut h);
    assert_eq!(h.state().creature_wizard.as_ref().unwrap().page, 4);
}

/// A placeable's Properties open a gallery of every appearance in
/// placeables.2da at its own: a click on a neighbour gives it that one.
#[test]
fn a_placeable_s_appearance_is_chosen_from_pictures() {
    let Some((mut h, _area)) = area_harness("appearances") else { return };
    let key = ResKey::parse("my_chest", ResType::UTP).unwrap();
    {
        let app = h.state_mut();
        let stock = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let data = app.game.as_deref().unwrap().resman.get(&stock).unwrap().into_owned();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
            "copy",
            vec![mg_edit::Edit::SetResource { key, data: Some(data) }],
        )));
        app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    }
    h.run_steps(5);
    let was = field(&mut h, &key).integer("Appearance").unwrap();
    h.get_by_label("Gallery…").click();
    h.run_steps(30);
    // The row after its own, by its name in the table.
    let next = {
        let game = h.state().game.as_deref().unwrap();
        let cols = mg_rules::ChoiceColumns { name: Some("StrRef"), label: Some("Label") };
        let all = game.choices("placeables", cols).unwrap();
        let at = all.iter().position(|c| c.row as i64 == was).unwrap();
        all[at + 1].clone()
    };
    if let Some(dir) = shot_dir("ui-appearances") {
        let img = h.render().expect("render");
        img.save(dir.join("appearances.png")).unwrap();
    }
    let tile = |n: &egui_kittest::Node<'_>| n.rect().height() > 90.0;
    h.get_all_by_label(&next.text).find(tile).expect("the next appearance's picture").click();
    h.run_steps(3);
    assert_eq!(field(&mut h, &key).integer("Appearance"), Some(next.row as i64));
    assert!(h.state().dock.find_tab(&Tab::PlaceableGallery).is_some(), "the gallery stays, a tab");
    assert!(h.query_by_label_contains("Click to apply this appearance to my_chest.utp").is_some());
}

/// The Appearance Gallery opens scrolled to the object's own appearance,
/// however far down its table that is: at the top of the pictures, not
/// a pixel further per row (GitHub issue 32: the scroll took the rows'
/// own spacing for the scroll area's).
#[test]
fn the_gallery_opens_at_a_far_appearance() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "far_chest", ResType::UTP) else {
        return;
    };
    let far = {
        let game = h.state().game.as_deref().unwrap();
        let cols = mg_rules::ChoiceColumns { name: Some("StrRef"), label: Some("Label") };
        let all = game.choices("placeables", cols).unwrap();
        all[all.len() * 2 / 3].clone()
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "far",
        vec![mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "Appearance".into(),
            value: Some(mg_gff::Value::Dword(far.row as u32)),
        }],
    )));
    h.run();
    h.get_by_label("Gallery…").click();
    h.run_steps(4);
    let tile = |n: &egui_kittest::Node<'_>| n.rect().height() > 60.0;
    let chosen = h.get_all_by_label(&far.text).find(tile).expect("its picture, in sight").rect();
    let find = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .rect();
    // (Under the header's Find, the hint strip, 26 high, and the grid's
    // top padding: its row the first in sight.)
    let below = chosen.top() - find.bottom();
    assert!((26.0..=48.0).contains(&below), "{below} points under Find: {chosen:?}");
}

/// The game's blueprint, viewed, takes no typing, and its fields' text is
/// still chosen and copied (Troubletcat's report after 3.1.0: a base
/// item's ResRef, copied for a script, couldn't be once its fields stopped
/// keeping the keyboard): a click in a field keeps the keyboard there;
/// typing, Backspace and pasting change nothing; Ctrl+A and Copy give its
/// text. Its pages still open, and a list's search still takes what is
/// typed.
#[test]
fn a_viewed_blueprint_s_fields_take_no_typing() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-viewed-typing");
    let mut app = game_app(&root, None);
    app.open_module(&sample_module(&dir));
    let key = ResKey::parse("nw_waypoint001", ResType::UTW).unwrap();
    let data = app.game.as_ref().unwrap().resman.get(&key).unwrap().into_owned();
    let tag = {
        let g = Gff::read(&data).unwrap();
        String::from_utf8(g.root.string("Tag").unwrap().to_vec()).unwrap()
    };
    app.ws.as_mut().unwrap().view(key, Gff::read(&data).unwrap());
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    close_tab(&mut app, &Tab::ModuleProperties);
    let mut h = harness(app, 1000.0, 800.0);
    h.run();
    assert!(h.query_by_label_contains("shown to look at").is_some(), "viewed");
    h.get_all_by_value(&tag).next().unwrap().click();
    h.run();
    assert!(h.ctx.memory(|m| m.focused()).is_some(), "the field keeps the keyboard");
    h.event(egui::Event::Text("X".into()));
    h.event(egui::Event::Paste("Y".into()));
    h.run();
    press_now(&mut h, egui::Modifiers::NONE, egui::Key::Backspace);
    h.run();
    assert_eq!(h.get_all_by_value(&tag).count(), 2, "nothing typed in it");
    assert!(h.query_by_value(&format!("{tag}X")).is_none());
    assert!(h.query_by_label_contains("Not changed").is_none(), "nothing tried to change");
    // Its text chosen and copied.
    press_now(&mut h, egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Copy);
    h.step();
    let copied: Vec<String> = (h.output().platform_output.commands.iter())
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(copied, std::slice::from_ref(&tag), "its text copied");
    h.run();
    // Its pages open.
    page(&mut h, "Advanced");
    h.run();
    assert_eq!(
        h.state().blueprint_pages.get(&(key, mg_edit::GffPath::root())).copied(),
        Some("Advanced")
    );
    // A store's inventory, viewed: its item search is typed in.
    let store = ResKey::parse("nw_storebar01", ResType::UTM).unwrap();
    {
        let app = h.state_mut();
        let data = app.game.as_ref().unwrap().resman.get(&store).unwrap().into_owned();
        app.ws.as_mut().unwrap().view(store, Gff::read(&data).unwrap());
        app.blueprint_pages.insert((store, mg_edit::GffPath::root()), "Inventory");
        app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(store)));
    }
    h.run_steps(3);
    let find = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get_all(egui_kittest::kittest::by().predicate(find)).last().unwrap().click();
    h.run();
    h.event(egui::Event::Text("torch".into()));
    h.run();
    assert!(h.query_all_by_value("torch").next().is_some(), "the search takes it");
}

/// An item's model is its own Preview panel's (M4's U11; the Appearance
/// page showed it in the page): the panel beside its tab draws it, with
/// the model viewer's header (Pop Out in its More), and the Appearance
/// page draws no viewer of its own; each of the sword's parts as
/// pictures.
#[test]
fn an_item_s_model_is_its_preview_panel_s() {
    let Some((mut h, _area)) = area_harness("item-model") else { return };
    let key = ResKey::parse("nw_wswls001", ResType::UTI).unwrap();
    {
        let app = h.state_mut();
        let data = app.game.as_ref().unwrap().resman.get(&key).unwrap();
        app.ws.as_mut().unwrap().view(key, mg_gff::Gff::read(&data).unwrap());
        app.blueprint_pages.insert((key, mg_edit::GffPath::root()), "Appearance");
        app.settings.window_places = vec![("item".to_string(), "middle".to_string())];
        app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    }
    settle(&mut h);
    let source = mg_ui::model_view::Source::Resource(key);
    assert!(h.state().model_views[&source].holds_targets(), "drawn");
    let header = mg_uikit::header::records(&h.ctx, mg_ui::model_view::MODEL_HEADER);
    assert_eq!(header.len(), 1, "one viewer");
    assert!(right_dock_rect(&h).contains_rect(header[0].row), "in the Preview panel");
    let places = mg_uikit::header::places(&h.ctx, mg_ui::model_view::MODEL_HEADER);
    assert!(places.iter().any(|(n, _)| n == "Pop Out"), "Pop Out in it: {places:?}");
    assert!(h.query_by_label_contains("No game data").is_none());
    // Each of the sword's parts as pictures.
    assert!(h.query_all_by_label_contains("Top ").count() > 1);
}

/// A placeable's and a door's model is their Preview panel's (M4's U11;
/// their Basic page showed it beside the fields in a wide window): at 800
/// and at 1900 the panel beside the tab draws it and the Basic page has
/// its Preview button and no viewer; the tab closed, no viewer is drawn.
#[test]
fn a_placeable_s_and_a_door_s_model_is_their_preview_panel_s() {
    let Some((mut h, _area)) = area_harness("situated-model") else { return };
    for (name, restype) in [("plc_chest1", ResType::UTP), ("nw_door_ttr_01", ResType::UTD)] {
        let key = ResKey::parse(name, restype).unwrap();
        {
            let app = h.state_mut();
            let data = app.game.as_ref().unwrap().resman.get(&key).unwrap();
            app.ws.as_mut().unwrap().view(key, mg_gff::Gff::read(&data).unwrap());
            app.blueprint_pages.insert((key, mg_edit::GffPath::root()), "Basic");
            // (As a tab of the middle: as wide as the window lets it be.)
            let kind = if restype == ResType::UTP { "placeable" } else { "door" };
            app.settings.window_places = vec![(kind.to_string(), "middle".to_string())];
            app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
        }
        let source = mg_ui::model_view::Source::Resource(key);
        for width in [800.0, 1900.0] {
            h.set_size(egui::vec2(width, 1000.0));
            settle(&mut h);
            let headers = h.query_all_by_label(mg_ui::model_view::MODEL_HEADER).count();
            assert_eq!(headers, 1, "{key} at {width}: one viewer");
            let header = mg_uikit::header::records(&h.ctx, mg_ui::model_view::MODEL_HEADER);
            assert!(right_dock_rect(&h).contains_rect(header[0].row), "{key} at {width}: docked");
            assert!(h.state().model_views[&source].holds_targets(), "{key} at {width}: drawn");
            assert!(apart_all(&h, "Preview").next().is_some(), "{key} at {width}: its button");
            assert!(h.query_by_label_contains("No game data").is_none(), "{key}");
        }
        let tab = h.state().dock.find_tab(&Tab::Blueprint(key)).unwrap();
        h.state_mut().dock.remove_tab(tab);
        settle(&mut h);
        let header = h.query_by_label(mg_ui::model_view::MODEL_HEADER);
        assert!(header.is_none(), "{key}: closed again");
    }
}

/// Shown on a woman, an armor and a cloak are her models, and the armor's
/// inventory icon the one her inventory shows.
#[test]
fn armor_and_cloaks_are_shown_on_a_woman_when_asked() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let game = game_data(&root);
    let read = |name: &str| {
        Gff::read(&game.resman.get(&ResKey::parse(name, ResType::UTI).unwrap()).unwrap())
            .unwrap()
            .root
    };
    let cloak = read("nw_maarcl055");
    let model = |female| mg_preview::item_on(&game, &cloak, female).unwrap().base.model;
    assert!(model(false).starts_with("pmh0_cloak_"), "{}", model(false));
    assert!(model(true).starts_with("pfh0_cloak_"), "{}", model(true));
    let armor = read("nw_aarcl001");
    let parts = |female| {
        let p = mg_preview::item_on(&game, &armor, female).unwrap();
        std::iter::once(p.base.model)
            .chain(p.parts.into_iter().map(|p| p.model))
            .collect::<Vec<_>>()
    };
    assert!(parts(false).iter().any(|m| m.starts_with("pmh0_")));
    assert!(parts(true).iter().any(|m| m.starts_with("pfh0_")), "{:?}", parts(true));
    assert!(!parts(true).iter().any(|m| m.starts_with("pmh0_chest")));
}

/// The pictures shown: images, and "(no picture)" where none could be
/// drawn (a harness without a GPU makes none).
fn pictures_shown(h: &Harness<'_, Moonglow>) -> usize {
    h.query_all_by_role(egui::accesskit::Role::Image).count()
        + h.query_all_by_label("(no picture)").count()
}

/// The pointer resting on the first list whose value `value` accepts:
/// how many more pictures that shows (the pointer moved off it first),
/// and how many more were made.
fn picture_on_hover(h: &mut Harness<'_, Moonglow>, value: &dyn Fn(&str) -> bool) -> (usize, usize) {
    h.hover_at(egui::pos2(1.0, 1.0));
    h.run_steps(10);
    // (The pictures in sight made first, a few milliseconds' worth a frame.)
    let deadline = std::time::Instant::now() + SETTLE_TIME;
    while h.state().thumbnails.waiting() + h.state().thumbnails.reading() > 0 {
        assert!(std::time::Instant::now() < deadline, "the pictures in sight are made");
        h.run_steps(1);
    }
    let (without, made) = (pictures_shown(h), h.state().thumbnails.drawn);
    let at = h
        .get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| n.accesskit_node().value().as_deref().is_some_and(value))
        .unwrap_or_else(|| panic!("no such list"))
        .rect()
        .center();
    h.hover_at(at);
    h.run_steps(90);
    (pictures_shown(h) - without, (h.state().thumbnails.drawn - made) as usize)
}

/// A door's Appearance Type and Generic Appearance lists show the door's
/// picture beside the row the pointer rests on, as a placeable's and a
/// creature's do (GitHub issue 7): here the chosen one's, the pointer on
/// the list's box.
#[test]
fn a_door_s_appearance_lists_show_its_picture() {
    let Some((mut h, key)) = blueprint_harness("nw_door_strong", "door_pictures", ResType::UTD)
    else {
        return;
    };
    h.run();
    let game = h.state().game.clone().unwrap();
    let name = |table: &str, name: &str, label: &str, row: i64| {
        let columns = mg_rules::ChoiceColumns { name: Some(name), label: Some(label) };
        let choices = game.choices(table, columns).unwrap();
        choices.into_iter().find(|c| c.row as i64 == row).unwrap().text
    };
    let door = field(&mut h, &key);
    let generic = door.integer("GenericType_New").or(door.integer("GenericType")).unwrap();
    let generic = name("genericdoors", "Name", "Label", generic);
    let (shown, made) = picture_on_hover(&mut h, &|v| v == generic);
    assert_eq!((shown, made), (1, 1), "the generic door's picture, made");
    // (The tileset's door, none: the generic one has no model of its own.)
    let kind = name("doortypes", "StringRefGame", "Label", 0);
    let (shown, _) = picture_on_hover(&mut h, &|v| v == kind);
    assert_eq!(shown, 1, "the door type's picture, or that it has none");
}

/// An item's Appearance lists show the item as it would be with the row
/// the pointer rests on (GitHub issue 7): a simple item's model, a
/// weapon's parts, an armor's parts; on a woman, where the page shows it
/// on one, a picture of its own.
#[test]
fn an_item_s_appearance_lists_show_the_item_with_each() {
    for (name, list) in [
        ("nw_it_mring001", &(|v: &str| v.parse::<u32>().is_ok()) as &dyn Fn(&str) -> bool),
        ("nw_wswls001", &|v: &str| v.starts_with("Model ")),
        ("nw_aarcl001", &|v: &str| v.contains("(AC ")),
    ] {
        let Some((mut h, key)) = blueprint_harness(name, &format!("p{}", &name[3..]), ResType::UTI)
        else {
            return;
        };
        h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), "Appearance");
        h.run_steps(4);
        if name == "nw_aarcl001" {
            // (The parts' pictures under the lists open at the armor's
            // torso, which makes the torso's alone once in sight: turned to
            // the neck's, and the pictures made so far forgotten, it is the
            // hover's to make.)
            let toggle = |n: &egui_kittest::Node<'_>| n.accesskit_node().toggled().is_some();
            h.get_all_by_label("Neck").find(toggle).expect("the parts' pictures' Neck").click();
            h.run_steps(2);
            h.state_mut().thumbnails = Default::default();
            h.run_steps(2);
        }
        // (Its icon too; an armor's part, that part alone as well.)
        let (shown, made) = picture_on_hover(&mut h, list);
        let pictures = if name == "nw_aarcl001" { 2 } else { 1 };
        assert_eq!((shown, made), (1 + pictures, pictures), "{name}: the item's picture, made");
        if name == "nw_aarcl001" {
            // On a woman: hers, made anew; on a man again, his, kept.
            h.get_by_label("Female").click();
            h.run_steps(4);
            let (shown, made) = picture_on_hover(&mut h, list);
            assert_eq!((shown, made), (3, 2), "the woman's pictures, made");
            h.get_by_label("Male").click();
            h.run_steps(4);
            let (shown, made) = picture_on_hover(&mut h, list);
            assert_eq!((shown, made), (3, 0), "the man's, as they were made");
        }
    }
}

/// An armor's inventory icon draws each part's layer in the part's own
/// colors where it has them, as the game's inventory does (seen in the
/// client: `reading_inventory_icons`), the other layers in the armor's.
#[test]
fn an_armor_s_icon_takes_its_parts_own_colors() {
    let Some((mut h, _)) = blueprint_harness("nw_aarcl001", "part_colors_icon", ResType::UTI)
    else {
        return;
    };
    h.run_steps(2);
    let game = h.state().game.clone().unwrap();
    let armor =
        Gff::read(&game.resman.get(&ResKey::parse("nw_aarcl001", ResType::UTI).unwrap()).unwrap())
            .unwrap()
            .root;
    let torso =
        mg_rules::items::ARMOR_PARTS.iter().position(|(f, _)| *f == "ArmorPart_Torso").unwrap();
    let mut parted = armor.clone();
    mg_rules::items::set_armor_part_color(
        &mut parted,
        torso,
        mg_rules::items::ArmorChannel::Cloth1,
        Some(44),
    );
    let names = |h: &mut Harness<'_, Moonglow>, item: &mg_gff::Struct| {
        let ctx = h.ctx.clone();
        let layers = h.state_mut().item_icon(&ctx, item);
        layers.iter().map(|p| p.texture.name()).collect::<Vec<_>>()
    };
    let (plain, own) = (names(&mut h, &armor), names(&mut h, &parted));
    assert_eq!(plain.len(), own.len());
    assert!(plain.len() > 1, "{plain:?}");
    for (a, b) in plain.iter().zip(&own) {
        // (A layer's picture is named by its texture and its colors.)
        if a.starts_with("ipm_chest") {
            assert_ne!(a, b, "the chest in the torso's own colors");
        } else {
            assert_eq!(a, b, "the other parts in the armor's");
        }
    }
}

/// Shown on (the item's Appearance page) is Options › General's Show armor
/// and cloaks on a woman, kept in the settings, and the inventory icons of
/// armor are a woman's while it is on (the game has none of a cloak's: a
/// woman's inventory shows the man's).
#[test]
fn shown_on_a_woman_is_kept_and_the_icons_follow_it() {
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "shown_on_kept", ResType::UTI) else {
        return;
    };
    h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), "Appearance");
    h.run_steps(4);
    let game = h.state().game.clone().unwrap();
    let read = |name: &str| {
        Gff::read(&game.resman.get(&ResKey::parse(name, ResType::UTI).unwrap()).unwrap())
            .unwrap()
            .root
    };
    let (armor, cloak) = (read("nw_aarcl001"), read("nw_maarcl055"));
    let names = |h: &mut Harness<'_, Moonglow>, item: &mg_gff::Struct| {
        let ctx = h.ctx.clone();
        let layers = h.state_mut().item_icon(&ctx, item);
        layers.iter().map(|p| p.texture.name()).collect::<Vec<_>>()
    };
    let his = names(&mut h, &armor);
    assert!(!his.is_empty() && his.iter().all(|n| n.starts_with("ipm_")), "{his:?}");
    h.get_by_label("Female").click();
    h.run_steps(4);
    assert!(h.state().settings.armor_on_woman, "kept in the settings");
    let hers = names(&mut h, &armor);
    assert_eq!(hers.len(), his.len());
    assert!(hers.iter().all(|n| n.starts_with("ipf_")), "{hers:?}");
    let cloak_icon = names(&mut h, &cloak);
    assert!(
        !cloak_icon.is_empty() && cloak_icon.iter().all(|n| n.starts_with("icloak_m_")),
        "{cloak_icon:?}"
    );
    // Options open with it, and set it back.
    let mut draft = mg_ui::OptionsDraft::from_settings(&h.state().settings);
    assert!(draft.armor_on_woman);
    draft.armor_on_woman = false;
    let settings = draft.apply(&h.state().settings);
    h.state_mut().settings = settings;
    h.run_steps(4);
    assert!(names(&mut h, &armor).iter().all(|n| n.starts_with("ipm_")));
}

/// The Race and Phenotype beside Shown on: the races players choose and
/// the phenotypes each has, kept in the settings by the race's appearance;
/// the icons stay (they are by gender alone), a body the game lacks shows
/// a human and stays kept, and an armor's parts with no model for the body
/// are named.
#[test]
fn the_body_armor_is_shown_on_is_chosen_beside_shown_on() {
    use mg_preview::Wearer;
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "shown_on_race", ResType::UTI) else {
        return;
    };
    h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), "Appearance");
    h.run_steps(4);
    let bodies = h.state().game.clone().unwrap().player_bodies();
    assert_eq!(bodies.len(), 7, "{bodies:?}");
    let named = |row: usize| bodies.iter().find(|b| b.row == row).unwrap().text.clone();
    let item = h.state().ws.as_ref().unwrap().module.gff(&key).unwrap().unwrap().root;
    let icon = |h: &mut Harness<'_, Moonglow>| {
        let ctx = h.ctx.clone();
        let layers = h.state_mut().item_icon(&ctx, &item);
        layers.iter().map(|p| p.texture.name()).collect::<Vec<_>>()
    };
    let before = icon(&mut h);
    assert_eq!(h.state().wearer(), Wearer::default());
    let choose = |h: &mut Harness<'_, Moonglow>, list: &str, value: &str| {
        let combo = |n: &egui_kittest::Node<'_>| {
            n.accesskit_node().role() == egui::accesskit::Role::ComboBox
        };
        h.get_all_by_label(list).find(combo).unwrap().click();
        h.run_steps(4);
        h.get_all_by_label(value).last().unwrap().click();
        h.run_steps(4);
    };
    choose(&mut h, "Race", &named(0));
    assert_eq!(h.state().settings.armor_race, Some(0));
    assert_eq!(h.state().wearer(), Wearer::new(0, false, 0));
    assert_eq!(icon(&mut h), before, "icons are by gender alone");
    let phenotypes = h.state().game.clone().unwrap().body_phenotypes(0, false);
    let large = phenotypes.iter().find(|p| p.row == 2).unwrap().text.clone();
    choose(&mut h, "Phenotype", &large);
    assert_eq!(h.state().wearer(), Wearer::new(0, false, 2));
    // Options open with it, and set it back.
    let draft = mg_ui::OptionsDraft::from_settings(&h.state().settings);
    assert_eq!((draft.armor_race, draft.armor_phenotype), (Some(0), 2));
    // A part a human of phenotype 0 has and this body has not is said to be
    // missing.
    let game = h.state().game.clone().unwrap();
    let body = h.state().wearer();
    let lacking = ["Torso", "Robe", "Belt", "Pelvis", "Neck", "LShoul", "LBicep", "LThigh"]
        .into_iter()
        .flat_map(|part| (1..=255u8).map(move |n| (format!("ArmorPart_{part}"), n)))
        .find(|(label, n)| {
            let mut tried = item.clone();
            tried.set(label, mg_gff::Value::Byte(*n));
            let missing = |w: &Wearer| !mg_preview::missing_models(&game, &tried, w).is_empty();
            missing(&body) && !missing(&Wearer::default())
        });
    let (label, n) = lacking.expect("a part the body lacks");
    let edit = |value: Option<mg_gff::Value>| {
        let (path, label) = (mg_edit::GffPath::root(), label.clone());
        let edit = mg_edit::Edit::SetField { key, path, label, value };
        mg_ui::Action::Apply(mg_edit::Command::new("part", vec![edit]))
    };
    h.state_mut().actions.push(edit(Some(mg_gff::Value::Byte(n))));
    h.run_steps(4);
    let line = "No model made for this body";
    assert!(h.query_by_label_contains(line).is_some(), "{label} {n}");
    h.state_mut().actions.push(edit(item.get(&label).cloned()));
    h.run_steps(4);
    // A human again is none kept.
    choose(&mut h, "Race", &named(6));
    assert_eq!(h.state().settings.armor_race, None);
    // A body the game lacks: a human shown, the choice kept.
    h.state_mut().settings.armor_race = Some(9999);
    h.run_steps(4);
    assert_eq!(h.state().wearer().appearance, 6);
    assert_eq!(h.state().settings.armor_race, Some(9999));
    // A torso no body has: named, with nothing of what the game draws.
    let (none, said) = ("No model made for this body", "torso 255");
    assert!(h.query_by_label_contains(none).is_none());
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "ArmorPart_Torso".into(),
        value: Some(mg_gff::Value::Byte(255)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("torso", vec![edit])));
    h.run_steps(4);
    let line = format!("{none}: {said}");
    assert!(h.query_by_label_contains(&line).is_some(), "{line}");
}

/// An armor's part is chosen by its picture too: under the Appearance
/// page's lists, a part's models, each alone, opened at the one the armor
/// has; a click gives the armor that one (both legs together).
#[test]
fn an_armor_s_part_is_chosen_by_its_picture() {
    let Some((mut h, key)) = blueprint_harness("nw_aarcl001", "armor_parts", ResType::UTI) else {
        return;
    };
    // (Tall enough for the pictures under the lists to be in sight.)
    h.set_size(egui::vec2(1000.0, 1200.0));
    let at = (egui::pos2(10.0, 10.0), egui::vec2(980.0, 1180.0));
    own_window(&mut h, &Tab::Blueprint(key), at.0, at.1);
    // Each step waits until the page has settled (its pictures are made a
    // few milliseconds' worth a frame, fewer on a busy machine: a part
    // chosen makes every picture in sight again), not for a count of
    // frames, and then for what it looks for.
    let until = |h: &mut Harness<'_, Moonglow>,
                 what: &str,
                 done: &dyn Fn(&Harness<'_, Moonglow>) -> bool| {
        for _ in 0..50 {
            settle(h);
            if done(h) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("{what}: not seen");
    };
    page(&mut h, "Appearance");
    until(&mut h, "the Thighs button", &|h| {
        h.query_by(|n| {
            n.role() == egui::accesskit::Role::Button && n.label().as_deref() == Some("Thighs")
        })
        .is_some()
    });
    let button = egui::accesskit::Role::Button;
    let number = |l: &str| l.parse::<u16>().ok();
    let tiles = |h: &Harness<'_, Moonglow>| -> Vec<u16> {
        h.query_all_by(|n| n.role() == button && n.label().is_some_and(|l| number(&l).is_some()))
            .filter_map(|n| number(&n.accesskit_node().label()?))
            .collect()
    };
    // The thighs' pictures: the armor's own among those in sight.
    h.get_by(|n| n.role() == button && n.label().as_deref() == Some("Thighs")).click();
    let own = field(&mut h, &key).integer("ArmorPart_LThigh").unwrap() as u16;
    until(&mut h, "the armor's own thighs", &|h| tiles(h).contains(&own));
    let other = *tiles(&h).iter().find(|&&n| n != own).unwrap();
    // (Its place as the settled page has it.)
    h.get_by_label(&other.to_string()).click();
    let chosen = |h: &mut Harness<'_, Moonglow>| field(h, &key).integer("ArmorPart_LThigh");
    for _ in 0..50 {
        settle(&mut h);
        if chosen(&mut h) == Some(i64::from(other)) {
            break;
        }
    }
    let s = field(&mut h, &key);
    assert_eq!(s.integer("ArmorPart_LThigh"), Some(i64::from(other)));
    assert_eq!(s.integer("ArmorPart_RThigh"), Some(i64::from(other)), "both legs");
}

/// One creature's class is changed by the rule several creatures' are
/// (`mg_edit::lists::change_class`): not to a class it has already, which
/// its own Classes page let through (the review's B29).
#[test]
fn a_creature_s_class_is_not_made_one_it_has_already() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_twice", ResType::UTC) else {
        return;
    };
    let (fighter, rogue, wizard) = (4, 8, 10);
    let class = |row: i32, level: i16| {
        let mut e = mg_gff::Struct::new(2);
        e.set("Class", mg_gff::Value::Int(row));
        e.set("ClassLevel", mg_gff::Value::Short(level));
        e
    };
    let set = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "ClassList".into(),
        value: Some(mg_gff::Value::List(vec![class(fighter, 3), class(rogue, 2)])),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("classes", vec![set])));
    h.run();
    page(&mut h, "Classes");
    h.run();
    let classes = |h: &mut Harness<'_, Moonglow>| -> Vec<i64> {
        let s = field(h, &key);
        s.list("ClassList").unwrap().iter().map(|c| c.integer("Class").unwrap()).collect()
    };
    let pick = |h: &mut Harness<'_, Moonglow>, from: &str, to: &str| {
        h.get_all_by_value(from).next().expect("the class's list").click();
        h.run();
        // (A long list, laid out where in sight: the row found by the
        // filter.)
        type_into_hint(h, "Filter", to);
        h.get_by_label(to).click();
        h.run();
    };
    // Class 2, the rogue's, to Fighter: refused, and said.
    pick(&mut h, "Rogue", "Fighter");
    assert_eq!(classes(&mut h), [i64::from(fighter), i64::from(rogue)]);
    let said = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().any(|(_, m)| m.contains("has that class already"))
    };
    assert!(said(&h), "{:?}", h.state().log.entries);
    // To Wizard: changed, the field an INT still.
    pick(&mut h, "Rogue", "Wizard");
    assert_eq!(classes(&mut h), [i64::from(fighter), i64::from(wizard)]);
    let s = field(&mut h, &key);
    assert_eq!(s.list("ClassList").unwrap()[1].get("Class"), Some(&mg_gff::Value::Int(wizard)));
}

/// A game blueprint opened to look at draws its controls quiet, the
/// mock's read-only fields: a ticked check box is `text-3`, not the
/// accent an editable one has, and looks the same under the pointer.
#[test]
fn a_viewed_blueprint_s_check_boxes_are_quiet() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    // The fills of the box of the check box labeled `label`.
    let box_fills = |h: &Harness<'_, Moonglow>, label: &str| -> Vec<egui::Color32> {
        let r = h.get_all_by_label(label).last().unwrap().rect();
        let square = egui::Rect::from_min_size(r.left_top(), egui::vec2(16.0, r.height()));
        drawn(h)
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(b) if square.contains_rect(b.rect) && b.rect.width() < 16.0 => {
                    Some(b.fill)
                }
                _ => None,
            })
            .collect()
    };
    for light in [false, true] {
        // Editable: the accent.
        let Some((mut h, _)) = blueprint_harness("plc_chest1", "quiet_edit", ResType::UTP) else {
            return;
        };
        h.state_mut().settings.light_theme = light;
        settle(&mut h);
        let t = mg_uikit::tokens(&h.ctx);
        assert!(box_fills(&h, "Useable").contains(&t.accent_fill), "editable ({light})");
        // Viewed: quiet, under the pointer too.
        let dir = mg_testkit::scratch_dir("ui-viewed-quiet");
        let mut app = game_app(&root, None);
        app.open_module(&sample_module(&dir));
        app.settings.light_theme = light;
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let data = app.game.as_ref().unwrap().resman.get(&key).unwrap().into_owned();
        app.ws.as_mut().unwrap().view(key, Gff::read(&data).unwrap());
        app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
        close_tab(&mut app, &Tab::ModuleProperties);
        let mut h = harness(app, 1000.0, 800.0);
        settle(&mut h);
        assert!(h.query_by_label_contains("shown to look at").is_some(), "viewed");
        let fills = box_fills(&h, "Useable");
        assert!(fills.contains(&t.text_3), "quiet ({light}): {fills:?}");
        assert!(!fills.contains(&t.accent_fill), "not the accent ({light})");
        h.hover_at(h.get_all_by_label("Useable").last().unwrap().rect().center());
        settle(&mut h);
        assert_eq!(box_fills(&h, "Useable"), fills, "the same under the pointer ({light})");
        assert!(!box_fills(&h, "Useable").contains(&t.accent_fill_hover));
    }
}

/// The small button of that name in a form's field (the toolbar's own
/// New is at the top of the window).
fn field_button<'t>(h: &'t Harness<'_, Moonglow>, name: &'t str) -> Option<egui_kittest::Node<'t>> {
    h.query_all_by_label(name).rfind(|n| n.rect().top() > 60.0)
}

/// Gives a blueprint's Conversation field `name` (none: empty).
fn give_conversation(h: &mut Harness<'_, Moonglow>, key: ResKey, name: &str) {
    let value = mg_gff::Value::resref(ResRef::from_str(name).unwrap());
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Conversation".into(),
        value: Some(value),
    };
    h.state_mut()
        .ws
        .as_mut()
        .unwrap()
        .apply(mg_edit::Command::new("conversation", vec![edit]))
        .unwrap();
    h.run();
}

/// An object's Conversation field with nothing in it has New: it makes
/// the conversation (named after the blueprint), gives it to the object
/// and opens it, in one Undo step; with a name in the field, Edit opens
/// that conversation as before.
#[test]
fn an_empty_conversation_field_makes_a_new_conversation_with_new() {
    let Some((mut h, key)) = blueprint_harness("nw_chicken", "mg_hen", ResType::UTC) else {
        return;
    };
    give_conversation(&mut h, key, "");
    settle(&mut h);
    let dlg = ResKey::parse("mg_hen", ResType::DLG).unwrap();
    assert!(field_button(&h, "New").is_some(), "New, with the field empty");
    field_button(&h, "New").expect("New").click();
    settle(&mut h);
    // The New Conversation window, the blueprint's name in it.
    h.get_by_label("Create").click();
    settle(&mut h);
    let ws = h.state().ws.as_ref().unwrap();
    assert!(ws.module.contains(&dlg), "the conversation is in the module");
    assert!(h.state().dock.find_tab(&Tab::Dialog(dlg)).is_some(), "and open");
    assert_eq!(field(&mut h, &key).resref("Conversation").unwrap().to_string(), "mg_hen");
    // The field says Edit now.
    assert!(field_button(&h, "Edit").is_some());
    // One step takes both back.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert_eq!(field(&mut h, &key).resref("Conversation").unwrap().to_string(), "");
    assert!(field_button(&h, "New").is_some(), "New again");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert_eq!(field(&mut h, &key).resref("Conversation").unwrap().to_string(), "mg_hen");
}

/// Edit opens the conversation the field names, as it did.
#[test]
fn a_named_conversation_is_opened_with_edit() {
    let Some((mut h, key)) = blueprint_harness("nw_chicken", "mg_hen_edit", ResType::UTC) else {
        return;
    };
    let dlg = ResKey::parse("mg_talk_a", ResType::DLG).unwrap();
    h.state_mut()
        .ws
        .as_mut()
        .unwrap()
        .apply(mg_edit::Command::new(
            "talk",
            vec![mg_edit::Edit::SetResource {
                key: dlg,
                data: Some(mg_module::dialog::new_dialog().to_bytes().unwrap()),
            }],
        ))
        .unwrap();
    give_conversation(&mut h, key, "mg_talk_a");
    settle(&mut h);
    assert!(field_button(&h, "New").is_none(), "a conversation the module has");
    field_button(&h, "Edit").expect("Edit").click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&Tab::Dialog(dlg)).is_some());
}

/// A placeable's Advanced page has New too, and a name nothing has is
/// offered to be made.
#[test]
fn a_placeable_makes_its_conversation_and_a_missing_one_is_offered() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "mg_chest_talk", ResType::UTP) else {
        return;
    };
    give_conversation(&mut h, key, "");
    page(&mut h, "Advanced");
    settle(&mut h);
    field_button(&h, "New").expect("New").click();
    settle(&mut h);
    h.get_by_label("Create").click();
    settle(&mut h);
    let dlg = ResKey::parse("mg_chest_talk", ResType::DLG).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert_eq!(field(&mut h, &key).resref("Conversation").unwrap().to_string(), "mg_chest_talk");
    // A name no conversation has: New, with that name.
    // (The conversation's window over the form: closed.)
    close_tab(h.state_mut(), &Tab::Dialog(dlg));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    give_conversation(&mut h, key, "not_there_yet");
    page(&mut h, "Advanced");
    settle(&mut h);
    field_button(&h, "New").expect("New").click();
    settle(&mut h);
    h.get_by_label("Create").click();
    settle(&mut h);
    let made = ResKey::parse("not_there_yet", ResType::DLG).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&made));
}

/// A door blueprint's Advanced page has New with the field empty too.
#[test]
fn a_door_makes_its_conversation_with_new() {
    let Some((mut h, key)) = blueprint_harness("nw_door_ttr_01", "mg_door_talk", ResType::UTD)
    else {
        return;
    };
    give_conversation(&mut h, key, "");
    page(&mut h, "Advanced");
    settle(&mut h);
    let new = field_button(&h, "New").expect("New with the field empty");
    assert!(!new.accesskit_node().is_disabled());
    new.click();
    settle(&mut h);
    h.get_by_label("Create").click();
    settle(&mut h);
    let dlg = ResKey::parse("mg_door_talk", ResType::DLG).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert!(h.state().dock.find_tab(&Tab::Dialog(dlg)).is_some());
    assert_eq!(field(&mut h, &key).resref("Conversation").unwrap().to_string(), "mg_door_talk");
}

/// A creature placed in an area: its Properties' New makes the
/// conversation, sets the instance's field in the area's GIT and opens
/// it, one Undo step for both (Redo puts both back); the blueprint it was
/// placed from is not touched.
#[test]
fn a_placed_creature_makes_its_conversation_with_new() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("placed-conversation") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let bp = ResKey::parse("mg_hen_bp", ResType::UTC).unwrap();
    let path = mg_edit::GffPath::root().item("Creature List", 0);
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named("nw_chicken", ResType::UTC).unwrap().into_owned();
        let mut creature = Gff::read(&data).unwrap().root;
        creature.set("Conversation", mg_gff::Value::resref(ResRef::EMPTY));
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTC, &creature, at, &[]).unwrap();
        let make = mg_edit::Edit::SetResource { key: bp, data: Some(data) };
        let put = mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Creature List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![make, put])));
        app.blueprint_pages.insert((git, path.clone()), "Basic");
        app.actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
    }
    h.run_steps(4);
    let at = h.state().dock.find_tab(&Tab::Instance { area, path: path.clone() }).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(20.0, 60.0)).set_size(egui::vec2(1000.0, 700.0));
    }
    settle(&mut h);
    let blueprint_before = field(&mut h, &bp);
    let placed = |h: &mut Harness<'_, Moonglow>| {
        let root = field(h, &git);
        path.get(&root).unwrap().resref("Conversation").unwrap().to_string()
    };
    let depth = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().undo_depth();
    let before = depth(&h);
    field_button(&h, "New").expect("New on the instance").click();
    settle(&mut h);
    h.get_by_label("Create").click();
    settle(&mut h);
    let name = placed(&mut h);
    assert!(!name.is_empty(), "the instance's field is set");
    let dlg = ResKey::parse(&name, ResType::DLG).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert!(h.state().dock.find_tab(&Tab::Dialog(dlg)).is_some(), "the editor is open");
    assert_eq!(depth(&h), before + 1, "one command for both");
    assert_eq!(field(&mut h, &bp), blueprint_before, "the blueprint is as it was");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(depth(&h), before, "one Undo takes both");
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert_eq!(placed(&mut h), "");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&dlg));
    assert_eq!(placed(&mut h), name);
    assert_eq!(field(&mut h, &bp), blueprint_before);
}

/// A creature's Properties window writes its feats sorted by name at its
/// OK, changed or not, as Aurora's does (`levelup/featsort-*.mod`); its
/// Cancel leaves them as they were, and Undo takes the sort back alone.
#[test]
fn a_creature_s_ok_sorts_its_feats_by_name() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_ui_harness("feats-sorted") else { return };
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
        let mut c = instance(&placing, ResType::UTC, &utc, at, &[]).unwrap();
        // (Its feats as they were before Aurora's OK of the capture:
        // the Weapon Proficiencies before Quick to Master, Shield
        // Proficiency, Toughness and Weapon Focus; then Bullheaded, Bull's
        // Strength, Favored Enemy: Halflings and Half-Orcs, out of order.)
        let feat = |row: u16| {
            let mut e = mg_gff::Struct::new(1);
            e.set("Feat", mg_gff::Value::Word(row));
            e
        };
        let rows = [0, 2, 3, 4, 44, 45, 46, 258, 32, 40, 123, 380, 478, 264, 266];
        c.set("FeatList", mg_gff::Value::List(rows.map(feat).to_vec()));
        c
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
    let feats = |h: &mut Harness<'_, mg_ui::Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let c = path.get(&ws.doc(&git).unwrap().root).cloned().unwrap();
        c.list("FeatList").unwrap().iter().filter_map(|f| f.integer("Feat")).collect::<Vec<_>>()
    };
    let before = vec![0, 2, 3, 4, 44, 45, 46, 258, 32, 40, 123, 380, 478, 264, 266];
    let tab = Tab::Instance { area, path: path.clone() };
    // Cancel: as they were.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    settle(&mut h);
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    assert_eq!(feats(&mut h), before);
    // OK with nothing changed: in Aurora's order.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    settle(&mut h);
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    assert_eq!(feats(&mut h), [0, 2, 3, 4, 380, 478, 264, 266, 258, 32, 40, 123, 44, 45, 46]);
    // Undo: the sort alone, the creature still placed.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(feats(&mut h), before);
}

/// With the parts side by side, the gallery gets all the room left
/// below the buttons, even when a resize wraps another row of buttons.
#[test]
fn creature_part_pictures_fill_the_column_down_to_the_last_list() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "part_height", ResType::UTC) else {
        return;
    };
    settle(&mut h);
    let set = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Appearance_Type".into(),
        value: Some(mg_gff::Value::Word(6)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Human", vec![set])));
    h.set_size(egui::vec2(1340.0, 1240.0));
    let mut tops = Vec::new();
    for width in [1300.0, 940.0] {
        own_window(&mut h, &Tab::Blueprint(key), egui::pos2(20.0, 40.0), egui::vec2(width, 1190.0));
        page(&mut h, "Appearance");
        settle(&mut h);
        let foot = label_node(&h, "Left foot").rect().center().y;
        let last = h
            .get_all_by_role(egui::accesskit::Role::ComboBox)
            .map(|n| n.rect())
            .find(|r| (r.center().y - foot).abs() < 6.0)
            .expect("last body part list");
        let head = h.get_by_label("Head 1").rect();
        let bar = h
            .query_all_by(|n| n.role() == egui::accesskit::Role::ScrollBar)
            .map(|n| n.rect())
            .find(|r| r.left() > head.right() && (r.top() - head.top()).abs() < 8.0)
            .expect("gallery scrollbar");
        assert!((bar.bottom() - last.bottom()).abs() < 3.0, "width {width}: {bar:?} vs {last:?}");
        tops.push(bar.top() - last.top());
    }
    assert!(tops[1] > tops[0], "more rows of buttons at the narrower width: {tops:?}");
}

/// An extra head in the user's override sorts last. The cell carries
/// its model number through to the Word field, even beyond the byte.
#[test]
fn creature_part_pictures_choose_a_custom_head_beyond_255() {
    let root = mg_testkit::corpus!();
    let user = mg_testkit::scratch_dir("ui-head-picture-wide");
    std::fs::create_dir_all(user.join("override")).unwrap();
    {
        let app = game_app(&root, None);
        let game = app.game.as_deref().unwrap();
        let model = game.resman.get_named("pmh0_head001", ResType::MDL).unwrap();
        std::fs::write(user.join("override/pmh0_head65535.mdl"), model.as_ref()).unwrap();
    }
    let Some((mut h, key)) =
        blueprint_harness_with("nw_bandit001", "wide_picture", ResType::UTC, Some(user))
    else {
        return;
    };
    settle(&mut h);
    let set = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Appearance_Type".into(),
        value: Some(mg_gff::Value::Word(6)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Human", vec![set])));
    h.set_size(egui::vec2(1200.0, 1024.0));
    own_window(&mut h, &Tab::Blueprint(key), egui::pos2(10.0, 10.0), egui::vec2(1180.0, 1000.0));
    page(&mut h, "Appearance");
    h.get_by_label("Head 1").click();
    settle(&mut h);
    h.key_press(egui::Key::End);
    settle(&mut h);
    h.get_by_label("Head 65535").click();
    settle(&mut h);
    let changed = field(&mut h, &key);
    assert_eq!(changed.integer("Appearance_Head"), Some(255));
    assert_eq!(changed.integer("xAppearance_Head"), Some(65535));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(mg_rules::items::part_number(&field(&mut h, &key), "Appearance_Head"), Some(1));
}
