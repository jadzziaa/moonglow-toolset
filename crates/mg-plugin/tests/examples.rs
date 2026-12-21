//! The documentation is held to the code: the example plugins of
//! `docs/plugins/examples` run, and the API reference and the editor's type
//! file name everything a plugin can use.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use mg_edit::{Command, Workspace};
use mg_gff::{Gff, Struct, Value};
use mg_module::Module;
use mg_plugin::{
    Answer, Input, Plugin, Question, api_names, discover, inspect, run_check, run_command,
};
use mg_resman::ResKey;

use crate::common::TestHost;

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn example(name: &str) -> Plugin {
    Plugin::load(&docs().join("plugins/examples").join(name)).unwrap()
}

fn key(name: &str) -> ResKey {
    ResKey::from_filename(name).unwrap()
}

/// A module with two creatures and two stores.
fn module() -> Module {
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    for (name, tag, class) in [("guard", "gate_guard", 4), ("captain", "CAPTAIN", 6)] {
        let mut g = Gff::new(*b"UTC ");
        g.root.set("Tag", Value::String(tag.as_bytes().to_vec()));
        let mut levels = Struct::new(2);
        levels.set("Class", Value::Int(class));
        levels.set("ClassLevel", Value::Short(3));
        g.root.set("ClassList", Value::List(vec![levels]));
        m.set_gff(key(&format!("{name}.utc")), &g).unwrap();
    }
    for (name, tag) in [("smith", "shop_smith"), ("fence", "fence")] {
        let mut g = Gff::new(*b"UTM ");
        g.root.set("Tag", Value::String(tag.as_bytes().to_vec()));
        g.root.set("MarkUp", Value::Int(120));
        g.root.set("MarkDown", Value::Int(60));
        m.set_gff(key(&format!("{name}.utm")), &g).unwrap();
    }
    m
}

fn input(module: &Module) -> Input {
    Input::new(module.clone(), None)
}

#[test]
fn every_example_registers_what_it_declares() {
    let guide = std::fs::read_to_string(docs().join("plugins/README.md")).unwrap();
    assert!(guide.contains(&format!("API {}", mg_plugin::API)));
    let found = discover(&docs().join("plugins/examples"));
    let mut ids = Vec::new();
    for plugin in found {
        let plugin = plugin.unwrap();
        let name = plugin.dir.file_name().unwrap().to_str().unwrap();
        assert!(guide.contains(&format!("](examples/{name})")), "missing example link for {name}");
        let host = Rc::new(TestHost::default());
        assert_eq!(inspect(&plugin, host).unwrap(), Vec::<String>::new(), "{}", plugin.manifest.id);
        assert!(!plugin.manifest.description.is_empty(), "{}", plugin.manifest.id);
        ids.push(plugin.manifest.id);
    }
    assert_eq!(
        ids,
        [
            "example.builder-tags",
            "example.creature-report",
            "example.creature-sheet",
            "example.hello",
            "example.house-rules",
            "example.lock-notes",
            "example.module-overview",
            "example.pick-tint",
            "example.program-tags",
            "example.set-local",
            "example.shape-preview",
            "example.store-markup",
            "example.store-wizard",
            "example.tag-conventions",
            "example.tile-magic",
            "example.tileset-import",
            "example.tint-panel"
        ]
    );
}

/// The plugin the manual builds: it runs, and the manual has its lines.
#[test]
fn hello_is_the_plugin_of_the_manual() {
    let plugin = example("hello");
    let host = Rc::new(TestHost::default());
    let outcome = run_command(&plugin, "count", input(&module()), host.clone()).unwrap();
    assert!(outcome.edits.is_empty());
    assert_eq!(host.log_texts(), ["The module has 2 creature blueprints"]);

    // Asked, and answered no: nothing. Yes: every creature's comment.
    let outcome = run_command(&plugin, "stamp", input(&module()), host.clone()).unwrap();
    assert!(outcome.edits.is_empty());
    host.answers.borrow_mut().push_back(Some(Answer::Yes));
    let outcome = run_command(&plugin, "stamp", input(&module()), host).unwrap();
    assert_eq!(outcome.label, "Stamp creature comments");
    let mut ws = Workspace::new(module());
    ws.apply(Command::new(outcome.label, outcome.edits)).unwrap();
    ws.flush().unwrap();
    let guard = ws.module.gff(&key("guard.utc")).unwrap().unwrap();
    assert_eq!(
        guard.root.get("Comment"),
        Some(&Value::String(b"gate_guard: seen by Hello".to_vec()))
    );

    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        let text = std::fs::read_to_string(plugin.dir.join(file)).unwrap();
        for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with(';')) {
            assert!(guide.contains(line), "the manual lacks {file}'s line {line:?}");
        }
    }
}

#[test]
fn tag_conventions_fixes_what_its_check_finds() {
    let plugin = example("tag-conventions");
    let host = Rc::new(TestHost::default());
    let found = run_check(&plugin, "tag-case", input(&module()), host.clone()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].finding.resource, key("guard.utc"));
    assert_eq!(found[0].finding.message, "tag \"gate_guard\" is not upper case");
    // Its fix: that tag alone, as one step.
    let fix = found[0].fix.as_ref().unwrap();
    let mut ws = Workspace::new(module());
    ws.apply(fix.command()).unwrap();
    let guard = ws.doc(&key("guard.utc")).unwrap();
    assert_eq!(guard.root.get("Tag"), Some(&Value::String(b"GATE_GUARD".to_vec())));
    assert_eq!(ws.can_undo(), Some("Upper-case this tag"));

    let outcome = run_command(&plugin, "fix-tags", input(&module()), host.clone()).unwrap();
    assert_eq!(outcome.label, "Upper-case creature tags");
    assert_eq!(host.log_texts(), ["1 creature tags changed"]);
    let mut ws = Workspace::new(module());
    ws.apply(Command::new(outcome.label, outcome.edits)).unwrap();
    ws.flush().unwrap();
    let fixed = ws.module.gff(&key("guard.utc")).unwrap().unwrap();
    assert_eq!(fixed.root.get("Tag"), Some(&Value::String(b"GATE_GUARD".to_vec())));
    assert!(run_check(&plugin, "tag-case", input(&ws.module), host).unwrap().is_empty());
}

/// The example's own tests (`mg plugin test`) pass on its fixtures (one
/// of them a project, on which Moonglow's own `tag-unique` runs with no
/// game), and the manual shows their files and the check's fix as they
/// are.
#[test]
fn tag_conventions_passes_its_own_tests() {
    let plugin = example("tag-conventions");
    // (A game that is there is not read: builtin.toml says root = false.)
    let results =
        mg_plugin::run_tests(&plugin, None, &|_, _| Err("no game is to be read".to_string()));
    let builtin: Vec<&mg_plugin::TestResult> =
        results.iter().filter(|r| r.file == "builtin.toml").collect();
    assert_eq!(builtin.len(), 2, "{results:#?}");
    assert!(builtin.iter().all(|r| r.passed() && r.notes.is_empty()), "{results:#?}");
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 5, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");

    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    for file in ["tags.toml", "builtin.toml"] {
        let tests = std::fs::read_to_string(plugin.dir.join("tests").join(file)).unwrap();
        for line in tests.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
            assert!(guide.contains(line), "the manual lacks tests/{file}'s line {line:?}");
        }
    }
    for line in ["local fix = ctx.fix(\"Upper-case this tag\")", "fix = fix,"] {
        assert!(guide.contains(line), "the manual lacks main.luau's line {line:?}");
    }
}

