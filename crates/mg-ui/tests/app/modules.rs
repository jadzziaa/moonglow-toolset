//! Modules as files: opening, saving, closing, recovering, building,
//! testing, publishing, exporting and importing; the module-wide editors.

use crate::common::*;

#[test]
fn welcome_then_open_a_module_through_the_dialog() {
    let dir = mg_testkit::scratch_dir("ui-open");
    let path = sample_module(&dir);
    let mut h = window_harness(app_with(vec![path.clone()]));
    h.run();
    h.get_by_label("Open Module…").click();
    h.run();
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    // The tree lists the area and the script; Module Properties is open.
    h.get_by_label("Areas (1)");
    h.get_by_label_contains("Scripts (1)");
    tree_row(&h, "Module Properties");
    assert!(h.state().log.entries.iter().any(|(_, m)| m.contains("Opened")));
}

#[test]
fn edit_undo_save_reopen() {
    let dir = mg_testkit::scratch_dir("ui-edit");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    // (The module opens on its Properties, not on an area.)
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();

    // Change the tag through the text field (commits when focus leaves).
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value("SAMPLE").find(is_input).expect("the tag's text field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("SAMPLE").find(is_input).expect("the tag's text field").type_text("RENAMED");
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    let tag_now = |app: &mut Moonglow| {
        let ws = app.ws.as_mut().unwrap();
        let g = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
        String::from_utf8_lossy(g.root.read(&ifo::MOD_TAG).as_bytes()).into_owned()
    };
    assert_eq!(tag_now(h.state_mut()), "RENAMED");
    assert!(h.state().title().ends_with(" *"), "title shows unsaved changes");

    // Undo with the keyboard.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(tag_now(h.state_mut()), "SAMPLE");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run();
    assert_eq!(tag_now(h.state_mut()), "RENAMED");

    // Save and read the file back.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    h.run();
    assert!(!h.state().title().ends_with(" *"));
    let reopened = Module::open(&path).unwrap();
    let info = reopened.info().unwrap();
    assert_eq!(info.root.read(&ifo::MOD_TAG).as_bytes(), b"RENAMED");
    assert!(dir.join("sample.mod.bak").is_file());
}

/// Advanced Controls shows the Build Module window's options without
/// growing it to the screen's height: its buttons stay in reach.
#[test]
fn the_build_window_s_advanced_controls_keep_its_buttons_in_reach() {
    let dir = mg_testkit::scratch_dir("ui-build-advanced");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.build = Some(Default::default());
    let mut h = harness(app, 1200.0, 1000.0);
    h.run();
    h.get_by_label("Advanced Controls").click();
    h.run();
    h.get_by_label("Creature CR");
    let done = h.get_by_label("Done").rect();
    assert!(done.bottom() < 800.0, "the buttons are in the window: {done:?}");
}

/// Module Properties' event rows yield at a window of 420, the least
/// (U30's #14): each field narrows, its "…" and Edit stay inside the
/// window; at 1000 the fields keep their 160.
#[test]
fn module_properties_event_rows_yield_to_a_narrow_window() {
    let dir = mg_testkit::scratch_dir("ui-module-events-420");
    let path = sample_module(&dir);
    for width in [420.0, 1000.0] {
        let mut app = app_with(Vec::new());
        app.open_module(&path);
        app.actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
        let mut h = harness(app, width, 600.0);
        settle(&mut h);
        // (The page's, not the menu bar's Edit.)
        let edits: Vec<egui::Rect> =
            h.get_all_by_label("Edit").map(|n| n.rect()).filter(|r| r.top() > 60.0).collect();
        assert!(edits.len() >= 10, "at {width}: the events' Edit buttons: {}", edits.len());
        for edit in &edits {
            assert!(edit.right() <= width, "at {width}: Edit at {edit:?} past the window");
        }
        if width > 900.0 {
            let fields = (h.get_all_by_role(egui::accesskit::Role::TextInput))
                .map(|n| n.rect())
                .filter(|r| edits.iter().any(|e| (e.center().y - r.center().y).abs() < 4.0));
            for field in fields {
                assert!((field.width() - 160.0).abs() < 1.0, "at {width}: {field:?}");
            }
        }
    }
}

/// Missing Resources' two columns of kinds stand the Dialogs board's 8
/// apart (`.two-c`; U30's #10: "Encounters" 4 from the check box after
/// it).
#[test]
fn the_build_window_s_missing_resources_columns_stand_8_apart() {
    let dir = mg_testkit::scratch_dir("ui-build-columns");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.build = Some(Default::default());
    let mut h = harness(app, 1200.0, 1000.0);
    h.run();
    h.get_by_label("Advanced Controls").click();
    h.run();
    // (The kinds: the check boxes under Advanced Controls, between
    // Missing Resources' heading and Compile's.)
    let under = h.get_by_label("Advanced Controls").rect().bottom();
    let heading = |name: &str| {
        let rects = h.get_all_by_label(name).map(|n| n.rect());
        rects.filter(|r| r.top() > under).map(|r| r.left()).next().unwrap()
    };
    let (from, to) = (heading("Missing Resources"), heading("Compile"));
    let boxes: Vec<egui::Rect> = (h.get_all_by_role(egui::accesskit::Role::CheckBox))
        .map(|n| n.rect())
        .filter(|r| r.top() > under && r.left() >= from - 0.5 && r.left() < to - 0.5)
        .collect();
    assert_eq!(boxes.len(), 11, "the eleven kinds: {boxes:?}");
    let first = boxes.iter().map(|r| r.left()).fold(f32::INFINITY, f32::min);
    let (left, right): (Vec<egui::Rect>, Vec<egui::Rect>) =
        boxes.iter().partition(|r| r.left() < first + 1.0);
    let end = left.iter().map(|r| r.right()).fold(0.0, f32::max);
    let next = right.iter().map(|r| r.left()).fold(f32::INFINITY, f32::min);
    assert!(next - end >= 7.5, "the columns {:.1} apart", next - end);
}

#[test]
fn closing_with_unsaved_changes_asks_first() {
    let dir = mg_testkit::scratch_dir("ui-unsaved");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = window_harness(app);
    set_tag(h.state_mut(), "EDITED");
    h.run();

    // Cancel keeps the module open.
    h.state_mut().actions.push(mg_ui::Action::Close);
    h.run();
    h.get_by_label("Save changes to sample.mod?");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().ws.is_some() && h.state().confirm_discard.is_none());

    // File › Open Folder… asks too (it opened the folder over the work).
    h.state_mut().actions.push(mg_ui::Action::OpenFolderDialog);
    h.run();
    h.get_by_label("Save changes to sample.mod?");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().ws.is_some() && h.state().confirm_discard.is_none());

    // Save saves, then closes.
    h.state_mut().actions.push(mg_ui::Action::Close);
    h.run();
    apart(&h, "Save").click();
    h.run();
    assert!(h.state().ws.is_none());
    assert_eq!(
        Module::open(&path).unwrap().info().unwrap().root.read(&ifo::MOD_TAG).as_bytes(),
        b"EDITED"
    );

    // Don't Save discards.
    h.state_mut().open_module(&path);
    set_tag(h.state_mut(), "DISCARDED");
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Close);
    h.run();
    h.get_by_label("Don't Save").click();
    h.run();
    assert!(h.state().ws.is_none());
    assert_eq!(
        Module::open(&path).unwrap().info().unwrap().root.read(&ifo::MOD_TAG).as_bytes(),
        b"EDITED"
    );
}

#[test]
fn test_from_here_plays_the_module_as_it_is_now() {
    let dir = mg_testkit::scratch_dir("ui-test-from-here");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    set_tag(&mut app, "UNSAVED");
    for a in std::mem::take(&mut app.actions) {
        app.run(a);
    }
    let start = ResRef::from_str("start").unwrap();
    let bytes =
        app.test_from_here_archive(start, [5.0, 6.5, 0.25], std::f32::consts::FRAC_PI_2).unwrap();
    let erf = mg_erf::Erf::read(&bytes).unwrap();
    let e = erf.entries.iter().find(|e| e.restype == ResType::IFO).unwrap();
    let info = Gff::read(&erf.data(e).unwrap()).unwrap();
    assert_eq!(info.root.read(&ifo::MOD_TAG).as_bytes(), b"UNSAVED");
    assert_eq!(info.root.read(&ifo::MOD_ENTRY_AREA), start);
    assert_eq!((info.root.read(&ifo::MOD_ENTRY_X), info.root.read(&ifo::MOD_ENTRY_Y)), (5.0, 6.5));
    assert!((info.root.read(&ifo::MOD_ENTRY_DIR_Y) - 1.0).abs() < 1e-6);
    // Nothing was saved.
    assert!(app.ws.as_ref().unwrap().is_modified());
    assert_eq!(
        Module::open(&path).unwrap().info().unwrap().root.read(&ifo::MOD_TAG).as_bytes(),
        b"SAMPLE"
    );
}

/// Saving a module that was never saved asks where first, and then does
/// what a save does once: the build before saving is not run for the
/// question and again for the answer, and not at all if it is called off.
#[test]
fn a_first_save_builds_once_and_not_when_called_off() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-first-save");
    let path = dir.join("fresh.mod");
    // The first Save As is called off, the second answered.
    let app =
        game_app_with(&root, None, NoDialogs { save: vec![path.clone()], ..Default::default() });
    let mut h = window_harness(app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::NewModule("Fresh".into()));
    h.run();
    h.state_mut().wizard = None;
    h.state_mut().settings.build_on_save = true;
    h.run();
    let builds = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().filter(|(_, m)| m == "Building Module…").count()
    };
    let dialogs = std::mem::replace(&mut h.state_mut().dialogs, Box::new(NoDialogs::default()));
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert_eq!(h.state().module_path(), None);
    assert_eq!(builds(&h), 0, "called off: nothing was done");
    h.state_mut().dialogs = dialogs;
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
    assert_eq!(builds(&h), 1, "{:?}", h.state().log.entries);
}

/// A project's `[tilesets] hidden` (The Domains of Dread's ask: four
/// versions of a set listed, one wanted): the Area Wizard leaves them out,
/// its first shown chosen, and Show Hidden Tilesets brings them back; an
/// area made on one is the module's as any other. Change Tileset leaves
/// them out too, but for the area's own.
#[test]
fn a_project_s_hidden_tilesets_are_left_out_of_the_pickers() {
    let root = mg_testkit::corpus!();
    let rules = "[tilesets]\nhidden = [\"tic01\", \"TCN*\"]\n";
    let dir = project_folder("ui-hidden-tilesets", &[("moonglow.toml", rules)]);
    let mut app = game_app(&root, None);
    app.settings.no_last_area = true;
    app.open_module(&dir);
    let mut h = harness(app, 1000.0, 800.0);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::AreaWizard);
    settle(&mut h);
    let wizard = |h: &Harness<'_, Moonglow>| match &h.state().wizard {
        Some(mg_ui::wizards::Wizard::NewArea(w)) => w.clone(),
        _ => panic!("the Area Wizard is open"),
    };
    let w = wizard(&h);
    let named =
        |r: &str| w.tilesets.iter().find(|t| t.resref.to_string() == r).unwrap().name.clone();
    let (castle, city) = (named("tic01"), named("tcn01"));
    assert!(
        w.hidden.len() >= 2
            && w.hidden.iter().all(|r| {
                let r = r.to_string();
                r == "tic01" || r.starts_with("tcn")
            })
    );
    assert!(h.query_by_label(&castle).is_none(), "{castle} hidden");
    assert!(h.query_by_label(&city).is_none(), "{city} hidden");
    let chosen = &w.tilesets[w.selected.unwrap()];
    assert!(!w.hidden.contains(&chosen.resref), "the first shown chosen");
    // Shown: chosen, and made.
    if std::env::var_os("MG_SHOT").is_some() {
        mg_testkit::gpu::hold();
        let shot = mg_testkit::scratch_dir("ui-hidden-tilesets-shot");
        h.render().unwrap().save(shot.join("wizard.png")).unwrap();
    }
    h.get_by_label_contains("Show hidden tilesets").click();
    h.run();
    assert!(wizard(&h).show_hidden);
    // (Down the list, out of its sight: chosen as a click does.)
    let castle_at = w.tilesets.iter().position(|t| t.name == castle);
    if let Some(mg_ui::wizards::Wizard::NewArea(w)) = &mut h.state_mut().wizard {
        w.selected = castle_at;
    }
    h.run();
    area_wizard_next(&mut h, 1);
    area_wizard_finish(&mut h);
    h.run_steps(3);
    let made = (h.state().ws.as_ref().unwrap().module.keys_of(ResType::ARE)).find_map(|k| {
        let ws = h.state().ws.as_ref().unwrap();
        let data = ws.module.get(k)?;
        let are = mg_gff::Gff::read(data).ok()?;
        (are.root.resref("Tileset")?.to_string() == "tic01").then_some(k.resref)
    });
    let made = made.expect("an area on the hidden tileset");
    // Change Tileset on it: the hidden ones out, but for its own.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(made)));
    h.run_steps(3);
    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label("Change Tileset…").click();
    h.run_steps(2);
    let d = h.state().change_tileset.as_ref().expect("the window is open");
    assert_eq!(d.from.to_string(), "tic01");
    assert!(d.hidden.iter().any(|r| r.to_string() == "tic01") && !d.show_hidden);
    h.get_by_label_contains("Show hidden tilesets");
}

#[test]
fn new_module_and_area_through_the_wizards() {
    wizard_roundtrip(false);
}

#[test]
fn save_as_folder_through_the_wizards() {
    wizard_roundtrip(true);
}

fn wizard_roundtrip(folder: bool) {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir(if folder { "ui-new-folder" } else { "ui-new-module" });
    let path = dir.join(if folder { "wizard.v1" } else { "wizard.mod" });
    let dialogs = if folder {
        std::fs::create_dir(&path).unwrap();
        NoDialogs { folders: vec![path.clone()], ..Default::default() }
    } else {
        NoDialogs { save: vec![path.clone()], ..Default::default() }
    };
    let app = game_app_with(&root, None, dialogs);
    let mut h = window_harness(app);
    h.run();

    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value("module000").find(is_input).expect("the name field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("module000").find(is_input).unwrap().type_text("Wizard Test");
    h.run();
    h.get_by_label("Create").click();
    h.run();

    // The Area Wizard follows, as in Aurora's Module Wizard, with the first
    // tileset chosen.
    h.run();
    let Some(mg_ui::wizards::Wizard::NewArea(w)) = &h.state().wizard else {
        panic!("the Area Wizard is open")
    };
    assert_eq!(w.selected, Some(0));
    h.get_by_label("Castle Interior").click();
    h.run();
    area_wizard_next(&mut h, 1);
    h.get_by_label("Small").click();
    h.run();
    area_wizard_finish(&mut h);
    h.run();
    let key = ResKey::parse("area001", ResType::ARE).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "{:?}", h.state().log.entries);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.get_by_label_contains("Areas (1)");
    // Open Area in the Area Viewer is on by default, as in Aurora.
    assert!(
        h.state().dock.find_tab(&Tab::Area(key.resref)).is_some(),
        "the area opens in a viewer"
    );
    assert!(h.state().dock.find_tab(&Tab::AreaProperties(key.resref)).is_none());
    let area = mg_gff::Gff::read(h.state().ws.as_ref().unwrap().module.get(&key).unwrap()).unwrap();
    assert_eq!(area.root.read(&mg_schema::are::TILESET), ResRef::from_str("tic01").unwrap());
    assert_eq!(
        (area.root.read(&mg_schema::are::WIDTH), area.root.read(&mg_schema::are::HEIGHT)),
        (4, 4)
    );

    if folder {
        menu_command(&mut h, "File", "Save As Folder…");
        assert!(path.join("module.ifo").is_file());
        assert!(path.join("area001.are").is_file());
        assert!(dir.join("wizard.v1.mod").is_file());
    } else {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
        h.run();
    }
    assert!(!h.state().has_unsaved_work());
    assert_eq!(h.state().settings.recent.first(), Some(&path));
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
    let saved = Module::open(&path).unwrap();
    let info = saved.info().unwrap();
    assert_eq!(saved.areas().unwrap(), [ResRef::from_str("area001").unwrap()]);
    assert_eq!(info.root.read(&ifo::MOD_ENTRY_AREA), ResRef::from_str("area001").unwrap());
    assert!(saved.contains(&ResKey::parse("repute", ResType::FAC).unwrap()));

    // Creating the area is one undoable step.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    let ws = h.state_mut().ws.as_mut().unwrap();
    assert!(!ws.module.contains(&key));
    let info = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    assert!(info.root.items(&ifo::MOD_AREA_LIST).is_empty());
}

#[test]
fn save_as_folder_redirects_save_and_clears_the_old_recovery_copy() {
    let dir = mg_testkit::scratch_dir("ui-archive-to-folder");
    let source = sample_module(&dir);
    let original = std::fs::read(&source).unwrap();
    let folder = dir.join("nasher.cfg");
    let mut app = app_with(Vec::new());
    app.recovery_dir = Some(dir.join("recovery"));
    app.open_module(&source);
    app.dialogs = Box::new(NoDialogs { folders: vec![folder.clone()], ..Default::default() });
    let mut h = window_harness(app);
    h.run();
    set_tag(h.state_mut(), "FIRST");
    h.run();
    let copy = h.state_mut().write_recovery().unwrap();
    assert!(copy.is_file());
    command_palette(&mut h, "save as folder");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().module_path(), Some(folder.clone()));
    assert!(!copy.exists());
    let tag =
        || Module::open(&folder).unwrap().info().unwrap().root.string("Mod_Tag").unwrap().to_vec();
    assert_eq!(tag(), b"FIRST");
    set_tag(h.state_mut(), "SECOND");
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    h.run();
    assert_eq!(tag(), b"SECOND");
    assert_eq!(std::fs::read(source).unwrap(), original);
}

#[test]
fn save_as_folder_from_a_project_leaves_the_project_and_existing_archive_alone() {
    let dir = mg_testkit::scratch_dir("ui-project-to-folder");
    let source = sample_module(&dir);
    let project = dir.join("project");
    Module::open(&source)
        .unwrap()
        .save_as(&ModuleLocation::Project { root: project.clone(), target: "default".into() })
        .unwrap();
    let folder = dir.join("copy.mod");
    let sibling = dir.join("copy.mod.mod");
    std::fs::write(&sibling, b"unrelated").unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_mod_beside_folder = true;
    app.dialogs = Box::new(NoDialogs { folders: vec![folder.clone()], ..Default::default() });
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("Top Bar").get_by_label("File").click();
    settle(&mut h);
    assert!(h.get_by_label("Save As Folder…").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::SaveAsFolderDialog);
    h.run();
    h.state_mut().open_module(&project);
    h.run();
    set_tag(h.state_mut(), "COPY");
    h.run();
    h.state_mut().actions.push(mg_ui::Action::SaveAsFolderDialog);
    h.run();
    assert_eq!(h.state().module_path(), Some(folder.clone()));
    assert!(h.state().ws.as_ref().unwrap().module.project.is_none());
    assert_eq!(std::fs::read(sibling).unwrap(), b"unrelated");
    let tag = |path: &std::path::Path| {
        Module::open(path).unwrap().info().unwrap().root.string("Mod_Tag").unwrap().to_vec()
    };
    assert_eq!(tag(&project), b"SAMPLE");
    assert_eq!(tag(&folder), b"COPY");
}

#[test]
fn save_as_folder_in_place_still_checks_claims() {
    let (dir, mut app) = claimed_project(
        "ui-folder-claims",
        "[claims]\nfile = \"claims.2da\"\n",
        &claims_table("cd", "claimed"),
    );
    app.dialogs = Box::new(NoDialogs { folders: vec![dir], ..Default::default() });
    let mut h = window_harness(app);
    h.run();
    h.state_mut().actions.push(rename_start("Market"));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::SaveAsFolderDialog);
    settle(&mut h);
    h.get_by_label("Areas Not Yours");
    assert!(h.state().has_unsaved_work());
}

#[test]
fn save_as_folder_cancel_and_collisions_leave_the_module_dirty() {
    let dir = mg_testkit::scratch_dir("ui-folder-collisions");
    let source = sample_module(&dir);
    let original = std::fs::read(&source).unwrap();
    let occupied = dir.join("occupied");
    std::fs::create_dir(&occupied).unwrap();
    std::fs::write(occupied.join("module.ifo"), b"unrelated").unwrap();
    let conflicts =
        [("other", "other.MOD"), ("old", "old.BackupMod"), ("temp", "temp.mod.moonglow-tmp")];
    for (_, name) in conflicts {
        std::fs::write(dir.join(name), b"archive").unwrap();
    }
    let mut app = app_with(Vec::new());
    app.open_module(&source);
    let mut h = window_harness(app);
    h.run();
    set_tag(h.state_mut(), "PENDING");
    h.run();
    let recent = h.state().settings.recent.clone();
    for choice in [None, Some(source.clone()), Some(occupied.clone())]
        .into_iter()
        .chain(conflicts.map(|(name, _)| Some(dir.join(name))))
    {
        h.state_mut().dialogs =
            Box::new(NoDialogs { folders: choice.into_iter().collect(), ..Default::default() });
        h.state_mut().actions.push(mg_ui::Action::SaveAsFolderDialog);
        h.run();
        assert_eq!(h.state().module_path(), Some(source.clone()));
        assert!(h.state().has_unsaved_work());
        assert_eq!(h.state().settings.recent, recent);
    }
    assert_eq!(std::fs::read(&source).unwrap(), original);
    assert_eq!(std::fs::read(occupied.join("module.ifo")).unwrap(), b"unrelated");
    assert_eq!(std::fs::read_dir(occupied).unwrap().count(), 1);
    for (folder, name) in conflicts {
        assert!(!dir.join(folder).exists());
        assert_eq!(std::fs::read(dir.join(name)).unwrap(), b"archive");
    }
}

