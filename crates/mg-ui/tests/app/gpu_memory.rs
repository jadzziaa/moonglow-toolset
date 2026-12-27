//! What the window asks of the GPU: the 3D views' targets and scenes let
//! go of when they are not shown, and no frames behind another window.

use crate::common::*;

/// Frames enough for a view to go unseen past
/// `model_view::UNSEEN_AFTER` (2 s) at the harness's 60 a second.
const PAST_UNSEEN: usize = 150;

/// An area's tab closed: its view lets go of its picture's targets and of
/// its scene (its models' meshes on the GPU) once unseen, and keeps its
/// camera; opened again, it is read and drawn anew where the camera was.
#[test]
fn a_closed_area_lets_go_of_its_targets_and_scene() {
    let Some((mut h, area)) = area_harness("closed-area-memory") else { return };
    settle(&mut h);
    let view = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        (v.holds_targets(), v.holds_scene())
    };
    assert_eq!(view(&h), (true, true), "drawn");
    let camera = h.state().area_views[&area].orbit;
    close_tab(h.state_mut(), &Tab::Area(area));
    h.run_steps(PAST_UNSEEN);
    assert_eq!(view(&h), (false, false), "closed: neither kept");
    assert_eq!(h.state().area_views[&area].orbit, camera, "the camera kept");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    settle(&mut h);
    assert_eq!(view(&h), (true, true), "opened again, drawn again");
    assert_eq!(h.state().area_views[&area].orbit, camera, "where it was");
}

/// An area's tab behind another: its view lets go of its targets once
/// unseen (drawn again into new ones when it is in front), and keeps its
/// scene, so that it is shown again at once.
#[test]
fn an_area_behind_another_tab_lets_go_of_its_targets_only() {
    let Some((mut h, area)) = area_harness("hidden-area-memory") else { return };
    watch_ready_frame(&mut h, area);
    let pictures = h.state().area_views[&area].pictures;
    // (The journal in front of it, in its pane.)
    let app = h.state_mut();
    let at = app.dock.find_tab(&Tab::Area(area)).unwrap();
    app.dock
        .set_focused_node_and_surface(egui_dock::NodePath { surface: at.surface, node: at.node });
    app.dock.push_to_focused_leaf(Tab::Journal);
    h.run_steps(PAST_UNSEEN);
    let v = &h.state().area_views[&area];
    assert!(!v.holds_targets(), "its targets let go of");
    assert!(v.holds_scene(), "its scene kept");
    // The inactive view still has its watch, even without targets.
    h.state_mut().settings.anti_aliasing = Some(1);
    h.step();
    let at = h.state().dock.find_tab(&Tab::Area(area)).unwrap();
    h.state_mut().dock.set_active_tab(at).expect("its tab");
    h.run_steps(3);
    let v = &h.state().area_views[&area];
    assert!(v.holds_targets() && v.pictures > pictures, "drawn again at once");
    assert_eq!(v.picture_samples(), Some(1));
    watch_ready_frame(&mut h, area);
}

/// How soon the window asks to be drawn again after its last frame.
fn again(h: &Harness<'_, Moonglow>) -> std::time::Duration {
    let out = &h.output().viewport_output;
    out.get(&egui::ViewportId::ROOT).map_or(std::time::Duration::MAX, |v| v.repaint_delay)
}

/// An area's clock set (`AreaView::set_clock`, `frame_perf`'s
/// `FRAME_SHOTS`) draws its picture anew at that time whatever came
/// before: the same picture after a second more of frames.
#[test]
fn an_area_s_clock_set_draws_the_same_picture_whatever_came_before() {
    for shaders in [false, true] {
        with_game_shaders(
            shaders,
            an_area_s_clock_set_draws_the_same_picture_whatever_came_before_in,
        );
    }
}

fn an_area_s_clock_set_draws_the_same_picture_whatever_came_before_in() {
    let Some((mut h, area)) = area_harness("area-clock") else { return };
    game_shaders_ready(&mut h);
    settle(&mut h);
    let first = shot(&mut h, area);
    h.run_steps(60);
    assert_eq!(shot(&mut h, area), first);
}

