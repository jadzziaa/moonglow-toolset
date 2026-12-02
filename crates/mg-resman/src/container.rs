//! Resource containers: the layers a [`crate::ResMan`] stacks.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use memmap2::Mmap;
use mg_core::{ResRef, ResType};
use mg_erf::{Entry, Erf};
use mg_key::KeySet;

use crate::{ResError, ResKey};

/// A source of resources.
pub trait Container: Send + Sync + fmt::Debug {
    /// Whether the container has the resource.
    fn contains(&self, key: &ResKey) -> bool;
    /// The resource's bytes.
    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError>;
    /// The resource's first `n` bytes (all of it, if it is shorter): what
    /// tells a compiled model from one kept as text, without reading it
    /// whole. An archive reads only those; other containers read it all.
    fn read_start(&self, key: &ResKey, n: usize) -> Result<Cow<'_, [u8]>, ResError> {
        Ok(match self.read(key)? {
            Cow::Borrowed(b) => Cow::Borrowed(&b[..n.min(b.len())]),
            Cow::Owned(mut v) => {
                v.truncate(n);
                Cow::Owned(v)
            }
        })
    }
    /// Every resource in the container (any order).
    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Reads again what the container holds on disk: a folder lists its
    /// files again, an archive is opened again (on an error it keeps what
    /// it had). Others have nothing to read.
    fn rescan(&mut self) -> Result<(), ResError> {
        Ok(())
    }
    /// A number that changes when what the container reads changes on
    /// disk (an archive written again; files added, removed or changed in
    /// a folder); 0 for containers that don't change.
    fn fingerprint(&self) -> u64 {
        0
    }
    /// Fingerprint computed when opened or rescanned, avoiding a duplicate disk walk
    /// when adding or replacing a container.
    fn initial_fingerprint(&self) -> u64 {
        self.fingerprint()
    }
    /// A number of what the container lists, where it is an archive: each
    /// resource's name, where its data starts and how long it is, in the
    /// archive's order. It tells two archives of one time and size apart
    /// (one built again with a fixed time, as reproducible builds stamp
    /// them), which [`Container::fingerprint`] does not; not two whose
    /// data alone differs. 0 for containers that say none.
    fn listing(&self) -> u64 {
        0
    }
    /// The file or folder on disk the container reads, where it is one
    /// that may change ([`Container::fingerprint`] looks at it).
    fn watched(&self) -> Option<&Path> {
        None
    }
    /// The file on disk a resource is read from: a folder's own file, or
    /// the archive holding it (a key for its BIFs); `None` for one held
    /// in memory. What a recording notes a read by ([`crate::Source`]).
    fn file_of(&self, _key: &ResKey) -> Option<&Path> {
        None
    }
    /// A number of the names the container lists, as cheaply as it can
    /// make one: an archive's listing, a key's own file; others' names
    /// hashed. What a recording notes the layers searched by.
    fn names(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let one = |k: ResKey| {
            let mut h = crate::record::Stable::default();
            k.hash(&mut h);
            h.finish()
        };
        // (Summed: the same names in any order give the same number.)
        self.keys().map(one).fold(self.len() as u64, u64::wrapping_add)
    }
    /// Resources the container lists but the game can't read (an
    /// archive's past [`ERF_READ_LIMIT`]); reading them fails.
    fn unreadable(&self) -> Vec<ResKey> {
        Vec::new()
    }
    /// The container as a [`MemContainer`], to change a few of its
    /// resources in place (a module's, read again); `None` for others.
    fn as_mem_mut(&mut self) -> Option<&mut MemContainer> {
        None
    }
    /// The container as a [`MemContainer`], to read its resources' shared
    /// data (whether one is another now); `None` for others.
    fn as_mem(&self) -> Option<&MemContainer> {
        None
    }
}

impl<T: Container + ?Sized> Container for Arc<T> {
    fn contains(&self, key: &ResKey) -> bool {
        (**self).contains(key)
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        (**self).read(key)
    }