#[test]
fn extensionless_save_as_still_saves_a_folder_with_the_same_copy_checks() {
    let dir = mg_testkit::scratch_dir("ui-extensionless-save");
    let source = sample_module(&dir);
    let original = std::fs::read(&source).unwrap();
    let folder = dir.join("unpacked");
    let mut app = app_with(Vec::new());
    app.open_module(&source);
    app.dialogs = Box::new(NoDialogs {
        save: vec![folder.clone(), source.with_extension("")],
        ..Default::default()
    });
    let mut h = window_harness(app);
    h.run();
    set_tag(h.state_mut(), "COPY");
    h.run();
    // First choice would overwrite the open archive as a companion.
    menu_command(&mut h, "File", "Save As…");
    assert_eq!(h.state().module_path(), Some(source.clone()));
    assert!(h.state().has_unsaved_work());
    assert!(!source.with_extension("").exists());
    menu_command(&mut h, "File", "Save As…");
    assert_eq!(h.state().module_path(), Some(folder.clone()));
    assert!(folder.join("module.ifo").is_file());
    assert!(!h.state().has_unsaved_work());
    assert_eq!(std::fs::read(source).unwrap(), original);
}

#[test]
fn recent_modules_reopen_from_the_welcome_page() {
    let dir = mg_testkit::scratch_dir("ui-recent");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    // (The module opens on its Properties, not on an area.)
    app.settings.no_last_area = true;
    app.open_module(&path);
    assert_eq!(app.settings.recent, std::slice::from_ref(&path));
    app.close();
    let mut h = window_harness(app);
    h.run();
    // (Its name, and the folder it is in: M4's U24.)
    h.get_by_label_contains("sample.mod in ").click();
    h.run();
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
}

/// Export Resources lists the module kind by kind, and one kind alone
/// when it is chosen: the buttons under the list are for those listed.
#[test]
fn export_lists_a_kind() {
    let dir = mg_testkit::scratch_dir("ui-export-kinds");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    for name in ["mg_one", "mg_two"] {
        m.set(ResKey::parse(name, ResType::NSS).unwrap(), b"void main() {}\n".to_vec());
    }
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.state_mut().actions.push(mg_ui::Action::ExportDialog(Vec::new()));
    h.run();
    let draft = h.state().export.clone().unwrap();
    assert!(draft.dependencies);
    // Every kind, each under its heading, the tree's kinds first.
    assert!(h.query_by_label("Areas (.are)").is_some());
    assert!(h.query_by_label("Scripts (.nss)").is_some());
    assert!(h.query_by_label("start.are").is_some());
    h.state_mut().export.as_mut().unwrap().kind = Some(ResType::NSS);
    h.run();
    assert!(h.query_by_label("start.are").is_none(), "scripts alone");
    assert!(h.query_by_label("mg_one.nss").is_some());
    let scripts =
        h.state().ws.as_ref().unwrap().module.keys().filter(|k| k.restype == ResType::NSS);
    let scripts: std::collections::BTreeSet<ResKey> = scripts.copied().collect();
    // (The window settles round its shorter list first.)
    h.run_steps(3);
    h.get_by_label(&format!("Select the {} Listed", scripts.len())).click();
    h.run();
    assert_eq!(h.state().export.as_ref().unwrap().selected, scripts);
    // With the filter, those it leaves.
    h.state_mut().export.as_mut().unwrap().filter = "mg_t".into();
    h.run_steps(3);
    h.get_by_label("Clear Them").click();
    h.run();
    let left = &h.state().export.as_ref().unwrap().selected;
    assert_eq!(left.len(), scripts.len() - 1);
    assert!(!left.contains(&ResKey::parse("mg_two", ResType::NSS).unwrap()));
}

/// An Export to an archive that is there asks what Aurora's asks (its
/// Export, captured 2026-10-29: Yes appends, No overwrites, Cancel does
/// nothing), with buttons named for what they do and each said
/// (Carcerian's ask on Discord, 2026-11-06): Append adds the resources to
/// it (what it held stays), Overwrite replaces it, Cancel writes nothing.
/// "Always do this" makes the answer Options › General's, which then does
/// it without asking.
#[test]
fn export_to_an_archive_that_is_there_asks_to_append_overwrite_or_cancel() {
    use mg_ui::settings::ExistingArchive;
    let dir = mg_testkit::scratch_dir("ui-export-ask");
    let source = sample_module(&dir);
    let erf = dir.join("kept.erf");
    let area = ResKey::parse("start", ResType::ARE).unwrap();
    let keep = ResKey::parse("w1_keep", ResType::NSS).unwrap();
    let held = |path: &std::path::Path| -> Vec<ResKey> {
        let bytes = std::fs::read(path).unwrap();
        let archive = mg_erf::Erf::read(&bytes).unwrap();
        archive.entries.iter().map(|e| ResKey::new(e.resref, e.restype)).collect()
    };
    // Exports `area` into the archive there (holding one script), with
    // Options' choice `existing`, answering `label` (with "Always do
    // this" ticked when `always`) where asked; what it holds then, and
    // Options' choice after.
    let export = |existing: ExistingArchive, label: Option<&str>, always: bool| {
        let mut old = mg_erf::ErfWriter::new(*b"ERF ");
        old.add(keep.resref, keep.restype, b"void main() {}\n".to_vec()).unwrap();
        std::fs::write(&erf, old.to_bytes().unwrap()).unwrap();
        let mut app = Moonglow::new(
            None,
            Box::new(NoDialogs { save: vec![erf.clone()], ..Default::default() }),
        );
        app.settings.export_existing = existing;
        app.open_module(&source);
        let mut h = window_harness(app);
        h.state_mut().actions.push(mg_ui::Action::ExportDialog(vec![area]));
        h.run();
        h.get_by_label("Export 1…").click();
        h.run();
        match label {
            Some(label) => {
                // Asked first: nothing written yet.
                assert_eq!(held(&erf), [keep], "asked before anything is written");
                h.get_by_label("kept.erf is there already.");
                h.get_by_label_contains("Append adds new resources, replaces matching names");
                h.get_by_label_contains("Overwrite replaces it");
                if always {
                    h.get_by_label("Always do this").click();
                    h.run();
                }
                h.get_by_label(label).click();
                h.run();
            }
            None => assert!(h.state().export_ask.is_none(), "not asked"),
        }
        assert!(h.state().export_ask.is_none(), "answered");
        (held(&erf), h.state().settings.export_existing)
    };
    let ask = ExistingArchive::Ask;
    let (appended, after) = export(ask, Some("Append"), false);
    assert!(appended.contains(&keep) && appended.contains(&area), "{appended:?}");
    assert_eq!(after, ask, "asked again next time");
    let (replaced, _) = export(ask, Some("Overwrite"), false);
    assert!(!replaced.contains(&keep) && replaced.contains(&area), "{replaced:?}");
    assert_eq!(export(ask, Some("Cancel"), true), (vec![keep], ask), "nothing written");
    // Always: the answer becomes Options' choice.
    let (appended, after) = export(ask, Some("Append"), true);
    assert!(appended.contains(&keep), "{appended:?}");
    assert_eq!(after, ExistingArchive::Append);
    assert_eq!(export(ask, Some("Overwrite"), true).1, ExistingArchive::Overwrite);
    // Options' choice: done without asking.
    let (appended, _) = export(ExistingArchive::Append, None, false);
    assert!(appended.contains(&keep) && appended.contains(&area), "{appended:?}");
    let (replaced, _) = export(ExistingArchive::Overwrite, None, false);
    assert!(!replaced.contains(&keep) && replaced.contains(&area), "{replaced:?}");
}

/// File › Export Changed Resources… (Twohand's ask): grayed on a module
/// just opened, with its tip; after edits and a save (the session
/// outlives a save), the Export window with exactly the resources changed
/// ticked (an edited area, an edited script, a new script), alone (not
/// what they use) and said; its Export writes those, as they are now.
#[test]
fn export_changed_resources_ticks_what_changed_since_the_module_was_opened() {
    let dir = mg_testkit::scratch_dir("ui-export-changed");
    let path = sample_module(&dir);
    let erf = dir.join("changed.erf");
    let mut app =
        Moonglow::new(None, Box::new(NoDialogs { save: vec![erf.clone()], ..Default::default() }));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    let menu_item = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("File").click();
        h.run();
        let item = h.get_by_label("Export Changed Resources…");
        let off = item.accesskit_node().is_disabled();
        item.hover();
        h.run();
        off
    };
    assert!(menu_item(&mut h), "nothing changed yet");
    assert!(h.query_by_label("No resource has changed since the module was opened").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    // An area's field and a script edited, a script added; saved.
    let area = ResKey::parse("start", ResType::ARE).unwrap();
    let hello = ResKey::parse("hello", ResType::NSS).unwrap();
    let added = ResKey::parse("mg_added", ResType::NSS).unwrap();
    let text = |t: &str| Some(t.as_bytes().to_vec());
    let edits = vec![
        mg_edit::Edit::SetField {
            key: area,
            path: mg_gff::GffPath::root(),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"CHANGED".to_vec())),
        },
        mg_edit::Edit::SetResource { key: hello, data: text("void main() { int changed; }\n") },
        mg_edit::Edit::SetResource { key: added, data: text("void main() {}\n") },
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Edits", edits)));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().is_modified(), "saved");
    assert!(!menu_item(&mut h), "changed since the module was opened, saved or not");
    h.get_by_label("Export Changed Resources…").click();
    h.run();
    let draft = h.state().export.clone().expect("the Export window");
    let wanted: std::collections::BTreeSet<ResKey> = [area, hello, added].into();
    assert_eq!(draft.selected, wanted);
    assert!(!draft.dependencies, "what changed alone, not what it uses");
    h.get_by_label("3 resources changed since the module was opened");
    h.run_steps(3);
    assert!(h.get_by_label("Select Changed").accesskit_node().is_disabled(), "all ticked already");
    h.get_by_label("Export 3…").click();
    settle(&mut h);
    let bytes = std::fs::read(&erf).expect("written");
    let archive = mg_erf::Erf::read(&bytes).unwrap();
    let held: std::collections::BTreeSet<ResKey> =
        archive.entries.iter().map(|e| ResKey::new(e.resref, e.restype)).collect();
    assert_eq!(held, wanted);
    let ws = h.state().ws.as_ref().unwrap();
    for e in &archive.entries {
        let k = ResKey::new(e.resref, e.restype);
        assert_eq!(archive.data(e).ok().as_deref(), ws.module.get(&k), "{k}: as it is now");
    }
}

/// Export Changed Resources with the game's data (a save makes the
/// custom palettes): the module opened again starts a session of its own;
/// a save with nothing changed changes nothing; a change
/// to module.ifo alone leaves the command grayed, and the window lists it
/// unticked; an area's .git edited ticks its .are and .gic with it; a
/// resource removed is said; a script typed in and not saved is warned
/// of, and goes out as stored. The archive holds exactly what is ticked.
#[test]
fn export_changed_resources_leaves_module_ifo_out_and_warns_of_unsaved_scripts() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-export-changed-edges");
    let path = sample_module(&dir);
    let area = ResKey::parse("start", ResType::ARE).unwrap();
    let git = ResKey::parse("start", ResType::GIT).unwrap();
    let gic = ResKey::parse("start", ResType::GIC).unwrap();
    let gone = ResKey::parse("mg_gone", ResType::NSS).unwrap();
    let hello = ResKey::parse("hello", ResType::NSS).unwrap();
    let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(git, Gff::new(*b"GIT ").to_bytes().unwrap());
    m.set(gic, Gff::new(*b"GIC ").to_bytes().unwrap());
    m.set(gone, b"void main() {}\n".to_vec());
    m.save().unwrap();
    let erf = dir.join("changed.erf");
    let dialogs = NoDialogs { save: vec![erf.clone()], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    settle(&mut h);
    let changed = |h: &Harness<'_, Moonglow>| {
        h.state().ws.as_ref().unwrap().changed_since_opened().changed.clone()
    };
    let grayed = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("File").click();
        h.run();
        let off = h.get_by_label("Export Changed Resources…").accesskit_node().is_disabled();
        h.key_press(egui::Key::Escape);
        h.run();
        off
    };
    // The first save makes the custom palettes the module lacked: new
    // resources, changed. Opened again (a session of its own), and saved
    // with nothing changed: nothing changed.
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert!(changed(&h).iter().all(|k| k.restype == ResType::ITP), "{:?}", changed(&h));
    h.state_mut().open_module(&path);
    settle(&mut h);
    assert_eq!(changed(&h), [], "another session");
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert_eq!(changed(&h), [], "a save alone changes nothing");
    // module.ifo alone: grayed.
    let field = |key: ResKey, label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
        key,
        path: mg_gff::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    let xp = field(ifo_key, "Mod_XPScale", mg_gff::Value::Byte(50));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("XP", vec![xp])));
    h.run();
    assert_eq!(changed(&h), [ifo_key]);
    assert!(grayed(&mut h), "module.ifo alone is not exported");
    // The area's .git edited, a script removed, another typed in unsaved.
    let edits = vec![
        field(git, "Tag", mg_gff::Value::String(b"CHANGED".to_vec())),
        mg_edit::Edit::SetResource { key: gone, data: None },
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Edits", edits)));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(hello)));
    h.run();
    h.state_mut().script_tools.jump = Some((hello, 0));
    h.run_steps(3);
    h.event(egui::Event::Text("// typed\n".into()));
    h.run_steps(3);
    assert!(h.state().script_text(hello).unwrap().starts_with("// typed"));
    assert!(!grayed(&mut h));
    h.state_mut().actions.push(mg_ui::Action::ExportChangedDialog);
    h.run_steps(3);
    let draft = h.state().export.clone().expect("the Export window");
    let wanted: std::collections::BTreeSet<ResKey> = [area, git, gic].into();
    assert_eq!(draft.selected, wanted, "the area whole, module.ifo unticked");
    h.get_by_label("1 resource changed since the module was opened");
    h.get_by_label("Checked with their areas' other files (2).");
    h.get_by_label_contains("module.ifo changed too, left unchecked");
    h.get_by_label("1 resource was removed since, not exported.");
    h.get_by_label_contains("Careful: open with unsaved changes, which the export leaves out");
    h.get_by_label("Export 3…").click();
    settle(&mut h);
    let bytes = std::fs::read(&erf).expect("written");
    let archive = mg_erf::Erf::read(&bytes).unwrap();
    let held: std::collections::BTreeSet<ResKey> =
        archive.entries.iter().map(|e| ResKey::new(e.resref, e.restype)).collect();
    assert_eq!(held, wanted);
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.module.get(&hello), Some(&b"void main() { }\n"[..]), "as stored");
}

/// File dialogs that answer from `NoDialogs`' lists and note where each
/// started (what a save suggested, where an open began).
struct Started(NoDialogs, std::rc::Rc<std::cell::RefCell<Vec<Option<std::path::PathBuf>>>>);

impl mg_ui::Dialogs for Started {
    fn open_file(
        &mut self,
        kind: mg_ui::FileKind,
        start: Option<&std::path::Path>,
    ) -> Option<std::path::PathBuf> {
        self.1.borrow_mut().push(start.map(std::path::Path::to_path_buf));
        mg_ui::Dialogs::open_file(&mut self.0, kind, start)
    }
    fn save_file(
        &mut self,
        kind: mg_ui::FileKind,
        suggested: Option<&std::path::Path>,
    ) -> Option<std::path::PathBuf> {
        self.1.borrow_mut().push(suggested.map(std::path::Path::to_path_buf));
        mg_ui::Dialogs::save_file(&mut self.0, kind, suggested)
    }
    fn pick_folder(
        &mut self,
        title: &str,
        start: Option<&std::path::Path>,
    ) -> Option<std::path::PathBuf> {
        mg_ui::Dialogs::pick_folder(&mut self.0, title, start)
    }
}

/// Export's and Import's file dialogs open in the user folder's `erf`
/// folder, as Aurora's do (a builder's uploader watches it), then where
/// the last archive was written or read (Carcerian's ask on Discord,
/// 2026-11-06); in the module's folder without either.
#[test]
fn export_and_import_open_in_the_erf_folder_then_the_last_one() {
    let dir = mg_testkit::scratch_dir("ui-export-folder");
    let source = sample_module(&dir);
    let user = dir.join("user");
    let erf_dir = user.join("erf");
    let other = dir.join("other");
    std::fs::create_dir_all(&erf_dir).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    let area = ResKey::parse("start", ResType::ARE).unwrap();
    let written = other.join("start.erf");
    let started = std::rc::Rc::default();
    let dialogs = NoDialogs {
        save: vec![written.clone(), written.clone()],
        open: vec![written.clone()],
        ..Default::default()
    };
    let export = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::ExportDialog(vec![area]));
        h.run();
        h.get_by_label("Export 1…").click();
        h.run();
        if h.state().export_ask.is_some() {
            h.get_by_label("Overwrite").click();
            h.run();
        }
    };

    // No user folder: the module's folder, as before.
    let mut app =
        Moonglow::new(None, Box::new(Started(NoDialogs::default(), std::rc::Rc::clone(&started))));
    app.open_module(&source);
    let mut h = window_harness(app);
    export(&mut h);
    assert_eq!(started.borrow().as_slice(), [Some(dir.join("start.erf"))]);
    assert_eq!(h.state().settings.erf_folder, None, "cancelled: nothing remembered");
    started.borrow_mut().clear();

    // The user folder's `erf` first.
    let mut app = Moonglow::new(None, Box::new(Started(dialogs, std::rc::Rc::clone(&started))));
    app.install = Some(mg_resman::GameInstall::new(dir.join("game"), Some(user.clone()), "en"));
    app.open_module(&source);
    let mut h = window_harness(app);
    export(&mut h);
    assert!(written.is_file());
    assert_eq!(started.borrow().as_slice(), [Some(erf_dir.join("start.erf"))]);
    assert_eq!(h.state().settings.erf_folder.as_ref(), Some(&other), "remembered");
    // Then the folder last written: Export's and Import's.
    export(&mut h);
    h.state_mut().actions.push(mg_ui::Action::ImportDialog);
    h.run();
    assert_eq!(
        started.borrow()[1..],
        [Some(other.join("start.erf")), Some(other.clone())],
        "the folder last written"
    );
    // A remembered folder that is gone: the `erf` folder again.
    std::fs::remove_dir_all(&other).unwrap();
    started.borrow_mut().clear();
    h.state_mut().import = None;
    h.state_mut().actions.push(mg_ui::Action::ImportDialog);
    h.run();
    assert_eq!(started.borrow().as_slice(), [Some(erf_dir.clone())]);
}

#[test]
fn export_then_import_into_another_module() {
    let dir = mg_testkit::scratch_dir("ui-transfer");
    let source = sample_module(&dir);
    let erf = dir.join("start.erf");
    let area = ResKey::parse("start", ResType::ARE).unwrap();

    // Export the area from the sample module.
    let mut app = Moonglow::new(
        None,
        Box::new(NoDialogs {
            save: vec![erf.clone()],
            open: vec![erf.clone()],
            ..Default::default()
        }),
    );
    app.open_module(&source);
    let mut h = window_harness(app);
    h.state_mut().actions.push(mg_ui::Action::ExportDialog(vec![area]));
    h.run();
    h.get_by_label("Export 1…").click();
    h.run();
    let bytes = std::fs::read(&erf).unwrap();
    let archive = mg_erf::Erf::read(&bytes).unwrap();
    assert!(archive.entries.iter().any(|e| e.resref == area.resref && e.restype == ResType::ARE));

    // Import it into a module without areas.
    let target = dir.join("target.mod");
    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_TAG, ExoString::from("TARGET"));
    m.set_info(&info).unwrap();
    m.save_as(&ModuleLocation::Archive(target.clone())).unwrap();
    h.state_mut().open_module(&target);
    h.state_mut().actions.push(mg_ui::Action::ImportDialog);
    h.run();
    h.get_by_label("Import").click();
    h.run();
    let ws = h.state_mut().ws.as_mut().unwrap();
    assert!(ws.module.contains(&area));
    assert_eq!(ws.module.areas().unwrap(), [area.resref]);
    // One undoable step.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&area));
}

