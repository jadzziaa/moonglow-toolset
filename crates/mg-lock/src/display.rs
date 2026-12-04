//! The machine's lock on the off-screen display (`docs/locks.md`).
//!
//! The game client, Aurora and the display's own restarts each need the
//! off-screen display to themselves: input sent with `xdrive.py` goes to
//! whatever window has focus, and a client's window is found by its title.
//! So one exclusive lock, `flock(2)` on `locks/display.lock` in the oracle's
//! folder (`MOONGLOW_ORACLE`, else `~/.local/share/moonglow-oracle`), covers
//! them all; `tools/locks.sh` takes the same file for the scripts.
//!
//! [`hold`] takes it for the rest of the test binary's run: a batch of client
//! tests reads `DISPLAY` once, and a lock given back between two runs would
//! let another run restart the display under the batch. It is taken
//! before the client's readiness clock starts, and the scripts it starts are
//! told it is held (`MOONGLOW_LOCKS_HELD`, [`held_by_us`]), or they would
//! wait for their own parent.
//!
//! The order of the machine's locks is the display, then a GPU slot
//! (`mg_testkit::gpu`): a test that holds a place on the GPU and waits for
//! the display could wait for a run that waits for its slot. So [`hold`]
//! panics, saying so, when the calling test already holds the GPU: the test
//! takes the display first.

use std::fs::{OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub use crate::common::{SAY_EVERY, WAIT, wait_limit};
use crate::common::{holder_line, minutes, say};
use crate::file::FileLock;

/// The oracle's folder: `MOONGLOW_ORACLE`, else
/// `~/.local/share/moonglow-oracle`.
fn oracle() -> Option<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    set("MOONGLOW_ORACLE").or_else(|| set("HOME").map(|h| h.join(".local/share/moonglow-oracle")))
}

/// The lock's folder, `locks` in the oracle's.
pub fn folder() -> Option<PathBuf> {
    oracle().map(|o| o.join("locks"))
}

/// Whether `MOONGLOW_LOCKS_HELD` (a comma list) names the display: an
/// ancestor of this process holds it.
pub fn held_by_ancestor() -> bool {
    std::env::var("MOONGLOW_LOCKS_HELD").is_ok_and(|v| v.split(',').any(|l| l.trim() == "display"))
}

/// Tells a script about to be started that the display is held (by this
/// process, or by its ancestor): `MOONGLOW_LOCKS_HELD` with `display` in it,
/// and `quiet`, which a display holder shares first
/// (`mg_testkit::quiet`).
pub fn held_by_us(command: &mut Command) -> &mut Command {
    command.env("MOONGLOW_LOCKS_HELD", held_list().join(","))
}

/// The locks [`held_by_us`] tells a script are held: the quiet lock's
/// ([`crate::quiet::held_list`]) and `display`.
pub fn held_list() -> Vec<String> {
    let mut held = crate::quiet::held_list();
    if !held.iter().any(|l| l == "display") {
        held.push("display".into());
    }
    held
}

/// The refusal [`take_in`] gives when the lock stays held past the wait.
pub fn refusal(wait: Duration) -> String {
    format!("the off-screen display is still held after {}: nothing was run", minutes(wait))
}

/// Takes the lock in `dir` (the folder holding `display.lock`), waiting up
/// to `wait`; while it waits, `say` is given the line that says so, at once
/// and every `every`. The holder's line goes into the file. `Err` is the
/// refusal, or why the file can't be used.
pub fn take_in(
    dir: &Path,
    wait: Duration,
    every: Duration,
    say: &mut dyn FnMut(&str),
) -> Result<FileLock, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    let path = dir.join("display.lock");
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let start = Instant::now();
    let mut next = Duration::ZERO;
    loop {
        match file.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(e)) => {
                return Err(format!("cannot lock {}: {e}", path.display()));
            }
        }
        if start.elapsed() >= wait {
            return Err(refusal(wait));
        }
        if start.elapsed() >= next && !wait.is_zero() {
            next = start.elapsed() + every;
            let holder = std::fs::read_to_string(&path)
                .ok()
                .and_then(|t| t.lines().next().map(String::from))
                .filter(|l| !l.is_empty())
                .unwrap_or_else(|| "someone".into());
            say(&format!(
                "waiting for the off-screen display: held by {holder}; up to {}",
                minutes(wait)
            ));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // (Written through this descriptor from its start: the holder's line is
    // the file's only line.)
    let _ = file.set_len(0);
    let _ = io::Seek::rewind(&mut file);
    let _ = writeln!(file, "{}", holder_line());
    Ok(FileLock::taken(file))
}

/// What the process's own hold came to: the file (kept open to the end of
/// the process), or why there is none.
static HELD: Mutex<Option<Result<Option<FileLock>, String>>> = Mutex::new(None);