/// The area's picture at its clock set to 10 s, drawn anew: 64 of its
/// pixels.
fn shot(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<image::Rgba<u8>> {
    let pictures = h.state().area_views[&area].pictures;
    h.state_mut().area_views.get_mut(&area).unwrap().set_clock(10.0);
    h.run_steps(1);
    assert!(h.state().area_views[&area].pictures > pictures, "drawn anew");
    let rect = h.state().area_views[&area].rect;
    let img = h.render().unwrap();
    let ppp = h.ctx.pixels_per_point();
    let px = |x: f32, y: f32| *img.get_pixel((x * ppp) as u32, (y * ppp) as u32);
    (0..8)
        .flat_map(|i| (0..8).map(move |j| (i, j)))
        .map(|(i, j)| {
            let (x, y) = (
                rect.left() + rect.width() * (i as f32 + 0.5) / 8.0,
                rect.top() + rect.height() * (j as f32 + 0.5) / 8.0,
            );
            px(x, y)
        })
        .collect()
}

/// An area's view steps its animations 25 times a second while the window
/// has the focus; behind another program's window it asks for no frame
/// (its picture kept as it is), and steps again once it has the focus.
/// With Keep animating behind other windows, it goes on there too.
#[test]
fn an_area_s_animations_wait_while_the_window_has_not_the_focus() {
    let Some((mut h, _)) = area_harness("unfocused-area") else { return };
    settle(&mut h);
    h.run_steps(3);
    assert!(again(&h) <= std::time::Duration::from_millis(40), "focused: {:?}", again(&h));
    h.input_mut().focused = false;
    h.run_steps(3);
    assert!(again(&h) > std::time::Duration::from_secs(1), "in the background: {:?}", again(&h));
    h.input_mut().focused = true;
    h.run_steps(3);
    assert!(again(&h) <= std::time::Duration::from_millis(40), "focused again: {:?}", again(&h));
    // Options › Area › Keep animating behind other windows: they go on.
    h.state_mut().settings.animate_unfocused = true;
    h.input_mut().focused = false;
    h.run_steps(3);
    assert!(again(&h) <= std::time::Duration::from_millis(40), "kept going: {:?}", again(&h));
}

/// The GPU's time over an area's pictures is read from its timestamps
/// where the device takes them, and the animations step as often as
/// ever while a picture is within a frame's budget; a picture that takes
/// twice the budget has them step half as often, the picture at rest the
/// same.
#[test]
fn an_area_s_animations_step_less_often_while_its_pictures_cost_the_gpu_more() {
    let Some((mut h, area)) = area_harness("gpu-timed-step") else { return };
    settle(&mut h);
    let takes = (h.state().viewport.as_ref().unwrap().gpu.device.features())
        .contains(wgpu::Features::TIMESTAMP_QUERY);
    fn view<'a>(h: &'a Harness<'_, Moonglow>, area: ResRef) -> &'a mg_ui::area_view::AreaView {
        &h.state().area_views[&area]
    }
    let begun = std::time::Instant::now();
    while takes && view(&h, area).pictures_timed() < 3 {
        assert!(begun.elapsed() < std::time::Duration::from_secs(20), "no picture timed");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    let ms = view(&h, area).picture_gpu_ms();
    assert_eq!(ms.is_some(), takes, "{ms:?}");
    assert!(ms.is_none_or(|ms| ms > 0.0 && ms < 1000.0), "{ms:?}");
    // (This machine's pictures within the budget: the usual step.)
    if ms.is_none_or(|ms| ms < 1000.0 / 144.0) {
        assert_eq!(view(&h, area).animation_step(), 0.04);
        h.run_steps(3);
        assert!(again(&h) <= std::time::Duration::from_millis(40), "{:?}", again(&h));
    }
    let at_rest = shot(&mut h, area);
    let still = h.state().area_views[&area].pictures;
    h.state_mut().area_views.get_mut(&area).unwrap().gpu_ms_given = Some(2.0 * 1000.0 / 144.0);
    assert!(
        (view(&h, area).animation_step() - 0.08).abs() < 1e-4,
        "{}",
        view(&h, area).animation_step()
    );
    h.run_steps(1);
    let wait = again(&h);
    assert!(
        wait > std::time::Duration::from_millis(40) && wait <= std::time::Duration::from_millis(80),
        "{wait:?}"
    );
    let begun = std::time::Instant::now();
    while h.state().area_views[&area].pictures == still {
        assert!(begun.elapsed() < std::time::Duration::from_secs(10), "not drawn as it steps");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run_steps(1);
    }
    assert_eq!(shot(&mut h, area), at_rest, "the same picture");
}

/// Options › Area › Largest textures: the area's textures read again at
/// most so large a side, taking less of the GPU's memory, and its picture
/// drawn anew with them.
#[test]
fn the_largest_textures_option_reads_the_textures_again_smaller() {
    for shaders in [false, true] {
        with_game_shaders(shaders, the_largest_textures_option_reads_the_textures_again_smaller_in);
    }
}

fn the_largest_textures_option_reads_the_textures_again_smaller_in() {
    let Some((mut h, area)) = area_harness("texture-limit") else { return };
    game_shaders_ready(&mut h);
    settle(&mut h);
    let memory =
        |h: &Harness<'_, Moonglow>| h.state().viewport.as_ref().unwrap().renderer.texture_memory();
    let (before, pictures) = (memory(&h), h.state().area_views[&area].pictures);
    assert!(before.bytes > 0, "{before:?}");
    h.state_mut().settings.texture_limit = Some(64);
    settle(&mut h);
    h.run_steps(3);
    assert_eq!(h.state().viewport.as_ref().unwrap().gpu.texture_limit(), Some(64));
    let after = memory(&h);
    assert!(after.bytes > 0 && after.bytes < before.bytes / 2, "{after:?} of {before:?}");
    assert!(h.state().area_views[&area].pictures > pictures, "drawn again");
    h.state_mut().settings.texture_limit = None;
    settle(&mut h);
    h.run_steps(3);
    assert_eq!(memory(&h).bytes, before.bytes, "as they were");
}

/// Options › Area › Area view resolution: the area's picture drawn at that
/// share of the view's pixels each way (shown stretched over the same
/// view), and at all of them again once Full is chosen.
#[test]
fn the_area_view_resolution_draws_the_picture_at_a_share_of_its_pixels() {
    for shaders in [false, true] {
        with_game_shaders(
            shaders,
            the_area_view_resolution_draws_the_picture_at_a_share_of_its_pixels_in,
        );
    }
}

fn the_area_view_resolution_draws_the_picture_at_a_share_of_its_pixels_in() {
    let Some((mut h, area)) = area_harness("area-resolution") else { return };
    game_shaders_ready(&mut h);
    settle(&mut h);
    let size = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].picture_size().unwrap();
    let (rect, (w, hh)) = (h.state().area_views[&area].rect, size(&h));
    h.state_mut().settings.area_resolution = Some(50);
    h.run_steps(3);
    let (w2, h2) = size(&h);
    assert!(w2.abs_diff(w / 2) <= 1 && h2.abs_diff(hh / 2) <= 1, "{w2}x{h2} of {w}x{hh}");
    assert_eq!(h.state().area_views[&area].rect, rect, "over the same view");
    h.state_mut().settings.area_resolution = None;
    h.run_steps(3);
    assert_eq!(size(&h), (w, hh));
}

/// Options › Area › Anti-aliasing: the area's picture drawn with one
/// sample a pixel (no resolve: wgpu refuses one on a single sample), the
/// renderer made anew for it and the picture drawn again, its edges
/// stepped where four smooth them; four again once 4× is chosen. (Two,
/// where the adapter takes it, in `mg-render`'s `render.rs`.)
#[test]
fn anti_aliasing_draws_the_area_with_the_samples_chosen() {
    for shaders in [false, true] {
        with_game_shaders(shaders, anti_aliasing_draws_the_area_with_the_samples_chosen_in);
    }
}

/// Make a depth read due, then wait for a ready picture sampled after
/// the change. An earlier read can still be on its way back from the GPU.
fn watch_ready_frame(h: &mut Harness<'_, Moonglow>, area: ResRef) {
    settle(h);
    let since = h.ctx.input(|i| i.time);
    advance_clock(h, mg_render::watch::EVERY + 0.1);
    let started = std::time::Instant::now();
    loop {
        let watch = &h.state().area_views[&area].watching;
        if let Some((o, _)) = watch.seen
            && o.at > since
            && o.ready
        {
            assert!(o.drawn > 0 && watch.colored > 0, "{o:?}, colored {}", watch.colored);
            return;
        }
        assert!(started.elapsed().as_secs() < 30, "no fresh look: {:?}", watch.seen);
        h.step();
    }
}

fn anti_aliasing_draws_the_area_with_the_samples_chosen_in() {
    let Some((mut h, area)) = area_harness("anti-aliasing") else { return };
    game_shaders_ready(&mut h);
    watch_ready_frame(&mut h, area);
    let offered = h.state().viewport.as_ref().unwrap().renderer.sample_count();
    let samples = |h: &Harness<'_, Moonglow>| {
        let renderer = h.state().viewport.as_ref().unwrap().renderer.sample_count();
        (renderer, h.state().area_views[&area].picture_samples())
    };
    assert_eq!(samples(&h), (offered, Some(offered)), "four unless chosen, as the GPU takes them");
    let dir = mg_testkit::scratch_dir(if chosen_game_shaders() {
        "anti-aliasing-game"
    } else {
        "anti-aliasing"
    });
    let four = h.render().unwrap();
    four.save(dir.join("four.png")).unwrap();
    let pictures = h.state().area_views[&area].pictures;
    h.state_mut().settings.anti_aliasing = Some(1);
    watch_ready_frame(&mut h, area);
    assert_eq!(samples(&h), (1, Some(1)));
    assert!(h.state().area_views[&area].pictures > pictures, "drawn again");
    let one = h.render().unwrap();
    one.save(dir.join("one.png")).unwrap();
    if offered > 1 {
        let differ = four.pixels().zip(one.pixels()).filter(|(a, b)| a != b).count();
        assert!(differ > 100, "the edges stepped: {differ} pixels differ");
    }
    // (8× and 16×, where the GPU takes them; else the most it takes under
    // the choice: this harness's device, made without the adapter's own
    // format features, takes 1 and 4, so both draw 4×. The app's device
    // asks for them: `frame_perf` draws 8× on this machine.)
    let counts = h.state().viewport.as_ref().unwrap().sample_counts().to_vec();
    for chosen in [4u8, 8, 16] {
        let drawn = counts.iter().copied().filter(|&n| n <= u32::from(chosen)).max().unwrap();
        h.state_mut().settings.anti_aliasing = Some(chosen);
        watch_ready_frame(&mut h, area);
        assert_eq!(samples(&h), (drawn, Some(drawn)), "{chosen}× of {counts:?}");
        h.render().unwrap().save(dir.join(format!("chosen_{chosen}.png"))).unwrap();
    }
    h.state_mut().settings.anti_aliasing = None;
    watch_ready_frame(&mut h, area);
    assert_eq!(samples(&h), (offered, Some(offered)), "as it was");
}

