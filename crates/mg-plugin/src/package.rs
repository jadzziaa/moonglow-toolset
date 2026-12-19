//! A plugin as a file to hand around: a zip archive of its folder, read
//! and installed into a plugins folder.
//!
//! The archive is taken as untrusted. Nothing is written until all of it
//! is read and its manifest is good; a name that leads out of the plugin's
//! folder, a link, an encrypted entry, too many files or too much data is
//! a fault that refuses the whole archive. Reading it runs none of the
//! plugin's code, and installing it enables nothing.

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::runtime::{self, Source};
use crate::{Host, Manifest, Plugin, PluginError};

/// The most files a plugin's archive may hold.
pub const MAX_FILES: usize = 500;

/// The most a plugin's archive may unpack to, in bytes.
pub const MAX_BYTES: u64 = 16 << 20;

/// The most entries of any kind looked at (folders, what is skipped).
const MAX_ENTRIES: usize = 4000;

/// The biggest archive read, in bytes.
pub const MAX_ARCHIVE: u64 = 64 << 20;

/// The most plugins one archive may hold.
pub const MAX_PLUGINS: usize = 50;

/// The most an archive of several plugins may unpack to, all of them
/// together, in bytes.
pub const MAX_ALL: u64 = 64 << 20;

/// In a folder an archive was installed to, the file that says so: only a
/// folder with it is replaced by installing again.
pub const MARKER: &str = ".moonglow-installed";

/// A plugin read from an archive, not yet on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub manifest: Manifest,
    /// Its files: each one's path in the plugin's folder (parts joined
    /// with `/`) and bytes.
    files: Vec<(String, Vec<u8>)>,
}

/// What a plugins folder has of a package's plugin already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Existing {
    Nothing,
    /// Installed from an archive before: this version (as its manifest
    /// says; empty if that does not read).
    Installed {
        version: String,
    },
    /// There, but not installed from an archive (an author's own folder,
    /// say): installing leaves it alone.
    Foreign {
        dir: PathBuf,
    },
}

fn fault<T>(message: impl Into<String>) -> Result<T, PluginError> {
    Err(PluginError::Package(message.into()))
}

/// An entry's name as the parts of a path inside the archive. `None` for
/// what is skipped: a folder's own entry, hidden files and folders
/// (`.git`, `.DS_Store`), and macOS's `__MACOSX`. A name that could lead
/// out of the folder it is unpacked to, or that some system cannot have
/// as a file's name, is an error.
pub(crate) fn parts(name: &str) -> Result<Option<Vec<String>>, String> {
    // (A backslash is a separator to Windows, whatever wrote the archive.)
    let name = name.replace('\\', "/");
    let bad = |why: &str| Err(format!("the entry {name:?} {why}"));
    if name.starts_with('/') {
        return bad("is an absolute path");
    }
    let Some(path) = name.strip_suffix('/').or(Some(name.as_str())).filter(|p| !p.is_empty())
    else {
        return bad("has no name");
    };
    if path.len() > 200 {
        return bad("has too long a name");
    }
    let mut out = Vec::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return bad("leads out of the plugin's folder");
        }
        if part
            .chars()
            .any(|c| c.is_control() || matches!(c, ':' | '<' | '>' | '"' | '|' | '?' | '*'))
        {
            return bad("has a character a file's name cannot have");
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return bad("ends with a dot or a space");
        }
        let stem = part.split('.').next().unwrap_or_default().to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.ends_with(|c: char| c.is_ascii_digit()));
        if device {
            return bad("has a name Windows keeps for a device");
        }
        out.push(part.to_string());
    }
    if out.len() > 8 {
        return bad("is in too deep a folder");
    }
    let hidden = out.iter().any(|p| p.starts_with('.') || p == "__MACOSX");
    Ok((!hidden && !name.ends_with('/')).then_some(out))
}

