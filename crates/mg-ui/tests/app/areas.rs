//! Areas as a whole: their properties, several edited together, copies,
//! renames and variables.

use crate::common::*;

#[test]
fn minimap_exported_and_object_walkmeshes_shown() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-minimap");
    let path = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &path).unwrap();
    let png = dir.join("map.png");
    let dialogs = NoDialogs { save: vec![png.clone()], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.run();
    tree_row(&h, "CHESS").click_secondary();
    h.run();
    open_submenu(&mut h, "Export");
    h.get_by_label("Export Minimap…").click();
    h.run();
    let data = std::fs::read(&png).expect("the minimap is saved");
    assert_eq!(&data[1..4], b"PNG");

    // The area view draws placeables' and doors' walkmeshes when asked.
    let area = ResRef::from_str("chess").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    h.run();
    // (The two in the header's Walkmesh popover.)
    area_click(&mut h, "Object Walkmeshes");
    assert!(h.state().area_views[&area].object_walkmesh);
    assert!(!h.state().area_views[&area].walkmesh);
    // The wide row's Walkmesh split button (BR91): its arrow hangs the two
    // to choose from; a click on its switch hides what is shown.
    h.set_size(egui::vec2(3000.0, 800.0));
    h.run_steps(4);
    h.get_by_label("Area header").get_by_label("Walkmesh").click();
    h.run_steps(3);
    h.get_by_label("Ground Walkmesh");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    area_click(&mut h, "Show Walkmesh");
    h.run_steps(2);
    assert!(!h.state().area_views[&area].object_walkmesh);
    // Chosen under its arrow.
    area_click(&mut h, "Ground Walkmesh");
    h.run_steps(3);
    assert!(h.state().area_views[&area].walkmesh, "chosen under its arrow");
}

/// El Grillo's asks: several areas' minimaps exported at once (each
/// `NAME.png` in a folder chosen, asked before writing over them), and
/// minimaps with their map notes marked as the game's map marks them (the
/// menus' … with Map Notes…): Chess's board and a copy of it,
/// with a waypoint's map note added and not yet saved.
#[test]
fn minimaps_are_exported_together_and_with_their_map_notes() {
    use mg_gff::Value;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-minimaps");
    let path = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &path).unwrap();
    // A copy of the board.
    let mut m = mg_module::Module::open(&path).unwrap();
    let chess = ResRef::from_str("chess").unwrap();
    let copy = ResRef::from_str("chess2").unwrap();
    for t in [ResType::ARE, ResType::GIT, ResType::GIC] {
        let data = m.get(&ResKey::new(chess, t)).unwrap().to_vec();
        m.set(ResKey::new(copy, t), data);
    }
    m.save().unwrap();
    let mut app = game_app_with(&root, None, NoDialogs::default());
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.run();
    // A map note on the board, not saved: an edit of its GIT.
    let git_key = ResKey::new(chess, ResType::GIT);
    let mut git = h.state_mut().ws.as_mut().unwrap().doc(&git_key).unwrap().clone();
    let mut w = mg_module::instances::walk_waypoint(b"MG_NOTE", [15.0, 25.0, 0.0]);
    w.set("HasMapNote", Value::Byte(1));
    w.set("MapNoteEnabled", Value::Byte(1));
    let mut list = match git.root.get("WaypointList") {
        Some(Value::List(l)) => l.clone(),
        _ => Vec::new(),
    };
    list.push(w);
    git.root.set("WaypointList", Value::List(list));
    let set = mg_edit::Edit::SetResource { key: git_key, data: Some(git.to_bytes().unwrap()) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Note", vec![set])));
    h.run_steps(3);
    let drawn = |h: &Harness<'_, Moonglow>, area: ResRef, notes: bool| {
        let app = h.state();
        let ws = app.ws.as_ref().unwrap();
        let doc = |t| ws.module.gff(&ResKey::new(area, t)).unwrap().unwrap();
        let are = doc(ResType::ARE);
        let git = if area == chess { git.clone() } else { doc(ResType::GIT) };
        let rm = &app.game.as_ref().unwrap().resman;
        let codepage = mg_core::Codepage::default();
        let d = mg_module::minimap::draw(rm, &are.root, notes.then_some(&git.root), None, codepage)
            .unwrap();
        mg_module::minimap::png(&d.image).unwrap()
    };

    // One area, with its map notes: the note, unsaved, marked.
    let png = dir.join("one.png");
    h.state_mut().dialogs = Box::new(NoDialogs { save: vec![png.clone()], ..Default::default() });
    tree_row(&h, "chess").click_secondary();
    h.run();
    open_submenu(&mut h, "Export");
    h.get_by_label("Export Minimap with Map Notes…").click();
    h.run();
    let one = std::fs::read(&png).expect("the minimap is saved");
    assert_eq!(one, drawn(&h, chess, true), "marked as mg_module draws it");
    assert_ne!(one, drawn(&h, chess, false), "the note marked");

    // Both areas chosen: Export Minimaps… into a folder.
    let folder = dir.join("maps");
    let into = |h: &mut Harness<'_, Moonglow>, item: &str| {
        h.state_mut().dialogs =
            Box::new(NoDialogs { folders: vec![folder.clone()], ..Default::default() });
        tree_row(h, "chess").click();
        h.run_steps(2);
        tree_row(h, "chess2").click_modifiers(egui::Modifiers::SHIFT);
        h.run_steps(2);
        h.get_by_label("chess2").click_secondary();
        h.run_steps(2);
        open_submenu(h, "Export");
        h.get_by_label(item).click();
        h.run_steps(3);
    };
    into(&mut h, "Export Minimaps with Map Notes…");
    assert!(h.state().dialog_export_ask.is_none(), "nothing to write over");
    let read = |name: &str| std::fs::read(folder.join(name)).unwrap();
    assert_eq!(read("chess.png"), one);
    assert_eq!(read("chess2.png"), drawn(&h, copy, true));
    // Again, without the notes: asked first, then written over.
    into(&mut h, "Export Minimaps…");
    let ask = h.state().dialog_export_ask.clone().expect("asked before writing over them");
    assert_eq!(ask.existing, ["chess.png", "chess2.png"]);
    h.get_by_label("Replace 2").click();
    h.run_steps(3);
    assert_eq!(read("chess.png"), drawn(&h, chess, false), "unmarked now");
    let said = h.state().log.entries.last().unwrap().1.clone();
    assert!(said.starts_with("Wrote 2 minimaps to "), "{said}");
    // Skip Those: the files there left as they are (the notes not drawn).
    into(&mut h, "Export Minimaps with Map Notes…");
    h.get_by_label("Skip Those").click();
    h.run_steps(3);
    assert_eq!(read("chess.png"), drawn(&h, chess, false), "left as it was");
    std::fs::remove_file(folder.join("chess2.png")).unwrap();
    into(&mut h, "Export Minimaps with Map Notes…");
    std::fs::write(folder.join("chess2.png"), b"late").unwrap();
    h.get_by_label("Skip Those").click();
    settle(&mut h);
    assert_eq!(read("chess2.png"), b"late");
    // Always do this: Options' choice, and not asked again (a builder's
    // ask: a question always given the same answer).
    use mg_ui::settings::FilesThere;
    assert_eq!(h.state().settings.files_there, FilesThere::Ask);
    into(&mut h, "Export Minimaps with Map Notes…");
    h.get_by_label("Always do this").click();
    h.run_steps(2);
    h.get_by_label("Replace 2").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.files_there, FilesThere::Replace);
    assert_eq!(read("chess.png"), one, "written over");
    into(&mut h, "Export Minimaps…");
    assert!(h.state().dialog_export_ask.is_none(), "not asked");
    assert_eq!(read("chess.png"), drawn(&h, chess, false), "written over without asking");
}

