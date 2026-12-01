//! A layer (API 0.12): the models a plugin adds to an area's view, read
//! and held to its bounds; and `ctx.ui:copy`.

use std::rc::Rc;

use mg_core::ResRef;
use mg_gff::{Gff, Struct, Value};
use mg_module::Module;
use mg_plugin::{
    Added, Event, EventKind, Input, Layer, MAX_LAYER, Manifest, Plugin, PluginError, Spot,
    run_check, run_command, run_console, run_event, run_layer, run_panel,
};
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::common::TestHost;

/// A module of an area "here" with two placeables and a creature.
fn module() -> Module {
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let mut git = Gff::new(*b"GIT ");
    git.root.set("Placeable List", Value::List(vec![Struct::new(9), Struct::new(9)]));
    git.root.set("Creature List", Value::List(vec![Struct::new(4)]));
    m.set_gff(ResKey::from_filename("here.git").unwrap(), &git).unwrap();
    m
}

fn input() -> Input {
    Input::new(module(), None)
}

const HEAD: &str = "[plugin]\nid = \"test.layer\"\nname = \"Layers\"\nversion = \"1\"\n\
                    license = \"MIT\"\n";

fn written(name: &str, sections: &str, code: &str) -> Plugin {
    let dir = mg_testkit::scratch_dir(name);
    std::fs::write(dir.join("plugin.cfg"), format!("{HEAD}api = \"0.12\"\n\n{sections}")).unwrap();
    std::fs::write(dir.join("main.luau"), format!("local mg = require(\"@moonglow\")\n{code}"))
        .unwrap();
    Plugin::load(&dir).unwrap()
}

fn run(p: &Plugin, id: &str) -> Result<Layer, PluginError> {
    run_layer(p, id, ResRef::from_str("here").unwrap(), input(), Rc::new(TestHost::default()))
}

#[test]
fn a_manifest_declares_a_layer() {
    let l = "[layer]\nid = \"l\"\ntitle = \"L\"\nhint = \"H\"\nrefresh = \"edits\"\n";
    let m = Manifest::parse(&format!("{HEAD}api = \"0.12\"\n\n{l}")).unwrap();
    assert_eq!((m.ids("layer"), m.layers[0].hint.as_str()), (vec!["l"], "H"));
    assert!(m.layers[0].on_edits);
    let plain = "[layer]\nid = \"l\"\ntitle = \"L\"\n";
    let m = Manifest::parse(&format!("{HEAD}api = \"0.12\"\n\n{plain}")).unwrap();
    assert!(!m.layers[0].on_edits);
    let e = Manifest::parse(&format!("{HEAD}api = \"0.11\"\n\n{l}")).unwrap_err();
    assert!(e.contains("[layer] is plugin API 0.12"), "{e}");
    for (section, why) in [
        (format!("{l}\n{l}"), "a second layer \"l\""),
        ("[layer]\nid = \"l\"\n".into(), "title"),
        (format!("{plain}refresh = \"selection\"\n"), "a layer's refresh is \"edits\""),
        (format!("{plain}pages = \"2\"\n"), "has no key \"pages\""),
    ] {
        let e = Manifest::parse(&format!("{HEAD}api = \"0.12\"\n\n{section}")).unwrap_err();
        assert!(e.contains(why), "{section}: {e}");
    }
}

/// Its entries as they are read: what, where, turned, scaled and moved;
/// and its area.
#[test]
fn a_layer_returns_what_it_adds() {
    let p = written(
        "layer-read",
        "[layer]\nid = \"l\"\ntitle = \"L\"\n\n[layer]\nid = \"none\"\ntitle = \"N\"\n",
        r#"mg.layer("l", function(ctx, area)
    return {
        { model = "TNO01_e21_03", at = { 1, 2.5 } },
        { vfx = 347, on = { resource = area .. ".git", path = "/Placeable List[1]" },
          turn = 90, scale = 0.5, offset = { 1, 0, -2 } },
        { model = "x", on = area .. ".git/Creature List[0]" },
    }
end)
mg.layer("none", function(ctx, area) end)
"#,
    );
    let l = run(&p, "l").unwrap();
    assert_eq!((l.cut, l.faults.len()), (0, 0), "{:?}", l.faults);
    assert_eq!(
        l.lines(),
        [
            "model tno01_e21_03 at 1 2.5 0 turn 0 scale 1",
            "vfx 347 on /Placeable List[1] turn 90 scale 0.5 offset 1 0 -2",
            "model x on /Creature List[0] turn 0 scale 1",
        ]
    );
    assert_eq!(l.entries[1].shape, Added::Effect(347));
    assert_eq!(l.entries[1].spot, Spot::On(ObjectKind::Placeable, 1));
    assert_eq!(run(&p, "none").unwrap(), Layer::default());
    assert!(matches!(run(&p, "other"), Err(PluginError::Unknown { kind: "layer", .. })));
}

