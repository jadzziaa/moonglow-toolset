//! Plugins: installed and project plugins, their commands, events,
//! checks and settings.

use crate::common::*;

/// API 0.4: a plugin's command for waypoints is in the area view's menu on
/// them, above Variables and Properties, and runs on every object
/// selected; with nothing selected, the area's commands are there. Its
/// edits are one undoable step. The menu is drawn to a picture.
#[test]
fn a_plugin_s_command_runs_on_the_objects_selected_in_the_area() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("plugin-menu") else { return };
    let git = ResKey::new(area, ResType::GIT);
    h.state_mut().plugin_dir = Some(example_plugins());
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("example.set-local", true);
    h.run_steps(2);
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
    // Both waypoints selected; the menu opened on the first keeps both.
    let both = vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    h.state_mut().area_views.get_mut(&area).unwrap().selection = both.clone();
    right_click(&mut h, Vec3::new(20.0, 20.0, 0.9));
    assert_eq!(h.state().area_views[&area].selection, both);
    let command = h.get_by_label("Set Local Variable…").rect();
    let properties = h.get_all_by_label("Properties").last().unwrap().rect();
    assert!(command.bottom() <= properties.top(), "{command:?} {properties:?}");
    assert!(h.query_by_label("Count Objects").is_none(), "that one is for areas");
    if let Some(dir) = shot_dir("ui-area-plugin-menu") {
        let img = h.render().expect("render");
        let picture = dir.join("menu.png");
        img.save(&picture).unwrap();
        eprintln!("the menu: {}", picture.display());
    }
    h.state_mut().plugins.answers.push_back(set_local_answer());
    h.get_by_label("Set Local Variable…").click();
    h.run_steps(3);
    for i in 0..2 {
        let on = Some(("WaypointList", i));
        assert_eq!(variables(&mut h, &git, on), ["role = workbench"], "waypoint {i}");
    }
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Set role"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert!(variables(&mut h, &git, Some(("WaypointList", 1))).is_empty(), "one undo");

    // Nothing selected: the area's command, run on the area.
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    right_click(&mut h, Vec3::new(8.0, 30.0, 0.0));
    assert!(h.query_by_label("Set Local Variable…").is_none());
    h.get_by_label("Count Objects").click();
    h.run_steps(3);
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(
        log.iter().any(|m| m.starts_with("Set local: ") && m.ends_with(": 2 waypoints")),
        "{log:#?}"
    );
}

/// A plugin that says so acts by itself when the module is saved, with
/// the resources the save changed; one that is off does nothing.
#[test]
fn a_plugin_acts_when_the_module_is_saved() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-events", false) else { return };
    h.run();
    let said = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let log = h.state().log.entries.iter().map(|(_, m)| m.clone());
        log.filter(|m| m.contains("module-saved")).collect()
    };
    let save = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::Save);
        h.run_steps(4);
    };
    // Off: a save is only a save.
    save(&mut h);
    assert!(said(&h).is_empty(), "{:?}", said(&h));
    h.state_mut().enable_plugin("example.tag-conventions", true);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    settle(&mut h);
    h.get_by_label("By itself, when the module is saved: saved");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::Plugins]));
    // Nothing changed since the last save: nothing to say.
    save(&mut h);
    assert!(said(&h).is_empty(), "{:?}", said(&h));
    // The guard changes and is saved: the plugin is told which.
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(b"night_guard".to_vec()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Another guard",
        vec![mg_edit::Edit::SetResource { key, data: Some(guard.to_bytes().unwrap()) }],
    )));
    h.run_steps(2);
    save(&mut h);
    assert_eq!(said(&h), ["Tag conventions: module-saved: guard.utc"]);
    assert!(!h.state().busy());
    save(&mut h);
    assert_eq!(said(&h).len(), 1, "once for a change");
    // What a plugin's events were allowed is kept in the settings, by
    // plugin and version, shown in the Plugins tab and forgotten from
    // there, or when the plugin is enabled or disabled. (Another of the
    // plugins installed: this one's are what its events just did.)
    let (id, name) = (h.state().plugins.installed.iter())
        .filter_map(|i| i.plugin.as_ref().ok())
        .map(|p| (p.manifest.id.clone(), format!("{} {}", p.manifest.id, p.manifest.version)))
        .find(|(id, _)| id != "example.tag-conventions")
        .unwrap();
    let grant = |h: &mut Harness<'_, Moonglow>| {
        let other = ("other 1.0.0".to_string(), "q".to_string(), "yes".to_string());
        h.state_mut().settings.plugin_grants =
            vec![(name.clone(), "q".into(), "yes".into()), other];
    };
    grant(&mut h);
    assert_eq!(h.state().plugin_grants(&id), 1);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    h.run_steps(3);
    h.get_by_label("Allowed before, and not asked again: 1").scroll_to_me();
    h.run_steps(2);
    h.get_by_label("Forget").click();
    h.run_steps(3);
    assert_eq!(h.state().plugin_grants(&id), 0);
    assert_eq!(h.state().settings.plugin_grants.len(), 1, "another plugin's stay");
    grant(&mut h);
    h.state_mut().enable_plugin(&id, true);
    assert_eq!(h.state().plugin_grants(&id), 0);
}

/// A plugin that asks before it acts on a save asks once: what it was
/// allowed is kept in the settings, so it is not asked again at the next
/// save nor after a restart, until it is forgotten.
#[test]
fn a_plugin_s_event_asks_once_and_not_after_a_restart() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-asks", false) else { return };
    h.run();
    h.state_mut().enable_plugin("test.asks", true);
    let said = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let log = h.state().log.entries.iter().map(|(_, m)| m.clone());
        log.filter(|m| m.starts_with("Asks: ")).collect()
    };
    let mut n = 0;
    let mut save_changed = |h: &mut Harness<'_, Moonglow>| {
        n += 1;
        let mut guard = Gff::new(*b"UTC ");
        guard.root.set("Tag", mg_gff::Value::String(format!("guard_{n}").into_bytes()));
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
            "A guard",
            vec![mg_edit::Edit::SetResource { key, data: Some(guard.to_bytes().unwrap()) }],
        )));
        h.run_steps(2);
        h.state_mut().actions.push(mg_ui::Action::Save);
        h.run_steps(6);
    };
    // Asked, and answered yes.
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::Yes));
    save_changed(&mut h);
    assert_eq!(said(&h), ["Asks: noted"]);
    assert!(h.state().plugins.answers.is_empty(), "the question was asked");
    // The next save: not asked (there is no answer to give), and done.
    save_changed(&mut h);
    assert_eq!(said(&h).len(), 2, "{:?}", h.state().log.entries);
    assert!(!h.state().busy());
    assert_eq!(h.state().plugin_grants("test.asks"), 1, "kept in the settings");
    // After a restart (what this run holds is gone): still not asked.
    h.state_mut().forget_plugin_session();
    save_changed(&mut h);
    assert_eq!(said(&h), ["Asks: noted"; 3]);
    assert!(!h.state().busy());
    // Forgotten: asked again, and a no this time is a no.
    h.state_mut().forget_plugin_grants("test.asks");
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::No));
    save_changed(&mut h);
    assert_eq!(said(&h).last().unwrap(), "Asks: not noted");
    assert!(h.state().plugins.answers.is_empty());
    assert_eq!(h.state().plugin_grants("test.asks"), 0, "a no is not kept");
}

#[test]
fn a_plugin_is_off_until_enabled_and_its_command_is_one_undoable_step() {
    let Some((mut h, key)) = plugin_harness("ui-plugins", false) else { return };
    h.run();
    // Installed, none enabled: the Plugins menu has only its manager.
    assert_eq!(h.state().plugins.installed.len(), 5);
    assert!(h.state().plugin_commands().is_empty());
    h.get_by_label("Plugins").click();
    h.run();
    assert!(h.query_by_label("Fix Creature Tags").is_none());
    h.get_by_label("Manage Plugins").click();
    h.run();
    // The window says what each adds; enabling one is a tick.
    h.get_by_label_contains("cannot reach your files");
    h.get_by_label_contains(&format!(
        "Plugins are experimental: the plugin API ({})",
        mg_plugin::API
    ));
    h.get_by_label("Command: Fix Creature Tags");
    h.get_by_label("Check: Creature tags are upper case");
    // (The last of the four installed: below the list's fold.)
    h.get_by_label("Tag conventions 1.0.0").scroll_to_me();
    h.run();
    h.get_by_label("Tag conventions 1.0.0").click();
    h.run();
    assert_eq!(h.state().settings.plugins_enabled, ["example.tag-conventions"]);
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::Plugins]));
    h.run();

    // Its commands are in the Plugins menu; one runs as one undoable step.
    h.get_by_label("Plugins").click();
    h.run();
    h.get_by_label("Promote the Guards");
    h.get_by_label("Fix Creature Tags").click();
    h.run();
    assert_eq!(tag_of(&mut h, &key), "GATE_GUARD");
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(log.contains(&"Tag conventions: 1 creature tags changed".to_string()), "{log:#?}");
    assert!(
        log.iter().any(|m| m.contains("Fix Creature Tags changed 1 resource (Edit › Undo")),
        "{log:#?}"
    );
    assert_eq!(
        h.state().ws.as_ref().unwrap().can_undo(),
        Some("Upper-case creature tags"),
        "named by the plugin"
    );
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(tag_of(&mut h, &key), "gate_guard");
    // Run again with nothing to do: it says so, and adds no step.
    h.state_mut().run_plugin_command("example.tag-conventions", "fix-tags");
    h.run();
    h.state_mut().run_plugin_command("example.tag-conventions", "fix-tags");
    h.run();
    assert!(h.state().log.entries.iter().any(|(_, m)| m.contains("changed nothing")));

    // The Command Palette (Quick Open among the commands) finds it, under
    // its plugin's name.
    command_palette(&mut h, "tag conv");
    quick_open_row(&h, "Promote the Guards");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // And it takes a key like any command: listed with the plugins'.
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("Keyboard").click();
    h.run();
    type_into_hint(&mut h, "Find a command", "plugins");
    h.get_by_label("Tag conventions: Fix Creature Tags");
    h.state_mut().options.as_mut().unwrap().recording =
        Some("example.tag-conventions/fix-tags".to_string());
    h.run();
    h.key_press(egui::Key::F8);
    h.run();
    h.get_by_label("OK").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(tag_of(&mut h, &key), "gate_guard");
    h.key_press(egui::Key::F8);
    h.run();
    assert_eq!(tag_of(&mut h, &key), "GATE_GUARD", "F8 runs the plugin's command");

    // Disabled again: its commands are gone.
    h.state_mut().enable_plugin("example.tag-conventions", false);
    h.run();
    assert!(h.state().plugin_commands().is_empty());
    // A plugin whose code fails changes nothing and says why.
    h.state_mut().enable_plugin("test.hostile", true);
    h.state_mut().run_plugin_command("test.hostile", "fails");
    h.run();
    assert!(
        h.state()
            .log
            .entries
            .iter()
            .any(|(l, m)| { *l == mg_ui::Level::Error && m.contains("something went wrong") })
    );
    assert_eq!(tag_of(&mut h, &key), "GATE_GUARD");
}

/// A plugin's command by its key, with a field typed in and not left (one
/// that sets its text when the keyboard leaves it), runs a frame on, on
/// what was typed: run at once, it read the module without it (a
/// builder's report, October 2026).
#[test]
fn a_plugin_s_command_by_its_key_waits_for_a_field_typed_in() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-key-typed", false) else { return };
    h.state_mut().enable_plugin("example.tag-conventions", true);
    let bind = ("example.tag-conventions/fix-tags".to_string(), vec!["F8".to_string()]);
    h.state_mut().settings.key_bindings.insert(bind.0, bind.1);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    h.run();
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some("gate_guard")
    };
    let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_x".into()));
    h.run_steps(2);
    assert_eq!(tag_of(&mut h, &key), "gate_guard", "not set while typed");
    h.key_press(egui::Key::F8);
    h.run();
    assert_eq!(tag_of(&mut h, &key), "GATE_GUARD_X", "set, then the plugin's command run on it");
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.can_undo(), Some("Upper-case creature tags"), "and not set again over it");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(tag_of(&mut h, &key), "gate_guard_x", "what was typed, a step of its own");
}

/// The example plugins of `docs/plugins/examples`, installed.
fn example_plugins() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples")
}

/// The answer to `set-local`'s form: `role`, a string, `workbench`.
fn set_local_answer() -> Option<mg_plugin::Answer> {
    let values = std::collections::BTreeMap::from([
        ("name".to_string(), serde_json::json!("role")),
        ("type".to_string(), serde_json::json!("string")),
        ("value".to_string(), serde_json::json!("workbench")),
    ]);
    Some(mg_plugin::Answer::Values(values))
}

/// The names of the variables of a struct of a resource (at `list`'s item,
/// or the root).
fn variables(
    h: &mut Harness<'_, Moonglow>,
    key: &ResKey,
    at: Option<(&str, usize)>,
) -> Vec<String> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let g = ws.doc(key).unwrap();
    let s = match at {
        Some((list, i)) => &g.root.list(list).unwrap()[i],
        None => &g.root,
    };
    (s.list("VarTable").unwrap_or_default().iter())
        .map(|v| {
            let text = |l: &str| String::from_utf8_lossy(v.string(l).unwrap()).into_owned();
            format!("{} = {}", text("Name"), text("Value"))
        })
        .collect()
}

/// API 0.4: a plugin's command for a kind of object, or for areas, is in
/// their right-click menus (the module tree's here), before the Properties
/// that end an area's; chosen there, it runs on what was clicked, and its
/// edits are one undoable step. Off, or for another kind, it isn't there.
#[test]
fn a_plugin_s_command_is_in_the_menus_of_what_it_is_for() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-menus", false) else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    // The area's objects: a chest.
    let git = ResKey::parse("start", ResType::GIT).unwrap();
    let mut placed = Gff::new(*b"GIT ");
    let mut chest = mg_gff::Struct::new(9);
    chest.set("Tag", mg_gff::Value::String(b"CHEST".to_vec()));
    placed.root.set("Placeable List", mg_gff::Value::List(vec![chest]));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A chest",
        vec![mg_edit::Edit::SetResource { key: git, data: Some(placed.to_bytes().unwrap()) }],
    )));
    h.state_mut().plugin_dir = Some(example_plugins());
    h.state_mut().load_plugins();
    h.run();
    h.get_by_label_contains("Creatures (1)").click();
    h.run();
    // Off: not in the menu.
    h.get_by_label("guard.utc").click_secondary();
    h.run();
    h.get_by_label("Delete…");
    assert!(h.query_by_label("Set Local Variable…").is_none());
    h.key_press(egui::Key::Escape);
    h.run();
    h.state_mut().enable_plugin("example.set-local", true);
    h.run();
    // A blueprint's row: its command, run on it.
    h.get_by_label("guard.utc").click_secondary();
    h.run();
    assert!(h.query_by_label("Count Objects").is_none(), "that one is for areas");
    h.state_mut().plugins.answers.push_back(set_local_answer());
    h.get_by_label("Set Local Variable…").click();
    h.run_steps(3);
    assert!(h.state().plugins.answers.is_empty(), "its form was asked");
    assert_eq!(variables(&mut h, &key, None), ["role = workbench"]);
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(log.contains(&"Set local: gate_guard: role = workbench".to_string()), "{log:#?}");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Set role"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert!(variables(&mut h, &key, None).is_empty(), "one undo");

    // An area's row: its command above the Properties that end the menu,
    // run on the area.
    tree_row(&h, "start").click_secondary();
    h.run();
    assert!(h.query_by_label("Set Local Variable…").is_none(), "that one is for objects");
    let count = h.get_by_label("Count Objects").rect();
    let properties = popup_item(&h, "Properties").rect();
    assert!(count.bottom() <= properties.top(), "{count:?} {properties:?}");
    h.get_by_label("Count Objects").click();
    h.run_steps(3);
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(log.contains(&"Set local: start: 1 placeables".to_string()), "{log:#?}");

    // From the Plugins menu, with nothing selected: it says so. (And
    // the Plugins tab says which menus each is in.)
    h.state_mut().run_plugin_command("example.set-local", "set-local");
    h.run_steps(3);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("A chest"), "nothing changed");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    settle(&mut h);
    h.get_by_label_contains("Command: Set Local Variable (right-click: creature, door,");
    h.get_by_label("Command: Count Objects (right-click: area)");
}

