//! A plugin's panel as a page of Properties (API 0.15; issue 63, part 2):
//! `place = "properties"` and `for` put it on the rail of the kinds it
//! names, after Variables, and not in Plugins › Panels; it renders on what
//! the Properties show (several edited together too), in the window and in
//! the Right Dock's Properties panel; a field's command is one step of
//! Undo, which the window's Cancel leaves; an error or a render out of
//! time is said in its place, and the rest of Properties works.

use crate::common::*;
use mg_edit::{Command, Edit, GffPath};
use mg_gff::Value;

fn text(s: &str) -> Value {
    Value::String(s.as_bytes().to_vec())
}

fn example_plugins() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples")
}

/// A blueprint of the test's own: `sig` its type, `tag` its tag, a locked
/// door's (or chest's) lock with a key.
fn blueprint(sig: &[u8; 4], tag: &str) -> Gff {
    let mut g = Gff::new(*sig);
    g.root.set("Tag", text(tag));
    g.root.set("TemplateResRef", Value::resref(ResRef::from_str(tag).unwrap()));
    g.root.set("Locked", Value::Byte(1));
    g.root.set("KeyName", text("cellar_key"));
    g.root.set("OpenLockDC", Value::Byte(25));
    g
}

/// The plugins a test writes: each `(folder, manifest after [plugin],
/// code)`, its id `test.<folder>`, in a plugins folder of its own.
fn written(name: &str, plugins: &[(&str, &str, &str)]) -> std::path::PathBuf {
    let dir = mg_testkit::scratch_dir(&format!("{name}-plugins"));
    for (folder, sections, code) in plugins {
        let at = dir.join(folder);
        std::fs::create_dir_all(&at).unwrap();
        let head = format!(
            "[plugin]\nid = \"test.{folder}\"\nname = \"Test {folder}\"\nversion = \"1\"\n\
             api = \"0.15\"\nlicense = \"MIT\"\ndescription = \"A test's\"\n"
        );
        std::fs::write(at.join("plugin.cfg"), format!("{head}\n{sections}")).unwrap();
        let code = format!("local mg = require(\"@moonglow\")\n{code}");
        std::fs::write(at.join("main.luau"), code).unwrap();
    }
    dir
}

/// A page that says what it renders on: `ctx.selection`'s count, and
/// `ctx.open` (its resource and path) with its `together`.
const PROBE: &str = r#"mg.panel("probe", function(ctx)
    local out = { `selected {#ctx.selection}` }
    if ctx.open then
        table.insert(out, `open {ctx.open.resource}{ctx.open.path}`)
        table.insert(out, `together {if ctx.open.together then #ctx.open.together else 0}`)
    end
    return out
end)
"#;

/// The sample module with the blueprints `blueprints` (each `(name, gff)`,
/// its type by its signature), the plugins in `plugins` installed and
/// `enabled` enabled, and `tab` open at the page `page`.
fn pages_app(
    name: &str,
    blueprints: &[(&str, Gff)],
    plugins: std::path::PathBuf,
    enabled: &[&str],
    tab: impl FnOnce(&[ResKey]) -> Tab,
    page: &'static str,
) -> (Harness<'static, Moonglow>, Vec<ResKey>) {
    let dir = mg_testkit::scratch_dir(&format!("ui-pp-{name}"));
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    put_in(&mut app, Mode::Floating);
    app.open_module(&path);
    let mut edits = Vec::new();
    let mut keys = Vec::new();
    for (name, g) in blueprints {
        let restype = match &g.file_type {
            b"UTD " => ResType::UTD,
            b"UTP " => ResType::UTP,
            _ => ResType::UTC,
        };
        let key = ResKey::parse(name, restype).unwrap();
        edits.push(Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) });
        keys.push(key);
    }
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    app.plugin_dir = Some(plugins);
    app.load_plugins();
    for id in enabled {
        app.enable_plugin(id, true);
    }
    for k in &keys {
        app.blueprint_pages.insert((*k, GffPath::root()), page);
    }
    app.actions.push(mg_ui::Action::OpenTab(tab(&keys)));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    (harness(app, 1000.0, 900.0), keys)
}

/// The pages a test looks for on the rail.
const NAMES: [&str; 18] = [
    "Basic",
    "Lock",
    "Trap",
    "Scripts",
    "Advanced",
    "Variables",
    "Area Transition",
    "Inventory",
    "Statistics",
    "Comments",
    "Lock Notes",
    "Probe",
    "Broken",
    "Slow",
    "Notes",
    "Notes (Test two)",
    "Lock (Test two)",
    "Description",
];

