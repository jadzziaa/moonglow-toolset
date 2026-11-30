//! The models plugins' layers add to an area's view (`[layer]`,
//! `mg.layer`): each layer's handler run beside the window, as a panel's
//! is, and what it returned drawn with the area. The view's alone: nothing
//! of it is in the area's model, its files, its Undo or what is picked.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Weak};
use std::time::Instant;

use glam::{Mat4, Vec3};
use mg_area::{AreaModel, AreaObject, AreaScene};
use mg_core::ResRef;
use mg_plugin::{Added, Input, Layer, LayerDecl, LayerEntry, MAX_LAYERS, Plugin, Spot};
use mg_preview::compose::Composed;
use mg_preview::vfx::{self, Hook, VisualEffect};
use mg_rules::ObjectKind;

use crate::Moonglow;
use crate::area_view::AreaView;
use crate::plugin_kinds::{PANEL_QUIET, PanelHost};

/// How many models a view loads a frame for its layers.
const LOAD_A_FRAME: usize = 4;

/// The most triangles a layer draws; the rest of its entries are left out.
pub const MAX_TRIANGLES: usize = 2_000_000;

/// A layer's list, and its number.
type List = (u64, Arc<Layer>);

/// A layer of an area: its plugin's id, its own and the area.
type Key = (String, String, ResRef);

type Ran = Result<Layer, mg_plugin::PluginError>;

/// The layers of the areas' views.
#[derive(Debug, Default)]
pub struct Layers {
    of: BTreeMap<Key, State>,
    /// The areas drawn in the frame before.
    shown: BTreeSet<ResRef>,
    /// The runs begun whose threads may still hold the game's data.
    threads: Vec<Weak<AtomicBool>>,
    /// Counts the lists, each its own number.
    lists: u64,
    /// How many runs were begun.
    pub runs: u64,
    /// While it is so, a run's thread stays as it is, with what it holds (for
    /// the tests: a run that can't be stopped).
    #[doc(hidden)]
    pub stuck: Arc<AtomicBool>,
}

/// What a layer returned for an area.
#[derive(Debug)]
struct State {
    stale: bool,
    running: Option<(Receiver<Ran>, Arc<AtomicBool>)>,
    /// The workspace's revision it was run at, the last one seen, and when
    /// edits will have stopped for [`PANEL_QUIET`].
    revision: Option<u64>,
    seen: Option<u64>,
    quiet_at: Option<Instant>,
    /// Its list as last returned, and which of the lists it is.
    list: Option<List>,
    /// Its last run was stopped for its time: the list is the one before.
    late: bool,
    failed: Option<String>,
    /// What the log was told of it.
    said: Vec<String>,
}

impl Default for State {
    fn default() -> State {
        State {
            stale: true,
            running: None,
            revision: None,
            seen: None,
            quiet_at: None,
            list: None,
            late: false,
            failed: None,
            said: Vec::new(),
        }
    }
}

impl State {
    fn stop(&self) {
        if let Some((_, stop)) = &self.running {
            stop.store(true, Ordering::Relaxed);
        }
    }

    /// What a run came to, taken in: past its time the last list stays,
    /// a failure takes it away, and the same list again is the same one.
    fn took(&mut self, result: Ran, lists: &mut u64) {
        match result {
            // (Stopped for the game's data: run again.)
            Err(mg_plugin::PluginError::Canceled(_)) => self.stale = true,
            Err(e) if e.ran_out() => {
                self.late = true;
                self.failed = None;
            }
            Err(e) => {
                (self.late, self.list) = (false, None);
                self.failed = Some(e.to_string());
            }
            Ok(layer) => {
                (self.late, self.failed) = (false, None);
                if self.list.as_ref().is_none_or(|(_, l)| **l != layer) {
                    *lists += 1;
                    self.list = Some((*lists, Arc::new(layer)));
                }
            }
        }
    }
}

impl Layers {
    /// Whether a layer is being run, or waits for the edits to stop.
    pub(crate) fn under_way(&self) -> bool {
        self.of.values().any(|s| s.running.is_some() || s.quiet_at.is_some())
    }

    /// Whether a run's thread may still hold the game's data: one stopped
    /// ends at its code's next step, which a long call (a pattern that
    /// takes seconds to match) puts off.
    pub(crate) fn holding(&self) -> bool {
        self.threads.iter().any(|t| t.strong_count() > 0)
    }

    #[doc(hidden)]
    pub fn thread_alive(&self) -> bool {
        self.holding()
    }

