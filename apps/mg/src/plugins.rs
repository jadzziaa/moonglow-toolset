//! `mg plugin`: plugins from the command line, and in a build pipeline.
//! Scripts run in the Luau sandbox. A program needs separate approval.
//! Each reads the module as it is on disk. The command line answers
//! questions and applies the edits from a job as one command.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use anyhow::{Context, Result, anyhow, bail};
use mg_edit::{Command, Workspace};
use mg_module::Module;
use mg_module::doctor::Severity;
use mg_plugin::project::Trust;
use mg_plugin::{Answer, FieldKind, Host, Input, Level, Plugin, PluginError, Question, Runtime};
use mg_resman::GameInstall;
use mg_rules::GameData;
use serde_json::json;

use super::Output;

/// The plugins a folder names: the one it is, or those in its folders.
pub(crate) fn plugins_in(dir: &Path) -> Vec<Result<Plugin, PluginError>> {
    if dir.join("plugin.cfg").is_file() {
        vec![Plugin::load(dir)]
    } else {
        mg_plugin::discover(dir)
    }
}

/// Catches Ctrl+C, a TERM and the terminal closing, once for the process, where a program
/// may run (`programs`): a signal then stops the program jobs under way (each its process
/// group and its staged folder, as any stopped job) and `mg` ends with a failure, applying
/// and saving nothing more. With no program job under way it ends `mg` at once, as the
/// signal would have. Nothing is caught for scripts alone. (`mg serve` and `mg watch` run no
/// plugin, so no other handler is there; if one is, this does nothing.)
fn catch_signals(programs: bool) {
    static CAUGHT: std::sync::Once = std::sync::Once::new();
    if programs {
        CAUGHT.call_once(|| {
            let _ = ctrlc::set_handler(|| {
                if !mg_plugin::external::interrupt() {
                    std::process::exit(130);
                }
            });
        });
    }
}

/// Whether a signal stopped a program job: `mg` then ends with a failure.
pub(crate) fn interrupted() -> bool {
    mg_plugin::external::interrupted()
}

/// An error if a signal stopped a program job: what was to follow (`then`) does not.
fn not_interrupted(then: &str) -> Result<()> {
    if interrupted() { Err(anyhow!("interrupted: {then}")) } else { Ok(()) }
}

/// The permission of an external program (API 0.17) for one run: `ID=sha256:DIGEST`,
/// for each program (repeatable). An external plugin is a program of its own: not
/// sandboxed, it runs with your rights. Nothing else allows one: not `--yes`, not
/// `--allow-project-plugins`, not `mg plugin allow` without `--external`, not an answer
/// for the same files elsewhere. A program named on the command line is allowed only
/// by this, for the files whose digest `mg plugin list` says; a project's own program
/// only by `mg plugin allow PROJECT ID --external`.
#[derive(Debug, Clone, Default, clap::Args)]
pub(crate) struct Pins {
    /// Let ONE external program run this once: ID=sha256:DIGEST, as `mg plugin
    /// list` shows it (repeatable, one for each program; it must match the
    /// files exactly). The program is no script: it is not sandboxed and
    /// runs with your rights. Only a program in a folder named on this command
    /// line takes it; a project's own is allowed by `mg plugin allow
    /// PROJECT ID --external`.
    #[arg(long = "allow-external", value_name = "ID=sha256:DIGEST", value_parser = pin_of)]
    pub allow_external: Vec<String>,
}

/// A pin as given: an id and the digest `sha256:` and 64 lower-case hexadecimal digits.
fn pin_of(text: &str) -> Result<String, String> {
    let (id, digest) = text.split_once('=').ok_or("give it as ID=sha256:DIGEST")?;
    let hex = digest.strip_prefix("sha256:").unwrap_or_default();
    if id.is_empty() || id.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("the plugin's id comes before the =".into());
    }
    if hex.len() != 64 || !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("the digest is sha256: and 64 lower-case hexadecimal digits".into());
    }
    Ok(text.to_string())
}

/// The pin that allows this snapshot of a program, for `--allow-external`.
fn pin_text(p: &Plugin) -> String {
    format!("{}={}", p.manifest.id, p.code_digest().unwrap_or_default())
}

/// Gives each pin to the one external plugin it names, among those named on the
/// command line: refused if it names none, a script (not a program), or two
/// plugins of that id, if two plugins named share an external one's id, if a
/// pin is given twice, or if the files do not match the digest. A pin is for
/// the snapshot that runs: nothing here reads any stored answer.
fn pin_named(plugins: &mut [Plugin], pins: &[String]) -> Result<()> {
    for p in plugins.iter().filter(|p| p.manifest.is_external()) {
        let id = &p.manifest.id;
        if plugins.iter().filter(|q| q.manifest.id == *id).count() > 1 {
            bail!("{id}: two of the plugins named have this id, one an external program: name one");
        }
    }
    // (All of them looked at before any is given: one wrong allows none.)
    let mut given: Vec<&str> = Vec::new();
    for pin in pins {
        let Some((id, _)) = pin.split_once('=') else {
            bail!("--allow-external {pin}: give it as ID=sha256:DIGEST");
        };
        if given.contains(&id) {
            bail!("--allow-external {id}: given twice");
        }
        given.push(id);
    }
    for pin in pins {
        let id = pin.split_once('=').map_or("", |(id, _)| id);
        let Some(p) = plugins.iter_mut().find(|p| p.manifest.id == id) else {
            bail!("--allow-external {id}: no plugin named on this command line has that id");
        };
        if !p.manifest.is_external() {
            bail!("--allow-external {id}: not an external program (a script is sandboxed)");
        }
        let digest = p.code_digest().unwrap_or_default();
        if *pin != format!("{id}={digest}") {
            bail!(
                "--allow-external {pin}: the files of {id} do not match this digest (they are \
                 {digest}): nothing was allowed"
            );
        }
        p.pin_program(pin).map_err(|e| anyhow!("--allow-external {pin}: {e}"))?;
    }
    Ok(())
}

/// Why an external program may not run: it is not allowed by itself, whatever else is
/// said of its plugin. None: it is no program, or it is allowed.
fn program_refused(p: &Plugin) -> Option<String> {
    if !p.manifest.is_external() || p.program_trust().is_some_and(Trust::runs) {
        return None;
    }
    let id = &p.manifest.id;
    Some(format!(
        "{id} is an external program: it is not sandboxed and runs with your rights, and \
         only an answer for that program alone lets it run. It did not run. Allow this \
         one run with --allow-external {}",
        pin_text(p)
    ))
}

/// A pin covers the files alone. Report the interpreter found on PATH in
/// the command's notes, including in JSON mode.
fn note_interpreter(p: &Plugin, out: &mut Output) {
    if let Some(interpreter) = p.program_interpreter() {
        out.note(format!("{} uses {}", p.manifest.id, interpreter.display()));
    }
}

/// Every program among `plugins` is allowed, or the first that is not is the error.
fn programs_allowed(plugins: &[Plugin]) -> Result<()> {
    match plugins.iter().find_map(program_refused) {
        Some(why) => bail!("{why}"),
        None => Ok(()),
    }
}

/// The plugins the command line names (`dirs`), each folder's own or those in it,
/// with the pins given to the programs among them: any program not allowed is an
/// error, as one not allowed that is named is never a plugin skipped in silence.
fn load_named(dirs: &[PathBuf], pins: &[String], out: &mut Output) -> Result<Vec<Plugin>> {
    let mut plugins = load_plugins_from_dirs(dirs)?;
    pin_named(&mut plugins, pins)?;
    programs_allowed(&plugins)?;
    for p in &plugins {
        note_interpreter(p, out);
    }
    Ok(plugins)
}

/// What a plugin is told of the module's NWSync content
/// (`mg.nwsync.status()`): the manifest put into its game data, as the
/// window has it. No look at how much of its data is here, and nothing
/// under way: `mg` runs no Sync beside a plugin.
pub(crate) type NwSyncState = Option<mg_module::nwsync_content::State>;

/// The game's data as a plugin reads it: the module's haks and the module
/// layered in, its talk table. `None` (with a note) without a game. And
/// what became of the module's NWSync content as it was put together.
pub(crate) fn game_for(
    gi: Option<&GameInstall>,
    m: &Module,
    out: &mut Output,
) -> (Option<Arc<GameData>>, NwSyncState) {
    let Some(gi) = gi else {
        out.note("no game install found: a plugin's game data is empty (--root, or NWN_ROOT)");
        return (None, nwsync_alone(m));
    };
    let found = m.game_data(gi).map_err(anyhow::Error::from).and_then(|found| {
        let nwsync = (found.nwsync.as_ref())
            .map(|n| mg_module::nwsync_content::State::of(&n.settings.url, Some(n), None));
        crate::said(found, out).map(|game| (game, nwsync))
    });
    match found {
        Ok((game, nwsync)) => (Some(Arc::new(game)), nwsync),
        Err(e) => {
            out.note(format!("warning: the game data could not be read: {e:#}"));
            (None, None)
        }
    }
}

/// Where the module's haks are found, as a plugin's `ctx.module:haks()`
/// tells it (API 0.13): the hak folders of the install, then the NWSync
/// content as `game_for` put it in. None without a game install.
pub(crate) fn haks_for(
    gi: Option<&GameInstall>,
    m: &Module,
    nwsync: &NwSyncState,
) -> Option<Vec<mg_module::game_data::HakPlace>> {
    Some(m.hak_places(gi?, nwsync.as_ref()))
}

/// The user folder `mg` was given or found (none with `--no-user-dir`),
/// set once from the command line: where the game's NWSync storage is
/// read without a game install.
pub(crate) static USER_DIR: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();

/// The module's NWSync content as a plugin's `mg.nwsync.status()` tells
/// it where no game install was found: the manifest is read from the
/// game's storage in the user folder, or Moonglow's cache, neither of
/// which needs the game, and put into game data of its own alone.
fn nwsync_alone(m: &Module) -> NwSyncState {
    let settings = m.project_file.nwsync_settings()?;
    let user = USER_DIR.get().cloned().flatten();
    let install = GameInstall::new(PathBuf::new(), user, "en");
    let mounted =
        m.mount_nwsync(&mut mg_resman::ResMan::new(), &install, &settings, &mut Vec::new());
    Some(mg_module::nwsync_content::State::of(&settings.url, Some(&mounted), None))
}

/// The command line as a plugin's host: the log kept for the output, a
/// form answered with its defaults and `--answer`s, a question with
/// `--yes` or no.
#[derive(Default)]
pub(crate) struct CliHost {
    pub(crate) log: RefCell<Vec<(Level, String)>>,
    answers: BTreeMap<String, String>,
    /// The files and folders it gets where it asks for one, in order.
    files: RefCell<std::collections::VecDeque<PathBuf>>,
    yes: bool,
    /// Answers given that no form asked for (a misspelled id, likely).
    used: RefCell<Vec<String>>,
    /// What went wrong answering (reported after the run).
    faults: RefCell<Vec<String>>,
}

