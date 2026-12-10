//! `mg verify`: a clean module passes; one with a placed object naming a
//! placeables.2da row that doesn't exist fails, the JSON naming it.

use mg_core::{ResRef, ResType};
use mg_gff::{Struct, Value};
use mg_module::{Module, ModuleLocation};
use mg_resman::ResKey;

#[test]
fn verify_fails_on_errors_and_names_them_in_json() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify");
    let verify = |path: &std::path::Path| {
        crate::mg_on(&root, None).args(["verify", "--json"]).arg(path).output().unwrap()
    };
    let clean = verify(&chess);
    assert!(clean.status.success(), "{}", String::from_utf8_lossy(&clean.stderr));

    let mut m = Module::open(&chess).unwrap();
    let git = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    let mut p = Struct::new(9);
    p.set("Appearance", Value::Dword(60_000));
    p.set("Tag", Value::String(b"BROKEN".to_vec()));
    g.root.set("Placeable List", Value::List(vec![p]));
    m.set_gff(git, &g).unwrap();
    let broken = dir.join("broken.mod");
    m.save_as(&ModuleLocation::Archive(broken.clone())).unwrap();
    let out = verify(&broken);
    assert!(!out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["errors"], 1);
    let f = &json["findings"][0];
    assert_eq!(f["check"], "object-row");
    assert_eq!(f["severity"], "error");
    assert!(
        f["at"].as_str().unwrap().eq_ignore_ascii_case("chess › placeable BROKEN › Appearance")
    );
    // Its group left out (`--skip`, repeated or separated by commas): it
    // isn't checked, so it passes, and says which groups it left out.
    for skip in [&["--skip", "objects", "--skip", "tilesets"][..], &["--skip", "objects,tilesets"]]
    {
        let out = crate::mg_on(&root, None)
            .args(["verify", "--json"])
            .args(skip)
            .arg(&broken)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["errors"], 0);
        assert_eq!(
            json["skipped"],
            serde_json::json!({ "objects": { "from": ["--skip"] }, "tilesets": { "from": ["--skip"] } })
        );
    }
    // So is its check alone, or the resource it is in.
    let resource = f["resource"].as_str().unwrap().to_string();
    for (skip, said) in [
        ("object-row", serde_json::json!({ "from": ["--skip"] })),
        (resource.as_str(), serde_json::json!({ "from": ["--skip"], "matched": [resource] })),
    ] {
        let out = crate::mg_on(&root, None)
            .args(["verify", "--json", "--skip", skip])
            .arg(&broken)
            .output()
            .unwrap();
        assert!(out.status.success(), "{skip}: {}", String::from_utf8_lossy(&out.stderr));
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["skipped"], serde_json::json!({ skip: said }));
    }
    // `--timings` says how long each part took, on stderr; the report is
    // the same.
    let out = crate::mg_on(&root, None)
        .args(["verify", "--json"])
        .arg("--timings")
        .arg(&broken)
        .output()
        .unwrap();
    let timed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(timed["findings"], json["findings"]);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains(" s  open the module") && said.contains(" s  in all"), "{said}");
    let wrong = crate::mg().args(["verify", "--skip", "tiles"]).arg(&broken).output().unwrap();
    let said = String::from_utf8_lossy(&wrong.stderr);
    assert!(said.contains("a group (references, tilesets") && said.contains("hak:NAME"), "{said}");
}