    fn read_start(&self, key: &ResKey, n: usize) -> Result<Cow<'_, [u8]>, ResError> {
        (**self).read_start(key, n)
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        (**self).keys()
    }

    fn len(&self) -> usize {
        (**self).len()
    }

    fn is_empty(&self) -> bool {
        (**self).is_empty()
    }

    fn fingerprint(&self) -> u64 {
        (**self).fingerprint()
    }

    fn initial_fingerprint(&self) -> u64 {
        (**self).initial_fingerprint()
    }

    fn listing(&self) -> u64 {
        (**self).listing()
    }

    fn watched(&self) -> Option<&Path> {
        (**self).watched()
    }

    fn file_of(&self, key: &ResKey) -> Option<&Path> {
        (**self).file_of(key)
    }

    fn names(&self) -> u64 {
        (**self).names()
    }

    fn unreadable(&self) -> Vec<ResKey> {
        (**self).unreadable()
    }

    /// Read again where this is the container's only holder; one shared
    /// (the base game's layers, opened once for many stacks) can't be
    /// changed under the others, and says so rather than staying stale.
    fn rescan(&mut self) -> Result<(), ResError> {
        match Arc::get_mut(self) {
            Some(c) => c.rescan(),
            None => Err(ResError::Container {
                path: self.watched().map(Path::to_path_buf).unwrap_or_default(),
                message: "shared by other resource stacks: it can't be read again in one".into(),
            }),
        }
    }

    fn as_mem_mut(&mut self) -> Option<&mut MemContainer> {
        Arc::get_mut(self).and_then(|c| c.as_mem_mut())
    }

    fn as_mem(&self) -> Option<&MemContainer> {
        (**self).as_mem()
    }
}

/// The game reads no resource that starts this far or further into an
/// archive (a signed 32-bit offset): it finds the resource, fails to read
/// it, and doesn't look in the archives below
/// (`mg-corpus-tests/tests/engine_big_hak.rs`). One that starts before
/// the mark is read whole.
pub const ERF_READ_LIMIT: u64 = 1 << 31;

/// Hashes a file's size and modification time into `h`.
fn hash_file(h: &mut impl std::hash::Hasher, meta: &std::fs::Metadata) {
    use std::hash::Hash;
    meta.len().hash(h);
    if let Ok(t) = meta.modified() {
        t.hash(h);
    }
}

fn map_file(path: &Path) -> Result<Mmap, ResError> {
    mg_key::map_file(path).map_err(|e| ResError::io(path, e))
}

/// The base game's KEY/BIF archives.
#[derive(Debug)]
pub struct KeyContainer(pub KeySet);

impl KeyContainer {
    pub fn open(key: &Path, install_root: &Path) -> Result<KeyContainer, ResError> {
        KeySet::open(key, install_root)
            .map(KeyContainer)
            .map_err(|e| ResError::Container { path: key.into(), message: e.to_string() })
    }

    /// Opens a key whose BIFs may live in a language directory: each BIF is
    /// looked up in `lang_data` by file name first, then under `install_root`
    /// (as the game does for `nwn_base_loc.key`).
    pub fn open_localized(
        key: &Path,
        install_root: &Path,
        lang_data: &Path,
    ) -> Result<KeyContainer, ResError> {
        // BIF paths in a localized key are relative to the language root.
        let lang_root = lang_data.parent().unwrap_or(lang_data);
        match KeySet::open(key, lang_root) {
            Ok(k) => Ok(KeyContainer(k)),
            Err(_) => Self::open(key, install_root),
        }
    }
}

impl Container for KeyContainer {
    fn contains(&self, key: &ResKey) -> bool {
        self.0.find(&key.resref, key.restype).is_some()
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        let e = self.0.find(&key.resref, key.restype).ok_or(ResError::NotFound(*key))?;
        self.0
            .data(e)
            .map(Cow::Borrowed)
            .map_err(|e| ResError::Container { path: self.0.path.clone(), message: e.to_string() })
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        Box::new(self.0.table.entries.iter().map(|e| ResKey::new(e.resref, e.restype)))
    }

    fn len(&self) -> usize {
        self.0.table.entries.len()
    }

    fn file_of(&self, key: &ResKey) -> Option<&Path> {
        self.contains(key).then_some(self.0.path.as_path())
    }

    fn names(&self) -> u64 {
        // (The key lists the names: its file, not its 50,000 entries.)
        let mut h = crate::record::Stable::default();
        std::hash::Hash::hash(&self.0.path, &mut h);
        if let Ok(meta) = std::fs::metadata(&self.0.path) {
            hash_file(&mut h, &meta);
        }
        std::hash::Hasher::finish(&h)
    }
}

/// An ERF archive (hak, module, texture pack) on disk. Its table is read
/// when opened (through a short-lived mapping); entries are read from the
/// file at their offsets. It isn't kept mapped: Windows refuses to rewrite
/// a mapped file, and a hak tool must be able to save a hak Moonglow has
/// open (Reload Resources then picks it up).
pub struct ErfContainer {
    pub path: PathBuf,
    file: std::fs::File,
    entries: HashMap<ResKey, Entry>,
    /// Each name once, in archive order, with its size.
    order: Vec<(ResKey, u64)>,
    /// The header, but for the entries.
    pub header: mg_erf::Header,
}

