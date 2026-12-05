//! Other tiles shown in place of an area's own (`mg_ui::swaps`).

use crate::common::*;
use mg_ui::swaps::Swap;

/// The area's files, as their bytes.
fn files(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<Vec<u8>> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    [ResType::ARE, ResType::GIT]
        .map(|t| ws.doc(&ResKey::new(area, t)).unwrap().to_bytes().unwrap())
        .to_vec()
}

/// The text the frame just drawn put on the clipboard.
fn copied(h: &Harness<'_, Moonglow>) -> String {
    let find = |c: &egui::OutputCommand| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    };
    h.output().platform_output.commands.iter().find_map(find).expect("copied")
}

fn real(h: &Harness<'_, Moonglow>, area: ResRef, i: usize) -> Swap {
    Swap::of(&h.state().area_views[&area].model.as_ref().unwrap().tiles[i])
}

fn swap(h: &mut Harness<'_, Moonglow>, area: ResRef, i: usize, id: i64) {
    let was = real(h, area, i);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.swaps.set(i, was, Swap { id, turn: 1, ..was });
    settle(h);
}

fn set_tile(h: &mut Harness<'_, Moonglow>, area: ResRef, i: usize, id: i32, turn: i32) {
    let key = ResKey::new(area, ResType::ARE);
    let edits =
        [("Tile_ID", id), ("Tile_Orientation", turn)].map(|(label, n)| mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root().item("Tile_List", i),
            label: label.into(),
            value: Some(mg_gff::Value::Int(n)),
        });
    let command = mg_edit::Command::new("Tile", edits.to_vec());
    h.state_mut().actions.push(mg_ui::Action::Apply(command));
    settle(h);
}

/// How many pixels differ, of the middle of the window (the area's, its corner tile out of it).
fn differ(a: &image::RgbaImage, b: &image::RgbaImage) -> usize {
    let (w, h) = a.dimensions();
    assert_eq!((w, h), b.dimensions());
    let mut n = 0;
    for y in h / 4..h * 11 / 20 {
        for x in w * 3 / 10..w * 13 / 20 {
            let (p, q) = (a.get_pixel(x, y), b.get_pixel(x, y));
            n += usize::from((0..3).any(|c| p[c].abs_diff(q[c]) > 8));
        }
    }
    n
}