/// GitHub issue 40 (ELadner): Import Resources of an archive with many
/// resources the module has. Select All and Select None tick and clear
/// every one to overwrite at once, as Aurora's Overwrite page's do; the
/// window is resized by its corner, the list taking the room; and the
/// import overwrites those ticked.
#[test]
fn import_resources_chooses_every_overwrite_at_once_and_resizes() {
    let dir = mg_testkit::scratch_dir("ui-import-overwrites");
    let source = sample_module(&dir);
    let erf = dir.join("many.erf");
    let mut app = Moonglow::new(
        None,
        Box::new(NoDialogs {
            save: vec![erf.clone()],
            open: vec![erf.clone()],
            ..Default::default()
        }),
    );
    app.open_module(&source);
    // Sixty scripts, exported, then changed in the module: the archive's
    // are those it has.
    let keys: Vec<ResKey> =
        (0..60).map(|i| ResKey::parse(&format!("mg_many_{i:02}"), ResType::NSS).unwrap()).collect();
    let script = |text: &str| {
        let edits = keys
            .iter()
            .map(|k| mg_edit::Edit::SetResource { key: *k, data: Some(text.as_bytes().to_vec()) })
            .collect();
        mg_edit::Command::new("scripts", edits)
    };
    app.actions.push(mg_ui::Action::Apply(script("void main() {}\n")));
    let mut h = harness(app, 1000.0, 900.0);
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::ExportDialog(keys.clone()));
    settle(&mut h);
    h.get_by_label("Export 60…").click();
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Apply(script("// changed\nvoid main() {}\n")));
    h.state_mut().actions.push(mg_ui::Action::ImportDialog);
    settle(&mut h);
    let ticked = |h: &Harness<'_, Moonglow>| {
        let draft = h.state().import.as_ref().expect("Import Resources open");
        (draft.overwrites.iter().filter(|(_, on)| *on).count(), draft.overwrites.len())
    };
    assert_eq!(ticked(&h), (0, 60), "none to overwrite at first");
    h.get_by_label("Select All").click();
    settle(&mut h);
    assert_eq!(ticked(&h), (60, 60));
    h.get_by_label("60 of 60 to overwrite");
    h.get_by_label("Select None").click();
    settle(&mut h);
    assert_eq!(ticked(&h), (0, 60));
    // Its corner dragged down and right: a larger window, the list in it
    // longer (the buttons under it as far down).
    let is_window =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Window;
    let window = |h: &Harness<'_, Moonglow>| {
        h.get_all_by_label("Import Resources").find(is_window).expect("the window").rect()
    };
    let (was, import_was) = (window(&h), h.get_by_label("Import").rect());
    let corner = was.right_bottom() - egui::vec2(3.0, 3.0);
    h.hover_at(corner);
    h.run_steps(2);
    press(&h, corner, true, egui::Modifiers::NONE);
    for k in 1..=6 {
        h.hover_at(corner + egui::vec2(10.0, 25.0) * k as f32);
        h.run_steps(1);
    }
    press(&h, corner + egui::vec2(60.0, 150.0), false, egui::Modifiers::NONE);
    settle(&mut h);
    let now = window(&h);
    assert!(now.height() > was.height() + 130.0, "resized: {now:?} from {was:?}");
    assert!(now.width() > was.width() + 40.0, "wider: {now:?} from {was:?}");
    let import_now = h.get_by_label("Import").rect();
    assert!(
        import_now.top() > import_was.top() + 130.0,
        "the list takes the room: Import at {import_now:?}, was {import_was:?}; {now:?} from {was:?}"
    );
    assert!(now.contains(import_now.center()), "the buttons in the window: {import_now:?}");
    assert!((now.top() - was.top()).abs() < 2.0, "its top stays: {now:?} from {was:?}");
    let pointer = corner + egui::vec2(60.0, 150.0);
    assert!((now.right_bottom() - pointer).length() < 12.0, "its corner at the pointer: {now:?}");
    // (A picture to look at, where there is a GPU.)
    if let Some(dir) = shot_dir("ui-import-overwrites")
        && adapter()
    {
        mg_testkit::gpu::hold();
        let img = h.render().expect("render");
        img.save(dir.join("resized.png")).unwrap();
    }
    // Imported with every one ticked: the archive's scripts in the module.
    h.get_by_label("Select All").click();
    settle(&mut h);
    h.get_by_label("Import").click();
    settle(&mut h);
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    for k in &keys {
        assert_eq!(ws.module.get(k).unwrap(), b"void main() {}\n", "{k}");
    }
}

/// An area's `.are` exported without the resources it uses still takes
/// its `.git` and `.gic` (the builders' reports on 1.25.1: the window
/// lists the three apart, and the archive held the `.are` alone, which
/// imports as an area with nothing placed in it), as Export as Files does.
#[test]
fn an_area_exported_alone_takes_its_git_and_gic() {
    let dir = mg_testkit::scratch_dir("ui-export-area-alone");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    for (t, kind) in [(ResType::GIT, *b"GIT "), (ResType::GIC, *b"GIC ")] {
        m.set(ResKey::parse("start", t).unwrap(), Gff::new(kind).to_bytes().unwrap());
    }
    let area = ResKey::parse("start", ResType::ARE).unwrap();
    let mut are = m.gff(&area).unwrap().unwrap();
    are.root.set("OnEnter", mg_gff::Value::ResRef(b"hello".to_vec()));
    m.set_gff(area, &are).unwrap();
    m.save().unwrap();
    let alone = dir.join("start.erf");
    let with_script = dir.join("with-script.erf");
    let dialogs =
        NoDialogs { save: vec![alone.clone(), with_script.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_export_dependencies = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    // An override adds the referenced script just this once. The area's
    // own files must travel together in both archives.
    for (include, path) in [(true, with_script), (false, alone)] {
        h.state_mut().actions.push(mg_ui::Action::ExportDialog(vec![area]));
        h.run();
        assert!(!h.state().export.as_ref().unwrap().dependencies);
        if include {
            h.get_by_label("Include the resources they use").click();
            h.run();
        }
        h.get_by_label("Export 1…").click();
        h.run();
        let bytes = std::fs::read(path).unwrap();
        let archive = mg_erf::Erf::read(&bytes).unwrap();
        let mut names: Vec<_> =
            archive.entries.iter().map(|e| ResKey::new(e.resref, e.restype).to_string()).collect();
        names.sort();
        let mut expected = vec!["start.are", "start.gic", "start.git"];
        if include {
            expected.insert(0, "hello.nss");
        }
        assert_eq!(names, expected);
    }
}

/// Files for File › Import Files… and Import Folder…: a script the sample
/// module has, changed; a new blueprint; a new area's three files; a
/// blueprint that doesn't read and the module's properties, refused.
fn import_files_folder(dir: &std::path::Path) -> (std::path::PathBuf, Vec<std::path::PathBuf>) {
    let files = dir.join("files");
    std::fs::create_dir_all(&files).unwrap();
    let gff = |t: &[u8; 4]| Gff::new(*t).to_bytes().unwrap();
    let mut written = Vec::new();
    for (name, bytes) in [
        ("hello.nss", b"// imported\nvoid main() { }\n".to_vec()),
        ("guard.utc", gff(b"UTC ")),
        ("market.are", gff(b"ARE ")),
        ("market.git", gff(b"GIT ")),
        ("market.gic", gff(b"GIC ")),
        ("broken.uti", b"not a GFF".to_vec()),
        ("module.ifo", gff(b"IFO ")),
    ] {
        std::fs::write(files.join(name), bytes).unwrap();
        written.push(files.join(name));
    }
    (files, written)
}

/// El Grillo's request (2026-11-03): File › Import Files… brings loose
/// files into the module through Import Resources, as an archive's
/// resources come: what the module has to overwrite or not (none until
/// ticked), what is refused and why, the new area in the area list, all
/// one step to undo. Import Folder… takes a folder's files, and with the
/// script ticked, overwrites it.
#[test]
fn import_files_and_a_folder_through_the_menu() {
    let dir = mg_testkit::scratch_dir("ui-import-files");
    let path = sample_module(&dir);
    let (folder, files) = import_files_folder(&dir);
    let dialogs = NoDialogs { open_many: vec![files], folders: vec![folder], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.open_module(&path);
    let mut h = harness(app, 1000.0, 800.0);
    settle(&mut h);
    let hello = ResKey::parse("hello", ResType::NSS).unwrap();
    let guard = ResKey::parse("guard", ResType::UTC).unwrap();
    let market = ResKey::parse("market", ResType::ARE).unwrap();
    let script = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.flush().unwrap();
        String::from_utf8_lossy(ws.module.get(&hello).unwrap()).into_owned()
    };
    h.get_by_label("File").click();
    h.run();
    h.get_by_label("Import Files…").click();
    settle(&mut h);
    {
        let draft = h.state().import.as_ref().expect("Import Resources open");
        assert_eq!(draft.name, "7 files");
        assert_eq!(draft.resources.len(), 5);
        assert_eq!(draft.overwrites, [(hello, false)]);
        assert_eq!(draft.refused.len(), 2, "{:?}", draft.refused);
    }
    h.get_by_label("7 files: 5 resources, 4 new");
    h.get_by_label("Not imported (2):");
    h.get_by_label_contains("broken.uti: doesn't read as a GFF");
    h.get_by_label_contains("module.ifo: the module itself");
    // No stamp line: files say nothing of what they were made from.
    assert!(h.query_by_label("It doesn't say what it was made from.").is_none());
    h.get_by_label("Import").click();
    settle(&mut h);
    {
        let ws = h.state().ws.as_ref().unwrap();
        assert!(ws.module.contains(&guard) && ws.module.contains(&market));
        assert!(!ws.module.contains(&ResKey::parse("broken", ResType::UTI).unwrap()));
        assert_eq!(ws.module.areas().unwrap(), [ResRef::from_str("start").unwrap(), market.resref]);
    }
    assert_eq!(script(&mut h), "void main() { }\n", "not ticked: the module's own kept");
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(_, m)| m == "Imported 7 files: 4 added, 0 replaced, 1 kept"),
        "{log:?}"
    );
    assert!(log.iter().any(|(l, m)| *l == mg_ui::Level::Warning && m.starts_with("Not imported:")));
    // One step to undo.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    {
        let ws = h.state().ws.as_ref().unwrap();
        assert!(!ws.module.contains(&guard) && !ws.module.contains(&market));
        assert_eq!(ws.module.areas().unwrap(), [ResRef::from_str("start").unwrap()]);
    }

    // The folder: its files, the script ticked to overwrite.
    h.get_by_label("File").click();
    h.run();
    h.get_by_label("Import Folder…").click();
    settle(&mut h);
    assert_eq!(h.state().import.as_ref().unwrap().name, "files/");
    h.get_by_label("hello.nss").click();
    settle(&mut h);
    h.get_by_label("1 of 1 to overwrite");
    h.get_by_label("Import").click();
    settle(&mut h);
    assert_eq!(script(&mut h), "// imported\nvoid main() { }\n");
    assert!(h.state().ws.as_ref().unwrap().module.contains(&guard));
}

/// A script to be replaced whose editor holds unsaved typing: the import
/// window says so beside it, and warns once it is ticked (the editor
/// keeps the typing, and saving it would write over what was imported).
#[test]
fn import_files_says_which_editors_hold_unsaved_changes() {
    let dir = mg_testkit::scratch_dir("ui-import-files-unsaved");
    let path = sample_module(&dir);
    let (_, files) = import_files_folder(&dir);
    let dialogs = NoDialogs { open_many: vec![files], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.open_module(&path);
    let hello = ResKey::parse("hello", ResType::NSS).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(hello)));
    let mut h = harness(app, 1000.0, 800.0);
    settle(&mut h);
    h.state_mut().script_tools.jump = Some((hello, 0));
    h.run_steps(3);
    h.event(egui::Event::Text("// typed\n".into()));
    h.run_steps(3);
    h.ctx.memory_mut(|m| m.surrender_focus(egui::Id::unique(("script", hello))));
    h.state_mut().actions.push(mg_ui::Action::ImportFilesDialog);
    settle(&mut h);
    assert_eq!(h.state().import.as_ref().unwrap().unsaved, [hello]);
    h.get_by_label("hello.nss (open, with unsaved changes)");
    assert!(h.query_by_label_contains("Careful: one checked item is open").is_none());
    h.get_by_label("Select All").click();
    settle(&mut h);
    h.get_by_label(
        "Careful: one checked item is open with unsaved changes. The import replaces it in the \
         module, but its editor keeps your changes, and saving them writes over what was imported.",
    );
    h.get_by_label("Import").click();
    settle(&mut h);
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.starts_with("Replaced while open with unsaved changes")));
    assert!(h.state().script_text(hello).unwrap().starts_with("// typed\n"), "the editor's kept");
}

/// A script that comes without its compiled script is compiled as it is
/// imported, with the module's scripts that include it, into the same
/// step: Undo takes the compiled scripts back with it. With compiling on
/// save off, it isn't, and the window and the log say so.
#[test]
fn import_files_compiles_a_script_that_comes_alone() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-import-files-compile");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let user = ResKey::parse("mg_user", ResType::NSS).unwrap();
    m.set(user, b"#include \"mg_inc\"\nvoid main() { Greet(); }\n".to_vec());
    m.set(ResKey::parse("mg_inc", ResType::NSS).unwrap(), b"void Greet() { }\n".to_vec());
    m.save().unwrap();
    let files = dir.join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("mg_new.nss"), "void main() { PrintString(\"new\"); }\n").unwrap();
    std::fs::write(files.join("mg_inc.nss"), "void Greet() { PrintString(\"hi\"); }\n").unwrap();
    std::fs::write(files.join("mg_bad.nss"), "void main() { nope }\n").unwrap();
    let dialogs = NoDialogs { folders: vec![files.clone(), files], ..Default::default() };
    let mut app = game_app_with(&root, None, dialogs);
    app.settings.auto_compile = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    settle(&mut h);
    let ncs = |name: &str| ResKey::parse(name, ResType::NCS).unwrap();
    let has = |h: &Harness<'_, Moonglow>, name: &str| {
        h.state().ws.as_ref().unwrap().module.contains(&ncs(name))
    };
    h.state_mut().actions.push(mg_ui::Action::ImportFolderDialog);
    settle(&mut h);
    h.get_by_label_contains("Compiled as they are imported");
    h.get_by_label("Select All").click();
    settle(&mut h);
    h.get_by_label("Import").click();
    settle(&mut h);
    assert!(has(&h, "mg_new"), "compiled as it came in");
    assert!(has(&h, "mg_user"), "it includes the include imported");
    assert!(!has(&h, "mg_bad") && !has(&h, "mg_inc"));
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.starts_with("Compiled as imported:")), "{log:?}");
    assert!(log.iter().any(|(l, m)| *l == mg_ui::Level::Error && m.contains("mg_bad")), "{log:?}");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert!(!has(&h, "mg_new") && !has(&h, "mg_user"), "one step: its compiles undone too");
    // Compiling on save off: not compiled, and said.
    h.state_mut().settings.auto_compile = false;
    h.state_mut().actions.push(mg_ui::Action::ImportFolderDialog);
    settle(&mut h);
    h.get_by_label_contains("Not compiled (no .ncs comes with them");
    h.get_by_label("Import").click();
    settle(&mut h);
    assert!(
        h.state()
            .ws
            .as_ref()
            .unwrap()
            .module
            .contains(&ResKey::parse("mg_new", ResType::NSS).unwrap())
    );
    assert!(!has(&h, "mg_new"));
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(l, m)| *l == mg_ui::Level::Warning && m.starts_with("Not compiled")));
}

/// A file dropped onto the window, as the window's system hands it over.
#[derive(Debug)]
pub(crate) struct DroppedFile(pub(crate) std::path::PathBuf);

impl egui::DroppedFile for DroppedFile {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

pub(crate) fn drop_files(h: &mut Harness<'_, Moonglow>, paths: &[std::path::PathBuf]) {
    let input = h.input_mut();
    input.hovered_files.clear();
    for p in paths {
        input.dropped_files.push(std::sync::Arc::new(DroppedFile(p.clone())));
    }
    settle(h);
}

/// Qlippoth's addition to El Grillo's request (2026-11-03): files and
/// folders dropped onto the window open Import Resources with them, as
/// File › Import Files… does; an `.erf` dropped alone imports as File ›
/// Import… does, a hak opens in the hak editor and a `.mod` opens as the
/// module. With no module open, nothing is imported, and the log says
/// so. (What dragging them over the window says: the screen
/// `import_files`.)
#[test]
fn files_dropped_onto_the_window_are_imported() {
    let dir = mg_testkit::scratch_dir("ui-import-dropped");
    let path = sample_module(&dir);
    let (folder, files) = import_files_folder(&dir);
    let mut h = harness(Moonglow::new(None, Box::new(NoDialogs::default())), 1000.0, 800.0);
    settle(&mut h);
    // No module: nothing.
    drop_files(&mut h, &files);
    assert!(h.state().import.is_none());
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Warning && m.starts_with("Nothing imported")),
        "{log:?}"
    );
    // A .mod alone: opened.
    drop_files(&mut h, std::slice::from_ref(&path));
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
    // Files and a folder: in Import Resources, as one.
    let gone = dir.join("guard.utc");
    std::fs::write(&gone, Gff::new(*b"UTC ").to_bytes().unwrap()).unwrap();
    drop_files(&mut h, &[folder.clone(), gone]);
    {
        let draft = h.state().import.as_ref().expect("Import Resources open");
        assert_eq!(draft.name, "2 files and folders");
        assert!(!draft.archive);
        assert!(draft.refused.iter().any(|r| r.contains("guard.utc is among the files twice")));
    }
    h.get_by_label("Cancel").click();
    settle(&mut h);
    // An archive among files: refused, and said why.
    let erf = dir.join("some.erf");
    let mut w = mg_erf::ErfWriter::new(*b"ERF ");
    w.add(ResRef::from_str("mg_dropped").unwrap(), ResType::NSS, b"void main() {}".to_vec())
        .unwrap();
    std::fs::write(&erf, w.to_bytes().unwrap()).unwrap();
    drop_files(&mut h, &[erf.clone(), files[1].clone()]);
    let draft = h.state().import.as_ref().unwrap();
    assert!(draft.refused.iter().any(|r| r.contains("File › Import…")), "{:?}", draft.refused);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    // An .erf alone: its resources, as File › Import… has them.
    drop_files(&mut h, std::slice::from_ref(&erf));
    let draft = h.state().import.as_ref().unwrap();
    assert!(draft.archive);
    assert_eq!(draft.resources, [ResKey::parse("mg_dropped", ResType::NSS).unwrap()]);
    h.get_by_label("It doesn't say what it was made from.");
    h.get_by_label("Import").click();
    settle(&mut h);
    let ws = h.state().ws.as_ref().unwrap();
    assert!(ws.module.contains(&ResKey::parse("mg_dropped", ResType::NSS).unwrap()));
    // A hak alone: in the hak editor.
    let hak = dir.join("mine.hak");
    std::fs::write(&hak, mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap()).unwrap();
    drop_files(&mut h, std::slice::from_ref(&hak));
    assert!(h.state().haks.iter().any(|d| d.hak.path.as_deref() == Some(hak.as_path())));
    assert!(h.state().import.is_none());
}

/// A module that is a folder is written as a `.mod` beside the folder too
/// when it is saved, as Aurora saves a module directory; not with
/// Options › General's switch off.
#[test]
fn a_folder_module_is_saved_as_a_mod_beside_it() {
    let dir = mg_testkit::scratch_dir("ui-folder-mod");
    let path = sample_module(&dir);
    let folder = dir.join("unpacked");
    let beside = dir.join("unpacked.mod");
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    {
        let ws = app.ws.as_mut().unwrap();
        ws.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    }
    let mut h = window_harness(app);
    h.run();
    assert!(!h.state().settings.no_mod_beside_folder, "on unless switched off");
    h.state_mut().settings.no_mod_beside_folder = true;
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert!(folder.join("module.ifo").is_file() || folder.join("module.ifo.json").is_file());
    assert!(!beside.exists(), "not with the option off");
    h.state_mut().settings.no_mod_beside_folder = false;
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    let packed = mg_module::Module::open(&beside).expect("the .mod beside the folder");
    let ours = h.state().ws.as_ref().unwrap();
    assert_eq!(packed.keys().count(), ours.module.keys().count());
    assert!(matches!(ours.module.location, Some(ModuleLocation::Folder(_))), "still the folder's");
    // Saved again: the one there is kept as its backup.
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert!(dir.join("unpacked.BackupMod").is_file());
}

/// A `.mod` with a folder of its name beside it (a module directory, as
/// Aurora keeps one) asks which to open, as Aurora does: the folder (saved
/// into, and written as the `.mod` too), or the `.mod`; Options › General
/// opens either without asking (GitHub issue 30).
/// The question of a .mod with its folder beside it keeps its answer with
/// Always do this (Options › General › Questions), and isn't asked again
/// (a builder's ask: a question always given the same answer).
#[test]
fn a_mod_with_its_folder_beside_it_is_answered_once_for_all() {
    let dir = mg_testkit::scratch_dir("ui-mod-folder-always");
    let path = sample_module(&dir);
    let folder = dir.join("sample");
    Module::open(&path).unwrap().save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let mut h = window_harness(app_with(vec![path.clone(), path.clone()]));
    h.run();
    let location = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref()?.module.location.clone();
    h.get_by_label("Open Module…").click();
    h.run();
    h.get_by_label("Always do this").click();
    h.run();
    h.get_by_label("Open .mod File").click();
    h.run();
    assert_eq!(location(&h), Some(ModuleLocation::Archive(path.clone())));
    assert_eq!(h.state().settings.module_folders, mg_ui::settings::ModuleFolders::Module);
    // Not asked again: the .mod.
    h.state_mut().actions.push(mg_ui::Action::Close);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenModuleDialog);
    h.run();
    assert!(h.state().module_folder.is_none(), "not asked");
    assert_eq!(location(&h), Some(ModuleLocation::Archive(path)));
}

