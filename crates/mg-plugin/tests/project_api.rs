//! API 0.13, The Domains of Dread's request: `ctx.project:claims()` and
//! `claim(area)` (the team's claims table, every column of it),
//! `ctx.module:haks()` (where each of the module's haks is found) and
//! `ctx.ui:status(text)` (a plugin's line in the status bar); API 0.14,
//! `ctx.project:set_claim` (a command sets a cell of the claims table).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use mg_gff::Gff;
use mg_module::Module;
use mg_module::game_data::{HakFrom, HakPlace};
use mg_module::project_file::ProjectFile;
use mg_plugin::{
    Answer, Host, Input, Level, Plugin, Question, run_check, run_command, run_console,
};

use crate::common::TestHost;

const CLAIMS: &str = "2DA V2.0\n\n    Area          Builder  Status   Date        Tag          World\n\
                      0   kz_square     AB       claimed  2026-10-22  KZ_SQUARE    1\n\
                      1   kz_gate       ****     merged   2026-10-01  KZ_GATE      2\n\
                      2   kz_bridge     cd       merged   ****        KZ_BRIDGE    ****\n";

/// A module whose project names the claims table `builders/claims.2da`
/// (written where `table` is some).
fn module_with(name: &str, rules: &str, table: Option<&str>) -> Module {
    let root = mg_testkit::scratch_dir(name);
    std::fs::write(root.join("moonglow.toml"), rules).unwrap();
    if let Some(t) = table {
        std::fs::create_dir_all(root.join("builders")).unwrap();
        std::fs::write(root.join("builders/claims.2da"), t).unwrap();
    }
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    m.project_file = ProjectFile::read(&root);
    m
}

/// What the console logs for `code` run on `input`.
fn said(code: &str, input: Input) -> Vec<String> {
    let host = Rc::new(TestHost::default());
    run_console(code, input, host.clone()).unwrap();
    host.log_texts()
}

const RULES: &str = "[claims]\nfile = \"builders/claims.2da\"\n";

/// Every column reaches the plugin, a team's own (`World`) too, by its
/// name as the table writes it; `****` is nil; each row has `merged` and
/// `holder` (the builder's code, as the window reads it, in lower case).
#[test]
fn the_claims_table_reaches_the_plugin_whole() {
    let m = module_with("plugin-claims", RULES, Some(CLAIMS));
    let code = r#"
        local c = ctx.project:claims()
        ctx.log:info(c.file .. " | " .. table.concat(c.columns, ","))
        for _, r in ipairs(c.rows) do
          ctx.log:info(`{r.Area} {r.Builder} {r.Status} {r.Date} {r.Tag} {r.World} {r.merged} {r.holder}`)
        end
        local one = ctx.project:claim("KZ_GATE")
        ctx.log:info(`{one.Area} {one.World} {one.merged}`)
        ctx.log:info(tostring(ctx.project:claim("kz_nowhere")))
    "#;
    assert_eq!(
        said(code, Input::new(m, None)),
        [
            "builders/claims.2da | Area,Builder,Status,Date,Tag,World",
            "kz_square AB claimed 2026-10-22 KZ_SQUARE 1 false ab",
            "kz_gate nil merged 2026-10-01 KZ_GATE 2 true nil",
            "kz_bridge cd merged nil KZ_BRIDGE nil true cd",
            "kz_gate 2 true",
            "nil",
        ]
    );
}

/// No `[claims] file`: nil, and so is each area's row. A table not there
/// yet: no rows. One that is no table: nil (the project's errors say why).
/// A bad resref is the plugin's error.
#[test]
fn without_a_claims_table_there_is_nothing_to_read() {
    let code = r#"
        local c = ctx.project:claims()
        ctx.log:info(c and `{#c.rows} rows, {#c.columns} columns` or "none")
        ctx.log:info(tostring(ctx.project:claim("kz_square")))
    "#;
    let none = module_with("plugin-claims-none", "", None);
    assert_eq!(said(code, Input::new(none, None)), ["none", "nil"]);
    let not_yet = module_with("plugin-claims-not-yet", RULES, None);
    assert_eq!(said(code, Input::new(not_yet, None)), ["0 rows, 0 columns", "nil"]);
    let broken = module_with("plugin-claims-broken", RULES, Some("area builder\n"));
    assert!(!broken.project_file.errors.is_empty());
    assert_eq!(said(code, Input::new(broken, None)), ["none", "nil"]);
    let m = module_with("plugin-claims-bad", RULES, Some(CLAIMS));
    let e = run_console(
        "ctx.project:claim('a name far too long for a resref')",
        Input::new(m, None),
        Rc::new(TestHost::default()),
    )
    .unwrap_err();
    assert!(e.to_string().contains("ctx.project:claim"), "{e}");
}

