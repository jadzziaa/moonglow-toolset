//! Installing an update made ready ([`crate::Staged`]): as steps, in
//! order, so that what is run on Windows and macOS is a list the tests
//! read here.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::stage::{PREFIX, Ready, Staged};
use crate::{Kind, verify};

/// The last install's outcome, in the updates' cache folder: the window
/// is gone as Moonglow closes, so the next start logs it ([`take_report`]).
pub const REPORT: &str = "last-install.txt";

/// How long a program an install waits for may take (mounting a disk
/// image of some tens of megabytes and copying an app out of it take
/// seconds): one still running then is stopped, and the step fails.
pub const RUN_LIMIT: std::time::Duration = std::time::Duration::from_secs(300);

/// A step of an install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The AppImage's entire install. Changes to launchers must also be
    /// recoverable if the program stops between two renames.
    #[cfg(target_os = "linux")]
    AppImage {
        image: Box<crate::kind::AppImage>,
        file: PathBuf,
        hash: verify::Hash,
        cache: PathBuf,
    },
    /// A program run, waited for (with nothing on its input, for at most
    /// [`RUN_LIMIT`], and failing unless it succeeds), or started and
    /// left. The system's own tools are named by their full paths: a
    /// `hdiutil` earlier on `PATH` is not the one an update is mounted
    /// with.
    Run {
        program: PathBuf,
        args: Vec<OsString>,
        wait: bool,
    },
    /// A rename in one volume: atomic, and undone if a later step fails.
    Rename {
        from: PathBuf,
        to: PathBuf,
    },
    CreateDir(PathBuf),
    /// Removed, whatever it holds; a failure is no failure (what is left is
    /// removed at the next start).
    RemoveAll(PathBuf),
    /// Fails unless the path is there (saying what is missing).
    Exists(PathBuf, String),
}

/// How Moonglow is started again once it is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Restart {
    /// That program (the AppImage itself, not the program inside its
    /// mount, which goes when it exits).
    Exe(PathBuf),
    /// The macOS app, through `open -n`.
    Open(PathBuf),
    /// The installer starts it when it is done.
    ByInstaller,
}

fn step_error(step: &Step, e: impl std::fmt::Display) -> String {
    match step {
        #[cfg(target_os = "linux")]
        Step::AppImage { image, .. } => format!("can't update {}: {e}", image.path.display()),
        Step::Run { program, .. } => format!("{} failed: {e}", program.display()),
        Step::Rename { from, to } => {
            format!("can't move {} to {}: {e}", from.display(), to.display())
        }
        Step::CreateDir(p) => format!("can't make {}: {e}", p.display()),
        Step::RemoveAll(p) => format!("can't remove {}: {e}", p.display()),
        Step::Exists(_, what) => format!("{what} is missing: {e}"),
    }
}

fn one(step: &Step) -> Result<(), String> {
    one_within(step, RUN_LIMIT)
}

fn one_within(step: &Step, limit: std::time::Duration) -> Result<(), String> {
    match step {
        #[cfg(target_os = "linux")]
        Step::AppImage { image, file, hash, cache } => {
            image.install(file, hash, cache).map_err(|e| step_error(step, e))
        }
        Step::Run { program, args, wait } => {
            let mut command = std::process::Command::new(program);
            command.args(args);
            if *wait {
                let out = mg_core::process::output_within(&mut command, limit)
                    .map_err(|e| step_error(step, e))?;
                if !out.status.success() {
                    let said = String::from_utf8_lossy(&out.stderr);
                    let said = said.trim().lines().last().unwrap_or_default().to_string();
                    return Err(match said.is_empty() {
                        true => step_error(step, out.status),
                        false => step_error(step, format!("{} ({said})", out.status)),
                    });
                }
            } else {
                command.spawn().map_err(|e| step_error(step, e))?;
            }
            Ok(())
        }
        Step::Rename { from, to } => std::fs::rename(from, to).map_err(|e| step_error(step, e)),
        Step::CreateDir(p) => std::fs::create_dir_all(p).map_err(|e| step_error(step, e)),
        Step::RemoveAll(p) => {
            let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
            Ok(())
        }
        Step::Exists(p, _) => {
            if p.exists() {
                Ok(())
            } else {
                Err(step_error(step, "not there"))
            }
        }
    }
}