#[test]
fn a_mod_with_its_folder_beside_it_asks_which_to_open() {
    let dir = mg_testkit::scratch_dir("ui-mod-folder");
    let path = sample_module(&dir);
    let folder = dir.join("sample");
    Module::open(&path).unwrap().save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let mut h = window_harness(app_with(vec![path.clone()]));
    h.run();
    let location = |h: &Harness<'_, Moonglow>| h.state().ws.as_ref()?.module.location.clone();
    // File › Open Module… (the welcome page's button): asked first.
    h.get_by_label("Open Module…").click();
    h.run();
    assert_eq!(h.state().module_folder.as_deref(), Some(path.as_path()));
    assert!(h.state().ws.is_none(), "nothing opened before the answer");
    h.get_by_label_contains("A directory with the same name has been found");
    h.get_by_label("Open Directory").click();
    h.run();
    assert_eq!(location(&h), Some(ModuleLocation::Folder(folder.clone())));
    assert!(h.state().module_folder.is_none());
    assert_eq!(h.state().settings.recent.first(), Some(&folder), "the folder is remembered");
    assert_eq!(h.state().settings.module_folders, mg_ui::settings::ModuleFolders::Ask);
    // An edit saved goes into the folder, and into the .mod beside it.
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let text = b"void main() { int saved; }\n".to_vec();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "edit",
        vec![mg_edit::Edit::SetResource { key, data: Some(text.clone()) }],
    )));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert_eq!(std::fs::read(folder.join("hello.nss")).unwrap(), text);
    assert_eq!(Module::open(&path).unwrap().get(&key), Some(&text[..]));
    // The .mod again (Recent Modules): asked again; the .mod opened.
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
    h.run();
    assert!(h.state().module_folder.is_some(), "asked again");
    h.get_by_label("Open .mod File").click();
    h.run();
    assert_eq!(location(&h), Some(ModuleLocation::Archive(path.clone())));
    // Cancel opens nothing: the module open stays.
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
    h.run();
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().module_folder.is_none());
    assert_eq!(location(&h), Some(ModuleLocation::Archive(path.clone())));
    // Options › General: always the folder, or always the .mod.
    use mg_ui::settings::ModuleFolders;
    assert_eq!(h.state().settings.module_folders, ModuleFolders::Ask, "asks unless chosen");
    h.state_mut().settings.module_folders = ModuleFolders::Folder;
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
    h.run();
    assert!(h.state().module_folder.is_none(), "not asked");
    assert_eq!(location(&h), Some(ModuleLocation::Folder(folder.clone())));
    h.state_mut().settings.module_folders = ModuleFolders::Module;
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
    h.run();
    assert!(h.state().module_folder.is_none(), "not asked");
    assert_eq!(location(&h), Some(ModuleLocation::Archive(path.clone())));
    // A folder of its name with no module in it (no module.ifo) is no
    // module directory: the .mod opens as it is.
    h.state_mut().settings.module_folders = ModuleFolders::Ask;
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("notes.txt"), "not a module").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
    h.run();
    assert!(h.state().module_folder.is_none());
    assert_eq!(location(&h), Some(ModuleLocation::Archive(path)));
}

/// The welcome page's Recent modules tell a module folder from the `.mod`
/// beside it (GitHub issue 30: both showed as their names alone): a
/// folder's name ends in `/`, and the folder each is in follows it.
#[test]
fn the_welcome_page_tells_a_folder_from_its_mod() {
    let dir = mg_testkit::scratch_dir("ui-welcome-recent");
    let path = sample_module(&dir);
    let folder = dir.join("sample");
    Module::open(&path).unwrap().save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let mut app = app_with(Vec::new());
    app.settings.recent = vec![folder.clone(), path.clone()];
    app.settings.module_folders = mg_ui::settings::ModuleFolders::Folder;
    let mut h = window_harness(app);
    h.run();
    // (Named with the folder each is in: M4's U24.)
    let place = dir.file_name().unwrap().to_string_lossy().into_owned();
    let mod_row =
        h.get_by_label_contains("sample.mod in ").accesskit_node().label().unwrap_or_default();
    assert!(mod_row.ends_with(&place), "{mod_row}");
    h.get_by_label_contains("sample/ in ").click();
    h.run();
    let location = h.state().ws.as_ref().unwrap().module.location.clone();
    assert_eq!(location, Some(ModuleLocation::Folder(folder)));
}

/// The folder beside a `.mod` is found by its name in any case, as Aurora
/// on Windows finds it (`Sample/` beside `sample.mod`, on Linux): asked
/// about, opened, and saved as that `.mod`, not a second one.
#[test]
fn a_mod_s_folder_in_another_case_is_found() {
    let dir = mg_testkit::scratch_dir("ui-mod-folder-case");
    let path = sample_module(&dir);
    let folder = dir.join("Sample");
    Module::open(&path).unwrap().save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let mut h = window_harness(app_with(vec![path.clone()]));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path.clone()));
    h.run();
    assert_eq!(h.state().module_folder.as_deref(), Some(path.as_path()), "asked");
    h.get_by_label(&folder.display().to_string());
    h.get_by_label("Open Directory").click();
    h.run();
    let location = h.state().ws.as_ref().unwrap().module.location.clone();
    assert_eq!(location, Some(ModuleLocation::Folder(folder.clone())));
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    let mods: Vec<String> = (std::fs::read_dir(&dir).unwrap().flatten())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.to_ascii_lowercase().ends_with(".mod"))
        .collect();
    assert_eq!(mods, ["sample.mod"], "the .mod beside it, not a second one");
}

#[test]
fn module_name_in_every_language_and_variables() {
    let dir = mg_testkit::scratch_dir("ui-loc-vars");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    // (The module opens on its Properties, not on an area.)
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    let info = |app: &mut Moonglow| {
        let ws = app.ws.as_mut().unwrap();
        ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap().root.clone()
    };

    // String Edit: add a German name.
    in_page(&h, "Basic").get_by_label("…").click();
    h.run();
    h.get_by_label("Add Text").click();
    h.run();
    let edit = h.state().loc_edit.clone().expect("String Edit is open");
    assert_eq!(edit.entries.len(), 1, "the sample name is empty; one new entry");
    {
        let e = h.state_mut().loc_edit.as_mut().unwrap();
        e.entries[0].0 = Language::GERMAN;
        e.entries[0].2 = "Beispiel".into();
        e.strref = "12".into();
    }
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    let name: LocString = info(h.state_mut()).read(&ifo::MOD_NAME);
    assert_eq!(name.get(Language::GERMAN, Gender::Male), Some(&b"Beispiel"[..]));
    assert_eq!(name.strref.0, 12);

    // Variables on the Advanced tab (scrolled to: below the edge).
    page(&mut h, "Advanced");
    h.run();
    click_in_sight(&mut h, "Variables (0)…");
    h.run();
    h.get_all_by_label("Add").last().unwrap().click();
    h.run();
    {
        let v = h.state_mut().var_edit.as_mut().unwrap();
        v.rows[0].name = "nLevel".into();
        v.rows[0].value = "7".into();
    }
    h.run();
    // The name's field shows a whole name (32 characters), also in a
    // window just opened.
    let name_width = h
        .get_all_by_value("nLevel")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .expect("the name's field")
        .rect()
        .width();
    assert!(name_width >= 250.0, "the name's field is {name_width} wide");
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    let vars = info(h.state_mut()).items(&ifo::VAR_TABLE).to_vec();
    assert_eq!(vars.len(), 1);
    assert_eq!(vars[0].get("Value"), Some(&mg_gff::Value::Int(7)));
    // Each window's OK is one undoable step.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert!(info(h.state_mut()).items(&ifo::VAR_TABLE).is_empty());
}

/// Build › NWSync Content…: a module folder whose project names an NWSync
/// server, the game's storage holding its manifest and one of its two
/// data files. Opened, the layer is in the game data (the log says so);
/// the window says what is here, and that a token from the builder's own
/// file signs in (never the token); Sync, through a server of the test's
/// own, downloads the other into the cache, and it reads.
#[test]
fn nwsync_content_from_the_build_menu() {
    const TOKEN: &str = "ui-s3cret-token";
    use mg_core::sha1::sha1;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-nwsync-content");
    let user = user_folder(&dir, &["hak"]);
    let here = b"2DA V2.0\n\n   Label\n0  here\n".to_vec();
    let away = b"2DA V2.0\n\n   Label\n0  downloaded\n".to_vec();
    let (k_here, k_away) = (
        ResKey::parse("mg_here", ResType::TWODA).unwrap(),
        ResKey::parse("mg_away", ResType::TWODA).unwrap(),
    );
    let entries =
        [(k_here, sha1(&here), here.len() as u32), (k_away, sha1(&away), away.len() as u32)];
    let manifest = mg_nwsync::manifest::write(&entries);
    let url = "https://nwsync.example.org";
    mg_nwsync::fixtures::write_storage(
        &user.join("nwsync"),
        &[mg_nwsync::fixtures::Registered {
            sha1: sha1(&manifest),
            origin_url: url.into(),
            created_at: 1,
            last_used_at: 1,
            resources: entries.iter().map(|(k, s, _)| (*k, *s)).collect(),
            cached: Some(manifest.clone()),
        }],
        &[vec![(sha1(&here), here.clone())]],
    );
    let folder = dir.join("module");
    Module::open(&sample_module(&dir))
        .unwrap()
        .save_as(&ModuleLocation::Folder(folder.clone()))
        .unwrap();
    std::fs::write(folder.join("moonglow.toml"), format!("[nwsync]\nsource = \"{url}\"\n"))
        .unwrap();
    std::fs::create_dir_all(folder.join(".moonglow")).unwrap();
    let cache = dir.join("cache");
    let own = format!(
        "[nwsync]\ncache = '{}'\ntoken = '{TOKEN}'\nhost = 'nwsync.example.org'\n",
        cache.display()
    );
    std::fs::write(folder.join(".moonglow/user.toml"), own).unwrap();
    let mut app = game_app(&root, Some(user));
    app.background_jobs = true;
    let hex = mg_nwsync::sha1_hex(&sha1(&manifest));
    let (served, asked) = (away.clone(), std::sync::Arc::new(std::sync::Mutex::new(Vec::new())));
    let (latest, log_of) = (hex.clone(), asked.clone());
    // (The data file is held until the test lets it go: the Sync seen
    // under way.)
    let (go, held) = std::sync::mpsc::channel::<()>();
    let held = std::sync::Mutex::new(held);
    app.nwsync_content.fetch = Some(mg_nwsync::fetch::from_fn(move |u: &str| {
        log_of.lock().unwrap().push(u.to_string());
        let h = mg_nwsync::sha1_hex(&mg_core::sha1::sha1(&served));
        Ok(if u.ends_with("/latest") {
            Some(latest.clone().into_bytes())
        } else if u.ends_with(&h) {
            let _ = held.lock().unwrap().recv_timeout(std::time::Duration::from_secs(30));
            Some(mg_erf::compressedbuf::compress(&served, *b"NSYC").unwrap())
        } else {
            None
        })
    }));
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let log = |h: &Harness<'_, Moonglow>| -> String {
        h.state().log.entries.iter().map(|(_, m)| m.as_str()).collect::<Vec<_>>().join("\n")
    };
    assert!(log(&h).contains(&format!("NWSync content: manifest {}", &hex[..8])), "{}", log(&h));
    let read = |h: &Harness<'_, Moonglow>, k: &ResKey| {
        h.state().game.as_ref().unwrap().resman.get(k).map(|d| d.into_owned())
    };
    assert_eq!(read(&h, &k_here).unwrap(), here);
    assert!(read(&h, &k_away).is_err());
    let until_done = |h: &mut Harness<'_, Moonglow>| {
        let started = std::time::Instant::now();
        while h.state().nwsync_content.running() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed().as_secs() < 30, "it never ended");
        }
        h.run_steps(2);
    };
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("NWSync Content…").click();
    h.run_steps(1);
    until_done(&mut h);
    let s = h.state().nwsync_content.survey.clone().expect("looked");
    assert_eq!((s.in_game, s.in_cache, s.missing.len()), (1, 0, 1));
    h.get_by_label_contains("1 data file (");
    h.get_by_label("Signed in with a token from .moonglow/user.toml");
    assert!(h.query_by_label_contains(TOKEN).is_none());
    assert!(!log(&h).contains(TOKEN));
    h.get_by_label("Sync").click();
    h.run_steps(1);
    // Under way it is no job (the window takes input meanwhile), and the
    // Status Bar shows it as one: its title and a bar; gone when it ends.
    let shown = |h: &Harness<'_, Moonglow>| {
        h.get_by_label("Status Bar")
            .query_by(|n| n.role() == egui::accesskit::Role::ProgressIndicator)
            .map(|n| n.accesskit_node().label().unwrap_or_default())
    };
    let started = std::time::Instant::now();
    while shown(&h).as_deref() != Some("Sync NWSync Content, under way") {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed().as_secs() < 30, "never shown: {:?}", shown(&h));
    }
    assert!(!h.state().busy(), "no job");
    go.send(()).unwrap();
    until_done(&mut h);
    until_done(&mut h);
    assert_eq!(shown(&h), None, "gone with the Sync");
    let c = &h.state().nwsync_content;
    assert_eq!(c.error, None, "{}", log(&h));
    assert!(c.synced.as_deref().is_some_and(|l| l.starts_with("1 data file of 1 downloaded")));
    assert!(c.survey.as_ref().is_some_and(|s| s.complete()), "{:?}", c.survey);
    assert_eq!(read(&h, &k_away).unwrap(), away);
    assert!(mg_nwsync::Cache::new(&cache).contains(&sha1(&away)));
    // (The data the game had was asked for not at all.)
    let asked = asked.lock().unwrap().clone();
    assert!(!asked.iter().any(|u| u.ends_with(&mg_nwsync::sha1_hex(&sha1(&here)))), "{asked:?}");
}

/// Moonglow's cache folder, in these tests, is their own (the shared
/// `own_cache`, set before `main`): no test writes the user's NWSync
/// cache or Test Module's `test-user` in `~/.cache/moonglow`.
#[test]
fn the_tests_keep_moonglow_s_cache_in_their_own_folder() {
    let dir = mg_module::build::cache_dir().expect("a cache folder");
    assert_eq!(dir, crate::own_cache::dir());
    assert!(dir.starts_with(mg_testkit::test_output()), "{}", dir.display());
}

/// A module folder whose project names an NWSync server, the game's
/// storage holding manifest `m1` (whose resources are `m1`'s), and the
/// cache in `dir`. The module's folder, the user folder and the cache.
pub(crate) fn nwsync_module(
    dir: &std::path::Path,
    m1: &[(ResKey, Vec<u8>)],
    in_game: usize,
) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    use mg_core::sha1::sha1;
    let user = user_folder(dir, &["hak"]);
    let entries: Vec<_> = m1.iter().map(|(k, d)| (*k, sha1(d), d.len() as u32)).collect();
    let manifest = mg_nwsync::manifest::write(&entries);
    mg_nwsync::fixtures::write_storage(
        &user.join("nwsync"),
        &[mg_nwsync::fixtures::Registered {
            sha1: sha1(&manifest),
            origin_url: NWSYNC_URL.into(),
            created_at: 1,
            last_used_at: 1,
            resources: entries.iter().map(|(k, s, _)| (*k, *s)).collect(),
            cached: Some(manifest.clone()),
        }],
        &[m1[..in_game].iter().map(|(_, d)| (sha1(d), d.clone())).collect()],
    );
    let folder = dir.join("module");
    Module::open(&sample_module(dir))
        .unwrap()
        .save_as(&ModuleLocation::Folder(folder.clone()))
        .unwrap();
    let project = format!("[nwsync]\nsource = \"{NWSYNC_URL}\"\n");
    std::fs::write(folder.join("moonglow.toml"), project).unwrap();
    std::fs::create_dir_all(folder.join(".moonglow")).unwrap();
    let cache = dir.join("cache");
    let own = format!("[nwsync]\ncache = '{}'\n", cache.display());
    std::fs::write(folder.join(".moonglow/user.toml"), own).unwrap();
    (folder, user, cache)
}

pub(crate) const NWSYNC_URL: &str = "https://nwsync.example.org";

/// A server of the test's: `latest` names `manifest`, served with
/// `data`; a data file's answer waits for `held` (the test lets it go).
pub(crate) fn held_server(
    manifest: Vec<u8>,
    data: Vec<Vec<u8>>,
    held: std::sync::mpsc::Receiver<()>,
) -> std::sync::Arc<dyn mg_nwsync::fetch::Fetch> {
    held_server_saying(manifest, data, held, std::sync::mpsc::channel().0)
}

/// `held_server`, which also says on `reached` when a download is held.
fn held_server_saying(
    manifest: Vec<u8>,
    data: Vec<Vec<u8>>,
    held: std::sync::mpsc::Receiver<()>,
    reached: std::sync::mpsc::Sender<()>,
) -> std::sync::Arc<dyn mg_nwsync::fetch::Fetch> {
    use mg_core::sha1::sha1;
    let reached = std::sync::Mutex::new(reached);
    let hex = mg_nwsync::sha1_hex(&sha1(&manifest));
    let held = std::sync::Mutex::new(held);
    mg_nwsync::fetch::from_fn(move |u: &str| {
        if u.ends_with("/latest") {
            return Ok(Some(hex.clone().into_bytes()));
        }
        if u.ends_with(&format!("manifests/{hex}")) {
            return Ok(Some(manifest.clone()));
        }
        let Some(d) = data.iter().find(|d| u.ends_with(&mg_nwsync::sha1_hex(&sha1(d)))) else {
            return Ok(None);
        };
        let _ = reached.lock().unwrap().send(());
        let _ = held.lock().unwrap().recv_timeout(std::time::Duration::from_secs(30));
        Ok(Some(mg_erf::compressedbuf::compress(d, *b"NSYC").unwrap()))
    })
}