/// A table git could not merge is no table: nil, and the project's
/// errors say it has a merge conflict. Of two columns of one name (case
/// aside), the row has the first, the one `claim` matched the area by.
#[test]
fn a_conflicted_table_is_nil_and_a_column_named_twice_is_read_once() {
    let conflicted = "2DA V2.0\n\n Area Builder\n<<<<<<< HEAD\n0 kz_square ab\n=======\n\
                      0 kz_square cd\n>>>>>>> theirs\n";
    let m = module_with("plugin-claims-conflict", RULES, Some(conflicted));
    let errors = m.project_file.errors.join("\n");
    assert!(errors.contains("claims.2da: it has a merge conflict (line 4)"), "{errors}");
    let code = "ctx.log:info(tostring(ctx.project:claims()))";
    assert_eq!(said(code, Input::new(m, None)), ["nil"]);
    let twice = "2DA V2.0\n\n Area Builder AREA\n0 kz_square ab kz_gate\n";
    let m = module_with("plugin-claims-twice", RULES, Some(twice));
    let warned = m.project_file.warnings.join("\n");
    assert!(warned.contains("two columns are named AREA: the first is read"), "{warned}");
    let code = r#"
        local r = ctx.project:claim("kz_square")
        ctx.log:info(`{r.Area} {r.AREA}`)
    "#;
    assert_eq!(said(code, Input::new(m, None)), ["kz_square nil"]);
}

/// A check reads the table too (it only reads), and so does an event's
/// handler.
#[test]
fn a_check_reads_the_claims_table() {
    let dir = mg_testkit::scratch_dir("plugin-claims-check");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.claims\"\nname = \"Claims\"\nversion = \"1\"\napi = \"0.13\"\n\
         license = \"MIT\"\n[check]\nid = \"world\"\ntitle = \"World\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"local mg = require("@moonglow")
        mg.check("world", function(ctx)
          local found = {}
          for _, r in ipairs(ctx.project:claims().rows) do
            if r.World == nil then
              table.insert(found, { resource = r.Area .. ".are", message = "no world" })
            end
          end
          return found
        end)"#,
    )
    .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let m = module_with("plugin-claims-check-module", RULES, Some(CLAIMS));
    let found =
        run_check(&plugin, "world", Input::new(m, None), Rc::new(TestHost::default())).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].finding.resource.to_string(), "kz_bridge.are");
}

/// `ctx.module:haks()`: the host's places, in the module's order, each
/// with `found` and `from`; a file's path, size and time; none of those
/// for a hak from NWSync, `found = false` and the name alone for one
/// found nowhere. Nil where the host has no install to look in.
#[test]
fn the_haks_are_told_where_they_are_found() {
    let place = |name: &str, from: Option<HakFrom>, path: Option<&str>| HakPlace {
        name: name.into(),
        from,
        path: path.map(PathBuf::from),
        size: path.map(|_| 1234),
        modified: path.map(|_| 1_700_000_000),
    };
    let places = vec![
        place("tdod_top", Some(HakFrom::User), Some("/home/b/nwn/hak/tdod_top.hak")),
        place("cep3", Some(HakFrom::Workshop), Some("/steam/workshop/1/hak/cep3.hak")),
        place("tdod_world", Some(HakFrom::NwSync), None),
        place("xp1", Some(HakFrom::Game), Some("/game/data/hk/xp1.hak")),
        place("gone", None, None),
    ];
    let code = r#"
        for i, h in ipairs(ctx.module:haks()) do
          ctx.log:info(`{i} {h.name} {h.found} {h.from} {h.path} {h.size} {h.modified}`)
        end
    "#;
    let m = module_with("plugin-haks", "", None);
    let input = Input { haks: Some(places), ..Input::new(m.clone(), None) };
    assert_eq!(
        said(code, input),
        [
            "1 tdod_top true user /home/b/nwn/hak/tdod_top.hak 1234 1700000000",
            "2 cep3 true workshop /steam/workshop/1/hak/cep3.hak 1234 1700000000",
            "3 tdod_world true nwsync nil nil nil",
            "4 xp1 true game /game/data/hk/xp1.hak 1234 1700000000",
            "5 gone false nil nil nil nil",
        ]
    );
    let none = "ctx.log:info(tostring(ctx.module:haks()))";
    assert_eq!(said(none, Input::new(m, None)), ["nil"]);
}