/// The examples of API 0.6, an exporter and an importer, a wizard and a
/// panel: their own tests pass (an export's file, an import's edits, the
/// wizard's pages answered and refused, what the panel shows), and the
/// manual shows their code as it is.
#[test]
fn the_examples_of_0_6_pass_their_own_tests() {
    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    let examples: [(&str, usize, &[&str]); 3] = [
        (
            "creature-sheet",
            4,
            &[
                "mg.exporter(\"creatures-csv\", function(ctx, out)",
                "    out:write(csv.write(rows))",
                "mg.importer(\"creatures-csv\", function(ctx, file)",
            ],
        ),
        ("store-wizard", 4, &["mg.wizard(\"new-store\", {", "    finish = function(ctx, answers)"]),
        (
            "module-overview",
            3,
            &["mg.panel(\"overview\", function(ctx)", "refresh = \"edits, selection\""],
        ),
    ];
    for (name, tests, lines) in examples {
        let plugin = example(name);
        assert_eq!(plugin.manifest.api, "0.6", "{name}");
        let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
        assert_eq!(results.len(), tests, "{name}: {results:#?}");
        assert!(results.iter().all(|r| r.passed()), "{name}: {results:#?}");
        assert!(mg_plugin::test_faults(&plugin).is_empty(), "{name}");
        for line in lines {
            assert!(guide.contains(line), "the manual lacks {name}'s line {line:?}");
        }
    }
}

/// A resource's own events and the after-create hook (API 0.4): the
/// example's own tests pass (a save refused and warned of, a paste and a
/// new area edited), and the manual shows its save's handler as it is.
#[test]
fn house_rules_acts_on_its_events() {
    let plugin = example("house-rules");
    let on: Vec<mg_plugin::EventKind> = plugin.manifest.events.iter().map(|e| e.on).collect();
    use mg_plugin::EventKind as K;
    assert_eq!(on, [K::ResourceSaving, K::ObjectPasted, K::ResourceCreated]);
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 6, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");

    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    let code = std::fs::read_to_string(plugin.dir.join("main.luau")).unwrap();
    let start = code.find("mg.on(\"area-tags\"").unwrap();
    let end = start + code[start..].find("\nend)").unwrap();
    for line in code[start..end].lines().filter(|l| !l.trim().is_empty()) {
        assert!(guide.contains(line), "the manual lacks main.luau's line {line:?}");
    }
}

/// Settings (API 0.4): the example's own tests pass, its team's prefix
/// read from its fixture's moonglow.toml; and the manual shows its
/// settings as the manifest declares them.
#[test]
fn builder_tags_keeps_its_settings() {
    let plugin = example("builder-tags");
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 6, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");
    let scopes: Vec<(&str, mg_plugin::Scope)> =
        plugin.manifest.settings.iter().map(|s| (s.id.as_str(), s.scope)).collect();
    use mg_plugin::Scope::{Project, User, UserProject};
    assert_eq!(
        scopes,
        [
            ("prefix", Project),
            ("kinds", Project),
            ("max_length", Project),
            ("code", UserProject),
            ("strict", User)
        ]
    );
    // Its settings, and what sets one, are as the manual shows them.
    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    let cfg = std::fs::read_to_string(plugin.dir.join("plugin.cfg")).unwrap();
    let settings = &cfg[cfg.find("[setting]").unwrap()..];
    for line in settings.lines().filter(|l| !l.trim().is_empty()).take(12) {
        assert!(guide.contains(line), "the manual lacks plugin.cfg's line {line:?}");
    }
    for line in ["ctx.settings:set(\"code\", answer.code)", "local s = ctx.settings"] {
        assert!(guide.contains(line), "the manual lacks main.luau's line {line:?}");
    }
}

#[test]
fn store_markup_sets_what_its_form_says() {
    let plugin = example("store-markup");
    let host = Rc::new(TestHost::default());
    let values = BTreeMap::from([
        ("sell".to_string(), serde_json::json!(200)),
        ("buy".to_string(), serde_json::json!(40)),
        ("only".to_string(), serde_json::json!("shop_")),
    ]);
    host.answers.borrow_mut().push_back(Some(Answer::Values(values)));
    let outcome = run_command(&plugin, "set-markup", input(&module()), host.clone()).unwrap();
    let Question::Form { title, fields } = &host.asked.borrow()[0] else { panic!("no form") };
    assert_eq!(title, "Markup of 2 stores");
    assert_eq!(fields.len(), 3);
    let mut ws = Workspace::new(module());
    ws.apply(Command::new(outcome.label, outcome.edits)).unwrap();
    ws.flush().unwrap();
    let prices = |name: &str| {
        let g = ws.module.gff(&key(name)).unwrap().unwrap();
        (g.root.get("MarkUp").cloned(), g.root.get("MarkDown").cloned())
    };
    assert_eq!(prices("smith.utm"), (Some(Value::Int(200)), Some(Value::Int(40))));
    assert_eq!(prices("fence.utm"), (Some(Value::Int(120)), Some(Value::Int(60))));
    assert_eq!(host.log_texts(), ["1 of 2 stores set to sell at 200% and buy at 40%"]);

    // The form closed: nothing changes.
    let host = Rc::new(TestHost::default());
    let outcome = run_command(&plugin, "set-markup", input(&module()), host).unwrap();
    assert!(outcome.edits.is_empty());

    // No stores: it says so, and asks nothing more.
    let mut bare = Module::new();
    bare.set_info(&Gff::new(*b"IFO ")).unwrap();
    let host = Rc::new(TestHost::default());
    let outcome = run_command(&plugin, "set-markup", input(&bare), host.clone()).unwrap();
    assert!(outcome.edits.is_empty());
    assert_eq!(
        host.asked.borrow().as_slice(),
        [Question::Message("The module has no store blueprints.".into())]
    );
}

