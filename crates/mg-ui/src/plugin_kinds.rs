//! What the enabled plugins add besides commands and checks (API 0.6):
//! exporters (File › Export), importers (File › Import), wizards (the
//! Wizards menu) and panels (panes of their own, Plugins › Panels).
//!
//! An exporter or an importer asks the user where first, with the file
//! dialog, and runs as a job with that in hand; a wizard runs as a job
//! whose pages are its questions, in the job's window. A panel's code runs
//! beside the window, never in a frame and not as a job: on a thread of
//! its own, one render at a time, within [`mg_plugin::PANEL_BUDGET`]; the
//! frame draws what it last returned, data. A panel's fields (API 0.9)
//! keep their values here, by field id, across its renders: what the user
//! set stays until its code gives another value, and the commands the
//! panel runs get them (`ctx.values`).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use mg_plugin::{
    Answer, Element, Host, Input, Plugin, PluginError, Question, Selected, Shown, Tone,
};

use crate::{Action, Moonglow, Tab};

/// What a plugin adds besides commands and checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Added {
    Exporter,
    Importer,
    Wizard,
    Panel,
}

/// An exporter, importer, wizard or panel of an enabled plugin, as the
/// menus and Quick Open list it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginEntry {
    pub kind: Added,
    pub plugin: String,
    pub plugin_name: String,
    pub id: String,
    pub title: String,
    pub hint: String,
    /// An exporter's `for`: what is selected that it exports.
    pub targets: Vec<mg_plugin::Target>,
}

/// A render under way: where its result comes, and its switch to stop it.
type Render = (Receiver<Result<Shown, PluginError>>, Arc<AtomicBool>);

/// A panel as the window has it: what it showed last, and the render
/// under way.
#[derive(Debug)]
pub struct PanelState {
    /// What its code returned last, or why it could not.
    pub shown: Option<Result<Shown, String>>,
    /// To be drawn again (once the render under way is done).
    pub stale: bool,
    /// A render under way: where its result comes, and its switch to
    /// stop it.
    running: Option<Render>,
    /// What it was drawn for: the module's revision and what was
    /// selected.
    revision: Option<u64>,
    /// The module's revision what it shows was made from: the places its
    /// buttons and items name (`on`, `open`) are places of the module as
    /// it was then.
    shown_at: Option<u64>,
    selection: Vec<Selected>,
    /// The module's revision last seen, and when the edits will have
    /// stopped long enough to draw it again ([`PANEL_QUIET`]): not
    /// between the steps of a drag.
    seen: Option<u64>,
    quiet_at: Option<Instant>,
    /// When the render under way began, and how long the last took.
    began: Option<Instant>,
    pub took: Option<Duration>,
    /// How many times its code has been run.
    pub drawn: usize,
    /// Its fields' values, by field id (API 0.9).
    pub fields: BTreeMap<String, FieldValue>,
}

/// A panel's field's value as the window keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldValue {
    /// What the panel's code gave it last.
    pub given: serde_json::Value,
    /// What it shows: what was given, or what the user made it since.
    pub value: serde_json::Value,
    /// What it was last set to (its command run with it), or given.
    set: serde_json::Value,
    /// What was selected when the user began at it (its picker opened,
    /// the keyboard in it): what its color is drawn on while it is
    /// picked, and its command runs on.
    on: Option<Vec<Selected>>,
}

impl FieldValue {
    fn given(given: serde_json::Value) -> FieldValue {
        FieldValue { given: given.clone(), value: given.clone(), set: given, on: None }
    }
}

impl Default for PanelState {
    fn default() -> PanelState {
        PanelState {
            shown: None,
            stale: true,
            running: None,
            revision: None,
            shown_at: None,
            selection: Vec::new(),
            seen: None,
            quiet_at: None,
            began: None,
            took: None,
            drawn: 0,
            fields: BTreeMap::new(),
        }
    }
}

impl PanelState {
    /// Whether a render is under way.
    pub fn drawing(&self) -> bool {
        self.running.is_some()
    }

    /// Whether it waits for the edits to stop, to be drawn again.
    pub fn waiting(&self) -> bool {
        self.quiet_at.is_some()
    }

    /// What its code returned, taken in: a field takes the value its code
    /// gave where that is not the one it gave last (what the user set
    /// stays otherwise), unless the user is at it; those it no longer
    /// shows are forgotten.
    fn took(&mut self, shown: Result<Shown, String>) {
        if let Ok(shown) = &shown {
            let mut ids = Vec::new();
            for e in &shown.elements {
                let Element::Field { field, .. } = e else { continue };
                let given = field.kind.default_value();
                ids.push(field.id.clone());
                match self.fields.get(&field.id) {
                    Some(v) if v.on.is_some() || v.given == given => {}
                    _ => {
                        self.fields.insert(field.id.clone(), FieldValue::given(given));
                    }
                }
            }
            self.fields.retain(|id, _| ids.contains(id));
        }
        // (A render begun at `revision`: none begins while one runs.)
        self.shown_at = self.revision;
        self.shown = Some(shown);
    }

