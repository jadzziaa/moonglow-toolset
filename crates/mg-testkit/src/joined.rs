//! The game's headless server and the game client joined to it, in one
//! sandbox (`tools/nwclient/run-server-and-client.sh`): for readings of
//! what a client sees of a server (the DM client's Creator, an NWSync
//! download, a woman's character's talk table).
//!
//! The server is started through [`mg_serve::Server::start`] with its
//! defaults (`-publicserver 0`, passwords nobody was told), the sandbox
//! script standing in for its program: the script reads the port and the
//! password the client joins with from the server's own arguments. The
//! sandbox's network is a loopback of its own; the client draws on the
//! off-screen display (`DISPLAY`, never `:0`), which [`start`] holds
//! ([`crate::display`]) for the rest of the test binary's run.
//!
//! **A CD key.** The sandboxed client has no Steam, so no CD key: its
//! Multiplayer asks for one ("Enter CD-KEY", seen 2026-10-29, 89.8193.37),
//! and `+connect` ends in "Your CD Key is unauthorized". A key is not made
//! up here: [`start`] takes the `cdkey.ini` that `MG_CLIENT_CDKEY` names
//! (the owner's to give; copied into the scratch user directory, never
//! sent anywhere but the sandbox's loopback, and removed from there when
//! the sandbox ends: the scratch folder is where pictures to share come
//! from) and is an error without it.
//! The server checks no key: its master server is out of reach in the
//! sandbox, so its `masterserver.key-authentication` is `if-reachable`
//! (with `always`, the default, nobody gets in without the master server).

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// How the client joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// A player, with the player password.
    Player,
    /// The DM client (`-dmc`), with the DM password.
    Dm,
}

/// A server and its client in one sandbox; both end when it is dropped.
#[derive(Debug)]
pub struct Joined {
    pub server: mg_serve::Server,
    /// The scratch directory: the client's user directory is `user`, the
    /// server's `server`.
    pub scratch: PathBuf,
    /// The CD key's copy in the client's user directory, removed when
    /// this goes (after `server`, so once the sandbox has ended).
    key: KeyCopy,
}

/// The copy of the owner's `cdkey.ini` in a scratch user directory:
/// removed when dropped, however the run ended ([`Joined::stop`], a
/// failed test's unwinding, a start that failed after the copy).
#[derive(Debug)]
struct KeyCopy(PathBuf);

impl KeyCopy {
    fn make(key: &Path, user: &Path) -> io::Result<KeyCopy> {
        // (The guard first: a copy cut short is removed too.)
        let copy = KeyCopy(user.join("cdkey.ini"));
        std::fs::copy(key, &copy.0)?;
        Ok(copy)
    }
}

