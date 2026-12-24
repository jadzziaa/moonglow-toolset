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
        let surface = app.dock.find_tab(&source).unwrap().surface;
        let egui_dock::Node::Horizontal(split) =
            &mut app.dock[surface][egui_dock::NodeIndex::root()]
        else {
            panic!("missing original split")
        };
        assert!((split.fraction - 0.43).abs() < 0.01);
        split.fraction = 0.61;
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
            assert!((split.fraction - 0.61).abs() < 0.01, "share {}", split.fraction);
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

/// Real child frames with input independent of the main window.
#[derive(Default)]
struct Child {
    minimized: bool,
    popup: bool,
    focused: Option<egui::Id>,
    focus: Option<egui::Id>,
    grid: Option<u32>,
    events: Vec<egui::Event>,
    drop: Option<(std::path::PathBuf, Option<egui::Pos2>)>,
    away: bool,
    close: bool,
}

impl Child {
    fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            self.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            });
        }
    }

    fn click(&mut self, pos: egui::Pos2) {
        self.events.push(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            self.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
    }
}

fn controlled() -> (Context, std::rc::Rc<std::cell::RefCell<Child>>) {
    let ctx = Context::default();
    ctx.set_embed_viewports(false);
    let controls = std::rc::Rc::new(std::cell::RefCell::new(Child::default()));
    let child = controls.clone();
    Context::set_immediate_viewport_renderer(move |ctx, mut view| {
        let id = view.ids.this;
        let mut c = child.borrow_mut();
        let mut input = RawInput {
            viewport_id: id,
            focused: !c.away,
            events: std::mem::take(&mut c.events),
            time: Some(ctx.input(|i| i.time)),
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100., 800.))),
            ..Default::default()
        };
        let mut viewport = egui::ViewportInfo {
            focused: Some(!c.away),
            minimized: Some(c.minimized),
            ..Default::default()
        };
        let point = c.drop.take().and_then(|(path, pos)| {
            input.dropped_files.push(std::sync::Arc::new(crate::modules::DroppedFile(path)));
            pos
        });
        if std::mem::take(&mut c.close) {
            viewport.events.push(egui::ViewportEvent::Close);
        }
        input.viewports.insert(id, viewport);
        ctx.run_ui(input, |ui| {
            crate::hak_drops::point(ctx, point);
            if let Some(field) = c.focus.take() {
                ui.memory_mut(|m| m.request_focus(field));
            }
            if let Some(grid) = c.grid.take() {
                mg_ui::table_view::take_keys(ctx, grid);
            }
            (view.viewport_ui_cb)(ui);
            c.popup = egui::Popup::is_any_open(ctx);
            c.focused = ctx.memory(|m| m.focused());
        })
        .textures_delta
        .clear();
    });
    (ctx, controls)
}

