//! Models plugins' layers add to an area's view (`mg_ui::layers`).

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::common::*;

/// A layer that draws a model on each placeable tagged `mark`, a command
/// that places one, one that copies, and layers that go wrong.
const CODE: &str = r#"local mg = require("@moonglow")
mg.command("add", function(ctx)
    local area = ctx.module:resources("are")[1]
    ctx.edit:insert(area:gsub("%.are$", "") .. ".git", "/Placeable List", {
        __struct_id = 9,
        Tag = mg.string("mark"), Appearance = mg.dword(157),
        X = mg.float(20), Y = mg.float(20), Z = mg.float(0), Bearing = mg.float(0),
    })
end)
mg.command("copy", function(ctx) ctx.ui:copy("void main() {}") end)
mg.command("bad-copy", function(ctx)
    ctx.ui:copy("not this")
    error("broken")
end)
mg.layer("marks", function(ctx, area)
    local mode = ctx.settings.mode
    if mode == "fail" then error("broken") end
    while mode == "slow" do end
    local git = area .. ".git"
    local shown = {}
    for i, p in ctx.module:gff(git)["Placeable List"] or {} do
        if p.Tag == "mark" then
            table.insert(shown, {
                model = mode ~= "vfx" and (mode == "missing" and "no_such_model" or "ttr01_a01_01") or nil,
                vfx = mode == "vfx" and 347 or nil,
                on = { resource = git, path = `/Placeable List[{i - 1}]` },
                scale = 0.5, offset = { 0, 0, 1 },
            })
        end
    end
    if mode == "junk" then table.insert(shown, { model = "a" }) end
    return shown
end)
"#;

const CFG: &str = r#"[plugin]
id = "test.marks"
name = "Marks"
version = "1"
api = "0.12"
license = "MIT"

[command]
id = "add"
title = "Add a Mark"

[command]
id = "copy"
title = "Copy"

[command]
id = "bad-copy"
title = "Bad Copy"

[setting]
id = "mode"
type = "string"

[layer]
id = "marks"
title = "Marks"
hint = "A tile on each mark"
refresh = "edits"
"#;

fn marks(name: &str, mode: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness(name)?;
    h.state_mut().settings.no_grass = true;
    h.state_mut().settings.still_objects = true;
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    (view.grid, view.show_start) = (false, false);
    let dir = mg_testkit::scratch_dir(&format!("{name}-plugins"));
    write(&dir, mode);
    h.state_mut().plugin_dir = Some(dir);
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.marks", true);
    settle(&mut h);
    Some((h, area))
}

/// The plugin in `dir`, its setting `mode` so by default.
fn write(dir: &std::path::Path, mode: &str) {
    let dir = dir.join("marks");
    std::fs::create_dir_all(&dir).unwrap();
    let cfg =
        CFG.replace("type = \"string\"\n", &format!("type = \"string\"\ndefault = \"{mode}\"\n"));
    std::fs::write(dir.join("plugin.cfg"), cfg).unwrap();
    std::fs::write(dir.join("main.luau"), CODE).unwrap();
}

/// The plugin read again, as another version of it.
fn become_mode(h: &mut Harness<'_, Moonglow>, mode: &str) {
    write(&h.state().plugin_dir.clone().unwrap(), mode);
    h.state_mut().load_plugins();
    settle(h);
}

fn run(h: &mut Harness<'_, Moonglow>, command: &str) {
    h.state_mut().run_plugin_command("test.marks", command);
    settle(h);
}

fn models(h: &Harness<'_, Moonglow>, area: ResRef) -> usize {
    h.state().area_views[&area].layers.models()
}

fn label(h: &Harness<'_, Moonglow>, part: &str) -> bool {
    h.query_all_by_label_contains(part).next().is_some()
}

fn show<'h>(h: &'h Harness<'_, Moonglow>) -> egui_kittest::Node<'h> {
    h.get_by_role_and_label(egui::accesskit::Role::CheckBox, "Show")
}

fn logged(h: &Harness<'_, Moonglow>, part: &str) -> usize {
    h.state().log.entries.iter().filter(|e| e.1.contains(part)).count()
}

fn files(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<Vec<u8>> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    [ResType::ARE, ResType::GIT]
        .map(|t| ws.doc(&ResKey::new(area, t)).unwrap().to_bytes().unwrap())
        .to_vec()
}