/// Area Properties › Visual: another area's lighting given to this one
/// (Copy From Area), and lighting kept under a name and given to another
/// area (Saved Lighting): dansen9191's ask.
#[test]
fn an_area_s_lighting_is_copied_and_kept_for_another() {
    use mg_module::new::{AreaSpec, add_area};
    let Some(mut h) = game_harness("lighting") else { return };
    let dir = mg_testkit::scratch_dir("ui-lighting-kept");
    h.state_mut().lighting_dir = Some(dir.clone());
    let first = ResRef::from_str("start").unwrap();
    let second = {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let spec = AreaSpec {
            name: "Second".into(),
            tileset: ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        let ws = app.ws.as_mut().unwrap();
        add_area(&mut ws.module, &game, &spec, &mut fastrand::Rng::with_seed(3)).unwrap()
    };
    let field = |h: &mut Harness<'_, Moonglow>, area: ResRef, label: &str| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.get(label).cloned()
    };
    // The first area's colors made its own.
    let set = |label: &str, v: mg_gff::Value| mg_edit::Edit::SetField {
        key: ResKey::new(first, ResType::ARE),
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(v),
    };
    let mut edits = vec![
        set("SunAmbientColor", mg_gff::Value::Dword(0x12_3456)),
        set("MoonFogColor", mg_gff::Value::Dword(0x00_0a0b)),
    ];
    // The first an exterior without tile lights (three tiles, all 0); the
    // second an interior with its own (every tile 9, 8, 7).
    let tiles = |h: &mut Harness<'_, Moonglow>, area: ResRef| -> Vec<mg_gff::Struct> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap();
        are.root.list("Tile_List").unwrap().to_vec()
    };
    let lit = |tiles: &[mg_gff::Struct], [a, b, c]: [i64; 3]| {
        tiles.iter().all(|t| {
            let l = |f: &str| t.integer(f);
            (l("Tile_MainLight1"), l("Tile_MainLight2"), l("Tile_SrcLight1"), l("Tile_SrcLight2"))
                == (Some(a), Some(b), Some(c), Some(c))
        })
    };
    let tile = |[a, b, c]: [u8; 3]| {
        let mut t = mg_gff::Struct::new(1);
        for (label, v) in [
            ("Tile_MainLight1", a),
            ("Tile_MainLight2", b),
            ("Tile_SrcLight1", c),
            ("Tile_SrcLight2", c),
        ] {
            t.set(label, mg_gff::Value::Byte(v));
        }
        t
    };
    edits.push(set("Tile_List", mg_gff::Value::List(vec![tile([0; 3]); 3])));
    let inside = tiles(&mut h, second).len();
    edits.push(mg_edit::Edit::SetField {
        key: ResKey::new(second, ResType::ARE),
        path: mg_edit::GffPath::root(),
        label: "Tile_List".into(),
        value: Some(mg_gff::Value::List(vec![tile([9, 8, 7]); inside])),
    });
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Own", edits)));
    h.run();
    assert!(lit(&tiles(&mut h, first), [0; 3]) && lit(&tiles(&mut h, second), [9, 8, 7]));
    assert_ne!(field(&mut h, second, "SunAmbientColor"), Some(mg_gff::Value::Dword(0x12_3456)));
    // In the second's Visual page: Copy From Area › the first. Its lights,
    // fog and sky; the interior's tile lights left as they are (the
    // owner's word: "It should leave the lights alone").
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(second)));
    h.run_steps(3);
    h.get_by_label("Visual").click();
    h.run_steps(2);
    h.get_by_label("Copy From Area").click();
    h.run_steps(2);
    h.get_all_by_label("start").last().unwrap().click();
    h.run_steps(3);
    assert_eq!(field(&mut h, second, "SunAmbientColor"), Some(mg_gff::Value::Dword(0x12_3456)));
    assert_eq!(field(&mut h, second, "MoonFogColor"), Some(mg_gff::Value::Dword(0x00_0a0b)));
    assert!(lit(&tiles(&mut h, second), [9, 8, 7]), "the interior's tile lights left alone");
    assert!(h.state().ws.as_ref().unwrap().can_undo().is_some_and(|u| u.starts_with("Visual")));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert_ne!(field(&mut h, second, "SunAmbientColor"), Some(mg_gff::Value::Dword(0x12_3456)));
    // The first's lighting kept as "Dusk", from its own page.
    close_tab(h.state_mut(), &Tab::AreaProperties(second));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(first)));
    h.run_steps(3);
    h.get_by_label("Visual").click();
    h.run_steps(2);
    h.get_by_label("Saved Lighting").click();
    h.run_steps(2);
    h.get_by_label("None saved yet");
    h.get_by_label("Save This Lighting…").click();
    h.run_steps(3);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("Dusk");
    h.run_steps(2);
    apart(&h, "Save").click();
    h.run_steps(2);
    assert_eq!(mg_ui::lighting::list(Some(&dir)), ["Dusk"]);
    // Given to the second: its colors are the first's.
    close_tab(h.state_mut(), &Tab::AreaProperties(first));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(second)));
    h.run_steps(3);
    h.get_by_label("Visual").click();
    h.run_steps(2);
    h.get_by_label("Saved Lighting").click();
    h.run_steps(2);
    h.get_by_label("Tiles' Lights Too");
    h.get_by_label("Dusk").click();
    h.run_steps(3);
    assert_eq!(field(&mut h, second, "SunAmbientColor"), Some(mg_gff::Value::Dword(0x12_3456)));
    assert!(lit(&tiles(&mut h, second), [9, 8, 7]), "unticked: the tile lights left alone");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Lighting Dusk"));
    // Asked for (ticked): the tiles' lights from the colors kept with it.
    h.get_by_label("Saved Lighting").click();
    h.run_steps(2);
    h.get_by_label("Tiles' Lights Too").click();
    h.run_steps(2);
    // (The menu closes with the click; the tick stays.)
    if h.query_by_label("Dusk").is_none() {
        h.get_by_label("Saved Lighting").click();
        h.run_steps(2);
    }
    let ticked = h.get_by_label("Tiles' Lights Too").accesskit_node().toggled();
    assert_eq!(ticked, Some(egui::accesskit::Toggled::True));
    h.get_by_label("Dusk").click();
    h.run_steps(3);
    assert!(lit(&tiles(&mut h, second), [0; 3]), "ticked: the first's tiles' colors");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert!(lit(&tiles(&mut h, second), [9, 8, 7]), "one step");

    // Renamed, deleted and put back, in the menu.
    let open_menu = |h: &mut Harness<'_, Moonglow>, sub: &str| {
        h.get_by_label("Saved Lighting").click();
        h.run_steps(2);
        h.get_by_label_contains(sub).hover();
        h.run_steps(3);
    };
    open_menu(&mut h, "Rename");
    h.get_all_by_label("Dusk").last().unwrap().click();
    h.run_steps(3);
    let input = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap();
    input.focus();
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text("Evening");
    h.run_steps(2);
    h.get_by_label("Rename").click();
    h.run_steps(2);
    assert_eq!(mg_ui::lighting::list(Some(&dir)), ["Evening"]);
    open_menu(&mut h, "Delete");
    h.get_all_by_label("Evening").last().unwrap().click();
    h.run_steps(2);
    assert!(mg_ui::lighting::list(Some(&dir)).is_empty());
    h.get_by_label("Saved Lighting").click();
    h.run_steps(2);
    h.get_by_label("Undo Delete 'Evening'").click();
    h.run_steps(2);
    assert_eq!(mg_ui::lighting::list(Some(&dir)), ["Evening"]);

    // Made a lighting scheme: a row of environment.2da, here a copy in the
    // module, open in the 2DA editor to be saved.
    open_menu(&mut h, "Make a Lighting Scheme");
    h.get_all_by_label_contains("Evening").last().unwrap().hover();
    h.run_steps(3);
    h.get_by_label("A Copy in the Module").click();
    h.run_steps(3);
    let table =
        h.state().tables.iter().find(|t| t.key.resref.as_str() == Some("environment")).unwrap();
    let (id, t) = (table.id, table.edit.table().clone());
    let row = t.len() - 1;
    assert_eq!(t.get(row, "LABEL"), Some("Evening"));
    assert_eq!(t.get(row, "STRREF"), None);
    assert_eq!(t.get(row, "MAIN1_COLOR1"), Some("0"), "the first's tiles' colors");
    assert_eq!(t.get(row, "SECONDARY_COLOR4"), Some("0"));
    assert_eq!(t.get(row, "LIGHT_AMB_RED"), Some("86"), "0x56, the red of 0x123456");
    assert!(table.edit.is_dirty(), "not saved until Save");
    assert!(mg_ui::table_view::save(h.state_mut(), id));
    let ws = h.state().ws.as_ref().unwrap();
    let key = ResKey::new(ResRef::from_str("environment").unwrap(), ResType::TWODA);
    let saved = mg_2da::TwoDa::parse(ws.module.get(&key).unwrap(), mg_core::Codepage::default());
    assert_eq!(saved.unwrap().get(row, "LABEL"), Some("Evening"));
}

/// The area's header's toggles toggle and its Area Properties opens the
/// area's properties. (It read Options' "Toolbar buttons" no more since
/// M4's U3, which U23 retired: its row yields by its width alone,
/// `area_view` and the header tests.)
#[test]
fn the_area_header_s_toggles_toggle() {
    let Some((mut h, area)) = area_ui_harness("area-icons-only") else { return };
    let shown = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].grid;
    let before = shown(&h);
    area_click(&mut h, "Grid");
    assert_ne!(shown(&h), before, "Grid toggled");
    area_click(&mut h, "Area Properties");
    assert!(h.state().dock.find_tab(&Tab::AreaProperties(area)).is_some());
}

