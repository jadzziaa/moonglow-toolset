//! Tiles: terrain brushes, tile tools, the tile gallery, tile properties
//! and resizing an area.

use crate::common::*;

/// A tileset with holes in the tileset editor (a builder's big old
/// tileset, merged by hand): a tile without its section, and one without
/// `Model=`, are said to be holes in the list and over their fields, a
/// terrain's missing section over the Terrains page; a model typed into a
/// hole fills it in.
#[test]
fn a_tileset_s_holes_are_shown_in_its_editor() {
    let dir = mg_testkit::scratch_dir("ui-tileset-holes");
    let path = dir.join("zzh01.set");
    let text = "[GENERAL]\r\nName=zzh01\r\n[TERRAIN TYPES]\r\nCount=3\r\n[TERRAIN0]\r\nName=Grass\r\n[TERRAIN2]\r\nName=Water\r\n\
                [CROSSER TYPES]\r\nCount=0\r\n[PRIMARY RULES]\r\nCount=0\r\n[SECONDARY RULES]\r\n\
                Count=0\r\n[TILES]\r\nCount=3\r\n[TILE0]\r\nModel=zzh01_a01_01\r\nTopLeft=Grass\r\n\
                [TILE2]\r\nWalkMesh=msb01\r\n[GROUPS]\r\nCount=0\r\n";
    std::fs::write(&path, text).unwrap();
    let mut h = harness(Moonglow::new(None, Box::new(NoDialogs::default())), 1300.0, 900.0);
    h.run();
    mg_ui::tileset_view::open_path(h.state_mut(), path);
    h.run();
    let t = h.state().tilesets[0].tileset().expect("read").clone();
    assert_eq!(t.missing_sections, ["TERRAIN1", "TILE1"]);
    h.get_by_label("Terrains and Crossers").click();
    h.run();
    assert!(h.query_by_label_contains("the file has no [TERRAIN1]").is_some());
    h.get_by_label("Tiles").click();
    h.run();
    assert!(h.query_by_label_contains("a hole: no [TILE1] section").is_some());
    assert!(h.query_by_label_contains("a hole: no Model=").is_some());
    assert!(h.query_by_label_contains("A hole").is_none(), "no tile chosen yet");
    h.state_mut().tilesets[0].tile = Some(1);
    h.run();
    assert!(h.query_by_label_contains("A hole: no [TILE1] section. The game draws").is_some());
    h.state_mut().tilesets[0].tile = Some(0);
    h.run();
    assert!(h.query_by_label_contains("A hole").is_none(), "a whole tile");
    // A model typed into the hole fills it in.
    h.state_mut().tilesets[0].change(|f| f.set("TILE1", "Model", "zzh01_a02_01"));
    h.run();
    let t = h.state().tilesets[0].tileset().unwrap().clone();
    assert_eq!(t.tiles[1].model, "zzh01_a02_01");
    assert!(mg_ui::tileset_view::tile_hole(&t, 1).is_none());
    assert_eq!(mg_ui::tileset_view::tile_hole(&t, 2).as_deref(), Some("no Model="));
}

/// Undo and Redo over a tileset's editor, by their keys and from the Edit
/// menu, are the tileset's (it shares the hak's path, `side_doc.rs`), and
/// the menu says plain "Undo": its steps have no names. Away from it, the
/// module's.
#[test]
fn undo_over_a_tileset_editor_is_the_tileset_s() {
    let dir = mg_testkit::scratch_dir("ui-tileset-undo");
    let set_path = dir.join("zzu01.set");
    let _ = std::fs::remove_file(&set_path);
    let dialogs = NoDialogs { save: vec![set_path.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&sample_module(&dir));
    let key = ResKey::parse("mystore", ResType::TWODA).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A table",
        vec![mg_edit::Edit::SetResource { key, data: Some(SMALL_TABLE.to_vec()) }],
    )));
    // (Wide enough for the tileset's window, with its Preview and
    // Outliner beside its page since M4's U20, to stand clear of the
    // module tree hovered below.)
    let mut h = harness(app, 1800.0, 900.0);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.run();
    mg_ui::tileset_view::new_tileset(h.state_mut());
    h.run();
    h.get_by_label("Terrains and Crossers").click();
    h.run();
    h.state_mut().tilesets[0].new_type = "Grass".into();
    h.run();
    h.get_by_label("Add Terrain").click();
    h.run();
    let terrains =
        |h: &Harness<'_, Moonglow>| h.state().tilesets[0].tileset().unwrap().terrains.len();
    let module_step =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    assert_eq!((terrains(&h), module_step(&h).as_deref()), (1, Some("A table")));
    let ctrl = egui::Modifiers::COMMAND;
    let over = |h: &mut Harness<'_, Moonglow>| {
        h.hover_at(h.get_by_label("Add Terrain").rect().center());
        h.run();
    };
    over(&mut h);
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_eq!(terrains(&h), 0, "the tileset's step undone");
    assert_eq!(module_step(&h).as_deref(), Some("A table"), "not the module's");
    over(&mut h);
    h.key_press_modifiers(ctrl, egui::Key::Y);
    h.run();
    assert_eq!(terrains(&h), 1, "redone");
    // From the Edit menu: plain Undo, the tileset's.
    over(&mut h);
    menu(&h, "Edit").click();
    h.run();
    // (The menu's entry is the one with its key: the editor's own button
    // and the toolbar's say "Undo" with no more, or after a glyph.)
    let label = |n: &egui_kittest::Node<'_>| n.accesskit_node().label().unwrap_or_default();
    let entries: Vec<String> = h
        .get_all_by_label_contains("Undo")
        .map(|n| label(&n))
        .filter(|l| l.starts_with("Undo "))
        .collect();
    assert_eq!(entries.len(), 1, "{entries:?}");
    let entry = entries[0].clone();
    let key = entry.strip_prefix("Undo ").unwrap_or_default();
    assert!(key.ends_with('Z') && key.len() <= 6, "plain Undo and its key: {entry}");
    h.get_by_label(&entry).click();
    h.run();
    assert_eq!(terrains(&h), 0, "the tileset's step, from the menu");
    assert_eq!(module_step(&h).as_deref(), Some("A table"));
    // Away from it (over the module tree): the module's.
    h.hover_at(h.get_by_label("Areas (1)").rect().center());
    h.run();
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_ne!(module_step(&h).as_deref(), Some("A table"), "the module's step undone");
}

/// A new tileset's name is one by the rule of the names Moonglow makes
/// (`ResRef::new_name`): a file named with a space is refused and not
/// written; capitals are lowered in the tileset's own name.
#[test]
fn a_new_tileset_is_named_by_the_rule_of_new_names() {
    let dir = mg_testkit::scratch_dir("ui-tileset-new-name");
    let spaced = dir.join("my tiles.set");
    let capitals = dir.join("ZZN01.set");
    let dialogs = NoDialogs { save: vec![capitals.clone(), spaced.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    mg_ui::tileset_view::new_tileset(&mut app);
    assert!(!spaced.exists());
    assert!(app.log.entries.iter().any(|e| e.1.contains("my tiles: a tileset's name: ' '")));
    mg_ui::tileset_view::new_tileset(&mut app);
    let text = std::fs::read_to_string(&capitals).unwrap();
    assert!(text.contains("UnlocalizedName=zzn01"), "{text}");
}

#[test]
fn tileset_made_edited_saved_with_its_palette() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-tileset");
    let set_path = dir.join("zzz01.set");
    let _ = std::fs::remove_file(&set_path);
    // A game tileset's copy, to edit too.
    let game = game_data(&root);
    let tic = game.resman.get(&ResKey::parse("tic01", ResType::SET).unwrap()).unwrap().into_owned();
    let tic_path = dir.join("tic01.set");
    std::fs::write(&tic_path, &tic).unwrap();
    let dialogs = NoDialogs {
        save: vec![set_path.clone()],
        open: vec![tic_path.clone()],
        ..Default::default()
    };
    let mut app = game_app_with(&root, None, dialogs);
    app.open_module(&sample_module(&dir));
    app.palette_dock = false;
    let mut h = harness(app, 1300.0, 900.0);
    h.run();
    mg_ui::tileset_view::new_tileset(h.state_mut());
    h.run();
    assert!(set_path.is_file());
    let id = h.state().tilesets[0].id;
    assert!(h.state().dock.find_tab(&Tab::Tileset(id)).is_some());

    // Terrains and a crosser.
    h.get_by_label("Terrains and Crossers").click();
    h.run();
    for (name, button) in
        [("Grass", "Add Terrain"), ("Water", "Add Terrain"), ("Road", "Add Crosser")]
    {
        h.state_mut().tilesets[0].new_type = name.into();
        h.run();
        h.get_by_label(button).click();
        h.run();
    }
    let t = h.state().tilesets[0].tileset().unwrap().clone();
    assert_eq!((t.terrains.len(), t.crossers.len()), (2, 1));

    // A tile, a group; an undo and a redo.
    h.get_by_label("Tiles").click();
    h.run();
    h.get_by_label("Add Tile").click();
    h.run();
    click_in_sight(&mut h, "Groups");
    h.run();
    h.get_by_label("Add Group").click();
    h.run();
    tool(&h, "Undo").click();
    h.run();
    assert!(h.state().tilesets[0].tileset().unwrap().groups.is_empty());
    tool(&h, "Redo").click();
    h.run();
    let t = h.state().tilesets[0].tileset().unwrap().clone();
    assert_eq!((t.tiles.len(), t.groups.len()), (1, 1));
    assert_eq!(t.tiles[0].corners[0].0, "Grass");

    // Saved, its palette made, checked.
    tileset_tool(&mut h, "Save").click();
    h.run();
    let saved =
        mg_set::Tileset::parse(&std::fs::read(&set_path).unwrap(), mg_core::Codepage::default())
            .unwrap();
    assert_eq!(saved.groups.len(), 1);
    tileset_tool(&mut h, "Make Palette").click();
    h.run();
    let pal = mg_gff::Gff::read(&std::fs::read(dir.join("zzz01palstd.itp")).unwrap()).unwrap();
    assert_eq!(pal.file_type, *b"ITP ");
    tileset_tool(&mut h, "Check").click();
    h.run();
    let findings = tileset_problems(&h, &set_path);
    assert!(
        findings.iter().any(|f| f.message.contains("zzz01_a01_01")),
        "the tile's model is missing: {findings:?}"
    );

    // A game tileset's copy: one value changed, one line saved.
    mg_ui::tileset_view::open(h.state_mut());
    h.run();
    let doc = h.state_mut().tilesets.iter_mut().find(|d| d.path == tic_path).unwrap();
    doc.change(|f| f.set("GENERAL", "Transition", "6"));
    assert!(doc.is_dirty());
    doc.save().unwrap();
    let after = std::fs::read(&tic_path).unwrap();
    let (a, b) =
        (String::from_utf8_lossy(&tic).into_owned(), String::from_utf8_lossy(&after).into_owned());
    assert_eq!(a.lines().zip(b.lines()).filter(|(x, y)| x != y).count(), 1);
}

/// Renaming a terrain or a crosser in the tileset editor (Terrains and
/// Crossers' Rename…): every tile naming it follows (Rural's Grass, a
/// game tileset's copy), so the file still reads without an undeclared
/// name and Check finds none; a name taken, empty or with a space is
/// refused, saying why; one step to undo; saved, the palette beside the
/// file follows, and the undo saved puts it back.
#[test]
fn a_tileset_s_terrain_and_crosser_are_renamed_where_its_tiles_name_them() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-tileset-rename");
    let game = game_data(&root);
    let ttr = game.resman.get(&ResKey::parse("ttr01", ResType::SET).unwrap()).unwrap().into_owned();
    let path = dir.join("ttr01.set");
    std::fs::write(&path, &ttr).unwrap();
    let dialogs = NoDialogs { open: vec![path.clone()], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.set_render_state(rs.clone());
    app.open_module(&sample_module(&dir));
    app.palette_dock = false;
    let mut h = gpu_harness(app, rs, 1300.0, 900.0);
    h.run_steps(3);
    mg_ui::tileset_view::open(h.state_mut());
    h.run_steps(3);
    tileset_tool(&mut h, "Make Palette").click();
    h.run_steps(3);
    let palette = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let path = h.state().tilesets[0].palette_path();
        let gff = mg_gff::Gff::read(&std::fs::read(path).unwrap()).unwrap();
        let mut out = Vec::new();
        fn walk(items: &[mg_gff::Struct], out: &mut Vec<String>) {
            for s in items {
                match s.list("LIST") {
                    Some(l) => walk(l, out),
                    None => out.extend(s.resref("RESREF").map(|r| r.to_string())),
                }
            }
        }
        walk(gff.root.list("MAIN").unwrap(), &mut out);
        out
    };
    assert!(palette(&h).contains(&"grass".to_string()));
    let t = h.state().tilesets[0].tileset().unwrap().clone();
    let grass = t.terrain("Grass").expect("Rural's Grass");
    let corners = |t: &mg_set::Tileset, name: &str| {
        t.tiles.iter().flat_map(|x| &x.corners).filter(|c| c.0.eq_ignore_ascii_case(name)).count()
    };
    let named = corners(&t, "Grass");
    assert!(named > 100, "{named}");
    h.get_by_label("Terrains and Crossers").click();
    h.run_steps(3);
    let shots = shot_dir("ui-tileset-rename-shots");
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("before.png")).unwrap();
    }
    // Rename…: the field; a name taken, then one with a space, refused.
    h.get_all_by_label("Rename…").nth(grass).expect("its row's button").click();
    h.run_steps(3);
    assert_eq!(h.state().tilesets[0].renaming, Some((false, grass, "Grass".to_string())));
    for (typed, why) in [("water", "The tileset has one of that name"), ("Tall grass", "No spaces")]
    {
        h.state_mut().tilesets[0].renaming.as_mut().unwrap().2 = typed.into();
        h.run_steps(3);
        h.get_by_label_contains(why);
        assert!(h.get_by_label("Rename").accesskit_node().is_disabled(), "{typed}: refused");
    }
    h.state_mut().tilesets[0].renaming.as_mut().unwrap().2 = "Meadow".into();
    h.run_steps(3);
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("renaming.png")).unwrap();
    }
    h.get_by_label("Rename").click();
    h.run_steps(3);
    let t = h.state().tilesets[0].tileset().unwrap().clone();
    assert_eq!(t.terrains[grass].name, "Meadow");
    assert_eq!((corners(&t, "Meadow"), corners(&t, "Grass")), (named, 0), "every tile followed");
    assert!(t.warnings.is_empty(), "nothing undeclared: {:?}", t.warnings);
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("after.png")).unwrap();
    }
    tileset_tool(&mut h, "Check").click();
    h.run_steps(3);
    let findings = tileset_problems(&h, &path);
    assert!(
        !findings.iter().any(|f| f.message.contains("Meadow") || f.message.contains("Grass")),
        "{findings:?}"
    );
    // A crosser too.
    let road = t.crosser("Road").expect("Rural's Road");
    let edges = |t: &mg_set::Tileset, name: &str| {
        t.tiles.iter().flat_map(|x| &x.edges).filter(|e| e.eq_ignore_ascii_case(name)).count()
    };
    let roads = edges(&t, "Road");
    h.state_mut().tilesets[0].renaming = Some((true, road, "Lane".into()));
    h.run_steps(3);
    h.get_by_label("Rename").click();
    h.run_steps(3);
    let t = h.state().tilesets[0].tileset().unwrap().clone();
    assert_eq!((t.crossers[road].name.as_str(), edges(&t, "Lane")), ("Lane", roads));
    // Saved: the palette follows both.
    tileset_tool(&mut h, "Save").click();
    h.run_steps(3);
    let p = palette(&h);
    assert!(p.contains(&"meadow".into()) && p.contains(&"lane".into()), "{p:?}");
    assert!(!p.contains(&"grass".into()) && !p.contains(&"road".into()), "{p:?}");
    let saved =
        mg_set::Tileset::parse(&std::fs::read(&path).unwrap(), mg_core::Codepage::default())
            .unwrap();
    assert_eq!(saved.terrains[grass].name, "Meadow");
    // Undone, one step each, and saved: as it was, the palette too.
    for _ in 0..2 {
        tool(&h, "Undo").click();
        h.run_steps(3);
    }
    tileset_tool(&mut h, "Save").click();
    h.run_steps(3);
    assert_eq!(std::fs::read(&path).unwrap(), ttr, "the file as it was, byte for byte");
    let p = palette(&h);
    assert!(p.contains(&"grass".into()) && p.contains(&"road".into()), "{p:?}");
}

/// A tileset group's name is typed like any other field: kept while it is
/// typed, set when focus leaves.
#[test]
fn a_tileset_group_s_name_is_typed() {
    let dir = mg_testkit::scratch_dir("ui-tileset-group");
    let set_path = dir.join("zzz02.set");
    let dialogs = NoDialogs { save: vec![set_path.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.open_module(&sample_module(&dir));
    app.palette_dock = false;
    let mut h = harness(app, 1300.0, 900.0);
    h.run();
    mg_ui::tileset_view::new_tileset(h.state_mut());
    h.run();
    h.get_by_label("Terrains and Crossers").click();
    h.run();
    h.state_mut().tilesets[0].new_type = "Grass".into();
    h.run();
    h.get_by_label("Add Terrain").click();
    h.run();
    h.get_by_label("Tiles").click();
    h.run();
    h.get_by_label("Add Tile").click();
    h.run();
    click_in_sight(&mut h, "Groups");
    h.run();
    h.get_by_label("Add Group").click();
    h.run();
    let group =
        |h: &Harness<'_, Moonglow>| h.state().tilesets[0].tileset().unwrap().groups[0].clone();
    let before = group(&h).name;
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value(&before).find(is_input).expect("the group's name field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value(&before).find(is_input).expect("the group's name field").type_text("Bridge");
    h.run();
    h.run();
    assert_eq!(group(&h).name, before, "not before focus leaves");
    h.key_press(egui::Key::Tab);
    h.run();
    assert_eq!(group(&h).name, "Bridge");
    // What Check found is of the text checked (M4's U20: Problems): an
    // undo makes it stale, a redo back to that text current again, a
    // second undo stale again.
    use mg_ui::problems::{Source, Stale};
    let id = h.state().tilesets[0].id;
    let source = Source::Tileset(set_path.clone());
    let finding = mg_module::doctor::Finding {
        severity: mg_module::doctor::Severity::Warning,
        check: "set-transition".into(),
        source: "tileset".into(),
        resource: ResKey::parse("zzz02", ResType::SET).unwrap(),
        at: "[GENERAL] Transition".into(),
        message: "Transition is 0".into(),
    };
    mg_ui::tileset_view::record_check(h.state_mut(), id, &[finding]);
    h.run();
    let stale = |h: &Harness<'_, Moonglow>| h.state().problems.of(&source).unwrap().stale;
    assert_eq!(stale(&h), None, "checked");
    for (step, want) in [
        (mg_ui::tileset_view::TilesetDoc::undo as fn(&mut _), Some(Stale::Changed)),
        (mg_ui::tileset_view::TilesetDoc::redo, None),
        (mg_ui::tileset_view::TilesetDoc::undo, Some(Stale::Changed)),
    ] {
        step(&mut h.state_mut().tilesets[0]);
        h.run();
        assert_eq!(stale(&h), want);
    }
    mg_ui::tileset_view::TilesetDoc::redo(&mut h.state_mut().tilesets[0]);
    assert_eq!(group(&h).name, "Bridge");
}

/// The painting rules and a tile's door hooks are on the editor's pages:
/// a rule added, its terrain chosen, taken away; a door added to the
/// chosen tile, moved, taken away; each a step to undo, saved as the
/// game reads it.
#[test]
fn a_tileset_s_rules_and_doors_are_edited() {
    let dir = mg_testkit::scratch_dir("ui-tileset-rules");
    let set_path = dir.join("zzz03.set");
    let dialogs = NoDialogs { save: vec![set_path.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.open_module(&sample_module(&dir));
    app.palette_dock = false;
    let mut h = harness(app, 1300.0, 900.0);
    h.run();
    mg_ui::tileset_view::new_tileset(h.state_mut());
    h.run();
    h.get_by_label("Terrains and Crossers").click();
    h.run();
    for name in ["Grass", "Water"] {
        h.state_mut().tilesets[0].new_type = name.into();
        h.run();
        h.get_by_label("Add Terrain").click();
        h.run();
    }
    let set = |h: &Harness<'_, Moonglow>| h.state().tilesets[0].tileset().unwrap().clone();

    h.get_by_label("Painting Rules").click();
    h.run();
    h.get_all_by_label("Add Rule").next().expect("the primary rules' Add Rule").click();
    h.run();
    let rule = set(&h).primary_rules[0].clone();
    assert_eq!((rule.placed.as_str(), rule.adjacent.as_str()), ("Grass", "Grass"));
    assert!(set(&h).secondary_rules.is_empty());
    // Its Changed chosen from the tileset's terrains.
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let grass = |n: &egui_kittest::Node<'_>| n.accesskit_node().value().as_deref() == Some("Grass");
    assert_eq!(h.query_all(combo.clone()).filter(grass).count(), 3, "Placed, Adjacent, Changed");
    h.query_all(combo).filter(grass).nth(2).expect("the rule's Changed").click();
    h.run();
    click_in_sight(&mut h, "Water");
    h.run();
    assert_eq!(set(&h).primary_rules[0].changed, "Water");
    h.get_all_by_label("Add Rule").nth(1).expect("the secondary rules' Add Rule").click();
    h.run();
    assert_eq!(set(&h).secondary_rules.len(), 1);
    h.get_all_by_label("Remove Last Rule").nth(1).unwrap().click();
    h.run();
    assert!(set(&h).secondary_rules.is_empty());

    h.get_by_label("Tiles").click();
    h.run();
    h.get_by_label("Add Tile").click();
    h.run();
    h.get_by_label("Add Door").click();
    h.run();
    let doors = |h: &Harness<'_, Moonglow>| set(h).tiles[0].doors.clone();
    assert_eq!(doors(&h).len(), 1);
    // Moved: its X set, as its field sets it.
    let doc = &mut h.state_mut().tilesets[0];
    doc.change(|f| f.set("TILE0DOOR0", "X", "5.0"));
    h.run();
    assert_eq!(doors(&h)[0].position[0], 5.0);
    h.get_by_label("Add Door").click();
    h.run();
    assert_eq!(doors(&h).len(), 2);
    h.get_by_label("Remove Last Door").click();
    h.run();
    assert_eq!(doors(&h).len(), 1);
    h.state_mut().tilesets[0].undo();
    assert_eq!(doors(&h).len(), 2, "taking it away is a step to undo");

    h.state_mut().tilesets[0].save().unwrap();
    let saved = std::fs::read(&set_path).unwrap();
    let t = mg_set::Tileset::parse(&saved, mg_core::Codepage::default()).unwrap();
    assert!(t.warnings.is_empty(), "{:?}", t.warnings);
    assert_eq!((t.primary_rules.len(), t.tiles[0].doors.len()), (1, 2));
    assert_eq!(t.primary_rules[0].changed, "Water");
}

#[test]
fn the_crosser_cursor_lies_on_raised_ground_under_the_pointer() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("crosser-cursor") else { return };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // Corners (1, 1) and (1, 2) raised twice: ground well above the tiles'
    // own corners nearby.
    h.get_by_label("Raise/Lower").click();
    h.run_steps(2);
    for corner in [(10.0, 10.0), (10.0, 20.0)] {
        for _ in 0..2 {
            let at = screen(&h, area, Vec3::new(corner.0, corner.1, 0.0));
            h.hover_at(at);
            press(&h, at, true, egui::Modifiers::NONE);
            press(&h, at, false, egui::Modifiers::NONE);
            h.run_steps(3);
        }
    }
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    // Wherever the pointer rests on raised ground, the quarter drawn for it
    // lies on that ground.
    let rect = h.state().area_views[&area].rect;
    let mut checked = 0;
    for i in 1..12 {
        for j in 1..12 {
            let at = rect.min + rect.size() * egui::vec2(i as f32 / 12.0, j as f32 / 12.0);
            h.hover_at(at);
            h.run_steps(3);
            let view = &h.state().area_views[&area];
            let (Some(pointer), [(triangle, _)]) = (view.pointer, &*view.brush_cursor) else {
                continue;
            };
            if pointer.z < 4.0 {
                continue;
            }
            // (Its corners may stand lower or higher on a slope or a cliff;
            // drawn at the tile corners' lattice heights, it was 10 m off.)
            let mean = triangle.iter().map(|p| p.z).sum::<f32>() / 3.0;
            assert!(
                (mean - pointer.z).abs() < 5.0,
                "the pointer at {at:?} is on the ground at {pointer}, the cursor at {triangle:?}"
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no point on raised ground was found");
}

#[test]
fn area_viewer_paints_terrain() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("terrain") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let lattice = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap().lattice
    };
    let button = |h: &mut Harness<'_, Moonglow>, p: Vec3, b: egui::PointerButton| {
        let at = screen(h, area, p);
        h.hover_at(at);
        for pressed in [true, false] {
            let m = egui::Modifiers::NONE;
            h.event(egui::Event::PointerButton { pos: at, button: b, pressed, modifiers: m });
        }
        h.run_steps(2);
    };
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| button(h, p, egui::PointerButton::Primary);
    let water = index.terrain("Water").unwrap();

    // The Tiles palette: the area's tileset, its Terrain branch open.
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    // (The Status Bar's hints: the brush in hand, what a click does.)
    let said = h.state().status_said().to_vec();
    let has = |w: &str| said.iter().any(|s| s == w);
    assert!(has("In hand: Water") && has("Click: Paint a corner"), "{said:?}");
    let bar = h.get_by_label("Status Bar");
    assert!(bar.query_by_label("Click: Paint a corner").is_some(), "shown in the bar");

    // Water at corner (2, 2): the four tiles around it are a pond.
    click(&mut h, Vec3::new(20.5, 19.5, 0.0));
    h.run_steps(2);
    assert_eq!(lattice(&mut h).corner(2, 2).terrain, water);
    // One command: undone, the grass is back.
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(2);
    assert_ne!(lattice(&mut h).corner(2, 2).terrain, water);

    // Shift + click with Grass on a grass corner: the four tiles around it
    // step to their next variants; the terrain stays.
    click_in_sight(&mut h, "Grass");
    h.run_steps(2);
    let tiles = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let before = tiles(&mut h);
    let at = screen(&h, area, Vec3::new(30.0, 30.0, 0.0));
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::SHIFT);
    press(&h, at, false, egui::Modifiers::SHIFT);
    h.run_steps(2);
    let after = tiles(&mut h);
    assert_eq!(after.lattice, before.lattice);
    let moved = [(2, 2), (3, 2), (2, 3), (3, 3)]
        .iter()
        .filter(|&&(x, y)| after.tile(x, y) != before.tile(x, y))
        .count();
    assert!(moved > 0, "the tiles step to their next variants");

    // Raise and lower a corner.
    h.get_by_label("Raise/Lower").click();
    h.run_steps(2);
    click(&mut h, Vec3::new(10.0, 30.0, 0.0));
    assert_eq!(lattice(&mut h).corner(1, 3).height, 1);
    button(&mut h, Vec3::new(10.0, 30.0, 5.0), egui::PointerButton::Secondary);
    assert_eq!(lattice(&mut h).corner(1, 3).height, 0);

    // A road dragged from tile (0, 0) to (2, 0), starting in the east
    // quarter of the first: on the two edges crossed.
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    let from = screen(&h, area, Vec3::new(7.0, 5.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for x in [9.0, 12.0, 15.0, 18.0, 21.0, 24.0, 25.0] {
        h.hover_at(screen(&h, area, Vec3::new(x, 5.0, 0.0)));
        h.run_steps(1);
    }
    let to = screen(&h, area, Vec3::new(25.0, 5.0, 0.0));
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(2);
    let road = index.crosser("Road").unwrap();
    let l = lattice(&mut h);
    let edges: Vec<_> = (0..4).map(|x| l.cell(x, 0).edges).collect();
    assert_eq!(edges[0], [None, Some(road), None, None]);
    assert_eq!(edges[1], [None, Some(road), None, Some(road)]);
    assert_eq!(edges[2], [None, None, None, Some(road)]);

    // Trees beside the straight road: no tile has that, nothing changes.
    click_in_sight(&mut h, "Trees");
    h.run_steps(2);
    let before = lattice(&mut h);
    click(&mut h, Vec3::new(20.0, 10.0, 0.0));
    assert_eq!(lattice(&mut h), before);
    h.get_by_label_contains("no tile fits the tiles shown in red");
    // The tiles in the way are shown in red for a moment.
    let refused = h.state().area_views[&area].refused.clone().expect("the tiles that refused");
    assert!(!refused.0.is_empty());

    // The Eraser on the road's middle tile takes the road away.
    beside_header(&h, "Eraser").click();
    h.run_steps(2);
    click(&mut h, Vec3::new(15.0, 5.0, 0.0));
    let l = lattice(&mut h);
    assert!((0..4).all(|x| l.cell(x, 0).edges == [None; 4]), "{:?}", l.cell(0, 0));

    // A group (Barn 1: tiles 145, 147 / 144, 146 from the south-west),
    // turned a quarter by a right click, its first tile where clicked.
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    click_in_sight(&mut h, "Barn 1 2x2");
    h.run_steps(2);
    button(&mut h, Vec3::new(25.0, 15.0, 0.0), egui::PointerButton::Secondary);
    click(&mut h, Vec3::new(25.0, 15.0, 0.0));
    let tiles = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let g = tiles(&mut h);
    let at = |x: u32, y: u32| (g.tile(x, y).tile, g.tile(x, y).orientation);
    assert_eq!([at(2, 1), at(2, 2), at(1, 1), at(1, 2)], [(145, 1), (147, 1), (144, 1), (146, 1)]);
    assert!(h.state().palette.tile_brush.is_some(), "the group stays chosen");
}

/// Tile Properties of one tile shows the tiles that fit there as
/// pictures; a click puts that one there, in a step of its own.
#[test]
fn tile_properties_choose_a_variant_by_picture() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-variants") else { return };
    let tile = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[i].clone()
    };
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        });
    }
    h.run_steps(2);
    popup_item(&h, "Tile Properties").click();
    h.run_steps(2);
    // Its variants: the tiles that fit there, the one there now among
    // them; another chosen is put there at once, the window staying.
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!(props.tiles, [5]);
    let (cells, variants) = props.variants.clone().expect("one tile: its variants");
    assert_eq!(cells, [(1, 1)]);
    let now = props.variant.unwrap();
    assert!(variants.len() > 1 && variants.iter().any(|(p, _)| *p == now), "{variants:?}");
    if let Some(dir) = shot_dir("ui-tile-variants") {
        h.render().unwrap().save(dir.join("a.png")).unwrap();
    }
    let other = variants.iter().find(|(p, _)| p.tile != now.tile).unwrap();
    h.get_by_label_contains(&format!("Variant ({} fit here)", variants.len()));
    let before_undo = h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    // (A picture is the kit's cell, named by its model and turn.)
    let turn = ["", " ↺90°", " ↺180°", " ↺270°"][usize::from(other.0.orientation % 4)];
    let picture =
        h.query_all_by_label(&format!("{}{turn}", other.1)).next().map(|n| n.rect().center());
    if let Some(at) = picture {
        h.hover_at(at);
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
        h.run_steps(4);
        // (Which picture that was is not told apart here: one of them.)
        let id = tile(&mut h, 5).integer("Tile_ID").unwrap();
        assert!(variants.iter().any(|(p, _)| i64::from(p.tile) == id), "tile {id}");
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tile variant"));
        let after = h.state().tile_props.clone().expect("the window stays");
        assert_eq!(after.variant.map(|p| i64::from(p.tile)), Some(id));
        assert_ne!(after.variant, Some(now), "another than the one that was there");
        assert_eq!(after.first_id, id, "read again: the panel is the new tile's");
        h.state_mut().ws.as_mut().unwrap().undo().unwrap();
        h.state_mut().tile_props = Some(props);
        h.run_steps(2);
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo().map(str::to_string), before_undo);
    } else {
        panic!("no variant pictures");
    }
}

