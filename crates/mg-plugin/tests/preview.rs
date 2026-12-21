//! A fresh, read-only Luau job per material preview.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use mg_core::Codepage;
use mg_gff::{Struct, Value};
use mg_image::mtr::{MaterialValue, Param};
use mg_module::Module;
use mg_plugin::{
    Input, Plugin, PluginError, PreviewInput, SettingValue, Settings, inspect, run_command,
    run_preview,
};
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::common::TestHost;

const CFG: &str = r#"[plugin]
id = "test.preview"
name = "Test"
api = "0.18"
license = "MIT"
version = "1"

[preview]
id = "shape"
kinds = "creature, item"
"#;

fn plugin(name: &str, extra: &str, code: &str) -> Plugin {
    let dir = mg_testkit::scratch_dir(name);
    std::fs::write(dir.join("plugin.cfg"), format!("{CFG}{extra}")).unwrap();
    std::fs::write(dir.join("main.luau"), format!("local mg = require('@moonglow')\n{code}"))
        .unwrap();
    Plugin::load(&dir).unwrap()
}

fn provider(name: &str, body: &str) -> Plugin {
    plugin(name, "", &format!("mg.preview('shape', function(ctx, target) {body} end)"))
}

fn input() -> PreviewInput {
    PreviewInput {
        kind: ObjectKind::Creature,
        resource: ResKey::from_filename("guard.utc").unwrap(),
        area: None,
        selected: false,
        fields: Arc::new(Struct::default()),
        settings: Settings::default(),
        codepage: Codepage::WINDOWS_1250,
        table: Rc::new(|_| panic!("unexpected table lookup")),
    }
}

fn run(p: &Plugin) -> Result<Vec<MaterialValue>, PluginError> {
    run_preview(p, input(), Rc::new(TestHost::default()))
}

#[test]
fn target_and_settings_are_frozen_to_the_leaves() {
    let p = plugin(
        "preview-target",
        r#"
[setting]
id = "width"
type = "int"
default = 10

[setting]
id = "names"
type = "list"
default = "a, b"
"#,
        r#"
mg.preview("shape", function(ctx, t)
    assert(t.kind == "creature" and t.source == "instance" and t.selected)
    assert(t.area == "here" and t.resource == "here.git")
    assert(t.fields.Tag == "Ł" and t.fields.VarTable[1].Value == 4)
    assert(t.fields.Child.Title[0] == "Ł")
    assert(ctx.settings.width == 15 and ctx.settings.names[2] == "b" and ctx.settings.unknown == nil)
    for _, v in {ctx, ctx.game, ctx.settings, ctx.settings.names, t, t.fields, t.fields.VarTable,
                 t.fields.VarTable[1], t.fields.Child, t.fields.Child.Title} do
        assert(table.isfrozen(v))
        assert(not pcall(rawset, v, "tag", "edit"))
    end
    return {{material = "Body_MTR", name = "ShapeA", float = {ctx.settings.width / 10, -2, 0, 1}},
            {all = true, name = "SEASON", int = t.fields.VarTable[1].Value}}
end)
"#,
    );
    let mut i = input();
    i.resource = ResKey::from_filename("here.git").unwrap();
    i.area = Some(i.resource.resref);
    i.selected = true;
    let mut field = Struct::default();
    field.set("Value", Value::Int(4));
    let mut child = Struct::default();
    let mut title = mg_core::LocString::default();
    title.strings.push((mg_core::LocStringKey(0), vec![0xa3]));
    child.set("Title", Value::LocString(title));
    let fields = Arc::make_mut(&mut i.fields);
    fields.set("Tag", Value::String(vec![0xa3]));
    fields.set("VarTable", Value::List(vec![field]));
    fields.set("Child", Value::Struct(child));
    i.settings.values.insert("width".into(), SettingValue::Int(15));
    i.settings.values.insert("unknown".into(), SettingValue::Bool(true));
    let old = i.fields.clone();
    let values = run_preview(&p, i, Rc::new(TestHost::default())).unwrap();
    assert_eq!(
        values,
        [
            MaterialValue {
                material: Some("body_mtr".into()),
                name: "shapea".into(),
                value: Param::Float(vec![1.5, -2., 0., 1.])
            },
            MaterialValue { material: None, name: "season".into(), value: Param::Int(4) },
        ]
    );
    assert_eq!(old.string("Tag"), Some([0xa3].as_slice()));
}

