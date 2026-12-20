//! Plugins that run an external program: the question each needs, and what
//! does not answer it. The program writes a marker file when it starts, so
//! that each test sees whether it ran, not only what the window says.

use std::path::{Path, PathBuf};

use crate::common::*;
use mg_plugin::project::Trust;

const ID: &str = "test.marker";
const ALLOW: &str = "Allow This Program";

/// A folder of a test's own, with the marker its programs write.
struct Place {
    dir: PathBuf,
    marker: PathBuf,
}

impl Place {
    fn new(name: &str) -> Place {
        let dir = mg_testkit::scratch_dir(name);
        std::fs::create_dir_all(dir.join("plugins")).unwrap();
        Place { marker: dir.join("marker"), dir }
    }

    fn programs(&self) -> PathBuf {
        self.dir.join("external-programs.toml")
    }

    fn scripts(&self) -> PathBuf {
        self.dir.join("project-plugins.toml")
    }

    /// Writes the program into `at`, run by `interpreter`.
    fn write_program(&self, at: &Path, interpreter: &str) {
        std::fs::create_dir_all(at).unwrap();
        let cfg = format!(
            "[plugin]\nid = \"{ID}\"\nname = \"Marker\"\nversion = \"1.0.0\"\napi = \"0.17\"\n\
             license = \"GPL-3.0-or-later\"\nruntime = \"external\"\nprogram = \"mark.sh\"\n\
             interpreter = \"{interpreter}\"\n\n[command]\nid = \"mark\"\n\
             title = \"Make a Mark\"\n\n\
             [event]\nid = \"opened\"\non = \"module-opened\"\n"
        );
        std::fs::write(at.join("plugin.cfg"), cfg).unwrap();
        std::fs::write(at.join("mark.sh"), format!(": > '{}'\n", self.marker.display())).unwrap();
    }

    /// A script plugin of the program's id, which makes no mark.
    fn write_script(&self, at: &Path) {
        let _ = std::fs::remove_dir_all(at);
        std::fs::create_dir_all(at).unwrap();
        let cfg = format!(
            "[plugin]\nid = \"{ID}\"\nname = \"Marker\"\nversion = \"1.0.0\"\napi = \"0.3\"\n\
             license = \"GPL-3.0-or-later\"\n"
        );
        std::fs::write(at.join("plugin.cfg"), cfg).unwrap();
        std::fs::write(at.join("main.luau"), "-- nothing\n").unwrap();
    }

    /// A project with the program and an example script in its `plugins/`.
    fn project(&self, name: &str) -> PathBuf {
        let root = self.dir.join(name);
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        m.save_as(&ModuleLocation::Folder(root.clone())).unwrap();
        self.write_program(&root.join("plugins/marker"), "sh");
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples");
        for script in ["hello", "builder-tags"] {
            let into = root.join("plugins").join(script);
            std::fs::create_dir_all(&into).unwrap();
            for file in ["plugin.cfg", "main.luau"] {
                std::fs::copy(example.join(script).join(file), into.join(file)).unwrap();
            }
        }
        root
    }

    /// The window with what is installed here, and `project` open.
    fn window(&self, project: Option<&Path>) -> Harness<'static, Moonglow> {
        self.window_with(project, Vec::new())
    }

    fn window_with(
        &self,
        project: Option<&Path>,
        enabled: Vec<String>,
    ) -> Harness<'static, Moonglow> {
        let mut app = app_with(Vec::new());
        app.settings.plugins_enabled = enabled;
        app.plugin_dir = Some(self.dir.join("plugins"));
        app.plugin_answers = Some(self.scripts());
        app.program_answers = Some(self.programs());
        app.load_plugins();
        match project {
            Some(project) => app.open_module(project),
            None => {
                let module = sample_module(&self.dir);
                app.open_module(&module);
            }
        }
        let mut h = harness(app, 1200.0, 900.0);
        settle(&mut h);
        h
    }

    /// Tries to run the program's command, past every menu: whether it ran.
    fn ran(&self, h: &mut Harness<'_, Moonglow>) -> bool {
        let _ = std::fs::remove_file(&self.marker);
        h.state_mut().run_plugin_command(ID, "mark");
        settle(h);
        self.marker.exists()
    }
}

