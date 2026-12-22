//! Building a module: compiling its scripts (Aurora's Build › Compile).

use mg_core::ResType;
use mg_resman::{ResKey, ResMan};
use mg_script::{CompileError, CompileWarning, Compiler};

use crate::Module;
use crate::external_compiler::ExternalCompiler;

/// The result of compiling one script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptResult {
    pub script: ResKey,
    pub result: Result<(), CompileError>,
    /// What a compile that succeeded warned of (the built-in compiler's:
    /// a function's return type declared one way and defined another, as
    /// Aurora compiles it).
    pub warnings: Vec<CompileWarning>,
}

/// The warnings of `results`, each once (an include's is every includer's),
/// with how many scripts each was met in; in the order first met.
pub fn distinct_warnings(results: &[ScriptResult]) -> Vec<(&CompileWarning, usize)> {
    let mut out: Vec<(&CompileWarning, usize)> = Vec::new();
    let mut at: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for w in results.iter().flat_map(|r| &r.warnings) {
        match at.get(w.message.as_str()) {
            Some(&i) => out[i].1 += 1,
            None => {
                at.insert(&w.message, out.len());
                out.push((w, 1));
            }
        }
    }
    out
}

/// A script's bytecode (empty for include files), its debug file if one
/// was made and its warnings, or its error.
type Made = (Vec<u8>, Option<Vec<u8>>, Vec<CompileWarning>);
type Compiled = (ResKey, Result<Made, CompileError>);

/// Which scripts to compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptSelection {
    /// Every script source in the module.
    All,
    /// Sources that have no compiled script in the module yet.
    Uncompiled,
}

/// Compiles the module's scripts on all cores, storing each `.ncs` in the
/// module. Sources are looked up in the module first, then in `resman` (its
/// haks and the game), as the game would. Scripts without an entry point
/// (include files) are skipped, as Aurora skips them: they produce nothing
/// and are not errors.
pub fn compile_scripts(
    module: &mut Module,
    resman: &ResMan,
    selection: ScriptSelection,
) -> Vec<ScriptResult> {
    compile_scripts_with(module, resman, selection, None, false)
}

/// [`compile_scripts`], by an external compiler when one is given (Options
/// › Script Editor) in place of the built-in one; with `debug`, each
/// script's debug file (`.ndb`) is made too.
pub fn compile_scripts_with(
    module: &mut Module,
    resman: &ResMan,
    selection: ScriptSelection,
    external: Option<&ExternalCompiler>,
    debug: bool,
) -> Vec<ScriptResult> {
    compile_scripts_each(module, resman, selection, external, debug, &|_, _| true)
}

/// [`compile_scripts_with`] with a progress callback. Returning false stops
/// new work. Only completed scripts can appear in the result.
pub fn compile_scripts_each(
    module: &mut Module,
    resman: &ResMan,
    selection: ScriptSelection,
    external: Option<&ExternalCompiler>,
    debug: bool,
    each: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Vec<ScriptResult> {
    let names: Vec<ResKey> = module
        .keys_of(ResType::NSS)
        .filter(|k| match selection {
            ScriptSelection::All => true,
            ScriptSelection::Uncompiled => !module.contains(&ResKey::new(k.resref, ResType::NCS)),
        })
        .filter(|k| !skips_compiling(module, k))
        .copied()
        .collect();
    compile_named_each(module, resman, &names, external, debug, each)
}

/// What a script compiles from, as one number: its source and the sources
/// it includes, however indirectly (those of the module: an include found
/// only in the haks or the game counts by its name). The same number, the
/// same compiled script, with the same compiler and game data.
///
/// Scripts that include each other, however indirectly, share one stamp
/// (that of the whole family). Each script and include is looked at once,
/// however many ways it is reached: the include graph is cut into its
/// families (strongly connected components), each stamped after those it
/// includes.
pub fn script_stamps(module: &Module) -> std::collections::HashMap<ResKey, u64> {
    let scripts: Vec<ResKey> = module.keys_of(ResType::NSS).copied().collect();
    stamps_from(module, scripts)
}

/// [`script_stamps`] of `scripts` and of the module's scripts they include,
/// however indirectly (a script's stamp is the same either way): those
/// alone are read, for a few scripts compiled in a large module.
pub fn script_stamps_of(
    module: &Module,
    scripts: &[ResKey],
) -> std::collections::HashMap<ResKey, u64> {
    stamps_from(module, scripts.iter().filter(|k| module.contains(k)).copied().collect())
}

#[derive(Clone, Copy)]
struct StableHash(mg_core::fnv::Fnv1a);

impl StableHash {
    fn new() -> Self {
        Self(mg_core::fnv::Fnv1a::new())
    }

    fn raw(&mut self, bytes: &[u8]) {
        self.0.write(bytes);
    }

    fn u64(&mut self, v: u64) {
        self.raw(&v.to_le_bytes());
    }

    fn bytes(&mut self, bytes: &[u8]) {
        self.u64(bytes.len() as u64);
        self.raw(bytes);
    }

    fn str(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }

    fn u64s(&mut self, values: &[u64]) {
        self.u64(values.len() as u64);
        for &v in values {
            self.u64(v);
        }
    }

    fn path(&mut self, p: &std::path::Path) {
        self.bytes(p.as_os_str().as_encoded_bytes());
    }

    fn finish(self) -> u64 {
        self.0.finish()
    }
}

/// The stamps of `scripts` (the module's) and of what they reach.
fn stamps_from(
    module: &Module,
    mut scripts: Vec<ResKey>,
) -> std::collections::HashMap<ResKey, u64> {
    use std::collections::HashMap;
    let mut at: HashMap<ResKey, usize> = HashMap::with_capacity(scripts.len());
    scripts.retain(|k| at.insert(*k, at.len()).is_none());
    // Each script's own part (its text, the names it includes in order)
    // and the module's scripts it includes (those reached added as they
    // are found).
    let mut local = Vec::with_capacity(scripts.len());
    let mut edges: Vec<Vec<usize>> = Vec::with_capacity(scripts.len());
    let mut next_script = 0;
    while let Some(&key) = scripts.get(next_script) {
        next_script += 1;
        let source = module.get(&key).unwrap_or_default();
        let mut h = StableHash::new();
        h.bytes(source);
        let mut to = Vec::new();
        for r in crate::refs::script_includes(key, source) {
            let name = r.target.to_lowercase();
            h.str(&name.to_string());
            let include = ResKey::new(name, ResType::NSS);
            let i = match at.get(&include) {
                Some(&i) => i,
                None if module.contains(&include) => {
                    at.insert(include, scripts.len());
                    scripts.push(include);
                    scripts.len() - 1
                }
                None => continue,
            };
            to.push(i);
        }
        local.push(h.finish());
        edges.push(to);
    }
    // Tarjan's components, without recursion (an include chain may be
    // long): each is complete after every one it reaches, so is stamped
    // after them.
    let n = scripts.len();
    const NONE: usize = usize::MAX;
    let (mut index, mut low) = (vec![NONE; n], vec![0; n]);
    let mut on_stack = vec![false; n];
    let mut component = vec![NONE; n];
    let mut component_stamps: Vec<u64> = Vec::new();
    let (mut stack, mut next) = (Vec::new(), 0);
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        let mut calls: Vec<(usize, usize)> = Vec::new();
        macro_rules! enter {
            ($v:expr) => {{
                let v = $v;
                index[v] = next;
                low[v] = next;
                next += 1;
                stack.push(v);
                on_stack[v] = true;
                calls.push((v, 0));
            }};
        }
        enter!(root);
        while let Some(&mut (v, ref mut edge)) = calls.last_mut() {
            if let Some(&w) = edges[v].get(*edge) {
                *edge += 1;
                if index[w] == NONE {
                    enter!(w);
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            calls.pop();
            if let Some(&(parent, _)) = calls.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] != index[v] {
                continue;
            }
            let mut members = Vec::new();
            while let Some(w) = stack.pop() {
                on_stack[w] = false;
                component[w] = component_stamps.len();
                members.push(w);
                if w == v {
                    break;
                }
            }
            let mut own: Vec<u64> = members.iter().map(|&m| local[m]).collect();
            let mut below: Vec<u64> = (members.iter().flat_map(|&m| &edges[m]))
                .filter(|&&w| component[w] != component_stamps.len())
                .map(|&w| component_stamps[component[w]])
                .collect();
            own.sort_unstable();
            below.sort_unstable();
            below.dedup();
            let mut h = StableHash::new();
            h.u64s(&own);
            h.u64s(&below);
            component_stamps.push(h.finish());
        }
    }
    scripts.iter().enumerate().map(|(i, k)| (*k, component_stamps[component[i]])).collect()
}

/// Why a script is compiled by [`compile_changed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Why {
    /// Nothing is remembered of it: the first time Moonglow compiles it
    /// here (it has a compiled script, which is another's or older).
    NotCompiledHere,
    /// The script or something it includes changed since it was compiled.
    SourceChanged,
    /// Its compiled script is not the one Moonglow made: another tool
    /// compiled it, or it was changed.
    CompiledElsewhere,
    /// It has no compiled script.
    NoCompiledScript,
    /// Debug files are wanted and it has none.
    NoDebugFile,
    /// The user named it.
    Asked,
}

