//! `mg watch`: a module kept as files is followed as it is edited; changed
//! scripts go compiled into a development folder, with changed
//! blueprints, and other changes build the module again.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, SystemTime};

fn bump_mtime(path: &Path) {
    static STEP: AtomicU64 = AtomicU64::new(2);
    let secs = STEP.fetch_add(2, Ordering::Relaxed);
    let f = std::fs::File::options().write(true).open(path).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(secs)).unwrap();
}

use serde_json::Value;

fn mg(root: &Path, args: &[&str]) -> Command {
    let mut c = crate::mg_on(root, None);
    c.arg("--json").args(args);
    c
}

/// The next event of `kind`, within a while.
fn next(events: &Receiver<Value>, kind: &str) -> Value {
    loop {
        let e = events
            .recv_timeout(Duration::from_secs(60))
            .unwrap_or_else(|_| panic!("no {kind} event"));
        if e["event"] == kind {
            return e;
        }
    }
}

#[test]
fn changes_go_to_the_development_folder_or_build_the_module() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-watch");
    let (project, dev, built) = (dir.join("chess"), dir.join("development"), dir.join("out.mod"));
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let unpack = [chess.to_str().unwrap(), project.to_str().unwrap()];
    assert!(mg(&root, &[&["unpack"][..], &unpack[..]].concat()).status().unwrap().success());
    // Something of someone else's in the folder, which is not ours to
    // take away.
    std::fs::create_dir_all(&dev).unwrap();
    std::fs::write(dev.join("theirs.2da"), "2DA V2.0\n").unwrap();

    let p = project.to_str().unwrap();
    let mut child = mg(
        &root,
        &[
            "watch",
            p,
            "--dev-dir",
            dev.to_str().unwrap(),
            "--mod",
            built.to_str().unwrap(),
            "--ndb",
        ],
    )
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
    let out = child.stdout.take().unwrap();
    let (send, events) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                let _ = send.send(v);
            }
        }
    });
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let first = next(&events, "watching");
        assert!(first["compiled"].as_array().unwrap().len() > 10, "{first}");
        assert!(built.is_file(), "the module built at the start");
        assert_eq!(std::fs::read_dir(&dev).unwrap().count(), 1, "nothing put out yet");

        // A script changes: it goes out compiled.
        let m = mg_module::Module::open(&project).unwrap();
        let script = (m.keys_of(mg_core::ResType::NSS))
            .find(|k| m.get(k).is_some_and(mg_script::outline::has_entry_point))
            .unwrap()
            .resref
            .to_string();
        let file = project.join(format!("{script}.nss"));
        let mut source = std::fs::read(&file).unwrap();
        source.extend_from_slice(b"\n// changed\n");
        std::fs::write(&file, source).unwrap();
        bump_mtime(&file);
        let synced = next(&events, "synced");
        let written: Vec<&str> =
            synced["written"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert!(written.contains(&format!("{script}.ncs").as_str()), "{synced}");
        assert!(dev.join(format!("{script}.ncs")).is_file());
        // (With --ndb: its debug file beside it.)
        assert!(written.contains(&format!("{script}.ndb").as_str()), "{synced}");
        let ndb = std::fs::read(dev.join(format!("{script}.ndb"))).unwrap();
        assert!(ndb.starts_with(b"NDB V1.0"));

        // A script that does not compile: said, and nothing put out.
        let before = std::fs::read(dev.join(format!("{script}.ncs"))).unwrap();
        std::fs::write(&file, "void main() { nothing here }\n").unwrap();
        bump_mtime(&file);
        let broken = next(&events, "synced");
        assert_eq!(broken["errors"].as_array().unwrap().len(), 1, "{broken}");
        assert!(broken["written"].as_array().unwrap().is_empty());
        assert_eq!(std::fs::read(dev.join(format!("{script}.ncs"))).unwrap(), before);
        std::fs::write(&file, "void main() { }\n").unwrap();
        bump_mtime(&file);
        next(&events, "synced");

        // A blueprint changes: it goes out as it is.
        let set = mg(&root, &["set", p, "pawn_w.utc", "Tag=WATCHED"]).output().unwrap();
        assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stdout));
        bump_mtime(&project.join("pawn_w.utc"));
        let synced = next(&events, "synced");
        assert_eq!(synced["written"], serde_json::json!(["pawn_w.utc"]), "{synced}");

        // The module's own file changes: built again, and what was put
        // out is taken away (the module has it); theirs stays.
        let was = std::fs::metadata(&built).unwrap().modified().unwrap() - Duration::from_secs(2);
        std::fs::File::options().write(true).open(&built).unwrap().set_modified(was).unwrap();
        let set = mg(&root, &["set", p, "module.ifo", "Mod_Tag=WATCHED"]).output().unwrap();
        assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stdout));
        bump_mtime(&project.join("module.ifo"));
        let rebuilt = next(&events, "rebuilt");
        assert_eq!(rebuilt["changed"], serde_json::json!(["module.ifo"]), "{rebuilt}");
        assert!(std::fs::metadata(&built).unwrap().modified().unwrap() > was);
        let left: Vec<String> = std::fs::read_dir(&dev)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, ["theirs.2da"]);
        let m = mg_module::Module::open(&built).unwrap();
        let key = mg_resman::ResKey::from_filename(&format!("{script}.ncs")).unwrap();
        assert!(m.contains(&key), "the built module has the scripts compiled");
    }));
    let _ = child.kill();
    let _ = child.wait();
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

