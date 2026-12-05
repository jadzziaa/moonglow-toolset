//! Pictures to look at: ignored tests that write a view's picture
//! (`cargo test -p mg-ui --test app -- --ignored look_`).

use crate::common::*;

/// A screenshot of terrain mode (`target/test-output/screens/terrain.png`),
/// for looking at: `cargo test -p mg-ui --test app terrain_screen -- --ignored`.
#[test]
#[ignore]
fn terrain_screen() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("terrain-screen") else { return };
    show_palette(h.state_mut());
    h.run_steps(3);
    // (The palette's Tiles button, not its heading.)
    (h.get_all_by_label("Tiles")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button))
    .expect("the Tiles button")
    .click();
    h.run_steps(2);
    let click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
    };
    for (brush, at) in [
        ("Water", [10.0, 20.0]),
        ("Water", [10.0, 30.0]),
        ("Trees", [30.0, 30.0]),
        ("Raise/Lower", [40.0, 30.0]),
    ] {
        h.get_by_label(brush).click();
        h.run_steps(2);
        click(&mut h, Vec3::new(at[0], at[1], 0.0));
    }
    h.get_by_label("Road").click();
    h.run_steps(2);
    let from = screen(&h, area, Vec3::new(7.0, 5.0, 0.0));
    h.hover_at(from);
    press(&h, from, true, egui::Modifiers::NONE);
    for x in [10.0, 15.0, 20.0, 22.0] {
        h.hover_at(screen(&h, area, Vec3::new(x, 5.0, 0.0)));
        h.run_steps(1);
    }
    let to = screen(&h, area, Vec3::new(22.0, 5.0, 0.0));
    press(&h, to, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.get_by_label("Water").click();
    h.run_steps(2);
    h.hover_at(screen(&h, area, Vec3::new(20.0, 20.0, 0.0)));
    h.run_steps(4);
    let dir = mg_testkit::scratch_dir("screens-terrain");
    let image = h.render().expect("render");
    let out = dir.parent().unwrap().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    image.save(out.join("terrain.png")).unwrap();
}

/// The Tiles palette's brush over the area with the game's shaders on: the
/// tiles it would lay, see-through, drawn by the same shaders as the
/// area's (the owner's report on 3.1.0: they were Moonglow's own). Writes
/// `target/test-output/screens/tile-brush-shaders.png`; run by hand.
#[test]
#[ignore]
fn look_tile_brush_with_game_shaders() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("tile-brush-shaders") else { return };
    h.state_mut().settings.game_shaders = Some(true);
    show_palette(h.state_mut());
    h.run_steps(3);
    // (The palette's Tiles button, not its heading.)
    (h.get_all_by_label("Tiles")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button))
    .expect("the Tiles button")
    .click();
    h.run_steps(2);
    h.get_by_label("Water").click();
    h.run_steps(2);
    // Water laid at one corner, and the brush over the opposite one: the
    // laid tiles and the brush's beside them.
    let at = screen(&h, area, Vec3::new(10.0, 10.0, 0.0));
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(4);
    h.hover_at(screen(&h, area, Vec3::new(30.0, 30.0, 0.0)));
    // (The game's programs are made as they are first asked for.)
    for _ in 0..120 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let out = mg_testkit::scratch_dir("screens-tile-brush").parent().unwrap().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    h.render().expect("render").save(out.join("tile-brush-shaders.png")).unwrap();
    // A brush of solid tiles (ground and cut-out trees): what is solid of
    // them lays its depth first.
    h.get_by_label("Trees").click();
    h.run_steps(2);
    h.hover_at(screen(&h, area, Vec3::new(30.0, 30.0, 0.0)));
    for _ in 0..80 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    h.render().expect("render").save(out.join("tile-brush-shaders-trees.png")).unwrap();
    // The same at a slant, its trees standing over its ground.
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.pitch, o.distance) = (Vec3::new(30.0, 30.0, 0.0), 0.55, 22.0);
    }
    h.run_steps(4);
    h.hover_at(screen(&h, area, Vec3::new(30.0, 30.0, 0.0)));
    for _ in 0..80 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    h.render().expect("render").save(out.join("tile-brush-shaders-slant.png")).unwrap();
}

