//! The area view's toolbar rework (`docs/area-toolbar-rework-proposal.md`,
//! the owner's rulings TB-1 to TB-8 of 2026-12-08): a right-click on the
//! header gives the menu of the control under the pointer (TB-3); every
//! header toggle is a command that Quick Open finds by its name and by
//! Aurora's, and that a key given in Options › Keyboard runs and its tip
//! names (TB-6); Focus Selection and View the Whole Area by the compass
//! (TB-7); the first-run card shows once by itself and again from the
//! Help menu (TB-8).

use crate::common::*;
use mg_ui::area_view::controls::{Toggle, aurora_of_key};

/// The menu's row `name` (a button or a check box in a menu).
fn menu_has(h: &Harness<'_, Moonglow>, name: &str) -> bool {
    h.query_all_by_label(name).next().is_some()
}

fn hidden(h: &Harness<'_, Moonglow>) -> Vec<String> {
    h.state().settings.hidden_area_tools.clone()
}

/// The header item `name`'s rectangle, from the header's record.
fn item_rect(h: &Harness<'_, Moonglow>, name: &str) -> egui::Rect {
    h.get_by_label(AREA_HEADER).get_by_label(name).rect()
}

/// A right-click on Grid gives Grid's menu: its squares, Hide Grid and
/// Customize Header…; Hide Grid hides it. On Fog: Hide Fog. On a shelf
/// tool: Hide Paint. On the row where no control is: Customize Header…
/// and Show Every Control, which gives every control back. Customize
/// Header… opens Options on the Area page at its Header section.
#[test]
fn a_right_click_on_the_header_gives_the_control_s_menu() {
    let Some((mut h, _)) = area_ui_harness("toolbar-right-click") else { return };
    // (Wide: Lighting and Overlays unfolded, Grid and Fog on the row.)
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("Grid").click_secondary();
    h.run_steps(3);
    for row in ["Hide Grid", "Customize Header…", "10 m", "1 m"] {
        assert!(menu_has(&h, row), "Grid's menu: {row}");
    }
    h.get_by_label("Hide Grid").click();
    settle(&mut h);
    assert!(hidden(&h).iter().any(|n| n == "Grid"), "{:?}", hidden(&h));
    assert!(h.get_by_label(AREA_HEADER).query_by_label("Grid").is_none(), "Grid hidden");
    // Fog.
    h.get_by_label(AREA_HEADER).get_by_label("Fog").click_secondary();
    h.run_steps(3);
    assert!(menu_has(&h, "Hide Fog") && menu_has(&h, "Customize Header…"), "Fog's menu");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // A tool on the shelf.
    h.get_by_label("Area tools").get_by_label("Paint").click_secondary();
    h.run_steps(3);
    assert!(menu_has(&h, "Hide Paint"), "Paint's menu");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // The row where no control is: between the tools and Show.
    let row = mg_uikit::header::records(&h.ctx, AREA_HEADER)[0].row;
    let header = h.get_by_label(AREA_HEADER);
    let left = header.get_by_label("Stick to Ground").rect().right();
    let right = header.get_by_label("Show").rect().left();
    let empty = egui::pos2((left + right) * 0.5, row.center().y);
    let over = |h: &Harness<'_, Moonglow>| {
        h.get_by_label(AREA_HEADER)
            .query_all(egui_kittest::kittest::by())
            .filter(|n| n.accesskit_node().bounding_box().is_some())
            .any(|n| n.rect().contains(empty) && n.accesskit_node().label().is_some())
    };
    assert!(!over(&h), "no control at the row's middle");
    h.hover_at(empty);
    h.run_steps(1);
    h.event(egui::Event::PointerButton {
        pos: empty,
        button: egui::PointerButton::Secondary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.event(egui::Event::PointerButton {
        pos: empty,
        button: egui::PointerButton::Secondary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(3);
    assert!(menu_has(&h, "Customize Header…"), "the row's menu");
    h.get_by_label("Show Every Control").click();
    settle(&mut h);
    assert!(hidden(&h).is_empty(), "every control back: {:?}", hidden(&h));
    assert!(h.get_by_label(AREA_HEADER).query_by_label("Grid").is_some(), "Grid back");
    // Customize Header…: Options, on the Area page.
    h.get_by_label(AREA_HEADER).get_by_label("Fog").click_secondary();
    h.run_steps(3);
    h.get_by_label("Customize Header…").click();
    settle(&mut h);
    let options = h.state().options.as_ref().expect("Options open");
    assert_eq!(options.page, mg_ui::OptionsPage::Area);
    // (Its list: every control under its heading, Grid among them.)
    h.get_by_label("Show Every Control");
}

/// The context menu's key on a header control with the keyboard gives its
/// menu, the rows a right click on it gives, under it, its first row with
/// the keyboard; Escape gives the keyboard back to the control. A tool on
/// the shelf the same, and Grid its own menu.
#[test]
fn the_context_menu_s_key_on_a_header_control_gives_its_menu() {
    use crate::menu_groups::{focused_label, press_menu_key};
    let Some((mut h, _)) = area_ui_harness("toolbar-menu-key") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let rows = |h: &Harness<'_, Moonglow>, last: &str| menu_items(h, last);
    for (group, name) in [(AREA_HEADER, "Fog"), ("Area tools", "Paint")] {
        h.get_by_label(group).get_by_label(name).click_secondary();
        h.run_steps(3);
        let hide = format!("Hide {name}");
        let clicked = rows(&h, &hide);
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        for menu in [false, true] {
            h.get_by_label(group).get_by_label(name).focus();
            h.run_steps(2);
            press_menu_key(&mut h, menu);
            assert_eq!(rows(&h, &hide), clicked, "{name}, menu key {menu}");
            assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
            let first = h.query_all_by_label(&clicked[0]).find(in_menu).unwrap().rect();
            let control = h.get_by_label(group).get_by_label(name).rect();
            assert!((first.top() - control.bottom()).abs() < 12.0, "{first:?} {control:?}");
            h.key_press(egui::Key::Escape);
            settle(&mut h);
            assert!(!menu_has(&h, &hide), "closed");
            assert_eq!(focused_label(&h).as_deref(), Some(name), "the keyboard back");
        }
    }
    // Grid's own menu (its squares; a press held opens it too).
    for menu in [false, true] {
        h.get_by_label(AREA_HEADER).get_by_label("Grid").focus();
        h.run_steps(2);
        press_menu_key(&mut h, menu);
        assert!(menu_has(&h, "Hide Grid") && menu_has(&h, "1 m"), "Grid's menu, menu key {menu}");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(!menu_has(&h, "1 m"), "closed");
        assert_eq!(focused_label(&h).as_deref(), Some("Grid"), "the keyboard back");
    }
}

/// Every header toggle is found in Quick Open's commands by its name, and
/// by Aurora's where Aurora had one; Select Tiles and Terrain by Aurora's
/// Select Terrain and Paint Terrain too.
#[test]
fn quick_open_finds_each_header_toggle_by_both_names() {
    let Some((mut h, _)) = area_ui_harness("toolbar-quick-open") else { return };
    h.set_size(egui::vec2(1600.0, 800.0));
    settle(&mut h);
    let mut looked = 0;
    let mut find = |h: &mut Harness<'_, Moonglow>, typed: &str, name: &str| {
        command_palette(h, &typed.to_lowercase());
        let rows = quick_open_rows(h);
        assert!(
            rows.iter().any(|r| r == name || r.starts_with(name)),
            "{typed}: {name} in {rows:?}"
        );
        h.key_press(egui::Key::Escape);
        settle(h);
        looked += 1;
    };
    for toggle in Toggle::all() {
        let name = toggle.name();
        find(&mut h, &name, &name);
        if let Some(aurora) = toggle.aurora() {
            find(&mut h, aurora, &name);
        }
    }
    for cmd in mg_ui::keys::Cmd::ALL {
        if let Some(aurora) = aurora_of_key(cmd) {
            find(&mut h, aurora, cmd.name());
        }
    }
    assert!(looked > Toggle::all().len(), "{looked} looked for");
}

/// A header toggle has no key at first; one given it (as Options ›
/// Keyboard gives one) runs it, and its tip names it.
#[test]
fn a_key_given_a_header_toggle_runs_it_and_its_tip_names_it() {
    let Some((mut h, area)) = area_ui_harness("toolbar-toggle-key") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let id = Toggle::Grid.id();
    assert!(h.state().keymap.label_of(&id, &h.ctx).is_empty(), "no key at first");
    let key =
        egui::KeyboardShortcut::new(egui::Modifiers::CTRL | egui::Modifiers::ALT, egui::Key::G);
    h.state_mut().keymap.set_of(&id, vec![key]);
    settle(&mut h);
    let was = h.state().area_views[&area].grid;
    h.key_press_modifiers(egui::Modifiers::CTRL | egui::Modifiers::ALT, egui::Key::G);
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].grid, !was, "the key turns the grid");
    let label = h.state().keymap.label_of(&id, &h.ctx);
    let grid = item_rect(&h, "Grid");
    let tip = tip_at(&mut h, grid).unwrap_or_default();
    assert!(tip.contains(&format!("({label})")), "Grid's tip names {label}: {tip}");
}