/// The server's options are for --serve: without it, refused before
/// anything is read or written.
#[test]
fn the_server_s_options_want_serve() {
    let dir = mg_testkit::scratch_dir("mg-watch-serve-options");
    let (project, dev) = (dir.join("none"), dir.join("development"));
    let (p, d) = (project.to_str().unwrap(), dev.to_str().unwrap());
    for given in [
        &["--dm-password", "x"][..],
        &["--player-password", "x"],
        &["--admin-password", "x"],
        &["--dir", d],
        &["--port", "5121"],
        &["--env", d],
        &["--preload", d],
        &["--", "-maxclients", "4"],
    ] {
        let out = crate::mg().args(["watch", p, "--dev-dir", d]).args(given).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{given:?}: {said}");
        assert!(said.contains("--serve"), "{given:?}: {said}");
    }
    assert!(!dev.exists(), "nothing made");
}

#[test]
fn a_project_is_served_and_started_again_when_it_is_built_again() {
    use std::io::Write;
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-watch-serve");
    let (project, served) = (dir.join("chess"), dir.join("served"));
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let unpack = [chess.to_str().unwrap(), project.to_str().unwrap()];
    assert!(mg(&root, &[&["unpack"][..], &unpack[..]].concat()).status().unwrap().success());
    let p = project.to_str().unwrap();
    let dm = "dm-of-the-watch";
    let s = served.to_str().unwrap();
    // (--mod: the module built for the server, also copied there.)
    let copy = dir.join("copy.mod");
    let c = copy.to_str().unwrap();
    let mut child =
        mg(&root, &["watch", p, "--serve", "--dir", s, "--dm-password", dm, "--mod", c])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
    let out = child.stdout.take().unwrap();
    let mut typed = child.stdin.take().unwrap();
    let (send, events) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                let _ = send.send(v);
            }
        }
    });
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        next(&events, "watching");
        let tag = || {
            let m = mg_module::Module::open(&copy).unwrap();
            let info = m.gff(&mg_resman::ResKey::parse("module", mg_core::ResType::IFO).unwrap());
            let info = info.unwrap().unwrap();
            String::from_utf8_lossy(info.root.string("Mod_Tag").unwrap_or_default()).into_owned()
        };
        assert_ne!(tag(), "WATCHED", "the copy of the first build");
        let started = next(&events, "started");
        // The DM password given, the others random ones: printed, and
        // what the server was started with.
        let passwords = next(&events, "passwords");
        assert_eq!(passwords["dm"], dm, "{passwords}");
        let (player, admin) = (passwords["player"].as_str().unwrap(), &passwords["admin"]);
        assert!(player.len() > 8 && player != dm, "{passwords}");
        assert!(admin.as_str().unwrap().len() > 8, "{passwords}");
        let carried = |pid: &Value| {
            // (Read until the server's: just started, the process may
            // still be `mg`'s, before it has become the server.)
            let mut read = Vec::new();
            for _ in 0..100 {
                let Ok(args) = std::fs::read(format!("/proc/{pid}/cmdline")) else { return };
                read = args;
                if read.split(|b| *b == 0).any(|a| a == b"-dmpassword") {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let args: Vec<&[u8]> = read.split(|b| *b == 0).collect();
            let after = |flag: &str| {
                let at = args.iter().position(|a| *a == flag.as_bytes()).unwrap();
                String::from_utf8_lossy(args[at + 1]).into_owned()
            };
            assert_eq!(after("-dmpassword"), dm);
            assert_eq!(after("-playerpassword"), player);
        };
        carried(&started["pid"]);
        next(&events, "ready");
        // The server's own development folder is where changes go.
        let dev = served.join("development");
        let m = mg_module::Module::open(&project).unwrap();
        let script = (m.keys_of(mg_core::ResType::NSS))
            .find(|k| m.get(k).is_some_and(mg_script::outline::has_entry_point))
            .unwrap()
            .resref
            .to_string();
        let file = project.join(format!("{script}.nss"));
        let mut source = std::fs::read(&file).unwrap();
        source.extend_from_slice(b"\n// changed\n");
        std::fs::write(&file, source).unwrap();
        bump_mtime(&file);
        let synced = next(&events, "synced");
        assert!(dev.join(format!("{script}.ncs")).is_file(), "{synced}");

        // The module's own file changes: built again, and the server
        // started again on it, at its port.
        let set = mg(&root, &["set", p, "module.ifo", "Mod_Tag=WATCHED"]).output().unwrap();
        assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stdout));
        bump_mtime(&project.join("module.ifo"));
        next(&events, "rebuilt");
        let again = next(&events, "started");
        assert_eq!(again["port"], started["port"]);
        assert_ne!(again["pid"], started["pid"]);
        // (And its passwords: a DM keeps the one they had.)
        assert_eq!(next(&events, "passwords"), passwords);
        carried(&again["pid"]);
        next(&events, "ready");
        assert!(!dev.join(format!("{script}.ncs")).exists(), "the module has it now");
        assert_eq!(tag(), "WATCHED", "the copy of the module built again");

        // Told to stop, it stops the server and ends well.
        typed.write_all(b"/quit\n").unwrap();
        typed.flush().unwrap();
        let ended = next(&events, "ended");
        assert_eq!((&ended["how"], &ended["failed"]), (&"stopped".into(), &false.into()));
    }));
    if result.is_ok() {
        assert!(child.wait().unwrap().success());
    } else {
        let _ = child.kill();
        let _ = child.wait();
    }
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