#[test]
fn area_properties_edit_the_area() {
    let Some((mut h, area)) = area_ui_harness("area-props") else { return };
    let are = |h: &mut Harness<'_, Moonglow>| -> mg_gff::Struct {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.clone()
    };
    area_click(&mut h, "Area Properties");
    h.run_steps(2);
    assert!(h.state().dock.find_tab(&Tab::AreaProperties(area)).is_some());

    // Advanced: the tag.
    h.get_by_label("Advanced").click();
    h.run_steps(2);
    let tag = String::from_utf8_lossy(are(&mut h).string("Tag").unwrap()).into_owned();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value(&tag).find(is_input).expect("the tag field").click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value(&tag).find(is_input).unwrap().type_text("FIELD_TAG");
    h.run_steps(2);
    h.key_press(egui::Key::Tab);
    h.run_steps(2);
    assert_eq!(are(&mut h).string("Tag"), Some(&b"FIELD_TAG"[..]));
    // A shader flag past the three, the three kept.
    let flags = are(&mut h).integer("Flags").unwrap();
    h.get_by_label("8").click();
    h.run_steps(2);
    assert_eq!(are(&mut h).integer("Flags"), Some(flags | 8));

    // Visual: a lighting scheme sets the lighting and the tiles' lights in
    // one command.
    h.get_by_label("Visual").click();
    h.run_steps(2);
    let game_row = 2; // environment.2da ExteriorDark
    let name = {
        let game = h.state().game.as_deref().unwrap();
        let t = game.table("environment").unwrap();
        let strref = t.get(game_row, "STRREF").unwrap().trim().parse::<u32>().unwrap();
        game.string(mg_core::StrRef(strref)).unwrap()
    };
    h.get_by_label(&name).click();
    h.run_steps(3);
    let a = are(&mut h);
    assert_eq!(a.integer("LightingScheme"), Some(game_row as i64));
    assert_eq!(a.integer("SunAmbientColor"), Some(0x32_3A_3C), "ExteriorDark's 60, 58, 50");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Lighting Scheme"));
    // Always dark.
    click_in_sight(&mut h, "Always Dark");
    h.run_steps(2);
    let a = are(&mut h);
    assert_eq!((a.integer("DayNightCycle"), a.integer("IsNight")), (Some(0), Some(1)));
    if let Some(dir) = shot_dir("ui-area-props") {
        let img = h.render().expect("render");
        img.save(dir.join("visual.png")).unwrap();
    }
}

/// The Copy window's ResRef set to `resref`, and its Tag to the
/// original's (a builder keeping it: an area's copy is offered its ResRef).
fn keep_the_original_s_tag(h: &mut Harness<'_, Moonglow>, resref: &str) {
    let draft = h.state_mut().copy_as.as_mut().expect("the Copy window");
    draft.resref = resref.into();
    (draft.tag, draft.tag_follows) = (draft.original_tag.clone(), false);
}

/// An area's copy is tagged as its ResRef: the Tag follows the ResRef as
/// it is typed, until the Tag itself is changed (a builder's ask: the
/// copy kept the original's tag).
#[test]
fn an_area_s_copy_takes_its_resref_as_its_tag() {
    let Some((mut h, area)) = area_ui_harness("copy-area-resref-tag") else { return };
    let key = ResKey::new(area, ResType::ARE);
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    let draft = h.state().copy_as.clone().expect("the Copy window");
    assert_eq!(draft.tag.as_deref(), Some(draft.resref.as_str()), "the ResRef offered");
    // Typed in the ResRef (focused when the window opens).
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value(&draft.resref).find(is_input).expect("the ResRef field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value(&draft.resref).find(is_input).unwrap().type_text("field_two");
    h.run();
    assert_eq!(h.state().copy_as.as_ref().unwrap().tag.as_deref(), Some("field_two"));
    h.get_by_label("Create Copy").click();
    h.run_steps(3);
    let new = ResKey::new(ResRef::from_str("field_two").unwrap(), ResType::ARE);
    let ws = h.state_mut().ws.as_mut().unwrap();
    assert_eq!(ws.doc(&new).unwrap().root.string("Tag"), Some(&b"field_two"[..]));
    // A Tag typed is kept, the ResRef changed after it.
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    let draft = h.state().copy_as.clone().expect("the Copy window");
    let fields: Vec<_> = h.get_all_by_value(&draft.resref).filter(is_input).collect();
    assert_eq!(fields.len(), 2, "the ResRef and the Tag");
    fields[1].click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value(&draft.resref).filter(is_input).nth(1).unwrap().type_text("MARKET");
    h.run();
    h.state_mut().copy_as.as_mut().unwrap().resref = "field_three".into();
    h.run();
    h.get_by_label("Create Copy").click();
    h.run_steps(3);
    let new = ResKey::new(ResRef::from_str("field_three").unwrap(), ResType::ARE);
    let ws = h.state_mut().ws.as_mut().unwrap();
    assert_eq!(ws.doc(&new).unwrap().root.string("Tag"), Some(&b"MARKET"[..]));
}

/// An area copied with its tag and its objects': the area's own tag and
/// those the project wants unique are listed, the others counted; Retag
/// gives the copy's their own.
#[test]
fn an_area_copied_with_its_tags_offers_retag() {
    let Some((mut h, area)) = area_ui_harness("copy-area-tags") else { return };
    // (Options › General › Show duplicate tags warning: off by default.)
    h.state_mut().settings.warn_duplicate_tags = true;
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.unique =
        mg_module::project_file::Patterns::new(&["NW_*"]).unwrap();
    let key = ResKey::new(area, ResType::ARE);
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    keep_the_original_s_tag(&mut h, "field_two");
    h.run_steps(2);
    h.get_by_label("Create Copy").click();
    h.run_steps(3);
    let clash = h.state().tag_clash.clone().expect("the Duplicate Tags window");
    let tag = |h: &mut Harness<'_, Moonglow>, k: ResKey, path: mg_edit::GffPath| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let doc = ws.doc(&k).unwrap();
        String::from_utf8_lossy(path.get(&doc.root).unwrap().string("Tag").unwrap()).into_owned()
    };
    let area_tag = tag(&mut h, key, mg_edit::GffPath::root());
    let waypoint_tag = tag(
        &mut h,
        ResKey::new(area, ResType::GIT),
        mg_edit::GffPath::root().item("WaypointList", 0),
    );
    let listed: Vec<&str> = clash.clashes.iter().map(|c| c.tag.as_str()).collect();
    assert!(
        listed.contains(&area_tag.as_str()) && listed.contains(&waypoint_tag.as_str()),
        "{listed:?}"
    );
    assert_eq!(clash.objects.len(), 3, "the area and its two waypoints");
    h.get_by_label("Retag").click();
    h.run_steps(2);
    let new = ResRef::from_str("field_two").unwrap();
    let copy_tag = tag(&mut h, ResKey::new(new, ResType::ARE), mg_edit::GffPath::root());
    assert_eq!(copy_tag, format!("{area_tag}_2"));
    let git = ResKey::new(new, ResType::GIT);
    let w: Vec<String> = (0..2)
        .map(|i| tag(&mut h, git, mg_edit::GffPath::root().item("WaypointList", i)))
        .collect();
    assert_eq!(w, [format!("{waypoint_tag}_2"), format!("{waypoint_tag}_3")]);
}

/// An area copied where the project warns of any tag: Retag gives the
/// tags listed (the area's own) their own, Retag All the counted ones
/// too; the copy's door that leads to its waypoint leads to the copy's
/// once that is retagged (the original's still to the original's), and a
/// script that spells the waypoint's tag is said, not changed.
#[test]
fn retag_all_follows_the_copy_s_transitions_and_names_the_scripts() {
    let Some((mut h, area)) = area_ui_harness("copy-area-retag-all") else { return };
    let git = ResKey::new(area, ResType::GIT);
    {
        let app = h.state_mut();
        app.ws.as_mut().unwrap().module.project_file.tags.paste_warning =
            Some(mg_module::project_file::PasteWarning::Any);
        let game = app.game.as_deref().unwrap();
        let read = |name: &str, t: ResType| {
            Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
        };
        let none = |_: ResRef| None;
        let placing = mg_module::instances::Placing { game, item: &none };
        let at = mg_module::instances::Placement { position: [10.0, 10.0, 0.0], rotation: 0.0 };
        let bp = read("nw_door_normal", ResType::UTD);
        let mut door =
            mg_module::instances::instance(&placing, ResType::UTD, &bp, at, &[]).unwrap();
        door.set("Tag", mg_gff::Value::String(b"KZ_INN_DOOR".to_vec()));
        door.set("LinkedTo", mg_gff::Value::String(b"KZ_INN_EXIT".to_vec()));
        let script = b"void main() { object o = GetObjectByTag(\"KZ_INN_EXIT\"); }\n".to_vec();
        let edits = vec![
            mg_edit::Edit::insert_item(git, mg_edit::GffPath::root(), "Door List", 0, door),
            mg_edit::Edit::SetField {
                key: git,
                path: mg_edit::GffPath::root().item("WaypointList", 1),
                label: "Tag".into(),
                value: Some(mg_gff::Value::String(b"KZ_INN_EXIT".to_vec())),
            },
            mg_edit::Edit::SetResource {
                key: ResKey::parse("kz_exit", ResType::NSS).unwrap(),
                data: Some(script),
            },
        ];
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    }
    h.run_steps(3);
    let copy = |h: &mut Harness<'_, Moonglow>, name: &str| {
        h.state_mut().tag_clash = None;
        h.state_mut().actions.push(mg_ui::Action::CopyDialog(ResKey::new(area, ResType::ARE)));
        h.run_steps(3);
        keep_the_original_s_tag(h, name);
        h.run_steps(2);
        h.get_by_label("Create Copy").click();
        h.run_steps(3);
        h.state().tag_clash.clone().expect("the Duplicate Tags window")
    };
    let field = |h: &mut Harness<'_, Moonglow>, area: &str, list: &str, i: usize, l: &str| {
        let key = ResKey::parse(area, ResType::GIT).unwrap();
        let ws = h.state_mut().ws.as_mut().unwrap();
        let doc = ws.doc(&key).unwrap();
        let s = &doc.root.list(list).unwrap()[i];
        String::from_utf8_lossy(s.string(l).unwrap()).into_owned()
    };
    // Retag: the area's own tag; the copy's door and waypoints keep theirs.
    let clash = copy(&mut h, "inn_two");
    assert_eq!(clash.others, 3, "the two waypoints' tags and the door's, counted");
    assert_eq!(clash.scripts, ["kz_exit.nss line 1"]);
    assert!(h.query_by_label_contains("Spelled in scripts (1: kz_exit.nss line 1)").is_some());
    h.get_by_label("Retag").click();
    h.run_steps(2);
    assert_eq!(field(&mut h, "inn_two", "WaypointList", 1, "Tag"), "KZ_INN_EXIT");
    assert_eq!(field(&mut h, "inn_two", "Door List", 0, "LinkedTo"), "KZ_INN_EXIT");
    // Retag All: every tag of the copy's its own, its door leading to its
    // own waypoint; the original's as they were.
    copy(&mut h, "inn_three");
    h.get_by_label("Retag All").click();
    h.run_steps(2);
    assert_eq!(field(&mut h, "inn_three", "WaypointList", 1, "Tag"), "KZ_INN_EXIT_2");
    assert_eq!(field(&mut h, "inn_three", "Door List", 0, "Tag"), "KZ_INN_DOOR_2");
    assert_eq!(field(&mut h, "inn_three", "Door List", 0, "LinkedTo"), "KZ_INN_EXIT_2");
    let original = area.to_string();
    assert_eq!(field(&mut h, &original, "Door List", 0, "LinkedTo"), "KZ_INN_EXIT");
    let said = |s: &str| h.state().log.entries.iter().any(|e| e.1.contains(s));
    assert!(said("Retagged 4 objects, and 1 transition of what was made to them"));
    assert!(said("Retag: scripts spell the tags it changed, and still find the original's"));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Retag"));
}

