use std::fs;

use mg_core::ResRef;
use mg_edit::{Command, Edit, GffPath};
use mg_gff::{Gff, Struct, Value};
use mg_image::mtr::{MaterialValue, Param};
use mg_module::Module;
use mg_preview::Preview;
use mg_rules::GameData;

use super::*;
use crate::model_view::Source;

fn key(name: &str, kind: ResType) -> ResKey {
    ResKey::parse(name, kind).unwrap()
}

fn window(test: &str) -> Moonglow {
    let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
    app.game = Some(Arc::new(GameData::new(
        mg_resman::ResMan::new(),
        mg_tlk::Tlk::new(mg_core::Language::ENGLISH),
    )));
    app.set_game_shaders(true);
    let mut module = Module::new();
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", Value::String(b"guard".to_vec()));
    guard.root.set("Choice", Value::Int(3));
    module.set_gff(key("guard", ResType::UTC), &guard).unwrap();
    let mut git = Gff::new(*b"GIT ");
    let mut other = guard.root.clone();
    other.set("Choice", Value::Int(7));
    git.root.set("Creature List", Value::List(vec![guard.root, other]));
    module.set_gff(key("town", ResType::GIT), &git).unwrap();
    app.ws = Some(Workspace::new(module));
    app.plugin_dir = Some(mg_testkit::scratch_dir(test));
    app
}

fn provider(app: &mut Moonglow, id: &str, body: &str) {
    let dir = app.plugin_dir.as_ref().unwrap().join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("plugin.cfg"),
        format!(
            "[plugin]\nid = {id}\nname = Shape\nversion = 1.0.0\napi = 0.18\nlicense = MIT\n\
         [setting]\nid = add\ntype = int\ndefault = 0\nscope = user\n\
         [preview]\nid = shape\nkinds = \"creature, placeable, item\"\n"
        ),
    )
    .unwrap();
    fs::write(
        dir.join("main.luau"),
        format!(
            "local mg = require(\"@moonglow\")\nmg.preview(\"shape\", function(ctx,t)\n{body}\nend)"
        ),
    )
    .unwrap();
    app.load_plugins();
    for installed in &app.plugins.installed {
        installed.plugin.as_ref().unwrap();
    }
    app.enable_plugin(id, true);
    assert!(app.enabled_plugins().iter().any(|p| p.manifest.id == id));
}

fn actor(i: usize) -> Source {
    Source::Instance {
        area: "town".parse().unwrap(),
        path: GffPath::root().item("Creature List", i),
    }
}

fn blueprint() -> Source {
    Source::Resource(key("guard", ResType::UTC))
}

fn frame(app: &mut Moonglow, ctx: &egui::Context, sources: &[Source]) {
    app.previews.seen.models.extend(sources.iter().filter_map(Target::model));
    app.preview_values_frame(ctx);
}

fn settle(app: &mut Moonglow, sources: &[Source]) {
    let ctx = egui::Context::default();
    let start = Instant::now();
    loop {
        frame(app, &ctx, sources);
        if !app.previews.under_way() {
            return;
        }
        assert!(start.elapsed().as_secs() < 30, "{:?}", app.plugins.preview_status);
        std::thread::yield_now();
    }
}

fn values(app: &Moonglow, source: &Source) -> Vec<Param> {
    let mut preview = Preview::model("creature");
    app.previews.append_model(source, &mut preview);
    preview.base.material_values.into_iter().map(|v| v.value).collect()
}

fn apply(app: &mut Moonglow, edit: Edit) {
    app.ws.as_mut().unwrap().apply(Command::new("Edit", vec![edit])).unwrap();
}

const CHOICE: &str = r#"return {{all=true, name="span", int=t.fields.Choice + ctx.settings.add}}"#;

#[test]
fn a_second_folder_with_the_same_id_cannot_restart_every_preview_on_every_frame() {
    let mut app = window("preview-duplicates");
    provider(&mut app, "test.shape", CHOICE);
    let plugins = app.plugin_dir.as_ref().unwrap();
    let first = plugins.join("test.shape");
    let other = plugins.join("z-copy");
    fs::create_dir(&other).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        fs::copy(first.join(file), other.join(file)).unwrap();
    }
    app.load_plugins();
    let mut previews = Previews::default();
    assert_eq!(previews.bindings(&mut app, true).len(), 1);
    assert!(previews.bindings(&mut app, true).is_empty());
    assert_eq!(previews.providers["test.shape"].plugin.dir, first);
    settle(&mut app, &[actor(0)]);
    assert_eq!(values(&app, &actor(0)), [Param::Int(3)]);
    settle(&mut app, &[actor(0)]);
    assert_eq!(app.previews.runs, 1);
}

