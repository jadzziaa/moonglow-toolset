//! A project's described variables (`variables.toml`) from the command
//! line: `mg vars` lists them, `mg verify` holds the module's variables to
//! them, `mg areas --var` takes a described variable's type; and `mg
//! builder-code` (The Domains of Dread's builder proposal, C1 and C2).

use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_module::{Module, ModuleLocation};
use mg_resman::ResKey;

const DESCRIBED: &str = "undescribed = [\"tdod_*\"]\n\n\
    [tdod_kind]\ntype = \"string\"\non = [\"creature\"]\nconstants = \"tdod_kind_inc\"\n\
    prefix = \"TDOD_KIND_\"\nhelp = \"What the creature is, where its race misleads\"\n\n\
    [tdod_settlement]\ntype = \"string\"\non = [\"area\"]\n\n\
    [tdod_lit]\ntype = \"int\"\non = [\"placeable\"]\nvalues = { 1 = \"lit\" }\n\n\
    [tdod_trodden]\nruntime = true\n";

/// A module folder of the module's own (no game data), with its
/// variables described.
fn described_folder(name: &str) -> std::path::PathBuf {
    let dir = mg_testkit::scratch_dir(name).join("project");
    let mut m = Module::new();
    let mut ifo = Gff::new(*b"IFO ");
    ifo.root.set("Mod_Tag", Value::String(b"KREZK".to_vec()));
    m.set_info(&ifo).unwrap();
    m.set(
        ResKey::new(ResRef::from_str("tdod_kind_inc").unwrap(), ResType::NSS),
        b"const string TDOD_KIND_BEAST = \"beast\";\nconst string TDOD_KIND_FLORA = \"flora\";\n"
            .to_vec(),
    );
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(dir.join("variables.toml"), DESCRIBED).unwrap();
    dir
}

#[test]
fn vars_lists_the_project_s_described_variables() {
    let dir = described_folder("mg-vars-list");
    let out = crate::mg_alone().args(["--json", "vars"]).arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["undescribed"], serde_json::json!(["tdod_*"]));
    let vars = json["variables"].as_array().unwrap();
    assert_eq!(vars.len(), 4, "{json}");
    assert_eq!((&vars[0]["runtime"], &vars[3]["runtime"]), (&false.into(), &true.into()));
    assert_eq!(vars[0]["name"], "tdod_kind");
    assert_eq!(vars[0]["type"], "String");
    assert_eq!(vars[0]["on"], serde_json::json!(["creature"]));
    assert_eq!(vars[0]["line"], 3);
    assert_eq!(
        vars[0]["values"],
        serde_json::json!([
            { "value": "beast", "note": "TDOD_KIND_BEAST" },
            { "value": "flora", "note": "TDOD_KIND_FLORA" },
        ]),
        "the module's script's constants"
    );
    // For people, and only what goes on an area.
    let out = crate::mg_alone().args(["vars", "--on", "area"]).arg(&dir).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.trim(), "tdod_settlement\ta String, on an area");
    let out = crate::mg_alone().args(["vars", "--on", "house"]).arg(&dir).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("one of module, area, creature"));
    let out = crate::mg_alone().arg("vars").arg(&dir).arg("tdod_lit").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.trim(), "tdod_lit\tan Int, on a placeable\t1 (lit)");
    let out = crate::mg_alone().arg("vars").arg(&dir).arg("tdod_trodden").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        text.trim(),
        "tdod_trodden\ta variable of any type, set by the scripts while the server runs, never in \
         a file"
    );
}