impl Host for CliHost {
    fn log(&self, level: Level, text: &str) {
        self.log.borrow_mut().push((level, text.to_string()));
    }

    fn ask(&self, question: &Question) -> Option<Answer> {
        match question {
            Question::Message(text) => {
                self.log(Level::Info, text);
                Some(Answer::Yes)
            }
            Question::Confirm(text) => {
                let said = if self.yes { "yes" } else { "no (pass --yes to agree)" };
                self.log(Level::Info, &format!("{text} {said}"));
                Some(if self.yes { Answer::Yes } else { Answer::No })
            }
            Question::Form { fields, .. } => Some(Answer::Values(self.values(fields))),
            // A wizard's page: as a form, then on (nobody goes back).
            Question::Page(page) => {
                let at = if page.title.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", page.title)
                };
                self.log(Level::Info, &format!("page {} of {}{at}", page.step, page.steps));
                Some(Answer::Page { values: self.values(&page.fields), back: false })
            }
            Question::File { title, .. } | Question::Folder { title } => {
                let given = self.files.borrow_mut().pop_front();
                match &given {
                    Some(path) => self.log(Level::Info, &format!("{title} {}", path.display())),
                    None => self.log(Level::Info, &format!("{title} none given (--file PATH)")),
                }
                given.map(Answer::Path)
            }
        }
    }
}

impl CliHost {
    /// A form's values: its defaults, and the `--answer`s for its fields.
    fn values(&self, fields: &[mg_plugin::FormField]) -> BTreeMap<String, serde_json::Value> {
        {
            let mut values = BTreeMap::new();
            for f in fields {
                let given = self.answers.get(&f.id);
                if given.is_some() {
                    self.used.borrow_mut().push(f.id.clone());
                }
                let fault = |why: String| {
                    self.faults.borrow_mut().push(format!("--answer {}: {why}", f.id));
                };
                let value = match (&f.kind, given) {
                    (FieldKind::Text { default }, g) => json!(g.unwrap_or(default)),
                    (FieldKind::Number { default, min, max }, g) => {
                        let n = match g.map(|g| g.trim().parse::<f64>()) {
                            None => *default,
                            Some(Ok(n)) if n.is_finite() => n,
                            // (`nan` and `inf` parse, and are none.)
                            Some(_) => {
                                fault(format!("{:?} is not a number", g.unwrap()));
                                *default
                            }
                        };
                        if min.is_some_and(|m| n < m) || max.is_some_and(|m| n > m) {
                            fault(format!("{n} is outside what the field takes"));
                        }
                        json!(n)
                    }
                    (FieldKind::Check { default }, g) => match g.map(|g| g.trim()) {
                        None => json!(default),
                        Some("true" | "yes" | "1") => json!(true),
                        Some("false" | "no" | "0") => json!(false),
                        Some(other) => {
                            fault(format!("{other:?} is not true or false"));
                            json!(default)
                        }
                    },
                    (FieldKind::Choice { choices, default }, g) => match g {
                        None => json!(choices[*default].text),
                        Some(g) if choices.iter().any(|c| c.text == *g) => json!(g),
                        Some(g) => {
                            let texts: Vec<&str> =
                                choices.iter().map(|c| c.text.as_str()).collect();
                            fault(format!("{g:?} is not one of {}", texts.join(", ")));
                            json!(choices[*default].text)
                        }
                    },
                    (FieldKind::Color { default, .. }, g) => {
                        let c = match g.map(|g| mg_plugin::color_of(g).ok_or(g)) {
                            None => *default,
                            Some(Ok(c)) => c,
                            Some(Err(g)) => {
                                fault(format!("{g:?} is not a color, #rrggbb"));
                                *default
                            }
                        };
                        json!(mg_plugin::color_text(c))
                    }
                };
                values.insert(f.id.clone(), value);
            }
            values
        }
    }

    /// `answers` (`ID=VALUE`) over those of `answers_file` (a JSON
    /// object of values by field id, `--answers`).
    pub(crate) fn new(
        answers: &[String],
        answers_file: Option<&Path>,
        files: &[PathBuf],
        yes: bool,
    ) -> Result<CliHost> {
        let mut all: BTreeMap<String, String> = BTreeMap::new();
        if let Some(path) = answers_file {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("--answers {}", path.display()))?;
            let given: serde_json::Value = serde_json::from_str(&text)
                .with_context(|| format!("--answers {}: not JSON", path.display()))?;
            let Some(given) = given.as_object() else {
                bail!("--answers {}: a JSON object of values by field id", path.display());
            };
            for (id, v) in given {
                let v = match v {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Number(_) | serde_json::Value::Bool(_) => v.to_string(),
                    other => bail!(
                        "--answers {}: {id}: text, a number, true or false, not {other}",
                        path.display()
                    ),
                };
                all.insert(id.clone(), v);
            }
        }
        for a in answers {
            let (k, v) = a
                .split_once('=')
                .with_context(|| format!("--answer {a:?}: give it as ID=VALUE"))?;
            all.insert(k.trim().to_string(), v.to_string());
        }
        let files = RefCell::new(files.iter().cloned().collect());
        Ok(CliHost { answers: all, files, yes, ..Default::default() })
    }

    /// What was wrong with the answers given, if anything: nothing is
    /// saved then.
    fn answered(&self) -> Result<()> {
        let used = self.used.borrow();
        if let Some(unasked) = self.answers.keys().find(|k| !used.contains(k)) {
            bail!("--answer {unasked}: no form asked for it");
        }
        if let Some(fault) = self.faults.borrow().first() {
            bail!("{fault}");
        }
        if let Some(unasked) = self.files.borrow().front() {
            bail!("--file {}: the plugin asked for no more files", unasked.display());
        }
        Ok(())
    }

    /// The log as the output's notes.
    fn finish(&self, out: &mut Output) {
        let mut log = Vec::new();
        for (level, text) in self.log.borrow().iter() {
            let level = match level {
                Level::Info => "info",
                Level::Warning => "warning",
                Level::Error => "error",
            };
            out.note(format!("{level}: {text}"));
            log.push(json!({ "level": level, "text": text }));
        }
        if let serde_json::Value::Object(o) = &mut out.json {
            o.insert("log".into(), log.into());
        }
    }
}

/// What the user answered about projects' own plugins, as Moonglow keeps
/// them in its own folder (never a project's): one that can't be read
/// allows nothing, and is said.
fn answers(out: &mut Output) -> mg_plugin::project::Answers {
    let Some(path) = mg_plugin::project::answers_path() else {
        return Default::default();
    };
    match mg_plugin::project::Answers::read(&path) {
        Ok(a) => a,
        Err(e) => {
            out.note(format!(
                "warning: {e}: none of a project's plugins is allowed until it reads"
            ));
            Default::default()
        }
    }
}

/// `mg plugin allow`: allows a project's own plugins as they are now (or,
/// `deny`, keeps them off), as the window's question does: the answer kept
/// in Moonglow's own folder, by the project, the plugin and its content.
/// No ids: every one of the project's scripts. A program (API 0.17) is
/// never among them: it runs with your rights, so it is answered for one
/// at a time, by its id, with `external`, and kept apart from the scripts'.
pub(crate) fn allow(project: &Path, ids: &[String], deny: bool, external: bool) -> Result<Output> {
    let root = crate::project_root(project)?;
    let file = mg_module::project_file::ProjectFile::read(&root);
    let mut found: Vec<Plugin> = mg_plugin::project::discover(&root, &file)
        .into_iter()
        .map(|f| f.plugin.map_err(|e| anyhow!("{e}")))
        .collect::<Result<_>>()?;
    if let Some(id) = ids.iter().find(|id| !found.iter().any(|p| p.manifest.id == **id)) {
        bail!("{}: the project has no plugin {id}", root.display());
    }
    if external {
        return allow_program(&root, &mut found, ids, deny);
    }
    if let Some(p) = found.iter().find(|p| p.manifest.is_external() && ids.contains(&p.manifest.id))
    {
        bail!(
            "{id} is an external program: it runs with your rights, and is answered for by \
             itself: mg plugin allow PROJECT {id} --external{}",
            if deny { " --deny" } else { "" },
            id = p.manifest.id
        );
    }
    let path = mg_plugin::project::answers_path()
        .context("Moonglow's data folder is not known: nowhere to keep the answer")?;
    let mut out = Output::default();
    let mut done = Vec::new();
    let mut programs = Vec::new();
    for p in found.iter().filter(|p| ids.is_empty() || ids.contains(&p.manifest.id)) {
        if p.manifest.is_external() {
            // (No answer is kept for it: a yes to scripts is no yes to a program.)
            programs.push(p.manifest.id.clone());
            out.note(format!(
                "{id} is an external program (runs with your rights, not sandboxed): not \
                 answered for here, allow it by itself with `mg plugin allow PROJECT {id} \
                 --external`",
                id = p.manifest.id
            ));
            continue;
        }
        mg_plugin::project::decide(&path, &root, p, !deny).map_err(|e| anyhow!("{e}"))?;
        let m = &p.manifest;
        let said = if deny { "denied" } else { "allowed" };
        out.line(format!("{}\t{} {}\t{said}", m.id, m.name, m.version));
        done.push(
            json!({ "id": m.id, "version": m.version, "digest": p.digest(), "allow": !deny }),
        );
    }
    out.json = json!({ "project": root.display().to_string(), "plugins": done });
    if let serde_json::Value::Object(o) = &mut out.json
        && !programs.is_empty()
    {
        o.insert("programs_not_answered".into(), json!(programs));
    }
    Ok(out)
}

/// `mg plugin allow PROJECT ID --external`: the answer for one program of the project
/// (never several, never by default), kept in its own file in Moonglow's data folder
/// with the program's files, the interpreter found and the project's place.
fn allow_program(root: &Path, found: &mut [Plugin], ids: &[String], deny: bool) -> Result<Output> {
    let [id] = ids else {
        bail!(
            "--external answers for one program at a time: name its id (`mg plugin list \
             --project` shows them)"
        );
    };
    let mut same = found.iter_mut().filter(|p| p.manifest.id == *id);
    let (Some(p), None) = (same.next(), same.next()) else {
        bail!("{}: two plugins of the project have the id {id}", root.display());
    };
    if !p.manifest.is_external() {
        bail!("{id} is no external program: `mg plugin allow` without --external answers for it");
    }
    let path = mg_plugin::external::answers_path()
        .context("Moonglow's data folder is not known: nowhere to keep the answer")?;
    p.answer_program(&path, Some(root), !deny).map_err(|e| anyhow!("{id}: {e}"))?;
    let m = &p.manifest;
    let (program, digest) = (p.program_description().unwrap_or_default(), p.code_digest());
    let said = if deny { "denied" } else { "allowed" };
    let digest = digest.unwrap_or_default();
    let mut out = Output::new(json!({
        "project": root.display().to_string(),
        "plugins": [{
            "id": m.id, "version": m.version, "digest": digest, "allow": !deny,
            "external": true, "program": program,
        }],
    }));
    out.line(format!("{}\t{} {}\t{said}\t{program}\t{digest}", m.id, m.name, m.version));
    if !deny {
        out.note(format!(
            "{} runs as a program of yours, with your rights, whenever this project's checks, \
             events and commands call it: only these files, this interpreter, this project",
            m.name
        ));
    }
    Ok(out)
}

