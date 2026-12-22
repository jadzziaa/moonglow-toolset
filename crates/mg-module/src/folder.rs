//! A module folder's files as Moonglow last read or wrote them, to tell
//! what changed outside it since (a script kept open in another editor,
//! a file copied in): those are read again rather than written over, as
//! a nasher project's are.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use mg_resman::ResKey;

use crate::nasher::Outside;
use crate::outside::{Known, OutsideFound, OutsideScan, Stamp, stamp};

/// What each resource's file held when it was read or written.
#[derive(Debug, Clone, Default)]
pub struct FolderFiles {
    dir: PathBuf,
    files: HashMap<ResKey, (PathBuf, Arc<[u8]>)>,
    /// Other spellings to consolidate on save, with their own bytes at open.
    pub(crate) others: HashMap<PathBuf, Arc<[u8]>>,
    /// Each file's time, size, and observation wall time when last found as
    /// read: a settled file with matching time and size is not read again.
    stamps: HashMap<PathBuf, (Stamp, SystemTime)>,
    /// What there is to say of the folder as it was read (a resource
    /// under two spellings): for whoever opened it to show, and take.
    pub warnings: Vec<String>,
}

impl FolderFiles {
    pub(crate) fn new(dir: &Path) -> FolderFiles {
        FolderFiles { dir: dir.to_path_buf(), ..Default::default() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Notes a file as read or written with these bytes.
    pub(crate) fn note(&mut self, key: ResKey, path: PathBuf, bytes: Arc<[u8]>) {
        self.note_stamped(key, path, bytes, None, SystemTime::now());
    }

    /// Notes a file with an already-observed stamp and timestamp to avoid
    /// repeating `stat()` across unchanged files during [`crate::Module::write_folder`].
    pub(crate) fn note_stamped(
        &mut self,
        key: ResKey,
        path: PathBuf,
        bytes: Arc<[u8]>,
        known_stamp: Option<Stamp>,
        noted_at: SystemTime,
    ) {
        if let Some(s) = known_stamp.or_else(|| stamp(&path)) {
            self.stamps.insert(path.clone(), (s, noted_at));
        }
        self.files.insert(key, (path, bytes));
    }

    /// Notes a file as last read with these bytes, whatever it holds
    /// now (it is not looked at: its change is still to be found).
    pub(crate) fn note_as(&mut self, key: ResKey, path: PathBuf, bytes: Arc<[u8]>) {
        self.files.insert(key, (path, bytes));
    }

    pub(crate) fn forget(&mut self, key: &ResKey) {
        if let Some((path, _)) = self.files.remove(key) {
            self.stamps.remove(&path);
        }
    }

    pub(crate) fn knows(&self, key: &ResKey) -> bool {
        self.files.contains_key(key)
    }

    /// The file a resource is kept in.
    pub fn path(&self, key: &ResKey) -> Option<&Path> {
        self.files.get(key).map(|(p, _)| p.as_path())
    }

    /// What a resource's file held when it was last read or written.
    pub fn as_read(&self, key: &ResKey) -> Option<&[u8]> {
        self.files.get(key).map(|(_, b)| &b[..])
    }

    pub(crate) fn as_read_arc(&self, key: &ResKey) -> Option<&Arc<[u8]>> {
        self.files.get(key).map(|(_, b)| b)
    }

    /// If `path` has a settled stamp (`>= 2s` older than when it was noted) and
    /// still has the exact same `(mtime, size)`, returns that stamp without reading
    /// the file.
    pub(crate) fn settled_stamp_matches(&self, path: &Path) -> Option<Stamp> {
        let &(was, noted_at) = self.stamps.get(path)?;
        noted_at.duration_since(was.0).ok().filter(|d| *d >= Duration::from_secs(2))?;
        let now = stamp(path)?;
        (now == was).then_some(now)
    }

    /// The files changed, added or deleted outside Moonglow since they
    /// were read or written. Each is named again every time until it is
    /// taken ([`FolderFiles::took`]) or is as it was again. Files whose
    /// time and size are as they were are not read. (The three steps of
    /// [`crate::outside`] at once.)
    pub fn outside(&mut self) -> (Vec<Outside>, Vec<String>) {
        let found = self.outside_scan().run();
        self.outside_found(found)
    }

    /// What is known of the folder's files, to look at them anywhere.
    pub(crate) fn outside_scan(&self) -> OutsideScan {
        let files = (self.files.iter()).map(|(key, (path, file))| self.known(*key, path, file));
        let kind = crate::outside::Kind::Folder { dir: self.dir.clone() };
        OutsideScan { files: files.collect(), kind, only: None }
    }

    fn known(&self, key: ResKey, path: &Path, file: &Arc<[u8]>) -> Known {
        Known {
            key,
            path: path.into(),
            form: crate::nasher::Form::Plain,
            file: file.clone(),
            stamp: self.stamps.get(path).map(|(s, _)| *s),
        }
    }

    /// [`FolderFiles::outside_scan`] of these files alone: what is known
    /// of the resources they are, by their names.
    pub(crate) fn outside_scan_of(&self, paths: &[PathBuf]) -> OutsideScan {
        let kind = crate::outside::Kind::Folder { dir: self.dir.clone() };
        OutsideScan::of_paths(paths, kind, crate::folder_key, |k| {
            self.files.get(k).map(|(path, file)| self.known(*k, path, file))
        })
    }

    /// Takes what [`OutsideScan::run`] found (see
    /// [`crate::nasher::Project::outside`]'s).
    pub(crate) fn outside_found(&mut self, found: OutsideFound) -> (Vec<Outside>, Vec<String>) {
        if found.project || found.archive.is_some() {
            return (Vec::new(), Vec::new());
        }
        let settled_at = SystemTime::now();
        for (key, was, s) in found.settled {
            if let Some((path, file)) = self.files.get(&key)
                && Arc::ptr_eq(file, &was)
            {
                self.stamps.insert(path.clone(), (s, settled_at));
            }
        }
        let mut changes = found.changes;
        changes.retain(|c| crate::outside::stands(self.files.get(&c.key).map(|f| &f.1), c));
        (changes, found.problems)
    }

    /// Counts a file changed outside as read: what a save compares with
    /// from now on. (Whether the module takes its resource is the
    /// caller's: one that keeps its own will write it over the file.)
    pub fn took(&mut self, change: &Outside) {
        match &change.resource {
            Some(bytes) => {
                // (Its time when it was read: a write since is still to
                // be found.)
                let now = SystemTime::now();
                match change.stamp() {
                    Some(s) => self.stamps.insert(change.path.clone(), (s, now)),
                    None => self.stamps.remove(&change.path),
                };
                self.files.insert(change.key, (change.path.clone(), bytes.clone()));
            }
            None => self.forget(&change.key),
        }
    }
}

/// The folder of a `.mod`'s name beside it (`modules/name.mod` and
/// `modules/name/`: a module directory, as Aurora keeps one), if there is
/// one that holds a module (its `module.ifo`). Names are matched in any
/// case, as Aurora on Windows finds them (`Name/` beside `name.mod`); one
/// of the very name comes first.
pub fn beside_mod(path: &Path) -> Option<PathBuf> {
    let is_mod = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("mod"));
    if !is_mod || !path.is_file() {
        return None;
    }
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let holds_module = |dir: &Path| {
        if dir.join("module.ifo").is_file() {
            return true;
        }
        std::fs::read_dir(dir).ok().is_some_and(|entries| {
            entries
                .flatten()
                .any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("module.ifo"))
        })
    };
    // (Read from the folder, not tried by its name: a file system that
    // ignores case finds `caves` for `Caves/`, and the folder is named as
    // it is.)
    let exact = path.with_extension("");
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut found: Vec<PathBuf> = std::fs::read_dir(parent)
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&stem))
        .map(|e| e.path())
        .filter(|p| p.is_dir() && holds_module(p))
        .collect();
    found.sort();
    match found.iter().position(|p| *p == exact) {
        Some(i) => Some(found.swap_remove(i)),
        None => found.into_iter().next(),
    }
}

