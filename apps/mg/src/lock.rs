//! `mg lock`: a command run holding one of the machine's locks
//! (`docs/locks.md`), as `tools/locks.sh` runs one: the quiet lock, the
//! off-screen display, one GPU slot, or any lock file by its name in the order
//! (`mg_lock::order`). The locks are kept across the exec into the command
//! (on Unix), so they last as long as it and what inherits them; what it
//! starts is told what is held (`MOONGLOW_LOCKS_HELD`).

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::Duration;

use mg_lock::common::{SAY_EVERY, say, wait_limit};
use mg_lock::order::{self, Taking};
use mg_lock::slots;

/// Held alone, or shared.
#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// Alone: nobody else holds it meanwhile.
    Hold,
    /// Shared with the others that share it.
    Share,
}

#[derive(clap::Args, Debug)]
pub(crate) struct LockArgs {
    /// `hold` (alone) or `share`.
    #[arg(value_enum)]
    how: How,
    /// The machine's lock: `quiet` (held alone by a timing run, shared by
    /// the ordinary heavy runs), `display` (the off-screen display), or
    /// `gpu` (one GPU slot). The last two require hold and share the
    /// quiet lock first. None with --file.
    lock: Option<String>,
    /// A lock file to take instead, by its --name. Another program's file
    /// is opened to read: nothing is written into it, and it is not made.
    #[arg(long)]
    file: Option<PathBuf>,
    /// The lock file's name, which gives its place in the order of the
    /// machine's locks (quiet, display, rules, plugin, library, gpu); a
    /// name of its own needs --after.
    #[arg(long, requires = "file")]
    name: Option<String>,
    /// For a --name of its own: the lock of the order it comes just after.
    #[arg(long, requires = "name")]
    after: Option<String>,
    /// How many seconds to wait while it is held (default:
    /// MOONGLOW_LOCK_WAIT, else 1800; 0 refuses at once).
    #[arg(long)]
    wait: Option<u64>,
    /// With --file and hold: write the holder's line into the file (`PID
    /// 1234, started ...`), for a file of your own (made if missing).
    #[arg(long, requires = "file")]
    holder_line: bool,
    /// The command to run, after `--`.
    #[arg(last = true, required = true)]
    command: Vec<OsString>,
}

