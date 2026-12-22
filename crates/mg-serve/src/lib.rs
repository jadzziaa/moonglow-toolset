//! Runs a module in the game's dedicated server (`nwserver`) with its own
//! user directory, a free port, logs and, on Linux, an optional console.
//!
//! A server started here is private unless the caller says otherwise:
//! `-publicserver 0` (without it the server registers on Beamdog's public
//! list under the user's address) and passwords nobody was told.
//!
//! What a module's scripts say with `WriteTimestampedLogEntry("...")` lands
//! in `nwserverLog1.txt`, in `logs.0` on Linux and `logs` on Windows.
//! A listening port alone doesn't mean that the module has loaded.

use std::ffi::OsString;
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

pub mod cdkey;
mod window;

/// The dedicated server binary for this platform in a game install.
pub fn server_binary(root: &Path) -> Option<PathBuf> {
    let rel = if cfg!(target_os = "linux") {
        if cfg!(target_arch = "aarch64") {
            "bin/linux-arm64/nwserver-linux"
        } else {
            "bin/linux-x86/nwserver-linux"
        }
    } else if cfg!(target_os = "macos") {
        "bin/macos/nwserver-macos"
    } else {
        "bin/win32/nwserver.exe"
    };
    Some(root.join(rel)).filter(|p| p.is_file())
}

/// Why there is no server to run, in words for the user.
pub fn no_server(root: &Path) -> String {
    if cfg!(target_os = "macos") {
        "the game has no headless server for macOS (nwserver is for Linux and Windows)".into()
    } else {
        format!("no nwserver in the game install at {}", root.display())
    }
}

/// How to start a server.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// The server's program ([`server_binary`]).
    pub server: PathBuf,
    /// The user directory it runs on (`-userdirectory`): its `modules`
    /// holds the module. See [`logs_dir`] for the logs.
    pub user_dir: PathBuf,
    /// The module's name, without `.mod`. (The server loads an archive:
    /// it refuses a module kept as a folder.)
    pub module: String,
    /// The port; `None`: a free one.
    pub port: Option<u16>,
    /// Listed on the public server list. Off unless asked.
    pub public: bool,
    /// The server's name, as players see it.
    pub name: String,
    /// The player, DM and admin passwords; one not given is made up, so
    /// nobody who finds the port gets in.
    pub player_password: Option<String>,
    pub dm_password: Option<String>,
    pub admin_password: Option<String>,
    /// The server's console on pipes (`-interactive`): what it prints is
    /// read with [`Server::lines`], and [`Server::say`] types into it.
    /// Otherwise it runs with `-quiet`. The Windows server has a window
    /// of its own and takes neither option. [`Server::wait_ready`] works
    /// with either value there.
    pub console: bool,
    /// More of the environment (NWNX's settings, say).
    pub env: Vec<(OsString, OsString)>,
    /// The server gets `env` and a few of the caller's own variables
    /// alone ([`KEPT_VARIABLES`]): none of the rest (a builder's own
    /// settings, an NWNX setting or a webhook's address of their shell's).
    pub clean_env: bool,
    /// More arguments for the server, after Moonglow's.
    pub args: Vec<OsString>,
    /// In a process group of its own (a console group, on Windows): the
    /// terminal's Ctrl+C reaches the caller alone, which stops the server
    /// itself (with `exit`, [`Server::stop`]). Only for a caller that
    /// catches Ctrl+C: one that doesn't would leave the server running.
    pub own_group: bool,
    /// Killed when the thread that starts it ends, on Linux
    /// ([`die_with_parent`]): for a caller that starts it from a thread
    /// living as long as the server should (Test Module's local run), so
    /// that it dies with the caller however the caller ends.
    pub die_with_parent: bool,
    /// A test's: how long this server's errors' reader waits before each
    /// line (a reader behind, as on a machine under load).
    #[cfg(test)]
    pub errors_lag: Duration,
}

/// Starts `command`, again a few times while its program is "busy"
/// (`ETXTBSY`): a program file just written, as tests write their stand-in
/// servers, stays open for writing in a child another thread is forking
/// until that child's `exec` closes it.
fn spawn(command: &mut Command) -> io::Result<Child> {
    let mut tries = 0;
    loop {
        match command.spawn() {
            Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy && tries < 50 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
            started => return started,
        }
    }
}

/// What a server started with [`Options::clean_env`] keeps of the
/// caller's environment: where programs and the home are, the user, the
/// language and time zone, the temporary folder (and Windows' own).
pub const KEPT_VARIABLES: [&str; 16] = [
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "LANGUAGE",
    "TZ",
    "TMPDIR",
    "SYSTEMROOT",
    "WINDIR",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "COMSPEC",
];

/// Whether a variable of the caller's is kept ([`KEPT_VARIABLES`], and
/// the locale's `LC_*`).
fn kept(name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy();
    KEPT_VARIABLES.iter().any(|k| k.eq_ignore_ascii_case(&name)) || name.starts_with("LC_")
}

/// Has the program `command` starts killed (`SIGKILL`) when the thread
/// that started it ends, however it ends (a crash, a kill of the whole
/// process): Linux's parent-death signal (`PR_SET_PDEATHSIG`). It is the
/// starting *thread*'s death that counts, not the process's: the program
/// is to be started from a thread that lives as long as the program
/// should. Nothing on another system.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
pub fn die_with_parent(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    let parent = rustix::process::getpid();
    // SAFETY: the closure runs in the child between fork and exec, where
    // only async-signal-safe calls are allowed: it makes two system calls
    // (prctl, getppid) and allocates nothing.
    unsafe {
        command.pre_exec(move || {
            let kill = Some(rustix::process::Signal::KILL);
            rustix::process::set_parent_process_death_signal(kill)?;
            // (The parent gone before the signal was asked for: the child
            // was given to another, and no signal will come.)
            if rustix::process::getppid() != Some(parent) {
                return Err(io::Error::other("the program's parent ended as it started"));
            }
            Ok(())
        });
    }
}

/// [`die_with_parent`] off Linux: nothing.
#[cfg(not(target_os = "linux"))]
pub fn die_with_parent(_command: &mut Command) {}