/// `mg vars --undescribed`: the module's variables that no description
/// names, with where they are and the description each is near.
#[test]
fn vars_lists_the_module_s_undescribed_variables() {
    let dir = described_folder("mg-vars-undescribed");
    let mut m = Module::open(&dir).unwrap();
    let var = |name: &str| {
        let mut v = Struct::new(0);
        v.set("Name", Value::String(name.as_bytes().to_vec()));
        v.set("Type", Value::Dword(1));
        v.set("Value", Value::Int(1));
        v
    };
    let mut ifo = m.info().unwrap();
    ifo.root.set(
        "VarTable",
        Value::List(vec![var("tdod_settlement"), var("tdod_settlment"), var("TDOD_Lit")]),
    );
    m.set_info(&ifo).unwrap();
    let mut utc = Gff::new(*b"UTC ");
    utc.root.set("VarTable", Value::List(vec![var("nw_spawned"), var("tdod_trodden")]));
    m.set_gff(ResKey::new(ResRef::from_str("guard").unwrap(), ResType::UTC), &utc).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    let out = crate::mg_alone().args(["vars", "--undescribed"]).arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "nw_spawned\tInt\ton creature\tguard.utc › VarTable",
            "tdod_settlment\tInt\ton module\tmodule.ifo Module › VarTable\tnamed as tdod_* are, \
             which are to be described: tdod_settlement?",
            "TDOD_Lit\tInt\ton module\tmodule.ifo Module › VarTable\tdescribed as tdod_lit, in \
             another case (the game tells them apart)",
        ],
        "a described one and a runtime one are not listed"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("3 variables of the module no"));
    // Of one kind of object, of the names a glob takes; as JSON.
    let out = crate::mg_alone()
        .args(["--json", "vars", "--undescribed", "--on", "module"])
        .arg(&dir)
        .arg("tdod_*")
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["undescribed"], serde_json::json!(["tdod_*"]), "the file's globs, as before");
    let listed = json["not_described"].as_array().unwrap();
    assert_eq!(listed.len(), 1, "{json}");
    assert_eq!(listed[0]["name"], "tdod_settlment");
    assert_eq!(listed[0]["nearest"], "tdod_settlement");
    assert_eq!(listed[0]["places"][0]["resource"], "module.ifo");
    // (The resource's root as every path writes it, where it was "".)
    assert_eq!(listed[0]["places"][0]["path"], "/");
    assert_eq!(listed[0]["places"][0]["index"], 1);
}

/// A String's values a table's rows, of a hak the module lists: the
/// row's own label, without a column named (the Domains of Dread's
/// tables are in their haks).
#[test]
fn vars_reads_a_table_of_the_module_s_haks() {
    let root = mg_testkit::corpus!();
    let dir = described_folder("mg-vars-hak");
    let user = dir.parent().unwrap().join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    let table = b"2DA V2.0\n\n   Label   Skill\n0  forge   Smithing\n1  ****    ****\n2  loom    Tailoring\n";
    hak.add(ResRef::from_str("tdod_crafts").unwrap(), ResType::TWODA, table.to_vec()).unwrap();
    std::fs::write(user.join("hak/tdod_craft.hak"), hak.to_bytes().unwrap()).unwrap();
    let mut m = Module::open(&dir).unwrap();
    let mut ifo = m.info().unwrap();
    let mut listed = Struct::new(8);
    listed.set("Mod_Hak", Value::String(b"tdod_craft".to_vec()));
    ifo.root.set("Mod_HakList", Value::List(vec![listed]));
    m.set_info(&ifo).unwrap();
    m.save().unwrap();
    std::fs::write(
        dir.join("variables.toml"),
        "[tdod_workbench]\ntype = \"string\"\ntable = \"tdod_crafts\"\n\n\
         [tdod_skill]\ntype = \"string\"\ntable = \"tdod_crafts\"\ncolumn = \"Skill\"\n",
    )
    .unwrap();
    let vars = |user: Option<&std::path::Path>| {
        let mut c = crate::mg_on(&root, user);
        c.arg("--json");
        let out = c.arg("vars").arg(&dir).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let said = json["notes"].to_string();
        (json, said)
    };
    let (json, _) = vars(Some(&user));
    let vars_of = |json: &serde_json::Value, i: usize| json["variables"][i]["values"].clone();
    assert_eq!(
        vars_of(&json, 0),
        serde_json::json!([
            { "value": "forge", "note": "row 0" },
            { "value": "loom", "note": "row 2" },
        ]),
        "{json}"
    );
    assert_eq!(vars_of(&json, 1)[1]["value"], "Tailoring");
    // The hak not found: said, and no values.
    let (json, said) = vars(None);
    assert_eq!(vars_of(&json, 0), serde_json::json!([]));
    assert!(said.contains("hak tdod_craft not found"), "{said}");
    assert!(said.contains("the table tdod_crafts.2da was not found"), "{said}");
}