#[test]
fn a_detached_hak_receives_its_own_files_even_without_focus() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("ui-desktop-hak-drop");
        let mut app = app_in(Mode::Tabs, vec![]);
        app.open_module(&sample_module(&dir));
        let (ctx, child) = controlled();
        frame(&mut app, &ctx, 0.);
        mg_ui::hak_view::new_hak(&mut app);
        mg_ui::hak_view::new_hak(&mut app);
        frame(&mut app, &ctx, 1.);
        let tab = Tab::Hak(app.haks[0].id);
        app.move_to_desktop(tab.clone(), false);
        frame(&mut app, &ctx, 2.);
        frame(&mut app, &ctx, 3.);
        let at = app.dock.find_tab(&tab).unwrap();
        assert!(!at.surface.is_main());
        let pos = app.dock.leaf(at.node_path()).unwrap().viewport.center();
        let path = dir.join("rain.txi");
        std::fs::write(&path, "rain").unwrap();
        child.borrow_mut().away = true;
        child.borrow_mut().drop = Some((path.clone(), Some(pos)));
        frame(&mut app, &ctx, 4.);
        assert_eq!(app.haks[0].hak.items().len(), 1, "{:?}", app.log.entries);
        child.borrow_mut().drop = Some((path.clone(), Some(pos)));
        frame(&mut app, &ctx, 5.);
        assert!(app.haks[0].adding.is_some());
        child.borrow_mut().away = false;
        child.borrow_mut().key(egui::Key::Escape, egui::Modifiers::NONE);
        frame(&mut app, &ctx, 6.);
        assert!(app.haks[0].adding.is_none());
        assert!(app.haks[1].hak.items().is_empty() && app.import.is_none());

        // The point for the previous drop is gone. If this viewport
        // disappears with the chooser up, the next drop still works.
        frame(&mut app, &ctx, 7.);
        child.borrow_mut().drop = Some((path.clone(), None));
        frame(&mut app, &ctx, 8.);
        assert!(app.haks[0].adding.is_none() && app.import.is_none());
        app.run(Action::CloseTab(tab));
        frame(&mut app, &ctx, 9.);
        frame(&mut app, &ctx, 10.);
        let at = app.dock.find_tab(&Tab::Hak(app.haks[1].id)).unwrap();
        let pos = app.dock.leaf(at.node_path()).unwrap().viewport.center();
        let input = RawInput {
            time: Some(11.),
            dropped_files: vec![std::sync::Arc::new(crate::modules::DroppedFile(path))],
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            crate::hak_drops::point(ui.ctx(), Some(pos));
            app.ui(ui);
        })
        .textures_delta
        .clear();
        assert_eq!(app.haks[1].hak.items().len(), 1, "{:?}", app.log.entries);
        assert!(app.import.is_none());
    })
    .join()
    .unwrap();
}

#[test]
fn a_detached_hak_hands_module_import_back_to_the_main_window() {
    use egui::Key::{Enter, Escape, Space, Tab as Next};
    use egui::ViewportCommand as Cmd;
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("ui-desktop-hak-import");
        let path = dir.join("rain.txi");
        std::fs::write(&path, "rain").unwrap();
        let mut app = app_in(Mode::Tabs, vec![]);
        app.open_module(&sample_module(&dir));
        let (ctx, child) = controlled();
        let mut main = MainWindow::default();
        main.step(&mut app, &ctx);
        mg_ui::hak_view::new_hak(&mut app);
        let tab = Tab::Hak(app.haks[0].id);
        main.step(&mut app, &ctx);
        app.move_to_desktop(tab.clone(), false);
        main.step(&mut app, &ctx);
        main.step(&mut app, &ctx);
        assert!(!app.dock.find_tab(&tab).unwrap().surface.is_main());

        for point in [None, Some(egui::pos2(1040., 9.))] {
            main.hidden = true;
            main.focused = false;
            child.borrow_mut().away = false;
            child.borrow_mut().drop = Some((path.clone(), point));
            main.step(&mut app, &ctx);
            if point.is_none() {
                // Select the module and activate Continue in the child.
                main.step(&mut app, &ctx);
                for key in [Next, Next, Space, Next, Enter] {
                    child.borrow_mut().key(key, egui::Modifiers::NONE);
                    main.step(&mut app, &ctx);
                }
            }
            assert_eq!(app.import.as_ref().unwrap().resources.len(), 1);
            assert!(main.queued.contains(&Cmd::Minimized(false)));
            assert!(main.queued.contains(&Cmd::Focus));

            main.hidden = false;
            main.focused = true;
            child.borrow_mut().away = true;
            main.step(&mut app, &ctx);
            let mut keyboard = Child::default();
            keyboard.key(Escape, egui::Modifiers::NONE);
            main.events = keyboard.events;
            main.step(&mut app, &ctx);
            assert!(app.import.is_none());
            assert!(app.haks[0].hak.items().is_empty());
            assert!(!app.ws.as_ref().unwrap().module.is_dirty());
            main.step(&mut app, &ctx);
        }

        // Opening this hak again belongs to its existing window.
        let archive = dir.join("again.hak");
        app.haks[0].hak.save(Some(&archive)).unwrap();
        main.hidden = true;
        main.focused = false;
        child.borrow_mut().away = false;
        child.borrow_mut().drop = Some((archive, None));
        main.step(&mut app, &ctx);
        assert_eq!(app.haks.len(), 1);
        assert!(!main.queued.contains(&Cmd::Minimized(false)));
        assert!(!main.queued.contains(&Cmd::Focus));
    })
    .join()
    .unwrap();
}

