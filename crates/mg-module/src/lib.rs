//! The module workspace: a module's resources in memory, opened from and
//! saved to a `.mod`/`.nwm` archive or a module folder.
//!
//! Resources are raw bytes in their original order (new ones are appended),
//! so saving an untouched module reproduces its contents, and parsed views
//! (GFF trees, typed fields) are built on demand. Saving is atomic: the new
//! file is written next to the old one and renamed over it, after the old
//! one is kept as a single backup.

pub mod archive_file;
pub mod areas;
pub mod attach;
pub mod bake;
pub mod blueprints;
pub mod build;
pub mod claims;
pub mod dialog;
pub mod dialog_io;
pub mod doctor;
pub mod external_compiler;
pub mod factions;
pub mod folder;
pub mod game_data;
/// (Moved to mg-rules, below the module workspace, for the area's scene
/// without it: `mg_rules::grass`.)
pub use mg_rules::grass;
pub mod ground;
pub mod hak_edit;
pub mod hak_source;
pub mod haks;
pub mod instances;
pub mod journal;
pub mod lighting;
pub mod lights;
pub mod links;
pub mod locks;
pub mod merge;
pub mod minimap;
pub mod models;
pub mod nasher;
pub mod new;
pub mod nwnx;
pub mod nwsync;
pub mod nwsync_content;
pub mod outside;
pub mod palette;
pub mod palette_add;
pub mod palette_groups;
/// (Moved to mg-rules: `mg_rules::placement`.)
pub use mg_rules::placement;
pub mod project_file;
pub mod project_plugins;
pub mod query;
pub mod refs;
pub mod rename;
pub mod roundtrip;
pub mod row_uses;
pub mod script_set;
pub mod script_wizard;
pub mod search;
pub mod server_dir;
pub mod sounds;
pub mod stamp;
pub mod store_setup;
pub mod table_desc;
pub mod table_edit;
pub mod table_layers;
pub mod tags;
pub mod talk;
pub mod talk_range;
pub mod testing;
pub mod text;
pub mod tileset;
pub mod tlk_alloc;
pub mod transfer;
pub mod uuids;
pub mod var_desc;
pub mod vars;
pub mod verify;
mod verify_cache;
pub mod watch;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use indexmap::IndexMap;
use mg_core::{ResRef, ResType};
use mg_erf::{Description, Erf, ErfWriter};
use mg_gff::Gff;
use mg_resman::{MemContainer, ResKey};
use mg_schema::{ExoString, StructExt, ifo};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ModuleError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{path}: {message}")]
    Archive { path: PathBuf, message: String },
    #[error("the module has no module.ifo")]
    NoInfo,
    #[error("module.ifo: {0}")]
    BadInfo(String),
    #[error("{name}: {message}")]
    Source { name: String, message: String },
    #[error("changed on disk since Moonglow read them: {}", .0.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "))]
    ChangedOnDisk(Vec<PathBuf>),
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> ModuleError + '_ {
    move |source| ModuleError::Io { path: path.into(), source }
}

/// Where a module lives on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleLocation {
    /// A `.mod` (or `.nwm`) archive.
    Archive(PathBuf),
    /// A folder of loose resource files (EE's module directories).
    Folder(PathBuf),
    /// A nasher project (its root folder) and the target edited.
    Project { root: PathBuf, target: String },
}

impl ModuleLocation {
    pub fn path(&self) -> &Path {
        match self {
            ModuleLocation::Archive(p) | ModuleLocation::Folder(p) => p,
            ModuleLocation::Project { root, .. } => root,
        }
    }
}

/// A number no module's resource names have had as their
/// [`Module::names_revision`].
fn next_names_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// A module's resources.
#[derive(Debug, Clone)]
pub struct Module {
    pub location: Option<ModuleLocation>,
    /// Archive header data kept for archives (type tag and description).
    pub file_type: [u8; 4],
    pub description: Description,
    resources: IndexMap<ResKey, Arc<[u8]>>,
    /// A number no other set of resource names has had: another one each
    /// time a resource is added or removed ([`Module::names_revision`]).
    names_revision: u64,
    dirty: bool,
    /// The nasher project the module is kept in, when it is.
    pub project: Option<Box<nasher::Project>>,
    /// A module folder's files as last read or written, when it is one.
    pub folder: Option<Box<folder::FolderFiles>>,
    /// A module archive's resources as last read or written, when it is
    /// one: to find what changed in it outside Moonglow.
    pub archive: Option<Box<archive_file::ArchiveFile>>,
    /// The project's rules (`moonglow.toml`): none for a module kept in
    /// one file, or a folder or project without the file.
    pub project_file: project_file::ProjectFile,
    /// How many times the project's files were read ([`Module::project_reads`]).
    project_reads: u64,
}

impl Default for Module {
    fn default() -> Self {
        Module::new()
    }
}

/// [`Module::area_list_settled`]'s two `module.ifo`s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledAreaList {
    /// The module's own, with the areas added: what the module holds now.
    pub module: Arc<[u8]>,
    /// The one its file stands for, with the areas added: what a save
    /// compares with.
    pub read: Arc<[u8]>,
}

/// Whether resource `key` is another in module `b` than in `a` (or in one
/// alone). A module made from another (a copy that work is staged on)
/// shares what it did not set again, and what is shared is the same
/// without its bytes being read: finding the three scripts a rename
/// changed does not read a module of 600 MB twice.
pub fn resource_differs(a: &Module, b: &Module, key: &ResKey) -> bool {
    match (a.shared(key), b.shared(key)) {
        (Some(a), Some(b)) => !Arc::ptr_eq(a, b) && a != b,
        (None, None) => false,
        _ => true,
    }
}

impl Module {
    /// An empty, unsaved module.
    pub fn new() -> Module {
        Module {
            location: None,
            file_type: *b"MOD ",
            description: Description::default(),
            resources: IndexMap::new(),
            names_revision: next_names_revision(),
            dirty: false,
            project: None,
            folder: None,
            archive: None,
            project_file: project_file::ProjectFile::default(),
            project_reads: 0,
        }
    }

    /// Reads the project file again if it changed (made, edited or
    /// deleted) since it was read: whether it did.
    pub fn reread_project_file(&mut self) -> bool {
        let Some(place) = self.location.as_ref().and_then(project_file::ProjectFile::place_of)
        else {
            let had = self.project_file.path.is_some();
            self.project_file = project_file::ProjectFile::default();
            self.project_reads += u64::from(had);
            return had;
        };
        let here = self.project_file.place() == Some(&place);
        if here && !self.project_file.changed() {
            return false;
        }
        self.project_file = project_file::ProjectFile::read_at(&place);
        self.project_reads += 1;
        true
    }

    /// The project's rules as read again from outside the module (a
    /// plugin's settings written): counted as [`Module::reread_project_file`]'s.
    pub fn reread_project_file_as(&mut self, project_file: project_file::ProjectFile) {
        self.project_file = project_file;
        self.project_reads += 1;
    }

    /// A number that moves whenever the project's files are read again
    /// (claims taken or released, the rules changed), for views that cache
    /// what they say (M4's U29 review: who may edit an area).
    pub fn project_reads(&self) -> u64 {
        self.project_reads
    }

    /// Opens a module archive, folder, or nasher project (its folder or its
    /// `nasher.cfg`).
    pub fn open(path: &Path) -> Result<Module, ModuleError> {
        if path.is_dir() {
            return if nasher::Package::is_package(path) {
                Self::open_project(path, None)
            } else {
                Self::open_folder(path)
            };
        }
        if path.file_name().is_some_and(|n| n == "nasher.cfg")
            && let Some(root) = path.parent()
        {
            return Self::open_project(root, None);
        }
        left_writing(&sibling(path, WRITING));
        left_writing(&sibling(&sibling(path, ".bak"), WRITING));
        let data = std::fs::read(path).map_err(io(path))?;
        let erf = Erf::read(&data)
            .map_err(|e| ModuleError::Archive { path: path.into(), message: e.to_string() })?;
        let mut m = Module::new();
        m.file_type = erf.file_type;
        m.description = erf.description.clone();
        for e in &erf.entries {
            let key = ResKey::new(e.resref, e.restype);
            // Some shipped archives list a name twice; lookups use the first.
            if m.resources.contains_key(&key) {
                continue;
            }
            let bytes = erf.data(e).map_err(|err| ModuleError::Archive {
                path: path.into(),
                message: err.to_string(),
            })?;
            m.resources.insert(key, Arc::from(bytes.as_ref()));
        }
        m.location = Some(ModuleLocation::Archive(path.into()));
        m.archive = Some(Box::new(archive_file::ArchiveFile::new(path, m.resources.iter())));
        // (Its own project file beside it, `NAME.moonglow.toml`, if any.)
        m.reread_project_file();
        Ok(m)
    }

    /// Opens a nasher project, editing `target` (by default the target that
    /// packs a module). The project's warnings are in
    /// `module.project.warnings`.
    pub fn open_project(root: &Path, target: Option<&str>) -> Result<Module, ModuleError> {
        let (project, resources) = nasher::Project::open(root, target)?;
        let mut m = Module::new();
        m.resources = resources;
        m.names_revision = next_names_revision();
        m.location =
            Some(ModuleLocation::Project { root: root.into(), target: project.target.clone() });
        m.project = Some(Box::new(project));
        m.reread_project_file();
        Ok(m)
    }

