//! A hak (or any ERF archive) open for editing: its resources, from the
//! archive itself or from files added to it, with undo. Saving streams the
//! archive one resource at a time, so a hak of gigabytes isn't held in
//! memory; it's written beside the old one and moved over it, so a failed
//! save leaves the old one whole.
//!
//! File names that aren't resource names are refused with the reason
//! (nwhak, BioWare's hak editor, cuts names past 16 characters short
//! without a word).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mg_core::{Language, ResRef, ResType};
use mg_erf::Header;
use mg_resman::{Container, ErfContainer, ResKey};

/// Where a resource's bytes are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// In the archive as it was opened (or last saved).
    Archive,
    /// A file added to it.
    File(PathBuf),
    /// Bytes given to it.
    Bytes(Arc<[u8]>),
}

/// One resource of the hak.
#[derive(Debug, Clone)]
pub struct Item {
    pub key: ResKey,
    pub size: u64,
    pub source: Source,
}

/// The files of a folder and of the folders in it, as
/// [`Hak::add_folder`] adds them.
pub fn folder_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if ignored(&name) {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() => dirs.push(e.path()),
                // (A link to a file too, as the game reads one.)
                Ok(_) if mg_resman::is_file_or_link_to_one(&e) => files.push(e.path()),
                _ => {}
            }
        }
    }
    files.sort();
    files
}

/// What adding files did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Added {
    pub added: usize,
    /// Resources a file of the same name replaced.
    pub replaced: usize,
    /// Files left out, and why.
    pub skipped: Vec<(PathBuf, String)>,
}

/// One step's change, enough to take it back and to do it again (not a
/// copy of every item: a hak of thousands of resources kept one per
/// step).
#[derive(Debug, Clone, Default)]
struct Change {
    /// Items replaced in place: their place, before and after.
    replaced: Vec<(usize, Item, Item)>,
    /// Items taken out: their places (ascending) before, and what they were.
    removed: Vec<(usize, Item)>,
    /// Items added at the end.
    appended: Vec<Item>,
    /// The description before and after.
    description: Option<(String, String)>,
}

#[derive(Debug, Default)]
struct StashInner {
    dir: Option<PathBuf>,
    files: Vec<PathBuf>,
}

/// Renamed resources' bytes, kept in scratch files until the hak (or a
/// view, extraction, or save taken from it) is dropped.
#[derive(Debug, Default)]
struct Stash(std::sync::Mutex<StashInner>);

impl Drop for Stash {
    fn drop(&mut self) {
        let inner = std::mem::take(self.0.get_mut().unwrap_or_else(|e| e.into_inner()));
        for f in &inner.files {
            let _ = std::fs::remove_file(f);
        }
        if let Some(dir) = inner.dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// Keep the identity and stamp of the file behind the editor's index.
/// The archive stays readable through its open handle after a rename or
/// unlink. A write to that same file, though, can invalidate every offset.
#[derive(Debug)]
struct Opened {
    erf: ErfContainer,
    file: same_file::Handle,
    stamp: crate::outside::Stamp,
    resolved: PathBuf,
}

impl Opened {
    fn stamp(file: &same_file::Handle) -> std::io::Result<crate::outside::Stamp> {
        let m = file.as_file().metadata()?;
        Ok((m.modified()?, m.len()))
    }

    fn open(path: &Path) -> Result<Self, String> {
        let io = |e: std::io::Error| format!("{}: {e}", path.display());
        let file = same_file::Handle::from_path(path).map_err(io)?;
        let stamp = Self::stamp(&file).map_err(io)?;
        let resolved = path.canonicalize().map_err(io)?;
        let erf = ErfContainer::open(path).map_err(|e| e.to_string())?;
        let opened = Self { erf, file, stamp, resolved };
        opened.check(Some(path)).map_err(io)?;
        Ok(opened)
    }

    /// A Save As path may still name the editor's file, including through
    /// a link. A missing file can no longer resolve, but its folder can.
    fn own(&self, path: &Path) -> bool {
        if path == self.erf.path || path == self.resolved {
            return true;
        }
        let resolved = path.canonicalize().or_else(|e| {
            let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return Err(e) };
            dir.canonicalize().map(|p| p.join(name))
        });
        resolved.is_ok_and(|p| p == self.resolved)
            || same_file::is_same_file(&self.erf.path, path).unwrap_or(false)
    }

    fn check(&self, destination: Option<&Path>) -> std::io::Result<()> {
        if Self::stamp(&self.file)? != self.stamp {
            return Err(std::io::Error::other(
                "the open archive changed on disk. Reopen it before saving",
            ));
        }
        if let Some(path) = destination
            && !same_file::Handle::from_path(path).is_ok_and(|f| f == self.file)
        {
            return Err(std::io::Error::other(
                "the archive changed on disk or was removed. Use Save As to keep your edits in another file",
            ));
        }
        Ok(())
    }
}

/// A hak open for editing.
#[derive(Debug, Clone)]
pub struct Hak {
    /// Where it's saved; `None` for a new one.
    pub path: Option<PathBuf>,
    pub header: Header,
    items: Vec<Item>,
    /// Each item's place, by its key.
    places: HashMap<ResKey, usize>,
    /// The English description (the header's other languages are kept).
    pub description: String,
    archive: Option<Arc<Opened>>,
    undo: Vec<(String, Change)>,
    redo: Vec<(String, Change)>,
    saved: Option<usize>,
    stash: Arc<Stash>,
    /// How many times its resources or description changed (a change, an
    /// undo, a redo, a save taken): what is made from them is kept while
    /// this stays ([`Hak::changes`]).
    changes: u64,
}

/// What the folders of renamed resources' bytes are named, before the
/// process's number ([`Hak::rename`]).
pub const STASH: &str = "moonglow-hak-";

/// Takes away the folders of renamed bytes in `temp` that a Moonglow no
/// longer running left there (one that crashed: a process's own goes with
/// its last hak). A process is known gone where the system says
/// (Linux's `/proc`); elsewhere a folder untouched for a week is taken as
/// left. How many went.
pub fn sweep_stashes(temp: &Path) -> usize {
    sweep_left(temp, STASH)
}

/// Takes away the folders in `dir` named `prefix` and a process's number
/// that a Moonglow no longer running left there, as [`sweep_stashes`]
/// does (a plugin's copies of the haks it wrote, kept for Undo, use it
/// too). How many went.
pub fn sweep_left(dir: &Path, prefix: &str) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    let ours = std::process::id();
    let week = std::time::Duration::from_secs(7 * 24 * 3600);
    let mut gone = 0;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.strip_prefix(prefix).and_then(|p| p.parse::<u32>().ok()) else {
            continue;
        };
        if pid == ours || !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let left = if cfg!(target_os = "linux") && Path::new("/proc/self").exists() {
            !Path::new("/proc").join(pid.to_string()).exists()
        } else {
            let touched = e.metadata().and_then(|m| m.modified()).ok();
            touched.and_then(|t| t.elapsed().ok()).is_some_and(|age| age > week)
        };
        if left && std::fs::remove_dir_all(e.path()).is_ok() {
            gone += 1;
        }
    }
    gone
}

/// Junk that file managers leave in folders.
fn ignored(name: &str) -> bool {
    name.starts_with('.')
        || name.eq_ignore_ascii_case("thumbs.db")
        || name.eq_ignore_ascii_case("desktop.ini")
}

/// The resource a file becomes, or why it can't be one.
pub fn key_for(name: &str) -> Result<ResKey, String> {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return Err("no extension to give its type".into());
    };
    let Some(restype) = ResType::from_extension(ext) else {
        return Err(format!(".{ext} isn't a type the game reads"));
    };
    let resref = ResRef::new_name(stem).map_err(|e| e.to_string())?;
    Ok(ResKey::new(resref, restype))
}

fn english(header: &Header) -> String {
    header
        .description
        .strings
        .iter()
        .find(|(l, _)| *l == Language::ENGLISH.0)
        .map(|(_, b)| Language::ENGLISH.codepage().decode(b).into_owned())
        .unwrap_or_default()
}