/// A host that keeps the status lines it is given.
#[derive(Default)]
struct StatusHost {
    lines: RefCell<Vec<(String, String, Option<String>)>>,
}

impl Host for StatusHost {
    fn log(&self, _: Level, _: &str) {}
    fn ask(&self, _: &Question) -> Option<Answer> {
        None
    }
    fn status(&self, plugin: &str, name: &str, text: Option<&str>) {
        self.lines.borrow_mut().push((plugin.into(), name.into(), text.map(String::from)));
    }
}

/// `ctx.ui:status(text)` gives the host the plugin's id and name with one
/// line (its lines joined, trimmed, at most 200 characters), and nil, or an
/// empty text, takes it away; a command, an event and a check may set
/// it. A host without a status bar logs it.
#[test]
fn a_status_line_is_the_plugin_s() {
    let dir = mg_testkit::scratch_dir("plugin-status");
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.status\"\nname = \"Status\"\nversion = \"1\"\napi = \"0.13\"\n\
         license = \"MIT\"\n[command]\nid = \"say\"\ntitle = \"Say\"\n\
         [check]\nid = \"look\"\ntitle = \"Look\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"local mg = require("@moonglow")
        mg.command("say", function(ctx)
          ctx.ui:status("  Synced 3 areas\nsecond line ")
          ctx.ui:status(string.rep("x", 300))
          ctx.ui:status(nil)
          ctx.ui:status("")
        end)
        mg.check("look", function(ctx)
          ctx.ui:status("Looked")
          return {}
        end)"#,
    )
    .unwrap();
    let plugin = Plugin::load(&dir).unwrap();
    let host = Rc::new(StatusHost::default());
    let m = || module_with("plugin-status-module", "", None);
    run_command(&plugin, "say", Input::new(m(), None), host.clone()).unwrap();
    run_check(&plugin, "look", Input::new(m(), None), host.clone()).unwrap();
    let lines = host.lines.borrow();
    let texts: Vec<Option<&str>> = lines.iter().map(|(_, _, t)| t.as_deref()).collect();
    assert_eq!(
        texts,
        [
            Some("Synced 3 areas second line"),
            Some("x".repeat(200).as_str()),
            None,
            None,
            Some("Looked")
        ]
    );
    assert!(lines.iter().all(|(id, name, _)| id == "test.status" && name == "Status"));
    // (A host with no bar: the log has each line set.)
    let logged = Rc::new(TestHost::default());
    run_check(&plugin, "look", Input::new(m(), None), logged.clone()).unwrap();
    assert_eq!(logged.log_texts(), ["status: Looked"]);
}

/// A plugin with a command `set` (and a check and an event) whose code
/// is `code`, at API 0.14.
fn claim_setter(name: &str, code: &str) -> Plugin {
    let dir = mg_testkit::scratch_dir(name);
    std::fs::write(
        dir.join("plugin.cfg"),
        "[plugin]\nid = \"test.setter\"\nname = \"Setter\"\nversion = \"1\"\napi = \"0.14\"\n\
         license = \"MIT\"\n[command]\nid = \"set\"\ntitle = \"Set\"\n\
         [check]\nid = \"look\"\ntitle = \"Look\"\n\
         [event]\nid = \"opened\"\non = \"module-opened\"\n\
         [panel]\nid = \"shown\"\ntitle = \"Shown\"\n\
         [layer]\nid = \"drawn\"\ntitle = \"Drawn\"\n",
    )
    .unwrap();
    let main = format!(
        "local mg = require(\"@moonglow\")\n\
         local function body(ctx)\n{code}\nend\n\
         mg.command(\"set\", body)\n\
         mg.check(\"look\", function(ctx) body(ctx) return {{}} end)\n\
         mg.on(\"opened\", body)\n\
         mg.panel(\"shown\", function(ctx) body(ctx) return {{}} end)\n\
         mg.layer(\"drawn\", function(ctx) body(ctx) return {{}} end)\n"
    );
    std::fs::write(dir.join("main.luau"), main).unwrap();
    Plugin::load(&dir).unwrap()
}