    fn open_folder(path: &Path) -> Result<Module, ModuleError> {
        let mut m = Module::new();
        let mut files: Vec<PathBuf> =
            std::fs::read_dir(path).map_err(io(path))?.flatten().map(|e| e.path()).collect();
        files.sort();
        // Two files of one resource (`x.UTI` as Aurora names a new one,
        // `x.uti` as Moonglow does): the one changed last is the resource.
        let mut changed = std::collections::HashMap::<ResKey, (SystemTime, String)>::new();
        let mut read = folder::FolderFiles::new(path);
        let mut twice: Vec<(ResKey, Vec<String>)> = Vec::new();
        for f in files.iter().filter(|f| f.is_file()) {
            let Some(name) = f.file_name().and_then(|n| n.to_str()) else { continue };
            let Some(key) = folder_key(name) else {
                // (A crash's half-written file goes, once it is old.)
                left_writing(f);
                continue; // not a resource (notes, editor files, ...)
            };
            let at = f.metadata().and_then(|d| d.modified()).unwrap_or(std::time::UNIX_EPOCH);
            if let Some((_, other)) = changed.get(&key) {
                match twice.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, names)) => names.push(name.to_string()),
                    None => twice.push((key, vec![other.clone(), name.to_string()])),
                }
            }
            let bytes: Arc<[u8]> = Arc::from(std::fs::read(f).map_err(io(f))?);
            if changed.get(&key).is_none_or(|(had, _)| at > *had) {
                if let Some(old) = m.resources.insert(key, bytes.clone()) {
                    read.others.insert(read.path(&key).unwrap().to_path_buf(), old);
                }
                read.note(key, f.clone(), bytes);
                changed.insert(key, (at, name.to_string()));
            } else {
                read.others.insert(f.clone(), bytes);
            }
        }
        for (key, names) in twice {
            let taken = changed.get(&key).map(|(_, n)| n.clone()).unwrap_or_default();
            read.warnings.push(format!(
                "{key} is in the folder as {}: {taken}, changed last, is the one read, and at \
                 the next save it alone is left, as {key}",
                names.join(" and "),
            ));
        }
        m.folder = Some(Box::new(read));
        m.location = Some(ModuleLocation::Folder(path.into()));
        m.reread_project_file();
        Ok(m)
    }

    /// Takes another module's resources (a recovered copy's, say), keeping
    /// this one's location and project.
    pub fn adopt_resources(&mut self, other: Module) {
        self.resources = other.resources;
        self.names_revision = next_names_revision();
        self.dirty = true;
    }

    /// Whether anything changed since opening or the last save.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn len(&self) -> usize {
        self.resources.len()
    }

    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }

    /// Resource names in module order.
    pub fn keys(&self) -> impl Iterator<Item = &ResKey> {
        self.resources.keys()
    }

    /// Resource names of one type, in module order.
    pub fn keys_of(&self, restype: ResType) -> impl Iterator<Item = &ResKey> {
        self.resources.keys().filter(move |k| k.restype == restype)
    }

    pub fn get(&self, key: &ResKey) -> Option<&[u8]> {
        self.resources.get(key).map(|d| &d[..])
    }

    pub fn contains(&self, key: &ResKey) -> bool {
        self.resources.contains_key(key)
    }

    /// A number that stands for the resources' names as the module holds
    /// them: the same until a resource is added or removed (not when one
    /// is set again), and one no other module or earlier state has had,
    /// so a cache of what the names decide can tell it is stale.
    pub fn names_revision(&self) -> u64 {
        self.names_revision
    }

    /// A resource's bytes as the module holds them: another `Arc` once
    /// the resource is set again, so a cache can tell what changed.
    pub fn shared(&self, key: &ResKey) -> Option<&Arc<[u8]>> {
        self.resources.get(key)
    }

    /// Adds or replaces a resource (a replaced resource keeps its position).
    pub fn set(&mut self, key: ResKey, data: impl Into<Arc<[u8]>>) {
        if self.resources.insert(key, data.into()).is_none() {
            self.names_revision = next_names_revision();
        }
        self.dirty = true;
    }

    pub fn remove(&mut self, key: &ResKey) -> Option<Arc<[u8]>> {
        let removed = self.resources.shift_remove(key);
        if removed.is_some() {
            self.names_revision = next_names_revision();
        }
        self.dirty |= removed.is_some();
        removed
    }

    /// A GFF resource, parsed.
    pub fn gff(&self, key: &ResKey) -> Option<Result<Gff, mg_gff::ReadError>> {
        self.get(key).map(Gff::read)
    }

    /// Stores a GFF resource.
    pub fn set_gff(&mut self, key: ResKey, gff: &Gff) -> Result<(), mg_gff::WriteError> {
        self.set(key, gff.to_bytes()?);
        Ok(())
    }

    /// `module.ifo`'s key.
    pub fn info_key() -> ResKey {
        ResKey::new(ResRef::from_str("module").expect("valid"), ResType::IFO)
    }

    /// `module.ifo`, parsed.
    pub fn info(&self) -> Result<Gff, ModuleError> {
        self.gff(&Self::info_key())
            .ok_or(ModuleError::NoInfo)?
            .map_err(|e| ModuleError::BadInfo(e.to_string()))
    }

    pub fn set_info(&mut self, info: &Gff) -> Result<(), ModuleError> {
        self.set_gff(Self::info_key(), info).map_err(|e| ModuleError::BadInfo(e.to_string()))
    }

    /// Moves where players start: an area, a point in it and the way they
    /// face (radians, counter-clockwise from east), as Test From Here uses.
    pub fn set_start(
        &mut self,
        area: ResRef,
        at: [f32; 3],
        facing: f32,
    ) -> Result<(), ModuleError> {
        let mut info = self.info()?;
        info.root.write(&ifo::MOD_ENTRY_AREA, area);
        info.root.write(&ifo::MOD_ENTRY_X, at[0]);
        info.root.write(&ifo::MOD_ENTRY_Y, at[1]);
        info.root.write(&ifo::MOD_ENTRY_Z, at[2]);
        info.root.write(&ifo::MOD_ENTRY_DIR_X, facing.cos());
        info.root.write(&ifo::MOD_ENTRY_DIR_Y, facing.sin());
        self.set_info(&info)
    }

    /// The module's areas, in `Mod_Area_list` order.
    pub fn areas(&self) -> Result<Vec<ResRef>, ModuleError> {
        Ok(areas_of(&self.info()?.root))
    }

    /// The module's haks, highest priority first: `Mod_HakList`, or the
    /// single pre-1.69 `Mod_Hak` field when there is no list.
    pub fn haks(&self) -> Result<Vec<String>, ModuleError> {
        Ok(haks_of(&self.info()?.root))
    }

    /// The custom talk table's name (without `.tlk`), if any.
    pub fn custom_tlk(&self) -> Result<Option<String>, ModuleError> {
        let info = self.info()?;
        // (Its bytes are its file's name's, as a hak's.)
        let name = mg_resman::file_name_text(info.root.read(&ifo::MOD_CUSTOM_TLK).as_bytes());
        Ok(Some(name).filter(|n| !n.is_empty()))
    }

    /// Puts the module over a game's resources as the game has them: its
    /// haks (the user's, else the install's), then the module itself.
    /// The haks found nowhere, and what went wrong opening the others, if
    /// anything did: the module is put over what there is either way.
    /// ([`Module::stack`], which says what became of its NWSync content
    /// too.)
    pub fn stack_onto(
        &self,
        resman: &mut mg_resman::ResMan,
        install: &mg_resman::GameInstall,
    ) -> (Vec<String>, Option<mg_resman::ResError>) {
        let s = self.stack(resman, install);
        (s.missing, s.wrong)
    }

    /// [`Module::stack_onto`], with the content of the NWSync server the
    /// project names (`[nwsync] source`) over the haks, as the game has
    /// it ([`nwsync_content`]): a hak not on disk that it holds is not
    /// missing.
    pub fn stack(
        &self,
        resman: &mut mg_resman::ResMan,
        install: &mg_resman::GameInstall,
    ) -> Stacked {
        let haks = self.haks().unwrap_or_default();
        let (mut missing, wrong) = resman.mount_haks(install, &haks);
        let nwsync = (self.project_file.nwsync_settings())
            .map(|s| self.mount_nwsync(resman, install, &s, &mut missing));
        // The walkmesh bake's rows the haks' table lacks yet, drawn as the
        // project's build will add them (`bake::PENDING_LABEL`).
        let rows = self.project_file.baked_rows().ok();
        crate::bake::layer_pending(resman, mg_core::Codepage::default(), rows.as_ref());
        resman.add(
            mg_resman::priority::MODULE,
            mg_resman::MODULE_LABEL,
            mg_resman::LayerClass::Erf,
            self.container(),
        );
        Stacked { missing, wrong, nwsync }
    }

    /// Whether this layer still holds all the same resources. A direct
    /// resource replacement can leave both the names and Undo unchanged.
    pub fn matches_container(&self, layer: &MemContainer) -> bool {
        use mg_resman::Container;
        layer.len() == self.len()
            && self
                .resources
                .iter()
                .all(|(key, bytes)| layer.shared(key).is_some_and(|old| Arc::ptr_eq(old, bytes)))
    }

    /// A snapshot of the resources as a resman container (cheap: the data
    /// is shared).
    pub fn container(&self) -> MemContainer {
        let mut c = MemContainer::new();
        for (k, v) in &self.resources {
            c.insert(*k, v.clone());
        }
        c
    }

    /// Saves to where the module was opened from.
    pub fn save(&mut self) -> Result<(), ModuleError> {
        let location = self.location.clone().ok_or_else(|| ModuleError::Io {
            path: PathBuf::new(),
            source: std::io::Error::other("the module has never been saved; use save_as"),
        })?;
        self.save_as(&location)
    }

    /// Saves to an archive, folder or nasher project and makes it the
    /// module's location. Saving into a project the module isn't in makes
    /// one there (or adds the module to a project without one).
    pub fn save_as(&mut self, location: &ModuleLocation) -> Result<(), ModuleError> {
        let mut folder = None;
        let mut archive = None;
        match location {
            ModuleLocation::Archive(path) => {
                // The file it was read from, changed outside since in a way
                // not yet taken (or kept as Moonglow has it): not written
                // over, as a folder's file isn't.
                if let Some(a) = self.archive.as_ref().filter(|a| a.path() == path.as_path())
                    && a.changed_outside()
                {
                    return Err(ModuleError::ChangedOnDisk(vec![path.clone()]));
                }
                self.write_archive(path)?;
                archive =
                    Some(Box::new(archive_file::ArchiveFile::new(path, self.resources.iter())));
            }
            ModuleLocation::Folder(path) => folder = Some(Box::new(self.write_folder(path)?)),
            ModuleLocation::Project { root, target } => {
                let same = self
                    .project
                    .as_ref()
                    .is_some_and(|p| p.root() == root.as_path() && &p.target == target);
                let mut made = None;
                // (A `nasher.cfg` this save writes, to take away again if
                // the save fails.)
                let cfg = nasher::Package::config_path(root);
                let cfg_made = !same && !cfg.exists();
                if !same {
                    let file = format!("{}.mod", self.project_file_stem(root));
                    // (The kinds of file it keeps other than scripts and
                    // GFF, for its sources to take them in.)
                    let mut kinds: Vec<String> = self
                        .keys()
                        .filter(|k| {
                            !nasher::is_json_type(k.restype)
                                && !matches!(k.restype, ResType::NSS | ResType::NCS | ResType::NDB)
                        })
                        .filter_map(|k| k.restype.extension().map(str::to_string))
                        .collect();
                    // A project keeps scripts as source, and compiles them
                    // when it packs; a compiled script without its source
                    // is kept as it is, its sources taking `.ncs` files in
                    // (nasher packs them so; its unpack loses them).
                    let orphans: Vec<String> = self
                        .keys_of(ResType::NCS)
                        .filter(|k| !self.contains(&ResKey::new(k.resref, ResType::NSS)))
                        .map(|k| k.to_string())
                        .collect();
                    if !orphans.is_empty() {
                        kinds.push("ncs".into());
                    }
                    kinds.sort();
                    kinds.dedup();
                    let mut project = nasher::Project::create(root, &file, &kinds)?;
                    if !orphans.is_empty() {
                        project.warnings.push(format!(
                            "compiled scripts without their source are kept in the project as \
                             they are (its include takes .ncs files in, and nasher packs them): \
                             {}",
                            orphans.join(", ")
                        ));
                    }
                    made = Some(Box::new(project));
                }
                // A project made here is the module's only once the save
                // into it succeeded: after one that failed the module is
                // where it was, and its next Save goes there.
                let project = match made.as_mut() {
                    Some(made) => made,
                    None => self.project.as_mut().expect("the module's own project"),
                };
                if let Err(e) = project.save(&self.resources) {
                    // (Left there, the folder passed for a project with no
                    // module or half of one: a builder's own stays.)
                    if cfg_made {
                        let _ = std::fs::remove_file(&cfg);
                    }
                    return Err(e);
                }
                let location =
                    ModuleLocation::Project { root: root.clone(), target: project.target.clone() };
                if made.is_some() {
                    self.project = made;
                }
                self.location = Some(location);
                self.folder = None;
                self.archive = None;
                self.dirty = false;
                self.reread_project_file();
                return Ok(());
            }
        }
        self.project = None;
        self.folder = folder;
        self.archive = archive;
        self.location = Some(location.clone());
        self.dirty = false;
        self.reread_project_file();
        Ok(())
    }

    /// The name a new project's module file takes: the module's archive or
    /// folder name, else the project folder's.
    fn project_file_stem(&self, root: &Path) -> String {
        self.location
            .as_ref()
            .and_then(|l| l.path().file_stem())
            .or_else(|| root.file_name())
            .map_or_else(|| "module".into(), |s| s.to_string_lossy().to_string())
    }

    /// For a module in a nasher project, its target's file and contents as
    /// nasher packs them (filters and module name applied).
    pub fn target_archive(&self) -> Result<Option<(PathBuf, Vec<u8>)>, ModuleError> {
        let packed = self.target_archive_from(None)?;
        Ok(packed.map(|(path, bytes, _)| (path, bytes)))
    }

    /// [`Module::target_archive`], the models kept as text compiled on the
    /// way in where the project file asks (`[pack] compile_models`): each
    /// against its supermodel among the module's files, else from `lookup`
    /// (its haks, the game), as [`models::compile_models`] compiles them;
    /// one that can't be goes in as the text it is. With what became of
    /// each (none where the project file doesn't ask).
    #[allow(clippy::type_complexity)]
    pub fn target_archive_with(
        &self,
        lookup: &(dyn Fn(&str, ResType) -> Option<Vec<u8>> + Sync),
    ) -> Result<Option<(PathBuf, Vec<u8>, Vec<models::Compiled>)>, ModuleError> {
        let compile = self.project_file.pack.compile_models.then_some(lookup);
        self.target_archive_from(compile)
    }

    #[allow(clippy::type_complexity)]
    fn target_archive_from(
        &self,
        compile: Option<&(dyn Fn(&str, ResType) -> Option<Vec<u8>> + Sync)>,
    ) -> Result<Option<(PathBuf, Vec<u8>, Vec<models::Compiled>)>, ModuleError> {
        let Some(project) = &self.project else { return Ok(None) };
        let mut w = ErfWriter::new(self.file_type);
        w.description = self.description.clone();
        let (year, day) = build_date();
        w.build_year = year;
        w.build_day = day;
        let mut packed = project.packed(&self.resources)?;
        let mut compiled = Vec::new();
        if let Some(lookup) = compile {
            let files: Vec<(ResKey, &[u8])> = (packed.iter())
                .filter(|(k, _)| matches!(k.restype, ResType::MDL | ResType::MTR))
                .map(|(k, v)| (*k, &v[..]))
                .collect();
            compiled = models::compile_models(&files, lookup);
            for c in &compiled {
                if let Ok((binary, _)) = &c.result {
                    packed.insert(c.model, binary.clone().into());
                }
            }
        }
        for (k, v) in &packed {
            w.add(k.resref, k.restype, &v[..]).map_err(|e| ModuleError::Archive {
                path: project.target_path(),
                message: e.to_string(),
            })?;
        }
        let bytes = w.to_bytes().map_err(|e| ModuleError::Archive {
            path: project.target_path(),
            message: e.to_string(),
        })?;
        Ok(Some((project.target_path(), bytes, compiled)))
    }

    /// The module as archive bytes. The build date is today's (or
    /// `SOURCE_DATE_EPOCH`'s, for reproducible builds).
    pub fn to_archive_bytes(&self) -> Result<Vec<u8>, ModuleError> {
        self.archive_writer()?
            .to_bytes()
            .map_err(|e| ModuleError::Archive { path: PathBuf::new(), message: e.to_string() })
    }

    /// The module as an archive to write, its resources borrowed.
    fn archive_writer(&self) -> Result<ErfWriter<'_>, ModuleError> {
        let mut w = ErfWriter::new(self.file_type);
        w.description = self.description.clone();
        let (year, day) = build_date();
        w.build_year = year;
        w.build_day = day;
        for (k, v) in &self.resources {
            w.add(k.resref, k.restype, &v[..]).map_err(|e| ModuleError::Archive {
                path: PathBuf::new(),
                message: e.to_string(),
            })?;
        }
        Ok(w)
    }

    /// Writes the archive beside `path`, flushed to the disk, keeps what
    /// was at `path` as `<name>.bak`, then puts the new one in its place:
    /// at no moment is there no module at `path`. The archive is written
    /// as it is made (not built whole in memory first), and the backup is
    /// a second name for the old file where the file system has them (not
    /// a copy of it: a large module's save copied a gigabyte).
    fn write_archive(&self, path: &Path) -> Result<(), ModuleError> {
        let writer = self.archive_writer()?;
        // (What the archive's own making refuses, apart from the disk's
        // errors.)
        let mut refused = None;
        let written = replace(path, true, true, None, |out| {
            writer.write_to(out).map_err(|e| {
                refused = Some(e.to_string());
                std::io::Error::other("the archive could not be made")
            })
        });
        match (written, refused) {
            (Ok(()), _) => Ok(()),
            (Err(_), Some(message)) => Err(ModuleError::Archive { path: path.into(), message }),
            (Err(e), None) => Err(io(path)(e)),
        }
    }

    /// Writes the module into a folder, a file a resource: those that
    /// differ are written, and the files of resources no longer in the
    /// module removed (anything that is not a resource is left alone).
    ///
    /// In the folder the module was read from, what changed there since
    /// (a script saved by another editor, a file copied in) is not
    /// written over: a file changed outside whose resource is as it was
    /// read is left for [`Module::outside`] to take, and a new file is
    /// left. Nothing is written if a file to replace or delete changed
    /// outside and the module changed its resource too: the error lists
    /// those files. Returns the files as they now are.
    fn write_folder(&self, dir: &Path) -> Result<folder::FolderFiles, ModuleError> {
        std::fs::create_dir_all(dir).map_err(io(dir))?;
        let known = self.folder.as_deref().filter(|f| f.dir() == dir);
        let named: Vec<_> = std::fs::read_dir(dir)
            .map_err(io(dir))?
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|name| folder_key(&name).map(|key| (name, key)))
            .collect();
        // What can't be done without losing something, and what is left
        // as it is on disk.
        let mut conflicts: Vec<PathBuf> = Vec::new();
        let mut left: std::collections::HashSet<ResKey> = std::collections::HashSet::new();
        // Whether a resource's file (under its own name) is already the
        // module's, where it was read here: not read again to be written.
        let mut on_disk: std::collections::HashMap<ResKey, bool> = Default::default();
        let now_time = std::time::SystemTime::now();
        let mut reuse_stamps: std::collections::HashMap<ResKey, outside::Stamp> =
            Default::default();
        if let Some(known) = known {
            for (k, v) in &self.resources {
                match (known.as_read(k), known.path(k)) {
                    (Some(read), Some(path)) => {
                        // A resource as it was read, in its own file whose
                        // time and size are as they were: not read again.
                        // (One the module changed is compared byte by byte:
                        // an outside edit of the same size that kept the
                        // file's time is a conflict, not written over.)
                        let unchanged = known.as_read_arc(k).is_some_and(|r| Arc::ptr_eq(r, v))
                            || read == &v[..];
                        if unchanged
                            && k.path_in(dir).is_ok_and(|own| own == path)
                            && let Some(st) = known.settled_stamp_matches(path)
                        {
                            on_disk.insert(*k, true);
                            reuse_stamps.insert(*k, st);
                            continue;
                        }
                        let now = disk(path)?;
                        if k.path_in(dir).is_ok_and(|own| own == path) {
                            on_disk.insert(*k, now.as_deref() == Some(&v[..]));
                        }
                        if now.as_deref() == Some(read) || now.as_deref() == Some(&v[..]) {
                        } else if v[..] == read[..] {
                            left.insert(*k);
                        } else {
                            conflicts.push(path.to_path_buf());
                        }
                    }
                    _ => {
                        // (New in the module: a file of its name put there
                        // meanwhile is not written over.)
                        let own = k.path_in(dir).map_err(io(dir))?;
                        let now = disk(&own)?;
                        on_disk.insert(*k, now.as_deref() == Some(&v[..]));
                        if now.is_some_and(|now| now[..] != v[..]) {
                            conflicts.push(own);
                        }
                    }
                }
            }
        }
        // Resource files no longer in the module: removed, but for one
        // that is new to the folder (left), or changed since it was read.
        let mut remove = Vec::new();
        // (In a folder that isn't the module's, such files are another's:
        // not deleted, and the module is not saved in among them.)
        let mut foreign = Vec::new();
        let mut files = folder::FolderFiles::new(dir);
        for (name, key) in &named {
            if let Some(bytes) = self.resources.get(key) {
                // The check above covered the file read, or the new resource's
                // own name. A save may also replace or remove another spelling.
                let Some(known) = known else { continue };
                if known.path(key).map_or_else(
                    || *name == key.to_string(),
                    |p| p.file_name() == Some(name.as_ref()),
                ) {
                    continue;
                }
                let path = dir.join(name);
                if left.contains(key) {
                    if let Some(read) = known.others.get(&path) {
                        files.others.insert(path, read.clone());
                    }
                    continue;
                }
                let now = disk(&path)?;
                if now.as_deref() != Some(bytes)
                    && now.as_deref() != known.others.get(&path).map(AsRef::as_ref)
                {
                    conflicts.push(path);
                }
                continue;
            }
            let path = dir.join(name);
            match known {
                None => foreign.push(name.as_str()),
                Some(known) if !known.knows(key) => {}
                Some(known) => {
                    // Deleting a resource removes every spelling. Each
                    // must match its own bytes, even if another was newer.
                    let read = if known.path(key) == Some(&path) {
                        known.as_read(key)
                    } else {
                        known.others.get(&path).map(AsRef::as_ref)
                    };
                    if disk(&path)?.as_deref() == read {
                        remove.push(path);
                    } else {
                        conflicts.push(path);
                    }
                }
            }
        }
        if !foreign.is_empty() {
            foreign.sort();
            let message = format!(
                "the folder holds resources that are not the module's ({}): save into an empty \
                 folder, or one of the module's own",
                foreign.join(", ")
            );
            return Err(ModuleError::Archive { path: dir.to_path_buf(), message });
        }
        if !conflicts.is_empty() {
            conflicts.sort();
            conflicts.dedup();
            return Err(ModuleError::ChangedOnDisk(conflicts));
        }
        // A resource's file under another spelling (`x.UTI`, as Aurora
        // names a new one) takes the module's own (`x.uti`), so that a
        // resource is one file; where both are there (a folder that sets
        // capitals apart), the other spelling goes.
        let names: std::collections::HashSet<&str> =
            named.iter().map(|(n, _)| n.as_str()).collect();
        for (name, key) in &named {
            let own = key.to_string();
            if *name == own || left.contains(key) || !self.resources.contains_key(key) {
                continue;
            }
            let (from, to) = (dir.join(name), dir.join(&own));
            if names.contains(own.as_str()) {
                // Keep the chosen file until its replacement has been written.
                remove.push(from);
            } else {
                std::fs::rename(&from, &to).map_err(io(&from))?;
            }
        }
        for (k, v) in &self.resources {
            if left.contains(k) {
                // (As it was read: still to be taken.)
                if let Some((known, path)) =
                    known.and_then(|f| Some((f.as_read_arc(k)?, f.path(k)?)))
                {
                    files.note_as(*k, path.to_path_buf(), known.clone());
                }
                continue;
            }
            let p = k.path_in(dir).map_err(io(dir))?;
            // (A file found the module's above is so still: only another
            // name's file was renamed or removed since.)
            let same = match on_disk.get(k) {
                Some(&same) => same,
                None => disk(&p)?.as_deref() == Some(&v[..]),
            };
            if !same {
                write_replacing_one_of_many(&p, &v[..]).map_err(io(&p))?;
                files.note(*k, p, v.clone());
            } else if let Some(st) = reuse_stamps.remove(k) {
                files.note_stamped(*k, p, v.clone(), Some(st), now_time);
            } else {
                files.note(*k, p, v.clone());
            }
        }
        for path in remove {
            std::fs::remove_file(&path).map_err(io(&path))?;
        }
        Ok(files)
    }

    /// Writes the resources `keys` (what is made from the module's others:
    /// scripts compiled after their source was read again) into the
    /// module's folder at once, each its own file, and counts them as
    /// read there: a module that had no unsaved changes has none after. A
    /// file changed outside since it was read, or new to the folder, is
    /// left for [`Module::outside`]. Nothing for a nasher project (a
    /// compiled script with its source is build output) or an archive.
    /// Returns the files written.
    pub fn write_made(&mut self, keys: &[ResKey]) -> Result<Vec<PathBuf>, ModuleError> {
        let mut written = Vec::new();
        let Some(folder) = self.folder.as_deref_mut().filter(|_| self.project.is_none()) else {
            return Ok(written);
        };
        let dir = folder.dir().to_path_buf();
        for key in keys {
            let Some(bytes) = self.resources.get(key) else { continue };
            let path = match folder.path(key) {
                Some(p) => p.to_path_buf(),
                None => key.path_in(&dir).map_err(io(&dir))?,
            };
            let now = disk(&path)?;
            if now.as_deref() == Some(&bytes[..]) {
                folder.note(*key, path, bytes.clone());
                continue;
            }
            if now.is_some() && now.as_deref() != folder.as_read(key) {
                continue;
            }
            write_replacing(&path, bytes).map_err(io(&path))?;
            folder.note(*key, path.clone(), bytes.clone());
            written.push(path);
        }
        Ok(written)
    }

    /// The files of the module's folder or nasher project changed, added
    /// or deleted outside Moonglow since they were read or written (or the
    /// resources of its archive, since it was), and what could not be read
    /// of them. `None`: the module was never saved.
    pub fn outside(&mut self) -> Option<(Vec<nasher::Outside>, Vec<String>)> {
        let found = self.outside_scan()?.run();
        Some(self.outside_found(found))
    }

    /// What is known of the module's files, for [`Module::outside`]'s
    /// looking to be done on another thread ([`outside::OutsideScan::run`],
    /// then [`Module::outside_found`]). `None`: never saved.
    pub fn outside_scan(&self) -> Option<outside::OutsideScan> {
        match (&self.project, &self.folder) {
            (Some(project), _) => Some(project.outside_scan()),
            (None, Some(folder)) => Some(folder.outside_scan()),
            (None, None) => self.archive.as_ref().map(|a| a.outside_scan()),
        }
    }

    /// [`Module::outside_scan`] of these files alone (those the system said
    /// changed, added or removed: what a watch of the folder heard), so
    /// that only they are looked at and no folder is walked for new ones.
    /// Files only: a folder named is not looked into (where one was made,
    /// moved or removed whole, [`Module::outside_scan`] looks at all; a
    /// watch tells it so, as the window's does). (Nothing is looked at on
    /// disk here: a pull's thousands of files named were 3 ms of the
    /// window's frame when each was asked whether it was a folder.)
    pub fn outside_scan_of(&self, paths: &[PathBuf]) -> Option<outside::OutsideScan> {
        match (&self.project, &self.folder) {
            (Some(project), _) => Some(project.outside_scan_of(paths)),
            (None, Some(folder)) => Some(folder.outside_scan_of(paths)),
            // (An archive is one file, read whole.)
            (None, None) => self.outside_scan(),
        }
    }

    /// Takes what [`outside::OutsideScan::run`] found: the files changed
    /// outside that still are (not those Moonglow saved or took since it
    /// looked: the next look finds them again if they still differ), and
    /// what could not be read. (Nothing, from a look at another kind of
    /// module.)
    pub fn outside_found(
        &mut self,
        found: outside::OutsideFound,
    ) -> (Vec<nasher::Outside>, Vec<String>) {
        match (&mut self.project, &mut self.folder, &mut self.archive) {
            (Some(project), ..) => project.outside_found(found),
            (None, Some(folder), _) => folder.outside_found(found),
            (None, None, Some(archive)) => archive.outside_found(found),
            (None, None, None) => (Vec::new(), Vec::new()),
        }
    }

    /// A nasher project's area list settled again after its files changed
    /// outside Moonglow (areas a pull added that `module.ifo` doesn't list
    /// yet are listed after the others, as when the project is opened,
    /// unless its `removeUnusedAreas` is off): its `module.ifo` as it is
    /// now with them, for the workspace to take, and the one its file
    /// stands for with them, which counts as read from now on (the list's
    /// change is written only with other changes to `module.ifo`). The two
    /// differ where `module.ifo` has changes not yet saved, which a save
    /// must still write: they were lost when the module's own counted as
    /// read. `None` where nothing changed. The module itself is left as
    /// it is.
    pub fn area_list_settled(&mut self) -> Option<SettledAreaList> {
        let project = self.project.as_mut()?;
        let info = Module::info_key();
        let mut these: nasher::Resources = (self.resources.iter())
            .filter(|(k, _)| k.restype == ResType::ARE || **k == info)
            .map(|(k, v)| (*k, v.clone()))
            .collect();
        let module = project.area_list_of(&these, true)?;
        // What the file stands for, where the module has moved on from it.
        let unsaved = project.as_read(&info).filter(|r| *r != &these[&info][..]).map(Arc::from);
        let read = match unsaved {
            Some(read) => {
                these.insert(info, read);
                project.area_list_of(&these, false)?
            }
            None => module.clone(),
        };
        project.stands_for(&info, read.clone());
        Some(SettledAreaList { module, read })
    }

    /// Puts the locks kept apart from a nasher project's files
    /// ([`locks`]) back on the objects they find, as if the files had them:
    /// the module doesn't count as changed, and a file changed outside
    /// Moonglow is still told from Moonglow's changes. Returns how many
    /// objects were locked. Only for a project (other modules keep the
    /// lock byte in their files).
    pub fn restore_locks(&mut self, locks: &[locks::Lock]) -> usize {
        let Some(project) = self.project.as_mut() else { return 0 };
        let mut areas: Vec<ResRef> = locks.iter().map(|l| l.area).collect();
        areas.sort();
        areas.dedup();
        let mut n = 0;
        for area in areas {
            let key = ResKey::new(area, ResType::GIT);
            let Some(Ok(mut git)) = self.resources.get(&key).map(|b| Gff::read(b)) else {
                continue;
            };
            let these: Vec<&locks::Lock> = locks.iter().filter(|l| l.area == area).collect();
            let locked = locks::apply(&mut git, &these);
            if locked == 0 {
                continue;
            }
            let Ok(bytes) = git.to_bytes() else { continue };
            let bytes: Arc<[u8]> = Arc::from(bytes);
            project.stands_for(&key, bytes.clone());
            self.resources.insert(key, bytes);
            n += locked;
        }
        n
    }

    /// What a resource's file held when it was last read or written.
    pub fn as_read(&self, key: &ResKey) -> Option<&[u8]> {
        match (&self.project, &self.folder) {
            (Some(project), _) => project.as_read(key),
            (None, Some(folder)) => folder.as_read(key),
            (None, None) => self.archive.as_ref().and_then(|a| a.as_read(key)),
        }
    }

    /// Counts a file changed outside as read (see [`nasher::Project::took`]).
    pub fn took(&mut self, change: &nasher::Outside) {
        match (&mut self.project, &mut self.folder, &mut self.archive) {
            (Some(project), ..) => project.took(change),
            (None, Some(folder), _) => folder.took(change),
            (None, None, Some(archive)) => archive.took(change),
            (None, None, None) => {}
        }
    }

    /// The file a resource is kept in, where each has one of its own (a
    /// nasher project's source, a module folder's file).
    pub fn file_of(&self, key: &ResKey) -> Option<&Path> {
        match (&self.project, &self.folder) {
            (Some(project), _) => project.source_path(key),
            (None, Some(folder)) => folder.path(key),
            (None, None) => None,
        }
    }
}