/// Waits (a deadline that fails) until `done` says so, a frame at a time.
pub(crate) fn frames_until(
    h: &mut Harness<'_, Moonglow>,
    what: &str,
    done: impl Fn(&Harness<'_, Moonglow>) -> bool,
) {
    let started = std::time::Instant::now();
    while !done(h) {
        assert!(started.elapsed().as_secs() < 30, "never {what}");
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run_steps(2);
}

/// Opens Build › NWSync Content… and waits for its look.
pub(crate) fn nwsync_window(h: &mut Harness<'_, Moonglow>) {
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("NWSync Content…").click();
    h.run_steps(1);
    frames_until(h, "looked", |h| !h.state().nwsync_content.running());
}

/// The review of PR #53: the module's layers made again once the game
/// data is free (here a Save while a job holds it) put the NWSync layer
/// in again and nothing else; a Sync under way goes on, its window open,
/// and is done. (It was called off, the window closed, silently.)
#[test]
fn a_sync_goes_on_while_the_module_s_layers_are_made_again() {
    use mg_core::sha1::sha1;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-nwsync-layers-again");
    let here = b"2DA V2.0\n\n   Label\n0  here\n".to_vec();
    let away = b"2DA V2.0\n\n   Label\n0  downloaded\n".to_vec();
    let k_away = ResKey::parse("mg_away", ResType::TWODA).unwrap();
    let m1 = [(ResKey::parse("mg_here", ResType::TWODA).unwrap(), here), (k_away, away.clone())];
    let (folder, user, cache) = nwsync_module(&dir, &m1, 1);
    let entries: Vec<_> = m1.iter().map(|(k, d)| (*k, sha1(d), d.len() as u32)).collect();
    let manifest = mg_nwsync::manifest::write(&entries);
    let mut app = game_app(&root, Some(user));
    app.background_jobs = true;
    let (go, held) = std::sync::mpsc::channel::<()>();
    app.nwsync_content.fetch = Some(held_server(manifest, vec![away.clone()], held));
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    nwsync_window(&mut h);
    h.get_by_label("Sync").click();
    frames_until(&mut h, "syncing", |h| h.state().nwsync_content.syncing());

    // A job holds the game data; a Save meanwhile has the module's layers
    // made again once it is free.
    let (free, job) = std::sync::mpsc::channel::<()>();
    h.state_mut().start_job_for_tests("Held", move |_| {
        let _ = job.recv();
    });
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(2);
    assert!(h.state().game_changes_waiting(), "the layers wait for the game data");
    free.send(()).unwrap();
    frames_until(&mut h, "the layers made", |h| {
        !h.state().busy() && !h.state().game_changes_waiting()
    });
    let c = &h.state().nwsync_content;
    assert!(c.syncing(), "the Sync goes on");
    assert!(c.open, "its window open");
    assert!(c.mounted.as_ref().is_some_and(|m| m.layer.is_ok()), "the layer in again");

    go.send(()).unwrap();
    frames_until(&mut h, "synced", |h| h.state().nwsync_content.synced.is_some());
    frames_until(&mut h, "looked", |h| !h.state().nwsync_content.running());
    let c = &h.state().nwsync_content;
    assert_eq!(c.error, None);
    assert!(c.synced.as_deref().is_some_and(|l| l.starts_with("1 data file of 1 downloaded")));
    assert!(mg_nwsync::Cache::new(&cache).contains(&sha1(&away)));
    let game = h.state().game.as_ref().unwrap();
    assert_eq!(game.resman.get(&k_away).unwrap().into_owned(), away);
}

/// The review of PR #53: a Sync that brings a newer manifest while
/// something holds the game data has it put in once the data is free (the
/// log saying so meanwhile), where the game data kept the older manifest,
/// silently. The newer manifest's resource is then read.
#[test]
fn a_synced_manifest_waits_for_the_game_data_to_be_free() {
    use mg_core::sha1::sha1;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-nwsync-remount-held");
    let here = b"2DA V2.0\n\n   Label\n0  here\n".to_vec();
    let new = b"2DA V2.0\n\n   Label\n0  new\n".to_vec();
    let k_here = ResKey::parse("mg_here", ResType::TWODA).unwrap();
    let k_new = ResKey::parse("mg_new", ResType::TWODA).unwrap();
    let m1 = [(k_here, here.clone())];
    let (folder, user, _cache) = nwsync_module(&dir, &m1, 1);
    let m1_sha = sha1(&mg_nwsync::manifest::write(&[(k_here, sha1(&here), here.len() as u32)]));
    let m2 = mg_nwsync::manifest::write(&[
        (k_here, sha1(&here), here.len() as u32),
        (k_new, sha1(&new), new.len() as u32),
    ]);
    let mut app = game_app(&root, Some(user));
    app.background_jobs = true;
    let (go, held) = std::sync::mpsc::channel::<()>();
    app.nwsync_content.fetch = Some(held_server(m2.clone(), vec![new.clone()], held));
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let sha_in = |h: &Harness<'_, Moonglow>| {
        let m = h.state().nwsync_content.mounted.as_ref();
        m.and_then(|m| m.layer.as_ref().ok()).map(|l| l.sha1)
    };
    assert_eq!(sha_in(&h), Some(m1_sha));
    nwsync_window(&mut h);
    h.get_by_label("Sync").click();
    frames_until(&mut h, "syncing", |h| h.state().nwsync_content.syncing());

    // A job holds the game data as the Sync ends.
    let (free, job) = std::sync::mpsc::channel::<()>();
    h.state_mut().start_job_for_tests("Held", move |_| {
        let _ = job.recv();
    });
    go.send(()).unwrap();
    frames_until(&mut h, "synced", |h| h.state().nwsync_content.synced.is_some());
    assert!(h.state().game_changes_waiting(), "the new manifest waits for the game data");
    assert_eq!(sha_in(&h), Some(m1_sha), "not yet");
    let load_orders = h.state().load_orders();
    let said = h.state().log.entries.iter().any(|(_, m)| m.starts_with("The game data is still"));
    assert!(said, "the log says it waits");

    free.send(()).unwrap();
    frames_until(&mut h, "the layers made", |h| {
        !h.state().busy() && !h.state().game_changes_waiting()
    });
    frames_until(&mut h, "looked", |h| !h.state().nwsync_content.running());
    assert_eq!(sha_in(&h), Some(sha1(&m2)), "the newer manifest in the game data");
    assert!(h.state().load_orders() > load_orders, "the load order said to have changed");
    let game = h.state().game.as_ref().unwrap();
    assert_eq!(game.resman.get(&k_new).unwrap().into_owned(), new);
}

/// The review of PR #53: a Sync under way as its module closes is called
/// off and not waited for, but nothing else starts until its thread has
/// ended (the next module's window waits, then looks); what it made is
/// not the next module's and is thrown away.
#[test]
fn a_sync_left_by_a_module_closed_ends_before_another_starts() {
    use mg_core::sha1::sha1;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-nwsync-left");
    let here = b"2DA V2.0\n\n   Label\n0  here\n".to_vec();
    let away = b"2DA V2.0\n\n   Label\n0  downloaded\n".to_vec();
    let m1 = [
        (ResKey::parse("mg_here", ResType::TWODA).unwrap(), here),
        (ResKey::parse("mg_away", ResType::TWODA).unwrap(), away.clone()),
    ];
    let (folder, user, _cache) = nwsync_module(&dir, &m1, 1);
    let entries: Vec<_> = m1.iter().map(|(k, d)| (*k, sha1(d), d.len() as u32)).collect();
    let manifest = mg_nwsync::manifest::write(&entries);
    let mut app = game_app(&root, Some(user));
    app.background_jobs = true;
    let (go, held) = std::sync::mpsc::channel::<()>();
    let (reached, held_now) = std::sync::mpsc::channel::<()>();
    app.nwsync_content.fetch = Some(held_server_saying(manifest, vec![away], held, reached));
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    nwsync_window(&mut h);
    h.get_by_label("Sync").click();
    frames_until(&mut h, "syncing", |h| h.state().nwsync_content.syncing());
    // Closed while its download is held (closed sooner, the Sync sees its
    // cancel and ends before the module is open again).
    held_now.recv_timeout(std::time::Duration::from_secs(30)).expect("the download is held");

    h.state_mut().close();
    h.state_mut().open_module(&folder);
    h.run_steps(2);
    let c = &h.state().nwsync_content;
    assert!(!c.syncing() && c.running(), "the last module's Sync not yet ended");
    nwsync_window_opened(&mut h);
    assert!(h.state().nwsync_content.survey.is_none(), "no look while it runs");

    go.send(()).unwrap();
    frames_until(&mut h, "ended", |h| !h.state().nwsync_content.running());
    let c = &h.state().nwsync_content;
    assert_eq!(c.synced, None, "the last module's Sync thrown away");
    assert!(c.survey.is_some(), "the window looked once it ended");
}

/// How long the NWSync layer of a persistent world's manifest takes to be
/// put into the game data (`mount`, which a Sync's end and the module's
/// opening run on the window's thread): 220,000 resources, as the one
/// measured (218,936), read from Moonglow's cache, and from the game's
/// storage (the manifest registered as a player's game has it). Run by
/// hand, in release:
/// `cargo test -p mg-ui --release --test app -- --ignored nwsync_mount_is_timed --nocapture`.
#[test]
#[ignore]
fn nwsync_mount_is_timed() {
    use mg_core::sha1::sha1;
    let root = mg_testkit::corpus!();
    let types = [ResType::TWODA, ResType::MDL, ResType::TGA, ResType::DDS, ResType::NCS];
    let entries: Vec<_> = (0..220_000u32)
        .map(|i| {
            let k = ResKey::parse(&format!("pw_{i:07}"), types[i as usize % types.len()]).unwrap();
            (k, sha1(&i.to_le_bytes()), 1000 + i % 5000)
        })
        .collect();
    let manifest = mg_nwsync::manifest::write(&entries);
    for from_storage in [false, true] {
        let dir = mg_testkit::scratch_dir(&format!("ui-nwsync-mount-timed-{from_storage}"));
        let user = user_folder(&dir, &["hak"]);
        if from_storage {
            mg_nwsync::fixtures::write_storage(
                &user.join("nwsync"),
                &[mg_nwsync::fixtures::Registered {
                    sha1: sha1(&manifest),
                    origin_url: NWSYNC_URL.into(),
                    created_at: 1,
                    last_used_at: 1,
                    // (The manifest's own bytes are what is read; the
                    // fixture writes its resources' rows one at a time.)
                    resources: Vec::new(),
                    cached: Some(manifest.clone()),
                }],
                &[Vec::new()],
            );
        } else {
            let cache = mg_nwsync::Cache::new(dir.join("cache"));
            cache.put_manifest(&sha1(&manifest), "", &manifest).unwrap();
            cache.set_latest(NWSYNC_URL, &sha1(&manifest)).unwrap();
        }
        let settings = mg_nwsync::Settings {
            url: NWSYNC_URL.into(),
            manifest: mg_nwsync::Wanted::Latest,
            cache: Some(dir.join("cache")),
            auth: None,
        };
        let install = mg_resman::GameInstall::new(&root, Some(user.clone()), "en");
        let mut game = shared_game_data(&root, Some(user));
        let on_disk = mg_module::nwsync_content::OnDisk::default();
        let mut times = Vec::new();
        for _ in 0..5 {
            let started = std::time::Instant::now();
            let m = mg_module::nwsync_content::mount(
                &mut game.resman,
                &install,
                &settings,
                &on_disk,
                &mut Vec::new(),
            );
            times.push(started.elapsed());
            let l = m.layer.as_ref().unwrap();
            assert_eq!(l.resources, 220_000);
            let from = if from_storage {
                mg_nwsync::ManifestFrom::GameStorage
            } else {
                mg_nwsync::ManifestFrom::Cache
            };
            assert_eq!(l.from, from);
        }
        let what = if from_storage { "the game's storage" } else { "the cache" };
        println!("mount of 220,000 resources ({} bytes) from {what}: {times:.0?}", manifest.len());
    }
}

/// Opens Build › NWSync Content… without waiting for anything.
fn nwsync_window_opened(h: &mut Harness<'_, Moonglow>) {
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("NWSync Content…").click();
    h.run_steps(2);
}

/// A module whose hak and talk table come from NWSync, for Test Module:
/// they are written from the game's storage into Moonglow's cache, as
/// the server's origins file names them, and the game is given a user
/// directory of Moonglow's that is the player's but for its `hak` and
/// `tlk` folders, which hold them; nothing is written into the player's
/// folder; a second test writes nothing. Then Build › NWSync Content's
/// Clean Up Cache says what no kept manifest needs, and removes it, the
/// written hak kept.
#[test]
fn nwsync_haks_for_test_module_and_the_cache_cleaned_up() {
    use mg_core::sha1::sha1;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-nwsync-test-module");
    let user = user_folder(&dir, &["hak", "tlk", "localvault"]);
    let table = b"2DA V2.0\n\n   Label\n0  synced\n".to_vec();
    let mut tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
    tlk.entries.push(mg_tlk::TlkEntry::text("From NWSync"));
    let tlk = tlk.to_bytes().unwrap();
    let (k_table, k_tlk) = (
        ResKey::parse("mg_synced", ResType::TWODA).unwrap(),
        ResKey::parse("mytlk", ResType::TLK).unwrap(),
    );
    let entries =
        [(k_table, sha1(&table), table.len() as u32), (k_tlk, sha1(&tlk), tlk.len() as u32)];
    let manifest = mg_nwsync::manifest::write(&entries);
    let url = "https://nwsync.example.org";
    mg_nwsync::fixtures::write_storage(
        &user.join("nwsync"),
        &[mg_nwsync::fixtures::Registered {
            sha1: sha1(&manifest),
            origin_url: url.into(),
            created_at: 1,
            last_used_at: 1,
            resources: entries.iter().map(|(k, s, _)| (*k, *s)).collect(),
            cached: Some(manifest.clone()),
        }],
        &[vec![
            (sha1(&table), mg_erf::compressedbuf::compress(&table, *b"NSYC").unwrap()),
            (sha1(&tlk), tlk.clone()),
        ]],
    );
    let folder = dir.join("module");
    let mut m = Module::open(&sample_module(&dir)).unwrap();
    let mut info = m.info().unwrap();
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &["mg_sync".into()]));
    info.root.set("Mod_CustomTlk", mg_gff::Value::String(b"mytlk".to_vec()));
    m.set_info(&info).unwrap();
    m.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    std::fs::write(folder.join("moonglow.toml"), format!("[nwsync]\nsource = \"{url}\"\n"))
        .unwrap();
    std::fs::create_dir_all(folder.join(".moonglow")).unwrap();
    let cache_dir = dir.join("cache");
    let own = format!("[nwsync]\ncache = '{}'\n", cache_dir.display());
    std::fs::write(folder.join(".moonglow/user.toml"), own).unwrap();
    let cache = mg_nwsync::Cache::new(&cache_dir);
    let origins =
        "Erf:/srv/hak/mg_sync.hak\n\tmg_synced.2da\nResFile:/srv/tlk/mytlk.tlk\n\tmytlk.tlk\n";
    cache.put_manifest(&sha1(&manifest), "origin", origins.as_bytes()).unwrap();

    let module = Module::open(&folder).unwrap();
    let install = mg_resman::GameInstall::new(&root, Some(user.clone()), "en");
    let test_dir = dir.join("test-user");
    let o = mg_module::nwsync_content::WriteOptions::default();
    let said = mg_ui::test_module::with_content(&module, &install, &user, &test_dir, &o).unwrap();
    assert!(said.starts_with("1 hak from NWSync manifest"), "{said}");
    assert!(said.contains("the talk table mytlk.tlk") && said.contains("1 written now"), "{said}");
    let hak = std::fs::read(test_dir.join("hak/mg_sync.hak")).unwrap();
    let erf = mg_erf::Erf::read(&hak).unwrap();
    let got = erf.get(&k_table.resref, k_table.restype).unwrap().unwrap();
    assert_eq!(&*got, &table[..]);
    assert_eq!(std::fs::read(test_dir.join("tlk/mytlk.tlk")).unwrap(), tlk);
    assert!(test_dir.join("localvault").is_dir());
    assert_eq!(std::fs::read_dir(user.join("hak")).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(user.join("tlk")).unwrap().count(), 0);
    let said = mg_ui::test_module::with_content(&module, &install, &user, &test_dir, &o).unwrap();
    assert!(said.ends_with("all written before"), "{said}");

    // A data file no manifest needs, written two hours ago.
    let stale = sha1(b"stale");
    cache.put(&stale, b"stale").unwrap();
    let two_hours = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    std::fs::File::options()
        .write(true)
        .open(cache.data_path(&stale))
        .unwrap()
        .set_modified(two_hours)
        .unwrap();
    let mut app = game_app(&root, Some(user));
    app.background_jobs = true;
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let until_done = |h: &mut Harness<'_, Moonglow>| {
        let started = std::time::Instant::now();
        while h.state().nwsync_content.running() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed().as_secs() < 30, "it never ended");
        }
        h.run_steps(2);
    };
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("NWSync Content…").click();
    h.run_steps(1);
    until_done(&mut h);
    h.get_by_label("Clean Up Cache…").click();
    h.run_steps(1);
    until_done(&mut h);
    let p = h.state().nwsync_content.prune.clone().expect("a dry run");
    assert_eq!((p.data_files, p.haks, p.dry_run), (1, 0, true));
    assert!(cache.contains(&stale));
    h.get_by_label_contains("Clean up would remove");
    h.get_by_label("Remove").click();
    h.run_steps(1);
    until_done(&mut h);
    let c = &h.state().nwsync_content;
    assert!(c.prune.is_none() && c.pruned.as_deref().is_some_and(|l| l.starts_with("Removed")));
    assert!(!cache.contains(&stale));
    let index = cache.written(&sha1(&manifest));
    assert_eq!(index.haks.len(), 1);
    assert!(cache.hak_path(&index.haks[0].1).is_file());
}

#[test]
fn published_to_nwsync_from_the_build_menu() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-nwsync");
    let user = user_folder(&dir, &["hak"]);
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    let table = b"2DA V2.0\n\n   Label\n0  synced\n".to_vec();
    w.add(ResRef::from_str("mg_synced").unwrap(), ResType::TWODA, table.clone()).unwrap();
    std::fs::write(user.join("hak/mg_sync.hak"), w.to_bytes().unwrap()).unwrap();
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &["mg_sync".into()]));
    m.set_info(&info).unwrap();
    m.save().unwrap();
    let mut app = game_app(&root, Some(user));
    app.background_jobs = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("Publish to NWSync…").click();
    h.run();
    let repo = dir.join("repo");
    let _ = std::fs::remove_dir_all(&repo);
    h.state_mut().publish.as_mut().unwrap().folder = repo.display().to_string();
    h.run();
    // It runs as a job (its window, with Cancel), the window behind it
    // showing what it wrote.
    let until_done = |h: &mut Harness<'_, Moonglow>| {
        let started = std::time::Instant::now();
        while h.state().busy() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed().as_secs() < 30, "the job never ended");
        }
        h.run_steps(2);
    };
    // Uploaded after: a stand-in command that writes each part's name, in
    // turn (nothing goes anywhere but this folder).
    let order = dir.join("order.txt");
    let _ = std::fs::remove_file(&order);
    let log = mg_module::nwsync::shell_quoted(&order);
    h.state_mut().settings.nwsync_upload = Some(format!("echo {{part}}>> {log}"));
    h.state_mut().settings.nwsync_upload_after = true;
    let sent = || -> Vec<String> {
        let text = std::fs::read_to_string(&order).unwrap_or_default();
        text.lines().map(|l| l.trim().to_string()).collect()
    };
    // (A few frames first: the footer is at the window's foot, which the
    // window finds in the frames after it opens.)
    h.run_steps(4);
    h.get_by_label("Publish").click();
    h.run_steps(1);
    until_done(&mut h);
    until_done(&mut h);
    assert_eq!(sent(), ["data", "manifests", "latest"], "{:?}", h.state().log.entries);
    let p = h.state().publish.as_ref().unwrap();
    assert_eq!(p.error, None);
    let written = p.written.clone().expect("published");
    assert_eq!(written.files, 1);
    assert_eq!(std::fs::read_to_string(repo.join("latest")).unwrap(), written.sha1);
    let manifest = std::fs::read(repo.join("manifests").join(&written.sha1)).unwrap();
    let entries = mg_module::nwsync::read_manifest(&manifest).unwrap();
    assert_eq!(entries[0].0.to_string(), "mg_synced.2da");
    assert_eq!(entries[0].1, mg_core::sha1::sha1(&table));
    assert!(h.get_all_by_label_contains(&written.sha1).count() >= 1);
    assert_eq!(h.state().settings.nwsync_repository.as_deref(), Some(repo.as_path()));

    // Remove Unused Data: a data file no manifest names, older than two
    // weeks, goes; the manifest's own stays.
    let unused = repo.join("data/sha1/ab/cd").join("ab".repeat(20));
    std::fs::create_dir_all(unused.parent().unwrap()).unwrap();
    std::fs::write(&unused, b"left by a manifest taken away").unwrap();
    let month_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 86_400);
    let file = std::fs::File::options().write(true).open(&unused).unwrap();
    file.set_modified(month_ago).unwrap();
    drop(file);
    h.get_by_label("Remove Unused Data").click();
    h.run_steps(1);
    until_done(&mut h);
    until_done(&mut h);
    // And uploaded after: the manifests before the data (a command that
    // deletes takes a manifest away before its data); `latest` as it was.
    assert_eq!(sent(), ["data", "manifests", "latest", "manifests", "data"]);
    assert!(!unused.exists() && !repo.join("data/sha1/ab").exists());
    let h1 = mg_core::sha1::hex(&mg_core::sha1::sha1(&table));
    assert!(repo.join("data/sha1").join(&h1[..2]).join(&h1[2..4]).join(&h1).is_file());
    let pruned = h.state().publish.as_ref().unwrap().pruned.clone().expect("pruned");
    assert_eq!((pruned.manifests, pruned.removed.len()), (1, 1));
    h.get_by_label_contains("Removed 1 unused data file (");
}

#[test]
fn faction_editor_adds_and_removes_factions() {
    let dir = mg_testkit::scratch_dir("ui-factions");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = window_harness(app);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    h.run();
    let factions =
        |app: &Moonglow| mg_module::factions::Factions::of_module(&app.ws.as_ref().unwrap().module);
    assert_eq!(factions(h.state()).factions.len(), 5, "no repute.fac yet: the standard five");

    h.get_by_label("Add Faction…").click();
    h.run();
    {
        let add = h.state_mut().faction_view.adding.as_mut().unwrap();
        add.name = "Guards".into();
        add.parent = 4;
    }
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    let f = factions(h.state());
    assert_eq!(f.factions[5].name, "Guards");
    assert_eq!(f.factions[5].parent, Some(4));
    assert_eq!(f.reputation(5, 2), f.reputation(4, 2), "Guards regard Commoners as Defenders do");

    // Removing (Guards is selected after adding) is one undoable step.
    h.get_by_label("Remove Faction").click();
    h.run();
    assert_eq!(factions(h.state()).factions.len(), 5);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(factions(h.state()).factions.len(), 6);
}

/// The sample module with `fac` as its `repute.fac`, the Faction Editor
/// open.
fn faction_harness(name: &str, fac: Vec<u8>) -> Harness<'static, Moonglow> {
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    m.set(ResKey::parse("repute", ResType::FAC).unwrap(), fac);
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    // (Wide enough for the list's three buttons in a row.)
    let mut h = harness(app, 1400.0, 800.0);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    h.run();
    h
}