/// Gallery pictures of water with the game's shaders on, beside the area
/// view's water (a builder's report on 3.1.4: a gallery's water was
/// sometimes Moonglow's, sometimes the game's): water laid in the area,
/// the Tiles palette's Gallery of ttr01's water tiles, then the
/// Placeable Gallery's fountains. Writes `gallery-water-tiles.png` and
/// `gallery-water-placeables.png` to `target/test-output/screens/`; run
/// by hand.
#[test]
#[ignore]
fn look_gallery_water_with_game_shaders() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("gallery-water") else { return };
    h.set_size(egui::vec2(1400.0, 900.0));
    h.state_mut().set_game_shaders(true);
    h.state_mut().settings.palette_gallery = true;
    h.state_mut().settings.gallery_tile = Some(160);
    show_palette(h.state_mut());
    h.run_steps(3);
    // (The palette's Tiles button, not its heading.)
    (h.get_all_by_label("Tiles")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button))
    .expect("the Tiles button")
    .click();
    h.run_steps(2);
    h.get_by_label("Water").click();
    h.run_steps(2);
    for at in [Vec3::new(10.0, 10.0, 0.0), Vec3::new(20.0, 10.0, 0.0)] {
        let at = screen(&h, area, at);
        h.hover_at(at);
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
        h.run_steps(4);
    }
    h.hover_at(egui::pos2(5.0, 5.0));
    // The water tiles (`b`: water and grass, and all water) as pictures.
    h.state_mut().palette.filter = "ttr01_b".into();
    let wait = |h: &mut Harness<'static, Moonglow>| {
        for _ in 0..600 {
            h.run_steps(1);
            let game = h.state().viewport.as_ref().unwrap().renderer.drawn.game_pending;
            if h.state().thumbnails.waiting() == 0 && game == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(4);
    };
    wait(&mut h);
    let out = mg_testkit::scratch_dir("screens-gallery-water").parent().unwrap().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    h.render().expect("render").save(out.join("gallery-water-tiles.png")).unwrap();
    h.state_mut().actions.push(mg_ui::Action::PlaceableGallery);
    h.run_steps(5);
    h.state_mut().placeable_gallery.as_mut().unwrap().filter = "fountain".into();
    wait(&mut h);
    h.render().expect("render").save(out.join("gallery-water-placeables.png")).unwrap();
}

/// The area view past the area's north edge, the Tile Border off (black,
/// as Aurora draws it) and on (the tileset's edge tiles, as the client
/// draws them): `MG_TILESET` (ttr01), with the game's shaders. Writes
/// `tile-border-<tileset>-off.png` and `-on.png` to
/// `target/test-output/screens/`; run by hand.
#[test]
#[ignore]
fn look_tile_border() {
    use glam::Vec3;
    let tileset = std::env::var("MG_TILESET").unwrap_or_else(|_| "ttr01".into());
    let Some((mut h, area)) = area_harness_on("tile-border", &tileset, None) else { return };
    h.set_size(egui::vec2(1400.0, 900.0));
    h.state_mut().set_game_shaders(true);
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) =
            (Vec3::new(20.0, 34.0, 0.0), -std::f32::consts::FRAC_PI_2, 0.45, 42.0);
    }
    let out = mg_testkit::scratch_dir("screens-tile-border").parent().unwrap().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    for on in [false, true] {
        h.state_mut().settings.tile_border = on;
        for _ in 0..200 {
            h.run_steps(1);
            let r = &h.state().viewport.as_ref().unwrap().renderer;
            if r.drawn.game_pending == 0 && r.drawn.textures_pending == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(4);
        let name = format!("tile-border-{tileset}-{}.png", if on { "on" } else { "off" });
        h.render().expect("render").save(out.join(name)).unwrap();
    }
}

/// A look at Options › Area's marks: a door's orientation arrow and an
/// encounter's spawn point posts. Writes
/// `target/test-output/ui-area-marks/marks.png`; run by hand.
#[test]
#[ignore]
fn area_marks_screen() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("marks") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let game = h.state().game.as_deref().unwrap();
    let read = |r: &str, t: ResType| {
        Gff::read(&game.resman.get(&ResKey::parse(r, t).unwrap()).unwrap()).unwrap()
    };
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let door = instance(
        &placing,
        ResType::UTD,
        &read("nw_door_normal", ResType::UTD).root,
        Placement { position: [15.0, 15.0, 0.0], rotation: 0.6 },
        &[],
    )
    .unwrap();
    let outline = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]];
    let mut enc = instance(
        &placing,
        ResType::UTE,
        &read("nw_giantevil", ResType::UTE).root,
        Placement { position: [25.0, 25.0, 0.0], rotation: 0.0 },
        &outline,
    )
    .unwrap();
    let spawn = |x: f32, y: f32| {
        let mut s = mg_gff::Struct::new(2);
        for (l, v) in [("X", x), ("Y", y), ("Z", 0.0), ("Orientation", 0.0)] {
            s.set(l, mg_gff::Value::Float(v));
        }
        s
    };
    enc.set("SpawnPointList", mg_gff::Value::List(vec![spawn(24.0, 24.0), spawn(26.0, 26.0)]));
    let edits = vec![
        mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Door List".into(),
            index: 0,
            item: door,
        },
        mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Encounter List".into(),
            index: 0,
            item: enc,
        },
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("place", edits)));
    h.run_steps(5);
    let dir = mg_testkit::scratch_dir("ui-area-marks");
    h.render().expect("render").save(dir.join("marks.png")).unwrap();
}

