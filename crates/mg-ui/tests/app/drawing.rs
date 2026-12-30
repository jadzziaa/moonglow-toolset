//! What the views draw: the area view's lighting, shaders and grass, the
//! model viewer and the previews.

use crate::common::*;

#[test]
fn model_viewer_plays_animations() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    // (Moonglow's own shader: the view asks for frames while the game's
    // programs are made, which `run` would wait out.)
    app.settings.game_shaders = Some(false);
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run();
    h.run();
    h.get_by_label_contains(" nodes, ");
    // Choose "open" from the animation list.
    h.get_by_label("Animation").click();
    h.run();
    h.get_by_label("open").click();
    // A playing animation keeps repainting: step frames.
    h.run_steps(3);
    assert_eq!(
        h.state().model_views[&mg_ui::model_view::Source::Resource(key)].animation.as_deref(),
        Some("open")
    );
    let img = h.render().expect("render");
    assert!(img.width() > 0);
}

/// The model viewer's Shadow switch (on unless turned off, kept in the
/// settings): the model casts the sun's shadow on a ground under it that
/// is otherwise unseen, so the picture with it on differs from the one
/// with it off only where the shadow darkens the background, below the
/// model; the switch in the toolbar turns it off, and the settings keep
/// that.
#[test]
fn the_model_viewer_s_model_casts_its_shadow_on_an_unseen_ground() {
    for shaders in [false, true] {
        with_game_shaders(
            shaders,
            the_model_viewer_s_model_casts_its_shadow_on_an_unseen_ground_in,
        );
    }
}

fn the_model_viewer_s_model_casts_its_shadow_on_an_unseen_ground_in() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(chosen_game_shaders());
    assert!(app.settings.model_shadows(), "on by default");
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run_steps(3);
    let rect = h
        .state()
        .dock
        .iter_leaves()
        .find(|(_, l)| l.tabs.contains(&Tab::Model(key)))
        .map(|(_, l)| l.viewport)
        .unwrap();
    let ppp = h.ctx.pixels_per_point();
    let picture = |h: &mut Harness<'_, Moonglow>| {
        let img = h.render().expect("render");
        let (x0, y0) = ((rect.min.x * ppp) as u32 + 4, (rect.min.y * ppp) as u32 + 60);
        let (x1, y1) = ((rect.max.x * ppp) as u32 - 4, (rect.max.y * ppp) as u32 - 4);
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .map(|(x, y)| {
                let p = img.get_pixel(x, y).0;
                (y, u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]))
            })
            .collect::<Vec<_>>()
    };
    let shadowed = picture(&mut h);
    h.get_by_label("Shadow").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.model_shadows, Some(false), "kept in the settings");
    let plain = picture(&mut h);
    let darker = shadowed.iter().zip(&plain).filter(|((_, s), (_, p))| s + 24 < *p).count();
    let lighter = shadowed.iter().zip(&plain).filter(|((_, s), (_, p))| *s > p + 6).count();
    assert!(darker > 400, "the shadow: {darker} pixels darker");
    assert_eq!(lighter, 0, "nothing lighter with the shadow");
}

/// The model viewer's wheel is the area view's: the wheel zooms, Shift
/// and Ctrl with it zoom finer, a pinch zooms, and a sideways scroll pans
/// (it had the wheel alone, and Shift or Ctrl with it did nothing).
#[test]
fn the_model_viewer_s_wheel_is_the_area_view_s() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(false);
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run_steps(2);
    let source = mg_ui::model_view::Source::Resource(key);
    let orbit = |h: &Harness<'_, Moonglow>| h.state().model_views[&source].orbit;
    let rect = h
        .state()
        .dock
        .iter_leaves()
        .find(|(_, l)| l.tabs.contains(&Tab::Model(key)))
        .map(|(_, l)| l.viewport)
        .unwrap();
    h.hover_at(rect.center() + egui::vec2(0.0, 40.0));
    h.run_steps(2);
    // An event with `modifiers` held through the frames it is spread over.
    let send = |h: &mut Harness<'_, Moonglow>, event: egui::Event, modifiers: egui::Modifiers| {
        h.event(egui::Event::ModifiersChanged(modifiers));
        h.event(event);
        h.run_steps(30);
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(1);
    };
    let wheel = |delta: egui::Vec2, modifiers: egui::Modifiers| egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers,
    };
    let up = egui::vec2(0.0, 120.0);
    let mut was = orbit(&h);
    let mut zoomed = |h: &mut Harness<'_, Moonglow>, what: &str| {
        let now = orbit(h);
        assert!(now.distance < was.distance * 0.97, "{what} zoomed: {now:?} from {was:?}");
        assert!((now.target - was.target).length() < 1e-4, "{what}: not panned");
        let by = was.distance / now.distance;
        was = now;
        by
    };
    send(&mut h, wheel(up, egui::Modifiers::NONE), egui::Modifiers::NONE);
    let plain = zoomed(&mut h, "the wheel");
    send(&mut h, wheel(up, egui::Modifiers::SHIFT), egui::Modifiers::SHIFT);
    let shifted = zoomed(&mut h, "Shift and the wheel");
    assert!(shifted < plain, "finer with Shift: {shifted} against {plain}");
    send(&mut h, wheel(up, egui::Modifiers::COMMAND), egui::Modifiers::COMMAND);
    zoomed(&mut h, "Ctrl and the wheel");
    send(&mut h, egui::Event::Zoom(1.25), egui::Modifiers::NONE);
    zoomed(&mut h, "a pinch");
    send(&mut h, wheel(egui::vec2(120.0, 0.0), egui::Modifiers::NONE), egui::Modifiers::NONE);
    let now = orbit(&h);
    assert!((now.distance - was.distance).abs() < 1e-4, "a sideways scroll: no zoom");
    assert!((now.target - was.target).length() > 0.01, "a sideways scroll pans: {now:?}");
}

/// The model view's Shaders switch is the area view's (one setting for
/// every 3D view): on by default, the game's lit shaders drawing the model
/// once its programs are made; off, Moonglow's own; on again.
#[test]
fn the_model_view_s_shaders_switch_draws_with_the_game_s_shaders() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run_steps(1);
    assert_eq!(h.state().settings.game_shaders, None);
    assert!(h.state().settings.game_shaders());
    let drawn = |h: &Harness<'_, Moonglow>| h.state().viewport.as_ref().unwrap().renderer.drawn;
    // (Its programs made while the view goes on: Moonglow's shader first.)
    assert!(drawn(&h).game_pending > 0 || drawn(&h).game > 0, "{:?}", drawn(&h));
    until_the_game_draws(&mut h);
    let vp = h.state().viewport.as_ref().unwrap();
    assert_eq!(vp.renderer.game_shader_failures(), &[]);
    assert!(drawn(&h).game > 0, "{:?}", drawn(&h));
    h.get_by_label("Shaders").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.game_shaders, Some(false));
    assert_eq!(drawn(&h).game, 0);
    h.get_by_label("Shaders").click();
    until_the_game_draws(&mut h);
    assert_eq!(h.state().settings.game_shaders, Some(true));
    assert!(drawn(&h).game > 0, "{:?}", drawn(&h));
}

#[test]
fn blueprint_previews_open() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    // A gnome with robe, cloak and crossbow: its skeleton, standing idle.
    let key = ResKey::parse("nw_hen_bod_05", ResType::UTC).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    // The idle animation plays from the start: step frames.
    h.run_steps(4);
    h.get_by_label_contains("pmg0: ");
    assert_eq!(
        h.state().model_views[&mg_ui::model_view::Source::Resource(key)].animation.as_deref(),
        Some("pause1")
    );
    let img = h.render().expect("render");
    assert!(img.width() > 0);
}

/// The mean colour of the picture `image` in a square `half` points each
/// way around `at` (points).
fn mean_around(image: &image::RgbaImage, ppp: f32, at: egui::Pos2, half: f32) -> [f32; 3] {
    let (mut sum, mut n) = ([0f32; 3], 0f32);
    let (x0, y0) = (((at.x - half) * ppp) as u32, ((at.y - half) * ppp) as u32);
    let (x1, y1) = (((at.x + half) * ppp) as u32, ((at.y + half) * ppp) as u32);
    for y in y0..y1.min(image.height()) {
        for x in x0..x1.min(image.width()) {
            let p = image.get_pixel(x, y);
            for c in 0..3 {
                sum[c] += f32::from(p[c]);
            }
            n += 1.0;
        }
    }
    sum.map(|s| s / n.max(1.0))
}

/// The area view lights an area with the light nodes of its objects'
/// models (Troubletcat's and Heed's reports: a builder's lamps, lit in
/// Aurora and the game, were dark in the area view), and **Illuminated**
/// off takes away a placeable's appearance light (Jasperre's report), its
/// model's light nodes staying, as in the client
/// (`model_light_uniforms` in `client_render.rs`). In an area with no
/// light of its own (black sun and moon, every tile light off): an
/// armoire whose model is authored with a green light node over it, and
/// the game's "Light, White" placeable (placeables.2da `LightColor` 1).
/// The pictures go to `target/test-output/ui-area-lamps-shots/`.
#[test]
fn the_area_view_is_lit_by_objects_lights_and_illumination() {
    for shaders in [false, true] {
        with_game_shaders(shaders, the_area_view_is_lit_by_objects_lights_and_illumination_in);
    }
}

fn the_area_view_is_lit_by_objects_lights_and_illumination_in() {
    let user = mg_testkit::scratch_dir("ui-area-lamps-user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    std::fs::write(
        user.join("override/plc_a01.mdl"),
        "newmodel plc_a01\nsetsupermodel plc_a01 NULL\nclassification placeable\n\
         beginmodelgeom plc_a01\nnode dummy plc_a01\n  parent NULL\nendnode\n\
         node trimesh square\n  parent plc_a01\n  ambient 1 1 1\n  diffuse 1 1 1\n  \
         bitmap NULL\n  verts 3\n    0 0 0.1\n    0.3 0 0.1\n    0 0.3 0.1\n  faces 1\n    \
         0 1 2 1 0 0 0 0\nendnode\nnode light lamp\n  parent plc_a01\n  position 0 0 1\n  \
         color 0 1 0\n  radius 4\n  multiplier 1\n  lightpriority 2\nendnode\n\
         endmodelgeom plc_a01\ndonemodel plc_a01\n",
    )
    .unwrap();
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        for label in ["SunAmbientColor", "SunDiffuseColor", "MoonAmbientColor", "MoonDiffuseColor"]
        {
            are.root.set(label, mg_gff::Value::Dword(0));
        }
        for t in are.root.list_mut("Tile_List").unwrap() {
            for label in ["Tile_MainLight1", "Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2"]
            {
                t.set(label, mg_gff::Value::Byte(0));
            }
        }
        m.set_gff(key, &are).unwrap();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let placed = [(0, [15.0, 15.0, 0.0]), (15112, [25.0, 25.0, 1.0])].map(|(row, position)| {
            let mut bp = mg_module::blueprints::placeable(ResRef::EMPTY, "Lamp", 0);
            bp.root.set("Appearance", mg_gff::Value::Dword(row));
            bp.root.set("Static", mg_gff::Value::Byte(1));
            let at = Placement { position, rotation: 0.0 };
            instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap()
        });
        git.root.set("Placeable List", mg_gff::Value::List(placed.to_vec()));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("lamps", "tic01", None, 4, Some(user), &prepare)
    else {
        return;
    };
    game_shaders_ready(&mut h);
    // (Close over the room, from above.)
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target = glam::Vec3::new(20.0, 20.0, 0.0);
        (o.distance, o.pitch, o.yaw) = (26.0, 1.4, (-90f32).to_radians());
    }
    h.run_steps(10);
    let dir = mg_testkit::scratch_dir("ui-area-lamps-shots");
    let ppp = h.ctx.pixels_per_point();
    // The floor beside the lamp, and beside the light (clear of its marker).
    let at_lamp = screen(&h, area, glam::Vec3::new(15.0, 15.0, 0.0));
    let at_light = screen(&h, area, glam::Vec3::new(23.0, 25.0, 0.0));
    let around = |img: &image::RgbaImage, at| mean_around(img, ppp, at, 12.0);
    let lit = h.render().unwrap();
    lit.save(dir.join("lit.png")).unwrap();
    let (green, white) = (around(&lit, at_lamp), around(&lit, at_light));
    eprintln!("lit: by the lamp {green:?}, by the light {white:?}");
    let greener = |c: [f32; 3]| c[1] > 2.0 * c[0].max(c[2]) && c[1] > c[0].max(c[2]) + 4.0;
    assert!(greener(green), "green by the lamp");
    assert!(white.iter().all(|&c| c > 8.0), "lit by the light: {white:?}");
    // Illuminated off: the light's placeable lights nothing, the lamp's
    // light node still does.
    let off = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item("Placeable List", 1),
        label: "LightState".into(),
        value: Some(mg_gff::Value::Byte(0)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Light", vec![off])));
    h.run_steps(10);
    let unlit = h.render().unwrap();
    unlit.save(dir.join("illuminated-off.png")).unwrap();
    let (green_after, white_after) = (around(&unlit, at_lamp), around(&unlit, at_light));
    eprintln!("Illuminated off: by the lamp {green_after:?}, by the light {white_after:?}");
    assert!(white_after[0] < white[0] / 2.0, "dark: {white_after:?}");
    assert!(greener(green_after), "the lamp's light node stays on");
    // With the Lighting switch off, the even working light: no green.
    h.state_mut().area_views.get_mut(&area).unwrap().lit = false;
    h.run_steps(10);
    let working = h.render().unwrap();
    working.save(dir.join("lighting-off.png")).unwrap();
    let g = around(&working, at_lamp);
    assert!(!greener(g), "no lamp with the lighting off: {g:?}");
}

/// Light Shadows are cast only where Creature Shadows are on (the
/// review's R4, the owner's decision of 10 November 2026; the client's
/// Creature Shadow Detail Off takes the lights' shadows away too,
/// `docs/research/notes_shaders.md`): in a tic01 room without the sun's
/// or moon's shadows, an ogre beside a lamp post (placeables.2da row 73)
/// casts one from the lamp with both ticked, none with Creature Shadows
/// unticked and Light Shadows left ticked, and casts it again, Light
/// Shadows as they were, when Creature Shadows are ticked again. By day
/// only the nearer of two lamp posts casts it, by night both, as the
/// client's (`batch10_casting_lights`); the lamp posts, dynamic, cast
/// theirs from the other lamp that casts and none from their own, as the
/// client's (its `kinds`). The pictures go to
/// `target/test-output/ui-area-light-shadows-shots/`.
#[test]
fn light_shadows_are_cast_only_with_creature_shadows() {
    for shaders in [false, true] {
        with_game_shaders(shaders, light_shadows_are_cast_only_with_creature_shadows_in);
    }
}