impl Why {
    /// A short name, as `mg --json` says it.
    pub fn id(self) -> &'static str {
        match self {
            Why::NotCompiledHere => "not-compiled-here",
            Why::SourceChanged => "source-changed",
            Why::CompiledElsewhere => "compiled-elsewhere",
            Why::NoCompiledScript => "no-compiled-script",
            Why::NoDebugFile => "no-debug-file",
            Why::Asked => "asked",
        }
    }

    /// What it says in a sentence, to follow the script's name.
    pub fn says(self) -> &'static str {
        match self {
            Why::NotCompiledHere => "Moonglow hadn't compiled it before",
            Why::SourceChanged => "it or something it includes changed",
            Why::CompiledElsewhere => {
                "its compiled script wasn't Moonglow's (another tool made it)"
            }
            Why::NoCompiledScript => "it had no compiled script",
            Why::NoDebugFile => "it had no debug file",
            Why::Asked => "it was asked for",
        }
    }
}

/// What Compile All remembers of the scripts it compiled, to pass over
/// those that need no compiling again: for each, the stamp of what it was
/// compiled from ([`script_stamps`]) and of the compiled script it made
/// (0: none, an include file), and what all of it was made with (the
/// compiler, its settings, the game data: another, and nothing holds).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Remembered {
    pub made_with: u64,
    pub scripts: std::collections::HashMap<ResKey, (u64, u64)>,
}

impl Remembered {
    fn compiled_stamp(module: &Module, script: &ResKey) -> u64 {
        let Some(ncs) = module.get(&ResKey::new(script.resref, ResType::NCS)) else { return 0 };
        let mut h = StableHash::new();
        h.bytes(ncs);
        h.finish().max(1)
    }

    /// Whether `script` is to be compiled: it, or what it includes, is not
    /// as it was (`stamps`: the module's now), or its compiled script is
    /// not the one that was made of it (gone, or another program's).
    pub fn stale(
        &self,
        module: &Module,
        stamps: &std::collections::HashMap<ResKey, u64>,
        script: &ResKey,
    ) -> bool {
        self.why_stale(module, stamps, script).is_some()
    }

    /// Why `script` is to be compiled ([`Remembered::stale`]), if it is.
    pub fn why_stale(
        &self,
        module: &Module,
        stamps: &std::collections::HashMap<ResKey, u64>,
        script: &ResKey,
    ) -> Option<Why> {
        let now_ncs = Remembered::compiled_stamp(module, script);
        let (Some((source, compiled)), Some(now)) = (self.scripts.get(script), stamps.get(script))
        else {
            return Some(if now_ncs == 0 { Why::NoCompiledScript } else { Why::NotCompiledHere });
        };
        if source != now {
            Some(Why::SourceChanged)
        } else if *compiled == now_ncs {
            None
        } else if now_ncs == 0 {
            Some(Why::NoCompiledScript)
        } else {
            Some(Why::CompiledElsewhere)
        }
    }

    /// Notes `script` as compiled, in `module` as it is after, from what
    /// `stamps` says of it.
    pub fn note(
        &mut self,
        module: &Module,
        stamps: &std::collections::HashMap<ResKey, u64>,
        script: ResKey,
    ) {
        if let Some(stamp) = stamps.get(&script) {
            let compiled = Remembered::compiled_stamp(module, &script);
            self.scripts.insert(script, (*stamp, compiled));
        }
    }

    /// The file that keeps what is remembered of the module at `module`,
    /// in `dir` (Moonglow's own folder, not the module's: nothing is
    /// written into a builder's repository or module folder).
    /// Named by the module's path's SHA-1, which every release of
    /// Moonglow makes alike (Rust's own hasher may change from one
    /// compiler to the next, and a module was then built afresh).
    pub fn file(dir: &std::path::Path, module: &std::path::Path) -> std::path::PathBuf {
        let module = &settled(module);
        let digest = mg_core::sha1::sha1(module.as_os_str().as_encoded_bytes());
        let name = module.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        dir.join(format!("{name}-{}.json", mg_core::sha1::hex(&digest[..8])))
    }

    /// What is kept in `dir` of the module at `module`, if it was made
    /// with the same (`made_with`); else nothing, to be made with it.
    pub fn kept(
        dir: Option<&std::path::Path>,
        module: Option<&std::path::Path>,
        made_with: u64,
    ) -> Remembered {
        let kept = dir.zip(module).and_then(|(d, m)| Remembered::read(&Remembered::file(d, m)));
        match kept {
            Some(kept) if kept.made_with == made_with => kept,
            _ => Remembered { made_with, ..Default::default() },
        }
    }

    /// What `path` keeps, if it can be read.
    pub fn read(path: &std::path::Path) -> Option<Remembered> {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        let mut out = Remembered { made_with: v.get("made_with")?.as_u64()?, ..Default::default() };
        for (name, stamps) in v.get("scripts")?.as_object()? {
            let key = ResKey::parse(name, ResType::NSS)?;
            out.scripts.insert(key, (stamps.get(0)?.as_u64()?, stamps.get(1)?.as_u64()?));
        }
        Some(out)
    }

    pub fn write(&self, path: &std::path::Path) -> std::io::Result<()> {
        let scripts: serde_json::Map<String, serde_json::Value> = (self.scripts.iter())
            .map(|(k, (a, b))| (k.resref.to_string(), serde_json::json!([a, b])))
            .collect();
        let v = serde_json::json!({ "made_with": self.made_with, "scripts": scripts });
        // (Whole or not at all: a crash while it is written does not
        // leave half of it, read as nothing kept and every script built
        // afresh.)
        crate::write_replacing(path, &serde_json::to_vec(&v)?)
    }
}

/// Moonglow's data folder: `$MOONGLOW_DATA_DIR` where it is set (the
/// folder itself, on every system: the tests' own, which on macOS can't
/// be moved otherwise without moving the game), else
/// `$XDG_DATA_HOME/moonglow` (else `~/.local/share/moonglow`) on Linux,
/// `~/Library/Application Support/Moonglow` on macOS, `%APPDATA%\Moonglow`
/// on Windows.
pub fn data_dir() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = env("MOONGLOW_DATA_DIR") {
        return Some(dir);
    }
    if cfg!(windows) {
        env("APPDATA").map(|d| d.join("Moonglow"))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support/Moonglow"))
    } else {
        env("XDG_DATA_HOME")
            .or_else(|| env("HOME").map(|h| h.join(".local/share")))
            .map(|d| d.join("moonglow"))
    }
}

/// Moonglow's cache folder, for what it makes on the user's machine and can
/// make again (the game's shaders compiled): `$MOONGLOW_CACHE_DIR` where it
/// is set (as [`data_dir`]'s `MOONGLOW_DATA_DIR`), else
/// `$XDG_CACHE_HOME/moonglow` (else `~/.cache/moonglow`) on Linux,
/// `~/Library/Caches/Moonglow` on macOS, `%LOCALAPPDATA%\Moonglow\cache`
/// on Windows.
pub fn cache_dir() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = env("MOONGLOW_CACHE_DIR") {
        return Some(dir);
    }
    if cfg!(windows) {
        env("LOCALAPPDATA").map(|d| d.join("Moonglow").join("cache"))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Caches/Moonglow"))
    } else {
        env("XDG_CACHE_HOME")
            .or_else(|| env("HOME").map(|h| h.join(".cache")))
            .map(|d| d.join("moonglow"))
    }
}

