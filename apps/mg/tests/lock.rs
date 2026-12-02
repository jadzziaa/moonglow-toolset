//! `mg lock`: a command run holding one of the machine's locks, as
//! `tools/locks.sh` runs one (`docs/locks.md`). Every lock here is in a
//! scratch folder (`XDG_STATE_HOME`, `MOONGLOW_ORACLE`): none is the
//! machine's, and nothing opens a display or a GPU.

use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::Duration;

/// A scratch state and oracle folder.
fn scratch(name: &str) -> PathBuf {
    mg_testkit::scratch_dir(&format!("mg-lock-{name}"))
}

/// `mg lock ARGS -- COMMAND...` with the locks in `dir`, waiting `wait`
/// seconds, under the ancestor's locks `held`.
fn lock(dir: &Path, args: &[&str], command: &[&str], wait: &str, held: Option<&str>) -> Output {
    let mut c = crate::mg();
    c.arg("lock")
        .args(args)
        .arg("--")
        .args(command)
        .env("XDG_STATE_HOME", dir.join("state"))
        .env("MOONGLOW_ORACLE", dir.join("oracle"))
        .env("MOONGLOW_LOCK_WAIT", wait)
        .env_remove("MOONGLOW_LOCKS_HELD");
    if let Some(h) = held {
        c.env("MOONGLOW_LOCKS_HELD", h);
    }
    c.output().unwrap()
}

/// What the command is told is held.
const TOLD: &[&str] = &["sh", "-c", "echo \"$MOONGLOW_LOCKS_HELD\""];

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

#[test]
fn a_quiet_hold_tells_quiet_alone_and_a_share_under_it_takes_nothing() {
    let dir = scratch("quiet");
    let out = lock(&dir, &["hold", "quiet"], TOLD, "0", None);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(stdout(&out), "quiet,quiet-alone");
    let line = std::fs::read_to_string(dir.join("state/moonglow/locks/quiet.lock")).unwrap();
    assert!(line.starts_with("PID ") && line.contains("lock hold quiet"), "{line:?}");
    let out = lock(&dir, &["share", "quiet"], TOLD, "0", None);
    assert_eq!(stdout(&out), "quiet");
    // Under an ancestor's hold alone: nothing taken, the list as it was.
    let out = lock(&dir, &["share", "quiet"], TOLD, "0", Some("quiet,quiet-alone"));
    assert_eq!(stdout(&out), "quiet,quiet-alone");
    // Under an ancestor's share, a hold is refused: nobody upgrades.
    let out = lock(&dir, &["hold", "quiet"], TOLD, "0", Some("quiet"));
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(stderr(&out).trim(), mg_testkit::quiet::NOT_ALONE);
}

#[test]
fn the_commands_status_is_mg_locks() {
    let dir = scratch("status");
    let out = lock(&dir, &["share", "quiet"], &["sh", "-c", "exit 7"], "0", None);
    assert_eq!(out.status.code(), Some(7), "{out:?}");
    let out = lock(&dir, &["share", "quiet"], &["no-such-command-here"], "0", None);
    assert_eq!(out.status.code(), Some(127), "{out:?}");
}

