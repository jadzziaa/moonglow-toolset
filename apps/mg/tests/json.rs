//! `--json`: every command prints one JSON object on standard output and
//! nothing on standard error (its warnings and summaries go in "notes"); a
//! failure prints {"error": …} and exits with an error. `mg find` and
//! `mg info` answer questions about Neverwinter Chess.

use std::path::Path;

use serde_json::Value;

fn run(root: &Path, user: &Path, args: &[&str]) -> (bool, Value) {
    let (ok, json) = crate::quiet_json_out(crate::mg_on(root, Some(user)).arg("--json").args(args));
    assert!(json.is_object(), "{args:?}: {json}");
    (ok, json)
}

struct JsonCase {
    root: std::path::PathBuf,
    dir: std::path::PathBuf,
    user: std::path::PathBuf,
    chess: std::path::PathBuf,
}

impl JsonCase {
    fn new(name: &str) -> Option<Self> {
        let Some(root) = mg_testkit::nwn_root() else {
            assert!(
                !mg_testkit::corpus_required(),
                "MOONGLOW_REQUIRE_CORPUS is set but no game install was found"
            );
            return None;
        };
        let dir = mg_testkit::scratch_dir(name);
        let user = dir.join("user");
        std::fs::create_dir_all(&user).unwrap();
        let chess = dir.join("chess.mod");
        std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
        Some(Self { root, dir, user, chess })
    }

    fn c(&self) -> &str {
        self.chess.to_str().unwrap()
    }

    fn at(&self, name: &str) -> String {
        self.dir.join(name).to_str().unwrap().to_string()
    }

    fn ok(&self, args: &[&str]) -> Value {
        let (success, json) = run(&self.root, &self.user, args);
        assert!(success, "{args:?}: {json}");
        assert!(json.get("error").is_none(), "{args:?}: {json}");
        json
    }
}

#[test]
fn archive_and_resource_commands_answer_in_json() {
    let _ = mg_testkit::corpus!();
    let g = JsonCase::new("mg-json-archives").unwrap();
    let (c, at, ok) = (g.c(), |n: &str| g.at(n), |a: &[&str]| g.ok(a));

    // Archives and files.
    let ls = ok(&["ls", c]);
    assert!(ls["resources"].as_array().unwrap().len() > 300);
    ok(&["unpack", c, &at("unpacked")]);
    let packed = ok(&["pack", &at("unpacked"), &at("repacked.mod")]);
    assert_eq!(packed["files"], ls["resources"].as_array().unwrap().len());
    let gff = ok(&["gff", &at("unpacked/module.ifo")]);
    assert_eq!(gff["__data_type"], "IFO ");
    ok(&["gff", &at("unpacked/module.ifo"), "-o", &at("module.json")]);
    ok(&["gff", &at("module.json"), "-o", &at("module.ifo")]);

    // The game's resources.
    assert_eq!(ok(&["which", "classes.2da"])["resource"], "classes.2da");
    assert!(ok(&["cat", "classes.2da"])["text"].as_str().unwrap().starts_with("2DA"));
    assert!(ok(&["layers"])["layers"].as_array().unwrap().len() > 3);
    let many = ok(&["cat", "classes.2da", "racialtypes.2da", "--to", &at("many"), "--hak", c]);
    assert_eq!(many["missing"], serde_json::json!([]));
    assert!(ok(&["ls", c, "--sha256"])["resources"][0]["sha256"].is_string());
    assert!(ok(&["model", "info", "plc_a01"])["faces_rendered"].as_u64() > Some(0));
    let table = at("many/classes.2da");
    let set = ok(&["2da-set", &table, "--row", "0", "Label=MgFighter", "--dry-run"]);
    assert_eq!(set["cells"][0]["to"], "MgFighter");
    assert_eq!(ok(&["tlk", "12"])["strings"][0]["text"], "Paladin");

    // Failure.
    let (success, json) = run(&g.root, &g.user, &["which", "nothing_at_all.2da"]);
    assert!(!success);
    assert!(json["error"].as_str().unwrap().contains("not found"));
}