/// API 0.4: commands for what was right-clicked. A local variable set on
/// a placed object and a blueprint (one of that name replaced), the
/// game's blueprint left alone; and an area's objects counted.
/// A color field (API 0.8): the form asks for a color, starting from the
/// placeable's own, which the window draws on the placeables while it is
/// picked (its `variable`); what comes back, `"#rrggbb"`, is set.
#[test]
fn pick_tint_asks_for_a_color_and_sets_it() {
    use mg_core::ResRef;
    use mg_plugin::{FieldKind, Selected, Selection};
    use mg_rules::ObjectKind;
    let plugin = example("pick-tint");
    let mut m = module();
    let mut git = Gff::new(*b"GIT ");
    let mut rug = Struct::new(9);
    rug.set("Tag", Value::String(b"RUG".to_vec()));
    let mut var = Struct::new(0);
    var.set("Name", Value::String(b"tdod_tint".to_vec()));
    var.set("Type", Value::Dword(3));
    var.set("Value", Value::String(b"#2a4d8f".to_vec()));
    rug.set("VarTable", Value::List(vec![var]));
    git.root.set("Placeable List", Value::List(vec![rug]));
    m.set_gff(key("tavern.git"), &git).unwrap();
    let area = ResRef::from_str("tavern").unwrap();
    let selection = Selection {
        selected: vec![Selected::Object { area, kind: ObjectKind::Placeable, index: 0 }],
        ..Default::default()
    };
    let host = Rc::new(TestHost::default());
    let values = BTreeMap::from([("tint".to_string(), serde_json::json!("#ff0000"))]);
    host.answers.borrow_mut().push_back(Some(Answer::Values(values)));
    let outcome =
        run_command(&plugin, "pick-tint", Input { selection, ..input(&m) }, host.clone()).unwrap();
    let Question::Form { fields, .. } = &host.asked.borrow()[0] else { panic!("no form") };
    assert_eq!(
        fields[0].kind,
        FieldKind::Color { default: [0x2a, 0x4d, 0x8f], variable: Some("tdod_tint".into()) }
    );
    assert_eq!(outcome.label, "Tint #ff0000");
    let mut ws = Workspace::new(m);
    ws.apply(Command::new(outcome.label, outcome.edits)).unwrap();
    let g = ws.doc(&key("tavern.git")).unwrap();
    let vars = g.root.list("Placeable List").unwrap()[0].list("VarTable").unwrap();
    assert_eq!(vars.len(), 1, "replaced");
    assert_eq!(vars[0].string("Value"), Some(&b"#ff0000"[..]));
}

/// A page of Properties (API 0.15), the example `lock-notes`: a door's
/// and a placeable's, its own tests passing (the lock of the first of what
/// Properties shows, its note in a field whose command sets it on each).
#[test]
fn lock_notes_is_a_page_of_doors_and_placeables() {
    use mg_plugin::{PanelPlace, Target};
    use mg_rules::ObjectKind;
    let plugin = example("lock-notes");
    assert_eq!(plugin.manifest.api, "0.15");
    let page = &plugin.manifest.panels[0];
    assert_eq!(page.place, PanelPlace::Properties);
    for kind in [ObjectKind::Door, ObjectKind::Placeable] {
        assert!(page.page_of(Target::Placed(kind)) && page.page_of(Target::Blueprint(kind)));
    }
    assert!(!page.page_of(Target::Placed(ObjectKind::Creature)));
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 8, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");
    assert!(mg_plugin::test_faults(&plugin).is_empty());
}

/// A panel's fields (API 0.9), the example `tint-panel`: its own tests
/// pass (the selected placeable's tint in a color field with its
/// `variable` and its command, a choice of named tints each with its
/// swatch, and the commands run with the panel's values, `ctx.values`);
/// and what its panel returns is read as the window draws it.
#[test]
fn tint_panel_shows_the_tint_in_its_fields_and_sets_it() {
    use mg_core::ResRef;
    use mg_plugin::{Choice, Element, FieldKind, Selected, Selection};
    use mg_rules::ObjectKind;
    let plugin = example("tint-panel");
    assert_eq!(plugin.manifest.api, "0.9");
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 7, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");
    assert!(mg_plugin::test_faults(&plugin).is_empty());

    let mut m = module();
    let mut git = Gff::new(*b"GIT ");
    let mut rug = Struct::new(9);
    rug.set("Tag", Value::String(b"RUG".to_vec()));
    let mut var = Struct::new(0);
    var.set("Name", Value::String(b"tdod_tint".to_vec()));
    var.set("Type", Value::Dword(3));
    var.set("Value", Value::String(b"#A01010".to_vec()));
    rug.set("VarTable", Value::List(vec![var]));
    git.root.set("Placeable List", Value::List(vec![rug]));
    m.set_gff(key("tavern.git"), &git).unwrap();
    let area = ResRef::from_str("tavern").unwrap();
    let selection = Selection {
        selected: vec![Selected::Object { area, kind: ObjectKind::Placeable, index: 0 }],
        ..Default::default()
    };
    let host = Rc::new(TestHost::default());
    let shown =
        mg_plugin::run_panel(&plugin, "tint", Input { selection, ..input(&m) }, host).unwrap();
    let fields: Vec<_> = (shown.elements.iter())
        .filter_map(|e| match e {
            Element::Field { field, command } => Some((field, command.as_deref())),
            _ => None,
        })
        .collect();
    assert_eq!(fields.len(), 2);
    let (tint, command) = &fields[0];
    assert_eq!(
        (tint.id.as_str(), tint.label.as_str(), *command),
        ("tint", "Tint", Some("set-tint"))
    );
    assert_eq!(
        tint.kind,
        FieldKind::Color { default: [0xa0, 0x10, 0x10], variable: Some("tdod_tint".into()) }
    );
    let (named, command) = &fields[1];
    assert_eq!(*command, Some("set-preset"));
    let FieldKind::Choice { choices, default } = &named.kind else { panic!("{named:?}") };
    assert_eq!(choices[0], Choice::text("Custom"), "text alone: no swatch");
    assert_eq!(choices[1], Choice { text: "Crimson".into(), color: Some([0xa0, 0x10, 0x10]) });
    assert_eq!(choices.len(), 5);
    assert_eq!(*default, 1, "its own, by its text");
    assert_eq!(named.kind.default_value(), serde_json::json!("Crimson"));

    // The manual shows its code as it is.
    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    for (file, line) in [
        ("plugin.cfg", "hint = \"The tint of the placed placeables selected\""),
        ("main.luau", "            kind = \"color\","),
        ("main.luau", "            variable = VARIABLE,"),
        ("main.luau", "            command = \"set-tint\","),
        ("main.luau", "mg.command(\"set-tint\", function(ctx)"),
        ("main.luau", "    if not ctx.values.tint then"),
    ] {
        let text = std::fs::read_to_string(plugin.dir.join(file)).unwrap();
        assert!(text.lines().any(|l| l == line), "{file} lacks {line:?}");
        assert!(guide.contains(line), "the manual lacks {file}'s line {line:?}");
    }
}

