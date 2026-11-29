//! Area Properties' sky box as pictures (RulesOfOverwatch's ask): Select
//! Sky Box, each skyboxes.2da row as a picture of its sky; OK, a double
//! click or Enter give it to the area (and to those edited with it) as
//! one edit; Cancel and Escape leave it as it was.

use crate::common::*;

/// The area's `SkyBox`.
fn sky_box(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Option<i64> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.integer("SkyBox")
}

/// Visual's Sky Box Gallery…, opened: Select Sky Box.
fn open_picker(h: &mut Harness<'_, Moonglow>) {
    click_in_sight(h, "Gallery…");
    settle(h);
    assert!(h.query_by_label("Select Sky Box").is_some(), "Select Sky Box open");
}

/// The cell of Select Sky Box named `name` (a skyboxes.2da label).
fn cell<'a>(h: &'a Harness<'_, Moonglow>, name: &'a str) -> egui_kittest::Node<'a> {
    h.get_by(|n| n.label().as_deref() == Some(name) && n.data().position_in_set().is_some())
}

/// Until every picture in sight is made (or 60 s have passed).
fn pictures_made(h: &mut Harness<'_, Moonglow>) {
    let started = std::time::Instant::now();
    loop {
        h.run_steps(1);
        let t = &h.state().thumbnails;
        if t.waiting() == 0 && t.kept() >= 6 {
            break;
        }
        assert!(started.elapsed().as_secs() < 60, "the pictures made in time");
    }
    settle(h);
}

/// Select Sky Box on an area: its rows as pictures (the game's six skies
/// and none), the one the area has chosen; a click and OK give the area
/// another, one edit that Undo takes back; a double click gives it at
/// once; Cancel and Escape leave it; (None) gives none. Writes the
/// window and the area's view under the sky given to
/// `target/test-output/screens/` (`select-sky-box.png`,
/// `sky-box-in-the-area-*.png`).
#[test]
fn select_sky_box_gives_the_area_its_sky() {
    let Some((mut h, area)) = area_harness("sky-box-gallery") else { return };
    h.set_size(egui::vec2(1400.0, 900.0));
    settle(&mut h);
    area_click(&mut h, "Area Properties");
    h.get_by_label("Visual").click();
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area).unwrap_or(0), 0);
    open_picker(&mut h);
    let (_, count) = {
        let g = h.get_by(|n| {
            n.role() == egui::accesskit::Role::List && n.label().as_deref() == Some("Sky Boxes")
        });
        (g.rect(), g.accesskit_node().data().size_of_set().unwrap_or(0))
    };
    assert_eq!(count, 7, "(None) and the game's six");
    h.get_by_label("7 sky boxes");
    for name in ["(None)", "Grass_Clear", "Grass_Storm", "Desert_Clear", "Winter_Clear", "Black"] {
        cell(&h, name);
    }
    assert!(
        cell(&h, "(None)").accesskit_node().is_selected() == Some(true),
        "the area's own chosen"
    );
    pictures_made(&mut h);
    let out = mg_testkit::test_output().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    cell(&h, "Grass_Clear").click();
    settle(&mut h);
    pictures_made(&mut h);
    h.render().expect("render").save(out.join("select-sky-box.png")).unwrap();
    // The one chosen at each time of day, beside the grid: its picture
    // and the time under it.
    for time in ["Dawn", "Day", "Dusk", "Night"] {
        let images = h
            .query_all_by_label(time)
            .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Image)
            .count();
        assert_eq!(images, 1, "{time}");
    }
    assert_eq!(sky_box(&mut h, area).unwrap_or(0), 0, "nothing given before OK");
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert!(h.query_by_label("Select Sky Box").is_none(), "OK closes it");
    assert_eq!(sky_box(&mut h, area), Some(1));
    let undo = h.state().ws.as_ref().unwrap().can_undo();
    assert!(undo.is_some_and(|u| u.contains("Sky box")), "one edit: {undo:?}");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area).unwrap_or(0), 0, "Undo takes it back");
    // A double click gives it at once.
    open_picker(&mut h);
    let at = cell(&h, "Winter_Clear").rect().center();
    double_click_now(&mut h, at);
    settle(&mut h);
    assert!(h.query_by_label("Select Sky Box").is_none(), "a double click closes it");
    assert_eq!(sky_box(&mut h, area), Some(4));
    // Cancel and Escape leave it.
    open_picker(&mut h);
    assert!(cell(&h, "Winter_Clear").accesskit_node().is_selected() == Some(true));
    cell(&h, "Black").click();
    settle(&mut h);
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area), Some(4), "Cancel leaves it");
    open_picker(&mut h);
    cell(&h, "Black").click();
    settle(&mut h);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.query_by_label("Select Sky Box").is_none(), "Escape closes it");
    assert_eq!(sky_box(&mut h, area), Some(4), "Escape leaves it");
    // The keys: Home goes to (None), Enter gives it.
    open_picker(&mut h);
    h.key_press(egui::Key::Home);
    settle(&mut h);
    assert!(cell(&h, "(None)").accesskit_node().is_selected() == Some(true), "the keys choose");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(h.query_by_label("Select Sky Box").is_none(), "Enter is OK");
    assert_eq!(sky_box(&mut h, area), Some(0), "(None) gives none");
    // The area under Grass_Clear, its camera low: the sky as the picture
    // shows it.
    open_picker(&mut h);
    let at = cell(&h, "Grass_Clear").rect().center();
    double_click_now(&mut h, at);
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area), Some(1));
    close_tab(h.state_mut(), &Tab::AreaProperties(area));
    settle(&mut h);
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) =
            (glam::Vec3::new(20.0, 20.0, 0.0), std::f32::consts::PI, 0.12, 20.0);
    }
    // (And under the desert's and winter's skies, set as Undo would.)
    for (row, name) in [(1u8, "grass_clear"), (3, "desert_clear"), (4, "winter_clear")] {
        if row != 1 {
            let edit = mg_edit::Edit::SetField {
                key: ResKey::new(area, ResType::ARE),
                path: mg_edit::GffPath::root(),
                label: "SkyBox".into(),
                value: Some(mg_gff::Value::Byte(row)),
            };
            let command = mg_edit::Command::new("Sky", vec![edit]);
            h.state_mut().actions.push(mg_ui::Action::Apply(command));
        }
        for _ in 0..60 {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let shot = out.join(format!("sky-box-in-the-area-{name}.png"));
        h.render().expect("render").save(shot).unwrap();
    }
}

