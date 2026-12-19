//! Test support shared by Moonglow's crates.
//!
//! Corpus tests read the user's installed game (never shipped with Moonglow).
//! [`nwn_root`] finds it through `NWN_ROOT` or the usual install locations;
//! tests call [`corpus!`] and skip, with a message, when there is none.
//! Set `MOONGLOW_REQUIRE_CORPUS=1` (as CI runners with the game do) to turn a
//! missing corpus into a failure instead.

pub mod clocks;
/// The machine's lock on the off-screen display: mg-lock's
/// ([`mg_lock::display`]), here as it was.
pub use mg_lock::display;
pub mod engine;
pub mod erf;
#[cfg(feature = "hlsl")]
pub mod hlsl;
pub mod joined;
// (Linux: flock(1), which the script and the page's examples use, is
// util-linux's; macOS has none by default. The display's are Linux's too.)
#[cfg(all(test, target_os = "linux"))]
mod quiet_tests;
pub mod signing;

/// The GPU hold and the places tests take turns at: their own crate,
/// [`mg_testkit_gpu`], for a client that wants them without the rest of
/// the test kit; one crate, so one set of places by either path.
pub use mg_testkit_gpu::{gpu, places, quiet};

use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The game install to test against, if one can be found: where the
/// toolset finds it ([`mg_resman::GameInstall::find_root`]: `NWN_ROOT`,
/// else each Steam library, then GOG's). This kept a shorter list of its
/// own, and tests skipped on an install the toolset found.
pub fn nwn_root() -> Option<PathBuf> {
    // (A corpus test is an ordinary heavy run: it shares the machine's
    // quiet lock for the rest of the process, docs/locks.md.)
    quiet::share();
    mg_resman::GameInstall::find_root()
}

/// Whether a missing corpus should fail tests instead of skipping them.
pub fn corpus_required() -> bool {
    env::var_os("MOONGLOW_REQUIRE_CORPUS").is_some_and(|v| v != "0")
}

/// Returns the game install, or skips the calling test (with a message) if
/// there is none. Panics instead when `MOONGLOW_REQUIRE_CORPUS` is set.
#[macro_export]
macro_rules! corpus {
    () => {
        match $crate::nwn_root() {
            Some(root) => root,
            None if $crate::corpus_required() => {
                panic!(
                    "MOONGLOW_REQUIRE_CORPUS is set but no game install was found (set NWN_ROOT)"
                )
            }
            None => {
                eprintln!("skipped: no game install found (set NWN_ROOT to run corpus tests)");
                return;
            }
        }
    };
}

/// Whether the corpus tests sweep the whole install (`MOONGLOW_FULL_CORPUS`
/// set and not `0`: before a release) or a sample of it (every day).
pub fn full_corpus() -> bool {
    env::var_os("MOONGLOW_FULL_CORPUS").is_some_and(|v| v != "0")
}

/// What a sweep covers of `items`: all of them in a full run
/// ([`full_corpus`]), else every `one_in`-th, from the first (the same ones
/// each run, so that a failure stays where it was).
pub fn sweep<T>(items: Vec<T>, one_in: usize) -> Vec<T> {
    if full_corpus() { items } else { items.into_iter().step_by(one_in.max(1)).collect() }
}

/// A count that a full sweep reaches (`full`), or what a sweep of every
/// `one_in`-th item should still reach (somewhat under its share).
pub fn at_least(full: usize, one_in: usize) -> usize {
    if full_corpus() { full } else { full / (one_in + one_in / 4 + 1) }
}

/// A value made once per key in a test binary and shared by the tests that
/// ask for it (a module unpacked, a server run): the first to ask makes it,
/// the others wait for it.
#[derive(Debug)]
pub struct Shared<K, V>(Mutex<BTreeMap<K, Arc<OnceLock<V>>>>);

impl<K: Ord + Clone, V: Clone> Shared<K, V> {
    /// An empty one (for a `static`).
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    /// The value for `key`, made by `make` if this is the first call for it.
    pub fn get(&self, key: &K, make: impl FnOnce() -> V) -> V {
        let slot = {
            let mut all = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            all.entry(key.clone()).or_default().clone()
        };
        slot.get_or_init(make).clone()
    }
}