#[test]
fn main_save_and_close_include_a_held_desktop_tag_once() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("desktop-held-tag");
        let path = sample_module(&dir);
        let key = ResKey::parse("sign", ResType::UTW).unwrap();
        let mut module = Module::open(&path).unwrap();
        let mut sign = Gff::new(*b"UTW ");
        sign.root.set("Tag", mg_gff::Value::String(b"BEFORE".to_vec()));
        module.set(key, sign.to_bytes().unwrap());
        module.save().unwrap();
        let mut app = app_with(Vec::new());
        app.open_module(&path);
        let (ctx, c) = controlled();
        app.run(Action::OpenTab(Tab::Blueprint(key)));
        app.move_to_desktop(Tab::Blueprint(key), false);
        frame(&mut app, &ctx, 0.);
        frame(&mut app, &ctx, 1.);
        let type_tag = |app: &mut Moonglow, time: f64, text: &str| {
            c.borrow_mut().focus = Some(egui::Id::unique((
                "blueprint",
                key,
                &mg_edit::GffPath::root(),
                "Tag",
                "window",
            )));
            frame(app, &ctx, time);
            c.borrow_mut().key(egui::Key::A, egui::Modifiers::COMMAND);
            c.borrow_mut().events.push(egui::Event::Text(text.into()));
            frame(app, &ctx, time + 0.1);
        };
        type_tag(&mut app, 2., "SAVED");
        app.actions.push(Action::Save);
        frame(&mut app, &ctx, 3.);
        let mut disk = mg_edit::Workspace::new(Module::open(&path).unwrap());
        assert_eq!(disk.doc(&key).unwrap().root.string("Tag").unwrap(), b"SAVED");
        let depth = app.ws.as_ref().unwrap().undo_depth();
        type_tag(&mut app, 4., "CANCEL");
        app.actions.push(Action::Close);
        frame(&mut app, &ctx, 5.);
        assert_eq!(app.confirm_discard, Some(Action::Close));
        c.borrow_mut().away = true;
        frame(&mut app, &ctx, 5.1);
        let mut root = Child::default();
        root.key(egui::Key::Escape, egui::Modifiers::NONE);
        let input = RawInput { time: Some(5.2), events: root.events, ..Default::default() };
        ctx.run_ui(input, |ui| app.ui(ui)).textures_delta.clear();
        assert!(app.confirm_discard.is_none());
        let ws = app.ws.as_mut().unwrap();
        assert_eq!(ws.undo_depth(), depth + 1);
        assert_eq!(ws.doc(&key).unwrap().root.string("Tag").unwrap(), b"CANCEL");
        ws.undo().unwrap();
        assert_eq!(ws.doc(&key).unwrap().root.string("Tag").unwrap(), b"SAVED");
    })
    .join()
    .unwrap();
}

#[test]
fn undo_in_a_desktop_field_or_grid_leaves_module_edits_alone() {
    for grid in [false, true] {
        std::thread::spawn(move || {
            let dir = mg_testkit::scratch_dir(if grid { "desktop-grid" } else { "desktop-field" });
            let mut app = app_with(Vec::new());
            app.open_module(&sample_module(&dir));
            let key = ResKey::parse("changed", ResType::TXT).unwrap();
            app.run(Action::Apply(mg_edit::Command::new(
                "Marked",
                vec![mg_edit::Edit::SetResource { key, data: Some(b"keep".to_vec()) }],
            )));
            let (ctx, c) = controlled();
            let tab = if grid {
                let file = dir.join("prices.2da");
                std::fs::write(&file, SMALL_TABLE).unwrap();
                Tab::Table(mg_ui::table_view::open_path(&mut app, &file).unwrap())
            } else {
                Tab::References
            };
            app.run(Action::OpenTab(tab.clone()));
            app.move_to_desktop(tab.clone(), false);
            frame(&mut app, &ctx, 0.);
            frame(&mut app, &ctx, 1.);
            if let Tab::Table(id) = tab {
                app.tables[0].edit.set(0, 1, Some("9".into())).unwrap();
                c.borrow_mut().grid = Some(id);
            } else {
                c.borrow_mut().click(egui::pos2(205., 46.));
            }
            frame(&mut app, &ctx, 2.);
            if !grid {
                c.borrow_mut().events.push(egui::Event::Text("needle".into()));
                frame(&mut app, &ctx, 3.);
                assert_eq!(app.references.input, "needle");
            }
            frame(&mut app, &ctx, 4.);
            c.borrow_mut().key(egui::Key::Z, egui::Modifiers::COMMAND);
            frame(&mut app, &ctx, 5.);
            assert!(app.ws.as_ref().unwrap().module.contains(&key), "grid={grid}");
            if grid {
                assert!(!app.tables[0].edit.is_dirty());
            } else {
                assert!(app.references.input.is_empty());
            }
        })
        .join()
        .unwrap();
    }
}

