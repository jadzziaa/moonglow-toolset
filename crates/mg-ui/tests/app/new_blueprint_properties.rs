//! Options › General › Open a new blueprint's Properties: the wizards'
//! Launch Properties boxes start from it, the box still deciding for its
//! run; Edit Copy and Add to Palette open one window as before; an import,
//! a plugin and Copy and Paste open none.

use crate::common::*;
use crate::modules::drop_files;
use mg_module::palette::BlueprintKind;

/// The palette's New… (the Right Dock's, rightmost of those so named).
fn palette_new(h: &mut Harness<'_, Moonglow>) {
    let new = (h.get_all_by_label("New…"))
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("the palette's New…");
    new.click();
    settle(h);
}

/// The store palette's New…, the Store Wizard's Merchants category and
/// Finish, with the setting `on`: the wizard's box starts as the setting
/// says, and the new store's Properties open where it is checked.
#[test]
fn the_palette_s_new_follows_the_setting() {
    for on in [false, true] {
        let name = if on { "new-bp-props-on" } else { "new-bp-props-off" };
        let Some(mut h) = game_harness(name) else { return };
        {
            let app = h.state_mut();
            app.settings.open_new_blueprints = on;
            show_palette(app);
            app.palette.kind = BlueprintKind::Store;
            app.palette.tiles = false;
        }
        settle(&mut h);
        palette_new(&mut h);
        let w = h.state().blueprint_wizard.as_ref().expect("the Store Wizard");
        assert_eq!(w.kind, BlueprintKind::Store);
        assert_eq!(w.launch, on, "its box starts as the setting says");
        h.get_by_label("Merchants").click();
        h.run();
        h.get_by_label("Next >").click();
        h.run();
        let shown = h.get_by_label("Launch Properties Dialog").accesskit_node().toggled();
        assert_eq!(shown == Some(egui::accesskit::Toggled::True), on, "shown so");
        h.get_by_label("Finish").click();
        settle(&mut h);
        let key = ResKey::parse("merchants001", ResType::UTM).unwrap();
        assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "made");
        let expected = if on { vec![key] } else { Vec::new() };
        assert_eq!(opened(&h), expected, "one window, where the setting is on");
    }
}

/// The box still decides for its run: unchecked on the last page with
/// the setting on, the new blueprint's Properties don't open.
#[test]
fn the_wizard_s_box_decides_for_its_run() {
    let Some(mut h) = game_harness("new-bp-props-unchecked") else { return };
    {
        let app = h.state_mut();
        app.settings.open_new_blueprints = true;
        show_palette(app);
        app.palette.kind = BlueprintKind::Store;
        app.palette.tiles = false;
    }
    settle(&mut h);
    palette_new(&mut h);
    h.get_by_label("Merchants").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.get_by_label("Launch Properties Dialog").click();
    h.run();
    assert!(!h.state().blueprint_wizard.as_ref().unwrap().launch);
    h.get_by_label("Finish").click();
    settle(&mut h);
    let key = ResKey::parse("merchants001", ResType::UTM).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "made");
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_none(), "not opened");
    assert!(h.state().settings.open_new_blueprints, "the setting left as it was");
}

/// Wizards › Creature Wizard… and the creature palette's New… start the
/// Creature Wizard's Launch Creature Properties from the setting.
#[test]
fn the_creature_wizard_s_box_follows_the_setting() {
    let Some(mut h) = game_harness("new-bp-props-creature") else { return };
    for on in [false, true] {
        h.state_mut().settings.open_new_blueprints = on;
        menu_command(&mut h, "Wizards", "Creature Wizard…");
        settle(&mut h);
        let w = h.state().creature_wizard.as_ref().expect("the Creature Wizard");
        assert_eq!(w.launch, on, "from the menu, setting {on}");
        h.state_mut().creature_wizard = None;
        {
            let app = h.state_mut();
            show_palette(app);
            app.palette.kind = BlueprintKind::Creature;
            app.palette.tiles = false;
        }
        settle(&mut h);
        palette_new(&mut h);
        let w = h.state().creature_wizard.as_ref().expect("the Creature Wizard");
        assert_eq!(w.launch, on, "from the palette, setting {on}");
        h.state_mut().creature_wizard = None;
        settle(&mut h);
    }
}

/// The blueprints whose Properties are open, a tab each.
pub(crate) fn opened(h: &Harness<'_, Moonglow>) -> Vec<ResKey> {
    (h.state().dock.iter_all_tabs())
        .filter_map(|(_, t)| match t {
            Tab::Blueprint(k) => Some(*k),
            _ => None,
        })
        .collect()
}

