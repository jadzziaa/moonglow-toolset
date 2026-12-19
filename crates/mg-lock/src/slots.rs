//! The GPU slots of the machine: the cap on open devices across test
//! binaries.
//!
//! [`crate::gpu`] caps the devices of one process. Several test binaries (and
//! several worktrees' test runs) at once would add those caps up, so each
//! test also takes one slot of the machine: an advisory lock (`flock(2)`;
//! `std::fs::File::lock`, the same on Windows and macOS) on one of the files
//! `gpu/0` to `gpu/N-1` in [`folder`], N being [`crate::gpu::places`]. A
//! slot belongs to the open file, so it ends with the test, or with the
//! process if that is killed. Any other program may take the same files the
//! same way (`docs/locks.md`).
//!
//! The files are made when first needed and never deleted: deleting a lock
//! file would split it into two locks. A lock cannot wait for "any of N", so
//! a taker tries the slots and polls while they are all held.
//!
//! Where the folder cannot be made or opened (no home, a read-only disk), the
//! hold says so once and goes on with the process's own places alone: a
//! test never fails for want of a slot.

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::time::{Duration, Instant};

use crate::common::wait_for;

/// How long a taker waits before it says so, and how often it repeats it.
pub const SAY_AFTER: Duration = Duration::from_secs(10);
pub const SAY_EVERY: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);

/// A machine slot, given back when dropped.
#[derive(Debug)]
pub struct Slot {
    file: File,
}

impl Slot {
    /// The descriptor to keep across an exec into the slot's command.
    #[cfg(unix)]
    pub fn file(&self) -> &File {
        &self.file
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // Unlocked before the file is closed: a child spawned on another
        // thread can hold a copy of the descriptor until its exec, and the
        // lock belongs to the open file, not to this descriptor.
        let _ = self.file.unlock();
    }
}

/// The folder of the slot files: `$XDG_STATE_HOME/moonglow/locks/gpu`, else
/// `~/.local/state/moonglow/locks/gpu` (on Windows, under `%LOCALAPPDATA%`
/// without a home). Not moved by `MOONGLOW_ORACLE`: the GPU belongs to the
/// machine. `None` where there is no such place.
pub fn folder() -> Option<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let state = set("XDG_STATE_HOME")
        .or_else(|| set("HOME").map(|h| h.join(".local/state")))
        .or_else(|| set("LOCALAPPDATA"))?;
    Some(state.join("moonglow/locks/gpu"))
}

pub use crate::common::say;

/// How many GPU places a test binary has, and slots the machine:
/// `MG_TEST_GPUS`, else 4 (also for 0, and for what doesn't read as a
/// number).
pub fn count() -> usize {
    count_of(std::env::var("MG_TEST_GPUS").ok().as_deref())
}

fn count_of(set: Option<&str>) -> usize {
    set.and_then(|v| v.parse().ok()).filter(|&n: &usize| n > 0).unwrap_or(4)
}

/// Whether an ancestor holds a GPU slot for this process (`gpu` in
/// `MOONGLOW_LOCKS_HELD`: a test's child it waits on, told so).
pub fn held_by_ancestor() -> bool {
    crate::order::held_by_ancestors().iter().any(|l| l == "gpu")
}

/// Takes a free slot of `0..n` in `dir` if there is one.
pub fn try_take_in(dir: &Path, n: usize) -> io::Result<Option<Slot>> {
    std::fs::create_dir_all(dir)?;
    for i in 0..n {
        let file = open(dir, i)?;
        match file.try_lock() {
            Ok(()) => return Ok(Some(Slot { file })),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(e)) => return Err(e),
        }
    }
    Ok(None)
}

fn open(dir: &Path, i: usize) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(i.to_string()))
}

/// Why no slot was taken: the folder can't be used, or they all stayed held
/// past the wait (the refusal).
#[derive(Debug)]
pub enum TakeError {
    Io(io::Error),
    Refused(String),
}