#[test]
#[ignore = "a look at items lying in an area (MG_ITEMS=resref,resref…)"]
fn look_items_placed() {
    use glam::Vec3;
    let items = std::env::var("MG_ITEMS")
        .unwrap_or_else(|_| "nw_it_mpotion001,nw_ashsw001,nw_wswss001,nw_cloth001".into());
    let Some((mut h, area)) = area_harness("items-placed") else { return };
    h.set_size(egui::vec2(1500.0, 1000.0));
    h.run_steps(10);
    for (i, name) in items.split(',').enumerate() {
        h.state_mut().palette.selected = ResKey::parse(name.trim(), ResType::UTI);
        let at = screen(&h, area, Vec3::new(12.0 + 1.5 * i as f32, 14.0, 0.0));
        h.hover_at(at);
        h.run_steps(2);
        press(&h, at, true, egui::Modifiers::NONE);
        press(&h, at, false, egui::Modifiers::NONE);
        h.run_steps(4);
    }
    h.state_mut().palette.selected = None;
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection.clear();
    if let Some(o) = view.orbit.as_mut() {
        o.target = Vec3::new(15.0, 14.0, 0.3);
        (o.distance, o.yaw, o.pitch) = (4.5, -1.57, 0.6);
    }
    h.run_steps(20);
    let dir = mg_testkit::scratch_dir("ui-items-placed");
    h.render().expect("render").save(dir.join("a.png")).unwrap();
}

#[test]
#[ignore = "a count of the particles a blueprint shows in an area (MG_BP=resref.utc)"]
fn look_particles_of() {
    use glam::Vec3;
    let Ok(bp) = std::env::var("MG_BP") else { return };
    let Some((mut h, area)) = area_harness("particles-of") else { return };
    h.run_steps(10);
    let (name, ext) = bp.split_once('.').unwrap();
    let restype = if ext == "utc" { ResType::UTC } else { ResType::UTP };
    h.state_mut().palette.selected = ResKey::parse(name, restype);
    let at = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(60);
    eprintln!("PARTICLES {bp}: {}", h.state().area_views[&area].particles_shown);
}

#[test]
#[ignore = "a look at some appearances' pictures"]
fn look_gallery_pictures() {
    let Some((mut h, _area)) = area_harness("gallery-look") else { return };
    h.state_mut().settings.gallery_tile = Some(220);
    h.state_mut().actions.push(mg_ui::Action::PlaceableGallery);
    h.run_steps(5);
    h.state_mut().placeable_gallery.as_mut().unwrap().filter =
        std::env::var("MG_FILTER").unwrap_or_default();
    h.run_steps(60);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-gallery-look").join("look.png")).unwrap();
}

#[test]
#[ignore = "a look at tiles' source lights (torches' flames)"]
fn look_source_lights() {
    let Some((mut h, area)) = area_harness_on("look-flames", "tic01", Some(0)) else { return };
    let key = ResKey::new(area, ResType::ARE);
    let tiles = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&key).unwrap().root.list("Tile_List").unwrap().len()
    };
    let edits = (0..tiles)
        .flat_map(|i| {
            ["Tile_SrcLight1", "Tile_SrcLight2"].map(|label| mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root().item("Tile_List", i),
                label: label.into(),
                value: Some(mg_gff::Value::Byte(1)),
            })
        })
        .collect();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Flames", edits)));
    h.run_steps(10);
    let dir = mg_testkit::scratch_dir("ui-source-lights");
    for (i, yaw) in [0.0f32, 1.57, std::f32::consts::PI, 4.71].into_iter().enumerate() {
        h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(mg_ui::area_view::Orbit {
            target: glam::Vec3::new(15.0, 15.0, 1.5),
            yaw,
            pitch: 0.35,
            distance: 14.0,
        });
        h.run_steps(30);
        h.render().expect("render").save(dir.join(format!("look-{i}.png"))).unwrap();
    }
}

