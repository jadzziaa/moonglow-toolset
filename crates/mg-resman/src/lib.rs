//! The resource manager: resolves a resource name to bytes through a stack of
//! containers in the game's content load order.
//!
//! A [`ResMan`] is a list of [`Layer`]s, highest priority first. A lookup
//! returns the resource from the first layer that has it, except for textures
//! ([`ResMan::texture`]), where the engine prefers DDS over TGA within each
//! [`LayerClass`] before moving to a lower class.
//!
//! Layers carry the engine's numeric [`priority`] and stay sorted by it.
//! [`GameInstall`] finds the game and user directories; [`ResMan::for_game`]
//! builds the base stack the toolset sees with no module open, and
//! [`ResMan::add_haks`] adds a module's haks.

mod container;
mod file_name;
mod install;
mod record;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

use mg_core::{ResRef, ResType};
use thiserror::Error;

pub use container::{
    Container, DirContainer, ERF_READ_LIMIT, ErfContainer, KeyContainer, MemContainer,
    is_file_or_link_to_one,
};
pub use file_name::{
    CASE_IGNORED, Listed, NO_FILE_NAME, differs_in_case, file_name_bytes, file_name_text,
    is_file_name, listed, name_of_file, named_file,
};
pub use install::{GameInstall, SharedGameBase, default_user_dir};
pub use record::{ListOf, Part, Read, Recording, Source};

/// A resource name and type.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResKey {
    pub resref: ResRef,
    pub restype: ResType,
}

impl ResKey {
    pub fn new(resref: ResRef, restype: ResType) -> ResKey {
        ResKey { resref, restype }
    }

    /// Parses `"name"` and a type; `None` if the name is not a valid resref.
    pub fn parse(name: &str, restype: ResType) -> Option<ResKey> {
        ResRef::from_str(name).ok().map(|r| ResKey::new(r, restype))
    }

    /// The resource's file in a folder (`name.ext`); an error for a name
    /// that is no file's there ([`ResRef::is_file_name`]: one read from a
    /// crafted archive may name a folder above it).
    pub fn path_in(&self, dir: &Path) -> std::io::Result<PathBuf> {
        if !self.resref.is_file_name() {
            let said = format!("{self:?}: the name is not a file's (it names a folder)");
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, said));
        }
        Ok(dir.join(self.to_string()))
    }
}

impl fmt::Debug for ResKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.resref, self.restype)
    }
}

impl fmt::Display for ResKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.resref.to_lowercase(), self.restype)
    }
}

#[derive(Debug, Error)]
pub enum ResError {
    #[error("{0} not found")]
    NotFound(ResKey),
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{path}: {message}")]
    Container { path: PathBuf, message: String },
}

impl ResError {
    pub(crate) fn io(path: &Path, source: std::io::Error) -> ResError {
        ResError::Io { path: path.into(), source }
    }
}

/// Where a layer sits in the engine's texture preference (DDS over TGA is
/// decided within a class before falling to the next class).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LayerClass {
    /// Loose files: override, development, portraits, module folders.
    Directory,
    /// NWSync content.
    NwSync,
    /// ERF archives: haks, the module, texture packs.
    Erf,
    /// The base game's KEY/BIF archives.
    Key,
}

/// The label of a module's own layer (`Module::stack_onto`'s): the layer
/// [`ResMan::get_over`] and [`ResMan::texture_over`] read from the module
/// being edited instead.
pub const MODULE_LABEL: &str = "module";

/// The engine's resource priorities (higher wins), from its content load
/// order (nwn.wiki "Content Load Order"; the engine scales them by 10^6).
/// Layers with equal priority rank in the order they were added, first
/// highest, as a module's haks do in `Mod_HakList` order.
pub mod priority {
    pub const TEMP: u32 = 99;
    pub const PORTRAITS_USER: u32 = 91;
    pub const PORTRAITS: u32 = 90;
    pub const VAULT_USER: u32 = 81;
    pub const VAULT: u32 = 80;
    pub const DEVELOPMENT_USER: u32 = 71;
    pub const DEVELOPMENT: u32 = 70;
    pub const RIM: u32 = 60;
    /// A hak of the module's on disk whose file is newer than the module's
    /// NWSync manifest: Moonglow's rule, not the engine's (which puts every
    /// hak under the manifest). The builder's newer work shows over the
    /// content the server published; an older hak stays under it.
    pub const HAK_OVER_NWSYNC: u32 = 41;
    /// Whether a layer of this priority is a hak's: the install's, the
    /// user's, or one moved over the NWSync layer.
    pub fn is_hak(priority: u32) -> bool {
        matches!(priority, HAK | HAK_USER | HAK_OVER_NWSYNC)
    }
    pub const NWSYNC: u32 = 40;
    /// Haks found in the user's `hak/` directory.
    pub const HAK_USER: u32 = 31;
    /// Haks found in the install's `data/hk/`.
    pub const HAK: u32 = 30;
    pub const CURRENT_GAME: u32 = 23;
    pub const SAVE_GAME: u32 = 22;
    /// The module: below its haks, above `override/`.
    pub const MODULE: u32 = 20;
    pub const USERPATCH: u32 = 13;
    pub const OVERRIDE: u32 = 12;
    /// Steam Workshop items' `override/` folders, under the user's.
    pub const WORKSHOP: u32 = 11;
    pub const AMBIENT_USER: u32 = 9;
    pub const MUSIC_USER: u32 = 8;
    pub const AMBIENT: u32 = 7;
    pub const MUSIC: u32 = 6;
    pub const PATCH: u32 = 3;
    pub const KEY: u32 = 1;
}

/// One container in the stack, with a label for diagnostics ("where does
/// this resource come from?").
#[derive(Debug)]
pub struct Layer {
    pub label: String,
    pub priority: u32,
    pub class: LayerClass,
    pub container: Box<dyn Container>,
    /// The container's [`Container::fingerprint`] when it was last read.
    pub fingerprint: u64,
}

impl Layer {
    fn changed(&self) -> bool {
        self.fingerprint != 0 && self.container.fingerprint() != self.fingerprint
    }

    fn rescan(&mut self) -> Result<(), ResError> {
        self.container.rescan()?;
        self.fingerprint = self.container.initial_fingerprint();
        Ok(())
    }

    /// Whether it is the game's own: the base game's KEY/BIF archives, or
    /// a layer at or under the patch's priority (the install's `data/`
    /// loose files). Every reader that tells the game's files from the
    /// rest asks this (a preview's files, a palette blueprint's source).
    pub fn is_stock(&self) -> bool {
        self.class == LayerClass::Key || self.priority <= priority::PATCH
    }
}

/// What tells one source of resources from every other the process
/// makes: a number of its own, never given again, held while the source
/// is. What is kept of a source by its number (the renderer's textures)
/// can be watched for the source being let go of ([`Identity::watch`]).
#[derive(Debug)]
pub struct Identity(std::sync::Arc<u64>);