/// Runs `steps` in order; at a failure, the renames done are undone, last
/// first, and the failure said.
pub fn run(steps: &[Step]) -> Result<(), String> {
    for (i, step) in steps.iter().enumerate() {
        if let Err(e) = one(step) {
            for done in steps[..i].iter().rev() {
                if let Step::Rename { from, to } = done {
                    let _ = std::fs::rename(to, from);
                }
            }
            return Err(e);
        }
    }
    Ok(())
}

/// Runs every one of `steps`, whatever fails, and says the first failure.
pub fn run_all(steps: &[Step]) -> Result<(), String> {
    let mut first = None;
    for step in steps {
        if let Err(e) = one(step) {
            first.get_or_insert(e);
        }
    }
    first.map_or(Ok(()), Err)
}

/// The Windows installer's command line: silent, into the same folder, for
/// the same users, closing what holds its files, and (`restart`) starting
/// Moonglow when done (its `[Run]` entry, `packaging/windows/moonglow.iss`).
pub fn installer_args(dir: &Path, all_users: bool, log: &Path, restart: bool) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "/SILENT",
        "/SUPPRESSMSGBOXES",
        "/NORESTART",
        "/SP-",
        "/CLOSEAPPLICATIONS",
        if all_users { "/ALLUSERS" } else { "/CURRENTUSER" },
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    let mut d = OsString::from("/DIR=");
    d.push(dir);
    args.push(d);
    let mut l = OsString::from("/LOG=");
    l.push(log);
    args.push(l);
    if restart {
        args.push("/MOONGLOWRESTART=1".into());
    }
    args
}