/// Globs in `--skip` and the project's `[verify] skip` (GitHub issue
/// 62): a glob leaves out the resources it matches (it did nothing
/// before); the JSON says what each word matched and where it was given,
/// the summary line how many; a word that leaves nothing out is warned
/// of; one that can't be read is refused.
#[test]
fn verify_skip_takes_globs_and_the_projects_words() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-skip-globs");
    let mut m = Module::open(&chess).unwrap();
    let git = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    let mut p = Struct::new(9);
    p.set("Appearance", Value::Dword(60_000));
    g.root.set("Placeable List", Value::List(vec![p]));
    m.set_gff(git, &g).unwrap();
    let broken = dir.join("broken.mod");
    m.save_as(&ModuleLocation::Archive(broken.clone())).unwrap();
    let verify = |args: &[&str]| {
        crate::mg_on(&root, None).arg("verify").args(args).arg(&broken).output().unwrap()
    };
    // A glob: the finding in chess.git is left out, and what it matched said.
    let out = verify(&["--json", "--skip", "CHES?.{git,are}", "--skip", "nothing_*.mdl,tilesets"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["errors"], 0);
    let matched = json["skipped"]["ches?.{git,are}"]["matched"].as_array().unwrap();
    let mut names: Vec<String> =
        matched.iter().map(|n| n.as_str().unwrap().to_ascii_lowercase()).collect();
    names.sort();
    assert_eq!(names, ["chess.are", "chess.git"]);
    assert_eq!(json["skipped"]["ches?.{git,are}"]["from"], serde_json::json!(["--skip"]));
    assert_eq!(
        json["skipped"]["nothing_*.mdl"],
        serde_json::json!({ "from": ["--skip"], "matched": [] })
    );
    assert_eq!(json["skipped"]["tilesets"], serde_json::json!({ "from": ["--skip"] }));
    let notes = json["notes"].to_string();
    assert!(
        notes.contains("warning: nothing_*.mdl (from --skip) leaves nothing out: no resource"),
        "{notes}"
    );
    // The text summary: each word, how many resources, from where; the
    // warning on stderr.
    let out = verify(&["--skip", "ches?.{git,are}", "--skip", "nothing_*.mdl"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("left out\tches?.{git,are} (2 resources, from --skip): not checked"),
        "{text}"
    );
    assert!(text.contains("left out\tnothing_*.mdl (0 resources, from --skip): not checked"));
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("nothing_*.mdl (from --skip) leaves nothing out"), "{said}");
    // The project's `[verify] skip` too, with --skip's: a word in both is
    // said once, from both; a project glob that matches nothing warns.
    std::fs::write(
        dir.join("broken.moonglow.toml"),
        "[verify]\nskip = [\"chess.*\", \"gone_*.2da\"]\n",
    )
    .unwrap();
    let out = verify(&["--json"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["errors"], 0);
    assert_eq!(json["skipped"]["chess.*"]["from"], serde_json::json!(["project"]));
    assert!(json["notes"].to_string().contains("gone_*.2da (from the project) leaves nothing out"));
    let out = verify(&["--json", "--skip", "CHESS.*"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["skipped"]["chess.*"]["from"], serde_json::json!(["project", "--skip"]));
    assert_eq!(json["skipped"].as_object().unwrap().len(), 2, "{}", json["skipped"]);
    std::fs::remove_file(dir.join("broken.moonglow.toml")).unwrap();
    // Refused, with why: a glob that can't be read, one on a hak.
    let wrong = verify(&["--skip", "[tz.set"]);
    assert!(!wrong.status.success());
    let said = String::from_utf8_lossy(&wrong.stderr);
    assert!(said.contains("[tz.set: missing ']'"), "{said}");
    let wrong = verify(&["--skip", "references:*"]);
    let said = String::from_utf8_lossy(&wrong.stderr);
    assert!(said.contains("only the name of a resource or a hak takes a glob"), "{said}");
}

/// A hak word takes the globs resource names take (GitHub issue 66), in
/// `--skip` and in the project's `[verify] skip`: each hak matched is left
/// out and named in the JSON, a glob that matches none is warned of, and a
/// word of the project's that can't be read is warned of too.
#[test]
fn verify_skip_takes_globs_of_haks() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-verify-skip-haks");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    // Three haks, each with a material that names a texture nowhere.
    let haks = ["cep2_core", "cep2_tex", "other_stuff"];
    for (i, hak) in haks.iter().enumerate() {
        let mut w = mg_erf::ErfWriter::new(*b"HAK ");
        let name = ResRef::from_str(&format!("mg_mat{i}")).unwrap();
        w.add(name, ResType::MTR, b"texture0 mg_nowhere\n".to_vec()).unwrap();
        std::fs::write(user.join(format!("hak/{hak}.hak")), w.to_bytes().unwrap()).unwrap();
    }
    let mut m = Module::open(&root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    let mut info = m.info().unwrap();
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &haks.map(String::from)));
    m.set_info(&info).unwrap();
    let module = dir.join("haks.mod");
    m.save_as(&ModuleLocation::Archive(module.clone())).unwrap();
    let verify = |args: &[&str]| {
        let mut mg = crate::mg_on(&root, Some(user.as_ref()));
        let out = mg.args(["verify", "--json"]).args(args).arg(&module).output().unwrap();
        let json: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
        json
    };
    let sources = |json: &serde_json::Value| {
        let mut s: Vec<String> = (json["findings"].as_array().unwrap().iter())
            .map(|f| f["source"].as_str().unwrap().to_string())
            .collect();
        s.sort();
        s.dedup();
        s
    };
    assert_eq!(sources(&verify(&[])), haks.map(|h| format!("hak:{h}")));
    for word in ["hak:CEP2*", "cep2*.hak", "hak:cep2_{core,tex}"] {
        let json = verify(&["--skip", word]);
        assert_eq!(sources(&json), ["hak:other_stuff"], "{word}");
        assert_eq!(
            json["skipped"][word.to_ascii_lowercase()],
            serde_json::json!({ "from": ["--skip"], "matched": ["hak:cep2_core", "hak:cep2_tex"] }),
            "{word}"
        );
    }
    std::fs::write(
        dir.join("haks.moonglow.toml"),
        "[verify]\nskip = [\"hak:cep2*\", \"gone*.hak\", \"references:*\"]\n",
    )
    .unwrap();
    let json = verify(&["--skip", "hak:cep2*"]);
    assert_eq!(sources(&json), ["hak:other_stuff"]);
    assert_eq!(json["skipped"]["hak:cep2*"]["from"], serde_json::json!(["project", "--skip"]));
    assert_eq!(
        json["skipped"]["gone*.hak"],
        serde_json::json!({ "from": ["project"], "matched": [] })
    );
    let notes: Vec<&str> =
        json["notes"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert!(
        notes.contains(
            &"warning: gone*.hak (from the project) leaves nothing out: no hak of the module \
              matches it"
        ),
        "{notes:#?}"
    );
    // The word that can't be read: once, as a warning.
    let refused: Vec<&&str> = notes.iter().filter(|n| n.contains("references:*")).collect();
    assert_eq!(refused.len(), 1, "{notes:#?}");
    assert!(
        refused[0].starts_with("warning: ")
            && refused[0].ends_with("(Verify does not leave it out)"),
        "{notes:#?}"
    );
}

/// Variables in an area's ARE, which the game does not read (it reads an
/// area's from its GIT: `engine_area_variables`), as Moonglow wrote them
/// before 1.34.3: Verify fails, naming them.
#[test]
fn verify_finds_area_variables_the_game_does_not_read() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-area-vars");
    let mut m = Module::open(&chess).unwrap();
    let are = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::ARE);
    let mut g = m.gff(&are).unwrap().unwrap();
    let mut v = Struct::new(0);
    v.set("Name", Value::String(b"iNoMap".to_vec()));
    v.set("Type", Value::Dword(1));
    v.set("Value", Value::Int(1));
    g.root.set("VarTable", Value::List(vec![v]));
    m.set_gff(are, &g).unwrap();
    let path = dir.join("area-vars.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&path).output().unwrap();
    assert!(!out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let f = &json["findings"][0];
    assert_eq!(f["check"], "area-variables");
    assert!(f["message"].as_str().unwrap().contains("iNoMap"), "{f}");
    // Its fix, as `mg apply` takes it, and made when asked: the error is
    // gone, so Verify passes; the variables are in the GIT.
    assert_eq!(f["fix"]["label"], "Move the variables to the GIT");
    assert_eq!(f["fix"]["command"]["edits"].as_array().unwrap().len(), 2, "{f}");
    let out = crate::mg_on(&root, None)
        .arg("verify")
        .args(["--fix", "area-variables"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fixed\tarea-variables › chess.are: Move the variables"), "{text}");
    let m = Module::open(&path).unwrap();
    assert!(m.gff(&are).unwrap().unwrap().root.get("VarTable").is_none());
    let git = m.gff(&ResKey::new(are.resref, ResType::GIT)).unwrap().unwrap();
    assert_eq!(git.root.list("VarTable").unwrap()[0].string("Name"), Some(&b"iNoMap"[..]));
}

/// A placed creature of faction 0, the PC faction (Jasperre's report: the
/// game puts it in Hostile, `engine_factions.rs`): a warning, so Verify
/// still passes; `mg checks` lists the check.
#[test]
fn verify_warns_of_an_object_of_the_pc_faction() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-pc-faction");
    let mut m = Module::open(&chess).unwrap();
    let git = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    let mut creatures = g.root.list("Creature List").unwrap_or(&[]).to_vec();
    let mut c = creatures.first().cloned().expect("a creature in the chess area");
    c.set("FactionID", Value::Word(0));
    c.set("Tag", Value::String(b"MG_PC_GUARD".to_vec()));
    creatures.push(c);
    g.root.set("Creature List", Value::List(creatures));
    m.set_gff(git, &g).unwrap();
    let path = dir.join("pc-faction.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&path).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let found: Vec<&serde_json::Value> = json["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["check"] == "pc-faction")
        .collect();
    assert_eq!(found.len(), 1, "{json}");
    assert_eq!(found[0]["severity"], "warning");
    assert!(found[0]["at"].as_str().unwrap().contains("MG_PC_GUARD"), "{}", found[0]);
    let checks = crate::mg().args(["--json", "checks"]).output().unwrap();
    let checks: serde_json::Value = serde_json::from_slice(&checks.stdout).unwrap();
    let check = checks["checks"].as_array().unwrap().iter().find(|c| c["id"] == "pc-faction");
    assert!(check.is_some_and(|c| c["group"] == "objects"), "{checks}");
}

/// A tag the project's moonglow.toml wants unique, on two waypoints of a
/// module folder: a warning (Verify passes), `tag-unique`, listed by `mg
/// checks` with the objects' checks.
#[test]
fn verify_warns_of_a_unique_tag_on_two_objects() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-unique-tag").join("chess");
    let mut m = Module::open(&chess).unwrap();
    let git = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    let mut w = Struct::new(5);
    w.set("Tag", Value::String(b"TDOD_START_KREZK".to_vec()));
    w.set("XPosition", Value::Float(1.0));
    w.set("YPosition", Value::Float(1.0));
    g.root.set("WaypointList", Value::List(vec![w.clone(), w]));
    m.set_gff(git, &g).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(dir.join("moonglow.toml"), "[tags]\nunique = [\"TDOD_START_*\"]\n").unwrap();
    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let found: Vec<&serde_json::Value> = json["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["check"] == "tag-unique")
        .collect();
    assert_eq!(found.len(), 1, "{json}");
    assert_eq!(found[0]["severity"], "warning");
    assert_eq!(found[0]["at"], "waypoint 0 in chess, waypoint 1 in chess");
    assert_eq!(found[0]["fix"]["label"], "Retag the other as TDOD_START_KREZK_2");
    let checks = crate::mg().args(["--json", "checks"]).output().unwrap();
    let checks: serde_json::Value = serde_json::from_slice(&checks.stdout).unwrap();
    let check = checks["checks"].as_array().unwrap().iter().find(|c| c["id"] == "tag-unique");
    assert!(check.is_some_and(|c| c["group"] == "objects"), "{checks}");

    // The fix, said and not made (--dry-run), then made: the second
    // waypoint has a tag of its own, and Verify finds nothing.
    let fix = |more: &[&str]| {
        crate::mg_on(&root, None)
            .args(["--json", "verify"])
            .args(["--fix", "tag-unique"])
            .args(more)
            .arg(&dir)
            .output()
            .unwrap()
    };
    let tags = || -> Vec<Vec<u8>> {
        let m = Module::open(&dir).unwrap();
        let g = m.gff(&git).unwrap().unwrap();
        let points = g.root.list("WaypointList").unwrap();
        points.iter().map(|w| w.string("Tag").unwrap().to_vec()).collect()
    };
    let out = fix(&["--dry-run"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["fixes"]["made"][0]["label"], "Retag the other as TDOD_START_KREZK_2");
    assert_eq!(json["fixes"]["dry_run"], true);
    assert_eq!(tags(), [b"TDOD_START_KREZK".to_vec(), b"TDOD_START_KREZK".to_vec()]);
    let out = fix(&[]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(tags(), [b"TDOD_START_KREZK".to_vec(), b"TDOD_START_KREZK_2".to_vec()]);
    let out = fix(&[]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(!json["findings"].as_array().unwrap().iter().any(|f| f["check"] == "tag-unique"));
    let said = json["notes"].to_string();
    assert!(said.contains("--fix tag-unique: no finding of that check has a fix"), "{said}");
    // A check there is none of (mistyped): it fails, for a pipeline.
    let out = crate::mg_on(&root, None)
        .args(["--json", "verify", "--fix", "tag-uniq"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(json["error"].as_str().unwrap().contains("--fix tag-uniq: there is no such check"));
    // Only with a check named.
    let none = crate::mg().args(["verify", "--dry-run"]).arg(&dir).output().unwrap();
    assert!(!none.status.success());
}

/// A module naming a talk table the game can't find doesn't load: Verify
/// fails on it. The table in the module's own resources is found, as the
/// game finds it there (`tests/engine_tlk.rs`).
#[test]
fn verify_finds_the_talk_table_where_the_game_does() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-tlk");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("tlk")).unwrap();
    let verify = |path: &std::path::Path| {
        let out = crate::mg_on(&root, Some(user.as_ref()))
            .args(["verify", "--json"])
            .arg(path)
            .output()
            .unwrap();
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    let mut m = Module::open(&chess).unwrap();
    let mut ifo = m.info().unwrap();
    ifo.root.set("Mod_CustomTlk", Value::String(b"mg_verify".to_vec()));
    m.set_info(&ifo).unwrap();
    let path = dir.join("named.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let json = verify(&path);
    assert_eq!(json["errors"], 1, "{json}");
    assert_eq!(json["findings"][0]["check"], "custom-tlk");

    let tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH).to_bytes().unwrap();
    m.set(ResKey::new(ResRef::from_str("mg_verify").unwrap(), ResType::TLK), tlk.clone());
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    assert_eq!(verify(&path)["errors"], 0);
    // In the tlk folder instead.
    std::fs::write(user.join("tlk/mg_verify.tlk"), tlk).unwrap();
    m.remove(&ResKey::new(ResRef::from_str("mg_verify").unwrap(), ResType::TLK));
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    assert_eq!(verify(&path)["errors"], 0);
}

/// `mg verify --unused` says a script once, with the files the module
/// has of it; a script the game's spells.2da runs, or a string in another
/// script names, is used; and what `mg used` counts as used (moonglow.toml's
/// `[used]`) is not said.
#[test]
fn verify_unused_says_a_script_once_and_counts_what_runs_it() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-unused").join("chess");
    let mut m = Module::open(&chess).unwrap();
    let key = |n: &str, t| ResKey::new(ResRef::from_str(n).unwrap(), t);
    let main = b"void main() {}\n".to_vec();
    for (n, t) in [
        ("mg_both", ResType::NSS),
        ("mg_both", ResType::NCS),
        ("mg_source", ResType::NSS),
        ("mg_compiled", ResType::NCS),
        ("mg_ai_fight", ResType::NCS),
        ("mg_named", ResType::NCS),
        // The game's spells.2da runs it (Acid Fog's impact script).
        ("nw_s0_acidfog", ResType::NCS),
    ] {
        m.set(key(n, t), main.clone());
    }
    m.set(
        key("mg_caller", ResType::NSS),
        b"void main() { ExecuteScript(\"mg_named\", OBJECT_SELF); }\n".to_vec(),
    );
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    let unused = || {
        let out = crate::mg_on(&root, None)
            .args(["--json", "verify"])
            .arg("--unused")
            .arg(&dir)
            .output()
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let mut ours: Vec<(String, serde_json::Value)> = json["unused"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| {
                let r = u["resource"].as_str().unwrap();
                r.starts_with("mg_") || r.starts_with("nw_s0_acidfog")
            })
            .map(|u| (u["resource"].as_str().unwrap().to_string(), u["files"].clone()))
            .collect();
        ours.sort_by(|a, b| a.0.cmp(&b.0));
        ours
    };
    let s = |v: &str| serde_json::json!(v);
    assert_eq!(
        unused(),
        [
            ("mg_ai_fight.ncs".into(), s("compiled")),
            ("mg_both.nss".into(), s("both")),
            ("mg_caller.nss".into(), s("source")),
            ("mg_compiled.ncs".into(), s("compiled")),
            ("mg_source.nss".into(), s("source")),
        ]
    );
    // As text: a line a script, with what it has.
    let out = crate::mg_on(&root, None).args(["verify", "--unused"]).arg(&dir).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("unused\tmg_both.nss\tsource and compiled\n"), "{text}");
    assert!(text.contains("unused\tmg_compiled.ncs\tcompiled only (no source)\n"), "{text}");
    assert!(text.contains("unused\tmg_source.nss\tsource only (not compiled)\n"), "{text}");
    assert!(!text.contains("mg_both.ncs"), "{text}");

    // Marked as used: in moonglow.toml, made by `mg used`.
    let used = |args: &[&str]| {
        let out = crate::mg().args(["--json", "used"]).arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    let json = used(&["--add", "mg_ai_*", "--add", "mg_compiled"]);
    assert_eq!(json["scripts"], serde_json::json!(["mg_ai_*", "mg_compiled"]));
    let toml = std::fs::read_to_string(dir.join("moonglow.toml")).unwrap();
    assert!(toml.contains("[used]") && toml.contains("mg_ai_*"), "{toml}");
    assert_eq!(
        unused(),
        [
            ("mg_both.nss".into(), s("both")),
            ("mg_caller.nss".into(), s("source")),
            ("mg_source.nss".into(), s("source")),
        ]
    );
    let json = used(&["--remove", "mg_compiled"]);
    assert_eq!(json["scripts"], serde_json::json!(["mg_ai_*"]));
    // The glob rule Verify's leave-outs take (GitHub issue 62): sets and
    // alternatives too, whatever the case.
    used(&["--add", "MG_{both,s[o-p]urce}"]);
    assert_eq!(
        unused(),
        [("mg_caller.nss".into(), s("source")), ("mg_compiled.ncs".into(), s("compiled"))]
    );
    let json = used(&["--remove", "MG_{both,s[o-p]urce}"]);
    assert_eq!(json["scripts"], serde_json::json!(["mg_ai_*"]));
    // Where it is used: by the game's table, or by the project file.
    let refs = |name: &str| {
        let out = crate::mg_on(&root, None)
            .args(["--json", "refs"])
            .arg(&dir)
            .arg(name)
            .output()
            .unwrap();
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    let json = refs("nw_s0_acidfog.nss");
    let at = json["tables"].as_array().unwrap();
    let spell = |t: &serde_json::Value| {
        t["table"] == "spells.2da" && t["at"].as_str().unwrap().ends_with(", ImpactScript")
    };
    assert!(at.iter().any(spell), "{json}");
    assert_eq!(refs("mg_ai_fight.nss")["marked"], "mg_ai_*");
}

/// `mg verify` says what `mg_module::verify::run` finds: Verify is put
/// together there, once, for the command line and the window's Verify
/// Module alike (the review's V20: each had its own copy, and they had
/// drifted). A module with a reference to nothing and an object's row
/// that isn't there: the same missing references and findings, in the
/// same order.
#[test]
fn verify_says_what_verify_run_finds() {
    use mg_module::doctor::{Skip, TalkTables, Timings};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-verify-run");
    let mut m = Module::open(&root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    let area = ResKey::new(ResRef::from_str("chess").unwrap(), ResType::GIT);
    let mut g = m.gff(&area).unwrap().unwrap();
    let mut p = Struct::new(9);
    p.set("Appearance", Value::Dword(60_000));
    p.set("Tag", Value::String(b"BROKEN".to_vec()));
    p.set("OnUsed", Value::resref(ResRef::from_str("mg_nowhere").unwrap()));
    g.root.set("Placeable List", Value::List(vec![p]));
    m.set_gff(area, &g).unwrap();
    let broken = dir.join("broken.mod");
    m.save_as(&ModuleLocation::Archive(broken.clone())).unwrap();

    let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&broken).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let text = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    let said_missing: Vec<[String; 3]> = (json["missing"].as_array().unwrap().iter())
        .map(|x| [text(x, "from"), text(x, "path"), text(x, "target")])
        .collect();
    let said_findings: Vec<[String; 5]> = (json["findings"].as_array().unwrap().iter())
        .map(|x| ["check", "source", "resource", "at", "message"].map(|k| text(x, k)))
        .collect();

    let m = Module::open(&broken).unwrap();
    let gi = mg_resman::GameInstall::new(&root, None, "en");
    let mut rm = mg_testkit::shared_resman(&gi).unwrap();
    m.stack_onto(&mut rm, &gi);
    let base = mg_tlk::Tlk::read(&std::fs::read(gi.talk_table()).unwrap()).unwrap().entries.len();
    let (nothing, unnamed) = (Skip::NONE, |_: &mg_module::palette::PaletteName| String::new());
    let asked = |tlk| mg_module::verify::Verify {
        module: &m,
        compiled: None,
        resman: &rm,
        tlk,
        custom_tlk: None,
        codepage: mg_rules::text_codepage(&rm, mg_core::Language::ENGLISH),
        palette_name: &unnamed,
        skip: &nothing,
        cache: None,
        references: None,
    };
    let mut parts = Vec::new();
    let tlk = TalkTables { base, custom: None };
    let (missing, findings) =
        mg_module::verify::run(asked(tlk), &mut Timings::default(), &mut |part| {
            parts.push(part.to_string());
            true
        })
        .unwrap();
    assert_eq!(parts, ["Looking for what is missing", "Checking the custom content"]);
    let missing: Vec<[String; 3]> = (missing.iter())
        .map(|x| {
            let r = &x.reference;
            [r.from.to_string(), r.path.to_string(), r.target.to_string()]
        })
        .collect();
    let findings: Vec<[String; 5]> = (findings.iter())
        .map(|f| {
            let (check, source) = (f.check.to_string(), f.source.clone());
            [check, source, f.resource.to_string(), f.at.clone(), f.message.clone()]
        })
        .collect();
    assert!(missing.iter().any(|x| x[2] == "mg_nowhere"), "{missing:?}");
    assert!(findings.iter().any(|x| x[0] == "object-row"), "{findings:?}");
    assert_eq!(said_missing, missing);
    assert_eq!(said_findings, findings);
    // Stopped at a part, it finds nothing.
    let stopped = mg_module::verify::run(asked(tlk), &mut Timings::default(), &mut |_| false);
    assert!(stopped.is_none());
}

/// A project's `[fields]` (its names, tips, and hidden fields of the door,
/// placeable, and creature Properties): what it cannot use is a note of
/// Verify's, with its line (a path that is no field's, a row a type does
/// not have, a column that cannot be hidden among them); a field it hides that holds a value is no
/// finding (the owner's ruling 63-1b): the value is the game's, kept.
#[test]
fn verify_notes_what_project_fields_cannot_use_and_not_a_hidden_value() {
    let root = mg_testkit::corpus!();
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let dir = mg_testkit::scratch_dir("mg-verify-project-fields").join("chess");
    let mut m = Module::open(&chess).unwrap();
    // A door blueprint whose hidden Hardness and Will hold values.
    let mut door = mg_gff::Gff::new(*b"UTD ");
    door.root.set("TemplateResRef", Value::ResRef(b"stout_door".to_vec()));
    door.root.set("Hardness", Value::Byte(12));
    door.root.set("Will", Value::Byte(4));
    m.set_gff(ResKey::new(ResRef::from_str("stout_door").unwrap(), ResType::UTD), &door).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    let verify = || {
        let out = crate::mg_on(&root, None).args(["verify", "--json"]).arg(&dir).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    let before = verify();
    std::fs::write(
        dir.join("moonglow.toml"),
        "[fields.door]\n\
         Hardness = { hidden = true }\n\
         Will = { hidden = true, label = \"Spirit\" }\n\
         Fort = { label = \"Armor class\", colour = \"red\" }\n\
         OpenLockDc = { label = \"Lock difficulty\" }\n\
         \"MiscVisuals/Cursor\" = { label = \"Pointer\" }\n\
         \"row:Size\" = { hidden = true }\n\
         \"VarTable/Name\" = { hidden = true }\n\
         [fields.item]\n\
         Cost = { hidden = true }\n",
    )
    .unwrap();
    let json = verify();
    let notes = json["notes"].to_string();
    for note in [
        "moonglow.toml:4: [fields.door] Fort: \\\"colour\\\" is not a key (label, tooltip, hidden)",
        "moonglow.toml:5: [fields.door] OpenLockDc: the field is OpenLockDC",
        "moonglow.toml:6: [fields.door] MiscVisuals/Cursor is not a field that Properties shows \
         for a door",
        "moonglow.toml:7: [fields.door] row:Size is not a row of a door's Properties (its rows: \
         row:Highlight color, row:Text bubble)",
        "moonglow.toml:8: [fields.door] VarTable/Name: this column cannot be hidden (a variable is \
         known by its name). Its label and tooltip apply.",
        "moonglow.toml:9: [fields.item]: the types are door, placeable, creature",
    ] {
        assert!(notes.contains(note), "{note}\n{notes}");
    }
    // The hidden fields that hold values: nothing found of them, the
    // findings as they were without the project's file.
    assert_eq!(json["findings"], before["findings"], "{json}");
    assert!(!json["findings"].to_string().contains("Hardness"), "{json}");
    assert!(!notes.contains("Hardness") && !notes.contains("Spirit"), "{notes}");
}