/// Edit Copy with the setting on: its Properties open once, and Cancel
/// and Escape still leave no copy and no window.
#[test]
fn edit_copy_opens_once_and_cancel_leaves_no_copy() {
    let Some(mut h) = game_harness("new-bp-props-edit-copy") else { return };
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    {
        let app = h.state_mut();
        app.settings.open_new_blueprints = true;
        show_palette(app);
        app.palette.kind = BlueprintKind::Waypoint;
        app.palette.tiles = false;
    }
    settle(&mut h);
    for escape in [false, true] {
        h.state_mut().palette.custom = false;
        h.state_mut().palette.filter = "nw_wp_tavern".into();
        settle(&mut h);
        palette_row(&h, &tavern).click_secondary();
        settle(&mut h);
        h.get_by_label("Edit Copy…").click();
        settle(&mut h);
        let resref = h.state().copy_as.as_ref().expect("the Copy window").resref.clone();
        let key = ResKey::parse(&resref, ResType::UTW).unwrap();
        h.get_by_label("Create Copy").click();
        settle(&mut h);
        assert_eq!(opened(&h), [key], "one window");
        match escape {
            true => h.key_press(egui::Key::Escape),
            false => h.get_by_label("Cancel").click(),
        }
        settle(&mut h);
        assert!(opened(&h).is_empty(), "closed, and not opened again");
        assert!(!h.state().ws.as_ref().unwrap().module.contains(&key), "no copy left");
    }
}

/// The Sound Wizard's box is checked with the setting off too, and its
/// Finish opens the sound's Properties; unchecked, it opens none.
#[test]
fn the_sound_wizard_launches_unless_unchecked() {
    for (on, untick) in [(false, false), (false, true), (true, false), (true, true)] {
        let Some(mut h) = game_harness(&format!("new-bp-props-sound-{on}-{untick}")) else {
            return;
        };
        h.state_mut().settings.open_new_blueprints = on;
        show_palette(h.state_mut());
        h.state_mut().palette.kind = BlueprintKind::Sound;
        h.state_mut().palette.tiles = false;
        settle(&mut h);
        palette_new(&mut h);
        h.get_by_label("Civilization").click();
        settle(&mut h);
        h.get_by_label("Next >").click();
        settle(&mut h);
        h.get_by_label("Seamlessly looping").click();
        settle(&mut h);
        h.get_by_label("Next >").click();
        settle(&mut h);
        h.get_by_label("Positional").click();
        settle(&mut h);
        h.get_by_label("Next >").click();
        settle(&mut h);
        let fire = ResRef::from_str("al_cv_firecamp1").unwrap();
        h.state_mut().blueprint_wizard.as_mut().unwrap().sounds = vec![fire];
        settle(&mut h);
        h.get_by_label("Next >").click();
        settle(&mut h);
        assert!(h.state().blueprint_wizard.as_ref().unwrap().launch, "checked, setting {on}");
        if untick {
            h.get_by_label("Launch Properties Dialog").click();
            settle(&mut h);
        }
        h.get_by_label("Finish").click();
        settle(&mut h);
        let key = ResKey::parse("civilization001", ResType::UTS).unwrap();
        assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "made");
        let expected = if untick { Vec::new() } else { vec![key] };
        assert_eq!(opened(&h), expected, "setting {on}, unticked {untick}");
    }
}

/// The Creature Wizard through to Finish: Properties with the setting on,
/// none with it off or the box unchecked.
#[test]
fn the_creature_wizard_s_finish_follows_its_box() {
    for (on, untick) in [(false, false), (true, false), (true, true)] {
        let root = mg_testkit::corpus!();
        let dir = mg_testkit::scratch_dir(&format!("ui-new-bp-creature-{on}-{untick}"));
        let path = sample_module(&dir);
        let mut app = game_app(&root, None);
        app.settings.open_new_blueprints = on;
        app.open_module(&path);
        let mut h = harness(app, 1000.0, 900.0);
        settle(&mut h);
        menu_command(&mut h, "Wizards", "Creature Wizard…");
        settle(&mut h);
        let next = |h: &mut Harness<'_, Moonglow>| {
            h.get_by_label("Next >").click();
            settle(h);
        };
        next(&mut h);
        h.get_by_label("Human").click();
        settle(&mut h);
        for _ in 0..4 {
            next(&mut h);
        }
        h.state_mut().creature_wizard.as_mut().unwrap().first_name = "Hent".into();
        settle(&mut h);
        next(&mut h);
        h.get_by_label("Tutorial").click();
        settle(&mut h);
        next(&mut h);
        next(&mut h);
        let label = "Launch Creature Properties";
        let toggled = h.get_by_label(label).accesskit_node().toggled();
        assert_eq!(toggled == Some(egui::accesskit::Toggled::True), on, "shown as the setting");
        if untick {
            h.get_by_label(label).click();
            settle(&mut h);
        }
        h.query_all_by_label("Finish")
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .unwrap()
            .click();
        settle(&mut h);
        let key = ResKey::parse("hent", ResType::UTC).unwrap();
        assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "made");
        let expected = if on && !untick { vec![key] } else { Vec::new() };
        assert_eq!(opened(&h), expected, "setting {on}, unticked {untick}");
    }
}

