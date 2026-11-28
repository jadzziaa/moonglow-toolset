//! Floating windows minimized to the Status Bar: a window's Minimize, the
//! chip it leaves (after the hints, before the counts), restored by the
//! chip, by opening a resource of it or a new script joining it; kept with
//! the module's layout, Reset Layout restoring them all; the chips folding
//! as the bar narrows; Close Window from a chip's menu asking first.

use crate::common::*;

/// The sample module with a 2DA of its own and two more scripts (`s01`,
/// `s02`).
fn module_in(dir: &std::path::Path) -> std::path::PathBuf {
    let path = sample_module(dir);
    let mut m = Module::open(&path).unwrap();
    m.set(
        ResKey::parse("mytable", ResType::TWODA).unwrap(),
        b"2DA V2.0\n\n   LABEL\n0  one\n".to_vec(),
    );
    for i in 1..=2 {
        let key = ResKey::parse(&format!("s{i:02}"), ResType::NSS).unwrap();
        m.set(key, b"void main() { }\n".to_vec());
    }
    m.save().unwrap();
    path
}

fn script(name: &str) -> Tab {
    Tab::Script(ResKey::parse(name, ResType::NSS).unwrap())
}

/// The window opened on `path`, editors in floating windows, the
/// open-tabs record in `kept`.
fn open_in(
    path: &std::path::Path,
    kept: &std::path::Path,
    size: egui::Vec2,
) -> Harness<'static, Moonglow> {
    let mut app = app_in(Mode::Floating, Vec::new());
    app.settings.no_last_area = true;
    app.open_tabs_dir = Some(kept.to_path_buf());
    app.open_module(path);
    let mut h = harness(app, size.x, size.y);
    settle(&mut h);
    h
}

/// A window of its own on a fresh copy of the module, and that copy.
fn opened(name: &str) -> (Harness<'static, Moonglow>, std::path::PathBuf) {
    let dir = mg_testkit::scratch_dir(name);
    let path = module_in(&dir);
    (open_in(&path, &dir.join("open-tabs"), egui::vec2(1400.0, 900.0)), path)
}

fn open(h: &mut Harness<'_, Moonglow>, tab: &Tab) {
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    settle(h);
}

/// The floating window `tab` is in.
fn surface(h: &Harness<'_, Moonglow>, tab: &Tab) -> egui_dock::SurfaceIndex {
    let path = h.state().dock.find_tab(tab).expect("open");
    assert!(!path.surface.is_main(), "{tab:?} in a window of its own");
    path.surface
}

/// The chips in the Status Bar, by their names ("Restore hello.nss"), left to
/// right; and a fold's "+N".
fn chips(h: &Harness<'_, Moonglow>) -> Vec<(String, egui::Rect)> {
    let bar = h.get_by_label("Status Bar");
    let mut found: Vec<(String, egui::Rect)> = (bar.query_all_by(|n| {
        n.label().is_some_and(|l| l.starts_with("Restore ") || l.contains("more minimized"))
    }))
    .map(|n| (n.accesskit_node().label().unwrap_or_default(), n.rect()))
    .collect();
    found.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    found
}

/// Where the window `surface` was last shown.
fn window_rect(h: &Harness<'_, Moonglow>, surface: egui_dock::SurfaceIndex) -> egui::Rect {
    // (Its first pane's: egui_dock keeps no rectangle of the window.)
    let leaves = h.state().dock.iter_leaves();
    leaves.filter(|(p, _)| p.surface == surface).map(|(_, l)| l.rect).next().expect("the window")
}

fn minimize(h: &mut Harness<'_, Moonglow>, tab: &Tab) {
    h.state_mut().actions.push(mg_ui::Action::MinimizeWindow(tab.clone(), true));
    settle(h);
}

