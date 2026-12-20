//! File › Project: the commands a project names in its `moonglow.toml`
//! (`[commands]`), such as a team's update and submit scripts (The
//! Domains of Dread's builder proposal, C8), run from the window in place
//! of "close Moonglow, run the script".
//!
//! A command runs when chosen, and one the project names `[commands]
//! on_open` when its module has opened ([`on_open_frame`]: after the
//! plugins' `module-opened` jobs, asked about as any other). Before it
//! runs, the module is saved (asked as on closing, and about others'
//! areas as any save is) and its files let go: the look at the project's
//! files changed outside stops, and the module's haks are closed, so that
//! a checkout may write over any of them (Windows refuses to replace a
//! file another program has open); a command that writes none of the
//! module's files (`writes = false`, a submit) keeps them open, and the
//! open areas aren't drawn again after. The command runs in the project's
//! folder, by the system's shell (`sh -c` on Linux and macOS, `cmd /S /C` on
//! Windows), its output in the log as it comes, and its exit code said;
//! Cancel stops the shell and what it started (its process group, or
//! tree of processes on Windows). Then the haks are opened again and the
//! project's files read again, as for any change made outside Moonglow:
//! what the command changed is in the module, and the claims table and
//! the project file are read anew.
//!
//! A command is in File › Project, Quick Open and Options ›
//! Keyboard (the keys it asks for, `key`, until the builder chooses
//! others), and runs the same way from each.
//!
//! A command named by a file that came with a checkout is a program the
//! builder did not choose: the first time it is run, and whenever its
//! text changes, the builder is shown it and asked to allow it, as a
//! plugin's reach is asked for. What was allowed is kept in Moonglow's
//! own settings (`allowed_commands`), by the project's canonical path,
//! the command's name and its exact text: never in the project's files,
//! which a repository could carry (a `[allowed_commands]` found there is
//! said and not read).

use mg_uikit::Controls as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use mg_module::project_file::{ProjectCommand, ProjectFile};

/// A project's folder as its allowed commands are kept: its canonical
/// path (the same folder reached another way is the same project).
fn project_key(root: &Path) -> String {
    std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).display().to_string()
}

/// The name a command is allowed by to run as its module opens
/// (`[commands] on_open`), apart from the menu's: a command allowed from
/// the menu does not run by itself because a checkout later names it in
/// `on_open`. (A command's own name is letters, digits, `_` and `-`.)
fn on_open_key(name: &str) -> String {
    format!("on_open:{name}")
}

/// Whether the builder allowed a project's command, as it reads now.
fn allowed(app: &Moonglow, root: &Path, name: &str, run: &str) -> bool {
    let project = project_key(root);
    (app.settings.allowed_commands.iter()).any(|(p, n, t)| *p == project && n == name && t == run)
}

use egui::Ui;

use crate::Moonglow;

/// A command's output as it comes, from its threads to the window's:
/// each line, and whether it came on standard error; and the line each
/// has begun and not ended yet (a question, "Password: ").
#[derive(Debug, Default)]
struct Incoming {
    lines: Vec<(Said, String)>,
    partial: [Vec<u8>; 2],
}

impl Incoming {
    /// The lines begun, as text.
    fn begun(&self) -> [String; 2] {
        self.partial.each_ref().map(|p| line_text(p))
    }

    /// The lines begun ended (an answer to them typed, as a terminal
    /// ends the line when Enter is pressed).
    fn end_lines(&mut self) {
        for (said, p) in [Said::Out, Said::Error].into_iter().zip(&mut self.partial) {
            if !p.is_empty() {
                self.lines.push((said, line_text(&std::mem::take(p))));
            }
        }
    }
}

type Output = Arc<Mutex<Incoming>>;

/// The most lines of a command's output its window keeps (the log has
/// them all).
const KEPT: usize = 20_000;

/// The project's commands' state.
#[derive(Debug, Default)]
pub(crate) struct CommandsState {
    /// The command asked about (Allow and Run).
    pub(crate) ask: Option<Ask>,
    /// The running command's output not yet in the log.
    output: Output,
    /// The last command run: its output whole, for its window.
    last: Option<Last>,
    /// The running command's input, where it reads what is typed.
    input: Option<Input>,
    /// Whether a command is running (the job's window shows its output),
    /// whether the project's files were let go for it (a project's
    /// command; not an upload), and the module's haks.
    running: bool,
    let_go: bool,
    released: bool,
    /// The Command Output window is open.
    pub(crate) show: bool,
    /// Lines in the command's window not yet in the log (taken as an
    /// answer was typed).
    unlogged: Vec<(Said, String)>,
    /// The project's `[commands] on_open`, to run once the module that
    /// was opened with it has finished opening.
    pub(crate) on_open: Option<String>,
    /// A command with `view_picture` waiting for the area view to be
    /// drawn whole ([`view_wait_frame`]).
    view_wait: Option<ViewWait>,
}

/// A command waiting for the area view's picture: its name, since when,
/// whether the wait was given up (it runs without the picture), and
/// whether it was asked to run (once).
#[derive(Debug)]
struct ViewWait {
    name: String,
    since: std::time::Instant,
    given_up: bool,
    asked: bool,
}

/// How long a command with `view_picture` waits for the area view to be
/// drawn whole (its models and textures read) before it runs without
/// the picture.
pub(crate) const VIEW_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

/// What a line of a command's output is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Said {
    Out,
    Error,
    /// What the builder typed for it (a hidden line is not kept).
    Typed,
    /// Moonglow's own: which program runs now, of several.
    Note,
}

/// The last command run, as its window shows it.
#[derive(Debug, Default)]
struct Last {
    label: String,
    lines: std::collections::VecDeque<(Said, String)>,
    /// How many of its first lines are in the log only.
    dropped: usize,
    /// How it ended; none while it runs.
    ended: Option<String>,
}

impl Last {
    fn push(&mut self, said: Said, line: String) {
        if self.lines.len() == KEPT {
            self.lines.pop_front();
            self.dropped += 1;
        }
        self.lines.push_back((said, line));
    }
}

/// A running command's input line.
#[derive(Debug)]
struct Input {
    text: String,
    hidden: bool,
    /// A line to its standard input; `None` closes it.
    send: std::sync::mpsc::Sender<Option<String>>,
    /// The field has been given the keys.
    focused: bool,
}

/// A command waiting to be allowed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ask {
    pub name: String,
    pub label: String,
    pub run: String,
    pub root: PathBuf,
    pub writes: bool,
    pub input: bool,
    /// The project's NWSync upload (`[nwsync] upload`), not one of its
    /// `[commands]`.
    pub upload: Option<UploadAsk>,
    /// Asked as the module opens (`[commands] on_open`).
    pub on_open: bool,
}

/// The project's NWSync upload, waiting to be allowed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UploadAsk {
    /// The repository it sends, and its parts, in turn.
    pub folder: PathBuf,
    pub parts: Vec<mg_module::nwsync::Part>,
    /// From the builder's own file (`.moonglow/user.toml`).
    pub own: bool,
}

/// The name a project's NWSync upload is allowed by, among its commands':
/// none of theirs is so named ([`ProjectFile`]'s names are letters,
/// digits, `_` and `-`).
pub(crate) const UPLOAD_NAME: &str = "[nwsync] upload";

/// The id a project's command's keys are kept under (Options ›
/// Keyboard): by its name, so that a team's `update` keeps its key from
/// one project to the next. (A plugin's id has no `:`.)
pub(crate) fn key_id(name: &str) -> String {
    format!("project:{name}")
}

