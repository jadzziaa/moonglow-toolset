//! Running a program is a separate decision, even for the same files in
//! another project. Ordinary Luau grants, project answers and an enabled
//! plugin id confer no permission here.
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::project::Trust;
use crate::{Frozen, Plugin, Runtime};

/// Only external programs have a snapshot here. An installed program needs
/// a frozen copy too. Replacing its folder cannot change a job in flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Program {
    pub(super) source: Frozen,
    pub(super) interpreter: Result<Option<Interpreter>, String>,
    trust: Trust,
}

impl Program {
    pub(crate) fn digest(&self) -> &str {
        &self.source.digest
    }
    pub(crate) fn new(runtime: &Runtime, source: &Frozen) -> Option<Self> {
        let Runtime::External { interpreter } = runtime else { return None };
        let interpreter = interpreter.as_deref().map(resolve).transpose();
        Some(Self { source: source.clone(), interpreter, trust: Trust::Unasked })
    }
}

/// Resolve a bare name only in absolute PATH directories, never by a
/// search relative to the project. Store and run the same absolute path.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Interpreter {
    // Keep the path as found. A virtual environment can use a link to
    // the system Python, and some programs depend on the name invoked.
    pub(super) path: PathBuf,
    target: PathBuf,
}

fn resolve(name: &str) -> Result<Interpreter, String> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let paths = std::env::split_paths(&path);
    which(name, paths).ok_or_else(|| format!("cannot find the interpreter {name} on PATH"))
}

fn which(name: &str, paths: impl Iterator<Item = PathBuf>) -> Option<Interpreter> {
    #[cfg(windows)]
    let exe = if name.to_ascii_lowercase().ends_with(".exe") {
        name.to_owned()
    } else {
        format!("{name}.exe")
    };
    #[cfg(windows)]
    let name = &exe;
    paths.filter(|p| p.is_absolute()).find_map(|dir| {
        let file = dir.join(name);
        let target = file.canonicalize().ok()?;
        let meta = file.metadata().ok()?;
        if !meta.is_file() {
            return None;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o111 == 0 {
                return None;
            }
        }
        #[cfg(windows)]
        if !target.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
            return None;
        }
        Some(Interpreter { path: file, target })
    })
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    /// The project root or the installation folder, always canonical.
    root: PathBuf,
    project: bool,
    plugin: String,
    version: String,
    digest: String,
    interpreter: Option<Interpreter>,
    allow: bool,
}