    /// Whether a layer is being run.
    pub fn running(&self) -> bool {
        self.of.values().any(|s| s.running.is_some())
    }

    /// Stops the runs under way (the game's data is to change: they hold
    /// it), each run again after.
    pub(crate) fn stop(&self) {
        self.of.values().for_each(State::stop);
    }

    /// Forgets every layer: the plugins changed.
    pub(crate) fn clear(&mut self) {
        self.of.values().for_each(State::stop);
        self.of.clear();
    }

    /// Marks a plugin's layers to be run again: one of its jobs ended.
    pub(crate) fn stale(&mut self, plugin: &str) {
        for ((p, _, _), s) in &mut self.of {
            s.stale |= p == plugin;
        }
    }
}

/// The layers of the enabled plugins, in their plugins' order.
fn declared(app: &Moonglow) -> Vec<(&Plugin, &LayerDecl)> {
    let plugins = app.enabled_plugins().into_iter();
    plugins.flat_map(|p| p.manifest.layers.iter().map(move |l| (p, l))).collect()
}

impl Moonglow {
    /// Runs the layers of the areas in view where they are stale, one at a
    /// time, and takes in what those begun returned. Called once a frame;
    /// runs no plugin code in it, unless jobs run to their end at once
    /// (tests).
    pub(crate) fn layers_frame(&mut self, ctx: &egui::Context) {
        if let Some(text) = self.plugins.copied.take() {
            ctx.copy_text(text);
        }
        let areas = std::mem::take(&mut self.plugins.layers.shown);
        let declared: Vec<(Plugin, LayerDecl)> =
            declared(self).into_iter().map(|(p, l)| (p.clone(), l.clone())).collect();
        let layers = &mut self.plugins.layers;
        if declared.is_empty() && layers.of.is_empty() {
            return;
        }
        let views = &self.area_views;
        layers.of.retain(|(plugin, id, area), s| {
            let keep = views.contains_key(area)
                && declared.iter().any(|(p, l)| p.manifest.id == *plugin && l.id == *id);
            if !keep {
                s.stop();
            }
            keep
        });
        for ((_, _, area), s) in &mut layers.of {
            if let Some((rx, _)) = &s.running {
                let result = match rx.try_recv() {
                    Err(TryRecvError::Empty) => None,
                    Ok(result) => Some(result),
                    Err(TryRecvError::Disconnected) => Some(Err(stopped())),
                };
                if let Some(result) = result {
                    s.running = None;
                    s.took(result, &mut layers.lists);
                }
            }
            if !areas.contains(area) {
                s.quiet_at = None;
            }
        }
        layers.threads.retain(|t| t.strong_count() > 0);
        let Some(revision) = self.ws.as_ref().map(mg_edit::Workspace::revision) else { return };
        let mut next: Vec<(Key, Plugin)> = Vec::new();
        for &area in &areas {
            for (p, l) in &declared {
                let key = (p.manifest.id.clone(), l.id.clone(), area);
                let s = layers.of.entry(key.clone()).or_default();
                if l.on_edits && s.revision.is_some_and(|r| r != revision) {
                    // (A drag's edits run it once, when they stop; with jobs
                    // run to their end at once, at once.)
                    let now = Instant::now();
                    if s.seen != Some(revision) {
                        s.seen = Some(revision);
                        s.quiet_at = Some(now + PANEL_QUIET);
                    }
                    match s.quiet_at {
                        Some(t) if self.background_jobs && now < t => {
                            ctx.request_repaint_after(t - now);
                        }
                        _ => s.stale = true,
                    }
                }
                if s.stale && s.running.is_none() {
                    next.push((key, p.clone()));
                }
            }
        }
        let failed = layers.of.values_mut().filter_map(|s| {
            let failed = s.failed.as_ref().filter(|e| s.said != [(*e).clone()])?.clone();
            s.said = vec![failed.clone()];
            Some(failed)
        });
        failed.for_each(|e| self.log.error(e));
        if self.job.is_some() || layers.holding() {
            return;
        }
        for (key, plugin) in next {
            if self.start_layer(&key, plugin, revision, ctx) {
                break;
            }
        }
    }

