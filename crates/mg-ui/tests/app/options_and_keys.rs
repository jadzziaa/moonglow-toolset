//! Options, key bindings, menus by the keyboard, the command palette
//! and Help (the update check and its install: `updates.rs`).

use crate::common::*;

#[test]
fn options_choose_the_game_folder() {
    let dir = mg_testkit::scratch_dir("ui-options");
    let app = Moonglow::new(
        None,
        Box::new(NoDialogs { folders: vec![dir.clone()], ..Default::default() }),
    );
    let mut h = window_harness(app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    // Browse picks a folder that is not a game install.
    h.get_all_by_label("Browse…").next().unwrap().click();
    h.run();
    h.get_by_label("Not a game installation: no data/nwn_base.key in it.");
    h.get_by_label("OK").click();
    h.run();
    assert_eq!(h.state().settings.game_root.as_deref(), Some(dir.as_path()));
    assert_eq!(h.state().install.as_ref().map(|i| i.root.clone()), Some(dir));
    assert!(h.state().game.is_none());
    assert!(
        h.state().log.entries.iter().any(|(_, m)| m.starts_with("Could not load the game data"))
    );
}

/// Review 5.16's SH1: an option another window saved is held here at
/// once (the theme, drawn with it); another game folder goes as Options ›
/// OK takes it, the game's data read again, the window's other settings
/// taken meanwhile.
#[test]
fn settings_another_window_saved_are_taken_at_once() {
    let dir = mg_testkit::scratch_dir("ui-options-taken");
    let mut h = window_harness(Moonglow::new(None, Box::new(NoDialogs::default())));
    h.run();
    let applied = h.state().options_applied();
    let mut theirs = h.state().settings.clone();
    theirs.light_theme = !theirs.light_theme;
    h.state_mut().take_settings(theirs.clone());
    h.run();
    assert_eq!(h.state().settings.light_theme, theirs.light_theme);
    assert_eq!(h.state().options_applied(), applied + 1);
    assert!(h.state().actions.is_empty(), "only looks: nothing read again");

    let mut moved = theirs.clone();
    moved.game_root = Some(dir.clone());
    moved.no_grass = !moved.no_grass;
    h.state_mut().take_settings(moved.clone());
    assert_eq!(h.state().settings.no_grass, moved.no_grass, "the others at once");
    // (Taken again before the reload, as at the next save: asked once.)
    h.state_mut().take_settings(moved.clone());
    assert!(matches!(h.state().actions.as_slice(), [mg_ui::Action::ApplyOptions(_)]));
    h.run();
    assert_eq!(h.state().settings.game_root.as_deref(), Some(dir.as_path()));
    assert_eq!(h.state().install.as_ref().map(|i| i.root.clone()), Some(dir));
    let said = |t: &str| h.state().log.entries.iter().any(|(_, m)| m.contains(t));
    assert!(said("Another Moonglow window changed the game's folders"));
}

/// Review 5.16's SH1: a window takes another's options, not its layout
/// (its docks' and panels' sizes, the panels hidden, the windows' sizes,
/// the recent modules), and what it took stays while it draws, so two
/// windows do not save the same settings back and forth.
#[test]
fn settings_taken_are_the_options_and_stay_while_the_window_draws() {
    let Some((mut h, _)) = area_harness("ui-settings-taken-stay") else { return };
    h.set_size(egui::vec2(1000.0, 700.0));
    settle(&mut h);
    let mine = h.state().settings.clone();
    let mut theirs = mine.clone();
    theirs.light_theme = !theirs.light_theme;
    theirs.colored_icons = !theirs.colored_icons;
    theirs.no_smooth_scrolling = !theirs.no_smooth_scrolling;
    theirs.tree_tags = !theirs.tree_tags;
    theirs.left_dock_width = Some(333);
    theirs.bottom_dock_height = Some(222);
    theirs.module_panel_height = Some(211);
    theirs.outliner_folded = !theirs.outliner_folded;
    theirs.hide_log = !theirs.hide_log;
    theirs.hide_properties = !theirs.hide_properties;
    theirs.window_sizes.push(("Probe".into(), [500, 400]));
    theirs.recent.push("/modules/theirs.mod".into());
    let held = mine.taking(&mine, &theirs.saved_text()).expect("their options");
    h.state_mut().take_settings(held.clone());
    settle(&mut h);
    for _ in 0..5 {
        h.run();
    }
    let now = &h.state().settings;
    assert_eq!(now.saved_text(), held.saved_text(), "what was taken stays");
    assert_eq!(
        (now.light_theme, now.colored_icons, now.no_smooth_scrolling, now.tree_tags),
        (theirs.light_theme, theirs.colored_icons, theirs.no_smooth_scrolling, theirs.tree_tags),
        "their options"
    );
    assert_eq!(
        (now.left_dock_width, now.bottom_dock_height, now.module_panel_height),
        (mine.left_dock_width, mine.bottom_dock_height, mine.module_panel_height),
        "this window's docks"
    );
    assert_eq!(
        (now.outliner_folded, now.hide_log, now.hide_properties),
        (mine.outliner_folded, mine.hide_log, mine.hide_properties)
    );
    assert_eq!(
        (now.window_sizes.len(), now.recent.len()),
        (mine.window_sizes.len(), mine.recent.len())
    );
}

/// `moonglow --user-dir DIR`: Options › Folders says which user folder this
/// run uses, and choosing another there (saved for the next run) neither
/// changes this run's nor reads the game again.
#[test]
fn options_say_the_user_folder_of_this_run() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-options-run-user");
    let (run, saved, other) = (dir.join("run"), dir.join("saved"), dir.join("other"));
    for d in [&run, &saved, &other] {
        std::fs::create_dir_all(d.join("modules")).unwrap();
    }
    let settings = mg_ui::Settings {
        game_root: Some(root),
        user_dir: Some(saved),
        user_dir_this_run: Some(run.clone()),
        ..Default::default()
    };
    let app = Moonglow::with_settings(
        settings,
        Box::new(NoDialogs { folders: vec![other.clone()], ..Default::default() }),
    );
    let mut h = window_harness(app);
    h.run();
    let user = |h: &Harness<Moonglow>| h.state().install.as_ref().and_then(|i| i.user_dir.clone());
    assert_eq!(user(&h), Some(run.clone()));
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label(&format!("This run uses {} (--user-dir), not this folder.", run.display()));
    // (The user folder's Browse is the second.)
    h.get_all_by_label("Browse…").nth(1).unwrap().click();
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert_eq!(h.state().settings.user_dir.as_deref(), Some(other.as_path()));
    assert_eq!(user(&h), Some(run));
}