/// Focus Selection by the compass looks at the selected object, grayed
/// with none; View the Whole Area backs the camera out over the whole
/// area, wherever it was.
#[test]
fn focus_selection_and_view_the_whole_area_by_the_compass() {
    let Some((mut h, area)) = area_harness("toolbar-compass") else { return };
    settle(&mut h);
    let compass = |h: &Harness<'_, Moonglow>, name: &str| {
        h.get_by_label("Compass").get_by_label(name).rect().center()
    };
    // (Grayed with nothing selected: a click does nothing.)
    let before = h.state().area_views[&area].orbit.unwrap().target;
    let at = compass(&h, "Focus Selection");
    h.get_by_label("Compass").get_by_label("Focus Selection").click();
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].orbit.unwrap().target, before, "grayed: {at:?}");
    // A waypoint selected.
    let place = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        let w = &git.root.list("WaypointList").expect("a waypoint")[0];
        glam::Vec2::new(w.float("XPosition").unwrap(), w.float("YPosition").unwrap())
    };
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        v.selection = vec![(mg_area::ObjectKind::Waypoint, 0)];
        v.orbit.as_mut().unwrap().target = glam::Vec3::new(place.x + 12.0, place.y + 12.0, 0.0);
    }
    h.run_steps(2);
    h.get_by_label("Compass").get_by_label("Focus Selection").click();
    h.run_steps(3);
    let after = h.state().area_views[&area].orbit.unwrap().target;
    assert!((after.truncate() - place).length() < 0.5, "at the waypoint {place}: {after}");
    // View the Whole Area: the same camera from anywhere.
    let mut overviews = Vec::new();
    for (target, distance) in [(glam::Vec3::new(1.0, 1.0, 0.0), 2.0), (after, 5.0)] {
        {
            let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
            (o.target, o.distance) = (target, distance);
        }
        h.run_steps(2);
        h.get_by_label("Compass").get_by_label("View the Whole Area").click();
        h.run_steps(3);
        let o = h.state().area_views[&area].orbit.unwrap();
        assert!(o.distance > distance, "backed out: {} from {distance}", o.distance);
        overviews.push((o.target, o.distance));
    }
    assert!(
        (overviews[0].0 - overviews[1].0).length() < 1e-3
            && (overviews[0].1 - overviews[1].1).abs() < 1e-3,
        "one camera over the whole area: {overviews:?}"
    );
}

