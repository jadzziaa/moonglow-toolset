//! nasher source trees: every shipped module unpacked by nasher 1.2.3 must
//! give, file for file, the text Moonglow writes for the same resources, and
//! Moonglow must read each file back to a resource it writes as the same
//! text (so an untouched tree saves without changes). Opened as a project,
//! edited and saved, a tree must be what nasher unpacks from the edited
//! module, with its GFF files kept as JSON or as NWNT (`gffFormat = nwnt`,
//! WilliamDraco's `nwn_nwnt`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use mg_core::{ResRef, ResType};
use mg_erf::Erf;
use mg_gff::Gff;
use mg_gff::Value;
use mg_module::nasher::Conversion;
use mg_module::{Module, ModuleLocation};
use mg_resman::ResKey;
use mg_testkit::{Shared, bundled_modules, corpus, nwn_tool, oracle_tool, scratch_dir, sweep};
use rayon::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    LegacyJson,
    Nwnt,
}

/// Ordinary runs can still check older projects. Require the reference
/// release for the full corpus or when missing oracles must fail the run.
fn json_oracle() -> Option<(PathBuf, Format)> {
    let required = mg_testkit::full_corpus() || mg_testkit::corpus_required();
    let Some(nasher) = nwn_tool("nasher").filter(|_| nwn_tool("nwn_gff").is_some()) else {
        let why = "GFF JSON tests need nasher 1.2.3 and nwn_gff (set NWN_TOOLS_BIN)";
        assert!(!required, "{why}");
        eprintln!("skipped: {why}");
        return None;
    };
    let out = Command::new(&nasher).arg("--version").output().unwrap();
    assert!(out.status.success(), "{} --version failed", nasher.display());
    let version = std::str::from_utf8(&out.stdout).unwrap().trim();
    if version == "nasher 1.2.3" {
        return Some((nasher, Format::Json));
    }
    let legacy =
        matches!(version, "nasher 1.1.3" | "nasher 1.2.0" | "nasher 1.2.1" | "nasher 1.2.2");
    assert!(!required && legacy, "expected nasher 1.2.3, found {version} (set NWN_TOOLS_BIN)");
    eprintln!("{version}: checking older project compatibility, not exact JSON spelling");
    Some((nasher, Format::LegacyJson))
}

