//! Run only the files that contributed to the approved digest. A live
//! directory might contain extra imports, links, or a newer entry point.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Plugin;

pub(super) struct Staged {
    dir: PathBuf,
    pub(super) command: Command,
}

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Reserving the directory precedes every write. Never use an existing
/// scratch directory, even one left by the same job after an interruption.
fn reserve(root: &Path) -> io::Result<PathBuf> {
    // On Windows canonicalize adds a verbatim path prefix that some
    // interpreters cannot use as the working directory or script path.
    let root = std::path::absolute(root)?;
    let builder = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    for _ in 0..16 {
        let dir = root.join(format!("program-{:016x}", fastrand::u64(..)));
        match builder.create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("cannot reserve a new folder for the program"))
}

pub(super) fn prepare(plugin: &Plugin) -> Result<Staged, String> {
    let _ = plugin.approved_program()?;
    let root = mg_module::build::own_scratch_dir().map_err(|e| e.to_string())?;
    prepare_in(plugin, &root)
}

pub(super) fn prepare_in(plugin: &Plugin, root: &Path) -> Result<Staged, String> {
    let state = plugin.approved_program()?;
    let interpreter = state.interpreter.as_ref().map_err(Clone::clone)?;
    let entry = &plugin.manifest.entry;
    if !state.source.files.contains_key(entry) {
        return Err(format!("the plugin has no {entry}"));
    }
    #[cfg(windows)]
    if interpreter.is_none() && !entry.to_ascii_lowercase().ends_with(".exe") {
        return Err("on Windows, use an .exe or name an interpreter".into());
    }
    let dir = reserve(root).map_err(|e| format!("cannot make a folder for the program: {e}"))?;
    let main = dir.join(entry);
    let mut command = if let Some(interpreter) = interpreter {
        let mut command = Command::new(&interpreter.path);
        command.arg(&main);
        command
    } else {
        Command::new(&main)
    };
    command.current_dir(&dir);
    for variable in ["APPIMAGE", "APPDIR", "ARGV0", "OWD"] {
        command.env_remove(variable);
    }
    let job = Staged { dir, command };
    for (name, bytes) in state.source.files.iter() {
        let parts =
            crate::package::parts(name)?.ok_or_else(|| format!("invalid plugin file {name:?}"))?;
        if parts.join("/") != *name {
            return Err(format!("the program has an ambiguous file name {name:?}"));
        }
        let path = job.dir.join(name);
        let write = || -> io::Result<()> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            // In particular, do not overwrite an earlier file on a system
            // that folds case or normalizes names.
            let mut file = File::create_new(&path)?;
            file.write_all(bytes)?;
            #[cfg(unix)]
            if name == entry && interpreter.is_none() {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o700))?;
            }
            Ok(())
        };
        write().map_err(|e| format!("cannot prepare {name}: {e}"))?;
    }
    Ok(job)
}