/// The other 3D views follow Anti-aliasing too: the palette's pictures
/// (thumbnails, made again) and the model viewer, with one sample a pixel
/// and then four again.
#[test]
fn anti_aliasing_draws_the_thumbnails_and_the_model_viewer_alike() {
    let Some((mut h, _)) = area_harness("anti-aliasing-others") else { return };
    {
        let app = h.state_mut();
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.palette.filter = "plc_chest".into();
        app.settings.palette_gallery = true;
        show_palette(app);
    }
    settle(&mut h);
    let offered = h.state().viewport.as_ref().unwrap().renderer.sample_count();
    assert_eq!(h.state().thumbnails.picture_samples(), Some(offered), "the chests' pictures");
    h.state_mut().settings.anti_aliasing = Some(1);
    settle(&mut h);
    assert_eq!(h.state().thumbnails.waiting(), 0, "made again");
    assert_eq!(h.state().thumbnails.picture_samples(), Some(1), "made again with one");
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    settle(&mut h);
    let source = mg_ui::model_view::Source::Resource(key);
    let model = |h: &Harness<'_, Moonglow>| h.state().model_views[&source].picture_samples();
    assert_eq!(model(&h), Some(1), "the model viewer with one");
    // (16× chosen: the most the GPU takes up to it, 8 or 16 where it does.)
    let counts = h.state().viewport.as_ref().unwrap().sample_counts().to_vec();
    let most = counts.iter().copied().max().unwrap();
    h.state_mut().settings.anti_aliasing = Some(16);
    settle(&mut h);
    h.run_steps(3);
    assert_eq!(model(&h), Some(most), "the model viewer with {most} of {counts:?}");
    assert_eq!(h.state().thumbnails.waiting(), 0, "made again");
    assert_eq!(h.state().thumbnails.picture_samples(), Some(most), "the chests' with {most}");
    h.state_mut().settings.anti_aliasing = None;
    settle(&mut h);
    h.run_steps(3);
    assert_eq!(model(&h), Some(offered), "and four again");
}