/// The window's pages, as its rail shows them from the top (of those a
/// test looks for).
fn rail(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let list = h.get_by_label(mg_uikit::pages::PAGES);
    let mut shown: Vec<(f32, String)> = (NAMES.iter())
        .filter_map(|n| list.query_by_label(n).map(|node| (node.rect().top(), n.to_string())))
        .collect();
    shown.sort_by(|a, b| a.0.total_cmp(&b.0));
    shown.into_iter().map(|(_, n)| n).collect()
}

fn shows(h: &Harness<'_, Moonglow>, text: &str) -> bool {
    h.query_all_by_label(text).count() + h.query_all_by_value(text).count() > 0
}

/// A label that has `part` in its words.
fn says(h: &Harness<'_, Moonglow>, part: &str) -> bool {
    h.query_all_by_label_contains(part).next().is_some()
}

fn undo_name(h: &Harness<'_, Moonglow>) -> Option<String> {
    h.state().ws.as_ref().unwrap().can_undo().map(str::to_string)
}

/// The string variable `name` of the GFF struct at `path` of `key`.
fn variable(
    h: &mut Harness<'_, Moonglow>,
    key: &ResKey,
    path: &GffPath,
    name: &str,
) -> Option<String> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    let g = ws.doc(key).unwrap();
    let s = path.get(&g.root)?;
    let vars = s.list("VarTable").unwrap_or(&[]);
    let v = vars.iter().find(|v| v.string("Name") == Some(name.as_bytes()))?;
    Some(String::from_utf8_lossy(v.string("Value")?).into_owned())
}

/// The note typed into the page's Note field and set (Enter).
fn type_note(h: &mut Harness<'_, Moonglow>, note: &str) {
    let label =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Label;
    h.get_all_by_label("Note").find(|n| !label(n)).expect("the Note field").click();
    settle(h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_label("Note").find(|n| !label(n)).unwrap().type_text(note);
    h.key_press(egui::Key::Enter);
    settle(h);
    h.run_steps(2);
    settle(h);
}

/// The example `lock-notes` is a page of a door's Properties and of a
/// placeable's, after Variables, with the plugin mark; a creature's has
/// none; Plugins › Panels does not list it. It shows the door's lock.
#[test]
fn the_page_is_on_the_rail_of_the_kinds_its_for_names() {
    let (mut h, keys) = pages_app(
        "rail",
        &[
            ("cellar", blueprint(b"UTD ", "cellar")),
            ("chest", blueprint(b"UTP ", "chest")),
            ("guard", blueprint(b"UTC ", "guard")),
        ],
        example_plugins(),
        &["example.lock-notes"],
        |k| Tab::Blueprint(k[0]),
        "Lock Notes",
    );
    settle(&mut h);
    let pages = rail(&h);
    let at = |p: &str| pages.iter().position(|r| r == p);
    assert_eq!(at("Lock Notes"), at("Variables").map(|v| v + 1), "{pages:?}");
    assert!(says(&h, "From the plugin Lock notes"));
    assert!(shows(&h, "cellar_key") && shows(&h, "25"), "the door's own lock");
    // Not a pane of its own.
    let panels = h.state().plugin_entries(mg_ui::plugin_kinds::Added::Panel);
    assert!(panels.iter().all(|e| e.plugin != "example.lock-notes"), "{panels:?}");

    // A placeable's too; a creature's not.
    for (key, has) in [(keys[1], true), (keys[2], false)] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
        settle(&mut h);
        h.run_steps(2);
        let pages = rail(&h);
        assert_eq!(pages.iter().any(|p| p == "Lock Notes"), has, "{key:?}: {pages:?}");
    }
}

