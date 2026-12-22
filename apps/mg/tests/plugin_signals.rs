//! A signal (Ctrl+C, a TERM) to `mg` while it runs an allowed external program: the
//! program's process group is stopped, its staged folder is removed, `mg` ends with
//! a failure, and the module is not saved. The program is a disposable Python script
//! that starts two sleeping children in its own group, one of which ignores TERM.
//! Only `mg` is signaled, never a group, and only the processes the script itself
//! started are looked for or (if a test failed) killed.
#![cfg(unix)]

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use mg_gff::{Gff, Value};
use mg_module::{Module, ModuleLocation};
use mg_resman::ResKey;
use rustix::process::{Pid, Signal, kill_process};

const ID: &str = "test.signal";

/// Started by the program; written whole (renamed) when its children run.
const PIDS: &str = "pids";

/// The script: its own process and two children in its group, one ignoring TERM
/// (only a KILL ends it), then a long sleep. It never answers `mg`.
const SCRIPT: &str = "import os, subprocess, time\n\
    state = @STATE@\n\
    a = subprocess.Popen(['sleep', '120'])\n\
    b = subprocess.Popen(['sh', '-c', \"trap '' TERM; exec sleep 120\"])\n\
    tmp = os.path.join(state, 'pids.tmp')\n\
    with open(tmp, 'w') as f:\n\
    \x20   f.write('%d %d %d\\n' % (os.getpid(), a.pid, b.pid))\n\
    os.rename(tmp, os.path.join(state, 'pids'))\n\
    time.sleep(120)\n";

fn python_there() -> bool {
    std::process::Command::new("python3").args(["-c", "pass"]).status().is_ok_and(|s| s.success())
}

/// A module with one creature, saved as an archive: its bytes are compared.
pub(super) fn module(dir: &Path) -> PathBuf {
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", Value::String(b"gate_guard".to_vec()));
    m.set_gff(ResKey::from_filename("guard.utc").unwrap(), &guard).unwrap();
    let path = dir.join("keep.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    path
}

/// The program plugin (a command and a check, one test), and the folder the
/// script writes its process numbers to.
fn plugin(dir: &Path) -> (PathBuf, PathBuf) {
    let plugin = dir.join("program");
    let state = dir.join("state");
    std::fs::create_dir_all(plugin.join("tests")).unwrap();
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(
        plugin.join("plugin.cfg"),
        format!(
            "[plugin]\nid = \"{ID}\"\nname = \"Signal\"\nversion = \"1\"\napi = \"0.17\"\n\
             license = \"MIT\"\nruntime = \"external\"\nprogram = \"tool.py\"\n\
             interpreter = \"python3\"\n\n[command]\nid = \"go\"\ntitle = \"Go\"\n\
             hint = \"Sleeps\"\n\n[check]\nid = \"look\"\ntitle = \"Look\"\n"
        ),
    )
    .unwrap();
    std::fs::write(
        plugin.join("tests/a.toml"),
        "module = \"module\"\n\n[[test]]\nname = \"look\"\ncheck = \"look\"\n",
    )
    .unwrap();
    let state_text = format!("{:?}", state.display().to_string());
    std::fs::write(plugin.join("tool.py"), SCRIPT.replace("@STATE@", &state_text)).unwrap();
    (plugin, state)
}

/// What allows these files to run (as `mg plugin list` says it).
fn pin(plugin: &Path) -> String {
    let (ok, listed) = crate::quiet_json_out(crate::mg_alone().arg("--json").args([
        "plugin",
        "list",
        plugin.to_str().unwrap(),
    ]));
    assert!(ok, "{listed}");
    let digest = listed["plugins"][0]["program"]["digest"].as_str().unwrap();
    assert!(digest.starts_with("sha256:"), "{digest}");
    format!("{ID}={digest}")
}

/// Whether a process is there and not a zombie (one left to the system's init).
pub(super) fn alive(pid: u32) -> bool {
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        // ("pid (name) S ...": the state follows the last bracket.)
        return !stat.rsplit(')').next().unwrap_or("").trim_start().starts_with('Z');
    }
    if Path::new("/proc/self").exists() {
        return false;
    }
    let out = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    let stat = String::from_utf8_lossy(&out.stdout);
    !stat.trim().is_empty() && !stat.trim().starts_with('Z')
}

