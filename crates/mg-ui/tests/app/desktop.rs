//! Run the real dock path with an immediate renderer, no OS windows.
//! The renderer is thread-local. Install it on a fresh thread for each run.
use crate::common::*;
use egui::{Context, RawInput, ViewportId};
use mg_ui::Action;

pub(super) fn frame(app: &mut Moonglow, ctx: &Context, time: f64) {
    let input = RawInput {
        time: Some(time),
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400., 900.))),
        ..Default::default()
    };
    ctx.run_ui(input, |ui| app.ui(ui)).textures_delta.clear();
}

/// The immediate UI callback succeeds here, but no painter consumes its
/// output. This is what the app sees if the OS creates a window and its
/// wgpu surface fails. Keep the original editor even after another frame.
#[test]
fn a_desktop_window_without_a_drawable_surface_keeps_the_editor_at_home() {
    std::thread::spawn(|| {
        let Some(rs) = gpu() else { return };
        let mut app = app_with(Vec::new());
        app.set_render_state(rs);
        let ctx = immediate_context();
        app.run(Action::OpenTab(Tab::Manual));
        frame(&mut app, &ctx, 0.);
        let original = app.dock.find_tab(&Tab::Manual).unwrap();
        app.move_to_desktop(Tab::Manual, false);
        frame(&mut app, &ctx, 1.);
        frame(&mut app, &ctx, 2.);
        assert_eq!(app.dock.find_tab(&Tab::Manual), Some(original));
        assert!(app.dock.get_window_state(original.surface).is_none_or(|w| w.desktop.is_none()));
        assert!(
            app.log
                .entries
                .iter()
                .any(|(_, text)| text.contains("Could not open a desktop window"))
        );
    })
    .join()
    .unwrap();
}

#[test]
fn desktop_children_use_the_live_module_and_leave_the_original_untouched() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("native-roundtrip");
        let path = sample_module(&dir);
        let before = std::fs::read(&path).unwrap();
        let mut app = app_with(Vec::new());
        app.open_module(&path);
        let key = ResKey::parse("hello", ResType::NSS).unwrap();
        let script = Tab::Script(key);
        let ctx = Context::default();
        ctx.set_embed_viewports(false);
        let sizes = std::rc::Rc::new(std::cell::Cell::new(840.0));
        let width = sizes.clone();
        Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
            let id = viewport.ids.this;
            assert_ne!(id, ViewportId::ROOT);
            let mut input = RawInput {
                viewport_id: id,
                time: Some(ctx.input(|i| i.time)),
                focused: false,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width.get(), 580.),
                )),
                ..Default::default()
            };
            input.viewports.insert(id, Default::default());
            ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui)).textures_delta.clear();
        });
        app.run(Action::OpenTab(script.clone()));
        frame(&mut app, &ctx, 0.);
        app.move_to_desktop(script.clone(), false);
        frame(&mut app, &ctx, 1.);
        let s = app.dock.find_tab(&script).unwrap().surface;
        let id = app.dock.get_window_state(s).unwrap().desktop.unwrap();
        assert!(app.script_text(key).unwrap().contains("void main"));
        for (i, tab) in [
            Tab::Manual,
            Tab::References,
            Tab::AdvancedSearch,
            Tab::Plugins,
            Tab::ModuleProperties,
            Tab::Resource(key),
            Tab::Gff(ResKey::parse("module", ResType::IFO).unwrap()),
            Tab::Journal,
            Tab::Factions,
        ]
        .into_iter()
        .enumerate()
        {
            let time = 3. * i as f64 + 2.;
            app.run(Action::OpenTab(tab.clone()));
            app.move_to_desktop(tab.clone(), false);
            frame(&mut app, &ctx, time);
            let surface = app.dock.find_tab(&tab).unwrap().surface;
            assert_ne!(surface, s);
            assert_ne!(app.dock.get_window_state(surface).unwrap().desktop.unwrap(), id);
            sizes.set(if i % 2 == 0 { 520. } else { 1120. });
            app.run(Action::OpenTab(tab.clone()));
            frame(&mut app, &ctx, time + 1.);
            assert_eq!(app.dock.iter_all_tabs().filter(|(_, t)| **t == tab).count(), 1);
            app.run(Action::CloseTabs(vec![tab.clone()]));
            frame(&mut app, &ctx, time + 2.);
            assert!(app.dock.find_tab(&tab).is_none());
            assert_eq!(app.dock.get_window_state(s).unwrap().desktop, Some(id));
        }
        assert_eq!(std::fs::read(path).unwrap(), before);
    })
    .join()
    .unwrap();
}