/// A swap is drawn as the tile really painted there is, and nothing of it
/// is in the area: its files, its undo, its model.
#[test]
fn another_tile_shows_as_if_painted_and_is_not_in_the_area() {
    let Some((mut h, area)) = area_harness("swaps-shown") else { return };
    h.state_mut().settings.no_grass = true;
    h.state_mut().settings.still_objects = true;
    settle(&mut h);
    // (The grid and the start's marker stand on the area's own ground.)
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    (view.grid, view.show_start) = (false, false);
    let i = h.state().area_views[&area].model.as_ref().unwrap().tiles.len() / 2 + 2;
    let was = files(&mut h, area);
    let before = real(&h, area, i);
    // (One out of the picture's middle, so that the bar is there throughout.)
    swap(&mut h, area, 0, 1);
    let plain = h.render().expect("render");
    const OTHER: i32 = 100;
    set_tile(&mut h, area, i, OTHER, 1);
    let painted = h.render().expect("render");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(differ(&plain, &h.render().expect("render")), 0, "undone");
    swap(&mut h, area, i, i64::from(OTHER));
    let shown = h.render().expect("render");
    if let Some(dir) = shot_dir("ui-swaps") {
        for (name, p) in [("plain", &plain), ("painted", &painted), ("shown", &shown)] {
            p.save(dir.join(format!("{name}.png"))).unwrap();
        }
    }
    assert!(differ(&plain, &shown) > 2000, "{}", differ(&plain, &shown));
    assert_eq!(differ(&painted, &shown), 0);
    assert_eq!(files(&mut h, area), was);
    assert_eq!(real(&h, area, i), before);
    // The tile under it set is the area's, and it shows over it.
    set_tile(&mut h, area, i, 2, 0);
    let over = h.render().expect("render");
    if let Some(dir) = shot_dir("ui-swaps-over") {
        over.save(dir.join("over.png")).unwrap();
        shown.save(dir.join("shown.png")).unwrap();
    }
    assert_eq!(differ(&shown, &over), 0, "over the tile set");
    assert_eq!(real(&h, area, i).id, 2);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(differ(&shown, &h.render().expect("render")), 0);
    // Hidden, the area's own; shown again; cleared.
    h.get_by_label("Show them").click();
    settle(&mut h);
    // (Off the box, whose tip shows over the view.)
    h.hover_at(egui::pos2(1.0, 1.0));
    h.run_steps(10);
    let hidden = h.render().expect("render");
    if let Some(dir) = shot_dir("ui-swaps-hidden") {
        hidden.save(dir.join("hidden.png")).unwrap();
        plain.save(dir.join("plain.png")).unwrap();
    }
    assert_eq!(differ(&plain, &hidden), 0, "hidden");
    h.get_by_label("2 other tiles hidden: not saved");
    // (Copied hidden as shown.)
    h.get_by_label("Copy as SetTileJson").click();
    h.step();
    assert!(copied(&h).contains("SetTileJson(oArea"));
    h.hover_at(egui::pos2(1.0, 1.0));
    h.run_steps(10);
    h.get_by_label("Show them").click();
    settle(&mut h);
    // (Off the box, whose tip shows over the view.)
    h.hover_at(egui::pos2(1.0, 1.0));
    h.run_steps(10);
    assert_eq!(differ(&shown, &h.render().expect("render")), 0, "shown again");
    h.get_by_label("Copy as SetTileJson").click();
    h.step();
    let copied = copied(&h);
    assert!(copied.contains("SetTileJson(oArea, jTiles, "), "{copied}");
    assert!(copied.contains(&format!("JsonInt({OTHER})")), "{copied}");
    // An object moved meanwhile moves in what is shown, as painted.
    let git = ResKey::new(area, ResType::GIT);
    let path = mg_edit::GffPath::root().item("WaypointList", 0);
    let edit = mg_edit::Edit::SetField {
        key: git,
        path,
        label: "XPosition".into(),
        value: Some(mg_gff::Value::Float(24.0)),
    };
    let command = mg_edit::Command::new("Move", vec![edit]);
    h.state_mut().actions.push(mg_ui::Action::Apply(command));
    settle(&mut h);
    let moved = h.render().expect("render");
    assert!(differ(&shown, &moved) > 20, "{}", differ(&shown, &moved));
    set_tile(&mut h, area, i, OTHER, 1);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.swaps.remove(i);
    settle(&mut h);
    assert_eq!(differ(&moved, &h.render().expect("render")), 0, "as painted");
    for _ in 0..2 {
        h.state_mut().actions.push(mg_ui::Action::Undo);
        settle(&mut h);
    }
    h.get_by_label("Clear").click();
    settle(&mut h);
    assert!(h.state().area_views[&area].swaps.is_empty());
    assert!(h.query_by_label("Show them").is_none());
    assert_eq!(files(&mut h, area), was);
    assert_eq!(h.state().area_views[&area].model.as_ref().unwrap().tiles.len(), 16);
}

/// While they show, nothing is painted; hidden, it is; the area resized,
/// they are gone and the log says so.
#[test]
fn the_tile_tools_are_refused_while_other_tiles_show() {
    let Some((mut h, area)) = area_harness("swaps-held") else { return };
    let was = files(&mut h, area);
    swap(&mut h, area, 9, 100);
    let cell = {
        let view = &h.state().area_views[&area];
        let t = &view.model.as_ref().unwrap().tiles[9];
        (t.column, t.row)
    };
    let step = |h: &mut Harness<'_, Moonglow>| {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.tile_mode = true;
        view.tile_selection = vec![cell];
        settle(h);
        let at = h.state().area_views[&area].model.as_ref().unwrap().tiles[9].position;
        h.hover_at(screen(h, area, at));
        h.run_steps(3);
        h.key_press(egui::Key::R);
        settle(h);
    };
    step(&mut h);
    assert_eq!(files(&mut h, area), was, "refused");
    // Tile Properties is off.
    let off = |h: &Harness<'_, Moonglow>| h.get_by_label("Defaults").accesskit_node().is_disabled();
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::TileProperties));
    settle(&mut h);
    assert!(off(&h));
    assert!(h.get_all_by_label_contains(mg_ui::swaps::HELD).next().is_some());
    h.state_mut().area_views.get_mut(&area).unwrap().swaps.show(false);
    settle(&mut h);
    assert!(!off(&h));
    step(&mut h);
    assert_ne!(files(&mut h, area), was, "painted with them hidden");
    h.state_mut().area_views.get_mut(&area).unwrap().swaps.show(true);
    // Read again: gone, and said so; as they are when it is laid out anew.
    close_tab(h.state_mut(), &Tab::Area(area));
    // (Until the closed area's scene is let go of, as a view not drawn
    // for a while is: `area_view::let_go_of_unseen`.)
    let started = std::time::Instant::now();
    while h.state().area_views.get(&area).is_some_and(|v| v.holds_scene()) {
        assert!(started.elapsed() < SETTLE_TIME, "the closed area's scene never let go of");
        h.step();
    }
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    settle(&mut h);
    assert!(h.state().area_views[&area].swaps.is_empty(), "read again");
    let told = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().filter(|(_, m)| m.contains("other tiles shown")).count()
    };
    assert_eq!(told(&h), 1);
    swap(&mut h, area, 9, 100);
    let key = ResKey::new(area, ResType::ARE);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let mut root = ws.doc(&key).unwrap().root.clone();
    let height = root.integer("Height").unwrap() as i32;
    let width = root.integer("Width").unwrap() as usize;
    root.set("Height", mg_gff::Value::Int(height - 1));
    let mut tiles = root.list("Tile_List").unwrap().to_vec();
    tiles.truncate(tiles.len() - width);
    let set = |label: &str, value| mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    let edits = vec![
        set("Height", mg_gff::Value::Int(height - 1)),
        set("Tile_List", mg_gff::Value::List(tiles)),
    ];
    let command = mg_edit::Command::new("Resize", edits);
    h.state_mut().actions.push(mg_ui::Action::Apply(command));
    settle(&mut h);
    assert!(h.state().area_views[&area].swaps.is_empty());
    assert_eq!(told(&h), 2);
}

