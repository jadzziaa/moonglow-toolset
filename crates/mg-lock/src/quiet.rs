//! The quiet hold: a run that needs the machine to itself (a timing run, a
//! soak) against the ordinary heavy runs (test binaries, the oracle
//! scripts, an orchestrator's suites), `docs/locks.md`.
//!
//! Two lock files in [`folder`], `quiet.lock` and `quiet.gate`, both
//! `flock(2)` (`std::fs::File::lock`, the same family; `flock(1)` in
//! `tools/locks.sh` takes the same files the same way):
//!
//! * An ordinary run takes `quiet.lock` **shared** ([`share`]): ordinary
//!   runs never exclude each other, and all of them exclude a quiet holder.
//!   It passes through the gate first: `quiet.gate` shared while it takes
//!   `quiet.lock`, given back at once.
//! * A quiet run takes `quiet.gate` **exclusive**, then `quiet.lock`
//!   exclusive ([`hold`]), and keeps both. Held, the gate stops new ordinary
//!   runs while the quiet run waits for those already running to end;
//!   without it, test binaries starting one after another could keep a
//!   quiet run waiting for ever (a lock waiting to be exclusive does not
//!   stop new shared takers).
//!
//! The order of the machine's locks is the quiet lock, then the display,
//! then a GPU slot. Nobody upgrades: a process that shares the quiet lock
//! never takes it exclusive ([`hold`] panics, saying so). A test binary
//! shares it for the rest of its run from its first GPU or display hold
//! (and `mg_testkit::nwn_root`, the corpus tests' first call), before
//! anything else is taken.
//!
//! A holder of either kind tells what it starts (`MOONGLOW_LOCKS_HELD` with
//! `quiet` in it, and `quiet-alone` where it is held alone, [`held_by_us`]):
//! a child that shared the lock again would
//! wait at the gate behind a quiet run that waits for the child's parent.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub use crate::common::{SAY_EVERY, WAIT, wait_limit};
use crate::common::{holder_line, minutes, say, wait_for};
use crate::file::FileLock;
use crate::order::held_by_ancestors;
const POLL: Duration = Duration::from_millis(100);
/// How long an ordinary run past the gate waits for the lock: a quiet run
/// just ending can have given back the gate and not yet the lock (the
/// script's `flock -s -w 5`).
const GRACE: Duration = Duration::from_secs(5);

/// The folder of the machine's quiet lock, beside the GPU slots':
/// `$XDG_STATE_HOME/moonglow/locks`, else `~/.local/state/moonglow/locks`
/// (on Windows, under `%LOCALAPPDATA%` without a home). Not moved by
/// `MOONGLOW_ORACLE`: the machine is the machine.
pub fn folder() -> Option<PathBuf> {
    crate::slots::folder().and_then(|gpu| gpu.parent().map(Path::to_path_buf))
}

/// Whether `MOONGLOW_LOCKS_HELD` (a comma list) names `quiet`: an ancestor
/// of this process holds the quiet lock, shared or alone.
pub fn held_by_ancestor() -> bool {
    held_by_ancestors().iter().any(|l| l == "quiet")
}

/// Whether an ancestor holds the quiet lock alone: `MOONGLOW_LOCKS_HELD`
/// names `quiet-alone` too.
fn held_alone_by_ancestor() -> bool {
    held_by_ancestors().iter().any(|l| l == "quiet-alone")
}

/// What [`hold`] and `tools/locks.sh hold quiet` say, refusing, where an
/// ancestor holds the quiet lock and not alone.
pub const NOT_ALONE: &str = "an ancestor shares the quiet lock (MOONGLOW_LOCKS_HELD has quiet, \
     not quiet-alone), and nobody upgrades a lock: put `hold quiet` outside it; nothing was run";

/// The locks a program about to be started is told are held (by this
/// process or its ancestor): `MOONGLOW_LOCKS_HELD`'s with `quiet`, and with
/// `quiet-alone` where this process holds it alone ([`hold`]).
pub fn held_list() -> Vec<String> {
    let mut held = held_by_ancestors();
    let alone = matches!(
        HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref(),
        Some(Held::Alone(_))
    );
    for lock in ["quiet", "quiet-alone"] {
        if (lock == "quiet" || alone) && !held.iter().any(|l| l == lock) {
            held.push(lock.into());
        }
    }
    held
}