#[test]
fn module_and_model_commands_answer_in_json() {
    let _ = mg_testkit::corpus!();
    let g = JsonCase::new("mg-json-modules").unwrap();
    let (c, at, ok) = (g.c(), |n: &str| g.at(n), |a: &[&str]| g.ok(a));
    ok(&["unpack", c, &at("unpacked")]);

    // Modules.
    assert_eq!(ok(&["verify", c])["errors"], 0);
    assert_eq!(ok(&["roundtrip", c])["differences"], serde_json::json!([]));
    // A model's files (an armoire's: all the game's own, so all written),
    // and not written over unasked.
    let files = ok(&["model-files", "plc_a01", &at("files")]);
    let names: Vec<&str> =
        files["files"].as_array().unwrap().iter().map(|f| f["file"].as_str().unwrap()).collect();
    assert!(names.contains(&"plc_a01.mdl") && names.contains(&"plc_a01.pwk"), "{names:?}");
    assert!(names.iter().all(|n| std::path::Path::new(&at("files")).join(n).is_file()));
    assert_eq!(files["left_out"], 0);
    let listed = ok(&["model-files", "plc_a01", &at("files"), "--dry-run"]);
    assert_eq!(listed["files"], files["files"]);
    ok(&["model-files", "plc_a01", &at("files"), "--force"]);
    let refused = crate::mg_on(&g.root, None)
        .args(["model-files", "plc_a01", &at("files")])
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("--force"));
    // (What it names and the game lacks: the armoire's emitter names a
    // cloud texture the game has none of.)
    let missing = files["missing"].as_array().unwrap();
    assert!(missing.iter().all(|m| !names.contains(&m.as_str().unwrap())), "{missing:?}");
    // A creature's supermodel chain (the ghast's animations come from the
    // ghoul's, the ghoul's from a_ba): the links' models, not their
    // textures, which the engine does not draw (a_ba names belt_g and
    // 36 more the game has no file of).
    let ghast = ok(&["model-files", "c_ghast", &at("ghast"), "--dry-run"]);
    let names: Vec<&str> =
        ghast["files"].as_array().unwrap().iter().map(|f| f["file"].as_str().unwrap()).collect();
    for model in ["c_ghast.mdl", "c_ghoul.mdl", "a_ba.mdl"] {
        assert!(names.contains(&model), "{model}: {names:?}");
    }
    assert!(names.iter().any(|n| n.starts_with("c_ghast.")), "{names:?}");
    assert!(!names.iter().any(|n| n.starts_with("c_ghoul.") && *n != "c_ghoul.mdl"), "{names:?}");
    assert_eq!(ghast["missing"], serde_json::json!([]));
    // A blueprint's: the blueprint itself first, then its row of
    // placeables.2da, a 2DA of that row as it is numbered there.
    let chest = ok(&["model-files", "plc_chest1.utp", &at("chest")]);
    let names: Vec<&str> =
        chest["files"].as_array().unwrap().iter().map(|f| f["file"].as_str().unwrap()).collect();
    assert_eq!(names[0], "plc_chest1.utp", "{names:?}");
    assert!(names[1].starts_with("placeables.2da-row-"), "{names:?}");
    let row = std::fs::read_to_string(std::path::Path::new(&at("chest")).join(names[1])).unwrap();
    assert!(row.starts_with("2DA V2.0") && row.contains("ModelName"), "{row}");
    assert!(names.iter().any(|n| n.ends_with(".mdl")), "{names:?}");
    // A waypoint's: its flag, waypoint.2da's model of its appearance (the
    // module's own blueprint: the game's have no appearance, no flag).
    let utw = serde_json::json!({
        "__data_type": "UTW ",
        "Tag": { "type": "cexostring", "value": "MG_FLAG" },
        "TemplateResRef": { "type": "resref", "value": "mg_flag" },
        "Appearance": { "type": "byte", "value": 3 },
    });
    std::fs::write(at("mg_flag.utw.json"), utw.to_string()).unwrap();
    ok(&["gff", &at("mg_flag.utw.json"), "-o", &at("unpacked/mg_flag.utw")]);
    let module = at("unpacked");
    let flag = ok(&["model-files", "mg_flag.utw", &at("flag"), "--all", "--module", &module]);
    let names: Vec<&str> =
        flag["files"].as_array().unwrap().iter().map(|f| f["file"].as_str().unwrap()).collect();
    assert_eq!(names[0], "mg_flag.utw", "{names:?}");
    assert!(names.contains(&"gi_waypoint03.mdl"), "{names:?}");
    assert!(names[1].starts_with("waypoint.2da-row-"), "{names:?}");
    // An area's: its own .are and .git, its tileset, its tiles' models and
    // walkmeshes, and the models of what is placed in it (the chess
    // pieces, creatures).
    let area = ok(&["model-files", "chess.are", &at("area"), "--module", c]);
    let names: Vec<&str> =
        area["files"].as_array().unwrap().iter().map(|f| f["file"].as_str().unwrap()).collect();
    assert_eq!(names[..2], ["chess.are", "chess.git"], "{names:?}");
    assert!(names.iter().any(|n| n.ends_with(".set")), "{names:?}");
    assert!(names.iter().any(|n| n.ends_with(".wok")), "{names:?}");
    assert!(names.iter().filter(|n| n.ends_with(".mdl")).count() > 5, "{names:?}");
    let map = ok(&["minimap", c, "chess", &at("map.png")]);
    assert!(map["width"].as_u64().unwrap() > 0);
    let set = ok(&["cat", "tcn01.set"])["text"].as_str().unwrap().to_string();
    std::fs::write(g.dir.join("tcn01.set"), set).unwrap();
    let pal = ok(&["tileset-palette", &at("tcn01.set")]);
    assert!(pal["groups"].as_u64().unwrap() > 10 && g.dir.join("tcn01palstd.itp").is_file());
}