/// The Duplicate Tags window keeps the new objects by their places in
/// their lists and doesn't stop the editor: with another object of the
/// list deleted behind it, Retag gave whatever stood at the place the new
/// tag (the review of November 2026, D2). In a module changed since the
/// tags were checked it retags nothing, and says so.
#[test]
fn retag_leaves_a_module_changed_since_the_check_alone() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_gff::{Struct, Value};
    let dir = mg_testkit::scratch_dir("ui-retag-stale");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let placeable = |tag: &str| {
        let mut p = Struct::new(9);
        p.set("Tag", Value::String(tag.as_bytes().to_vec()));
        p
    };
    let mut git = Gff::new(*b"GIT ");
    let list = vec![placeable("LAMP"), placeable("LAMP"), placeable("CHEST")];
    git.root.set("Placeable List", Value::List(list));
    let start = ResKey::parse("start", ResType::GIT).unwrap();
    let set = Edit::SetResource { key: start, data: Some(git.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(Command::new("setup", vec![set])).unwrap();
    let tags = |app: &mut Moonglow| -> Vec<String> {
        let ws = app.ws.as_mut().unwrap();
        let doc = ws.doc(&start).unwrap();
        (doc.root.list("Placeable List").unwrap().iter())
            .map(|p| String::from_utf8_lossy(p.string("Tag").unwrap()).into_owned())
            .collect()
    };
    // The second lamp was pasted: the window holds it at place 1.
    let made =
        mg_ui::tag_clash::Made { key: start, path: GffPath::root().item("Placeable List", 1) };
    let clash = |app: &Moonglow| mg_ui::tag_clash::TagClash {
        what: "“Paste”".into(),
        clashes: vec![mg_module::tags::Clash {
            tag: "LAMP".into(),
            raw: b"LAMP".to_vec(),
            count: 2,
            unique: None,
            area: None,
        }],
        objects: vec![(made.clone(), "LAMP".into())],
        others: 0,
        more: Vec::new(),
        made: vec![made.clone()],
        scripts: Vec::new(),
        from_option: true,
        revision: app.ws.as_ref().unwrap().revision(),
    };
    app.tag_clash = Some(clash(&app));
    // The first lamp deleted behind the window: the chest is at place 1.
    let remove = Edit::remove_item(start, GffPath::root(), "Placeable List", 0);
    app.ws.as_mut().unwrap().apply(Command::new("Delete", vec![remove])).unwrap();
    let mut h = harness(app, 1100.0, 760.0);
    h.run();
    h.get_by_label("Retag").click();
    h.run_steps(2);
    assert_eq!(tags(h.state_mut()), ["LAMP", "CHEST"], "nothing retagged");
    assert!(h.state().tag_clash.is_none());
    let said = |h: &Harness<'_, Moonglow>, what: &str| {
        h.state().log.entries.iter().any(|(_, l)| l.contains(what))
    };
    assert!(said(&h, "Nothing was retagged"), "{:?}", h.state().log.entries);
    // In the module as it was checked, the object held gets the new tag.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    let fresh = clash(h.state());
    h.state_mut().tag_clash = Some(fresh);
    h.run();
    h.get_by_label("Retag").click();
    h.run_steps(2);
    assert_eq!(tags(h.state_mut()), ["LAMP", "LAMP_2", "CHEST"]);
}

/// A tag with a letter outside ASCII is bytes in the module's codepage
/// (`Señor`: `Se\xF1or` in Windows-1252). Compared as UTF-8 text, Find
/// References found it nowhere, and the Duplicate Tags window listed it
/// with a mark in place of the letter, matched no object and retagged
/// none (the review of November 2026, D17). It is compared as the module
/// has it, and read as the game reads it.
#[test]
fn a_tag_outside_ascii_is_found_and_retagged() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_gff::{Struct, Value};
    let dir = mg_testkit::scratch_dir("ui-tag-outside-ascii");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.settings.warn_duplicate_tags = true;
    app.open_module(&path);
    let senor = b"Se\xF1or";
    let placeable = || {
        let mut p = Struct::new(9);
        p.set("Tag", Value::String(senor.to_vec()));
        p
    };
    let mut git = Gff::new(*b"GIT ");
    git.root.set("Placeable List", Value::List(vec![placeable()]));
    let start = ResKey::parse("start", ResType::GIT).unwrap();
    let set = Edit::SetResource { key: start, data: Some(git.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(Command::new("setup", vec![set])).unwrap();
    let mut h = harness(app, 1100.0, 760.0);
    // (Text no font of the suite has, as a builder's may be: drawn as
    // boxes, which the harness takes for a mistake by default.)
    h.ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    h.run();
    // Found by its tag, typed as it reads.
    h.state_mut().find_references(mg_ui::references::Query::Tag("Señor".into()));
    settle(&mut h);
    let found = h.state().references.usages.clone();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].from, start);
    // A second object with the tag, as a paste makes one: said as it
    // reads, and Retag gives the new one a tag of its own.
    let paste = Edit::insert_item(start, GffPath::root(), "Placeable List", 1, placeable());
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Paste", vec![paste])));
    settle(&mut h);
    let clash = h.state().tag_clash.clone().expect("the Duplicate Tags window");
    assert_eq!(clash.clashes[0].tag, "Señor");
    assert_eq!(clash.objects.len(), 1, "the object pasted: {:?}", clash.objects);
    h.get_by_label("• Señor is now on two objects");
    h.get_by_label("Retag").click();
    settle(&mut h);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let doc = ws.doc(&start).unwrap();
    let tags: Vec<Vec<u8>> = (doc.root.list("Placeable List").unwrap().iter())
        .map(|p| p.string("Tag").unwrap().to_vec())
        .collect();
    assert_eq!(tags, [senor.to_vec(), b"Se\xF1or_2".to_vec()]);
}

/// An area copied whose tags the project wants unique in each area
/// (`unique_in_area`): the copy's own tag is in another area, as meant,
/// and not listed; its two waypoints of one tag are, in the copy.
#[test]
fn an_area_copied_counts_tags_unique_in_each_area_in_the_copy() {
    let Some((mut h, area)) = area_ui_harness("copy-area-tags-in-area") else { return };
    let key = ResKey::new(area, ResType::ARE);
    let tag = |h: &mut Harness<'_, Moonglow>, k: ResKey, path: mg_edit::GffPath| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let doc = ws.doc(&k).unwrap();
        String::from_utf8_lossy(path.get(&doc.root).unwrap().string("Tag").unwrap()).into_owned()
    };
    let area_tag = tag(&mut h, key, mg_edit::GffPath::root());
    let waypoint_tag = tag(
        &mut h,
        ResKey::new(area, ResType::GIT),
        mg_edit::GffPath::root().item("WaypointList", 0),
    );
    h.state_mut().ws.as_mut().unwrap().module.project_file.tags.unique_in_area =
        mg_module::project_file::Patterns::new(&[area_tag.as_str(), "NW_*"]).unwrap();
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    h.state_mut().copy_as.as_mut().unwrap().resref = "field_two".into();
    h.run_steps(2);
    h.get_by_label("Create Copy").click();
    h.run_steps(3);
    let clash = h.state().tag_clash.clone().expect("the Duplicate Tags window");
    let said: Vec<String> = clash.clashes.iter().map(|c| c.sentence()).collect();
    assert_eq!(
        said,
        [format!(
            "{waypoint_tag} is now on two objects in field_two (the project wants NW_* unique in \
             each area)"
        )]
    );
    assert_eq!(clash.objects.len(), 2, "the copy's two waypoints, not its area");
}

