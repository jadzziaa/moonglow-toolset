//! Open in Moonglow Viewer (the owner's ruling T6, "Viewer: 1A 2A 3A";
//! `docs/open-in-viewer-proposal.md`): a right-click item on every menu
//! that lists a model, a texture, a walkmesh, a blueprint, an appearance
//! row, or a placed object, which starts Moonglow Viewer's window on it.
//!
//! The Viewer's window takes one file path and nothing else, and the
//! folder of that file is a layer of its load order above the game's (its
//! `Library::set_opened_folder`: every resource type, 2DAs included). So
//! the Toolset writes a new scratch folder ([`plan`], [`write`]) with the
//! item as it is in the editor (unsaved changes included) and the files
//! it is drawn with that the module, its haks, override, or the
//! development folder give (not the game's own), and starts
//! `moonglow-viewer FOLDER/ITEM` ([`start`]). Old scratch folders go when
//! the Toolset starts ([`clean_scratch`]).
//!
//! The Viewer is looked for once at start and again when Options closes
//! ([`find`], a pure function of an [`Environment`], so that every
//! platform's order is tested on any): the Options path, the `PATH`, then
//! where each platform's packages install it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct};
use mg_resman::{ResKey, ResMan};

use crate::Moonglow;
use crate::model_view::Source;

/// The menu item's words (the style guide: title case).
pub const LABEL: &str = "Open in Moonglow Viewer";

/// The Viewer's Flatpak (its `packaging/flatpak`).
pub const FLATPAK_ID: &str = "io.github.moonglow_toolset.MoonglowViewer";

/// The Viewer's program, as every package names it.
const PROGRAM: &str = "moonglow-viewer";

/// Its macOS app (`packaging/macos/Info.plist`: `CFBundleName`; the
/// program inside is `CFBundleExecutable`, [`PROGRAM`]).
const MAC_APP: &str = "Moonglow Viewer.app";

/// Its folder under Windows' program folders (the installer's
/// `DefaultDirName={autopf}\Moonglow Viewer`).
const WINDOWS_FOLDER: &str = "Moonglow Viewer";

/// The scratch folders' folder under the Toolset's cache.
pub const SCRATCH_FOLDER: &str = "open-in-viewer";

/// The platforms whose search orders differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
    Windows,
    MacOs,
}

impl Platform {
    /// The platform this build runs on (the BSDs search as Linux does).
    pub fn current() -> Platform {
        if cfg!(windows) {
            Platform::Windows
        } else if cfg!(target_os = "macos") {
            Platform::MacOs
        } else {
            Platform::Linux
        }
    }

    /// The program's file name on it.
    fn program(self) -> String {
        match self {
            Platform::Windows => format!("{PROGRAM}.exe"),
            _ => PROGRAM.to_string(),
        }
    }

    /// `PATH`'s folders: `;` between them on Windows, `:` elsewhere.
    fn split_path(self, path: &std::ffi::OsStr) -> Vec<PathBuf> {
        let sep = if self == Platform::Windows { ';' } else { ':' };
        let text = path.to_string_lossy();
        text.split(sep).filter(|s| !s.is_empty()).map(PathBuf::from).collect()
    }
}

/// What the search looks at: the platform, `PATH`, the home folder, the
/// Windows program folders, the files that exist, and whether the
/// Viewer's Flatpak is installed. Made from the machine at start by the
/// window ([`Environment::system`]); tests give their own, so that no
/// test finds the Viewer installed on the machine that runs it.
#[derive(Debug, Clone)]
pub struct Environment {
    pub platform: Platform,
    /// `PATH`.
    pub path: Option<OsString>,
    pub home: Option<PathBuf>,
    /// Windows' `%LOCALAPPDATA%`.
    pub local_app_data: Option<PathBuf>,
    /// Windows' `%ProgramFiles%`.
    pub program_files: Option<PathBuf>,
    /// The files that exist: `None`, as the file system says.
    pub files: Option<Vec<PathBuf>>,
    /// Whether `flatpak` lists the Viewer's Flatpak (Linux).
    pub flatpak: bool,
}

impl Environment {
    /// Nothing to search but the Options path, which is looked at in the
    /// file system: what a window starts with until it is given
    /// [`Environment::system`] (tests never are).
    pub fn options_only() -> Environment {
        Environment {
            platform: Platform::current(),
            path: None,
            home: None,
            local_app_data: None,
            program_files: None,
            files: None,
            flatpak: false,
        }
    }

    /// This machine's.
    pub fn system() -> Environment {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
        let platform = Platform::current();
        let home = var(if platform == Platform::Windows { "USERPROFILE" } else { "HOME" })
            .map(PathBuf::from);
        let mut env = Environment {
            platform,
            path: var("PATH"),
            home,
            local_app_data: var("LOCALAPPDATA").map(PathBuf::from),
            program_files: var("ProgramFiles").map(PathBuf::from),
            files: None,
            flatpak: false,
        };
        env.flatpak = platform == Platform::Linux && flatpak_installed(&env);
        env
    }

