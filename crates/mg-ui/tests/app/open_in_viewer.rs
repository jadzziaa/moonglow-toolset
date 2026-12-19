//! Open in Moonglow Viewer (the owner's ruling T6): the right-click item
//! on the Resources panel, the module tree, the palette, the hak editor,
//! the Appearance Gallery, and the area view, with a stand-in for the
//! Viewer (a script that writes down its arguments, named in Options as
//! a builder names the Viewer), and hidden without one; a click writes
//! the scratch folder (the item as the editor has it, unsaved edits
//! included, and the hak's files it is drawn with) and starts the
//! stand-in on the item. No test finds the Viewer installed on the
//! machine: the window's search is given nothing but the Options path.

#![cfg(unix)]

use crate::common::*;
use mg_ui::open_in_viewer::LABEL;

/// A model of ours, drawn with a texture of ours.
const ROCK_MDL: &str = "newmodel zz_rock\nsetsupermodel zz_rock NULL\n\
classification character\nbeginmodelgeom zz_rock\nnode dummy zz_rock\n  parent NULL\nendnode\n\
node trimesh tri\n  parent zz_rock\n  bitmap zz_stone\n  verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
  tverts 3\n    0 0 0\n    1 0 0\n    0 1 0\n  faces 1\n    0 1 2 1 0 1 2 0\nendnode\n\
endmodelgeom zz_rock\ndonemodel zz_rock\n";

/// A picture of ours, 2 by 1 pixels.
fn tga() -> Vec<u8> {
    let mut img = mg_image::Rgba::new(2, 1);
    img.data.copy_from_slice(&[128, 128, 128, 255, 90, 90, 90, 255]);
    mg_image::write_tga(&img)
}

fn key(name: &str) -> ResKey {
    ResKey::from_filename(name).unwrap()
}

/// The stand-in Viewer, in `dir`: a script that writes each argument on a
/// line of `started.txt` (whole, by a rename) and ends; and that file.
fn stand_in(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let program = dir.join("stand-in-viewer");
    let record = dir.join("started.txt");
    let part = dir.join("started.part");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}' && mv '{}' '{}'\n",
        part.display(),
        part.display(),
        record.display()
    );
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    (program, record)
}

/// The arguments the stand-in was started with, waited for (a deadline,
/// not a count of frames).
fn started(record: &std::path::Path) -> Vec<String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    loop {
        if let Ok(text) = std::fs::read_to_string(record) {
            return text.lines().map(str::to_string).collect();
        }
        assert!(std::time::Instant::now() < deadline, "the stand-in Viewer was not started");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// A window on a module of ours (a placeable blueprint of the hak's
/// model, `zz_rockbp`), over a load order of ours: the hak `zz_rocks`
/// (the model, its texture, and a placeables.2da whose row 0 is the
/// model) over the game's (a texture of the game's own); the Viewer the
/// stand-in, named in Options, its scratch folders in `dir`.
fn viewer_app(dir: &std::path::Path) -> (Moonglow, std::path::PathBuf) {
    use mg_resman::{LayerClass, MemContainer, ResMan, priority};
    let path = sample_module(dir);
    let mut m = Module::open(&path).unwrap();
    let mut bp = Gff::new(*b"UTP ");
    bp.root.set("TemplateResRef", mg_gff::Value::resref(ResRef::from_str("zz_rockbp").unwrap()));
    bp.root.set("Tag", mg_gff::Value::String(b"ROCK".to_vec()));
    bp.root.set("Appearance", mg_gff::Value::Dword(0));
    m.set(key("zz_rockbp.utp"), bp.to_bytes().unwrap());
    m.save().unwrap();
    let mut hak = MemContainer::new();
    hak.insert(key("zz_rock.mdl"), ROCK_MDL.as_bytes());
    hak.insert(key("zz_stone.tga"), tga());
    hak.insert(key("placeables.2da"), &b"2DA V2.0\n\n Label ModelName\n0 Rock zz_rock\n"[..]);
    let mut stock = MemContainer::new();
    stock.insert(key("zz_game.tga"), tga());
    let mut rm = ResMan::new();
    rm.add(priority::KEY, "key:base", LayerClass::Key, stock);
    let tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.game = Some(std::sync::Arc::new(mg_rules::GameData::new(rm, tlk)));
    app.open_module(&path);
    // (The hak among the module's, as the module's hak list puts it, after
    // the module is opened, which makes its load order anew.)
    let game = std::sync::Arc::get_mut(app.game.as_mut().unwrap()).expect("the window's alone");
    game.resman.add(priority::HAK_USER, "hak:zz_rocks", LayerClass::Erf, hak);
    let (program, record) = stand_in(dir);
    app.settings.moonglow_viewer = Some(program);
    app.viewer.scratch = Some(dir.join("scratch"));
    app.find_viewer();
    (app, record)
}

/// A right click on the row `label` (the pointer brought to it first).
fn right_click(h: &mut Harness<'_, Moonglow>, label: &str) {
    h.get_by_label(label).hover();
    h.run_steps(1);
    h.get_by_label(label).click_secondary();
    h.run_steps(3);
}

/// The blueprint's row in the module tree.
const BLUEPRINT: &str = "zz_rockbp.utp";

/// The module tree shown, its Placeables unfolded.
fn module_tree(h: &mut Harness<'_, Moonglow>) {
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Module));
    settle(h);
    if h.query_by_label(BLUEPRINT).is_none() {
        h.get_by_label("Placeables (1)").click();
        settle(h);
    }
}