/// `ctx.values` is the values a command is run with, by field id as a
/// form's come back; a command run from anywhere else gets an empty table.
#[test]
fn ctx_values_is_what_the_command_is_run_with() {
    let dir = mg_testkit::scratch_dir("plugin-ctx-values");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"t.values\"\nname = \"t\"\nversion = \"1.0.0\"\napi = \"0.9\"\nlicense = \"MIT\"\n\n\
         [command]\nid = \"go\"\ntitle = \"Go\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "local mg = require(\"@moonglow\")\nmg.command(\"go\", function(ctx)\n  \
         local n = 0\n  for _ in ctx.values do n += 1 end\n  \
         ctx.log:info(`{n} {ctx.values.tint} {ctx.values.count} {ctx.values.on}`)\nend)\n",
    )
    .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let host = Rc::new(TestHost::default());
    run_command(&plugin, "go", input(&module()), host.clone()).unwrap();
    let values = BTreeMap::from([
        ("tint".to_string(), serde_json::json!("#ff8000")),
        ("count".to_string(), serde_json::json!(3.5)),
        ("on".to_string(), serde_json::json!(true)),
    ]);
    run_command(&plugin, "go", Input { values, ..input(&module()) }, host.clone()).unwrap();
    assert_eq!(host.log_texts(), ["0 nil nil nil", "3 #ff8000 3.5 true"]);
}