    fn is_file(&self, path: &Path) -> bool {
        match &self.files {
            Some(files) => files.iter().any(|f| f == path),
            None => path.is_file(),
        }
    }
}

/// Whether the Viewer's Flatpak is installed, for the user or the
/// system, with `flatpak` on the `PATH` to run it: what `flatpak list`
/// would say, read from the folders it lists from (no program started at
/// start).
fn flatpak_installed(env: &Environment) -> bool {
    let program = env.path.as_deref().map(|p| env.platform.split_path(p)).unwrap_or_default();
    let runs = program.iter().any(|d| d.join("flatpak").is_file());
    let user = env.home.as_ref().map(|h| h.join(".local/share/flatpak/app").join(FLATPAK_ID));
    let system = Some(Path::new("/var/lib/flatpak/app").join(FLATPAK_ID));
    runs && [user, system].into_iter().flatten().any(|d| d.join("current").exists())
}

/// How the Viewer is started: its program and the arguments before the
/// file's path (`flatpak run ID` for the Flatpak).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launcher {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    /// Where it was found, for Options.
    pub found: Found,
}

/// Where the Viewer was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// The Options path.
    Options,
    /// On the `PATH`.
    Path,
    /// Where a package installs it.
    Installed,
    /// Its Flatpak.
    Flatpak,
}

impl Launcher {
    fn at(program: PathBuf, found: Found) -> Launcher {
        Launcher { program, args: Vec::new(), found }
    }

    /// What Options says of it.
    pub fn describe(&self) -> String {
        match self.found {
            Found::Flatpak => format!("Found: the Flatpak {FLATPAK_ID}"),
            _ => format!("Found: {}", self.program.display()),
        }
    }
}

/// The Viewer, looked for in order (the owner's ruling 3A):
///
/// 1. `options`, the Options path, where it is set: that file alone
///    (a macOS app's program inside it), and none where it is no file.
/// 2. `moonglow-viewer` on the `PATH`.
/// 3. Linux: `~/.local/bin`, then the Flatpak where it is installed.
/// 4. Windows: `%LOCALAPPDATA%\Programs\Moonglow Viewer`, then
///    `%ProgramFiles%\Moonglow Viewer`.
/// 5. macOS: `/Applications/Moonglow Viewer.app`, then
///    `~/Applications/`.
pub fn find(options: Option<&Path>, env: &Environment) -> Option<Launcher> {
    let program = env.platform.program();
    let in_app = |app: PathBuf| app.join("Contents").join("MacOS").join(PROGRAM);
    if let Some(path) = options {
        let path = match env.platform {
            Platform::MacOs if path.extension().is_some_and(|e| e == "app") => in_app(path.into()),
            _ => path.to_path_buf(),
        };
        return env.is_file(&path).then(|| Launcher::at(path, Found::Options));
    }
    let on_path = env.path.as_deref().map(|p| env.platform.split_path(p)).unwrap_or_default();
    if let Some(p) = on_path.iter().map(|d| d.join(&program)).find(|p| env.is_file(p)) {
        return Some(Launcher::at(p, Found::Path));
    }
    let installed: Vec<PathBuf> = match env.platform {
        Platform::Linux => {
            env.home.iter().map(|h| h.join(".local").join("bin").join(&program)).collect()
        }
        Platform::Windows => {
            let local = env.local_app_data.as_ref().map(|d| d.join("Programs"));
            let all =
                env.program_files.clone().or_else(|| Some(PathBuf::from(r"C:\Program Files")));
            [local, all]
                .into_iter()
                .flatten()
                .map(|d| d.join(WINDOWS_FOLDER).join(&program))
                .collect()
        }
        Platform::MacOs => {
            let system = Some(PathBuf::from("/Applications"));
            let user = env.home.as_ref().map(|h| h.join("Applications"));
            [system, user].into_iter().flatten().map(|d| in_app(d.join(MAC_APP))).collect()
        }
    };
    if let Some(p) = installed.into_iter().find(|p| env.is_file(p)) {
        return Some(Launcher::at(p, Found::Installed));
    }
    (env.platform == Platform::Linux && env.flatpak).then(|| Launcher {
        program: PathBuf::from("flatpak"),
        args: vec!["run".into(), FLATPAK_ID.into()],
        found: Found::Flatpak,
    })
}

/// The window's link to the Viewer: where it looks for it, what it
/// found, and where it writes the scratch folders.
#[derive(Debug)]
pub struct ViewerLink {
    /// What the search looks at ([`Environment::options_only`] until the
    /// window gives it the machine's).
    pub environment: Environment,
    /// Where the scratch folders go (the window: in the user's cache
    /// folder); `None`: Open in Moonglow Viewer writes none and says so.
    pub scratch: Option<PathBuf>,
    /// The Viewer found (`None`: the menu item is hidden).
    pub found: Option<Launcher>,
    /// The scratch folders made in this run, for their names.
    made: u32,
    /// How many times the Viewer was looked for (Options keeps what it
    /// found for a path until the next).
    pub searches: u64,
}

impl Default for ViewerLink {
    fn default() -> ViewerLink {
        ViewerLink {
            environment: Environment::options_only(),
            scratch: None,
            found: None,
            made: 0,
            searches: 0,
        }
    }
}