/// With the setting on, an import of one new blueprint opens nothing: it
/// isn't freshly made.
#[test]
fn an_import_opens_nothing() {
    let dir = mg_testkit::scratch_dir("ui-new-bp-import");
    let path = sample_module(&dir);
    let file = dir.join("guard.utc");
    std::fs::write(&file, Gff::new(*b"UTC ").to_bytes().unwrap()).unwrap();
    let dialogs = NoDialogs { open_many: vec![vec![file]], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.open_new_blueprints = true;
    app.open_module(&path);
    let mut h = harness(app, 1000.0, 800.0);
    settle(&mut h);
    menu_command(&mut h, "File", "Import Files…");
    settle(&mut h);
    h.get_by_label("Import").click();
    settle(&mut h);
    let key = ResKey::parse("guard", ResType::UTC).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "imported");
    assert_eq!(opened(&h), []);
}

/// With the setting on, a plugin's run that writes a blueprint opens
/// nothing.
#[test]
fn a_plugin_s_new_blueprint_opens_nothing() {
    let Some((mut h, _)) = plugin_harness("ui-new-bp-plugin", false) else { return };
    h.state_mut().settings.open_new_blueprints = true;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Plugins));
    h.state_mut().plugins.console = concat!(
        "ctx.edit:write_bytes(\"made.utc\", ctx.module:bytes(\"guard.utc\"))\n",
        "return 1"
    )
    .into();
    settle(&mut h);
    let before = opened(&h);
    h.get_by_label("Console").scroll_to_me();
    h.run();
    h.get_by_label("Console").click();
    h.run();
    h.get_by_label("Run").scroll_to_me();
    h.run();
    h.get_by_label("Run").click();
    settle(&mut h);
    let key = ResKey::parse("made", ResType::UTC).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "written");
    assert_eq!(opened(&h), before);
}

/// Copy and Paste with a palette blueprint chosen, the setting on: the
/// menu's Copy ResRef and Copy Tag copy text, and Ctrl+C then Ctrl+V over
/// the palette and over the area in front make no resource and open no
/// Properties.
#[test]
fn copy_and_paste_with_a_palette_blueprint_make_none() {
    let Some((mut h, area)) = area_harness("new-bp-props-paste") else { return };
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    {
        let app = h.state_mut();
        app.settings.open_new_blueprints = true;
        show_palette(app);
        app.palette.kind = BlueprintKind::Waypoint;
        app.palette.tiles = false;
        app.palette.filter = "nw_wp_tavern".into();
    }
    settle(&mut h);
    let keys = |h: &Harness<'_, Moonglow>| -> Vec<ResKey> {
        let ws = h.state().ws.as_ref().unwrap();
        let mut keys: Vec<ResKey> = ws.module.keys().copied().collect();
        keys.sort_by_key(ToString::to_string);
        keys
    };
    let before = keys(&h);
    for item in ["Copy ResRef", "Copy Tag"] {
        palette_row(&h, &tavern).click_secondary();
        settle(&mut h);
        open_submenu(&mut h, "Copy");
        h.get_by_label(item).click();
        settle(&mut h);
        assert_eq!((keys(&h), opened(&h)), (before.clone(), Vec::new()), "{item}");
    }
    palette_row(&h, &tavern).click();
    settle(&mut h);
    let chosen = ResKey::parse("nw_wp_tavern", ResType::UTW).unwrap();
    assert_eq!(h.state().palette.selected, Some(chosen), "chosen");
    let row = palette_row(&h, &tavern).rect().center();
    let view = screen(&h, area, glam::Vec3::new(20.0, 20.0, 0.0));
    for at in [row, view] {
        h.hover_at(at);
        h.run_steps(2);
        for (event, key) in [
            (egui::Event::Copy, egui::Key::C),
            (egui::Event::Paste("nw_wp_tavern".into()), egui::Key::V),
        ] {
            h.event(event);
            h.run_steps(2);
            h.key_press_modifiers(egui::Modifiers::COMMAND, key);
            h.run_steps(3);
        }
        assert_eq!((keys(&h), opened(&h)), (before.clone(), Vec::new()), "over {at:?}");
        assert!(h.state().copy_as.is_none() && h.state().blueprint_wizard.is_none());
    }
}

