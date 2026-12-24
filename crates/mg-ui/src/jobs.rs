//! Jobs: long work done off the interface's thread, so that the window
//! keeps drawing, says how far the work is, and can call it off.
//!
//! A job reads the module as it was when it began (a snapshot: resources
//! are shared, not copied) and the game data, on a thread of its own, and
//! hands back what it made. Then, on the interface's thread, its `finish`
//! puts that into the application: edits through [`Moonglow::apply`], lines
//! in the log, a window opened. While a job runs the window takes no other
//! input, so nothing changes under it and nothing needs reconciling after.
//!
//! One job runs at a time. With [`Moonglow::background_jobs`] off (tests,
//! and anything without a window to keep alive), starting a job waits for
//! it: the same thread, the same hand-over, done before `start_job` returns.

use std::any::Any;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use mg_module::Module;
use mg_rules::GameData;

use crate::Moonglow;

// A job's thread reads the game data while the interface draws from it.
const _: fn() = || {
    fn shared<T: Send + Sync>() {}
    shared::<GameData>();
    shared::<Module>();
};

/// How far a job is, and whether it was called off; the job writes, the
/// window reads.
#[derive(Debug, Default)]
pub struct Progress {
    done: AtomicUsize,
    total: AtomicUsize,
    cancel: AtomicBool,
    note: Mutex<String>,
}

