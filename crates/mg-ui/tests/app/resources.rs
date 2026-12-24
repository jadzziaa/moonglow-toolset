//! Resources: the resource browser, override and haks, the hak editor,
//! models and the generic editor's raw fields.

use crate::common::*;

#[test]
fn reload_resources_picks_up_new_files_in_override() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-reload");
    let user = user_folder(&dir, &["override"]);
    let path = sample_module(&dir);
    let mut app = game_app(&root, Some(user.clone()));
    app.open_module(&path);
    let key = ResKey::parse("mg_reload_test", ResType::TWODA).unwrap();
    assert!(!app.game.as_deref().unwrap().resman.contains(&key));
    std::fs::write(user.join("override/mg_reload_test.2da"), "2DA V2.0\n\n   Label\n0  x\n")
        .unwrap();
    app.run(mg_ui::Action::ReloadResources);
    assert!(app.game.as_deref().unwrap().resman.contains(&key), "{:?}", app.log.entries);
    assert!(app.log.entries.iter().any(|(_, m)| m == "Reloaded override"), "{:?}", app.log.entries);
    app.run(mg_ui::Action::ReloadResources);
    assert!(app.log.entries.iter().any(|(_, m)| m == "Reload Resources: nothing changed"));
}

/// The override folder is watched off the window's thread: a file new to
/// it is the game data's within a few seconds, without being asked for,
/// and nothing is read again while nothing changed.
#[test]
fn a_file_new_to_the_override_is_seen_by_the_watch() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-reload-watch");
    let user = user_folder(&dir, &["override"]);
    let mut app = game_app(&root, Some(user.clone()));
    let key = ResKey::parse("mg_watch_test", ResType::TWODA).unwrap();
    // (The watch begins; what it says at its start finds nothing changed.)
    app.reload_changed_content();
    std::thread::sleep(std::time::Duration::from_millis(300));
    app.reload_changed_content();
    assert!(!app.log.entries.iter().any(|(_, m)| m.starts_with("Reloaded")));
    std::fs::write(user.join("override/mg_watch_test.2da"), "2DA V2.0\n\n   Label\n0  x\n")
        .unwrap();
    let had = |app: &Moonglow| app.game.as_deref().unwrap().resman.contains(&key);
    for _ in 0..80 {
        if had(&app) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        app.reload_changed_content();
    }
    assert!(had(&app), "{:?}", app.log.entries);
    assert!(app.log.entries.iter().any(|(_, m)| m == "Reloaded override"));
}

#[test]
fn browse_view_and_copy_a_game_resource() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-browser");
    let path = sample_module(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let dialogs = NoDialogs { folders: vec![out.clone()], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.open_module(&path);
    let mut h = window_harness(app);
    show_resources(h.state_mut());
    h.run();
    // Those listed go out as loose files.
    h.state_mut().browser.filter = "nw_it_torch00".into();
    h.run();
    h.get_by_label_contains("as Files…").click();
    h.run();
    assert!(out.join("nw_it_torch001.uti").is_file());
    // The module's own script is listed from the module layer.
    h.state_mut().browser.filter = "hello".into();
    h.run();
    h.get_by_label("hello.nss");
    h.get_by_label("module");

    // A game blueprint: listed from the keys, viewed read-only, copied in.
    h.state_mut().browser.filter = "nw_it_torch001".into();
    h.run();
    h.get_by_label("nw_it_torch001.uti").click_secondary();
    h.run();
    // The row's menu in the shared groups: what opens it (a game resource is
    // only viewed), then what writes it out.
    assert_eq!(menu_items(&h, "Save As…"), ["View", "Preview", "Save As…"]);
    popup_item(&h, "View").click();
    h.run();
    let key = ResKey::parse("nw_it_torch001", ResType::UTI).unwrap();
    assert!(h.state().dock.find_tab(&Tab::Resource(key)).is_some());
    h.get_by_label("LocalizedName");
    h.get_by_label("Copy to Module").click();
    h.run();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key));
    assert!(
        h.state().dock.find_tab(&Tab::Blueprint(key)).is_some(),
        "the copy opens in its editor"
    );
}

/// The browser's Export as Files asks before it writes over files the
/// folder has (it replaced them unasked), as a model's Export Files and
/// the hak editor do (the review of November 2026, D19).
#[test]
fn export_as_files_asks_about_files_there() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-browser-export-there");
    let path = sample_module(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let dialogs =
        NoDialogs { folders: vec![out.clone(), out.clone(), out.clone()], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.open_module(&path);
    let mut h = window_harness(app);
    show_resources(h.state_mut());
    h.run();
    h.state_mut().browser.filter = "nw_it_torch00".into();
    h.run();
    h.get_by_label_contains("as Files…").click();
    settle(&mut h);
    let torch = out.join("nw_it_torch001.uti");
    let exported = std::fs::read(&torch).expect("written, nothing asked");
    assert!(h.query_by_label("Files Already in the Folder").is_none());
    // Changed since, and exported again: asked, and left with Skip Those.
    std::fs::write(&torch, "mine").unwrap();
    h.get_by_label_contains("as Files…").click();
    settle(&mut h);
    h.get_by_label("Files Already in the Folder");
    assert_eq!(std::fs::read(&torch).unwrap(), b"mine", "nothing written before the answer");
    h.get_by_label("Skip Those").click();
    settle(&mut h);
    assert_eq!(std::fs::read(&torch).unwrap(), b"mine");
    // Replaced when told to.
    h.get_by_label_contains("as Files…").click();
    settle(&mut h);
    h.get_by_label_contains("Replace ").click();
    settle(&mut h);
    assert_eq!(std::fs::read(&torch).unwrap(), exported);
}

/// A module with two haks of our own in `user`'s hak folder, each with a
/// portraits.2da (its one row's label the hak's name), the first over
/// the second.
pub(crate) fn module_with_two_tables(
    dir: &std::path::Path,
    user: &std::path::Path,
) -> std::path::PathBuf {
    std::fs::create_dir_all(user.join("hak")).unwrap();
    for name in ["mg_top", "mg_low"] {
        let mut w = mg_erf::ErfWriter::new(*b"HAK ");
        let table = format!("2DA V2.0\n\n LABEL\n0 {name}\n").into_bytes();
        w.add(ResRef::from_str("portraits").unwrap(), ResType::TWODA, table).unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), w.to_bytes().unwrap()).unwrap();
    }
    let path = sample_module(dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    for h in ["mg_top", "mg_low"] {
        let mut s = ifo::MOD_HAK_LIST.new_item();
        s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(h));
        info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
    }
    m.set_info(&info).unwrap();
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    path
}

/// A hak's table is edited by the window's own buttons and menus, on a
/// module with two haks that have it: the lower copy's Edit in its hak,
/// the hak editor's Edit Table, Take Rows from the other hak's copy, and
/// the copy the game reads by Edit… › The Table of its hak.
#[test]
fn a_hak_s_table_is_edited_by_the_window_s_own_buttons() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-table-buttons");
    let user = dir.join("user");
    let path = module_with_two_tables(&dir, &user);
    let mut app = game_app(&root, Some(user.clone()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1400.0, 900.0);
    show_resources(h.state_mut());
    h.state_mut().browser.filter = "portraits".into();
    h.state_mut().browser.restypes = [ResType::TWODA].into();
    h.run();
    let key = ResKey::parse("portraits", ResType::TWODA).unwrap();
    let hak_of = |h: &Harness<'_, Moonglow>, name: &str| {
        let file = user.join(format!("hak/{name}.hak"));
        h.state().haks.iter().find(|d| d.hak.path.as_deref() == Some(&file)).map(|d| d.id)
    };
    let table_in = |h: &Harness<'_, Moonglow>, hak: u32| {
        let home = mg_ui::table_view::Home::Hak(hak);
        h.state().tables.iter().find(|d| d.key == key && d.home == home).map(|d| d.id)
    };

    // The lower hak's copy, opened from its row: Edit in mg_low.hak opens
    // the hak in the hak editor and its table in the 2DA editor.
    let rows: Vec<_> = h.get_all_by_label("portraits.2da").collect();
    rows[1].click_secondary();
    h.run();
    popup_item(&h, "View").click();
    h.run();
    h.get_by_label("Edit in mg_low.hak").click();
    h.run_steps(3);
    let low = hak_of(&h, "mg_low").expect("mg_low in the hak editor");
    let id = table_in(&h, low).expect("its table in the 2DA editor");
    assert_eq!(table_of(&h, id).get(0, "LABEL"), Some("mg_low"));
    // Closed, and opened again by the hak editor's Edit Table.
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Table(id)]));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Hak(low)));
    h.run_steps(3);
    assert!(table_in(&h, low).is_none());
    h.get_all_by_label("portraits.2da").last().expect("the hak's row").click_secondary();
    h.run();
    h.get_by_label("Edit Table").click();
    h.run_steps(3);
    let id = table_in(&h, low).expect("opened by Edit Table");

    // Take Rows from the other hak's copy (the first offered): its row 0,
    // changed in both against the game's, ticked and taken.
    table_click(&mut h, "Take Rows…");
    // (mg_top's copy has one row: nothing new.)
    h.get_by_label_contains("0 new, 0 changed there, 1 changed in both");
    h.get_by_label("Row 0").click();
    h.run_steps(2);
    h.get_by_label("Take 1 Rows").click();
    h.run_steps(3);
    assert_eq!(table_of(&h, id).get(0, "LABEL"), Some("mg_top"), "taken from mg_top's copy");

    // The copy the game reads (mg_top's), opened: Edit… › The Table of
    // mg_top.hak.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Resource(key)));
    h.run_steps(3);
    h.get_by_label("Edit…").click();
    h.run();
    h.get_by_label("The Table of mg_top.hak").click();
    h.run_steps(3);
    let top = hak_of(&h, "mg_top").expect("mg_top in the hak editor");
    let id = table_in(&h, top).expect("its table in the 2DA editor");
    assert_eq!(table_of(&h, id).get(0, "LABEL"), Some("mg_top"));
}

/// The resource browser lists every copy of a resource: the one the game
/// reads, and under it those it overrides, each opened, copied to the
/// module and saved as its layer has it (a builder's report: of a
/// portraits.2da in two haks, only the higher was found).
#[test]
fn the_browser_lists_the_copies_a_higher_layer_overrides() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-browser-copies");
    let user = dir.join("user");
    let path = module_with_two_tables(&dir, &user);
    let saved = dir.join("saved.2da");
    let exported = dir.join("exported");
    let dialogs = NoDialogs {
        save: vec![saved.clone()],
        folders: vec![exported.clone()],
        ..Default::default()
    };
    let mut app = game_app_with(&root, Some(user), dialogs);
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    show_resources(h.state_mut());
    h.state_mut().browser.filter = "portraits".into();
    h.state_mut().browser.restypes = [ResType::TWODA].into();
    h.run();
    // The hak the game reads it from, then the other hak's and the game's,
    // overridden by it.
    h.get_by_label("hak:mg_top");
    h.get_by_label("hak:mg_low, overridden by hak:mg_top");
    let game = h.query_all_by_label_contains(", overridden by hak:mg_top").count();
    assert!(game >= 2, "the game's own too ({game})");
    h.get_by_label_contains("1 of ");
    h.get_by_label_contains(&format!("{game} overridden copies"));
    let rows: Vec<_> = h.get_all_by_label("portraits.2da").collect();
    assert_eq!(rows.len(), 1 + game, "a row a copy");

    // The lower hak's, opened: its own row, said to be overridden.
    rows[1].click_secondary();
    h.run();
    popup_item(&h, "View").click();
    h.run();
    let key = ResKey::parse("portraits", ResType::TWODA).unwrap();
    let tab = Tab::ResourceCopy { key, layer: "hak:mg_low".into() };
    assert!(h.state().dock.find_tab(&tab).is_some());
    // A plugin sees it open, with its layer, once it is in front (a click
    // in it).
    let at = h.get_by_label("mg_low").rect().center();
    click_pos(&h, at);
    h.run_steps(2);
    let copy = mg_plugin::Selected::Copy { key, layer: "hak:mg_low".into() };
    assert_eq!(h.state().plugin_open(), Some(copy));
    h.get_by_label("mg_low");
    assert!(h.query_by_label("mg_top").is_none(), "the lower hak's copy, not the higher's");
    h.get_by_label("Overridden by hak:mg_top, whose copy the game reads.");
    // Copied to the module, as that hak has it; and saved.
    h.get_by_label("Copy to Module").click();
    h.run();
    let module = &h.state().ws.as_ref().unwrap().module;
    let data = module.get(&key).unwrap();
    assert!(String::from_utf8_lossy(data).contains("mg_low"));
    h.get_by_label("Save As…").click();
    h.run();
    assert!(std::fs::read_to_string(&saved).unwrap().contains("mg_low"));

    // Exported as files: the copy the game reads, and each it overrides
    // in a folder of its layer's.
    close_tab(h.state_mut(), &tab);
    show_resources(h.state_mut());
    h.run();
    h.get_by_label_contains("as Files…").click();
    h.run();
    let read = |p: &str| std::fs::read_to_string(exported.join(p)).unwrap_or_default();
    assert!(read("portraits.2da").contains("mg_top"), "the one the game reads");
    assert!(read("hak_mg_low/portraits.2da").contains("mg_low"), "the lower hak's");
    let folders =
        std::fs::read_dir(&exported).unwrap().filter(|e| e.as_ref().unwrap().path().is_dir());
    assert_eq!(folders.count(), game, "a folder a copy overridden");
    let said = format!("{game} overridden copies in folders of their layers");
    assert!(h.state().log.entries.iter().any(|(_, m)| m.contains(&said)), "said");

    // Without the overridden copies: the one the game reads.
    show_resources(h.state_mut());
    h.state_mut().browser.show_copies = false;
    h.run();
    assert_eq!(h.query_all_by_label_contains(", overridden by ").count(), 0);
    h.get_by_label("hak:mg_top");
    // (The panel's count, and the Status Bar's while the panel is in use.)
    assert_eq!(h.query_all_by_label_contains("1 of ").count(), 2);
    let said = h.state().status_said().to_vec();
    assert!(said.iter().any(|c| c.starts_with("1 of ")), "{said:?}");
}

/// The resource browser's Preview shows an overridden copy as its layer
/// has it: the game's own model under one of ours in override (a builder's
/// report on 2.0.0: Preview showed only the copy the game reads).
#[test]
fn an_overridden_copy_is_previewed_as_its_layer_has_it() {
    for shaders in [false, true] {
        with_game_shaders(shaders, an_overridden_copy_is_previewed_as_its_layer_has_it_in);
    }
}