/// Only a missing file counts as absent when deciding whether a save
/// can write or remove it. An unreadable one must stay in place.
fn disk(path: &Path) -> Result<Option<Vec<u8>>, ModuleError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(path)(e)),
    }
}

/// The resource a module-folder file holds. Like [`ResKey::from_filename`],
/// but also accepts an empty name (`.res`): shipped modules contain such
/// entries, and module folders must keep them.
pub(crate) fn folder_key(name: &str) -> Option<ResKey> {
    if let Some(ext) = name.strip_prefix('.') {
        return ResType::from_extension(ext).map(|t| ResKey::new(ResRef::EMPTY, t));
    }
    ResKey::from_filename(name)
}

/// What a file is written as beside the one it takes the place of, before
/// it is moved there ([`write_replacing`], a save): left only by a crash.
pub(crate) const WRITING: &str = ".moonglow-tmp";

/// Whether `path` is a file Moonglow writes before moving it into place
/// (`name.ext.moonglow-tmp`): not a resource, and taken away where it is
/// over ten minutes old, which a write in progress never is (what a crash
/// left in a module's folder or a project, which version control would
/// otherwise offer to commit).
pub(crate) fn left_writing(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    if !name.ends_with(WRITING) {
        return false;
    }
    let age =
        std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if age.is_some_and(|a| a > std::time::Duration::from_secs(600)) {
        let _ = std::fs::remove_file(path);
    }
    true
}