/// A plugin's commands in submenus (API 0.7's `menu`), as TDoD's plugin
/// asked for its dozen Make commands: in a right-click menu each
/// submenu is made once, where its first command is, nested at each ›,
/// its commands in the manifest's order; a command with no `menu` stays
/// in the menu itself. The Plugins menu nests them the same way, and the
/// Command Palette and the Plugins tab name each by its whole path.
#[test]
fn a_plugin_s_commands_are_grouped_into_submenus() {
    let Some((mut h, _)) = plugin_harness("ui-plugin-submenus", false) else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    let dir = mg_testkit::scratch_dir("ui-plugin-submenus-plugins");
    let plugin = dir.join("roles");
    std::fs::create_dir_all(&plugin).unwrap();
    let command = |id: &str, title: &str, menu: &str| {
        let menu = if menu.is_empty() { String::new() } else { format!("menu = \"{menu}\"\n") };
        format!("[command]\nid = \"{id}\"\ntitle = \"{title}\"\nfor = \"creature\"\n{menu}\n")
    };
    let cfg = [
        "[plugin]\nid = \"test.roles\"\nname = \"Roles\"\nversion = \"1\"\napi = \"0.7\"\n\
         license = \"MIT\"\n\n"
            .to_string(),
        command("workbench", "Workbench…", "Make › Crafting"),
        command("crier", "Crier", "Make › Services"),
        command("node", "Harvest Node…", "Make › Crafting"),
        command("clear", "Clear Role", ""),
    ]
    .concat();
    std::fs::write(plugin.join("plugin.cfg"), cfg).unwrap();
    let mut luau = String::from("local mg = require(\"@moonglow\")\n");
    for id in ["workbench", "crier", "node", "clear"] {
        luau += &format!("mg.command(\"{id}\", function(ctx) ctx.log:info(\"ran {id}\") end)\n");
    }
    std::fs::write(plugin.join("main.luau"), luau).unwrap();
    h.state_mut().plugin_dir = Some(dir);
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.roles", true);
    h.run();
    h.get_by_label_contains("Creatures (1)").click();
    h.run();
    let ran = |h: &Harness<'_, Moonglow>| {
        let mut said = h.state().log.entries.iter().rev();
        said.find_map(|(_, m)| m.strip_prefix("Roles: ran ").map(str::to_string))
    };

    // The right-click menu: Make once, then Clear Role.
    h.get_by_label("guard.utc").click_secondary();
    h.run();
    let make = h.get_all_by_label("Make").count();
    assert_eq!(make, 1, "one Make submenu");
    assert!(h.query_by_label("Workbench…").is_none(), "inside Make");
    let (make, clear) = (h.get_by_label("Make").rect(), h.get_by_label("Clear Role").rect());
    assert!(make.bottom() <= clear.top(), "Make where its first command is: {make:?} {clear:?}");
    open_submenu(&mut h, "Make");
    let items = menu_items(&h, "Services");
    assert_eq!(items, ["Crafting", "Services"], "each once, in the manifest's order");
    open_submenu(&mut h, "Crafting");
    let items = menu_items(&h, "Workbench…");
    assert_eq!(items, ["Workbench…", "Harvest Node…"]);
    h.get_by_label("Harvest Node…").click();
    h.run_steps(3);
    assert_eq!(ran(&h).as_deref(), Some("node"));

    // The Plugins menu: nested the same way.
    // (The main menu's submenus are named alone, without the arrow.)
    h.get_by_label("Plugins").click();
    h.run();
    assert_eq!(h.get_all_by_label("Make").count(), 1, "one Make submenu");
    h.get_by_label("Clear Role");
    assert!(h.query_by_label("Workbench…").is_none(), "inside Make");
    h.get_by_label("Make").click();
    h.run();
    h.get_by_label("Crafting").click();
    h.run();
    h.get_by_label("Workbench…").click();
    h.run_steps(3);
    assert_eq!(ran(&h).as_deref(), Some("workbench"));

    // The Command Palette: by the whole path, found by a submenu's name.
    command_palette(&mut h, "crafting workbench");
    quick_open_row(&h, "Make › Crafting › Workbench…");
    h.key_press(egui::Key::Escape);
    settle(&mut h);

    // The Plugins tab says where each is.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    settle(&mut h);
    h.get_by_label("Command: Make › Services › Crier (right-click: creature)");
    h.get_by_label("Command: Clear Role (right-click: creature)");
}

/// API 0.5: a command for placed objects alone is not in a blueprint's
/// menu, one for blueprints alone is; a group's row of the module tree
/// runs a command on every one of the group; a command from the Plugins
/// menu runs on what is chosen in the pane last clicked in; several
/// edited together are `ctx.open.together`.
#[test]
fn a_plugin_s_command_is_for_placed_objects_blueprints_groups_and_the_pane_clicked() {
    let Some((mut h, _)) = plugin_harness("ui-plugin-menus-0-5", false) else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    let dir = mg_testkit::scratch_dir("ui-plugin-menus-0-5-plugins");
    let plugin = dir.join("where");
    std::fs::create_dir_all(&plugin).unwrap();
    let mut cfg =
        "[plugin]\nid = \"test.where\"\nname = \"Where\"\nversion = \"1\"\napi = \"0.5\"\n\
                   license = \"MIT\"\n"
            .to_string();
    for (id, title, on) in [
        ("placed", "Placed Only", "placed creature"),
        ("blueprints", "Blueprints Only", "creature blueprint"),
        ("both", "Both Kinds", "creature"),
        ("plain", "Plain", ""),
    ] {
        cfg += &format!("\n[command]\nid = \"{id}\"\ntitle = \"{title}\"\n");
        if !on.is_empty() {
            cfg += &format!("for = \"{on}\"\n");
        }
    }
    std::fs::write(plugin.join("plugin.cfg"), cfg).unwrap();
    std::fs::write(
        plugin.join("main.luau"),
        "local mg = require(\"@moonglow\")\nlocal function say(id)\n  mg.command(id, \
         function(ctx)\n    local on = {}\n    for _, s in ipairs(ctx.selection) do \
         table.insert(on, s.resource) end\n    local together = ctx.open and ctx.open.together \
         and #ctx.open.together or 0\n    ctx.log:info(id .. \": \" .. table.concat(on, \",\") .. \
         \" together \" .. together)\n  end)\nend\nfor _, id in { \"placed\", \"blueprints\", \
         \"both\", \"plain\" } do say(id) end\n",
    )
    .unwrap();
    // A second creature blueprint.
    let cook = ResKey::parse("cook", ResType::UTC).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A cook",
        vec![mg_edit::Edit::SetResource {
            key: cook,
            data: Some(Gff::new(*b"UTC ").to_bytes().unwrap()),
        }],
    )));
    h.state_mut().plugin_dir = Some(dir.clone());
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.where", true);
    h.run();
    let logged = |h: &Harness<'_, Moonglow>, id: &str| -> Option<String> {
        let start = format!("Where: {id}: ");
        (h.state().log.entries.iter().rev())
            .find_map(|(_, m)| m.strip_prefix(&start).map(str::to_string))
    };
    // A blueprint's row: those for blueprints, not those for placed ones.
    h.get_by_label_contains("Creatures (2)").click();
    h.run();
    h.get_by_label("guard.utc").click_secondary();
    h.run();
    assert!(h.query_by_label("Placed Only").is_none(), "for placed objects alone");
    h.get_by_label("Both Kinds");
    h.get_by_label("Blueprints Only").click();
    h.run_steps(3);
    assert_eq!(logged(&h, "blueprints").as_deref(), Some("guard.utc together 0"));
    // The group's row: on every one of the group.
    h.get_by_label_contains("Creatures (2)").click_secondary();
    h.run();
    h.get_by_label("Both Kinds").click();
    h.run_steps(3);
    let both = logged(&h, "both").unwrap();
    assert!(both.contains("guard.utc") && both.contains("cook.utc"), "{both}");
    // From the Plugins menu: what is chosen in the pane clicked in last
    // (the tree's), not the palette's.
    h.state_mut().tree_selected = [cook].into_iter().collect();
    h.state_mut().plugins.pane = Some(mg_ui::plugins::Pane::Tree);
    h.state_mut().run_plugin_command("test.where", "plain");
    h.run_steps(3);
    assert_eq!(logged(&h, "plain").as_deref(), Some("cook.utc together 0"));
    // Two blueprints edited together: ctx.open is the first, and
    // ctx.open.together lists both.
    let guard = ResKey::parse("guard", ResType::UTC).unwrap();
    let together = Tab::Blueprints(vec![guard, cook]);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(together.clone()));
    h.run_steps(3);
    // (Its window in front, as a click in it puts it.)
    let path = h.state().dock.find_tab(&together).unwrap();
    h.state_mut().dock.set_focused_node_and_surface(path.node_path());
    h.run();
    h.state_mut().run_plugin_command("test.where", "plain");
    h.run_steps(3);
    assert!(
        logged(&h, "plain").unwrap().ends_with("together 2"),
        "{:?} {:?}",
        logged(&h, "plain"),
        h.state().front_tab()
    );
}

/// API 0.4: in a palette, a plugin's command for the kind is last in a
/// blueprint's menu, and runs on the blueprint (a module's: changed, as
/// one undoable step; one of the game's is the game's, and the example
/// leaves it alone).
#[test]
fn a_plugin_s_command_is_in_a_palette_s_menu() {
    let Some((mut h, _)) = plugin_harness("ui-plugin-palette", true) else { return };
    // A waypoint blueprint of the module's, in its palette's Custom 1.
    let key = ResKey::parse("mg_gate", ResType::UTW).unwrap();
    {
        let game = h.state().game.as_deref().unwrap();
        let bytes = game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap();
        let mut g = Gff::read(&bytes).unwrap();
        g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
        let name = LocString::from_text(Language::ENGLISH, Gender::Male, "Gate A");
        g.root.set("LocalizedName", mg_gff::Value::LocString(name));
        g.root.set("PaletteID", mg_gff::Value::Byte(0));
        let set = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
        h.state_mut()
            .actions
            .push(mg_ui::Action::Apply(mg_edit::Command::new("A gate", vec![set])));
    }
    h.state_mut().plugin_dir = Some(example_plugins());
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("example.set-local", true);
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    {
        let app = h.state_mut();
        show_palette(app);
        app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
        app.palette.tiles = false;
        app.palette.filter = "nw_wp_tavern".into();
    }
    h.run();
    // The game's: the command gets it, says it is not the module's, and
    // changes nothing.
    h.get_by_label(&tavern).click_secondary();
    h.run();
    h.get_by_label("Set Local Variable…").click();
    h.run_steps(3);
    let ws = h.state().ws.as_ref().unwrap();
    assert_eq!(ws.can_undo(), Some("A gate"), "nothing changed");
    // The module's, in the custom palette.
    {
        let app = h.state_mut();
        app.palette.custom = true;
        app.palette.filter = "gate".into();
    }
    h.run_steps(2);
    h.get_by_label("Gate A").click_secondary();
    h.run();
    h.state_mut().plugins.answers.push_back(set_local_answer());
    h.get_by_label("Set Local Variable…").click();
    h.run_steps(3);
    assert_eq!(variables(&mut h, &key, None), ["role = workbench"]);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Set role"));
}

/// A plugin's questions show in its job's window, one after another, and
/// its work goes on with the answers.
#[test]
fn a_plugin_asks_in_its_job_s_window() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-forms", false) else { return };
    h.state_mut().enable_plugin("test.forms", true);
    h.state_mut().background_jobs = true;
    h.run();
    h.state_mut().run_plugin_command("test.forms", "rename");
    // Frames until something with this label shows (the job's thread asks).
    let wait_for = |h: &mut Harness<'_, Moonglow>, label: &str| {
        let started = std::time::Instant::now();
        while h.query_by_label(label).is_none() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed() < std::time::Duration::from_secs(20), "no {label:?}");
        }
        // (The window settles where it stands before it is clicked.)
        h.run_steps(3);
    };
    // The form, as the plugin described it, with its defaults; the
    // window headed by the command's title alone (API 0.9), which is the
    // form's too, said once; the plugin's name on hover (the log has both).
    // (Waited for by a field of the form: the job's window shows the
    // heading from the job's start, before its thread has asked.)
    wait_for(&mut h, "At most");
    assert_eq!(h.get_all_by_label("Prefix Tags").count(), 1);
    assert!(h.query_by_label("Forms: Prefix Tags").is_none());
    // (Hovered until the tip shows, with a deadline: on a busy machine
    // the tip's delay takes more frames.)
    let started = std::time::Instant::now();
    while h.query_by_label_contains("From the plugin Forms").is_none() {
        h.get_by_label("Prefix Tags").hover();
        h.run_steps(5);
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(20),
            "no plugin's name on hover"
        );
    }
    h.get_by_label("At most");
    assert!(h.get_all_by_value("NPC_").next().is_some(), "the prefix's default");
    h.get_by_label("OK").click();
    // Then its question, then its message.
    wait_for(&mut h, "Prefix up to 10 creatures?");
    h.get_by_label("Yes").click();
    wait_for(&mut h, "Done.");
    h.get_by_label("OK").click();
    let started = std::time::Instant::now();
    while h.state().busy() {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "the job never ended");
    }
    h.run_steps(2);
    assert_eq!(tag_of(&mut h, &key), "NPC_GATE_GUARD");

    // Canceled at the form: nothing changes.
    h.state_mut().run_plugin_command("test.forms", "rename");
    wait_for(&mut h, "At most");
    h.get_by_label("Cancel").click();
    // (Clicked again while the form still shows: on Windows CI a click
    // as the window settled was once not taken.)
    let started = std::time::Instant::now();
    let mut clicked = started;
    while h.state().busy() {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        if clicked.elapsed() > std::time::Duration::from_secs(2)
            && h.query_by_label("Prefix Tags").is_some()
        {
            h.get_by_label("Cancel").click();
            clicked = std::time::Instant::now();
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "the job never ended");
    }
    h.run_steps(2);
    assert_eq!(tag_of(&mut h, &key), "NPC_GATE_GUARD");
}

/// API 0.8: a form's color field (the example `pick-tint`, run on a
/// placed placeable): its swatch's picker, the color drawn on the
/// placeable while it is picked (the field's `variable`) and nothing set;
/// OK, and the plugin sets it. Its job's window (API 0.9) is headed by
/// the command's title alone ("Tint", the form's title said once), and
/// leaves the window behind it undimmed: drawn to pictures, before and
/// with the form, the window about it is the same.
#[test]
fn a_plugin_s_color_field_is_drawn_on_the_objects_while_picked() {
    let Some((mut h, area)) = area_harness("plugin-color") else { return };
    let git = ResKey::new(area, ResType::GIT);
    place_tinted_chest(h.state_mut(), git);
    h.state_mut().plugin_dir = Some(example_plugins());
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("example.pick-tint", true);
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Placeable, 0)];
    h.state_mut().plugins.pane = Some(mg_ui::plugins::Pane::Area(area));
    h.state_mut().background_jobs = true;
    h.run();
    let pictures = mg_testkit::scratch_dir("ui-plugin-color-window");
    let before = h.render().expect("render");
    before.save(pictures.join("before.png")).unwrap();
    h.state_mut().run_plugin_command("example.pick-tint", "pick-tint");
    let started = std::time::Instant::now();
    while h.query_by_label("Color").is_none() {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "no form");
    }
    h.run_steps(3);
    assert_eq!(h.get_all_by_label("Tint").count(), 1, "the window's heading, once");
    assert!(h.query_by_label("Pick tint: Tint").is_none(), "not the plugin's name with it");
    let with = h.render().expect("render");
    with.save(pictures.join("form.png")).unwrap();
    eprintln!("the form: {}", pictures.join("form.png").display());
    // (The module tree, the palette, the log: about the window, not
    // under it.)
    let window = h.get_by_label("Color").rect();
    for (x, y) in [(60, 400), (950, 400), (550, 720)] {
        let at = egui::pos2(x as f32, y as f32);
        assert!(!window.expand(200.0).contains(at), "{at:?} is under the window {window:?}");
        let ppp = with.width() as f32 / h.ctx.content_rect().width();
        let (px, py) = ((x as f32 * ppp) as u32, (y as f32 * ppp) as u32);
        assert_eq!(with.get_pixel(px, py), before.get_pixel(px, py), "dimmed at {at:?}");
    }
    assert!(h.get_all_by_label("#ffffff").next().is_some(), "the placeable's own, first");
    let white = vec![1.0, 1.0, 1.0, 1.0];
    let well = h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).rect();
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    drag_picker(&mut h, well, 0.0, 80.0);
    let picked = drawn_tint(&h, area).expect("drawn with a tint");
    assert_ne!(picked, white, "the color being picked, drawn");
    assert_eq!(variables(&mut h, &git, Some(("Placeable List", 0))), ["tdod_tint = #ffffff"]);
    click_away(&mut h, egui::pos2(5.0, 700.0));
    h.get_by_label("OK").click();
    let started = std::time::Instant::now();
    while h.state().busy() {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "the job never ended");
    }
    h.run_steps(3);
    let set = variables(&mut h, &git, Some(("Placeable List", 0)));
    assert_eq!(set.len(), 1);
    assert_ne!(set[0], "tdod_tint = #ffffff", "set as picked");
    assert!(h.state().ws.as_ref().unwrap().can_undo().is_some_and(|l| l.starts_with("Tint #")));
    assert_eq!(drawn_tint(&h, area), Some(picked), "drawn as set");
    // (The window's work on its threads done before the GPU goes.)
    h.state_mut().background_jobs = false;
    settle(&mut h);
}

#[test]
fn the_plugin_console_runs_what_is_typed() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-console", false) else { return };
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    h.state_mut().plugins.console =
        "ctx.edit:set(\"guard.utc\", \"Tag\", \"TYPED\")\nreturn ctx.module:gff(\"guard.utc\").Tag"
            .into();
    settle(&mut h);
    // (Under the list: the page scrolls to it.)
    h.get_by_label("Console").scroll_to_me();
    h.run();
    h.get_by_label("Console").click();
    h.run();
    h.get_by_label("Run").scroll_to_me();
    h.run();
    h.get_by_label("Run").click();
    h.run();
    assert_eq!(tag_of(&mut h, &key), "TYPED");
    h.get_by_label("\"TYPED\"");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Plugin console"));
    // A fault shows under the console, and changes nothing.
    h.state_mut().plugins.console = "return nothing.here".into();
    h.run();
    h.get_by_label("Run").click();
    h.run();
    // (Under the console, and in the log.)
    assert_eq!(h.get_all_by_label_contains("attempt to index nil").count(), 2);
    assert_eq!(tag_of(&mut h, &key), "TYPED");
}