fn light_shadows_are_cast_only_with_creature_shadows_in() {
    let prepare = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        for (label, v) in [("SunShadows", 0u8), ("MoonShadows", 0), ("ShadowOpacity", 100)] {
            are.root.set(label, mg_gff::Value::Byte(v));
        }
        // (Dim, as the client's reading's room: the shadow shows.)
        for label in ["SunAmbientColor", "SunDiffuseColor", "MoonAmbientColor", "MoonDiffuseColor"]
        {
            are.root.set(label, mg_gff::Value::Dword(0x30_3030));
        }
        m.set_gff(key, &are).unwrap();
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let ogre = ResKey::parse("nw_ogre01", ResType::UTC).unwrap();
        let ogre = Gff::read(&game.resman.get(&ogre).unwrap()).unwrap();
        let at = Placement { position: [20.0, 22.0, 0.0], rotation: 270f32.to_radians() };
        let mut c = instance(&placing, ResType::UTC, &ogre.root, at, &[]).unwrap();
        // (Standing still: no scripts.)
        let scripts: Vec<String> = c
            .fields
            .iter()
            .map(|f| f.label.to_string_lossy())
            .filter(|l| l.starts_with("Script"))
            .collect();
        for label in scripts {
            c.set(&label, mg_gff::Value::resref(ResRef::EMPTY));
        }
        git.root.set("Creature List", mg_gff::Value::List(vec![c]));
        let mut lamp = mg_module::blueprints::placeable(ResRef::EMPTY, "Lamp Post", 0);
        lamp.root.set("Appearance", mg_gff::Value::Dword(73));
        lamp.root.set("Static", mg_gff::Value::Byte(0));
        // (And a second 6 m west, which casts by night alone: by day one
        // light casts, the nearest the camera's target, as the client's.
        // Each post casts from the other lamp, never its own.)
        let lamps = [22.5, 14.0].map(|x| {
            let at = Placement { position: [x, 22.0, 0.0], rotation: 0.0 };
            instance(&placing, ResType::UTP, &lamp.root, at, &[]).unwrap()
        });
        git.root.set("Placeable List", mg_gff::Value::List(lamps.to_vec()));
        m.set_gff(git_key, &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("light-shadows", "tic01", None, 4, None, &prepare)
    else {
        return;
    };
    game_shaders_ready(&mut h);
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target = glam::Vec3::new(20.0, 22.0, 0.0);
        (o.distance, o.pitch, o.yaw) = (14.0, 0.9, (-90f32).to_radians());
    }
    let dir = mg_testkit::scratch_dir("ui-area-light-shadows-shots");
    let cast = |h: &Harness<'_, Moonglow>| {
        h.state().viewport.as_ref().map_or(0, |v| v.renderer.drawn.light_shadows)
    };
    // Frames until `done` holds of what was drawn (three at least, so that
    // one is drawn after the change), within a deadline.
    let until = |h: &mut Harness<'_, Moonglow>, what: &str, done: &dyn Fn(usize) -> bool| {
        let started = std::time::Instant::now();
        let mut frames = 0;
        loop {
            h.run_steps(1);
            frames += 1;
            if frames >= 3 && done(cast(h)) {
                return;
            }
            assert!(started.elapsed() < std::time::Duration::from_secs(60), "{what}: {}", cast(h));
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    let kinds = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        (v.creature_shadows, v.light_shadows)
    };
    assert_eq!(kinds(&h), (true, true), "both at first");
    // (By day: the nearer lamp alone, the ogre's shadow and the west
    // post's.)
    h.state_mut().area_views.get_mut(&area).unwrap().night = false;
    until(&mut h, "the ogre's and the west post's shadows from the lamp", &|n| n == 2);
    // The floor west of the ogre, away from the lamp: where its shadow
    // falls.
    let ppp = h.ctx.pixels_per_point();
    let behind = screen(&h, area, glam::Vec3::new(18.8, 22.0, 0.0));
    let floor = |img: &image::RgbaImage| mean_around(img, ppp, behind, 6.0).iter().sum::<f32>();
    let both = h.render().unwrap();
    both.save(dir.join("both.png")).unwrap();
    h.state_mut().area_views.get_mut(&area).unwrap().creature_shadows = false;
    until(&mut h, "no light shadow without creature shadows", &|n| n == 0);
    let none = h.render().unwrap();
    none.save(dir.join("no-creature-shadows.png")).unwrap();
    eprintln!("the floor behind the ogre: {} with both, {} without", floor(&both), floor(&none));
    assert!(floor(&both) < floor(&none) * 0.9, "{} {}", floor(&both), floor(&none));
    assert_eq!(kinds(&h), (false, true), "Light Shadows kept as left");
    assert!(!h.state().settings.no_light_shadows, "and stored so");
    h.state_mut().area_views.get_mut(&area).unwrap().creature_shadows = true;
    until(&mut h, "the lamp's shadows again", &|n| n == 2);
    h.render().unwrap().save(dir.join("both-again.png")).unwrap();
    // By night both lamps cast it, and each post's from the other.
    h.state_mut().area_views.get_mut(&area).unwrap().night = true;
    until(&mut h, "both lamps' shadows by night", &|n| n == 4);
    h.render().unwrap().save(dir.join("night.png")).unwrap();
}

/// Opens `area` again as the desktop app opens one (the window kept going:
/// read on a thread of its own, its textures apart, read anew), and runs
/// frames until it is drawn whole: whether a frame went by before it was
/// read.
fn open_apart(h: &mut Harness<'_, Moonglow>, area: ResRef) -> bool {
    h.state_mut().area_views.remove(&area);
    if let Some(vp) = h.state_mut().viewport.as_mut() {
        vp.renderer.clear_textures();
    }
    h.state_mut().background_jobs = true;
    h.run_steps(1);
    let waited = h.state().area_views.get(&area).is_some_and(|v| v.model.is_none());
    let started = std::time::Instant::now();
    loop {
        let app = h.state();
        let view = &app.area_views[&area];
        let pending = app.viewport.as_ref().map_or(0, |v| v.renderer.drawn.textures_pending);
        if view.model.is_some() && view.pictures > 0 && pending == 0 {
            break;
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "not read");
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.run_steps(1);
    }
    // (Drawn again at the animations' next step.)
    h.run_steps(6);
    h.state_mut().background_jobs = false;
    waited
}

/// The area view's part of the window's picture.
fn view_picture(h: &mut Harness<'_, Moonglow>, area: ResRef) -> image::RgbaImage {
    h.run_steps(1);
    let rect = h.state().area_views[&area].rect;
    let img = h.render().expect("render");
    let ppp = h.ctx.pixels_per_point();
    let (x, y) = ((rect.min.x * ppp) as u32, (rect.min.y * ppp) as u32);
    let (w, hh) = ((rect.width() * ppp) as u32, (rect.height() * ppp) as u32);
    image::imageops::crop_imm(&img, x, y, w.min(img.width() - x), hh.min(img.height() - y))
        .to_image()
}

/// An area opened as the desktop app opens one is read on a thread of its
/// own and its textures apart (a large area's held the window for seconds):
/// frames go on meanwhile, and once read it looks as one read in the frame.
/// A model that fails as it is read there is left out and said so, as on
/// the window's thread (`mg_render::guard`).
#[test]
fn an_area_read_apart_looks_as_one_read_in_the_frame() {
    // Concurrent windows on the same software Vulkan device can lose
    // parts of a tile. Keep both pictures and the forced failure alone.
    mg_testkit::gpu::alone();
    for shaders in [false, true] {
        with_game_shaders(shaders, an_area_read_apart_looks_as_one_read_in_the_frame_in);
    }
}

fn an_area_read_apart_looks_as_one_read_in_the_frame_in() {
    let Some((mut h, area)) = area_harness("read-apart") else { return };
    game_shaders_ready(&mut h);
    h.run_steps(6);
    let here = view_picture(&mut h, area);
    assert!(open_apart(&mut h, area), "a frame went by while the area was read");
    game_shaders_ready(&mut h);
    let apart = view_picture(&mut h, area);
    assert_eq!(here.dimensions(), apart.dimensions());
    let differ = here.pixels().zip(apart.pixels()).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "{differ} pixels differ");

    // A tile's model failing as it is read: left out, the area drawn.
    let tile = h.state().area_views[&area].model.as_ref().unwrap().tiles[0]
        .model
        .clone()
        .expect("a tile model");
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            mg_render::guard::fail_on(None);
        }
    }
    let _reset = Reset;
    mg_render::guard::fail_on(Some(&tile));
    open_apart(&mut h, area);
    // (Told in the log, as the window takes the failures.)
    let told = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().any(|(_, m)| m.contains("left out") && m.contains(&tile))
    };
    assert!(told(&h), "{:?}", h.state().log.entries);
    let failed = view_picture(&mut h, area);
    let differ = here.pixels().zip(failed.pixels()).filter(|(a, b)| a != b).count();
    assert!(differ > 0, "the tile is left out");
    assert!(h.state().area_views[&area].error.is_none());
}

/// A tile's texture larger than the GPU holds (a builder's, 16384 pixels
/// wide, which the test's device, as many GPUs, doesn't hold: it takes
/// 8192) is drawn from a smaller level, nothing refused: the area stays
/// open. (It ended Moonglow; then it was left out and told, until BR95.)
#[test]
fn a_texture_larger_than_the_gpu_holds_is_drawn_smaller() {
    let dir = mg_testkit::scratch_dir("ui-gpu-refused");
    let user = user_folder(&dir, &["override"]);
    // A TGA 16384 pixels wide and one high, gray (uncompressed, 24 bits).
    let width: u16 = 16384;
    let mut tga = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    tga.extend(width.to_le_bytes());
    tga.extend(1u16.to_le_bytes());
    tga.extend([24, 0]);
    tga.extend([128u8; 3].repeat(usize::from(width)));
    // (The rural tiles' ground, whichever a tile draws.)
    for texture in ["ttr01_grass02", "ttr01_dirt01", "ttr01_splotch01", "ttr01_grassrim01"] {
        std::fs::write(user.join("override").join(format!("{texture}.tga")), &tga).unwrap();
    }
    // (What the GPU refused is the process's list, which other windows
    // take from, and each is said once in it.)
    mg_testkit::gpu::alone();
    let Some((mut h, area)) =
        area_harness_with("gpu-refused", "ttr01", None, 4, Some(user), &|_, _, _| {})
    else {
        return;
    };
    game_shaders_ready(&mut h);
    h.run_steps(6);
    let told: Vec<&String> = h
        .state()
        .log
        .entries
        .iter()
        .map(|(_, m)| m)
        .filter(|m| m.starts_with("The GPU refused part of what is drawn"))
        .collect();
    assert!(told.is_empty(), "nothing refused: {told:?}");
    let picture = view_picture(&mut h, area);
    picture.save(dir.join("refused.png")).unwrap();
    assert!(picture.pixels().any(|p| p[0] > 40), "the area is drawn");
    assert!(h.state().area_views[&area].error.is_none());
}

/// Reload Resources reads an open area's models and textures again on a
/// thread of its own, as its first reading is (where the window is kept
/// going): frames go on meanwhile, the view saying it is reading, and
/// once read it looks as before, its camera where it was.
#[test]
fn reload_resources_reads_an_area_again_on_a_thread() {
    // As in an_area_read_apart_looks_as_one_read_in_the_frame.
    mg_testkit::gpu::alone();
    let dir = mg_testkit::scratch_dir("ui-reload-apart");
    let user = user_folder(&dir, &["override"]);
    let Some((mut app, rs, area)) =
        area_app("reload-apart", "ttr01", None, 4, Some(user.clone()), &|_, _, _| {})
    else {
        return;
    };
    // Only the explicit reload below. Handling the same change again
    // can release the texture reader and reset the count we check.
    app.settings.no_auto_reload = true;
    let mut h = area_gpu_harness(app, rs, 1100.0, 800.0);
    h.run_steps(6);
    let here = view_picture(&mut h, area);
    let camera = h.state().area_views[&area].orbit;
    h.state_mut().background_jobs = true;
    std::fs::write(user.join("override/mg_reload_test.2da"), "2DA V2.0\n\n   Label\n0  x\n")
        .unwrap();
    h.state_mut().reload_resources(true);
    let entries = &h.state().log.entries;
    assert!(entries.iter().any(|(_, m)| m == "Reloaded override"), "{entries:?}");
    h.run_steps(1);
    assert!(
        h.query_by_label_contains("Reading area").is_some(),
        "a frame went by while the area was read again"
    );
    let started = std::time::Instant::now();
    loop {
        let app = h.state();
        let view = &app.area_views[&area];
        let pending = app.viewport.as_ref().map_or(0, |v| v.renderer.drawn.textures_pending);
        if h.query_by_label_contains("Reading area").is_none() && view.pictures > 0 && pending == 0
        {
            break;
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "not read");
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.run_steps(1);
    }
    // (The textures too: the renderer kept those it had by name, so one
    // repainted in the override, or missing and now there, was drawn as
    // before. The review's B15. Waited for, not run for six frames: read
    // on threads, on a busy machine they took longer.)
    let started = std::time::Instant::now();
    loop {
        h.run_steps(1);
        let renderer = &h.state().viewport.as_ref().unwrap().renderer;
        if renderer.textures_read() > 0 && renderer.drawn.textures_pending == 0 {
            break;
        }
        let waited = started.elapsed() < std::time::Duration::from_secs(30);
        assert!(waited, "the area's textures are read again");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    settle(&mut h);
    h.state_mut().background_jobs = false;
    assert_eq!(h.state().area_views[&area].orbit, camera, "the camera stays");
    let again = view_picture(&mut h, area);
    let differ = here.pixels().zip(again.pixels()).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "{differ} pixels differ");
}