/// Takes the display for the rest of this process, waiting up to
/// `MOONGLOW_LOCK_WAIT` seconds (default 30 minutes) while another run holds
/// it, with a line on standard error saying whose it is. Taken once: the
/// calls after it return at once, or give the same refusal. Takes nothing
/// where `MOONGLOW_LOCKS_HELD` names the display (an ancestor holds it).
///
/// Panics, naming the rule, when the first call is made by a test that
/// holds a GPU place: the display comes before the GPU (see the module).
pub fn try_hold() -> Result<(), String> {
    let mut held = HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // (Once this process has the display, asking again waits for nothing:
    // a test may hold a GPU place then. Only the first call, which could
    // wait, is held to the order.)
    if held.is_none() {
        assert!(
            !crate::order::gpu_held(),
            "the display is taken before the GPU: call mg_testkit::display::hold() before \
             mg_testkit::gpu::hold() (a test that holds a GPU place and waits for the display \
             can wait for a run that waits for a GPU slot)"
        );
        // (Held to the order of the machine's locks: refused under an
        // ancestor's later lock, as `mg lock` and locks.sh refuse it.)
        let ancestors = crate::order::held_by_ancestors();
        *held = Some(match crate::order::check("display", 20, true, &ancestors) {
            Err(why) => Err(why),
            Ok(crate::order::Taking::Held) => Ok(None),
            Ok(crate::order::Taking::Take) => {
                // (The quiet lock first, shared for the rest of the
                // process: the order is the quiet lock, the display, a
                // GPU slot.)
                crate::quiet::share();
                match folder() {
                    None => {
                        Err("no home folder for the display lock (MOONGLOW_ORACLE, HOME)".into())
                    }
                    Some(dir) => take_in(&dir, wait_limit(), SAY_EVERY, &mut |l| say(l)).map(Some),
                }
            }
        });
    }
    match held.as_ref() {
        Some(Err(why)) => Err(why.clone()),
        _ => Ok(()),
    }
}