/// With a module open, Verify stays available even when the game data
/// could not be loaded. Explain why none of the checks ran.
#[test]
fn verify_explains_why_no_plugin_checks_ran_without_game_data() {
    let (mut h, _) = plugin_harness("ui-plugin-verify-no-game", false).unwrap();
    h.state_mut().enable_plugin("example.tag-conventions", true);
    h.state_mut().settings.hide_log = true;
    h.run();
    let before = h.state().log.entries.len();
    h.get_by_label("Verify").click();
    h.run();
    let messages = &h.state().log.entries[before..];
    assert!(
        messages.iter().any(|(level, text)| *level == mg_ui::Level::Error
            && text.contains("Verify Module")
            && text.contains("Options › Folders")),
        "{messages:?}"
    );
    assert!(!h.state().settings.hide_log);
    h.get_by_label_contains("Verify Module needs the game data");
}

/// A plugin's checks run with Verify Module (which needs the game).
#[test]
fn a_plugin_s_checks_run_with_verify() {
    let Some((mut h, _)) = plugin_harness("ui-plugin-verify", true) else {
        eprintln!("skipped: no game install");
        return;
    };
    h.state_mut().enable_plugin("example.tag-conventions", true);
    h.state_mut().enable_plugin("test.hostile", true);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Warning
            && m.contains("guard.utc › Tag: tag \"gate_guard\" is not upper case")),
        "{log:#?}"
    );
    // A check that breaks the rules is an error of its own, not a crash.
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Error && m.contains("a check only reads")),
        "{log:#?}"
    );
    // (M4's U28: Verify's findings are Problems' too, which it brings to
    // the front, the plugin's among them.)
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::Problems));
    let found = problem_rows(&h, &mg_ui::problems::Source::Verify);
    assert!(
        found.iter().any(|r| r.starts_with("Warning: ") && r.contains("gate_guard")),
        "{found:?}"
    );
    h.get_by_label(found.iter().find(|r| r.contains("gate_guard")).unwrap());
    // The log's Clear empties it, before a second Verify.
    log_in_front(&mut h);
    h.get_by_label("Clear Log").click();
    h.run();
    assert!(h.state().log.entries.is_empty());
    // The plugins' checks left out (Options › Verify): the plugins aren't
    // run, so neither what they would find nor what they would say is
    // reported, and the summary names them as not checked.
    h.state_mut().settings.verify_skip = vec!["plugins".into()];
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let log = &h.state().log.entries;
    assert!(
        !log.iter().any(|(_, m)| m.contains("gate_guard") || m.contains("a check only reads")),
        "{log:#?}"
    );
    assert!(
        log.iter().any(|(_, m)| m.starts_with("Verify: ")
            && verify_summary(m)
                .ends_with("; left out, not checked: Plugins' checks (from Options)")),
        "{log:#?}"
    );
    // One plugin's check left out, by its id: the other plugin's runs.
    log_in_front(&mut h);
    h.get_by_label("Clear Log").click();
    h.run();
    h.state_mut().settings.verify_skip = vec!["example.tag-conventions/tag-case".into()];
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let log = &h.state().log.entries;
    assert!(!log.iter().any(|(_, m)| m.contains("gate_guard")), "{log:#?}");
    assert!(log.iter().any(|(_, m)| m.contains("a check only reads")), "{log:#?}");
    assert!(
        log.iter().any(|(_, m)| m.starts_with("Verify: ")
            && verify_summary(m).ends_with(
                "; left out, not checked: example.tag-conventions/tag-case (from Options)"
            )),
        "{log:#?}"
    );
    // The project's `[verify] skip` with Options' (GitHub issue 62): a word
    // in both said once, from both; a glob that leaves nothing out warned
    // of in the log.
    log_in_front(&mut h);
    h.get_by_label("Clear Log").click();
    h.run();
    let project = vec!["example.tag-conventions/tag-case".into(), "nothing_*.mdl".into()];
    let file = &mut h.state_mut().ws.as_mut().unwrap().module.project_file;
    file.verify_skip = project;
    file.verify_refused = vec!["moonglow.toml:3: not something Verify can leave out: tiles".into()];
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let log = &h.state().log.entries;
    assert!(!log.iter().any(|(_, m)| m.contains("gate_guard")), "{log:#?}");
    assert!(
        log.iter().any(|(_, m)| m.starts_with("Verify: ")
            && verify_summary(m).ends_with(
                "; left out, not checked: example.tag-conventions/tag-case (from the project \
                 and Options), nothing_*.mdl (0 resources, from the project)"
            )),
        "{log:#?}"
    );
    assert!(
        log.iter().any(|(_, m)| m.starts_with(
            "Verify: nothing_*.mdl (from the project) leaves nothing out: no resource"
        )),
        "{log:#?}"
    );
    // A word of the project's that couldn't be read is said with them.
    assert!(
        log.iter().any(|(_, m)| m
            == "Verify: moonglow.toml:3: not something Verify can leave out: tiles (Verify does \
                not leave it out)"),
        "{log:#?}"
    );
}

/// Verify's line in the log without what closes it where it found
/// anything (where its findings are listed, `problems::LISTED`).
fn verify_summary(line: &str) -> &str {
    line.strip_suffix(mg_ui::problems::LISTED).unwrap_or(line)
}

/// A finding's fix is a button beside its line in Verify's report: made
/// only when clicked, one step to undo; refused once what it changes is
/// not as Verify found it.
#[test]
fn a_finding_s_fix_is_made_when_its_button_is_clicked() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-fix", true) else {
        eprintln!("skipped: no game install");
        return;
    };
    let tag = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let tag = ws.doc(&key).unwrap().root.string("Tag").unwrap().to_vec();
        String::from_utf8(tag).unwrap()
    };
    h.state_mut().enable_plugin("example.tag-conventions", true);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    assert_eq!(tag(&mut h), "gate_guard", "nothing is changed unasked");
    let line = h.state().log.entries.iter().position(|(_, m)| m.contains("gate_guard")).unwrap();
    assert_eq!(h.state().log.fix_at(line).unwrap().fix.label, "Upper-case this tag");
    h.get_by_label("Upper-case this tag").click();
    h.run();
    assert_eq!(tag(&mut h), "GATE_GUARD");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Upper-case this tag"));
    assert!(h.state().log.fix_at(line).unwrap().made);
    h.get_by_label("Fixed");
    // Undone: its button is offered again, and makes it again; Redo
    // makes it "Fixed" again.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(tag(&mut h), "gate_guard");
    assert!(!h.state().log.fix_at(line).unwrap().made);
    h.get_by_label("Upper-case this tag").click();
    h.run();
    assert_eq!(tag(&mut h), "GATE_GUARD", "made again after its Undo");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run();
    assert_eq!(tag(&mut h), "GATE_GUARD");
    h.get_by_label("Fixed");
    // Undone, and verified again: then changed by hand, its fix is
    // refused, and says why.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!(tag(&mut h), "gate_guard");
    log_in_front(&mut h);
    h.get_by_label("Clear Log").click();
    h.run();
    assert!(h.state().log.fixes.is_empty(), "the log's fixes go with it");
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(b"gate_guard".to_vec()));
    guard.root.set("Comment", mg_gff::Value::String(b"changed".to_vec()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "By hand",
        vec![mg_edit::Edit::SetResource { key, data: Some(guard.to_bytes().unwrap()) }],
    )));
    h.run();
    h.get_by_label("Upper-case this tag").click();
    h.run();
    let log = &h.state().log.entries;
    assert!(
        log.iter()
            .any(|(l, m)| *l == mg_ui::Level::Error && m.contains("has changed since Verify")),
        "{log:#?}"
    );
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("By hand"));
}

/// Fix All beside a check's first fix makes every one of its fixes, as one
/// step of Undo; a fix that asks runs the plugin's command on what the
/// finding is about, which asks with its form.
#[test]
fn a_check_s_fixes_are_made_together_and_a_fix_may_ask() {
    let Some((mut h, key)) = plugin_harness("ui-plugin-fix-all", true) else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-plugin-fix-all-plugins");
    let plugin = dir.join("tags");
    std::fs::create_dir_all(&plugin).unwrap();
    std::fs::write(
        plugin.join("plugin.cfg"),
        "[plugin]\nid = \"test.tags\"\nname = \"Tags\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \
         \"MIT\"\n\n[check]\nid = \"upper\"\ntitle = \"Tags upper case\"\n\n[check]\nid = \
         \"named\"\ntitle = \"Tags chosen\"\n\n[command]\nid = \"retag\"\ntitle = \"Retag…\"\n",
    )
    .unwrap();
    std::fs::write(
        plugin.join("main.luau"),
        r#"local mg = require("@moonglow")
mg.check("upper", function(ctx)
    local out = {}
    for _, name in ctx.module:resources("utc") do
        local tag = ctx.module:gff(name).Tag or ""
        if tag ~= string.upper(tag) then
            local fix = ctx.fix("Upper-case it")
            fix:set(name, "Tag", string.upper(tag))
            table.insert(out, { resource = name, message = "lower: " .. tag, fix = fix })
        end
    end
    return out
end)
mg.check("named", function(ctx)
    return { { resource = "guard.utc", message = "a tag to choose",
        fix = ctx.fix("Retag…", { command = "retag" }) } }
end)
mg.command("retag", function(ctx)
    local s = ctx.selection[1]
    local answer = ctx.ui:form({ title = "Retag", fields = { { id = "tag", default = "x" } } })
    if answer then ctx.edit:set(s.resource, "Tag", answer.tag) end
end)
"#,
    )
    .unwrap();
    // A second creature with a lower-case tag.
    let cook = ResKey::parse("cook", ResType::UTC).unwrap();
    let mut gff = Gff::new(*b"UTC ");
    gff.root.set("Tag", mg_gff::Value::String(b"cook".to_vec()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A cook",
        vec![mg_edit::Edit::SetResource { key: cook, data: Some(gff.to_bytes().unwrap()) }],
    )));
    h.state_mut().plugin_dir = Some(dir.clone());
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.tags", true);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let tag = |h: &mut Harness<'_, Moonglow>, k: &ResKey| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        String::from_utf8(ws.doc(k).unwrap().root.string("Tag").unwrap().to_vec()).unwrap()
    };
    h.get_by_label("Fix All (2)").scroll_to_me();
    h.run();
    h.get_by_label("Fix All (2)").click();
    h.run();
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert_eq!(
        (tag(&mut h, &key), tag(&mut h, &cook)),
        ("GATE_GUARD".into(), "COOK".into()),
        "{log:#?}"
    );
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Fix All: test.tags/upper"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert_eq!((tag(&mut h, &key), tag(&mut h, &cook)), ("gate_guard".into(), "cook".into()));
    h.get_by_label("Fix All (2)");
    // The fix that asks: its command, its form answered, on the finding's
    // blueprint.
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::Values(
        [("tag".to_string(), serde_json::json!("CHOSEN"))].into(),
    )));
    h.get_by_label("Retag…").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h, &key), "CHOSEN");
}

/// Plugins › Install Plugin from File…: a plugin's archive goes into the
/// plugins folder, off; installing it again asks before it replaces; what
/// is no plugin's archive changes nothing.
#[test]
fn a_plugin_installs_from_a_file_and_is_off() {
    let dir = mg_testkit::scratch_dir("ui-plugin-install");
    let plugins = dir.join("plugins");
    // The fixture plugin's folder, to pack as it is and as a later version.
    let work = dir.join("work/tag-conventions");
    std::fs::create_dir_all(&work).unwrap();
    for file in ["plugin.cfg", "main.luau", "rules.luau"] {
        std::fs::copy(plugin_fixtures().join("tag-conventions").join(file), work.join(file))
            .unwrap();
    }
    let pack = |to: &str| {
        let plugin = mg_plugin::Plugin::load(&work).unwrap();
        let path = dir.join(to);
        std::fs::write(&path, mg_plugin::pack(&plugin).unwrap()).unwrap();
        path
    };
    let first = pack("tag-conventions-1.0.0.zip");
    let manifest = std::fs::read_to_string(work.join("plugin.cfg")).unwrap();
    std::fs::write(work.join("plugin.cfg"), manifest.replace("1.0.0", "1.1.0")).unwrap();
    let second = pack("tag-conventions-1.1.0.zip");
    let junk = dir.join("junk.zip");
    std::fs::write(&junk, "not an archive").unwrap();

    let mut app = app_with(vec![first]);
    app.plugin_dir = Some(plugins.clone());
    // (Enabled once, and removed since: installing does not bring that back.)
    app.settings.plugins_enabled = vec!["example.tag-conventions".to_string()];
    app.load_plugins();
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    plugins_menu(&mut h);
    h.run();
    h.get_by_label("Install Plugin from File…").click();
    h.run();
    // (In the window, and in the log, after its time.)
    let said =
        |h: &Harness<'_, Moonglow>, text: &str| h.get_all_by_label_contains(text).count() == 2;
    assert!(said(
        &h,
        "Installed Tag conventions 1.0.0 from tag-conventions-1.0.0.zip: it is off until you \
         enable it"
    ));
    assert_eq!(h.state().plugins.installed.len(), 1);
    assert!(!h.state().plugin_enabled("example.tag-conventions"));
    assert!(plugins.join("example.tag-conventions/main.luau").is_file());
    h.get_by_label("Tag conventions 1.0.0").click();
    h.run();
    assert!(h.state().plugin_enabled("example.tag-conventions"));

    // Again, from the window: asked first, and Cancel leaves it.
    let install = |h: &mut Harness<'_, Moonglow>, file: &std::path::Path| {
        h.state_mut().dialogs =
            Box::new(NoDialogs { open: vec![file.to_path_buf()], ..Default::default() });
        h.get_by_label("Install from File…").click();
        h.run();
        h.run();
    };
    install(&mut h, &second);
    h.get_by_label("Replace Tag conventions?");
    h.get_by_label(
        "Tag conventions 1.0.0 is installed. Replace it with 1.1.0 from \
         tag-conventions-1.1.0.zip?",
    );
    h.get_by_label_contains("It is enabled, and stays enabled.");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().plugins.replace.is_none());
    h.get_by_label("Tag conventions 1.0.0");
    install(&mut h, &second);
    h.get_by_label("Replace").click();
    h.run();
    h.get_by_label("Tag conventions 1.1.0");
    assert!(said(
        &h,
        "Installed Tag conventions 1.1.0 from tag-conventions-1.1.0.zip: it stays enabled"
    ));
    assert!(h.state().plugin_enabled("example.tag-conventions"));

    // What is no plugin's archive says why, and changes nothing.
    install(&mut h, &junk);
    assert!(said(&h, "junk.zip was not installed: it is not a zip archive"));
    assert!(h.state().log.entries.iter().any(|(l, m)| *l == mg_ui::Level::Error
        && m == "junk.zip was not installed: it is not a zip archive"));
    assert_eq!(h.state().plugins.installed.len(), 1);
    h.get_by_label("Tag conventions 1.1.0");

    // Remove: what Install from File put there, after a question. A
    // plugin copied in by hand has no Remove: Moonglow deletes only what
    // it installed.
    let by_hand = plugins.join("by-hand");
    std::fs::create_dir_all(&by_hand).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(plugin_fixtures().join("forms").join(file), by_hand.join(file)).unwrap();
    }
    h.get_by_label("Reload").click();
    h.run();
    let disabled: Vec<bool> =
        h.get_all_by_label("Remove…").map(|n| n.accesskit_node().is_disabled()).collect();
    assert_eq!(disabled, [true, false], "by-hand, then the one installed");
    let remove = |h: &mut Harness<'_, Moonglow>| {
        let button =
            h.get_all_by_label("Remove…").find(|n| !n.accesskit_node().is_disabled()).unwrap();
        button.scroll_to_me();
        h.run();
        h.get_all_by_label("Remove…").find(|n| !n.accesskit_node().is_disabled()).unwrap().click();
        h.run();
        h.run();
    };
    remove(&mut h);
    h.get_by_label("Remove Tag conventions 1.1.0?");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(plugins.join("example.tag-conventions").is_dir());
    remove(&mut h);
    h.get_by_label("Remove").click();
    h.run();
    assert!(!plugins.join("example.tag-conventions").exists());
    assert!(said(&h, "Removed Tag conventions 1.1.0"));
    assert!(!h.state().plugin_enabled("example.tag-conventions"));
    assert_eq!(h.state().plugins.installed.len(), 1);
    assert!(by_hand.join("main.luau").is_file());
}

/// An archive of several plugins installs each into its own folder: those
/// new at once, and one installed already after its own question.
#[test]
fn an_archive_of_several_plugins_installs_each() {
    use std::io::Write;
    let dir = mg_testkit::scratch_dir("ui-plugin-install-several");
    let plugins = dir.join("plugins");
    let fixture = plugin_fixtures().join("tag-conventions");
    let manifest = std::fs::read_to_string(fixture.join("plugin.cfg")).unwrap();
    let bundle = |version: &str| {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for (folder, id) in [("tags", "example.tag-conventions"), ("other", "example.other")] {
            let m = manifest.replace("1.0.0", version).replace("example.tag-conventions", id);
            zip.start_file(format!("{folder}/plugin.cfg"), options).unwrap();
            zip.write_all(m.as_bytes()).unwrap();
            for file in ["main.luau", "rules.luau"] {
                zip.start_file(format!("{folder}/{file}"), options).unwrap();
                zip.write_all(&std::fs::read(fixture.join(file)).unwrap()).unwrap();
            }
        }
        let path = dir.join(format!("bundle-{version}.zip"));
        std::fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
        path
    };
    let (first, second) = (bundle("1.0.0"), bundle("1.1.0"));
    let mut app = app_with(vec![first]);
    app.plugin_dir = Some(plugins.clone());
    app.load_plugins();
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.state_mut().install_plugin();
    h.run();
    assert_eq!(h.state().plugins.installed.len(), 2);
    for id in ["example.tag-conventions", "example.other"] {
        assert!(plugins.join(id).join("main.luau").is_file(), "{id}");
    }
    let note = h.state().plugins.install_note.clone().unwrap().1;
    assert_eq!(note.lines().count(), 2, "{note}");
    // Again, a later version of both: each asked about in turn.
    h.state_mut().install_plugin_from(&second);
    h.run();
    h.get_by_label_contains("Replace it with 1.1.0 from bundle-1.1.0.zip?");
    h.get_by_label("Replace").click();
    h.run();
    h.run();
    h.get_by_label_contains("Replace it with 1.1.0 from bundle-1.1.0.zip?");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().plugins.replace.is_none());
    let versions: Vec<String> = (h.state().plugins.installed.iter())
        .map(|i| i.plugin.as_ref().unwrap().manifest.version.clone())
        .collect();
    let mut sorted = versions.clone();
    sorted.sort();
    assert_eq!(sorted, ["1.0.0", "1.1.0"], "one replaced, the other left: {versions:?}");
}

