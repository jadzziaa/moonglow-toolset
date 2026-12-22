//! Moonglow's cache pruned: what no manifest still kept needs goes (data
//! files, written haks and talk tables, manifests and their side files).
//! The game's NWSync storage is never touched.
//!
//! Kept: the manifests named ([`Keep::manifests`]: the module's own, the
//! one pinned), the newest each server named ([`Cache::latest`]), and the
//! last used ([`Keep::recent`]; `manifests/`, `written/` and the marks
//! [`Cache::touch`] leaves in `used/`). What was changed within
//! [`Keep::min_age`] stays whatever it is, for a download or a write may
//! be under way. A fresh manifest also keeps older data and haks it reuses.
//! Where a named manifest's resources can't be read (the
//! cache hasn't its file, the game's storage hasn't it either, or wasn't
//! looked in), no data file goes: which it needs is not known. One of the
//! newest or last used that can't be read is passed over with a note
//! ([`Pruned::notes`]): a server's `latest/` naming a manifest never
//! downloaded would otherwise stop every prune after it. (A manifest used
//! from the game's storage alone is read only where the prune is given
//! that storage.)
//!
//! What no kept manifest needs goes in an order that leaves the cache
//! whole wherever it is stopped ([`prune_until`]: the window's Cancel,
//! the module closed): first the manifests not kept, with their side
//! files, indexes and marks; then the written haks; then the data files.
//! A manifest still here has all it had, and what a stopped prune left
//! behind (data and haks no manifest names now) goes with the next.
//!
//! This is the builder's cache, not a server's repository: publishing's
//! `mg nwsync-prune` prunes that.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::{Cache, GameStorage, Sha1, manifest, parse_sha1, sha1_hex};

/// How many manifests last used are kept, unless told.
pub const RECENT: usize = 3;
/// How long what was just changed is left alone, unless told.
pub const MIN_AGE: Duration = Duration::from_secs(60 * 60);

/// What a prune keeps.
#[derive(Debug, Clone)]
pub struct Keep {
    /// Manifests kept whatever else (the module's current one).
    pub manifests: Vec<Sha1>,
    /// How many manifests last used are kept besides.
    pub recent: usize,
    /// Keep newer files and the resources of manifests used in this interval.
    pub min_age: Duration,
}

impl Default for Keep {
    fn default() -> Keep {
        Keep { manifests: Vec::new(), recent: RECENT, min_age: MIN_AGE }
    }
}

/// What a prune took away (or would, in a dry run).
#[derive(Debug, Clone, Default)]
pub struct Pruned {
    /// The manifests kept, and those removed.
    pub kept: Vec<Sha1>,
    pub removed: Vec<Sha1>,
    /// Data files removed, and their bytes.
    pub data_files: usize,
    pub data_bytes: u64,
    /// Written haks and talk tables removed, and their bytes.
    pub haks: usize,
    pub hak_bytes: u64,
    /// Other files removed (manifests, their side files and indexes,
    /// parts of writes cut off), and their bytes.
    pub other: usize,
    pub other_bytes: u64,
    /// Why no data file was removed, where that is so.
    pub data_left: Option<String>,
    /// Kept manifests passed over (one in `latest/` or among the last
    /// used that can't be read here), each said once.
    pub notes: Vec<String>,
    pub dry_run: bool,
    /// Whether it was stopped before its end ([`prune_until`]): what it
    /// says is what it removed by then (a dry run's, what it had looked
    /// at, not what a whole prune would remove).
    pub stopped: bool,
}

impl Pruned {
    /// Every byte removed.
    pub fn bytes(&self) -> u64 {
        self.data_bytes + self.hak_bytes + self.other_bytes
    }
}

