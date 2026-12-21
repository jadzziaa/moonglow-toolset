//! Material values made by plugins for the editor's pictures (API 0.18).
//! The area and model views request targets as they are shown. At the
//! following frame, reconcile edits and selection *before* taking worker
//! results. Neither the workspace nor a shared model owns an override.

mod cache;
mod target;
#[cfg(test)]
mod tests;
mod views;
mod worker;

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use mg_core::ResType;
use mg_edit::Workspace;
use mg_plugin::{PREVIEW_LIMIT, Plugin};
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::Moonglow;
use crate::plugins::PreviewStatus;
use cache::{Cache, Output, State};
use target::{Changes, Target, Views};
pub(crate) use views::{Applied, area, model};
use worker::{Reply, Tables, Ticket, Work, Worker};

#[derive(Clone)]
struct Provider {
    plugin: Arc<Plugin>,
    settings: Arc<mg_plugin::Settings>,
}

impl Provider {
    fn supports(&self, kind: ObjectKind) -> bool {
        self.plugin.manifest.preview.as_ref().is_some_and(|p| p.kinds.contains(&kind))
    }
}

type Providers = BTreeMap<Arc<str>, Provider>;

#[derive(Clone)]
struct JobKey {
    target: Target,
    plugin: Arc<str>,
}

#[derive(Default)]
pub(crate) struct Previews {
    providers: Providers,
    scope: Option<(Option<u64>, u64, u64)>,
    revision: u64,
    tables: Arc<Tables>,
    views: Views,
    seen: Views,
    selected: HashSet<Target>,
    cache: Cache,
    worker: Option<Worker>,
    logged: HashSet<Arc<str>>,
    replan: bool,
    runs: u64,
}

impl Moonglow {
    pub(crate) fn preview_values_frame(&mut self, ctx: &egui::Context) {
        if self.previews.providers.is_empty()
            && self.previews.worker.is_none()
            && self.plugins.preview_status.is_empty()
            && !self
                .plugins
                .installed
                .iter()
                .any(|p| p.plugin.as_ref().is_ok_and(|p| p.manifest.preview.is_some()))
        {
            return;
        }
        let mut previews = std::mem::take(&mut self.previews);
        previews.frame(self, ctx);
        self.previews = previews;
    }

    /// Provider requests sent and space charged to the answer cache.
    #[doc(hidden)]
    pub fn preview_value_usage(&self) -> (u64, usize) {
        (self.previews.runs, self.previews.cache.bytes())
    }
}

impl Previews {
    pub(crate) fn under_way(&self) -> bool {
        self.replan
            || !self.cache.wanted.is_empty()
            || self.worker.as_ref().is_some_and(|w| w.count != 0)
    }

    /// A reload can replace the script without changing its manifest.
    pub(crate) fn reload(&mut self) {
        self.cache.clear();
        self.logged.clear();
        self.replan = !self.providers.is_empty();
    }

    /// Let a load-order change take the game data. Cancel the work that
    /// still has it, leaving finished answers alone until the order changes.
    pub(crate) fn interrupt(&mut self) -> bool {
        if self.worker.as_ref().is_none_or(|w| w.count == 0) {
            return false;
        }
        for key in self.cache.running() {
            *self.cache.state(&key).expect("a pending answer") = State::Wanted;
            self.replan = true;
        }
        true
    }