#[test]
fn close_of_a_native_group_keeps_the_archive_through_the_table_question() {
    std::thread::spawn(|| {
        use mg_module::hak_edit::{Hak, Source};
        let dir = mg_testkit::scratch_dir("desktop-group-close");
        let path = dir.join("items.hak");
        let key = ResKey::parse("prices", ResType::TWODA).unwrap();
        let mut hak = Hak::new();
        hak.add_sources(vec![(key, Source::Bytes(SMALL_TABLE.to_vec().into()))]).unwrap();
        hak.save(Some(&path)).unwrap();
        let (ctx, c) = controlled();
        let mut app = app_with(Vec::new());
        let parent = mg_ui::hak_view::open_at(&mut app, &path).unwrap();
        let table = mg_ui::table_view::open_in_hak(&mut app, parent, key).unwrap();
        frame(&mut app, &ctx, 0.);
        let archive = Tab::Hak(parent);
        app.dock = egui_dock::DockState::new(vec![archive.clone(), Tab::Table(table)]);
        app.move_to_desktop(archive, true);
        frame(&mut app, &ctx, 1.);
        app.tables[0].edit.set(0, 1, Some("9".into())).unwrap();
        let mut time = 1.;
        let mut step = |app: &mut Moonglow| {
            time += 0.1;
            frame(app, &ctx, time);
        };
        for cancel in [true, false] {
            c.borrow_mut().close = true;
            step(&mut app);
            step(&mut app);
            assert_eq!(app.haks.len(), 1, "the table still has its parent");
            assert!(app.tables[0].edit.is_dirty());
            c.borrow_mut().key(
                if cancel { egui::Key::Escape } else { egui::Key::Enter },
                egui::Modifiers::NONE,
            );
            step(&mut app);
            step(&mut app);
            if cancel {
                assert!(app.tables[0].edit.is_dirty());
                assert!(!app.haks[0].hak.is_dirty());
            }
        }
        assert!(app.tables.is_empty());
        assert!(app.haks[0].hak.is_dirty());
        app.haks[0].hak.path = Some(path.join("bad.hak"));
        c.borrow_mut().key(egui::Key::Enter, egui::Modifiers::NONE);
        step(&mut app);
        step(&mut app);
        assert!(app.haks[0].hak.is_dirty());
        assert!(app.log.entries.iter().any(|(_, m)| m.contains("Could not save the hak")));
        app.haks[0].hak.path = Some(path.clone());
        c.borrow_mut().key(egui::Key::Enter, egui::Modifiers::NONE);
        step(&mut app);
        step(&mut app);
        assert!(app.haks.is_empty());
        let bytes = Hak::open(&path).unwrap().data(key).unwrap();
        let saved = mg_2da::TwoDa::parse(&bytes, mg_core::Codepage::default()).unwrap();
        assert_eq!(saved.get(0, "Cost"), Some("9"));
    })
    .join()
    .unwrap();
}