    /// A layer's run begun: `true` on a thread of its own, or (jobs run to
    /// their end at once) done here.
    fn start_layer(
        &mut self,
        key: &Key,
        plugin: Plugin,
        revision: u64,
        ctx: &egui::Context,
    ) -> bool {
        let module = match self.ws.as_mut().map(|ws| ws.snapshot()) {
            Some(Ok(m)) => m,
            _ => return false,
        };
        let input = Input {
            settings: Some(self.plugin_settings(&plugin)),
            nwsync: self.plugin_nwsync(),
            ..Input::new(module, self.game.clone())
        };
        let background = self.background_jobs;
        let layers = &mut self.plugins.layers;
        layers.runs += 1;
        let Some(s) = layers.of.get_mut(key) else { return false };
        (s.stale, s.quiet_at) = (false, None);
        (s.revision, s.seen) = (Some(revision), Some(revision));
        let stop = Arc::new(AtomicBool::new(false));
        let host = PanelHost { stop: stop.clone() };
        let (id, area) = (key.1.clone(), key.2);
        let run = move || mg_plugin::run_layer(&plugin, &id, area, input, Rc::new(host));
        if !background {
            s.took(run(), &mut layers.lists);
            ctx.request_repaint();
            return false;
        }
        layers.threads.push(Arc::downgrade(&stop));
        let (tx, rx) = std::sync::mpsc::channel();
        let (repaint, stuck) = (ctx.clone(), layers.stuck.clone());
        let started = std::thread::Builder::new().name("moonglow layer".into()).spawn(move || {
            while stuck.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let _ = tx.send(run());
            repaint.request_repaint();
        });
        match started {
            Ok(_) => s.running = Some((rx, stop)),
            Err(_) => s.took(Err(stopped()), &mut layers.lists),
        }
        s.running.is_some()
    }
}

fn stopped() -> mg_plugin::PluginError {
    mg_plugin::PluginError::Package("its run stopped".into())
}

/// What an area's view has of its layers.
#[derive(Debug, Default)]
pub struct Drawn {
    /// The layers not shown in this view (their Show off).
    hidden: BTreeSet<(String, String)>,
    /// What `pieces` was made from: the lists (and whether each shows) and
    /// the area's model.
    made_for: Option<(Vec<(u64, bool)>, u64)>,
    /// The game's data they were read from (the load order's number: a
    /// share of it, even a weak one, would keep it from being changed).
    load_order: u64,
    models: BTreeMap<String, Option<Arc<Composed>>>,
    effects: BTreeMap<u32, Option<VisualEffect>>,
    pieces: Vec<Piece>,
    lines: Vec<Line>,
    /// Models are still to be loaded.
    loading: bool,
    /// Changes with what is drawn: the picture is drawn again.
    pub(crate) stamp: u64,
}

/// A model drawn.
#[derive(Debug)]
struct Piece {
    model: Arc<Composed>,
    entry: LayerEntry,
    /// The hook it hangs on, of an effect on an object.
    hook: Option<(VisualEffect, Hook)>,
}

/// A layer's line in the bar.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    key: (String, String),
    title: String,
    hint: String,
    /// How many of its entries are drawn (or would be, shown), of how many.
    drawn: usize,
    of: usize,
    on: bool,
    late: bool,
    failed: bool,
}

impl Drawn {
    /// How many models are drawn.
    pub fn models(&self) -> usize {
        self.pieces.len()
    }

    /// How many triangles they have.
    pub fn triangles(&self) -> usize {
        self.pieces.iter().map(|p| triangles(&p.model)).sum()
    }

    /// Counts what was drawn anew.
    #[doc(hidden)]
    pub fn stamp(&self) -> u64 {
        self.stamp
    }

    /// Where its models are, as the area is at rest.
    #[doc(hidden)]
    pub fn placed_for_tests(&self, view: &AreaView) -> Vec<Mat4> {
        let (Some(scene), Some(model)) = (&view.scene, &view.model) else { return Vec::new() };
        self.placed(scene, model).into_iter().map(|(_, at)| at).collect()
    }

    pub(crate) fn loading(&self) -> bool {
        self.loading
    }

    /// The models drawn, where each is in the area as `shown` has its
    /// objects.
    pub(crate) fn placed(
        &self,
        scene: &AreaScene,
        shown: &AreaModel,
    ) -> Vec<(Arc<Composed>, Mat4)> {
        let at = places(shown, self.pieces.iter().map(|p| &p.entry));
        let placed = self.pieces.iter().filter_map(|p| {
            let base = match p.entry.spot {
                Spot::At(at) => Mat4::from_translation(Vec3::from(at)),
                Spot::On(kind, index) => {
                    let i = *at.get(&(kind, index))?;
                    match &p.hook {
                        Some((fx, hook)) => scene.placed_hook(shown, i, fx, *hook)?,
                        None => standing(&shown.objects[i]),
                    }
                }
            };
            let own = Mat4::from_translation(Vec3::from(p.entry.offset))
                * Mat4::from_rotation_z(p.entry.turn.to_radians())
                * Mat4::from_scale(Vec3::splat(p.entry.scale));
            Some((p.model.clone(), base * own))
        });
        placed.collect()
    }
}