/// Drawn after the command, gone after its Undo, hidden by Show and gone
/// with the plugin; nothing of it in the files, the model or what is
/// picked; an idle view is not drawn again for it.
#[test]
fn a_layer_is_drawn_with_the_area_and_is_not_in_it() {
    let Some((mut h, area)) = marks("ui-layer-drawn", "") else { return };
    h.hover_at(egui::pos2(1.0, 1.0));
    settle(&mut h);
    assert_eq!(models(&h, area), 0);
    assert!(!label(&h, "Marks shows"), "nothing to show, no bar");
    let before = files(&mut h, area);
    run(&mut h, "add");
    assert_eq!(models(&h, area), 1, "{:?}", h.state().log.entries);
    assert!(label(&h, "Marks shows 1 model: not saved"));
    assert_eq!(logged(&h, "The game data is still in use"), 0);
    let shown = h.render().expect("render");
    let placed = files(&mut h, area);
    let objects = h.state().area_views[&area].model.as_ref().unwrap().objects.len();

    // (The bar stays, so the pictures are of one size.)
    show(&h).click();
    settle(&mut h);
    h.hover_at(egui::pos2(1.0, 1.0));
    settle(&mut h);
    assert_eq!(models(&h, area), 0);
    assert!(label(&h, "Marks: 1 model hidden, not saved"));
    let hidden = h.render().expect("render");
    if let Some(dir) = shot_dir("ui-layer") {
        shown.save(dir.join("shown.png")).unwrap();
        hidden.save(dir.join("hidden.png")).unwrap();
    }
    let differ = shown.pixels().zip(hidden.pixels()).filter(|(a, b)| a != b).count();
    assert!(differ > 2000, "{differ}");
    show(&h).click();
    settle(&mut h);
    assert_eq!(models(&h, area), 1);
    assert_eq!(files(&mut h, area), placed, "shown, hidden, shown: nothing written");
    let view = &h.state().area_views[&area];
    assert_eq!(view.model.as_ref().unwrap().objects.len(), objects);

    // An idle view: neither run nor drawn again.
    let (runs, stamp) = (h.state().plugins.layers.runs, h.state().area_views[&area].layers.stamp());
    h.run_steps(20);
    assert_eq!(h.state().plugins.layers.runs, runs);
    assert_eq!(h.state().area_views[&area].layers.stamp(), stamp);

    // Run again by an edit of something else, with the same list: drawn as
    // it was.
    let key = ResKey::parse("zz_note", ResType::NSS).unwrap();
    let edit = mg_edit::Edit::SetResource { key, data: Some(b"// a".to_vec()) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Note", vec![edit])));
    settle(&mut h);
    assert!(h.state().plugins.layers.runs > runs);
    assert_eq!(h.state().area_views[&area].layers.stamp(), stamp);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);

    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(models(&h, area), 0);
    assert_eq!(files(&mut h, area), before);
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    assert_eq!(models(&h, area), 1);
    h.state_mut().enable_plugin("test.marks", false);
    settle(&mut h);
    assert_eq!(models(&h, area), 0);
    assert!(!label(&h, "Marks shows"));
    h.state_mut().enable_plugin("test.marks", true);
    settle(&mut h);
    assert_eq!(models(&h, area), 1, "drawn as soon as it is enabled");
}

/// A layer's object deleted is not drawn until it runs again, and its
/// line counts those that are there.
#[test]
fn a_layer_follows_its_objects() {
    let Some((mut h, area)) = marks("ui-layer-objects", "") else { return };
    run(&mut h, "add");
    run(&mut h, "add");
    assert_eq!(models(&h, area), 2);
    // (Its plugin's command run: the layer too, nothing edited.)
    let runs = h.state().plugins.layers.runs;
    run(&mut h, "copy");
    assert!(h.state().plugins.layers.runs > runs);
    let at = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        let placed = view.layers.placed_for_tests(view);
        placed.iter().map(|m| m.w_axis.truncate()).collect::<Vec<_>>()
    };
    let was = at(&h);
    assert_eq!(was[0].to_array(), [20.0, 20.0, 1.0], "on its object, offset");
    let key = ResKey::new(area, ResType::GIT);
    let objects = &h.state().area_views[&area].model.as_ref().unwrap().objects;
    let placeables = objects.iter().filter(|o| o.kind == mg_area::ObjectKind::Placeable);
    let last = placeables.map(|o| o.index).max().unwrap();
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root().item("Placeable List", last),
        label: "X".into(),
        value: Some(mg_gff::Value::Float(30.0)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Move", vec![edit])));
    settle(&mut h);
    assert_eq!(at(&h)[1].x, 30.0);
    assert_eq!(at(&h)[0], was[0]);
}