/// Textures read apart (as the desktop app reads them) are shown in the
/// first frame after the last of them is read, not at the animations'
/// next step: the frames a 60th of a second apart, a picture drawn while
/// textures were being read is drawn again at once when all are, though
/// its step (40 ms) is not due. (Waiting for it kept Tyrants of the
/// Moonsea's largest area's opening two steps longer than its reading:
/// 175 ms where 110.)
#[test]
fn an_area_is_drawn_again_as_soon_as_its_textures_are_read() {
    let Some((app, rs, area)) = area_app("textures-at-once", "ttr01", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    let mut h = area_gpu_harness(app, rs, 1100.0, 800.0);
    h.run_steps(6);
    h.state_mut().background_jobs = true;
    let mut redrawn = 0;
    for _ in 0..3 {
        // (Read anew, apart, the camera moved a little: the next picture
        // waits for them.)
        h.state_mut().viewport.as_mut().unwrap().renderer.clear_textures();
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.orbit.as_mut().unwrap().distance *= 1.01;
        h.run_steps(1);
        let pending = |h: &Harness<'_, Moonglow>| {
            h.state().viewport.as_ref().unwrap().renderer.drawn.textures_pending
        };
        assert!(pending(&h) > 0, "the picture waits for its textures");
        let started = std::time::Instant::now();
        while h.state_mut().viewport.as_mut().unwrap().renderer.textures_still_read() > 0 {
            assert!(started.elapsed() < std::time::Duration::from_secs(30), "not read");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let pictures = h.state().area_views[&area].pictures;
        h.run_steps(1);
        if h.state().area_views[&area].pictures > pictures {
            redrawn += 1;
        }
    }
    h.state_mut().background_jobs = false;
    assert_eq!(redrawn, 3, "drawn again in the frame after the last texture was read");
}

/// Another module with an area of the same name shows its own area, not
/// the one of the module open before (Jasperre's report: both modules'
/// `area001`, the first's shown and edited in the second, until Moonglow
/// was closed). The first module's area has two waypoints, the second's
/// none; neither module is changed by opening the other.
#[test]
fn another_module_shows_its_own_area_of_the_same_name() {
    let Some((mut h, area)) = area_harness("modules-apart") else { return };
    let waypoints = |h: &Harness<'_, Moonglow>| {
        let view = &h.state().area_views[&area];
        view.model.as_ref().unwrap().objects.len()
    };
    assert_eq!(waypoints(&h), 2);
    let ws = h.state().ws.as_ref().unwrap();
    let first = ws.module.location.as_ref().unwrap().path().to_path_buf();
    let mut m = mg_module::Module::open(&first).unwrap();
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    git.root.set("WaypointList", mg_gff::Value::List(Vec::new()));
    m.set_gff(git_key, &git).unwrap();
    let second = mg_testkit::scratch_dir("ui-area-modules-apart-2").join("area.mod");
    m.save_as(&ModuleLocation::Archive(second.clone())).unwrap();
    let before = std::fs::read(&first).unwrap();

    h.state_mut().open_module(&second);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    h.run_steps(3);
    assert_eq!(waypoints(&h), 0, "the first module's area shown in the second");
    // And back: the first's own again.
    h.state_mut().open_module(&first);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    h.run_steps(3);
    assert_eq!(waypoints(&h), 2);
    assert_eq!(std::fs::read(&first).unwrap(), before);
}

/// Frames until the game's programs, made while the frames go on, draw
/// (at most a minute).
fn until_the_game_draws(h: &mut Harness<'_, Moonglow>) {
    let start = std::time::Instant::now();
    loop {
        h.run_steps(1);
        let d = h.state().viewport.as_ref().unwrap().renderer.drawn;
        if d.game > 0 && d.game_pending == 0 {
            // (And one more frame: the area view's picture is drawn anew
            // as its animations step.)
            std::thread::sleep(std::time::Duration::from_millis(50));
            h.run_steps(2);
            return;
        }
        assert!(start.elapsed().as_secs() < 60, "the game's programs never drew: {d:?}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The area view's Shaders switch: on by default (the setting not yet
/// chosen: the other area view tests choose it off); off, Moonglow's own
/// shader; on, the area is drawn again with the game's own shaders (the
/// stock lit programs for the tiles), and the choice is kept in the
/// settings; off again, with Moonglow's own.
#[test]
fn the_area_view_s_shaders_switch_draws_with_the_game_s_shaders() {
    let Some((mut h, area)) = area_harness("shaders-switch") else { return };
    h.state_mut().settings.game_shaders = None;
    assert!(h.state().settings.game_shaders());
    let drawn = |h: &Harness<'_, Moonglow>| h.state().viewport.as_ref().unwrap().renderer.drawn;
    until_the_game_draws(&mut h);
    area_click(&mut h, "Shaders");
    h.run_steps(3);
    assert_eq!(h.state().settings.game_shaders, Some(false));
    let pictures = h.state().area_views[&area].pictures;
    assert!(pictures > 0);
    assert_eq!(drawn(&h).game, 0);
    area_click(&mut h, "Shaders");
    h.run_steps(1);
    // (Its programs made while the view goes on: Moonglow's shader first.)
    assert!(drawn(&h).game_pending > 0 || drawn(&h).game > 0, "{:?}", drawn(&h));
    until_the_game_draws(&mut h);
    assert_eq!(h.state().settings.game_shaders, Some(true));
    assert!(h.state().area_views[&area].pictures > pictures, "drawn again");
    let vp = h.state().viewport.as_ref().unwrap();
    assert!(vp.renderer.game_shaders);
    assert_eq!(vp.renderer.game_shader_failures(), &[]);
    assert!(drawn(&h).game > 0, "{:?}", drawn(&h));
    // Kept as the settings are.
    let saved = serde_json::to_string(&h.state().settings).unwrap();
    let read: mg_ui::Settings = serde_json::from_str(&saved).unwrap();
    assert!(read.game_shaders());
    area_click(&mut h, "Shaders");
    h.run_steps(3);
    assert_eq!(h.state().settings.game_shaders, Some(false));
    assert_eq!(drawn(&h).game, 0);
}

/// The mean colour and the mean saturation (HSV, 0 to 1) of a picture.
fn mean_and_saturation(img: &image::RgbaImage) -> ([f64; 3], f64) {
    let (mut sum, mut sat) = ([0f64; 3], 0f64);
    for p in img.pixels() {
        for (c, s) in sum.iter_mut().enumerate() {
            *s += f64::from(p[c]);
        }
        let (max, min) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
        if max > 0 {
            sat += f64::from(max - min) / f64::from(max);
        }
    }
    let n = f64::from(img.width() * img.height()).max(1.0);
    (sum.map(|s| s / n), sat / n)
}

/// A stock interior lit (by default the Chapter 1 smithy, `pensmithy1`:
/// `tin01`, its tiles' lights and the night's; `MG_INTERIOR=module.nwm:area`
/// another) looks alike in the area view with the Shaders switch on (the
/// game's own shaders) and off (Moonglow's): the same colours and as
/// saturated, to within a level of 255. A builder saw the view darker,
/// grayer and colder with the switch on (Heed, on 2.5.1); with the stock
/// shaders it isn't (the client agrees with both: `area_lighting_look`
/// in `client_render.rs`), and a hak's or the override's `inc_lighting`
/// (as The Domains of Dread's diffuse wrap) is what changes the switch's
/// side alone, as it changes the game's. Pictures in
/// `target/test-output/ui-interior-shaders/`.
#[test]
fn a_stock_interior_looks_alike_with_the_shaders_on_and_off() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let which = std::env::var("MG_INTERIOR").unwrap_or_else(|_| "Chapter1.nwm:pensmithy1".into());
    let (file, name) = which.split_once(':').expect("module.nwm:area");
    let source = mg_module::Module::open(&root.join("data/nwm").join(file)).unwrap();
    let from = ResRef::from_str(name).unwrap();
    let are = source.gff(&ResKey::new(from, ResType::ARE)).unwrap().unwrap();
    let tileset = are.root.resref("Tileset").unwrap().to_string();
    let side = are.root.int("Width").unwrap().max(are.root.int("Height").unwrap()) as u32;
    // The area made the stock one (under its own name, its scripts and
    // creatures left out: they walk), lit as it is.
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let read = |t| source.gff(&ResKey::new(from, t)).unwrap().unwrap();
        let (mut are, mut git) = (read(ResType::ARE), read(ResType::GIT));
        are.root.set("ResRef", mg_gff::Value::resref(area));
        for label in ["OnEnter", "OnExit", "OnHeartbeat", "OnUserDefined"] {
            are.root.set(label, mg_gff::Value::resref(ResRef::EMPTY));
        }
        git.root.set("Creature List", mg_gff::Value::List(Vec::new()));
        m.set_gff(ResKey::new(area, ResType::ARE), &are).unwrap();
        m.set_gff(ResKey::new(area, ResType::GIT), &git).unwrap();
    };
    let Some((mut h, area)) =
        area_harness_with("interior-shaders", &tileset, None, side, None, &prepare)
    else {
        return;
    };
    game_shaders_ready(&mut h);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    let dir = mg_testkit::scratch_dir("ui-interior-shaders");
    let (w, d) = (are.root.int("Width").unwrap() as f32, are.root.int("Height").unwrap() as f32);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        assert!(view.lit, "lit at first");
        view.grid = false;
        if let Some(o) = view.orbit.as_mut() {
            o.target = glam::Vec3::new(w * 5.0, d * 5.0, 0.0);
            (o.distance, o.pitch, o.yaw) = (22.0, 0.85, (-90f32).to_radians());
        }
    }
    let picture = |h: &mut Harness<'_, Moonglow>, on: bool| {
        h.state_mut().settings.game_shaders = Some(on);
        h.hover_at(egui::pos2(5.0, 5.0));
        h.run_steps(3);
        if on {
            until_the_game_draws(h);
            let vp = h.state().viewport.as_ref().unwrap();
            assert_eq!(vp.renderer.game_shader_failures(), &[]);
        } else {
            h.run_steps(3);
        }
        let r = h.state().area_views[&area].rect;
        let ppp = h.ctx.pixels_per_point();
        let img = h.render().expect("render");
        let img = crop_rect(&img, r, ppp, 8.0);
        img.save(dir.join(if on { "on.png" } else { "off.png" })).unwrap();
        img
    };
    let (off, on) = (picture(&mut h, false), picture(&mut h, true));
    let ((a, sa), (b, sb)) = (mean_and_saturation(&off), mean_and_saturation(&on));
    eprintln!(
        "{which}: Shaders off ({:.1}, {:.1}, {:.1}) saturation {sa:.3}; on ({:.1}, {:.1}, {:.1}) \
         saturation {sb:.3}; {}",
        a[0],
        a[1],
        a[2],
        b[0],
        b[1],
        b[2],
        dir.display()
    );
    assert!(a.iter().sum::<f64>() > 30.0, "lit, not dark: {a:?}");
    for c in 0..3 {
        assert!((a[c] - b[c]).abs() < 1.0, "channel {c}: off {a:?}, on {b:?}");
    }
    assert!((sa - sb).abs() < 0.01, "saturation: off {sa}, on {sb}");
}

/// The changed pixels of two pictures of one size (any channel of red,
/// green and blue unlike), and the largest change of a channel.
fn picture_difference(a: &image::RgbaImage, b: &image::RgbaImage) -> (usize, u8) {
    assert_eq!(a.dimensions(), b.dimensions());
    let (mut changed, mut most) = (0, 0u8);
    for (p, q) in a.pixels().zip(b.pixels()) {
        let d = (0..3).map(|c| p[c].abs_diff(q[c])).max().unwrap_or(0);
        changed += usize::from(d > 0);
        most = most.max(d);
    }
    (changed, most)
}

/// Pictures of a stock area through the game's programs (the Shaders
/// switch on) at the shader quality Minimal and at High
/// (`Renderer::set_shader_quality` on the view's renderer), from one
/// camera, to look at: by default the Chapter 1 smithy, `pensmithy1`,
/// lit by its tiles' lights and its placeables' (`MG_INTERIOR=
/// module.nwm:area` another), its creatures left out (they walk). A third
/// picture at High again says what the view's own motion (a flame, a
/// flicker) changes between two pictures. The pictures and the
/// differences (changed pixels and the largest channel's change) in
/// `target/test-output/quality-pictures/`. Run by hand: it needs the
/// install and a GPU.
#[test]
#[ignore]
fn shader_quality_pictures_of_a_stock_area_at_minimal_and_high() {
    use mg_render::ShaderQuality;
    let Some(root) = mg_testkit::nwn_root() else { return };
    let which = std::env::var("MG_INTERIOR").unwrap_or_else(|_| "Chapter1.nwm:pensmithy1".into());
    let (file, name) = which.split_once(':').expect("module.nwm:area");
    let source = mg_module::Module::open(&root.join("data/nwm").join(file)).unwrap();
    let from = ResRef::from_str(name).unwrap();
    let are = source.gff(&ResKey::new(from, ResType::ARE)).unwrap().unwrap();
    let tileset = are.root.resref("Tileset").unwrap().to_string();
    let side = are.root.int("Width").unwrap().max(are.root.int("Height").unwrap()) as u32;
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let read = |t| source.gff(&ResKey::new(from, t)).unwrap().unwrap();
        let (mut are, mut git) = (read(ResType::ARE), read(ResType::GIT));
        are.root.set("ResRef", mg_gff::Value::resref(area));
        for label in ["OnEnter", "OnExit", "OnHeartbeat", "OnUserDefined"] {
            are.root.set(label, mg_gff::Value::resref(ResRef::EMPTY));
        }
        git.root.set("Creature List", mg_gff::Value::List(Vec::new()));
        m.set_gff(ResKey::new(area, ResType::ARE), &are).unwrap();
        m.set_gff(ResKey::new(area, ResType::GIT), &git).unwrap();
    };
    let Some((mut h, area)) =
        area_harness_with("shader-quality", &tileset, None, side, None, &prepare)
    else {
        return;
    };
    h.state_mut().settings.game_shaders = Some(true);
    h.run_steps(3);
    game_shaders_ready(&mut h);
    unfold_left_dock(&mut h);
    let dir = mg_testkit::scratch_dir("quality-pictures");
    let (w, d) = (are.root.int("Width").unwrap() as f32, are.root.int("Height").unwrap() as f32);
    let yaw = (-90f32).to_radians();
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.grid = false;
        if let Some(o) = view.orbit.as_mut() {
            o.target = glam::Vec3::new(w * 5.0, d * 5.0, 0.0);
            (o.distance, o.pitch, o.yaw) = (22.0, 0.85, yaw);
        }
    }
    // (The view keeps its picture until something changes: the camera
    // turned a little and put back, so that it is drawn anew.)
    let redraw = |h: &mut Harness<'_, Moonglow>| {
        for nudge in [0.01f32, 0.0] {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            if let Some(o) = view.orbit.as_mut() {
                o.yaw = yaw + nudge;
            }
            h.hover_at(egui::pos2(5.0, 5.0));
            h.run_steps(2);
        }
    };
    let picture = |h: &mut Harness<'_, Moonglow>, q: ShaderQuality, file: &str| {
        h.state_mut().viewport.as_mut().unwrap().renderer.set_shader_quality(q);
        redraw(h);
        until_the_game_draws(h);
        redraw(h);
        until_the_game_draws(h);
        let vp = h.state().viewport.as_ref().unwrap();
        assert_eq!(vp.renderer.game_shader_failures(), &[]);
        assert_eq!(vp.renderer.shader_quality(), q);
        let r = h.state().area_views[&area].rect;
        let ppp = h.ctx.pixels_per_point();
        let img = crop_rect(&h.render().expect("render"), r, ppp, 8.0);
        img.save(dir.join(file)).unwrap();
        img
    };
    let high = picture(&mut h, ShaderQuality::High, "high.png");
    let minimal = picture(&mut h, ShaderQuality::Minimal, "minimal.png");
    let again = picture(&mut h, ShaderQuality::High, "high-again.png");
    let (n, most) = picture_difference(&high, &minimal);
    let (n_again, most_again) = picture_difference(&high, &again);
    let pixels = high.width() * high.height();
    let report = format!(
        "{which}, {}x{} pixels\nMinimal against High: {n} pixels changed, largest channel change \
         {most}\nHigh again against High: {n_again} pixels changed, largest channel change \
         {most_again}\n",
        high.width(),
        high.height()
    );
    std::fs::write(dir.join("difference.txt"), &report).unwrap();
    eprintln!("{report}{} ({pixels} pixels)", dir.display());
}

