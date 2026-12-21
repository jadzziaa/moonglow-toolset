//! Plugins in the Plugins tab: those installed in Moonglow's plugins folder,
//! which of them are enabled, their commands (run as jobs, their edits one
//! undoable command) and their checks (run with Verify Module).
//!
//! An installed plugin starts disabled. Its script runs in the Luau
//! sandbox. It can read the open module and the game data, hand back
//! edits, write to the log and ask questions in the job's window.
//!
//! A project's own plugins (`plugins/` of its checkout) are listed beside
//! those installed, and run only once the user allows them: when the
//! project is opened, Moonglow asks about each it has no answer for, or
//! that changed since it was allowed. A plugin's settings are edited in a
//! form of their own, and kept where each one's scope says.
//!
//! A plugin whose code is an external program, installed or the project's,
//! needs a permission of its own on top ([`crate::plugin_programs`]).

use mg_uikit::Controls as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use mg_edit::Command;
use mg_module::project_file::ProjectFile;
use mg_plugin::Found;
use mg_plugin::{
    Answer, Existing, FieldKind, Host, Input, Outcome, Package, Plugin, PluginError, Question,
};

use crate::jobs::{Context, Progress};
use crate::{Action, Level, Moonglow};

/// A plugin found in the plugins folder: read, or why it could not be.
#[derive(Debug, Clone)]
pub struct Installed {
    pub dir: PathBuf,
    pub plugin: Result<Plugin, String>,
    /// Installed from an archive (Install from File): Moonglow's to
    /// replace and remove. Else it was put there by hand, and is not.
    pub from_archive: bool,
    /// One of the open project's own plugins (its `plugins/`): it runs
    /// only as the user allowed it, and is not Moonglow's to remove.
    pub project: bool,
    /// It has tests of its own (`tests/*.toml`), as its folder had them
    /// when it was read: the Plugins tab's Run Tests. (Looked for in
    /// its folder every frame the tab was drawn.)
    pub has_tests: bool,
}

impl Installed {
    /// A plugin's folder as it was read.
    fn read(dir: PathBuf, plugin: Result<Plugin, String>, project: bool) -> Installed {
        let from_archive = !project && mg_plugin::from_archive(&dir);
        let has_tests = plugin.as_ref().is_ok_and(|p| !mg_plugin::test_files(p).is_empty());
        Installed { dir, plugin, from_archive, project, has_tests }
    }
}

/// A plugin's settings in their form: whose, and the values in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsForm {
    pub plugin: String,
    pub values: std::collections::BTreeMap<String, mg_plugin::SettingValue>,
}

/// How many previews a plugin supplies values for, and what remains to be drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreviewStatus {
    pub contributing: usize,
    pub pending: usize,
    pub deferred: usize,
    pub failed: usize,
    pub error: Option<String>,
    pub shaders: bool,
}

/// The plugins as the Plugins tab has them.
#[derive(Debug, Default)]
pub struct Plugins {
    pub installed: Vec<Installed>,
    /// Active providers by plugin ID, even with previews or Shaders switched off.
    pub preview_status: BTreeMap<String, PreviewStatus>,
    /// Plugin IDs whose failed previews the builder asked to retry.
    pub preview_retry: Vec<String>,
    /// The console's code, and what its last run said.
    pub console: String,
    pub console_output: Vec<(Level, String)>,
    /// Answers for what the next plugin asks, in order, where there is no
    /// window to ask in (`None`: closed unanswered).
    pub answers: VecDeque<Option<Answer>>,
    /// Where a running plugin's question waits for its answer.
    ask: Option<Arc<Ask>>,
    /// The form being filled: the question it belongs to, and its values.
    form: Option<(Question, Vec<serde_json::Value>)>,
    /// An archive chosen to install whose plugin is installed already:
    /// asked before it is replaced; and, of an archive of several, those
    /// to ask about after it.
    pub replace: Option<Replace>,
    pub replace_next: VecDeque<Replace>,
    /// What the last install or removal came to, shown in the window.
    pub install_note: Option<(Level, String)>,
    /// A plugin chosen to remove: asked before its folder is deleted.
    pub remove: Option<Remove>,
    /// What happened that enabled plugins act on, each run as a job when
    /// no other is running: the plugin's id, its event's id, the event.
    events: VecDeque<(String, String, mg_plugin::Event)>,
    /// The module as it was last saved or opened, to tell what a save
    /// changed.
    pub(crate) saved: Option<mg_module::Module>,
    /// A save held for what the plugins said of it (`resource-saving`).
    pub save: crate::plugin_events::SaveState,
    /// What each plugin's events were allowed (a folder chosen, a yes to
    /// writing into it), by the plugin as its grants are kept
    /// ([`grants_name`]: its id with its code's digest and its folder, so
    /// that other code under the same id asks again): an event that comes
    /// again does not ask again. Kept between
    /// runs in the settings (`plugin_grants`).
    granted: std::collections::HashMap<String, Granted>,
    /// An event's job ran since what was allowed was last put into the
    /// settings.
    grants_to_keep: bool,
    /// The project's plugins the user is being asked about (their ids),
    /// in the question that comes when the project is opened. Emptied
    /// when each is answered, or all are put off (Decide Later).
    pub project_asking: Vec<String>,
    /// The project's plugins put off with Decide Later, each as it was
    /// then (its id and digest): not asked about again when the plugins
    /// are read again for a change in their folder, until the project is
    /// next opened or the plugin itself changes.
    put_off: Vec<(String, Option<String>)>,
    /// The external programs' permissions, and the questions about them.
    pub programs: crate::plugin_programs::Programs,
    /// A plugin's settings being edited.
    pub settings_form: Option<SettingsForm>,
    /// The plugins' lines in the Status Bar (`ctx.ui:status`).
    pub(crate) statuses: Statuses,
    /// What the job that just ended set, until it is kept.
    last_set: Option<Vec<mg_plugin::SettingWrite>>,
    /// A finished plugin's command held for a Protected Area answer, with
    /// the haks and settings waiting on its outcome.
    pending_apply: Option<PendingPluginApply>,
    /// What the user answered about projects' own plugins, as kept in
    /// Moonglow's own folder ([`Moonglow::plugin_answers`]).
    pub trust_answers: mg_plugin::project::Answers,
    /// The project's root and that root canonical, as its plugins were
    /// read (the trust answers are kept by the canonical path).
    project_root: Option<(std::path::PathBuf, std::path::PathBuf)>,
    /// The haks plugins' commands wrote, by the step of Undo of the
    /// command's edits: Undo takes them back, Redo writes them again.
    pub(crate) hak_steps: Vec<(u64, Vec<mg_plugin::HakWritten>)>,
    /// The project's plugins' folder as it was when its plugins were read
    /// (each file's path, size and time), to see that it changed.
    project_stamp: Option<u64>,
    /// The pane last clicked in, whose selection a command from the
    /// Plugins menu, Quick Open or a key runs on.
    pub pane: Option<Pane>,
    /// The open panels (API 0.6), by plugin and panel id: what each
    /// showed last, and its render under way.
    pub panels: std::collections::HashMap<(String, String), crate::plugin_kinds::PanelState>,
    /// The panels shown as pages of Properties (API 0.15), by plugin,
    /// panel and the objects or blueprints the page shows: each as a
    /// pane's, and when it was last drawn (one out of sight keeps what it
    /// showed for `plugin_kinds::PAGE_KEPT`, then is forgotten).
    pub pages:
        std::collections::HashMap<crate::plugin_kinds::PageKey, crate::plugin_kinds::PageState>,
    /// The pass the pages were last looked at in (`panels_frame`).
    pub(crate) pages_pass: u64,
    /// What the layers add to the areas' views.
    pub layers: crate::layers::Layers,
    /// Text a command copied, until the next frame puts it on the
    /// clipboard.
    pub(crate) copied: Option<String>,
    /// Bumped when installed plugins, project root, or trust changes.
    plugins_gen: u64,
    /// Cached enabled-plugin commands `(cache_key, all, menu)`.
    #[allow(clippy::type_complexity)]
    commands_cache: RefCell<Option<(u64, Arc<[PluginCommand]>, Arc<[PluginCommand]>)>>,
    /// Cached parsed `user.toml` plugin settings `(path, len_and_mtime, values)`.
    #[allow(clippy::type_complexity)]
    user_settings_cache: RefCell<
        Option<(
            PathBuf,
            (u64, Option<std::time::SystemTime>),
            Arc<BTreeMap<String, BTreeMap<String, serde_json::Value>>>,
        )>,
    >,
}

impl Plugins {
    /// How many plugins' events wait to run (the tests': a save's event is
    /// queued only once its haks are written).
    #[doc(hidden)]
    pub fn events_waiting(&self) -> usize {
        self.events.len()
    }

    /// Whether the project's plugins were read for the project at `root`.
    pub(crate) fn read_for(&self, root: Option<&Path>) -> bool {
        root.is_some() && self.project_root.as_ref().map(|(r, _)| r.as_path()) == root
    }
}

/// A pane whose selection a plugin's command may run on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Tree,
    Palette,
    Area(mg_core::ResRef),
}

/// The most seconds the handlers of an event that runs at once may be
/// given.
const MOST_EVENT_SECONDS: u32 = 120;

/// What a folder of plugins holds, as a number that changes when a file
/// in it is added, removed, written or renamed (none: no such folder).
/// Of the files a plugin's digest reads (`mg_plugin`'s rule for a
/// plugin's files): no hidden entries or links, nor a plugin's own
/// `tests/`. (A plugin's fixtures, an unpacked module's thousands of
/// files, and a nested checkout's `.git` were walked every few seconds
/// on the window's thread, and a change in them read the plugins again.)
fn folder_stamp(dir: &Path) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut todo = vec![(dir.to_path_buf(), 0)];
    let mut seen = 0usize;
    std::fs::metadata(dir).ok()?;
    while let Some((d, depth)) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            seen += 1;
            // (A plugin is a few files: a folder of thousands is no plugins'.)
            if seen > 20_000 {
                return Some(h.finish());
            }
            let Ok(kind) = e.file_type() else { continue };
            let name = e.file_name();
            if name.to_string_lossy().starts_with('.') || kind.is_symlink() {
                continue;
            }
            // (A plugin's folder is one level in: its `tests` are its
            // author's.)
            if kind.is_dir() && depth == 1 && name == "tests" {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            e.path().hash(&mut h);
            // (A folder by its name alone: its size and time change with
            // what is left out here, and what it holds is gone through.)
            if m.is_dir() {
                if depth < 8 {
                    todo.push((e.path(), depth + 1));
                }
                continue;
            }
            m.len().hash(&mut h);
            m.modified().ok().hash(&mut h);
        }
    }
    Some(h.finish())
}

/// Answers remembered, by question.
type Granted = Arc<Mutex<std::collections::HashMap<String, Answer>>>;

/// A plugin as its grants are kept under: its id, its code's digest
/// ([`Plugin::code_digest`]) and its folder, a project's or an installed
/// one's alike. Other code asks again (a project's plugin pulled, an
/// installed one edited by hand under the same version), and so does
/// another folder's of the same code (another project's).
fn grants_name(p: &Plugin) -> String {
    let digest = p.code_digest().unwrap_or_else(|| "unread".into());
    let dir = p.dir.canonicalize().unwrap_or_else(|_| p.dir.clone());
    format!("{} {digest} {}", p.manifest.id, dir.display())
}

/// What an installed plugin's grants were kept under before Moonglow
/// 4.0.0: its id and version (none for a project's, nor for an external
/// program, which no Moonglow before ran).
fn old_grants_name(p: &Plugin) -> Option<String> {
    (!p.is_project() && !p.manifest.is_external())
        .then(|| format!("{} {}", p.manifest.id, p.manifest.version))
}

/// Moves what the settings keep under `old` to `name`, once: what is kept
/// under `old` is taken out whether or not it is carried over (`name` has
/// grants of its own already), so it is never carried over again, to
/// other code.
fn carry_grants(kept: &mut Vec<(String, String, String)>, old: &str, name: &str) {
    if kept.iter().any(|(p, _, _)| p == name) {
        kept.retain(|(p, _, _)| p != old);
        return;
    }
    for (p, _, _) in kept.iter_mut().filter(|(p, _, _)| p == old) {
        *p = name.to_string();
    }
}

/// What the settings keep of what `plugin` ([`grants_name`]) was allowed.
fn kept_grants(
    kept: &[(String, String, String)],
    plugin: &str,
) -> std::collections::HashMap<String, Answer> {
    (kept.iter().filter(|(p, _, _)| p == plugin))
        .filter_map(|(_, question, answer)| {
            let answer = match answer.strip_prefix("path:") {
                Some(path) => Answer::Path(path.into()),
                None if answer == "yes" => Answer::Yes,
                None => return None,
            };
            Some((question.clone(), answer))
        })
        .collect()
}

/// Puts what `plugin` was allowed into the settings' list, in place of
/// what was there of it; whether the list changed.
fn keep_grants(
    kept: &mut Vec<(String, String, String)>,
    plugin: &str,
    granted: &std::collections::HashMap<String, Answer>,
) -> bool {
    let mut now: Vec<(String, String, String)> = granted
        .iter()
        .filter_map(|(question, answer)| {
            let answer = match answer {
                Answer::Yes => "yes".to_string(),
                Answer::Path(p) => format!("path:{}", p.display()),
                _ => return None,
            };
            Some((plugin.to_string(), question.clone(), answer))
        })
        .collect();
    now.sort();
    let mut before: Vec<_> = kept.iter().filter(|(p, _, _)| p == plugin).cloned().collect();
    before.sort();
    if before == now {
        return false;
    }
    kept.retain(|(p, _, _)| p != plugin);
    kept.extend(now);
    true
}

/// An installed plugin waiting for a yes to be removed.
#[derive(Debug, Clone)]
pub struct Remove {
    pub dir: PathBuf,
    /// Its name and version (its folder's name, if its manifest does not
    /// read).
    pub name: String,
    pub id: Option<String>,
}

/// A plugin's archive waiting for a yes to replace the one installed.
#[derive(Debug, Clone)]
pub struct Replace {
    pub package: Package,
    /// The archive's file name.
    pub file: String,
    /// The version installed (empty if its manifest does not read).
    pub installed: String,
}

/// A command a plugin adds, as the menus, the keys and Quick Open
/// show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginCommand {
    pub plugin: String,
    pub plugin_name: String,
    pub command: String,
    pub title: String,
    pub hint: String,
    /// The id its keys are kept under: the plugin's id, a slash, its own.
    pub key_id: String,
    /// The key its manifest asks for.
    pub key: Option<String>,
    /// What it is for: the right-click menus it is in (none: the Plugins
    /// menu alone).
    pub targets: Vec<mg_plugin::Target>,
    /// The submenus it is in, in every menu it is in (API 0.7's `menu`).
    pub menu: Vec<String>,
}

impl PluginCommand {
    /// Whether it is for every one of `kinds` (and there are some): a
    /// right-click menu on them has it. A kind is what the menu is on (a
    /// placed object `Placed`, a blueprint `Blueprint`), which a command
    /// for both takes ([`mg_plugin::Target::takes`]).
    pub fn fits(&self, kinds: &[mg_plugin::Target]) -> bool {
        !kinds.is_empty() && kinds.iter().all(|k| self.targets.iter().any(|t| t.takes(*k)))
    }

    /// Its title after the submenus it is in (`Make › Crafting ›
    /// Workbench…`): how Quick Open and Options › Keyboard name
    /// it, where it is found by name.
    pub fn path_title(&self) -> String {
        mg_plugin::path_title(&self.menu, &self.title)
    }
}

/// The kinds of what is selected, as a menu on them has commands for
/// ([`PluginCommand::fits`]); none where one of them is of no kind.
pub(crate) fn kinds_of(selected: &[mg_plugin::Selected]) -> Vec<mg_plugin::Target> {
    let mut kinds: Vec<mg_plugin::Target> =
        selected.iter().map(|s| s.target()).collect::<Option<_>>().unwrap_or_default();
    kinds.sort();
    kinds.dedup();
    kinds
}

/// What a place in a resource is, as a plugin's selection: an object
/// placed in an area (a GIT's list item), an area, a blueprint or another
/// resource of an editor of its own (Find References' and Advanced
/// Search's rows).
pub(crate) fn selected_at(key: mg_resman::ResKey, path: &mg_edit::GffPath) -> mg_plugin::Selected {
    use mg_core::ResType;
    use mg_plugin::Selected;
    match (key.restype, path.0.first()) {
        (ResType::GIT, Some(mg_edit::Step::Item(list, index))) => {
            match mg_area::ObjectKind::from_list(list) {
                Some(kind) => Selected::Object { area: key.resref, kind, index: *index },
                None => Selected::Area(key.resref),
            }
        }
        (ResType::ARE | ResType::GIT | ResType::GIC, _) => Selected::Area(key.resref),
        (t, _) if mg_area::ObjectKind::from_restype(t).is_some() => Selected::Blueprint(key),
        _ => Selected::Resource(key),
    }
}

/// What a tab edits, as a plugin's selection: the object, blueprint or
/// area of a Properties tab, docked or floating (each of several edited
/// together), or the resource of another editor; none for the rest.
pub(crate) fn tab_selection(tab: &crate::Tab) -> Vec<mg_plugin::Selected> {
    use crate::Tab;
    use mg_plugin::Selected;
    let root = mg_edit::GffPath::root();
    let object = |area: mg_core::ResRef, path: &mg_edit::GffPath| {
        Some(crate::plugins::selected_at(mg_resman::ResKey::new(area, mg_core::ResType::GIT), path))
            .filter(|s| matches!(s, Selected::Object { .. }))
    };
    match tab {
        Tab::Blueprint(key) => vec![Selected::Blueprint(*key)],
        Tab::Blueprints(keys) => keys.iter().map(|k| Selected::Blueprint(*k)).collect(),
        Tab::Instance { area, path } => object(*area, path).into_iter().collect(),
        Tab::Instances { objects } => objects.iter().filter_map(|(a, p)| object(*a, p)).collect(),
        Tab::Area(area) | Tab::AreaProperties(area) => vec![Selected::Area(*area)],
        Tab::AreasProperties(areas) => areas.iter().map(|a| Selected::Area(*a)).collect(),
        // (A NUI designer's source group: its design's window, M4's U19
        // review.)
        Tab::Script(key)
        | Tab::Dialog(key)
        | Tab::Nui(key)
        | Tab::NuiSource(key)
        | Tab::Gff(key) => {
            vec![selected_at(*key, &root)]
        }
        Tab::ModuleProperties => vec![Selected::Resource(
            mg_core::ResRef::from_str("module")
                .map(|r| mg_resman::ResKey::new(r, mg_core::ResType::IFO))
                .unwrap_or_else(|_| unreachable!()),
        )],
        _ => Vec::new(),
    }
}

/// The plugins' commands for `selected` in a right-click menu (as
/// [`menu_commands`]), the one chosen run on it.
pub(crate) fn menu_on(
    ui: &mut egui::Ui,
    commands: &[PluginCommand],
    selected: &[mg_plugin::Selected],
    actions: &mut Vec<Action>,
) {
    if let Some(i) = menu_commands(ui, commands, &kinds_of(selected)) {
        actions.push(run_on(&commands[i], selected.to_vec()));
    }
}

/// The plugins' commands for what a right-click menu is on (`kinds`),
/// the rows of the menu's Plugins group (`MenuGroup::Plugins`, which the
/// kit sets apart: after the menu's own commands, above Delete, Variables
/// and Properties): the one chosen, by its place in `commands`. They
/// draw no separator of their own.
pub(crate) fn menu_commands(
    ui: &mut egui::Ui,
    commands: &[PluginCommand],
    kinds: &[mg_plugin::Target],
) -> Option<usize> {
    let fitting: Vec<(usize, &PluginCommand)> =
        commands.iter().enumerate().filter(|(_, c)| c.fits(kinds)).collect();
    if fitting.is_empty() {
        return None;
    }
    let mut chosen = None;
    nested_commands(ui, &fitting, 0, &mut chosen);
    chosen
}