/// A file's last change, and its size.
fn stat(path: &Path) -> Option<(SystemTime, u64)> {
    let m = std::fs::symlink_metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// The cache's own shard folders. Do not walk links out of the cache.
fn folders(dir: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
}

/// The files of a folder.
fn files(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<PathBuf> = read
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

/// The SHA-1 a file of the cache is named by (`<sha1>`, `<sha1>.ext`).
fn named(path: &Path) -> Option<Sha1> {
    let name = path.file_name()?.to_str()?;
    parse_sha1(name.split('.').next()?)
}

fn is_part(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.') && n.ends_with(".part"))
}

/// Prunes the cache (in a dry run, says what would go).
pub fn prune(
    cache: &Cache,
    game: Option<&GameStorage>,
    keep: &Keep,
    dry_run: bool,
) -> Result<Pruned, String> {
    prune_until(cache, game, keep, dry_run, &|| false)
}

/// [`prune`], stopping before the next file once `stop` says so: then
/// [`Pruned::stopped`], and the cache is as the module's notes say,
/// whole.
pub fn prune_until(
    cache: &Cache,
    game: Option<&GameStorage>,
    keep: &Keep,
    dry_run: bool,
    stop: &dyn Fn() -> bool,
) -> Result<Pruned, String> {
    let root = cache.root();
    let now = SystemTime::now();
    let old = |at: SystemTime| now.duration_since(at).unwrap_or_default() >= keep.min_age;
    // The manifests here, the last used first.
    let mut here: Vec<(Sha1, SystemTime)> = Vec::new();
    let marked: Vec<_> =
        ["manifests", "written", "used"].into_iter().flat_map(|d| files(&root.join(d))).collect();
    // Keep first-seen order on ties, without searching the list for every side file.
    let mut index = HashMap::new();
    for path in &marked {
        let (Some(sha), Some((at, _))) = (named(path), stat(path)) else { continue };
        let i = *index.entry(sha).or_insert(here.len());
        match here.get_mut(i) {
            Some((_, t)) => *t = (*t).max(at),
            None => here.push((sha, at)),
        }
    }
    here.sort_by_key(|(_, at)| std::cmp::Reverse(*at));
    let mut kept: Vec<Sha1> = keep.manifests.clone();
    for path in files(&root.join("latest")) {
        let sha = std::fs::read_to_string(&path).ok().and_then(|t| parse_sha1(t.trim()));
        kept.extend(sha);
    }
    // A new manifest may share old data with a discarded one. Protect the
    // whole manifest until its newest file or use mark leaves the grace period.
    let fresh = here.partition_point(|(_, at)| !old(*at));
    kept.extend(here.iter().take(keep.recent.max(fresh)).map(|(s, _)| *s));
    let mut kept_set = HashSet::new();
    kept.retain(|s| kept_set.insert(*s));

    // What the kept manifests need.
    let mut data: HashSet<Sha1> = HashSet::new();
    let mut data_left = None;
    let mut notes = Vec::new();
    let mut written: HashSet<Sha1> = HashSet::new();
    for sha in &kept {
        if stop() {
            return Ok(Pruned { kept, dry_run, stopped: true, ..Default::default() });
        }
        let index = cache.written(sha);
        written.extend(index.haks.iter().chain(&index.files).map(|(_, s)| *s));
        let bytes = cache.manifest(sha, "").filter(|b| mg_core::sha1::sha1(b) == *sha);
        let entries = match bytes.map(|b| manifest::read(&b)) {
            Some(Ok(e)) => Some(e),
            _ => match game {
                Some(g) => g.manifest_entries(sha)?,
                None => None,
            },
        };
        match entries {
            Some(e) => data.extend(e.iter().map(|(_, s, _)| *s)),
            None if keep.manifests.contains(sha) => {
                data_left = Some(format!(
                    "manifest {} is kept and its resources can't be read here (neither the cache \
                     nor the game's NWSync storage has it), so no data file is removed",
                    &sha1_hex(sha)[..8]
                ));
            }
            None => notes.push(format!(
                "manifest {} (a server's latest, or used lately) can't be read here (neither the \
                 cache nor the game's NWSync storage has it): passed over",
                &sha1_hex(sha)[..8]
            )),
        }
    }

    let mut out = Pruned { kept, data_left, notes, dry_run, ..Default::default() };
    let remove = |path: &Path| -> Result<(), String> {
        if dry_run {
            return Ok(());
        }
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    };

    // Finish the manifests before deleting any files they refer to.
    enum Group {
        Manifest,
        Written,
        Data,
    }
    let mut removed = HashSet::new();
    let mut sweep = |group: Group, paths: Vec<PathBuf>| -> Result<bool, String> {
        for path in paths {
            if stop() {
                return Ok(false);
            }
            let Some((_, len)) = stat(&path).filter(|(at, _)| old(*at)) else { continue };
            let (count, bytes) = if is_part(&path) {
                (&mut out.other, &mut out.other_bytes)
            } else {
                let Some(sha) = named(&path) else { continue };
                match group {
                    Group::Manifest if !kept_set.contains(&sha) => {
                        removed.insert(sha);
                        (&mut out.other, &mut out.other_bytes)
                    }
                    Group::Written if !written.contains(&sha) => {
                        (&mut out.haks, &mut out.hak_bytes)
                    }
                    Group::Data if out.data_left.is_none() && !data.contains(&sha) => {
                        (&mut out.data_files, &mut out.data_bytes)
                    }
                    _ => continue,
                }
            };
            remove(&path)?;
            *count += 1;
            *bytes += len;
        }
        Ok(true)
    };
    if !sweep(Group::Manifest, marked)? || !sweep(Group::Written, files(&root.join("haks")))? {
        return Ok(stopped(out, &here, &removed));
    }
    for a in folders(&root.join("data/sha1")) {
        for b in folders(&a) {
            if !sweep(Group::Data, files(&b))? {
                return Ok(stopped(out, &here, &removed));
            }
            if !dry_run {
                let _ = std::fs::remove_dir(b);
            }
        }
        if !dry_run {
            let _ = std::fs::remove_dir(a);
        }
    }

    out.removed = removed_of(&here, &removed);
    Ok(out)
}

/// The manifests removed, the last used first.
fn removed_of(here: &[(Sha1, SystemTime)], removed: &HashSet<Sha1>) -> Vec<Sha1> {
    here.iter().map(|(s, _)| *s).filter(|s| removed.contains(s)).collect()
}

/// What a prune stopped before its end did.
fn stopped(mut out: Pruned, here: &[(Sha1, SystemTime)], removed: &HashSet<Sha1>) -> Pruned {
    out.removed = removed_of(here, removed);
    out.stopped = true;
    out
}