fn on(h: &Harness<'_, Moonglow>) -> bool {
    h.state().enabled_plugins().iter().any(|p| p.manifest.id == ID)
}

fn asked(h: &Harness<'_, Moonglow>) -> bool {
    h.query_by_label("Allow This Program?").is_some()
}

/// Whether the window says `words` (the log may say them too).
fn says(h: &Harness<'_, Moonglow>, words: &str) -> bool {
    h.query_all_by_label_contains(words).next().is_some()
}

fn click(h: &mut Harness<'_, Moonglow>, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}

/// Enabling an installed program only asks. It runs after a yes to that,
/// and not once it is turned off, when enabling it asks again.
#[test]
fn an_installed_program_runs_only_after_its_own_question() {
    let place = Place::new("ui-program-installed");
    place.write_program(&place.dir.join("plugins/marker"), "sh");
    let mut h = place.window(None);
    assert!(!asked(&h) && !place.ran(&mut h), "off as installed");
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    assert!(asked(&h) && !on(&h));
    assert!(says(&h, "It runs with your rights"));
    assert!(says(&h, "Only the plugin files are checked"));
    h.get_by_label("mark.sh");
    h.get_by_label(&place.dir.join("plugins/marker").display().to_string());
    assert!(!place.ran(&mut h), "asked, not answered");
    click(&mut h, "Decide Later");
    assert!(!asked(&h) && !on(&h) && !place.ran(&mut h));
    assert!(!h.state().plugin_enabled(ID));
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    click(&mut h, ALLOW);
    assert!(!asked(&h) && on(&h));
    // (The control: the marker does tell that it ran.)
    assert!(place.ran(&mut h), "{:#?}", h.state().log.entries);
    h.state_mut().enable_plugin(ID, false);
    settle(&mut h);
    assert!(!on(&h) && !place.ran(&mut h));
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    assert!(asked(&h) && !on(&h), "asked again");
    click(&mut h, "Don't Allow");
    assert!(!asked(&h) && !on(&h) && !place.ran(&mut h));
}

/// Its id enabled in the settings, by a script of the same id that it
/// replaced or by hand, allows no program. Nor does a yes to its files as
/// they were.
#[test]
fn an_enabled_id_allows_no_program_put_in_its_place() {
    let place = Place::new("ui-program-replaced");
    let at = place.dir.join("plugins/marker");
    place.write_script(&at);
    let mut h = place.window_with(None, vec![ID.to_string()]);
    assert!(on(&h), "the script, as ever");
    std::fs::remove_dir_all(&at).unwrap();
    place.write_program(&at, "sh");
    h.state_mut().load_plugins();
    settle(&mut h);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
    click(&mut h, ALLOW);
    assert!(on(&h) && place.ran(&mut h));
    // Its files edited: what was read and allowed is what runs, until it is
    // read again, and then it is asked about.
    let code = std::fs::read_to_string(at.join("mark.sh")).unwrap();
    std::fs::write(at.join("mark.sh"), format!("{code}# edited\n")).unwrap();
    h.state_mut().load_plugins();
    settle(&mut h);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
    assert!(says(&h, "changed since you allowed 1.0.0"));
    // A new window, as after a restart: the same.
    drop(h);
    let mut h = place.window_with(None, vec![ID.to_string()]);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
}

/// A project's program: not allowed by Allow All, nor by the project's
/// ordinary answer for it, nor by a yes to the same files in another
/// project. Its module-opened event waits for its own yes too.
#[test]
fn a_project_s_program_is_allowed_by_nothing_but_its_own_question() {
    let place = Place::new("ui-program-project");
    let root = place.project("one");
    // An ordinary yes for the program, as a script would have it.
    let snapshot = mg_plugin::Plugin::load_project(&root.join("plugins/marker")).unwrap();
    mg_plugin::project::decide(&place.scripts(), &root, &snapshot, true).unwrap();
    let mut h = place.window(Some(&root));
    h.get_by_label("This Project Comes with Plugins");
    assert!(says(&h, "It also comes with external programs"));
    assert!(!asked(&h), "after the scripts' question");
    assert!(!h.state().plugins.project_asking.contains(&ID.to_string()));
    assert!(!place.marker.exists(), "opening the project runs nothing");
    click(&mut h, "Allow All");
    assert!(h.state().enabled_plugins().iter().any(|p| p.manifest.id == "example.hello"));
    assert!(asked(&h) && !on(&h), "by itself");
    h.run_steps(5);
    assert!(!place.marker.exists() && !place.ran(&mut h));
    // (What a yes to a script calls, called for the program.)
    h.state_mut().allow_project_plugin(ID, true);
    settle(&mut h);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
    click(&mut h, ALLOW);
    assert!(on(&h) && !asked(&h));
    h.run_steps(5);
    assert!(place.marker.exists(), "its event, as if on when the project was opened");
    assert!(!root.join("external-programs.toml").exists() && !root.join(".moonglow").exists());
    // The same files in another project: the scripts run, the program asks.
    let other = place.project("two");
    std::fs::remove_file(&place.marker).unwrap();
    let mut h = place.window(Some(&other));
    assert!(h.state().plugins.project_asking.is_empty(), "the scripts are known");
    assert!(asked(&h) && !on(&h) && !place.marker.exists() && !place.ran(&mut h));
    // Nor does the project's yes allow the same folder as an installed one.
    place.write_program(&place.dir.join("plugins/marker"), "sh");
    let mut h = place.window_with(None, vec![ID.to_string()]);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
}

/// A permission is read again when a job starts: taken back or unreadable
/// since, the program does not run, though the window had it as on.
#[test]
fn a_permission_gone_or_unreadable_since_stops_the_program() {
    let place = Place::new("ui-program-unreadable");
    place.write_program(&place.dir.join("plugins/marker"), "sh");
    let mut h = place.window(None);
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    click(&mut h, ALLOW);
    assert!(place.ran(&mut h));
    let kept = std::fs::read_to_string(place.programs()).unwrap();
    std::fs::write(place.programs(), "not an answer").unwrap();
    assert!(on(&h), "not read again yet");
    assert!(!place.ran(&mut h));
    assert!(!on(&h), "and it is off from then");
    let log = h.state().log.entries.iter();
    assert!(log.clone().any(|(_, m)| m.contains("its program was not started")));
    // It can't be allowed while the file doesn't read, and the question
    // says why.
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    click(&mut h, ALLOW);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
    assert!(says(&h, "your answer was not kept"));
    click(&mut h, "Decide Later");
    // Turned off, with a file that then reads as it was: still off.
    std::fs::write(place.programs(), &kept).unwrap();
    h.state_mut().load_plugins();
    settle(&mut h);
    assert!(on(&h) && place.ran(&mut h), "the file as it was");
    std::fs::write(place.programs(), "not an answer").unwrap();
    h.state_mut().enable_plugin(ID, false);
    settle(&mut h);
    std::fs::write(place.programs(), &kept).unwrap();
    h.state_mut().settings.plugins_enabled.push(ID.to_string());
    h.state_mut().load_plugins();
    settle(&mut h);
    assert!(!on(&h) && !asked(&h) && !place.ran(&mut h));
    // The answers gone.
    std::fs::remove_file(place.programs()).unwrap();
    let mut h = place.window_with(None, vec![ID.to_string()]);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
}

/// With no folder of Moonglow's own, no program can be allowed.
#[test]
fn without_a_folder_for_the_answer_no_program_is_allowed() {
    let place = Place::new("ui-program-no-folder");
    place.write_program(&place.dir.join("plugins/marker"), "sh");
    let mut h = place.window(None);
    h.state_mut().program_answers = None;
    h.state_mut().load_plugins();
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    click(&mut h, ALLOW);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
    assert!(says(&h, "no folder of Moonglow's own"));
}

/// An interpreter that is not there: the question says so, and its yes
/// does nothing.
#[test]
fn a_program_without_its_interpreter_can_not_be_allowed() {
    let place = Place::new("ui-program-no-interpreter");
    place.write_program(&place.dir.join("plugins/marker"), "mg-no-such-interpreter");
    let mut h = place.window(None);
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    assert!(says(&h, "mg-no-such-interpreter was not found"));
    assert!(h.get_by_label(ALLOW).accesskit_node().is_disabled());
    click(&mut h, ALLOW);
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
}

/// Manage Plugins marks a program, with what it may do, and its check box
/// opens the question. A script beside it is not marked.
#[test]
fn manage_plugins_marks_a_program_and_its_check_box_asks() {
    let place = Place::new("ui-program-tab");
    place.write_program(&place.dir.join("plugins/marker"), "sh");
    let mut h = place.window(None);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Plugins));
    h.run_steps(4);
    h.get_by_label("External program");
    assert!(says(&h, "An external program needs separate permission"));
    assert!(says(&h, "Runs with your rights"));
    let p = h.state().plugins.installed[0].plugin.clone().unwrap();
    assert_eq!(h.state().program_state(&p), Trust::Unasked);
    click(&mut h, "Marker 1.0.0");
    assert!(asked(&h) && !on(&h) && !place.ran(&mut h));
    click(&mut h, "Don't Allow");
    place.write_script(&place.dir.join("plugins/marker"));
    h.state_mut().load_plugins();
    h.run_steps(4);
    assert!(h.query_by_label("External program").is_none());
    assert!(!says(&h, "An external program needs separate permission"));
}