/// `guard.utc`, a new blueprint, in a folder of its own.
fn guard_folder(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let folder = dir.join("guards");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("guard.utc");
    std::fs::write(&file, Gff::new(*b"UTC ").to_bytes().unwrap()).unwrap();
    (folder, file)
}

/// An archive holding `guard.utc`.
fn guard_archive(dir: &std::path::Path) -> std::path::PathBuf {
    let mut w = mg_erf::ErfWriter::new(*b"ERF ");
    let data = Gff::new(*b"UTC ").to_bytes().unwrap();
    w.add(ResRef::from_str("guard").unwrap(), ResType::UTC, data).unwrap();
    let erf = dir.join("guard.erf");
    std::fs::write(&erf, w.to_bytes().unwrap()).unwrap();
    erf
}

/// The sample module open with the setting on, dialogs answered by
/// `dialogs`.
fn with_setting(module: &std::path::Path, dialogs: NoDialogs) -> Harness<'static, Moonglow> {
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.open_new_blueprints = true;
    app.open_module(module);
    let mut h = harness(app, 1000.0, 800.0);
    settle(&mut h);
    h
}

/// The Import Resources window's Import: `guard.utc` in, and nothing open.
fn imported_opens_nothing(h: &mut Harness<'_, Moonglow>, route: &str) {
    assert!(h.state().import.is_some(), "{route}: Import Resources");
    h.get_by_label("Import").click();
    settle(h);
    let key = ResKey::parse("guard", ResType::UTC).unwrap();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "{route}: imported");
    assert_eq!(opened(h), [], "{route}");
    assert!(h.state().blueprint_wizard.is_none() && h.state().creature_wizard.is_none());
}

#[test]
fn every_import_command_opens_nothing() {
    for item in ["Import…", "Import Folder…"] {
        let dir = mg_testkit::scratch_dir(&format!(
            "ui-new-bp-import-{}",
            if item == "Import…" { "archive" } else { "folder" }
        ));
        let path = sample_module(&dir);
        let dialogs = NoDialogs {
            open: vec![guard_archive(&dir)],
            folders: vec![guard_folder(&dir).0],
            ..Default::default()
        };
        let mut h = with_setting(&path, dialogs);
        menu_command(&mut h, "File", item);
        settle(&mut h);
        imported_opens_nothing(&mut h, item);
    }
}

/// Dropped onto the window: a file, a folder, a file and a folder, an
/// archive alone, and a module's folder.
#[test]
fn a_dropped_import_opens_nothing() {
    for route in ["file", "folder", "both", "archive", "module"] {
        let dir = mg_testkit::scratch_dir(&format!("ui-new-bp-drop-{route}"));
        let path = sample_module(&dir);
        let (folder, file) = guard_folder(&dir);
        let paths = match route {
            "file" => vec![file],
            "folder" => vec![folder],
            "both" => {
                let other = dir.join("other.utp");
                std::fs::write(&other, Gff::new(*b"UTP ").to_bytes().unwrap()).unwrap();
                vec![folder, other]
            }
            "archive" => vec![guard_archive(&dir)],
            _ => {
                let mut other = Module::open(&path).unwrap();
                let key = ResKey::parse("guard", ResType::UTC).unwrap();
                other.set(key, std::fs::read(&file).unwrap());
                let module = dir.join("module");
                other.save_as(&ModuleLocation::Folder(module.clone())).unwrap();
                vec![module]
            }
        };
        let mut h = with_setting(&path, NoDialogs::default());
        drop_files(&mut h, &paths);
        imported_opens_nothing(&mut h, route);
    }
}

/// The sample as a project whose area `start` is protected.
fn protected_project(name: &str) -> std::path::PathBuf {
    project_folder(name, &[("moonglow.toml", "[claims]\nprotected = [\"start\"]\n")])
}