impl Package {
    /// Reads the archive in the file at `path` ([`Package::read`]), which
    /// is not read whole if it is larger than an archive may be.
    pub fn open(path: &std::path::Path) -> Result<Package, PluginError> {
        let io = |e: std::io::Error| PluginError::Package(e.to_string());
        if std::fs::metadata(path).map_err(io)?.len() > MAX_ARCHIVE {
            return fault(format!("it is over {} MB", MAX_ARCHIVE >> 20));
        }
        Package::read(&std::fs::read(path).map_err(io)?)
    }

    /// Reads the archive in the file at `path` ([`Package::read_all`]):
    /// each plugin it holds.
    pub fn open_all(path: &std::path::Path) -> Result<Vec<Package>, PluginError> {
        let io = |e: std::io::Error| PluginError::Package(e.to_string());
        if std::fs::metadata(path).map_err(io)?.len() > MAX_ARCHIVE {
            return fault(format!("it is over {} MB", MAX_ARCHIVE >> 20));
        }
        Package::read_all(&std::fs::read(path).map_err(io)?)
    }

    /// Reads a plugin's archive: a zip with `plugin.cfg` at its top, or
    /// in the one folder at its top that has one (as zipping a folder, or
    /// a repository's download, makes it). What is outside the plugin's
    /// folder is ignored. An archive of several plugins is refused:
    /// [`Package::read_all`] reads those.
    pub fn read(bytes: &[u8]) -> Result<Package, PluginError> {
        let mut all = Package::read_all(bytes)?;
        if all.len() > 1 {
            let ids: Vec<&str> = all.iter().map(|p| p.manifest.id.as_str()).collect();
            return fault(format!("it holds several plugins ({})", ids.join(", ")));
        }
        Ok(all.remove(0))
    }

    /// Reads an archive of one plugin or of several: `plugin.cfg` at its
    /// top (one plugin, the whole archive), or in folders at its top (each
    /// such folder a plugin), or, where its top is one folder alone (a
    /// repository's download), in folders of that one. Each plugin is held
    /// to the limits of one archive, and two of one id are refused.
    pub fn read_all(bytes: &[u8]) -> Result<Vec<Package>, PluginError> {
        if bytes.len() as u64 > MAX_ARCHIVE {
            return fault(format!("it is over {} MB", MAX_ARCHIVE >> 20));
        }
        let Ok(mut zip) = ZipArchive::new(Cursor::new(bytes)) else {
            return fault("it is not a zip archive");
        };
        if zip.len() > MAX_ENTRIES {
            return fault(format!("it has over {MAX_ENTRIES} entries"));
        }
        // What is in it, before any of it is unpacked.
        let mut entries: Vec<(usize, Vec<String>)> = Vec::new();
        for i in 0..zip.len() {
            let Ok(entry) = zip.by_index_raw(i) else {
                return fault(format!("its entry {i} does not read"));
            };
            let name = entry.name().to_string();
            if entry.is_symlink() {
                return fault(format!("the entry {name:?} is a link"));
            }
            if entry.encrypted() {
                return fault(format!("the entry {name:?} is encrypted"));
            }
            if entry.is_dir() {
                parts(&name).map_err(PluginError::Package)?;
                continue;
            }
            if let Some(path) = parts(&name).map_err(PluginError::Package)? {
                entries.push((i, path));
            }
        }

        // The plugins' folders in it: the top, or the folders at its top
        // with a manifest, or those of the one folder at its top.
        let is_manifest = |p: &[String]| p.last().is_some_and(|n| n == "plugin.cfg");
        let at_depth = |depth: usize| -> BTreeSet<Vec<String>> {
            (entries.iter())
                .filter(|(_, p)| p.len() == depth && is_manifest(p))
                .map(|(_, p)| p[..depth - 1].to_vec())
                .collect()
        };
        let tops: BTreeSet<&str> = entries.iter().map(|(_, p)| p[0].as_str()).collect();
        let roots: Vec<Vec<String>> = if !at_depth(1).is_empty() {
            vec![Vec::new()]
        } else if !at_depth(2).is_empty() {
            at_depth(2).into_iter().collect()
        } else if tops.len() == 1 && !at_depth(3).is_empty() {
            at_depth(3).into_iter().collect()
        } else {
            return fault("it has no plugin.cfg at its top, or in a folder at its top");
        };
        if roots.len() > MAX_PLUGINS {
            return fault(format!("it holds over {MAX_PLUGINS} plugins"));
        }
        let mut out: Vec<Package> = Vec::new();
        let mut all_left = MAX_ALL;
        for root in &roots {
            let inside: Vec<(usize, String)> = (entries.iter())
                .filter(|(_, p)| p.len() > root.len() && p[..root.len()] == root[..])
                .map(|(i, p)| (*i, p[root.len()..].join("/")))
                .collect();
            let package =
                Package::unpack(&mut zip, inside, &mut all_left).map_err(|e| match e {
                    // (Which of them, where there are several.)
                    PluginError::Package(m) if roots.len() > 1 => {
                        PluginError::Package(format!("{}: {m}", root.join("/")))
                    }
                    e => e,
                })?;
            if let Some(twin) = out.iter().find(|p| p.manifest.id == package.manifest.id) {
                return fault(format!(
                    "it holds the plugin {} twice ({} and {})",
                    package.manifest.id, twin.manifest.version, package.manifest.version
                ));
            }
            out.push(package);
        }
        Ok(out)
    }