impl<K: Ord + Clone, V: Clone> Default for Shared<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// Opens a [`mg_resman::ResMan`] for `install`, sharing the immutable base
/// KEY/BIF archives and install data directories once per `(root, language)`
/// in the current test binary.
pub fn shared_resman(
    install: &mg_resman::GameInstall,
) -> Result<mg_resman::ResMan, mg_resman::ResError> {
    static BASE: Shared<(PathBuf, String), Result<Arc<mg_resman::SharedGameBase>, String>> =
        Shared::new();
    let key = (install.root.clone(), install.language.clone());
    match BASE.get(&key, || {
        mg_resman::SharedGameBase::open(&install.root, &install.language)
            .map(Arc::new)
            .map_err(|e| e.to_string())
    }) {
        Ok(base) => base.stack(install),
        Err(_) => mg_resman::ResMan::for_game(install),
    }
}

/// The modules that ship with the game (`data/mod/*.mod`, `data/nwm/*.nwm`),
/// sorted by path.
pub fn bundled_modules(root: &Path) -> Vec<PathBuf> {
    let mut v = files_with_ext(&root.join("data/mod"), "mod");
    v.extend(files_with_ext(&root.join("data/nwm"), "nwm"));
    v.sort();
    v
}

/// The haks that ship with the game (`data/hk/*.hak`), sorted by path.
pub fn bundled_haks(root: &Path) -> Vec<PathBuf> {
    files_with_ext(&root.join("data/hk"), "hak")
}

/// Folders of a builder's haks that the corpus tests take as installed
/// (`MOONGLOW_HAKS`, separated as `PATH` is), beside the user's `hak/`
/// and the game's `data/hk/`: a module's own build folder, say.
pub fn builder_hak_dirs() -> Vec<PathBuf> {
    hak_dirs_of(env::var_os("MOONGLOW_HAKS").as_deref())
}

/// [`builder_hak_dirs`] of the variable's value: an empty entry (an empty
/// variable, a trailing separator) is not a folder, and is dropped.
fn hak_dirs_of(value: Option<&std::ffi::OsStr>) -> Vec<PathBuf> {
    value
        .map(|v| env::split_paths(v).filter(|p| !p.as_os_str().is_empty()).collect())
        .unwrap_or_default()
}

/// The folder of a builder's project that some tests read, where `MG_TDOD` names it;
/// else `None`, with the skip said. No default, and no such path anywhere
/// else in the code (the test below): its owners say when its folders may
/// be read, so a run that was not asked to reads none of them. Read once.
pub fn builder_project() -> Option<&'static Path> {
    static READ: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    match READ.get_or_init(|| builder_project_of(env::var_os("MG_TDOD").as_deref())) {
        Ok(dir) => Some(dir),
        Err(why) => {
            eprintln!("skipped: {why}");
            None
        }
    }
}

/// [`builder_project`] of the variable's value, or why there is none.
fn builder_project_of(value: Option<&std::ffi::OsStr>) -> Result<PathBuf, String> {
    match value.filter(|v| !v.is_empty()).map(PathBuf::from) {
        None => Err("MG_TDOD is not set".into()),
        Some(dir) if dir.is_dir() => Ok(dir),
        Some(dir) => Err(format!("MG_TDOD is no folder: {}", dir.display())),
    }
}

/// Files in `dir` (not recursive) with extension `ext` (any case), sorted.
pub fn files_with_ext(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)))
        .collect();
    v.sort();
    v
}

/// The test files of a crate that no test binary holds: the `*.rs` files of
/// `<manifest_dir>/tests` that are neither a `[[test]]` of the crate's
/// `Cargo.toml` nor a module of a group (`#[path = "../<file>.rs"]` in
/// `tests/groups/*.rs`). For crates that turn `autotests` off: a file left
/// out would not be compiled, and its tests would pass by not running.
pub fn ungrouped_tests(manifest_dir: &str) -> Vec<String> {
    let dir = Path::new(manifest_dir);
    let mut named = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    for group in files_with_ext(&dir.join("tests/groups"), "rs") {
        named.push_str(&std::fs::read_to_string(group).unwrap_or_default());
    }
    files_with_ext(&dir.join("tests"), "rs")
        .iter()
        .filter_map(|p| Some(p.file_name()?.to_str()?.to_string()))
        .filter(|file| {
            !named.contains(&format!("\"tests/{file}\""))
                && !named.contains(&format!("\"../{file}\""))
        })
        .collect()
}