impl Progress {
    /// `done` of `total` steps are behind (a total of 0: not known).
    pub fn step(&self, done: usize, total: usize) {
        self.done.store(done, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    /// Report one step and tell the worker whether to continue.
    pub(crate) fn advance(&self, done: usize, total: usize) -> bool {
        self.step(done, total);
        !self.cancelled()
    }

    /// What the job is doing now, in a few words.
    pub fn say(&self, note: impl Into<String>) {
        *self.note.lock().unwrap_or_else(|e| e.into_inner()) = note.into();
    }

    /// Whether the job was called off: it should stop at its next step and
    /// return (what it returns is dropped, but for a job started with
    /// [`Moonglow::start_job_to_its_end`], which says itself how far it
    /// came).
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// For a recursive walk that checks for cancellation between files.
    pub(crate) fn cancel_flag(&self) -> &AtomicBool {
        &self.cancel
    }

    fn note(&self) -> String {
        self.note.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// What a job reads.
#[derive(Debug)]
pub struct Context {
    /// The module as it was when the job began, unsaved changes included.
    pub module: Module,
    /// The game data, the module layered in as it was then.
    pub game: Option<Arc<GameData>>,
    /// The load order after the job refreshed the module layer.
    pub load_order: u64,
    pub progress: Arc<Progress>,
    /// The module's NWSync content as the window knew it then, for a
    /// plugin's `mg.nwsync.status()` (none where its project names no
    /// source, or the job needs no module).
    pub nwsync: Option<mg_module::nwsync_content::State>,
    /// Where the module's haks are found, for a plugin's
    /// `ctx.module:haks()` (none without a game install, or where the job
    /// needs no module).
    pub haks: Option<Vec<mg_module::game_data::HakPlace>>,
    /// The plugins' Status Bar lines, which a plugin's job sets.
    pub statuses: crate::plugins::Statuses,
}

type Made = Box<dyn Any + Send>;
type Finish = Box<dyn FnOnce(&mut Moonglow, Made)>;

/// A job under way.
pub struct Job {
    /// What the log calls it (a plugin's: its name and the command's
    /// title).
    pub title: String,
    /// A plugin's job: its window's heading (the command's title alone)
    /// and the plugin's name, shown on hover; its window leaves the
    /// window behind it as it is, not dimmed, for a color being picked to
    /// be judged through it.
    pub(crate) plugin: Option<(String, String)>,
    progress: Arc<Progress>,
    thread: JoinHandle<Made>,
    finish: Finish,
    /// Its work is handed over when it was called off too
    /// ([`Moonglow::start_job_to_its_end`]).
    to_its_end: bool,
    started: Instant,
    /// The module it works on, where it needs one: [`Moonglow::modules_opened`]
    /// as it began. Closed or another opened before it ends, what it made
    /// is let go, not given to the module open then.
    module_of: Option<u64>,
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job").field("title", &self.title).finish_non_exhaustive()
    }
}

/// A job under way as the Status Bar shows it ([`Moonglow::job_shown`]).
pub(crate) struct JobShown {
    /// What the log calls it.
    pub title: String,
    /// The steps done and their total, where the total is known.
    pub steps: Option<(usize, usize)>,
    /// What it is doing now (empty where it has not said).
    pub note: String,
}

/// Asks for a frame from a thread of the window's whose work is done (a
/// look at the module's files, a watch that heard a change, the game's
/// programs made): at once where the window keeps going (`at_once`:
/// [`Moonglow::background_jobs`]); otherwise (the UI tests, which draw
/// their frames themselves) in a second, which a test's run of frames
/// doesn't wait for. What the thread made is taken at the next frame
/// drawn either way. (A frame asked for at once in the middle of a test's
/// run added frames to it, as many as threads were done in it: on a busy
/// machine more than a run allows.)
pub(crate) fn wake(ctx: &egui::Context, at_once: bool) {
    if at_once {
        ctx.request_repaint();
    } else {
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}

/// What a thread that panicked said.
pub(crate) fn panic_text(panic: &Made) -> String {
    mg_render::guard::panic_message(&**panic).unwrap_or_else(|| "it stopped unexpectedly".into())
}

impl Moonglow {
    /// Whether a job is under way (the window takes no other input then).
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Asks for a frame in `after` (the end of a pause timed by the clock,
    /// not by frames): where the window keeps going
    /// ([`Moonglow::background_jobs`]) then; otherwise in a second at the
    /// soonest, which a test's run of frames doesn't wait for (a frame
    /// asked for sooner than a test's frame is long is one at once, and
    /// those went on, frame after frame, until the pause was over). A test
    /// waits the pause out and draws a frame.
    pub(crate) fn frame_after(&self, ctx: &egui::Context, after: Duration) {
        let soonest = if self.background_jobs { Duration::ZERO } else { Duration::from_secs(1) };
        ctx.request_repaint_after(after.max(soonest));
    }
}

/// A wait of `secs` seconds worked out from the time (so long, less what
/// has passed): `None` for one that is over, is not a number or is too
/// long to be a `Duration`. An odd order of events leaves such waits
/// behind: Q or E while the selection was dragged asked for a frame 0.6 s
/// after the key less the time since, which `Duration::from_secs_f64`
/// refused once the drag went on longer, and 4.1.0 stopped.
pub(crate) fn wait(secs: f64) -> Option<Duration> {
    (secs > 0.0).then(|| Duration::try_from_secs_f64(secs).ok()).flatten()
}

/// Asks for a frame in `secs` seconds ([`wait`]); for none where there is
/// nothing left to wait for.
pub(crate) fn repaint_in(ctx: &egui::Context, secs: f64) {
    if let Some(after) = wait(secs) {
        ctx.request_repaint_after(after);
    }
}

/// A window's old models, dropped off the UI thread. Dropping the
/// buffers and textures of one gallery creature in the frame took 5 to
/// 9 ms. A thread per frame took time from the readers too. Keep one
/// for the life of the gallery cache, across module and game changes.
#[derive(Default)]
pub(crate) struct Retired(std::sync::OnceLock<Option<Dropper>>);

struct Dropper {
    send: std::sync::mpsc::Sender<Box<dyn Send>>,
    thread: std::thread::JoinHandle<()>,
}

impl Retired {
    pub(crate) fn let_go(&self, what: impl Send + 'static) {
        let worker = self.0.get_or_init(|| {
            let (send, from) = std::sync::mpsc::channel();
            let thread = std::thread::Builder::new()
                .name("moonglow let go".into())
                .spawn(move || from.into_iter().for_each(drop))
                .ok()?;
            Some(Dropper { send, thread })
        });
        // Without a worker, or if it stopped, drop it here.
        if let Some(worker) = worker {
            let _ = worker.send.send(Box::new(what));
        }
    }
}

impl Drop for Retired {
    fn drop(&mut self) {
        // Let the queue drain before the process tears down the driver.
        if let Some(Some(Dropper { send, thread })) = self.0.take() {
            drop(send);
            let _ = thread.join();
        }
    }
}

impl Moonglow {
    /// What of the window's own work is under way, to be taken at a later
    /// frame, in a few words (`None`: nothing): a job, a look at the
    /// module's files or the scripts it read to compile, blueprints read
    /// again whose palettes are to be looked at, a burst of changes outside
    /// being heard (a save's own), a gallery's pictures to
    /// make or being read, an area's first reading, the lit check, the
    /// module's references being read, an update check. The frames go on
    /// meanwhile; a test waits for it before it looks (on a busy machine
    /// it takes more frames than on an idle one).
    pub fn under_way(&self) -> Option<&'static str> {
        if self.busy() {
            return Some("a job");
        }
        if let Some(what) = self.outside_under_way() {
            return Some(what);
        }
        if self.thumbnails.waiting() > 0 {
            return Some("pictures to make");
        }
        if self.plugins.panels_under_way() {
            return Some("a plugin's panel being drawn");
        }
        if self.previews.under_way() {
            return Some("material previews being prepared");
        }
        if self.plugins.layers.under_way() || self.area_views.values().any(|v| v.layers.loading()) {
            return Some("a plugin's layer being run or loaded");
        }
        if self.thumbnails.reading() > 0 {
            return Some("pictures being read");
        }
        if self.decodes.busy() {
            return Some("a picture being decoded");
        }
        if self.wide_props_waiting {
            return Some("the wide layout's Properties waiting for the pointer");
        }
        if self.area_views.values().any(crate::area_view::AreaView::reading) {
            return Some("an area being read");
        }
        if self.lit_check.checking() {
            return Some("the lit check");
        }
        if self.references.reading() {
            return Some("the references being read");
        }
        if self.gallery_textures.reading() {
            return Some("an appearance's textures being read");
        }
        if self.nwsync_content.running() {
            return Some("NWSync content being looked at or downloaded");
        }
        if self.updates.checking() {
            return Some("an update check");
        }
        if self.tables.iter().any(crate::table_view::TableDoc::walking) {
            return Some("a table's description's folder being read");
        }
        if self.tables.iter().any(crate::table_view::TableDoc::looking) {
            return Some("a table's row's references being found");
        }
        let mut talk =
            std::iter::once(&self.talk_view).chain(self.game_talk.as_ref().map(|g| &g.view));
        if talk.any(crate::talk_view::TalkView::under_way) {
            return Some("a talk table being looked through, or a line's references found");
        }
        if self.script_nav.checking() {
            return Some("a script being checked");
        }
        if self.script_tools.reading_symbols() {
            return Some("a script's symbols being read");
        }
        // (Textures and the game's programs read and made apart for a
        // picture: it is drawn again with them, and may ask for more. A
        // test's `settle` went on before Largest textures' textures were
        // all read again, under load.)
        if self.viewport.as_ref().is_some_and(|vp| vp.renderer.still_finishing() > 0) {
            return Some("textures being read or programs made for a picture");
        }
        None
    }

    /// Starts `work` on a thread of its own, on the open module as it is
    /// now; when it is done, `finish` gets what it made, on the interface's
    /// thread. Nothing starts without an open module, or while another job
    /// runs (the log says so).
    pub(crate) fn start_job<T: Send + 'static>(
        &mut self,
        title: impl Into<String>,
        work: impl FnOnce(&Context) -> T + Send + 'static,
        finish: impl FnOnce(&mut Moonglow, T) + 'static,
    ) {
        self.start_job_on(title.into(), true, false, true, work, finish);
    }

    /// [`start_job`](Self::start_job) for work that needs no module (a
    /// hak's, open on its own): without one open, the job's is empty.
    pub(crate) fn start_job_anywhere<T: Send + 'static>(
        &mut self,
        title: impl Into<String>,
        work: impl FnOnce(&Context) -> T + Send + 'static,
        finish: impl FnOnce(&mut Moonglow, T) + 'static,
    ) {
        self.start_job_on(title.into(), false, false, true, work, finish);
    }

    /// [`start_job_anywhere`](Self::start_job_anywhere) for work that
    /// changes what the window has to follow (a file it has open, written
    /// anew): `finish` is called when the job was called off too, and
    /// what the work made says whether it stopped. A Cancel that comes
    /// when the work is past its last look at it (the file being flushed
    /// to the disk and moved into place) left the file written and the
    /// window not knowing: the log said "canceled".
    pub(crate) fn start_job_to_its_end<T: Send + 'static>(
        &mut self,
        title: impl Into<String>,
        work: impl FnOnce(&Context) -> T + Send + 'static,
        finish: impl FnOnce(&mut Moonglow, T) + 'static,
    ) {
        self.start_job_on(title.into(), false, true, true, work, finish);
    }

    /// [`start_job_to_its_end`](Self::start_job_to_its_end) for work that
    /// reads neither the module nor the game data (a hak written out):
    /// given neither, the module's layer of the game data is not made
    /// again for it. Made again, it forgot every list made from the game
    /// data, and a hak's Save with a large module and its editors open
    /// took frames of 9 to 18 ms.
    pub(crate) fn start_job_apart<T: Send + 'static>(
        &mut self,
        title: impl Into<String>,
        work: impl FnOnce(&Context) -> T + Send + 'static,
        finish: impl FnOnce(&mut Moonglow, T) + 'static,
    ) {
        self.start_job_on(title.into(), false, true, false, work, finish);
    }