/// Tells a program about to be started that the quiet lock is held
/// ([`held_list`]).
pub fn held_by_us(command: &mut Command) -> &mut Command {
    command.env("MOONGLOW_LOCKS_HELD", held_list().join(","))
}

/// The refusal an ordinary run gives when a quiet run keeps the machine
/// past its wait.
pub fn refusal_shared(wait: Duration) -> String {
    format!("the machine is still kept quiet after {}: nothing was run", minutes(wait))
}

/// The refusal a quiet run gives when other runs keep the machine busy past
/// its wait.
pub fn refusal_alone(wait: Duration) -> String {
    format!("the machine is still busy after {}: nothing was run", minutes(wait))
}

fn open(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))
}

/// Who keeps the machine quiet: the quiet holder's line in `quiet.lock`
/// while that run holds the gate still, else the gate's holders' PIDs (a
/// quiet run waiting for the lock has not written its line yet), or
/// "someone".
fn holder(dir: &Path) -> String {
    crate::common::holder(&dir.join("quiet.lock"), &dir.join("quiet.gate"), "someone")
}

fn tried(r: Result<(), TryLockError>, path: &Path) -> Result<bool, String> {
    match r {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(format!("cannot lock {}: {e}", path.display())),
    }
}

/// Shares the quiet lock in `dir`, waiting up to `wait` while a quiet run
/// holds or waits for it; while it waits, `say` is given the line that says
/// so, at once and every `every`. The share lasts until it is dropped
/// (unlocked then, not only closed: a child forked on another thread keeps
/// a copy of the descriptor until its exec). `Err` is the refusal, or why
/// the files can't be used.
pub fn share_in(
    dir: &Path,
    wait: Duration,
    every: Duration,
    say: &mut dyn FnMut(&str),
) -> Result<FileLock, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    let (gate_path, lock_path) = (dir.join("quiet.gate"), dir.join("quiet.lock"));
    let (gate, lock) = (open(&gate_path)?, open(&lock_path)?);
    let line = || {
        format!("waiting for a quiet run to end: held by {}; up to {}", holder(dir), minutes(wait))
    };
    let (start, mut next) = (Instant::now(), Duration::ZERO);
    if wait.is_zero() {
        next = Duration::MAX;
    }
    let mut both = || {
        if !tried(gate.try_lock_shared(), &gate_path)? {
            return Ok(false);
        }
        // (Past the gate, a quiet run holds the lock only while it ends: it
        // has given back the gate and not yet the lock. Shared within
        // [`GRACE`], then the gate given back.)
        let past = Instant::now();
        let took = loop {
            match tried(lock.try_lock_shared(), &lock_path) {
                Ok(false) if past.elapsed() < GRACE => std::thread::sleep(POLL),
                took => break took,
            }
        };
        let _ = gate.unlock();
        took
    };
    match wait_for(start, wait, POLL, every, &mut next, say, &line, &mut both)? {
        true => Ok(FileLock::taken(lock)),
        false => Err(refusal_shared(wait)),
    }
}

/// A quiet hold: the gate and the lock, both exclusive, given back when
/// dropped (or at the process's end).
#[derive(Debug)]
pub struct Quiet {
    gate: File,
    lock: File,
}

impl Quiet {
    /// The gate's and the lock's open files (to keep them across an exec,
    /// as `tools/locks.sh hold quiet` keeps its descriptors).
    pub fn files(&self) -> [&File; 2] {
        [&self.gate, &self.lock]
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        // (Unlocked before the files close: a child spawned on another
        // thread can hold a copy of a descriptor until its exec.)
        let _ = self.lock.unlock();
        let _ = self.gate.unlock();
    }
}

