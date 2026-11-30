//! Remove from List (GitHub issue 56): a module taken off Recent Modules,
//! on the Welcome page (a row's menu, the Delete key) and in File › Recent
//! Modules, its files left alone.

use crate::common::*;
use std::path::{Path, PathBuf};

type H = Harness<'static, Moonglow>;

/// The label of the Welcome page's row of `path`.
fn label(path: &Path) -> String {
    let name = path.file_name().unwrap().to_string_lossy();
    let file = path.extension().is_some_and(|e| e == "mod");
    format!("{name}{} in ", if file { "" } else { "/" })
}

/// A window with no module open and `recent` on its list, each opened
/// once, with an area.
fn window(recent: &[PathBuf]) -> H {
    let mut app = app_with(Vec::new());
    for p in recent.iter().rev() {
        app.settings.remember(p);
        app.settings.remember_area(p, "start");
    }
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    h
}

/// A folder of `n` modules that are not there.
fn gone(n: usize) -> Vec<PathBuf> {
    (0..n).map(|i| PathBuf::from(format!("/srv/nwn/modules/gone{i}.mod"))).collect()
}

fn recent(h: &H) -> Vec<PathBuf> {
    h.state().settings.recent.clone()
}

fn press(h: &mut H, key: egui::Key) {
    h.key_press(key);
    settle(h);
}

/// Which row of `paths` has the keyboard.
fn focused(h: &H, paths: &[PathBuf]) -> Option<usize> {
    (0..paths.len())
        .find(|i| h.query_by_label_contains(&label(&paths[*i])).is_some_and(|n| n.is_focused()))
}

/// A row's menu opened by a right click, and Remove from List chosen.
fn remove_on_page(h: &mut H, path: &Path) {
    h.get_by_label_contains(&label(path)).click_secondary();
    settle(h);
    h.get_by_label("Remove from List").click();
    settle(h);
}

/// File › Recent Modules › Remove from List, open (with a module open: the
/// page's heading is named as the menu's entry is).
fn open_submenu(h: &mut H) {
    for name in ["File", "Recent Modules", "Remove from List"] {
        h.get_by_label(name).click();
        settle(h);
    }
}

/// The page's menu: a folder project that is gone and a `.mod` that is
/// gone, taken off with what was kept beside them; nothing opened, the
/// rest left.
#[test]
fn a_row_s_menu_removes_a_missing_module() {
    let mut paths = gone(2);
    paths.push(PathBuf::from("/srv/nwn/projects/gone-project"));
    let mut h = window(&paths);
    for i in [2, 0] {
        remove_on_page(&mut h, &paths[i]);
        let s = &h.state().settings;
        assert!(!s.recent.contains(&paths[i]));
        assert!(!s.recent_opened.contains_key(&paths[i]));
        assert!(s.last_area(&paths[i]).is_none() && s.recent_areas(&paths[i]).is_empty());
        assert!(h.query_by_label_contains(&label(&paths[i])).is_none(), "its row is gone");
    }
    assert_eq!(recent(&h), [paths[1].clone()]);
    assert_eq!(h.state().settings.last_area(&paths[1]), Some("start"));
    assert!(h.state().ws.is_none());
    remove_on_page(&mut h, &paths[1]);
    assert!(h.query_by_label_contains("No module opened yet").is_some());
}

/// A row's menu by the keyboard: Enter on its entry removes, though a
/// menu has the keys.
#[test]
fn a_row_s_menu_takes_enter() {
    let paths = gone(2);
    let mut h = window(&paths);
    h.get_by_label_contains(&label(&paths[0])).click_secondary();
    settle(&mut h);
    h.get_by_label("Remove from List").focus();
    settle(&mut h);
    press(&mut h, egui::Key::Enter);
    assert_eq!(recent(&h), paths[1..]);
}

/// Delete takes off the row with the keyboard, which goes to the next
/// row, and from the last to the one before; with Shift, Ctrl or Alt it
/// does nothing.
#[test]
fn delete_removes_the_row_with_the_keys_and_goes_to_the_next() {
    let paths = gone(4);
    let mut h = window(&paths);
    h.get_by_label_contains(&label(&paths[1])).focus();
    settle(&mut h);
    for modifiers in [egui::Modifiers::SHIFT, egui::Modifiers::CTRL, egui::Modifiers::ALT] {
        h.key_press_modifiers(modifiers, egui::Key::Delete);
        settle(&mut h);
        assert_eq!(recent(&h), paths, "{modifiers:?}");
    }
    press(&mut h, egui::Key::Delete);
    assert_eq!(recent(&h), [0, 2, 3].map(|i| paths[i].clone()));
    assert_eq!(focused(&h, &paths), Some(2), "the next row");
    press(&mut h, egui::Key::Delete);
    assert_eq!(focused(&h, &paths), Some(3));
    press(&mut h, egui::Key::Delete);
    assert_eq!(recent(&h), [paths[0].clone()]);
    assert_eq!(focused(&h, &paths), Some(0), "after the last, the one before");
    press(&mut h, egui::Key::Delete);
    assert!(recent(&h).is_empty());
    press(&mut h, egui::Key::Delete);
}

