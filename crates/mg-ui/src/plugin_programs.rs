//! Plugins whose code is a program of its own (`runtime = "external"`),
//! not a script in Moonglow's sandbox: the permission each needs before it
//! runs, the question that asks for it, and what the Plugins tab says of
//! them.
//!
//! A program runs with the user's rights, so nothing else confers its
//! permission: not its id being enabled, nor an answer about a project's
//! plugins (Allow All among them), nor the same files allowed in another
//! place. A yes is for one snapshot of its files in one place with one
//! interpreter, and is read again from disk each time a job starts it.
//! Whatever goes wrong with that (no folder to keep it in, a file that
//! doesn't read) leaves the program off.

use std::path::{Path, PathBuf};

use mg_plugin::project::Trust;
use mg_plugin::{Manifest, Plugin, Runtime};

use crate::Moonglow;
use crate::plugins::Installed;

/// Where a program is: its folder, and whether it is the open project's.
pub(crate) type Place = (PathBuf, bool);

/// A program the user is asked about: as the question shows it, which is
/// what a yes allows.
#[derive(Debug, Clone)]
pub struct ProgramAsk {
    pub plugin: Plugin,
    /// Why the last answer did not go through.
    pub error: Option<String>,
}

/// The programs' part of [`crate::plugins::Plugins`].
#[derive(Debug, Default)]
pub struct Programs {
    /// The programs to ask about, the first of them shown: each in a
    /// question of its own.
    pub asking: Vec<ProgramAsk>,
    /// Those put off with Decide Later, as they were then (their digest).
    put_off: Vec<(Place, Option<String>)>,
    /// Why a program's answer can't be read: it does not run.
    faults: std::collections::BTreeMap<Place, String>,
    /// Turned off with an answer that could not be kept: off whatever the
    /// file still says.
    off: std::collections::BTreeSet<Place>,
}

/// Where the answers about external programs are kept: a file of
/// Moonglow's own data folder (`mg` reads the same), never a project's.
pub fn answers_path() -> Option<PathBuf> {
    mg_plugin::external::answers_path()
}

const NO_FOLDER: &str = "there is no folder of Moonglow's own to keep your answer in";

const RIGHTS: &str = "It runs with your rights, outside Moonglow's sandbox. It can read, change \
     or delete files, use the network and start other programs. Undo covers only the edits it \
     sends to Moonglow.";

const PINNED: &str = "Approval covers these plugin files at this location with this interpreter. \
     Moonglow asks again if the files or the interpreter path change. Only the plugin files are \
     checked for changes in content. The interpreter, its libraries and anything else the program \
     loads can change independently.";

fn place_of(p: &Plugin) -> Place {
    (p.dir.clone(), p.is_project())
}

fn program_in<'a>(installed: &'a mut [Installed], place: &Place) -> Option<&'a mut Plugin> {
    (installed.iter_mut())
        .filter(|i| i.dir == place.0 && i.project == place.1)
        .filter_map(|i| i.plugin.as_mut().ok())
        .find(|p| p.manifest.is_external())
}

/// Whether two snapshots are one program, as a question names it.
fn same_program(a: &Plugin, b: &Plugin) -> bool {
    place_of(a) == place_of(b)
        && a.manifest == b.manifest
        && a.code_digest().is_some()
        && a.code_digest() == b.code_digest()
        && a.program_interpreter() == b.program_interpreter()
        && a.program_interpreter_target() == b.program_interpreter_target()
}

/// A plugin's name where its commands and jobs show it, an external
/// program marked as one.
pub(crate) fn shown_name(m: &Manifest) -> String {
    match m.is_external() {
        true => format!("{} (external program)", m.name),
        false => m.name.clone(),
    }
}

/// What runs a program's file.
#[derive(Debug, PartialEq, Eq)]
enum Runs {
    /// Nothing else: it is an executable.
    Itself,
    /// The interpreter found, by its full path.
    By(String),
    /// The interpreter of this name, which was not found.
    Missing(String),
}

fn runs(p: &Plugin) -> Runs {
    let Runtime::External { interpreter: Some(name) } = &p.manifest.runtime else {
        return Runs::Itself;
    };
    match p.program_interpreter() {
        Some(exe) => Runs::By(match p.program_interpreter_target() {
            Some(target) if target != exe => format!("{} (to {})", exe.display(), target.display()),
            _ => exe.display().to_string(),
        }),
        None => Runs::Missing(name.clone()),
    }
}