impl From<io::Error> for TakeError {
    fn from(e: io::Error) -> TakeError {
        TakeError::Io(e)
    }
}

/// Who holds slots `0..n` of `dir`, as the waiting line and the refusal say
/// it: "4 held" or "4 held: PIDs 1234, 5678".
fn held_words(dir: &Path, n: usize) -> String {
    let pids = holders(dir, n);
    if pids.is_empty() {
        format!("{n} held")
    } else {
        let pids: Vec<String> = pids.iter().map(u32::to_string).collect();
        format!("{n} held: PIDs {}", pids.join(", "))
    }
}

/// The refusal past the wait: `all GPU slots are still held after 30 min
/// (4 held: PIDs 1234): nothing was run`.
pub fn refusal(wait: Duration, held: &str) -> String {
    format!(
        "all GPU slots are still held after {} ({held}): nothing was run",
        crate::common::minutes(wait)
    )
}

/// Takes a slot of `0..n` in `dir`, waiting up to `wait` while they are all
/// held (other processes' slots: a process's own tests wait for its places
/// first); after `first` it says so through `say`, and again every `every`.
/// Past the wait, the refusal ([`refusal`]); with no wait, at once.
pub fn take_in(
    dir: &Path,
    n: usize,
    wait: Duration,
    first: Duration,
    every: Duration,
    say: &mut dyn FnMut(&str),
) -> Result<Slot, TakeError> {
    let (mut slot, mut failed) = (None, None);
    let line = || format!("waiting for a GPU slot ({})", held_words(dir, n));
    let mut once = || match try_take_in(dir, n) {
        Ok(taken) => {
            slot = taken;
            Ok(slot.is_some())
        }
        Err(e) => {
            failed = Some(e);
            Err(String::new())
        }
    };
    let mut next = first;
    let took = wait_for(Instant::now(), wait, POLL, every, &mut next, say, &line, &mut once);
    match (took, slot, failed) {
        (_, _, Some(e)) => Err(TakeError::Io(e)),
        (_, Some(slot), _) => Ok(slot),
        _ => Err(TakeError::Refused(refusal(wait, &held_words(dir, n)))),
    }
}

/// The processes holding slots `0..n` of `dir`.
fn holders(dir: &Path, n: usize) -> Vec<u32> {
    let paths: Vec<PathBuf> = (0..n).map(|i| dir.join(i.to_string())).collect();
    lock_holders(&paths)
}

/// The processes holding a lock (shared or exclusive) on any of `paths`,
/// from `/proc/locks` on Linux; none elsewhere or where it can't be read.
///
/// `/proc/locks` names a file by its device and inode, but its device is
/// the file system's, which `stat` does not always give (btrfs gives a
/// subvolume's own: on the development machine's `/home`, 0:55 against
/// /proc/locks's 0:35). So the inode picks the candidates, and a candidate
/// is kept only where one of its descriptors is the file itself (its
/// `/proc/PID/fd` link, whose `stat` is the file's): an inode of another
/// file system, which the same number can be, names nobody. Only what the
/// waiting lines say comes of it, never who gets the lock.
pub fn lock_holders(paths: &[PathBuf]) -> Vec<u32> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;
        let files: Vec<(u64, u64)> = paths
            .iter()
            .filter_map(|p| std::fs::metadata(p).ok())
            .map(|m| (m.dev(), m.ino()))
            .collect();
        let inodes: Vec<u64> = files.iter().map(|f| f.1).collect();
        let Ok(locks) = std::fs::read_to_string("/proc/locks") else { return Vec::new() };
        let mut pids = candidates(&locks, &inodes);
        pids.retain(|&pid| has_open(pid, &files));
        pids
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = paths;
        Vec::new()
    }
}

/// Whether process `pid` has a descriptor open on `path` (false where it
/// can't be told: not Linux, or no such file).
pub(crate) fn has_file_open(pid: u32, path: &Path) -> bool {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).is_ok_and(|m| has_open(pid, &[(m.dev(), m.ino())]))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (pid, path);
        false
    }
}