fn an_overridden_copy_is_previewed_as_its_layer_has_it_in() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-preview-copy");
    let user = user_folder(&dir, &["override"]);
    // Ours: a dummy and two quads.
    let quad = |name: &str, x: f32| {
        format!(
            "node trimesh {name}\n  parent plc_a01\n  bitmap white\n  verts 4\n    -1 1 0\n    \
             -1 -1 0\n    1 1 0\n    1 -1 0\n  tverts 4\n    0 1 0\n    0 0 0\n    1 1 0\n    \
             1 0 0\n  faces 2\n    0 1 2 1 0 1 2 1\n    3 2 1 1 3 2 1 1\n  position {x} 0 0\n\
             endnode\n"
        )
    };
    let ours = format!(
        "newmodel plc_a01\nsetsupermodel plc_a01 NULL\nclassification character\n\
         beginmodelgeom plc_a01\nnode dummy plc_a01\n  parent NULL\nendnode\n{}{}\
         endmodelgeom plc_a01\ndonemodel plc_a01\n",
        quad("left", -1.0),
        quad("right", 1.0)
    );
    std::fs::write(user.join("override/plc_a01.mdl"), ours).unwrap();
    let path = sample_module(&dir);
    let mut app = game_app(&root, Some(user));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(chosen_game_shaders());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    let rm = &app.game.as_deref().unwrap().resman;
    assert_eq!(rm.origin(&key), Some("override"));
    let game_layer = rm.copies(&key).into_iter().nth(1).map(|i| rm.layers()[i].label.clone());
    let game_layer = game_layer.expect("the game's own under it");
    show_resources(&mut app);
    app.browser.filter = "plc_a01".into();
    app.browser.restypes = [ResType::MDL].into();
    let mut h = gpu_harness(app, rs, 1100.0, 800.0);
    h.run();
    // The game's copy's row, under ours: its menu has Preview.
    let rows: Vec<_> = h.get_all_by_label("plc_a01.mdl").collect();
    assert!(rows.len() >= 2, "ours and the game's");
    rows[1].click_secondary();
    h.run();
    apart(&h, "Preview").click();
    h.run();
    let tab = Tab::ModelCopy { key, layer: game_layer.clone() };
    assert!(h.state().dock.find_tab(&tab).is_some(), "the copy's viewer");
    // A plugin sees it open, with its layer, once it is in front.
    let at = h.query_all_by_label_contains(" nodes, ").next().unwrap().rect().center();
    click_pos(&h, at);
    h.run_steps(2);
    let copy = mg_plugin::Selected::Copy { key, layer: game_layer.clone() };
    assert_eq!(h.state().plugin_open(), Some(copy), "a plugin sees it open, with its layer");
    // (What the viewer says of the model: `PLC_A01: 22 nodes, 12 meshes`.)
    let said = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let node = |n: egui_kittest::Node<'_>| n.accesskit_node().value();
        h.query_all_by_label_contains(" nodes, ").filter_map(node).collect()
    };
    let ours = |h: &Harness<'_, Moonglow>| {
        said(h).iter().any(|s| s.to_lowercase() == "plc_a01: 3 nodes, 2 meshes")
    };
    assert_eq!(said(&h).len(), 1, "a model shown");
    assert!(!ours(&h), "the game's model, not ours: {:?}", said(&h));
    assert!(h.state().model_views.keys().any(|s| s.to_string().ends_with(&game_layer))); // The model the game reads, ours, in the viewer of the resource.
    close_tab(h.state_mut(), &tab);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    h.run();
    assert!(ours(&h), "ours, which overrides it");
}

/// Whether `app`'s game data has the two haks of [`module_with_two_tables`]
/// layered, the higher read first, without the log saying that they could
/// not be.
fn has_the_two_haks(app: &Moonglow) -> Result<(), String> {
    let game = app.game.as_deref().ok_or("no game data")?;
    let labels: Vec<&str> = game.resman.layers().iter().map(|l| l.label.as_str()).collect();
    let key = ResKey::parse("portraits", ResType::TWODA).unwrap();
    let origin = game.resman.origin(&key);
    let refused = app.log.entries.iter().any(|(_, m)| m.contains("could not be added"));
    let both = labels.contains(&"hak:mg_top") && labels.contains(&"hak:mg_low");
    if !both || origin != Some("hak:mg_top") || refused {
        return Err(format!(
            "layers {labels:?}, portraits.2da from {origin:?}; log {:?}",
            app.log.entries
        ));
    }
    Ok(())
}

/// The game data's layers of a module: its haks and itself.
fn module_layers(app: &Moonglow) -> Vec<String> {
    let game = app.game.as_deref().expect("the game data");
    (game.resman.layers().iter())
        .filter(|l| l.priority == mg_resman::priority::MODULE || l.label.starts_with("hak:"))
        .map(|l| l.label.clone())
        .collect()
}

/// A module's haks are layered into the game data when it is opened as the
/// lit check starts (`moonglow path/to/module.mod` opens it in the window's
/// first frame, the check's), and again once the check is done: a
/// builder's report on 2.13.1, where every module opened said its haks
/// "could not be added to the game data (it is in use)", closed and opened
/// again or not (the 3D views kept the game data the check had read).
#[test]
fn a_module_s_haks_are_layered_with_the_lit_check() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-haks-lit-check");
    let user = dir.join("user");
    let path = module_with_two_tables(&dir, &user);
    let mut app = game_app(&root, Some(user));
    app.set_render_state(rs.clone());
    // (As in the desktop app, where the check runs.)
    app.background_jobs = true;
    app.settings.no_last_area = true;
    app.actions.push(mg_ui::Action::OpenModule(path.clone()));
    let mut h = gpu_harness(app, rs, 1000.0, 800.0);
    h.step();
    has_the_two_haks(h.state()).unwrap();
    let started = std::time::Instant::now();
    while h.state().lit_check.found.is_none() {
        assert!(started.elapsed().as_secs() < 60, "the lit check never ended");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.step();
    }
    // Closed, and opened again.
    h.state_mut().close();
    assert_eq!(module_layers(h.state()), Vec::<String>::new());
    h.state_mut().open_module(&path);
    has_the_two_haks(h.state()).unwrap();
}

/// After an area has been drawn, its textures read apart from the window
/// (as in the desktop app): Reload Resources looks at the game data's
/// folders, Close takes the module's layers out of the game data, and the
/// next module opened has its haks layered (in 2.13.0 too, the second
/// module opened after an area had been viewed had none).
#[test]
fn a_module_s_haks_are_layered_after_an_area_was_drawn() {
    let dir = mg_testkit::scratch_dir("ui-haks-after-area");
    let user = dir.join("user");
    let path = module_with_two_tables(&dir, &user);
    let Some((mut app, rs, area)) =
        area_app("haks-after-area", "ttr01", None, 4, Some(user), &|_, _, _| {})
    else {
        return;
    };
    app.background_jobs = true;
    let mut h = area_gpu_harness(app, rs, 1100.0, 800.0);
    let started = std::time::Instant::now();
    let pictures = |app: &Moonglow| app.area_views.get(&area).map_or(0, |v| v.pictures);
    let pending = |app: &Moonglow| app.viewport.as_ref().unwrap().renderer.drawn.textures_pending;
    let reading = |app: &Moonglow| app.viewport.as_ref().unwrap().renderer.textures_read() > 0;
    // (The first picture, its textures read apart: some still to come,
    // as like as not.)
    while pictures(h.state()) == 0 || !reading(h.state()) {
        assert!(started.elapsed().as_secs() < 60, "the area was never drawn");
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.step();
    }
    let (was, waiting) = (pictures(h.state()), pending(h.state()));
    eprintln!("textures still to come as Reload Resources ran: {waiting}");
    h.state_mut().reload_resources(true);
    let entries = &h.state().log.entries;
    assert!(entries.iter().any(|(_, m)| m == "Reload Resources: nothing changed"), "{entries:?}");
    // The view draws on, with every texture: those asked for when the
    // views let go of the game data are asked for again.
    while pending(h.state()) > 0 || pictures(h.state()) == was {
        assert!(started.elapsed().as_secs() < 60, "textures never read: {}", pending(h.state()));
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.step();
    }
    // Closed: the area module's layer is gone.
    h.state_mut().close();
    assert_eq!(module_layers(h.state()), Vec::<String>::new());
    h.state_mut().settings.no_last_area = true;
    h.state_mut().open_module(&path);
    has_the_two_haks(h.state()).unwrap();
    // (And the area view of the next module draws as before.)
    h.run_steps(2);
}

/// A module closed while its area is still read on a thread of its own:
/// the window waits for the reading to let go of the game data, and the
/// next module's haks are layered.
#[test]
fn a_module_s_haks_are_layered_after_one_closed_while_its_area_was_read() {
    let dir = mg_testkit::scratch_dir("ui-haks-area-read");
    let user = dir.join("user");
    let path = module_with_two_tables(&dir, &user);
    let Some((mut app, rs, area)) =
        area_app("haks-area-read", "ttr01", None, 4, Some(user), &|_, _, _| {})
    else {
        return;
    };
    app.background_jobs = true;
    let mut h = area_gpu_harness(app, rs, 1100.0, 800.0);
    // (The tab opened, then the reading started.)
    h.run_steps(2);
    let read = h.state().area_views.get(&area).is_some_and(|v| v.pictures > 0);
    eprintln!("the area read before it was closed: {read}");
    h.state_mut().close();
    assert_eq!(module_layers(h.state()), Vec::<String>::new());
    h.state_mut().settings.no_last_area = true;
    h.state_mut().open_module(&path);
    has_the_two_haks(h.state()).unwrap();
}

/// An older module's single hak (`Mod_Hak`, and no list) is layered, as
/// `mg` layers it, and Module Properties says so rather than that the
/// module has none.
#[test]
fn an_older_module_s_single_hak_is_layered_and_said() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-older");
    let user = user_folder(&dir, &["hak"]);
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    let key = ResKey::parse("mg_older_hak", ResType::TWODA).unwrap();
    hak.add(key.resref, key.restype, b"2DA V2.0\n".to_vec()).unwrap();
    std::fs::write(user.join("hak/older.hak"), hak.to_bytes().unwrap()).unwrap();
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_HAK, ExoString::from("older"));
    m.set_info(&info).unwrap();
    m.save().unwrap();
    let mut app = game_app(&root, Some(user));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    assert!(app.game.as_ref().unwrap().resman.contains(&key), "the hak is layered");
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    page(&mut h, "Custom Content");
    h.run();
    h.get_by_label("Hak Files (0)");
    h.get_by_label_contains("names its hak, older, in the older single field (Mod_Hak)");
    assert!(h.query_by_label_contains("uses the game's own resources").is_none());
}

/// A hak's name is its file's bytes, as the game opens it
/// (`engine_hak_names`): a module naming `mg_ñhak` in Windows-1252 (0xF1)
/// has the hak whose file name has that byte layered, and Module
/// Properties shows the name it layered, found; a hak whose file is named
/// `ñ` in UTF-8 is offered by Add hak… under the name of those bytes and
/// added by them (both were `ñ` and 0xF1: the window wrote a name the
/// game doesn't open, and the layering read 0xF1 as no character).
#[cfg(unix)]
#[test]
fn a_hak_s_name_is_its_file_s_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-name-bytes");
    let user = user_folder(&dir, &["hak"]);
    let key = ResKey::parse("mg_cp_hak", ResType::TWODA).unwrap();
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    hak.add(key.resref, key.restype, b"2DA V2.0\n".to_vec()).unwrap();
    let file = std::ffi::OsStr::from_bytes(b"mg_\xf1hak.hak");
    std::fs::write(user.join("hak").join(file), hak.to_bytes().unwrap()).unwrap();
    let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
    std::fs::write(user.join("hak/mg_ñutf.hak"), empty).unwrap();
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    let mut item = ifo::MOD_HAK_LIST.new_item();
    item.write(&ifo::mod_hak_list::MOD_HAK, ExoString(b"mg_\xf1hak".to_vec()));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(item);
    m.set_info(&info).unwrap();
    m.save().unwrap();
    let mut app = game_app(&root, Some(user));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    assert!(app.game.as_ref().unwrap().resman.contains(&key), "{:?}", app.log.entries);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    page(&mut h, "Custom Content");
    h.run_steps(3);
    h.get_by_label("Hak Files (1)");
    h.get_by_label("mg_ñhak");
    assert_eq!(h.query_all_by_label("not found").count(), 0);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let add = (h.query_all(combo))
        .find(|n| n.accesskit_node().value().as_deref() == Some("Add hak…"))
        .map(|n| n.rect().center())
        .expect("Add hak…");
    h.hover_at(add);
    press(&h, add, true, egui::Modifiers::NONE);
    press(&h, add, false, egui::Modifiers::NONE);
    h.run_steps(3);
    h.get_by_label("mg_Ã±utf").click();
    h.run_steps(3);
    let info_key = ResKey::parse("module", ResType::IFO).unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let root = ws.doc(&info_key).unwrap().root.clone();
    let names: Vec<Vec<u8>> = (root.items(&ifo::MOD_HAK_LIST).iter())
        .map(|i| i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes().to_vec())
        .collect();
    assert_eq!(names, [b"mg_\xf1hak".to_vec(), "mg_ñutf".as_bytes().to_vec()]);
    h.run_steps(2);
    h.get_by_label("Hak Files (2)");
    assert_eq!(h.query_all_by_label("not found").count(), 0, "both are there");
}

/// The game opens a hak only by its exact name (`engine_hak_names`): on
/// Linux a module naming `MG_PLAIN` where the hak folder has
/// `mg_plain.hak` has it not found, and Module Properties and the log say
/// which file is there; Add hak… offers that file.
#[cfg(target_os = "linux")]
#[test]
fn a_hak_named_in_another_case_is_not_found_on_linux() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-name-case");
    let user = user_folder(&dir, &["hak"]);
    let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
    std::fs::write(user.join("hak/mg_plain.hak"), empty).unwrap();
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    let mut item = ifo::MOD_HAK_LIST.new_item();
    item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("MG_PLAIN"));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(item);
    m.set_info(&info).unwrap();
    m.save().unwrap();
    let mut app = game_app(&root, Some(user));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let said = (app.log.entries.iter()).find(|(_, m)| m.starts_with("Hak MG_PLAIN not found"));
    let said = said.map(|(_, m)| m.clone()).unwrap_or_default();
    assert!(said.contains("exact name") && said.contains("mg_plain.hak"), "{said}");
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    page(&mut h, "Custom Content");
    h.run_steps(3);
    h.get_by_label("not found: the file is mg_plain.hak");
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let add = (h.query_all(combo))
        .find(|n| n.accesskit_node().value().as_deref() == Some("Add hak…"))
        .map(|n| n.rect().center())
        .expect("Add hak…");
    h.hover_at(add);
    press(&h, add, true, egui::Modifiers::NONE);
    press(&h, add, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert!(h.query_by_label("mg_plain").is_some(), "the file in its own case is offered");
}