/// A user folder whose `nwn.ini` puts haks and talk tables elsewhere (a
/// builder's report, Carcerian: kept with the original game beside EE):
/// the window reads the haks from there, and Options › Folders says where
/// each aliased folder is.
#[test]
fn options_say_the_folders_nwn_ini_puts_elsewhere() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-options-aliases");
    let (user, diamond) = (dir.join("user"), dir.join("Diamond"));
    for d in [user.join("modules"), diamond.join("hak"), diamond.join("tlk")] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(
        user.join("nwn.ini"),
        format!(
            "[Alias]\nHAK={}\nTLK={}\n",
            diamond.join("hak").display(),
            diamond.join("tlk").display()
        ),
    )
    .unwrap();
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    w.add(ResRef::from_str("mg_alias").unwrap(), ResType::TWODA, b"2DA V2.0\n".to_vec()).unwrap();
    std::fs::write(diamond.join("hak/mg_diamond.hak"), w.to_bytes().unwrap()).unwrap();
    let settings = mg_ui::Settings {
        game_root: Some(root),
        user_dir: Some(user.clone()),
        ..Default::default()
    };
    let mut h = window_harness(Moonglow::with_settings(settings, Box::new(NoDialogs::default())));
    h.run();
    let install = h.state().install.clone().unwrap();
    assert!(install.hak_names().contains(&"mg_diamond".to_string()), "the aliased folder's hak");
    assert_eq!(install.find_hak("mg_diamond"), Some(diamond.join("hak/mg_diamond.hak")));
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    let said = |sub: &str, f: &std::path::Path| {
        format!("{sub}: {} (nwn.ini's alias, as the game reads it)", f.display())
    };
    h.get_by_label(&said("hak", &diamond.join("hak")));
    h.get_by_label(&said("tlk", &diamond.join("tlk")));
    assert!(h.query_by_label_contains("override: ").is_none(), "not aliased: not said");
    // Not followed (an nwn.ini that is another install's): the user
    // folder's own folders, said so and read so.
    h.get_by_label("Follow nwn.ini's folder aliases").click();
    h.run();
    assert!(h.query_by_label_contains("nwn.ini's alias").is_none());
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().settings.no_nwn_aliases);
    let install = h.state().install.clone().unwrap();
    assert_eq!(install.user_hak_dir(), Some(user.join("hak")));
    assert_eq!(install.find_hak("mg_diamond"), None);
}

/// A user folder that doesn't exist is said, in the log as the game data
/// loads and under the field in Options (a builder's report: typed with a
/// `~`, kept as typed, every hak was "not found" and nothing said why); a
/// folder typed with a leading `~` is the home folder's.
#[test]
fn a_user_folder_that_does_not_exist_is_said() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let missing = mg_testkit::scratch_dir("ui-options-missing-user").join("nowhere");
    let settings = mg_ui::Settings {
        game_root: Some(root),
        user_dir: Some(missing.clone()),
        ..Default::default()
    };
    let mut h = window_harness(Moonglow::with_settings(settings, Box::new(NoDialogs::default())));
    h.run();
    let said = format!("The NWN user folder {} doesn't exist", missing.display());
    let log = &h.state().log.entries;
    assert!(log.iter().any(|(_, m)| m.starts_with(&said)), "{log:#?}");
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label(&format!(
        "{} doesn't exist: no hak, talk table or override is found there.",
        missing.display()
    ));
    // Typed with a `~`: the home folder's.
    if let Some(home) = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) {
        let settings = mg_ui::Settings {
            user_dir: Some(std::path::PathBuf::from("~/mg-no-such-folder")),
            ..Default::default()
        };
        let user = settings.install().and_then(|i| i.user_dir);
        let home = std::path::PathBuf::from(home);
        assert!(user.as_ref().is_none_or(|u| *u == home.join("mg-no-such-folder")), "{user:?}");
    }
}