/// What is said of an interpreter that was not found.
fn missing_words(name: &str, flatpak: bool) -> String {
    if flatpak {
        return format!(
            "{name} was not found. Moonglow's Flatpak runs in a sandbox that does not see the \
             programs installed on your system, so this program can't be allowed here, even \
             where {name} is installed. To use it, run Moonglow from its AppImage."
        );
    }
    format!(
        "{name} was not found on the PATH, so this program can't be allowed. Install {name}, \
         start Moonglow again, and enable the plugin in Plugins › Manage Plugins."
    )
}

impl Moonglow {
    /// What the user answered for an external program, as its permission
    /// was last read: whatever is in doubt does not run.
    pub fn program_state(&self, p: &Plugin) -> Trust {
        let place = place_of(p);
        let programs = &self.plugins.programs;
        if programs.off.contains(&place) {
            return Trust::Denied;
        }
        if self.program_answers.is_none()
            || programs.faults.contains_key(&place)
            || (p.is_project() && !self.plugins.read_for(self.project_root().as_deref()))
        {
            return Trust::Unasked;
        }
        p.program_trust().cloned().unwrap_or(Trust::Unasked)
    }

    /// Whether the Plugins tab has a program as on.
    fn program_on(&self, p: &Plugin) -> bool {
        self.program_state(p).runs() && (p.is_project() || self.plugin_enabled(&p.manifest.id))
    }

    /// Reads a program's permission again, into the plugin kept.
    fn read_program(&mut self, place: &Place) {
        let root = self.project_root().filter(|_| place.1);
        let path = self.program_answers.clone();
        let Some(p) = program_in(&mut self.plugins.installed, place) else { return };
        let name = p.manifest.name.clone();
        let read = match &path {
            Some(path) => p.read_program_answer(path, root.as_deref()),
            None => Err(NO_FOLDER.to_string()),
        };
        match read {
            Ok(()) => {
                self.plugins.programs.faults.remove(place);
            }
            Err(e) => {
                let was = self.plugins.programs.faults.insert(place.clone(), e.clone());
                if was.as_ref() != Some(&e) {
                    self.log.error(format!(
                        "{name}: {e}: its program does not run \
                         until this is put right"
                    ));
                }
            }
        }
    }

    /// Reads the permissions of the programs just loaded (the project's, or
    /// those installed), and asks about those that would run and have no
    /// answer, or changed since theirs. None of their code runs.
    pub(crate) fn read_programs(&mut self, project: bool) {
        let places: Vec<Place> = (self.plugins.installed.iter())
            .filter(|i| i.project == project)
            .filter_map(|i| i.plugin.as_ref().ok())
            .filter(|p| p.manifest.is_external())
            .map(place_of)
            .collect();
        for place in &places {
            self.read_program(place);
        }
        let asks: Vec<ProgramAsk> = (self.plugins.installed.iter())
            .filter(|i| i.project == project)
            .filter_map(|i| i.plugin.as_ref().ok())
            .filter(|p| p.manifest.is_external())
            .filter(|p| project || self.plugin_enabled(&p.manifest.id))
            .filter(|p| !self.plugins.programs.faults.contains_key(&place_of(p)))
            .filter(|p| self.program_state(p).to_ask())
            .filter(|p| !self.plugins.programs.put_off.contains(&(place_of(p), p.code_digest())))
            .map(|p| ProgramAsk { plugin: p.clone(), error: None })
            .collect();
        self.plugins.programs.asking.extend(asks);
    }

    /// Takes back the questions about the project's programs (about all,
    /// with `installed`), before the plugins are read again.
    pub(crate) fn drop_program_questions(&mut self, installed: bool) {
        self.plugins.programs.asking.retain(|a| !installed && !a.plugin.is_project());
    }

    /// Asks again about the project's programs put off, at its opening.
    pub(crate) fn forget_programs_put_off(&mut self) {
        self.plugins.programs.put_off.retain(|((_, project), _)| !project);
    }