#[test]
fn the_area_wizard_opens_at_the_top_of_its_tilesets() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-area-wizard-top");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    let first = mg_module::new::tilesets(app.game.as_deref().unwrap())[0].name.clone();
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let shown = |h: &Harness<'_, Moonglow>| {
        let top = h.get_by_label("Tileset").rect().bottom();
        let bottom = h.get_by_label("Next >").rect().top();
        let r = h.get_by_label(&first).rect();
        r.top() >= top && r.bottom() <= bottom
    };
    h.state_mut().actions.push(mg_ui::Action::AreaWizard);
    h.run_steps(3);
    assert!(shown(&h), "{first} is at the top of the list");
    // Scrolled to the end, closed and opened again: at the top again.
    let over = h.get_by_label(&first).rect().center();
    h.hover_at(over);
    for _ in 0..20 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
    h.run_steps(5);
    assert!(!shown(&h), "the list scrolled");
    h.state_mut().wizard = None;
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::AreaWizard);
    h.run_steps(3);
    assert!(shown(&h), "{first} is at the top of the list again");
}

/// The Area Wizard's tilesets are rows across the list (U30's #11: the
/// one chosen filled behind its words alone): each as wide as the list,
/// whatever its name's length, the one chosen too.
#[test]
fn the_area_wizard_s_tileset_rows_fill_the_list() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-area-wizard-rows");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    let names: Vec<String> = (mg_module::new::tilesets(app.game.as_deref().unwrap()).iter())
        .take(4)
        .map(|t| t.name.clone())
        .collect();
    let mut h = harness(app, 1200.0, 900.0);
    h.state_mut().actions.push(mg_ui::Action::AreaWizard);
    settle(&mut h);
    h.get_by_label(&names[0]).click();
    settle(&mut h);
    let rows: Vec<egui::Rect> = names.iter().map(|n| h.get_by_label(n).rect()).collect();
    for (name, row) in names.iter().zip(&rows) {
        assert!(row.width() >= 270.0, "{name}: {row:?} not across the list");
        assert!((row.left() - rows[0].left()).abs() < 0.5, "{name}: {row:?} beside the others");
        assert!((row.width() - rows[0].width()).abs() < 0.5, "{name}: {row:?} not as wide");
    }
}

/// The Area Wizard has three pages, as Aurora's: Name and Tileset, Size and
/// Finish. Next is off on the first without a tileset (or a name), Back
/// keeps what was entered, a double click on a tileset goes on, Finish is
/// off before the last page, and Finish there makes the area.
#[test]
fn the_area_wizard_walks_its_three_pages() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-area-wizard-pages");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    let tilesets = mg_module::new::tilesets(app.game.as_deref().unwrap());
    let (first, second) = (tilesets[0].name.clone(), tilesets[1].name.clone());
    let areas = |h: &Harness<'_, Moonglow>| {
        h.state().ws.as_ref().unwrap().module.keys_of(ResType::ARE).count()
    };
    let mut h = harness(app, 1200.0, 900.0);
    let was = areas(&h);
    // (The step list has a Finish too: the buttons by their role.)
    let button = |h: &Harness<'_, Moonglow>, name: &str| {
        h.get_by_role_and_label(egui::accesskit::Role::Button, name).accesskit_node().is_disabled()
    };
    let enabled = |h: &Harness<'_, Moonglow>, name: &str| !button(h, name);
    let page = |h: &Harness<'_, Moonglow>| match &h.state().wizard {
        Some(mg_ui::Wizard::NewArea(w)) => w.page,
        _ => panic!("the Area Wizard is open"),
    };
    h.state_mut().actions.push(mg_ui::Action::AreaWizard);
    settle(&mut h);
    // Page 1: Name and Tileset, with the step list; Finish is not yet on.
    assert_eq!(page(&h), 0);
    h.get_by_label_contains("Step 1 of 3");
    h.get_by_label(&first);
    assert!(enabled(&h, "Next >") && !enabled(&h, "Finish") && !enabled(&h, "< Back"));
    // No tileset chosen: Next is off.
    if let Some(mg_ui::Wizard::NewArea(w)) = &mut h.state_mut().wizard {
        w.selected = None;
    }
    settle(&mut h);
    assert!(!enabled(&h, "Next >"), "no tileset: no Next");
    // A double click on a tileset chooses it and goes on to Size.
    let at = h.get_by_label(&second).rect().center();
    double_click_now(&mut h, at);
    settle(&mut h);
    assert_eq!(page(&h), 1, "a double click goes to the next page");
    h.get_by_label("Area size");
    h.get_by_label("Large").click();
    settle(&mut h);
    // Back keeps the name and the tileset.
    h.get_by_label("< Back").click();
    settle(&mut h);
    assert_eq!(page(&h), 0);
    match &h.state().wizard {
        Some(mg_ui::Wizard::NewArea(w)) => {
            assert_eq!(w.tilesets[w.selected.unwrap()].name, second);
            assert_eq!((w.width, w.height), (16, 16));
        }
        _ => panic!("the Area Wizard is open"),
    }
    // A name is wanted too.
    if let Some(mg_ui::Wizard::NewArea(w)) = &mut h.state_mut().wizard {
        w.name = "  ".into();
    }
    settle(&mut h);
    assert!(!enabled(&h, "Next >"), "no name: no Next");
    if let Some(mg_ui::Wizard::NewArea(w)) = &mut h.state_mut().wizard {
        w.name = "Glade".into();
    }
    settle(&mut h);
    area_wizard_next(&mut h, 2);
    assert_eq!(page(&h), 2);
    h.get_by_label_contains("Step 3 of 3");
    h.get_by_label_contains("\"Glade\"");
    h.get_by_label("Open Area Properties");
    assert!(enabled(&h, "Finish") && !enabled(&h, "Next >"));
    assert_eq!(areas(&h), was, "nothing made before Finish");
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Finish").click();
    settle(&mut h);
    assert!(h.state().wizard.is_none(), "Finish closes the wizard");
    assert_eq!(areas(&h), was + 1, "Finish made the area");
    // Opened again, it starts on its first page.
    h.state_mut().actions.push(mg_ui::Action::AreaWizard);
    settle(&mut h);
    assert_eq!(page(&h), 0);
}

#[test]
fn an_area_is_renamed_from_its_tab() {
    let Some((mut h, area)) = area_ui_harness("rename-tab") else { return };
    h.run_steps(3);
    // Right click on the area's tab: Rename….
    doc_tab(&h, &area.to_string()).click_secondary();
    h.run_steps(2);
    h.get_by_label("Rename…").click();
    h.run_steps(2);
    // (The dialog's own typing is another test's.)
    h.state_mut().rename.as_mut().expect("the Rename dialog").to = "meadow".into();
    h.run();
    h.get_by_label("Rename").click();
    h.run_steps(3);
    let meadow = ResRef::from_str("meadow").unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    for t in [ResType::ARE, ResType::GIT] {
        assert!(ws.module.contains(&ResKey::new(meadow, t)), "{t:?} renamed");
        assert!(!ws.module.contains(&ResKey::new(area, t)));
    }
    // The module's area list names it, and its tab and view follow.
    let ifo = ws.module.info().unwrap();
    let areas: Vec<_> = ifo
        .root
        .list("Mod_Area_list")
        .unwrap()
        .iter()
        .filter_map(|a| a.resref("Area_Name"))
        .collect();
    assert_eq!(areas, [meadow]);
    assert!(h.state().dock.find_tab(&Tab::Area(meadow)).is_some());
    assert!(h.state().area_views.contains_key(&meadow));
}