/// What a panel's field is held to: a `kind`, its `value` (not a form's
/// `default`), an id of its own, a command the manifest declares; a
/// choice's options text or `{ text, color }` with a color `"#rrggbb"`.
#[test]
fn a_panel_s_fields_are_checked() {
    let dir = mg_testkit::scratch_dir("plugin-panel-fields");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"t.fields\"\nname = \"t\"\nversion = \"1.0.0\"\napi = \"0.9\"\nlicense = \"MIT\"\n\n\
         [panel]\nid = \"p\"\ntitle = \"P\"\n\n[command]\nid = \"go\"\ntitle = \"Go\"\n",
    )
    .unwrap();
    let cases: [(&str, &str); 7] = [
        (r##"{ type = "field", id = "a", value = "x" }"##, "kind = \"text\""),
        (r##"{ type = "field", kind = "text", id = "a", default = "x" }"##, "not default"),
        (r##"{ type = "field", kind = "slider", id = "a" }"##, "not \"slider\""),
        (
            r##"{ type = "field", kind = "check", id = "a" }, { type = "field", kind = "text", id = "a" }"##,
            "two fields \"a\"",
        ),
        (
            r##"{ type = "field", kind = "check", id = "a", command = "nope" }"##,
            "no command \"nope\"",
        ),
        (
            r##"{ type = "field", kind = "choice", id = "a", choices = { { color = "#ff0000" } } }"##,
            "{ text = \"…\", color = \"#rrggbb\" }",
        ),
        (
            r##"{ type = "field", kind = "choice", id = "a", choices = { { text = "Red", color = "red" } } }"##,
            "\"Red\"'s color is \"#rrggbb\", not \"red\"",
        ),
    ];
    for (elements, said) in cases {
        std::fs::write(
            dir.join("main.luau"),
            format!(
                "local mg = require(\"@moonglow\")\nmg.panel(\"p\", function(ctx) return {{ {elements} }} end)\n\
                 mg.command(\"go\", function(ctx) end)\n"
            ),
        )
        .unwrap();
        let plugin = Plugin::load(&dir).unwrap();
        let host = Rc::new(TestHost::default());
        let e = mg_plugin::run_panel(&plugin, "p", input(&module()), host).unwrap_err();
        assert!(e.to_string().contains(said), "{elements}: {e}");
    }
    // Each kind, its value as given, its command; texts as a test reads them.
    std::fs::write(
        dir.join("main.luau"),
        "local mg = require(\"@moonglow\")\nmg.panel(\"p\", function(ctx) return {\n  \
         { type = \"field\", kind = \"text\", id = \"t\", label = \"Name\", value = \"Rug\", command = \"go\" },\n  \
         { type = \"field\", kind = \"number\", id = \"n\", value = 4, min = 1, max = 9 },\n  \
         { type = \"field\", kind = \"check\", id = \"c\", label = \"On\", value = true },\n  \
         { type = \"field\", kind = \"color\", id = \"k\", label = \"Tint\", value = \"#FF8000\" },\n  \
         { type = \"field\", kind = \"choice\", id = \"h\", label = \"Hue\", choices = { \"Red\", { text = \"Blue\", color = \"#0000ff\" } }, value = \"Blue\" },\n\
         } end)\nmg.command(\"go\", function(ctx) end)\n",
    )
    .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let host = Rc::new(TestHost::default());
    let shown = mg_plugin::run_panel(&plugin, "p", input(&module()), host).unwrap();
    assert_eq!(shown.texts(), ["Name: Rug", "n: 4", "On: true", "Tint: #ff8000", "Hue: Blue"]);
    let mg_plugin::Element::Field { command, .. } = &shown.elements[0] else { panic!() };
    assert_eq!(command.as_deref(), Some("go"));
    let mg_plugin::Element::Field { command, .. } = &shown.elements[1] else { panic!() };
    assert_eq!(*command, None);
}

/// A form's choice may have swatches too (API 0.9): an option `{ text,
/// color }`, its value the text.
#[test]
fn a_form_s_choice_may_have_swatches() {
    use mg_plugin::{Choice, FieldKind};
    let dir = mg_testkit::scratch_dir("plugin-form-swatches");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"t.swatches\"\nname = \"t\"\nversion = \"1.0.0\"\napi = \"0.9\"\nlicense = \"MIT\"\n\n\
         [command]\nid = \"go\"\ntitle = \"Go\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "local mg = require(\"@moonglow\")\nmg.command(\"go\", function(ctx)\n  \
         local a = ctx.ui:form({ fields = { { id = \"h\", type = \"choice\", default = \"Blue\", \
         choices = { \"Red\", { text = \"Blue\", color = \"#0000FF\" } } } } })\n  \
         ctx.log:info(a.h)\nend)\n",
    )
    .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let host = Rc::new(TestHost::default());
    let values = BTreeMap::from([("h".to_string(), serde_json::json!("Red"))]);
    host.answers.borrow_mut().push_back(Some(Answer::Values(values)));
    run_command(&plugin, "go", input(&module()), host.clone()).unwrap();
    let Question::Form { fields, .. } = &host.asked.borrow()[0] else { panic!("no form") };
    assert_eq!(
        fields[0].kind,
        FieldKind::Choice {
            choices: vec![
                Choice::text("Red"),
                Choice { text: "Blue".into(), color: Some([0, 0, 255]) }
            ],
            default: 1,
        }
    );
    assert_eq!(host.log_texts(), ["Red"]);
}

/// A color field's default is `"#rrggbb"`; anything else is said.
#[test]
fn a_color_field_s_default_is_checked() {
    let dir = mg_testkit::scratch_dir("plugin-color-default");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"t.color\"\nname = \"t\"\nversion = \"1.0.0\"\napi = \"0.8\"\nlicense = \"MIT\"\n\n\
         [command]\nid = \"go\"\ntitle = \"Go\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "local mg = require(\"@moonglow\")\nmg.command(\"go\", function(ctx)\n  \
         ctx.ui:form({ fields = { { id = \"c\", type = \"color\", default = \"blue\" } } })\nend)\n",
    )
    .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let host = Rc::new(TestHost::default());
    let e = run_command(&plugin, "go", input(&module()), host).unwrap_err();
    assert!(e.to_string().contains("\"#rrggbb\", not \"blue\""), "{e}");
}

#[test]
fn set_local_acts_on_the_selection() {
    use mg_core::ResRef;
    use mg_plugin::{Selected, Selection, Target};
    use mg_rules::ObjectKind;
    let plugin = example("set-local");
    let decl = |id: &str| plugin.manifest.commands.iter().find(|c| c.id == id).unwrap().clone();
    assert_eq!(decl("set-local").targets.len(), 9);
    assert_eq!(decl("count-objects").targets, [Target::Area]);
    let mut m = module();
    let mut git = Gff::new(*b"GIT ");
    let mut chest = Struct::new(9);
    chest.set("Tag", Value::String(b"CHEST".to_vec()));
    let mut waypoint = Struct::new(5);
    waypoint.set("Tag", Value::String(b"WP_DOOR".to_vec()));
    git.root.set("Placeable List", Value::List(vec![chest]));
    git.root.set("WaypointList", Value::List(vec![waypoint.clone(), waypoint]));
    m.set_gff(key("tavern.git"), &git).unwrap();
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tag", Value::String(b"TAVERN".to_vec()));
    m.set_gff(key("tavern.are"), &are).unwrap();
    // The guard has the variable already, as an int.
    let mut guard = m.gff(&key("guard.utc")).unwrap().unwrap();
    let mut var = Struct::new(0);
    var.set("Name", Value::String(b"role".to_vec()));
    var.set("Type", Value::Dword(1));
    var.set("Value", Value::Int(7));
    guard.root.set("VarTable", Value::List(vec![var]));
    m.set_gff(key("guard.utc"), &guard).unwrap();

    let area = ResRef::from_str("tavern").unwrap();
    let selection = Selection {
        selected: vec![
            Selected::Object { area, kind: ObjectKind::Placeable, index: 0 },
            Selected::Blueprint(key("guard.utc")),
            Selected::Blueprint(key("nw_chest.utp")),
        ],
        open: Some(Selected::Area(area)),
        together: Vec::new(),
    };
    let host = Rc::new(TestHost::default());
    let values = BTreeMap::from([
        ("name".to_string(), serde_json::json!("role")),
        ("type".to_string(), serde_json::json!("string")),
        ("value".to_string(), serde_json::json!("workbench")),
    ]);
    host.answers.borrow_mut().push_back(Some(Answer::Values(values)));
    let run_on = Input { selection, ..input(&m) };
    let outcome = run_command(&plugin, "set-local", run_on, host.clone()).unwrap();
    let Question::Form { title, .. } = &host.asked.borrow()[0] else { panic!("no form") };
    assert_eq!(title, "A local variable on 2 objects", "not the game's blueprint");
    assert_eq!(outcome.label, "Set role");
    assert_eq!(host.log_texts(), ["CHEST: role = workbench", "gate_guard: role = workbench"]);
    let mut ws = Workspace::new(m.clone());
    ws.apply(Command::new(outcome.label, outcome.edits)).unwrap();
    let vars = |ws: &mut Workspace, name: &str, at: Option<(&str, usize)>| {
        let g = ws.doc(&key(name)).unwrap();
        let s = match at {
            Some((list, i)) => &g.root.list(list).unwrap()[i],
            None => &g.root,
        };
        (s.list("VarTable").unwrap().iter())
            .map(|v| {
                let text = |l: &str| String::from_utf8(v.string(l).unwrap().to_vec()).unwrap();
                (text("Name"), v.integer("Type").unwrap(), text("Value"))
            })
            .collect::<Vec<_>>()
    };
    let role = ("role".to_string(), 3, "workbench".to_string());
    assert_eq!(
        vars(&mut ws, "tavern.git", Some(("Placeable List", 0))),
        std::slice::from_ref(&role)
    );
    assert_eq!(vars(&mut ws, "guard.utc", None), [role], "the int replaced");

    // The area right-clicked; else the one open.
    let host = Rc::new(TestHost::default());
    let on = Selection { selected: vec![Selected::Area(area)], ..Default::default() };
    run_command(&plugin, "count-objects", Input { selection: on, ..input(&m) }, host.clone())
        .unwrap();
    let opened = Selection { open: Some(Selected::Area(area)), ..Default::default() };
    run_command(&plugin, "count-objects", Input { selection: opened, ..input(&m) }, host.clone())
        .unwrap();
    assert_eq!(
        host.log_texts(),
        ["TAVERN: 1 placeables, 2 waypoints", "TAVERN: 1 placeables, 2 waypoints"]
    );
    // Nothing selected, no area open: it says so.
    let host = Rc::new(TestHost::default());
    run_command(&plugin, "count-objects", input(&m), host.clone()).unwrap();
    assert_eq!(
        host.asked.borrow().as_slice(),
        [Question::Message("Right-click an area, or open one.".into())]
    );
}

/// With the game's data (where there is an install): class names come
/// from `classes.2da` and the talk table.
#[test]
fn creature_report_names_the_classes() {
    let root = mg_testkit::corpus!();
    let install = mg_resman::GameInstall::new(&root, None, "en");
    let rm = mg_testkit::shared_resman(&install).unwrap();
    let tlk = std::sync::Arc::new(mg_rules::GameData::open_tlk(&install).unwrap());
    let game = std::sync::Arc::new(mg_rules::GameData::with_shared_tlk(rm, tlk));
    let host = Rc::new(TestHost::default());
    let input = Input::new(module(), Some(game));
    let outcome =
        run_command(&example("creature-report"), "list-classes", input, host.clone()).unwrap();
    assert!(outcome.edits.is_empty());
    assert_eq!(
        host.log_texts(),
        [
            "captain.utc (CAPTAIN): Paladin 3",
            "guard.utc (gate_guard): Fighter 3",
            "2 creature blueprints"
        ]
    );
}

/// The example of `mg.nwsync` in the reference runs as it is: on a
/// module with no NWSync source, one whose builder turned it off, one
/// with no manifest here yet, and one with its content in the game data
/// (a hak newer on disk, data not downloaded, a Sync under way).
#[test]
fn the_nwsync_example_runs() {
    use mg_module::nwsync_content::{State, SurveyCounts};
    let reference = std::fs::read_to_string(docs().join("manual/17-plugin-api.md"))
        .unwrap()
        .replace("\r\n", "\n");
    let section = reference.split("### `mg.nwsync`").nth(1).unwrap();
    let code = section.split("```lua\n").nth(1).unwrap().split("```").next().unwrap();
    let url = "https://nwsync.example.org";
    let with = |team: &str, own: Option<&str>, known: Option<State>| {
        let root = mg_testkit::scratch_dir("plugin-nwsync-example");
        std::fs::write(root.join("moonglow.toml"), team).unwrap();
        if let Some(own) = own {
            std::fs::create_dir_all(root.join(".moonglow")).unwrap();
            std::fs::write(root.join(".moonglow/.gitignore"), "*\n").unwrap();
            std::fs::write(root.join(".moonglow/user.toml"), own).unwrap();
        }
        let mut m = module();
        m.project_file = mg_module::project_file::ProjectFile::read(&root);
        let host = Rc::new(TestHost::default());
        let input = Input { nwsync: known, ..input(&m) };
        mg_plugin::run_console(code, input, host.clone()).unwrap();
        host.log_texts()
    };
    let team = format!("[nwsync]\nsource = \"{url}\"\n");
    assert_eq!(with("", None, None), ["The module's haks don't come from NWSync"]);
    assert_eq!(
        with(&team, Some("[nwsync]\nsource = \"\"\n"), None),
        [format!("NWSync is turned off for you: {url}")]
    );
    assert_eq!(
        with(&team, None, None),
        [format!("No manifest of {url} is here yet: sync it in Build › NWSync Content")]
    );
    let known = State {
        source: url.into(),
        manifest: Some("89abcdef".repeat(5)),
        from: Some("cache"),
        resources: Some(1200),
        newer_on_disk: vec!["castle.hak".into()],
        survey: Some(SurveyCounts { missing: 7, ..Default::default() }),
        syncing: true,
        ..Default::default()
    };
    assert_eq!(
        with(&team, None, Some(known)),
        [
            "Manifest 89abcdef, 1200 resources, from cache",
            "castle.hak on disk is newer than the manifest: used over it",
            "7 data files are not downloaded yet",
            "A Sync is under way",
        ]
    );
}

/// The reference lists every name of the API, as the code builds it.
#[test]
fn the_reference_names_the_whole_api() {
    let mut names = api_names();
    names.extend(mg_plugin::external::EVENT_NAMES.map(String::from));
    assert!(names.len() > 40, "{names:?}");
    let reference = std::fs::read_to_string(docs().join("manual/17-plugin-api.md")).unwrap();
    let missing: Vec<&String> =
        names.iter().filter(|n| !reference.contains(&format!("`{n}"))).collect();
    assert!(missing.is_empty(), "not in docs/manual/17-plugin-api.md: {missing:?}");
    // And says which API it describes.
    assert!(reference.contains(&format!("API {}", mg_plugin::API)));
    let changes = std::fs::read_to_string(docs().join("plugins/CHANGES.md")).unwrap();
    assert!(changes.contains(&format!("## {}", mg_plugin::API)));
}

/// A function's parameters: each one's name, and whether it may be left
/// out.
type Params = Vec<(String, bool)>;

/// A parameter list (`a, b?` or `self: T, a: X, b: Y?`) split at its own
/// commas (not those in a type's brackets): each parameter's name and
/// whether it may be left out; `self` left out.
fn parameters(list: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let (mut depth, mut part) = (0i32, String::new());
    for c in list.chars().chain([',']) {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                let p = part.trim();
                let name = p.split(':').next().unwrap_or_default().trim().trim_end_matches('?');
                // (A function's type may end in `?`, its result's: not
                // the parameter's, unless the whole is bracketed.)
                let ty = p.split_once(':').map_or("", |(_, t)| t.trim());
                let optional = if ty.contains("->") {
                    ty.starts_with('(') && ty.ends_with(")?")
                } else {
                    p.ends_with('?')
                };
                if !p.is_empty() && name != "self" && name != "..." {
                    out.push((name.to_string(), optional));
                }
                part.clear();
                continue;
            }
            _ => {}
        }
        part.push(c);
    }
    out
}

