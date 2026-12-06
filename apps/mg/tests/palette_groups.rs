//! A project's palette groupings (`[palette.*]` in moonglow.toml) on the
//! command line: `mg find --palette-group` lists a group's blueprints,
//! `mg verify` notes a group no blueprint falls in and a list naming a
//! blueprint that is nowhere.

use mg_module::{Module, ModuleLocation};

const RULES: &str = r#"
[palette.kind]
types = ["utp", "uti"]
from = "palette_kinds.toml"

[[palette.kind.group]]
name = "Containers"
types = ["utp"]
names = ["chest"]

[[palette.kind.group]]
name = "Dreams"
names = ["zzqqxx"]

[palette.role]
title = "Role"
types = ["uti"]

[palette.ends]
title = "Ends"
types = ["utp"]

[[palette.ends.group]]
name = "One"
resrefs = ["*1"]
"#;

/// Chess as a module folder with the groupings beside it.
fn project(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir(name).join("chess");
    Module::open(&chess).unwrap().save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(dir.join("moonglow.toml"), RULES).unwrap();
    std::fs::write(
        dir.join("palette_kinds.toml"),
        "\"Containers\" = [\"plc_nowhere_zz\", \"plc_chest1.uti\"]\n",
    )
    .unwrap();
    dir
}