    fn bindings(&mut self, app: &mut Moonglow, shaders: bool) -> HashSet<Arc<str>> {
        let mut old = std::mem::take(&mut self.providers);
        let mut changed = HashSet::new();
        let mut active = BTreeMap::new();
        let mut bound = HashSet::new();
        // Includes trusted project plugins in preference to installed copies.
        for plugin in app.enabled_plugins() {
            // Folders are ordered. Binding a second copy of an ID would
            // replace the first and invalidate its answers on every frame.
            let id = plugin.manifest.id.as_str();
            if !bound.insert(id)
                || plugin.manifest.preview.is_none()
                || plugin.manifest.is_external()
            {
                continue;
            }
            active.insert(id.to_owned(), PreviewStatus { shaders, ..Default::default() });
            if !shaders || app.settings.disabled_plugin_previews.iter().any(|p| p == id) {
                continue;
            }
            let settings = app.plugin_settings(plugin);
            if let Some((name, previous)) = old.remove_entry(id)
                && *previous.plugin == *plugin
                && *previous.settings == settings
            {
                self.providers.insert(name, previous);
            } else {
                let name = Arc::<str>::from(id);
                changed.insert(name.clone());
                self.providers.insert(
                    name,
                    Provider { plugin: Arc::new(plugin.clone()), settings: Arc::new(settings) },
                );
            }
        }
        changed.extend(old.into_keys());
        if !changed.is_empty()
            || active.keys().ne(app.plugins.preview_status.keys())
            || app.plugins.preview_status.values().any(|s| s.shaders != shaders)
        {
            app.plugins.preview_status = active;
            self.replan = true;
        }
        changed
    }

    fn frame(&mut self, app: &mut Moonglow, ctx: &egui::Context) {
        let shaders = app.game_shaders() && app.game.is_some();
        let changed = self.bindings(app, shaders);
        let retry = std::mem::take(&mut app.plugins.preview_retry);
        if self.providers.is_empty() {
            if self.scope.take().is_some() {
                self.cache.clear();
                self.views = Views::default();
                self.seen = Views::default();
                self.selected.clear();
                self.tables = Arc::default();
                self.logged.clear();
            }
            self.receive(app);
            if self.worker.as_ref().is_some_and(|w| w.count == 0) {
                self.worker = None;
            }
            self.replan = false;
            return;
        }
        let ws = app.ws.as_ref();
        let game = app.game.as_ref().expect("providers require game data");
        let scope = (ws.map(Workspace::identity), app.load_order, game.resman.identity().id());
        let revision = ws.map_or(0, Workspace::revision);
        let mut edits = Changes::default();
        let touched = if self.scope != Some(scope) {
            None
        } else if self.revision == revision {
            Some(Vec::new())
        } else {
            ws.and_then(|w| w.touched_since(self.revision))
        };
        if let Some(touched) = touched {
            if !touched.is_empty() {
                edits = Changes::since(touched);
                let kept = self.cache.rows.len();
                self.cache.rows.retain(|target, _| !edits.touches(target));
                self.replan |= kept != self.cache.rows.len();
                for name in &edits.tables {
                    let key = ResKey::new(*name, ResType::TWODA);
                    let tables = Arc::make_mut(&mut self.tables);
                    match ws.and_then(|w| w.module.shared(&key)) {
                        Some(bytes) => {
                            tables.insert(*name, bytes.clone());
                        }
                        None => {
                            tables.remove(name);
                        }
                    }
                }
            }
        } else {
            self.reload();
            self.scope = Some(scope);
            self.tables = Arc::new(
                ws.into_iter()
                    .flat_map(|w| {
                        w.module
                            .keys()
                            .filter(|k| k.restype == ResType::TWODA)
                            .filter_map(|k| w.module.shared(k).map(|b| (k.resref, b.clone())))
                    })
                    .collect(),
            );
        }
        self.revision = revision;
        if !changed.is_empty() || !retry.is_empty() || !edits.tables.is_empty() {
            self.logged
                .retain(|id| !changed.contains(id) && !retry.iter().any(|p| p == id.as_ref()));
            self.cache.invalidate(&changed, &retry, &edits.tables);
            self.replan = true;
        }
        let mut seen = std::mem::take(&mut self.seen);
        seen.include_loaded(app);
        let selected = seen.selected(app);
        let plan = self.replan || self.views != seen || self.selected != selected;
        self.views = seen;
        self.selected = selected;
        if plan {
            self.cache.plan(&self.providers, self.views.targets(app, &self.selected));
            self.replan = false;
        }
        let received = self.receive(app);
        let sent = !app.game_waits.any() && self.dispatch(app, ctx);
        if plan || received || sent {
            for s in app.plugins.preview_status.values_mut() {
                *s = PreviewStatus { shaders, ..Default::default() };
            }
            self.cache.report(&mut app.plugins.preview_status);
            for (id, status) in &app.plugins.preview_status {
                if let Some(error) = &status.error
                    && self.logged.insert(Arc::from(id.as_str()))
                {
                    app.log.error(error.clone());
                }
                if status.failed == 0 && status.pending == 0 {
                    self.logged.remove(id.as_str());
                }
            }
        }
    }