/// Where the game's shaders, compiled, are kept between runs
/// ([`cache_dir`]'s `shaders`): one folder for every program that draws
/// or checks them (the window's views, Verify's `shader-compile` in the
/// window and in `mg verify`, Moonglow Viewer's previews, which pass it to
/// `mg_render::Renderer::set_shader_cache`), so each passes over what
/// another compiled. An entry is named by the release that made it, so
/// two releases keep theirs apart; one no program has read for a month
/// is removed as the folder is opened ([`mg_shader::ProgramCache::new`]).
pub fn shader_cache_dir() -> Option<std::path::PathBuf> {
    cache_dir().map(|d| d.join("shaders"))
}

/// A folder of this run's own, for a file written for a moment or handed to
/// another program (a script for the external editor, a page to print, a
/// round trip's copy): in `$MOONGLOW_SCRATCH_DIR` where it is set (the
/// workspace's tests), else in the user's cache folder (`scratch`), else in
/// the system's temporary folder, named so that no other user of the machine
/// can guess it, made new (never one that was there) and, on Unix, open to
/// the user alone. One a run, made when first asked for (again if it was
/// taken away). Under the cache folder, the runs' folders older than a week
/// are taken away. A name anyone could guess in the temporary folder, which
/// every user writes to, let another plant a file or a link there first.
pub fn own_scratch_dir() -> std::io::Result<std::path::PathBuf> {
    static DIR: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);
    let mut kept = DIR.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(dir) = kept.as_ref().filter(|d| d.is_dir()) {
        return Ok(dir.clone());
    }
    // (This crate's own tests write under `target/test-output/`, never in
    // the user's cache, and sweep nothing there.)
    #[cfg(test)]
    let base = {
        let base = mg_testkit::test_output().join("mg-module-own-scratch");
        std::fs::create_dir_all(&base)?;
        base
    };
    #[cfg(not(test))]
    let base = {
        // (`MOONGLOW_SCRATCH_DIR` is the workspace's tests': `.cargo/config.toml`
        // sets it under `target/test-output/`, so a test run leaves nothing in
        // the user's cache.)
        let base = match std::env::var_os("MOONGLOW_SCRATCH_DIR").filter(|v| !v.is_empty()) {
            Some(dir) => Some(std::path::PathBuf::from(dir)),
            None => cache_dir().map(|cache| cache.join("scratch")),
        };
        match base {
            Some(base) => {
                std::fs::create_dir_all(&base)?;
                sweep_scratch(&base, std::time::Duration::from_secs(7 * 24 * 3600));
                base
            }
            None => std::env::temp_dir(),
        }
    };
    let dir = new_private_dir(&base)?;
    *kept = Some(dir.clone());
    Ok(dir)
}

/// A new folder in `base`, of a name no one can guess, made there (never
/// one that was) and on Unix open to the user alone.
pub(crate) fn new_private_dir(base: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    use std::hash::{BuildHasher, Hasher};
    let mut last = None;
    for attempt in 0..8u32 {
        // (Of the process's random keys, its number, the time and the
        // attempt: not the number alone, which anyone can see.)
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u32(std::process::id());
        h.write_u32(attempt);
        h.write_u128(std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos()));
        let dir = base.join(format!("moonglow-{:016x}", h.finish()));
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        match builder.create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("no folder of its own could be made")))
}

/// Takes away the runs' folders in `base` (`moonglow-…`) last changed more
/// than `age` ago.
fn sweep_scratch(base: &std::path::Path, age: std::time::Duration) {
    let Ok(entries) = std::fs::read_dir(base) else { return };
    for e in entries.flatten() {
        let old = (e.metadata().ok())
            .filter(|m| m.is_dir())
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|since| since > age);
        if old && e.file_name().to_string_lossy().starts_with("moonglow-") {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Where the window and `mg compile` both keep what they remember of the
/// scripts they compiled ([`Remembered`]): one folder, so each passes over
/// what the other compiled.
pub fn compiled_dir() -> Option<std::path::PathBuf> {
    data_dir().map(|d| d.join("compiled"))
}

/// A layer of the user's content, which may change on disk (the
/// install's own folders don't).
pub fn user_content(l: &mg_resman::Layer) -> bool {
    use mg_resman::priority as p;
    p::is_hak(l.priority)
        || matches!(
            l.priority,
            p::OVERRIDE | p::DEVELOPMENT | p::DEVELOPMENT_USER | p::PORTRAITS_USER
        )
}

/// A module's path as both the window and `mg` know it, however it was
/// named to them: a nasher project by its folder (named by its
/// `nasher.cfg` or not).
pub(crate) fn settled(module: &std::path::Path) -> std::path::PathBuf {
    let module = match module.file_name() {
        Some(n) if n == "nasher.cfg" => module.parent().unwrap_or(module),
        _ => module,
    };
    // (`proj/nasher.cfg` given as `nasher.cfg`: the folder it is in.)
    let module = if module.as_os_str().is_empty() { std::path::Path::new(".") } else { module };
    std::fs::canonicalize(module).unwrap_or_else(|_| module.to_path_buf())
}

/// What a module's compiled scripts are made with, as one number
/// ([`Remembered::made_with`]): the module's place, the compiler (the
/// built-in one, or an external one with its settings), the game and the
/// haks and content folders as they were read. Another, and every script
/// is compiled again.
pub fn made_with(
    module: Option<&std::path::Path>,
    external: Option<&ExternalCompiler>,
    game: Option<&std::path::Path>,
    resman: &ResMan,
) -> u64 {
    let mut h = StableHash::new();
    match module.map(settled) {
        Some(m) => {
            h.raw(&[1]);
            h.path(&m);
        }
        None => h.raw(&[0]),
    }
    h.str(&format!("{external:?}"));
    match game {
        Some(g) => {
            h.raw(&[1]);
            h.path(g);
        }
        None => h.raw(&[0]),
    }
    for l in resman.layers().iter().filter(|l| user_content(l)) {
        h.str(&l.label);
        h.u64(l.fingerprint);
    }
    h.finish()
}

/// One pass of [`compile_changed`].
#[derive(Debug, Clone)]
pub struct Pass {
    /// The scripts compiled, in the module's order.
    pub results: Vec<ScriptResult>,
    /// What is remembered after it: to keep ([`Remembered::write`]).
    pub now: Remembered,
    /// How many scripts the module has to compile, those passed over too.
    pub scripts: usize,
    /// Why each script of `results` was compiled.
    pub why: std::collections::HashMap<ResKey, Why>,
}

/// Compiles the scripts that are not as `known` remembers them (`only`:
/// those named instead, whatever is remembered), storing each `.ncs` in
/// `module`. Those compiled are remembered as they are after; one that
/// failed is tried again next time. With `debug`, each gets its debug
/// file (`.ndb`) too, and a compiled script that has none is compiled
/// again for it.
pub fn compile_changed(
    module: &mut Module,
    resman: &ResMan,
    external: Option<&ExternalCompiler>,
    known: &Remembered,
    only: Option<Vec<ResKey>>,
    debug: bool,
) -> Pass {
    compile_changed_each(module, resman, external, known, only, debug, &|_, _| true)
}

/// [`compile_changed`] with the same progress and stop signal as [`compile_scripts_each`].
pub fn compile_changed_each(
    module: &mut Module,
    resman: &ResMan,
    external: Option<&ExternalCompiler>,
    known: &Remembered,
    only: Option<Vec<ResKey>>,
    debug: bool,
    each: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Pass {
    let scripts = module.keys_of(ResType::NSS).filter(|k| !skips_compiling(module, k)).count();
    let (stamps, why) = match only {
        Some(names) => {
            (script_stamps_of(module, &names), names.into_iter().map(|k| (k, Why::Asked)).collect())
        }
        None => {
            let stamps = script_stamps(module);
            let why = changed_of(module, known, &stamps, debug);
            (stamps, why)
        }
    };
    let names: Vec<ResKey> = why.iter().map(|(k, _)| *k).collect();
    let why: std::collections::HashMap<ResKey, Why> = why.into_iter().collect();
    let results = compile_named_each(module, resman, &names, external, debug, each);
    let mut now = known.clone();
    for r in &results {
        match r.result {
            Ok(()) => now.note(module, &stamps, r.script),
            Err(_) => _ = now.scripts.remove(&r.script),
        }
    }
    Pass { results, now, scripts, why }
}

/// What a compile did to a stored file (a compiled script or a debug file).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// There is none, before or after.
    None,
    /// There was none; now there is.
    New,
    /// Its bytes differ from what was there.
    Changed,
    /// The same bytes as before.
    Same,
}

impl Change {
    fn of(before: Option<&[u8]>, after: Option<&[u8]>) -> Change {
        match (before, after) {
            (None, None) => Change::None,
            (None, Some(_)) => Change::New,
            (Some(b), Some(a)) if b == a => Change::Same,
            _ => Change::Changed,
        }
    }

    /// Whether the file is new or its bytes differ.
    pub fn is_changed(self) -> bool {
        matches!(self, Change::New | Change::Changed)
    }
}

/// What one compile of a script was for and did.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub script: ResKey,
    pub why: Why,
    /// The compiler's message (its first line), if it failed.
    pub error: Option<String>,
    /// Its compiled script (`.ncs`) and debug file (`.ndb`).
    pub compiled: Change,
    pub debug: Change,
}

impl Outcome {
    /// One line of the Log's details: the script, why, what came of it.
    pub fn line(&self) -> String {
        let name = self.script.resref;
        let why = self.why.says();
        if let Some(e) = &self.error {
            return format!("{name}: {why}; failed: {e}");
        }
        let made = match self.compiled {
            Change::None => "it makes no compiled script (an include, or no main)",
            Change::New => "compiled, a new compiled script",
            Change::Changed => "compiled again, the bytes differ",
            Change::Same => "compiled again, the same bytes",
        };
        let debug = match self.debug {
            Change::New | Change::Changed => "; its debug file changed",
            _ => "",
        };
        format!("{name}: {why}; {made}{debug}")
    }
}

/// What `pass` did to each script it compiled, those changed first, then
/// by name; `before` and `after` are the module around it.
pub fn outcomes(pass: &Pass, before: &Module, after: &Module) -> Vec<Outcome> {
    fn get<'a>(m: &'a Module, k: &ResKey, t: ResType) -> Option<&'a [u8]> {
        m.get(&ResKey::new(k.resref, t))
    }
    let mut out: Vec<Outcome> = (pass.results.iter())
        .map(|r| Outcome {
            script: r.script,
            why: pass.why.get(&r.script).copied().unwrap_or(Why::Asked),
            error: r.result.as_ref().err().map(|e| e.message.lines().next().unwrap_or("").into()),
            compiled: Change::of(
                get(before, &r.script, ResType::NCS),
                get(after, &r.script, ResType::NCS),
            ),
            debug: Change::of(
                get(before, &r.script, ResType::NDB),
                get(after, &r.script, ResType::NDB),
            ),
        })
        .collect();
    out.sort_by_key(|o| (!o.compiled.is_changed(), o.script.resref.to_string().to_lowercase()));
    out
}