/// `commands` at `depth` of their submenus: each without a submenu there
/// a button, each submenu once (where its first command is), holding
/// those that name it, in their order.
fn nested_commands(
    ui: &mut egui::Ui,
    commands: &[(usize, &PluginCommand)],
    depth: usize,
    chosen: &mut Option<usize>,
) {
    let mut made: Vec<&str> = Vec::new();
    for &(i, c) in commands {
        let Some(name) = c.menu.get(depth) else {
            let tip = match c.hint.as_str() {
                "" => format!("A command of the plugin {}", c.plugin_name),
                hint => format!("{hint}\nA command of the plugin {}", c.plugin_name),
            };
            if ui.button(&c.title).on_hover_text(tip).clicked() {
                *chosen = Some(i);
                ui.close();
            }
            continue;
        };
        if made.contains(&name.as_str()) {
            continue;
        }
        made.push(name);
        let inside: Vec<(usize, &PluginCommand)> =
            commands.iter().filter(|(_, d)| d.menu.get(depth) == Some(name)).copied().collect();
        mg_uikit::menu_button(ui, name, |ui| {
            mg_uikit::menu_rows(ui);
            nested_commands(ui, &inside, depth + 1, chosen)
        });
    }
}

/// The action that runs `command` on `selected` (what its menu was opened
/// on).
pub(crate) fn run_on(command: &PluginCommand, selected: Vec<mg_plugin::Selected>) -> Action {
    Action::RunPluginCommand {
        plugin: command.plugin.clone(),
        command: command.command.clone(),
        selected,
        values: Default::default(),
        open: None,
    }
}

/// Where the answers about projects' own plugins are kept: a file of
/// Moonglow's own data folder (`mg` reads the same), never a project's.
pub fn answers_path() -> Option<PathBuf> {
    mg_plugin::project::answers_path()
}

/// Where the values of plugins' settings of scope `user` are kept, which
/// `mg` reads and keeps too: `plugin-settings.json` beside the plugins.
pub fn values_path() -> Option<PathBuf> {
    mg_plugin::settings::user_path()
}

/// The plugins enabled now, for a crash report (the panic hook reads it).
static ENABLED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The ids of the plugins enabled when this is called.
pub fn enabled_now() -> Vec<String> {
    ENABLED.lock().map(|e| e.clone()).unwrap_or_default()
}

/// A question a plugin's job waits on, and its answer.
#[derive(Debug, Default)]
struct Ask {
    /// The question, and once it is given the answer (`None`: closed).
    state: Mutex<(Option<Question>, Option<Option<Answer>>)>,
    changed: Condvar,
}

impl Ask {
    /// Asks, on the job's thread, and waits for the window to answer (or
    /// for the job to be called off).
    fn ask(&self, question: Question, progress: &Progress) -> Option<Answer> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        *state = (Some(question), None);
        loop {
            if let Some(answer) = state.1.take() {
                state.0 = None;
                return answer;
            }
            if progress.cancelled() {
                state.0 = None;
                return None;
            }
            let wait = self.changed.wait_timeout(state, Duration::from_millis(100));
            state = wait.unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    fn pending(&self) -> Option<Question> {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0.clone()
    }

    fn answer(&self, answer: Option<Answer>) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).1 = Some(answer);
        self.changed.notify_all();
    }
}

/// What a plugin's question was answered with, once it was (`None` inside:
/// closed, or called off): [`Moonglow::ask_for_tests_late`].
#[doc(hidden)]
pub type Answered = Arc<Mutex<Option<Option<Answer>>>>;

/// A plugin run's finished edits waiting for the builder's answer on a
/// protected area (`claims::protected_window`).
struct PendingPluginApply {
    plugin: Option<Plugin>,
    name: String,
    title: String,
    console: bool,
    cmd: Command,
    resources: usize,
    written: Vec<mg_plugin::HakWritten>,
    settings: Option<Vec<mg_plugin::SettingWrite>>,
    /// The claims table's cells it set, written once its edits go in.
    claims: Vec<mg_plugin::ClaimWrite>,
}

impl std::fmt::Debug for PendingPluginApply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingPluginApply")
            .field("name", &self.name)
            .field("title", &self.title)
            .field("resources", &self.resources)
            .finish_non_exhaustive()
    }
}

/// Validation errors for every usable setting in `values`.
fn settings_errors(
    p: &Plugin,
    values: &std::collections::BTreeMap<String, mg_plugin::SettingValue>,
    has_project: bool,
) -> Vec<(String, String)> {
    let mut errors = Vec::new();
    for d in &p.manifest.settings {
        if d.scope.in_project() && !has_project {
            continue;
        }
        let v = tidy(values.get(&d.id).unwrap_or(&d.default));
        if let Err(why) = d.check(&v) {
            errors.push((d.shown().to_string(), why));
        }
    }
    errors
}

impl Moonglow {
    /// A plugin's question asked in the job's window, as a running
    /// plugin's thread asks it, by a job of its own: for the tests of the
    /// dialog pattern (M4's U27), which hold each kind of question to it.
    /// The job's thread asks `late` after it starts and ending `ends_late` after it is answered (as a slow
    /// machine's thread does: Windows CI's asked after the dialog tests
    /// had looked, and once ended after they had looked for the window to
    /// go).
    #[doc(hidden)]
    pub fn ask_for_tests_late(
        &mut self,
        question: Question,
        late: Duration,
        ends_late: Duration,
    ) -> Answered {
        let ask = Arc::new(Ask::default());
        self.plugins.ask = Some(ask.clone());
        self.plugins.form = None;
        let answered = Answered::default();
        let out = answered.clone();
        self.start_job_for_tests("Plugin Question", move |progress| {
            std::thread::sleep(late);
            let answer = ask.ask(question, progress);
            std::thread::sleep(ends_late);
            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(answer);
        });
        answered
    }

    /// Whether a plugin's question is waiting in the job's window (asked
    /// by the job's thread, not answered yet): for a test to wait for it.
    #[doc(hidden)]
    pub fn question_waiting(&self) -> bool {
        self.plugins.ask.as_ref().is_some_and(|a| a.pending().is_some())
    }
}

/// What a plugin logged, to put into the window's log when its job ends.
type Logged = Arc<Mutex<Vec<(mg_plugin::Level, String)>>>;

/// What a command copied last (`ctx.ui:copy`).
type Copied = Arc<Mutex<Option<String>>>;

/// The plugins' lines in the Status Bar (`ctx.ui:status`; API 0.13): by
/// the plugin's id, its name and its line. Shared with the jobs, so that
/// a line set in a long job shows while it runs.
pub(crate) type Statuses = Arc<Mutex<std::collections::BTreeMap<String, (String, String)>>>;

/// Sets (or, with none, takes away) a plugin's Status Bar line.
pub(crate) fn set_status(statuses: &Statuses, plugin: &str, name: &str, text: Option<&str>) {
    let mut all = statuses.lock().unwrap_or_else(|e| e.into_inner());
    match text {
        Some(t) => {
            all.insert(plugin.to_string(), (name.to_string(), t.to_string()));
        }
        None => {
            all.remove(plugin);
        }
    }
}

/// A job as a plugin's host.
struct JobHost {
    progress: Arc<Progress>,
    log: Logged,
    ask: Option<Arc<Ask>>,
    answers: RefCell<VecDeque<Option<Answer>>>,
    /// An event's job: what was allowed before is not asked again.
    granted: Option<Granted>,
    copied: Copied,
    statuses: Statuses,
}

impl Host for JobHost {
    /// (Shown at once, the job still running.)
    fn status(&self, plugin: &str, name: &str, text: Option<&str>) {
        set_status(&self.statuses, plugin, name, text);
    }

    /// (On the clipboard once the job is done, if it does not fail.)
    fn copy(&self, text: &str) {
        *self.copied.lock().unwrap_or_else(|e| e.into_inner()) = Some(text.to_string());
    }

    fn log(&self, level: mg_plugin::Level, text: &str) {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).push((level, text.to_string()));
    }

    fn progress(&self, done: usize, total: usize, note: &str) {
        self.progress.step(done, total);
        if !note.is_empty() {
            self.progress.say(note);
        }
    }

    fn cancelled(&self) -> bool {
        self.progress.cancelled()
    }

    /// The job's window asks (a wizard's page asked again, saying what its
    /// check objects to).
    fn interactive(&self) -> bool {
        self.ask.is_some() && self.answers.borrow().is_empty()
    }

    fn ask(&self, question: &Question) -> Option<Answer> {
        // (A folder chosen, a yes: not what a form was filled with.)
        let lasting = matches!(question, Question::Folder { .. } | Question::Confirm(_));
        let key = format!("{question:?}");
        if let Some(granted) = self.granted.as_ref().filter(|_| lasting)
            && let Some(answer) = granted.lock().unwrap_or_else(|e| e.into_inner()).get(&key)
        {
            return Some(answer.clone());
        }
        let answer = match self.answers.borrow_mut().pop_front() {
            Some(answer) => answer,
            None => self.ask.as_ref()?.ask(question.clone(), &self.progress),
        };
        if let Some(granted) = self.granted.as_ref().filter(|_| lasting)
            && let Some(answer @ (Answer::Yes | Answer::Path(_))) = &answer
        {
            granted.lock().unwrap_or_else(|e| e.into_inner()).insert(key, answer.clone());
        }
        answer
    }
}

/// A plugin's log level as the log's.
pub(crate) fn level(l: mg_plugin::Level) -> Level {
    match l {
        mg_plugin::Level::Info => Level::Info,
        mg_plugin::Level::Warning => Level::Warning,
        mg_plugin::Level::Error => Level::Error,
    }
}

/// The findings of the enabled plugins' checks (each with its fix, if it
/// has one), on a job's snapshot, with each plugin's settings, and what the
/// checks logged. A check that fails is itself a finding.
pub(crate) fn check_findings(
    plugins: &[(Plugin, mg_plugin::Settings)],
    skip: &mg_module::doctor::Skip,
    job: &Context,
) -> (Vec<Found>, Vec<(Level, String)>) {
    let (mut findings, mut said) = (Vec::new(), Vec::new());
    for (plugin, settings) in plugins {
        for check in &plugin.manifest.checks {
            // (One Options › Verify leaves out isn't run.)
            if skip.plugin_check(&plugin.check_id(&check.id)) {
                continue;
            }
            if job.progress.cancelled() {
                return (findings, said);
            }
            job.progress.say(format!("{}: {}", plugin.manifest.name, check.title));
            let log = Logged::default();
            let host = Rc::new(JobHost {
                progress: job.progress.clone(),
                log: log.clone(),
                ask: None,
                answers: RefCell::default(),
                granted: None,
                copied: Copied::default(),
                statuses: job.statuses.clone(),
            });
            let input = Input {
                settings: Some(settings.clone()),
                nwsync: job.nwsync.clone(),
                haks: job.haks.clone(),
                ..Input::new(job.module.clone(), job.game.clone())
            };
            match mg_plugin::run_check(plugin, &check.id, input, host) {
                Ok(found) => findings.extend(found),
                Err(PluginError::Canceled(_)) => return (findings, said),
                Err(e) => findings.push(plugin.check_failed(&check.id, &e).into()),
            }
            let logged = std::mem::take(&mut *log.lock().unwrap_or_else(|e| e.into_inner()));
            let name = &plugin.manifest.name;
            said.extend(logged.into_iter().map(|(l, text)| (level(l), format!("{name}: {text}"))));
        }
    }
    (findings, said)
}

impl Moonglow {
    /// Reads the plugins folder again: who is installed (none of their
    /// code runs).
    pub fn load_plugins(&mut self) {
        self.previews.reload();
        self.read_plugin_values();
        self.plugins.installed.clear();
        self.drop_program_questions(true);
        if !self.no_plugins
            && let Some(dir) = &self.plugin_dir
        {
            for dir in mg_plugin::folders(dir) {
                let plugin = Plugin::load(&dir).map_err(|e| e.to_string());
                self.plugins.installed.push(Installed::read(dir, plugin, false));
            }
        }
        self.read_programs(false);
        self.read_project_plugins();
        self.plugins_changed();
    }

    /// The open project's root (a module folder, or a nasher project's):
    /// none for a module kept in one file.
    pub fn project_root(&self) -> Option<PathBuf> {
        let ws = self.ws.as_ref()?;
        let root = ws.module.location.as_ref().and_then(ProjectFile::root_of)?;
        Some(root.to_path_buf())
    }

    /// Reads the open project's plugins again (none of their code runs),
    /// and asks about those it has no answer for: when a project is
    /// opened (or closed), so those put off with Decide Later too.
    pub fn load_project_plugins(&mut self) {
        self.plugins.put_off.clear();
        self.forget_programs_put_off();
        self.read_project_plugins();
        self.plugins_changed();
    }

    /// Puts the question about the project's plugins off (Decide Later):
    /// they stay off, and are asked about when the project is next
    /// opened, not when something else in their folder changes.
    pub fn put_off_project_plugins(&mut self) {
        let asking = std::mem::take(&mut self.plugins.project_asking);
        let put_off: Vec<(String, Option<String>)> = (self.project_plugins().into_iter())
            .filter(|p| asking.contains(&p.manifest.id))
            .map(|p| (p.manifest.id.clone(), p.digest().map(str::to_string)))
            .collect();
        self.plugins.put_off.extend(put_off);
    }

    fn read_project_plugins(&mut self) {
        self.plugins.installed.retain(|i| !i.project);
        self.plugins.project_asking.clear();
        self.drop_program_questions(false);
        self.plugins.project_root = None;
        self.plugins.project_stamp = None;
        let Some(root) = self.project_root().filter(|_| !self.no_plugins) else { return };
        self.plugins.project_stamp =
            self.project_plugins_folder().as_deref().and_then(folder_stamp);
        self.plugins.project_root = Some((root.clone(), mg_plugin::project::canonical(&root)));
        // What the user answered, read again (another Moonglow, or `mg`,
        // may have answered since); one that can't be read allows nothing.
        if let Some(path) = &self.plugin_answers {
            match mg_plugin::project::Answers::read(path) {
                Ok(a) => self.plugins.trust_answers = a,
                Err(e) => {
                    self.plugins.trust_answers = Default::default();
                    self.log.error(format!("{e}: none of a project's plugins runs until it reads"));
                }
            }
        }
        let Some(ws) = &self.ws else { return };
        let found = mg_plugin::project::discover(&root, &ws.module.project_file);
        for f in found {
            if let Err(e) = &f.plugin {
                self.log.warn(format!("The project's plugin in {}: {e}", f.dir.display()));
            }
            self.plugins.installed.push(Installed::read(f.dir, f.plugin, true));
        }
        let asking: Vec<String> = (self.plugins.installed.iter())
            .filter(|i| i.project)
            .filter_map(|i| i.plugin.as_ref().ok())
            // (A program is asked about by itself: `read_programs`.)
            .filter(|p| !p.manifest.is_external())
            .filter(|p| self.project_trust(p).is_some_and(|t| t.to_ask()))
            // (Put off, and as it was then: asked at the next opening.)
            .filter(|p| {
                let as_now = (p.manifest.id.clone(), p.digest().map(str::to_string));
                !self.plugins.put_off.contains(&as_now)
            })
            .map(|p| p.manifest.id.clone())
            .collect();
        self.plugins.project_asking = asking;
        self.read_programs(true);
        // What the project's files hold of plugins' settings that is not
        // as their manifests say.
        let Some(ws) = &self.ws else { return };
        let file = &ws.module.project_file;
        let plugins: Vec<&Plugin> =
            self.plugins.installed.iter().filter_map(|i| i.plugin.as_ref().ok()).collect();
        let mut said = Vec::new();
        for p in &plugins {
            let user = self.user_settings(&p.manifest.id);
            said.extend(mg_plugin::settings::resolve(&p.manifest, &user, Some(file)).1);
        }
        let known: Vec<&str> = plugins.iter().map(|p| p.manifest.id.as_str()).collect();
        said.extend(mg_plugin::settings::unclaimed(file, &known));
        said.dedup();
        for s in said {
            self.log.warn(s);
        }
    }

    /// How long the handlers of an event that runs at once may take
    /// (Manage Plugins; the default [`mg_plugin::EVENT_BUDGET`]).
    pub fn plugin_event_budget(&self) -> std::time::Duration {
        match self.settings.plugin_event_seconds {
            0 => mg_plugin::EVENT_BUDGET,
            s => std::time::Duration::from_secs(u64::from(s.clamp(1, MOST_EVENT_SECONDS))),
        }
    }

    /// The open project's plugins' folder.
    fn project_plugins_folder(&self) -> Option<PathBuf> {
        let root = self.project_root()?;
        let ws = self.ws.as_ref()?;
        Some(mg_plugin::project::folder(&root, &ws.module.project_file))
    }

    /// Whether the open project's plugins' folder changed on disk since its
    /// plugins were read (a pull, a plugin added or edited): then they are
    /// read again, and those not as they were allowed are asked about (and
    /// off until then). Looked at every few seconds while the project is
    /// open, between jobs.
    pub fn project_plugins_changed(&mut self) -> bool {
        if self.no_plugins || self.busy() {
            return false;
        }
        let Some(dir) = self.project_plugins_folder() else { return false };
        let now = folder_stamp(&dir);
        if now == self.plugins.project_stamp {
            return false;
        }
        let before: Vec<(String, Option<String>)> = (self.project_plugins().into_iter())
            .map(|p| (p.manifest.id.clone(), p.digest().map(str::to_string)))
            .collect();
        // (Not `load_project_plugins`: those put off stay put off.)
        self.read_project_plugins();
        self.plugins_changed();
        let after: Vec<(String, Option<String>)> = (self.project_plugins().into_iter())
            .map(|p| (p.manifest.id.clone(), p.digest().map(str::to_string)))
            .collect();
        if before != after {
            self.log.info(format!(
                "The project's plugins changed in {}: read again{}",
                dir.display(),
                if self.plugins.project_asking.is_empty() && self.plugins.programs.asking.is_empty()
                {
                    String::new()
                } else {
                    " (those not as you allowed them are off until you answer)".to_string()
                }
            ));
        }
        true
    }

    /// What the user answered for a project's plugin, as it is now (none:
    /// it is no project's plugin, or no project is open).
    pub fn project_trust(&self, p: &Plugin) -> Option<mg_plugin::project::Trust> {
        let root = self.project_root().filter(|_| p.is_project())?;
        if p.manifest.is_external() {
            return Some(self.program_state(p));
        }
        let answers = &self.plugins.trust_answers;
        Some(match &self.plugins.project_root {
            Some((r, canonical)) if *r == root => answers.trust_in(canonical, p),
            _ => answers.trust(&root, p),
        })
    }

    /// The project's plugins.
    pub fn project_plugins(&self) -> Vec<&Plugin> {
        (self.plugins.installed.iter())
            .filter(|i| i.project)
            .filter_map(|i| i.plugin.as_ref().ok())
            .collect()
    }

    /// Allows one of the project's plugins as it is now, or keeps it off
    /// (`allow` false): the answer kept in the user's own part of the
    /// project, and asked again only if it was a yes and the plugin
    /// changes. An external program is never allowed from here: a yes
    /// opens its own question.
    pub fn allow_project_plugin(&mut self, id: &str, allow: bool) {
        let Some(root) = self.project_root() else { return };
        let found = self.project_plugins().into_iter().find(|p| p.manifest.id == id).cloned();
        let Some(p) = found else { return };
        if p.manifest.is_external() {
            self.turn_program(&p.dir, true, allow);
            return;
        }
        let m = &p.manifest;
        // (Kept in Moonglow's own folder, never in the project.)
        match &self.plugin_answers {
            Some(path) => match mg_plugin::project::decide(path, &root, &p, allow) {
                Ok(answers) => self.plugins.trust_answers = answers,
                Err(e) => {
                    self.log.error(format!("{}: your answer was not kept: {e}", m.name));
                    return;
                }
            },
            None => self.plugins.trust_answers.decide(&root, &p, allow),
        }
        self.plugins.project_asking.retain(|a| a != id);
        self.plugins_changed();
        if !allow {
            self.log.info(format!(
                "The project's plugin {} {} stays off (Plugins › Manage Plugins enables it)",
                m.name, m.version
            ));
            return;
        }
        self.log.info(format!(
            "The project's plugin {} {} is allowed: it runs as it is now (if it changes, you \
             are asked again)",
            m.name, m.version
        ));
        // What it does when a module is opened, as if it had been on then.
        let event = mg_plugin::Event::new(mg_plugin::EventKind::ModuleOpened, vec![]);
        for e in m.events.iter().filter(|e| e.on == event.kind) {
            self.plugins.events.push_back((m.id.clone(), e.id.clone(), event.clone()));
        }
    }