/// The first-run card: shown over the first area opened, once (kept in
/// the settings as seen once shown); Got It closes it and it does not
/// come back by itself, in this area or another; Help › Area View Tour
/// shows it again. Without first-run cards (the tests' windows) it never
/// shows by itself.
#[test]
fn the_first_run_card_shows_once_and_again_from_help() {
    // (The card lies over the drawn view: the window with its 3D view.)
    let Some((mut h, area)) = area_harness("toolbar-first-run") else { return };
    settle(&mut h);
    assert!(h.query_by_label("Area View Tour").is_none(), "no card without first-run cards");
    assert!(!h.state().settings.area_tour_seen);
    h.state_mut().first_run_cards = true;
    settle(&mut h);
    h.get_by_label("Area View Tour");
    assert!(h.state().settings.area_tour_seen, "kept as seen as it shows");
    assert_eq!(h.state().area_tour, Some(area));
    h.get_by_label("Got It").click();
    settle(&mut h);
    assert!(h.query_by_label("Area View Tour").is_none(), "Got It closes it");
    // (Never twice by itself: a while later, and with the settings read
    // again by a new window.)
    for _ in 0..3 {
        h.run_steps(2);
        assert!(h.query_by_label("Area View Tour").is_none(), "not again by itself");
    }
    // Help › Area View Tour.
    menu_command(&mut h, "Help", "Area View Tour");
    settle(&mut h);
    h.get_by_label("Area View Tour");
    h.get_by_label("Got It").click();
    settle(&mut h);
    assert!(h.query_by_label("Area View Tour").is_none());
}