#[test]
fn builder_code_is_set_shown_and_taken_out() {
    let dir = described_folder("mg-builder-code");
    std::fs::write(dir.join("moonglow.toml"), "[resrefs]\npattern = \"{name}_{code}\"\n").unwrap();
    let out = crate::mg().arg("builder-code").arg(&dir).arg("AB").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "ab: new ResRefs are made by {name}_{code} (a new area named Market: market_ab)"
    );
    let user = std::fs::read_to_string(dir.join(".moonglow/user.toml")).unwrap();
    assert_eq!(user, "[builder]\ncode = \"ab\"\n");
    assert!(dir.join(".moonglow/.gitignore").is_file());
    let out = crate::mg().args(["--json", "builder-code"]).arg(&dir).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["code"], "ab");
    assert_eq!(json["example"], "market_ab");
    let out = crate::mg().arg("builder-code").arg(&dir).arg("much_too_long").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("at most 8"));
    let out = crate::mg().arg("builder-code").arg(&dir).arg("--clear").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("no builder code"));
    assert_eq!(std::fs::read_to_string(dir.join(".moonglow/user.toml")).unwrap(), "[builder]\n");
}

/// A team's own prefix needs no builder's code (`tdod_{kind}{name}`), and
/// goes by kind (`[resrefs] kinds`).
#[test]
fn builder_code_shows_a_team_s_prefix_without_a_code() {
    let dir = described_folder("mg-builder-code-team");
    std::fs::write(
        dir.join("moonglow.toml"),
        "[resrefs]\npattern = \"tdod_{kind}{name}\"\nkinds = { area = \"a_\", creature = \"n_\" }\n",
    )
    .unwrap();
    let out = crate::mg().arg("builder-code").arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "no builder code: new ResRefs are made by tdod_{kind}{name} (a new area named Market: \
         tdod_a_market)"
    );
    let out = crate::mg().args(["--json", "builder-code"]).arg(&dir).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["kinds"], serde_json::json!({ "area": "a_", "creature": "n_" }));
    assert_eq!(json["example"], "tdod_a_market");
}

/// A described variable of another type is an error (the game reads it
/// as that type's empty value), and Verify fails; one of a value not
/// listed is a warning.
#[test]
fn verify_holds_variables_to_their_descriptions() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-described").join("chess");
    let mut m = Module::open(&chess).unwrap();
    let git = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    let var = |name: &str, t: u32, value: Value| {
        let mut v = Struct::new(0);
        v.set("Name", Value::String(name.as_bytes().to_vec()));
        v.set("Type", Value::Dword(t));
        v.set("Value", value);
        v
    };
    g.root.set(
        "VarTable",
        Value::List(vec![
            var("tdod_settlement", 1, Value::Int(1)),
            var("tdod_lt", 1, Value::Int(1)),
            var("tdod_trodden", 1, Value::Int(1)),
        ]),
    );
    m.set_gff(git, &g).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(dir.join("variables.toml"), DESCRIBED).unwrap();
    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&dir).output().unwrap();
    assert!(!out.status.success(), "a variable of another type fails Verify");
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let ours: Vec<(&str, &str, &str)> = json["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["check"].as_str().is_some_and(|c| c.starts_with("var-")))
        .map(|f| {
            (
                f["check"].as_str().unwrap(),
                f["severity"].as_str().unwrap(),
                f["message"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        ours,
        [
            (
                "var-type",
                "error",
                "tdod_settlement is an Int here, and variables.toml:10 says it is a String: the \
                 scripts read \"\""
            ),
            (
                "var-runtime",
                "error",
                "tdod_trodden is set by the scripts while the server runs (variables.toml:19 says \
                 runtime = true), and is never to be kept in a file: one kept here is there from \
                 the start, on every server"
            ),
            (
                "var-name",
                "warning",
                "tdod_lt is named as the project's variables are (tdod_*), and variables.toml \
                 describes no such variable: tdod_lit?"
            ),
        ]
    );
    // The scripts' own taken out when asked; the rest kept.
    let out = crate::mg_on(&root, None)
        .arg("verify")
        .args(["--fix", "var-runtime"])
        .arg(&dir)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fixed\tvar-runtime › chess.git: Remove the variable"), "{text}");
    let g = Module::open(&dir).unwrap().gff(&git).unwrap().unwrap();
    let names: Vec<&[u8]> =
        g.root.list("VarTable").unwrap().iter().map(|v| v.string("Name").unwrap()).collect();
    assert_eq!(names, [&b"tdod_settlement"[..], b"tdod_lt"]);
    let checks = crate::mg().args(["--json", "checks"]).output().unwrap();
    let checks: serde_json::Value = serde_json::from_slice(&checks.stdout).unwrap();
    for id in [
        "var-type",
        "var-value",
        "var-object",
        "var-name",
        "var-runtime",
        "var-requires",
        "var-script",
    ] {
        let check = checks["checks"].as_array().unwrap().iter().find(|c| c["id"] == id);
        assert!(check.is_some_and(|c| c["group"] == "objects"), "{id}: {checks}");
    }
}

/// A module kept in one file describes its variables beside it, named by
/// it (`chess.variables.toml`, its folder holding other modules), and
/// keeps its rules there too (`chess.moonglow.toml`).
#[test]
fn a_mod_s_own_files_beside_it_are_its_project_s() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-vars-mod");
    let path = dir.join("chess.mod");
    let mut m = Module::open(&chess).unwrap();
    let git = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    let mut v = Struct::new(0);
    v.set("Name", Value::String(b"kz_lit".to_vec()));
    v.set("Type", Value::Dword(3));
    v.set("Value", Value::String(b"yes".to_vec()));
    g.root.set("VarTable", Value::List(vec![v]));
    m.set_gff(git, &g).unwrap();
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    std::fs::write(dir.join("chess.variables.toml"), "[kz_lit]\ntype = \"int\"\n").unwrap();
    std::fs::write(dir.join("chess.moonglow.toml"), "[commands]\nupdate = \"x\"\n").unwrap();
    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&path).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let found = json["findings"].as_array().unwrap();
    let typed = found.iter().find(|f| f["check"] == "var-type").expect("var-type");
    assert_eq!(
        typed["message"],
        "kz_lit is a String here, and chess.variables.toml:1 says it is an Int: the scripts read 0"
    );
    let out = crate::mg_alone().args(["--json", "vars"]).arg(&path).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["variables"][0]["name"], "kz_lit");
    assert!(
        json["notes"].to_string().contains(
            "chess.moonglow.toml:1: [commands] is not read beside a module kept in one file"
        ),
        "{json}"
    );
}