/// Save a real edit so a resource-saving handler is due.
fn try_save(h: &mut Harness<'_, Moonglow>) {
    let key = mg_resman::ResKey::parse("new_script", mg_core::ResType::NSS).unwrap();
    let edit = mg_edit::Edit::SetResource { key, data: Some(b"void main() {}\n".to_vec()) };
    h.state_mut()
        .actions
        .push(mg_ui::Action::Apply(mg_edit::Command::new("Add a Script", vec![edit])));
    settle(h);
    assert!(h.state().ws.as_ref().unwrap().is_modified());
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(h);
    assert!(h.state().ws.as_ref().unwrap().is_modified(), "save should still be held");
}

#[test]
fn a_refusal_holds_the_save_even_when_the_handler_fails() {
    let place = Place::new("ui-program-save-refusal");
    let at = place.dir.join("plugins/marker");
    place.write_script(&at);
    std::fs::write(
        at.join("plugin.cfg"),
        format!(
            r#"[plugin]
id = "{ID}"
name = "Marker"
version = "1"
api = "0.4"
license = "MIT"
[event]
id = "stop"
on = "resource-saving"
"#
        ),
    )
    .unwrap();
    std::fs::write(
        at.join("main.luau"),
        r#"local mg = require("@moonglow")
mg.on("stop",function(ctx)
    ctx.event:refuse("No new scripts")
    error("failed after refusing")
end)"#,
    )
    .unwrap();
    let mut h = place.window_with(None, vec![ID.to_string()]);
    try_save(&mut h);
    h.get_by_label("Not Saved");
    h.get_by_label_contains("No new scripts");
    assert!(h.query_by_label("Save Anyway").is_none());
}

#[test]
fn a_save_guard_losing_permission_is_reported_before_saving() {
    let place = Place::new("ui-program-save-permission");
    let at = place.dir.join("plugins/marker");
    place.write_program(&at, "sh");
    let file = at.join("plugin.cfg");
    let config =
        std::fs::read_to_string(&file).unwrap().replace("module-opened", "resource-saving");
    std::fs::write(file, config).unwrap();
    let mut h = place.window(None);
    h.state_mut().enable_plugin(ID, true);
    settle(&mut h);
    click(&mut h, ALLOW);
    assert!(on(&h));
    std::fs::write(place.programs(), "[broken").unwrap();
    try_save(&mut h);
    h.get_by_label("Before Saving");
    h.get_by_label_contains("permission to run");
    h.get_by_label("Save Anyway");
    assert!(!place.marker.exists());
}