/// A builder's area (the `.are` and `.git` of the folder `MG_HEED_AREA`,
/// by hand: Heed's armourer of October 2026; skipped without) in the area
/// view, lit, with fog, from the cameras `heed_armourer_look` in
/// `client_render.rs` compares with the client's pictures (where the
/// client's player stood, looking as its camera looks, at the view's own
/// field of view), the forge's fire burning as long as there: with the
/// Shaders switch off and on, and drawn as the comparison draws it
/// (`mg_area`'s scene, its particles stepped as long, and the renderer's
/// picture). The view must draw what that draws, with either switch.
/// Pictures in `target/test-output/ui-heed-area/`.
#[test]
#[ignore]
fn a_builders_area_in_the_view_draws_as_the_comparison() {
    let Some(folder) = std::env::var_os("MG_HEED_AREA").map(std::path::PathBuf::from) else {
        eprintln!("skipped: MG_HEED_AREA names no folder");
        return;
    };
    let read = |ext: &str| {
        let f = mg_testkit::files_with_ext(&folder, ext).into_iter().next().expect(ext);
        Gff::read(&std::fs::read(f).unwrap()).unwrap()
    };
    let (are, git) = (read("are"), read("git"));
    let tileset = are.root.resref("Tileset").unwrap().to_string();
    let side = are.root.int("Width").unwrap().max(are.root.int("Height").unwrap()) as u32;
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let (mut are, mut git) = (are.clone(), git.clone());
        are.root.set("ResRef", mg_gff::Value::resref(area));
        for label in ["OnEnter", "OnExit", "OnHeartbeat", "OnUserDefined"] {
            are.root.set(label, mg_gff::Value::resref(ResRef::EMPTY));
        }
        // (No waypoints: the client shows none.)
        git.root.set("WaypointList", mg_gff::Value::List(Vec::new()));
        m.set_gff(ResKey::new(area, ResType::ARE), &are).unwrap();
        m.set_gff(ResKey::new(area, ResType::GIT), &git).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("heed-area", &tileset, None, side, None, &prepare)
    else {
        return;
    };
    game_shaders_ready(&mut h);
    let dir = mg_testkit::scratch_dir("ui-heed-area");
    // (Where the client's player stood, the camera's facing, its pitch above
    // the ground and its distance: `heed_armourer_look`'s cameras.)
    let cameras = [
        ("north", glam::Vec3::new(20.0, 15.5, 0.0), 90f32, 40f32, 19f32),
        ("forge", glam::Vec3::new(23.7, 18.3, 0.0), 270.0, 46.0, 11.0),
        ("west", glam::Vec3::new(25.0, 13.0, 0.0), 180.0, 46.0, 11.0),
        ("east", glam::Vec3::new(16.0, 20.0, 0.0), 0.0, 46.0, 11.0),
    ];
    // (The view steps its animations by the harness's 1/60 s.)
    let burning = 8.0;
    let frames = (burning * 60.0) as usize;
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        assert!(view.lit, "lit at first");
        (view.grid, view.fog) = (false, true);
    }
    let mut failures = Vec::new();
    for (name, pc, facing, pitch, distance) in cameras {
        let orbit = mg_ui::area_view::Orbit {
            target: pc + glam::Vec3::Z * 1.25,
            yaw: (facing + 180.0).to_radians(),
            pitch: pitch.to_radians(),
            distance,
        };
        let mut pictures = Vec::new();
        for on in [false, true] {
            h.state_mut().settings.game_shaders = Some(on);
            {
                let view = h.state_mut().area_views.get_mut(&area).unwrap();
                view.orbit = Some(orbit);
            }
            h.hover_at(egui::pos2(5.0, 5.0));
            h.run_steps(3);
            if on {
                until_the_game_draws(&mut h);
            }
            h.run_steps(frames);
            let r = h.state().area_views[&area].rect;
            let ppp = h.ctx.pixels_per_point();
            let img = h.render().expect("render");
            let img = crop_rect(&img, r, ppp, 0.0);
            img.save(dir.join(format!("{name}_{}.png", if on { "on" } else { "off" }))).unwrap();
            pictures.push(img);
        }
        // The comparison's picture of the same camera.
        let app = h.state();
        let (vp, game) = (app.viewport.as_ref().unwrap(), app.game.as_deref().unwrap());
        let model = app.area_views[&area].model.as_ref().unwrap();
        let (w, ht) = (pictures[0].width(), pictures[0].height());
        let scene = mg_area::AreaScene::new(&vp.gpu, game, model);
        let mut view = mg_area::View { lit: true, fog: true, ..mg_area::View::of(model) };
        for kind in [
            mg_rules::ObjectKind::Encounter,
            mg_rules::ObjectKind::Sound,
            mg_rules::ObjectKind::Store,
            mg_rules::ObjectKind::Trigger,
            mg_rules::ObjectKind::Waypoint,
        ] {
            view.show[kind.index()] = false;
        }
        let camera = orbit.camera();
        let mut sims = std::collections::HashMap::new();
        for frame in 0..frames {
            view.time = frame as f32 / 60.0;
            scene.particles(model, &view, &mut sims, 1.0 / 60.0, camera.view());
        }
        view.time = burning;
        let mut s = scene.scene(model, &view);
        s.particles = scene.particles(model, &view, &mut sims, 1.0 / 60.0, camera.view());
        let mut r = mg_render::Renderer::new(&vp.gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        let direct = r.render_image(&vp.gpu, &game.resman, &s, &camera, w, ht);
        let direct = image::RgbaImage::from_raw(w, ht, direct.data).unwrap();
        direct.save(dir.join(format!("{name}_comparison.png"))).unwrap();
        // (Clear of the view's edges, where its toolbar and frame are.)
        let inner = |img: &image::RgbaImage| {
            let (iw, ih) = (img.width(), img.height());
            image::imageops::crop_imm(img, iw / 10, ih / 10, iw * 8 / 10, ih * 8 / 10).to_image()
        };
        let (c, _) = mean_and_saturation(&inner(&direct));
        for (switch, img) in ["off", "on"].into_iter().zip(&pictures) {
            let (m, _) = mean_and_saturation(&inner(img));
            eprintln!(
                "{name} (Shaders {switch}): the view ({:.1}, {:.1}, {:.1}), the comparison's \
                 ({:.1}, {:.1}, {:.1})",
                m[0], m[1], m[2], c[0], c[1], c[2]
            );
            if (0..3).any(|k| (m[k] - c[k]).abs() > 1.5) {
                failures.push(format!("{name} (Shaders {switch}): {m:.1?} against {c:.1?}"));
            }
        }
    }
    eprintln!("{}", dir.display());
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The area view with The Domains of Dread's tileset and shaders (its haks
/// where `MOONGLOW_HAKS` has them, linked into a scratch user folder; the
/// haks themselves untouched; skipped without): a field of `mst04` tiles
/// whose trees' leaves and plants sway by its custom shaders. With the
/// Shaders switch off the view holds still from one moment to the next;
/// on, it is drawn otherwise (its own lighting, `tdod_shaders`'
/// `inc_lighting`), and moves. Pictures in
/// `target/test-output/ui-area-tdod-shaders/` to look at.
#[cfg(unix)]
#[test]
fn tdod_s_wind_shaders_move_in_the_area_view() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let Some(root) = mg_testkit::nwn_root() else { return };
    let Some(haks) = mg_testkit::builder_hak_dirs()
        .into_iter()
        .find(|d| d.join("tdod_t_tap.hak").is_file() && d.join("tdod_shaders.hak").is_file())
    else {
        eprintln!("skipped: no tdod_t_tap.hak in MOONGLOW_HAKS");
        return;
    };
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-area-tdod-shaders");
    let user = user_folder(&dir, &["hak"]);
    let names = ["tdod_shaders", "tdod_t_tap"];
    for name in names {
        let file = format!("{name}.hak");
        mg_testkit::link_or_copy(&haks.join(&file), &user.join("hak").join(&file)).unwrap();
    }
    // A module on a stock tileset, made Medieval Rural's field of TDoD's
    // `mst04` tiles 42 and 48 (trees and plants of the wind shaders).
    let game = game_data_in(&root, Some(user.clone()));
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Wind", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&key).unwrap().unwrap();
    are.root.set("Tileset", mg_gff::Value::ResRef(b"mst04".to_vec()));
    for (i, t) in are.root.list_mut("Tile_List").unwrap().iter_mut().enumerate() {
        t.set("Tile_ID", mg_gff::Value::Int(if i % 2 == 0 { 42 } else { 48 }));
        t.set("Tile_Orientation", mg_gff::Value::Int(0));
        t.set("Tile_Height", mg_gff::Value::Int(0));
    }
    m.set_gff(key, &are).unwrap();
    let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
    let list = mg_module::attach::hak_list(&ifo.root, &names.map(String::from));
    ifo.root.set("Mod_HakList", list);
    m.set_gff(ifo_key, &ifo).unwrap();
    let path = dir.join("wind.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();

    let mut app = game_app(&root, Some(user.clone()));
    app.set_render_state(rs.clone());
    // (Off first, as the test compares the two.)
    app.settings.game_shaders = Some(false);
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    let mut h = area_gpu_harness(app, rs, 1200.0, 900.0);
    h.run_steps(20);
    // Close on the trees, from low down.
    if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
        o.target = glam::Vec3::new(5.0, 10.0, 2.0);
        (o.distance, o.pitch) = (16.0, 0.35);
    }
    h.run_steps(10);
    let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let img = h.render().expect("render");
        img.save(dir.join(format!("{name}.png"))).unwrap();
        img
    };
    let differ = |a: &image::RgbaImage, b: &image::RgbaImage| {
        a.pixels().zip(b.pixels()).filter(|(p, q)| (0..3).any(|i| p[i].abs_diff(q[i]) > 2)).count()
    };
    let off = [shot(&mut h, "off_a"), {
        h.run_steps(30);
        shot(&mut h, "off_b")
    }];
    area_click(&mut h, "Shaders");
    until_the_game_draws(&mut h);
    let on_a = shot(&mut h, "on_a");
    h.run_steps(30);
    let on_b = shot(&mut h, "on_b");
    let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    let drawn = h.state().viewport.as_ref().unwrap().renderer.drawn;
    let (still, moved, changed) =
        (differ(&off[0], &off[1]), differ(&on_a, &on_b), differ(&off[1], &on_a));
    eprintln!("{drawn:?}; off {still} pixels moved, on {moved}; {changed} changed by the switch");
    assert!(
        !log.iter().any(|l| l.contains("drawn with Moonglow's own")),
        "no program failed: {log:?}"
    );
    assert!(drawn.game > 0 && drawn.timed > 0, "{drawn:?}");
    assert!(changed > 1000, "the switch changes the view: {changed}");
    assert!(moved > still + 200, "the wind moves it: {moved} against {still}");
}

/// A hak's include overrides the stock one through the load order
/// (`docs/shaders-proposal.md`, M4): an area of The Domains of Dread's
/// `mst04` tiles (`MOONGLOW_HAKS`; skipped without), drawn by the game's
/// shaders with `tdod_shaders.hak` attached (its `inc_lighting`, a
/// diffuse-wrap lighting, over the stock one) and without it, and with the
/// switch off. Pictures in `target/test-output/ui-area-tdod-lighting/`
/// (`with.png`, `without.png`, `off_with.png`, `off_without.png`).
#[cfg(unix)]
#[test]
fn tdod_s_inc_lighting_changes_the_area_view_through_the_load_order() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let Some(root) = mg_testkit::nwn_root() else { return };
    let Some(haks) = mg_testkit::builder_hak_dirs()
        .into_iter()
        .find(|d| d.join("tdod_t_tap.hak").is_file() && d.join("tdod_shaders.hak").is_file())
    else {
        eprintln!("skipped: no tdod_t_tap.hak in MOONGLOW_HAKS");
        return;
    };
    mg_testkit::gpu::hold();
    if mg_render::Gpu::headless().is_none() {
        eprintln!("skipped: no GPU adapter");
        return;
    }
    let dir = mg_testkit::scratch_dir("ui-area-tdod-lighting");
    let user = user_folder(&dir, &["hak"]);
    for name in ["tdod_shaders", "tdod_t_tap"] {
        let file = format!("{name}.hak");
        mg_testkit::link_or_copy(&haks.join(&file), &user.join("hak").join(&file)).unwrap();
    }
    let game = game_data_in(&root, Some(user.clone()));
    // The area: 4 by 4 of mst04's first tiles, in a module listing the
    // haks given.
    let module = |haks: &[&str], file: &str| {
        let mut rng = fastrand::Rng::with_seed(7);
        let mut m = new_module(&game, "Lighting", &mut rng).unwrap();
        let spec = AreaSpec {
            name: "Field".into(),
            tileset: ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("Tileset", mg_gff::Value::ResRef(b"mst04".to_vec()));
        for (i, t) in are.root.list_mut("Tile_List").unwrap().iter_mut().enumerate() {
            t.set("Tile_ID", mg_gff::Value::Int(i as i32));
            t.set("Tile_Orientation", mg_gff::Value::Int(0));
            t.set("Tile_Height", mg_gff::Value::Int(0));
        }
        m.set_gff(key, &are).unwrap();
        let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
        let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
        let names: Vec<String> = haks.iter().map(|h| h.to_string()).collect();
        let list = mg_module::attach::hak_list(&ifo.root, &names);
        ifo.root.set("Mod_HakList", list);
        m.set_gff(ifo_key, &ifo).unwrap();
        let path = dir.join(file);
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        (path, area)
    };
    // The area view of a module, the switch on or off, after the same
    // number of frames (the wind shaders' clock the same).
    let picture = |path: &std::path::Path, area: ResRef, on: bool, name: &str| {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = game_app(&root, Some(user.clone()));
        app.set_render_state(rs.clone());
        app.settings.game_shaders = Some(on);
        app.open_module(path);
        app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
        let mut h = area_gpu_harness(app, rs, 1200.0, 900.0);
        h.run_steps(20);
        if let Some(o) = h.state_mut().area_views.get_mut(&area).and_then(|v| v.orbit.as_mut()) {
            o.target = glam::Vec3::new(20.0, 20.0, 0.0);
            (o.distance, o.pitch) = (42.0, 0.8);
        }
        let mut steps = 20;
        let start = std::time::Instant::now();
        if on {
            loop {
                h.run_steps(1);
                steps += 1;
                let d = h.state().viewport.as_ref().unwrap().renderer.drawn;
                if d.game > 0 && d.game_pending == 0 {
                    break;
                }
                assert!(start.elapsed().as_secs() < 60, "the game's programs never drew: {d:?}");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        assert!(steps < 300, "{steps} frames to draw");
        h.run_steps(300 - steps);
        let img = h.render().expect("render");
        img.save(dir.join(format!("{name}.png"))).unwrap();
        let log: Vec<String> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
        assert!(
            !log.iter().any(|l| l.contains("drawn with Moonglow's own")),
            "no program failed: {log:?}"
        );
        img
    };
    let (with_path, area) = module(&["tdod_shaders", "tdod_t_tap"], "with.mod");
    let (without_path, area2) = module(&["tdod_t_tap"], "without.mod");
    assert_eq!(area, area2);
    let with = picture(&with_path, area, true, "with");
    let without = picture(&without_path, area, true, "without");
    let off_with = picture(&with_path, area, false, "off_with");
    let off_without = picture(&without_path, area, false, "off_without");
    // (The area view's picture: the window around it names the module.)
    let view = |a: &image::RgbaImage| image::imageops::crop_imm(a, 270, 220, 660, 500).to_image();
    let (with, without, off_with, off_without) =
        (view(&with), view(&without), view(&off_with), view(&off_without));
    let differ = |a: &image::RgbaImage, b: &image::RgbaImage| {
        a.pixels().zip(b.pixels()).filter(|(p, q)| (0..3).any(|i| p[i].abs_diff(q[i]) > 2)).count()
    };
    let brightness = |a: &image::RgbaImage| {
        a.pixels().map(|p| (f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])) / 3.0).sum::<f64>()
            / f64::from(a.width() * a.height())
    };
    let (lit, off) = (differ(&with, &without), differ(&off_with, &off_without));
    eprintln!(
        "with tdod_shaders' inc_lighting {lit} pixels differ from without it (brightness {:.1} \
         against {:.1}); with the switch off {off} (brightness {:.1}, {:.1})",
        brightness(&with),
        brightness(&without),
        brightness(&off_with),
        brightness(&off_without),
    );
    // The hak's include changes what the game's shaders draw, and nothing
    // of Moonglow's own.
    assert!(lit > 50_000, "{lit}");
    assert!(off == 0, "{off}");
}