/// Manage Plugins runs a plugin's own tests (Run Tests), as `mg plugin
/// test` does: the log says what each came to.
#[test]
fn a_plugin_s_own_tests_run_in_the_window() {
    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(example_plugins());
    app.load_plugins();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let button = h.get_all_by_label("Run Tests").next().unwrap();
    button.scroll_to_me();
    h.run();
    h.get_all_by_label("Run Tests").next().unwrap().click();
    let started = std::time::Instant::now();
    loop {
        h.run_steps(1);
        let log = &h.state().log.entries;
        if log.iter().any(|(_, m)| m.contains(" tests, ") && m.contains(" passed, ")) {
            break;
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "{log:#?}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(h.state().log.entries.iter().any(|(_, m)| m.contains(": ok ")));
}

/// Started with `--no-plugins`: none is loaded, whatever is installed and
/// was enabled, and Manage Plugins says so.
#[test]
fn started_without_plugins_none_is_loaded() {
    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(plugin_fixtures());
    app.settings.plugins_enabled = vec!["example.tag-conventions".to_string()];
    app.no_plugins = true;
    app.load_plugins();
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    assert!(h.state().plugins.installed.is_empty());
    assert!(h.state().plugin_commands().is_empty());
    plugins_menu(&mut h);
    h.run();
    assert!(h.query_by_label("Fix Creature Tags").is_none());
    h.get_by_label("Manage Plugins").click();
    h.run();
    h.get_by_label("Started with --no-plugins: none are loaded.");
    assert!(h.query_by_label_contains("No plugins are installed").is_none());
    // (What was enabled stays enabled for the next start.)
    assert_eq!(h.state().settings.plugins_enabled, ["example.tag-conventions"]);
}

/// A plugin asks for a folder and for leave to write a hak in its job's
/// window; the hak is written into the user folder and the module lists
/// it.
#[test]
fn a_plugin_reads_a_chosen_folder_and_writes_a_hak() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let dir = mg_testkit::scratch_dir("ui-plugin-outside");
    let path = sample_module(&dir);
    let (user, export) = (user_folder(&dir, &[]), dir.join("export"));
    std::fs::create_dir_all(&export).unwrap();
    std::fs::write(export.join("note.txt"), "from the folder").unwrap();
    let dialogs = NoDialogs { folders: vec![export.clone(), export.clone()], ..Default::default() };
    let mut app = game_app_with(&root, Some(user.clone()), dialogs);
    app.open_module(&path);
    app.palette_dock = false;
    app.background_jobs = true;
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.state_mut().plugins.console = r#"
        local folder = ctx.ui:open_folder({ title = "The folder to take" })
        folder:to_hak("made", "note.txt")
        ctx.hak:attach("made")
    "#
    .into();
    let write = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().run_console();
        // Each modal sizes itself on the first frame. Move to the
        // button, then click it in its settled position.
        for (label, prompt) in
            [("Choose Folder…", "The folder to take"), ("Yes", "made.hak in your hak folder")]
        {
            until(h, label, |h| h.query_by_label(label).is_some());
            h.get_by_label(label).hover();
            h.run();
            h.get_by_label_contains(prompt);
            h.get_by_label(label).click();
        }
        settle(h);
    };
    write(&mut h);
    let hak = mg_module::hak_edit::Hak::open(&user.join("hak/made.hak")).unwrap();
    assert_eq!(hak.data(ResKey::parse("note", ResType::TXT).unwrap()).unwrap(), b"from the folder");
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    assert_eq!(ws.module.haks().unwrap(), ["made"]);
    assert!(
        h.state().log.entries.iter().any(|(_, m)| m.contains("put 1 resources into")),
        "{:?}",
        h.state().log.entries
    );
    // Undo takes the hak back with the edits (the job made it: it goes),
    // Redo writes it again.
    let made = user.join("hak/made.hak");
    let before = std::fs::read(&made).unwrap();
    let step = h.state().ws.as_ref().unwrap().last_step();
    let id = mg_ui::hak_view::open_at(h.state_mut(), &made).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);

    // Neither a new write nor taking back the previous one can go
    // underneath the open document. The whole step stays available.
    std::fs::write(export.join("note.txt"), "a different version").unwrap();
    write(&mut h);
    assert_eq!(std::fs::read(&made).unwrap(), before);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(h.state().log.entries.iter().any(|(_, s)| s.contains("Close made.hak")));
    assert_eq!(h.state().ws.as_ref().unwrap().last_step(), step);
    assert_eq!(std::fs::read(&made).unwrap(), before);
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Hak(id)]));
    until(&mut h, "the clean hak editor to close", |h| h.state().haks.is_empty());
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    assert!(!made.exists(), "{:?}", h.state().log.entries);
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    assert!(ws.module.haks().unwrap().is_empty());
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run();
    let hak = mg_module::hak_edit::Hak::open(&made).unwrap();
    assert_eq!(hak.data(ResKey::parse("note", ResType::TXT).unwrap()).unwrap(), b"from the folder");
    assert!(h.state().log.entries.iter().any(|(_, m)| m.contains("made.hak: written again")));
}

/// A project (a module folder) with a creature whose tag lacks the team's
/// prefix, that prefix in its moonglow.toml, and the builder-tags example
/// in its `plugins/` folder.
fn plugin_project(name: &str) -> std::path::PathBuf {
    let dir = mg_testkit::scratch_dir(name);
    // (Its answers, beside it: none from an earlier run.)
    let _ = std::fs::remove_file(dir.with_extension("answers.toml"));
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let mut captain = Gff::new(*b"UTC ");
    captain.root.set("Tag", mg_gff::Value::String(b"captain".to_vec()));
    m.set_gff(ResKey::parse("captain", ResType::UTC).unwrap(), &captain).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(
        dir.join("moonglow.toml"),
        "# The team's.\n[plugins.\"example.builder-tags\"]\nprefix = \"KRZ_\"\n",
    )
    .unwrap();
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/plugins/examples/builder-tags");
    let into = dir.join("plugins/builder-tags");
    std::fs::create_dir_all(&into).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(example.join(file), into.join(file)).unwrap();
    }
    dir
}

/// The window on a project of [`plugin_project`]'s, opened, with the
/// fixture plugins installed (none enabled); with the game where `game`.
fn project_harness(dir: &std::path::Path, game: bool) -> Option<Harness<'static, Moonglow>> {
    let mut app = if game {
        let root = mg_testkit::nwn_root()?;
        game_app(&root, None)
    } else {
        app_with(Vec::new())
    };
    app.plugin_dir = Some(plugin_fixtures());
    // (Moonglow's own folder, for the answers: a scratch one beside the
    // project, never in it.)
    app.plugin_answers = Some(dir.with_extension("answers.toml"));
    app.load_plugins();
    app.open_module(dir);
    app.palette_dock = false;
    Some(harness(app, 1200.0, 900.0))
}

fn runs(h: &Harness<'_, Moonglow>, id: &str) -> bool {
    h.state().enabled_plugins().iter().any(|p| p.manifest.id == id)
}

/// The project's plugins' folder changing while it is open (a pull): its
/// plugins are read again, a changed one is off and asked about, a new
/// one asked about too, and Allow All allows the lot. The project copied
/// elsewhere runs them as allowed, unasked.
#[test]
fn a_project_s_plugins_changed_while_it_is_open_are_asked_about() {
    let dir = plugin_project("ui-project-plugins-watched");
    let id = "example.builder-tags";
    let mut h = project_harness(&dir, false).unwrap();
    h.run();
    h.get_by_label("Allow").click();
    h.run();
    assert!(runs(&h, id));
    assert!(!h.state_mut().project_plugins_changed(), "nothing changed");
    // A pull: other code for it, and a plugin new to the project.
    let main = dir.join("plugins/builder-tags/main.luau");
    let code = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{code}\n-- pulled\n")).unwrap();
    let hello = dir.join("plugins/hello");
    std::fs::create_dir_all(&hello).unwrap();
    let example =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples/hello");
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(example.join(file), hello.join(file)).unwrap();
    }
    assert!(h.state_mut().project_plugins_changed());
    h.run();
    assert!(!runs(&h, id), "changed: off until allowed again");
    let mut asking = h.state().plugins.project_asking.clone();
    asking.sort();
    assert_eq!(asking, ["example.builder-tags", "example.hello"]);
    assert!(
        h.state()
            .log
            .entries
            .iter()
            .any(|(_, m)| m.starts_with("The project's plugins changed in"))
    );
    h.get_by_label("Allow All").click();
    h.run();
    assert!(h.state().plugins.project_asking.is_empty());
    assert!(runs(&h, id) && runs(&h, "example.hello"));
    // The project copied elsewhere: the same plugins, allowed as they are,
    // run without a question.
    let copy = mg_testkit::scratch_dir("ui-project-plugins-copied");
    let answers = dir.with_extension("answers.toml");
    fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            let target = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy_dir(&e.path(), &target);
            } else {
                std::fs::copy(e.path(), target).unwrap();
            }
        }
    }
    copy_dir(&dir, &copy);
    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(plugin_fixtures());
    app.plugin_answers = Some(answers);
    app.load_plugins();
    app.open_module(&copy);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    assert!(h.state().plugins.project_asking.is_empty());
    assert!(runs(&h, id) && runs(&h, "example.hello"));
}

/// What a project's plugin's events were allowed is the allowance of that
/// code: the plugin changed (a pull) and allowed again asks its questions
/// again, and nothing is kept for the new code that it was not given.
/// (What the old code was allowed answered the new code's question of the
/// same wording, unasked, and was then kept under the new code's name.)
#[test]
fn a_changed_project_plugin_s_events_ask_again() {
    let dir = plugin_project("ui-project-plugin-grants");
    let asks = dir.join("plugins/asks");
    std::fs::create_dir_all(&asks).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(plugin_fixtures().join("asks").join(file), asks.join(file)).unwrap();
    }
    let mut h = project_harness(&dir, false).unwrap();
    h.run();
    h.get_by_label("Allow All").click();
    h.run();
    assert!(runs(&h, "test.asks"));
    let said = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let log = h.state().log.entries.iter().map(|(_, m)| m.clone());
        log.filter(|m| m.starts_with("Asks: ")).collect()
    };
    let key = ResKey::parse("captain", ResType::UTC).unwrap();
    let mut n = 0;
    let mut save_changed = |h: &mut Harness<'_, Moonglow>| {
        n += 1;
        let mut captain = Gff::new(*b"UTC ");
        captain.root.set("Tag", mg_gff::Value::String(format!("captain_{n}").into_bytes()));
        h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
            "A captain",
            vec![mg_edit::Edit::SetResource { key, data: Some(captain.to_bytes().unwrap()) }],
        )));
        h.run_steps(2);
        h.state_mut().actions.push(mg_ui::Action::Save);
        h.run_steps(6);
    };
    // Asked and answered yes; the next save is not asked.
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::Yes));
    save_changed(&mut h);
    save_changed(&mut h);
    assert_eq!(said(&h), ["Asks: noted"; 2]);
    assert_eq!(h.state().plugin_grants("test.asks"), 1);
    let kept = h.state().settings.plugin_grants.clone();
    // A pull changes its code; it is allowed again.
    let main = asks.join("main.luau");
    let code = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{code}\n-- pulled\n")).unwrap();
    assert!(h.state_mut().project_plugins_changed());
    h.run();
    assert_eq!(h.state().plugins.project_asking, ["test.asks"]);
    h.get_by_label("Allow").click();
    h.run();
    assert!(runs(&h, "test.asks"));
    // Its question is asked again: a no this time is a no.
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::No));
    save_changed(&mut h);
    assert!(h.state().plugins.answers.is_empty(), "the changed plugin asked");
    assert_eq!(said(&h).last().unwrap(), "Asks: not noted");
    h.run_steps(2);
    assert_eq!(h.state().settings.plugin_grants, kept, "nothing kept for the new code");
}

/// The plugin harness with `test.asks` installed from a copy of its own
/// (whose code a test may edit), enabled; and its code's file.
fn asks_installed(name: &str) -> (Harness<'static, Moonglow>, ResKey, std::path::PathBuf) {
    let (mut h, key) = plugin_harness(name, false).unwrap();
    let plugins = mg_testkit::scratch_dir(&format!("{name}-plugins"));
    let asks = plugins.join("asks");
    std::fs::create_dir_all(&asks).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(plugin_fixtures().join("asks").join(file), asks.join(file)).unwrap();
    }
    h.state_mut().plugin_dir = Some(plugins);
    h.state_mut().load_plugins();
    h.run();
    h.state_mut().enable_plugin("test.asks", true);
    (h, key, asks.join("main.luau"))
}

/// What `test.asks` said of the saves, in order.
fn asks_said(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let log = h.state().log.entries.iter().map(|(_, m)| m.clone());
    log.filter(|m| m.starts_with("Asks: ")).collect()
}

/// Changes the guard (its tag the `n`th) and saves, which `test.asks`
/// acts on; until the window has done what the save started.
fn save_guard(h: &mut Harness<'_, Moonglow>, key: ResKey, n: usize) {
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(format!("guard_{n}").into_bytes()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A guard",
        vec![mg_edit::Edit::SetResource { key, data: Some(guard.to_bytes().unwrap()) }],
    )));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(h);
}

/// Edits an installed plugin's code by hand, under the same version.
fn edit_by_hand(main: &std::path::Path, mark: &str) {
    let code = std::fs::read_to_string(main).unwrap();
    std::fs::write(main, format!("{code}\n-- {mark}\n")).unwrap();
}

/// What an installed plugin's events were allowed is the allowance of its
/// code, as a project's plugin's is: installed fresh it asks; edited by
/// hand under the same version, it asks again. (Its grants were kept by
/// id and version, so the edited code was answered from the old code's.)
#[test]
fn an_installed_plugin_edited_by_hand_asks_again() {
    let (mut h, key, main) = asks_installed("ui-plugin-installed-edited");
    assert_eq!(h.state().plugin_grants("test.asks"), 0);
    // Installed fresh: asked (a no is a no, and not kept), asked again and
    // answered yes; the next save is not asked.
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::No));
    save_guard(&mut h, key, 1);
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::Yes));
    save_guard(&mut h, key, 2);
    save_guard(&mut h, key, 3);
    assert_eq!(asks_said(&h), ["Asks: not noted", "Asks: noted", "Asks: noted"]);
    assert!(!h.state().busy());
    assert_eq!(h.state().plugin_grants("test.asks"), 1);
    // Edited by hand: asked again, and a no this time is a no.
    edit_by_hand(&main, "edited");
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::No));
    save_guard(&mut h, key, 4);
    assert_eq!(asks_said(&h).last().unwrap(), "Asks: not noted", "the edited plugin asked");
}

/// What an installed plugin was allowed under its id and version (as
/// Moonglow before 4.0.0 kept it) is carried over to its code as it is at
/// its first event, once: it is not asked, and its grants are then its
/// code's. The old record is gone, so code changed after that asks, after
/// a restart too.
#[test]
fn an_installed_plugin_s_grants_by_version_are_carried_over_once() {
    let (mut h, key, main) = asks_installed("ui-plugin-installed-carried");
    // What an earlier Moonglow kept: the question answered yes, by
    // version. (The question as asked, from an answer given now.)
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::Yes));
    save_guard(&mut h, key, 1);
    h.state_mut().forget_plugin_session();
    let old = "test.asks 0.0.1".to_string();
    let grants = &mut h.state_mut().settings.plugin_grants;
    assert_eq!(grants.len(), 1);
    grants[0].0 = old.clone();
    // Moonglow started again: not asked.
    save_guard(&mut h, key, 2);
    assert_eq!(asks_said(&h), ["Asks: noted"; 2]);
    assert!(!h.state().busy());
    let names: Vec<String> =
        h.state().settings.plugin_grants.iter().map(|(p, _, _)| p.clone()).collect();
    assert_eq!(names.len(), 1);
    assert!(names[0].starts_with("test.asks sha256:"), "under its code's digest: {names:?}");
    // Its code edited, and Moonglow started again: the old record is not
    // carried over a second time.
    edit_by_hand(&main, "edited");
    h.state_mut().forget_plugin_session();
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::No));
    save_guard(&mut h, key, 3);
    assert_eq!(asks_said(&h).last().unwrap(), "Asks: not noted", "the edited plugin asked");
    assert!(h.state().settings.plugin_grants.iter().all(|(p, _, _)| *p != old));
}