/// The text inside the brackets that open at `from` (just after its `(`).
fn bracketed(text: &str) -> &str {
    let mut depth = 1;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return &text[..i];
                }
            }
            _ => {}
        }
    }
    text
}

/// What the reference's tables describe: each row's first code span, as a
/// name (`ctx.module:gff`) and, where it is a call, its parameters.
fn reference_rows(reference: &str) -> Vec<(String, Option<Params>)> {
    let mut out = Vec::new();
    for line in reference.lines() {
        let Some(rest) = line.strip_prefix("| `") else { continue };
        let Some(code) = rest.split('`').next() else { continue };
        let (name, call) = match code.split_once('(') {
            Some((name, args)) => (name, Some(parameters(bracketed(args)))),
            None => (code, None),
        };
        // (A name of the API: words joined by dots or a colon.)
        let named = name.contains(['.', ':'])
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.:".contains(c));
        if named {
            out.push((name.to_string(), call));
        }
    }
    out
}

/// A function's parameters as the type file declares it: a member of a
/// type (`gff: (self: Reader, name: string) -> …`) or one of `mg`'s
/// (`function mg.image(bytes: string, kind: string?)`, or a table's
/// member `parse = function(bytes: string)`).
fn typed_parameters(types: &str, of: Option<&str>, member: &str) -> Option<Vec<(String, bool)>> {
    let find = |within: &str, pattern: &str| {
        within.find(pattern).map(|at| parameters(bracketed(&within[at + pattern.len()..])))
    };
    match of {
        Some(of) => {
            let block = type_block(types, of);
            // (A member that only some have: `((self: …) -> …)?`.)
            (find(block, &format!(" {member}: (("))
                .or_else(|| find(block, &format!(" {member}: ("))))
            .or_else(|| {
                (matches!(of, "Game" | "Module"))
                    .then(|| find(type_block(types, "Reader"), &format!(" {member}: (")))
                    .flatten()
            })
        }
        None => find(types, &format!("function mg.{member}(")).or_else(|| {
            find(types, &format!(" {}= function(", member.rsplit('.').next()?.to_string() + " "))
        }),
    }
}