/// Tile Properties of several tiles shows the tiles that fit every one of
/// them as pictures; a click puts that one in each, turned as it fits
/// there, in one step.
#[test]
fn tile_properties_choose_a_variant_for_several_tiles() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-variants-many") else { return };
    let id_of = |h: &mut Harness<'_, Moonglow>, (x, y): (u32, u32)| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        let w = are.root.integer("Width").unwrap() as usize;
        are.root.list("Tile_List").unwrap()[y as usize * w + x as usize].integer("Tile_ID").unwrap()
    };
    let (a, b) = ((1, 1), (2, 1));
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    let south = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    let north = screen(&h, area, Vec3::new(25.0, 15.0, 0.0));
    click_pos(&h, south);
    h.run_steps(2);
    h.hover_at(north);
    press(&h, north, true, egui::Modifiers::COMMAND);
    press(&h, north, false, egui::Modifiers::COMMAND);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].tile_selection, [a, b]);
    tile_properties_at(&mut h, north);
    let props = h.state().tile_props.clone().expect("the window is open");
    let shots = shot_dir("ui-tile-variants-many");
    if let Some(dir) = &shots {
        h.render().unwrap().save(dir.join("a.png")).unwrap();
    }
    let (cells, variants) = props.variants.clone().expect("several tiles: their variants");
    assert_eq!(cells, [a, b]);
    assert!(variants.len() > 1, "{variants:?}");
    h.get_by_label_contains(&format!("Variant ({} fit every tile chosen)", variants.len()));
    let before_undo = h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    let (now_south, now_north) = (id_of(&mut h, a), id_of(&mut h, b));
    let other = variants
        .iter()
        .find(|(p, _)| i64::from(p.tile) != now_south || i64::from(p.tile) != now_north)
        .expect("a tile other than one there now");
    let turn = ["", " ↺90°", " ↺180°", " ↺270°"][usize::from(other.0.orientation % 4)];
    let at = h
        .query_all_by_label(&format!("{}{turn}", other.1))
        .next()
        .map(|n| n.rect().center())
        .expect("its picture");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(4);
    // (Pictures of one model under two turns are not told apart here.)
    let (south_id, north_id) = (id_of(&mut h, a), id_of(&mut h, b));
    assert_eq!(south_id, north_id, "one tile put in each");
    assert!(variants.iter().any(|(p, _)| i64::from(p.tile) == south_id), "tile {south_id}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tile variant"));
    if let Some(dir) = &shots {
        h.render().unwrap().save(dir.join("b.png")).unwrap();
    }
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(2);
    assert_eq!((id_of(&mut h, a), id_of(&mut h, b)), (now_south, now_north), "one step");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo().map(str::to_string), before_undo);
}

#[test]
fn area_viewer_selects_tiles_and_sets_their_properties() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness_on("tiles", "tic01", None) else { return };
    let tile = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[i].clone()
    };
    // A replacement texture in the file (`Tile_ReplaceTex`, set by hand)
    // on a tile whose model has no replace_tex: kept, greyed out.
    let set = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::ARE),
        path: mg_edit::GffPath::root().item("Tile_List", 5),
        label: "Tile_ReplaceTex".into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    let set = mg_edit::Command::new("Replacement texture", vec![set]);
    h.state_mut().actions.push(mg_ui::Action::Apply(set));
    h.run_steps(2);
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    // The room in the middle: tile (1, 1), index 5.
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].tile_selection, [(1, 1)]);
    let original = tile(&mut h, 5);
    // Right click: the tile menu, Tile Properties.
    let button = egui::PointerButton::Secondary;
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Default::default(),
        });
    }
    h.run_steps(2);
    popup_item(&h, "Tile Properties").click();
    h.run_steps(2);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!(props.tiles, [5]);
    // The colour picker, opened from its swatch: in front of the window
    // it is opened from, at once. (Opened again, it came up behind it for
    // a frame, and with nothing to draw another, stayed there: the click
    // looked to do nothing.)
    let picker = egui::LayerId::new(egui::Order::Middle, egui::Id::unique(Some("Select a Color")));
    let on_top = |h: &Harness<'_, Moonglow>| {
        h.ctx.memory(|m| m.areas().top_layer_id(egui::Order::Middle)) == Some(picker)
    };
    for time in 0..2 {
        h.get_by_label("Main light 1 color").click();
        // (The frames the application asks for, and no more: nothing else
        // draws another.)
        h.run();
        let top = h.ctx.memory(|m| m.areas().top_layer_id(egui::Order::Middle));
        assert!(on_top(&h), "the picker in front, as it opens ({time}): {top:?}");
        h.run_steps(2);
        assert!(h.state().tile_props.as_ref().unwrap().picking.is_some());
        // Closed, and Tile Properties clicked: it is in front then.
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert!(h.state().tile_props.as_ref().unwrap().picking.is_none());
        let beside = h.get_by_label("Main light 2 color").rect().center() + egui::vec2(-60.0, 0.0);
        h.hover_at(beside);
        press(&h, beside, true, egui::Modifiers::NONE);
        press(&h, beside, false, egui::Modifiers::NONE);
        h.run_steps(2);
    }
    // Main light 1 to colour 9, through the colour picker.
    h.state_mut().tile_props.as_mut().unwrap().main[0] = 9;
    h.state_mut().tile_props.as_mut().unwrap().loops = [false, false, false];
    // (No tic01 tile has a replace_tex texture: Replacement Texture is
    // greyed out, and the file's value kept.)
    assert!(h.get_by_label("Replacement texture").accesskit_node().is_disabled());
    // (Written at once, as they are changed: no OK.)
    h.run_steps(3);
    let t = tile(&mut h, 5);
    assert_eq!(t.integer("Tile_ReplaceTex"), Some(1), "the file's field kept");
    if props.has_main[0] {
        assert_eq!(t.integer("Tile_MainLight1"), Some(9));
    }
    if props.has_loops[0] {
        assert_eq!(t.integer("Tile_AnimLoop1"), Some(0));
    }
    assert!(h.state().tile_props.is_some(), "the panel shows the tile still");
    // Undone in one step (both changed in one frame).
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(1);
    assert_eq!(tile(&mut h, 5), original);
}

/// Sets the tile at `index` of `area`'s `Tile_List` to tile `id`, as it
/// lies, through the workspace.
fn set_tile_id(h: &mut Harness<'_, Moonglow>, area: ResRef, index: usize, id: i32) {
    let set = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::ARE),
        path: mg_edit::GffPath::root().item("Tile_List", index),
        label: "Tile_ID".into(),
        value: Some(mg_gff::Value::Int(id)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tile", vec![set])));
    h.run_steps(3);
}

/// In Select Tiles, clicks the tiles at `points` (Ctrl + click after the
/// first) and opens Tile Properties from the tile menu.
pub(crate) fn tile_properties_of(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    points: &[glam::Vec3],
) {
    if !h.state().area_views[&area].tile_mode {
        area_click(h, "Select Tiles");
        h.run_steps(2);
    }
    for (i, p) in points.iter().enumerate() {
        let at = screen(h, area, *p);
        let m = if i == 0 { egui::Modifiers::NONE } else { egui::Modifiers::COMMAND };
        h.hover_at(at);
        press(h, at, true, m);
        press(h, at, false, m);
        h.run_steps(2);
    }
    let at = screen(h, area, points[0]);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        });
    }
    h.run_steps(2);
    popup_item(h, "Tile Properties").click();
    h.run_steps(3);
}

/// Tile Properties enables only the lights and loops the tile's model has
/// (its `…ml1`/`ml2` light nodes, `…sl1`/`sl2` nodes and `animloop01..03`
/// animations), the others greyed out and a loop not had unchecked, as
/// Aurora shows them (seen on the oracle: tin01 tiles 18, 0, 134; the
/// game's tilesets say every tile has all seven). Several tiles: what any
/// has; each tile is written only what it has, the rest of its fields
/// kept. (Jasperre's tile feedback.)
#[test]
fn tile_properties_enable_only_the_tile_s_lights_and_loops() {
    use glam::Vec3;
    // tin01 tile 18 (tin01_d11_01): main light 1 alone, no loops.
    let Some((mut h, area)) = area_harness_on("tile-lights", "tin01", Some(18)) else { return };
    let tile = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[i].clone()
    };
    let (one, two) = (Vec3::new(15.0, 15.0, 0.0), Vec3::new(25.0, 15.0, 0.0));
    tile_properties_of(&mut h, area, &[one]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!(props.tiles, [5]);
    assert_eq!((props.has_main, props.has_source), ([true, false], [false, false]));
    assert_eq!(props.has_loops, [false; 3]);
    let disabled = |h: &Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(label).accesskit_node().is_disabled()
    };
    assert!(!disabled(&h, "Main light 1 color"));
    for label in ["Main light 2 color", "Source light 1 color", "Source light 2 color"] {
        assert!(disabled(&h, label), "{label}");
    }
    for k in 1..=3 {
        let label = format!("Animation loop {k}");
        let node = h.get_by_label(&label);

        assert!(node.accesskit_node().is_disabled());
        assert_eq!(node.accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
    }
    let dir = shot_dir("ui-tile-lights");
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("one-light.png")).unwrap();
    }
    h.state_mut().tile_props = None;
    h.run_steps(2);

    // tin01 tile 134 (tin01_f01_02): both main lights and the three loops.
    set_tile_id(&mut h, area, 5, 134);
    tile_properties_of(&mut h, area, &[one]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!((props.has_main, props.has_source), ([true, true], [false, false]));
    assert_eq!(props.has_loops, [true; 3]);
    assert!(!h.get_by_label("Animation loop 3").accesskit_node().is_disabled());
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("lights-and-loops.png")).unwrap();
    }
    h.state_mut().tile_props = None;
    h.run_steps(2);

    // Tile 18 and, beside it, tile 0 (all four lights, no loops): the
    // lights any of them has.
    set_tile_id(&mut h, area, 5, 18);
    set_tile_id(&mut h, area, 6, 0);
    let (was5, was6) = (tile(&mut h, 5), tile(&mut h, 6));
    tile_properties_of(&mut h, area, &[one, two]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!(props.tiles, [5, 6]);
    assert_eq!((props.has_main, props.has_source), ([true, true], [true, true]));
    assert_eq!(props.has_loops, [false; 3]);
    {
        let p = h.state_mut().tile_props.as_mut().unwrap();
        (p.main, p.source) = ([7, 9], [3, 4]);
        // (Chosen in the colour picker: each is set, even to the value the
        // first tile shows, and goes to every tile that has it.)
        p.touched[..4].fill(true);
    }
    h.run_steps(3);
    let (t5, t6) = (tile(&mut h, 5), tile(&mut h, 6));
    assert_eq!(t5.integer("Tile_MainLight1"), Some(7));
    for label in ["Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2", "Tile_AnimLoop1"] {
        assert_eq!(t5.get(label), was5.get(label), "tile 18 has no {label}: kept");
    }
    assert_eq!(
        ["Tile_MainLight1", "Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2"]
            .map(|l| t6.integer(l)),
        [Some(7), Some(9), Some(3), Some(4)]
    );
    assert_eq!(t6.get("Tile_AnimLoop1"), was6.get("Tile_AnimLoop1"), "no loops: kept");
}

/// A group or feature is one thing (Jasperre's tile feedback): Next Tile
/// Appearance, Rotate Tile, Refine Tile and Shift + right click leave its
/// tiles as they are, with the status line saying why and how, its tiles
/// flashing red; Tile Properties offers it no variants; a group placed
/// over part of it is refused, as Aurora refuses it; Delete takes it whole.
/// Options › Area › Allow editing tiles of groups and features lets each
/// change, with a warning.
#[test]
fn groups_and_features_change_only_whole() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("group-locked") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let grouped = |h: &mut Harness<'_, Moonglow>| -> Vec<(u32, u32)> {
        let g = grid(h);
        let cells = (0..4).flat_map(|y| (0..4).map(move |x| (x, y)));
        cells.filter(|&(x, y)| index.is_grouped(g.tile(x, y).tile)).collect()
    };
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3, m: egui::Modifiers| {
        let at = screen(h, area, p);
        h.hover_at(at);
        h.run_steps(2);
        press(h, at, true, m);
        press(h, at, false, m);
        h.run_steps(3);
    };
    // (The status line's text.)
    let says = |h: &Harness<'_, Moonglow>, text: &str| h.query_by_label_contains(text).is_some();
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // A barn, its first tile in (1, 1).
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    click_in_sight(&mut h, "Barn 1 2x2");
    h.run_steps(2);
    click(&mut h, Vec3::new(15.0, 15.0, 0.0), egui::Modifiers::NONE);
    let barn = vec![(1, 1), (2, 1), (1, 2), (2, 2)];
    assert_eq!(grouped(&mut h), [(1, 1), (2, 1), (1, 2), (2, 2)]);
    let placed = grid(&mut h);
    // Another over its east half: refused, the first in red.
    click(&mut h, Vec3::new(25.0, 15.0, 0.0), egui::Modifiers::NONE);
    assert_eq!(grid(&mut h), placed, "nothing placed");
    assert!(says(&h, "Place Barn 1 2x2: tiles of a group or feature (in red) change only"));
    let mut red = h.state().area_views[&area].refused.clone().expect("in red").0;
    red.sort();
    let mut whole = barn.clone();
    whole.sort();
    assert_eq!(red, whole);
    // (The cursor over it is red, as Aurora's outline turns.)
    if let Some(dir) = shot_dir("ui-group-locked") {
        h.render().unwrap().save(dir.join("over.png")).unwrap();
    }
    // (The groups closed: the tools above in view.)
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    // The tile tools on one of its tiles: refused, saying why.
    let east = Vec3::new(25.0, 15.0, 0.0);
    for (tool, label) in [
        ("Next Tile Appearance", "Next tile appearance"),
        ("Rotate Tile", "Rotate tile"),
        ("Refine Tile", "Refine tile"),
    ] {
        h.get_by_label(tool).click();
        h.run_steps(2);
        click(&mut h, east, egui::Modifiers::NONE);
        assert_eq!(grid(&mut h), placed, "{tool}: nothing changed");
        assert!(says(&h, &format!("{label}: tiles of a group or feature")), "{tool}");
    }
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    // Shift + right click in Select Tiles; and Tile Properties offers no
    // variants.
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    let at = screen(&h, area, east);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event_modifiers(
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::SHIFT,
            },
            egui::Modifiers::SHIFT,
        );
    }
    h.run_steps(3);
    assert_eq!(grid(&mut h), placed, "Shift + right click: nothing changed");
    assert!(says(&h, "Next tile: tiles of a group or feature"));
    tile_properties_of(&mut h, area, &[east]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert!(props.grouped && props.variants.is_none(), "no variants for a group's tile");
    h.get_by_label_contains("A tile of a group or a feature");
    // (One of the barn's tiles alone: its Height grayed, and why, shown.)
    assert!(props.height_locked);
    assert!(h.get_by_label("Raise Height").accesskit_node().is_disabled());
    h.get_by_label(mg_ui::tile_select::HEIGHT_LOCKED);
    h.state_mut().tile_props = None;
    h.run_steps(2);
    // Out of Select Tiles, the area's own menu on the ground: Rotate Tile
    // refused, the log saying why (the status line is the objects').
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    assert!(!h.state().area_views[&area].tile_mode);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    // (The menu's: the palette has a Rotate Tile button too.)
    popup_item(&h, "Rotate Tile").click();
    h.run_steps(3);
    assert_eq!(grid(&mut h), placed, "the ground menu's Rotate Tile: nothing changed");
    assert!(says(&h, "Rotate tile: tiles of a group or feature"));

    // Allowed: the next appearance is put there, with a warning.
    h.state_mut().settings.edit_group_tiles = true;
    apart(&h, "Next Tile Appearance").click();
    h.run_steps(2);
    click(&mut h, east, egui::Modifiers::NONE);
    assert_ne!(grid(&mut h).tile(2, 1), placed.tile(2, 1), "allowed: changed");
    assert!(says(&h, "Next tile appearance: a group or feature left part changed"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h), placed, "undone");
    // A barn over its east half: the first goes whole.
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    click_in_sight(&mut h, "Barn 1 2x2");

    h.run_steps(2);
    click(&mut h, east, egui::Modifiers::NONE);
    assert_eq!(grouped(&mut h), [(2, 1), (3, 1), (2, 2), (3, 2)]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h), placed, "undone");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    // Not allowed: Delete on one of its tiles takes the whole barn.
    h.state_mut().settings.edit_group_tiles = false;
    if !h.state().area_views[&area].tile_mode {
        area_click(&mut h, "Select Tiles");
        h.run_steps(2);
    }
    click(&mut h, east, egui::Modifiers::NONE);
    assert_eq!(h.state().area_views[&area].tile_selection, [(2, 1)]);
    let at = screen(&h, area, east);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        });
    }
    h.run_steps(3);
    h.get_by_label("Delete").click();
    h.run_steps(3);
    assert_eq!(grouped(&mut h), [], "the whole barn deleted");
}

#[test]
fn rotate_area_carries_its_player_start_in_one_step() {
    use mg_ui::area_reshape::{ResizeDraft, RotateDraft};
    let setup = |m: &mut Module, _: &mg_rules::GameData, area: ResRef| {
        let mut info = m.info().unwrap();
        let r = &mut info.root;
        r.write(&ifo::MOD_ENTRY_AREA, area);
        r.write(&ifo::MOD_ENTRY_X, 35.0);
        r.write(&ifo::MOD_ENTRY_Y, 12.0);
        r.write(&ifo::MOD_ENTRY_Z, 1.25);
        r.write(&ifo::MOD_ENTRY_DIR_X, 0.6);
        r.write(&ifo::MOD_ENTRY_DIR_Y, 0.8);
        m.set_info(&info).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("turn-start", "ttr01", None, 4, None, &setup)
    else {
        return;
    };
    h.state_mut().resize_area = Some(ResizeDraft { area, columns: 4, rows: 2, edges: 0 });
    h.run_steps(2);
    h.get_by_label("OK").click();
    settle(&mut h);
    let read = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let info = ws.doc(&Module::info_key()).unwrap();
        let r = &info.root;
        assert_eq!(r.read(&ifo::MOD_ENTRY_AREA), area);
        assert_eq!(r.read(&ifo::MOD_ENTRY_Z), 1.25);
        [
            r.read(&ifo::MOD_ENTRY_X),
            r.read(&ifo::MOD_ENTRY_Y),
            r.read(&ifo::MOD_ENTRY_DIR_X),
            r.read(&ifo::MOD_ENTRY_DIR_Y),
        ]
    };
    let before = read(&mut h);
    for (turns, expected) in
        [(1, [8.0, 35.0, -0.8, 0.6]), (2, [5.0, 8.0, -0.6, -0.8]), (3, [12.0, 5.0, 0.8, -0.6])]
    {
        h.state_mut().rotate_area = Some(RotateDraft { area, turns });
        h.run_steps(2);
        h.get_by_label("OK").click();
        settle(&mut h);
        if turns == 1
            && let Some(dir) = shot_dir("ui-turn-start")
        {
            h.render().unwrap().save(dir.join("turned.png")).unwrap();
        }
        assert_eq!(read(&mut h), expected);
        let ws = h.state_mut().ws.as_mut().unwrap();
        assert_eq!(ws.can_undo(), Some("Rotate Area"));
        if turns == 1 {
            let path = mg_testkit::scratch_dir("ui-turned-start").join("turned.mod");
            ws.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
            let stored = Module::open(&path).unwrap().info().unwrap();
            assert_eq!(stored.root, ws.doc(&Module::info_key()).unwrap().root);
        }
        ws.undo().unwrap();
        assert_eq!(read(&mut h), before);
        h.state_mut().ws.as_mut().unwrap().redo().unwrap();
        assert_eq!(read(&mut h), expected);
        h.state_mut().ws.as_mut().unwrap().undo().unwrap();
        settle(&mut h);
    }
    // Turning an area the player does not enter leaves module.ifo alone.
    let ws = h.state_mut().ws.as_mut().unwrap();
    let elsewhere = mg_edit::Edit::SetField {
        key: Module::info_key(),
        path: mg_edit::GffPath::root(),
        label: ifo::MOD_ENTRY_AREA.label.into(),
        value: Some(mg_gff::Value::resref(ResRef::from_str("elsewhere").unwrap())),
    };
    ws.apply(mg_edit::Command::new("Change Entry Area", vec![elsewhere])).unwrap();
    let other = ws.doc(&Module::info_key()).unwrap().root.clone();
    h.state_mut().rotate_area = Some(RotateDraft { area, turns: 1 });
    h.run_steps(2);
    h.get_by_label("OK").click();
    settle(&mut h);
    let ws = h.state_mut().ws.as_mut().unwrap();
    assert_eq!(ws.can_undo(), Some("Rotate Area"));
    assert_eq!(ws.doc(&Module::info_key()).unwrap().root, other);
}

#[test]
fn resize_and_rotate_area_from_the_edit_menu() {
    let Some((mut h, area)) = area_harness("reshape") else { return };
    let size = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        let tiles = are.root.list("Tile_List").unwrap().len();
        (are.root.integer("Width").unwrap(), are.root.integer("Height").unwrap(), tiles)
    };
    assert_eq!(size(&mut h), (4, 4, 16));
    menu(&h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Resize Area…").click();
    h.run_steps(2);
    let d = h.state_mut().resize_area.as_mut().expect("the window is open");
    (d.columns, d.rows) = (6, 3);
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert_eq!(size(&mut h), (6, 3, 18));
    // The waypoints at (20, 20) and (30, 20) stay: inside 60 by 30.
    let waypoints = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root
            .list("WaypointList")
            .unwrap()
            .iter()
            .map(|w| (w.float("XPosition").unwrap(), w.float("YPosition").unwrap()))
            .collect::<Vec<_>>()
    };
    assert_eq!(waypoints(&mut h).len(), 2);
    // A quarter turn counter-clockwise: 3 by 6, (20, 20) to (10, 20).
    menu(&h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Rotate Area…").click();
    h.run_steps(2);
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert_eq!(size(&mut h), (3, 6, 18));
    let w = waypoints(&mut h);
    assert!((w[0].0 - 10.0).abs() < 1e-3 && (w[0].1 - 20.0).abs() < 1e-3, "{w:?}");
    // Both undone, one step each.
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(1);
    assert_eq!(size(&mut h), (4, 4, 16));
    // At the south and west edges: two columns come at the west, a row
    // goes at the south, and the waypoints keep their places against the
    // north and east edges: (20, 20) to (40, 10).
    menu(&h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Resize Area…").click();
    h.run_steps(2);
    let d = h.state_mut().resize_area.as_mut().expect("the window is open");
    (d.columns, d.rows, d.edges) = (6, 3, 2);
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert_eq!(size(&mut h), (6, 3, 18));
    let w = waypoints(&mut h);
    assert!((w[0].0 - 40.0).abs() < 1e-3 && (w[0].1 - 10.0).abs() < 1e-3, "{w:?}");
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(1);
    assert_eq!(size(&mut h), (4, 4, 16));
    let w = waypoints(&mut h);
    assert!((w[0].0 - 20.0).abs() < 1e-3 && (w[0].1 - 20.0).abs() < 1e-3, "{w:?}");
}

/// Change Tileset from the Edit menu (an area of the rural tileset laid
/// in the city's, as one step): its tiles are the city's, every one of
/// them fitting its neighbors; its waypoints stay where they were, and
/// the view draws the new tiles. Undone, it is the rural area again.
#[test]
fn change_tileset_from_the_edit_menu() {
    let Some((mut h, area)) = area_harness("change-tileset") else { return };
    let are = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.clone()
    };
    let before = are(&mut h);
    menu(&h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Change Tileset…").click();
    h.run_steps(2);
    let city = ResRef::from_str("tcn01").unwrap();
    let d = h.state_mut().change_tileset.as_mut().expect("the window is open");
    assert_eq!(d.from.to_string(), "ttr01");
    d.to = city;
    h.run_steps(2);
    let d = h.state().change_tileset.as_ref().unwrap();
    let mapping = d.mapping.as_ref().expect("the mapping for tcn01");
    assert!(mapping.terrains.iter().any(|(from, _)| from == "grass"), "{mapping:?}");
    h.get_by_label("OK").click();
    h.run_steps(3);
    let after = are(&mut h);
    assert_eq!(after.resref("Tileset"), Some(city));
    let set = h.state().tileset(city).unwrap();
    let index = mg_tiles::TileIndex::new(&set);
    let grid = mg_area::terrain::grid(&after, &index).expect("the city's tiles");
    let seams = mg_tiles::seams(&index, 4, 4, &grid.tiles);
    assert_eq!(seams.area.len() + seams.groups.len(), 0);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    assert_eq!(git.root.list("WaypointList").unwrap().len(), 2, "the waypoints stay");
    assert!(
        h.state().log.entries.iter().any(|(_, m)| m.starts_with("Change Tileset:")),
        "{:?}",
        h.state().log.entries
    );
    h.run_steps(6);
    let view = &h.state().area_views[&area];
    assert_eq!(view.model.as_ref().unwrap().tiles.len(), 16);
    if std::env::var_os("MG_SHOT").is_some() {
        let dir = mg_testkit::scratch_dir("ui-change-tileset");
        h.render().unwrap().save(dir.join("after.png")).unwrap();
    }
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(1);
    assert_eq!(are(&mut h), before, "undone, the rural area as it was");
}

/// Resize Area from the Edit menu to `columns` by `rows` (the new ground
/// at the north and east), the camera then over all of it.
fn resize_area_to(h: &mut Harness<'_, Moonglow>, area: ResRef, columns: u32, rows: u32) {
    menu(h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Resize Area…").click();
    h.run_steps(2);
    let d = h.state_mut().resize_area.as_mut().expect("the window is open");
    (d.columns, d.rows) = (columns, rows);
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let model = view.model.as_ref().unwrap();
    assert_eq!((model.width, model.height), (columns, rows));
    view.orbit = Some(mg_ui::area_view::Orbit::overview(model));
    h.run_steps(2);
}

/// The area's ARE as the workspace has it.
fn area_are(h: &mut Harness<'_, Moonglow>, area: ResRef) -> mg_gff::Struct {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.clone()
}

/// The Tiles palette open on the area's tileset, brush `brush` chosen.
pub(crate) fn choose_tile_brush(h: &mut Harness<'_, Moonglow>, brush: &str) {
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(h, "Tiles");
    h.run_steps(2);
    click_in_sight(h, brush);
    h.run_steps(2);
}

/// GitHub issue 31: a terrain brush over ground that only the larger area
/// had, when Undo took Resize Area back (twice, as reported: a stroke on
/// the new ground, then the resize). The next frame's preview of the brush
/// read the corner under the pointer, as the larger area had it, in the
/// smaller area's lattice, and panicked ("corner (2, 6) outside the
/// lattice"). The pointer's spot goes with the ground: the brush shows
/// nothing there, and a click there does nothing.
#[test]
fn a_terrain_brush_over_ground_an_undo_took_away_does_nothing() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("terrain-undo-resize") else { return };
    let before = area_are(&mut h, area);
    choose_tile_brush(&mut h, "Water");
    resize_area_to(&mut h, area, 4, 8);
    // Water at corner (2, 6), on the new ground: one command.
    let at = screen(&h, area, Vec3::new(20.0, 60.0, 0.0));
    click_pos(&h, at);
    h.run_steps(3);
    assert!(!h.state().area_views[&area].brush_cursor.is_empty(), "the brush's cursor there");
    assert_ne!(area_are(&mut h, area), before, "painted");
    // The stroke, then the resize, undone with the pointer resting there.
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(1);
    }
    h.run_steps(2);
    let view = &h.state().area_views[&area];
    let model = view.model.as_ref().unwrap();
    assert_eq!((model.width, model.height), (4, 4));
    // (Past the area's north edge now.)
    assert!(view.brush_cursor.is_empty() && view.tile_preview.is_empty());
    assert_eq!(area_are(&mut h, area), before, "both undone");
    // A click there: nothing painted.
    click_pos(&h, at);
    h.run_steps(3);
    assert_eq!(area_are(&mut h, area), before);
    // Redo makes the larger area again, and the pointer's corner with it.
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
        h.run_steps(1);
    }
    h.run_steps(2);
    let view = &h.state().area_views[&area];
    assert_eq!(view.model.as_ref().map(|m| (m.width, m.height)), Some((4, 8)));
    assert!(!view.brush_cursor.is_empty());
}

/// Issue 31's other ways in: a terrain drag going on as Undo takes the
/// larger area back marked corners only the larger area had. The drag
/// goes with them, and letting go paints nothing (nor panics).
#[test]
fn a_terrain_drag_across_an_undo_of_resize_area_paints_nothing() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("terrain-drag-undo-resize") else { return };
    let before = area_are(&mut h, area);
    choose_tile_brush(&mut h, "Raise/Lower");
    resize_area_to(&mut h, area, 4, 8);
    let (from, to) = (
        screen(&h, area, Vec3::new(20.0, 50.0, 0.0)),
        screen(&h, area, Vec3::new(20.0, 70.0, 0.0)),
    );
    h.hover_at(from);
    h.run_steps(1);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
        h.run_steps(1);
    }
    // (The cursor: the squares round the corners marked, and the pointer's.)
    let shapes = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].brush_cursor.len();
    assert!(shapes(&h) > 2, "a drag going on");
    // Undone, the button still down.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(shapes(&h), 0, "the drag goes with the ground it marked");
    assert_eq!(area_are(&mut h, area), before);
    h.hover_at(to + egui::vec2(0.0, -5.0));
    h.run_steps(1);
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(4);
    assert_eq!(area_are(&mut h, area), before, "letting go paints nothing");
}

/// The tile menu's Tile Properties on the tiles selected, the menu opened
/// at `at`.
fn tile_properties_at(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    for pressed in [true, false] {
        let button = egui::PointerButton::Secondary;
        let m = Default::default();
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers: m });
    }
    h.run_steps(2);
    popup_item(h, "Tile Properties").click();
    h.run_steps(3);
}

/// Issue 31 in tile mode: the tiles laid out anew by an Undo of Resize
/// Area, the selection goes, and Tile Properties open on them closes;
/// Delete then deletes nothing (it panicked, reading the tile at an index
/// past the smaller area's).
#[test]
fn tiles_selected_on_ground_an_undo_took_away_are_dropped() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tiles-undo-resize") else { return };
    let before = area_are(&mut h, area);
    resize_area_to(&mut h, area, 4, 8);
    if !h.state().area_views[&area].tile_mode {
        area_click(&mut h, "Select Tiles");
        h.run_steps(2);
    }
    let south = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    let north = screen(&h, area, Vec3::new(15.0, 65.0, 0.0));
    click_pos(&h, south);
    h.run_steps(2);
    h.hover_at(north);
    press(&h, north, true, egui::Modifiers::COMMAND);
    press(&h, north, false, egui::Modifiers::COMMAND);
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].tile_selection, [(1, 1), (1, 6)]);
    // Their Tile Properties: by their places in the list, 5 and 25.
    tile_properties_at(&mut h, north);
    assert_eq!(h.state().tile_props.as_ref().map(|p| p.tiles.clone()), Some(vec![5, 25]));
    h.hover_at(screen(&h, area, Vec3::new(15.0, 15.0, 0.0)));
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(area_are(&mut h, area), before);
    assert!(h.state().tile_props.is_none(), "Tile Properties closed, its places gone");
    assert!(h.state().area_views[&area].tile_selection.is_empty(), "the selection gone");
    // Delete over the view: nothing to delete.
    h.hover_at(screen(&h, area, Vec3::new(15.0, 15.0, 0.0)));
    h.run_steps(1);
    h.key_press(egui::Key::Delete);
    h.run_steps(3);
    assert_eq!(area_are(&mut h, area), before);
}