/// Decide Later holds until the project is next opened: a change in the
/// plugins' folder that is not the plugin's (a test fixture touched, an
/// editor's hidden swap file, another plugin added) does not bring the
/// question about it back, as it did within seconds; its own code
/// changed does, and so does opening the project again.
#[test]
fn decide_later_holds_while_the_plugins_folder_changes() {
    let dir = plugin_project("ui-project-plugins-put-off");
    let id = "example.builder-tags";
    let mut h = project_harness(&dir, false).unwrap();
    h.run();
    assert_eq!(h.state().plugins.project_asking, [id]);
    h.get_by_label("Decide Later").click();
    h.run();
    assert!(h.state().plugins.project_asking.is_empty());
    // What no plugin's digest reads: the folder is as it was.
    let plugin = dir.join("plugins/builder-tags");
    std::fs::create_dir_all(plugin.join("tests/fixtures")).unwrap();
    std::fs::write(plugin.join("tests/fixtures/area.are"), b"a fixture").unwrap();
    std::fs::write(plugin.join(".main.luau.swp"), b"a swap file").unwrap();
    std::fs::create_dir_all(dir.join("plugins/.git/objects")).unwrap();
    std::fs::write(dir.join("plugins/.git/objects/pack"), b"a nested checkout").unwrap();
    assert!(!h.state_mut().project_plugins_changed(), "nothing a plugin is made of changed");
    assert!(h.state().plugins.project_asking.is_empty());
    // Another plugin comes (a pull): it is asked about, the one put off
    // is not.
    let hello = dir.join("plugins/hello");
    std::fs::create_dir_all(&hello).unwrap();
    let example =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples/hello");
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(example.join(file), hello.join(file)).unwrap();
    }
    assert!(h.state_mut().project_plugins_changed());
    assert_eq!(h.state().plugins.project_asking, ["example.hello"]);
    h.run();
    h.get_by_label("Decide Later").click();
    h.run();
    // The plugin put off changes itself: asked about again, it alone.
    let main = plugin.join("main.luau");
    let code = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{code}\n-- pulled\n")).unwrap();
    assert!(h.state_mut().project_plugins_changed());
    assert_eq!(h.state().plugins.project_asking, [id]);
    h.run();
    h.get_by_label("Decide Later").click();
    h.run();
    assert!(!runs(&h, id) && !runs(&h, "example.hello"), "put off is off");
    // The project opened again: both.
    h.state_mut().open_module(&dir);
    h.run();
    let mut asking = h.state().plugins.project_asking.clone();
    asking.sort();
    assert_eq!(asking, [id, "example.hello"]);
}

/// A project's plugins are asked about when it is opened, with what each
/// adds and keeps; none runs until allowed, and the answer is kept by the
/// plugin's content in the builder's own file: a change asks again, a no
/// stays a no, and Decide Later asks at the next opening.
#[test]
fn a_project_s_plugins_are_asked_about_when_it_is_opened() {
    let dir = plugin_project("ui-project-plugins");
    let id = "example.builder-tags";
    let mut h = project_harness(&dir, false).unwrap();
    h.run();
    assert_eq!(h.state().plugins.project_asking, [id]);
    h.get_by_label("This Project Comes with Plugins");
    h.get_by_label_contains("Its folder plugins/ holds plugins the team shares");
    h.get_by_label("Builder tags 1.0.0");
    h.get_by_label("Command: Prefix Tags (right-click: creature, placeable)");
    h.get_by_label("Check: Tags begin with the team's prefix");
    h.get_by_label(
        "Settings the team shares (the project's moonglow.toml): Team prefix, Checked, Longest tag",
    );
    h.get_by_label("Settings of yours for this project: Your code");
    assert!(!runs(&h, id), "not before it is allowed");
    assert!(!h.state().plugin_commands().iter().any(|c| c.plugin == id));
    // Put off: still off, and asked at the next opening.
    h.get_by_label("Decide Later").click();
    h.run();
    assert!(h.state().plugins.project_asking.is_empty() && !runs(&h, id));
    assert!(h.query_by_label("This Project Comes with Plugins").is_none());
    h.state_mut().open_module(&dir);
    h.run();
    assert_eq!(h.state().plugins.project_asking, [id]);
    // Allowed: it runs, its commands are there, and it is not asked again.
    h.get_by_label("Allow").click();
    h.run();
    assert!(runs(&h, id));
    assert!(h.state().plugin_commands().iter().any(|c| c.plugin == id && c.title == "Prefix Tags"));
    // Kept in Moonglow's own folder, by the project and the plugin's
    // content; nothing written into the project.
    let kept = std::fs::read_to_string(dir.with_extension("answers.toml")).unwrap();
    assert!(kept.contains("plugin = \"example.builder-tags\""), "{kept}");
    assert!(kept.contains("allow = true") && kept.contains("digest = \"sha256:"), "{kept}");
    assert!(!dir.join(".moonglow").exists(), "nothing in the project");
    assert!(
        h.state()
            .log
            .entries
            .iter()
            .any(|(_, m)| m.starts_with("The project's plugin Builder tags 1.0.0 is allowed"))
    );
    h.state_mut().open_module(&dir);
    h.run();
    assert!(h.state().plugins.project_asking.is_empty() && runs(&h, id));
    // Changed (a pull brought other code): off, and asked again.
    let main = dir.join("plugins/builder-tags/main.luau");
    let code = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{code}\n-- changed\n")).unwrap();
    h.state_mut().open_module(&dir);
    h.run();
    assert!(!runs(&h, id));
    h.get_by_label("Changed since you allowed 1.0.0: it is off until you allow it again.");
    h.get_by_label("Don't Allow").click();
    h.run();
    assert!(!runs(&h, id));
    // A no stays a no: not asked again, and listed as off.
    h.state_mut().open_module(&dir);
    h.run();
    assert!(h.state().plugins.project_asking.is_empty());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    settle(&mut h);
    h.get_by_label("This Project's Plugins").scroll_to_me();
    h.run();
    h.get_by_label("You said no: it is off.");
    // Enabled from the Plugins tab: allowed as it is now.
    h.get_by_label("Builder tags 1.0.0").click();
    h.run();
    assert!(runs(&h, id));
    h.get_by_label("Allowed, as it is now: it runs.");
    // Closed, the project's plugins go with it.
    h.state_mut().close();
    h.run();
    assert!(!h.state().plugins.installed.iter().any(|i| i.project));
}

/// A project that comes with answers of its own (a committed
/// `.moonglow/user.toml` with its plugin "allowed", digest and all) allows
/// nothing: the section is said in the log, and the plugin is asked about.
#[test]
fn answers_a_project_carries_are_not_taken() {
    let dir = plugin_project("ui-project-plugins-carried");
    let example = dir.join("plugins/builder-tags");
    let digest = mg_plugin::Plugin::load_project(&example).unwrap().digest().unwrap().to_string();
    let claim = format!(
        "[project_plugins]\n\"example.builder-tags\" = {{ allow = true, version = \"1.0.0\", \
         digest = {digest:?} }}\n"
    );
    mg_module::project_file::ProjectFile::write_user(&dir, &claim).unwrap();
    let mut h = project_harness(&dir, false).unwrap();
    h.run();
    assert_eq!(h.state().plugins.project_asking, ["example.builder-tags"]);
    assert!(!runs(&h, "example.builder-tags"));
    h.get_by_label("This Project Comes with Plugins");
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Warning
            && m.starts_with(".moonglow/user.toml:1: [project_plugins] is not read")),
        "{log:#?}"
    );
}

/// A project's plugin and an installed one of the same id: while the
/// project is open and its own is allowed, that one runs in its stead.
#[test]
fn a_project_s_plugin_stands_in_for_one_installed_of_its_id() {
    let dir = plugin_project("ui-project-plugins-shadow");
    let plugins = mg_testkit::scratch_dir("ui-project-plugins-shadow-installed");
    let installed = plugins.join("builder-tags");
    std::fs::create_dir_all(&installed).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(dir.join("plugins/builder-tags").join(file), installed.join(file)).unwrap();
    }
    let mut h = project_harness(&dir, false).unwrap();
    h.state_mut().plugin_dir = Some(plugins);
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("example.builder-tags", true);
    h.run();
    let ours = |h: &Harness<'_, Moonglow>| -> Vec<bool> {
        h.state().enabled_plugins().iter().map(|p| p.is_project()).collect()
    };
    assert_eq!(ours(&h), [false], "the installed one, until the project's is allowed");
    h.get_by_label("Allow").click();
    h.run();
    assert_eq!(ours(&h), [true], "the project's, in its stead");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    settle(&mut h);
    h.get_by_label_contains("The project has a plugin of this id, which runs in its stead");
}

/// A plugin's settings in their form: each kept where its scope says (the
/// team's in moonglow.toml, the builder's own in .moonglow/user.toml,
/// the user's in Moonglow's settings), the rest of each file as it was;
/// Defaults takes them out again.
#[test]
fn a_plugin_s_settings_are_edited_in_their_form() {
    let dir = plugin_project("ui-plugin-settings-form");
    let id = "example.builder-tags";
    let mut h = project_harness(&dir, false).unwrap();
    h.run();
    h.get_by_label("Allow").click();
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    settle(&mut h);
    h.get_by_label("This Project's Plugins").scroll_to_me();
    h.run();
    h.get_by_label("Settings…").click();
    h.run();
    h.get_by_label("Settings: Builder tags");
    for label in ["Team prefix", "Checked", "Longest tag", "Your code", "Report as errors"] {
        h.get_by_label(label);
    }
    assert_eq!(h.get_all_by_label("the team's").count(), 3, "prefix, kinds, longest");
    assert_eq!(h.get_all_by_label("yours, for this project").count(), 1);
    {
        let form = h.state().plugins.settings_form.clone().unwrap();
        assert_eq!(form.values["prefix"], mg_plugin::SettingValue::Text("KRZ_".into()));
        assert_eq!(form.values["max_length"], mg_plugin::SettingValue::Int(32));
    }
    // Changed in the form, and saved.
    {
        let form = h.state_mut().plugins.settings_form.as_mut().unwrap();
        let text = |t: &str| mg_plugin::SettingValue::Text(t.into());
        form.values.insert("prefix".into(), text("QQ_"));
        form.values.insert("code".into(), text("ab"));
        form.values.insert("kinds".into(), text("creatures"));
        form.values.insert("strict".into(), mg_plugin::SettingValue::Bool(true));
    }
    h.run();
    apart(&h, "Save").click();
    h.run();
    assert!(h.state().plugins.settings_form.is_none());
    let team = std::fs::read_to_string(dir.join("moonglow.toml")).unwrap();
    assert_eq!(
        team,
        "# The team's.\n[plugins.\"example.builder-tags\"]\nprefix = \"QQ_\"\nkinds = \"creatures\"\n"
    );
    let own = std::fs::read_to_string(dir.join(".moonglow/user.toml")).unwrap();
    assert!(own.contains("[plugins.\"example.builder-tags\"]\ncode = \"ab\"\n"), "{own}");
    assert_eq!(h.state().settings.plugin_settings[id]["strict"], serde_json::json!(true));
    let s = h.state().plugin_settings(h.state().project_plugins()[0]);
    assert_eq!(s.values["code"], mg_plugin::SettingValue::Text("ab".into()));
    assert!(h.state().log.entries.iter().any(|(_, m)| m
        == "Builder tags: Team prefix is \"QQ_\" (the team's, in the project's moonglow.toml)"));
    // Defaults: each taken out of where it was kept.
    h.state_mut().open_plugin_settings(id);
    h.run();
    h.get_by_label("Defaults").click();
    h.run();
    apart(&h, "Save").click();
    h.run();
    // (The table stays, for the comment over it.)
    assert_eq!(
        std::fs::read_to_string(dir.join("moonglow.toml")).unwrap(),
        "# The team's.\n[plugins.\"example.builder-tags\"]\n"
    );
    assert!(!h.state().settings.plugin_settings.contains_key(id));
    // A .mod has no project: those of the project's scopes can't be set.
    let other = mg_testkit::scratch_dir("ui-plugin-settings-mod");
    let path = sample_module(&other);
    h.state_mut().open_module(&path);
    h.state_mut().plugin_dir = Some(dir.join("plugins"));
    h.state_mut().load_plugins();
    h.state_mut().open_plugin_settings(id);
    h.run();
    let prefix = h.state().plugins.settings_form.as_ref().unwrap().values["prefix"].clone();
    assert_eq!(prefix, mg_plugin::SettingValue::Text(String::new()), "its default");
}

/// A value Tidy Up moves out of the project's file into the user's own
/// is kept there though the tidy fails further on (here the builder's
/// own project file can't be written): it was out of the project's file
/// and in neither place, as with `mg plugin tidy` (the review's C23).
#[cfg(unix)]
#[test]
fn a_setting_moved_by_tidy_up_is_kept_when_the_tidy_fails_further_on() {
    use std::os::unix::fs::PermissionsExt;
    let dir = plugin_project("ui-plugin-tidy-fails");
    let plugins = dir.join("installed");
    let one = plugins.join("one");
    std::fs::create_dir_all(&one).unwrap();
    std::fs::write(
        one.join("plugin.cfg"),
        "[plugin]\nid = \"a.one\"\nname = \"One\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \
         \"MIT\"\n\n[setting]\nid = \"name\"\nlabel = \"Name\"\nscope = \"user\"\n",
    )
    .unwrap();
    std::fs::write(one.join("main.luau"), "local mg = require(\"@moonglow\")\n").unwrap();
    let team = dir.join("moonglow.toml");
    std::fs::write(&team, "[plugins.\"a.one\"]\nname = \"mine\"\n").unwrap();
    let own = dir.join(".moonglow");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("user.toml"), "[plugins.\"a.one\"]\nlost = 1\n").unwrap();
    let values = dir.with_extension("values.json");
    let _ = std::fs::remove_file(&values);
    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(plugins);
    app.plugin_answers = Some(dir.with_extension("answers.toml"));
    app.plugin_values = Some(values.clone());
    app.load_plugins();
    app.open_module(&dir);
    std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o555)).unwrap();
    // (Who may write anywhere, the administrator, is not held by it.)
    let held = std::fs::write(own.join("probe"), b"").is_err();
    app.tidy_plugin_settings("a.one");
    std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o755)).unwrap();
    if !held {
        return;
    }
    let log = &app.log.entries;
    assert!(log.iter().any(|(_, m)| m.starts_with("One: not tidied: ")), "{log:?}");
    assert!(!std::fs::read_to_string(&team).unwrap().contains("mine"), "out of the team's file");
    let mine = mg_plugin::SettingValue::Text("mine".into());
    let kept = mg_plugin::settings::user_values(&app.settings.plugin_settings, "a.one");
    assert_eq!(kept.get("name"), Some(&mine), "held by the window");
    let written = mg_plugin::settings::read_user(&values).unwrap();
    let kept = mg_plugin::settings::user_values(&written, "a.one");
    assert_eq!(kept.get("name"), Some(&mine), "and in the user's own file");
}

/// The user's settings file shared with `mg` there and unreadable: what
/// it keeps is unknown, and nothing of Moonglow's own copy is said to be
/// kept wrong (the review's C-11: the copy's were said).
#[test]
fn an_unreadable_settings_file_says_nothing_of_moonglow_s_copy() {
    let dir = plugin_project("ui-plugin-settings-unreadable");
    let plugins = dir.join("installed");
    let one = plugins.join("one");
    std::fs::create_dir_all(&one).unwrap();
    std::fs::write(
        one.join("plugin.cfg"),
        "[plugin]\nid = \"a.one\"\nname = \"One\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \
         \"MIT\"\n\n[setting]\nid = \"name\"\nlabel = \"Name\"\nscope = \"user\"\n",
    )
    .unwrap();
    std::fs::write(one.join("main.luau"), "local mg = require(\"@moonglow\")\n").unwrap();
    let values = dir.with_extension("values.json");
    std::fs::write(&values, "{ not json").unwrap();
    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(plugins);
    app.plugin_answers = Some(dir.with_extension("answers.toml"));
    app.plugin_values = Some(values);
    let lost = [("lost".to_string(), serde_json::json!(1))].into_iter().collect();
    app.settings.plugin_settings.insert("a.one".into(), lost);
    app.load_plugins();
    app.open_module(&dir);
    let p = (app.plugins.installed.iter())
        .filter_map(|i| i.plugin.as_ref().ok())
        .find(|p| p.manifest.id == "a.one")
        .cloned()
        .expect("the plugin");
    let faults = app.plugin_settings_faults(&p);
    assert!(!faults.iter().any(|f| f.contains("\"lost\"")), "{faults:?}");
}