/// Module Properties › Custom Content: the module's haks in a list of
/// their own, numbered from the one that overrides the others. Rows are
/// chosen (Ctrl and Shift for more) and moved by the keys, the arrows
/// under the list or a drag, and removed, one undo each; a hak not in the
/// hak folders is flagged.
#[test]
fn the_hak_list_is_reordered_by_keys_buttons_and_a_drag() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-list");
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
    let set = |h: &mut Harness<'_, Moonglow>, names: &[&str]| {
        let items = names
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
    };
    let haks = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = ws.doc(&info).unwrap().root.clone();
        root.items(&ifo::MOD_HAK_LIST)
            .iter()
            .map(|i| {
                String::from_utf8_lossy(i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()).into_owned()
            })
            .collect()
    };
    let chosen = |h: &Harness<'_, Moonglow>| -> Vec<usize> {
        h.state().hak_list.selected.iter().copied().collect()
    };
    page(&mut h, "Custom Content");
    h.run();
    set(&mut h, &["alpha", "bravo", "charlie", "gone"]);
    h.get_by_label("Hak Files (4)");
    h.get_by_label("Top overrides lower");
    assert_eq!(h.query_all_by_label("not found").count(), 1, "the one not in the hak folder");

    // A click chooses a row; Alt + Up moves it up, one undo back.
    h.get_by_label("bravo").click();
    h.run();
    assert_eq!(chosen(&h), [1]);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
    h.run();
    assert_eq!(haks(&mut h), ["bravo", "alpha", "charlie", "gone"]);
    assert_eq!(chosen(&h), [0], "what moved stays chosen");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(haks(&mut h), ["alpha", "bravo", "charlie", "gone"]);

    // Down chooses the next; with Shift, more; the arrow under the list
    // moves what is chosen down together.
    h.get_by_label("alpha").click();
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(chosen(&h), [1]);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    assert_eq!(chosen(&h), [1, 2]);
    h.get_by_label("Move Down").click();
    h.run();
    assert_eq!(haks(&mut h), ["alpha", "gone", "bravo", "charlie"]);
    assert_eq!(chosen(&h), [2, 3]);
    // (At the end: no further.)
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    assert_eq!(haks(&mut h), ["alpha", "gone", "bravo", "charlie"]);

    // A row dragged by its name to before another: it is among the two
    // chosen, which go together.
    let from = h.get_by_label("charlie").rect().center();
    let to = h.get_by_label("alpha").rect().center() - egui::vec2(0.0, 6.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let drag = |h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2| {
        h.hover_at(from);
        h.run_steps(1);
        h.event(button(from, true));
        for k in 1..=6 {
            h.hover_at(from + (to - from) * (k as f32 / 6.0));
            h.run_steps(1);
        }
        h.event(button(to, false));
        h.run();
    };
    drag(&mut h, from, to);
    assert_eq!(haks(&mut h), ["bravo", "charlie", "alpha", "gone"]);
    assert_eq!(chosen(&h), [0, 1]);
    // One not among those chosen is dragged alone: to the end.
    let from = h.get_by_label("alpha").rect().center();
    let to = h.get_by_label("gone").rect().center() + egui::vec2(0.0, 6.0);
    drag(&mut h, from, to);
    assert_eq!(haks(&mut h), ["bravo", "charlie", "gone", "alpha"]);
    assert_eq!(chosen(&h), [3]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(haks(&mut h), ["bravo", "charlie", "alpha", "gone"], "one undo for a drag");

    // Ctrl + click chooses another too; Delete removes them, one undo.
    h.get_by_label("alpha").click();
    h.run();
    h.get_by_label("gone").click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    assert_eq!(chosen(&h), [2, 3]);
    // Ctrl + Shift + click adds the rows from the one clicked last, as
    // every list of several does (it was a Ctrl + click here once).
    h.get_by_label("bravo").click();
    h.run();
    h.get_by_label("alpha").click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    h.get_by_label("gone").click_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
    h.run();
    assert_eq!(chosen(&h), [0, 2, 3]);
    h.get_by_label("bravo").click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    assert_eq!(chosen(&h), [2, 3]);
    h.key_press(egui::Key::Delete);
    h.run();
    assert_eq!(haks(&mut h), ["bravo", "charlie"]);
    assert_eq!(h.query_all_by_label("not found").count(), 0);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(haks(&mut h), ["bravo", "charlie", "alpha", "gone"]);
    // Remove under the list does the same for the rows chosen.
    h.get_by_label("bravo").click();
    h.run();
    h.get_by_label("Remove").click();
    h.run();
    assert_eq!(haks(&mut h), ["charlie", "alpha", "gone"]);
}

/// Add Haks and Talk Table takes content as it was downloaded, a 7z or a
/// RAR archive (mg-module's fixtures): its haks and talk table are listed
/// from it, put in order, copied into the user folder and attached; the
/// same content in another archive is already there; one with a password
/// is refused, said why.
#[test]
fn content_downloaded_as_7z_or_rar_is_attached_from_the_archive() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-attach-archives");
    let user = user_folder(&dir, &[]);
    let fixture = |name: &str| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../mg-module/tests/fixtures/archives")
            .join(name)
    };
    let path = sample_module(&dir);
    let dialogs = NoDialogs {
        // (The last first.)
        open_many: vec![
            vec![fixture("locked.rar")],
            vec![fixture("content-rar4.rar")],
            vec![fixture("content.7z")],
        ],
        ..Default::default()
    };
    let mut app = game_app_with(&root, Some(user.clone()), dialogs);
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let info = ResKey::parse("module", ResType::IFO).unwrap();
    let haks = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = ws.doc(&info).unwrap().root.clone();
        root.items(&ifo::MOD_HAK_LIST)
            .iter()
            .map(|i| {
                String::from_utf8_lossy(i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()).into_owned()
            })
            .collect()
    };
    let log = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().map(|e| e.1.clone()).collect::<Vec<_>>()
    };
    let add = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("Add Haks and Talk Table…").click();
        h.run();
    };
    page(&mut h, "Custom Content");
    h.run();

    // The 7z: listed from it, the second hak moved up, attached.
    add(&mut h);
    assert!(h.state().attach.is_some(), "{:?}", log(&h));
    for file in ["z_one.hak", "z_text.tlk", "z_two.hak"] {
        h.get_by_label(file);
    }
    assert_eq!(h.query_all_by_label_contains("copied to your").count(), 3);
    h.get_all_by_label("Move Up").last().unwrap().click();
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(h.state().attach.is_none());
    assert_eq!(haks(&mut h), ["z_two", "z_one"]);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let tlk = ws.doc(&info).unwrap().root.read(&ifo::MOD_CUSTOM_TLK);
    assert_eq!(tlk.as_bytes(), b"z_text");
    let one = std::fs::read_to_string(user.join("hak/z_one.hak")).unwrap();
    assert!(one.starts_with("one line 0: Moonglow's archive fixture"), "{one}");
    assert!(user.join("hak/z_two.HAK").is_file() && user.join("tlk/z_text.tlk").is_file());

    // The RAR (RAR 4) holds the same: already there, nothing copied.
    add(&mut h);
    assert_eq!(h.query_all_by_label_contains("already in your").count(), 3, "{:?}", log(&h));
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(log(&h).iter().any(|m| m.contains("Copied 0 files")), "{:?}", log(&h));

    // One with a password: refused, said why.
    add(&mut h);
    assert!(h.state().attach.is_none());
    assert!(
        log(&h).iter().any(|m| m.contains("locked.rar") && m.contains("password")),
        "{:?}",
        log(&h)
    );
}

/// Module Properties' Add hak… by the keys (GitHub issue 7): once its box
/// is clicked, Down opens it at its first hak, Down and Up move along
/// them, Enter adds the one there and closes the list.
#[test]
fn add_hak_takes_the_arrow_keys() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-add-hak-keys");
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
    page(&mut h, "Custom Content");
    h.run_steps(3);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let add = |h: &Harness<'_, Moonglow>| {
        h.query_all(combo.clone())
            .find(|n| n.accesskit_node().value().as_deref() == Some("Add hak…"))
            .map(|n| n.rect().center())
            .expect("Add hak…")
    };
    // A click opens it, another closes it, the box keeping the keys.
    let at = add(&h);
    h.hover_at(at);
    for _ in 0..2 {
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
    }
    assert!(h.query_by_label("bravo").is_none(), "closed");
    for key in
        [egui::Key::ArrowDown, egui::Key::ArrowDown, egui::Key::ArrowDown, egui::Key::ArrowUp]
    {
        h.key_press(key);
        h.run_steps(2);
    }
    assert!(h.query_by_label("charlie").is_some(), "open");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let root = ws.doc(&info).unwrap().root.clone();
    let haks: Vec<String> = root
        .items(&ifo::MOD_HAK_LIST)
        .iter()
        .map(|i| String::from_utf8_lossy(i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()).into())
        .collect();
    assert_eq!(haks, ["bravo"], "the second, Down twice from the first and Up once");
    assert!(h.query_by_label("charlie").is_none(), "the list closed");
}

/// Add hak… over many haks has a Filter field (a builder's ask: a hak
/// folder of hundreds), which has the keys once the list is opened by a
/// click: letters narrow it, Enter adds the first found, Down goes to
/// the rows (where letters still go to the field), a click on a row adds
/// it, Escape clears the field and then closes the list.
#[test]
fn add_hak_filters_a_long_list() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-add-hak-filter");
    let user = user_folder(&dir, &["hak"]);
    let mut names: Vec<String> = (1..=40).map(|n| format!("cep_{n:02}")).collect();
    names.extend(["tdod_tiles", "tdod_top", "zz_music"].map(String::from));
    for name in &names {
        let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), empty).unwrap();
    }
    let path = sample_module(&dir);
    let mut app = game_app(&root, Some(user));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let info = ResKey::parse("module", ResType::IFO).unwrap();
    page(&mut h, "Custom Content");
    h.run_steps(3);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let add = |h: &Harness<'_, Moonglow>| {
        h.query_all(combo.clone())
            .find(|n| n.accesskit_node().value().as_deref() == Some("Add hak…"))
            .map(|n| n.rect().center())
            .expect("Add hak…")
    };
    let open = |h: &mut Harness<'_, Moonglow>| {
        let at = add(h);
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(3);
    };
    let haks = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = ws.doc(&info).unwrap().root.clone();
        (root.items(&ifo::MOD_HAK_LIST).iter())
            .map(|i| String::from_utf8_lossy(i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()).into())
            .collect()
    };
    let shown = |h: &Harness<'_, Moonglow>, name: &str| h.query_by_label(name).is_some();

    // Letters narrow the list; Enter adds the first found and closes it.
    open(&mut h);
    assert!(shown(&h, "cep_01") && shown(&h, "zz_music"), "open, every hak");
    h.event(egui::Event::Text("TDOD".into()));
    h.run_steps(3);
    assert!(shown(&h, "tdod_tiles") && shown(&h, "tdod_top") && !shown(&h, "cep_01"));
    h.event(egui::Event::Text("_to".into()));
    h.run_steps(3);
    assert!(shown(&h, "tdod_top") && !shown(&h, "tdod_tiles"), "tdod_to");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(haks(&mut h), ["tdod_top"]);
    assert!(!shown(&h, "tdod_tiles"), "the list closed");

    // Opened again, the field is empty. Down goes to the rows, the next
    // Down along them, Enter adds the one there.
    open(&mut h);
    assert!(shown(&h, "cep_01"), "the whole list again");
    h.event(egui::Event::Text("cep_1".into()));
    h.run_steps(3);
    assert!(shown(&h, "cep_10") && shown(&h, "cep_19") && !shown(&h, "cep_20"));
    for _ in 0..2 {
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
    }
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(haks(&mut h), ["tdod_top", "cep_11"], "the second found");

    // Letters typed on the rows go to the field; a click on a row adds it.
    open(&mut h);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    h.event(egui::Event::Text("music".into()));
    h.run_steps(3);
    assert!(shown(&h, "zz_music") && !shown(&h, "cep_01"), "narrowed from the rows");
    h.get_by_label("zz_music").click();
    h.run_steps(3);
    assert_eq!(haks(&mut h), ["tdod_top", "cep_11", "zz_music"]);
    assert!(!shown(&h, "tdod_tiles"), "the list closed");

    // Nothing found says so; Escape clears the field, then closes the list.
    open(&mut h);
    h.event(egui::Event::Text("nothing".into()));
    h.run_steps(3);
    assert!(shown(&h, "Nothing matches the filter"));
    // (Enter with nothing found leaves the list open: nothing is chosen.)
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(shown(&h, "Nothing matches the filter"), "still open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(shown(&h, "cep_01"), "cleared, still open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!shown(&h, "cep_01"), "closed");
    assert_eq!(haks(&mut h).len(), 3, "nothing added");
}

/// A hak dragged to the bottom edge of a list longer than its frame
/// scrolls the list (GitHub issue 17), and is let go among the rows that
/// came into sight.
#[test]
fn a_hak_dragged_to_the_list_s_edge_scrolls_it() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-list-scroll");
    let user = user_folder(&dir, &["hak"]);
    let path = sample_module(&dir);
    let mut app = game_app(&root, Some(user));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let info = ResKey::parse("module", ResType::IFO).unwrap();
    let names: Vec<String> = (1..=30).map(|n| format!("hak{n:02}")).collect();
    let items = names
        .iter()
        .map(|n| {
            let mut item = ifo::MOD_HAK_LIST.new_item();
            item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(n.as_str()));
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
        root.items(&ifo::MOD_HAK_LIST)
            .iter()
            .map(|i| {
                String::from_utf8_lossy(i.read(&ifo::mod_hak_list::MOD_HAK).as_bytes()).into_owned()
            })
            .collect()
    };
    // The frame shows 14 rows: the last ones are out of sight, below.
    let last = |h: &Harness<'_, Moonglow>| h.get_by_label("hak28").rect().top();
    let hidden = last(&h);
    let edge = h.get_by_label("hak14").rect().bottom();
    assert!(hidden > edge + 100.0, "out of sight: {hidden}, {edge}");
    // hak02 dragged by its name down to the frame's bottom edge, and held
    // there: the list scrolls up under it.
    let from = h.get_by_label("hak02").rect().center();
    let to = egui::pos2(from.x, edge - 4.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.hover_at(from);
    h.run_steps(1);
    h.event(button(from, true));
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
        h.run_steps(1);
    }
    h.run_steps(60);
    let scrolled = last(&h);
    assert!(scrolled < hidden - 100.0, "the list scrolled: {hidden} to {scrolled}");
    // Let go above hak28, now in sight.
    let at = egui::pos2(from.x, h.get_by_label("hak28").rect().top() + 2.0);
    h.hover_at(at);
    h.run_steps(1);
    h.event(button(at, false));
    h.run();
    let order = haks(&mut h);
    let place = order.iter().position(|n| n == "hak02").unwrap();
    assert!(place > 20, "let go among the rows that came into sight: {order:?}");
    assert_eq!(order[place + 1], "hak28", "{order:?}");
}

/// Files added to a hak that has some of them already are asked about
/// first, as Aurora's hak editor asks: replaced, left out, or nothing
/// added at all.
#[test]
fn files_a_hak_already_has_are_asked_about_before_they_are_replaced() {
    let dir = mg_testkit::scratch_dir("ui-hak-add");
    let table = |text: &str| format!("2DA V2.0\n\n   Label\n0  {text}\n");
    let (old, new) = (dir.join("old"), dir.join("new"));
    for d in [&old, &new] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(old.join("mg_one.2da"), table("old")).unwrap();
    std::fs::write(new.join("mg_one.2da"), table("new one")).unwrap();
    std::fs::write(new.join("mg_two.2da"), table("two")).unwrap();
    let chosen = vec![new.join("mg_one.2da"), new.join("mg_two.2da")];
    // (Add Files… is answered three times, the last first.)
    let dialogs = NoDialogs {
        open_many: vec![chosen.clone(), chosen.clone(), chosen, vec![old.join("mg_one.2da")]],
        ..Default::default()
    };
    let app = Moonglow::new(None, Box::new(dialogs));
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::hak_view::new_hak(h.state_mut());
    settle(&mut h);
    let sizes = |h: &Harness<'_, Moonglow>| -> Vec<(String, u64)> {
        let mut items: Vec<(String, u64)> =
            h.state().haks[0].hak.items().iter().map(|i| (i.key.to_string(), i.size)).collect();
        items.sort();
        items
    };
    let (was, now) = (table("old").len() as u64, table("new one").len() as u64);
    // Nothing of the name there yet: added without a word.
    h.get_by_label("Add Files…").click();
    settle(&mut h);
    assert_eq!(sizes(&h), [("mg_one.2da".to_string(), was)]);
    assert!(h.query_by_label("Files Already in the Hak").is_none());
    // One of the two chosen is there: asked. Cancel adds nothing.
    h.get_by_label("Add Files…").click();
    settle(&mut h);
    h.get_by_label("Files Already in the Hak");
    assert!(h.query_by_label_contains("already has 1 of the 2 files").is_some());
    assert_eq!(sizes(&h).len(), 1, "nothing added before the answer");
    // (The question's, not the hak editor's own.)
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert_eq!(sizes(&h), [("mg_one.2da".to_string(), was)]);
    // Skip Those: the other is added, the hak's own stays.
    h.get_by_label("Add Files…").click();
    settle(&mut h);
    h.get_by_label("Skip Those").click();
    // (Settled: the floating hak editor's hints come back with the
    // pointer over it the frame after the question closes, M4's U23 fix.)
    settle(&mut h);
    let two = table("two").len() as u64;
    assert_eq!(sizes(&h), [("mg_one.2da".to_string(), was), ("mg_two.2da".to_string(), two)]);
    // Replace: the chosen files take their place.
    h.get_by_label("Add Files…").click();
    settle(&mut h);
    assert!(h.query_by_label_contains("already has 2 of the 2 files").is_some());
    h.get_by_label("Replace 2").click();
    settle(&mut h);
    assert_eq!(sizes(&h), [("mg_one.2da".to_string(), now), ("mg_two.2da".to_string(), two)]);
}