impl Moonglow {
    /// Looks for the Viewer again: at start and when Options closes, not
    /// on each right-click.
    pub fn find_viewer(&mut self) {
        let options = self.settings.moonglow_viewer.as_deref();
        self.viewer.found = find(options, &self.viewer.environment);
        self.viewer.searches += 1;
    }

    /// Whether Open in Moonglow Viewer is offered (a Viewer was found).
    pub fn viewer_found(&self) -> bool {
        self.viewer.found.is_some()
    }
}

/// How old a scratch folder is before a window's start deletes it: a
/// day. (A second Toolset still running has its own, and its Viewer may
/// still read textures from it.)
pub const SCRATCH_KEPT: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// Deletes the scratch folders under `root` changed more than `kept`
/// ago (earlier runs'): what the window does as it starts. How many went.
pub fn clean_scratch(root: &Path, kept: std::time::Duration) -> usize {
    clean_scratch_at(root, kept, std::time::SystemTime::now())
}

/// [`clean_scratch`] as if it were `now`.
fn clean_scratch_at(root: &Path, kept: std::time::Duration, now: std::time::SystemTime) -> usize {
    let Ok(entries) = std::fs::read_dir(root) else { return 0 };
    let mut gone = 0;
    for e in entries.flatten() {
        let path = e.path();
        let changed = e.metadata().and_then(|m| m.modified()).unwrap_or(now);
        if now.duration_since(changed).unwrap_or_default() < kept {
            continue;
        }
        let removed = match e.file_type() {
            Ok(t) if t.is_dir() => std::fs::remove_dir_all(&path),
            _ => std::fs::remove_file(&path),
        };
        gone += usize::from(removed.is_ok());
    }
    gone
}

/// Whether the Viewer opens a resource of this type: a model, a
/// walkmesh, a texture, or a creature's, an item's, a placeable's, or a
/// door's blueprint.
pub fn reads(restype: ResType) -> bool {
    matches!(
        restype,
        ResType::MDL
            | ResType::WOK
            | ResType::PWK
            | ResType::DWK
            | ResType::TGA
            | ResType::DDS
            | ResType::PLT
            | ResType::UTC
            | ResType::UTI
            | ResType::UTP
            | ResType::UTD
    )
}

/// Whether a resource is a blueprint (the palette's and the module
/// tree's rows that offer Open in Moonglow Viewer, grayed where the
/// Viewer does not read the kind).
pub fn is_blueprint(restype: ResType) -> bool {
    matches!(
        restype,
        ResType::UTC
            | ResType::UTI
            | ResType::UTP
            | ResType::UTD
            | ResType::UTE
            | ResType::UTM
            | ResType::UTS
            | ResType::UTT
            | ResType::UTW
    )
}

/// The right-click menu's row: none where no Viewer was found (`found`),
/// grayed with a tip on a resource the Viewer does not read (`readable`).
/// Whether it was clicked (the menu is closed).
pub fn menu_row(ui: &mut egui::Ui, found: bool, readable: bool) -> bool {
    menu_row_unless(ui, found, (!readable).then_some(NOT_READ))
}

/// The tip of the row grayed on a resource the Viewer does not read.
pub const NOT_READ: &str = "Moonglow Viewer can't open this kind of file";