/// API 0.14 (TDoD's request, ruling R1220): a command sets cells of the
/// claims table. The user is asked once a job; text and numbers are
/// written as text and nil as `****`; the job reads each back at once; a
/// cell it cannot set gives nil and the reason. The outcome carries the
/// cells, and writing them rewrites only their rows.
#[test]
fn a_command_sets_cells_of_the_claims_table() {
    let plugin = claim_setter(
        "plugin-set-claim",
        r#"
        ctx.log:info(tostring(ctx.project:set_claim("kz_square", "world", "barovia")))
        ctx.log:info(tostring(ctx.project:set_claim("KZ_GATE", "Date", 2026)))
        ctx.log:info(tostring(ctx.project:set_claim("kz_bridge", "Builder", nil)))
        local row = ctx.project:claim("kz_square")
        ctx.log:info(`{row.World} {ctx.project:claim("kz_gate").Date} {ctx.project:claim("kz_bridge").holder}`)
        for _, args in ipairs({
          { "kz_inn", "World", "x" },
          { "kz_square", "Region", "x" },
          { "kz_square", "Area", "kz_other" },
          { "kz_square", "World", "two\nlines" },
        }) do
          local ok, why = ctx.project:set_claim(args[1], args[2], args[3])
          ctx.log:info(`{ok} {why}`)
        end
        "#,
    );
    let m = module_with("plugin-set-claim-module", RULES, Some(CLAIMS));
    let path = m.project_file.claims_path().unwrap();
    let host = Rc::new(TestHost::default());
    host.answers.borrow_mut().push_back(Some(Answer::Yes));
    let outcome = run_command(&plugin, "set", Input::new(m, None), host.clone()).unwrap();
    assert_eq!(
        host.log_texts(),
        [
            "true",
            "true",
            "true",
            "barovia 2026 nil",
            "nil builders/claims.2da: kz_inn has no row in the table",
            "nil builders/claims.2da: the table has no column \"Region\"",
            "nil builders/claims.2da: the Area column names the row: it is not set",
            "nil builders/claims.2da: a 2DA cell holds one line, with no tabs or control characters",
        ]
    );
    let asked = host.asked.borrow();
    assert_eq!(asked.len(), 1, "asked once a job: {asked:?}");
    let Question::Confirm(text) = &asked[0] else { panic!("{asked:?}") };
    assert!(text.contains("Setter") && text.contains("builders/claims.2da"), "{text}");
    // Nothing is written until the host writes the outcome's cells.
    assert_eq!(std::fs::read_to_string(&path).unwrap(), CLAIMS);
    assert_eq!(outcome.claims.len(), 3);
    for c in &outcome.claims {
        c.write(&path).unwrap();
    }
    let after = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = after.lines().collect();
    let was: Vec<&str> = CLAIMS.lines().collect();
    assert_eq!(lines[..3], was[..3], "the header is as it was");
    assert!(lines[3].contains("kz_square") && lines[3].ends_with("barovia"), "{after}");
    assert!(lines[4].contains("2026") && !lines[4].contains("2026-10-01"), "{after}");
    assert!(lines[5].contains("kz_bridge") && !lines[5].contains(" cd "), "{after}");
    let read = mg_module::claims::Claims::parse("claims", &after, &mut Vec::new()).unwrap();
    assert_eq!(read.of("kz_bridge".parse().unwrap()).unwrap().holder(), None);
}

/// What a command sets of the claims table is held to the job's memory
/// budget: large values in a few cells pass the 512 MB a job may hold
/// (each kept as the cell to write, in the table's text and in the table
/// read back), and the job ends. A cell set again is one cell to write,
/// its last value (600 values of a cell were 600 cells, held and written
/// one after another).
#[test]
fn the_cells_a_command_sets_are_held_to_its_budget() {
    let big = claim_setter(
        "plugin-set-claim-big",
        r#"
        local big = string.rep("x", 40 * 1024 * 1024)
        for _, column in ipairs({ "Builder", "Status", "Date", "Tag", "World" }) do
          ctx.project:set_claim("kz_square", column, big)
        end
        "#,
    );
    let host = Rc::new(TestHost::default());
    host.answers.borrow_mut().push_back(Some(Answer::Yes));
    let m = module_with("plugin-set-claim-big-module", RULES, Some(CLAIMS));
    let r = run_command(&big, "set", Input::new(m, None), host).map(|o| o.claims.len());
    let e = r.unwrap_err().to_string();
    assert!(e.contains("hold more than the 512 MB a job may"), "{e}");
    let again = claim_setter(
        "plugin-set-claim-again",
        r#"
        for i = 1, 600 do
          ctx.project:set_claim(if i % 2 == 0 then "KZ_SQUARE" else "kz_square", if i % 3 == 0 then "world" else "World", i)
        end
        ctx.project:set_claim("kz_gate", "Tag", nil)
        ctx.log:info(ctx.project:claim("kz_square").World)
        "#,
    );
    let host = Rc::new(TestHost::default());
    host.answers.borrow_mut().push_back(Some(Answer::Yes));
    let m = module_with("plugin-set-claim-again-module", RULES, Some(CLAIMS));
    let outcome = run_command(&again, "set", Input::new(m, None), host.clone()).unwrap();
    assert_eq!(host.log_texts(), ["600"]);
    let cells: Vec<(String, &str, Option<&str>)> = (outcome.claims.iter())
        .map(|c| (c.area.to_string(), c.column.as_str(), c.value.as_deref()))
        .collect();
    assert_eq!(
        cells,
        [("kz_square".to_string(), "World", Some("600")), ("kz_gate".to_string(), "Tag", None)]
    );
}