/// The menu open, closed (Escape).
fn close_menu(h: &mut Harness<'_, Moonglow>) {
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
}

/// Whether the open menu has the item, and whether it is enabled.
fn item(h: &Harness<'_, Moonglow>) -> Option<bool> {
    h.query_by_label(LABEL).map(|n| !n.accesskit_node().is_disabled())
}

/// The Resources panel, the module tree, and the palette offer it with a
/// Viewer found, grayed on a resource it does not read (a 2DA), and hide
/// it with none found (the Options path cleared, Options closed).
#[test]
fn the_menus_offer_it_with_a_viewer_and_hide_it_without() {
    let dir = mg_testkit::scratch_dir("ui-open-in-viewer-menus");
    let (mut app, _) = viewer_app(&dir);
    show_resources(&mut app);
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    assert!(h.state().viewer_found(), "the stand-in found at the Options path");
    // Resources: a model, a texture, and the hak's 2DA (grayed).
    for (row, enabled) in [("zz_rock.mdl", true), ("zz_stone.tga", true), ("placeables.2da", false)]
    {
        right_click(&mut h, row);
        assert_eq!(item(&h), Some(enabled), "{row}'s menu");
        close_menu(&mut h);
    }
    // The module tree: the blueprint.
    module_tree(&mut h);
    right_click(&mut h, BLUEPRINT);
    assert_eq!(item(&h), Some(true), "the module tree's blueprint");
    close_menu(&mut h);
    // No Viewer: none of them has it.
    h.state_mut().settings.moonglow_viewer = None;
    h.state_mut().find_viewer();
    assert!(!h.state().viewer_found());
    right_click(&mut h, BLUEPRINT);
    assert_eq!(item(&h), None, "the blueprint's menu without a Viewer");
    close_menu(&mut h);
    show_resources(h.state_mut());
    settle(&mut h);
    right_click(&mut h, "zz_rock.mdl");
    assert_eq!(item(&h), None, "the model's menu without a Viewer");
    close_menu(&mut h);
}