/// The Note field's command sets the note, one step of Undo named as the
/// command names it; the window's Cancel sets back what the window changed
/// and leaves the plugin's step, which Undo takes back.
#[test]
fn a_field_s_command_is_one_step_of_undo() {
    let (mut h, keys) = pages_app(
        "undo",
        &[("cellar", blueprint(b"UTD ", "cellar"))],
        example_plugins(),
        &["example.lock-notes"],
        |k| Tab::Blueprint(k[0]),
        "Lock Notes",
    );
    settle(&mut h);
    let root = GffPath::root();
    type_note(&mut h, "Only the innkeeper");
    assert_eq!(
        variable(&mut h, &keys[0], &root, "lock_note").as_deref(),
        Some("Only the innkeeper")
    );
    assert_eq!(undo_name(&h).as_deref(), Some("Set Lock Note"));
    // (Drawn again after the edit: the note it shows is the door's.)
    assert!(shows(&h, "Only the innkeeper"));
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert_eq!(
        variable(&mut h, &keys[0], &root, "lock_note").as_deref(),
        Some("Only the innkeeper"),
        "the plugin's own step: not the window's to take back"
    );
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(variable(&mut h, &keys[0], &root, "lock_note"), None, "one step");
}

/// Two doors edited together: the page renders on both (`ctx.selection`
/// both, `ctx.open` the first with `together`), and the note's command sets
/// it on each, one step.
#[test]
fn objects_edited_together_come_together() {
    let probe = written(
        "ui-pp-together",
        &[(
            "probe",
            "[panel]\nid = \"probe\"\ntitle = \"Probe\"\nplace = \"properties\"\nfor = \"door\"\n",
            PROBE,
        )],
    );
    let (mut h, _) = pages_app(
        "together-probe",
        &[("cellar", blueprint(b"UTD ", "cellar")), ("attic", blueprint(b"UTD ", "attic"))],
        probe,
        &["test.probe"],
        |k| Tab::Blueprints(k.to_vec()),
        "Probe",
    );
    settle(&mut h);
    assert!(shows(&h, "selected 2"), "{:?}", h.state().plugins.pages);
    assert!(shows(&h, "open cellar.utd"));
    assert!(shows(&h, "together 2"));

    let (mut h, keys) = pages_app(
        "together",
        &[("cellar", blueprint(b"UTD ", "cellar")), ("attic", blueprint(b"UTD ", "attic"))],
        example_plugins(),
        &["example.lock-notes"],
        |k| Tab::Blueprints(k.to_vec()),
        "Lock Notes",
    );
    settle(&mut h);
    assert!(shows(&h, "2 edited together: the first is shown"));
    type_note(&mut h, "Trapped");
    let root = GffPath::root();
    for key in &keys {
        assert_eq!(variable(&mut h, key, &root, "lock_note").as_deref(), Some("Trapped"));
    }
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    for key in &keys {
        assert_eq!(variable(&mut h, key, &root, "lock_note"), None, "one step for both");
    }
}