    /// [`start_job_to_its_end`](Self::start_job_to_its_end) for work on
    /// the open module (Add Haks' copy, which the module is then told of):
    /// let go, as [`start_job`](Self::start_job)'s is, where the module is
    /// closed or another opened before it ends.
    pub(crate) fn start_module_job_to_its_end<T: Send + 'static>(
        &mut self,
        title: impl Into<String>,
        work: impl FnOnce(&Context) -> T + Send + 'static,
        finish: impl FnOnce(&mut Moonglow, T) + 'static,
    ) {
        self.start_job_on(title.into(), true, true, true, work, finish);
    }

    fn start_job_on<T: Send + 'static>(
        &mut self,
        title: String,
        needs_module: bool,
        to_its_end: bool,
        reads_game: bool,
        work: impl FnOnce(&Context) -> T + Send + 'static,
        finish: impl FnOnce(&mut Moonglow, T) + 'static,
    ) {
        if let Some(job) = &self.job {
            self.log.warn(format!("{title}: waiting for {} to finish", job.title));
            return;
        }
        // What is typed in a field and not yet set is set first: the job
        // reads the module with it. (Set later, as the job's window takes
        // the field's keyboard, it was a step of its own that the job's
        // write, made from the module before it, then replaced: the typing
        // was lost.)
        if needs_module {
            self.set_held_text();
        }
        // The module's layer of the game data as the module is now (which
        // changes the game data: before the job shares it).
        if reads_game {
            self.refresh_module_layer();
        }
        // (A job that needs no module is given none: a hak's save copied
        // the whole module open beside it, unread.)
        let ws = self.ws.as_mut().filter(|_| needs_module);
        let module = match ws.map(|ws| ws.snapshot()) {
            Some(Ok(m)) => m,
            Some(Err(e)) => {
                self.log.error(format!("{title}: {e}"));
                return;
            }
            None if needs_module => {
                self.log.error(format!("{title} needs an open module"));
                return;
            }
            None => Module::new(),
        };
        crate::trace::note(format!("job starts: {title}"));
        let progress = Arc::new(Progress::default());
        let game = self.game.as_ref().filter(|_| reads_game).cloned();
        let (nwsync, haks) = if needs_module {
            let nwsync = self.plugin_nwsync();
            let haks = self.plugin_haks(nwsync.as_ref());
            (nwsync, haks)
        } else {
            (None, None)
        };
        let statuses = self.plugins.statuses.clone();
        let context = Context {
            module,
            game,
            load_order: self.load_order,
            progress: progress.clone(),
            nwsync,
            haks,
            statuses,
        };
        // (The context, and its share of the game data, is dropped when
        // the work returns: before `finish` may change the game data.)
        let thread =
            std::thread::Builder::new().name("moonglow job".into()).spawn(move || -> Made {
                crate::text::set_game_codepage(context.game.as_deref().map(|g| g.codepage()));
                Box::new(work(&context))
            });
        let thread = match thread {
            Ok(t) => t,
            Err(e) => {
                self.log.error(format!("{title}: could not start: {e}"));
                return;
            }
        };
        self.job = Some(Job {
            title,
            plugin: None,
            progress,
            thread,
            finish: Box::new(move |app, made| {
                if let Ok(made) = made.downcast::<T>() {
                    finish(app, *made);
                }
            }),
            to_its_end,
            started: Instant::now(),
            module_of: needs_module.then_some(self.modules_opened),
        });
        if !self.background_jobs {
            self.finish_job();
        }
    }

    /// The job under way as the Status Bar shows it; while none runs, a
    /// Sync of NWSync content under way (no job, as it lets the window be
    /// worked in: [`crate::nwsync_content_view`]).
    pub(crate) fn job_shown(&self) -> Option<JobShown> {
        let Some(job) = self.job.as_ref() else {
            // (Test Module's local server, under way.)
            // (Its stop in the tip: Build › Stop Test Server.)
            let local = self.local_run.as_ref().map(|(_, status)| JobShown {
                title: "Test Module".into(),
                steps: None,
                note: format!("{status}\nBuild › Stop Test Server stops it"),
            });
            return self.nwsync_content.shown().or(local);
        };
        let p = &job.progress;
        let (done, total) = (p.done.load(Ordering::Relaxed), p.total.load(Ordering::Relaxed));
        let steps = (total > 0).then_some((done.min(total), total));
        Some(JobShown { title: job.title.clone(), steps, note: p.note() })
    }

    /// Starts `work` as a job titled `title` on a thread of its own, run in
    /// the background whatever [`Moonglow::background_jobs`] says (a test
    /// holds it there with a channel of its own, says how far it is with
    /// [`Progress::step`], and lets it end, fail by a panic or be called
    /// off); done, the log says "`title`: done". For the window's tests
    /// and pictures of a job under way, a job's timing being the machine's.
    #[doc(hidden)]
    pub fn start_job_for_tests(
        &mut self,
        title: &str,
        work: impl FnOnce(&Progress) + Send + 'static,
    ) {
        let was = std::mem::replace(&mut self.background_jobs, true);
        let done = format!("{title}: done");
        self.start_job_anywhere(
            title,
            move |cx| work(&cx.progress),
            move |app, ()| app.log.info(done),
        );
        self.background_jobs = was;
    }

    /// Each frame: hands a finished job's work over; else asks to be drawn
    /// again soon.
    pub(crate) fn poll_job(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        if job.thread.is_finished() {
            self.finish_job();
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    /// Waits for the job's thread and hands its work over (or says that it
    /// was called off, or failed).
    fn finish_job(&mut self) {
        let Some(job) = self.job.take() else { return };
        crate::trace::note(format!("job ends: {} ({:.0?})", job.title, job.started.elapsed()));
        match job.thread.join() {
            // (Its module closed, or another opened, while it ran: what it
            // found is the other module's.)
            Ok(_) if job.module_of.is_some_and(|m| m != self.modules_opened) => {
                self.log.info(format!("{}: {MODULE_GONE}", job.title));
            }
            Ok(_) if job.progress.cancelled() && !job.to_its_end => {
                self.log.info(format!("{}: canceled", job.title));
            }
            Ok(made) => {
                (job.finish)(self, made);
                // (A tileset of the module's its write changed: redrawn.)
                self.follow_module_sets();
            }
            Err(panic) => {
                self.log.error(format!("{} failed: {}", job.title, panic_text(&panic)));
            }
        }
    }
}

impl Moonglow {
    /// Sets what is typed in a field and not yet set (`Moonglow::held_text`)
    /// now, as leaving the field would: its command applied (a Properties
    /// window's noted for its Cancel), or its action queued.
    pub(crate) fn set_held_text(&mut self) {
        let Some(held) = self.held_text.take() else { return };
        if let Some(command) = held.command {
            if let Some(w) = &held.window {
                let noted = crate::blueprint::but_for(&command, &w.kept);
                crate::blueprint::note_command(self, &w.tab, &w.targets, &noted);
            }
            match held.typed {
                true => crate::talk_typed::apply(self, command),
                false => {
                    if let Err(e) = self.apply(command)
                        && !std::mem::take(&mut self.claims.held)
                    {
                        self.log.error(e.to_string());
                    }
                }
            }
        } else if let Some(action) = held.action {
            self.actions.push(action);
        }
        self.buffers.remove(&held.id);
    }
}

/// What the log says of a job whose module was closed, or another opened,
/// while it ran.
pub(crate) const MODULE_GONE: &str =
    "its module was closed before it was done, and what it found was let go";

impl Moonglow {
    /// The module is being closed, or another opened: a job on it is
    /// called off (its thread stops at its next look), and whatever it
    /// still hands over is let go ([`Job`]'s `module_of`). The window's
    /// job dialog is modal, so this is what a path round it meets (a file
    /// handed to the running window, a plugin, a test).
    pub(crate) fn let_go_of_module_job(&mut self) {
        self.modules_opened += 1;
        if let Some(job) = self.job.as_ref().filter(|j| j.module_of.is_some()) {
            job.progress.cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// The running job's window: its name, how far it is, and Cancel. Nothing
/// else takes input while it shows. A plugin's is headed by its command's
/// title, and leaves the window behind it undimmed.
pub(crate) fn window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(job) = &app.job else { return };
    let (title, progress, started) = (job.title.clone(), job.progress.clone(), job.started);
    let plugin = job.plugin.clone();
    let command = crate::project_commands::running(app);
    let mut modal = crate::widgets::modal_window(ctx, egui::Id::unique("job"));
    if plugin.is_some() {
        modal = modal.backdrop_color(egui::Color32::TRANSPARENT);
    }
    let heading = plugin.as_ref().map_or(title.as_str(), |(heading, _)| heading.as_str());
    let shown = modal.show(ctx, |ui| {
        let (asked, pressed, named) = crate::widgets::modal_titled_foot(ui, heading, |ui| {
            job_body(app, ui, &progress, started, command)
        });
        if let Some((_, name)) = &plugin {
            named.on_hover_text(format!("From the plugin {name}"));
        }
        (asked, pressed)
    });
    let (asked, pressed) = shown.inner;
    match asked {
        Some(question) => crate::plugins::question_answer(app, &question, &pressed),
        // (Cancel, or Escape: the job is asked to stop, and comes to an end.)
        None if pressed.cancelled() => progress.cancel.store(true, Ordering::Relaxed),
        None => {}
    }
}

/// The job window's body under its title row: a plugin's question, a
/// project command's output, the progress; its footer (the question's
/// buttons, or Cancel) and the question it shows, if one.
fn job_body(
    app: &mut Moonglow,
    ui: &mut egui::Ui,
    progress: &std::sync::Arc<Progress>,
    started: std::time::Instant,
    command: bool,
) -> (Option<mg_plugin::Question>, crate::widgets::Foot) {
    ui.set_width(ui.available_width().min(if command { 640.0 } else { 320.0 }));
    // A plugin waiting on the user shows its question here.
    if let Some((foot, question)) = crate::plugins::question_ui(app, ui) {
        return (Some(question), foot);
    }
    // A project's command, its output as it comes (and its input).
    if command {
        crate::project_commands::job_ui(app, ui);
    }
    let (done, total) =
        (progress.done.load(Ordering::Relaxed), progress.total.load(Ordering::Relaxed));
    if total > 0 {
        // The bar, and its words ("40 of 312") under it in the body's text
        // (M4's U27): egui draws a bar's own words in the selection's
        // light text over both its fill and its track, which in the light
        // theme left them half unreadable over the light track.
        ui.add(egui::ProgressBar::new(done as f32 / total as f32));
        ui.label(progress_words(done, total));
    } else {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("{} s", started.elapsed().as_secs()));
        });
    }
    let note = progress.note();
    if !note.is_empty() {
        ui.label(note);
    }
    if progress.cancelled() {
        ui.weak("Canceling…");
    }
    (None, crate::widgets::Foot::new().cancel())
}

