//! Keep a corridor failure outside the folder emptied by the next run.
//! The server makes its own private user files. Never follow links out
//! of the test tree or collect other processes' arguments or environment.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use mg_core::sha1::hex;
use mg_core::sha256::Sha256;

fn digest(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut block = [0; 16384];
    loop {
        let n = file.read(&mut block)?;
        if n == 0 {
            return Ok(hex(&hash.finish()));
        }
        hash.update(&block[..n]);
    }
}

fn load() -> String {
    if !cfg!(target_os = "linux") {
        return "unavailable".into();
    }
    let Ok(load) = fs::read_to_string("/proc/loadavg") else {
        return "unavailable".into();
    };
    // Only aggregate counts of known workloads. No PIDs or paths.
    let mut builds = 0;
    let mut servers = 0;
    for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().parse::<u32>().is_err() {
            continue;
        }
        if let Ok(name) = fs::read_to_string(entry.path().join("comm")) {
            match name.trim() {
                "cargo" | "rustc" | "clippy-driver" => builds += 1,
                "nwserver-linux" => servers += 1,
                _ => {}
            }
        }
    }
    let averages = load.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
    format!("{averages}, build processes {builds}, servers {servers}")
}

fn read_only(path: &Path) -> io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions)
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)?;
            read_only(&target)?;
        }
    }
    Ok(())
}

pub(super) struct OnFailure<'a> {
    dir: &'a Path,
    start: String,
    inputs: String,
    pub(super) log: String,
}

impl<'a> OnFailure<'a> {
    pub(super) fn new(dir: &'a Path, model: &str) -> Self {
        let mut inputs = String::new();
        for file in
            ["mg_probe.nss", "mg_probe.ncs", &format!("{model}.wok"), "user/modules/mg_steps.mod"]
        {
            let hash = digest(&dir.join(file)).unwrap_or_else(|e| format!("unavailable ({e})"));
            inputs.push_str(&format!("{hash}  {file}\n"));
        }
        // A passing run's inputs can be compared with a failure's.
        eprintln!("walker inputs (SHA-256)\n{inputs}");
        Self { dir, start: load(), inputs, log: String::new() }
    }

    fn save(&self) -> io::Result<()> {
        let end = load();
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let name = self.dir.file_name().ok_or_else(|| io::Error::other("no scratch name"))?;
        let out = self.dir.with_file_name(format!(
            "{}_failed_{}_{time}",
            name.to_string_lossy(),
            std::process::id()
        ));
        let builder = &mut fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&out)?;
        let _ = writeln!(io::stderr(), "walker failure evidence in {}", out.display());
        let write = |name: &str, data: &str| {
            let path = out.join(name);
            fs::write(&path, data)?;
            read_only(&path)
        };
        let revision = std::process::Command::new("git")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["rev-parse", "--verify", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_else(|| "unavailable".into());
        // Record only whether files had changed. Avoid rewriting the
        // index or saving paths from the developer's working tree.
        let dirty = std::process::Command::new("git")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["--no-optional-locks", "status", "--porcelain=v1"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| if o.stdout.is_empty() { "no" } else { "yes" })
            .unwrap_or("unavailable");
        let binary = std::env::current_exe()
            .and_then(|p| digest(&p))
            .unwrap_or_else(|_| "unavailable".into());
        let paths: String = self
            .log
            .lines()
            .filter_map(|line| line.split_once("MG_AT "))
            .map(|(_, sample)| format!("{sample}\n"))
            .collect();
        write("server.log", &self.log)?;
        write("paths.txt", &paths)?;
        write(
            "context.txt",
            &format!(
                "checkout HEAD {revision}\ncheckout dirty {dirty}\ntest executable SHA-256 {binary}\nload before server {0}\nload at failure {end}\ninputs SHA-256\n{1}",
                self.start, self.inputs
            ),
        )?;
        copy_tree(self.dir, &out.join("scratch"))
    }
}

impl Drop for OnFailure<'_> {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Err(e) = self.save()
        {
            let _ = writeln!(io::stderr(), "could not preserve all of {}: {e}", self.dir.display());
        }
    }
}

#[test]
fn a_failed_walk_survives_the_next_scratch_cleanup() {
    let base = mg_testkit::scratch_dir("walk-failure-capture");
    let dir = base.join("steps");
    fs::create_dir_all(dir.join("user/modules")).unwrap();
    for file in ["mg_probe.nss", "mg_probe.ncs", "tile.wok", "user/modules/mg_steps.mod"] {
        fs::write(dir.join(file), file).unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&base, dir.join("outside")).unwrap();
    let log = "time MG_AT miss|1|57.400|21.751|0.000\nMG_DONE\n";
    let failed = std::panic::catch_unwind(|| {
        let mut keep = OnFailure::new(&dir, "tile");
        keep.log = log.into();
        panic!("simulated walker failure");
    });
    assert!(failed.is_err());
    assert!(!dir.join("tile.wok").metadata().unwrap().permissions().readonly());
    fs::remove_dir_all(&dir).unwrap();
    let saved = fs::read_dir(&base).unwrap().next().unwrap().unwrap().path();
    assert_eq!(fs::read_to_string(saved.join("server.log")).unwrap(), log);
    assert_eq!(
        fs::read_to_string(saved.join("paths.txt")).unwrap(),
        "miss|1|57.400|21.751|0.000\n"
    );
    let context = fs::read_to_string(saved.join("context.txt")).unwrap();
    assert!(context.lines().any(|line| matches!(
        line,
        "checkout dirty yes" | "checkout dirty no" | "checkout dirty unavailable"
    )));
    assert!(context.contains("load at failure") && context.contains("checkout HEAD"));
    assert!(!saved.join("scratch/outside").exists());
    for file in ["mg_probe.nss", "mg_probe.ncs", "tile.wok", "user/modules/mg_steps.mod"] {
        let path = saved.join("scratch").join(file);
        assert_eq!(fs::read_to_string(&path).unwrap(), file);
        assert!(path.metadata().unwrap().permissions().readonly());
        assert!(context.contains(&format!("{}  {file}", digest(&path).unwrap())));
    }
}