#[test]
#[ignore = "a look at the palette's gallery of items"]
fn look_item_gallery() {
    let Some((mut h, _area)) = area_harness("gallery-items") else { return };
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Item;
        (p.tiles, p.custom) = (false, false);
        p.filter = std::env::var("MG_FILTER").unwrap_or_else(|_| "shield".into());
    }
    h.state_mut().settings.palette_gallery = true;
    h.run_steps(60);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-gallery-items").join("look.png")).unwrap();
}

#[test]
#[ignore = "a look at the Creature Wizard's Appearance page"]
fn look_creature_wizard_appearance() {
    let Some((mut h, _area)) = area_harness("cw-look") else { return };
    let mut w = mg_ui::creature_wizard::CreatureWizard::default();
    (w.page, w.race, w.appearance) = (3, Some(6), 6);
    w.classes = vec![(4, 1)];
    w.appearance_find = std::env::var("MG_FILTER").unwrap_or_default();
    h.state_mut().creature_wizard = Some(w);
    h.run_steps(40);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-cw-look").join("look.png")).unwrap();
}

#[test]
#[ignore = "a look at a game's item, viewed: its parts as pictures, read-only"]
fn look_viewed_item() {
    let Some((mut h, _area)) = area_harness("viewed-item-look") else { return };
    let name = std::env::var("MG_ITEM").unwrap_or_else(|_| "nw_wswls001".into());
    if std::env::var("MG_SCREEN").is_ok() {
        h.set_size(egui::vec2(1920.0, 1080.0));
        h.run_steps(3);
    }
    if let Ok(w) = std::env::var("MG_WIDTH") {
        let w: u32 = w.parse().unwrap();
        h.set_size(egui::vec2(w as f32 + 500.0, 900.0));
        h.state_mut().settings.window_sizes.push(("item".into(), [w, 700]));
        h.run_steps(3);
    }
    let key = ResKey::parse(&name, ResType::UTI).unwrap();
    {
        let app = h.state_mut();
        let data = app.game.as_ref().unwrap().resman.get(&key).unwrap();
        app.ws.as_mut().unwrap().view(key, mg_gff::Gff::read(&data).unwrap());
        app.blueprint_pages.insert((key, mg_edit::GffPath::root()), "Appearance");
        app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    }
    h.run_steps(20);
    if std::env::var("MG_FEMALE").is_ok() {
        h.get_by_label("Female").click();
        h.run_steps(10);
    }
    if let Ok(w) = std::env::var("MG_RESIZE") {
        let path = h.state().dock.find_tab(&Tab::Blueprint(key)).unwrap();
        let state = h.state_mut().dock.get_window_state_mut(path.surface).unwrap();
        state.set_size(egui::vec2(w.parse().unwrap(), 700.0));
        h.run_steps(20);
    }
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-viewed-item-look").join("look.png")).unwrap();
}

#[test]
#[ignore = "a look at the palette's Gallery of waypoints, by their flags"]
fn look_marker_gallery() {
    let Some((mut h, _area)) = area_harness("marker-gallery-look") else { return };
    h.state_mut().settings.palette_gallery = true;
    {
        let p = &mut h.state_mut().palette;
        p.kind = mg_module::palette::BlueprintKind::Waypoint;
        (p.tiles, p.custom) = (false, false);
        p.filter = std::env::var("MG_FILTER").unwrap_or_else(|_| "a".into());
    }
    h.run_steps(60);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-marker-gallery-look").join("waypoints.png")).unwrap();
}