/// A job's progress in words, under its bar.
fn progress_words(done: usize, total: usize) -> String {
    format!("{done} of {total}")
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use mg_module::ModuleLocation;

    use super::*;
    use crate::Level;

    #[test]
    fn one_worker_drops_the_old_models_and_finishes_with_the_window() {
        struct Model(u32, mpsc::Sender<(u32, std::thread::ThreadId)>);
        impl Drop for Model {
            fn drop(&mut self) {
                self.1.send((self.0, std::thread::current().id())).unwrap();
            }
        }
        let (report, read) = mpsc::channel();
        let retired = Retired::default();
        assert!(retired.0.get().is_none());
        for n in 0..64 {
            retired.let_go(Model(n, report.clone()));
        }
        let id = retired.0.get().unwrap().as_ref().unwrap().thread.thread().id();
        assert_ne!(id, std::thread::current().id());
        drop(report);
        drop(retired);
        for n in 0..64 {
            assert_eq!(read.try_recv(), Ok((n, id)));
        }
        assert_eq!(read.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }

    /// A wait worked out from the time is one only while some is left: an
    /// overdue, odd or endless one asks for no frame, and nothing panics.
    #[test]
    fn a_wait_from_the_time_is_none_when_over_odd_or_endless() {
        assert_eq!(wait(0.25), Some(Duration::from_millis(250)));
        assert_eq!(wait(f64::MIN_POSITIVE), Some(Duration::ZERO), "too short to count");
        for odd in [0.0, -0.0, -0.1, -1e300, f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
        {
            assert_eq!(wait(odd), None, "{odd}");
        }
        assert_eq!(wait(1e30), None, "longer than a Duration holds");
        // (And asked of a window: no frame asked for, no panic.)
        let ctx = egui::Context::default();
        for secs in [-0.5, f64::NAN, f64::INFINITY, 1e30, 0.1] {
            repaint_in(&ctx, secs);
        }
    }

    /// An application with a small module open, its jobs in the background.
    fn app(name: &str) -> Moonglow {
        let dir = mg_testkit::scratch_dir(name);
        let mut m = Module::new();
        let key = mg_resman::ResKey::parse("hello", mg_core::ResType::NSS).unwrap();
        m.set(key, b"void main() {}".to_vec());
        m.save_as(&ModuleLocation::Archive(dir.join("m.mod"))).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.open_module(&dir.join("m.mod"));
        app.background_jobs = true;
        app
    }

    /// Frames until the job is over (or a test has hung).
    fn until_done(app: &mut Moonglow) {
        let ctx = egui::Context::default();
        let started = Instant::now();
        while app.busy() {
            app.poll_job(&ctx);
            std::thread::sleep(Duration::from_millis(5));
            assert!(started.elapsed() < Duration::from_secs(20), "the job never ended");
        }
    }

    fn logged(app: &Moonglow, level: Level, what: &str) -> bool {
        app.log.entries.iter().any(|(l, m)| *l == level && m.contains(what))
    }

    /// A module dropped on the window (or opened by a menu's own keys)
    /// while a job ran was opened over it, and the job's work was then
    /// handed to that module; the window's close button quit under it
    /// (the review of November 2026, S5 and D7).
    #[test]
    fn nothing_replaces_the_module_or_closes_the_window_under_a_job() {
        let mut app = app("ui-job-holds");
        let other = mg_testkit::scratch_dir("ui-job-holds-other").join("other.mod");
        Module::new().save_as(&ModuleLocation::Archive(other.clone())).unwrap();
        let was = app.ws.as_ref().unwrap().module.location.clone();
        let (go, wait) = mpsc::channel::<()>();
        app.start_job("Count", move |_| _ = wait.recv(), |app, ()| app.log.info("counted"));
        assert!(app.busy());
        app.take_dropped(vec![other.clone()]);
        app.actions.push(crate::Action::OpenModule(other));
        app.actions.push(crate::Action::Close);
        app.actions.push(crate::Action::CloseWindow);
        app.actions.push(crate::Action::Quit);
        app.run_actions();
        assert_eq!(app.ws.as_ref().unwrap().module.location, was, "the module stays");
        assert!(!app.quit_requested && app.confirm_discard.is_none());
        assert!(logged(&app, Level::Warning, "Count is still running"));
        go.send(()).unwrap();
        until_done(&mut app);
        assert!(logged(&app, Level::Info, "counted"));
        // Over: they run again.
        app.actions.push(crate::Action::Close);
        app.run_actions();
        assert!(app.ws.is_none());
    }

    /// A job apart (a hak's save) is given neither the module nor the game
    /// data, and the module's layer is not made again for it: the lists
    /// made from the game data are kept. A job that uses the game data
    /// refreshes it only when the module's resources changed.
    #[test]
    fn a_job_apart_leaves_the_game_data_as_it_is() {
        let mut app = app("ui-job-apart");
        // A module with its palettes, so saving a script need not build them.
        let empty = mg_gff::Gff::new(*b"ITP ").to_bytes().unwrap();
        for kind in mg_module::palette::BlueprintKind::ALL {
            app.ws.as_mut().unwrap().module.set(kind.custom_key(), empty.clone());
        }
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        app.game = Some(Arc::new(game));
        app.refresh_module_layer();
        let generation = |app: &Moonglow| app.game.as_ref().unwrap().generation();
        let before = generation(&app);
        app.start_job_apart(
            "Save Hak",
            |job| (job.game.is_none(), job.module.is_empty()),
            |app, (no_game, no_module)| {
                assert!(no_game && no_module, "given nothing");
                app.log.info("written");
            },
        );
        until_done(&mut app);
        assert!(logged(&app, Level::Info, "written"));
        assert_eq!(generation(&app), before, "the game data as it was");
        let find = |app: &mut Moonglow| {
            app.start_job_anywhere("Find", |job| job.game.is_some(), |_, game| assert!(game));
            until_done(app);
        };
        let order = app.load_orders();
        find(&mut app);
        assert_eq!(generation(&app), before, "no changes");
        assert_eq!(app.load_orders(), order, "keep previews on an unchanged layer");

        let key = mg_resman::ResKey::parse("hello", mg_core::ResType::NSS).unwrap();
        let ws = app.ws.as_mut().unwrap();
        let revision = ws.revision();
        ws.module.set(key, b"// changed".to_vec());
        find(&mut app);
        assert_ne!(generation(&app), before);
        assert_ne!(app.load_orders(), order);
        assert_eq!(app.game.as_ref().unwrap().resman.get(&key).unwrap().as_ref(), b"// changed");
        let order = app.load_orders();
        assert!(app.save(None));
        assert_eq!(app.ws.as_ref().unwrap().revision(), revision, "no palette changed");
        assert_eq!(app.load_orders(), order);
    }

    #[test]
    fn a_job_works_on_its_own_thread_and_hands_over_on_the_interface_s() {
        let mut app = app("ui-job");
        let (go, wait) = mpsc::channel::<()>();
        let here = std::thread::current().id();
        app.start_job(
            "Count",
            move |job| {
                job.progress.step(1, 2);
                job.progress.say("counting");
                wait.recv().ok();
                (std::thread::current().id(), job.module.len())
            },
            move |app, (thread, resources)| {
                assert_ne!(thread, here, "the work ran elsewhere");
                assert_eq!(std::thread::current().id(), here, "the hand-over runs here");
                app.log.info(format!("counted {resources}"));
            },
        );
        // Under way: the window draws, and nothing else starts.
        let ctx = egui::Context::default();
        app.poll_job(&ctx);
        assert!(app.busy() && !logged(&app, Level::Info, "counted"));
        app.start_job("Another", |_| (), |app, ()| app.log.info("another ran"));
        assert!(logged(&app, Level::Warning, "Another: waiting for Count to finish"));
        let progress = app.job.as_ref().unwrap().progress.clone();
        while progress.note() != "counting" {
            std::thread::yield_now();
        }
        assert_eq!(progress.done.load(Ordering::Relaxed), 1);
        go.send(()).unwrap();
        until_done(&mut app);
        assert!(logged(&app, Level::Info, "counted 1"), "{:?}", app.log.entries);
        assert!(!logged(&app, Level::Info, "another ran"));
    }

    /// A job on the module whose module is closed (or another opened)
    /// before it is done is called off, and what it hands over is let go,
    /// not given to the module open then (M4's U28 review: a search's
    /// strings landed in the next module's Search Results); one that needs
    /// no module is left to end.
    #[test]
    fn a_job_whose_module_is_closed_hands_nothing_over() {
        for (module, closed) in [(true, true), (true, false), (false, true)] {
            let mut app = app(&format!("ui-job-closed-{module}-{closed}"));
            let (go, wait) = mpsc::channel::<()>();
            let work = move |_: &Context| {
                wait.recv().ok();
            };
            let finish = |app: &mut Moonglow, ()| app.log.info("handed over");
            match module {
                true => app.start_job("Find", work, finish),
                false => app.start_job_anywhere("Find", work, finish),
            }
            let progress = app.job.as_ref().unwrap().progress.clone();
            if closed {
                app.close();
            }
            go.send(()).unwrap();
            until_done(&mut app);
            let handed = logged(&app, Level::Info, "handed over");
            let gone = logged(&app, Level::Info, &format!("Find: {MODULE_GONE}"));
            assert_eq!(handed, !(module && closed), "{module} {closed}: {:?}", app.log.entries);
            assert_eq!(gone, module && closed, "{module} {closed}");
            assert_eq!(progress.cancelled(), module && closed, "called off where let go");
        }
    }

    /// A job that needs no module (a hak's save, an export) is given none,
    /// a module open or not; one that needs it, the module as it is (a
    /// hak-only job copied the whole module, unread: the last pass's
    /// item 17). Their game data is the same, the module layered in.
    #[test]
    fn a_job_that_needs_no_module_is_given_none() {
        let mut app = app("ui-job-no-module");
        let game = app.game.clone();
        for anywhere in [false, true] {
            let work = move |job: &Context| (job.module.len(), job.game.is_some());
            let finish = |app: &mut Moonglow, (n, game): (usize, bool)| {
                app.log.info(format!("resources {n}, game {game}"));
            };
            match anywhere {
                false => app.start_job("Count", work, finish),
                true => app.start_job_anywhere("Count", work, finish),
            }
            until_done(&mut app);
            let n = if anywhere { 0 } else { 1 };
            let said = format!("resources {n}, game {}", game.is_some());
            assert!(logged(&app, Level::Info, &said), "{:?}", app.log.entries);
        }
    }

    /// A job that changes what the window follows hands its work over
    /// when it was called off too: a Cancel that came after the work's
    /// last look at it left a hak written and the editor not knowing.
    #[test]
    fn a_job_to_its_end_hands_over_when_called_off() {
        let mut app = app("ui-job-to-its-end");
        let (go, wait) = mpsc::channel::<()>();
        let (looked, look) = mpsc::channel::<()>();
        app.start_job_to_its_end(
            "Write",
            move |job| {
                // (Its last look at Cancel, then the rest of its work.)
                let stopped = job.progress.cancelled();
                looked.send(()).ok();
                wait.recv().ok();
                stopped
            },
            |app, stopped| app.log.info(format!("handed over, stopped: {stopped}")),
        );
        let progress = app.job.as_ref().unwrap().progress.clone();
        // (Called off once the work has looked: a pause of 50 ms had the
        // thread, on a busy machine, not started by then.)
        look.recv_timeout(Duration::from_secs(20)).expect("the work never looked at Cancel");
        progress.cancel.store(true, Ordering::Relaxed);
        go.send(()).unwrap();
        until_done(&mut app);
        assert!(logged(&app, Level::Info, "handed over, stopped: false"), "{:?}", app.log.entries);
        assert!(!logged(&app, Level::Info, "Write: canceled"));
    }

    #[test]
    fn a_job_called_off_hands_nothing_over() {
        let mut app = app("ui-job-cancel");
        let (go, wait) = mpsc::channel::<()>();
        app.start_job(
            "Slow",
            move |job| {
                wait.recv().ok();
                job.progress.cancelled()
            },
            |app, _| app.log.info("handed over"),
        );
        app.job.as_ref().unwrap().progress.cancel.store(true, Ordering::Relaxed);
        go.send(()).unwrap();
        until_done(&mut app);
        assert!(logged(&app, Level::Info, "Slow: canceled"));
        assert!(!logged(&app, Level::Info, "handed over"));
    }

    #[test]
    fn a_job_that_fails_says_so_and_the_application_goes_on() {
        let mut app = app("ui-job-panic");
        app.start_job(
            "Broken",
            |_| -> u8 { panic!("no such thing") },
            |app, _| app.log.info("handed over"),
        );
        until_done(&mut app);
        assert!(logged(&app, Level::Error, "Broken failed: no such thing"));
        // The next one runs; the game data (none here) and module are whole.
        app.start_job("Next", |job| job.module.len(), |app, n| app.log.info(format!("next {n}")));
        until_done(&mut app);
        assert!(logged(&app, Level::Info, "next 1"));
    }

    #[test]
    fn a_job_reads_the_module_as_it_was_and_its_edits_are_one_command() {
        let mut app = app("ui-job-edits");
        let key = mg_resman::ResKey::parse("hello", mg_core::ResType::NSS).unwrap();
        // An unsaved change is in what the job reads.
        let edit = mg_edit::Edit::SetResource { key, data: Some(b"// changed".to_vec()) };
        app.apply(mg_edit::Command::new("edit", vec![edit])).unwrap();
        app.start_job(
            "Shout",
            move |job| {
                let text = job.module.get(&key).unwrap().to_ascii_uppercase();
                vec![mg_edit::Edit::SetResource { key, data: Some(text) }]
            },
            |app, edits| app.apply(mg_edit::Command::new("Shout", edits)).unwrap(),
        );
        until_done(&mut app);
        let ws = app.ws.as_mut().unwrap();
        assert_eq!(ws.module.get(&key), Some(&b"// CHANGED"[..]));
        assert_eq!(ws.can_undo(), Some("Shout"));
        ws.undo().unwrap();
        assert_eq!(ws.module.get(&key), Some(&b"// changed"[..]));
    }

    /// In the window: the job's name and Cancel, and nothing else takes
    /// input until it is over.
    #[test]
    fn the_window_shows_the_job_and_takes_nothing_else() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let mut app = app("ui-job-window");
        let key = mg_resman::ResKey::parse("hello", mg_core::ResType::NSS).unwrap();
        let edit = mg_edit::Edit::SetResource { key, data: Some(b"// changed".to_vec()) };
        app.apply(mg_edit::Command::new("edit", vec![edit])).unwrap();
        let (go, wait) = mpsc::channel::<()>();
        app.start_job(
            "Count Resources",
            move |job| {
                job.progress.step(3, 12);
                job.progress.say("hello.nss");
                wait.recv().ok();
                job.module.len()
            },
            |app, n| app.log.info(format!("counted {n}")),
        );
        let mut h = Harness::new_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        let progress = h.state().job.as_ref().unwrap().progress.clone();
        while progress.note().is_empty() {
            std::thread::yield_now();
        }
        h.run_steps(2);
        h.get_by_label("Count Resources");
        h.get_by_label("hello.nss");
        h.get_by_label("3 of 12");
        // Undo's key does nothing now.
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("edit"));
        // Cancel: it says so until the work stops, then nothing is handed over.
        h.get_all_by_label("Cancel").last().unwrap().click();
        h.run_steps(2);
        h.get_by_label("Canceling…");
        go.send(()).unwrap();
        let started = Instant::now();
        while h.state().busy() {
            h.run_steps(1);
            std::thread::sleep(Duration::from_millis(5));
            assert!(started.elapsed() < Duration::from_secs(20), "the job never ended");
        }
        h.run_steps(2);
        assert!(h.query_by_label("Count Resources").is_none(), "the window is gone");
        assert!(logged(h.state(), Level::Info, "Count Resources: canceled"));
        assert!(!logged(h.state(), Level::Info, "counted"));
        // And the keys work again.
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), None);
    }

    #[test]
    fn without_a_window_to_keep_alive_a_job_is_done_when_it_starts() {
        let mut app = app("ui-job-inline");
        app.background_jobs = false;
        app.start_job(
            "Count",
            |job| job.module.len(),
            |app, n| app.log.info(format!("counted {n}")),
        );
        assert!(!app.busy() && logged(&app, Level::Info, "counted 1"));
        // No module: no job.
        app.close();
        app.start_job("Count", |job| job.module.len(), |app, n| app.log.info(format!("{n}")));
        assert!(!app.busy() && logged(&app, Level::Error, "Count needs an open module"));
    }
}