/// The coordinator's case of issue 31: Rotate Area on a square area keeps
/// its size, but every tile has another place. Tiles selected and Tile
/// Properties open on them before the turn: the selection goes and the
/// window closes, so that neither a change in it (a height) nor Delete
/// lands on the tiles turned into those places; the same across the
/// turn's Undo.
#[test]
fn tiles_selected_across_rotate_area_are_dropped() {
    use glam::Vec3;
    use mg_edit::Command;
    let Some((mut h, area)) = area_harness("tiles-rotate") else { return };
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    // (Where tile (0, 0) is on screen: Tile Properties' pane takes room.)
    let at = |h: &Harness<'_, Moonglow>| screen(h, area, Vec3::new(5.0, 5.0, 0.0));
    click_pos(&h, at(&h));
    h.run_steps(2);
    assert_eq!(h.state().area_views[&area].tile_selection, [(0, 0)]);
    let rotate = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let (are_key, git_key) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
        let are = ws.doc(&are_key).unwrap().root.clone();
        let git = ws.doc(&git_key).unwrap().root.clone();
        let edits = mg_area::reshape::rotate(are_key, git_key, &are, &git, 1);
        h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Rotate Area", edits)));
        h.run_steps(3);
    };
    let tiles =
        |h: &mut Harness<'_, Moonglow>| area_are(h, area).list("Tile_List").unwrap().to_vec();
    for undo in [false, true] {
        let here = at(&h);
        tile_properties_at(&mut h, here);
        assert_eq!(h.state().tile_props.as_ref().map(|p| p.tiles.clone()), Some(vec![0]));
        if undo {
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
            h.run_steps(3);
        } else {
            rotate(&mut h);
        }
        let turned = tiles(&mut h);
        // A height asked of the window, were it open: written into tile 0.
        if let Some(p) = h.state_mut().tile_props.as_mut() {
            p.height = Some(p.first_height + 2);
        }
        h.run_steps(3);
        assert_eq!(tiles(&mut h), turned, "the height went to no tile (undo: {undo})");
        assert!(h.state().tile_props.is_none(), "Tile Properties closed (undo: {undo})");
        assert!(h.state().area_views[&area].tile_selection.is_empty(), "undo: {undo}");
        h.hover_at(at(&h));
        h.run_steps(1);
        h.key_press(egui::Key::Delete);
        h.run_steps(3);
        assert_eq!(tiles(&mut h), turned, "no tile changed (undo: {undo})");
        // Chosen again, for the next round.
        click_pos(&h, at(&h));
        h.run_steps(2);
    }
}

#[test]
fn tiles_copy_and_paste() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness_on("tile-paste", "tic01", None) else { return };
    let tile = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[i].clone()
    };
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
    };
    // (Its Replacement Texture row 4, and another on the tile it will be
    // pasted over: the review's A9, the pasted tile took the old one's.)
    let replace = |i: usize, row: u8| mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::ARE),
        path: mg_edit::GffPath::root().item("Tile_List", i),
        label: "Tile_ReplaceTex".into(),
        value: Some(mg_gff::Value::Byte(row)),
    };
    let rows = mg_edit::Command::new("Rows", vec![replace(5, 4), replace(0, 2)]);
    h.state_mut().actions.push(mg_ui::Action::Apply(rows));
    h.run_steps(3);
    // Tile (1, 1): the room's south-west quarter, a Stone corner at its
    // north-east. Copied, pasted with its south-west tile at (0, 0).
    click(&mut h, Vec3::new(15.0, 15.0, 0.0));
    let copied = tile(&mut h, 5);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    assert!(h.state().tile_clip.is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(1);
    assert!(h.state().area_views[&area].tile_pasting);
    click(&mut h, Vec3::new(5.0, 5.0, 0.0));
    h.run_steps(2);
    assert!(!h.state().area_views[&area].tile_pasting);
    let pasted = tile(&mut h, 0);
    for label in ["Tile_ID", "Tile_Orientation", "Tile_Height", "Tile_MainLight1", "Tile_SrcLight1"]
    {
        assert_eq!(pasted.get(label), copied.get(label), "{label}");
    }
    assert_eq!(pasted.integer("Tile_ReplaceTex"), Some(4), "the copied tile's row");
    // The tiles around fit it: the area's tiles make one lattice.
    let game = h.state().game.as_deref().unwrap();
    let set = mg_area::tileset(game, ResRef::from_str("tic01").unwrap()).unwrap();
    let index = mg_tiles::TileIndex::new(&set);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
    let g = mg_area::terrain::grid(&are.root, &index).unwrap();
    let (_, bad) = mg_tiles::Lattice::from_tiles(&index, 4, 4, &g.tiles).unwrap();
    assert!(bad.is_empty(), "tiles disagree at {bad:?}");
}

#[test]
fn a_terrain_brush_paints_every_corner_it_is_dragged_across() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("terrain-drag") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let water = index.terrain("Water").unwrap();
    let lattice = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap().lattice
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    let before = lattice(&mut h);
    // Dragged from corner (1, 2) to corner (3, 2), 10 m apart each, then
    // run back to (2, 2): (3, 2) is let go.
    let from = screen(&h, area, Vec3::new(10.0, 20.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for x in [12.0, 16.0, 20.0, 24.0, 28.0, 30.0, 27.0, 23.0, 20.0] {
        h.hover_at(screen(&h, area, Vec3::new(x, 20.0, 0.0)));
        h.run_steps(1);
    }
    // Nothing is painted before the button is let go.
    assert_eq!(lattice(&mut h), before);
    let to = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let after = lattice(&mut h);
    for x in 1..=2 {
        assert_eq!(after.corner(x, 2).terrain, water, "corner ({x}, 2)");
    }
    for x in [0, 3] {
        assert_eq!(after.corner(x, 2).terrain, before.corner(x, 2).terrain, "corner ({x}, 2)");
    }
    // The drag is one command: one undo takes all of it back.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(lattice(&mut h), before);
    // With Ctrl held the press is the camera's (Ctrl + drag moves the
    // view): the brush paints nothing, dragged or let go where it was.
    let ctrl = egui::Modifiers::COMMAND;
    press(&h, from, true, ctrl);
    h.run_steps(1);
    for x in [12.0, 16.0, 20.0] {
        h.hover_at(screen(&h, area, Vec3::new(x, 20.0, 0.0)));
        h.run_steps(1);
    }
    let at = h.state().area_views[&area].screen_pos(Vec3::new(20.0, 20.0, 0.0)).unwrap_or(to);
    press(&h, at, false, ctrl);
    h.run_steps(3);
    let spot = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(spot);
    press(&h, spot, true, ctrl);
    press(&h, spot, false, ctrl);
    h.run_steps(3);
    assert_eq!(lattice(&mut h), before, "a Ctrl + drag and a Ctrl + click paint nothing");
    // And the next plain click paints as before.
    press(&h, spot, true, egui::Modifiers::NONE);
    press(&h, spot, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_ne!(lattice(&mut h), before);
}

#[test]
fn cursors_that_only_choose_tiles_again_are_blue() {
    use glam::Vec3;
    use mg_ui::terrain_mode::CYCLE;
    let Some((mut h, area)) = area_harness("cycle-cursor") else { return };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    let colors = |h: &Harness<'_, Moonglow>| -> Vec<egui::Color32> {
        h.state().area_views[&area].brush_cursor.iter().map(|(_, c)| *c).collect()
    };
    // A crosser over grass: a drag from there lays it, green.
    let green = egui::Color32::from_rgb(80, 220, 80);
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    let at = screen(&h, area, Vec3::new(13.0, 15.0, 0.0));
    h.hover_at(at);
    h.run_steps(3);
    assert_eq!(colors(&h), [green]);
    press(&h, at, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for x in [16.0, 19.0, 22.0] {
        h.hover_at(screen(&h, area, Vec3::new(x, 15.0, 0.0)));
        h.run_steps(1);
    }
    h.run_steps(2);
    assert!(!colors(&h).contains(&CYCLE), "{:?}", colors(&h));
    let to = screen(&h, area, Vec3::new(22.0, 15.0, 0.0));
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    // Over the road it laid, a click only chooses the tile again: blue.
    h.hover_at(screen(&h, area, Vec3::new(19.0, 15.0, 0.0)));
    h.run_steps(3);
    assert_eq!(colors(&h), [CYCLE]);
    // The Eraser erases, and with Shift steps the tile through those that
    // fit: blue then.
    beside_header(&h, "Eraser").click();
    h.run_steps(2);
    h.hover_at(at);
    h.run_steps(3);
    assert!(!colors(&h).contains(&CYCLE), "{:?}", colors(&h));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.run_steps(3);
    assert_eq!(colors(&h), [CYCLE]);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
    // A terrain brush on a corner of its own terrain adds none, it chooses
    // the tiles again: blue; elsewhere it paints. (Corner (3, 3), clear of
    // the road.)
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    let corner = screen(&h, area, Vec3::new(30.0, 30.0, 0.0));
    h.hover_at(corner);
    h.run_steps(3);
    assert_eq!(colors(&h), [egui::Color32::from_rgb(80, 220, 80)], "grass: it paints");
    for pressed in [true, false] {
        let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
        h.event(egui::Event::PointerButton { pos: corner, button, pressed, modifiers });
    }
    h.run_steps(3);
    assert_eq!(colors(&h), [CYCLE], "water on water");
}

#[test]
fn a_crosser_click_lays_it_on_the_edge_of_the_quarter_clicked() {
    // A doorway in a wall is a click near the tile's side, as in Aurora
    // (`aurora_terrain`'s clicks); the cursor, that quarter, is red where
    // no tile fits it, and a click there changes nothing.
    use glam::Vec3;
    use mg_tiles::{EAST, TileIndex, WEST};
    let Some((mut h, area)) = area_harness_on("crosser-click", "tic01", None) else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("tic01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        h.run_steps(3);
        let colors: Vec<egui::Color32> =
            h.state().area_views[&area].brush_cursor.iter().map(|(_, c)| *c).collect();
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
        colors
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Doorway");
    h.run_steps(2);
    let doorway = index.crosser("Doorway").expect("tic01's Doorway");
    let (green, red) = (egui::Color32::from_rgb(80, 220, 80), egui::Color32::from_rgb(230, 60, 60));

    // Near the east side of tile (0, 1): a doorway between it and (1, 1).
    let before = grid(&mut h);
    assert_eq!(click(&mut h, Vec3::new(8.0, 15.0, 0.0)), [green]);
    let l = grid(&mut h).lattice;
    assert_eq!(l.cell(0, 1).edges[EAST], Some(doorway));
    assert_eq!(l.cell(1, 1).edges[WEST], Some(doorway));
    let changed: Vec<(u32, u32)> = (0..4)
        .flat_map(|y| (0..4).map(move |x| (x, y)))
        .filter(|&(x, y)| l.cell(x, y) != before.lattice.cell(x, y))
        .collect();
    assert_eq!(changed, [(0, 1), (1, 1)], "only the two tiles either side");
    // One undo takes it back.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h).lattice, before.lattice);

    // A quarter no tile fits a doorway at (beside the area's stone room):
    // red, and the click is refused.
    let g = grid(&mut h);
    let refused = (0..4u32)
        .flat_map(|y| (0..4u32).flat_map(move |x| (0..4usize).map(move |e| ((x, y), e))))
        .find(|&q| g.draw_crosser(&index, &[q], &[], doorway).is_none());
    let ((x, y), e) = refused.expect("a quarter that refuses a doorway");
    // That quarter's middle, a metre and a half in from its edge.
    let (dx, dy) = [(0.0, -3.5), (3.5, 0.0), (0.0, 3.5), (-3.5, 0.0)][e];
    let p = Vec3::new(x as f32 * 10.0 + 5.0 + dx, y as f32 * 10.0 + 5.0 + dy, 0.0);
    assert_eq!(click(&mut h, p), [red], "quarter {e} of ({x}, {y})");
    assert_eq!(grid(&mut h).lattice, before.lattice);
}

#[test]
fn a_crosser_drag_lays_what_fits_and_passes_over_the_rest() {
    // As Aurora's brush (aurora_terrain's drags): a doorway dragged along
    // the row of the area's stone room, which takes none on two of its
    // sides. Refused whole before; now the rest is laid, and the quarters
    // passed over are red while the drag lasts.
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness_on("crosser-lay", "tic01", None) else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("tic01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Doorway");
    h.run_steps(2);
    let doorway = index.crosser("Doorway").expect("tic01's Doorway");
    let red = egui::Color32::from_rgb(230, 60, 60);
    let before = grid(&mut h);

    let from = screen(&h, area, Vec3::new(5.0, 15.0, 0.0));
    h.hover_at(from);
    h.run_steps(2);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    let mut x = 7.0;
    while x <= 35.0 {
        h.hover_at(screen(&h, area, Vec3::new(x, 15.0, 0.0)));
        h.run_steps(1);
        x += 2.0;
    }
    h.run_steps(2);
    let view = &h.state().area_views[&area];
    let quarters = view.crossing.clone();
    let colors: Vec<egui::Color32> = view.brush_cursor.iter().map(|(_, c)| *c).collect();
    let (whole, (laid, passed)) = (
        before.draw_crosser(&index, &quarters, &[], doorway),
        before.lay_crosser(&index, &quarters, &[], doorway),
    );
    assert!(whole.is_none(), "the drag is refused as a whole: {quarters:?}");
    let laid = laid.expect("some of it fits");
    assert!(!passed.is_empty());
    assert!(colors.contains(&red), "the quarters passed over red: {colors:?}");
    let to = screen(&h, area, Vec3::new(35.0, 15.0, 0.0));
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let l = grid(&mut h).lattice;
    assert_ne!(l, before.lattice, "something laid");
    for y in 0..4 {
        for x in 0..4 {
            assert_eq!(l.cell(x, y).edges, laid.lattice.cell(x, y).edges, "({x}, {y})");
        }
    }
}

#[test]
fn the_eraser_erases_every_tile_it_is_dragged_across() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("eraser-drag") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let lattice = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap().lattice
    };
    let drag = |h: &mut Harness<'_, Moonglow>, path: &[Vec3]| {
        let from = screen(h, area, path[0]);
        h.hover_at(from);
        press(h, from, true, egui::Modifiers::NONE);
        h.run_steps(1);
        for &p in &path[1..] {
            h.hover_at(screen(h, area, p));
            h.run_steps(1);
        }
        press(h, screen(h, area, path[path.len() - 1]), false, egui::Modifiers::NONE);
        h.run_steps(2);
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    // Two roads, along the first row and the third.
    for y in [5.0, 25.0] {
        let path: Vec<Vec3> =
            [7.0, 12.0, 18.0, 24.0, 25.0].iter().map(|&x| Vec3::new(x, y, 0.0)).collect();
        drag(&mut h, &path);
    }
    let roads = lattice(&mut h);
    let road = |l: &mg_tiles::Lattice, y: u32| l.cell(1, y).edges.iter().any(Option::is_some);
    assert!(road(&roads, 0) && road(&roads, 2), "two roads drawn");

    // One Eraser drag down across both: each is erased.
    beside_header(&h, "Eraser").click();
    h.run_steps(2);
    let path: Vec<Vec3> =
        [5.0, 10.0, 15.0, 20.0, 25.0].iter().map(|&y| Vec3::new(15.0, y, 0.0)).collect();
    drag(&mut h, &path);
    let l = lattice(&mut h);
    assert!(!road(&l, 0) && !road(&l, 2), "both roads erased");

    // As one command.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(lattice(&mut h), roads);
}

#[test]
fn a_right_click_with_a_crosser_on_its_own_tile_erases_it() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("crosser-right-click") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let lattice = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap().lattice
    };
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
        h.run_steps(2);
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    // A road along the first row.
    let from = screen(&h, area, Vec3::new(7.0, 5.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for x in [12.0, 18.0, 24.0, 25.0] {
        h.hover_at(screen(&h, area, Vec3::new(x, 5.0, 0.0)));
        h.run_steps(1);
    }
    press(&h, screen(&h, area, Vec3::new(25.0, 5.0, 0.0)), false, egui::Modifiers::NONE);
    h.run_steps(2);
    let road = lattice(&mut h);
    assert!(road.cell(1, 0).edges.iter().any(Option::is_some), "a road drawn");

    // On grass, the brush still chosen: nothing is erased.
    right_click(&mut h, Vec3::new(15.0, 25.0, 0.0));
    assert_eq!(lattice(&mut h), road);
    // On the road's east quarter of tile (1, 0): the tile is erased, as the
    // Eraser's click there, and the brush stays.
    right_click(&mut h, Vec3::new(18.0, 5.0, 0.0));
    assert!((0..4).all(|x| lattice(&mut h).cell(x, 0).edges == [None; 4]));
    assert!(h.state().palette.tile_brush.is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(lattice(&mut h), road);

    // A stream across the road (along the second row, the road turned up
    // the second column): a right click with Road on their tile takes the
    // road, and the stream stays.
    let drag = |h: &mut Harness<'_, Moonglow>, path: &[Vec3]| {
        let from = screen(h, area, path[0]);
        h.hover_at(from);
        press(h, from, true, egui::Modifiers::NONE);
        h.run_steps(1);
        for &p in &path[1..] {
            h.hover_at(screen(h, area, p));
            h.run_steps(1);
        }
        press(h, screen(h, area, path[path.len() - 1]), false, egui::Modifiers::NONE);
        h.run_steps(2);
    };
    right_click(&mut h, Vec3::new(18.0, 5.0, 0.0));
    click_in_sight(&mut h, "Stream");
    h.run_steps(2);
    let along: Vec<Vec3> =
        [3.0, 8.0, 14.0, 20.0, 26.0, 32.0, 37.0].iter().map(|&x| Vec3::new(x, 15.0, 0.0)).collect();
    drag(&mut h, &along);
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    let up: Vec<Vec3> =
        [3.0, 8.0, 14.0, 20.0, 26.0, 32.0, 37.0].iter().map(|&y| Vec3::new(15.0, y, 0.0)).collect();
    drag(&mut h, &up);
    let (road_c, stream_c) = (index.crosser("Road").unwrap(), index.crosser("Stream").unwrap());
    let has = |l: &mg_tiles::Lattice, c| l.cell(1, 1).edges.contains(&Some(c));
    let crossing = lattice(&mut h);
    assert!(has(&crossing, road_c) && has(&crossing, stream_c), "{:?}", crossing.cell(1, 1));
    right_click(&mut h, Vec3::new(15.0, 18.0, 0.0));
    let l = lattice(&mut h);
    assert!(!has(&l, road_c) && has(&l, stream_c), "{:?}", l.cell(1, 1));
}

#[test]
fn refine_tile_steps_a_tile_through_those_that_fit_and_paints_nothing() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("refine-tile") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // (Its place among the tools: `tile_tools_change_a_tile_s_appearance_and_turn_it`.)
    apart(&h, "Refine Tile").click();
    h.run_steps(2);
    let before = grid(&mut h);
    let next = mg_tiles::paint::next_fit(&index, &before.lattice.cell(1, 1), before.tile(1, 1))
        .expect("Rural's grass has other tiles");
    // (Previous Variant: a step back from it is where it was.)
    let back = mg_tiles::paint::step_fit(&index, &before.lattice.cell(1, 1), next, true);
    assert_eq!(back, Some(before.tile(1, 1)));
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    h.run_steps(3);
    let cursor: Vec<_> = h.state().area_views[&area].brush_cursor.iter().map(|(_, c)| *c).collect();
    assert_eq!(cursor, [mg_ui::terrain_mode::CYCLE]);
    for pressed in [true, false] {
        let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(3);
    let after = grid(&mut h);
    assert_eq!(after.tile(1, 1), next, "the next tile that fits");
    assert_eq!(after.lattice, before.lattice, "no terrain painted");
    for (x, y) in [(0, 1), (2, 1), (1, 0), (1, 2)] {
        assert_eq!(after.tile(x, y), before.tile(x, y), "({x}, {y}) is as it was");
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h).tile(1, 1), before.tile(1, 1));
}

/// A right click on a tile opens the tile's items without Select Tiles
/// (a builder's tile feedback): on the ground with no object there, the
/// area's menu has them (as Aurora's has Tile Properties for a tile;
/// since M4's U5 its Tile Properties takes Select Tiles with that tile
/// selected, the Right Dock's panel showing it); on an object, not. With
/// a terrain brush, the tile menu, the brush kept.
#[test]
fn a_right_click_on_a_tile_opens_its_menu_without_select_tiles() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-menu") else { return };
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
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
    assert!(!h.state().area_views[&area].tile_mode);
    // The ground of tile (1, 1): its items first, the area's after.
    let ground = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    right_click(&mut h, ground);
    let items = menu_items(&h, "Set Start Location Here");
    if let Some(dir) = shot_dir("ui-tile-menu-ground") {
        h.render().unwrap().save(dir.join("ground.png")).unwrap();
    }
    // (Its steps in the menu's Kind group, Show Another Tile… in View,
    // Tile Properties last: the area's rows between them.)
    assert_eq!(
        items,
        [
            "Next Tile Appearance",
            "Previous Tile Appearance",
            "Rotate Tile",
            "Shift Height…",
            "Flatten Tiles…",
            "Paste Ctrl+V",
            "Add Light Here",
            "Set Start Location Here",
            "Test",
            "Show Another Tile…",
            "Tile Properties"
        ],
        "{items:?}"
    );
    popup_item(&h, "Tile Properties").click();
    h.run_steps(2);
    let props = h.state().tile_props.clone().expect("Tile Properties shows the tile");
    assert_eq!(props.tiles, [5]);
    assert!(h.state().area_views[&area].tile_mode, "Select Tiles taken");
    assert_eq!(h.state().area_views[&area].tile_selection, [(1, 1)]);
    area_click(&mut h, "Select Objects");
    h.run_steps(2);
    assert!(!h.state().area_views[&area].tile_mode);
    // A waypoint: its menu, no tile's items.
    let waypoint = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    right_click(&mut h, waypoint);
    let items = menu_items(&h, "Properties");
    assert!(!items.iter().any(|i| i.contains("Tile")), "{items:?}");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // Painting Grass: a right click is the tile menu, and Grass stays.
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Grass");
    h.run_steps(2);
    right_click(&mut h, ground);
    let items = menu_items(&h, "Tile Properties");
    assert_eq!(
        items,
        [
            "Put Down Grass",
            "Next Tile Appearance",
            "Previous Tile Appearance",
            "Rotate Tile",
            "Shift Height…",
            "Flatten Tiles…",
            "Show Another Tile…",
            "Tile Properties"
        ]
    );
    assert!(h.state().palette.tile_brush.is_some(), "the brush kept");
    if let Some(dir) = shot_dir("ui-tile-menu") {
        h.render().unwrap().save(dir.join("painting.png")).unwrap();
    }
    h.get_by_label("Put Down Grass").click();
    h.run_steps(2);
    assert!(h.state().palette.tile_brush.is_none());
    // The palette's Select Tiles: the view's tile mode, the brush let go.
    h.get_by_label("Raise/Lower").click();
    h.run_steps(2);
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    assert!(h.state().area_views[&area].tile_mode);
    assert!(h.state().palette.tile_brush.is_none());
    // A brush chosen: out of tile mode.
    click_in_sight(&mut h, "Grass");
    h.run_steps(2);
    assert!(!h.state().area_views[&area].tile_mode);
}

/// Next and Previous Tile Appearance and Rotate Tile, from the tiles
/// palette and the tile menu (a builder's tile feedback): another tile of
/// the kind, the same tile turned (its lights kept), each one undoable
/// step; the terrain as it was.
#[test]
fn tile_tools_change_a_tile_s_appearance_and_turn_it() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    use mg_tiles::paint::{step_appearance, turn_fit};
    let Some((mut h, area)) = area_harness("tile-tools") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let tile = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[5].clone()
    };
    let undo_label =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // The tools, in order: Select Tiles, the Eraser, Refine Tile, the
    // three, Raise/Lower; then the terrains (Rural's Grass, Road, Water…).
    let top = |h: &Harness<'_, Moonglow>, label: &str| apart(h, label).rect().top();
    let order = [
        "Select Tiles",
        "Eraser",
        "Refine Tile",
        "Next Tile Appearance",
        "Previous Tile Appearance",
        "Rotate Tile",
        "Raise/Lower",
    ];
    for pair in order.windows(2) {
        assert!(top(&h, pair[0]) < top(&h, pair[1]), "{} above {}", pair[0], pair[1]);
    }
    for terrain in ["Grass", "Road", "Water"] {
        assert!(top(&h, "Raise/Lower") < top(&h, terrain), "Raise/Lower is above {terrain}");
    }
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    let click = |h: &mut Harness<'_, Moonglow>| {
        h.hover_at(at);
        h.run_steps(2);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    let before = grid(&mut h);
    let cell = before.lattice.cell(1, 1);
    let now = before.tile(1, 1);
    // Next, then Previous: another tile, then back.
    apart(&h, "Next Tile Appearance").click();
    h.run_steps(2);
    click(&mut h);
    let next = step_appearance(&index, &cell, now, false).expect("Rural's grass has others");
    assert_ne!(next.tile, now.tile);
    let g = grid(&mut h);
    assert_eq!(g.tile(1, 1), next);
    assert_eq!(g.lattice, before.lattice, "no terrain painted");
    assert_eq!(undo_label(&h).as_deref(), Some("Next tile appearance"));
    apart(&h, "Previous Tile Appearance").click();
    h.run_steps(2);
    click(&mut h);
    assert_eq!(grid(&mut h).tile(1, 1), now, "a step back");
    assert_eq!(undo_label(&h).as_deref(), Some("Previous tile appearance"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h).tile(1, 1), next, "undone");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h).tile(1, 1), now, "undone");
    // Rotate: the same tile a quarter round, its lights as they were.
    let lights = |t: &mg_gff::Struct| {
        ["Tile_MainLight1", "Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2"]
            .map(|l| t.integer(l))
    };
    let was = tile(&mut h);
    apart(&h, "Rotate Tile").click();
    h.run_steps(2);
    click(&mut h);
    let turned = turn_fit(&index, &cell, now, false).expect("grass turns");
    assert_eq!(turned.tile, now.tile);
    assert_eq!(grid(&mut h).tile(1, 1), turned);
    assert_eq!(lights(&tile(&mut h)), lights(&was), "the lights kept");
    assert_eq!(undo_label(&h).as_deref(), Some("Rotate tile"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(tile(&mut h), was, "undone");
    // The tile menu's, in tile mode: on the tile selected.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    click(&mut h);
    assert_eq!(h.state().area_views[&area].tile_selection, [(1, 1)]);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    // (In tile mode its keys at the right, which step the tiles selected.)
    popup_item(&h, "Rotate Tile R").click();
    h.run_steps(3);
    assert_eq!(grid(&mut h).tile(1, 1), turned);
    assert_eq!(undo_label(&h).as_deref(), Some("Rotate tile"));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    popup_item(&h, "Next Tile Appearance N").click();
    h.run_steps(3);
    let other = step_appearance(&index, &cell, turned, false).unwrap();
    assert_eq!(grid(&mut h).tile(1, 1), other);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(tile(&mut h), was, "both undone");
}

/// The tiles palette's Next and Previous Tile Appearance and Rotate Tile
/// on the tiles selected in Select Tiles (the owner's report: Next Tile
/// Appearance dropped the selection and changed nothing): each selected
/// tile steps on its own, as the tile menu steps them, one step to undo;
/// Select Tiles and the selection stay, so another click steps them again.
/// A group's tile refuses, saying why, the group in red.
#[test]
fn palette_tile_tools_step_the_selected_tiles() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    use mg_tiles::paint::{step_appearance, turn_fit};
    let Some((mut h, area)) = area_harness("tile-tools-selected") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let tiles = |h: &mut Harness<'_, Moonglow>| tile_list(h, area);
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3, m: egui::Modifiers| {
        let at = screen(h, area, p);
        h.hover_at(at);
        h.run_steps(2);
        press(h, at, true, m);
        press(h, at, false, m);
        h.run_steps(3);
    };
    // Select Tiles, its selection, and no brush chosen.
    let selecting = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        (view.tile_mode, view.tile_selection.clone(), h.state().palette.tile_brush.is_none())
    };
    let undo = |h: &mut Harness<'_, Moonglow>| {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(3);
    };
    let shots = shot_dir("ui-tile-tools-selected");
    let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        h.run_steps(10);
        if let Some(ref shots) = shots {
            h.render().unwrap().save(shots.join(format!("{name}.png"))).unwrap();
        }
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    let (a, b) = (Vec3::new(15.0, 15.0, 0.0), Vec3::new(25.0, 15.0, 0.0));
    click(&mut h, a, egui::Modifiers::NONE);
    let one = vec![(1, 1)];
    assert_eq!(selecting(&h), (true, one.clone(), true));
    let before = grid(&mut h);
    let list = tiles(&mut h);
    let cell = |c: (u32, u32)| before.lattice.cell(c.0, c.1);
    let now = before.tile(1, 1);

    // Next: the selected tile steps, the selection stays; again, a step
    // further; each one step to undo.
    shot(&mut h, "one-before");
    apart(&h, "Next Tile Appearance").click();
    h.run_steps(3);
    shot(&mut h, "one-next");
    let next = step_appearance(&index, &cell((1, 1)), now, false).expect("grass has others");
    assert_ne!(next.tile, now.tile);
    assert_eq!(grid(&mut h).tile(1, 1), next, "the selected tile's next appearance");
    assert_eq!(grid(&mut h).lattice, before.lattice, "no terrain painted");
    assert_eq!(selecting(&h), (true, one.clone(), true), "Select Tiles and the selection kept");
    assert_eq!(undo_label(&h).as_deref(), Some("Next tile appearance"));
    only_changed(&list, &tiles(&mut h), &[5]);
    apart(&h, "Next Tile Appearance").click();
    h.run_steps(3);
    let further = step_appearance(&index, &cell((1, 1)), next, false).unwrap();
    assert_eq!(grid(&mut h).tile(1, 1), further, "a second click: a step further");
    undo(&mut h);
    assert_eq!(grid(&mut h).tile(1, 1), next, "one undo: the second step");
    undo(&mut h);
    assert_eq!(grid(&mut h), before, "one undo: the first");
    assert_eq!(tiles(&mut h), list);

    // Previous: a step back.
    apart(&h, "Previous Tile Appearance").click();
    h.run_steps(3);
    let back = step_appearance(&index, &cell((1, 1)), now, true).unwrap();
    assert_eq!(grid(&mut h).tile(1, 1), back);
    assert_eq!(selecting(&h), (true, one.clone(), true));
    assert_eq!(undo_label(&h).as_deref(), Some("Previous tile appearance"));
    undo(&mut h);
    assert_eq!(grid(&mut h), before, "undone");

    // Rotate: the same tile a quarter round, its lights kept; with Shift,
    // the other way.
    apart(&h, "Rotate Tile").click();
    h.run_steps(3);
    let turned = turn_fit(&index, &cell((1, 1)), now, false).expect("grass turns");
    assert_eq!(grid(&mut h).tile(1, 1), turned);
    let lights = |t: &mg_gff::Struct| {
        ["Tile_MainLight1", "Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2"]
            .map(|l| t.integer(l))
    };
    assert_eq!(lights(&tiles(&mut h)[5]), lights(&list[5]), "the lights kept");
    assert_eq!(selecting(&h), (true, one.clone(), true));
    assert_eq!(undo_label(&h).as_deref(), Some("Rotate tile"));
    undo(&mut h);
    assert_eq!(tiles(&mut h), list, "undone");
    apart(&h, "Rotate Tile").click_modifiers(egui::Modifiers::SHIFT);
    h.run_steps(3);
    let clockwise = turn_fit(&index, &cell((1, 1)), now, true).unwrap();
    assert_eq!(grid(&mut h).tile(1, 1), clockwise, "Shift: clockwise");
    undo(&mut h);
    assert_eq!(tiles(&mut h), list, "undone");

    // Two tiles (Ctrl + click adds the second): each its own step, one
    // step to undo for both.
    click(&mut h, b, egui::Modifiers::COMMAND);
    let two = vec![(1, 1), (2, 1)];
    assert_eq!(selecting(&h), (true, two.clone(), true));
    shot(&mut h, "two-before");
    for (tool, label) in [
        ("Next Tile Appearance", "Next tile appearance"),
        ("Previous Tile Appearance", "Previous tile appearance"),
        ("Rotate Tile", "Rotate tile"),
    ] {
        apart(&h, tool).click();
        h.run_steps(3);
        let g = grid(&mut h);
        for c in [(1, 1), (2, 1)] {
            let was = before.tile(c.0, c.1);
            let made = match tool {
                "Rotate Tile" => turn_fit(&index, &cell(c), was, false),
                _ => step_appearance(&index, &cell(c), was, tool.contains("Previous")),
            };
            assert_eq!(g.tile(c.0, c.1), made.unwrap(), "{tool}: tile {c:?} on its own");
        }
        assert_eq!(g.lattice, before.lattice, "{tool}: no terrain painted");
        only_changed(&list, &tiles(&mut h), &[5, 6]);
        assert_eq!(selecting(&h), (true, two.clone(), true), "{tool}: the selection kept");
        assert_eq!(undo_label(&h).as_deref(), Some(label));
        if label == "Next tile appearance" {
            shot(&mut h, "two-next");
        }
        undo(&mut h);
        assert_eq!(tiles(&mut h), list, "{tool}: one undo for both");
    }

    // A group's tile: refused, saying why, the group in red; the
    // selection kept.
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    click_in_sight(&mut h, "Barn 1 2x2");
    h.run_steps(2);
    click(&mut h, a, egui::Modifiers::NONE);
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    let placed = grid(&mut h);
    assert!(index.is_grouped(placed.tile(2, 1).tile), "the barn placed");
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    click(&mut h, b, egui::Modifiers::NONE);
    let east = vec![(2, 1)];
    assert_eq!(selecting(&h), (true, east.clone(), true));
    for (tool, label) in
        [("Next Tile Appearance", "Next tile appearance"), ("Rotate Tile", "Rotate tile")]
    {
        h.state_mut().area_views.get_mut(&area).unwrap().refused = None;
        apart(&h, tool).click();
        h.run_steps(3);
        assert_eq!(grid(&mut h), placed, "{tool}: nothing changed");
        let says = format!("{label}: tiles of a group or feature");
        assert!(h.query_by_label_contains(&says).is_some(), "{tool}: the status line says why");
        let mut red = h.state().area_views[&area].refused.clone().expect("in red").0;
        red.sort();
        assert_eq!(red, [(1, 1), (1, 2), (2, 1), (2, 2)], "{tool}: the barn in red");
        assert_eq!(selecting(&h), (true, east.clone(), true), "{tool}: the selection kept");
    }
    shot(&mut h, "group-refused");

    // No selection: the tool is chosen, as ever, Select Tiles let go.
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection.clear();
    h.run_steps(2);
    apart(&h, "Next Tile Appearance").click();
    h.run_steps(2);
    let brush = h.state().palette.tile_brush.clone().map(|b| b.brush);
    assert_eq!(brush, Some(mg_area::terrain::Brush::Appearance { back: false }));
    assert!(!h.state().area_views[&area].tile_mode);
    assert_eq!(grid(&mut h), placed, "nothing changed until a tile is clicked");
}