    /// Reads the values of plugins' settings of scope `user` from the file
    /// `mg` shares ([`Moonglow::plugin_values`]), which Moonglow's
    /// settings then hold; where there is none yet, it is written from
    /// what Moonglow's settings kept (before 3.3.0, there alone).
    fn read_plugin_values(&mut self) {
        *self.plugins.user_settings_cache.borrow_mut() = None;
        let Some(path) = &self.plugin_values else { return };
        match mg_plugin::settings::read_user(path) {
            Ok(values) if path.exists() => self.settings.plugin_settings = values,
            Ok(_) if self.settings.plugin_settings.is_empty() => {}
            Ok(_) => {
                if let Err(e) =
                    mg_plugin::settings::write_user(path, &self.settings.plugin_settings)
                {
                    self.log.error(format!("Plugins' settings: {e}"));
                }
            }
            Err(e) => self.log.error(format!("Plugins' settings: {e}")),
        }
    }

    #[allow(clippy::type_complexity)]
    fn cached_user_values(
        &self,
    ) -> Option<Arc<BTreeMap<String, BTreeMap<String, serde_json::Value>>>> {
        let path = self.plugin_values.as_deref()?;
        let meta = std::fs::metadata(path).ok()?;
        let stamp = (meta.len(), meta.modified().ok());
        {
            let guard = self.plugins.user_settings_cache.borrow();
            if let Some((was_path, was_stamp, values)) = guard.as_ref()
                && was_path == path
                && *was_stamp == stamp
            {
                return Some(values.clone());
            }
        }
        let values = Arc::new(mg_plugin::settings::read_user(path).ok()?);
        *self.plugins.user_settings_cache.borrow_mut() =
            Some((path.to_path_buf(), stamp, values.clone()));
        Some(values)
    }

    /// The values a plugin's settings of scope `user` have: as the file
    /// shared with `mg` has them now (it may have kept one since), else
    /// as Moonglow's settings hold them.
    fn user_settings(
        &self,
        id: &str,
    ) -> std::collections::BTreeMap<String, mg_plugin::SettingValue> {
        let read = self.cached_user_values();
        let all = read.as_deref().unwrap_or(&self.settings.plugin_settings);
        mg_plugin::settings::user_values(all, id)
    }

    /// A plugin's settings for a job: those kept (Moonglow's settings, the
    /// project's files) where they are good, else the defaults.
    pub fn plugin_settings(&self, p: &Plugin) -> mg_plugin::Settings {
        let user = self.user_settings(&p.manifest.id);
        let project = self.project_root().and(self.ws.as_ref()).map(|ws| &ws.module.project_file);
        mg_plugin::settings::resolve(&p.manifest, &user, project).0
    }

    /// Keeps a plugin's settings where each one's scope says: Moonglow's
    /// settings, or the project's files (`None`: back to its default, the
    /// value kept taken out). What was kept goes to the log.
    pub fn keep_plugin_settings(&mut self, p: &Plugin, set: &[mg_plugin::SettingWrite]) {
        let root = self.project_root();
        let mut wrote = false;
        for (id, value) in set {
            let Some(d) = p.setting(id) else { continue };
            let shown = value
                .as_ref()
                .map_or_else(|| format!("its default ({})", d.default), |v| v.to_string());
            let kept = match (d.scope, &root) {
                // (In the file shared with `mg`, where there is one.)
                (mg_plugin::Scope::User, _) if self.plugin_values.is_some() => {
                    let path = self.plugin_values.clone().unwrap_or_default();
                    mg_plugin::settings::keep_user(&path, &p.manifest.id, id, value.as_ref())
                        .map(|all| self.settings.plugin_settings = all)
                }
                (mg_plugin::Scope::User, _) => {
                    let all =
                        self.settings.plugin_settings.entry(p.manifest.id.clone()).or_default();
                    match value {
                        Some(v) => all.insert(id.clone(), mg_plugin::settings::to_json(v)),
                        None => all.remove(id),
                    };
                    if all.is_empty() {
                        self.settings.plugin_settings.remove(&p.manifest.id);
                    }
                    Ok(())
                }
                (_, Some(root)) => {
                    wrote = true;
                    mg_plugin::settings::keep_in_project(root, &p.manifest.id, d, value.as_ref())
                }
                (_, None) => Err("no project is open".to_string()),
            };
            let place = mg_plugin::settings::scope_words(d.scope);
            match kept {
                Ok(()) => self.log.info(format!(
                    "{}: {} is {shown} ({place})",
                    p.manifest.name,
                    d.shown()
                )),
                Err(e) => {
                    self.log.error(format!("{}: {} was not kept: {e}", p.manifest.name, d.shown()))
                }
            }
        }
        if wrote && let (Some(root), Some(ws)) = (&root, &mut self.ws) {
            ws.module.reread_project_file_as(ProjectFile::read(root));
        }
        *self.plugins.user_settings_cache.borrow_mut() = None;
    }

    /// Runs a plugin's own tests (`tests/*.toml`) as a job, as `mg plugin
    /// test` does: each on its fixture, with the game's data of the
    /// install (or none); the log says what each came to.
    pub fn run_plugin_tests(&mut self, plugin: Plugin) {
        let Some(plugin) = self.cleared_to_run(plugin) else { return };
        let install = self.install.clone();
        let name = plugin.manifest.name.clone();
        self.start_job_anywhere(
            format!("{name}: Run Tests"),
            move |_| {
                let game = |m: &mg_module::Module, root: Option<&Path>| {
                    let at = match (root, &install) {
                        (Some(root), _) => mg_resman::GameInstall::new(root, None, "en"),
                        (None, Some(gi)) => gi.clone(),
                        (None, None) => return Ok(None),
                    };
                    m.game_data(&at).map(|f| Some(f.game)).map_err(|e| e.to_string())
                };
                mg_plugin::run_tests(&plugin, None, &game)
            },
            move |app, results| {
                let failed = results.iter().filter(|r| !r.passed()).count();
                for r in &results {
                    for p in &r.problems {
                        app.log.error(format!("{name}: FAIL {} › {}: {p}", r.file, r.name));
                    }
                    if r.passed() {
                        app.log.info(format!("{name}: ok {} › {}", r.file, r.name));
                    }
                }
                let n = results.len();
                let said = format!("{name}: {n} tests, {} passed, {failed} failed", n - failed);
                if failed > 0 { app.log.warn(said) } else { app.log.info(said) }
            },
        );
    }

    /// What is kept of a plugin's settings that is not as its manifest
    /// declares (a value not of its kind, of a setting it doesn't declare,
    /// in the other file than its scope's), as the log says it when the
    /// project is opened.
    pub fn plugin_settings_faults(&self, p: &Plugin) -> Vec<String> {
        let read = self.cached_user_values();
        let raw = read.as_deref().unwrap_or(&self.settings.plugin_settings);
        let user = mg_plugin::settings::user_values(raw, &p.manifest.id);
        let project = self.project_root().and(self.ws.as_ref()).map(|ws| &ws.module.project_file);
        let mut faults = mg_plugin::settings::resolve(&p.manifest, &user, project).1;
        // (Of the user's own, what no setting of scope user is: in the
        // shared file where there is one, nothing where it can't be read,
        // not Moonglow's copy.)
        let none = Default::default();
        let own = match (&read, self.plugin_values.as_deref().is_some_and(|f| f.exists())) {
            (None, true) => &none,
            _ => raw,
        };
        for name in own.get(&p.manifest.id).into_iter().flatten().map(|(k, _)| k) {
            if !p
                .manifest
                .settings
                .iter()
                .any(|d| d.id == *name && d.scope == mg_plugin::Scope::User)
            {
                faults.push(format!(
                    "Moonglow's settings: {} keeps {name:?}, which is not its",
                    p.manifest.id
                ));
            }
        }
        faults
    }

    /// Tidies what is kept of a plugin's settings
    /// ([`mg_plugin::settings::tidy`]): what was wrong taken out, or moved
    /// where its scope keeps it; what was done goes to the log.
    pub fn tidy_plugin_settings(&mut self, id: &str) {
        let found = (self.plugins.installed.iter())
            .filter_map(|i| i.plugin.as_ref().ok())
            .find(|p| p.manifest.id == id)
            .cloned();
        let Some(p) = found else { return };
        let mut user = match self.plugin_values.as_deref().filter(|p| p.exists()) {
            Some(path) => match mg_plugin::settings::read_user(path) {
                Ok(u) => u,
                Err(e) => {
                    self.log.error(format!("{}: not tidied: {e}", p.manifest.name));
                    return;
                }
            },
            None => self.settings.plugin_settings.clone(),
        };
        let root = self.project_root();
        let file = self.ws.as_ref().map(|ws| ws.module.project_file.clone());
        let project = root.as_deref().zip(file.as_ref());
        let had = user.clone();
        let done = mg_plugin::settings::tidy(&p.manifest, &mut user, project, false);
        // What it moved into the user's own values is kept whether or not
        // the tidy went through: it is out of the project's file already,
        // and a tidy that failed further on left it in neither place (as
        // `mg plugin tidy` did: the review's C23).
        if done.is_ok() || user != had {
            if let Some(path) = &self.plugin_values
                && let Err(e) = mg_plugin::settings::write_user(path, &user)
            {
                self.log.error(format!("{}: {e}", p.manifest.name));
            }
            self.settings.plugin_settings = user;
            *self.plugins.user_settings_cache.borrow_mut() = None;
        }
        // (The project's files as the tidy left them, done or not.)
        if let (Some(root), Some(ws)) = (&root, &mut self.ws) {
            ws.module.reread_project_file_as(ProjectFile::read(root));
        }
        let done = match done {
            Ok(done) => done,
            Err(e) => {
                self.log.error(format!("{}: not tidied: {e}", p.manifest.name));
                return;
            }
        };
        for line in &done {
            self.log.info(format!("{}: tidied: {line}", p.manifest.name));
        }
        // (The form, if open, with the values as they now are.)
        if self.plugins.settings_form.as_ref().is_some_and(|f| f.plugin == id) {
            let values = self.plugin_settings(&p).values;
            self.plugins.settings_form = Some(SettingsForm { plugin: id.to_string(), values });
        }
    }

    /// Opens a plugin's settings in their form, with the values they have.
    pub fn open_plugin_settings(&mut self, id: &str) {
        let found = (self.plugins.installed.iter())
            .filter_map(|i| i.plugin.as_ref().ok())
            .find(|p| p.manifest.id == id)
            .cloned();
        let Some(p) = found else { return };
        let values = self.plugin_settings(&p).values;
        self.plugins.settings_form = Some(SettingsForm { plugin: id.to_string(), values });
    }

    /// Keeps what the settings' form holds: each value that is not what
    /// the setting has now (one back at its default is taken out).
    /// Invalid values leave the form open so edits are not dropped.
    pub fn save_plugin_settings(&mut self) {
        let Some(form) = &self.plugins.settings_form else { return };
        let found = (self.plugins.installed.iter())
            .filter_map(|i| i.plugin.as_ref().ok())
            .find(|p| p.manifest.id == form.plugin)
            .cloned();
        let Some(p) = found else {
            self.plugins.settings_form = None;
            return;
        };
        let errors = settings_errors(&p, &form.values, self.project_root().is_some());
        if !errors.is_empty() {
            for (field, why) in errors {
                self.log.error(format!("{}: {field}: {why}", p.manifest.name));
            }
            return;
        }
        let form = self.plugins.settings_form.take().expect("checked");
        let now = self.plugin_settings(&p).values;
        let set: Vec<mg_plugin::SettingWrite> = (p.manifest.settings.iter())
            .filter_map(|d| {
                let v = &tidy(form.values.get(&d.id)?);
                if now.get(&d.id) == Some(v) || d.check(v).is_err() {
                    return None;
                }
                Some((d.id.clone(), (*v != d.default).then(|| v.clone())))
            })
            .collect();
        if set.is_empty() {
            return;
        }
        self.keep_plugin_settings(&p, &set);
    }

    /// Clears module-scoped plugin state when the open module is closed.
    pub(crate) fn clear_module_plugin_state(&mut self) {
        self.plugins.saved = None;
        self.plugins.save = Default::default();
        self.plugins.events.clear();
        self.plugins.hak_steps.clear();
        self.plugins.put_off.clear();
        self.plugins.last_set = None;
        self.plugins.pending_apply = None;
    }

    /// After the installed or enabled plugins changed: their keys, and
    /// what a crash report would name.
    pub(crate) fn plugins_changed(&mut self) {
        self.plugins.plugins_gen = self.plugins.plugins_gen.wrapping_add(1);
        *self.plugins.commands_cache.borrow_mut() = None;
        self.keymap_stale = true;
        let enabled = self.enabled_plugins().iter().map(|p| p.manifest.id.clone()).collect();
        if let Ok(mut now) = ENABLED.lock() {
            *now = enabled;
        }
        self.close_stray_panels();
        self.plugins.layers.clear();
        // (A plugin disabled, or gone: its Status Bar line with it.)
        let on: Vec<String> =
            self.enabled_plugins().iter().map(|p| p.manifest.id.clone()).collect();
        (self.plugins.statuses.lock().unwrap_or_else(|e| e.into_inner()))
            .retain(|id, _| on.contains(id));
        // (What waits for a program that may not run now is dropped, not
        // kept for when it, or other code under its id, is allowed.)
        let stopped: Vec<&str> = (self.plugins.installed.iter())
            .filter_map(|i| i.plugin.as_ref().ok())
            .filter(|p| p.manifest.is_external() && !on.contains(&p.manifest.id))
            .map(|p| p.manifest.id.as_str())
            .collect();
        self.plugins.events.retain(|(id, _, _)| !stopped.contains(&id.as_str()));
    }

    pub fn plugin_enabled(&self, id: &str) -> bool {
        self.settings.plugins_enabled.iter().any(|e| e == id)
    }

    /// Enables or disables an installed plugin. Enabling an external
    /// program opens its question, and it is off until that is a yes.
    pub fn enable_plugin(&mut self, id: &str, on: bool) {
        if !self.enable_programs(id, on) {
            self.set_plugin_enabled(id, on);
        }
    }

    /// Keeps an installed plugin's id as enabled or not (which allows no
    /// external program by itself).
    pub(crate) fn set_plugin_enabled(&mut self, id: &str, on: bool) {
        self.forget_plugin_grants(id);
        self.settings.plugins_enabled.retain(|e| e != id);
        if on {
            self.settings.plugins_enabled.push(id.to_string());
        }
        self.plugins_changed();
    }

    /// Forgets what a plugin's events were allowed (it asks again): when
    /// it is enabled or disabled, removed, or installed anew.
    pub fn forget_plugin_grants(&mut self, id: &str) {
        let of = |p: &str| p.split_once(' ').is_some_and(|(i, _)| i == id);
        self.plugins.granted.retain(|name, _| !of(name));
        self.settings.plugin_grants.retain(|(p, _, _)| !of(p));
    }

    /// Puts what the events' jobs were allowed into the settings, for the
    /// next run: once after a job of theirs, not every frame.
    fn keep_plugin_grants(&mut self) {
        if !std::mem::take(&mut self.plugins.grants_to_keep) {
            return;
        }
        for (name, granted) in &self.plugins.granted {
            let granted = granted.lock().unwrap_or_else(|e| e.into_inner());
            keep_grants(&mut self.settings.plugin_grants, name, &granted);
        }
    }

    /// Forgets what this run of Moonglow holds of what plugins' events
    /// were allowed, as a new start has it: what the settings keep is
    /// read again.
    pub fn forget_plugin_session(&mut self) {
        self.keep_plugin_grants();
        self.plugins.granted.clear();
    }

    /// How many things a plugin's events were allowed and are not asked
    /// again.
    pub fn plugin_grants(&self, id: &str) -> usize {
        let of = |p: &str| p.split_once(' ').is_some_and(|(i, _)| i == id);
        self.settings.plugin_grants.iter().filter(|(p, _, _)| of(p)).count()
    }

    /// The plugins that run: those installed that are enabled, and the
    /// project's that the user allowed (over one installed of the same id).
    /// An external program, of either, only with its own permission.
    pub fn enabled_plugins(&self) -> Vec<&Plugin> {
        let project: Vec<&Plugin> = (self.project_plugins().into_iter())
            .filter(|p| self.project_trust(p).is_some_and(|t| t.runs()))
            .collect();
        let installed = (self.plugins.installed.iter())
            .filter(|i| !i.project)
            .filter_map(|i| i.plugin.as_ref().ok())
            .filter(|p| self.plugin_enabled(&p.manifest.id))
            .filter(|p| !p.manifest.is_external() || self.program_state(p).runs())
            .filter(|p| !project.iter().any(|q| q.manifest.id == p.manifest.id));
        installed.chain(project.iter().copied()).collect()
    }