/// By the tile's menu: the chooser, a tile clicked, turned and raised, and
/// the menu's Stop Showing. The module saved meanwhile has none of it.
#[test]
fn another_tile_is_chosen_from_the_tile_s_menu() {
    let Some((mut h, area)) = area_harness("swaps-chosen") else { return };
    let was = files(&mut h, area);
    let i = 10;
    let before = real(&h, area, i);
    let menu = |h: &mut Harness<'_, Moonglow>| {
        let at = h.state().area_views[&area].model.as_ref().unwrap().tiles[i].position;
        let at = screen(h, area, at + glam::Vec3::new(2.0, 2.0, 0.0));
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    };
    menu(&mut h);
    if let Some(dir) = shot_dir("ui-swaps-menu") {
        h.render().expect("render").save(dir.join("menu.png")).unwrap();
    }
    h.get_by_label("Show Another Tile…").click();
    settle(&mut h);
    h.run_steps(20);
    if let Some(dir) = shot_dir("ui-swaps-chooser") {
        h.render().expect("render").save(dir.join("chooser.png")).unwrap();
    }
    h.get_by_label("↺90°").click();
    settle(&mut h);
    let shown = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].swaps.get(i);
    assert_eq!(shown(&h), Some(Swap { turn: 1, ..before }));
    if let Some(dir) = shot_dir("ui-swaps-turned") {
        h.render().expect("render").save(dir.join("turned.png")).unwrap();
    }
    assert_eq!(files(&mut h, area), was);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    assert_eq!(files(&mut h, area), was, "saved");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    menu(&mut h);
    assert!(h.query_by_label("Shift Height…").is_none());
    h.get_by_label("Stop Showing").click();
    settle(&mut h);
    assert_eq!(shown(&h), None);
    // A tile of the pictures clicked: shown there, turned as the area's is.
    menu(&mut h);
    h.get_by_label("Show Another Tile…").click();
    settle(&mut h);
    let name = "ttr01_a03_01";
    h.get_all_by_label_contains(name).next().expect("its picture").click();
    settle(&mut h);
    assert_eq!(shown(&h), Some(Swap { id: 2, ..before }));
    assert_eq!(files(&mut h, area), was);
}

/// Another builder's area, read-only here, can show other tiles: nothing
/// of it is written.
#[test]
fn a_read_only_area_shows_other_tiles() {
    let Some((mut h, area)) = read_only_area_harness("swaps-ro") else { return };
    let was = files(&mut h, area);
    let at = h.state().area_views[&area].model.as_ref().unwrap().tiles[10].position;
    let at = screen(&h, area, at + glam::Vec3::new(2.0, 2.0, 0.0));
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(h.query_by_label("Shift Height…").is_none());
    h.get_by_label("Show Another Tile…").click();
    settle(&mut h);
    h.get_by_label("↺180°").click();
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].swaps.len(), 1);
    assert_eq!(files(&mut h, area), was);
}