#[test]
#[ignore = "a look at the grid from the area's edge, low"]
fn look_grid_from_the_edge() {
    let Some((mut h, area)) = area_harness("grid-look") else { return };
    let dir = mg_testkit::scratch_dir("ui-grid-look");
    for (name, pitch) in [("low", 0.08), ("mid", 0.4), ("high", 1.2)] {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.yaw, o.pitch, o.distance) = (-1.57, pitch, 45.0);
        h.run_steps(5);
        let img = h.render().expect("render");
        img.save(dir.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
#[ignore = "a look at a wide fog placeable in the area view"]
fn look_fog_placeable() {
    use mg_edit::{Command, Edit, GffPath};
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("fog-look") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let row: u32 = std::env::var("MG_ROW").ok().and_then(|r| r.parse().ok()).unwrap_or(15601);
    let fog = {
        let game = h.state().game.clone().unwrap();
        let key = ResKey::parse("x3_plc_mist", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let at = Placement { position: [20.0, 20.0, 0.0], rotation: 0.0 };
        let mut fog = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        fog.set("Appearance", mg_gff::Value::Dword(row));
        fog.set("Static", mg_gff::Value::Byte(1));
        fog
    };
    let placed = Edit::InsertItem {
        key: git,
        path: GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: fog,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Setup", vec![placed])));
    h.run_steps(240);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-fog-look").join("look.png")).unwrap();
}

#[test]
#[ignore = "a look at a builder's tileset group (MG_TEST_USER, MG_TILESET, MG_GROUP)"]
fn look_custom_group() {
    use glam::Vec3;
    let tileset = std::env::var("MG_TILESET").unwrap_or_else(|_| "testing".into());
    let group = std::env::var("MG_GROUP").unwrap_or_else(|_| "Volcano - Path 1".into());
    let Some((mut h, area)) = area_harness_on("custom-group-look", &tileset, None) else { return };
    h.set_size(egui::vec2(1500.0, 1000.0));
    show_palette(h.state_mut());
    h.run_steps(3);
    palette_type(&mut h, "Tiles");
    h.run_steps(2);
    // (The palette's own Expand All: the one to the right.)
    let expand = h
        .query_all_by_label("Expand All")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .rect()
        .center();
    h.hover_at(expand);
    press(&h, expand, true, egui::Modifiers::NONE);
    press(&h, expand, false, egui::Modifiers::NONE);
    h.run_steps(3);
    h.get_by_label(&group).click();
    h.run_steps(2);
    let at = screen(&h, area, Vec3::new(15.0, 15.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(5);
    h.key_press(egui::Key::Escape);
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        o.pitch = std::env::var("MG_PITCH").ok().and_then(|p| p.parse().ok()).unwrap_or(0.9);
    }
    let dir = mg_testkit::scratch_dir("ui-custom-group-look");
    for (name, steps) in [("a", 30), ("b", 240)] {
        h.run_steps(steps);
        h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
    }
    let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    eprintln!("LOG {}", log.join(" | ").chars().take(600).collect::<String>());
}

#[test]
#[ignore = "a look at an area of a module with a user folder's haks (MG_MODULE, MG_AREA, MG_TEST_USER)"]
fn look_module_area() {
    let (Ok(module), Ok(area)) = (std::env::var("MG_MODULE"), std::env::var("MG_AREA")) else {
        return;
    };
    let Some(root) = mg_testkit::nwn_root() else { return };
    let Some(rs) = gpu() else { return };
    let user = std::env::var_os("MG_TEST_USER").map(std::path::PathBuf::from);
    let area = ResRef::from_str(&area).unwrap();
    let mut app = game_app(&root, user);
    app.set_render_state(rs.clone());
    app.open_module(std::path::Path::new(&module));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    let mut h = area_gpu_harness(app, rs, 1500.0, 1000.0);
    h.run_steps(40);
    // MG_AT: "x,y,z,distance,yaw,pitch" to look at one place.
    if let Ok(at) = std::env::var("MG_AT") {
        let v: Vec<f32> = at.split(',').filter_map(|t| t.trim().parse().ok()).collect();
        if let (Some(view), [x, y, z, distance, yaw, pitch]) =
            (h.state_mut().area_views.get_mut(&area), v.as_slice())
            && let Some(o) = view.orbit.as_mut()
        {
            o.target = glam::Vec3::new(*x, *y, *z);
            (o.distance, o.yaw, o.pitch) = (*distance, *yaw, *pitch);
        }
        h.run_steps(10);
    }
    let dir = mg_testkit::scratch_dir("ui-module-area-look");
    h.render().expect("render").save(dir.join("a.png")).unwrap();
    let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    eprintln!("LOG {}", log.join(" | ").chars().take(900).collect::<String>());
}

#[test]
#[ignore = "a look at fields that differ among blueprints edited together"]
fn look_edit_together_mixed() {
    use mg_edit::{Command, Edit};
    let Some(root) = mg_testkit::nwn_root() else { return };
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-mixed-look");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.palette_dock = false;
    let game = app.game.as_deref().unwrap();
    let base = Gff::read(&game.resman.get_named("plc_chest1", ResType::UTP).unwrap()).unwrap();
    let keys: Vec<ResKey> =
        ["mg_box_a", "mg_box_b"].iter().map(|n| ResKey::parse(n, ResType::UTP).unwrap()).collect();
    let edits = keys
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let mut g = base.clone();
            g.root.set("TemplateResRef", mg_gff::Value::resref(k.resref));
            if i == 1 {
                g.root.set("Tag", mg_gff::Value::String(b"OTHER".to_vec()));
                g.root.set("Hardness", mg_gff::Value::Byte(77));
                g.root.set("Plot", mg_gff::Value::Byte(1));
            }
            Edit::SetResource { key: *k, data: Some(g.to_bytes().unwrap()) }
        })
        .collect();
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprints(keys)));
    let mut h = gpu_harness(app, rs, 1000.0, 800.0);
    h.run_steps(5);
    h.render().expect("render").save(dir.join("a.png")).unwrap();
}

/// A placeable of a placeables.2da row, placed in the test area and seen
/// up close: for a model of a user folder's override (a builder's corpse
/// placeable drawn standing, 1.31.0). Writes
/// `target/test-output/ui-placeable-look/a.png`.
#[test]
#[ignore = "a look at a placeable's appearance in an area (MG_APPEARANCE, MG_TEST_USER)"]
fn look_placeable_appearance() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some(row) = std::env::var("MG_APPEARANCE").ok().and_then(|r| r.parse::<u32>().ok()) else {
        return;
    };
    let Some((mut h, area)) = area_harness("placeable-look") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let placed = {
        let game = h.state().game.clone().unwrap();
        let bp = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
        let mut bp = Gff::read(&bp).unwrap();
        bp.root.set("Appearance", mg_gff::Value::Dword(row));
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let at = Placement { position: [25.0, 25.0, 0.0], rotation: 0.0 };
        instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap()
    };
    let edit = mg_edit::Edit::InsertItem {
        key: git,
        path: mg_edit::GffPath::root(),
        list: "Placeable List".into(),
        index: 0,
        item: placed,
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    h.run_steps(20);
    // Set MG_AT to "distance,yaw,pitch" to change the camera position.
    let at: Vec<f32> = std::env::var("MG_AT")
        .map(|at| at.split(',').filter_map(|t| t.trim().parse().ok()).collect())
        .unwrap_or_default();
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target = glam::Vec3::new(25.0, 25.0, 0.5);
        (o.distance, o.pitch) = (5.0, 0.5);
        if let [distance, yaw, pitch] = at[..] {
            (o.distance, o.yaw, o.pitch) = (distance, yaw, pitch);
        }
    }
    h.run_steps(20);
    let dir = mg_testkit::scratch_dir("ui-placeable-look");
    h.render().expect("render").save(dir.join("a.png")).unwrap();
}