    fn plugin_commands_key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.plugins.plugins_gen.hash(&mut h);
        self.plugins.installed.len().hash(&mut h);
        for inst in &self.plugins.installed {
            inst.project.hash(&mut h);
            if let Ok(p) = &inst.plugin {
                p.manifest.id.hash(&mut h);
                p.manifest.version.hash(&mut h);
                p.digest().hash(&mut h);
                p.manifest.commands.len().hash(&mut h);
                if p.manifest.is_external() {
                    self.program_state(p).runs().hash(&mut h);
                }
            }
        }
        self.settings.plugins_enabled.hash(&mut h);
        self.plugins.project_root.as_ref().map(|r| &r.1).hash(&mut h);
        if self.project_root().is_some() {
            for a in &self.plugins.trust_answers.answers {
                a.project.hash(&mut h);
                a.plugin.hash(&mut h);
                a.allow.hash(&mut h);
                a.version.hash(&mut h);
                a.digest.hash(&mut h);
            }
        }
        h.finish()
    }

    fn ensure_commands_cache(&self) -> (Arc<[PluginCommand]>, Arc<[PluginCommand]>) {
        let key = self.plugin_commands_key();
        {
            let guard = self.plugins.commands_cache.borrow();
            if let Some((was, all, menu)) = guard.as_ref()
                && *was == key
            {
                return (all.clone(), menu.clone());
            }
        }
        let all: Arc<[PluginCommand]> = self
            .enabled_plugins()
            .into_iter()
            .flat_map(|p| {
                p.manifest.commands.iter().map(|c| PluginCommand {
                    plugin: p.manifest.id.clone(),
                    plugin_name: crate::plugin_programs::shown_name(&p.manifest),
                    command: c.id.clone(),
                    title: c.title.clone(),
                    hint: c.hint.clone(),
                    key_id: format!("{}/{}", p.manifest.id, c.id),
                    key: c.key.clone(),
                    targets: c.targets.clone(),
                    menu: c.menu.clone(),
                })
            })
            .collect::<Vec<_>>()
            .into();
        let menu: Arc<[PluginCommand]> =
            all.iter().filter(|c| !c.targets.is_empty()).cloned().collect::<Vec<_>>().into();
        *self.plugins.commands_cache.borrow_mut() = Some((key, all.clone(), menu.clone()));
        (all, menu)
    }

    /// Cached commands of the enabled plugins, in their plugins' order.
    pub(crate) fn plugin_commands_cached(&self) -> Arc<[PluginCommand]> {
        self.ensure_commands_cache().0
    }

    /// Cached enabled-plugin commands that appear in right-click menus.
    pub(crate) fn plugin_menu_commands_cached(&self) -> Arc<[PluginCommand]> {
        self.ensure_commands_cache().1
    }

    /// The commands of the enabled plugins, in their plugins' order.
    pub fn plugin_commands(&self) -> Vec<PluginCommand> {
        self.plugin_commands_cached().to_vec()
    }

    /// What is selected in the window, for a command chosen from the
    /// Plugins menu, Quick Open or a key: the objects selected in
    /// the area view shown last, else the blueprints selected in the
    /// palette.
    pub fn plugin_selection(&self) -> Vec<mg_plugin::Selected> {
        // The pane last clicked in, where something is selected there.
        let from = match self.plugins.pane {
            Some(Pane::Tree) => self.tree_selection(),
            Some(Pane::Palette) => self.palette_selection(),
            Some(Pane::Area(area)) => self.area_selection(area),
            None => Vec::new(),
        };
        if !from.is_empty() {
            return from;
        }
        // Else the area view shown last, else the palette's.
        let area = self.palette.area.map(|a| self.area_selection(a)).unwrap_or_default();
        if !area.is_empty() {
            return area;
        }
        self.palette_selection()
    }

    /// What is selected in an area's view: its objects, or in tile mode
    /// its tiles.
    fn area_selection(&self, area: mg_core::ResRef) -> Vec<mg_plugin::Selected> {
        let Some(view) = self.area_views.get(&area) else { return Vec::new() };
        if !view.selection.is_empty() {
            let object = |&(kind, index): &(mg_area::ObjectKind, usize)| {
                mg_plugin::Selected::Object { area, kind, index }
            };
            return view.selection.iter().map(object).collect();
        }
        if view.tile_mode && !view.tile_selection.is_empty() {
            return self.tiles_of(area, &view.tile_selection);
        }
        Vec::new()
    }

    /// An area's tiles (column, row) as a plugin's selection.
    pub(crate) fn tiles_of(
        &self,
        area: mg_core::ResRef,
        cells: &[(u32, u32)],
    ) -> Vec<mg_plugin::Selected> {
        let key = mg_resman::ResKey::new(area, mg_core::ResType::ARE);
        let width = (self.ws.as_ref())
            .and_then(|ws| ws.loaded(&key).and_then(|g| g.root.integer("Width")))
            .or_else(|| {
                let bytes = self.ws.as_ref()?.module.get(&key)?;
                mg_gff::Gff::read(bytes).ok()?.root.integer("Width")
            })
            .unwrap_or(0)
            .max(0) as usize;
        (cells.iter())
            .map(|&(x, y)| mg_plugin::Selected::Tile {
                area,
                index: y as usize * width + x as usize,
            })
            .collect()
    }

    /// The blueprints chosen in the palette.
    fn palette_selection(&self) -> Vec<mg_plugin::Selected> {
        let p = &self.palette;
        let others = p.chosen.iter().copied().filter(|k| p.selected != Some(*k));
        p.selected.into_iter().chain(others).map(mg_plugin::Selected::Blueprint).collect()
    }

    /// What is chosen in the module tree: objects of an area's list, or
    /// its rows (areas, blueprints, other resources).
    fn tree_selection(&self) -> Vec<mg_plugin::Selected> {
        if let Some((area, set)) = &self.tree_objects
            && !set.is_empty()
        {
            let area = *area;
            return (set.iter())
                .map(|&(kind, index)| mg_plugin::Selected::Object { area, kind, index })
                .collect();
        }
        let path = mg_edit::GffPath::root();
        self.tree_selected.iter().map(|k| selected_at(*k, &path)).collect()
    }

    /// What is open in front edited together, where it is several (a
    /// Properties tab of several blueprints, objects or areas): each, the
    /// first being [`Moonglow::plugin_open`]'s.
    pub fn plugin_together(&self) -> Vec<mg_plugin::Selected> {
        use crate::Tab;
        use mg_plugin::Selected;
        match self.front_tab() {
            Some(Tab::Blueprints(keys)) => keys.into_iter().map(Selected::Blueprint).collect(),
            Some(Tab::AreasProperties(areas)) => areas.into_iter().map(Selected::Area).collect(),
            Some(Tab::Instances { objects }) => (objects.iter())
                .filter_map(|(area, p)| match p.0.as_slice() {
                    [mg_edit::Step::Item(list, index)] => Some(Selected::Object {
                        area: *area,
                        kind: mg_area::ObjectKind::from_list(list)?,
                        index: *index,
                    }),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The area or editor in front, for `ctx.open`.
    pub fn plugin_open(&self) -> Option<mg_plugin::Selected> {
        use crate::Tab;
        use mg_plugin::Selected;
        if let Some(first) = self.plugin_together().into_iter().next() {
            return Some(first);
        }
        Some(match self.front_tab()? {
            Tab::Area(area) | Tab::AreaProperties(area) => Selected::Area(area),
            Tab::Instance { area, path } => match path.0.as_slice() {
                [mg_edit::Step::Item(list, index)] => Selected::Object {
                    area,
                    kind: mg_area::ObjectKind::from_list(list)?,
                    index: *index,
                },
                _ => return None,
            },
            Tab::Blueprint(key) => Selected::Blueprint(key),
            Tab::Script(key)
            | Tab::Nui(key)
            | Tab::NuiSource(key)
            | Tab::Gff(key)
            | Tab::Dialog(key)
            | Tab::Resource(key) => Selected::Resource(key),
            // (The resource browser's overridden copies, as their layer
            // has them.)
            Tab::ResourceCopy { key, layer } | Tab::ModelCopy { key, layer } => {
                Selected::Copy { key, layer }
            }
            _ => return None,
        })
    }

    /// Runs a plugin's command as a job, on what is selected in the
    /// window ([`Moonglow::plugin_selection`]): its edits go in as one
    /// undoable command when it is done.
    pub fn run_plugin_command(&mut self, plugin: &str, command: &str) {
        let selected = self.plugin_selection();
        self.run_plugin_command_on(plugin, command, selected);
    }

    /// Runs a plugin's command as a job on `selected` (what a right-click
    /// menu was opened on), with what is open in front: its edits go in
    /// as one undoable command when it is done.
    pub fn run_plugin_command_on(
        &mut self,
        plugin: &str,
        command: &str,
        selected: Vec<mg_plugin::Selected>,
    ) {
        self.run_plugin_command_with(plugin, command, selected, BTreeMap::new());
    }

    /// [`run_plugin_command_on`](Self::run_plugin_command_on) from a
    /// plugin's panel (API 0.9): `values`, its fields' by id, are the
    /// command's `ctx.values`.
    pub fn run_plugin_command_with(
        &mut self,
        plugin: &str,
        command: &str,
        selected: Vec<mg_plugin::Selected>,
        values: BTreeMap<String, serde_json::Value>,
    ) {
        self.run_plugin_command_open(plugin, command, selected, values, None);
    }

    /// [`run_plugin_command_with`](Self::run_plugin_command_with) from a
    /// page of Properties (API 0.15): `open`, what the page shows (the
    /// first, and each of several), is the command's `ctx.open` in place
    /// of what is in front.
    pub fn run_plugin_command_open(
        &mut self,
        plugin: &str,
        command: &str,
        selected: Vec<mg_plugin::Selected>,
        values: BTreeMap<String, serde_json::Value>,
        open: Option<(mg_plugin::Selected, Vec<mg_plugin::Selected>)>,
    ) {
        let (open, together) = match open {
            Some((first, together)) => (Some(first), together),
            None => (self.plugin_open(), self.plugin_together()),
        };
        let selection = mg_plugin::Selection { selected, open, together };
        let found = self.enabled_plugins().into_iter().find(|p| p.manifest.id == plugin).cloned();
        let Some(plugin) = found else {
            self.log.error(format!("The plugin {plugin} is not enabled"));
            return;
        };
        let Some(decl) = plugin.manifest.commands.iter().find(|c| c.id == command) else {
            self.log.error(format!("{} has no command {command}", plugin.manifest.name));
            return;
        };
        let title = decl.title.clone();
        let Some(plugin) = self.cleared_to_run(plugin) else { return };
        let name = crate::plugin_programs::shown_name(&plugin.manifest);
        let command = command.to_string();
        let settings = Some(self.plugin_settings(&plugin));
        let keeper = plugin.clone();
        let run = move |input: Input, host: Rc<dyn Host>| {
            let input = Input { selection, settings, values, ..input };
            mg_plugin::run_command(&plugin, &command, input, host)
        };
        self.run_plugin(name, title, false, None, Some(keeper), run);
    }

    /// Notes that a module was opened, for the plugins that act on it.
    pub(crate) fn plugins_module_opened(&mut self) {
        self.plugins.saved = self.ws.as_ref().map(|ws| ws.module.clone());
        self.plugins.events.clear();
        let event = mg_plugin::Event::new(mg_plugin::EventKind::ModuleOpened, vec![]);
        self.queue_plugin_event(&event);
    }

    /// Notes that the module was saved, for the plugins that act on it:
    /// with the resources that are not as they were at the last save.
    pub(crate) fn plugins_module_saved(&mut self) {
        let Some(module) = self.ws.as_ref().map(|ws| ws.module.clone()) else { return };
        let was = self.plugins.saved.replace(module.clone());
        let resources: Vec<mg_resman::ResKey> = (module.keys())
            .filter(|k| was.as_ref().is_none_or(|w| mg_edit::resource_differs(w, &module, k)))
            .copied()
            .collect();
        let event = mg_plugin::Event::new(mg_plugin::EventKind::ModuleSaved, resources);
        self.queue_plugin_event(&event);
        // And each resource written, for those that act on one.
        crate::plugin_events::queue_saved(self, was.as_ref());
    }

    /// Queues one plugin's event's handler, to run as a job when no other
    /// is running.
    pub(crate) fn queue_event_of(&mut self, plugin: &str, id: &str, event: mg_plugin::Event) {
        self.plugins.events.push_back((plugin.to_string(), id.to_string(), event));
    }

    fn queue_plugin_event(&mut self, event: &mg_plugin::Event) {
        let wanted: Vec<(String, String)> = (self.enabled_plugins().into_iter())
            .flat_map(|p| {
                let of = p.manifest.events.iter().filter(|e| e.on == event.kind);
                of.map(|e| (p.manifest.id.clone(), e.id.clone())).collect::<Vec<_>>()
            })
            .collect();
        for (plugin, id) in wanted {
            self.plugins.events.push_back((plugin, id, event.clone()));
        }
    }

    /// Runs the next thing a plugin does on an event, if no job is
    /// running: as a job, like a command.
    pub(crate) fn next_plugin_event(&mut self) {
        // (Nor while a command is held for the Protected Area window: the
        // events wait their turn.)
        if self.busy() || self.ws.is_none() || self.held_for_protected() {
            return;
        }
        // What the last event's job was allowed is kept for the next run.
        // (Once after an event's job: nothing is looked up, on disk or in
        // the plugins, in a frame with no event.)
        self.keep_plugin_grants();
        let Some((id, event_id, event)) = self.plugins.events.pop_front() else { return };
        let found = self.enabled_plugins().into_iter().find(|p| p.manifest.id == id).cloned();
        let Some(plugin) = found.and_then(|p| self.cleared_to_run(p)) else { return };
        let name = crate::plugin_programs::shown_name(&plugin.manifest);
        let title = event.kind.name().to_string();
        // (By the plugin as it is now: what other code of its id was
        // allowed, a project's plugin changed and allowed again or one
        // replaced by hand or edited, answers none of this one's questions.)
        let as_kept = grants_name(&plugin);
        // (An installed plugin's grants kept by its version, as Moonglow
        // before 4.0.0 kept them, are its code's as it is now, once.)
        if !self.plugins.granted.contains_key(&as_kept)
            && let Some(old) = old_grants_name(&plugin)
        {
            carry_grants(&mut self.settings.plugin_grants, &old, &as_kept);
        }
        let kept = &self.settings.plugin_grants;
        let granted = (self.plugins.granted.entry(as_kept.clone()))
            .or_insert_with(|| Arc::new(Mutex::new(kept_grants(kept, &as_kept))))
            .clone();
        self.plugins.grants_to_keep = true;
        let settings = Some(self.plugin_settings(&plugin));
        let keeper = plugin.clone();
        let run = move |input: Input, host: Rc<dyn Host>| {
            mg_plugin::run_event(&plugin, &event_id, &event, Input { settings, ..input }, host)
        };
        self.run_plugin(name, title, false, Some(granted), Some(keeper), run);
    }

    /// Plugins › Install Plugin from File…: asks for a plugin's archive
    /// and installs it.
    pub fn install_plugin(&mut self) {
        if self.plugin_dir.is_none() {
            return;
        }
        let Some(path) = self.dialogs.open_file(crate::FileKind::Plugin, None) else { return };
        self.install_plugin_from(&path);
    }

    /// Installs a plugin from its archive into the plugins folder (each
    /// plugin of an archive of several). None of its code runs, and
    /// nothing is enabled. One installed from an archive before is
    /// replaced only after a yes ([`Plugins::replace`]), asked of each.
    pub fn install_plugin_from(&mut self, path: &Path) {
        let Some(dir) = self.plugin_dir.clone() else { return };
        // (Its tab shown, where the install note says what came of it.)
        self.actions.push(crate::Action::OpenTab(crate::Tab::Plugins));
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let read = || Package::open_all(path).map_err(|e| e.to_string());
        let packages = match read() {
            Err(e) => {
                self.install_said(Level::Error, format!("{file} was not installed: {e}"));
                return;
            }
            Ok(packages) => packages,
        };
        let mut said = Vec::new();
        for package in packages {
            match package.existing(&dir) {
                Existing::Installed { version } => {
                    let r = Replace { package, file: file.clone(), installed: version };
                    match self.plugins.replace {
                        None => self.plugins.replace = Some(r),
                        Some(_) => self.plugins.replace_next.push_back(r),
                    }
                }
                _ => {
                    self.install_package(&package, &file, false);
                    said.extend(self.plugins.install_note.clone());
                }
            }
        }
        // (Of several, what became of each.)
        if said.len() > 1 {
            let worst =
                said.iter().map(|(l, _)| *l).max_by_key(|l| *l as u8).unwrap_or(Level::Info);
            let text: Vec<String> = said.into_iter().map(|(_, t)| t).collect();
            self.plugins.install_note = Some((worst, text.join("\n")));
        }
    }

    /// Installs a package read from `file`, over the one installed if
    /// `replace`.
    pub fn install_package(&mut self, package: &Package, file: &str, replace: bool) {
        let Some(dir) = self.plugin_dir.clone() else { return };
        let m = &package.manifest;
        match package.install(&dir, replace) {
            Ok(_) => {
                // Installing enables nothing: a plugin new here is off,
                // whatever was enabled under its id once; and what it
                // was allowed, another's code now, is asked again.
                self.forget_plugin_grants(&m.id);
                if !replace {
                    self.settings.plugins_enabled.retain(|e| e != &m.id);
                }
                self.load_plugins();
                let runs = self.enabled_plugins().iter().any(|p| p.manifest.id == m.id);
                let state = if m.is_external() && !runs {
                    "it is an external program, off until you allow it"
                } else if self.plugin_enabled(&m.id) {
                    "it stays enabled"
                } else {
                    "it is off until you enable it"
                };
                self.install_said(
                    Level::Info,
                    format!("Installed {} {} from {file}: {state}", m.name, m.version),
                );
            }
            Err(e) => self.install_said(Level::Error, format!("{file} was not installed: {e}")),
        }
    }

    /// Removes a plugin that was installed from an archive: its folder is
    /// deleted, and it is enabled no longer. One put there by hand is
    /// refused.
    pub fn remove_plugin(&mut self, remove: &Remove) {
        match mg_plugin::remove(&remove.dir) {
            Ok(()) => {
                if let Some(id) = &remove.id {
                    self.settings.plugins_enabled.retain(|e| e != id);
                    self.forget_plugin_grants(id);
                }
                self.load_plugins();
                self.install_said(Level::Info, format!("Removed {}", remove.name));
            }
            Err(e) => {
                self.install_said(Level::Error, format!("{} was not removed: {e}", remove.name));
            }
        }
    }

    fn install_said(&mut self, level: Level, text: String) {
        self.log.said(level, text.clone());
        self.plugins.install_note = Some((level, text));
    }

    /// Runs what is typed in the plugin console, as a plugin's command
    /// runs; what it logs and returns shows under the console.
    pub fn run_console(&mut self) {
        let code = self.plugins.console.clone();
        // (With what is selected and open, as a command from the Plugins
        // menu has them: to try `ctx.selection` on.)
        let selection = mg_plugin::Selection {
            selected: self.plugin_selection(),
            open: self.plugin_open(),
            together: self.plugin_together(),
        };
        let run = move |input: Input, host: Rc<dyn Host>| {
            mg_plugin::run_console(&code, Input { selection, ..input }, host)
        };
        if self.plugin_run_refused("Console", "Console", true) {
            return;
        }
        self.plugins.console_output.clear();
        self.run_plugin("Console".into(), "Console".into(), true, None, None, run);
    }

    /// Whether a plugin's run can't start now, and why said (to the
    /// console as well for its own): another job under way, whose
    /// question, form and answers are left as they are; or a command held
    /// for the Protected Area window, whose edits and written haks wait
    /// for that answer (a second held run took the first's place). Asked
    /// before an exporter's or importer's file dialog and before the
    /// console is emptied, so nothing is asked or lost for a run refused.
    pub(crate) fn plugin_run_refused(&mut self, name: &str, title: &str, console: bool) -> bool {
        let heading = title.trim_end_matches('…').trim_end_matches("...").trim();
        let text = if let Some(job) = &self.job {
            format!("{name}: {heading}: waiting for {} to finish", job.title)
        } else if self.held_for_protected() {
            format!(
                "{name}: {heading}: not run while the Protected Area window waits for an answer"
            )
        } else {
            return false;
        };
        if console {
            self.plugins.console_output.push((Level::Warning, text.clone()));
        }
        self.log.warn(text);
        true
    }

    /// A job running a plugin's code (`run`), with the window as its host.
    /// `console`: the plugin console's, whose output shows under it too;
    /// `plugin`: whose settings what it sets are.
    pub(crate) fn run_plugin(
        &mut self,
        name: String,
        title: String,
        console: bool,
        granted: Option<Granted>,
        plugin: Option<Plugin>,
        run: impl FnOnce(Input, Rc<dyn Host>) -> Result<Outcome, PluginError> + Send + 'static,
    ) {
        let heading = title.trim_end_matches('…').trim_end_matches("...").trim().to_string();
        // (Another job's question let go of first was never shown again:
        // its job waited until it was called off.)
        if self.plugin_run_refused(&name, &title, console) {
            return;
        }
        // (An event's job that changes nothing says nothing.)
        let quiet = granted.is_some();
        // Its questions are answered in the job's window; where there is
        // none (jobs run to their end at once), from the answers given.
        let ask = self.background_jobs.then(|| Arc::new(Ask::default()));
        let answers = std::mem::take(&mut self.plugins.answers);
        let log = Logged::default();
        let copied = Copied::default();
        let (job_ask, job_log, job_copied) = (ask.clone(), log.clone(), copied.clone());
        let job_name = name.clone();
        self.plugins.form = None;
        self.plugins.ask = ask;
        let plugin_name = name.clone();
        self.start_job(
            format!("{name}: {heading}"),
            move |job| {
                let host = Rc::new(JobHost {
                    progress: job.progress.clone(),
                    log: job_log,
                    ask: job_ask,
                    answers: RefCell::new(answers),
                    granted,
                    copied: job_copied,
                    statuses: job.statuses.clone(),
                });
                let input = Input {
                    nwsync: job.nwsync.clone(),
                    haks: job.haks.clone(),
                    ..Input::new(job.module.clone(), job.game.clone())
                };
                run(input, host)
            },
            move |app, result| {
                if result.is_ok() {
                    app.plugins.copied = copied.lock().unwrap_or_else(|e| e.into_inner()).take();
                }
                let held = app.plugin_finished(
                    plugin.as_ref(),
                    &job_name,
                    &title,
                    console,
                    quiet,
                    result,
                    &log,
                );
                if held {
                    return;
                }
                // (Its panels show what it did.)
                if let Some(p) = &plugin {
                    app.plugins.stale_panels(&p.manifest.id);
                }
                // What it set (`ctx.settings:set`), kept once it is done.
                if let (Some(p), Some(set)) = (&plugin, app.plugins.last_set.take()) {
                    app.keep_plugin_settings(p, &set);
                }
            },
        );
        // Its window is headed by the command's title, the plugin's name
        // on hover (the log names both).
        if let Some(job) = self.job.as_mut() {
            job.plugin = Some((heading, plugin_name));
        }
        if !self.busy() {
            self.plugins.ask = None;
        }
    }

    /// A plugin's job is over: what it logged goes to the log, its edits
    /// in as one command. Returns `true` when the edits are held for the
    /// Protected Area prompt and deferred to [`Self::finish_plugin_apply`].
    #[allow(clippy::too_many_arguments)]
    fn plugin_finished(
        &mut self,
        plugin: Option<&Plugin>,
        name: &str,
        title: &str,
        console: bool,
        quiet: bool,
        result: Result<Outcome, PluginError>,
        log: &Logged,
    ) -> bool {
        self.plugins.ask = None;
        self.plugins.form = None;
        let logged = std::mem::take(&mut *log.lock().unwrap_or_else(|e| e.into_inner()));
        for (l, text) in logged {
            if console {
                self.plugins.console_output.push((level(l), text.clone()));
            }
            self.log.said(level(l), format!("{name}: {text}"));
        }
        let say = |app: &mut Moonglow, l: Level, text: String| {
            if console {
                app.plugins.console_output.push((l, text.clone()));
            }
            app.log.said(l, text);
        };
        let title = title.trim_end_matches('…');
        // Its haks first (the user agreed to each while it ran): the
        // module's edits may name them. Each is kept as it was, so that
        // the edits failing, or their Undo, takes it back.
        let (mut wrote, mut wrote_files) = (false, false);
        let mut written: Vec<mg_plugin::HakWritten> = Vec::new();
        let result = result.and_then(|outcome| {
            let dir = self.install.as_ref().and_then(mg_resman::GameInstall::user_hak_dir);
            for hak in &outcome.haks {
                let Some(dir) = dir.clone() else {
                    return Err(PluginError::Package(format!(
                        "{name}: {title}: there is no user folder to write the hak {} into",
                        hak.name
                    )));
                };
                match hak.write_kept(&dir) {
                    Ok(done) => {
                        wrote = true;
                        let undone = if outcome.edits.is_empty() {
                            "with no edits, Undo doesn't take a hak back"
                        } else {
                            "Edit › Undo takes it back with the edits"
                        };
                        say(
                            self,
                            Level::Info,
                            format!(
                                "{name}: {title} put {} resources into {} ({} replaced; {undone})",
                                done.added + done.replaced,
                                done.path.display(),
                                done.replaced,
                            ),
                        );
                        written.push(done);
                    }
                    Err(e) => {
                        return Err(PluginError::Package(format!(
                            "{name}: {title}: the hak {} was not written: {e}",
                            hak.name
                        )));
                    }
                }
            }
            // Then the files for folders the user chose.
            for folder in &outcome.folders {
                match folder.write() {
                    Ok((new, replaced)) => {
                        wrote_files = true;
                        say(
                            self,
                            Level::Info,
                            format!(
                                "{name}: {title} wrote {} files into {} ({replaced} replaced; Undo doesn't take them back)",
                                new + replaced,
                                folder.dir.display()
                            ),
                        );
                    }
                    Err(e) => {
                        return Err(PluginError::Package(format!(
                            "{name}: {title}: nothing was written into {}: {e}",
                            folder.dir.display()
                        )));
                    }
                }
            }
            Ok(outcome)
        });
        // (Nothing of it goes in: what it wrote into haks is taken back.)
        if result.is_err() {
            wrote |= self.take_haks_back(&mut written, name, title, console);
        }
        if wrote {
            // (A hak the module has already is read again.)
            self.reload_resources(false);
        }
        // What it set, for the caller to keep: of a job that did not fail,
        // and whose edits went in (taken back below where they did not).
        self.plugins.last_set =
            result.as_ref().ok().map(|o| o.settings.clone()).filter(|s| !s.is_empty());
        match result {
            Ok(outcome) if outcome.edits.is_empty() => {
                let wrote_claims = self.write_plugin_claims(&outcome.claims, name, title, console);
                if !console && !wrote && !wrote_files && !wrote_claims && !quiet {
                    say(self, Level::Info, format!("{name}: {title} changed nothing"));
                }
            }
            Ok(outcome) => {
                // (Counted in a set: a command's edits can be tens of
                // thousands, on the window's thread.)
                let n = (outcome.edits.iter().map(|e| *e.key()))
                    .collect::<std::collections::HashSet<_>>()
                    .len();
                let claims = outcome.claims;
                let cmd = Command::new(outcome.label, outcome.edits);
                match self.apply_or_ask(cmd.clone(), Some(crate::Action::FinishPluginApply)) {
                    Ok(true) => {
                        self.plugin_edits_went_in(&claims, &mut written, n, name, title, console)
                    }
                    Ok(false) => {
                        // Held for the Protected Area prompt: keep haks and
                        // settings until confirmed or rolled back.
                        self.plugins.pending_apply = Some(PendingPluginApply {
                            plugin: plugin.cloned(),
                            name: name.to_string(),
                            title: title.to_string(),
                            console,
                            cmd,
                            resources: n,
                            written,
                            settings: self.plugins.last_set.take(),
                            claims,
                        });
                        return true;
                    }
                    Err(e) => {
                        say(self, Level::Error, format!("{name}: {title}: {e}"));
                        let set = self.plugins.last_set.take().is_some();
                        self.plugin_edits_kept_out(&mut written, set, name, title, console);
                    }
                }
            }
            Err(PluginError::Canceled(_)) => {
                say(self, Level::Info, format!("{name}: {title} canceled"))
            }
            Err(e) => say(self, Level::Error, e.to_string()),
        }
        false
    }

    /// Writes the cells of the claims table a command set
    /// (`ctx.project:set_claim`), once its edits have gone in, then reads
    /// the project's files again; each said in the log. Whether any was
    /// written. Not taken back by Undo, as a claim made with Claim This
    /// Area is not.
    fn write_plugin_claims(
        &mut self,
        claims: &[mg_plugin::ClaimWrite],
        name: &str,
        title: &str,
        console: bool,
    ) -> bool {
        if claims.is_empty() {
            return false;
        }
        let project = crate::claims::project(self);
        let file = project.and_then(|p| p.claims.file.clone()).unwrap_or_default();
        let Some(path) = project.and_then(|p| p.claims_path()) else {
            self.log.error(format!("{name}: {title}: the project names no claims table any more"));
            return false;
        };
        let mut wrote = false;
        for c in claims {
            let value = c.value.as_deref().unwrap_or("****");
            let (level, text) = match c.write(&path) {
                Ok(()) => {
                    wrote = true;
                    (
                        Level::Info,
                        format!(
                            "{name}: {title} set {} of {} to {value} in {file} (Undo doesn't take it back)",
                            c.column, c.area
                        ),
                    )
                }
                Err(e) => (
                    Level::Error,
                    format!(
                        "{name}: {title}: {} of {} was not set in {file}: {e}",
                        c.column, c.area
                    ),
                ),
            };
            if console {
                self.plugins.console_output.push((level, text.clone()));
            }
            self.log.said(level, text);
        }
        if wrote {
            crate::claims::reread(self);
        }
        wrote
    }

    /// Finishes applying a plugin run's edits after the builder confirms a
    /// Protected Area prompt.
    pub(crate) fn finish_plugin_apply(&mut self) {
        let Some(mut pending) = self.plugins.pending_apply.take() else { return };
        let console = pending.console;
        let say = |app: &mut Moonglow, l: Level, text: String| {
            if console {
                app.plugins.console_output.push((l, text.clone()));
            }
            app.log.said(l, text);
        };
        match self.apply_or_ask(pending.cmd.clone(), Some(crate::Action::FinishPluginApply)) {
            Ok(true) => {
                let (n, name, title) = (pending.resources, &pending.name, &pending.title);
                let written = &mut pending.written;
                self.plugin_edits_went_in(&pending.claims, written, n, name, title, console);
                if let Some(p) = &pending.plugin {
                    self.plugins.stale_panels(&p.manifest.id);
                    if let Some(set) = pending.settings {
                        self.keep_plugin_settings(p, &set);
                    }
                }
            }
            Ok(false) => {
                self.plugins.pending_apply = Some(pending);
            }
            Err(e) => {
                say(self, Level::Error, format!("{}: {}: {e}", pending.name, pending.title));
                let set = pending.settings.is_some();
                let (name, title) = (&pending.name, &pending.title);
                self.plugin_edits_kept_out(&mut pending.written, set, name, title, console);
            }
        }
    }

    /// Whether a plugin's run or an import is held for the Protected Area
    /// window: no other plugin runs until it is answered. (No other
    /// command is held while the window asks about any: `claims::gate`.)
    pub(crate) fn held_for_protected(&self) -> bool {
        self.plugins.pending_apply.is_some() || self.pending_import.is_some()
    }

    /// Whether an event's job of a plugin waits to run.
    pub(crate) fn plugin_events_waiting(&self) -> bool {
        !self.plugins.events.is_empty()
    }

    /// Rolls back any pending plugin hak writes held for a Protected Area
    /// prompt when cancelled or when the module is closed.
    pub(crate) fn cancel_pending_plugin_apply(&mut self) {
        let Some(mut pending) = self.plugins.pending_apply.take() else { return };
        let set = pending.settings.is_some();
        let (name, title) = (&pending.name, &pending.title);
        self.plugin_edits_kept_out(&mut pending.written, set, name, title, pending.console);
    }

    /// A plugin run's edits went in (at once, or after the Protected Area
    /// window): the claims table's cells it set are written, its haks go
    /// with its step of Undo, and the log says it changed `n` resources.
    fn plugin_edits_went_in(
        &mut self,
        claims: &[mg_plugin::ClaimWrite],
        written: &mut Vec<mg_plugin::HakWritten>,
        n: usize,
        name: &str,
        title: &str,
        console: bool,
    ) {
        self.write_plugin_claims(claims, name, title, console);
        // (Its haks go with its step of Undo.)
        if !written.is_empty()
            && let Some(step) = self.ws.as_ref().and_then(|w| w.last_step())
        {
            self.plugins.hak_steps.push((step, std::mem::take(written)));
        }
        let s = if n == 1 { "" } else { "s" };
        let text = format!("{name}: {title} changed {n} resource{s} (Edit › Undo takes it back)");
        if console {
            self.plugins.console_output.push((Level::Info, text.clone()));
        }
        self.log.said(Level::Info, text);
    }

    /// A plugin run's edits did not go in (they failed, or the Protected
    /// Area window was called off): its haks are taken back (and read
    /// again where one changed), and the log says what it `set` is not
    /// kept.
    fn plugin_edits_kept_out(
        &mut self,
        written: &mut Vec<mg_plugin::HakWritten>,
        set: bool,
        name: &str,
        title: &str,
        console: bool,
    ) {
        if self.take_haks_back(written, name, title, console) {
            self.reload_resources(false);
        }
        if set {
            let text = format!("{name}: {title}: what it set is not kept");
            if console {
                self.plugins.console_output.push((Level::Info, text.clone()));
            }
            self.log.said(Level::Info, text);
        }
    }
}

impl Moonglow {
    /// Takes back what a plugin's command wrote into haks, whose edits did
    /// not go in: whether a hak changed.
    fn take_haks_back(
        &mut self,
        written: &mut Vec<mg_plugin::HakWritten>,
        name: &str,
        title: &str,
        console: bool,
    ) -> bool {
        let mut changed = false;
        for mut done in written.drain(..).rev() {
            let (level, text) = match done.undo() {
                Ok(()) => {
                    changed = true;
                    let how = if done.was_there() { "as it was" } else { "not made" };
                    (Level::Info, format!("{name}: {title}: {} {how}", done.path.display()))
                }
                Err(e) => (Level::Warning, format!("{name}: {title}: {e}")),
            };
            if console {
                self.plugins.console_output.push((level, text.clone()));
            }
            self.log.said(level, text);
        }
        changed
    }

    /// After Undo (`redo`: Redo) of step `step`: takes back (writes again)
    /// the haks a plugin's command wrote with it.
    pub(crate) fn plugin_haks_follow(&mut self, step: Option<u64>, redo: bool) {
        // (Those of steps gone, dropped from Redo or of another module, go.)
        match &self.ws {
            Some(ws) => self.plugins.hak_steps.retain(|(s, _)| ws.has_step(*s)),
            None => self.plugins.hak_steps.clear(),
        }
        let Some(step) = step else { return };
        let Some((_, haks)) = self.plugins.hak_steps.iter_mut().find(|(s, _)| *s == step) else {
            return;
        };
        let mut said = Vec::new();
        let mut changed = false;
        let order: Vec<usize> =
            if redo { (0..haks.len()).collect() } else { (0..haks.len()).rev().collect() };
        for i in order {
            let done = &mut haks[i];
            match if redo { done.redo() } else { done.undo() } {
                Ok(()) => {
                    changed = true;
                    let what = match (redo, done.was_there()) {
                        (true, _) => "written again",
                        (false, true) => "as it was",
                        (false, false) => "taken away (the plugin made it)",
                    };
                    said.push((Level::Info, format!("{}: {what}", done.path.display())));
                }
                Err(e) => said.push((Level::Warning, e)),
            }
        }
        for (l, text) in said {
            self.log.said(l, text);
        }
        if changed {
            self.reload_resources(false);
        }
    }
}

/// The keys the enabled plugins' commands ask for, as their own until the
/// user chooses others.
pub(crate) fn register_keys(keymap: &mut crate::keys::Keymap, commands: &[PluginCommand]) {
    for c in commands {
        let keys = c.key.as_deref().and_then(crate::keys::from_text).into_iter().collect();
        keymap.set_default(&c.key_id, keys);
    } // (Quick Open's Ctrl+P is theirs where they have it.)
    keymap.give_way();
}

/// A running plugin's question, in the job's window: something to read, a
/// yes or no, or a form. Its body is drawn in `ui`; what it gives back is
/// its footer ([`crate::widgets::Foot`]) and the question, which
/// [`question_answer`] answers once the footer has been drawn. `None` when
/// it asks nothing now.
pub(crate) fn question_ui(
    app: &mut Moonglow,
    ui: &mut egui::Ui,
) -> Option<(crate::widgets::Foot, Question)> {
    use crate::widgets::Foot;
    let ask = app.plugins.ask.clone()?;
    let Some(question) = ask.pending() else {
        app.plugins.form = None;
        return None;
    };
    let mut picked = None;
    let foot = match &question {
        Question::Message(text) => {
            ui.label(text);
            // (No leave button: Escape is its OK, as Enter is.)
            Foot::new().main("OK", true).main_on_escape()
        }
        Question::Confirm(text) => {
            ui.label(text);
            Foot::new().main("Yes", true).no_enter().leave("No")
        }
        Question::Form { title, fields } => {
            // (Its title is the window's heading already, the command's.)
            let heading = app.job.as_ref().and_then(|j| j.plugin.as_ref()).map(|p| p.0.clone());
            let values = form_values(app, &question, fields);
            if !title.is_empty() && heading.as_deref() != Some(title.as_str()) {
                crate::widgets::section_heading(ui, title);
            }
            picked = form_grid(ui, fields, values);
            Foot::new().main("OK", true).cancel()
        }
        Question::File { title, extensions } => {
            let what = if title.is_empty() { "The plugin asks for a file." } else { title };
            ui.label(what);
            if !extensions.is_empty() {
                let kinds: Vec<String> = extensions.iter().map(|e| format!(".{e}")).collect();
                ui.weak(format!("It reads {}.", kinds.join(", ")));
            }
            Foot::new().main("Choose File…", true).cancel()
        }
        Question::Page(page) => {
            // (Not again under the window's heading, the wizard's title.)
            let window = app.job.as_ref().and_then(|j| j.plugin.as_ref()).map(|p| p.0.clone());
            let values = form_values(app, &question, &page.fields);
            let heading = if page.title.is_empty() { &page.wizard } else { &page.title };
            if window.as_deref() != Some(heading.trim_end_matches('…').trim()) {
                crate::widgets::section_heading(ui, heading);
            }
            ui.weak(format!("Page {} of {}", page.step, page.steps));
            if !page.text.is_empty() {
                ui.add_space(4.0);
                ui.label(&page.text);
            }
            ui.add_space(6.0);
            picked = form_grid(ui, &page.fields, values);
            if let Some(error) = &page.error {
                ui.add_space(4.0);
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            let next = if page.last { "Finish" } else { "Next >" };
            Foot::new().button("< Back", page.back).main(next, true).cancel()
        }
        Question::Folder { title } => {
            let what = if title.is_empty() { "The plugin asks for a folder." } else { title };
            ui.label(what);
            ui.weak("It can read the files in the folder you choose, and nothing outside it.");
            Foot::new().main("Choose Folder…", true).cancel()
        }
    };
    preview_picked(app, picked);
    Some((foot, question))
}

/// What the footer drawn after [`question_ui`] answered: the question's
/// buttons, Enter and Escape.
pub(crate) fn question_answer(
    app: &mut Moonglow,
    question: &Question,
    pressed: &crate::widgets::Pressed,
) {
    let Some(ask) = app.plugins.ask.clone() else { return };
    let (main, cancelled) = (pressed.main(), pressed.cancelled());
    let named = |fields: &[mg_plugin::FormField], values: &[serde_json::Value]| {
        fields.iter().zip(values.iter()).map(|(f, v)| (f.id.clone(), v.clone())).collect()
    };
    match question {
        Question::Message(_) => {
            if main {
                ask.answer(Some(Answer::Yes));
            }
        }
        Question::Confirm(_) => {
            if main {
                ask.answer(Some(Answer::Yes));
            }
            if cancelled {
                ask.answer(Some(Answer::No));
            }
        }
        Question::Form { fields, .. } => {
            if main {
                let values = form_values(app, question, fields).clone();
                ask.answer(Some(Answer::Values(named(fields, &values))));
            } else if cancelled {
                ask.answer(None);
            }
        }
        Question::File { title, extensions } => {
            if main && let Some(path) = app.dialogs.open_file_of(title, extensions) {
                ask.answer(Some(Answer::Path(path)));
            }
            if cancelled {
                ask.answer(None);
            }
        }
        Question::Page(page) => {
            let back = pressed.clicked("< Back");
            if main || back {
                let values = form_values(app, question, &page.fields).clone();
                ask.answer(Some(Answer::Page { values: named(&page.fields, &values), back }));
            } else if cancelled {
                ask.answer(None);
            }
        }
        Question::Folder { title } => {
            let what = if title.is_empty() { "The plugin asks for a folder." } else { title };
            if main && let Some(path) = app.dialogs.pick_folder(what, None) {
                ask.answer(Some(Answer::Path(path)));
            }
            if cancelled {
                ask.answer(None);
            }
        }
    }
}

/// The values of a form (or a wizard's page) being filled: from its
/// defaults when it is first shown.
fn form_values<'a>(
    app: &'a mut Moonglow,
    question: &Question,
    fields: &[mg_plugin::FormField],
) -> &'a mut Vec<serde_json::Value> {
    let fresh = !matches!(&app.plugins.form, Some((q, _)) if q == question);
    if fresh {
        let defaults = fields.iter().map(|f| f.kind.default_value()).collect();
        app.plugins.form = Some((question.clone(), defaults));
    }
    &mut app.plugins.form.get_or_insert_with(|| (question.clone(), Vec::new())).1
}

/// A form's color being picked for a variable (a color field's
/// `variable`, API 0.8): the job's placed objects (those selected, as the
/// window is held while it runs) drawn with it set to the color, as the
/// Variables page's picker draws them; nothing is set.
fn preview_picked(app: &mut Moonglow, picking: Option<(String, [u8; 3])>) {
    if picking.is_some() {
        let on = app.plugin_selection();
        preview_picked_on(app, picking, &on);
    }
}

/// [`preview_picked`] on the placed objects of `on` (a panel's color
/// field's, API 0.9: those selected when its picker opened).
pub(crate) fn preview_picked_on(
    app: &mut Moonglow,
    picking: Option<(String, [u8; 3])>,
    on: &[mg_plugin::Selected],
) {
    let Some((variable, rgb)) = picking else { return };
    let value = mg_plugin::color_text(rgb);
    for s in on {
        let mg_plugin::Selected::Object { .. } = s else { continue };
        let (key, path) = s.place();
        let Some(Ok(doc)) = app.ws.as_mut().map(|ws| ws.doc(&key)) else { continue };
        let Some(o) = path.get(&doc.root) else { continue };
        let list = o.list("VarTable").unwrap_or(&[]);
        let set = crate::blueprint::tint::with_local(list, &variable, Some(&value));
        app.var_preview_next.push((key, path, set));
    }
}

/// A form's fields, each with its label, and what was typed into them;
/// a color being picked for a variable (its field's `variable`).
fn form_grid(
    ui: &mut egui::Ui,
    fields: &[mg_plugin::FormField],
    values: &mut [serde_json::Value],
) -> Option<(String, [u8; 3])> {
    let mut picking = None;
    egui::Grid::new("plugin-form").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        for (f, value) in fields.iter().zip(values.iter_mut()) {
            crate::widgets::field_label(ui, &f.label);
            let drawn = field_widget(ui, ("plugin-form", &f.id), f, value);
            if drawn.picking.is_some() {
                picking = drawn.picking;
            }
            ui.end_row();
        }
    });
    picking
}