/// A row's right-click Remove took the item out while the list was still
/// being drawn from places worked out before: with a later row in sight
/// the next turn read past the hak's end, a panic (the review of November
/// 2026, D1). It goes once the list is drawn, and Undo brings it back.
#[test]
fn a_hak_row_s_remove_takes_that_row_alone() {
    let dir = mg_testkit::scratch_dir("ui-hak-row-remove");
    let files: Vec<_> = ["mg_a", "mg_b", "mg_c"]
        .iter()
        .map(|n| {
            let file = dir.join(format!("{n}.2da"));
            std::fs::write(&file, "2DA V2.0\n\n   Label\n0  x\n").unwrap();
            file
        })
        .collect();
    let dialogs = NoDialogs { open_many: vec![files], ..Default::default() };
    let app = Moonglow::new(None, Box::new(dialogs));
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run();
    h.get_by_label("Add Files…").click();
    h.run();
    let names = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let mut names: Vec<String> =
            h.state().haks[0].hak.items().iter().map(|i| i.key.to_string()).collect();
        names.sort();
        names
    };
    assert_eq!(names(&h), ["mg_a.2da", "mg_b.2da", "mg_c.2da"]);
    h.get_by_label("mg_a.2da").click_secondary();
    h.run();
    // (The row's menu's Remove, drawn after the header's.)
    h.get_all_by_label("Remove").last().unwrap().click();
    h.run();
    assert_eq!(names(&h), ["mg_b.2da", "mg_c.2da"]);
    assert!(h.query_by_label("mg_a.2da").is_none(), "the row is gone from the list");
    // (Undo: the Top Bar's since M4's U21, its keys over the editor.)
    h.hover_at(h.get_by_label("Add Files…").rect().center());
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(names(&h), ["mg_a.2da", "mg_b.2da", "mg_c.2da"]);
}

/// Extract wrote the hak's copies over files the folder had, unasked:
/// into the folder a hak was built from, its older copies over the files
/// edited since. It asks as adding files does (Replace, Skip Those,
/// Cancel), and the files are written as a job, as the hak's own Save is:
/// a hak of gigabytes was written inside the frame (the review of
/// November 2026, D19).
#[test]
fn a_hak_s_extract_asks_about_files_there_and_runs_as_a_job() {
    let dir = mg_testkit::scratch_dir("ui-hak-extract");
    let table = |text: &str| format!("2DA V2.0\n\n   Label\n0  {text}\n");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let files: Vec<_> = ["mg_a", "mg_b"]
        .iter()
        .map(|n| {
            let file = src.join(format!("{n}.2da"));
            std::fs::write(&file, table("the hak's")).unwrap();
            file
        })
        .collect();
    let (out, fresh) = (dir.join("out"), dir.join("fresh"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("mg_a.2da"), "mine").unwrap();
    let saved = dir.join("saved.hak");
    // (Asked for in turn, the last first.)
    let dialogs = NoDialogs {
        open_many: vec![files],
        folders: vec![fresh.clone(), out.clone(), out.clone(), out.clone(), out.clone()],
        save: vec![saved.clone()],
        ..Default::default()
    };
    let app = Moonglow::new(None, Box::new(dialogs));
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run();
    h.get_by_label("Add Files…").click();
    h.run();
    let read = |name: &str| std::fs::read_to_string(out.join(name)).ok();
    // One of the two is there: asked, and nothing written before the
    // answer. Cancel writes nothing.
    h.get_by_label("Extract All…").click();
    settle(&mut h);
    h.get_by_label("Files Already in the Folder");
    assert!(h.query_by_label_contains("already has 1 of the 2 files").is_some());
    assert_eq!((read("mg_a.2da").as_deref(), read("mg_b.2da")), (Some("mine"), None));
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert_eq!((read("mg_a.2da").as_deref(), read("mg_b.2da")), (Some("mine"), None));
    // Skip Those: the other is written, the folder's own stays.
    h.get_by_label("Extract All…").click();
    settle(&mut h);
    h.get_by_label("Skip Those").click();
    settle(&mut h);
    assert_eq!(read("mg_a.2da").as_deref(), Some("mine"));
    assert_eq!(read("mg_b.2da"), Some(table("the hak's")));
    std::fs::remove_file(out.join("mg_b.2da")).unwrap();
    h.get_by_label("Extract All…").click();
    settle(&mut h);
    std::fs::write(out.join("mg_b.2da"), "late").unwrap();
    h.get_by_label("Skip Those").click();
    settle(&mut h);
    assert_eq!(read("mg_b.2da").as_deref(), Some("late"));
    assert!(
        h.state().log.entries.iter().any(
            |(_, line)| line.contains("created during extraction") && line.contains("mg_b.2da")
        )
    );
    // Replace: the hak's take their place.
    h.get_by_label("Extract All…").click();
    settle(&mut h);
    h.get_by_label("Replace 2").click();
    settle(&mut h);
    assert_eq!(read("mg_a.2da"), Some(table("the hak's")));

    // With jobs on their own thread, as the application runs them: the
    // window goes on while the files are written, and so for Save.
    h.state_mut().background_jobs = true;
    h.get_by_label("Extract All…").click();
    h.step();
    assert!(h.state().busy(), "written off the window's thread");
    settle(&mut h);
    assert!(fresh.join("mg_a.2da").is_file() && fresh.join("mg_b.2da").is_file());
    assert!(h.query_by_label("Files Already in the Folder").is_none(), "none there: not asked");
    apart(&h, "Save").click();
    h.step();
    assert!(h.state().busy(), "saved off the window's thread");
    assert!(h.state().haks[0].hak.is_dirty(), "not saved before it is written");
    settle(&mut h);
    assert!(!h.state().haks[0].hak.is_dirty() && saved.is_file(), "{:?}", h.state().log.entries);
    assert_eq!(mg_module::hak_edit::Hak::open(&saved).unwrap().items().len(), 2);
}

/// A row's menu acts on the selection where the row is in it: with three
/// rows selected, its Extract… wrote only the row clicked (a builder's
/// report). A row outside the selection is acted on alone; Remove the
/// same.
#[test]
fn a_hak_row_s_menu_acts_on_the_selected_rows() {
    let dir = mg_testkit::scratch_dir("ui-hak-row-menu");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let files: Vec<_> = ["mg_a", "mg_b", "mg_c", "mg_d"]
        .iter()
        .map(|n| {
            let file = src.join(format!("{n}.2da"));
            std::fs::write(&file, format!("2DA V2.0\n\n   Label\n0  {n}\n")).unwrap();
            file
        })
        .collect();
    let (many, one) = (dir.join("many"), dir.join("one"));
    // (Asked for in turn, the last first.)
    let dialogs = NoDialogs {
        open_many: vec![files],
        folders: vec![one.clone(), many.clone()],
        ..Default::default()
    };
    let app = Moonglow::new(None, Box::new(dialogs));
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run();
    h.get_by_label("Add Files…").click();
    settle(&mut h);
    let key = |n: &str| ResKey::parse(n, ResType::TWODA).unwrap();
    let menu = |h: &mut Harness<'_, Moonglow>, row: &str, item: &str| {
        let at = h.get_all_by_label(row).last().unwrap().rect().center();
        for pressed in [true, false] {
            let (button, modifiers) = (egui::PointerButton::Secondary, Default::default());
            h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        }
        h.run_steps(2);
        // (The hak row's menu in the shared groups: what opens it, Rename…,
        // Extract…, Remove.)
        assert_eq!(
            menu_items(h, mg_ui::hak_view::REMOVE),
            ["View", "Edit Table", "Rename…", "Extract…", "Remove"]
        );
        h.get_all_by_label(item).last().unwrap().click();
        settle(h);
    };
    let wrote = |d: &std::path::Path| {
        let mut n: Vec<String> = std::fs::read_dir(d)
            .map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        n.sort();
        n
    };
    h.state_mut().haks[0].selected = [key("mg_a"), key("mg_b"), key("mg_c")].into();
    menu(&mut h, "mg_b.2da", mg_ui::hak_view::EXTRACT);
    assert_eq!(wrote(&many), ["mg_a.2da", "mg_b.2da", "mg_c.2da"]);
    // A row outside the selection: that row alone.
    menu(&mut h, "mg_d.2da", mg_ui::hak_view::EXTRACT);
    assert_eq!(wrote(&one), ["mg_d.2da"]);
    menu(&mut h, "mg_a.2da", mg_ui::hak_view::REMOVE);
    let left: Vec<ResKey> = h.state().haks[0].hak.items().iter().map(|i| i.key).collect();
    assert_eq!(left, [key("mg_d")]);
}

/// A hak tab's OK, and Save in the question a tab closed with unsaved
/// changes asks, write the hak as a job and close the tab once it is
/// written: a hak of gigabytes was written inside the frame, the window
/// standing still (what the first pass left of the review's D19). One
/// that can't be written stays open, unsaved, and is asked about again.
#[test]
fn a_hak_s_ok_and_its_closing_question_save_it_as_a_job() {
    let dir = mg_testkit::scratch_dir("ui-hak-ok-job");
    let file = dir.join("mg_one.2da");
    std::fs::write(&file, "2DA V2.0\n\n   Label\n0  one\n").unwrap();
    // (No folder can be made under a file: a hak there is not written.)
    std::fs::write(dir.join("a_file"), "x").unwrap();
    let app = Moonglow::new(None, Box::new(NoDialogs::default()));
    let mut h = harness(app, 1400.0, 900.0);
    // (On a thread of their own, as the application runs them.)
    h.state_mut().background_jobs = true;
    let changed = |h: &mut Harness<'_, Moonglow>, to: std::path::PathBuf| -> u32 {
        mg_ui::hak_view::new_hak(h.state_mut());
        h.run();
        let d = h.state_mut().haks.last_mut().unwrap();
        d.hak.path = Some(to);
        d.hak.add_files(std::slice::from_ref(&file));
        assert!(d.hak.is_dirty());
        d.id
    };
    let open =
        |h: &Harness<'_, Moonglow>, id: u32| h.state().dock.find_tab(&Tab::Hak(id)).is_some();
    // OK: written off the window's thread, the tab open until it is.
    let first = dir.join("first.hak");
    let id = changed(&mut h, first.clone());
    h.run();
    h.get_by_label("OK").click();
    h.step();
    assert!(h.state().busy(), "written off the window's thread");
    assert!(open(&h, id) && h.state().haks[0].hak.is_dirty(), "not closed before it is written");
    settle(&mut h);
    assert!(first.is_file(), "{:?}", h.state().log.entries);
    assert!(h.state().haks.is_empty() && !open(&h, id), "saved: closed");
    assert_eq!(mg_module::hak_edit::Hak::open(&first).unwrap().items().len(), 1);
    // The closing question's Save: the same, and nothing asked meanwhile.
    let second = dir.join("second.hak");
    let id = changed(&mut h, second.clone());
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Hak(id)]));
    h.run();
    h.get_by_label("Save changes to second.hak?");
    h.get_all_by_label("Save").last().unwrap().click();
    h.step();
    assert!(h.state().busy() && open(&h, id));
    h.step();
    assert!(h.query_by_label("Save changes to second.hak?").is_none() || !h.state().busy());
    settle(&mut h);
    assert!(second.is_file(), "{:?}", h.state().log.entries);
    assert!(h.state().haks.is_empty() && !open(&h, id), "saved: closed");
    assert!(h.query_by_label("Save changes to second.hak?").is_none());
    // One that can't be written: OK leaves it open and unsaved; the
    // question's Save too, and asks again.
    let id = changed(&mut h, dir.join("a_file").join("third.hak"));
    h.run();
    h.get_by_label("OK").click();
    h.step();
    settle(&mut h);
    assert!(open(&h, id) && h.state().haks[0].hak.is_dirty(), "not saved: as it was");
    let said = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().any(|(_, l)| l.contains("Could not save the hak"))
    };
    assert!(said(&h), "{:?}", h.state().log.entries);
    // (OK asks the tab's question, saying why: not nothing to be seen.)
    h.get_by_label("Save changes to third.hak?");
    let why =
        |h: &Harness<'_, Moonglow>| h.query_all_by_label_contains("It could not be saved").count();
    assert_eq!(why(&h), 2, "in the question and under the editor");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Hak(id)]));
    h.run();
    h.get_all_by_label("Save").last().unwrap().click();
    h.step();
    settle(&mut h);
    h.get_by_label("Save changes to third.hak?");
    assert!(why(&h) >= 1, "why, again");
    assert!(open(&h, id) && h.state().haks[0].hak.is_dirty());
    h.get_by_label("Don't Save").click();
    h.run();
    assert!(h.state().haks.is_empty() && !open(&h, id));
}

/// The side editors (a hak's, a 2DA's, a tileset's) ask of unsaved changes
/// as the module does (Save, Don't Save, Cancel), and of each tab closed
/// in turn: Close All with two changed haks asks of both, not only the
/// last. Cancel keeps the tab open and asks no more.
#[test]
fn closing_two_changed_haks_asks_of_both() {
    let dir = mg_testkit::scratch_dir("ui-hak-close-two");
    let file = dir.join("mg_one.2da");
    std::fs::write(&file, "2DA V2.0\n\n   Label\n0  one\n").unwrap();
    let app = Moonglow::new(None, Box::new(NoDialogs::default()));
    let mut h = harness(app, 1400.0, 900.0);
    for _ in 0..2 {
        mg_ui::hak_view::new_hak(h.state_mut());
        h.run();
    }
    let ids: Vec<u32> = h.state().haks.iter().map(|d| d.id).collect();
    for (d, name) in h.state_mut().haks.iter_mut().zip(["first.hak", "second.hak"]) {
        d.hak.path = Some(dir.join(name));
        d.hak.add_files(std::slice::from_ref(&file));
        assert!(d.hak.is_dirty());
    }
    let tabs = || ids.iter().map(|&id| Tab::Hak(id)).collect::<Vec<_>>();
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(tabs()));
    h.run();
    h.get_by_label("Save changes to first.hak?");
    assert!(h.query_by_label_contains("1 more tab has unsaved changes").is_some());
    assert!(h.query_by_label("Discard").is_none(), "said as the module's question says it");
    h.get_by_label("Don't Save").click();
    h.run();
    assert!(h.state().dock.find_tab(&Tab::Hak(ids[0])).is_none(), "the first closed");
    // The second is asked of too.
    h.get_by_label("Save changes to second.hak?");
    assert!(h.query_by_label_contains("more tab").is_none());
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run();
    assert!(h.query_by_label("Save changes to second.hak?").is_none());
    assert!(h.state().dock.find_tab(&Tab::Hak(ids[1])).is_some(), "kept open");
    assert_eq!(h.state().haks.len(), 1);
    // Closed again and saved: written, and closed.
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(tabs()));
    h.run();
    h.get_by_label("Save changes to second.hak?");
    h.get_all_by_label("Save").last().unwrap().click();
    h.run();
    assert!(dir.join("second.hak").is_file());
    assert!(!dir.join("first.hak").exists(), "the first was not saved");
    assert!(h.state().haks.is_empty());
    assert!(h.state().dock.find_tab(&Tab::Hak(ids[1])).is_none());
}