impl Hak {
    /// A new, empty hak.
    pub fn new() -> Hak {
        Hak {
            path: None,
            header: Header { file_type: *b"HAK ", ..Default::default() },
            items: Vec::new(),
            places: HashMap::new(),
            description: String::new(),
            archive: None,
            undo: Vec::new(),
            redo: Vec::new(),
            saved: None,
            stash: Arc::default(),
            changes: 0,
        }
    }

    /// Opens an archive.
    pub fn open(path: &Path) -> Result<Hak, String> {
        // (What a save that a crash cut short left beside it, once old.)
        crate::left_writing(&crate::sibling(path, crate::WRITING));
        crate::left_writing(&crate::sibling(&crate::sibling(path, ".bak"), crate::WRITING));
        let archive = Opened::open(path)?;
        let items = archive
            .erf
            .index()
            .iter()
            .map(|&(key, size)| Item { key, size, source: Source::Archive })
            .collect();
        let header = archive.erf.header.clone();
        let mut hak = Hak {
            path: Some(path.to_path_buf()),
            description: english(&header),
            header,
            items,
            archive: Some(Arc::new(archive)),
            saved: Some(0),
            ..Hak::new()
        };
        hak.index();
        Ok(hak)
    }

    /// Finds each item's place again.
    fn index(&mut self) {
        self.places = self.items.iter().enumerate().map(|(i, item)| (item.key, i)).collect();
    }

    /// The item of a key.
    fn item(&self, key: &ResKey) -> Option<&Item> {
        self.places.get(key).map(|&i| &self.items[i])
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The total size of its resources.
    pub fn size(&self) -> u64 {
        self.items.iter().map(|i| i.size).sum()
    }

    pub fn is_dirty(&self) -> bool {
        self.saved != Some(self.undo.len())
    }

    /// Makes a change, as one step to undo.
    fn commit(&mut self, what: &str, change: Change) {
        if self.saved.is_some_and(|s| s > self.undo.len()) {
            self.saved = None;
        }
        self.apply(&change);
        self.undo.push((what.to_string(), change));
        self.redo.clear();
    }

    /// How many times its resources or description changed, by any way
    /// (an editor's view made of them is made again when this moves).
    pub fn changes(&self) -> u64 {
        self.changes
    }

    /// Does a change: what it replaces, then what it removes, then what it
    /// adds at the end.
    fn apply(&mut self, c: &Change) {
        self.changes += 1;
        for (at, _, after) in &c.replaced {
            self.places.remove(&self.items[*at].key);
            self.items[*at] = after.clone();
            self.places.insert(after.key, *at);
        }
        if !c.removed.is_empty() {
            let (mut r, mut i) = (0usize, 0usize);
            self.items.retain(|_| {
                let drop = c.removed.get(r).is_some_and(|(at, _)| *at == i);
                if drop {
                    r += 1;
                }
                i += 1;
                !drop
            });
            self.index();
        }
        for item in &c.appended {
            self.places.insert(item.key, self.items.len());
            self.items.push(item.clone());
        }
        if let Some((_, after)) = &c.description {
            self.description = after.clone();
        }
    }

    /// Takes a change back, in the reverse order.
    fn revert(&mut self, c: &Change) {
        self.changes += 1;
        for item in &c.appended {
            self.places.remove(&item.key);
        }
        self.items.truncate(self.items.len() - c.appended.len());
        if !c.removed.is_empty() {
            let total = self.items.len() + c.removed.len();
            let mut merged = Vec::with_capacity(total);
            let mut current = std::mem::take(&mut self.items).into_iter();
            let mut removed = c.removed.iter();
            let mut next_removed = removed.next();
            for pos in 0..total {
                if let Some((at, item)) = next_removed
                    && *at == pos
                {
                    merged.push(item.clone());
                    next_removed = removed.next();
                } else if let Some(item) = current.next() {
                    merged.push(item);
                }
            }
            self.items = merged;
            self.index();
        }
        for (at, before, _) in &c.replaced {
            self.places.remove(&self.items[*at].key);
            self.items[*at] = before.clone();
            self.places.insert(before.key, *at);
        }
        if let Some((before, _)) = &c.description {
            self.description = before.clone();
        }
    }

    /// What Undo would take back.
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|(w, _)| w.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|(w, _)| w.as_str())
    }

    pub fn undo(&mut self) {
        if let Some((what, change)) = self.undo.pop() {
            self.revert(&change);
            self.redo.push((what, change));
        }
    }

    pub fn redo(&mut self) {
        if let Some((what, change)) = self.redo.pop() {
            self.apply(&change);
            self.undo.push((what, change));
        }
    }

    /// Sets the English description.
    pub fn set_description(&mut self, text: &str) {
        if text != self.description {
            let description = Some((self.description.clone(), text.to_string()));
            self.commit("Description", Change { description, ..Default::default() });
        }
    }

    /// Puts items in, replacing those of the same name (a later of one
    /// name replacing an earlier): one step to undo.
    fn put(&mut self, what: &str, items: Vec<Item>, out: &mut Added) {
        let mut change = Change::default();
        // Where each key went in the change.
        let mut put: HashMap<ResKey, (bool, usize)> = HashMap::new();
        for item in items {
            match (put.get(&item.key), self.places.get(&item.key)) {
                (Some(&(true, i)), _) => {
                    change.replaced[i].2 = item;
                    out.replaced += 1;
                }
                (Some(&(false, i)), _) => {
                    change.appended[i] = item;
                    out.replaced += 1;
                }
                (None, Some(&at)) => {
                    put.insert(item.key, (true, change.replaced.len()));
                    change.replaced.push((at, self.items[at].clone(), item));
                    out.replaced += 1;
                }
                (None, None) => {
                    put.insert(item.key, (false, change.appended.len()));
                    change.appended.push(item);
                    out.added += 1;
                }
            }
        }
        self.commit(what, change);
    }

    /// Adds files, replacing resources of the same name; one undo step.
    pub fn add_files(&mut self, paths: &[PathBuf]) -> Added {
        let mut out = Added::default();
        let items = file_items(paths, &mut out);
        if !items.is_empty() {
            self.put("Add files", items, &mut out);
        }
        out
    }

    /// Update from Folder: the hak's resources become the files of `dir`
    /// and of the folders in it, as [`Hak::add_folder`] reads them, in one
    /// step to undo: those of the same names replaced, the others added,
    /// and those the folder has no file of taken out (returned, for
    /// saying which: a hak built from several folders, or added to by
    /// hand, loses them).
    pub fn update_from_folder(&mut self, dir: &Path) -> (Added, Vec<ResKey>) {
        let mut out = Added::default();
        let items = file_items(&folder_files(dir), &mut out);
        let now: std::collections::HashSet<ResKey> = items.iter().map(|i| i.key).collect();
        let mut change = Change::default();
        for item in items {
            match self.places.get(&item.key) {
                Some(&at) => {
                    change.replaced.push((at, self.items[at].clone(), item));
                    out.replaced += 1;
                }
                None => {
                    change.appended.push(item);
                    out.added += 1;
                }
            }
        }
        change.removed = (self.items.iter().enumerate())
            .filter(|(_, i)| !now.contains(&i.key))
            .map(|(at, i)| (at, i.clone()))
            .collect();
        let gone = change.removed.iter().map(|(_, i)| i.key).collect();
        let empty = change.replaced.is_empty() && change.removed.is_empty();
        if !(empty && change.appended.is_empty()) {
            self.commit("Update from Folder", change);
        }
        (out, gone)
    }

    /// Adds resources by where their bytes are (given, or a file's),
    /// replacing those of the same name; one undo step.
    pub fn add_sources(&mut self, resources: Vec<(ResKey, Source)>) -> Result<Added, String> {
        self.add_sources_as("Add resources", resources)
    }
}

/// The resources files would add, each by its name, a file that names no
/// resource said in `out` (as two files of one name, the second).
fn file_items(paths: &[PathBuf], out: &mut Added) -> Vec<Item> {
    let mut found = Vec::new();
    for p in paths {
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if ignored(&name) {
            continue;
        }
        match (key_for(&name), std::fs::metadata(p)) {
            (Ok(key), Ok(meta)) if meta.is_file() => found.push((key, meta.len(), p.clone())),
            (Ok(_), Ok(_)) => {}
            (Err(why), _) => out.skipped.push((p.clone(), why)),
            (_, Err(e)) => out.skipped.push((p.clone(), e.to_string())),
        }
    }
    // Two files with one name (in different folders): the first stays.
    found.sort_by(|a, b| a.2.cmp(&b.2));
    let mut seen = std::collections::HashSet::new();
    found
        .into_iter()
        .filter(|(key, _, p)| {
            let first = seen.insert(*key);
            if !first {
                out.skipped.push((p.clone(), format!("another {key} is added already")));
            }
            first
        })
        .map(|(key, size, path)| Item { key, size, source: Source::File(path) })
        .collect()
}