/// The keys the open project's commands ask for (`key`), as their own
/// until the builder chooses others; and those of each, with its name in
/// Options › Keyboard.
pub(crate) fn register_keys(keymap: &mut crate::keys::Keymap, commands: &[ProjectCommand]) {
    for c in commands {
        let keys = c.key.as_deref().and_then(crate::keys::from_text).into_iter().collect();
        keymap.set_default(&key_id(&c.name), keys);
    } // (Quick Open's Ctrl+P is theirs where they have it.)
    keymap.give_way();
}

/// The open project's commands as Options › Keyboard lists them: the id
/// of each one's keys, and its name.
pub(crate) fn key_rows(app: &Moonglow) -> Vec<(String, String)> {
    let commands = commands(app).map(|(_, c)| c).unwrap_or_default();
    commands.into_iter().map(|c| (key_id(&c.name), c.label)).collect()
}

/// The project's commands, with its root, where the module open is a
/// project's (a nasher project or a module folder) that names any.
pub(crate) fn commands(app: &Moonglow) -> Option<(PathBuf, Vec<ProjectCommand>)> {
    let ws = app.ws.as_ref()?;
    let root = ws.module.location.as_ref().and_then(ProjectFile::root_of)?.to_path_buf();
    let commands = ws.module.project_file.commands.clone();
    (!commands.is_empty()).then_some((root, commands))
}

/// Runs the project's command `name` (the module was saved, or the
/// builder said not to): asks first, where it was never allowed as it
/// reads now.
pub(crate) fn run(app: &mut Moonglow, name: &str) {
    let Some((root, commands)) = commands(app) else {
        app.log.warn("The project names no commands (moonglow.toml's [commands])");
        return;
    };
    let Some(c) = commands.into_iter().find(|c| c.name == name) else {
        app.log.error(format!("The project names no command {name} (moonglow.toml's [commands])"));
        return;
    };
    let Some(text) = c.run.clone() else {
        app.log.warn(format!(
            "{}: moonglow.toml's [commands] gives it no command for this system",
            c.label
        ));
        return;
    };
    if !allowed(app, &root, &c.name, &text) {
        let (writes, input) = (c.lets_haks_go(), c.input);
        let ask = Ask {
            name: c.name,
            label: c.label,
            run: text,
            root,
            writes,
            input,
            upload: None,
            on_open: false,
        };
        app.project_commands.ask = Some(ask);
        return;
    }
    // (A picture of a view still being drawn would be a half-drawn one:
    // waited for, `view_wait_frame`.)
    let waited = app.project_commands.view_wait.take_if(|w| w.name == c.name && w.asked);
    let view_picture = match waited {
        Some(w) => !w.given_up,
        None if c.view_picture && view_still_drawn(app) => {
            let since = std::time::Instant::now();
            let wait = ViewWait { name: c.name, since, given_up: false, asked: false };
            app.project_commands.view_wait = Some(wait);
            return;
        }
        None => c.view_picture,
    };
    start(app, &c.label, &text, &root, (c.lets_haks_go(), c.input, view_picture));
}

impl CommandsState {
    /// The command waiting for the area view forgotten (its module
    /// closed): not run in the next one.
    pub(crate) fn forget_view_wait(&mut self) {
        self.view_wait = None;
    }
}

impl Moonglow {
    /// Whether a project's command waits for the area view to be drawn
    /// whole before it runs (`view_picture`): for the tests.
    #[doc(hidden)]
    pub fn command_waits_for_view(&self) -> bool {
        self.project_commands.view_wait.is_some()
    }
}

/// Whether the area view shown last is open and still being drawn
/// ([`crate::area_view::AreaView::being_drawn`]).
fn view_still_drawn(app: &Moonglow) -> bool {
    let view = crate::commands::shown_area(app).and_then(|a| app.area_views.get(&a));
    view.is_some_and(crate::area_view::AreaView::being_drawn)
}

/// A command waiting for the area view to be drawn whole runs once it
/// is, or once it has waited [`VIEW_WAIT`], without the picture then
/// (said in the log): never with a picture of a view half drawn.
pub(crate) fn view_wait_frame(app: &mut Moonglow, ctx: &egui::Context) {
    // (Held with no job left, one whose end was never heard, a thread
    // that stopped: the views are read again all the same.)
    if app.areas_held && !app.busy() {
        app.hold_areas_end();
    }
    let drawing = view_still_drawn(app);
    let Some(wait) = app.project_commands.view_wait.as_mut().filter(|w| !w.asked) else { return };
    if drawing && wait.since.elapsed() < VIEW_WAIT {
        crate::jobs::repaint_in(ctx, 0.25);
        return;
    }
    wait.given_up = drawing;
    wait.asked = true;
    let name = wait.name.clone();
    if drawing {
        app.log.warn(format!(
            "{name}: the area view was still being drawn after {} seconds; it runs without its \
             picture",
            VIEW_WAIT.as_secs()
        ));
    }
    app.actions.push(crate::Action::ProjectCommand(name));
}

/// The project's `[commands] on_open`, once its module has finished
/// opening: no job running (the plugins' `module-opened` ones done), no
/// event waiting, and nothing asked (the project's plugins, a command).
/// As chosen from the menu, then: the builder is asked to allow it the
/// first time, and whenever its text changes, and may refuse (the next
/// opening asks again); allowed, it runs as File › Project runs it (the
/// module saved first, where a plugin changed it). It never stops the
/// opening, which is done.
pub(crate) fn on_open_frame(app: &mut Moonglow) {
    if app.project_commands.on_open.is_none()
        || app.busy()
        || app.ws.is_none()
        || app.held_for_protected()
        || app.plugin_events_waiting()
        || !app.plugins.project_asking.is_empty()
        || !app.plugins.programs.asking.is_empty()
        || app.project_commands.ask.is_some()
    {
        return;
    }
    let Some(name) = app.project_commands.on_open.take() else { return };
    let Some((root, commands)) = commands(app) else { return };
    let Some(c) = commands.into_iter().find(|c| c.name == name) else { return };
    let Some(text) = c.run.clone() else {
        app.log.warn(format!(
            "{}: moonglow.toml's [commands] gives it no command for this system (on_open)",
            c.label
        ));
        return;
    };
    app.log.info(format!("The project runs {} as its module opens ([commands] on_open)", c.label));
    if allowed(app, &root, &c.name, &text) && allowed(app, &root, &on_open_key(&c.name), &text) {
        app.actions.push(crate::Action::ProjectCommand(c.name));
        return;
    }
    let (writes, input) = (c.lets_haks_go(), c.input);
    app.project_commands.ask = Some(Ask {
        name: c.name,
        label: c.label,
        run: text,
        root,
        writes,
        input,
        upload: None,
        on_open: true,
    });
}

/// Whether the project's NWSync upload, as it reads now, was allowed.
pub(crate) fn upload_allowed(app: &Moonglow, root: &Path, run: &str) -> bool {
    allowed(app, root, UPLOAD_NAME, run)
}