/// The standard factions' file with only its first `n` factions.
fn factions_cut_to(n: usize) -> Vec<u8> {
    let mut g = mg_module::factions::Factions::of_module(&Module::new()).to_gff();
    let Some(mg_gff::Value::List(list)) = g.root.get_mut("FactionList") else { panic!() };
    list.truncate(n);
    g.to_bytes().unwrap()
}

#[test]
fn a_factions_file_short_of_the_standard_five_or_unreadable_is_said_and_kept() {
    // (The review's B1: the editor indexed the standard five unchecked,
    // and showed a file it couldn't read as the standard five, which the
    // first change then wrote over it.)
    let key = ResKey::parse("repute", ResType::FAC).unwrap();
    let cases = [
        ("three", factions_cut_to(3), "repute.fac has 3 of the 5 standard factions"),
        ("none", factions_cut_to(0), "repute.fac has 0 of the 5 standard factions"),
        ("garbage", b"not a faction file at all".to_vec(), "repute.fac can't be read"),
    ];
    for (name, fac, said) in cases {
        let mut h = faction_harness(&format!("ui-factions-{name}"), fac.clone());
        h.get_by_label_contains(said);
        assert!(h.query_by_label("Add Faction…").is_none(), "{name}: no editor over it");
        h.run();
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.flush().unwrap();
        assert_eq!(ws.module.get(&key), Some(&fac[..]), "{name}: the file is as it was");
    }
}

#[test]
fn change_faction_name_closes_when_its_faction_is_removed_behind_it() {
    // (The review's B2: the window kept the faction's number, and its OK
    // indexed past the end, or renamed the faction that slid into it.)
    let mut f = mg_module::factions::Factions::of_module(&Module::new());
    f.add("Guards", true, 4);
    f.add("Thieves", true, 2);
    let mut h = faction_harness("ui-factions-rename", f.to_gff().to_bytes().unwrap());
    let names = |app: &Moonglow| -> Vec<String> {
        let f = mg_module::factions::Factions::of_module(&app.ws.as_ref().unwrap().module);
        f.factions.iter().map(|x| x.name.clone()).collect()
    };
    // Change Name… on Guards (5), and Guards removed behind the window:
    // Thieves slides into 5.
    h.state_mut().faction_view.selected = 5;
    h.run();
    h.get_by_label("Change Name…").click();
    h.run();
    assert_eq!(h.state().faction_view.renaming.as_ref().map(|r| r.0), Some(5));
    h.get_by_label("Remove Faction").click();
    h.run();
    h.run();
    assert_eq!(names(h.state())[5..], ["Thieves"]);
    assert!(h.state().faction_view.renaming.is_none(), "the window went with its faction");
    assert!(h.query_by_label("Change Faction Name").is_none());

    // On the last one, and that one removed: nothing to index.
    h.state_mut().faction_view.selected = 5;
    h.run();
    h.get_by_label("Change Name…").click();
    h.run();
    h.state_mut().faction_view.renaming.as_mut().unwrap().1 = "Rogues".into();
    h.get_by_label("Remove Faction").click();
    h.run();
    h.run();
    assert_eq!(names(h.state()).len(), 5);
    assert!(h.state().faction_view.renaming.is_none());

    // And an Undo of the removal doesn't bring the window back.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(names(h.state())[5..], ["Thieves"]);
    assert!(h.state().faction_view.renaming.is_none());
}

#[test]
fn journal_editor_builds_what_aurora_builds() {
    let dir = mg_testkit::scratch_dir("ui-journal");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = window_harness(app);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Journal));
    h.run();
    // As Aurora was driven: two categories, two entries in the first, one
    // in the second. (The tree's last rows are below its edge until
    // scrolled to.)
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        click_in_sight(h, label);
        h.run();
    };
    click(&mut h, "Add");
    click(&mut h, "Root");
    click(&mut h, "Add");
    click(&mut h, "Category000 [Category000]");
    click(&mut h, "Add");
    click(&mut h, "Category000 [Category000]");
    click(&mut h, "Add");
    click(&mut h, "Category001 [Category001]");
    click(&mut h, "Add");
    let key = ResKey::parse("module", ResType::JRL).unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    let ours = Gff::read(ws.module.get(&key).unwrap()).unwrap();
    let cats = ours.root.items(&mg_schema::jrl::CATEGORIES);
    assert_eq!(cats.len(), 2);
    assert_eq!(mg_module::journal::entries(&cats[0]).len(), 2);
    if let Some(capture) = mg_testkit::aurora_capture("journal/two-categories.jrl") {
        assert_eq!(ours, Gff::read(&std::fs::read(capture).unwrap()).unwrap());
    }
    // Deleting an entry is one undoable step.
    click(&mut h, "[0002] Entry002");
    click(&mut h, "Delete");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let doc = ws.doc(&key).unwrap();
    assert_eq!(
        mg_module::journal::entries(&doc.root.items(&mg_schema::jrl::CATEGORIES)[0]).len(),
        2
    );
    // String Edit of the second entry's text holds the entry by its place:
    // with the first deleted behind it, its OK set the text of whatever
    // stood there (the review's B11). It follows its entry, and closes
    // when the entry is deleted.
    use mg_ui::widgets::{FieldTarget, LocStringEdit};
    let entry = |e: usize| mg_edit::GffPath::root().item("Categories", 0).item("EntryList", e);
    let target = FieldTarget::new(key, entry(1), "Text");
    h.state_mut().loc_edit = Some(LocStringEdit::new(target, "Text", &LocString::default()));
    h.run();
    let held =
        |h: &Harness<'_, Moonglow>| h.state().loc_edit.as_ref().map(|w| w.target.path.clone());
    use mg_ui::journal_view::Node;
    h.state_mut().journal_view.selected = Some(Node::Entry(0, 0));
    h.run();
    click(&mut h, "Delete");
    assert_eq!(held(&h), Some(entry(0)));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(held(&h), Some(entry(1)), "back with the Undo");
    h.state_mut().journal_view.selected = Some(Node::Entry(0, 1));
    h.run();
    click(&mut h, "Delete");
    assert_eq!(held(&h), None, "its entry is gone");
}

/// A waypoint's editor in a module whose hak has (or, `table` off, has
/// not) an `encoding.2da` with the wiki's Turkish letters: byte 0xF0 is
/// "ğ", 0xFD "ı", 0xFE "ş". The waypoint's tag is `Da\xf0`.
fn turkish_harness(name: &str, table: bool) -> Option<(Harness<'static, Moonglow>, ResKey)> {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return None;
    };
    let dir = mg_testkit::scratch_dir(name);
    let user = user_folder(&dir, &["hak"]);
    let mut rows = String::from("2DA V2.0\n\n     Codepoint\n");
    let own = mg_core::Codepage::WINDOWS_1252.chars().unwrap();
    for (b, c) in own.iter().enumerate() {
        let c = match b {
            0xF0 => 'ğ',
            0xFD => 'ı',
            0xFE => 'ş',
            _ => *c,
        };
        rows.push_str(&format!("{b} 0x{:x}\n", c as u32));
    }
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    let key = ResKey::parse(if table { "encoding" } else { "mg_other" }, ResType::TWODA).unwrap();
    hak.add(key.resref, key.restype, rows.into_bytes()).unwrap();
    std::fs::write(user.join("hak/mg_turkish.hak"), hak.to_bytes().unwrap()).unwrap();

    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    let mut item = ifo::MOD_HAK_LIST.new_item();
    item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("mg_turkish"));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(item);
    m.set_info(&info).unwrap();
    m.save().unwrap();

    let mut app = game_app(&root, Some(user));
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    assert_eq!(game.codepage().is_table(), table);
    let data = game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap();
    let mut utw = Gff::read(&data).unwrap();
    utw.root.set("Tag", mg_gff::Value::String(b"Da\xf0".to_vec()));
    let key = ResKey::parse("mg_dag", ResType::UTW).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "copy",
        vec![mg_edit::Edit::SetResource { key, data: Some(utw.to_bytes().unwrap()) }],
    )));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    let h = harness(app, 1000.0, 800.0);
    Some((h, key))
}

/// A module whose hak has an `encoding.2da` (EE 1.87: the character each
/// byte of the game's text stands for) is read and written by it: the
/// bytes of the files are the game's, the letters on screen the table's.
#[test]
fn a_hak_s_encoding_table_reads_and_writes_the_module_s_text() {
    let Some((mut h, key)) = turkish_harness("ui-encoding-table", true) else { return };
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    // The tag's byte 0xF0 is the table's letter.
    h.get_all_by_value("Dağ").find(is_input).expect("the tag as the table reads it").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("Dağ").find(is_input).unwrap().type_text("Işık dağı é");
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    // Typed letters are the table's bytes; the rest are as ever.
    assert_eq!(field(&mut h, &key).string("Tag").unwrap(), b"I\xfe\xfdk da\xf0\xfd \xe9");
    // A name, too (a localized string), read back by the same table.
    let name = field(&mut h, &key).locstring("LocalizedName").unwrap().clone();
    let mut named = name;
    named.set(Language::ENGLISH, Gender::Male, b"Da\xf0 yolu".to_vec());
    let game = h.state().game.clone().unwrap();
    assert_eq!(game.locstring(&named).as_deref(), Some("Dağ yolu"));
    // A letter the table gave up ("ð", whose byte is "ğ" now) has none.
    assert!(game.codepage().encode("ð").is_none());
    drop(game);

    // The hak taken off the module while the tag is being typed in: the
    // field reads its bytes again by the game's own codepage, and left
    // untouched, the tag keeps its bytes.
    h.get_all_by_value("Işık dağı é").find(is_input).expect("the tag").click();
    h.run();
    let edit = mg_edit::Edit::SetField {
        key: ResKey::parse("module", ResType::IFO).unwrap(),
        path: mg_edit::GffPath::root(),
        label: ifo::MOD_HAK_LIST.label.to_string(),
        value: Some(mg_gff::Value::List(Vec::new())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Haks", vec![edit])));
    h.run();
    assert!(!h.state().game.as_deref().unwrap().codepage().is_table());
    assert!(h.query_all_by_value("Iþýk daðý é").any(|n| is_input(&n)));
    h.key_press(egui::Key::Tab);
    h.run();
    assert_eq!(field(&mut h, &key).string("Tag").unwrap(), b"I\xfe\xfdk da\xf0\xfd \xe9");
}

/// Without the table all is as it was: Windows-1252.
#[test]
fn text_without_an_encoding_table_is_windows_1252() {
    let Some((mut h, key)) = turkish_harness("ui-encoding-none", false) else { return };
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    h.get_all_by_value("Dað").find(is_input).expect("the tag in Windows-1252").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("Dað").find(is_input).unwrap().type_text("Épée ğ");
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    // (A letter Windows-1252 lacks is a "?", as before.)
    assert_eq!(field(&mut h, &key).string("Tag").unwrap(), b"\xc9p\xe9e ?");
}

#[test]
fn build_module_compiles_and_reports() {
    use mg_edit::{Command, Edit, GffPath};
    let Some((mut h, area)) = area_ui_harness("build") else { return };
    // A script that does not compile, an encounter blueprint whose creature
    // entry has a stale CR, and a waypoint naming a missing script.
    let mut ute = Gff::new(*b"UTE ");
    ute.root.set("TemplateResRef", mg_gff::Value::resref(ResRef::from_str("mg_enc").unwrap()));
    let mut entry = mg_gff::Struct::new(0);
    entry.set("ResRef", mg_gff::Value::resref(ResRef::from_str("nw_bandit001").unwrap()));
    entry.set("CR", mg_gff::Value::Float(99.0));
    entry.set("Appearance", mg_gff::Value::Int(0));
    ute.root.set("CreatureList", mg_gff::Value::List(vec![entry]));
    let git = ResKey::new(area, ResType::GIT);
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.apply(Command::new(
        "setup",
        vec![
            Edit::SetResource {
                key: ResKey::parse("mg_bad", ResType::NSS).unwrap(),
                data: Some(b"void main() { this is not nwscript }".to_vec()),
            },
            Edit::SetResource {
                key: ResKey::parse("mg_enc", ResType::UTE).unwrap(),
                data: Some(ute.to_bytes().unwrap()),
            },
            Edit::SetField {
                key: git,
                path: GffPath::root().item("WaypointList", 0),
                label: "OnUserDefined".into(),
                value: Some(mg_gff::Value::resref(ResRef::from_str("mg_nosuchscript").unwrap())),
            },
        ],
    ))
    .unwrap();
    h.get_by_label("Build").click();
    h.run_steps(2);
    h.get_by_label("Build Module…").click();
    h.run_steps(2);
    let w = h.state().build.clone().expect("the window is open");
    assert!(w.compile && w.missing && !w.unused, "Aurora's defaults");
    h.get_all_by_label("Build").last().unwrap().click();
    h.run_steps(3);
    // (Its results in Problems, M4's U28: brought to the front, open.)
    let results = build_results(&h);
    let has = |s: &str| results.iter().any(|r| r.contains(s));
    assert!(has("Error: mg_bad.nss"), "the bad script: {results:?}");
    assert!(has("mg_nosuchscript"), "{results:?}");
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::Problems));
    h.get_by_label_contains("Error: mg_bad.nss");
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(_, m)| m.contains("1 encounter creature entries")),
        "what the passes did is logged: {log:?}"
    );
    // The encounter's entry now has the bandit's CR.
    let ws = h.state_mut().ws.as_mut().unwrap();
    let enc = ws.doc(&ResKey::parse("mg_enc", ResType::UTE).unwrap()).unwrap();
    let cr = enc.root.list("CreatureList").unwrap()[0].float("CR").unwrap();
    assert!(cr < 99.0, "CR {cr}");
}

/// Build Module's Unused says a script once, with its files; Mark as Used
/// writes its name into the project file's `[used]`, which Counted as
/// Used lists and takes out again.
#[test]
fn build_module_marks_an_unused_script_as_used() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = project_folder("ui-build-used", &[("moonglow.toml", "# the team's\n")]);
    let mut app = game_app(&root, None);
    app.settings.no_last_area = true;
    app.open_module(&dir);
    let mut w = mg_ui::build_view::BuildWindow::default();
    w.unused = true;
    app.build = Some(w);
    let mut h = Harness::builder()
        .with_size([900.0, 900.0])
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(2);
    dock_high(&mut h, 360);
    h.get_all_by_label("Build").last().unwrap().click();
    h.run_steps(3);
    let results = build_results;
    // (In Problems, M4's U28: a warning, its place the script.)
    let line = "Warning: hello.nss, Unused (source and compiled)";
    assert!(results(&h).iter().any(|r| r == line), "{:?}", results(&h));
    assert!(!results(&h).iter().any(|r| r.contains("hello.ncs")), "once: {:?}", results(&h));
    // (Nothing chosen: the dialog's Mark as Used can't be.)
    assert!(
        h.get_by_label("Mark as Used").accesskit_node().is_disabled(),
        "no Unused result chosen"
    );
    h.get_by_label(line).click();
    h.run();
    h.get_by_label("Mark as Used").click();
    h.run_steps(2);
    let toml = std::fs::read_to_string(dir.join("moonglow.toml")).unwrap();
    assert!(toml.starts_with("# the team's\n"), "{toml}");
    assert!(toml.contains("[used]\nscripts = [\"hello\"]"), "{toml}");
    assert!(!results(&h).iter().any(|r| r == line), "no longer said: {:?}", results(&h));
    let used = &h.state().ws.as_ref().unwrap().module.project_file.used;
    assert_eq!(used.scripts.globs, ["hello"]);
    // Built again: still not said.
    h.get_all_by_label("Build").last().unwrap().click();
    h.run_steps(3);
    assert!(!results(&h).iter().any(|r| r.contains("hello")), "{:?}", results(&h));
    let log = &h.state().log.entries;
    let last = &log[log.len().saturating_sub(3)..];
    assert!(last.iter().any(|(_, m)| m == "No errors found"), "{log:?}");
    // Counted as Used (Build's heading's, in Problems) lists it, and takes
    // it out.
    h.get_by_label("Counted as Used").click();
    h.run();
    h.get_by_label("Script: hello");
    h.get_by_label("Remove").click();
    h.run_steps(2);
    let toml = std::fs::read_to_string(dir.join("moonglow.toml")).unwrap();
    assert!(!toml.contains("\"hello\""), "{toml}");
    assert!(h.state().ws.as_ref().unwrap().module.project_file.used.is_empty());
    // And one typed: a glob.
    type_into_hint(&mut h, "name or glob (ai_*)", "ai_*");
    h.get_by_label("Add").click();
    h.run_steps(2);
    let toml = std::fs::read_to_string(dir.join("moonglow.toml")).unwrap();
    assert!(toml.contains("scripts = [\"ai_*\"]"), "{toml}");
}

#[test]
fn saving_keeps_the_module_as_it_was_as_a_backup() {
    let dir = mg_testkit::scratch_dir("ui-backup");
    let path = sample_module(&dir);
    let before = std::fs::read(&path).unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let key = ResKey::parse("mg_new", ResType::NSS).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "add",
        vec![mg_edit::Edit::SetResource { key, data: Some(b"void main() {}".to_vec()) }],
    )));
    app.actions.push(mg_ui::Action::Save);
    let mut h = window_harness(app);
    h.run();
    // Aurora's name: <module>.BackupMod, the module before the save.
    let backup = path.with_extension("BackupMod");
    assert_eq!(std::fs::read(&backup).unwrap(), before);
    assert_ne!(std::fs::read(&path).unwrap(), before);
    // Off in Options › General: none.
    std::fs::remove_file(&backup).unwrap();
    h.state_mut().settings.no_backups = true;
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert!(!backup.exists());
}

/// However a resource arrives, it goes in through the same gate: an import
/// warns of what it shadows as an editor's change does (the first few, and
/// how many more).
#[test]
fn an_import_warns_of_what_it_shadows() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-import-warning");
    let path = sample_module(&dir);
    let erf = dir.join("scripts.erf");
    let mut app =
        game_app_with(&root, None, NoDialogs { open: vec![erf.clone()], ..Default::default() });
    app.open_module(&path);
    // Twelve scripts named as the game's own, and one of the module's.
    let mut names = app.game.as_deref().unwrap().resman.list(ResType::NSS);
    names.sort();
    names.truncate(12);
    let mut w = mg_erf::ErfWriter::new(*b"ERF ");
    for n in &names {
        w.add(*n, ResType::NSS, b"void main() {}".to_vec()).unwrap();
    }
    w.add(ResRef::from_str("mg_mine").unwrap(), ResType::NSS, b"void main() {}".to_vec()).unwrap();
    std::fs::write(&erf, w.to_bytes().unwrap()).unwrap();
    let mut h = window_harness(app);
    h.state_mut().actions.push(mg_ui::Action::ImportDialog);
    h.run();
    h.get_by_label("Import").click();
    h.run();
    let ws = h.state().ws.as_ref().unwrap();
    assert!(names.iter().all(|n| ws.module.contains(&ResKey::new(*n, ResType::NSS))));
    let warned: Vec<&String> = h
        .state()
        .log
        .entries
        .iter()
        .filter(|(l, _)| *l == mg_ui::Level::Warning)
        .map(|(_, m)| m)
        .collect();
    let shadows = warned.iter().filter(|m| m.contains("replaces the game's own")).count();
    assert_eq!(shadows, 8, "{warned:?}");
    assert!(warned.iter().any(|m| m.contains("and 4 more like these")), "{warned:?}");
    assert!(!warned.iter().any(|m| m.contains("mg_mine")), "{warned:?}");
}

#[test]
fn unsaved_work_survives_a_crash() {
    let dir = mg_testkit::scratch_dir("ui-recovery");
    let path = sample_module(&dir);
    let recovery = dir.join("recovery");
    let tag = |app: &mut Moonglow| -> Vec<u8> {
        let key = ResKey::parse("module", ResType::IFO).unwrap();
        app.ws.as_mut().unwrap().doc(&key).unwrap().root.string("Mod_Tag").unwrap().to_vec()
    };
    // A session edits the module, its copy is written, then it "crashes".
    {
        let mut app = app_with(Vec::new());
        app.recovery_dir = Some(recovery.clone());
        app.open_module(&path);
        let edit = mg_edit::Edit::SetField {
            key: ResKey::parse("module", ResType::IFO).unwrap(),
            path: mg_edit::GffPath::root(),
            label: "Mod_Tag".into(),
            value: Some(mg_gff::Value::String(b"RECOVERED".to_vec())),
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("tag", vec![edit])));
        let mut h = window_harness(app);
        h.run();
        let copy = h.state_mut().write_recovery().unwrap();
        assert!(copy.starts_with(&recovery) && copy.is_file());
    }
    // The next session offers it back; Recover opens it as the module.
    let mut app = app_with(Vec::new());
    app.recovery_dir = Some(recovery.clone());
    app.find_recoveries();
    assert_eq!(app.recoveries.len(), 1);
    assert_eq!(app.recoveries[0].note.module.as_deref(), Some(path.as_path()));
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("Recover Unsaved Work");
    h.get_by_label("Recover").click();
    h.run();
    assert_eq!(tag(h.state_mut()), b"RECOVERED");
    assert!(h.state().ws.as_ref().unwrap().is_modified(), "not saved yet");
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
    // Saving writes it to the module and removes the copy.
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    assert!(mg_ui::recovery::find(&recovery).is_empty());
    let saved = Module::open(&path).unwrap();
    let ifo = saved.gff(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap().unwrap();
    assert_eq!(ifo.root.string("Mod_Tag"), Some(&b"RECOVERED"[..]));
}