/// The module's scripts that [`compile_changed`] compiles: those not as
/// `known` remembers them (changed, they or what they include, or their
/// compiled script not the one made of them), and with `debug` those
/// without a debug file; not those a nasher project's target leaves
/// uncompiled.
pub fn changed(module: &Module, known: &Remembered, debug: bool) -> Vec<ResKey> {
    (changed_of(module, known, &script_stamps(module), debug).into_iter()).map(|(k, _)| k).collect()
}

fn changed_of(
    module: &Module,
    known: &Remembered,
    stamps: &std::collections::HashMap<ResKey, u64>,
    debug: bool,
) -> Vec<(ResKey, Why)> {
    (module.keys_of(ResType::NSS))
        .filter(|k| !skips_compiling(module, k))
        .filter_map(|k| {
            let made = |t| module.contains(&ResKey::new(k.resref, t));
            let no_debug_file = debug && made(ResType::NCS) && !made(ResType::NDB);
            let why =
                known.why_stale(module, stamps, k).or(no_debug_file.then_some(Why::NoDebugFile))?;
            Some((*k, why))
        })
        .collect()
}

/// The sources that have no compiled script and that a build compiles
/// (not those a nasher project's target leaves uncompiled): a project's,
/// whose compiled scripts are build output, which the window compiles as
/// it opens one and `mg verify` before it looks.
pub fn uncompiled(module: &Module) -> Vec<ResKey> {
    module
        .keys_of(ResType::NSS)
        .filter(|k| !module.contains(&ResKey::new(k.resref, ResType::NCS)))
        .filter(|k| !skips_compiling(module, k))
        .copied()
        .collect()
}

/// A project's sources compiled into `module`, in memory, for what checks
/// it (Verify Module, `mg verify`): its compiled scripts are build output,
/// so a reference to a script its build compiles is satisfied by a source
/// that compiles, and one that doesn't stays not compiled. Nothing for a
/// module that isn't a project. How many didn't compile.
pub fn compiled_for_checks(module: &mut Module, resman: &ResMan) -> usize {
    if module.project.is_none() {
        return 0;
    }
    let names = uncompiled(module);
    if names.is_empty() {
        return 0;
    }
    let pass = compile_changed(module, resman, None, &Remembered::default(), Some(names), false);
    pass.results.iter().filter(|r| r.result.is_err()).count()
}

/// A nasher project's target leaves the script uncompiled.
fn skips_compiling(module: &Module, k: &ResKey) -> bool {
    module.project.as_ref().is_some_and(|p| {
        let target = p.target();
        !target.skip_compile.is_empty() && target.skips_compiling(&k.to_string())
    })
}

/// [`compile_scripts_with`] for the scripts named.
pub fn compile_named_scripts(
    module: &mut Module,
    resman: &ResMan,
    names: &[ResKey],
    external: Option<&ExternalCompiler>,
) -> Vec<ScriptResult> {
    compile_named_with(module, resman, names, external, false)
}

/// [`compile_named_scripts`]; with `debug`, each script's debug file
/// (`.ndb`) is made and stored beside its compiled script, as Aurora's
/// Generate Debug Information does. (An external compiler makes one or
/// not by its own settings.)
pub fn compile_named_with(
    module: &mut Module,
    resman: &ResMan,
    names: &[ResKey],
    external: Option<&ExternalCompiler>,
    debug: bool,
) -> Vec<ScriptResult> {
    compile_named_each(module, resman, names, external, debug, &|_, _| true)
}

/// Run one compiler per chunk, keeping its cache. Each worker fills its
/// own part of the output in input order, so no sort or lock is needed.
pub(crate) fn compile_each<I: Sync, O: Send, F: FnMut(&I) -> O>(
    inputs: &[I],
    each: &(dyn Fn(usize, usize) -> bool + Sync),
    compiler: impl Fn() -> F + Sync,
) -> Vec<O> {
    use rayon::prelude::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
    let total = inputs.len();
    let (done, stop) = (AtomicUsize::new(0), AtomicBool::new(false));
    let chunk = total.div_ceil(rayon::current_num_threads()).max(1);
    inputs
        .par_chunks(chunk)
        .flat_map_iter(|part| {
            let mut one = compiler();
            let (stop, done) = (&stop, &done);
            part.iter().map_while(move |item| {
                if stop.load(Relaxed) || !each(done.load(Relaxed), total) {
                    stop.store(true, Relaxed);
                    return None;
                }
                let result = one(item);
                done.fetch_add(1, Relaxed);
                Some(result)
            })
        })
        .collect()
}