#[test]
fn editing_and_plugin_commands_answer_in_json() {
    let _ = mg_testkit::corpus!();
    let g = JsonCase::new("mg-json-editing").unwrap();
    let (c, at, ok) = (g.c(), |n: &str| g.at(n), |a: &[&str]| g.ok(a));
    // Plugins: the plugin host's own fixture, listed, checked, run and
    // its checks counted.
    let plugins = concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/mg-plugin/tests/fixtures");
    let plugin = format!("{plugins}/tag-conventions");
    assert!(ok(&["plugin", "list", plugins])["plugins"].as_array().unwrap().len() >= 4);
    assert_eq!(ok(&["plugin", "check", &plugin])["plugins"][0]["faults"], serde_json::json!([]));
    ok(&["plugin", "run", c, &plugin, "fix-tags", "--dry-run"]);
    assert_eq!(ok(&["verify", c, "--plugins", &plugin])["errors"], 0);
    let packed = ok(&["plugin", "pack", &plugin, "-o", &at("tags.zip")]);
    assert_eq!(packed["id"], "example.tag-conventions");
    let installed = ok(&["plugin", "install", &at("tags.zip"), &at("plugins")]);
    assert_eq!(installed["replaced"], Value::Null);
    ok(&["plugin", "remove", "example.tag-conventions", &at("plugins")]);
    let checks = ok(&["checks"]);
    assert!(checks["checks"].as_array().unwrap().iter().any(|c| c["id"] == "set-model"));
    assert!(ok(&["haks", c])["haks"].as_array().unwrap().is_empty());
    let exported = ok(&["export", c, "pawn_w.utc", "-o", &at("pawn.erf")]);
    assert!(exported["resources"].as_array().unwrap().iter().any(|r| r == "pawn_w.utc"));
    assert_eq!(exported["stamp"]["moonglow"], env!("CARGO_PKG_VERSION"));
    assert_eq!(exported["stamp"]["module"], "Neverwinter Chess");
    let compiled = ok(&["compile", c, "--uncompiled"]);
    assert_eq!(compiled["failed"], 0);
    let refs = ok(&["refs", c, "pawn_w.utc"]);
    assert!(refs["uses"].is_array() && refs["script_strings"].is_array());
    let renamed = ok(&["rename", c, "pawn_w.utc", "pawn_white"]);
    assert_eq!(renamed["to"], "pawn_white");
    let dialogs = ok(&["find", c, "--type", "utc", "--blueprints"]);
    assert!(!dialogs["found"].as_array().unwrap().is_empty());
    let info = ok(&["info", c]);
    assert_eq!(info["name"], "Neverwinter Chess");
    let dlg = info["resources"]["dlg"].as_u64().unwrap();
    assert!(dlg > 0);
    let m = mg_module::Module::open(&g.chess).unwrap();
    let conversation = m.keys_of(mg_core::ResType::DLG).next().unwrap().resref.to_string();
    ok(&["dialog-export", c, &format!("{conversation}.dlg"), &at("talk.ink")]);
    let imported = ok(&["dialog-import", c, &at("talk.ink"), "--name", "mg_talk"]);
    assert_eq!(imported["conversation"], "mg_talk.dlg");
    let replaced = ok(&["replace", c, "Pawn", "Footman", "--dry-run"]);
    assert!(replaced["times"].as_u64().unwrap() > 0);
    let set = ok(&["set", c, "module.ifo", "Mod_Tag=CHESS", "--dry-run"]);
    assert_eq!(set["command"]["edits"][0]["field"], "/Mod_Tag");
    std::fs::write(at("edits.json"), set["command"].to_string()).unwrap();
    assert_eq!(
        ok(&["apply", c, &at("edits.json")])["resources"],
        serde_json::json!(["module.ifo"])
    );
    assert!(ok(&["update-instances", c])["updated"].is_number());
    // (Chess has no project file: nothing baked, and why, as JSON.)
    let (baked, json) =
        run(&g.root, &g.user, &["bake-walkmesh", c, "--area", "chess", "--object", "0"]);
    assert!(!baked && json["error"].as_str().unwrap().contains("[bake]"), "{json}");
    let init = ok(&["init", c, &at("project")]);
    assert_eq!(init["target"], "default");
    let built = ok(&["build", &at("project"), "-o", &at("built.mod")]);
    assert_eq!(built["compiled"]["failed"], 0);
    let imported = ok(&["import", c, &at("pawn.erf")]);
    assert_eq!(imported["stamp"], exported["stamp"], "the stamp reads back");
    let hak = g.dir.join("mg_json.hak");
    std::fs::write(&hak, mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap()).unwrap();
    assert_eq!(ok(&["attach", c, hak.to_str().unwrap()])["haks"][0], "mg_json");
}