/// A click on a model of the hak's starts the stand-in on the model in a
/// new scratch folder, with the hak's texture beside it; a blueprint
/// edited and not saved is written as the editor has it, with the hak's
/// placeables.2da its look reads.
#[test]
fn a_click_starts_the_viewer_on_a_folder_of_the_item_and_its_files() {
    let dir = mg_testkit::scratch_dir("ui-open-in-viewer-click");
    let (mut app, record) = viewer_app(&dir);
    show_resources(&mut app);
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    right_click(&mut h, "zz_rock.mdl");
    h.get_by_label(LABEL).click();
    settle(&mut h);
    let args = started(&record);
    assert_eq!(args.len(), 1, "one argument, the item's path: {args:?}");
    let item = std::path::PathBuf::from(&args[0]);
    assert_eq!(item.file_name().unwrap(), "zz_rock.mdl");
    assert!(item.starts_with(dir.join("scratch")), "{item:?}");
    let folder = item.parent().unwrap();
    assert_eq!(std::fs::read(&item).unwrap(), ROCK_MDL.as_bytes());
    assert_eq!(std::fs::read(folder.join("zz_stone.tga")).unwrap(), tga(), "the hak's texture");
    assert!(!folder.join("zz_game.tga").exists(), "not the game's own");
    std::fs::remove_file(&record).unwrap();

    // The blueprint's Tag changed and not saved: the folder has it so.
    let bp = key("zz_rockbp.utp");
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Tag",
        vec![mg_edit::Edit::SetField {
            key: bp,
            path: mg_edit::GffPath::root(),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"EDITED".to_vec())),
        }],
    )));
    settle(&mut h);
    module_tree(&mut h);
    right_click(&mut h, BLUEPRINT);
    h.get_by_label(LABEL).click();
    settle(&mut h);
    let args = started(&record);
    let item = std::path::PathBuf::from(&args[0]);
    assert_eq!(item.file_name().unwrap(), "zz_rockbp.utp");
    let written = Gff::read(&std::fs::read(&item).unwrap()).unwrap();
    assert_eq!(written.root.string("Tag"), Some(&b"EDITED"[..]), "the unsaved edit");
    let folder = item.parent().unwrap();
    for f in ["zz_rock.mdl", "zz_stone.tga", "placeables.2da"] {
        assert!(folder.join(f).exists(), "{f} beside the blueprint");
    }
    let on_disk = Module::open(&h.state().module_path().unwrap()).unwrap();
    let saved = Gff::read(on_disk.get(&bp).unwrap()).unwrap();
    assert_eq!(saved.root.string("Tag"), Some(&b"ROCK"[..]), "the module's file as it was");
}