#[test]
fn a_preview_follows_its_blueprint_s_editor() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-preview-live");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.open_module(&path);
    // A human of parts, in the module, its preview open beside its editor.
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named("nw_bandit001", ResType::UTC).unwrap().into_owned();
    let key = ResKey::parse("live_look", ResType::UTC).unwrap();
    let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "copy",
        vec![
            mg_edit::Edit::SetResource { key, data: Some(data) },
            set("Appearance_Type", mg_gff::Value::Word(6)),
            set("Appearance_Head", mg_gff::Value::Byte(1)),
        ],
    )));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 1000.0, 700.0);
    h.run_steps(4);
    let head = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let p = h.state().model_views[&mg_ui::model_view::Source::Resource(key)]
            .preview()
            .expect("a preview");
        p.parts.iter().map(|p| p.model.clone()).filter(|m| m.contains("_head")).collect()
    };
    assert_eq!(head(&h), ["pmh0_head001"]);
    // The editor changes the head: the open preview shows the new one.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Head",
        vec![set("Appearance_Head", mg_gff::Value::Byte(3))],
    )));
    h.run_steps(4);
    assert_eq!(head(&h), ["pmh0_head003"]);
}

#[test]
fn placed_objects_preview_as_placed() {
    use mg_module::instances::{Placement, Placing, instance};
    let Some((mut h, area)) = area_harness("instance-preview") else { return };
    // A human of parts, placed in the area.
    let git = ResKey::new(area, ResType::GIT);
    let entry = {
        let game = h.state().game.as_deref().unwrap();
        let data = game.resman.get_named("nw_bandit001", ResType::UTC).unwrap();
        let mut bp = Gff::read(&data).unwrap().root;
        bp.set("Appearance_Type", mg_gff::Value::Word(6));
        bp.set("Appearance_Head", mg_gff::Value::Byte(1));
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [25.0, 25.0, 0.0], rotation: 0.0 };
        instance(&placing, ResType::UTC, &bp, at, &[]).unwrap()
    };
    let path = mg_edit::GffPath::root().item("Creature List", 0);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "place",
        vec![mg_edit::Edit::InsertItem {
            key: git,
            path: mg_edit::GffPath::root(),
            list: "Creature List".into(),
            index: 0,
            item: entry,
        }],
    )));
    h.state_mut()
        .actions
        .push(mg_ui::Action::OpenTab(Tab::InstanceModel { area, path: path.clone() }));
    h.run_steps(4);
    let source = mg_ui::model_view::Source::Instance { area, path: path.clone() };
    let head = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let p = h.state().model_views[&source].preview().expect("a preview of the placed creature");
        p.parts.iter().map(|p| p.model.clone()).filter(|m| m.contains("_head")).collect()
    };
    assert_eq!(head(&h), ["pmh0_head001"]);
    // Its Properties change its head (both fields, as the editor sets them:
    // a placed creature has EE's wide one too): the preview follows.
    let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
        key: git,
        path: path.clone(),
        label: label.into(),
        value: Some(value),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Head",
        vec![
            set("Appearance_Head", mg_gff::Value::Byte(3)),
            set("xAppearance_Head", mg_gff::Value::Word(3)),
        ],
    )));
    h.run_steps(4);
    assert_eq!(head(&h), ["pmh0_head003"]);
}

#[test]
fn a_store_s_preview_lists_what_it_sells() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-store-preview");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    // The thieves' store of Hordes of the Underdark (its jewelry page has
    // rings and amulets), as the palette's double click opens it.
    let key = ResKey::parse("x2_storethief001", ResType::UTM).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = harness(app, 1200.0, 900.0);
    h.run_steps(3);
    assert!(h.query_by_label_contains("no preview").is_none());
    h.get_by_label("Blueprint ResRef");
    h.get_by_label_contains("Rings & Amulets (");
}

/// An item in its preview: one modeled lying (a sword) is stood up; a
/// helmet and a shield, modeled as worn, are shown so, a shield from its
/// front (a builder's report: they came up on their sides).
#[test]
fn helmets_and_shields_preview_as_worn() {
    let root = mg_testkit::corpus!();
    let mut app = game_app(&root, None);
    for name in ["nw_wswls001", "nw_arhe001", "nw_ashsw001"] {
        let key = ResKey::parse(name, ResType::UTI).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    }
    let mut h = window_harness(app);
    h.run();
    let view = |name: &str| {
        let key = ResKey::parse(name, ResType::UTI).unwrap();
        let v = &h.state().model_views[&mg_ui::model_view::Source::Resource(key)];
        (v.stood(), v.orbit.yaw.to_degrees().round())
    };
    assert_eq!(view("nw_wswls001"), (true, 60.0), "a sword stood up");
    assert_eq!(view("nw_arhe001"), (false, 60.0), "a helmet as worn");
    assert_eq!(view("nw_ashsw001"), (false, 240.0), "a shield as worn, from its front");
}

/// An item stood up in its viewer shows its broad side: a sword and a
/// dagger their flats, not their edges (turned a quarter about their
/// length from how they stood before), a battleaxe its blades; a bow,
/// broad side on as it lies, is stood as it was (GitHub issue 7).
#[test]
fn an_item_stood_up_shows_its_broad_side() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    let names = ["nw_wswls001", "nw_wswdg001", "nw_waxbt001", "nw_wbwln001"];
    for name in names {
        let key = ResKey::parse(name, ResType::UTI).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    }
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run_steps(2);
    let plain = glam::Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
    for name in names {
        let key = ResKey::parse(name, ResType::UTI).unwrap();
        let v = &h.state().model_views[&mg_ui::model_view::Source::Resource(key)];
        assert!(v.stood(), "{name} stood up");
        let stand = v.stand();
        // (Its length up either way.)
        assert!(stand.transform_vector3(glam::Vec3::Y).abs_diff_eq(glam::Vec3::Z, 1e-5), "{name}");
        let turned = !stand.abs_diff_eq(plain, 1e-5);
        assert_eq!(turned, name != "nw_wbwln001", "{name} turned about its length");
    }
}

/// A placeable that is only an effect (flames, magic sparks: models with
/// emitters and no mesh) shows its particles in the area, while the
/// animations play.
#[test]
fn effect_placeables_show_their_particles_in_the_area() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("particles") else { return };
    h.run_steps(40);
    assert_eq!(h.state().area_views[&area].particles_shown, 0);
    h.state_mut().palette.selected = ResKey::parse("plc_flamelarge", ResType::UTP);
    let at = screen(&h, area, Vec3::new(15.0, 30.0, 0.0));
    h.hover_at(at);
    h.run_steps(2);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(30);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    assert_eq!(git.root.list("Placeable List").map(<[mg_gff::Struct]>::len), Some(1));
    assert!(h.state().area_views[&area].particles_shown > 0, "its particles are drawn");
    h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
    h.hover_at(at + egui::vec2(150.0, 150.0));
    h.run_steps(200);
    let img = h.render().expect("render");
    img.save(mg_testkit::scratch_dir("ui-area-particles").join("particles.png")).unwrap();
}

/// An area's picture is kept while nothing it shows changes (a frame is
/// drawn for every move of the pointer, and the picture is most of what a
/// frame costs): drawn again as its animations step, and at once when the
/// camera moves, the view is set to show something else, or the area is
/// edited.
#[test]
fn an_area_s_picture_is_kept_until_something_in_it_changes() {
    let Some((mut h, area)) = area_harness("picture-kept") else { return };
    h.run_steps(10);
    let pictures = |h: &Harness<'static, Moonglow>| h.state().area_views[&area].pictures;
    let mut now = h.ctx.input(|i| i.time);
    let mut frame = |h: &mut Harness<'static, Moonglow>, later: f64| {
        now += later;
        h.input_mut().time = Some(now);
        h.run_steps(1);
    };
    frame(&mut h, 0.25);
    let drawn = pictures(&h);
    // Frames a 200th of a second apart: the same picture.
    for _ in 0..5 {
        frame(&mut h, 0.005);
    }
    assert_eq!(pictures(&h), drawn, "kept from frame to frame");
    // The animations step some 25 times a second.
    frame(&mut h, 0.03);
    assert_eq!(pictures(&h), drawn + 1, "drawn as the animations step");
    // The camera turned: at once.
    h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap().yaw += 0.1;
    frame(&mut h, 0.005);
    assert_eq!(pictures(&h), drawn + 2, "drawn as the camera moves");
    // By night.
    h.state_mut().area_views.get_mut(&area).unwrap().night ^= true;
    frame(&mut h, 0.005);
    assert_eq!(pictures(&h), drawn + 3, "drawn as the view changes");
    // The pointer over it, with nothing to place: the same picture.
    let waypoint = screen(&h, area, glam::Vec3::new(20.0, 20.0, 0.9));
    h.hover_at(waypoint);
    frame(&mut h, 0.005);
    h.hover_at(waypoint + egui::vec2(3.0, 0.0));
    frame(&mut h, 0.005);
    assert_eq!(pictures(&h), drawn + 3, "kept under the pointer");
    // The area edited (a waypoint deleted).
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Waypoint, 0)];
    h.key_press(egui::Key::Delete);
    frame(&mut h, 0.005);
    frame(&mut h, 0.005);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    assert_eq!(git.root.list("WaypointList").map(<[mg_gff::Struct]>::len), Some(1));
    assert!(pictures(&h) > drawn + 3, "drawn as the area changes");
    let drawn = pictures(&h);
    for _ in 0..3 {
        frame(&mut h, 0.005);
    }
    assert_eq!(pictures(&h), drawn, "and kept again");
}

/// Area Properties › Grass: the tileset's grass turned off, grass added
/// to a surface material, each one step to undo, stored in the GIT where
/// the game reads it (and kept when the module is saved), and grown in
/// the area's view; the toolbar's Grass switch shows it or not, in the
/// picture.
#[test]
fn grass_is_set_in_area_properties_and_grown_in_the_view() {
    for shaders in [false, true] {
        with_game_shaders(shaders, grass_is_set_in_area_properties_and_grown_in_the_view_in);
    }
}

fn grass_is_set_in_area_properties_and_grown_in_the_view_in() {
    use mg_area::grass::{AreaGrass, GRASS_MATERIAL};
    let Some((mut h, area)) = area_harness("grass") else { return };
    game_shaders_ready(&mut h);
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.target = glam::Vec3::new(20.0, 20.0, 0.0);
        (o.pitch, o.yaw, o.distance) = (35f32.to_radians(), -60f32.to_radians(), 9.0);
    }
    h.run_steps(3);
    let grown = |h: &Harness<'_, Moonglow>| -> Vec<(u32, String)> {
        let view = &h.state().area_views[&area];
        let grown = view.grass_grown().unwrap_or(&[]);
        grown.iter().map(|(m, l)| (*m, l.texture.clone())).collect()
    };
    // The tileset's (ttr01: `grass` on grass faces).
    assert_eq!(grown(&h), [(GRASS_MATERIAL, "grass".to_string())]);
    // In the picture, and gone with the toolbar's switch.
    let with = h.render().expect("render");
    area_click(&mut h, "Grass");
    h.run_steps(3);
    assert!(h.state().settings.no_grass);
    let without = h.render().expect("render");
    let changed = with
        .pixels()
        .zip(without.pixels())
        .filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 24))
        .count();
    assert!(changed > 20_000, "the grass changed {changed} pixels");
    area_click(&mut h, "Grass");
    h.run_steps(3);
    assert!(!h.state().settings.no_grass);

    let git = ResKey::new(area, ResType::GIT);
    let stored = |h: &mut Harness<'_, Moonglow>| {
        AreaGrass::read(&h.state_mut().ws.as_mut().unwrap().doc(&git).unwrap().root)
    };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(5);
    // (The window's page: the palette has a Grass terrain too.)
    h.get_all_by_label("Grass").last().unwrap().click();
    h.run_steps(3);
    h.get_by_label("Grow the tileset's grass on Grass faces").click();
    h.run_steps(3);
    assert!(stored(&mut h).default_disabled);
    assert!(grown(&h).is_empty(), "nothing grows: {:?}", grown(&h));
    // Grass of the area's own on dirt: the tileset's, as a start.
    h.get_by_label("Add Grass to…").click();
    h.run_steps(2);
    // The materials the area's tiles have first (ttr01's field: grass,
    // stone, and its edges' nonwalk), the others after, below the line
    // (no dirt or lava in this field). Picture:
    // `target/test-output/ui-area-grass/add-grass-to.png`.
    let y = |h: &Harness<'_, Moonglow>, label: &str| h.get_by_label(label).rect().center().y;
    let line = y(&h, "Not on this area's tiles (nothing grows until a tile has it)");
    h.render()
        .expect("render")
        .save(mg_testkit::output_dir("ui-area-grass").join("add-grass-to.png"))
        .unwrap();
    assert!(y(&h, "Grass (3)") < line && y(&h, "Stone (4)") < line);
    assert!(y(&h, "Grass (3)") < y(&h, "Stone (4)"), "the most of the ground first");
    assert!(y(&h, "Dirt (1)") > line && y(&h, "Lava (15)") > line);
    h.get_by_label("Dirt (1)").click();
    h.run_steps(3);
    // Grass on dirt, which no tile has: said so.
    assert!(
        h.query_by_label("No face of this area's tiles is of this material: nothing grows here.")
            .is_some()
    );
    h.render()
        .expect("render")
        .save(mg_testkit::output_dir("ui-area-grass").join("own-grass.png"))
        .unwrap();
    let now = stored(&mut h);
    assert_eq!(now.overrides.len(), 1);
    assert_eq!(now.overrides[0].material, 1);
    assert_eq!(now.overrides[0].look.texture, "grass");
    assert_eq!(now.overrides[0].look.height, 1.2);
    assert_eq!(grown(&h), [(1, "grass".to_string())]);
    // Its density dragged: grown in the view as it goes, set when let go.
    let density = |h: &Harness<'_, Moonglow>| {
        h.state().area_views[&area].grass_grown().unwrap_or(&[]).first().map(|(_, l)| l.density)
    };
    let field = h.get_by_value("5.00").rect().center();
    h.hover_at(field);
    press(&h, field, true, egui::Modifiers::NONE);
    for k in 1..=10 {
        h.hover_at(field + egui::vec2(8.0 * k as f32, 0.0));
        h.run_steps(1);
    }
    h.run_steps(2);
    let dragged = density(&h).unwrap();
    assert!(dragged > 5.5, "grown at {dragged} while dragged");
    assert_eq!(stored(&mut h).overrides[0].look.density, 5.0, "not set yet");
    press(&h, field + egui::vec2(80.0, 0.0), false, egui::Modifiers::NONE);
    h.run_steps(3);
    let set = stored(&mut h).overrides[0].look.density;
    assert!(set > 5.5, "set to {set}");
    assert_eq!(density(&h), Some(set));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert_eq!(stored(&mut h).overrides[0].look.density, 5.0, "the drag, one step");
    // Each a step of its own.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(3);
    assert!(stored(&mut h).overrides.is_empty());
    h.state_mut().actions.push(mg_ui::Action::Redo);
    h.run_steps(3);
    assert_eq!(stored(&mut h).overrides.len(), 1);
    h.get_by_label("OK").click();
    h.run_steps(3);
    // Saved, and read again from the file.
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    let location = h.state().ws.as_ref().unwrap().module.location.clone();
    let Some(ModuleLocation::Archive(path)) = location else { panic!("{location:?}") };
    let back = mg_module::Module::open(&path).unwrap();
    let saved = AreaGrass::read(&back.gff(&git).unwrap().unwrap().root);
    assert_eq!(saved, stored(&mut h));
    assert!(saved.default_disabled && saved.overrides[0].material == 1);
}