/// Reads `buf.len()` bytes at `offset` without moving a shared cursor.
fn read_exact_at(file: &std::fs::File, buf: &mut [u8], offset: u64) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(buf, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < buf.len() {
            let n = file.seek_read(&mut buf[done..], offset + done as u64)?;
            if n == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            done += n;
        }
        Ok(())
    }
}

impl fmt::Debug for ErfContainer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ErfContainer")
            .field("path", &self.path)
            .field("entries", &self.entries.len())
            .finish()
    }
}

impl ErfContainer {
    pub fn open(path: &Path) -> Result<ErfContainer, ResError> {
        let file = std::fs::File::open(path).map_err(|e| ResError::io(path, e))?;
        let map = map_file(path)?;
        let erf = Erf::read(&map)
            .map_err(|e| ResError::Container { path: path.into(), message: e.to_string() })?;
        let header = mg_erf::Header {
            file_type: erf.file_type,
            build_year: erf.build_year,
            build_day: erf.build_day,
            description: erf.description.clone(),
        };
        let mut entries = HashMap::with_capacity(erf.entries.len());
        let mut order = Vec::with_capacity(erf.entries.len());
        for e in erf.entries {
            // The first of duplicate names wins, as in `Erf::find`.
            let key = ResKey::new(e.resref, e.restype);
            if let std::collections::hash_map::Entry::Vacant(v) = entries.entry(key) {
                order.push((key, u64::from(e.size)));
                v.insert(e);
            }
        }
        drop(map);
        Ok(ErfContainer { path: path.into(), file, entries, order, header })
    }

    /// Each resource once, in archive order, with its size.
    pub fn index(&self) -> &[(ResKey, u64)] {
        &self.order
    }

    /// A resource's bytes wherever in the file it lies: past
    /// [`ERF_READ_LIMIT`] too, where the game stops reading and
    /// [`Container::read`] with it (an offset is 32 bits: all of the file
    /// they reach can be read). For an editor of the archive itself, which
    /// must read such a resource to move it into another; a load order
    /// reads as the game does.
    pub fn read_anywhere(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        let e = self.entries.get(key).ok_or(ResError::NotFound(*key))?;
        self.read_entry(e)
    }

    fn read_entry(&self, e: &Entry) -> Result<Cow<'_, [u8]>, ResError> {
        let mut raw = vec![0; e.disk_size as usize];
        read_exact_at(&self.file, &mut raw, u64::from(e.offset))
            .map_err(|err| ResError::io(&self.path, err))?;
        // The stored bytes alone, decompressed if they are (as read, if
        // not: no second copy).
        if e.compression == mg_erf::Compression::None {
            return Ok(Cow::Owned(raw));
        }
        let stored = Entry { offset: 0, ..e.clone() };
        mg_erf::entry_data(&raw, &stored).map(|d| Cow::Owned(d.into_owned())).map_err(|err| {
            ResError::Container { path: self.path.clone(), message: err.to_string() }
        })
    }
}

impl Container for ErfContainer {
    fn contains(&self, key: &ResKey) -> bool {
        self.entries.contains_key(key)
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        let e = self.entries.get(key).ok_or(ResError::NotFound(*key))?;
        if u64::from(e.offset) >= ERF_READ_LIMIT {
            return Err(ResError::Container {
                path: self.path.clone(),
                message: format!("{key} starts past 2 GiB, where the game stops reading"),
            });
        }
        self.read_entry(e)
    }

    fn read_start(&self, key: &ResKey, n: usize) -> Result<Cow<'_, [u8]>, ResError> {
        let e = self.entries.get(key).ok_or(ResError::NotFound(*key))?;
        // (A compressed resource is read whole, to be decompressed.)
        if e.compression != mg_erf::Compression::None || u64::from(e.offset) >= ERF_READ_LIMIT {
            let mut data = self.read(key)?.into_owned();
            data.truncate(n);
            return Ok(Cow::Owned(data));
        }
        let mut start = vec![0; n.min(e.disk_size as usize)];
        read_exact_at(&self.file, &mut start, u64::from(e.offset))
            .map_err(|err| ResError::io(&self.path, err))?;
        Ok(Cow::Owned(start))
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        Box::new(self.entries.keys().copied())
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn rescan(&mut self) -> Result<(), ResError> {
        *self = ErfContainer::open(&self.path)?;
        Ok(())
    }