impl Identity {
    pub fn new() -> Identity {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Identity(std::sync::Arc::new(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
    }

    /// Its number: never 0, and no other identity's.
    pub fn id(&self) -> u64 {
        *self.0
    }

    /// What says whether the identity is still held (`upgrade` gives
    /// `None` once it is let go of).
    pub fn watch(&self) -> std::sync::Weak<u64> {
        std::sync::Arc::downgrade(&self.0)
    }
}

impl Default for Identity {
    fn default() -> Identity {
        Identity::new()
    }
}

/// A stack of layers, highest priority first.
#[derive(Debug, Default)]
pub struct ResMan {
    layers: Vec<Layer>,
    identity: Identity,
    recordings: record::Recordings,
}

impl ResMan {
    pub fn new() -> ResMan {
        ResMan::default()
    }

    /// Which load order this is: each [`ResMan`] made has its own, kept
    /// as its layers change (what is kept by it is forgotten where the
    /// change calls for it, as the window forgets its textures).
    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    /// The layers, highest priority first.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// The layers in order, when the list itself matters. Unlike
    /// [`Self::layers`] (also used just to look up a label after a
    /// read), this notes the whole stack even if no layer qualifies.
    pub fn listed_layers(&self) -> &[Layer] {
        self.note_listing(ListOf::All);
        &self.layers
    }

    /// Adds a layer at a [`priority`], below existing layers of the same
    /// priority.
    pub fn add(
        &mut self,
        priority: u32,
        label: impl Into<String>,
        class: LayerClass,
        c: impl Container + 'static,
    ) {
        let at =
            self.layers.iter().position(|l| l.priority < priority).unwrap_or(self.layers.len());
        let fingerprint = c.initial_fingerprint();
        self.layers.insert(
            at,
            Layer { label: label.into(), priority, class, container: Box::new(c), fingerprint },
        );
    }

    /// Removes and returns the layer with this label.
    pub fn remove(&mut self, label: &str) -> Option<Layer> {
        let i = self.layers.iter().position(|l| l.label == label)?;
        Some(self.layers.remove(i))
    }

    /// Remove matching layers in one pass. Labels need not be unique.
    pub fn remove_layers(&mut self, gone: impl Fn(&Layer) -> bool) {
        self.layers.retain(|layer| !gone(layer));
    }

    /// Gives the layer with this label another priority: it goes below
    /// the layers of that priority there are (so layers moved one by one,
    /// in an order, keep it). Whether there is such a layer.
    pub fn move_to(&mut self, label: &str, priority: u32) -> bool {
        let Some(i) = self.layers.iter().position(|l| l.label == label) else { return false };
        let mut layer = self.layers.remove(i);
        layer.priority = priority;
        let at =
            self.layers.iter().position(|l| l.priority < priority).unwrap_or(self.layers.len());
        self.layers.insert(at, layer);
        true
    }

    /// The layer with this label, to change in place.
    pub fn layer_mut(&mut self, label: &str) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.label == label)
    }

    /// Puts another container in a layer, keeping the layer's place among
    /// those of its priority (removing and adding it again would put it
    /// last); returns the one it held.
    pub fn replace(
        &mut self,
        label: &str,
        c: impl Container + 'static,
    ) -> Option<Box<dyn Container>> {
        let layer = self.layer_mut(label)?;
        layer.fingerprint = c.initial_fingerprint();
        Some(std::mem::replace(&mut layer.container, Box::new(c)))
    }

    /// Reads a layer's container again from disk ([`Container::rescan`]):
    /// a folder's new and removed files, an archive written again.
    /// `Ok(false)`: no layer has this label.
    pub fn rescan(&mut self, label: &str) -> Result<bool, ResError> {
        let Some(layer) = self.layer_mut(label) else { return Ok(false) };
        layer.rescan()?;
        Ok(true)
    }

    /// The layers whose files changed on disk since they were read: haks
    /// written again, files added, removed or changed in a folder.
    pub fn changed_layers(&self, which: impl Fn(&Layer) -> bool) -> Vec<String> {
        self.layers.iter().filter(|l| which(l) && l.changed()).map(|l| l.label.clone()).collect()
    }

    /// Reload all changed layers in place, even if an earlier one failed.
    /// Use [Self::reload_changes] to also get the successes on error.
    pub fn reload_changed(
        &mut self,
        which: impl Fn(&Layer) -> bool,
    ) -> Result<Vec<String>, ResError> {
        let (changed, error) = self.reload_changes(which);
        error.map_or(Ok(changed), Err)
    }

    /// The layers reloaded and the first error, if any. A failed layer
    /// keeps its previous fingerprint so the next reload tries it again.
    pub fn reload_changes(
        &mut self,
        which: impl Fn(&Layer) -> bool,
    ) -> (Vec<String>, Option<ResError>) {
        let (mut changed, mut error) = (Vec::new(), None);
        for layer in self.layers.iter_mut().filter(|l| which(l) && l.changed()) {
            match layer.rescan() {
                Ok(()) => changed.push(layer.label.clone()),
                Err(e) => {
                    error.get_or_insert(e);
                }
            }
        }
        (changed, error)
    }

    /// The index of the layer that provides a resource, unrecorded.
    fn locate(&self, key: &ResKey) -> Option<usize> {
        self.layers.iter().position(|l| l.container.contains(key))
    }

    /// The index of the layer that provides a resource.
    pub fn find(&self, key: &ResKey) -> Option<usize> {
        let found = self.locate(key);
        match found {
            Some(i) => self.note_hit(i, key, Part::Probe),
            None => self.note_miss(key),
        }
        found
    }

    /// The index of the highest layer that has a resource among those
    /// `which` takes (by its label, priority or class): the haks' copy,
    /// or the one under the module's. Not found, it is noted as missed by
    /// the whole stack; found, with the names of every layer above it,
    /// those `which` refuses too.
    pub fn find_where(&self, key: &ResKey, which: impl Fn(&Layer) -> bool) -> Option<usize> {
        let found = self.layers.iter().position(|l| which(l) && l.container.contains(key));
        match found {
            Some(i) => self.note_hit(i, key, Part::Probe),
            None => self.note_miss(key),
        }
        found
    }

    pub fn contains(&self, key: &ResKey) -> bool {
        self.find(key).is_some()
    }

    /// The label of the layer that provides a resource.
    pub fn origin(&self, key: &ResKey) -> Option<&str> {
        self.find(key).map(|i| self.layers[i].label.as_str())
    }

    /// The bytes of a resource from the highest layer that has it.
    pub fn get(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        let Some(i) = self.locate(key) else {
            self.note_miss(key);
            return Err(ResError::NotFound(*key));
        };
        self.note_hit(i, key, Part::Whole);
        self.layers[i].container.read(key)
    }

