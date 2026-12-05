//! What every lock of the machine shares: the wait, its words, the
//! waiting lines and the holder's line.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// How long a run waits by default (`MOONGLOW_LOCK_WAIT` sets it).
pub const WAIT: Duration = Duration::from_secs(30 * 60);
/// How often a waiting run repeats that it waits.
pub const SAY_EVERY: Duration = Duration::from_secs(5 * 60);

/// How long to wait: `MOONGLOW_LOCK_WAIT` seconds (0 refuses at once), else
/// [`WAIT`].
pub fn wait_limit() -> Duration {
    std::env::var("MOONGLOW_LOCK_WAIT")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map_or(WAIT, Duration::from_secs)
}

/// A wait in words, as `tools/locks.sh` says it: minutes, as the default
/// is ("30 min", "0 min"), and seconds for a short one set by hand ("5 s").
pub fn minutes(d: Duration) -> String {
    if d.is_zero() || d >= Duration::from_secs(60) {
        format!("{} min", d.as_secs() / 60)
    } else {
        format!("{} s", d.as_secs())
    }
}

/// Writes a line to standard error the way libtest lets through: its
/// output capture takes only the print macros, so a test's waiting line
/// would otherwise be hidden until the test ended.
pub fn say(line: &str) {
    let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
}

/// The one wait of every lock: tries `take` until it takes or `wait` has
/// passed since `start`, every `poll`. While it waits (never with no
/// wait), `say` is given `line()` once `next` has passed, and again every
/// `every` after (`next` is kept by the caller, for a wait in two steps).
#[allow(clippy::too_many_arguments)]
pub fn wait_for(
    start: Instant,
    wait: Duration,
    poll: Duration,
    every: Duration,
    next: &mut Duration,
    say: &mut dyn FnMut(&str),
    line: &dyn Fn() -> String,
    take: &mut dyn FnMut() -> Result<bool, String>,
) -> Result<bool, String> {
    loop {
        if take()? {
            return Ok(true);
        }
        if start.elapsed() >= wait {
            return Ok(false);
        }
        if start.elapsed() >= *next {
            *next = start.elapsed() + every;
            say(&line());
        }
        std::thread::sleep(poll);
    }
}

/// Who holds lock file `lock`, for a waiting line: the holder's line in
/// `line_file` where the process it names has `lock` open still, else the
/// holders' PIDs from /proc/locks ("PID 1234", "PIDs 1234, 5678"), else
/// `nobody`: a line left by a holder that has ended is never shown as a
/// holder. (A shell holder takes its lock through `flock`, whose own PID
/// /proc/locks gives, so the line's process is asked for its descriptor,
/// not looked for there.) Where /proc can't be read (not Linux), the line
/// as it is.
pub fn holder(line_file: &Path, lock: &Path, nobody: &str) -> String {
    let line = std::fs::read_to_string(line_file)
        .ok()
        .and_then(|t| t.lines().next().map(String::from))
        .filter(|l| !l.is_empty());
    let pid_of = |l: &str| {
        l.strip_prefix("PID ").and_then(|r| r.split(',').next()).and_then(|p| p.parse().ok())
    };
    match line {
        Some(l) if !cfg!(target_os = "linux") => l,
        Some(l) if pid_of(&l).is_some_and(|p: u32| crate::slots::has_file_open(p, lock)) => l,
        _ => {
            let pids = crate::slots::lock_holders(&[PathBuf::from(lock)]);
            if pids.is_empty() {
                return nobody.to_string();
            }
            let words: Vec<String> = pids.iter().map(u32::to_string).collect();
            format!("PID{} {}", if pids.len() == 1 { "" } else { "s" }, words.join(", "))
        }
    }
}

/// The holder's line written into a lock file:
/// `PID 1234, started 09:12:05, <command>, in <cwd>` (the time of day in
/// UTC, said so, where `date` can't give the local one).
pub fn holder_line() -> String {
    let command: Vec<String> = std::env::args().collect();
    let cwd = std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default();
    let started = Command::new("date")
        .arg("+%T")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(utc_time);
    format!("PID {}, started {started}, {}, in {cwd}", std::process::id(), command.join(" "))
}

fn utc_time() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
        % 86_400;
    format!("{:02}:{:02}:{:02} UTC", secs / 3600, secs / 60 % 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_are_said_as_the_script_says_them() {
        assert_eq!(minutes(Duration::ZERO), "0 min");
        assert_eq!(minutes(Duration::from_secs(5)), "5 s");
        assert_eq!(minutes(Duration::from_secs(1800)), "30 min");
        let line = holder_line();
        assert!(line.starts_with(&format!("PID {}, started ", std::process::id())), "{line}");
        assert!(line.contains(", in "), "{line}");
    }

    /// A holder's line is shown only while the process it names holds the
    /// lock: a line left behind by a holder that has ended gives the PIDs
    /// that hold it now, or the word for nobody.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_stale_holder_line_is_not_shown_as_a_holder() {
        let dir = std::env::temp_dir().join(format!("mg-lock-holder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("display.lock");
        std::fs::write(&path, "PID 1, started 09:00:00, gone, in /\n").unwrap();
        assert_eq!(holder(&path, &path, "someone"), "someone", "held by nobody");
        let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.lock().unwrap();
        let me = std::process::id();
        assert_eq!(holder(&path, &path, "someone"), format!("PID {me}"), "a stale line");
        std::fs::write(&path, format!("PID {me}, started 09:00:00, here, in /\n")).unwrap();
        assert!(holder(&path, &path, "someone").ends_with("here, in /"));
        drop(file);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