/// A window's Minimize (on its bar, left of Maximize) hides it and leaves
/// a chip in the Status Bar, named for its tab in front, at the bar's
/// middle's right end; a click on the chip puts it back where it was, in
/// front, with the keys.
#[test]
fn a_window_minimized_comes_back_by_its_chip() {
    let (mut h, _) = opened("ui-minimize-chip");
    let hello = script("hello");
    open(&mut h, &hello);
    let window = surface(&h, &hello);
    let rect = window_rect(&h, window);
    assert!(chips(&h).is_empty());
    let minimizes = h.get_all_by_label("Minimize").count();
    assert_eq!(minimizes, 1, "one Minimize, on the window's bar");
    let at = h.get_by_label("Minimize").rect();
    let maximize = h.get_by_label("Maximize").rect();
    assert!(at.right() < maximize.left(), "left of Maximize: {at:?}, {maximize:?}");
    assert!((at.center().y - maximize.center().y).abs() < 0.5, "on its bar");
    h.get_by_label("Minimize").click();
    settle(&mut h);
    assert_eq!(h.state().minimized_windows(), std::slice::from_ref(&hello));
    assert!(h.query_by_label("Minimize").is_none(), "the window not shown");
    assert!(h.query_by_label("Maximize").is_none(), "nor its bar");
    let shown = chips(&h);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(shown[0].0, "Restore hello.nss");
    // (At the middle's right end: before the module's name.)
    let module = h.get_by_label("Status Bar").get_by_label_contains("sample").rect();
    assert!(shown[0].1.right() < module.left(), "before the counts and the name");
    assert!(shown[0].1.left() > module.left() - 300.0, "at the middle's right end: {shown:?}");
    assert_ne!(h.state().front_tab().as_ref(), Some(&hello), "the keys went to the middle");
    h.get_by_label("Restore hello.nss").click();
    settle(&mut h);
    assert!(h.state().minimized_windows().is_empty());
    assert!(chips(&h).is_empty(), "its chip gone");
    let back = window_rect(&h, window);
    assert!(
        (back.min - rect.min).length() < 1.0 && (back.size() - rect.size()).length() < 1.0,
        "{back:?} was {rect:?}"
    );
    assert_eq!(h.state().front_tab().as_ref(), Some(&hello), "in front, with the keys");
    h.get_by_label("Minimize");
}

/// The window comes back when a resource of it is opened again, and when
/// a new script opens while the scripts' window is minimized (it joins
/// it); the chip of a window of several tabs counts them, and its tip
/// names them.
#[test]
fn a_window_minimized_comes_back_when_its_resource_opens() {
    let (mut h, _) = opened("ui-minimize-open");
    let (s01, s02) = (script("s01"), script("s02"));
    open(&mut h, &s01);
    let window = surface(&h, &s01);
    minimize(&mut h, &s01);
    assert_eq!(h.state().minimized_windows(), std::slice::from_ref(&s01));
    open(&mut h, &s01);
    assert!(h.state().minimized_windows().is_empty(), "opened again: restored");
    minimize(&mut h, &s01);
    open(&mut h, &s02);
    assert_eq!(surface(&h, &s02), window, "the new script joins the scripts' window");
    assert!(h.state().minimized_windows().is_empty(), "and it comes back");
    minimize(&mut h, &s02);
    let chip = h.get_by_label("Restore s02.nss");
    assert_eq!(chip.accesskit_node().value().as_deref(), Some("2"), "its count");
    h.hover_at(chip.rect().center());
    for _ in 0..40 {
        h.run();
    }
    h.get_by_label_contains("Restore the window of s01.nss, s02.nss");
}