impl Hak {
    /// [`add_sources`](Self::add_sources), the step named `what` in Undo.
    pub fn add_sources_as(
        &mut self,
        what: &str,
        resources: Vec<(ResKey, Source)>,
    ) -> Result<Added, String> {
        let mut out = Added::default();
        if resources.is_empty() {
            return Ok(out);
        }
        let mut items = Vec::new();
        for (key, source) in resources {
            let size = match &source {
                Source::Bytes(b) => b.len() as u64,
                Source::File(p) => {
                    std::fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?.len()
                }
                Source::Archive => return Err(format!("{key}: nothing to add")),
            };
            items.push(Item { key, size, source });
        }
        self.put(what, items, &mut out);
        Ok(out)
    }

    /// Adds the files of a folder and the folders in it.
    pub fn add_folder(&mut self, dir: &Path) -> Added {
        self.add_files(&folder_files(dir))
    }

    /// Of `paths`, the files that would replace resources the hak has:
    /// each with the resource (for asking first, as Aurora's hak editor
    /// does).
    pub fn replaced_by(&self, paths: &[PathBuf]) -> Vec<(PathBuf, ResKey)> {
        paths
            .iter()
            .filter_map(|p| {
                let name = p.file_name()?.to_string_lossy().into_owned();
                let key = key_for(&name).ok().filter(|_| !ignored(&name))?;
                self.places.contains_key(&key).then(|| (p.clone(), key))
            })
            .collect()
    }

    /// Removes resources; one undo step.
    pub fn remove(&mut self, keys: &[ResKey]) {
        let mut places: Vec<usize> =
            keys.iter().filter_map(|k| self.places.get(k)).copied().collect();
        if places.is_empty() {
            return;
        }
        places.sort_unstable();
        places.dedup();
        let removed = places.into_iter().map(|at| (at, self.items[at].clone())).collect();
        self.commit("Remove", Change { removed, ..Default::default() });
    }

    /// Renames a resource (its type stays).
    pub fn rename(&mut self, key: ResKey, name: &str) -> Result<ResKey, String> {
        let to = key_for(&format!("{name}.{}", key.restype))?;
        if to == key {
            return Ok(key);
        }
        if self.places.contains_key(&to) {
            return Err(format!("{to} is in the hak already"));
        }
        let at = *self.places.get(&key).ok_or("not in the hak")?;
        let before = self.items[at].clone();
        let mut after = Item { key: to, ..before.clone() };
        // An archive entry keeps its bytes under the new name.
        if before.source == Source::Archive {
            after.source = Source::File(self.stash(to, &self.data(key)?)?);
        }
        self.commit("Rename", Change { replaced: vec![(at, before, after)], ..Default::default() });
        Ok(to)
    }

    /// Keeps renamed bytes in a private scratch file until the hak is saved
    /// (and removed once neither the hak nor any view/save/extraction holds it).
    fn stash(&self, key: ResKey, bytes: &[u8]) -> Result<PathBuf, String> {
        // (Once a process: the legacy folders a Moonglow that crashed left.
        // Not by this crate's tests, which leave the system's folder be.)
        #[cfg(not(test))]
        {
            static SWEPT: std::sync::Once = std::sync::Once::new();
            SWEPT.call_once(|| _ = sweep_stashes(&std::env::temp_dir()));
        }
        let mut inner = self.stash.0.lock().unwrap_or_else(|e| e.into_inner());
        let dir = match inner.dir.as_ref().filter(|d| d.is_dir()) {
            Some(dir) => dir.clone(),
            None => {
                let base = crate::build::own_scratch_dir().map_err(|e| e.to_string())?;
                let made = crate::build::new_private_dir(&base).map_err(|e| e.to_string())?;
                inner.dir = Some(made.clone());
                made
            }
        };
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = dir.join(format!("{n}-{key}"));
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        inner.files.push(path.clone());
        Ok(path)
    }

    /// The hak's resources as they are now, saved or not, as a layer of a
    /// load order ([`mg_resman::ResMan::add`]): what the model viewer
    /// draws a model of a hak the game doesn't read from. Later changes
    /// to the hak are not in it.
    pub fn contents(&self) -> Contents {
        Contents {
            archive: self.archive.clone(),
            items: self.items.iter().map(|i| (i.key, i.source.clone())).collect(),
            _stash: self.stash.clone(),
        }
    }

    /// A resource's bytes.
    pub fn data(&self, key: ResKey) -> Result<Vec<u8>, String> {
        let item = self.item(&key).ok_or("not in the hak")?;
        self.read(item)
    }

    fn read(&self, item: &Item) -> Result<Vec<u8>, String> {
        read_item(self.archive.as_deref(), item)
    }

    /// Writes resources as files into a folder (over those there);
    /// returns how many.
    pub fn extract(&self, keys: &[ResKey], dir: &Path) -> Result<usize, String> {
        self.extraction(keys).write(dir, &HashSet::new(), &mut |_| true)
    }

    /// The resources `keys` as they are now, to be written as files away
    /// from the hak ([`Extraction::write`]): a hak of gigabytes is
    /// extracted off the window's thread, which draws meanwhile.
    pub fn extraction(&self, keys: &[ResKey]) -> Extraction {
        let mut places: Vec<usize> =
            keys.iter().filter_map(|k| self.places.get(k)).copied().collect();
        places.sort_unstable();
        places.dedup();
        Extraction {
            archive: self.archive.clone(),
            items: places.into_iter().map(|at| self.items[at].clone()).collect(),
            _stash: self.stash.clone(),
        }
    }

    /// The resources that would start past 2 GiB, which the game can't read.
    pub fn past_read_limit(&self) -> Vec<ResKey> {
        let entries: Vec<_> =
            self.items.iter().map(|i| (i.key.resref, i.key.restype, i.size)).collect();
        mg_erf::past_read_limit(&self.header, &entries)
            .into_iter()
            .map(|(r, t)| ResKey::new(r, t))
            .collect()
    }

    /// Saves to `path` (its own when `None`), then reads the archive back.
    pub fn save(&mut self, path: Option<&Path>) -> Result<(), String> {
        let saving = self.saving(path)?;
        match saving.write(&mut |_| true)? {
            Some(saved) => self.saved(saved),
            None => Err("the save was stopped".into()),
        }
    }

    /// A save to `path` (the hak's own when `None`), ready to be written
    /// away from the hak ([`Saving::write`], then [`Hak::saved`]): a hak
    /// of gigabytes is written off the window's thread.
    pub fn saving(&self, path: Option<&Path>) -> Result<Saving, String> {
        let path = path.or(self.path.as_deref()).ok_or("no file to save to")?.to_path_buf();
        // Sizes now: an added file may have changed since.
        let mut items = self.items.clone();
        for item in &mut items {
            if let Source::File(p) = &item.source {
                item.size =
                    std::fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?.len();
            }
        }
        let mut header = self.header.clone();
        let codepage = Language::ENGLISH.codepage();
        let text = codepage
            .encode(&self.description)
            .ok_or("the description has characters the game can't write")?
            .into_owned();
        header.description.strings.retain(|(l, _)| *l != Language::ENGLISH.0);
        if !text.is_empty() {
            header.description.strings.insert(0, (Language::ENGLISH.0, text));
        }
        let (year, day) = crate::build_date();
        header.build_year = year;
        header.build_day = day;
        Ok(Saving {
            changes: self.changes,
            path,
            header,
            items,
            archive: self.archive.clone(),
            _stash: self.stash.clone(),
        })
    }

