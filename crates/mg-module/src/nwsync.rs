//! Publishing a module's content for NWSync: the repository a web server
//! hands to players, which the game downloads before joining a server
//! (`-nwsyncurl`). Written as neverwinter.nim's `nwn_nwsync_write` writes
//! it, byte for byte in the manifest (`tests/nwsync.rs`):
//!
//! - `data/sha1/ab/cd/<sha1>`: each resource once, named by the SHA-1 of
//!   its bytes, zstd-compressed (`NSYC`);
//! - `manifests/<sha1>`: the manifest (`NSYM`, version 3): every resource's
//!   name and type, size and SHA-1, sorted by SHA-1, name and type, with
//!   resources of the same bytes listed once and mapped to the first;
//! - `manifests/<sha1>.json`: what it is (name, sizes, when);
//! - `manifests/<sha1>.origin`, where asked ([`Options::origins`], as
//!   `nwn_nwsync_write --write-origins`): each container a resource came
//!   from, by its file's name, with the resources it gave
//!   ([`mg_nwsync::origins`]), which tells a reader which of a module's
//!   haks the manifest holds;
//! - `latest`: the newest manifest's SHA-1.
//!
//! A module's manifest holds what players need: its haks' resources (the
//! first-listed hak's copy where several have one) and its talk table, but
//! not scripts' source and debug information or area comments (`nss`,
//! `ndb`, `gic`). With the module itself (for single-player modules, not
//! persistent worlds), its own resources come under the haks', and its
//! `module.ifo` without its hak list (the haks' files are in the manifest)
//! and with a UUID.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mg_core::ResType;
use mg_core::sha1::{hex, sha1};
use mg_erf::compressedbuf::{MAGIC_NSYC, compress_at};
use mg_resman::{Container, ErfContainer, GameInstall, ResKey, ResMan};

use crate::Module;

/// Types players don't need: scripts' source, their debug information and
/// areas' comments.
pub const SKIPPED: [ResType; 3] = [ResType::NSS, ResType::NDB, ResType::GIC];

/// nwn_nwsync_write's default limit on one file: 15 MB.
pub const FILE_LIMIT: u64 = 15 * 1024 * 1024;

/// What an origins file names the container a resource came from by:
/// its kind (`Erf`, `ResFile`, `ResDir`) and its file's name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Origin {
    pub kind: String,
    pub name: String,
}

impl Origin {
    /// The kind and the name of `path`'s file (the whole path where it
    /// has no name).
    pub fn of(kind: &str, path: &Path) -> Origin {
        let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
        Origin { kind: kind.to_string(), name }
    }
}

/// Where a resource's bytes are.
#[derive(Debug, Clone)]
pub enum Source {
    Erf(Arc<ErfContainer>),
    File(PathBuf),
    /// Bytes of no container: an origins file names it as a file of its
    /// own.
    Bytes(Arc<[u8]>),
    /// Bytes from the container named (the module's own resources, its
    /// talk table read from a file or a project's source).
    In(Arc<[u8]>, Arc<Origin>),
}

impl Source {
    fn read(&self, key: &ResKey) -> Result<Vec<u8>, String> {
        match self {
            Source::Erf(c) => c.read(key).map(|d| d.into_owned()).map_err(|e| e.to_string()),
            Source::File(p) => std::fs::read(p).map_err(|e| format!("{}: {e}", p.display())),
            Source::Bytes(b) | Source::In(b, _) => Ok(b.to_vec()),
        }
    }

    /// The container an origins file names for `key` from here.
    pub fn origin(&self, key: &ResKey) -> Origin {
        match self {
            Source::Erf(c) => Origin::of("Erf", &c.path),
            Source::File(p) => Origin::of("ResFile", p),
            Source::Bytes(_) => Origin { kind: "ResFile".into(), name: resource_name(key) },
            Source::In(_, o) => (**o).clone(),
        }
    }
}

/// A resource as an origins file names it: `name.ext`, a type without an
/// extension by its number (`thing.30000`), as [`mg_nwsync::haks::origin_key`]
/// reads it.
pub fn resource_name(key: &ResKey) -> String {
    let resref = key.resref.to_lowercase();
    match key.restype.extension() {
        Some(ext) => format!("{resref}.{ext}"),
        None => format!("{resref}.{}", key.restype.0),
    }
}

/// What a manifest is, beyond its resources.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// The module's own resources too (single-player distribution).
    pub with_module: bool,
    pub name: String,
    pub description: String,
    /// The module's UUID, with the module (`Mod_UUID`; made when it has
    /// none).
    pub uuid: Option<String>,
    /// Servers sharing a repository: the game removes a group's older
    /// downloads.
    pub group_id: u32,
    /// Point `latest` at it.
    pub latest: bool,
    /// The largest file allowed (`None`: no limit).
    pub limit: Option<u64>,
    /// Write data files that exist already again.
    pub force: bool,
    /// Work everything out; write nothing.
    pub dry_run: bool,
    /// The zstd level the data files are compressed at
    /// (`mg_erf::compressedbuf::LEVELS`; 0: the default, 3).
    pub level: i32,
    /// Write the manifest's origins file too (`manifests/<sha1>.origin`).
    pub origins: bool,
}

/// A manifest written.
#[derive(Debug, Clone, PartialEq)]
pub struct Written {
    /// The manifest's SHA-1: what `latest` names and `-nwsynchash` takes.
    pub sha1: String,
    pub files: usize,
    pub bytes: u64,
    /// The compressed data files' size, those written now and before.
    pub on_disk: u64,
    /// Data files written now (not there already).
    pub new_files: usize,
    /// The origins file's containers, where one was asked for (written,
    /// but in a dry run).
    pub origins: Option<usize>,
}