/// The palette's pictures made as the desktop app makes them
/// (`background_jobs`): their models read apart, each drawn once its
/// textures are read, the models let go of on a thread kept for it. The
/// textures thrown away while they wait (what they waited for let go of)
/// do not leave them waiting: each is drawn again to ask anew.
#[test]
fn a_gallery_s_pictures_made_apart_wait_for_their_textures_and_come() {
    let Some((mut h, _)) = area_harness("pictures-apart") else { return };
    {
        let app = h.state_mut();
        app.background_jobs = true;
        if let Some(vp) = app.viewport.as_mut() {
            vp.renderer.clear_textures();
        }
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.palette.filter = "plc_chest".into();
        app.settings.palette_gallery = true;
        show_palette(app);
    }
    let made = |h: &mut Harness<'_, Moonglow>, cleared: bool| {
        let (begun, mut frames) = (std::time::Instant::now(), 0);
        loop {
            h.run_steps(1);
            frames += 1;
            // (What they wait for let go of as they wait.)
            if cleared && frames == 3 {
                h.state_mut().viewport.as_mut().unwrap().renderer.clear_textures();
            }
            let th = &h.state().thumbnails;
            if frames > 8 && th.waiting() == 0 && th.reading() == 0 {
                return th.drawn;
            }
            assert!(begun.elapsed() < std::time::Duration::from_secs(30), "pictures not made");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    let drawn = made(&mut h, true);
    assert!(drawn > 0, "the chests' pictures");
    assert!(h.state().thumbnails.picture_samples().is_some());
    h.state_mut().background_jobs = false;
}

/// The model viewer playing an animation asks for frames while the window
/// has the focus, a step at a time as the area view's animations step (it
/// asked for one at once, every frame), and none behind another program's
/// window.
#[test]
fn a_playing_model_waits_while_the_window_has_not_the_focus() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(false);
    let key = ResKey::parse("plc_a01", ResType::MDL).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    // (Frames a 60th of a second apart: egui takes a frame's time off a
    // delay asked for.)
    let mut h = area_gpu_harness(app, rs, 900.0, 700.0);
    settle(&mut h);
    let source = mg_ui::model_view::Source::Resource(key);
    let view = h.state_mut().model_views.get_mut(&source).unwrap();
    (view.animation, view.playing) = (Some("open".into()), true);
    h.run_steps(3);
    // (A step as the area view's, not a frame at once every frame.)
    let step = again(&h);
    assert!(
        step >= std::time::Duration::from_millis(20)
            && step <= std::time::Duration::from_millis(40),
        "playing: {step:?}"
    );
    h.input_mut().focused = false;
    h.run_steps(3);
    assert!(again(&h) > std::time::Duration::from_secs(1), "in the background: {:?}", again(&h));
}

