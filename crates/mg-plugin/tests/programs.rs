//! The protocol uses the same functions, edits, fixes, settings and
//! questions as a Luau job. Only the program's individual answer can
//! let it run. None of the tests run a program from an installed folder.
use std::fs;

use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use super::{key, module};
use crate::common::TestHost;
use mg_edit::Workspace;
use mg_gff::Value;
use mg_plugin::{
    Answer, Event, EventKind, Input, Plugin, inspect, run_check, run_command, run_event,
};

fn available() -> bool {
    static PYTHON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let found = *PYTHON.get_or_init(|| {
        Command::new("python3")
            .args(["-c", "import sys; sys.exit(sys.version_info[0] != 3)"])
            .status()
            .is_ok_and(|s| s.success())
    });
    assert!(
        found || std::env::var_os("MOONGLOW_REQUIRE_CORPUS").is_none(),
        "the program plugin tests need python3"
    );
    found
}

fn test_input() -> Input {
    let mut input = Input::new(module(), None);
    input.budget = Some(Duration::from_secs(40));
    input
}

fn pin(p: &mut Plugin) {
    p.pin_program(&format!("{}={}", p.manifest.id, p.code_digest().unwrap())).unwrap();
}

fn example() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/plugins/examples/program-tags")
}

#[test]
fn a_program_check_and_command_match_their_luau_twins() {
    if !available() {
        return;
    }
    let mut plugin = Plugin::load(&example()).unwrap();
    let host = Rc::new(TestHost::default());
    assert!(inspect(&plugin, host.clone()).unwrap().is_empty());
    assert!(run_command(&plugin, "fix-tags", test_input(), host.clone()).is_err());
    assert!(run_check(&plugin, "tag-case", test_input(), host.clone()).is_err());
    pin(&mut plugin);
    let results = mg_plugin::run_tests(&plugin, None, &|_, _| Ok(None));
    assert_eq!(results.len(), 3, "{results:#?}");
    assert!(results.iter().all(|r| r.passed()), "{results:#?}");
    let found = run_check(&plugin, "tag-case", test_input(), host.clone()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].finding.resource, key("guard.utc"));
    assert_eq!(found[0].finding.message, "tag \"gate_guard\" is not upper case");
    let mut ws = Workspace::new(module());
    ws.apply(found[0].fix.as_ref().unwrap().command()).unwrap();
    assert_eq!(
        ws.doc(&key("guard.utc")).unwrap().root.get("Tag"),
        Some(&Value::String(b"GATE_GUARD".to_vec()))
    );
    ws.undo().unwrap();
    assert_eq!(
        ws.doc(&key("guard.utc")).unwrap().root.get("Tag"),
        Some(&Value::String(b"gate_guard".to_vec()))
    );
    let outcome = run_command(&plugin, "fix-tags", test_input(), host.clone()).unwrap();
    let peer = Plugin::load(&example().with_file_name("tag-conventions")).unwrap();
    let luau = run_command(&peer, "fix-tags", test_input(), host.clone()).unwrap();
    assert_eq!(outcome.label, luau.label);
    assert_eq!(outcome.edits, luau.edits);
    assert_eq!(host.log_texts(), ["1 creature tags changed", "1 creature tags changed"]);
}

/// Add an event and a setting to a private copy of the example.
fn make(case: &str, script: &str) -> Plugin {
    let path = mg_testkit::scratch_dir(case);
    let config = fs::read_to_string(example().join("plugin.cfg")).unwrap();
    let extra = r#"
[event]
id = "guard"
on = "resource-saving"
types = "utc"
[setting]
id = "name"
label = "Name"
default = "Hello"
"#;
    fs::write(path.join("plugin.cfg"), config + extra).unwrap();
    fs::copy(example().join("tags.py"), path.join("wire.py")).unwrap();
    fs::write(
        path.join("tags.py"),
        format!("from wire import read, send, call\nmsg = read()\njob = msg['params']\n{script}\n"),
    )
    .unwrap();
    let mut p = Plugin::load(&path).unwrap();
    pin(&mut p);
    p
}