#[test]
fn nui_and_nwsync_commands_answer_in_json() {
    let _ = mg_testkit::corpus!();
    let g = JsonCase::new("mg-json-nwsync").unwrap();
    let (c, at, ok) = (g.c(), |n: &str| g.at(n), |a: &[&str]| g.ok(a));
    // A NUI window: added, checked, its scripts written.
    assert_eq!(ok(&["nui", "new", c, "mg_window"])["saved"], true);
    assert_eq!(ok(&["nui", "validate", c, "mg_window"])["errors"], 0);
    let generated = ok(&["nui", "generate", c, "mg_window"]);
    assert!(generated["resources"].as_array().unwrap().iter().any(|r| r == "mg_window_e.ncs"));
    let synced = ok(&["nwsync", c, &at("repo"), "--with-module"]);
    assert_eq!(synced["sha1"].as_str().unwrap().len(), 40);
    assert!(synced["files"].as_u64().unwrap() > 100);
    // Nothing unused in it: nothing to prune.
    let pruned = ok(&["nwsync-prune", &at("repo"), "--dry-run"]);
    assert_eq!(
        (pruned["manifests"].as_u64(), pruned["removed"].as_array().map(Vec::len)),
        (Some(1), Some(0))
    );
    assert_eq!(pruned["problems"], serde_json::json!([]));
    // Read back from a server of this computer's, into a cache of the
    // test's: its progress kept off the JSON.
    let (url, _, _) = crate::nwsync_read::serve(g.dir.join("repo"));
    let pulled = ok(&["nwsync-pull", "--source", &url, "--cache", &at("nwsync-cache")]);
    assert_eq!(
        (pulled["manifest"].clone(), pulled["left"].as_u64()),
        (synced["sha1"].clone(), Some(0))
    );
    let status = ok(&["nwsync-status", "--source", &url, "--cache", &at("nwsync-cache")]);
    assert_eq!(status["survey"]["missing"], 0);
    let cleaned = ok(&["nwsync-cache-prune", "--cache", &at("nwsync-cache"), "--dry-run"]);
    assert_eq!(
        (cleaned["dry_run"].as_bool(), cleaned["data_files"].as_u64()),
        (Some(true), Some(0))
    );
    // Uploaded by a stand-in command (nothing goes anywhere but this
    // folder): each part in turn, in the repository's folder, its output
    // kept off the JSON.
    let order = g.dir.join("order.txt");
    let _ = std::fs::remove_file(&order);
    let stand_in = format!("echo {{part}}>> {}", mg_module::nwsync::shell_quoted(&order));
    let sent = || -> Vec<String> {
        let text = std::fs::read_to_string(&order).unwrap_or_default();
        text.lines().map(|l| l.trim().to_string()).collect()
    };
    let synced = ok(&["nwsync", c, &at("repo"), "--with-module", "--upload", &stand_in]);
    assert_eq!(synced["uploaded"], serde_json::json!(["data", "manifests", "latest"]));
    assert_eq!(sent(), ["data", "manifests", "latest"]);
    let pruned = ok(&["nwsync-prune", &at("repo"), "--upload", &stand_in]);
    assert_eq!(pruned["uploaded"], serde_json::json!(["manifests", "data"]));
    assert_eq!(sent()[3..], ["manifests", "data"]);
    // A part that fails: what came after it isn't sent, and mg fails.
    let (success, json) =
        run(&g.root, &g.user, &["nwsync", c, &at("repo"), "--with-module", "--upload", "exit 3"]);
    assert!(!success);
    let error = json["error"].as_str().unwrap();
    assert!(error.contains("failed sending data") && error.contains("nothing was sent"), "{error}");
    // No command given, and the module's project names none.
    let (success, json) = run(&g.root, &g.user, &["nwsync", c, &at("repo"), "--upload"]);
    assert!(!success && json["error"].as_str().unwrap().contains("no upload command"));
}