#[test]
fn providers_read_the_object_once_and_only_edits_of_that_object_run_them_again() {
    let mut app = window("preview-edits");
    provider(&mut app, "test.shape", CHOICE);
    let town = key("town", ResType::GIT);
    let sources = [actor(0), actor(1), actor(0), blueprint()];
    let ws = app.ws.as_ref().unwrap();
    let revision = ws.revision();
    let original = ws.module.get(&town).unwrap().to_vec();
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(3)]);
    assert_eq!(values(&app, &actor(1)), [Param::Int(7)]);
    assert_eq!(values(&app, &blueprint()), [Param::Int(3)]);
    let usage = app.preview_value_usage();
    assert_eq!(usage.0, 3, "two views share the first actor");
    let ctx = egui::Context::default();
    for _ in 0..100 {
        frame(&mut app, &ctx, &sources);
    }
    assert_eq!(app.preview_value_usage(), usage);
    let ws = app.ws.as_ref().unwrap();
    assert_eq!((ws.revision(), ws.undo_depth(), ws.redo_depth()), (revision, 0, 0));
    assert_eq!(ws.module.get(&town).unwrap(), original);

    // A placed model can stay open when its area is covered. Only an
    // actual change in membership affects the provider's selected input.
    let area = town.resref;
    let mut v = crate::area_view::AreaView::new(area);
    v.selection = vec![(ObjectKind::Creature, 0), (ObjectKind::Creature, 1)];
    app.area_views.insert(area, v);
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 5);
    let version = app.previews.cache.version;
    app.area_views.get_mut(&area).unwrap().selection.reverse();
    settle(&mut app, &sources);
    assert_eq!(app.previews.cache.version, version);
    app.area_views.get_mut(&area).unwrap().selection.clear();
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 7);

    apply(
        &mut app,
        Edit::SetField {
            key: town,
            path: GffPath::root().item("Creature List", 0),
            label: "Choice".into(),
            value: Some(Value::Int(9)),
        },
    );
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(9)]);
    assert_eq!(app.previews.runs, 8);
    apply(
        &mut app,
        Edit::RemoveItem {
            key: town,
            path: GffPath::root(),
            list: "Creature List".into(),
            index: 0,
        },
    );
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(7)]);
    assert!(values(&app, &actor(1)).is_empty());
    app.ws.as_mut().unwrap().undo().unwrap();
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(9)]);
    assert_eq!(values(&app, &actor(1)), [Param::Int(7)]);
    app.ws.as_mut().unwrap().redo().unwrap();
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(7)]);
    assert!(values(&app, &actor(1)).is_empty());
}

#[test]
fn read_dependencies_include_misses_and_do_not_expire_other_layers() {
    let mut app = window("preview-2da");
    provider(
        &mut app,
        "test.z",
        r#"
        local n = tonumber(ctx.game:table("sizes"):get(0,"Span"))
        return {{material="body", name="SPAN", int=n}, {all=true, name="Span", int=n+1}}"#,
    );
    provider(&mut app, "test.a", CHOICE);
    let sources = [blueprint()];
    settle(&mut app, &sources);
    assert_eq!(app.plugins.preview_status["test.z"].failed, 1);
    assert_eq!(values(&app, &blueprint()), [Param::Int(3)]);
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 2);
    app.plugins.preview_retry.push("test.z".into());
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 3);
    let table = |name, n| Edit::SetResource {
        key: key(name, ResType::TWODA),
        data: Some(format!("2DA V2.0\n\nSpan\n0 {n}\n").into_bytes()),
    };
    apply(&mut app, table("other", 12));
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 3);
    apply(&mut app, table("sizes", 4));
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 4);
    assert_eq!(app.plugins.preview_status["test.z"].failed, 0);
    assert_eq!(values(&app, &blueprint()), [Param::Int(3), Param::Int(4), Param::Int(5)]);
    let mut line = String::new();
    app.previews.model_note(&blueprint(), &mut line);
    assert!(line.ends_with("test.a, test.z"));
    apply(&mut app, table("sizes", 8));
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 5);
    assert_eq!(values(&app, &blueprint()), [Param::Int(3), Param::Int(8), Param::Int(9)]);
    app.settings.disabled_plugin_previews.push("test.z".into());
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 5);
    assert_eq!(values(&app, &blueprint()), [Param::Int(3)]);
    assert!(app.plugin_enabled("test.z"));
    app.set_game_shaders(false);
    settle(&mut app, &sources);
    assert!(values(&app, &blueprint()).is_empty());
    assert_eq!(app.preview_value_usage(), (5, 0));
}