    /// Its fields' values, by field id: what a command it runs gets as
    /// `ctx.values`.
    pub fn values(&self) -> BTreeMap<String, serde_json::Value> {
        self.fields.iter().map(|(id, v)| (id.clone(), v.value.clone())).collect()
    }
}

/// A panel shown as a page of Properties (API 0.15): its plugin, its
/// panel, and what the page shows (the object or blueprint, then those
/// edited together with it).
pub type PageKey = (String, String, Vec<Selected>);

/// A page of Properties as the window has it: its panel's state, as a
/// pane's, and the pass and the time it was last drawn in.
#[derive(Debug)]
pub struct PageState {
    pub panel: PanelState,
    pub(crate) drawn_in: u64,
    pub(crate) drawn_at: Instant,
}

impl Default for PageState {
    fn default() -> PageState {
        PageState { panel: PanelState::default(), drawn_in: 0, drawn_at: Instant::now() }
    }
}

impl PageState {
    /// Whether it was drawn in the pass before `pass` (or in it): in
    /// sight, to be kept up to date.
    pub(crate) fn shown(&self, pass: u64) -> bool {
        self.drawn_in + 1 >= pass
    }
}

/// How long a page out of sight (scrolled away on one scroll, its window
/// behind another tab) keeps what it showed: shown again within it, it
/// draws that at once, and again only if the module changed.
pub const PAGE_KEPT: Duration = Duration::from_secs(30);

/// Whose state a panel's is: a pane's (by plugin and panel id), or a
/// page's of Properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PanelOf {
    Pane((String, String)),
    Page(PageKey),
}

impl PanelOf {
    pub(crate) fn plugin(&self) -> &str {
        match self {
            PanelOf::Pane((p, _)) | PanelOf::Page((p, _, _)) => p,
        }
    }

    pub(crate) fn panel(&self) -> &str {
        match self {
            PanelOf::Pane((_, p)) | PanelOf::Page((_, p, _)) => p,
        }
    }
}

/// What a page's render runs on: `ctx.selection` what its Properties
/// show, `ctx.open` the first, with `together` where they are several.
pub(crate) fn page_selection(on: &[Selected]) -> mg_plugin::Selection {
    let (open, together) = page_open(on).map_or((None, Vec::new()), |(o, t)| (Some(o), t));
    mg_plugin::Selection { selected: on.to_vec(), open, together }
}

/// A page's `ctx.open`: the first of what it shows, and each of them
/// where they are several (else none).
pub(crate) fn page_open(on: &[Selected]) -> Option<(Selected, Vec<Selected>)> {
    let together = if on.len() > 1 { on.to_vec() } else { Vec::new() };
    Some((on.first()?.clone(), together))
}

/// How long the module has to stay as it is before a panel that follows
/// its edits is drawn again: a drag's steps, typing, edit after edit, draw
/// it once, after them.
pub const PANEL_QUIET: Duration = Duration::from_millis(200);

/// A panel's render as a plugin's host: nobody is asked anything, and
/// what it logs goes nowhere (it shows what it has to say).
pub(crate) struct PanelHost {
    pub(crate) stop: Arc<AtomicBool>,
}

impl Host for PanelHost {
    fn log(&self, _: mg_plugin::Level, _: &str) {}

    fn cancelled(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn ask(&self, _: &Question) -> Option<Answer> {
        None
    }
}

impl crate::plugins::Plugins {
    /// Stops the panels' renders under way (the game's data is to change:
    /// they hold it), each to be drawn again after.
    pub(crate) fn stop_panels(&mut self) {
        let pages = self.pages.values_mut().map(|p| &mut p.panel);
        for state in self.panels.values_mut().chain(pages) {
            if let Some((_, stop)) = &state.running {
                stop.store(true, Ordering::Relaxed);
                state.stale = true;
            }
        }
    }

    /// Marks a plugin's panels and layers to be drawn again: one of its jobs ended.
    pub(crate) fn stale_panels(&mut self, plugin: &str) {
        for ((p, _), state) in self.panels.iter_mut() {
            if p == plugin {
                state.stale = true;
            }
        }
        for ((p, _, _), page) in self.pages.iter_mut() {
            if p == plugin {
                page.panel.stale = true;
            }
        }
        self.layers.stale(plugin);
    }