/// `mg plugin allow --prune`: the answers kept for projects no longer on
/// disk taken out, each said.
pub(crate) fn prune() -> Result<Output> {
    let path = mg_plugin::project::answers_path()
        .context("Moonglow's data folder is not known: no answers to prune")?;
    let mut gone = mg_plugin::project::prune(&path).map_err(|e| anyhow!("{e}"))?;
    let programs = path.with_file_name(mg_plugin::external::ANSWERS_FILE);
    gone.extend(mg_plugin::external::prune(&programs).map_err(|e| anyhow!("{e}"))?);
    let mut out = Output::default();
    for a in &gone {
        let said = if a.allow { "allowed" } else { "denied" };
        out.line(format!("{}\t{} {}\t{said}, taken out", a.project.display(), a.plugin, a.version));
    }
    if gone.is_empty() {
        out.note("every project answered for is on disk: nothing taken out".to_string());
    }
    let list: Vec<_> = (gone.iter())
        .map(|a| json!({ "project": a.project.display().to_string(), "id": a.plugin, "version": a.version, "allow": a.allow }))
        .collect();
    out.json = json!({ "pruned": list });
    Ok(out)
}

/// `mg plugin tidy`: what is kept of the settings of the project's
/// plugins and of those named tidied, as the settings' form's Tidy Up
/// does ([`mg_plugin::settings::tidy`]): in the project's files and in
/// Moonglow's own of scope `user`.
pub(crate) fn tidy(project: &Path, dirs: &[PathBuf], dry_run: bool) -> Result<Output> {
    let root = crate::project_root(project)?;
    let mut plugins: Vec<Plugin> = Vec::new();
    for dir in dirs {
        for p in plugins_in(dir) {
            plugins.push(p.map_err(|e| anyhow!("{e}"))?);
        }
    }
    let file = mg_module::project_file::ProjectFile::read(&root);
    for f in mg_plugin::project::discover(&root, &file) {
        // (One named stands in for the project's of its id.)
        match f.plugin {
            Ok(p) if plugins.iter().any(|n| n.manifest.id == p.manifest.id) => {}
            Ok(p) => plugins.push(p),
            Err(e) => bail!("the project's plugin in {}: {e}", f.dir.display()),
        }
    }
    let path = mg_plugin::settings::user_path();
    let mut user = match &path {
        Some(p) => mg_plugin::settings::read_user(p).map_err(|e| anyhow!("{e}"))?,
        None => Default::default(),
    };
    let mut out = Output::default();
    let mut all = Vec::new();
    for p in &plugins {
        // (The files read again: the one before may have changed them.)
        let file = mg_module::project_file::ProjectFile::read(&root);
        let had = user.clone();
        let done = mg_plugin::settings::tidy(&p.manifest, &mut user, Some((&root, &file)), dry_run);
        // What it moved into the user's own file is written before
        // anything else is tidied, whether or not the tidy went through:
        // it is out of the project's file already, and a failure further
        // on (this plugin's, or the next one's) would leave it in neither.
        if let (Some(path), false, true) = (&path, dry_run, user != had) {
            mg_plugin::settings::write_user(path, &user).map_err(|e| anyhow!("{e}"))?;
        }
        let done = done.map_err(|e| anyhow!("{}: {e}", p.manifest.id))?;
        for line in &done {
            out.line(format!("{}\t{}{line}", p.manifest.id, if dry_run { "would: " } else { "" }));
        }
        all.push(json!({ "id": p.manifest.id, "done": done }));
    }
    let known: Vec<&str> = plugins.iter().map(|p| p.manifest.id.as_str()).collect();
    let file = mg_module::project_file::ProjectFile::read(&root);
    for s in mg_plugin::settings::unclaimed(&file, &known) {
        out.note(format!("warning: {s}"));
    }
    out.json = json!({ "project": root.display().to_string(), "plugins": all, "dry_run": dry_run });
    Ok(out)
}

/// A setting as `mg plugin list` says it: its id, kind, scope and value.
fn setting_json(d: &mg_plugin::SettingDecl, value: &mg_plugin::SettingValue) -> serde_json::Value {
    use mg_plugin::SettingKind;
    let choices = match &d.kind {
        SettingKind::Choice(c) => json!(c),
        SettingKind::List(c) if !c.is_empty() => json!(c),
        _ => serde_json::Value::Null,
    };
    let (min, max) = match &d.kind {
        SettingKind::Int { min, max } => (json!(min), json!(max)),
        SettingKind::Float { min, max } => (json!(min), json!(max)),
        _ => (serde_json::Value::Null, serde_json::Value::Null),
    };
    let pattern = match &d.kind {
        SettingKind::Pattern(p) => json!(p),
        _ => serde_json::Value::Null,
    };
    let pick = match &d.kind {
        SettingKind::Path { folder: true } => json!("folder"),
        SettingKind::Path { folder: false } => json!("file"),
        _ => serde_json::Value::Null,
    };
    json!({
        "id": d.id, "type": d.kind.name(), "scope": d.scope.name(), "label": d.label,
        "help": d.help, "default": mg_plugin::settings::to_json(&d.default),
        "value": mg_plugin::settings::to_json(value), "choices": choices, "min": min, "max": max,
        "pattern": pattern, "pick": pick,
    })
}

/// `mg plugin list`: what each plugin is and adds; with `project`, also
/// the project's own plugins, as the builder allowed them. A program (API
/// 0.17) says so, with the program run, its files' digest and how it is
/// allowed: by `--allow-external ID=DIGEST` for one run (a folder named), or
/// `mg plugin allow PROJECT ID --external` (the project's own).
pub(crate) fn list(dirs: &[PathBuf], project: Option<&Path>) -> Result<Output> {
    let mut out = Output::default();
    let mut all = Vec::new();
    let mut found_all: Vec<(Result<Plugin, PluginError>, Option<mg_plugin::project::Trust>)> =
        dirs.iter().flat_map(|d| plugins_in(d)).map(|p| (p, None)).collect();
    let file = match project {
        Some(path) => {
            let root = crate::project_root(path)?;
            let file = mg_module::project_file::ProjectFile::read(&root);
            for line in file.errors.iter().chain(&file.warnings) {
                out.note(line.clone());
            }
            let found = mg_plugin::project::discover(&root, &file);
            let answers = answers(&mut out);
            if found.is_empty() {
                out.note(format!(
                    "{}: the project comes with no plugins (none in {})",
                    root.display(),
                    mg_plugin::project::folder(&root, &file).display()
                ));
            }
            for f in found {
                match f.plugin {
                    Ok(mut p) => {
                        let t = project_trust(&answers, &root, &mut p, &mut out);
                        found_all.push((Ok(p), Some(t)));
                    }
                    Err(e) => out.note(format!("warning: {e}")),
                }
            }
            Some(file)
        }
        None => None,
    };
    {
        for (found, trust) in found_all {
            match found {
                Ok(p) => {
                    let m = &p.manifest;
                    let state = match &trust {
                        Some(t) => format!("\tthe project's: {}", t.name()),
                        None => String::new(),
                    };
                    out.line(format!(
                        "{}\t{} {}\t{}{state}",
                        m.id,
                        m.name,
                        m.version,
                        p.dir.display()
                    ));
                    // A program: said first, with what it is run as and the digest
                    // that allows these very files.
                    let program = program_json(&p, trust.is_some());
                    if let Some(program) = &program {
                        out.line(format!(
                            "\truntime\texternal program: not sandboxed, runs with your rights\t{}",
                            program["description"].as_str().unwrap_or_default()
                        ));
                        out.line(format!(
                            "\tdigest\t{}",
                            program["digest"].as_str().unwrap_or_default()
                        ));
                        out.line(match program["allow_with"].as_str() {
                            Some(with) => format!("\tallow\t{with}"),
                            None => format!("\tallow\tmg plugin allow PROJECT {} --external", m.id),
                        });
                    }
                    for c in &m.commands {
                        let on: Vec<String> = c.targets.iter().map(|t| t.name()).collect();
                        let on = if on.is_empty() {
                            String::new()
                        } else {
                            format!("\tfor {}", on.join(", "))
                        };
                        out.line(format!("\tcommand\t{}\t{}{on}", c.id, c.path_title()));
                    }
                    for c in &m.checks {
                        out.line(format!("\tcheck\t{}\t{}", c.id, c.title));
                    }
                    for e in &m.events {
                        out.line(format!("\tevent\t{}\t{}\t{}", e.id, e.on.name(), e.said()));
                    }
                    let names = |t: &[mg_plugin::Target]| -> Vec<String> {
                        t.iter().map(|t| t.name()).collect()
                    };
                    for e in &m.exporters {
                        let to = match (e.folder, e.extension.as_str()) {
                            (true, _) => "to a folder".to_string(),
                            (false, "") => "to a file".to_string(),
                            (false, ext) => format!("to a .{ext} file"),
                        };
                        let of = match names(&e.targets).as_slice() {
                            [] => "of the module".to_string(),
                            t => format!("of what is selected ({})", t.join(", ")),
                        };
                        out.line(format!("\texporter\t{}\t{}\t{to}, {of}", e.id, e.title));
                    }
                    for i in &m.importers {
                        let from = match (i.folder, i.extensions.as_slice()) {
                            (true, _) => "from a folder".to_string(),
                            (false, []) => "from a file".to_string(),
                            (false, e) => format!("from a file ({})", e.join(", ")),
                        };
                        out.line(format!("\timporter\t{}\t{}\t{from}", i.id, i.title));
                    }
                    for w in &m.wizards {
                        out.line(format!("\twizard\t{}\t{}", w.id, w.title));
                    }
                    for p in &m.panels {
                        let when = match refresh_of(p).as_slice() {
                            [] => String::new(),
                            w => format!("\tredrawn on {}", w.join(" and ")),
                        };
                        out.line(format!("\tpanel\t{}\t{}{when}", p.id, p.title));
                    }
                    // Its settings, with their values in the project.
                    let in_project = file.as_ref().filter(|_| trust.is_some());
                    let user = user_values(&m.id, &mut out);
                    let (values, said) = mg_plugin::settings::resolve(m, &user, in_project);
                    said.into_iter().for_each(|s| out.note(format!("warning: {s}")));
                    let mut settings = Vec::new();
                    for d in &m.settings {
                        let v = values.values.get(&d.id).unwrap_or(&d.default);
                        out.line(format!(
                            "\tsetting\t{}\t{}\t{}\t{v}",
                            d.id,
                            d.kind.name(),
                            d.scope.name()
                        ));
                        settings.push(setting_json(d, v));
                    }
                    let project = trust.as_ref().map(
                        |t| json!({ "trust": t.name(), "runs": t.runs(), "digest": p.digest() }),
                    );
                    all.push(json!({
                        "id": m.id, "name": m.name, "version": m.version, "api": m.api,
                        "license": m.license, "description": m.description,
                        "authors": m.authors, "folder": p.dir.display().to_string(),
                        "commands": m.commands.iter().map(|c| json!({
                            "id": c.id, "title": c.title, "hint": c.hint, "key": c.key,
                            "for": c.targets.iter().map(|t| t.name()).collect::<Vec<_>>(),
                            "menu": c.menu,
                        })).collect::<Vec<_>>(),
                        "checks": m.checks.iter().map(|c| json!({
                            "id": c.id, "title": c.title,
                            "severity": severity(c.severity),
                        })).collect::<Vec<_>>(),
                        "events": m.events.iter().map(|e| json!({
                            "id": e.id, "on": e.on.name(),
                            "types": e.types.iter().filter_map(|t| t.extension()).collect::<Vec<_>>(),
                            "for": e.targets.iter().map(|t| t.name()).collect::<Vec<_>>(),
                            "says": e.said(),
                        })).collect::<Vec<_>>(),
                        "settings": settings,
                        "exporters": m.exporters.iter().map(|e| json!({
                            "id": e.id, "title": e.title, "hint": e.hint,
                            "to": if e.folder { "folder" } else { "file" },
                            "extension": e.extension, "for": names(&e.targets),
                        })).collect::<Vec<_>>(),
                        "importers": m.importers.iter().map(|i| json!({
                            "id": i.id, "title": i.title, "hint": i.hint,
                            "from": if i.folder { "folder" } else { "file" },
                            "extensions": i.extensions,
                        })).collect::<Vec<_>>(),
                        "wizards": m.wizards.iter().map(|w| json!({
                            "id": w.id, "title": w.title, "hint": w.hint,
                        })).collect::<Vec<_>>(),
                        "panels": m.panels.iter().map(|p| json!({
                            "id": p.id, "title": p.title, "hint": p.hint,
                            "refresh": refresh_of(p),
                        })).collect::<Vec<_>>(),
                        "project": project,
                    }));
                    if let (Some(preview), Some(serde_json::Value::Object(o))) =
                        (&m.preview, all.last_mut())
                    {
                        let kinds: Vec<_> = preview.kinds.iter().map(|k| k.name()).collect();
                        out.line(format!("\tpreview\t{}\tfor {}", preview.id, kinds.join(", ")));
                        o.insert("preview".into(), json!({ "id": preview.id, "kinds": kinds }));
                    }
                    // Only a program has these keys.
                    if let (Some(program), Some(serde_json::Value::Object(o))) =
                        (program, all.last_mut())
                    {
                        o.insert("program".into(), program);
                    }
                }
                Err(e) => out.note(format!("warning: {e}")),
            }
        }
    }
    out.json = json!({ "plugins": all });
    Ok(out)
}