/// A window left minimized is kept so with the module's layout and opens
/// minimized again; View › Reset Layout restores every one.
#[test]
fn a_window_minimized_stays_so_and_reset_layout_restores_it() {
    let dir = mg_testkit::scratch_dir("ui-minimize-kept");
    let path = module_in(&dir);
    let kept = dir.join("open-tabs");
    let size = egui::vec2(1400.0, 900.0);
    let mut h = open_in(&path, &kept, size);
    let (hello, table) = (script("hello"), ResKey::parse("mytable", ResType::TWODA).unwrap());
    open(&mut h, &hello);
    let id = mg_ui::table_view::open_in_module(h.state_mut(), table).unwrap();
    settle(&mut h);
    let table = Tab::Table(id);
    assert_ne!(surface(&h, &hello), surface(&h, &table), "two windows");
    let at = window_rect(&h, surface(&h, &hello));
    minimize(&mut h, &hello);
    // The record: the window minimized, with its place and size.
    let closed = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::Close);
        settle(h);
        let text = std::fs::read_to_string(mg_ui::open_tabs::file(&kept, &path)).unwrap();
        let record: serde_json::Value = serde_json::from_str(&text).unwrap();
        let minimized: Vec<_> = (record["panes"].as_array().unwrap().iter())
            .filter(|p| p["minimized"] == true)
            .map(|p| (p["tabs"].clone(), p["rect"].clone()))
            .collect();
        assert_eq!(minimized.len(), 1, "{text}");
        assert_eq!(minimized[0].0, serde_json::json!(["script:hello.nss"]), "{text}");
        minimized[0].1.clone()
    };
    let rect = closed(&mut h);
    assert!(rect.is_array(), "its place kept: {rect}");
    drop(h);
    // Opened minimized again; closed again still minimized, never shown:
    // the same place kept.
    let mut h = open_in(&path, &kept, size);
    let opened = h.state().minimized_windows();
    assert_eq!(opened, std::slice::from_ref(&hello), "opened minimized again");
    assert_eq!(chips(&h).len(), 1);
    let again = closed(&mut h);
    let near = (again.as_array().unwrap().iter().zip(rect.as_array().unwrap()))
        .all(|(a, b)| (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 0.5);
    assert!(near, "kept as it was: {again} after {rect}");
    drop(h);
    let mut h = open_in(&path, &kept, size);
    h.get_by_label("Restore hello.nss").click();
    settle(&mut h);
    let back = window_rect(&h, surface(&h, &hello));
    assert!((back.min - at.min).length() < 2.0, "where it was: {back:?}, {at:?}");
    assert!((back.size() - at.size()).length() < 2.0, "at its size: {back:?}, {at:?}");
    minimize(&mut h, &hello);
    // Both minimized; Reset Layout restores them.
    let table = h.state().dock.iter_all_tabs().find(|(_, t)| matches!(t, Tab::Table(_)));
    let table = table.map(|(_, t)| t.clone()).expect("the table back");
    minimize(&mut h, &table);
    assert_eq!(h.state().minimized_windows().len(), 2);
    menu_command(&mut h, "View", "Reset Layout");
    settle(&mut h);
    assert!(h.state().minimized_windows().is_empty(), "Reset Layout restores them");
    assert!(chips(&h).is_empty());
}

/// As the bar narrows the chips give way after the hints: their words
/// first (icons alone, the names kept for a screen reader), then those
/// beyond the room folded into "+N", whose menu restores them.
#[test]
fn the_chips_fold_as_the_bar_narrows() {
    let (mut h, _) = opened("ui-minimize-fold");
    let (hello, s01) = (script("hello"), script("s01"));
    open(&mut h, &hello);
    // (Two windows: the scripts' (s01 joins hello's) and the table's.)
    let id = mg_ui::table_view::open_in_module(
        h.state_mut(),
        ResKey::parse("mytable", ResType::TWODA).unwrap(),
    )
    .unwrap();
    settle(&mut h);
    let table = Tab::Table(id);
    open(&mut h, &s01);
    minimize(&mut h, &hello);
    minimize(&mut h, &table);
    let wide = chips(&h);
    assert_eq!(wide.len(), 2, "{wide:?}");
    assert!(wide.iter().all(|(_, r)| r.width() > 40.0), "with their words: {wide:?}");
    // Narrower: icons alone.
    let mut icons = None;
    let mut folded = None;
    for width in (200..=900).rev().step_by(10) {
        h.set_size(egui::vec2(width as f32, 900.0));
        settle(&mut h);
        let shown = chips(&h);
        let narrower = shown.iter().zip(&wide).all(|((_, r), (_, w))| r.width() < w.width() - 15.0);
        if icons.is_none() && shown.len() == 2 && narrower {
            icons = Some(width);
        }
        if shown.iter().any(|(name, _)| name.contains("more minimized")) {
            folded = Some((width, shown));
            break;
        }
    }
    let icons = icons.expect("icons alone at some width");
    let (fold_at, shown) = folded.expect("folded at some width");
    assert!(fold_at < icons, "words, then icons, then +N: {icons}, {fold_at}");
    // The fold's menu restores a window.
    let more = shown.iter().find(|(n, _)| n.contains("more minimized")).unwrap().0.clone();
    h.get_by_label(&more).click();
    settle(&mut h);
    let before = h.state().minimized_windows().len();
    let item = h.get_all_by_role(egui::accesskit::Role::Button).find(|n| {
        n.accesskit_node().label().is_some_and(|l| l == "mytable.2da" || l == "hello.nss")
    });
    item.expect("a window's row in the fold's menu").click();
    settle(&mut h);
    assert_eq!(h.state().minimized_windows().len(), before - 1, "restored from the menu");
}