/// What goes wrong: an entry left out is said once, a failing layer's
/// models go and the bar says so, one that takes too long keeps its list.
#[test]
fn a_layer_that_goes_wrong_says_so() {
    let Some((mut h, area)) = marks("ui-layer-wrong", "junk") else { return };
    run(&mut h, "add");
    assert_eq!(models(&h, area), 1);
    assert!(label(&h, "Marks shows 1 model: not saved"));
    run(&mut h, "add");
    assert_eq!(logged(&h, "entry 2: an entry has an at"), 1, "{:?}", h.state().log.entries);
    become_mode(&mut h, "missing");
    assert_eq!(models(&h, area), 0);
    assert!(label(&h, "Marks shows 0 of 2 models: not saved"));
    for _ in 0..2 {
        show(&h).click();
        settle(&mut h);
    }
    assert_eq!(logged(&h, "no model no_such_model"), 1, "said once");
    become_mode(&mut h, "fail");
    assert_eq!(models(&h, area), 0);
    assert!(label(&h, "Marks failed: see the log"));
    assert_eq!(logged(&h, "broken"), 1);
    become_mode(&mut h, "slow");
    assert!(label(&h, "Marks took too long: nothing to show"));
    become_mode(&mut h, "");
    assert_eq!(models(&h, area), 2);
    // (It had a list: gone with the run that fails.)
    let code = h.state().plugin_dir.clone().unwrap().join("marks/main.luau");
    std::fs::write(&code, CODE.replace("if mode == \"fail\"", "if true")).unwrap();
    run(&mut h, "add");
    assert_eq!(models(&h, area), 0);
    assert!(label(&h, "Marks failed: see the log"));
}

/// A layer that runs past its time never holds the window: each frame is
/// drawn while it runs, and its last list stays, the bar saying so.
#[test]
fn a_layer_past_its_time_does_not_hold_the_window() {
    let Some((mut h, area)) = marks("ui-layer-slow", "") else { return };
    run(&mut h, "add");
    assert_eq!(models(&h, area), 1);
    // (Its code changed under it, its list kept: it is run again by an edit.)
    let code = h.state().plugin_dir.clone().unwrap().join("marks/main.luau");
    std::fs::write(&code, CODE.replace("while mode == \"slow\"", "while true")).unwrap();
    h.state_mut().background_jobs = true;
    let key = ResKey::new(area, ResType::GIT);
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root().item("Placeable List", 0),
        label: "Z".into(),
        value: Some(mg_gff::Value::Float(0.5)),
    };
    let runs = h.state().plugins.layers.runs;
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Move", vec![edit])));
    let began = Instant::now();
    while h.state().plugins.layers.runs == runs {
        h.step();
        assert!(began.elapsed() < Duration::from_secs(20), "never begun");
        std::thread::sleep(Duration::from_millis(5));
    }
    // Run beside the window: the frames it takes meanwhile, at least a few,
    // and the one it begins in returned before the run was over.
    let mut frames = 0;
    while h.state().plugins.layers.running() {
        h.step();
        frames += 1;
        assert_eq!(models(&h, area), 1, "the last list stays");
        let runs = h.state().plugins.layers.runs;
        assert!(began.elapsed() < Duration::from_secs(20), "never stopped: {frames} {runs}");
    }
    assert!(frames > 0, "the frame waited for the run");
    settle(&mut h);
    assert_eq!(models(&h, area), 1);
    assert!(label(&h, "It took too long, so these are from its last run"));
}

/// A run that can't be stopped (one call of its code's that takes long) is
/// not waited for: not by what wants the game's data, nor by a frame, nor
/// as its plugin is disabled. It is stuck until the test lets it go, so
/// the window is seen to go on while it holds the game's data.
#[test]
fn a_layer_that_can_not_be_stopped_does_not_hold_the_window() {
    let Some((mut h, area)) = marks("ui-layer-stuck", "") else { return };
    run(&mut h, "add");
    h.state_mut().background_jobs = true;
    // (Longer than the thread below lets it be.)
    h.state_mut().release_wait = Duration::from_secs(60);
    let stuck = h.state().plugins.layers.stuck.clone();
    stuck.store(true, Ordering::Relaxed);
    // (What waits for it fails and ends: let go after a while.)
    let (over, watched) = std::sync::mpsc::channel::<()>();
    let free = stuck.clone();
    let watch = std::thread::spawn(move || {
        if watched.recv_timeout(Duration::from_secs(30)).is_err() {
            free.store(false, Ordering::Relaxed);
        }
    });
    let key = ResKey::new(area, ResType::GIT);
    let edit = |z: f32| {
        let edit = mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root().item("Placeable List", 0),
            label: "Z".into(),
            value: Some(mg_gff::Value::Float(z)),
        };
        mg_ui::Action::Apply(mg_edit::Command::new("Move", vec![edit]))
    };
    let runs = h.state().plugins.layers.runs;
    let frames = |h: &mut Harness<'_, Moonglow>| {
        for _ in 0..5 {
            h.step();
            assert!(stuck.load(Ordering::Relaxed), "the window waited for the run");
        }
    };
    h.state_mut().actions.push(edit(0.5));
    while h.state().plugins.layers.runs == runs {
        h.step();
        assert!(stuck.load(Ordering::Relaxed), "never begun");
        std::thread::sleep(Duration::from_millis(5));
    }
    frames(&mut h);
    h.state_mut().reload_resources(true);
    assert!(stuck.load(Ordering::Relaxed), "what wants the game's data waited for the run");
    assert!(h.state().game_changes_waiting());
    h.state_mut().actions.push(edit(0.75));
    frames(&mut h);
    h.state_mut().enable_plugin("test.marks", false);
    h.state_mut().actions.push(edit(1.0));
    frames(&mut h);
    assert!(h.state().plugins.layers.thread_alive());
    // Let go, the game's data is changed as was asked.
    over.send(()).unwrap();
    watch.join().unwrap();
    stuck.store(false, Ordering::Relaxed);
    settle(&mut h);
    h.state_mut().release_wait = Duration::from_secs(10);
    let began = Instant::now();
    while h.state().game_changes_waiting() || h.state().plugins.layers.thread_alive() {
        h.step();
        assert!(began.elapsed() < Duration::from_secs(120), "never let go");
        std::thread::sleep(Duration::from_millis(10));
    }
    settle(&mut h);
}