    fn receive(&mut self, app: &Moonglow) -> bool {
        let mut any = false;
        while let Some(w) = &mut self.worker {
            match w.receive.try_recv() {
                Ok(reply) => {
                    w.count -= 1;
                    w.bytes -= reply.size;
                    any = true;
                    self.accept(reply, app.ws.as_ref());
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    for key in self.cache.running() {
                        self.finish(
                            &key,
                            Output {
                                result: Err("Material preview worker stopped".into()),
                                tables: Vec::new(),
                            },
                        );
                    }
                    any = true;
                    break;
                }
            }
        }
        any
    }

    fn accept(&mut self, reply: Reply, ws: Option<&Workspace>) {
        let Reply { key, stop, revision, reads, result, .. } = reply;
        let Some(state) = self.cache.state(&key) else { return };
        if !matches!(state, State::Running(ticket) if Arc::ptr_eq(&ticket.0, &stop)) {
            return;
        }
        if let Some(ws) = ws
            && reads.iter().any(|r| ws.changed_at(&ResKey::new(*r, ResType::TWODA)) > revision)
        {
            *state = State::Wanted;
            self.cache.wanted.push_back(key);
            return;
        }
        self.finish(&key, Output { result, tables: reads });
    }

    fn finish(&mut self, key: &JobKey, mut output: Output) {
        if let Err(e) = &mut output.result {
            *e = format!("{} preview for {}. {e}", key.plugin, key.target.label());
        }
        self.cache.complete(key, output);
    }

    /// Bound both the time spent taking snapshots in a pass and the bytes
    /// waiting in the worker. The queue never blocks the editor.
    fn dispatch(&mut self, app: &mut Moonglow, ctx: &egui::Context) -> bool {
        let start = Instant::now();
        let mut count = 0;
        while let Some(key) = self.cache.wanted.front() {
            if self.worker.as_ref().is_some_and(|w| w.count >= worker::QUEUE) {
                break;
            }
            if count >= 32 || count > 0 && start.elapsed() >= Duration::from_millis(2) {
                ctx.request_repaint();
                break;
            }
            let key = key.clone();
            let snapshot = key.target.snapshot(app);
            if let Ok(Some((_, size))) = &snapshot
                && self.worker.as_ref().is_some_and(|w| w.bytes + size > PREVIEW_LIMIT)
            {
                break;
            }
            self.cache.wanted.pop_front();
            count += 1;
            let (fields, size) = match snapshot {
                Ok(Some(data)) => data,
                other => {
                    self.finish(
                        &key,
                        Output { result: other.map(|_| Vec::new()), tables: Vec::new() },
                    );
                    continue;
                }
            };
            if self.worker.is_none() {
                match Worker::start(ctx) {
                    Ok(w) => self.worker = Some(w),
                    Err(e) => {
                        self.finish(&key, Output { result: Err(e), tables: Vec::new() });
                        continue;
                    }
                }
            }
            let stop = Arc::new(AtomicBool::new(false));
            let work = Work {
                key: key.clone(),
                revision: self.revision,
                provider: self.providers[&key.plugin].clone(),
                selected: self.cache.rows[&key.target].selected,
                fields,
                size,
                game: app.game.clone().expect("providers require game data"),
                tables: self.tables.clone(),
                stop: stop.clone(),
            };
            let worker = self.worker.as_mut().expect("started above");
            if worker.send.try_send(work).is_err() {
                self.finish(
                    &key,
                    Output {
                        result: Err("Material preview worker stopped".into()),
                        tables: Vec::new(),
                    },
                );
                continue;
            }
            worker.count += 1;
            worker.bytes += size;
            self.runs += 1;
            *self.cache.state(&key).expect("queued target") = State::Running(Ticket(stop));
        }
        count > 0
    }
}