/// The bar and the chooser at the narrowest and at twice the size, as
/// pictures to look at.
#[test]
fn the_bar_fits_a_narrow_view() {
    let Some((mut h, area)) = area_harness("swaps-bar") else { return };
    swap(&mut h, area, 9, 100);
    for (name, scale, w) in
        [("narrow-1", 1u16, 700.0), ("narrow-2", 2, 1400.0), ("wide-2", 2, 2800.0)]
    {
        h.state_mut().settings.ui_scale = Some(100 * scale);
        h.set_size(egui::vec2(w, 800.0 * f32::from(scale)));
        settle(&mut h);
        let room = h.ctx.content_rect();
        for label in ["Show them", "Copy as SetTile", "Clear"] {
            let at = h.get_by_label(label).rect();
            assert!(room.contains_rect(at), "{name}: {label} at {at:?} of {room:?}");
        }
        if let Some(dir) = shot_dir(&format!("ui-swaps-{name}")) {
            h.render().expect("render").save(dir.join("bar.png")).unwrap();
        }
        // (Its chooser, in the wide view at twice the size.)
        if name == "wide-2" {
            let at = screen(&h, area, glam::Vec3::new(15.0, 15.0, 0.0));
            h.hover_at(at);
            for pressed in [true, false] {
                h.event(egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            h.run_steps(3);
            h.get_by_label("Show Another Tile…").click();
            settle(&mut h);
            h.run_steps(20);
            h.get_by_label("↺90°");
            if let Some(dir) = shot_dir("ui-swaps-chooser-2") {
                h.render().expect("render").save(dir.join("chooser.png")).unwrap();
            }
        }
    }
}

/// A brush in hand shows and paints nothing while other tiles show.
#[test]
fn a_brush_waits_while_other_tiles_show() {
    let Some((mut h, area)) = area_harness("swaps-brush") else { return };
    swap(&mut h, area, 0, 100);
    let was = files(&mut h, area);
    h.state_mut().palette.tile_brush = Some(mg_ui::terrain_mode::TileBrush {
        tileset: "ttr01".parse().unwrap(),
        label: "Raise/Lower".into(),
        brush: mg_area::terrain::Brush::RaiseLower,
        target: None,
        exact: false,
    });
    let click = |h: &mut Harness<'_, Moonglow>| {
        let at = screen(h, area, glam::Vec3::new(20.0, 20.0, 0.0));
        h.hover_at(at);
        h.run_steps(3);
        let previewed = !h.state().area_views[&area].tile_preview.is_empty();
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        settle(h);
        previewed
    };
    assert!(!click(&mut h), "no preview");
    assert_eq!(files(&mut h, area), was, "nothing painted");
    h.state_mut().area_views.get_mut(&area).unwrap().swaps.show(false);
    assert!(click(&mut h), "previewed once hidden");
    assert_ne!(files(&mut h, area), was, "and painted");
}

/// Edit › Shift Height is refused in the same words while they show.
#[test]
fn shift_height_is_refused_while_other_tiles_show() {
    let Some((mut h, area)) = area_harness("swaps-shift") else { return };
    swap(&mut h, area, 9, 100);
    let was = files(&mut h, area);
    mg_ui::area_reshape::open_shift(h.state_mut(), area, Vec::new());
    settle(&mut h);
    let ok = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("OK").click();
        settle(h);
    };
    ok(&mut h);
    assert_eq!(files(&mut h, area), was);
    let refused = h.state().shift_height.as_ref().and_then(|d| d.refused.clone());
    assert_eq!(refused.as_deref(), Some(mg_ui::swaps::HELD));
    h.state_mut().area_views.get_mut(&area).unwrap().swaps.show(false);
    ok(&mut h);
    assert_ne!(files(&mut h, area), was, "shifted once hidden");
}

/// An object turned by E is drawn turned in every frame, the one after
/// its turn is made a command too.
#[test]
fn a_turn_made_a_command_shows_no_frame_of_the_old_facing() {
    let Some((mut h, area)) = area_harness("swaps-turn") else { return };
    h.state_mut().settings.no_grass = true;
    h.state_mut().settings.still_objects = true;
    h.state_mut().settings.no_turn_ring = true;
    swap(&mut h, area, 0, 100);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    (view.grid, view.show_start) = (false, false);
    view.selection = vec![(mg_area::ObjectKind::Waypoint, 0)];
    let at = screen(&h, area, glam::Vec3::new(14.0, 14.0, 0.0));
    h.hover_at(at);
    settle(&mut h);
    let before = h.render().expect("render");
    h.key_press(egui::Key::E);
    h.step();
    h.step();
    assert!(h.state().area_views[&area].key_turning());
    let turning = h.render().expect("render");
    assert!(differ(&before, &turning) > 5, "{}", differ(&before, &turning));
    let mut frames = 0;
    while h.state().area_views[&area].key_turning() {
        h.step();
        frames += 1;
        assert!(frames < 600, "made a command as the keys rest");
    }
    for n in 0..4 {
        assert_eq!(differ(&turning, &h.render().expect("render")), 0, "frame {n} after it");
        h.step();
    }
}