/// A field of one grass tile model, every tile turned alike, seen from
/// high over it: the grass and what it changes in the picture (four times
/// as bright), in `target/test-output/ui-area-grass-repeat/`, to look at
/// (each tile grew the same clumps, a pattern tile by tile, before the
/// tiles of one model grew a few kinds of grass by their places).
#[test]
#[ignore = "a look at grass over a field of one tile model"]
fn grass_over_a_field_of_one_tile_looks() {
    for shaders in [false, true] {
        with_game_shaders(shaders, grass_over_a_field_of_one_tile_looks_in);
    }
}

fn grass_over_a_field_of_one_tile_looks_in() {
    let one_model = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        let tiles = are.root.list_mut("Tile_List").unwrap();
        let id = tiles[0].integer("Tile_ID").unwrap();
        for t in tiles.iter_mut() {
            t.set("Tile_ID", mg_gff::Value::Int(id as i32));
            t.set("Tile_Orientation", mg_gff::Value::Int(0));
        }
        m.set_gff(key, &are).unwrap();
    };
    let Some((mut h, area)) =
        area_harness_with("grass-repeat", "ttr01", None, 12, None, &one_model)
    else {
        return;
    };
    game_shaders_ready(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().grid = false;
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.target = glam::Vec3::new(60.0, 60.0, 0.0);
        (o.pitch, o.yaw, o.distance) = (1.2, -std::f32::consts::FRAC_PI_2, 70.0);
    }
    let dir = mg_testkit::output_dir("ui-area-grass-repeat");
    h.state_mut().settings.no_grass = false;
    h.run_steps(12);
    let with = h.render().expect("render");
    with.save(dir.join("with.png")).unwrap();
    h.state_mut().settings.no_grass = true;
    h.run_steps(12);
    let mut grass = h.render().expect("render");
    for (p, w) in grass.pixels_mut().zip(with.pixels()) {
        for c in 0..3 {
            p[c] = (w[c].abs_diff(p[c]) as u32 * 4).min(255) as u8;
        }
    }
    grass.save(dir.join("grass.png")).unwrap();
}

/// Dense grass (30 tufts a square meter) seen across a field, the camera
/// led forward a meter at a time over the distance where the view begins
/// to draw fewer of its tufts (45 m: `mg_area::grass::LEVELS`): pictures
/// in `target/test-output/ui-area-grass-band/`, to look at (the tufts
/// thinned at once at a tile's edge, a band, before they thinned over a
/// stretch of the field).
#[test]
#[ignore = "a look at grass thinned with distance"]
fn grass_thinned_with_distance_looks() {
    for shaders in [false, true] {
        with_game_shaders(shaders, grass_thinned_with_distance_looks_in);
    }
}

fn grass_thinned_with_distance_looks_in() {
    use mg_area::grass::{GRASS_MATERIAL, GrassOverride, set_override};
    let Some((mut h, area)) = area_harness_sized("grass-band", "ttr01", None, 12) else { return };
    game_shaders_ready(&mut h);
    let git = ResKey::new(area, ResType::GIT);
    let edits = {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let set = mg_area::tileset(&game, ResRef::from_str("ttr01").unwrap()).ok();
        let mut o = GrassOverride::new(GRASS_MATERIAL, set.as_ref());
        o.look.density = 30.0;
        let root = app.ws.as_mut().unwrap().doc(&git).unwrap().root.clone();
        set_override(git, &root, &o)
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Dense", edits)));
    h.run_steps(4);
    h.state_mut().area_views.get_mut(&area).unwrap().grid = false;
    let dir = mg_testkit::output_dir("ui-area-grass-band");
    for step in 0..4 {
        if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
            o.target = glam::Vec3::new(50.0 + 2.0 * step as f32, 60.0, 0.0);
            (o.pitch, o.yaw, o.distance) = (0.75, std::f32::consts::PI, 50.0);
        }
        h.state_mut().settings.no_grass = false;
        h.run_steps(12);
        let with = h.render().expect("render");
        with.save(dir.join(format!("step-{step}.png"))).unwrap();
        // What the grass changes, four times as bright: how dense it is
        // drawn, over the field.
        h.state_mut().settings.no_grass = true;
        h.run_steps(12);
        let mut grass = h.render().expect("render");
        for (p, w) in grass.pixels_mut().zip(with.pixels()) {
            for c in 0..3 {
                p[c] = (w[c].abs_diff(p[c]) as u32 * 4).min(255) as u8;
            }
        }
        grass.save(dir.join(format!("grass-{step}.png"))).unwrap();
    }
}

/// The area view's grass covers what the view shows, not a reach around
/// its focus (the owner's report: grass only near the camera's target, the
/// rest of a field bare): on a 32 by 32 field seen across from low down,
/// and from halfway up, the grass shows at the far parts of the view, a
/// hundred meters and more from the target, and on either side of it.
/// (It once ended 30 m from the target: there nothing changed.) Close up
/// it looks as it did (the pictures, `target/test-output/ui-area-grass-far/`,
/// before and after the change). From high up a tuft (an upright quad
/// seen from above, a meter high) is a pixel or two in a window this
/// size, and grass changes next to nothing in the picture, near the target
/// or far: the view from there is drawn, not judged.
#[test]
fn grass_covers_the_whole_view() {
    for shaders in [false, true] {
        with_game_shaders(shaders, grass_covers_the_whole_view_in);
    }
}

fn grass_covers_the_whole_view_in() {
    let Some((mut h, area)) = area_harness_sized("grass-far", "ttr01", None, 32) else { return };
    game_shaders_ready(&mut h);
    // (A view as large as the test's points want, whatever the toolbars
    // above it take: the grass far off is what is looked at.)
    h.set_size(egui::vec2(1600.0, 1000.0));
    h.run_steps(3);
    let dir = mg_testkit::output_dir("ui-area-grass-far");
    // (The views: the target, pitch, yaw and distance; and the points
    // far off in each where the grass must show.)
    let middle = glam::Vec3::new(160.0, 160.0, 0.0);
    let views = [
        ("high", middle, 0.9, -60f32.to_radians(), 420.0),
        ("across", middle, 0.3, -60f32.to_radians(), 50.0),
        ("halfway", middle, 0.6, -60f32.to_radians(), 150.0),
        ("close", glam::Vec3::new(20.0, 20.0, 0.0), 35f32.to_radians(), -60f32.to_radians(), 9.0),
    ];
    let mut bare = Vec::new();
    // (Without the grid, which would cover what is far off.)
    h.state_mut().area_views.get_mut(&area).unwrap().grid = false;
    for (name, target, pitch, yaw, distance) in views {
        if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
            o.target = target;
            (o.pitch, o.yaw, o.distance) = (pitch, yaw, distance);
        }
        let mut shots = Vec::new();
        for no_grass in [false, true] {
            h.state_mut().settings.no_grass = no_grass;
            // (Grown as the view comes to it: a few frames.)
            h.run_steps(12);
            let shot = h.render().expect("render");
            let what = if no_grass { "without" } else { "with" };
            shot.save(dir.join(format!("{name}-{what}.png"))).unwrap();
            shots.push(shot);
        }
        let view = &h.state().area_views[&area];
        let eye = view.camera().unwrap().eye;
        // Far off: a hundred meters and more past the target (looking
        // across), and around it on every side (from halfway up).
        let away = (target - eye).with_z(0.0).normalize();
        let side = away.cross(glam::Vec3::Z);
        let far: Vec<glam::Vec3> = match name {
            "across" => vec![target + away * 100.0, target + away * 150.0],
            "halfway" => vec![
                target + away * 40.0,
                target - away * 35.0,
                target + side * 50.0,
                target - side * 50.0,
            ],
            "close" => vec![target],
            _ => Vec::new(),
        };
        for p in far {
            let at = view.screen_pos(p).expect("in the view");
            assert!(
                view.rect.shrink(20.0).contains(at),
                "{name}: {p} at {at:?} is out of the view"
            );
            // (Close, a square of a few meters: grass grows in clumps, and
            // one of 40 pixels may fall between two.)
            let ppp = h.ctx.pixels_per_point();
            let half = ((if name == "close" { 80.0 } else { 20.0 }) * ppp).round() as u32;
            let (cx, cy) = pos_to_pixel(at, ppp);
            let (x0, y0) = (cx.saturating_sub(half), cy.saturating_sub(half));
            let x1 = (cx + half).min(shots[0].width());
            let y1 = (cy + half).min(shots[0].height());
            let changed = (x0..x1)
                .flat_map(|x| (y0..y1).map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    let (a, b) = (shots[0].get_pixel(x, y), shots[1].get_pixel(x, y));
                    (0..3).any(|c| a[c].abs_diff(b[c]) > 12)
                })
                .count();
            let (off, all) = (p.distance(eye), 4 * half * half);
            if changed <= all as usize / 40 {
                bare.push(format!(
                    "{name}: the grass at {p} ({off:.0} m from the eye) changed {changed} of \
                     {all} pixels"
                ));
            }
        }
    }
    assert!(bare.is_empty(), "{bare:#?}");
}

/// Grass sways in the wind, as the client's does (`mg_area::grass::sway`):
/// in a rural area of `WindPower` 2, seen low and close, the grass moves
/// between two moments a second apart, with Moonglow's shader and with
/// the game's; in one of 0 it stands still (only what else moves,
/// nothing at all here, changes). The pictures (the first moment, the
/// second, and what changed, four times as bright) are in
/// `target/test-output/ui-area-grass-sway/`.
#[test]
fn grass_sways_in_the_wind_with_either_shader() {
    let dir = mg_testkit::output_dir("ui-area-grass-sway");
    let mut moved = Vec::new();
    for wind in [0, 2] {
        let windy = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
            let key = ResKey::new(area, ResType::ARE);
            let mut are = m.gff(&key).unwrap().unwrap();
            are.root.set("WindPower", mg_gff::Value::Int(wind));
            m.set_gff(key, &are).unwrap();
        };
        let name = format!("grass-sway-{wind}");
        let Some((mut h, area)) = area_harness_with(&name, "ttr01", None, 4, None, &windy) else {
            return;
        };
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.grid = false;
        if let Some(o) = &mut view.orbit {
            o.target = glam::Vec3::new(20.0, 20.0, 0.0);
            (o.pitch, o.yaw, o.distance) = (0.25, -std::f32::consts::FRAC_PI_2, 6.0);
        }
        h.state_mut().settings.no_grass = false;
        for game in [false, true] {
            h.state_mut().settings.game_shaders = Some(game);
            if game {
                until_the_game_draws(&mut h);
            }
            h.run_steps(12);
            let a = h.render().expect("render");
            // (A second on: a quarter of the swing.)
            h.run_steps(60);
            let b = h.render().expect("render");
            let shader = if game { "game" } else { "own" };
            a.save(dir.join(format!("wind{wind}-{shader}-a.png"))).unwrap();
            b.save(dir.join(format!("wind{wind}-{shader}-b.png"))).unwrap();
            let mut changed = a.clone();
            let mut count = 0;
            for (p, q) in changed.pixels_mut().zip(b.pixels()) {
                count += usize::from((0..3).any(|c| p[c].abs_diff(q[c]) > 8));
                for c in 0..3 {
                    p[c] = (q[c].abs_diff(p[c]) as u32 * 4).min(255) as u8;
                }
            }
            changed.save(dir.join(format!("wind{wind}-{shader}-moved.png"))).unwrap();
            moved.push((wind, shader, count, a.width() as usize * a.height() as usize));
        }
    }
    eprintln!("pixels changed (wind, shader, changed, of): {moved:?}");
    for (wind, shader, count, all) in moved {
        if wind == 0 {
            assert_eq!(count, 0, "still without wind, {shader}'s shader");
        } else {
            assert!(count > all / 100, "the grass sways in wind {wind}, {shader}'s: {count}");
        }
    }
}