fn triangles(model: &Composed) -> usize {
    model.models().flat_map(|m| &m.meshes).map(|m| m.index_count as usize / 3).sum()
}

/// Where an object stands and how it is turned, without its own scale.
fn standing(o: &AreaObject) -> Mat4 {
    let (_, turn, at) = o.transform().to_scale_rotation_translation();
    Mat4::from_rotation_translation(turn, at)
}

/// Where in the area's objects each is (by its kind and its place in its
/// list); empty where no entry is on one.
fn places<'a>(
    area: &AreaModel,
    mut entries: impl Iterator<Item = &'a LayerEntry>,
) -> HashMap<(ObjectKind, usize), usize> {
    match entries.any(|e| matches!(e.spot, Spot::On(..))) {
        true => area.objects.iter().enumerate().map(|(i, o)| ((o.kind, o.index), i)).collect(),
        false => HashMap::new(),
    }
}

/// What a view draws of its layers, made again where a list, the area or
/// the game's data changed: a few models loaded a frame.
pub(crate) fn frame(app: &mut Moonglow, ctx: &egui::Context, view: &mut AreaView) {
    let area = view.area;
    if app.plugins.layers.of.is_empty() && view.layers.lines.is_empty() {
        // (None of this area's yet: run once the area has been drawn.)
        if declared(app).is_empty() {
            return;
        }
    }
    app.plugins.layers.shown.insert(area);
    let d = &mut view.layers;
    let mut lists: Vec<(Line, Option<List>)> = Vec::new();
    for (p, l) in declared(app) {
        let key = (p.manifest.id.clone(), l.id.clone());
        let Some(s) = app.plugins.layers.of.get(&(key.0.clone(), key.1.clone(), area)) else {
            ctx.request_repaint();
            continue;
        };
        let on = !d.hidden.contains(&key);
        let line = Line {
            key,
            title: l.title.clone(),
            hint: l.hint.clone(),
            drawn: 0,
            of: 0,
            on,
            late: s.late,
            failed: s.failed.is_some(),
        };
        lists.push((line, s.list.clone()));
    }
    let (Some(model), Some(scene), Some(vp), Some(game)) =
        (&view.model, view.scene.as_mut(), app.viewport.as_ref(), app.game.as_ref())
    else {
        (d.lines, d.loading, d.made_for) = (Vec::new(), false, None);
        return;
    };
    if d.load_order != app.load_order {
        (d.load_order, d.made_for) = (app.load_order, None);
        d.pieces.clear();
        d.models.clear();
        d.effects.clear();
    }
    let made_for = (
        lists.iter().map(|(l, list)| (list.as_ref().map_or(0, |(n, _)| *n), l.on)).collect(),
        view.model_gen,
    );
    if d.made_for.as_ref() == Some(&made_for) && !d.loading && d.lines.len() == lists.len() {
        for (line, (now, _)) in d.lines.iter_mut().zip(lists) {
            *line = Line { drawn: line.drawn, of: line.of, ..now };
        }
        return;
    }
    d.made_for = Some(made_for);
    let entries = || lists.iter().filter_map(|(_, l)| l.as_ref()).flat_map(|(_, l)| &l.entries);
    let at = places(model, entries());
    let (mut pieces, mut wanted) = (Vec::new(), BTreeSet::new());
    let (mut loaded, mut room) = (0, MAX_LAYERS);
    d.loading = false;
    let mut lines = Vec::new();
    for (mut line, list) in lists {
        let Some((_, list)) = list else {
            lines.push(line);
            continue;
        };
        let mut said = list.faults.clone();
        let mut missing = BTreeSet::new();
        let (mut sum, mut full) = (0, false);
        let mut over = list.cut;
        line.of = list.entries.len() + list.cut;
        for entry in &list.entries {
            if let Spot::On(kind, index) = entry.spot
                && !at.contains_key(&(kind, index))
            {
                line.of -= 1;
                continue;
            }
            if room == 0 || full {
                over += 1;
                continue;
            }
            // Its models: its own, or its row's.
            let named: Vec<(Option<(VisualEffect, Hook)>, String)> = match &entry.shape {
                Added::Model(name) => vec![(None, name.clone())],
                Added::Effect(row) => {
                    let fx = d.effects.entry(*row).or_insert_with(|| vfx::row(game, *row));
                    let Some(fx) = fx else {
                        missing.insert(format!("visualeffects.2da has no row {row}"));
                        continue;
                    };
                    let named: Vec<(Hook, &str)> = match entry.spot {
                        Spot::At(_) => fx.model_at_location().into_iter().collect(),
                        Spot::On(kind, index) => {
                            let o = &model.objects[at[&(kind, index)]];
                            let size = o.preview.as_ref().and_then(|p| p.size);
                            let size = size.filter(|_| kind == ObjectKind::Creature);
                            fx.models(size.unwrap_or(vfx::OBJECT_SIZE))
                        }
                    };
                    let on = matches!(entry.spot, Spot::On(..));
                    let hung = |hook| on.then(|| (fx.clone(), hook));
                    named.into_iter().map(|(h, n)| (hung(h), n.to_ascii_lowercase())).collect()
                }
            };
            if named.is_empty()
                && let Added::Effect(row) = entry.shape
            {
                missing.insert(format!("row {row} of visualeffects.2da has no model here"));
            }
            let mut drawn = false;
            for (hook, name) in named {
                wanted.insert(name.clone());
                let made = match d.models.get(&name) {
                    Some(made) => made.clone(),
                    None if loaded == LOAD_A_FRAME => {
                        d.loading = true;
                        continue;
                    }
                    None => {
                        loaded += 1;
                        let made = scene.placed_model(&vp.gpu, game, &name);
                        d.models.insert(name.clone(), made.clone());
                        made
                    }
                };
                let Some(model) = made else {
                    missing.insert(format!("no model {name}"));
                    continue;
                };
                let more = triangles(&model);
                if sum + more > MAX_TRIANGLES {
                    full = true;
                    break;
                }
                sum += more;
                drawn = true;
                if line.on {
                    pieces.push(Piece { model, entry: entry.clone(), hook });
                }
                room = room.saturating_sub(1);
            }
            line.drawn += usize::from(drawn);
            over += usize::from(full);
        }
        if over > 0 {
            said.push(format!("{over} more are left out: there are too many"));
        }
        said.extend(missing);
        let key = (line.key.0.clone(), line.key.1.clone(), area);
        if let Some(s) = app.plugins.layers.of.get_mut(&key)
            && !d.loading
            && s.said != said
        {
            for text in &said {
                app.log.warn(format!("{}: {area}: {text}", line.title));
            }
            s.said = said;
        }
        lines.push(line);
    }
    d.models.retain(|name, _| wanted.contains(name));
    (d.pieces, d.lines) = (pieces, lines);
    d.stamp += 1;
    if d.loading {
        ctx.request_repaint();
    }
}