/// What a field (a form's, or a panel's) was this frame.
#[derive(Debug, Default)]
pub(crate) struct FieldDrawn {
    /// A color being picked for a variable (its `variable`), and the color.
    pub picking: Option<(String, [u8; 3])>,
    /// The user is at it: its picker open, the keyboard in it, a number
    /// being dragged.
    pub editing: bool,
    /// What the user did sets it (a panel's field's `command`, API 0.9):
    /// a color's picker closed (or a color pasted on its swatch), text
    /// or a number let go, a check or a choice changed.
    pub set: bool,
}

/// A field's widget, its value `value` (as the field gives it back:
/// text, a number, true or false, a choice's text, a color's
/// `"#rrggbb"`), its ids from `salt`.
pub(crate) fn field_widget(
    ui: &mut egui::Ui,
    salt: impl egui::AsIdSalt,
    f: &mg_plugin::FormField,
    value: &mut serde_json::Value,
) -> FieldDrawn {
    let mut drawn = FieldDrawn::default();
    ui.push_id(salt, |ui| match &f.kind {
        FieldKind::Text { .. } => {
            let mut text = value.as_str().unwrap_or_default().to_string();
            let r = ui.add(mg_uikit::text_field(&mut text).desired_width(220.0));
            drawn.editing = r.has_focus();
            drawn.set = r.lost_focus();
            *value = serde_json::json!(text);
        }
        FieldKind::Number { min, max, .. } => {
            let (min, max) = (min.unwrap_or(f64::MIN), max.unwrap_or(f64::MAX));
            // (A value outside its limits, one kept from a render whose
            // limits were others, is held to them here: the widget would
            // do so and say it changed, which is no setting of the
            // user's and ran a panel's field's command as it was drawn.)
            let mut n = value.as_f64().unwrap_or_default().max(min).min(max);
            let r = ui.add(egui::DragValue::new(&mut n).range(min..=max));
            drawn.editing = r.dragged() || r.has_focus();
            drawn.set = r.drag_stopped() || r.lost_focus() || (r.changed() && !drawn.editing);
            *value = serde_json::json!(n);
        }
        FieldKind::Check { .. } => {
            let mut on = value.as_bool().unwrap_or_default();
            drawn.set = ui.check_box(&mut on, "").changed();
            *value = serde_json::json!(on);
        }
        FieldKind::Choice { choices, .. } => {
            let mut chosen = value.as_str().unwrap_or_default().to_string();
            let was = chosen.clone();
            let r = choice_box(ui, &mut chosen, choices);
            drawn.editing = egui::Popup::is_id_open(ui.ctx(), r.id.with("popup"));
            drawn.set = chosen != was;
            *value = serde_json::json!(chosen);
        }
        FieldKind::Color { default, variable } => {
            let mut rgb = value.as_str().and_then(mg_plugin::color_of).unwrap_or(*default);
            ui.horizontal(|ui| {
                let (open, changed) = ui
                    .push_id("color", |ui| {
                        let popup = ui.auto_id_with("popup");
                        let r = crate::color_button::edit_srgb(ui, &mut rgb)
                            .on_hover_text("Pick the color");
                        (egui::Popup::is_id_open(ui.ctx(), popup), r.changed())
                    })
                    .inner;
                ui.monospace(mg_plugin::color_text(rgb));
                if open && let Some(v) = variable {
                    drawn.picking = Some((v.clone(), rgb));
                }
                // (Its picker closed this frame: it was open the last.)
                let was_open_id = ui.scope_id().with("color-open");
                let was_open = ui.data(|d| d.get_temp::<bool>(was_open_id)).unwrap_or(false);
                ui.data_mut(|d| d.insert_temp(was_open_id, open));
                drawn.editing = open;
                drawn.set = !open && (was_open || changed);
            });
            *value = serde_json::json!(mg_plugin::color_text(rgb));
        }
    });
    drawn
}