/// Takes the machine alone in `dir`: the gate, then the lock, waiting up to
/// `wait` in all for another quiet run and for the ordinary runs to end;
/// while it waits, `say` is given the line that says so, at once and every
/// `every`. The holder's line goes into `quiet.lock`.
pub fn hold_in(
    dir: &Path,
    wait: Duration,
    every: Duration,
    say: &mut dyn FnMut(&str),
) -> Result<Quiet, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    let (gate_path, lock_path) = (dir.join("quiet.gate"), dir.join("quiet.lock"));
    let (gate, mut lock) = (open(&gate_path)?, open(&lock_path)?);
    let (start, mut next) = (Instant::now(), Duration::ZERO);
    if wait.is_zero() {
        next = Duration::MAX;
    }
    let other = || {
        format!("waiting for a quiet run to end: held by {}; up to {}", holder(dir), minutes(wait))
    };
    let took = wait_for(start, wait, POLL, every, &mut next, say, &other, &mut || {
        tried(gate.try_lock(), &gate_path)
    })?;
    if !took {
        return Err(refusal_alone(wait));
    }
    let busy = || {
        let pids = crate::slots::lock_holders(std::slice::from_ref(&lock_path));
        let runs = match pids.len() {
            0 => "other runs hold it".to_string(),
            1 => format!("1 run holds it: PID {}", pids[0]),
            n => {
                let pids: Vec<String> = pids.iter().map(u32::to_string).collect();
                format!("{n} runs hold it: PIDs {}", pids.join(", "))
            }
        };
        format!("waiting for the machine to be quiet ({runs}); up to {}", minutes(wait))
    };
    let took = wait_for(start, wait, POLL, every, &mut next, say, &busy, &mut || {
        tried(lock.try_lock(), &lock_path)
    })?;
    if !took {
        let _ = gate.unlock();
        return Err(refusal_alone(wait));
    }
    let _ = lock.set_len(0);
    let _ = io::Seek::rewind(&mut lock);
    let _ = writeln!(lock, "{}", holder_line());
    Ok(Quiet { gate, lock })
}

