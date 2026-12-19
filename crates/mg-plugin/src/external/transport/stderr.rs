//! What a program says on its standard error: read to its end, so that a
//! full pipe never stops the program, and kept up to a limit for the log.

use std::io::Read;
use std::sync::{Mutex, MutexGuard};

/// The most bytes kept for the log over a job.
pub(super) const MOST_KEPT: usize = 256 * 1024;

/// The most bytes of the last line shown in an error.
const MOST_LAST: usize = 400;

/// What has been said and not yet logged.
#[derive(Debug, Default)]
pub(super) struct Said(Mutex<Text>);

#[derive(Debug, Default)]
struct Text {
    /// Not yet logged.
    pending: Vec<u8>,
    /// Bytes kept so far, of [`MOST_KEPT`].
    kept: usize,
    /// Bytes left out past that.
    left_out: usize,
    /// The end of all that was said, kept or not.
    tail: Vec<u8>,
}

impl Said {
    /// Reads `pipe` to its end.
    pub(super) fn read(&self, mut pipe: impl Read) {
        let mut chunk = [0; 8 * 1024];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => return,
                Ok(n) => self.add(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return,
            }
        }
    }

    fn add(&self, bytes: &[u8]) {
        let mut text = self.lock();
        let keep = bytes.len().min(MOST_KEPT - text.kept);
        text.pending.extend_from_slice(&bytes[..keep]);
        text.kept += keep;
        text.left_out += bytes.len() - keep;
        text.tail.extend_from_slice(bytes);
        let past = text.tail.len().saturating_sub(MOST_LAST);
        text.tail.drain(..past);
    }

    /// The lines said since the last time; at the `end`, the one begun too,
    /// and how much was left out.
    pub(super) fn take_lines(&self, end: bool) -> Vec<String> {
        let mut text = self.lock();
        let whole = match text.pending.iter().rposition(|b| *b == b'\n') {
            _ if end => text.pending.len(),
            Some(at) => at + 1,
            None => 0,
        };
        let taken: Vec<u8> = text.pending.drain(..whole).collect();
        let mut lines: Vec<String> = String::from_utf8_lossy(&taken).lines().map(plain).collect();
        if end && text.left_out > 0 {
            lines.push(format!("({} more bytes were not logged)", text.left_out));
            text.left_out = 0;
        }
        lines
    }

    /// The last line with anything in it (a Python traceback's says what
    /// went wrong).
    pub(super) fn last_line(&self) -> Option<String> {
        let tail = self.lock().tail.clone();
        let tail = String::from_utf8_lossy(&tail);
        tail.lines().map(plain).rfind(|l| !l.trim().is_empty())
    }

    /// (Nothing here leaves the text half changed, so a lock whose holder
    /// panicked is as good as any.)
    fn lock(&self) -> MutexGuard<'_, Text> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// A line without control characters (a terminal's colors).
fn plain(line: &str) -> String {
    line.chars().filter(|c| *c == '\t' || !c.is_control()).collect()
}