/// A builder's tinted placeables and wallpaper (The Domains of Dread's
/// colorway trial of 2026-11-06: its module `MG_TINT_MODULE`, opened from
/// a copy, with the user folder `MG_TEST_USER` that holds its haks;
/// skipped without), drawn by the game's shaders as the client drew them
/// (`docs/design/colorways.md` in that project): the rug with
/// `tdod_tint` blue beside the reference rug, its static copy untinted,
/// and the wallpaper the area's `tdod_wallpaper`. The locals taken out,
/// as in the Variables window, the rug and the wallpaper are drawn as
/// made at once. Pictures in `target/test-output/ui-tint-trial/`.
#[test]
#[ignore]
fn a_builders_tinted_placeables_and_wallpaper_draw_tinted() {
    let Some(module) = std::env::var_os("MG_TINT_MODULE").map(std::path::PathBuf::from) else {
        eprintln!("skipped: MG_TINT_MODULE names no module");
        return;
    };
    let (Some(root), Some(rs)) = (mg_testkit::nwn_root(), gpu()) else { return };
    let dir = mg_testkit::scratch_dir("ui-tint-trial");
    let path = dir.join("trial.mod");
    std::fs::copy(&module, &path).unwrap();
    let user = std::env::var_os("MG_TEST_USER").map(std::path::PathBuf::from);
    let install = mg_resman::GameInstall::new(&root, user, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(true);
    app.open_module(&path);
    let area = ResRef::from_str("tt_room").unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    let mut h = area_gpu_harness(app, rs, 1100.0, 800.0);
    h.run_steps(3);
    h.state_mut().area_views.get_mut(&area).unwrap().grid = false;
    // Looking north over the rugs (as the client's first picture), then
    // west along the wall papered on its north face (as its second).
    let orbits = [
        (glam::Vec3::new(10.0, 12.0, 0.0), 270f32, 55f32, 14f32),
        (glam::Vec3::new(10.5, 13.0, 2.0), 0.0, 10.0, 5.0),
    ];
    let ppp = h.ctx.pixels_per_point();
    let blue = |c: [f32; 3]| c[2] - c[0];
    // The rugs' middles (their models lie a little east of their
    // positions): tinted, the reference and the static one; and the wall.
    let points = [(5.6, 12.0, 0.0), (11.0, 12.0, 0.0), (15.6, 12.0, 0.0), (8.0, 10.1, 2.0)];
    let look = |h: &mut Harness<'_, Moonglow>, name: &str| -> [[f32; 3]; 4] {
        let mut out = [[0.0; 3]; 4];
        for (i, (target, yaw, pitch, distance)) in orbits.into_iter().enumerate() {
            h.state_mut().area_views.get_mut(&area).unwrap().orbit =
                Some(mg_ui::area_view::Orbit {
                    target,
                    yaw: yaw.to_radians(),
                    pitch: pitch.to_radians(),
                    distance,
                });
            h.hover_at(egui::pos2(5.0, 5.0));
            h.run_steps(3);
            until_the_game_draws(h);
            let img = h.render().unwrap();
            img.save(dir.join(format!("{name}_{i}.png"))).unwrap();
            let picked: &[usize] = if i == 0 { &[0, 1, 2] } else { &[3] };
            for &p in picked {
                let (x, y, z) = points[p];
                let at = screen(h, area, glam::Vec3::new(x, y, z));
                out[p] = mean_around(&img, ppp, at, 6.0);
            }
        }
        eprintln!("{name}: rug, reference, static, wall {out:?}");
        out
    };
    let [rug, plain, static_rug, wallpaper] = look(&mut h, "tinted");
    assert!(blue(rug) > blue(plain) + 20.0, "the rug is blue: {rug:?} against {plain:?}");
    assert!((blue(static_rug) - blue(plain)).abs() < 8.0, "the static one is not: {static_rug:?}");
    // The locals taken out: the rug's and the area's.
    let cleared = |path: mg_edit::GffPath| mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path,
        label: "VarTable".into(),
        value: Some(mg_gff::Value::List(Vec::new())),
    };
    let edits = vec![
        cleared(mg_edit::GffPath::root().item("Placeable List", 0)),
        cleared(mg_edit::GffPath::root()),
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Untint", edits)));
    let [rug_after, plain_after, _, wallpaper_after] = look(&mut h, "untinted");
    assert!((blue(rug_after) - blue(plain_after)).abs() < 8.0, "as made: {rug_after:?}");
    let differ = (0..3).map(|c| (wallpaper[c] - wallpaper_after[c]).abs()).sum::<f32>();
    assert!(differ > 15.0, "the wallpaper as made: {wallpaper:?} then {wallpaper_after:?}");
}

/// The builder's tinted rug (as above: `MG_TINT_MODULE`, `MG_TEST_USER`),
/// its tint picked on its Variables page: while the swatch's picker is
/// dragged across, the area view draws the rug in the color being picked
/// (a builder's report: it showed only once set, a command at each step
/// of the drag). Pictures in `target/test-output/ui-tint-picking/`.
#[test]
#[ignore]
fn a_tint_being_picked_draws_on_the_rug() {
    let Some(module) = std::env::var_os("MG_TINT_MODULE").map(std::path::PathBuf::from) else {
        eprintln!("skipped: MG_TINT_MODULE names no module");
        return;
    };
    let (Some(root), Some(rs)) = (mg_testkit::nwn_root(), gpu()) else { return };
    let dir = mg_testkit::scratch_dir("ui-tint-picking");
    let path = dir.join("trial.mod");
    std::fs::copy(&module, &path).unwrap();
    let user = std::env::var_os("MG_TEST_USER").map(std::path::PathBuf::from);
    let install = mg_resman::GameInstall::new(&root, user, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(true);
    app.open_module(&path);
    let area = ResRef::from_str("tt_room").unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let rug = mg_edit::GffPath::root().item("Placeable List", 0);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    app.blueprint_pages.insert((git, rug.clone()), "Variables");
    app.actions.push(mg_ui::Action::OpenTab(Tab::Instance { area, path: rug.clone() }));
    let mut h = area_gpu_harness(app, rs, 1400.0, 800.0);
    h.run_steps(3);
    let at = h.state().dock.find_tab(&Tab::Instance { area, path: rug.clone() }).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(at.surface) {
        w.set_position(egui::pos2(840.0, 120.0)).set_size(egui::vec2(540.0, 420.0));
    }
    h.state_mut().area_views.get_mut(&area).unwrap().grid = false;
    h.state_mut().area_views.get_mut(&area).unwrap().orbit = Some(mg_ui::area_view::Orbit {
        target: glam::Vec3::new(8.0, 12.0, 0.0),
        yaw: 270f32.to_radians(),
        pitch: 55f32.to_radians(),
        distance: 10.0,
    });
    h.run_steps(3);
    until_the_game_draws(&mut h);
    let ppp = h.ctx.pixels_per_point();
    let middle = glam::Vec3::new(5.6, 12.0, 0.0);
    let look = |h: &mut Harness<'_, Moonglow>, name: &str| -> [f32; 3] {
        h.run_steps(3);
        until_the_game_draws(h);
        let img = h.render().unwrap();
        img.save(dir.join(format!("{name}.png"))).unwrap();
        let at = screen(h, area, middle);
        let c = mean_around(&img, ppp, at, 6.0);
        eprintln!("{name}: the rug {c:?}");
        c
    };
    let before = look(&mut h, "before");
    // (The first of its colors: `tdod_tint`.)
    let swatch = |h: &Harness<'_, Moonglow>| {
        h.get_all_by(|n| n.role() == egui::accesskit::Role::ColorWell).next().unwrap().rect()
    };
    let well = swatch(&h);
    h.get_all_by(|n| n.role() == egui::accesskit::Role::ColorWell).next().unwrap().click();
    h.run_steps(3);
    // Across the picker's square toward its red corner, the button held.
    let point = |x: f32, y: f32| egui::pos2(well.left() + 20.0 + x, well.bottom() + 60.0 + y);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(egui::Event::PointerMoved(point(0.0, 0.0)));
    h.event(button(point(0.0, 0.0), true));
    for i in 1..=10 {
        h.event(egui::Event::PointerMoved(point(i as f32 * 3.0, i as f32 * 2.0)));
        h.run();
    }
    let picking = look(&mut h, "picking");
    h.event(button(point(30.0, 20.0), false));
    h.run_steps(2);
    let differ = (0..3).map(|c| (before[c] - picking[c]).abs()).sum::<f32>();
    assert!(differ > 15.0, "drawn as picked: {before:?} then {picking:?}");
}

/// One source shown in two places in a frame (the Preview panel's
/// blueprint, and its model's own tab) shared one view and one set of
/// targets, made twice a frame at two sizes, both pictures sampling the
/// last (the review's B19). The tab keeps its view (the Preview panel is
/// drawn after the editor area, as the Preview window was), and the
/// Preview panel shows the picture the tab drew, fitted, a line over it
/// saying so (the owner's ruling 19, "one shared preview", M5's W6): one
/// picture drawn a pass, shown in both places ([`shared_once_a_pass`]).
#[test]
fn a_preview_shown_twice_in_a_frame_is_drawn_once() {
    let Some((mut h, _area)) = area_harness("preview-twice") else { return };
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Model(chest)));
    h.state_mut().palette.selected = Some(chest);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    settle(&mut h);
    let dir = mg_testkit::scratch_dir("ui-preview-twice");
    h.render().expect("render").save(dir.join("twice.png")).unwrap();
    let source = mg_ui::model_view::Source::Resource(chest);
    assert!(h.state().model_views[&source].holds_targets(), "drawn in the one place");
    let said: Vec<egui::Rect> =
        (h.query_all_by_label(mg_ui::model_view::SHOWN_ELSEWHERE)).map(|n| n.rect()).collect();
    assert_eq!(said.len(), 1, "and said in the other");
    let preview = h.state().preview_panel_rect().expect("the Preview panel");
    assert!(preview.contains(said[0].center()), "said in the Preview panel: {said:?} {preview:?}");
    shared_once_a_pass(&mut h, &source, preview, "a model's tab");
    // Its tab closed: the Preview panel draws it.
    close_tab(h.state_mut(), &Tab::Model(chest));
    settle(&mut h);
    assert!(h.query_by_label(mg_ui::model_view::SHOWN_ELSEWHERE).is_none());
    assert!(h.state().model_views[&source].holds_targets());
    h.render().expect("render").save(dir.join("once.png")).unwrap();
}

/// The Preview panel's shared picture steers the one camera: a drag over
/// it turns the view, and the frame that shows it is asked for at once
/// (the picture was drawn this pass already, before the drag moved the
/// camera; without the ask, the last step of a drag showed only at the
/// next event). The view paused, nothing else asks for frames.
#[test]
fn the_shared_preview_s_drag_turns_the_one_camera_at_once() {
    use mg_ui::model_view::{SHARED_PICTURE, Source};
    let Some((mut h, _area)) = area_harness("preview-shared-drag") else { return };
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Model(chest)));
    h.state_mut().palette.selected = Some(chest);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    settle(&mut h);
    let source = Source::Resource(chest);
    h.state_mut().model_views.get_mut(&source).unwrap().playing = false;
    settle(&mut h);
    let shared = h.get_by_label(SHARED_PICTURE).rect();
    assert!(
        painted_texts(&h).iter().any(|(s, r)| shared.contains_rect(*r) && s.ends_with(" m")),
        "a scale on the shared picture too"
    );
    let (at, to) = (shared.center(), shared.center() + egui::vec2(40.0, 0.0));
    let was = h.state().model_views[&source].orbit;
    h.hover_at(at);
    h.step();
    h.drag_at(at);
    h.step();
    h.hover_at(to);
    h.step();
    let now = h.state().model_views[&source].orbit;
    assert!((now.yaw - was.yaw).abs() > 0.1, "turned: {was:?} {now:?}");
    // (What the drag's pass asked for, read in the pass after it.)
    h.step();
    let asked = h.ctx.repaint_causes().iter().any(|c| c.file.ends_with("model_view.rs"));
    assert!(asked, "a frame asked for: {:?}", h.ctx.repaint_causes());
    h.drop_at(to);
    settle(&mut h);
}

/// The view of `source`, drawn in one place and shown in the Preview
/// panel (`preview`, its rect) as well: over a few frames it draws one
/// picture a pass and the panel shows that picture each pass (one render,
/// not two); the panel's shared picture stands in the panel and is the
/// model's picture, not an empty one (its pixels differ across it).
fn shared_once_a_pass(
    h: &mut Harness<'_, Moonglow>,
    source: &mg_ui::model_view::Source,
    preview: egui::Rect,
    name: &str,
) {
    let counts = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().model_views[source];
        (v.renders(), v.followed(), v.drawn_in().unwrap_or(0))
    };
    let (r0, f0, p0) = counts(h);
    h.run_steps(6);
    let (r1, f1, p1) = counts(h);
    let (renders, followed, passes) = (r1 - r0, f1 - f0, p1 - p0);
    assert!(renders >= 6, "{name}: drawn each frame: {renders}");
    assert!(renders <= passes, "{name}: once a pass at most: {renders} in {passes}");
    assert_eq!(followed, renders, "{name}: the panel shows each picture drawn, not its own");
    let shared = h.get_by_label(mg_ui::model_view::SHARED_PICTURE).rect();
    assert!(preview.contains_rect(shared), "{name}: in the Preview panel: {shared:?}");
    let image = h.render().expect("render");
    let ppp = h.ctx.pixels_per_point();
    let at = |x: f32, y: f32| {
        let (x, y) = ((x * ppp) as u32, (y * ppp) as u32);
        image.get_pixel(x.min(image.width() - 1), y.min(image.height() - 1)).0
    };
    let mut seen = std::collections::HashSet::new();
    for i in 0..9 {
        for j in 0..9 {
            let x = shared.left() + shared.width() * (i as f32 + 0.5) / 9.0;
            let y = shared.top() + shared.height() * (j as f32 + 0.5) / 9.0;
            seen.insert(at(x, y));
        }
    }
    assert!(seen.len() > 3, "{name}: a picture, not one color: {seen:?}");
}