#[test]
fn find_and_info() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-find");
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let c = chess.to_str().unwrap();
    let find = |args: &[&str]| -> Vec<Value> {
        let mut all = vec!["find", c];
        all.extend_from_slice(args);
        let (ok, json) = run(&root, &dir, &all);
        assert!(ok, "{json}");
        json["found"].as_array().unwrap().clone()
    };
    // A type that is no blueprint's is refused, as `mg search` refuses
    // one that is no object's.
    let (ok, refused) = run(&root, &dir, &["find", c, "--type", "nss"]);
    let why = refused["error"].as_str().unwrap_or_default();
    assert!(!ok && why.contains("nss: not a blueprint type"), "{refused}");
    // The pawn blueprints, by name.
    let pawns = find(&["--type", ".utc", "--name", "pawn"]);
    let resrefs: Vec<&str> = pawns.iter().map(|f| f["resref"].as_str().unwrap()).collect();
    assert_eq!(resrefs, ["pawn_b", "pawn_w"]);
    assert!(pawns.iter().all(|f| f["kind"] == "blueprint"));
    // What's placed in the area, where.
    let placed = find(&["--placed", "--area", "chess"]);
    let master = placed.iter().find(|f| f["tag"] == "gamemaster").unwrap();
    assert_eq!((master["type"].as_str(), master["area"].as_str()), (Some("utc"), Some("chess")));
    assert_eq!(master["position"].as_array().unwrap().len(), 3);
    // By a field's value, with a wildcard tag.
    let white = find(&["--blueprints", "--tag", "*_w", "--where", "Appearance_Type"]);
    assert_eq!(white.len(), 6, "{white:?}");
    assert!(find(&["--tag", "no_such_tag"]).is_empty());
}