/// The tiles palette's Refine Tile and Eraser on the selected tiles (the
/// owner's report): Refine Tile refines them as its drag over them would
/// (the first the next tile that fits, the others of its kind made that
/// tile), the Eraser deletes them as Delete does, each one step to undo,
/// Select Tiles and the selection kept. And the tile tools' keys: on the
/// selection the same; without one, the tool chosen (pressed again, put
/// down). A refusal's reason begins Select Tiles' status line, where a
/// narrow view doesn't cut it off.
#[test]
fn refine_eraser_and_the_tile_tools_keys_act_on_the_selected_tiles() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    use mg_tiles::paint::{next_fit, step_appearance, turn_fit};
    let Some((mut h, area)) = area_harness("tile-tools-keys") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3, m: egui::Modifiers| {
        let at = screen(h, area, p);
        h.hover_at(at);
        h.run_steps(2);
        press(h, at, true, m);
        press(h, at, false, m);
        h.run_steps(3);
    };
    let selecting = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        (view.tile_mode, view.tile_selection.clone(), h.state().palette.tile_brush.is_none())
    };
    let undo = |h: &mut Harness<'_, Moonglow>| {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(3);
    };
    // A key over the area view.
    let key = |h: &mut Harness<'_, Moonglow>, m: egui::Modifiers, k: egui::Key| {
        h.hover_at(screen(h, area, Vec3::new(35.0, 35.0, 0.0)));
        h.run_steps(1);
        h.key_press_modifiers(m, k);
        h.run_steps(3);
    };
    let shots = shot_dir("ui-tile-tools-keys");
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    let (a, b) = (Vec3::new(15.0, 15.0, 0.0), Vec3::new(25.0, 15.0, 0.0));
    click(&mut h, a, egui::Modifiers::NONE);
    click(&mut h, b, egui::Modifiers::COMMAND);
    let two = vec![(1, 1), (2, 1)];
    assert_eq!(selecting(&h), (true, two.clone(), true));
    let before = grid(&mut h);
    let cell = |c: (u32, u32)| before.lattice.cell(c.0, c.1);

    // Refine Tile: the first the next that fits, the second (grass too)
    // the same tile.
    apart(&h, "Refine Tile").click();
    h.run_steps(3);
    let first = next_fit(&index, &cell((1, 1)), before.tile(1, 1)).expect("grass has others");
    let g = grid(&mut h);
    assert_eq!(g.tile(1, 1), first, "the first: the next that fits");
    assert_eq!(g.tile(2, 1).tile, first.tile, "the second made that tile too");
    assert_eq!(g.lattice, before.lattice, "no terrain painted");
    assert_eq!(selecting(&h), (true, two.clone(), true), "Select Tiles and the selection kept");
    assert_eq!(undo_label(&h).as_deref(), Some("Refine tiles"));
    undo(&mut h);
    assert_eq!(grid(&mut h), before, "one undo");
    // Its key, T: the same.
    key(&mut h, egui::Modifiers::NONE, egui::Key::T);
    assert_eq!(grid(&mut h).tile(1, 1), first, "T: Refine Tile on the selection");
    assert_eq!(selecting(&h), (true, two.clone(), true));
    undo(&mut h);

    // The other tools' keys on the selection: N, Shift+N, R, Shift+R.
    for (m, k, label) in [
        (egui::Modifiers::NONE, egui::Key::N, "Next tile appearance"),
        (egui::Modifiers::SHIFT, egui::Key::N, "Previous tile appearance"),
        (egui::Modifiers::NONE, egui::Key::R, "Rotate tile"),
        (egui::Modifiers::SHIFT, egui::Key::R, "Rotate tile"),
    ] {
        key(&mut h, m, k);
        let g = grid(&mut h);
        for c in two.iter().copied() {
            let was = before.tile(c.0, c.1);
            let made = match k {
                egui::Key::R => turn_fit(&index, &cell(c), was, m.shift),
                _ => step_appearance(&index, &cell(c), was, m.shift),
            };
            assert_eq!(g.tile(c.0, c.1), made.unwrap(), "{label} ({m:?}): tile {c:?}");
        }
        assert_eq!(undo_label(&h).as_deref(), Some(label));
        assert_eq!(selecting(&h), (true, two.clone(), true), "{label}: the selection kept");
        undo(&mut h);
        assert_eq!(grid(&mut h), before, "{label}: undone");
    }

    // A barn: the Eraser on one of its tiles takes it all, as Delete; X
    // the same.
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    click_in_sight(&mut h, "Barn 1 2x2");
    h.run_steps(2);
    click(&mut h, a, egui::Modifiers::NONE);
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    let placed = grid(&mut h);
    assert!(index.is_grouped(placed.tile(2, 1).tile), "the barn placed");
    apart(&h, "Select Tiles").click();
    h.run_steps(2);
    click(&mut h, b, egui::Modifiers::NONE);
    let east = vec![(2, 1)];
    assert_eq!(selecting(&h), (true, east.clone(), true));
    // Refine Tile on a barn's tile: refused, the reason first on the line.
    h.state_mut().area_views.get_mut(&area).unwrap().refused = None;
    apart(&h, "Refine Tile").click();
    h.run_steps(3);
    assert_eq!(grid(&mut h), placed, "refused");
    let says = "Refine tiles: tiles of a group or feature";
    let line = h.get_by_label_contains(says).accesskit_node().value().unwrap_or_default();
    assert!(line.starts_with(says), "the reason first: {line}");
    let mut red = h.state().area_views[&area].refused.clone().expect("in red").0;
    red.sort();
    assert_eq!(red, [(1, 1), (1, 2), (2, 1), (2, 2)], "the barn in red");
    h.run_steps(10);
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("refused.png")).unwrap();
    }
    let erased = |h: &mut Harness<'_, Moonglow>| {
        let g = grid(h);
        [(1, 1), (2, 1), (1, 2), (2, 2)].iter().all(|&(x, y)| !index.is_grouped(g.tile(x, y).tile))
    };
    beside_header(&h, "Eraser").click();
    h.run_steps(3);
    assert!(erased(&mut h), "the barn gone whole");
    assert_eq!(undo_label(&h).as_deref(), Some("Delete tiles"));
    assert_eq!(selecting(&h), (true, east.clone(), true), "the selection kept");
    undo(&mut h);
    assert_eq!(grid(&mut h), placed);
    key(&mut h, egui::Modifiers::NONE, egui::Key::X);
    assert!(erased(&mut h), "X: the barn gone whole");
    undo(&mut h);

    // No selection: a key chooses its tool, Select Tiles let go; again, it
    // is put down.
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection.clear();
    h.run_steps(2);
    for (k, brush) in [
        (egui::Key::R, mg_area::terrain::Brush::Rotate),
        (egui::Key::X, mg_area::terrain::Brush::Eraser),
        (egui::Key::T, mg_area::terrain::Brush::Refine),
        (egui::Key::N, mg_area::terrain::Brush::Appearance { back: false }),
    ] {
        key(&mut h, egui::Modifiers::NONE, k);
        let chosen = h.state().palette.tile_brush.clone().map(|b| b.brush);
        assert_eq!(chosen, Some(brush), "{k:?} chose it");
        assert!(!h.state().area_views[&area].tile_mode, "Select Tiles let go");
        // (Its row in the palette shows it chosen.)
        if brush == mg_area::terrain::Brush::Eraser {
            h.run_steps(5);
            if let Some(ref shots) = shots {
                h.render().unwrap().save(shots.join("eraser-chosen.png")).unwrap();
            }
        }
    }
    key(&mut h, egui::Modifiers::NONE, egui::Key::N);
    assert!(h.state().palette.tile_brush.is_none(), "pressed again: put down");
    assert_eq!(grid(&mut h), placed, "nothing changed by choosing");
}

/// The Eraser's key before the Tiles palette was ever shown: the brush
/// chosen is the palette's own Eraser (its name, as the palette reads it
/// from the game's strings), so its row shows it chosen.
#[test]
fn the_eraser_s_key_chooses_the_palette_s_eraser() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("eraser-key") else { return };
    h.hover_at(screen(&h, area, Vec3::new(25.0, 25.0, 0.0)));
    h.run_steps(1);
    h.key_press(egui::Key::X);
    h.run_steps(3);
    let brush = h.state().palette.tile_brush.clone().expect("chosen");
    assert_eq!(brush.brush, mg_area::terrain::Brush::Eraser);
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    let name = brush.label.to_string();
    let row = beside_header(&h, &name);
    let chosen = Some(egui::accesskit::Toggled::True);
    assert_eq!(row.accesskit_node().toggled(), chosen, "its row shows it chosen");
}

/// Tile Properties' variants' pictures take their size from their
/// slider's setting, kept in the settings (a builder's tile feedback:
/// tiles much alike couldn't be told apart small).
#[test]
fn tile_variant_pictures_take_the_size_set() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-variant-size") else { return };
    // (The Right Dock wide enough for two pictures of 200 across: the
    // panel is its lower section.)
    wide_window(&mut h);
    right_dock_width(&mut h, 640.0);
    settle(&mut h);
    h.state_mut().settings.tile_variant_side = Some(200);
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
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
    popup_item(&h, "Tile Properties").click();
    h.run_steps(2);
    let (_, variants) = h.state().tile_props.clone().unwrap().variants.unwrap();
    // (The pictures made, to look at.)
    for _ in 0..400 {
        h.run_steps(1);
        if h.state().thumbnails.waiting() == 0 {
            break;
        }
    }
    // (The variants in sight in the panel's scroll: only the rows in sight
    // are drawn.)
    h.get_by_label_contains("fit here)").scroll_to_me();
    h.run_steps(3);
    // How far apart the first two are, across: their cells (the kit's small
    // variant, 6 apart).
    let rect = |h: &Harness<'_, Moonglow>, k: usize| {
        let (p, model): &(mg_tiles::Placement, String) = &variants[k];
        let turn = ["", " ↺90°", " ↺180°", " ↺270°"][usize::from(p.orientation % 4)];
        h.get_by_label(&format!("{model}{turn}")).rect()
    };
    let apart = |h: &Harness<'_, Moonglow>| {
        let (a, b) = (rect(h, 0), rect(h, 1));
        assert_eq!(a.top(), b.top(), "on one row");
        b.left() - a.left()
    };
    let fits = |h: &Harness<'_, Moonglow>, side: f32| {
        let want = side + mg_uikit::gallery::SMALL_GAP;
        (apart(h) - want).abs() < 1.0 && (rect(h, 0).width() - side).abs() < 1.0
    };
    assert!(fits(&h, 200.0), "200 points and the gap: {}", apart(&h));
    h.get_by_label("Size");
    let dir = shot_dir("ui-tile-variant-size");
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("large.png")).unwrap();
    }
    // The usual size, unless set.
    h.state_mut().settings.tile_variant_side = None;
    h.run_steps(3);
    assert!(fits(&h, 84.0), "84 points and the gap: {}", apart(&h));
    // Small, a picture under the pointer shows at its largest beside the
    // panel, not over the cell it tells of.
    let cell = rect(&h, 1);
    h.hover_at(cell.center());
    h.run_steps(60);
    let title = format!("Tile {}: ", variants[1].0.tile);
    h.get_by_label_contains(&title);
    // (The whole enlargement, its title and picture: the tooltip layer's
    // areas, not its title's label alone, which stands over the picture.)
    let tips: Vec<egui::Rect> = h.ctx.memory(|m| {
        (m.layer_ids())
            .filter(|l| l.order == egui::Order::Tooltip && m.areas().is_visible(l))
            .filter_map(|l| m.area_rect(l.id))
            .collect()
    });
    assert!(!tips.is_empty(), "no enlargement");
    for tip in tips {
        assert!(!tip.intersects(cell), "the enlargement {tip:?} over its cell {cell:?}");
    }
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("hovered.png")).unwrap();
    }
}

/// The model of tile `tile` of the test area's tileset (Rural): its
/// picture's name in the tiles palette's Gallery.
fn index_model(h: &Harness<'_, Moonglow>, tile: u32) -> String {
    let game = h.state().game.as_deref().unwrap();
    let set = mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap();
    set.tiles[tile as usize].model.clone()
}

/// Finds `name` (a heading's or a tile's model) in the tiles palette's
/// search: what it finds shows, its heading opened out. (A picture out of
/// sight has no name to find it by.)
fn open_tile_heading(h: &mut Harness<'_, Moonglow>, name: &str) {
    h.state_mut().palette.filter = name.to_lowercase();
    h.run_steps(3);
}

/// The tiles palette's Gallery: a terrain's tiles as pictures; one chosen
/// is placed as it is in every tile a drag passes, as one step.
#[test]
fn a_tile_chosen_in_the_gallery_is_painted_along_a_drag() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("tile-gallery") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let before = grid(&mut h);
    // A grass tile other than the one in (1, 1): flat grass all round, no
    // crosser (a road's would bring the road into the tiles beside it).
    let grass = index.terrain("Grass").unwrap();
    let all_grass = index.tiles_where(|c| {
        c.corners.iter().all(|k| k.terrain == grass && k.height == 0) && c.edges == [None; 4]
    });
    let tile = *all_grass.iter().find(|t| **t != before.tile(1, 1).tile).expect("grass variants");
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    // (Scrolled to: the pictures under the headings above take the
    // pane's height.)
    // (Its picture is named by its model, under its heading, opened.)
    let picture = index_model(&h, tile);
    open_tile_heading(&mut h, &picture);
    h.get_all_by_label(&picture).next().expect("its picture under Grass").scroll_to_me();
    h.run_steps(3);
    h.get_all_by_label(&picture).next().unwrap().click();
    h.run_steps(2);
    let brush = h.state().palette.tile_brush.clone().expect("chosen");
    assert_eq!(brush.brush, mg_area::terrain::Brush::Tile(tile));
    // Dragged across the second row's tiles.
    let from = screen(&h, area, Vec3::new(5.0, 15.0, 0.0));
    let to = screen(&h, area, Vec3::new(35.0, 15.0, 0.0));
    h.hover_at(from);
    h.run_steps(2);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=8 {
        h.hover_at(from + (to - from) * (k as f32 / 8.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let after = grid(&mut h);
    for x in 0..4 {
        assert_eq!(after.tile(x, 1).tile, tile, "({x}, 1)");
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(grid(&mut h).tiles, before.tiles, "one step");
}

/// The area view as it is now, and seen from the south-west, a little
/// above: saved as `path` (`-top.png` and `-angled.png`), the camera put
/// back after.
fn area_shots(h: &mut Harness<'_, Moonglow>, area: ResRef, path: Option<std::path::PathBuf>) {
    let Some(path) = path else { return };
    h.hover_at(egui::pos2(960.0, 610.0));
    h.run_steps(20);
    h.render().unwrap().save(path.with_extension("top.png")).unwrap();
    let was = h.state().area_views[&area].orbit;
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target = glam::Vec3::new(20.0, 20.0, 0.0);
        (o.distance, o.pitch, o.yaw) = (48.0, 0.55, (-120f32).to_radians());
    }
    h.run_steps(20);
    h.render().unwrap().save(path.with_extension("angled.png")).unwrap();
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = was;
    h.run_steps(3);
}

/// The area's `Tile_List`, as the workspace has it.
fn tile_list(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<mg_gff::Struct> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.list("Tile_List").unwrap().to_vec()
}

/// Asserts that `after` is `before` but for the tiles of `changed`
/// (indices), struct for struct.
fn only_changed(before: &[mg_gff::Struct], after: &[mg_gff::Struct], changed: &[usize]) {
    assert_eq!(before.len(), after.len());
    for (i, (b, a)) in before.iter().zip(after).enumerate() {
        if changed.contains(&i) {
            assert_ne!(b, a, "tile {i} changed");
        } else {
            assert_eq!(b, a, "tile {i} as it was");
        }
    }
}

/// Shift + right click on the ground steps the tile there to the next
/// that fits in object mode too, as Aurora's does (a builder's ask: it
/// took Select Tiles): that tile alone, one step of Undo, and no menu;
/// a right click without Shift opens the menu as before.
#[test]
fn shift_and_a_right_click_steps_a_tile_in_object_mode() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("shift-right-tile") else { return };
    settle(&mut h);
    assert!(!h.state().area_views[&area].tile_mode, "object mode");
    let list = tile_list(&mut h, area);
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    let right = |h: &mut Harness<'_, Moonglow>, modifiers: egui::Modifiers| {
        for pressed in [true, false] {
            h.event_modifiers(
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers,
                },
                modifiers,
            );
        }
        h.run_steps(3);
    };
    right(&mut h, egui::Modifiers::SHIFT);
    assert_eq!(undo_label(&h).as_deref(), Some("Next tile"));
    only_changed(&list, &tile_list(&mut h, area), &[5]);
    assert!(h.query_by_label_contains("Tile Properties").is_none(), "no menu");
    // Without Shift: the menu, the tile as it is.
    let stepped = tile_list(&mut h, area);
    right(&mut h, egui::Modifiers::NONE);
    assert!(h.query_by_label_contains("Tile Properties").is_some(), "the menu");
    assert_eq!(tile_list(&mut h, area), stepped);
}

/// The tiles palette's Exact tile switch (#29): shown beside List and
/// Gallery, off at first and remembered; on, a tile chosen in the Gallery
/// goes in alone where it is clicked (or dragged), as it is, turned as the
/// right click turns it, at the height of the tile it replaces, though it
/// fits none of its neighbors: no other tile changes. One step to undo.
#[test]
fn an_exact_tile_goes_in_alone() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("exact-tile") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    // The end of a wall (Wall1 across one edge, grass all round): in open
    // grass it fits nothing (painted as ever, the wall would run on into
    // the next tile).
    let (wall, grass) = (index.crosser("Wall1").unwrap(), index.terrain("Grass").unwrap());
    let tile = *index
        .tiles_where(|c| {
            c.edges.iter().filter(|e| **e == Some(wall)).count() == 1
                && c.corners.iter().all(|k| k.terrain == grass && k.height == 0)
        })
        .first()
        .expect("Rural has wall ends");
    let shots = shot_dir("ui-exact-tile");
    let away = egui::pos2(960.0, 610.0);
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    // Grayed with the List and no tile chosen (the AreaTiles board);
    // beside the Gallery's switch with it.
    assert!(h.get_by_label("Exact Tile").accesskit_node().is_disabled(), "grayed in the List");
    h.get_by_label("Gallery").click();
    h.run_steps(2);
    assert!(!h.state().settings.exact_tiles, "off at first");
    h.get_by_label("Exact Tile").click();
    h.run_steps(2);
    assert!(h.state().settings.exact_tiles, "on, and remembered");
    let picture = index_model(&h, tile);
    open_tile_heading(&mut h, &picture);
    h.get_all_by_label(&picture).next().expect("its picture").scroll_to_me();
    h.run_steps(3);
    h.get_all_by_label(&picture).next().unwrap().click();
    h.run_steps(2);
    h.hover_at(away);
    h.run_steps(30);
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("palette.png")).unwrap();
    }
    let before = grid(&mut h);
    let list = tile_list(&mut h, area);
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("before")));
    // A click in tile (1, 1): that tile there, its neighbors untouched.
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("preview.png")).unwrap();
    }
    // (The preview shows that tile alone.)
    let view = &h.state().area_views[&area];
    let shown = view.tile_preview.clone();
    assert_eq!(shown.len(), 1, "that tile alone");
    assert_eq!((shown[0].id, shown[0].column, shown[0].row), (i64::from(tile), 1, 1));
    assert_eq!(view.brush_cursor.len(), 1, "one tile's square");
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let after = grid(&mut h);
    let height = before.tile(1, 1).height;
    assert_eq!(after.tile(1, 1), mg_tiles::Placement { tile, orientation: 0, height });
    only_changed(&list, &tile_list(&mut h, area), &[5]);
    assert_eq!(
        h.state().ws.as_ref().unwrap().can_undo(),
        Some(format!("Exact Tile {picture}").as_str())
    );
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("after")));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "one step");
    // Turned with a right click, dragged along the third row: those four
    // tiles, turned, and no other.
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        });
    }
    h.run_steps(2);
    let from = screen(&h, area, Vec3::new(5.0, 25.0, 0.0));
    let to = screen(&h, area, Vec3::new(35.0, 25.0, 0.0));
    h.hover_at(from);
    h.run_steps(2);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=8 {
        h.hover_at(from + (to - from) * (k as f32 / 8.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let row = grid(&mut h);
    for x in 0..4 {
        assert_eq!((row.tile(x, 2).tile, row.tile(x, 2).orientation), (tile, 1), "({x}, 2)");
    }
    only_changed(&list, &tile_list(&mut h, area), &[8, 9, 10, 11]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "the drag: one step");
    // Off: the same tile is fitted in, as before, or refused where it can't.
    h.get_by_label("Exact Tile").click();
    h.run_steps(2);
    assert!(!h.state().settings.exact_tiles);
}

/// Tile Properties' Height (#29): a tile raised two steps with its +
/// button stands two steps up, nothing else of the area's tiles changed,
/// what stands on it raised with it; one step to undo. Several tiles of
/// different heights show as mixed; Escape with only the height changed
/// asks first.
#[test]
fn tile_properties_raise_one_tile_alone() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-height") else { return };
    let list = tile_list(&mut h, area);
    let waypoints = |h: &mut Harness<'_, Moonglow>| -> Vec<f32> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let w = git.root.list("WaypointList").unwrap();
        w.iter().map(|s| s.float("ZPosition").unwrap_or(0.0)).collect()
    };
    let shots = shot_dir("ui-tile-height");
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("before")));
    // Tile (2, 2), under the waypoint at (20, 20); the one at (30, 20) is
    // on its neighbor.
    tile_properties_of(&mut h, area, &[Vec3::new(25.0, 25.0, 0.0)]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!(props.tiles, [10]);
    let was = props.height.expect("one tile: its height");
    assert!(!props.height_locked);
    h.get_by_label("Raise Height").click();
    h.run_steps(2);
    h.get_by_label("Raise Height").click();
    h.run_steps(2);
    assert_eq!(h.state().tile_props.as_ref().unwrap().height, Some(was + 2));
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("window.png")).unwrap();
    }
    h.get_by_label("Lower Height").click();
    h.run_steps(2);
    h.get_by_label("Raise Height").click();
    h.run_steps(4);
    // (Each click a step of its own: no OK.)
    let now = tile_list(&mut h, area);
    assert_eq!(now[10].integer("Tile_Height"), Some(i64::from(was + 2)));
    only_changed(&list, &now, &[10]);
    let step = h.state().area_views[&area].model.as_ref().unwrap().height_step;
    let shown = &h.state().area_views[&area].model.as_ref().unwrap().tiles[10];
    assert_eq!(shown.position.z, (was + 2) as f32 * step, "drawn at its height");
    assert_eq!(waypoints(&mut h), [2.0 * step, 0.0], "what stands on it rises with it");
    area_click(&mut h, "Select Tiles");
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("after")));
    // Its walkmesh with it: the ground the game walks on (green).
    h.state_mut().area_views.get_mut(&area).unwrap().walkmesh = true;
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("walkmesh")));
    h.state_mut().area_views.get_mut(&area).unwrap().walkmesh = false;
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tile Properties"));
    // Two tiles of different heights: mixed; raised, both from the first
    // tile's height.
    tile_properties_of(&mut h, area, &[Vec3::new(25.0, 25.0, 0.0), Vec3::new(35.0, 25.0, 0.0)]);
    let props = h.state().tile_props.clone().expect("the panel shows them");
    assert_eq!(props.height, None, "mixed");
    h.get_by_label("Raise Height").click();
    h.run_steps(3);
    let p = h.state().tile_props.clone().unwrap();
    assert_eq!(p.height, Some(was + 3), "from the first tile's, both");
    let now = tile_list(&mut h, area);
    assert_eq!(now[11].integer("Tile_Height"), Some(i64::from(was + 3)));
    // Undone, a step for each click (four and one): as it was.
    for _ in 0..5 {
        assert_eq!(undo_label(&h).as_deref(), Some("Tile Properties"));
        h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    }
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list);
    assert_eq!(waypoints(&mut h), [0.0, 0.0]);
}

/// Tile Properties' All Tiles (Ignore Fit) (#29): off at first, the
/// variants that fit as ever; on, every tile of the tileset as pictures
/// (drawn as they come into sight), and one clicked goes in the tile
/// chosen as it is, turned as chosen, though it fits nothing there: no
/// other tile changes, one step to undo.
#[test]
fn tile_properties_put_any_tile_alone() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-all") else { return };
    let list = tile_list(&mut h, area);
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert!(!props.all_tiles, "off at first");
    assert!(h.query_by_label_contains("fit here)").is_some(), "the variants as ever");
    let fits: Vec<u32> = props.variants.clone().unwrap().1.iter().map(|(p, _)| p.tile).collect();
    h.get_by_label(mg_ui::tile_select::ALL_TILES).click();
    h.run_steps(3);
    assert!(h.state().tile_props.as_ref().unwrap().all_tiles);
    assert!(h.query_by_label_contains("fit here)").is_none());
    h.get_by_label_contains("in the tileset)").scroll_to_me();
    h.get_by_label("↺90°").click();
    h.run_steps(3);
    // (The Turn turns the tile chosen at once, a step of its own.)
    assert_eq!(list[5].integer("Tile_Orientation"), Some(0));
    assert_eq!(tile_list(&mut h, area)[5].integer("Tile_Orientation"), Some(1));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Turn tile (ignoring fit)"));
    // (Some frames, for the pictures in sight to be made.)
    let start = std::time::Instant::now();
    h.run_steps(20);
    eprintln!("20 frames of every tile's pictures: {:?}", start.elapsed());
    if let Some(shots) = shot_dir("ui-tile-all") {
        h.render().unwrap().save(shots.join("all-tiles.png")).unwrap();
    }
    // A tile in sight that doesn't fit there, clicked by its picture.
    let props = h.state().tile_props.clone().unwrap();
    let (id, model) = props
        .every
        .iter()
        .find(|(id, m)| !fits.contains(id) && h.query_by_label(&format!("{m} ↺90°")).is_some())
        .cloned()
        .expect("a tile that doesn't fit, in sight");
    let rows = props.every.len();
    let drawn = h.query_all_by_label_contains(" ↺90°").count();
    assert!(drawn < rows, "only the rows in sight are drawn: {drawn} of {rows}");
    let at = h.get_all_by_label(&format!("{model} ↺90°")).next().unwrap().rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(4);
    let now = tile_list(&mut h, area);
    assert_eq!(now[5].integer("Tile_ID"), Some(i64::from(id)));
    assert_eq!(now[5].integer("Tile_Orientation"), Some(1));
    assert_eq!(now[5].integer("Tile_Height"), list[5].integer("Tile_Height"));
    only_changed(&list, &now, &[5]);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tile (ignoring fit)"));
    let after = h.state().tile_props.clone().expect("the window stays");
    assert!(after.all_tiles && after.turn == 1, "still every tile, turned so");
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area)[5].integer("Tile_ID"), list[5].integer("Tile_ID"));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Turn tile (ignoring fit)"));
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "one step each");
}

/// Tile Properties' All tiles list and its Textures keep their height in a
/// panel too short for all of it (a builder's report: one row of two
/// pictures in sight, the list 64 points tall with Textures open), and
/// the panel's scroll brings the list to fill it under its own rows,
/// which stay in sight.
#[test]
fn tile_properties_lists_keep_their_height_in_a_short_panel() {
    use glam::Vec3;
    // (The window's size, and the pictures whole and the Textures' height
    // at least.)
    for (size, whole, textures) in
        [(egui::vec2(1280.0, 720.0), 6, 300.0), (egui::vec2(1707.0, 960.0), 6, 200.0)]
    {
        let name = format!("tile-all-tall-{}", size.x);
        let Some((mut h, area)) = area_harness_on(&name, "tcn01", Some(4)) else { return };
        h.set_size(size);
        h.run_steps(3);
        tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
        h.get_by_label(mg_ui::tile_select::ALL_TILES).click_accesskit();
        h.run_steps(5);
        h.get_by_label_contains("Textures of").click_accesskit();
        h.run_steps(30);
        let dock = right_dock_rect(&h);
        let every = h.state().tile_props.as_ref().unwrap().every.clone();
        let heading = |h: &Harness<'_, Moonglow>| h.get_by_label_contains("in the tileset)").rect();
        let to_end = |h: &mut Harness<'_, Moonglow>| {
            // (Over the labels, where no list of its own takes the wheel.)
            let at = h.get_by_label("Lights and Loops").rect().center();
            h.hover_at(at);
            h.run_steps(2);
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -5000.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(60);
            h.hover_at(egui::pos2(dock.left() - 300.0, 300.0));
            h.run_steps(20);
        };
        let of_textures = h.get_by_label_contains("Textures of").rect();
        let rows = h.get_by_label(mg_ui::tile_select::ALL_TILES).rect().top();
        let tall = rows - of_textures.bottom();
        to_end(&mut h);
        if let Some(shots) = shot_dir(&format!("ui-{name}")) {
            h.render().unwrap().save(shots.join("end.png")).unwrap();
        }
        let top = heading(&h).bottom();
        let switch = h.get_by_label(mg_ui::tile_select::ALL_TILES).rect();
        let shown = h
            .query_all_by_label_contains("tcn01_")
            .filter(|n| {
                let a = n.accesskit_node();
                every.iter().any(|(_, m)| a.label().as_deref() == Some(m.as_str()))
            })
            .map(|n| n.rect())
            .filter(|r| r.left() >= dock.left() && r.top() >= top && r.bottom() <= dock.bottom())
            .count();
        eprintln!("{size}: {shown} pictures whole, heading to {top}, Textures {tall} tall");
        assert!(shown >= whole, "{size}: {shown} pictures whole in sight");
        assert!(tall >= textures, "{size}: Textures {tall} tall");
        // (The switch and the rows under it stay in sight, at the top.)
        assert!(switch.top() >= dock.top(), "{size}: the switch at {switch:?}");
        // Textures folded, the list is as tall: it doesn't grow with the
        // panel's scroll.
        h.get_by_label_contains("Textures of").click_accesskit();
        h.run_steps(30);
        let again = heading(&h).bottom();
        assert!((again - top).abs() <= 1.0, "{size}: the list at {top}, then at {again}");
    }
}