    /// Takes a save written ([`Saving::write`]) as the hak's own: its
    /// resources are the archive's from now on. An error where the hak's
    /// resources are no longer those that were written (it was changed
    /// meanwhile): the file is as written, the hak as it is.
    pub fn saved(&mut self, saved: Saved) -> Result<(), String> {
        // Replacing resource bytes or editing the description leaves the
        // key list alone. A delayed receipt must not discard either edit.
        let same = self.changes == saved.changes
            && self.items.len() == saved.sizes.len()
            && self.items.iter().zip(&saved.sizes).all(|(i, (key, _))| i.key == *key);
        if !same {
            // Undo may have returned to the old saved position while the
            // worker was replacing that file.
            self.saved = None;
            return Err(format!(
                "The hak changed during the save to {}. Use Save As to keep the newer edits.",
                saved.path.display()
            ));
        }
        for (item, (_, size)) in self.items.iter_mut().zip(&saved.sizes) {
            item.source = Source::Archive;
            item.size = *size;
        }
        self.header = saved.archive.erf.header.clone();
        self.archive = Some(Arc::new(saved.archive));
        self.path = Some(saved.path);
        // Undo now would point at sources that may be gone: start afresh,
        // releasing unused rename stash files once existing handles drop.
        self.stash = Arc::new(Stash::default());
        self.undo.clear();
        self.redo.clear();
        self.saved = Some(0);
        self.changes += 1;
        Ok(())
    }
}

/// A resource's bytes, wherever they are: in `archive` (the hak's, as it
/// was opened or last saved), a file, or bytes given.
fn read_item(archive: Option<&Opened>, item: &Item) -> Result<Vec<u8>, String> {
    match &item.source {
        Source::Archive => {
            let a = archive.ok_or("no archive")?;
            // (Wherever it lies in the file: a hak past 2 GiB is split by
            // taking out what the game cannot reach.)
            a.erf.read_anywhere(&item.key).map(Cow::into_owned).map_err(|e| e.to_string())
        }
        Source::File(p) => std::fs::read(p).map_err(|e| format!("{}: {e}", p.display())),
        Source::Bytes(b) => Ok(b.to_vec()),
    }
}

/// Resources of a hak as they were when taken ([`Hak::extraction`]), to
/// be written as files.
#[derive(Debug, Clone)]
pub struct Extraction {
    archive: Option<Arc<Opened>>,
    items: Vec<Item>,
    _stash: Arc<Stash>,
}

impl Extraction {
    /// How many resources, and their bytes in all.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn size(&self) -> u64 {
        self.items.iter().map(|i| i.size).sum()
    }

    /// Those of them that `dir` has a file of already (which a write puts
    /// its own over, unless told to skip them).
    pub fn there(&self, dir: &Path) -> Vec<ResKey> {
        (self.items.iter())
            .filter(|i| i.key.path_in(dir).is_ok_and(|p| p.exists()))
            .map(|i| i.key)
            .collect()
    }

    /// Writes them as files into `dir`, but for `skip` (left as the
    /// folder has them): each beside its place and moved there, so that
    /// one stopped or failed leaves no file cut short. `step` is told the
    /// bytes written so far before each file, and stops the work by
    /// saying `false` (the files written stay). Returns how many were
    /// written.
    pub fn write(
        &self,
        dir: &Path,
        skip: &HashSet<ResKey>,
        step: &mut dyn FnMut(u64) -> bool,
    ) -> Result<usize, String> {
        self.write_files(dir, skip, None, step).map(|(n, _)| n)
    }

    /// Like [`Self::write`], but replace only the files in `listed`
    /// (from [`Self::there`]) when supplied. Return the number written
    /// and the keys skipped because their files appeared after the check.
    pub fn write_files(
        &self,
        dir: &Path,
        skip: &HashSet<ResKey>,
        listed: Option<&HashSet<ResKey>>,
        step: &mut dyn FnMut(u64) -> bool,
    ) -> Result<(usize, Vec<ResKey>), String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let (mut n, mut done) = (0, 0u64);
        let mut appeared = Vec::new();
        for item in self.items.iter().filter(|i| !skip.contains(&i.key)) {
            if !step(done) {
                break;
            }
            let path = item.key.path_in(dir).map_err(|e| e.to_string())?;
            let data = read_item(self.archive.as_deref(), item)?;
            let replace = listed.is_none_or(|keys| keys.contains(&item.key));
            match crate::write_export_file(&path, &data, replace) {
                Ok(()) => n += 1,
                Err(e) if !replace && e.kind() == std::io::ErrorKind::AlreadyExists => {
                    appeared.push(item.key)
                }
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
            done += data.len() as u64;
        }
        Ok((n, appeared))
    }
}

/// A save of a hak ready to be written ([`Hak::saving`]).
#[derive(Debug)]
pub struct Saving {
    changes: u64,
    path: PathBuf,
    header: Header,
    items: Vec<Item>,
    archive: Option<Arc<Opened>>,
    _stash: Arc<Stash>,
}

/// A hak's save, written: what [`Hak::saved`] takes.
#[derive(Debug)]
pub struct Saved {
    changes: u64,
    path: PathBuf,
    archive: Opened,
    /// Each resource written, and its size as written.
    sizes: Vec<(ResKey, u64)>,
}

impl Saving {
    /// What this save changes from the hak as it was opened or last saved,
    /// for its source ([`crate::hak_source`]): the resources new or changed
    /// since, and the archive's own of those changed or taken out. Only
    /// those are read, not the whole hak. Called before [`Saving::write`],
    /// which replaces the archive.
    pub fn changes(&self) -> Result<crate::hak_source::Changes, String> {
        let mut changes = crate::hak_source::Changes::default();
        let mut kept = std::collections::HashSet::new();
        for item in &self.items {
            if item.source == Source::Archive {
                kept.insert(item.key);
            } else {
                let bytes = read_item(self.archive.as_deref(), item)?;
                changes.saved.insert(item.key, bytes.into());
            }
        }
        if let Some(archive) = self.archive.as_deref() {
            // (In order: the archive lists them in no order of its own.)
            let mut keys: Vec<ResKey> = archive.erf.keys().filter(|k| !kept.contains(k)).collect();
            keys.sort();
            for key in keys {
                let bytes = archive.erf.read_anywhere(&key).map_err(|e| e.to_string())?;
                changes.base.insert(key, bytes.into_owned().into());
            }
        }
        Ok(changes)
    }

    /// The bytes of the resources it writes.
    pub fn size(&self) -> u64 {
        self.items.iter().map(|i| i.size).sum()
    }

    /// Where it writes.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the hak (beside its place, then moved over it) and reads
    /// the archive back. `step` is told the bytes of resources written so
    /// far before each resource, and stops the save by saying `false`:
    /// then nothing is left of it, the file is as it was, and `None` is
    /// returned.
    pub fn write(self, step: &mut dyn FnMut(u64) -> bool) -> Result<Option<Saved>, String> {
        let Saving { path, header, items, archive, _stash, changes } = self;
        // Check the live file in the worker, both before reading and just
        // before replacing it. Save As can still recover a renamed or
        // unlinked archive through its original handle.
        let own = archive.as_ref().is_some_and(|a| a.own(&path));
        let source =
            archive.as_ref().filter(|_| own || items.iter().any(|i| i.source == Source::Archive));
        let check = || match source {
            Some(a) => a.check(own.then_some(path.as_path())),
            None => Ok(()),
        };
        check().map_err(|e| format!("{}: {e}", path.display()))?;
        let entries: Vec<_> = items.iter().map(|i| (i.key.resref, i.key.restype, i.size)).collect();
        let (mut done, mut stopped) = (0u64, false);
        // (Beside it under the one name Moonglow writes files by, a
        // resource at a time, then moved over it: `x.hak` and `x.erf` no
        // longer share `x.part`.)
        let written = crate::replace(&path, false, true, Some(&check), |w| {
            mg_erf::write_streamed(w, &header, &entries, |i| {
                if !step(done) {
                    stopped = true;
                    return Err(std::io::Error::other("stopped"));
                }
                done += items[i].size;
                read_item(archive.as_deref(), &items[i])
                    .map(Cow::Owned)
                    .map_err(std::io::Error::other)
            })
            .map_err(|e| std::io::Error::other(e.to_string()))
        });
        if stopped {
            return Ok(None);
        }
        written.map_err(|e| format!("{}: {e}", path.display()))?;
        let archive = Opened::open(&path)?;
        let sizes = items.iter().map(|i| (i.key, i.size)).collect();
        Ok(Some(Saved { path, archive, sizes, changes }))
    }
}