#[test]
fn rotate_targets_the_focused_area_despite_the_other_area_drawing_last() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("desktop-two-areas");
        let path = sample_module(&dir);
        let mut module = Module::open(&path).unwrap();
        let a = ResKey::parse("start", ResType::ARE).unwrap();
        let b = ResKey::parse("second", ResType::ARE).unwrap();
        for area in [a, b] {
            let mut doc = Gff::new(*b"ARE ");
            doc.root.set("Width", mg_gff::Value::Int(2));
            doc.root.set("Height", mg_gff::Value::Int(3));
            module.set(area, doc.to_bytes().unwrap());
            module.set(
                ResKey::new(area.resref, ResType::GIT),
                Gff::new(*b"GIT ").to_bytes().unwrap(),
            );
        }
        module.save().unwrap();
        let mut app = app_with(Vec::new());
        app.settings.key_bindings.insert("rotate-area".into(), vec!["F9".into()]);
        app.open_module(&path);
        let (ctx, c) = controlled();
        frame(&mut app, &ctx, 0.);
        let first = Tab::Area(a.resref);
        let second = Tab::Area(b.resref);
        app.dock = egui_dock::DockState::new(vec![first.clone(), second.clone()]);
        app.move_to_desktop(first.clone(), false);
        frame(&mut app, &ctx, 1.);
        frame(&mut app, &ctx, 2.);
        for (i, area) in [a, b].into_iter().enumerate() {
            app.area_views.get_mut(&area.resref).unwrap().selection =
                vec![(mg_area::ObjectKind::Placeable, i)];
        }
        frame(&mut app, &ctx, 3.);
        assert_eq!(app.active_editor(), Some(&first));
        assert_eq!(app.palette.area, Some(a.resref));
        c.borrow_mut().key(egui::Key::F9, egui::Modifiers::NONE);
        frame(&mut app, &ctx, 4.);
        assert_eq!(app.rotate_area.as_ref().unwrap().area, a.resref);
        frame(&mut app, &ctx, 4.1);
        c.borrow_mut().key(egui::Key::Enter, egui::Modifiers::NONE);
        frame(&mut app, &ctx, 4.2);
        let ws = app.ws.as_mut().unwrap();
        assert_eq!(ws.doc(&a).unwrap().root.integer("Width"), Some(3));
        assert_eq!(ws.doc(&b).unwrap().root.integer("Width"), Some(2));
        c.borrow_mut().away = true;
        app.run(Action::OpenTab(second.clone()));
        frame(&mut app, &ctx, 5.);
        assert_eq!(app.active_editor(), Some(&second));
        assert_eq!(app.palette.area, Some(b.resref));
    })
    .join()
    .unwrap();
}

#[test]
fn an_exit_question_can_be_canceled_if_the_main_window_stays_minimized() {
    std::thread::spawn(|| {
        let dir = mg_testkit::scratch_dir("desktop-minimized-exit");
        let mut app = app_with(Vec::new());
        app.open_module(&sample_module(&dir));
        let key = ResKey::parse("hello", ResType::NSS).unwrap();
        let tab = Tab::Script(key);
        let (ctx, c) = controlled();
        app.run(Action::OpenTab(tab.clone()));
        app.move_to_desktop(tab, false);
        frame(&mut app, &ctx, 0.);
        frame(&mut app, &ctx, 1.);
        c.borrow_mut().focus = Some(egui::Id::unique(("script", key)));
        frame(&mut app, &ctx, 2.);
        c.borrow_mut().events.push(egui::Event::Text("draft".into()));
        frame(&mut app, &ctx, 3.);
        assert!(app.script_text(key).unwrap().contains("draft"));
        app.actions.push(Action::Quit);
        frame(&mut app, &ctx, 4.);
        assert_eq!(app.confirm_discard, Some(Action::Quit));
        let minimized = |app: &mut Moonglow, time| {
            let mut input = RawInput { time: Some(time), focused: false, ..Default::default() };
            input.viewports.insert(
                ViewportId::ROOT,
                egui::ViewportInfo {
                    focused: Some(false),
                    minimized: Some(true),
                    ..Default::default()
                },
            );
            let mut out = ctx.run_ui(input, |ui| app.ui(ui));
            out.textures_delta.clear();
            out.viewport_output.remove(&ViewportId::ROOT).unwrap().commands
        };
        let commands = minimized(&mut app, 4.1);
        assert!(commands.contains(&egui::ViewportCommand::Minimized(false)));
        assert!(commands.contains(&egui::ViewportCommand::Focus));
        c.borrow_mut().key(egui::Key::Escape, egui::Modifiers::NONE);
        minimized(&mut app, 4.2);
        assert!(app.confirm_discard.is_none());
        minimized(&mut app, 4.3);
        c.borrow_mut().events.push(egui::Event::Text("again".into()));
        minimized(&mut app, 4.4);
        assert!(app.script_text(key).unwrap().contains("draftagain"));
    })
    .join()
    .unwrap();
}