/// The PIDs `/proc/locks` (its text) gives as holding an flock on a file
/// of one of `inodes`, sorted, each once.
#[cfg(target_os = "linux")]
fn candidates(locks: &str, inodes: &[u64]) -> Vec<u32> {
    let mut pids: Vec<u32> = Vec::new();
    for line in locks.lines() {
        // `1: FLOCK  ADVISORY  WRITE 1234 08:02:5678 0 EOF` (a waiting
        // taker has `->` before FLOCK: not a holder).
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 6 || f[1] != "FLOCK" {
            continue;
        }
        let on_ours = f[5]
            .rsplit(':')
            .next()
            .and_then(|i| i.parse::<u64>().ok())
            .is_some_and(|i| inodes.contains(&i));
        if let (true, Ok(pid)) = (on_ours, f[4].parse::<u32>())
            && !pids.contains(&pid)
        {
            pids.push(pid);
        }
    }
    pids.sort_unstable();
    pids
}

/// Whether process `pid` has a descriptor open on one of `files` (device
/// and inode as `stat` gives them).
#[cfg(target_os = "linux")]
fn has_open(pid: u32, files: &[(u64, u64)]) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(fds) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { return false };
    fds.flatten()
        .any(|fd| std::fs::metadata(fd.path()).is_ok_and(|m| files.contains(&(m.dev(), m.ino()))))
}