/// Puts `resources` into the hak at `path`, replacing those of the same
/// name there: the hak is made if there is none, and one that is there is
/// first kept beside itself as `.bak` (linked, as the module's Save keeps
/// the module: a hak of gigabytes is not copied).
pub fn write_into(path: &Path, resources: Vec<(ResKey, Source)>) -> Result<Added, String> {
    let mut hak = if path.exists() {
        let hak = Hak::open(path)?;
        let bak = crate::sibling(path, ".bak");
        crate::keep_previous(path).map_err(|e| format!("{}: {e}", bak.display()))?;
        hak
    } else {
        Hak::new()
    };
    let added = hak.add_sources(resources)?;
    hak.save(Some(path))?;
    Ok(added)
}

/// Takes `keys` out of the hak at `path` (kept beside itself as `.bak`
/// first, as [`write_into`] keeps it): how many it had. A hak that has
/// none of them isn't written.
pub fn remove_from(path: &Path, keys: &[ResKey]) -> Result<usize, String> {
    let mut hak = Hak::open(path)?;
    let had = keys.iter().filter(|k| hak.places.contains_key(k)).count();
    if had == 0 {
        return Ok(0);
    }
    let bak = crate::sibling(path, ".bak");
    crate::keep_previous(path).map_err(|e| format!("{}: {e}", bak.display()))?;
    hak.remove(keys);
    hak.save(Some(path))?;
    Ok(had)
}

/// A hak's resources as they were when taken ([`Hak::contents`]).
#[derive(Debug, Clone)]
pub struct Contents {
    archive: Option<Arc<Opened>>,
    items: HashMap<ResKey, Source>,
    _stash: Arc<Stash>,
}