/// Keeps the file at `path` as it is now beside it, as `name.ext.bak`
/// (one there before goes), before a new one is moved into its place: a
/// second name for the same file where the disk can give one (no copy of
/// a hak of gigabytes), else a copy. Where it is kept.
///
/// The backup there before is replaced only by a whole new one: the link
/// or the copy is made beside it (`name.ext.bak.moonglow-tmp`) and moved
/// over it. A copy that fails (a disk without hard links, nearly full)
/// leaves the old backup as it was, not gone or cut short.
pub(crate) fn keep_previous(path: &Path) -> std::io::Result<PathBuf> {
    let backup = sibling(path, ".bak");
    let tmp = sibling(&backup, WRITING);
    if std::fs::hard_link(path, &tmp).is_ok() {
        let kept = std::fs::rename(&tmp, &backup);
        // Renaming one hard link over another of the same file does nothing.
        if kept.is_err() || same_file::is_same_file(&tmp, &backup).unwrap_or(false) {
            let _ = std::fs::remove_file(tmp);
        }
        kept?;
    } else {
        let mut source = std::fs::File::open(path)?;
        write_replacing_with(&backup, |out| {
            std::io::copy(&mut source, out)?;
            out.get_ref().set_permissions(source.metadata()?.permissions())
        })?;
    }
    Ok(backup)
}