/// Resources and where their bytes are, in priority order.
pub type Contents = Vec<(ResKey, Source)>;

/// The resources a module's manifest holds, in priority order (the first
/// of a name wins), and the haks found nowhere.
pub fn module_contents(
    m: &Module,
    install: &GameInstall,
    resman: &ResMan,
    with_module: bool,
    uuid: Option<&str>,
) -> Result<(Contents, Vec<String>), String> {
    let mut out = Vec::new();
    let mut missing = Vec::new();
    for name in m.haks().map_err(|e| e.to_string())? {
        let Some(path) = install.find_hak(&name) else {
            missing.push(name);
            continue;
        };
        let c = Arc::new(ErfContainer::open(&path).map_err(|e| e.to_string())?);
        for &(key, _) in c.index() {
            out.push((key, Source::Erf(c.clone())));
        }
    }
    let language = mg_core::Language::from_short_code(&install.language);
    match crate::talk::of_module(m, resman, &install.tlk_dirs(), language) {
        crate::talk::Custom::Found { name, found } => {
            if let Some(key) = ResKey::parse(&name, ResType::TLK) {
                // A table in a hak is among the hak's resources already; a
                // project's JSON goes as the game reads it (a file of its
                // own to an origins file).
                let origin = match &found.source {
                    crate::talk::Source::File(p) => Origin::of("ResFile", p),
                    _ => Origin { kind: "ResFile".into(), name: resource_name(&key) },
                };
                out.push((key, Source::In(found.tlk_bytes()?.into(), Arc::new(origin))));
            }
        }
        crate::talk::Custom::Unreadable { error, .. } => return Err(error),
        crate::talk::Custom::None | crate::talk::Custom::NotFound { .. } => {}
    }
    if with_module {
        // (The module kept in one file, or as a folder.)
        let origin = Arc::new(match &m.location {
            Some(crate::ModuleLocation::Archive(p)) => Origin::of("Erf", p),
            Some(crate::ModuleLocation::Folder(d)) => Origin::of("ResDir", d),
            Some(crate::ModuleLocation::Project { root, .. }) => Origin::of("ResDir", root),
            None => Origin { kind: "Erf".into(), name: "module.mod".into() },
        });
        for key in m.keys().copied() {
            let Some(data) = m.get(&key) else { continue };
            let data: Arc<[u8]> = if key == Module::info_key() {
                let mut ifo = m.info().map_err(|e| e.to_string())?;
                // As nwn_nwsync_write: the list goes, the old single
                // Mod_Hak stays.
                ifo.root.fields.retain(|f| f.label.to_string_lossy() != "Mod_HakList");
                let uuid = uuid.map(str::to_string).unwrap_or_else(new_uuid);
                ifo.root.set("Mod_UUID", mg_gff::Value::String(uuid.into_bytes()));
                ifo.to_bytes().map_err(|e| e.to_string())?.into()
            } else {
                data.into()
            };
            out.push((key, Source::In(data, origin.clone())));
        }
    }
    Ok((out, missing))
}