#[test]
fn a_program_uses_settings_the_resource_api_and_a_question() {
    if !available() {
        return;
    }
    let p = make(
        "program_reader",
        r#"
assert job["plugin"]["id"] == "example.program-tags"
assert job["kind"] == "command" and job["id"] == "fix-tags"
assert job["values"] == {} and job["selection"] == []
assert job["settings"]["name"] == "Hello"
call("ctx.settings:set","name","Updated")
g = call("ctx.module:gff","guard.utc")
assert call("mg.path",g) == ""
c = g["ClassList"][0]
assert call("mg.path",c) == "/ClassList[0]" and call("mg.struct_id",c) == 2
result = call("ctx.project:set_claim","tavern","Owner","Ace")
assert len(result) == 2 and result[0] is None and "no claims table" in result[1], result
assert call("mg.twoda.kinds","unknown_2da") == {}
assert call("mg.twoda.describe","")["columns"] == {}
table = call("mg.twoda.new",["Title"])
assert call("twoda:add_row",table,{"Title":"Bard"}) == 0
copy = call("mg.twoda.parse",call("twoda:write",table))
assert call("twoda:get",copy,0,"Title") == "Bard"
assert call("ctx.ui:confirm","Set the tag?")
call("ctx.edit:set","guard.utc","Tag","NEW")
call("ctx.edit:write_bytes","added.nss",{"$bytes":"AAr/"})
assert call("ctx.module:bytes","added.nss") == {"$bytes":"AAr/"}
send({"id":msg["id"],"result":"Change a tag and add a file"})
"#,
    );
    let host = Rc::new(TestHost::default());
    host.answers.borrow_mut().push_back(Some(Answer::Yes));
    let out = run_command(&p, "fix-tags", test_input(), host.clone()).unwrap();
    assert_eq!(host.asked.borrow().len(), 1);
    assert_eq!(out.settings.len(), 1);
    assert_eq!(out.edits.len(), 2);
    let mut ws = Workspace::new(module());
    ws.apply(mg_edit::Command::new(out.label, out.edits)).unwrap();
    assert_eq!(ws.undo_depth(), 1);
    assert_eq!(ws.module.get(&key("added.nss")), Some(&b"\0\n\xff"[..]));
    ws.undo().unwrap();
    assert!(!ws.module.contains(&key("added.nss")));
}

#[test]
fn a_program_event_reads_the_resource_on_demand_and_offers_a_fix() {
    if !available() {
        return;
    }
    let p = make(
        "program_event",
        r#"
assert job["event"]["name"]=="resource-saving"
name = job["event"]["resource"]
assert name=="guard.utc"
assert call("ctx.event.old") is None
assert call("ctx.event.new")["Tag"]=="gate_guard"
fix = call("ctx.fix","Change the tag")
call("fix:set",fix,name,"Tag","NEW")
call("ctx.event:warn","Check the tag",fix)
send({"id":msg["id"],"result":None})
"#,
    );
    let event = Event::new(EventKind::ResourceSaving, vec![key("guard.utc"), key("old.nss")]);
    let result =
        run_event(&p, "guard", &event, test_input(), Rc::new(TestHost::default())).unwrap();
    assert!(result.edits.is_empty());
    assert_eq!(result.said.len(), 1);
    assert!(result.said[0].fix.is_some());
}

#[test]
fn a_program_can_recover_from_the_table_limit() {
    if !available() {
        return;
    }
    let p = make(
        "program_table_limit",
        r#"
t = call("mg.tlk.new")
try:
    call("tlk:set", t, 16777215, "Too far")
    raise AssertionError("the table grew past the job limit")
except ValueError as e:
    call("ctx.log:info", str(e))
assert call("tlk:add", t, "First") == 0
send({"id":msg["id"], "result":"Recovered"})
"#,
    );
    let host = Rc::new(TestHost::default());
    run_command(&p, "fix-tags", test_input(), host.clone()).unwrap();
    let log = host.log_texts();
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].contains("hold more than the 512 MB a job may"), "{log:?}");
}

#[test]
fn a_program_which_fails_after_its_answer_returns_no_edits() {
    if !available() {
        return;
    }
    let p = make(
        "program_bad_exit",
        r#"
call("ctx.edit:set","guard.utc","Tag","NEW")
call("ctx.log:info","edit received")
send({"id":msg["id"],"result":"Edit the module"})
raise SystemExit(9)
"#,
    );
    let host = Rc::new(TestHost::default());
    let err = run_command(&p, "fix-tags", test_input(), host.clone()).unwrap_err().to_string();
    assert!(err.contains("then failed"), "{err}");
    assert_eq!(host.log_texts(), ["edit received"]);
}