#[test]
fn late_answers_cannot_replace_newer_work_or_restore_a_disabled_provider() {
    let mut app = window("preview-late");
    provider(&mut app, "test.shape", CHOICE);
    let sources = [actor(0)];
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, &sources);
    let key = JobKey { plugin: "test.shape".into(), target: Target::model(&actor(0)).unwrap() };
    let Some(State::Running(ticket)) = app.previews.cache.state(&key) else { panic!() };
    let stop = ticket.0.clone();
    let late = || Reply {
        key: key.clone(),
        stop: stop.clone(),
        revision: 0,
        size: 0,
        reads: vec![],
        result: Ok(vec![MaterialValue {
            material: None,
            name: "bad".into(),
            value: Param::Int(11),
        }]),
    };
    app.settings
        .plugin_settings
        .entry("test.shape".into())
        .or_default()
        .insert("add".into(), 5.into());
    frame(&mut app, &ctx, &sources);
    assert!(stop.load(std::sync::atomic::Ordering::Relaxed));
    app.previews.accept(late(), app.ws.as_ref());
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(8)]);
    app.enable_plugin("test.shape", false);
    settle(&mut app, &sources);
    app.previews.accept(late(), app.ws.as_ref());
    assert!(values(&app, &actor(0)).is_empty());
    app.enable_plugin("test.shape", true);
    fs::write(
        app.plugin_dir.as_ref().unwrap().join("test.shape/main.luau"),
        "require(\"@moonglow\").preview(\"shape\", function(ctx,t) return {} end)",
    )
    .unwrap();
    app.load_plugins();
    settle(&mut app, &sources);
    assert!(values(&app, &actor(0)).is_empty());
    assert_eq!(app.plugins.preview_status["test.shape"].failed, 0);
}

#[test]
fn static_placeables_raw_models_and_appearance_rows_run_no_code() {
    let mut app = window("preview-static");
    provider(&mut app, "test.shape", CHOICE);
    let mut obj = Gff::new(*b"UTP ");
    obj.root.set("Static", Value::Byte(1));
    obj.root.set("Choice", Value::Int(8));
    let k = key("torch", ResType::UTP);
    app.ws.as_mut().unwrap().module.set_gff(k, &obj).unwrap();
    let sources = [
        Source::Resource(k),
        Source::Resource(key("torch", ResType::MDL)),
        Source::Appearance { restype: ResType::UTP, row: 1 },
    ];
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 0);
    apply(
        &mut app,
        Edit::SetField {
            key: k,
            path: GffPath::root(),
            label: "Static".into(),
            value: Some(Value::Byte(0)),
        },
    );
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 1);
    assert_eq!(values(&app, &sources[0]), [Param::Int(8)]);
    app.ws.as_mut().unwrap().undo().unwrap();
    settle(&mut app, &sources);
    assert!(values(&app, &sources[0]).is_empty());
    assert_eq!(app.previews.runs, 1);
}

#[test]
fn a_held_item_reads_its_own_fields_and_tracks_its_container() {
    let mut app = window("preview-held");
    provider(&mut app, "test.shape", CHOICE);
    let mut item = Struct::default();
    item.set("Choice", Value::Int(17));
    let holder = GffPath::root().item("Creature List", 0);
    let held = Source::Instance {
        area: "town".parse().unwrap(),
        path: holder.clone().item("Equip_ItemList", 0),
    };
    apply(
        &mut app,
        Edit::SetField {
            key: key("town", ResType::GIT),
            path: holder,
            label: "Equip_ItemList".into(),
            value: Some(Value::List(vec![item])),
        },
    );
    let sources = [actor(0), held.clone()];
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(3)]);
    assert_eq!(values(&app, &held), [Param::Int(17)]);
    app.ws.as_mut().unwrap().undo().unwrap();
    settle(&mut app, &sources);
    assert!(values(&app, &held).is_empty());
    assert_eq!(values(&app, &actor(0)), [Param::Int(3)]);
}