    /// The first `n` bytes of a resource from the highest layer that has
    /// it ([`Container::read_start`]).
    pub fn get_start(&self, key: &ResKey, n: usize) -> Result<Cow<'_, [u8]>, ResError> {
        let Some(i) = self.locate(key) else {
            self.note_miss(key);
            return Err(ResError::NotFound(*key));
        };
        self.note_hit(i, key, Part::Start(n));
        self.layers[i].container.read_start(key, n)
    }

    /// Convenience: [`ResMan::get`] by name and type.
    pub fn get_named(&self, name: &str, restype: ResType) -> Result<Cow<'_, [u8]>, ResError> {
        let key = ResKey::parse(name, restype).ok_or_else(|| ResError::Container {
            path: PathBuf::new(),
            message: format!("invalid resref {name:?}"),
        })?;
        self.get(&key)
    }

    /// Resolves a texture the way the engine does: within each layer class
    /// (directories, NWSync, ERFs, keys), a DDS anywhere in the class wins
    /// over a TGA; only then does a lower class count. Returns the type found.
    pub fn texture(&self, resref: ResRef) -> Option<(ResType, Cow<'_, [u8]>)> {
        let (restype, i) = self.texture_at(resref, Part::Whole)?;
        let key = ResKey::new(resref, restype);
        self.layers[i].container.read(&key).ok().map(|d| (restype, d))
    }

    /// [`ResMan::texture`] for a texture with the rippling procedure (its
    /// TXI's `proceduretype arturo`, not shiny water): its TGA wherever it
    /// is in the load order, over a DDS of it in the same layer or a
    /// higher one; the DDS only where there is no TGA. The client reads
    /// one so (mg-corpus-tests' `procedure_dds_beside_tga`: the game's
    /// `tde01_lava01`, a DDS and a TGA both in the key, ripples its TGA).
    pub fn texture_tga_first(&self, resref: ResRef) -> Option<(ResType, Cow<'_, [u8]>)> {
        let (restype, i) = self.tga_first_at(resref, Part::Whole)?;
        let key = ResKey::new(resref, restype);
        self.layers[i].container.read(&key).ok().map(|d| (restype, d))
    }

    /// Where [`ResMan::texture_tga_first`] finds a texture, without
    /// reading it.
    pub fn texture_layer_tga_first(&self, resref: ResRef) -> Option<(ResType, usize)> {
        self.tga_first_at(resref, Part::Probe)
    }

    fn tga_first_at(&self, resref: ResRef, part: Part) -> Option<(ResType, usize)> {
        let tga = ResKey::new(resref, ResType::TGA);
        match self.locate(&tga) {
            Some(i) => {
                self.note_hit(i, &tga, part);
                Some((ResType::TGA, i))
            }
            None => {
                self.note_miss(&tga);
                self.texture_at(resref, part)
            }
        }
    }

    /// Where [`ResMan::texture`] finds a texture, noting each type and
    /// class it looked in before as a miss (a DDS put there later is
    /// read instead) and the one found as read so.
    fn texture_at(&self, resref: ResRef, part: Part) -> Option<(ResType, usize)> {
        let classes = [LayerClass::Directory, LayerClass::NwSync, LayerClass::Erf, LayerClass::Key];
        for class in classes {
            for restype in [ResType::DDS, ResType::TGA] {
                let key = ResKey::new(resref, restype);
                let has = |l: &Layer| l.class == class && l.container.contains(&key);
                if let Some(i) = self.layers.iter().position(has) {
                    self.note_hit(i, &key, part);
                    return Some((restype, i));
                }
                self.note_miss(&key);
            }
        }
        None
    }

    /// Where the module sits among the layers: the index of the first
    /// below it (below the haks, over `override/`).
    fn module_at(&self) -> usize {
        #[cfg(test)]
        record::MODULE_SCANS.with(|n| n.set(n.get() + 1));
        self.layers.iter().position(|l| l.priority <= priority::MODULE).unwrap_or(self.layers.len())
    }

    /// The layers in the order they are searched, each with its index,
    /// with the module's own (labeled [`MODULE_LABEL`]) left out and
    /// `None` where the module sits, below the haks and over `override/`.
    fn with_module_at(&self) -> impl Iterator<Item = Option<(usize, &Layer)>> {
        let at = self.module_at();
        let above = self.layers[..at].iter().enumerate().map(Some);
        let below = self.layers[at..].iter().enumerate().map(move |(i, l)| Some((at + i, l)));
        above
            .chain(std::iter::once(None))
            .chain(below)
            .filter(|l| l.is_none_or(|(_, l)| l.label != MODULE_LABEL))
    }

    /// [`ResMan::get`] with the module read from `module` (the module
    /// being edited, its unsaved changes too) in place of its layer, where
    /// the game puts it: below its haks, over `override/`. The bytes and
    /// the label of the layer they are from ([`MODULE_LABEL`] for the
    /// module's).
    pub fn get_over<'a>(
        &'a self,
        key: &ResKey,
        module: impl Fn(&ResKey) -> Option<Cow<'a, [u8]>>,
    ) -> Option<(Cow<'a, [u8]>, &'a str)> {
        for layer in self.with_module_at() {
            match layer {
                None => {
                    if let Some(d) = module(key) {
                        self.note_module(key, &d);
                        return Some((d, MODULE_LABEL));
                    }
                }
                Some((i, l)) if l.container.contains(key) => {
                    self.note_hit(i, key, Part::Whole);
                    return l.container.read(key).ok().map(|d| (d, l.label.as_str()));
                }
                Some(_) => {}
            }
        }
        self.note_miss(key);
        None
    }

    /// [`ResMan::texture`] with the module read from `module` in place of
    /// its layer, among the ERFs below the haks ([`ResMan::get_over`]):
    /// the type, the bytes and the label of the layer they are from.
    pub fn texture_over<'a>(
        &'a self,
        resref: ResRef,
        module: impl Fn(&ResKey) -> Option<Cow<'a, [u8]>>,
    ) -> Option<(ResType, Cow<'a, [u8]>, &'a str)> {
        let classes = [LayerClass::Directory, LayerClass::NwSync, LayerClass::Erf, LayerClass::Key];
        for class in classes {
            for restype in [ResType::DDS, ResType::TGA] {
                let key = ResKey::new(resref, restype);
                for layer in self.with_module_at() {
                    match layer {
                        None if class == LayerClass::Erf => {
                            if let Some(d) = module(&key) {
                                self.note_module(&key, &d);
                                return Some((restype, d, MODULE_LABEL));
                            }
                        }
                        Some((i, l)) if l.class == class && l.container.contains(&key) => {
                            self.note_hit(i, &key, Part::Whole);
                            return l
                                .container
                                .read(&key)
                                .ok()
                                .map(|d| (restype, d, l.label.as_str()));
                        }
                        _ => {}
                    }
                }
                self.note_miss(&key);
            }
        }
        None
    }

    /// The type [`ResMan::texture`] finds for a texture (DDS or TGA),
    /// without reading it.
    pub fn texture_type(&self, resref: ResRef) -> Option<ResType> {
        self.texture_layer(resref).map(|(t, _)| t)
    }

    /// The type [`ResMan::texture`] finds for a texture (DDS or TGA) and
    /// the index of the layer it reads it from, without reading it.
    pub fn texture_layer(&self, resref: ResRef) -> Option<(ResType, usize)> {
        self.texture_at(resref, Part::Probe)
    }

    /// Every distinct resource with the index of the layer that provides it
    /// (the highest that has it), sorted by name and type.
    pub fn entries(&self) -> Vec<(ResKey, usize)> {
        self.note_listing(ListOf::All);
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for (i, l) in self.layers.iter().enumerate() {
            for k in l.container.keys() {
                if seen.insert(k) {
                    out.push((k, i));
                }
            }
        }
        out.sort_by_key(|(k, _)| (k.resref, k.restype.extension().unwrap_or_default()));
        out
    }

    /// The layers that have a resource, highest first: the first has the
    /// copy the game reads, the others the copies it overrides.
    pub fn copies(&self, key: &ResKey) -> Vec<usize> {
        self.note_listing(ListOf::Copies(*key));
        let has = |(_, l): &(usize, &Layer)| l.container.contains(key);
        self.layers.iter().enumerate().filter(has).map(|(i, _)| i).collect()
    }

    /// Look up one particular copy, even when labels repeat.
    fn copy_in(&self, layer: usize, key: &ResKey, part: Part) -> Result<&Layer, ResError> {
        if let Some(l) = self.layers.get(layer)
            && l.container.contains(key)
        {
            self.note_hit(layer, key, part);
            Ok(l)
        } else {
            self.note_listing(ListOf::Copies(*key));
            Err(ResError::NotFound(*key))
        }
    }

    /// Whether layer `layer` has a copy of the resource.
    pub fn contains_in(&self, layer: usize, key: &ResKey) -> bool {
        self.copy_in(layer, key, Part::Probe).is_ok()
    }

    /// Notes a cached read of one layer's copy, as [`Self::get_in`] would.
    pub fn note_read_in(&self, layer: usize, key: &ResKey) {
        if self.recording() {
            let _ = self.copy_in(layer, key, Part::Whole);
        }
    }

    /// The bytes of a resource as one layer has it (whether or not a
    /// higher one overrides it).
    pub fn get_in(&self, layer: usize, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        self.copy_in(layer, key, Part::Whole)?.container.read(key)
    }

    /// The first `n` bytes of a resource as one layer has it.
    pub fn get_start_in(
        &self,
        layer: usize,
        key: &ResKey,
        n: usize,
    ) -> Result<Cow<'_, [u8]>, ResError> {
        self.copy_in(layer, key, Part::Start(n))?.container.read_start(key, n)
    }

    /// The names one layer lists, in any order (none where there is no
    /// such layer). Read from its [`Layer::container`] instead, they are
    /// in no [recording](ResMan::record).
    pub fn keys_in(&self, layer: usize) -> impl Iterator<Item = ResKey> + '_ {
        self.note_listing(ListOf::All);
        self.layers.get(layer).into_iter().flat_map(|l| l.container.keys())
    }

    /// The names the layers `which` takes list, each with its layer's
    /// index: the highest layer's first, each layer's in any order, one
    /// that several have once for each. It is noted where `which` takes
    /// no layer too: one added later may be taken.
    pub fn keys_where(
        &self,
        which: impl Fn(&Layer) -> bool,
    ) -> impl Iterator<Item = (usize, ResKey)> {
        self.note_listing(ListOf::All);
        (self.layers.iter().enumerate())
            .filter(move |(_, l)| which(l))
            .flat_map(|(i, l)| l.container.keys().map(move |k| (i, k)))
    }

    /// What one layer lists and the game can't read
    /// ([`Container::unreadable`]). That goes by where an archive's
    /// resources start, which its names' number takes in; the first one
    /// found is noted as looked for too, which names the archive's file.
    pub fn unreadable_in(&self, layer: usize) -> Vec<ResKey> {
        self.note_listing(ListOf::All);
        let keys = self.layers.get(layer).map(|l| l.container.unreadable()).unwrap_or_default();
        if let Some(first) = keys.first() {
            self.note_hit(layer, first, Part::Probe);
        }
        keys
    }

    /// Every resource with every layer that has it, highest first (the
    /// first is the copy the game reads), sorted by name and type: what
    /// [`entries`](Self::entries) gives, and the copies it overrides.
    pub fn every_copy(&self) -> Vec<(ResKey, Vec<usize>)> {
        self.note_listing(ListOf::All);
        let hint = self.layers.iter().map(|l| l.container.keys().size_hint().0).max().unwrap_or(0);
        let mut at: HashMap<ResKey, Vec<usize>> = HashMap::with_capacity(hint);
        for (i, l) in self.layers.iter().enumerate() {
            for k in l.container.keys() {
                let layers = at.entry(k).or_default();
                // (A layer lists a key once; a container that lists it
                // twice still has one copy of it.)
                if layers.last() != Some(&i) {
                    layers.push(i);
                }
            }
        }
        let mut out: Vec<(ResKey, Vec<usize>)> = at.into_iter().collect();
        out.sort_by_key(|(k, _)| (k.resref, k.restype.extension().unwrap_or_default()));
        out
    }

    /// Every distinct resource of a type across all layers, sorted by name.
    pub fn list(&self, restype: ResType) -> Vec<ResRef> {
        self.note_listing(ListOf::Type(restype));
        let mut seen = HashSet::new();
        for l in &self.layers {
            for k in l.container.keys() {
                if k.restype == restype {
                    seen.insert(k.resref);
                }
            }
        }
        let mut v: Vec<ResRef> = seen.into_iter().collect();
        v.sort();
        v
    }
}