    /// One plugin's files of the archive (each entry's index, and its
    /// path in the plugin's folder) read and its manifest checked.
    fn unpack(
        zip: &mut ZipArchive<Cursor<&[u8]>>,
        inside: Vec<(usize, String)>,
        all_left: &mut u64,
    ) -> Result<Package, PluginError> {
        if inside.len() > MAX_FILES {
            return fault(format!("it has over {MAX_FILES} files"));
        }
        // Names that are one to a system that ignores case, or a file
        // where another's folder is, cannot both be unpacked.
        let mut seen = BTreeSet::new();
        for (_, path) in &inside {
            if !seen.insert(path.to_lowercase()) {
                return fault(format!("it has {path:?} twice"));
            }
        }
        for (_, path) in &inside {
            let mut folder = path.to_lowercase();
            while let Some(at) = folder.rfind('/') {
                folder.truncate(at);
                if seen.contains(&folder) {
                    return fault(format!("{folder:?} is a file and a folder in it"));
                }
            }
        }

        // Its data, to the limit: by what is read, not by what it says.
        let mut files = Vec::new();
        let mut left = MAX_BYTES.min(*all_left);
        let limit = if left < MAX_BYTES { MAX_ALL } else { MAX_BYTES };
        for (i, path) in inside {
            let entry = match zip.by_index(i) {
                Ok(entry) => entry,
                Err(e) => return fault(format!("{path:?} does not unpack: {e}")),
            };
            let mut data = Vec::new();
            if let Err(e) = entry.take(left + 1).read_to_end(&mut data) {
                return fault(format!("{path:?} does not unpack: {e}"));
            }
            if data.len() as u64 > left {
                return fault(format!("it unpacks to over {} MB", limit >> 20));
            }
            left -= data.len() as u64;
            *all_left -= data.len() as u64;
            files.push((path, data));
        }
        files.sort();

        let find = |name: &str| files.iter().find(|(p, _)| p == name).map(|(_, d)| d);
        let Some(Ok(text)) = find("plugin.cfg").map(|d| std::str::from_utf8(d)) else {
            return fault("its plugin.cfg is not text (UTF-8)");
        };
        let manifest = Manifest::parse(text)
            .map_err(|e| PluginError::Manifest("plugin.cfg in the archive".into(), e))?;
        if find(&manifest.entry).is_none() {
            return fault(format!("its entry {} is not in it", manifest.entry));
        }
        // (Its id names the folder it is installed to.)
        if !matches!(parts(&manifest.id), Ok(Some(_))) {
            return fault(format!("its id {:?} cannot name a folder", manifest.id));
        }
        Ok(Package { manifest, files })
    }