/// A page whose code fails, and one that runs out of its time: each says
/// so in its place, and the rest of Properties works (another page shown,
/// a field of the form set).
#[test]
fn an_error_is_said_in_the_page_s_place() {
    let plugins = written(
        "ui-pp-error",
        &[
            (
                "broken",
                "[panel]\nid = \"broken\"\ntitle = \"Broken\"\nplace = \"properties\"\n",
                "mg.panel(\"broken\", function(ctx) error(\"no lock here\") end)\n",
            ),
            (
                "slow",
                "[panel]\nid = \"slow\"\ntitle = \"Slow\"\nplace = \"properties\"\n",
                "mg.panel(\"slow\", function(ctx) while true do end end)\n",
            ),
        ],
    );
    let (mut h, keys) = pages_app(
        "error",
        &[("cellar", blueprint(b"UTD ", "cellar"))],
        plugins,
        &["test.broken", "test.slow"],
        |k| Tab::Blueprint(k[0]),
        "Broken",
    );
    settle(&mut h);
    let pages = rail(&h);
    assert!(pages.iter().any(|p| p == "Broken") && pages.iter().any(|p| p == "Slow"), "{pages:?}");
    assert!(says(&h, "no lock here"), "{:?}", h.state().plugins.pages);
    h.get_by_label("Slow").click();
    settle(&mut h);
    h.run_steps(2);
    settle(&mut h);
    assert!(says(&h, "ran out of time"), "{:?}", h.state().plugins.pages);
    // The rest of the form: its Basic page, its Tag set.
    h.get_by_label("Basic").click();
    settle(&mut h);
    let edit = Edit::SetField {
        key: keys[0],
        path: GffPath::root(),
        label: "Tag".into(),
        value: Some(text("CELLAR_DOOR")),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Tag", vec![edit])));
    settle(&mut h);
    assert!(shows(&h, "CELLAR_DOOR"));
}

/// Two plugins' pages of one title, and a title that is a page of
/// Moonglow's own: each is a page of its own, named apart by its plugin.
#[test]
fn pages_of_one_title_are_named_apart() {
    let page = |id: &str, title: &str| {
        format!("[panel]\nid = \"{id}\"\ntitle = \"{title}\"\nplace = \"properties\"\n")
    };
    let say = |id: &str, words: &str| {
        format!("mg.panel(\"{id}\", function(ctx) return {{ \"{words}\" }} end)\n")
    };
    let plugins = written(
        "ui-pp-names",
        &[
            ("one", &page("notes", "Notes"), &say("notes", "first notes")),
            (
                "two",
                &(page("notes", "Notes") + &page("lock", "Lock")),
                &(say("notes", "second notes") + &say("lock", "not the lock page")),
            ),
        ],
    );
    let (mut h, _) = pages_app(
        "names",
        &[("cellar", blueprint(b"UTD ", "cellar"))],
        plugins,
        &["test.one", "test.two"],
        |k| Tab::Blueprint(k[0]),
        "Notes (Test two)",
    );
    settle(&mut h);
    let pages = rail(&h);
    for p in ["Lock", "Notes", "Notes (Test two)", "Lock (Test two)"] {
        assert_eq!(pages.iter().filter(|r| *r == p).count(), 1, "{p}: {pages:?}");
    }
    assert!(shows(&h, "second notes"));
}

/// An area with one of the game's doors placed, the probe page and the
/// example `lock-notes` installed (both enabled), the door selected, the
/// window `width` wide.
fn door_area(name: &str, width: f32) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let door = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("nw_door_normal", ResType::UTD).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let door = instance(&placing, ResType::UTD, &bp, at, &[]).unwrap();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Door List", Value::List(vec![door]));
        m.set_gff(git_key, &git).unwrap();
    };
    let (mut h, area) = area_ui_harness_with(name, "ttr01", None, 4, None, &door)?;
    put_in(h.state_mut(), Mode::Tabs);
    h.set_size(egui::vec2(width, 900.0));
    // (The probe beside a copy of the example, in one plugins folder.)
    let plugins = written(
        name,
        &[(
            "probe",
            "[panel]\nid = \"probe\"\ntitle = \"Probe\"\nplace = \"properties\"\nfor = \"placed door\"\n",
            PROBE,
        )],
    );
    let example = example_plugins().join("lock-notes");
    let copy = plugins.join("lock-notes");
    std::fs::create_dir_all(&copy).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(example.join(file), copy.join(file)).unwrap();
    }
    let app = h.state_mut();
    app.plugin_dir = Some(plugins);
    app.load_plugins();
    app.enable_plugin("test.probe", true);
    app.enable_plugin("example.lock-notes", true);
    app.area_views.get_mut(&area).unwrap().selection = vec![(mg_area::ObjectKind::Door, 0)];
    h.run_steps(3);
    settle(&mut h);
    Some((h, area))
}

/// The page `page` chosen on the Right Dock's rail, and drawn.
fn dock_page(h: &mut Harness<'_, Moonglow>, page: &str) {
    h.get_by_label("Pages").get_by_label(page).click();
    settle(h);
    h.run_steps(2);
    settle(h);
}