/// Options › OK leaves the module open, its unsaved work with it, and asks
/// nothing: only another game or user folder has it read again, and then
/// it is opened again.
#[test]
fn options_leave_the_module_open() {
    let dir = mg_testkit::scratch_dir("ui-options-open");
    let path = sample_module(&dir);
    let other = dir.join("elsewhere");
    std::fs::create_dir_all(&other).unwrap();
    let dialogs = NoDialogs { folders: vec![other.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    // Unsaved work: the module's tag changed.
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let edit = mg_edit::Edit::SetField {
        key: ifo,
        path: mg_edit::GffPath::root(),
        label: "Mod_Tag".into(),
        value: Some(mg_gff::Value::String(b"CHANGED".to_vec())),
    };
    let command = mg_edit::Command::new("Tag", vec![edit]);
    h.state_mut().actions.push(mg_ui::Action::Apply(command));
    h.run();
    assert!(h.state().has_unsaved_work());

    // A switch changed, OK: applied, the module and its change still there.
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("General").click();
    h.run();
    choose_theme(&mut h, "Light");
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(h.state().settings.light_theme);
    assert!(h.state().confirm_discard.is_none(), "nothing to ask");
    assert!(h.state().has_unsaved_work(), "the change is kept");
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tag"));

    // Another game folder: unsaved work is asked about first.
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    // (The game folder's, the first: out of the page's sight until
    // scrolled to.)
    h.get_all_by_label("Browse…").next().unwrap().scroll_to_me();
    let browse = |h: &Harness<'_, Moonglow>| h.get_all_by_label("Browse…").next().unwrap().rect();
    at_rest(&mut h, "the game folder's Browse…", &browse);
    h.get_all_by_label("Browse…").next().unwrap().click();
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    assert!(h.state().confirm_discard.is_some(), "asked before the module is read again");
    assert_eq!(h.state().settings.game_root, None, "not applied until answered");
    // Saved, the same options reopen the module where it was.
    let ask = h.state_mut().confirm_discard.take().unwrap();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    h.state_mut().actions.push(ask);
    h.run();
    assert_eq!(h.state().settings.game_root.as_deref(), Some(other.as_path()));
    assert_eq!(h.state().module_path().as_deref(), Some(path.as_path()), "opened again");
    assert!(!h.state().has_unsaved_work());
}

/// The Command Palette is Quick Open among the commands: Ctrl+Shift+P
/// opens the Top Bar's field with `>` typed.
#[test]
fn the_command_palette_finds_a_command_and_runs_it() {
    let dir = mg_testkit::scratch_dir("ui-command-palette");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();

    // The commands in the menus' order until something is typed (the
    // first 50, and how many more); then those whose name or menu has
    // every word.
    command_palette(&mut h, "");
    let rows = quick_open_rows(&h);
    assert_eq!(rows.first().map(String::as_str), Some("New Module…"), "{rows:?}");
    h.get_by_label_contains("more: type more to narrow them");
    h.get_by_label(mg_ui::quick_open::NAME).type_text(" mod build");
    settle(&mut h);
    assert!(h.query_by_label("Open Module…").is_none());
    // (By name first; then the Build menu's other commands with "mod".)
    let rows = quick_open_rows(&h);
    assert_eq!(rows.first().map(String::as_str), Some("Build Module…"), "{rows:?}");
    assert!(rows.iter().any(|r| r == "Verify Module"), "{rows:?}");
    // Enter runs the one chosen, and Quick Open closes.
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(h.state().build.is_some() && !h.state().quick_open.is_open());
    h.state_mut().build = None;
    settle(&mut h);

    // The arrows choose among several: the fourth of the editors (Split
    // Editor first, a shorter name of the same tier).
    command_palette(&mut h, "editor");
    assert_eq!(
        quick_open_rows(&h),
        [
            "Split Editor",
            "Script Editor",
            "Faction Editor",
            "Journal Editor",
            "Bring All Editors Back"
        ]
    );
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(h.state().dock.find_tab(&Tab::Journal).is_some());
    assert!(h.state().dock.find_tab(&Tab::Factions).is_none());

    // A command that can't be chosen now is listed, and Enter leaves it.
    command_palette(&mut h, "redo");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(h.state().quick_open.is_open(), "nothing to redo: nothing done");
    // Escape closes without running anything (it cleared what was typed
    // first in the Command Palette's window).
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(!h.state().quick_open.is_open());
    assert!(h.state().quick_open.text.is_empty());
    // A click runs one.
    command_palette(&mut h, "about");
    quick_open_row(&h, "About Moonglow Toolset").click();
    settle(&mut h);
    assert!(!h.state().quick_open.is_open());
    h.get_by_label_contains("GNU General Public License");
    h.state_mut().about = false;
    settle(&mut h);
    // While it is open, a key that types is its own: an A given to About
    // types (as in any text field); with Ctrl, a key still runs its
    // command (the Command Palette's window had held every key back), and
    // Quick Open closes.
    let about = vec!["A".to_string(), "Ctrl+B".to_string()];
    h.state_mut().settings.key_bindings.insert("about".into(), about);
    settle(&mut h);
    command_palette(&mut h, "a");
    assert_eq!(h.state().quick_open.text, ">a");
    assert!(h.state().quick_open.is_open() && !h.state().about);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    settle(&mut h);
    assert!(h.state().about, "Ctrl+B runs About");
    assert!(!h.state().quick_open.is_open(), "a command by its key closes it");
}

#[test]
fn keys_remapped_in_options_and_used() {
    use mg_ui::keys::Cmd;
    let dir = mg_testkit::scratch_dir("ui-keys");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.dialog_no_text_popup = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("Keyboard").click();
    h.run();
    // Every command of the menus is listed, with or without keys; the list
    // narrows to what is typed.
    h.get_by_label("Build Module");
    type_into_hint(&mut h, "Find a command", "manual");
    h.run();
    assert!(h.query_by_label("Build Module").is_none());
    // User Manual: F1 taken away, Ctrl+M added by pressing it.
    h.get_by_label("Remove F1 from User Manual").click();
    h.run();
    h.state_mut().options.as_mut().unwrap().recording = Some(Cmd::Manual.id().to_string());
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::M);
    h.run();
    // A key two commands share is named.
    h.state_mut().options.as_mut().unwrap().recording = Some(Cmd::Manual.id().to_string());
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    h.run();
    assert!(h.query_by_label_contains("is the key of both Save and User Manual").is_some());
    // The User Manual's Ctrl+S is taken away again (the only row shown).
    h.get_by_label("Remove Ctrl+S from User Manual").click();
    h.run();
    // A menu command that never had a key takes one.
    h.state_mut().options.as_mut().unwrap().recording = Some("build-module".to_string());
    h.run();
    h.key_press(egui::Key::F8);
    h.run();
    h.get_by_label("OK").click();
    h.run();
    let chosen = &h.state().settings.key_bindings;
    assert_eq!(chosen.get("manual"), Some(&vec!["Ctrl+M".to_string()]), "{chosen:?}");
    assert_eq!(chosen.get("build-module"), Some(&vec!["F8".to_string()]), "{chosen:?}");
    assert_eq!(chosen.len(), 2);
    // Its key opens its window, and its menu entry shows the key.
    h.key_press(egui::Key::F8);
    h.run();
    assert!(h.state().build.is_some(), "F8 opens Build Module");
    h.state_mut().build = None;
    h.run();
    h.get_by_label("Build").click();
    h.run();
    assert!(h.query_by_label_contains("F8").is_some());
    h.key_press(egui::Key::Escape);
    h.run();

    // F1 no longer opens the manual; Ctrl+M does.
    h.key_press(egui::Key::F1);
    h.run();
    assert!(h.state().dock.find_tab(&Tab::Manual).is_none());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::M);
    h.run();
    assert!(h.state().dock.find_tab(&Tab::Manual).is_some());
    // The menu shows the new key.
    h.get_by_label("Top Bar").get_by_label("Help").click();
    h.run();
    assert!(h.query_by_label_contains("Ctrl+M").is_some() || cfg!(target_os = "macos"));
    h.key_press(egui::Key::Escape);
    h.run();

    // Ctrl+A adds a line in the conversation editor, with the pointer over
    // it, as in Aurora.
    let tab = h.state().dock.find_tab(&Tab::Manual).unwrap();
    h.state_mut().dock.remove_tab(tab);
    h.state_mut().new_dialog = Some("keysdlg".into());
    h.run();
    h.get_by_label("Create").click();
    h.run();
    let key = ResKey::parse("keysdlg", ResType::DLG).unwrap();
    let starts = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&key).unwrap().root.list("StartingList").map_or(0, <[_]>::len)
    };
    assert_eq!(starts(&mut h), 0);
    // (Over the conversation's lines, its Root.)
    let at = h.get_all_by_label("Root").last().unwrap().rect().center();
    h.hover_at(at);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    assert_eq!(starts(&mut h), 1);
}