    /// Loads its code, as it is in the archive (nothing is unpacked),
    /// and compares what it registers with what its manifest declares:
    /// the faults, as [`crate::inspect`] gives them for a folder.
    pub fn inspect(&self, host: std::rc::Rc<dyn Host>) -> Result<Vec<String>, PluginError> {
        let files = self.files.iter().cloned().collect();
        runtime::inspect(Source::Memory(std::sync::Arc::new(files)), &self.manifest, host)
    }

    /// Its files' paths in the plugin's folder, sorted.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(|(p, _)| p.as_str())
    }

    /// Where it goes in the plugins folder `plugins`: a folder named by
    /// its id.
    pub fn folder(&self, plugins: &Path) -> PathBuf {
        plugins.join(&self.manifest.id)
    }

    /// What `plugins` has of this plugin already.
    pub fn existing(&self, plugins: &Path) -> Existing {
        let target = self.folder(plugins);
        // Its id in another folder: two of one plugin would be listed.
        for dir in crate::folders(plugins) {
            if dir != target && Plugin::load(&dir).is_ok_and(|p| p.manifest.id == self.manifest.id)
            {
                return Existing::Foreign { dir };
            }
        }
        if !target.exists() {
            return Existing::Nothing;
        }
        if !from_archive(&target) {
            return Existing::Foreign { dir: target };
        }
        let version = Plugin::load(&target).map(|p| p.manifest.version).unwrap_or_default();
        Existing::Installed { version }
    }

    /// Installs it into `plugins` (made if it is not there), as the
    /// folder [`Package::folder`]. One installed from an archive before
    /// is replaced if `replace` says so; a folder that was not is never
    /// touched. All of it is written beside the place first and moved in
    /// at once, so that a failure leaves what was there.
    pub fn install(&self, plugins: &Path, replace: bool) -> Result<Plugin, PluginError> {
        let name = &self.manifest.name;
        match self.existing(plugins) {
            Existing::Nothing => {}
            Existing::Installed { .. } if replace => {}
            Existing::Installed { version } => {
                return fault(format!("{name} {version} is installed already"));
            }
            Existing::Foreign { dir } => {
                return fault(format!(
                    "{name} is in the plugins folder already, as {}, and was not installed from \
                     a file: remove that folder first",
                    dir.display()
                ));
            }
        }
        let io = |what: &str, e: std::io::Error| PluginError::Package(format!("{what}: {e}"));
        let target = self.folder(plugins);
        // (Hidden folders, which no listing of plugins shows.)
        let staged = plugins.join(format!(".installing-{}", self.manifest.id));
        let old = plugins.join(format!(".replaced-{}", self.manifest.id));
        for stale in [&staged, &old] {
            if stale.exists() {
                std::fs::remove_dir_all(stale).map_err(|e| io("clearing an earlier attempt", e))?;
            }
        }
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(&staged)?;
            for (path, data) in &self.files {
                let file = staged.join(path);
                if let Some(parent) = file.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(file, data)?;
            }
            std::fs::write(
                staged.join(MARKER),
                "Moonglow installed this plugin from an archive; installing it again replaces \
                 this folder.\n",
            )
        };
        if let Err(e) = write() {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(io("writing the plugin", e));
        }
        let replacing = target.exists();
        if replacing && let Err(e) = std::fs::rename(&target, &old) {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(io("moving the installed plugin aside", e));
        }
        if let Err(e) = std::fs::rename(&staged, &target) {
            // (Back to what was there.)
            if replacing {
                let _ = std::fs::rename(&old, &target);
            }
            let _ = std::fs::remove_dir_all(&staged);
            return Err(io("moving the plugin into place", e));
        }
        if replacing {
            let _ = std::fs::remove_dir_all(&old);
        }
        Plugin::load(&target)
    }
}