/// The Right Dock's Properties panel of a placed door has the pages too:
/// a page's `ctx.open` is the door (not the area in front), and the
/// example's field sets the note on the door, one step.
#[test]
fn the_right_dock_s_properties_have_the_page() {
    let Some((mut h, area)) = door_area("ui-pp-dock", 1600.0) else { return };
    let git = ResKey::new(area, ResType::GIT);
    let path = GffPath::root().item("Door List", 0);
    dock_page(&mut h, "Probe");
    assert!(shows(&h, "selected 1"), "{:?}", h.state().plugins.pages);
    assert!(shows(&h, &format!("open {area}.git/Door List[0]")), "the door, not the area");
    assert!(shows(&h, "together 0"));

    dock_page(&mut h, "Lock Notes");
    assert!(says(&h, "From the plugin Lock notes"));
    type_note(&mut h, "Barred");
    assert_eq!(variable(&mut h, &git, &path, "lock_note").as_deref(), Some("Barred"));
    assert_eq!(undo_name(&h).as_deref(), Some("Set Lock Note"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert!(variable(&mut h, &git, &path, "lock_note").is_none());
}

/// In the wide layout, where the Right Dock's pages stand on one scroll,
/// a plugin page is one more section of it, under its own heading.
#[test]
fn the_wide_layout_s_scroll_has_the_page() {
    let Some((mut h, _)) = door_area("ui-pp-wide", 1600.0) else { return };
    h.set_size(egui::vec2(3440.0, 1440.0));
    settle(&mut h);
    dock_page(&mut h, "Probe");
    assert!(shows(&h, "selected 1"), "{:?}", h.state().plugins.pages);
    let headings = h.query_all_by_label("Probe").count();
    assert!(headings >= 2, "the rail's button and the page's heading: {headings}");
}

/// A page out of sight keeps what it showed: another page shown and this
/// one again, it is not run again; an edit made meanwhile (not the
/// plugin's) has it run again when it is back, and shown it follows each
/// edit, showing the door's new key.
#[test]
fn a_page_follows_edits_and_keeps_what_it_showed_out_of_sight() {
    let Some((mut h, area)) = door_area("ui-pp-kept", 1600.0) else { return };
    let git = ResKey::new(area, ResType::GIT);
    let path = GffPath::root().item("Door List", 0);
    let drawn = |h: &Harness<'_, Moonglow>| {
        (h.state().plugins.pages.iter())
            .find(|(k, _)| k.1 == "lock")
            .map_or(0, |(_, p)| p.panel.drawn)
    };
    let key = |h: &mut Harness<'_, Moonglow>, tag: &str| {
        let edit = Edit::SetField {
            key: git,
            path: path.clone(),
            label: "KeyName".into(),
            value: Some(text(tag)),
        };
        h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Key", vec![edit])));
        settle(h);
        h.run_steps(2);
        settle(h);
    };
    dock_page(&mut h, "Lock Notes");
    let first = drawn(&h);
    assert!(first >= 1);
    key(&mut h, "cellar_key");
    assert!(shows(&h, "cellar_key"), "drawn again after an edit");
    let after = drawn(&h);
    assert!(after > first);
    // Another page, and back: kept, not run again.
    dock_page(&mut h, "Basic");
    dock_page(&mut h, "Lock Notes");
    assert_eq!(drawn(&h), after, "kept while out of sight");
    assert!(shows(&h, "cellar_key"));
    // An edit while it is out of sight: run again when it is back.
    dock_page(&mut h, "Basic");
    key(&mut h, "attic_key");
    assert_eq!(drawn(&h), after, "not run out of sight");
    dock_page(&mut h, "Lock Notes");
    assert!(shows(&h, "attic_key"));
}

/// An item held in a placeable's inventory has no plugin page (its
/// `ctx.selection` could only name the holder); the placeable has.
#[test]
fn a_held_item_has_no_plugin_page() {
    let Some((mut h, area)) = door_area("ui-pp-held", 1600.0) else { return };
    let git = ResKey::new(area, ResType::GIT);
    let mut item = mg_gff::Struct::new(0);
    item.set("Tag", text("RUSTY_KEY"));
    item.set("BaseItem", Value::Int(0));
    let mut chest = mg_gff::Struct::new(9);
    chest.set("Tag", text("CHEST"));
    chest.set("HasInventory", Value::Byte(1));
    chest.set("ItemList", Value::List(vec![item]));
    let insert = Edit::InsertItem {
        key: git,
        path: GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: chest,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("A chest", vec![insert])));
    settle(&mut h);
    let everywhere = written(
        "ui-pp-held",
        &[(
            "all",
            "[panel]\nid = \"all\"\ntitle = \"Everywhere\"\nplace = \"properties\"\n",
            "mg.panel(\"all\", function(ctx) return { \"here\" } end)\n",
        )],
    );
    let app = h.state_mut();
    app.plugin_dir = Some(everywhere);
    app.load_plugins();
    app.enable_plugin("test.all", true);
    let chest = GffPath::root().item("Placeable List", 0);
    for (path, has) in [(chest.clone(), true), (chest.item("ItemList", 0), false)] {
        h.state_mut()
            .actions
            .push(mg_ui::Action::OpenTab(Tab::Instance { area, path: path.clone() }));
        settle(&mut h);
        h.run_steps(3);
        settle(&mut h);
        let tab = Tab::Instance { area, path: path.clone() };
        assert!(h.state().dock.find_tab(&tab).is_some(), "{path:?} open");
        assert_eq!(h.query_by_label("Everywhere").is_some(), has, "{path:?}");
        h.state_mut().actions.push(mg_ui::Action::CloseTab(tab));
        settle(&mut h);
    }
}