/// The hak editor's list offers it on a model of the hak being edited
/// (grayed on a text file), and a click opens the model as the hak has
/// it, with its texture; the Appearance Gallery's picture of a placeable
/// row offers it too, and opens a blueprint made for the row, with the
/// model and the table that give it its look.
#[test]
fn the_hak_editor_and_the_appearance_gallery_offer_it() {
    use mg_module::hak_edit::{Hak, Source};
    let dir = mg_testkit::scratch_dir("ui-open-in-viewer-hak");
    let (app, record) = viewer_app(&dir);
    let path = dir.join("zz_edit.hak");
    let mut hak = Hak::new();
    let items = vec![
        (
            key("zz_cliff.mdl"),
            Source::Bytes(ROCK_MDL.replace("zz_rock", "zz_cliff").into_bytes().into()),
        ),
        (key("zz_stone.tga"), Source::Bytes(tga().into())),
        (key("zz_notes.txt"), Source::Bytes(b"Notes of ours.".to_vec().into())),
    ];
    hak.add_sources(items).unwrap();
    hak.save(Some(&path)).unwrap();
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    mg_ui::hak_view::open_at(h.state_mut(), &path).expect("opened");
    settle(&mut h);
    right_click(&mut h, "zz_notes.txt");
    assert_eq!(item(&h), Some(false), "grayed on a text file");
    close_menu(&mut h);
    right_click(&mut h, "zz_cliff.mdl");
    assert_eq!(item(&h), Some(true), "on the hak's model");
    h.get_by_label(LABEL).click();
    settle(&mut h);
    let item_path = std::path::PathBuf::from(&started(&record)[0]);
    assert_eq!(item_path.file_name().unwrap(), "zz_cliff.mdl");
    assert!(item_path.with_file_name("zz_stone.tga").exists(), "the hak's texture");
    std::fs::remove_file(&record).unwrap();

    // The Appearance Gallery: placeables.2da's row 0, the hak's rock.
    crate::appearance_tab::open_gallery(&mut h);
    crate::appearance_tab::kind(&mut h, mg_ui::appearance_gallery::Kind::Placeable);
    let cells = crate::appearance_tab::cells_of(&h, "Placeables");
    // (Places from 1: row 0, the table's one row, is the first.)
    let at = cells.first().expect("row 0's picture").1.center();
    right_click_at(&mut h, at);
    assert_eq!(item(&h), Some(true), "the gallery's picture");
    h.get_by_label(LABEL).click();
    settle(&mut h);
    let item_path = std::path::PathBuf::from(&started(&record)[0]);
    assert_eq!(item_path.file_name().unwrap(), "placeables_0.utp");
    let made = Gff::read(&std::fs::read(&item_path).unwrap()).unwrap();
    assert_eq!(made.file_type, *b"UTP ");
    assert_eq!(made.root.integer("Appearance"), Some(0));
    for f in ["zz_rock.mdl", "zz_stone.tga", "placeables.2da"] {
        assert!(item_path.with_file_name(f).exists(), "{f} beside the row's blueprint");
    }
    std::fs::remove_file(&record).unwrap();

    // The row chosen: its Appearance panel's Textures list has it too.
    h.hover_at(at);
    h.run_steps(1);
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        let modifiers = egui::Modifiers::NONE;
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    settle(&mut h);
    let at = text_at(&mut h, "zz_stone");
    right_click_at(&mut h, at);
    assert_eq!(item(&h), Some(true), "the Textures list's texture");
    h.get_by_label(LABEL).click();
    settle(&mut h);
    let item_path = std::path::PathBuf::from(&started(&record)[0]);
    assert_eq!(item_path.file_name().unwrap(), "zz_stone.tga");

    // No Viewer: the picture has no menu, so no item.
    h.state_mut().settings.moonglow_viewer = None;
    h.state_mut().find_viewer();
    right_click_at(&mut h, at);
    assert_eq!(item(&h), None, "the gallery's picture without a Viewer");
}

/// Where the text `words` is drawn (a label's words are its value),
/// waited for: a list read on a thread of its own comes a few frames on.
fn text_at(h: &mut Harness<'_, Moonglow>, words: &str) -> egui::Pos2 {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.value().as_deref() == Some(words);
    while h.query_all_by(is).next().is_none() {
        assert!(std::time::Instant::now() < until, "no text {words}");
        h.run_steps(1);
    }
    // (In sight first: a list in a scroll area may run below it.)
    h.query_all_by(is).next().unwrap().scroll_to_me();
    h.run_steps(3);
    h.query_all_by(is).next().unwrap().rect().center()
}