/// The kinds of setting API 0.5 added, in the form: a number with a
/// fraction, a list (of choices, and free), a color, text held to a
/// pattern and a folder chosen by Choose…; kept, those of scope `user`, in
/// the file shared with `mg`. What is kept wrong is tidied by Tidy Up.
#[test]
fn a_plugin_s_settings_of_every_kind_are_edited_and_tidied() {
    let dir = plugin_project("ui-plugin-settings-kinds");
    let plugins = dir.join("installed");
    let kinds = plugins.join("kinds");
    std::fs::create_dir_all(&kinds).unwrap();
    std::fs::write(
        kinds.join("plugin.cfg"),
        "[plugin]\nid = \"test.kinds\"\nname = \"Kinds\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \
         \"MIT\"\n\n[setting]\nid = \"scale\"\ntype = \"float\"\nmin = 0\nmax = 4\ndefault = 1.5\n\n\
         [setting]\nid = \"objects\"\ntype = \"list\"\nchoices = \"creature, door, placeable\"\n\
         default = \"door\"\n\n[setting]\nid = \"words\"\ntype = \"list\"\n\n[setting]\nid = \
         \"tint\"\ntype = \"color\"\ndefault = \"#336699\"\n\n[setting]\nid = \"code\"\npattern = \
         \"[a-z]{2}\"\ndefault = \"ab\"\n\n[setting]\nid = \"out\"\ntype = \"path\"\npick = \
         \"folder\"\n\n[setting]\nid = \"most\"\ntype = \"int\"\nmax = 9\nscope = \"project\"\n",
    )
    .unwrap();
    std::fs::write(kinds.join("main.luau"), "local mg = require(\"@moonglow\")\n").unwrap();
    // (Kept wrong in the team's file: of no kind, and of no setting.)
    let team = dir.join("moonglow.toml");
    let text = std::fs::read_to_string(&team).unwrap();
    std::fs::write(&team, format!("{text}\n[plugins.\"test.kinds\"]\nmost = 40\nlost = 1\n"))
        .unwrap();
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let values = dir.with_extension("values.json");
    let _ = std::fs::remove_file(&values);
    let mut app = app_with(Vec::new());
    app.dialogs = Box::new(NoDialogs { folders: vec![out.clone()], ..Default::default() });
    app.plugin_dir = Some(plugins.clone());
    app.plugin_answers = Some(dir.with_extension("answers.toml"));
    app.plugin_values = Some(values.clone());
    app.load_plugins();
    app.open_module(&dir);
    app.plugins.project_asking.clear();
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.state_mut().open_plugin_settings("test.kinds");
    h.run();
    h.get_by_label("Settings: Kinds");
    for label in ["scale", "objects", "words", "tint", "code", "out", "creature", "door"] {
        assert!(h.query_all_by_label(label).next().is_some(), "{label}");
    }
    h.get_by_label("2 values kept are not as the plugin declares them.");
    // A folder chosen for the folder's path. (The form's buttons clicked by
    // their action, as search.rs clicks its: the window is centered, and a
    // pointer's click where a button was a frame before missed it on CI's
    // Windows, even hovered first.)
    h.get_by_label("Choose…").click_accesskit();
    h.run();
    {
        let form = h.state_mut().plugins.settings_form.as_mut().unwrap();
        let v = &form.values;
        assert_eq!(
            v["out"],
            mg_plugin::SettingValue::Text(out.to_string_lossy().replace('\\', "/"))
        );
        assert_eq!(v["scale"], mg_plugin::SettingValue::Float(1.5));
        assert_eq!(v["objects"], mg_plugin::SettingValue::List(vec!["door".into()]));
        form.values.insert("scale".into(), mg_plugin::SettingValue::Float(2.25));
        form.values.insert(
            "words".into(),
            mg_plugin::SettingValue::List(vec!["one".into(), "".into(), "two".into()]),
        );
        form.values.insert("code".into(), mg_plugin::SettingValue::Text("xyz".into()));
    }
    h.run();
    h.get_by_label_contains("does not match its pattern");
    // Tidy Up: the wrong ones out of the team's file.
    h.get_by_label("Tidy Up").click_accesskit();
    h.run();
    let now = std::fs::read_to_string(&team).unwrap();
    assert!(!now.contains("most = 40") && !now.contains("lost"), "{now}");
    assert!(h.query_by_label_contains("not as the plugin declares").is_none());
    {
        let form = h.state_mut().plugins.settings_form.as_mut().unwrap();
        form.values.insert("scale".into(), mg_plugin::SettingValue::Float(2.25));
        form.values.insert(
            "words".into(),
            mg_plugin::SettingValue::List(vec!["one".into(), "".into(), "two".into()]),
        );
    }
    h.run();
    apart(&h, "Save").click_accesskit();
    h.run();
    // Kept in the file shared with mg, the list's empty lines left out.
    let kept: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&values).unwrap()).unwrap();
    assert_eq!(kept["test.kinds"]["scale"], serde_json::json!(2.25));
    assert_eq!(kept["test.kinds"]["words"], serde_json::json!(["one", "two"]));
    let p =
        h.state().plugins.installed.iter().find_map(|i| i.plugin.as_ref().ok()).cloned().unwrap();
    assert_eq!(h.state().plugin_settings(&p).values["scale"], mg_plugin::SettingValue::Float(2.25));
}

/// ctx.settings in the window: a command's settings are kept when it is
/// done, and a check reads them (the team's prefix, the user's strictness).
#[test]
fn a_plugin_reads_and_sets_its_settings_in_the_window() {
    let dir = plugin_project("ui-plugin-ctx-settings");
    let Some(mut h) = project_harness(&dir, true) else {
        eprintln!("skipped: no game install");
        return;
    };
    h.run();
    h.get_by_label("Allow").click();
    h.run();
    let id = "example.builder-tags";
    // Its command asks for the code, and sets it.
    let values = std::collections::BTreeMap::from([("code".to_string(), serde_json::json!("zz"))]);
    h.state_mut().plugins.answers.push_back(Some(mg_plugin::Answer::Values(values)));
    h.state_mut().run_plugin_command(id, "remember-code");
    h.run_steps(4);
    let own = std::fs::read_to_string(dir.join(".moonglow/user.toml")).unwrap();
    assert!(own.contains("code = \"zz\""), "{own}");
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "Builder tags: Your code is \"zz\" (yours, for this project, in its .moonglow/user.toml)"));
    // Its check, with the team's prefix and the user's strictness.
    h.state_mut().settings.plugin_settings.insert(
        id.into(),
        std::collections::BTreeMap::from([("strict".to_string(), serde_json::json!(true))]),
    );
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Error
            && m.contains("captain.utc › Tag: tag \"captain\" does not begin with KRZ_")),
        "{log:#?}"
    );
}

/// A module (kept in one file) with an area tagged TAVERN, opened with the
/// example plugins installed and House rules enabled.
fn house_rules_harness(name: &str) -> Harness<'static, Moonglow> {
    let dir = mg_testkit::scratch_dir(name);
    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    let mut a = ifo::MOD_AREA_LIST.new_item();
    a.write(&ifo::mod_area_list::AREA_NAME, ResRef::from_str("tavern").unwrap());
    info.root.items_mut(&ifo::MOD_AREA_LIST).push(a);
    m.set_info(&info).unwrap();
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tag", mg_gff::Value::String(b"TAVERN".to_vec()));
    m.set(ResKey::parse("tavern", ResType::ARE).unwrap(), are.to_bytes().unwrap());
    let path = dir.join("rules.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.palette_dock = false;
    app.plugin_dir = Some(example_plugins());
    app.load_plugins();
    app.enable_plugin("example.house-rules", true);
    harness(app, 1200.0, 900.0)
}

fn set_area_tag(h: &mut Harness<'_, Moonglow>, area: &str, tag: &str) {
    let edit = mg_edit::Edit::SetField {
        key: ResKey::parse(area, ResType::ARE).unwrap(),
        path: mg_edit::GffPath::root(),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(tag.as_bytes().to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![edit])));
    h.run_steps(2);
}

/// A plugin that refuses what a save would write stops it before anything
/// is written, says why, and offers its fix; made, the save is asked
/// again, and goes on.
#[test]
fn a_plugin_refuses_a_save_and_says_why() {
    let mut h = house_rules_harness("ui-plugin-save-refused");
    h.run();
    let saved = |h: &Harness<'_, Moonglow>| !h.state().ws.as_ref().unwrap().is_modified();
    set_area_tag(&mut h, "tavern", "INN");
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    assert!(!saved(&h), "nothing written");
    h.get_by_label("Not Saved");
    h.get_by_label("Refused");
    h.get_by_label_contains("its tag was TAVERN, now INN: players' places are kept by it");
    assert!(h.query_by_label("Save Anyway").is_none(), "a refusal is not saved anyway");
    // Its fix: made (a step of Undo), and the save asked again: it goes on.
    h.get_by_label("Put back TAVERN").click();
    h.run_steps(4);
    assert_eq!(area_tag(&mut h, "tavern"), "TAVERN");
    assert!(h.state().plugins.save.held.is_none());
    assert!(saved(&h), "saved once the fix was made");
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "House rules: fixed: Put back TAVERN"));
    // Close, without the fix: not saved, and the log says why.
    set_area_tag(&mut h, "tavern", "INN");
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    h.get_by_label("Close").click();
    h.run_steps(2);
    assert!(!saved(&h));
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Error
            && m == "House rules: tavern.are: its tag was TAVERN, now INN: players' places are kept by it"),
        "{log:#?}"
    );
    // Save As (to another place) is asked about as Save is: refused,
    // nothing is written there.
    let elsewhere = mg_testkit::scratch_dir("ui-plugin-save-as").join("copy.mod");
    let _ = std::fs::remove_file(&elsewhere);
    h.state_mut().actions.push(mg_ui::Action::SaveAt(ModuleLocation::Archive(elsewhere.clone())));
    h.run_steps(3);
    h.get_by_label("Refused");
    assert!(!elsewhere.exists(), "nothing written there");
    h.get_by_label("Close").click();
    h.run_steps(2);
    let folder = elsewhere.with_extension("v1");
    h.state_mut().dialogs =
        Box::new(NoDialogs { folders: vec![folder.clone()], ..Default::default() });
    h.state_mut().actions.push(mg_ui::Action::SaveAsFolderDialog);
    h.run_steps(3);
    h.get_by_label("Refused");
    assert!(!folder.exists());
    assert!(h.state().has_unsaved_work());
    h.get_by_label("Close").click();
    settle(&mut h);
    let project = elsewhere.with_extension("project");
    h.state_mut().dialogs =
        Box::new(NoDialogs { folders: vec![project.clone()], ..Default::default() });
    h.state_mut().actions.push(mg_ui::Action::SaveAsProjectDialog);
    settle(&mut h);
    h.get_by_label("Refused");
    assert!(!project.exists());
    // The time what plugins do at once may take: 5 s, or as Manage
    // Plugins sets it.
    assert_eq!(h.state().plugin_event_budget(), std::time::Duration::from_secs(5));
    h.state_mut().settings.plugin_event_seconds = 12;
    assert_eq!(h.state().plugin_event_budget(), std::time::Duration::from_secs(12));
}

/// A plugin's warning about what a save would write is asked about before
/// the save: Cancel writes nothing, Save Anyway writes it; a save it says
/// nothing of is not held.
#[test]
fn a_plugin_warns_before_a_save() {
    let mut h = house_rules_harness("ui-plugin-save-warned");
    h.run();
    let saved = |h: &Harness<'_, Moonglow>| !h.state().ws.as_ref().unwrap().is_modified();
    // A new area, its tag not upper case.
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tag", mg_gff::Value::String(b"Cellar".to_vec()));
    let key = ResKey::parse("cellar", ResType::ARE).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A cellar",
        vec![mg_edit::Edit::SetResource { key, data: Some(are.to_bytes().unwrap()) }],
    )));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    h.get_by_label("Before Saving");
    h.get_by_label("Warning");
    h.get_by_label("tag Cellar is not upper case");
    h.get_by_label("Make it CELLAR");
    h.get_by_label("Cancel").click();
    h.run_steps(2);
    assert!(!saved(&h), "canceled");
    assert!(h.state().plugins.save.held.is_none());
    // A first save must keep its destination and follow-up through the
    // warning. A second question used to lose the follow-up entirely.
    let path = mg_testkit::scratch_dir("ui-plugin-save-first").join("first.mod");
    h.state_mut().ws.as_mut().unwrap().module.location = None;
    h.state_mut().dialogs = Box::new(NoDialogs { save: vec![path.clone()], ..Default::default() });
    h.state_mut()
        .actions
        .push(mg_ui::Action::SaveThen(Box::new(mg_ui::Action::OpenTab(Tab::Plugins))));
    settle(&mut h);
    h.get_by_label("Save Anyway").click();
    settle(&mut h);
    assert_eq!(h.state().module_path(), Some(path.clone()));
    assert!(path.is_file());
    assert!(h.state().dock.find_tab(&Tab::Plugins).is_some());
    assert!(saved(&h), "saved anyway");
    assert_eq!(area_tag(&mut h, "cellar"), "Cellar");
    // Nothing more to say: the next save is not held.
    set_area_tag(&mut h, "tavern", "TAVERN");
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    assert!(h.state().plugins.save.held.is_none());
    // The Plugins tab says what the plugin does by itself.
    h.get_by_label_contains("before a save, reads each resource it writes (are)");
    h.get_by_label_contains("when objects (waypoint) are pasted: may change them");
}

/// New Script fires `resource-created` (API 0.5's `for = "nss"`): the
/// plugin's edit of the script goes in with it.
#[test]
fn a_new_script_is_made_for_the_plugins_to_see() {
    let plugins = mg_testkit::scratch_dir("ui-plugin-made-script-plugins");
    let dir = plugins.join("made");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.scripts\"\nname = \"Scripts\"\nversion = \"1\"\napi = \"0.5\"\n\
         license = \"MIT\"\n[event]\nid = \"made\"\non = \"resource-created\"\nfor = \"nss\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"
        local mg = require("@moonglow")
        mg.on("made", function(ctx)
            local e = ctx.event
            ctx.edit:write(e.resource, "// header\n" .. ctx.module:text(e.resource))
            ctx.log:info(`{e.resource} by {e.by}`)
        end)
        "#,
    )
    .unwrap();
    let Some((mut h, _)) = plugin_harness("ui-plugin-made-script", false) else { return };
    h.state_mut().plugin_dir = Some(plugins);
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.scripts", true);
    h.run();
    h.state_mut().new_script = Some("fresh".into());
    h.run();
    h.get_by_label("Create").click();
    h.run_steps(3);
    let key = ResKey::parse("fresh", ResType::NSS).unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    let text = String::from_utf8_lossy(ws.module.get(&key).unwrap()).into_owned();
    assert!(text.starts_with("// header\n"), "{text}");
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "Scripts: fresh.nss by new-script"));
}

/// What a plugin does on a resource made (a copy here; a wizard's alike):
/// its edits are part of the making's command, and one Undo takes both
/// back. A plugin that fails leaves the making as core made it.
#[test]
fn a_plugin_edits_what_is_made_in_the_same_undo() {
    let plugins = mg_testkit::scratch_dir("ui-plugin-made-plugins");
    let dir = plugins.join("made");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.made\"\nname = \"Made\"\nversion = \"1\"\napi = \"0.4\"\n\
         license = \"MIT\"\n[event]\nid = \"made\"\non = \"resource-created\"\nfor = \"creature\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"
        local mg = require("@moonglow")
        mg.on("made", function(ctx)
            local e = ctx.event
            local tag = ctx.module:gff(e.resource).Tag
            if tag == "BROKEN" then error("this one breaks") end
            ctx.edit:set(e.resource, "Tag", `{tag}_{e.by}`)
        end)
        "#,
    )
    .unwrap();
    let Some((mut h, key)) = plugin_harness("ui-plugin-made", false) else { return };
    h.state_mut().plugin_dir = Some(plugins);
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.made", true);
    h.run();
    let copy = |h: &mut Harness<'_, Moonglow>, name: &str| {
        h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
        h.run_steps(3);
        h.state_mut().copy_as.as_mut().unwrap().resref = name.into();
        h.run_steps(2);
        h.get_by_label("Create Copy").click();
        h.run_steps(3);
        ResKey::parse(name, ResType::UTC).unwrap()
    };
    let new = copy(&mut h, "guard_two");
    let tag = |h: &mut Harness<'_, Moonglow>, k: &ResKey| -> Option<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let doc = ws.doc(k).ok()?;
        Some(String::from_utf8_lossy(doc.root.string("Tag")?).into_owned())
    };
    assert_eq!(tag(&mut h, &new).as_deref(), Some("gate_guard_copy"));
    let undo = h.state().ws.as_ref().unwrap().can_undo().map(String::from);
    assert_eq!(undo.as_deref(), Some("Copy guard.utc as guard_two.utc"));
    assert!(h.state().log.entries.iter().any(|(_, m)| m
        == "Made: resource-created changed 1 resource with Copy guard.utc as guard_two.utc (one \
            Undo takes both back)"));
    // One Undo: the copy and the plugin's edit of it, both gone.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&new));
    assert_eq!(tag(&mut h, &key).as_deref(), Some("gate_guard"), "the original as it was");
    // A plugin that fails: the copy is made as core makes it, and said.
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(b"BROKEN".to_vec()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Broken",
        vec![mg_edit::Edit::SetResource { key, data: Some(guard.to_bytes().unwrap()) }],
    )));
    h.run_steps(2);
    let other = copy(&mut h, "guard_three");
    assert_eq!(tag(&mut h, &other).as_deref(), Some("BROKEN"));
    let log = &h.state().log.entries;
    assert!(
        log.iter().any(|(l, m)| *l == mg_ui::Level::Error
            && m.contains("this one breaks")
            && m.ends_with("Copy guard.utc as guard_three.utc is made without it")),
        "{log:#?}"
    );
}