/// Another tile's bar and a layer's line, one over the other.
#[test]
fn a_layer_s_line_is_beside_set_tile_s() {
    let Some((mut h, area)) = marks("ui-layer-bar", "") else { return };
    run(&mut h, "add");
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let was = mg_ui::swaps::Swap::of(&view.model.as_ref().unwrap().tiles[0]);
    view.swaps.set(0, was, mg_ui::swaps::Swap { id: 1, turn: 1, ..was });
    settle(&mut h);
    let swap = h.get_by_label("Showing 1 other tile: not saved").rect();
    let layer = h.get_by_label("Marks shows 1 model: not saved").rect();
    assert!(swap.bottom() <= layer.top(), "{swap} {layer}");
    h.get_by_label("Clear").click();
    settle(&mut h);
    assert!(!label(&h, "Showing 1 other tile"));
    assert!(label(&h, "Marks shows 1 model: not saved"));
}

/// The bar as it looks, at 1 and 2 pixels a point, wide and narrow.
#[test]
fn a_layer_s_bar_pictures() {
    let Some(dir) = shot_dir("ui-layer-bar-looks") else { return };
    let Some((mut h, area)) = marks("ui-layer-bar-looks-module", "") else { return };
    run(&mut h, "add");
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let was = mg_ui::swaps::Swap::of(&view.model.as_ref().unwrap().tiles[0]);
    view.swaps.set(0, was, mg_ui::swaps::Swap { id: 1, turn: 1, ..was });
    for (scale, width) in [(1.0, 1160.0), (1.0, 760.0), (2.0, 1160.0), (2.0, 760.0)] {
        h.set_pixels_per_point(scale);
        h.step();
        h.set_size(egui::vec2(width, 700.0));
        settle(&mut h);
        h.render().expect("render").save(dir.join(format!("{scale}-{width}.png"))).unwrap();
    }
}

/// The bar with what the caps left out, of one layer and of another.
#[test]
fn a_layer_s_cap_pictures() {
    let Some(dir) = shot_dir("ui-layer-cap-looks") else { return };
    let some = many(300, "ttr01_a01_01");
    let of = [("a", some.as_str()), ("b", some.as_str()), ("c", some.as_str())];
    let Some((mut h, _)) = layers("ui-layer-cap-looks-module", &of) else { return };
    for (scale, width) in [(1.0, 1160.0), (1.0, 760.0), (2.0, 1160.0), (2.0, 760.0)] {
        h.set_pixels_per_point(scale);
        h.step();
        h.set_size(egui::vec2(width, 700.0));
        settle(&mut h);
        h.render().expect("render").save(dir.join(format!("{scale}-{width}.png"))).unwrap();
    }
}

/// `ctx.ui:copy` puts its text on the clipboard once its command is done;
/// a command that fails copies nothing.
#[test]
fn a_command_s_text_is_copied() {
    let Some((mut h, _)) = marks("ui-layer-copy", "") else { return };
    let copied = |h: &mut Harness<'_, Moonglow>, command: &str| {
        h.state_mut().run_plugin_command("test.marks", command);
        for _ in 0..10 {
            h.step();
            let commands = &h.output().platform_output.commands;
            let text = commands.iter().find_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            });
            if text.is_some() {
                return text;
            }
        }
        None
    };
    assert_eq!(copied(&mut h, "copy").as_deref(), Some("void main() {}"));
    assert_eq!(copied(&mut h, "bad-copy"), None);
}