/// A frame that panics writes the recovery copy before the panic goes
/// on (Sacha's crash lost what was not saved): the work as it was then,
/// not as the copy made minutes before had it. Nothing unsaved, no copy.
#[test]
fn a_panic_keeps_the_unsaved_work() {
    let dir = mg_testkit::scratch_dir("ui-recovery-panic");
    let path = sample_module(&dir);
    let recovery = dir.join("recovery");
    let mut app = app_with(Vec::new());
    app.recovery_dir = Some(recovery.clone());
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    // (Its message is printed: the test's own.)
    let panics = |app: &mut Moonglow| {
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app.recovering(|_| panic!("a frame that fails, as the test means it to"));
        }));
        assert!(caught.is_err(), "the panic goes on");
    };
    panics(h.state_mut());
    assert!(mg_ui::recovery::find(&recovery).is_empty(), "nothing to keep");
    let key = ResKey::parse("module", ResType::IFO).unwrap();
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Mod_Tag".into(),
        value: Some(mg_gff::Value::String(b"KEPT".to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("tag", vec![edit])));
    h.run();
    panics(h.state_mut());
    let copies = mg_ui::recovery::find_all(&recovery);
    assert_eq!(copies.len(), 1);
    let kept = Module::open(&copies[0].archive).unwrap();
    let ifo = kept.gff(&key).unwrap().unwrap();
    assert_eq!(ifo.root.string("Mod_Tag"), Some(&b"KEPT"[..]));
    // A frame that does not panic is only the frame.
    h.state_mut().recovering(|app| app.log.info("drawn"));
}

/// Build Module without the game's data says that it is the game's data
/// that is missing (there is a module).
#[test]
fn a_build_without_game_data_says_so() {
    let dir = mg_testkit::scratch_dir("ui-build-no-game");
    let mut app = app_with(Vec::new());
    app.open_module(&sample_module(&dir));
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.get_by_label("Build").click();
    h.run_steps(2);
    h.get_by_label("Build Module…").click();
    h.run_steps(2);
    h.get_all_by_label("Build").last().unwrap().click();
    h.run_steps(3);
    let results = build_results(&h);
    assert_eq!(results.len(), 1, "{results:?}");
    assert!(results[0].starts_with("Error: No game data"), "{results:?}");
}

/// Verify's report: errors first; objects placed from a blueprint that is
/// gone (common, and harmless as the module plays) one line a blueprint,
/// last, not one an object among the errors (a builder's report: some 200
/// lines read as errors).
#[test]
fn verify_says_errors_first_and_gone_blueprints_once_each() {
    use mg_module::refs::{RefKind, Reference};
    use mg_module::verify::{Category, Missing};
    use mg_ui::LogLevel;
    let missing = |from: &str, path: &str, kind: RefKind, target: &str| Missing {
        reference: Reference {
            from: ResKey::from_filename(from).unwrap(),
            path: mg_module::refs::Location::Gff(path.parse().unwrap()),
            kind,
            target: ResRef::from_str(target).unwrap(),
        },
        category: Category::Placeables,
        uncompiled: false,
        only_local: None,
        found_as: None,
    };
    let utp = RefKind::Blueprint(ResType::UTP);
    let list = [
        missing("forest.git", "/Placeable List[3]/TemplateResRef", utp, "ub_seta004"),
        missing("forest.git", "/Placeable List[9]/TemplateResRef", utp, "ub_seta004"),
        missing("cave.git", "/Placeable List[0]/TemplateResRef", utp, "ub_seta004"),
        missing("cave.git", "/Placeable List[1]/TemplateResRef", utp, "ub_roca"),
        missing("cave.git", "/Placeable List[1]/OnUsed", RefKind::Script, "no_script"),
    ];
    let report = mg_ui::verify_report(&list, &[]);
    assert_eq!(report[0].0, LogLevel::Error);
    assert!(report[0].1.contains("no_script"), "{report:#?}");
    assert!(report.iter().all(|(l, _)| *l != LogLevel::Warn), "no warning an object");
    let lines: Vec<&str> = report[1..].iter().map(|(_, t)| t.as_str()).collect();
    assert!(lines[0].starts_with("4 object(s) are placed from 2 blueprint(s)"), "{lines:#?}");
    assert_eq!(
        lines[1..],
        ["  ub_roca.utp: 1 placed, in cave", "  ub_seta004.utp: 3 placed, in forest, cave"]
    );
}

/// The script editor's To Scratch: the script saved and compiled, then it
/// and its compiled script copied into the scratch folder. One that
/// doesn't compile (an include file, one with an error) goes there too,
/// without a compiled script: not the one the module has from before (El
/// Grillo's request).
#[test]
fn a_script_goes_to_the_scratch_folder_compiled() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-script-scratch");
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let open = |module: &std::path::Path, scratch: &std::path::Path| {
        let mut app = game_app(&root, None);
        // (The module opens on its Properties, not on an area.)
        app.settings.no_last_area = true;
        app.settings.scratch_dir = Some(scratch.into());
        app.open_module(module);
        app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
        let mut h = window_harness(app);
        h.run();
        h
    };
    let scratch = dir.join("scratch");
    let mut h = open(&path, &scratch);
    script_click(&mut h, "To Scratch");
    h.run_steps(3);
    assert_eq!(std::fs::read(scratch.join("hello.nss")).unwrap(), b"void main() { }\n");
    let ncs = std::fs::read(scratch.join("hello.ncs")).unwrap();
    assert!(ncs.starts_with(b"NCS V1.0"), "a compiled script");
    let texts = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let m = &h.state().script_tools.messages;
        m.iter().filter(|m| m.script == key).map(|m| m.text.clone()).collect()
    };
    let said = texts(&h);
    assert!(said.iter().any(|t| t.contains("copied hello.nss, hello.ncs to")), "{said:?}");
    // Compiled without debug information: the debug file of an older
    // compile is removed, and another program's spelling of the compiled
    // script too (where the file system tells cases apart, a file of its
    // own the game could read in its place).
    std::fs::write(scratch.join("hello.ndb"), b"NDB older").unwrap();
    let other_spelling = scratch.join("HELLO.NCS");
    let apart = !other_spelling.exists();
    if apart {
        std::fs::write(&other_spelling, b"NCS V1.0 older").unwrap();
    }
    script_click(&mut h, "To Scratch");
    h.run_steps(3);
    assert!(std::fs::read(scratch.join("hello.ncs")).unwrap().starts_with(b"NCS V1.0"));
    assert!(!scratch.join("hello.ndb").exists(), "no debug file of an older compile");
    let said = texts(&h);
    let removed = match apart {
        true => "removed HELLO.NCS, hello.ndb, left by an earlier copy (the game would still run",
        false => "removed hello.ndb, left by an earlier copy (made by an older compile)",
    };
    assert!(said.iter().any(|t| t.contains(removed)), "{said:?}");
    if apart {
        assert!(!other_spelling.exists());
    }
    // With debug information: the debug file made goes with it.
    h.state_mut().settings.debug_info = true;
    script_click(&mut h, "To Scratch");
    h.run_steps(3);
    assert!(scratch.join("hello.ndb").exists(), "{:?}", texts(&h));
    h.state_mut().settings.debug_info = false;
    // A script with an error: its source copied, and the compiler's error
    // said; the compiled script the module has from before is not.
    let broken_path = sample_module(&dir.join("broken"));
    let mut m = Module::open(&broken_path).unwrap();
    m.set(key, b"void main() { x = 1; }\n".to_vec());
    m.set(ResKey::parse("hello", ResType::NCS).unwrap(), b"NCS V1.0 old".to_vec());
    m.save().unwrap();
    let scratch = dir.join("scratch2");
    let mut h = open(&broken_path, &scratch);
    script_click(&mut h, "To Scratch");
    h.run_steps(3);
    assert_eq!(std::fs::read(scratch.join("hello.nss")).unwrap(), b"void main() { x = 1; }\n");
    assert!(!scratch.join("hello.ncs").exists(), "no compiled script");
    let messages = &h.state().script_tools.messages;
    assert!(messages.iter().any(|m| m.error && m.location.is_some()), "the error: {messages:?}");
    let said = texts(&h);
    let copied = said.iter().find(|t| t.contains("copied hello.nss to")).expect("{said:?}");
    assert!(copied.contains("not compiled"), "{copied}");
    // A compiled script left in the folder by an earlier copy, and its
    // debug file, are removed (the game would run it), and that is said.
    std::fs::write(scratch.join("hello.ncs"), b"NCS V1.0 older").unwrap();
    std::fs::write(scratch.join("hello.ndb"), b"NDB older").unwrap();
    std::fs::write(scratch.join("other.ncs"), b"NCS V1.0 other").unwrap();
    script_click(&mut h, "To Scratch");
    h.run_steps(3);
    assert!(!scratch.join("hello.ncs").exists() && !scratch.join("hello.ndb").exists());
    assert!(scratch.join("other.ncs").exists(), "another script's is left");
    let said = texts(&h);
    let removed = "removed hello.ncs, hello.ndb, left by an earlier copy";
    assert!(said.iter().any(|t| t.contains(removed)), "{said:?}");
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.contains(removed)), "{log:?}");
    // An include file (no main): copied, not compiled.
    let include_path = sample_module(&dir.join("include"));
    let mut m = Module::open(&include_path).unwrap();
    m.set(key, b"int Twice(int n) { return 2 * n; }\n".to_vec());
    m.save().unwrap();
    let scratch = dir.join("scratch3");
    let mut h = open(&include_path, &scratch);
    script_click(&mut h, "To Scratch");
    h.run_steps(3);
    let source = std::fs::read(scratch.join("hello.nss")).unwrap();
    assert_eq!(source, b"int Twice(int n) { return 2 * n; }\n");
    assert!(!scratch.join("hello.ncs").exists());
    let said = texts(&h);
    assert!(said.iter().any(|t| t.contains("an include file")), "{said:?}");
    assert!(said.iter().any(|t| t.contains("copied hello.nss to")), "{said:?}");
}

/// A script changed since it was compiled goes out, from the module tree,
/// with what it compiles to now, not with the older compiled script.
#[test]
fn a_stale_compiled_script_is_compiled_before_it_goes_out() {
    let Some((mut h, _)) = area_ui_harness("stale-ncs") else { return };
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let ncs = ResKey::parse("hello", ResType::NCS).unwrap();
    let scratch = mg_testkit::scratch_dir("ui-stale-ncs").join("scratch");
    h.state_mut().settings.scratch_dir = Some(scratch.clone());
    let set = |h: &mut Harness<'_, Moonglow>, k: ResKey, data: &[u8]| {
        let edit = mg_edit::Edit::SetResource { key: k, data: Some(data.to_vec()) };
        let command = mg_edit::Command::new("Setup", vec![edit]);
        h.state_mut().actions.push(mg_ui::Action::Apply(command));
        h.run_steps(2);
    };
    // The script, and a compiled script that isn't its own.
    set(&mut h, key, b"void main() { SpeakString(\"new\"); }\n");
    set(&mut h, ncs, b"NCS V1.0 old");
    let out = |h: &mut Harness<'_, Moonglow>| {
        let export =
            mg_ui::Action::ExportFiles { keys: vec![key], dependencies: false, scratch: true };
        h.state_mut().actions.push(export);
        h.run_steps(3);
        std::fs::read(scratch.join("hello.ncs")).unwrap()
    };
    let written = out(&mut h);
    assert_ne!(written, b"NCS V1.0 old", "compiled first");
    assert!(written.starts_with(b"NCS V1.0"));
    let said = |h: &Harness<'_, Moonglow>, text: &str| {
        h.state().log.entries.iter().any(|e| e.1.contains(text))
    };
    assert!(said(&h, "Compiled first (changed since last compiled): hello"));
    let module = h.state().ws.as_ref().unwrap().module.get(&ncs).map(<[u8]>::to_vec);
    assert_eq!(module, Some(written.clone()), "and kept in the module");
    // Again: it is current, and nothing is compiled.
    let entries = h.state().log.entries.len();
    assert_eq!(out(&mut h), written);
    let later = &h.state().log.entries[entries..];
    assert!(!later.iter().any(|e| e.1.contains("Compiled first")), "{later:?}");
    // One that no longer compiles goes out as its source alone, as the
    // script editor's To Scratch sends it, and the compiled script the
    // last copy left is taken out of the folder (the game would run it).
    set(&mut h, key, b"void main() { x = 1; }\n");
    let export = mg_ui::Action::ExportFiles { keys: vec![key], dependencies: false, scratch: true };
    h.state_mut().actions.push(export);
    h.run_steps(3);
    assert_eq!(std::fs::read(scratch.join("hello.nss")).unwrap(), b"void main() { x = 1; }\n");
    assert!(!scratch.join("hello.ncs").exists(), "no compiled script, old or new");
    assert!(said(&h, "No longer compiles (its source copied alone"), "{:?}", h.state().log.entries);
    assert!(said(&h, "Scratch folder: removed hello.ncs, left by an earlier copy"));
    // Export as Files to a folder chosen sends it as before, with the
    // module's compiled script, and says it is older.
    let chosen = scratch.with_file_name("chosen");
    h.state_mut().dialogs =
        Box::new(NoDialogs { folders: vec![chosen.clone()], ..Default::default() });
    let export =
        mg_ui::Action::ExportFiles { keys: vec![key], dependencies: false, scratch: false };
    h.state_mut().actions.push(export);
    h.run_steps(3);
    assert_eq!(std::fs::read(chosen.join("hello.ncs")).unwrap(), written);
    assert!(said(&h, "No longer compiles (the .ncs written is older than the script): hello"));
}

/// Without the game's data nothing can be compiled: a script goes out
/// with the compiled script the module has, and the log says it may be
/// older than its source.
#[test]
fn without_game_data_a_script_goes_out_with_the_module_s_compiled_script() {
    let dir = mg_testkit::scratch_dir("ui-no-game-export");
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(ResKey::new(key.resref, ResType::NCS), b"NCS V1.0 old".to_vec());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let scratch = dir.join("scratch");
    app.settings.scratch_dir = Some(scratch.clone());
    app.actions.push(mg_ui::Action::ExportFiles {
        keys: vec![key],
        dependencies: false,
        scratch: true,
    });
    let mut h = window_harness(app);
    h.run_steps(3);
    assert_eq!(std::fs::read(scratch.join("hello.ncs")).unwrap(), b"NCS V1.0 old");
    let log = &h.state().log.entries;
    let warned = "No game data to compile with: the scripts go out with the compiled scripts";
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Warning && m.starts_with(warned)),
        "{log:?}"
    );
}

/// The area view's To Scratch: the area as it is now (its .are, .git and
/// .gic) copied into the scratch folder, with what of the module's it
/// uses (its OnEnter script, compiled), not only the area.
#[test]
fn an_area_goes_to_the_scratch_folder() {
    let enter = |m: &mut Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = Gff::read(m.get(&key).unwrap()).unwrap();
        are.root.set("OnEnter", mg_gff::Value::ResRef(b"mg_enter".to_vec()));
        m.set(key, are.to_bytes().unwrap());
        m.set(ResKey::parse("mg_enter", ResType::NSS).unwrap(), b"void main() {}\n".to_vec());
        // (One the area doesn't use stays behind.)
        m.set(ResKey::parse("mg_other", ResType::NSS).unwrap(), b"void main() {}\n".to_vec());
    };
    let Some((mut h, area)) = area_ui_harness_with("area-scratch", "ttr01", None, 4, None, &enter)
    else {
        return;
    };
    // No scratch folder yet, and none chosen when asked: nothing is copied.
    area_click(&mut h, "To Scratch");
    h.run_steps(2);
    assert_eq!(h.state().settings.scratch_dir, None);
    let scratch = mg_testkit::scratch_dir("ui-area-scratch").join("scratch");
    h.state_mut().settings.scratch_dir = Some(scratch.clone());
    h.run_steps(2);
    area_click(&mut h, "To Scratch");
    h.run_steps(3);
    let mut names: Vec<String> = std::fs::read_dir(&scratch)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut wanted: Vec<String> = ["are", "gic", "git"].map(|e| format!("{area}.{e}")).into();
    wanted.extend(["mg_enter.ncs".to_string(), "mg_enter.nss".to_string()]);
    wanted.sort();
    assert_eq!(names, wanted);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let are = ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().to_bytes().unwrap();
    assert_eq!(std::fs::read(scratch.join(format!("{area}.are"))).unwrap(), are);
}

/// A module folder's files changed by another program (a builder keeps
/// the scripts open in an editor of their own, as with Aurora) are read
/// again while the module is open, and a save never writes over them:
/// what Moonglow did not change itself stays the other program's.
#[test]
fn a_module_folder_s_files_changed_outside_are_read_again() {
    use mg_module::ModuleLocation;
    let dir = mg_testkit::scratch_dir("ui-folder-outside");
    let folder = dir.join("module");
    let mut m = Module::open(&sample_module(&dir)).unwrap();
    m.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.settings.no_mod_beside_folder = true;
    app.open_module(&folder);
    let mut h = harness(app, 1100.0, 800.0);
    h.run_steps(3);
    let script = |h: &Harness<'_, Moonglow>, name: &str| {
        let ws = h.state().ws.as_ref().unwrap();
        ws.module.get(&ResKey::parse(name, ResType::NSS).unwrap()).map(<[u8]>::to_vec)
    };
    let said = |h: &Harness<'_, Moonglow>, what: &str| {
        h.state().log.entries.iter().any(|(_, m)| m.contains(what))
    };
    let file = |name: &str| std::fs::read(folder.join(name)).ok();
    h.state_mut().reload_project_files();
    assert!(!said(&h, "Read again"));

    // Another editor saves a script and makes a new one. A save in
    // Moonglow before it has looked leaves both as they are.
    std::fs::write(folder.join("hello.nss"), "void main() { int outside; }\n").unwrap();
    std::fs::write(folder.join("fresh.nss"), "void main() {}\n").unwrap();
    h.state_mut().ws.as_mut().unwrap().mark_modified();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    assert_eq!(file("hello.nss").unwrap(), b"void main() { int outside; }\n");
    assert!(file("fresh.nss").is_some(), "a file new to the folder is not removed");
    // Looked at: both are the module's now.
    h.state_mut().reload_project_files();
    h.run_steps(2);
    assert_eq!(script(&h, "hello").unwrap(), b"void main() { int outside; }\n");
    assert!(script(&h, "fresh").is_some());
    assert!(said(&h, "Read again from the module's files"));
    assert!(h.state().outside_conflicts().is_empty());

    // Changed in Moonglow and outside both: Moonglow's is kept, the save
    // refuses to write over the file, and the window asks.
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "edit",
        vec![mg_edit::Edit::SetResource {
            key,
            data: Some(b"void main() { int ours; }\n".to_vec()),
        }],
    )));
    h.run_steps(2);
    std::fs::write(folder.join("hello.nss"), "void main() { int theirs; }\n").unwrap();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    assert_eq!(file("hello.nss").unwrap(), b"void main() { int theirs; }\n", "not written over");
    assert!(said(&h, "changed on disk"));
    h.state_mut().reload_project_files();
    h.run_steps(2);
    assert_eq!(h.state().outside_conflicts(), [folder.join("hello.nss")]);
    assert_eq!(script(&h, "hello").unwrap(), b"void main() { int ours; }\n");

    // A file deleted outside leaves the module.
    std::fs::remove_file(folder.join("fresh.nss")).unwrap();
    h.state_mut().reload_project_files();
    h.run_steps(2);
    assert!(script(&h, "fresh").is_none());
}

/// A field typed in and not left (Module Properties' description) when
/// the module's files are read again, changed outside: it sets what was
/// typed first, which makes the file one changed here and outside both,
/// asked about, with what was typed kept. (Read again under it, the field
/// showed the file's text and what was typed went: a builder's report,
/// October 2026.)
#[test]
fn a_field_typed_in_sets_its_text_before_files_changed_outside_are_read() {
    use mg_module::ModuleLocation;
    let dir = mg_testkit::scratch_dir("ui-folder-outside-typed");
    let folder = dir.join("module");
    let mut m = Module::open(&sample_module(&dir)).unwrap();
    m.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.settings.no_mod_beside_folder = true;
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run_steps(3);
    page(&mut h, "Description");
    h.run_steps(3);
    let memo = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
    let at = h.get(memo).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.event(egui::Event::Text("Typed here. ".into()));
    h.run_steps(2);
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let has = |h: &mut Harness<'_, Moonglow>, text: &str| {
        let root = h.state_mut().ws.as_mut().unwrap().doc(&ifo).unwrap().root.clone();
        let d = root.locstring("Mod_Description").cloned().unwrap_or_default();
        d.strings.iter().any(|(_, t)| String::from_utf8_lossy(t).contains(text))
    };
    assert!(!has(&mut h, "Typed here. "), "not set while it is typed");
    assert!(h.ctx.egui_wants_keyboard_input());
    // Another program changes the module's IFO (its tag), and the look
    // at the files is taken as the window's frames go on.
    let path = folder.join("module.ifo");
    let mut outside = mg_gff::Gff::read(&std::fs::read(&path).unwrap()).unwrap();
    outside.root.set("Mod_Tag", mg_gff::Value::String(b"CHANGED_OUTSIDE".to_vec()));
    std::fs::write(&path, outside.to_bytes().unwrap()).unwrap();
    h.state_mut().look_outside();
    let started = std::time::Instant::now();
    while h.state().looking_outside() {
        assert!(started.elapsed().as_secs() < 30, "the look ends");
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.run_steps(2);
    assert!(has(&mut h, "Typed here. "), "what was typed is set and kept");
    assert_eq!(h.state().outside_conflicts(), [path], "and the file changed outside asked about");
    assert!(!h.ctx.egui_wants_keyboard_input(), "the keyboard left the field");
}