    fn unreadable(&self) -> Vec<ResKey> {
        let mut keys: Vec<ResKey> = self
            .entries
            .iter()
            .filter(|(_, e)| u64::from(e.offset) >= ERF_READ_LIMIT)
            .map(|(k, _)| *k)
            .collect();
        keys.sort();
        keys
    }

    fn watched(&self) -> Option<&Path> {
        Some(&self.path)
    }

    fn file_of(&self, key: &ResKey) -> Option<&Path> {
        self.contains(key).then_some(self.path.as_path())
    }

    fn names(&self) -> u64 {
        self.listing()
    }

    fn fingerprint(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        if let Ok(meta) = std::fs::metadata(&self.path) {
            hash_file(&mut h, &meta);
        }
        std::hash::Hasher::finish(&h).max(1)
    }

    fn listing(&self) -> u64 {
        use std::hash::Hash;
        // (FNV-1a: a recording's numbers take it in, and may be kept.)
        let mut h = crate::record::Stable::default();
        for (key, _) in &self.order {
            let Some(e) = self.entries.get(key) else { continue };
            (key, e.offset, e.disk_size, e.size).hash(&mut h);
        }
        std::hash::Hasher::finish(&h).max(1)
    }
}

/// A directory of loose files named `resref.ext` (override, development,
/// portraits, a module folder). Files with unknown extensions or names that
/// are not valid resrefs are ignored. The listing is taken when opened; call
/// [`DirContainer::rescan`] to pick up changes.
#[derive(Debug, Clone)]
pub struct DirContainer {
    pub path: PathBuf,
    files: HashMap<ResKey, PathBuf>,
    initial_fingerprint: u64,
}

impl DirContainer {
    /// Opens a directory; a missing directory is an empty container.
    pub fn open(path: &Path) -> DirContainer {
        let mut d =
            DirContainer { path: path.into(), files: HashMap::new(), initial_fingerprint: 1 };
        d.rescan();
        d
    }

    pub fn rescan(&mut self) {
        self.files.clear();
        let entries = dir_entries(&self.path);
        self.initial_fingerprint = hash_dir_entries(&entries);
        for (p, key) in entries {
            self.files.entry(key).or_insert(p);
        }
    }
}

fn dir_entries(dir: &Path) -> Vec<(PathBuf, ResKey)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut entries: Vec<(PathBuf, ResKey)> = rd
        .flatten()
        .filter(is_file_or_link_to_one)
        .filter_map(|e| {
            let p = e.path();
            let key = p.file_name().and_then(|n| n.to_str()).and_then(ResKey::from_filename)?;
            Some((p, key))
        })
        .collect();
    // Deterministic choice if two names differ only in case.
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn hash_dir_entries(entries: &[(PathBuf, ResKey)]) -> u64 {
    use std::hash::Hash;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (p, _) in entries {
        if let (Some(name), Ok(meta)) = (p.file_name(), std::fs::metadata(p)) {
            name.hash(&mut h);
            hash_file(&mut h, &meta);
        }
    }
    std::hash::Hasher::finish(&h).max(1)
}

impl Container for DirContainer {
    fn contains(&self, key: &ResKey) -> bool {
        self.files.contains_key(key)
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        let p = self.files.get(key).ok_or(ResError::NotFound(*key))?;
        std::fs::read(p).map(Cow::Owned).map_err(|e| ResError::io(p, e))
    }

    /// Reads only the file's first `n` bytes (a sound's header, of a
    /// track of 50 MB).
    fn read_start(&self, key: &ResKey, n: usize) -> Result<Cow<'_, [u8]>, ResError> {
        use std::io::Read;
        let p = self.files.get(key).ok_or(ResError::NotFound(*key))?;
        let file = std::fs::File::open(p).map_err(|e| ResError::io(p, e))?;
        let mut start = Vec::new();
        let limit = u64::try_from(n).unwrap_or(u64::MAX);
        file.take(limit).read_to_end(&mut start).map_err(|e| ResError::io(p, e))?;
        Ok(Cow::Owned(start))
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        Box::new(self.files.keys().copied())
    }

    fn len(&self) -> usize {
        self.files.len()
    }

    fn rescan(&mut self) -> Result<(), ResError> {
        DirContainer::rescan(self);
        Ok(())
    }

    fn watched(&self) -> Option<&Path> {
        Some(&self.path)
    }

    fn file_of(&self, key: &ResKey) -> Option<&Path> {
        self.files.get(key).map(PathBuf::as_path)
    }

    fn fingerprint(&self) -> u64 {
        hash_dir_entries(&dir_entries(&self.path))
    }

    fn initial_fingerprint(&self) -> u64 {
        self.initial_fingerprint
    }
}