/// Undo and Redo over a hak's editor are the hak's (Ctrl+Z, Ctrl+Shift+Z),
/// not the module's: with the pointer over it, even with nothing of the
/// hak's left to undo. Away from it, they are the module's again.
#[test]
fn undo_over_a_hak_editor_is_the_hak_s() {
    let dir = mg_testkit::scratch_dir("ui-hak-undo");
    let file = dir.join("mg_one.2da");
    std::fs::write(&file, "2DA V2.0\n\n   Label\n0  one\n").unwrap();
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let key = ResKey::parse("mystore", ResType::TWODA).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A table",
        vec![mg_edit::Edit::SetResource { key, data: Some(SMALL_TABLE.to_vec()) }],
    )));
    let mut h = harness(app, 1800.0, 1000.0);
    h.run();
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run();
    h.state_mut().haks[0].hak.add_files(std::slice::from_ref(&file));
    h.run();
    let items = |h: &Harness<'_, Moonglow>| h.state().haks[0].hak.items().len();
    let module_step =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    assert_eq!((items(&h), module_step(&h).as_deref()), (1, Some("A table")));
    let ctrl = egui::Modifiers::COMMAND;
    h.hover_at(h.get_by_label("Add Files…").rect().center());
    h.run();
    // Edit › Undo is the hak's, the pointer gone from the editor to the
    // menu, and names its step; so is Redo's key (the editor's own Undo
    // and Redo are the Top Bar's since M4's U21).
    menu(&h, "Edit").click();
    h.run();
    h.get_by_label_contains("Undo Add files").click();
    h.run();
    assert_eq!(items(&h), 0, "the hak's step undone from the menu");
    assert_eq!(module_step(&h).as_deref(), Some("A table"), "not the module's");
    h.hover_at(h.get_by_label("Add Files…").rect().center());
    h.run();
    h.key_press_modifiers(ctrl | egui::Modifiers::SHIFT, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 1, "redone by Redo's keys");
    h.hover_at(h.get_by_label("Add Files…").rect().center());
    h.run();
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 0, "the hak's step undone");
    assert_eq!(module_step(&h).as_deref(), Some("A table"), "not the module's");
    // Nothing of the hak's to undo: nothing is, not the module's.
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_eq!(module_step(&h).as_deref(), Some("A table"));
    h.key_press_modifiers(ctrl | egui::Modifiers::SHIFT, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 1, "redone");
    // Its Find field clicked, not typed in: nothing of its own to take
    // back, so Undo is the hak's, as a field elsewhere passes it to the
    // module's (GitHub issue 18's rule). Typed in, the field's own.
    let find =
        egui_kittest::kittest::by().predicate(|n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.placeholder() == Some("name or .type")
        });
    h.get(find.clone()).click();
    h.run();
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 0, "the hak's step, from its Find field");
    h.key_press_modifiers(ctrl | egui::Modifiers::SHIFT, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 1);
    h.get(find).type_text("mg");
    h.run();
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 1, "the field's typing, not the hak's step");
    h.key_press(egui::Key::Escape);
    h.run();
    // Away from the editor (over the module tree), the module's.
    h.hover_at(h.get_by_label("Areas (1)").rect().center());
    h.run();
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run();
    assert_eq!(items(&h), 1);
    assert_ne!(module_step(&h).as_deref(), Some("A table"), "the module's step undone");
}

/// The hak editor's View shows a picture as a picture, a sound with Play,
/// a 2DA as rows and columns, and the rest as the resource browser does
/// (a model not in the load order as its text).
#[test]
fn the_hak_editor_shows_pictures_sounds_and_tables() {
    let dir = mg_testkit::scratch_dir("ui-hak-view");
    let mut image = mg_image::Rgba::new(8, 4);
    image.data.fill(200);
    let samples: Vec<u8> = [0i16; 800].iter().flat_map(|s| s.to_le_bytes()).collect();
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + samples.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    for n in [1u16, 1] {
        wav.extend(n.to_le_bytes());
    }
    for n in [8000u32, 16000] {
        wav.extend(n.to_le_bytes());
    }
    for n in [2u16, 16] {
        wav.extend(n.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend((samples.len() as u32).to_le_bytes());
    wav.extend(samples);
    let files = [
        ("mg_pic.tga", mg_image::write_tga(&image)),
        ("mg_snd.wav", wav),
        (
            "mg_tab.2da",
            b"2DA V2.0\n\n   Label    Model\n0  first    mg_a\n1  second   mg_b\n".to_vec(),
        ),
        ("mg_note.txt", b"just a note".to_vec()),
    ];
    let mut hak = mg_module::hak_edit::Hak::new();
    let sources = files
        .iter()
        .map(|(n, d)| {
            let key = ResKey::from_filename(n).unwrap();
            (key, mg_module::hak_edit::Source::Bytes(d.clone().into()))
        })
        .collect();
    hak.add_sources(sources).unwrap();
    let path = dir.join("mg_view.hak");
    hak.save(Some(&path)).unwrap();
    let mut h = harness(app_with(Vec::new()), 1400.0, 900.0);
    h.run();
    mg_ui::hak_view::open_at(h.state_mut(), &path);
    h.run();
    // (The row's menu's View: the Preview shows it, M4's U21.)
    let view = |h: &mut Harness<'_, Moonglow>, name: &str| {
        h.get_by_label(name).click_secondary();
        h.run();
        h.get_all_by_label("View").last().unwrap().click();
        // (A picture decoded off the frame: waited for, M5's W6.)
        settle(&mut *h);
        let shown = h.state().haks[0].viewing().unwrap();
        assert_eq!(shown.0.to_string(), name);
        shown.1
    };
    assert_eq!(view(&mut h, "mg_pic.tga"), "picture");
    h.get_by_label_contains("8 by 4 pixels");
    assert_eq!(view(&mut h, "mg_snd.wav"), "sound");
    h.get_by_label("Play").click();
    h.run();
    h.get_by_label("Stop");
    assert_eq!(view(&mut h, "mg_tab.2da"), "table");
    // (Its columns' names over its cells.)
    h.get_by_label("Model");
    h.get_by_label("second");
    assert_eq!(view(&mut h, "mg_note.txt"), "plain");
    h.get_by_label_contains("just a note");
    h.get_by_label(mg_ui::hak_view::PREVIEW_CLOSE).click();
    h.run();
    assert!(h.state().haks[0].preview_key().is_none(), "put away");
}

/// The hak editor's Compile Models compiles the hak's models kept as
/// text, one step to undo; a model whose supermodel is nowhere stays as
/// text and is named in the log, and a compiled model shows as text.
#[test]
fn the_hak_editor_compiles_the_models_kept_as_text() {
    let dir = mg_testkit::scratch_dir("ui-hak-models");
    let base = "newmodel base\nsetsupermodel base NULL\nclassification character\n\
setanimationscale 1\nbeginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
node dummy arm\n  parent base\nendnode\nendmodelgeom base\ndonemodel base\n";
    let orphan = base.replace("base", "orphan").replace("orphan NULL", "orphan mg_nowhere_zz");
    std::fs::write(dir.join("base.mdl"), base).unwrap();
    std::fs::write(dir.join("orphan.mdl"), &orphan).unwrap();
    let dialogs = NoDialogs {
        open_many: vec![vec![dir.join("base.mdl"), dir.join("orphan.mdl")]],
        ..Default::default()
    };
    let app = Moonglow::new(None, Box::new(dialogs));
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run();
    h.get_by_label("Add Files…").click();
    h.run();
    let model = |h: &Harness<'_, Moonglow>, name: &str| {
        h.state().haks[0].hak.data(ResKey::parse(name, ResType::MDL).unwrap()).unwrap()
    };
    assert!(!mg_mdl::is_binary(&model(&h, "base")));
    h.get_by_label("Compile Models").click();
    h.run();
    assert!(mg_mdl::is_binary(&model(&h, "base")), "compiled");
    assert_eq!(model(&h, "orphan"), orphan.as_bytes(), "left as text");
    let said = |h: &Harness<'_, Moonglow>, what: &str| {
        h.state().log.entries.iter().any(|(_, m)| m.contains(what))
    };
    assert!(
        said(&h, "1 compiled") && said(&h, "Left as text: orphan.mdl"),
        "{:?}",
        h.state().log.entries
    );
    // One step to undo, named for what it was.
    assert_eq!(h.state().haks[0].hak.undo_label(), Some("Compile Models"));
    h.state_mut().haks[0].hak.undo();
    assert!(!mg_mdl::is_binary(&model(&h, "base")));
    // As the window runs it: on a thread of its own (no module is open),
    // the hak changed when the work is handed back.
    h.state_mut().background_jobs = true;
    h.run();
    h.get_by_label("Compile Models").click();
    let started = std::time::Instant::now();
    while !mg_mdl::is_binary(&model(&h, "base")) {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "not compiled");
    }
    h.run_steps(2);
    assert!(!h.state().busy(), "the job is done");
    assert_eq!(model(&h, "orphan"), orphan.as_bytes());
}

#[test]
fn hak_built_from_a_folder_attached_edited_and_reloaded() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-editor");
    let (user, content, download) = (dir.join("user"), dir.join("mg_ui_hak"), dir.join("download"));
    for d in [&user, &content, &download] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(content.join("mg_ui_test.2da"), "2DA V2.0\n\n   Label\n0  hak\n").unwrap();
    std::fs::write(content.join("mg_ui_other.2da"), "2DA V2.0\n\n   Label\n0  other\n").unwrap();
    std::fs::write(content.join("a_name_far_too_long.2da"), "x").unwrap();
    let tlk = mg_tlk::Tlk::new(Language::ENGLISH).to_bytes().unwrap();
    std::fs::write(download.join("mg_ui.tlk"), tlk).unwrap();
    let path = sample_module(&dir);
    let hak = user.join("hak/mg_ui_hak.hak");
    let dialogs = NoDialogs {
        folders: vec![content.clone()],
        save: vec![hak.clone()],
        open_many: vec![vec![hak.clone(), download.join("mg_ui.tlk")]],
        open: vec![hak.clone()],
    };
    let mut app = game_app_with(&root, Some(user.clone()), dialogs);
    // (The module opens on its Properties, not on an area.)
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();

    // Built from the folder: the name too long is left out, and said why.
    mg_ui::hak_view::build_from_folder(h.state_mut());
    h.run();
    let id = h.state().haks[0].id;
    assert!(h.state().dock.find_tab(&Tab::Hak(id)).is_some());
    h.get_by_label("mg_ui_test.2da");
    let log = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().map(|e| e.1.clone()).collect::<Vec<_>>()
    };
    assert!(
        log(&h).iter().any(|m| m.contains("a_name_far_too_long.2da") && m.contains("16")),
        "{:?}",
        log(&h)
    );
    // Shift + click selects from the one clicked last to the one clicked.
    h.get_by_label("mg_ui_other.2da").click();
    h.run();
    h.get_by_label("mg_ui_test.2da").click_modifiers(egui::Modifiers::SHIFT);
    h.run();
    assert_eq!(h.state().haks[0].selected.len(), 2);
    h.get_by_label("mg_ui_test.2da").click();
    h.run();
    assert_eq!(h.state().haks[0].selected.len(), 1);
    // The Find field's keys (GitHub issue 12): Ctrl+F with the pointer
    // over the editor goes to it, Escape clears it and then leaves it.
    let over = h.get_by_label("mg_ui_test.2da").rect().center();
    h.hover_at(over);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run();
    h.event(egui::Event::Text("other".into()));
    h.run();
    assert_eq!(h.state().haks[0].filter, "other");
    assert!(h.query_by_label("mg_ui_test.2da").is_none(), "the list is narrowed");
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().haks[0].filter, "");
    h.key_press(egui::Key::Escape);
    h.run();
    h.event(egui::Event::Text("x".into()));
    h.run();
    assert_eq!(h.state().haks[0].filter, "", "left: what is typed is not the field's");
    assert!(h.state().dock.find_tab(&Tab::Hak(id)).is_some(), "and the editor is open still");
    apart(&h, "Save").click();
    h.run();
    assert!(hak.is_file(), "{:?}", log(&h));
    assert!(!h.state().haks[0].hak.is_dirty());

    // Attached with a talk table in one step; the game data has it at once.
    let tab = h.state().dock.find_tab(&Tab::Hak(id)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    h.state_mut().haks.clear();
    h.run();
    page(&mut h, "Custom Content");
    h.run();
    h.get_by_label("Add Haks and Talk Table…").click();
    h.run();
    assert!(h.state().attach.is_some());
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(user.join("tlk/mg_ui.tlk").is_file());
    let key = ResKey::parse("mg_ui_test", ResType::TWODA).unwrap();
    let has = |h: &Harness<'_, Moonglow>| h.state().game.as_deref().unwrap().resman.contains(&key);
    assert!(has(&h), "{:?}", log(&h));
    assert!(h.state().game.as_deref().unwrap().custom_tlk().is_some());
    // Undone, the hak leaves the game data.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert!(!has(&h));
    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z);
    h.run();
    assert!(has(&h));

    // Edited and saved, the module's hak is read again.
    mg_ui::hak_view::open_hak(h.state_mut());
    h.run();
    h.get_by_label("mg_ui_test.2da").click();
    h.run();
    // (The header's Remove, Undo and Redo the Top Bar's keys over the
    // editor, the header's Save: M4's U21.)
    let header = mg_ui::hak_view::HAK_HEADER;
    h.get_by_label(header).get_by_label("Remove").click();
    h.run();
    assert!(h.state().haks[0].hak.is_dirty());
    h.hover_at(h.get_by_label("Add Files…").rect().center());
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z);
    h.run();
    h.get_by_label(header).get_by_label("Save").click();
    h.run();
    assert!(!has(&h), "{:?}", log(&h));
    let other = ResKey::parse("mg_ui_other", ResType::TWODA).unwrap();
    assert!(h.state().game.as_deref().unwrap().resman.contains(&other));

    // Opened again, the hak knows the folder it was built from: Update
    // from Folder has what the folder has now (the removed table back, a
    // new file with it).
    assert_eq!(h.state().haks[0].folder.as_deref(), Some(content.as_path()));
    std::fs::write(content.join("mg_ui_new.2da"), "2DA V2.0\n\n   Label\n0  a longer one\n")
        .unwrap();
    h.get_by_label("Update from Folder").click();
    h.run();
    let names = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        h.state().haks[0].hak.items().iter().map(|i| i.key.to_string()).collect()
    };
    let mut have = names(&h);
    have.sort();
    assert_eq!(have, ["mg_ui_new.2da", "mg_ui_other.2da", "mg_ui_test.2da"]);
    // (One step to undo, not two.)
    assert_eq!(h.state().haks[0].hak.undo_label(), Some("Update from Folder"));
    // By size, the largest is listed first (as a click on Size's head
    // sorts it at first, M4's U21).
    h.state_mut().haks[0].sort = mg_ui::hak_view::Sort::Size;
    h.state_mut().haks[0].descending = true;
    h.run();
    let first = |h: &Harness<'_, Moonglow>| {
        let rows: Vec<_> = h.query_all_by_label_contains(".2da").collect();
        rows.iter()
            .map(|n| (n.rect().top(), n.accesskit_node().label()))
            .fold((f32::MAX, None), |best, row| if row.0 < best.0 { row } else { best })
    };
    assert_eq!(first(&h).1.as_deref(), Some("mg_ui_new.2da"));
    // View (or a double click) shows a resource in the Preview: a table
    // as its rows and columns.
    h.get_by_label("mg_ui_new.2da").click_secondary();
    h.run();
    // (The row's View: the menu bar has a View too.)
    h.get_all_by_label("View").last().unwrap().click();
    h.run();
    h.run();
    assert_eq!(h.state().haks[0].viewing().map(|v| v.1), Some("table"));
    assert!(h.query_by_label("Label").is_some(), "its column is shown");
    h.get_by_label(mg_ui::hak_view::PREVIEW_CLOSE).click();
    h.run();
    assert!(h.state().haks[0].preview_key().is_none(), "put away");
    // A model of the hak the game reads (the module's hak, saved) is
    // drawn in the model viewer; changed and not saved, it is its text.
    let model = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    let bytes = h.state().game.as_deref().unwrap().resman.get(&model).unwrap().into_owned();
    std::fs::write(content.join("mg_ui_box.mdl"), &bytes).unwrap();
    h.get_by_label("Update from Folder").click();
    h.run();
    h.get_by_label(header).get_by_label("Save").click();
    h.run();
    let shown_as = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("mg_ui_box.mdl").click_secondary();
        h.run();
        h.get_all_by_label("View").last().unwrap().click();
        h.run();
        h.state().haks[0].viewing().map(|v| v.1)
    };
    assert_eq!(shown_as(&mut h), Some("model"));
    // Changed and not saved, it is drawn from the hak as it is now
    // (`a_model_of_a_hak_the_game_doesn_t_read_is_drawn`); one that can't
    // be read is its text.
    std::fs::write(content.join("mg_ui_box.mdl"), &bytes[..bytes.len() - 1]).unwrap();
    h.get_by_label("Update from Folder").click();
    h.run();
    assert_eq!(shown_as(&mut h), Some("model"));
    std::fs::write(content.join("mg_ui_box.mdl"), b"not a model").unwrap();
    h.get_by_label("Update from Folder").click();
    h.run();
    assert_eq!(shown_as(&mut h), Some("plain"));
}