#[test]
fn a_program_deadline_is_a_job_failure() {
    if !available() {
        return;
    }
    let p = make("program_deadline", "import time\ntime.sleep(60)");
    let mut input = test_input();
    input.budget = Some(Duration::from_millis(250));
    let err =
        run_command(&p, "fix-tags", input, Rc::new(TestHost::default())).unwrap_err().to_string();
    assert!(err.contains("seconds here"), "{err}");
}

#[test]
fn all_resources_of_a_save_share_one_program_and_the_first_refusal_survives() {
    if !available() {
        return;
    }
    let p = make(
        "program_large_save",
        r#"
event = job["event"]
assert len(event["resources"]) == 201 and event["count"] == 200
for i in range(200):
    assert event["index"] == i+1 and event["resource"] == f"unit{i}.utc"
    if i:
        assert "resources" not in event
    call("ctx.event:warn" if i else "ctx.event:refuse", str(i))
    event = call("ctx.event:next")
assert event is None
send({"id":msg["id"],"result":"All checked"})
"#,
    );
    let resources =
        (0..200).map(|i| key(&format!("unit{i}.utc"))).chain([key("unused.nss")]).collect();
    let event = Event::new(EventKind::ResourceSaving, resources);
    let result =
        run_event(&p, "guard", &event, test_input(), Rc::new(TestHost::default())).unwrap();
    assert_eq!(result.said.len(), 200);
    for (i, report) in result.said.iter().enumerate() {
        assert_eq!(report.resource, event.resources[i]);
        assert_eq!(report.refused, i == 0);
        assert_eq!(report.text, i.to_string());
    }
}

#[test]
fn programs_must_consider_the_entire_batch_unless_they_refuse_the_save() {
    if !available() {
        return;
    }
    let event = Event::new(EventKind::ResourceSaving, vec![key("guard.utc"), key("other.utc")]);
    let answer = r#"send({"id":msg["id"],"result":"Done"})"#;
    let run = |name, source: &str| {
        let p = make(name, source);
        run_event(&p, "guard", &event, test_input(), Rc::new(TestHost::default()))
    };
    let error = run("program_first_only", answer).err().unwrap();
    assert!(error.to_string().contains("checked 1 of 2 resources"), "{error}");
    let refused =
        run("program_refused_early", &format!("call('ctx.event:refuse','no')\n{answer}")).unwrap();
    assert!(refused.said[0].refused);
    assert_eq!(refused.said[0].resource, key("guard.utc"));
    let last = run(
        "program_last_resource",
        &format!(
            r#"
assert call("ctx.event:next")["index"] == 2
assert call("ctx.event:next") is None
call("ctx.event:warn","Last one")
{answer}
"#
        ),
    )
    .unwrap();
    assert_eq!(last.said[0].resource, key("other.utc"));
}

#[test]
fn a_refusal_survives_a_failed_or_timed_out_program_but_no_fix_does() {
    if !available() {
        return;
    }
    let event = Event::new(EventKind::ResourceSaving, vec![key("guard.utc"), key("other.utc")]);
    for (name, end) in [
        ("program_refuse_bad_exit", "raise SystemExit(1)"),
        ("program_refuse_bad_frame", "print('noise', flush=True)"),
        ("program_refuse_late", "import time; time.sleep(60)"),
    ] {
        let p = make(
            name,
            &format!(
                r#"
fix = call("ctx.fix", "Fix the tag")
call("fix:set", fix, "guard.utc", "Tag", "GATE_GUARD")
call("ctx.event:refuse", "Keep this out", fix)
assert call("ctx.event:next")["index"] == 2
{end}
"#
            ),
        );
        let mut input = test_input();
        let late = name.ends_with("_late");
        if late {
            // Allow a cold interpreter to start and report its refusal even
            // while CI is busy. The fixture then sleeps for a minute.
            input.budget = Some(Duration::from_secs(10));
        }
        let error =
            run_event(&p, "guard", &event, input, Rc::new(TestHost::default())).err().unwrap();
        let reports: Vec<_> = error.refusals().collect();
        assert_eq!(reports.len(), 1, "{name}: {error}");
        assert!(reports[0].refused && reports[0].fix.is_none());
        assert_eq!(reports[0].resource, key("guard.utc"));
        assert_eq!(reports[0].text, "Keep this out");
        assert_eq!(error.ran_out(), late, "{error}");
    }
}