/// Close Window from a chip's menu closes the window's tabs as its Close
/// does, asking first where a tab has unsaved changes (the window brought
/// back, as the question is of it).
#[test]
fn close_window_from_a_chip_asks_first() {
    let (mut h, _) = opened("ui-minimize-close");
    let key = ResKey::parse("mytable", ResType::TWODA).unwrap();
    let id = mg_ui::table_view::open_in_module(h.state_mut(), key).unwrap();
    settle(&mut h);
    let table = Tab::Table(id);
    minimize(&mut h, &table);
    let name = chips(&h).first().expect("its chip").0.clone();
    let said = h.get_by_label(&name).accesskit_node().description();
    assert_ne!(said.as_deref(), Some("Modified"), "no dot");
    h.get_by_label(&name).click_secondary();
    settle(&mut h);
    h.get_by_label("Close Window").click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&table).is_none(), "nothing unsaved: closed");
    assert!(chips(&h).is_empty());
    // With a change: asked.
    let id = mg_ui::table_view::open_in_module(h.state_mut(), key).unwrap();
    settle(&mut h);
    let table = Tab::Table(id);
    h.state_mut().tables.iter_mut().find(|t| t.id == id).unwrap().edit.add_rows(1);
    minimize(&mut h, &table);
    let name = chips(&h).first().expect("its chip").0.clone();
    let said = h.get_by_label(&name).accesskit_node().description();
    assert_eq!(said.as_deref(), Some("Modified"), "its unsaved dot");
    h.get_by_label(&name).click_secondary();
    settle(&mut h);
    h.get_by_label("Close Window").click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&table).is_some(), "asks first");
    assert!(h.state().minimized_windows().is_empty(), "the window back while asked");
    h.get_all_by_label("Don't Save").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&table).is_none());
}

/// A minimized window keeps its chip (at the least its fold) at every
/// width the bar has room for it, beside an area's counts and a script's
/// live error, which is still shown whole where the others can give way.
#[test]
fn a_minimized_window_keeps_its_chip_beside_counts_and_an_error() {
    let dir = mg_testkit::scratch_dir("ui-minimize-error");
    let path = sample_module(&dir);
    let mut app = app_in(Mode::Tabs, Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let area = Tab::Area(ResRef::from_str("start").unwrap());
    app.actions.push(mg_ui::Action::OpenTab(area.clone()));
    let hello = script("hello");
    app.actions.push(mg_ui::Action::OpenTab(hello.clone()));
    let mut h = harness(app, 1600.0, 800.0);
    settle(&mut h);
    // (The script's live error, the file not found without a game, as
    // status_hints.rs has it.)
    let error = "Found as you type: hello.nss(1): ERROR: FILE NOT FOUND";
    let drawn = |h: &Harness<'_, Moonglow>, w: &str| {
        h.get_by_label("Status Bar").query_by_label(w).is_some()
    };
    assert!(drawn(&h, error), "the error whole");
    let _ = h.state_mut().dock.add_window(vec![Tab::Plugins]);
    settle(&mut h);
    minimize(&mut h, &Tab::Plugins);
    assert_eq!(chips(&h).len(), 1, "{:?}", chips(&h));
    assert!(drawn(&h, error), "the error still whole beside the chip");
    for width in (500..=1600).rev().step_by(20) {
        h.set_size(egui::vec2(width as f32, 800.0));
        settle(&mut h);
        assert_eq!(chips(&h).len(), 1, "at {width} beside the error");
    }
}

/// [`a_minimized_window_keeps_its_chip_beside_counts_and_an_error`]
/// beside an area's counts (the area's harness: with the game).
#[test]
fn a_minimized_window_keeps_its_chip_beside_an_area_s_counts() {
    let Some((mut h, _)) = area_ui_harness("ui-minimize-counts") else { return };
    let _ = h.state_mut().dock.add_window(vec![Tab::Plugins]);
    settle(&mut h);
    minimize(&mut h, &Tab::Plugins);
    let counts = |h: &Harness<'_, Moonglow>| {
        h.get_by_label("Status Bar").query_by_label_contains("objects").is_some()
    };
    assert!(counts(&h), "the area's counts");
    let mut counts_gone = None;
    for width in (220..=1160).rev().step_by(60) {
        h.set_size(egui::vec2(width as f32, 950.0));
        settle(&mut h);
        assert_eq!(chips(&h).len(), 1, "at {width} beside the counts");
        if counts_gone.is_none() && !counts(&h) {
            counts_gone = Some(width);
        }
    }
    assert!(counts_gone.is_some(), "narrow enough for the counts to go, the chip kept");
}