/// A faulty entry is left out and named; the others stay.
#[test]
fn a_layer_s_faulty_entries_are_left_out() {
    let far = "is farther than 10000 m";
    let spot = "has an at (a point) or an on";
    let shape = "has a model (a name) or a vfx (a row)";
    let cases = [
        ("1", "an entry is a table"),
        ("{ at = {1,1} }", shape),
        ("{ model = \"a\", vfx = 1, at = {1,1} }", shape),
        ("{ model = 3, at = {1,1} }", shape),
        ("{ vfx = 1.5, at = {1,1} }", shape),
        ("{ vfx = 0/0, at = {1,1} }", shape),
        ("{ vfx = -1, at = {1,1} }", "no row"),
        ("{ model = \"\", at = {1,1} }", "is no model's name"),
        ("{ model = \"a/b\", at = {1,1} }", "is no model's name"),
        ("{ model = \"abcdefghijklmnopq\", at = {1,1} }", "is no model's name"),
        ("{ model = \"a\" }", spot),
        ("{ model = \"a\", at = {1,1}, on = \"here.git/Placeable List[0]\" }", spot),
        ("{ model = \"a\", at = {1} }", "at is { x, y, z }"),
        ("{ model = \"a\", at = {1,{}} }", "at is { x, y, z }"),
        ("{ model = \"a\", at = 3 }", "at is { x, y, z }"),
        ("{ model = \"a\", at = {0/0,1} }", far),
        ("{ model = \"a\", at = {1/0,1} }", far),
        ("{ model = \"a\", at = {1,1,-10001} }", far),
        ("{ model = \"a\", at = {1,1}, offset = {1,20000,0} }", far),
        ("{ model = \"a\", at = {1,1}, scale = 0 }", "scale is over 0"),
        ("{ model = \"a\", at = {1,1}, scale = 20.5 }", "scale is a number"),
        ("{ model = \"a\", at = {1,1}, scale = 0/0 }", "scale is a number"),
        ("{ model = \"a\", at = {1,1}, scale = 1e-60 }", "scale is over 0"),
        ("{ model = \"a\", at = {1,1}, turn = 1/0 }", "turn is a number"),
        ("{ model = \"a\", at = {1,1}, turn = \"left\" }", "turn is a number"),
        ("{ model = \"a\", on = \"here.git/Placeable List[2]\" }", "no object placed in the area"),
        ("{ model = \"a\", on = \"there.git/Placeable List[0]\" }", "no object placed in the area"),
        ("{ model = \"a\", on = \"here.are\" }", "no object placed in the area"),
        ("{ model = \"a\", on = 4 }", "an entry is a resource's name"),
        ("setmetatable({}, { __index = function() error(\"no\") end })", "no"),
    ];
    for (i, (entry, why)) in cases.iter().enumerate() {
        let p = written(
            &format!("layer-fault-{i}"),
            "[layer]\nid = \"l\"\ntitle = \"L\"\n",
            &format!(
                "mg.layer(\"l\", function(ctx, area) return \
                 {{ {entry}, {{ model = \"good\", at = {{ 1, 1 }} }} }} end)\n"
            ),
        );
        let l = run(&p, "l").unwrap();
        assert_eq!(l.lines(), ["model good at 1 1 0 turn 0 scale 1"], "{entry}");
        assert_eq!(l.faults.len(), 1, "{entry}");
        assert!(l.faults[0].starts_with("entry 1: "), "{entry}: {:?}", l.faults);
        assert!(l.faults[0].contains(why), "{entry}: {:?}", l.faults);
    }
}

