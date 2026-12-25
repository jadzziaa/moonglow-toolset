//! A versioned download, a stable installed name. While we change launchers,
//! both names open the *same* old file. Only then do we rename the verified
//! download over the active image. Thus even a stop between two
//! changes leaves usable launchers. A normal error undoes the changes.

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, symlink};
use std::path::{Path, PathBuf};

mod rollback;

use crate::kind::AppImage;
use crate::{Kind, Version, stage::Locked, verify};

const ACTIVE: &str = "Moonglow.AppImage";

/// Some shared filesystems can sync files but not directories. Only that
/// missing capability is optional. A real write error stops the install.
fn sync_directory(dir: &File) -> io::Result<()> {
    match dir.sync_all() {
        Err(e) if matches!(e.kind(), io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported) => {
            Ok(())
        }
        result => result,
    }
}

/// A second copy can still be running from the previous image. Don't let it
/// replace a file that has changed since it started. Adding a hard link
/// changes ctime and the link count, but none of these fields.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    dev: u64,
    ino: u64,
    len: u64,
    modified: (i64, i64),
    mode: u32,
}

impl Stamp {
    fn read(path: &Path) -> io::Result<Self> {
        Ok(Self::of(&path.symlink_metadata()?))
    }

    fn of(m: &fs::Metadata) -> Self {
        Self {
            dev: m.dev(),
            ino: m.ino(),
            len: m.len(),
            modified: (m.mtime(), m.mtime_nsec()),
            mode: m.mode(),
        }
    }

    fn file(path: &Path) -> io::Result<Self> {
        let m = path.symlink_metadata()?;
        if !m.is_file() {
            return Err(io::Error::other(format!("{} is not a regular file", path.display())));
        }
        Ok(Self::of(&m))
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
    entries: Vec<PathBuf>,
}

impl Launchers {
    fn new(home: &Path, data: &Path, config: &Path) -> Self {
        let mut entries = vec![data.join("applications")];
        // xdg-user-dirs uses a quoted absolute path or "$HOME/...".
        // The home folder itself means the desktop has been disabled.
        let desktop = fs::read_to_string(config.join("user-dirs.dirs"))
            .ok()
            .and_then(|text| {
                text.lines().find_map(|line| {
                    let value =
                        line.trim().strip_prefix("XDG_DESKTOP_DIR=\"")?.strip_suffix('"')?;
                    if let Some(rest) = value.strip_prefix("$HOME/") {
                        Some(home.join(rest))
                    } else {
                        Path::new(value).is_absolute().then(|| PathBuf::from(value))
                    }
                })
            })
            .unwrap_or_else(|| home.join("Desktop"));
        if desktop != home && desktop != entries[0] {
            entries.push(desktop);
        }
        Self { bin: home.join(".local/bin"), entries }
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
            let xdg = |var: &str, default: &str| {
                std::env::var_os(var)
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .unwrap_or_else(|| home.join(default))
            };
            image.installed.launchers = Some(Launchers::new(
                &home,
                &xdg("XDG_DATA_HOME", ".local/share"),
                &xdg("XDG_CONFIG_HOME", ".config"),
            ));
        }
        image.adopt().map_err(|e| format!("Cannot update {}. {e}.", image.path.display()))
    }
}

impl AppImage {
    /// Match only the exact spelling the release builder uses.
    fn named_version(&self, path: &Path) -> Option<Version> {
        let name = path.file_name()?.to_str()?;
        let text =
            name.strip_prefix("Moonglow-")?.strip_suffix(&format!("-{}.AppImage", self.arch))?;
        let v = Version::parse(text)?;
        // Local test builds append a Git commit to the release version.
        if v.pre.as_deref().is_some_and(|p| {
            let tail = p.rsplit('-').next().unwrap_or(p);
            (7..=40).contains(&tail.len()) && tail.bytes().all(|b| b.is_ascii_hexdigit())
        }) {
            return None;
        }
        // Portable AppImages derive HOME and XDG_CONFIG_HOME from the
        // resolved filename. Never leave a profile or adopt a different one.
        for image in [path, &path.with_file_name(ACTIVE)] {
            for suffix in ["home", "config"] {
                if image.with_added_extension(suffix).try_exists().unwrap_or(true) {
                    return None;
                }
            }
        }
        (v.file_part() == text).then_some(v)
    }

    pub(crate) fn destination(&self) -> PathBuf {
        if self.named_version(&self.path).is_some() {
            self.path.with_file_name(ACTIVE)
        } else {
            self.path.clone()
        }
    }