pub(crate) fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// Own the temporary name until the file is closed and moved into place.
/// Sharing a file would let either writer write through the other's
/// rename, even after that save reported success.
struct Writing(PathBuf);

impl Writing {
    fn start(path: &Path) -> std::io::Result<(Self, std::fs::File)> {
        let mut tmp = sibling(path, WRITING);
        let file = match std::fs::File::create_new(&tmp) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                tmp = sibling(path, &format!(".{:x}{WRITING}", fastrand::u64(..)));
                std::fs::File::create_new(&tmp)
            }
            result => result,
        }?;
        Ok((Self(tmp), file))
    }

    fn place(mut self, path: &Path) -> std::io::Result<()> {
        std::fs::rename(&self.0, path)?;
        self.0.clear();
        Ok(())
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

/// Writes `bytes` to `path` whole or not at all: into a file beside it
/// (`name.ext.moonglow-tmp`, [`WRITING`]), flushed to the disk, then put
/// in its place; the folder is made where it is not there. A crash or a
/// full disk leaves the file as it was, never cut short, and a write that
/// fails leaves no temporary file. How every file Moonglow keeps is
/// written.
pub fn write_replacing(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    write_replacing_with(path, |out| std::io::Write::write_all(out, bytes))
}

/// [`write_replacing`] for a file written as it is made (a hak or a
/// module of gigabytes, never whole in memory): `write` is handed the
/// file to write into.
pub fn write_replacing_with(
    path: &Path,
    write: impl FnOnce(&mut std::io::BufWriter<std::fs::File>) -> std::io::Result<()>,
) -> std::io::Result<()> {
    replace(path, false, true, None, write)
}

/// [`write_replacing`] for one of the many files of one save (a module's
/// folder, a project's sources, an NWSync repository's data): written
/// beside its place, moved there, and no temporary file left where it
/// fails, but not flushed to the disk file by file. A flush is about a
/// millisecond a file on a fast disk, half a minute for the 30,000 files
/// of a module's first save into a folder, and these files were never
/// flushed.
pub fn write_replacing_one_of_many(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    replace(path, false, false, None, |out| std::io::Write::write_all(out, bytes))
}

/// Writes one file of a group into an existing folder. Only files listed
/// when the user answered Replace may be overwritten. Another program can
/// create a new file even after we have started writing ours.
pub fn write_export_file(path: &Path, bytes: &[u8], replace: bool) -> std::io::Result<()> {
    use std::io::Write;
    if replace {
        return write_replacing_one_of_many(path, bytes);
    }
    // Persist without replacement in one operation on Windows, Linux,
    // and macOS. A check before an ordinary rename still loses a race.
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .suffix(WRITING)
        .make_in(parent, |p| std::fs::File::create_new(p))?;
    tmp.write_all(bytes)?;
    tmp.into_temp_path().persist_noclobber(path).map_err(|e| e.error)
}

/// [`write_replacing_with`]; with `keep`, what was at `path` is kept
/// beside it as `name.ext.bak` ([`keep_previous`]) once the new file is
/// written whole, before it takes its place; without `flush`, the new
/// file is not flushed to the disk first. A hak save checks its destination
/// after the flush, just before the rename.
fn replace(
    path: &Path,
    keep: bool,
    flush: bool,
    check: Option<&dyn Fn() -> std::io::Result<()>>,
    write: impl FnOnce(&mut std::io::BufWriter<std::fs::File>) -> std::io::Result<()>,
) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let (tmp, f) = Writing::start(path)?;
    // Flushing needs write access on Windows.
    let mut out = std::io::BufWriter::new(f);
    write(&mut out)?;
    let file = out.into_inner().map_err(|e| e.into_error())?;
    if flush {
        file.sync_all()?;
    }
    drop(file);
    if let Some(check) = check {
        check()?;
    }
    if keep && path.exists() {
        keep_previous(path).map_err(|e| {
            let backup = sibling(path, ".bak");
            std::io::Error::new(e.kind(), format!("{}: {e}", backup.display()))
        })?;
    }
    tmp.place(path)
}

/// The areas a `module.ifo`'s root lists (`Mod_Area_list`), in its order:
/// those the game loads. [`Module::areas`] reads the module's saved IFO by
/// it, and the window its IFO with unsaved edits.
pub fn areas_of(info: &mg_gff::Struct) -> Vec<ResRef> {
    (info.items(&ifo::MOD_AREA_LIST).iter())
        .filter_map(|a| a.try_read(&ifo::mod_area_list::AREA_NAME))
        .collect()
}

/// The haks a `module.ifo`'s root names, highest priority first: its
/// `Mod_HakList`, or the single pre-1.69 `Mod_Hak` field when it has no
/// list; names trimmed, empty ones left out, each read by
/// [`mg_resman::file_name_text`] (its bytes are the hak's file name's).
/// [`Module::haks`] reads the module's saved IFO by it, and the window its
/// IFO with unsaved edits.
pub fn haks_of(info: &mg_gff::Struct) -> Vec<String> {
    // (Trimmed of ASCII's spaces alone: 0xA0 is a byte of the name.)
    let text = |s: ExoString| mg_resman::file_name_text(s.as_bytes().trim_ascii());
    let list: Vec<String> = (info.items(&ifo::MOD_HAK_LIST).iter())
        .map(|h| text(h.read(&ifo::mod_hak_list::MOD_HAK)))
        .filter(|h| !h.is_empty())
        .collect();
    if !list.is_empty() || info.contains(ifo::MOD_HAK_LIST.label) {
        return list;
    }
    info.try_read(&ifo::MOD_HAK).map(text).filter(|h| !h.is_empty()).into_iter().collect()
}