/// An import held for the Protected Area window and confirmed: its new
/// blueprint comes with the area, and opens nothing.
#[test]
fn an_import_confirmed_for_a_protected_area_opens_nothing() {
    let dir = protected_project("ui-new-bp-import-protected");
    let files = mg_testkit::scratch_dir("ui-new-bp-import-protected-in");
    let file = guard_folder(&files).1;
    let area = files.join("start.are");
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tag", mg_gff::Value::String(b"NEW_TAG".to_vec()));
    std::fs::write(&area, are.to_bytes().unwrap()).unwrap();
    let dialogs = NoDialogs { open_many: vec![vec![file, area]], ..Default::default() };
    let mut h = with_setting(&dir, dialogs);
    menu_command(&mut h, "File", "Import Files…");
    settle(&mut h);
    for (_, on) in &mut h.state_mut().import.as_mut().unwrap().overwrites {
        *on = true;
    }
    settle(&mut h);
    h.get_by_label("Import").click();
    settle(&mut h);
    let key = ResKey::parse("guard", ResType::UTC).unwrap();
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&key), "held for the window");
    h.get_by_label("Change It Anyway").click();
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "imported");
    assert_eq!(opened(&h), []);
}

/// A plugin's run held for the Protected Area window and confirmed
/// (`finish_plugin_apply`): its new blueprint opens nothing.
#[test]
fn a_plugin_s_run_confirmed_for_a_protected_area_opens_nothing() {
    let dir = protected_project("ui-new-bp-plugin-protected");
    let mut guard = Module::open(&dir).unwrap();
    let data = Gff::new(*b"UTC ").to_bytes().unwrap();
    guard.set(ResKey::parse("guard", ResType::UTC).unwrap(), data);
    guard.save().unwrap();
    let mut h = with_setting(&dir, NoDialogs::default());
    h.state_mut().plugins.console = concat!(
        "ctx.edit:set(\"start.are\", \"Tag\", \"BY_PLUGIN\")\n",
        "ctx.edit:write_bytes(\"made.utc\", ctx.module:bytes(\"guard.utc\"))\n",
    )
    .into();
    h.state_mut().run_console();
    settle(&mut h);
    let key = ResKey::parse("made", ResType::UTC).unwrap();
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&key), "held for the window");
    h.get_by_label("Change It Anyway").click();
    settle(&mut h);
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key), "written");
    assert_eq!(opened(&h), []);
}

/// File › Import › a plugin's importer that writes a new blueprint opens
/// nothing.
#[test]
fn a_plugin_s_importer_opens_nothing() {
    let dir = mg_testkit::scratch_dir("ui-new-bp-importer");
    let plugin = dir.join("plugins/guards");
    std::fs::create_dir_all(&plugin).unwrap();
    std::fs::write(
        plugin.join("plugin.cfg"),
        concat!(
            "[plugin]\nid = \"test.guards\"\nname = \"Guards\"\nversion = \"1.0.0\"\n",
            "api = \"0.6\"\nlicense = \"GPL-3.0-or-later\"\ndescription = \"A guard.\"\n",
            "author = \"Test\"\n\n[importer]\nid = \"guard\"\ntitle = \"Guard from File…\"\n",
            "hint = \"The file as a creature\"\nextensions = \"gff\"\n",
        ),
    )
    .unwrap();
    std::fs::write(
        plugin.join("main.luau"),
        concat!(
            "local mg = require(\"@moonglow\")\n",
            "mg.importer(\"guard\", function(ctx, file)\n",
            "    ctx.edit:write_bytes(\"made.utc\", file.bytes)\n",
            "end)\n",
        ),
    )
    .unwrap();
    let file = dir.join("made.gff");
    std::fs::write(&file, Gff::new(*b"UTC ").to_bytes().unwrap()).unwrap();
    let path = sample_module(&dir);
    let mut h = with_setting(&path, NoDialogs { open: vec![file], ..Default::default() });
    let app = h.state_mut();
    app.plugin_dir = Some(dir.join("plugins"));
    app.load_plugins();
    app.enable_plugin("test.guards", true);
    settle(&mut h);
    h.get_by_label("File").click();
    h.run();
    h.get_by_label("Import").click();
    h.run();
    h.get_by_label("Guard from File…").click();
    settle(&mut h);
    let key = ResKey::parse("made", ResType::UTC).unwrap();
    let app = h.state();
    assert!(app.ws.as_ref().unwrap().module.contains(&key), "{:?}", app.log.entries);
    assert_eq!(opened(&h), []);
}