    /// An older updater put this release at the old version's path. Finish
    /// that migration on first start without waiting for another download.
    /// Leave a freshly downloaded version alone until the user updates it.
    fn adopt(&mut self) -> io::Result<()> {
        if self.path.ends_with(ACTIVE) {
            return self.resume(None);
        }
        let Some(named) = self.named_version(&self.path) else { return Ok(()) };
        let active = self.path.with_file_name(ACTIVE);
        if named >= self.installed.version && Stamp::file(&active).ok() != self.installed.stamp {
            return Ok(());
        }
        let folder = self.lock()?;
        let mut changes = Changes::default();
        if !self.migrate(&active, &mut changes)? {
            return Ok(());
        }
        sync_directory(&folder.0)?;
        changes.finish();
        self.path = active;
        Ok(())
    }

    fn lock(&self) -> io::Result<Locked> {
        let folder =
            File::open(self.path.parent().ok_or_else(|| io::Error::other("no image folder"))?)?;
        folder.try_lock()?;
        let folder = Locked(folder);
        let Some(stamp) = &self.installed.stamp else {
            return Err(io::Error::other("could not identify the running AppImage"));
        };
        stamp.check(&self.path)?;
        Ok(folder)
    }

    pub(crate) fn install(&self, file: &Path, hash: &verify::Hash, cache: &Path) -> io::Result<()> {
        let folder = self.lock()?;
        let new = Stamp::file(file)?;
        verify::still(file, hash).map_err(io::Error::other)?;
        if self.path.ends_with(ACTIVE) {
            self.resume(Some(&folder))?;
        }
        let active = self.destination();
        let mut changes = Changes::default();
        let active = if active != self.path && !self.migrate(&active, &mut changes)? {
            &self.path
        } else {
            &active
        };
        // The actual path also identifies this installation for rollback.
        // Two downloads on a drive without links must keep separate copies.
        let backup = rollback::Backup::make(self, active, cache, &mut changes)?;
        // Persist the way back before committing the new version.
        sync_directory(&folder.0)?;
        self.installed.stamp.as_ref().unwrap().check(active)?;
        new.check(file)?;
        fs::rename(file, active)?;
        changes.finish();
        let _ = folder.0.sync_all();
        let _ = backup.remember();
        Ok(())
    }

    /// Filesystems without links can still take verified updates in place.
    /// Never fall back on a conflicting destination or a launcher error.
    fn migrate(&self, active: &Path, changes: &mut Changes) -> io::Result<bool> {
        let old = &self.path;
        let folder = old.parent().unwrap();
        let directory = File::open(folder)?;
        let mut intent = Changes::default();
        let mut names = Changes::default();
        let mut switch = || -> io::Result<()> {
            // Record which versioned name to finish before the new name
            // can be launched. replace() then keeps it until commit.
            intent.link(old, &saved_image(old))?;
            sync_directory(&directory)?;
            if active.is_symlink() && active.canonicalize().is_ok_and(|p| p == *old) {
                names.replace(active, &Stamp::read(active)?, |tmp| fs::hard_link(old, tmp))?;
            } else {
                names.link(old, active)?;
            }
            // Make the new name durable before any launcher can reach it.
            sync_directory(&directory)?;
            names
                .replace(old, self.installed.stamp.as_ref().unwrap(), |tmp| symlink(ACTIVE, tmp))?;
            sync_directory(&directory)?;
            Ok(())
        };
        match switch() {
            Ok(()) => {
                changes.paths.append(&mut intent.paths);
                changes.paths.append(&mut names.paths);
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Unsupported | io::ErrorKind::PermissionDenied
                ) =>
            {
                return Ok(false);
            }
            Err(e) => return Err(e),
        }
        self.redirect(old, changes)?;
        Ok(true)
    }

