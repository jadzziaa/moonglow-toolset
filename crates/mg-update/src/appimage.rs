//! A versioned download, a stable installed name. While we change launchers,
//! both names open the *same* old file. Only after that do we exchange the
//! verified download with the active image. Thus even a stop between two
//! changes leaves usable launchers. A normal error undoes the changes.

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, symlink};
use std::path::{Path, PathBuf};

use rustix::fs::{CWD, RenameFlags, renameat_with};

use crate::kind::AppImage;
use crate::{Kind, Version, verify};

const ACTIVE: &str = "Moonglow.AppImage";

/// A second copy can still be running from the previous image. Don't let it
/// replace a file that has changed since it started. Adding a hard link
/// changes ctime and the link count, but none of these fields.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    dev: u64,
    ino: u64,
    len: u64,
    modified: std::time::SystemTime,
    mode: u32,
}

impl Stamp {
    fn read(path: &Path) -> io::Result<Self> {
        let m = path.symlink_metadata()?;
        Ok(Self {
            dev: m.dev(),
            ino: m.ino(),
            len: m.len(),
            modified: m.modified()?,
            mode: m.mode(),
        })
    }

    fn file(path: &Path) -> io::Result<Self> {
        if !path.symlink_metadata()?.is_file() {
            return Err(io::Error::other(format!("{} is not a regular file", path.display())));
        }
        Self::read(path)
    }