/// Stands in for eframe's main window, which answers `RequestPaste` for
/// itself alone: the command is queued as its frame ends, the clipboard is
/// read once the next one is painted (a hidden window's only if told to
/// paint), and the Paste is the first event of the one after.
#[derive(Default)]
struct MainWindow {
    restored: Option<ViewportId>,
    clipboard: Option<&'static str>,
    hidden: bool,
    focused: bool,
    /// The widget given its keys in the next frame.
    focus: Option<egui::Id>,
    events: Vec<egui::Event>,
    queued: Vec<egui::ViewportCommand>,
    time: f64,
}

impl MainWindow {
    fn step(&mut self, app: &mut Moonglow, ctx: &Context) {
        use egui::ViewportCommand as Cmd;
        self.time += 0.1;
        let painted = !self.hidden || self.queued.contains(&Cmd::RequestPaintWhileHidden);
        let mut input = RawInput {
            time: Some(self.time),
            focused: self.focused,
            events: std::mem::take(&mut self.events),
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400., 900.))),
            ..Default::default()
        };
        input.viewports.insert(
            ViewportId::ROOT,
            egui::ViewportInfo {
                focused: Some(self.focused),
                minimized: Some(self.hidden),
                ..Default::default()
            },
        );
        let focus = self.focus.take();
        let mut out = ctx.run_ui(input, |ui| {
            if let Some(id) = focus {
                ui.memory_mut(|m| m.request_focus(id));
            }
            app.ui(ui);
        });
        out.textures_delta.clear();
        if painted {
            for cmd in self.queued.drain(..) {
                if cmd == Cmd::RequestPaste
                    && let Some(text) = self.clipboard
                {
                    self.events.push(egui::Event::Paste(text.into()));
                }
            }
        }
        self.restored = None;
        for (id, window) in out.viewport_output {
            if id == ViewportId::ROOT {
                self.queued.extend(window.commands);
            } else {
                // The outermost viewport receives the commands for its children too.
                if window.commands.contains(&Cmd::Minimized(false))
                    && window.commands.contains(&Cmd::Focus)
                {
                    self.restored = Some(id);
                }
                // (eframe never answers it there.)
                assert!(!window.commands.contains(&Cmd::RequestPaste));
            }
        }
    }

    fn asked(&self) -> bool {
        self.queued.contains(&egui::ViewportCommand::RequestPaste)
    }
}

const SHIFT_INSERT: (egui::Key, egui::Modifiers) = (egui::Key::Insert, egui::Modifiers::SHIFT);

/// The script hello in the main window, its editor with the keys there, and
/// Find References in a desktop window, its field with the keys there.
fn with_paste_windows(
    name: &'static str,
    test: impl FnOnce(&mut Moonglow, &Context, &std::cell::RefCell<Child>, &mut MainWindow, ResKey)
    + Send
    + 'static,
) {
    std::thread::spawn(move || {
        let dir = mg_testkit::scratch_dir(name);
        let mut app = app_with(Vec::new());
        app.open_module(&sample_module(&dir));
        let key = ResKey::parse("hello", ResType::NSS).unwrap();
        let (ctx, c) = controlled();
        app.run(Action::OpenTab(Tab::Script(key)));
        app.run(Action::OpenTab(Tab::References));
        app.move_to_desktop(Tab::References, false);
        let mut main = MainWindow { clipboard: Some("zz1"), ..Default::default() };
        main.step(&mut app, &ctx);
        main.step(&mut app, &ctx);
        app.run(Action::OpenTab(Tab::Script(key)));
        main.focus = Some(egui::Id::unique(("script", key)));
        main.step(&mut app, &ctx);
        c.borrow_mut().click(egui::pos2(205., 46.));
        main.step(&mut app, &ctx);
        main.step(&mut app, &ctx);
        main.queued.clear();
        let at = app.dock.find_tab(&Tab::References).unwrap();
        assert!(app.dock.get_window_state(at.surface).unwrap().desktop.is_some());
        test(&mut app, &ctx, &c, &mut main, key);
    })
    .join()
    .unwrap();
}