/// Allows a command as it reads (in Moonglow's settings, for this
/// project), and runs it: a project's command as it is chosen from the
/// menu, through the question about unsaved changes. The window that
/// asks to allow it doesn't stop the editor, and the module was saved
/// before it showed: run from here, a checkout ran over what was edited
/// behind the question.
fn allow_and_run(app: &mut Moonglow, ask: &Ask) {
    let project = project_key(&ask.root);
    // (One text a command: the one allowed before is forgotten.)
    let mut names = vec![ask.name.clone()];
    if ask.on_open {
        names.push(on_open_key(&ask.name));
    }
    for name in names {
        app.settings.allowed_commands.retain(|(p, n, _)| !(*p == project && *n == name));
        app.settings.allowed_commands.push((project.clone(), name, ask.run.clone()));
    }
    match &ask.upload {
        Some(u) => crate::nwsync_view::upload(app, &u.folder, &u.parts),
        None => app.actions.push(crate::Action::ProjectCommand(ask.name.clone())),
    }
}

/// The folder of the project open (a nasher project's or a module
/// folder's), where the module is one.
fn project_root(app: &Moonglow) -> Option<PathBuf> {
    let ws = app.ws.as_ref()?;
    Some(ws.module.location.as_ref().and_then(ProjectFile::root_of)?.to_path_buf())
}

/// The shell command that runs `text`, in `root`, its output read and
/// its input closed (`input`: read from Moonglow).
pub(crate) fn shell(text: &str, root: &Path, input: bool) -> Command {
    #[cfg(windows)]
    let mut c = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("cmd");
        // (As typed: cmd reads its own quotes. Given after /C alone, a
        // text that begins with a quoted program and has another quoted
        // argument lost its first and last quote, cmd's rule for /C:
        // `"C:\Program Files\Moonglow\mg.exe" tlk-alloc "my module"` ran
        // `C:\Program`. With /S, cmd takes off exactly the pair the text
        // is put in here, and reads the rest as typed. No console window.)
        c.arg("/S").arg("/C").raw_arg(format!("\"{text}\"")).creation_flags(0x0800_0000);
        c
    };
    #[cfg(not(windows))]
    let mut c = {
        use std::os::unix::process::CommandExt;
        let mut c = Command::new("sh");
        // (A process group of its own, the shell its leader: Cancel stops
        // what the script started with it.)
        c.arg("-c").arg(text).process_group(0);
        c
    };
    let stdin = if input { Stdio::piped() } else { Stdio::null() };
    c.current_dir(root).stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
    // (git asks for a password on the terminal Moonglow was started from,
    // which a command in a process group of its own can't read from: it
    // waited there until canceled. So it says it can't ask, unless the
    // builder chose otherwise; a password program, `GIT_ASKPASS` or a
    // credential helper is asked as before.)
    if std::env::var_os("GIT_TERMINAL_PROMPT").is_none() {
        c.env("GIT_TERMINAL_PROMPT", "0");
    }
    // (The command-line tools that came with this window, for a script
    // that runs them: a merge driver it names, on Windows where the
    // installer puts no mg on PATH.)
    if let Some(mg) = mg_executable() {
        c.env("MOONGLOW_MG", mg);
    }
    c
}

/// The `mg` that came with this window: beside its program in every
/// package (the AppImage's `usr/bin`, the Flatpak's `/app/bin`, the macOS
/// app's `Contents/MacOS`, the Windows install's folder), `mg.exe` on
/// Windows, as an absolute path; none where it isn't there (a build of
/// the window alone).
pub(crate) fn mg_executable() -> Option<PathBuf> {
    mg_beside(&std::env::current_exe().ok()?)
}

fn mg_beside(exe: &Path) -> Option<PathBuf> {
    let exe = std::fs::canonicalize(exe).ok()?;
    let mg = exe.with_file_name(if cfg!(windows) { "mg.exe" } else { "mg" });
    mg.is_file().then_some(mg)
}

/// A pipe's bytes as text, a line each (its line end taken off): as
/// UTF-8, a byte that isn't read as the replacement character.
fn line_text(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.trim_end_matches(['\n', '\r']).to_string()
}

/// Reads a pipe into `output` as it comes: whole lines, and the line
/// begun (a question waiting for its answer) as it stands.
fn read_pipe(pipe: Option<impl std::io::Read>, err: bool, output: &Output) {
    let Some(mut pipe) = pipe else { return };
    let mut buf = [0u8; 4096];
    let at = usize::from(err);
    let said = if err { Said::Error } else { Said::Out };
    loop {
        let n = match pipe.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        let mut o = output.lock().unwrap_or_else(|e| e.into_inner());
        o.take(at, said, &buf[..n]);
    }
    let mut o = output.lock().unwrap_or_else(|e| e.into_inner());
    let rest = std::mem::take(&mut o.partial[at]);
    if !rest.is_empty() {
        o.lines.push((said, line_text(written_last(&rest))));
    }
}

/// The most bytes a line begun and not ended is kept as, before it is
/// taken for a line (a program that writes megabytes without a line end).
const BEGUN_MOST: usize = 64 * 1024;

/// What a line shows of its bytes: what was written after its last
/// carriage return (progress written over itself, `10%\r20%\r30%`), its
/// line end apart.
fn written_last(line: &[u8]) -> &[u8] {
    let ends = |b: &u8| *b == b'\n' || *b == b'\r';
    let text = line.len() - line.iter().rev().take_while(|b| ends(b)).count();
    match line[..text].iter().rposition(|b| *b == b'\r') {
        Some(cr) => &line[cr + 1..],
        None => line,
    }
}

impl Incoming {
    /// Takes bytes read from a pipe (`at`: 0 its output, 1 its errors):
    /// its lines ended, and the line begun as it stands. Only what was
    /// just read is looked through for a line's end (the whole line begun
    /// was, after every read), what a carriage return wrote over goes
    /// (progress showed as one line growing, and only when it ended), and
    /// a line begun that grows past [`BEGUN_MOST`] is taken as a line.
    fn take(&mut self, at: usize, said: Said, read: &[u8]) {
        let begun = &mut self.partial[at];
        let mut from = begun.len();
        begun.extend_from_slice(read);
        while let Some(end) = begun[from..].iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = begun.drain(..=from + end).collect();
            self.lines.push((said, line_text(written_last(&line))));
            from = 0;
        }
        // (A carriage return at the very end may be a line end's first
        // half: kept until what follows it is read.)
        let before_last = begun.len().saturating_sub(1);
        if let Some(cr) = begun[..before_last].iter().rposition(|b| *b == b'\r') {
            begun.drain(..=cr);
        }
        if begun.len() > BEGUN_MOST {
            let line = std::mem::take(begun);
            self.lines.push((said, line_text(&line)));
        }
    }
}