/// A GFF's root from `module` as it is now, else from the game: how a
/// blueprint is read wherever one is needed.
pub fn gff_root(
    module: Option<&Module>,
    game: &mg_rules::GameData,
    key: &ResKey,
) -> Option<mg_gff::Struct> {
    let root = |data: &[u8]| Gff::read(data).ok().map(|g| g.root);
    match module.and_then(|m| m.get(key)) {
        Some(data) => root(data),
        None => root(&game.resman.get(key).ok()?),
    }
}

/// (years since 1900, day of the year) for the ERF header: today, or
/// `SOURCE_DATE_EPOCH` for a reproducible build.
pub(crate) fn build_date() -> (u32, u32) {
    let set = std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.parse::<u64>().ok());
    mg_core::time::year_day(set.unwrap_or_else(mg_core::time::unix_now))
}

/// What [`Module::stack`] put together, and what it lacks.
#[derive(Debug)]
pub struct Stacked {
    /// The haks the module lists that are found nowhere the game looks
    /// (and that its NWSync content doesn't hold).
    pub missing: Vec<String>,
    /// What went wrong opening a hak that is there.
    pub wrong: Option<mg_resman::ResError>,
    /// The NWSync content, where the project names a server.
    pub nwsync: Option<nwsync_content::Mounted>,
}

#[cfg(test)]
mod tests {
    use mg_gff::{Struct, Value};

    use super::*;

    fn key(n: &str, t: ResType) -> ResKey {
        ResKey::parse(n, t).unwrap()
    }

    fn sample() -> Module {
        let mut m = Module::new();
        let mut ifo = Gff::new(*b"IFO ");
        ifo.root.write(&ifo::MOD_CUSTOM_TLK, ExoString::from("mytlk"));
        let area = |n: &str| {
            let mut s = ifo::MOD_AREA_LIST.new_item();
            s.write(&ifo::mod_area_list::AREA_NAME, ResRef::from_str(n).unwrap());
            s
        };
        ifo.root.items_mut(&ifo::MOD_AREA_LIST).extend([area("area001"), area("area002")]);
        let mut hak = Struct::new(8);
        hak.set("Mod_Hak", Value::String(b"top".to_vec()));
        ifo.root.items_mut(&ifo::MOD_HAK_LIST).push(hak);
        m.set_info(&ifo).unwrap();
        m.set(key("area001", ResType::ARE), &b"are"[..]);
        m.set(key("script", ResType::NSS), &b"void main() {}"[..]);
        m
    }

    #[test]
    fn module_info_accessors() {
        let m = sample();
        let areas: Vec<String> = m.areas().unwrap().iter().map(|a| a.to_string()).collect();
        assert_eq!(areas, ["area001", "area002"]);
        assert_eq!(m.haks().unwrap(), ["top"]);
        assert_eq!(m.custom_tlk().unwrap().as_deref(), Some("mytlk"));
        assert!(Module::new().info().is_err());
    }

    #[test]
    fn legacy_single_hak_field() {
        let mut m = Module::new();
        let mut ifo = Gff::new(*b"IFO ");
        ifo.root.set("Mod_Hak", Value::String(b"old".to_vec()));
        m.set_info(&ifo).unwrap();
        assert_eq!(m.haks().unwrap(), ["old"]);
        assert_eq!(haks_of(&ifo.root), ["old"]);
        // A list, even an empty one, is read in its place; names are
        // trimmed and empty ones left out.
        let mut list = ifo.root.clone();
        list.set(ifo::MOD_HAK_LIST.label, Value::List(Vec::new()));
        assert!(haks_of(&list).is_empty());
        let row = |name: &[u8]| {
            let mut item = ifo::MOD_HAK_LIST.new_item();
            item.write(&ifo::mod_hak_list::MOD_HAK, ExoString(name.to_vec()));
            item
        };
        list.set(ifo::MOD_HAK_LIST.label, Value::List(vec![row(b" top "), row(b""), row(b"low")]));
        assert_eq!(haks_of(&list), ["top", "low"]);
        // A byte past ASCII is kept, as `mg_resman::file_name_text` reads it.
        let rows = vec![row(b"mg_\xf1hak"), row(b" mg_x\xa0 ")];
        list.set(ifo::MOD_HAK_LIST.label, Value::List(rows));
        assert_eq!(haks_of(&list), ["mg_ñhak", "mg_x\u{a0}"]);
    }

    #[test]
    fn archive_round_trip_keeps_order_and_backs_up() {
        let dir = mg_testkit::scratch_dir("mg-module-archive");
        let path = dir.join("test.mod");
        let mut m = sample();
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        assert!(!m.is_dirty());
        let back = Module::open(&path).unwrap();
        assert_eq!(back.keys().collect::<Vec<_>>(), m.keys().collect::<Vec<_>>());
        assert_eq!(back.get(&key("script", ResType::NSS)), Some(&b"void main() {}"[..]));
        m.set(key("script", ResType::NSS), &b"changed"[..]);
        m.save().unwrap();
        assert!(dir.join("test.mod.bak").is_file(), "the previous version is kept");
        assert!(!dir.join("test.mod.moonglow-tmp").exists());
        let script = |p: &Path| {
            Module::open(p).unwrap().get(&key("script", ResType::NSS)).map(<[u8]>::to_vec)
        };
        assert_eq!(script(&path).as_deref(), Some(&b"changed"[..]));
        // (The backup is the old file under a second name, where the file
        // system has them: the new one put in place leaves it as it was.)
        assert_eq!(script(&dir.join("test.mod.bak")).as_deref(), Some(&b"void main() {}"[..]));
        m.set(key("script", ResType::NSS), &b"again"[..]);
        m.save().unwrap();
        assert_eq!(script(&path).as_deref(), Some(&b"again"[..]));
        assert_eq!(script(&dir.join("test.mod.bak")).as_deref(), Some(&b"changed"[..]));
    }

    /// A save whose backup cannot be made leaves no temporary file behind
    /// (the new archive's, which held the room on a full disk), the module
    /// as it was, and a backup that is there whole: the old one is
    /// replaced only by a new one that was made.
    #[test]
    fn a_backup_that_fails_leaves_no_temporary_file_and_the_old_backup() {
        let dir = mg_testkit::scratch_dir("mg-module-backup-fails");
        let path = dir.join("test.mod");
        let mut m = sample();
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        let first = std::fs::read(&path).unwrap();
        // (The backup's place taken by a folder with a file in it: nothing
        // can be moved over it.)
        let backup = dir.join("test.mod.bak");
        std::fs::create_dir_all(&backup).unwrap();
        std::fs::write(backup.join("kept"), b"x").unwrap();
        m.set(key("script", ResType::NSS), &b"changed"[..]);
        assert!(m.save().is_err());
        let left: Vec<String> = (std::fs::read_dir(&dir).unwrap().flatten())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(WRITING))
            .collect();
        assert!(left.is_empty(), "{left:?}");
        assert_eq!(std::fs::read(&path).unwrap(), first);
        assert!(backup.join("kept").is_file());