/// What this process holds of the quiet lock, kept to its end.
enum Held {
    /// Taken by an ancestor, or not to be had (no folder): nothing.
    Nothing,
    Shared(#[allow(dead_code)] FileLock),
    Alone(#[allow(dead_code)] Quiet),
    /// Refused once: the later calls give the same refusal at once, not a
    /// wait each.
    Refused(String),
}

static HELD: Mutex<Option<Held>> = Mutex::new(None);

/// Shares the quiet lock for the rest of this process (an ordinary heavy
/// run), waiting up to `MOONGLOW_LOCK_WAIT` seconds (default 30 minutes)
/// while a quiet run holds it, with a line on standard error saying whose
/// it is. Taken once: later calls return at once. Takes nothing where an
/// ancestor holds it, or this process holds it alone. Where the folder
/// can't be had, it says so once and goes on: a test never fails for want
/// of the lock.
///
/// Panics with the refusal when the wait runs out, and at once at each
/// later call (as the display hold does).
pub fn share() {
    let mut held = HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(Held::Refused(why)) = held.as_ref() {
        let why = why.clone();
        drop(held);
        panic!("{why}");
    }
    if held.is_some() {
        return;
    }
    // (Held to the order of the machine's locks: not shared under an
    // ancestor's later lock, a display or a GPU slot it took without it.)
    match crate::order::check("quiet", 10, false, &crate::order::held_by_ancestors()) {
        Err(why) => {
            *held = Some(Held::Refused(why.clone()));
            drop(held);
            panic!("{why}");
        }
        Ok(crate::order::Taking::Held) => {
            *held = Some(Held::Nothing);
            return;
        }
        Ok(crate::order::Taking::Take) => {}
    }
    *held = Some(if let Some(dir) = folder() {
        match share_in(&dir, wait_limit(), SAY_EVERY, &mut |l| say(l)) {
            Ok(file) => Held::Shared(file),
            Err(why) if why.starts_with("the machine is") => {
                *held = Some(Held::Refused(why.clone()));
                drop(held);
                panic!("{why}");
            }
            Err(why) => {
                say(&format!("the quiet lock is not taken: {why}"));
                Held::Nothing
            }
        }
    } else {
        say("the quiet lock is not taken: no home folder for it (XDG_STATE_HOME, HOME)");
        Held::Nothing
    });
}

/// Takes the machine alone for the rest of this process (a timing run),
/// waiting up to `MOONGLOW_LOCK_WAIT` seconds for another quiet run and for
/// the ordinary runs to end, with a line on standard error saying what it
/// waits for. Its own GPU and display holds then share nothing. Taken once.
///
/// Panics where this process already shares the quiet lock (nobody
/// upgrades: two processes doing so would wait for each other), where an
/// ancestor does ([`NOT_ALONE`]; under one that holds it alone, nothing is
/// taken), and with the refusal when the wait runs out.
pub fn hold() {
    let mut held = HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match held.as_ref() {
        Some(Held::Alone(_)) => return,
        Some(Held::Shared(_)) => {
            drop(held);
            panic!(
                "the quiet hold is taken first: call mg_testkit::quiet::hold() before anything \
                 that shares the quiet lock (a GPU or display hold, mg_testkit::nwn_root): \
                 nobody upgrades a lock"
            );
        }
        Some(Held::Nothing | Held::Refused(_)) | None => {}
    }
    if held_by_ancestor() {
        if !held_alone_by_ancestor() {
            drop(held);
            panic!("{NOT_ALONE}");
        }
        *held = Some(Held::Nothing);
        return;
    }
    if let Err(why) = crate::order::check("quiet", 10, true, &crate::order::held_by_ancestors()) {
        drop(held);
        panic!("{why}");
    }
    let Some(dir) = folder() else {
        drop(held);
        panic!("no home folder for the quiet lock (XDG_STATE_HOME, HOME)");
    };
    match hold_in(&dir, wait_limit(), SAY_EVERY, &mut |l| say(l)) {
        Ok(q) => *held = Some(Held::Alone(q)),
        Err(why) => {
            drop(held);
            panic!("{why}");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::Duration;

    use super::{hold_in, refusal_alone, refusal_shared, share_in};

    const CHILD: &str = "MG_QUIET_TEST_CHILD";
    const ORDER_CHILD: &str = "MG_QUIET_TEST_ORDER_CHILD";

    /// The child's side of [`share_and_hold_keep_to_the_order`]: says
    /// what `share` (or `hold`, as the variable says) came to.
    #[test]
    fn the_child_takes_quiet() {
        let Some(how) = std::env::var_os(ORDER_CHILD) else { return };
        let got =
            std::panic::catch_unwind(|| if how == "hold" { super::hold() } else { super::share() });
        let said = match got {
            Ok(()) => "ok".to_string(),
            Err(why) => (why.downcast_ref::<String>().cloned())
                .or_else(|| why.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default(),
        };
        println!("QUIET {said}");
    }

    /// `share` (as `nwn_root` and the GPU hold call it) and `hold` keep to
    /// the order: under an ancestor's display taken without the quiet lock
    /// they refuse, naming the rule, and take nothing; under a test's child
    /// told `quiet,gpu` (mg-testkit-gpu's `Hold::tell`) the share takes
    /// nothing and goes on.
    #[test]
    fn share_and_hold_keep_to_the_order() {
        let dir = scratch("order");
        let took = |how: &str, held: &str| {
            let out = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "quiet::tests::the_child_takes_quiet", "--nocapture"])
                .env(ORDER_CHILD, how)
                .env("MOONGLOW_LOCKS_HELD", held)
                .env("XDG_STATE_HOME", &dir)
                .env("MOONGLOW_LOCK_WAIT", "0")
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.lines().find_map(|l| l.strip_prefix("QUIET ").map(String::from)).unwrap_or(text)
        };
        for how in ["share", "hold"] {
            let said = took(how, "display");
            assert!(said.starts_with("quiet comes before display"), "{how}: {said}");
        }
        assert!(!dir.join("moonglow").exists(), "nothing taken");
        assert_eq!(took("share", "quiet,gpu"), "ok");
        assert_eq!(took("share", ""), "ok");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mg-quiet-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn quick() -> (Duration, Duration) {
        (Duration::from_millis(600), Duration::from_millis(200))
    }

    /// Ordinary runs share it; a quiet run waits for them, saying who.
    #[test]
    fn ordinary_runs_share_and_a_quiet_run_waits_for_them() {
        let dir = scratch("share");
        let a = share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        let b = share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        let mut said = Vec::new();
        let (wait, every) = quick();
        let refused = hold_in(&dir, wait, every, &mut |l| said.push(l.to_string()));
        assert_eq!(refused.unwrap_err(), refusal_alone(wait));
        assert!(!said.is_empty(), "said at first: {said:?}");
        assert!(said[0].starts_with("waiting for the machine to be quiet ("), "{said:?}");
        #[cfg(target_os = "linux")]
        assert!(said[0].contains(&format!("PID {}", std::process::id())), "{said:?}");
        assert!(said[0].ends_with("; up to 0 s"), "{said:?}");
        // (Refused, it gave the gate back: an ordinary run passes.)
        drop(share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap());
        // With no wait, refused at once and said nothing.
        let mut said = Vec::new();
        let refused = hold_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |l| {
            said.push(l.to_string())
        });
        assert_eq!(refused.unwrap_err(), "the machine is still busy after 0 min: nothing was run");
        assert!(said.is_empty(), "{said:?}");
        // A waiting quiet run says it again while it waits (the shares given
        // back once it has, not after a fixed time), and takes it then.
        let (tell, told) = std::sync::mpsc::channel();
        let waiter = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                hold_in(&dir, Duration::from_secs(60), Duration::from_millis(100), &mut |l| {
                    drop(tell.send(l.to_string()))
                })
            })
        };
        let said = crate::slots::tests::said_twice(&told);
        assert!(said[1].starts_with("waiting for the machine to be quiet ("), "{said:?}");
        drop((a, b));
        let q = waiter.join().unwrap().expect("the quiet run, once the shares ended");
        // (On Windows a lock is mandatory: the line can't be read while held.)
        #[cfg(unix)]
        {
            let line = std::fs::read_to_string(dir.join("quiet.lock")).unwrap();
            assert!(line.starts_with(&format!("PID {}, started ", std::process::id())), "{line:?}");
            assert_eq!(line.lines().count(), 1, "{line:?}");
        }
        drop(q);
    }