/// A window with a plugin of these layers, each given by its id and the
/// body of its handler.
fn layers(name: &str, of: &[(&str, &str)]) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_harness(name)?;
    h.state_mut().settings.no_grass = true;
    h.state_mut().settings.still_objects = true;
    let dir = mg_testkit::scratch_dir(&format!("{name}-plugins"));
    let (mut cfg, mut code) = (String::new(), "local mg = require(\"@moonglow\")\n".to_string());
    for (id, body) in of {
        // (One named "once" does not follow the edits.)
        let refresh = if *id == "once" { "" } else { "refresh = \"edits\"\n" };
        cfg += &format!("\n[layer]\nid = \"{id}\"\ntitle = \"{id}\"\n{refresh}");
        code += &format!("mg.layer(\"{id}\", function(ctx, area)\n{body}\nend)\n");
    }
    let head = CFG.split("[command]").next().unwrap();
    std::fs::create_dir_all(dir.join("layers")).unwrap();
    std::fs::write(dir.join("layers/plugin.cfg"), format!("{head}{cfg}")).unwrap();
    std::fs::write(dir.join("layers/main.luau"), code).unwrap();
    h.state_mut().plugin_dir = Some(dir);
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin("test.marks", true);
    settle(&mut h);
    Some((h, area))
}

/// `n` of `model`, far from the view's middle.
fn many(n: usize, model: &str) -> String {
    format!(
        "local t = {{}}\nfor i = 1, {n} do\n t[i] = {{ model = \"{model}\", at = {{ 5000, 5000 }} }}\n\
         end\nreturn t"
    )
}

/// Whether the bar has this line (the log's has the layer before it).
fn bar(h: &Harness<'_, Moonglow>, text: &str) -> bool {
    h.query_all_by_label(text).count() > 0
}

/// The most a layer draws: under, at and one over, said with the cap and
/// the count in the bar and once in the log.
#[test]
fn a_layer_is_held_to_its_cap() {
    for n in [249, 250, 251] {
        let some = many(n, "ttr01_a01_01");
        let Some((h, area)) = layers("ui-layer-cap", &[("a", &some)]) else { return };
        assert_eq!(models(&h, area), n.min(250));
        let said = "1 of 251 left out: a layer has at most 250 entries";
        assert_eq!(bar(&h, said), n == 251, "{n}");
        assert_eq!(logged(&h, said), usize::from(n == 251));
        assert_eq!(logged(&h, "left out"), usize::from(n == 251));
    }
}

/// The most an area draws, over all its layers: under, at and one over.
#[test]
fn an_area_s_layers_are_held_to_its_cap() {
    let full = many(250, "ttr01_a01_01");
    for (b, c, drawn) in [(249, 0, 499), (250, 0, 500), (250, 1, 500)] {
        let (b, c) = (many(b, "ttr01_a01_01"), many(c, "ttr01_a01_01"));
        let of = [("a", full.as_str()), ("b", b.as_str()), ("c", c.as_str())];
        let Some((mut h, area)) = layers("ui-layer-area-cap", &of) else { return };
        assert_eq!(models(&h, area), drawn);
        let said = "1 of 1 left out: an area's layers draw at most 500 models";
        let over = c.contains("i = 1, 1 do");
        assert_eq!(bar(&h, said), over);
        assert_eq!(logged(&h, "left out"), usize::from(over), "{:?}", h.state().log.entries);
        if over {
            assert!(label(&h, "c shows 0 of 1 models: not saved"));
            // A layer hidden still counts: its room is not given to the next.
            let role = egui::accesskit::Role::CheckBox;
            h.get_all_by_role_and_label(role, "Show").next().unwrap().click();
            settle(&mut h);
            assert_eq!(models(&h, area), 250);
            assert!(bar(&h, said));
        }
    }
}

/// The triangles are the area's, not a layer's: 88 dragons of 2,153 and
/// 184 tiles of 329 are 250,000.
#[test]
fn an_area_s_layers_are_held_to_its_triangles() {
    let a = many(88, "c_drgred");
    for n in [183, 184, 185] {
        let b = many(n, "ttr01_a01_01");
        let of = [("a", a.as_str()), ("b", b.as_str())];
        let Some((h, area)) = layers("ui-layer-triangles", &of) else { return };
        assert_eq!(models(&h, area), 88 + n.min(184));
        let triangles = h.state().area_views[&area].layers.triangles();
        assert_eq!(triangles, 250_000 - if n == 183 { 329 } else { 0 });
        let said = "1 of 185 left out: an area's layers draw at most 250,000 triangles";
        assert_eq!(bar(&h, said), n == 185, "{n}");
        assert_eq!(logged(&h, "left out"), usize::from(n == 185));
    }
}