/// Whether the bar has a line of a layer's.
pub(crate) fn has_lines(view: &AreaView) -> bool {
    view.layers.lines.iter().any(Line::shown)
}

impl Line {
    fn shown(&self) -> bool {
        self.of > 0 || self.late || self.failed
    }

    fn text(&self) -> String {
        let models = match (self.drawn, self.of) {
            (1, 1) => "1 model".to_string(),
            (n, of) if n == of => format!("{n} models"),
            (n, of) => format!("{n} of {of} models"),
        };
        match (self.failed, self.late && self.of == 0, self.on) {
            (true, ..) => format!("{} failed: see the log", self.title),
            (_, true, _) => format!("{} took too long: nothing to show", self.title),
            (.., true) => format!("{} shows {models}: not saved", self.title),
            (.., false) => format!("{}: {models} hidden, not saved", self.title),
        }
    }
}

/// The bar's lines of the layers, each with its Show.
pub(crate) fn rows(ui: &mut egui::Ui, view: &mut AreaView) {
    for line in view.layers.lines.iter().filter(|l| l.shown()) {
        ui.horizontal_wrapped(|ui| {
            let warn = ui.visuals().warn_fg_color;
            let r = ui.colored_label(warn, line.text());
            if !line.hint.is_empty() {
                r.on_hover_text(&line.hint);
            }
            if line.of == 0 {
                return;
            }
            let mut on = line.on;
            let check = ui.push_id(&line.key, |ui| {
                ui.add(mg_uikit::Checkbox::new(&mut on, "Show"))
                    .on_hover_text("Off, the view leaves these models out")
            });
            if check.inner.changed() {
                match on {
                    true => view.layers.hidden.remove(&line.key),
                    false => view.layers.hidden.insert(line.key.clone()),
                };
                ui.ctx().request_repaint();
            }
            if line.late {
                ui.label("It took too long, so these are from its last run");
            }
        });
    }
}