/// Options › Keyboard › Export… and Import…, through their dialogs: the
/// keys chosen go to the file the save dialog names, and come back from
/// the one the open dialog names in place of others, kept by OK; a dialog
/// canceled does nothing.
#[test]
fn key_sets_are_exported_and_imported_through_their_dialogs() {
    use mg_ui::keys::Cmd;
    let dir = mg_testkit::scratch_dir("ui-key-sets");
    let file = dir.join("my-keys.json");
    let _ = std::fs::remove_file(&file);
    let dialogs =
        NoDialogs { save: vec![file.clone()], open: vec![file.clone()], ..Default::default() };
    let app = Moonglow::new(None, Box::new(dialogs));
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("Keyboard").click();
    h.run();
    let ctrl_m = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::M);
    h.state_mut().options.as_mut().unwrap().keymap.set(Cmd::Manual, vec![ctrl_m]);
    h.run();
    let logged = |h: &Harness<'_, Moonglow>, what: &str| {
        h.state().log.entries.iter().any(|(_, m)| m.contains(what))
    };
    h.get_by_label("Export…").click();
    h.run();
    let written = std::fs::read_to_string(&file).expect("written where the dialog said");
    assert_eq!(written, h.state().options.as_ref().unwrap().keymap.to_file());
    assert!(written.contains("Ctrl+M"), "{written}");
    assert!(logged(&h, "Keys written to"), "{:?}", h.state().log.entries);
    // Reset, then taken back from the file.
    h.get_by_label("Reset All").click();
    h.run();
    let manual =
        |h: &Harness<'_, Moonglow>| h.state().options.as_ref().unwrap().keymap.keys(Cmd::Manual);
    assert_ne!(manual(&h), [ctrl_m]);
    h.get_by_label("Import…").click();
    h.run();
    assert_eq!(manual(&h), [ctrl_m]);
    assert!(logged(&h, "taken from"), "{:?}", h.state().log.entries);
    // Canceled (the dialogs have no more answers): nothing changes.
    let entries = h.state().log.entries.len();
    h.get_by_label("Export…").click();
    h.run();
    h.get_by_label("Import…").click();
    h.run();
    assert_eq!(h.state().log.entries.len(), entries);
    h.get_by_label("OK").click();
    h.run();
    let chosen = &h.state().settings.key_bindings;
    assert_eq!(chosen.get("manual"), Some(&vec!["Ctrl+M".to_string()]), "{chosen:?}");
}

/// GitHub issue 9: the menus by the keyboard. F10 opens the first (and
/// closes them), Left and Right go from menu to menu, Up and Down from row
/// to row past those that can't be chosen, Enter chooses, Right opens a
/// submenu and Left closes it; and with a menu open, the pointer over
/// another's name opens that one.
#[test]
fn menus_by_the_keyboard() {
    let dir = mg_testkit::scratch_dir("ui-menu-keys");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    // (A window wide enough that no width folds a dock: the test reads the
    // docks as the builder left them, M3 T14.)
    wide_window(&mut h);
    h.run();
    let key = |h: &mut Harness<'_, Moonglow>, key: egui::Key| {
        h.key_press(key);
        h.run();
        h.run();
        h.run();
    };
    let shown = |h: &Harness<'_, Moonglow>, label: &str| {
        h.query_all_by_label_contains(label).next().is_some()
    };
    // F10: File, open; F10 again: closed.
    assert!(!shown(&h, "Save As"));
    key(&mut h, egui::Key::F10);
    assert!(shown(&h, "Save As"));
    key(&mut h, egui::Key::F10);
    assert!(!shown(&h, "Save As"));
    // Right twice from File: View (round the ends the other way: Help).
    key(&mut h, egui::Key::F10);
    key(&mut h, egui::Key::ArrowLeft);
    assert!(shown(&h, "About Moonglow") && !shown(&h, "Save As"));
    key(&mut h, egui::Key::ArrowRight);
    key(&mut h, egui::Key::ArrowRight);
    key(&mut h, egui::Key::ArrowRight);
    assert!(shown(&h, "Hide All Panels"));
    // Its first row is marked; Down passes the palettes (no game here:
    // they can't be chosen) to the log, and Enter folds it away.
    key(&mut h, egui::Key::ArrowDown);
    assert!(!h.state().settings.hide_log);
    key(&mut h, egui::Key::Enter);
    assert!(h.state().settings.hide_log && !h.state().settings.hide_tree);
    assert!(!shown(&h, "Hide All Panels"), "chosen, the menus close");
    // Up from the first row is the last: Reset Layout, the shell's own
    // layout (the Left Dock unfolded, the log closed).
    h.state_mut().settings.hide_tree = true;
    key(&mut h, egui::Key::F10);
    key(&mut h, egui::Key::ArrowRight);
    key(&mut h, egui::Key::ArrowRight);
    key(&mut h, egui::Key::ArrowUp);
    key(&mut h, egui::Key::Space);
    assert!(!h.state().settings.hide_tree && h.state().settings.hide_log, "Reset Layout");

    // A submenu: Tools, up to Options and three more to Tilesets; Right
    // opens it, Left closes it, and the menu stays.
    key(&mut h, egui::Key::F10);
    for _ in 0..4 {
        key(&mut h, egui::Key::ArrowRight);
    }
    assert!(shown(&h, "Faction Editor") && !shown(&h, "Open Tileset"));
    for _ in 0..4 {
        key(&mut h, egui::Key::ArrowUp);
    }
    key(&mut h, egui::Key::ArrowRight);
    assert!(shown(&h, "Open Tileset"), "the submenu is open");
    key(&mut h, egui::Key::ArrowLeft);
    key(&mut h, egui::Key::ArrowLeft);
    assert!(shown(&h, "Rotate Area") || shown(&h, "Area Wizard"), "Left again: the menu before");
    key(&mut h, egui::Key::Escape);

    // Alt and a menu's letter opens it; a letter then goes to the next
    // row that begins with it (L: the Log), which Enter chooses.
    let alt = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press_modifiers(egui::Modifiers::ALT, k);
        h.run();
        h.run();
        h.run();
    };
    alt(&mut h, egui::Key::V);
    assert!(shown(&h, "Hide All Panels") && !shown(&h, "Save As"));
    let closed = h.state().settings.hide_log;
    key(&mut h, egui::Key::L);
    key(&mut h, egui::Key::Enter);
    assert_ne!(h.state().settings.hide_log, closed, "the row the letter went to");
    h.state_mut().settings.hide_tree = true;
    alt(&mut h, egui::Key::V);
    key(&mut h, egui::Key::R);
    key(&mut h, egui::Key::Enter);
    assert!(!h.state().settings.hide_tree, "Reset Layout");
    // Alt and another menu's letter, with one open: that one.
    alt(&mut h, egui::Key::V);
    alt(&mut h, egui::Key::H);
    assert!(shown(&h, "About Moonglow") && !shown(&h, "Hide All Panels"));
    key(&mut h, egui::Key::Escape);
    assert!(!shown(&h, "About Moonglow"));
    // Escape in a submenu closes the submenu, and the menu stays.
    alt(&mut h, egui::Key::T);
    for _ in 0..4 {
        key(&mut h, egui::Key::ArrowUp);
    }
    key(&mut h, egui::Key::ArrowRight);
    assert!(shown(&h, "Open Tileset"));
    key(&mut h, egui::Key::Escape);
    assert!(!shown(&h, "Open Tileset"), "the submenu closed");
    assert!(shown(&h, "Faction Editor"), "one level");
    key(&mut h, egui::Key::Escape);
    assert!(!shown(&h, "Faction Editor"));

    // Alt alone, pressed and let go: File opens; again: closed. With a
    // key between, not.
    let modifiers = |h: &mut Harness<'_, Moonglow>, m: egui::Modifiers| {
        h.event(egui::Event::ModifiersChanged(m));
        h.run();
        h.run();
    };
    modifiers(&mut h, egui::Modifiers::ALT);
    modifiers(&mut h, egui::Modifiers::NONE);
    assert!(shown(&h, "Save As"), "Alt alone opens the first menu");
    modifiers(&mut h, egui::Modifiers::ALT);
    modifiers(&mut h, egui::Modifiers::NONE);
    assert!(!shown(&h, "Save As"), "and closes them");
    modifiers(&mut h, egui::Modifiers::ALT);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::F7);
    h.run();
    modifiers(&mut h, egui::Modifiers::NONE);
    assert!(!shown(&h, "Save As"), "Alt with a key is not Alt alone");

    // A command given Alt and a menu's letter (Options › Keyboard) has
    // the key: the menu doesn't open.
    h.state_mut().settings.key_bindings.insert("view-log".into(), vec!["Alt+V".into()]);
    h.run();
    let log = h.state().settings.hide_log;
    alt(&mut h, egui::Key::V);
    assert!(!shown(&h, "Hide All Panels"), "the command's key, not the menu's");
    assert_eq!(h.state().settings.hide_log, !log, "the command");
    alt(&mut h, egui::Key::H);
    assert!(shown(&h, "About Moonglow"), "the other menus' letters as they were");
    key(&mut h, egui::Key::Escape);
    // AltGr and a letter (Ctrl+Alt, as Windows gives it: a letter of
    // another layout typed) opens no menu.
    h.key_press_modifiers(egui::Modifiers::CTRL | egui::Modifiers::ALT, egui::Key::H);
    h.run_steps(3);
    assert!(!shown(&h, "About Moonglow"), "AltGr+H is not Help's");

    // By the mouse: with File open, the pointer over Edit opens Edit.
    h.get_by_label("File").click();
    h.run();
    assert!(shown(&h, "Save As"));
    menu(&h, "Edit").hover();
    h.run();
    h.run();
    h.run();
    assert!(shown(&h, "Module Properties") && !shown(&h, "Save As"));
}