fn compile_named_each(
    module: &mut Module,
    resman: &ResMan,
    names: &[ResKey],
    external: Option<&ExternalCompiler>,
    debug: bool,
    each: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Vec<ScriptResult> {
    if names.is_empty() {
        return Vec::new();
    }
    if let Some(external) = external {
        return compile_externally(module, resman, external, names, each);
    }
    let snapshot: &Module = module;
    let results: Vec<Compiled> = compile_each(names, each, || {
        let resolve = |name: &str, t: ResType| {
            let k = ResKey::parse(name, t)?;
            snapshot
                .get(&k)
                .map(<[u8]>::to_vec)
                .or_else(|| resman.get(&k).ok().map(|d| d.into_owned()))
        };
        let mut c = Compiler::new(resolve);
        c.set_debug_output(debug);
        move |k: &ResKey| {
            let name = k.resref.to_lowercase().to_string();
            let result = match c.compile(&name) {
                Ok(out) => Ok((out.ncs, out.ndb, out.warnings)),
                // An include file (no `main`, no
                // `StartingConditional`): nothing to compile or to
                // store, as Aurora skips it. It is checked where it
                // is included: on its own it may lean on what its
                // includer brings. (Aurora compiles an include's
                // entry point as it: said.)
                Err(_)
                    if snapshot
                        .get(k)
                        .is_some_and(|src| !mg_script::outline::has_entry_point(src)) =>
                {
                    Ok((Vec::new(), None, c.passed_over(&name)))
                }
                Err(e) => Err(e),
            };
            (*k, result)
        }
    });
    results
        .into_iter()
        .map(|(k, r)| {
            let mut warnings = Vec::new();
            let result = r.map(|(ncs, ndb, said)| {
                warnings = said;
                if !ncs.is_empty() {
                    module.set(ResKey::new(k.resref, ResType::NCS), ncs);
                    if let Some(ndb) = ndb {
                        module.set(ResKey::new(k.resref, ResType::NDB), ndb);
                    }
                }
            });
            ScriptResult { script: k, result, warnings }
        })
        .collect()
}

/// The module's scripts a compiler may read compiling `names`, written out
/// for an external one (rather than every script the module has, at each
/// compile): those, what they include however indirectly, and the
/// module's own `nwscript` (the compilers read the game's functions from
/// it). Includes are followed through the haks' and the game's scripts
/// too (`resman`), as the compiler reads them: a game include may include
/// one the module has its own of. An include is any quoted name after
/// `include` on a line, a `.nss` on it dropped: more than a compiler
/// reads, never less.
fn sources_read(
    module: &Module,
    resman: &ResMan,
    names: &[ResKey],
    edited: Option<(ResKey, &[u8])>,
) -> std::collections::HashSet<ResKey> {
    let script = |name: &str| {
        let name = mg_core::text::strip_suffix_ascii_ci(name.trim(), ".nss");
        mg_core::ResRef::from_str(name).ok().map(|r| ResKey::new(r.to_lowercase(), ResType::NSS))
    };
    let mut needed: std::collections::HashSet<ResKey> = names.iter().copied().collect();
    needed.extend(script("nwscript").filter(|k| module.contains(k)));
    // Every script looked at, the module's and the others'.
    let mut seen = needed.clone();
    let mut todo: Vec<ResKey> = needed.iter().copied().collect();
    while let Some(key) = todo.pop() {
        let source = match module.get(&key) {
            _ if edited.is_some_and(|(k, _)| k == key) => {
                std::borrow::Cow::Borrowed(edited.expect("just matched").1)
            }
            Some(own) => std::borrow::Cow::Borrowed(own),
            None => match resman.get(&key) {
                Ok(other) => other,
                Err(_) => continue,
            },
        };
        let text = String::from_utf8_lossy(&source).to_lowercase();
        for line in text.lines() {
            for (at, _) in line.match_indices("include") {
                let Some(include) = line[at..].split('"').nth(1).and_then(script) else {
                    continue;
                };
                if seen.insert(include) {
                    if module.contains(&include) {
                        needed.insert(include);
                    }
                    todo.push(include);
                }
            }
        }
    }
    needed
}

/// What an external compiler is given to compile `names`: those, and the
/// module's scripts they include however indirectly ([`sources_read`]),
/// each by its name (lower case) with its text; with `edited` (a script
/// and its text as in its editor, not yet the module's) that text in
/// place of the module's, its includes read from it.
pub fn external_sources<'a>(
    module: &'a Module,
    resman: &ResMan,
    names: &[ResKey],
    edited: Option<(ResKey, &'a [u8])>,
) -> Vec<(String, &'a [u8])> {
    let needed = sources_read(module, resman, names, edited);
    let name = |k: &ResKey| k.resref.to_lowercase().to_string();
    let mut out: Vec<(String, &[u8])> = (module.keys_of(ResType::NSS))
        .filter(|k| needed.contains(*k) && edited.is_none_or(|(e, _)| e != **k))
        .filter_map(|k| Some((name(k), module.get(k)?)))
        .collect();
    out.extend(edited.map(|(k, text)| (name(&k), text)));
    out
}

/// Compiles `names` with an external compiler, storing what it made in the
/// module. A script it made nothing of is an error with what it said,
/// unless it is an include file. A compiler that can't be run is said
/// once, of the first script.
fn compile_externally(
    module: &mut Module,
    resman: &ResMan,
    external: &ExternalCompiler,
    names: &[ResKey],
    each: &dyn Fn(usize, usize) -> bool,
) -> Vec<ScriptResult> {
    let name = |k: &ResKey| k.resref.to_lowercase().to_string();
    let made = {
        let sources = external_sources(module, resman, names, None);
        external.compile_each(&sources, &names.iter().map(name).collect::<Vec<_>>(), each)
    };
    let made = match made {
        Ok(made) => made,
        Err(e) => {
            let message = format!("External compiler: {e}. Nothing was compiled");
            let result = Err(CompileError { code: -1, message });
            return vec![ScriptResult { script: names[0], result, warnings: Vec::new() }];
        }
    };
    names
        .iter()
        .zip(made)
        .map(|(k, outcome)| {
            let include =
                || module.get(k).is_some_and(|src| !mg_script::outline::has_entry_point(src));
            let result = match outcome.ncs {
                Some(ncs) => {
                    module.set(ResKey::new(k.resref, ResType::NCS), ncs);
                    if let Some(ndb) = outcome.ndb {
                        module.set(ResKey::new(k.resref, ResType::NDB), ndb);
                    }
                    Ok(())
                }
                None if include() => Ok(()),
                None => Err(CompileError { code: -1, message: outcome.message }),
            };
            ScriptResult { script: *k, result, warnings: Vec::new() }
        })
        .collect()
}

/// Build › Compile › Encounters: every encounter's creature list (the
/// module's encounter blueprints and the encounters placed in its areas)
/// given the challenge rating and appearance of the creature blueprints it
/// names (`creature` reads one: the module's, else the game's); an entry
/// whose creature does not exist is removed, as Aurora does. Returns how
/// many creature entries changed.
pub fn compile_encounters(
    module: &mut Module,
    creature: &dyn Fn(mg_core::ResRef) -> Option<mg_gff::Struct>,
) -> usize {
    use mg_gff::{Gff, Struct, Value};
    let refresh = |list: &mut Vec<Struct>| -> usize {
        let before = list.len();
        list.retain(|e| e.resref("ResRef").and_then(creature).is_some());
        let mut changed = before - list.len();
        for entry in list.iter_mut() {
            let Some(bp) = entry.resref("ResRef").and_then(creature) else { continue };
            let mut touched = false;
            if let Some(cr) = bp.float("ChallengeRating")
                && entry.float("CR") != Some(cr)
            {
                entry.set("CR", Value::Float(cr));
                touched = true;
            }
            if let Some(Value::Word(a)) = bp.get("Appearance_Type").cloned()
                && entry.integer("Appearance") != Some(i64::from(a))
            {
                entry.set("Appearance", Value::Int(i32::from(a)));
                touched = true;
            }
            changed += usize::from(touched);
        }
        changed
    };
    let mut changed = 0;
    let keys: Vec<mg_resman::ResKey> = module
        .keys()
        .filter(|k| matches!(k.restype, ResType::UTE | ResType::GIT))
        .copied()
        .collect();
    for key in keys {
        let Some(mut gff) = module.get(&key).and_then(|d| Gff::read(d).ok()) else { continue };
        let before = changed;
        if key.restype == ResType::UTE {
            if let Some(list) = gff.root.list_mut("CreatureList") {
                changed += refresh(list);
            }
        } else if let Some(encounters) = gff.root.list_mut("Encounter List") {
            for e in encounters {
                if let Some(list) = e.list_mut("CreatureList") {
                    changed += refresh(list);
                }
            }
        }
        if changed != before
            && let Ok(data) = gff.to_bytes()
        {
            module.set(key, data);
        }
    }
    changed
}

/// Build › Compile › Creature CR: every creature blueprint's
/// `ChallengeRating` recalculated as Aurora does
/// ([`GameData::challenge`](mg_rules::GameData::challenge)), its gear read
/// with `item` (the module's item blueprints, else the game's). Returns how
/// many changed.
pub fn compile_creature_cr(
    module: &mut Module,
    game: &mg_rules::GameData,
    item: &dyn Fn(mg_core::ResRef) -> Option<mg_gff::Struct>,
) -> usize {
    use mg_gff::{Gff, Value};
    let keys: Vec<ResKey> = module.keys_of(ResType::UTC).copied().collect();
    let mut changed = 0;
    for key in keys {
        let Some(mut gff) = module.get(&key).and_then(|d| Gff::read(d).ok()) else { continue };
        let mut sheet = mg_rules::CreatureSheet::from_gff(&gff.root);
        sheet.gear_value = game.gear_value(&gff.root, item);
        let rating = game.challenge(&sheet).rating;
        if gff.root.float("ChallengeRating") == Some(rating) {
            continue;
        }
        gff.root.set("ChallengeRating", Value::Float(rating));
        if let Ok(data) = gff.to_bytes() {
            module.set(key, data);
            changed += 1;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use mg_core::ResRef;
    use mg_resman::{LayerClass, MemContainer, priority};

    use super::*;

    /// A run's own folder is a new one of a name no one can guess, open to
    /// the user alone: one named in a known way in the temporary folder
    /// (`moonglow-PID`, `moonglow-roundtrip-PID.mod`) could be made, or
    /// linked elsewhere, by another user first (the last pass's item 24).
    /// The runs' folders older than a week go; others stay.
    #[test]
    fn a_run_s_own_folder_is_new_unguessable_and_the_user_s_alone() {
        let base = mg_testkit::scratch_dir("build-own-scratch");
        let (a, b) = (new_private_dir(&base).unwrap(), new_private_dir(&base).unwrap());
        assert_ne!(a, b);
        assert!(a.is_dir() && b.is_dir());
        let name = a.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("moonglow-") && name.len() == "moonglow-".len() + 16, "{name}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&a).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }
        // Old runs' folders swept, new ones and others left.
        let other = base.join("kept");
        std::fs::create_dir_all(&other).unwrap();
        sweep_scratch(&base, std::time::Duration::from_secs(3600));
        assert!(a.is_dir() && other.is_dir(), "an hour old at most: kept");
        sweep_scratch(&base, std::time::Duration::ZERO);
        assert!(!a.exists() && !b.exists() && other.is_dir());
    }

    fn key(s: &str, t: ResType) -> ResKey {
        ResKey::new(ResRef::from_str(s).unwrap(), t)
    }

    /// What is remembered of a compile says a script needs none while it,
    /// what it includes and its compiled script are as they were; and it
    /// is kept in a file and read back.
    #[test]
    fn what_is_remembered_says_what_to_compile() {
        let mut m = Module::new();
        let (nss, ncs) = (key("uses", ResType::NSS), key("uses", ResType::NCS));
        let inc = key("inc_a", ResType::NSS);
        m.set(inc, b"int A() { return 1; }\n".to_vec());
        m.set(nss, b"#include \"inc_a\"\nvoid main() { A(); }\n".to_vec());
        m.set(ncs, b"NCS one".to_vec());
        let stamps = script_stamps(&m);
        let mut r = Remembered { made_with: 7, ..Default::default() };
        assert!(r.stale(&m, &stamps, &nss), "nothing is remembered yet");
        r.note(&m, &stamps, nss);
        r.note(&m, &stamps, inc);
        assert!(!r.stale(&m, &stamps, &nss) && !r.stale(&m, &stamps, &inc));
        // Kept in a file, and read back the same.
        let dir = mg_testkit::scratch_dir("mg-remembered");
        let file = Remembered::file(&dir, std::path::Path::new("/modules/My Module.mod"));
        // (By the path's SHA-1, which no release of Rust changes.)
        #[cfg(unix)]
        assert_eq!(file.file_name().unwrap(), "My Module-007d7206c5c58c29.json");
        assert!(file.file_name().unwrap().to_string_lossy().starts_with("My Module-"));
        r.write(&file).unwrap();
        assert_eq!(Remembered::read(&file), Some(r.clone()));
        std::fs::remove_dir_all(&dir).unwrap();
        // Another compiled script (another program's), or none: stale.
        m.set(ncs, b"NCS two".to_vec());
        assert!(r.stale(&m, &stamps, &nss));
        m.remove(&ncs);
        assert!(r.stale(&m, &stamps, &nss));
        m.set(ncs, b"NCS one".to_vec());
        assert!(!r.stale(&m, &stamps, &nss));
        // Its include changed: stale.
        m.set(inc, b"int A() { return 2; }\n".to_vec());
        let stamps = script_stamps(&m);
        assert!(r.stale(&m, &stamps, &nss) && r.stale(&m, &stamps, &inc));
    }

    /// A script's stamp changes with its own text and with the text of
    /// what it includes, however indirectly; another script's does not.
    /// Scripts that include each other have stamps all the same.
    #[test]
    fn a_script_s_stamp_follows_what_it_includes() {
        let mut m = Module::new();
        let nss = |n: &str| key(n, ResType::NSS);
        m.set(nss("inc_a"), b"int A() { return 1; }\n".to_vec());
        m.set(nss("inc_b"), b"#include \"inc_a\"\nint B() { return A(); }\n".to_vec());
        m.set(nss("uses"), b"#include \"inc_b\"\nvoid main() { B(); }\n".to_vec());
        m.set(nss("alone"), b"#include \"nw_i0_generic\"\nvoid main() {}\n".to_vec());
        m.set(nss("loop_a"), b"#include \"loop_b\"\n".to_vec());
        m.set(nss("loop_b"), b"#include \"loop_a\"\n".to_vec());
        let before = script_stamps(&m);
        assert_eq!(before.len(), 6);
        assert_eq!(script_stamps(&m), before, "the same module, the same stamps");
        m.set(nss("inc_a"), b"int A() { return 2; }\n".to_vec());
        let after = script_stamps(&m);
        for changed in ["inc_a", "inc_b", "uses"] {
            assert_ne!(after[&nss(changed)], before[&nss(changed)], "{changed}");
        }
        for same in ["alone", "loop_a", "loop_b"] {
            assert_eq!(after[&nss(same)], before[&nss(same)], "{same}");
        }
        assert_eq!(after[&nss("loop_a")], after[&nss("loop_b")]);
        // Either of a loop changed changes both.
        m.set(nss("loop_b"), b"#include \"loop_a\"\n// more\n".to_vec());
        let looped = script_stamps(&m);
        assert_ne!(looped[&nss("loop_a")], after[&nss("loop_a")]);
    }

    /// An external compiler is given the scripts asked for and what they
    /// include (however written), and the module's `nwscript`: not the
    /// module's other scripts.
    #[test]
    fn an_external_compiler_is_given_what_the_scripts_read() {
        let mut m = Module::new();
        let nss = |n: &str| key(n, ResType::NSS);
        m.set(nss("uses"), b"#include \"inc_a\"\nvoid main() {}\n".to_vec());
        m.set(
            nss("inc_a"),
            b"  #include \"INC_B.nss\" // b\n#include \"nw_i0_generic\"\n".to_vec(),
        );
        m.set(nss("inc_b"), b"/* #include \"inc_c\" */ int B();\n".to_vec());
        m.set(nss("inc_c"), b"#include \"uses\"\n".to_vec());
        m.set(nss("other"), b"#include \"inc_d\"\nvoid main() {}\n".to_vec());
        m.set(nss("inc_d"), b"int D();\n".to_vec());
        // The game's include includes one the module has its own of.
        m.set(nss("x0_i0_match"), b"int Match();\n".to_vec());
        let mut base = MemContainer::new();
        base.insert(nss("nw_i0_generic"), &b"#include \"x0_i0_match\"\n"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        let read = |m: &Module, name: &str| -> Vec<String> {
            let mut read: Vec<String> = (sources_read(m, &rm, &[nss(name)], None).iter())
                .map(|k| k.resref.to_string())
                .collect();
            read.sort();
            read
        };
        assert_eq!(read(&m, "uses"), ["inc_a", "inc_b", "inc_c", "uses", "x0_i0_match"]);
        m.set(nss("nwscript"), b"void PrintString(string s);\n".to_vec());
        assert_eq!(read(&m, "other"), ["inc_d", "nwscript", "other"]);
    }

    /// The stamps of a few scripts are those of the whole module's, read
    /// from them and what they include alone.
    #[test]
    fn a_few_scripts_stamps_are_the_whole_module_s() {
        let mut m = Module::new();
        let nss = |n: &str| key(n, ResType::NSS);
        m.set(nss("inc_a"), b"int A() { return 1; }\n".to_vec());
        m.set(nss("inc_b"), b"#include \"inc_a\"\nint B() { return A(); }\n".to_vec());
        m.set(nss("uses"), b"#include \"inc_b\"\nvoid main() { B(); }\n".to_vec());
        m.set(nss("loop_a"), b"#include \"loop_b\"\n#include \"uses\"\n".to_vec());
        m.set(nss("loop_b"), b"#include \"loop_a\"\n".to_vec());
        m.set(nss("alone"), b"void main() {}\n".to_vec());
        let all = script_stamps(&m);
        let some = script_stamps_of(&m, &[nss("loop_b"), nss("nowhere")]);
        let mut reached: Vec<String> = some.keys().map(|k| k.resref.to_string()).collect();
        reached.sort();
        assert_eq!(reached, ["inc_a", "inc_b", "loop_a", "loop_b", "uses"]);
        for (k, stamp) in &some {
            assert_eq!(all[k], *stamp, "{k}");
        }
    }

    /// What is remembered of a nasher project is one, whether the project
    /// is named by its folder or by its `nasher.cfg`, however the path is
    /// written (the window names it by its folder, `mg compile` as given).
    #[test]
    fn a_project_named_by_its_nasher_cfg_or_its_folder_is_one() {
        let root = mg_testkit::scratch_dir("mg-settled");
        let project = root.join("proj");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("nasher.cfg"), "").unwrap();
        let dir = root.join("kept");
        let by_folder = Remembered::file(&dir, &project);
        assert_eq!(Remembered::file(&dir, &project.join("nasher.cfg")), by_folder);
        assert_eq!(Remembered::file(&dir, &root.join("proj/../proj/nasher.cfg")), by_folder);
        assert!(by_folder.file_name().unwrap().to_string_lossy().starts_with("proj-"));
        let rm = ResMan::new();
        assert_eq!(
            made_with(Some(&project.join("nasher.cfg")), None, None, &rm),
            made_with(Some(&project), None, None, &rm)
        );
        assert_ne!(Remembered::file(&dir, &root.join("other")), by_folder);
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// The scripts to compile are those not as remembered; with debug
    /// files asked for, those compiled without one too.
    #[test]
    fn changed_names_the_scripts_not_as_remembered() {
        let mut m = Module::new();
        let nss = |n: &str| key(n, ResType::NSS);
        let ncs = |n: &str| key(n, ResType::NCS);
        m.set(nss("one"), b"void main() {}\n".to_vec());
        m.set(ncs("one"), b"NCS one".to_vec());
        m.set(nss("two"), b"void main() { int n; }\n".to_vec());
        m.set(ncs("two"), b"NCS two".to_vec());
        let mut known = Remembered::default();
        let names = |m: &Module, known: &Remembered, debug| -> Vec<String> {
            let mut out: Vec<String> =
                changed(m, known, debug).iter().map(|k| k.resref.to_string()).collect();
            out.sort();
            out
        };
        assert_eq!(names(&m, &known, false), ["one", "two"], "nothing remembered");
        let stamps = script_stamps(&m);
        known.note(&m, &stamps, nss("one"));
        known.note(&m, &stamps, nss("two"));
        assert!(names(&m, &known, false).is_empty());
        assert_eq!(names(&m, &known, true), ["one", "two"], "no debug files");
        m.set(nss("two"), b"void main() { int n = 2; }\n".to_vec());
        assert_eq!(names(&m, &known, false), ["two"], "its source changed");
    }

    /// A script compiled from its editor gives the external compiler its
    /// editor's text, and what that text includes.
    #[test]
    fn an_external_compiler_is_given_an_editor_s_text() {
        let mut m = Module::new();
        let nss = |n: &str| key(n, ResType::NSS);
        m.set(nss("uses"), b"#include \"inc_a\"\nvoid main() {}\n".to_vec());
        m.set(nss("inc_a"), b"int A();\n".to_vec());
        m.set(nss("inc_b"), b"int B();\n".to_vec());
        m.set(nss("other"), b"void main() {}\n".to_vec());
        let rm = ResMan::new();
        let text = b"#include \"inc_b\"\nvoid main() { B(); }\n";
        let given = external_sources(&m, &rm, &[nss("uses")], Some((nss("uses"), text)));
        let mut names: Vec<&str> = given.iter().map(|(n, _)| n.as_str()).collect();
        names.sort();
        assert_eq!(names, ["inc_b", "uses"]);
        assert_eq!(given.iter().find(|(n, _)| n == "uses").unwrap().1, text);
    }

    /// Includes reached by many ways (sixty layers of two includes each
    /// including both of the next: 2^60 ways down, over a loop at the
    /// bottom) are each looked at once; a change at the bottom reaches the
    /// top, and the stamps are the same every time.
    #[test]
    fn many_ways_to_one_include_are_walked_once() {
        let mut m = Module::new();
        let nss = |n: &str| key(n, ResType::NSS);
        let layers = 60;
        for l in 0..layers {
            for side in ["a", "b"] {
                let text = if l + 1 < layers {
                    format!("#include \"d{}a\"\n#include \"d{}b\"\n// {l}{side}\n", l + 1, l + 1)
                } else {
                    format!("#include \"d{l}a\"\n#include \"d{l}b\"\n// bottom {side}\n")
                };
                m.set(nss(&format!("d{l}{side}")), text.into_bytes());
            }
        }
        let start = std::time::Instant::now();
        let before = script_stamps(&m);
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        assert_eq!(before.len(), 2 * layers);
        assert_eq!(script_stamps(&m), before);
        let bottom = format!("d{}a", layers - 1);
        m.set(nss(&bottom), b"// changed\n#include \"d59b\"\n".to_vec());
        let after = script_stamps(&m);
        for top in ["d0a", "d0b", "d30b"] {
            assert_ne!(after[&nss(top)], before[&nss(top)], "{top}");
        }
    }

    #[test]
    fn compiles_module_scripts_and_skips_includes() {
        let mut base = MemContainer::new();
        base.insert(
            key("nwscript", ResType::NSS),
            &b"#define ENGINE_NUM_STRUCTURES 0\nvoid PrintString(string s);\n"[..],
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        let mut m = Module::new();
        m.set(key("inc_greet", ResType::NSS), b"string Hi() { return \"hi\"; }\n".to_vec());
        m.set(
            key("say", ResType::NSS),
            b"#include \"inc_greet\"\nvoid main() { PrintString(Hi()); }\n".to_vec(),
        );
        m.set(key("broken", ResType::NSS), b"void main() { Nope(); }\n".to_vec());
        // An include that leans on what its includer brings (here `Hi`),
        // with a `main` commented out at its foot: not compiled on its
        // own, as Aurora skips a script without an entry point.
        m.set(
            key("inc_leans", ResType::NSS),
            b"string Twice() { return Hi() + Hi(); }\n// void main() {}\n".to_vec(),
        );

        let stopped =
            compile_scripts_each(&mut m, &rm, ScriptSelection::All, None, false, &|done, total| {
                assert_eq!((done, total), (0, 4));
                false
            });
        assert!(stopped.is_empty() && m.keys_of(ResType::NCS).next().is_none());
        let results = compile_scripts(&mut m, &rm, ScriptSelection::All);
        let summary: Vec<(String, bool)> =
            results.iter().map(|r| (r.script.to_string(), r.result.is_ok())).collect();
        assert_eq!(
            summary,
            [
                ("inc_greet.nss".into(), true),
                ("say.nss".into(), true),
                ("broken.nss".into(), false),
                ("inc_leans.nss".into(), true)
            ]
        );
        assert!(m.contains(&key("say", ResType::NCS)));
        assert!(!m.contains(&key("inc_greet", ResType::NCS)), "includes produce no bytecode");
        assert!(results[2].result.as_ref().unwrap_err().message.contains("UNDEFINED IDENTIFIER"));

        // Only what has no compiled script yet.
        let again = compile_scripts(&mut m, &rm, ScriptSelection::Uncompiled);
        assert_eq!(again.len(), 3, "the includes and the broken script");
    }

    /// An include's `main` that Aurora's Build would compile as the
    /// script is warned of (the owner's ruling of 2026-11-26: Moonglow
    /// keeps the script's own): a condition's include, and a script that
    /// is only the `#include`, which is passed over with the warning.
    #[test]
    fn an_includes_main_that_aurora_compiles_is_warned_of() {
        let mut base = MemContainer::new();
        base.insert(
            key("nwscript", ResType::NSS),
            &b"#define ENGINE_NUM_STRUCTURES 0\nvoid PrintString(string s);\nint TRUE = 1;\n"[..],
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        let mut m = Module::new();
        let lib = b"void Say() { PrintString(\"x\"); }\nvoid main() { Say(); }\n";
        m.set(key("inc_lib", ResType::NSS), lib.to_vec());
        m.set(
            key("cond", ResType::NSS),
            b"#include \"inc_lib\"\nint StartingConditional() { Say(); return 1; }\n".to_vec(),
        );
        m.set(key("only", ResType::NSS), b"#include \"inc_lib\"\n".to_vec());
        let results = compile_scripts(&mut m, &rm, ScriptSelection::All);
        assert!(results.iter().all(|r| r.result.is_ok()), "{results:?}");
        let said: Vec<(String, Vec<&str>)> = (results.iter())
            .map(|r| (r.script.to_string(), r.warnings.iter().map(|w| &w.message[..]).collect()))
            .collect();
        assert!(said[0].1.is_empty(), "the include compiles as itself: {said:?}");
        assert_eq!(said[1].1.len(), 1, "{said:?}");
        assert!(said[1].1[0].starts_with("inc_lib.nss(2): WARNING: inc_lib has a main"));
        assert_eq!(said[2].1.len(), 1, "{said:?}");
        assert!(said[2].1[0].contains("only has no main or StartingConditional"));
        assert!(m.contains(&key("cond", ResType::NCS)) && !m.contains(&key("only", ResType::NCS)));
        assert_eq!(distinct_warnings(&results).len(), 2);
    }

    /// Each script compiled says why: nothing remembered, its source
    /// changed, its compiled script isn't Moonglow's or is gone, no debug
    /// file, or it was asked for.
    #[test]
    fn a_compiled_script_says_why() {
        let mut base = MemContainer::new();
        base.insert(
            key("nwscript", ResType::NSS),
            &b"#define ENGINE_NUM_STRUCTURES 0\nvoid PrintString(string s);\n"[..],
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        let mut m = Module::new();
        let names = ["a_new", "a_edit", "a_other", "a_gone"];
        for n in names {
            m.set(key(n, ResType::NSS), b"void main() { PrintString(\"x\"); }\n".to_vec());
        }
        let why = |m: &mut Module, known: &Remembered, only: Option<Vec<ResKey>>, debug| {
            let pass = compile_changed(m, &rm, None, known, only, debug);
            let mut out: Vec<(String, Why)> =
                pass.why.iter().map(|(k, w)| (k.resref.to_string(), *w)).collect();
            out.sort_by_key(|(n, _)| n.clone());
            (out, pass)
        };
        // Nothing compiled yet: none has a compiled script.
        let (got, first) = why(&mut m, &Remembered::default(), None, false);
        assert!(got.iter().all(|(_, w)| *w == Why::NoCompiledScript), "{got:?}");
        assert_eq!(got.len(), 4);
        // A compiled script nothing is remembered of: another tool's.
        let (got, _) = why(&mut m, &Remembered::default(), None, false);
        assert!(got.iter().all(|(_, w)| *w == Why::NotCompiledHere), "{got:?}");
        let known = first.now;
        let (got, _) = why(&mut m, &known, None, false);
        assert!(got.is_empty(), "nothing to do: {got:?}");
        // One edited, one made by another tool, one without its compiled script.
        m.set(key("a_edit", ResType::NSS), b"void main() { PrintString(\"y\"); }\n".to_vec());
        m.set(key("a_other", ResType::NCS), b"another tool".to_vec());
        m.remove(&key("a_gone", ResType::NCS));
        let (got, _) = why(&mut m.clone(), &known, None, false);
        assert_eq!(
            got,
            [
                ("a_edit".to_string(), Why::SourceChanged),
                ("a_gone".to_string(), Why::NoCompiledScript),
                ("a_other".to_string(), Why::CompiledElsewhere),
            ]
        );
        // What came of each: the edited one's bytes differ, the other tool's
        // are replaced by the compiler's, the others' are the same.
        let before = m.clone();
        let (_, pass) = why(&mut m, &known, None, false);
        let said: Vec<(String, Change, bool)> = outcomes(&pass, &before, &m)
            .iter()
            .map(|o| (o.script.resref.to_string(), o.compiled, o.line().contains(o.why.says())))
            .collect();
        assert_eq!(
            said,
            [
                ("a_edit".into(), Change::Changed, true),
                ("a_gone".into(), Change::New, true),
                ("a_other".into(), Change::Changed, true),
            ]
        );
        let line = outcomes(&pass, &before, &m)[0].line();
        assert_eq!(
            line,
            "a_edit: it or something it includes changed; compiled again, the bytes differ"
        );
        // Debug files wanted, and none made.
        let (_, clean) = why(&mut m, &known, None, false);
        let (got, _) = why(&mut m, &clean.now, None, true);
        assert_eq!(got.len(), 4);
        assert!(got.iter().all(|(_, w)| *w == Why::NoDebugFile), "{got:?}");
        // Named: asked, whatever is remembered.
        let (got, _) = why(&mut m, &known, Some(vec![key("a_new", ResType::NSS)]), false);
        assert_eq!(got, [("a_new".to_string(), Why::Asked)]);
    }

    /// A long chain of `else if` (a generated dispatch script, as
    /// persistent worlds have) is deep for the compiler, which walks it
    /// by recursion: it compiles on a thread with the room for it.
    #[test]
    fn a_deep_script_compiles_on_a_worker_thread() {
        let mut base = MemContainer::new();
        base.insert(
            key("nwscript", ResType::NSS),
            &b"#define ENGINE_NUM_STRUCTURES 0\nvoid PrintString(string s);\n"[..],
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        let mut m = Module::new();
        let mut src =
            String::from("void main() { int n = 3;\nif (n == 0) { PrintString(\"0\"); }\n");
        for i in 1..DEEP {
            src.push_str(&format!("else if (n == {i}) {{ PrintString(\"{i}\"); }}\n"));
        }
        src.push_str("}\n");
        m.set(key("deep", ResType::NSS), src.into_bytes());
        let results = compile_scripts(&mut m, &rm, ScriptSelection::All);
        assert!(results[0].result.is_ok(), "{:?}", results[0].result);
        assert!(m.contains(&key("deep", ResType::NCS)));
    }

    const DEEP: usize = 60000;

    /// The stamps' hash by values fixed from the code as it was: a build's
    /// stamps are kept, and a changed number reads as a changed script.
    #[test]
    fn the_stamp_hash_has_fixed_values() {
        let mut h = StableHash::new();
        h.bytes(b"ncs-bytes");
        assert_eq!(h.finish(), 0x8fc3_fa34_718c_147e);
        assert_eq!(StableHash::new().finish(), 0xcbf2_9ce4_8422_2325);
        let mut h = StableHash::new();
        h.str("");
        assert_eq!(h.finish(), 0xa8c7_f832_281a_39c5);
        let mut h = StableHash::new();
        h.str("abc");
        h.u64s(&[1, 2]);
        assert_eq!(h.finish(), 0x28ee_ae52_3f1d_5133);
    }

    #[test]
    fn persisted_build_stamps_use_fixed_fnv_1a_hash() {
        let mut m = Module::new();
        m.set(key("inc_a", ResType::NSS), b"void helper() {}".to_vec());
        m.set(key("main_s", ResType::NSS), b"#include \"inc_a\"\nvoid main() {}".to_vec());
        m.set(key("main_s", ResType::NCS), b"ncs-bytes".to_vec());

        let stamps = script_stamps(&m);
        let compiled = Remembered::compiled_stamp(&m, &key("main_s", ResType::NSS));
        let mut rm = ResMan::new();
        let env_stamp = made_with(None, None, Some(std::path::Path::new("/nwn")), &rm);

        // Recompute the expected FNV-1a hashes to assert cross-compiler determinism.
        let expected_compiled = {
            let mut h = StableHash::new();
            h.bytes(b"ncs-bytes");
            h.finish().max(1)
        };
        assert_eq!(compiled, expected_compiled);
        assert_ne!(compiled, 0);
        assert_ne!(stamps[&key("main_s", ResType::NSS)], 0);
        assert_ne!(env_stamp, 0);

        // Changing include or fingerprint invalidates the corresponding stamp.
        m.set(key("inc_a", ResType::NSS), b"void helper() { int x; }".to_vec());
        let stamps_after = script_stamps(&m);
        assert_ne!(
            stamps_after[&key("main_s", ResType::NSS)],
            stamps[&key("main_s", ResType::NSS)]
        );

        rm.add(
            mg_resman::priority::HAK,
            "hak:one",
            mg_resman::LayerClass::Erf,
            MemContainer::new(),
        );
        let env_after = made_with(None, None, Some(std::path::Path::new("/nwn")), &rm);
        assert_ne!(env_after, env_stamp);
    }
}