/// Unpacks `module` into the project at `dir` with nasher (made with its
/// default rules, everything into `src`, if there is none), removing the
/// sources of resources the module doesn't have. With `nwnt`, the project
/// keeps its GFF files as NWNT, its own `.nasher/user.cfg` saying so.
fn nasher_unpack(nasher: &Path, module: &Path, dir: &Path, nwnt: bool) {
    std::fs::create_dir_all(dir).unwrap();
    let tool = |n: &str| nwn_tool(n).unwrap().display().to_string();
    let gff = if nwnt { "nwnt" } else { "json" };
    if !dir.join("nasher.cfg").exists() {
        std::fs::write(
            dir.join("nasher.cfg"),
            format!(
                "[package]\n  [package.sources]\n  include = \"src/**/*.{{nss,{gff}}}\"\n\n  \
                 [package.rules]\n  \"*\" = \"src\"\n\n[target]\nname = \"default\"\nfile = \"m.mod\"\n"
            ),
        )
        .unwrap();
    }
    if nwnt {
        std::fs::create_dir_all(dir.join(".nasher")).unwrap();
        std::fs::write(
            dir.join(".nasher/user.cfg"),
            format!("gffUtil = \"{}\"\ngffFormat = \"nwnt\"\ngffFlags = \"\"\n", tool("nwn_nwnt")),
        )
        .unwrap();
    }
    let out = Command::new(nasher)
        .current_dir(dir)
        // nasher installs nothing when unpacking a given file; keep it away
        // from the real user folder all the same.
        .env("NWN_HOME", dir.join("home"))
        .args([
            "unpack".to_string(),
            format!("--file:{}", module.display()),
            "--yes".into(),
            "--removeDeleted".into(),
            format!("--gffUtil:{}", tool(if nwnt { "nwn_nwnt" } else { "nwn_gff" })),
            format!("--erfUtil:{}", tool("nwn_erf")),
            format!("--tlkUtil:{}", tool("nwn_tlk")),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "nasher unpack {}: {}", module.display(), {
        String::from_utf8_lossy(&out.stdout)
    });
}

/// nasher's unpack of a shipped module, made once for the tests here (they
/// read it, or copy it to change it).
fn unpacked(nasher: &Path, module: &Path, nwnt: bool) -> PathBuf {
    static ALL: Shared<(PathBuf, bool), PathBuf> = Shared::new();
    static SCRATCH: OnceLock<PathBuf> = OnceLock::new();
    ALL.get(&(module.to_path_buf(), nwnt), || {
        let name = module.file_stem().unwrap().to_string_lossy().replace(' ', "_");
        let name = if nwnt { format!("{name}-nwnt") } else { name };
        let dir = SCRATCH.get_or_init(|| scratch_dir("nasher-unpack")).join(name);
        nasher_unpack(nasher, module, &dir, nwnt);
        dir
    })
}

/// The first line where two texts differ, for messages.
fn first_difference(a: &str, b: &str) -> String {
    for (i, (x, y)) in a.lines().zip(b.lines()).enumerate() {
        if x != y {
            return format!("line {}: ours {x:?}, nasher's {y:?}", i + 1);
        }
    }
    format!("lengths {} and {}", a.len(), b.len())
}

/// Compares one unpacked module; returns the problems found.
fn check_module(nasher: &Path, module: &Path, format: Format) -> (usize, Vec<String>) {
    let name = module.file_stem().unwrap().to_string_lossy().to_string();
    let dir = unpacked(nasher, module, false);
    let data = std::fs::read(module).unwrap();
    let erf = Erf::read(&data).unwrap();
    let conv = Conversion::default();
    let mut problems = Vec::new();
    let mut checked = 0;
    for entry in std::fs::read_dir(dir.join("src")).unwrap().flatten() {
        let path = entry.path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        let Some(res) = file.strip_suffix(".json") else { continue };
        let key = ResKey::from_filename(res).unwrap();
        let Some(e) =
            erf.entries.iter().find(|e| e.resref == key.resref && e.restype == key.restype)
        else {
            problems.push(format!("{name}/{file}: not in the module"));
            continue;
        };
        let theirs = std::fs::read_to_string(&path).unwrap();
        let gff = Gff::read(&erf.data(e).unwrap()).unwrap();
        let ours = match conv.to_source(key.restype, &gff) {
            Ok(t) => t,
            Err(err) => {
                problems.push(format!("{name}/{file}: {err}"));
                continue;
            }
        };
        if format == Format::Json && ours != theirs {
            problems.push(format!("{name}/{file}: {}", first_difference(&ours, &theirs)));
            continue;
        }
        // Reading nasher's file must give the same output as reading the
        // original resource, even when the file uses the older spelling.
        match conv.from_source(&file, theirs.as_bytes()) {
            Ok(back) => {
                let again = conv.to_source(key.restype, &back).unwrap();
                if again != ours {
                    problems.push(format!(
                        "{name}/{file}: not stable: {}",
                        first_difference(&again, &ours)
                    ));
                }
            }
            Err(err) => problems.push(format!("{name}/{file}: reading back: {err}")),
        }
        checked += 1;
    }
    (checked, problems)
}

#[test]
fn moonglow_writes_what_nasher_unpacks() {
    let root = corpus!();
    let Some((nasher, format)) = json_oracle() else { return };
    let modules = sweep(bundled_modules(&root), 6);
    let results: Vec<_> = modules.par_iter().map(|m| check_module(&nasher, m, format)).collect();
    let checked: usize = results.iter().map(|r| r.0).sum();
    let problems: Vec<&String> = results.iter().flat_map(|r| &r.1).collect();
    assert!(checked > 0, "no GFF files checked");
    eprintln!("{checked} GFF files checked in {} nasher trees", modules.len());
    assert!(
        problems.is_empty(),
        "{} of {checked} files differ:\n{}",
        problems.len(),
        problems.iter().take(30).map(|s| s.as_str()).collect::<Vec<_>>().join("\n")
    );
}

/// Every file under `dir/src`, by path relative to `dir`.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, d: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                out.insert(p.strip_prefix(base).unwrap().to_path_buf(), std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, &dir.join("src"), &mut out);
    out
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            std::fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

/// Opens nasher's tree of `module` as a project, saves it untouched (nothing
/// may be written), then edits it, saves, and compares the tree with nasher's
/// unpack of the edited module into the original tree.
fn edit_project(nasher: &Path, module: &Path, scratch: &Path, format: Format) -> Vec<String> {
    let nwnt = format == Format::Nwnt;
    let name = module.file_stem().unwrap().to_string_lossy().replace(' ', "_");
    let name = if nwnt { format!("{name}-nwnt") } else { name };
    let dir = scratch.join(&name);
    copy_dir(&unpacked(nasher, module, nwnt), &dir);
    let expected = scratch.join(format!("{name}-nasher"));
    if format != Format::LegacyJson {
        copy_dir(&dir, &expected);
    }
    let before = tree(&dir);

    let mut m = Module::open(&dir).unwrap();
    let mut problems = Vec::new();
    let project = m.project.as_ref().unwrap();
    for w in &project.warnings {
        problems.push(format!("{name}: warning: {w}"));
    }
    // Every source file is a resource; .ncs files aren't in the tree.
    let original = Module::open(module).unwrap();
    let want: Vec<ResKey> =
        original.keys().filter(|k| k.restype != ResType::NCS).copied().collect();
    let mut have: Vec<ResKey> = m.keys().copied().collect();
    have.sort();
    let mut want_sorted = want.clone();
    want_sorted.sort();
    if have != want_sorted {
        problems.push(format!(
            "{name}: {} resources read, {} in the module",
            have.len(),
            want.len()
        ));
    }

    m.save().unwrap();
    if tree(&dir) != before {
        problems.push(format!("{name}: saving untouched changed the tree"));
    }

    // Edit: the module's name, an object in an area moved, a script added and
    // one removed.
    let mut info = m.info().unwrap();
    let Some(Value::LocString(ls)) = info.root.get_mut("Mod_Name") else { panic!("no Mod_Name") };
    ls.set(mg_core::Language::ENGLISH, mg_core::Gender::Male, "Edited in Moonglow");
    m.set_info(&info).unwrap();
    let git = m.keys_of(ResType::GIT).next().copied();
    if let Some(git) = git {
        let mut g = m.gff(&git).unwrap().unwrap();
        for list in ["Placeable List", "Creature List", "WaypointList"] {
            if let Some(Value::List(items)) = g.root.get_mut(list)
                && let Some(first) = items.first_mut()
                && let Some(Value::Float(x)) = first.get_mut("XPosition")
            {
                *x += 1.25;
                break;
            }
        }
        m.set_gff(git, &g).unwrap();
    }
    m.set(
        ResKey::new(ResRef::from_str("mg_added").unwrap(), ResType::NSS),
        b"void main() {}\n".to_vec(),
    );
    let nss = m.keys_of(ResType::NSS).next().copied();
    if let Some(nss) = nss {
        m.remove(&nss);
    }
    m.save().unwrap();

    // nasher's unpack of the same module into the original tree.
    let edited = scratch.join(format!("{name}-edited.mod"));
    m.save_as(&ModuleLocation::Archive(edited.clone())).unwrap();
    if format == Format::LegacyJson {
        // Nothing outside the edited resources may pick up the new spelling.
        let changed_git = git.map(|k| PathBuf::from(format!("src/{k}.json")));
        let removed = nss.map(|k| PathBuf::from(format!("src/{k}")));
        let after = tree(&dir);
        for (path, bytes) in &before {
            if path != Path::new("src/module.ifo.json")
                && Some(path) != changed_git.as_ref()
                && Some(path) != removed.as_ref()
            {
                assert!(after.get(path) == Some(bytes), "{name}: {} changed", path.display());
            }
        }
        let packed = Module::open(&edited).unwrap();
        for key in m.keys() {
            assert!(packed.get(key) == m.get(key), "{name}: {key} changed in the archive");
        }
        return problems;
    }
    nasher_unpack(nasher, &edited, &expected, nwnt);
    let (ours, theirs) = (tree(&dir), tree(&expected));
    for (path, bytes) in &theirs {
        match ours.get(path) {
            None => problems.push(format!("{name}: {} missing", path.display())),
            Some(b) if b != bytes => problems.push(format!(
                "{name}: {}: {}",
                path.display(),
                first_difference(&String::from_utf8_lossy(b), &String::from_utf8_lossy(bytes))
            )),
            Some(_) => {}
        }
    }
    for path in ours.keys().filter(|p| !theirs.contains_key(*p)) {
        problems.push(format!("{name}: {} not in nasher's tree", path.display()));
    }
    problems
}

/// A talk table kept in a project, as `nasher unpack` of a tlk target keeps
/// one (the game's dialog.tlk, under a custom table's name): read by
/// Moonglow as the module's table and untouched, the file nasher wrote; a
/// line edited and saved, what nasher packs of it is the table Moonglow
/// packs, byte for byte, with the line changed.
#[test]
fn a_talk_table_kept_as_nasher_keeps_it() {
    use mg_module::talk::{Line, Source, Table, find_for};
    let root = corpus!();
    let nasher = oracle_tool!("nasher");
    let tool = |n: &str| nwn_tool(n).unwrap().display().to_string();
    let _ = oracle_tool!("nwn_tlk");
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("nasher-tlk");
    let project = dir.join("project");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join("nasher.cfg"),
        "[package]\n  [package.rules]\n  \"*.tlk\" = \"src/tlk\"\n  \"*\" = \"src\"\n\n\
         [target]\nname = \"default\"\nfile = \"m.mod\"\n  [target.sources]\n  \
         include = \"src/**/*.{nss,json}\"\n  exclude = \"**/*.tlk.json\"\n\n\
         [target]\nname = \"tlk\"\nfile = \"mytlk.tlk\"\n  [target.sources]\n  \
         include = \"src/tlk/mytlk.tlk.json\"\n",
    )
    .unwrap();
    let table = dir.join("mytlk.tlk");
    std::fs::copy(root.join("lang/en/data/dialog.tlk"), &table).unwrap();
    let run = |args: Vec<String>| {
        let out = Command::new(&nasher)
            .current_dir(&project)
            .env("NWN_HOME", project.join("home"))
            .args(args)
            .args(["--yes".to_string(), format!("--tlkUtil:{}", tool("nwn_tlk"))])
            .args([
                format!("--gffUtil:{}", tool("nwn_gff")),
                format!("--erfUtil:{}", tool("nwn_erf")),
                // Its pack looks for the compiler even with no script to build.
                format!("--nssCompiler:{}", tool("nwn_script_comp")),
            ])
            .output()
            .unwrap();
        assert!(out.status.success(), "nasher: {}", String::from_utf8_lossy(&out.stdout));
    };
    run(vec!["unpack".into(), "tlk".into(), format!("--file:{}", table.display())]);
    let json = project.join("src/tlk/mytlk.tlk.json");
    let unpacked = std::fs::read(&json).unwrap();
    let m = mg_module::Module::open_project(&project, None).unwrap();
    let rm = mg_resman::ResMan::new();
    let found = find_for(&m, &rm, &[], "mytlk", None).unwrap().expect("the project's table");
    assert!(matches!(&found.source, Source::Json { path, .. } if *path == json));
    let mut t = Table::open("mytlk", found, None).unwrap();
    t.set_line(1, &Line { text: "Changed".into(), ..t.line(1) }, None).unwrap();
    t.undo();
    t.save().unwrap();
    assert!(std::fs::read(&json).unwrap() == unpacked, "untouched, the file nasher wrote");
    t.redo();
    t.save().unwrap();
    run(vec!["pack".into(), "tlk".into()]);
    let theirs = std::fs::read(project.join("mytlk.tlk")).unwrap();
    let package = mg_module::nasher::Package::read(&project).unwrap();
    let (_, ours) =
        mg_module::nasher::pack_talk_table(&project, package.target("tlk").unwrap()).unwrap();
    assert!(ours == theirs, "the table packed differs from nasher's");
    let packed = mg_tlk::Tlk::read(&theirs).unwrap();
    assert_eq!(packed.entries[1].text, b"Changed");
    assert_eq!(
        packed.entries.len(),
        mg_tlk::Tlk::read(&std::fs::read(&table).unwrap()).unwrap().entries.len()
    );
}