/// A random version 4 UUID.
pub fn new_uuid() -> String {
    let mut b: [u8; 16] = std::array::from_fn(|_| fastrand::u8(..));
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h = hex(&b);
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// The manifest's bytes for resources (name and type, SHA-1, size), as
/// `nwn_nwsync_write` writes them ([`mg_nwsync::manifest::write`]).
pub fn manifest(entries: &[(ResKey, [u8; 20], u32)]) -> Vec<u8> {
    mg_nwsync::manifest::write(entries)
}

fn write_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    crate::write_replacing_one_of_many(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes a manifest of `contents` (the first of a name winning) into the
/// repository `root`, with each resource's data file. `progress` hears of
/// each resource done (of how many).
pub fn write(
    root: &Path,
    contents: &[(ResKey, Source)],
    o: &Options,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<Written, String> {
    write_until(root, contents, o, progress, &|| false)
}

/// What [`write_until`] says when `stop` stopped it.
pub const CANCELED: &str = "canceled";

/// [`write`], stopping before the next resource once `stop` says so (the
/// window's Cancel): then no manifest is written, `latest` stays as it
/// was, and the error is [`CANCELED`]. The data files written by then are
/// kept: publishing again finds them, and [`prune`] takes away those no
/// manifest names.
pub fn write_until(
    root: &Path,
    contents: &[(ResKey, Source)],
    o: &Options,
    progress: &mut dyn FnMut(usize, usize),
    stop: &dyn Fn() -> bool,
) -> Result<Written, String> {
    let mut seen = HashSet::new();
    let wanted: Vec<&(ResKey, Source)> = contents
        .iter()
        .filter(|(k, _)| !SKIPPED.contains(&k.restype))
        .filter(|(k, _)| seen.insert(ResKey::new(k.resref.to_lowercase(), k.restype)))
        .collect();
    if wanted.is_empty() {
        return Err(
            "nothing to publish: the module has no haks, talk table or (with the module) resources"
                .into(),
        );
    }
    let mut entries = Vec::with_capacity(wanted.len());
    let (mut bytes, mut on_disk, mut new_files) = (0u64, 0u64, 0usize);
    let mut done: HashSet<[u8; 20]> = HashSet::new();
    let mut ifo_uuid: Option<String> = None;
    // (Each container in the order its first resource won, its resources
    // with it.)
    let mut origins: Vec<(Origin, Vec<String>)> = Vec::new();
    for (i, (key, source)) in wanted.iter().enumerate() {
        if stop() {
            return Err(CANCELED.into());
        }
        let data = source.read(key)?;
        if o.with_module && o.uuid.is_none() && ifo_uuid.is_none() && *key == Module::info_key() {
            ifo_uuid = mg_gff::Gff::read(&data)
                .ok()
                .and_then(|g| {
                    g.root.string("Mod_UUID").map(|b| String::from_utf8_lossy(b).into_owned())
                })
                .filter(|s| !s.is_empty());
        }
        if let Some(limit) = o.limit
            && data.len() as u64 > limit
        {
            return Err(format!(
                "{key} is {} MB, over the limit of {} MB a file",
                data.len() / (1 << 20),
                limit / (1 << 20)
            ));
        }
        let size = u32::try_from(data.len()).map_err(|_| format!("{key} is over 4 GiB"))?;
        let digest = sha1(&data);
        bytes += u64::from(size);
        entries.push((*key, digest, size));
        if o.origins {
            let origin = source.origin(key);
            let name = resource_name(key);
            match origins.iter_mut().find(|(c, _)| *c == origin) {
                Some((_, list)) => list.push(name),
                None => origins.push((origin, vec![name])),
            }
        }
        if done.insert(digest) {
            let h = hex(&digest);
            let path = root.join("data/sha1").join(&h[0..2]).join(&h[2..4]).join(&h);
            match std::fs::metadata(&path) {
                Ok(meta) if !o.force => on_disk += meta.len(),
                _ => {
                    let level =
                        if o.level == 0 { mg_erf::compressedbuf::DEFAULT_LEVEL } else { o.level };
                    let packed =
                        compress_at(&data, MAGIC_NSYC, level).map_err(|e| format!("{key}: {e}"))?;
                    on_disk += packed.len() as u64;
                    new_files += 1;
                    if !o.dry_run {
                        write_atomic(&path, &packed)?;
                    }
                }
            }
        }
        progress(i + 1, wanted.len());
    }
    let bytes_of_manifest = manifest(&entries);
    let digest = hex(&sha1(&bytes_of_manifest));
    let created = mg_core::time::unix_now();
    let mut json = serde_json::json!({
        "version": 3,
        "sha1": digest,
        "hash_tree_depth": 2,
        "module_name": o.name,
        "description": o.description,
        "includes_module_contents": o.with_module,
        "includes_client_contents": true,
        "total_files": entries.len(),
        "total_bytes": bytes,
        "on_disk_bytes": on_disk,
        "created": created,
        "created_with": format!("Moonglow Toolset {}", mg_core::release::version()),
    });
    if o.group_id != 0 {
        json["group_id"] = o.group_id.into();
    }
    if o.with_module {
        let uuid = o.uuid.clone().or(ifo_uuid).unwrap_or_else(new_uuid);
        json["uuid"] = uuid.into();
    }
    let containers = o.origins.then_some(origins.len());
    // Honor Cancel during the last compression before writing the manifest.
    if stop() {
        return Err(CANCELED.into());
    }
    if !o.dry_run {
        let manifests = root.join("manifests");
        write_atomic(&manifests.join(&digest), &bytes_of_manifest)?;
        let text = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?;
        write_atomic(&manifests.join(format!("{digest}.json")), text.as_bytes())?;
        // (Beside the manifest before `latest` names it: a reader that
        // finds the manifest finds its origins.)
        if o.origins {
            let text = origins_file(origins).to_text();
            write_atomic(&manifests.join(format!("{digest}.origin")), text.as_bytes())?;
        }
        if o.latest {
            write_atomic(&root.join("latest"), digest.as_bytes())?;
        }
    }
    Ok(Written {
        sha1: digest,
        files: entries.len(),
        bytes,
        on_disk,
        new_files,
        origins: containers,
    })
}

/// The origins file of containers and their resources, each container's
/// sorted by their bytes, as `nwn_nwsync_write` sorts them.
fn origins_file(containers: Vec<(Origin, Vec<String>)>) -> mg_nwsync::Origins {
    let containers = (containers.into_iter())
        .map(|(o, mut resources)| {
            resources.sort();
            mg_nwsync::Origin { kind: o.kind, path: o.name, resources }
        })
        .collect();
    mg_nwsync::Origins { containers }
}

/// Reads a manifest back: each resource with its SHA-1 and size
/// ([`mg_nwsync::manifest::read`]).
pub fn read_manifest(data: &[u8]) -> Result<Vec<(ResKey, [u8; 20], u32)>, String> {
    mg_nwsync::manifest::read(data)
}

/// How old a data file no manifest names must be to be pruned, as
/// `nwn_nwsync_prune` has it by default: two weeks (a file written by a
/// publish still under way, or canceled a moment ago, is kept).
pub const PRUNE_MIN_AGE: u64 = 14 * 24 * 60 * 60;

/// What [`prune`] found in a repository and did (or, a dry run, would do).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pruned {
    /// The manifests read.
    pub manifests: usize,
    /// Data files no manifest names, removed.
    pub removed: Vec<PathBuf>,
    /// Their size on disk.
    pub removed_bytes: u64,
    /// Data files no manifest names, kept as younger than the age given.
    pub kept_young: usize,
    /// The metadata (`<sha1>.json`) of manifests no longer there, removed.
    pub dangling: Vec<PathBuf>,
    /// Folders under `data/sha1` left empty, removed.
    pub folders: usize,
    /// Data files a manifest names that aren't there: the SHA-1 and a
    /// manifest that names it.
    pub missing: Vec<(String, String)>,
    /// What is wrong and left as it is: `latest` naming a manifest that
    /// isn't there, a manifest without its metadata.
    pub problems: Vec<String>,
    /// It was called off ([`prune_until`]) before every data file was
    /// looked at: what is said removed is removed, the rest is as it was,
    /// and `missing` is not known (empty).
    pub stopped: bool,
}

fn is_sha1(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Housekeeping of an NWSync repository, as neverwinter.nim's
/// `nwn_nwsync_prune` does it (`tests/nwsync.rs` holds the two to the same
/// files): every data file under `data/sha1` that no manifest in
/// `manifests/` names, and that is older than `min_age` seconds, is
/// removed, with the folders it leaves empty, and the metadata of a
/// manifest that is gone. Taking away old manifests (`manifests/<sha1>`
/// and its `.json`) is the builder's; their data goes with the next prune.
/// It says, and leaves, what it can't mend: `latest` naming a manifest
/// that isn't there, a manifest without its metadata, data a manifest
/// needs that is missing. A manifest that can't be read stops it before
/// anything is removed (the data it names would be taken for unused).
pub fn prune(root: &Path, min_age: u64, dry_run: bool) -> Result<Pruned, String> {
    prune_until(root, min_age, dry_run, &|| false)
}

/// [`prune`], called off when `stop` says so (asked before each data
/// file): what was removed by then is said ([`Pruned::stopped`]), and
/// nothing more is.
pub fn prune_until(
    root: &Path,
    min_age: u64,
    dry_run: bool,
    stop: &dyn Fn() -> bool,
) -> Result<Pruned, String> {
    let manifests_dir = root.join("manifests");
    let read_dir = |d: &Path| -> Result<Vec<PathBuf>, String> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(d)
            .map_err(|e| format!("{}: {e}", d.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        v.sort();
        Ok(v)
    };
    let file_name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut out = Pruned::default();
    let entries = read_dir(&manifests_dir)?;
    let manifests: Vec<String> = entries
        .iter()
        .filter(|p| p.is_file())
        .filter_map(|p| file_name(p))
        .filter(|n| is_sha1(n))
        .collect();
    let has_manifest = |sha: &str| manifests.iter().any(|m| m.eq_ignore_ascii_case(sha));
    if let Ok(latest) = std::fs::read_to_string(root.join("latest")) {
        let latest = latest.trim();
        if !has_manifest(latest) {
            out.problems.push(format!(
                "`latest` names the manifest {latest}, which isn't in manifests/: nwserver \
                 serving `latest` fails"
            ));
        }
    }
    // Every manifest read before anything is removed.
    let mut named: BTreeMap<String, String> = BTreeMap::new();
    for m in &manifests {
        let path = manifests_dir.join(m);
        let data = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let entries = read_manifest(&data).map_err(|e| format!("manifest {m}: {e}"))?;
        for (_, sha, _) in entries {
            named.entry(hex(&sha)).or_insert_with(|| m.clone());
        }
        if !manifests_dir.join(format!("{m}.json")).is_file() {
            out.problems.push(format!(
                "the manifest {m} has no metadata ({m}.json): publish it again from its module"
            ));
        }
    }
    out.manifests = manifests.len();
    for p in entries.iter().filter(|p| p.is_file()) {
        let Some(n) = file_name(p) else { continue };
        if let Some(stem) = n.strip_suffix(".json")
            && is_sha1(stem)
            && !has_manifest(stem)
        {
            if !dry_run {
                std::fs::remove_file(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            out.dangling.push(p.clone());
        }
    }
    // The data files, and the folders they leave empty (data/sha1 itself
    // stays).
    let now = std::time::SystemTime::now();
    let mut present: HashSet<String> = HashSet::new();
    fn walk(
        dir: &Path,
        top: bool,
        visit: &mut dyn FnMut(&Path) -> Result<bool, String>,
        folders: &mut usize,
        dry_run: bool,
        stopped: &std::cell::Cell<bool>,
    ) -> Result<bool, String> {
        let Ok(rd) = std::fs::read_dir(dir) else { return Ok(false) };
        let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
        paths.sort();
        let mut empty = true;
        for p in paths {
            // (Called off: what is left stays, and so does its folder.)
            if stopped.get() {
                return Ok(false);
            }
            let gone = if p.is_dir() {
                walk(&p, false, visit, folders, dry_run, stopped)?
            } else {
                visit(&p)?
            };
            empty &= gone;
        }
        if empty && !top {
            if !dry_run {
                std::fs::remove_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            *folders += 1;
        }
        Ok(empty)
    }
    let mut folders = 0;
    let (mut removed, mut removed_bytes, mut kept_young) = (Vec::new(), 0u64, 0usize);
    let stopped = std::cell::Cell::new(false);
    walk(
        &root.join("data").join("sha1"),
        true,
        &mut |p| {
            if stop() {
                stopped.set(true);
                return Ok(false);
            }
            let name = file_name(p).unwrap_or_default().to_ascii_lowercase();
            if named.contains_key(&name) {
                present.insert(name);
                return Ok(false);
            }
            let meta = std::fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let age = meta
                .modified()
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .map_or(0, |d| d.as_secs());
            if age <= min_age {
                kept_young += 1;
                return Ok(false);
            }
            if !dry_run {
                std::fs::remove_file(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            removed_bytes += meta.len();
            removed.push(p.to_path_buf());
            Ok(true)
        },
        &mut folders,
        dry_run,
        &stopped,
    )?;
    out.stopped = stopped.get();
    out.removed = removed;
    out.removed_bytes = removed_bytes;
    out.kept_young = kept_young;
    out.folders = folders;
    // (Called off, not every data file was seen: which are missing is
    // not known.)
    if !out.stopped {
        out.missing = named.into_iter().filter(|(sha, _)| !present.contains(sha)).collect();
    }
    Ok(out)
}

/// A part of a repository, as an upload sends it: the builder's command
/// runs once for each, in an order that never leaves the web server
/// serving a manifest whose data isn't there yet, or a `latest` naming a
/// manifest that isn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// `data/`: the resources' files.
    Data,
    /// `manifests/`: the manifests and their `.json`.
    Manifests,
    /// `latest`: the file naming the manifest nwserver serves.
    Latest,
}

impl Part {
    /// Its name in the repository, and what `{part}` stands for.
    pub fn name(self) -> &'static str {
        match self {
            Part::Data => "data",
            Part::Manifests => "manifests",
            Part::Latest => "latest",
        }
    }
}

/// An upload after publishing: the data first, then the manifests that
/// name it, then `latest`, which names a manifest. (One command over the
/// whole folder sends `latest` before `manifests/`: rsync sends its files
/// in their names' order.)
pub const AFTER_PUBLISHING: [Part; 3] = [Part::Data, Part::Manifests, Part::Latest];

/// An upload after Remove Unused Data: the manifests before the data,
/// so that a command that takes away what the folder no longer has (rsync
/// `--delete`) takes away a manifest before the data it names; `latest`
/// is as it was.
pub const AFTER_PRUNING: [Part; 2] = [Part::Manifests, Part::Data];

/// The parts of `parts` the repository `root` has, in that order; or why
/// it isn't sent at all: no repository there, or `latest` (sent) naming a
/// manifest that isn't in it.
pub fn upload_parts(root: &Path, parts: &[Part]) -> Result<Vec<Part>, String> {
    if !root.join("manifests").is_dir() {
        return Err(format!(
            "{} is no NWSync repository (it has no manifests folder): publish to it first",
            root.display()
        ));
    }
    let mut out = Vec::new();
    for &part in parts {
        let path = root.join(part.name());
        if part == Part::Latest {
            let Ok(latest) = std::fs::read_to_string(&path) else { continue };
            let latest = latest.trim();
            if !is_sha1(latest) || !root.join("manifests").join(latest).is_file() {
                return Err(format!(
                    "`latest` names the manifest {latest}, which isn't in manifests/: nothing is \
                     sent, as nwserver serving `latest` would fail"
                ));
            }
        } else if !path.is_dir() {
            continue;
        }
        out.push(part);
    }
    Ok(out)
}

/// A path quoted for the system's shell (`sh` on Linux and macOS, `cmd`
/// on Windows) where it needs to be: one with a space in it, say.
pub fn shell_quoted(path: &Path) -> String {
    let text = path.display().to_string();
    shell_quoted_for(&text, cfg!(windows))
}

fn shell_quoted_for(text: &str, windows: bool) -> String {
    let plain =
        |c: char| c.is_ascii_alphanumeric() || "/._-:+,@=".contains(c) || (windows && c == '\\');
    if !text.is_empty() && text.chars().all(plain) {
        return text.to_string();
    }
    if windows {
        // (Windows' paths have no `"`. A caret is no escape inside cmd's
        // quotes, so a `%` is put between quoted parts as `^%`, where cmd
        // takes the caret away and `%"…"^%` names no variable; and the
        // backslashes ending a part are doubled before its `"`, as the
        // program reading its arguments wants.)
        let quoted = |part: &str| {
            let tail = part.len() - part.trim_end_matches('\\').len();
            format!("\"{part}{}\"", "\\".repeat(tail))
        };
        text.split('%').map(quoted).collect::<Vec<_>>().join("^%")
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

/// The builder's upload command for one part of the repository `root`:
/// `{folder}` the repository's path (quoted for the shell where it needs
/// to be), `{part}` the part's name (`data`, `manifests`, `latest`). It
/// runs in the repository's folder, so `{part}` alone names it.
pub fn upload_command(template: &str, root: &Path, part: Part) -> String {
    upload_command_for(template, &root.display().to_string(), part, cfg!(windows))
}

/// [`upload_command`] for the shell of Windows (`cmd`) or the others.
fn upload_command_for(template: &str, root: &str, part: Part, windows: bool) -> String {
    template.replace("{folder}", &shell_quoted_for(root, windows)).replace("{part}", part.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(n: &str, t: ResType) -> ResKey {
        ResKey::parse(n, t).unwrap()
    }

    #[test]
    fn manifests_as_neverwinter_nim_writes_them() {
        // nwn_nwsync_write's manifest for mg_a.2da ("2DA…"), mg_b.txt and
        // mg_c.txt ("same"): 9d1204bbe1fd9d46958fe45d9176fb8e20da1c03.
        let a = b"2DA V2.0\n\n  Label\n0 a\n";
        let entries = [
            (key("mg_a", ResType::TWODA), sha1(a), a.len() as u32),
            (key("mg_c", ResType::TXT), sha1(b"same"), 4),
            (key("mg_b", ResType::TXT), sha1(b"same"), 4),
        ];
        let m = manifest(&entries);
        assert_eq!(hex(&sha1(&m)), "9d1204bbe1fd9d46958fe45d9176fb8e20da1c03");
        let back = read_manifest(&m).unwrap();
        assert_eq!(back.len(), 3);
        assert!(read_manifest(&m[..m.len() - 3]).is_err());
    }

    #[test]
    fn a_repository_written_and_read() {
        let dir = mg_testkit::scratch_dir("mg-nwsync");
        let _ = std::fs::remove_dir_all(&dir);
        let contents = vec![
            (key("one", ResType::TWODA), Source::Bytes(Arc::from(&b"first"[..]))),
            (key("one", ResType::TWODA), Source::Bytes(Arc::from(&b"shadowed"[..]))),
            (key("src", ResType::NSS), Source::Bytes(Arc::from(&b"void main() {}"[..]))),
            (key("two", ResType::TXT), Source::Bytes(Arc::from(&b"first"[..]))),
        ];
        let o = Options { latest: true, limit: Some(FILE_LIMIT), ..Default::default() };
        let w = write(&dir, &contents, &o, &mut |_, _| {}).unwrap();
        assert_eq!((w.files, w.new_files, w.bytes), (2, 1, 10));
        assert_eq!(std::fs::read_to_string(dir.join("latest")).unwrap(), w.sha1);
        let m = std::fs::read(dir.join("manifests").join(&w.sha1)).unwrap();
        let entries = read_manifest(&m).unwrap();
        let h = hex(&entries[0].1);
        let data =
            std::fs::read(dir.join("data/sha1").join(&h[..2]).join(&h[2..4]).join(&h)).unwrap();
        assert_eq!(mg_erf::compressedbuf::decompress(&data, MAGIC_NSYC).unwrap(), b"first");
        // Written again: nothing new.
        assert_eq!(write(&dir, &contents, &o, &mut |_, _| {}).unwrap().new_files, 0);
        let big = vec![(key("big", ResType::MDL), Source::Bytes(vec![0u8; 100].into()))];
        assert!(write(&dir, &big, &Options { limit: Some(10), ..o }, &mut |_, _| {}).is_err());
        assert_eq!(new_uuid().len(), 36);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `--write-origins`: beside the manifest, each container by its
    /// file's name in the order its first resource won, the resources it
    /// gave (the winners alone, sorted, not scripts' source); read back by
    /// `mg_nwsync::Origins`, and taken by the reader's plan of haks. A dry
    /// run says it and writes none; without it, none.
    #[test]
    fn an_origins_file_is_written_beside_the_manifest() {
        let dir = mg_testkit::scratch_dir("mg-nwsync-origins");
        let hak_path = dir.join("hak/PW_Parts.hak");
        let mut w = mg_erf::ErfWriter::new(*b"HAK ");
        for (name, t, text) in [
            ("pw_head", ResType::MDL, "a head"),
            ("appearance", ResType::TWODA, "2DA hak's"),
            ("pw_src", ResType::NSS, "void main() {}"),
            ("thing", ResType(30000), "no extension"),
        ] {
            w.add(mg_core::ResRef::from_str(name).unwrap(), t, text.as_bytes().to_vec()).unwrap();
        }
        std::fs::create_dir_all(hak_path.parent().unwrap()).unwrap();
        std::fs::write(&hak_path, w.to_bytes().unwrap()).unwrap();
        let hak = Arc::new(ErfContainer::open(&hak_path).unwrap());
        let module = Arc::new(Origin::of("ResDir", &dir.join("modules/krezk")));
        let tlk = Arc::new(Origin::of("ResFile", &dir.join("tlk/world.tlk")));
        let mut contents: Contents =
            hak.index().iter().map(|&(k, _)| (k, Source::Erf(hak.clone()))).collect();
        contents.extend([
            // (The module's copy of the hak's 2DA comes under the hak's.)
            (
                key("appearance", ResType::TWODA),
                Source::In(Arc::from(&b"mine"[..]), module.clone()),
            ),
            (key("module", ResType::IFO), Source::In(Arc::from(&b"IFO"[..]), module)),
            (key("world", ResType::TLK), Source::In(Arc::from(&b"TLK V3.0"[..]), tlk)),
            (key("loose", ResType::TXT), Source::Bytes(Arc::from(&b"loose"[..]))),
        ]);
        let o = Options { origins: true, latest: true, ..Default::default() };
        let repo = dir.join("repo");
        let written = write(&repo, &contents, &o, &mut |_, _| {}).unwrap();
        assert_eq!(written.origins, Some(4));
        let text = std::fs::read_to_string(repo.join(format!("manifests/{}.origin", written.sha1)))
            .unwrap();
        assert_eq!(
            text,
            "Erf:PW_Parts.hak\n\tappearance.2da\n\tpw_head.mdl\n\tthing.30000\n\
             ResDir:krezk\n\tmodule.ifo\nResFile:world.tlk\n\tworld.tlk\nResFile:loose.txt\n\t\
             loose.txt\n"
        );
        let origins = mg_nwsync::Origins::parse(&text);
        assert_eq!(origins.to_text(), text);
        assert_eq!(origins.haks().collect::<Vec<_>>(), ["PW_Parts"]);
        let m = std::fs::read(repo.join("manifests").join(&written.sha1)).unwrap();
        let entries = read_manifest(&m).unwrap();
        // (As many named as the manifest holds, each once.)
        assert_eq!(origins.resources(), entries.len());
        let names = vec!["pw_parts".to_string(), "other".to_string()];
        let plan = mg_nwsync::haks::from_origins(&origins, &entries, &names).unwrap();
        assert_eq!(plan.haks.len(), 1);
        let mut planned: Vec<String> =
            plan.haks[0].resources.iter().map(|(k, _, _)| resource_name(k)).collect();
        planned.sort();
        assert_eq!(planned, ["appearance.2da", "pw_head.mdl", "thing.30000"]);
        let hak_2da = entries.iter().find(|(k, _, _)| k.restype == ResType::TWODA).unwrap();
        assert_eq!(hak_2da.1, sha1(b"2DA hak's"));

        // A dry run: counted, none written.
        let dry = dir.join("dry");
        let w = write(&dry, &contents, &Options { dry_run: true, ..o.clone() }, &mut |_, _| {});
        assert_eq!(w.unwrap().origins, Some(4));
        assert!(!dry.join("manifests").exists());
        // Not asked for: none.
        let plain = dir.join("plain");
        let w = write(&plain, &contents, &Options { origins: false, ..o }, &mut |_, _| {});
        let w = w.unwrap();
        assert_eq!(w.origins, None);
        assert!(!plain.join(format!("manifests/{}.origin", w.sha1)).exists());
    }

    /// Makes a file look written `days` ago.
    fn age_file(p: &Path, days: u64) {
        let then = std::time::SystemTime::now() - std::time::Duration::from_secs(days * 86_400);
        std::fs::File::options().write(true).open(p).unwrap().set_modified(then).unwrap();
    }

    fn data_path(root: &Path, data: &[u8]) -> PathBuf {
        let h = hex(&sha1(data));
        root.join("data/sha1").join(&h[0..2]).join(&h[2..4]).join(&h)
    }

    /// Canceled, nothing is written but the data files done by then; a
    /// prune takes away, once they are old enough, the data files no
    /// manifest names and the metadata of manifests taken away, and says
    /// what it can't mend.
    #[test]
    fn canceled_and_pruned() {
        let dir = mg_testkit::scratch_dir("mg-nwsync-prune");
        let _ = std::fs::remove_dir_all(&dir);
        let bytes = |b: &'static [u8]| Source::Bytes(Arc::from(b));
        let o = Options { latest: true, ..Default::default() };
        let first =
            vec![(key("a", ResType::TXT), bytes(b"one")), (key("b", ResType::TXT), bytes(b"two"))];
        let second = vec![
            (key("a", ResType::TXT), bytes(b"one")),
            (key("c", ResType::TXT), bytes(b"three")),
        ];
        // Stop after the first resource and again after the last.
        for at in [1, first.len()] {
            let done = std::cell::Cell::new(0);
            let e = write_until(&dir, &first, &o, &mut |n, _| done.set(n), &|| done.get() == at)
                .unwrap_err();
            assert_eq!(e, CANCELED);
        }
        assert!(!dir.join("latest").exists() && !dir.join("manifests").exists());
        assert!(data_path(&dir, b"one").is_file());
        let w1 = write(&dir, &first, &o, &mut |_, _| {}).unwrap();
        let w2 = write(&dir, &second, &o, &mut |_, _| {}).unwrap();
        // Nothing unused yet.
        let p = prune(&dir, 0, false).unwrap();
        assert_eq!((p.manifests, p.removed.len(), p.missing.len()), (2, 0, 0), "{p:?}");
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        // The first manifest taken away: "two" is no one's.
        std::fs::remove_file(dir.join("manifests").join(&w1.sha1)).unwrap();
        let two = data_path(&dir, b"two");
        let p = prune(&dir, PRUNE_MIN_AGE, false).unwrap();
        assert_eq!((p.removed.len(), p.kept_young, p.dangling.len()), (0, 1, 1), "{p:?}");
        assert!(two.is_file(), "too young to go");
        assert!(!dir.join("manifests").join(format!("{}.json", w1.sha1)).exists());
        age_file(&two, 15);
        let p = prune(&dir, PRUNE_MIN_AGE, true).unwrap();
        assert_eq!((p.removed.clone(), p.folders), (vec![two.clone()], 2), "a dry run says");
        assert!(two.is_file(), "and leaves it");
        // Called off before the first data file: nothing goes, and it
        // says so; after the first that goes, the next stays.
        let other = dir.join("data/sha1/ff/ff").join("ff".repeat(20));
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        std::fs::write(&other, b"no manifest's").unwrap();
        age_file(&other, 15);
        let p = prune_until(&dir, PRUNE_MIN_AGE, false, &|| true).unwrap();
        assert!(p.stopped && p.removed.is_empty() && p.folders == 0 && p.missing.is_empty());
        assert!(two.is_file() && other.is_file(), "called off: {p:?}");
        let gone = std::cell::Cell::new(false);
        let p = prune_until(&dir, PRUNE_MIN_AGE, false, &|| {
            gone.get() || {
                gone.set(!two.exists() || !other.exists());
                gone.get()
            }
        })
        .unwrap();
        assert!(p.stopped, "{p:?}");
        assert_eq!(p.removed.len(), 1, "{p:?}");
        assert!(two.exists() != other.exists(), "one of the two went: {p:?}");
        std::fs::create_dir_all(two.parent().unwrap()).unwrap();
        std::fs::write(&two, b"two").unwrap();
        age_file(&two, 15);
        std::fs::remove_file(&other).ok();
        let p = prune(&dir, PRUNE_MIN_AGE, false).unwrap();
        assert!(!p.stopped);
        assert_eq!(p.removed, vec![two.clone()]);
        assert!(!two.exists() && !two.parent().unwrap().exists());
        assert!(data_path(&dir, b"one").is_file() && data_path(&dir, b"three").is_file());
        // What it can't mend: said, left.
        std::fs::remove_file(data_path(&dir, b"three")).unwrap();
        std::fs::remove_file(dir.join("manifests").join(format!("{}.json", w2.sha1))).unwrap();
        std::fs::write(dir.join("latest"), "0".repeat(40)).unwrap();
        let p = prune(&dir, 0, false).unwrap();
        assert_eq!(p.missing, vec![(hex(&sha1(b"three")), w2.sha1.clone())]);
        assert_eq!(p.problems.len(), 2, "{:?}", p.problems);
        assert!(dir.join("manifests").join(&w2.sha1).is_file());
        // A manifest that can't be read: nothing is removed.
        std::fs::write(dir.join("manifests").join("f".repeat(40)), b"NSYM").unwrap();
        age_file(&data_path(&dir, b"one"), 30);
        assert!(prune(&dir, 0, false).is_err());
        assert!(data_path(&dir, b"one").is_file());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An upload's parts, in their order, those the repository has; its
    /// command for each, the folder quoted where it needs to be.
    #[test]
    fn an_upload_s_parts_and_commands() {
        let dir = mg_testkit::scratch_dir("mg-nwsync-up dir");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(upload_parts(&dir, &AFTER_PUBLISHING).unwrap_err().contains("no manifests"));
        let contents = vec![(key("a", ResType::TXT), Source::Bytes(Arc::from(&b"one"[..])))];
        let o = Options { latest: false, ..Default::default() };
        write(&dir, &contents, &o, &mut |_, _| {}).unwrap();
        // No latest yet: not sent.
        assert_eq!(upload_parts(&dir, &AFTER_PUBLISHING).unwrap(), [Part::Data, Part::Manifests]);
        let w = write(&dir, &contents, &Options { latest: true, ..o }, &mut |_, _| {}).unwrap();
        assert_eq!(upload_parts(&dir, &AFTER_PUBLISHING).unwrap(), AFTER_PUBLISHING);
        assert_eq!(upload_parts(&dir, &AFTER_PRUNING).unwrap(), AFTER_PRUNING);
        // `latest` naming a manifest that isn't there: nothing goes.
        std::fs::remove_file(dir.join("manifests").join(&w.sha1)).unwrap();
        assert!(upload_parts(&dir, &AFTER_PUBLISHING).unwrap_err().contains("isn't in"));
        assert_eq!(upload_parts(&dir, &AFTER_PRUNING).unwrap(), AFTER_PRUNING, "not sent");
        let quoted = shell_quoted(&dir);
        if cfg!(windows) {
            assert_eq!(quoted, format!("\"{}\"", dir.display()));
        } else {
            assert_eq!(quoted, format!("'{}'", dir.display()));
            assert_eq!(shell_quoted(Path::new("/srv/it's")), "'/srv/it'\\''s'");
        }
        assert_eq!(shell_quoted(Path::new("/srv/nwsync")), "/srv/nwsync");
        assert_eq!(
            upload_command("rsync -a {folder}/{part} h:/x/ # {part}", &dir, Part::Latest),
            format!("rsync -a {quoted}/latest h:/x/ # latest")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_until_fills_module_uuid_and_shell_quoting_handles_escapes() {
        let dir = mg_testkit::scratch_dir("mg-nwsync-uuid-quote");
        let _ = std::fs::remove_dir_all(&dir);
        let mut m = Module::new();
        let mut ifo = mg_gff::Gff::new(*b"IFO ");
        ifo.root.set(
            "Mod_UUID",
            mg_gff::Value::String(b"11111111-2222-4333-8444-555555555555".to_vec()),
        );
        m.set_info(&ifo).unwrap();
        let install = GameInstall::new(dir.join("game"), None, "en");
        let (contents, _) = module_contents(&m, &install, &ResMan::new(), true, None).unwrap();
        // `module_contents` wrote a fresh UUID into `module.ifo`; `write_until`
        // must reuse that exact UUID even when `o.uuid` is `None`.
        let ifo_bytes = contents
            .iter()
            .find_map(|(k, s)| (*k == Module::info_key()).then(|| s.read(k).unwrap()))
            .unwrap();
        let expected_uuid = String::from_utf8(
            mg_gff::Gff::read(&ifo_bytes).unwrap().root.string("Mod_UUID").unwrap().to_vec(),
        )
        .unwrap();
        let o = Options { with_module: true, uuid: None, ..Default::default() };
        let written = write(&dir, &contents, &o, &mut |_, _| {}).unwrap();
        let meta: serde_json::Value = serde_json::from_slice(
            &std::fs::read(dir.join("manifests").join(format!("{}.json", written.sha1))).unwrap(),
        )
        .unwrap();
        assert_eq!(meta["uuid"], expected_uuid);

        // `with_module` without an IFO still produces a non-null v4 UUID.
        let bare = vec![(key("a", ResType::TXT), Source::Bytes(Arc::from(&b"one"[..])))];
        let dir2 = dir.join("bare");
        let w2 = write(&dir2, &bare, &o, &mut |_, _| {}).unwrap();
        let meta2: serde_json::Value = serde_json::from_slice(
            &std::fs::read(dir2.join("manifests").join(format!("{}.json", w2.sha1))).unwrap(),
        )
        .unwrap();
        assert!(meta2["uuid"].as_str().is_some_and(|s| s.len() == 36));

        // Shell quoting on Unix and Windows.
        assert_eq!(shell_quoted_for("a\\b", false), "'a\\b'");
        assert_eq!(shell_quoted_for("C:\\a b\\c", true), "\"C:\\a b\\c\"");
        assert_eq!(shell_quoted_for("C:\\a b\\", true), "\"C:\\a b\\\\\"");
        // A `%` outside the quotes, escaped, which cmd reads as the path:
        // `"C:\100"^%" done\\"` is `C:\100% done\` (inside quotes a
        // caret is kept, and the path was `C:\100^% done\`).
        assert_eq!(shell_quoted_for("%TEMP%\\out", true), "\"\"^%\"TEMP\"^%\"\\out\"");
        assert_eq!(shell_quoted_for("C:\\100% done\\", true), "\"C:\\100\"^%\" done\\\\\"");
        assert_eq!(shell_quoted_for("C:\\a\\%b", true), "\"C:\\a\\\\\"^%\"b\"");
        assert_eq!(
            upload_command_for("copy {folder}\\{part} D:\\x", "C:\\100% done", Part::Data, true),
            "copy \"C:\\100\"^%\" done\"\\data D:\\x"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