/// Edit Areas Together's Holding narrows the areas to those holding a
/// variable (or music, or a field's value), as they are now (an unsaved
/// change too); the ticked are kept as a set for the module, and ticked
/// again from Sets.
#[test]
fn areas_are_chosen_by_what_they_hold_and_kept_as_a_set() {
    let dir = mg_testkit::scratch_dir("ui-areas-holding");
    let path = sample_module(&dir);
    let mut m = mg_module::Module::open(&path).unwrap();
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    let int_var = |name: &str, value: i32| {
        let mut s = mg_gff::Struct::new(0);
        s.set("Name", mg_gff::Value::String(name.as_bytes().to_vec()));
        s.set("Type", mg_gff::Value::Dword(1));
        s.set("Value", mg_gff::Value::Int(value));
        s
    };
    for (name, title, vars) in [
        ("cave1", "Wolf Cave", vec![int_var("nDepth", 1)]),
        ("cave2", "Bear Cave", vec![int_var("nBears", 4)]),
        ("inn", "Apple Inn", Vec::new()),
    ] {
        let mut are = Gff::new(*b"ARE ");
        let title = LocString::from_text(Language::ENGLISH, Gender::Male, title);
        are.root.set("Name", mg_gff::Value::LocString(title));
        m.set(key(name, ResType::ARE), are.to_bytes().unwrap());
        let mut git = Gff::new(*b"GIT ");
        git.root.set("AreaProperties", mg_gff::Value::Struct(mg_gff::Struct::new(100)));
        git.root.set("VarTable", mg_gff::Value::List(vars));
        m.set(key(name, ResType::GIT), git.to_bytes().unwrap());
    }
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.area_set_dir = Some(dir.join("area-sets"));
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("Edit").click();
    h.run();
    h.get_by_label("Edit Areas Together…").click();
    h.run();
    // (The Right Dock's section, its Areas page: the box where it comes
    // to rest.)
    at_rest(&mut h, "the Holding box", &|h| h.get_by_value("Anything").rect());
    h.get_by_value("Anything").click();
    h.run();
    h.get_all_by_label("A variable").last().unwrap().click();
    h.run();
    type_into_hint(&mut h, "tdod_rental, kz_*", "n*");
    h.run();
    assert!(h.query_by_label_contains("Apple Inn").is_none(), "the inn has none");
    h.get_by_label_contains("Wolf Cave");
    type_into_hint(&mut h, "any", "4");
    assert!(h.query_by_label_contains("Wolf Cave").is_none(), "of value 4");
    h.get_by_label_contains("Bear Cave");
    // An unsaved change is what it holds.
    let edit = mg_edit::Edit::SetField {
        key: key("cave1", ResType::GIT),
        path: mg_edit::GffPath::root().item("VarTable", 0),
        label: "Value".into(),
        value: Some(mg_gff::Value::Int(4)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Var", vec![edit])));
    h.run();
    h.get_by_label_contains("Wolf Cave");
    h.get_by_label("Check Shown").click();
    h.run();
    // Kept as a set, and ticked again.
    type_into_hint(&mut h, "set name", "Caves");
    h.get_by_label("Save Set").click();
    h.run();
    let file = dir.join("area-sets/Caves.areas.json");
    let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(kept["areas"], serde_json::json!(["cave1", "cave2"]));
    assert_eq!(kept["module"], "sample");
    h.get_by_label("Uncheck All").click();
    h.run();
    h.get_by_label("No areas checked");
    h.get_by_value("Check a Set…").click();
    h.run();
    h.get_all_by_label("Caves").last().unwrap().click();
    h.run();
    h.get_by_label("2 areas checked");
}

/// Edit › Edit Areas Together…: areas ticked in the Right Dock's section
/// (narrowed by its filters) open by Open in Tab in one Area Properties,
/// where a change is set on each:
/// a field, a flag (each area keeping its other flags), and the variables
/// added or changed (each keeping its own).
#[test]
fn several_areas_are_edited_together() {
    let dir = mg_testkit::scratch_dir("ui-areas-together");
    let path = sample_module(&dir);
    let mut m = mg_module::Module::open(&path).unwrap();
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    let int_var = |name: &str, value: i32| {
        let mut s = mg_gff::Struct::new(0);
        s.set("Name", mg_gff::Value::String(name.as_bytes().to_vec()));
        s.set("Type", mg_gff::Value::Dword(1));
        s.set("Value", mg_gff::Value::Int(value));
        s
    };
    // Two caves (underground) and an inn; the caves' flags and variables
    // differ.
    for (name, title, flags, vars) in [
        ("cave1", "Wolf Cave", 0x7u32, vec![int_var("nDepth", 1)]),
        ("cave2", "Bear Cave", 0x3 | 0x100, vec![int_var("nBears", 4)]),
        ("inn", "Apple Inn", 0x1, Vec::new()),
    ] {
        let mut are = Gff::new(*b"ARE ");
        let title = LocString::from_text(Language::ENGLISH, Gender::Male, title);
        are.root.set("Name", mg_gff::Value::LocString(title));
        are.root.set("Flags", mg_gff::Value::Dword(flags));
        are.root.set("DayNightCycle", mg_gff::Value::Byte(1));
        are.root.set("IsNight", mg_gff::Value::Byte(0));
        are.root.set("VarTable", mg_gff::Value::List(vars));
        m.set(key(name, ResType::ARE), are.to_bytes().unwrap());
        let mut git = Gff::new(*b"GIT ");
        git.root.set("AreaProperties", mg_gff::Value::Struct(mg_gff::Struct::new(100)));
        m.set(key(name, ResType::GIT), git.to_bytes().unwrap());
    }
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    // (The Right Dock's section: BR89 B opens it in a tab at first.)
    app.settings.areas_together_in_dock = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    let are = |h: &mut Harness<'_, Moonglow>, name: &str| -> mg_gff::Struct {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&ResKey::parse(name, ResType::ARE).unwrap()).unwrap().root.clone()
    };

    // The chooser: the underground areas, ticked.
    h.get_by_label("Edit").click();
    h.run();
    h.get_by_label("Edit Areas Together…").click();
    h.run();
    h.get_by_label_contains("Apple Inn");
    // (Where the section comes to rest.)
    at_rest(&mut h, "the ground box", &|h| h.get_by_value("Above or under ground").rect());
    h.get_by_value("Above or under ground").click();
    h.run();
    h.get_all_by_label("Underground").last().unwrap().click();
    h.run();
    assert!(h.query_by_label_contains("Apple Inn").is_none(), "the inn is above ground");
    h.get_by_label("No areas checked");
    assert!(h.get_by_label("Open in Tab").accesskit_node().is_disabled(), "two at the least");
    h.get_by_label("Check Shown").click();
    h.run();
    h.get_by_label("2 areas checked");
    h.get_by_label("Open in Tab").click();
    h.run_steps(3);
    let caves: Vec<ResRef> = ["cave1", "cave2"].map(|n| ResRef::from_str(n).unwrap()).to_vec();
    assert!(h.state().dock.find_tab(&Tab::AreasProperties(caves)).is_some());
    assert!(h.query_by_label("Edit Areas Together").is_none(), "the section closed");

    // Visual: always dark, on both caves and not on the inn.
    click_in_sight(&mut h, "Always Dark");
    h.run_steps(2);
    for (name, night) in [("cave1", 1), ("cave2", 1), ("inn", 0)] {
        let a = are(&mut h, name);
        assert_eq!(
            (a.integer("IsNight"), a.integer("DayNightCycle")),
            (Some(night), Some(1 - night))
        );
    }
    // Advanced: no tag or ResRef for several; a flag is cleared on each,
    // which keeps its other flags.
    h.get_all_by_label("Advanced").last().unwrap().click();
    h.run_steps(2);
    assert!(h.query_by_label("ResRef").is_none());
    h.get_by_label("Names, tags and comments are edited one area at a time.");
    // The flags they differ in, each marked: natural or artificial, and
    // shader flag 0x100 (one field holds them all).
    assert_eq!(h.query_all_by_value("mixed").count(), 2);
    h.get_by_label("Above ground").click();
    h.run_steps(2);
    let flags = |h: &mut Harness<'_, Moonglow>, name: &str| are(h, name).integer("Flags");
    assert_eq!(flags(&mut h, "cave1"), Some(0x5));
    assert_eq!(flags(&mut h, "cave2"), Some(0x1 | 0x100));
    assert_eq!(flags(&mut h, "inn"), Some(0x1));
    h.get_by_label("Artificial").click();
    h.run_steps(2);
    assert_eq!(h.query_all_by_value("mixed").count(), 1, "both artificial now");
    // Variables: one added is added to each, which keeps its own. (The
    // caves' are in their ARE, as Moonglow wrote them before 1.34.3:
    // opening the window moves them to the GIT, where the game reads
    // them, one step of its own.)
    // (Below the page's fields, one under the other in a window this
    // narrow: scrolled to.)
    click_in_sight(&mut h, "Variables (1)…");
    h.run();
    // (The Variables window's Add: the page's own, further down the window,
    // is laid out too once it is scrolled to the Advanced page's foot.)
    let screen = h.ctx.content_rect();
    (h.get_all_by_label("Add").filter(|n| screen.contains_rect(n.rect())))
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("the Variables window's Add")
        .click();
    h.run();
    {
        let row = h.state_mut().var_edit.as_mut().unwrap().rows.last_mut().unwrap();
        row.name = "nMusic".into();
        row.value = "42".into();
    }
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run_steps(2);
    let names = |h: &mut Harness<'_, Moonglow>, name: &str| -> Vec<String> {
        let key = ResKey::new(ResRef::from_str(name).unwrap(), ResType::GIT);
        let a = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().root.clone();
        let left = are(h, name).list("VarTable").map_or(0, <[_]>::len);
        assert_eq!(left, 0, "{name}: none left in the ARE");
        let vars = a.list("VarTable").unwrap_or(&[]);
        vars.iter()
            .map(|v| String::from_utf8_lossy(v.string("Name").unwrap()).into_owned())
            .collect()
    };
    assert_eq!(names(&mut h, "cave1"), ["nDepth", "nMusic"]);
    assert_eq!(names(&mut h, "cave2"), ["nBears", "nMusic"]);
    assert!(names(&mut h, "inn").is_empty());
    // One undo takes the variable from both.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert_eq!(names(&mut h, "cave2"), ["nBears"]);
    assert_eq!(names(&mut h, "cave1"), ["nDepth"]);
}