/// Two areas edited together whose skies differ: OK on the first one's
/// own sky still gives it to both, one edit, which one Undo takes back
/// from both.
#[test]
fn select_sky_box_gives_areas_edited_together_one_sky() {
    use mg_module::new::{AreaSpec, add_area};
    let Some(mut h) = game_harness("sky-box-together") else { return };
    let first = ResRef::from_str("start").unwrap();
    let second = {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let spec = AreaSpec {
            name: "Second".into(),
            tileset: ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        let ws = app.ws.as_mut().unwrap();
        add_area(&mut ws.module, &game, &spec, &mut fastrand::Rng::with_seed(5)).unwrap()
    };
    let set = |area: ResRef, v: u8| mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::ARE),
        path: mg_edit::GffPath::root(),
        label: "SkyBox".into(),
        value: Some(mg_gff::Value::Byte(v)),
    };
    let edits = vec![set(first, 4), set(second, 1)];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Skies", edits)));
    h.run();
    h.set_size(egui::vec2(1400.0, 900.0));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreasProperties(vec![first, second])));
    settle(&mut h);
    h.get_all_by_label("Visual").last().unwrap().click();
    settle(&mut h);
    open_picker(&mut h);
    assert!(
        cell(&h, "Winter_Clear").accesskit_node().is_selected() == Some(true),
        "the first's own"
    );
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert_eq!((sky_box(&mut h, first), sky_box(&mut h, second)), (Some(4), Some(4)));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!((sky_box(&mut h, first), sky_box(&mut h, second)), (Some(4), Some(1)));
}

/// Select Sky Box from the least window to a wide one, at each text
/// size: OK and Cancel whole inside the window, the grid whole across.
#[test]
fn select_sky_box_holds_from_least_to_greatest_width() {
    for zoom in [1.0_f32, 1.5] {
        let Some(mut h) = game_harness("sky-box-sweep") else { return };
        let area = ResRef::from_str("start").unwrap();
        h.state_mut().settings.ui_scale = Some((zoom * 100.0).round() as u16);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
        settle(&mut h);
        h.get_all_by_label("Visual").last().unwrap().click();
        settle(&mut h);
        for points in [560.0_f32, 900.0, 1600.0] {
            let what = format!("{points} points wide at {zoom}");
            h.set_size(egui::vec2(points, 720.0) * zoom);
            h.run_steps(3);
            settle(&mut h);
            open_picker(&mut h);
            let screen = h.ctx.content_rect();
            let lowest = |h: &Harness<'_, Moonglow>, n: &str| {
                (h.query_all_by_label(n).map(|n| n.rect()))
                    .max_by(|a, b| a.bottom().total_cmp(&b.bottom()))
                    .unwrap_or_else(|| panic!("{what}: no {n}"))
            };
            let (ok, cancel) = (lowest(&h, "OK"), lowest(&h, "Cancel"));
            for (n, r) in [("OK", ok), ("Cancel", cancel)] {
                assert!(screen.contains_rect(r), "{what}: {n} {r:?} cut in {screen:?}");
            }
            let grid = h
                .get_by(|n| {
                    n.role() == egui::accesskit::Role::List
                        && n.label().as_deref() == Some("Sky Boxes")
                })
                .rect();
            assert!(
                grid.left() >= screen.left() - 1.0 && grid.right() <= cancel.right() + 1.0,
                "{what}: its grid {grid:?} cut (Cancel {cancel:?})"
            );
            h.key_press(egui::Key::Escape);
            settle(&mut h);
        }
    }
}