/// Whether a plugin's folder was installed from an archive, and so is
/// Moonglow's to replace or remove.
pub fn from_archive(dir: &Path) -> bool {
    dir.join(MARKER).is_file()
}

/// Removes a plugin that was installed from an archive: its folder,
/// whole. A folder that was not (one copied in by hand, an author's own)
/// is refused: what Moonglow did not put there it does not delete. The
/// folder is moved aside first, so that it is gone from the plugins at
/// once or not at all.
pub fn remove(dir: &Path) -> Result<(), PluginError> {
    let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !from_archive(dir) {
        return fault(format!(
            "{} was not installed from a file: delete its folder to remove it",
            dir.display()
        ));
    }
    let Some(plugins) = dir.parent() else { return fault("it has no folder it is in") };
    let io = |what: &str, e: std::io::Error| PluginError::Package(format!("{what}: {e}"));
    let gone = plugins.join(format!(".removed-{name}"));
    if gone.exists() {
        std::fs::remove_dir_all(&gone).map_err(|e| io("clearing an earlier attempt", e))?;
    }
    std::fs::rename(dir, &gone).map_err(|e| io("moving the plugin's folder away", e))?;
    std::fs::remove_dir_all(&gone)
        .map_err(|e| io(&format!("deleting {} (the plugin is removed)", gone.display()), e))
}

/// A plugin's folder as an archive to hand around: its files (hidden ones,
/// links and its own `tests/` left out) in a folder named by its id. What
/// it makes, [`Package::read`] reads: a file the reader would refuse is an
/// error here, where the author sees it.
pub fn pack(plugin: &Plugin) -> Result<Vec<u8>, PluginError> {
    let files = files_of(&plugin.dir)?;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let written = |e: zip::result::ZipError| PluginError::Package(format!("writing it: {e}"));
    for (name, data) in &files {
        zip.start_file(format!("{}/{name}", plugin.manifest.id), options).map_err(written)?;
        zip.write_all(data).map_err(|e| PluginError::Package(format!("writing it: {e}")))?;
    }
    let bytes = zip.finish().map_err(written)?.into_inner();
    // (It reads back, or it is no archive to give anyone.)
    Package::read(&bytes)?;
    Ok(bytes)
}