impl Answer {
    fn same_site(&self, other: &Self) -> bool {
        self.plugin == other.plugin && self.project == other.project && self.root == other.root
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Answers {
    #[serde(default)]
    program: Vec<Answer>,
}

impl Answers {
    fn read(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    fn trust(&self, current: &Answer) -> Result<Trust, String> {
        let mut found = self.program.iter().filter(|a| a.same_site(current));
        let Some(previous) = found.next() else { return Ok(Trust::Unasked) };
        if found.next().is_some() {
            return Err(format!("two answers for the program {}", current.plugin));
        }
        Ok(if !previous.allow {
            Trust::Denied
        } else if previous == current {
            Trust::Allowed
        } else {
            Trust::Changed { was: previous.version.clone() }
        })
    }

    fn write(&self, path: &Path) -> Result<(), String> {
        let header = "# Each answer is for one program, its files, interpreter and location.\n";
        let text = format!("{header}{}", toml::to_string(self).map_err(|e| e.to_string())?);
        mg_module::write_replacing(path, text.as_bytes())
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Lives beside project-plugins.toml, never inside a project.
pub const ANSWERS_FILE: &str = "external-programs.toml";

pub fn answers_path() -> Option<PathBuf> {
    mg_module::build::data_dir().map(|d| d.join(ANSWERS_FILE))
}

/// Forget only answers about projects that have gone, in the same way
/// as [`crate::project::prune`]. Installed programs keep their answers.
pub fn prune(path: &Path) -> Result<Vec<crate::project::Answer>, String> {
    if matches!(path.try_exists(), Ok(false)) {
        return Ok(Vec::new());
    }
    let _lock = answer_lock(path)?;
    let mut answers = Answers::read(path)?;
    let (gone, kept) = answers
        .program
        .into_iter()
        .partition::<Vec<_>, _>(|a| a.project && matches!(a.root.try_exists(), Ok(false)));
    if !gone.is_empty() {
        answers.program = kept;
        answers.write(path)?;
    }
    Ok(gone
        .into_iter()
        .map(|a| crate::project::Answer {
            project: a.root,
            plugin: a.plugin,
            allow: a.allow,
            version: a.version,
            digest: a.digest,
        })
        .collect())
}

fn answer_lock(path: &Path) -> Result<std::fs::File, String> {
    use std::fs::{self, OpenOptions};
    let lock = path.with_extension("toml.lock");
    let make = || -> std::io::Result<_> {
        if let Some(parent) = lock.parent() {
            fs::create_dir_all(parent)?;
        }
        let file =
            OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&lock)?;
        file.lock()?;
        Ok(file)
    };
    make().map_err(|e| format!("{}: {e}", lock.display()))
}

impl Plugin {
    /// The decision for this exact snapshot, if it is an external program.
    pub fn program_trust(&self) -> Option<&Trust> {
        self.program.as_ref().map(|p| &p.trust)
    }

    /// Absolute path of the interpreter for this snapshot, if there is
    /// one. A program that needs an interpreter cannot run without it.
    pub fn program_interpreter(&self) -> Option<&Path> {
        Some(&self.program.as_ref()?.interpreter.as_ref().ok()?.as_ref()?.path)
    }

    /// Where the interpreter path led when this program was loaded.
    pub fn program_interpreter_target(&self) -> Option<&Path> {
        Some(&self.program.as_ref()?.interpreter.as_ref().ok()?.as_ref()?.target)
    }

    /// What the question names. The program's files are covered by the
    /// digest. The interpreter and its libraries can change independently.
    pub fn program_description(&self) -> Option<String> {
        let program = self.program.as_ref()?;
        let file = &self.manifest.entry;
        Some(match &program.interpreter {
            Ok(Some(exe)) if exe.path != exe.target => {
                format!("{} (to {}) {file}", exe.path.display(), exe.target.display())
            }
            Ok(Some(exe)) => format!("{} {file}", exe.path.display()),
            Ok(None) => file.clone(),
            Err(error) => format!("{file} ({error})"),
        })
    }

    /// Check the approval at load time. A missing or unreadable answer
    /// never inherits a previous job's permission.
    pub fn read_program_answer(
        &mut self,
        path: &Path,
        project: Option<&Path>,
    ) -> Result<(), String> {
        self.program_decision(path, project, None)
    }

    /// Only for an individual answer to the question about a program.
    pub fn answer_program(
        &mut self,
        path: &Path,
        project: Option<&Path>,
        allow: bool,
    ) -> Result<(), String> {
        self.program_decision(path, project, Some(allow))
    }

    fn program_decision(
        &mut self,
        path: &Path,
        project: Option<&Path>,
        answer: Option<bool>,
    ) -> Result<(), String> {
        let state = self.program.as_mut().ok_or("this plugin is not an external program")?;
        state.trust = Trust::Unasked;
        if self.frozen.is_some() != project.is_some() {
            return Err("the program belongs to a different location".into());
        }
        let root = project.unwrap_or(&self.dir);
        let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
        // Losing a concurrent no while remembering an unrelated yes
        // would let the first program run again. Readers see whole files.
        let _lock = answer.map(|_| answer_lock(path)).transpose()?;
        let mut answers = Answers::read(path)?;
        let id = &self.manifest.id;
        let current = Answer {
            root,
            project: project.is_some(),
            plugin: id.clone(),
            version: self.manifest.version.clone(),
            digest: state.source.digest.clone(),
            interpreter: state.interpreter.as_ref().ok().cloned().flatten(),
            allow: true,
        };
        let trust = match answer {
            None => answers.trust(&current)?,
            Some(allow) => {
                if allow {
                    state.interpreter.as_ref().map_err(Clone::clone)?;
                }
                answers.program.retain(|a| !a.same_site(&current));
                answers.program.push(Answer { allow, ..current });
                answers.write(path)?;
                if allow { Trust::Allowed } else { Trust::Denied }
            }
        };
        if trust.runs() {
            state.interpreter.as_ref().map_err(Clone::clone)?;
        }
        state.trust = trust;
        Ok(())
    }

    /// The CLI's explicit, one-run permission. There is no wildcard or
    /// equivalent of the project-wide switch for a program.
    pub fn pin_program(&mut self, pin: &str) -> Result<(), String> {
        let program = self.program.as_mut().ok_or("this plugin is not an external program")?;
        program.trust = Trust::Unasked;
        let expected = format!("{}={}", self.manifest.id, program.source.digest);
        if pin != expected {
            return Err(format!(
                "the files of {} do not match the program you allowed",
                self.manifest.id
            ));
        }
        program.interpreter.as_ref().map_err(Clone::clone)?;
        program.trust = Trust::Allowed;
        Ok(())
    }

    pub(crate) fn approved_program(&self) -> Result<&Program, String> {
        let p = self.program.as_ref().ok_or("no external program")?;
        if !p.trust.runs() {
            return Err(format!(
                "{} is an external program. Allow it separately before it runs",
                self.manifest.id
            ));
        }
        // A plugin snapshot's manifest is public for inspection. Never use
        // an entry point other than the one in the approved files.
        let bytes = p.source.files.get("plugin.cfg").ok_or("no plugin.cfg in the program")?;
        let manifest =
            crate::Manifest::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)?;
        if manifest != self.manifest {
            return Err("the plugin's manifest changed after approval".into());
        }
        if let Some(exe) = p.interpreter.as_ref().map_err(Clone::clone)?
            && exe.path.canonicalize().as_ref().ok() != Some(&exe.target)
        {
            return Err(format!("the interpreter {} changed after approval", exe.path.display()));
        }
        Ok(p)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn an_interpreter_keeps_its_invocation_name_and_the_link_target() {
        let dir = mg_testkit::scratch_dir("program-interpreter");
        let path = dir.join("tool");
        let file = std::env::current_exe().unwrap();
        symlink(&file, &path).unwrap();
        let exe = which("tool", [PathBuf::from("."), dir].into_iter()).unwrap();
        assert_eq!(exe.path, path);
        assert_eq!(exe.target, file.canonicalize().unwrap());
    }
}