/// A module target that takes a talk table's JSON in (no `exclude =
/// "**/*.tlk.json"`): nasher packs the table into the module, converted
/// by `nwn_tlk`; Moonglow's Pack (`target_archive`) packs the same table.
#[test]
fn a_talk_table_the_module_takes_in_is_packed_as_nasher_packs_it() {
    let root = corpus!();
    let nasher = oracle_tool!("nasher");
    let tool = |n: &str| nwn_tool(n).unwrap().display().to_string();
    let module = root.join("data/mod/Neverwinter Chess.mod");
    if !module.is_file() {
        eprintln!("skipped: {} not found", module.display());
        return;
    }
    let project = scratch_dir("nasher-tlk-in-module").join("chess");
    copy_dir(&unpacked(&nasher, &module, false), &project);
    std::fs::create_dir_all(project.join("src/tlk")).unwrap();
    std::fs::write(
        project.join("src/tlk/mytlk.tlk.json"),
        r#"{"language":2,"entries":[{"id":0,"text":"Hallo, \"Welt\"\nzwei"},{"id":2,"text":"","sound":"vs_x"},{"id":3,"text":"a,b","soundLen":1.25},{"id":5,"text":"Señor"}]}"#,
    )
    .unwrap();
    let out = Command::new(&nasher)
        .current_dir(&project)
        .env("NWN_HOME", project.join("home"))
        .args(["pack", "default", "--yes"])
        .args([
            format!("--gffUtil:{}", tool("nwn_gff")),
            format!("--erfUtil:{}", tool("nwn_erf")),
            format!("--tlkUtil:{}", tool("nwn_tlk")),
            format!("--nssCompiler:{}", tool("nwn_script_comp")),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "nasher pack: {}", String::from_utf8_lossy(&out.stdout));
    let packed = std::fs::read(project.join("m.mod")).unwrap();
    let theirs = Erf::read(&packed).unwrap();
    let table = |erf: &Erf| {
        let e = erf.entries.iter().find(|e| e.restype == ResType::TLK).expect("a table packed");
        (e.resref.to_string(), erf.data(e).unwrap().to_vec())
    };
    let m = Module::open(&project).unwrap();
    let (_, bytes) = m.target_archive().unwrap().unwrap();
    let ours = mg_erf::Erf::read(&bytes).unwrap();
    assert!(table(&ours) == table(&theirs), "the table packed differs from nasher's");
}

#[test]
fn projects_save_what_nasher_unpacks() {
    let root = corpus!();
    let Some((nasher, format)) = json_oracle() else { return };
    let scratch = scratch_dir("nasher-projects");
    // (Swept before the .nwm are left out, so that the modules are among
    // those the other test unpacks.)
    let modules: Vec<_> = sweep(bundled_modules(&root), 6)
        .into_iter()
        .filter(|m| m.extension().is_some_and(|e| e == "mod"))
        .collect();
    assert!(!modules.is_empty());
    let problems: Vec<String> =
        modules.par_iter().flat_map(|m| edit_project(&nasher, m, &scratch, format)).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The same with the projects' GFF files kept as NWNT: what `nasher
/// unpack` writes with `gffFormat = nwnt` is read, saved untouched without
/// a change, and edited and saved as nasher unpacks the edited module.
#[test]
fn projects_kept_as_nwnt_save_what_nasher_unpacks() {
    let root = corpus!();
    let nasher = oracle_tool!("nasher");
    let _ = oracle_tool!("nwn_nwnt");
    let scratch = scratch_dir("nasher-projects-nwnt");
    let modules: Vec<_> = sweep(bundled_modules(&root), 6)
        .into_iter()
        .filter(|m| m.extension().is_some_and(|e| e == "mod"))
        .collect();
    assert!(!modules.is_empty());
    let problems: Vec<String> =
        modules.par_iter().flat_map(|m| edit_project(&nasher, m, &scratch, Format::Nwnt)).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