/// All Tiles' Expand (the owner's ruling on a builder's report): the panel
/// shows the switch and what is under it alone, a tile clicked goes in and
/// it stays so, the keyboard too; Collapse shows it whole again at the
/// row. The switch off shows it whole and keeps the choice, which a
/// group's tile doesn't show and Reset Layout ends; kept in the settings.
#[test]
fn all_tiles_expand_and_collapse() {
    use glam::Vec3;
    use mg_ui::tile_select::{ALL_TILES, ALL_TILES_SEARCH, COLLAPSE_ALL_TILES, EXPAND_ALL_TILES};
    let Some((mut h, area)) = area_harness_on("tile-all-expand", "tcn01", Some(4)) else { return };
    h.set_size(egui::vec2(1280.0, 720.0));
    h.run_steps(3);
    let list = tile_list(&mut h, area);
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    let whole = |h: &Harness<'_, Moonglow>| {
        let lights = h.query_by_label("Lights and Loops").is_some();
        assert_eq!(lights, h.query_by_label("Main light 1").is_some());
        assert_eq!(lights, h.query_by_label_contains("Textures of").is_some());
        lights
    };
    assert!(whole(&h));
    assert!(h.query_by_label(EXPAND_ALL_TILES).is_none(), "in All Tiles alone");
    h.get_by_label(ALL_TILES).click();
    h.run_steps(3);
    assert!(whole(&h) && !h.state().settings.all_tiles_expanded);
    // (Textures open: the row further down than the panel shows.)
    h.get_by_label_contains("Textures of").click();
    h.run_steps(30);
    // (Whole in sight, though the loops' names over it are cut off.)
    let (r, dock) = (h.get_by_label(EXPAND_ALL_TILES).rect(), right_dock_rect(&h));
    assert!(r.right() <= dock.right() - 16.0, "{r:?} in {dock:?}");
    h.get_by_label(EXPAND_ALL_TILES).scroll_to_me();
    h.run_steps(30);
    h.get_by_label(EXPAND_ALL_TILES).click();
    h.run_steps(5);
    assert!(h.state().settings.all_tiles_expanded && !whole(&h));
    assert!(h.query_by_label(EXPAND_ALL_TILES).is_none());
    let dock = right_dock_rect(&h);
    for words in [ALL_TILES, COLLAPSE_ALL_TILES, "↺90°"] {
        let r = h.get_by_label(words).rect();
        assert!(dock.contains_rect(r) && r.top() < dock.top() + 120.0, "{words} at {r:?}");
    }
    h.get_by_label_contains("in the tileset)");
    // A tile clicked goes in, and it stays expanded.
    let props = h.state().tile_props.clone().unwrap();
    let now = list[5].integer("Tile_ID").unwrap();
    let (id, model) = props
        .every
        .iter()
        .find(|(id, m)| i64::from(*id) != now && h.query_by_label(m).is_some())
        .cloned()
        .expect("a tile in sight");
    let at = h.get_by_label(&model).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(4);
    assert_eq!(tile_list(&mut h, area)[5].integer("Tile_ID"), Some(i64::from(id)));
    only_changed(&list, &tile_list(&mut h, area), &[5]);
    assert!(!whole(&h), "still expanded");
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list);
    assert!(!whole(&h));
    // Escape is the search's: cleared, still expanded.
    type_into_hint(&mut h, ALL_TILES_SEARCH, "a04");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().tile_props.as_ref().unwrap().find.is_empty() && !whole(&h));
    // The keyboard: the button reached with Tab from the switch, pressed,
    // and the focus still on it.
    // (F6 gives the panel's first control the focus: the switch.)
    for _ in 0..12 {
        h.key_press(egui::Key::F6);
        h.run_steps(3);
        if h.get_by_label(ALL_TILES).is_focused() {
            break;
        }
    }
    assert!(h.get_by_label(ALL_TILES).is_focused(), "F6");
    h.key_press(egui::Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_label(COLLAPSE_ALL_TILES).is_focused());
    h.key_press(egui::Key::Space);
    h.run_steps(30);
    assert!(whole(&h) && !h.state().settings.all_tiles_expanded);
    assert!(h.get_by_label(EXPAND_ALL_TILES).is_focused(), "the focus kept");
    let r = h.get_by_label(ALL_TILES).rect();
    assert!(dock.contains_rect(r), "the row in sight: {r:?}");
    h.key_press(egui::Key::Space);
    h.run_steps(5);
    assert!(!whole(&h) && h.get_by_label(COLLAPSE_ALL_TILES).is_focused());
    // The switch off: whole, the choice kept for the next time.
    h.get_by_label(ALL_TILES).click();
    h.run_steps(5);
    assert!(whole(&h) && h.state().settings.all_tiles_expanded);
    assert!(h.query_by_label(COLLAPSE_ALL_TILES).is_none());
    h.get_by_label(ALL_TILES).scroll_to_me();
    h.run_steps(3);
    h.get_by_label(ALL_TILES).click();
    h.run_steps(5);
    assert!(!whole(&h));
    // A group's tiles, the switch grayed: whole.
    h.state_mut().tile_props.as_mut().unwrap().grouped = true;
    h.run_steps(3);
    assert!(whole(&h) && h.query_by_label(COLLAPSE_ALL_TILES).is_none());
    h.state_mut().tile_props.as_mut().unwrap().grouped = false;
    h.run_steps(3);
    assert!(!whole(&h));
    // Kept in the settings, written only where on; Reset Layout ends it.
    let text = h.state().settings.saved_text();
    let (read, unread) = mg_ui::settings::Settings::read_fields(&text).unwrap();
    assert!(unread.is_empty() && read.all_tiles_expanded, "{unread:?}");
    menu_command(&mut h, "View", "Reset Layout");
    h.run_steps(5);
    assert!(!h.state().settings.all_tiles_expanded);
    assert!(!h.state().settings.saved_text().contains("all_tiles_expanded"));
}

/// Pictures of All Tiles expanded: `cargo test -p mg-ui --test app
/// all_tiles_expanded_pictures -- --ignored`, with `MG_SHOT` set.
#[test]
#[ignore = "pictures, looked at by hand"]
fn all_tiles_expanded_pictures() {
    use glam::Vec3;
    let Some(shots) = shot_dir("ui-tile-all-expanded") else { return };
    for (size, light) in [(1280, false), (1280, true), (1707, false), (1707, true)] {
        let name = format!("tile-all-expanded-{size}-{light}");
        let Some((mut h, area)) = area_harness_on(&name, "tcn01", Some(4)) else { return };
        h.state_mut().settings.light_theme = light;
        h.set_size(egui::vec2(size as f32, (size * 9 / 16) as f32));
        h.run_steps(3);
        tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
        h.get_by_label(mg_ui::tile_select::ALL_TILES).click_accesskit();
        h.run_steps(5);
        h.get_by_label_contains("Textures of").scroll_to_me();
        h.hover_at(egui::pos2(400.0, 300.0));
        h.run_steps(40);
        let theme = if light { "light" } else { "dark" };
        h.render().unwrap().save(shots.join(format!("{size}-{theme}-expand.png"))).unwrap();
        h.state_mut().settings.all_tiles_expanded = true;
        h.run_steps(40);
        h.render().unwrap().save(shots.join(format!("{size}-{theme}-collapse.png"))).unwrap();
    }
}

/// All tiles' search (issue #29: 283 to 408 pictures in the game's sets,
/// in the tileset's order): what is typed narrows the pictures to the
/// tiles whose model's name or number has it, the count says how many;
/// one found is put in by its picture; Escape in the field clears it, the
/// window staying open.
#[test]
fn tile_properties_all_tiles_search_by_model_or_number() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-all-search") else { return };
    let list = tile_list(&mut h, area);
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    props_aside(&mut h);
    h.get_by_label(mg_ui::tile_select::ALL_TILES).click();
    h.run_steps(3);
    let every = h.state().tile_props.as_ref().unwrap().every.clone();
    let all = every.len();
    h.get_by_label(&format!("All tiles ({all} in the tileset)"));
    let shots = shot_dir("ui-tile-all-search");
    // A model's name, in part: those tiles alone.
    type_into_hint(&mut h, mg_ui::tile_select::ALL_TILES_SEARCH, "a04");
    h.run_steps(20);
    let found: Vec<&(u32, String)> = every.iter().filter(|(_, m)| m.contains("a04")).collect();
    assert!(!found.is_empty() && found.len() < all, "{} of {all}", found.len());
    h.get_by_label(&format!("All tiles ({} of {all})", found.len()));
    let shown: Vec<String> = h
        .query_all_by_label_contains("ttr01_")
        .filter_map(|n| n.accesskit_node().label().or_else(|| n.accesskit_node().value()))
        // (Not the window's own lines: the tile's, its model's textures.)
        .filter(|l| !l.starts_with("Tile ") && !l.starts_with("Textures of "))
        .collect();
    assert!(!shown.is_empty());
    assert!(shown.iter().all(|l| l.contains("a04")), "only the tiles found: {shown:?}");
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("found.png")).unwrap();
    }
    // One found, put in by its picture.
    let (id, model) = found[0].clone();
    let at = h.get_all_by_label(&model).next().expect("its picture").rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(4);
    assert_eq!(tile_list(&mut h, area)[5].integer("Tile_ID"), Some(i64::from(id)));
    assert_eq!(h.state().tile_props.as_ref().unwrap().find, "a04", "the search kept");
    // A number: that tile (and those whose number has it in it).
    h.state_mut().tile_props.as_mut().unwrap().find.clear();
    h.run_steps(2);
    type_into_hint(&mut h, mg_ui::tile_select::ALL_TILES_SEARCH, "117");
    h.run_steps(5);
    let by_number =
        every.iter().filter(|(i, m)| i.to_string().contains("117") || m.contains("117"));
    h.get_by_label(&format!("All tiles ({} of {all})", by_number.count()));
    // Escape in the field: cleared, every tile shown, the window open.
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().tile_props.as_ref().is_some_and(|p| p.find.is_empty()), "cleared, open");
    h.get_by_label(&format!("All tiles ({all} in the tileset)"));
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list);
}

/// All tiles on a large hak tileset (issue #29's frame time, looked at in
/// the game's sets only): The Domains of Dread's `tkc02` (`tdod_t_krz.hak`
/// in `MOONGLOW_HAKS`; skipped without), its every tile in the window.
/// Only the rows in sight are drawn, the frames while their pictures are
/// made are timed, and the search narrows them.
#[test]
fn tile_properties_all_tiles_on_a_large_hak_tileset() {
    use glam::Vec3;
    let Some(haks) =
        mg_testkit::builder_hak_dirs().into_iter().find(|d| d.join("tdod_t_krz.hak").is_file())
    else {
        eprintln!("skipped: no tdod_t_krz.hak in MOONGLOW_HAKS");
        return;
    };
    let user = mg_testkit::scratch_dir("ui-tile-all-hak-user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let file = "tdod_t_krz.hak";
    mg_testkit::link_or_copy(&haks.join(file), &user.join("hak").join(file)).unwrap();
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("Tileset", mg_gff::Value::ResRef(b"tkc02".to_vec()));
        for t in are.root.list_mut("Tile_List").unwrap() {
            t.set("Tile_ID", mg_gff::Value::Int(0));
            t.set("Tile_Orientation", mg_gff::Value::Int(0));
            t.set("Tile_Height", mg_gff::Value::Int(0));
        }
        m.set_gff(key, &are).unwrap();
        let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
        let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
        let list = mg_module::attach::hak_list(&ifo.root, &["tdod_t_krz".to_string()]);
        ifo.root.set("Mod_HakList", list);
        m.set_gff(ifo_key, &ifo).unwrap();
    };
    let Some((mut h, area)) =
        area_harness_with("tile-all-hak", "ttr01", None, 4, Some(user), &prepare)
    else {
        return;
    };
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    props_aside(&mut h);
    h.get_by_label(mg_ui::tile_select::ALL_TILES).click();
    h.run_steps(2);
    let all = h.state().tile_props.as_ref().unwrap().every.len();
    assert!(all > 1000, "a large tileset: {all} tiles");
    let mut frames = Vec::new();
    for _ in 0..40 {
        let t = std::time::Instant::now();
        h.run_steps(1);
        frames.push(t.elapsed());
    }
    let drawn = h.query_all_by_label_contains("tkc02_").count();
    assert!(drawn > 0 && drawn < all / 10, "only the rows in sight: {drawn} of {all}");
    let mut sorted = frames.clone();
    sorted.sort();
    eprintln!(
        "tkc02, {all} tiles: 40 frames as the pictures in sight are made, {:?} in all, median \
         {:?}, worst {:?}; {drawn} pictures drawn",
        frames.iter().sum::<std::time::Duration>(),
        sorted[20],
        sorted[39],
    );
    let each: Vec<String> =
        frames.iter().map(|d| format!("{:.1}", d.as_secs_f64() * 1e3)).collect();
    eprintln!("  each frame (ms): {}", each.join(" "));
    let shots = shot_dir("ui-tile-all-hak");
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("all.png")).unwrap();
    }
    type_into_hint(&mut h, mg_ui::tile_select::ALL_TILES_SEARCH, "tkc02_a01");
    h.run_steps(10);
    let every = h.state().tile_props.as_ref().unwrap().every.clone();
    let found = every.iter().filter(|(_, m)| m.to_lowercase().contains("tkc02_a01")).count();
    assert!(found > 0 && found < all, "{found} of {all}");
    h.get_by_label(&format!("All tiles ({found} of {all})"));
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("found.png")).unwrap();
    }
}

/// The area's GIT root, as the workspace has it.
fn git_root(h: &mut Harness<'_, Moonglow>, area: ResRef) -> mg_gff::Struct {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.doc(&ResKey::new(area, ResType::GIT)).unwrap().root.clone()
}

/// Tile Properties beside the area, so that the pictures show the area:
/// the Right Dock's panel (M4's U5) is beside it already.
fn props_aside(h: &mut Harness<'_, Moonglow>) {
    assert!(h.state().tile_props.is_some(), "the Right Dock's Tile Properties shows tiles");
    h.run_steps(3);
}

/// [`area_shots`] with Tile Properties open beside the area: the view
/// looking at `at` from the south-west, the area moved left of the
/// window (`PATH.top.png` straight down as it opened, `PATH.angled.png`).
fn shots_beside(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    at: glam::Vec3,
    path: Option<std::path::PathBuf>,
) {
    let Some(path) = path else { return };
    h.hover_at(egui::pos2(960.0, 610.0));
    h.run_steps(20);
    h.render().unwrap().save(path.with_extension("top.png")).unwrap();
    let was = h.state().area_views[&area].orbit;
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        // (East of the tile: it shows left of the window.)
        o.target = at + glam::Vec3::new(9.0, -4.0, 0.0);
        (o.distance, o.pitch, o.yaw) = (34.0, 0.55, (-120f32).to_radians());
    }
    h.run_steps(20);
    h.render().unwrap().save(path.with_extension("angled.png")).unwrap();
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = was;
    h.run_steps(3);
}

/// The workspace's last command's name.
fn undo_label(h: &Harness<'_, Moonglow>) -> Option<String> {
    h.state().ws.as_ref().unwrap().can_undo().map(str::to_string)
}

/// Tile Properties' changes show in the area as they are made (the
/// owner's report: Height and the lights waited for OK): a tile raised
/// with + stands raised in the area's Tile_List and its model at once,
/// what stands on it with it; each change after (a raise, a height
/// typed, a light, Defaults) is a step of its own, and Undo takes them
/// back to the area as it was, byte for byte (M4's U5: no OK).
#[test]
fn tile_properties_changes_show_at_once() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-live") else { return };
    let (list, git, before) = (tile_list(&mut h, area), git_root(&mut h, area), undo_label(&h));
    let shots = shot_dir("ui-tile-live");
    // Tile (2, 2), index 10, under the waypoint at (20, 20).
    tile_properties_of(&mut h, area, &[Vec3::new(25.0, 25.0, 0.0)]);
    let props = h.state().tile_props.clone().expect("the window is open");
    let was = props.height.expect("one tile: its height");
    props_aside(&mut h);
    shots_beside(
        &mut h,
        area,
        glam::Vec3::new(25.0, 25.0, 0.0),
        shots.as_deref().map(|d| d.join("height-before")),
    );
    h.get_by_label("Raise Height").click();
    h.run_steps(2);
    // At once: in the area's file and in its view.
    assert!(h.state().tile_props.is_some(), "the panel shows the tile still");
    let now = tile_list(&mut h, area);
    assert_eq!(now[10].integer("Tile_Height"), Some(i64::from(was + 1)));
    only_changed(&list, &now, &[10]);
    let model = h.state().area_views[&area].model.clone().unwrap();
    let step = model.height_step;
    assert_eq!(model.tiles[10].position.z, (was + 1) as f32 * step, "drawn raised");
    let point = |h: &mut Harness<'_, Moonglow>| {
        let git = git_root(h, area);
        let w = git.list("WaypointList").unwrap();
        w.iter().map(|s| s.float("ZPosition").unwrap_or(0.0)).collect::<Vec<_>>()
    };
    assert_eq!(point(&mut h), [step, 0.0], "what stands on it with it");
    assert_eq!(undo_label(&h).as_deref(), Some("Tile Properties"));
    shots_beside(
        &mut h,
        area,
        glam::Vec3::new(25.0, 25.0, 0.0),
        shots.as_deref().map(|d| d.join("height-raised")),
    );
    // More: raised again, then a height typed frame by frame, and a light
    // chosen.
    h.get_by_label("Raise Height").click();
    h.run_steps(2);
    for k in 3..=6 {
        h.state_mut().tile_props.as_mut().unwrap().height = Some(was + k);
        // (Written, then read again: the next frame's change on what is
        // read.)
        h.run_steps(2);
        assert_eq!(tile_list(&mut h, area)[10].integer("Tile_Height"), Some(i64::from(was + k)));
    }
    h.state_mut().tile_props.as_mut().unwrap().height = Some(was + 3);
    let light = props.has_main[0].then(|| (props.main[0] + 5) % 32);
    if let Some(l) = light {
        let p = h.state_mut().tile_props.as_mut().unwrap();
        p.main[0] = l;
        p.touched[0] = true;
    }
    h.run_steps(2);
    let now = tile_list(&mut h, area);
    assert_eq!(now[10].integer("Tile_Height"), Some(i64::from(was + 3)));
    if let Some(l) = light {
        assert_eq!(now[10].integer("Tile_MainLight1"), Some(i64::from(l)), "the light at once");
    }
    assert_eq!(point(&mut h), [3.0 * step, 0.0]);
    let model = h.state().area_views[&area].model.clone().unwrap();
    assert_eq!(model.tiles[10].position.z, (was + 3) as f32 * step);
    // Defaults: at once too, every control the tile has.
    h.get_by_label("Defaults").click();
    h.run_steps(2);
    let p = h.state().tile_props.clone().expect("the panel shows the tile still");
    let now = tile_list(&mut h, area);
    for (k, label) in mg_ui::tile_select::FIELDS.iter().enumerate().take(7) {
        let (has, value) = match k {
            0 | 1 => (p.has_main[k], p.main[k]),
            2 | 3 => (p.has_source[k - 2], p.source[k - 2]),
            _ => (p.has_loops[k - 4], 1),
        };
        if has {
            assert_eq!(now[10].integer(label), Some(i64::from(value)), "Defaults' {label}");
        }
    }
    assert_eq!(now[10].integer("Tile_Height"), Some(i64::from(was + 3)), "the height stays");
    // Each a step of its own: undone, the area as it was.
    let mut steps = 0;
    while undo_label(&h).as_deref() == Some("Tile Properties") {
        h.state_mut().ws.as_mut().unwrap().undo().unwrap();
        steps += 1;
    }
    h.run_steps(3);
    assert_eq!(steps, 8, "two raises, four heights, the light with one, Defaults");
    assert_eq!(tile_list(&mut h, area), list, "byte for byte");
    assert_eq!(git_root(&mut h, area), git);
    assert_eq!(undo_label(&h), before);
}

/// Undo in the module (Ctrl+Z) while Tile Properties shows tiles (the
/// owner's report): a change's step goes and the panel reads the tiles
/// again, showing them as they are; a change in it after writes that
/// change alone (it wrote its old values again with it). Redo (Ctrl+Y)
/// brings the step back, which Ctrl+Z takes back again.
#[test]
fn tile_properties_read_the_tiles_again_after_an_undo() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-live-undo") else { return };
    let (list, git, before) = (tile_list(&mut h, area), git_root(&mut h, area), undo_label(&h));
    let key = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press_modifiers(egui::Modifiers::COMMAND, k);
        h.run_steps(3);
    };
    let at = Vec3::new(25.0, 25.0, 0.0);
    tile_properties_of(&mut h, area, &[at]);
    let props = h.state().tile_props.clone().expect("open");
    let (was, light) = (props.height.unwrap(), props.main[0]);
    assert!(props.has_main[0], "ttr01's tiles have main light 1");
    h.get_by_label("Raise Height").click();
    h.run_steps(2);
    {
        let p = h.state_mut().tile_props.as_mut().unwrap();
        p.main[0] = (light + 3) % 32;
        p.touched[0] = true;
    }
    h.run_steps(2);
    assert_eq!(tile_list(&mut h, area)[10].integer("Tile_Height"), Some(i64::from(was + 1)));
    assert_eq!(undo_label(&h).as_deref(), Some("Tile Properties"));
    props_aside(&mut h);
    let shots = shot_dir("ui-tile-live-undo");
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("changed.png")).unwrap();
    }

    // Ctrl+Z: the light taken back, the height still raised (each change
    // a step of its own); again: the tiles as they were, and the panel
    // shows them so.
    key(&mut h, egui::Key::Z);
    let p = h.state().tile_props.clone().expect("the panel shows the tile");
    assert_eq!((p.height, p.main[0]), (Some(was + 1), light), "the light alone undone");
    key(&mut h, egui::Key::Z);
    assert_eq!(tile_list(&mut h, area), list, "undone");
    let p = h.state().tile_props.clone().expect("the panel shows the tile");
    assert_eq!((p.height, p.main[0]), (Some(was), light), "the panel read them again");
    assert!(!p.draft().set.iter().any(|s| *s) && p.draft().height.is_none(), "nothing set");
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "and wrote nothing again");
    if let Some(ref shots) = shots {
        h.render().unwrap().save(shots.join("undone.png")).unwrap();
    }

    // A light chosen now: that light alone, the height left as it is.
    let other = (light + 9) % 32;
    {
        let p = h.state_mut().tile_props.as_mut().unwrap();
        p.main[0] = other;
        p.touched[0] = true;
    }
    h.run_steps(2);
    let now = tile_list(&mut h, area);
    assert_eq!(now[10].integer("Tile_MainLight1"), Some(i64::from(other)));
    assert_eq!(now[10].integer("Tile_Height"), list[10].integer("Tile_Height"), "not raised");
    only_changed(&list, &now, &[10]);
    assert_eq!(git_root(&mut h, area), git, "nothing moved");
    assert_eq!(undo_label(&h).as_deref(), Some("Tile Properties"));
    // Ctrl+Z: one step taken back.
    key(&mut h, egui::Key::Z);
    assert_eq!(tile_list(&mut h, area), list);
    assert_eq!(undo_label(&h), before);

    // Raised, Ctrl+Z, Ctrl+Y: the panel shows the height again, its step
    // as it was, which Ctrl+Z takes back.
    tile_properties_of(&mut h, area, &[at]);
    h.get_by_label("Raise Height").click();
    h.run_steps(2);
    key(&mut h, egui::Key::Z);
    assert_eq!(h.state().tile_props.as_ref().unwrap().height, Some(was));
    key(&mut h, egui::Key::Y);
    assert_eq!(tile_list(&mut h, area)[10].integer("Tile_Height"), Some(i64::from(was + 1)));
    assert_eq!(h.state().tile_props.as_ref().unwrap().height, Some(was + 1), "read again");
    key(&mut h, egui::Key::Z);
    assert_eq!(tile_list(&mut h, area), list, "Ctrl+Z took the redone step back");
    assert_eq!(git_root(&mut h, area), git);
    assert_eq!(undo_label(&h), before);
}

/// All tiles' Turn turns the tiles chosen at once, each its own tile (its
/// lights kept), as it is: no neighbor changes; one step to undo a turn.
/// The pictures show the turn chosen, for the next one clicked.
#[test]
fn tile_properties_turn_turns_the_tiles_at_once() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-live-turn") else { return };
    // (A tile that looks turned: Rural's first, a cliff's corner.)
    set_tile_id(&mut h, area, 5, 0);
    let list = tile_list(&mut h, area);
    let before = undo_label(&h);
    let shots = shot_dir("ui-tile-live-turn");
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    h.get_by_label(mg_ui::tile_select::ALL_TILES).click();
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "the switch alone changes nothing");
    let o = list[5].integer("Tile_Orientation").unwrap();
    let to = (o + 2) % 4;
    let name = ["0°", "↺90°", "↺180°", "↺270°"][to as usize];
    props_aside(&mut h);
    shots_beside(
        &mut h,
        area,
        glam::Vec3::new(15.0, 15.0, 0.0),
        shots.as_deref().map(|d| d.join("turn-before")),
    );
    h.get_by_label_contains("in the tileset)").scroll_to_me();
    h.get_by_label(name).click();
    h.run_steps(3);
    let now = tile_list(&mut h, area);
    assert_eq!(now[5].integer("Tile_Orientation"), Some(to), "turned at once");
    assert_eq!(now[5].integer("Tile_ID"), list[5].integer("Tile_ID"), "its own tile");
    for label in mg_ui::tile_select::FIELDS {
        assert_eq!(now[5].get(label), list[5].get(label), "{label} kept");
    }
    only_changed(&list, &now, &[5]);
    let shown = &h.state().area_views[&area].model.as_ref().unwrap().tiles[5];
    assert_eq!(i64::from(shown.orientation), to, "the area shows it turned");
    assert_eq!(undo_label(&h).as_deref(), Some("Turn tile (ignoring fit)"));
    let p = h.state().tile_props.clone().expect("the window stays");
    assert!(p.all_tiles && i64::from(p.turn) == to, "the pictures turned so");
    assert!(h.query_all_by_label_contains(&format!(" {name}")).next().is_some(), "shown so");
    shots_beside(
        &mut h,
        area,
        glam::Vec3::new(15.0, 15.0, 0.0),
        shots.as_deref().map(|d| d.join("turn-after")),
    );
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "one step");
    assert_eq!(undo_label(&h), before);
}

/// An edit of the area (a waypoint's tag), which its view reads.
fn set_waypoint_tag(h: &mut Harness<'_, Moonglow>, area: ResRef) {
    let edit = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item("WaypointList", 0),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(b"MG_READ".to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![edit])));
    h.run_steps(3);
}

/// The tile selection's outline on a tile that isn't flat (the owner's
/// report on Tile Properties): on Rural's cliff corner, turned away from
/// the view, it showed as a thin strip, its corners joined straight across
/// the cliff. It follows the tile's ground along each edge, seen from
/// every side.
#[test]
fn the_tile_selection_s_outline_follows_a_cliff_tile() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-outline-cliff") else { return };
    // (Rural's first tile, a cliff's corner, turned as the report had it.)
    set_tile_id(&mut h, area, 5, 0);
    let o = tile_list(&mut h, area)[5].integer("Tile_Orientation").unwrap();
    let turn = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::ARE),
        path: mg_edit::GffPath::root().item("Tile_List", 5),
        label: "Tile_Orientation".into(),
        value: Some(mg_gff::Value::Int(((o + 2) % 4) as i32)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Turn", vec![turn])));
    h.run_steps(3);
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    click_pos(&h, at);
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].tile_selection, [(1, 1)]);
    // (The review's A24: the outline is laid along the ground once, and
    // put on screen each frame; laid again when the ground changes.)
    let laid = h.state().area_views[&area].outlines_laid();
    assert!(laid > 0);
    h.run_steps(8);
    assert_eq!(h.state().area_views[&area].outlines_laid(), laid, "not every frame");
    set_waypoint_tag(&mut h, area);
    assert!(h.state().area_views[&area].outlines_laid() > laid, "laid again for the area read");
    // (Their lines, drawn in the picture, kept while the area and the
    // tiles selected rest, the camera turned too (the GPU puts them on
    // screen); made again when one changes.)
    let made = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].tile_lines_made.get();
    h.run_steps(2);
    let was = made(&h);
    h.run_steps(6);
    assert_eq!(made(&h), was, "kept at rest");
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().yaw += 0.1;
    h.run_steps(2);
    assert_eq!(made(&h), was, "kept with the camera turned");
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection.push((2, 1));
    h.run_steps(2);
    assert!(made(&h) > was, "made again for a tile more");
    h.state_mut().area_views.get_mut(&area).unwrap().tile_selection.pop();
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().yaw -= 0.1;
    h.run_steps(3);
    // Along the ground in half-metre steps, from the plateau down into the
    // corner and back; a flat tile, its four corners.
    let view = &h.state().area_views[&area];
    let z = view.model.as_ref().unwrap().tiles[5].position.z;
    let cliff = view.tile_outline(1.0, 1.0, z);
    assert_eq!(cliff.len(), 80, "{cliff:?}");
    for (a, b) in cliff.iter().zip(cliff.iter().cycle().skip(1)) {
        assert!((a.truncate() - b.truncate()).length() < 0.51, "{a} to {b}");
    }
    let (low, high) = cliff.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.z), h.max(p.z)));
    assert!(high - low > 3.0, "down the cliff: {low} to {high}");
    assert_eq!(view.tile_outline(0.0, 0.0, 0.0).len(), 4, "a flat tile");
    if let Some(shots) = shot_dir("ui-tile-outline-cliff") {
        let was = h.state().area_views[&area].orbit;
        for yaw in [-120, -30, 60, 150] {
            if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut())
            {
                o.target = Vec3::new(15.0, 15.0, 0.0);
                (o.distance, o.pitch, o.yaw) = (30.0, 0.55, (yaw as f32).to_radians());
            }
            h.hover_at(egui::pos2(960.0, 610.0));
            h.run_steps(20);
            h.render().unwrap().save(shots.join(format!("yaw{yaw}.png"))).unwrap();
        }
        h.state_mut().area_views.get_mut(&area).unwrap().orbit = was;
    }
}