/// Stops a command and what it started: on Linux and macOS its shell's
/// process group ([`shell`] makes the shell its leader), asked to end
/// (TERM: a `git` takes its lock files off) and, still there after two
/// seconds, made to (KILL); on Windows the shell's tree of processes
/// (`taskkill /T /F`). Then the shell is waited for.
pub(crate) fn stop(child: &mut Child) {
    #[cfg(unix)]
    stop_group(child.id(), &mut || {
        let _ = child.try_wait();
    });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // (Before the shell ends: the tree is found from it.)
        // (Within a time: a taskkill that hangs left Cancel waiting on it.)
        let mut kill = Command::new("taskkill");
        kill.args(["/PID", &child.id().to_string(), "/T", "/F"]).creation_flags(0x0800_0000);
        let _ = mg_core::process::output_within(&mut kill, std::time::Duration::from_secs(10));
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Whether the process group led by the shell of PID `shell` (a command's,
/// [`shell`]) still holds processes: those the command left behind after
/// its shell ended. (No new process is given a PID that a group still
/// uses, as POSIX has it, so the group is the command's while it is
/// there.) Not on Windows,
/// where a command has no group.
pub(crate) fn group_running(shell: u32) -> bool {
    #[cfg(unix)]
    {
        use rustix::process::{Pid, test_kill_process_group};
        i32::try_from(shell)
            .ok()
            .and_then(Pid::from_raw)
            .is_some_and(|g| test_kill_process_group(g).is_ok())
    }
    #[cfg(not(unix))]
    {
        let _ = shell;
        false
    }
}

/// Stops the process group led by the shell of PID `shell` ([`shell`]):
/// asked to end, then killed past 2 s; `meanwhile` is run as it waits (the
/// shell's end waited for, where it is still a child).
#[cfg(unix)]
pub(crate) fn stop_group(shell: u32, meanwhile: &mut dyn FnMut()) {
    use rustix::process::{Pid, Signal, kill_process_group, test_kill_process_group};
    use std::time::{Duration, Instant};
    if let Some(group) = i32::try_from(shell).ok().and_then(Pid::from_raw) {
        let _ = kill_process_group(group, Signal::TERM);
        let until = Instant::now() + Duration::from_secs(2);
        // (The shell is waited for meanwhile: a group is there while a
        // process of it is, its leader's end not yet waited for too.)
        while test_kill_process_group(group).is_ok() && Instant::now() < until {
            meanwhile();
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = kill_process_group(group, Signal::KILL);
    }
}

/// How a command ended.
#[derive(Debug)]
pub(crate) enum Ended {
    Exited(Option<i32>),
    Failed(String),
    Canceled,
}

impl Ended {
    pub(crate) fn succeeded(&self) -> bool {
        matches!(self, Ended::Exited(Some(0)))
    }
}

/// One program of a run: the line Moonglow says before it (which of
/// several runs now), and the command.
pub(crate) struct Step {
    pub note: Option<String>,
    pub command: Command,
}

/// Programs run in turn as a job, their output in the job's window, the
/// log and Command Output: a project's command, or an NWSync upload.
pub(crate) struct Run {
    /// The job's name, and its output's.
    pub label: String,
    pub steps: Vec<Step>,
    /// They read what is typed (`input = true`).
    pub input: bool,
    /// Where all it said is shown afterwards, for the log's line of a
    /// failure.
    pub output_at: &'static str,
    /// The project's files let go while it runs and read again after (a
    /// project's command), and the haks too (one that `writes`); none for
    /// an upload, which touches none of them.
    pub let_go: Option<bool>,
}

/// Runs a project's command as a job (the window takes nothing else
/// meanwhile), the module's files let go (its haks only where it
/// `writes`), and reads them again after.
fn start(
    app: &mut Moonglow,
    label: &str,
    text: &str,
    root: &Path,
    (writes, input, view_picture): (bool, bool, bool),
) {
    let mut command = shell(text, root, input);
    command.env("MOONGLOW_PROJECT", root);
    if let Some(code) =
        app.ws.as_ref().and_then(|ws| ws.module.project_file.user.builder_code.clone())
    {
        command.env("MOONGLOW_BUILDER", code);
    }
    // (Another job under way: said, nothing let go, and no picture.)
    let picture = if app.job.is_none() {
        app.log.info(format!("{label}: {text} (in {})", root.display()));
        view_picture.then(|| write_view_picture(app, label)).flatten()
    } else {
        None
    };
    set_view_png(&mut command, picture.as_deref());
    let run = Run {
        label: label.to_string(),
        steps: vec![Step { note: None, command }],
        input,
        output_at: "File › Project › Command Output",
        let_go: Some(writes),
    };
    run_steps(app, run, |_, _, _| {});
}

/// The widest picture of the area view a command is given
/// (`view_picture = true`), pixels: a wider view's is made smaller, its
/// shape kept.
pub(crate) const VIEW_PICTURE_WIDTH: u32 = 1920;

/// The size a view's picture of `width` by `height` pixels is written
/// at: its own, at most [`VIEW_PICTURE_WIDTH`] wide.
pub(crate) fn view_picture_size(width: u32, height: u32) -> (u32, u32) {
    if width <= VIEW_PICTURE_WIDTH {
        return (width, height);
    }
    let h = (u64::from(height) * u64::from(VIEW_PICTURE_WIDTH)).div_ceil(u64::from(width));
    (VIEW_PICTURE_WIDTH, u32::try_from(h).unwrap_or(u32::MAX).max(1))
}

/// The file a command's picture of the area view is written to: one,
/// written again for each command, in Moonglow's own scratch folder for
/// this run (private, and taken away a week after).
fn view_picture_path() -> std::io::Result<PathBuf> {
    Ok(mg_module::build::own_scratch_dir()?.join("view.png"))
}

/// Writes the picture of the area view shown last, as it was drawn, to
/// [`view_picture_path`]: its path, or None where no area view is open
/// (or none drawn), or where it failed, which is logged as a warning (the
/// command runs without it).
fn write_view_picture(app: &mut Moonglow, label: &str) -> Option<PathBuf> {
    let read = (app.viewport.as_ref())
        .zip(crate::commands::shown_area(app).and_then(|a| app.area_views.get(&a)))
        .and_then(|(vp, view)| view.read_picture(&vp.gpu));
    let written = read?.and_then(|picture| {
        let (w, h) = view_picture_size(picture.width, picture.height);
        let picture = if (w, h) == (picture.width, picture.height) {
            picture
        } else {
            mg_image::adjust::resize(&picture, w, h)
        };
        let png = mg_image::png::write_rgba(w, h, &picture.data)?;
        let path = view_picture_path().map_err(|e| e.to_string())?;
        std::fs::write(&path, png).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(path)
    });
    match written {
        Ok(path) => Some(path),
        Err(e) => {
            app.log
                .warn(format!("{label}: no picture of the area view ({e}); it runs without one"));
            None
        }
    }
}

/// Names the picture of the area view in `MOONGLOW_VIEW_PNG`, or leaves
/// it unset: never a value Moonglow's own environment had. (Unset, not
/// empty: `if defined` is then the test in `cmd`, and `-n` in `sh`,
/// with no empty value to tell apart.)
fn set_view_png(command: &mut Command, picture: Option<&Path>) {
    match picture {
        Some(path) => command.env("MOONGLOW_VIEW_PNG", path),
        None => command.env_remove("MOONGLOW_VIEW_PNG"),
    };
}

/// Runs `run`'s programs in turn as a job, each after the one before
/// succeeded; then `then` hears how the last one run ended, and which it
/// was (of the steps).
pub(crate) fn run_steps(
    app: &mut Moonglow,
    run: Run,
    then: impl FnOnce(&mut Moonglow, &Ended, usize) + 'static,
) {
    let Run { label, steps, input, output_at, let_go } = run;
    // (Another job under way: nothing is let go for one that can't start.)
    if let Some(job) = &app.job {
        app.log.warn(format!("{label}: waiting for {} to finish", job.title));
        return;
    }
    if let_go.is_some() {
        app.pause_outside();
    }
    // (A command that writes none of the module's files has its haks
    // left open: nothing to draw again after.)
    let released = let_go == Some(true) && app.release_haks();
    // (Its own: what a program the last command left running still says
    // goes to that command's, which nothing reads any more.)
    let output = Output::default();
    app.project_commands.output = output.clone();
    let state = &mut app.project_commands;
    state.last = Some(Last { label: label.clone(), ..Last::default() });
    state.running = true;
    state.let_go = let_go.is_some();
    state.released = released;
    let (send, typed) = std::sync::mpsc::channel::<Option<String>>();
    state.input = input.then(|| Input { text: String::new(), hidden: false, send, focused: false });
    let title = label.clone();
    let finished = std::rc::Rc::new(std::cell::Cell::new(false));
    let done = finished.clone();
    let let_go = let_go.is_some();
    app.start_job_anywhere(
        title,
        move |cx| {
            let n = steps.len();
            // (End Input closes the input of what runs after too.)
            let mut closed = false;
            for (i, step) in steps.into_iter().enumerate() {
                if let Some(note) = step.note {
                    let mut o = output.lock().unwrap_or_else(|e| e.into_inner());
                    o.lines.push((Said::Note, note));
                }
                let ended = run_child(step.command, &output, &typed, &mut closed, &cx.progress);
                if !ended.succeeded() || i + 1 == n {
                    return (ended, i);
                }
            }
            (Ended::Exited(Some(0)), 0)
        },
        move |app, (ended, step): (Ended, usize)| {
            done.set(true);
            take_output(app);
            let said = match &ended {
                Ended::Exited(Some(0)) => {
                    app.log.info(format!("{label}: done"));
                    "Done.".to_string()
                }
                Ended::Exited(Some(code)) => {
                    app.log.error(format!(
                        "{label} failed: it ended with exit code {code} (all it said: {output_at})"
                    ));
                    format!("Failed: it ended with exit code {code}.")
                }
                Ended::Exited(None) => {
                    app.log.error(format!("{label} was stopped"));
                    "Stopped.".to_string()
                }
                Ended::Failed(e) => {
                    app.log.error(format!("{label} could not be run: {e}"));
                    format!("Could not be run: {e}")
                }
                Ended::Canceled => {
                    app.log.warn(format!("{label}: canceled (stopped)"));
                    "Canceled (stopped).".to_string()
                }
            };
            ended_with(app, said);
            if let_go {
                reopened(app, released);
            }
            then(app, &ended, step);
        },
    );
    // (A job that could not start, or called off: the files are taken
    // back at once.)
    if !app.busy() && !finished.get() {
        ended_with(app, "Canceled (stopped).".to_string());
        if let_go {
            reopened(app, released);
        }
    }
}

/// Runs one program to its end (or until the job is called off): its
/// output into `output` as it comes, and what is typed to its input.
fn run_child(
    mut command: Command,
    output: &Output,
    typed: &std::sync::mpsc::Receiver<Option<String>>,
    closed: &mut bool,
    progress: &crate::jobs::Progress,
) -> Ended {
    use std::io::Write;
    if *closed {
        command.stdin(Stdio::null());
    }
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => return Ended::Failed(e.to_string()),
    };
    // Each line into the log as it comes, and the job's window.
    let read = |pipe: Option<Box<dyn std::io::Read + Send>>, err: bool| {
        let output = output.clone();
        std::thread::spawn(move || read_pipe(pipe, err, &output))
    };
    let out = read(child.stdout.take().map(|p| Box::new(p) as _), false);
    let errs = read(child.stderr.take().map(|p| Box::new(p) as _), true);
    let mut stdin = child.stdin.take();
    let ended = loop {
        // What is typed, to its input as it comes (closed with End
        // Input, or as the program ends).
        while let Ok(line) = typed.try_recv() {
            match (line, &mut stdin) {
                (Some(line), Some(pipe)) => {
                    let sent = pipe.write_all(format!("{line}\n").as_bytes());
                    if sent.and_then(|()| pipe.flush()).is_err() {
                        stdin = None;
                    }
                }
                (Some(_), None) => {}
                (None, _) => {
                    stdin = None;
                    *closed = true;
                }
            }
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ended::Exited(status.code()),
            Ok(None) if progress.cancelled() => {
                stop(&mut child);
                break Ended::Canceled;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => break Ended::Failed(e.to_string()),
        }
    };
    drop(stdin);
    // What it said last is read: its pipes end with it, unless a program
    // it started and left running holds them (`mg watch . &`, a server, on
    // Windows `start tool.exe`). Those are waited for a moment and then
    // left: waited for to their end, the job never ended and Cancel, read
    // only while the shell ran, did nothing. A reader left behind writes
    // into this run's output alone ([`run_steps`] gives each its own).
    if !matches!(ended, Ended::Canceled) {
        let until = std::time::Instant::now() + READERS_WAIT;
        while !(out.is_finished() && errs.is_finished())
            && std::time::Instant::now() < until
            && !progress.cancelled()
        {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if !(out.is_finished() && errs.is_finished()) {
            // (The lines begun are all there will be of them.)
            output.lock().unwrap_or_else(|e| e.into_inner()).end_lines();
        }
    }
    ended
}

/// How long a command's output is still read after its shell ended, where
/// a program it left running holds the pipes.
const READERS_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

/// The command over: how it ended, in its window; its input closed.
fn ended_with(app: &mut Moonglow, said: String) {
    let state = &mut app.project_commands;
    state.running = false;
    state.input = None;
    if let Some(last) = &mut state.last {
        last.ended = Some(said);
    }
}

/// After a command: the haks opened again, and the module's files read
/// again (on a thread of their own, as the watch's are).
fn reopened(app: &mut Moonglow, released: bool) {
    take_output(app);
    app.hold_areas_end();
    if released {
        app.sync_haks();
    }
    if app.background_jobs {
        app.look_outside();
    } else {
        app.reload_project_files();
    }
}

/// The output come since last time, into the log and the command's
/// window.
fn take_output(app: &mut Moonglow) {
    for (said, line) in take_output_into(&mut app.project_commands) {
        match said {
            Said::Error => app.log.warn(format!("  {line}")),
            Said::Note => app.log.info(line),
            Said::Out | Said::Typed => app.log.info(format!("  {line}")),
        }
    }
}

/// [`take_output`] into the command's window; returns the lines for the
/// log.
fn take_output_into(state: &mut CommandsState) -> Vec<(Said, String)> {
    let lines = std::mem::take(&mut state.output.lock().unwrap_or_else(|e| e.into_inner()).lines);
    if let Some(last) = &mut state.last {
        for (said, line) in &lines {
            last.push(*said, line.clone());
        }
    }
    let mut kept = std::mem::take(&mut state.unlogged);
    kept.extend(lines);
    kept
}

/// Whether a project's command is the job running (its window shows the
/// output, [`job_ui`]).
pub(crate) fn running(app: &Moonglow) -> bool {
    app.project_commands.running && app.busy()
}

/// The lines of a command's output, in a list that keeps to its end as
/// they come: its errors in the warning color, what was typed for it
/// grayed; and the lines begun and not ended (a question).
fn output_lines(ui: &mut Ui, last: &Last, partial: &[String; 2], height: f32, id: &str) {
    let row = ui.text_style_height(&egui::TextStyle::Monospace);
    let warn = ui.visuals().warn_fg_color;
    let pending: Vec<(Said, &String)> = [(Said::Out, &partial[0]), (Said::Error, &partial[1])]
        .into_iter()
        .filter(|(_, p)| !p.is_empty())
        .collect();
    let n = last.lines.len() + pending.len();
    egui::ScrollArea::both()
        .id_salt(id)
        .max_height(height)
        .auto_shrink([false, true])
        .stick_to_bottom(true)
        .show_rows(ui, row, n, |ui, rows| {
            for i in rows {
                let (said, text) = match last.lines.get(i) {
                    Some((said, text)) => (*said, text.as_str()),
                    None => {
                        let (said, text) = pending[i - last.lines.len()];
                        (said, text.as_str())
                    }
                };
                let text = egui::RichText::new(text).monospace();
                let text = match said {
                    Said::Out => text,
                    Said::Error => text.color(warn),
                    Said::Typed => text.weak(),
                    Said::Note => text.weak().italics(),
                };
                ui.add(egui::Label::new(text).extend());
            }
        });
}

/// In the job's window while a project's command runs: its output as it
/// comes, and for a command that reads what is typed (`input = true`), the
/// line to type it in.
pub(crate) fn job_ui(app: &mut Moonglow, ui: &mut Ui) {
    let output = app.project_commands.output.clone();
    let partial = output.lock().unwrap_or_else(|e| e.into_inner()).begun();
    let state = &mut app.project_commands;
    let Some(last) = &state.last else { return };
    egui::Frame::group(ui.style()).show(ui, |ui| {
        output_lines(ui, last, &partial, 260.0, "command-output-running");
    });
    let Some(input) = &mut state.input else { return };
    let mut sent = None;
    let mut close = false;
    ui.horizontal(|ui| {
        let field = mg_uikit::text_field(&mut input.text)
            .password(input.hidden)
            .desired_width(300.0)
            .hint_text("what the command asks for");
        let r = ui.add(field);
        if !input.focused {
            r.request_focus();
            input.focused = true;
        }
        let entered = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let send =
            ui.button("Send").on_hover_text("Gives the command this line, as typed in a terminal");
        if send.clicked() || entered {
            sent = Some(std::mem::take(&mut input.text));
            r.request_focus();
        }
        let hide = ui
            .check_box(&mut input.hidden, "Hide")
            .on_hover_text("Show dots for what is typed and keep it out of the output");
        // (The keys back in the line, to type in it.)
        if hide.changed() {
            r.request_focus();
        }
        close = ui
            .button("End Input")
            .on_hover_text("Closes the command's input: a command reading to its end goes on")
            .clicked();
    });
    if let Some(line) = sent {
        // Its question's line ended, as Enter ends it in a terminal, and
        // what was typed shown after it: before the line goes to the
        // command, whose next question would else be read onto the end of
        // this one ("Name: Secret: ") as it answers at once.
        let shown = if input.hidden { "(hidden)".to_string() } else { line.clone() };
        let send = input.send.clone();
        output.lock().unwrap_or_else(|e| e.into_inner()).end_lines();
        state.unlogged = take_output_into(state);
        if let Some(last) = &mut state.last {
            last.push(Said::Typed, format!("> {shown}"));
        }
        let _ = send.send(Some(line));
    }
    if close && let Some(input) = state.input.take() {
        let _ = input.send.send(None);
    }
}

/// File › Project › Command Output: the last command's output whole, how
/// it ended, and Copy.
fn output_window(app: &mut Moonglow, ctx: &egui::Context) {
    let output = app.project_commands.output.clone();
    let state = &mut app.project_commands;
    let Some(last) = state.last.as_ref().filter(|_| state.show) else { return };
    let mut open = true;
    let title = "Command Output";
    let partial = output.lock().unwrap_or_else(|e| e.into_inner()).begun();
    let footed = crate::widgets::dialog(ctx, title, &mut open)
        .default_size([640.0, 420.0])
        .show_foot(ctx, |ui| {
            ui.horizontal(|ui| {
                let said = last.ended.clone().unwrap_or_else(|| "Running…".into());
                // (The heading's rule stops short of what is said beside it.)
                let font = egui::TextStyle::Body.resolve(ui.style());
                let words = ui.fonts_mut(|f| {
                    f.layout_no_wrap(said.clone(), font, egui::Color32::PLACEHOLDER).size().x
                });
                // (And a spacing more: the heading's scope, in this row,
                // took its spacing too, and "Done." ran 3 points into the
                // body's margin.)
                let room = words + 3.0 * ui.spacing().item_spacing.x;
                ui.scope(|ui| {
                    ui.set_max_width((ui.available_width() - room).max(0.0));
                    crate::widgets::section_heading(ui, &last.label);
                });
                match last.ended {
                    Some(_) => ui.label(said),
                    None => ui.weak(said),
                };
            });
            if last.dropped > 0 {
                ui.weak(format!("({} lines before these are in the log only)", last.dropped));
            }
            let height = (ui.available_height() - 12.0).max(120.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                output_lines(ui, last, &partial, height, "command-output");
            });
            let foot = crate::widgets::Foot::new()
                .main("Copy", true)
                .tip("Copies the output, a line each")
                .leave("Close");
            ((), foot)
        });
    let (copy, close) = match footed {
        Some(f) => (f.pressed.main(), f.pressed.cancelled()),
        None => (false, false),
    };
    if copy {
        let text: Vec<&str> = last.lines.iter().map(|(_, l)| l.as_str()).collect();
        ctx.copy_text(text.join("\n"));
    }
    if !open || close {
        state.show = false;
    }
}

/// How the last run ended, where it was the one named `label`: `None`
/// inside while it runs; none where the last run was another.
pub(crate) fn last_of(app: &Moonglow, label: &str) -> Option<Option<String>> {
    let last = app.project_commands.last.as_ref().filter(|l| l.label == label)?;
    Some(last.ended.clone())
}

/// Whether there is a command's output to show (Command Output).
pub(crate) fn has_output(app: &Moonglow) -> bool {
    app.project_commands.last.is_some()
}

/// What File › Project's entry for a command says on hover.
pub(crate) fn tip(c: &ProjectCommand) -> String {
    match &c.run {
        Some(run) if !c.lets_haks_go() => {
            format!(
                "Saves the module, runs {run} in the project's folder with the haks open, and \
                 reads its files again"
            )
        }
        Some(run) => format!(
            "Saves the module, runs {run} in the project's folder, and reads its files again"
        ),
        None => "The project's moonglow.toml gives it no command for this system".to_string(),
    }
}

/// The question before a command runs that was never allowed as it
/// reads; and the running command's output, into the log.
pub(crate) fn window(app: &mut Moonglow, ctx: &egui::Context) {
    take_output(app);
    // (A command canceled: its job hands nothing over, so what it let go
    // is taken back here. The haks stayed closed and the project's files
    // unwatched after a Cancel, before.)
    if app.project_commands.running && !app.busy() {
        ended_with(app, "Canceled (stopped).".to_string());
        let released = app.project_commands.released;
        if app.project_commands.let_go {
            reopened(app, released);
        }
    }
    output_window(app, ctx);
    let Some(ask) = app.project_commands.ask.clone() else { return };
    // (Asked of another project than the one open now, or of one closed
    // since: its command is not this module's to run.)
    if ask.upload.is_none() && project_root(app).as_deref() != Some(ask.root.as_path()) {
        app.project_commands.ask = None;
        return;
    }
    let mut open = true;
    let footed = crate::widgets::dialog(ctx, "Run a Project Command?", &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ctx, |ui| {
            crate::widgets::fit_width(ui, 480.0);
            let at = ask.upload.as_ref().map_or(&ask.root, |u| &u.folder);
            let file = match &ask.upload {
                Some(u) if u.own => ".moonglow/user.toml",
                _ => "moonglow.toml",
            };
            let when = if ask.on_open { " as its module opens (on_open)" } else { "" };
            ui.label(format!(
                "The project's {file} asks to run {}{when}, in {}:",
                ask.label,
                at.display()
            ));
            ui.add_space(4.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&ask.run).monospace()).wrap());
            });
            ui.add_space(4.0);
            ui.label(
                "It runs as you, with everything you may do: a project's files can name any \
                 program. Allow it only if you trust where this project came from, and the \
                 command reads as you expect.",
            );
            ui.weak(if ask.upload.is_some() {
                "Allowed, it runs without asking until its text changes (kept in Moonglow's own \
                 settings for this folder, not in the project). It runs once for each part of \
                 the repository in turn, so that the web server never serves a manifest whose \
                 data isn't there yet."
            } else {
                "Allowed, it runs without asking until its text changes (kept in Moonglow's own \
                 settings for this folder, not in the project). Moonglow saves the module first, \
                 and reads its files again after."
            });
            ((), crate::widgets::Foot::new().main("Allow and Run", true).no_enter().cancel())
        });
    let (run, cancel) = match footed {
        Some(f) => (f.pressed.main(), f.pressed.cancelled()),
        None => (false, false),
    };
    if run {
        app.project_commands.ask = None;
        allow_and_run(app, &ask);
    } else if cancel || !open {
        app.project_commands.ask = None;
        if ask.on_open {
            app.log.info(format!(
                "{} was not run (the project asks again the next time its module opens)",
                ask.label
            ));
        }
    }
}