    /// Opens the question about the program in `dir`, an installed one or
    /// the project's. Nothing is allowed by asking.
    pub fn ask_about_program(&mut self, dir: &Path, project: bool) {
        let place = (dir.to_path_buf(), project);
        let Some(plugin) = program_in(&mut self.plugins.installed, &place).cloned() else { return };
        let asking = &mut self.plugins.programs.asking;
        asking.retain(|a| place_of(&a.plugin) != place);
        asking.insert(0, ProgramAsk { plugin, error: None });
    }

    /// Enables or disables a program: on opens its question, off withdraws
    /// its permission.
    pub fn turn_program(&mut self, dir: &Path, project: bool, on: bool) {
        if on {
            self.ask_about_program(dir, project);
        } else if let Err(e) = self.decide_program(&(dir.to_path_buf(), project), false) {
            self.log.error(e);
        }
    }

    /// The part of [`Moonglow::enable_plugin`] for installed programs of
    /// this id. True: nothing is left to do, since enabling one only asks.
    pub(crate) fn enable_programs(&mut self, id: &str, on: bool) -> bool {
        let (programs, scripts): (Vec<&Plugin>, Vec<&Plugin>) = (self.plugins.installed.iter())
            .filter(|i| !i.project)
            .filter_map(|i| i.plugin.as_ref().ok())
            .filter(|p| p.manifest.id == id)
            .partition(|p| p.manifest.is_external());
        if programs.is_empty() || (on && !scripts.is_empty()) {
            return false;
        }
        let places: Vec<(Place, bool)> =
            programs.into_iter().map(|p| (place_of(p), self.program_on(p))).collect();
        for (place, is_on) in places {
            if is_on != on {
                self.turn_program(&place.0, false, on);
            }
        }
        on
    }

    /// Keeps the answer about one program. A yes that can't be kept allows
    /// nothing. A no holds for this run even then.
    fn decide_program(&mut self, place: &Place, allow: bool) -> Result<(), String> {
        let root = self.project_root().filter(|_| place.1);
        let path = self.program_answers.clone();
        let Some(p) = program_in(&mut self.plugins.installed, place) else {
            return Err("The plugin is no longer there".into());
        };
        let kept = match &path {
            Some(path) => p.answer_program(path, root.as_deref(), allow),
            None => Err(NO_FOLDER.to_string()),
        };
        let m = p.manifest.clone();
        let label = format!("{} {}", m.name, m.version);
        match (kept, allow) {
            (Err(e), true) => {
                self.plugins_changed();
                return Err(format!("It was not allowed, since your answer was not kept: {e}"));
            }
            (Err(e), false) => {
                self.plugins.programs.off.insert(place.clone());
                self.log.error(format!(
                    "{label}: your answer was not kept: {e}. Its program is off until \
                     Moonglow closes"
                ));
            }
            (Ok(()), _) => {
                self.plugins.programs.off.remove(place);
                self.plugins.programs.faults.remove(place);
            }
        }
        self.plugins.programs.asking.retain(|a| place_of(&a.plugin) != *place);
        if !place.1 {
            self.set_plugin_enabled(&m.id, allow);
        }
        self.plugins_changed();
        if !allow {
            self.log.info(format!(
                "The external program {label} stays off (Plugins › Manage Plugins enables it)"
            ));
            return Ok(());
        }
        self.log.info(format!(
            "The external program {label} is allowed: it runs with your rights, with its plugin \
             files as they are now (if they change, you are asked again)"
        ));
        // (As a script of the project's that is allowed: what it does when a
        // module is opened, as if it had been on then.)
        if place.1 {
            let event = mg_plugin::Event::new(mg_plugin::EventKind::ModuleOpened, vec![]);
            for e in m.events.iter().filter(|e| e.on == event.kind) {
                self.queue_event_of(&m.id, &e.id, event.clone());
            }
        }
        Ok(())
    }

    /// The answer to the question shown, for the program it showed: one
    /// read anew since (a pull) is shown again first.
    fn answer_program_question(&mut self, allow: bool) {
        let Some(shown) = self.plugins.programs.asking.first().map(|a| a.plugin.clone()) else {
            return;
        };
        let place = place_of(&shown);
        let now = program_in(&mut self.plugins.installed, &place).cloned();
        let error = match now {
            None => {
                self.plugins.programs.asking.remove(0);
                self.log.warn(format!("{}: the plugin is no longer there", shown.manifest.name));
                return;
            }
            Some(now) if allow && !same_program(&now, &shown) => {
                self.plugins.programs.asking[0].plugin = now;
                "It changed while you were asked. Read it again before you allow it.".to_string()
            }
            Some(_) => match self.decide_program(&place, allow) {
                Ok(()) => return,
                Err(e) => e,
            },
        };
        if let Some(ask) = self.plugins.programs.asking.first_mut() {
            ask.error = Some(error);
        }
    }