/// What a plugin does on objects pasted: its edits are part of the paste,
/// one Undo takes both back, and the core's check of doubled tags comes
/// after it (a tag it made the copy's own is not one).
#[test]
fn a_plugin_edits_what_is_pasted_in_the_same_undo() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("ui-plugin-pasted") else { return };
    // (Options › General › Show duplicate tags warning: off by default.)
    h.state_mut().settings.warn_duplicate_tags = true;
    h.state_mut().plugin_dir = Some(example_plugins());
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("example.house-rules", true);
    h.run_steps(2);
    let git = ResKey::new(area, ResType::GIT);
    let tags = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let g = ws.doc(&git).unwrap();
        let list = g.root.list("WaypointList").unwrap();
        list.iter()
            .map(|w| String::from_utf8_lossy(w.string("Tag").unwrap()).into_owned())
            .collect()
    };
    // The second waypoint, with a tag of its own, copied and pasted.
    let edit = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("WaypointList", 1),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(b"WP_DOOR".to_vec())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Tag", vec![edit])));
    h.run_steps(2);
    let before = tags(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 1)];
    let at = Vec3::new(15.0, 30.0, 0.0);
    let over = screen(&h, area, at);
    h.hover_at(over);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(2);
    let over = screen(&h, area, at);
    h.hover_at(over);
    press(&h, over, true, egui::Modifiers::NONE);
    press(&h, over, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let after = tags(&mut h);
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(after.last().map(String::as_str), Some("WP_DOOR_2"), "the plugin's tag");
    assert!(h.state().tag_clash.is_none(), "no tag doubled: the plugin made it the copy's own");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Paste"));
    assert!(
        h.state()
            .log
            .entries
            .iter()
            .any(|(_, m)| m == "House rules: 1 pasted waypoints have tags of their own")
    );
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(tags(&mut h), before, "one Undo: the paste and the plugin's edit");
}

/// A save that both the claims and a plugin ask about: each is asked once,
/// the claims first; Save Anyway in each, and it is saved.
#[test]
fn a_save_the_claims_and_a_plugin_ask_about_is_asked_once_each() {
    let (_dir, mut app) = claimed_project(
        "ui-claims-and-plugin",
        "[claims]\nfile = \"claims.2da\"\n",
        &claims_table("cd", "claimed"),
    );
    app.plugin_dir = Some(example_plugins());
    app.load_plugins();
    app.enable_plugin("example.house-rules", true);
    let mut h = harness(app, 1000.0, 700.0);
    h.run();
    // Another builder's area changed, and a new area whose tag the plugin
    // warns of.
    h.state_mut().actions.push(rename_start("Market"));
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tag", mg_gff::Value::String(b"Cellar".to_vec()));
    let key = ResKey::parse("cellar", ResType::ARE).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A cellar",
        vec![mg_edit::Edit::SetResource { key, data: Some(are.to_bytes().unwrap()) }],
    )));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    h.get_by_label("Areas Not Yours");
    h.get_by_label("Save Anyway").click();
    h.run_steps(3);
    h.get_by_label("Before Saving");
    h.get_by_label("tag Cellar is not upper case");
    h.get_by_label("Save Anyway").click();
    h.run_steps(3);
    assert!(h.query_by_label("Areas Not Yours").is_none(), "the claims are not asked again");
    assert!(!h.state().has_unsaved_work(), "saved");
}

/// Save Anyway on a Save As (which the claims are not asked about) leaves
/// no "not asked again" behind for them: the next Save that would write
/// another builder's area asks. (It took the flag a Save As's answer had
/// set, and wrote without the question.)
#[test]
fn save_anyway_on_a_save_as_does_not_answer_the_claims_for_the_next_save() {
    let (dir, mut app) = claimed_project(
        "ui-claims-after-save-as",
        "[claims]\nfile = \"claims.2da\"\n",
        &claims_table("cd", "claimed"),
    );
    app.plugin_dir = Some(example_plugins());
    app.load_plugins();
    app.enable_plugin("example.house-rules", true);
    let mut h = harness(app, 1000.0, 700.0);
    h.run();
    // A new area whose tag the plugin warns of; Save As, to where it is.
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tag", mg_gff::Value::String(b"Cellar".to_vec()));
    let key = ResKey::parse("cellar", ResType::ARE).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A cellar",
        vec![mg_edit::Edit::SetResource { key, data: Some(are.to_bytes().unwrap()) }],
    )));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::SaveAt(ModuleLocation::Folder(dir)));
    h.run_steps(3);
    h.get_by_label("Before Saving");
    h.get_by_label("Save Anyway").click();
    h.run_steps(3);
    assert!(!h.state().has_unsaved_work(), "saved");
    // Another builder's area changed, and Save: the claims ask.
    h.state_mut().actions.push(rename_start("Market"));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    h.get_by_label("Areas Not Yours");
    assert!(h.state().has_unsaved_work(), "held");
}

/// A click on the Top Bar's Plugins menu (the Welcome page, with no module
/// open, has a Plugins chapter link too).
fn plugins_menu(h: &mut egui_kittest::Harness<'_, mg_ui::Moonglow>) {
    let link = egui::accesskit::Role::Link;
    h.get_all_by_label("Plugins").find(|n| n.accesskit_node().role() != link).unwrap().click();
}

/// Plugins › Manage Plugins opens the Plugins tab (M4's U29; a dialog
/// before), with no module open too: a document tab named Plugins, brought
/// to the front when open, closed by Ctrl+W and by its tab's menu, and
/// a window of its own where editors open as floating windows; closed, it
/// forgets the install note.
#[test]
fn plugins_is_a_document_tab() {
    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(plugin_fixtures());
    app.load_plugins();
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    let mut h = harness(app, 1280.0, 720.0);
    settle(&mut h);
    assert!(h.state().ws.is_none());
    menu_command(&mut h, "Plugins", "Manage Plugins");
    let path = h.state().dock.find_tab(&Tab::Plugins).expect("the tab");
    assert!(path.surface.is_main(), "docked");
    settle(&mut h);
    h.try_run().unwrap_or_else(|e| panic!("docked, at rest, a frame asks another: {e}"));
    assert_eq!(h.state().active_editor(), Some(&Tab::Plugins));
    h.get_by_label_contains("A plugin adds commands");
    h.get_all_by_role(egui::accesskit::Role::Tab)
        .find(|n| n.accesskit_node().label().as_deref() == Some("Plugins"))
        .expect("named Plugins");
    // Ctrl+W.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    settle(&mut h);
    assert!(h.state().dock.find_tab(&Tab::Plugins).is_none(), "Ctrl+W closes it");
    // As floating windows: a window of its own.
    h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
    menu_command(&mut h, "Plugins", "Manage Plugins");
    let path = h.state().dock.find_tab(&Tab::Plugins).expect("the tab");
    assert!(!path.surface.is_main(), "a window of its own");
    settle(&mut h);
    h.try_run().unwrap_or_else(|e| panic!("floating, at rest, a frame asks another: {e}"));
    // The install note goes with it.
    h.state_mut().plugins.install_note = Some((mg_ui::Level::Info, "Installed".into()));
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Plugins]));
    settle(&mut h);
    assert!(h.state().plugins.install_note.is_none(), "closed, the note forgotten");
}

/// What `plugins_is_a_document_tab`'s words claim, held (M4's U29 review),
/// with the module's tabs reopened or not (Options' Open a module with the
/// tabs it had): Manage Plugins with the tab open brings it to the front
/// (one tab, beside another in front of it, and in a split's other group);
/// its tab's menu closes it.
#[test]
fn plugins_comes_to_the_front_when_open_and_its_tab_s_menu_closes_it() {
    for no_reopen in [false, true] {
        let dir = mg_testkit::scratch_dir("u29f-plugins-front");
        let mut app = app_with(Vec::new());
        app.plugin_dir = Some(plugin_fixtures());
        app.load_plugins();
        app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        app.settings.no_reopen_tabs = no_reopen;
        app.open_module(&sample_module(&dir));
        let mut h = harness(app, 1280.0, 720.0);
        settle(&mut h);
        menu_command(&mut h, "Plugins", "Manage Plugins");
        settle(&mut h);
        // Another tab in front of it in its group.
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Manual));
        settle(&mut h);
        assert_eq!(
            h.state().active_editor(),
            Some(&Tab::Manual),
            "{no_reopen}: the manual in front"
        );
        menu_command(&mut h, "Plugins", "Manage Plugins");
        settle(&mut h);
        assert_eq!(
            h.state().active_editor(),
            Some(&Tab::Plugins),
            "{no_reopen}: brought to the front"
        );
        let count = |h: &Harness<'_, mg_ui::Moonglow>| {
            h.state().dock.iter_all_tabs().filter(|(_, t)| **t == Tab::Plugins).count()
        };
        assert_eq!(count(&h), 1, "{no_reopen}: one tab");
        // In a split's other group, the manual's group in front.
        {
            let dock = &mut h.state_mut().dock;
            let at = dock.find_tab(&Tab::Plugins).unwrap();
            dock.remove_tab(at);
            let node = dock.find_tab(&Tab::Manual).unwrap().node;
            dock.main_surface_mut().split_right(node, 0.5, vec![Tab::Plugins]);
            let manual = dock.find_tab(&Tab::Manual).unwrap();
            dock.set_active_tab(manual).expect("the manual in front of its group");
            dock.set_focused_node_and_surface(manual.node_path());
        }
        settle(&mut h);
        assert_eq!(
            h.state().active_editor(),
            Some(&Tab::Manual),
            "{no_reopen}: the split's manual"
        );
        menu_command(&mut h, "Plugins", "Manage Plugins");
        settle(&mut h);
        assert_eq!(h.state().active_editor(), Some(&Tab::Plugins), "{no_reopen}: from the split");
        assert_eq!(count(&h), 1, "{no_reopen}: one tab in the split");
        // Its tab's menu: Close. (The press and the release in frames of
        // their own: in one, the menu came up with its rows disabled, as
        // the press began a drag of the tab.)
        let tab = doc_tab(&h, "Plugins").rect().center();
        h.hover_at(tab);
        h.run();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: tab,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run();
        }
        crate::tool_sections::wait_for(&mut h, "the tab's menu", |h| {
            h.query_by_label("Close Others").is_some()
        });
        let at = h.get_by_label("Close").rect().center();
        h.hover_at(at);
        h.run();
        click_pos(&h, at);
        settle(&mut h);
        assert_eq!(count(&h), 0, "{no_reopen}: its menu's Close");
    }
}

/// The Plugins tab's folder: its path given the room to the tab's edge,
/// past the page's width, not cut with "…" beside free room (M4's U29
/// review).
#[test]
fn the_plugins_folder_s_path_takes_the_room_there_is() {
    let mut app = app_with(Vec::new());
    let long = mg_testkit::scratch_dir("u29f-plugins-path")
        .join("a folder of plugins with a long name to see it whole beside the free room");
    std::fs::create_dir_all(&long).unwrap();
    app.plugin_dir = Some(long.clone());
    app.load_plugins();
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    let mut h = harness(app, 1280.0, 720.0);
    let path = long.display().to_string();
    let words = h.ctx.fonts_mut(|f| {
        f.layout_no_wrap(path.clone(), egui::FontId::proportional(13.0), egui::Color32::WHITE)
            .size()
            .x
    });
    assert!(words > 700.0, "expected path wider than form page: {words}");
    if words + 160.0 > 1280.0 {
        h.set_size(egui::vec2(words + 160.0, 720.0));
    }
    settle(&mut h);
    menu_command(&mut h, "Plugins", "Manage Plugins");
    settle(&mut h);
    let r = h.get_by_label(&path).rect();
    assert!(r.width() + 1.0 >= words, "whole: {r:?} for {words} of words");
}

/// A project's plugins asked about (Allow, Don't Allow, what each adds and
/// the settings it keeps), pictured in both themes at the four sizes (M4's
/// U29 review). By hand:
/// `MG_U29_PICS=<folder> cargo test -p mg-ui --test app u29_pictures -- --ignored`.
#[test]
#[ignore]
fn u29_pictures_project_plugins_asked() {
    mg_testkit::gpu::hold();
    let label = |l: &'static str| {
        move |n: &egui_kittest::Node<'_>| crate::tool_sections::words(n).as_deref() == Some(l)
    };
    for light in [false, true] {
        for size in crate::tool_sections::PICTURE_SIZES {
            let dir = plugin_project("u29-pics-project-plugins");
            let Some(mut h) = project_harness(&dir, false) else { return };
            h.state_mut().settings.light_theme = light;
            h.set_size(size);
            h.run();
            crate::tool_sections::scroll_to(&mut h, label("Allow"));
            let what = "Allow and what the plugin adds";
            crate::tool_sections::picture_of(&mut h, "plugins-project-asks", what, |h| {
                let s = h.ctx.content_rect();
                crate::tool_sections::label_in(h, s, "Allow")
                    && crate::tool_sections::label_in(
                        h,
                        s,
                        "Check: Tags begin with the team's prefix",
                    )
            });
        }
    }
}

#[test]
fn invalid_plugin_settings_stay_open_disable_save_and_log_error() {
    let dir = mg_testkit::scratch_dir("ui-plugin-settings-invalid");
    let plug_dir = dir.join("plugins/color-check");
    std::fs::create_dir_all(&plug_dir).unwrap();
    std::fs::write(
        plug_dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.color-check\"\nname = \"Color Check\"\nversion = \"1.0.0\"\n\
         api = \"0.5\"\nlicense = \"MIT\"\n\n\
         [setting]\nid = \"tint\"\nlabel = \"Tint\"\ntype = \"color\"\ndefault = \"#336699\"\n",
    )
    .unwrap();
    std::fs::write(plug_dir.join("main.luau"), "-- settings only\n").unwrap();

    let mut app = app_with(Vec::new());
    app.plugin_dir = Some(dir.join("plugins"));
    app.plugin_values = Some(dir.join("values.json"));
    app.load_plugins();
    assert!(
        app.plugins
            .installed
            .iter()
            .any(|i| i.plugin.as_ref().is_ok_and(|p| p.manifest.id == "test.color-check")),
        "{:#?}",
        app.log.entries
    );
    app.enable_plugin("test.color-check", true);
    app.open_plugin_settings("test.color-check");
    let mut h = harness(app, 1200.0, 900.0);
    settle(&mut h);
    assert!(h.state().plugins.settings_form.is_some());

    // Enter invalid color on SettingKind::Color ("tint").
    h.state_mut()
        .plugins
        .settings_form
        .as_mut()
        .unwrap()
        .values
        .insert("tint".into(), mg_plugin::SettingValue::Text("notacolor".into()));
    h.run();
    assert!(
        apart(&h, "Save").accesskit_node().is_disabled(),
        "Save must be disabled when settings are invalid"
    );
    h.get_by_label_contains("#rrggbb");

    // Calling save_plugin_settings directly keeps form open and logs an Error.
    h.state_mut().save_plugin_settings();
    assert!(
        h.state().plugins.settings_form.is_some(),
        "invalid values must leave settings_form open"
    );
    assert!(
        h.state().log.entries.iter().any(|(l, _)| *l == mg_ui::Level::Error),
        "expected Error log entry for invalid settings: {:#?}",
        h.state().log.entries
    );

    // Restoring valid hex color enables Save and closes cleanly.
    h.state_mut()
        .plugins
        .settings_form
        .as_mut()
        .unwrap()
        .values
        .insert("tint".into(), mg_plugin::SettingValue::Text("#336699".into()));
    h.run();
    assert!(!apart(&h, "Save").accesskit_node().is_disabled());
    apart(&h, "Save").click();
    settle(&mut h);
    assert!(h.state().plugins.settings_form.is_none());
}

#[test]
fn plugin_protected_area_cancel_rolls_back_hak_and_confirm_tracks_undo() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let dir = project_folder(
        "ui-plugin-protected-hak",
        &[("moonglow.toml", "[claims]\nprotected = [\"start\"]\n")],
    );
    let export = dir.join("export");
    std::fs::create_dir_all(&export).unwrap();
    std::fs::write(export.join("note.txt"), "from the plugin").unwrap();
    let user = user_folder(&dir, &[]);
    let hak = user.join("hak/made.hak");

    let dialogs = NoDialogs { folders: vec![export.clone(), export], ..Default::default() };
    let mut app = game_app_with(&root, Some(user), dialogs);
    app.open_module(&dir);
    app.palette_dock = false;
    app.background_jobs = true;
    let mut h = harness(app, 1200.0, 900.0);
    h.run();

    let wait_for = |h: &mut Harness<'_, Moonglow>, label: &str| {
        let started = std::time::Instant::now();
        while h.query_by_label(label).is_none() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed() < std::time::Duration::from_secs(20), "missing {label}");
        }
        h.run_steps(2);
    };
    let wait_idle = |h: &mut Harness<'_, Moonglow>| {
        let started = std::time::Instant::now();
        while h.state().busy() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed() < std::time::Duration::from_secs(20), "job hung");
        }
        h.run_steps(2);
    };
    let start_tag = |h: &mut Harness<'_, Moonglow>| -> String {
        let are = module_gff(h, "start", ResType::ARE).unwrap();
        String::from_utf8_lossy(are.root.string("Tag").unwrap_or_default()).into_owned()
    };

    h.state_mut().plugins.console = r#"
        local folder = ctx.ui:open_folder({ title = "The folder to take" })
        folder:to_hak("made", "note.txt")
        ctx.edit:set("start.are", "Tag", "BY_PLUGIN")
    "#
    .into();

    // First run: cancel on Protected Area rolls back the written hak and keeps start.are unchanged.
    h.state_mut().run_console();
    wait_for(&mut h, "Choose Folder…");
    h.get_by_label("Choose Folder…").click();
    wait_for(&mut h, "Yes");
    h.get_by_label("Yes").click();
    wait_for(&mut h, "Protected Area");
    assert!(hak.is_file(), "hak was staged on disk while awaiting confirmation");
    h.get_all_by_label("Cancel").last().unwrap().click();
    wait_idle(&mut h);
    assert!(!hak.exists(), "Cancel on Protected Area must roll back written hak");
    assert_ne!(start_tag(&mut h), "BY_PLUGIN");

    // Second run: confirming applies edit and records hak write with Undo step.
    h.state_mut().run_console();
    wait_for(&mut h, "Choose Folder…");
    h.get_by_label("Choose Folder…").click();
    wait_for(&mut h, "Yes");
    h.get_by_label("Yes").click();
    wait_for(&mut h, "Protected Area");
    h.get_by_label("Change It Anyway").click();
    wait_idle(&mut h);
    assert!(hak.is_file(), "confirmed plugin apply keeps written hak");
    assert_eq!(start_tag(&mut h), "BY_PLUGIN");

    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_ne!(start_tag(&mut h), "BY_PLUGIN", "Undo reverts area tag");
    assert!(!hak.exists(), "Undo removes hak recorded via FinishPluginApply");
}

