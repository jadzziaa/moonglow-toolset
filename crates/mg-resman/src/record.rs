//! Recording what a [`ResMan`] reads: what a result was made from, for a
//! cache keyed by it (Moonglow Viewer's pictures).
//!
//! [`ResMan::record`] starts a recording; every read, probe and listing
//! of the stack until it is [finished](Recording::finish) is noted in
//! it, from any thread. A read is noted by where it came from, not by
//! its bytes: a folder's file by its path, size and modification time,
//! an archive by its file and listing, bytes in memory by a hash of them.
//! A resource looked for and not found is noted with the whole stack's
//! names, and a found one with the names of the layers searched before
//! it, so a file that appears later where it would be read first changes
//! what is noted. With no recording under way a read costs one atomic
//! load more.
//!
//! What a result was made from that no layer holds (the talk tables, which
//! `GameData` keeps itself) is noted by its keeper
//! ([`ResMan::note_memory`]).
//!
//! A recording sees the stack's reads from every thread, its own work's
//! and any other's meanwhile: what it gives may hold reads the result
//! did not need (an extra miss or hit, which only changes a key that
//! needn't have), never a wrong one. Two recordings at once each see
//! both's reads.
//!
//! The numbers in a [`Read`] (the hashes of names, listings and bytes)
//! are FNV-1a ([`Stable`]), not std's `DefaultHasher`, whose keys may
//! change between Rust releases: a caller may keep them on disk (Moonglow
//! Viewer's gallery does) and find them again after an update.

use std::collections::BTreeSet;
use std::hash::Hash;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock};

use mg_core::ResType;

use crate::{LayerClass, ResKey, ResMan};

/// One thing a recording saw read.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Read {
    /// A resource found in the layer labeled `layer` ([`MODULE_LABEL`](crate::MODULE_LABEL)
    /// for the module being edited, read through [`ResMan::get_over`]).
    /// `above` is a number of the names of the layers searched before it:
    /// it changes when one of them gains the resource (0 for what the
    /// stack does not hold: [`ResMan::note_memory`]).
    Hit { key: ResKey, layer: String, class: LayerClass, source: Source, above: u64, part: Part },
    /// A resource looked for and not found (for a texture: not in one
    /// class of layers), with a number of the whole stack's names: it
    /// changes when a layer gains the resource (0 for what the stack does
    /// not hold: [`ResMan::note_memory`]).
    Miss { key: ResKey, stack: u64 },
    /// A list made from the layers' names, with a number of the whole
    /// stack's names.
    Listing { of: ListOf, stack: u64 },
}

/// Which copy of a resource was read.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    /// A file on disk: a folder's own file (each file by itself, not the
    /// folder), or the archive holding the resource (a hak, a module; a
    /// key for its BIFs). Its size and modification time in nanoseconds
    /// since 1970 (0 where the system has none), and an archive's
    /// [listing](crate::Container::listing) (0 for others).
    File { path: PathBuf, size: u64, modified: u128, listing: u64 },
    /// Bytes held in memory (a module's unsaved files), which have no
    /// file to name: a hash of them, or of what was read from them
    /// ([`ResMan::note_memory`]).
    Memory { hash: u64 },
}

/// How much of a resource was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Part {
    /// All of it.
    Whole,
    /// Its first bytes ([`ResMan::get_start`]).
    Start(usize),
    /// None: only where it is ([`ResMan::find`], [`ResMan::texture_type`]).
    Probe,
}

/// What a [`Read::Listing`] listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ListOf {
    /// Every resource of a type ([`ResMan::list`]).
    Type(ResType),
    /// Every resource ([`ResMan::entries`], [`ResMan::every_copy`]).
    All,
    /// The layers that have one ([`ResMan::copies`]).
    Copies(ResKey),
}

/// A recording under way: what [`ResMan::record`] gives. It ends when
/// finished or dropped.
#[derive(Debug)]
pub struct Recording<'a> {
    resman: &'a ResMan,
    recorder: Arc<Recorder>,
}

impl Recording<'_> {
    /// Ends the recording: what it saw, sorted, each once.
    pub fn finish(self) -> Vec<Read> {
        std::mem::take(&mut *lock(&self.recorder.reads)).into_iter().collect()
    }
}

impl Drop for Recording<'_> {
    fn drop(&mut self) {
        let recordings = &self.resman.recordings;
        let mut list = recordings.list.write().unwrap_or_else(PoisonError::into_inner);
        list.retain(|r| !Arc::ptr_eq(r, &self.recorder));
        recordings.active.store(list.len(), Ordering::Relaxed);
    }
}