    /// A quiet run excludes ordinary runs and another quiet run, each told
    /// whose it is, and they take it once it ends.
    /// Past the gate, an ordinary run waits up to [`super::GRACE`] for a
    /// quiet run that has given back the gate and not yet the lock, even
    /// with no wait of its own (as the script's `flock -s -w 5` does).
    #[test]
    fn past_the_gate_a_share_waits_for_a_quiet_run_ending() {
        let dir = scratch("grace");
        std::fs::create_dir_all(&dir).unwrap();
        let lock = std::fs::File::create(dir.join("quiet.lock")).unwrap();
        lock.lock().unwrap();
        let ending = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            drop(lock);
        });
        let start = std::time::Instant::now();
        let shared = share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {});
        assert!(shared.is_ok(), "{shared:?}");
        assert!(start.elapsed() >= Duration::from_millis(400), "{:?}", start.elapsed());
        ending.join().unwrap();
    }

    #[test]
    fn a_quiet_run_keeps_the_others_waiting() {
        let dir = scratch("alone");
        let q = hold_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        let (wait, every) = quick();
        let mut said = Vec::new();
        let refused = share_in(&dir, wait, every, &mut |l| said.push(l.to_string()));
        assert_eq!(refused.unwrap_err(), refusal_shared(wait));
        assert!(said[0].starts_with("waiting for a quiet run to end: "), "{said:?}");
        #[cfg(unix)]
        assert!(said[0].starts_with("waiting for a quiet run to end: held by PID "), "{said:?}");
        assert!(said[0].ends_with("; up to 0 s"), "{said:?}");
        let refused = hold_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {});
        assert_eq!(refused.unwrap_err(), refusal_alone(Duration::ZERO));
        let waiter = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                share_in(&dir, Duration::from_secs(30), Duration::from_secs(30), &mut |_| {})
            })
        };
        std::thread::sleep(Duration::from_millis(300));
        drop(q);
        assert!(waiter.join().unwrap().is_ok());
    }

    /// A quiet run waiting for an ordinary one stops new ordinary runs at
    /// the gate, so a stream of them can't keep it waiting.
    #[test]
    fn a_waiting_quiet_run_comes_before_new_ordinary_runs() {
        let dir = scratch("gate");
        let running = share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        let waiter = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                hold_in(&dir, Duration::from_secs(30), Duration::from_secs(30), &mut |_| {})
            })
        };
        // (Until the waiter holds the gate: a new ordinary run is refused.)
        let start = std::time::Instant::now();
        loop {
            match share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}) {
                Ok(f) => drop(f),
                Err(why) => {
                    assert_eq!(why, refusal_shared(Duration::ZERO));
                    break;
                }
            }
            assert!(start.elapsed().as_secs() < 10, "the waiter never held the gate");
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(running);
        let q = waiter.join().unwrap().expect("the quiet run, once the ordinary one ended");
        drop(q);
        drop(share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap());
    }

    /// The child's side of the next test: shares, then asks to hold alone.
    #[test]
    fn the_child_shares_then_upgrades() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        super::share();
        super::hold();
    }

    /// The child's side of the test after the next: holds it alone, and
    /// prints what it would tell a program it starts.
    #[test]
    fn the_child_holds_alone_and_says_so() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        super::hold();
        println!("held: {}", super::held_list().join(","));
    }

    /// A process that holds it alone tells what it starts so; the shell's
    /// `hold quiet` in there takes nothing, and neither does its own.
    #[test]
    fn a_holder_alone_tells_what_it_starts_so() {
        let state = scratch("told");
        let run = |held: Option<&str>| {
            let mut c = Command::new(std::env::current_exe().unwrap());
            c.args(["--exact", "quiet::tests::the_child_holds_alone_and_says_so", "--nocapture"])
                .env(CHILD, "1")
                .env("XDG_STATE_HOME", &state)
                .env("MOONGLOW_LOCK_WAIT", "0")
                .env_remove("MOONGLOW_LOCKS_HELD");
            if let Some(h) = held {
                c.env("MOONGLOW_LOCKS_HELD", h);
            }
            String::from_utf8_lossy(&c.output().unwrap().stdout).to_string()
        };
        assert!(run(None).contains("held: quiet,quiet-alone"), "{}", run(None));
        let under = run(Some("quiet,quiet-alone,display"));
        assert!(under.contains("held: quiet,quiet-alone,display"), "{under}");
        assert!(!run(Some("quiet,display")).contains("held: "));
    }

    /// Nobody upgrades: a process that shares the lock and asks to hold it
    /// alone panics, naming the rule. An ancestor's hold is not taken again.
    #[test]
    fn a_share_is_never_upgraded_and_an_ancestors_hold_is_not_taken_again() {
        let state = scratch("upgrade");
        let run = |held: Option<&str>| {
            let mut c = Command::new(std::env::current_exe().unwrap());
            c.args(["--exact", "quiet::tests::the_child_shares_then_upgrades", "--nocapture"])
                .env(CHILD, "1")
                .env("XDG_STATE_HOME", &state)
                .env("MOONGLOW_LOCK_WAIT", "0")
                .env_remove("MOONGLOW_LOCKS_HELD");
            if let Some(h) = held {
                c.env("MOONGLOW_LOCKS_HELD", h);
            }
            c.output().unwrap()
        };
        let out = run(None);
        assert!(!out.status.success(), "{out:?}");
        let text = String::from_utf8_lossy(&out.stdout).to_string()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(text.contains("nobody upgrades a lock"), "{text}");
        // Under an ancestor that holds it alone, both take nothing, even
        // with a quiet run holding the lock. Under one that shares it (or
        // says no more than `quiet`), the hold is refused.
        let q = hold_in(
            &state.join("moonglow/locks"),
            Duration::ZERO,
            Duration::from_secs(1),
            &mut |_| {},
        )
        .unwrap();
        for alone in ["quiet,quiet-alone", "display,quiet,quiet-alone"] {
            let out = run(Some(alone));
            assert!(out.status.success(), "{out:?}");
        }
        for shared in ["quiet", "display,quiet", "quiet,display"] {
            let out = run(Some(shared));
            assert!(!out.status.success(), "{out:?}");
            let text = String::from_utf8_lossy(&out.stdout).to_string()
                + &String::from_utf8_lossy(&out.stderr);
            assert!(text.contains(super::NOT_ALONE), "{shared}: {text}");
        }
        drop(q);
    }

    /// A share given back while a child holds a copy of its descriptor (as
    /// a child of another thread does between its fork and its exec) is
    /// given back at once: a quiet run can take the machine. (Closed but
    /// not unlocked, it stayed held while that child lived: CI's macOS
    /// runner refused the quiet run after
    /// `ordinary_runs_share_and_a_quiet_run_waits_for_them` dropped its
    /// shares.)
    #[cfg(unix)]
    #[test]
    fn a_share_is_given_back_while_a_child_holds_a_copy() {
        let dir = scratch("copy");
        let share = share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
        let copy = share.file().try_clone().unwrap();
        let mut child = Command::new("sleep").arg("30").stdin(copy).spawn().unwrap();
        drop(share);
        let q = hold_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {});
        let _ = child.kill();
        let _ = child.wait();
        assert!(q.is_ok(), "{q:?}");
    }

    #[test]
    fn a_started_program_is_told_the_quiet_lock_is_held() {
        let mut c = Command::new("true");
        super::held_by_us(&mut c);
        let env: Vec<_> = c.get_envs().collect();
        let held = env.iter().find(|(k, _)| *k == "MOONGLOW_LOCKS_HELD").and_then(|(_, v)| *v);
        let held = held.unwrap().to_string_lossy().to_string();
        assert!(held.split(',').any(|l| l == "quiet"), "{held}");
    }
}
