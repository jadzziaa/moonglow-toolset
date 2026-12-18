//! `mg test`: a module's `test_*` scripts run in the game's server, in a
//! scratch copy of the module that gets the driver; the builder's module
//! is only read.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use mg_core::ResType;
use mg_module::Module;
use mg_module::testing::{self, Report};
use mg_resman::{GameInstall, ResKey, ResMan};
use serde_json::json;

use crate::serve;

pub(crate) struct Config {
    pub module: PathBuf,
    pub filter: Option<String>,
    /// Folders of more test scripts, put into the copy.
    pub tests: Vec<PathBuf>,
    /// The module runs its tests itself and says when they are done.
    pub own_driver: bool,
    pub settle: f32,
    pub timeout: f64,
    pub serve: serve::Config,
}

pub(crate) struct Run {
    pub report: Report,
    pub seconds: f64,
    pub name: String,
    /// What could not be compiled: nothing was run.
    pub compile_errors: Vec<String>,
    pub notes: Vec<String>,
    /// How the server ended, where that is why the run was cut short.
    pub ended: Option<String>,
}

impl Run {
    /// Nothing failed: everything compiled, and every test ran to its end
    /// and passed.
    pub(crate) fn ok(&self) -> bool {
        self.compile_errors.is_empty() && self.report.ok()
    }

    pub(crate) fn json(&self) -> serde_json::Value {
        let mut v = self.report.to_json();
        v["module"] = json!(self.name);
        v["seconds"] = json!(self.seconds);
        v["compile_errors"] = json!(self.compile_errors);
        v["ended"] = json!(self.ended);
        v["ok"] = json!(self.ok());
        v
    }

    /// What didn't compile, then a line for each test (and below it, what
    /// failed of it).
    pub(crate) fn lines(&self) -> Vec<String> {
        let mut out = self.compile_errors.clone();
        for t in &self.report.tests {
            out.push(match (&t.error, t.failed()) {
                // (Run to its end with nothing asserted: said, not a
                // failure.)
                (None, 0) if t.cases.is_empty() => {
                    format!("ok    {} (0: it made no assertion)", t.script)
                }
                (None, 0) => format!("ok    {} ({})", t.script, t.cases.len()),
                (None, n) => format!("FAIL  {} ({n} of {})", t.script, t.cases.len()),
                (Some(_), _) => format!("ERROR {}", t.script),
            });
            for c in t.cases.iter().filter(|c| !c.ok) {
                let detail = match c.detail.is_empty() {
                    true => String::new(),
                    false => format!(": {}", c.detail),
                };
                out.push(format!("        {}{detail}", c.name));
            }
            for line in t.error.iter().flat_map(|e| e.lines()) {
                out.push(format!("        {line}"));
            }
        }
        out
    }

    /// How many passed, failed and ended in an error, and how long it took
    /// (or why it was cut short).
    pub(crate) fn summary(&self) -> String {
        let why = match (&self.ended, self.compile_errors.len()) {
            (_, n) if n > 0 => format!("{n} scripts did not compile; nothing was run"),
            (Some(why), _) => why.clone(),
            _ => format!("{:.1} s", self.seconds),
        };
        format!(
            "{} passed, {} failed, {} errors in {} tests ({why})",
            self.report.passed(),
            self.report.failed(),
            self.report.errors(),
            self.report.tests.len()
        )
    }
}

pub(crate) fn run(
    gi: &GameInstall,
    c: &Config,
    resman: impl Fn(&Module, &mut Vec<String>) -> Result<ResMan>,
    echo: &mut dyn FnMut(&str),
) -> Result<Run> {
    let m = crate::open_module(&c.module).with_context(|| c.module.display().to_string())?;
    run_on(gi, c, m, resman, echo)
}

