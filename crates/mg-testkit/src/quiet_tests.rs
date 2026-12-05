//! The quiet lock across its takers: `mg_testkit::quiet` (Rust),
//! `tools/locks.sh` and the shell examples `docs/locks.md` gives an outside
//! program take the same files the same way (`docs/locks.md`).

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use crate::quiet::{hold_in, share_in};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A scratch state folder (`XDG_STATE_HOME`) and oracle folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mg-quiet-sh-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn locks(state: &Path) -> PathBuf {
    state.join("moonglow/locks")
}

/// `tools/locks.sh ARGS -- true`, waiting `wait` seconds.
fn sh(state: &Path, args: &[&str], wait: &str, held: Option<&str>) -> Output {
    let mut c = Command::new(root().join("tools/locks.sh"));
    c.args(args)
        .args(["--", "true"])
        .env("XDG_STATE_HOME", state)
        .env("MOONGLOW_ORACLE", state.join("oracle"))
        .env("MOONGLOW_LOCK_WAIT", wait)
        .env_remove("MOONGLOW_LOCKS_HELD");
    if let Some(h) = held {
        c.env("MOONGLOW_LOCKS_HELD", h);
    }
    c.output().unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

/// The script and the module share one quiet lock: a quiet run in Rust
/// keeps the shell's ordinary runs out (the display's too, which shares
/// it first), and an ordinary run in Rust keeps the shell's quiet run out;
/// under an ancestor's hold the shell takes nothing.
#[test]
fn the_script_and_the_module_share_one_quiet_lock() {
    let state = scratch("one");
    let q = hold_in(&locks(&state), Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
    for args in [&["share", "quiet"][..], &["hold", "display"], &["hold", "quiet"]] {
        let out = sh(&state, args, "0", None);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        let want = match args {
            ["hold", "quiet"] => "the machine is still busy after 0 min: nothing was run",
            _ => "the machine is still kept quiet after 0 min: nothing was run",
        };
        assert_eq!(stderr(&out).trim(), want, "{args:?}");
    }
    let out = sh(&state, &["share", "quiet"], "1", None);
    let said = stderr(&out);
    assert!(
        said.starts_with(&format!(
            "waiting for a quiet run to end: held by PID {}, ",
            std::process::id()
        )),
        "{said}"
    );
    assert!(said.contains("; up to 1 s\n"), "{said}");
    assert!(sh(&state, &["share", "quiet"], "0", Some("quiet")).status.success());
    drop(q);
    assert!(sh(&state, &["share", "quiet"], "0", None).status.success());
    assert!(sh(&state, &["hold", "display"], "0", None).status.success());
    let shared =
        share_in(&locks(&state), Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
    let out = sh(&state, &["hold", "quiet"], "1", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let said = stderr(&out);
    assert!(
        said.starts_with(&format!(
            "waiting for the machine to be quiet (1 run holds it: PID {}); up to 1 s\n",
            std::process::id()
        )),
        "{said}"
    );
    assert!(said.ends_with("the machine is still busy after 1 s: nothing was run\n"), "{said}");
    // (Ordinary runs share it with each other.)
    assert!(sh(&state, &["share", "quiet"], "0", None).status.success());
    drop(shared);
    let out = sh(&state, &["hold", "quiet"], "0", None);
    assert!(out.status.success(), "{out:?}");
    let line = std::fs::read_to_string(locks(&state).join("quiet.lock")).unwrap();
    assert!(line.starts_with("PID ") && line.contains(", true, in /"), "{line:?}");
}

/// `tools/locks.sh A... -- tools/locks.sh B... -- true`: what the inner one
/// says is held is the outer's, so a hold inside a share would time a
/// machine that is shared: refused, status 2, saying where to put it. Under
/// a hold alone everything goes on, and what each starts is told `quiet-alone`.
#[test]
fn a_hold_inside_a_share_is_refused_and_inside_a_hold_alone_is_not() {
    let state = scratch("nest");
    let nest = |outer: &[&str], inner: &[&str]| {
        let script = root().join("tools/locks.sh");
        Command::new(&script)
            .args(outer)
            .arg("--")
            .arg(&script)
            .args(inner)
            .args(["--", "bash", "-c", "echo $MOONGLOW_LOCKS_HELD"])
            .env("XDG_STATE_HOME", &state)
            .env("MOONGLOW_ORACLE", state.join("oracle"))
            .env("MOONGLOW_LOCK_WAIT", "0")
            .env_remove("MOONGLOW_LOCKS_HELD")
            .output()
            .unwrap()
    };
    let hold = &["hold", "quiet"][..];
    for outer in [&["share", "quiet"][..], &["hold", "display"]] {
        let out = nest(outer, hold);
        assert_eq!(out.status.code(), Some(2), "{outer:?}: {out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert_eq!(stderr(&out).trim(), crate::quiet::NOT_ALONE, "{outer:?}");
    }
    let held = |out: Output| {
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    for inner in [hold, &["share", "quiet"]] {
        assert_eq!(held(nest(hold, inner)), "quiet,quiet-alone", "{inner:?}");
    }
    assert_eq!(held(nest(hold, &["hold", "display"])), "display,quiet,quiet-alone");
    // A share is as it was under a share, and says no more than `quiet`.
    assert_eq!(held(nest(&["share", "quiet"], &["share", "quiet"])), "quiet");
    // What an outside program exports as plain `quiet` is refused too
    // (its own list is the rule: alone is said, not supposed).
    for (list, alone) in [("quiet", false), ("quiet,quiet-alone", true), ("display,quiet", false)] {
        let out = sh(&state, hold, "0", Some(list));
        assert_eq!(out.status.code(), Some(if alone { 0 } else { 2 }), "{list}: {out:?}");
        assert!(sh(&state, &["share", "quiet"], "0", Some(list)).status.success(), "{list}");
    }
}

/// A file of `dir` locked by this process (a new open file: it excludes
/// the script's), with nothing written into it.
fn locked(dir: &Path, name: &str, shared: bool) -> std::fs::File {
    std::fs::create_dir_all(dir).unwrap();
    let f = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(name)).unwrap();
    if shared { f.lock_shared() } else { f.lock() }.unwrap();
    f
}

/// `hold display` waits through the same loop as the quiet lock: it names
/// the holder from the file's line ("someone" where there is none), and
/// with `MOONGLOW_LOCK_WAIT=0` refuses at once, status 2, saying only that.
#[test]
fn the_scripts_display_wait_says_the_holder_and_refuses() {
    let state = scratch("display-words");
    let dir = state.join("oracle/locks");
    let held =
        crate::display::take_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
    let start = Instant::now();
    let out = sh(&state, &["hold", "display"], "0", None);
    // (At once: not the wait. A loaded runner starts a script slowly.)
    assert!(start.elapsed() < Duration::from_secs(20), "{:?}", start.elapsed());
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(stderr(&out), format!("{}\n", crate::display::refusal(Duration::ZERO)));
    let out = sh(&state, &["hold", "display"], "1", None);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let said = stderr(&out);
    let holder =
        format!("waiting for the off-screen display: held by PID {}, ", std::process::id());
    assert!(said.starts_with(&holder), "{said}");
    assert!(said.contains("; up to 1 s\n"), "{said}");
    assert!(said.ends_with(&format!("{}\n", crate::display::refusal(Duration::from_secs(1)))));
    drop(held);
    // (A holder that wrote no line is "someone".)
    let _ = std::fs::write(dir.join("display.lock"), "");
    let quiet = locked(&dir, "display.lock", false);
    let out = sh(&state, &["hold", "display"], "1", None);
    assert!(
        stderr(&out)
            .starts_with("waiting for the off-screen display: held by someone; up to 1 s\n")
    );
    drop(quiet);
    assert!(sh(&state, &["hold", "display"], "0", None).status.success());
}

/// The script keeps to the order as `mg lock` and `display::try_hold` do:
/// the display under an ancestor's library lock, or under a lock placed
/// after plugin (`NAME@RANK`), is refused at once, status 2, nothing
/// taken; the quiet lock under an ancestor's display that came without it
/// too.
#[test]
fn the_scripts_holds_keep_to_the_order() {
    let state = scratch("script-order");
    for (held, later) in [("library,quiet", "library"), ("ours@45,quiet", "ours@45")] {
        let out = sh(&state, &["hold", "display"], "0", Some(held));
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let said = format!("display comes before {later} in the order of the machine's locks");
        assert!(stderr(&out).starts_with(&said), "{out:?}");
    }
    assert!(!state.join("oracle/locks/display.lock").exists(), "nothing taken");
    for args in [&["share", "quiet"][..], &["hold", "quiet"][..]] {
        let out = sh(&state, args, "0", Some("display"));
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(stderr(&out).starts_with("quiet comes before display"), "{out:?}");
    }
    // Under the ancestor's own display and quiet, nothing to take.
    assert!(sh(&state, &["hold", "display"], "0", Some("display,quiet")).status.success());
}

/// The script names the quiet lock's holders on the repository's own disk
/// too (on the development machine, btrfs's `/home`, where `stat`'s device
/// is not /proc/locks's): kept by their descriptor on the file.
#[test]
fn the_script_names_the_holders_on_the_repositorys_disk() {
    let state = crate::scratch_dir("quiet-holders-on-disk");
    let shared =
        share_in(&locks(&state), Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
    let out = sh(&state, &["hold", "quiet"], "1", None);
    drop(shared);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let said = stderr(&out);
    assert!(
        said.starts_with(&format!(
            "waiting for the machine to be quiet (1 run holds it: PID {}); up to 1 s\n",
            std::process::id()
        )),
        "{said}"
    );
}

/// An ordinary run past the gate waits a moment (up to 5 s) for a quiet
/// run that is just ending, even with `MOONGLOW_LOCK_WAIT=0`: the gate is
/// where 0 refuses at once (`docs/locks.md`).
#[test]
fn a_share_with_no_wait_still_waits_a_moment_for_an_ending_quiet_run() {
    let state = scratch("grace");
    let dir = locks(&state);
    // (The lock held alone without the gate: a quiet run that has given
    // the gate back and not yet the lock.)
    let ending = locked(&dir, "quiet.lock", false);
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        drop(ending);
    });
    let start = Instant::now();
    let out = sh(&state, &["share", "quiet"], "0", None);
    let took = start.elapsed();
    release.join().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(took >= Duration::from_millis(1000) && took < Duration::from_secs(20), "{took:?}");
    // Held past the moment: refused, after about 5 s.
    let stays = locked(&dir, "quiet.lock", false);
    let start = Instant::now();
    let out = sh(&state, &["share", "quiet"], "0", None);
    let took = start.elapsed();
    drop(stays);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    // (Past the moment, long before the 30 minutes: a loaded runner starts
    // a script slowly.)
    assert!(took >= Duration::from_secs(3) && took < Duration::from_secs(60), "{took:?}");
}

/// The shell example of `docs/locks.md` named `name` (the ```sh block after
/// `<!-- example: NAME -->`), written to a file in `dir`.
fn example(dir: &Path, name: &str) -> PathBuf {
    let doc = std::fs::read_to_string(root().join("docs/locks.md")).unwrap();
    let marker = format!("<!-- example: {name} -->");
    let after = &doc[doc.find(&marker).unwrap_or_else(|| panic!("no {marker} in docs/locks.md"))..];
    let start = after.find("```sh\n").expect("its sh block") + 6;
    let body = &after[start..];
    let body = &body[..body.find("```").expect("the block's end")];
    let path = dir.join(format!("{name}.sh"));
    std::fs::write(&path, body).unwrap();
    path
}

/// The example run with `bash`, its run being `run` (a command line).
fn run_example(script: &Path, state: &Path, wait: &str, run: &[&str]) -> Child {
    Command::new("bash")
        .arg(script)
        .args(run)
        .env("XDG_STATE_HOME", state)
        .env("MOONGLOW_LOCK_WAIT", wait)
        .env_remove("MOONGLOW_LOCKS_HELD")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// The example run until the test lets it go ([`Release`]), with a wait
/// long enough for a loaded machine: the test's own looks at the lock pass
/// the gate, and an example told to wait 0 s refuses when it meets one.
fn run_example_held(script: &Path, state: &Path, release: &Release) -> Child {
    let until = format!("until [ -e '{}' ]; do sleep 0.02; done", release.0.display());
    run_example(script, state, "60", &["bash", "-c", &until])
}

/// The file whose making ends an example's run.
struct Release(PathBuf);

impl Release {
    fn new(state: &Path, name: &str) -> Release {
        let path = state.join(format!("{name}.release"));
        let _ = std::fs::remove_file(&path);
        Release(path)
    }

    fn now(&self) {
        std::fs::write(&self.0, "").unwrap();
    }
}

impl Drop for Release {
    /// (Where the test fails first: no example is left running.)
    fn drop(&mut self) {
        let _ = std::fs::write(&self.0, "");
    }
}

/// Until `f` holds (a child has taken its lock), or a minute (a loaded
/// machine starts `bash` slowly).
fn until(what: &str, f: impl Fn() -> bool) {
    let start = Instant::now();
    while !f() {
        assert!(start.elapsed() < Duration::from_secs(60), "never: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// An outside program honors the quiet lock from the doc alone: its
/// example for a quiet run keeps Moonglow's ordinary runs out and waits for
/// them; its example for an ordinary run keeps a quiet run out and waits
/// for one.
#[test]
fn the_docs_shell_examples_honor_the_quiet_lock() {
    let state = scratch("doc");
    let dir = locks(&state);
    let alone = example(&state, "quiet-alone");
    let shared = example(&state, "quiet-shared");
    // The quiet run: Moonglow's ordinary runs wait for it.
    let release = Release::new(&state, "alone");
    let c = run_example_held(&alone, &state, &release);
    until("the example holds the machine", || {
        share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).is_err()
    });
    assert!(sh(&state, &["share", "quiet"], "0", None).status.code() == Some(2));
    release.now();
    let out = c.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).is_ok());
    // Refused, with status 2, while an ordinary run holds it.
    let s = share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
    let out = run_example(&alone, &state, "0", &["true"]).wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    drop(s);
    // The ordinary run: a quiet run waits for it, and it for a quiet run.
    let release = Release::new(&state, "shared");
    let c = run_example_held(&shared, &state, &release);
    until("the example shares the lock", || {
        hold_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).is_err()
    });
    assert!(share_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).is_ok());
    release.now();
    let out = c.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let q = hold_in(&dir, Duration::ZERO, Duration::from_secs(1), &mut |_| {}).unwrap();
    let out = run_example(&shared, &state, "0", &["true"]).wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    drop(q);
    let out = run_example(&shared, &state, "0", &["true"]).wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    // The example of a quiet run, where the lock is held: goes on under a
    // hold alone, refuses with status 2 under a share.
    let under = |held: &str| {
        Command::new("bash")
            .arg(&alone)
            .arg("true")
            .env("XDG_STATE_HOME", &state)
            .env("MOONGLOW_LOCKS_HELD", held)
            .status()
            .unwrap()
            .code()
    };
    assert_eq!(under("quiet,quiet-alone"), Some(0));
    assert_eq!(under("display,quiet"), Some(2));
}

/// The script reads `MOONGLOW_LOCKS_HELD` as `mg_lock::order` does, its
/// entries trimmed: `quiet` held with a space after the comma is held.
#[cfg(target_os = "linux")]
#[test]
fn the_script_trims_the_held_list() {
    let held = |list: &str, name: &str| {
        Command::new("bash")
            .arg("-c")
            .arg(format!(
                ". {} && mg_lock_held_by_ancestor {name}",
                root().join("tools/locks.sh").display()
            ))
            .env("MOONGLOW_LOCKS_HELD", list)
            .status()
            .unwrap()
            .success()
    };
    assert!(held("display, quiet", "quiet"));
    assert!(held(" quiet ,display", "display"));
    assert!(!held("quiet-alone", "quiet"));
}