/// The `.mod` a module folder is written as beside it (Aurora's module
/// directory): the one of its name there, in any case ([`beside_mod`]'s
/// other way), else `<folder>.mod`.
pub fn mod_beside(dir: &Path) -> PathBuf {
    let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // (Read from the folder, not tried by its name, as in `beside_mod`.)
    let own = dir.with_file_name(format!("{name}.mod"));
    let wanted = format!("{name}.mod");
    let parent = dir.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut found: Vec<PathBuf> = (std::fs::read_dir(parent).into_iter().flatten().flatten())
        .filter(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&wanted))
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    match found.iter().position(|p| *p == own) {
        Some(i) => found.swap_remove(i),
        None => found.into_iter().next().unwrap_or(own),
    }
}

/// Check a new Save As destination before the editor writes anything.
/// The ordinary folder writer can update matching resource names. A
/// directory picker gives no consent to replace those files, the archive
/// beside the folder, or a backup a subsequent Save would write.
pub fn check_new_destination(dir: &Path, write_mod: bool, backups: bool) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    if dir.file_name().is_none() {
        return Err(Error::other("Choose a new or empty module folder"));
    }
    match std::fs::symlink_metadata(dir) {
        Ok(meta) if !meta.is_dir() => return Err(Error::other("Choose a folder")),
        Ok(_) => {
            if std::fs::read_dir(dir)?.next().transpose()?.is_some() {
                return Err(Error::other("Choose an empty folder or create a new one"));
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    if write_mod {
        let archive = mod_beside(dir);
        let temporary = crate::sibling(&archive, crate::WRITING);
        let backup = backups.then(|| archive.with_extension("BackupMod"));
        for path in [archive, temporary].into_iter().chain(backup) {
            match std::fs::symlink_metadata(&path) {
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e),
                Ok(_) => {
                    return Err(Error::other(format!(
                        "{} already exists. Choose another folder name or turn off writing a .mod beside the folder in Options.",
                        path.display()
                    )));
                }
            }
        }
    }
    Ok(())
}

/// [`OutsideScan::run`] for a module folder: its known files, and the
/// folder for files new to it; or, with `only`, those of these files.
pub(crate) fn scan(
    files: &[Known],
    dir: &Path,
    only: Option<&std::collections::HashSet<PathBuf>>,
) -> OutsideFound {
    let mut found = OutsideFound::default();
    let mut missing = HashSet::new();
    for k in files {
        if only.is_some_and(|o| !o.contains(&*k.path)) {
            continue;
        }
        let now = stamp(&k.path);
        // (One the system named is read whatever its time.)
        if now.is_some() && k.stamp == now && only.is_none() {
            continue;
        }
        let was = Some(k.file.clone());
        match std::fs::read(&k.path) {
            Err(_) => {
                missing.insert(k.key);
                found.changes.push(Outside::plain(k.key, k.path.to_path_buf(), None, was, None));
            }
            Ok(bytes) if bytes[..] == k.file[..] => {
                found.settled.extend(now.map(|s| (k.key, k.file.clone(), s)));
            }
            Ok(bytes) => {
                let resource = Some(Arc::from(bytes));
                found.changes.push(Outside::plain(k.key, k.path.to_path_buf(), resource, was, now));
            }
        }
    }
    // Files that are new to the folder (including case-renamed replacements whose
    // old path is no longer present on disk).
    let mut known: HashSet<ResKey> =
        files.iter().map(|k| k.key).filter(|k| !missing.contains(k)).collect();
    let listed: std::io::Result<Vec<PathBuf>> = match only {
        // (Those of the files named that are in the folder itself.)
        Some(only) => {
            let mut paths: Vec<PathBuf> =
                only.iter().filter(|p| p.parent() == Some(dir)).cloned().collect();
            paths.sort();
            Ok(paths)
        }
        None => std::fs::read_dir(dir).map(|e| e.flatten().map(|e| e.path()).collect()),
    };
    match listed {
        Err(e) => found.problems.push(format!("{}: {e}", dir.display())),
        Ok(entries) => {
            for path in entries.into_iter().filter(|p| p.is_file()) {
                let name = path.file_name().and_then(|n| n.to_str());
                let Some(key) = name.and_then(crate::folder_key) else { continue };
                // (Moonglow's own file being written, and what it knows.)
                if !known.insert(key) {
                    continue;
                }
                let now = stamp(&path);
                if let Ok(bytes) = std::fs::read(&path) {
                    found.changes.push(Outside::plain(
                        key,
                        path,
                        Some(Arc::from(bytes)),
                        None,
                        now,
                    ));
                }
            }
        }
    }
    found.changes.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `.mod`'s folder beside it is found by its name in any case, as
    /// Aurora on Windows finds it, where it holds a module; the folder of
    /// the very name first.
    #[test]
    fn a_mod_s_folder_beside_it_is_found_in_any_case() {
        let dir = mg_testkit::scratch_dir("mg-module-beside-mod");
        let file = dir.join("castle.mod");
        std::fs::write(&file, b"ERF").unwrap();
        assert_eq!(beside_mod(&file), None);
        let folder = dir.join("Castle");
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(beside_mod(&file), None, "a folder without a module.ifo is no module");
        std::fs::write(folder.join("Module.IFO"), b"IFO").unwrap();
        let found = beside_mod(&file).unwrap();
        assert!(found.file_name().unwrap().eq_ignore_ascii_case("castle"), "{found:?}");
        let exact = dir.join("castle");
        std::fs::create_dir_all(&exact).unwrap();
        std::fs::write(exact.join("module.ifo"), b"IFO").unwrap();
        // (Two folders where the file system sets capitals apart.)
        if std::fs::canonicalize(&folder).ok() != std::fs::canonicalize(&exact).ok() {
            assert_eq!(beside_mod(&file), Some(exact.clone()));
        }
        assert_eq!(beside_mod(&dir.join("castle.erf")), None);
        assert_eq!(beside_mod(&dir.join("none.mod")), None);
        // The other way: the folder's .mod, in any case, else its own name.
        assert_eq!(mod_beside(&folder), file, "Castle/ is written as castle.mod");
        assert_eq!(mod_beside(&exact), file);
        assert_eq!(mod_beside(&dir.join("keep")), dir.join("keep.mod"));
    }
}
