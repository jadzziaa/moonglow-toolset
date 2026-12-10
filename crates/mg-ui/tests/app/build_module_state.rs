//! Build › Build Module remembers its check boxes and Advanced Controls
//! (BR90, GitHub issue 67): kept as each is changed, however the window
//! is left, for every module, and through the settings into the next run,
//! as Aurora keeps them in its `nwtoolset.ini`.

use crate::common::*;
use egui::accesskit::{Role, Toggled};

/// Opens Build › Build Module from the menu bar.
fn open_build(h: &mut Harness<'_, Moonglow>) {
    h.get_by_label("Build").click();
    h.run_steps(2);
    h.get_by_label("Build Module…").click();
    h.run_steps(2);
    assert!(h.state().build.is_some(), "the window is open");
}

/// The check box `label` of the window is ticked.
fn ticked(h: &Harness<'_, Moonglow>, label: &str) -> bool {
    let node = h.get_by_role_and_label(Role::CheckBox, label);
    node.accesskit_node().toggled() == Some(Toggled::True)
}

fn click_box(h: &mut Harness<'_, Moonglow>, label: &str) {
    h.get_by_role_and_label(Role::CheckBox, label).click();
    h.run_steps(2);
}

/// The choices this test makes: Unused on, Missing Resources' Doors off,
/// Compile's Creature CR off, Advanced Controls open.
fn change(h: &mut Harness<'_, Moonglow>) {
    assert!(!ticked(h, "Unused") && ticked(h, "Missing Resources") && ticked(h, "Compile"));
    assert!(h.query_by_label("Creature CR").is_none(), "Advanced Controls closed at first");
    click_box(h, "Unused");
    click_box(h, "Advanced Controls");
    click_box(h, "Doors");
    click_box(h, "Creature CR");
}

/// The window shows the choices [`change`] made.
fn shows_change(h: &Harness<'_, Moonglow>) {
    assert!(ticked(h, "Advanced Controls"), "Advanced Controls open again");
    assert!(ticked(h, "Unused") && ticked(h, "Missing Resources") && ticked(h, "Compile"));
    assert!(!ticked(h, "Doors") && ticked(h, "Placeables"), "Doors alone off");
    assert!(!ticked(h, "Creature CR") && ticked(h, "Palettes"), "Creature CR alone off");
}

/// Closed with Done, or with its title row's Close, and opened again: the
/// window shows what was chosen, kept in the settings at once.
#[test]
fn build_module_opens_again_with_its_choices() {
    let dir = mg_testkit::scratch_dir("ui-build-state");
    let mut app = app_with(Vec::new());
    app.open_module(&sample_module(&dir));
    let mut h = harness(app, 1200.0, 1000.0);
    h.run();
    open_build(&mut h);
    change(&mut h);
    // (Kept as made, before the window is left: Aurora writes each click.)
    let kept = h.state().settings.build_module.clone();
    assert!(kept.advanced && kept.unused && !kept.compile_cr);
    assert_eq!(kept.missing_off, ["Doors".to_string()].into());
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(2);
    assert!(h.state().build.is_none(), "Done closed it");
    open_build(&mut h);
    shows_change(&h);
    // Left by its title row's Close, a change kept as well.
    click_box(&mut h, "Compile");
    let window = h.get_by_label("Build Module").rect();
    let close = (h.get_by_label("Build Module").query_all_by_label("Close"))
        .find(|n| n.rect().top() < window.top() + 28.0)
        .expect("the title row's Close");
    close.click();
    h.run_steps(2);
    assert!(h.state().build.is_none(), "Close closed it");
    assert!(!h.state().settings.build_module.compile);
    open_build(&mut h);
    assert!(!ticked(&h, "Compile") && ticked(&h, "Unused"));
}

/// The choices saved with the settings, and read by the next run, which
/// opens another module: one set for every module.
#[test]
fn build_module_choices_are_kept_into_the_next_run_for_every_module() {
    let dir = mg_testkit::scratch_dir("ui-build-state-next-run");
    for sub in ["a", "b"] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
    }
    let mut app = app_with(Vec::new());
    app.open_module(&sample_module(&dir.join("a")));
    let mut h = harness(app, 1200.0, 1000.0);
    h.run();
    open_build(&mut h);
    change(&mut h);
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(2);
    // Saved as the desktop app saves (eframe's file, a map of keys to RON).
    let file = dir.join("app.ron");
    let map: std::collections::HashMap<String, String> =
        [("moonglow-settings".to_string(), h.state().settings.saved_text())].into_iter().collect();
    std::fs::write(&file, ron::to_string(&map).unwrap()).unwrap();
    let read = mg_ui::Settings::read_eframe(&file, "moonglow-settings");
    assert!(read.unread.is_empty() && read.unreadable.is_none(), "{:?}", read.problem());
    let mut app = Moonglow::with_settings(read.settings, Box::new(NoDialogs::default()));
    let other = sample_module(&dir.join("b"));
    app.open_module(&other);
    let mut h = harness(app, 1200.0, 1000.0);
    h.run();
    assert_eq!(h.state().module_path().as_deref(), Some(other.as_path()));
    open_build(&mut h);
    shows_change(&h);
}