#[test]
fn the_user_manual_opens_from_help_and_follows_its_links() {
    let mut h = harness(app_with(Vec::new()), 1280.0, 800.0);
    h.run();
    h.get_by_label("Top Bar").get_by_label("Help").click();
    h.run();
    // (The menu's, which says its key: the Welcome page's User Manual has
    // the same role and none.)
    let page =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().label().as_deref() == Some("User Manual");
    h.get_all_by_label_contains("User Manual").find(|n| !page(n)).unwrap().click();
    h.run();
    // The contents, with the chapters beside them.
    h.get_by_label("Moonglow Toolset: User Manual");
    // Chapters in the list are buttons; links in the text are not.
    let listed =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Button;
    assert!(h.get_all_by_label("Troubleshooting").any(|n| listed(&n)));
    // A link in the text opens its chapter in place. (The manual's, nearest
    // its title: the Welcome page under it has a Getting started link too.)
    let title = h.get_by_label("Moonglow Toolset: User Manual").rect().center();
    let near = |n: &egui_kittest::Node<'_>| (n.rect().center() - title).length() as i32;
    let link = h.get_all_by_label("Getting started").filter(|n| !listed(n)).min_by_key(near);
    link.unwrap().click();
    h.run();
    h.get_by_label("What you need");
    // The chapter list picks another.
    h.get_all_by_label("Areas").find(|n| listed(n)).unwrap().click();
    h.run();
    h.get_by_label("Placing objects");
    // A link to a heading of another chapter opens the chapter at the
    // heading, and one to a heading of the chapter shown scrolls to it:
    // neither is handed to the system's browser (which was asked to open
    // "03-modules.md#claimed-areas" and "#minimaps").
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    // (The heading has its link's words where the link is the heading's
    // name: the link is the first of them, the heading the one at the top.)
    let at_top = |h: &Harness<'_, Moonglow>, heading: &str| {
        let mut all = h.query_all_by_label(heading).map(|n| n.rect());
        all.any(|at| window.contains_rect(at) && at.top() < 130.0)
    };
    let follow = |h: &mut Harness<'_, Moonglow>, link: &str, heading: &str| {
        assert!(!at_top(h, heading), "{heading} is at the top already");
        h.get_all_by_label(link).next().unwrap().scroll_to_me();
        h.run();
        h.get_all_by_label(link).next().unwrap().click();
        // (Step by step: a frame's commands are that frame's.)
        for _ in 0..4 {
            h.step();
            let opened = (h.output().platform_output.commands.iter())
                .any(|c| matches!(c, egui::OutputCommand::OpenUrl(_)));
            assert!(!opened, "{link} was handed to the browser");
        }
        h.run();
        let found: Vec<egui::Rect> = h.query_all_by_label(heading).map(|n| n.rect()).collect();
        assert!(at_top(h, heading), "{heading} is at the top of the page after {link}: {found:?}");
    };
    follow(&mut h, "Minimaps", "Minimaps");
    h.get_all_by_label("The main window").find(|n| listed(n)).unwrap().click();
    h.run();
    follow(&mut h, "who holds each area", "Claimed areas");
    h.get_by_label("Top Bar").get_by_label("Help").click();
    h.run();
    // (The menu's: the Welcome page's is a link.)
    let link = egui::accesskit::Role::Link;
    let about = h.get_all_by_label("About Moonglow Toolset");
    about.into_iter().find(|n| n.accesskit_node().role() != link).unwrap().click();
    h.run();
    h.get_by_label(&format!("Version {}", mg_core::release::version()));
}