/// What `mg plugin list` says of a program (API 0.17), none for a script: the file run,
/// its interpreter as found, the digest of its files and, for a folder named (not a
/// project's own), the pin that allows these files for one run.
fn program_json(p: &Plugin, project: bool) -> Option<serde_json::Value> {
    let Runtime::External { interpreter } = &p.manifest.runtime else { return None };
    let pin = pin_text(p);
    let allow_with = (!project).then(|| format!("--allow-external {pin}"));
    Some(json!({
        "file": p.manifest.entry,
        "interpreter": interpreter,
        "description": p.program_description(),
        "digest": p.code_digest(),
        "allowed": p.program_trust().map(|t| t.runs()),
        "allow_with": allow_with,
    }))
}

/// When a panel is drawn again, as its manifest's `refresh` says.
fn refresh_of(p: &mg_plugin::PanelDecl) -> Vec<&'static str> {
    [(p.on_edits, "edits"), (p.on_selection, "selection")]
        .into_iter()
        .filter_map(|(on, w)| on.then_some(w))
        .collect()
}

fn severity(s: Severity) -> &'static str {
    match s {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

/// `mg plugin check`: each plugin's manifest reads, and its code registers
/// what the manifest declares, no more and no less.
pub(crate) fn check(dirs: &[PathBuf]) -> Result<Output> {
    let mut out = Output::default();
    let mut all = Vec::new();
    for dir in dirs {
        // A file is a plugin's archive (or several plugins'): what the
        // installer checks of it, then each one's code, as it is in the
        // archive.
        if dir.is_file() {
            let checked: Vec<(String, Vec<String>)> = match archives(dir) {
                Ok(packages) => (packages.iter())
                    .map(|package| {
                        // (A program is not started to look at it.)
                        if package.manifest.is_external() {
                            return (package.manifest.id.clone(), Vec::new());
                        }
                        let host = Rc::new(CliHost::default());
                        let faults = match package.inspect(host) {
                            Ok(faults) => faults,
                            Err(e) => vec![e.to_string()],
                        };
                        (package.manifest.id.clone(), faults)
                    })
                    .collect(),
                Err(e) => vec![(dir.display().to_string(), vec![e.to_string()])],
            };
            for (name, faults) in checked {
                match faults.as_slice() {
                    [] => out.line(format!("{name}\tok")),
                    faults => faults.iter().for_each(|f| out.line(format!("{name}\t{f}"))),
                }
                out.failed |= !faults.is_empty();
                all.push(json!({ "plugin": name, "faults": faults }));
            }
            continue;
        }
        let found = plugins_in(dir);
        if found.is_empty() {
            bail!("{}: no plugin there (no plugin.cfg)", dir.display());
        }
        for found in found {
            let (name, faults) = match found {
                Ok(p) => {
                    let host = Rc::new(CliHost::default());
                    // (A program is never started to check it: its manifest read and its
                    // tests' files only.)
                    let mut faults = if p.manifest.is_external() {
                        out.note(format!(
                            "{}: an external program: its manifest and tests' files read, \
                             nothing run",
                            p.manifest.id
                        ));
                        Vec::new()
                    } else {
                        match mg_plugin::inspect(&p, host) {
                            Ok(faults) => faults,
                            Err(e) => vec![e.to_string()],
                        }
                    };
                    // (And its own tests' files, read, not run.)
                    faults.extend(mg_plugin::test_faults(&p));
                    (p.manifest.id, faults)
                }
                Err(e) => (dir.display().to_string(), vec![e.to_string()]),
            };
            match faults.as_slice() {
                [] => out.line(format!("{name}\tok")),
                faults => faults.iter().for_each(|f| out.line(format!("{name}\t{f}"))),
            }
            out.failed |= !faults.is_empty();
            all.push(json!({ "plugin": name, "faults": faults }));
        }
    }
    out.json = json!({ "plugins": all });
    Ok(out)
}

/// `mg plugin test`: a plugin's own tests (`tests/*.toml`), each on its
/// fixture module (or `module`), with the game's data where there is a
/// game. A line a test, a summary; failing if a test fails or there are
/// none.
pub(crate) fn test(
    gi: Option<&GameInstall>,
    dir: &Path,
    module: Option<&Path>,
    pins: &[String],
) -> Result<Output> {
    if dir.join("plugin.cfg").is_file() {
        let mut plugin = Plugin::load(dir).map_err(|e| anyhow!("{e}"))?;
        pin_named(std::slice::from_mut(&mut plugin), pins)?;
        programs_allowed(std::slice::from_ref(&plugin))?;
        catch_signals(plugin.manifest.is_external());
        return test_one(gi, &plugin, module);
    }
    // A folder of plugins: each one's that has tests, its lines under its
    // id; failing if one fails, or none has tests. A program of them with tests
    // that is not allowed by a pin is not run: it fails.
    let mut out = Output::default();
    let mut all = Vec::new();
    let mut loaded = Vec::new();
    let mut order = Vec::new();
    for d in mg_plugin::folders(dir) {
        match Plugin::load(&d) {
            Ok(p) => {
                order.push(Ok(loaded.len()));
                loaded.push(p);
            }
            Err(_) => order.push(Err(d)),
        }
    }
    pin_named(&mut loaded, pins)?;
    catch_signals(loaded.iter().any(|p| p.manifest.is_external()));
    for at in order {
        not_interrupted("the rest of the plugins' tests did not run")?;
        let p = match at {
            Ok(i) => &loaded[i],
            Err(d) => {
                out.note(format!("warning: {}: its plugin.cfg does not read", d.display()));
                continue;
            }
        };
        if mg_plugin::test_files(p).is_empty() {
            out.note(format!("{}: no tests", p.manifest.id));
            continue;
        }
        if let Some(why) = program_refused(p) {
            out.note(format!("{}: {why}", p.manifest.id));
            out.failed = true;
            continue;
        }
        let one = test_one(gi, p, module)?;
        for l in one.text {
            out.line(format!("{}\t{l}", p.manifest.id));
        }
        for n in one.notes {
            if !out.notes.contains(&n) {
                out.note(n);
            }
        }
        out.failed |= one.failed;
        all.push(one.json);
    }
    // (A program refused is no plugin without tests: it failed, said above.)
    if all.is_empty() && !out.failed {
        bail!("{}: no plugin there has tests (tests/*.toml)", dir.display());
    }
    out.json = json!({ "plugins": all });
    Ok(out)
}

/// `mg plugin test` of one plugin, loaded (and, a program, allowed) already.
fn test_one(gi: Option<&GameInstall>, plugin: &Plugin, module: Option<&Path>) -> Result<Output> {
    let mut out = Output::default();
    note_interpreter(plugin, &mut out);
    let notes = RefCell::new(Output::default());
    let game = |m: &Module, root: Option<&Path>| -> Result<Option<GameData>, String> {
        let mut said = notes.borrow_mut();
        // A test's own root (`root =`), with this machine's user folder
        // for the module's haks.
        if let Some(root) = root {
            if !GameInstall::is_install(root) {
                return Err("no game install there (no data/nwn_base.key): for a test with no \
                            game, its own game folder and the module alone, root = false"
                    .into());
            }
            let gi = GameInstall::new(root, gi.and_then(|g| g.user_dir.clone()), "en");
            return crate::game_data_in(&gi, m, &mut said).map(Some).map_err(|e| format!("{e:#}"));
        }
        let Some(gi) = gi else {
            // (Said once: without a game, a plugin's ctx.game is empty, but
            // for a test's own game folder.)
            if !said.notes.iter().any(|n| n.starts_with("no game install")) {
                said.note(
                    "no game install found: a test's game data is only its fixture and its own \
                     game folder (game/ beside it: 2DAs and the rest, dialog.tlk, the fixture's \
                     talk table, its haks in hak/), or the game at its root = (--root, or \
                     NWN_ROOT, for all); \
                     root = false reads none on any machine",
                );
            }
            return Ok(None);
        };
        match crate::game_data_in(gi, m, &mut said) {
            Ok(game) => Ok(Some(game)),
            Err(e) => {
                said.note(format!("warning: the game data could not be read: {e:#}"));
                Ok(None)
            }
        }
    };
    let results = mg_plugin::run_tests(plugin, module, &game);
    // (A program stopped fails the tests it was in, and starts none after.)
    not_interrupted("its program was stopped")?;
    // (Each once: a hak not found is said of each fixture read.)
    for n in notes.into_inner().notes {
        if !out.notes.contains(&n) {
            out.notes.push(n);
        }
    }
    let id = &plugin.manifest.id;
    for r in &results {
        match r.problems.as_slice() {
            [] => out.line(format!("ok\t{} › {}", r.file, r.name)),
            problems => {
                for p in problems {
                    out.line(format!("FAIL\t{} › {}: {p}", r.file, r.name));
                }
            }
        }
        // What a test is told all the same (it passed without a resource
        // it read): under its line, never a failure.
        for n in &r.notes {
            out.line(format!("note\t{} › {}: {n}", r.file, r.name));
        }
    }
    let failed = results.iter().filter(|r| !r.passed()).count();
    let passed = results.len() - failed;
    let noted = results.iter().filter(|r| r.passed() && !r.notes.is_empty()).count();
    if results.is_empty() {
        out.note(format!("mg: {id} has no tests (tests/*.toml in {})", plugin.dir.display()));
        out.failed = true;
    } else {
        let with = if noted > 0 { format!(" ({noted} with notes)") } else { String::new() };
        out.note(format!("{id}: {} tests, {passed} passed{with}, {failed} failed", results.len()));
        out.failed = failed > 0;
    }
    out.json = json!({
        "plugin": id,
        "passed": passed,
        "failed": failed,
        "noted": noted,
        "tests": results.iter().map(|r| json!({
            "file": r.file, "name": r.name, "passed": r.passed(), "problems": r.problems,
            "notes": r.notes,
        })).collect::<Vec<_>>(),
    });
    Ok(out)
}

/// `mg plugin pack`: a plugin's folder as an archive to hand around, which
/// Install Plugin from File and `mg plugin install` take. Checked first,
/// as `mg plugin check` does: an archive of a plugin that does not load is
/// not written.
pub(crate) fn pack(dir: &Path, output: Option<&Path>) -> Result<Output> {
    let plugin = Plugin::load(dir).map_err(|e| anyhow!("{e}"))?;
    // (A program is packed unrun: it is never started to check it.)
    let faults = if plugin.manifest.is_external() {
        Vec::new()
    } else {
        match mg_plugin::inspect(&plugin, Rc::new(CliHost::default())) {
            Ok(faults) => faults,
            Err(e) => vec![e.to_string()],
        }
    };
    if let Some(fault) = faults.first() {
        bail!("{}: {fault}", plugin.manifest.id);
    }
    let bytes = mg_plugin::pack(&plugin).map_err(|e| anyhow!("{e}"))?;
    let m = &plugin.manifest;
    let path = match output {
        Some(path) => path.to_path_buf(),
        None => PathBuf::from(format!("{}-{}.zip", m.id, m.version)),
    };
    crate::write_bytes_whole(&path, &bytes)?;
    let package = mg_plugin::Package::read(&bytes).map_err(|e| anyhow!("{e}"))?;
    let files: Vec<&str> = package.files().collect();
    let mut out = Output::new(json!({
        "id": m.id, "version": m.version, "file": path.display().to_string(),
        "bytes": bytes.len(), "files": files,
    }));
    out.line(format!("{}\t{} {}\t{} files", path.display(), m.name, m.version, files.len()));
    Ok(out)
}

/// The plugins of an archive of one or several, as the installer reads
/// them.
fn archives(file: &Path) -> Result<Vec<mg_plugin::Package>> {
    mg_plugin::Package::open_all(file).map_err(|e| anyhow!("{e}"))
}

/// `mg plugin remove`: a plugin installed from an archive taken out of a
/// folder of plugins, by its id. One put there by hand is left alone.
pub(crate) fn remove(id: &str, plugins: &Path) -> Result<Output> {
    let found = mg_plugin::discover(plugins)
        .into_iter()
        .flatten()
        .find(|p| p.manifest.id == id)
        .map(|p| (p.dir, p.manifest.version))
        // (One whose manifest does not read is still where it was put.)
        .or_else(|| Some((plugins.join(id), String::new())).filter(|(dir, _)| dir.is_dir()));
    let Some((dir, version)) = found else {
        bail!("{}: no plugin {id} there", plugins.display());
    };
    mg_plugin::remove(&dir).map_err(|e| anyhow!("{e}"))?;
    let mut out = Output::new(json!({
        "id": id, "version": version, "folder": dir.display().to_string(),
    }));
    out.line(format!("{id}\t{version}\tremoved from {}", plugins.display()));
    Ok(out)
}

/// `mg plugin install`: a plugin's archive unpacked into a plugins folder
/// (as Install Plugin from File does: checked, none of it run), in a
/// folder named by its id; each plugin of an archive of several, all of
/// them or (one installed already without `--replace`, one in the way)
/// none. The JSON of several is `{ "plugins": [...] }`, one's as one.
pub(crate) fn install(file: &Path, plugins: &Path, replace: bool) -> Result<Output> {
    let packages = archives(file).map_err(|e| anyhow!("{}: {e}", file.display()))?;
    // (All of them checked before any is installed.)
    let mut replaced = Vec::new();
    for package in &packages {
        replaced.push(match package.existing(plugins) {
            mg_plugin::Existing::Installed { version } if !replace => bail!(
                "{} {version} is installed already (--replace installs over it)",
                package.manifest.name
            ),
            mg_plugin::Existing::Installed { version } => Some(version),
            mg_plugin::Existing::Foreign { dir } => bail!(
                "{} is in the plugins folder already, as {}, and was not installed from a \
                 file: remove that folder first",
                package.manifest.name,
                dir.display()
            ),
            mg_plugin::Existing::Nothing => None,
        });
    }
    let mut lines = Vec::new();
    let mut each = Vec::new();
    for (package, replaced) in packages.iter().zip(replaced) {
        let plugin = package.install(plugins, replace).map_err(|e| anyhow!("{e}"))?;
        let m = &plugin.manifest;
        each.push(json!({
            "id": m.id, "version": m.version, "folder": plugin.dir.display().to_string(),
            "replaced": replaced,
        }));
        lines.push(format!("{}\t{} {}\t{}", m.id, m.name, m.version, plugin.dir.display()));
    }
    let json = match each.len() {
        1 => each.remove(0),
        _ => json!({ "plugins": each }),
    };
    let mut out = Output::new(json);
    for line in lines {
        out.line(line);
    }
    Ok(out)
}

/// `mg plugin run`: a plugin's command on a module, its edits applied as
/// one command and saved (or, with `dry_run`, printed).
/// What of a plugin to run: a command, or (`changed`) what it does by
/// itself on an event, with the resources a save changed (none named:
/// all of the module's).
pub(crate) struct What<'a> {
    pub id: &'a str,
    /// What is run: a command (or with `changed`, an event), an importer
    /// on its source, or a wizard.
    pub kind: Kind<'a>,
    pub changed: Option<Vec<mg_resman::ResKey>>,
    /// What a command is run on (`--select`), and what is open
    /// (`--open`).
    pub selection: mg_plugin::Selection,
    /// Its settings for the run (`--setting ID=VALUE`).
    pub settings: &'a [String],
    /// For a resource saving or saved: the module as it was (`--was`).
    pub was: Option<&'a Path>,
    /// What made the objects or resources (`--by`).
    pub by: Option<&'a str>,
    /// The external programs allowed for this run (`--allow-external`).
    pub pins: &'a [String],
}

