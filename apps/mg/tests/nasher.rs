//! `mg init` and `mg build`: a shipped module put into a nasher project and
//! built from it gives the module's resources back, scripts compiled.

use mg_core::ResType;
use mg_module::Module;
use mg_resman::ResKey;

#[test]
fn init_then_build_gives_the_module_back() {
    let root = mg_testkit::corpus!();
    let module = root.join("data/mod/Neverwinter Chess.mod");
    if !module.is_file() {
        eprintln!("skipped: {} not found", module.display());
        return;
    }
    let dir = mg_testkit::scratch_dir("mg-nasher");
    let project = dir.join("chess");
    let run = |args: &[&str]| {
        let out = crate::mg().args(args).output().unwrap();
        assert!(out.status.success(), "mg {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    run(&["init", module.to_str().unwrap(), project.to_str().unwrap()]);
    assert!(project.join("nasher.cfg").is_file());
    // Lowercase names, as nasher's unpack writes them (the module has Module.ifo).
    assert!(project.join("src/module.ifo.json").is_file());
    assert!(project.join("src/bishop_b.utc.json").is_file());
    let out = dir.join("built.mod");
    run(&[
        "--root",
        root.to_str().unwrap(),
        "--no-user-dir",
        "build",
        project.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
    ]);
    let original = Module::open(&module).unwrap();
    let built = Module::open(&out).unwrap();
    // A compiled script without its source (this module has one) is kept
    // in the project as it is, and packed so.
    let orphans: Vec<ResKey> = (original.keys_of(ResType::NCS))
        .filter(|k| !original.contains(&ResKey::new(k.resref, ResType::NSS)))
        .copied()
        .collect();
    assert!(!orphans.is_empty());
    for k in &orphans {
        let file = project.join(format!("src/{}", k.to_string().to_ascii_lowercase()));
        assert!(file.is_file(), "{} kept", file.display());
        assert_eq!(built.get(k), original.get(k), "{k} packed as it was");
    }
    let mut want: Vec<_> = original.keys().copied().collect();
    let mut have: Vec<_> = built.keys().copied().collect();
    want.sort();
    have.sort();
    assert_eq!(have, want, "the built module has the original's resources, scripts compiled");
    // --ndb: each compiled script's debug file is packed with it.
    let debug = dir.join("debug.mod");
    let (r, p, d) = (root.to_str().unwrap(), project.to_str().unwrap(), debug.to_str().unwrap());
    run(&["--root", r, "--no-user-dir", "build", p, "-o", d, "--ndb"]);
    let with = Module::open(&debug).unwrap();
    let count = |m: &Module, t| m.keys_of(t).count();
    assert_eq!(count(&built, ResType::NDB), 0);
    assert!(count(&with, ResType::NDB) > 10);
    // (Each script compiled; the one kept without its source has none.)
    assert_eq!(count(&with, ResType::NDB), count(&with, ResType::NCS) - orphans.len());
}

/// `mg build --target` of a target that packs a talk table: the table made
/// of its `<name>.tlk.json` as nasher has nwn_tlk make it, byte for byte.
#[test]
fn a_talk_tables_target_builds_as_nasher_builds_it() {
    let project = mg_testkit::scratch_dir("mg-nasher-tlk");
    std::fs::create_dir_all(project.join("src/tlk")).unwrap();
    std::fs::write(
        project.join("nasher.cfg"),
        "[package]\n  [package.rules]\n  \"*\" = \"src\"\n\n[target]\nname = \"default\"\n\
         file = \"m.mod\"\n  [target.sources]\n  include = \"src/**/*.{nss,json}\"\n  \
         exclude = \"**/*.tlk.json\"\n\n[target]\nname = \"tlk\"\nfile = \"tlk/mytlk.tlk\"\n  \
         [target.sources]\n  include = \"src/tlk/*.json\"\n",
    )
    .unwrap();
    let json = project.join("src/tlk/mytlk.tlk.json");
    std::fs::write(
        &json,
        r#"{"language":0,"entries":[{"id":0,"text":"Señor"},{"id":3,"text":"","sound":"vs_x"},{"id":4,"text":"a","soundLen":1.25}]}"#,
    )
    .unwrap();
    let p = project.to_str().unwrap();
    let out = crate::mg().args(["--json", "build", p, "--target", "tlk"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let said: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(said["lines"], 5, "{said}");
    let ours = std::fs::read(project.join("tlk/mytlk.tlk")).unwrap();
    // As nwn_tlk makes it (nasher packs what it makes).
    let tool = mg_testkit::oracle_tool!("nwn_tlk");
    let theirs = project.join("theirs.tlk");
    let made = std::process::Command::new(tool)
        .args(["-i", json.to_str().unwrap(), "-o", theirs.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    assert_eq!(ours, std::fs::read(&theirs).unwrap());
    // A target with no table of its name among its sources says so.
    std::fs::rename(&json, project.join("src/tlk/other.tlk.json")).unwrap();
    let out = crate::mg().args(["build", p, "--target", "tlk"]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no mytlk.tlk.json"));
}

/// `mg verify` on a project, whose tree holds its scripts as sources
/// alone (their compiled scripts are build output): a source that
/// compiles satisfies what names it, as the window compiles them as it
/// opens a project; one that doesn't is said not compiled, an error.
#[test]
fn verify_takes_a_project_s_sources_that_compile() {
    let root = mg_testkit::corpus!();
    let module = root.join("data/mod/Neverwinter Chess.mod");
    if !module.is_file() {
        eprintln!("skipped: {} not found", module.display());
        return;
    }
    let dir = mg_testkit::scratch_dir("mg-nasher-verify");
    let project = dir.join("chess");
    let out = crate::mg().arg("init").arg(&module).arg(&project).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let verify = || -> serde_json::Value {
        let out = crate::mg_on(&root, None)
            .args(["--json", "verify"])
            .arg(&project)
            .env("MOONGLOW_DATA_DIR", dir.join("data"))
            .output()
            .unwrap();
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let uncompiled = |v: &serde_json::Value| -> Vec<String> {
        let missing = v["missing"].as_array().unwrap();
        let mut out: Vec<String> = missing
            .iter()
            .filter(|m| m["uncompiled"] == true)
            .map(|m| m["target"].as_str().unwrap().to_string())
            .collect();
        out.dedup();
        out
    };
    // The project holds sources alone, which its scripts name.
    let m = Module::open(&project).unwrap();
    let named = mg_module::verify::module_references(&m)
        .into_iter()
        .filter(|r| r.kind == mg_module::refs::RefKind::Script)
        .map(|r| r.target)
        .find(|t| m.contains(&ResKey::new(*t, ResType::NSS)))
        .expect("a script named and kept as its source");
    assert!(!m.contains(&ResKey::new(named, ResType::NCS)), "the tree holds no compiled script");
    assert_eq!(uncompiled(&verify()), Vec::<String>::new());
    // One that doesn't compile: said not compiled.
    std::fs::write(project.join(format!("src/{named}.nss")), "void main() { nonsense }\n").unwrap();
    assert_eq!(uncompiled(&verify()), [named.to_string()]);
}

/// A build that fails says its notes too, with `--json` or without: a hak
/// the machine lacks is often why the scripts that include from it do not
/// compile, and the one line that said so was dropped.
#[test]
fn a_build_that_fails_says_its_notes() {
    use mg_module::ModuleLocation;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-build-fails");
    let mut m = Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &["tdod_core".into()]));
    m.set_info(&info).unwrap();
    let source = b"#include \"core_inc\"\nvoid main() { Core(); }\n".to_vec();
    m.set(ResKey::parse("uses_core", ResType::NSS).unwrap(), source);
    let project = dir.join("project");
    m.save_as(&ModuleLocation::Project { root: project.clone(), target: "default".into() })
        .unwrap();
    let built = dir.join("built.mod");
    let build = |json: &[&str]| {
        let user = dir.join("user");
        std::fs::create_dir_all(&user).unwrap();
        crate::mg_on(&root, Some(&user))
            .args(json)
            .args(["build", project.to_str().unwrap(), "-o", built.to_str().unwrap()])
            .env("MOONGLOW_DATA_DIR", dir.join("data"))
            .output()
            .unwrap()
    };
    let out = build(&[]);
    let (printed, said) =
        (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(!out.status.success() && !built.exists(), "{printed}{said}");
    assert!(printed.contains("uses_core"), "the compiler's message: {printed}");
    assert!(said.contains("warning: hak tdod_core not found"), "{said}");
    assert!(said.trim_end().ends_with("mg: 1 of 1 scripts failed to compile"), "{said}");
    let out = build(&["--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(!out.status.success() && json["packed"].is_null(), "{json}");
    assert_eq!(json["compiled"]["failed"], 1, "{json}");
    assert!(json["notes"].to_string().contains("hak tdod_core not found"), "{json}");
}

/// `mg build --no-compile` (after ALFA's fork): the sources packed as they
/// are, with no game install, the compiled scripts the project keeps among
/// them packed too, and a warning that counts the scripts without one.
#[test]
fn a_build_without_compiling_packs_the_sources() {
    use mg_module::ModuleLocation;
    let dir = mg_testkit::scratch_dir("mg-build-no-compile");
    let mut m = Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    m.set(key("bare", ResType::NSS), b"void main() {}\n".to_vec());
    m.set(key("both", ResType::NSS), b"void main() {}\n".to_vec());
    m.set(key("both", ResType::NCS), b"NCS V1.0 both".to_vec());
    m.set(key("orphan", ResType::NCS), b"NCS V1.0 orphan".to_vec());
    let model = b"newmodel kid\nsetsupermodel kid base\nbeginmodelgeom kid\nendmodelgeom kid\ndonemodel kid\n";
    m.set(key("kid", ResType::MDL), model.to_vec());
    let project = dir.join("project");
    m.save_as(&ModuleLocation::Project { root: project.clone(), target: "default".into() })
        .unwrap();
    // Models asked compiled go in as text: nothing is compiled.
    std::fs::write(project.join("moonglow.toml"), "[pack]\ncompile_models = true\n").unwrap();
    // (A project's tree keeps a compiled script beside its source only
    // where the builder put it: the save leaves it out as build output.)
    std::fs::write(project.join("src/both.ncs"), b"NCS V1.0 both").unwrap();
    // Older nasher trees keep extra digits and signed zero. A build reads
    // both without rewriting the source or changing the packed zero.
    let legacy = project.join("src/old.uti.json");
    let text = r#"{"__data_type":"UTI ","X":{"type":"float","value":95.97790000000001},
                   "Y":{"type":"double","value":-0.0}}"#;
    std::fs::write(&legacy, text).unwrap();
    let built = dir.join("built.mod");
    let build = |json: &[&str]| {
        crate::mg()
            .args(["--root", dir.join("no-game").to_str().unwrap(), "--no-user-dir"])
            .args(json)
            .args(["build", project.to_str().unwrap(), "-o", built.to_str().unwrap()])
            .arg("--no-compile")
            .output()
            .unwrap()
    };
    let out = build(&[]);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    let warning = "warning: 1 scripts go in without a compiled script (--no-compile)";
    assert_eq!(said.matches(warning).count(), 1, "said once: {said}");
    let packed = Module::open(&built).unwrap();
    let mut have: Vec<String> = packed.keys().map(|k| k.to_string()).collect();
    have.sort();
    assert!(!packed.contains(&key("bare", ResType::NCS)), "{have:?}");
    for (name, t) in [("bare", ResType::NSS), ("both", ResType::NSS)] {
        assert_eq!(packed.get(&key(name, t)), m.get(&key(name, t)), "{name}: {have:?}");
    }
    assert_eq!(packed.get(&key("kid", ResType::MDL)), Some(&model[..]), "{have:?}");
    let old = packed.gff(&key("old", ResType::UTI)).unwrap().unwrap();
    assert_eq!(old.root.float("X"), Some(95.9779));
    assert_eq!(old.root.get("Y"), Some(&mg_gff::Value::Double(-0.0)));
    assert_eq!(std::fs::read_to_string(legacy).unwrap(), text);
    for name in ["both", "orphan"] {
        let k = key(name, ResType::NCS);
        assert_eq!(packed.get(&k), m.get(&k), "{name}'s compiled script kept: {have:?}");
    }
    let out = build(&["--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(json["compiled"].is_null(), "{json}");
    assert_eq!(json["scripts_without_compiled"], 1, "{json}");
    assert_eq!(json["compiled_scripts_kept"], 2, "{json}");
    // It doesn't go with the options of compiling.
    let out = crate::mg()
        .args(["build", project.to_str().unwrap(), "--no-compile", "--ndb"])
        .output()
        .unwrap();
    assert!(!out.status.success());
}

/// `mg update-project` (after ALFA's fork): a module saved in Aurora taken
/// back into its project. With `--base` (the module as packed), a script
/// edited in the project since is kept and only what the editor changed
/// is taken; the editor's compiled scripts never are.
#[test]
fn a_module_saved_in_aurora_updates_its_project() {
    use mg_module::ModuleLocation;
    let dir = mg_testkit::scratch_dir("mg-update-project");
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    let mut m = Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.set(key("on_load", ResType::NSS), b"void main() {}\n".to_vec());
    let (project, base, saved) = (dir.join("project"), dir.join("base.mod"), dir.join("saved.mod"));
    m.clone().save_as(&ModuleLocation::Archive(base.clone())).unwrap();
    m.clone()
        .save_as(&ModuleLocation::Project { root: project.clone(), target: "default".into() })
        .unwrap();
    let edited = b"void main() { /* project */ }\n";
    std::fs::write(project.join("src/on_load.nss"), edited).unwrap();
    m.set(key("added", ResType::NSS), b"void main() {}\n".to_vec());
    m.set(key("added", ResType::NCS), b"NCS V1.0".to_vec());
    m.save_as(&ModuleLocation::Archive(saved.clone())).unwrap();
    let path = |p: &std::path::Path| p.to_str().unwrap().to_string();
    let out = crate::mg()
        .args(["--json", "update-project", &path(&saved), &path(&project), "--base", &path(&base)])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["taken"], 1, "{json}");
    assert!(json["written"].to_string().contains("added.nss"), "{json}");
    assert!(project.join("src/added.nss").is_file());
    assert!(!project.join("src/added.ncs").exists());
    assert_eq!(std::fs::read(project.join("src/on_load.nss")).unwrap(), edited);
}

/// `mg update-project HAK` (GitHub issue 60): with no folder it follows
/// the hak's `[haks]` link in the project file around the current folder,
/// and needs no `--target`: the target is the one that packs the hak. A
/// hak no project links is an error that says what to give.
#[test]
fn a_hak_saved_elsewhere_updates_its_linked_source() {
    use mg_module::hak_edit::{Hak, Source, key_for};
    let dir = mg_testkit::scratch_dir("mg-update-project-hak");
    let source = dir.join("source");
    std::fs::create_dir_all(source.join("hak")).unwrap();
    std::fs::write(
        source.join("nasher.cfg"),
        "[package]\n  [package.rules]\n  \"*\" = \"src\"\n\n\
         [target]\nname = \"default\"\nfile = \"m.mod\"\n  [target.sources]\n  include = \"src/**/*\"\n\n\
         [target]\nname = \"cep\"\nfile = \"cep_custom.hak\"\n  [target.sources]\n  \
         include = \"hak/**/*\"\n  [target.rules]\n  \"*\" = \"hak\"\n",
    )
    .unwrap();
    std::fs::write(source.join("hak/a.2da"), "a packed").unwrap();
    std::fs::write(dir.join("moonglow.toml"), "[haks]\ncep_custom = \"source\"\n").unwrap();
    let saved = dir.join("cep_custom.hak");
    let mut hak = Hak::new();
    let bytes = |t: &str| Source::Bytes(std::sync::Arc::from(t.as_bytes()));
    hak.add_sources(vec![
        (key_for("a.2da").unwrap(), bytes("a edited")),
        (key_for("b.2da").unwrap(), bytes("b new")),
    ])
    .unwrap();
    hak.save(Some(&saved)).unwrap();
    // (From a folder inside the project.)
    let inside = dir.join("source/hak");
    let out = crate::mg()
        .current_dir(&inside)
        .args(["--json", "update-project", saved.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["target"], "cep", "{json}");
    assert_eq!(json["taken"], 2, "{json}");
    assert_eq!(std::fs::read_to_string(source.join("hak/a.2da")).unwrap(), "a edited");
    assert_eq!(std::fs::read_to_string(source.join("hak/b.2da")).unwrap(), "b new");
    // A folder given, with no --target: the target that packs the hak.
    let out = crate::mg()
        .args(["--json", "update-project", saved.to_str().unwrap(), source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    // No link: said.
    let other = dir.join("other.hak");
    std::fs::copy(&saved, &other).unwrap();
    let out = crate::mg()
        .current_dir(&inside)
        .args(["update-project", other.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("links no source to other.hak ([haks])"), "{said}");
}