#[test]
fn find_lists_a_palette_group_s_blueprints() {
    let root = mg_testkit::corpus!();
    let dir = project(&root, "mg-find-palette-group");
    let find = |group: &str, more: &[&str]| {
        crate::json_out(
            crate::mg_on(&root, None)
                .args(["--json", "find"])
                .arg(&dir)
                .args(["--palette-group", group])
                .args(more),
        )
    };
    let (ok, json) = find("kind/Containers", &[]);
    assert!(ok, "{json}");
    assert_eq!(
        (json["grouping"].as_str(), json["group"].as_str()),
        (Some("kind"), Some("Containers"))
    );
    let found = json["found"].as_array().unwrap();
    assert!(!found.is_empty(), "the game's chests: {json}");
    for f in found {
        assert_eq!((f["type"].as_str(), f["palette"].as_str()), (Some("utp"), Some("standard")));
        let name = f["name"].as_str().unwrap().to_lowercase();
        assert!(name.split(|c: char| !c.is_alphanumeric()).any(|w| w == "chest"), "{f}");
        assert!(!f["category"].as_str().unwrap().is_empty(), "{f}");
    }
    // Narrowed by name; by title and in any case.
    let (_, some) = find("KIND/containers", &["--name", "zzzzqqq"]);
    assert_eq!(some["found"].as_array().unwrap().len(), 0, "{some}");
    // Other: those no group takes, among the placeables and the items.
    let (ok, other) = find("kind/Other", &["--type", "uti"]);
    assert!(ok);
    let other = other["found"].as_array().unwrap();
    assert!(!other.is_empty() && other.iter().all(|f| f["type"] == "uti"));
    // A grouping offered among the items alone has no placeables.
    let (ok, role) = find("Role/Other", &["--type", "utp"]);
    assert!(ok && role["found"].as_array().unwrap().is_empty(), "{role}");
    // A group or a grouping there is none of: it fails, and says which there are.
    let out = crate::mg_on(&root, None)
        .arg("find")
        .arg(&dir)
        .args(["--palette-group", "kind/Tables"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        said.contains("Kind has no group \"Tables\": its groups are Containers, Dreams"),
        "{said}"
    );
    let out =
        crate::mg_on(&root, None).arg("find").arg(&dir).args(["--palette-group", "x/y"]).output();
    let said = String::from_utf8_lossy(&out.unwrap().stderr).into_owned();
    assert!(
        said.contains("the groupings are kind (Kind), role (Role), ends (Ends), source (Source)"),
        "{said}"
    );
    // A module with no custom palette file: its own blueprints are listed
    // from the custom palette the pane shows then, as Build's Palettes
    // would make it (TDoD's tdod_* blueprints, 2026-11-03).
    let chest = crate::mg_on(&root, None).args(["cat", "plc_chest1.utp"]).output().unwrap();
    assert!(chest.status.success());
    std::fs::write(dir.join("my_old_chest.utp"), &chest.stdout).unwrap();
    let _ = std::fs::remove_file(dir.join("placeablepalcus.itp"));
    let (ok, json) = find("kind/Containers", &["--resref", "my_*"]);
    assert!(ok, "{json}");
    let found = json["found"].as_array().unwrap();
    assert_eq!(found.len(), 1, "{json}");
    assert_eq!(
        (found[0]["resref"].as_str(), found[0]["palette"].as_str()),
        (Some("my_old_chest"), Some("custom"))
    );
}

#[test]
fn verify_notes_an_empty_group_and_a_list_naming_what_is_nowhere() {
    let root = mg_testkit::corpus!();
    let dir = project(&root, "mg-verify-palette-groups");
    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let of = |check: &str| -> Vec<String> {
        (json["findings"].as_array().unwrap().iter())
            .filter(|f| f["check"] == check)
            .map(|f| format!("{} | {}", f["at"].as_str().unwrap(), f["message"].as_str().unwrap()))
            .collect()
    };
    assert_eq!(
        of("palette-group-empty"),
        ["moonglow.toml [palette.kind] | the group \"Dreams\" of Kind is empty: no blueprint \
             of the item, placeable palettes falls in it"]
    );
    assert_eq!(
        of("palette-list-missing"),
        ["palette_kinds.toml \"Containers\" | 2 blueprints the list of \"Containers\" names \
             are nowhere (the module, its haks, the game): plc_nowhere_zz, plc_chest1.uti"]
    );
    assert!(
        of("palette-rules")
            .iter()
            .any(|f| f.contains("the group isn't offered in the item palette"))
    );
    let checks = crate::mg().args(["--json", "checks"]).output().unwrap();
    let checks: serde_json::Value = serde_json::from_slice(&checks.stdout).unwrap();
    for id in ["palette-rules", "palette-group-empty", "palette-list-missing"] {
        let check = checks["checks"].as_array().unwrap().iter().find(|c| c["id"] == id);
        assert!(check.is_some_and(|c| c["group"] == "module"), "{id}: {checks}");
    }
    // Left out by its id.
    let out = crate::mg_on(&root, None)
        .args(["verify", "--json", "--skip", "palette-group-empty"])
        .arg(&dir)
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(
        !json["findings"].as_array().unwrap().iter().any(|f| f["check"] == "palette-group-empty")
    );
}

/// `--palette-group` given several times, as the palette's Filter: OR
/// within a grouping, AND across groupings, Other among them.
#[test]
fn find_takes_several_palette_groups() {
    let root = mg_testkit::corpus!();
    let dir = project(&root, "mg-find-palette-groups");
    let find = |groups: &[&str]| {
        let mut cmd = crate::mg_on(&root, None);
        cmd.args(["--json", "find"]).arg(&dir);
        for g in groups {
            cmd.args(["--palette-group", g]);
        }
        let (ok, json) = crate::json_out(&mut cmd);
        assert!(ok, "{json}");
        let mut found: Vec<String> = (json["found"].as_array().unwrap().iter())
            .map(|f| format!("{}:{}", f["palette"], f["resref"].as_str().unwrap()))
            .collect();
        found.sort();
        (found, json)
    };
    let (chests, _) = find(&["kind/Containers"]);
    let (ones, _) = find(&["ends/One"]);
    // AND across groupings: the chests whose ResRef ends in 1.
    let (both, json) = find(&["kind/Containers", "Ends/one"]);
    let expected: Vec<String> = chests.iter().filter(|c| ones.contains(c)).cloned().collect();
    assert!(!both.is_empty(), "plc_chest1 at least: {json}");
    assert_eq!(both, expected);
    assert!(both.len() < chests.len(), "narrower than the chests: {both:?}");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2, "{json}");
    assert_eq!(
        (groups[1]["grouping"].as_str(), groups[1]["group"].as_str()),
        (Some("ends"), Some("One"))
    );
    // OR within one: Dreams has none, so the chests alone.
    let (either, _) = find(&["kind/Containers", "kind/Dreams"]);
    assert_eq!(either, chests);
    // Other among them: the placeables ending in 1 that are not chests.
    let (other, _) = find(&["kind/Other", "ends/One"]);
    assert!(other.iter().all(|o| ones.contains(o) && !chests.contains(o)), "{other:?}");
    assert_eq!(other.len() + both.len(), ones.len());
    // What it says: "N found in Kind › Containers or Dreams and Ends › One".
    let out = crate::mg_on(&root, None)
        .arg("find")
        .arg(&dir)
        .args(["--palette-group", "kind/Containers", "--palette-group", "kind/Dreams"])
        .args(["--palette-group", "ends/One"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("found in Kind › Containers or Dreams and Ends › One"), "{said}");
}

/// The built-in Source grouping, in every project: `Source:Game` (or
/// `source/Game`) lists the game's own blueprints, each with its source,
/// in the standard palettes; `Source:Module` the module's own, in the
/// custom one. And `[palette] stock = "hide"`: `mg verify` warns of each
/// object placed from one of the game's blueprints (Chess's door), not
/// once it is skipped; an unknown value of stock is a note.
#[test]
fn find_and_verify_know_the_game_s_blueprints() {
    let root = mg_testkit::corpus!();
    let dir = project(&root, "mg-palette-source");
    let find = |group: &str, more: &[&str]| {
        crate::json_out(
            crate::mg_on(&root, None)
                .args(["--json", "find"])
                .arg(&dir)
                .args(["--palette-group", group])
                .args(more),
        )
    };
    let (ok, game) = find("Source:Game", &["--type", "utp"]);
    assert!(ok, "{game}");
    let found = game["found"].as_array().unwrap();
    assert!(found.len() > 100, "the game's placeables: {}", found.len());
    assert!(found.iter().all(|f| f["source"] == "Game" && f["palette"] == "standard"), "{game}");
    assert!(found.iter().any(|f| f["resref"] == "plc_chest1"));
    let (_, slash) = find("source/Game", &["--type", "utp"]);
    assert_eq!(slash["found"].as_array().unwrap().len(), found.len());
    // The module's own chest, in the custom palette.
    let chest = crate::mg_on(&root, None).args(["cat", "plc_chest1.utp"]).output().unwrap();
    std::fs::write(dir.join("my_own_chest.utp"), &chest.stdout).unwrap();
    let _ = std::fs::remove_file(dir.join("placeablepalcus.itp"));
    let (ok, module) = find("Source:Module", &["--resref", "my_*"]);
    assert!(ok, "{module}");
    let mine = module["found"].as_array().unwrap();
    assert_eq!(mine.len(), 1, "{module}");
    assert_eq!(
        (mine[0]["source"].as_str(), mine[0]["palette"].as_str()),
        (Some("Module"), Some("custom"))
    );
    let (_, none) = find("Source:Haks", &[]);
    assert!(none["found"].as_array().unwrap().is_empty(), "Chess has no hak: {none}");

    // Verify, with the game's blueprints hidden.
    let toml = std::fs::read_to_string(dir.join("moonglow.toml")).unwrap();
    let verify = |skip: &[&str]| -> Vec<serde_json::Value> {
        let mut cmd = crate::mg_on(&root, None);
        cmd.args(["verify", "--json"]).arg(&dir);
        for s in skip {
            cmd.args(["--skip", s]);
        }
        let out = cmd.output().unwrap();
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        json["findings"].as_array().unwrap().clone()
    };
    let of = |findings: &[serde_json::Value], check: &str| -> Vec<String> {
        (findings.iter().filter(|f| f["check"] == check))
            .map(|f| format!("{} | {}", f["at"].as_str().unwrap(), f["message"].as_str().unwrap()))
            .collect()
    };
    assert!(of(&verify(&[]), "stock-blueprint").is_empty(), "shown: nothing said");
    std::fs::write(dir.join("moonglow.toml"), format!("[palette]\nstock = \"hide\"\n{toml}"))
        .unwrap();
    let said = of(&verify(&[]), "stock-blueprint");
    assert!(
        said.iter()
            .any(|s| s.starts_with("door 0 in chess | ") && s.contains("nw_door_ttr_05.utd")),
        "{said:?}"
    );
    assert!(of(&verify(&["stock-blueprint"]), "stock-blueprint").is_empty());
    std::fs::write(dir.join("moonglow.toml"), format!("[palette]\nstock = \"off\"\n{toml}"))
        .unwrap();
    let findings = verify(&[]);
    assert!(of(&findings, "stock-blueprint").is_empty(), "shown");
    let notes = of(&findings, "palette-rules");
    assert_eq!(
        notes.iter().filter(|n| n.contains("palette stock \"off\"")).count(),
        1,
        "{notes:?}"
    );
    let checks = crate::mg().args(["--json", "checks"]).output().unwrap();
    let checks: serde_json::Value = serde_json::from_slice(&checks.stdout).unwrap();
    let check = checks["checks"].as_array().unwrap().iter().find(|c| c["id"] == "stock-blueprint");
    assert!(check.is_some_and(|c| c["group"] == "objects"), "{checks}");
}