/// Copy This Page to Every Area (Visual's), on areas edited together:
/// an area of another lighting scheme gets the first's, and its tiles'
/// lights from that scheme's colors, as choosing the scheme gives them;
/// one of the same scheme keeps its tiles' own. One step to undo.
#[test]
fn every_area_is_given_the_scheme_s_tile_lights() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-areas-scheme");
    let path = sample_module(&dir);
    let mut m = mg_module::Module::open(&path).unwrap();
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    // ExteriorEvil (environment.2da 5): source lights 12 or 8.
    let evil: u8 = 5;
    for (name, title, scheme) in
        [("cave1", "Wolf Cave", evil), ("cave2", "Bear Cave", 0), ("cave3", "Bat Cave", evil)]
    {
        let mut are = Gff::new(*b"ARE ");
        let title = LocString::from_text(Language::ENGLISH, Gender::Male, title);
        are.root.set("Name", mg_gff::Value::LocString(title));
        are.root.set("LightingScheme", mg_gff::Value::Byte(scheme));
        let tiles = (0..4)
            .map(|_| {
                let mut t = mg_gff::Struct::new(1);
                for l in mg_module::new::TILE_LIGHT_FIELDS {
                    t.set(l, mg_gff::Value::Byte(31));
                }
                t
            })
            .collect();
        are.root.set("Tile_List", mg_gff::Value::List(tiles));
        m.set(key(name, ResType::ARE), are.to_bytes().unwrap());
        let mut git = Gff::new(*b"GIT ");
        git.root.set("AreaProperties", mg_gff::Value::Struct(mg_gff::Struct::new(100)));
        m.set(key(name, ResType::GIT), git.to_bytes().unwrap());
    }
    m.save().unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let caves: Vec<ResRef> =
        ["cave1", "cave2", "cave3"].map(|n| ResRef::from_str(n).unwrap()).to_vec();
    app.actions.push(mg_ui::Action::OpenTab(Tab::AreasProperties(caves)));
    let mut h = window_harness(app);
    h.run_steps(3);
    let sources = |h: &mut Harness<'_, Moonglow>, name: &str| -> (Option<i64>, Vec<i64>) {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let a = ws.doc(&ResKey::parse(name, ResType::ARE).unwrap()).unwrap().root.clone();
        let tiles = a.list("Tile_List").unwrap();
        (
            a.integer("LightingScheme"),
            tiles.iter().map(|t| t.integer("Tile_SrcLight1").unwrap()).collect(),
        )
    };
    let before = sources(&mut h, "cave2");
    h.get_by_label("Visual").click();
    h.run_steps(2);
    h.get_by_label("Copy This Page to Every Area").click();
    h.run_steps(3);
    let (scheme, lights) = sources(&mut h, "cave2");
    assert_eq!(scheme, Some(i64::from(evil)));
    assert!(lights.iter().all(|l| [12, 8].contains(l)), "the scheme's source lights: {lights:?}");
    assert_eq!(
        sources(&mut h, "cave3"),
        (Some(i64::from(evil)), vec![31; 4]),
        "the same scheme: its own"
    );
    // (Rendering opens a GPU device.)
    if let Some(dir) = shot_dir("ui-areas-scheme") {
        mg_testkit::gpu::hold();
        let img = h.render().expect("render");
        img.save(dir.join("visual.png")).unwrap();
    }
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert_eq!(sources(&mut h, "cave2"), before, "one undo");
}

/// Copy… in the module tree copies an area with what is placed in it,
/// under the ResRef and Tag given, and the module lists it.
#[test]
fn an_area_is_copied_with_its_objects() {
    let Some((mut h, area)) = area_ui_harness("copy-area") else { return };
    let key = ResKey::new(area, ResType::ARE);
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    let draft = h.state_mut().copy_as.as_mut().expect("the Copy window");
    draft.resref = "start_two".into();
    // (A Tag typed: the ResRef no longer gives it.)
    (draft.tag, draft.tag_follows) = (Some("StartTwo".into()), false);
    h.run_steps(2);
    h.get_by_label("Create Copy").click();
    h.run_steps(3);
    let new = ResRef::from_str("start_two").unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let are = ws.doc(&ResKey::new(new, ResType::ARE)).unwrap().root.clone();
    assert_eq!(are.resref("ResRef"), Some(new));
    assert_eq!(are.string("Tag"), Some(&b"StartTwo"[..]));
    let placed = |ws: &mut mg_edit::Workspace, a: ResRef| {
        let git = ws.doc(&ResKey::new(a, ResType::GIT)).unwrap();
        git.root.list("WaypointList").map_or(0, <[mg_gff::Struct]>::len)
    };
    assert_eq!(placed(ws, new), placed(ws, area));
    assert!(placed(ws, new) > 0);
    let ifo = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    let listed: Vec<ResRef> = ifo
        .root
        .list("Mod_Area_list")
        .unwrap()
        .iter()
        .filter_map(|a| a.resref("Area_Name"))
        .collect();
    assert_eq!(listed, [area, new]);
    // A name the module has is refused.
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    h.state_mut().copy_as.as_mut().unwrap().resref = "start_two".into();
    h.run_steps(2);
    assert!(h.query_by_label_contains("has a start_two already").is_some());
    // One undo takes the copy away.
    h.state_mut().copy_as = None;
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    let ws = h.state().ws.as_ref().unwrap();
    assert!(!ws.module.contains(&ResKey::new(new, ResType::ARE)));
    assert!(!ws.module.contains(&ResKey::new(new, ResType::GIT)));
}

/// An object selected in the area's view is shown in the module tree
/// where its area is opened out there: its kind's list opened, its row
/// marked. An area left closed in the tree is opened out to it, as in
/// Aurora, or with the option off stays closed.
/// An area's variables are its GIT's, where the game reads them
/// (`engine_area_variables`): the Advanced page's Variables… edits those,
/// and moves there what an earlier Moonglow wrote into the ARE (a
/// builder's report: an area's variable read 0 in its OnEnter).
#[test]
fn an_area_s_variables_are_kept_in_its_git() {
    use mg_gff::{Struct, Value};
    let Some((mut h, area)) = area_ui_harness("area-variables") else { return };
    let (are, git) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
    let var = |name: &str, value: i32| {
        let mut s = Struct::new(0);
        s.set("Name", Value::String(name.as_bytes().to_vec()));
        s.set("Type", Value::Dword(1));
        s.set("Value", Value::Int(value));
        s
    };
    let set = mg_edit::Edit::SetField {
        key: are,
        path: mg_edit::GffPath::root(),
        label: "VarTable".into(),
        value: Some(Value::List(vec![var("iNoMap", 1)])),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Old", vec![set])));
    let vars = |h: &mut Harness<'_, Moonglow>, key: ResKey| -> Option<Vec<Struct>> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&key).unwrap().root.list("VarTable").map(<[_]>::to_vec)
    };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(3);
    h.get_by_label("Advanced").click();
    h.run_steps(2);
    h.get_by_label("Variables (1)…").click();
    h.run_steps(3);
    assert_eq!(vars(&mut h, git), Some(vec![var("iNoMap", 1)]), "moved to the GIT");
    assert_eq!(vars(&mut h, are), None, "and gone from the ARE");
    assert_eq!(h.state().var_edit.as_ref().unwrap().target.key, git);
    // A variable added: in the GIT.
    h.state_mut()
        .var_edit
        .as_mut()
        .unwrap()
        .rows
        .push(mg_ui::widgets::VarRow::new("iMore", 1, "2"));
    h.run_steps(2);
    h.get_all_by_label("OK").last().unwrap().click();
    h.run_steps(3);
    assert!(h.state().var_edit.is_none(), "the window closed");
    assert_eq!(vars(&mut h, git), Some(vec![var("iNoMap", 1), var("iMore", 2)]));
    assert_eq!(vars(&mut h, are), None);
}

/// A module folder saved with nothing changed is as it was, file for file,
/// though its area, its Properties, every blueprint's editor and the first
/// placed object of each kind were opened, and every area read as Update
/// Instances reads them: what was only looked at keeps the bytes it was
/// written with (Aurora's layout, not Moonglow's). James Reeves's test,
/// from GitHub pull request 36: before 3.0.0, `chess.are` and `chess.git`
/// were rewritten.
#[test]
fn a_module_folder_saved_with_nothing_changed_is_as_it_was() {
    let root = mg_testkit::corpus!();
    let folder = mg_testkit::scratch_dir("ui-folder-untouched").join("chess");
    let _ = std::fs::remove_dir_all(&folder);
    // BioWare's own module, its files as Aurora laid them out.
    let chess = Module::open(&root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    chess.clone().save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let files = || -> std::collections::BTreeMap<String, Vec<u8>> {
        (std::fs::read_dir(&folder).unwrap().flatten())
            .map(|e| {
                (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).unwrap())
            })
            .collect()
    };
    let before = files();
    let mut app = game_app(&root, None);
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    let area = ResRef::from_str("chess").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    settle(&mut h);
    let blueprints: Vec<ResKey> = (chess.keys())
        .filter(|k| mg_rules::ObjectKind::from_restype(k.restype).is_some())
        .copied()
        .collect();
    let git = chess.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let placed = mg_rules::ObjectKind::ALL
        .map(mg_rules::ObjectKind::list)
        .into_iter()
        .filter(|list| git.root.list(list).is_some_and(|l| !l.is_empty()))
        .map(|list| Tab::Instance { area, path: mg_edit::GffPath::root().item(list, 0) });
    let tabs: Vec<Tab> = blueprints.iter().map(|k| Tab::Blueprint(*k)).chain(placed).collect();
    assert!(tabs.len() > 3, "{tabs:?}");
    for tab in tabs {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        settle(&mut h);
    }
    let ws = h.state_mut().ws.as_mut().unwrap();
    for area in chess.areas().unwrap() {
        for t in [ResType::ARE, ResType::GIT, ResType::GIC] {
            let _ = ws.doc(&ResKey::new(area, t));
        }
    }
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let after = files();
    let changed: std::collections::BTreeSet<&String> = (before.keys().chain(after.keys()))
        .filter(|name| before.get(*name) != after.get(*name))
        .collect();
    assert!(changed.is_empty(), "rewritten though nothing changed: {changed:?}");
}