/// The window's own close button asks before Moonglow closes where there
/// is nothing unsaved to ask about; with the option off it closes, and
/// with unsaved work (a table's here) the question is about that: the
/// table's own, by its name, not the module's ("the new module", with
/// none open).
#[test]
fn closing_the_window_asks_first() {
    let dir = mg_testkit::scratch_dir("ui-close-asks");
    let file = dir.join("loose.2da");
    std::fs::write(&file, SMALL_TABLE).unwrap();
    let mut h = harness(app_with(Vec::new()), 1000.0, 700.0);
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::CloseWindow);
    h.run_steps(3);
    assert!(h.state().closing && !h.state().quit_requested);
    h.get_by_label("Cancel").click();
    h.run_steps(2);
    assert!(!h.state().closing && !h.state().quit_requested);
    // An unsaved table: asked about that instead.
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    h.run_steps(2);
    h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().edit.add_rows(1);
    h.state_mut().actions.push(mg_ui::Action::CloseWindow);
    h.run_steps(3);
    assert!(!h.state().closing && h.state().confirm_discard.is_none());
    assert!(h.query_by_label("Save changes to loose.2da?").is_some(), "the table's question");
    assert!(h.state().side_then.is_some(), "closing waits for the answer");
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run_steps(3);
    assert!(h.state().side_then.is_none() && !h.state().quit_requested, "Cancel: nothing");
    assert!(mg_ui::table_view::save(h.state_mut(), id));
    // Nothing unsaved again: asked, and closed on the answer; Don't ask
    // again switches the question off (Options › General › Questions).
    h.state_mut().actions.push(mg_ui::Action::CloseWindow);
    h.run_steps(3);
    h.get_by_label("Don't ask again").click();
    h.run_steps(2);
    h.get_by_label("Close Moonglow").click();
    h.run_steps(3);
    assert!(h.state().quit_requested);
    assert!(h.state().settings.close_without_asking, "not asked again");
    // With the option off, the button closes.
    h.state_mut().quit_requested = false;
    h.state_mut().settings.close_without_asking = true;
    h.state_mut().actions.push(mg_ui::Action::CloseWindow);
    h.run_steps(3);
    assert!(h.state().quit_requested && !h.state().closing);
    // File › Exit never asks this.
    h.state_mut().quit_requested = false;
    h.state_mut().settings.close_without_asking = false;
    h.state_mut().actions.push(mg_ui::Action::Quit);
    h.run_steps(3);
    assert!(h.state().quit_requested);
    // Nor does its key, Alt+X, Aurora's.
    h.state_mut().quit_requested = false;
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::X);
    h.run_steps(3);
    assert!(h.state().quit_requested, "Alt+X exits");
}

/// Test Module and a game running that Moonglow did not start (GitHub
/// issue 6): one started on the module stops the test (the module would be
/// written under it), as one Moonglow started does; another is warned of
/// and the test goes on. Never stopped. (Stand-ins named as the client: a
/// shell for the game running, `true` for the client the test starts.)
#[cfg(target_os = "linux")]
#[test]
fn a_game_moonglow_did_not_start_is_known_before_a_test() {
    let _games = TEST_GAMES.lock().unwrap_or_else(|e| e.into_inner());
    let dir = mg_testkit::scratch_dir("ui-other-game");
    let (root, user, elsewhere) = (dir.join("root"), dir.join("user"), dir.join("elsewhere"));
    let client = root.join("bin/linux-x86/nwmain-linux");
    for d in [client.parent().unwrap(), &user.join("modules"), &elsewhere] {
        std::fs::create_dir_all(d).unwrap();
    }
    let (Some(sh), Some(truth)) = (which("sh"), true_program()) else { return };
    std::fs::copy(&truth, &client).unwrap();
    let running = elsewhere.join("nwmain-linux");
    std::fs::copy(&sh, &running).unwrap();
    let path = sample_module(&dir);
    // (Named for this process: a run of these tests beside it has its own
    // stand-in game running on its own module, which this one would find.)
    let name = format!("mgtest{}", std::process::id());
    let file = user.join(format!("modules/{name}.mod"));
    std::fs::copy(&path, &file).unwrap();
    // (Waited for until its command line is the game's: spawned, it is this
    // process's copy until it execs, which a busy machine can be slow to.)
    let game = |module: &str| {
        let child = std::process::Command::new(&running)
            .args(["-c", "sleep 30; true", "nwmain-linux", "+TestNewModule", module])
            .spawn()
            .unwrap();
        let cmdline = format!("/proc/{}/cmdline", child.id());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !std::fs::read(&cmdline).is_ok_and(|c| c.windows(14).any(|w| w == b"+TestNewModule"))
        {
            assert!(std::time::Instant::now() < deadline, "the stand-in game never started");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        child
    };
    let mut app = game_app_with(&root, Some(user.clone()), NoDialogs::default());
    app.settings.no_last_area = true;
    app.open_module(&file);
    let mut h = window_harness(app);
    h.run_steps(2);
    let test = |h: &mut Harness<'_, Moonglow>| {
        let from = h.state().log.entries.len();
        h.state_mut().actions.push(mg_ui::Action::TestModule);
        h.run_steps(3);
        h.state().log.entries[from..].iter().map(|(_, m)| m.clone()).collect::<Vec<_>>()
    };
    // On the module: no test.
    let mut on_it = game(&name);
    let said = test(&mut h);
    on_it.kill().unwrap();
    on_it.wait().unwrap();
    let refused =
        format!("A game is running on {name} (process {}), not started by Moonglow", on_it.id());
    assert!(said.iter().any(|m| m.starts_with(&refused)), "{said:?}");
    assert!(!said.iter().any(|m| *m == format!("Testing {name}")), "{said:?}");
    // F9 looks before Test Module's save: the module's file is not
    // written under that game.
    let before = std::fs::read(&file).unwrap();
    let edit = mg_edit::Edit::SetResource {
        key: ResKey::parse("added", ResType::NSS).unwrap(),
        data: Some(b"void main() { }\n".to_vec()),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Add", vec![edit])));
    h.run_steps(2);
    let mut on_it = game(&name);
    h.key_press(egui::Key::F9);
    h.run_steps(3);
    on_it.kill().unwrap();
    on_it.wait().unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before, "not saved under the game");
    assert!(h.state().has_unsaved_work());
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.contains(&format!("(process {})", on_it.id()))), "{log:?}");
    // On another: warned of, and the test goes on.
    let mut other = game("elsewhere");
    let said = test(&mut h);
    other.kill().unwrap();
    other.wait().unwrap();
    let warned = "A game is running that Moonglow did not start (process ";
    assert!(
        said.iter().any(|m| m.starts_with(warned) && m.contains(&other.id().to_string())),
        "{said:?}"
    );
    assert!(said.iter().any(|m| *m == format!("Testing {name}")), "{said:?}");
}

/// Options › Test Module's command (GitHub issue 52): Test Module runs it
/// in place of the game, the module filled in, its output in the log as
/// it comes and how it ended said; with Then start the game, the game
/// joins the server once one answers at the address (a stand-in answering
/// the game's query; `true` as the client), and the next test stops the
/// command still running first: a test of the command's own, or the
/// game's.
#[cfg(target_os = "linux")]
#[test]
fn test_module_runs_a_command_of_the_builders_own() {
    use mg_ui::settings::TestStarts;
    use std::time::{Duration, Instant};
    let _games = TEST_GAMES.lock().unwrap_or_else(|e| e.into_inner());
    let dir = mg_testkit::scratch_dir("ui-test-command");
    let (root, user) = (dir.join("root"), dir.join("user"));
    let client = root.join("bin/linux-x86/nwmain-linux");
    for d in [client.parent().unwrap(), &user.join("modules")] {
        std::fs::create_dir_all(d).unwrap();
    }
    let Some(truth) = true_program() else { return };
    std::fs::copy(&truth, &client).unwrap();
    let file = user.join("modules/My Module.mod");
    std::fs::copy(sample_module(&dir), &file).unwrap();
    let mut app = game_app_with(&root, Some(user.clone()), NoDialogs::default());
    app.settings.no_last_area = true;
    app.settings.test_starts = TestStarts::Command;
    app.settings.test_command =
        "echo \"said {module_name} in $(basename \"$PWD\")\"; echo oops >&2; exit 3".into();
    app.open_module(&file);
    let mut h = window_harness(app);
    h.run_steps(2);
    let until = |h: &mut Harness<'_, Moonglow>, from: usize, what: &str| {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            h.run_steps(1);
            let log = &h.state().log.entries[from..];
            if log.iter().any(|(_, m)| m.contains(what)) {
                return log.to_vec();
            }
            assert!(Instant::now() < deadline, "no {what:?} in {log:?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let from = h.state().log.entries.len();
    h.state_mut().actions.push(mg_ui::Action::TestModule);
    let log = until(&mut h, from, "the command ended with exit code 3");
    let (info, warn) = (mg_ui::Level::Info, mg_ui::Level::Warning);
    assert!(log.contains(&(info, "  said My Module in modules".into())), "{log:?}");
    assert!(log.contains(&(warn, "  oops".into())), "{log:?}");
    assert!(!log.iter().any(|(_, m)| m.starts_with("Testing ")), "no game: {log:?}");

    // Then start the game: once the address answers.
    let server = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = server.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        while let Ok((_, from)) = server.recv_from(&mut buf) {
            let _ = server.send_to(b"BNER\x00\x00\x00\x00\x04Test", from);
        }
    });
    let settings = &mut h.state_mut().settings;
    (settings.test_command, settings.test_joins) = ("sleep 30".into(), true);
    (settings.test_address, settings.test_password) = (address.clone(), "pw".into());
    let from = h.state().log.entries.len();
    h.state_mut().actions.push(mg_ui::Action::TestModule);
    let log = until(&mut h, from, "Test Module: the game joins ");
    assert!(
        log.iter().any(|(_, m)| *m == format!("Test Module: waiting for the server at {address}"))
    );
    // (The stand-in game, `true`, ends at once, but is known as running
    // until its wait is over: the next test would be refused meanwhile, as
    // with a game still open. CI push 18 caught it so.)
    let deadline = Instant::now() + Duration::from_secs(20);
    while mg_ui::test_module::game_running() {
        assert!(Instant::now() < deadline, "the stand-in game never ended");
        std::thread::sleep(Duration::from_millis(10));
    }
    // The next test stops it first.
    let from = h.state().log.entries.len();
    h.state_mut().settings.test_joins = false;
    h.state_mut().actions.push(mg_ui::Action::TestModule);
    let log = until(&mut h, from, "Test Module: sleep 30");
    assert!(
        log.iter().any(|(_, m)| m == "Test Module: the last test's command stopped"),
        "{log:?}"
    );
    // No command: said, nothing run.
    let from = h.state().log.entries.len();
    h.state_mut().settings.test_command.clear();
    h.state_mut().actions.push(mg_ui::Action::TestModule);
    let log = until(&mut h, from, "Options › Test Module has no command to run");
    assert!(!log.iter().any(|(_, m)| m.contains("command stopped")), "{log:?}");
    // The game's own test stops the command left running too (its server
    // would hold the game's port).
    let from = h.state().log.entries.len();
    h.state_mut().settings.test_starts = TestStarts::Game;
    h.state_mut().actions.push(mg_ui::Action::TestModule);
    let log = until(&mut h, from, "Testing My Module");
    assert!(
        log.iter().any(|(_, m)| m == "Test Module: the last test's command stopped"),
        "{log:?}"
    );
}

/// Then start the game, with a command that ends before its server
/// answers (one that starts the server in the background and returns, as
/// `docker compose up -d` does): its end is said, and the game still joins
/// once the server answers (a stand-in answering only after a second).
#[cfg(target_os = "linux")]
#[test]
fn a_command_that_ends_first_still_joins_its_server() {
    use mg_ui::settings::TestStarts;
    use std::time::{Duration, Instant};
    let _games = TEST_GAMES.lock().unwrap_or_else(|e| e.into_inner());
    let dir = mg_testkit::scratch_dir("ui-test-command-ends-first");
    let (root, user) = (dir.join("root"), dir.join("user"));
    let client = root.join("bin/linux-x86/nwmain-linux");
    for d in [client.parent().unwrap(), &user.join("modules")] {
        std::fs::create_dir_all(d).unwrap();
    }
    let Some(truth) = true_program() else { return };
    std::fs::copy(&truth, &client).unwrap();
    let file = user.join("modules/My Module.mod");
    std::fs::copy(sample_module(&dir), &file).unwrap();
    let server = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = server.local_addr().unwrap().to_string();
    let mut app = game_app_with(&root, Some(user.clone()), NoDialogs::default());
    app.settings.no_last_area = true;
    app.settings.test_starts = TestStarts::Command;
    app.settings.test_command = "true".into();
    app.settings.test_joins = true;
    (app.settings.test_address, app.settings.test_password) = (address.clone(), "pw".into());
    app.open_module(&file);
    let mut h = window_harness(app);
    h.run_steps(2);
    let from = h.state().log.entries.len();
    // (Asked before then, it says nothing: the server is not up yet.)
    let up_at = Instant::now() + Duration::from_secs(1);
    std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        while let Ok((_, from)) = server.recv_from(&mut buf) {
            if Instant::now() >= up_at {
                let _ = server.send_to(b"BNER\x00\x00\x00\x00\x04Test", from);
            }
        }
    });
    h.state_mut().actions.push(mg_ui::Action::TestModule);
    let deadline = Instant::now() + Duration::from_secs(20);
    let log = loop {
        h.run_steps(1);
        let log = &h.state().log.entries[from..];
        if log.iter().any(|(_, m)| m.starts_with("Test Module: the game joins ")) {
            break log.to_vec();
        }
        assert!(Instant::now() < deadline, "the game never joined: {log:?}");
        std::thread::sleep(Duration::from_millis(20));
    };
    let ended = log.iter().position(|(_, m)| m == "Test Module: the command ended");
    let joins = log.iter().position(|(_, m)| m.starts_with("Test Module: the game joins "));
    assert!(ended.is_some_and(|e| Some(e) < joins), "its end said first: {log:?}");
    assert_eq!(
        log.iter().filter(|(_, m)| m == "Test Module: the command ended").count(),
        1,
        "said once: {log:?}"
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    while mg_ui::test_module::game_running() {
        assert!(Instant::now() < deadline, "the stand-in game never ended");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A program on `PATH`.
#[cfg(target_os = "linux")]
fn which(name: &str) -> Option<std::path::PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// Build › Round-Trip Check runs `mg roundtrip`'s check on the module as
/// it is in the window, unsaved changes too, as a job, and says what it
/// found in the log; the module's file is not touched.
#[test]
fn the_round_trip_check_runs_from_the_build_menu() {
    let dir = mg_testkit::scratch_dir("ui-round-trip");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    m.set(ResKey::parse("broken", ResType::UTP).unwrap(), b"not a gff".to_vec());
    m.save().unwrap();
    let before = std::fs::read(&path).unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("Round-Trip Check").click();
    h.run();
    h.run();
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, e)| e.clone()).collect();
    let summary = log.iter().find(|e| e.starts_with("Round trip: ") && e.contains("resources"));
    let summary = summary.unwrap_or_else(|| panic!("{log:?}"));
    assert!(summary.ends_with("written anew: all the same"), "{summary}");
    assert!(log.iter().any(|e| e.starts_with("Round trip: broken.utp cannot be read")), "{log:?}");
    assert_eq!(std::fs::read(&path).unwrap(), before, "the module's file is not touched");
}

/// Module Properties' Check for Conflicts, and in its window What the
/// Module Uses: each hak's resources by what the module reaches of them
/// (a blueprint a script names, its script), as `mg haks --usage` says it.
#[test]
fn check_for_conflicts_says_what_the_module_uses_of_its_haks() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-hak-usage");
    let user = user_folder(&dir, &["hak"]);
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    let mut utp = Gff::new(*b"UTP ");
    utp.root.set("OnUsed", mg_gff::Value::resref(ResRef::from_str("mg_hak_used").unwrap()));
    w.add(ResRef::from_str("mg_named").unwrap(), ResType::UTP, utp.to_bytes().unwrap()).unwrap();
    w.add(ResRef::from_str("mg_hak_used").unwrap(), ResType::NCS, b"NCS".to_vec()).unwrap();
    w.add(ResRef::from_str("mg_unused").unwrap(), ResType::UTP, utp.to_bytes().unwrap()).unwrap();
    std::fs::write(user.join("hak/mg_content.hak"), w.to_bytes().unwrap()).unwrap();
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &["mg_content".into()]));
    m.set_info(&info).unwrap();
    let spawn = b"void main() { CreateObject(64, \"mg_named\", GetLocation(OBJECT_SELF)); }";
    m.set(ResKey::parse("spawn", ResType::NSS).unwrap(), spawn.to_vec());
    m.save().unwrap();
    let mut app = game_app(&root, Some(user));
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::HakReport);
    h.run();
    // (A Bottom Dock tab, M4's U28: brought to the front.)
    assert!(h.state().hak_report.is_some());
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::HakConflicts));
    h.get_by_label("What the Module Uses").click();
    h.run();
    let used = h.state().hak_report.as_ref().and_then(|r| r.usage.clone()).expect("the walk ran");
    assert!(used.contains("mg_content\t2 of 3 used"), "{used}");
    assert!(used.contains("1 unused"), "{used}");
    // (Its lines its own view's rows, shown.)
    assert!(h.query_by_label_contains("What the module uses (in the game a player has)").is_some());
}

/// Recover, New Module's Create and "Open Directory as a Module" replaced
/// the open module without the question the other ways of leaving it ask
/// (the review of November 2026, S2). The second step of New Module and
/// of the folder question asks only where the work is not what it was
/// when the first step was let through.
#[test]
fn recover_and_new_module_ask_before_they_replace_unsaved_work() {
    let dir = mg_testkit::scratch_dir("ui-replace-asks");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.recovery_dir = Some(dir.join("recovery"));
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    let key = ResKey::parse("mg_note", ResType::NSS).unwrap();
    let edit = |text: &[u8]| {
        let e = mg_edit::Edit::SetResource { key, data: Some(text.to_vec()) };
        mg_ui::Action::Apply(mg_edit::Command::new("Note", vec![e]))
    };
    let asked = |h: &Harness<'_, Moonglow>| h.state().confirm_discard.clone();

    // New Module… with nothing unsaved asks nothing; an edit made while
    // its window waits is asked about at Create.
    h.state_mut().actions.push(mg_ui::Action::NewModuleDialog);
    h.run();
    assert!(asked(&h).is_none());
    h.state_mut().actions.push(edit(b"// one"));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::NewModule("other".into()));
    h.run();
    assert_eq!(asked(&h), Some(mg_ui::Action::NewModule("other".into())));
    assert!(h.state().ws.as_ref().unwrap().is_modified(), "the module is still there");
    h.state_mut().confirm_discard = None;
    h.state_mut().wizard = None;

    // Asked at New Module… and answered: Create is not asked again.
    h.state_mut().actions.push(mg_ui::Action::NewModuleDialog);
    h.run();
    assert_eq!(asked(&h), Some(mg_ui::Action::NewModuleDialog));
    let ask = h.state_mut().confirm_discard.take().unwrap();
    h.state_mut().actions.push(mg_ui::Action::Proceed(Box::new(ask)));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenModuleAsIs(dir.join("none.mod")));
    h.run();
    assert!(asked(&h).is_none(), "the same work as when it was asked");
    h.state_mut().wizard = None;

    // A recovery copy opened over unsaved work: asked, the copy still
    // listed.
    h.state_mut().actions.push(edit(b"// two"));
    h.run();
    // (Listed as a start lists a session's that did not end; the window
    // that wrote one holds it, and is not offered its own.)
    let written = h.state_mut().write_recovery().unwrap();
    h.state_mut().find_recoveries();
    assert!(h.state().recoveries.is_empty(), "its own, still open");
    h.state_mut().recoveries = mg_ui::recovery::find_all(written.parent().unwrap());
    let copy = h.state().recoveries[0].clone();
    h.state_mut().actions.push(mg_ui::Action::Recover(copy.clone()));
    h.run();
    assert_eq!(asked(&h), Some(mg_ui::Action::Recover(copy)));
    assert_eq!(h.state().recoveries.len(), 1);
}