/// A slot for the calling test: waiting while all `n` are held, up to
/// `MOONGLOW_LOCK_WAIT` seconds (default 30 minutes; 0 refuses at once),
/// with the waiting lines on standard error. Panics with the refusal past
/// the wait. `None` (said once) where the folder can't be used.
pub fn take(n: usize) -> Option<Slot> {
    // (Under an ancestor's slot: its device is this process's, and a slot
    // taken here could wait for that ancestor's own.)
    if held_by_ancestor() {
        return None;
    }
    static SAID: Once = Once::new();
    let unusable = |why: String| {
        SAID.call_once(|| {
            say(&format!(
                "no GPU slots of the machine ({why}): only this process's places are kept"
            ));
        });
        None
    };
    let Some(dir) = folder() else {
        return unusable("no home or state folder".into());
    };
    match take_in(&dir, n, crate::common::wait_limit(), SAY_AFTER, SAY_EVERY, &mut |l| say(l)) {
        Ok(slot) => Some(slot),
        Err(TakeError::Io(e)) => unusable(format!("{}: {e}", dir.display())),
        // (Past MOONGLOW_LOCK_WAIT, as the quiet lock and the display: a
        // hung holder fails the test rather than holding it for ever.)
        Err(TakeError::Refused(why)) => panic!("{why}"),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;

    use super::{TakeError, holders, take_in, try_take_in};

    const CHILD: &str = "MG_SLOTS_TEST_CHILD";
    const UNDER_CHILD: &str = "MG_SLOTS_TEST_UNDER_GPU";

    /// `MG_TEST_GPUS` as the GPU hold has always read it.
    #[test]
    fn the_count_is_mg_test_gpus_else_4() {
        use super::count_of;
        assert_eq!(count_of(None), 4);
        assert_eq!(count_of(Some("0")), 4);
        assert_eq!(count_of(Some("junk")), 4);
        assert_eq!(count_of(Some(" 2")), 4);
        assert_eq!(count_of(Some("2")), 2);
    }

    /// The child's side of [`no_slot_is_taken_under_an_ancestors`].
    #[test]
    fn the_child_takes_a_slot() {
        if std::env::var_os(UNDER_CHILD).is_none() {
            return;
        }
        println!("TOOK {}", super::take(2).is_some());
    }

    /// Under an ancestor's slot (`gpu` told), `take` takes none and makes
    /// no slot file; without it, it takes one.
    #[test]
    fn no_slot_is_taken_under_an_ancestors() {
        let dir = scratch("under-gpu");
        let took = |held: &str| {
            let out = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "slots::tests::the_child_takes_a_slot", "--nocapture"])
                .env(UNDER_CHILD, "1")
                .env("MOONGLOW_LOCKS_HELD", held)
                .env("XDG_STATE_HOME", &dir)
                .env("MOONGLOW_LOCK_WAIT", "0")
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .find(|l| l.starts_with("TOOK "))
                .map(String::from)
        };
        assert_eq!(took("quiet,gpu").as_deref(), Some("TOOK false"));
        assert!(!dir.join("moonglow/locks/gpu").exists(), "no slot file made");
        assert_eq!(took("quiet").as_deref(), Some("TOOK true"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// This test binary run again as a separate process that takes `taking`
    /// slots of `n` in `dir`, says `READY`, and holds them until its stdin
    /// closes.
    fn child(dir: &Path, n: usize, taking: usize) -> Child {
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "slots::tests::the_child_holds_slots", "--nocapture"])
            .env(CHILD, format!("{}|{n}|{taking}", dir.display()))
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
        // (Read on to its end: a closed pipe would fail the child's own
        // test report.)
        std::thread::spawn(move || for _ in out.lines() {});
        c
    }

    fn end(mut c: Child) {
        drop(c.stdin.take());
        assert!(c.wait().unwrap().success());
    }

    /// The child's side: not a test of its own where the variable is unset.
    #[test]
    fn the_child_holds_slots() {
        let Ok(spec) = std::env::var(CHILD) else { return };
        let mut p = spec.split('|');
        let dir = PathBuf::from(p.next().unwrap());
        let n: usize = p.next().unwrap().parse().unwrap();
        let taking: usize = p.next().unwrap().parse().unwrap();
        let _slots: Vec<_> =
            (0..taking).map(|_| try_take_in(&dir, n).unwrap().expect("a free slot")).collect();
        println!("READY");
        let _ = std::io::stdout().flush();
        let mut rest = String::new();
        let _ = std::io::stdin().read_line(&mut rest);
    }

    /// The first two lines a waiter says (into `told`), or a panic after a
    /// minute.
    pub(crate) fn said_twice(told: &std::sync::mpsc::Receiver<String>) -> Vec<String> {
        (0..2)
            .map(|_| told.recv_timeout(Duration::from_secs(60)).expect("the waiter said it twice"))
            .collect()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mg-slots-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn slots_cap_across_processes_and_a_waiter_gets_one_when_they_end() {
        let dir = scratch("cap");
        let held = child(&dir, 3, 3);
        assert!(try_take_in(&dir, 3).unwrap().is_none(), "all three are another process's");
        // A process using fewer slots (MG_TEST_GPUS=1) sees its own subset.
        assert!(try_take_in(&dir, 1).unwrap().is_none());
        let pid = held.id();
        let (tell, told) = std::sync::mpsc::channel();
        let waiter = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                take_in(
                    &dir,
                    3,
                    Duration::from_secs(60),
                    Duration::from_millis(100),
                    Duration::from_millis(100),
                    &mut |l| drop(tell.send(l.to_string())),
                )
                .unwrap()
            })
        };
        // (The holder ended once the waiter has said it twice, not after a
        // fixed time: on a loaded runner the waiter's thread can get less.)
        let said = said_twice(&told);
        if cfg!(target_os = "linux") {
            assert_eq!(holders(&dir, 3), vec![pid]);
        }
        end(held);
        let slot = waiter.join().unwrap();
        assert!(said[0].starts_with("waiting for a GPU slot (3 held"), "{said:?}");
        if cfg!(target_os = "linux") {
            assert!(said[0].contains(&format!("PIDs {pid}")), "{said:?}");
        }
        drop(slot);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_process_holding_some_leaves_the_rest_and_a_given_back_slot_is_free_again() {
        let dir = scratch("some");
        let held = child(&dir, 3, 2);
        let mine = try_take_in(&dir, 3).unwrap().expect("the third is free");
        assert!(try_take_in(&dir, 3).unwrap().is_none());
        drop(mine);
        let again = try_take_in(&dir, 3).unwrap();
        assert!(again.is_some(), "a slot given back is taken again");
        drop(again);
        end(held);
        assert!(try_take_in(&dir, 3).unwrap().is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A wait for a slot ends at its budget (`MOONGLOW_LOCK_WAIT` in
    /// [`super::take`], which panics with it): with none, at once; past
    /// it, the refusal says who holds them.
    #[test]
    fn a_slot_wait_ends_at_the_budget() {
        let dir = scratch("budget");
        let held = child(&dir, 2, 2);
        let start = std::time::Instant::now();
        let at_once = take_in(&dir, 2, Duration::ZERO, Duration::ZERO, Duration::ZERO, &mut |_| {
            panic!("no wait is said with no wait")
        });
        // (Not the wait of a slot: a loaded runner is slow, not that slow.)
        assert!(start.elapsed() < Duration::from_secs(10));
        let Err(TakeError::Refused(why)) = at_once else { panic!("{at_once:?}") };
        assert!(why.starts_with("all GPU slots are still held after 0 min (2 held"), "{why}");
        let start = std::time::Instant::now();
        let mut said = Vec::new();
        let later = take_in(
            &dir,
            2,
            Duration::from_millis(400),
            Duration::ZERO,
            Duration::from_secs(60),
            &mut |l| said.push(l.to_string()),
        );
        assert!(start.elapsed() >= Duration::from_millis(400));
        let Err(TakeError::Refused(why)) = later else { panic!("{later:?}") };
        if cfg!(target_os = "linux") {
            assert!(why.contains(&format!("PIDs {}", held.id())), "{why}");
        }
        assert_eq!(said.len(), 1, "{said:?}");
        end(held);
        assert!(
            take_in(&dir, 2, Duration::ZERO, Duration::ZERO, Duration::ZERO, &mut |_| {}).is_ok()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The holders of a lock file on the repository's own disk (on the
    /// development machine, btrfs's `/home`, where `stat`'s device is not
    /// /proc/locks's): this process is found, and a PID /proc/locks names
    /// for the same inode without a descriptor on the file is not.
    #[cfg(target_os = "linux")]
    #[test]
    fn holders_are_those_with_the_file_open() {
        use std::os::unix::fs::MetadataExt;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-output/mg-lock-holders")
            .join(std::process::id().to_string());
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("held.lock");
        let file = std::fs::File::create(&path).unwrap();
        file.lock_shared().unwrap();
        let me = std::process::id();
        assert_eq!(super::lock_holders(std::slice::from_ref(&path)), vec![me]);
        let m = std::fs::metadata(&path).unwrap();
        // (pid 1 holds no descriptor on the file: named by inode alone.)
        let text = format!(
            "1: FLOCK  ADVISORY  READ {me} 00:01:{ino} 0 EOF\n\
             2: FLOCK  ADVISORY  READ 1 00:02:{ino} 0 EOF\n\
             3: POSIX  ADVISORY  READ 7 00:02:{ino} 0 EOF\n\
             4: -> FLOCK  ADVISORY  WRITE 9 00:01:{ino} 0 EOF\n",
            ino = m.ino()
        );
        let mut found = super::candidates(&text, &[m.ino()]);
        assert_eq!(found, vec![1, me]);
        found.retain(|&p| super::has_open(p, &[(m.dev(), m.ino())]));
        assert_eq!(found, vec![me]);
        drop(file);
        assert!(super::lock_holders(&[path]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_an_error_not_a_panic() {
        let dir = scratch("file");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("gpu");
        std::fs::write(&blocker, b"a file where the folder should be").unwrap();
        assert!(try_take_in(&blocker, 2).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