    /// A stop during the move can leave two hard links to the old image
    /// or a symlink and unfinished launcher updates. Only a matching saved
    /// original authorizes a repair. Keep it if a launcher cannot be changed.
    fn resume(&self, held: Option<&Locked>) -> io::Result<()> {
        let Some(stamp) = &self.installed.stamp else { return Ok(()) };
        let folder = self.path.parent().unwrap();
        let Ok(entries) = fs::read_dir(folder) else { return Ok(()) };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(previous) = name.to_str().and_then(|n| n.strip_prefix(SAVED)) else {
                continue;
            };
            let old = folder.join(previous);
            if self.named_version(&old).is_none() || stamp.check(&entry.path()).is_err() {
                continue;
            }
            let _lock = if held.is_none() { Some(self.lock()?) } else { None };
            let linked = old.read_link().is_ok_and(|target| target == Path::new(ACTIVE));
            if !linked && stamp.check(&old).is_err() {
                continue;
            }
            let mut changes = Changes::default();
            self.redirect(&old, &mut changes)?;
            if !linked {
                changes.replace(&old, stamp, |tmp| symlink(ACTIVE, tmp))?;
            }
            changes.finish();
            if linked && stamp.check(&entry.path()).is_ok() {
                let _ = fs::remove_file(entry.path());
            }
        }
        Ok(())
    }

    fn redirect(&self, old: &Path, changes: &mut Changes) -> io::Result<()> {
        let folder = old.parent().unwrap();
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
                    changes.replace(&link, &stamp, |tmp| symlink(dest, tmp)).map_err(|e| {
                        io::Error::new(e.kind(), format!("cannot update {}: {e}", link.display()))
                    })?;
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
                    desktop(&path, old, changes).map_err(|e| {
                        io::Error::new(e.kind(), format!("cannot update {}: {e}", path.display()))
                    })?;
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
    saved: Option<Saved>,
}

struct Saved {
    path: PathBuf,
    stamp: Stamp,
    // The marker can predate this attempt. Restore through a separate
    // link so a failed attempt never consumes an earlier repair record.
    via: Option<PathBuf>,
}

impl Saved {
    fn keep(path: &Path, stamp: &Stamp, tmp: &Path) -> io::Result<Self> {
        if path.extension().is_some_and(|s| s == "AppImage") && !path.is_symlink() {
            let marker = saved_image(path);
            stamp.check(&marker)?;
            return Ok(Self { path: marker, stamp: stamp.clone(), via: Some(tmp.to_owned()) });
        }
        let saved = tmp.with_added_extension("prior");
        fs::hard_link(path, &saved).or_else(|_| copy_new(path, &saved))?;
        Ok(Self { stamp: Stamp::read(&saved)?, path: saved, via: None })
    }

    fn discard(self) {
        if self.stamp.check(&self.path).is_ok() {
            let _ = fs::remove_file(self.path);
        }
    }

    fn restore(&self, dest: &Path) -> io::Result<()> {
        self.stamp.check(&self.path)?;
        if let Some(tmp) = &self.via {
            fs::hard_link(&self.path, tmp)?;
            fs::rename(tmp, dest)
        } else {
            fs::rename(&self.path, dest)
        }
    }
}

// Outside stage::PREFIX so startup cleanup leaves a failed repair for retry.
const SAVED: &str = ".moonglow-migrating-";

fn saved_image(path: &Path) -> PathBuf {
    path.with_file_name(format!("{SAVED}{}", path.file_name().unwrap().to_string_lossy()))
}

fn copy_new(from: &Path, to: &Path) -> io::Result<()> {
    if let Ok(target) = from.read_link() {
        return symlink(target, to);
    }
    let mut input = File::open(from)?;
    let mut output = File::options().write(true).create_new(true).mode(0o600).open(to)?;
    let result = io::copy(&mut input, &mut output)
        .and_then(|_| output.set_permissions(input.metadata()?.permissions()))
        .and_then(|()| output.sync_all());
    if result.is_err() {
        let _ = fs::remove_file(to);
    }
    result
}

impl Changes {
    fn created(&mut self, path: PathBuf) -> io::Result<()> {
        self.paths.push(Change { written: Stamp::file(&path)?, path, saved: None });
        Ok(())
    }

    /// Claim a name without ever overwriting an existing file. Reusing a
    /// hard link left by an interrupted attempt is safe.
    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        match fs::hard_link(from, to) {
            Ok(()) => self.created(to.to_owned())?,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if Stamp::file(from)?.check(to).is_err() {
                    return Err(io::Error::other(format!(
                        "{} already exists. Move this download to its own folder and start it there",
                        to.display()
                    )));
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
        let saved = Saved::keep(path, stamp, &tmp).inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })?;
        if let Err(e) = stamp.check(path).and_then(|()| fs::rename(&tmp, path)) {
            let _ = fs::remove_file(&tmp);
            if saved.via.is_none() {
                saved.discard();
            }
            return Err(e);
        }
        self.paths.push(Change { path: path.to_owned(), written, saved: Some(saved) });
        Ok(())
    }

    fn finish(mut self) {
        for change in self.paths.drain(..) {
            if let Some(saved) = change.saved {
                saved.discard();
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
            let restored = match &change.saved {
                Some(saved) => saved.restore(&change.path),
                None => fs::remove_file(&change.path),
            };
            if restored.is_err() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests;