/// Options › General › Interface size: the whole interface larger, and
/// back to the usual size when set back.
#[test]
fn the_interface_size_is_set_in_options() {
    let mut h = window_harness(app_with(Vec::new()));
    h.run();
    assert_eq!(h.ctx.zoom_factor(), 1.0);
    h.state_mut().settings.ui_scale = Some(150);
    h.run();
    assert_eq!(h.ctx.zoom_factor(), 1.5);
    h.state_mut().settings.ui_scale = None;
    h.run();
    assert_eq!(h.ctx.zoom_factor(), 1.0);
}

/// Options › General › Graphics backend: Automatic and this platform's
/// backends only (Direct3D 12 on Windows alone, Metal on macOS alone),
/// saved in the settings, from the next start.
#[test]
fn the_graphics_backend_is_chosen_in_options() {
    use mg_ui::GraphicsBackend;
    let mut h = harness(app_with(Vec::new()), 1280.0, 800.0);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("General").click();
    h.run();
    // (Below the Editors section: brought into sight, its list below it.)
    // (Contains: with WGPU_BACKEND set, the note says so after it.)
    h.get_by_label_contains("Takes effect the next time Moonglow starts.").scroll_to_me();
    h.run();
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let automatic =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().value().as_deref() == Some("Automatic");
    h.query_all(combo).find(automatic).expect("the graphics backend's dropdown").click();
    h.run();
    let offered = GraphicsBackend::offered(mg_ui::graphics::Platform::current());
    let all = [GraphicsBackend::Vulkan, GraphicsBackend::Direct3d12, GraphicsBackend::Metal];
    for b in all {
        let shown = h.query_by_label(b.name()).is_some();
        assert_eq!(shown, offered.contains(&b), "{} offered here", b.name());
    }
    // (The last one offered: Vulkan on Linux, Direct3D 12 on Windows, Metal
    // on macOS.)
    let last = *offered.last().unwrap();
    h.get_by_label(last.name()).click();
    h.run();
    h.get_by_label("OK").click();
    h.run();
    assert_eq!(h.state().settings.graphics_backend, last);
    // Kept as the settings are, for the next start.
    let saved = serde_json::to_string(&h.state().settings).unwrap();
    let back: mg_ui::Settings = serde_json::from_str(&saved).unwrap();
    assert_eq!(back.graphics_backend, last);
}

/// The Top Bar draws its quick actions as icons alone, each with a tip
/// that names it (with its key, disabled or not). Options › General has
/// no "Toolbar buttons" since M4's U23 (Part 2, decision 6): the Top Bar's
/// buttons are icons with tips, and every editor's header yields by its
/// width alone.
#[test]
fn the_top_bar_draws_icons_with_tips_and_options_has_no_toolbar_buttons() {
    let mut h = harness(app_with(Vec::new()), 1280.0, 800.0);
    h.run();
    let quick = [
        ("New", mg_uikit::Icon::New),
        ("Open", mg_uikit::Icon::Open),
        ("Save", mg_uikit::Icon::Save),
        ("Undo", mg_uikit::Icon::Undo),
        ("Redo", mg_uikit::Icon::Redo),
    ];
    for (name, icon) in quick {
        let r = tool(&h, name).rect();
        assert!(icon_drawn(&h, icon, r), "{name}'s icon");
        // (An icon button, 22 square: no words.)
        assert!(r.width() <= mg_uikit::metrics::ICON_BUTTON + 0.5, "{name} {r:?}");
    }
    // A tip named for the button, with its key.
    let new = tool(&h, "New").rect().center();
    h.hover_at(new);
    h.step();
    advance_clock(&mut h, 1.5);
    // (The tip, not the Status Bar's hint of the same command.)
    let tips = h.query_all_by_label_contains("New module").map(|n| n.accesskit_node());
    let tip = (tips.map(|n| n.label().or(n.value()).unwrap_or_default()))
        .find(|t| !t.contains(": New module"))
        .unwrap_or_default();
    assert!(tip.starts_with("New module ("), "named, with its key: {tip}");
    // Save (disabled without a module): its tip too, with its key.
    let save = tool(&h, "Save").rect().center();
    h.hover_at(save);
    h.step();
    advance_clock(&mut h, 1.5);
    let tip = h.get_by_label_contains("Save module").accesskit_node();
    let tip = tip.label().or(tip.value()).unwrap_or_default();
    assert!(tip.starts_with("Save module ("), "named, with its key: {tip}");

    // Options › General: every section, and no Toolbar buttons among them.
    h.hover_at(egui::pos2(5.0, 790.0));
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    settle(&mut h);
    h.get_by_label("General").click();
    settle(&mut h);
    // (The section's, not the Welcome page's chapter link.)
    let link = egui::accesskit::Role::Link;
    assert!(h.get_all_by_label("Troubleshooting").any(|n| n.accesskit_node().role() != link));
    for gone in ["Toolbar buttons", "Editors' toolbar buttons", "Icons and text", "Icons only"] {
        assert!(h.query_by_label_contains(gone).is_none(), "{gone} is retired");
    }
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let toolbar = |n: &egui_kittest::Node<'_>| {
        let v = n.accesskit_node().value().unwrap_or_default();
        v.contains("Icons")
    };
    assert!(h.query_all(combo).find(toolbar).is_none(), "no Icons and text dropdown");
}

/// Options › Appearance › Theme: the window's theme follows the
/// setting, both ways; in the Options window it changes on OK, and
/// Cancel leaves it as it was.
#[test]
fn the_theme_is_set_in_options() {
    use mg_uikit::{Theme, Tokens};
    let mut h = window_harness(app_with(Vec::new()));
    h.run();
    assert_eq!(h.ctx.theme(), egui::Theme::Dark);
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Dark), "the suite's theme, not egui's");
    // Both ways, as the window runs: the theme's colors and the panels'.
    for (light, theme) in [(true, Theme::Light), (false, Theme::Dark), (true, Theme::Light)] {
        h.state_mut().settings.light_theme = light;
        h.run();
        assert_eq!(h.ctx.theme(), theme.egui());
        assert_eq!(mg_uikit::applied(&h.ctx), Some(theme));
        let t = mg_uikit::tokens(&h.ctx);
        assert_eq!(t, if light { Tokens::LIGHT } else { Tokens::DARK });
        assert_eq!(h.ctx.global_style().visuals.panel_fill, t.panel);
        assert_eq!(h.ctx.global_style().spacing.interact_size.y, mg_uikit::metrics::CONTROL_HEIGHT);
    }
    // In the Options window, as Interface size beside it: ticked, the
    // theme changes on OK, not before; unticked and cancelled, it stays.
    let options = |h: &mut Harness<'_, Moonglow>, theme: &str| {
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        settle(h);
        h.get_by_label("General").click();
        settle(h);
        choose_theme(h, theme);
    };
    h.state_mut().settings.light_theme = false;
    h.run();
    options(&mut h, "Light");
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Dark), "not as it is ticked");
    assert!(!h.state().settings.light_theme);
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().settings.light_theme, "on OK");
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Light));
    options(&mut h, "Dark");
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().settings.light_theme, "Cancel keeps it");
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Light));
}