/// [`run`] on the module `c.module` names, as `m` has it (read already:
/// `mg watch`'s, with what changed since it was read).
pub(crate) fn run_on(
    gi: &GameInstall,
    c: &Config,
    // (Changed in memory only, and saved elsewhere.)
    mut m: Module,
    resman: impl Fn(&Module, &mut Vec<String>) -> Result<ResMan>,
    echo: &mut dyn FnMut(&str),
) -> Result<Run> {
    let started = Instant::now();
    let mut notes = Vec::new();
    // (Before anything is made in it: not the player's own folder.)
    if let Some(dir) = &c.serve.dir {
        serve::refuse_dir(gi, dir, None)?;
    }
    // (The module as the builder has it, before the tests go in.)
    let as_read = m.clone();
    let mut added = Vec::new();
    for dir in &c.tests {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .with_context(|| dir.display().to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("nss")))
            .collect();
        files.sort();
        for file in files {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            let key = ResKey::from_filename(&name)
                .with_context(|| format!("{} is not a script's name", file.display()))?;
            m.set(key, std::fs::read(&file).with_context(|| file.display().to_string())?);
            added.push(key);
        }
    }
    let tests = match c.own_driver {
        true => Vec::new(),
        false => testing::test_scripts(&m, c.filter.as_deref()),
    };
    // The tests that say when their main() has returned.
    let mut returns = Vec::new();
    if !c.own_driver {
        if tests.is_empty() {
            bail!("no tests: the module has no test_* script with a main() that matches");
        }
        let (own, said) = testing::inject(&mut m, &tests, c.settle)?;
        returns = said;
        if own {
            notes.push(format!(
                "the module's own {}.nss is used, not Moonglow's",
                testing::INCLUDE_NAME
            ));
        }
    }
    // The tests, the driver, and the module's scripts that are not as
    // they were when last compiled (by `mg compile` or the window: what
    // they remember), or have no compiled script: a test runs the code
    // as it is, not an older compiled script.
    let rm = resman(&m, &mut notes)?;
    let mut names = tests.clone();
    if !c.own_driver {
        names.push(ResKey::parse(testing::DRIVER_NAME, ResType::NSS).expect("a resource name"));
    }
    let made_with = mg_module::build::made_with(Some(&c.module), None, Some(&gi.root), &rm);
    let known = crate::remembered(&c.module, made_with);
    let changed: Vec<ResKey> = (mg_module::build::changed(&m, &known, false).into_iter())
        .filter(|k| !names.contains(k) && !added.contains(k))
        .collect();
    names.extend(changed.iter().copied());
    let compiled = mg_module::build::compile_named_scripts(&mut m, &rm, &names, None);
    // What does not compile stops the run: a test, the driver, a script
    // with no compiled script. One of the module's that has its compiled
    // script runs with it, said (a module may keep a script it no longer
    // compiles; the run went so before).
    let kept =
        |k: &ResKey| changed.contains(k) && as_read.contains(&ResKey::new(k.resref, ResType::NCS));
    let mut compile_errors = Vec::new();
    for r in &compiled {
        match &r.result {
            Err(e) if kept(&r.script) => notes.push(format!(
                "{} does not compile now, and runs with its older compiled script: {}",
                r.script, e.message
            )),
            Err(e) => compile_errors.push(e.message.clone()),
            Ok(()) => {}
        }
    }
    // The builder's own compiled scripts found to be what their source
    // compiles to now are noted as compiled, for the next run (and
    // `mg compile`, and the window) to pass over; those older than their
    // source are said (what is compiled here goes into the copy, not into
    // the builder's module).
    let stamps = mg_module::build::script_stamps_of(&as_read, &changed);
    let (mut now, mut older) = (known.clone(), Vec::new());
    for r in compiled.iter().filter(|r| r.result.is_ok() && changed.contains(&r.script)) {
        let ncs = ResKey::new(r.script.resref, ResType::NCS);
        match (as_read.get(&ncs), m.get(&ncs)) {
            (Some(had), Some(made)) if had != made => older.push(r.script.resref.to_string()),
            // (None either side: an include file.)
            (Some(_), Some(_)) | (None, None) => now.note(&as_read, &stamps, r.script),
            _ => {}
        }
    }
    if now != known
        && let Some(dir) = mg_module::build::compiled_dir()
        && let Err(e) = now.write(&mg_module::build::Remembered::file(&dir, &c.module))
    {
        notes.push(format!("warning: what was compiled is not remembered: {e}"));
    }
    if !older.is_empty() {
        older.sort();
        let more = match older.len() {
            n @ 11.. => format!(" and {} more", n - 10),
            _ => String::new(),
        };
        notes.push(format!(
            "{} of the module's scripts have a compiled script other than their source \
             compiles to now (changed since, or made by another compiler), and were compiled \
             for the run: {}{more} (`mg compile` compiles them in the module)",
            older.len(),
            older[..older.len().min(10)].join(", ")
        ));
    }
    let name = serve::module_name(&c.module);
    if !compile_errors.is_empty() {
        let seconds = started.elapsed().as_secs_f64();
        let report = Report::default();
        return Ok(Run { report, seconds, name, compile_errors, notes, ended: None });
    }
    // The scratch copy's folder: one for a module, used again by its next
    // run (held while this one lasts: another at once takes another).
    let scratch = c.serve.dir.is_none().then(|| serve::run_dir("test", &c.module)).transpose()?;
    let dir = c.serve.dir.clone().or_else(|| scratch.as_ref().map(|s| s.dir.clone()));
    let dir = dir.expect("one or the other");
    let dir = std::path::absolute(&dir).unwrap_or(dir);
    std::fs::create_dir_all(dir.join("modules"))?;
    let copy = dir.join("modules").join(format!("{name}.mod"));
    serve::save_copy(&mut m, &copy)?;

    // (A project's own talk table is made for the server from the
    // project, not the copy.)
    let project = Some(c.module.clone());
    let config =
        serve::Config { module: copy, dir: Some(dir), stdin: false, project, ..c.serve.clone() };
    let mut report = Report::default();
    report.returns = returns;
    let mut late = false;
    let end = serve::serve(gi, &config, &mut |e| {
        match e {
            serve::Event::Log(line) => {
                echo(line);
                if report.line(line) {
                    return serve::Flow::Stop;
                }
            }
            serve::Event::Engine(line) => report.engine_line(line),
            serve::Event::Note(note) => notes.push(note.clone()),
            _ => {}
        }
        if started.elapsed().as_secs_f64() > c.timeout {
            late = true;
            return serve::Flow::Stop;
        }
        serve::Flow::Continue
    })?;
    let ended = match end {
        serve::End::Nwnx => Some(serve::how(end)),
        _ if report.done => None,
        serve::End::Stopped if late => {
            Some(format!("the tests were not done after {} seconds", c.timeout))
        }
        serve::End::Stopped => Some("the server was stopped".into()),
        serve::End::NotLoaded => Some("the server could not load the module".into()),
        serve::End::Exited(code) => Some(format!("the server ended ({code:?})")),
    };
    if !report.done {
        report.close(&tests);
    }
    Ok(Run { report, seconds: started.elapsed().as_secs_f64(), name, compile_errors, notes, ended })
}