#[cfg(test)]
mod mg_tests {
    use super::*;

    /// `[commands] on_open` waits for the plugins' `module-opened` jobs
    /// (an event waiting, or a job running), then is asked about once, as
    /// it opens; a module closed first takes it with it.
    #[test]
    fn on_open_comes_after_the_module_opened_jobs() {
        let dir = mg_testkit::scratch_dir("project-on-open-order").join("project");
        let mut m = mg_module::Module::new();
        m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
        m.save_as(&mg_module::ModuleLocation::Folder(dir.clone())).unwrap();
        let rules = "[commands]\non_open = \"update\"\nupdate = \"true\"\n";
        std::fs::write(dir.join("moonglow.toml"), rules).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.open_module(&dir);
        assert_eq!(app.project_commands.on_open.as_deref(), Some("update"));
        let opened = mg_plugin::Event::new(mg_plugin::EventKind::ModuleOpened, vec![]);
        app.queue_event_of("probe", "opened", opened);
        on_open_frame(&mut app);
        assert!(app.project_commands.ask.is_none(), "after the module-opened jobs");
        assert!(app.project_commands.on_open.is_some());
        // (No such plugin enabled: the event is let go.)
        app.next_plugin_event();
        on_open_frame(&mut app);
        let ask = app.project_commands.ask.clone().expect("asked");
        assert!(ask.on_open && ask.name == "update" && ask.run == "true");
        assert!(app.project_commands.on_open.is_none(), "once");
        // Opened again, and closed before it ran: nothing is run.
        app.project_commands.ask = None;
        app.open_module(&dir);
        assert!(app.project_commands.on_open.is_some());
        app.close();
        assert!(app.project_commands.on_open.is_none());
        // Opened again by Options (another game folder): not run for that.
        app.open_module(&dir);
        let mut draft = crate::options::OptionsDraft::from_settings(&app.settings);
        draft.game_root = dir.join("another-game").display().to_string();
        app.apply_options(draft);
        assert!(app.ws.is_some(), "opened again");
        assert!(app.project_commands.on_open.is_none());
    }