    /// The state of a pane's panel, or of a page's.
    pub(crate) fn panel_state(&mut self, of: &PanelOf) -> Option<&mut PanelState> {
        match of {
            PanelOf::Pane(key) => self.panels.get_mut(key),
            PanelOf::Page(key) => self.pages.get_mut(key).map(|p| &mut p.panel),
        }
    }

    /// Whether a panel's render is under way or waits for edits to stop,
    /// or a page shown waits for its first.
    pub(crate) fn panels_under_way(&self) -> bool {
        let busy = |p: &PanelState| p.drawing() || p.waiting();
        let pass = self.pages_pass;
        self.panels.values().any(busy)
            || (self.pages.values()).any(|p| p.shown(pass) && (busy(&p.panel) || p.panel.stale))
    }
}

impl Moonglow {
    /// What the enabled plugins add of a kind, in their plugins' order.
    pub fn plugin_entries(&self, kind: Added) -> Vec<PluginEntry> {
        let mut out = Vec::new();
        for p in self.enabled_plugins() {
            let m = &p.manifest;
            let entry =
                |id: &str, title: &str, hint: &str, targets: &[mg_plugin::Target]| PluginEntry {
                    kind,
                    plugin: m.id.clone(),
                    plugin_name: m.name.clone(),
                    id: id.to_string(),
                    title: title.to_string(),
                    hint: hint.to_string(),
                    targets: targets.to_vec(),
                };
            match kind {
                Added::Exporter => out.extend(
                    m.exporters.iter().map(|e| entry(&e.id, &e.title, &e.hint, &e.targets)),
                ),
                Added::Importer => {
                    out.extend(m.importers.iter().map(|e| entry(&e.id, &e.title, &e.hint, &[])))
                }
                Added::Wizard => {
                    out.extend(m.wizards.iter().map(|e| entry(&e.id, &e.title, &e.hint, &[])))
                }
                // (A page of Properties is not a pane: Properties shows it.)
                Added::Panel => out.extend(
                    (m.panels.iter())
                        .filter(|e| e.place == mg_plugin::PanelPlace::Dock)
                        .map(|e| entry(&e.id, &e.title, &e.hint, &[])),
                ),
            }
        }
        out
    }

    /// Whether an entry can be chosen now: with a module open; an exporter
    /// of what is selected, when what is selected is all of its kinds.
    pub fn plugin_entry_enabled(&self, e: &PluginEntry) -> bool {
        if self.ws.is_none() {
            return false;
        }
        if e.kind == Added::Exporter && !e.targets.is_empty() {
            let selected = self.plugin_selection();
            return !selected.is_empty() && selected.iter().all(|s| s.fits(&e.targets));
        }
        true
    }

    /// Whether a plugin's panel is open (in a pane or a window).
    pub fn plugin_panel_open(&self, plugin: &str, panel: &str) -> bool {
        let tab = Tab::PluginPanel { plugin: plugin.to_string(), panel: panel.to_string() };
        self.dock.find_tab(&tab).is_some()
    }

    /// Runs what an entry is: an export or an import (asking where
    /// first), a wizard, or a panel shown (or, shown, closed).
    pub fn run_plugin_entry(&mut self, kind: Added, plugin: &str, id: &str) {
        match kind {
            Added::Exporter => self.run_plugin_export(plugin, id),
            Added::Importer => self.run_plugin_import(plugin, id),
            Added::Wizard => self.run_plugin_wizard(plugin, id),
            Added::Panel => {
                let tab = Tab::PluginPanel { plugin: plugin.to_string(), panel: id.to_string() };
                match self.plugin_panel_open(plugin, id) {
                    true => self.actions.push(Action::CloseTab(tab)),
                    false => self.actions.push(Action::OpenTab(tab)),
                }
            }
        }
    }

    /// The enabled plugin of this id, or an error said.
    fn plugin_of(&mut self, plugin: &str) -> Option<Plugin> {
        let found = self.enabled_plugins().into_iter().find(|p| p.manifest.id == plugin).cloned();
        if found.is_none() {
            self.log.error(format!("The plugin {plugin} is not enabled"));
        }
        found
    }

    /// What a job of a plugin's runs on: what is selected and open.
    fn plugin_job_selection(&self, selected: Vec<Selected>) -> mg_plugin::Selection {
        mg_plugin::Selection {
            selected,
            open: self.plugin_open(),
            together: self.plugin_together(),
        }
    }