/// The files of a test binary kept as a folder (`tests/<name>/main.rs`
/// and a module per file beside it) that its `main.rs` doesn't name as a
/// module (`mod <file>;`): such a file is not compiled, and its tests
/// would pass by not running.
pub fn unlisted_modules(dir: &Path) -> Vec<String> {
    let main = std::fs::read_to_string(dir.join("main.rs")).unwrap_or_default();
    let named: std::collections::HashSet<&str> = main
        .lines()
        .filter_map(|l| l.trim().strip_prefix("mod ")?.strip_suffix(';'))
        .map(str::trim)
        .collect();
    files_with_ext(dir, "rs")
        .iter()
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .filter(|stem| stem != "main" && !named.contains(stem.as_str()))
        .collect()
}

/// Where tests write: `target/test-output/`, or `MOONGLOW_TEST_OUTPUT`
/// when it is set (a second run of the same tests beside the first, as a
/// loaded machine is tried: the same folders, emptied by each run's
/// [`scratch_dir`] under the other's tests, were most of its failures).
pub fn test_output() -> PathBuf {
    match env::var_os("MOONGLOW_TEST_OUTPUT") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-output"),
    }
}

/// A builder's files that a report came with, where they are on this
/// machine (they are not the project's, and never committed): the folder
/// `name` in `MOONGLOW_BUILDER_FILES`, else `~/.local/share/moonglow-builder-files`
/// (outside `target/` so `cargo clean` cannot wipe it), else in the main
/// checkout's `target/builder-files/`. `None` where it isn't: a test of
/// them skips.
pub fn builder_files(name: &str) -> Option<PathBuf> {
    builder_files_in(
        env::var_os("MOONGLOW_BUILDER_FILES").filter(|d| !d.is_empty()).map(PathBuf::from),
        env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from),
        name,
    )
}

fn builder_files_in(
    env_dir: Option<PathBuf>,
    home: Option<PathBuf>,
    name: &str,
) -> Option<PathBuf> {
    let mut bases = Vec::new();
    if let Some(dir) = env_dir {
        bases.push(dir);
    }
    if let Some(home) = home {
        bases.push(home.join(".local/share/moonglow-builder-files"));
        bases.push(home.join("Projects/moonglow-toolset/target/builder-files"));
    }
    bases.into_iter().map(|b| b.join(name)).find(|d| d.is_dir())
}