#[test]
#[ignore = "a look at the palettes with the game's data in another language (MG_LANG)"]
fn look_palette_in_language() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let Some(rs) = gpu() else { return };
    let lang = std::env::var("MG_LANG").unwrap_or_else(|_| "es".into());
    let dir = mg_testkit::scratch_dir("ui-palette-language");
    let path = sample_module(&dir);
    let user = std::env::var_os("MG_TEST_USER").map(std::path::PathBuf::from);
    let install = mg_resman::GameInstall::new(&root, user, &lang);
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Creature;
    app.palette.tiles = false;
    app.palette.custom = std::env::var_os("MG_CUSTOM").is_some();
    let mut h = gpu_harness(app, rs, 1000.0, 700.0);
    h.run_steps(6);
    h.render().expect("render").save(dir.join("a.png")).unwrap();
    let game = h.state().game.as_deref().unwrap();
    eprintln!("LANG {:?} sample {:?}", game.language, game.string(mg_core::StrRef(6686)));
}

/// Page Up on a market stall (Trades - Market Stall 01, placeables.2da row
/// 15519, `ptm_market11`), as a builder asked for it: a chest under its
/// front counter (0.9 m) and the shelf behind it (1.37 m), the awning over
/// them (`MG_AT=x,y` for elsewhere; the stall at 12, 20), and a picture
/// before and after each Page Up
/// (`target/test-output/ui-surface-stall/up-N.png`).
#[test]
#[ignore = "a look at Page Up's surfaces on a market stall"]
fn look_surface_steps_on_a_stall() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let at: Vec<f32> = std::env::var("MG_AT")
        .unwrap_or_else(|_| "10,19.2".into())
        .split(',')
        .map(|v| v.trim().parse().unwrap())
        .collect();
    let (x, y) = (at[0], at[1]);
    let placed = move |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let stall_at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let mut stall = instance(&placing, ResType::UTP, &bp, stall_at, &[]).unwrap();
        stall.set("Appearance", mg_gff::Value::Dword(15519));
        let chest_at = Placement { position: [x, y, 0.0], rotation: 0.0 };
        let chest = instance(&placing, ResType::UTP, &bp, chest_at, &[]).unwrap();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(vec![stall, chest]));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("surface-stall", "ttr01", None, 4, None, &placed)
    else {
        return;
    };
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = vec![(ObjectKind::Placeable, 1)];
    if let Some(o) = view.orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) = (Vec3::new(x, y, 1.4), 6.0, -1.57, 0.45);
    }
    h.run_steps(10);
    let dir = mg_testkit::scratch_dir("ui-surface-stall");
    let over = h.state().area_views[&area].rect.center();
    for n in 0..4 {
        h.render().expect("render").save(dir.join(format!("up-{n}.png"))).unwrap();
        h.hover_at(over);
        h.key_press(egui::Key::PageUp);
        h.run_steps(10);
    }
    for (_, line) in &h.state().log.entries {
        eprintln!("{line}");
    }
    eprintln!("{}", dir.display());
}