/// A second plugin run while the first is held for the Protected Area
/// window does not start (it took the first's place, whose hak stayed
/// written past Cancel), and an event's job waits; Quit with a run held
/// takes its hak back.
#[test]
fn a_second_plugin_run_waits_for_the_protected_area_answer_and_quit_rolls_back() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let dir = project_folder(
        "ui-plugin-protected-second",
        &[("moonglow.toml", "[claims]\nprotected = [\"start\"]\n")],
    );
    let export = dir.join("export");
    std::fs::create_dir_all(&export).unwrap();
    std::fs::write(export.join("note.txt"), "from the plugin").unwrap();
    let user = user_folder(&dir, &[]);
    let (first, second) = (user.join("hak/made.hak"), user.join("hak/second.hak"));

    let dialogs = NoDialogs { folders: vec![export.clone(); 4], ..Default::default() };
    let mut app = game_app_with(&root, Some(user), dialogs);
    app.open_module(&dir);
    app.palette_dock = false;
    app.background_jobs = true;
    let mut h = harness(app, 1200.0, 900.0);
    h.run();

    let wait_for = |h: &mut Harness<'_, Moonglow>, label: &str| {
        let started = std::time::Instant::now();
        while h.query_by_label(label).is_none() {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(started.elapsed() < std::time::Duration::from_secs(20), "missing {label}");
        }
        h.run_steps(2);
    };
    let run = |h: &mut Harness<'_, Moonglow>, hak: &str| {
        h.state_mut().plugins.console = format!(
            r#"
            local folder = ctx.ui:open_folder({{ title = "The folder to take" }})
            folder:to_hak("{hak}", "note.txt")
            ctx.edit:set("start.are", "Tag", "BY_{hak}")
        "#
        );
        h.state_mut().run_console();
    };
    let held = |h: &mut Harness<'_, Moonglow>, hak: &str| {
        run(h, hak);
        wait_for(h, "Choose Folder…");
        h.get_by_label("Choose Folder…").click();
        wait_for(h, "Yes");
        h.get_by_label("Yes").click();
        wait_for(h, "Protected Area");
    };

    held(&mut h, "made");
    assert!(first.is_file(), "the first run's hak, written while it waits");
    // The second: not started, and said.
    run(&mut h, "second");
    h.run_steps(3);
    assert!(!h.state().busy(), "the second run did not start");
    assert!(!second.exists());
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(
        log.iter().any(|m| m.contains("not run while the Protected Area window waits")),
        "{log:?}"
    );
    // Cancel takes back the first's hak.
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run_steps(3);
    assert!(!first.exists(), "Cancel rolls back the held run's hak");
    assert!(h.query_by_label("Protected Area").is_none());

    // Held again, and the window quit: its hak is taken back.
    held(&mut h, "made");
    assert!(first.is_file());
    h.state_mut().actions.push(mg_ui::Action::Quit);
    h.run_steps(3);
    assert!(!first.exists(), "Quit rolls back the held run's hak");
}

/// API 0.11: `mg.nwsync.status()` run in the window (the console, as a
/// command runs): the module's NWSync source, the manifest the window put
/// into the game data, the data its NWSync Content window found missing,
/// and a Sync under way as the job began; once the Sync is done, the next
/// job sees it done. The sign-in in the builder's own file is never in it.
#[test]
fn a_plugin_reads_the_nwsync_status_in_the_window() {
    use crate::modules::{NWSYNC_URL, frames_until, held_server, nwsync_module, nwsync_window};
    use mg_core::sha1::sha1;
    const TOKEN: &str = "t0ken-of-the-window-test";
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-plugin-nwsync-status");
    let here = b"2DA V2.0\n\n   Label\n0  here\n".to_vec();
    let away = b"2DA V2.0\n\n   Label\n0  downloaded\n".to_vec();
    let m1 = [
        (ResKey::parse("mg_here", ResType::TWODA).unwrap(), here),
        (ResKey::parse("mg_away", ResType::TWODA).unwrap(), away.clone()),
    ];
    let (folder, user, _cache) = nwsync_module(&dir, &m1, 1);
    let own = folder.join(".moonglow/user.toml");
    let mut text = std::fs::read_to_string(&own).unwrap();
    text.push_str(&format!("token = \"{TOKEN}\"\nhost = \"nwsync.example.org\"\n"));
    std::fs::write(&own, text).unwrap();
    std::fs::write(folder.join(".moonglow/.gitignore"), "*\n").unwrap();
    let entries: Vec<_> = m1.iter().map(|(k, d)| (*k, sha1(d), d.len() as u32)).collect();
    let manifest = mg_nwsync::manifest::write(&entries);
    let sha = mg_nwsync::sha1_hex(&sha1(&manifest));
    let mut app = game_app(&root, Some(user));
    let (go, held) = std::sync::mpsc::channel::<()>();
    app.nwsync_content.fetch = Some(held_server(manifest, vec![away], held));
    app.open_module(&folder);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    let console = |h: &mut Harness<'_, Moonglow>, code: &str| -> String {
        h.state_mut().plugins.console = code.into();
        h.state_mut().run_console();
        frames_until(h, "the console ran", |h| {
            !h.state().busy() && !h.state().plugins.console_output.is_empty()
        });
        let out = &h.state().plugins.console_output;
        out.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>().join("\n")
    };
    // (The line the code returned, among what else the console says.)
    let line = |h: &mut Harness<'_, Moonglow>, code: &str| -> String {
        let said = console(h, code);
        let found = said.lines().find(|l| l.starts_with('"'));
        found.unwrap_or_else(|| panic!("no status line in {said:?}")).to_string()
    };
    const LINE: &str = "local s = mg.nwsync.status()\n\
        local missing = s.survey and s.survey.missing or \"?\"\n\
        return `{s.source} {s.manifest} {s.resources} missing={missing} \
        syncing={s.syncing} signed_in={s.signed_in}`";
    // Before the window has looked: the manifest put in (from the game's
    // storage), its survey not.
    assert_eq!(line(&mut h, "return mg.nwsync.status().from"), "\"game_storage\"");
    let said = line(&mut h, LINE);
    assert_eq!(said, format!("\"{NWSYNC_URL} {sha} 2 missing=? syncing=false signed_in=true\""));

    nwsync_window(&mut h);
    h.get_by_label("Sync").click();
    frames_until(&mut h, "syncing", |h| h.state().nwsync_content.syncing());
    let said = line(&mut h, LINE);
    assert_eq!(said, format!("\"{NWSYNC_URL} {sha} 2 missing=1 syncing=true signed_in=true\""));
    let whole = console(&mut h, "return mg.nwsync.status()");
    assert!(whole.contains("syncing") && whole.contains(NWSYNC_URL), "{whole}");
    assert!(!whole.contains(TOKEN), "{whole}");

    go.send(()).unwrap();
    frames_until(&mut h, "synced", |h| h.state().nwsync_content.synced.is_some());
    frames_until(&mut h, "looked", |h| !h.state().nwsync_content.running());
    let said = line(&mut h, LINE);
    assert_eq!(said, format!("\"{NWSYNC_URL} {sha} 2 missing=0 syncing=false signed_in=true\""));
}

/// `ctx.ui:status(text)` (API 0.13): a plugin's command sets its line in
/// the Status Bar, marked with its name, which stays after the job until
/// it is set again or taken away (`nil`); disabling the plugin, or closing
/// the module, takes it away too.
#[test]
fn a_plugin_s_status_line_shows_in_the_status_bar() {
    let scratch = mg_testkit::scratch_dir("ui-plugin-status");
    let plugins = scratch.join("plugins");
    let dir = plugins.join("status");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.status\"\nname = \"Sync Watch\"\nversion = \"1\"\napi = \"0.13\"\n\
         license = \"MIT\"\n[command]\nid = \"say\"\ntitle = \"Say\"\n\
         [command]\nid = \"clear\"\ntitle = \"Clear\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "local mg = require(\"@moonglow\")\n\
         mg.command(\"say\", function(ctx) ctx.ui:status(\"Synced 3 areas\") end)\n\
         mg.command(\"clear\", function(ctx) ctx.ui:status(nil) end)\n",
    )
    .unwrap();
    let path = sample_module(&scratch);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.plugin_dir = Some(plugins);
    app.load_plugins();
    app.enable_plugin("test.status", true);
    let mut h = harness(app, 1400.0, 900.0);
    settle(&mut h);
    let run = |h: &mut Harness<'_, Moonglow>, command: &str| {
        h.state_mut().actions.push(mg_ui::Action::RunPluginCommand {
            plugin: "test.status".into(),
            command: command.into(),
            selected: Vec::new(),
            values: Default::default(),
            open: None,
        });
        settle(h);
    };
    let line = "Sync Watch: Synced 3 areas";
    run(&mut h, "say");
    h.get_by_label(line);
    run(&mut h, "clear");
    assert!(h.query_by_label(line).is_none());
    // Disabled: its line goes.
    run(&mut h, "say");
    h.get_by_label(line);
    h.state_mut().enable_plugin("test.status", false);
    settle(&mut h);
    assert!(h.query_by_label(line).is_none());
    // The module closed: its line goes.
    h.state_mut().enable_plugin("test.status", true);
    run(&mut h, "say");
    h.get_by_label(line);
    h.state_mut().actions.push(mg_ui::Action::Close);
    settle(&mut h);
    assert!(h.query_by_label(line).is_none());
}

/// `ctx.project:set_claim` (API 0.14, TDoD's request): a command sets a
/// cell of the claims table once the user allows it; the window reads the
/// table again; the log says what was set, and Undo takes back the
/// command's edits but not the cell. A cell it cannot set is the plugin's
/// to say, and a no ends the job with the table as it was.
#[test]
fn a_plugin_command_sets_a_cell_of_the_claims_table() {
    let (dir, app) = claimed_project(
        "ui-plugin-set-claim",
        "[claims]\nfile = \"claims.2da\"\n",
        &claims_table("cd", "claimed"),
    );
    let plugins = setter_plugin("ui-plugin-set-claim-plugins");
    let mut h = setter_harness(app, plugins);
    let table = dir.join("claims.2da");
    let was = std::fs::read_to_string(&table).unwrap();
    let run = run_setter;
    let holder = |h: &Harness<'_, Moonglow>| {
        let pf = &h.state().ws.as_ref().unwrap().module.project_file;
        pf.claim_table.as_ref().unwrap().of("start".parse().unwrap()).unwrap().holder()
    };
    let logged = |h: &Harness<'_, Moonglow>, text: &str| {
        h.state().log.entries.iter().any(|(_, m)| m.contains(text))
    };

    // A no: the job ends, nothing is written or edited.
    run(&mut h, "take", Some(mg_plugin::Answer::No));
    assert_eq!(std::fs::read_to_string(&table).unwrap(), was);
    assert!(logged(&h, "writing the claims table claims.2da was not allowed"));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None);

    // A yes: the edit goes in, then the cells are written and read back.
    run(&mut h, "take", Some(mg_plugin::Answer::Yes));
    let now = std::fs::read_to_string(&table).unwrap();
    let row = now.lines().nth(3).unwrap();
    assert!(row.contains(" ab ") && !row.contains("2026-10-20"), "{now}");
    assert_eq!(now.lines().take(3).collect::<Vec<_>>(), was.lines().take(3).collect::<Vec<_>>());
    assert_eq!(holder(&h).as_deref(), Some("ab"), "the window read the table again");
    assert!(logged(&h, "Setter: Take set Builder of start to ab in claims.2da"));
    assert!(logged(&h, "Setter: Take set Date of start to **** in claims.2da"));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Take start"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(std::fs::read_to_string(&table).unwrap(), now, "Undo leaves the table");

    // An area with no row: the plugin is told why, and nothing changes.
    run(&mut h, "wrong", Some(mg_plugin::Answer::Yes));
    assert!(logged(&h, "claims.2da: cellar has no row in the table"));
    assert_eq!(std::fs::read_to_string(&table).unwrap(), now);
}

/// A plugins folder with `test.setter`: its command `take` edits the
/// area `start` and sets its Builder and Date cells; `wrong` sets a cell
/// of an area with no row.
fn setter_plugin(name: &str) -> std::path::PathBuf {
    let plugins = mg_testkit::scratch_dir(name);
    let code = plugins.join("setter");
    std::fs::create_dir_all(&code).unwrap();
    std::fs::write(
        code.join("plugin.cfg"),
        "[plugin]\nid = \"test.setter\"\nname = \"Setter\"\nversion = \"1\"\napi = \"0.14\"\n\
         license = \"MIT\"\n[command]\nid = \"take\"\ntitle = \"Take\"\n\
         [command]\nid = \"wrong\"\ntitle = \"Wrong\"\n",
    )
    .unwrap();
    std::fs::write(
        code.join("main.luau"),
        r#"local mg = require("@moonglow")
        mg.command("take", function(ctx)
          ctx.edit:set("start.are", "Tag", "START_AB")
          assert(ctx.project:set_claim("start", "Builder", "ab"))
          assert(ctx.project:set_claim("start", "Date", nil))
          return "Take start"
        end)
        mg.command("wrong", function(ctx)
          local ok, why = ctx.project:set_claim("cellar", "Builder", "ab")
          ctx.log:warn(why)
        end)"#,
    )
    .unwrap();
    plugins
}

/// The window on `app` with `test.setter` from `plugins` enabled.
fn setter_harness(mut app: Moonglow, plugins: std::path::PathBuf) -> Harness<'static, Moonglow> {
    app.plugin_dir = Some(plugins);
    app.load_plugins();
    app.enable_plugin("test.setter", true);
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    h
}

/// Runs `test.setter`'s `command`, answering its question with `answer`.
fn run_setter(h: &mut Harness<'_, Moonglow>, command: &str, answer: Option<mg_plugin::Answer>) {
    h.state_mut().plugins.answers.push_back(answer);
    h.state_mut().actions.push(mg_ui::Action::RunPluginCommand {
        plugin: "test.setter".into(),
        command: command.into(),
        selected: Vec::new(),
        values: Default::default(),
        open: None,
    });
    settle(h);
}

/// A command whose edit is held for the Protected Area question writes
/// its cells only once the builder changes the area anyway: Cancel drops
/// them with the edit.
#[test]
fn a_plugin_s_claims_wait_for_the_protected_area_question() {
    let (dir, app) = claimed_project(
        "ui-plugin-set-claim-protected",
        "[claims]\nfile = \"claims.2da\"\nprotected = [\"start\"]\n",
        &claims_table("cd", "claimed"),
    );
    let mut h = setter_harness(app, setter_plugin("ui-plugin-set-claim-protected-plugins"));
    let table = dir.join("claims.2da");
    let was = std::fs::read_to_string(&table).unwrap();
    run_setter(&mut h, "take", Some(mg_plugin::Answer::Yes));
    h.get_by_label("Protected Area");
    assert_eq!(std::fs::read_to_string(&table).unwrap(), was, "not before the answer");
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert_eq!(std::fs::read_to_string(&table).unwrap(), was, "Cancel drops the cells");
    run_setter(&mut h, "take", Some(mg_plugin::Answer::Yes));
    h.get_by_label("Change It Anyway").click();
    settle(&mut h);
    let now = std::fs::read_to_string(&table).unwrap();
    assert!(now.lines().nth(3).unwrap().contains(" ab "), "{now}");
}

/// A result's menu in Advanced Search: Copy and Copy All (Clipboard), then
/// the plugins' commands (their own group, set apart after them), with no
/// separator above the first row of the menu.
#[test]
fn advanced_search_s_row_menu_has_the_plugin_commands_after_copy_all() {
    use mg_edit::{Command, Edit};
    use mg_gff::{Struct, Value};
    use mg_ui::search::{Condition, Kind};
    let dir = mg_testkit::scratch_dir("cm-advanced-search-plugins");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut creature = Struct::new(4);
    creature.set("Tag", Value::String(b"T000".to_vec()));
    let mut v = Struct::new(0);
    v.set("Name", Value::String(b"nQuest".to_vec()));
    v.set("Type", Value::Dword(1));
    v.set("Value", Value::Int(1));
    creature.set("VarTable", Value::List(vec![v]));
    let mut git = Gff::new(*b"GIT ");
    git.root.set("Creature List", Value::List(vec![creature]));
    let start = ResKey::parse("start", ResType::GIT).unwrap();
    let set = Edit::SetResource { key: start, data: Some(git.to_bytes().unwrap()) };
    app.ws.as_mut().unwrap().apply(Command::new("setup", vec![set])).unwrap();
    app.plugin_dir = Some(example_plugins());
    app.load_plugins();
    app.enable_plugin("example.set-local", true);
    let mut h = harness(app, 1280.0, 900.0);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AdvancedSearch));
    h.run_steps(2);
    h.state_mut().advanced_search.first =
        Condition { kind: Kind::Variable, name: "nQuest".into(), ..Default::default() };
    h.run();
    h.get_by_label("Find").click();
    h.run();
    h.get_by_label_contains("creature T000").click_secondary();
    h.run();
    assert_eq!(menu_items(&h, "Set Local Variable…"), ["Copy", "Copy All", "Set Local Variable…"]);
}