/// A layer's list replaced: what it had before does not count.
#[test]
fn a_layer_s_old_entries_do_not_count() {
    let body = |model: &str| {
        format!(
            "local n = #(ctx.module:gff(area .. \".git\")[\"WaypointList\"] or {{}})\n\
             local t = {{}}\nfor i = 1, 250 do\n t[i] = {{ model = \"{model}\", \
             at = {{ 5000, 5000 + n }} }}\nend\nreturn t"
        )
    };
    let body = body("ttr01_a01_01");
    let of = [("a", body.as_str()), ("b", body.as_str())];
    let Some((mut h, area)) = layers("ui-layer-replaced", &of) else { return };
    assert_eq!(models(&h, area), 500);
    let at = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        view.layers.placed_for_tests(view)[0].w_axis.y
    };
    let was = at(&h);
    let edit = mg_edit::Edit::RemoveItem {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root(),
        list: "WaypointList".to_string(),
        index: 0,
    };
    let command = mg_edit::Command::new("Edit", vec![edit]);
    h.state_mut().actions.push(mg_ui::Action::Apply(command));
    settle(&mut h);
    assert_eq!(at(&h), was - 1.0, "both run again");
    assert_eq!(models(&h, area), 500);
    assert_eq!(logged(&h, "left out"), 0, "{:?}", h.state().log.entries);
}

/// A row of `visualeffects.2da`: its one model at a point, its models on
/// an object's hooks; a row that isn't there, or has none, said.
#[test]
fn a_layer_draws_a_row_s_models() {
    let body = "return { { vfx = 347, at = { 10, 10, 1 }, scale = 2 }, { vfx = 999999, at = { 1, 1 } }, \
                { vfx = 0, at = { 1, 1 } } }";
    let Some((h, area)) = layers("ui-layer-row", &[("a", body)]) else { return };
    assert_eq!(models(&h, area), 1, "{:?}", h.state().log.entries);
    assert!(label(&h, "a shows 1 of 3 models"));
    assert_eq!(logged(&h, "visualeffects.2da has no row 999999"), 1);
    assert_eq!(logged(&h, "row 0 of visualeffects.2da has no model here"), 1);
    let view = &h.state().area_views[&area];
    let at = view.layers.placed_for_tests(view)[0];
    assert_eq!(at.w_axis.truncate().to_array(), [10.0, 10.0, 1.0]);
    assert!((at.x_axis.length() - 2.0).abs() < 1e-4, "{at}");
    drop(h);

    let Some((mut h, area)) = marks("ui-layer-row-on", "vfx") else { return };
    run(&mut h, "add");
    let view = &h.state().area_views[&area];
    let at = view.layers.placed_for_tests(view);
    assert_eq!(at.len(), 1, "{:?}", h.state().log.entries);
    // (On the object's ground hook, its offset over it.)
    let base = at[0].w_axis.truncate() - glam::vec3(20.0, 20.0, 1.0);
    assert!(base.length() < 0.5, "{base}");
}

/// A layer hidden is gone from the next picture drawn, at once: not when
/// the animations next step (which a window behind another's doesn't).
#[test]
fn a_layer_s_picture_is_drawn_anew_at_once() {
    let body = "return { { model = \"ttr01_a01_01\", at = { 5, 5 } } }";
    let Some((mut h, area)) = layers("ui-layer-picture", &[("a", body)]) else { return };
    // (The animations' step at its longest.)
    h.state_mut().area_views.get_mut(&area).unwrap().gpu_ms_given = Some(1000.0);
    let pictures = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].pictures;
    let stamp = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].layers.stamp();
    // (The pointer over it, so that only the click is new.)
    show(&h).hover();
    h.run_steps(2);
    let was = pictures(&h);
    h.run_steps(60);
    assert!(pictures(&h) < was + 10, "the picture is kept between steps");
    // Just drawn, the next step is a good while off.
    let was = pictures(&h);
    for _ in 0..120 {
        if pictures(&h) > was {
            break;
        }
        h.step();
    }
    let (was, before) = (pictures(&h), stamp(&h));
    show(&h).click();
    let mut frames = 0;
    while stamp(&h) == before && frames < 4 {
        h.step();
        frames += 1;
    }
    assert_ne!(stamp(&h), before, "the layer hidden");
    h.step();
    assert!(pictures(&h) > was, "drawn without it");
}

/// The caps' timing, by hand, in release, alone on the machine:
/// `layer_timing --ignored --nocapture`. Against 144 frames a second (6.94
/// ms for the CPU, and as long for the GPU), in a 3440 by 1400 window on a
/// 4 by 4 area, the view turned so that every frame draws it: how much a
/// layer adds to the median and to the 99th percentile over the same
/// view with an empty layer. Run with each shader setting. The test
/// checks what was drawn and reports the timing limits separately.
/// Models are a tenth of their size to measure the cost of many draws
/// while keeping the area they cover small.
#[test]
#[ignore]
fn layer_timing() {
    for on in [false, true] {
        eprintln!("Shaders {}", if on { "on" } else { "off" });
        with_game_shaders(on, time_layer_view);
    }
    time_layer_script();
}