/// Whether a folder's entry is a file, or a link to one: the game reads a
/// file linked into `development/` or `override/` as one copied there
/// (`engine_linked_files`). A link to a folder is not followed.
/// (`DirEntry::file_type` does not follow a link: a linked model or
/// script was not in the load order, and Verify said it was missing.)
pub fn is_file_or_link_to_one(e: &std::fs::DirEntry) -> bool {
    e.file_type().is_ok_and(|t| t.is_file() || (t.is_symlink() && e.path().is_file()))
}

/// Resources held in memory (e.g. an open module's edited, unsaved files).
#[derive(Debug, Default, Clone)]
pub struct MemContainer {
    files: HashMap<ResKey, Arc<[u8]>>,
}

impl MemContainer {
    pub fn new() -> MemContainer {
        MemContainer::default()
    }

    pub fn insert(&mut self, key: ResKey, data: impl Into<Arc<[u8]>>) {
        self.files.insert(key, data.into());
    }

    pub fn remove(&mut self, key: &ResKey) -> bool {
        self.files.remove(key).is_some()
    }

    /// A resource's bytes as the container holds them: the same `Arc` as
    /// was put in, so what holds another can tell that it changed.
    pub fn shared(&self, key: &ResKey) -> Option<&Arc<[u8]>> {
        self.files.get(key)
    }
}

impl Container for MemContainer {
    fn contains(&self, key: &ResKey) -> bool {
        self.files.contains_key(key)
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        self.files.get(key).map(|d| Cow::Borrowed(&d[..])).ok_or(ResError::NotFound(*key))
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        Box::new(self.files.keys().copied())
    }

    fn len(&self) -> usize {
        self.files.len()
    }

    fn as_mem_mut(&mut self) -> Option<&mut MemContainer> {
        Some(self)
    }

    fn as_mem(&self) -> Option<&MemContainer> {
        Some(self)
    }
}

impl ResKey {
    /// Parses `name.ext` (the last dot separates the extension): what
    /// [`ResKey`]'s `Display` and [`ResKey::path_in`] write, back. A
    /// name's byte above 0x7F is written as the character of that number
    /// (`0xE8` as `è`), so a character up to U+00FF is read as its byte,
    /// and a resource keeps its name through a folder: read as the
    /// character's UTF-8 bytes it came back as another name, or as none
    /// where those were more than 16. (A name with a character past
    /// U+00FF is no name written here: its UTF-8 bytes, as before.)
    pub fn from_filename(name: &str) -> Option<ResKey> {
        let (stem, ext) = name.rsplit_once('.')?;
        let restype = ResType::from_extension(ext)?;
        let bytes: Option<Vec<u8>> =
            stem.chars().map(|c| u8::try_from(u32::from(c)).ok()).collect();
        let resref = match bytes {
            Some(bytes) => ResRef::from_bytes(&bytes),
            None => ResRef::from_str(stem),
        };
        let resref = resref.ok().filter(|r| !r.is_empty())?;
        Some(ResKey::new(resref, restype))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A container held through an `Arc` is read again and changed in
    /// place as the container itself is, where the `Arc` is its only
    /// holder; shared, a rescan says it can't, rather than staying stale.
    #[test]
    fn an_arc_s_container_rescans_and_changes_in_place() {
        let dir = mg_testkit::scratch_dir("mg-resman-arc-container");
        let key = ResKey::from_filename("fresh.nss").unwrap();
        let mut c: Arc<DirContainer> = Arc::new(DirContainer::open(&dir));
        let before = c.initial_fingerprint();
        assert!(!c.contains(&key));
        std::fs::write(dir.join("fresh.nss"), b"void main() {}").unwrap();
        c.rescan().unwrap();
        assert!(c.contains(&key), "read again through the Arc");
        assert_ne!(c.initial_fingerprint(), before);
        let shared = c.clone();
        assert!(c.rescan().is_err(), "shared: not read again under the other holder");
        drop(shared);
        assert!(c.rescan().is_ok());

        let mut m: Arc<MemContainer> = Arc::new(MemContainer::new());
        m.as_mem_mut().unwrap().insert(key, &b"x"[..]);
        assert!(m.contains(&key));
        let _held = m.clone();
        assert!(m.as_mem_mut().is_none());
    }
}