/// The settings of a plugin for a run on a module: what the module's
/// project's files and the user's saved plugin settings hold, over the
/// defaults, with `given` (`ID=VALUE`) over them; what is wrong with
/// those kept, as notes.
fn settings_for(
    plugin: &Plugin,
    m: &Module,
    given: &[String],
    out: &mut Output,
) -> Result<mg_plugin::Settings> {
    let project = project_of(m).map(|_| &m.project_file);
    let user = user_values(&plugin.manifest.id, out);
    let (mut s, said) = mg_plugin::settings::resolve(&plugin.manifest, &user, project);
    said.into_iter().for_each(|w| out.note(format!("warning: {w}")));
    for g in given {
        let (id, value) =
            g.split_once('=').with_context(|| format!("--setting {g:?}: give it as ID=VALUE"))?;
        let id = id.trim();
        let Some(d) = plugin.setting(id) else {
            let ids: Vec<&str> = plugin.manifest.settings.iter().map(|d| d.id.as_str()).collect();
            bail!(
                "--setting {id}: {} has no such setting ({})",
                plugin.manifest.id,
                ids.join(", ")
            );
        };
        let v =
            mg_plugin::settings::parse_for(d, value).map_err(|e| anyhow!("--setting {id}: {e}"))?;
        s.values.insert(id.to_string(), v);
    }
    Ok(s)
}

/// A plugin's values of scope `user`, as Moonglow keeps them (the file the
/// window shares, `plugin-settings.json` in its data folder); one that
/// can't be read is said, and the defaults taken.
fn user_values(plugin: &str, out: &mut Output) -> BTreeMap<String, mg_plugin::SettingValue> {
    let Some(path) = mg_plugin::settings::user_path() else { return BTreeMap::new() };
    match mg_plugin::settings::read_user(&path) {
        Ok(all) => mg_plugin::settings::user_values(&all, plugin),
        Err(e) => {
            out.note(format!("warning: {e}: the plugins' own settings have their defaults"));
            BTreeMap::new()
        }
    }
}

/// The root of a module's project: none for a module kept in one file.
fn project_of(m: &Module) -> Option<&Path> {
    m.location.as_ref().and_then(mg_module::project_file::ProjectFile::root_of)
}

/// Keeps what a plugin set (`ctx.settings:set`) in the project's files,
/// as the window does, and one of scope "user" where Moonglow keeps those
/// (the file the window shares). With `dry_run`, says what it would keep.
fn keep_settings(
    plugin: &Plugin,
    m: &Module,
    set: &[mg_plugin::SettingWrite],
    dry_run: bool,
    out: &mut Output,
) -> Result<Vec<serde_json::Value>> {
    let mut kept = Vec::new();
    // (The last value of each, in the order they were first set.)
    let mut last: Vec<(&str, Option<&mg_plugin::SettingValue>)> = Vec::new();
    for (id, v) in set {
        match last.iter_mut().find(|(i, _)| *i == id.as_str()) {
            Some(slot) => slot.1 = v.as_ref(),
            None => last.push((id, v.as_ref())),
        }
    }
    for (id, v) in last {
        let Some(d) = plugin.setting(id) else { continue };
        let shown = v.map_or_else(|| format!("its default ({})", d.default), |v| v.to_string());
        let place = mg_plugin::settings::scope_words(d.scope);
        let done = match (d.scope.in_project(), project_of(m), dry_run) {
            (false, _, true) => {
                out.note(format!("would set {id} to {shown} ({place})"));
                false
            }
            (false, _, false) => {
                let Some(path) = mg_plugin::settings::user_path() else {
                    bail!("{id}: there is no data folder to keep it in");
                };
                mg_plugin::settings::keep_user(&path, &plugin.manifest.id, id, v)
                    .map_err(|e| anyhow!("{id}: {e}"))?;
                out.note(format!("{}: {id} set to {shown} ({place})", plugin.manifest.name));
                true
            }
            (true, None, _) => bail!("{id}: no project to keep it in"),
            (true, Some(_), true) => {
                out.note(format!("would set {id} to {shown} ({place})"));
                false
            }
            (true, Some(root), false) => {
                mg_plugin::settings::keep_in_project(root, &plugin.manifest.id, d, v)
                    .map_err(|e| anyhow!("{id}: {e}"))?;
                out.note(format!("{}: {id} set to {shown} ({place})", plugin.manifest.name));
                true
            }
        };
        kept.push(json!({
            "id": id, "scope": d.scope.name(),
            "value": v.map(mg_plugin::settings::to_json), "kept": done,
        }));
    }
    Ok(kept)
}