#[test]
fn a_program_reads_language_numbers_and_exact_wide_fields() {
    use mg_core::{LocString, LocStringKey};
    if !available() {
        return;
    }
    let p = make(
        "program_gff_types",
        r#"
g = call("ctx.module:gff", "guard.utc")
s = "9007199254740993"
hi, lo = "18446744073709551615", "-9223372036854775808"
assert g["LastName"] == {} and g["FirstName"] == {"strref":77}, g
assert g["One"] == {"1":"x","$keys":[1]}, g
assert g["Two"] == {"1":"x","2":"y","$keys":[1,2]}, g
assert g["Both"] == {"0":"x","4":"y","$keys":[0,4]}, g
assert g["Wide"] == s and g["Small"] == -33
assert g["Max"] == hi and g["Min"] == lo
assert g["ClassList"][0]["Signed"] == "-"+s
r = call("ctx.module:raw","guard.utc")
assert r["LastName"]["value"] == {} and r["Empty"]["value"] == []
assert r["Max"]["value"] == hi and r["Min"]["value"] == lo
for name,expected in [("Real",1e16),("Single",float(2**56))]:
    assert g[name] == expected and r[name]["value"] == expected, (name,g[name],r[name])
    call("ctx.edit:set","guard.utc", name,g[name])
# A JavaScript encoder can write a whole floating-point value without
# a decimal point, including within the typed value sent back to set.
for name, kind in [("Real", "double"), ("Single", "float")]:
    whole = int(g[name])
    field = call("mg."+kind, whole)
    assert field["value"] == whole
    field["value"] = whole
    call("ctx.edit:set","guard.utc",name+"Twin",field)
    r[name]["value"] = whole
assert r["ClassList"]["value"][0]["Signed"]["value"] == "-"+s
call("ctx.edit:write_gff","twin.utc",r)
call("ctx.edit:set","guard.utc","Max",g["Wide"])
call("ctx.edit:set","guard.utc","LastName",g["One"])
call("ctx.edit:set","guard.utc","Extra",call("mg.dword64",hi))
call("ctx.edit:set","guard.utc","Other",call("mg.int64",lo))
send({"id":msg["id"],"result":"Copy and edit fields"})
"#,
    );
    let mut input = test_input();
    let guard = key("guard.utc");
    let mut g = input.module.gff(&guard).unwrap().unwrap();
    for (name, keys) in [("LastName", &[][..]), ("One", &[1]), ("Two", &[1, 2]), ("Both", &[0, 4])]
    {
        let mut text = LocString::default();
        for (&k, ch) in keys.iter().zip(b"xy") {
            text.strings.push((LocStringKey(k), vec![*ch]));
        }
        g.root.set(name, Value::LocString(text));
    }
    g.root.set("Wide", Value::Dword64((1 << 53) + 1));
    g.root.set("Small", Value::Int64(-33));
    g.root.set("Max", Value::Dword64(u64::MAX));
    g.root.set("Min", Value::Int64(i64::MIN));
    g.root.set("Real", Value::Double(1e16));
    g.root.set("Single", Value::Float((1_u64 << 56) as f32));
    g.root.set("Empty", Value::List(vec![]));
    let Some(Value::List(items)) = g.root.get_mut("ClassList") else { unreachable!() };
    items[0].set("Signed", Value::Int64(-((1 << 53) + 1)));
    input.module.set_gff(guard, &g).unwrap();
    let mut ws = Workspace::new(input.module.clone());
    let out = run_command(&p, "fix-tags", input, Rc::new(TestHost::default())).unwrap();
    ws.apply(mg_edit::Command::new(out.label, out.edits)).unwrap();
    let copy = ws.doc(&key("twin.utc")).unwrap();
    // The raw document is a JSON object at every struct, including
    // those in lists. Check all field types, values and list order.
    let json = |doc: &mg_gff::Gff| mg_gff::to_json(doc, Default::default()).unwrap();
    assert_eq!(json(copy), json(&g));
    let applied = ws.doc(&guard).unwrap();
    assert_eq!(applied.root.get("Max"), g.root.get("Wide"));
    assert_eq!(applied.root.get("LastName"), g.root.get("One"));
    assert_eq!(applied.root.get("Extra"), g.root.get("Max"));
    assert_eq!(applied.root.get("Other"), g.root.get("Min"));
    assert_eq!(applied.root.get("RealTwin"), g.root.get("Real"));
    assert_eq!(applied.root.get("SingleTwin"), g.root.get("Single"));
    ws.undo().unwrap();
    assert!(!ws.module.contains(&key("twin.utc")));
    assert_eq!(ws.doc(&guard).unwrap(), &g);
}