/// A plugin's folder's files as its archive holds them, sorted by path
/// (with `/`): not hidden ones or links, nor its own `tests/` (its
/// author's: `mg plugin test` runs them from the folder); within the
/// limits of an archive.
pub(crate) fn files_of(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, PluginError> {
    files_read(dir, &mut |path, most| {
        // (No more than it had when it was measured.)
        let mut data = Vec::new();
        std::fs::File::open(path)?.take(most).read_to_end(&mut data)?;
        Ok(data)
    })
}

/// [`files_of`], its files read by `read` (a file, and the most bytes to
/// read of it). Nothing is read before the folder is known to be within
/// the limits by its files' number and sizes: a project's `plugins/`
/// folder comes with its checkout, and is read before anybody allowed it.
fn files_read(
    dir: &Path,
    read: &mut dyn FnMut(&Path, u64) -> std::io::Result<Vec<u8>>,
) -> Result<Vec<(String, Vec<u8>)>, PluginError> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            // (Past the limit, the rest is not gone through.)
            if out.len() > MAX_FILES {
                return Ok(());
            }
            let entry = entry?;
            let (path, kind) = (entry.path(), entry.file_type()?);
            if entry.file_name().to_string_lossy().starts_with('.') || kind.is_symlink() {
                continue;
            }
            // (Its own tests, and their fixtures, are its author's: `mg
            // plugin test` runs them from the folder.)
            if kind.is_dir() && dir == base && entry.file_name() == "tests" {
                continue;
            }
            if kind.is_dir() {
                walk(&path, base, out)?;
            } else if !kind.is_file() {
                return Err(std::io::Error::other(format!(
                    "{} is not a regular file",
                    path.display()
                )));
            } else if let Ok(inside) = path.strip_prefix(base) {
                let name: Vec<_> =
                    inside.components().map(|c| c.as_os_str().to_string_lossy()).collect();
                out.push((name.join("/"), path));
            }
        }
        Ok(())
    }
    let io =
        |what: &Path, e: std::io::Error| PluginError::Package(format!("{}: {e}", what.display()));
    let mut files = Vec::new();
    walk(dir, dir, &mut files).map_err(|e| io(dir, e))?;
    files.sort();
    if files.len() > MAX_FILES {
        return fault(format!("the plugin has over {MAX_FILES} files"));
    }
    let over = || fault(format!("the plugin is over {} MB", MAX_BYTES >> 20));
    let mut sizes: u64 = 0;
    for (name, path) in &files {
        parts(name).map_err(PluginError::Package)?;
        let size = std::fs::metadata(path).map_err(|e| io(path, e))?.len();
        sizes = sizes.saturating_add(size);
        if sizes > MAX_BYTES {
            return over();
        }
    }
    let mut out = Vec::new();
    let mut total = 0;
    for (name, path) in files {
        // (One byte more than is left tells a file that grew since.)
        let data = read(&path, MAX_BYTES - total + 1).map_err(|e| io(&path, e))?;
        total += data.len() as u64;
        if total > MAX_BYTES {
            return over();
        }
        out.push((name, data));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin's folder past the limits is refused by its files' sizes
    /// and number, with none of them read: a file of gigabytes left in a
    /// project's `plugins/` was read whole to say the plugin is over 16
    /// MB, at every command on the project.
    #[test]
    fn a_folder_past_the_limits_is_refused_before_it_is_read() {
        let dir = mg_testkit::scratch_dir("mg-plugin-package-limits");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join("main.luau"), "-- code").unwrap();
        std::fs::write(dir.join("data/small.txt"), "small").unwrap();
        let mut reads = 0;
        let mut read = |path: &Path, most: u64| {
            reads += 1;
            let mut data = Vec::new();
            std::fs::File::open(path)?.take(most).read_to_end(&mut data)?;
            Ok(data)
        };
        let files = files_read(&dir, &mut read).unwrap();
        let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["data/small.txt", "main.luau"]);
        assert_eq!(files[0].1, b"small");
        // A file of 16 MB and a byte, of which nothing is on the disk.
        let big = std::fs::File::create(dir.join("data/export.bin")).unwrap();
        big.set_len(MAX_BYTES + 1).unwrap();
        drop(big);
        let mut reads = 0;
        let e = files_read(&dir, &mut |_, _| {
            reads += 1;
            Ok(Vec::new())
        });
        assert_eq!(e.unwrap_err().to_string(), files_of(&dir).unwrap_err().to_string());
        assert!(files_of(&dir).unwrap_err().to_string().contains("the plugin is over 16 MB"));
        assert_eq!(reads, 0, "nothing was read");
        // A file that grew after it was measured is not read past the
        // limit.
        std::fs::remove_file(dir.join("data/export.bin")).unwrap();
        let mut asked = Vec::new();
        let e = files_read(&dir, &mut |_, most| {
            asked.push(most);
            Ok(vec![0; most as usize])
        });
        assert!(e.unwrap_err().to_string().contains("the plugin is over 16 MB"));
        assert_eq!(asked, [MAX_BYTES + 1]);
        // More files than a plugin has: told, and not gone through.
        for n in 0..=MAX_FILES {
            std::fs::write(dir.join(format!("data/{n}.txt")), "x").unwrap();
        }
        let mut reads = 0;
        let e = files_read(&dir, &mut |_, _| {
            reads += 1;
            Ok(Vec::new())
        });
        assert!(e.unwrap_err().to_string().contains("the plugin has over 500 files"));
        assert_eq!(reads, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