/// With --test, the module's tests run (as `mg test` runs them, in a
/// server of their own) at the start and again after a change: here an
/// include its test reads, changed while the module is served.
#[test]
fn tests_run_again_after_a_change() {
    use std::io::Write;
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-watch-test");
    let (project, data) = (dir.join("chess"), dir.join("data"));
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let unpack = [chess.to_str().unwrap(), project.to_str().unwrap()];
    assert!(mg(&root, &[&["unpack"][..], &unpack[..]].concat()).status().unwrap().success());
    let include = project.join("watch_inc.nss");
    std::fs::write(&include, "int WatchValue() { return 2; }\n").unwrap();
    std::fs::write(
        project.join("test_watch.nss"),
        "#include \"mg_test\"\n#include \"watch_inc\"\nvoid main() { \
         AssertEqualInt(WatchValue(), 2, \"the include's value\"); }\n",
    )
    .unwrap();
    let mut child = mg(&root, &["watch", project.to_str().unwrap(), "--serve", "--test"])
        .env("MOONGLOW_DATA_DIR", &data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let out = child.stdout.take().unwrap();
    let mut typed = child.stdin.take().unwrap();
    let (send, events) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                let _ = send.send(v);
            }
        }
    });
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let first = next(&events, "tested");
        assert_eq!((&first["ok"], &first["passed"]), (&true.into(), &1.into()), "{first}");
        assert_eq!(first["tests"][0]["script"], "test_watch", "{first}");
        next(&events, "ready");
        // Watch holds the served folder across edits. Its test server
        // has finished and released its own folder by now.
        for kind in ["serve", "test"] {
            let mut runs = std::fs::read_dir(data.join("runs").join(kind)).unwrap();
            let lock = runs.next().unwrap().unwrap().path().join(".mg-lock");
            assert!(runs.next().is_none());
            let file = std::fs::File::options().write(true).open(lock).unwrap();
            if kind == "serve" {
                assert!(matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock)));
            } else {
                file.try_lock().unwrap();
            }
        }

        // The include changes: its includer is compiled, put out, and the
        // tests run again on it.
        std::fs::write(&include, "int WatchValue() { return 3; }\n").unwrap();
        bump_mtime(&include);
        let synced = next(&events, "synced");
        let compiled: Vec<&str> =
            synced["compiled"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert!(compiled.contains(&"test_watch"), "{synced}");
        let again = next(&events, "tested");
        assert_eq!((&again["ok"], &again["failed"]), (&false.into(), &1.into()), "{again}");
        let case = &again["tests"][0]["cases"][0];
        assert_eq!(case["detail"], "got 3, expected 2", "{again}");

        typed.write_all(b"/quit\n").unwrap();
        typed.flush().unwrap();
        next(&events, "ended");
    }));
    if result.is_ok() {
        assert!(child.wait().unwrap().success());
    } else {
        let _ = child.kill();
        let _ = child.wait();
    }
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