/// The reference, written by hand, held to the code where that can be
/// done mechanically: every name it describes is one of the API's (as the
/// code builds it), with its dot or colon; each function's parameters, and
/// which may be left out, as the type file declares them (the code's own
/// can't be read from it: Luau functions don't say); the events it lists
/// are the manifest's, the kinds of setting the manifest takes, and the
/// kinds of object a selection's `kind` names.
#[test]
fn the_reference_says_what_the_code_has() {
    let reference = std::fs::read_to_string(docs().join("manual/17-plugin-api.md")).unwrap();
    let types = std::fs::read_to_string(docs().join("plugins/types/moonglow.luau")).unwrap();
    let names = api_names();
    let rows = reference_rows(&reference);
    assert!(rows.len() > 100, "{}", rows.len());
    // Names: each one the API has. (What `mg.vars.describe` and
    // `mg.twoda.describe` return, `d.`, is described as a value of theirs.)
    let unknown: Vec<&String> = (rows.iter().map(|(n, _)| n))
        .filter(|n| !n.starts_with("d.") && !n.starts_with("d:") && !names.contains(n))
        .collect();
    assert!(unknown.is_empty(), "the reference describes what the API hasn't: {unknown:?}");
    // Parameters: as the type file declares them.
    let of = |owner: &str| -> Option<&str> {
        Some(match owner {
            "ctx.module" => "Module",
            "ctx.game" => "Game",
            "ctx.edit" => "Edit",
            "ctx.log" => "Log",
            "ctx.ui" => "Ui",
            "ctx.hak" => "Hak",
            "ctx.terrain" => "Terrain",
            "ctx.project" => "Project",
            "ctx.settings" => "Settings",
            "ctx.event" => "Event",
            "area" => "Area",
            "folder" => "Folder",
            "image" => "Image",
            "out" => "Out",
            "twoda" => "TwoDa",
            "tlk" => "Tlk",
            _ => return None,
        })
    };
    let mut differ = Vec::new();
    let mut compared = 0;
    for (name, call) in &rows {
        let Some(said) = call else { continue };
        let Some((owner, member)) = name.rsplit_once(['.', ':']) else { continue };
        let typed = match owner {
            "mg" | "mg.twoda" | "mg.tlk" | "mg.vars" => {
                let member = name.strip_prefix("mg.").unwrap_or(name);
                typed_parameters(&types, None, member)
            }
            "ctx" => typed_parameters(&types, Some("Context"), member),
            owner => of(owner).and_then(|o| typed_parameters(&types, Some(o), member)),
        };
        let Some(typed) = typed else { continue };
        compared += 1;
        let shape = |p: &[(String, bool)]| p.iter().map(|(_, o)| *o).collect::<Vec<bool>>();
        if shape(said) != shape(&typed) {
            differ.push(format!("{name}: the reference {said:?}, the type file {typed:?}"));
        }
    }
    assert!(compared > 60, "only {compared} functions compared");
    assert!(differ.is_empty(), "parameters that differ:\n{}", differ.join("\n"));
    // Kinds: the events, as the manifest names them, each a row of the
    // table of events.
    for kind in mg_plugin::EventKind::ALL {
        assert!(
            reference.contains(&format!("| `{}` ", kind.name())),
            "the reference's events lack {}",
            kind.name()
        );
    }
    // The kinds of setting, as the manifest's error lists those it takes.
    let refused = mg_plugin::Manifest::parse(
        "[plugin]\nid = \"a.b\"\nname = \"x\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \"MIT\"\n\
         \n[setting]\nid = \"x\"\ntype = \"nothing\"\n",
    )
    .unwrap_err();
    let list = refused.split("type is ").nth(1).unwrap().split(", not").next().unwrap();
    let kinds: Vec<&str> = list.split([',', ' ']).filter(|k| !k.is_empty() && *k != "or").collect();
    assert!(kinds.len() >= 8, "{kinds:?}");
    let writing = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    let settings_row = reference.lines().find(|l| l.starts_with("| `ctx.settings.<id>`")).unwrap();
    for k in &kinds {
        assert!(settings_row.contains(&format!("`{k}`")), "ctx.settings.<id> lacks {k}");
        assert!(writing.contains(&format!("`\"{k}\"`")), "Writing plugins' [setting] lacks {k}");
    }
    // The kinds a selected entry is, as a command's `for` names them.
    let kind_row = reference.lines().find(|l| l.starts_with("| `selected.kind`")).unwrap();
    for t in mg_plugin::Target::all() {
        assert!(
            kind_row.contains(&format!("`\"{}\"`", t.name())),
            "selected.kind lacks {}",
            t.name()
        );
    }
}

/// The block of a type in the type file: from `export type NAME =` to the
/// brace that closes it.
fn type_block<'a>(types: &'a str, name: &str) -> &'a str {
    let start = types
        .find(&format!("export type {name} ="))
        .unwrap_or_else(|| panic!("the type file has no type {name}"));
    let end = types[start..].find("\n}").map_or(types.len(), |e| start + e);
    &types[start..end]
}

