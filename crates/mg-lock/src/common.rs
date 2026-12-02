//! What every lock of the machine shares: the wait, its words, the
//! waiting lines and the holder's line.

use std::io::{self, Write};
use std::process::Command;
use std::time::Duration;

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
}