/// Refine Tile dragged: the first tile steps to the next that fits, and
/// every tile of its kind passed becomes that tile too; with a tile chosen
/// in the Gallery first, those it fits become it.
#[test]
fn refine_tile_dragged_makes_tiles_of_a_kind_alike() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("refine-drag") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let drag = |h: &mut Harness<'_, Moonglow>, y: f32| {
        let from = screen(h, area, Vec3::new(5.0, y, 0.0));
        let to = screen(h, area, Vec3::new(35.0, y, 0.0));
        h.hover_at(from);
        h.run_steps(2);
        press(h, from, true, egui::Modifiers::NONE);
        for k in 1..=8 {
            h.hover_at(from + (to - from) * (k as f32 / 8.0));
            h.run_steps(1);
        }
        press(h, to, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    apart(&h, "Refine Tile").click();
    h.run_steps(2);
    let before = grid(&mut h);
    let next = mg_tiles::paint::next_fit(&index, &before.lattice.cell(0, 2), before.tile(0, 2))
        .expect("Rural's grass has other tiles");
    drag(&mut h, 25.0);
    let after = grid(&mut h);
    assert_eq!(after.tile(0, 2), next, "the first: its next");
    for x in 1..4 {
        assert_eq!(after.tile(x, 2).tile, next.tile, "({x}, 2): the first's tile");
    }
    assert_eq!(after.lattice, before.lattice, "no terrain painted");
    assert_eq!(after.tile(0, 1), before.tile(0, 1), "a row not passed is as it was");
    // A tile chosen in the Gallery, then Refine Tile: the tiles passed
    // become it.
    let grass = index.terrain("Grass").unwrap();
    let all_grass = index.tiles_where(|c| {
        c.corners.iter().all(|k| k.terrain == grass && k.height == 0) && c.edges == [None; 4]
    });
    let tile =
        *all_grass.iter().find(|t| **t != next.tile && **t != before.tile(0, 0).tile).unwrap();
    let picture = index_model(&h, tile);
    open_tile_heading(&mut h, &picture);
    h.get_all_by_label(&picture).next().unwrap().scroll_to_me();
    h.run_steps(3);
    h.get_all_by_label(&picture).next().unwrap().click();
    h.run_steps(2);
    // (The search cleared: it found the tile alone.)
    h.state_mut().palette.filter.clear();
    h.run_steps(3);
    h.get_by_label_contains("Refine Tile ->").scroll_to_me();
    h.run_steps(3);
    h.get_by_label_contains("Refine Tile ->").click();
    h.run_steps(2);
    assert_eq!(h.state().palette.tile_brush.as_ref().unwrap().target, Some(tile));
    drag(&mut h, 5.0);
    let row = grid(&mut h);
    for x in 0..4 {
        assert_eq!(row.tile(x, 0).tile, tile, "({x}, 0): the tile chosen");
    }
}

/// The tiles palette as the blueprint palettes: its search finds
/// brushes and tiles, its headings open and close; a tile's picture double
/// clicked opens its view, and one dragged into the area is placed where it
/// is dropped.
#[test]
fn the_tile_gallery_searches_opens_a_tile_and_drops_one_in_the_area() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("tile-gallery-more") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    // Headings closed at first: no picture shows.
    let grass = index.terrain("Grass").unwrap();
    let flat = index.tiles_where(|c| {
        c.corners.iter().all(|k| k.terrain == grass && k.height == 0) && c.edges == [None; 4]
    });
    let before = grid(&mut h);
    let tile = *flat.iter().find(|t| **t != before.tile(2, 2).tile).unwrap();
    let model = index_model(&h, tile);
    assert!(h.query_by_label(&model).is_none(), "under a closed heading");
    // The search: by a tile's model, its heading opened with it.
    open_tile_heading(&mut h, &model);
    h.get_by_label(&model);
    assert!(h.query_by_label("Water").is_none(), "a heading without it is not shown");
    // A double click: its view.
    let at = h.get_by_label(&model).rect().center();
    h.run_steps(30);
    let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
    for pressed in [true, false, true, false] {
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(3);
    let tileset = ResRef::from_str("ttr01").unwrap();
    let tab = h.state().dock.find_tab(&Tab::Tile { tileset, tile }).expect("its view");
    h.get_by_label("Corners");
    // The tileset is the one the area's view read, not read again: the
    // same each time it is asked for (one read from the game is new).
    let (once, again) = (h.state().tileset(tileset).unwrap(), h.state().tileset(tileset).unwrap());
    assert!(std::sync::Arc::ptr_eq(&once, &again), "the open area's tileset");
    let unopened = ResRef::from_str("tin01").unwrap();
    let (a, b) = (h.state().tileset(unopened).unwrap(), h.state().tileset(unopened).unwrap());
    assert!(!std::sync::Arc::ptr_eq(&a, &b), "a tileset no area has open is read");
    assert!(h.state().tileset(ResRef::from_str("nosuchset").unwrap()).is_none());
    h.state_mut().dock.remove_tab(tab);
    h.run_steps(3);
    // Dragged into the area: placed in the tile it is dropped on.
    let from = h.get_by_label(&model).rect().center();
    let to = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=10 {
        h.hover_at(from + (to - from) * (k as f32 / 10.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(grid(&mut h).tile(2, 2).tile, tile, "placed where it was dropped");
}

/// In the tiles palette's Gallery, a tileset's features and groups are
/// pictures of their tiles together: a click chooses one, and one dragged
/// into the area is placed where it is dropped.
#[test]
fn the_tile_gallery_s_groups_are_pictures_to_choose_and_drop() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("tile-gallery-groups") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    h.state_mut().settings.palette_gallery = true;
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    open_tile_heading(&mut h, "well");
    // Rural's Well: a group of one tile (117), its picture named.
    let well = h.get_all_by_label_contains("Well").next().expect("its picture").rect().center();
    h.get_all_by_label_contains("Well").next().unwrap().click();
    h.run_steps(2);
    let brush = h.state().palette.tile_brush.clone().expect("chosen");
    assert!(matches!(brush.brush, mg_area::terrain::Brush::Group(_)), "{brush:?}");
    h.state_mut().palette.tile_brush = None;
    h.run_steps(2);
    // Dragged into the area: placed where it is dropped.
    let to = screen(&h, area, Vec3::new(25.0, 15.0, 0.0));
    h.hover_at(well);
    press(&h, well, true, egui::Modifiers::NONE);
    for k in 1..=10 {
        h.hover_at(well + (to - well) * (k as f32 / 10.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(grid(&mut h).tile(2, 1).tile, 117, "the Well where it was dropped");
}

/// The tiles palette's search finds a group by the model of one of its
/// tiles that no terrain or crosser makes (#35: Medieval City's Inn_2x3,
/// "Inn 1 (2x3)", whose `tcm02_s01_05` is in no other brush): in the list,
/// and in the Gallery as the group's picture, not as a heading with its
/// tiles.
#[test]
fn the_tile_search_finds_a_group_by_its_tiles_models() {
    const INN: &str = "Inn 1 (2x3)";
    let Some((mut h, _)) = area_harness_on("tile-group-search", "tcm02", None) else { return };
    // (The count is the row's text: a label's value.)
    let one_item = |h: &Harness<'_, Moonglow>, when: &str| {
        assert!(h.query_all_by_value("1 item").next().is_some(), "{when}: the count, 1 item");
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    let model = "tcm02_s01_05";
    h.state_mut().palette.filter = model.into();
    h.run_steps(3);
    // The list: the group's row, alone.
    h.get_by_label(INN);
    one_item(&h, "the list");
    // The Gallery: the group's picture, alone; no picture of the tile
    // under a heading.
    h.state_mut().settings.palette_gallery = true;
    h.run_steps(5);
    assert_eq!(h.get_all_by_label_contains(INN).count(), 1, "the group's picture");
    one_item(&h, "the Gallery");
    assert_eq!(h.query_all_by_label_contains(model).count(), 0, "no heading's tile picture");
    // Its name finds it as before.
    h.state_mut().palette.filter = INN.to_lowercase();
    h.run_steps(3);
    assert_eq!(h.get_all_by_label_contains(INN).count(), 1);
    one_item(&h, "by its name");
}

#[test]
fn a_terrain_drag_with_shift_fills_its_rectangle() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("terrain-fill") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let water = index.terrain("Water").unwrap();
    let lattice = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap().lattice
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    let before = lattice(&mut h);
    // Corner (1, 1) diagonally to (3, 2), Shift held.
    let from = screen(&h, area, Vec3::new(10.0, 10.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    for t in [0.2, 0.4, 0.6, 0.8, 1.0] {
        let p = Vec3::new(10.0, 10.0, 0.0).lerp(Vec3::new(30.0, 20.0, 0.0), t);
        h.hover_at(screen(&h, area, p));
        h.run_steps(1);
    }
    let to = screen(&h, area, Vec3::new(30.0, 20.0, 0.0));
    press(&h, to, false, egui::Modifiers::SHIFT);
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(3);
    let after = lattice(&mut h);
    for y in 1..=2 {
        for x in 1..=3 {
            assert_eq!(after.corner(x, y).terrain, water, "corner ({x}, {y})");
        }
    }
    for (x, y) in [(0, 1), (4, 2), (2, 0), (2, 3)] {
        assert_eq!(after.corner(x, y).terrain, before.corner(x, y).terrain, "({x}, {y})");
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(lattice(&mut h), before);
}

#[test]
fn a_crosser_drag_with_shift_follows_its_rectangle_s_outline() {
    use glam::Vec3;
    use mg_tiles::{EAST, NORTH, SOUTH, TileIndex, WEST};
    let Some((mut h, area)) = area_harness("crosser-outline") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let road = index.crosser("Road").unwrap();
    let lattice = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap().lattice
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    let before = lattice(&mut h);
    // Tile (0, 0) diagonally to tile (2, 2), Shift held.
    let from = screen(&h, area, Vec3::new(5.0, 5.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    for t in [0.25, 0.5, 0.75, 1.0] {
        let p = Vec3::new(5.0, 5.0, 0.0).lerp(Vec3::new(25.0, 25.0, 0.0), t);
        h.hover_at(screen(&h, area, p));
        h.run_steps(1);
    }
    let to = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    press(&h, to, false, egui::Modifiers::SHIFT);
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(3);
    let l = lattice(&mut h);
    let edges = |x, y| l.cell(x, y).edges;
    let on = |list: &[usize]| {
        let mut e = [None; 4];
        for &i in list {
            e[i] = Some(road);
        }
        e
    };
    assert_eq!(edges(0, 0), on(&[EAST, NORTH]), "{:?}", h.state().log.entries);
    assert_eq!(edges(1, 0), on(&[EAST, WEST]));
    assert_eq!(edges(2, 0), on(&[WEST, NORTH]));
    assert_eq!(edges(2, 1), on(&[SOUTH, NORTH]));
    assert_eq!(edges(2, 2), on(&[SOUTH, WEST]));
    assert_eq!(edges(1, 2), on(&[EAST, WEST]));
    assert_eq!(edges(0, 2), on(&[EAST, SOUTH]));
    assert_eq!(edges(0, 1), on(&[NORTH, SOUTH]));
    assert_eq!(edges(1, 1), [None; 4], "nothing inside");
    assert_eq!(edges(3, 3), before.cell(3, 3).edges);
}

#[test]
fn painting_with_shift_held_the_camera_still_zooms_and_turns() {
    let Some((mut h, area)) = area_harness("shift-camera") else { return };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    let orbit = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap();
    let at = screen(&h, area, glam::Vec3::new(20.0, 10.0, 0.0));
    h.hover_at(at);
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    h.run_steps(1);
    // The wheel (which egui turns sideways with Shift) zooms.
    let before = orbit(&h);
    for _ in 0..5 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 60.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::SHIFT,
        });
        h.run_steps(1);
    }
    h.run_steps(10);
    let zoomed = orbit(&h);
    assert!(zoomed.distance < before.distance - 0.5, "{} → {}", before.distance, zoomed.distance);
    // A right drag turns it.
    let button = egui::PointerButton::Secondary;
    let modifiers = egui::Modifiers::SHIFT;
    h.event(egui::Event::PointerButton { pos: at, button, pressed: true, modifiers });
    h.run_steps(1);
    for dx in [20.0, 40.0, 60.0] {
        h.event(egui::Event::PointerMoved(at + egui::vec2(dx, 0.0)));
        h.run_steps(1);
    }
    let pos = at + egui::vec2(60.0, 0.0);
    h.event(egui::Event::PointerButton { pos, button, pressed: false, modifiers });
    h.run_steps(1);
    let turned = orbit(&h);
    assert!((turned.yaw - zoomed.yaw).abs() > 0.3, "turned: {} → {}", zoomed.yaw, turned.yaw);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

#[test]
fn a_tile_brush_previews_the_tiles_its_click_makes() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("tile-preview") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // What the preview shows is what the click puts down.
    let check = |h: &mut Harness<'_, Moonglow>, at: Vec3| {
        let pos = screen(h, area, at);
        h.hover_at(pos);
        h.run_steps(3);
        let shown = h.state().area_views[&area].tile_preview.clone();
        assert!(!shown.is_empty(), "a preview at {at}");
        for pressed in [true, false] {
            let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
            h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
        }
        h.run_steps(3);
        let g = grid(h);
        for t in shown.iter() {
            let placed = g.tile(t.column, t.row);
            assert_eq!(
                (i64::from(placed.tile), placed.orientation, placed.height),
                (t.id, t.orientation, t.height),
                "tile ({}, {})",
                t.column,
                t.row
            );
        }
    };
    // Water on a corner (its four tiles, chosen at random among those that
    // fit), and a barn.
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    check(&mut h, Vec3::new(20.0, 20.0, 0.0));
    click_in_sight(&mut h, "Groups");
    h.run_steps(2);
    click_in_sight(&mut h, "Barn 1 2x2");
    h.run_steps(2);
    check(&mut h, Vec3::new(5.0, 5.0, 0.0));
}

#[test]
fn a_drag_previews_the_tiles_letting_go_paints() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    let Some((mut h, area)) = area_harness("drag-preview") else { return };
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // Dragged along `path` (metres): before it is let go, the preview; let
    // go, those very tiles.
    let check = |h: &mut Harness<'_, Moonglow>, path: &[Vec3]| {
        let before = grid(h);
        let from = screen(h, area, path[0]);
        h.hover_at(from);
        press(h, from, true, egui::Modifiers::NONE);
        h.run_steps(1);
        for p in &path[1..] {
            h.hover_at(screen(h, area, *p));
            h.run_steps(1);
        }
        h.run_steps(2);
        let shown = h.state().area_views[&area].tile_preview.clone();
        assert!(!shown.is_empty(), "a preview while dragging");
        assert_eq!(grid(h).tiles, before.tiles, "nothing painted yet");
        let to = screen(h, area, *path.last().unwrap());
        press(h, to, false, egui::Modifiers::NONE);
        h.run_steps(3);
        let g = grid(h);
        for t in shown.iter() {
            let placed = g.tile(t.column, t.row);
            assert_eq!(
                (i64::from(placed.tile), placed.orientation, placed.height),
                (t.id, t.orientation, t.height),
                "tile ({}, {})",
                t.column,
                t.row
            );
        }
    };
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    check(&mut h, &[10.0, 15.0, 20.0, 25.0, 30.0].map(|x| Vec3::new(x, 20.0, 0.0)));
    click_in_sight(&mut h, "Road");
    h.run_steps(2);
    check(&mut h, &[7.0, 12.0, 18.0, 24.0, 25.0].map(|x| Vec3::new(x, 5.0, 0.0)));
}

/// A right drag that turns the view and ends where it began (builders'
/// reports after 1.14.1) is the camera's, not a right click to the brush:
/// Raise/Lower lowers nothing, a terrain's tile menu doesn't open; a right
/// click still does each.
#[test]
fn a_right_drag_back_to_where_it_began_is_not_a_right_click() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("right-drag-back") else { return };
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    let right = |h: &mut Harness<'_, Moonglow>, away: bool| {
        h.hover_at(at);
        h.run_steps(2);
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        if away {
            // Out and back, as quick as a click (well under egui's 0.8 s).
            for p in [egui::vec2(40.0, 0.0), egui::vec2(80.0, 10.0), egui::vec2(40.0, 0.0)] {
                h.hover_at(at + p);
                h.run_steps(1);
            }
            h.hover_at(at);
            h.run_steps(1);
        }
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(3);
    };
    let yaw = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.as_ref().unwrap().yaw;
    choose_tile_brush(&mut h, "Raise/Lower");
    let before = area_are(&mut h, area);
    let was = yaw(&h);
    right(&mut h, true);
    assert!(yaw(&h) != was, "the drag turned the view");
    assert_eq!(area_are(&mut h, area), before, "Raise/Lower lowered nothing");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None);
    right(&mut h, false);
    assert!(area_are(&mut h, area) != before, "a right click lowers");
    // A terrain: its right click is the tile menu, a right drag back isn't.
    click_in_sight(&mut h, "Grass");
    h.run_steps(2);
    right(&mut h, true);
    assert!(h.query_by_label("Tile Properties").is_none(), "no tile menu");
    right(&mut h, false);
    assert!(h.query_by_label("Tile Properties").is_some(), "a right click's tile menu");
}

/// With a terrain brush in hand, a right click is the brush's (Raise/
/// Lower lowers) though an object lies under the pointer: its menu does
/// not open.
#[test]
fn a_right_click_with_a_terrain_brush_is_the_brush_s_over_an_object() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("brush-over-object") else { return };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    h.get_by_label("Raise/Lower").click();
    h.run_steps(2);
    // (On the waypoint at 20, 20.)
    let at = screen(&h, area, Vec3::new(20.0, 20.0, 0.02));
    h.hover_at(at);
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(apart_all(&h, "Properties").next().is_none(), "no object menu");
    assert!(h.query_by_label("Go To").is_none());
    assert!(h.state().palette.tile_brush.is_some(), "the brush stays in hand");
    // A right click where no ground of the area is under the pointer (off
    // its edge; a cliff face with nothing to stand on, the ray going on
    // past the area): Raise/Lower lowers nothing there, and stays in hand.
    // It was dropped without a word, and the next click was the object's.
    let off = h.state().area_views[&area].rect.left_top() + egui::vec2(12.0, 40.0);
    assert!(h.state().area_views[&area].ground_spot(off).is_none(), "off the area");
    h.hover_at(off);
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: off,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.state().palette.tile_brush.is_some(), "Raise/Lower stays in hand");
    h.hover_at(at);
    h.run_steps(2);
    // Fast and sloppy, as when working along a slope: presses and
    // releases a few points apart, left and right, single and double,
    // some begun before the last stroke is drawn. The object under them
    // is never selected and its menu never opens.
    let sel = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.clone();
    assert!(sel(&h).is_empty());
    for round in 0..24 {
        let button = if round % 2 == 0 {
            egui::PointerButton::Primary
        } else {
            egui::PointerButton::Secondary
        };
        let slip = egui::vec2((round % 5) as f32 * 2.0, (round % 3) as f32 * 2.0);
        let modifiers = egui::Modifiers::NONE;
        h.event(egui::Event::PointerButton { pos: at, button, pressed: true, modifiers });
        if round % 3 != 0 {
            h.run_steps(1);
        }
        h.event(egui::Event::PointerMoved(at + slip));
        h.event(egui::Event::PointerButton { pos: at + slip, button, pressed: false, modifiers });
        h.run_steps(if round % 4 == 0 { 1 } else { 2 });
        assert!(sel(&h).is_empty(), "round {round}: selected {:?}", sel(&h));
        assert!(h.query_by_label("Go To").is_none(), "round {round}: the object's menu");
        assert!(apart_all(&h, "Properties").next().is_none(), "round {round}: the object's menu");
        assert!(h.state().palette.tile_brush.is_some(), "round {round}: the brush dropped");
    }
}

/// A tile's source light burns: its flame (`fx_flame01`) is emitters
/// and a light, and its particles are drawn with the tiles' own. (A
/// torch lit the wall and showed no flame.)
#[test]
fn a_tile_s_source_light_burns() {
    let Some((mut h, area)) = area_harness_on("source-lights", "tic01", Some(0)) else { return };
    let key = ResKey::new(area, ResType::ARE);
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(mg_ui::area_view::Orbit {
        target: glam::Vec3::new(15.0, 15.0, 1.5),
        yaw: std::f32::consts::PI,
        pitch: 0.35,
        distance: 14.0,
    });
    h.run_steps(10);
    let unlit = h.state().area_views[&area].particles_shown;
    let edits = ["Tile_SrcLight1", "Tile_SrcLight2"]
        .map(|label| mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root().item("Tile_List", 5),
            label: label.into(),
            value: Some(mg_gff::Value::Byte(1)),
        })
        .to_vec();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Lit", edits)));
    h.run_steps(10);
    let lit = h.state().area_views[&area].particles_shown;
    assert!(lit > unlit, "the flames' particles: {unlit} → {lit}");
}

/// A tile's own emitters show as they do once going from the first frame
/// the area is shown, as an object's do: the smithy's forge (`tni01`'s
/// `tni01_r23_01`, whose fire lives five seconds) burns at once. (Its fire
/// was dark for the first seconds after the area was opened, and after
/// every change to it; the client's burns.)
#[test]
fn a_tile_s_emitters_burn_from_the_first_frame() {
    let Some((mut h, area)) = area_harness_on("tile-emitters", "tni01", Some(296)) else {
        return;
    };
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(mg_ui::area_view::Orbit {
        target: glam::Vec3::new(15.0, 15.0, 0.0),
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: 0.8,
        distance: 14.0,
    });
    h.run_steps(2);
    let first = h.state().area_views[&area].particles_shown;
    let dir = shot_dir("ui-tile-emitters");
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("first.png")).unwrap();
    }
    // (Eight seconds on: the fire as it burns.)
    h.run_steps(8 * 60);
    let going = h.state().area_views[&area].particles_shown;
    if let Some(ref dir) = dir {
        h.render().expect("render").save(dir.join("going.png")).unwrap();
    }
    assert!(going > 20, "the forge burns: {going} particles");
    assert!(first * 10 >= going * 8, "at first {first} particles, going {going}");
}

/// Between objects and tiles without the toolbar. F10 with the pointer
/// over an area's view is Select Tiles or Objects, as in Aurora; the menus
/// don't take it there (they do everywhere else, and Alt opens them
/// anywhere). A double click on the ground selects its tile (Select Tiles
/// comes on), and a click on an object there selects it (and Select Tiles
/// goes off). The view's readout names the tile under the pointer: its
/// model, as Aurora's status bar does.
#[test]
fn f10_and_a_click_go_between_objects_and_tiles() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("tiles-and-objects") else { return };
    let view = &h.state().area_views[&area];
    let named = view.tile_named(1, 2).expect("a tile there");
    assert!(named.starts_with("ttr01_") && named.contains(" at 1, 2"), "{named}");
    assert_eq!(view.tile_named(40, 40), None, "outside the area");
    h.run_steps(40);

    // F10.
    let shown = |h: &Harness<'_, Moonglow>, label: &str| {
        h.query_all_by_label_contains(label).next().is_some()
    };
    h.hover_at(screen(&h, area, Vec3::new(5.0, 5.0, 0.0)));
    h.run_steps(3);
    h.key_press(egui::Key::F10);
    h.run_steps(3);
    assert!(h.state().area_views[&area].tile_mode, "over to the tiles");
    assert!(!shown(&h, "Save As"), "and no menu opened");
    h.key_press(egui::Key::F10);
    h.run_steps(3);
    assert!(!h.state().area_views[&area].tile_mode, "back to the objects");
    // Off the view (over the menu bar), F10 is the menus'.
    h.hover_at(egui::pos2(300.0, 4.0));
    h.run_steps(3);
    h.key_press(egui::Key::F10);
    h.run_steps(3);
    assert!(shown(&h, "Save As"));
    assert!(!h.state().area_views[&area].tile_mode);
    // And with a menu open it closes them, wherever the pointer is.
    h.hover_at(screen(&h, area, Vec3::new(5.0, 5.0, 0.0)));
    h.run_steps(3);
    h.key_press(egui::Key::F10);
    h.run_steps(3);
    assert!(!shown(&h, "Save As"));
    assert!(!h.state().area_views[&area].tile_mode);

    // A click.
    let ground = screen(&h, area, Vec3::new(5.0, 5.0, 0.0));
    h.hover_at(ground);
    for _ in 0..2 {
        press(&h, ground, true, egui::Modifiers::NONE);
        press(&h, ground, false, egui::Modifiers::NONE);
    }
    h.run_steps(3);
    let view = &h.state().area_views[&area];
    assert!(view.tile_mode, "over to the tiles");
    assert_eq!(view.tile_selection, [(0, 0)]);
    // (Later: not a third click of the same.)
    h.run_steps(60);
    let flag = screen(&h, area, Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(flag);
    press(&h, flag, true, egui::Modifiers::NONE);
    press(&h, flag, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let view = &h.state().area_views[&area];
    assert!(!view.tile_mode, "back to the objects");
    assert_eq!(view.selection, [(ObjectKind::Waypoint, 0)]);
    assert!(view.tile_selection.is_empty());
}

/// A builder's report: a big old tileset, merged by hand from many, drew
/// no tiles at all, though the game and Aurora draw them. A tileset
/// whose file has holes (a `[TILEn]` section missing, a tile without
/// `Model=`, a terrain's or a rule's section missing) failed whole; the
/// game reads it tile by tile (`engine_tileset_holes`): a tile without
/// its section or model is drawn as nothing, the others as ever, and the
/// area's problems name the holes. The tileset is ttr01's file with holes
/// cut in it, in a user folder's override.
#[test]
fn an_area_of_a_tileset_with_holes_draws_its_other_tiles() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let user = mg_testkit::scratch_dir("ui-tileset-holes-user");
    let game = game_data(&root);
    let ttr01 = game.resman.get(&ResKey::parse("ttr01", ResType::SET).unwrap()).unwrap();
    let ttr01 = String::from_utf8_lossy(&ttr01).into_owned();
    drop(game);
    let cut = |set: &str, name: &str| {
        let header = format!("[{name}]\r\n");
        let at = set.find(&header).unwrap();
        let rest = at + header.len();
        let end = set[rest..].find("\r\n[").map_or(set.len(), |e| rest + e + 2);
        format!("{}{}", &set[..at], &set[end..])
    };
    let mut holed = cut(&ttr01, "TILE20");
    holed = holed.replacen("Model=ttr01_k01_01\r\n", "", 1);
    holed = holed.replacen("Model=ttr01_k02_01\r\n", "Model=TTR01_K02_01\r\n", 1);
    for s in ["TERRAIN1", "CROSSER0", "PRIMARY RULE0"] {
        holed = cut(&holed, s);
    }
    // And tile 103's model one that is there and can't be read.
    holed = holed.replacen("Model=ttr01_k03_01\r\n", "Model=mg_unreadable\r\n", 1);
    std::fs::create_dir_all(user.join("override")).unwrap();
    std::fs::write(user.join("override/mghole.set"), holed).unwrap();
    std::fs::write(user.join("override/mg_unreadable.mdl"), b"no model at all").unwrap();
    // Tiles 20 (no section), 101 (no Model=), 102 (its model in capitals)
    // and 103 among ttr01's grass.
    let holes = [(5, 20), (6, 101), (9, 102), (10, 103)];
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("Tileset", mg_gff::Value::ResRef(b"mghole".to_vec()));
        let tiles = are.root.list_mut("Tile_List").unwrap();
        for (at, id) in holes {
            tiles[at].set("Tile_ID", mg_gff::Value::Int(id));
            tiles[at].set("Tile_Height", mg_gff::Value::Int(0));
        }
        m.set_gff(key, &are).unwrap();
    };
    let Some((mut h, area)) =
        area_harness_with("tileset-holes", "ttr01", None, 4, Some(user), &prepare)
    else {
        return;
    };
    h.run_steps(10);
    if let Some(dir) = shot_dir("tileset-holes") {
        h.render().expect("render").save(dir.join("area.png")).unwrap();
    }
    let view = &h.state().area_views[&area];
    let model = view.model.as_ref().unwrap();
    let models: Vec<Option<&str>> = model.tiles.iter().map(|t| t.model.as_deref()).collect();
    assert_eq!((models[5], models[6]), (None, None), "the holes have no model: {models:?}");
    assert_eq!(models[9], Some("ttr01_k02_01"), "a model in capitals is the model");
    let drawn = models.iter().filter(|m| m.is_some()).count();
    assert_eq!(drawn, 14, "the other tiles keep their models: {models:?}");
    // The log says why: the holes, and a model that can't be read is not
    // one "not found".
    let log: Vec<&str> = h.state().log.entries.iter().map(|e| e.1.as_str()).collect();
    let log = log.join("\n");
    assert!(!log.contains("not found"), "the tileset and the model are there:\n{log}");
    assert!(log.contains("no model for tile 20, tile 101"), "{log}");
    assert!(log.contains("model mg_unreadable (in "), "{log}");
    assert!(log.contains("can't be read"), "{log}");
}