/// Whether a line the server printed says its module is loaded: the one
/// reading of it that `mg serve`, Test Module and [`Server::wait_ready`]
/// share.
pub fn loaded(line: &str) -> bool {
    line.starts_with("Server: Module loaded")
}

/// Whether a line the server printed says it could not load its module.
pub fn not_loaded(line: &str) -> bool {
    line.contains("Unable to load module")
}

/// A line the server printed, on its console or (`stderr`) as an error:
/// the loader's own, where a preloaded library could not be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub stderr: bool,
}

/// Why [`Server::wait_ready`] gave up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotReady {
    /// The server ended before its module loaded; what it printed last.
    Exited { last_lines: Vec<String> },
    /// The module had not loaded in the time given.
    TimedOut,
    /// The caller asked to stop waiting.
    Cancelled,
}

/// How many of the server's last lines [`NotReady::Exited`] keeps.
const LAST_LINES: usize = 20;

/// What Moonglow writes into the server's pipes ([`Server::catch_up`]):
/// read back, everything the server printed before it has been read.
const MARK: &[u8] = b"\x1b[mg-serve caught up]\x1b";

/// What a pipe's reader hears: a line, or [`MARK`].
enum Heard {
    Line(Line),
    Mark,
}

impl Heard {
    fn line(self) -> Option<Line> {
        match self {
            Heard::Line(l) => Some(l),
            Heard::Mark => None,
        }
    }
}

/// Reads a pipe's lines into `send` on a thread of its own, until it
/// closes (so the server never blocks on a full pipe). A [`MARK`] that
/// came in the middle of a line is taken out and the line kept whole.
/// (`lag`: a wait before each line, a test's stand-in for a reader
/// behind on a machine under load.)
fn read_lines(pipe: impl Read + Send + 'static, stderr: bool, lag: Duration, send: Sender<Heard>) {
    std::thread::spawn(move || {
        let mut begun: Vec<u8> = Vec::new();
        let line = |begun: &mut Vec<u8>, rest: &[u8]| {
            begun.extend_from_slice(rest);
            let text = String::from_utf8_lossy(begun).trim_end_matches('\r').to_string();
            begun.clear();
            Heard::Line(Line { text, stderr })
        };
        for piece in io::BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
            let heard = match piece.strip_suffix(MARK) {
                Some(before) => {
                    begun.extend_from_slice(before);
                    Heard::Mark
                }
                None => line(&mut begun, &piece),
            };
            if !lag.is_zero() && matches!(heard, Heard::Line(_)) {
                std::thread::sleep(lag);
            }
            if send.send(heard).is_err() {
                return;
            }
        }
        if !begun.is_empty() {
            let _ = send.send(line(&mut begun, &[]));
        }
    });
}

/// Where the dedicated server puts its logs. The Windows executable
/// uses a window even when its caller has no console.
pub fn logs_dir(server: &Path, user_dir: &Path) -> PathBuf {
    user_dir.join(if window::uses_window(server) { "logs" } else { "logs.0" })
}

/// What the server is started with.
fn arguments(o: &Options, port: u16, passwords: [&str; 3]) -> Vec<OsString> {
    let mut out: Vec<OsString> = vec!["-userdirectory".into(), o.user_dir.clone().into()];
    let [player, dm, admin] = passwords;
    let rest = [
        "-module",
        &o.module,
        "-port",
        &port.to_string(),
        "-publicserver",
        if o.public { "1" } else { "0" },
        "-servername",
        &o.name,
        "-playerpassword",
        player,
        "-dmpassword",
        dm,
        "-adminpassword",
        admin,
    ];
    out.extend(rest.iter().map(Into::into));
    // On Windows either standalone switch stops option processing. With
    // one before -publicserver, the server could both list the game and
    // ignore the passwords. Keep the pairs together on every platform.
    if !window::uses_window(&o.server) {
        out.push(if o.console { "-interactive" } else { "-quiet" }.into());
    }
    out.extend(o.args.iter().cloned());
    out
}

/// Whether a game server answers at `address` within `within`: asked for
/// its session name (the game's `BNES` query, answered with `BNER` even
/// by a Windows server whose module failed to load), as the game's own
/// server list asks: a server started outside Moonglow (Options › Test
/// Module's command) as well as [`Server`].
pub fn answers(address: &str, within: Duration) -> bool {
    use std::net::{ToSocketAddrs, UdpSocket};
    let Some(to) = address.to_socket_addrs().ok().and_then(|mut a| a.next()) else {
        return false;
    };
    let any = if to.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let Ok(socket) = UdpSocket::bind(any) else { return false };
    let Ok(port) = socket.local_addr().map(|a| a.port()) else { return false };
    let mut ask = b"BNES".to_vec();
    ask.extend_from_slice(&port.to_le_bytes());
    ask.push(0);
    let until = std::time::Instant::now() + within;
    let mut buf = [0u8; 512];
    loop {
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return false;
        }
        let wait = left.min(Duration::from_millis(500));
        let sent = Instant::now();
        if socket.set_read_timeout(Some(wait)).is_ok()
            && socket.send_to(&ask, to).is_ok()
            && let Ok((n, from)) = socket.recv_from(&mut buf)
            && from == to
            && buf[..n].starts_with(b"BNER")
        {
            return true;
        }
        // An unused port can cause an immediate error on the receive
        // as well as the send. Keep the same interval in either case.
        std::thread::sleep(wait.saturating_sub(sent.elapsed()));
    }
}

/// A running server; stopped when dropped.
#[derive(Debug)]
pub struct Server {
    child: Child,
    window: Option<window::Startup>,
    forced: bool,
    log: Tail,
    engine_log: Tail,
    error_log: Tail,
    stdin: Option<ChildStdin>,
    /// What it prints (its console and its errors), where it has a
    /// console.
    lines: Option<Receiver<Heard>>,
    /// Moonglow's own ends of the pipes it prints into, for
    /// [`Server::catch_up`]'s marks; let go once it has ended.
    marks: Vec<io::PipeWriter>,
    /// Lines read while waiting for it, not yet taken by [`Server::lines`].
    kept: Vec<Line>,
    started: Instant,
    pub port: u16,
    pub user_dir: PathBuf,
    pub player_password: String,
    pub dm_password: String,
    pub admin_password: String,
}