/// Try the alias from the manual with Luau's type checker. The bad call
/// matters too: if the module were just `any`, both calls would pass.
#[test]
#[ignore = "needs luau-analyze on PATH"]
fn the_editor_checks_calls_through_the_moonglow_alias() {
    let dir = mg_testkit::scratch_dir("plugin-type-check");
    std::fs::create_dir(dir.join("types")).unwrap();
    std::fs::copy(docs().join("plugins/types/moonglow.luau"), dir.join("types/moonglow.luau"))
        .unwrap();
    let manual = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    let alias = manual.lines().find(|line| line.starts_with(r#"{ "aliases":"#)).unwrap();
    std::fs::write(dir.join(".luaurc"), alias).unwrap();
    let script = r#"--!strict
local mg = require("@moonglow")
mg.command("count", function(ctx: mg.Context)
    local n: mg.Value = mg.int(7)
    ctx.log:info(tostring(n.value))
    local d = mg.twoda.describe("")
    local t = mg.twoda.new({"Name"})
    d:faults(t)
    d:faults(t, nil, true)
end)
"#;
    let check = |source: &str| {
        std::fs::write(dir.join("main.luau"), source).unwrap();
        let out = std::process::Command::new("luau-analyze")
            .current_dir(&dir)
            .args(["types/moonglow.luau", "main.luau"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text)
    };
    let (ok, message) = check(script);
    assert!(ok, "{message}");
    let (ok, message) = check(&script.replace(":info", ":ifno"));
    assert!(!ok && message.contains("ifno"), "{message}");
    let (ok, message) = check(&script.replace("nil, true", "nil, 1"));
    assert!(!ok && message.contains("boolean"), "{message}");
}

/// The editor's type file is Luau that loads, and has every name too.
#[test]
fn the_type_file_has_the_whole_api() {
    let file = docs().join("plugins/types/moonglow.luau");
    let types = std::fs::read_to_string(&file).unwrap();
    let lua = mlua::Lua::new();
    let mg: mlua::Table = lua.load(types.as_str()).set_name("@moonglow.luau").eval().unwrap();
    assert_eq!(mg.get::<String>("api").unwrap(), mg_plugin::API);

    let mut missing = Vec::new();
    for name in api_names() {
        let has = match name.rsplit_once(['.', ':']) {
            Some(("mg", member)) => mg.contains_key(member).unwrap(),
            Some(("twoda", member)) => type_block(&types, "TwoDa").contains(&format!(" {member}:")),
            Some(("tlk", member)) => type_block(&types, "Tlk").contains(&format!(" {member}:")),
            Some((ctx, member)) => {
                // `ctx.module:gff` is `gff` of the type of `ctx.module`.
                let of = match ctx {
                    "ctx.module" => "Module",
                    "ctx.game" => "Game",
                    "ctx.edit" => "Edit",
                    "ctx.log" => "Log",
                    "ctx.ui" => "Ui",
                    "ctx.hak" => "Hak",
                    "ctx.terrain" => "Terrain",
                    "ctx.project" => "Project",
                    "area" => "Area",
                    "file" => "File",
                    "folder" => "Folder",
                    "image" => "Image",
                    "selected" => "Selected",
                    "fix" => "Fix",
                    "ctx.settings" => "Settings",
                    "ctx.event" => "Event",
                    "out" => "Out",
                    "ctx" | "ctx.plugin" => "Context",
                    other => panic!("no type for {other}"),
                };
                let field = format!(" {member}:");
                type_block(&types, of).contains(&field)
                    || (matches!(of, "Game" | "Module")
                        && type_block(&types, "Reader").contains(&field))
            }
            // (Luau's own: require, print.)
            None => true,
        };
        if !has {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "not in {}: {missing:?}", file.display());
}

/// A layer (API 0.12), the example `tile-magic`: its own tests pass (the
/// carriers it adds and changes, the entries of its layer, the script it
/// writes or refuses to), and the manual has the layer's lines.
#[test]
fn tile_magic_passes_its_own_tests() {
    let plugin = example("tile-magic");
    assert_eq!(plugin.manifest.api, "0.12");
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 14, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");
    assert!(mg_plugin::test_faults(&plugin).is_empty());
    let guide = std::fs::read_to_string(docs().join("manual/16-writing-plugins.md")).unwrap();
    let code = std::fs::read_to_string(plugin.dir.join("main.luau")).unwrap();
    let code = code.replace("\r\n", "\n");
    let layer = code.split("mg.layer(").nth(1).unwrap().split("\nend)").next().unwrap();
    assert!(guide.replace("\r\n", "\n").contains(layer), "the manual lacks the layer");
}

/// The reference's example of `ctx.project:set_claim` (API 0.14) runs: a
/// command that puts the areas chosen into a world, and warns of an area
/// the table has no row for.
#[test]
fn the_set_claim_example_runs() {
    use mg_plugin::{Answer, Selected, Selection};
    let reference = std::fs::read_to_string(docs().join("manual/17-plugin-api.md"))
        .unwrap()
        .replace("\r\n", "\n");
    let section = reference.split("### Setting a claim").nth(1).unwrap();
    let code = section.split("```lua\n").nth(1).unwrap().split("```").next().unwrap();
    let dir = mg_testkit::scratch_dir("plugin-set-claim-example");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.world\"\nname = \"World\"\nversion = \"1\"\napi = \"0.14\"\n\
         license = \"MIT\"\n[command]\nid = \"assign-world\"\ntitle = \"Assign World\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("main.luau"), format!("local mg = require(\"@moonglow\")\n{code}"))
        .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let root = mg_testkit::scratch_dir("plugin-set-claim-example-project");
    std::fs::write(root.join("moonglow.toml"), "[claims]\nfile = \"claims.2da\"\n").unwrap();
    std::fs::write(
        root.join("claims.2da"),
        "2DA V2.0\n\n    Area       Builder  Status   World\n\
         0   kz_square  ab       claimed  ****\n",
    )
    .unwrap();
    let mut m = module();
    m.project_file = mg_module::project_file::ProjectFile::read(&root);
    let area = |a: &str| Selected::Area(a.parse().unwrap());
    let on = Selection { selected: vec![area("kz_square"), area("kz_inn")], ..Default::default() };
    let host = Rc::new(TestHost::default());
    host.answers.borrow_mut().push_back(Some(Answer::Yes));
    let outcome =
        run_command(&plugin, "assign-world", Input { selection: on, ..input(&m) }, host.clone())
            .unwrap();
    assert_eq!(host.log_texts(), ["claims.2da: kz_inn has no row in the table"]);
    assert_eq!(outcome.claims.len(), 1);
    outcome.claims[0].write(&root.join("claims.2da")).unwrap();
    let after = std::fs::read_to_string(root.join("claims.2da")).unwrap();
    assert!(after.lines().nth(3).unwrap().ends_with("barovia"), "{after}");
}

/// The reference's example of `ctx.project` (API 0.13) runs: a check that
/// finds the areas of a world (a team's own column) not merged yet, with
/// who holds each.
#[test]
fn the_claims_example_runs() {
    let reference = std::fs::read_to_string(docs().join("manual/17-plugin-api.md"))
        .unwrap()
        .replace("\r\n", "\n");
    let section = reference.split("## `ctx.project`").nth(1).unwrap();
    let code = section.split("```lua\n").nth(1).unwrap().split("```").next().unwrap();
    let dir = mg_testkit::scratch_dir("plugin-claims-example");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.world\"\nname = \"World\"\nversion = \"1\"\napi = \"0.13\"\n\
         license = \"MIT\"\n[check]\nid = \"unmerged-world\"\ntitle = \"Unmerged\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("main.luau"), format!("local mg = require(\"@moonglow\")\n{code}"))
        .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let root = mg_testkit::scratch_dir("plugin-claims-example-project");
    std::fs::write(root.join("moonglow.toml"), "[claims]\nfile = \"claims.2da\"\n").unwrap();
    std::fs::write(
        root.join("claims.2da"),
        "2DA V2.0\n\n    Area       Builder  Status   World\n\
         0   kz_square  ab       claimed  1\n\
         1   kz_gate    ****     merged   1\n\
         2   kz_inn     ****     free     2\n\
         3   kz_bridge  cd       claimed  ****\n",
    )
    .unwrap();
    let mut m = module();
    m.project_file = mg_module::project_file::ProjectFile::read(&root);
    let found =
        run_check(&plugin, "unmerged-world", input(&m), Rc::new(TestHost::default())).unwrap();
    let said: Vec<String> = found.iter().map(|f| f.finding.message.clone()).collect();
    assert_eq!(
        said,
        ["kz_square is in world 1, held by ab", "kz_inn is in world 2, held by nobody"]
    );
}

#[test]
fn shape_preview_uses_the_creatures_own_row_and_withdraws_without_it() {
    use mg_image::mtr::{MaterialValue, Param};
    use mg_plugin::{PreviewInput, run_preview};
    use std::sync::Arc;

    let plugin = example("shape-preview");
    let host = Rc::new(TestHost::default());
    let mut target = PreviewInput {
        resource: key("guard.utc"),
        kind: mg_rules::ObjectKind::Creature,
        area: None,
        selected: false,
        codepage: mg_core::Codepage::WINDOWS_1252,
        settings: Default::default(),
        fields: Arc::new(Struct::default()),
        table: Rc::new(|name| {
            assert_eq!(name.as_str(), Some("shapeprofiles"));
            Ok(Some(Arc::from(b"2DA V2.0\n\nWidth Height\n0 1 1\n1 1.1 0.9\n".as_slice())))
        }),
    };
    assert!(run_preview(&plugin, target.clone(), host.clone()).unwrap().is_empty());
    for row in [1, 2] {
        let mut var = Struct::default();
        var.set("Name", Value::String(b"shape_row".to_vec()));
        var.set("Type", Value::Dword(1));
        var.set("Value", Value::Int(row));
        Arc::make_mut(&mut target.fields).set("VarTable", Value::List(vec![var]));
        let out = run_preview(&plugin, target.clone(), host.clone()).unwrap();
        if row == 1 {
            assert_eq!(
                out,
                [
                    MaterialValue {
                        material: Some("body_mtr".into()),
                        name: "shapea".into(),
                        value: Param::Float(vec![1.1, 1., 0.9, 0.])
                    },
                    MaterialValue {
                        material: None,
                        name: "shapeindex".into(),
                        value: Param::Int(1)
                    },
                ]
            );
        } else {
            assert!(out.is_empty());
        }
    }
}