/// A text model named `name` of `quads` square meshes side by side.
fn quads_model(name: &str, quads: usize) -> Vec<u8> {
    let mut text = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nbeginmodelgeom {name}\nnode dummy {name}\n  \
         parent NULL\nendnode\n"
    );
    for i in 0..quads {
        text += &format!(
            "node trimesh q{i}\n  parent {name}\n  bitmap NULL\n  verts 4\n    -1 1 0\n    -1 -1 0\n    \
             1 1 0\n    1 -1 0\n  faces 2\n    0 1 2 1 0 0 0 1\n    3 2 1 1 0 0 0 1\n  position {} 0 \
             0\nendnode\n",
            i * 3
        );
    }
    text += &format!("endmodelgeom {name}\ndonemodel {name}\n");
    text.into_bytes()
}

/// A model's view looks at the model's bytes again (the review's B16: a
/// model exported again was drawn as it had been until Moonglow was
/// started again), and a view no open tab shows is dropped once unseen,
/// with its models on the GPU; one whose tab is behind another is kept.
#[test]
fn a_model_s_view_reads_its_model_again_and_goes_with_its_tab() {
    for shaders in [false, true] {
        with_game_shaders(shaders, a_model_s_view_reads_its_model_again_and_goes_with_its_tab_in);
    }
}