/// The editors' headers' icon buttons, as ShadowM asked for them (once
/// Options' "Toolbar buttons: Icons only", retired in M4's U23): the
/// script editor's Used By an icon, named for a screen reader, with the
/// tip saying what it does; the conversation editor's toggles named and
/// said to be on or off; each header as wide whatever an old settings
/// file says of the setting.
/// `settings` as read from a file of before M4's U23 that also says
/// `toolbar_icons_only: on` (the field retired): read whole, nothing
/// left unread.
fn with_old_toolbar_field(settings: &mg_ui::Settings, on: bool) -> mg_ui::Settings {
    let text = settings.saved_text();
    let old = text.replacen('(', &format!("(toolbar_icons_only:{on},"), 1);
    let (read, unread) = mg_ui::Settings::read_fields(&old).expect("an old file reads");
    assert!(unread.is_empty(), "{unread:?}");
    read
}

#[test]
fn the_editors_headers_show_named_icons() {
    let dir = mg_testkit::scratch_dir("ui-editor-icons-only");
    let path = sample_module(&dir);
    let script = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(script, b"void main() { }\n".to_vec());
    m.set_gff(ResKey::parse("talk", ResType::DLG).unwrap(), &mg_module::dialog::new_dialog())
        .unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1600.0, 800.0);
    h.run();
    // (The buttons' widths together: a toolbar wraps.)
    let width = |h: &Harness<'_, Moonglow>, names: &[&str]| -> f32 {
        // (The editor's, after the module tree's: both have an Expand All.)
        names.iter().map(|n| h.get_all_by_label(n).last().unwrap().rect().width()).sum()
    };
    let scripts = ["Save As…", "Print…", "Open…", "Find…", "Replace…", "Definition", "Used By"];
    let lines = ["Add", "Copy", "Cut", "Paste", "Paste As Link", "Expand All", "Scripts"];
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(script)));
    h.run_steps(3);
    let words = width(&h, &scripts);
    // (An old file with the setting on: read into the window, nothing
    // moves.)
    h.state_mut().settings = with_old_toolbar_field(&h.state().settings, true);
    h.run_steps(3);
    let glyphs = width(&h, &scripts);
    assert_eq!(glyphs, words, "the script's header as it was");
    // (Each an icon button, named by its words, its icon drawn.)
    let used_by = h.get_by_label("Used By").rect();
    assert!(used_by.width() <= mg_uikit::metrics::ICON_BUTTON + 0.5, "{used_by:?}");
    assert!(icon_drawn(&h, mg_uikit::Icon::UsedBy, used_by), "Used By's icon");
    h.get_by_label("Used By").hover();
    h.step();
    advance_clock(&mut h, 1.5);
    h.get_by_label("Where the module runs or includes this script");
    h.hover_at(egui::pos2(5.0, 790.0));
    h.run_steps(3);
    let tab = h.state().dock.find_tab(&Tab::Script(script)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    let talk = ResKey::parse("talk", ResType::DLG).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(talk)));
    h.run_steps(3);
    let words = width(&h, &lines);
    h.state_mut().settings = with_old_toolbar_field(&h.state().settings, false);
    h.run_steps(3);
    let glyphs = width(&h, &lines);
    assert_eq!(glyphs, words, "the conversation's header as it was");
    // The toggles still toggle, said to be on or off.
    h.get_by_label("Comments").click();
    h.run_steps(2);
    let toggled = h.get_by_label("Comments").accesskit_node().toggled();
    assert_eq!(toggled, Some(egui::accesskit::Toggled::True));
}

/// The log takes the arrow keys only from a click of its own: a click on
/// a window lying over it is the window's (the log took the keys from
/// any click inside its pane, a window's over it too).
#[test]
fn the_log_takes_the_keys_only_from_its_own_clicks() {
    let dir = mg_testkit::scratch_dir("ui-log-keys-under-a-window");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1000.0, 700.0);
    settle(&mut h);
    let keys = |h: &Harness<'_, Moonglow>| mg_ui::palette_view::keys_are_the_logs(&h.ctx);
    // The log's line saying the module opened: where the log is.
    let line = h.get_all_by_label_contains("Opened").last().expect("the log's line").rect();
    // A window over it: the manual's, as tall as the screen has room for.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Manual));
    settle(&mut h);
    let over = egui::pos2(500.0, line.center().y);
    let window = h.ctx.layer_id_at(over).expect("a layer");
    assert_ne!(window, egui::LayerId::background(), "the window lies over the log there");
    click_pos(&h, over);
    settle(&mut h);
    assert!(!keys(&h), "a click on the window is the window's");
    // On the log itself, beside the window: the log's.
    let beside = egui::pos2(line.left() + 4.0, line.center().y);
    assert_eq!(h.ctx.layer_id_at(beside), Some(egui::LayerId::background()), "the log there");
    click_pos(&h, beside);
    settle(&mut h);
    assert!(keys(&h), "a click on the log gives it the keys");
}