/// A fresh, empty scratch directory for a test under `target/test-output/`
/// ([`test_output`]).
pub fn scratch_dir(name: &str) -> PathBuf {
    let dir = test_output().join(name);
    // Replaying a capture into its original scratch folder would erase it
    // before the test could read its first picture.
    if let Some(earlier) = env::var_os("MG_CLIENT_PICTURES") {
        let input = Path::new(&earlier);
        assert!(
            !contains_capture(&dir, input),
            "use a separate MOONGLOW_TEST_OUTPUT to replay {}",
            input.display()
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn contains_capture(dir: &Path, input: &Path) -> bool {
    let name = dir.file_name();
    let (Ok(dir), Ok(input)) = (dir.canonicalize(), input.canonicalize()) else {
        return false;
    };
    if input.starts_with(&dir) || dir.parent() == Some(input.as_path()) {
        return true;
    }
    // A kept set may link an entire view or just its frames and log.
    let Some(view) = name.and_then(|n| input.join(n).canonicalize().ok()) else {
        return false;
    };
    if view.starts_with(&dir) || dir.starts_with(&view) {
        return true;
    }
    let in_output = |p: PathBuf| p.canonicalize().is_ok_and(|f| f.starts_with(&dir));
    in_output(view.join("user/logs/nwclientLog1.txt"))
        || std::fs::read_dir(view).is_ok_and(|mut files| {
            files.any(|file| {
                file.is_ok_and(|f| {
                    f.file_name().to_string_lossy().starts_with("client") && in_output(f.path())
                })
            })
        })
}

/// Puts `from` at `to` for a test's scratch user folder (a builder's hak
/// in its `hak`): a symbolic link where the platform makes one without
/// asking (Unix), else a copy.
pub fn link_or_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(from, to)
    }
    #[cfg(not(unix))]
    {
        std::fs::copy(from, to).map(|_| ())
    }
}

/// A directory under `target/test-output/` that is kept as it is: for
/// output that several tests add to (the pictures of `screens.rs`), which
/// [`scratch_dir`] would empty under them.
pub fn output_dir(name: &str) -> PathBuf {
    let dir = test_output().join(name);
    std::fs::create_dir_all(&dir).expect("create output dir");
    dir
}

/// A command-line tool to use as a test oracle: a neverwinter.nim tool (e.g.
/// `"nwn_gff"`) or nwnmdlcomp (as built by Neverblender's tools): from
/// `$NWN_TOOLS_BIN`, then `~/.local/opt/neverwinter/bin`, then
/// `~/Projects/neverblender/tools/bin`, then `PATH`.
pub fn nwn_tool(name: &str) -> Option<PathBuf> {
    let exe = format!("{name}{}", env::consts::EXE_SUFFIX);
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = env::var_os("NWN_TOOLS_BIN") {
        dirs.push(d.into());
    }
    if let Some(h) = env::var_os("HOME") {
        dirs.push(PathBuf::from(&h).join(".local/opt/neverwinter/bin"));
        dirs.push(PathBuf::from(h).join("Projects/neverblender/tools/bin"));
    }
    if let Some(path) = env::var_os("PATH") {
        dirs.extend(env::split_paths(&path));
    }
    dirs.into_iter().map(|d| d.join(&exe)).find(|p| p.is_file())
}

/// Returns an oracle tool's path, or skips the calling test if it is missing.
#[macro_export]
macro_rules! oracle_tool {
    ($name:expr) => {
        match $crate::nwn_tool($name) {
            Some(p) => p,
            None => {
                eprintln!("skipped: {} not found (set NWN_TOOLS_BIN)", $name);
                return;
            }
        }
    };
}

/// A checkout of nwn-mdl-spec (<https://github.com/plenarius/nwn-mdl-spec>:
/// its probes and the engine's compiles of them, CC0, and its runner):
/// `$NWN_MDL_SPEC`, else `nwn-mdl-spec` in the oracle's state directory
/// (`$MOONGLOW_ORACLE`, default `~/.local/share/moonglow-oracle`). Like the
/// game, it is read where it is and not committed.
pub fn mdl_spec() -> Option<PathBuf> {
    let dir = env::var_os("NWN_MDL_SPEC").map(PathBuf::from).or_else(|| {
        let base = env::var_os("MOONGLOW_ORACLE").map(PathBuf::from).or_else(|| {
            env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/moonglow-oracle"))
        })?;
        Some(base.join("nwn-mdl-spec"))
    })?;
    dir.join("runner/mdlconf.py").is_file().then_some(dir)
}

/// A file captured from Aurora under Wine (`tools/aurora/`), kept in the
/// oracle's state directory (`$MOONGLOW_ORACLE`, default
/// `~/.local/share/moonglow-oracle`) under `captures/`.
pub fn aurora_capture(name: &str) -> Option<PathBuf> {
    let base = env::var_os("MOONGLOW_ORACLE").map(PathBuf::from).or_else(|| {
        env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/moonglow-oracle"))
    })?;
    Some(base.join("captures").join(name)).filter(|p| p.is_file())
}

/// An Aurora capture ([`aurora_capture`]), or skip the test (fail with
/// `MOONGLOW_REQUIRE_CORPUS=1`).
#[macro_export]
macro_rules! aurora_capture {
    ($name:expr) => {
        match $crate::aurora_capture($name) {
            Some(p) => p,
            None if $crate::corpus_required() => panic!("Aurora capture {} not found", $name),
            None => {
                eprintln!("skipped: Aurora capture {} not found (tools/aurora/)", $name);
                return;
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_entry_of_the_builders_haks_is_not_a_folder() {
        use std::ffi::OsStr;
        assert!(hak_dirs_of(None).is_empty());
        assert!(hak_dirs_of(Some(OsStr::new(""))).is_empty());
        let joined = env::join_paths(["/a/hak", "", "/b/hak"]).unwrap();
        assert_eq!(hak_dirs_of(Some(&joined)), [PathBuf::from("/a/hak"), PathBuf::from("/b/hak")]);
        let trailing = format!("/a/hak{}", if cfg!(windows) { ';' } else { ':' });
        assert_eq!(hak_dirs_of(Some(OsStr::new(&trailing))), [PathBuf::from("/a/hak")]);
    }

    #[test]
    fn corpus_macro_skips_or_returns_an_install() {
        let root = corpus!();
        assert!(mg_resman::GameInstall::is_install(&root));
        assert!(!bundled_modules(&root).is_empty());
    }

    #[test]
    fn a_folder_s_files_left_out_of_its_main_are_named() {
        let d = scratch_dir("mg-testkit-unlisted");
        let main = "//! A binary.\n\nmod common;\n\n#[cfg(unix)]\nmod listed;\n// mod commented;\n";
        std::fs::write(d.join("main.rs"), main).unwrap();
        for f in ["common.rs", "listed.rs", "commented.rs", "left_out.rs", "notes.txt"] {
            std::fs::write(d.join(f), b"").unwrap();
        }
        assert_eq!(unlisted_modules(&d), ["commented", "left_out"]);
    }

    #[test]
    fn a_replay_cannot_empty_its_input() {
        let d = scratch_dir("mg-testkit-replay");
        let input = d.join("kept");
        let shot = input.join("client_test");
        let out = d.join("new/client_test");
        std::fs::create_dir_all(&shot).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        assert!(contains_capture(&shot, &input));
        assert!(contains_capture(&shot, &input.join("../kept")));
        assert!(contains_capture(&input, &input));
        assert!(contains_capture(&d, &input));
        assert!(!contains_capture(&out, &input));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&input, d.join("alias")).unwrap();
            assert!(contains_capture(&shot, &d.join("alias")));
            let linked = d.join("linked");
            std::fs::create_dir(&linked).unwrap();
            std::os::unix::fs::symlink(&out, linked.join("client_test")).unwrap();
            assert!(contains_capture(&out, &linked));
            assert!(!contains_capture(&shot, &linked));
            let frame = out.join("client_0.png");
            std::fs::write(&frame, [1]).unwrap();
            std::os::unix::fs::symlink(frame, shot.join("client_0.png")).unwrap();
            assert!(contains_capture(&out, &input));
        }
    }

    #[test]
    fn scratch_dirs_are_empty() {
        let d = scratch_dir("mg-testkit-self");
        std::fs::write(d.join("x"), b"1").unwrap();
        let d = scratch_dir("mg-testkit-self");
        assert_eq!(std::fs::read_dir(d).unwrap().count(), 0);
    }

    /// The project's folder is the variable's alone: nothing unset, empty
    /// or naming no folder, whatever there is in the home folder.
    #[test]
    fn the_builder_s_project_is_only_where_the_variable_names_a_folder() {
        use std::ffi::OsStr;
        let dir = scratch_dir("mg-testkit-builder-project");
        std::fs::write(dir.join("file"), b"").unwrap();
        let unset = Err("MG_TDOD is not set".to_string());
        assert_eq!(builder_project_of(None), unset);
        assert_eq!(builder_project_of(Some(OsStr::new(""))), unset);
        assert_eq!(builder_project_of(Some(dir.as_os_str())), Ok(dir.clone()));
        for no_folder in ["file", "missing"] {
            let path = dir.join(no_folder);
            let why = builder_project_of(Some(path.as_os_str())).unwrap_err();
            assert!(why.starts_with("MG_TDOD is no folder: "), "{why}");
        }
    }

    /// The lines that held the project's folder's name when its paths were
    /// gathered into [`builder_project`] (2026-11-29): text shown or said,
    /// none opened. By file and text (`@`: the name), each once, so that a
    /// new one fails.
    const NAMED: [(&str, &str); 13] = [
        (
            "crates/mg-corpus-tests/tests/client_render/batch4.rs",
            r#"/// `~/Projects/@/build/hak`."#,
        ),
        (
            "crates/mg-corpus-tests/tests/shaders.rs",
            r#"//! 65 stock programs, and 37 in `~/Projects/@/build/hak`)."#,
        ),
        ("crates/mg-ui/src/welcome.rs", r#"assert_eq!(name("/m/@"), "@/");"#),
        (
            "crates/mg-ui/tests/app/quick_open.rs",
            r#"/// or `~/Projects/@/build/hak` has them (where `MG_TDOD` names"#,
        ),
        (
            "crates/mg-ui/tests/app/welcome.rs",
            r#"recent(&["Chapter1.nwm", "Prelude.NWM", "castle.mod", "Keep.MOD", "castle", "@"]);"#,
        ),
        ("crates/mg-ui/tests/app/welcome.rs", r#"("@", true),"#),
        (
            "crates/mg-ui/tests/app/welcome.rs",
            r#"app.settings.recent = recent(&["castle.mod", "Chapter1.nwm", "@"]);"#,
        ),
        (
            "crates/mg-ui/tests/campaign_perf.rs",
            r#"/// `MOONGLOW_HAKS=~/Projects/@/build/hak cargo test --release -p mg-ui --test campaign_perf builder_s_haks -- --ignored --nocapture`."#,
        ),
        (
            "crates/mg-ui/tests/screens.rs",
            r#"/// (`~/Projects/@/build`, where it is on this machine), the"#,
        ),
        (
            "crates/mg-ui/tests/screens.rs",
            r#"/// in Recent Modules (the board's: `~/Projects/@`, a path"#,
        ),
        (
            "crates/mg-ui/tests/screens.rs",
            r#"std::iter::once(home.join("Projects/@")).chain(modules).collect()"#,
        ),
        ("crates/mg-ui/tests/screens.rs", r#"home.join("Projects/@"),"#),
        (
            "crates/mg-ui/tests/screens.rs",
            r#"let first = h.query_all_by_label_contains("@").next().map(|n| n.rect().center());"#,
        ),
    ];

    /// What in the source `file` leads to the builder's project but
    /// through [`builder_project`]: a line with its folder's name (spelled
    /// in two here, so that this file has none) that is not `named` (and is
    /// taken from it), and where the file takes `MOONGLOW_HAKS`'s folders,
    /// a path joined to climb out of one.
    fn leads_to_the_project(file: &Path, text: &str, named: &mut Vec<(&str, &str)>) -> Vec<String> {
        let inside = ["../../target/", "../../docs/", "../mg-"];
        // (This file's own samples are the next test's.)
        let takes_haks =
            text.contains("builder_hak_dirs()") && !file.ends_with("mg-testkit/src/lib.rs");
        let mut found = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let shown = line.trim().replace(concat!("tdod", "-module"), "@");
            let name = line.trim() != shown && {
                let known = named.iter().position(|(f, l)| file.ends_with(f) && *l == shown);
                known.map(|at| named.remove(at)).is_none()
            };
            let climbs = takes_haks
                && line.match_indices("join(\"..").any(|(at, _)| {
                    let to = &line[at + "join(\"".len()..];
                    !inside.iter().any(|i| to.starts_with(i))
                });
            if name || climbs {
                found.push(format!("{}:{}: {}", file.display(), i + 1, line.trim()));
            }
        }
        found
    }

    #[test]
    fn a_path_to_the_builder_s_project_is_found_and_a_listed_line_passes_once() {
        let file = Path::new("crates/a/tests/a.rs");
        let found = |text: &str, named: &[(&str, &str)]| {
            let text = text.replace('@', concat!("tdod", "-module"));
            leads_to_the_project(file, &text, &mut named.to_vec()).len()
        };
        for path in [
            r#"home.join("Projects/@/build/hak")"#,
            r#"projects.join("@")"#,
            "/// `~/Projects/@/build/hak`.",
            r#"builder_hak_dirs()[0].join("../tdod.mod")"#,
            r#"builder_hak_dirs()[0].join("..")"#,
        ] {
            assert_eq!(found(path, &[]), 1, "{path}");
        }
        assert_eq!(found(r#"builder_hak_dirs(); top.join("../../target/x")"#, &[]), 0);
        assert_eq!(found(r#"top.join("../repo")"#, &[]), 0);
        // Listed: in its own file, in its own words, once.
        let line = r#"("@", true),"#;
        assert_eq!(found(line, &[("tests/a.rs", line)]), 0);
        assert_eq!(found(line, &[("tests/b.rs", line)]), 1);
        assert_eq!(found(r#"("@", false),"#, &[("tests/a.rs", line)]), 1);
        assert_eq!(found(&format!("{line}\n{line}"), &[("tests/a.rs", line)]), 1);
    }

    /// No source under `crates/` or `apps/` leads to the project's folder
    /// by a path of its own: only [`builder_project`] gives it.
    #[test]
    fn no_source_has_a_path_to_the_builder_s_project() {
        let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut folders = vec![top.join("crates"), top.join("apps")];
        let (mut read, mut found, mut named) = (0, Vec::new(), NAMED.to_vec());
        while let Some(dir) = folders.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let (path, kind) = (entry.path(), entry.file_type().unwrap());
                if kind.is_dir() && entry.file_name() != "target" {
                    folders.push(path);
                } else if kind.is_file()
                    && let Ok(text) = std::fs::read_to_string(&path)
                {
                    read += 1;
                    found.extend(leads_to_the_project(&path, &text, &mut named));
                }
            }
        }
        assert!(read > 500, "{read} sources read");
        assert!(found.is_empty(), "take it from builder_project():\n{}", found.join("\n"));
    }

    #[test]
    fn builder_files_checks_env_override_and_finds_existing_folder() {
        let root = scratch_dir("mg-testkit-builder-files");
        let env_dir = root.join("env");
        let home = root.join("home");
        let xdg = home.join(".local/share/moonglow-builder-files");
        let legacy = home.join("Projects/moonglow-toolset/target/builder-files");
        std::fs::create_dir_all(env_dir.join("sample")).unwrap();
        std::fs::create_dir_all(xdg.join("sample")).unwrap();
        std::fs::create_dir_all(legacy.join("sample")).unwrap();
        std::fs::create_dir_all(xdg.join("xdg-only")).unwrap();
        std::fs::create_dir_all(legacy.join("legacy-only")).unwrap();

        assert_eq!(
            builder_files_in(Some(env_dir.clone()), Some(home.clone()), "sample"),
            Some(env_dir.join("sample"))
        );
        assert_eq!(builder_files_in(None, Some(home.clone()), "sample"), Some(xdg.join("sample")));
        assert_eq!(
            builder_files_in(None, Some(home.clone()), "xdg-only"),
            Some(xdg.join("xdg-only"))
        );
        assert_eq!(
            builder_files_in(None, Some(home.clone()), "legacy-only"),
            Some(legacy.join("legacy-only"))
        );
        assert!(
            builder_files_in(Some(env_dir), Some(home), "__missing_builder_folder__").is_none()
        );
    }

    /// A scratch folder is emptied by each call: two tests (or two calls of
    /// one) naming the same one empty it under each other as they run side
    /// by side. Pictures several tests add to go in an [`output_dir`].
    #[test]
    fn every_scratch_dir_is_named_once() {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|e| e == "rs") {
                    out.push(p);
                }
            }
        }
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (mut files, mut named) = (Vec::new(), BTreeMap::<String, Vec<String>>::new());
        walk(&repo.join("crates"), &mut files);
        walk(&repo.join("apps"), &mut files);
        let call = concat!("scratch_dir", "(\"");
        for file in files.iter().filter(|f| !f.ends_with("mg-testkit/src/lib.rs")) {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            for (i, line) in text.lines().enumerate() {
                for part in line.split(call).skip(1) {
                    let name = part.split('"').next().unwrap_or_default().to_string();
                    let at = format!("{}:{}", file.display(), i + 1);
                    named.entry(name).or_default().push(at);
                }
            }
        }
        assert!(named.len() > 100, "{} found", named.len());
        let twice: Vec<_> = named.iter().filter(|(_, at)| at.len() > 1).collect();
        assert!(twice.is_empty(), "scratch folders named more than once: {twice:#?}");
    }

    /// `mg-corpus-tests` has `autotests = false` and is excluded from the CI
    /// `Test` job because runners have no game install; checking its groups
    /// here ensures CI still catches any ungrouped corpus test file.
    #[test]
    fn every_corpus_test_file_is_in_a_group() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-corpus-tests");
        let left_out = ungrouped_tests(corpus.to_str().expect("UTF-8 manifest path"));
        assert!(left_out.is_empty(), "in no group of mg-corpus-tests/tests/groups/: {left_out:?}");
    }
}
