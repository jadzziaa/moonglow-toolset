//! Any lock file, held alone or shared, by its name in the order
//! ([`crate::order`]): TDoD's library lock, for one, which Moonglow
//! Client's runs share (`mg lock share --file PATH --name library`).
//!
//! A file that is another program's is its owner's: nothing is written
//! into it, and it is not made where it is missing (it is opened to read,
//! which is all `flock` needs). A holder's line is written only where
//! asked ([`Options::holder_line`]), into a file the caller owns.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::common::{holder_line, minutes};

const POLL: Duration = Duration::from_millis(200);

/// How a lock file is taken.
#[derive(Debug, Clone)]
pub struct Options {
    /// Alone (`hold`), else shared (`share`).
    pub alone: bool,
    /// How long to wait while it is held (0: refuse at once).
    pub wait: Duration,
    /// How often a wait is said again.
    pub every: Duration,
    /// Write the holder's line into the file (`PID 1234, started ...`):
    /// for a file the caller owns, held alone. It is then made if missing.
    pub holder_line: bool,
}

/// A lock file held, given back when dropped.
#[derive(Debug)]
pub struct FileLock {
    file: File,
}

impl FileLock {
    /// A lock already taken on `file`, given back when dropped.
    pub(crate) fn taken(file: File) -> FileLock {
        FileLock { file }
    }

    /// The open file the lock is on (to keep it across an exec).
    pub fn file(&self) -> &File {
        &self.file
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        // (Unlocked before the file closes: a child spawned on another
        // thread can hold a copy of the descriptor until its exec.)
        let _ = self.file.unlock();
    }
}

/// The refusal past the wait.
pub fn refusal(name: &str, path: &Path, wait: Duration) -> String {
    format!("{name} ({}) is still held after {}: nothing was run", path.display(), minutes(wait))
}

/// Who holds `path`, from /proc/locks: "PIDs 1234, 5678", else "other
/// runs".
fn holders(path: &Path) -> String {
    let pids = crate::slots::lock_holders(&[PathBuf::from(path)]);
    if pids.is_empty() {
        "other runs".into()
    } else {
        let pids: Vec<String> = pids.iter().map(u32::to_string).collect();
        format!("PID{} {}", if pids.len() == 1 { "" } else { "s" }, pids.join(", "))
    }
}

/// Takes lock file `path` (lock `name`, for what is said), waiting up to
/// `opts.wait` while it is held otherwise than it can be shared, saying so
/// through `say` at once and every `opts.every`. `Err` is the refusal, or
/// why the file can't be used. The order is the caller's to check
/// ([`crate::order::check`]).
pub fn take(
    path: &Path,
    name: &str,
    opts: &Options,
    say: &mut dyn FnMut(&str),
) -> Result<FileLock, String> {
    let file = if opts.holder_line {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
        }
        OpenOptions::new().create(true).truncate(false).read(true).write(true).open(path)
    } else {
        OpenOptions::new().read(true).open(path)
    }
    .map_err(|e| {
        format!(
            "cannot open {} for {name}: {e} (a lock file of another program's is taken as its \
             owner made it)",
            path.display()
        )
    })?;
    let start = Instant::now();
    let mut next = Duration::ZERO;
    loop {
        let tried = if opts.alone { file.try_lock() } else { file.try_lock_shared() };
        match tried {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(e)) => {
                return Err(format!("cannot lock {}: {e}", path.display()));
            }
        }
        if start.elapsed() >= opts.wait {
            return Err(refusal(name, path, opts.wait));
        }
        if start.elapsed() >= next {
            next = start.elapsed() + opts.every;
            say(&format!(
                "waiting for {name} ({}): held by {}; up to {}",
                path.display(),
                holders(path),
                minutes(opts.wait)
            ));
        }
        std::thread::sleep(POLL);
    }
    let mut lock = FileLock { file };
    if opts.holder_line && opts.alone {
        // (Through this descriptor, from its start: the line is the file's
        // only one.)
        let _ = lock.file.set_len(0);
        let _ = lock.file.rewind();
        let _ = writeln!(lock.file, "{}", holder_line());
    }
    Ok(lock)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mg-lock-file-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn opts(alone: bool, wait_ms: u64) -> Options {
        Options {
            alone,
            wait: Duration::from_millis(wait_ms),
            every: Duration::from_secs(60),
            holder_line: false,
        }
    }

    // (Two opens of a file in one process are two locks, as two
    // processes' are: flock belongs to the open file.)
    #[test]
    fn a_hold_excludes_others_and_shares_go_together() {
        let dir = scratch("modes");
        let path = dir.join("library.lock");
        std::fs::write(&path, "theirs\n").unwrap();
        let a = take(&path, "library", &opts(false, 0), &mut |_| {}).unwrap();
        let b = take(&path, "library", &opts(false, 0), &mut |_| {}).unwrap();
        let start = Instant::now();
        let refused =
            take(&path, "library", &opts(true, 0), &mut |_| panic!("no wait said")).unwrap_err();
        // (At once: a loaded runner is slow, not that slow.)
        assert!(start.elapsed() < Duration::from_secs(10));
        assert_eq!(refused, refusal("library", &path, Duration::ZERO));
        drop((a, b));
        let held = take(&path, "library", &opts(true, 0), &mut |_| {}).unwrap();
        let mut said = Vec::new();
        let refused = take(&path, "library", &opts(false, 300), &mut |l| said.push(l.to_string()));
        assert!(refused.unwrap_err().ends_with("is still held after 0 s: nothing was run"));
        assert_eq!(said.len(), 1, "{said:?}");
        let words = format!("waiting for library ({}): held by ", path.display());
        assert!(said[0].starts_with(&words), "{said:?}");
        if cfg!(target_os = "linux") {
            assert!(said[0].contains(&format!("PID {}", std::process::id())), "{said:?}");
        }
        drop(held);
        // Nothing written into a file of another program's.
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "theirs\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_is_made_only_for_a_holder_line() {
        let dir = scratch("missing");
        let path = dir.join("sub/ours.lock");
        let why = take(&path, "ours", &opts(true, 0), &mut |_| {}).unwrap_err();
        assert!(why.starts_with("cannot open"), "{why}");
        assert!(!path.exists());
        let o = Options { holder_line: true, ..opts(true, 0) };
        let held = take(&path, "ours", &o, &mut |_| {}).unwrap();
        // (Read once it is let go: Windows refuses a read of a locked file.)
        drop(held);
        let line = std::fs::read_to_string(&path).unwrap();
        assert!(line.starts_with(&format!("PID {}, started ", std::process::id())), "{line}");
        assert_eq!(line.lines().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