/// The theme's chevrons and rows in the running window, in the dark
/// theme and the light: a combo box's chevron (`text-2`, a stroke, not
/// egui's filled triangle), a tree header's (`text-3`), and a list's row
/// under the pointer filled `hover-row` on its own 22 points.
#[test]
fn the_theme_s_chevrons_and_row_hover_are_drawn() {
    let dir = mg_testkit::scratch_dir("ui-theme-chevrons");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1100.0, 800.0);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    settle(&mut h);
    // A chevron: three points, open, stroked in `color`, inside `rect`.
    let chevrons = |h: &Harness<'_, Moonglow>, rect: egui::Rect, color: egui::Color32| {
        drawn(h)
            .iter()
            .filter(|s| match s {
                egui::Shape::Path(p) => {
                    p.points.len() == 3
                        && !p.closed
                        && p.stroke.color == egui::epaint::ColorMode::Solid(color)
                        && p.points.iter().all(|q| rect.contains(*q))
                }
                _ => false,
            })
            .count()
    };
    // egui's triangle: three points, closed and filled.
    let triangles = |h: &Harness<'_, Moonglow>, rect: egui::Rect| {
        drawn(h)
            .iter()
            .filter(|s| match s {
                egui::Shape::Path(p) => {
                    p.points.len() == 3 && p.closed && p.points.iter().all(|q| rect.contains(*q))
                }
                _ => false,
            })
            .count()
    };
    for light in [false, true] {
        h.state_mut().settings.light_theme = light;
        settle(&mut h);
        let t = mg_uikit::tokens(&h.ctx);
        assert_eq!(t, if light { mg_uikit::Tokens::LIGHT } else { mg_uikit::Tokens::DARK });
        // The module tree's group headers.
        let header = h.get_by_label_contains("Scripts (").rect();
        let arrow = header.expand2(egui::vec2(24.0, 0.0));
        h.hover_at(egui::pos2(header.right() + 200.0, header.top() - 200.0));
        settle(&mut h);
        assert!(chevrons(&h, arrow, t.text_3) >= 1, "a tree header's chevron ({light})");
        assert_eq!(triangles(&h, arrow), 0, "no triangle by a header ({light})");
        // A combo box's: Options › General's Interface size.
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        settle(&mut h);
        h.get_by_label("General").click();
        settle(&mut h);
        let combo = h.get_by_value("100%").rect();
        assert!(chevrons(&h, combo, t.text_2) >= 1, "a combo box's chevron ({light})");
        assert_eq!(triangles(&h, combo), 0, "no triangle in a combo box ({light})");
        // A list's row under the pointer: the Options' pages.
        // (The page's row, not the Area page's words in General.)
        let page = || egui_kittest::kittest::by().role(egui::accesskit::Role::Button).label("Area");
        let row = h.get(page()).rect();
        h.hover_at(row.center());
        settle(&mut h);
        let row = h.get(page()).rect();
        assert_eq!(row.height(), mg_uikit::metrics::ROW_HEIGHT);
        let fills: Vec<egui::Rect> = drawn(&h)
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(r) if r.fill == t.hover_row => Some(r.rect),
                _ => None,
            })
            .collect();
        assert!(
            fills.iter().any(|f| f.y_range() == row.y_range() && f.contains(row.center())),
            "the row lit on its own 22 points ({light}): {fills:?} for {row:?}"
        );
        h.get_all_by_label("Cancel").last().unwrap().click();
        settle(&mut h);
    }
}

/// Each Options page keeps its own place in its scroll: the Area page
/// scrolled down to its Editing section, General opens at its top (its
/// Editors heading in sight under the page's top), and Area comes back
/// where it was left.
#[test]
fn each_options_page_keeps_its_own_scroll() {
    use mg_ui::OptionsPage as P;
    let mut h = harness(app_with(Vec::new()), 1100.0, 700.0);
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    settle(&mut h);
    let page = |h: &mut Harness<'_, Moonglow>, p: P| {
        h.state_mut().options.as_mut().unwrap().page = p;
        settle(h);
    };
    page(&mut h, P::Area);
    // (The page list's first row stands at the pages' top.)
    let top = h.get_by_label("Folders").rect().top();
    h.get_by_label("Editing").scroll_to_me();
    settle(&mut h);
    let editing = h.get_by_label("Editing").rect().top();
    page(&mut h, P::General);
    let editors = h.get_by_label("Editors").rect();
    assert!(editors.top() >= top - 4.0, "General at its top: {editors:?}, the list's top {top}");
    page(&mut h, P::Area);
    let back = h.get_by_label("Editing").rect().top();
    assert!((back - editing).abs() < 2.0, "Area where it was left: {back} against {editing}");
}

/// Options › Keyboard: the list of commands takes the page's room, its
/// buttons at the page's foot, in a tall window as in a short one, and
/// with the list narrowed to a few commands (it was 350 points high, its
/// buttons under it and the rest of a tall page empty). It takes the
/// page's width too, its Reset column at the right edge, a command's name
/// too long for the room cut short (the list was as wide as its rows: a
/// third of a wide page empty, or wider than a narrow one, which then
/// scrolled sideways).
#[test]
fn the_keyboard_list_fills_the_page_down_to_its_buttons() {
    for (wide, high) in [(1100.0, 1300.0), (950.0, 740.0), (1600.0, 900.0), (1100.0, 520.0)] {
        let mut h = harness(app_with(Vec::new()), wide, high);
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        settle(&mut h);
        let long = "A plugin's command with a name much longer than any of the window's own";
        let draft = h.state_mut().options.as_mut().unwrap();
        draft.plugin_commands.push(("plugin.long".into(), long.into()));
        h.get_by_label("Keyboard").click();
        settle(&mut h);
        let reset = h.get_by_label("Reset All").rect();
        let foot = h.get_by_label("Folders").rect().top();
        // (The Options window, which holds the buttons.)
        let window =
            |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Window;
        let whole = h
            .query_all(egui_kittest::kittest::by())
            .filter(window)
            .map(|n| n.rect())
            .filter(|r| r.contains_rect(reset))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the Options window");
        let bottom = whole.bottom();
        // (Right of the first row's Reset: the page's margin and the
        // list's scroll bar alone.)
        let row_reset = h.get_all_by_label("Reset").next().expect("a row's Reset").rect();
        let right = whole.right() - row_reset.right();
        assert!(
            (0.0..48.0).contains(&right),
            "the Reset column at the right edge ({wide} by {high}): {row_reset:?} in {whole:?}"
        );
        if high > 600.0 {
            // (Under them, the page's margin and the window's edge alone.)
            let gap = bottom - reset.bottom();
            assert!(gap < 40.0, "Reset All at the foot ({high}): {reset:?}, the window's {bottom}");
            type_into_hint(&mut h, "Find a command", "manual");
            settle(&mut h);
            let narrowed = h.get_by_label("Reset All").rect();
            assert!(
                (narrowed.top() - reset.top()).abs() < 2.0,
                "Reset All kept at the foot, the list narrowed ({high}): {narrowed:?}"
            );
        } else {
            // A short window: some of the list, and the page scrolls to
            // the buttons.
            h.get_by_label("Reset All").scroll_to_me();
            settle(&mut h);
            let seen = h.get_by_label("Reset All").rect();
            assert!(seen.bottom() < high && seen.top() > foot, "Reset All in sight: {seen:?}");
        }
    }
}