/// Every file under `dir`, as paths in it.
fn files_in(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel) = stack.pop() {
        let entries = std::fs::read_dir(dir.join(&rel))
            .map_err(|e| format!("can't read {}: {e}", dir.display()))?;
        for e in entries.flatten() {
            let path = rel.join(e.file_name());
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The steps that install `staged` as Moonglow closes (`cache`: the
/// updates' cache folder, for the installer's log), and how Moonglow is
/// started again after.
pub fn plan(staged: &Staged, restart: bool, cache: &Path) -> Result<(Vec<Step>, Restart), String> {
    Ok(match (&staged.kind, &staged.ready) {
        #[cfg(target_os = "linux")]
        (Kind::AppImage(image), Ready::Image { file, hash }) => (
            vec![Step::AppImage {
                image: image.clone(),
                file: file.clone(),
                hash: *hash,
                cache: cache.to_owned(),
            }],
            Restart::Exe(image.destination()),
        ),
        #[cfg(not(target_os = "linux"))]
        (Kind::AppImage(image), Ready::Image { file, .. }) => (
            vec![Step::Rename { from: file.clone(), to: image.path.clone() }],
            Restart::Exe(image.path.clone()),
        ),
        (Kind::AppImage(image), Ready::Installed) => (Vec::new(), Restart::Exe(image.path.clone())),
        (Kind::WindowsInstaller { dir, all_users }, Ready::Installer { file, .. }) => (
            vec![Step::Run {
                program: file.clone(),
                args: installer_args(dir, *all_users, &cache.join("install.log"), restart),
                wait: false,
            }],
            Restart::ByInstaller,
        ),
        (Kind::WindowsZip { dir }, Ready::Files { dir: new, .. }) => {
            // Each file the zip holds: the old one moved aside (a running
            // program can be moved on Windows, not overwritten), the new
            // one into its place. Nothing else of the folder is touched.
            let old = dir.join(format!("{PREFIX}old"));
            let mut steps = vec![Step::RemoveAll(old.clone())];
            for rel in files_in(new)? {
                let (from, to) = (new.join(&rel), dir.join(&rel));
                if let Some(parent) = to.parent() {
                    steps.push(Step::CreateDir(parent.to_path_buf()));
                }
                if to.exists() {
                    let aside = old.join(&rel);
                    steps.push(Step::CreateDir(aside.parent().unwrap_or(&old).to_path_buf()));
                    steps.push(Step::Rename { from: to.clone(), to: aside });
                }
                steps.push(Step::Rename { from, to });
            }
            steps.push(Step::RemoveAll(new.clone()));
            (steps, Restart::Exe(dir.join("moonglow.exe")))
        }
        (Kind::MacApp { app }, Ready::App { app: new, .. }) => {
            // The app moved aside, the new one into its place (undone if
            // that fails), the old one removed.
            let old = app.with_file_name(format!("{PREFIX}old.app"));
            (
                vec![
                    Step::RemoveAll(old.clone()),
                    Step::Rename { from: app.clone(), to: old.clone() },
                    Step::Rename { from: new.clone(), to: app.clone() },
                    Step::RemoveAll(old),
                ],
                Restart::Open(app.clone()),
            )
        }
        (kind, ready) => return Err(format!("{ready:?} doesn't install {}", kind.what())),
    })
}

/// Installs `staged` (its files checked again first: the image or the
/// installer by its hash, the unpacked zip and the copied-out app by the
/// hash of all their files, which have waited beside the program since
/// they were made ready) and says how to start Moonglow again.
pub fn install(staged: &Staged, restart: bool, cache: &Path) -> Result<Restart, String> {
    match &staged.ready {
        // On Linux the image step checks the hash under the installation lock.
        #[cfg(target_os = "linux")]
        Ready::Image { .. } => {}
        #[cfg(not(target_os = "linux"))]
        Ready::Image { file, hash } => verify::still(file, hash)?,
        Ready::Installer { file, hash } => verify::still(file, hash)?,
        Ready::Files { dir: tree, seal } | Ready::App { app: tree, seal } => {
            verify::still_tree(tree, seal)?
        }
        Ready::Installed => {}
    }
    let (steps, again) = plan(staged, restart, cache)?;
    run(&steps)?;
    // A volume without link support keeps its existing name. A successful
    // migration leaves a link to the planned path.
    #[cfg(target_os = "linux")]
    if let (Kind::AppImage(image), Ready::Image { .. }) = (&staged.kind, &staged.ready)
        && !image.path.is_symlink()
    {
        return Ok(Restart::Exe(image.path.clone()));
    }
    Ok(again)
}

impl Staged {
    /// Install Now leaves this program running. Both the eventual restart
    /// and a further update before then use the newly installed image.
    pub fn install_image(&mut self, cache: &Path) -> Result<(), String> {
        if !matches!((&self.kind, &self.ready), (Kind::AppImage(_), Ready::Image { .. })) {
            return Err("no AppImage ready to install".into());
        }
        let Restart::Exe(path) = install(self, false, cache)? else { unreachable!() };
        let Kind::AppImage(image) = &mut self.kind else { unreachable!() };
        image.path = path;
        #[cfg(target_os = "linux")]
        image.installed.updated(&image.path, self.version.clone());
        self.ready = Ready::Installed;
        Ok(())
    }
}

/// The outcome of an install as Moonglow closed, kept for the next start.
pub fn write_report(cache: &Path, text: &str) {
    let _ = std::fs::create_dir_all(cache);
    let _ = std::fs::write(cache.join(REPORT), text);
}

/// The last install's outcome, if one is waiting to be said (and then
/// forgotten).
pub fn take_report(cache: &Path) -> Option<String> {
    let path = cache.join(REPORT);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Version;

    fn staged(kind: Kind, ready: Ready) -> Staged {
        Staged { version: Version::parse("3.3.0").unwrap(), kind, ready }
    }

    /// A program an install waits for that doesn't end (a disk image
    /// asking to agree to a license) is stopped at the limit and the step
    /// fails; one that fails says what it wrote; nothing reads the
    /// terminal's input.
    #[cfg(unix)]
    #[test]
    fn a_program_that_hangs_fails_its_step() {
        let run = |program: &str, args: &[&str]| Step::Run {
            program: program.into(),
            args: args.iter().map(OsString::from).collect(),
            wait: true,
        };
        let started = std::time::Instant::now();
        let limit = std::time::Duration::from_millis(200);
        let e = one_within(&run("sleep", &["30"]), limit).unwrap_err();
        assert!(e.starts_with("sleep failed: ") && e.contains("was stopped"), "{e}");
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
        one(&run("sh", &["-c", "read line; test -z \"$line\""])).unwrap();
        let e = one(&run("sh", &["-c", "echo no such image >&2; exit 2"])).unwrap_err();
        assert!(e.contains("no such image"), "{e}");
    }

    /// An unpacked zip (or a copied-out app) with a file changed, added
    /// or taken away since it was made ready is refused, and nothing of
    /// the program is touched; as it was, it is installed.
    #[test]
    fn unpacked_files_changed_since_they_were_checked_are_refused() {
        let dir = crate::tests::scratch("install-sealed");
        let (program, new) = (dir.join("Moonglow"), dir.join("Moonglow/.moonglow-update-3.3.0"));
        std::fs::create_dir_all(new.join("manual")).unwrap();
        std::fs::write(program.join("moonglow.exe"), "old").unwrap();
        std::fs::write(new.join("moonglow.exe"), "new").unwrap();
        std::fs::write(new.join("manual/01.md"), "a chapter").unwrap();
        let seal = verify::hash_tree(&new).unwrap();
        let s = staged(
            Kind::WindowsZip { dir: program.clone() },
            Ready::Files { dir: new.clone(), seal },
        );
        let refused = |what: &str| {
            let e = install(&s, false, &dir.join("cache")).unwrap_err();
            assert!(e.contains("changed after it was checked"), "{what}: {e}");
            assert_eq!(std::fs::read(program.join("moonglow.exe")).unwrap(), b"old", "{what}");
        };
        std::fs::write(new.join("moonglow.exe"), "evil").unwrap();
        refused("a file changed");
        std::fs::write(new.join("moonglow.exe"), "new").unwrap();
        std::fs::write(new.join("extra.dll"), "planted").unwrap();
        refused("a file added");
        std::fs::remove_file(new.join("extra.dll")).unwrap();
        std::fs::rename(new.join("manual/01.md"), new.join("manual/02.md")).unwrap();
        refused("a file renamed");
        std::fs::rename(new.join("manual/02.md"), new.join("manual/01.md")).unwrap();
        install(&s, false, &dir.join("cache")).unwrap();
        assert_eq!(std::fs::read(program.join("moonglow.exe")).unwrap(), b"new");
    }

    #[test]
    fn the_windows_installer_runs_silently_into_the_same_folder() {
        let dir = PathBuf::from(r"C:\Users\me\AppData\Local\Programs\Moonglow Toolset");
        let cache = PathBuf::from(r"C:\Users\me\AppData\Local\moonglow\cache\updates");
        let file = cache.join("Moonglow-3.3.0-windows-x64-setup.exe");
        let s = staged(
            Kind::WindowsInstaller { dir: dir.clone(), all_users: false },
            Ready::Installer { file: file.clone(), hash: [0; 32] },
        );
        let (steps, again) = plan(&s, true, &cache).unwrap();
        assert_eq!(again, Restart::ByInstaller);
        let [Step::Run { program, args, wait: false }] = steps.as_slice() else {
            panic!("{steps:?}")
        };
        assert_eq!(program, &file);
        let args: Vec<_> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(
            args,
            [
                "/SILENT".to_string(),
                "/SUPPRESSMSGBOXES".into(),
                "/NORESTART".into(),
                "/SP-".into(),
                "/CLOSEAPPLICATIONS".into(),
                "/CURRENTUSER".into(),
                format!("/DIR={}", dir.display()),
                format!("/LOG={}", cache.join("install.log").display()),
                "/MOONGLOWRESTART=1".into(),
            ]
        );
        // For all users (under Program Files), and installed at the next
        // start without a restart.
        let all = staged(
            Kind::WindowsInstaller {
                dir: r"C:\Program Files\Moonglow Toolset".into(),
                all_users: true,
            },
            Ready::Installer { file, hash: [0; 32] },
        );
        let (steps, _) = plan(&all, false, &cache).unwrap();
        let Step::Run { args, .. } = &steps[0] else { panic!() };
        assert!(args.contains(&"/ALLUSERS".into()));
        assert!(!args.contains(&"/MOONGLOWRESTART=1".into()));
    }

    #[test]
    fn the_macos_app_is_moved_aside_then_the_new_one_into_its_place() {
        let s = staged(
            Kind::MacApp { app: "/Applications/Moonglow Toolset.app".into() },
            Ready::App { app: "/Applications/.moonglow-update-3.3.0.app".into(), seal: [0; 32] },
        );
        let (steps, again) = plan(&s, true, Path::new("/c")).unwrap();
        assert_eq!(again, Restart::Open("/Applications/Moonglow Toolset.app".into()));
        assert_eq!(
            steps,
            [
                Step::RemoveAll("/Applications/.moonglow-update-old.app".into()),
                Step::Rename {
                    from: "/Applications/Moonglow Toolset.app".into(),
                    to: "/Applications/.moonglow-update-old.app".into()
                },
                Step::Rename {
                    from: "/Applications/.moonglow-update-3.3.0.app".into(),
                    to: "/Applications/Moonglow Toolset.app".into()
                },
                Step::RemoveAll("/Applications/.moonglow-update-old.app".into()),
            ]
        );
    }

    /// The swap run on folders here, as the Mac's would be: done, and
    /// undone when its second rename fails.
    #[test]
    fn the_app_swap_is_undone_when_it_fails() {
        let dir = crate::tests::scratch("install-swap");
        let app = dir.join("Moonglow Toolset.app");
        let new = dir.join(".moonglow-update-3.3.0.app");
        for (d, v) in [(&app, "old"), (&new, "new")] {
            std::fs::create_dir_all(d.join("Contents/MacOS")).unwrap();
            std::fs::write(d.join("Contents/MacOS/moonglow"), v).unwrap();
        }
        let seal = verify::hash_tree(&new).unwrap();
        let s = staged(Kind::MacApp { app: app.clone() }, Ready::App { app: new.clone(), seal });
        let read = || std::fs::read_to_string(app.join("Contents/MacOS/moonglow")).unwrap();
        // The new one gone before it is swapped in: the install says so
        // before it moves anything, and the swap's own steps, run all the
        // same, put the old one back.
        std::fs::rename(&new, dir.join("elsewhere")).unwrap();
        let e = install(&s, true, &dir).unwrap_err();
        assert!(e.contains("can't read"), "{e}");
        let e = run(&plan(&s, true, &dir).unwrap().0).unwrap_err();
        assert!(e.contains("can't move"), "{e}");
        assert_eq!(read(), "old");
        assert!(!dir.join(".moonglow-update-old.app").exists());
        std::fs::rename(dir.join("elsewhere"), &new).unwrap();
        assert_eq!(install(&s, true, &dir).unwrap(), Restart::Open(app.clone()));
        assert_eq!(read(), "new");
        assert!(!new.exists() && !dir.join(".moonglow-update-old.app").exists());
    }

    #[test]
    fn a_staged_file_changed_since_it_was_checked_isn_t_installed() {
        let dir = crate::tests::scratch("install-changed");
        let image = dir.join("Moonglow.AppImage");
        let file = dir.join(".moonglow-update-3.3.0.AppImage");
        std::fs::write(&image, b"old").unwrap();
        std::fs::write(&file, b"new").unwrap();
        let hash = verify::hash_file(&file).unwrap();
        std::fs::write(&file, b"evil").unwrap();
        let s = staged(Kind::appimage(image.clone(), "x86_64"), Ready::Image { file, hash });
        assert!(install(&s, true, &dir).unwrap_err().contains("changed after it was checked"));
        assert_eq!(std::fs::read(&image).unwrap(), b"old");
    }

    #[test]
    fn the_report_is_said_once() {
        let dir = crate::tests::scratch("install-report");
        assert_eq!(take_report(&dir), None);
        write_report(&dir, "Moonglow 3.3.0 was installed.");
        assert_eq!(take_report(&dir).as_deref(), Some("Moonglow 3.3.0 was installed."));
        assert_eq!(take_report(&dir), None);
    }
}