#[test]
fn admission_is_bounded_and_a_deferred_target_can_move_into_view() {
    let mut app = window("preview-admission");
    provider(&mut app, "test.shape", CHOICE);
    settle(&mut app, &[]);
    let Previews { providers, cache, .. } = &mut app.previews;
    let area: ResRef = "town".parse().unwrap();
    let actor = |i| Target::Object(area, ObjectKind::Creature, i);
    let targets = || (0..4200).map(|i| (actor(i), false));
    cache.plan(providers, targets());
    assert_eq!(cache.wanted.len(), 4096);
    assert!(cache.full());
    while let Some(key) = cache.wanted.pop_front() {
        cache.complete(&key, Output { result: Ok(Vec::new()), tables: vec![] });
    }
    let bytes = cache.bytes();
    assert!(bytes <= 32 << 20);
    cache.plan(providers, targets());
    assert!(cache.wanted.is_empty());
    cache.plan(providers, std::iter::once((actor(4199), true)).chain(targets()));
    assert_eq!(cache.rows.len(), 4096);
    assert_eq!(cache.wanted.len(), 1);
    assert_eq!(cache.wanted[0].target, actor(4199));
    assert_eq!(cache.bytes(), bytes);
}

#[test]
fn a_table_that_arrives_in_flight_is_read_again_in_the_active_order() {
    use mg_resman::{LayerClass, MemContainer, priority};

    let mut app = window("preview-table-order");
    provider(
        &mut app,
        "test.table",
        r#"
        local t = ctx.game:table("rows")
        return {{all=true, name="span", int=tonumber(t:get(0,"Width"))}}"#,
    );
    let k = key("rows", ResType::TWODA);
    let sources = [blueprint()];
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, &sources);
    // Replies are taken only at the next frame. The pending job used
    // the old module's table snapshot, even if it has already finished.
    let data = |n| format!("2DA V2.0\n\nWidth\n0 {n}\n").into_bytes();
    apply(&mut app, Edit::SetResource { key: k, data: Some(data(6)) });
    settle(&mut app, &sources);
    assert_eq!(app.previews.runs, 2);
    assert_eq!(values(&app, &blueprint()), [Param::Int(6)]);
    assert_eq!(app.plugins.preview_status["test.table"].failed, 0);
    for (priority, name, class, n, expected) in [
        (priority::OVERRIDE, "override", LayerClass::Directory, 3, 6),
        (priority::HAK, "test.hak", LayerClass::Erf, 9, 9),
    ] {
        let mut layer = MemContainer::new();
        layer.insert(k, data(n));
        let game = Arc::get_mut(app.game.as_mut().unwrap()).unwrap();
        game.resman.add(priority, name, class, layer);
        app.load_order_changed();
        settle(&mut app, &sources);
        assert_eq!(values(&app, &blueprint()), [Param::Int(expected)]);
    }
}

#[test]
fn completion_order_does_not_determine_material_precedence() {
    let mut app = window("preview-order");
    provider(&mut app, "test.second", CHOICE);
    provider(&mut app, "test.first", CHOICE);
    let sources = [actor(0)];
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, &sources);
    // Starting the worker can use the first frame's budget. Give the second
    // job another pass without collecting the worker's replies.
    let mut previews = std::mem::take(&mut app.previews);
    previews.dispatch(&mut app, &ctx);
    app.previews = previews;
    // Deliver both current tickets in reverse order. The real completions
    // can no longer change either result.
    for (name, value) in [("test.second", 20), ("test.first", 10)] {
        let key = JobKey { target: Target::model(&sources[0]).unwrap(), plugin: name.into() };
        let Some(State::Running(ticket)) = app.previews.cache.state(&key) else { panic!() };
        let reply = Reply {
            key,
            stop: ticket.0.clone(),
            revision: app.ws.as_ref().unwrap().revision(),
            size: 0,
            reads: vec![],
            result: Ok(vec![MaterialValue {
                material: None,
                name: "span".into(),
                value: Param::Int(value),
            }]),
        };
        app.previews.accept(reply, app.ws.as_ref());
    }
    settle(&mut app, &sources);
    assert_eq!(values(&app, &actor(0)), [Param::Int(10), Param::Int(20)]);
}