/// A model of a hak the game doesn't read (no module lists it) is drawn
/// in the hak editor, from the hak as it is now over the load order: its
/// supermodel and a texture from the hak, a texture from the game; and
/// changed there, not saved, drawn as changed. The pictures go to
/// `target/test-output/ui-hak-view-model/`.
#[test]
fn a_model_of_a_hak_the_game_doesn_t_read_is_drawn() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-hak-view-model");
    let quad = |name: &str, bitmap: &str, x: f32| {
        format!(
            "node trimesh {name}\n  parent mg_hak_box\n  bitmap {bitmap}\n  ambient 1 1 1\n  \
             diffuse 1 1 1\n  verts 4\n    {x} 0 0\n    {x1} 0 0\n    {x1} 0 1\n    {x} 0 1\n  \
             tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n  \
             faces 2\n    0 2 1 1 0 2 1 0\n    0 3 2 1 0 3 2 0\nendnode\n",
            x1 = x + 1.0
        )
    };
    let model = |red: &str| {
        format!(
            "newmodel mg_hak_box\nsetsupermodel mg_hak_box mg_hak_super\nclassification \
             placeable\nbeginmodelgeom mg_hak_box\nnode dummy mg_hak_box\n  parent NULL\n\
             endnode\n{}{}endmodelgeom mg_hak_box\ndonemodel mg_hak_box\n",
            quad("red", red, -1.0),
            quad("floor", "tic01_floor01", 0.0)
        )
    };
    let supermodel = "newmodel mg_hak_super\nsetsupermodel mg_hak_super NULL\nclassification \
                      placeable\nbeginmodelgeom mg_hak_super\nnode dummy mg_hak_super\n  parent \
                      NULL\nendnode\nendmodelgeom mg_hak_super\nnewanim mg_wave mg_hak_super\n  \
                      length 1.0\n  transtime 0.25\n  animroot mg_hak_super\nnode dummy \
                      mg_hak_super\n  parent NULL\nendnode\ndoneanim mg_wave mg_hak_super\n\
                      donemodel mg_hak_super\n";
    // A red picture, 4 by 4 (a TGA of 32 bits, its rows from the top).
    let tga = |bgra: [u8; 4]| {
        let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0, 32, 0x28];
        for _ in 0..16 {
            t.extend(bgra);
        }
        t
    };
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    let r = |s: &str| ResRef::from_str(s).unwrap();
    w.add(r("mg_hak_box"), ResType::MDL, model("mg_hak_red").into_bytes()).unwrap();
    w.add(r("mg_hak_super"), ResType::MDL, supermodel.as_bytes().to_vec()).unwrap();
    w.add(r("mg_hak_red"), ResType::TGA, tga([0, 0, 255, 255])).unwrap();
    w.add(r("mg_hak_blue"), ResType::TGA, tga([255, 0, 0, 255])).unwrap();
    let hak = dir.join("mg_view.hak");
    std::fs::write(&hak, w.to_bytes().unwrap()).unwrap();
    let file = dir.join("mg_hak_box.mdl");
    let dialogs = NoDialogs { open: vec![hak], open_many: vec![vec![file]], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.set_render_state(rs.clone());
    app.palette_dock = false;
    mg_ui::hak_view::open_hak(&mut app);
    let mut h = gpu_harness(app, rs, 1100.0, 800.0);
    h.run_steps(2);
    let view = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("mg_hak_box.mdl").click_secondary();
        h.run();
        h.get_all_by_label("View").last().unwrap().click();
        h.run_steps(4);
        h.state().haks[0].viewing().map(|v| v.1)
    };
    let shown = view(&mut h);
    h.run_steps(10);
    if std::env::var_os("MG_SHOT").is_some() {
        h.render().expect("render").save(dir.join("drawn.png")).unwrap();
    }
    assert_eq!(shown, Some("model"));
    assert!(h.query_by_label_contains("not found or not readable").is_none(), "drawn");
    // Its supermodel's animation, from the hak, is among its animations.
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.contains("rest pose")))
        .map(|n| n.rect().center())
        .expect("the Animation dropdown");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    assert!(h.query_by_label("mg_wave").is_some(), "the supermodel's animation");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    // Changed, not saved: its red side made blue (Add Files…, the hak's
    // replaced), drawn so.
    std::fs::write(dir.join("mg_hak_box.mdl"), model("mg_hak_blue")).unwrap();
    h.get_by_label("Add Files…").click();
    h.run_steps(2);
    h.get_by_label("Replace 1").click();
    h.run_steps(2);
    assert_eq!(view(&mut h), Some("model"));
    assert!(h.state().haks[0].hak.is_dirty());
    if std::env::var_os("MG_SHOT").is_some() {
        h.render().expect("render").save(dir.join("changed.png")).unwrap();
    }
}

/// Export as Files and Copy to Scratch Folder: a script goes out with its
/// compiled script, as it is now in the toolset (saved or not), into the
/// folder chosen; the scratch folder is asked for once, then kept.
#[test]
fn resources_are_exported_as_files() {
    let dir = mg_testkit::scratch_dir("ui-export-files");
    let path = sample_module(&dir);
    let mut m = mg_module::Module::open(&path).unwrap();
    let ncs = ResKey::parse("hello", ResType::NCS).unwrap();
    m.set(ncs, b"NCS old".to_vec());
    m.save().unwrap();
    let (chosen, scratch) = (dir.join("out"), dir.join("scratch"));
    // (The folders the dialog gives, the last first.)
    let folders = vec![scratch.clone(), chosen.clone()];
    let mut app = Moonglow::new(None, Box::new(NoDialogs { folders, ..Default::default() }));
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    // Compiled again in the toolset, not saved: what is exported.
    let edit = mg_edit::Edit::SetResource { key: ncs, data: Some(b"NCS new".to_vec()) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Compile", vec![edit])));
    h.run();
    let script = ResKey::parse("hello", ResType::NSS).unwrap();
    let export = |h: &mut Harness<'_, Moonglow>, scratch: bool| {
        let keys = vec![script];
        h.state_mut().actions.push(mg_ui::Action::ExportFiles {
            keys,
            dependencies: false,
            scratch,
        });
        h.run();
    };
    export(&mut h, false);
    assert_eq!(h.state().settings.scratch_dir, None, "Export as Files isn't the scratch folder");
    export(&mut h, true);
    for folder in [&chosen, &scratch] {
        assert_eq!(std::fs::read(folder.join("hello.ncs")).unwrap(), b"NCS new", "{folder:?}");
        assert_eq!(std::fs::read(folder.join("hello.nss")).unwrap(), b"void main() { }\n");
        assert_eq!(std::fs::read_dir(folder).unwrap().count(), 2);
    }
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.contains("hello.nss, hello.ncs")), "{log:?}");
    // The scratch folder is kept: not asked for again (the dialog has no
    // more folders to give).
    assert_eq!(h.state().settings.scratch_dir.as_deref(), Some(scratch.as_path()));
    std::fs::remove_file(scratch.join("hello.ncs")).unwrap();
    export(&mut h, true);
    assert!(scratch.join("hello.ncs").exists());
    // The Export window offers files too, for the resources ticked.
    h.state_mut().actions.push(mg_ui::Action::ExportDialog(vec![script]));
    h.run();
    h.get_by_label("Export 1 as Files…");
}

/// A compiled model of the load order goes out as the text it compiles
/// from: Save As Text… for one, and Export as Files with Models as text
/// ticked for those listed; without it, as it is.
#[test]
fn compiled_models_are_saved_as_text() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-models-as-text");
    let (plain, text) = (dir.join("plain"), dir.join("text"));
    for d in [&plain, &text] {
        std::fs::create_dir_all(d).unwrap();
    }
    let dialogs = NoDialogs {
        save: vec![dir.join("one.mdl")],
        folders: vec![text.clone(), plain.clone()],
        ..Default::default()
    };
    let mut app = game_app_with(&root, None, dialogs);
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    let is_text = |p: &std::path::Path| {
        let data = std::fs::read(p).unwrap();
        !mg_mdl::is_binary(&data) && String::from_utf8_lossy(&data).contains("newmodel")
    };
    app.run(mg_ui::Action::SaveModelText(key, None));
    assert!(is_text(&dir.join("one.mdl")));
    app.run(mg_ui::Action::SaveResources(vec![(key, None)]));
    assert!(!is_text(&plain.join("plc_a01.mdl")), "as it is, unless asked");
    app.browser.models_as_text = true;
    app.run(mg_ui::Action::SaveResources(vec![(key, None)]));
    assert!(is_text(&text.join("plc_a01.mdl")));
    assert!(app.log.entries.iter().any(|(_, m)| {
        m.starts_with("Exported 1 resource to ") && m.ends_with("(1 compiled model as text)")
    }));
}

/// The raw fields view names what a number stands for: an area's music,
/// ambient sounds and audio environment are shown by name (their rows of
/// ambientmusic.2da, ambientsound.2da and soundeax.2da), each in a list to
/// choose another by name.
#[test]
fn raw_fields_name_their_2da_rows() {
    let Some((mut h, area)) = area_ui_harness("gff-rows") else { return };
    let git = ResKey::new(area, ResType::GIT);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(git)));
    h.run_steps(3);
    // AreaProperties is the GIT's first struct.
    h.get_all_by_label_contains(" fields").next().expect("AreaProperties").click();
    h.run_steps(3);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let props = ws.doc(&git).unwrap().root.child("AreaProperties").unwrap().clone();
    let shown: Vec<String> = h
        .query_all_by_role(egui::accesskit::Role::ComboBox)
        .filter_map(|n| n.accesskit_node().value())
        .collect();
    let game = h.state().game.clone().unwrap();
    for field in
        ["AmbientSndDay", "AmbientSndNight", "EnvAudio", "MusicBattle", "MusicDay", "MusicNight"]
    {
        let table = mg_rules::rows::row_table("GIT ", &["AreaProperties"], field).unwrap();
        let name = game.row_name(&table, props.integer(field).unwrap()).expect(field);
        assert!(shown.contains(&name), "{field} is shown as {name:?}: {shown:?}");
    }
}

/// The raw fields view names what else a number stands for: a creature's
/// faction (the module's `repute.fac`, its own included), a conversation
/// line's animation, a store's pages by their structs' ids; and, with the
/// game's data, an item property's subtype and value, of the tables its
/// other fields name. Each but the pages in a list to choose another by
/// name.
#[test]
fn raw_fields_name_factions_animations_pages_and_property_parts() {
    use egui_kittest::kittest::Queryable;
    let dir = mg_testkit::scratch_dir("ui-raw-names");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let mut fac = mg_module::factions::Factions::of_module(&m);
    let smugglers = fac.add("Smugglers", false, 1);
    m.set_gff(ResKey::parse("repute", ResType::FAC).unwrap(), &fac.to_gff()).unwrap();
    let mut utc = mg_gff::Gff::new(*b"UTC ");
    utc.root.set("FactionID", mg_gff::Value::Word(smugglers as u16));
    m.set_gff(ResKey::parse("smuggler", ResType::UTC).unwrap(), &utc).unwrap();
    let mut dlg = mg_gff::Gff::new(*b"DLG ");
    let mut line = mg_gff::Struct::new(0);
    line.set("Animation", mg_gff::Value::Dword(35));
    dlg.root.set("EntryList", mg_gff::Value::List(vec![line]));
    m.set_gff(ResKey::parse("hello", ResType::DLG).unwrap(), &dlg).unwrap();
    let mut utm = mg_gff::Gff::new(*b"UTM ");
    let pages = vec![mg_gff::Struct::new(0), mg_gff::Struct::new(4)];
    utm.root.set("StoreList", mg_gff::Value::List(pages));
    m.set_gff(ResKey::parse("shop", ResType::UTM).unwrap(), &utm).unwrap();
    let mut uti = mg_gff::Gff::new(*b"UTI ");
    let mut p = mg_gff::Struct::new(0);
    for (l, v) in [("PropertyName", 0u16), ("Subtype", 0), ("CostValue", 2)] {
        p.set(l, mg_gff::Value::Word(v));
    }
    p.set("CostTable", mg_gff::Value::Byte(1));
    p.set("Param1", mg_gff::Value::Byte(255));
    uti.root.set("PropertiesList", mg_gff::Value::List(vec![p]));
    m.set_gff(ResKey::parse("ring", ResType::UTI).unwrap(), &uti).unwrap();
    let path = dir.join("names.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let root = mg_testkit::nwn_root();
    // (Each in a window of its own: the fields view's first list opened.)
    let open = |name: &str, t: ResType, items: bool| {
        let app = match &root {
            Some(root) => game_app(root, None),
            None => app_with(Vec::new()),
        };
        let mut h = harness(app, 1000.0, 700.0);
        h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
        h.run_steps(2);
        h.state_mut()
            .actions
            .push(mg_ui::Action::OpenTab(Tab::Gff(ResKey::parse(name, t).unwrap())));
        h.run_steps(3);
        if items {
            h.get_all_by_label_contains(" items").next().unwrap().click();
            h.run_steps(2);
        }
        h
    };
    let shown = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        h.query_all_by_role(egui::accesskit::Role::ComboBox)
            .filter_map(|n| n.accesskit_node().value())
            .collect()
    };
    let h = open("smuggler", ResType::UTC, false);
    assert!(shown(&h).contains(&"Smugglers".to_string()), "{:?}", shown(&h));
    let mut h = open("hello", ResType::DLG, true);
    h.get_all_by_label_contains("struct").last().unwrap().click();
    h.run_steps(2);
    assert!(shown(&h).contains(&"Bow".to_string()), "{:?}", shown(&h));
    let h = open("shop", ResType::UTM, true);
    h.get_by_label("[0] struct 0  Armor");
    h.get_by_label("[1] struct 4  Weapons");
    let Some(_) = root else {
        eprintln!("skipped the item property's parts: no game install");
        return;
    };
    let mut h = open("ring", ResType::UTI, true);
    h.get_all_by_label_contains("struct").last().unwrap().click();
    h.run_steps(2);
    let game = h.state().game.clone().unwrap();
    let name = |table: &str, row: usize| {
        let t = game.table(table).unwrap();
        game.string(mg_core::StrRef(t.get_int(row, "Name").unwrap() as u32)).unwrap()
    };
    let cost = game.table("iprp_costtable").unwrap().get(1, "Name").unwrap().to_lowercase();
    for want in [name("iprp_abilities", 0), name(&cost, 2)] {
        assert!(shown(&h).contains(&want), "{want:?} in {:?}", shown(&h));
    }
}