/// One recording's reads, and what it worked out of the layers' names
/// (the layers can't change while it is under way: it borrows the stack).
#[derive(Debug)]
pub(crate) struct Recorder {
    // A long list can look up thousands of strings in the same table.
    // Keep only distinct reads while the recording is open.
    reads: Mutex<BTreeSet<Read>>,
    names: Vec<OnceLock<u64>>,
    listings: Vec<OnceLock<u64>>,
}

#[cfg(test)]
thread_local! {
    /// How many times this thread looked for where the module sits.
    pub(crate) static MODULE_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The recordings under way on a [`ResMan`].
#[derive(Debug, Default)]
pub(crate) struct Recordings {
    active: AtomicUsize,
    list: RwLock<Vec<Arc<Recorder>>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// FNV-1a, 64 bits: the same number in every build and Rust release for
/// the same values (as their `Hash` writes them), unlike std's
/// `DefaultHasher`. What a recording's numbers are made with.
pub(crate) type Stable = mg_core::fnv::Fnv1a;

fn hash_of(value: impl Hash) -> u64 {
    let mut h = Stable::default();
    value.hash(&mut h);
    h.finish()
}

impl ResMan {
    /// Starts a recording of what is read from the stack (see
    /// [`Read`]): every read, probe and listing, on any thread, until
    /// it is finished. Recordings at once each see every read.
    pub fn record(&self) -> Recording<'_> {
        let n = self.layers.len();
        let recorder = Arc::new(Recorder {
            reads: Mutex::new(BTreeSet::new()),
            names: (0..n).map(|_| OnceLock::new()).collect(),
            listings: (0..n).map(|_| OnceLock::new()).collect(),
        });
        let mut list = self.recordings.list.write().unwrap_or_else(PoisonError::into_inner);
        list.push(recorder.clone());
        self.recordings.active.store(list.len(), Ordering::Relaxed);
        Recording { resman: self, recorder }
    }

    /// Whether a recording is under way: what a cache made from reads
    /// asks before it answers without them.
    #[inline]
    pub fn recording(&self) -> bool {
        self.recordings.active.load(Ordering::Relaxed) != 0
    }

    /// Notes, in the recordings under way, the read [`ResMan::get`] of
    /// this resource makes, without reading it: for a cache of what was
    /// made from it, when it answers from the cache.
    pub fn note_read(&self, key: &ResKey) {
        if self.recording() {
            match self.locate(key) {
                Some(i) => self.note_hit(i, key, Part::Whole),
                None => self.note_miss(key),
            }
        }
    }

    /// Notes, in the recordings under way, a read of something kept outside
    /// the stack, whole and in memory: `hash` a number of all it holds (the
    /// same in every build, as a caller may keep it on disk), `None` where
    /// there is none. `layer` says who keeps it: a name no layer of the
    /// stack has. No layer is searched for it, so the stack's names are no
    /// part of what is noted.
    pub fn note_memory(&self, key: &ResKey, layer: &str, hash: Option<u64>) {
        self.note(|_| match hash {
            Some(hash) => Read::Hit {
                key: *key,
                layer: layer.into(),
                class: LayerClass::Directory,
                source: Source::Memory { hash },
                above: 0,
                part: Part::Whole,
            },
            None => Read::Miss { key: *key, stack: 0 },
        });
    }

    pub(crate) fn note(&self, make: impl Fn(&Recorder) -> Read) {
        if !self.recording() {
            return;
        }
        let list = self.recordings.list.read().unwrap_or_else(PoisonError::into_inner);
        for r in list.iter() {
            let read = make(r);
            lock(&r.reads).insert(read);
        }
    }

    pub(crate) fn note_hit(&self, i: usize, key: &ResKey, part: Part) {
        self.note(|r| {
            let l = &self.layers[i];
            Read::Hit {
                key: *key,
                layer: l.label.clone(),
                class: l.class,
                source: self.source(r, i, key),
                above: self.names_above(r, i),
                part,
            }
        });
    }

    pub(crate) fn note_miss(&self, key: &ResKey) {
        self.note(|r| Read::Miss { key: *key, stack: self.names_above(r, self.layers.len()) });
    }

    pub(crate) fn note_listing(&self, of: ListOf) {
        self.note(|r| Read::Listing { of, stack: self.names_above(r, self.layers.len()) });
    }

    /// The module being edited read in its place, under the layers above
    /// where it sits ([`ResMan::get_over`]). (Where it sits is looked for
    /// only while recording: a read unrecorded pays nothing for it.)
    pub(crate) fn note_module(&self, key: &ResKey, bytes: &[u8]) {
        self.note(|r| Read::Hit {
            key: *key,
            layer: crate::MODULE_LABEL.into(),
            class: LayerClass::Erf,
            source: Source::Memory { hash: hash_of(bytes) },
            above: self.names_above(r, self.module_at()),
            part: Part::Whole,
        });
    }

    fn source(&self, r: &Recorder, i: usize, key: &ResKey) -> Source {
        let c = &self.layers[i].container;
        match c.file_of(key) {
            Some(path) => {
                let meta = std::fs::metadata(path).ok();
                let modified = (meta.as_ref())
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                Source::File {
                    path: path.to_path_buf(),
                    size: meta.map_or(0, |m| m.len()),
                    modified,
                    listing: *r.listings[i].get_or_init(|| c.listing()),
                }
            }
            None => Source::Memory { hash: c.read(key).map_or(0, |d| hash_of(&*d)) },
        }
    }

    /// A number of the names of the layers before the `n`th.
    fn names_above(&self, r: &Recorder, n: usize) -> u64 {
        let mut h = Stable::default();
        for (l, memo) in self.layers[..n].iter().zip(&r.names) {
            let names = memo.get_or_init(|| hash_of((&l.label, l.priority, l.container.names())));
            names.hash(&mut h);
        }
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use mg_core::{ResRef, ResType};

    use super::*;
    use crate::{DirContainer, ErfContainer, MemContainer, priority};

    fn key(n: &str, t: ResType) -> ResKey {
        ResKey::new(ResRef::from_str(n).unwrap(), t)
    }

    fn mem(files: &[(&str, ResType, &[u8])]) -> MemContainer {
        let mut m = MemContainer::new();
        for (n, t, d) in files {
            m.insert(key(n, *t), d.to_vec());
        }
        m
    }

    fn folder(name: &str) -> PathBuf {
        let dir = mg_testkit::scratch_dir(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// What `read` notes in a recording of its own.
    fn noted(rm: &ResMan, read: impl Fn(&ResMan)) -> Vec<Read> {
        let r = rm.record();
        read(rm);
        r.finish()
    }

    #[test]
    fn a_folders_file_is_noted_by_itself_not_by_the_folder() {
        let dir = folder("mg-resman-record-file");
        std::fs::write(dir.join("a.2da"), "2DA V2.0\n").unwrap();
        std::fs::write(dir.join("b.2da"), "2DA V2.0\n").unwrap();
        let mut rm = ResMan::new();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, DirContainer::open(&dir));
        let a = key("a", ResType::TWODA);
        let first = noted(&rm, |rm| drop(rm.get(&a).unwrap()));
        let [Read::Hit { source: Source::File { path, size, modified, .. }, layer, part, .. }] =
            &first[..]
        else {
            panic!("one hit: {first:?}")
        };
        assert_eq!(
            (path, *size, layer.as_str(), *part),
            (&dir.join("a.2da"), 9, "override", Part::Whole)
        );
        assert!(*modified > 0);

        // Another file of the folder changed: the same reads.
        std::fs::write(dir.join("b.2da"), "2DA V2.0\n\nchanged\n").unwrap();
        rm.rescan("override").unwrap();
        assert_eq!(noted(&rm, |rm| drop(rm.get(&a).unwrap())), first);

        // The file read changed: not.
        std::fs::write(dir.join("a.2da"), "2DA V2.0\n\n").unwrap();
        assert_ne!(noted(&rm, |rm| drop(rm.get(&a).unwrap())), first);
    }

    #[test]
    fn a_miss_changes_when_a_layer_gains_the_file_and_a_hit_when_one_above_does() {
        let dir = folder("mg-resman-record-miss");
        let mut rm = ResMan::new();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, DirContainer::open(&dir));
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("low", ResType::MDL, b"m")]));
        let gone = key("gone", ResType::MDL);
        let low = key("low", ResType::MDL);
        let before = noted(&rm, |rm| {
            assert!(rm.get(&gone).is_err());
            drop(rm.get(&low).unwrap());
        });
        assert!(
            matches!(&before[0], Read::Hit { key, layer, .. } if *key == low && layer == "base")
        );
        assert!(matches!(&before[1], Read::Miss { key, .. } if *key == gone));

        // Nothing changed: the same.
        assert_eq!(noted(&rm, |rm| drop((rm.get(&gone), rm.get(&low)))), before);

        // A file not looked for put over them: both change (the miss's
        // stack, the hit's layers above), though both read as before.
        std::fs::write(dir.join("other.mdl"), "x").unwrap();
        rm.rescan("override").unwrap();
        let after = noted(&rm, |rm| drop((rm.get(&gone), rm.get(&low))));
        assert_eq!(after.len(), 2);
        assert_ne!(after[0], before[0]);
        assert_ne!(after[1], before[1]);

        // The one missed put over them: read from there.
        std::fs::write(dir.join("gone.mdl"), "x").unwrap();
        rm.rescan("override").unwrap();
        let found = noted(&rm, |rm| drop(rm.get(&gone).unwrap()));
        assert!(matches!(&found[..], [Read::Hit { layer, .. }] if layer == "override"));
    }

    #[test]
    fn an_archive_is_noted_by_its_file_and_listing_and_memory_by_its_bytes() {
        let dir = folder("mg-resman-record-archive");
        let hak = dir.join("x.hak");
        let write_hak = |data: &[u8]| {
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            w.add(ResRef::from_str("r").unwrap(), ResType::TWODA, data.to_vec()).unwrap();
            std::fs::write(&hak, w.to_bytes().unwrap()).unwrap();
        };
        write_hak(b"x");
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:x", LayerClass::Erf, ErfContainer::open(&hak).unwrap());
        rm.add(priority::KEY, "mem", LayerClass::Key, mem(&[("m", ResType::TWODA, b"one")]));
        let r = key("r", ResType::TWODA);
        let m = key("m", ResType::TWODA);
        let reads = noted(&rm, |rm| drop((rm.get(&r).unwrap(), rm.get(&m).unwrap())));
        let Read::Hit { source: Source::File { path, listing, .. }, class, .. } = &reads[1] else {
            panic!("{reads:?}")
        };
        assert_eq!(
            (path, *listing, *class),
            (&hak, rm.layers()[0].container.listing(), LayerClass::Erf)
        );
        assert!(matches!(&reads[0], Read::Hit { source: Source::Memory { .. }, .. }));

        rm.replace("mem", mem(&[("m", ResType::TWODA, b"two")]));
        let again = noted(&rm, |rm| drop((rm.get(&r).unwrap(), rm.get(&m).unwrap())));
        assert_ne!(again[0], reads[0], "other bytes in memory");
        assert_eq!(again[1], reads[1]);
    }

    #[test]
    fn a_textures_probes_before_the_one_found_are_misses() {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("t", ResType::TGA, b"tga")]));
        let t = ResRef::from_str("t").unwrap();
        let reads = noted(&rm, |rm| assert_eq!(rm.texture(t).unwrap().0, ResType::TGA));
        let misses = reads
            .iter()
            .filter(|r| matches!(r, Read::Miss { key, .. } if key.restype == ResType::DDS));
        // (One DDS miss noted per class, the same read: kept once.)
        assert_eq!(misses.count(), 1);
        let hit = |part| Read::Hit {
            key: key("t", ResType::TGA),
            layer: "base".into(),
            class: LayerClass::Key,
            source: Source::Memory { hash: hash_of(&b"tga"[..]) },
            above: reads
                .iter()
                .find_map(|r| match r {
                    Read::Hit { above, .. } => Some(*above),
                    _ => None,
                })
                .unwrap(),
            part,
        };
        assert!(reads.contains(&hit(Part::Whole)), "{reads:?}");
        let probed = noted(&rm, |rm| assert_eq!(rm.texture_type(t), Some(ResType::TGA)));
        assert!(probed.contains(&hit(Part::Probe)));
    }

    #[test]
    fn the_module_read_in_its_place_and_a_first_part_are_noted_so() {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("b", ResType::MDL, b"binary")]));
        let k = key("k", ResType::UTC);
        let reads = noted(&rm, |rm| {
            let (_, from) = rm.get_over(&k, |_| Some(Cow::Borrowed(&b"edited"[..]))).unwrap();
            assert_eq!(from, crate::MODULE_LABEL);
            assert_eq!(&*rm.get_start(&key("b", ResType::MDL), 2).unwrap(), b"bi");
        });
        assert!(matches!(&reads[0], Read::Hit { part: Part::Start(2), .. }), "{reads:?}");
        assert!(matches!(&reads[1], Read::Hit { layer, source: Source::Memory { hash }, .. }
            if layer == crate::MODULE_LABEL && *hash == hash_of(&b"edited"[..])));
        let listed = noted(&rm, |rm| {
            rm.list(ResType::MDL);
            rm.copies(&k);
        });
        assert!(
            matches!(&listed[..], [Read::Listing { of: ListOf::Type(ResType::MDL), .. }, Read::Listing { of: ListOf::Copies(c), .. }] if *c == k)
        );
    }

    /// The module read in its place costs no second look for where it
    /// sits unless a recording is under way.
    #[test]
    fn a_module_read_unrecorded_looks_for_its_place_once() {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[]));
        let k = key("k", ResType::UTC);
        let scans = |rm: &ResMan| {
            MODULE_SCANS.with(|n| n.set(0));
            assert!(rm.get_over(&k, |_| Some(Cow::Borrowed(&b"m"[..]))).is_some());
            assert!(rm.texture_over(ResRef::from_str("t").unwrap(), |_| None).is_none());
            MODULE_SCANS.with(std::cell::Cell::get)
        };
        let bare = scans(&rm);
        let r = rm.record();
        assert_eq!(scans(&rm), bare + 1, "the recording's own look");
        drop(r);
        assert_eq!(scans(&rm), bare);
    }

    #[test]
    fn nothing_is_noted_without_a_recording_and_reads_are_the_same() {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("a", ResType::TWODA, b"a")]));
        let a = key("a", ResType::TWODA);
        assert!(!rm.recording());
        let bare = rm.get(&a).unwrap().into_owned();
        let r = rm.record();
        assert!(rm.recording());
        assert_eq!(rm.get(&a).unwrap().into_owned(), bare);
        assert_eq!(r.finish().len(), 1);
        assert!(!rm.recording(), "finished");
        let r = rm.record();
        drop(r);
        assert!(!rm.recording(), "dropped");
        assert!(rm.recordings.list.read().unwrap().is_empty());
        // Reads before a recording are not in it.
        drop(rm.get(&a));
        assert!(rm.record().finish().is_empty());
    }

    #[test]
    fn recordings_at_once_each_see_reads_from_other_threads() {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("a", ResType::TWODA, b"a")]));
        let outer = rm.record();
        let inner = rm.record();
        std::thread::scope(|s| {
            s.spawn(|| drop(rm.get(&key("a", ResType::TWODA))));
        });
        let seen = inner.finish();
        assert_eq!(seen.len(), 1);
        assert!(!rm.contains(&key("b", ResType::TWODA)));
        let all = outer.finish();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&seen[0]));
    }

    /// The recording's numbers are FNV-1a's, the same in every release.
    #[test]
    fn the_numbers_are_fnv_1a() {
        let one = |bytes: &[u8]| {
            let mut h = Stable::default();
            h.write(bytes);
            h.finish()
        };
        assert_eq!(one(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(one(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(one(b"foobar"), 0x8594_4171_f739_67e8);
    }

    /// Something kept outside the stack is noted as its keeper says, not
    /// as a layer's resource of the same name, and whatever the layers are.
    #[test]
    fn what_is_kept_outside_the_stack_is_noted_by_its_own_number() {
        let mut rm = ResMan::new();
        let k = key("custom", ResType::TLK);
        rm.note_memory(&k, "kept", Some(1));
        let of = |rm: &ResMan, hash| noted(rm, |rm| rm.note_memory(&k, "kept", hash));
        let (one, none) = (of(&rm, Some(1)), of(&rm, None));
        assert_eq!(
            one,
            [Read::Hit {
                key: k,
                layer: "kept".into(),
                class: LayerClass::Directory,
                source: Source::Memory { hash: 1 },
                above: 0,
                part: Part::Whole,
            }]
        );
        assert_eq!(none, [Read::Miss { key: k, stack: 0 }]);
        assert_ne!(of(&rm, Some(2)), one);
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("custom", ResType::TLK, b"t")]));
        assert_eq!((of(&rm, Some(1)), of(&rm, None)), (one, none));
    }

    #[test]
    fn a_cached_read_is_noted_again() {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, mem(&[("a", ResType::TWODA, b"a")]));
        let a = key("a", ResType::TWODA);
        let b = key("b", ResType::TWODA);
        let read = noted(&rm, |rm| drop((rm.get(&a), rm.get(&b))));
        assert_eq!(noted(&rm, |rm| (rm.note_read(&a), rm.note_read(&b)).0), read);
    }
}