    /// File › Export › an exporter: where it writes is asked (a file, or a
    /// folder), then it runs as a job on what is selected and open.
    pub fn run_plugin_export(&mut self, plugin: &str, id: &str) {
        let Some(p) = self.plugin_of(plugin) else { return };
        let Some(decl) = p.manifest.exporters.iter().find(|e| e.id == id).cloned() else {
            self.log.error(format!("{} has no exporter {id}", p.manifest.name));
            return;
        };
        let selected = self.plugin_selection();
        let title = decl.title.trim_end_matches('…').to_string();
        if !decl.targets.is_empty()
            && !(!selected.is_empty() && selected.iter().all(|s| s.fits(&decl.targets)))
        {
            let kinds: Vec<String> = decl.targets.iter().map(|t| t.name()).collect();
            self.log.warn(format!(
                "{}: {title} exports what is selected: select {} first",
                p.manifest.name,
                kinds.join(", ")
            ));
            return;
        }
        if self.plugin_run_refused(&p.manifest.name, &decl.title, false) {
            return;
        }
        let to = if decl.folder {
            self.dialogs.pick_folder(&title, None)
        } else {
            // (Named after the module, beside it.)
            let stem = (self.module_path())
                .and_then(|m| m.file_stem().map(|s| s.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "export".into());
            let name = match decl.extension.as_str() {
                "" => stem,
                ext => format!("{stem}.{ext}"),
            };
            let at = self.module_path().and_then(|m| m.parent().map(|d| d.join(&name)));
            let suggested = at.unwrap_or_else(|| PathBuf::from(&name));
            self.dialogs.save_file_of(&title, &decl.extension, Some(&suggested))
        };
        let Some(to) = to else { return };
        let selection = self.plugin_job_selection(selected);
        let settings = Some(self.plugin_settings(&p));
        let (name, keeper, id) = (p.manifest.name.clone(), p.clone(), id.to_string());
        let run = move |input: Input, host: Rc<dyn Host>| {
            let input = Input { selection, settings, ..input };
            mg_plugin::run_export(&p, &id, &to, input, host)
        };
        self.run_plugin(name, decl.title, false, None, Some(keeper), run);
    }

    /// File › Import › an importer: what it reads is asked (a file of its
    /// kinds, or a folder), then it runs as a job; its edits go in as one
    /// step of Undo.
    pub fn run_plugin_import(&mut self, plugin: &str, id: &str) {
        let Some(p) = self.plugin_of(plugin) else { return };
        let Some(decl) = p.manifest.importers.iter().find(|e| e.id == id).cloned() else {
            self.log.error(format!("{} has no importer {id}", p.manifest.name));
            return;
        };
        if self.plugin_run_refused(&p.manifest.name, &decl.title, false) {
            return;
        }
        let title = decl.title.trim_end_matches('…').to_string();
        let from = match decl.folder {
            true => self.dialogs.pick_folder(&title, None),
            false => self.dialogs.open_file_of(&title, &decl.extensions),
        };
        let Some(from) = from else { return };
        let selection = self.plugin_job_selection(self.plugin_selection());
        let settings = Some(self.plugin_settings(&p));
        let (name, keeper, id) = (p.manifest.name.clone(), p.clone(), id.to_string());
        let run = move |input: Input, host: Rc<dyn Host>| {
            let input = Input { selection, settings, ..input };
            mg_plugin::run_import(&p, &id, &from, input, host)
        };
        self.run_plugin(name, decl.title, false, None, Some(keeper), run);
    }

    /// Wizards › a plugin's wizard: a job whose pages are asked in its
    /// window, its Finish's edits one step of Undo.
    pub fn run_plugin_wizard(&mut self, plugin: &str, id: &str) {
        let Some(p) = self.plugin_of(plugin) else { return };
        let Some(decl) = p.manifest.wizards.iter().find(|e| e.id == id).cloned() else {
            self.log.error(format!("{} has no wizard {id}", p.manifest.name));
            return;
        };
        let selection = self.plugin_job_selection(self.plugin_selection());
        let settings = Some(self.plugin_settings(&p));
        let (name, keeper, id) = (p.manifest.name.clone(), p.clone(), id.to_string());
        let run = move |input: Input, host: Rc<dyn Host>| {
            let input = Input { selection, settings, ..input };
            mg_plugin::run_wizard(&p, &id, input, host)
        };
        self.run_plugin(name, decl.title, false, None, Some(keeper), run);
    }

    /// Draws the open panels, and the pages of Properties drawn in the
    /// pass before, again where they are stale: by their Refresh, a job of
    /// their plugin's, or (as their manifest says; a page always after
    /// edits) the module changed or what is selected. Their renders'
    /// results are taken in. Called once a frame; runs no plugin code in
    /// it, unless jobs run to their end at once (tests).
    pub(crate) fn panels_frame(&mut self, ctx: &egui::Context) {
        let open: Vec<(String, String)> = (self.dock.iter_all_tabs())
            .filter_map(|(_, t)| match t {
                Tab::PluginPanel { plugin, panel } => Some((plugin.clone(), panel.clone())),
                _ => None,
            })
            .collect();
        // (Those closed are forgotten, a render under way stopped.)
        self.plugins.panels.retain(|key, state| {
            let keep = open.contains(key);
            if !keep && let Some((_, stop)) = &state.running {
                stop.store(true, Ordering::Relaxed);
            }
            keep
        });
        // (So are the pages not drawn for a while: their Properties closed,
        // or showing other objects. One out of sight for a moment keeps
        // what it showed, its render under way stopped.)
        let pass = ctx.cumulative_pass_nr_for(egui::ViewportId::ROOT);
        self.plugins.pages_pass = pass;
        self.plugins.pages.retain(|_, page| {
            let shown = page.shown(pass);
            if !shown && let Some((_, stop)) = &page.panel.running {
                stop.store(true, Ordering::Relaxed);
                page.panel.running = None;
                page.panel.stale = true;
            }
            shown || page.drawn_at.elapsed() < PAGE_KEPT
        });
        if self.ws.is_none() {
            return;
        }
        let revision = self.ws.as_ref().map(mg_edit::Workspace::revision);
        let mut due = Vec::new();
        for key in open {
            let Some(decl) = self.panel_decl(&key.0, &key.1) else { continue };
            let selection = decl.on_selection.then(|| self.plugin_selection());
            self.plugins.panels.entry(key.clone()).or_default();
            let of = PanelOf::Pane(key);
            if self.panel_due(&of, decl.on_edits, selection, revision, ctx) {
                due.push(of);
            }
        }
        // (Those in sight.)
        let pages: Vec<PageKey> = (self.plugins.pages.iter())
            .filter(|(_, p)| p.shown(pass))
            .map(|(k, _)| k.clone())
            .collect();
        for key in pages {
            if self.panel_decl(&key.0, &key.1).is_none() {
                continue;
            }
            let of = PanelOf::Page(key);
            if self.panel_due(&of, true, None, revision, ctx) {
                due.push(of);
            }
        }
        for of in due {
            let Some(plugin) =
                self.enabled_plugins().into_iter().find(|p| p.manifest.id == of.plugin()).cloned()
            else {
                continue;
            };
            self.start_panel(plugin, of, ctx);
        }
    }

    /// The panel `panel` of the enabled plugin `plugin`, as its manifest
    /// declares it.
    fn panel_decl(&self, plugin: &str, panel: &str) -> Option<mg_plugin::PanelDecl> {
        (self.enabled_plugins().into_iter())
            .find(|p| p.manifest.id == plugin)
            .and_then(|p| p.manifest.panels.iter().find(|d| d.id == panel).cloned())
    }

    /// A panel's (or a page's) render taken in, where it has come; and
    /// whether it is to be drawn again now (`on_edits`: after the module
    /// changed; `selection`: what is selected now, where it follows it).
    fn panel_due(
        &mut self,
        of: &PanelOf,
        on_edits: bool,
        selection: Option<Vec<Selected>>,
        revision: Option<u64>,
        ctx: &egui::Context,
    ) -> bool {
        let (background, busy) = (self.background_jobs, self.job.is_some());
        let Some(state) = self.plugins.panel_state(of) else { return false };
        // Its render's result, when it has come.
        if let Some((rx, _)) = &state.running {
            match rx.try_recv() {
                Ok(result) => {
                    state.running = None;
                    state.took = state.began.map(|b| b.elapsed());
                    match result {
                        // (Stopped for the game's data: drawn again.)
                        Err(PluginError::Canceled(_)) => state.stale = true,
                        r => state.took(r.map_err(|e| e.to_string())),
                    }
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    state.running = None;
                    state.shown = Some(Err("its render stopped".into()));
                }
            }
        }
        if on_edits && state.revision.is_some() && state.revision != revision {
            // (Edits that come one after another, a drag's, draw it once,
            // when they stop; with jobs run to their end at once, at once.)
            let now = Instant::now();
            if state.seen != revision {
                state.seen = revision;
                state.quiet_at = Some(now + PANEL_QUIET);
            }
            match state.quiet_at {
                _ if !background => state.stale = true,
                Some(t) if now >= t => state.stale = true,
                Some(t) => ctx.request_repaint_after(t - now),
                None => state.stale = true,
            }
        }
        if let Some(s) = &selection
            && *s != state.selection
        {
            state.stale = true;
        }
        if !state.stale || state.running.is_some() || busy {
            return false;
        }
        state.stale = false;
        state.drawn += 1;
        state.quiet_at = None;
        state.revision = revision;
        state.seen = revision;
        state.selection = selection.unwrap_or_default();
        state.began = Some(Instant::now());
        true
    }

    /// A panel's render begun: on a thread of its own, or (jobs run to
    /// their end at once) here. A pane's runs on what is selected and in
    /// front; a page's on what its Properties show.
    fn start_panel(&mut self, plugin: Plugin, of: PanelOf, ctx: &egui::Context) {
        let module = match self.ws.as_mut().map(|ws| ws.snapshot()) {
            Some(Ok(m)) => m,
            Some(Err(e)) => {
                if let Some(state) = self.plugins.panel_state(&of) {
                    state.shown = Some(Err(e.to_string()));
                }
                return;
            }
            None => return,
        };
        let selection = match &of {
            PanelOf::Pane(_) => self.plugin_job_selection(self.plugin_selection()),
            PanelOf::Page((_, _, on)) => page_selection(on),
        };
        let input = Input {
            selection,
            settings: Some(self.plugin_settings(&plugin)),
            haks: self.plugin_haks(self.plugin_nwsync().as_ref()),
            nwsync: self.plugin_nwsync(),
            ..Input::new(module, self.game.clone())
        };
        let stop = Arc::new(AtomicBool::new(false));
        let host = PanelHost { stop: stop.clone() };
        let panel = of.panel().to_string();
        if !self.background_jobs {
            let shown = mg_plugin::run_panel(&plugin, &panel, input, Rc::new(host));
            if let Some(state) = self.plugins.panel_state(&of) {
                state.took = state.began.map(|b| b.elapsed());
                state.took(shown.map_err(|e| e.to_string()));
            }
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = ctx.clone();
        let started = std::thread::Builder::new().name("moonglow panel".into()).spawn(move || {
            let shown = mg_plugin::run_panel(&plugin, &panel, input, Rc::new(host));
            let _ = tx.send(shown);
            repaint.request_repaint();
        });
        if let Some(state) = self.plugins.panel_state(&of) {
            match started {
                Ok(_) => state.running = Some((rx, stop)),
                Err(e) => state.shown = Some(Err(format!("could not start: {e}"))),
            }
        }
    }

    /// Takes the panels of plugins no longer enabled out of the window, and
    /// those that are pages of Properties now (a layout kept from before).
    pub(crate) fn close_stray_panels(&mut self) {
        let enabled: Vec<(String, Vec<String>)> = (self.enabled_plugins().into_iter())
            .map(|p| {
                (
                    p.manifest.id.clone(),
                    (p.manifest.panels.iter())
                        .filter(|d| d.place == mg_plugin::PanelPlace::Dock)
                        .map(|d| d.id.clone())
                        .collect(),
                )
            })
            .collect();
        crate::tabs::close_tabs(&mut self.dock, |t| match t {
            Tab::PluginPanel { plugin, panel } => {
                enabled.iter().any(|(p, panels)| p == plugin && panels.contains(panel))
            }
            _ => true,
        });
    }

    /// Opens what a panel's item names: an object in its area, an area,
    /// a blueprint or another resource in its editor.
    fn open_selected(&mut self, s: &Selected) {
        match s {
            Selected::Object { area, kind, index } => {
                self.area_focus = Some((*area, *kind, *index));
                self.actions.push(Action::OpenTab(Tab::Area(*area)));
            }
            Selected::Area(area) | Selected::Tile { area, .. } => {
                self.actions.push(Action::OpenTab(Tab::Area(*area)));
            }
            Selected::Blueprint(key) | Selected::Resource(key) => {
                self.actions.push(Action::OpenResource(*key));
            }
            Selected::Copy { key, layer } => {
                let tab = Tab::ResourceCopy { key: *key, layer: layer.clone() };
                self.actions.push(Action::OpenTab(tab));
            }
        }
    }
}

/// A color being picked for a variable: the variable, and the color.
type Picking = (String, [u8; 3]);

/// A panel's tab's title: its manifest's, while its plugin is enabled.
pub(crate) fn panel_title(app: &Moonglow, plugin: &str, panel: &str) -> String {
    (app.enabled_plugins().into_iter())
        .find(|p| p.manifest.id == plugin)
        .and_then(|p| p.manifest.panels.iter().find(|d| d.id == panel))
        .map_or_else(|| panel.to_string(), |d| d.title.clone())
}

/// A panel: its Refresh, and what its code returned, drawn.
pub(crate) fn panel_ui(app: &mut Moonglow, ui: &mut egui::Ui, plugin: &str, panel: &str) {
    let key = (plugin.to_string(), panel.to_string());
    let found = (app.enabled_plugins().into_iter()).find(|p| p.manifest.id == plugin).map(|p| {
        (p.manifest.name.clone(), p.manifest.panels.iter().find(|d| d.id == panel).cloned())
    });
    let Some((name, Some(decl))) = found else {
        ui.weak("Its plugin is not enabled (Plugins › Manage Plugins).");
        return;
    };
    ui.horizontal(|ui| {
        let state = app.plugins.panels.entry(key.clone()).or_default();
        let refresh = mg_uikit::IconButton::new(mg_uikit::Icon::Sync, "Refresh");
        if ui.add(refresh).on_hover_text("Draw the panel again").clicked() {
            state.stale = true;
        }
        if state.drawing() {
            ui.spinner();
        }
        let took =
            state.took.map(|t| format!(", drawn in {} ms", t.as_millis())).unwrap_or_default();
        ui.weak(format!("{name}{took}")).on_hover_text(&decl.hint);
    });
    ui.separator();
    shown_ui(app, ui, &PanelOf::Pane(key), &name, None);
}

/// What a panel's (or a page's) code returned, drawn, and what the user
/// did with it: a field set or a button or an item clicked runs its
/// command, an item's place opened. A page's (`on_page`, what its
/// Properties show) runs its commands on those, with them as `ctx.open`,
/// and is drawn in the page's own scroll; a pane's runs them on what is
/// selected, in a scroll of its own.
pub(crate) fn shown_ui(
    app: &mut Moonglow,
    ui: &mut egui::Ui,
    of: &PanelOf,
    name: &str,
    on_page: Option<&[Selected]>,
) {
    // (What it shows, taken out for the frame and put back after it, not
    // copied: up to `MAX_ELEMENTS` elements and their texts, every frame.)
    let shown = app.plugins.panel_state(of).and_then(|s| s.shown.take());
    let mut chosen: Option<(String, Vec<Selected>)> = None;
    let mut open: Option<Selected> = None;
    // Whether what was clicked names places of the module (a button's or
    // an item's `on`, an item's `open`), which are those of its render.
    let mut placed = false;
    // Its fields' values, drawn into (and put back after); what is
    // selected now, which a field the user begins at keeps; a color being
    // picked, and what on.
    let mut fields =
        app.plugins.panel_state(of).map(|s| std::mem::take(&mut s.fields)).unwrap_or_default();
    // (What a page's commands run on: what its Properties show.)
    let selection = |app: &Moonglow| match on_page {
        Some(on) => on.to_vec(),
        None => app.plugin_selection(),
    };
    let has_fields = (shown.as_ref().and_then(|s| s.as_ref().ok()))
        .is_some_and(|s| s.elements.iter().any(|e| matches!(e, Element::Field { .. })));
    let now = if has_fields { selection(app) } else { Vec::new() };
    let mut picked: Option<(Picking, Vec<Selected>)> = None;
    let mut body = |ui: &mut egui::Ui| match &shown {
        None => {
            ui.weak("Drawing…");
        }
        Some(Err(e)) => {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        Some(Ok(shown)) => {
            for (i, e) in shown.elements.iter().enumerate() {
                match e {
                    Element::Heading(text) => {
                        crate::widgets::section_heading(ui, text);
                    }
                    Element::Text { text, tone } => {
                        match tone {
                            Tone::Plain => ui.label(text),
                            Tone::Weak => ui.weak(text),
                            Tone::Warning => ui.colored_label(ui.visuals().warn_fg_color, text),
                            Tone::Error => ui.colored_label(ui.visuals().error_fg_color, text),
                        };
                    }
                    Element::Value { label, text } => {
                        ui.horizontal(|ui| {
                            crate::widgets::field_label(ui, label);
                            ui.label(text);
                        });
                    }
                    Element::Separator => {
                        ui.separator();
                    }
                    Element::Button { text, hint, command, on } => {
                        let mut b = ui.button(text);
                        if !hint.is_empty() {
                            b = b.on_hover_text(hint);
                        }
                        if b.clicked() {
                            placed = !on.is_empty();
                            chosen = Some((command.clone(), on.clone()));
                        }
                    }
                    Element::Field { field, command } => {
                        let v = fields
                            .entry(field.id.clone())
                            .or_insert_with(|| FieldValue::given(field.kind.default_value()));
                        ui.horizontal(|ui| {
                            crate::widgets::field_label(ui, &field.label);
                            let drawn = crate::plugins::field_widget(
                                ui,
                                ("panel-field", &field.id),
                                field,
                                &mut v.value,
                            );
                            if drawn.editing && v.on.is_none() {
                                v.on = Some(now.clone());
                            }
                            if let Some(p) = drawn.picking {
                                picked = Some((p, v.on.clone().unwrap_or_else(|| now.clone())));
                            }
                            // Set to another value: its command, on what was
                            // selected when the user began at it.
                            if drawn.set && v.value != v.set {
                                v.set = v.value.clone();
                                if let Some(c) = command {
                                    let on = v.on.clone().unwrap_or_else(|| now.clone());
                                    chosen = Some((c.clone(), on));
                                }
                            }
                            if !drawn.editing {
                                v.on = None;
                            }
                        });
                    }
                    Element::List(items) => {
                        ui.push_id(("panel-list", i), |ui| {
                            for item in items {
                                let r = match (&item.command, &item.open) {
                                    (None, None) => ui.label(&item.text),
                                    _ => ui.link(&item.text),
                                };
                                let r = if item.hint.is_empty() {
                                    r
                                } else {
                                    r.on_hover_text(&item.hint)
                                };
                                if r.clicked() {
                                    match (&item.command, &item.open) {
                                        (Some(c), _) => {
                                            placed = !item.on.is_empty();
                                            chosen = Some((c.clone(), item.on.clone()));
                                        }
                                        (None, Some(s)) => {
                                            placed = true;
                                            open = Some(s.clone());
                                        }
                                        (None, None) => {}
                                    }
                                }
                            }
                        });
                    }
                }
            }
            if shown.cut > 0 {
                ui.weak(format!(
                    "{} more not shown (a panel shows at most {})",
                    shown.cut,
                    mg_plugin::MAX_ELEMENTS
                ));
            }
            if shown.shortened {
                ui.weak(format!("Texts of over {} characters are cut short.", mg_plugin::MAX_TEXT));
            }
        }
    };
    match on_page {
        Some(_) => body(ui),
        None => {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, body);
        }
    }
    let revision = app.ws.as_ref().map(mg_edit::Workspace::revision);
    let mut outdated = false;
    if let Some(state) = app.plugins.panel_state(of) {
        state.fields = fields;
        // (Nothing takes a render in while the panel is drawn.)
        if state.shown.is_none() {
            state.shown = shown;
        }
        // A click on a place the panel named, in a module that changed
        // since: the place (an object is its area, list and index) may be
        // another's now. Nothing is run or opened; it is drawn again.
        outdated = placed && state.shown_at != revision;
        state.stale |= outdated;
    }
    if outdated {
        (chosen, open) = (None, None);
        app.log.warn(format!(
            "{name}: the module changed since this panel was drawn, so nothing was done: it is \
             drawn again"
        ));
    }
    // A color being picked, drawn on the objects it is for.
    if let Some((picking, on)) = picked {
        crate::plugins::preview_picked_on(app, Some(picking), &on);
    }
    // A button's command (or an item's, or a field's), on what it names,
    // else on what is selected, with the fields' values.
    if let Some((command, on)) = chosen {
        let values: BTreeMap<String, serde_json::Value> =
            app.plugins.panel_state(of).map(|s| s.values()).unwrap_or_default();
        let selected = if on.is_empty() { selection(app) } else { on };
        let (plugin, command) = (of.plugin().to_string(), command);
        let open = on_page.and_then(page_open);
        app.actions.push(Action::RunPluginCommand { plugin, command, selected, values, open });
    }
    if let Some(s) = open {
        app.open_selected(&s);
    }
}

#[test]
fn pending_panel_survives_a_desktop_move_until_unloaded() {
    std::thread::spawn(|| {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let key = ("example.module-overview".to_string(), "overview".to_string());
        let tab = Tab::PluginPanel { plugin: key.0.clone(), panel: key.1.clone() };
        app.plugin_dir =
            Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples"));
        app.load_plugins();
        app.enable_plugin(&key.0, true);
        app.dock = egui_dock::DockState::new(vec![tab.clone()]);
        let (_sender, receiver) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let state = PanelState { running: Some((receiver, stop.clone())), ..Default::default() };
        app.plugins.panels.insert(key.clone(), state);
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(false);
        egui::Context::set_immediate_viewport_renderer(|ctx, mut view| {
            let id = view.ids.this;
            let mut input = egui::RawInput { viewport_id: id, ..Default::default() };
            input
                .viewports
                .insert(id, egui::ViewportInfo { minimized: Some(true), ..Default::default() });
            ctx.run_ui(input, |ui| (view.viewport_ui_cb)(ui)).textures_delta.clear();
        });
        app.move_to_desktop(tab.clone(), false);
        ctx.run_ui(Default::default(), |ui| app.ui(ui)).textures_delta.clear();
        assert!(app.desktop_of(&tab).is_some());
        app.run(Action::OpenTab(tab.clone()));
        app.panels_frame(&ctx);
        assert_eq!(app.dock.iter_all_tabs().filter(|(_, t)| **t == tab).count(), 1);
        assert!(!stop.load(Ordering::Relaxed));
        assert!(app.plugins.panels[&key].running.is_some());
        app.enable_plugin(&key.0, false);
        app.panels_frame(&ctx);
        assert!(app.dock.find_tab(&tab).is_none());
        assert!(stop.load(Ordering::Relaxed));
        assert!(!app.plugins.panels.contains_key(&key));
    })
    .join()
    .unwrap();
}