/// How often `text` is in the main window's script.
fn in_script(app: &Moonglow, key: ResKey, text: &str) -> usize {
    app.script_text(key).unwrap().matches(text).count()
}

#[test]
fn shift_insert_pastes_once_in_a_desktop_window() {
    for hidden in [false, true] {
        let name = if hidden { "desktop-paste-hidden" } else { "desktop-paste" };
        with_paste_windows(name, move |app, ctx, c, main, key| {
            main.hidden = hidden;
            c.borrow_mut().key(SHIFT_INSERT.0, SHIFT_INSERT.1);
            main.step(app, ctx);
            assert!(main.asked(), "hidden={hidden}");
            main.step(app, ctx);
            assert_eq!(app.references.input, "");
            main.step(app, ctx);
            assert_eq!(app.references.input, "zz1", "hidden={hidden}");
            for _ in 0..4 {
                main.step(app, ctx);
            }
            assert_eq!(app.references.input, "zz1");
            // The keys held down: one paste for each press.
            for _ in 0..3 {
                c.borrow_mut().key(SHIFT_INSERT.0, SHIFT_INSERT.1);
                main.step(app, ctx);
            }
            for _ in 0..4 {
                main.step(app, ctx);
            }
            assert_eq!(app.references.input, "zz1".repeat(4));
            // Ctrl+V comes to the window itself, which asks for nothing.
            c.borrow_mut().events.push(egui::Event::Paste("own".into()));
            main.step(app, ctx);
            assert!(!main.asked());
            assert_eq!(app.references.input, format!("{}own", "zz1".repeat(4)));
            assert_eq!(in_script(app, key, "zz1"), 0);
        });
    }
}

#[test]
fn a_desktop_text_menu_pastes_through_the_main_window() {
    with_paste_windows("desktop-paste-menu", |app, ctx, c, main, key| {
        // (Nothing selected: the row lit first is Paste.)
        c.borrow_mut().key(egui::Key::F10, egui::Modifiers::SHIFT);
        main.step(app, ctx);
        main.step(app, ctx);
        c.borrow_mut().key(egui::Key::Enter, egui::Modifiers::NONE);
        main.step(app, ctx);
        assert!(main.asked());
        for _ in 0..4 {
            main.step(app, ctx);
        }
        assert_eq!(app.references.input, "zz1");
        assert_eq!(in_script(app, key, "zz1"), 0);
    });
}

/// The main window gets the keys before the paste comes: it is neither
/// window's, then or once the desktop window has the keys again.
#[test]
fn a_desktop_paste_is_dropped_when_its_window_loses_the_keys() {
    for wait in [0, 1] {
        let name = if wait == 0 { "desktop-paste-away" } else { "desktop-paste-away-late" };
        with_paste_windows(name, move |app, ctx, c, main, key| {
            c.borrow_mut().key(SHIFT_INSERT.0, SHIFT_INSERT.1);
            main.step(app, ctx);
            for _ in 0..wait {
                main.step(app, ctx);
            }
            c.borrow_mut().away = true;
            main.focused = true;
            main.events.push(egui::Event::WindowFocused(true));
            main.step(app, ctx);
            main.step(app, ctx);
            c.borrow_mut().away = false;
            main.focused = false;
            for _ in 0..4 {
                main.step(app, ctx);
            }
            assert_eq!(app.references.input, "", "wait={wait}");
            assert_eq!(in_script(app, key, "zz1"), 0, "wait={wait}");
        });
    }
    // Gone and back between two frames.
    with_paste_windows("desktop-paste-flick", |app, ctx, c, main, _| {
        c.borrow_mut().key(SHIFT_INSERT.0, SHIFT_INSERT.1);
        main.step(app, ctx);
        c.borrow_mut()
            .events
            .extend([egui::Event::WindowFocused(false), egui::Event::WindowFocused(true)]);
        for _ in 0..4 {
            main.step(app, ctx);
        }
        assert_eq!(app.references.input, "");
    });
}