fn time_layer_view() {
    const FRAME: f64 = 1000.0 / 144.0;
    const FRAMES: usize = 240;
    // (The CPU's median and 99th percentile, the GPU's, milliseconds.)
    type Times = [f64; 4];
    let time = |model: &str, each: &[usize]| {
        let bodies: Vec<String> = each
            .iter()
            .map(|n| {
                format!(
                    "local t = {{}}\nfor i = 1, {n} do\n t[i] = {{ model = \"{model}\", scale = 0.1, \
                     at = {{ i % 40, (i // 40) % 40, 1 }} }}\nend\nreturn t"
                )
            })
            .collect();
        let of: Vec<(&str, &str)> =
            ["a", "b"].into_iter().zip(bodies.iter().map(String::as_str)).collect();
        let Some((mut h, area)) = layers("ui-layer-timing", &of) else {
            assert!(!mg_testkit::corpus_required(), "layer timing needs the game and a GPU");
            return None;
        };
        h.set_size(egui::vec2(3440.0, 1400.0));
        settle(&mut h);
        let device = h.state().viewport.as_ref().unwrap().gpu.device.clone();
        let wait = || {
            let timeout = Some(Duration::from_secs(10));
            device.poll(wgpu::PollType::Wait { submission_index: None, timeout }).unwrap();
        };
        let mut counts = Vec::with_capacity(FRAMES);
        let (mut cpu, mut gpu) = (Vec::with_capacity(FRAMES), Vec::with_capacity(FRAMES));
        for i in 0..FRAMES + 30 {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            view.orbit.as_mut().unwrap().yaw += 0.01;
            let pictures = view.pictures;
            let began = Instant::now();
            h.step();
            let encoded = began.elapsed();
            wait();
            let drawn = began.elapsed() - encoded;
            assert!(h.state().area_views[&area].pictures > pictures, "a frame not drawn");
            if i >= 30 {
                let renderer = &h.state().viewport.as_ref().unwrap().renderer;
                let draws = &renderer.drawn;
                assert_eq!(renderer.game_shaders, chosen_game_shaders());
                assert_eq!(draws.game_pending, 0);
                assert_eq!(draws.game > 0, chosen_game_shaders());
                counts.push((draws.meshes, draws.game));
                cpu.push(encoded.as_secs_f64() * 1e3);
                gpu.push(drawn.as_secs_f64() * 1e3);
            }
        }
        let renderer = &h.state().viewport.as_ref().unwrap().renderer;
        let drawn = &renderer.drawn;
        eprintln!(
            "model {model} {each:?} batches {} meshes {} game {}",
            drawn.batches, drawn.meshes, drawn.game
        );
        let layers = &h.state().area_views[&area].layers;
        assert_eq!(layers.models(), each.iter().sum::<usize>());
        assert_eq!(layers.triangles() > 0, layers.models() > 0);
        let of = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            let (median, p99, most) = (v[FRAMES / 2], v[FRAMES * 99 / 100], v[FRAMES - 1]);
            eprintln!("    median {median:.2} ms, 99th {p99:.2} ms, worst {most:.2} ms");
            [median, p99]
        };
        let ([a, b], [c, d]) = (of(cpu), of(gpu));
        Some(([a, b, c, d], counts, layers.triangles()))
    };
    let (light, heavy) = ("ttr01_a01_01", "c_drgred");
    let Some((base, empty, _)) = time(light, &[0]) else { return };
    // A cap's steps: the most the median and the 99th percentile may grow
    // by, of the CPU's frame and of the GPU's.
    let step = |cap: &str, model: &str, each: &[usize], share: [f64; 2]| {
        let Some((t, counts, triangles)) = time(model, each) else { return };
        // The area itself uses game shaders. Check that the extra
        // meshes use them too, at each angle of the turn.
        let entries = each.iter().sum::<usize>();
        assert_eq!(counts.len(), FRAMES);
        for (&(meshes, game), &(before, stock)) in counts.iter().zip(&empty) {
            assert!(meshes > before, "no extra meshes for {entries} copies of {model}");
            if chosen_game_shaders() {
                assert_eq!(meshes - game, before - stock, "fallback shader on {model}");
            }
        }
        let more: Times = std::array::from_fn(|i| t[i] - base[i]);
        let ok = (0..4).all(|i| more[i] <= FRAME * share[i % 2]);
        eprintln!(
            "{} {cap} {model} {each:?}: {entries} placed, {triangles} triangles; CPU +{:.2} (99th \
             +{:.2}), GPU +{:.2} (99th +{:.2}) ms",
            if ok { "PASS" } else { "FAIL" },
            more[0],
            more[1],
            more[2],
            more[3]
        );
    };
    for n in [125, 250] {
        step("a layer's entries", light, &[n], [0.25, 0.5]);
    }
    for n in [125, 250] {
        step("an area's entries", light, &[n, n], [0.5, 1.0]);
    }
    // One copy gives the triangle count even when outside the view.
    let Some((_, _, one)) = time(heavy, &[1]) else { return };
    for most in [125_000, 250_000] {
        step("an area's triangles", heavy, &[most / one], [0.5, 1.0]);
    }
    // (The machine alone, and as it was: otherwise none of it counts.)
    let Some((again, ..)) = time(light, &[0]) else { return };
    let moved = (0..4).map(|i| (again[i] - base[i]).abs()).step_by(2).fold(0.0, f64::max);
    eprintln!(
        "{} drift of the empty view {moved:.2} ms",
        if moved <= 0.5 { "PASS" } else { "VOID" }
    );
}