/// `mg areas --var NAME=VALUE` with no type: the described variable's
/// (`tdod_settlement=1` a String, not the Int the value looks like: the
/// guide's second pitfall), and a type given against it is said.
#[test]
fn areas_var_takes_a_described_variable_s_type() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-areas-described").join("chess");
    let mut m = Module::open(&chess).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(dir.join("variables.toml"), DESCRIBED).unwrap();
    let out = crate::mg_alone()
        .arg("areas")
        .arg(&dir)
        .args(["--all", "--var", "tdod_settlement=1", "--var", "tdod_lit:int=1"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let notes = String::from_utf8_lossy(&out.stderr);
    assert!(
        notes.contains("tdod_lit: variables.toml:14 says it goes on placeable, not on an area"),
        "{notes}"
    );
    let m = Module::open(&dir).unwrap();
    let git =
        m.gff(&ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT)).unwrap().unwrap();
    let vars = git.root.list("VarTable").unwrap();
    let settlement =
        vars.iter().find(|v| v.string("Name") == Some(&b"tdod_settlement"[..])).unwrap();
    assert_eq!(settlement.get("Type"), Some(&Value::Dword(3)), "a String");
    assert_eq!(settlement.get("Value"), Some(&Value::String(b"1".to_vec())));
}

/// `mg vars --json` gives a field's keys: `bool`, `form`, `label`, `tag`
/// and `resref` (the Project Variables page's).
#[test]
fn vars_gives_a_variable_s_field_keys() {
    let dir = described_folder("mg-vars-field");
    std::fs::write(
        dir.join("variables.toml"),
        "[mg_breakable]\ntype = \"bool\"\nform = true\nlabel = \"Breakable\"\ndefault = 1\n\n\
         [mg_home]\ntype = \"string\"\nform = true\ntag = \"waypoint\"\n\n\
         [mg_open_script]\ntype = \"string\"\nresref = \"nss\"\n",
    )
    .unwrap();
    let out = crate::mg_alone().args(["--json", "vars"]).arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let vars = json["variables"].as_array().unwrap();
    assert_eq!(vars.len(), 3, "{json}");
    let keys = |v: &serde_json::Value| {
        (
            v["bool"].clone(),
            v["form"].clone(),
            v["label"].clone(),
            v["tag"].clone(),
            v["resref"].clone(),
        )
    };
    use serde_json::json;
    assert_eq!(
        keys(&vars[0]),
        (json!(true), json!(true), json!("Breakable"), json!(null), json!(null))
    );
    assert_eq!(vars[0]["default"], json!("1"), "{json}");
    assert_eq!(
        keys(&vars[1]),
        (json!(false), json!(true), json!(null), json!("waypoint"), json!(null))
    );
    assert_eq!(
        keys(&vars[2]),
        (json!(false), json!(false), json!(null), json!(null), json!("nss"))
    );
}