/// The same with the blueprint's own editor open, the blueprint also
/// chosen in the palette (since M4's U11 its model is its own Preview
/// panel's, not its Appearance page's). Docked in front of the area, the
/// docks are the blueprint's: its Preview draws it, the palette's is not
/// drawn, nothing is said. As a floating window, its window's pane draws
/// it (the window is drawn with the editor area) and the main Right
/// Dock's Preview, beside the area, shows that picture, saying so
/// (drawn after the editor area while an open tab may show its model,
/// `model_view::a_tab_may_show`; the owner's ruling 19).
#[test]
fn a_blueprint_s_own_preview_keeps_its_view_beside_the_palette_s() {
    const ELSEWHERE: &str = mg_ui::model_view::SHOWN_ELSEWHERE;
    for docked in [true, false] {
        let name = if docked { "preview-page-docked" } else { "preview-page-floating" };
        let Some((mut h, _area)) = area_harness(name) else { return };
        // (Wide enough for a floating window's form and pane.)
        h.set_size(egui::vec2(2200.0, 1000.0));
        let bandit = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
        let place = if docked { "middle" } else { "window" };
        h.state_mut().settings.window_places = vec![("creature".to_string(), place.to_string())];
        {
            let app = h.state_mut();
            let data = app.game.as_ref().unwrap().resman.get(&bandit).unwrap();
            app.ws.as_mut().unwrap().view(bandit, mg_gff::Gff::read(&data).unwrap());
            app.blueprint_pages.insert((bandit, mg_edit::GffPath::root()), "Appearance");
            app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(bandit)));
            app.palette.selected = Some(bandit);
            app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
        }
        settle(&mut h);
        let at = h.state().dock.find_tab(&Tab::Blueprint(bandit)).expect("the editor");
        assert_eq!(at.surface.is_main(), docked, "{name}: where the editor is");
        let source = mg_ui::model_view::Source::Resource(bandit);
        let view = h.state().model_views.get(&source).expect("a view of the bandit");
        assert!(view.holds_targets(), "{name}: drawn in the one place");
        let headers = h.query_all_by_label(mg_ui::model_view::MODEL_HEADER).count();
        assert_eq!(headers, 1, "{name}: one viewer");
        let said: Vec<egui::Rect> = h.query_all_by_label(ELSEWHERE).map(|n| n.rect()).collect();
        if docked {
            assert!(said.is_empty(), "{name}: nothing said: {said:?}");
            let row = mg_uikit::header::records(&h.ctx, mg_ui::model_view::MODEL_HEADER);
            let dock = h.state().right_dock_rect().expect("the Right Dock");
            assert!(dock.contains_rect(row[0].row), "{name}: in the blueprint's Preview");
        } else {
            assert_eq!(said.len(), 1, "{name}: said in the other place");
            let preview = h.state().preview_panel_rect().expect("the Preview panel");
            assert!(preview.contains(said[0].center()), "{name}: said in the dock: {said:?}");
            shared_once_a_pass(&mut h, &source, preview, name);
        }
        // The editor closed: the palette's Preview draws the model.
        close_tab(h.state_mut(), &Tab::Blueprint(bandit));
        h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
        settle(&mut h);
        assert!(h.query_by_label(ELSEWHERE).is_none(), "{name}: the Preview draws it");
        assert!(h.state().model_views[&source].holds_targets());
        assert_eq!(h.query_all_by_label(mg_ui::model_view::MODEL_HEADER).count(), 1);
    }
}

/// The owner's ruling 19 ("one shared preview", M5's W6), what "the
/// same" is: a blueprint floating with its own Preview and the palette's
/// Preview beside the area read the same copy of it (the module's, with
/// the editor's unsaved edits written in: `model_view::resource_data`),
/// so they are one view, one picture a pass, an edit in the editor seen in
/// both; the palette's choice another blueprint, each place draws its own,
/// nothing shared.
#[test]
fn one_shared_preview_shows_the_editor_s_edits_and_two_blueprints_draw_apart() {
    use mg_ui::model_view::{SHOWN_ELSEWHERE, Source};
    let Some((mut h, _area)) = area_harness("preview-shared-edit") else { return };
    h.set_size(egui::vec2(2200.0, 1000.0));
    let key = ResKey::parse("live_shared", ResType::UTC).unwrap();
    let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    {
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named("nw_bandit001", ResType::UTC).unwrap().into_owned();
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
            "copy",
            vec![
                mg_edit::Edit::SetResource { key, data: Some(data) },
                set("Appearance_Type", mg_gff::Value::Word(6)),
                set("Appearance_Head", mg_gff::Value::Byte(1)),
            ],
        )));
        app.settings.window_places = vec![("creature".to_string(), "window".to_string())];
        app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
        app.palette.selected = Some(key);
        app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    }
    settle(&mut h);
    let source = Source::Resource(key);
    let head = |h: &Harness<'_, Moonglow>| -> Vec<String> {
        let p = h.state().model_views[&source].preview().expect("a preview");
        p.parts.iter().map(|p| p.model.clone()).filter(|m| m.contains("_head")).collect()
    };
    assert_eq!(head(&h), ["pmh0_head001"]);
    let preview = h.state().preview_panel_rect().expect("the Preview panel");
    assert_eq!(h.query_all_by_label(SHOWN_ELSEWHERE).count(), 1, "shared");
    shared_once_a_pass(&mut h, &source, preview, "as saved");
    // An edit in the editor, not saved: the one view shows it, in both.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Head",
        vec![set("Appearance_Head", mg_gff::Value::Byte(3))],
    )));
    h.run_steps(4);
    assert_eq!(head(&h), ["pmh0_head003"], "the edit seen");
    assert_eq!(h.query_all_by_label(SHOWN_ELSEWHERE).count(), 1, "still shared");
    shared_once_a_pass(&mut h, &source, preview, "edited");
    // Another blueprint chosen in the palette: two views, each drawn.
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    h.state_mut().palette.selected = Some(chest);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    h.run_steps(6);
    let counts = |h: &Harness<'_, Moonglow>, s: &Source| {
        let v = &h.state().model_views[s];
        (v.renders(), v.followed())
    };
    let other = Source::Resource(chest);
    let (a0, b0) = (counts(&h, &source), counts(&h, &other));
    h.run_steps(6);
    let (a1, b1) = (counts(&h, &source), counts(&h, &other));
    assert!(a1.0 - a0.0 >= 6 && b1.0 - b0.0 >= 6, "both drawn: {a0:?} {a1:?} {b0:?} {b1:?}");
    assert_eq!((a1.1 - a0.1, b1.1 - b0.1), (0, 0), "nothing shared");
    assert_eq!(h.query_all_by_label(SHOWN_ELSEWHERE).count(), 0);
}

/// The sky under a high camera: Chapter1's `map_m1q1a` seen whole, from
/// above, in a window 2559 by 800 (the widest before the wide layout, its
/// area view about four times as wide as it is high), with Moonglow's
/// shaders and the game's. The view's sides look about 57° off straight
/// down: the skybox stood at ground level around a camera 151 m up, and
/// the game's horizon fade, in the area's fog color (khaki), filled them
/// (M3 T15, seen in T14's pictures). The sky now stands under the camera
/// as under the game's farthest at that pitch (`GAME_CAMERA_REACH`, 25 m
/// from its target: here 25 m over the sky's ground), whose picture at
/// that angle is the fade's dark lower band over the sky: the sides show
/// 44% of the fog color's sum. Held from both sides: the sky at the
/// camera itself showed 27%, 12 m under it 35%, 100 m under it 99% (the
/// fog color), so it is between 39% and 50%. Pictures in
/// `target/test-output/ui-sky-high/`.
#[test]
fn the_sky_under_a_camera_higher_than_the_game_s() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.settings.no_last_area = true;
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let area = ResRef::from_str("map_m1q1a").unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    // (The view 1951 by 460, as the game's picture it was held against
    // was taken: the area's header row, M4's U3, is 18 points lower than
    // the two rows of toolbar it replaced at this width.)
    let mut h = area_gpu_harness(app, rs, 2559.0, 782.0);
    let dir = mg_testkit::scratch_dir("ui-sky-high");
    // (The area's sun fog color, as the view draws the fade in it.)
    let fog = [152.0, 145.0, 103.0];
    // The mean of a strip 20 points wide at `x0` across the view `r`'s
    // middle half.
    let strip = |img: &image::RgbaImage, r: egui::Rect, x0: f32| -> [f64; 3] {
        let mut sum = [0.0; 3];
        let mut n = 0.0;
        for y in (r.min.y + r.height() / 4.0) as u32..(r.max.y - r.height() / 4.0) as u32 {
            for x in x0 as u32..x0 as u32 + 20 {
                let p = img.get_pixel(x, y);
                for c in 0..3 {
                    sum[c] += p[c] as f64;
                }
                n += 1.0;
            }
        }
        sum.map(|s| s / n)
    };
    for shaders in [false, true] {
        h.state_mut().settings.game_shaders = Some(shaders);
        if shaders {
            until_the_game_draws(&mut h);
        }
        // Until the view has drawn and its picture rests: the strips the
        // same in two pictures a step apart (its textures, read apart,
        // come in over some frames).
        let start = std::time::Instant::now();
        let mut last = None;
        let (img, r) = loop {
            h.run_steps(1);
            let Some(view) = h.state().area_views.get(&area).filter(|v| v.pictures > 0) else {
                assert!(start.elapsed().as_secs() < 60, "the view never drew");
                continue;
            };
            let r = view.rect;
            let img = h.render().expect("render");
            let now =
                [r.min.x + 4.0, r.center().x - 10.0, r.max.x - 24.0].map(|x| strip(&img, r, x));
            if last == Some(now) {
                break (img, r);
            }
            last = Some(now);
            assert!(start.elapsed().as_secs() < 60, "the picture never rested: {now:?}");
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let view = &h.state().area_views[&area];
        let eye = view.orbit.as_ref().map(|o| o.camera().eye).unwrap();
        assert!(eye.z > 100.0, "seen whole from high up: {eye}");
        assert!(r.width() > 3.5 * r.height(), "a wide view: {r:?}");
        img.save(dir.join(format!("shaders-{shaders}.png"))).unwrap();
        let strip = |x0: f32| strip(&img, r, x0);
        let middle = strip(r.center().x - 10.0);
        assert!(middle.iter().sum::<f64>() > 60.0, "the area drawn: {middle:?}");
        for (side, x0) in [("left", r.min.x + 4.0), ("right", r.max.x - 24.0)] {
            let seen = strip(x0);
            let share = seen.iter().sum::<f64>() / fog.iter().sum::<f64>();
            assert!(
                (0.39..0.5).contains(&share),
                "{side}, shaders {shaders}: the fade's dark band over the sky as under the \
                 game's farthest camera (44% of the fog color), not {:.0}%: {seen:?}",
                share * 100.0
            );
        }
    }
}

#[test]
fn idle_model_view_keeps_rendered_picture_across_frames() {
    for shaders in [false, true] {
        with_game_shaders(shaders, idle_model_view_keeps_rendered_picture_across_frames_in);
    }
}

fn idle_model_view_keeps_rendered_picture_across_frames_in() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.settings.game_shaders = Some(chosen_game_shaders());
    app.set_render_state(rs.clone());
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run_steps(2);
    game_shaders_ready(&mut h);
    let source = mg_ui::model_view::Source::Resource(key);
    // (The game's shaders read the clock, and a playing view draws again as
    // the clock steps (`last_timed`, by design): idle is a view that is paused.)
    if chosen_game_shaders() {
        h.state_mut().model_views.get_mut(&source).unwrap().playing = false;
        h.run_steps(3);
    }
    let (r0, g0) = {
        let v = &h.state().model_views[&source];
        (v.renders(), v.gpu_renders())
    };
    assert!(g0 >= 1, "rendered once: {g0}");
    h.run_steps(6);
    let (r1, g1) = {
        let v = &h.state().model_views[&source];
        (v.renders(), v.gpu_renders())
    };
    assert!(r1 - r0 >= 6, "shown each frame: {} -> {}", r0, r1);
    assert_eq!(g1, g0, "idle model view skipped redundant GPU renders");
    h.state_mut().model_views.get_mut(&source).unwrap().orbit.yaw += 0.25;
    h.run_steps(2);
    let g2 = h.state().model_views[&source].gpu_renders();
    assert!(g2 > g1, "camera change triggered re-render: {g1} -> {g2}");
}

/// Options › Area › Largest textures changed: a model view kept idle draws
/// its picture again, with the textures read at the new size (the review's
/// C-9: it kept the old picture until the camera moved).
#[test]
fn an_idle_model_view_is_drawn_again_at_another_texture_size() {
    for shaders in [false, true] {
        with_game_shaders(shaders, an_idle_model_view_is_drawn_again_at_another_texture_size_in);
    }
}

fn an_idle_model_view_is_drawn_again_at_another_texture_size_in() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.settings.game_shaders = Some(chosen_game_shaders());
    app.set_render_state(rs.clone());
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    settle(&mut h);
    game_shaders_ready(&mut h);
    let source = mg_ui::model_view::Source::Resource(key);
    // (The game's shaders read the clock, and a playing view draws again as
    // the clock steps (`last_timed`, by design): idle is a view that is paused.)
    if chosen_game_shaders() {
        h.state_mut().model_views.get_mut(&source).unwrap().playing = false;
        h.run_steps(3);
    }
    let renders = |h: &Harness<'_, Moonglow>| h.state().model_views[&source].gpu_renders();
    let before = renders(&h);
    h.run_steps(3);
    assert_eq!(renders(&h), before, "kept while idle");
    h.state_mut().settings.texture_limit = Some(256);
    h.run_steps(3);
    assert!(renders(&h) > before, "drawn again at the new size: {before} -> {}", renders(&h));
}

/// An armor's Preview already open is read again for the body armor is
/// shown on.
#[test]
fn an_open_preview_follows_the_body_armor_is_shown_on() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    let key = ResKey::parse("nw_aarcl001", ResType::UTI).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = gpu_harness(app, rs, 900.0, 700.0);
    h.run_steps(4);
    assert!(h.query_by_label_contains("pmh0: ").is_some(), "a human's");
    h.state_mut().settings.armor_race = Some(0);
    h.run_steps(4);
    assert!(h.query_by_label_contains("pmd0: ").is_some(), "a dwarf's");
    h.state_mut().settings.armor_on_woman = true;
    h.run_steps(4);
    assert!(h.query_by_label_contains("pfd0: ").is_some(), "a dwarven woman's");
}

/// The area view's scene keeps its tiles from one picture to the next
/// while the camera moves and the selection changes: each is drawn again,
/// and its tiles are copied, none made anew (`SceneCounts::tiles_remade`,
/// `instances_rebuilt` only for a tile that moves).
#[test]
fn the_area_view_keeps_its_tiles_as_the_camera_and_the_selection_change() {
    let Some((mut h, area)) = area_harness("kept-tiles-view") else { return };
    settle(&mut h);
    let pictures = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].pictures;
    let counts = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].scene_counts().unwrap();
    // (Posed anew each picture: tiles that play an animation, and those
    // a source light's flame burns on.)
    let moving = counts(&h).tiles_moving;
    // The camera turned and drawn back.
    let before = pictures(&h);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let orbit = view.orbit.as_mut().unwrap();
    orbit.yaw += 0.4;
    orbit.distance *= 1.3;
    settle(&mut h);
    assert!(pictures(&h) > before, "drawn again for the camera");
    let c = counts(&h);
    eprintln!("the camera moved: {c:?}");
    assert_eq!(c.tiles_remade, 0, "the camera moved: {c:?}");
    assert_eq!(c.tiles_moving, moving, "the same tiles move: {c:?}");
    assert_eq!(c.instances_rebuilt == 0, moving == 0, "made only for what moves: {c:?}");
    // A waypoint selected, then none.
    for selection in [vec![(mg_rules::ObjectKind::Waypoint, 0)], Vec::new()] {
        let before = pictures(&h);
        h.state_mut().area_views.get_mut(&area).unwrap().selection = selection;
        settle(&mut h);
        assert!(pictures(&h) > before, "drawn again for the selection");
        let c = counts(&h);
        assert_eq!(c.tiles_remade, 0, "the selection changed: {c:?}");
    }
}