/// `--test`'s server is given NWNX as `mg test`'s is: `--nwnx` names a
/// folder with no NWNX in it, and the tests are not run for it.
#[cfg(target_os = "linux")]
#[test]
fn the_tests_server_takes_nwnx() {
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let dir = mg_testkit::scratch_dir("mg-watch-test-nwnx");
    let (project, dev, home) = (dir.join("chess"), dir.join("development"), dir.join("nwnx"));
    let chess = root.join("data/mod/Neverwinter Chess.mod");
    let unpack = [chess.to_str().unwrap(), project.to_str().unwrap()];
    assert!(mg(&root, &[&["unpack"][..], &unpack[..]].concat()).status().unwrap().success());
    std::fs::write(
        project.join("test_nwnx.nss"),
        "#include \"mg_test\"\nvoid main() { Assert(TRUE, \"true\"); }\n",
    )
    .unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let (p, d, h) = (project.to_str().unwrap(), dev.to_str().unwrap(), home.to_str().unwrap());
    let mut child = mg(&root, &["watch", p, "--dev-dir", d, "--test", "--nwnx", h])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let out = child.stdout.take().unwrap();
    let (send, events) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                let _ = send.send(v);
            }
        }
    });
    let note = loop {
        let note = next(&events, "note");
        let text = note["note"].as_str().unwrap_or_default().to_string();
        if text.starts_with("tests not run") {
            break text;
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    assert!(note.contains("NWNX's core") && note.contains(h), "{note}");
}

/// `--nwnx` (and `--env`, `--preload`) is for a server: --serve's or
/// --test's.
#[test]
fn nwnx_wants_a_server() {
    let dir = mg_testkit::scratch_dir("mg-watch-nwnx-alone");
    let (p, d) = (dir.join("none"), dir.join("development"));
    let out = crate::mg()
        .args(["watch", p.to_str().unwrap(), "--dev-dir", d.to_str().unwrap()])
        .args(["--nwnx", "x"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(said.contains("--serve") || said.contains("--test"), "{said}");
    assert!(!d.exists(), "nothing made");
}

/// `--test-filter` is --test's.
#[test]
fn the_test_filter_wants_test() {
    let dir = mg_testkit::scratch_dir("mg-watch-test-filter");
    let (p, d) = (dir.join("none"), dir.join("development"));
    let out = crate::mg()
        .args(["watch", p.to_str().unwrap(), "--dev-dir", d.to_str().unwrap()])
        .args(["--test-filter", "x"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(said.contains("--test"), "{said}");
    assert!(!d.exists(), "nothing made");
}

#[test]
fn watch_needs_a_data_folder_only_for_an_automatic_server_directory() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-watch-no-data");
    let project = dir.join("missing");
    let run = |explicit: bool| {
        let mut command = mg(&root, &["watch", project.to_str().unwrap(), "--serve"]);
        for key in ["MOONGLOW_DATA_DIR", "XDG_DATA_HOME", "HOME", "APPDATA"] {
            command.env_remove(key);
        }
        if explicit {
            command.arg("--dir").arg(dir.join("explicit"));
        }
        let out = command.output().unwrap();
        assert!(!out.status.success());
        format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
    };
    let automatic = run(false);
    assert!(automatic.contains("MOONGLOW_DATA_DIR"), "{automatic}");
    let data = dir.join("data");
    let failed = mg(&root, &["watch", project.to_str().unwrap(), "--serve"])
        .env("MOONGLOW_DATA_DIR", &data)
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert!(!data.join("runs").exists(), "a missing project leaves no persistent folder");
    let explicit = run(true);
    assert!(!explicit.contains("MOONGLOW_DATA_DIR"), "{explicit}");
    assert!(dir.join("explicit/development").is_dir());
}