/// At most so many entries and so many faults named; within its time; it
/// only reads, and asks and copies nothing.
#[test]
fn a_layer_is_held_to_its_limits() {
    let ids = [
        "many", "under", "at", "over", "bad", "slow", "slowread", "edits", "set", "copy", "text",
        "fails",
    ];
    let sections: String =
        ids.map(|i| format!("[layer]\nid = \"{i}\"\ntitle = \"T\"\n\n")).concat();
    let p = written(
        "layer-limits",
        &format!("{sections}[setting]\nid = \"n\"\ntype = \"int\"\n"),
        r#"local function some(n, e)
    local t = {}
    for i = 1, n do table.insert(t, e) end
    return t
end
local one = { model = "a", at = { 1, 1 } }
mg.layer("many", function() return some(2500, one) end)
mg.layer("under", function() return some(249, one) end)
mg.layer("at", function() return some(250, one) end)
mg.layer("over", function() return some(251, one) end)
mg.layer("bad", function() return some(50, { model = "a" }) end)
-- (Not for ever: without its time budget the test fails, and ends.)
local function spin()
    local began = os.clock()
    while os.clock() - began < 20 do end
end
mg.layer("slow", function()
    spin()
    return {}
end)
mg.layer("slowread", function()
    return { setmetatable({}, { __index = spin }) }
end)
mg.layer("edits", function(ctx, area)
    ctx.edit:write("a.nss", "void main() {}")
    return {}
end)
mg.layer("set", function(ctx) ctx.settings:set("n", 2) end)
mg.layer("copy", function(ctx) ctx.ui:copy("x") end)
mg.layer("text", function(ctx) return "a" end)
mg.layer("fails", function(ctx) error("broken") end)
"#,
    );
    let many = run(&p, "many").unwrap();
    assert_eq!((many.entries.len(), many.cut), (250, 2250));
    for (id, cut) in [("under", 0), ("at", 0), ("over", 1)] {
        let l = run(&p, id).unwrap();
        assert_eq!((l.entries.len(), l.cut), (if id == "under" { 249 } else { 250 }, cut), "{id}");
    }
    let bad = run(&p, "bad").unwrap();
    assert_eq!((bad.faults.len(), bad.faults[20].as_str()), (21, "and 30 more"));
    for (id, why) in [
        ("slow", "ran out of time"),
        ("slowread", "ran out of time"),
        ("edits", "a layer only reads"),
        ("set", "a layer only reads: ctx.settings:set"),
        ("copy", "ctx.ui:copy is for a command"),
        ("text", "a layer returns a list"),
        ("fails", "broken"),
    ] {
        let began = std::time::Instant::now();
        let e = run(&p, id).unwrap_err();
        assert!(e.to_string().contains(why), "{id}: {e}");
        assert!(began.elapsed() < std::time::Duration::from_secs(20), "{id}");
    }
    let canceled = TestHost::default();
    canceled.cancel_after.set(Some(0));
    let area = ResRef::from_str("here").unwrap();
    let e = run_layer(&p, "slow", area, input(), Rc::new(canceled)).unwrap_err();
    assert!(matches!(e, PluginError::Canceled(_)), "{e}");
    // (An area there is nothing of: run all the same.)
    let nowhere = ResRef::from_str("nowhere").unwrap();
    let many = run_layer(&p, "many", nowhere, input(), Rc::new(TestHost::default())).unwrap();
    assert_eq!(many.entries.len(), MAX_LAYER);
}

/// `ctx.ui:copy` is a command's (and the console's), up to 1 MB; where the
/// host has no clipboard the log has the text.
#[test]
fn a_command_copies_text() {
    let p = written(
        "layer-copy",
        "[command]\nid = \"c\"\ntitle = \"C\"\n\n[command]\nid = \"big\"\ntitle = \"B\"\n\n\
         [command]\nid = \"over\"\ntitle = \"O\"\n\n[check]\nid = \"k\"\ntitle = \"K\"\n\n\
         [panel]\nid = \"p\"\ntitle = \"P\"\n\n[event]\nid = \"e\"\non = \"module-saved\"\n",
        r#"local function copy(ctx) ctx.ui:copy("void main() {}") end
mg.command("c", copy)
mg.command("big", function(ctx) ctx.ui:copy(string.rep("x", 1048576)) end)
mg.command("over", function(ctx) ctx.ui:copy(string.rep("x", 1048577)) end)
mg.check("k", copy)
mg.panel("p", copy)
mg.on("e", copy)
"#,
    );
    let host = Rc::new(TestHost::default());
    run_command(&p, "c", input(), host.clone()).unwrap();
    assert_eq!(host.log_texts(), ["copied:\nvoid main() {}"]);
    run_command(&p, "big", input(), host.clone()).unwrap();
    let e = run_command(&p, "over", input(), host.clone()).unwrap_err();
    assert!(e.to_string().contains("at most 1 MB"), "{e}");
    run_console("ctx.ui:copy(\"y\")", input(), host.clone()).unwrap();
    assert_eq!(host.log_texts()[2], "copied:\ny");
    let event = Event::new(EventKind::ModuleSaved, Vec::new());
    for e in [
        run_check(&p, "k", input(), host.clone()).unwrap_err(),
        run_panel(&p, "p", input(), host.clone()).unwrap_err(),
        run_event(&p, "e", &event, input(), host.clone()).unwrap_err(),
    ] {
        assert!(e.to_string().contains("ctx.ui:copy is for a command"), "{e}");
    }
    assert_eq!(host.log_texts().len(), 3, "nothing more copied");
}