/// A right click at `at` (the pointer brought there first).
fn right_click_at(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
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

/// Options' OK looks for the Viewer again: a window with none found
/// finds the stand-in once its path is typed in Options and OK clicked.
#[test]
fn options_ok_looks_for_the_viewer_again() {
    let dir = mg_testkit::scratch_dir("ui-open-in-viewer-options");
    let (mut app, _) = viewer_app(&dir);
    let program = app.settings.moonglow_viewer.take().unwrap();
    app.find_viewer();
    assert!(!app.viewer_found());
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    settle(&mut h);
    h.state_mut().options.as_mut().expect("Options open").moonglow_viewer =
        program.display().to_string();
    h.get_by_label("Options header").get_by_label("OK").click();
    settle(&mut h);
    assert!(h.state().options.is_none(), "Options closed");
    assert_eq!(h.state().settings.moonglow_viewer.as_deref(), Some(program.as_path()));
    assert!(h.state().viewer_found(), "looked for again as Options closed");
}

/// The stand-in named in Options and the scratch folders in `dir`, for
/// a window made elsewhere.
fn give_viewer(app: &mut Moonglow, dir: &std::path::Path) -> std::path::PathBuf {
    let (program, record) = stand_in(dir);
    app.settings.moonglow_viewer = Some(program);
    app.viewer.scratch = Some(dir.join("scratch"));
    app.find_viewer();
    record
}

/// The palette offers it on the game's placeable blueprint (grayed on a
/// waypoint's, which the Viewer does not read), and the area view on a
/// placed chest, which opens as a blueprint of the chest as it is placed
/// (its own Tag), the module's file left as it was. On the game's own
/// content: skipped without the game or a GPU.
#[test]
fn the_palette_and_a_placed_object_in_the_area_view_offer_it() {
    use glam::Vec3;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::palette::BlueprintKind;
    let Some((mut h, area)) = area_harness("open-in-viewer-area") else { return };
    let dir = mg_testkit::scratch_dir("ui-open-in-viewer-area");
    let record = give_viewer(h.state_mut(), &dir);
    let git_key = ResKey::new(area, ResType::GIT);
    let game = h.state().game.clone().unwrap();
    let read = |name: &str, t: ResType| {
        Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
    };
    {
        let items = |r: ResRef| {
            Gff::read(&game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?).ok().map(|g| g.root)
        };
        let placing = Placing { game: &game, item: &items };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let mut chest =
            instance(&placing, ResType::UTP, &read("plc_chest1", ResType::UTP), at, &[]).unwrap();
        chest.set("Tag", mg_gff::Value::String(b"ZZ_PLACED_CHEST".to_vec()));
        let (list, _) = mg_module::instances::git_list(ResType::UTP).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: list.into(),
            index: 0,
            item: chest,
        };
        h.state_mut()
            .actions
            .push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    h.run_steps(3);

    // The palette: the game's chest, and a waypoint's blueprint grayed.
    let name_of = |name: &str, t: ResType| {
        let root = read(name, t);
        let label = if t == ResType::UTW { "LocalizedName" } else { "LocName" };
        game.locstring(root.locstring(label).unwrap()).unwrap()
    };
    for (kind, resref, t, enabled) in [
        (BlueprintKind::Placeable, "plc_chest1", ResType::UTP, true),
        (BlueprintKind::Waypoint, "nw_wp_tavern", ResType::UTW, false),
    ] {
        let name = name_of(resref, t);
        {
            let app = h.state_mut();
            show_palette(app);
            app.palette.kind = kind;
            app.palette.tiles = false;
            app.palette.custom = false;
            app.palette.filter = resref.into();
        }
        settle(&mut h);
        palette_row(&h, &name).click_secondary();
        settle(&mut h);
        assert_eq!(item(&h), Some(enabled), "the palette's {resref}");
        close_menu(&mut h);
    }

    // The area view: the chest as placed.
    let at = screen(&h, area, Vec3::new(12.0, 30.0, 0.3));
    right_click_at(&mut h, at);
    assert_eq!(item(&h), Some(true), "the placed chest's menu");
    h.get_by_label(LABEL).click();
    settle(&mut h);
    let item_path = std::path::PathBuf::from(&started(&record)[0]);
    assert_eq!(item_path.extension().unwrap(), "utp", "{item_path:?}");
    let made = Gff::read(&std::fs::read(&item_path).unwrap()).unwrap();
    assert_eq!(made.root.string("Tag"), Some(&b"ZZ_PLACED_CHEST"[..]), "as it is placed");
    let module = &h.state().ws.as_ref().unwrap().module;
    let name = item_path.file_name().unwrap().to_string_lossy().into_owned();
    assert!(!module.contains(&key(&name)), "the blueprint kept out of the module");

    // A tile's textures list (the tile's view): a texture of its model.
    let tileset = ResRef::from_str("ttr01").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Tile { tileset, tile: 10 }));
    h.run_steps(4);
    settle(&mut h);
    let set = h.state().tileset(tileset).expect("ttr01");
    let name = &set.tiles[10].model;
    let model = game.resman.get(&ResKey::parse(name, ResType::MDL).unwrap()).unwrap();
    let model = mg_mdl::Model::read(&model).unwrap();
    let uses = mg_preview::replaceable::uses(&game, &model, None);
    let first = uses.iter().map(|u| u.name.clone()).min().expect("a texture");
    let at = text_at(&mut h, &first);
    right_click_at(&mut h, at);
    assert_eq!(item(&h), Some(true), "the tile's texture {first}");
}