/// The folders the job staged its program in, anywhere under `scratch`.
fn staged(scratch: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let Ok(kind) = e.file_type() else { continue };
            if !kind.is_dir() {
                continue;
            }
            if e.file_name().to_string_lossy().starts_with("program-") {
                found.push(e.path());
            } else if depth > 0 {
                walk(&e.path(), depth - 1, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(scratch, 4, &mut found);
    found
}

/// `mg`, and what the script started, stopped if a test fails before they end.
struct Running {
    mg: Child,
    started: Vec<u32>,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.mg.kill();
        let _ = self.mg.wait();
        for pid in &self.started {
            if alive(*pid)
                && let Some(pid) = i32::try_from(*pid).ok().and_then(Pid::from_raw)
            {
                let _ = kill_process(pid, Signal::KILL);
            }
        }
    }
}

/// What `mg` printed, read once it has ended (or is about to).
fn read_said(mg: &mut Child) -> String {
    let mut text = String::new();
    if let Some(mut pipe) = mg.stdout.take() {
        let _ = pipe.read_to_string(&mut text);
    }
    if let Some(mut pipe) = mg.stderr.take() {
        let _ = pipe.read_to_string(&mut text);
    }
    text
}

pub(super) fn wait_for(what: &str, limit: Duration, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < limit, "{what}: not within {limit:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What `mg` is run to do while the program runs.
enum Job {
    /// `mg plugin run MODULE PLUGIN go`.
    Command,
    /// `mg plugin test PLUGIN --module MODULE`: the test host's check.
    Test,
}

/// Runs the job, waits for the program's children, sends `signal` to `mg` alone,
/// and looks at what is left.
fn stopped_by(dir: &Path, signal: Signal, job: Job) {
    if !python_there() {
        eprintln!("skipped: no python3 on the PATH");
        return;
    }
    let module = module(dir);
    let before = std::fs::read(&module).unwrap();
    let (plugin, state) = plugin(dir);
    let scratch = dir.join("scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    let pin = pin(&plugin);
    let mut mg = crate::mg_alone();
    match job {
        Job::Command => mg.args(["plugin", "run"]).arg(&module).arg(&plugin).arg("go"),
        Job::Test => mg.args(["plugin", "test"]).arg(&plugin).arg("--module").arg(&module),
    };
    mg.args(["--allow-external", &pin])
        .env("MOONGLOW_SCRATCH_DIR", &scratch)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut run = Running { mg: mg.spawn().unwrap(), started: Vec::new() };

    // The program is running, with its children, in a folder the job staged.
    let pids = state.join(PIDS);
    wait_for("the program starts", Duration::from_secs(60), || {
        if let Some(status) = run.mg.try_wait().unwrap() {
            panic!("mg ended before the program started: {status}: {}", read_said(&mut run.mg));
        }
        pids.exists()
    });
    run.started = std::fs::read_to_string(&pids)
        .unwrap()
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(run.started.len(), 3, "{:?}", run.started);
    assert!(run.started.iter().all(|p| alive(*p)), "{:?}", run.started);
    assert!(!staged(&scratch).is_empty(), "no staged folder while the program runs");

    // The signal goes to `mg` alone.
    kill_process(Pid::from_child(&run.mg), signal).unwrap();
    let mut status = None;
    wait_for("mg ends", Duration::from_secs(30), || {
        status = run.mg.try_wait().unwrap();
        status.is_some()
    });
    let status = status.unwrap();
    let said = read_said(&mut run.mg);

    // Ended by itself (exit 1, not killed by the signal, not the 130 of a signal
    // that found no program job), failing and saying why.
    assert!(!status.success(), "{status}: {said}");
    assert_eq!(status.code(), Some(1), "{status}: {said}");
    assert!(said.contains("interrupted"), "{said}");
    // The program, its child and the child that ignores TERM are all gone, the staged
    // folder too, and the module is what it was.
    let started = run.started.clone();
    wait_for("the program's group ends", Duration::from_secs(10), || {
        started.iter().all(|p| !alive(*p))
    });
    assert!(staged(&scratch).is_empty(), "{:?}", staged(&scratch));
    assert_eq!(std::fs::read(&module).unwrap(), before, "the module was saved");
}

#[test]
fn an_interrupt_stops_a_program_command_and_saves_nothing() {
    let dir = mg_testkit::scratch_dir("mg-program-signal-run-int");
    stopped_by(&dir, Signal::INT, Job::Command);
}

#[test]
fn a_term_stops_a_program_command_and_saves_nothing() {
    let dir = mg_testkit::scratch_dir("mg-program-signal-run-term");
    stopped_by(&dir, Signal::TERM, Job::Command);
}

#[test]
fn an_interrupt_stops_a_program_in_a_plugin_test() {
    let dir = mg_testkit::scratch_dir("mg-program-signal-test-int");
    stopped_by(&dir, Signal::INT, Job::Test);
}

#[test]
fn a_term_stops_a_program_in_a_plugin_test() {
    let dir = mg_testkit::scratch_dir("mg-program-signal-test-term");
    stopped_by(&dir, Signal::TERM, Job::Test);
}