    fn check(&self, path: &Path) -> io::Result<()> {
        if self != &Self::read(path)? {
            return Err(io::Error::other(format!("{} changed during the update", path.display())));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Installed {
    version: Version,
    stamp: Option<Stamp>,
    launchers: Option<Launchers>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Launchers {
    bin: PathBuf,
    entries: [PathBuf; 2],
}

impl Launchers {
    fn new(home: &Path, data: &Path) -> Self {
        Self {
            bin: home.join(".local/bin"),
            entries: [data.join("applications"), home.join("Desktop")],
        }
    }
}

impl Installed {
    pub(crate) fn at(path: &Path, version: Version) -> Self {
        Self { version, stamp: Stamp::file(path).ok(), launchers: None }
    }

    pub(crate) fn updated(&mut self, path: &Path, version: Version) {
        self.version = version;
        self.stamp = Stamp::file(path).ok();
    }
}

impl Kind {
    /// Only the desktop app has user launchers. Never consult them for
    /// a package manager, the CLI, or a simulated install.
    pub fn prepare_appimage(&mut self) -> Result<(), String> {
        let Kind::AppImage(image) = self else { return Ok(()) };
        if let Some(home) = std::env::home_dir().filter(|p| p.is_absolute()) {
            let data = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(".local/share"));
            image.installed.launchers = Some(Launchers::new(&home, &data));
        }
        image.adopt().map_err(|e| format!("Cannot move {} to {ACTIVE}. {e}", image.path.display()))
    }
}

impl AppImage {
    /// Match only the exact spelling the release builder uses.
    fn named_version(&self) -> Option<Version> {
        let name = self.path.file_name()?.to_str()?;
        let text =
            name.strip_prefix("Moonglow-")?.strip_suffix(&format!("-{}.AppImage", self.arch))?;
        let v = Version::parse(text)?;
        (v.file_part() == text).then_some(v)
    }

    pub(crate) fn destination(&self) -> PathBuf {
        if self.named_version().is_some() {
            self.path.with_file_name(ACTIVE)
        } else {
            self.path.clone()
        }
    }

    /// An older updater put this release at the old version's path. Finish
    /// that migration on first start without waiting for another download.
    /// Leave a freshly downloaded version alone until the user updates it.
    fn adopt(&mut self) -> io::Result<()> {
        let Some(named) = self.named_version() else { return Ok(()) };
        let active = self.destination();
        if named >= self.installed.version && Stamp::file(&active).ok() != self.installed.stamp {
            return Ok(());
        }
        let folder = self.lock()?;
        let mut changes = Changes::default();
        self.migrate(&active, &mut changes)?;
        folder.sync_all()?;
        changes.finish();
        self.path = active;
        Ok(())
    }

    fn lock(&self) -> io::Result<File> {
        let folder =
            File::open(self.path.parent().ok_or_else(|| io::Error::other("no image folder"))?)?;
        folder.try_lock()?;
        let Some(stamp) = &self.installed.stamp else {
            return Err(io::Error::other("could not identify the running AppImage"));
        };
        stamp.check(&self.path)?;
        Ok(folder)
    }

    pub(crate) fn install(&self, file: &Path, hash: &verify::Hash) -> io::Result<()> {
        let folder = self.lock()?;
        let new = Stamp::file(file)?;
        verify::still(file, hash).map_err(io::Error::other)?;
        let active = self.destination();
        let mut changes = Changes::default();
        let prior = &self.installed.version;
        let backup = if active.ends_with(ACTIVE) {
            active.with_file_name(format!("Moonglow-{prior}-{}.AppImage.rollback", self.arch))
        } else {
            active.with_added_extension(format!("{prior}.rollback"))
        };
        changes.link(&self.path, &backup)?;
        if active != self.path {
            self.migrate(&active, &mut changes)?;
        }
        // Persist the way back before committing the new version.
        folder.sync_all()?;
        self.installed.stamp.as_ref().unwrap().check(&active)?;
        new.check(file)?;
        fs::rename(file, &active)?;
        changes.finish();
        let _ = folder.sync_all();
        Ok(())
    }

    fn migrate(&self, active: &Path, changes: &mut Changes) -> io::Result<()> {
        let old = &self.path;
        let folder = old.parent().unwrap();
        if active.is_symlink() && active.canonicalize()? == *old {
            changes.replace(active, &Stamp::read(active)?, |tmp| fs::hard_link(old, tmp))?;
        } else {
            changes.link(old, active)?;
        }
        // Switch the legacy name before any launcher can reach the new
        // name. A wrapper or a shortcut we can't edit follows it too.
        let directory = File::open(folder)?;
        directory.sync_all()?;
        changes.replace(old, self.installed.stamp.as_ref().unwrap(), |tmp| symlink(ACTIVE, tmp))?;
        directory.sync_all()?;
        let launchers = self.installed.launchers.as_ref();
        let bin = launchers.map(|l| l.bin.as_path());
        for dir in [Some(folder), bin.filter(|p| *p != folder)].into_iter().flatten() {
            for name in ["moonglow", "mg"] {
                let link = dir.join(name);
                if let Ok(stamp) = Stamp::read(&link)
                    && let Ok(target) = link.read_link()
                    && points_to(&dir.join(&target), old)
                {
                    let dest = target.with_file_name(ACTIVE);
                    changes.replace(&link, &stamp, |tmp| symlink(dest, tmp))?;
                }
            }
        }
        let Some(launchers) = launchers else { return Ok(()) };
        for dir in &launchers.entries {
            let Ok(entries) = fs::read_dir(dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "desktop")
                    && entry.file_type().is_ok_and(|t| t.is_file())
                {
                    desktop(&path, old, changes)?;
                }
            }
        }
        Ok(())
    }
}

/// Only replace a reference to the actual directory entry. Another folder
/// can contain a link with the same name but a different sibling image.
fn points_to(path: &Path, old: &Path) -> bool {
    path.file_name() == old.file_name()
        && path.parent().and_then(|p| p.canonicalize().ok()).as_deref() == old.parent()
}

/// Change just the program token. Keep quoting, arguments, CRLF, comments,
/// actions and all other user edits. Never reinterpret a shell command.
fn desktop(path: &Path, old: &Path, changes: &mut Changes) -> io::Result<()> {
    let stamp = Stamp::file(path)?;
    let Ok(text) = fs::read_to_string(path) else { return Ok(()) };
    let name = old.file_name().unwrap().to_str().unwrap();
    if !text.contains(name) {
        return Ok(());
    }
    let mut edited = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let start = line.trim_start();
        let Some((key, value)) =
            start.split_once('=').filter(|(k, _)| matches!(k.trim_end(), "Exec" | "TryExec"))
        else {
            edited.push_str(line);
            continue;
        };
        let value = value.trim_start();
        let token = if let Some(quoted) = value.strip_prefix('"') {
            quoted.split_once('"').map(|(s, _)| s)
        } else if key.trim_end() == "TryExec" {
            Some(value.trim_end())
        } else {
            value.split_ascii_whitespace().next()
        };
        if let Some(token) = token
            && token.ends_with(name)
            && token.starts_with('/')
            && points_to(Path::new(&token.replace("\\s", " ").replace("%%", "%")), old)
        {
            let end = line.len() - value.len() + usize::from(value.starts_with('"')) + token.len();
            edited.push_str(&line[..end - name.len()]);
            edited.push_str(ACTIVE);
            edited.push_str(&line[end..]);
        } else {
            edited.push_str(line);
        }
    }
    if edited != text {
        let permissions = path.metadata()?.permissions();
        changes.replace(path, &stamp, |tmp| {
            let mut output = File::options().write(true).create_new(true).mode(0o600).open(tmp)?;
            let write = output
                .write_all(edited.as_bytes())
                .and_then(|()| output.set_permissions(permissions))
                .and_then(|()| output.sync_all());
            if write.is_err() {
                let _ = fs::remove_file(tmp);
            }
            write
        })?;
    }
    Ok(())
}

#[derive(Default)]
struct Changes {
    paths: Vec<Change>,
}

struct Change {
    path: PathBuf,
    written: Stamp,
    // None for a new hard link. Otherwise the original entry is here.
    saved: Option<PathBuf>,
}

fn exchange(a: &Path, b: &Path) -> io::Result<()> {
    Ok(renameat_with(CWD, a, CWD, b, RenameFlags::EXCHANGE)?)
}

impl Changes {
    /// Claim a name without ever overwriting an existing file. Reusing a
    /// hard link left by an interrupted attempt is safe.
    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        match fs::hard_link(from, to) {
            Ok(()) => self.paths.push(Change {
                path: to.to_owned(),
                written: Stamp::file(from)?,
                saved: None,
            }),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if Stamp::file(from)? != Stamp::file(to)? {
                    return Err(io::Error::other(format!("{} already exists", to.display())));
                }
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }

    fn replace(
        &mut self,
        path: &Path,
        stamp: &Stamp,
        write: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        let tmp = path.with_file_name(format!(
            ".moonglow-{}-{}.tmp",
            std::process::id(),
            self.paths.len()
        ));
        write(&tmp)?;
        let written = Stamp::read(&tmp)?;
        if let Err(e) = stamp.check(path).and_then(|()| exchange(&tmp, path)) {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        let result = stamp.check(&tmp);
        self.paths.push(Change { path: path.to_owned(), written, saved: Some(tmp) });
        result
    }

    fn finish(mut self) {
        for change in self.paths.drain(..) {
            if let Some(tmp) = change.saved {
                let _ = fs::remove_file(tmp);
            }
        }
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        for change in self.paths.iter().rev() {
            // A concurrent edit or a failed restore takes precedence. Keep
            // both names working instead of tearing down the stable link.
            if change.written.check(&change.path).is_err() {
                break;
            }
            if let Some(tmp) = &change.saved {
                if exchange(tmp, &change.path).is_err() {
                    break;
                }
                let _ = fs::remove_file(tmp);
            } else {
                let _ = fs::remove_file(&change.path);
            }
        }
    }
}

#[cfg(test)]
mod tests;