impl Drop for KeyCopy {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The repository's root.
fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The server's user directory in `scratch`: where the module goes
/// (`modules/<name>.mod`) before [`start`].
pub fn server_dir(scratch: &Path) -> PathBuf {
    scratch.join("server")
}

/// The client's user directory in `scratch` (its `settings.tml`, its
/// `nwsync` folder after a download, its logs).
pub fn client_dir(scratch: &Path) -> PathBuf {
    scratch.join("user")
}

/// The CD key the client joins with: the file `MG_CLIENT_CDKEY` names.
pub fn cd_key() -> Option<PathBuf> {
    std::env::var_os("MG_CLIENT_CDKEY").map(PathBuf::from).filter(|p| p.is_file())
}

/// Starts the server on `<scratch>/server/modules/<module>.mod` and the
/// client joined to it as `join`; `web`, if given, is a folder served on
/// the sandbox's loopback over HTTP (an NWSync repository: the server is
/// given `-nwsyncurl` for it, and `server_args` would add `-nwsynchash`).
pub fn start(
    scratch: &Path,
    module: &str,
    join: Join,
    web: Option<&Path>,
    server_args: &[&str],
) -> io::Result<Joined> {
    start_with_server_env(scratch, module, join, web, server_args, &[])
}

/// [`start`], the server alone given `server_env` (NWNX's `LD_PRELOAD` and
/// settings: `mg_module::nwnx::Nwnx::server_env`), through a file in the
/// scratch directory the sandbox sources for it (`MG_SERVER_ENV`): not
/// the sandbox's shell or the client. What the server prints is then in
/// `<scratch>/server.out` ([`Joined::server_out`]).
pub fn start_with_server_env(
    scratch: &Path,
    module: &str,
    join: Join,
    web: Option<&Path>,
    server_args: &[&str],
    server_env: &[(OsString, OsString)],
) -> io::Result<Joined> {
    let key = cd_key().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "the sandboxed client has no CD key: MG_CLIENT_CDKEY names none (a cdkey.ini)",
        )
    })?;
    let root = crate::nwn_root()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no game install (NWN_ROOT)"))?;
    // The display lock, before the server and the client start (and before
    // anything of theirs is timed): kept to the end of the process, and the
    // script is told it is held, or it would wait for its own parent. The
    // display is read inside the hold (the holder before may have restarted
    // it), and the script checks it is the off-screen session's
    // (`headless.sh check`, which never takes :0).
    let display = held_display(crate::display::try_hold, || std::env::var("DISPLAY").ok())?;
    let user = client_dir(scratch);
    std::fs::create_dir_all(&user)?;
    let key = KeyCopy::make(&key, &user)?;
    let server = server_dir(scratch);
    std::fs::create_dir_all(&server)?;
    // (And the module kept loaded when the last player leaves: reloaded
    // then, as by default, the server advertises no NWSync manifest any
    // more, and a client that has just downloaded one, joining again,
    // finds the module's haks missing and leaves.)
    std::fs::write(
        server.join("settings.tml"),
        "[masterserver]\n\t[masterserver.key-authentication]\n\t\tmode = \"if-reachable\"\n\
         [server]\n\treload-when-empty = false\n",
    )?;
    let mut env: Vec<(OsString, OsString)> = Vec::new();
    if !server_env.is_empty() {
        // (Sourced by the sandbox's shell: each value in single quotes.)
        let mut text = String::new();
        for (k, v) in server_env {
            let (k, v) = (k.to_string_lossy(), v.to_string_lossy());
            if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(io::Error::other(format!("not a variable's name: {k}")));
            }
            text.push_str(&format!("{k}='{}'\n", v.replace('\'', "'\\''")));
        }
        let file = scratch.join("server.env");
        std::fs::write(&file, text)?;
        env.push(("MG_SERVER_ENV".into(), file.into()));
    }
    env.extend::<[(OsString, OsString); 5]>([
        ("MG_SCRATCH".into(), scratch.into()),
        ("MG_CLIENT".into(), if join == Join::Dm { "dm" } else { "player" }.into()),
        ("NWN_ROOT".into(), root.into()),
        ("DISPLAY".into(), display.into()),
        ("MOONGLOW_LOCKS_HELD".into(), locks_held().into()),
    ]);
    // (`<scratch>/client-settings.tml`, if there is one: the client's
    // settings put back before each start.)
    let settings = scratch.join("client-settings.tml");
    if settings.is_file() {
        env.push(("MG_CLIENT_SETTINGS".into(), settings.into()));
    }
    if let Some(web) = web {
        env.push(("MG_WEB".into(), web.into()));
        // (The client ends itself after an NWSync download, and its own
        // restart doesn't come back in the sandbox: started once more, or
        // as many times as `MG_CLIENT_RUNS` says.)
        let runs = std::env::var("MG_CLIENT_RUNS").unwrap_or_else(|_| "2".into());
        env.push(("MG_CLIENT_RUNS".into(), runs.into()));
    }
    let server = mg_serve::Server::start(&mg_serve::Options {
        server: repo().join("tools/nwclient/run-server-and-client.sh"),
        user_dir: server,
        module: module.into(),
        name: "moonglow-test".into(),
        env,
        args: server_args.iter().map(Into::into).collect(),
        ..Default::default()
    })?;
    Ok(Joined { server, scratch: scratch.to_path_buf(), key })
}

/// The display, read once `hold` has the display lock (the off-screen
/// display is given: none is assumed, as a default once sent the client to
/// the desktop's).
fn held_display(
    hold: impl FnOnce() -> Result<(), String>,
    display: impl FnOnce() -> Option<String>,
) -> io::Result<String> {
    hold().map_err(io::Error::other)?;
    display().filter(|d| !d.is_empty()).ok_or_else(|| {
        io::Error::other("DISPLAY is not set: give the off-screen display (headless.sh start)")
    })
}

/// What the sandbox's script is told is held (`display::held_by_us`): the
/// display and the quiet lock, alone too where this process holds it so.
fn locks_held() -> String {
    crate::display::held_list().join(",")
}

impl Joined {
    /// What the server printed, where it was started with an environment
    /// of its own ([`start_with_server_env`]): NWNX's lines.
    pub fn server_out(&self) -> String {
        std::fs::read(self.scratch.join("server.out"))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default()
    }