pub(crate) fn run(
    gi: Option<&GameInstall>,
    module: &Path,
    dir: &Path,
    what: &What<'_>,
    host: CliHost,
    hak_dir: Option<&Path>,
    dry_run: bool,
) -> Result<Output> {
    let mut plugin = Plugin::load(dir).map_err(|e| anyhow!("{e}"))?;
    // (A program runs only as `--allow-external` allows these files, before anything
    // is opened or read for it.)
    pin_named(std::slice::from_mut(&mut plugin), what.pins)?;
    programs_allowed(std::slice::from_ref(&plugin))?;
    catch_signals(plugin.manifest.is_external());
    let m = crate::open_module(module)?;
    let mut notes = Output::default();
    note_interpreter(&plugin, &mut notes);
    let (game, nwsync) = game_for(gi, &m, &mut notes);
    // (The edits are shown in the module's own letters, as the plugin
    // wrote them.)
    let codepage = game.as_ref().map_or(mg_core::Codepage::WINDOWS_1252, |g| g.text_codepage());
    let host = Rc::new(host);
    if !what.changed.is_some() && !matches!(what.kind, Kind::Command) {
        let kind = if matches!(what.kind, Kind::Wizard) { "wizard" } else { "importer" };
        if !plugin.manifest.ids(kind).contains(&what.id) {
            bail!(
                "{} has no {kind} {:?} (it has: {})",
                plugin.manifest.id,
                what.id,
                plugin.manifest.ids(kind).join(", ")
            );
        }
    }
    named_there(&m, game.as_deref(), &what.selection)?;
    let command = plugin.manifest.commands.iter().find(|c| c.id == what.id);
    if let (Some(decl), false, Kind::Command) = (command, what.changed.is_some(), what.kind) {
        // (A command run on what it is not for: as the window would not
        // offer it. It is still run: it may say so itself.)
        let unfit: Vec<String> = (what.selection.selected.iter())
            .filter(|s| !s.fits(&decl.targets))
            .map(|s| s.place().0.to_string())
            .collect();
        if !decl.targets.is_empty() && !unfit.is_empty() {
            notes.note(format!(
                "warning: {} is not for {} (it is for {})",
                decl.id,
                unfit.join(", "),
                decl.targets.iter().map(|t| t.name()).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    let settings = settings_for(&plugin, &m, what.settings, &mut notes)?;
    let input = Input {
        selection: what.selection.clone(),
        budget: plugin.manifest.is_external().then_some(mg_plugin::external::BATCH_BUDGET),
        settings: Some(settings),
        haks: haks_for(gi, &m, &nwsync),
        nwsync,
        ..Input::new(m.clone(), game)
    };
    let outcome = match &what.changed {
        None => match what.kind {
            Kind::Command => mg_plugin::run_command(&plugin, what.id, input, host.clone()),
            Kind::Import(from) => {
                mg_plugin::run_import(&plugin, what.id, from, input, host.clone())
            }
            Kind::Wizard => mg_plugin::run_wizard(&plugin, what.id, input, host.clone()),
        },
        Some(_) => {
            let event = event_for(&plugin, what.id, &m, what)?;
            // (What is selected names the objects, not ctx.selection; one
            // that runs at once has its time budget, as in the window.)
            let budget = event.kind.at_once().then_some(mg_plugin::EVENT_BUDGET).or(input.budget);
            let input = Input { selection: Default::default(), budget, ..input };
            mg_plugin::run_event(&plugin, what.id, &event, input, host.clone())
        }
    };
    // (A program stopped by a signal changes nothing, though it answered first.)
    not_interrupted("its program was stopped and nothing was changed")?;
    let outcome = match outcome {
        Ok(o) => o,
        Err(e) => {
            // What it logged before it failed belongs with the failure.
            let log: Vec<String> =
                host.log.borrow().iter().map(|(_, text)| format!("\n  {text}")).collect();
            let refusals: String =
                e.refusals().map(|s| format!("\n  refused: {}: {}", s.resource, s.text)).collect();
            bail!("{e}{refusals}{}", log.concat());
        }
    };
    host.answered()?;
    // What a resource saving's handler said: a refusal fails, as the save
    // would.
    let said: Vec<serde_json::Value> = (outcome.said.iter())
        .map(|s| {
            let fix = s.fix.as_ref().map(|f| f.label.clone());
            let word = if s.refused { "refused" } else { "warning" };
            let shown = fix.as_ref().map(|f| format!(" (fix: {f})")).unwrap_or_default();
            notes.note(format!("{word}: {}: {}{shown}", s.resource, s.text));
            json!({ "resource": s.resource.to_string(), "text": s.text, "refused": s.refused, "fix": fix })
        })
        .collect();
    let refused = outcome.said.iter().filter(|s| s.refused).count();
    // Its haks first: the module's edits may name them. Each is kept as it
    // was, and taken back if the edits then fail.
    let hak_dir = hak_dir
        .map(Path::to_path_buf)
        .or_else(|| gi.and_then(mg_resman::GameInstall::user_hak_dir));
    let mut written = Vec::new();
    let take_back = |written: &mut Vec<mg_plugin::HakWritten>, why: anyhow::Error| {
        let mut said = vec![why.to_string()];
        for mut done in written.drain(..).rev() {
            match done.undo() {
                Ok(()) if done.was_there() => {
                    said.push(format!("{} is as it was", done.path.display()))
                }
                Ok(()) => said.push(format!("{} was not made", done.path.display())),
                Err(e) => said.push(e),
            }
        }
        anyhow!("{}", said.join("\n  "))
    };
    for hak in &outcome.haks {
        let Some(dir) = &hak_dir else {
            let why = anyhow!(
                "the plugin writes the hak {}: say where haks go (--hak-dir DIR)",
                hak.name
            );
            return Err(take_back(&mut written, why));
        };
        let file = dir.join(format!("{}.hak", hak.name));
        if dry_run {
            notes.note(format!("would put {} resources into {}", hak.files.len(), file.display()));
            continue;
        }
        match hak.write_kept(dir) {
            Ok(done) => {
                let (added, replaced) = (done.added, done.replaced);
                notes.note(format!(
                    "{}: {added} resources added, {replaced} replaced",
                    file.display()
                ));
                written.push(done);
            }
            Err(e) => return Err(take_back(&mut written, anyhow!("{e}"))),
        }
    }
    for folder in &outcome.folders {
        if dry_run {
            let n = folder.files.len();
            notes.note(format!("would write {n} files into {}", folder.dir.display()));
            continue;
        }
        let (new, replaced) = match folder.write() {
            Ok(done) => done,
            Err(e) => {
                return Err(take_back(&mut written, anyhow!("{}: {e}", folder.dir.display())));
            }
        };
        notes.note(format!("{}: {new} files written, {replaced} replaced", folder.dir.display()));
    }
    let cmd = Command::new(outcome.label, outcome.edits);
    let module = m.clone();
    // (Its save asks the project's own plugins, as `mg set`'s does.)
    let guard = save_guard(gi, &m, &[], &[], &mut notes)?;
    let ran = super::edits::run(
        Workspace::new(m),
        cmd,
        dry_run,
        None,
        dry_run,
        codepage,
        guard.as_ref(),
        gi,
    );
    let mut out = match ran {
        Ok(out) => out,
        Err(e) => return Err(take_back(&mut written, e)),
    };
    // The claims table's cells it set (`ctx.project:set_claim`), once its
    // edits are in: each rewrites its row in the project's table.
    let claims_path = module.project_file.claims_path();
    for c in &outcome.claims {
        let value = c.value.as_deref().unwrap_or("****");
        let Some(path) = &claims_path else {
            bail!("the plugin sets {} of {}: the project names no claims table", c.column, c.area);
        };
        if dry_run {
            notes.note(format!(
                "would set {} of {} to {value} in {}",
                c.column,
                c.area,
                path.display()
            ));
            continue;
        }
        c.write(path).map_err(|e| anyhow!("{}: {e}", path.display()))?;
        notes.note(format!("{}: {} of {} set to {value}", path.display(), c.column, c.area));
    }
    let kept = keep_settings(&plugin, &module, &outcome.settings, dry_run, &mut notes)?;
    if let serde_json::Value::Object(o) = &mut out.json {
        if !kept.is_empty() {
            o.insert("settings".into(), kept.into());
        }
        if !said.is_empty() {
            o.insert("said".into(), said.into());
        }
    }
    if refused > 0 {
        out.note(format!("the save would be refused: {refused} refusal(s)"));
        out.failed = true;
    }
    out.notes.splice(0..0, notes.notes);
    host.finish(&mut out);
    Ok(out)
}

/// What a job is run on, held to the module: each is the module's (a
/// blueprint may be the game's; a layer's copy, that layer's).
fn named_there(
    m: &Module,
    game: Option<&GameData>,
    selection: &mg_plugin::Selection,
) -> Result<()> {
    for s in selection.selected.iter().chain(&selection.open) {
        let (key, _) = s.place();
        if let Some(layer) = s.layer() {
            // (A layer's copy: that layer of the game's load order has it.)
            let rm = game.map(|g| &g.resman);
            let at = rm.and_then(|rm| rm.layers().iter().position(|l| l.label == layer));
            if !at.is_some_and(|i| rm.is_some_and(|rm| rm.get_in(i, &key).is_ok())) {
                bail!("{layer} has no {key} (`mg which {key}` lists the layers that have it)");
            }
            continue;
        }
        let game_has = game.is_some_and(|g| g.resman.get(&key).is_ok());
        if !m.contains(&key) && !(matches!(s, mg_plugin::Selected::Blueprint(_)) && game_has) {
            bail!("{key} is not in the module");
        }
    }
    Ok(())
}

/// What `mg plugin run` runs, besides an event: a command, an importer
/// (API 0.6) on what it reads, or a wizard (API 0.6).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind<'a> {
    Command,
    Import(&'a Path),
    Wizard,
}

/// What `mg plugin export`, `import` and `wizard` take beside the module,
/// the plugin and the id, as `mg plugin run` has them.
#[derive(Debug, Clone, Default, clap::Args)]
pub(crate) struct JobArgs {
    /// What it is run on, as if selected in the window (`ctx.selection`),
    /// as often as needed: a blueprint or an area (`guard.utc`,
    /// `tavern.are`), or an object placed in an area as its GIT and its
    /// place there (`tavern.git/Placeable List[3]`).
    #[arg(long, value_name = "NAME[/PATH]")]
    pub select: Vec<String>,
    /// What is open in front, as in the window (`ctx.open`).
    #[arg(long, value_name = "NAME[/PATH]")]
    pub open: Option<String>,
    /// A form's (or a wizard's page's) field, `ID=VALUE`, over --answers
    /// (the others take their defaults).
    #[arg(long)]
    pub answer: Vec<String>,
    /// A JSON file of the fields' values by id (`{ "name": "Smithy",
    /// "markup": 140 }`), for every form and page the plugin asks.
    #[arg(long, value_name = "FILE")]
    pub answers: Option<PathBuf>,
    /// A file or folder for the plugin where it asks for one, in the
    /// order it asks.
    #[arg(long)]
    pub file: Vec<PathBuf>,
    /// Where the haks it writes go (else the user folder's `hak`).
    #[arg(long)]
    pub hak_dir: Option<PathBuf>,
    /// Answer yes where the plugin asks to confirm, or to write a hak
    /// (else: no).
    #[arg(long)]
    pub yes: bool,
    /// A setting of the plugin for this run, `ID=VALUE` (repeatable).
    #[arg(long, value_name = "ID=VALUE")]
    pub setting: Vec<String>,
    /// Say what it would do; change and write nothing.
    #[arg(long)]
    pub dry_run: bool,
    #[command(flatten)]
    pub pins: Pins,
}

/// What `--select` and `--open` name, as the plugin's selection.
pub(crate) fn selection_of(
    select: &[String],
    open: Option<&String>,
) -> Result<mg_plugin::Selection> {
    let selected = |n: &String| mg_plugin::Selected::parse(n).map_err(|e| anyhow!("--select {e}"));
    // (A layer's copy is only ever open, as the window has it.)
    let chosen = |n: &String| match selected(n)? {
        mg_plugin::Selected::Copy { .. } => {
            bail!("--select {n}: a layer's copy is only --open")
        }
        s => Ok(s),
    };
    Ok(mg_plugin::Selection {
        selected: select.iter().map(chosen).collect::<Result<_>>()?,
        open: open.map(selected).transpose()?,
        together: Vec::new(),
    })
}

impl JobArgs {
    pub(crate) fn host(&self) -> Result<CliHost> {
        CliHost::new(&self.answer, self.answers.as_deref(), &self.file, self.yes)
    }

    pub(crate) fn selection(&self) -> Result<mg_plugin::Selection> {
        selection_of(&self.select, self.open.as_ref())
    }

    /// What it runs as `mg plugin run` takes it: an importer's or a
    /// wizard's id.
    pub(crate) fn what<'a>(&'a self, id: &'a str, kind: Kind<'a>) -> Result<What<'a>> {
        Ok(What {
            id,
            kind,
            changed: None,
            selection: self.selection()?,
            settings: &self.setting,
            was: None,
            by: None,
            pins: &self.pins.allow_external,
        })
    }
}

/// `mg plugin export`: a plugin's exporter run on a module, writing the
/// file, or into the folder, `to` (made if it isn't there). The module is
/// not changed.
pub(crate) fn export(
    gi: Option<&GameInstall>,
    module: &Path,
    dir: &Path,
    id: &str,
    to: &Path,
    job: &JobArgs,
) -> Result<Output> {
    let mut plugin = Plugin::load(dir).map_err(|e| anyhow!("{e}"))?;
    pin_named(std::slice::from_mut(&mut plugin), &job.pins.allow_external)?;
    programs_allowed(std::slice::from_ref(&plugin))?;
    catch_signals(plugin.manifest.is_external());
    let Some(decl) = plugin.manifest.exporters.iter().find(|c| c.id == id) else {
        bail!(
            "{} has no exporter {id:?} (it has: {})",
            plugin.manifest.id,
            plugin.manifest.ids("exporter").join(", ")
        );
    };
    let m = crate::open_module(module)?;
    let mut notes = Output::default();
    note_interpreter(&plugin, &mut notes);
    let (game, nwsync) = game_for(gi, &m, &mut notes);
    let host = Rc::new(job.host()?);
    let selection = job.selection()?;
    named_there(&m, game.as_deref(), &selection)?;
    if !decl.targets.is_empty() {
        let fit = !selection.selected.is_empty()
            && selection.selected.iter().all(|s| s.fits(&decl.targets));
        if !fit {
            notes.note(format!(
                "warning: {id} exports what is selected, of {} (--select): the window offers it \
                 only then",
                decl.targets.iter().map(|t| t.name()).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    let settings = settings_for(&plugin, &m, &job.setting, &mut notes)?;
    let haks = haks_for(gi, &m, &nwsync);
    let input =
        Input { selection, settings: Some(settings), nwsync, haks, ..Input::new(m.clone(), game) };
    if decl.folder && !job.dry_run {
        std::fs::create_dir_all(to).with_context(|| format!("{}", to.display()))?;
    }
    let outcome = mg_plugin::run_export(&plugin, id, to, input, host.clone());
    not_interrupted("its program was stopped and nothing was written")?;
    let outcome = match outcome {
        Ok(o) => o,
        Err(e) => {
            let log: Vec<String> =
                host.log.borrow().iter().map(|(_, text)| format!("\n  {text}")).collect();
            bail!("{e}{}", log.concat());
        }
    };
    host.answered()?;
    let mut files = Vec::new();
    for folder in &outcome.folders {
        let names: Vec<&str> = folder.files.iter().map(|(n, _)| n.as_str()).collect();
        if job.dry_run {
            notes.note(format!("would write {} into {}", names.join(", "), folder.dir.display()));
        } else {
            let (new, replaced) =
                folder.write().map_err(|e| anyhow!("{}: {e}", folder.dir.display()))?;
            notes.note(format!(
                "{}: {new} files written, {replaced} replaced",
                folder.dir.display()
            ));
        }
        files.extend(names.into_iter().map(|n| folder.dir.join(n).display().to_string()));
    }
    if files.is_empty() {
        notes.note(format!("{}: {} wrote nothing", plugin.manifest.name, decl.title));
    }
    let kept = keep_settings(&plugin, &m, &outcome.settings, job.dry_run, &mut notes)?;
    let mut out = Output::new(json!({
        "exporter": id,
        "to": to.display().to_string(),
        "files": files,
        "dry_run": job.dry_run,
    }));
    if let serde_json::Value::Object(o) = &mut out.json
        && !kept.is_empty()
    {
        o.insert("settings".into(), kept.into());
    }
    for f in &files {
        out.line(f.clone());
    }
    out.notes.splice(0..0, notes.notes);
    host.finish(&mut out);
    Ok(out)
}

/// The plugins whose checks `mg verify` runs: those named, and the
/// project's own (those allowed, or with `project` all of them).
pub(crate) struct Chosen<'a> {
    pub dirs: &'a [PathBuf],
    /// Every script of the project runs (`--allow-project-plugins`), but no program.
    pub project: bool,
    /// The programs among `dirs` allowed for this run (`--allow-external`).
    pub pins: &'a [String],
}

/// What the builder answered for one of the project's plugins. A script's is read from
/// the answers about scripts. A program's (API 0.17) only from its own answer, kept
/// apart for that program, its files, its interpreter and this project (never a yes
/// to scripts, to the same files elsewhere or to every plugin); one that can't be
/// read allows nothing, and is said.
fn project_trust(
    answers: &mg_plugin::project::Answers,
    root: &Path,
    p: &mut Plugin,
    out: &mut Output,
) -> Trust {
    if !p.manifest.is_external() {
        return answers.trust(root, p);
    }
    let read = match mg_plugin::external::answers_path() {
        Some(path) => p.read_program_answer(&path, Some(root)),
        None => Err("Moonglow's data folder is not known".to_string()),
    };
    if let Err(e) = read {
        out.note(format!(
            "warning: {}: {e}: this external program is not allowed until its answer reads",
            p.manifest.id
        ));
    }
    p.program_trust().cloned().unwrap_or(Trust::Unasked)
}

enum ProjectJobs {
    Verify { all_scripts: bool },
    Save,
}

fn handles_save(p: &Plugin) -> bool {
    use mg_plugin::EventKind as K;
    p.manifest.events.iter().any(|e| matches!(e.on, K::ResourceSaving | K::ResourceSaved))
}

/// Verify explains all skipped plugins. A save reports only a program
/// guard whose approval changed or could not be checked.
fn project_plugins(
    m: &Module,
    jobs: ProjectJobs,
    named: &[Plugin],
    out: &mut Output,
) -> Vec<Plugin> {
    let Some(root) = project_of(m) else { return Vec::new() };
    let file = &m.project_file;
    let saving = matches!(jobs, ProjectJobs::Save);
    let mut quiet = Output::default();
    let answers = answers(if saving { &mut quiet } else { out });
    let mut run = Vec::new();
    for f in mg_plugin::project::discover(root, file) {
        let mut p = match f.plugin {
            Ok(p) => p,
            Err(e) => {
                if !saving {
                    out.note(format!("warning: the project's plugin {}: {e}", f.dir.display()));
                }
                continue;
            }
        };
        if saving && !handles_save(&p) {
            continue;
        }
        let id = p.manifest.id.clone();
        if named.iter().any(|n| n.manifest.id == id) {
            if !saving {
                out.note(format!("{id}: the one --plugins names runs, not the project's"));
            }
            continue;
        }
        let program = p.manifest.is_external();
        let t = project_trust(&answers, root, &mut p, out);
        if t.runs() || (!program && matches!(jobs, ProjectJobs::Verify { all_scripts: true })) {
            run.push(p);
            continue;
        }
        if saving && !(program && matches!(t, Trust::Changed { .. })) {
            continue;
        }
        let why = match t {
            Trust::Denied => "you said no to it".to_string(),
            Trust::Changed { was } => format!("it changed since you allowed it (version {was})"),
            _ => "you have not allowed it".to_string(),
        };
        let how = if program {
            format!(
                "it is an external program, which runs with your rights, so it is allowed by \
                 itself: `mg plugin allow PROJECT {id} --external`; --allow-project-plugins \
                 never allows one"
            )
        } else {
            "Moonglow asks when the project is opened, and `mg plugin allow` answers; \
             --allow-project-plugins runs every one, in a build pipeline"
                .to_string()
        };
        out.note(format!(
            "the project's plugin {id} {} did not run: {why} ({how})",
            p.manifest.version
        ));
    }
    run
}

fn load_plugins_from_dirs(dirs: &[PathBuf]) -> Result<Vec<Plugin>> {
    let mut plugins = Vec::new();
    for dir in dirs {
        let found = plugins_in(dir);
        if found.is_empty() {
            bail!("{}: no plugin there (no plugin.cfg)", dir.display());
        }
        for plugin in found {
            plugins.push(plugin.map_err(|e| anyhow!("{e}"))?);
        }
    }
    Ok(plugins)
}

/// The findings of every check of the plugins chosen, for `mg verify`,
/// each with its fix if the check gave it one (a check `--skip` names
/// isn't run). A check that fails is itself a finding, an error.
pub(crate) fn findings(
    gi: &GameInstall,
    m: &Module,
    chosen: &Chosen<'_>,
    skip: &mg_module::doctor::Skip,
    out: &mut Output,
    declared: &mut Vec<String>,
) -> Result<Vec<mg_plugin::Found>> {
    let mut all = Vec::new();
    let mut plugins = load_named(chosen.dirs, chosen.pins, out)?;
    let theirs =
        project_plugins(m, ProjectJobs::Verify { all_scripts: chosen.project }, &plugins, out);
    plugins.extend(theirs);
    // (The checks they declare, by the ids findings carry: what `--fix`
    // may name.)
    for p in &plugins {
        declared.extend(p.manifest.checks.iter().map(|c| p.check_id(&c.id)));
    }
    if plugins.is_empty() {
        return Ok(all);
    }
    catch_signals(plugins.iter().any(|p| p.manifest.is_external()));
    let (game, nwsync) = game_for(Some(gi), m, &mut Output::default());
    let haks = haks_for(Some(gi), m, &nwsync);
    {
        for plugin in plugins {
            let settings = settings_for(&plugin, m, &[], out)?;
            for check in &plugin.manifest.checks {
                if skip.plugin_check(&plugin.check_id(&check.id)) {
                    continue;
                }
                let host = Rc::new(CliHost::default());
                let input = Input {
                    budget: plugin
                        .manifest
                        .is_external()
                        .then_some(mg_plugin::external::BATCH_BUDGET),
                    settings: Some(settings.clone()),
                    nwsync: nwsync.clone(),
                    haks: haks.clone(),
                    ..Input::new(m.clone(), game.clone())
                };
                let ran = mg_plugin::run_check(&plugin, &check.id, input, host.clone());
                // (Not a finding of the check: the verify ends, which fixes nothing.)
                not_interrupted("a program was stopped and the checks ended")?;
                match ran {
                    Ok(found) => all.extend(found),
                    Err(e) => all.push(plugin.check_failed(&check.id, &e).into()),
                }
                for (_, text) in host.log.borrow().iter() {
                    out.note(format!("{}: {text}", plugin.manifest.name));
                }
            }
        }
    }
    Ok(all)
}

/// The plugins whose save events `mg set` and `mg apply` run (those
/// `--plugins` names, and the project's as the builder allowed them, with
/// a `resource-saving` or `resource-saved` handler), and the game's data
/// they read.
pub(crate) struct SaveGuard {
    plugins: Vec<(Plugin, mg_plugin::Settings)>,
    game: Option<Arc<GameData>>,
    nwsync: NwSyncState,
    /// Where the haks are looked for (`ctx.module:haks()`), of the module
    /// as edited: an edit of its hak list is what the handlers see.
    install: Option<GameInstall>,
    /// A warning stops the save too (`--strict`).
    strict: bool,
}

/// The plugins that look at what `mg set` or `mg apply` saves, if any
/// has a handler for it.
pub(crate) fn save_guard(
    gi: Option<&GameInstall>,
    m: &Module,
    dirs: &[PathBuf],
    pins: &[String],
    out: &mut Output,
) -> Result<Option<SaveGuard>> {
    let mut plugins = load_named(dirs, pins, out)?;
    let theirs = project_plugins(m, ProjectJobs::Save, &plugins, out);
    plugins.retain(handles_save);
    plugins.extend(theirs);
    if plugins.is_empty() {
        return Ok(None);
    }
    catch_signals(plugins.iter().any(|p| p.manifest.is_external()));
    let mut with = Vec::new();
    for p in plugins {
        let settings = settings_for(&p, m, &[], out)?;
        with.push((p, settings));
    }
    let (game, nwsync) = game_for(gi, m, &mut Output::default());
    let install = gi.cloned();
    Ok(Some(SaveGuard { plugins: with, game, nwsync, install, strict: false }))
}

impl SaveGuard {
    /// With `on`, a plugin's warning of the save stops it, as a refusal
    /// does (`--strict`).
    pub(crate) fn strict(mut self, on: bool) -> SaveGuard {
        self.strict = on;
        self
    }

    /// Runs the handlers of `kind` on what the save writes (`now` against
    /// `was`): what they said, as JSON, and as notes; a plugin that fails
    /// is a warning.
    fn run(
        &self,
        kind: mg_plugin::EventKind,
        was: &Module,
        now: &Module,
        out: &mut Output,
    ) -> Vec<(String, mg_plugin::Said)> {
        let gone: Vec<mg_resman::ResKey> = was.keys().copied().collect();
        let event = mg_plugin::Event::saving(kind, now, |k| was.get(k), gone);
        let mut said = Vec::new();
        if event.resources.is_empty() {
            return said;
        }
        let haks = haks_for(self.install.as_ref(), now, &self.nwsync);
        for (plugin, settings) in &self.plugins {
            let name = &plugin.manifest.name;
            for e in plugin.manifest.events.iter().filter(|e| e.on == kind) {
                let host = Rc::new(CliHost::default());
                let input = Input {
                    settings: Some(settings.clone()),
                    budget: kind.at_once().then_some(mg_plugin::EVENT_BUDGET).or_else(|| {
                        plugin.manifest.is_external().then_some(mg_plugin::external::BATCH_BUDGET)
                    }),
                    nwsync: self.nwsync.clone(),
                    haks: haks.clone(),
                    ..Input::new(now.clone(), self.game.clone())
                };
                let ran = mg_plugin::run_event(plugin, &e.id, &event, input, host.clone());
                // (The save then does not go on: `before` ends it, `after` has nothing more.)
                if interrupted() {
                    return said;
                }
                match ran {
                    Ok(o) => said.extend(o.said.into_iter().map(|s| (name.clone(), s))),
                    Err(err) => {
                        said.extend(err.refusals().map(|s| (name.clone(), s)));
                        out.note(format!("warning: {name} could not check the save: {err}"))
                    }
                }
                for (_, text) in host.log.borrow().iter() {
                    out.note(format!("{name}: {text}"));
                }
            }
        }
        said
    }

    /// Before the save: what the plugins say of what it would write. A
    /// refusal is an error (nothing is written); warnings are notes. What
    /// they said, as JSON.
    pub(crate) fn before(
        &self,
        was: &Module,
        now: &Module,
        out: &mut Output,
    ) -> Result<Vec<serde_json::Value>> {
        let said = self.run(mg_plugin::EventKind::ResourceSaving, was, now, out);
        not_interrupted("not saved: a program was stopped")?;
        let line = |(name, s): &(String, mg_plugin::Said)| {
            let fix = s.fix.as_ref().map(|f| format!(" (fix: {})", f.label)).unwrap_or_default();
            format!("{name}: {}: {}{fix}", s.resource, s.text)
        };
        let refused: Vec<String> = said.iter().filter(|(_, s)| s.refused).map(line).collect();
        let warned: Vec<String> = said.iter().filter(|(_, s)| !s.refused).map(line).collect();
        if refused.is_empty() && self.strict && !warned.is_empty() {
            bail!("not saved (--strict): a plugin warns of it\n  {}", warned.join("\n  "));
        }
        if !refused.is_empty() {
            let mut why = format!("not saved: a plugin refuses it\n  {}", refused.join("\n  "));
            if !warned.is_empty() {
                why.push_str(&format!("\nand warns:\n  {}", warned.join("\n  ")));
            }
            bail!(why);
        }
        warned.iter().for_each(|w| out.note(format!("warning: {w}")));
        Ok(said
            .iter()
            .map(|(name, s)| {
                json!({
                    "plugin": name, "resource": s.resource.to_string(), "text": s.text,
                    "refused": s.refused, "fix": s.fix.as_ref().map(|f| f.label.clone()),
                })
            })
            .collect())
    }

    /// After the save: the `resource-saved` handlers, on what it wrote.
    pub(crate) fn after(&self, was: &Module, now: &Module, out: &mut Output) {
        self.run(mg_plugin::EventKind::ResourceSaved, was, now, out);
    }
}

/// What happened, for `mg plugin run --event`: the resources named (a
/// save's, else those that differ from `--was`, or all), the objects
/// selected (placed or pasted), what made them (`--by`).
pub(crate) fn event_for(
    plugin: &Plugin,
    id: &str,
    m: &Module,
    what: &What<'_>,
) -> Result<mg_plugin::Event> {
    use mg_plugin::EventKind as K;
    let kind = plugin.manifest.events.iter().find(|e| e.id == id).map(|e| e.on);
    // (An event that is not the plugin's is refused when it is run.)
    let kind = kind.unwrap_or(K::ModuleSaved);
    let named = what.changed.clone().unwrap_or_default();
    let all = || {
        let mut all: Vec<mg_resman::ResKey> = m.keys().copied().collect();
        all.sort();
        all
    };
    let mut event = match kind {
        K::ModuleOpened => mg_plugin::Event::new(kind, Vec::new()),
        K::ModuleSaved => mg_plugin::Event::new(kind, if named.is_empty() { all() } else { named }),
        K::ResourceSaving | K::ResourceSaved => {
            let was = match what.was {
                Some(p) => {
                    crate::open_module(p).with_context(|| format!("--was {}", p.display()))?
                }
                None => m.clone(),
            };
            let gone: Vec<mg_resman::ResKey> = was.keys().copied().collect();
            let mut e = mg_plugin::Event::saving(kind, m, |k| was.get(k), gone);
            if what.was.is_none() {
                // (Nothing before: each resource as it is.)
                e.resources = if named.is_empty() { all() } else { named.clone() };
                for k in &e.resources {
                    if let Some(b) = m.get(k) {
                        e.before.insert(*k, Arc::from(b));
                    }
                }
            } else if !named.is_empty() {
                e.resources.retain(|k| named.contains(k));
            }
            e
        }
        K::ResourceCreated => {
            if named.is_empty() {
                bail!("--changed: name the resources made (new.are)");
            }
            mg_plugin::Event::new(kind, named)
        }
        K::ObjectPlaced | K::ObjectPasted => {
            let objects = what.selection.selected.clone();
            if objects.is_empty()
                || objects.iter().any(|s| !matches!(s, mg_plugin::Selected::Object { .. }))
            {
                bail!("--select: the objects placed or pasted (tavern.git/Placeable List[0])");
            }
            let mut e = mg_plugin::Event::new(kind, Vec::new());
            e.objects = objects;
            e
        }
    };
    event.by = what.by.unwrap_or_default().to_string();
    Ok(event)
}