/// An empty clipboard sends nothing: the main window's own Ctrl+V, even in
/// the very frame the paste was due, and its own Shift+Insert stay its own.
#[test]
fn the_main_window_keeps_its_own_pastes_after_an_empty_desktop_one() {
    with_paste_windows("desktop-paste-empty", |app, ctx, c, main, key| {
        main.clipboard = None;
        c.borrow_mut().key(SHIFT_INSERT.0, SHIFT_INSERT.1);
        main.step(app, ctx);
        main.step(app, ctx);
        c.borrow_mut().away = true;
        main.focused = true;
        main.events.extend([egui::Event::WindowFocused(true), egui::Event::Paste("own1".into())]);
        main.step(app, ctx);
        assert_eq!(in_script(app, key, "own1"), 1);
        main.clipboard = Some("zz1");
        for pressed in [true, false] {
            main.events.push(egui::Event::Key {
                key: SHIFT_INSERT.0,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: SHIFT_INSERT.1,
            });
        }
        main.step(app, ctx);
        assert!(main.asked());
        assert!(!main.queued.contains(&egui::ViewportCommand::RequestPaintWhileHidden));
        for _ in 0..4 {
            main.step(app, ctx);
        }
        assert_eq!(in_script(app, key, "zz1"), 1);
        assert_eq!(app.references.input, "");
    });
}

/// A project question up before the paste comes: no window takes it.
#[test]
fn a_desktop_paste_is_dropped_under_a_project_question() {
    with_paste_windows("desktop-paste-question", |app, ctx, c, main, key| {
        c.borrow_mut().key(SHIFT_INSERT.0, SHIFT_INSERT.1);
        main.step(app, ctx);
        app.confirm_discard = Some(Action::Quit);
        main.step(app, ctx);
        main.step(app, ctx);
        app.confirm_discard = None;
        for _ in 0..4 {
            main.step(app, ctx);
        }
        assert_eq!(app.references.input, "");
        assert_eq!(in_script(app, key, "zz1"), 0);
    });
}

#[test]
fn tab_menu_in_a_desktop_window_returns_to_its_field() {
    with_paste_windows("desktop-tab-menu", |app, ctx, c, main, key| {
        let original = c.borrow().focused;
        assert!(original.is_some());
        c.borrow_mut().key(egui::Key::F10, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
        main.step(app, ctx);
        main.step(app, ctx);
        assert!(c.borrow().popup);
        assert_ne!(c.borrow().focused, original);
        assert!(!egui::Popup::is_any_open(ctx));
        c.borrow_mut().key(egui::Key::Escape, egui::Modifiers::NONE);
        main.step(app, ctx);
        main.step(app, ctx);
        assert!(!c.borrow().popup);
        assert_eq!(c.borrow().focused, original);
        c.borrow_mut().events.push(egui::Event::Text("still here".into()));
        main.step(app, ctx);
        assert_eq!(app.references.input, "still here");
        assert_eq!(in_script(app, key, "still here"), 0);
    });
}

#[test]
fn tab_menu_from_the_main_window_restores_the_minimized_host() {
    with_paste_windows("desktop-tab-menu-restore", |app, ctx, c, main, _| {
        assert_eq!(app.front_tab(), Some(Tab::References));
        c.borrow_mut().away = true;
        c.borrow_mut().minimized = true;
        main.focused = true;
        main.step(app, ctx);
        assert!(main.restored.is_none());
        let at = app.dock.find_tab(&Tab::References).unwrap();
        let host = app.dock.get_window_state(at.surface).unwrap().desktop.unwrap();
        main.events.push(egui::Event::Key {
            key: egui::Key::F10,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            pressed: true,
            repeat: false,
            physical_key: None,
        });
        main.step(app, ctx);
        assert_eq!(main.restored, Some(host));
        assert!(c.borrow().popup);
        assert!(!egui::Popup::is_any_open(ctx));
    });
}