/// Edit Areas Together lists the areas as the Module panel does, a space
/// a name begins with kept, as Aurora sorts them (#54): " Zeta Keep"
/// before "Apple Inn".
#[test]
fn areas_together_keeps_a_leading_space_in_its_order() {
    let dir = mg_testkit::scratch_dir("ui-areas-leading-space");
    let path = sample_module(&dir);
    let mut m = mg_module::Module::open(&path).unwrap();
    for (name, title) in [("keep", " Zeta Keep"), ("inn", "Apple Inn")] {
        let mut are = Gff::new(*b"ARE ");
        let title = LocString::from_text(Language::ENGLISH, Gender::Male, title);
        are.root.set("Name", mg_gff::Value::LocString(title));
        m.set(ResKey::parse(name, ResType::ARE).unwrap(), are.to_bytes().unwrap());
    }
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.area_names = true;
    app.area_set_dir = Some(dir.join("area-sets"));
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("Edit").click();
    h.run();
    h.get_by_label("Edit Areas Together…").click();
    h.run();
    at_rest(&mut h, "the Holding box", &|h| h.get_by_value("Anything").rect());
    // (The section's rows: in the Right Dock, right of the module tree's.)
    let row = |h: &Harness<'_, Moonglow>, name: &str| {
        (h.get_all_by_label_contains(name).map(|n| n.rect()))
            .max_by(|a, b| a.left().total_cmp(&b.left()))
            .unwrap()
    };
    assert!(row(&h, "Zeta Keep").top() < row(&h, "Apple Inn").top(), "the leading space first");
}

/// Two rows share a sound, and music has both extensions under the same name.
/// The file and the volume tell which role actually reached the speaker.
#[test]
fn area_audio_preview_follows_the_field_and_leaves_the_area_alone() {
    use Channel::{Ambient, Music, Placed, Preview};
    use mg_ui::audio::{Channel, Silence, Speaker};
    let wav = crate::area_view::pcm_track();
    let mut bmu = wav.clone();
    *bmu.last_mut().unwrap() ^= 1;
    let prepare = |m: &mut Module, _: &mg_rules::GameData, area| {
        for table in ["ambientsound", "ambientmusic"] {
            let rows = b"2DA V2.0\n\n  Resource\n0 ****\n1 mg_audition\n2 mg_audition\n3 mg_nofile\n4 mg_broken\n";
            m.set(ResKey::parse(table, ResType::TWODA).unwrap(), rows.to_vec());
        }
        m.set(ResKey::from_filename("mg_audition.wav").unwrap(), wav.clone());
        m.set(ResKey::from_filename("mg_audition.bmu").unwrap(), bmu.clone());
        m.set(ResKey::from_filename("mg_broken.wav").unwrap(), vec![0; 10]);
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        let props = git.root.child_mut("AreaProperties").unwrap();
        for (label, _, _) in mg_module::sounds::AREA_SOUNDS {
            props.set(label, mg_gff::Value::Int(1));
        }
        props.set("AmbientSndDayVol", mg_gff::Value::Byte(40));
        props.set("AmbientSndNitVol", mg_gff::Value::Byte(70));
        props.set("MusicDelay", mg_gff::Value::Int(90000));
        m.set_gff(key, &git).unwrap();
    };
    let Some((mut h, area)) =
        area_ui_harness_with("area-audition", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    let name = ResRef::from_str("mg_audition").unwrap();
    let app = h.state_mut();
    app.settings.ambient_music = false;
    app.settings.ambient_sound = false;
    app.settings.music_volume = None;
    app.actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(4);
    h.get_by_label("Area Properties pages").get_by_label("Audio").click();
    h.run_steps(3);
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(label).click();
        h.run_steps(3);
    };
    let revision = h.state().ws.as_ref().unwrap().revision();
    for ch in [Ambient, Music, Placed(3)] {
        assert!(h.state_mut().play_sound(ch, name, 0.5, true));
    }
    for (label, gain, data) in [
        ("Ambient Sound, Day", 40., &wav),
        ("Ambient Sound, Night", 70., &wav),
        ("Music, Day", 92., &bmu),
        ("Music, Night", 92., &bmu),
        ("Music, Battle", 92., &bmu),
    ] {
        click(&mut h, &format!("Play {label}"));
        h.get_by_label(&format!("Stop {label}"));
        if label == "Ambient Sound, Night" {
            h.get_by_label("Play Ambient Sound, Day");
        }
        let s = speaker.borrow();
        assert_eq!(s.channels[&Preview], (name, gain / 127., false));
        assert_eq!(&*s.data[&Preview], data.as_slice());
        for ch in [Ambient, Music, Placed(3)] {
            assert_eq!(s.channels[&ch], (name, 0.5, true));
        }
    }
    assert_eq!(
        h.state()
            .log
            .entries
            .iter()
            .filter(|(_, line)| line.contains("Music mg_audition is a WAVE"))
            .count(),
        2,
        "one warning for music and one for battle"
    );
    click(&mut h, "Stop Music, Battle");
    assert!(!speaker.playing(Preview));
    h.state_mut().settings.music_volume = Some(53);
    click(&mut h, "Play Music, Day");
    assert_eq!(speaker.borrow().channels[&Preview].1, 53. / 127.);
    speaker.borrow_mut().stop(Preview);
    h.run_steps(3);
    h.get_by_label("Play Music, Day");
    assert!(!h.state().viewer_plays());
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision);
    click(&mut h, "Play Music, Day");
    let change = |h: &mut Harness<'_, Moonglow>, row| {
        let edit = mg_edit::Edit::SetField {
            key: ResKey::new(area, ResType::GIT),
            path: mg_edit::GffPath::root().field("AreaProperties"),
            label: "MusicDay".into(),
            value: Some(mg_gff::Value::Int(row)),
        };
        h.state_mut()
            .actions
            .push(mg_ui::Action::Apply(mg_edit::Command::new("Change music", vec![edit])));
        h.run_steps(4);
    };
    change(&mut h, 2);
    assert!(!speaker.playing(Preview), "even a different row of the same name stops it");
    for row in [0, -1, 3, 999] {
        change(&mut h, row);
        assert!(h.get_by_label("Play Music, Day").accesskit_node().is_disabled());
    }
    change(&mut h, 4);
    click(&mut h, "Play Music, Night");
    click(&mut h, "Play Music, Day");
    h.get_by_label("Stop Music, Night");
    assert!(h.state().log.entries.iter().any(|(_, line)| line.starts_with("Sound mg_broken:")));
    assert!(h.state_mut().play_sound(Preview, name, 0.25, false));
    h.run_steps(3);
    h.get_by_label("Play Music, Night");
    click(&mut h, "OK");
    assert_eq!(speaker.borrow().channels[&Preview], (name, 0.25, false));
}

#[test]
fn area_audio_preview_in_a_mixed_set_plays_the_first_and_stops_on_close() {
    use mg_ui::audio::{Channel, Silence, Speaker};
    let second = ResRef::from_str("other").unwrap();
    let prepare = |m: &mut Module, _: &mg_rules::GameData, area| {
        m.set(
            ResKey::parse("ambientsound", ResType::TWODA).unwrap(),
            b"2DA V2.0\n\n  Resource\n0 ****\n1 mg_first\n".to_vec(),
        );
        m.set(ResKey::from_filename("mg_first.wav").unwrap(), crate::area_view::pcm_track());
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
        m.set_gff(ResKey::new(second, ResType::ARE), &are).unwrap();
        let mut git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
        for (a, row, volume) in [(area, 1, 61), (second, 0, 22)] {
            let props = git.root.child_mut("AreaProperties").unwrap();
            props.set("AmbientSndDay", mg_gff::Value::Int(row));
            props.set("AmbientSndDayVol", mg_gff::Value::Byte(volume));
            m.set_gff(ResKey::new(a, ResType::GIT), &git).unwrap();
        }
    };
    let Some((mut h, first)) =
        area_ui_harness_with("audio-mixed", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let speaker = std::rc::Rc::new(std::cell::RefCell::new(Silence::default()));
    h.state_mut().speaker = Box::new(speaker.clone());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreasProperties(vec![first, second])));
    h.run_steps(4);
    h.get_by_label("Area Properties pages").get_by_label("Audio").click();
    h.run_steps(3);
    let revision = h.state().ws.as_ref().unwrap().revision();
    h.get_by_label("Play Ambient Sound, Day").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(
        speaker.borrow().channels[&Channel::Preview],
        (ResRef::from_str("mg_first").unwrap(), 61. / 127., false)
    );
    h.get_by_label("Cancel").click();
    h.run_steps(5);
    assert!(!speaker.playing(Channel::Preview));
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), revision);
}