    /// Puts the question shown off: the program stays off, and is asked
    /// about at the next opening, or when it changes.
    fn put_off_program(&mut self) {
        if self.plugins.programs.asking.is_empty() {
            return;
        }
        let p = self.plugins.programs.asking.remove(0).plugin;
        self.plugins.programs.put_off.push((place_of(&p), p.code_digest()));
    }

    /// A plugin about to start in a job. A script as it is. A program only
    /// with its permission as the file has it now (Moonglow elsewhere, or
    /// `mg`, may have taken it back): else none, and why is said.
    pub(crate) fn cleared_to_run(&mut self, plugin: Plugin) -> Option<Plugin> {
        if !plugin.manifest.is_external() {
            return Some(plugin);
        }
        let place = place_of(&plugin);
        self.read_program(&place);
        let now = program_in(&mut self.plugins.installed, &place).cloned();
        if let Some(now) = now
            && same_program(&now, &plugin)
            && self.program_state(&now).runs()
        {
            return Some(now);
        }
        self.log.error(format!(
            "{}: its program was not started, since it is not allowed as it is now (Plugins › \
             Manage Plugins)",
            plugin.manifest.name
        ));
        self.plugins_changed();
        None
    }
}

/// The mark beside an external program's name.
pub(crate) fn badge(ui: &mut egui::Ui) {
    ui.colored_label(ui.visuals().warn_fg_color, egui::RichText::new("External program").strong())
        .on_hover_text("It runs with your rights, outside Moonglow's sandbox");
}

/// What the Plugins tab says above the list where it has a program.
pub(crate) fn tab_note(app: &Moonglow, ui: &mut egui::Ui) {
    let external = |i: &Installed| i.plugin.as_ref().is_ok_and(|p| p.manifest.is_external());
    if app.plugins.installed.iter().any(external) {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "An external program needs separate permission. It runs with your rights and can \
             change files outside Undo.",
        );
    }
}

/// The program's file, what runs it and where it is.
fn facts(app: &Moonglow, ui: &mut egui::Ui, p: &Plugin) {
    let fact = |ui: &mut egui::Ui, label: &str, value: &str| {
        crate::widgets::field_label(ui, label);
        ui.add(egui::Label::new(egui::RichText::new(value).monospace()).wrap());
    };
    fact(ui, "Program", &p.manifest.entry);
    match runs(p) {
        Runs::Itself => fact(ui, "Interpreter", "none (the program runs by itself)"),
        Runs::By(exe) => fact(ui, "Interpreter", &exe),
        Runs::Missing(name) => {
            crate::widgets::field_label(ui, "Interpreter");
            let flatpak = app.updates.installer() == Some(mg_update::Installer::Flatpak);
            ui.colored_label(ui.visuals().error_fg_color, missing_words(&name, flatpak));
        }
    }
    fact(ui, "Location", &p.dir.display().to_string());
}

/// What the Plugins tab says under a program's name: its facts, and what
/// the user answered.
pub(crate) fn listed(app: &Moonglow, ui: &mut egui::Ui, p: &Plugin) {
    if let Some(fault) = app.plugins.programs.faults.get(&place_of(p)) {
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("Off, since your answer can't be read: {fault}"),
        );
    } else {
        match app.program_state(p) {
            Trust::Allowed if app.program_on(p) => {
                ui.label("Allowed, with its plugin files as they are now: it runs.")
            }
            Trust::Unasked => ui.weak("Not allowed yet: it is off until you allow it."),
            Trust::Changed { was } => ui.colored_label(
                ui.visuals().warn_fg_color,
                format!(
                    "Its files or its interpreter changed since you allowed {was}: it is off \
                     until you allow it again."
                ),
            ),
            Trust::Allowed | Trust::Denied => {
                ui.weak("Off: you are asked again when you enable it.")
            }
        };
    }
    ui.label("Runs with your rights. Only its plugin files are checked for changes.");
    facts(app, ui, p);
}