impl Container for Contents {
    fn contains(&self, key: &ResKey) -> bool {
        self.items.contains_key(key)
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, mg_resman::ResError> {
        let failed = |message: String| mg_resman::ResError::Container {
            path: PathBuf::from(key.to_string()),
            message,
        };
        match self.items.get(key).ok_or(mg_resman::ResError::NotFound(*key))? {
            Source::Archive => match &self.archive {
                Some(a) => a.erf.read(key),
                None => Err(failed("no archive".into())),
            },
            Source::File(p) => std::fs::read(p)
                .map(Cow::Owned)
                .map_err(|e| failed(format!("{}: {e}", p.display()))),
            Source::Bytes(b) => Ok(Cow::Borrowed(b)),
        }
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        Box::new(self.items.keys().copied())
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

impl Default for Hak {
    fn default() -> Self {
        Hak::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `changes` moves at each change, undo, redo and save taken, and not
    /// for what changes nothing (a description as it is): an editor's views
    /// made of a hak are made again by it, whatever way the hak changed.
    #[test]
    fn changes_move_at_every_change_and_no_other_time() {
        let mut hak = Hak::new();
        assert_eq!(hak.changes(), 0);
        let key = ResKey::parse("mg_one", mg_core::ResType::TXT).unwrap();
        hak.add_sources(vec![(key, Source::Bytes(b"one".to_vec().into()))]).unwrap();
        assert_eq!(hak.changes(), 1, "an add");
        hak.set_description("");
        assert_eq!(hak.changes(), 1, "the description as it is: nothing");
        hak.set_description("Ours");
        assert_eq!(hak.changes(), 2, "the description");
        hak.undo();
        assert_eq!((hak.changes(), hak.description.as_str()), (3, ""), "an undo");
        hak.redo();
        assert_eq!(hak.changes(), 4, "a redo");
        let _ = hak.data(key).unwrap();
        let _ = hak.items().len();
        assert_eq!(hak.changes(), 4, "read: nothing");
        let dir = std::env::temp_dir().join(format!("mg-hak-changes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ours.hak");
        hak.save(Some(&path)).unwrap();
        assert_eq!(hak.changes(), 5, "a save taken");

        // An edit in flight can keep every name. Taking the old result
        // used to drop the replacement or mark a new description clean.
        let saving = hak.saving(None).unwrap();
        hak.add_sources(vec![(key, Source::Bytes(b"two".as_slice().into()))]).unwrap();
        assert!(hak.saved(saving.write(&mut |_| true).unwrap().unwrap()).is_err());
        assert!(hak.is_dirty());
        assert_eq!(hak.data(key).unwrap(), b"two");
        assert_eq!(Hak::open(&path).unwrap().data(key).unwrap(), b"one");

        let mut hak = Hak::open(&path).unwrap();
        hak.set_description("Writing");
        let saving = hak.saving(None).unwrap();
        hak.undo();
        assert!(!hak.is_dirty());
        assert!(hak.saved(saving.write(&mut |_| true).unwrap().unwrap()).is_err());
        assert!(hak.is_dirty());
        assert_eq!(hak.description, "Ours");
        assert_eq!(Hak::open(&path).unwrap().description, "Writing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A hak opened and saved unchanged is the same bytes; the steps the
    /// hak editor takes (add a file, remove one, set the description) save
    /// as the same steps written straight to a new hak do: the editor's
    /// views change none of what is written (M4's U21 review).
    #[test]
    fn saves_are_the_bytes_of_the_steps_taken() {
        let dir = std::env::temp_dir().join(format!("mg-hak-bytes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let key = |n: &str| ResKey::parse(n, mg_core::ResType::TXT).unwrap();
        let mut hak = Hak::new();
        let src = |b: &[u8]| Source::Bytes(b.to_vec().into());
        hak.add_sources(vec![(key("mg_one"), src(b"one")), (key("mg_two"), src(b"two"))]).unwrap();
        let first = dir.join("first.hak");
        hak.save(Some(&first)).unwrap();
        let mut opened = Hak::open(&first).unwrap();
        let again = dir.join("again.hak");
        opened.save(Some(&again)).unwrap();
        assert_eq!(std::fs::read(&first).unwrap(), std::fs::read(&again).unwrap(), "unchanged");
        let file = dir.join("mg_three.txt");
        std::fs::write(&file, "three").unwrap();
        opened.add_files(std::slice::from_ref(&file));
        opened.remove(&[key("mg_one")]);
        opened.set_description("Ours");
        let edited = dir.join("edited.hak");
        opened.save(Some(&edited)).unwrap();
        let mut straight = Hak::new();
        straight
            .add_sources(vec![(key("mg_two"), src(b"two")), (key("mg_three"), src(b"three"))])
            .unwrap();
        straight.set_description("Ours");
        let made = dir.join("made.hak");
        straight.save(Some(&made)).unwrap();
        assert_eq!(std::fs::read(&edited).unwrap(), std::fs::read(&made).unwrap(), "the steps");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bytes_go_into_a_new_hak_and_into_one_that_is_there() {
        let dir = mg_testkit::scratch_dir("mg-hak-bytes");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("made.hak");
        let key = |n: &str| ResKey::parse(n, ResType::TXT).unwrap();
        let bytes = |b: &[u8]| Source::Bytes(b.into());
        let first = vec![(key("one"), bytes(b"1")), (key("two"), bytes(b"2"))];
        let added = write_into(&path, first).unwrap();
        assert_eq!((added.added, added.replaced), (2, 0));
        // (One of them a file's.)
        let file = dir.join("three.txt");
        std::fs::write(&file, "3").unwrap();
        let second = vec![(key("two"), bytes(b"two")), (key("three"), Source::File(file))];
        let added = write_into(&path, second).unwrap();
        assert_eq!((added.added, added.replaced), (1, 1));
        let hak = Hak::open(&path).unwrap();
        assert_eq!(hak.items().len(), 3);
        assert_eq!(hak.data(key("one")).unwrap(), b"1");
        assert_eq!(hak.data(key("two")).unwrap(), b"two");
        assert_eq!(hak.data(key("three")).unwrap(), b"3");
        // What was there before is kept beside it.
        let bak = Hak::open(&dir.join("made.hak.bak")).unwrap();
        assert_eq!(bak.data(key("two")).unwrap(), b"2");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn key(name: &str) -> ResKey {
        ResKey::parse(name, ResType::TXT).unwrap()
    }

    #[test]
    fn a_stale_hak_save_leaves_another_writers_archive_alone() {
        let dir = mg_testkit::scratch_dir("mg-hak-replaced");
        let path = dir.join("mine.hak");
        let entry = |bytes: &[u8]| (key("one"), Source::Bytes(bytes.into()));
        write_into(&path, vec![entry(b"old")]).unwrap();
        let mut hak = Hak::open(&path).unwrap();
        hak.set_description("My edit");
        let job = hak.saving(None).unwrap();
        let modified = path.metadata().unwrap().modified().unwrap();
        // A plugin replaces the file while the job waits. Even the size and
        // modification time can be the same.
        write_into(&path, vec![entry(b"new")]).unwrap();
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(modified).unwrap();
        let newer = std::fs::read(&path).unwrap();
        let result = job.write(&mut |_| true);
        assert_eq!(std::fs::read(&path).unwrap(), newer, "lost the external edit");
        assert!(result.unwrap_err().contains("changed"));
        assert!(hak.is_dirty());
        std::fs::create_dir(dir.join("sub")).unwrap();
        assert!(hak.save(Some(&dir.join("sub/../mine.hak"))).is_err());
        let alias = dir.join("alias.hak");
        if std::fs::hard_link(&path, &alias).is_ok() {
            assert!(hak.save(Some(&alias)).is_err());
            assert_eq!(std::fs::read(&alias).unwrap(), newer);
        }
        assert_eq!(std::fs::read(&path).unwrap(), newer);
        // Save As reads the original file handle and establishes a new baseline.
        let copy = dir.join("copy.hak");
        hak.save(Some(&copy)).unwrap();
        assert_eq!(hak.data(key("one")).unwrap(), b"old");
        assert_eq!(hak.description, "My edit");
        hak.set_description("Next edit");
        hak.save(None).unwrap();
        assert_eq!(Hak::open(&copy).unwrap().description, "Next edit");
        assert_eq!(Hak::open(&path).unwrap().data(key("one")).unwrap(), b"new");
        std::fs::remove_file(&copy).unwrap();
        hak.set_description("Unsaved");
        assert!(hak.save(None).is_err());
        assert!(!copy.exists());
        assert!(hak.is_dirty());
        hak.save(Some(&dir.join("rescued.hak"))).unwrap();
        assert_eq!(hak.data(key("one")).unwrap(), b"old");
        // An in-place edit also changes the open handle. Its old offsets
        // cannot be used to reconstruct a copy.
        std::fs::write(dir.join("rescued.hak"), b"cut short").unwrap();
        assert!(hak.save(None).is_err());
        assert!(hak.save(Some(&copy)).is_err());
        assert!(!copy.exists());
        // A truncated file may be in the middle of a write. Even when
        // every item is new, recover to a different folder only.
        hak.add_sources(vec![entry(b"rebuilt")]).unwrap();
        let original = dir.join("rescued.hak");
        std::fs::write(&original, []).unwrap();
        assert!(hak.save(None).is_err());
        assert!(hak.is_dirty());
        hak.save(Some(&dir.join("elsewhere/rescued.hak"))).unwrap();
        assert_eq!(hak.data(key("one")).unwrap(), b"rebuilt");
        assert_eq!(original.metadata().unwrap().len(), 0);
    }

    #[test]
    fn a_stale_hak_save_rechecks_before_replacing_the_file() {
        let dir = mg_testkit::scratch_dir("mg-hak-changed-during-save");
        let path = dir.join("mine.hak");
        let other = dir.join("other.hak");
        write_into(&path, vec![(key("one"), Source::Bytes(b"old"[..].into()))]).unwrap();
        write_into(&other, vec![(key("two"), Source::Bytes(b"another"[..].into()))]).unwrap();
        let mut hak = Hak::open(&path).unwrap();
        hak.set_description("My edit");
        let job = hak.saving(None).unwrap();
        let result = job.write(&mut |_| {
            std::fs::rename(&other, &path).unwrap();
            true
        });
        assert!(result.is_err());
        assert_eq!(Hak::open(&path).unwrap().data(key("two")).unwrap(), b"another");
        assert!(!crate::sibling(&path, crate::WRITING).exists());
        assert!(hak.is_dirty());

        // Two Moonglow writers must not share their staging file. A buffered
        // write to it after the other writer's rename would edit the live hak.
        let mut editor = Hak::open(&path).unwrap();
        editor.set_description("In progress");
        let result = editor.saving(None).unwrap().write(&mut |_| {
            write_into(&path, vec![(key("three"), Source::Bytes(b"new"[..].into()))]).unwrap();
            true
        });
        assert!(result.is_err());
        assert_eq!(Hak::open(&path).unwrap().data(key("three")).unwrap(), b"new");
        assert!(!crate::sibling(&path, crate::WRITING).exists());
    }

    fn write(dir: &Path, name: &str, data: &[u8]) -> PathBuf {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, data).unwrap();
        p
    }

    #[test]
    fn built_from_a_folder_edited_and_saved() {
        let dir = mg_testkit::scratch_dir("mg-hak-edit");
        let _ = std::fs::remove_dir_all(&dir);
        let src = dir.join("content");
        write(&src, "plc_chair.mdl", b"model");
        write(&src, "textures/Plc_Chair.TGA", b"texture");
        write(&src, "readme", b"no type");
        write(&src, "a_name_much_too_long.mdl", b"x");
        write(&src, ".hidden.2da", b"x");
        write(&src, "textures/Thumbs.db", b"x");
        let mut hak = Hak::new();
        let added = hak.add_folder(&src);
        assert_eq!((added.added, added.replaced), (2, 0));
        let mut why: Vec<String> = added.skipped.iter().map(|(_, w)| w.clone()).collect();
        why.sort();
        assert_eq!(why, ["20 characters: a name has at most 16", "no extension to give its type"]);
        assert!(hak.is_dirty());
        let keys: Vec<String> = hak.items().iter().map(|i| i.key.to_string()).collect();
        assert_eq!(keys, ["plc_chair.mdl", "plc_chair.tga"]);

        let path = dir.join("mine.hak");
        hak.set_description("Chairs");
        hak.save(Some(&path)).unwrap();
        assert!(!hak.is_dirty());
        let back = Hak::open(&path).unwrap();
        assert_eq!(back.description, "Chairs");
        assert_eq!(
            back.data(ResKey::parse("plc_chair", ResType::TGA).unwrap()).unwrap(),
            b"texture"
        );

        // Replace, rename, remove, undo; then save over itself.
        let mut hak = back;
        let mdl = ResKey::parse("plc_chair", ResType::MDL).unwrap();
        let more = hak.add_files(&[write(&dir, "plc_chair.mdl", b"model 2")]);
        assert_eq!((more.added, more.replaced), (0, 1));
        let renamed =
            hak.rename(ResKey::parse("plc_chair", ResType::TGA).unwrap(), "plc_seat").unwrap();
        assert!(hak.rename(renamed, "plc_chair").is_ok(), "the name is free again");
        hak.undo();
        hak.remove(&[mdl]);
        assert_eq!(hak.items().len(), 1);
        hak.undo();
        assert_eq!(hak.data(mdl).unwrap(), b"model 2");
        hak.save(None).unwrap();
        let back = Hak::open(&path).unwrap();
        let keys: Vec<String> = back.items().iter().map(|i| i.key.to_string()).collect();
        assert_eq!(keys, ["plc_chair.mdl", "plc_seat.tga"]);
        assert_eq!(
            back.data(ResKey::parse("plc_seat", ResType::TGA).unwrap()).unwrap(),
            b"texture"
        );
        // Its contents as a load order's layer: the archive's and those
        // added since, saved or not; not a later change.
        let mut changing = Hak::open(&path).unwrap();
        changing.add_files(&[write(&dir, "plc_new.txt", b"new")]);
        let contents = changing.contents();
        changing.remove(&[mdl]);
        let seat = ResKey::parse("plc_seat", ResType::TGA).unwrap();
        let new = ResKey::parse("plc_new", ResType::TXT).unwrap();
        assert_eq!(contents.len(), 3);
        assert_eq!(&*contents.read(&seat).unwrap(), b"texture");
        assert_eq!(&*contents.read(&new).unwrap(), b"new");
        assert_eq!(&*contents.read(&mdl).unwrap(), b"model 2", "as it was taken");
        let none = ResKey::parse("plc_none", ResType::TXT).unwrap();
        assert!(!contents.contains(&none) && contents.read(&none).is_err());
        let out = dir.join("out");
        assert_eq!(back.extract(&[mdl], &out).unwrap(), 1);
        assert_eq!(std::fs::read(out.join("plc_chair.mdl")).unwrap(), b"model 2");
        assert!(!dir.join("mine.hak.moonglow-tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Many resources added at once are found by name (not a scan of the
    /// hak per resource); one of a name twice in a step is the later; undo
    /// and redo go back and forth over adds, removes, renames and the
    /// description, each step keeping only what it changed.
    #[test]
    fn steps_are_undone_and_redone_by_what_they_changed() {
        let key = |n: String| ResKey::parse(&n, ResType::TXT).unwrap();
        let bytes = |b: &[u8]| Source::Bytes(b.into());
        let mut hak = Hak::new();
        let many: Vec<(ResKey, Source)> =
            (0..20_000).map(|i| (key(format!("r{i}")), bytes(b"x"))).collect();
        let start = std::time::Instant::now();
        assert_eq!(hak.add_sources(many.clone()).unwrap().added, 20_000);
        let again = hak.add_sources(many).unwrap();
        assert_eq!((again.added, again.replaced), (0, 20_000));
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        let twice = vec![(key("new".into()), bytes(b"1")), (key("new".into()), bytes(b"2"))];
        let added = hak.add_sources(twice).unwrap();
        assert_eq!((added.added, added.replaced), (1, 1));
        assert_eq!(hak.data(key("new".into())).unwrap(), b"2");
        assert_eq!(hak.items().len(), 20_001);
        let names = |h: &Hak| -> Vec<String> {
            h.items().iter().map(|i| i.key.resref.to_string()).collect()
        };
        let all = names(&hak);
        hak.remove(&[key("r5".into()), key("r1".into()), key("nothing".into())]);
        hak.rename(key("r2".into()), "two").unwrap();
        hak.set_description("Text");
        let changed = names(&hak);
        assert_eq!(changed[..3], ["r0", "two", "r3"]);
        for _ in 0..3 {
            hak.undo();
        }
        assert_eq!(names(&hak), all);
        assert_eq!((hak.description.as_str(), hak.data(key("r1".into())).is_ok()), ("", true));
        for _ in 0..3 {
            hak.redo();
        }
        assert_eq!(names(&hak), changed);
        assert_eq!(hak.description, "Text");
        assert!(hak.data(key("r2".into())).is_err() && hak.data(key("two".into())).is_ok());
        for _ in 0..6 {
            hak.undo();
        }
        assert!(hak.items().is_empty(), "back to an empty hak");
    }

    /// A renamed archive entry's bytes wait in a scratch file, removed
    /// with the hak (its last copy).
    #[test]
    fn renamed_bytes_are_kept_until_the_hak_is_closed() {
        let dir = mg_testkit::scratch_dir("mg-hak-stash");
        let path = dir.join("s.hak");
        let key = |n: &str| ResKey::parse(n, ResType::TXT).unwrap();
        write_into(&path, vec![(key("one"), Source::Bytes(b"1"[..].into()))]).unwrap();
        let mut hak = Hak::open(&path).unwrap();
        let renamed = hak.rename(key("one"), "two").unwrap();
        let Source::File(stashed) = hak.items()[0].source.clone() else { panic!("a file") };
        assert!(stashed.is_file());
        let copy = hak.clone();
        drop(hak);
        assert!(stashed.is_file(), "a copy still has it");
        assert_eq!(copy.data(renamed).unwrap(), b"1");
        drop(copy);
        assert!(!stashed.exists());
    }

    /// Update from Folder: one step, which one Undo takes back whole; the
    /// folder's files in place of the hak's, those it has no file of
    /// taken out and named.
    #[test]
    fn update_from_folder_is_one_step_and_names_what_goes() {
        let dir = mg_testkit::scratch_dir("mg-hak-update");
        let src = dir.join("src");
        write(&src, "a.txt", b"a1");
        write(&src, "b.txt", b"b1");
        let mut hak = Hak::new();
        hak.add_folder(&src);
        // Added to by hand: a resource the folder has no file of.
        hak.add_sources(vec![(key("byhand"), Source::Bytes(b"h"[..].into()))]).unwrap();
        write(&src, "a.txt", b"a2");
        std::fs::remove_file(src.join("b.txt")).unwrap();
        write(&src, "c.txt", b"c1");
        let names = |h: &Hak| {
            let mut n: Vec<String> = h.items().iter().map(|i| i.key.to_string()).collect();
            n.sort();
            n
        };
        let before = names(&hak);
        let (added, gone) = hak.update_from_folder(&src);
        assert_eq!((added.added, added.replaced), (1, 1));
        let mut gone: Vec<String> = gone.iter().map(ResKey::to_string).collect();
        gone.sort();
        assert_eq!(gone, ["b.txt", "byhand.txt"]);
        assert_eq!(names(&hak), ["a.txt", "c.txt"]);
        assert_eq!(hak.data(key("a")).unwrap(), b"a2");
        assert_eq!(hak.undo_label(), Some("Update from Folder"));
        hak.undo();
        assert_eq!(names(&hak), before, "one Undo takes it all back");
        assert_eq!(hak.data(key("byhand")).unwrap(), b"h");
        hak.redo();
        assert_eq!(names(&hak), ["a.txt", "c.txt"]);
    }

    /// A save and an extraction are written away from the hak (as a job
    /// of the window, the review of November 2026, D19), told how far
    /// they are and stopped when asked: a save stopped leaves the file as
    /// it was and nothing beside it, an extraction the files it wrote and
    /// none cut short; files told to be skipped stay as the folder has
    /// them. Written to their end, they give what `save` and `extract`
    /// give.
    #[test]
    fn a_save_and_an_extraction_are_told_of_and_stopped() {
        let dir = mg_testkit::scratch_dir("mg-hak-jobs");
        let src = dir.join("src");
        for (name, data) in [("a.txt", &b"aaaa"[..]), ("b.txt", b"bb"), ("c.txt", b"c")] {
            write(&src, name, data);
        }
        let mut hak = Hak::new();
        hak.add_folder(&src);
        let path = dir.join("made.hak");
        std::fs::write(&path, b"as it was").unwrap();
        // Stopped before its second resource: the file as it was.
        let saving = hak.saving(Some(&path)).unwrap();
        assert_eq!(saving.size(), 7);
        let mut told = Vec::new();
        let stopped = saving.write(&mut |done| {
            told.push(done);
            told.len() < 2
        });
        assert!(matches!(stopped, Ok(None)), "{stopped:?}");
        assert_eq!(std::fs::read(&path).unwrap(), b"as it was");
        let left: Vec<_> =
            std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(left.len(), 2, "the folder and the file, nothing beside them: {left:?}");
        assert!(hak.is_dirty() && hak.path.is_none(), "the hak as it was");
        // Written whole: as `save`.
        let saving = hak.saving(Some(&path)).unwrap();
        let mut told = Vec::new();
        let saved = saving.write(&mut |done| {
            told.push(done);
            true
        });
        hak.saved(saved.unwrap().expect("written")).unwrap();
        assert_eq!(told.len(), 3);
        assert_eq!((told[0], *told.last().unwrap() < 7), (0, true));
        assert!(!hak.is_dirty());
        let back = Hak::open(&path).unwrap();
        assert_eq!(back.data(key("a")).unwrap(), b"aaaa");
        assert_eq!(back.items().len(), 3);

        // Extracted: one there already is skipped, and one stop is heeded.
        let out = dir.join("out");
        write(&out, "b.txt", b"mine");
        let all: Vec<ResKey> = hak.items().iter().map(|i| i.key).collect();
        let plan = hak.extraction(&all);
        assert_eq!((plan.len(), plan.size()), (3, 7));
        assert_eq!(plan.there(&out), [key("b")]);
        let skip: HashSet<ResKey> = [key("b")].into();
        assert_eq!(plan.write(&out, &skip, &mut |_| true), Ok(2));
        assert_eq!(std::fs::read(out.join("b.txt")).unwrap(), b"mine", "skipped");
        assert_eq!(std::fs::read(out.join("a.txt")).unwrap(), b"aaaa");
        // A late first file must not keep the last file from being extracted.
        std::fs::remove_file(out.join("c.txt")).unwrap();
        write(&out, "a.txt", b"late");
        assert_eq!(
            plan.write_files(&out, &skip, Some(&skip), &mut |_| true),
            Ok((1, vec![key("a")]))
        );
        assert_eq!(std::fs::read(out.join("a.txt")).unwrap(), b"late");
        assert!(out.join("c.txt").is_file());
        let again = dir.join("again");
        let mut calls = 0;
        let wrote = plan.write(&again, &HashSet::new(), &mut |_| {
            calls += 1;
            calls < 2
        });
        assert_eq!(wrote, Ok(1), "stopped before the second");
        assert_eq!(std::fs::read_dir(&again).unwrap().count(), 1);
        // (And `extract`, over what is there.)
        assert_eq!(hak.extract(&all, &out), Ok(3));
        assert_eq!(std::fs::read(out.join("b.txt")).unwrap(), b"bb");
    }

    /// A folder of renamed bytes that a Moonglow no longer running left in
    /// the temporary folder goes; this process's own, and a running one's,
    /// stay.
    #[test]
    fn stashes_a_crashed_moonglow_left_are_swept() {
        let temp = mg_testkit::scratch_dir("mg-hak-sweep");
        let made = |pid: u32| {
            let d = temp.join(format!("{STASH}{pid}"));
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("0-one.txt"), b"1").unwrap();
            d
        };
        let ours = made(std::process::id());
        // (Past Linux's highest process number: no process has it.)
        let crashed = made(4_194_305);
        let unrelated = temp.join("moonglow-hak-notes");
        std::fs::create_dir_all(&unrelated).unwrap();
        if !Path::new("/proc/self").exists() {
            return; // (Elsewhere a folder goes after a week untouched.)
        }
        assert_eq!(sweep_stashes(&temp), 1);
        assert!(!crashed.exists() && ours.exists() && unrelated.exists());
    }

    /// The hak a write into replaces is kept beside it as `.bak`, as it was
    /// (linked where the disk can, not copied).
    #[test]
    fn write_into_keeps_the_hak_it_replaces() {
        let dir = mg_testkit::scratch_dir("mg-hak-bak");
        let path = dir.join("k.hak");
        write_into(&path, vec![(key("one"), Source::Bytes(b"1"[..].into()))]).unwrap();
        let first = std::fs::read(&path).unwrap();
        write_into(&path, vec![(key("two"), Source::Bytes(b"2"[..].into()))]).unwrap();
        assert_eq!(std::fs::read(dir.join("k.hak.bak")).unwrap(), first);
        assert_eq!(Hak::open(&path).unwrap().items().len(), 2);
    }

    /// A hak past 2 GiB, which the game cannot read the end of, is split
    /// by taking out what lies past the mark: the editor reads it there
    /// (a load order does not, as the game). The file is sparse: its
    /// header by hand, 2 GiB of nothing, then the second resource.
    #[cfg(unix)]
    #[test]
    fn a_resource_past_2_gib_is_read_extracted_and_saved() {
        use std::io::{Seek, SeekFrom, Write};
        let dir = mg_testkit::scratch_dir("mg-hak-past-limit");
        let path = dir.join("big.hak");
        let far: u32 = (1 << 31) + 16;
        let mut head = Vec::new();
        head.extend_from_slice(b"HAK V1.0");
        // (No description; two entries; keys at 160, the list at 208.)
        for n in [0u32, 0, 2, 160, 160, 208, 126, 1, 0xffff_ffff] {
            head.extend_from_slice(&n.to_le_bytes());
        }
        head.resize(160, 0);
        for (id, name) in [b"near", b"away"].into_iter().enumerate() {
            let mut resref = [0u8; 16];
            resref[..4].copy_from_slice(name);
            head.extend_from_slice(&resref);
            head.extend_from_slice(&(id as u32).to_le_bytes());
            head.extend_from_slice(&ResType::TXT.0.to_le_bytes());
            head.extend_from_slice(&[0, 0]);
        }
        for (offset, size) in [(224u32, 4u32), (far, 3)] {
            head.extend_from_slice(&offset.to_le_bytes());
            head.extend_from_slice(&size.to_le_bytes());
        }
        head.extend_from_slice(b"near");
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(&head).unwrap();
        file.seek(SeekFrom::Start(u64::from(far))).unwrap();
        file.write_all(b"far").unwrap();
        drop(file);

        let (near, away) = (key_for("near.txt").unwrap(), key_for("away.txt").unwrap());
        let mut hak = Hak::open(&path).unwrap();
        assert_eq!(hak.data(away).unwrap(), b"far");
        let out = dir.join("out");
        assert_eq!(hak.extract(&[away], &out), Ok(1));
        assert_eq!(std::fs::read(out.join("away.txt")).unwrap(), b"far");
        // A load order reads as the game does: not past the mark.
        assert!(hak.contents().read(&away).is_err());
        // The first half taken out, the rest is saved: within reach now.
        hak.remove(&[near]);
        let small = dir.join("small.hak");
        hak.save(Some(&small)).unwrap();
        assert!(std::fs::metadata(&small).unwrap().len() < 1024);
        let hak = Hak::open(&small).unwrap();
        assert!(hak.past_read_limit().is_empty());
        assert_eq!(hak.contents().read(&away).unwrap().as_ref(), b"far");
    }

    #[test]
    fn build_dates() {
        let (year, day) = crate::build_date();
        assert!(year >= 125 && day < 366);
    }

    #[test]
    fn stash_outlives_hak_for_contents_extraction_saving_and_cleans_up_on_save() {
        let dir = mg_testkit::scratch_dir("mg-hak-stash-lifetime");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src_path = dir.join("orig.hak");
        let out_path = dir.join("saved.hak");
        let ext_dir = dir.join("ext");

        let mut writer = mg_erf::ErfWriter::new(*b"HAK ");
        writer.add(ResRef::from_str("one").unwrap(), ResType::TXT, b"payload".to_vec()).unwrap();
        std::fs::write(&src_path, writer.to_bytes().unwrap()).unwrap();

        let one = key_for("one.txt").unwrap();
        let two = key_for("two.txt").unwrap();

        let mut hak = Hak::open(&src_path).unwrap();
        hak.rename(one, "two").unwrap();
        let stash_path = match &hak.items()[0].source {
            Source::File(p) => p.clone(),
            other => panic!("expected stashed file, got {other:?}"),
        };
        let stash_dir = stash_path.parent().unwrap().to_path_buf();
        assert!(stash_path.is_file());
        // (Under the tests' own folder, not the user's cache.)
        assert!(stash_dir.starts_with(mg_testkit::test_output()), "{}", stash_dir.display());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&stash_dir).unwrap().permissions().mode() & 0o777, 0o700);
        }

        let contents = hak.contents();
        let extraction = hak.extraction(&[two]);
        let saving = hak.saving(Some(&out_path)).unwrap();
        drop(hak);

        // Handles keep stash alive after Hak is dropped.
        assert!(stash_path.is_file());
        assert_eq!(contents.read(&two).unwrap().as_ref(), b"payload");
        assert_eq!(extraction.write(&ext_dir, &HashSet::new(), &mut |_| true).unwrap(), 1);
        assert_eq!(std::fs::read(ext_dir.join("two.txt")).unwrap(), b"payload");
        drop(contents);
        drop(extraction);
        assert!(saving.write(&mut |_| true).unwrap().is_some());
        assert!(!stash_path.exists());
        assert!(!stash_dir.exists());

        // Saving releases old stash when no external handles remain.
        let mut hak2 = Hak::open(&out_path).unwrap();
        hak2.rename(two, "one").unwrap();
        let stash2 = match &hak2.items()[0].source {
            Source::File(p) => p.clone(),
            other => panic!("expected stashed file, got {other:?}"),
        };
        assert!(stash2.is_file());
        hak2.save(None).unwrap();
        assert!(!stash2.exists());
        assert_eq!(hak2.data(one).unwrap(), b"payload");
    }
}