    /// A view's picture is written at its own size up to 1920 pixels
    /// wide, a wider one made smaller with its shape kept.
    #[test]
    fn a_view_picture_is_at_most_1920_wide() {
        assert_eq!(view_picture_size(1000, 700), (1000, 700));
        assert_eq!(view_picture_size(1920, 1200), (1920, 1200));
        assert_eq!(view_picture_size(3840, 2160), (1920, 1080));
        assert_eq!(view_picture_size(2560, 1081), (1920, 811));
        assert_eq!(view_picture_size(100_000, 1), (1920, 1));
    }

    /// `MOONGLOW_VIEW_PNG` names the picture where there is one, and is
    /// unset where there is none, even when Moonglow's own environment
    /// has it; on the shell of the system the test runs on.
    #[test]
    fn the_view_picture_is_named_or_unset() {
        let dir = mg_testkit::scratch_dir("project-command-view-png");
        let picture = dir.join("view one.png");
        #[cfg(windows)]
        let text = "if defined MOONGLOW_VIEW_PNG (echo [%MOONGLOW_VIEW_PNG%]) else (echo unset)";
        #[cfg(not(windows))]
        let text = "if [ -n \"${MOONGLOW_VIEW_PNG+set}\" ]; then echo \"[$MOONGLOW_VIEW_PNG]\"; \
                    else echo unset; fi";
        let said = |picture: Option<&Path>| {
            let mut command = shell(text, &dir, false);
            // (As if Moonglow had been started with one.)
            command.env("MOONGLOW_VIEW_PNG", "inherited.png");
            set_view_png(&mut command, picture);
            let out = command.output().unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        assert_eq!(said(Some(&picture)), format!("[{}]", picture.display()));
        assert_eq!(said(None), "unset");
    }

    /// A command allowed from the menu is asked about again before it
    /// runs as its module opens: a checkout that adds `on_open` for it
    /// does not make it run by itself. Allowed for the opening, it runs
    /// from then on (and from the menu) until its text changes.
    #[test]
    fn on_open_is_allowed_apart_from_the_menu() {
        let dir = mg_testkit::scratch_dir("project-on-open-trust").join("project");
        let mut m = mg_module::Module::new();
        m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
        m.save_as(&mg_module::ModuleLocation::Folder(dir.clone())).unwrap();
        let rules = "[commands]\non_open = \"update\"\nupdate = \"true\"\n";
        std::fs::write(dir.join("moonglow.toml"), rules).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let key = project_key(&dir);
        app.settings.allowed_commands.push((key.clone(), "update".into(), "true".into()));
        app.open_module(&dir);
        app.next_plugin_event();
        on_open_frame(&mut app);
        let ask = app.project_commands.ask.clone().expect("asked, though the menu's is allowed");
        assert!(ask.on_open);
        app.project_commands.ask = None;
        allow_and_run(&mut app, &ask);
        let has = |app: &Moonglow, n: &str| {
            (app.settings.allowed_commands.iter())
                .filter(|(p, m, t)| *p == key && m == n && t == "true")
                .count()
        };
        assert_eq!((has(&app, "update"), has(&app, "on_open:update")), (1, 1));
        // Opened again: it runs without asking.
        app.actions.clear();
        app.open_module(&dir);
        app.next_plugin_event();
        on_open_frame(&mut app);
        assert!(app.project_commands.ask.is_none());
        assert!(
            app.actions
                .iter()
                .any(|a| matches!(a, crate::Action::ProjectCommand(n) if n == "update"))
        );
    }

    /// A command's output as it comes: lines as they end, the line begun
    /// as it stands, progress written over itself with carriage returns
    /// as its last state (it never showed until its line ended, and then
    /// whole), a Windows line end as one, and a line begun that never
    /// ends taken as a line once it is long.
    #[test]
    fn a_command_s_output_is_taken_as_it_comes() {
        let mut o = Incoming::default();
        o.take(0, Said::Out, b"one\ntwo\r\nContinue? ");
        let lines = |o: &Incoming| o.lines.iter().map(|l| l.1.clone()).collect::<Vec<_>>();
        assert_eq!(lines(&o), ["one", "two"]);
        assert_eq!(o.begun()[0], "Continue? ");
        o.take(0, Said::Out, b"[y/N] ");
        assert_eq!(o.begun()[0], "Continue? [y/N] ");
        o.end_lines();
        // Progress: the last written shows, and is the line when it ends.
        o.take(0, Said::Out, b"10%\r20%\r");
        assert_eq!(o.begun()[0], "20%");
        o.take(0, Said::Out, b"30%\rdone");
        assert_eq!(o.begun()[0], "done");
        // (A line end split over two reads is one line end.)
        o.take(0, Said::Out, b"\r");
        o.take(0, Said::Out, b"\nnext\n");
        assert_eq!(lines(&o)[3..], ["done".to_string(), "next".to_string()]);
        assert_eq!(o.begun()[0], "");
        // Errors apart, and a line begun that grows without end.
        o.take(1, Said::Error, &vec![b'x'; BEGUN_MOST]);
        assert!(o.partial[1].len() == BEGUN_MOST && o.lines.len() == 5);
        o.take(1, Said::Error, b"y");
        assert!(o.partial[1].is_empty());
        assert_eq!(o.lines.last().map(|l| (l.0, l.1.len())), Some((Said::Error, BEGUN_MOST + 1)));
    }

    /// Commands are given the `mg` beside the window's program, where
    /// there is one.
    #[test]
    fn a_command_is_given_the_mg_beside_the_window() {
        let dir = mg_testkit::scratch_dir("mg-beside");
        let mg = dir.join(if cfg!(windows) { "mg.exe" } else { "mg" });
        let window = dir.join(if cfg!(windows) { "moonglow.exe" } else { "moonglow" });
        std::fs::write(&window, b"").unwrap();
        assert_eq!(mg_beside(&window), None, "none there");
        std::fs::write(&mg, b"").unwrap();
        let found = mg_beside(&window).expect("beside it");
        assert!(found.is_absolute());
        assert_eq!(found, std::fs::canonicalize(&mg).unwrap());
        // As the shell's environment has it (none beside a test binary).
        let given = shell("exit 0", &dir, false)
            .get_envs()
            .find(|(k, _)| *k == "MOONGLOW_MG")
            .and_then(|(_, v)| v.map(PathBuf::from));
        assert_eq!(given, mg_executable());
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::time::{Duration, Instant};

    /// Cancel stops what the shell started, not the shell alone: a
    /// program it left running (a `git`) is stopped with it.
    #[test]
    fn stopping_a_command_stops_what_its_shell_started() {
        use rustix::process::{Pid, test_kill_process};
        let mut child = shell("sleep 60 & echo $!; wait", Path::new("."), false).spawn().unwrap();
        let mut line = String::new();
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        out.read_line(&mut line).unwrap();
        let sleeper = Pid::from_raw(line.trim().parse().unwrap()).unwrap();
        assert!(test_kill_process(sleeper).is_ok(), "running");
        let began = Instant::now();
        stop(&mut child);
        assert!(child.try_wait().unwrap().is_some(), "the shell ended");
        // (Ended, it is waited for by whoever took it on: a moment.)
        let until = Instant::now() + Duration::from_secs(10);
        while test_kill_process(sleeper).is_ok() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(test_kill_process(sleeper).is_err(), "what it started ended with it");
        assert!(began.elapsed() < Duration::from_secs(2), "asked, it ended at once");
    }

    /// A command whose script leaves a program running (`mg watch . &`, a
    /// server) ends when its shell does: the program holds the shell's
    /// pipes, and waiting for their end kept the job's window up for good,
    /// with a Cancel that did nothing (the review of November 2026, D3).
    /// What the shell said is all there.
    #[test]
    fn a_command_that_leaves_a_program_running_ends_with_its_shell() {
        use rustix::process::{Pid, Signal, kill_process};
        let output = Output::default();
        let (_send, typed) = std::sync::mpsc::channel();
        let progress = crate::jobs::Progress::default();
        let began = Instant::now();
        let command = shell("sleep 30 & echo $!; printf begun", Path::new("."), false);
        let ended = run_child(command, &output, &typed, &mut false, &progress);
        assert!(began.elapsed() < Duration::from_secs(5), "{:?}", began.elapsed());
        assert!(matches!(ended, Ended::Exited(Some(0))), "{ended:?}");
        let said: Vec<String> = {
            let o = output.lock().unwrap();
            o.lines.iter().map(|(_, l)| l.clone()).collect()
        };
        // (Its last line, begun and never ended, too.)
        assert_eq!(said.len(), 2, "{said:?}");
        assert_eq!(said[1], "begun");
        // (The sleeper is the test's own to stop.)
        let sleeper = Pid::from_raw(said[0].trim().parse().unwrap()).unwrap();
        let _ = kill_process(sleeper, Signal::KILL);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::time::{Duration, Instant};

    /// What the shell starts, for the test below: this test binary again,
    /// saying its process id and waiting.
    #[test]
    #[ignore = "started by stopping_a_command_stops_what_its_shell_started"]
    fn a_program_the_shell_started() {
        println!("started {}", std::process::id());
        std::thread::sleep(Duration::from_secs(60));
    }

    /// A command that begins with a quoted program and has another quoted
    /// argument (`"%MOONGLOW_MG%" tlk-alloc "my module"`) runs as typed:
    /// `cmd /C` alone took its first and last quote off, and ran the
    /// program's path up to its first space (the review of November 2026,
    /// D16).
    #[test]
    fn a_quoted_program_with_a_quoted_argument_runs_as_typed() {
        let dir = mg_testkit::scratch_dir("project command quotes");
        let script = dir.join("say it.cmd");
        std::fs::write(&script, "@echo off\r\necho %~1\r\n").unwrap();
        let text = format!("\"{}\" \"a b\"", script.display());
        let out = shell(&text, &dir, false).output().unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        let errors = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{said} {errors}");
        assert_eq!(said.trim(), "a b", "{errors}");
        // (One without quotes, and one with a single quoted argument, as
        // before.)
        let out = shell("echo plain", &dir, false).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "plain");
        let out = shell("echo \"one two\"", &dir, false).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "\"one two\"");
    }

    /// Cancel stops what the shell started, not the shell alone: a
    /// program `cmd` left running (a `git`) is stopped with it.
    #[test]
    fn stopping_a_command_stops_what_its_shell_started() {
        let exe = std::env::current_exe().unwrap();
        let text = format!(
            "\"{}\" --ignored --exact --nocapture \
             project_commands::tests::a_program_the_shell_started",
            exe.display()
        );
        let mut child = shell(&text, Path::new("."), false).spawn().unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        let started = out
            .lines()
            .map_while(Result::ok)
            .find_map(|l| l.strip_prefix("started ").and_then(|p| p.trim().parse::<u32>().ok()));
        let started = started.expect("the program said its id");
        let running = |pid: u32| {
            let list = Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/NH"])
                .output()
                .unwrap();
            String::from_utf8_lossy(&list.stdout).contains(&pid.to_string())
        };
        assert!(running(started), "running");
        stop(&mut child);
        assert!(child.try_wait().unwrap().is_some(), "the shell ended");
        let until = Instant::now() + Duration::from_secs(10);
        while running(started) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!running(started), "what it started ended with it");
    }
}