/// Whether a program is on, for its check box and its Run Tests.
pub(crate) fn is_on(app: &Moonglow, p: &Plugin) -> bool {
    app.program_on(p)
}

/// The names of the project's programs still to ask about, for the question
/// about its scripts.
pub(crate) fn asked_next(app: &Moonglow) -> Option<String> {
    let names: Vec<&str> = (app.plugins.programs.asking.iter())
        .filter(|a| a.plugin.is_project())
        .map(|a| a.plugin.manifest.name.as_str())
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// The question about one external program. It comes after the project's
/// question about its scripts, and answers for nothing else.
pub(crate) fn window(app: &mut Moonglow, ctx: &egui::Context) {
    let held = !app.plugins.project_asking.is_empty() && app.ws.is_some();
    if held || app.plugins.replace.is_some() || app.plugins.remove.is_some() {
        return;
    }
    let Some(ask) = app.plugins.programs.asking.first().cloned() else { return };
    let (p, m) = (&ask.plugin, &ask.plugin.manifest);
    let can = !matches!(runs(p), Runs::Missing(_));
    // (Its id the snapshot's: a press begun on one program's button is not
    // a click on the next one's.)
    let id = egui::Id::unique("plugin-program").with((&p.dir, p.code_digest()));
    let modal = crate::widgets::modal_window(ctx, id).show(ctx, |ui| {
        crate::widgets::modal_titled_foot(ui, "Allow This Program?", |ui| {
            // (Never past the application's window: the modal holds it.)
            ui.set_width(ui.available_width().min(520.0));
            ui.label(match p.is_project() {
                true => "This project comes with a plugin that runs an external program.",
                false => "This installed plugin runs an external program.",
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(format!("{} {}", m.name, m.version)).strong());
                ui.weak(&m.id);
                badge(ui);
            });
            if let Some(e) = &ask.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            if let Trust::Changed { was } = app.program_state(p) {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("Its files or its interpreter changed since you allowed {was}."),
                );
            }
            ui.add_space(4.0);
            ui.colored_label(ui.visuals().warn_fg_color, RIGHTS);
            ui.add_space(4.0);
            facts(app, ui, p);
            ui.add_space(4.0);
            ui.label(PINNED);
            ui.separator();
            if !m.description.is_empty() {
                ui.label(format!("The plugin says: {}", m.description));
            }
            let by = match m.authors.as_slice() {
                [] => String::new(),
                authors => format!("By {}. ", authors.join(", ")),
            };
            ui.weak(format!("{by}License: {}.", m.license));
            crate::plugins::adds(ui, m);
            let foot = crate::widgets::Foot::new()
                .main("Allow This Program", can)
                .no_enter()
                .tip("It runs with your rights, with its plugin files as they are now")
                .button("Don't Allow", true)
                .tip("It stays off until you enable it on the Plugins tab")
                .leave("Decide Later")
                .tip("It stays off now, and you are asked again another time");
            ((), foot)
        })
        .1
    });
    let close = modal.should_close();
    let pressed = modal.inner;
    if pressed.main() && can {
        app.answer_program_question(true);
    } else if pressed.clicked("Don't Allow") {
        app.answer_program_question(false);
    } else if pressed.cancelled() || close {
        app.put_off_program();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_interpreter_is_explained_for_the_flatpak_too() {
        let here = missing_words("python3", false);
        assert!(here.contains("not found on the PATH"), "{here}");
        assert!(!here.contains("Flatpak"), "{here}");
        let flatpak = missing_words("python3", true);
        assert!(flatpak.contains("Flatpak") && flatpak.contains("AppImage"), "{flatpak}");
        assert!(!flatpak.contains("Install python3"), "installing it would not help: {flatpak}");
    }

    #[test]
    fn a_script_s_name_is_as_it_was_and_a_program_s_is_marked() {
        let mut m = Manifest { name: "Tags".into(), ..Default::default() };
        assert_eq!(shown_name(&m), "Tags");
        m.runtime = Runtime::External { interpreter: None };
        assert_eq!(shown_name(&m), "Tags (external program)");
    }
}