/// How wide a choice's swatch is (API 0.9), and the room its text leaves
/// before it.
const SWATCH: f32 = 12.0;
const SWATCH_ROOM: f32 = SWATCH + 6.0;

/// A choice's dropdown: its options' texts, each with its swatch where it
/// has a color (API 0.9), in the list and in the box.
fn choice_box(
    ui: &mut egui::Ui,
    chosen: &mut String,
    choices: &[mg_plugin::Choice],
) -> egui::Response {
    let swatches = choices.iter().any(|c| c.color.is_some());
    // Leave room on plain rows too, so all the labels line up.
    let label = |ui: &egui::Ui, text: &str| -> egui::WidgetText {
        if !swatches {
            return text.to_owned().into();
        }
        let font = egui::TextStyle::Button.resolve(ui.style());
        let mut job = egui::text::LayoutJob::default();
        job.append(text, SWATCH_ROOM, egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER));
        job.into()
    };
    let row = |ui: &mut egui::Ui, c: &mg_plugin::Choice, selected: bool| {
        let r = ui.selectable_label(selected, label(ui, &c.text));
        if let Some(rgb) = c.color {
            swatch(ui, r.rect, rgb);
        }
        r
    };
    // Keep indices while the list is open. Only the chosen text goes
    // back to the plugin, never the filter or a position among matches.
    let current = choices.iter().position(|c| c.text == *chosen);
    let list = crate::widgets::dropdown("choice").selected_text(label(ui, chosen));
    let (r, pick) = if choices.len() > crate::widgets::FILTERED_CHOICES {
        list.show_filtered_choice(ui, choices, current, |c| &c.text, row)
    } else {
        let places = || (0..choices.len()).collect::<Vec<_>>();
        let mut at = current.unwrap_or(usize::MAX);
        let r = if swatches {
            list.show_with(ui, &mut at, places, |ui, at| {
                for (i, c) in choices.iter().enumerate() {
                    if row(ui, c, i == *at).clicked() {
                        *at = i;
                    }
                }
            })
        } else {
            list.show(ui, &mut at, &places(), |i| choices[*i].text.as_str())
        };
        (r, Some(at))
    };
    if let Some(rgb) = current.and_then(|i| choices[i].color) {
        swatch(ui, r.rect, rgb);
    }
    if pick != current
        && let Some(c) = pick.and_then(|i| choices.get(i))
    {
        chosen.clone_from(&c.text);
    }
    r
}

/// A choice's swatch, at the left of a row (or of the box) `rect`, in the
/// room its text leaves.
fn swatch(ui: &egui::Ui, rect: egui::Rect, [r, g, b]: [u8; 3]) {
    let left = rect.left() + ui.spacing().button_padding.x;
    let at = egui::Rect::from_min_size(
        egui::pos2(left, rect.center().y - SWATCH / 2.0),
        egui::vec2(SWATCH, SWATCH),
    );
    ui.painter().rect_filled(at, 2.0, egui::Color32::from_rgb(r, g, b));
    let stroke = ui.visuals().widgets.noninteractive.fg_stroke;
    ui.painter().rect_stroke(at, 2.0, (1.0, stroke.color), egui::StrokeKind::Inside);
}

/// Plugins › Manage Plugins, a document tab (M4's U29, as U26 made the
/// Appearance Gallery one; a window before): the plugins installed, each to
/// enable; where they are kept; and the console, on one scroll. A tab or a
/// window as Options' Open editors says, with no module open too; kept in
/// the open tabs as the other tools' tabs are. Its own dialogs (Remove,
/// Replace, Settings, This Project Comes with Plugins) stay dialogs.
/// A folder's path on the Plugins tab: given the room to the tab's right
/// edge, past the page's width (M4's U29 review: it was cut with "…" at the
/// page's edge beside free room), and cut only where that is too little,
/// its whole in its tip.
fn path_label(ui: &mut egui::Ui, text: egui::RichText) -> egui::Response {
    let whole = text.text().to_string();
    let room = (ui.clip_rect().right() - 8.0 - ui.cursor().min.x).max(ui.available_width());
    let height = ui.spacing().interact_size.y;
    ui.allocate_ui(egui::vec2(room, height), |ui| ui.add(egui::Label::new(text).truncate()))
        .inner
        .on_hover_text(whole)
}

enum PreviewAction {
    Set(bool),
    Retry,
}

/// A builder can switch off a plugin's display values without touching
/// its settings or the permissions that enabling it again would reset.
fn preview_controls(
    ui: &mut egui::Ui,
    status: &PreviewStatus,
    mut on: bool,
) -> Option<PreviewAction> {
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if ui
            .check_box(&mut on, "Preview shader values")
            .on_hover_text("Use this plugin's shader values in previews across all projects")
            .changed()
        {
            action = Some(PreviewAction::Set(on));
        }
        if !on {
            ui.weak("Previews off");
        }
        if !status.shaders {
            ui.weak("Shaders off").on_hover_text("Turn on Shaders in the area view");
        }
        if !on || !status.shaders {
            return;
        }
        // Wrap between counts, keeping each number with its label.
        let applied = match status.contributing {
            0 => "No previews affected".to_owned(),
            1 => "Applied to 1 preview".to_owned(),
            n => format!("Applied to {n} previews"),
        };
        ui.add(egui::Label::new(egui::RichText::new(applied).weak()).extend());
        if status.pending > 0 {
            ui.add(egui::Label::new(format!("{} pending", status.pending)).extend());
        }
        if status.deferred > 0 {
            ui.add(egui::Label::new(format!("{} deferred", status.deferred)).extend())
                .on_hover_text("Waiting for room to process more previews");
        }
        if status.failed > 0 {
            let failed = egui::RichText::new(format!("{} failed", status.failed))
                .color(ui.visuals().error_fg_color);
            ui.add(egui::Label::new(failed).extend());
            if ui
                .small_button("Retry")
                .on_hover_text("Try this plugin's failed previews again")
                .clicked()
            {
                action = Some(PreviewAction::Retry);
            }
        }
    });
    if on
        && status.shaders
        && let Some(error) = &status.error
    {
        ui.colored_label(ui.visuals().error_fg_color, error);
    }
    action
}

pub(crate) fn tab(app: &mut Moonglow, ui: &mut egui::Ui) {
    let mut preview_action = None;
    let (mut reload, mut toggle, mut run_console, mut install) = (false, None, false, false);
    let mut remove = None;
    let mut forgotten = None;
    let (mut toggle_project, mut open_settings, mut run_tests) = (None, None, None);
    let mut toggle_program = None;
    let allowed: std::collections::HashMap<String, usize> = (app.plugins.installed.iter())
        .filter_map(|i| i.plugin.as_ref().ok())
        .map(|p| (p.manifest.id.clone(), app.plugin_grants(&p.manifest.id)))
        .collect();
    // The project's plugins: what the user answered for each, and the
    // installed ones they stand in for.
    let trusts: std::collections::HashMap<String, mg_plugin::project::Trust> =
        (app.project_plugins().into_iter())
            .filter_map(|p| Some((p.manifest.id.clone(), app.project_trust(p)?)))
            .collect();
    let shadowed: Vec<String> =
        (trusts.iter()).filter(|(_, t)| t.runs()).map(|(id, _)| id.clone()).collect();
    let margin = egui::Margin { left: 12, right: 12, top: 10, bottom: 10 };
    // (A field or button reached by Tab is brought into sight.)
    crate::tool_sections::scrolled_in(ui, "plugins-tab", margin, |ui| {
        ui.set_max_width(PAGE_MOST.min(ui.available_width()));
        ui.label(
            "A plugin adds commands and checks. Each starts disabled. A script runs in a sandbox. \
             It can read the module and game data and send edits you can undo. It cannot reach \
             your files unless you give it access.",
        );
        crate::plugin_programs::tab_note(app, ui);
        ui.weak(format!(
            "Plugins are experimental: the plugin API ({}) is new, and a later release may \
                 change it.",
            mg_plugin::API
        ));
        // How long what plugins do within a save, a paste or a
        // wizard's Finish may take.
        ui.horizontal(|ui| {
            let mut seconds = app.plugin_event_budget().as_secs() as u32;
            crate::widgets::field_label(ui, "Time within a save or a paste").on_hover_text(
                "How long plugin handlers may run in a save, paste or wizard Finish. One \
                 stopped at the limit lets the save, paste or wizard go on.",
            );
            let r = ui
                .add(egui::DragValue::new(&mut seconds).range(1..=MOST_EVENT_SECONDS).suffix(" s"));
            if r.changed() {
                app.settings.plugin_event_seconds = seconds;
            }
        });
        ui.add_space(4.0);
        // The buttons first, the folder under them: its path may be
        // longer than the window is wide.
        ui.horizontal(|ui| {
            install = ui
                .add_enabled(app.plugin_dir.is_some(), egui::Button::new("Install from File…"))
                .on_hover_text("Install a plugin from its zip archive, off until you enable it")
                .clicked();
            reload = ui
                .button("Reload")
                .on_hover_text("Read the folder again: a plugin copied in, or changed")
                .clicked();
            if let Some(dir) = app.plugin_dir.clone()
                && ui
                    .button("Open Folder")
                    .on_hover_text("Open the plugins folder (it is made if it is not there)")
                    .clicked()
            {
                crate::widgets::open_folder(ui.ctx(), &dir, &mut app.log);
            }
        });
        ui.horizontal(|ui| {
            crate::widgets::field_label(ui, "Folder");
            match &app.plugin_dir {
                Some(dir) => {
                    let path = dir.display().to_string();
                    path_label(ui, egui::RichText::new(&path));
                }
                None => {
                    ui.weak("none");
                }
            }
        });
        if let Some((l, note)) = &app.plugins.install_note {
            ui.colored_label(l.color(ui), note);
        }
        if app.no_plugins {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "Started with --no-plugins: none are loaded.",
            );
        }
        ui.separator();
        {
            // (Started without plugins, none are listed: said above.)
            if !app.plugins.installed.iter().any(|i| !i.project) && !app.no_plugins {
                ui.weak(
                    "No plugins are installed. Install one from its archive (Install from \
                         File…), or copy a plugin's folder into the folder above.",
                );
            }
            // Remove, for what Install from File put there.
            let mut remove_button = |ui: &mut egui::Ui, installed: &Installed, name: String| {
                let id = installed.plugin.as_ref().ok().map(|p| p.manifest.id.clone());
                let tip = if installed.from_archive {
                    "Delete this plugin's folder from the plugins folder"
                } else {
                    "Not installed from a file: to remove it, delete its folder (Open Folder)"
                };
                let button = egui::Button::new("Remove…").small();
                if ui
                    .add_enabled(installed.from_archive, button)
                    .on_hover_text(tip)
                    .on_disabled_hover_text(tip)
                    .clicked()
                {
                    remove = Some(Remove { dir: installed.dir.clone(), name, id });
                }
            };
            // Those installed, then the open project's own.
            let ours = app.project_root();
            let mut project_heading = false;
            let mut listed_previews = std::collections::HashSet::new();
            for installed in &app.plugins.installed {
                if installed.project && !std::mem::replace(&mut project_heading, true) {
                    ui.separator();
                    crate::widgets::section_heading(ui, "This Project's Plugins");
                    let folder = ours
                        .as_ref()
                        .zip(app.ws.as_ref())
                        .map(|(r, ws)| mg_plugin::project::folder(r, &ws.module.project_file));
                    if let Some(folder) = folder {
                        let path = folder.display().to_string();
                        path_label(ui, egui::RichText::new(&path).weak());
                    }
                    ui.label(
                        "They come with the project's checkout. Each runs only once you \
                             allow it, as it is then: one that changes is off until you allow it \
                             again. Your answers are yours alone, kept in Moonglow's own \
                             settings, never in the project.",
                    );
                    ui.add_space(4.0);
                }
                match &installed.plugin {
                    Ok(p) => {
                        let m = &p.manifest;
                        let trust = trusts.get(&m.id).filter(|_| installed.project);
                        let external = m.is_external();
                        let mut on = match trust {
                            _ if external => crate::plugin_programs::is_on(app, p),
                            Some(t) => t.runs(),
                            None => app.plugin_enabled(&m.id),
                        };
                        let preview = app.plugins.preview_status.get(&m.id).filter(|_| on);
                        // (Wrapped: in a narrow tab its buttons ran past the
                        // edge, Settings… and Run Tests cut: M4's U29 review.)
                        ui.horizontal_wrapped(|ui| {
                            let label = format!("{} {}", m.name, m.version);
                            if ui.check_box(&mut on, egui::RichText::new(&label).strong()).changed()
                            {
                                match trust {
                                    _ if external => {
                                        let dir = installed.dir.clone();
                                        toggle_program = Some((dir, installed.project, on));
                                    }
                                    Some(_) => toggle_project = Some((m.id.clone(), on)),
                                    None => toggle = Some((m.id.clone(), on)),
                                }
                            }
                            ui.weak(&m.id);
                            if external {
                                crate::plugin_programs::badge(ui);
                            }
                            if installed.project {
                                ui.weak("· the project's").on_hover_text(
                                    "It comes with the project's checkout (its plugins \
                                         folder): to remove it, the project removes it",
                                );
                            } else {
                                remove_button(ui, installed, label);
                            }
                            if !m.settings.is_empty()
                                && ui
                                    .small_button("Settings…")
                                    .on_hover_text("The values this plugin keeps")
                                    .clicked()
                            {
                                open_settings = Some(m.id.clone());
                            }
                            // (Its own tests, as `mg plugin test` runs them.)
                            // (A program's tests run its program: only once
                            // it is allowed.)
                            if let Ok(p) = &installed.plugin
                                && installed.has_tests
                                && ui
                                    .add_enabled(
                                        !external || crate::plugin_programs::is_on(app, p),
                                        egui::Button::new("Run Tests").small(),
                                    )
                                    .on_hover_text(
                                        "Its own tests (tests/*.toml), on their fixtures: \
                                             the log says what each came to",
                                    )
                                    .on_disabled_hover_text("Allow its program first")
                                    .clicked()
                            {
                                run_tests = Some(p.clone());
                            }
                        });
                        ui.indent(("plugin", &installed.dir), |ui| {
                            if external {
                                crate::plugin_programs::listed(app, ui, p);
                            } else if let Some(t) = trust {
                                trust_line(ui, t);
                            }
                            if !installed.project && shadowed.contains(&m.id) {
                                ui.weak(
                                    "The project has a plugin of this id, which runs in \
                                         its stead while the project is open.",
                                );
                            } else if let Some(status) = preview
                                && listed_previews.insert(m.id.as_str())
                            {
                                let enabled =
                                    !app.settings.disabled_plugin_previews.contains(&m.id);
                                if let Some(action) = preview_controls(ui, status, enabled) {
                                    preview_action = Some((m.id.clone(), action));
                                }
                            }
                            if !m.description.is_empty() {
                                ui.label(&m.description);
                            }
                            let by = match m.authors.as_slice() {
                                [] => String::new(),
                                authors => format!("By {}. ", authors.join(", ")),
                            };
                            ui.weak(format!("{by}License: {}.", m.license));
                            adds(ui, m);
                            let allowed = allowed.get(&m.id).copied().unwrap_or(0);
                            if allowed > 0 {
                                ui.horizontal(|ui| {
                                    ui.weak(format!(
                                        "Allowed before, and not asked again: {allowed}"
                                    ));
                                    let forget = ui.small_button("Forget").on_hover_text(
                                        "It asks again for the folder it writes into, \
                                             and for your leave",
                                    );
                                    if forget.clicked() {
                                        forgotten = Some(m.id.clone());
                                    }
                                });
                            }
                        });
                    }
                    Err(e) => {
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(ui.visuals().error_fg_color, e);
                            if !installed.project {
                                let folder = installed.dir.file_name().unwrap_or_default();
                                let name = folder.to_string_lossy().into_owned();
                                remove_button(ui, installed, name);
                            }
                        });
                    }
                }
                ui.add_space(4.0);
            }
        }
        ui.separator();
        egui::CollapsingHeader::new("Console").icon(mg_uikit::collapsing_icon).show(ui, |ui| {
            ui.label(
                "Try the plugin API on the open module: mg and ctx are at hand; what the code \
                 returns is shown, and its edits go in as one step.",
            );
            let field = egui::TextEdit::multiline(&mut app.plugins.console)
                .code_editor()
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text("return ctx.module:resources(\"utc\")");
            crate::widgets::text_area(ui, egui::Id::unique("plugin-console"), field);
            run_console = ui.add_enabled(app.ws.is_some(), egui::Button::new("Run")).clicked();
            for (l, line) in &app.plugins.console_output {
                ui.label(egui::RichText::new(line).monospace().color(l.color(ui)));
            }
        });
    });
    if let Some((id, on)) = toggle {
        app.enable_plugin(&id, on);
    }
    if let Some((id, action)) = preview_action {
        let disabled = &mut app.settings.disabled_plugin_previews;
        let retry = &mut app.plugins.preview_retry;
        match action {
            PreviewAction::Set(true) => disabled.retain(|p| p != &id),
            PreviewAction::Set(false) => {
                retry.retain(|p| p != &id);
                disabled.push(id);
            }
            PreviewAction::Retry => {
                if !retry.contains(&id) {
                    retry.push(id);
                }
            }
        }
    }
    if let Some((dir, project, on)) = toggle_program {
        app.turn_program(&dir, project, on);
    }
    if let Some((id, on)) = toggle_project {
        app.allow_project_plugin(&id, on);
    }
    if let Some(id) = open_settings {
        app.open_plugin_settings(&id);
    }
    if let Some(p) = run_tests {
        app.run_plugin_tests(p);
    }
    if let Some(id) = forgotten {
        app.forget_plugin_grants(&id);
    }
    if reload {
        app.plugins.install_note = None;
        app.load_plugins();
    }
    if install {
        app.install_plugin();
    }
    if remove.is_some() {
        app.plugins.remove = remove;
    }
    if run_console {
        app.run_console();
    }
}