/// `mg --json gff` prints the GFF's JSON and nothing else: what there is
/// to say of the module it was read with (here, that the `.mod` has its
/// module folder beside it) goes to standard error, not among the GFF's
/// fields as `"notes"`, and what was printed reads back as the GFF.
#[test]
fn a_gff_s_json_has_no_notes_among_its_fields() {
    use mg_gff::{Gff, Value as Field};
    let dir = mg_testkit::scratch_dir("mg-gff-notes");
    let mut m = mg_module::Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let castle = dir.join("castle.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(castle.clone())).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(dir.join("castle"))).unwrap();
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", Field::String(b"guard".to_vec()));
    let file = dir.join("guard.utc");
    std::fs::write(&file, guard.to_bytes().unwrap()).unwrap();
    let (f, c) = (file.to_str().unwrap(), castle.to_str().unwrap());

    for json in [&["--json"][..], &[][..]] {
        let out = crate::mg_alone().args(json).args(["gff", f, "--module", c]).output().unwrap();
        assert!(out.status.success(), "{json:?}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.contains("has its module folder beside it"), "{json:?}: {said}");
        let printed: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(printed.get("notes").is_none(), "{json:?}: {printed}");
        // It reads back, with `mg gff` and as the GFF it was.
        let written = dir.join("guard.json");
        std::fs::write(&written, &out.stdout).unwrap();
        let back = dir.join("back.utc");
        let args = ["gff", written.to_str().unwrap(), "-o", back.to_str().unwrap()];
        let made = crate::mg_alone().args(args).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        assert_eq!(Gff::read(&std::fs::read(&back).unwrap()).unwrap(), guard);
    }
    // A report still carries them.
    let (ok, info) = crate::json_out(crate::mg_alone().args(["--json", "info", c]));
    assert!(ok && info["notes"][0].as_str().unwrap().contains("module folder beside it"), "{info}");
}

/// `mg gff` writes its JSON in neverwinter.nim's notation, as `nwn_gff -p`
/// does: floats as Nim spells them (2.5e-7 and 1.5e16 as FLOATs, single
/// precision, are `0.0000002499999993688107` and `15000000408846336.0`, where
/// serde wrote `2.499999993688107e-7` and `1.5000000408846336e16`), the
/// same values (the review's Z4, the owner's call). `--json` gives the
/// value itself.
#[test]
fn mg_gff_writes_json_in_neverwinter_nim_s_notation() {
    use mg_gff::{Gff, Value as Field};
    let dir = mg_testkit::scratch_dir("mg-gff-notation");
    let mut g = Gff::new(*b"UTP ");
    g.root.set("Small", Field::Float(2.5e-7));
    g.root.set("Large", Field::Float(1.5e16));
    g.root.set("Tag", Field::String(b"a\x01b".to_vec()));
    let file = dir.join("thing.utp");
    std::fs::write(&file, g.to_bytes().unwrap()).unwrap();
    let f = file.to_str().unwrap();
    let out = crate::mg_alone().args(["gff", f]).output().unwrap();
    assert!(out.status.success());
    let printed = String::from_utf8(out.stdout).unwrap();
    let file_out = dir.join("thing.json");
    let wrote = crate::mg_alone().args(["gff", f, "-o", file_out.to_str().unwrap()]).output();
    assert!(wrote.unwrap().status.success());
    let written = std::fs::read_to_string(&file_out).unwrap();
    assert_eq!(written, printed, "the file and the print alike");
    for spelled in ["0.0000002499999993688107", "15000000408846336.0"] {
        assert!(written.contains(spelled), "{spelled} in {written}");
    }
    assert!(!written.contains("e-7") && !written.contains("e16"), "{written}");
    // As nwn_gff writes it, where it is installed (its field order aside:
    // compared as values, and its floats' spelling).
    if let Some(nwn_gff) = mg_testkit::nwn_tool("nwn_gff") {
        let theirs = std::process::Command::new(nwn_gff)
            .args(["-i", f, "-k", "json", "-p"])
            .output()
            .unwrap();
        if theirs.status.success() {
            let theirs = String::from_utf8_lossy(&theirs.stdout).into_owned();
            for spelled in ["0.0000002499999993688107", "15000000408846336.0"] {
                assert!(theirs.contains(spelled), "nwn_gff: {spelled} in {theirs}");
            }
            let (a, b): (Value, Value) =
                (serde_json::from_str(&theirs).unwrap(), serde_json::from_str(&written).unwrap());
            assert_eq!(a, b);
        }
    } else {
        eprintln!("nwn_gff not found: its spelling is not compared");
    }
    // --json: the value.
    let (ok, value) = crate::json_out(crate::mg_alone().args(["--json", "gff", f]));
    assert!(ok && value["Small"]["value"].as_f64() == Some(2.5e-7f32 as f64), "{value}");
}

/// `mg tlk-import --json` says `saved` when the table was written, not
/// whenever it was not a dry run: a table's own export changes no line,
/// and a pipeline that commits or signs what was saved has nothing to.
#[test]
fn tlk_import_says_whether_the_table_was_written() {
    let dir = mg_testkit::scratch_dir("mg-tlk-import-saved");
    let at = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let (table, lines) = (at("words.tlk"), at("words.json"));
    let mut tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
    tlk.entries.push(mg_tlk::TlkEntry::text("Hello"));
    std::fs::write(&table, tlk.to_bytes().unwrap()).unwrap();
    let mg = |args: &[&str]| crate::quiet_json_out(crate::mg_alone().arg("--json").args(args));
    assert!(mg(&["tlk-export", &table, &lines]).0);
    let written = || std::fs::metadata(&table).unwrap().modified().unwrap();
    let before = (std::fs::read(&table).unwrap(), written());
    let (ok, r) = mg(&["tlk-import", &table, &lines]);
    assert!(ok && r["changed"] == 0 && r["added"] == 0, "{r}");
    assert_eq!(r["saved"], false, "{r}");
    assert_eq!((std::fs::read(&table).unwrap(), written()), before, "not written again");
    // A line changed: saved, but for a dry run.
    let changed = std::fs::read_to_string(&lines).unwrap().replace("Hello", "Hello there");
    std::fs::write(&lines, changed).unwrap();
    let (ok, r) = mg(&["tlk-import", &table, &lines, "--dry-run"]);
    assert!(ok && r["changed"] == 1 && r["saved"] == false, "{r}");
    let (ok, r) = mg(&["tlk-import", &table, &lines]);
    assert!(ok && r["changed"] == 1 && r["saved"] == true, "{r}");
    // A table the import makes is saved, lines or none.
    let (ok, r) = mg(&["tlk-import", &at("new.tlk"), &lines]);
    assert!(ok && r["saved"] == true && dir.join("new.tlk").is_file(), "{r}");
}