/// The same placed object from either list, as placed, even when its
/// kind is hidden and the filter leaves it first instead of third.
#[test]
fn placed_rows_open_one_original_instance_without_revealing_it() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = crate::outliner::outliner_harness("viewer-rows", 3) else { return };
    let dir = mg_testkit::scratch_dir("viewer-rows-program");
    let out = |h: &Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(mg_ui::OUTLINER).get_by_label_contains(label).rect().center()
    };
    h.get_by_label(mg_ui::OUTLINER).get_by_label("Expand All").click();
    settle(&mut h);
    let at = out(&h, "tag CHEST_02");
    right_click_at(&mut h, at);
    assert_eq!(item(&h), None);
    close_menu(&mut h);
    let record = give_viewer(h.state_mut(), &dir);
    let at = h
        .get_by_label(mg_ui::OUTLINER)
        .query_all_by_label_contains("tag NW_WAYPOINT001")
        .next()
        .unwrap()
        .rect()
        .center();
    right_click_at(&mut h, at);
    assert_eq!(item(&h), None, "no model for a waypoint");
    close_menu(&mut h);
    h.get_by_label(mg_ui::OUTLINER).get_by_label_contains("tag CHEST_00").click();
    settle(&mut h);
    h.get_by_label(mg_ui::OUTLINER)
        .get_by_label_contains("tag CHEST_01")
        .click_modifiers(egui::Modifiers::COMMAND);
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].selection.len(), 2);
    let at = out(&h, "tag CHEST_01");
    right_click_at(&mut h, at);
    assert_eq!(item(&h), None, "no batch handoff");
    close_menu(&mut h);
    h.get_by_label(mg_ui::OUTLINER).get_by_label("Show Placeables").click();
    settle(&mut h);
    for tree in [false, true] {
        let at = if tree {
            tall_tree(&mut h);
            h.state_mut().settings.tree_tags = true;
            type_into_tree_filter(&mut h, "CHEST_02");
            h.get_by_label("Module Tree Rows").get_by_label_contains("CHEST_02").rect().center()
        } else {
            out(&h, "tag CHEST_02")
        };
        let before = h.state().area_views[&area].selection.clone();
        right_click_at(&mut h, at);
        assert_eq!(item(&h), Some(true), "tree {tree}");
        h.get_by_label(LABEL).click();
        settle(&mut h);
        let made = Gff::read(&std::fs::read(&started(&record)[0]).unwrap()).unwrap();
        std::fs::remove_file(&record).unwrap();
        assert_eq!(made.root.string("Tag"), Some(&b"CHEST_02"[..]));
        let view = &h.state().area_views[&area];
        assert!(!view.show[ObjectKind::Placeable.index()]);
        assert_eq!(view.selection, before);
    }
}

#[test]
fn a_read_only_placed_object_can_still_be_viewed() {
    let Some((mut h, _)) = read_only_area_ui_harness("viewer-read-only") else { return };
    unfold_left_dock(&mut h);
    give_viewer(h.state_mut(), &mg_testkit::scratch_dir("viewer-read-only-program"));
    h.get_by_label(mg_ui::OUTLINER).get_by_label("1 placeable").click();
    settle(&mut h);
    let at = h.get_by_label(mg_ui::OUTLINER).get_by_label_contains("tag ").rect().center();
    right_click_at(&mut h, at);
    assert_eq!(item(&h), Some(true));
}