/// The most width the Plugins tab's page takes: its lines are read, not
/// spread across a wide window.
const PAGE_MOST: f32 = 760.0;

/// What a plugin adds, as the Plugins tab and the project's question
/// list it: its commands (and the menus they are in), checks, what it does
/// by itself, and its settings (and where each is kept).
pub(crate) fn adds(ui: &mut egui::Ui, m: &mg_plugin::Manifest) {
    for c in &m.commands {
        // (And the right-click menus it is in.)
        let menus = match c.targets.as_slice() {
            [] => String::new(),
            t => {
                let names: Vec<String> = t.iter().map(|t| t.name()).collect();
                format!(" (right-click: {})", names.join(", "))
            }
        };
        // (Its submenus' names before its title: Make › Crafting › Workbench.)
        let title = c.path_title();
        let title = title.trim_end_matches('…');
        ui.label(format!("Command: {title}{menus}")).on_hover_text(&c.hint);
    }
    for c in &m.checks {
        ui.label(format!("Check: {}", c.title));
    }
    for e in &m.events {
        ui.label(format!("By itself, {}: {}", e.said(), e.id));
    }
    for e in &m.exporters {
        let of = if e.targets.is_empty() { "" } else { " (of what is selected)" };
        ui.label(format!("Export: {}{of}", e.title.trim_end_matches('…'))).on_hover_text(&e.hint);
    }
    for e in &m.importers {
        ui.label(format!("Import: {}", e.title.trim_end_matches('…'))).on_hover_text(&e.hint);
    }
    for e in &m.wizards {
        ui.label(format!("Wizard: {}", e.title.trim_end_matches('…'))).on_hover_text(&e.hint);
    }
    for e in &m.panels {
        ui.label(format!("Panel: {}", e.title)).on_hover_text(&e.hint);
    }
    for e in &m.layers {
        ui.label(format!("Layer: {}", e.title)).on_hover_text(&e.hint);
    }
    if let Some(preview) = &m.preview {
        let kinds = preview.kinds.iter().map(|k| k.name()).collect::<Vec<_>>().join(", ");
        ui.label(format!("Material previews for {kinds}"));
    }
    // Its settings, by where they are kept (the team's are written into
    // the project's moonglow.toml).
    for (scope, words) in [
        (mg_plugin::Scope::Project, "Settings the team shares (the project's moonglow.toml)"),
        (mg_plugin::Scope::UserProject, "Settings of yours for this project"),
        (mg_plugin::Scope::User, "Settings of yours"),
    ] {
        let each: Vec<&str> =
            m.settings.iter().filter(|d| d.scope == scope).map(|d| d.shown()).collect();
        if !each.is_empty() {
            ui.label(format!("{words}: {}", each.join(", ")));
        }
    }
}

/// Where a setting is kept, in a word or two.
fn scope_short(scope: mg_plugin::Scope) -> &'static str {
    match scope {
        mg_plugin::Scope::User => "yours",
        mg_plugin::Scope::Project => "the team's",
        mg_plugin::Scope::UserProject => "yours, for this project",
    }
}

/// What the user answered for a project's plugin, under its name.
fn trust_line(ui: &mut egui::Ui, t: &mg_plugin::project::Trust) {
    use mg_plugin::project::Trust;
    match t {
        Trust::Allowed => ui.label("Allowed, as it is now: it runs."),
        Trust::Unasked => ui.weak("Not allowed yet: it is off until you allow it."),
        Trust::Changed { was } => ui.colored_label(
            ui.visuals().warn_fg_color,
            format!("Changed since you allowed {was}: it is off until you allow it again."),
        ),
        Trust::Denied => ui.weak("You said no: it is off."),
    };
}

/// The question when a project is opened whose plugins the user has not
/// answered for (or that changed since they allowed them): each plugin with
/// what it adds and keeps, to allow or not. Put off, they stay off, and
/// are asked about at the next opening.
pub(crate) fn project_window(app: &mut Moonglow, ctx: &egui::Context) {
    if app.plugins.project_asking.is_empty() || app.ws.is_none() {
        return;
    }
    let asked: Vec<Plugin> = (app.project_plugins().into_iter())
        .filter(|p| app.plugins.project_asking.contains(&p.manifest.id))
        .filter(|p| !p.manifest.is_external())
        .cloned()
        .collect();
    if asked.is_empty() {
        app.plugins.project_asking.clear();
        return;
    }
    let folder = app.project_root().zip(app.ws.as_ref()).map(|(r, ws)| {
        let f = mg_plugin::project::folder(&r, &ws.module.project_file);
        f.strip_prefix(&r).map(|p| p.display().to_string()).unwrap_or_default()
    });
    // (Its external programs are asked about after this, each by itself.)
    let programs = crate::plugin_programs::asked_next(app);
    let mut answers: Vec<(String, bool)> = Vec::new();
    let modal =
        crate::widgets::modal_window(ctx, egui::Id::unique("plugin-project")).show(ctx, |ui| {
            crate::widgets::modal_titled_foot(ui, "This Project Comes with Plugins", |ui| {
                // (Never past the application's window: the modal holds it.)
                ui.set_width(ui.available_width().min(520.0));
                ui.label(format!(
            "Its folder {}/ holds plugins the team shares. None of their code runs until you \
             allow it, and what you allow is each plugin as it is now: if it changes (a pull \
             brings another version), you are asked again. Your answers are yours alone, kept \
             in Moonglow's own settings, never in the project.",
            folder.unwrap_or_else(|| "plugins".into())
        ));
                if let Some(names) = &programs {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!(
                            "It also comes with external programs ({names}). They run with your rights. \
                             This question covers only scripts. Each program needs your permission."
                        ),
                    );
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for p in &asked {
                        let m = &p.manifest;
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{} {}", m.name, m.version)).strong(),
                            );
                            ui.weak(&m.id);
                        });
                        if let Some(t @ mg_plugin::project::Trust::Changed { .. }) =
                            app.project_trust(p)
                        {
                            trust_line(ui, &t);
                        }
                        if !m.description.is_empty() {
                            ui.label(&m.description);
                        }
                        let by = match m.authors.as_slice() {
                            [] => String::new(),
                            authors => format!("By {}. ", authors.join(", ")),
                        };
                        ui.weak(format!("{by}License: {}.", m.license));
                        adds(ui, m);
                        ui.horizontal(|ui| {
                            if ui
                                .button("Allow")
                                .on_hover_text("Its code runs: as it is now")
                                .clicked()
                            {
                                answers.push((m.id.clone(), true));
                            }
                            if ui
                                .button("Don't Allow")
                                .on_hover_text(
                                    "It stays off until you enable it on the Plugins tab",
                                )
                                .clicked()
                            {
                                answers.push((m.id.clone(), false));
                            }
                        });
                    }
                });
                ui.separator();
                ui.weak(
                    "These scripts run in a sandbox. They can read the module and game data \
                     and send edits you can undo. You choose which other files they can read or write.",
                );
                let several = asked.len() > 1;
                let foot = crate::widgets::Foot::new();
                let foot = match several {
                    true => foot
                        .main("Allow All", true)
                        .no_enter()
                        .tip("Each one's code runs: as it is now")
                        .leave("Decide Later"),
                    false => foot.leave("Decide Later"),
                };
                (
                    (),
                    foot.tip(
                        "They stay off now, and you are asked when the project is next opened",
                    ),
                )
            })
            .1
        });
    let close = modal.should_close();
    let pressed = modal.inner;
    if pressed.main() {
        answers.extend(asked.iter().map(|p| (p.manifest.id.clone(), true)));
    }
    let later = pressed.cancelled();
    for (id, allow) in answers {
        app.allow_project_plugin(&id, allow);
    }
    if later || close {
        app.put_off_project_plugins();
    }
}

/// A plugin's settings, to edit: each by its kind, where it is kept said
/// beside it. Saved, each value is kept where its scope says.
pub(crate) fn settings_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(form) = &app.plugins.settings_form else { return };
    let found = (app.plugins.installed.iter())
        .filter_map(|i| i.plugin.as_ref().ok())
        .find(|p| p.manifest.id == form.plugin)
        .cloned();
    let Some(p) = found else {
        app.plugins.settings_form = None;
        return;
    };
    let project = app.project_root();
    let faults = app.plugin_settings_faults(&p);
    let mut form = form.clone();
    let (mut save, mut cancel, mut defaults, mut tidy) = (false, false, false, false);
    let mut open = true;
    let title = format!("Settings: {}", p.manifest.name);
    let footed = crate::widgets::dialog(ctx, &title, &mut open)
        .id(egui::Id::unique("plugin-settings"))
        .default_width(460.0)
        .collapsible(false)
        .show_foot(ctx, |ui| {
            if p.manifest.is_external() {
                crate::plugin_programs::badge(ui);
            }
            ui.weak(
                "Each is kept where it says: yours (Moonglow's settings, for every module), the \
                 team's (the project's moonglow.toml, shared with the checkout), or yours for \
                 this project (its .moonglow/user.toml, never shared).",
            );
            ui.add_space(6.0);
            // (Where each is kept, a column of its own; under its field
            // where the window is narrow, the least window's: beside, the
            // window ran past the application's edges.)
            let narrow = ui.available_width() < 480.0;
            let columns = if narrow { 2 } else { 3 };
            egui::Grid::new("plugin-settings-grid").num_columns(columns).spacing([12.0, 6.0]).show(
                ui,
                |ui| {
                    for d in &p.manifest.settings {
                        let usable = !d.scope.in_project() || project.is_some();
                        let label = crate::widgets::field_label(ui, d.shown());
                        if !d.help.is_empty() {
                            label.on_hover_text(&d.help);
                        }
                        let value = form.values.entry(d.id.clone()).or_insert(d.default.clone());
                        // (Each setting's widgets under its own id: a click
                        // reaches its button whatever the rows above do.)
                        let mut field = |ui: &mut egui::Ui| {
                            ui.push_id(&d.id, |ui| {
                                ui.add_enabled_ui(usable, |ui| {
                                    setting_field(app, ui, d, value, &project)
                                })
                            });
                        };
                        let note = match narrow {
                            true => {
                                ui.vertical(|ui| {
                                    field(ui);
                                    ui.weak(scope_short(d.scope))
                                })
                                .inner
                            }
                            false => {
                                field(ui);
                                ui.weak(scope_short(d.scope))
                            }
                        };
                        if usable {
                            note.on_hover_text(mg_plugin::settings::scope_words(d.scope));
                        } else {
                            note.on_hover_text(
                                "No project is open (a module kept in one file has none): this \
                                 is kept in a project's files",
                            );
                        }
                        ui.end_row();
                    }
                },
            );
            // What is kept wrong, to tidy.
            if !faults.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let n = faults.len();
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!(
                            "{n} value{} kept {} not as the plugin declares {}.",
                            if n == 1 { "" } else { "s" },
                            if n == 1 { "is" } else { "are" },
                            if n == 1 { "it" } else { "them" },
                        ),
                    )
                    .on_hover_text(faults.join("\n"));
                    tidy = ui
                        .button("Tidy Up")
                        .on_hover_text(
                            "Remove invalid or default settings and move misplaced entries to \
                             their proper scope file",
                        )
                        .clicked();
                });
            }
            let errors = settings_errors(&p, &form.values, project.is_some());
            let can_save = errors.is_empty();
            let save_tip = match errors.first() {
                Some((field, why)) => format!("{field}: {why}"),
                None => "Keep these values".to_string(),
            };
            let foot = crate::widgets::Foot::new()
                .main("Save", can_save)
                .tip(save_tip)
                .button("Defaults", true)
                .tip("Put each back to the plugin's own value (Save keeps it)")
                .cancel();
            ((), foot)
        });
    if let Some(f) = footed {
        (save, cancel, defaults) =
            (f.pressed.main(), f.pressed.cancelled(), f.pressed.clicked("Defaults"));
    }
    if defaults {
        for d in &p.manifest.settings {
            if !d.scope.in_project() || project.is_some() {
                form.values.insert(d.id.clone(), d.default.clone());
            }
        }
    }
    app.plugins.settings_form = Some(form);
    if tidy {
        app.tidy_plugin_settings(&p.manifest.id);
    } else if save {
        app.save_plugin_settings();
    } else if cancel || !open {
        app.plugins.settings_form = None;
    }
}

/// A value as the form keeps it: a list's lines that are empty left out
/// (they are kept while it is edited, for the next to be typed).
fn tidy(v: &mg_plugin::SettingValue) -> mg_plugin::SettingValue {
    match v {
        mg_plugin::SettingValue::List(items) => mg_plugin::SettingValue::List(
            items.iter().map(|i| i.trim().to_string()).filter(|i| !i.is_empty()).collect(),
        ),
        v => v.clone(),
    }
}

/// A color as `#rrggbb` reads, and back.
fn rgb_of(text: &str) -> Option<[u8; 3]> {
    mg_core::text::hex_bytes(text.strip_prefix('#')?)
}

/// One setting's field in the settings' form.
fn setting_field(
    app: &mut Moonglow,
    ui: &mut egui::Ui,
    d: &mg_plugin::SettingDecl,
    value: &mut mg_plugin::SettingValue,
    project: &Option<PathBuf>,
) {
    use mg_plugin::{SettingKind, SettingValue};
    match (&d.kind, value) {
        (SettingKind::Bool, SettingValue::Bool(on)) => {
            ui.check_box(on, "");
        }
        (SettingKind::Int { min, max }, SettingValue::Int(n)) => {
            let range = min.unwrap_or(i64::MIN)..=max.unwrap_or(i64::MAX);
            ui.add(egui::DragValue::new(n).range(range));
        }
        (SettingKind::Float { min, max }, SettingValue::Float(x)) => {
            let range = min.unwrap_or(f64::MIN)..=max.unwrap_or(f64::MAX);
            ui.add(egui::DragValue::new(x).range(range).speed(0.05).max_decimals(4));
        }
        (SettingKind::List(choices), SettingValue::List(items)) if !choices.is_empty() => {
            // (Each choice ticked or not, in the choices' order, one a line.)
            ui.vertical(|ui| {
                for c in choices {
                    let mut on = items.contains(c);
                    if ui.check_box(&mut on, c).changed() {
                        let mut now: Vec<String> =
                            choices.iter().filter(|x| items.contains(x)).cloned().collect();
                        match on {
                            true if !now.contains(c) => {
                                now = (choices.iter())
                                    .filter(|x| now.contains(x) || *x == c)
                                    .cloned()
                                    .collect();
                            }
                            false => now.retain(|x| x != c),
                            _ => {}
                        }
                        *items = now;
                    }
                }
            });
        }
        (SettingKind::List(_), SettingValue::List(items)) => {
            let mut text = items.join("\n");
            let edit = egui::TextEdit::multiline(&mut text).desired_rows(3).desired_width(220.0);
            if ui.add(edit).on_hover_text("One a line").changed() {
                *items = text.split('\n').map(str::to_string).collect();
            }
        }
        (SettingKind::Color, SettingValue::Text(hex)) => {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let mut rgb = rgb_of(hex).unwrap_or_default();
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        *hex = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                    }
                    ui.add(mg_uikit::text_field(hex).desired_width(70.0));
                });
                if let Err(why) = d.check(&SettingValue::Text(hex.clone())) {
                    ui.colored_label(ui.visuals().warn_fg_color, why);
                }
            });
        }
        (SettingKind::Pattern(_), SettingValue::Text(text)) => {
            ui.vertical(|ui| {
                ui.add(mg_uikit::text_field(text).desired_width(220.0));
                // (What it is held to, said as it is typed.)
                if let Err(why) = d.check(&SettingValue::Text(text.clone())) {
                    ui.colored_label(ui.visuals().warn_fg_color, why);
                }
            });
        }
        (SettingKind::Choice(choices), SettingValue::Text(chosen)) => {
            crate::widgets::dropdown(("plugin-setting", &d.id)).selected_text(chosen.clone()).show(
                ui,
                chosen,
                choices,
                Clone::clone,
            );
        }
        (SettingKind::Path { folder }, SettingValue::Text(path)) => {
            ui.horizontal(|ui| {
                ui.add(mg_uikit::text_field(path).desired_width(200.0));
                let start = std::path::Path::new(path.as_str());
                let start = match project.as_ref().filter(|_| d.scope.in_project()) {
                    Some(root) if start.is_relative() => root.join(start),
                    _ => start.to_path_buf(),
                };
                let start = start.is_dir().then_some(start);
                let tip = if *folder { "Choose a folder" } else { "Choose a file" };
                let chose = ui.small_button("Choose…").on_hover_text(tip).clicked();
                let chosen = match (chose, *folder) {
                    (false, _) => None,
                    (true, true) => app.dialogs.pick_folder(d.shown(), start.as_deref()),
                    (true, false) => app.dialogs.open_file_of(d.shown(), &[]),
                };
                if let Some(chosen) = chosen {
                    // (Of the project, from its root: the same on every
                    // builder's machine.)
                    let inside = project
                        .as_ref()
                        .filter(|_| d.scope.in_project())
                        .and_then(|r| chosen.strip_prefix(r).ok());
                    *path = inside.unwrap_or(&chosen).to_string_lossy().replace('\\', "/");
                }
            });
        }
        (_, SettingValue::Text(text)) => {
            ui.add(mg_uikit::text_field(text).desired_width(220.0));
        }
        // (A value not of its kind: back to the default.)
        (_, v) => *v = d.default.clone(),
    }
}

/// The question before a plugin installed from an archive is replaced by
/// another archive's.
pub(crate) fn replace_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(r) = &app.plugins.replace else { return };
    let m = &r.package.manifest;
    let modal =
        crate::widgets::modal_window(ctx, egui::Id::unique("plugin-replace")).show(ctx, |ui| {
            crate::widgets::modal_titled_foot(ui, &format!("Replace {}?", m.name), |ui| {
                // (Never past the application's window: the modal holds it.)
                ui.set_width(ui.available_width().min(400.0));
                let installed = match r.installed.as_str() {
                    "" => format!("{} is installed.", m.name),
                    version => format!("{} {version} is installed.", m.name),
                };
                ui.label(format!("{installed} Replace it with {} from {}?", m.version, r.file));
                ui.label(if m.is_external() {
                    "The new version is an external program, which runs with your rights. Its \
                     folder is replaced whole, and it is off until you allow it as it is now."
                } else if app.plugin_enabled(&m.id) {
                    "Its folder is replaced whole. It is enabled, and stays enabled."
                } else {
                    "Its folder is replaced whole. It stays off until you enable it."
                });
                ((), crate::widgets::Foot::new().main("Replace", true).no_enter().cancel())
            })
            .1
        });
    let (close, pressed) = (modal.should_close(), modal.inner);
    let (yes, no) = (pressed.main(), pressed.cancelled());
    if yes {
        if let Some(r) = app.plugins.replace.take() {
            app.install_package(&r.package, &r.file, true);
        }
    } else if no || close {
        app.plugins.replace = None;
    }
    // (Of an archive of several, the next one installed already.)
    if app.plugins.replace.is_none() {
        app.plugins.replace = app.plugins.replace_next.pop_front();
    }
}