/// A copied placeable being pasted (Ctrl+C, Ctrl+V, the pointer still)
/// beside the same blueprint being placed from the palette, as pictures:
/// the paste's ghost against the placement's (the owner's report: the
/// paste's did not always show as a placement's does). By hand: `cargo
/// test -p mg-ui --test app -- --ignored a_paste_s_ghost_beside_a_placement`.
#[test]
#[ignore]
fn a_paste_s_ghost_beside_a_placement() {
    use glam::Vec3;
    use mg_area::ObjectKind;
    let placed = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 20.0, 0.0], rotation: 0.0 };
        let mut chest = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        // (MG_APPEARANCE: another placeables.2da row, a large one say.)
        if let Some(row) = std::env::var("MG_APPEARANCE").ok().and_then(|r| r.parse().ok()) {
            chest.set("Appearance", mg_gff::Value::Dword(row));
        }
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(vec![chest]));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("paste-ghost", "ttr01", None, 4, None, &placed)
    else {
        return;
    };
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = vec![(ObjectKind::Placeable, 0)];
    if let Some(o) = view.orbit.as_mut() {
        (o.target, o.distance, o.yaw, o.pitch) = (Vec3::new(14.0, 20.0, 0.5), 8.0, -1.57, 0.6);
    }
    h.run_steps(10);
    let dir = mg_testkit::scratch_dir("ui-paste-ghost");
    let to = screen(&h, area, Vec3::new(16.0, 20.0, 0.0));
    h.hover_at(to);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run_steps(1);
    h.render().expect("render").save(dir.join("paste-first-frame.png")).unwrap();
    h.run_steps(5);
    h.render().expect("render").save(dir.join("paste.png")).unwrap();
    eprintln!(
        "pasting {} shown {}",
        h.state().area_views[&area].pasting,
        h.state().area_views[&area].pasted_shown
    );
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.state_mut().palette.selected = ResKey::parse("plc_chest1", ResType::UTP);
    h.hover_at(to + egui::vec2(1.0, 0.0));
    h.run_steps(5);
    h.render().expect("render").save(dir.join("placement.png")).unwrap();
    eprintln!("{}", dir.display());
}