/// The raw fields view says an object's faction field of 0 puts it in the
/// PC faction, as Verify warns of it: a creature blueprint's, a placed
/// door's; not another faction's, nor a placed trigger's (the owner's
/// decision).
#[test]
fn raw_fields_warn_of_the_pc_faction() {
    use egui_kittest::kittest::Queryable;
    let dir = mg_testkit::scratch_dir("ui-raw-pc-faction");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let blueprint = |faction: u16| {
        let mut g = mg_gff::Gff::new(*b"UTC ");
        g.root.set("FactionID", mg_gff::Value::Word(faction));
        g
    };
    m.set_gff(ResKey::parse("guard", ResType::UTC).unwrap(), &blueprint(0)).unwrap();
    m.set_gff(ResKey::parse("hostile", ResType::UTC).unwrap(), &blueprint(1)).unwrap();
    let mut area = mg_gff::Gff::new(*b"GIT ");
    let placed = |faction: u32| {
        let mut s = mg_gff::Struct::new(1);
        s.set("Faction", mg_gff::Value::Dword(faction));
        s
    };
    area.root.set("Door List", mg_gff::Value::List(vec![placed(0)]));
    area.root.set("TriggerList", mg_gff::Value::List(vec![placed(0)]));
    m.set_gff(ResKey::parse("area", ResType::GIT).unwrap(), &area).unwrap();
    let path = dir.join("pcfac.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let warned = |name: &str, t: ResType, open: &[usize]| {
        let mut h = harness(app_with(Vec::new()), 1000.0, 700.0);
        h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
        h.run_steps(2);
        let key = ResKey::parse(name, t).unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
        h.run_steps(3);
        for &i in open {
            h.get_all_by_label_contains(" items").nth(i).unwrap().click();
            h.run_steps(2);
            h.get_all_by_label_contains("struct").last().unwrap().click();
            h.run_steps(2);
        }
        h.query_all_by_label_contains("The PC faction").count()
    };
    assert_eq!(warned("guard", ResType::UTC, &[]), 1);
    assert_eq!(warned("hostile", ResType::UTC, &[]), 0);
    // The GIT's lists in their order: the doors', then the triggers'.
    assert_eq!(warned("area", ResType::GIT, &[0]), 1, "a placed door");
    assert_eq!(warned("area", ResType::GIT, &[1]), 0, "a placed trigger");
}

/// Build › Compile Models compiles the module's own models kept as text,
/// as one step to undo; one whose supermodel is nowhere stays as text.
#[test]
fn the_module_s_text_models_are_compiled() {
    let Some((mut h, _)) = area_ui_harness("module-models") else { return };
    let base = "newmodel mg_base\nsetsupermodel mg_base NULL\nclassification character\n\
setanimationscale 1\nbeginmodelgeom mg_base\nnode dummy mg_base\n  parent NULL\nendnode\n\
node dummy arm\n  parent mg_base\nendnode\nendmodelgeom mg_base\ndonemodel mg_base\n";
    let orphan =
        base.replace("mg_base", "mg_orphan").replace("mg_orphan NULL", "mg_orphan mg_nowhere_zz");
    let key = |n: &str| ResKey::parse(n, ResType::MDL).unwrap();
    let edits = vec![
        mg_edit::Edit::SetResource { key: key("mg_base"), data: Some(base.into()) },
        mg_edit::Edit::SetResource { key: key("mg_orphan"), data: Some(orphan.clone().into()) },
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Models", edits)));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::CompileModels);
    h.run_steps(3);
    let model = |h: &mut Harness<'_, Moonglow>, n: &str| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.flush().unwrap();
        ws.module.get(&key(n)).unwrap().to_vec()
    };
    assert!(mg_mdl::is_binary(&model(&mut h, "mg_base")), "{:?}", h.state().log.entries);
    assert_eq!(model(&mut h, "mg_orphan"), orphan.as_bytes());
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.contains("Compile Models: 1 compiled")), "{log:?}");
    assert!(log.iter().any(|(_, m)| m.contains("Left as text: mg_orphan.mdl")), "{log:?}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Compile Models"));
}

/// The resource browser's Filter has the side panes' keys (GitHub issue
/// 12): Ctrl+F goes to it, Escape clears it, Down goes into the list,
/// where the arrow keys choose and Enter opens.
#[test]
fn the_resource_browser_s_filter_and_list_take_the_keys() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-browser-keys");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    show_resources(h.state_mut());
    h.run_steps(4);
    let over = h.get_by_label("Refresh").rect().center();
    h.hover_at(over);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run_steps(2);
    h.event(egui::Event::Text("zzz".into()));
    h.run_steps(2);
    assert_eq!(h.state().browser.filter, "zzz", "typed into the Filter");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().browser.filter, "", "Escape clears it");
    h.event(egui::Event::Text("nw_it_gem00".into()));
    h.run_steps(2);
    // Down: into the list, at its first row; again, the second.
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    assert_eq!(h.state().browser.cursor, Some(0));
    assert_eq!(h.state().browser.filter, "nw_it_gem00", "the arrow is the list's now");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.run_steps(2);
    h.key_press(egui::Key::Home);
    h.run_steps(2);
    // Page Down: the rows in sight less one, or the last row (review 5.16
    // WG1).
    h.key_press(egui::Key::PageDown);
    h.run_steps(2);
    let page = h.state().browser.cursor.unwrap();
    assert!(page >= 3, "a page down: row {page}");
    h.key_press(egui::Key::PageUp);
    h.run_steps(2);
    assert_eq!(h.state().browser.cursor, Some(0), "and a page back up");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    assert_eq!(h.state().browser.cursor, Some(1));
    // Enter opens the row the keys are at.
    let opened = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        (h.state().dock.iter_all_tabs())
            .filter_map(|(_, t)| match t {
                Tab::Resource(k) | Tab::Blueprint(k) => Some(k.to_string()),
                _ => None,
            })
            .collect()
    };
    assert!(opened(&h).is_empty());
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    let now = opened(&h);
    assert_eq!(now.len(), 1, "{now:?}");
    assert!(now[0].starts_with("nw_it_gem00"), "{now:?}");
}

/// Exit with a hak never saved beside a saved module asked "Save changes
/// to the module?", and its Save saved the module and then did nothing,
/// each time (the review of November 2026, S11): the hak's own question
/// is asked, and Exit goes on once it is answered (it was dropped, with
/// "then do that again" in the log, until a builder's report against 4.0).
#[test]
fn quitting_with_an_unsaved_hak_asks_about_the_hak() {
    let dir = mg_testkit::scratch_dir("ui-quit-unsaved-hak");
    let path = sample_module(&dir);
    std::fs::write(dir.join("mg_one.2da"), "2DA V2.0\n\n   A\n0  1\n").unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run();
    h.state_mut().haks[0].hak.add_files(&[dir.join("mg_one.2da")]);
    h.run();
    assert!(h.state().has_unsaved_work());
    for action in [mg_ui::Action::Quit, mg_ui::Action::SaveThen(Box::new(mg_ui::Action::Quit))] {
        h.state_mut().actions.push(action);
        h.run();
        let app = h.state();
        assert!(!app.quit_requested && app.confirm_discard.is_none(), "not the module's question");
        assert!(h.query_by_label("Save changes to New hak?").is_some(), "the hak's, by name");
        assert_eq!(h.state().side_then, Some(mg_ui::Action::Quit), "Exit waits for it");
        // Don't Save: Exit goes on.
        h.get_by_label("Don't Save").click();
        h.run();
        assert!(h.state().quit_requested, "then Exit");
        // (Again, with the hak as it was.)
        h.state_mut().quit_requested = false;
        mg_ui::hak_view::new_hak(h.state_mut());
        h.run();
        h.state_mut().haks[0].hak.add_files(&[dir.join("mg_one.2da")]);
        h.run();
    }
}

fn choose_resource(
    h: &mut Harness<'_, Moonglow>,
    label: &str,
    index: usize,
    modifiers: egui::Modifiers,
) {
    let pos = h.get_all_by_label(label).nth(index).unwrap().rect().center();
    h.hover_at(pos);
    press(h, pos, true, modifiers);
    press(h, pos, false, modifiers);
    settle(h);
}

#[test]
fn resources_export_selected_models() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-selected-models");
    let user = user_folder(&dir, &["override"]);
    let names = ["tower", "wall", "window", "yard"].map(|n| format!("keep_{n}.mdl"));
    for name in &names {
        std::fs::write(user.join("override").join(name), name.as_bytes()).unwrap();
    }
    let out = dir.join("out");
    let mut app = game_app_with(
        &root,
        Some(user),
        NoDialogs { folders: vec![out.clone()], ..Default::default() },
    );
    show_resources(&mut app);
    app.browser.filter = "keep_".into();
    app.browser.restypes.insert(ResType::MDL);
    let mut h = harness(app, 1000.0, 680.0);
    settle(&mut h);
    choose_resource(&mut h, &names[0], 0, egui::Modifiers::NONE);
    choose_resource(&mut h, &names[2], 0, egui::Modifiers::COMMAND);
    h.get_by_label(&names[0]).click_secondary();
    settle(&mut h);
    if std::env::var_os("MG_SHOT").is_some() {
        mg_testkit::gpu::hold();
        h.render().unwrap().save(mg_testkit::test_output().join("selected-models.png")).unwrap();
    }
    h.get_by_label("Export Selected as Files…").click();
    settle(&mut h);
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 2);
    for i in [0, 2] {
        assert_eq!(std::fs::read(out.join(&names[i])).unwrap(), names[i].as_bytes());
    }
}

/// The same model from three layers, in load order. Two of them
/// deliberately have the same label in the exact-copy test.
fn model_layers(out: &std::path::Path, labels: [&str; 3]) -> Option<Harness<'static, Moonglow>> {
    let root = mg_testkit::nwn_root()?;
    let mut app = game_app_with(
        root,
        None,
        NoDialogs { folders: vec![out.to_owned(); 4], ..Default::default() },
    );
    let game = std::sync::Arc::get_mut(app.game.as_mut().unwrap()).unwrap();
    for (i, label) in labels.into_iter().enumerate() {
        let mut files = mg_resman::MemContainer::new();
        files.insert(ResKey::parse("mg_copies", ResType::MDL).unwrap(), vec![i as u8]);
        game.resman.add(5000, label, mg_resman::LayerClass::Erf, files);
    }
    app.browser.filter = "mg_copies".into();
    show_resources(&mut app);
    let mut h = harness(app, 1100.0, 720.0);
    settle(&mut h);
    Some(h)
}

#[test]
fn resources_export_exact_layers_and_clear_the_range_on_refresh() {
    let dir = mg_testkit::scratch_dir("ui-export-exact-layers");
    let Some(mut h) = model_layers(&dir, ["top", "hak:same", "hak:same"]) else { return };
    let name = "mg_copies.mdl";
    h.get_by_label("Export 3 as Files…");
    choose_resource(&mut h, name, 0, egui::Modifiers::NONE);
    choose_resource(&mut h, name, 2, egui::Modifiers::SHIFT);
    choose_resource(&mut h, name, 1, egui::Modifiers::CTRL);
    let selected = |h: &Harness<'_, Moonglow>| {
        h.get_all_by_label(name)
            .map(|n| n.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&h), [true, false, true]);
    choose_resource(&mut h, name, 2, egui::Modifiers::SHIFT);
    assert_eq!(selected(&h), [false, true, true], "range from the row toggled off");
    choose_resource(&mut h, name, 1, egui::Modifiers::COMMAND);
    choose_resource(&mut h, name, 0, egui::Modifiers::COMMAND);
    assert_eq!(selected(&h), [true, false, true]);
    let menu = |h: &mut Harness<'_, Moonglow>| {
        h.get_all_by_label(name).nth(2).unwrap().click_secondary();
        settle(h);
        h.get_by_label("2 files selected");
        h.get_by_label("Export Selected as Files…").click();
        settle(h);
    };
    menu(&mut h);
    let top = dir.join(name);
    let low = dir.join("hak_same").join(name);
    assert_eq!(std::fs::read(&top).unwrap(), [0]);
    assert_eq!(std::fs::read(&low).unwrap(), [2], "the selected layer, even with identical labels");
    std::fs::write(&low, b"mine").unwrap();
    std::fs::remove_file(&top).unwrap();
    let sibling = low.with_added_extension("moonglow-tmp");
    std::fs::write(&sibling, b"unrelated").unwrap();
    menu(&mut h);
    h.get_by_label("Files Already in the Folder");
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(!top.exists());
    assert_eq!(std::fs::read(&low).unwrap(), b"mine");
    menu(&mut h);
    h.get_by_label_contains("Replace ").click();
    settle(&mut h);
    assert!(!top.exists(), "check the later file before writing the first one");
    assert_eq!(std::fs::read(&sibling).unwrap(), b"unrelated");
    assert_eq!(std::fs::read(&low).unwrap(), b"mine");
    menu(&mut h);
    h.get_by_label("Skip Those").click();
    settle(&mut h);
    assert_eq!(std::fs::read(&top).unwrap(), [0]);
    assert_eq!(std::fs::read(&sibling).unwrap(), b"unrelated");
    assert_eq!(std::fs::read(&low).unwrap(), b"mine");

    h.get_by_label("Refresh").click();
    settle(&mut h);
    choose_resource(&mut h, name, 2, egui::Modifiers::SHIFT);
    assert_eq!(selected(&h), [false, false, true], "old anchor gone");
    h.get_by_label("Overridden copies").click();
    settle(&mut h);
    h.get_by_label("Export 1 as Files…");
    h.get_by_label("Overridden copies").click();
    settle(&mut h);
    choose_resource(&mut h, name, 0, egui::Modifiers::SHIFT);
    assert_eq!(selected(&h), [true, false, false]);
    h.state_mut().browser.filter = "mg_copie".into();
    settle(&mut h);
    choose_resource(&mut h, name, 1, egui::Modifiers::SHIFT);
    assert_eq!(selected(&h), [false, true, false]);
}

#[test]
fn resources_export_rejects_aliases_before_either_batch_writes() {
    let dir = mg_testkit::scratch_dir("ui-export-aliases");
    let Some(mut h) = model_layers(&dir, ["top", "hak:a.b", "hak:A_b"]) else { return };
    let name = "mg_copies.mdl";
    h.get_by_label("Export 3 as Files…").click();
    settle(&mut h);
    let conflicts = |h: &Harness<'_, Moonglow>| {
        h.state()
            .log
            .entries
            .iter()
            .filter(|(_, msg)| {
                msg.contains("hak:a.b")
                    && msg.contains("hak:A_b")
                    && msg.contains("No files were written")
            })
            .count()
    };
    assert_eq!(conflicts(&h), 1);
    assert!(!dir.join(name).exists(), "the winner would have been written first");
    choose_resource(&mut h, name, 0, egui::Modifiers::NONE);
    choose_resource(&mut h, name, 2, egui::Modifiers::SHIFT);
    h.get_all_by_label(name).next().unwrap().click_secondary();
    settle(&mut h);
    h.get_by_label("Export Selected as Files…").click();
    settle(&mut h);
    assert_eq!(conflicts(&h), 2);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}

const WITH_FILES: &str = "Export Selected with Dependencies…";

fn export_model(name: &str, texture: &str, parent: &str) -> Vec<u8> {
    let source = format!(
        "newmodel {name}\nsetsupermodel {name} {parent}\nclassification Character\n\
        setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n parent NULL\nendnode\n\
        node trimesh box\n parent {name}\n bitmap {texture}\n verts 3\n 0 0 0\n 1 0 0\n 0 1 0\n\
        faces 1\n 0 1 2 1 0 0 0 0\nendnode\nendmodelgeom {name}\ndonemodel {name}\n"
    );
    mg_mdl::compile::compile(source.as_bytes(), &Default::default()).unwrap().binary
}