#[test]
fn a_detached_designer_and_source_reopen_split_beside_another_tab() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("native-nui-session");
        let path = sample_module(&dir);
        let key = ResKey::parse("editor", ResType::JUI).unwrap();
        let mut module = Module::open(&path).unwrap();
        module.set(key, serde_json::to_vec(&mg_nui::window()).unwrap());
        module.save().unwrap();
        let start = || {
            let mut app = app_with(Vec::new());
            app.open_tabs_dir = Some(dir.join("session"));
            app.open_module(&path);
            app
        };
        let ctx = immediate_context();
        let mut app = start();
        frame(&mut app, &ctx, 0.);
        let design = Tab::Nui(key);
        let source = Tab::NuiSource(key);
        app.dock = egui_dock::DockState::new(vec![Tab::ModuleProperties, design.clone()]);
        app.dock.main_surface_mut().split_right(
            egui_dock::NodeIndex::root(),
            0.43,
            vec![source.clone()],
        );
        app.move_to_desktop(design.clone(), false);
        frame(&mut app, &ctx, 1.);
        let check = |app: &Moonglow, main: bool| {
            let a = app.dock.find_tab(&design).unwrap();
            let b = app.dock.find_tab(&source).unwrap();
            assert_eq!(a.surface, b.surface);
            assert_eq!(a.surface.is_main(), main);
            assert_ne!(a.node, b.node);
            let egui_dock::Node::Horizontal(split) =
                &app.dock[a.surface][egui_dock::NodeIndex::root()]
            else {
                panic!("missing source split")
            };
            assert!((split.fraction - 0.43).abs() < 0.01, "share {}", split.fraction);
        };
        check(&app, false);
        app.run(Action::Close);
        frame(&mut app, &ctx, 2.);
        drop(app);
        let mut app = start();
        let ctx = Context::default();
        frame(&mut app, &ctx, 0.);
        frame(&mut app, &ctx, 1.);
        check(&app, true);
        assert!(app.dock.find_tab(&Tab::ModuleProperties).is_some());
    })
    .join()
    .unwrap();
}

pub(super) fn immediate_context() -> Context {
    let ctx = Context::default();
    ctx.set_embed_viewports(false);
    Context::set_immediate_viewport_renderer(|ctx, mut viewport| {
        let id = viewport.ids.this;
        let mut input = RawInput {
            viewport_id: id,
            focused: true,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1300., 850.))),
            ..Default::default()
        };
        input.viewports.insert(id, Default::default());
        ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui)).textures_delta.clear();
    });
    ctx
}

#[test]
fn the_last_area_keeps_its_target_and_leaves_a_placeholder_until_return() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("native-last-area");
        let mut app = app_with(Vec::new());
        app.open_module(&sample_module(&dir));
        let ctx = immediate_context();
        frame(&mut app, &ctx, 0.);
        let area = Tab::Area(ResRef::from_str("start").unwrap());
        app.dock = egui_dock::DockState::new(vec![area.clone()]);
        app.move_to_desktop(area.clone(), false);
        frame(&mut app, &ctx, 1.);
        assert!(app.dock.find_tab(&Tab::NoArea).unwrap().surface.is_main());
        assert_eq!(app.active_editor(), Some(&area));
        assert_eq!(app.front_tab(), Some(area.clone()));
        app.run(Action::OpenTab(area.clone()));
        frame(&mut app, &ctx, 2.);
        assert_eq!(app.dock.iter_all_tabs().filter(|(_, t)| **t == area).count(), 1);
        // Loss of native window support must recover an existing window too.
        ctx.set_embed_viewports(true);
        frame(&mut app, &ctx, 3.);
        assert!(app.dock.find_tab(&area).unwrap().surface.is_main());
        assert!(app.dock.find_tab(&Tab::NoArea).is_none());
        assert_eq!(app.active_editor(), Some(&area));
    })
    .join()
    .unwrap();
}