/// A password nobody was told.
fn secret(port: u16, salt: u32) -> String {
    use std::hash::{BuildHasher, Hasher};
    // (Keyed at random by the standard library, for each process.)
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u32(std::process::id());
    h.write_u16(port);
    h.write_u32(salt);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    h.write_u128(now.map_or(0, |d| d.as_nanos()));
    format!("mg{:016x}", h.finish())
}

impl Server {
    /// Starts the server. On Linux, clears the previous run's logs.
    /// On Windows the engine log can belong to the game. Leave the files
    /// alone and wait for the server to start writing its own logs.
    pub fn start(o: &Options) -> io::Result<Server> {
        let gui = window::uses_window(&o.server);
        for arg in &o.args {
            let a = arg.to_string_lossy();
            if !a.starts_with(['-', '/']) {
                continue;
            }
            let key =
                a.trim_start_matches(['-', '/']).split(['=', ' ', '\t']).next().unwrap_or_default();
            if key.eq_ignore_ascii_case("publicserver") {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "only the public option can list a server (mg serve --public)",
                ));
            }
            if gui
                && ["userdirectory", "module", "port"].iter().any(|k| key.eq_ignore_ascii_case(k))
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("cannot override the Windows server's -{key} after --"),
                ));
            }
        }
        let port = if gui {
            // Don't mistake a reply from an existing server for ours.
            let requested = o.port.unwrap_or(0);
            let probe = |ip| {
                UdpSocket::bind((ip, requested)).map_err(|e| {
                    io::Error::new(e.kind(), format!("cannot use server port {requested}: {e}"))
                })
            };
            // A wildcard bind can coexist with a specific one on Windows.
            use std::net::Ipv4Addr;
            if requested != 0 {
                drop(probe(Ipv4Addr::LOCALHOST)?);
            }
            probe(Ipv4Addr::UNSPECIFIED)?.local_addr()?.port()
        } else {
            match o.port {
                Some(port) => port,
                None => UdpSocket::bind("127.0.0.1:0")?.local_addr()?.port(),
            }
        };
        let logs = logs_dir(&o.server, &o.user_dir);
        if !gui {
            for log in ["nwserverLog1.txt", "nwserverError1.txt", "nwengineLog.txt"] {
                let _ = std::fs::remove_file(logs.join(log));
            }
        }
        let log = Tail::before_start(logs.join("nwserverLog1.txt"))?;
        let engine_log = Tail::before_start(logs.join("nwengineLog.txt"))?;
        let error_log = Tail::before_start(logs.join("nwserverError1.txt"))?;
        let window = gui
            .then(|| {
                window::Startup::new(port, &o.module, !o.public, log.clone(), engine_log.clone())
            })
            .transpose()?;
        let console = o.console && !gui;
        let or_secret =
            |given: &Option<String>, salt| given.clone().unwrap_or_else(|| secret(port, salt));
        let (player, dm, admin) = (
            or_secret(&o.player_password, 1),
            or_secret(&o.dm_password, 2),
            or_secret(&o.admin_password, 3),
        );
        let mut command = Command::new(&o.server);
        if let Some(dir) = o.server.parent() {
            command.current_dir(dir);
        }
        command.args(arguments(o, port, [&player, &dm, &admin]));
        if o.clean_env {
            let kept: Vec<_> = std::env::vars_os().filter(|(k, _)| kept(k)).collect();
            command.env_clear().envs(kept);
        }
        command.envs(o.env.iter().map(|(k, v)| (k, v)));
        // (With a console, its errors too: the loader says there why a
        // preloaded library was not loaded. Pipes of Moonglow's own, whose
        // writing ends it keeps a copy of for its marks.)
        let mut readers = Vec::new();
        let mut marks = Vec::new();
        if console {
            let mut pipe = || -> io::Result<Stdio> {
                let (read, write) = io::pipe()?;
                marks.push(write.try_clone()?);
                readers.push(read);
                Ok(Stdio::from(write))
            };
            command.stdin(Stdio::piped()).stdout(pipe()?).stderr(pipe()?);
        } else {
            command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        }
        if o.die_with_parent {
            die_with_parent(&mut command);
        }
        if o.own_group {
            #[cfg(unix)]
            std::os::unix::process::CommandExt::process_group(&mut command, 0);
            #[cfg(windows)]
            {
                const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
                std::os::windows::process::CommandExt::creation_flags(
                    &mut command,
                    CREATE_NEW_PROCESS_GROUP,
                );
            }
        }
        let mut child = spawn(&mut command)?;
        // (The child's copies of the writing ends go with the command, so
        // a pipe closes once the server and Moonglow's copy have.)
        drop(command);
        let lines = console.then(|| {
            let (send, receive) = channel();
            for (read, stderr) in readers.into_iter().zip([false, true]) {
                // (Only a test's errors are held back.)
                #[cfg(test)]
                let lag = if stderr { o.errors_lag } else { Duration::ZERO };
                #[cfg(not(test))]
                let lag = Duration::ZERO;
                read_lines(read, stderr, lag, send.clone());
            }
            receive
        });
        Ok(Server {
            window,
            forced: false,
            log,
            engine_log,
            error_log,
            stdin: child.stdin.take(),
            lines,
            marks,
            kept: Vec::new(),
            started: Instant::now(),
            child,
            port,
            user_dir: o.user_dir.clone(),
            player_password: player,
            dm_password: dm,
            admin_password: admin,
        })
    }

    /// The server's log, where scripts' `WriteTimestampedLogEntry` goes.
    pub fn log_path(&self) -> PathBuf {
        self.log.path.clone()
    }

    /// The engine's own log (levels, source lines: why a module did not
    /// load).
    pub fn engine_log_path(&self) -> PathBuf {
        self.engine_log.path.clone()
    }

    /// Independent readers of the server and engine logs, starting with
    /// this run even where a previous run left its logs in place.
    pub fn tails(&self) -> (Tail, Tail) {
        (self.log.clone(), self.engine_log.clone())
    }

    /// The current run's error log, if any.
    pub fn error_tail(&self) -> Tail {
        self.error_log.clone()
    }

    /// The server's log so far. (It is in the game's codepage, not UTF-8.)
    pub fn log(&self) -> String {
        let Some(mut file) = self.log.open() else { return String::new() };
        let mut bytes = Vec::new();
        let _ = file.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Whether this is the Windows server with its own window.
    pub fn has_window(&self) -> bool {
        self.window.is_some()
    }

    /// Check the window server's startup. `None` while waiting or on a
    /// console server. The Windows server has no module-loaded console
    /// line. It must report the right module after starting its log.
    pub fn window_startup(&mut self) -> Option<Result<(), &'static str>> {
        self.window.as_ref()?;
        let ended = self.exited().is_some();
        let result = self.window.as_mut()?.poll(ended)?;
        if result.is_ok() && self.exited().is_some() {
            return None;
        }
        if result.is_err() && !ended {
            self.stop(Duration::ZERO);
        }
        Some(result)
    }

    /// What the server printed since the last look (its console and its
    /// errors, in the order read; none without a console), those
    /// [`Server::wait_ready`] read first.
    pub fn lines(&mut self) -> Vec<Line> {
        let mut out = std::mem::take(&mut self.kept);
        if let Some(lines) = &self.lines {
            out.extend(lines.try_iter().filter_map(Heard::line));
        }
        out
    }

    /// Reads, into what [`Server::lines`] gives, everything the server has
    /// printed so far on both its pipes (each read on a thread of its own,
    /// one may be behind the other): a mark is written into each and read
    /// back, a pipe keeping its order. Once the server has ended, its pipes
    /// are let go of, to close. (At most a few seconds, as a safeguard.)
    pub fn catch_up(&mut self) {
        let Some(lines) = &self.lines else { return };
        let mut waiting = 0;
        for pipe in &mut self.marks {
            // (A line of its own, unless the server is in the middle of one.)
            if pipe.write_all(&[MARK, b"\n"].concat()).is_ok() {
                waiting += 1;
            }
        }
        let until = Instant::now() + Duration::from_secs(5);
        while waiting > 0 {
            match lines.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Heard::Line(line)) => self.kept.push(line),
                Ok(Heard::Mark) => waiting -= 1,
                Err(_) => break,
            }
        }
        if self.child.try_wait().ok().flatten().is_some() {
            self.marks.clear();
        }
    }

    /// Waits until the server says its module is loaded ([`loaded`]),
    /// for at most `within`, or until `cancel` is set: how long after its
    /// start it loaded. The lines read meanwhile stay to be read with
    /// [`Server::lines`]. On Linux this needs the console ([`Options::console`]).
    pub fn wait_ready(
        &mut self,
        within: Duration,
        cancel: &AtomicBool,
    ) -> Result<Duration, NotReady> {
        let waited = Instant::now();
        let mut seen = 0;
        loop {
            let ended = self.exited().is_some();
            if ended {
                self.catch_up();
            } else if let Some(lines) = &self.lines {
                self.kept.extend(lines.try_iter().filter_map(Heard::line));
            }
            let ready = self.kept[seen..].iter().any(|line| loaded(&line.text));
            let window = self.window_startup();
            if let Some(Err(message)) = window {
                return Err(NotReady::Exited { last_lines: vec![message.into()] });
            }
            if ready || window == Some(Ok(())) {
                let took = self.started.elapsed();
                // (What it printed before, on its other pipe too: the
                // loader's errors come before the module loads, but may
                // be read after.)
                self.catch_up();
                return Ok(took);
            }
            seen = self.kept.len();
            if ended {
                // The caller still gets all the lines. Copy only the tail
                // needed for this error, and only when startup actually failed.
                let mut last: Vec<_> = self.kept[seen.saturating_sub(LAST_LINES)..]
                    .iter()
                    .map(|line| line.text.clone())
                    .collect();
                if self.has_window() {
                    last.extend(
                        self.engine_log.clone().more().into_iter().rev().take(LAST_LINES).rev(),
                    );
                    if last.is_empty() {
                        last.push("the Windows server left no startup log".into());
                    }
                }
                return Err(NotReady::Exited { last_lines: last });
            }
            if cancel.load(Ordering::SeqCst) {
                return Err(NotReady::Cancelled);
            }
            if waited.elapsed() >= within {
                return Err(NotReady::TimedOut);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Types a line into the server's console (`status`, `exit`, NWNX's
    /// `runscript`…).
    pub fn say(&mut self, line: &str) -> io::Result<()> {
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(io::Error::other("the server was started without a console"));
        };
        stdin.write_all(line.trim_end_matches(['\r', '\n']).as_bytes())?;
        stdin.write_all(b"\n")?;
        stdin.flush()
    }

    /// Whether the server has ended, and how.
    pub fn exited(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    /// The server's process id.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Whether stopping the server needed a forced termination.
    pub fn forced_stop(&self) -> bool {
        self.forced
    }

    /// Asks the server to exit on its console, or to close its window
    /// on Windows. If it hasn't ended in `patience`, stops the process.
    /// (All it printed stays to be read with [`Server::lines`].)
    pub fn stop(&mut self, patience: Duration) -> Option<ExitStatus> {
        let status = self.ended_within(patience);
        self.catch_up();
        status
    }

    fn ended_within(&mut self, patience: Duration) -> Option<ExitStatus> {
        if let Some(status) = self.exited() {
            return Some(status);
        }
        if let Some(window) = &mut self.window {
            window.asked_to_stop = true;
        }
        let asked = Instant::now();
        if self.say("exit").is_ok()
            || (self.has_window() && window::ask_to_close(self.id(), patience))
        {
            while asked.elapsed() < patience {
                if let Some(status) = self.exited() {
                    return Some(status);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        if let Some(status) = self.exited() {
            return Some(status);
        }
        self.forced = true;
        let _ = self.child.kill();
        self.child.wait().ok()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Puts a player's character, the file `bic`, as the only one in their
/// folder of the server vault of `user_dir` (`servervault/<public_key>/`,
/// [`cdkey::public_key`]), where a server started with `-servervault 1`
/// gives it to them: the folder's other files are taken away. For a
/// server's folder of Moonglow's own: never the player's. The character's
/// path there.
pub fn place_in_vault(user_dir: &Path, public_key: &str, bic: &Path) -> io::Result<PathBuf> {
    let plain = |c: char| c.is_ascii_alphanumeric();
    if public_key.len() != 8 || !public_key.chars().all(plain) {
        return Err(io::Error::other("not a public CD key"));
    }
    let Some(name) = bic.file_name() else {
        return Err(io::Error::other(format!("{}: not a character's file", bic.display())));
    };
    let dir = user_dir.join("servervault").join(public_key);
    std::fs::create_dir_all(&dir)?;
    for e in std::fs::read_dir(&dir)?.flatten() {
        if e.file_type().is_ok_and(|t| !t.is_dir()) {
            std::fs::remove_file(e.path())?;
        }
    }
    let to = dir.join(name);
    std::fs::copy(bic, &to)?;
    Ok(to)
}

/// Follows a log file as it grows: the whole lines added since the last
/// look.
#[derive(Debug, Clone)]
pub struct Tail {
    path: PathBuf,
    previous: Option<Previous>,
    read: u64,
    partial: Vec<u8>,
}

// A game's log can still be growing when a server starts. Keep just
// enough of its end to distinguish an append from a new log.
#[derive(Debug, Clone)]
struct Previous {
    len: u64,
    modified: std::time::SystemTime,
    end: Vec<u8>,
}

impl Tail {
    pub fn new(path: impl Into<PathBuf>) -> Tail {
        Tail { path: path.into(), previous: None, read: 0, partial: Vec::new() }
    }

    fn before_start(path: PathBuf) -> io::Result<Tail> {
        let mut tail = Self::new(path);
        let mut file = match std::fs::File::open(&tail.path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(tail),
            Err(e) => return Err(e),
        };
        let meta = file.metadata()?;
        let len = meta.len();
        let mut end = vec![0; len.min(512) as usize];
        file.seek(SeekFrom::Start(len - end.len() as u64))?;
        file.read_exact(&mut end)?;
        tail.previous = Some(Previous { len, modified: meta.modified()?, end });
        Ok(tail)
    }

    fn open(&self) -> Option<std::fs::File> {
        let mut file = std::fs::File::open(&self.path).ok()?;
        if let Some(old) = &self.previous {
            let meta = file.metadata().ok()?;
            if meta.len() == old.len && meta.modified().ok()? == old.modified {
                return None;
            }
            if meta.len() > old.len && old.len != 0 {
                file.seek(SeekFrom::Start(old.len - old.end.len() as u64)).ok()?;
                let mut last = [0; 512];
                let bytes = &mut last[..old.end.len()];
                file.read_exact(bytes).ok()?;
                if bytes != old.end {
                    file.rewind().ok()?;
                }
            }
        }
        Some(file)
    }

    /// The lines added since the last look (none while the file isn't
    /// there). A file that became shorter is another file: read from its
    /// start.
    pub fn more(&mut self) -> Vec<String> {
        let Some(mut file) = self.open() else { return Vec::new() };
        if self.previous.take().is_some() {
            self.read = file.stream_position().unwrap_or(0);
        }
        let len = file.metadata().map_or(0, |m| m.len());
        if len < self.read {
            (self.read, self.partial) = (0, Vec::new());
        }
        if len == self.read || file.seek(SeekFrom::Start(self.read)).is_err() {
            return Vec::new();
        }
        let mut added = Vec::new();
        let Ok(n) = file.take(len - self.read).read_to_end(&mut added) else { return Vec::new() };
        self.read += n as u64;
        self.partial.extend_from_slice(&added);
        let Some(end) = self.partial.iter().rposition(|b| *b == b'\n') else { return Vec::new() };
        let rest = self.partial.split_off(end + 1);
        let whole = std::mem::replace(&mut self.partial, rest);
        String::from_utf8_lossy(&whole)
            .lines()
            .map(|l| l.trim_end_matches('\r').to_string())
            .collect()
    }
}

/// The settings of an environment file ([`mg_core::env_file::parse`]).
pub use mg_core::env_file::parse as env_file;

#[cfg(test)]
mod tests {
    use super::*;

    /// The wait for a test's server: a server that answers the game's
    /// query (`BNES`, answered `BNER`) is found; none, or one that answers
    /// something else, is waited for until the time is up.
    #[test]
    fn a_server_is_found_by_the_games_query() {
        use std::net::UdpSocket;
        use std::time::Instant;
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap().to_string();
        let answering = std::thread::spawn(move || {
            let mut buf = [0u8; 64];
            let (n, from) = server.recv_from(&mut buf).unwrap();
            let asked = buf[..n].to_vec();
            server.send_to(b"BNER\x00\x00\x00\x00\x04Test", from).unwrap();
            asked
        });
        assert!(answers(&address, Duration::from_secs(10)));
        let asked = answering.join().unwrap();
        assert_eq!(&asked[..4], b"BNES");
        assert_eq!(asked.len(), 7, "BNES, the asking port, a zero");

        let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = silent.local_addr().unwrap().to_string();
        let began = Instant::now();
        assert!(!answers(&address, Duration::from_millis(700)));
        assert!(began.elapsed() >= Duration::from_millis(700));
        assert!(began.elapsed() < Duration::from_secs(5));
        assert!(!answers("not a host and port", Duration::from_millis(100)));
    }

    #[test]
    fn an_immediate_wrong_answer_does_not_start_a_query_loop() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap().to_string();
        let answering = std::thread::spawn(move || {
            server.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut buf = [0; 16];
            let (_, from) = server.recv_from(&mut buf).unwrap();
            server.send_to(b"wrong", from).unwrap();
            let (_, again) = server.recv_from(&mut buf).unwrap();
            server.send_to(b"BNER", again).unwrap();
        });
        let began = Instant::now();
        assert!(answers(&address, Duration::from_secs(10)));
        assert!(began.elapsed() >= Duration::from_millis(500));
        answering.join().unwrap();
    }

    /// A mark written while a line is half printed is taken out, the line
    /// kept whole; one on a line of its own is no line; a last line with
    /// no end is still given.
    #[test]
    fn a_mark_is_no_line_and_breaks_none() {
        let (read, mut write) = io::pipe().unwrap();
        let (send, heard) = channel();
        read_lines(read, true, Duration::ZERO, send);
        let mark = [MARK, b"\n"].concat();
        write.write_all(b"half").unwrap();
        write.write_all(&mark).unwrap();
        write.write_all(b" a line\n").unwrap();
        write.write_all(&mark).unwrap();
        write.write_all(b"no end").unwrap();
        drop(write);
        let got: Vec<Option<String>> = heard
            .iter()
            .map(|h| {
                h.line().map(|l| {
                    assert!(l.stderr);
                    l.text
                })
            })
            .collect();
        let want = [None, Some("half a line".into()), None, Some("no end".to_string())];
        assert_eq!(got, want);
    }

    /// `stop` and a server that ended leave nothing it printed unread.
    #[cfg(unix)]
    #[test]
    fn what_a_server_printed_last_is_read() {
        let dir = mg_testkit::scratch_dir("mg-serve-printed-last");
        let never = AtomicBool::new(false);
        for run in 0..10 {
            let o = fake(&dir.join(format!("{run}")), "one\\n", "last\\n", 0);
            let mut s = Server::start(&o).unwrap();
            assert!(s.wait_ready(Duration::from_secs(20), &never).is_err());
            let texts: Vec<String> = s.lines().into_iter().map(|l| l.text).collect();
            assert_eq!(texts.len(), 2, "{texts:?}");
            // (Told to exit, it says goodbye on both pipes as it ends.)
            let o = fake(&dir.join(format!("s{run}")), "", "", 0);
            let script = "#!/bin/sh\nread said\nprintf 'bye\\n' >&2\nprintf '%s\\n' \"$said\"\n";
            std::fs::write(&o.server, script).unwrap();
            let mut s = Server::start(&o).unwrap();
            assert!(s.stop(Duration::from_secs(20)).is_some_and(|e| e.success()));
            let mut texts: Vec<String> = s.lines().into_iter().map(|l| l.text).collect();
            texts.sort();
            assert_eq!(texts, ["bye", "exit"]);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_tail_gives_whole_lines_as_they_come() {
        let dir = mg_testkit::scratch_dir("mg-serve-tail");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.txt");
        let mut tail = Tail::new(&path);
        assert!(tail.more().is_empty(), "no file yet");
        std::fs::write(&path, "one\r\ntwo\nthr").unwrap();
        assert_eq!(tail.more(), ["one", "two"]);
        assert!(tail.more().is_empty());
        std::fs::write(&path, "one\r\ntwo\nthree\nfour\n").unwrap();
        assert_eq!(tail.more(), ["three", "four"]);
        // Written anew (a restarted server): read from its start.
        std::fs::write(&path, "again\n").unwrap();
        assert_eq!(tail.more(), ["again"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_server_is_private_unless_asked() {
        let text = |o: &Options| {
            let args = arguments(o, 5121, ["p", "d", "a"]);
            args.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
        };
        let mut o = Options { module: "m".into(), ..Default::default() };
        assert!(text(&o).contains("-publicserver 0"), "{}", text(&o));
        assert!(text(&o).contains("-quiet") && !text(&o).contains("-interactive"));
        assert!(text(&o).contains("-playerpassword p -dmpassword d -adminpassword a"));
        (o.public, o.console) = (true, true);
        o.args = vec!["-maxclients".into(), "2".into()];
        assert!(text(&o).contains("-publicserver 1") && text(&o).contains("-interactive"));
        assert!(text(&o).ends_with("-maxclients 2"));
    }

    #[test]
    fn the_windows_server_gets_only_option_value_pairs() {
        let mut o = Options {
            server: "Game/bin/win32/NWServer.exe".into(),
            user_dir: "My folder".into(),
            module: "chess".into(),
            name: "A test server".into(),
            args: vec!["-maxclients".into(), "14".into()],
            ..Default::default()
        };
        for public in [false, true] {
            for console in [false, true] {
                o.public = public;
                o.console = console;
                let actual = arguments(&o, 4567, ["one", "two", "three"]);
                assert_eq!(
                    actual,
                    [
                        "-userdirectory",
                        "My folder",
                        "-module",
                        "chess",
                        "-port",
                        "4567",
                        "-publicserver",
                        if public { "1" } else { "0" },
                        "-servername",
                        "A test server",
                        "-playerpassword",
                        "one",
                        "-dmpassword",
                        "two",
                        "-adminpassword",
                        "three",
                        "-maxclients",
                        "14"
                    ]
                );
            }
        }
        assert_eq!(logs_dir(&o.server, &o.user_dir), o.user_dir.join("logs"));
        assert_eq!(logs_dir(Path::new("nwserver-linux"), &o.user_dir), o.user_dir.join("logs.0"));
    }

    #[test]
    fn a_trailing_option_cannot_list_a_private_server() {
        for option in ["-publicserver", "-PublicServer", "/PUBLICSERVER", "--publicserver=1"] {
            let o = Options { args: vec![option.into(), "1".into()], ..Default::default() };
            let err = Server::start(&o).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
            assert!(err.to_string().contains("--public"));
        }
    }

    #[test]
    fn an_append_to_a_previous_log_gives_only_the_new_lines() {
        let dir = mg_testkit::scratch_dir("window-log-append");
        let path = dir.join("log");
        let old = "E LoadModule() Failed: old record\n".repeat(60);
        std::fs::write(&path, &old).unwrap();
        let mut tail = Tail::before_start(path.clone()).unwrap();
        assert!(tail.more().is_empty());
        std::fs::write(&path, format!("{old}new line\r\n")).unwrap();
        assert_eq!(tail.more(), ["new line"]);
        let mut tail = Tail::before_start(path.clone()).unwrap();
        std::fs::write(&path, "new file\r\n".repeat(500)).unwrap();
        assert_eq!(tail.more(), vec!["new file"; 500]);
    }

    #[test]
    fn the_windows_server_cannot_use_another_servers_port() {
        let existing = UdpSocket::bind("127.0.0.1:0").unwrap();
        let o = Options {
            server: "nwserver.exe".into(),
            port: Some(existing.local_addr().unwrap().port()),
            ..Default::default()
        };
        let err = Server::start(&o).unwrap_err();
        assert!(
            matches!(err.kind(), io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied),
            "{err}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_window_has_no_pipe_and_both_logs_start_with_this_run() {
        use std::os::unix::fs::PermissionsExt;
        let dir = mg_testkit::scratch_dir("windows-server-without-console");
        let logs = dir.join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        let exe = dir.join("nwserver.exe");
        std::fs::write(&exe, "#!/bin/sh\nexec sleep 60\n").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o700)).unwrap();
        for name in ["nwserverLog1.txt", "nwengineLog.txt"] {
            std::fs::write(logs.join(name), "from the previous run\n").unwrap();
        }
        let mut s = Server::start(&Options {
            user_dir: dir.clone(),
            server: exe,
            module: "chess".into(),
            console: true,
            ..Default::default()
        })
        .unwrap();
        let (mut log, mut engine) = s.tails();
        assert!(s.has_window());
        assert!(s.window_startup().is_none());
        assert!(s.say("status").is_err());
        assert!(s.log().is_empty());
        for tail in [&mut log, &mut engine] {
            assert_eq!(std::fs::read_to_string(&tail.path).unwrap(), "from the previous run\n");
            assert!(tail.more().is_empty());
            std::fs::write(&tail.path, "new run\r\n").unwrap();
            assert_eq!(tail.more(), ["new run"]);
            assert!(tail.more().is_empty());
        }
        assert_eq!(s.log(), "new run\r\n");
        // A stop before the first reply cannot confirm a failure
        // reported by somebody else in the shared engine log.
        std::fs::write(s.log_path(), "[now] Loading Module: chess\n").unwrap();
        std::fs::write(s.engine_log_path(), "E LoadModule() Failed: another game\n").unwrap();
        assert!(s.window_startup().is_none());
        s.stop(Duration::ZERO);
        assert!(s.exited().is_some());
        assert!(s.window_startup().is_none());
    }

    /// A character in the vault: the one file of the player's folder.
    #[test]
    fn a_character_is_placed_alone_in_the_vault() {
        let dir = mg_testkit::scratch_dir("mg-serve-vault");
        std::fs::create_dir_all(&dir).unwrap();
        let bic = dir.join("hero.bic");
        std::fs::write(&bic, b"BIC V3.2").unwrap();
        let user = dir.join("server");
        let old = user.join("servervault/UANPXTFW/old.bic");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, b"old").unwrap();
        let to = place_in_vault(&user, "UANPXTFW", &bic).unwrap();
        assert_eq!(to, user.join("servervault/UANPXTFW/hero.bic"));
        assert_eq!(std::fs::read(&to).unwrap(), b"BIC V3.2");
        let names: Vec<_> = std::fs::read_dir(to.parent().unwrap()).unwrap().flatten().collect();
        assert_eq!(names.len(), 1);
        assert!(bic.is_file(), "the player's file is only read");
        assert!(place_in_vault(&user, "../x", &bic).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A fake server: a shell script that prints `said` (its console)
    /// and `errors` (its standard error), then waits `stay` seconds.
    #[cfg(unix)]
    fn fake(dir: &Path, said: &str, errors: &str, stay: u32) -> Options {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir).unwrap();
        let script = dir.join("nwserver-fake");
        let text = format!(
            "#!/bin/sh\nenv > \"{}\"\nprintf '{errors}' >&2\nprintf '{said}'\nexec sleep {stay}\n",
            dir.join("env.txt").display()
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        Options {
            server: script,
            user_dir: dir.join("user"),
            module: "m".into(),
            console: true,
            ..Default::default()
        }
    }

    /// `wait_ready` hears the module load (the lines before it kept for
    /// the caller, the loader's error among them), gives the last lines of
    /// a server that ended first, times out and is cancelled.
    #[cfg(unix)]
    #[test]
    fn a_server_is_waited_for_until_its_module_loads() {
        let dir = mg_testkit::scratch_dir("mg-serve-wait-ready");
        let never = AtomicBool::new(false);
        let said =
            "Starting NWNX 8193.37-17 [x]\\nServer: Loading module\\nServer: Module loaded\\n";
        // (The loader's error, printed first on the other pipe, is read by
        // the time it returns, however far behind that pipe's reader is:
        // here, half a second, as on a machine under load.)
        let errors = "ERROR: ld.so: no\\n";
        {
            let o = Options {
                errors_lag: Duration::from_millis(500),
                ..fake(&dir.join("a"), said, errors, 5)
            };
            let mut s = Server::start(&o).unwrap();
            let took = s.wait_ready(Duration::from_secs(20), &never).unwrap();
            assert!(took < Duration::from_secs(20));
            let lines = s.lines();
            let texts: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
            assert!(texts.contains(&"Starting NWNX 8193.37-17 [x]"), "{texts:?}");
            assert!(texts.contains(&"Server: Module loaded"), "{texts:?}");
            assert!(lines.iter().any(|l| l.stderr && l.text == "ERROR: ld.so: no"), "{lines:?}");
            assert!(!texts.iter().any(|t| t.contains("mg-serve caught up")), "{texts:?}");
        }
        // A startup failure reports the tail but leaves all lines for the caller.
        let said: Vec<_> = (0..LAST_LINES + 2).map(|i| format!("line {i}")).collect();
        let output = said.join("\\n") + "\\n";
        let mut s = Server::start(&fake(&dir.join("b"), &output, "", 0)).unwrap();
        match s.wait_ready(Duration::from_secs(20), &never) {
            Err(NotReady::Exited { last_lines }) => assert_eq!(last_lines, said[2..]),
            other => panic!("{other:?}"),
        }
        assert_eq!(s.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(), said);
        assert!(s.lines().is_empty());
        // Still loading at the time given; then cancelled.
        let mut s = Server::start(&fake(&dir.join("c"), "loading\\n", "", 30)).unwrap();
        assert_eq!(s.wait_ready(Duration::from_millis(300), &never), Err(NotReady::TimedOut));
        let cancel = AtomicBool::new(true);
        assert_eq!(s.wait_ready(Duration::from_secs(20), &cancel), Err(NotReady::Cancelled));
        assert_eq!(s.lines().iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["loading"]);
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// With a clean environment the server gets what it is given and the
    /// few variables kept, none of the caller's own (cargo's, here; a
    /// builder's webhook address, at home).
    #[cfg(unix)]
    #[test]
    fn a_clean_environment_passes_nothing_of_the_caller_s() {
        let dir = mg_testkit::scratch_dir("mg-serve-clean-env");
        assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some(), "cargo's, in a test");
        let mut o = fake(&dir, "Server: Module loaded\\n", "", 0);
        o.clean_env = true;
        o.env = vec![("NWNX_CORE_SKIP_ALL".into(), "y".into())];
        let mut s = Server::start(&o).unwrap();
        let _ = s.wait_ready(Duration::from_secs(20), &AtomicBool::new(false));
        let env = std::fs::read_to_string(dir.join("env.txt")).unwrap();
        assert!(env.lines().any(|l| l == "NWNX_CORE_SKIP_ALL=y"), "{env}");
        assert!(env.lines().any(|l| l.starts_with("PATH=")), "{env}");
        assert!(!env.contains("CARGO_MANIFEST_DIR"), "{env}");
        // Not asked: the caller's passed on, as before.
        drop(s);
        o.clean_env = false;
        let mut s = Server::start(&o).unwrap();
        let _ = s.wait_ready(Duration::from_secs(20), &AtomicBool::new(false));
        let env = std::fs::read_to_string(dir.join("env.txt")).unwrap();
        assert!(env.contains("CARGO_MANIFEST_DIR"), "{env}");
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn passwords_not_given_are_made_up_and_differ() {
        assert_ne!(secret(5121, 1), secret(5121, 1));
        assert!(secret(5121, 1).len() > 12);
    }

    /// Whether a process is gone (or ended, not yet reaped).
    #[cfg(target_os = "linux")]
    fn gone(pid: u32) -> bool {
        match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Err(_) => true,
            Ok(stat) => stat.rsplit_once(") ").is_some_and(|(_, rest)| rest.starts_with('Z')),
        }
    }

    #[cfg(target_os = "linux")]
    fn within(seconds: u64, done: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(seconds);
        while Instant::now() < deadline {
            if done() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        done()
    }

    /// Started with [`die_with_parent`] from a thread that then ends, a
    /// program is killed: the parent-death signal is the thread's (so a
    /// local run starts its server from the thread that lives as long).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_dies_with_the_thread_that_started_it() {
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let mut c = Command::new("sleep");
            c.arg("60");
            die_with_parent(&mut c);
            send.send(c.spawn().unwrap()).unwrap();
        })
        .join()
        .unwrap();
        let mut child = receive.recv().unwrap();
        let ended = within(10, || gone(child.id()));
        let _ = child.kill();
        let status = child.wait().unwrap();
        assert!(ended, "the program outlived the thread that started it");
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(status.signal(), Some(9), "{status:?}");
    }

    /// What `the_program_dies_with_its_process` runs in a process of its
    /// own: a `sleep` started (with [`die_with_parent`], unless
    /// `MG_DIE_PLAIN` is set), its pid written to `MG_DIE_OUT`, then
    /// waiting to be killed.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn die_with_parent_helper() {
        let Some(out) = std::env::var_os("MG_DIE_OUT") else { return };
        let mut c = Command::new("sleep");
        c.arg("60");
        if std::env::var_os("MG_DIE_PLAIN").is_none() {
            die_with_parent(&mut c);
        }
        let mut child = c.spawn().unwrap();
        std::fs::write(&out, child.id().to_string()).unwrap();
        // (Killed before it ends: this process is.)
        let _ = child.wait();
    }

    /// The process that started a program killed outright (`kill -9`, as a
    /// crash or a session's end would): the program is killed with it.
    /// Without [`die_with_parent`] it would live on (the check shows the
    /// test can fail).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_dies_with_its_process() {
        let dir = mg_testkit::scratch_dir("serve-die-with-parent");
        std::fs::create_dir_all(&dir).unwrap();
        let run = |plain: bool| -> u32 {
            let out = dir.join(if plain { "plain.pid" } else { "dies.pid" });
            let _ = std::fs::remove_file(&out);
            let mut helper = Command::new(std::env::current_exe().unwrap());
            helper.args(["--exact", "tests::die_with_parent_helper", "--ignored", "--nocapture"]);
            helper.env("MG_DIE_OUT", &out).stdout(Stdio::null()).stderr(Stdio::null());
            if plain {
                helper.env("MG_DIE_PLAIN", "1");
            }
            let mut helper = helper.spawn().unwrap();
            assert!(within(30, || std::fs::read_to_string(&out).is_ok_and(|t| !t.is_empty())));
            let pid: u32 = std::fs::read_to_string(&out).unwrap().trim().parse().unwrap();
            helper.kill().unwrap();
            helper.wait().unwrap();
            pid
        };
        let pid = run(false);
        assert!(within(10, || gone(pid)), "the program outlived its process");
        // Without it: alive still, and then stopped here (the pid is the
        // one the helper started, checked by its command line).
        let pid = run(true);
        std::thread::sleep(Duration::from_millis(500));
        let alive = !gone(pid);
        let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        if cmdline.starts_with(b"sleep\0") {
            let target = rustix::process::Pid::from_raw(pid as i32).unwrap();
            let _ = rustix::process::kill_process(target, rustix::process::Signal::KILL);
        }
        assert!(alive, "without the signal the program lives on");
    }
}