/// The question before an installed plugin's folder is deleted.
pub(crate) fn remove_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(r) = &app.plugins.remove else { return };
    let modal =
        crate::widgets::modal_window(ctx, egui::Id::unique("plugin-remove")).show(ctx, |ui| {
            crate::widgets::modal_titled_foot(ui, &format!("Remove {}?", r.name), |ui| {
                // (Never past the application's window: the modal holds it.)
                ui.set_width(ui.available_width().min(400.0));
                ui.label(
                "Its folder is deleted from the plugins folder. Your modules are not touched: what \
             its commands changed in them stays.",
            );
                ((), crate::widgets::Foot::new().main("Remove", true).no_enter().cancel())
            })
            .1
        });
    let (close, pressed) = (modal.should_close(), modal.inner);
    let (yes, no) = (pressed.main(), pressed.cancelled());
    if yes {
        if let Some(r) = app.plugins.remove.take() {
            app.remove_plugin(&r);
        }
    } else if no || close {
        app.plugins.remove = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draw the tab itself so the editor's preview jobs cannot replace the
    /// test's status or consume the retries.
    fn preview_tab(app: Moonglow, width: f32) -> egui_kittest::Harness<'static, Moonglow> {
        let mut h = egui_kittest::Harness::builder()
            .with_size(egui::vec2(width, 900.0))
            .with_context_setup(|ctx| mg_uikit::apply(ctx, mg_uikit::Theme::Dark))
            .build_ui_state(|ui, app| tab(app, ui), app);
        h.run();
        h
    }

    fn preview_plugin(dir: &Path, id: &str, name: &str, provider: bool) {
        std::fs::create_dir_all(dir).unwrap();
        let mut manifest = format!(
            "[plugin]\nid = {id}\nname = {name}\nversion = 1.0.0\napi = 0.18\nlicense = MIT\n\
             [setting]\nid = season\nlabel = Season\nscope = user\n"
        );
        if provider {
            manifest.push_str("[preview]\nid = color\nkinds = creature\n");
        }
        std::fs::write(dir.join("plugin.cfg"), manifest).unwrap();
        std::fs::write(dir.join("main.luau"), "").unwrap();
    }

    #[test]
    fn preview_controls_fit_a_narrow_tab_and_leave_the_plugin_alone() {
        use egui_kittest::kittest::Queryable;
        let dir = mg_testkit::scratch_dir("plugin-preview-controls");
        let id = "test.colors";
        let switch = "Preview shader values";
        let error = "The material on the guard has no value for the current season.";
        preview_plugin(&dir.join("colors"), id, "Seasonal colors", true);
        preview_plugin(&dir.join("tags"), "test.tags", "Tags", false);
        let mut app = applying_app();
        app.plugin_dir = Some(dir.clone());
        app.load_plugins();
        app.enable_plugin(id, true);
        app.enable_plugin("test.tags", true);
        app.settings.plugin_grants.push((format!("{id} 1.0.0"), "question".into(), "yes".into()));
        app.settings
            .plugin_settings
            .entry(id.into())
            .or_default()
            .insert("season".into(), "Fall".into());
        app.plugins.preview_status.insert(
            id.into(),
            PreviewStatus {
                contributing: 2,
                pending: 3,
                deferred: 4,
                failed: 1,
                shaders: true,
                error: Some(error.into()),
            },
        );
        let before = app.settings.clone();
        let mut h = preview_tab(app, 336.0);
        if std::env::var_os("MG_SHOT").is_some() {
            mg_testkit::gpu::hold();
            h.render().unwrap().save(dir.join("narrow.png")).unwrap();
        }
        for label in
            [switch, "Applied to 2 previews", "3 pending", "4 deferred", "1 failed", error, "Retry"]
        {
            let rect = h.get_by_label(label).rect();
            assert!(h.ctx.content_rect().contains_rect(rect), "{label} at {rect:?}");
        }
        for _ in 0..2 {
            h.get_by_label("Retry").click();
            h.run();
        }
        assert_eq!(h.state().plugins.preview_retry, [id]);
        h.state_mut().plugins.preview_retry.clear();
        h.get_by_label(switch).click();
        h.run();
        h.get_by_label("Previews off");
        assert!(h.query_by_label("Retry").is_none() && h.query_by_label(error).is_none());
        assert_eq!(
            h.state().settings,
            crate::Settings { disabled_plugin_previews: vec![id.into()], ..before.clone() }
        );
        h.state_mut().plugins.preview_status.get_mut(id).unwrap().shaders = false;
        h.get_by_label(switch).click();
        h.run();
        h.get_by_label("Shaders off");
        assert!(h.query_by_label("Retry").is_none());
        assert_eq!(h.state().settings, before);
        let ws = h.state().ws.as_ref().unwrap();
        assert!(!ws.module.is_dirty() && ws.can_undo().is_none());
        *h.state_mut().plugins.preview_status.get_mut(id).unwrap() =
            PreviewStatus { contributing: 1, shaders: true, ..Default::default() };
        h.run();
        h.get_by_label("Applied to 1 preview");
        assert!(h.query_by_label("Retry").is_none());
        h.state_mut().enable_plugin(id, false);
        h.run();
        assert!(h.query_by_label(switch).is_none());
    }

    #[test]
    fn preview_controls_follow_the_allowed_project_copy() {
        use egui_kittest::kittest::Queryable;
        let dir = mg_testkit::scratch_dir("plugin-preview-project");
        let id = "test.colors";
        let switch = "Preview shader values";
        preview_plugin(&dir.join("installed/colors"), id, "Installed colors", true);
        preview_plugin(&dir.join("installed/old"), id, "Old copy", true);
        preview_plugin(&dir.join("plugins/colors"), id, "Project colors", true);
        let mut app = applying_app();
        app.ws.as_mut().unwrap().module.location =
            Some(mg_module::ModuleLocation::Folder(dir.clone()));
        app.plugin_dir = Some(dir.join("installed"));
        app.load_plugins();
        app.enable_plugin(id, true);
        app.allow_project_plugin(id, false);
        app.plugins
            .preview_status
            .insert(id.into(), PreviewStatus { shaders: true, ..Default::default() });
        let mut h = preview_tab(app, 680.0);
        let heading = "This Project's Plugins";
        assert!(h.get_by_label(switch).rect().bottom() < h.get_by_label(heading).rect().top());
        h.state_mut().allow_project_plugin(id, true);
        h.run();
        assert!(h.get_by_label(switch).rect().top() > h.get_by_label(heading).rect().bottom());
        if std::env::var_os("MG_SHOT").is_some() {
            mg_testkit::gpu::hold();
            h.render().unwrap().save(dir.join("project.png")).unwrap();
        }
        let trust = h.state().plugins.trust_answers.clone();
        h.get_by_label(switch).click();
        h.run();
        assert_eq!(h.state().plugins.trust_answers, trust);
        assert_eq!(h.state().settings.disabled_plugin_previews, [id]);
        h.state_mut().allow_project_plugin(id, false);
        h.run();
        assert!(
            h.get_by_label("Previews off").rect().bottom() < h.get_by_label(heading).rect().top()
        );
    }

    /// A plugin's Status Bar line goes with its module, and a job of that
    /// module still running (one called off, whose thread has not seen it
    /// yet) cannot set one again after it: it holds the module's lines,
    /// which the window no longer shows.
    #[test]
    fn a_job_of_a_closed_module_sets_no_status_line() {
        let dir = mg_testkit::scratch_dir("ui-plugin-status-late").join("module");
        let mut m = mg_module::Module::new();
        m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
        m.save_as(&mg_module::ModuleLocation::Folder(dir.clone())).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.open_module(&dir);
        let shown = |app: &Moonglow| app.plugins.statuses.lock().unwrap().len();
        // (What a job's context holds: `jobs::Context::statuses`.)
        let held = app.plugins.statuses.clone();
        set_status(&held, "test.late", "Late", Some("Working"));
        assert_eq!(shown(&app), 1);
        app.close();
        assert_eq!(shown(&app), 0);
        set_status(&held, "test.late", "Late", Some("Done"));
        assert_eq!(shown(&app), 0, "the closed module's job");
        set_status(&app.plugins.statuses, "test.now", "Now", Some("Here"));
        assert_eq!(shown(&app), 1, "a job of now");
    }

    /// A plugin's job asked to start while another job runs does not
    /// start, and lets what the running one waits on alone: its
    /// question's place was replaced first, so the job waiting there was
    /// never shown its question again.
    #[test]
    fn a_plugin_s_job_refused_leaves_the_running_one_its_question() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.background_jobs = true;
        let (release, wait) = std::sync::mpsc::channel::<()>();
        app.start_job_anywhere(
            "Another job",
            move |_| {
                let _ = wait.recv_timeout(Duration::from_secs(20));
            },
            |_, ()| {},
        );
        assert!(app.job.is_some(), "a job runs");
        let asking = Arc::new(Ask::default());
        app.plugins.ask = Some(asking.clone());
        app.plugins.answers.push_back(Some(Answer::Yes));
        app.run_plugin("Probe".into(), "Apply…".into(), false, None, None, |_, _| {
            panic!("it does not start")
        });
        let kept = app.plugins.ask.as_ref().expect("the question's place is kept");
        assert!(Arc::ptr_eq(kept, &asking), "and it is the running job's");
        assert_eq!(app.plugins.answers.len(), 1, "the answers given are not taken");
        let said = "Probe: Apply: waiting for Another job to finish";
        assert!(app.log.entries.iter().any(|(_, m)| m == said), "{:?}", app.log.entries);
        let _ = release.send(());
    }

    /// While a plugin's run is held for the Protected Area window, an
    /// event's job waits in the queue (it started, and a second held run
    /// took the first's place) and a command does not start.
    #[test]
    fn a_held_run_keeps_events_waiting_and_refuses_another_run() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
        let event = mg_plugin::Event::new(mg_plugin::EventKind::ModuleOpened, vec![]);
        app.queue_event_of("probe", "opened", event);
        app.plugins.pending_apply = Some(PendingPluginApply {
            plugin: None,
            name: "First".into(),
            title: "Apply".into(),
            console: false,
            cmd: Command::new("Apply", vec![]),
            resources: 1,
            written: Vec::new(),
            settings: None,
            claims: Vec::new(),
        });
        app.next_plugin_event();
        assert_eq!(app.plugins.events.len(), 1, "the event waits");
        app.run_plugin("Probe".into(), "Apply…".into(), false, None, None, |_, _| {
            panic!("it does not start")
        });
        assert!(app.job.is_none());
        app.cancel_pending_plugin_apply();
        assert!(!app.held_for_protected());
    }

    /// Dialogs a test must not be shown.
    struct NoneAsked;
    impl crate::Dialogs for NoneAsked {
        fn open_file(&mut self, _: crate::FileKind, _: Option<&Path>) -> Option<PathBuf> {
            panic!("a file asked for")
        }
        fn save_file(&mut self, _: crate::FileKind, _: Option<&Path>) -> Option<PathBuf> {
            panic!("a file asked for")
        }
        fn pick_folder(&mut self, _: &str, _: Option<&Path>) -> Option<PathBuf> {
            panic!("a folder asked for")
        }
        fn open_files(&mut self, _: crate::FileKind, _: Option<&Path>) -> Vec<PathBuf> {
            panic!("files asked for")
        }
    }

    /// While a run is held for the Protected Area window, an exporter and
    /// an importer ask for no file they won't use, and the console keeps
    /// what it showed and says why it did not run (review U's 4).
    #[test]
    fn a_held_run_asks_nothing_and_keeps_the_console() {
        let mut app = Moonglow::new(None, Box::new(NoneAsked));
        app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples");
        app.plugin_dir = Some(examples);
        app.load_plugins();
        app.enable_plugin("example.creature-sheet", true);
        app.plugins.pending_apply = Some(PendingPluginApply {
            plugin: None,
            name: "First".into(),
            title: "Apply".into(),
            console: false,
            cmd: Command::new("Apply", vec![]),
            resources: 1,
            written: Vec::new(),
            settings: None,
            claims: Vec::new(),
        });
        app.run_plugin_export("example.creature-sheet", "creatures-csv");
        app.run_plugin_import("example.creature-sheet", "creatures-csv");
        let held =
            |m: &String| m.ends_with("not run while the Protected Area window waits for an answer");
        let said = app.log.entries.iter().filter(|(_, m)| held(m)).count();
        assert_eq!(said, 2, "{:?}", app.log.entries);
        app.plugins.console_output.push((Level::Info, "earlier".into()));
        app.plugins.console = "print(1)".into();
        app.run_console();
        let shown: Vec<&String> = app.plugins.console_output.iter().map(|(_, m)| m).collect();
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert_eq!(shown[0], "earlier");
        assert!(held(shown[1]), "{shown:?}");
        assert!(app.job.is_none());
        app.cancel_pending_plugin_apply();
    }

    /// A window with a module open, its console shown.
    fn applying_app() -> Moonglow {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
        app
    }

    /// A command that goes in: one resource added.
    fn goes_in() -> Command {
        let key = mg_resman::ResKey::new(
            mg_core::ResRef::from_str("note").unwrap(),
            mg_core::ResType::TXT,
        );
        Command::new("Apply", vec![mg_edit::Edit::SetResource { key, data: Some(b"x".to_vec()) }])
    }

    /// A command that fails: a field of a resource the module has not.
    fn fails() -> (Command, String) {
        let key = mg_resman::ResKey::new(
            mg_core::ResRef::from_str("gone").unwrap(),
            mg_core::ResType::UTC,
        );
        let edit = mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "Tag".into(),
            value: None,
        };
        (Command::new("Apply", vec![edit]), mg_edit::EditError::NoResource(key).to_string())
    }

    /// A run held for the Protected Area window, its command `cmd`, and a
    /// setting it set.
    fn held(cmd: Command) -> PendingPluginApply {
        PendingPluginApply {
            plugin: None,
            name: "First".into(),
            title: "Apply".into(),
            console: true,
            cmd,
            resources: 1,
            written: Vec::new(),
            settings: Some(vec![("n".into(), None)]),
            claims: Vec::new(),
        }
    }

    /// A run's outcome of `cmd`, with a setting it set.
    fn outcome(cmd: Command) -> Outcome {
        Outcome {
            label: cmd.label.clone(),
            edits: cmd.edits.clone(),
            haks: Vec::new(),
            folders: Vec::new(),
            settings: vec![("n".into(), None)],
            claims: Vec::new(),
            said: Vec::new(),
        }
    }

    /// Lines said, each with its level.
    type Lines = Vec<(Level, String)>;

    /// What the log and the console said last, `n` lines of each.
    fn last_said(app: &Moonglow, n: usize) -> (Lines, Lines) {
        let tail = |all: &[(Level, String)]| all[all.len().saturating_sub(n)..].to_vec();
        (tail(&app.log.entries), tail(&app.plugins.console_output))
    }

    const CHANGED: &str = "First: Apply changed 1 resource (Edit › Undo takes it back)";
    const NOT_KEPT: &str = "First: Apply: what it set is not kept";

    /// A run's edits that go in say what they changed, in the log and the
    /// console, whether they went in at once or after the Protected Area
    /// window; held, the run is let go of.
    #[test]
    fn a_run_s_edits_that_go_in_say_what_they_changed() {
        let changed = vec![(Level::Info, CHANGED.to_string())];
        let mut app = applying_app();
        let ran = Ok(outcome(goes_in()));
        let held_back =
            app.plugin_finished(None, "First", "Apply…", true, false, ran, &Logged::default());
        assert!(!held_back);
        assert_eq!(last_said(&app, 1), (changed.clone(), changed.clone()), "at once");
        let mut app = applying_app();
        app.plugins.pending_apply = Some(held(goes_in()));
        app.finish_plugin_apply();
        assert!(!app.held_for_protected());
        assert_eq!(last_said(&app, 1), (changed.clone(), changed), "after the window");
    }

    /// A run's edits that fail say why and that what it set is not kept,
    /// at once or after the Protected Area window; a held run called off
    /// says only that what it set is not kept.
    #[test]
    fn a_run_s_edits_that_fail_or_are_called_off_keep_nothing() {
        let (cmd, e) = fails();
        let failed =
            vec![(Level::Error, format!("First: Apply: {e}")), (Level::Info, NOT_KEPT.to_string())];
        let mut app = applying_app();
        let ran = Ok(outcome(cmd.clone()));
        let held_back =
            app.plugin_finished(None, "First", "Apply…", true, false, ran, &Logged::default());
        assert!(!held_back);
        assert_eq!(last_said(&app, 2), (failed.clone(), failed.clone()), "at once");
        assert!(app.plugins.last_set.is_none(), "not kept");
        let mut app = applying_app();
        app.plugins.pending_apply = Some(held(cmd));
        app.finish_plugin_apply();
        assert!(!app.held_for_protected());
        assert_eq!(last_said(&app, 2), (failed.clone(), failed), "after the window");
        let mut app = applying_app();
        app.plugins.pending_apply = Some(held(goes_in()));
        let before = app.log.entries.len();
        app.cancel_pending_plugin_apply();
        assert!(!app.held_for_protected());
        let not_kept = vec![(Level::Info, NOT_KEPT.to_string())];
        assert_eq!(app.log.entries.len(), before + 1, "{:?}", app.log.entries);
        assert_eq!(last_said(&app, 1), (not_kept.clone(), not_kept), "called off");
    }

    /// A number field whose value lies outside its limits (one kept from
    /// a render with other limits) is held to them as it is drawn, and
    /// that is no setting of the user's: a panel ran the field's command
    /// for it. A choice with and without swatches shows what is chosen.
    #[test]
    fn a_field_drawn_is_not_a_field_set() {
        let number = mg_plugin::FormField {
            id: "n".into(),
            label: "N".into(),
            kind: FieldKind::Number { default: 0.0, min: Some(1.0), max: Some(5.0) },
        };
        let choices = |color| {
            let choice = |text: &str| mg_plugin::Choice { text: text.into(), color };
            mg_plugin::FormField {
                id: "c".into(),
                label: "C".into(),
                kind: FieldKind::Choice { choices: vec![choice("One"), choice("Two")], default: 0 },
            }
        };
        let (plain, swatches) = (choices(None), choices(Some([160, 16, 16])));
        let mut values = [serde_json::json!(0.0), serde_json::json!(9.0)];
        let mut chosen = [serde_json::json!("Two"), serde_json::json!("Two")];
        let mut set = false;
        let ctx = egui::Context::default();
        for _ in 0..3 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                for (i, v) in values.iter_mut().enumerate() {
                    set |= field_widget(ui, ("n", i), &number, v).set;
                }
                set |= field_widget(ui, "plain", &plain, &mut chosen[0]).set;
                set |= field_widget(ui, "swatches", &swatches, &mut chosen[1]).set;
            });
            out.textures_delta.clear();
        }
        assert!(!set, "drawn, not set");
        assert_eq!(values, [serde_json::json!(1.0), serde_json::json!(5.0)]);
        assert_eq!(chosen, [serde_json::json!("Two"), serde_json::json!("Two")]);
    }

    #[test]
    fn what_an_event_was_allowed_is_kept_by_plugin_and_version() {
        let mut kept = vec![("other 1.0.0".to_string(), "q".to_string(), "yes".to_string())];
        let mut granted = std::collections::HashMap::new();
        granted.insert("Folder { title: \"Sources\" }".to_string(), Answer::Path("/src".into()));
        granted.insert("Confirm(\"Write 3 files?\")".to_string(), Answer::Yes);
        // (A form's values are not for keeping.)
        granted.insert("Form".to_string(), Answer::Values(Default::default()));
        assert!(keep_grants(&mut kept, "mine 1.2.0", &granted));
        assert_eq!(kept.len(), 3);
        assert!(!keep_grants(&mut kept, "mine 1.2.0", &granted), "as it was: nothing to save");
        let back = kept_grants(&kept, "mine 1.2.0");
        assert_eq!(back.len(), 2);
        assert_eq!(back["Folder { title: \"Sources\" }"], Answer::Path("/src".into()));
        assert_eq!(back["Confirm(\"Write 3 files?\")"], Answer::Yes);
        // Another version of the plugin was allowed nothing; nor is an
        // answer that cannot be read taken for a yes.
        assert!(kept_grants(&kept, "mine 1.3.0").is_empty());
        kept.push(("mine 1.2.0".into(), "odd".into(), "maybe".into()));
        assert_eq!(kept_grants(&kept, "mine 1.2.0").len(), 2);
        // One taken back is gone from what is kept.
        granted.remove("Confirm(\"Write 3 files?\")");
        assert!(keep_grants(&mut kept, "mine 1.2.0", &granted));
        assert_eq!(kept_grants(&kept, "mine 1.2.0").len(), 1);
        assert_eq!(kept_grants(&kept, "other 1.0.0").len(), 1);
    }

    #[test]
    fn grants_kept_by_version_are_carried_over_once() {
        let row = |p: &str, q: &str| (p.to_string(), q.to_string(), "yes".to_string());
        let (old, code, edited) = ("mine 1.2.0", "mine sha256:aa /p", "mine sha256:bb /p");
        let mut kept = vec![row(old, "q1"), row(old, "q2"), row("other 1.0.0", "q")];
        carry_grants(&mut kept, old, code);
        assert_eq!(kept, [row(code, "q1"), row(code, "q2"), row("other 1.0.0", "q")]);
        // Consumed: other code is given nothing of it.
        carry_grants(&mut kept, old, edited);
        assert!(kept_grants(&kept, edited).is_empty());
        assert_eq!(kept_grants(&kept, code).len(), 2);
        // Code with grants of its own keeps them, and the old ones go.
        let mut kept = vec![row(old, "q1"), row(code, "q2")];
        carry_grants(&mut kept, old, code);
        assert_eq!(kept, [row(code, "q2")]);
    }
}