/// [`menu_row`], grayed where `why_not` says why.
pub fn menu_row_unless(ui: &mut egui::Ui, found: bool, why_not: Option<&str>) -> bool {
    if !found {
        return false;
    }
    let clicked = ui
        .add_enabled(why_not.is_none(), egui::Button::new(LABEL))
        .on_hover_text("Show it in Moonglow Viewer, with the module's haks")
        .on_disabled_hover_text(why_not.unwrap_or_default())
        .clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// [`menu_row`] for a source, its action queued when clicked.
pub(crate) fn menu_row_for(app: &mut Moonglow, ui: &mut egui::Ui, source: Source) {
    let readable = source_readable(&source);
    if menu_row(ui, app.viewer_found(), readable) {
        app.actions.push(crate::Action::OpenInViewer(source));
    }
}

/// Whether the Viewer opens what a source is.
pub(crate) fn source_readable(source: &Source) -> bool {
    match source {
        Source::Resource(k) | Source::Copy { key: k, .. } | Source::Hak { key: k, .. } => {
            reads(k.restype)
        }
        Source::Instance { .. } | Source::Appearance { .. } => source.has_model(),
    }
}

/// The 2DAs an object's look reads (`mg_preview`: a creature's body,
/// its armor, robe, cloak, wings, and tail, an item's base item and
/// visual effects, a placeable's and a door's appearance), written into
/// the folder where the module or a hak changes them: without them, the
/// Viewer reads the game's rows.
pub const LOOK_TABLES: [&str; 19] = [
    "appearance",
    "gender",
    "phenotype",
    "racialtypes",
    "capart",
    "parts_chest",
    "parts_robe",
    "cloakmodel",
    "wingmodel",
    "tailmodel",
    "baseitems",
    "itempropdef",
    "iprp_visualfx",
    "visualeffects",
    "progfx",
    "placeables",
    "genericdoors",
    "doortypes",
    "replacetexture",
];

/// What a scratch folder holds: the item first, then what it is drawn
/// with.
#[derive(Debug, Default)]
pub struct Plan {
    /// Each file's name and bytes, and where it comes from.
    pub files: Vec<(String, String, Vec<u8>)>,
    /// What the item names and the load order lacks.
    pub missing: Vec<String>,
}

impl Plan {
    /// Its files' names, in order.
    pub fn names(&self) -> Vec<&str> {
        self.files.iter().map(|(n, _, _)| n.as_str()).collect()
    }
}

/// What the item is, for [`plan`].
#[derive(Debug)]
pub enum Item<'a> {
    /// A model, drawn as `preview` (its own model and what it names).
    Drawn(&'a mg_preview::Preview),
    /// A texture by name (its material, TXI, and what they name).
    Texture(&'a str),
    /// A walkmesh: itself alone.
    Alone,
}

/// The scratch folder's contents: `item` (its file's name and bytes,
/// written whatever layer it comes from, the game's too), the blueprints
/// made with it (`made`: a placed object's items), then each file the
/// load order `rm` gives for it that is not the game's own (the models,
/// walkmeshes, textures, and materials [`mg_preview::files::Gatherer`]
/// walks; and for an object, `wears` `Some`, the item blueprints a
/// creature names in it and the [`LOOK_TABLES`] a hak or the module
/// changes), read with `read` (the module's copy first, so that unsaved
/// edits are in).
pub fn plan(
    rm: &ResMan,
    item: (String, Vec<u8>),
    made: Vec<(String, Vec<u8>)>,
    what: Item<'_>,
    wears: Option<&[ResRef]>,
    read: &dyn Fn(&ResKey) -> Option<Vec<u8>>,
) -> Plan {
    let mut plan = Plan::default();
    let mut names: Vec<String> = vec![item.0.to_ascii_lowercase()];
    plan.files.push((item.0, "the editor".to_string(), item.1));
    for (name, data) in made {
        names.push(name.to_ascii_lowercase());
        plan.files.push((name, "made for the Viewer".to_string(), data));
    }
    let mut gather = mg_preview::files::Gatherer::new(rm);
    match what {
        Item::Drawn(preview) => gather.preview(preview),
        Item::Texture(name) => gather.add_texture(name),
        Item::Alone => {}
    }
    if let Some(wears) = wears {
        for r in wears {
            gather.add_file(*r, ResType::UTI);
        }
        for table in LOOK_TABLES {
            if let Some(r) = ResRef::cut(table) {
                gather.add_file(r, ResType::TWODA);
            }
        }
    }
    plan.missing = gather.missing().to_vec();
    for f in gather.into_files() {
        let name = f.key.to_string();
        if f.stock || names.contains(&name.to_ascii_lowercase()) {
            continue;
        }
        if let Some(data) = read(&f.key) {
            names.push(name.to_ascii_lowercase());
            plan.files.push((name, f.origin, data));
        }
    }
    plan
}

/// The item blueprints a creature names (`Equip_ItemList`'s
/// `EquippedRes`), which the Viewer reads by name from the folder.
pub fn worn(object: &Struct) -> Vec<ResRef> {
    let items = object.list("Equip_ItemList").unwrap_or_default();
    items.iter().filter_map(|i| i.resref("EquippedRes")).collect()
}

/// A GFF of blueprint type `restype` with `root`, as bytes.
pub fn blueprint_bytes(restype: ResType, root: Struct) -> Result<Vec<u8>, String> {
    let ext = restype.extension().unwrap_or_default().to_ascii_uppercase();
    let b = ext.as_bytes();
    let at = |i: usize| b.get(i).copied().unwrap_or(b' ');
    let mut gff = Gff::new([at(0), at(1), at(2), b' ']);
    gff.root = root;
    gff.to_bytes().map_err(|e| e.to_string())
}

/// Writes a plan into a new folder under `root` (`made`: this run's
/// count, for its name); the item's path.
pub fn write(root: &Path, made: u32, plan: &Plan) -> Result<PathBuf, String> {
    let dir = root.join(format!("{}-{made}", std::process::id()));
    let fail = |e: std::io::Error| format!("Could not write to {}: {e}", dir.display());
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(fail)?;
    }
    std::fs::create_dir_all(&dir).map_err(fail)?;
    for (name, _, data) in &plan.files {
        std::fs::write(dir.join(name), data).map_err(fail)?;
    }
    let item = plan.files.first().ok_or("Nothing to open")?;
    Ok(dir.join(&item.0))
}

/// Starts the Viewer on `file`, not waiting for it: its output goes
/// nowhere and a thread of its own reaps it when it ends.
pub fn start(launcher: &Launcher, file: &Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut child = Command::new(&launcher.program)
        .args(&launcher.args)
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Open in Moonglow Viewer: the item's scratch folder written, and the
/// Viewer started on the item. What goes wrong is said in the log.
pub(crate) fn open(app: &mut Moonglow, source: &Source) {
    let Some(launcher) = app.viewer.found.clone() else {
        return app.log.error("Open in Moonglow Viewer: Moonglow Viewer was not found");
    };
    let Some(root) = app.viewer.scratch.clone() else {
        return app.log.error("Open in Moonglow Viewer: no cache folder to write its files into");
    };
    let plan = match folder_plan(app, source) {
        Ok(plan) => plan,
        Err(e) => return app.log.error(format!("Open in Moonglow Viewer: {e}")),
    };
    app.viewer.made += 1;
    let file = match write(&root, app.viewer.made, &plan) {
        Ok(file) => file,
        Err(e) => return app.log.error(format!("Open in Moonglow Viewer: {e}")),
    };
    if let Err(e) = start(&launcher, &file) {
        let program = launcher.program.display();
        return app.log.error(format!("Moonglow Viewer could not start ({program}): {e}"));
    }
    let others = plan.files.len() - 1;
    let with = match others {
        0 => String::new(),
        1 => " with 1 file it is drawn with".to_string(),
        n => format!(" with {n} files it is drawn with"),
    };
    app.log.info(format!("Opened {source} in Moonglow Viewer{with}: {}", file.display()));
    if !plan.missing.is_empty() {
        app.log.warn(format!(
            "{source} names what is found nowhere (the Viewer draws it without them): {}",
            plan.missing.join(", ")
        ));
    }
}

/// The scratch folder's plan for a source, read as the editors have it.
pub(crate) fn folder_plan(app: &mut Moonglow, source: &Source) -> Result<Plan, String> {
    // (The editors' copies, which the files are read from.)
    if let Some(ws) = app.ws.as_mut() {
        ws.flush().map_err(|e| e.to_string())?;
    }
    if !source_readable(source) {
        return Err(format!("{source}: Moonglow Viewer can't open it"));
    }
    // Viewer reads the flag model directly. It cannot open UTW files.
    let flag;
    let source = if matches!(source, Source::Appearance { restype: ResType::UTW, .. }) {
        let model = crate::model_view::preview_of(app, source)?.base.model;
        let key = ResKey::parse(&model, ResType::MDL)
            .ok_or_else(|| format!("{model}: invalid flag model"))?;
        flag = Source::Resource(key);
        &flag
    } else {
        source
    };
    let game = app.game.clone().ok_or("No game data.")?;
    // (A hak's being edited: from the hak as it is now, over the rest.)
    let hak = match source {
        Source::Hak { hak, .. } => {
            let doc = app.haks.iter().position(|d| d.id == *hak).ok_or("The hak was closed")?;
            Some(crate::hak_view::resources(app, doc))
        }
        _ => None,
    };
    let rm: &ResMan = hak.as_deref().unwrap_or(&game.resman);
    let read = |k: &ResKey| source.data(app, k);
    let (item, made, object) = item_of(app, &game, source)?;
    let wears = object.as_ref().map(worn);
    let restype = source.key().map(|k| k.restype);
    let texture = source.key().map(|k| k.resref.to_string()).unwrap_or_default();
    let preview;
    let what = match restype {
        Some(ResType::TGA | ResType::DDS | ResType::PLT) => Item::Texture(&texture),
        Some(ResType::WOK | ResType::PWK | ResType::DWK) => Item::Alone,
        _ => {
            preview = crate::model_view::preview_of(app, source)?;
            Item::Drawn(&preview)
        }
    };
    Ok(plan(rm, item, made, what, wears.as_deref(), &read))
}

/// The item's file (its name and bytes), the blueprints made with it (a
/// placed object's items), and its fields where it is an object.
#[allow(clippy::type_complexity)]
fn item_of(
    app: &Moonglow,
    game: &mg_rules::GameData,
    source: &Source,
) -> Result<((String, Vec<u8>), Vec<(String, Vec<u8>)>, Option<Struct>), String> {
    match source {
        Source::Resource(key) | Source::Copy { key, .. } | Source::Hak { key, .. } => {
            let data = source.data(app, key).ok_or_else(|| format!("{key}: not found"))?;
            let object =
                matches!(key.restype, ResType::UTC | ResType::UTI | ResType::UTP | ResType::UTD)
                    .then(|| Gff::read(&data).ok().map(|g| g.root))
                    .flatten();
            Ok(((key.to_string(), data), Vec::new(), object))
        }
        Source::Appearance { restype, row } => {
            let (restype, object) = crate::appearance_gallery::object_of(*restype, *row)
                .ok_or_else(|| format!("{source}: no such appearance"))?;
            let table = match restype {
                ResType::UTP => "placeables",
                ResType::UTD => "genericdoors",
                _ => "appearance",
            };
            let ext = restype.extension().unwrap_or_default();
            let bytes = blueprint_bytes(restype, object.clone())?;
            Ok(((format!("{table}_{row}.{ext}"), bytes), Vec::new(), Some(object)))
        }
        Source::Instance { area, path } => {
            let ws = app.ws.as_ref().ok_or("No module open")?;
            let restype = crate::blueprint::instance_type(path)
                .ok_or_else(|| format!("{source}: not an object's entry"))?;
            let git = ResKey::new(*area, ResType::GIT);
            let data = ws.module.get(&git).ok_or_else(|| format!("{area}.git: not found"))?;
            let git = Gff::read(data).map_err(|e| format!("{area}.git: {e}"))?;
            let placed = path.get(&git.root).cloned().ok_or_else(|| format!("{source}: gone"))?;
            // As Add to Palette makes it, the items it holds with it, kept
            // out of the module.
            let module = &ws.module;
            let original = |k: ResKey| mg_module::gff_root(Some(module), game, &k);
            let taken = |k: &ResKey| module.contains(k) || game.resman.get(k).is_ok();
            let naming = module.project_file.naming_for(restype);
            let added = mg_module::palette_add::add_to_palette(
                game, restype, &placed, &original, &taken, &naming,
            )
            .ok_or_else(|| format!("{source}: no blueprint name is free"))?;
            let mut files = Vec::new();
            for (key, gff) in &added.blueprints {
                let bytes = gff.to_bytes().map_err(|e| format!("{key}: {e}"))?;
                files.push((key.to_string(), bytes));
            }
            let object = added.blueprints.first().map(|(_, g)| g.root.clone());
            let item = files.remove(0);
            Ok((item, files, object))
        }
    }
}

#[cfg(test)]
mod tests {
    use mg_resman::{LayerClass, MemContainer, priority};

    use super::*;

    fn linux(files: &[&str]) -> Environment {
        Environment {
            platform: Platform::Linux,
            path: Some("/usr/local/bin:/usr/bin".into()),
            home: Some("/home/b".into()),
            local_app_data: None,
            program_files: None,
            files: Some(files.iter().map(PathBuf::from).collect()),
            flatpak: false,
        }
    }

    fn program(found: Option<Launcher>) -> Option<String> {
        found.map(|l| {
            let mut words = vec![l.program.to_string_lossy().into_owned()];
            words.extend(l.args.iter().map(|a| a.to_string_lossy().into_owned()));
            // (Windows joins with \: the same path, said with /.)
            words.join(" ").replace('\\', "/")
        })
    }

    /// Linux: the Options path, then the PATH, then ~/.local/bin, then
    /// the Flatpak.
    #[test]
    fn linux_looks_in_order() {
        let all = [
            "/opt/v/moonglow-viewer",
            "/usr/bin/moonglow-viewer",
            "/home/b/.local/bin/moonglow-viewer",
        ];
        let mut env = linux(&all);
        env.flatpak = true;
        let options = Some(Path::new("/opt/v/moonglow-viewer"));
        assert_eq!(program(find(options, &env)).as_deref(), Some("/opt/v/moonglow-viewer"));
        assert_eq!(find(options, &env).unwrap().found, Found::Options);
        assert_eq!(program(find(None, &env)).as_deref(), Some("/usr/bin/moonglow-viewer"));
        // (The first folder of the PATH that has it.)
        env.files =
            Some(vec!["/usr/local/bin/moonglow-viewer".into(), "/usr/bin/moonglow-viewer".into()]);
        assert_eq!(program(find(None, &env)).as_deref(), Some("/usr/local/bin/moonglow-viewer"));
        env.files = Some(vec![all[2].into()]);
        let local = find(None, &env).unwrap();
        assert_eq!((local.program, local.found), (PathBuf::from(all[2]), Found::Installed));
        env.files = Some(Vec::new());
        assert_eq!(
            program(find(None, &env)).as_deref(),
            Some("flatpak run io.github.moonglow_toolset.MoonglowViewer")
        );
        env.flatpak = false;
        assert_eq!(find(None, &env), None);
    }

    /// An Options path that is no file finds nothing, whatever else is
    /// installed: the builder chose that one.
    #[test]
    fn a_missing_options_path_finds_nothing() {
        let env = linux(&["/usr/bin/moonglow-viewer"]);
        assert_eq!(find(Some(Path::new("/gone/moonglow-viewer")), &env), None);
    }

    /// Windows: the PATH's `moonglow-viewer.exe`, then the per-user
    /// install, then Program Files.
    #[test]
    fn windows_looks_in_order() {
        let local = PathBuf::from(r"C:\Users\b\AppData\Local");
        let pf = PathBuf::from(r"C:\Program Files");
        let per_user = local.join("Programs").join("Moonglow Viewer").join("moonglow-viewer.exe");
        let machine = pf.join("Moonglow Viewer").join("moonglow-viewer.exe");
        let tools = PathBuf::from(r"C:\Tools").join("moonglow-viewer.exe");
        let mut env = Environment {
            platform: Platform::Windows,
            path: Some(r"C:\Windows;C:\Tools".into()),
            home: Some(r"C:\Users\b".into()),
            local_app_data: Some(local),
            program_files: Some(pf),
            files: Some(vec![tools.clone(), per_user.clone(), machine.clone()]),
            flatpak: true,
        };
        assert_eq!(find(None, &env).map(|l| l.program), Some(tools));
        env.files = Some(vec![per_user.clone(), machine.clone()]);
        assert_eq!(find(None, &env).map(|l| l.program), Some(per_user));
        env.files = Some(vec![machine.clone()]);
        assert_eq!(find(None, &env).map(|l| l.program), Some(machine));
        // (No Flatpak on Windows, whatever it is told.)
        env.files = Some(Vec::new());
        assert_eq!(find(None, &env), None);
    }

    /// macOS: the PATH, then /Applications' app, then ~/Applications';
    /// an Options path may name the app.
    #[test]
    fn macos_looks_in_order() {
        let system = "/Applications/Moonglow Viewer.app/Contents/MacOS/moonglow-viewer";
        let user = "/Users/b/Applications/Moonglow Viewer.app/Contents/MacOS/moonglow-viewer";
        let mut env = Environment {
            platform: Platform::MacOs,
            path: Some("/opt/homebrew/bin:/usr/bin".into()),
            home: Some("/Users/b".into()),
            local_app_data: None,
            program_files: None,
            files: Some(vec![
                "/opt/homebrew/bin/moonglow-viewer".into(),
                system.into(),
                user.into(),
            ]),
            flatpak: false,
        };
        assert_eq!(program(find(None, &env)).as_deref(), Some("/opt/homebrew/bin/moonglow-viewer"));
        env.files = Some(vec![system.into(), user.into()]);
        assert_eq!(program(find(None, &env)).as_deref(), Some(system));
        env.files = Some(vec![user.into()]);
        assert_eq!(program(find(None, &env)).as_deref(), Some(user));
        let app = Path::new("/Users/b/Applications/Moonglow Viewer.app");
        assert_eq!(program(find(Some(app), &env)).as_deref(), Some(user));
    }

    /// The window's start: the folders earlier runs left go once they
    /// are a day old; newer ones (another Toolset's, still open in its
    /// Viewer) stay.
    #[test]
    fn cleaning_up_at_start_deletes_old_scratch_folders() {
        let root = mg_testkit::test_output().join("open-in-viewer-clean");
        let _ = std::fs::remove_dir_all(&root);
        for name in ["100-1", "100-2", "200-1"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
            std::fs::write(root.join(name).join("x.mdl"), b"x").unwrap();
        }
        assert_eq!(clean_scratch(&root, SCRATCH_KEPT), 0, "all new: kept");
        // (Half a day on: still kept; two days on: all gone. A folder's
        // own time can't be set on Windows, so the clock moves instead.)
        let now = std::time::SystemTime::now();
        assert_eq!(clean_scratch_at(&root, SCRATCH_KEPT, now + SCRATCH_KEPT / 2), 0);
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 3);
        assert_eq!(clean_scratch_at(&root, SCRATCH_KEPT, now + 2 * SCRATCH_KEPT), 3);
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
        // (A cache with no such folder yet: nothing to do.)
        assert_eq!(clean_scratch(&root.join("none"), SCRATCH_KEPT), 0);
    }

    const MODEL: &str = "newmodel mg_rock\nsetsupermodel mg_rock NULL\nclassification Character\n\
        setanimationscale 1\nbeginmodelgeom mg_rock\nnode dummy mg_rock\n  parent NULL\nendnode\n\
        node trimesh box\n  parent mg_rock\n  bitmap mg_stone\n  verts 3\n    0 0 0\n    1 0 0\n    \
        0 1 0\n  faces 1\n    0 1 2 1 0 0 0 0\nendnode\nendmodelgeom mg_rock\ndonemodel mg_rock\n";

    fn key(name: &str) -> ResKey {
        ResKey::from_filename(name).unwrap()
    }

    /// A hak's model and texture and its placeables.2da over the game's,
    /// and the game's own appearance.2da and a texture.
    fn load_order() -> ResMan {
        let mut hak = MemContainer::new();
        hak.insert(key("mg_rock.mdl"), MODEL.as_bytes());
        hak.insert(key("mg_rock.pwk"), &b"pwk"[..]);
        hak.insert(key("mg_stone.tga"), &b"tga"[..]);
        hak.insert(key("mg_stone.txi"), &b"envmaptexture mg_sky\n"[..]);
        hak.insert(key("placeables.2da"), &b"2DA V2.0\n\n Label ModelName\n0 Rock mg_rock\n"[..]);
        hak.insert(key("mg_ring.uti"), &b"uti"[..]);
        let mut stock = MemContainer::new();
        stock.insert(key("mg_sky.tga"), &b"tga"[..]);
        stock.insert(key("appearance.2da"), &b"2DA V2.0\n"[..]);
        stock.insert(key("nw_it_torch.uti"), &b"uti"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        rm.add(priority::KEY, "base", LayerClass::Key, stock);
        rm
    }

    fn read_from(rm: &ResMan) -> impl Fn(&ResKey) -> Option<Vec<u8>> + '_ {
        |k| rm.get(k).ok().map(|d| d.into_owned())
    }

    /// A model: itself, its walkmesh, the hak's texture and TXI; not the
    /// game's texture the TXI names, nor a table (no object's look).
    #[test]
    fn a_model_s_folder_has_its_hak_files() {
        let rm = load_order();
        let preview = mg_preview::Preview::model("mg_rock");
        let item = ("mg_rock.mdl".to_string(), MODEL.as_bytes().to_vec());
        let plan = plan(&rm, item, Vec::new(), Item::Drawn(&preview), None, &read_from(&rm));
        assert_eq!(plan.names(), ["mg_rock.mdl", "mg_rock.pwk", "mg_stone.tga", "mg_stone.txi"]);
        assert_eq!(plan.files[0].1, "the editor");
        assert_eq!(plan.files[2].1, "hak:mg");
    }

    /// A blueprint: the editor's copy (an unsaved edit) in place of the
    /// load order's, and the hak's item blueprint it wears; the game's
    /// own item left out.
    #[test]
    fn a_blueprint_s_folder_has_the_editor_s_copy_and_its_items() {
        let rm = load_order();
        let mut fields = Struct::default();
        fields.set("Tag", mg_gff::Value::String("EDITED".into()));
        let mut items = Vec::new();
        for r in ["mg_ring", "nw_it_torch"] {
            let mut i = Struct::default();
            i.set("EquippedRes", mg_gff::Value::resref(ResRef::from_str(r).unwrap()));
            items.push(i);
        }
        fields.set("Equip_ItemList", mg_gff::Value::List(items));
        let bytes = blueprint_bytes(ResType::UTC, fields.clone()).unwrap();
        let preview = mg_preview::Preview::model("mg_rock");
        let item = ("mg_guard.utc".to_string(), bytes.clone());
        let wears = worn(&fields);
        let plan =
            plan(&rm, item, Vec::new(), Item::Drawn(&preview), Some(&wears), &read_from(&rm));
        assert!(plan.names().contains(&"mg_ring.uti"), "{:?}", plan.names());
        assert!(!plan.names().contains(&"nw_it_torch.uti"));
        // (The hak's table its look may read; the game's own left out.)
        assert!(plan.names().contains(&"placeables.2da"));
        assert!(!plan.names().contains(&"appearance.2da"));
        let written = Gff::read(&plan.files[0].2).unwrap();
        assert_eq!(written.file_type, *b"UTC ");
        assert_eq!(written.root.string("Tag"), Some(&b"EDITED"[..]));
    }

    #[test]
    fn a_waypoint_appearance_opens_its_flag_model_in_viewer() {
        let mut rm = load_order();
        let mut flags = MemContainer::new();
        flags.insert(
            key("waypoint.2da"),
            &b"2DA V2.0\n\n LABEL RESREF STRREF\n0 Test mg_rock ****\n"[..],
        );
        rm.add(priority::HAK_USER, "flags", LayerClass::Erf, flags);
        let tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.game = Some(std::sync::Arc::new(mg_rules::GameData::new(rm, tlk)));
        let flag = Source::Appearance { restype: ResType::UTW, row: 0 };
        let plan = folder_plan(&mut app, &flag).unwrap();
        assert_eq!(plan.names()[0], "mg_rock.mdl");
        assert!(plan.names().contains(&"mg_stone.tga"));
        let invalid = Source::Appearance { restype: ResType::UTW, row: 256 };
        assert!(folder_plan(&mut app, &invalid).is_err());
    }

    /// An appearance row: a blueprint made for it names the row; a
    /// texture opens with its own TXI, a walkmesh alone.
    #[test]
    fn an_appearance_row_and_a_texture_and_a_walkmesh() {
        let rm = load_order();
        let (restype, object) = crate::appearance_gallery::object_of(ResType::UTC, 7).unwrap();
        let bytes = blueprint_bytes(restype, object).unwrap();
        let read = Gff::read(&bytes).unwrap();
        assert_eq!(read.file_type, *b"UTC ");
        assert_eq!(read.root.integer("Appearance_Type"), Some(7));
        let tex = plan(
            &rm,
            ("mg_stone.tga".into(), b"tga".to_vec()),
            Vec::new(),
            Item::Texture("mg_stone"),
            None,
            &read_from(&rm),
        );
        assert_eq!(tex.names(), ["mg_stone.tga", "mg_stone.txi"]);
        let wok = plan(
            &rm,
            ("mg_rock.pwk".into(), b"pwk".to_vec()),
            Vec::new(),
            Item::Alone,
            None,
            &read_from(&rm),
        );
        assert_eq!(wok.names(), ["mg_rock.pwk"]);
    }

    /// Writing: a folder of the process's own under the root, the item's
    /// path returned.
    #[test]
    fn a_plan_is_written_into_a_new_folder() {
        let root = mg_testkit::test_output().join("open-in-viewer-write");
        let _ = std::fs::remove_dir_all(&root);
        let plan = Plan {
            files: vec![
                ("a.mdl".into(), "the editor".into(), b"m".to_vec()),
                ("a.tga".into(), "hak:x".into(), b"t".to_vec()),
            ],
            missing: Vec::new(),
        };
        let item = write(&root, 3, &plan).unwrap();
        assert_eq!(item, root.join(format!("{}-3", std::process::id())).join("a.mdl"));
        assert_eq!(std::fs::read(item.with_file_name("a.tga")).unwrap(), b"t");
    }
}
