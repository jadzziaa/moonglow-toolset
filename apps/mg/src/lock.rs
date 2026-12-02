//! `mg lock`: a command run holding one of the machine's locks
//! (`docs/locks.md`), as `tools/locks.sh` runs one: the quiet lock, the
//! off-screen display, or any lock file by its name in the order
//! (`mg_lock::order`). The locks are kept across the exec into the command
//! (on Unix), so they last as long as it and what inherits them; what it
//! starts is told what is held (`MOONGLOW_LOCKS_HELD`).

use std::ffi::OsString;
use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::Duration;

use mg_lock::common::{SAY_EVERY, say, wait_limit};
use mg_lock::order::{self, Taking};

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
    /// the ordinary heavy runs) or `display` (the off-screen display, held
    /// alone; shares the quiet lock first). None with --file.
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
    File(#[allow(dead_code)] File),
    Named(#[allow(dead_code)] mg_lock::file::FileLock),
}

impl Kept {
    #[cfg(unix)]
    fn files(&self) -> Vec<&File> {
        match self {
            Kept::Quiet(q) => q.files().to_vec(),
            Kept::File(f) => vec![f],
            Kept::Named(l) => vec![l.file()],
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
    kept.push(Kept::File(mg_lock::quiet::share_in(&dir, wait, SAY_EVERY, &mut |l| say(l))?));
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
            return refuse("mg lock: which lock: quiet, display, or --file PATH --name NAME");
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
                    kept.push(Kept::File(mg_lock::quiet::share_in(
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
                    kept.push(Kept::File(mg_lock::display::take_in(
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
        (Some(other), None) => {
            return refuse(&format!(
                "mg lock: no lock {other:?}: quiet or display, or --file PATH --name NAME"
            ));
        }
        (None, Some(path)) => {
            let Some(name) = a.name.as_deref() else {
                return refuse("mg lock: --file needs --name, the lock's place in the order");
            };
            if matches!(name, "quiet" | "display" | "gpu") {
                return refuse(&format!(
                    "mg lock: {name} is the machine's own lock: `mg lock hold|share {name}` without --file (no gpu)"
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
                    kept.push(Kept::Named(mg_lock::file::take(path, name, &opts, &mut |l| {
                        say(l)
                    })?));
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
        Ok(s) => ExitCode::from(s.code().map_or(1, |c| c.clamp(0, 255) as u8)),
        Err(e) => {
            eprintln!("mg lock: {}: {e}", name.to_string_lossy());
            ExitCode::from(127)
        }
    }
}