/// The cost of running the plugin alone. It reads a variable on each
/// placeable and returns up to 2,000 entries.
fn time_layer_script() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let plugin = mg_plugin::Plugin::load(&dir.join("../../docs/plugins/examples/tile-magic"));
    let plugin = plugin.unwrap();
    for n in [250, 1000, 2000] {
        // (It reads them all, and is cut to the cap.)
        let mut m = mg_module::Module::new();
        m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
        let text = |s: &str| mg_gff::Value::String(s.as_bytes().to_vec());
        let mut var = mg_gff::Struct::new(0);
        var.set("Name", text("tm_model"));
        var.set("Type", mg_gff::Value::Dword(3));
        var.set("Value", text("ttr01_a01_01"));
        let mut p = mg_gff::Struct::new(9);
        p.set("Tag", text("tile_magic"));
        p.set("VarTable", mg_gff::Value::List(vec![var]));
        let mut git = mg_gff::Gff::new(*b"GIT ");
        git.root.set("Placeable List", mg_gff::Value::List(vec![p; n]));
        m.set_gff(ResKey::parse("glade", ResType::GIT).unwrap(), &git).unwrap();
        let host = std::rc::Rc::new(Quiet);
        let began = Instant::now();
        let input = mg_plugin::Input::new(m, None);
        let area = ResRef::from_str("glade").unwrap();
        let made = mg_plugin::run_layer(&plugin, "tiles", area, input, host);
        let took = began.elapsed().as_secs_f64() * 1e3;
        let entries = made.map(|l| l.entries.len()).unwrap();
        // (Half the 250 ms it is stopped at.)
        assert_eq!(entries, n.min(mg_plugin::MAX_LAYER));
        let ok = took <= 125.0;
        eprintln!("{} run of {n}: {took:.1} ms", if ok { "PASS" } else { "FAIL" });
    }
}

struct Quiet;

impl mg_plugin::Host for Quiet {
    fn log(&self, _: mg_plugin::Level, _: &str) {}

    fn ask(&self, _: &mg_plugin::Question) -> Option<mg_plugin::Answer> {
        None
    }
}

/// An entry whose object is gone is not drawn, the layer not run again;
/// a model is read again with the game's data.
#[test]
fn a_layer_s_models_follow_the_area_and_the_game_s_data() {
    let body = "return { { model = \"zz_layer\", at = { 5, 5 } },\n\
                { model = \"ttr01_a01_01\", on = area .. \".git/WaypointList[0]\" } }";
    let Some((mut h, area)) = layers("ui-layer-follow", &[("once", body)]) else { return };
    assert_eq!(models(&h, area), 1, "{:?}", h.state().log.entries);
    assert!(label(&h, "once shows 1 of 2 models"));
    // The model made, in the module.
    let game = h.state().game.clone().unwrap();
    let mdl = game.resman.get(&ResKey::parse("ttr01_a01_01", ResType::MDL).unwrap()).unwrap();
    let data = Some(mdl.into_owned());
    drop(game);
    let edit = |edit| mg_ui::Action::Apply(mg_edit::Command::new("Edit", vec![edit]));
    let key = ResKey::parse("zz_layer", ResType::MDL).unwrap();
    h.state_mut().actions.push(edit(mg_edit::Edit::SetResource { key, data }));
    settle(&mut h);
    // (Saved, the game's data has it.)
    let orders = h.state().load_orders();
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert!(h.state().load_orders() > orders, "{:?}", h.state().log.entries);
    settle(&mut h);
    assert_eq!(models(&h, area), 2, "{:?}", h.state().log.entries);
    // The waypoint gone.
    let runs = h.state().plugins.layers.runs;
    let key = ResKey::new(area, ResType::GIT);
    let path = mg_edit::GffPath::root();
    let list = "WaypointList".to_string();
    for index in [1, 0] {
        let (path, list) = (path.clone(), list.clone());
        h.state_mut().actions.push(edit(mg_edit::Edit::RemoveItem { key, path, list, index }));
        settle(&mut h);
    }
    assert_eq!(h.state().plugins.layers.runs, runs, "it does not follow edits");
    assert_eq!(models(&h, area), 1);
    assert!(label(&h, "once shows 1 model"));
}