/// [`try_hold`], panicking with the refusal: for a test that needs the
/// display and has no better answer.
pub fn hold() {
    if let Err(why) = try_hold() {
        panic!("{why}");
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    #[cfg(unix)]
    use std::io::{BufRead, BufReader};
    use std::path::Path;
    #[cfg(unix)]
    use std::path::PathBuf;
    use std::process::Command;
    #[cfg(unix)]
    use std::process::{Child, Stdio};
    use std::time::Duration;

    #[cfg(unix)]
    use super::refusal;
    use super::{held_by_us, take_in};

    const CHILD: &str = "MG_DISPLAY_TEST_CHILD";
    const ORDER_CHILD: &str = "MG_DISPLAY_TEST_ORDER_CHILD";

    // (The helpers serve the tests that run on Unix alone.)
    #[cfg(unix)]
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mg-display-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// This test binary run again as a separate process that takes the
    /// lock in `dir`, says `READY`, and holds it until its stdin closes.
    #[cfg(unix)]
    fn child(dir: &Path) -> Child {
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "display::tests::the_child_holds_the_display", "--nocapture"])
            .env(CHILD, dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(c.stdout.take().unwrap());
        let mut line = String::new();
        loop {
            line.clear();
            assert!(out.read_line(&mut line).unwrap() > 0, "the child ended before it held");
            if line.trim() == "READY" {
                break;
            }
        }
        std::thread::spawn(move || for _ in out.lines() {});
        c
    }

    #[cfg(unix)]
    fn end(mut c: Child) {
        drop(c.stdin.take());
        assert!(c.wait().unwrap().success());
    }

    /// The child's side: not a test of its own where the variable is unset.
    #[test]
    fn the_child_holds_the_display() {
        let Some(dir) = std::env::var_os(CHILD) else { return };
        let _lock =
            take_in(Path::new(&dir), Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        println!("READY");
        let _ = std::io::stdout().flush();
        let mut rest = String::new();
        let _ = std::io::stdin().read_line(&mut rest);
    }

    // (Unix only: on Windows a lock is mandatory, so the holder's line can't
    // be read while the file is held; the display is Linux's alone anyway.)
    #[cfg(unix)]
    #[test]
    fn the_display_is_exclusive_across_processes_and_says_who_holds_it() {
        let dir = scratch("exclusive");
        let held = child(&dir);
        let pid = held.id();
        // The holder's line: its PID, when it started, its command, its folder.
        let line = std::fs::read_to_string(dir.join("display.lock")).unwrap();
        assert_eq!(line.lines().count(), 1, "{line:?}");
        assert!(line.starts_with(&format!("PID {pid}, started ")), "{line:?}");
        assert!(line.contains("the_child_holds_the_display"), "{line:?}");
        assert!(line.contains(", in /"), "{line:?}");
        // Refused at once with no wait, and after a short one, with the message.
        let mut said = Vec::new();
        let refused = take_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |l| {
            said.push(l.to_string())
        });
        assert_eq!(
            refused.unwrap_err(),
            "the off-screen display is still held after 0 min: nothing was run"
        );
        assert!(said.is_empty(), "a refusal at once is not a wait: {said:?}");
        let wait = Duration::from_secs(1);
        let refused =
            take_in(&dir, wait, Duration::from_millis(300), &mut |l| said.push(l.to_string()));
        assert_eq!(refused.unwrap_err(), refusal(wait));
        assert!(!said.is_empty(), "said at first: {said:?}");
        assert!(
            said[0].starts_with("waiting for the off-screen display: held by PID "),
            "{said:?}"
        );
        assert!(said[0].contains(&format!("PID {pid},")), "{said:?}");
        assert!(said[0].ends_with("; up to 1 s"), "{said:?}");
        // A waiter says it again while it waits (the holder ended once it
        // has, not after a fixed time), and gets it when the holder ends.
        let (tell, told) = std::sync::mpsc::channel();
        let waiter = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                take_in(&dir, Duration::from_secs(60), Duration::from_millis(100), &mut |l| {
                    drop(tell.send(l.to_string()))
                })
            })
        };
        let said = crate::slots::tests::said_twice(&told);
        assert!(said[1].contains(&format!("PID {pid},")), "{said:?}");
        end(held);
        let lock = waiter.join().unwrap().expect("taken once the holder ended");
        let line = std::fs::read_to_string(dir.join("display.lock")).unwrap();
        assert!(line.starts_with(&format!("PID {},", std::process::id())), "{line:?}");
        drop(lock);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The child's side of [`hold_keeps_to_the_order_under_an_ancestors_locks`]:
    /// says what `try_hold` gave.
    #[test]
    fn the_child_tries_the_display() {
        if std::env::var_os(ORDER_CHILD).is_none() {
            return;
        }
        println!("TRIED {:?}", super::try_hold());
    }

    /// `try_hold` keeps to the order as `mg lock` does: under an
    /// ancestor's library lock it refuses at once, taking nothing (the
    /// quiet lock neither); under its display it takes nothing either.
    #[cfg(unix)]
    #[test]
    fn hold_keeps_to_the_order_under_an_ancestors_locks() {
        let dir = scratch("order");
        let tried = |held: &str| {
            let out = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "display::tests::the_child_tries_the_display", "--nocapture"])
                .env(ORDER_CHILD, "1")
                .env("MOONGLOW_LOCKS_HELD", held)
                .env("MOONGLOW_ORACLE", dir.join("oracle"))
                .env("XDG_STATE_HOME", dir.join("state"))
                .env("MOONGLOW_LOCK_WAIT", "0")
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.lines().find_map(|l| l.strip_prefix("TRIED ").map(String::from)).unwrap_or(text)
        };
        let refused = tried("library,quiet");
        assert!(refused.starts_with("Err(\"display comes before library"), "{refused}");
        assert!(!dir.join("state").exists() && !dir.join("oracle").exists(), "nothing taken");
        assert_eq!(tried("display,quiet"), "Ok(())");
        assert!(!dir.join("oracle").exists(), "the ancestor's display: nothing taken");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A test that holds a GPU place and then asks for the display is the
    /// order that could deadlock two runs: it panics, naming the rule.
    /// (That the GPU hold itself sets the flag read here is
    /// mg-testkit-gpu's `hold_marks_the_thread_so_the_display_is_refused_after_it`.)
    #[test]
    fn the_display_is_never_taken_after_the_gpu() {
        crate::order::note_gpu(true);
        let why = std::panic::catch_unwind(super::try_hold).unwrap_err();
        crate::order::note_gpu(false);
        let why = why
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| why.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        assert!(why.contains("the display is taken before the GPU"), "{why}");
    }

    #[test]
    fn a_script_started_under_the_hold_is_told_so() {
        let mut c = Command::new("true");
        held_by_us(&mut c);
        let held = c
            .get_envs()
            .find(|(k, _)| *k == "MOONGLOW_LOCKS_HELD")
            .and_then(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()))
            .unwrap();
        assert!(held.split(',').any(|l| l == "display"), "{held}");
    }

    /// `tools/locks.sh` and this module take the one file: a hold by the
    /// script refuses this side, and the other way round.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_script_and_the_module_share_one_lock() {
        let have = |tool: &str| {
            Command::new(tool).arg("--version").output().is_ok_and(|o| o.status.success())
        };
        if !have("bash") || !have("flock") {
            eprintln!("skipped: no bash or flock(1)");
            return;
        }
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/locks.sh");
        let oracle = scratch("script");
        let run = |wait: &str, held: Option<&str>, argv: &[&str]| {
            let mut c = Command::new(&script);
            c.args(["hold", "display", "--"])
                .args(argv)
                .env("MOONGLOW_ORACLE", &oracle)
                .env("XDG_STATE_HOME", &oracle)
                .env("MOONGLOW_LOCK_WAIT", wait)
                .env_remove("MOONGLOW_LOCKS_HELD");
            if let Some(held) = held {
                c.env("MOONGLOW_LOCKS_HELD", held);
            }
            c
        };
        // The script holds (sleep): another script, with no wait, is refused
        // with the message and status 2, this module is too, and a script told
        // an ancestor holds it runs.
        let mut holder = run("30", None, &["sleep", "30"]).stderr(Stdio::null()).spawn().unwrap();
        let file = oracle.join("locks/display.lock");
        let started = std::time::Instant::now();
        while std::fs::read_to_string(&file).unwrap_or_default().is_empty() {
            assert!(started.elapsed() < Duration::from_secs(60), "the script never took the lock");
            std::thread::sleep(Duration::from_millis(50));
        }
        let line = std::fs::read_to_string(&file).unwrap();
        assert!(line.starts_with(&format!("PID {},", holder.id())), "{line:?}");
        assert!(line.contains(", sleep 30, in /"), "{line:?}");
        let refused = run("0", None, &["echo", "ran"]).output().unwrap();
        assert_eq!(refused.status.code(), Some(2));
        assert!(refused.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&refused.stderr).trim(),
            "the off-screen display is still held after 0 min: nothing was run"
        );
        let waited = run("1", None, &["echo", "ran"]).output().unwrap();
        assert_eq!(waited.status.code(), Some(2));
        let err = String::from_utf8_lossy(&waited.stderr).into_owned();
        assert!(
            err.starts_with(&format!(
                "waiting for the off-screen display: held by PID {},",
                holder.id()
            )),
            "{err}"
        );
        assert!(err.contains("; up to 1 s\n"), "{err}");
        assert!(err.trim_end().ends_with("after 1 s: nothing was run"), "{err}");
        let skipped = run("0", Some("display"), &["echo", "ran"]).output().unwrap();
        assert!(skipped.status.success());
        assert_eq!(String::from_utf8_lossy(&skipped.stdout).trim(), "ran");
        assert_eq!(
            take_in(&oracle.join("locks"), Duration::ZERO, Duration::from_secs(1), &mut |_| {})
                .unwrap_err(),
            "the off-screen display is still held after 0 min: nothing was run"
        );
        // And the child of the holder sees `display` held.
        let _ = holder.kill();
        let _ = holder.wait();
        let seen = run("5", None, &["bash", "-c", "echo $MOONGLOW_LOCKS_HELD"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&seen.stdout).trim(), "display,quiet");
        // (Under a run that holds the machine alone, that too.)
        let held = Some("quiet,quiet-alone");
        let seen = run("5", held, &["bash", "-c", "echo $MOONGLOW_LOCKS_HELD"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&seen.stdout).trim(), "display,quiet,quiet-alone");
        // The module held it: the script is refused.
        let lock =
            take_in(&oracle.join("locks"), Duration::ZERO, Duration::from_secs(1), &mut |_| {})
                .unwrap();
        let refused = run("0", None, &["echo", "ran"]).output().unwrap();
        assert_eq!(refused.status.code(), Some(2));
        drop(lock);
        let _ = std::fs::remove_dir_all(&oracle);
    }

    /// The display's history: one line an event, saying whether the lock
    /// was this run's or an ancestor's, the last 1,000 kept.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_display_history_says_who_held_the_lock() {
        if !Command::new("flock").arg("--version").output().is_ok_and(|o| o.status.success()) {
            eprintln!("skipped: no flock(1)");
            return;
        }
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/locks.sh");
        let oracle = scratch("history");
        let history = oracle.join("locks/display.history");
        let run = |body: &str, held: Option<&str>| {
            let mut c = Command::new("bash");
            c.arg("-c")
                .arg(format!(". '{}'; {body}", script.display()))
                .env("MOONGLOW_ORACLE", &oracle)
                .env("XDG_STATE_HOME", &oracle)
                .env("MOONGLOW_LOCK_WAIT", "5")
                .env_remove("MOONGLOW_LOCKS_HELD");
            if let Some(held) = held {
                c.env("MOONGLOW_LOCKS_HELD", held);
            }
            assert!(c.status().unwrap().success());
        };
        run("mg_lock_display 'a test'; mg_display_history 'headless.sh start: display :9'", None);
        run("mg_display_history 'run-client.sh end: status 0'", Some("display"));
        run("mg_display_history 'headless.sh stop: no session running'", None);
        let text = std::fs::read_to_string(&history).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        // (2026-11-25T18:00:00Z PID 1234: ...)
        assert!(lines[0].len() > 21 && lines[0].as_bytes()[19] == b'Z', "{}", lines[0]);
        assert!(
            lines[0]
                .contains(": headless.sh start: display :9; lock held by this run; called by PID "),
            "{}",
            lines[0]
        );
        assert!(lines[1].contains("; lock held by an ancestor (PID "), "{}", lines[1]);
        assert!(lines[1].contains(", a test, in /"), "{}", lines[1]);
        assert!(lines[2].contains("; lock not held; "), "{}", lines[2]);
        assert!(lines[2].contains("; in /"), "{}", lines[2]);
        // Past 1,200 lines the last 1,000 are kept, the newest last.
        let old: String = (0..1300).map(|n| format!("old {n}\n")).collect();
        std::fs::write(&history, old).unwrap();
        run("mg_display_history 'newest'", None);
        let text = std::fs::read_to_string(&history).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 1000);
        assert_eq!(lines[0], "old 301");
        assert!(lines[999].contains(": newest; lock not held"), "{}", lines[999]);
        let _ = std::fs::remove_dir_all(&oracle);
    }

    /// What starts the headless session (headless.sh) closes the lock's
    /// descriptor first, or the lock would be held for the session's life.
    #[cfg(target_os = "linux")]
    #[test]
    fn descriptors_above_two_are_closed_for_what_outlives_the_hold() {
        if !Command::new("bash").arg("--version").output().is_ok_and(|o| o.status.success()) {
            eprintln!("skipped: no bash");
            return;
        }
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/locks.sh");
        // A descriptor open in the shell (fd 7, as the lock's is) is open in
        // an ordinary child and not in the one `mg_close_extra_fds` ran in.
        let probe = format!(
            ". '{}'; exec 7>/dev/null; exec 12>/dev/null; \
             echo \"plain: $(ls /proc/self/fd | tr '\\n' ' ')\"; \
             ( mg_close_extra_fds; echo \"closed: $(ls /proc/self/fd | tr '\\n' ' ')\" )",
            script.display()
        );
        let out = Command::new("bash").arg("-c").arg(probe).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let fds = |tag: &str| -> Vec<u32> {
            let line = text.lines().find(|l| l.starts_with(tag)).unwrap();
            line[tag.len()..].split_whitespace().filter_map(|n| n.parse().ok()).collect()
        };
        let plain = fds("plain: ");
        assert!(plain.contains(&7) && plain.contains(&12), "{text}");
        let closed = fds("closed: ");
        assert!(!closed.contains(&7) && !closed.contains(&12), "{text}");
    }

    /// `headless.sh start` takes the lock while it launches a session and
    /// gives it back: the session it started (a stand-in for KWin here) has
    /// not inherited the descriptor. A session already running is taken
    /// nothing for, and `stop` takes it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_started_session_does_not_keep_the_lock() {
        use std::os::unix::fs::PermissionsExt;
        let have = |tool: &str| {
            Command::new(tool).arg("--version").output().is_ok_and(|o| o.status.success())
        };
        if !have("bash") || !have("flock") || !have("setsid") {
            eprintln!("skipped: no bash, flock(1) or setsid");
            return;
        }
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools");
        let oracle = scratch("session");
        let bin = oracle.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        // (What KWin's launcher does: runs the program the session is for.)
        let fake = bin.join("dbus-run-session");
        std::fs::write(&fake, "#!/bin/sh\nfor last; do :; done\nDISPLAY=:77 exec \"$last\"\n")
            .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
        let headless = |what: &str, wait: &str| {
            let mut c = Command::new(tools.join("aurora/headless.sh"));
            c.arg(what)
                .env("MOONGLOW_ORACLE", &oracle)
                .env("XDG_STATE_HOME", &oracle)
                .env("MOONGLOW_LOCK_WAIT", wait)
                .env("PATH", &path)
                .env_remove("MOONGLOW_LOCKS_HELD");
            c
        };
        struct Stop<'a>(&'a dyn Fn(&str, &str) -> Command);
        impl Drop for Stop<'_> {
            fn drop(&mut self) {
                let _ = (self.0)("stop", "30").output();
            }
        }
        let _stop = Stop(&headless);
        let out = headless("start", "30").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ":77", "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let free = Command::new(tools.join("locks.sh"))
            .args(["hold", "display", "--", "true"])
            .env("MOONGLOW_ORACLE", &oracle)
            .env("XDG_STATE_HOME", &oracle)
            .env("MOONGLOW_LOCK_WAIT", "0")
            .env_remove("MOONGLOW_LOCKS_HELD")
            .output()
            .unwrap();
        assert!(free.status.success(), "the session kept the lock: {free:?}");
        // With the display held by someone else, a start of the running
        // session still prints it and takes nothing; a stop is refused.
        let lock =
            take_in(&oracle.join("locks"), Duration::ZERO, Duration::from_secs(1), &mut |_| {})
                .unwrap();
        let again = headless("start", "0").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&again.stdout).trim(), ":77", "{again:?}");
        let stop = headless("stop", "0").output().unwrap();
        assert_eq!(stop.status.code(), Some(2), "{stop:?}");
        drop(lock);
    }

    /// A stand-in session for headless.sh: its `dbus-run-session` runs the
    /// session's program on `display`, starts a stand-in Xwayland under
    /// itself where `MG_FAKE_XWAYLAND` is set, and ignores SIGTERM where
    /// `MG_FAKE_TERM` is; a stand-in `xdpyinfo` that opens anything.
    #[cfg(target_os = "linux")]
    struct Fake {
        oracle: PathBuf,
        bin: PathBuf,
        path: String,
    }

    #[cfg(target_os = "linux")]
    impl Fake {
        fn new(name: &str, display: &str) -> Option<Fake> {
            use std::os::unix::fs::PermissionsExt;
            let have = |tool: &str| {
                Command::new(tool).arg("--version").output().is_ok_and(|o| o.status.success())
            };
            if !["bash", "flock", "setsid", "timeout"].iter().all(|t| have(t)) {
                eprintln!("skipped: no bash, flock(1), setsid or timeout");
                return None;
            }
            let oracle = scratch(name);
            let bin = oracle.join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            let write = |name: &str, text: String| {
                let file = bin.join(name);
                std::fs::write(&file, text).unwrap();
                std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
            };
            write(
                "dbus-run-session",
                format!(
                    "#!/bin/sh\nfor last; do :; done\n\
                     if [ -n \"$MG_FAKE_XWAYLAND\" ]; then \"$MG_FAKE_XWAYLAND\" {display} & fi\n\
                     if [ -n \"$MG_FAKE_TERM\" ]; then trap '' TERM; fi\n\
                     DISPLAY={display} exec \"$last\"\n"
                ),
            );
            // (Named Xwayland where the process list shows it: its comm.)
            write(
                "Xwayland",
                "#!/bin/bash\nprintf Xwayland > /proc/$$/comm\nwhile :; do sleep 1; done\n".into(),
            );
            write("xdpyinfo", "#!/bin/sh\nexit 0\n".into());
            let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
            Some(Fake { oracle, bin, path })
        }

        fn headless(&self, args: &[&str]) -> Command {
            let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools");
            let mut c = Command::new(tools.join("aurora/headless.sh"));
            c.args(args)
                .env("MOONGLOW_ORACLE", &self.oracle)
                .env("XDG_STATE_HOME", &self.oracle)
                .env("MOONGLOW_LOCK_WAIT", "30")
                .env("PATH", &self.path)
                .env_remove("MOONGLOW_LOCKS_HELD")
                .env_remove("MG_FAKE_XWAYLAND")
                .env_remove("MG_FAKE_TERM")
                .env_remove("MG_HEADLESS_STOP_WAIT");
            c
        }

        fn state(&self, name: &str) -> String {
            std::fs::read_to_string(self.oracle.join("headless").join(name)).unwrap_or_default()
        }
    }

    #[cfg(target_os = "linux")]
    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = self.headless(&["stop"]).output();
        }
    }

    #[cfg(target_os = "linux")]
    fn alive(pid: u32) -> bool {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// `check` takes only the running session's display, and only where an
    /// Xwayland serving it descends from the session: `:0` is refused
    /// whatever the session says, and a missing `xdpyinfo` is said plainly.
    /// `session.pid` stays one PID (other programs read it), `session.id`
    /// beside it.
    #[cfg(target_os = "linux")]
    #[test]
    fn check_walks_the_xwayland_up_to_the_session() {
        let Some(fake) = Fake::new("check", ":77") else { return };
        let out = fake
            .headless(&["start"])
            .env("MG_FAKE_XWAYLAND", fake.bin.join("Xwayland"))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ":77", "{out:?}");
        let pid = fake.state("session.pid");
        assert!(pid.ends_with('\n') && pid.trim().chars().all(|c| c.is_ascii_digit()), "{pid:?}");
        let pid: u32 = pid.trim().parse().unwrap();
        assert!(alive(pid));
        let id = fake.state("session.id");
        let fields: Vec<&str> = id.split_whitespace().collect();
        assert_eq!(fields.len(), 3, "{id:?}");
        assert_eq!(fields[0], pid.to_string());
        let check = |d: &str| fake.headless(&["check", d]).output().unwrap();
        let ok = check(":77");
        assert!(ok.status.success(), "{ok:?}");
        for (d, said) in [
            (":0", "refusing display :0: it is the desktop's"),
            (":1", "refusing display :1: it is not the running off-screen session's"),
            ("foo", "refusing display foo: not an X display number (:N)"),
        ] {
            let out = check(d);
            assert_eq!(out.status.code(), Some(1), "{d}: {out:?}");
            assert!(String::from_utf8_lossy(&out.stderr).starts_with(said), "{out:?}");
        }
        // Without xdpyinfo on the PATH (the tools the check runs before it
        // linked alone).
        let bare = fake.oracle.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        for tool in ["bash", "cat", "dirname"] {
            let found = std::env::split_paths(&std::env::var_os("PATH").unwrap())
                .map(|d| d.join(tool))
                .find(|p| p.is_file())
                .unwrap();
            std::os::unix::fs::symlink(found, bare.join(tool)).unwrap();
        }
        let out = fake.headless(&["check", ":77"]).env("PATH", &bare).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).starts_with("headless.sh check needs xdpyinfo"),
            "{out:?}"
        );
    }

    /// `session.pid` is what other programs read (TDoD's scripts): one
    /// PID on one line, which `kill -0 "$(cat FILE)"` takes as it is.
    #[cfg(target_os = "linux")]
    #[test]
    fn session_pid_is_one_pid_kill_0_reads() {
        let Some(fake) = Fake::new("session-pid", ":78") else { return };
        let out = fake.headless(&["start"]).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let text = fake.state("session.pid");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 1, "{text:?}");
        assert!(text.ends_with('\n') && !lines[0].is_empty(), "{text:?}");
        assert!(lines[0].chars().all(|c| c.is_ascii_digit()), "{text:?}");
        let file = fake.oracle.join("headless").join("session.pid");
        let kill = Command::new("sh")
            .args(["-c", "kill -0 \"$(cat \"$1\")\"", "sh"])
            .arg(&file)
            .output()
            .unwrap();
        assert!(kill.status.success(), "{kill:?}");
    }

    /// A session running with no `session.id` (one an older headless.sh
    /// started) is not signaled by `stop`: it says so, status 2, and the
    /// files stay.
    #[cfg(target_os = "linux")]
    #[test]
    fn stop_refuses_to_signal_a_session_with_no_identity() {
        let Some(fake) = Fake::new("no-identity", ":79") else { return };
        let out = fake.headless(&["start"]).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let pid: u32 = fake.state("session.pid").trim().parse().unwrap();
        let id_file = fake.oracle.join("headless").join("session.id");
        let id = std::fs::read_to_string(&id_file).unwrap();
        std::fs::remove_file(&id_file).unwrap();
        let out = fake.headless(&["stop"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.contains("was started without an identity"), "{said}");
        assert!(said.contains("it was not signaled"), "{said}");
        assert!(alive(pid), "the session runs on");
        assert_eq!(fake.state("session.pid").trim(), pid.to_string(), "its files stay");
        assert!(!fake.state("display").is_empty());
        // (Its identity given back, the fake's drop stops it.)
        std::fs::write(&id_file, id).unwrap();
    }

    /// An Xwayland serving the display that does not descend from the
    /// session (the desktop's, say) is refused.
    #[cfg(target_os = "linux")]
    #[test]
    fn check_refuses_an_xwayland_not_under_the_session() {
        let Some(fake) = Fake::new("foreign", ":78") else { return };
        let out = fake.headless(&["start"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ":78", "{out:?}");
        let mut foreign = Command::new(fake.bin.join("Xwayland")).arg(":78").spawn().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let out = fake.headless(&["check", ":78"]).output().unwrap();
        // (The test's own child: killed by its PID.)
        let _ = foreign.kill();
        let _ = foreign.wait();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .starts_with("refusing display :78: no Xwayland serving it descends"),
            "{out:?}"
        );
    }

    /// A session.pid whose PID now names another process (used again after
    /// a crash or a reboot) is not the session: check refuses it, start
    /// starts a new one, and stop kills nothing of the other process's, nor
    /// a `sleep infinity` that a stale keeper.pid names.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_stale_session_is_not_running_and_stop_kills_nothing() {
        let Some(fake) = Fake::new("stale", ":79") else { return };
        let mut other = Command::new("sleep").arg("60").spawn().unwrap();
        let mut keeper = Command::new("sleep").arg("infinity").spawn().unwrap();
        let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
        let h = fake.oracle.join("headless");
        let stale = || {
            std::fs::create_dir_all(&h).unwrap();
            std::fs::write(h.join("session.pid"), format!("{}\n", other.id())).unwrap();
            std::fs::write(h.join("session.id"), format!("{} 1 {boot}", other.id())).unwrap();
            std::fs::write(h.join("keeper.pid"), format!("{}\n", keeper.id())).unwrap();
            std::fs::write(h.join("keeper.id"), format!("{} 1 {boot}", keeper.id())).unwrap();
            std::fs::write(h.join("display"), ":79\n").unwrap();
        };
        stale();
        let out = fake.headless(&["check", ":79"]).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(fake.headless(&["stop"]).output().unwrap().status.success());
        assert!(fake.state("session.pid").is_empty());
        stale();
        let out = fake.headless(&["start"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ":79", "{out:?}");
        assert_ne!(fake.state("session.pid").trim(), other.id().to_string());
        assert!(fake.headless(&["stop"]).output().unwrap().status.success());
        let (o, k) = (other.id(), keeper.id());
        let (o_alive, k_alive) = (alive(o), alive(k));
        // (Both the test's own children: killed by their PIDs.)
        let _ = other.kill();
        let _ = keeper.kill();
        let _ = other.wait();
        let _ = keeper.wait();
        assert!(o_alive && k_alive, "stop killed what was not the session's");
    }

    /// `stop` waits for the session to end, so that a start after it does
    /// not meet the dying compositor; one that does not end on SIGTERM is
    /// killed past the wait, and the history says so.
    #[cfg(target_os = "linux")]
    #[test]
    fn stop_waits_for_the_session_and_kills_it_past_the_wait() {
        let Some(fake) = Fake::new("stop-wait", ":80") else { return };
        let out = fake.headless(&["start"]).env("MG_FAKE_TERM", "1").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ":80", "{out:?}");
        let pid: u32 = fake.state("session.pid").trim().parse().unwrap();
        let start = std::time::Instant::now();
        let out = fake.headless(&["stop"]).env("MG_HEADLESS_STOP_WAIT", "1").output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(start.elapsed() >= Duration::from_secs(1), "{:?}", start.elapsed());
        assert!(!alive(pid), "the session outlived stop");
        let history =
            std::fs::read_to_string(fake.oracle.join("locks/display.history")).unwrap_or_default();
        assert!(history.contains("the session did not end in 1 s: killed"), "{history}");
    }

    /// `run-aurora.sh kill` ends Aurora's Wine under a free lock, Aurora's
    /// own hold (`run`'s, kept in Wine: waiting for it would wait for the
    /// Aurora to be ended) or an ancestor's, and never under another run's
    /// hold: refused at once, status 2. (A stand-in `wineserver`.)
    #[cfg(target_os = "linux")]
    #[test]
    fn aurora_is_killed_only_under_its_own_or_a_free_lock() {
        use std::os::unix::fs::PermissionsExt;
        if !Command::new("flock").arg("--version").output().is_ok_and(|o| o.status.success()) {
            eprintln!("skipped: no flock(1)");
            return;
        }
        let oracle = scratch("aurora-kill");
        let bin = oracle.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let mark = oracle.join("killed");
        let fake = bin.join("wineserver");
        std::fs::write(&fake, "#!/bin/sh\necho \"$*\" >> \"$MG_FAKE_MARK\"\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/aurora/run-aurora.sh");
        let kill = |held: Option<&str>| {
            let _ = std::fs::remove_file(&mark);
            let mut c = Command::new(&script);
            c.arg("kill")
                .env("MOONGLOW_ORACLE", &oracle)
                .env("XDG_STATE_HOME", &oracle)
                .env("PATH", &path)
                .env("MG_FAKE_MARK", &mark)
                .env_remove("MOONGLOW_LOCKS_HELD");
            if let Some(h) = held {
                c.env("MOONGLOW_LOCKS_HELD", h);
            }
            let out = c.output().unwrap();
            (out, mark.is_file())
        };
        let (out, killed) = kill(None);
        assert!(out.status.success() && killed, "a free lock: {out:?}");
        let dir = oracle.join("locks");
        let other = take_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        let (out, killed) = kill(None);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(!killed);
        assert!(
            String::from_utf8_lossy(&out.stderr).starts_with(&format!(
                "the off-screen display is held by PID {}, ",
                std::process::id()
            )),
            "{out:?}"
        );
        let (out, killed) = kill(Some("quiet,display"));
        assert!(out.status.success() && killed, "an ancestor's hold: {out:?}");
        drop(other);
        // Aurora's own hold: its holder line is `run`'s.
        let mut own =
            std::fs::OpenOptions::new().append(true).open(dir.join("display.lock")).unwrap();
        own.lock().unwrap();
        own.set_len(0).unwrap();
        writeln!(own, "PID 1, started 09:00:00, run-aurora.sh run, in /").unwrap();
        let (out, killed) = kill(None);
        assert!(out.status.success() && killed, "Aurora's own hold: {out:?}");
        drop(own);
        let _ = std::fs::remove_dir_all(&oracle);
    }
}