#[test]
fn imports_and_entry_have_only_registration_and_use_the_frozen_files() {
    let p = plugin(
        "preview-frozen",
        "\n[command]\nid = \"touch\"\ntitle = \"Touch\"\n",
        r#"
mg.command("touch", function(ctx) ctx.log:info("command") end)
local shape = require("./shape")
mg.preview("shape", shape)
"#,
    );
    let import = p.dir.join("shape.luau");
    std::fs::write(&import, r#"
local mg = require("@moonglow")
local restricted = mg.twoda == nil and mg.vars == nil and mg.nwsync == nil and mg.image == nil
    and print == nil and io == nil and os.execute == nil and table.isfrozen(mg)
return function(ctx, t)
    assert(restricted)
    assert(t.source == "blueprint" and t.resource == "guard.utc" and not t.selected and not t.area)
    assert(not (ctx.edit or ctx.module or ctx.ui or ctx.log or ctx.selection or ctx.open or ctx.plugin))
    assert(not (ctx.settings.set or ctx.game.bytes or ctx.game.raw or ctx.game.gff or ctx.game.resources))
    assert(not pcall(require, "../outside"))
    return {}
end
"#).unwrap();
    let frozen = Plugin::load_project(&p.dir).unwrap();
    let host = Rc::new(TestHost::default());
    assert!(inspect(&frozen, host.clone()).unwrap().is_empty());
    std::fs::write(import, "error('changed import')").unwrap();
    assert!(run(&p).unwrap_err().to_string().contains("changed import"));
    std::fs::write(p.dir.join("main.luau"), "error('changed entry')").unwrap();
    assert!(run_preview(&frozen, input(), host.clone()).unwrap().is_empty());
    assert!(host.log.borrow().is_empty() && host.asked.borrow().is_empty());
    run_command(&frozen, "touch", Input::new(Module::new(), None), host.clone()).unwrap();
    assert_eq!(host.log_texts(), ["command"]);
}

#[test]
fn game_reads_are_bounded_and_track_hits_misses_and_errors() {
    let p = provider(
        "preview-game",
        r#"
        local t = ctx.game:table("Shape")
        assert(t.rows == 1 and t.columns[1] == "Size" and t:get(0, "teXt") == "Ł")
        assert(t:get(1, "Size") == nil and t:get(0, "absent") == nil)
        assert(table.isfrozen(t) and table.isfrozen(t.columns))
        assert(not (t.write or t.set or t.add_row or t.add_column))
        for _, name in {"", "wide.2da", "path/file", "really_really_long", 22, "missing", "broken", "denied"} do
            assert(not pcall(function() ctx.game:table(name) end))
        end
        return {{all=true, name="v", int=tonumber(t:get(0, "size"))}}
    "#,
    );
    let reads = Rc::new(RefCell::new(Vec::new()));
    let trace = reads.clone();
    let mut i = input();
    i.table = Rc::new(move |key| {
        trace.borrow_mut().push(key.to_string());
        match key.as_str().unwrap() {
            "shape" => Ok(Some(Arc::from(b"2DA V2.0\n\nSize Text\n0 12 \xa3\n".as_slice()))),
            "missing" => Ok(None),
            "broken" => Ok(Some(Arc::from(b"bad data".as_slice()))),
            "denied" => Err("test error".into()),
            other => panic!("{other}"),
        }
    });
    let out = run_preview(&p, i, Rc::new(TestHost::default())).unwrap();
    assert_eq!(out[0].value, Param::Int(12));
    assert_eq!(*reads.borrow(), ["shape", "missing", "broken", "denied"]);
}

#[test]
fn a_bad_row_rejects_the_whole_result_and_identifies_the_provider_and_target() {
    let good = "{material='boDy', name='s', int=2}";
    for bad in [
        "false",
        "12",
        "{}",
        "{material='x', all=true, name='a', int=1}",
        "{material='x', all=false, name='a', int=1}",
        "{material='', name='a', int=1}",
        "{material='a.mtr', name='a', int=1}",
        "{material='../x', name='a', int=1}",
        "{material='12345678901234567', name='a', int=1}",
        "{material=123, name='a', int=1}",
        "{all=1, name='a', int=1}",
        "{all=false, name='a', int=1}",
        "{all=true, name='', int=1}",
        "{all=true, name='  ', int=1}",
        "{all=true, name='a\\0b', int=1}",
        "{all=true, name=string.rep('a',129), int=1}",
        "{all=true, name=string.char(255), int=1}",
        "{all=true, name=1, int=1}",
        "{all=true, name='a'}",
        "{all=true, name='a', int=1, float={1,2,3,4}}",
        "{all=true, name='a', int='1'}",
        "{all=true, name='a', int=false}",
        "{all=true, name='a', int=2147483648}",
        "{all=true, name='a', int=-2147483649}",
        "{all=true, name='a', int=1.1}",
        "{all=true, name='a', int=0/0}",
        "{all=true, name='a', int=1, hint='x'}",
        "{all=true, name='a', int=1, [1]=false}",
        "{all=true, name='a', float={1,2,3}}",
        "{all=true, name='a', float={1,2,3,4,5}}",
        "{all=true, name='a', float={1,2,3,[5]=4}}",
        "{all=true, name='a', float={1,2,3,4,x=5}}",
        "{all=true, name='a', float={1,2,3,'4'}}",
        "{all=true, name='a', float={1,2,3,0/0}}",
        "{all=true, name='a', float={1,2,3,1/0}}",
        "{all=true, name='a', float={1,2,3,1e40}}",
        "setmetatable({all=true, name='a'}, {__index={int=1}})",
    ] {
        let p = provider("preview-bad-row", &format!("return {{{good}, {bad}}}"));
        let e = run(&p).unwrap_err().to_string();
        for word in ["test.preview", "shape", "guard.utc", "row 2"] {
            assert!(e.contains(word), "{bad}: {e}");
        }
    }
}

#[test]
fn only_one_dense_array_with_up_to_64_entries() {
    for result in [
        "",
        "nil",
        "7",
        "'text'",
        "{}, {}",
        "{[2]=v}",
        "{v,nil,v}",
        "{v,x=v}",
        "{[0]=v}",
        "{[1.25]=v}",
        "{['1']=v}",
        "{[true]=v}",
        "table.create(65,v)",
    ] {
        let body = format!("local v = {{all=true, name='v', int=1}} return {result}");
        let p = provider("preview-bad-list", &body);
        assert!(run(&p).is_err(), "{result}");
    }
    let p = provider(
        "preview-limit",
        r#"
        local v = table.create(64, {all=true, name=string.rep("A",128), int=-2147483648})
        v[64] = {material="1234567890123456", name="Last", int=2147483647}
        return v
    "#,
    );
    let out = run(&p).unwrap();
    assert_eq!(out.len(), 64);
    assert_eq!(out[0].value, Param::Int(i32::MIN));
    assert_eq!(out[63].value, Param::Int(i32::MAX));
}

#[test]
fn registration_is_explicit_and_other_kinds_do_not_start_the_machine() {
    for (code, error) in [
        ("", "registers none"),
        ("mg.preview('wrong', function() end)", "registers none"),
        ("mg.preview('shape', {})", "a function"),
        ("mg.preview(5, function() end)", "text id"),
        ("mg.preview('shape', function() end) mg.preview('shape', function() end)", "twice"),
        ("mg.preview('shape', function() end) mg.preview('other', function() end)", "only one"),
    ] {
        let p = plugin("preview-registration", "", code);
        let e = run(&p).unwrap_err().to_string();
        assert!(e.contains(error), "{code}: {e}");
        assert!(!inspect(&p, Rc::new(TestHost::default())).is_ok_and(|v| v.is_empty()));
    }
    let mut p = plugin("preview-skip", "", "error('must never load')");
    let mut i = input();
    i.kind = ObjectKind::Door;
    assert!(matches!(
        run_preview(&p, i, Rc::new(TestHost::default())),
        Err(PluginError::Unknown { .. })
    ));
    let legacy = CFG.split("[preview]").next().unwrap().replace("0.18", "0.17");
    p.manifest = mg_plugin::Manifest::parse(&legacy).unwrap();
    assert!(matches!(run(&p), Err(PluginError::Unknown { .. })));
}

#[test]
fn timeout_cancellation_and_memory_errors_do_not_poison_the_next_job() {
    let p = provider("preview-time", "if target.selected then return {} end while true do end");
    let e = run(&p).unwrap_err();
    assert!(e.ran_out() && e.to_string().contains("50 ms"), "{e}");
    let host = Rc::new(TestHost::default());
    host.cancel_after.set(Some(10));
    assert!(matches!(run_preview(&p, input(), host.clone()), Err(PluginError::Canceled(_))));
    host.cancel_after.set(None);
    let mut i = input();
    i.selected = true;
    assert!(run_preview(&p, i, host).unwrap().is_empty());
    let p = plugin("preview-import-time", "", "local x = require('busy')");
    std::fs::write(
        p.dir.join("busy.luau"),
        "while true do pcall(function() while true do end end) end",
    )
    .unwrap();
    assert!(run(&p).unwrap_err().ran_out());
    let p = provider("preview-memory", "local x = string.rep('x', 9*1024*1024) return {}");
    let e = run(&p).unwrap_err().to_string();
    assert!(e.contains("8 M"), "{e}");
    let p = provider("preview-charged", "ctx.game:table('large') return {}");
    let mut i = input();
    i.table = Rc::new(|_| Ok(Some(Arc::from(vec![0; mg_plugin::PREVIEW_LIMIT]))));
    let e = run_preview(&p, i, Rc::new(TestHost::default())).unwrap_err().to_string();
    assert!(e.contains("8 MiB"), "{e}");
    assert!(run(&provider("preview-after-memory", "return {}")).unwrap().is_empty());
}

#[test]
fn every_lookup_counts_including_misses_and_parsed_padding() {
    let p = provider(
        "preview-reads",
        r#"
        for i = 1,64 do
            local ok, msg = pcall(ctx.game.table, ctx.game, "miss")
            assert(not ok and string.find(tostring(msg), "miss.2da"))
        end
        ctx.game:table("again")
        return {}
    "#,
    );
    let mut i = input();
    let reads = Rc::new(std::cell::Cell::new(0));
    let trace = reads.clone();
    i.table = Rc::new(move |_| {
        trace.set(trace.get() + 1);
        Ok(None)
    });
    let e = run_preview(&p, i.clone(), Rc::new(TestHost::default())).unwrap_err();
    assert_eq!(reads.get(), 64);
    assert!(e.to_string().contains("64 tables"), "{e}");

    let p = provider("preview-padding", "ctx.game:table('wide') return {}");
    let data = format!("2DA V2.0\n\n{}\n{}", "x ".repeat(500), "0\n".repeat(900));
    assert!(data.len() < 4096);
    i.table = Rc::new(move |_| Ok(Some(Arc::from(data.as_bytes()))));
    let e = run_preview(&p, i, Rc::new(TestHost::default())).unwrap_err();
    assert!(e.to_string().contains("8 MiB"), "{e}");
}

#[test]
fn cancellation_while_resolving_a_table_discards_even_a_caught_result() {
    let p =
        provider("preview-cancel-table", "pcall(ctx.game.table, ctx.game, 'missing') return {}");
    let host = Rc::new(TestHost::default());
    let cancel = host.clone();
    let mut i = input();
    i.table = Rc::new(move |_| {
        cancel.cancel_after.set(Some(0));
        Ok(None)
    });
    assert!(matches!(run_preview(&p, i, host), Err(PluginError::Canceled(_))));
}

#[test]
fn the_handler_runs_anew_even_when_the_source_is_unchanged() {
    let p = plugin(
        "preview-fresh",
        "",
        r#"
        local runs = 0
        mg.preview("shape", function(ctx, t)
            runs += 1
            assert(runs == 1)
            return {{all=true, name="x", int=-0.0}}
        end)
    "#,
    );
    for _ in 0..2 {
        assert_eq!(run(&p).unwrap()[0].value, Param::Int(0));
    }
}