/// Whether a Name Filter (a `Filter` cell of `rrf_nss.2da`, as Aurora's
/// Select Resource reads it) takes the script `name`: a prefix, the
/// campaigns' first two letters (`nw`, `x0`, `x1`, `x2`) standing for one
/// another. Aurora's Module (`nw_o0_`) lists the game's `nw_o0_*`,
/// `x0_o0_*` and `x2_o0_*` (14), and Creature_AI (`nw_c`) 583 scripts,
/// `x1_c*` among them and not the three `x3_c*` (seen in Aurora on
/// 2026-12-02: `aurora-scriptfield/28-filter-module.png`,
/// `45-creature-ai.png`). A filter of other letters is taken as a plain
/// prefix: inferred, not seen in Aurora.
pub fn name_filter_takes(name: &str, filter: &str) -> bool {
    const CAMPAIGNS: [&str; 4] = ["nw", "x0", "x1", "x2"];
    let (name, filter) = (name.to_ascii_lowercase(), filter.to_ascii_lowercase());
    let campaign = |s: &str| s.get(..2).is_some_and(|p| CAMPAIGNS.contains(&p));
    match campaign(&filter) && campaign(&name) {
        true => name[2..].starts_with(&filter[2..]),
        false => name.starts_with(&filter),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_name_filter_takes_the_campaigns_as_one() {
        use super::name_filter_takes as takes;
        assert!(takes("nw_o0_death", "nw_o0_") && takes("x0_o0_death", "nw_o0_"));
        assert!(takes("x1_chp1_death", "nw_c") && !takes("x2_def_spawn", "nw_c"));
        assert!(!takes("x3_c2_pm_hb", "nw_c"), "x3 is not one of them");
        assert!(takes("NW_C2_DEFAULT1", "nw_c"), "case");
        assert!(
            takes("my_script", "my_") && !takes("xmy_script", "my_"),
            "other letters: a prefix"
        );
        assert!(takes("anything", ""), "no filter");
        assert!(!takes("n", "nw_c"), "short");
    }
    use super::*;

    fn key(n: &str, t: ResType) -> ResKey {
        ResKey::parse(n, t).unwrap()
    }

    #[test]
    fn entries_name_the_providing_layer() {
        let (mut low, mut high) = (MemContainer::new(), MemContainer::new());
        low.insert(key("a", ResType::NSS), b"low".to_vec());
        low.insert(key("b", ResType::NSS), b"low".to_vec());
        high.insert(key("a", ResType::NSS), b"high".to_vec());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "low", LayerClass::Key, low);
        rm.add(priority::OVERRIDE, "high", LayerClass::Directory, high);
        let entries: Vec<(String, &str)> = rm
            .entries()
            .iter()
            .map(|(k, i)| (k.to_string(), rm.layers()[*i].label.as_str()))
            .collect();
        assert_eq!(entries, [("a.nss".to_string(), "high"), ("b.nss".to_string(), "low")]);
    }

    /// A layer given another priority goes below those of that priority:
    /// haks moved over NWSync one by one keep the order they had.
    #[test]
    fn a_layer_moved_keeps_the_order_of_those_moved() {
        let t = key("t", ResType::TWODA);
        let mut rm = ResMan::new();
        for name in ["a", "b", "c"] {
            let mut c = MemContainer::new();
            c.insert(t, name.as_bytes().to_vec());
            rm.add(priority::HAK_USER, format!("hak:{name}"), LayerClass::Erf, c);
        }
        let mut sync = MemContainer::new();
        sync.insert(t, b"nwsync".to_vec());
        rm.add(priority::NWSYNC, "nwsync", LayerClass::NwSync, sync);
        assert_eq!(&*rm.get(&t).unwrap(), b"nwsync");
        assert!(rm.move_to("hak:b", priority::HAK_OVER_NWSYNC));
        assert!(rm.move_to("hak:c", priority::HAK_OVER_NWSYNC));
        assert!(!rm.move_to("hak:none", priority::HAK_OVER_NWSYNC));
        let labels: Vec<&str> = rm.layers().iter().map(|l| l.label.as_str()).collect();
        assert_eq!(labels, ["hak:b", "hak:c", "nwsync", "hak:a"]);
        assert_eq!(&*rm.get(&t).unwrap(), b"b");
    }

    /// Two haks with the same table (a builder's report: the resource
    /// browser found only the one the game reads): every copy, highest
    /// first, each readable from its own layer.
    #[test]
    fn every_copy_of_a_resource_is_found() {
        let (mut game, mut lower, mut upper) =
            (MemContainer::new(), MemContainer::new(), MemContainer::new());
        let portraits = key("portraits", ResType::TWODA);
        game.insert(portraits, b"game".to_vec());
        game.insert(key("classes", ResType::TWODA), b"game".to_vec());
        lower.insert(portraits, b"lower".to_vec());
        upper.insert(portraits, b"upper".to_vec());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        // (Haks of equal priority rank in the order added, first highest.)
        rm.add(priority::HAK, "hak:upper", LayerClass::Erf, upper);
        rm.add(priority::HAK, "hak:lower", LayerClass::Erf, lower);
        let labels = |layers: &[usize]| -> Vec<String> {
            layers.iter().map(|&i| rm.layers()[i].label.clone()).collect()
        };
        assert_eq!(labels(&rm.copies(&portraits)), ["hak:upper", "hak:lower", "key:nwn_base"]);
        let every = rm.every_copy();
        let found: Vec<(String, Vec<String>)> =
            every.iter().map(|(k, l)| (k.to_string(), labels(l))).collect();
        assert_eq!(
            found,
            [
                ("classes.2da".to_string(), vec!["key:nwn_base".to_string()]),
                (
                    "portraits.2da".to_string(),
                    vec!["hak:upper".into(), "hak:lower".into(), "key:nwn_base".into()]
                ),
            ]
        );
        let copies = rm.copies(&portraits);
        let data: Vec<Vec<u8>> =
            copies.iter().map(|&i| rm.get_in(i, &portraits).unwrap().into_owned()).collect();
        assert_eq!(data, [b"upper".to_vec(), b"lower".to_vec(), b"game".to_vec()]);
        assert_eq!(&*rm.get(&portraits).unwrap(), b"upper", "the game reads the highest");
        // A layer without it, and one past the last.
        let classes = key("classes", ResType::TWODA);
        assert!(matches!(rm.get_in(copies[0], &classes), Err(ResError::NotFound(_))));
        assert!(rm.get_in(99, &portraits).is_err());
    }

    #[test]
    fn higher_layers_win_and_list_is_distinct() {
        let mut low = MemContainer::new();
        low.insert(key("a", ResType::TWODA), &b"low"[..]);
        low.insert(key("b", ResType::TWODA), &b"b"[..]);
        let mut high = MemContainer::new();
        high.insert(key("A", ResType::TWODA), &b"high"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "low", LayerClass::Key, low);
        rm.add(priority::OVERRIDE, "high", LayerClass::Directory, high);
        assert_eq!(rm.get(&key("a", ResType::TWODA)).unwrap().as_ref(), b"high");
        assert_eq!(rm.origin(&key("b", ResType::TWODA)), Some("low"));
        assert!(matches!(rm.get(&key("c", ResType::TWODA)), Err(ResError::NotFound(_))));
        let names: Vec<String> = rm.list(ResType::TWODA).iter().map(|r| r.to_string()).collect();
        assert_eq!(names.len(), 2);
        assert!(rm.remove("high").is_some());
        assert_eq!(rm.get(&key("a", ResType::TWODA)).unwrap().as_ref(), b"low");
    }

    #[test]
    fn texture_prefers_dds_within_a_class() {
        let mut hak1 = MemContainer::new();
        hak1.insert(key("tex", ResType::TGA), &b"tga-hak1"[..]);
        let mut hak2 = MemContainer::new();
        hak2.insert(key("tex", ResType::DDS), &b"dds-hak2"[..]);
        let mut bif = MemContainer::new();
        bif.insert(key("tex", ResType::DDS), &b"dds-bif"[..]);
        let mut ovr = MemContainer::new();
        ovr.insert(key("other", ResType::TGA), &b"tga-ovr"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, bif);
        rm.add(priority::HAK, "hak1", LayerClass::Erf, hak1);
        rm.add(priority::HAK, "hak2", LayerClass::Erf, hak2);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, ovr);
        assert_eq!(
            rm.layers().iter().map(|l| l.label.as_str()).collect::<Vec<_>>(),
            ["hak1", "hak2", "override", "base"],
            "sorted by priority, equal priorities in insertion order"
        );
        let tex = ResRef::from_str("tex").unwrap();
        let (t, d) = rm.texture(tex).unwrap();
        assert_eq!((t, d.as_ref()), (ResType::DDS, &b"dds-hak2"[..]));
        // The layer it is read from: hak2's DDS over hak1's TGA, though
        // hak1 is higher.
        let label =
            |rm: &ResMan, r| rm.texture_layer(r).map(|(t, i)| (t, rm.layers()[i].label.clone()));
        assert_eq!(label(&rm, tex), Some((ResType::DDS, "hak2".to_string())));
        // A TGA in a directory beats a DDS in a lower class, whatever the
        // priorities.
        let other = ResRef::from_str("other").unwrap();
        assert_eq!(rm.texture(other).unwrap().0, ResType::TGA);
        assert_eq!(label(&rm, other), Some((ResType::TGA, "override".to_string())));
        assert_eq!(rm.texture_layer(ResRef::from_str("none").unwrap()), None);
        // A rippling texture's TGA wherever it is: hak1's over hak2's DDS,
        // the key's under the override's DDS; the DDS where there is no TGA.
        let first = |rm: &ResMan, r| {
            rm.texture_layer_tga_first(r).map(|(t, i)| (t, rm.layers()[i].label.clone()))
        };
        assert_eq!(first(&rm, tex), Some((ResType::TGA, "hak1".to_string())));
        assert_eq!(rm.texture_tga_first(tex).unwrap().1.as_ref(), b"tga-hak1");
        let mut low = MemContainer::new();
        low.insert(key("lava", ResType::DDS), &b"dds-bif"[..]);
        low.insert(key("lava", ResType::TGA), &b"tga-bif"[..]);
        low.insert(key("ddsonly", ResType::DDS), &b"dds-bif"[..]);
        let mut high = MemContainer::new();
        high.insert(key("lava", ResType::DDS), &b"dds-ovr"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, low);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, high);
        let lava = ResRef::from_str("lava").unwrap();
        assert_eq!(first(&rm, lava), Some((ResType::TGA, "base".to_string())));
        assert_eq!(label(&rm, lava), Some((ResType::DDS, "override".to_string())));
        let dds = ResRef::from_str("ddsonly").unwrap();
        assert_eq!(first(&rm, dds), Some((ResType::DDS, "base".to_string())));
        assert_eq!(rm.texture_tga_first(ResRef::from_str("none").unwrap()), None);
    }

    /// The module being edited is read in its layer's place: below the
    /// haks and over `override/` for a resource, among the ERFs below the
    /// haks for a texture (a directory's TGA still over it); its unsaved
    /// changes over the layer's copy, which is never read.
    #[test]
    fn the_module_being_edited_is_read_in_its_place() {
        let mut hak = MemContainer::new();
        hak.insert(key("po_both", ResType::TGA), &b"hak"[..]);
        hak.insert(key("both", ResType::TWODA), &b"hak"[..]);
        let mut stale = MemContainer::new();
        for (name, t) in
            [("po_both", ResType::TGA), ("po_mod", ResType::TGA), ("mod", ResType::TWODA)]
        {
            stale.insert(key(name, t), &b"saved"[..]);
        }
        let mut ovr = MemContainer::new();
        ovr.insert(key("po_ovr", ResType::TGA), &b"override"[..]);
        ovr.insert(key("mod", ResType::TWODA), &b"override"[..]);
        let mut bif = MemContainer::new();
        bif.insert(key("po_mod", ResType::DDS), &b"bif"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:base", LayerClass::Key, bif);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, ovr);
        rm.add(priority::MODULE, MODULE_LABEL, LayerClass::Erf, stale);
        rm.add(priority::HAK, "hak:pics", LayerClass::Erf, hak);
        let mut live = MemContainer::new();
        for (name, t) in [
            ("po_both", ResType::TGA),
            ("po_mod", ResType::TGA),
            ("po_ovr", ResType::TGA),
            ("both", ResType::TWODA),
            ("mod", ResType::TWODA),
        ] {
            live.insert(key(name, t), &b"edited"[..]);
        }
        let module = |k: &ResKey| live.read(k).ok();
        let texture = |name: &str| {
            let (t, d, l) = rm.texture_over(ResRef::from_str(name).unwrap(), module).unwrap();
            (t, String::from_utf8(d.into_owned()).unwrap(), l.to_owned())
        };
        assert_eq!(texture("po_both"), (ResType::TGA, "hak".into(), "hak:pics".into()));
        // The module's TGA over the keys' DDS: a class decides first.
        assert_eq!(texture("po_mod"), (ResType::TGA, "edited".into(), MODULE_LABEL.into()));
        assert_eq!(texture("po_ovr"), (ResType::TGA, "override".into(), "override".into()));
        let get = |name: &str| {
            let (d, l) = rm.get_over(&key(name, ResType::TWODA), module).unwrap();
            (String::from_utf8(d.into_owned()).unwrap(), l.to_owned())
        };
        assert_eq!(get("both"), ("hak".into(), "hak:pics".into()));
        assert_eq!(get("mod"), ("edited".into(), MODULE_LABEL.into()));
        // Nothing in the module being edited: the saved layer isn't read.
        let none = |_: &ResKey| None;
        assert_eq!(rm.get_over(&key("mod", ResType::TWODA), none).unwrap().1, "override");
        assert!(rm.texture_over(ResRef::from_str("po_none").unwrap(), none).is_none());
    }

    /// A file linked into a folder is one of its resources, as the game
    /// reads it (`engine_linked_files`); a link to a folder is not
    /// followed; and the linked file changed is the folder changed (the
    /// review's Z3: a linked model or script was not in the load order).
    #[cfg(unix)]
    #[test]
    fn a_folder_s_linked_files_are_its_resources() {
        let dir = mg_testkit::scratch_dir("mg-resman-linked");
        let (outside, dev) = (dir.join("build"), dir.join("development"));
        std::fs::create_dir_all(outside.join("deeper")).unwrap();
        std::fs::create_dir_all(&dev).unwrap();
        std::fs::write(outside.join("linked.nss"), b"void main() {}").unwrap();
        std::fs::write(outside.join("deeper/inside.nss"), b"void main() {}").unwrap();
        std::fs::write(dev.join("plain.nss"), b"void main() {}").unwrap();
        std::os::unix::fs::symlink(outside.join("linked.nss"), dev.join("linked.nss")).unwrap();
        std::os::unix::fs::symlink(outside.join("deeper"), dev.join("deeper")).unwrap();
        std::os::unix::fs::symlink(outside.join("gone.nss"), dev.join("gone.nss")).unwrap();
        let c = DirContainer::open(&dev);
        let mut keys: Vec<String> = c.keys().map(|k| k.to_string()).collect();
        keys.sort();
        assert_eq!(keys, ["linked.nss", "plain.nss"], "a link to a folder or to nothing: not");
        let linked = ResKey::parse("linked", ResType::NSS).unwrap();
        assert_eq!(&*c.read(&linked).unwrap(), b"void main() {}");
        let before = Container::fingerprint(&c);
        std::fs::write(outside.join("linked.nss"), b"void main() { int n; }").unwrap();
        assert_ne!(Container::fingerprint(&c), before, "its file changed: the folder changed");
    }

    #[test]
    fn layers_change_in_place() {
        let one = |data: &'static [u8]| {
            let mut c = MemContainer::new();
            c.insert(key("x", ResType::NSS), data);
            c
        };
        let mut rm = ResMan::new();
        rm.add(priority::HAK, "first", LayerClass::Erf, one(b"1"));
        rm.add(priority::HAK, "second", LayerClass::Erf, one(b"2"));
        assert!(rm.replace("first", one(b"one")).is_some());
        let labels: Vec<&str> = rm.layers().iter().map(|l| l.label.as_str()).collect();
        assert_eq!(labels, ["first", "second"], "the same place among equals");
        assert_eq!(rm.get(&key("x", ResType::NSS)).unwrap().as_ref(), b"one");
        assert!(rm.replace("third", one(b"3")).is_none());

        // An older module can have the same label as a layer above it.
        rm.add(priority::MODULE, "first", LayerClass::Erf, one(b"module"));
        rm.remove_layers(|l| l.priority == priority::MODULE);
        assert_eq!(rm.layers().len(), 2);
        assert_eq!(rm.get(&key("x", ResType::NSS)).unwrap().as_ref(), b"one");

        let dir = mg_testkit::scratch_dir("mg-resman-rescan");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        rm.add(priority::OVERRIDE, "folder", LayerClass::Directory, DirContainer::open(&dir));
        assert!(!rm.contains(&key("new", ResType::NSS)));
        std::fs::write(dir.join("new.nss"), b"void main() {}").unwrap();
        assert!(rm.rescan("folder").unwrap());
        assert!(rm.contains(&key("new", ResType::NSS)), "a file added since it was opened");
        std::fs::remove_file(dir.join("new.nss")).unwrap();
        rm.rescan("folder").unwrap();
        assert!(!rm.contains(&key("new", ResType::NSS)));
        assert!(!rm.rescan("nothing").unwrap());

        // An archive written again (Windows refuses to write a mapped file).
        if cfg!(windows) {
            std::fs::remove_dir_all(&dir).unwrap();
            return;
        }
        let hak = dir.join("test.hak");
        let write = |names: &[&str]| {
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            for n in names {
                w.add(ResRef::from_str(n).unwrap(), ResType::NSS, &b"x"[..]).unwrap();
            }
            std::fs::write(&hak, w.to_bytes().unwrap()).unwrap();
        };
        write(&["a"]);
        rm.add(priority::HAK, "hak", LayerClass::Erf, ErfContainer::open(&hak).unwrap());
        write(&["a", "b"]);
        assert!(!rm.contains(&key("b", ResType::NSS)));
        rm.rescan("hak").unwrap();
        assert!(rm.contains(&key("b", ResType::NSS)));
        std::fs::write(&hak, b"not an archive").unwrap();
        assert!(rm.rescan("hak").is_err());
        assert!(rm.contains(&key("b", ResType::NSS)), "kept what it had");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A resource's first bytes are its bytes' first, from an archive and a
    /// folder (read alone) and from other containers alike.
    #[test]
    fn a_resource_s_first_bytes() {
        let dir = mg_testkit::scratch_dir("mg-resman-start");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let hak = dir.join("x.hak");
        let mut w = mg_erf::ErfWriter::new(*b"HAK ");
        w.add(ResRef::from_str("long").unwrap(), ResType::MDL, &b"\0\0\0\0 and the rest"[..])
            .unwrap();
        w.add(ResRef::from_str("short").unwrap(), ResType::MDL, &b"ab"[..]).unwrap();
        std::fs::write(&hak, w.to_bytes().unwrap()).unwrap();
        let mut mem = MemContainer::new();
        mem.insert(key("mem", ResType::MDL), &b"newmodel m"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK, "hak", LayerClass::Erf, ErfContainer::open(&hak).unwrap());
        rm.add(priority::MODULE, "module", LayerClass::Erf, mem);
        let folder = dir.join("override");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("loose.mdl"), b"loose model, read in part").unwrap();
        std::fs::write(folder.join("empty.mdl"), b"").unwrap();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, DirContainer::open(&folder));
        let cases = [
            ("long", 12),
            ("long", 1000),
            ("short", 12),
            ("mem", 3),
            ("mem", 0),
            ("loose", 5),
            ("loose", 0),
            ("loose", usize::MAX),
            ("empty", 4),
        ];
        for (name, n) in cases {
            let k = key(name, ResType::MDL);
            let all = rm.get(&k).unwrap();
            assert_eq!(&rm.get_start(&k, n).unwrap()[..], &all[..n.min(all.len())], "{name} {n}");
        }
        assert!(rm.get_start(&key("none", ResType::MDL), 12).is_err());
        // A file gone from the folder since it was listed is an error.
        std::fs::remove_file(folder.join("loose.mdl")).unwrap();
        assert!(rm.get_start(&key("loose", ResType::MDL), 5).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn filenames() {
        assert_eq!(ResKey::from_filename("NW_Chicken.UTC"), Some(key("nw_chicken", ResType::UTC)));
        assert_eq!(ResKey::from_filename("a.b.2da"), Some(key("a.b", ResType::TWODA)));
        assert_eq!(ResKey::from_filename("readme"), None);
        assert_eq!(ResKey::from_filename("x.unknownext"), None);
        assert_eq!(ResKey::from_filename("waytoolongname_abcdef.utc"), None);
    }

    /// A name with bytes above 0x7F (`pi\xE8ce01`, as other tools make
    /// them) is the same resource written into a folder and read back,
    /// sixteen such bytes too.
    #[test]
    fn a_name_past_ascii_survives_a_folder() {
        let dir = Path::new("unpacked");
        let all: Vec<u8> = (0x80..=0xFF).collect();
        let names = all.chunks(16).chain([&b"pi\xE8ce01"[..], b"Se\xF1or"]);
        for bytes in names {
            let key = ResKey::new(ResRef::from_bytes(bytes).unwrap(), ResType::UTC);
            let file = key.path_in(dir).unwrap();
            let name = file.file_name().unwrap().to_str().unwrap();
            let back = ResKey::from_filename(name).unwrap();
            assert_eq!(back, key, "{name}");
            assert_eq!(back.resref.to_lowercase().as_bytes(), key.resref.to_lowercase().as_bytes());
            assert_eq!(ResKey::from_filename(&key.to_string()), Some(key));
        }
        assert_eq!(
            ResKey::from_filename("pi\u{e8}ce01.utc").unwrap().resref.as_bytes(),
            b"pi\xE8ce01"
        );
        // A character that is no byte: the name's UTF-8, as it was.
        let wide = ResKey::from_filename("z\u{142}oty.utc").unwrap();
        assert_eq!(wide.resref.as_bytes(), "z\u{142}oty".as_bytes());
    }

    #[test]
    fn changed_folders_and_archives_are_reloaded() {
        let dir = mg_testkit::scratch_dir("mg-resman-reload");
        let _ = std::fs::remove_dir_all(&dir);
        let folder = dir.join("override");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("a.2da"), "2DA V2.0\n").unwrap();
        let hak = dir.join("x.hak");
        let write_hak = |n: usize| {
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            for i in 0..n {
                w.add(ResRef::from_str(&format!("r{i}")).unwrap(), ResType::TWODA, b"x".to_vec())
                    .unwrap();
            }
            std::fs::write(&hak, w.to_bytes().unwrap()).unwrap();
        };
        write_hak(1);
        let mut rm = ResMan::new();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, DirContainer::open(&folder));
        rm.add(priority::HAK_USER, "hak:x", LayerClass::Erf, ErfContainer::open(&hak).unwrap());
        rm.add(priority::KEY, "mem", LayerClass::Key, MemContainer::new());
        assert!(rm.changed_layers(|_| true).is_empty());

        std::fs::write(folder.join("b.2da"), "2DA V2.0\n").unwrap();
        write_hak(2);
        let mut changed = rm.changed_layers(|_| true);
        changed.sort();
        assert_eq!(changed, ["hak:x", "override"]);
        assert!(!rm.contains(&ResKey::parse("b", ResType::TWODA).unwrap()));
        rm.reload_changed(|_| true).unwrap();
        assert!(rm.contains(&ResKey::parse("b", ResType::TWODA).unwrap()));
        assert!(rm.contains(&ResKey::parse("r1", ResType::TWODA).unwrap()));
        assert!(rm.changed_layers(|_| true).is_empty());
        std::fs::remove_file(folder.join("a.2da")).unwrap();
        assert_eq!(rm.changed_layers(|_| true), ["override"]);
        assert!(rm.changed_layers(|l| l.label != "override").is_empty());

        // A broken hak above two folders with the same label must not
        // stop either folder from reloading or clear its own change.
        let other = dir.join("other");
        std::fs::create_dir(&other).unwrap();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, DirContainer::open(&other));
        std::fs::write(other.join("c.2da"), b"2DA V2.0\n").unwrap();
        std::fs::write(&hak, b"broken").unwrap();
        let (changed, error) = rm.reload_changes(|_| true);
        assert!(error.is_some());
        assert_eq!(changed, ["override", "override"]);
        assert!(rm.contains(&ResKey::parse("c", ResType::TWODA).unwrap()));
        assert!(!rm.contains(&ResKey::parse("a", ResType::TWODA).unwrap()));
        assert_eq!(rm.changed_layers(|_| true), ["hak:x"]);
        write_hak(3);
        assert_eq!(rm.reload_changed(|_| true).unwrap(), ["hak:x"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dir_fingerprint_ignores_non_resources_and_matches_initial_scan() {
        let dir = mg_testkit::scratch_dir("mg-resman-fp-filter");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("foo.uti"), b"uti").unwrap();
        let c = DirContainer::open(&dir);
        let base = Container::initial_fingerprint(&c);
        assert_eq!(base, Container::fingerprint(&c));

        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join(".git/HEAD"), b"ref: main").unwrap();
        std::fs::write(dir.join("notes.readme.unknown"), b"ignore").unwrap();
        assert_eq!(Container::fingerprint(&c), base);

        std::fs::write(dir.join("bar.uti"), b"uti2").unwrap();
        assert_ne!(Container::fingerprint(&c), base);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// What `read` notes in a recording of its own.
    fn noted<T>(rm: &ResMan, read: impl Fn(&ResMan) -> T) -> Vec<Read> {
        let r = rm.record();
        read(rm);
        r.finish()
    }

    /// A layer of memory, `(label, priority, its resources)`.
    type TestLayer<'a> = (&'a str, u32, &'a [(&'a str, ResType, &'a str)]);

    fn stack(layers: &[TestLayer<'_>]) -> ResMan {
        let mut rm = ResMan::new();
        for (label, priority, files) in layers {
            let mut c = MemContainer::new();
            for (name, t, text) in *files {
                c.insert(key(name, *t), text.as_bytes().to_vec());
            }
            rm.add(*priority, *label, LayerClass::Erf, c);
        }
        rm
    }

    /// A resource looked for among some layers: noted as the copy found,
    /// told apart when that copy or a layer above it changes, not when one
    /// below does; one not found when any layer does.
    #[test]
    fn a_find_among_some_layers_is_noted() {
        let a = key("a", ResType::TWODA);
        let b = ("b", ResType::TWODA, "b");
        let made = |top: &[(&str, ResType, &str)], hak: &str, low: &[(&str, ResType, &str)]| {
            stack(&[
                ("module", priority::MODULE, &[("a", ResType::TWODA, "module")]),
                ("top", priority::TEMP, top),
                ("hak:x", priority::HAK, &[("a", ResType::TWODA, hak)]),
                ("base", priority::KEY, low),
            ])
        };
        let in_hak = |rm: &ResMan| rm.find_where(&a, |l| priority::is_hak(l.priority));
        let rm = made(&[], "hak", &[]);
        assert_eq!(in_hak(&rm), Some(1));
        assert_eq!(rm.find_where(&a, |l| !priority::is_hak(l.priority)), Some(2));
        let found = noted(&rm, in_hak);
        assert!(
            matches!(&found[..], [Read::Hit { layer, part: Part::Probe, .. }] if layer == "hak:x"),
            "{found:?}"
        );
        assert_eq!(noted(&made(&[], "hak", &[b]), in_hak), found, "a layer below");
        assert_ne!(noted(&made(&[], "other", &[]), in_hak), found, "the copy found");
        assert_ne!(noted(&made(&[b], "hak", &[]), in_hak), found, "a layer above");

        // None of those asked for has it, though the module does.
        let in_base = |rm: &ResMan| rm.find_where(&a, |l| l.priority == priority::KEY);
        assert_eq!(in_base(&rm), None);
        let missed = noted(&rm, in_base);
        assert!(matches!(&missed[..], [Read::Miss { key, .. }] if *key == a), "{missed:?}");
        let gained = made(&[], "hak", &[("a", ResType::TWODA, "base")]);
        assert_eq!(in_base(&gained), Some(3));
        assert_ne!(noted(&gained, in_base), missed);
        assert_ne!(noted(&made(&[], "hak", &[b]), in_base), missed, "a layer below");
    }

    /// The start of one layer's copy, and of one it has not.
    #[test]
    fn the_start_of_a_layers_copy_is_noted() {
        let a = key("a", ResType::MDL);
        let rm = stack(&[
            ("high", priority::HAK, &[("a", ResType::MDL, "high")]),
            ("low", priority::KEY, &[("a", ResType::MDL, "lower")]),
            ("none", priority::PATCH, &[]),
        ]);
        assert_eq!(&*rm.get_start_in(2, &a, 3).unwrap(), b"low");
        assert_eq!(&*rm.get_start_in(2, &a, 99).unwrap(), b"lower");
        let read = noted(&rm, |rm| rm.get_start_in(2, &a, 3).is_ok());
        assert!(
            matches!(&read[..], [Read::Hit { layer, part: Part::Start(3), .. }] if layer == "low"),
            "{read:?}"
        );
        for layer in [1, 99] {
            assert!(matches!(rm.get_start_in(layer, &a, 3), Err(ResError::NotFound(k)) if k == a));
            let read = noted(&rm, |rm| rm.get_start_in(layer, &a, 3).is_ok());
            assert!(
                matches!(&read[..], [Read::Listing { of: ListOf::Copies(k), .. }] if *k == a),
                "{read:?}"
            );
        }
    }

    /// The names of one layer, or of some, are noted as a listing, also
    /// where there is no such layer: one added later changes it.
    #[test]
    fn layers_names_are_listed_and_noted() {
        let files = [("a", ResType::NSS, "a"), ("b", ResType::NSS, "b")];
        let rm = stack(&[("hak:x", priority::HAK, &files[..1]), ("base", priority::KEY, &files)]);
        let sorted = |mut v: Vec<(usize, ResKey)>| {
            v.sort();
            v
        };
        let (a, b) = (key("a", ResType::NSS), key("b", ResType::NSS));
        assert_eq!(rm.keys_in(0).collect::<Vec<_>>(), [a]);
        assert_eq!(rm.keys_in(9).count(), 0);
        assert_eq!(sorted(rm.keys_where(|_| true).collect()), [(0, a), (1, a), (1, b)]);
        assert_eq!(sorted(rm.keys_where(|l| l.label == "base").collect()), [(1, a), (1, b)]);
        let one = noted(&rm, |rm| rm.keys_in(0).count());
        assert!(matches!(&one[..], [Read::Listing { of: ListOf::All, .. }]), "{one:?}");

        let mods = |rm: &ResMan| rm.keys_where(|l| l.label == "module").count();
        let none = noted(&rm, mods);
        assert!(matches!(&none[..], [Read::Listing { of: ListOf::All, .. }]), "{none:?}");
        let with = stack(&[
            ("hak:x", priority::HAK, &files[..1]),
            ("module", priority::MODULE, &files[1..]),
            ("base", priority::KEY, &files),
        ]);
        assert_eq!(mods(&with), 1);
        assert_ne!(noted(&with, mods), none);
    }

    /// What a layer can't read goes by where its resources start: an
    /// archive of the same names laid out otherwise is told apart though
    /// none is unreadable in either, and one that is, is named.
    #[test]
    fn what_a_layer_cannot_read_is_noted_by_the_archives_layout() {
        let dir = mg_testkit::scratch_dir("mg-resman-unreadable-noted");
        let path = dir.join("x.hak");
        let archive = |names: [&str; 2]| {
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            for (n, size) in names.into_iter().zip([4, 8]) {
                w.add(ResRef::from_str(n).unwrap(), ResType::TGA, vec![0; size]).unwrap();
            }
            std::fs::write(&path, w.to_bytes().unwrap()).unwrap();
            let mut rm = ResMan::new();
            rm.add(priority::HAK, "hak:x", LayerClass::Erf, ErfContainer::open(&path).unwrap());
            rm
        };
        let read = |rm: &ResMan| rm.unreadable_in(0).len();
        let first = noted(&archive(["a", "b"]), read);
        assert!(matches!(&first[..], [Read::Listing { of: ListOf::All, .. }]), "{first:?}");
        assert_ne!(noted(&archive(["b", "a"]), read), first);

        /// A layer that lists a resource the game can't read.
        #[derive(Debug)]
        struct Past(ResKey);
        impl Container for Past {
            fn contains(&self, key: &ResKey) -> bool {
                *key == self.0
            }
            fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
                Err(ResError::NotFound(*key))
            }
            fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
                Box::new(std::iter::once(self.0))
            }
            fn len(&self) -> usize {
                1
            }
            fn unreadable(&self) -> Vec<ResKey> {
                vec![self.0]
            }
        }
        let big = key("big", ResType::TGA);
        let mut rm = ResMan::new();
        rm.add(priority::HAK, "hak:big", LayerClass::Erf, Past(big));
        assert_eq!(rm.unreadable_in(0), [big]);
        assert!(rm.unreadable_in(1).is_empty());
        let reads = noted(&rm, read);
        assert!(
            matches!(
                &reads[..],
                [Read::Hit { key, part: Part::Probe, .. }, Read::Listing { of: ListOf::All, .. }]
                    if *key == big
            ),
            "{reads:?}"
        );
    }
}