        // A backup there is replaced by a whole one, and stays when the
        // file to keep cannot be read (here: is not there).
        let file = dir.join("a.hak");
        std::fs::write(&file, b"one").unwrap();
        let kept = keep_previous(&file).unwrap();
        // (A new file is moved into its place, as every save does.)
        write_replacing(&file, b"two").unwrap();
        assert_eq!(std::fs::read(&kept).unwrap(), b"one");
        // (Kept twice with nothing between: the same file under both names.)
        keep_previous(&file).unwrap();
        keep_previous(&file).unwrap();
        assert_eq!(std::fs::read(&kept).unwrap(), b"two");
        assert!(!sibling(&kept, WRITING).exists());
        std::fs::remove_file(&file).unwrap();
        assert!(keep_previous(&file).is_err());
        assert_eq!(std::fs::read(&kept).unwrap(), b"two", "the backup there stays");
    }

    /// A Save As into a project that fails leaves the module where it was:
    /// its next Save writes the project it was opened from (it held the
    /// new, empty project, and every Save after said "the project already
    /// has a module").
    #[test]
    fn a_failed_save_as_into_a_project_leaves_the_module_where_it_was() {
        let dir = mg_testkit::scratch_dir("mg-module-failed-save-as");
        let project =
            |name: &str| ModuleLocation::Project { root: dir.join(name), target: "default".into() };
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        m.set(key("script", ResType::NSS), &b"void main() {}"[..]);
        m.save_as(&project("a")).unwrap();
        let mut m = Module::open(&dir.join("a")).unwrap();
        let opened = m.location.clone();
        // (The other project's `src` is a file: nothing can be written in it.)
        std::fs::create_dir_all(dir.join("b")).unwrap();
        std::fs::write(dir.join("b/src"), b"").unwrap();
        m.set(key("script", ResType::NSS), &b"changed"[..]);
        assert!(m.save_as(&project("b")).is_err());
        assert_eq!(m.location, opened);
        // (And the `nasher.cfg` the save made there is gone with it: the
        // folder is no project of half a module. One that was there
        // before, a builder's own, stays.)
        assert!(!dir.join("b/nasher.cfg").exists());
        std::fs::create_dir_all(dir.join("c")).unwrap();
        std::fs::write(dir.join("c/src"), b"").unwrap();
        std::fs::copy(dir.join("a/nasher.cfg"), dir.join("c/nasher.cfg")).unwrap();
        assert!(m.save_as(&project("c")).is_err());
        assert!(dir.join("c/nasher.cfg").exists());
        assert_eq!(m.location, opened);
        assert_eq!(m.project.as_ref().map(|p| p.root().to_path_buf()), Some(dir.join("a")));
        m.save().unwrap();
        assert_eq!(std::fs::read(dir.join("a/src/script.nss")).unwrap(), b"changed");
        // From a folder, too: the module does not pass for a project.
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        m.save_as(&ModuleLocation::Folder(dir.join("folder"))).unwrap();
        assert!(m.save_as(&project("b")).is_err());
        assert!(m.project.is_none());
        m.save().unwrap();
    }

    /// A file half written when Moonglow stopped (`.moonglow-tmp`), beside
    /// a module's file or in its folder, goes when the module is opened
    /// once it is over ten minutes old; a newer one, which a save under
    /// way may be writing, stays; neither is a resource.
    #[test]
    fn a_crash_s_half_written_files_go_when_the_module_is_opened() {
        let dir = mg_testkit::scratch_dir("mg-module-left-writing");
        let folder = dir.join("folder");
        sample().save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
        let archive = dir.join("test.mod");
        sample().save_as(&ModuleLocation::Archive(archive.clone())).unwrap();
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        let left = |path: PathBuf, old: bool| {
            std::fs::write(&path, b"half").unwrap();
            if old {
                let f = std::fs::File::options().write(true).open(&path).unwrap();
                f.set_modified(hour_ago).unwrap();
            }
            path
        };
        let stale = left(folder.join("script.nss.moonglow-tmp"), true);
        let fresh = left(folder.join("area.git.moonglow-tmp"), false);
        let beside = left(dir.join("test.mod.moonglow-tmp"), true);
        let m = Module::open(&folder).unwrap();
        assert!(!stale.exists() && fresh.exists());
        assert_eq!(m.len(), sample().len(), "neither is a resource");
        let backup = left(dir.join("test.mod.bak.moonglow-tmp"), true);
        Module::open(&archive).unwrap();
        assert!(!beside.exists() && !backup.exists());

        // In a project: wherever in the include's folders, though the
        // include (`src/**/*.{nss,json,…}`) does not take such a name in.
        let root = dir.join("project");
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        m.set(key("script", ResType::NSS), &b"void main() {}"[..]);
        m.save_as(&ModuleLocation::Project { root: root.clone(), target: "default".into() })
            .unwrap();
        std::fs::create_dir_all(root.join("src/deep")).unwrap();
        let stale = left(root.join("src/script.nss.moonglow-tmp"), true);
        let deep = left(root.join("src/deep/x.utc.json.moonglow-tmp"), true);
        let fresh = left(root.join("src/area.git.json.moonglow-tmp"), false);
        let m = Module::open(&root).unwrap();
        assert!(!stale.exists() && !deep.exists() && fresh.exists());
        assert_eq!(m.len(), 2, "none is a resource");
        let said = m.project.as_ref().unwrap().warnings.join("\n");
        assert!(!said.contains("moonglow-tmp"), "{said}");
    }

    /// A file is written whole or not at all, under one name while it is
    /// written, and a write that fails leaves the file there as it was and
    /// no temporary file: bytes at once, and a file written as it is made.
    #[test]
    fn a_file_is_replaced_whole_or_left_as_it_was() {
        let dir = mg_testkit::scratch_dir("mg-module-write-replacing");
        let path = dir.join("deep/er/file.txt");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        write_export_file(&path, b"one", false).unwrap();
        assert_eq!(
            write_export_file(&path, b"late", false).unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"one");
        write_export_file(&path, b"two", true).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        let failed = write_replacing_with(&path, |out| {
            std::io::Write::write_all(out, b"half")?;
            Err(std::io::Error::other("the disk is full"))
        });
        assert_eq!(failed.unwrap_err().to_string(), "the disk is full");
        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        write_replacing_with(&path, |out| std::io::Write::write_all(out, b"three")).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"three");
        // The first writer still has buffered bytes when the second
        // finishes. A failure must leave the second file intact.
        write_replacing_with(&path, |out| {
            std::io::Write::write_all(out, b"one")?;
            write_replacing(&path, b"second")?;
            Err(std::io::Error::other("stopped"))
        })
        .unwrap_err();
        assert_eq!(std::fs::read(&path).unwrap(), b"second");
        // (Where the file cannot be put: a folder is in its place.)
        std::fs::create_dir_all(dir.join("taken/in")).unwrap();
        assert!(write_replacing(&dir.join("taken"), b"x").is_err());
        let names = |d: &Path| -> Vec<String> {
            let mut names: Vec<String> = (std::fs::read_dir(d).unwrap().flatten())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        };
        assert_eq!(names(&dir.join("deep/er")), ["file.txt"]);
        assert_eq!(names(&dir), ["deep", "taken"]);
    }

    /// Saving into the module's own folder writes only the files that
    /// changed, each read once (not once to look for changes made outside
    /// and again to write it).
    #[test]
    fn a_folder_save_writes_what_changed() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-changed");
        let mut m = sample();
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        let file = |n: &str| dir.join(n);
        let modified = |n: &str| std::fs::metadata(file(n)).unwrap().modified().unwrap();
        let before = modified("script.nss");
        // A file of the module's under another spelling takes its own.
        let others: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n != "script.nss")
            .collect();
        let other = others.first().unwrap().clone();
        let shouted = other.to_uppercase();
        std::fs::rename(file(&other), file(&shouted)).unwrap();
        let mut m = Module::open(&dir).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        m.set(key("script", ResType::NSS), &b"changed"[..]);
        m.save().unwrap();
        assert_eq!(std::fs::read(file("script.nss")).unwrap(), b"changed");
        assert_ne!(modified("script.nss"), before);
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&other), "{names:?}");
        assert!(!names.iter().any(|n| n.ends_with(".moonglow-tmp")));
    }

    /// A module folder opened, changed and saved at once, as every `mg`
    /// command that saves does it: what another program changed in the
    /// folder between the open and the save is left as it is (a file
    /// changed outside, one new to the folder), and a file changed outside
    /// whose resource the command changed too stops the save, named.
    #[test]
    fn opened_changed_and_saved_a_folder_keeps_what_changed_outside() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-at-once");
        sample().save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        let mut m = Module::open(&dir).unwrap();
        let first = m.keys().find(|k| k.restype != ResType::NSS).copied().unwrap();
        let first_file = dir.join(first.to_string());
        std::fs::write(&first_file, b"another editor's").unwrap();
        std::fs::write(dir.join("fresh.nss"), b"void main() {}").unwrap();
        m.set(key("script", ResType::NSS), &b"changed by mg"[..]);
        m.save().unwrap();
        assert_eq!(std::fs::read(dir.join("script.nss")).unwrap(), b"changed by mg");
        assert_eq!(std::fs::read(&first_file).unwrap(), b"another editor's");
        assert!(dir.join("fresh.nss").exists());
        // Both changed it: nothing written, the file named.
        let mut m = Module::open(&dir).unwrap();
        std::fs::write(dir.join("script.nss"), b"the editor's again").unwrap();
        m.set(key("script", ResType::NSS), &b"mg's again"[..]);
        let e = m.save().unwrap_err();
        assert!(matches!(&e, ModuleError::ChangedOnDisk(p) if p == &[dir.join("script.nss")]));
        assert_eq!(std::fs::read(dir.join("script.nss")).unwrap(), b"the editor's again");
    }

    /// An outside edit of the same size that kept the file's time (a tool
    /// that restores times, a copy with `cp -p`), of a resource the module
    /// changed too, stops the save: the time and size alone don't say the
    /// file is as it was read once the module's own bytes differ.
    #[test]
    fn an_outside_edit_keeping_time_and_size_is_a_conflict_where_the_module_changed_it() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-same-stamp");
        let mut m = sample();
        m.set(key("script", ResType::NSS), &b"void main() { int a; }"[..]);
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        let path = dir.join("script.nss");
        // (Settled: its time well before it was read.)
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(hour_ago).unwrap();
        let mut m = Module::open(&dir).unwrap();
        std::fs::write(&path, b"void main() { int b; }").unwrap();
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(hour_ago).unwrap();
        m.set(key("script", ResType::NSS), &b"void main() { int c; }"[..]);
        let e = m.save().unwrap_err();
        assert!(
            matches!(&e, ModuleError::ChangedOnDisk(p) if p == std::slice::from_ref(&path)),
            "{e}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"void main() { int b; }");
    }

    /// A module kept in one file changed outside (Aurora saved it): what
    /// changed in it, was added and removed is found, by resource, until
    /// it is taken; a file written again as it was, and Moonglow's own
    /// save, are nothing.
    #[test]
    fn a_mod_changed_outside_is_found_by_resource() {
        let dir = mg_testkit::scratch_dir("mg-module-archive-outside");
        let path = dir.join("castle.mod");
        sample().save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        let mut m = Module::open(&path).unwrap();
        assert_eq!(m.outside(), Some((vec![], vec![])));
        // Another program's save: one changed, one added, one removed.
        let mut theirs = Module::open(&path).unwrap();
        let changed = m.keys().find(|k| k.restype == ResType::NSS).copied().unwrap();
        let removed = m.keys().find(|k| k.restype != ResType::NSS && k.restype != ResType::IFO);
        let removed = *removed.unwrap();
        theirs.set(changed, b"void main() { int theirs; }".to_vec());
        theirs.set(key("fresh", ResType::NSS), b"void main() {}".to_vec());
        theirs.remove(&removed);
        // (Another size: told from the first however soon it is written.)
        theirs.save().unwrap();
        let (changes, problems) = m.outside().unwrap();
        assert!(problems.is_empty(), "{problems:?}");
        let mut found: Vec<(ResKey, bool)> =
            changes.iter().map(|c| (c.key, c.resource.is_some())).collect();
        found.sort();
        let mut wanted =
            vec![(changed, true), (key("fresh", ResType::NSS), true), (removed, false)];
        wanted.sort();
        assert_eq!(found, wanted);
        assert!(changes.iter().all(|c| c.path.starts_with(&path)));
        // Found and not yet answered: a save doesn't write over them.
        let e = m.save().unwrap_err();
        assert!(
            matches!(&e, ModuleError::ChangedOnDisk(p) if p == std::slice::from_ref(&path)),
            "{e}"
        );
        // Found again until taken; then nothing.
        assert_eq!(m.outside().unwrap().0.len(), 3);
        let (changes, _) = m.outside().unwrap();
        let first = changes[0].clone();
        m.took(&first);
        assert_eq!(m.outside().unwrap().0.len(), 2, "the others still to be taken");
        for c in &changes[1..] {
            m.took(c);
        }
        assert_eq!(m.outside(), Some((vec![], vec![])));
        assert_eq!(m.as_read(&changed), Some(&b"void main() { int theirs; }"[..]));
        // Moonglow's own save: nothing.
        m.set(changed, b"void main() { int ours, more; }".to_vec());
        m.save().unwrap();
        assert_eq!(m.outside(), Some((vec![], vec![])));
    }

    /// A module folder's look at the files a watch named: they alone are
    /// looked at, one added and one deleted among them; one in a folder
    /// below isn't the module's.
    #[test]
    fn a_folder_s_look_at_the_files_named_looks_at_them_alone() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-named");
        sample().save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        let mut m = Module::open(&dir).unwrap();
        let other = m.keys().find(|k| k.restype != ResType::NSS).copied().unwrap();
        std::fs::write(dir.join(other.to_string()), b"another editor's").unwrap();
        std::fs::write(dir.join("script.nss"), b"void main() { int x; }").unwrap();
        std::fs::write(dir.join("fresh.nss"), b"void main() {}").unwrap();
        std::fs::create_dir_all(dir.join("below")).unwrap();
        std::fs::write(dir.join("below/deep.nss"), b"void main() {}").unwrap();
        let named = [dir.join("script.nss"), dir.join("fresh.nss"), dir.join("below/deep.nss")];
        let found = m.outside_scan_of(&named).unwrap().run();
        let (changes, _) = m.outside_found(found);
        let mut names: Vec<String> = changes.iter().map(|c| c.key.to_string()).collect();
        names.sort();
        assert_eq!(names, ["fresh.nss", "script.nss"]);
        std::fs::remove_file(dir.join("script.nss")).unwrap();
        let found = m.outside_scan_of(&[dir.join("script.nss")]).unwrap().run();
        let (changes, _) = m.outside_found(found);
        assert_eq!(changes.len(), 1);
        assert!(changes[0].resource.is_none());
    }

    /// Save As into a folder of other resources (another module's, a
    /// builder's own files) deletes none of them, and says so.
    #[test]
    fn saving_into_another_s_folder_deletes_nothing() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-foreign");
        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("theirs.uti"), b"theirs").unwrap();
        let mut m = sample();
        let said = m.save_as(&ModuleLocation::Folder(other.clone())).unwrap_err().to_string();
        assert!(said.contains("theirs.uti"), "{said}");
        assert_eq!(std::fs::read(other.join("theirs.uti")).unwrap(), b"theirs");
        assert!(!other.join("module.ifo").exists(), "nothing written");
    }

    #[test]
    fn folder_round_trip_removes_only_resources() {
        let dir = mg_testkit::scratch_dir("mg-module-folder");
        let mut m = sample();
        let loc = ModuleLocation::Folder(dir.join("mymod"));
        m.save_as(&loc).unwrap();
        std::fs::write(dir.join("mymod/notes.txt~"), b"keep me").unwrap();
        m.remove(&key("area001", ResType::ARE));
        m.save().unwrap();
        assert!(!dir.join("mymod/area001.are").exists());
        assert!(dir.join("mymod/notes.txt~").exists());
        let back = Module::open(&dir.join("mymod")).unwrap();
        assert_eq!(back.len(), m.len());
        assert_eq!(back.areas().unwrap().len(), 2);
    }

    #[test]
    fn a_folder_save_checks_every_spelling_before_writing() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-outside-spelling");
        let mut m = sample();
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        let script = dir.join("script.nss");
        let other = dir.join("SCRIPT.NSS");
        if other.exists() {
            return; // Both names reach the same file here.
        }
        let original = std::fs::read(&script).unwrap();
        let new = key("fresh", ResType::NSS);
        let check = |m: &mut Module, path: &Path| {
            m.set(new, &b"new"[..]);
            std::fs::write(path, b"external change").unwrap();
            assert!(matches!(m.save(), Err(ModuleError::ChangedOnDisk(p)) if p == [path]));
            assert!(m.is_dirty());
            // A second spelling isn't another resource for Reload to adopt.
            assert!(m.outside().unwrap().0.is_empty());
            let copy = dir.join("elsewhere/saved.mod");
            m.clone().save_as(&ModuleLocation::Archive(copy.clone())).unwrap();
            assert_eq!(Module::open(&copy).unwrap().get(&new), Some(&b"new"[..]));
            assert_eq!(std::fs::read(path).unwrap(), b"external change");
            assert!(!dir.join("fresh.nss").exists());
        };
        // A second spelling arrived after the folder was opened.
        check(&mut m, &other);
        assert_eq!(std::fs::read(&script).unwrap(), original);
        // Both files existed on open. Even the older one must be checked.
        std::fs::write(&other, b"chosen on open").unwrap();
        let later = SystemTime::now() + std::time::Duration::from_secs(5);
        std::fs::File::options().write(true).open(&other).unwrap().set_modified(later).unwrap();
        let mut m = Module::open(&dir).unwrap();
        check(&mut m, &script);
        std::fs::write(&script, original).unwrap();
        m.save().unwrap();
        assert!(!other.exists());
        assert_eq!(std::fs::read(&script).unwrap(), b"chosen on open");
        assert_eq!(std::fs::read(dir.join("fresh.nss")).unwrap(), b"new");
    }

    /// A builder's folder: Aurora named new items `x.UTI`, Moonglow
    /// wrote them again as `x.uti`, and both were there.
    #[test]
    fn a_folder_s_resource_under_two_spellings_becomes_one_file() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-spellings");
        let folder = dir.join("mymod");
        let mut m = sample();
        m.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
        let names = |folder: &Path| {
            let mut names: Vec<String> = (std::fs::read_dir(folder).unwrap().flatten())
                .map(|e| e.file_name().into_string().unwrap())
                .filter(|n| n.to_ascii_lowercase().ends_with(".uti"))
                .collect();
            names.sort();
            names
        };
        // Alone under Aurora's spelling: read, and renamed at the save.
        std::fs::write(folder.join("Bread.UTI"), b"aurora").unwrap();
        let mut m = Module::open(&folder).unwrap();
        assert_eq!(m.get(&key("bread", ResType::UTI)), Some(&b"aurora"[..]));
        m.set(key("other", ResType::NSS), &b"x"[..]);
        m.save().unwrap();
        assert_eq!(names(&folder), ["bread.uti"]);
        assert_eq!(std::fs::read(folder.join("bread.uti")).unwrap(), b"aurora");
        // Under both (where the folder sets capitals apart): the one
        // changed last is the item, and the save leaves one file of it.
        std::fs::write(folder.join("bread.UTI"), b"newer").unwrap();
        if names(&folder).len() == 2 {
            let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
            let f = std::fs::File::options().write(true).open(folder.join("bread.UTI")).unwrap();
            f.set_modified(later).unwrap();
            let mut m = Module::open(&folder).unwrap();
            assert_eq!(m.get(&key("bread", ResType::UTI)), Some(&b"newer"[..]));
            let said = &m.folder.as_ref().unwrap().warnings;
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(said[0].contains("bread.UTI, changed last, is the one read"), "{said:?}");
            m.set(key("other", ResType::NSS), &b"y"[..]);
            m.save().unwrap();
            assert_eq!(names(&folder), ["bread.uti"]);
            assert_eq!(std::fs::read(folder.join("bread.uti")).unwrap(), b"newer");
            // The older of the two is not the item, whichever its name.
            std::fs::write(folder.join("BREAD.uti"), b"older").unwrap();
            let before = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
            let f = std::fs::File::options().write(true).open(folder.join("BREAD.uti")).unwrap();
            f.set_modified(before).unwrap();
            let mut m = Module::open(&folder).unwrap();
            assert_eq!(m.get(&key("bread", ResType::UTI)), Some(&b"newer"[..]));
            m.remove(&key("bread", ResType::UTI));
            let other = folder.join("BREAD.uti");
            std::fs::write(&other, b"edited outside").unwrap();
            assert!(
                matches!(m.save(), Err(ModuleError::ChangedOnDisk(p)) if p == [other.as_path()])
            );
            assert_eq!(names(&folder).len(), 2);
            std::fs::write(&other, b"older").unwrap();
            let added = folder.join("BREAD.UTI");
            std::fs::write(&added, b"newer").unwrap();
            assert!(
                matches!(m.save(), Err(ModuleError::ChangedOnDisk(p)) if p == [added.as_path()])
            );
            std::fs::remove_file(added).unwrap();
            m.save().unwrap();
            assert!(names(&folder).is_empty());
        }
    }

    #[test]
    fn folders_keep_empty_names() {
        let dir = mg_testkit::scratch_dir("mg-module-empty-name");
        let mut m = sample();
        m.set(ResKey::new(ResRef::EMPTY, ResType::RES), &b"junk"[..]);
        m.save_as(&ModuleLocation::Folder(dir.join("m"))).unwrap();
        let back = Module::open(&dir.join("m")).unwrap();
        assert_eq!(back.get(&ResKey::new(ResRef::EMPTY, ResType::RES)), Some(&b"junk"[..]));
        assert_eq!(folder_key(".hidden"), None);
    }

    #[test]
    fn save_as_project_from_folder_clears_folder_state() {
        let dir = mg_testkit::scratch_dir("mg-module-folder-to-project");
        let _ = std::fs::remove_dir_all(&dir);
        let folder = dir.join("folder");
        let project = dir.join("project");
        let mut m = Module::new();
        m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
        m.set_gff(
            ResKey::new(ResRef::from_str("area001").unwrap(), ResType::ARE),
            &mg_gff::Gff::new(*b"ARE "),
        )
        .unwrap();
        m.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
        assert!(m.folder.is_some());
        m.save_as(&ModuleLocation::Project { root: project, target: "module".into() }).unwrap();
        assert!(m.project.is_some());
        assert!(m.folder.is_none());
        assert!(m.archive.is_none());
    }
}