/// A tile's textures (Leoendethas' request) where a builder looks at a
/// tile: Tile Properties of the tile chosen (folded at first, a variant
/// put in showing its own), the tile's view, and the tileset editor's
/// tile, whose model named a texture found nowhere shows it missing.
#[test]
fn a_tile_s_textures_show_where_the_tile_is_looked_at() {
    use glam::Vec3;
    // A model of ours in the override: a mesh drawn with a texture of the
    // game's, one with a texture found nowhere.
    let user = mg_testkit::scratch_dir("ui-tile-textures-user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    let mesh = |name: &str, bitmap: &str| {
        format!(
            "node trimesh {name}\n  parent mg_tex\n  bitmap {bitmap}\n\
             verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
             tverts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
             faces 1\n    0 1 2 1 0 1 2 0\nendnode\n"
        )
    };
    let mdl = format!(
        "newmodel mg_tex\nsetsupermodel mg_tex NULL\nclassification tile\n\
         beginmodelgeom mg_tex\nnode dummy mg_tex\n  parent NULL\nendnode\n{}{}\
         endmodelgeom mg_tex\ndonemodel mg_tex\n",
        mesh("ground", "ttr01_grass02"),
        mesh("sign", "mg_gone"),
    );
    std::fs::write(user.join("override/mg_tex.mdl"), mdl).unwrap();
    // ttr01 tile 10 (ttr01_b01_01) at column 1, row 1.
    let Some((mut h, area)) =
        area_harness_with("tile-textures", "ttr01", Some(10), 4, Some(user.clone()), &|_, _, _| {})
    else {
        return;
    };
    let game = h.state().game.clone().unwrap();
    // What the listing has for the tile's model: the first texture shown.
    let listed = |model: &str| {
        let data = game.resman.get(&ResKey::parse(model, ResType::MDL).unwrap()).unwrap();
        let m = mg_mdl::Model::read(&data).unwrap();
        let mut names: Vec<String> =
            mg_preview::replaceable::uses(&game, &m, None).into_iter().map(|u| u.name).collect();
        names.sort();
        names.dedup();
        names
    };
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    assert!(h.state().tile_props.is_some(), "the window is open");
    let header = h.get_by_label_contains("Textures of ttr01_b01_01 (");
    // (Folded at first: the rows aren't laid out until it is opened.)
    let first = listed("ttr01_b01_01").into_iter().next().unwrap();
    assert!(h.query_by_label(&first).is_none(), "folded: {first} not shown");
    header.click();
    h.run_steps(3);
    assert!(h.query_all_by_label(&first).next().is_some(), "{first} shown");
    assert!(h.query_all_by_label_contains("diffuse of ").next().is_some(), "its uses");
    // A texture's menu: what it opens (its materials, its TXI, the Viewer),
    // then Copy Name and Copy All Names.
    h.query_all_by_label(&first).last().unwrap().click_secondary();
    h.run_steps(3);
    let items = menu_items(&h, "Copy All Names");
    assert_eq!(items, [format!("View {}.txi", first), "Copy Name".into(), "Copy All Names".into()]);
    // Copy All Names: every texture listed, one to a line.
    h.get_all_by_label("Copy All Names").next_back().unwrap().click();
    h.step();
    let copied: Vec<String> = (h.output().platform_output.commands.iter())
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    // (The model's own, and the area's environment map the list adds.)
    let [copied] = &copied[..] else { panic!("one copy: {copied:?}") };
    let lines: Vec<&str> = copied.lines().collect();
    for name in listed("ttr01_b01_01") {
        assert!(lines.contains(&name.as_str()), "{name} copied: {lines:?}");
    }
    for line in &lines {
        assert!(h.query_all_by_label(line).next().is_some(), "{line} is a row shown");
    }
    h.run();
    // A variant put in: the textures its model draws.
    let props = h.state().tile_props.clone().unwrap();
    let (_, variants) = props.variants.clone().expect("one tile: its variants");
    let other = variants.iter().find(|(p, _)| p.tile != 10).expect("another variant").clone();
    let edit = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::ARE),
        path: mg_edit::GffPath::root().item("Tile_List", 5),
        label: "Tile_ID".into(),
        value: Some(mg_gff::Value::Int(other.0.tile as i32)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tile", vec![edit])));
    h.run_steps(4);
    h.get_by_label_contains(&format!("Textures of {} (", other.1.to_lowercase()));
    // (Out of Select Tiles: the panel goes with it.)
    area_click(&mut h, "Select Tiles");
    h.run_steps(2);

    // The tile's view.
    let tileset = ResRef::from_str("ttr01").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Tile { tileset, tile: 10 }));
    h.run_steps(4);
    h.get_by_label_contains("Textures of ttr01_b01_01 (");
    assert!(h.query_all_by_label(&first).next().is_some(), "{first} shown");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Tile { tileset, tile: 10 }]));
    h.run_steps(2);

    // The tileset editor: a copy of ttr01 whose tile 10 is our model.
    let set = game.resman.get(&ResKey::new(tileset, ResType::SET)).unwrap().into_owned();
    let set_path = user.join("ttr01.set");
    std::fs::write(&set_path, set).unwrap();
    mg_ui::tileset_view::open_path(h.state_mut(), set_path);
    h.run_steps(2);
    {
        let d = &mut h.state_mut().tilesets[0];
        d.page = mg_ui::tileset_view::Page::Tiles;
        d.tile = Some(10);
        d.change(|f| f.set("TILE10", "Model", "mg_tex"));
    }
    h.run_steps(4);
    // (In its Textures panel since M4's U20: the count in its header, a row
    // a texture, what it is in its tip.)
    h.get_by_label_contains("of mg_tex (");
    h.get_by_label_contains("1 missing)");
    let rows = h.get_by_label(mg_ui::tileset_view::TEXTURE_ROWS);
    assert_eq!(rows.query_all_by_label("ttr01_grass02").count(), 1, "its name");
    // (Its picture in its row's tip, where the tile's page drew it beside
    // the name: its name and its picture, named by it, in the tip.)
    let grass = rows.get_by_label("ttr01_grass02").rect();
    let tip = tip_at(&mut h, grass).expect("its tip");
    assert!(tip.contains("DDS 512×512"), "its file in the tip: {tip}");
    // (The picture is made a frame or more after the tip shows: waited
    // for, by a deadline.)
    let started = std::time::Instant::now();
    while h.query_all_by_label("ttr01_grass02").count() < 3 {
        assert!(started.elapsed().as_secs() < 20, "its picture in the tip, named by it");
        h.run_steps(1);
    }
    let rows = h.get_by_label(mg_ui::tileset_view::TEXTURE_ROWS);
    let gone = rows.get_by_label("mg_gone").rect();
    let tip = tip_at(&mut h, gone).expect("its tip");
    assert!(tip.contains("Missing: no DDS, TGA or PLT of the name in the load order"), "{tip}");
    assert!(tip.contains("diffuse of sign"), "{tip}");
    if let Some(shots) = shot_dir("ui-tile-textures") {
        h.render().unwrap().save(shots.join("tileset-editor.png")).unwrap();
    }
}

/// A 4 by 4 tms01 area whose tile 5 (tile 0 of the tileset) is the game's
/// one model with a `replace_tex` texture (`tms01_c08_01`, a flag; its
/// text renamed into the module) and whose `replacetexture.2da` (the
/// module's) names three solid textures, blue, green and white; tile 5's
/// `Tile_ReplaceTex` is `value`.
fn replacement_area(name: &str, value: Option<u8>) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let solid = |rgb: [u8; 3]| {
        let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 8, 0, 32, 8];
        for _ in 0..64 {
            t.extend([rgb[2], rgb[1], rgb[0], 255]);
        }
        t
    };
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let set = game.resman.get(&ResKey::parse("tms01", ResType::SET).unwrap()).unwrap();
        let set = mg_set::Tileset::parse(&set, game.language.codepage()).unwrap();
        let name = set.tiles[0].model.to_ascii_lowercase();
        let flag = game.resman.get(&ResKey::parse("tms01_c08_01", ResType::MDL).unwrap()).unwrap();
        let text = String::from_utf8_lossy(&flag)
            .replace("TMS01_C08_01", &name)
            .replace("tms01_c08_01", &name);
        m.set(ResKey::parse(&name, ResType::MDL).unwrap(), text.into_bytes());
        let table =
            "2DA V2.0\r\n\r\n   TEXTURENAME\r\n0  mgr_row0\r\n1  mgr_row1\r\n2  mgr_row2\r\n";
        m.set(ResKey::parse("replacetexture", ResType::TWODA).unwrap(), table.as_bytes().to_vec());
        let textures =
            [("mgr_row0", [0, 0, 255]), ("mgr_row1", [0, 255, 0]), ("mgr_row2", [255; 3])];
        for (t, rgb) in textures {
            m.set(ResKey::parse(t, ResType::TGA).unwrap(), solid(rgb));
        }
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        if let Some(v) = value {
            let tile = &mut are.root.list_mut("Tile_List").unwrap()[5];
            tile.set("Tile_ReplaceTex", mg_gff::Value::Byte(v));
        }
        m.set_gff(key, &are).unwrap();
    };
    area_harness_with(name, "tms01", Some(0), 4, None, &prepare)
}

/// Tile Properties' Replacement Texture (BioWare's `Tile_ReplaceTex`,
/// back in the window as the client was seen drawing it: a builder's tile
/// feedback, October 2026): the `replacetexture.2da` rows, the one a tile
/// draws shown (the value's row before it, row 0 for a tile without the
/// field), enabled where a tile's model has a `replace_tex` texture.
#[test]
fn tile_properties_set_a_tile_s_replacement_texture() {
    use glam::Vec3;
    let Some((mut h, area)) = replacement_area("tile-replace", Some(2)) else { return };
    let tile = |h: &mut Harness<'_, Moonglow>, i: usize| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap()[i].clone()
    };
    let replace = |h: &mut Harness<'_, Moonglow>, i: usize| tile(h, i).integer("Tile_ReplaceTex");
    let dir = shot_dir("ui-tile-replace");
    let (one, two) = (Vec3::new(15.0, 15.0, 0.0), Vec3::new(25.0, 15.0, 0.0));
    tile_properties_of(&mut h, area, &[one]);
    h.run_steps(20);
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("tile-properties.png")).unwrap();
    }
    // Value 2: row 1, shown; the table's rows offered, each written as its
    // number plus one.
    let props = h.state().tile_props.clone().expect("the window is open");
    assert!(props.has_replace);
    assert_eq!(props.replace, 2);
    assert!(!h.get_by_label("Replacement texture").accesskit_node().is_disabled());
    h.get_by_value("1: mgr_row1").click();
    h.run_steps(2);
    h.get_by_label("2: mgr_row2").click();
    h.run_steps(3);
    assert_eq!(replace(&mut h, 5), Some(3), "shown in the area at once");
    h.get_by_label("Defaults").click();
    h.run_steps(2);
    assert_eq!(replace(&mut h, 5), Some(3), "Defaults leaves it as it is");
    h.run_steps(20);
    if let Some(ref dir) = dir {
        h.render().unwrap().save(dir.join("row-2-chosen.png")).unwrap();
    }
    // The row chosen and Defaults each a step of their own (Defaults one
    // where the tile has lights or loops to set): undone, row 1 again.
    for _ in 0..2 {
        if replace(&mut h, 5) == Some(2) {
            break;
        }
        assert_eq!(undo_label(&h).as_deref(), Some("Tile Properties"));
        h.state_mut().ws.as_mut().unwrap().undo().unwrap();
        h.run_steps(2);
    }
    assert_eq!(replace(&mut h, 5), Some(2));

    // With tile 6 (no replace_tex): each tile is written only what its
    // own model has.
    let was6 = tile(&mut h, 6);
    tile_properties_of(&mut h, area, &[one, two]);
    let props = h.state().tile_props.clone().expect("the window is open");
    assert_eq!(props.tiles, [5, 6]);
    assert_eq!(props.has_each.iter().map(|f| f.replace).collect::<Vec<_>>(), [true, false]);
    {
        let p = h.state_mut().tile_props.as_mut().unwrap();
        p.replace = 1;
    }
    h.run_steps(3);
    assert_eq!(replace(&mut h, 5), Some(1), "row 0");
    assert_eq!(tile(&mut h, 6), was6, "tile 6 has no replace_tex: kept as it was");

    // Tile 6 alone: not enabled.
    tile_properties_of(&mut h, area, &[two]);
    assert!(!h.state().tile_props.as_ref().unwrap().has_replace);
    assert!(h.get_by_label("Replacement texture").accesskit_node().is_disabled());
    h.state_mut().tile_props = None;
    h.run_steps(2);

    // A value the client crashes on (0, or past the table): said so, and
    // kept until a row is chosen.
    for bad in [0, 4] {
        let set = mg_edit::Edit::SetField {
            key: ResKey::new(area, ResType::ARE),
            path: mg_edit::GffPath::root().item("Tile_List", 5),
            label: "Tile_ReplaceTex".into(),
            value: Some(mg_gff::Value::Byte(bad)),
        };
        let set = mg_edit::Command::new("Replacement texture", vec![set]);
        h.state_mut().actions.push(mg_ui::Action::Apply(set));
        h.run_steps(2);
        tile_properties_of(&mut h, area, &[one]);
        h.get_by_value(&format!("{bad}: no row"));
        h.get_by_label("crashes the game as the area loads");
        if bad == 0
            && let Some(ref dir) = dir
        {
            h.render().unwrap().save(dir.join("crash-value.png")).unwrap();
        }
        h.run_steps(2);
        assert_eq!(replace(&mut h, 5), Some(i64::from(bad)), "kept: nothing chosen");
    }
}

/// With the game's shaders on, the tiles a brush would lay, drawn
/// see-through under the pointer, are drawn by the game's programs as the
/// area's own tiles are, not by Moonglow's shader (the owner's report on
/// 3.1.0: the brush's water was Moonglow's pale water beside the game's).
/// What is solid of them still lays its depth first.
#[test]
fn a_brush_s_tiles_are_drawn_by_the_game_s_shaders() {
    use glam::Vec3;
    let Some((mut app, rs, area)) =
        area_app("brush-shaders", "ttr01", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    app.settings.game_shaders = Some(true);
    let mut h = area_gpu_harness(app, rs, 1100.0, 800.0);
    h.run_steps(3);
    // The models the game's programs draw, once they are all made (for at
    // most half a minute: on a loaded machine they are made later, and a
    // count of frames gave up on them).
    let drawn = |h: &mut Harness<'_, Moonglow>| -> std::collections::BTreeSet<String> {
        let started = std::time::Instant::now();
        loop {
            h.state_mut().viewport.as_mut().unwrap().renderer.wait_for_game_programs();
            h.step();
            let r = &h.state().viewport.as_ref().unwrap().renderer;
            let made = r.game_programs.iter().flatten().next().is_some();
            if made && r.drawn.game_pending == 0 && r.drawn.textures_pending == 0 {
                break;
            }
            if started.elapsed().as_secs() >= 30 {
                break;
            }
        }
        h.step();
        let r = &h.state().viewport.as_ref().unwrap().renderer;
        r.game_programs.iter().flatten().map(|p| p.model.clone()).collect()
    };
    h.state_mut().viewport.as_mut().unwrap().renderer.game_programs = Some(Vec::new());
    let area_alone = drawn(&mut h);
    assert!(!area_alone.is_empty(), "the area's tiles, by the game's programs");
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    click_in_sight(&mut h, "Water");
    h.run_steps(2);
    h.hover_at(screen(&h, area, Vec3::new(20.0, 20.0, 0.0)));
    h.run_steps(3);
    let with_brush = drawn(&mut h);
    let brush: Vec<&String> = with_brush.difference(&area_alone).collect();
    assert!(
        brush.iter().any(|m| m.to_ascii_lowercase().starts_with("ttr01_")),
        "the brush's water tiles, by the game's programs: {brush:?} (the area's: {area_alone:?})"
    );
}

/// A click at `at` in an area's view, `modifiers` held.
fn click_with(h: &mut Harness<'_, Moonglow>, at: egui::Pos2, modifiers: egui::Modifiers) {
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.hover_at(at);
    h.run_steps(1);
    press(h, at, true, modifiers);
    press(h, at, false, modifiers);
    h.run_steps(2);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

/// A drag in an area's view from `from` to `to`, `modifiers` held.
fn drag_with(
    h: &mut Harness<'_, Moonglow>,
    from: egui::Pos2,
    to: egui::Pos2,
    modifiers: egui::Modifiers,
) {
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.hover_at(from);
    h.run_steps(1);
    press(h, from, true, modifiers);
    h.run_steps(1);
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
        h.run_steps(1);
    }
    press(h, to, false, modifiers);
    h.run_steps(2);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
}

/// Select Tiles on, the area seen from above.
fn select_tiles_harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness(name)?;
    if !h.state().area_views[&area].tile_mode {
        area_click(&mut h, "Select Tiles");
        h.run_steps(2);
    }
    assert!(h.state().area_views[&area].tile_mode);
    Some((h, area))
}

/// A point of the ground in the view, past the area's edge or not.
fn on_ground(h: &Harness<'_, Moonglow>, area: ResRef, x: f32, y: f32) -> egui::Pos2 {
    let at = screen(h, area, glam::Vec3::new(x, y, 0.0));
    assert!(h.state().area_views[&area].rect.contains(at), "({x}, {y}) in view at {at:?}");
    at
}

/// With Select Tiles, a click past the area's edge (the builder's "void")
/// selects no tile, as a click on bare ground selects no object; with
/// Ctrl it leaves the selection be. A box begun past the edge takes the
/// tiles it covers, and one wholly past it selects none.
#[test]
fn select_tiles_a_click_past_the_area_s_edge_selects_none() {
    let Some((mut h, area)) = select_tiles_harness("tiles-void-click") else { return };
    let none = egui::Modifiers::NONE;
    let selection = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].tile_selection.clone();
    let middle = on_ground(&h, area, 15.0, 15.0);
    click_with(&mut h, middle, none);
    assert_eq!(selection(&h), [(1, 1)]);
    let void = on_ground(&h, area, -4.0, 20.0);
    click_with(&mut h, void, egui::Modifiers::COMMAND);
    assert_eq!(selection(&h), [(1, 1)], "Ctrl + click past the edge leaves it be");
    click_with(&mut h, void, none);
    assert!(selection(&h).is_empty(), "a click past the edge selects none");
    // A box from past the west edge to the second column, rows 2 and 3.
    let (from, to) = (on_ground(&h, area, -4.0, 25.0), on_ground(&h, area, 15.0, 35.0));
    drag_with(&mut h, from, to, none);
    assert_eq!(selection(&h), [(0, 2), (1, 2), (0, 3), (1, 3)], "the tiles it covers");
    // One wholly past the edge: none.
    let (from, to) = (on_ground(&h, area, -8.0, 5.0), on_ground(&h, area, -3.0, 30.0));
    drag_with(&mut h, from, to, none);
    assert!(selection(&h).is_empty(), "a box past the edge selects none");
}

/// With Select Tiles, Shift adds to the tiles selected, as the builder
/// asked after 3.1.4 ("Select Tiles does not support shift selections"):
/// Shift + click adds a tile (one selected stays so; Ctrl + click takes
/// one out), Shift + drag adds a box's tiles; a plain click or drag
/// starts the selection anew. A Shift + click past the edge, or on an
/// object, leaves the tiles selected as they were.
#[test]
fn select_tiles_shift_adds_to_the_selection() {
    let Some((mut h, area)) = select_tiles_harness("tiles-shift") else { return };
    let (none, shift) = (egui::Modifiers::NONE, egui::Modifiers::SHIFT);
    let selection = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].tile_selection.clone();
    let tile = |h: &Harness<'_, Moonglow>, x: u32, y: u32| {
        on_ground(h, area, x as f32 * 10.0 + 5.0, y as f32 * 10.0 + 5.0)
    };
    let at = tile(&h, 0, 0);
    click_with(&mut h, at, none);
    let at = tile(&h, 3, 0);
    click_with(&mut h, at, shift);
    assert_eq!(selection(&h), [(0, 0), (3, 0)], "Shift + click adds one");
    click_with(&mut h, at, shift);
    assert_eq!(selection(&h), [(0, 0), (3, 0)], "and again keeps it");
    // A box with Shift: its tiles added, those selected kept.
    let (from, to) = (tile(&h, 1, 2), tile(&h, 2, 3));
    drag_with(&mut h, from, to, shift);
    assert_eq!(selection(&h), [(0, 0), (3, 0), (1, 2), (2, 2), (1, 3), (2, 3)]);
    // Past the edge, or on a waypoint (at 20, 20): as they were.
    let void = on_ground(&h, area, -4.0, 20.0);
    click_with(&mut h, void, shift);
    let waypoint = on_ground(&h, area, 20.0, 20.0);
    click_with(&mut h, waypoint, shift);
    assert!(h.state().area_views[&area].tile_mode, "still Select Tiles");
    let added = selection(&h);
    assert!(added.starts_with(&[(0, 0), (3, 0), (1, 2), (2, 2), (1, 3), (2, 3)]), "{added:?}");
    // Ctrl + click takes one out.
    let at = tile(&h, 3, 0);
    click_with(&mut h, at, egui::Modifiers::COMMAND);
    assert!(!selection(&h).contains(&(3, 0)), "Ctrl + click takes it out");
    // Without Shift, a click and a box start anew.
    let at = tile(&h, 3, 3);
    click_with(&mut h, at, none);
    assert_eq!(selection(&h), [(3, 3)]);
    let (from, to) = (tile(&h, 0, 0), tile(&h, 1, 0));
    drag_with(&mut h, from, to, none);
    assert_eq!(selection(&h), [(0, 0), (1, 0)]);
}

/// The tiles palette with a search typed: what it finds is opened out as
/// it is typed, and its headings close and open again by a click (a
/// builder's report: with text in the Filter no branch could be closed),
/// in the list (a folder) and in the Gallery (a terrain's tiles).
#[test]
fn the_tile_palette_s_headings_close_while_a_search_is_typed() {
    let Some((mut h, _)) = area_harness("tile-search-folds") else { return };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.state_mut().palette.filter = "water".into();
    h.run_steps(3);
    assert!(h.query_by_label("Water").is_some(), "found, its folder opened out");
    // The folder closed by a click: closed, and kept so.
    click_in_sight(&mut h, "Terrain");
    h.run_steps(5);
    assert!(h.query_by_label("Water").is_none(), "the folder closed");
    click_in_sight(&mut h, "Terrain");
    h.run_steps(5);
    assert!(h.query_by_label("Water").is_some(), "opened again");
    // In the Gallery, the terrain's heading: its tiles, closed by its arrow.
    h.state_mut().settings.palette_gallery = true;
    h.run_steps(5);
    let tiles = |h: &Harness<'_, Moonglow>| h.query_all_by_label_contains("ttr01_").count();
    assert!(tiles(&h) > 0, "the heading opened out with its tiles");
    let row = h.get_by_label("Water").rect();
    let arrow = egui::pos2(row.left() - 0.5 * row.height(), row.center().y);
    h.hover_at(arrow);
    press(&h, arrow, true, egui::Modifiers::NONE);
    press(&h, arrow, false, egui::Modifiers::NONE);
    h.run_steps(5);
    assert_eq!(tiles(&h), 0, "the heading closed, and kept so");
    // Typed again: what it finds opened out anew.
    h.state_mut().palette.filter = "wate".into();
    h.run_steps(5);
    assert!(tiles(&h) > 0, "opened out as it is typed");
}

/// Exact Tile with a group (vicky.bat's report: in Fort Interior the
/// staircase, a group of one tile, could be neither put in among the
/// walls nor replaced): a group's picture chosen with the switch on goes
/// in as it is, nothing around fitted to it, and over a staircase already
/// there it replaces it, one step to undo each; Tile Properties offer the
/// staircase All Tiles, as any tile.
#[test]
fn an_exact_group_goes_in_as_it_is_and_replaces_a_staircase() {
    use glam::Vec3;
    use mg_tiles::TileIndex;
    // Fort Interior, the up staircase (tile 40, alone in its group) at (1, 1).
    let Some((mut h, area)) = area_harness_on("exact-group", "twc03", Some(40)) else { return };
    let twc03 = ResRef::from_str("twc03").unwrap();
    let (set, index, palette) = {
        let game = h.state().game.as_deref().unwrap();
        let set = mg_area::tileset(game, twc03).unwrap();
        let index = TileIndex::new(&set);
        let palette = mg_area::terrain::TilesetPalette::read(game, twc03, &set, &index);
        (set, index, palette)
    };
    // Each staircase's tile, and its picture's name in the palette.
    let group = |name: &str| {
        let g = set.groups.iter().position(|g| g.name == name).unwrap();
        let label =
            palette.brushes().into_iter().find(|(_, b)| *b == mg_area::terrain::Brush::Group(g));
        (set.groups[g].tiles[0].unwrap(), label.expect("in the palette").0.to_string())
    };
    let ((up, up_name), (down, down_name)) = (group("Stairway_up"), group("Stairway_down"));
    assert!(index.is_grouped(up) && index.is_grouped(down));
    let grid = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        mg_area::terrain::grid(&are.root, &index).unwrap()
    };
    let shots = shot_dir("ui-exact-group");
    let before = grid(&mut h);
    assert_eq!(before.tile(1, 1).tile, up);
    let list = tile_list(&mut h, area);
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("before")));
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    h.get_by_label("Gallery").click();
    h.run_steps(2);
    h.get_by_label("Exact Tile").click();
    // (Small pictures: the palette finds three for "stairs up", and a
    // picture out of sight is not laid out to be found.)
    h.state_mut().settings.gallery_tile = Some(64);
    h.run_steps(2);
    let choose = |h: &mut Harness<'_, Moonglow>, name: &str| {
        open_tile_heading(h, name);
        h.get_all_by_label(name).next().expect("its picture").scroll_to_me();
        h.run_steps(3);
        h.get_all_by_label(name).next().unwrap().click();
        h.run_steps(2);
    };
    let click = |h: &mut Harness<'_, Moonglow>, x: f32, y: f32| {
        let at = screen(h, area, Vec3::new(x, y, 0.0));
        h.hover_at(at);
        h.run_steps(2);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    // The up staircase among the walls at (2, 0): there, as it is, and no
    // other tile changed (without the switch the fit rules refuse it).
    choose(&mut h, &up_name);
    click(&mut h, 25.0, 5.0);
    let after = grid(&mut h);
    let height = before.tile(2, 0).height;
    assert_eq!(after.tile(2, 0), mg_tiles::Placement { tile: up, orientation: 0, height });
    only_changed(&list, &tile_list(&mut h, area), &[2]);
    assert_eq!(
        h.state().ws.as_ref().unwrap().can_undo(),
        Some(format!("Exact {up_name}").as_str())
    );
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("placed")));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(tile_list(&mut h, area), list, "one step");
    // The down staircase over the up one at (1, 1): it replaces it.
    choose(&mut h, &down_name);
    click(&mut h, 15.0, 15.0);
    let after = grid(&mut h);
    assert_eq!(after.tile(1, 1).tile, down);
    only_changed(&list, &tile_list(&mut h, area), &[5]);
    area_shots(&mut h, area, shots.as_deref().map(|d| d.join("replaced")));
    // Off: the group is placed by the fit rules, which refuse it here.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
    h.get_by_label("Exact Tile").click();
    h.run_steps(2);
    choose(&mut h, &up_name);
    click(&mut h, 25.0, 5.0);
    assert_eq!(tile_list(&mut h, area), list, "refused, as before");
    // Tile Properties on the staircase: All Tiles offered, and its Turn
    // turns it, as any tile's.
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    tile_properties_of(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
    assert!(!h.state().tile_props.as_ref().expect("open").grouped, "a group of one tile");
    h.get_by_label(mg_ui::tile_select::ALL_TILES).click();
    h.run_steps(3);
    h.get_by_label_contains("in the tileset)").scroll_to_me();
    h.get_by_label("↺90°").click();
    h.run_steps(3);
    let turned = grid(&mut h).tile(1, 1);
    assert_eq!((turned.tile, turned.orientation), (up, 1));
}

// The tile and group brushes and the area's objects (the owner's rulings
// of 2026-11-11, for Exact Tile, and 2026-11-12, for a plain tile and the
// groups too): with one in hand, a press on an object picks the object
// and a drag from it moves it; a press on bare ground places as ever.

/// The chest (`plc_chest1`) at Placeable List index `i`, where the view
/// has it.
fn chest_at(h: &Harness<'_, Moonglow>, area: ResRef, i: usize) -> glam::Vec3 {
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    model.object(mg_area::ObjectKind::Placeable, i).expect("the chest").position
}

/// Chests put in at `at`, after the area's placeables, through the
/// workspace (one step, "Setup").
fn put_chests(h: &mut Harness<'_, Moonglow>, area: ResRef, at: &[glam::Vec3]) {
    use mg_module::instances::{Placement, Placing, instance};
    let first = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("Placeable List").map_or(0, |l| l.len())
    };
    let edits = {
        let game = h.state().game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        (at.iter().enumerate())
            .map(|(i, p)| {
                let placement = Placement { position: p.to_array(), rotation: 0.0 };
                mg_edit::Edit::InsertItem {
                    key: ResKey::new(area, ResType::GIT),
                    path: mg_edit::GffPath::root(),
                    list: "Placeable List".into(),
                    index: first + i,
                    item: instance(&placing, ResType::UTP, &bp, placement, &[]).unwrap(),
                }
            })
            .collect()
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    h.run_steps(3);
    settle(h);
}

/// Rural's end of a wall: it fits nowhere in open grass.
fn wall_end_tile(h: &Harness<'_, Moonglow>) -> u32 {
    use mg_tiles::TileIndex;
    let index = {
        let game = h.state().game.as_deref().unwrap();
        TileIndex::new(&mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).unwrap())
    };
    let (wall, grass) = (index.crosser("Wall1").unwrap(), index.terrain("Grass").unwrap());
    *index
        .tiles_where(|c| {
            c.edges.iter().filter(|e| **e == Some(wall)).count() == 1
                && c.corners.iter().all(|k| k.terrain == grass && k.height == 0)
        })
        .first()
        .expect("Rural has wall ends")
}

/// The tile and group brushes, with which a press on an object picks the
/// object (the owner's rulings of 2026-11-11 and 2026-11-12): each chosen
/// from its picture in the tiles palette's Gallery.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hand {
    /// Rural's wall end with Exact Tile on.
    ExactTile,
    /// The same tile with Exact Tile off: it fits its neighbors to it.
    PlainTile,
    /// Rural's first group (Ant Hill, one tile).
    Group,
    /// The group with Exact Tile on.
    ExactGroup,
}

pub(crate) const HANDS: [Hand; 4] =
    [Hand::ExactTile, Hand::PlainTile, Hand::Group, Hand::ExactGroup];

/// Runs `case` with each brush in hand, every one even after one fails
/// (each its own pictures), then fails naming those that did.
fn each_hand(case: fn(Hand)) {
    let failed: Vec<Hand> = HANDS
        .into_iter()
        .filter(|&hand| std::panic::catch_unwind(|| case(hand)).is_err())
        .collect();
    assert!(failed.is_empty(), "failed with {failed:?} in hand");
}

impl Hand {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Hand::ExactTile => "exact-tile",
            Hand::PlainTile => "plain-tile",
            Hand::Group => "group",
            Hand::ExactGroup => "exact-group",
        }
    }

    fn group(self) -> bool {
        matches!(self, Hand::Group | Hand::ExactGroup)
    }

    fn exact(self) -> bool {
        matches!(self, Hand::ExactTile | Hand::ExactGroup)
    }
}

/// What a brush in hand is: its picture's name and the step a placement
/// with it is named by.
pub(crate) struct InHand {
    picture: String,
    step: String,
}

/// Chooses `hand`'s picture in the tiles palette's Gallery, Exact Tile
/// switched as it says.
pub(crate) fn choose_hand(h: &mut Harness<'_, Moonglow>, hand: Hand) -> InHand {
    let picture = match hand.group() {
        true => first_group_name(h),
        false => index_model(h, wall_end_tile(h)),
    };
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(h, "Tiles");
    h.run_steps(3);
    h.get_by_label("Gallery").click();
    h.run_steps(2);
    if h.state().settings.exact_tiles != hand.exact() {
        h.get_by_label("Exact Tile").click();
        h.run_steps(2);
    }
    assert_eq!(h.state().settings.exact_tiles, hand.exact());
    open_tile_heading(h, &picture);
    h.get_all_by_label(&picture).next().expect("its picture").scroll_to_me();
    h.run_steps(3);
    h.get_all_by_label(&picture).next().unwrap().click();
    h.run_steps(2);
    assert!(h.state().palette.tile_brush.is_some(), "{hand:?} chosen");
    let step = match hand {
        Hand::ExactTile => format!("Exact Tile {picture}"),
        Hand::PlainTile => format!("Paint {picture}"),
        Hand::Group => format!("Place {picture}"),
        Hand::ExactGroup => format!("Exact {picture}"),
    };
    InHand { picture, step }
}

/// The test area with a chest at (15, 15) (tile (1, 1)) and `hand` in
/// hand, the pointer away from the view.
fn brush_chest_harness(
    name: &str,
    hand: Hand,
) -> Option<(Harness<'static, Moonglow>, ResRef, InHand)> {
    let (mut h, area) = area_harness(&format!("{name}-{}", hand.name()))?;
    put_chests(&mut h, area, &[glam::Vec3::new(15.0, 15.0, 0.0)]);
    let in_hand = choose_hand(&mut h, hand);
    h.hover_at(egui::pos2(960.0, 610.0));
    h.run_steps(3);
    Some((h, area, in_hand))
}

/// The indices of the tiles that differ between two Tile_Lists.
fn tiles_changed(before: &[mg_gff::Struct], after: &[mg_gff::Struct]) -> Vec<usize> {
    (0..after.len()).filter(|i| before[*i] != after[*i]).collect()
}

/// What the Status Bar says (its hints and counts, joined by " · "), if
/// one of them says `part` and is shown (a node of the bar: not dropped
/// for room).
fn status_line(h: &Harness<'_, Moonglow>, part: &str) -> Option<String> {
    let said = h.state().status_said();
    let shown = h.get_by_label("Status Bar").query_all_by_label_contains(part).next().is_some();
    (shown && said.iter().any(|s| s.contains(part))).then(|| said.join(" · "))
}

/// The status line's words over an object a press would pick.
const GOES_TO_OBJECT: &str = "goes to the object";

/// A press at `from` led to `to` in ten steps, a frame each, and let go
/// there, `modifiers` held; then a few frames.
fn press_drag(h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2, m: egui::Modifiers) {
    h.event(egui::Event::ModifiersChanged(m));
    h.hover_at(from);
    h.run_steps(1);
    press(h, from, true, m);
    h.run_steps(1);
    for k in 1..=10 {
        h.hover_at(from + (to - from) * (k as f32 / 10.0));
        h.run_steps(1);
    }
    press(h, to, false, m);
    h.run_steps(3);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(2);
}

/// Undo, from the keyboard.
fn undo_key(h: &mut Harness<'_, Moonglow>) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(3);
}