fn a_model_s_view_reads_its_model_again_and_goes_with_its_tab_in() {
    let root = mg_testkit::corpus!();
    let Some(rs) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("ui-model-view-again");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(chosen_game_shaders());
    app.open_module(&path);
    let key = ResKey::parse("mg_quads", ResType::MDL).unwrap();
    let set = |quads: usize| {
        let data = Some(quads_model("mg_quads", quads));
        let edit = mg_edit::Edit::SetResource { key, data };
        mg_ui::Action::Apply(mg_edit::Command::new("Model", vec![edit]))
    };
    app.actions.push(set(1));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Model(key)));
    let mut h = area_gpu_harness(app, rs, 900.0, 700.0);
    settle(&mut h);
    let source = mg_ui::model_view::Source::Resource(key);
    let nodes = |h: &Harness<'_, Moonglow>| h.state().model_views.get(&source).map(|v| v.nodes());
    assert_eq!(nodes(&h), Some(2), "the model's root and its mesh");
    // The model with two more meshes: drawn as it is now, its camera kept.
    let orbit = mg_ui::area_view::Orbit {
        target: glam::Vec3::new(1.0, 2.0, 3.0),
        yaw: 0.5,
        pitch: 0.25,
        distance: 7.0,
    };
    h.state_mut().model_views.get_mut(&source).unwrap().orbit = orbit;
    h.state_mut().actions.push(set(3));
    h.run_steps(3);
    assert_eq!(nodes(&h), Some(4), "read again");
    assert_eq!(h.state().model_views[&source].orbit, orbit);
    // Behind another tab: kept, its targets let go of.
    let app = h.state_mut();
    let at = app.dock.find_tab(&Tab::Model(key)).unwrap();
    app.dock
        .set_focused_node_and_surface(egui_dock::NodePath { surface: at.surface, node: at.node });
    app.dock.push_to_focused_leaf(Tab::Journal);
    h.run_steps(PAST_UNSEEN);
    assert_eq!(nodes(&h), Some(4), "its tab is open still");
    assert!(!h.state().model_views[&source].holds_targets());
    // Its tab closed: the view goes.
    close_tab(h.state_mut(), &Tab::Model(key));
    h.run_steps(PAST_UNSEEN);
    assert!(h.state().model_views.is_empty(), "dropped with its tab");
}