/// The top two layers have the same names as the selected lower copies.
/// The two models share a material and a supermodel from the active stack.
pub(super) fn dependency_app(dialogs: NoDialogs) -> Moonglow {
    use mg_resman::{LayerClass, MemContainer, ResMan, priority};
    let key = |name: &str| ResKey::from_filename(name).unwrap();
    let mut rm = ResMan::new();
    for (i, layer) in ["hak:top", "hak:same", "hak:same"].into_iter().enumerate() {
        let mut files = MemContainer::new();
        let texture = ["top", "middle", "shared"][i];
        files.insert(key("pack_a.mdl"), export_model(texture, texture, "parent"));
        files.insert(
            key("pack_b.mtr"),
            format!("texture0 direct{i}\ntexture1 pack_b\n").into_bytes(),
        );
        files.insert(key("pack_c.txi"), format!("envmaptexture env{i}\n").into_bytes());
        if i != 1 {
            files.insert(key("pack_only.mtr"), format!("texture0 direct{i}\n").into_bytes());
        }
        files.insert(key("shared.tga"), vec![i as u8]);
        files.insert(key("pack_a.pwk"), vec![i as u8]);
        if i == 0 {
            files.insert(key("pack_d.mdl"), export_model("second", "shared", "parent"));
            files.insert(key("pack_b.dds"), b"active image".to_vec());
            files.insert(key("pack_raw.nss"), b"// unchanged\r\n".to_vec());
            files.insert(
                key("shared.mtr"),
                b"texture0 pack_keep\ntexture1 missing_map\ncustomshaderfs lit\n".to_vec(),
            );
            files.insert(key("lit.shd"), b"#include \"private_inc\"\n".to_vec());
            for name in [
                "direct2.dds",
                "env2.tga",
                "direct1.dds",
                "env1.tga",
                "private_inc.shd",
                "unused.tga",
                "top.tga",
                "middle.tga",
            ] {
                files.insert(key(name), name.as_bytes());
            }
        }
        rm.add(priority::HAK_USER, layer, LayerClass::Erf, files);
    }
    let mut stock = MemContainer::new();
    stock.insert(key("parent.mdl"), export_model("parent", "unused", "NULL"));
    stock.insert(key("pack_keep.tga"), b"selected game file".to_vec());
    rm.add(priority::KEY, "key:base", LayerClass::Key, stock);
    let game = mg_rules::GameData::new(rm, mg_tlk::Tlk::new(Language::ENGLISH));
    let mut app = Moonglow::new_with_game(None, Some(game), Box::new(dialogs));
    app.browser.filter = "pack_".into();
    show_resources(&mut app);
    app
}

fn export_picture(h: &mut Harness<'_, Moonglow>, name: &str) {
    if std::env::var_os("MG_SHOT").is_some() {
        mg_testkit::gpu::hold();
        h.render().unwrap().save(mg_testkit::test_output().join(format!("{name}.png"))).unwrap();
    }
}

fn copy_menu(h: &mut Harness<'_, Moonglow>, name: &str, index: usize) {
    h.get_all_by_label(name).nth(index).unwrap().click_secondary();
    settle(h);
}

#[test]
fn resources_save_the_clicked_copy_even_with_repeated_labels() {
    let dir = mg_testkit::scratch_dir("ui-save-duplicate");
    let (raw, text) = (dir.join("renamed.mdl"), dir.join("readable.mdl"));
    let unique = dir.join("only.mtr");
    let app = dependency_app(NoDialogs {
        save: vec![unique.clone(), text.clone(), raw.clone()],
        ..Default::default()
    });
    let mut h = harness(app, 1000., 680.);
    settle(&mut h);
    // The read-only tab has only a label. Never offer Save As or Copy to
    // Module on the first layer's bytes when a different copy was opened.
    copy_menu(&mut h, "pack_a.mdl", 2);
    popup_item(&h, "View").click();
    settle(&mut h);
    h.get_by_label_contains("More than one layer named hak:same");
    assert!(h.query_by_label("Copy to Module").is_none());
    assert!(h.query_by_label("Save As…").is_none());
    let key = ResKey::from_filename("pack_a.mdl").unwrap();
    close_tab(h.state_mut(), &Tab::ResourceCopy { key, layer: "hak:same".into() });
    settle(&mut h);
    choose_resource(&mut h, "pack_a.mdl", 0, egui::Modifiers::NONE);
    for action in ["Save As…", "Save as Text…"] {
        copy_menu(&mut h, "pack_a.mdl", 2);
        assert!(h.query_by_label(WITH_FILES).is_none());
        assert!(h.query_by_label("Export Selected as Files…").is_none());
        h.get_by_label(action).click();
        settle(&mut h);
    }
    let original = export_model("shared", "shared", "parent");
    assert_eq!(std::fs::read(raw).unwrap(), original);
    assert_eq!(std::fs::read_to_string(text).unwrap(), mg_mdl::decompile(&original).unwrap());
    copy_menu(&mut h, "pack_a.mdl", 0);
    h.get_by_label("1 file selected");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // Only the later of the two identically named layers has this file.
    copy_menu(&mut h, "pack_only.mtr", 1);
    popup_item(&h, "View").click();
    settle(&mut h);
    h.get_by_label("Save As…").click();
    settle(&mut h);
    assert_eq!(std::fs::read(unique).unwrap(), b"texture0 direct2\n");
}

#[test]
fn resources_export_dependencies_of_the_selected_copies() {
    let dir = mg_testkit::scratch_dir("ui-dependency-selection");
    let (all, own) = (dir.join("all"), dir.join("own"));
    let mut app =
        dependency_app(NoDialogs { folders: vec![own.clone(), all.clone()], ..Default::default() });
    app.background_jobs = true;
    let mut h = harness(app, 1050., 690.);
    settle(&mut h);
    for (name, index) in [
        ("pack_a.mdl", 2),
        ("pack_b.mtr", 2),
        ("pack_c.txi", 2),
        ("pack_d.mdl", 0),
        ("pack_keep.tga", 0),
        ("pack_raw.nss", 0),
    ] {
        choose_resource(&mut h, name, index, egui::Modifiers::COMMAND);
    }
    copy_menu(&mut h, "pack_raw.nss", 0);
    h.get_by_label("6 files selected");
    h.get_all_by_label("Models as text").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().browser.models_as_text);
    if h.query_by_label(WITH_FILES).is_none() {
        copy_menu(&mut h, "pack_raw.nss", 0);
    }
    export_picture(&mut h, "export-menu");
    h.get_by_label(WITH_FILES).click();
    settle(&mut h);
    h.get_by_label("Export with Dependencies");
    let cursor = h.state().browser.cursor.unwrap();
    h.key_press(egui::Key::ArrowUp);
    settle(&mut h);
    assert_eq!(h.state().browser.cursor, Some(cursor));
    h.get_by_label("14 files to export");
    h.get_by_label("Dependencies (8)");
    h.get_by_label("Include game dependencies (1)");
    export_picture(&mut h, "export-review");
    h.get_by_label("Selected (6)").click();
    settle(&mut h);
    assert_eq!(h.query_all_by_label_contains("layer 3").count(), 3);
    h.get_by_label("key:base (layer 4) · game");
    export_picture(&mut h, "export-selected");
    h.get_by_label("Missing (1)").click();
    settle(&mut h);
    h.get_by_label("missing_map");
    assert!(!all.exists());
    h.get_by_label("Choose Folder…").click();
    settle(&mut h);
    let suffixes = ["hak_same/pack_a.mdl", "pack_d.mdl", "parent.mdl"];
    for suffix in suffixes {
        let data = std::fs::read(all.join(suffix)).unwrap();
        assert!(!mg_mdl::is_binary(&data), "{suffix}");
        assert!(mg_mdl::Model::read(&data).is_ok(), "{suffix}");
    }
    let check = |out: &std::path::Path| {
        assert_eq!(std::fs::read_dir(out.join("hak_same")).unwrap().count(), 3);
        assert_eq!(
            std::fs::read(out.join("hak_same/pack_b.mtr")).unwrap(),
            b"texture0 direct2\ntexture1 pack_b\n"
        );
        assert_eq!(
            std::fs::read(out.join("hak_same/pack_c.txi")).unwrap(),
            b"envmaptexture env2\n"
        );
        assert_eq!(std::fs::read(out.join("pack_keep.tga")).unwrap(), b"selected game file");
        assert_eq!(std::fs::read(out.join("pack_raw.nss")).unwrap(), b"// unchanged\r\n");
        assert_eq!(std::fs::read(out.join("shared.tga")).unwrap(), [0]);
        assert_eq!(std::fs::read(out.join("pack_a.pwk")).unwrap(), [0]);
        for name in ["shared.mtr", "lit.shd", "pack_b.dds", "direct2.dds", "env2.tga"] {
            assert!(out.join(name).is_file(), "{name}");
        }
        for name in [
            "pack_a.mdl",
            "pack_b.mtr",
            "pack_c.txi",
            "private_inc.shd",
            "unused.tga",
            "top.tga",
            "middle.tga",
            "direct1.dds",
            "env1.tga",
        ] {
            assert!(!out.join(name).exists(), "{name}");
        }
    };
    check(&all);
    h.get_by_label("Models as text").click();
    settle(&mut h);
    copy_menu(&mut h, "pack_a.mdl", 2);
    h.get_by_label(WITH_FILES).click();
    settle(&mut h);
    h.get_by_label("Include game dependencies (1)").click();
    settle(&mut h);
    h.get_by_label("13 files to export");
    h.get_by_label("Choose Folder…").click();
    settle(&mut h);
    check(&own);
    assert!(!own.join("parent.mdl").exists());
    assert_eq!(
        std::fs::read(own.join(suffixes[0])).unwrap(),
        export_model("shared", "shared", "parent")
    );
    assert_eq!(
        std::fs::read(own.join(suffixes[1])).unwrap(),
        export_model("second", "shared", "parent")
    );
}

#[test]
fn resources_review_can_be_cancelled_and_rechecks_the_load_order() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-dependency-reload");
    let user = user_folder(&dir, &["override"]);
    let folder = user.join("override");
    std::fs::write(folder.join("pack_m.mtr"), "texture0 pack_img\n").unwrap();
    std::fs::write(folder.join("pack_more.mtr"), "texture0 other\n").unwrap();
    std::fs::write(folder.join("pack_img.tga"), "old").unwrap();
    let out = dir.join("out");
    let mut app = game_app_with(
        root,
        Some(user),
        NoDialogs { folders: vec![out.clone()], ..Default::default() },
    );
    show_resources(&mut app);
    app.browser.filter = "pack_m".into();
    app.browser.restypes.insert(ResType::MTR);
    let mut h = harness(app, 1000., 680.);
    settle(&mut h);
    choose_resource(&mut h, "pack_m.mtr", 0, egui::Modifiers::NONE);
    let review = |h: &mut Harness<'_, Moonglow>| {
        copy_menu(h, "pack_m.mtr", 0);
        assert!(h.query_by_label("Models as text").is_none());
        h.get_by_label(WITH_FILES).click();
        settle(h);
        h.get_by_label("2 files to export");
    };
    review(&mut h);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(!out.exists());
    review(&mut h);
    let reload = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let before = h.state().load_orders();
        std::fs::write(folder.join(name), "new").unwrap();
        h.state_mut().run(mg_ui::Action::ReloadResources);
        settle(h);
        assert!(h.state().load_orders() > before);
    };
    reload(&mut h, "pack_new.tga");
    assert!(h.query_by_label("Choose Folder…").is_none());
    assert!(h.state().log.entries.iter().any(|(_, s)| s.contains("load order changed")));
    assert!(!out.exists());
    std::fs::create_dir(&out).unwrap();
    let existing = out.join("pack_img.tga");
    std::fs::write(&existing, "mine").unwrap();
    choose_resource(&mut h, "pack_m.mtr", 0, egui::Modifiers::NONE);
    review(&mut h);
    h.get_by_label("Choose Folder…").click();
    settle(&mut h);
    h.get_by_label("Files Already in the Folder");
    let cursor = h.state().browser.cursor.unwrap();
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_eq!(h.state().browser.cursor, Some(cursor));
    reload(&mut h, "pack_other.tga");
    h.get_by_label("Replace 1").click();
    settle(&mut h);
    assert_eq!(std::fs::read(existing).unwrap(), b"mine");
    assert!(!out.join("pack_m.mtr").exists());
}

#[test]
fn resources_dependency_collisions_stop_before_writing() {
    let dir = mg_testkit::scratch_dir("ui-dependency-collisions");
    let mut h = harness(
        dependency_app(NoDialogs { folders: vec![dir.clone()], ..Default::default() }),
        1000.,
        680.,
    );
    settle(&mut h);
    choose_resource(&mut h, "pack_b.mtr", 1, egui::Modifiers::NONE);
    choose_resource(&mut h, "pack_b.mtr", 2, egui::Modifiers::COMMAND);
    copy_menu(&mut h, "pack_b.mtr", 1);
    h.get_by_label(WITH_FILES).click();
    settle(&mut h);
    h.get_by_label("Choose Folder…").click();
    settle(&mut h);
    assert!(h.state().log.entries.iter().any(|(_, s)| s.contains("would both write")));
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0);
}

#[test]
fn resources_failed_text_conversion_never_replaces_with_binary() {
    let dir = mg_testkit::scratch_dir("ui-dependency-conversion");
    let mut app = dependency_app(NoDialogs { folders: vec![dir.clone(); 2], ..Default::default() });
    let game = std::sync::Arc::get_mut(app.game.as_mut().unwrap()).unwrap();
    let mut files = mg_resman::MemContainer::new();
    let bad = vec![0u8; 16];
    assert!(mg_mdl::is_binary(&bad) && mg_mdl::decompile(&bad).is_err());
    for name in ["parent.mdl", "pack_broken.mdl"] {
        files.insert(ResKey::from_filename(name).unwrap(), bad.clone());
        std::fs::write(dir.join(name), b"mine").unwrap();
    }
    game.resman.add(8000, "override", mg_resman::LayerClass::Erf, files);
    app.browser.models_as_text = true;
    let mut h = harness(app, 1000., 680.);
    settle(&mut h);
    for (selected, action, bad) in [
        ("pack_broken.mdl", "Export Selected as Files…", "pack_broken.mdl"),
        ("pack_d.mdl", WITH_FILES, "parent.mdl"),
    ] {
        choose_resource(&mut h, selected, 0, egui::Modifiers::NONE);
        copy_menu(&mut h, selected, 0);
        h.get_by_label(action).click();
        settle(&mut h);
        if action == WITH_FILES {
            h.get_by_label("Unreadable (1)");
            h.get_by_label("Unreadable files may have other dependencies.");
            h.get_by_label("parent.mdl");
            h.get_by_label("Choose Folder…").click();
            settle(&mut h);
        }
        h.get_by_label("Replace 1").click();
        settle(&mut h);
        assert_eq!(std::fs::read(dir.join(bad)).unwrap(), b"mine");
        let last = &h.state().log.entries.last().unwrap().1;
        assert!(last.contains(bad) && last.contains("as text"), "{last}");
    }
}

#[test]
fn resources_gather_after_refreshing_the_edited_module() {
    let dir = mg_testkit::scratch_dir("ui-dependency-module");
    let path = sample_module(&dir);
    let out = dir.join("out");
    let user = user_folder(&dir, &["override"]);
    std::fs::write(user.join("override/pack_dirty.mtr"), "texture0 missing_map\n").unwrap();
    let mut app = game_app_with(
        mg_testkit::corpus!(),
        Some(user),
        NoDialogs { folders: vec![out.clone()], ..Default::default() },
    );
    app.settings.no_last_area = true;
    app.open_module(&path);
    show_resources(&mut app);
    app.browser.filter = "pack_dirty".into();
    let mut h = harness(app, 1000., 680.);
    settle(&mut h);
    choose_resource(&mut h, "pack_dirty.mtr", 0, egui::Modifiers::NONE);
    copy_menu(&mut h, "pack_dirty.mtr", 0);
    let order = h.state().load_orders();
    // The new texture is in the workspace. The first job publishes it
    // to the module layer before following the material's references.
    h.state_mut()
        .ws
        .as_mut()
        .unwrap()
        .module
        .set(ResKey::from_filename("missing_map.tga").unwrap(), b"just added".to_vec());
    h.get_by_label(WITH_FILES).click();
    settle(&mut h);
    assert!(h.state().load_orders() > order);
    h.get_by_label("Missing (0)");
    h.get_by_label("missing_map.tga");
    h.get_by_label("Choose Folder…").click();
    settle(&mut h);
    assert_eq!(std::fs::read(out.join("missing_map.tga")).unwrap(), b"just added");
}