/// A user's no ends the job; a project with no claims table, or a table
/// with conflict markers, gives nil and the reason before anything is asked;
/// a value that is not text, a number or nil is the plugin's error.
#[test]
fn set_claim_is_refused_without_a_table_or_a_yes() {
    let plugin = claim_setter(
        "plugin-set-claim-no",
        r#"
        local ok, why = ctx.project:set_claim("kz_square", "World", "1")
        ctx.log:info(`{ok} {why}`)
        "#,
    );
    let run = |m: Module, answer: Option<Answer>| {
        let host = Rc::new(TestHost::default());
        host.answers.borrow_mut().push_back(answer);
        let r = run_command(&plugin, "set", Input::new(m, None), host.clone());
        (
            r.map(|o| o.claims.len()).map_err(|e| e.to_string()),
            host.log_texts(),
            host.asked.borrow().len(),
        )
    };
    let (r, _, asked) =
        run(module_with("plugin-set-claim-refused", RULES, Some(CLAIMS)), Some(Answer::No));
    let e = r.unwrap_err();
    assert!(e.contains("writing the claims table builders/claims.2da was not allowed"), "{e}");
    assert_eq!(asked, 1);
    let (r, said, asked) = run(module_with("plugin-set-claim-none", "", None), None);
    assert_eq!((r, asked), (Ok(0), 0));
    assert!(said[0].starts_with("nil ") && said[0].contains("no claims table"), "{said:?}");
    let conflicted =
        format!("{CLAIMS}<<<<<<< HEAD\n3 kz_inn ab claimed **** **** ****\n=======\n>>>>>>> b\n");
    let (r, said, asked) =
        run(module_with("plugin-set-claim-conflict", RULES, Some(&conflicted)), Some(Answer::Yes));
    assert_eq!((r, asked), (Ok(0), 0), "refused before it asks");
    assert!(said[0].starts_with("nil ") && said[0].contains("conflict"), "{said:?}");
    let bad =
        claim_setter("plugin-set-claim-bad", r#"ctx.project:set_claim("kz_square", "World", {})"#);
    let host = Rc::new(TestHost::default());
    let m = module_with("plugin-set-claim-bad-module", RULES, Some(CLAIMS));
    let e = run_command(&bad, "set", Input::new(m, None), host).unwrap_err().to_string();
    assert!(e.contains("ctx.project:set_claim"), "{e}");
}

/// Only a command may set a claim: a check, an event, a panel, a layer
/// and the console cannot, and say why.
#[test]
fn only_a_command_sets_a_claim() {
    let plugin = claim_setter(
        "plugin-set-claim-where",
        r#"ctx.project:set_claim("kz_square", "World", "1")"#,
    );
    let m = || module_with("plugin-set-claim-where-module", RULES, Some(CLAIMS));
    let rule = "only a command may call it";
    let host = Rc::new(TestHost::default());
    let e = run_check(&plugin, "look", Input::new(m(), None), host.clone()).unwrap_err();
    assert!(e.to_string().contains(rule), "{e}");
    let event = mg_plugin::Event::new(mg_plugin::EventKind::ModuleOpened, Vec::new());
    let e = mg_plugin::run_event(&plugin, "opened", &event, Input::new(m(), None), host.clone())
        .unwrap_err();
    assert!(e.to_string().contains(rule), "{e}");
    let e = run_console(
        r#"ctx.project:set_claim("kz_square", "World", "1")"#,
        Input::new(m(), None),
        host.clone(),
    )
    .unwrap_err();
    assert!(e.to_string().contains(rule), "{e}");
    let e =
        mg_plugin::run_panel(&plugin, "shown", Input::new(m(), None), host.clone()).unwrap_err();
    assert!(e.to_string().contains(rule), "{e}");
    let area = "kz_square".parse().unwrap();
    let e = mg_plugin::run_layer(&plugin, "drawn", area, Input::new(m(), None), host.clone())
        .unwrap_err();
    assert!(e.to_string().contains(rule), "{e}");
    assert!(host.asked.borrow().is_empty());
}