/// Delete with the keyboard elsewhere, the pointer over a row or not,
/// removes nothing: no row with the keys, a button of the page with them,
/// a text field, or a dialog over a row that has them.
#[test]
fn delete_anywhere_else_removes_nothing() {
    let paths = gone(2);
    let mut h = window(&paths);
    let row = h.get_by_label_contains(&label(&paths[0])).rect().center();
    h.hover_at(row);
    press(&mut h, egui::Key::Delete);
    assert_eq!(recent(&h), paths, "no keys");
    h.get_by_label("New Module…").focus();
    settle(&mut h);
    press(&mut h, egui::Key::Delete);
    assert_eq!(recent(&h), paths, "on a button");
    // Quick Open's field, and its words cut by it.
    h.get_by_label_contains(&label(&paths[0])).focus();
    settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::P);
    settle(&mut h);
    h.event(egui::Event::Text("ab".into()));
    settle(&mut h);
    press(&mut h, egui::Key::ArrowLeft);
    press(&mut h, egui::Key::Delete);
    assert_eq!(recent(&h), paths, "in a text field");
    press(&mut h, egui::Key::Escape);
    // A row with the keys under About.
    h.get_by_label_contains(&label(&paths[0])).focus();
    settle(&mut h);
    h.state_mut().about = true;
    settle(&mut h);
    press(&mut h, egui::Key::Delete);
    assert_eq!(recent(&h), paths, "under a dialog");
}

/// The menu's: the list and the paths named, one taken off, the module
/// open grayed with the reason; it is not a step to undo, changes nothing
/// of the module, and no file is touched. Opened again, it is back.
#[test]
fn the_menu_removes_all_but_the_module_open() {
    let dir = mg_testkit::scratch_dir("ui-recent-remove-menu");
    let open = sample_module(&dir);
    let other = dir.join("other.mod");
    std::fs::copy(&open, &other).unwrap();
    let bytes = std::fs::read(&other).unwrap();
    let mut h = window(&[open.clone(), other.clone()]);
    h.state_mut().actions.push(mg_ui::Action::OpenModule(open.clone()));
    settle(&mut h);
    open_submenu(&mut h);
    let names = [&open, &other].map(|p| p.display().to_string());
    let of = |h: &H, name: &str| {
        // (The list's own row, then the submenu's.)
        assert_eq!(h.get_all_by_label(name).count(), 2, "{name}");
        h.get_all_by_label(name).last().unwrap().accesskit_node().is_disabled()
    };
    assert!(of(&h, &names[0]) && !of(&h, &names[1]));
    let at = h.get_all_by_label(&names[0]).last().unwrap().rect().center();
    h.hover_at(at);
    settle(&mut h);
    assert!(h.query_by_label("This module is open").is_some(), "its tip");
    h.get_all_by_label(&names[1]).last().unwrap().click();
    settle(&mut h);
    assert_eq!(recent(&h), std::slice::from_ref(&open));
    assert_eq!(h.state().module_path(), Some(open.clone()), "nothing else opened");
    let ws = h.state().ws.as_ref().unwrap();
    assert!(!ws.is_modified() && ws.can_undo().is_none());
    assert_eq!(std::fs::read(&other).unwrap(), bytes);
    assert!(h.query_all_by_label("Remove from List").next().is_none(), "the menus close");
    h.state_mut().actions.push(mg_ui::Action::OpenModule(other.clone()));
    settle(&mut h);
    assert_eq!(recent(&h), [other, open]);
}

/// The menu's by the keyboard, two submenus deep.
#[test]
fn the_menu_removes_by_the_keyboard() {
    let paths = gone(2);
    let mut h = window(&paths);
    press(&mut h, egui::Key::F10);
    press(&mut h, egui::Key::R);
    press(&mut h, egui::Key::ArrowRight);
    // (The list, its first row the keys'; up, round the end, is the last.)
    h.get_by_label(&paths[0].display().to_string());
    press(&mut h, egui::Key::ArrowUp);
    press(&mut h, egui::Key::ArrowRight);
    press(&mut h, egui::Key::ArrowDown);
    press(&mut h, egui::Key::Enter);
    assert_eq!(recent(&h), [paths[0].clone()]);
    assert!(h.state().ws.is_none());
}

/// The Welcome page beside an open module: its row can't be removed, by
/// the menu or by Delete.
#[test]
fn the_page_keeps_the_module_open() {
    let dir = mg_testkit::scratch_dir("ui-recent-remove-open");
    let open = sample_module(&dir);
    let mut h = window(&[open.clone(), gone(1)[0].clone()]);
    h.state_mut().actions.push(mg_ui::Action::OpenModule(open.clone()));
    settle(&mut h);
    h.state_mut().dock.push_to_focused_leaf(Tab::Welcome);
    settle(&mut h);
    h.get_by_label_contains(&label(&open)).click_secondary();
    settle(&mut h);
    let entry = h.get_by_label("Remove from List");
    assert!(entry.accesskit_node().is_disabled());
    let at = entry.rect().center();
    h.hover_at(at);
    settle(&mut h);
    assert!(h.query_by_label("This module is open").is_some(), "its tip");
    press(&mut h, egui::Key::Escape);
    h.get_by_label_contains(&label(&open)).focus();
    settle(&mut h);
    press(&mut h, egui::Key::Delete);
    assert!(recent(&h).contains(&open));
    remove_on_page(&mut h, &gone(1)[0]);
    assert_eq!(recent(&h), [open]);
}

/// A module deleted since: choosing it opens nothing and leaves it on the
/// list, with no question of removing it (the log says why).
#[test]
fn a_missing_module_chosen_stays_on_the_list() {
    let paths = gone(1);
    let mut h = window(&paths);
    h.get_by_label_contains(&label(&paths[0])).click();
    settle(&mut h);
    assert!(h.state().ws.is_none());
    assert_eq!(recent(&h), paths);
    assert!(h.query_by_label("Remove from List").is_none());
}