/// What is held for the command, kept until its exec (or its end).
enum Kept {
    Quiet(#[allow(dead_code)] mg_lock::quiet::Quiet),
    Lock(#[allow(dead_code)] mg_lock::file::FileLock),
    Gpu(#[allow(dead_code)] slots::Slot),
}

impl Kept {
    #[cfg(unix)]
    fn files(&self) -> Vec<&std::fs::File> {
        match self {
            Kept::Quiet(q) => q.files().to_vec(),
            Kept::Lock(l) => vec![l.file()],
            Kept::Gpu(slot) => vec![slot.file()],
        }
    }
}

/// A refusal or a mistake in the arguments: said, status 2 (as
/// `tools/locks.sh` refuses).
fn refuse(why: &str) -> ExitCode {
    eprintln!("{why}");
    ExitCode::from(2)
}

/// Shares the quiet lock where no ancestor holds it: what a display or a
/// lock file is taken after. Held to the order like any other: not taken
/// under an ancestor's later lock.
fn share_quiet(
    wait: Duration,
    held: &[String],
    kept: &mut Vec<Kept>,
    taken: &mut Vec<&'static str>,
) -> Result<(), String> {
    if order::check("quiet", order::rank("quiet", None)?, false, held)? == Taking::Held {
        return Ok(());
    }
    let dir = mg_lock::quiet::folder()
        .ok_or("no home folder for the quiet lock (XDG_STATE_HOME, HOME)")?;
    kept.push(Kept::Lock(mg_lock::quiet::share_in(&dir, wait, SAY_EVERY, &mut |l| say(l))?));
    taken.push("quiet");
    Ok(())
}

pub(crate) fn run(a: &LockArgs) -> ExitCode {
    let wait = a.wait.map_or_else(wait_limit, Duration::from_secs);
    let held = order::held_by_ancestors();
    let alone = a.how == How::Hold;
    let mut kept: Vec<Kept> = Vec::new();
    let mut taken: Vec<&'static str> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let took = match (a.lock.as_deref(), &a.file) {
        (Some(_), Some(_)) => return refuse("mg lock: a lock or --file, not both"),
        (None, None) => {
            return refuse("mg lock: which lock: quiet, display, gpu, or --file PATH --name NAME");
        }
        (Some("quiet"), None) => match order::check("quiet", 10, alone, &held) {
            Err(why) => Err(why),
            Ok(Taking::Held) => Ok(()),
            Ok(Taking::Take) => (|| {
                let dir = mg_lock::quiet::folder()
                    .ok_or("no home folder for the quiet lock (XDG_STATE_HOME, HOME)")?;
                if alone {
                    kept.push(Kept::Quiet(mg_lock::quiet::hold_in(
                        &dir,
                        wait,
                        SAY_EVERY,
                        &mut |l| say(l),
                    )?));
                    taken.extend(["quiet", "quiet-alone"]);
                } else {
                    kept.push(Kept::Lock(mg_lock::quiet::share_in(
                        &dir,
                        wait,
                        SAY_EVERY,
                        &mut |l| say(l),
                    )?));
                    taken.push("quiet");
                }
                Ok::<(), String>(())
            })(),
        },
        (Some("display"), None) => {
            if !alone {
                return refuse("mg lock: the display is held alone: `mg lock hold display`");
            }
            let rank = order::rank("display", None).unwrap_or(20);
            match order::check("display", rank, true, &held) {
                Err(why) => Err(why),
                Ok(Taking::Held) => Ok(()),
                Ok(Taking::Take) => (|| {
                    // (The quiet lock first: the order is quiet, display.)
                    share_quiet(wait, &held, &mut kept, &mut taken)?;
                    let dir = mg_lock::display::folder()
                        .ok_or("no home folder for the display lock (MOONGLOW_ORACLE, HOME)")?;
                    kept.push(Kept::Lock(mg_lock::display::take_in(
                        &dir,
                        wait,
                        SAY_EVERY,
                        &mut |l| say(l),
                    )?));
                    taken.insert(0, "display");
                    Ok::<(), String>(())
                })(),
            }
        }
        (Some("gpu"), None) => {
            if !alone {
                return refuse("mg lock: take one GPU slot with `mg lock hold gpu`");
            }
            (|| {
                if order::check("gpu", order::rank("gpu", None)?, true, &held)? == Taking::Held {
                    return Ok(());
                }
                share_quiet(wait, &held, &mut kept, &mut taken)?;
                let dir = slots::folder().ok_or("no state folder for GPU slots")?;
                // A command promised a slot must never run without one.
                let slot = slots::take_in(
                    &dir,
                    slots::count(),
                    wait,
                    slots::SAY_AFTER,
                    slots::SAY_EVERY,
                    &mut |line| say(line),
                )
                .map_err(|e| match e {
                    slots::TakeError::Io(e) => {
                        format!("cannot take a GPU slot in {}: {e}", dir.display())
                    }
                    slots::TakeError::Refused(why) => why,
                })?;
                kept.push(Kept::Gpu(slot));
                taken.insert(0, "gpu");
                Ok(())
            })()
        }
        (Some(other), None) => {
            return refuse(&format!(
                "mg lock: no lock {other:?}: quiet, display, gpu, or --file PATH --name NAME"
            ));
        }
        (None, Some(path)) => {
            let Some(name) = a.name.as_deref() else {
                return refuse("mg lock: --file needs --name, the lock's place in the order");
            };
            if matches!(name, "quiet" | "display" | "gpu") {
                return refuse(&format!(
                    "mg lock: {name} is the machine's own lock: `mg lock hold {name}` without --file"
                ));
            }
            if a.holder_line && !alone {
                return refuse("mg lock: --holder-line is a holder's alone: with hold");
            }
            let ranked = order::rank(name, a.after.as_deref())
                .and_then(|rank| Ok((rank, order::check(name, rank, alone, &held)?)));
            match ranked {
                Err(why) => Err(why),
                Ok((_, Taking::Held)) => Ok(()),
                Ok((rank, Taking::Take)) => (|| {
                    share_quiet(wait, &held, &mut kept, &mut taken)?;
                    let opts = mg_lock::file::Options {
                        alone,
                        wait,
                        every: SAY_EVERY,
                        holder_line: a.holder_line,
                    };
                    kept.push(Kept::Lock(mg_lock::file::take(path, name, &opts, &mut |l| say(l))?));
                    // (Told with its place where it is not of the order:
                    // `ours@45`.)
                    let entry = order::entry(name, rank);
                    if alone {
                        names.push(format!("{entry}-alone"));
                    }
                    names.insert(0, entry);
                    Ok::<(), String>(())
                })(),
            }
        }
    };
    if let Err(why) = took {
        return refuse(&why);
    }
    let mut told: Vec<&str> = names.iter().map(String::as_str).collect();
    told.extend(taken.iter().copied());
    let mut command = Command::new(&a.command[0]);
    command.args(&a.command[1..]);
    if !told.is_empty() {
        command.env("MOONGLOW_LOCKS_HELD", order::told(&told, &held));
    }
    exec(command, &kept, &a.command[0])
}

/// Runs the command in this process's place, the locks' descriptors kept
/// open across the exec (Rust opens files close-on-exec).
#[cfg(unix)]
fn exec(mut command: Command, kept: &[Kept], name: &OsString) -> ExitCode {
    use rustix::io::{FdFlags, fcntl_getfd, fcntl_setfd};
    use std::os::unix::process::CommandExt;
    for file in kept.iter().flat_map(Kept::files) {
        let kept = fcntl_getfd(file)
            .and_then(|flags| fcntl_setfd(file, flags.difference(FdFlags::CLOEXEC)));
        if let Err(e) = kept {
            return refuse(&format!("mg lock: cannot keep a lock across the command's start: {e}"));
        }
    }
    let e = command.exec();
    eprintln!("mg lock: {}: {e}", name.to_string_lossy());
    ExitCode::from(if e.kind() == std::io::ErrorKind::NotFound { 127 } else { 126 })
}

/// Runs the command and waits for it (no exec on Windows: the locks end
/// with this process).
#[cfg(not(unix))]
fn exec(mut command: Command, kept: &[Kept], name: &OsString) -> ExitCode {
    let status = command.status();
    let _ = kept;
    match status {
        Ok(s) => ExitCode::from(s.code().map_or(1, status_byte)),
        Err(e) => {
            eprintln!("mg lock: {}: {e}", name.to_string_lossy());
            ExitCode::from(127)
        }
    }
}

/// A command's exit code as `mg lock`'s own: 0 to 255 as it is, and 1
/// for any other (on Windows a crash is a negative NTSTATUS, such as
/// -1073741819, which is no success).
#[cfg(any(not(unix), test))]
fn status_byte(code: i32) -> u8 {
    u8::try_from(code).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_or_a_code_past_a_byte_is_a_failure() {
        assert_eq!(status_byte(0), 0);
        assert_eq!(status_byte(3), 3);
        assert_eq!(status_byte(255), 255);
        assert_eq!(status_byte(-1073741819), 1);
        assert_eq!(status_byte(-1), 1);
        assert_eq!(status_byte(256), 1);
    }
}