/// With a tile or a group in hand, the pointer over a placeable promises
/// nothing (no ghost, no cursor, a status line that names the brush and
/// says the press goes to the object); a click on it selects it and
/// changes no tile, adding no step; a drag from it moves it and leaves
/// the tiles alone, one step that Undo takes back; the brush stays chosen
/// throughout. Pictures of the hover, the click and the drag in
/// `target/test-output/brush-press/`.
#[test]
fn a_press_on_an_object_picks_it_with_a_tile_or_group_in_hand() {
    each_hand(press_on_an_object_picks_it);
}

fn press_on_an_object_picks_it(hand: Hand) {
    use glam::Vec3;
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area, in_hand)) = brush_chest_harness("brush-press", hand) else { return };
    let shots = shot_dir("brush-press");
    let shot = |h: &mut Harness<'_, Moonglow>, what: &str| {
        if let Some(ref shots) = shots {
            let path = shots.join(format!("{}-{what}.png", hand.name()));
            h.render().unwrap().save(path).unwrap();
        }
    };
    let list = tile_list(&mut h, area);
    let chest = chest_at(&h, area, 0);
    // (Aimed at the chest's middle, a little above its foot.)
    let on_chest = screen(&h, area, chest + Vec3::Z * 0.3);
    assert!(h.state().area_views[&area].pick(on_chest).is_some(), "set-up: on it");
    h.hover_at(on_chest);
    h.run_steps(4);
    shot(&mut h, "hover");
    let ghost = h.state().area_views[&area].tile_preview.len();
    let cursor = h.state().area_views[&area].brush_cursor.len();
    let status = status_line(&h, GOES_TO_OBJECT);
    click_with(&mut h, on_chest, egui::Modifiers::NONE);
    shot(&mut h, "click");
    let clicked_tiles = tile_list(&mut h, area);
    let clicked_selection = h.state().area_views[&area].selection.clone();
    let clicked_undo = undo_label(&h);
    let to = screen(&h, area, Vec3::new(25.0, 15.0, 0.0));
    press_drag(&mut h, on_chest, to, egui::Modifiers::NONE);
    shot(&mut h, "drag");
    let moved = chest_at(&h, area, 0);
    eprintln!(
        "{hand:?} hover: ghost {ghost}, cursor {cursor}, status {status:?}; click: selection \
         {clicked_selection:?}, undo {clicked_undo:?}; drag: {chest} to {moved}, undo {:?}",
        undo_label(&h)
    );
    assert_eq!(ghost, 0, "{hand:?}: no tile ghost over the chest");
    assert_eq!(cursor, 0, "{hand:?}: no brush cursor over the chest");
    let status = status.unwrap_or_else(|| panic!("{hand:?}: the status line says it"));
    let named = format!("In hand: {}", in_hand.picture);
    assert!(status.starts_with(&named), "{hand:?}: names the brush: {status}");
    assert_eq!(status.contains("Exact Tile"), hand.exact(), "{hand:?}: {status}");
    assert_eq!(clicked_tiles, list, "{hand:?}: a click on the chest changes no tile");
    assert_eq!(clicked_selection, [(Placeable, 0)], "{hand:?}: a click selects it");
    assert_eq!(clicked_undo.as_deref(), Some("Setup"), "{hand:?}: a click adds no step");
    assert_eq!(tile_list(&mut h, area), list, "{hand:?}: a drag from it changes no tile");
    assert!((moved - Vec3::new(25.0, 15.0, moved.z)).length() < 0.6, "{hand:?} moved: {moved}");
    assert_eq!(undo_label(&h).as_deref(), Some("Move"));
    assert!(h.state().palette.tile_brush.is_some(), "{hand:?}: the brush still chosen");
    undo_key(&mut h);
    assert!((chest_at(&h, area, 0) - chest).length() < 1e-3, "{hand:?}: Undo puts it back");
    assert_eq!(undo_label(&h).as_deref(), Some("Setup"));
}

/// With a tile or a group in hand, a press on bare ground places as ever
/// (the plain tile with its neighbors fitted to it); a drag begun on the
/// ground and led over a placeable stays the brush's (a tile brush paints
/// every tile it passes, the chest's too; a group's drag places nothing)
/// and moves nothing. Undo after a placement, a drag of a chest and
/// another placement goes back in order.
#[test]
fn a_press_on_ground_places_and_a_stroke_from_it_stays_the_brush_s() {
    each_hand(press_on_ground_places);
}

fn press_on_ground_places(hand: Hand) {
    use glam::Vec3;
    let Some((mut h, area, in_hand)) = brush_chest_harness("brush-ground", hand) else { return };
    let list = tile_list(&mut h, area);
    let chest = chest_at(&h, area, 0);
    // A click on bare ground, tile (2, 2).
    let ground = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    assert!(h.state().area_views[&area].pick(ground).is_none(), "set-up: bare ground");
    click_with(&mut h, ground, egui::Modifiers::NONE);
    let changed = tiles_changed(&list, &tile_list(&mut h, area));
    assert!(changed.contains(&10), "{hand:?}: placed in the tile clicked: {changed:?}");
    if hand == Hand::PlainTile {
        assert!(changed.len() > 1, "the plain tile's neighbors fitted to it: {changed:?}");
    }
    assert_eq!(undo_label(&h), Some(in_hand.step.clone()), "{hand:?}");
    let placed = tile_list(&mut h, area);
    // Begun on the ground west of the chest, led over it and on east.
    let from = screen(&h, area, Vec3::new(5.0, 15.0, 0.0));
    let to = screen(&h, area, Vec3::new(25.0, 15.0, 0.0));
    press_drag(&mut h, from, to, egui::Modifiers::NONE);
    let now = tile_list(&mut h, area);
    if hand.group() {
        assert_eq!(now, placed, "{hand:?}: a drag places nothing");
        assert_eq!(undo_label(&h), Some(in_hand.step.clone()), "{hand:?}: no step");
    } else {
        let changed = tiles_changed(&placed, &now);
        for i in [4, 5, 6] {
            assert!(changed.contains(&i), "{hand:?}: tile {i} painted: {changed:?}");
        }
    }
    assert_eq!(chest_at(&h, area, 0), chest, "{hand:?}: the chest not moved");
    assert!(h.state().area_views[&area].selection.is_empty(), "{hand:?}: nothing selected");
    let after_first = tile_list(&mut h, area);
    // Another chest (in tile (3, 0), which nothing here passes: the one
    // painted over may stand in the wall's ground) dragged, then a
    // placement on row 3.
    put_chests(&mut h, area, &[Vec3::new(35.0, 5.0, 0.0)]);
    let other = chest_at(&h, area, 1);
    let on_chest = screen(&h, area, other + Vec3::Z * 0.3);
    let to = screen(&h, area, Vec3::new(35.0, 25.0, 0.0));
    press_drag(&mut h, on_chest, to, Default::default());
    let moved = chest_at(&h, area, 1);
    let near = (moved.truncate() - glam::Vec2::new(35.0, 25.0)).length() < 0.6;
    assert!(near, "{hand:?} moved: {moved}");
    let at = screen(&h, area, Vec3::new(5.0, 35.0, 0.0));
    click_with(&mut h, at, egui::Modifiers::NONE);
    assert!(tiles_changed(&after_first, &tile_list(&mut h, area)).contains(&12), "{hand:?}");
    // Undo: the placement, the move, then the rest.
    undo_key(&mut h);
    assert_eq!(tile_list(&mut h, area), after_first, "{hand:?}: the placement undone");
    assert!((chest_at(&h, area, 1) - moved).length() < 1e-3);
    undo_key(&mut h);
    assert!((chest_at(&h, area, 1) - other).length() < 1e-3, "{hand:?}: the move undone");
    assert_eq!(tile_list(&mut h, area), after_first);
    // (The second chest's Setup too.)
    for _ in 0..8 {
        if tile_list(&mut h, area) == list {
            break;
        }
        undo_key(&mut h);
    }
    assert_eq!(tile_list(&mut h, area), list, "{hand:?}: all undone");
    assert_eq!(chest_at(&h, area, 0), chest);
}

/// The ray from the camera through a point of the area's view, as the
/// view casts it (`AreaView::ray`).
fn ray_through(h: &Harness<'_, Moonglow>, area: ResRef, pos: egui::Pos2) -> mg_area::pick::Ray {
    let view = &h.state().area_views[&area];
    let camera = view.camera().expect("a camera");
    let r = view.rect;
    let aspect = (r.width() / r.height().max(1.0)).max(1e-3);
    let at = glam::Vec2::new((pos.x - r.min.x) / r.width(), (pos.y - r.min.y) / r.height());
    mg_area::pick::Ray::from_screen(&camera, aspect, at)
}

/// With a tile or a group in hand, a press over a placeable no press
/// could pick places as ever: one of a kind hidden (Placeables off), one
/// locked, and one behind a tile (the tile's ground nearer the eye under
/// the pointer). In object mode a click there does pick the chest behind
/// the tile (`AreaView::pick` weighs objects alone): only the brush's
/// press looks at what is seen.
#[test]
fn hidden_locked_and_hidden_behind_objects_take_no_press() {
    each_hand(not_pickable_objects_take_no_press);
}

fn not_pickable_objects_take_no_press(hand: Hand) {
    use glam::Vec3;
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area, _)) = brush_chest_harness("brush-not-pickable", hand) else { return };
    let git = ResKey::new(area, ResType::GIT);
    let chest = chest_at(&h, area, 0);
    let on_chest = screen(&h, area, chest + Vec3::Z * 0.3);
    let list = tile_list(&mut h, area);
    let placed = |h: &mut Harness<'_, Moonglow>| tiles_changed(&list, &tile_list(h, area));
    // Placeables hidden.
    h.state_mut().area_views.get_mut(&area).unwrap().show[Placeable.index()] = false;
    h.run_steps(2);
    click_with(&mut h, on_chest, egui::Modifiers::NONE);
    assert!(placed(&mut h).contains(&5), "{hand:?} hidden: placed there");
    assert!(h.state().area_views[&area].selection.is_empty());
    undo_key(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().show[Placeable.index()] = true;
    // Locked.
    let lock = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("Placeable List", 0),
        label: mg_area::LOCKED.into(),
        value: Some(mg_gff::Value::Byte(1)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Lock", vec![lock])));
    h.run_steps(3);
    click_with(&mut h, on_chest, egui::Modifiers::NONE);
    assert!(placed(&mut h).contains(&5), "{hand:?} locked: placed there");
    assert!(h.state().area_views[&area].selection.is_empty());
    undo_key(&mut h);
    undo_key(&mut h);
    // Behind a tile: the three tiles south-west of it a step up, seen low
    // from the south-west (higher, the ray would pass under their
    // walkmesh, a raised tile having no cliff face).
    let raise = [0, 1, 4]
        .map(|i| mg_edit::Edit::SetField {
            key: ResKey::new(area, ResType::ARE),
            path: mg_edit::GffPath::root().item("Tile_List", i),
            label: "Tile_Height".into(),
            value: Some(mg_gff::Value::Int(1)),
        })
        .to_vec();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Raise", raise)));
    h.run_steps(3);
    settle(&mut h);
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target = chest;
        // (Not straight along the tiles' diagonal, which their ground's
        // faces are split along: a ray down it met the raised tile's
        // corner or passed by it, as the view's height made it.)
        (o.distance, o.pitch, o.yaw) = (45.0, 0.3, (-130f32).to_radians());
    }
    h.run_steps(5);
    let behind = screen(&h, area, chest + Vec3::Z * 0.3);
    let ground = {
        let game = h.state().game.as_deref().unwrap();
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        mg_area::walk::Ground::new(game, model)
    };
    let ray = ray_through(&h, area, behind);
    let hit = ground.hit(&ray).expect("set-up: the ray meets a raised tile");
    assert!(
        (hit - ray.origin).length() < (chest - ray.origin).length() - 1.0,
        "set-up: the raised tile's ground ({hit}) is nearer than the chest"
    );
    assert!(h.state().area_views[&area].pick(behind).is_some(), "pick sees the chest behind it");
    let before = tile_list(&mut h, area);
    click_with(&mut h, behind, egui::Modifiers::NONE);
    assert!(h.state().area_views[&area].selection.is_empty(), "{hand:?} behind: not picked");
    assert_ne!(tile_list(&mut h, area), before, "{hand:?}: placed on the tile seen");
    assert_eq!(chest_at(&h, area, 0), chest);
}

/// With a tile or a group in hand, what is not a plain press on an object
/// is as before: Ctrl + drag and Alt + drag from it move the view and
/// change nothing; Ctrl + click on it toggles it in the selection, as in
/// object mode (the owner's answer of 2026-11-12); a right click on it
/// turns the tile or group a quarter (the next placed is turned) and
/// selects nothing; Escape over it puts the brush down.
#[test]
fn camera_presses_right_click_and_escape_stay_with_a_tile_or_group_in_hand() {
    each_hand(camera_right_click_and_escape);
}

fn camera_right_click_and_escape(hand: Hand) {
    use glam::Vec3;
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area, _)) = brush_chest_harness("brush-unchanged", hand) else { return };
    let list = tile_list(&mut h, area);
    let chest = chest_at(&h, area, 0);
    let on_chest = screen(&h, area, chest + Vec3::Z * 0.3);
    let to = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    for m in [egui::Modifiers::COMMAND, egui::Modifiers::ALT] {
        let orbit = h.state().area_views[&area].orbit.unwrap();
        press_drag(&mut h, on_chest, to, m);
        let now = h.state().area_views[&area].orbit.unwrap();
        assert!((now.target - orbit.target).length() > 1.0, "{hand:?} {m:?} + drag: the view");
        assert_eq!(tile_list(&mut h, area), list, "{hand:?} {m:?} + drag: no tile changed");
        assert_eq!(chest_at(&h, area, 0), chest, "{hand:?} {m:?} + drag: the chest stays");
        assert_eq!(undo_label(&h).as_deref(), Some("Setup"));
        h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(orbit);
        h.run_steps(3);
    }
    click_with(&mut h, on_chest, egui::Modifiers::COMMAND);
    assert_eq!(h.state().area_views[&area].selection, [(Placeable, 0)], "{hand:?}: Ctrl + click");
    // (Past a double click's time: a double click keeps the object
    // selected, to show it in the Properties panel, ruling Q1.)
    let apart = h.ctx.options(|o| o.input_options.max_double_click_delay);
    let clicked = h.ctx.input(|i| i.time);
    while h.ctx.input(|i| i.time) - clicked <= apart {
        h.step();
    }
    click_with(&mut h, on_chest, egui::Modifiers::COMMAND);
    assert!(h.state().area_views[&area].selection.is_empty(), "{hand:?}: Ctrl + click again");
    assert_eq!(tile_list(&mut h, area), list);
    assert_eq!(undo_label(&h).as_deref(), Some("Setup"));
    // A right click on the chest: turned, nothing selected. (What the
    // tile clicked is turned to without it first, then undone.)
    let turn = |h: &mut Harness<'_, Moonglow>| tile_list(h, area)[10].integer("Tile_Orientation");
    click_with(&mut h, to, egui::Modifiers::NONE);
    let unturned = turn(&mut h).unwrap_or(0);
    undo_key(&mut h);
    h.hover_at(on_chest);
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: on_chest,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        });
    }
    h.run_steps(3);
    assert!(h.state().area_views[&area].selection.is_empty(), "{hand:?}: a right click");
    click_with(&mut h, to, egui::Modifiers::NONE);
    let turned = turn(&mut h).unwrap_or(0);
    assert_ne!(turned, unturned, "{hand:?}: placed turned");
    // Escape over the chest: the brush put down.
    h.hover_at(on_chest);
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(h.state().palette.tile_brush.is_none(), "{hand:?}: Escape puts the brush down");
}

/// With a tile or a group in hand, its Gallery picture dropped on a
/// placeable places it there, as ever (`drop_tile`).
#[test]
fn a_tile_or_group_picture_dropped_on_an_object_places_it() {
    each_hand(picture_dropped_on_an_object);
}

fn picture_dropped_on_an_object(hand: Hand) {
    use glam::Vec3;
    let Some((mut h, area, in_hand)) = brush_chest_harness("brush-drop", hand) else { return };
    let list = tile_list(&mut h, area);
    let chest = chest_at(&h, area, 0);
    let from = h.get_all_by_label(&in_hand.picture).next().expect("its picture").rect().center();
    let to = screen(&h, area, chest + Vec3::Z * 0.3);
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    for k in 1..=10 {
        h.hover_at(from + (to - from) * (k as f32 / 10.0));
        h.run_steps(1);
    }
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let changed = tiles_changed(&list, &tile_list(&mut h, area));
    assert!(changed.contains(&5), "{hand:?}: placed under the chest: {changed:?}");
    assert_eq!(chest_at(&h, area, 0), chest);
}

/// With a tile or a group in hand: several selected, a drag from one
/// moves them all; Shift + drag from one moves it as in object mode
/// (Shift's rectangle is a stroke's, begun on the ground); the
/// selection's turn ring, led, turns it and places nothing.
#[test]
fn several_selected_move_and_the_selection_s_handles_are_its() {
    each_hand(several_and_handles);
}

fn several_and_handles(hand: Hand) {
    use glam::Vec3;
    use mg_area::ObjectKind::Placeable;
    let Some((mut h, area, _)) = brush_chest_harness("brush-several", hand) else { return };
    put_chests(&mut h, area, &[Vec3::new(15.0, 35.0, 0.0)]);
    let list = tile_list(&mut h, area);
    let (a0, b0) = (chest_at(&h, area, 0), chest_at(&h, area, 1));
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(Placeable, 0), (Placeable, 1)];
    h.run_steps(3);
    let on_a = screen(&h, area, a0 + Vec3::Z * 0.3);
    let to = screen(&h, area, Vec3::new(25.0, 15.0, 0.0));
    press_drag(&mut h, on_a, to, Default::default());
    let (a1, b1) = (chest_at(&h, area, 0), chest_at(&h, area, 1));
    assert!(((a1 - a0) - (b1 - b0)).truncate().length() < 0.05, "{hand:?}: {a1} {b1}");
    assert!((a1 - a0).truncate().length() > 9.0, "{hand:?} moved: {a0} to {a1}");
    assert_eq!(tile_list(&mut h, area), list);
    // Shift + drag from one: it alone moves (as in object mode).
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(Placeable, 0)];
    h.run_steps(3);
    let on_a = screen(&h, area, a1 + Vec3::Z * 0.3);
    let to = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    press_drag(&mut h, on_a, to, egui::Modifiers::SHIFT);
    let a2 = chest_at(&h, area, 0);
    assert!((a2.truncate() - glam::Vec2::new(25.0, 25.0)).length() < 0.6, "{hand:?}: {a2}");
    assert_eq!(tile_list(&mut h, area), list, "{hand:?}: Shift + drag places nothing");
    // The turn ring, led a quarter round.
    let radius = h.state().area_views[&area].handle_radius_at(a2).unwrap();
    let ring = |a: f32| a2 + Vec3::new(a.cos(), a.sin(), 0.0) * radius;
    let from = screen(&h, area, ring(0.0));
    h.hover_at(from);
    h.run_steps(2);
    if hand == Hand::ExactTile
        && let Some(shots) = shot_dir("brush-press")
    {
        let shot = h.render().unwrap();
        shot.save(shots.join("handles.png")).unwrap();
    }
    press(&h, from, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for k in 1..=8 {
        h.hover_at(screen(&h, area, ring(std::f32::consts::FRAC_PI_2 * k as f32 / 8.0)));
        h.run_steps(1);
    }
    press(&h, screen(&h, area, ring(std::f32::consts::FRAC_PI_2)), false, Default::default());
    h.run_steps(3);
    assert_eq!(undo_label(&h).as_deref(), Some("Rotate"), "{hand:?}: the ring turned it");
    assert_eq!(tile_list(&mut h, area), list, "{hand:?}: the ring places nothing");
}

/// A read-only area with a tile or a group in hand: a press on its chest
/// selects it, a drag moves nothing and nothing is placed.
#[test]
fn a_read_only_area_selects_and_changes_nothing_with_a_tile_or_group_in_hand() {
    each_hand(read_only);
}

fn read_only(hand: Hand) {
    use glam::Vec3;
    use mg_area::ObjectKind::Placeable;
    let name = format!("brush-read-only-{}", hand.name());
    let Some((mut h, area)) = read_only_area_harness(&name) else { return };
    choose_hand(&mut h, hand);
    h.hover_at(egui::pos2(960.0, 610.0));
    h.run_steps(3);
    let list = tile_list(&mut h, area);
    let chest = chest_at(&h, area, 0);
    let on_chest = screen(&h, area, chest + Vec3::Z * 0.3);
    click_with(&mut h, on_chest, egui::Modifiers::NONE);
    assert_eq!(h.state().area_views[&area].selection, [(Placeable, 0)], "{hand:?}");
    let to = screen(&h, area, Vec3::new(25.0, 25.0, 0.0));
    press_drag(&mut h, on_chest, to, Default::default());
    assert_eq!(chest_at(&h, area, 0), chest, "{hand:?}");
    assert_eq!(tile_list(&mut h, area), list, "{hand:?}");
}

/// The first group's name in Rural's tiles palette.
fn first_group_name(h: &Harness<'_, Moonglow>) -> String {
    use mg_tiles::TileIndex;
    let game = h.state().game.as_deref().unwrap();
    let ttr01 = ResRef::from_str("ttr01").unwrap();
    let set = mg_area::tileset(game, ttr01).unwrap();
    let index = TileIndex::new(&set);
    let palette = mg_area::terrain::TilesetPalette::read(game, ttr01, &set, &index);
    let brushes = palette.brushes();
    let group = brushes.iter().find(|(_, b)| matches!(b, mg_area::terrain::Brush::Group(_)));
    group.expect("Rural has groups").0.to_string()
}

/// What the painting brushes (and Select Tiles and Paint, to compare) do
/// with a click on a placeable and a press-drag from it to the next tile
/// north-east: the tiles changed, what is selected, where the chest is
/// and the step added. They take every press (the owner's answer of
/// 2026-11-12: the tile and group brushes pick the object, these stay
/// as they are). The table is printed.
#[test]
fn other_brushes_on_an_object_today() {
    use glam::Vec3;
    let modes = [
        "Terrain (Water)",
        "Raise/Lower",
        "Eraser",
        "Refine Tile",
        "Crosser (Road)",
        "Next Tile Appearance",
        "Previous Tile Appearance",
        "Rotate Tile",
        "Select Tiles",
        "Paint (placeables)",
    ];
    let mut table = Vec::new();
    for mode in modes {
        let Some((mut h, area)) = area_harness("other-brushes") else { return };
        put_chests(&mut h, area, &[Vec3::new(15.0, 15.0, 0.0)]);
        match mode {
            "Terrain (Water)" => choose_tile_brush(&mut h, "Water"),
            "Crosser (Road)" => choose_tile_brush(&mut h, "Road"),
            "Select Tiles" => {
                area_click(&mut h, "Select Tiles");
                h.run_steps(2);
            }
            "Paint (placeables)" => {
                let shrub = ResKey::parse("plc_shrub", ResType::UTP).unwrap();
                let app = h.state_mut();
                app.palette.tiles = false;
                app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
                app.palette.selected = Some(shrub);
                app.palette.chosen = vec![shrub];
                app.paint = true;
                h.run_steps(2);
            }
            label => choose_tile_brush(&mut h, label),
        }
        h.hover_at(egui::pos2(960.0, 610.0));
        h.run_steps(3);
        let list = tile_list(&mut h, area);
        let count = |h: &mut Harness<'_, Moonglow>| {
            let ws = h.state_mut().ws.as_mut().unwrap();
            let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
            git.root.list("Placeable List").map_or(0, |l| l.len())
        };
        let chest = chest_at(&h, area, 0);
        let on_chest = screen(&h, area, chest + Vec3::Z * 0.3);
        let changed = |h: &mut Harness<'_, Moonglow>| -> Vec<usize> {
            let now = tile_list(h, area);
            (0..now.len()).filter(|i| now[*i] != list[*i]).collect()
        };
        let outcome = |h: &mut Harness<'_, Moonglow>| {
            let moved = (chest_at(h, area, 0) - chest).truncate().length() > 0.5;
            // (How many the placeable brush lays is its own chance: some
            // or none is what is pinned.)
            let added = if count(h) > 1 { "some" } else { "none" };
            // (Which tiles besides the chest's a brush changes is a
            // variant's chance (one may come out as it was) and where a
            // drag's steps fall: whether the chest's is among them is what
            // is pinned.)
            let changed = changed(h);
            let tiles = match (changed.contains(&5), changed.len()) {
                (_, 0) => "none",
                (true, _) => "the chest's among them",
                (false, _) => "others",
            };
            format!(
                "tiles {tiles}, selected {}, chest {}, placeables added {added}, step {:?}",
                !h.state().area_views[&area].selection.is_empty(),
                if moved { "moved" } else { "stays" },
                undo_label(h).filter(|l| l != "Setup")
            )
        };
        click_with(&mut h, on_chest, egui::Modifiers::NONE);
        // (The Eraser on a tile with nothing to erase chooses its tile
        // again among those that fit: about one click in 20 comes out as
        // the tile there, changing nothing. Each click chooses afresh.)
        for _ in 0..5 {
            if mode != "Eraser" || !changed(&mut h).is_empty() {
                break;
            }
            click_with(&mut h, on_chest, egui::Modifiers::NONE);
        }
        let click = outcome(&mut h);
        while undo_label(&h).is_some_and(|l| l != "Setup") {
            h.state_mut().ws.as_mut().unwrap().undo().unwrap();
            h.run_steps(3);
        }
        h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
        h.run_steps(2);
        // (Where the chest and the drag's end are on the screen, taken
        // again once the window's own work is done before each drag: the
        // view's camera or the chest's place, settled late on a busy
        // machine, would have every drag start beside the chest.)
        let ends = |h: &mut Harness<'_, Moonglow>| {
            settle(h);
            let on = screen(h, area, chest_at(h, area, 0) + Vec3::Z * 0.3);
            (on, screen(h, area, Vec3::new(25.0, 25.0, 0.0)))
        };
        let (on, to) = ends(&mut h);
        press_drag(&mut h, on, to, egui::Modifiers::NONE);
        // (So may the Eraser's drag choose the chest's tile as it was:
        // undone and dragged again.)
        let mut tries = vec![changed(&mut h)];
        for _ in 0..5 {
            if mode != "Eraser" || changed(&mut h).contains(&5) {
                break;
            }
            while undo_label(&h).is_some_and(|l| l != "Setup") {
                h.state_mut().ws.as_mut().unwrap().undo().unwrap();
                h.run_steps(3);
            }
            let (on, to) = ends(&mut h);
            press_drag(&mut h, on, to, egui::Modifiers::NONE);
            tries.push(changed(&mut h));
        }
        if mode == "Eraser" && !changed(&mut h).contains(&5) {
            // (Said when it fails: the tiles each drag changed.)
            eprintln!("Eraser drags from the chest's tile 5, the tiles each changed: {tries:?}");
        }
        let drag = outcome(&mut h);
        table.push(format!("{mode} | click: {click} | press-drag: {drag}"));
    }
    eprintln!("{}", table.join("\n"));
    let pinned: &[&str] = &[
        "Terrain (Water) | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Paint Water\") | press-drag: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Paint Water\")",
        "Raise/Lower | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Raise terrain\") | press-drag: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Raise terrain\")",
        "Eraser | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Erase tile\") | press-drag: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Erase tile\")",
        "Refine Tile | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Refine tile\") | press-drag: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Refine tiles\")",
        "Crosser (Road) | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Paint Road\") | press-drag: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Paint Road\")",
        "Next Tile Appearance | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Next tile appearance\") | press-drag: tiles none, selected false, chest stays, placeables added none, step None",
        "Previous Tile Appearance | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Previous tile appearance\") | press-drag: tiles none, selected false, chest stays, placeables added none, step None",
        "Rotate Tile | click: tiles the chest's among them, selected false, chest stays, placeables added none, step Some(\"Rotate tile\") | press-drag: tiles none, selected false, chest stays, placeables added none, step None",
        "Select Tiles | click: tiles none, selected true, chest stays, placeables added none, step None | press-drag: tiles none, selected true, chest moved, placeables added none, step Some(\"Move\")",
        "Paint (placeables) | click: tiles none, selected false, chest stays, placeables added some, step Some(\"Paint Placeables\") | press-drag: tiles none, selected false, chest stays, placeables added some, step Some(\"Paint Placeables\")",
    ];
    assert_eq!(table, pinned, "what the other brushes do on an object, as pinned");
}

/// A terrain brush's preview of water (Rural's shiny water, drawn by the
/// game's `fswater` with the Shaders switch on, after the framebuffer's
/// copy) draws its water as the laid tiles do, see-through: over the
/// pixels laying it changes from the grass (the brush's square outline
/// left out), the preview's colour fitted to the laid picture's is near
/// its whole (0.93 to 0.96 when it was pictured: the preview is 0.85
/// opaque, over the dark of the tiles it hides). Moonglow's own water
/// drawn in its place, as while the game's programs are being made, was
/// 1.11 of it.
/// With the game's shaders and with Moonglow's own. Pictures
/// `grass.png`, `preview.png` and `laid.png` in the test's scratch folder
/// (`ui-brush-water-on`, `-off`).
#[test]
fn a_water_brush_s_preview_draws_its_water_as_laid() {
    let mut wrong = Vec::new();
    for shaders in [false, true] {
        with_game_shaders(shaders, || {
            if let Some(w) = a_water_brush_s_preview_draws_its_water_as_laid_in() {
                wrong.push(w);
            }
        });
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

fn a_water_brush_s_preview_draws_its_water_as_laid_in() -> Option<String> {
    use glam::Vec3;
    let on = chosen_game_shaders();
    let name = if on { "ui-brush-water-on" } else { "ui-brush-water-off" };
    let (mut h, area) = area_harness(name)?;
    let dir = mg_testkit::scratch_dir(name);
    game_shaders_ready(&mut h);
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(3);
    h.get_by_label("Water").click();
    h.run_steps(2);
    // (The game's programs made and the textures read for the picture,
    // and it drawn again with them.)
    let picture = |h: &mut Harness<'_, Moonglow>| {
        settle(h);
        h.run_steps(3);
        let rect = h.state().area_views[&area].rect;
        let img = h.render().expect("render");
        let ppp = h.ctx.pixels_per_point();
        let (x, y) = ((rect.min.x * ppp) as u32, (rect.min.y * ppp) as u32);
        let (w, hh) = ((rect.width() * ppp) as u32, (rect.height() * ppp) as u32);
        image::imageops::crop_imm(&img, x, y, w.min(img.width() - x), hh.min(img.height() - y))
            .to_image()
    };
    let off_view = egui::pos2(5.0, 5.0);
    h.hover_at(off_view);
    let grass = picture(&mut h);
    let at = screen(&h, area, Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(at);
    let preview = picture(&mut h);
    assert!(!h.state().area_views[&area].tile_preview.is_empty(), "a preview");
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(3);
    h.hover_at(off_view);
    let laid = picture(&mut h);
    grass.save(dir.join("grass.png")).unwrap();
    preview.save(dir.join("preview.png")).unwrap();
    laid.save(dir.join("laid.png")).unwrap();
    let (mut along, mut whole, mut n) = (0.0f64, 0.0f64, 0);
    for (x, y, l) in laid.enumerate_pixels() {
        let (g, p) = (grass.get_pixel(x, y), preview.get_pixel(x, y));
        let far: u32 = (0..3).map(|i| u32::from(l[i].abs_diff(g[i]))).sum();
        // (The brush's square, green.)
        let outline = p[1] > p[0].saturating_add(40) && p[1] > p[2].saturating_add(40);
        if far < 60 || outline {
            continue;
        }
        n += 1;
        for i in 0..3 {
            along += f64::from(p[i]) * f64::from(l[i]);
            whole += f64::from(l[i]) * f64::from(l[i]);
        }
    }
    let share = along / whole.max(1.0);
    eprintln!("shaders {on}: over {n} pixels the preview is {share:.2} of the laid water");
    (n <= 2000 || !(0.85..=1.05).contains(&share))
        .then(|| format!("shaders {on}: {n} pixels, the preview {share:.2} of the laid water"))
}