/// The display is held by the command itself (its descriptor kept across
/// the exec), and told with the quiet lock that it shares first.
#[cfg(target_os = "linux")]
#[test]
fn a_display_hold_lasts_in_the_command() {
    let dir = scratch("display");
    let file = dir.join("oracle/locks/display.lock");
    let probe = format!(
        "echo \"$MOONGLOW_LOCKS_HELD\"; flock -n -x '{}' true && echo free || echo held",
        file.display()
    );
    let out = lock(&dir, &["hold", "display"], &["sh", "-c", &probe], "0", None);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(stdout(&out), "display,quiet\nheld");
    let line = std::fs::read_to_string(&file).unwrap();
    assert!(line.contains("lock hold display"), "{line:?}");
    // And given back with it.
    let free = std::process::Command::new("flock")
        .args(["-n", "-x"])
        .arg(&file)
        .arg("true")
        .status()
        .unwrap();
    assert!(free.success());
    let out = lock(&dir, &["share", "display"], TOLD, "0", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
}

/// Held otherwise: refused at once with no wait, status 2, in
/// `tools/locks.sh`'s words; `--wait` stands for `MOONGLOW_LOCK_WAIT`.
#[test]
fn a_held_lock_is_refused_past_the_wait() {
    let dir = scratch("refused");
    let locks = dir.join("state/moonglow/locks");
    let every = Duration::from_secs(60);
    let shared = mg_testkit::quiet::share_in(&locks, Duration::ZERO, every, &mut |_| {}).unwrap();
    let out = lock(&dir, &["hold", "quiet"], TOLD, "0", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(stderr(&out).trim(), "the machine is still busy after 0 min: nothing was run");
    let out = lock(&dir, &["hold", "quiet", "--wait", "1"], TOLD, "1800", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(stderr(&out).ends_with("the machine is still busy after 1 s: nothing was run\n"));
    drop(shared);
}

/// The order: quiet, display, rules, plugin, library, gpu. A lock under a
/// later one is refused; a name of its own needs --after.
#[test]
fn the_order_holds_for_lock_files_too() {
    let dir = scratch("order");
    let library = dir.join("library.lock");
    std::fs::write(&library, "theirs\n").unwrap();
    let lib = library.to_str().unwrap();
    let out = lock(&dir, &["hold", "display"], TOLD, "0", Some("library,quiet"));
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(stderr(&out).starts_with("display comes before library"), "{out:?}");
    // The library under the display: as TDoD takes them.
    let out = lock(
        &dir,
        &["share", "--file", lib, "--name", "library"],
        TOLD,
        "0",
        Some("display,quiet"),
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(stdout(&out), "library,display,quiet");
    let out = lock(&dir, &["hold", "--file", lib, "--name", "ours"], TOLD, "0", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(stderr(&out).starts_with("say where ours goes"), "{out:?}");
    let ours = ["hold", "--file", lib, "--name", "ours", "--after", "plugin"];
    let out = lock(&dir, &ours, TOLD, "0", None);
    assert!(out.status.success(), "{out:?}");
    // (Told with its place: the order's own names stay as they are.)
    assert_eq!(stdout(&out), "ours@45,ours@45-alone,quiet");
    let out = lock(&dir, &ours, TOLD, "0", Some("library"));
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    // Under a held `ours` after plugin, `rules` comes before it.
    let rules = ["share", "--file", lib, "--name", "rules"];
    let out = lock(&dir, &rules, TOLD, "0", Some("ours@45,quiet"));
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(stderr(&out).starts_with("rules comes before ours@45"), "{out:?}");
    // The quiet lock a lock file is taken after is held to the order too:
    // not shared under an ancestor's display that came without it.
    let library_share = ["share", "--file", lib, "--name", "library"];
    let out = lock(&dir, &library_share, TOLD, "0", Some("display"));
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(stderr(&out).starts_with("quiet comes before display"), "{out:?}");
    // Nothing was written into the file of another program's.
    assert_eq!(std::fs::read_to_string(&library).unwrap(), "theirs\n");
}

/// A lock file shared beside another share; a hold waits for them, and
/// is refused past the wait, naming the holders. The holder's line only
/// where asked.
#[test]
fn a_lock_file_is_shared_and_held_as_its_owner_does() {
    let dir = scratch("file");
    let library = dir.join("library.lock");
    std::fs::write(&library, "").unwrap();
    let lib = library.to_str().unwrap();
    let theirs = std::fs::File::open(&library).unwrap();
    theirs.lock_shared().unwrap();
    let out = lock(&dir, &["share", "--file", lib, "--name", "library"], TOLD, "0", None);
    assert!(out.status.success(), "{out:?}");
    let out = lock(&dir, &["hold", "--file", lib, "--name", "library"], TOLD, "0", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(
        stderr(&out).trim(),
        format!("library ({lib}) is still held after 0 min: nothing was run")
    );
    drop(theirs);
    let missing = dir.join("ours.lock");
    let line = ["hold", "--file", missing.to_str().unwrap(), "--name", "ours", "--after", "rules"];
    let out = lock(&dir, &line, TOLD, "0", None);
    assert_eq!(out.status.code(), Some(2), "a file not there is not made: {out:?}");
    let out = lock(&dir, &[&line[..], &["--holder-line"]].concat(), TOLD, "0", None);
    assert!(out.status.success(), "{out:?}");
    let written = std::fs::read_to_string(&missing).unwrap();
    assert!(written.starts_with("PID ") && written.lines().count() == 1, "{written:?}");
    assert_eq!(std::fs::read_to_string(&library).unwrap(), "");
}