    /// The client's log (the game's engine log of the client).
    pub fn client_log(&self) -> String {
        std::fs::read_to_string(client_dir(&self.scratch).join("logs/nwengineLog.txt"))
            .unwrap_or_default()
    }

    /// Waits until the server's log has a line containing `line`, or
    /// `patience` passes; whether it came.
    pub fn wait_for(&self, line: &str, patience: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < patience {
            if self.server.log().contains(line) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        false
    }

    /// The client's window as `<scratch>/<name>.png`; whether it was taken.
    pub fn winshot(&self, name: &str) -> Option<PathBuf> {
        let shot = self.scratch.join(format!("{name}.png"));
        Command::new("python3")
            .arg(repo().join("tools/aurora/xdrive.py"))
            .args(["winshot", "Neverwinter Nights: Enhanced Edition"])
            .arg(&shot)
            .status()
            .is_ok_and(|s| s.success())
            .then_some(shot)
    }

    /// Ends the sandbox (the server and the client with it), and removes
    /// the CD key's copy from the scratch directory (as dropping this
    /// does).
    pub fn stop(mut self) {
        self.server.stop(Duration::from_secs(1));
        drop(self.key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The CD key's copy is gone from the scratch user directory once its
    /// run has ended, and the owner's file is as it was.
    #[test]
    fn the_cd_key_s_copy_goes_with_the_run() {
        let dir = crate::scratch_dir("joined-key-copy");
        let user = client_dir(&dir);
        std::fs::create_dir_all(&user).unwrap();
        let owners = dir.join("owners-cdkey.ini");
        std::fs::write(&owners, "[NWN1]\nYourKey=not-a-key\n").unwrap();
        let copy = KeyCopy::make(&owners, &user).unwrap();
        assert_eq!(std::fs::read(user.join("cdkey.ini")).unwrap(), std::fs::read(&owners).unwrap());
        drop(copy);
        assert!(!user.join("cdkey.ini").exists() && owners.is_file());
        // A key that isn't there: nothing left behind.
        assert!(KeyCopy::make(&dir.join("none.ini"), &user).is_err());
        assert!(!user.join("cdkey.ini").exists());
    }

    /// The display is read only once the lock is held, and not at all where
    /// the hold is refused (the refusal is the error); the script is told
    /// what `display::held_by_us` tells one: the quiet lock and the display.
    #[test]
    fn the_display_is_read_inside_the_hold_and_the_script_told_quiet() {
        let order = std::cell::RefCell::new(Vec::new());
        let got = held_display(
            || {
                order.borrow_mut().push("hold");
                Ok(())
            },
            || {
                order.borrow_mut().push("read");
                Some(":5".into())
            },
        );
        assert_eq!(got.unwrap(), ":5");
        assert_eq!(*order.borrow(), ["hold", "read"]);
        order.borrow_mut().clear();
        let refused = held_display(
            || Err("the off-screen display is still held after 0 min: nothing was run".into()),
            || {
                order.borrow_mut().push("read");
                None
            },
        );
        assert!(refused.unwrap_err().to_string().starts_with("the off-screen display is still"));
        assert!(order.borrow().is_empty());
        let unset = held_display(|| Ok(()), || Some(String::new()));
        assert!(unset.unwrap_err().to_string().starts_with("DISPLAY is not set"));
        let held = locks_held();
        let names: Vec<&str> = held.split(',').collect();
        assert!(names.contains(&"quiet") && names.contains(&"display"), "{held}");
        let mut c = Command::new("true");
        crate::display::held_by_us(&mut c);
        let told = c.get_envs().find(|(k, _)| *k == "MOONGLOW_LOCKS_HELD").and_then(|(_, v)| v);
        assert_eq!(told.unwrap().to_string_lossy(), held);
    }

    const START_CHILD: &str = "MG_JOINED_TEST_START_CHILD";

    /// The child's side of [`start_holds_the_display_before_it_reads_it`]:
    /// says what `start_with_server_env` gave (an error, or that it
    /// started, which the test never lets it).
    #[test]
    fn the_child_starts_joined() {
        let Some(scratch) = std::env::var_os(START_CHILD) else { return };
        let got = start_with_server_env(Path::new(&scratch), "none", Join::Player, None, &[], &[]);
        println!("STARTED {:?}", got.err().map(|e| e.to_string()));
    }

    /// `start_with_server_env` itself, in a process of its own (the
    /// display hold is the process's): under an ancestor's library lock
    /// its hold is refused by the order and that is the error, though
    /// `DISPLAY` is set; under an ancestor's display the hold takes
    /// nothing and then `DISPLAY` is read, and missing, is the error.
    /// Neither starts anything (no user directory is made).
    #[cfg(unix)]
    #[test]
    fn start_holds_the_display_before_it_reads_it() {
        let dir = crate::scratch_dir("joined-start-hold");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let key = dir.join("cdkey.ini");
        std::fs::write(&key, "[NWN1]\nYourKey=not-a-key\n").unwrap();
        let started = |held: &str, display: Option<&str>| {
            let mut c = Command::new(std::env::current_exe().unwrap());
            c.args(["--exact", "joined::tests::the_child_starts_joined", "--nocapture"])
                .env(START_CHILD, &dir)
                .env("MG_CLIENT_CDKEY", &key)
                .env("MOONGLOW_LOCKS_HELD", held)
                .env("MOONGLOW_ORACLE", dir.join("oracle"))
                .env("XDG_STATE_HOME", dir.join("state"))
                .env("MOONGLOW_LOCK_WAIT", "0")
                .env_remove("DISPLAY");
            if let Some(d) = display {
                c.env("DISPLAY", d);
            }
            let out = c.output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.lines().find_map(|l| l.strip_prefix("STARTED ").map(String::from)).unwrap_or(text)
        };
        let refused = started("library,quiet", Some(":5"));
        if refused.contains("no game install") {
            eprintln!("skipped: no game install for start's own checks");
            return;
        }
        assert!(refused.starts_with("Some(\"display comes before library"), "{refused}");
        let unset = started("display,quiet", None);
        assert!(unset.starts_with("Some(\"DISPLAY is not set"), "{unset}");
        assert!(!client_dir(&dir).exists() && !server_dir(&dir).exists(), "nothing started");
        assert!(!dir.join("oracle").exists(), "no display lock taken");
    }

    /// `run-server-and-client.sh` with `MG_CLIENT=none` runs the server with
    /// no display (none checked, none put in the sandbox), and an earlier
    /// run's server log is gone before the server starts; with a client, the
    /// display is still asked for. (A stand-in server in a stand-in install.)
    #[cfg(target_os = "linux")]
    #[test]
    fn a_server_alone_needs_no_display_and_no_old_log() {
        use std::os::unix::fs::PermissionsExt;
        if !Command::new("bwrap").arg("--version").output().is_ok_and(|o| o.status.success()) {
            eprintln!("skipped: no bwrap");
            return;
        }
        let dir = crate::scratch_dir("joined-server-alone");
        let nwn = dir.join("install");
        let bin = nwn.join("bin/linux-x86");
        std::fs::create_dir_all(&bin).unwrap();
        let server = bin.join("nwserver-linux");
        std::fs::write(
            &server,
            "#!/bin/sh\nif [ -e \"$LOGS/nwserverLog1.txt\" ]; then echo old; else echo clean; fi \
             > \"$SCRATCH/seen.txt\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&server, std::fs::Permissions::from_mode(0o755)).unwrap();
        let user = dir.join("server");
        std::fs::create_dir_all(user.join("logs.0")).unwrap();
        let run = |client: &str| {
            std::fs::write(user.join("logs.0/nwserverLog1.txt"), "Loading Module\n").unwrap();
            let _ = std::fs::remove_file(dir.join("seen.txt"));
            Command::new(repo().join("tools/nwclient/run-server-and-client.sh"))
                .args(["-userdirectory"])
                .arg(&user)
                .args(["-module", "none"])
                .env("MG_SCRATCH", &dir)
                .env("MG_CLIENT", client)
                .env("NWN_ROOT", &nwn)
                .env("MOONGLOW_ORACLE", dir.join("oracle"))
                .env("XDG_STATE_HOME", dir.join("state"))
                .env("MOONGLOW_LOCK_WAIT", "0")
                .env_remove("DISPLAY")
                .env_remove("MOONGLOW_LOCKS_HELD")
                .output()
                .unwrap()
        };
        let out = run("none");
        assert!(out.status.success(), "{out:?}");
        assert_eq!(std::fs::read_to_string(dir.join("seen.txt")).unwrap(), "clean\n");
        let out = run("player");
        assert!(!out.status.success(), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("DISPLAY is not set"), "{out:?}");
        assert!(!dir.join("seen.txt").exists());
    }
}