/// A look at creatures in PLT clothing and armor close up, for BC's
/// error on a PLT's layer edges: the stock bandits and commoners in a row,
/// with the compression as read on, or off with `MG_UNCOMPRESSED`
/// (`target/test-output/ui-plt-creatures/{on,off}.png`).
#[test]
#[ignore = "a look at creatures in PLT clothing close up (MG_UNCOMPRESSED for RGBA8)"]
fn look_plt_creatures() {
    use glam::Vec3;
    use mg_module::instances::{Placement, Placing, instance};
    const CREATURES: [&str; 8] = [
        "nw_bandit001",
        "nw_bandit002",
        "nw_bandit003",
        "nw_bandit005",
        "nw_bandit007",
        "nw_commale",
        "nw_comfemale",
        "nw_bartender",
    ];
    let place = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        // (Each worn item dyed with colors far apart on each layer, as a
        // builder dyes them: a PLT's layer edges between unrelated colors,
        // BC's worst case.)
        let dye = |s: &mut mg_gff::Struct, seed: u32, fields: &[&str]| {
            for (i, field) in fields.iter().enumerate() {
                let color = (seed * 37 + i as u32 * 61) % 176;
                s.set(field, mg_gff::Value::Byte(color as u8));
            }
        };
        let items = |r: ResRef| {
            let key = ResKey::new(r, ResType::UTI);
            let mut root =
                game.resman.get(&key).ok().and_then(|d| mg_gff::Gff::read(&d).ok())?.root;
            let seed = r.as_str().unwrap_or_default().bytes().map(u32::from).sum::<u32>();
            let layers = [
                "Cloth1Color",
                "Cloth2Color",
                "Leather1Color",
                "Leather2Color",
                "Metal1Color",
                "Metal2Color",
            ];
            dye(&mut root, seed, &layers);
            Some(root)
        };
        let placing = Placing { game, item: &items };
        let list = CREATURES
            .iter()
            .enumerate()
            .map(|(i, bp)| {
                let key = ResKey::parse(bp, ResType::UTC).unwrap();
                let mut root = mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
                let body = ["Color_Skin", "Color_Hair", "Color_Tattoo1", "Color_Tattoo2"];
                dye(&mut root, 11 + i as u32 * 7, &body);
                // (A human of parts, its armor and clothes PLTs: the
                // blueprints' own appearances are whole models with DDS
                // textures.)
                root.set("Appearance_Type", mg_gff::Value::Word(6));
                let at = Placement {
                    position: [12.0 + i as f32, 20.0, 0.0],
                    rotation: std::f32::consts::PI,
                };
                instance(&placing, ResType::UTC, &root, at, &[]).unwrap()
            })
            .collect();
        git.root.set("Creature List", mg_gff::Value::List(list));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut app, _, area)) = area_app("plt-creatures", "ttr01", None, 4, None, &place) else {
        return;
    };
    // (A device with BC textures, as the desktop app asks for one: the
    // tests' own has none, so nothing is compressed on it.)
    let mut setup = egui_kittest::wgpu::default_wgpu_setup();
    if let egui_wgpu::WgpuSetup::CreateNew(new) = &mut setup {
        new.device_descriptor = std::sync::Arc::new(|adapter| wgpu::DeviceDescriptor {
            required_features: adapter.features() & mg_ui::OPTIONAL_FEATURES,
            required_limits: adapter.limits(),
            ..Default::default()
        });
    }
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(setup),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    app.set_render_state(rs.clone());
    // (Set before the first frame reads a texture: a material keeps the
    // texture it was made with.)
    let on = std::env::var_os("MG_UNCOMPRESSED").is_none();
    let gpu = &app.viewport.as_ref().expect("a viewport with the render state").gpu;
    gpu.set_compress_read_textures(on);
    assert_eq!(gpu.compresses_read_textures(), on && gpu.bc_textures());
    let mut h = area_gpu_harness(app, rs, 1800.0, 1000.0);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection.clear();
    if let Some(o) = view.orbit.as_mut() {
        // (`MG_AT` the x of the creature looked at, 12 to 19; `MG_DISTANCE`.)
        let var = |name: &str, or: f32| {
            std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
        };
        o.target = Vec3::new(var("MG_AT", 15.5), 20.0, 1.2);
        (o.distance, o.yaw, o.pitch) = (var("MG_DISTANCE", 5.5), -1.57, 0.15);
    }
    settle(&mut h);
    h.run_steps(20);
    settle(&mut h);
    let dir = mg_testkit::scratch_dir("ui-plt-creatures");
    let name = if on { "on.png" } else { "off.png" };
    h.render().expect("render").save(dir.join(name)).unwrap();
}

/// The area view of an area with a skybox (Grass_Clear) from a low
/// camera: Sky and Tile Border both off (black past the edge, as in
/// Aurora), Sky alone on (the skybox, its fade in the fog's color), and
/// Tile Border alone on (the border and the sky it brings), with the
/// game's shaders. Writes `sky-border-<on>-sky-<on>.png` to
/// `target/test-output/screens/`; run by hand.
#[test]
#[ignore]
fn look_sky() {
    use glam::Vec3;
    let sky = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("SkyBox", mg_gff::Value::Byte(1));
        m.set_gff(key, &are).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("sky", "ttr01", None, 4, None, &sky) else {
        return;
    };
    h.state_mut().set_game_shaders(true);
    {
        let o = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) =
            (Vec3::new(20.0, 30.0, 0.0), -std::f32::consts::FRAC_PI_2, 0.2, 30.0);
    }
    let out = mg_testkit::output_dir("screens");
    for (on, sky) in [(false, false), (false, true), (true, false)] {
        h.state_mut().settings.tile_border = on;
        h.state_mut().settings.no_sky = !sky;
        for _ in 0..200 {
            h.run_steps(1);
            let r = &h.state().viewport.as_ref().unwrap().renderer;
            if r.drawn.game_pending == 0 && r.drawn.textures_pending == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(4);
        let name = format!("sky-border-{on}-sky-{sky}.png");
        h.render().expect("render").save(out.join(name)).unwrap();
    }
}
