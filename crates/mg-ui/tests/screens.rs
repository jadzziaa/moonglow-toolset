//! Screenshots of windows for looking at their layout, rendered with wgpu
//! into `target/test-output/screens/` (kept from run to run: each test adds
//! its pictures). Not checks; run by hand:
//! `cargo test -p mg-ui --test screens -- --ignored`. With `MG_LIGHT` set,
//! in the light theme (Options › General › Theme: Light), into
//! `target/test-output/screens-light/` (a folder of the same name for
//! each: `screens-light/screens-area/`...); the tests' own files then
//! belong in another folder, or the dark run's pictures beside them are
//! emptied with them: `MG_LIGHT=1 MOONGLOW_TEST_OUTPUT=target/test-output-light
//! cargo test -p mg-ui --test screens -- --ignored`.

use std::sync::Arc;

// (Moonglow's cache folder the tests' own, set before `main`.)
#[path = "support/own_cache.rs"]
mod own_cache;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use mg_core::ResType;
use mg_edit::GffPath;
use mg_module::script_wizard::{ClassLevel, Lists, Perform};
use mg_resman::{GameInstall, ResKey};
use mg_ui::script_wizard::{ScriptWizard, Step};
use mg_ui::{Moonglow, NoDialogs};

/// Waits for the tables' descriptions' folders, walked on threads of
/// their own.
fn described(h: &mut Harness<'_, Moonglow>) {
    for _ in 0..500 {
        h.run_steps(1);
        if !h.state().tables.iter().any(mg_ui::table_view::TableDoc::walking) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The pictures are in the light theme (`MG_LIGHT` set).
fn light() -> bool {
    std::env::var_os("MG_LIGHT").is_some()
}

/// The theme of the pictures.
fn theme() -> mg_uikit::Theme {
    if light() { mg_uikit::Theme::Light } else { mg_uikit::Theme::Dark }
}

/// Where the pictures meant for `dir` go: `dir`, or in the light theme its
/// relative subpath under `screens-light/`.
fn picture_dir(dir: &std::path::Path) -> std::path::PathBuf {
    if !light() {
        return dir.to_path_buf();
    }
    let root = mg_testkit::test_output();
    let light_root = root.join("screens-light");
    if dir.strip_prefix(&light_root).is_ok() {
        return dir.to_path_buf();
    }
    let rel = if let Ok(rel) = dir.strip_prefix(&root) {
        rel.strip_prefix("screens").unwrap_or(rel).to_path_buf()
    } else {
        std::path::PathBuf::from(dir.file_name().expect("a folder"))
    };
    let light = light_root.join(rel);
    std::fs::create_dir_all(&light).unwrap();
    light
}

/// The window in the theme of the pictures (Options › General › Light
/// theme), from its next frame.
fn themed(h: &mut Harness<'_, Moonglow>) {
    h.state_mut().settings.light_theme = light();
}

/// Frames until the UI stops asking for more (a scroll's animation) and
/// the window's own work is done, for at most 30 seconds (the app tests'
/// `settle`).
fn settle(h: &mut Harness<'_, Moonglow>) {
    let started = std::time::Instant::now();
    loop {
        let ran = h.try_run();
        if ran.is_ok() && h.state().under_way().is_none() {
            return;
        }
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30),
            "never settled: {:?}, {:?}",
            ran.err(),
            h.state().under_way()
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Frames until the widget whose rect `rect` gives has stayed in one
/// place for a few frames (a window that has just opened takes a few to
/// find its size and place; a scroll is animated), where an area view
/// keeps the window repainting.
fn at_rest(h: &mut Harness<'_, Moonglow>, rect: impl Fn(&Harness<'_, Moonglow>) -> egui::Rect) {
    let started = std::time::Instant::now();
    let (mut last, mut still) = (None, 0);
    while still < 4 {
        h.run_steps(1);
        let now = rect(h);
        still = if last == Some(now) { still + 1 } else { 0 };
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "never at rest");
        last = Some(now);
    }
}

/// Whether `n` is on the Top Bar, the Left Dock's tab bar (the Module
/// panel's header buttons) or the area view's header.
fn in_toolbar(n: &egui_kittest::Node<'_>) -> bool {
    let mut up = n.accesskit_node().parent();
    while let Some(p) = up {
        let bars = [
            "Top Bar",
            "Left Dock",
            "Area header",
            "More in Area header",
            "Lighting",
            "Overlays",
            "Audio",
            "Brush",
            "Area tools",
            "More Tools",
            "Compass",
            mg_ui::RIGHT_DOCK,
        ];
        if p.label().is_some_and(|l| bars.contains(&l.as_str())) {
            return true;
        }
        up = p.parent();
    }
    false
}

/// The first node `name` that is not in a toolbar (the editors' own Save,
/// Open, Compile; the palette's kinds and the area view's toolbar name
/// some of the same words).
#[track_caller]
fn apart<'t>(h: &'t Harness<'_, Moonglow>, name: &'t str) -> egui_kittest::Node<'t> {
    h.query_all_by_label(name)
        .find(|n| !in_toolbar(n))
        .unwrap_or_else(|| panic!("no {name} apart from the toolbars"))
}

/// Whether `n` is a dropdown's or a list's Filter field (its placeholder
/// "Filter"), not the module tree's, which says the same and is named
/// "Filter Module Tree".
fn list_filter(n: &egui_kittest::kittest::AccessKitNode<'_>) -> bool {
    n.placeholder() == Some("Filter") && n.label().as_deref() != Some("Filter Module Tree")
}

fn shoot(h: &mut Harness<'_, Moonglow>, dir: &std::path::Path, name: &str) {
    shoot_in(h, dir, name, light());
}

/// [`shoot`] in the theme `light` says, whichever the pictures are in (a
/// test that shows both).
fn shoot_in(h: &mut Harness<'_, Moonglow>, dir: &std::path::Path, name: &str, light: bool) {
    h.state_mut().settings.light_theme = light;
    // Steps rather than runs: animated views keep repainting.
    h.run_steps(3);
    let image = h.render().expect("render");
    image.save(picture_dir(dir).join(format!("{name}.png"))).unwrap();
}

/// Build Module's Unused results, a script a line with its files, one
/// chosen for Mark as Used, and Counted as Used open with the project
/// file's `[used]` (Jasperre's report, October 2026).
#[test]
#[ignore]
fn build_unused_and_counted_as_used() {
    use mg_module::verify::{ScriptFiles, Unused};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-build-used");
    let project = dir.join("project");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[used]\nscripts = [\"ai_*\", \"j_exec_target\"]\nblueprints = [\"spawn_*\"]\n",
    )
    .unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&project);
    let unused = |n: &str, t, s| {
        let key = ResKey::parse(n, t).unwrap();
        Unused { key, script: s }
    };
    let found = [
        unused("j_ai_old", ResType::NSS, Some(ScriptFiles::Both)),
        unused("j_debug", ResType::NCS, Some(ScriptFiles::CompiledOnly)),
        unused("j_test", ResType::NSS, Some(ScriptFiles::SourceOnly)),
        unused("guard_spare", ResType::UTC, None),
    ];
    // (M4's U28: the results are Problems' in the Bottom Dock, the first
    // chosen.)
    use mg_ui::problems::{Go, Problem, Source};
    let problems = found
        .iter()
        .map(|u| {
            let mut p = Problem::new(
                mg_module::doctor::Severity::Warning,
                u.key.to_string(),
                format!("Unused: {u}"),
                Some(Go::Resource(u.key)),
            );
            p.unused = Some(*u);
            p
        })
        .collect();
    let checked = app.ws.as_ref().map(|ws| ws.revision());
    app.problems.replace(Source::Build, problems, checked);
    // (Built with Unused ticked: Counted as Used shows for it alone.)
    app.problems.build_unused = true;
    app.problems.select(Some((Source::Build, 0)));
    app.settings.hide_log = false;
    app.settings.bottom_dock_height = Some(320);
    // (The dialog closed: Counted as Used and the row's menu are
    // Problems' since M4's U28.)
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 720.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    if h.state().bottom_dock_shows() != Some(mg_ui::Panel::Problems) {
        h.get_by_label("Status Bar").get_by_label("Problems").click();
        h.run();
    }
    // (The row's menu first: a click outside Counted as Used's popover,
    // a right click too, would only close it.)
    let row = "Warning: j_debug.ncs, Unused: j_debug.ncs (compiled only (no source))";
    h.get_by_label(row).click_secondary();
    h.run();
    assert!(h.query_by_label(mg_ui::problems::MARK_AS_USED).is_some(), "the row's menu open");
    shoot(&mut h, &dir, "build-unused-mark-menu");
    h.key_press(egui::Key::Escape);
    h.run();
    h.get_by_label("Counted as Used").click();
    h.run();
    shoot(&mut h, &dir, "build-unused-counted-as-used");
}

/// Build › Round-Trip Check in its menu, with its tip, and what it says in
/// the log once run (a module with a file that is no GFF under a GFF's
/// name: kept, and said).
#[test]
#[ignore]
fn build_round_trip_check() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-round-trip");
    let path = dir.join("sample.mod");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.set(ResKey::parse("hello", ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    m.set(ResKey::parse("broken", ResType::UTP).unwrap(), b"not a gff".to_vec());
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("Build").click();
    h.run();
    h.get_by_label("Round-Trip Check").hover();
    h.run_steps(30);
    shoot(&mut h, &dir, "build-round-trip-menu");
    h.get_by_label("Round-Trip Check").click();
    h.run();
    shoot(&mut h, &dir, "build-round-trip-log");
}

/// A color button's picker, open, with Paste beside it (a builder's
/// report: the picker copied a color and nothing pasted one back).
#[test]
#[ignore]
fn color_button_paste() {
    mg_testkit::gpu::hold();
    let mut h = Harness::builder().with_size(egui::vec2(420.0, 420.0)).wgpu().build_ui_state(
        |ui, rgb: &mut [u8; 3]| {
            mg_uikit::apply(ui.ctx(), theme());
            mg_ui::color_button::edit_srgb(ui, rgb).accessible_name("Color");
        },
        [158, 151, 211],
    );
    h.run();
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    let image = h.render().expect("render");
    let path = picture_dir(&mg_testkit::output_dir("screens"));
    image.save(path.join("color-button-paste.png")).unwrap();
    // Its right-click menu, the picker closed.
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click_secondary();
    h.run_steps(3);
    let image = h.render().expect("render");
    image.save(path.join("color-button-menu.png")).unwrap();
}

#[test]
#[ignore]
fn script_wizard_pages() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let dir = mg_testkit::output_dir("screens");
    let lists = Arc::new(Lists::load(app.game.as_deref().unwrap()));
    let key = ResKey::parse("dlg", ResType::DLG).unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    for condition in [true, false] {
        let mut w = ScriptWizard::new(
            key,
            GffPath::root(),
            "Active",
            condition,
            lists.clone(),
            "sc_001".into(),
        );
        w.classes.push(ClassLevel { class: None, level: Some(5) });
        w.items.push("key_1".into());
        w.give_items.push("nw_wswls001".into());
        w.perform = Perform::Store { tag: "store_1".into(), appraise: true };
        let pages = w.pages.len();
        let prefix = if condition { "condition" } else { "action" };
        h.state_mut().script_wizard = Some(w.clone());
        shoot(&mut h, &dir, &format!("wizard-{prefix}-choose"));
        for i in 0..pages {
            w.step = Step::Page(i);
            h.state_mut().script_wizard = Some(w.clone());
            shoot(&mut h, &dir, &format!("wizard-{prefix}-{i:02}"));
        }
        w.step = Step::Name;
        h.state_mut().script_wizard = Some(w.clone());
        shoot(&mut h, &dir, &format!("wizard-{prefix}-name"));
    }
}

/// The picture viewer's zoom (the owner's ruling of 2026-11-25): a
/// 1024 by 512 picture of squares and a gradient open read-only, fitted
/// (before: all it ever was), then zoomed in with the wheel about a point
/// (its percent at the corner, the squares' edges sharp), then at actual
/// pixels by a double click. Pictures in `target/item-l919-shots/`.
#[test]
#[ignore]
fn picture_viewer_zoom() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/item-l919-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = mg_testkit::output_dir("screens-picture-zoom");
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    let mut image = mg_image::Rgba::new(1024, 512);
    for y in 0..512usize {
        for x in 0..1024usize {
            let square = ((x / 32) + (y / 32)) % 2 == 0;
            let at = (y * 1024 + x) * 4;
            let shade = if square { 255u32 } else { 90 };
            image.data[at] = ((x as u32 / 4) * shade / 255) as u8;
            image.data[at + 1] = ((y as u32 / 2) * shade / 255) as u8;
            image.data[at + 2] = (200 * shade / 255) as u8;
            image.data[at + 3] = 255;
        }
    }
    std::fs::write(user.join("override/mg_l919.tga"), mg_image::write_tga(&image)).unwrap();
    let key = ResKey::from_filename("mg_l919.tga").unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        // (The sampler's own filtering: the tests' default does its own,
        // smoothing a magnified picture whatever the texture asks.)
        .with_render_options(egui_wgpu::RendererOptions {
            predictable_texture_filtering: false,
            ..egui_wgpu::RendererOptions::PREDICTABLE
        })
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
    let started = std::time::Instant::now();
    while mg_ui::viewers::picture_drawn(&h.ctx, key).is_none() {
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "never drawn");
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    settle(&mut h);
    let still = |h: &mut Harness<'_, Moonglow>| {
        let mut last = None;
        for _ in 0..200 {
            h.run_steps(2);
            let now = mg_ui::viewers::picture_drawn(&h.ctx, key);
            if now == last {
                return now.unwrap();
            }
            last = now;
        }
        panic!("never still");
    };
    let (rect, _) = still(&mut h);
    shoot(&mut h, &dir, "viewer-fitted");
    let at = egui::pos2(rect.min.x + rect.width() * 0.3, rect.min.y + rect.height() * 0.4);
    h.hover_at(at);
    h.run_steps(2);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 40.0 * 9.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    let (_, scale) = still(&mut h);
    assert!(scale > 1.0);
    shoot(&mut h, &dir, "viewer-zoomed");
}

/// Module Properties › Custom Content: the hak list, two rows chosen and
/// some haks not found.
#[test]
#[ignore]
fn module_properties_haks() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let user = dir.join("haks-user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let names = ["bloodwar", "bmmountainsv102", "cb_tile_atemple", "dia_udrkspid3", "ghcastlehd"];
    for name in &names[..3] {
        let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), empty).unwrap();
    }
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    let haks = names
        .iter()
        .map(|n| {
            let mut item = ifo::MOD_HAK_LIST.new_item();
            item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(*n));
            item
        })
        .collect();
    info.root.set(ifo::MOD_HAK_LIST.label, mg_gff::Value::List(haks));
    m.set_info(&info).unwrap();
    let path = dir.join("haks.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Custom Content").click();
    h.run_steps(2);
    h.state_mut().hak_list.selected = [1, 2].into_iter().collect();
    shoot(&mut h, &dir, "module-properties-haks");
    // The Advanced page's numbers, with Aurora's arrows.
    h.get_by_label("Advanced").click();
    h.run_steps(2);
    shoot(&mut h, &dir, "module-properties-advanced");
}

/// The main window's fix package (`target/test-output/screens-window/`):
/// Module Properties' window with its bar's Maximize button, the
/// window maximized (Restore), and Custom Content of an older module
/// that names its one hak in `Mod_Hak`. (Run on the code before the
/// package, the same pictures show the bar without its button and the
/// hak list saying the module has none.)
#[test]
#[ignore]
fn window_bar_maximize_and_an_older_hak() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-window");
    let user = dir.join("older-user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
    std::fs::write(user.join("hak/older.hak"), empty).unwrap();
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_HAK, ExoString::from("older"));
    m.set_info(&info).unwrap();
    let path = dir.join("older.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    // (Opened again: in a window of its own, not the middle the module
    // opened it in.)
    h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::ModuleProperties));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::ModuleProperties));
    h.run_steps(8);
    h.get_by_label("Custom Content").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "window-bar-maximize");
    h.state_mut().actions.push(mg_ui::Action::ToggleMaximize(mg_ui::Tab::ModuleProperties));
    h.run_steps(8);
    shoot(&mut h, &dir, "window-bar-restore");
}

/// Build › NWSync Content…: a module folder whose project names an
/// NWSync server, the game's storage holding its manifest and the first
/// of its 61 data files, and one of its three haks on disk, newer than the
/// manifest: as it opens (`nwsync-content`), a Sync through a slow
/// server of the test's canceled (`nwsync-content-canceled`), a Sync
/// under way (`nwsync-content-syncing`), after (`nwsync-content-synced`),
/// and Clean Up Cache's dry run (`nwsync-content-clean-up`).
#[test]
#[ignore]
fn nwsync_content_window() {
    use mg_core::sha1::sha1;
    mg_testkit::gpu::hold();
    // (Moonglow's cache folder the tests' own, never the user's.)
    assert_eq!(mg_module::build::cache_dir(), Some(own_cache::dir()));
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-nwsync-content");
    let _ = std::fs::remove_dir_all(dir.join("user"));
    let _ = std::fs::remove_dir_all(dir.join("cache"));
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    // (A hak of the builder's, newer than the manifest: used over it.)
    let mut vfx = mg_erf::ErfWriter::new(*b"HAK ");
    let table = b"2DA V2.0\n\n   Label\n0  mine\n".to_vec();
    vfx.add(mg_core::ResRef::from_str("mg_vfx").unwrap(), ResType::TWODA, table).unwrap();
    std::fs::write(user.join("hak/pw_vfx.hak"), vfx.to_bytes().unwrap()).unwrap();
    let data: Vec<Vec<u8>> = (0..61)
        .map(|i| format!("2DA V2.0\n\n   Label\n0  row{i}\n").repeat(400).into_bytes())
        .collect();
    let entries: Vec<_> = data
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let k = mg_resman::ResKey::parse(&format!("mg_t{i}"), ResType::TWODA).unwrap();
            (k, sha1(d), d.len() as u32)
        })
        .collect();
    let manifest = mg_nwsync::manifest::write(&entries);
    let url = "https://nwsync.example.org";
    mg_nwsync::fixtures::write_storage(
        &user.join("nwsync"),
        &[mg_nwsync::fixtures::Registered {
            sha1: sha1(&manifest),
            origin_url: url.into(),
            created_at: 1,
            last_used_at: 1,
            resources: entries.iter().map(|(k, s, _)| (*k, *s)).collect(),
            cached: Some(manifest.clone()),
        }],
        &[vec![(sha1(&data[0]), data[0].clone())]],
    );
    let folder = dir.join("module");
    let _ = std::fs::remove_dir_all(&folder);
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    let haks: Vec<String> = ["pw_parts", "pw_vfx", "pw_2da"].map(String::from).to_vec();
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &haks));
    m.set_info(&info).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(folder.clone())).unwrap();
    std::fs::write(folder.join("moonglow.toml"), format!("[nwsync]\nsource = \"{url}\"\n"))
        .unwrap();
    std::fs::create_dir_all(folder.join(".moonglow")).unwrap();
    let own = format!("[nwsync]\ncache = '{}'\n", dir.join("cache").display());
    std::fs::write(folder.join(".moonglow/user.toml"), own).unwrap();
    // (A data file no manifest needs, two days old: Clean Up's to remove.)
    let cache = mg_nwsync::Cache::new(dir.join("cache"));
    let orphan = vec![7u8; 3 << 20];
    cache.put(&sha1(&orphan), &orphan).unwrap();
    let two_days = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86_400);
    std::fs::File::options()
        .write(true)
        .open(cache.data_path(&sha1(&orphan)))
        .and_then(|f| f.set_modified(two_days))
        .unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    let hex = mg_nwsync::sha1_hex(&sha1(&manifest));
    let served = data.clone();
    app.nwsync_content.fetch = Some(mg_nwsync::fetch::from_fn(move |u: &str| {
        if u.ends_with("/latest") {
            return Ok(Some(hex.clone().into_bytes()));
        }
        std::thread::sleep(std::time::Duration::from_millis(120));
        Ok(served
            .iter()
            .find(|d| u.ends_with(&mg_nwsync::sha1_hex(&sha1(d))))
            .map(|d| mg_erf::compressedbuf::compress(d, *b"NSYC").unwrap()))
    }));
    app.open_module(&folder);
    app.palette_dock = false;
    app.background_jobs = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 640.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Build").click();
    h.run_steps(2);
    h.get_by_label("NWSync Content…").click();
    let deadline = std::time::Duration::from_secs(60);
    // (Until the window's thread is done and its result taken.)
    let wait = |h: &mut Harness<'_, Moonglow>| {
        let started = std::time::Instant::now();
        while h.state().nwsync_content.running() {
            assert!(started.elapsed() < deadline, "the window's thread never ended");
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(2);
    };
    // (Until the window's bar says at least `least` data files are done.)
    let downloaded = |h: &mut Harness<'_, Moonglow>, least: usize| {
        let started = std::time::Instant::now();
        loop {
            h.run_steps(1);
            let done = h
                .query_by(|n| n.label().is_some_and(|l| l.contains(" data files, ")))
                .and_then(|n| n.accesskit_node().label())
                .and_then(|l| l.split(' ').next().and_then(|n| n.parse::<usize>().ok()));
            if done.is_some_and(|n| n >= least) {
                return;
            }
            assert!(started.elapsed() < deadline, "never {least} downloaded: {done:?}");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    wait(&mut h);
    shoot(&mut h, &dir, "nwsync-content");
    h.get_by_label("Sync").click();
    downloaded(&mut h, 8);
    h.get_all_by_label("Cancel").last().unwrap().click();
    wait(&mut h);
    wait(&mut h);
    shoot(&mut h, &dir, "nwsync-content-canceled");
    h.get_by_label("Sync").click();
    downloaded(&mut h, 12);
    shoot(&mut h, &dir, "nwsync-content-syncing");
    wait(&mut h);
    wait(&mut h);
    shoot(&mut h, &dir, "nwsync-content-synced");
    h.get_by_label("Clean Up Cache…").click();
    h.run_steps(1);
    wait(&mut h);
    shoot(&mut h, &dir, "nwsync-content-clean-up");
    eprintln!("{}", dir.join("nwsync-content-synced.png").display());
}

/// Build › Publish to NWSync… (`target/test-output/screens-nwsync/`):
/// the window after publishing (`nwsync-published`), after Remove Unused
/// Data took a file no manifest names (`nwsync-pruned`), and Upload by a
/// stand-in command under way (`nwsync-uploading`) and done
/// (`nwsync-uploaded`).
#[test]
#[ignore]
fn nwsync_publish_and_prune() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let out = mg_testkit::output_dir("screens-nwsync");
    let dir = mg_testkit::scratch_dir("screens-nwsync-work");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    let table = b"2DA V2.0\n\n   Label\n0  synced\n".to_vec();
    w.add(mg_core::ResRef::from_str("mg_synced").unwrap(), ResType::TWODA, table).unwrap();
    // (Enough to take a while, for a picture of it under way: 3000 files
    // of noise.)
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for i in 0..3000 {
        let noise: Vec<u8> = (0..24_000)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed as u8
            })
            .collect();
        let name = mg_core::ResRef::from_str(&format!("mg_noise{i}")).unwrap();
        w.add(name, ResType::TXT, noise).unwrap();
    }
    std::fs::write(user.join("hak/mg_sync.hak"), w.to_bytes().unwrap()).unwrap();
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &["mg_sync".into()]));
    m.set_info(&info).unwrap();
    let path = dir.join("synced.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let repo = dir.join("repo");
    let _ = std::fs::remove_dir_all(&repo);
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = false;
    app.background_jobs = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 640.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Build").click();
    h.run_steps(2);
    h.get_by_label("Publish to NWSync…").click();
    h.run_steps(2);
    h.state_mut().publish.as_mut().unwrap().folder = repo.display().to_string();
    h.run_steps(1);
    h.get_by_label("Publish").click();
    h.run_steps(1);
    std::thread::sleep(std::time::Duration::from_millis(150));
    shoot(&mut h, &out, "nwsync-publishing");
    for _ in 0..1000 {
        h.run_steps(1);
        if h.state().publish.as_ref().is_some_and(|p| p.written.is_some() || p.error.is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        h.state().publish.as_ref().is_some_and(|p| p.written.is_some() || p.error.is_some()),
        "publish timed out"
    );
    shoot(&mut h, &out, "nwsync-published");
    eprintln!("{}", out.join("nwsync-published.png").display());
    if h.query_by_label("Remove Unused Data").is_some() {
        let unused = repo.join("data/sha1/ab/cd").join("ab".repeat(20));
        std::fs::create_dir_all(unused.parent().unwrap()).unwrap();
        std::fs::write(&unused, b"left by a manifest taken away").unwrap();
        let then = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 86_400);
        std::fs::File::options().write(true).open(&unused).unwrap().set_modified(then).unwrap();
        std::fs::write(repo.join("latest"), "0".repeat(40)).unwrap();
        h.get_by_label("Remove Unused Data").click();
        h.run_steps(4);
        shoot(&mut h, &out, "nwsync-pruned");
        eprintln!("{}", out.join("nwsync-pruned.png").display());
    }
    // Where the window has it: Upload, by a stand-in command (it says
    // which part it sends, and sends nothing anywhere), under way in the
    // job's window (`nwsync-uploading`) and done (`nwsync-uploaded`).
    if cfg!(unix) && h.query_by_label("Upload").is_some() {
        // (Remove Unused Data done first.)
        for _ in 0..500 {
            h.run_steps(1);
            if !h.state().busy() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!h.state().busy(), "prune timed out");
        let p = h.state().publish.as_ref().unwrap();
        let sha1 = std::fs::read_dir(repo.join("manifests"))
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .find(|n| n.len() == 40)
            .unwrap();
        assert!(p.error.is_none());
        std::fs::write(repo.join("latest"), sha1).unwrap();
        h.state_mut().settings.nwsync_upload =
            Some("echo sending {part}; sleep 0.6; echo sent {part}".into());
        h.run_steps(2);
        h.get_by_label("Upload").click();
        h.run_steps(2);
        assert!(h.state().busy(), "uploading");
        for _ in 0..300 {
            h.run_steps(1);
            let o = h.state().log.entries.iter().any(|e| e.1.contains("sent manifests"));
            if o {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            h.state().log.entries.iter().any(|e| e.1.contains("sent manifests")),
            "upload start timed out"
        );
        h.run_steps(10);
        shoot(&mut h, &out, "nwsync-uploading");
        eprintln!("{}", out.join("nwsync-uploading.png").display());
        for _ in 0..500 {
            h.run_steps(1);
            if !h.state().busy() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!h.state().busy(), "upload finish timed out");
        h.run_steps(10);
        shoot(&mut h, &out, "nwsync-uploaded");
        eprintln!("{}", out.join("nwsync-uploaded.png").display());
    }
}

/// Edit › Undo opened from a hak's editor (`target/test-output/screens-undo/`,
/// `edit-menu-over-a-hak`): the hak's own step ("Undo Add files") takes
/// precedence over the module's step.
#[test]
#[ignore]
fn side_editor_undo_in_the_edit_menu() {
    mg_testkit::gpu::hold();
    let out = mg_testkit::output_dir("screens-undo");
    let dir = mg_testkit::scratch_dir("screens-undo-work");
    let file = dir.join("mg_one.2da");
    std::fs::write(&file, "2DA V2.0\n\n   Label\n0  one\n").unwrap();
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let path = dir.join("undo.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let key = ResKey::parse("mystore", ResType::TWODA).unwrap();
    let table = b"2DA V2.0\n\n   Label\n0  Bread\n".to_vec();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A table",
        vec![mg_edit::Edit::SetResource { key, data: Some(table) }],
    )));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run_steps(2);
    h.state_mut().haks[0].hak.add_files(std::slice::from_ref(&file));
    h.run_steps(2);
    h.hover_at(h.get_by_label("Add Files…").rect().center());
    h.run_steps(2);
    top_menu(&h, "Edit").click();
    shoot(&mut h, &out, "edit-menu-over-a-hak");
    eprintln!("{}", out.join("edit-menu-over-a-hak.png").display());
}

/// Closing a hak with a file added (a builder's report against 4.0: the
/// editor would not close), into `target/test-output/hak-closing/` as
/// `<HAK_SHOTS>-*.png` (`before`, `after`; `shot` unset), each with a
/// crop of its question: (a) no module, a hak opened from its file, a
/// file added, the window's X; (b) the same hak with the added file gone
/// from disk, its tab closed (`Action::CloseTabs`, which the tab's × runs
/// too) and Save answered.
#[test]
#[ignore]
fn hak_closing_questions() {
    mg_testkit::gpu::hold();
    let prefix = std::env::var("HAK_SHOTS").ok().filter(|s| !s.is_empty());
    let prefix = prefix.as_deref().unwrap_or("shot");
    let out = mg_testkit::output_dir("hak-closing");
    let dir = mg_testkit::scratch_dir("screens-hak-closing");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let a = src.join("mg_a.2da");
    std::fs::write(&a, "2DA V2.0\n\n   Label\n0  a\n").unwrap();
    let mut hak = mg_module::hak_edit::Hak::new();
    hak.add_files(std::slice::from_ref(&a));
    let hak_path = dir.join("mine.hak");
    hak.save(Some(&hak_path)).unwrap();
    let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        themed(h);
        h.run_steps(3);
        let out_dir = picture_dir(&out);
        let image = h.render().expect("render");
        image.save(out_dir.join(format!("{prefix}-{name}.png"))).unwrap();
        // The question, cropped for a phone.
        let label = h.query_all_by_label_contains("Save changes to").next().map(|n| n.rect());
        if let Some(r) = label {
            let r = egui::Rect::from_min_max(
                r.min - egui::vec2(40.0, 70.0),
                egui::pos2(r.max.x.max(r.min.x + 460.0) + 40.0, r.max.y + 150.0),
            )
            .intersect(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(image.width() as f32, image.height() as f32),
            ));
            let (x, y, w, hh) =
                (r.min.x as u32, r.min.y as u32, r.width() as u32, r.height() as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
            crop.save(out_dir.join(format!("{prefix}-{name}-question.png"))).unwrap();
        }
        eprintln!("{}", out_dir.join(format!("{prefix}-{name}.png")).display());
    };
    let open = |added: &std::path::Path| {
        let dialogs =
            NoDialogs { open_many: vec![vec![added.to_path_buf()]], ..Default::default() };
        let mut app = Moonglow::new(None, Box::new(dialogs));
        app.settings.no_last_area = true;
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 700.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        let id = mg_ui::hak_view::open_at(h.state_mut(), &hak_path).unwrap();
        h.run_steps(2);
        // (Add Files…, as the builder did.)
        h.get_by_label("Add Files…").click();
        h.run_steps(3);
        assert!(h.state().haks.iter().any(|d| d.id == id && d.hak.is_dirty()));
        (h, id)
    };
    // (a) The window's X.
    let added = src.join("mg_new.2da");
    std::fs::write(&added, "2DA V2.0\n\n   Label\n0  added\n").unwrap();
    let (mut h, _) = open(&added);
    h.state_mut().actions.push(mg_ui::Action::CloseWindow);
    h.run_steps(3);
    shot(&mut h, "window-x");
    drop(h);
    // (b) The added file gone, the tab closed, Save answered.
    let (mut h, id) = open(&added);
    std::fs::remove_file(&added).unwrap();
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::Hak(id)]));
    h.run_steps(3);
    if let Some(save) = h.query_all_by_label("Save").last() {
        save.click();
    }
    h.run_steps(4);
    shot(&mut h, "file-gone-save");
}

/// Add hak… over a long hak folder (`target/test-output/screens-add-hak/`):
/// opened by a click, its Filter field above the rows; then narrowed by
/// letters typed; then with nothing found.
#[test]
#[ignore]
fn add_hak_filtered() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-add-hak");
    let user = dir.join("haks-user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut names: Vec<String> = (1..=40).map(|n| format!("cep2_custom_{n:02}")).collect();
    names.extend(["tdod_tiles", "tdod_top", "tdod_creatures_and_monsters"].map(String::from));
    for name in &names {
        let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), empty).unwrap();
    }
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let path = dir.join("add-hak.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Custom Content").click();
    h.run_steps(3);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Add hak…"))
        .map(|n| n.rect().center())
        .expect("Add hak…");
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    shoot(&mut h, &dir, "opened");
    h.event(egui::Event::Text("tdod".into()));
    h.run_steps(3);
    shoot(&mut h, &dir, "narrowed");
    h.event(egui::Event::Text(" xyz".into()));
    h.run_steps(3);
    shoot(&mut h, &dir, "nothing-found");
    eprintln!("{}", dir.display());
}

/// The widgets of the deferred sprint's first fix package, each where a
/// builder meets it (`target/test-output/screens-widgets/`): Add hak…
/// opened by the keys, its cursor on the second hak; the Command
/// Palette and Open Script with a name typed (the search fields' Clear buttons);
/// Resize Area's and Adjust Location's numbers with their arrows.
#[test]
#[ignore]
fn widgets_keys_searches_and_arrows() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-widgets");
    let user = dir.join("haks-user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    for name in ["bloodwar", "bmmountainsv102", "cb_tile_atemple"] {
        let empty = mg_erf::ErfWriter::new(*b"HAK ").to_bytes().unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), empty).unwrap();
    }
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    let mut item = ifo::MOD_HAK_LIST.new_item();
    item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("ghcastlehd"));
    info.root.set(ifo::MOD_HAK_LIST.label, mg_gff::Value::List(vec![item]));
    m.set_info(&info).unwrap();
    let script = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(script, b"void main()\n{\n}\n".to_vec());
    for n in ["at_door", "at_gate", "at_inn", "inc_loot", "on_death"] {
        m.set(ResKey::parse(n, ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    }
    let path = dir.join("widgets.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Custom Content").click();
    h.run_steps(3);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Add hak…"))
        .map(|n| n.rect().center())
        .expect("Add hak…");
    h.hover_at(at);
    for _ in 0..2 {
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    }
    h.hover_at(egui::pos2(5.0, 690.0));
    for _ in 0..2 {
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
    }
    shoot(&mut h, &dir, "add-hak-by-the-keys");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::P);
    h.run_steps(3);
    h.event(egui::Event::Text("module".into()));
    h.run_steps(3);
    shoot(&mut h, &dir, "command-palette-typed");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(script)));
    h.run_steps(3);
    h.get_by_label("Open…").click();
    h.run_steps(3);
    h.state_mut().script_tools.open_script.as_mut().unwrap().filter = "at_".into();
    h.run_steps(3);
    shoot(&mut h, &dir, "open-script-typed");
    h.state_mut().script_tools.open_script = None;
    h.run_steps(2);

    let area = mg_core::ResRef::from_str("area001").unwrap();
    h.state_mut().resize_area =
        Some(mg_ui::area_reshape::ResizeDraft { area, rows: 8, columns: 12, edges: 0 });
    h.run_steps(3);
    shoot(&mut h, &dir, "resize-area-arrows");
    h.state_mut().resize_area = None;
    h.state_mut().adjust = Some(mg_ui::area_tools::AdjustLocation {
        area,
        objects: vec![(mg_area::ObjectKind::Placeable, 0)],
        position: glam::Vec3::new(12.5, 31.25, 0.5),
        bearing: 90.0,
        changed: [false; 4],
        visual: mg_area::VisualTransform::default(),
        visual_changed: mg_ui::area_tools::VisualChanged::default(),
        speed: 1.0,
        speed_changed: false,
        kept: Vec::new(),
        shaped: true,
        fixed: 0,
        fixed_shaped: 0,
        uneven: 0,
        start: false,
    });
    h.run_steps(3);
    shoot(&mut h, &dir, "adjust-location-arrows");
}

/// The 2DA editor on a copy of the game's feat.2da kept as a file: a
/// cell that names a feat that is not there, selected; and Take Rows,
/// with the game's copy to take from.
#[test]
#[ignore]
fn table_editor() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-table");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    // The game's table with a feat changed, one wrong, and its last rows
    // not there.
    let mut t = (*game.table("feat").unwrap()).clone();
    let (prereq, label) = (t.column("PREREQFEAT1").unwrap(), t.column("LABEL").unwrap());
    t.rows.truncate(t.len() - 25);
    t.set(3, prereq, Some("4000".into())).unwrap();
    t.set(5, label, Some("MyOwnDodge".into())).unwrap();
    let file = dir.join("feat.2da");
    std::fs::write(&file, t.to_bytes(mg_core::Codepage::default()).unwrap()).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    // (The log closed: its lines showed at the window's left and right,
    // as in `described_table`.)
    app.settings.hide_log = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    h.run_steps(6);
    {
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.go_to(3, prereq);
    }
    h.run_steps(6);
    shoot(&mut h, &dir, "table-editor");
    // Typing in a cell.
    {
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.go_to(5, label);
        doc.typing = Some("MyOwnDodge".into());
    }
    h.run_steps(4);
    shoot(&mut h, &dir, "table-editor-typing");
    {
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.typing = None;
        doc.taking = Some(Default::default());
    }
    h.run_steps(6);
    apart(&h, "New").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "table-editor-take-rows");
    // Several cells selected, and a column's menu.
    {
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.taking = None;
        doc.go_to(2, 0);
        doc.select_to((7, 2));
    }
    h.run_steps(4);
    let name = h.get_by_label("DESCRIPTION").rect().center();
    h.hover_at(name);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: name,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    shoot(&mut h, &dir, "table-editor-selection");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    // The window's close button, with nothing unsaved.
    h.state_mut().actions.push(mg_ui::Action::CloseWindow);
    h.run_steps(3);
    shoot(&mut h, &dir, "close-question");
    h.state_mut().closing = false;
    // Where a row is named, and a row of another table to choose from.
    {
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.go_to(3, prereq);
    }
    h.run_steps(4);
    h.get_by_label("Find References to Row 3").click();
    // (Until the search through the game's tables has found them all.)
    settle(&mut h);
    h.run_steps(4);
    shoot(&mut h, &dir, "table-editor-references");
    // The resource browser's Edit… on a table of the game's.
    let key = ResKey::parse("skills", ResType::TWODA).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
    h.run_steps(5);
    h.get_by_label("Edit…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "table-editor-edit-menu");
}

/// The 2DA editor's current row banded and two rows bookmarked, the
/// Outliner listing them over the columns (no module open: the Outliner
/// alone in the Left Dock); with a range chosen, the band on the row of
/// the cell with the keys; and rows past 20,000, a mark beside a number of
/// five digits. At 1 and 2 pixels a point, dark and light.
#[test]
#[ignore]
fn table_bookmarks() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-table-bookmarks");
    let file = dir.join("weapons.2da");
    let names = ["Dagger", "Shortsword", "Longsword", "Mace", "Spear", "Halberd", "Sling"];
    let mut text = String::from("2DA V2.0\n\n   Label  Cost  Weight  Damage  Range\n");
    for r in 0..20_012 {
        let name = names[r % names.len()];
        text +=
            &format!("{r}  {name}{r}  {}  {}  d{}  ****\n", 2 + r % 40, 1 + r % 9, 4 + 2 * (r % 4));
    }
    std::fs::write(&file, text).unwrap();
    for (scale, size) in [(1.0, (1280.0, 720.0)), (2.0, (1000.0, 600.0))] {
        for light in [false, true] {
            let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
            app.settings.hide_log = true;
            // (Docked: the Outliner in the Left Dock beside the grid.)
            app.settings.open_editors = mg_ui::OpenEditors::Tabs;
            let mut h = Harness::builder()
                .with_size(egui::vec2(size.0, size.1))
                .with_pixels_per_point(scale)
                .wgpu()
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            h.run_steps(3);
            let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
            h.run_steps(4);
            // (The Outliner, folded to its strip in a window under 1500.)
            unfold_left_dock(&mut h);
            h.run_steps(2);
            let at = format!("@{scale}x{}", if light { "-light" } else { "" });
            {
                let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
                doc.toggle_bookmark(5);
                doc.toggle_bookmark(14);
                doc.go_to(12, 1);
            }
            mg_ui::table_view::take_keys(&h.ctx, id);
            h.run_steps(6);
            shoot_in(&mut h, &dir, &format!("table-bookmarks{at}"), light);
            // A range from row 9 to row 12, the keys on 12.
            {
                let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
                doc.go_to(9, 1);
                doc.select_to((12, 3));
            }
            h.run_steps(4);
            shoot_in(&mut h, &dir, &format!("table-bookmarks-range{at}"), light);
            // Past row 20,000: a bookmark beside a five-digit number.
            {
                let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
                doc.toggle_bookmark(20_004);
                doc.toggle_bookmark(20_008);
                doc.go_to(20_006, 2);
            }
            h.run_steps(6);
            shoot_in(&mut h, &dir, &format!("table-bookmarks-wide{at}"), light);
        }
    }
}

/// Take Rows with a row both copies changed (the override's feat.2da over
/// the game's), its cells being chosen; and a talk-table string's cell,
/// its strings found by a part of their text.
#[test]
#[ignore]
fn table_take_cells_and_strings() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-table-cells");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    let install = GameInstall::new(&root, Some(user.clone()), "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let base = (*game.table("feat").unwrap()).clone();
    let set = |t: &mut mg_2da::TwoDa, c: &str, v: &str| {
        let c = t.column(c).unwrap();
        t.set(3, c, Some(v.into())).unwrap();
    };
    let cp = mg_core::Codepage::default();
    let mut theirs = base.clone();
    set(&mut theirs, "LABEL", "Theirs");
    set(&mut theirs, "MINDEX", "15");
    std::fs::write(user.join("override/feat.2da"), theirs.to_bytes(cp).unwrap()).unwrap();
    let mut ours = base.clone();
    set(&mut ours, "LABEL", "Ours");
    set(&mut ours, "MINSTR", "13");
    let file = dir.join("feat.2da");
    std::fs::write(&file, ours.to_bytes(cp).unwrap()).unwrap();
    let app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    h.run_steps(6);
    h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().taking = Some(Default::default());
    h.run_steps(6);
    h.get_by_label("Cells…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "table-take-cells");
    {
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.taking = None;
        let name = doc.edit.table().column("FEAT").unwrap();
        doc.go_to(3, name);
    }
    h.run_steps(4);
    h.get_by_label("Choose String…").click();
    h.run_steps(3);
    let field = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .rfind(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .rect()
        .center();
    h.hover_at(field);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: field,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(2);
    h.event(egui::Event::Text("dodge".into()));
    h.run_steps(4);
    shoot(&mut h, &dir, "table-choose-string");
}

/// The game's nwscript.nss and a compiled model read in the resource
/// browser (not editable), drawn by their lines in sight: as they open,
/// and scrolled down and to the right.
#[test]
#[ignore]
fn read_only_script_and_text() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-read-only-text");
    let install = GameInstall::new(&root, None, "en");
    let app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    for (name, t) in [("nwscript", ResType::NSS), ("plc_a01", ResType::MDL)] {
        let key = ResKey::parse(name, t).unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
        h.run_steps(5);
        shoot(&mut h, &dir, &format!("{name}-read-only"));
        let pane = h
            .state()
            .dock
            .iter_leaves()
            .find(|(_, l)| l.tabs.contains(&mg_ui::Tab::Resource(key)))
            .map(|(_, l)| l.viewport)
            .unwrap();
        h.hover_at(pane.center());
        h.run_steps(2);
        for delta in [egui::vec2(0.0, -4_000.0), egui::vec2(-300.0, 0.0)] {
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(20);
        }
        shoot(&mut h, &dir, &format!("{name}-read-only-scrolled"));
    }
}

/// The game's spells.2da read in the resource browser (not editable): its
/// scroll bars, as it opens and scrolled down and to the right; and the
/// 2DA editor on a copy of appearance.2da, a column widened by dragging
/// the edge of its name.
#[test]
#[ignore]
fn table_read_only_and_column_widths() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-table-widths");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let file = dir.join("appearance.2da");
    let t = game.table("appearance").unwrap();
    std::fs::write(&file, t.to_bytes(mg_core::Codepage::default()).unwrap()).unwrap();
    let app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let key = ResKey::parse("spells", ResType::TWODA).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
    h.run_steps(5);
    shoot(&mut h, &dir, "2da-read-only");
    // A cell selected and the arrows (the editor's grid, read-only), and
    // Find narrowing the rows.
    h.get_by_label("Acid_Fog").click();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowDown);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    shoot(&mut h, &dir, "2da-read-only-selected");
    let field = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap();
    let field = field.rect().center();
    h.hover_at(field);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: field,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(2);
    h.event(egui::Event::Text("fire".into()));
    h.run_steps(4);
    shoot(&mut h, &dir, "2da-read-only-found");
    // (Escape clears what is typed, and again leaves the field.)
    for _ in 0..2 {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
    // The wheel over the rows: down, and sideways.
    let at = h.get_by_label("Acid_Fog").rect().center();
    h.hover_at(at);
    for delta in [egui::vec2(0.0, -2000.0), egui::vec2(-1500.0, 0.0)] {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(60);
    }
    shoot(&mut h, &dir, "2da-read-only-scrolled");
    let tab = h.state().dock.find_tab(&mg_ui::Tab::Resource(key)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    h.run_steps(6);
    h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().go_to(4, 1);
    h.run_steps(4);
    shoot(&mut h, &dir, "table-editor-widths");
    // The edge at the right of STRING_REF's name dragged 120 points on.
    let edge = h.get_by_label("Width of STRING_REF").rect().center();
    h.hover_at(edge);
    h.run_steps(2);
    h.drag_at(edge);
    h.run_steps(1);
    for step in 1..=6 {
        h.hover_at(edge + egui::vec2(20.0 * step as f32, 0.0));
        h.run_steps(1);
    }
    h.drop_at(edge + egui::vec2(120.0, 0.0));
    h.run_steps(4);
    shoot(&mut h, &dir, "table-editor-widened");
    // A double click on the edge of NAME's: as wide as its widest cell,
    // the pointer still over the edge.
    let edge = h.get_by_label("Width of NAME").rect().center();
    h.hover_at(edge);
    h.run_steps(2);
    // (Two clicks, a frame each.)
    for pressed in [true, false, true, false] {
        h.event(egui::Event::PointerButton {
            pos: edge,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
    h.run_steps(3);
    h.hover_at(h.get_by_label("Width of NAME").rect().center());
    h.run_steps(2);
    shoot(&mut h, &dir, "table-editor-fitted");
    // The same table read in the resource browser: as wide as made here.
    let key = ResKey::parse("appearance", ResType::TWODA).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
    h.run_steps(5);
    shoot(&mut h, &dir, "2da-read-only-widths");
}

/// A table with a description beside it: values by name, a cell that is
/// none of its list, and a flags cell chosen, its flags the Cell panel's
/// rows since M4's U16 (the flags are the game's own `DAMAGE_TYPE_`
/// constants, read from `nwscript`; they were a list opened over the
/// grid's last rows).
#[test]
#[ignore]
fn described_table() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-described");
    let install = GameInstall::new(&root, None, "en");
    // (A project of its own: what the description names is looked for
    // here, not through this repository.)
    std::fs::write(dir.join("nasher.cfg"), "").unwrap();
    let file = dir.join("my_ai_spells.2da");
    std::fs::write(
        &file,
        "2DA V2.0\r\n\r\n  Label Level DamageType AOEShape Duration ClassRequired Cures\r\n\
         0 Acid_Fog 6 0x0010 0 2 **** ****\r\n1 Aid 12 **** **** 9 **** ****\r\n\
         2 Animate_Dead 3 **** **** 4 2 ****\r\n3 Barkskin 2 **** **** #N/A 99 ****\r\n\
         4 Bestow_Curse 3 **** **** 5 **** ****\r\n5 Blade_Barrier 6 0x0006 1 2 **** ****\r\n\
         6 Bless 1 **** **** 3 **** ****\r\n7 Bless_Weapon 1 **** **** 4 **** ****\r\n\
         8 Blindness_and_Deafness 2 **** **** 4 **** ****\r\n\
         9 Bulls_Strength 2 **** **** 4 **** ****\r\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("my_ai_spells.2da.toml"),
        "rows = \"spells\"\n\n[columns.Level]\nkind = \"int\"\nmin = -1\nmax = 10\n\n\
         [columns.DamageType]\nkind = \"flags\"\nconstants = \"nwscript\"\nprefix = \
         \"DAMAGE_TYPE_\"\n\n[columns.AOEShape]\nkind = \"list\"\nvalues = { Sphere = 0, \
         Wall = 1, Cone = 3 }\n\n[columns.Duration]\nkind = \"list\"\nvalues = { Instant = 1, \
         Short = 2, Medium = 3, Long = 4, Permanent = 5 }\n\n[columns.ClassRequired]\nkind = \
         \"row\"\ntable = \"classes\"\n",
    )
    .unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    // (The log closed: its first line, cut by the table's window, showed
    // at the window's left.)
    app.settings.hide_log = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    described(&mut h);
    h.run_steps(6);
    h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().go_to(5, 2);
    h.run_steps(4);
    // (Its flags' rows, two ticked.)
    let ticked = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::CheckBox
            && n.toggled() == Some(egui::accesskit::Toggled::True)
    };
    assert_eq!(h.query_all(egui_kittest::kittest::by().predicate(ticked)).count(), 2, "2 flags");
    shoot(&mut h, &dir, "described-table");
}

/// A 2DA cell that names a row of spells.2da, far down: its list opened,
/// at that row, with a Filter field above.
#[test]
#[ignore]
fn table_row_list_opened() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-table-row");
    let install = GameInstall::new(&root, None, "en");
    std::fs::write(dir.join("nasher.cfg"), "").unwrap();
    let file = dir.join("my_scrolls.2da");
    std::fs::write(&file, "2DA V2.0\r\n\r\n  Label Spell\r\n0 Scroll_A 300\r\n1 Scroll_B 2\r\n")
        .unwrap();
    std::fs::write(
        dir.join("my_scrolls.2da.toml"),
        "[columns.Spell]\nkind = \"row\"\ntable = \"spells\"\n",
    )
    .unwrap();
    let app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    described(&mut h);
    h.run_steps(6);
    h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().go_to(0, 1);
    h.run_steps(4);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("300")))
        .map(|n| n.rect().center())
        .expect("the rows' list");
    // (The pointer comes to the box before it clicks.)
    h.hover_at(at);
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(4);
    shoot(&mut h, &dir, "table-row-list-opened");
}

/// The conversation editor's Text Appears When page, with a script that
/// has parameters.
#[test]
#[ignore]
fn dialog_script_parameters() {
    use mg_module::dialog::{Parent, add_node, new_dialog, params_value};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-dialog-params");
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "What do you want made?");
    {
        let link = &mut g.root.list_mut("StartingList").unwrap()[0];
        link.set("Active", mg_gff::Value::resref("cond_weapmod".parse().unwrap()));
        let pairs = [
            ("tag".to_string(), "weficort".to_string()),
            ("apariencia".to_string(), "05".to_string()),
        ];
        link.set("ConditionParams", params_value(&pairs));
    }
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("smith", ResType::DLG).unwrap();
    m.set_gff(key, &g).unwrap();
    m.set(
        ResKey::parse("cond_weapmod", ResType::NSS).unwrap(),
        b"// TRUE where the weapon is the one named\nint StartingConditional()\n{\n    return TRUE;\n}\n".to_vec(),
    );
    let path = dir.join("d.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(key)));
    h.run_steps(4);
    h.get_by_label_contains("What do you want made?").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "dialog-script-parameters");
    // (And at a larger size of its own: Options › Conversation Editor.)
    h.state_mut().settings.dialog_font_size = Some(20);
    shoot(&mut h, &dir, "dialog-font-20");
    // (Its right-click menu, at that size too.)
    let at = h.get_by_label_contains("What do you want made?").rect().center();
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    shoot(&mut h, &dir, "dialog-font-20-menu");
}

/// Parameter sets beside a conversation script's parameters: Text
/// Appears When… with the Add Set menu open (a builder's skill check
/// saved, one that isn't a set), the tip of what a set holds, Save Set…'s
/// name typed in place, and the Parameter Sets window. (Since M4's U14
/// the line's sections are the Right Dock's Data, Text Appears When…
/// first: its Add Set and its `…` menu of the sets' other commands are
/// the first of their names.)
#[test]
#[ignore]
fn dialog_parameter_sets() {
    use mg_module::dialog::{Parent, add_node, new_dialog, params_value};
    use mg_ui::param_sets::{ParamSet, save};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-dialog-param-sets");
    let sets = scratch.join("parameter-sets");
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
    };
    let check = pairs(&[("CHECK", "12"), ("DC", "1"), ("FEEDBACK", "1"), ("SHOW_DC", "1")]);
    let skill = mg_core::ResRef::from_str("ttc_c_skillcheck").unwrap();
    save(&sets, "Skill check", &ParamSet { script: Some(skill), parameters: check.clone() })
        .unwrap();
    let gold = pairs(&[("GOLD", "50")]);
    save(&sets, "Gold", &ParamSet { script: None, parameters: gold }).unwrap();
    std::fs::write(
        sets.join("Hand made.params.json"),
        "{ \"parameters\": [ { \"name\": \"DC\" } ] }",
    )
    .unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "You look strong. Lift this.");
    {
        let link = &mut g.root.list_mut("StartingList").unwrap()[0];
        link.set("Active", mg_gff::Value::resref(skill));
        link.set("ConditionParams", params_value(&check));
    }
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("strong", ResType::DLG).unwrap();
    m.set_gff(key, &g).unwrap();
    let path = scratch.join("d.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.param_set_dir = Some(sets.clone());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(key)));
    h.run_steps(4);
    h.get_by_label_contains("You look strong.").click();
    h.run_steps(4);
    // The row: Add Parameter, Add Set and the `…` menu (Save Set…, Copy
    // Set, Paste Set and Save to File…), open, Paste Set's tip shown; and
    // in a narrow window.
    let commands = mg_ui::dialog_view::SET_COMMANDS;
    h.get_all_by_label(commands).next().unwrap().click();
    h.run_steps(3);
    h.get_by_label("Paste Set").hover();
    h.run_steps(3);
    shoot(&mut h, &dir, "dialog-parameter-sets-row");
    h.key_press(egui::Key::Escape);
    h.set_size(egui::vec2(900.0, 800.0));
    h.hover_at(egui::pos2(10.0, 790.0));
    h.run_steps(4);
    shoot(&mut h, &dir, "dialog-parameter-sets-row-narrow");
    h.set_size(egui::vec2(1280.0, 800.0));
    h.run_steps(4);
    h.get_all_by_label("Add Set").next().unwrap().click();
    shoot(&mut h, &dir, "dialog-parameter-sets-menu");
    h.get_by_label("Skill check").hover();
    h.run_steps(3);
    shoot(&mut h, &dir, "dialog-parameter-sets-tip");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.get_all_by_label(commands).next().unwrap().click();
    h.run_steps(3);
    h.get_by_label("Save Set…").click();
    h.run_steps(3);
    // (The name's field, beside its label.)
    let y = h.get_by_label("Set name").rect().center().y;
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| (n.rect().center().y - y).abs() < 8.0)
        .unwrap()
        .type_text("Strength check");
    shoot(&mut h, &dir, "dialog-parameter-sets-save");
    // (The name's Cancel, in its row: the editor has one too.)
    let row = h.get_by_label("Set name").rect().center().y;
    // (In its row, or under it where the narrow panel wraps it.)
    let cancel =
        h.get_all_by_label("Cancel").find(|n| (-4.0..40.0).contains(&(n.rect().center().y - row)));
    cancel.expect("the name's Cancel").click();
    h.run_steps(3);
    h.get_all_by_label("Add Set").next().unwrap().click();
    h.run_steps(3);
    h.get_by_label("Manage Sets…").click();
    shoot(&mut h, &dir, "dialog-parameter-sets-window");
}

/// A talk-table line whose text has CRLF line ends (Jasperre's report),
/// with End pressed on its first line and an X typed. With the `\r` in the
/// field, End went past it and the X came after it, a space's width from
/// the line ("First line X", the line end now `\rX\n`); the text it
/// set is written beside the picture.
#[test]
#[ignore]
fn talk_table_crlf_line() {
    use egui_kittest::kittest::Queryable;
    use mg_module::talk::{Line, Table};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let app = Moonglow::new(None, Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    let mut table = Table::create("crlf", &dir, mg_core::Language::ENGLISH, false);
    for text in ["First line\r\nSecond line\r\nThird line", "Another"] {
        let line =
            Line { text: text.into(), feminine: None, sound: String::new(), sound_length: 0.0 };
        table.add_line(&line).unwrap();
    }
    h.state_mut().talk = Some(table);
    h.state_mut().talk_view.outside = true;
    h.state_mut().talk_view.selected = Some(0);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::TalkTable));
    h.run_steps(8);
    let field = h
        .get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("First line")))
        .expect("the line's text");
    field.click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::Home);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("X".into()));
    h.run_steps(2);
    shoot(&mut h, &dir, "talk-table-crlf");
    let text = &h.state().talk.as_ref().unwrap().line(0).text;
    std::fs::write(dir.join("talk-table-crlf.txt"), format!("{text:?}\n")).unwrap();
}

/// The Talk Table editor on a line with a long text: plain, and with a
/// feminine table (its two text columns, String's two boxes).
#[test]
#[ignore]
fn talk_table_editor() {
    use mg_module::talk::{Line, Table};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    for feminine in [false, true] {
        let app = Moonglow::new(None, Box::new(NoDialogs::default()));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 760.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        let name = if feminine { "long_f" } else { "long" };
        let mut table = Table::create(name, &dir, mg_core::Language::ENGLISH, feminine);
        let long: Vec<String> = (1..=50).map(|n| format!("Line {n} of a long text.")).collect();
        for row in 0..60 {
            let text = if row == 27 { long.join("\n") } else { format!("Text {row}") };
            let line = Line {
                feminine: feminine.then(|| text.clone()),
                text,
                sound: String::new(),
                sound_length: 0.0,
            };
            table.add_line(&line).unwrap();
        }
        h.state_mut().talk = Some(table);
        h.state_mut().talk_view.outside = true;
        h.state_mut().talk_view.go_to_line(27);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::TalkTable));
        // (The list's height settles over a few frames.)
        h.run_steps(8);
        shoot(&mut h, &dir, &format!("talk-table-{name}"));
        // The pointer over a line: the whole row shows it.
        h.hover_at(egui::pos2(520.0, 472.0));
        shoot(&mut h, &dir, &format!("talk-table-{name}-hover"));
        // (Its line's text in the String panel since M4's U17: the
        // splitter's picture is gone with it.)
        narrow(&mut h, &mg_ui::Tab::TalkTable);
        shoot(&mut h, &dir, &format!("talk-table-{name}-narrow"));
    }
}

/// The talk table editor's New Talk Table in a nasher project: the table
/// is made in the project, with a target of its own.
#[test]
#[ignore]
fn talk_table_new_in_a_project() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-talk-new-project");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let project = dir.join("project");
    m.save_as(&mg_module::ModuleLocation::Project {
        root: project.clone(),
        target: "default".into(),
    })
    .unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&project);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::TalkTable));
    h.run_steps(3);
    h.state_mut().talk_view.new_name = "mg_new".into();
    shoot(&mut h, &dir, "talk-new-in-project");
    eprintln!("{}", dir.join("talk-new-in-project.png").display());
}

/// The welcome page's Recent modules: a `.mod`, the module folder beside
/// it and a nasher project (GitHub issue 30: the folder showed as its
/// name alone).
#[test]
#[ignore]
fn welcome_recent_modules() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-welcome");
    let modules = dir.join("modules");
    std::fs::create_dir_all(modules.join("castle")).unwrap();
    std::fs::write(modules.join("castle.mod"), b"").unwrap();
    std::fs::create_dir_all(dir.join("projects/castle-project")).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.recent = vec![
        modules.join("castle"),
        modules.join("castle.mod"),
        dir.join("projects/castle-project"),
    ];
    // (Times from now, so the picture reads the same on every run; the
    // last has none, as a module from older settings.)
    let now = mg_core::time::unix_now();
    for (path, ago) in app.settings.recent.clone().iter().zip([300, 7300]) {
        app.settings.recent_opened.insert(path.clone(), now - ago);
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    shoot(&mut h, &dir, "welcome-recent");
    eprintln!("{}", dir.join("welcome-recent.png").display());
}

/// Remove from List: a Welcome row's menu, and File › Recent Modules'
/// last row, its submenu open (GitHub issue 56).
#[test]
#[ignore]
fn recent_modules_remove() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-recent-remove");
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    for name in ["tdm/", "Keep.mod", "castle.mod"] {
        app.settings.remember(&std::path::Path::new("/srv/nwn/modules").join(name));
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    h.get_by_label_contains("Keep.mod in ").click_secondary();
    h.run_steps(5);
    shoot(&mut h, &dir, "recent-remove-welcome");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    for name in ["File", "Recent Modules", "Remove from List"] {
        // (The menu's entry before the page's heading of its name. Where the
        // entry is not there, the menu as it is.)
        if let Some(n) = h.query_all_by_label(name).next() {
            n.click();
        }
        h.run_steps(5);
    }
    shoot(&mut h, &dir, "recent-remove-menu");
    eprintln!("{}", dir.display());
}

/// Export's question about an archive that is there: Append and
/// Overwrite, each said, and Always do this (Carcerian's ask, 2026-11-06).
#[test]
#[ignore]
fn export_to_an_archive_there() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-export-there");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let script = ResKey::parse("hello", mg_core::ResType::NSS).unwrap();
    m.set(script, b"void main() {}\n".to_vec());
    let path = dir.join("sample.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let erf = dir.join("amb_boardwalk.erf");
    std::fs::write(&erf, mg_erf::ErfWriter::new(*b"ERF ").to_bytes().unwrap()).unwrap();
    let dialogs = NoDialogs { save: vec![erf], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.state_mut().actions.push(mg_ui::Action::ExportDialog(vec![script]));
    h.run();
    h.get_by_label("Export 1…").click();
    h.run();
    assert!(h.state().export_ask.is_some());
    shoot(&mut h, &dir, "export-there");
    eprintln!("{}", dir.join("export-there.png").display());
}

/// Every page of the Options window whole (a window tall enough not to
/// scroll), to look at how each is laid out in its sections.
#[test]
#[ignore]
fn options_pages_whole() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-options-whole");
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.options = Some(mg_ui::OptionsDraft::from_settings(&app.settings));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    use mg_ui::OptionsPage as P;
    // Each page from its top, then scrolled to its later headings.
    for (page, name, later) in [
        (P::Folders, "folders", &["Sending Files"][..]),
        (P::Area, "area", &["Editing"][..]),
        (
            P::General,
            "general",
            &["Windows and Tabs", "Questions", "Warnings", "Troubleshooting"][..],
        ),
        (P::ScriptEditor, "script-editor", &["External Editor", "Font and Colors"][..]),
        (P::ConversationEditor, "conversation-editor", &["Links"][..]),
    ] {
        h.state_mut().options.as_mut().unwrap().page = page;
        h.run();
        shoot(&mut h, &dir, name);
        for heading in later {
            // (The page's heading, not the Welcome page's chapter link.)
            let link = egui::accesskit::Role::Link;
            h.get_all_by_label(heading)
                .find(|n| n.accesskit_node().role() != link)
                .unwrap()
                .scroll_to_me();
            h.run();
            let file = format!("{name}-{}", heading.to_lowercase().replace(' ', "-"));
            shoot(&mut h, &dir, &file);
        }
    }
    // Test Module with every field shown: a command of one's own, joining.
    let draft = h.state_mut().options.as_mut().unwrap();
    draft.page = P::TestModule;
    draft.test_starts = mg_ui::settings::TestStarts::Command;
    draft.test_command =
        "wsl.exe -d Ubuntu -- bash -lc \"~/start-nwnx-server.sh '{module_path}'\"".into();
    draft.test_joins = true;
    h.run();
    shoot(&mut h, &dir, "test-module");
    eprintln!("{}", dir.display());
}

/// Options › Keyboard in a tall window and in a narrow, shorter one (as a
/// builder's): the list of commands down to the buttons at the page's
/// foot.
#[test]
#[ignore]
fn options_keyboard_sizes() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-options-keyboard");
    for (name, size) in [
        ("tall", egui::vec2(1100.0, 1300.0)),
        ("narrow", egui::vec2(960.0, 780.0)),
        ("owner", egui::vec2(950.0, 740.0)),
    ] {
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.options = Some(mg_ui::OptionsDraft::from_settings(&app.settings));
        app.options.as_mut().unwrap().page = mg_ui::OptionsPage::Keyboard;
        // (A plugin's command with a long name: cut short, never wider than
        // the page.)
        app.options.as_mut().unwrap().plugin_commands.push((
            "plugin.long".into(),
            "A plugin's command with a name much longer than any of the window's own".into(),
        ));
        let mut h = Harness::builder()
            .with_size(size)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        shoot(&mut h, &dir, &format!("keyboard-{name}"));
    }
    eprintln!("{}", dir.display());
}

#[test]
#[ignore]
fn options_window() {
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::Queryable;
    let dir = mg_testkit::scratch_dir("screens-options");
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.script_style.colors[3] = Some([255, 128, 0]);
    app.settings.script_style.background = Some([24, 32, 48]);
    app.options = Some(mg_ui::OptionsDraft::from_settings(&app.settings));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    shoot(&mut h, &dir, "options-folders");
    h.get_by_label("General").click();
    shoot(&mut h, &dir, "options-general");
    // The graphics backend's choices, opened.
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let automatic =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().value().as_deref() == Some("Automatic");
    // (Below the Editors section: brought into sight, its list below it.)
    h.get_by_label_contains("Takes effect the next time Moonglow starts.").scroll_to_me();
    h.run();
    h.query_all(combo).find(automatic).expect("the graphics backend's dropdown").click();
    shoot(&mut h, &dir, "options-general-graphics-backend");
    h.key_press(egui::Key::Escape);
    h.run();
    // The windows' switches: closing one cancels its changes, ticked, its
    // tooltip shown.
    h.state_mut().options.as_mut().unwrap().close_cancels = true;
    let closing = "Closing a window cancels its changes (as Aurora)";
    h.get_by_label(closing).scroll_to_me();
    h.run();
    h.get_by_label(closing).hover();
    for _ in 0..30 {
        h.step();
    }
    shoot(&mut h, &dir, "options-general-closing");
    // Further down: the warnings, duplicate tags' among them.
    h.get_by_label("Show duplicate tags warning after a paste or a copy").scroll_to_me();
    shoot(&mut h, &dir, "options-general-warnings");
    // The Area page, tiles of groups free to edit: its warning.
    h.state_mut().options.as_mut().unwrap().edit_group_tiles = true;
    h.get_by_label("Area").click();
    shoot(&mut h, &dir, "options-area");
    h.get_by_label("Script Editor").click();
    shoot(&mut h, &dir, "options-script-editor");
    // Further down: the colors, the background and the preview.
    h.get_by_label("Reset to Defaults").scroll_to_me();
    shoot(&mut h, &dir, "options-script-editor-colors");
    // (A line in the log, beside its Clear.)
    h.state_mut().log.info("Verify: 0 error(s), 0 warning(s)");
    let draft = h.state_mut().options.as_mut().unwrap();
    draft.verify_skip = vec!["tilesets".into(), "mdl-text".into(), "references:creatures".into()];
    draft.verify_more = "tdod_tiles01.hak, ttr01.set, tilesetz".into();
    apart(&h, "Verify").click();
    shoot(&mut h, &dir, "options-verify");
    h.get_by_label("Keyboard").click();
    h.run();
    let draft = h.state_mut().options.as_mut().unwrap();
    draft.keymap.set(
        mg_ui::keys::Cmd::Manual,
        vec![egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::S)],
    );
    shoot(&mut h, &dir, "options-keyboard");
}

/// A project's commands in File › Project (with their keys), the Command
/// Palette and Options › Keyboard; and the Builder Code window of a team
/// prefix without a code (`project-commands-menu`, `-palette`,
/// `-keyboard`, `team-prefix-builder-code`).
#[test]
#[ignore]
fn project_commands_and_team_prefix() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-project-commands");
    let project = dir.join("project");
    let mut m = mg_module::Module::new();
    let mut ifo = mg_gff::Gff::new(*b"IFO ");
    ifo.root.set("Mod_Tag", mg_gff::Value::String(b"KREZK".to_vec()));
    m.set_info(&ifo).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[resrefs]\npattern = \"tdod_{kind}{name}\"\nkinds = { creature = \"n_\" }\n\n\
         [commands]\nupdate = { run = \"bin/update\", key = \"Ctrl+Shift+U\" }\n\
         submit = { run = \"bin/submit\", label = \"Submit for Review\", writes = false }\n",
    )
    .unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&project);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("File").click();
    h.run();
    h.get_by_label("Project").hover();
    h.run();
    h.get_by_label("Project").click();
    shoot(&mut h, &dir, "project-commands-menu");
    h.key_press(egui::Key::Escape);
    h.key_press(egui::Key::Escape);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::P);
    h.run();
    h.event(egui::Event::Text("pro".into()));
    h.run();
    shoot(&mut h, &dir, "project-commands-palette");
    h.key_press(egui::Key::Escape);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    // (Settled: Options' Enter OK comes the frame after the window is
    // under the pointer, M4's U23.)
    settle(&mut h);
    h.get_by_label("Keyboard").click();
    h.run();
    h.get_by_label("Update").scroll_to_me();
    shoot(&mut h, &dir, "project-commands-keyboard");
    h.state_mut().options = None;
    h.run();
    top_menu(&h, "Edit").click();
    h.run();
    h.get_by_label("Builder Code…").click();
    shoot(&mut h, &dir, "team-prefix-builder-code");
}

/// A project's command running, its output in the job's window and the
/// line it reads what is typed from (`input = true`); and after, File ›
/// Project › Command Output (`project-command-running`,
/// `project-command-output`).
#[cfg(unix)]
#[test]
#[ignore]
fn project_command_output() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-project-command-output");
    let project = dir.join("project");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    let update = "echo 'Fetching origin'; echo 'warning: no upstream for builder/krezk' 1>&2; \
                  for i in 1 2 3 4 5 6 7 8; do echo \"Updating area_$i.are\"; done; \
                  printf 'Merge the others into your areas? [y/N] '; read answer; \
                  echo \"answered $answer\"; echo 'Up to date.'";
    std::fs::write(
        project.join("moonglow.toml"),
        format!("[commands]\nupdate = {{ run = {update:?}, input = true }}\n"),
    )
    .unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.background_jobs = true;
    let key = std::fs::canonicalize(&project).unwrap().display().to_string();
    app.settings.allowed_commands.push((key, "update".into(), update.into()));
    app.open_module(&project);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::ProjectCommand("update".into()));
    let started = std::time::Instant::now();
    while h.query_by_label("Merge the others into your areas? [y/N] ").is_none() {
        assert!(started.elapsed().as_secs() < 20, "the question never showed");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    h.event(egui::Event::Text("y".into()));
    shoot(&mut h, &dir, "project-command-running");
    h.key_press(egui::Key::Enter);
    while h.state().busy() {
        assert!(started.elapsed().as_secs() < 20, "the command never ended");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    h.run_steps(2);
    h.get_by_label("File").click();
    h.run_steps(2);
    h.get_by_label("Project").click();
    h.run_steps(2);
    h.get_by_label("Command Output").click();
    shoot(&mut h, &dir, "project-command-output");
}

#[test]
#[ignore]
fn model_viewer() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-model");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    for name in ["plc_a01", "c_golemerald"] {
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(
            ResKey::parse(name, ResType::MDL).unwrap(),
        )));
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    // (Stepped until the window's work is done: the models' views play,
    // repainting as long as they are open.)
    h.run_steps(2);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while h.state().under_way().is_some() {
        assert!(std::time::Instant::now() < deadline, "{:?}", h.state().under_way());
        h.run_steps(1);
    }
    shoot(&mut h, &dir, "model-viewer");
}

/// The model viewer's Shadow switch off and on: a golem, a placeable and
/// a longsword stood up (`MG_SCREEN_MODELS`, comma-separated, to choose
/// others: a name with a blueprint's extension is the blueprint).
#[test]
#[ignore]
fn model_viewer_shadow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-model");
    let names = std::env::var("MG_SCREEN_MODELS")
        .unwrap_or_else(|_| "c_golemerald,plc_a01,nw_wswls001.uti".into());
    for name in names.split(',') {
        let key = match name.split_once('.') {
            Some((n, "uti")) => ResKey::parse(n, ResType::UTI).unwrap(),
            Some((n, "utc")) => ResKey::parse(n, ResType::UTC).unwrap(),
            _ => ResKey::parse(name, ResType::MDL).unwrap(),
        };
        for on in [false, true] {
            let rs = egui_kittest::wgpu::create_render_state(
                mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
                egui_wgpu::RendererOptions::PREDICTABLE,
            );
            let mut app = Moonglow::new(
                Some(GameInstall::new(&root, None, "en")),
                Box::new(NoDialogs::default()),
            );
            app.settings.game_shaders = Some(false);
            app.settings.model_shadows = Some(on);
            app.set_render_state(rs.clone());
            app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(key)));
            let mut h = Harness::builder()
                .with_size(egui::vec2(900.0, 640.0))
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            h.run_steps(6);
            let shadow = if on { "shadow" } else { "no-shadow" };
            shoot(&mut h, &dir, &format!("model-{}-{shadow}", name.replace('.', "-")));
        }
    }
}

/// A model in the model view with the game's shaders on and off, to look
/// at what they draw differently: `MG_SCREEN_MODEL` (the model's name,
/// `c_golemerald` by default) from the game and `MG_TEST_USER`'s
/// `override` (a builder's model copied there).
#[test]
#[ignore]
fn model_view_game_shaders() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-model");
    let name = std::env::var("MG_SCREEN_MODEL").unwrap_or_else(|_| "c_golemerald".into());
    let user = std::env::var_os("MG_TEST_USER").map(std::path::PathBuf::from);
    for on in [true, false] {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let install = GameInstall::new(&root, user.clone(), "en");
        let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
        app.settings.game_shaders = Some(on);
        app.set_render_state(rs.clone());
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(
            ResKey::parse(&name, ResType::MDL).unwrap(),
        )));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 760.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        // (The game's programs are made on threads of their own while the
        // view is drawn: time for them.)
        for _ in 0..50 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let shaders = if on { "game-shaders" } else { "own-shader" };
        shoot(&mut h, &dir, &format!("model-{name}-{shaders}"));
    }
}

/// Creatures placed in an area, in the area view, with the game's shaders
/// on and off, selected and not, to look at what they draw differently
/// there: appearance.2da rows `MG_SCREEN_APPEARANCES` (comma-separated,
/// a badger's by default) of a builder's haks `MG_SCREEN_HAKS` (names,
/// highest first, found in `MOONGLOW_HAKS`), the camera
/// `MG_SCREEN_DISTANCE` meters from the first and `MG_SCREEN_YAW` degrees
/// round it (from +X). `MG_SCREEN_LIGHT` and `MG_SCREEN_OVERRIDE` below.
/// The whole window and the view about each creature go to
/// `target/test-output/screens-area/`. (The Domains of Dread's dire wolf,
/// 31002, lit from behind: a light line along its fur cards' cut edges
/// with the game's shaders, which the client draws too: `creatures_look`
/// in `client_render.rs`.)
#[test]
#[ignore]
fn area_creatures_game_shaders() {
    use mg_module::ModuleLocation;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-area");
    let scratch = mg_testkit::scratch_dir("screens-area-creatures");
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let haks: Vec<String> = std::env::var("MG_SCREEN_HAKS")
        .map(|v| v.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    for name in &haks {
        let file = format!("{name}.hak");
        let from = mg_testkit::builder_hak_dirs()
            .into_iter()
            .map(|d| d.join(&file))
            .find(|p| p.is_file())
            .unwrap_or_else(|| panic!("{file} in MOONGLOW_HAKS"));
        mg_testkit::link_or_copy(&from, &user.join("hak").join(&file)).unwrap();
    }
    // `MG_SCREEN_OVERRIDE`: a folder of files for the user folder's
    // override (a marked copy of a game shader, to read what it computes).
    if let Some(from) = std::env::var_os("MG_SCREEN_OVERRIDE") {
        std::fs::create_dir_all(user.join("override")).unwrap();
        for f in std::fs::read_dir(from).unwrap().flatten() {
            std::fs::copy(f.path(), user.join("override").join(f.file_name())).unwrap();
        }
    }
    let rows: Vec<u32> = std::env::var("MG_SCREEN_APPEARANCES")
        .map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect())
        .unwrap_or_else(|_| vec![8]);
    let distance: f32 =
        std::env::var("MG_SCREEN_DISTANCE").ok().and_then(|v| v.parse().ok()).unwrap_or(5.0);
    let yaw: f32 = std::env::var("MG_SCREEN_YAW").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
    let install = GameInstall::new(&root, Some(user.clone()), "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Creatures", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    // `MG_SCREEN_LIGHT`: the area's ambient and diffuse colors (as an ARE
    // has them, 0xBBGGRR), by day and night, without the day's cycle.
    if let Ok(light) = std::env::var("MG_SCREEN_LIGHT") {
        let c: Vec<u32> = light
            .split(',')
            .map(|v| u32::from_str_radix(v.trim().trim_start_matches("0x"), 16).unwrap())
            .collect();
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        for (label, v) in [
            ("SunAmbientColor", c[0]),
            ("MoonAmbientColor", c[0]),
            ("SunDiffuseColor", c[1]),
            ("MoonDiffuseColor", c[1]),
        ] {
            are.root.set(label, mg_gff::Value::Dword(v));
        }
        are.root.set("IsNight", mg_gff::Value::Byte(0));
        are.root.set("DayNightCycle", mg_gff::Value::Byte(0));
        m.set_gff(key, &are).unwrap();
    }
    let bp = game.resman.get(&ResKey::parse("nw_badger", ResType::UTC).unwrap()).unwrap();
    let mut bp = mg_gff::Gff::read(&bp).unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let spots: Vec<glam::Vec3> =
        (0..rows.len()).map(|i| glam::Vec3::new(12.0 + 6.0 * i as f32, 20.0, 0.0)).collect();
    let placed: Vec<_> = rows
        .iter()
        .zip(&spots)
        .map(|(&row, p)| {
            bp.root.set("Appearance_Type", mg_gff::Value::Word(row as u16));
            let at = Placement { position: p.to_array(), rotation: 0.0 };
            instance(&placing, ResType::UTC, &bp.root, at, &[]).unwrap()
        })
        .collect();
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    git.root.set("Creature List", mg_gff::Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
    let list = mg_module::attach::hak_list(&ifo.root, &haks);
    ifo.root.set("Mod_HakList", list);
    m.set_gff(ifo_key, &ifo).unwrap();
    let path = scratch.join("creatures.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    for on in [true, false] {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let install = GameInstall::new(&root, Some(user.clone()), "en");
        let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
        app.settings.game_shaders = Some(on);
        app.set_render_state(rs.clone());
        app.open_module(&path);
        app.palette_dock = false;
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(5);
        {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            if let Some(o) = &mut view.orbit {
                o.pitch = 20f32.to_radians();
                o.yaw = yaw.to_radians();
                o.distance = distance;
                o.target = spots[0] + glam::Vec3::new(0.0, 0.0, 0.8);
            }
        }
        for selected in [false, true] {
            h.state_mut().area_views.get_mut(&area).unwrap().selection =
                if selected { vec![(mg_area::ObjectKind::Creature, 0)] } else { Vec::new() };
            // (The game's programs are made on threads of their own while
            // the view is drawn: time for them.)
            for _ in 0..40 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            let shaders = if on { "game-shaders" } else { "own-shader" };
            let sel = if selected { "selected" } else { "unselected" };
            let name = format!("area-creatures-{shaders}-{sel}");
            themed(&mut h);
            h.run_steps(3);
            let image = h.render().expect("render");
            let dir = picture_dir(&dir);
            image.save(dir.join(format!("{name}.png"))).unwrap();
            let view = &h.state().area_views[&area];
            for (i, p) in spots.iter().enumerate() {
                let Some(c) = view.screen_pos(*p + glam::Vec3::new(0.0, 0.0, 0.8)) else {
                    continue;
                };
                let half = 160.0;
                let r = egui::Rect::from_center_size(c, egui::vec2(2.0 * half, 2.0 * half))
                    .intersect(view.rect);
                let (x, y) = (r.min.x as u32, r.min.y as u32);
                let (w, hh) = (r.width() as u32, r.height() as u32);
                if w == 0 || hh == 0 {
                    continue;
                }
                let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
                crop.save(dir.join(format!("{name}-{}.png", rows[i]))).unwrap();
            }
        }
    }
}

#[test]
#[ignore]
fn palette_hover_preview() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-hover");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.tiles = false;
    app.palette.filter = "plc_chest1".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let chest = h.state().game.as_deref().unwrap().string(mg_core::StrRef(5348)).unwrap();
    let at = h.get_all_by_label(&chest).next().unwrap().rect().center();
    h.hover_at(at);
    h.run_steps(30);
    shoot(&mut h, &dir, "palette-hover");
}

#[test]
#[ignore]
fn item_previews() {
    // Items in the preview tab, as their blueprint rows' Preview opens
    // them: an armor, a helmet, a shield and a Drow shield (a builder's
    // report after 1.33.0: armor showed a head and pelvis, the Drow
    // shields bags, helmets and shields turned oddly).
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-model");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 700.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    for name in [
        "nw_aarcl004",
        "nw_cloth027",
        "nw_arhe001",
        "nw_ashsw001",
        "x2_adrowshl001",
        "nw_wswls001",
        "nw_waxbt001",
        "nw_wbwln001",
        "nw_wswdg001",
    ] {
        let key = ResKey::parse(name, ResType::UTI).unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(key)));
        h.run_steps(4);
        shoot(&mut h, &dir, &format!("item-preview-{name}"));
        let tab = h.state().dock.find_tab(&mg_ui::Tab::Model(key)).unwrap();
        h.state_mut().dock.remove_tab(tab);
        h.run_steps(2);
    }
}

#[test]
#[ignore]
fn blueprint_preview() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-model");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(
        ResKey::parse("nw_halfdra002", ResType::UTC).unwrap(),
    )));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    shoot(&mut h, &dir, "blueprint-preview");
}

#[test]
#[ignore]
fn palettes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    show_palette(&mut app);
    app.palette.filter = "bear".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    shoot(&mut h, &dir, "palettes");
}

/// The palette's Gallery of long and tall things (`gallery-framed-*`):
/// dragons, long and winged, each in its picture as it stands; banners,
/// statues and rugs; swords lying. The pictures are framed on the model's
/// posed vertices as the picture sees them (the Moonglow Viewer session's
/// proposal, 2026-10-07).
#[test]
#[ignore]
fn gallery_framed() {
    use mg_module::palette::BlueprintKind;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.palette_gallery = true;
    app.settings.game_shaders = Some(false);
    show_palette(&mut app);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    for (kind, filter) in [
        (BlueprintKind::Creature, "dragon"),
        (BlueprintKind::Placeable, "banner"),
        (BlueprintKind::Placeable, "statue"),
        (BlueprintKind::Placeable, "rug"),
        (BlueprintKind::Item, "longsword"),
    ] {
        {
            let p = &mut h.state_mut().palette;
            p.kind = kind;
            (p.tiles, p.custom) = (false, false);
            p.filter = filter.into();
        }
        for _ in 0..600 {
            h.run_steps(1);
            if h.state().thumbnails.waiting() == 0 {
                break;
            }
        }
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("gallery-framed-{filter}"));
    }
}

/// An item copied into an open module folder from elsewhere, before the
/// folder's files are read again and after (`palette-copied-in-before`,
/// `-after`): the Items custom palette lists it in its category
/// (Troubletcat's report: it showed in the module's tree, not in the
/// palette).
#[test]
#[ignore]
fn palette_blueprint_copied_in() {
    use mg_gff::{Gff, Value};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-palette-copied-in");
    let folder = scratch.join("module");
    std::fs::create_dir_all(scratch.join("user")).unwrap();
    let install = GameInstall::new(&root, Some(scratch.join("user")), "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let game = app.game.clone().unwrap();
    let sword = game.resman.get_named("nw_wswls001", ResType::UTI).unwrap().to_vec();
    let named = |resref: &str, name: &str| {
        let mut g = Gff::read(&sword).unwrap();
        let text =
            mg_core::LocString::from_text(mg_core::Language::ENGLISH, mg_core::Gender::Male, name);
        g.root.set("LocalizedName", Value::LocString(text));
        g.root.set("TemplateResRef", Value::resref(mg_core::ResRef::from_str(resref).unwrap()));
        g.to_bytes().unwrap()
    };
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = mg_module::new::new_module(&game, "Copied In", &mut rng).unwrap();
    m.set(ResKey::parse("tm_sword", ResType::UTI).unwrap(), named("tm_sword", "Team Sword"));
    mg_module::palette::rebuild_custom_palettes(&mut m, &game).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(folder.clone())).unwrap();
    drop(game);
    app.settings.no_last_area = true;
    app.settings.no_mod_beside_folder = true;
    app.settings.palette_gallery = false;
    app.open_module(&folder);
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Item;
    app.palette.tiles = false;
    app.palette.custom = true;
    app.palette.filter = "sword".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    std::fs::write(folder.join("sent_sword.uti"), named("sent_sword", "Sent Sword")).unwrap();
    shoot(&mut h, &dir, "palette-copied-in-before");
    h.state_mut().reload_project_files();
    h.run_steps(4);
    shoot(&mut h, &dir, "palette-copied-in-after");
}

/// A cleric's Spells page with Empower Spell chosen in its Meta-Magic list
/// (the feat given first): the spells with their casting levels.
#[test]
#[ignore]
fn spells_metamagic() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse("nw_mumcleric", ResType::UTC).unwrap();
    let data = game.resman.get(&key).unwrap().into_owned();
    let mut gff = mg_gff::Gff::read(&data).unwrap();
    let mut feats = gff.root.list("FeatList").unwrap_or(&[]).to_vec();
    let mut feat = mg_gff::Struct::new(1);
    feat.set("Feat", mg_gff::Value::Word(11));
    feats.push(feat);
    gff.root.set("FeatList", mg_gff::Value::List(feats));
    let mut m = mg_module::Module::new();
    m.set(key, gff.to_bytes().unwrap());
    let path = dir.join("spells-metamagic.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.blueprint_pages.insert((key, GffPath::root()), "Spells");
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    h.query_all(combo)
        .find(|n| n.accesskit_node().value() == Some("None".into()))
        .expect("the Meta-Magic list")
        .click();
    h.run_steps(3);
    h.get_by_label("Empower Spell").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "spells-metamagic");
}

#[test]
#[ignore]
fn blueprint_editors() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    for (name, t, pages) in [
        ("nw_waypoint001", ResType::UTW, &["Basic", "Advanced", "Variables"][..]),
        ("animalcriesday", ResType::UTS, &["Basic", "Positioning", "Advanced"][..]),
        ("x0_trapavg_shuri", ResType::UTT, &["Basic", "Trap", "Advanced", "Visuals"][..]),
        ("nw_mumcleric", ResType::UTC, &["Classes", "Spells"][..]),
        ("nw_verminbeet", ResType::UTE, &["Basic", "Creature List", "Advanced"][..]),
        ("nw_storebar01", ResType::UTM, &["Basic", "Inventory", "Restrictions"][..]),
        ("x2_storethief001", ResType::UTM, &["Inventory"][..]),
        ("nw_door_ttr_01", ResType::UTD, &["Basic", "Lock", "Area Transition", "Advanced"][..]),
        ("plc_chest1", ResType::UTP, &["Basic", "Scripts", "Advanced", "Visuals"][..]),
        ("nw_wswmls010", ResType::UTI, &["General", "Appearance", "Properties"][..]),
        ("nw_aarcl004", ResType::UTI, &["General", "Appearance"][..]),
        ("nw_maarcl002", ResType::UTI, &["Appearance"][..]),
        (
            "nw_bartender",
            ResType::UTC,
            &["Basic", "Statistics", "Appearance", "Classes", "Skills", "Advanced", "Variables"][..],
        ),
        (
            "db_tanarukk_do",
            ResType::UTC,
            &["Feats", "Spells", "Special Abilities", "Inventory"][..],
        ),
    ] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named(name, t).unwrap().into_owned();
        let mut m = mg_module::Module::new();
        m.set(ResKey::parse(name, t).unwrap(), data);
        let path = dir.join(format!("{name}.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        let key = ResKey::parse(name, t).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        for page in pages {
            h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
            let page_name = page.to_lowercase().replace(' ', "-");
            shoot(&mut h, &dir, &format!("{name}-{page_name}"));
        }
    }
}

/// A placeable's Illuminated box (a brazier's, and a chest's, which has no
/// light), and a creature's faction: of the PC faction, kept and named so,
/// and the list opened without it.
#[test]
#[ignore]
fn illumination_and_pc_faction() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    for (name, t, pc) in [
        ("plc_brazier", ResType::UTP, false),
        ("plc_chest1", ResType::UTP, false),
        ("nw_bandit001", ResType::UTC, true),
    ] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let mut data = game.resman.get_named(name, t).unwrap().into_owned();
        if pc {
            let mut g = mg_gff::Gff::read(&data).unwrap();
            g.root.set("FactionID", mg_gff::Value::Word(0));
            data = g.to_bytes().unwrap();
        }
        let mut m = mg_module::Module::new();
        m.set(ResKey::parse(name, t).unwrap(), data);
        let path = dir.join(format!("{name}-light.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        let key = ResKey::parse(name, t).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        // (A creature's faction is on its Basic page.)
        let page = if t == ResType::UTC { "Basic" } else { "Advanced" };
        h.state_mut().blueprint_pages.insert((key, GffPath::root()), page);
        shoot(&mut h, &dir, &format!("{name}-advanced-light-faction"));
        if pc {
            h.get_by_value("PC (not for objects)").click();
            shoot(&mut h, &dir, &format!("{name}-faction-list"));
        }
    }
}

/// The Visuals page's texture and animation pickers (GitHub issue 32) on
/// a placeable (with a replacement, and one of a texture its model lacks),
/// a door, a creature of one model and one of body parts (PLTs), and an
/// item; and Select Texture, open, its pictures made.
#[test]
#[ignore]
fn visuals_pickers() {
    use mg_gff::{Struct, Value};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let pair = |old: &str, new: &str| {
        let mut e = Struct::new(0);
        e.set("OldTexture", Value::resref(mg_core::ResRef::from_str(old).unwrap()));
        e.set("NewTexture", Value::resref(mg_core::ResRef::from_str(new).unwrap()));
        e
    };
    for (name, t, shot) in [
        ("plc_chest1", ResType::UTP, "visuals-chest"),
        ("nw_door_ttr_01", ResType::UTD, "visuals-door"),
        ("nw_bartender", ResType::UTC, "visuals-creature"),
        ("nw_bandit001", ResType::UTC, "visuals-human"),
        ("nw_wswmls010", ResType::UTI, "visuals-item"),
    ] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let mut g = mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
        if shot == "visuals-human" {
            // A human, its own parts 1 (under what it wears).
            g.root.set("Appearance_Type", Value::Word(6));
            for part in [
                "Torso", "Pelvis", "Belt", "Neck", "LThigh", "RThigh", "LShin", "RShin", "LFoot",
                "LFArm", "RFArm", "LBicep", "RBicep", "LHand", "RHand",
            ] {
                g.root.set(&format!("BodyPart_{part}"), Value::Byte(1));
            }
        }
        if shot == "visuals-chest" {
            let p = mg_preview::placeable(game, &g.root).unwrap();
            let own = mg_preview::replaceable::textures(game, &p);
            let mut s = Struct::new(9);
            let first = own.first().map_or("plc_chest1".to_string(), |t| t.name.clone());
            let mut all = game.resman.list(ResType::DDS);
            all.sort();
            let other = all
                .iter()
                .map(|r| r.to_lowercase().to_string())
                .find(|n| n.starts_with("plc_") && !own.iter().any(|t| t.name == *n))
                .unwrap();
            let list = vec![pair(&first, &other), pair("mg_absent", "mg_other")];
            s.set("TextureReplaceLi", Value::List(list));
            g.root.set("TextureReplace", Value::Struct(s));
        }
        let mut m = mg_module::Module::new();
        m.set(ResKey::parse(name, t).unwrap(), g.to_bytes().unwrap());
        let path = dir.join(format!("{name}-visuals.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        let key = ResKey::parse(name, t).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Visuals");
        shoot(&mut h, &dir, shot);
        if shot == "visuals-human" {
            // Why a PLT has nothing to pick, said over its button.
            let at = h.get_all_by_label("Select Texture…").next().unwrap().rect().center();
            h.hover_at(at);
            h.run_steps(30);
            shoot(&mut h, &dir, "visuals-plt-tooltip");
        }
        if shot == "visuals-chest" {
            h.get_all_by_label("Select Texture…").next().unwrap().click();
            // (Its pictures are made over frames, as they come in sight.)
            for _ in 0..200 {
                if h.try_run().is_ok() {
                    break;
                }
            }
            shoot(&mut h, &dir, "visuals-select-texture");
        }
    }
}

/// An item's General page at several widths: its two columns side by
/// side only where the first one's fields fit beside the second.
#[test]
#[ignore]
fn item_general_widths() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let (name, t) = ("nw_cloth009", ResType::UTI);
    for width in [820.0, 960.0, 1100.0, 1240.0, 1500.0] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named(name, t).unwrap().into_owned();
        let mut m = mg_module::Module::new();
        m.set(ResKey::parse(name, t).unwrap(), data);
        let path = dir.join(format!("{name}.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        let key = ResKey::parse(name, t).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 420.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        shoot(&mut h, &dir, &format!("item-general-{width}"));
    }
}

/// A weapon's Appearance page: its parts' pictures, at two window sizes.
#[test]
#[ignore]
fn weapon_parts() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let t = ResType::UTI;
    for (name, size) in [
        ("nw_wswgs001", egui::vec2(1300.0, 1500.0)),
        ("nw_wswgs001", egui::vec2(1000.0, 640.0)),
        ("nw_wswdg001", egui::vec2(1000.0, 640.0)),
    ] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named(name, t).unwrap().into_owned();
        let mut m = mg_module::Module::new();
        m.set(ResKey::parse(name, t).unwrap(), data);
        let path = dir.join(format!("{name}.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        let key = ResKey::parse(name, t).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(size)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(4);
        h.get_by_label("Appearance").click();
        h.run_steps(6);
        shoot(&mut h, &dir, &format!("weapon-parts-{name}-{}", size.y));
    }
}

/// A small item's Appearance page whose icon is only a DDS (in the
/// module: four colored quarters), and one whose icon is a DDS and a TGA
/// (GitHub issue 41): the game draws the first as missing, its base item's
/// red cross, and the second from its DDS, its first stored row at the
/// bottom (`client_render`'s `reading_icon_rows`).
#[test]
#[ignore]
fn dds_only_icon() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let base = game
        .resman
        .list(ResType::UTI)
        .into_iter()
        .find_map(|r| {
            let d = game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?;
            let g = mg_gff::Gff::read(&d).ok()?;
            (g.root.integer("BaseItem") == Some(24)).then_some(g)
        })
        .unwrap();
    // Quarters: the first stored rows red and green, the last blue and
    // yellow; a BioWare DDS (DXT1, its largest level) and a TGA.
    let color = |x: u32, y: u32| match (y >= 16, x >= 16) {
        (false, false) => [255u8, 0, 0],
        (false, true) => [0, 255, 0],
        (true, false) => [0, 0, 255],
        (true, true) => [255, 255, 0],
    };
    let mut dds = Vec::new();
    for v in [32u32, 32, 3, 512] {
        dds.extend(v.to_le_bytes());
    }
    dds.extend(1.0f32.to_le_bytes());
    for by in 0..8 {
        for bx in 0..8 {
            let [r, g, b] = color(bx * 4, by * 4).map(u16::from);
            let c = (r >> 3) << 11 | (g >> 2) << 5 | b >> 3;
            dds.extend(c.to_le_bytes());
            dds.extend(c.to_le_bytes());
            dds.extend([0u8; 4]);
        }
    }
    let mut tga = vec![0u8, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 32, 0, 24, 0];
    for y in 0..32 {
        for x in 0..32 {
            let [r, g, b] = color(x, y);
            tga.extend([b, g, r]);
        }
    }
    let mut m = mg_module::Module::new();
    for (n, with_tga) in [(240u8, false), (241, true)] {
        let mut item = base.clone();
        item.root.set("ModelPart1", mg_gff::Value::Byte(n));
        let name = format!("mg_icon_{n}");
        m.set_gff(ResKey::parse(&name, ResType::UTI).unwrap(), &item).unwrap();
        m.set(ResKey::parse(&format!("iit_smlmisc_{n}"), ResType::DDS).unwrap(), dds.clone());
        if with_tga {
            m.set(ResKey::parse(&format!("iit_smlmisc_{n}"), ResType::TGA).unwrap(), tga.clone());
        }
    }
    let path = dir.join("dds-only-icon.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    for n in [240, 241] {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.set_render_state(rs.clone());
        app.open_module(&path);
        app.palette_dock = false;
        let key = ResKey::parse(&format!("mg_icon_{n}"), ResType::UTI).unwrap();
        app.blueprint_pages.insert((key, GffPath::root()), "Appearance");
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 640.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(8);
        shoot(&mut h, &dir, &format!("dds-only-icon-{n}"));
    }
}

/// Export Resources: the module kind by kind.
#[test]
#[ignore]
fn export_resources() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-export");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    for (name, t) in [
        ("guard", ResType::UTC),
        ("smith", ResType::UTC),
        ("longsword", ResType::UTI),
        ("chest", ResType::UTP),
        ("on_enter", ResType::NSS),
        ("on_enter", ResType::NCS),
        ("spells", ResType::TWODA),
    ] {
        m.set(ResKey::parse(name, t).unwrap(), Vec::new());
    }
    let path = dir.join("e.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::ExportDialog(Vec::new()));
    h.run_steps(4);
    shoot(&mut h, &dir, "export-resources");
}

/// Import Resources of loose files (File › Import Files…): one the module
/// has to overwrite, a script to compile, an area without its `.git`, the
/// files refused and why; and files dragged over the window, what
/// dropping them does.
#[test]
#[ignore]
fn import_files() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-import-files");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.set(ResKey::parse("on_enter", ResType::NSS).unwrap(), b"void main() {}".to_vec());
    let path = dir.join("e.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let files = dir.join("files");
    std::fs::create_dir_all(&files).unwrap();
    let gff = |t: &[u8; 4]| mg_gff::Gff::new(*t).to_bytes().unwrap();
    let mut paths = Vec::new();
    for (name, bytes) in [
        ("on_enter.nss", b"void main() { }".to_vec()),
        ("guard.utc", gff(b"UTC ")),
        ("market.are", gff(b"ARE ")),
        ("broken.uti", b"not a GFF".to_vec()),
        ("module.ifo", gff(b"IFO ")),
        ("a script.nss", Vec::new()),
    ] {
        std::fs::write(files.join(name), bytes).unwrap();
        paths.push(files.join(name));
    }
    let dialogs = NoDialogs { open_many: vec![paths.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.auto_compile = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::ImportFilesDialog);
    h.run_steps(4);
    shoot(&mut h, &dir, "import-files");
    h.state_mut().import = None;
    h.input_mut().hovered_files =
        vec![egui::HoveredFile { path: Some(paths[1].clone()), ..Default::default() }];
    h.run_steps(3);
    shoot(&mut h, &dir, "import-files-dragged");
}

/// A blueprint's window with the game's data and a GPU (pictures are
/// drawn), on its page `page`, `size` large.
fn pictured_blueprint(
    root: &std::path::Path,
    dir: &std::path::Path,
    (name, t): (&str, ResType),
    page: &'static str,
    size: egui::Vec2,
) -> Harness<'static, Moonglow> {
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named(name, t).unwrap().into_owned();
    let mut m = mg_module::Module::new();
    m.set(ResKey::parse(name, t).unwrap(), data);
    let path = dir.join(format!("{name}-pictured.mod"));
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    let key = ResKey::parse(name, t).unwrap();
    app.blueprint_pages.insert((key, GffPath::root()), page);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    Harness::builder()
        .with_size(size)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app)
}

/// Opens the list whose value `value` accepts and rests the pointer on its
/// row `row` (counted among those whose label `rows` accepts).
fn hover_list_row(
    h: &mut Harness<'_, Moonglow>,
    value: &dyn Fn(&str) -> bool,
    rows: &dyn Fn(&str) -> bool,
    row: usize,
) {
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let list = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().as_deref().is_some_and(value))
        .map(|n| n.rect())
        .expect("the list");
    let at = list.center();
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(4);
    let combo = egui::accesskit::Role::ComboBox;
    // (Among the rows in sight, under the list's Filter field, whether it
    // opened above its box or below: those scrolled out of sight are there
    // too.)
    // (A long list's: its Filter field, at once above or below the box.
    // A short list's rows are all in sight.)
    let filter = h
        .query_all_by(list_filter)
        .map(|n| n.rect())
        .find(|r| (r.left() - list.left()).abs() < 20.0);
    let in_sight = |r: egui::Rect| match filter {
        Some(f) => r.top() >= f.bottom() && r.bottom() <= f.bottom() + 180.0,
        None => r.top() > 0.0 && !r.intersects(list),
    };
    let at = h
        .get_all_by(|n| n.label().is_some_and(|l| rows(&l)) && n.role() != combo)
        // (Drawn: a group of what is not, a value's text run, has no place.)
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .filter(|n| in_sight(n.rect()))
        .nth(row)
        .map(|n| n.rect().center())
        .expect("the row");
    h.hover_at(at);
    // (Long enough for the tooltip, and for its picture to be drawn.)
    h.run_steps(40);
}

/// A whole item's icons on its Appearance page, each in a cell of the
/// largest one's size (the owner's ruling of 26 November): a medium
/// miscellaneous item's 999, at the top and scrolled down.
#[test]
#[ignore]
fn whole_item_icons() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let name = "nw_it_mring001";
    let mut h = pictured_blueprint(
        &root,
        &dir,
        (name, ResType::UTI),
        "Appearance",
        egui::vec2(1200.0, 800.0),
    );
    h.run_steps(6);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Base item",
        vec![mg_edit::Edit::SetField {
            key: ResKey::parse(name, ResType::UTI).unwrap(),
            path: GffPath::root(),
            label: "BaseItem".into(),
            value: Some(mg_gff::Value::Int(29)),
        }],
    )));
    h.run_steps(20);
    shoot(&mut h, &dir, "icons-misc-medium-top");
    let at = h.get_by_label("Appearance 1").rect().center();
    for _ in 0..12 {
        h.hover_at(at);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -29.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(3);
    }
    h.run_steps(20);
    shoot(&mut h, &dir, "icons-misc-medium-scrolled");
}

/// The pictures beside the row the pointer rests on in a door's and an
/// item's Appearance lists (GitHub issue 7): a generic door's and a
/// tileset door's, a ring's model, a longsword's blade and an armor's
/// torso, on a man and on a woman (`appearance-hover-*.png`).
#[test]
#[ignore]
fn appearance_hover_pictures() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let size = egui::vec2(1200.0, 800.0);
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let names = |table: &str, name: &str, label: &str| {
        let columns = mg_rules::ChoiceColumns { name: Some(name), label: Some(label) };
        game.choices(table, columns).unwrap().into_iter().map(|c| c.text).collect::<Vec<_>>()
    };
    let generic = names("genericdoors", "Name", "Label");
    let in_generic = |v: &str| generic.iter().any(|g| g == v);
    {
        let mut h =
            pictured_blueprint(&root, &dir, ("nw_door_strong", ResType::UTD), "Basic", size);
        h.run_steps(4);
        hover_list_row(&mut h, &in_generic, &in_generic, 3);
        shoot(&mut h, &dir, "appearance-hover-door-generic");
    }
    let types = names("doortypes", "StringRefGame", "Label");
    let in_types = |v: &str| types.iter().any(|t| v.starts_with(t.as_str()));
    {
        let mut h =
            pictured_blueprint(&root, &dir, ("nw_door_ttr_01", ResType::UTD), "Basic", size);
        h.run_steps(4);
        hover_list_row(&mut h, &in_types, &in_types, 4);
        shoot(&mut h, &dir, "appearance-hover-door-type");
    }
    // The type that is the generic door: the generic door chosen.
    {
        let mut h =
            pictured_blueprint(&root, &dir, ("nw_door_strong", ResType::UTD), "Basic", size);
        h.run_steps(4);
        hover_list_row(&mut h, &in_types, &|v: &str| v == "Use Generic Appearance", 0);
        shoot(&mut h, &dir, "appearance-hover-door-type-generic");
    }
    let number = |v: &str| v.parse::<u32>().is_ok();
    for (name, value, rows, row, woman) in [
        (
            "nw_it_mring001",
            &number as &dyn Fn(&str) -> bool,
            &number as &dyn Fn(&str) -> bool,
            2,
            false,
        ),
        (
            "nw_wswls001",
            &|v: &str| v.starts_with("Model "),
            &|v: &str| v.starts_with("Model "),
            3,
            false,
        ),
        ("nw_aarcl001", &|v: &str| v.contains("(AC "), &|v: &str| v.contains("(AC "), 6, false),
        ("nw_aarcl001", &|v: &str| v.contains("(AC "), &|v: &str| v.contains("(AC "), 6, true),
    ] {
        let mut h = pictured_blueprint(&root, &dir, (name, ResType::UTI), "Appearance", size);
        h.state_mut().settings.armor_on_woman = woman;
        h.run_steps(6);
        hover_list_row(&mut h, value, rows, row);
        let on = if woman { "-woman" } else { "" };
        shoot(&mut h, &dir, &format!("appearance-hover-{name}{on}"));
    }
}

/// An armor's parts as pictures, each model alone: its torsos' gallery
/// under its Appearance page's lists, then its right shoulders'
/// (`armor-parts-torso.png`, `armor-parts-shoulder.png`).
#[test]
#[ignore]
fn armor_part_pictures() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    // (`MG_WIDTH` another window width, the pictures named with it, the
    // window 1300 high: the part pictures' two rows whole under the lists.)
    let wide: Option<f32> = std::env::var("MG_WIDTH").ok().and_then(|w| w.parse().ok());
    let size = egui::vec2(wide.unwrap_or(1200.0), if wide.is_some() { 1300.0 } else { 900.0 });
    let mut h = pictured_blueprint(&root, &dir, ("nw_aarcl001", ResType::UTI), "Appearance", size);
    let settle = |h: &mut Harness<'_, Moonglow>| {
        for _ in 0..200 {
            if h.try_run().is_ok() {
                break;
            }
        }
        h.run_steps(60);
    };
    let key = ResKey::parse("nw_aarcl001", ResType::UTI).unwrap();
    place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 40.0), (size.x - 40.0, size.y - 50.0));
    settle(&mut h);
    // (The page scrolled down to the gallery under the lists, a step at a
    // time until its pictures are drawn: since M4's U11 the page has no
    // model and is short, and one long scroll went on past it into the
    // pages after.)
    h.hover_at(h.get_by_label("Pictures of").rect().center());
    for _ in 0..40 {
        if h.query_all_by_label("Right shoulder").next().is_some() {
            break;
        }
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -100.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        settle(&mut h);
    }
    let named = |n: &str| wide.map_or(n.to_string(), |w| format!("{n}-{w}"));
    shoot(&mut h, &dir, &named("armor-parts-torso"));
    // (The gallery's Right Shoulder toggle: a click on the list's label,
    // as this was, did nothing, and the torsos were pictured again.)
    h.get_by_label("Right Shoulder").click();
    settle(&mut h);
    shoot(&mut h, &dir, &named("armor-parts-shoulder"));
}

/// A creature's appearances as pictures: the bandit as it is (its head,
/// colors, armor and sword) in another appearance, beside the row the
/// pointer rests on in its Appearance list, and in the Appearance Gallery
/// opened for it (`appearance-hover-creature.png`,
/// `appearance-gallery-creature.png`).
#[test]
#[ignore]
fn creature_appearance_pictures() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let size = egui::vec2(1200.0, 800.0);
    let mut h = pictured_blueprint(&root, &dir, ("nw_bandit001", ResType::UTC), "Basic", size);
    // (Its appearance a body of parts, a half-orc's, and its race an elf's,
    // so that the list showing "Half-Orc" is its Appearance: the rows of the
    // other bodies of parts are near it.)
    let key = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    let set = |label: &str, value| mg_edit::Edit::SetField {
        key,
        path: GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    let edits = vec![set("Race", mg_gff::Value::Byte(1)), {
        set("Appearance_Type", mg_gff::Value::Word(5))
    }];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("looks", edits)));
    h.run_steps(4);
    hover_list_row(
        &mut h,
        &|v: &str| v.starts_with("Half"),
        &|v: &str| v.starts_with("Half") && !v.contains("rc"),
        0,
    );
    shoot(&mut h, &dir, "appearance-hover-creature");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.get_by_label("Gallery…").click();
    for _ in 0..200 {
        if h.try_run().is_ok() {
            break;
        }
    }
    h.run_steps(60);
    shoot(&mut h, &dir, "appearance-gallery-creature");
}

/// An armor and a cloak on the bodies of a human, a dwarf, a half-orc and
/// a large human, the item's Appearance page with its Race and Phenotype
/// and its Preview, with a part no body has too
/// (`worn-{armor,cloak}-{body}.png`, the models `-3d`, `worn-missing.png`),
/// and, narrow and wide at two interface sizes, the lists
/// (`worn-layout-*.png`) and Options › General (`worn-options-*.png`).
#[test]
#[ignore]
fn armor_and_cloaks_worn_by_races() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let size = egui::vec2(1400.0, 900.0);
    let bodies =
        [("human", None, 0), ("dwarf", Some(0), 0), ("halforc", Some(5), 0), ("large", None, 2)];
    for (what, name) in [("armor", "nw_aarcl001"), ("cloak", "nw_maarcl055")] {
        let mut h = pictured_blueprint(&root, &dir, (name, ResType::UTI), "Appearance", size);
        for (body, race, phenotype) in bodies {
            let s = &mut h.state_mut().settings;
            (s.armor_race, s.armor_phenotype) = (race, phenotype);
            h.run_steps(60);
            shoot(&mut h, &dir, &format!("worn-{what}-{body}"));
        }
        // The models on those bodies, in the item's Preview.
        let key = ResKey::parse(name, ResType::UTI).unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(key)));
        for (body, race, phenotype) in bodies {
            let s = &mut h.state_mut().settings;
            (s.armor_race, s.armor_phenotype) = (race, phenotype);
            h.run_steps(60);
            shoot(&mut h, &dir, &format!("worn-{what}-{body}-3d"));
        }
        // (A part no body has: its line beside the lists, the model without it.)
        if what == "armor" {
            let key = ResKey::parse(name, ResType::UTI).unwrap();
            let edit = mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: "ArmorPart_Torso".into(),
                value: Some(mg_gff::Value::Byte(255)),
            };
            let command = mg_edit::Command::new("torso", vec![edit]);
            h.state_mut().actions.push(mg_ui::Action::Apply(command));
            h.run_steps(60);
            shoot(&mut h, &dir, "worn-missing");
        }
    }
    // The lists in a narrow and a wide window, at two interface sizes.
    for (size, zoom, name) in [
        (egui::vec2(520.0, 900.0), 100, "narrow-100"),
        (egui::vec2(1400.0, 900.0), 100, "wide-100"),
        (egui::vec2(1040.0, 1300.0), 200, "narrow-200"),
        (egui::vec2(2400.0, 1300.0), 200, "wide-200"),
    ] {
        let item = ("nw_aarcl001", ResType::UTI);
        let mut h = pictured_blueprint(&root, &dir, item, "Appearance", size);
        let s = &mut h.state_mut().settings;
        (s.ui_scale, s.armor_race, s.armor_phenotype) = (Some(zoom), Some(5), 2);
        (s.right_dock_width, s.armor_on_woman) = (Some(280), true);
        let edit = mg_edit::Edit::SetField {
            key: ResKey::parse(item.0, item.1).unwrap(),
            path: mg_edit::GffPath::root(),
            label: "ArmorPart_Torso".into(),
            value: Some(mg_gff::Value::Byte(255)),
        };
        let command = mg_edit::Command::new("torso", vec![edit]);
        h.state_mut().actions.push(mg_ui::Action::Apply(command));
        h.run_steps(60);
        shoot(&mut h, &dir, &format!("worn-layout-{name}"));
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        h.run_steps(20);
        h.state_mut().options.as_mut().unwrap().page = mg_ui::OptionsPage::General;
        h.run_steps(20);
        h.get_by_label("Show armor and cloaks on a woman").scroll_to_me();
        h.run_steps(20);
        shoot(&mut h, &dir, &format!("worn-options-{name}"));
    }
}

/// Armor's icons in an inventory and its pictures in the palette, on a
/// man and with Options' Show armor and cloaks on a woman
/// (`shown-on-{man,woman}-{inventory,palette}.png`).
#[test]
#[ignore]
fn shown_on_a_woman() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let size = egui::vec2(1200.0, 800.0);
    {
        let mut h =
            pictured_blueprint(&root, &dir, ("nw_bandit001", ResType::UTC), "Inventory", size);
        h.state_mut().settings.no_inventory_warning = true;
        h.run_steps(4);
        for woman in [false, true] {
            h.state_mut().settings.armor_on_woman = woman;
            h.run_steps(6);
            let on = if woman { "woman" } else { "man" };
            shoot(&mut h, &dir, &format!("shown-on-{on}-inventory"));
        }
    }
    let mut h = pictured_blueprint(&root, &dir, ("nw_aarcl001", ResType::UTI), "General", size);
    h.run_steps(2);
    // (The palette alone: the item's window closed.)
    let item = mg_ui::Tab::Blueprint(ResKey::parse("nw_aarcl001", ResType::UTI).unwrap());
    let tab = h.state().dock.find_tab(&item).unwrap();
    h.state_mut().dock.remove_tab(tab);
    {
        let app = h.state_mut();
        app.settings.palette_gallery = true;
        app.palette.kind = mg_module::palette::BlueprintKind::Item;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.palette.filter = "nw_aarcl0".into();
        show_palette(app);
    }
    for woman in [false, true] {
        h.state_mut().settings.armor_on_woman = woman;
        h.run_steps(60);
        let on = if woman { "woman" } else { "man" };
        shoot(&mut h, &dir, &format!("shown-on-{on}-palette"));
    }
}

/// A creature's Appearance list, opened: at the appearance it has, its
/// Filter field above the rows.
#[test]
#[ignore]
fn appearance_list_opened() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.palette_dock = false;
    let utc = ResKey::parse("m1q1faribeth", ResType::UTC).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(utc)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 700.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    // (The lists of the Basic page in order: the appearance's is the one
    // whose value is an appearance's name.)
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.contains("Aribeth")))
        .map(|n| n.rect().center())
        .expect("the Appearance dropdown");
    h.hover_at(at);
    h.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(4);
    shoot(&mut h, &dir, "appearance-list-opened");
}

/// A potion's Cast Spell property, its Sub-Property list opened: the
/// hundreds of spells of iprp_spells, by name, with a Filter field above.
#[test]
#[ignore]
fn cast_spell_subtypes_opened() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let (name, t) = ("nw_it_mpotion001", ResType::UTI);
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named(name, t).unwrap().into_owned();
    let mut m = mg_module::Module::new();
    m.set(ResKey::parse(name, t).unwrap(), data);
    let path = dir.join(format!("{name}.mod"));
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    let key = ResKey::parse(name, t).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    apart(&h, "Properties").click();
    h.run_steps(3);
    // The assigned property, chosen: its parameters show under it.
    h.get_all_by_label_contains("Cure Light Wounds").last().unwrap().click();
    h.run_steps(3);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.contains("Cure Light Wounds")))
        .map(|n| n.rect().center())
        .expect("the Sub-Property dropdown");
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(4);
    shoot(&mut h, &dir, "cast-spell-subtypes-opened");
}

/// The model beside the fields, in a window wide enough for both.
#[test]
#[ignore]
fn model_beside_the_fields() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-model-beside");
    for (name, t, page) in [
        ("plc_chest1", ResType::UTP, "Basic"),
        ("nw_door_ttr_01", ResType::UTD, "Basic"),
        ("nw_wswmls010", ResType::UTI, "Appearance"),
    ] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named(name, t).unwrap().into_owned();
        let mut m = mg_module::Module::new();
        m.set(ResKey::parse(name, t).unwrap(), data);
        let path = dir.join(format!("{name}.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        let key = ResKey::parse(name, t).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1500.0, 860.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
        h.run();
        shoot(&mut h, &dir, &format!("{name}-{}", page.to_lowercase()));
    }
}

/// The icons the interface uses (the toolbars', the area view's and the
/// palettes'), as they are drawn.
#[test]
#[ignore]
fn glyphs() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-glyphs");
    let app = Moonglow::new(None, Box::new(NoDialogs::default()));
    let mut h = Harness::builder().with_size(egui::vec2(700.0, 200.0)).wgpu().build_ui_state(
        |ui, app: &mut Moonglow| {
            // (The application's fonts.)
            app.ui(ui);
            egui::Window::new("glyphs").fixed_pos([20.0, 60.0]).show(ui.ctx(), |ui| {
                use mg_uikit::Icon as I;
                // (The area view's and the palettes': the same commands' icons as
                // the symbols they replaced.)
                let row = |ui: &mut egui::Ui, icons: &[I]| {
                    ui.horizontal(|ui| {
                        for icon in icons {
                            mg_uikit::icon(ui, *icon);
                        }
                    });
                };
                row(
                    ui,
                    &[
                        I::Animations,
                        I::Lightbulb,
                        I::SoundRanges,
                        I::AlignGuides,
                        I::ChevronRight,
                        I::ChevronDown,
                        I::Prefab,
                        I::Palette,
                        I::Compile,
                        I::Tile,
                        I::Eraser,
                        I::Terrain,
                        I::Sparkles,
                        I::ChevronRight,
                        I::ChevronLeft,
                        I::Restart,
                        I::Start,
                        I::Moon,
                        I::Fog,
                        I::Grid,
                        I::Ambient,
                        I::Music,
                        I::Walkmesh,
                        I::SelectTiles,
                        I::Module,
                        I::Camera,
                    ],
                );
                // (The main toolbar's and the rest of the area view's.)
                row(
                    ui,
                    &[
                        I::New,
                        I::Open,
                        I::Save,
                        I::Undo,
                        I::Redo,
                        I::Area,
                        I::Find,
                        I::PanelRight,
                        I::Check,
                        I::Speaker,
                        I::Grass,
                        I::Shaders,
                        I::Paint,
                        I::Creature,
                        I::Door,
                        I::Encounter,
                        I::Item,
                        I::Placeable,
                        I::Sound,
                        I::Store,
                        I::Trigger,
                        I::Waypoint,
                    ],
                );
            });
        },
        app,
    );
    h.run();
    h.run();
    shoot(&mut h, &dir, "glyphs");
}

/// A creature's Inventory page: Aurora's Options (Selected Item,
/// Dropable, Pickpocketable) under the palette, before an item is
/// selected and with two selected (a builder could not find them).
#[test]
#[ignore]
fn creature_inventory_options() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let (name, t) = ("nw_bandit001", ResType::UTC);
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_inventory_warning = true;
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named(name, t).unwrap().into_owned();
    let mut m = mg_module::Module::new();
    m.set(ResKey::parse(name, t).unwrap(), data);
    let path = dir.join(format!("{name}-options.mod"));
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    let key = ResKey::parse(name, t).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Inventory");
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 60.0), (1150.0, 720.0));
    shoot(&mut h, &dir, "creature-inventory-options");
    let image = egui::accesskit::Role::Image;
    let pick = |h: &mut Harness<'_, Moonglow>, label: &str, ctrl: bool| {
        let node = h.get_all_by_label(label).find(|n| n.accesskit_node().role() != image).unwrap();
        if ctrl {
            node.click_modifiers(egui::Modifiers::COMMAND);
        } else {
            node.click();
        }
    };
    pick(&mut h, "Padded Armor", false);
    h.run_steps(2);
    h.get_by_label("Dropable").click();
    h.run_steps(2);
    // And the sword with it: Dropable mixed.
    pick(&mut h, "Longsword", true);
    h.run_steps(2);
    shoot(&mut h, &dir, "creature-inventory-options-selected");
}

/// Several items carried at once: a creature's armor, sword and a potion
/// of its backpack selected (Ctrl) and dragged, the count beside the
/// pointer (`inventory-several-dragged.png`); a chest's rows selected
/// two at a time (`inventory-several-chest.png`).
#[test]
#[ignore]
fn inventory_several_carried() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_inventory_warning = true;
    let game = app.game.as_deref().unwrap();
    let entry = |id: u32, r: &str| {
        let mut s = mg_gff::Struct::new(id);
        s.set("InventoryRes", mg_gff::Value::resref(mg_core::ResRef::from_str(r).unwrap()));
        s.set("Repos_PosX", mg_gff::Value::Word(id as u16));
        s.set("Repos_Posy", mg_gff::Value::Word(0));
        s
    };
    let read = |name: &str, t: ResType| {
        mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap()
    };
    let mut bandit = read("nw_bandit001", ResType::UTC);
    let pack = vec![entry(0, "nw_it_mpotion001"), entry(1, "nw_it_torch001")];
    bandit.root.set("ItemList", mg_gff::Value::List(pack));
    let mut chest = read("plc_chest1", ResType::UTP);
    let held = ["nw_wswls001", "nw_it_mpotion001", "nw_it_torch001", "nw_wswdg001"];
    let held = held.iter().enumerate().map(|(i, r)| entry(i as u32, r)).collect();
    chest.root.set("HasInventory", mg_gff::Value::Byte(1));
    chest.root.set("ItemList", mg_gff::Value::List(held));
    let mut m = mg_module::Module::new();
    let (utc, utp) = (
        ResKey::parse("nw_bandit001", ResType::UTC).unwrap(),
        ResKey::parse("plc_chest1", ResType::UTP).unwrap(),
    );
    m.set_gff(utc, &bandit).unwrap();
    m.set_gff(utp, &chest).unwrap();
    let path = dir.join("inventory-several.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    for key in [utc, utp] {
        app.blueprint_pages.insert((key, GffPath::root()), "Inventory");
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(1500.0, 1300.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    settle(&mut h);
    // (Each in a window of its own, side by side.)
    let windows = [(utc, (10.0, 40.0), (900.0, 1240.0)), (utp, (920.0, 40.0), (570.0, 740.0))];
    for (key, at, size) in windows {
        let dock = &mut h.state_mut().dock;
        let found = dock.find_tab(&mg_ui::Tab::Blueprint(key)).unwrap();
        let tab = dock.remove_tab(found).unwrap();
        let surface = dock.add_window(vec![tab]);
        let w = dock.get_window_state_mut(surface).unwrap();
        w.set_position(egui::pos2(at.0, at.1)).set_size(egui::vec2(size.0, size.1));
    }
    settle(&mut h);
    for (key, at, size) in windows {
        place(&mut h, &mg_ui::Tab::Blueprint(key), at, size);
    }
    settle(&mut h);
    // A row's name (not its icon) in the window at the left or the right.
    let row = |h: &Harness<'_, Moonglow>, label: &str, right: bool| -> egui::Pos2 {
        h.query_all_by_label(label)
            .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .map(|n| n.rect())
            .filter(|r| (r.left() > 915.0) == right && r.width() > 80.0)
            .min_by(|a, b| a.top().total_cmp(&b.top()))
            .unwrap_or_else(|| panic!("no {label}"))
            .center()
    };
    let click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2, modifiers: egui::Modifiers| {
        h.hover_at(at);
        for pressed in [true, false] {
            let button = egui::PointerButton::Primary;
            let e = egui::Event::PointerButton { pos: at, button, pressed, modifiers };
            h.event_modifiers(e, modifiers);
        }
        h.run_steps(2);
    };
    let at = row(&h, "Padded Armor", false);
    click(&mut h, at, egui::Modifiers::NONE);
    let at = row(&h, "Longsword", false);
    click(&mut h, at, egui::Modifiers::COMMAND);
    let at = row(&h, "Potion of Cure Light Wounds", false);
    click(&mut h, at, egui::Modifiers::COMMAND);
    let at = row(&h, "Potion of Cure Light Wounds", true);
    click(&mut h, at, egui::Modifiers::NONE);
    let at = row(&h, "Torch", true);
    click(&mut h, at, egui::Modifiers::COMMAND);
    shoot(&mut h, &dir, "inventory-several-chest");
    // The sword dragged towards the chest, held over its list.
    let from = row(&h, "Longsword", false);
    let to = row(&h, "Dagger", true) + egui::vec2(0.0, 60.0);
    h.hover_at(from);
    h.run_steps(1);
    let button = egui::PointerButton::Primary;
    let modifiers = egui::Modifiers::NONE;
    h.event(egui::Event::PointerButton { pos: from, button, pressed: true, modifiers });
    h.run_steps(1);
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
        h.run_steps(1);
    }
    shoot(&mut h, &dir, "inventory-several-dragged");
}

/// A creature's Inventory page with what the game takes off it marked: a
/// commoner (no proficiency) with a cloak limited to bards, sorcerers and
/// wizards, a longsword and a club, the cloak's tip saying why
/// (`creature-inventory-worn-off.png`, and `-tip` with the pointer on the
/// cloak).
#[test]
#[ignore]
fn creature_inventory_worn_off() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_inventory_warning = true;
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named("nw_commale", ResType::UTC).unwrap();
    let mut utc = mg_gff::Gff::read(&data).unwrap();
    let slot = |bit: u32, resref: &str| {
        let mut s = mg_gff::Struct::new(bit);
        s.set("EquippedRes", mg_gff::Value::resref(mg_core::ResRef::from_str(resref).unwrap()));
        s
    };
    let worn =
        vec![slot(0x10, "nw_wswls001"), slot(0x20, "nw_wblcl001"), slot(0x40, "nw_aarcl013")];
    utc.root.set("Equip_ItemList", mg_gff::Value::List(worn));
    let key = ResKey::parse("mg_commoner", ResType::UTC).unwrap();
    let mut m = mg_module::Module::new();
    m.set_gff(key, &utc).unwrap();
    let path = dir.join("mg_commoner-worn-off.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    mg_uikit::record_icons(&h.ctx);
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Inventory");
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 60.0), (1150.0, 720.0));
    h.run_steps(3);
    shoot(&mut h, &dir, "creature-inventory-worn-off");
    // (The last marked with a warning: the cloak's slot comes after the weapons'.)
    let drawn = mg_uikit::icons_drawn(&h.ctx);
    let marked = |n: &egui_kittest::Node<'_>| {
        let at = n.rect().expand(1.0);
        drawn.iter().any(|(i, r)| *i == mg_uikit::Icon::Warning && at.contains_rect(*r))
    };
    let cloak = h.get_all_by_role(egui::accesskit::Role::Button).rfind(marked);
    if let Some(cloak) = cloak {
        cloak.hover();
        h.run_steps(30);
        shoot(&mut h, &dir, "creature-inventory-worn-off-tip");
    }
}

/// The Inventory pages in a window as narrow as one opens beside the
/// area (about 480 points): a placed creature's, the creature
/// blueprint's, a placed store's and a placed chest's
/// (`inventory-narrow-*.png`; `-middle` at 620, `-wide` at the window's own size). At
/// that width the slots' items once were scrolled out of sight to the
/// right (seen testing Sacha's report on 2.5.4).
#[test]
#[ignore]
fn inventory_pages_narrow() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_module::{Module, ModuleLocation};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let dir = mg_testkit::output_dir("screens");
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m: Module = new_module(&game, "Inventory", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Camp".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let read = |r: mg_core::ResRef, t: ResType| {
        let data = game.resman.get(&ResKey::new(r, t)).ok()?;
        Some(mg_gff::Gff::read(&data).ok()?.root)
    };
    let named = |name: &str, t| read(mg_core::ResRef::from_str(name).unwrap(), t).unwrap();
    let items = |r: mg_core::ResRef| read(r, ResType::UTI);
    let placing = Placing { game: &game, item: &items };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let bandit = instance(&placing, ResType::UTC, &named("nw_bandit001", ResType::UTC), at, &[]);
    let store = instance(&placing, ResType::UTM, &named("nw_storebar01", ResType::UTM), at, &[]);
    let mut chest =
        instance(&placing, ResType::UTP, &named("plc_chest1", ResType::UTP), at, &[]).unwrap();
    let mut sword = named("nw_wswls001", ResType::UTI);
    sword.set("Repos_PosX", mg_gff::Value::Word(0));
    sword.set("Repos_Posy", mg_gff::Value::Word(0));
    chest.set("HasInventory", mg_gff::Value::Byte(1));
    chest.set("ItemList", mg_gff::Value::List(vec![sword]));
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![bandit.unwrap()]));
    g.root.set("StoreList", mg_gff::Value::List(vec![store.unwrap()]));
    g.root.set("Placeable List", mg_gff::Value::List(vec![chest]));
    m.set_gff(git, &g).unwrap();
    let bandit = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    m.set(bandit, game.resman.get(&bandit).unwrap().into_owned());
    let path = mg_testkit::scratch_dir("screens-inventory-narrow").join("inventory.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let placed = |list: &str| mg_ui::Tab::Instance { area, path: GffPath::root().item(list, 0) };
    for (name, tab) in [
        ("creature", placed("Creature List")),
        ("creature-blueprint", mg_ui::Tab::Blueprint(bandit)),
        ("store", placed("StoreList")),
        ("chest", placed("Placeable List")),
    ] {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.settings.no_inventory_warning = true;
        app.open_module(&path);
        app.palette_dock = false;
        let (key, at) = match &tab {
            mg_ui::Tab::Instance { path, .. } => (git, path.clone()),
            _ => (bandit, GffPath::root()),
        };
        app.blueprint_pages.insert((key, at), "Inventory");
        app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        for (size, width) in [("narrow", 480.0), ("middle", 620.0), ("wide", 820.0)] {
            place(&mut h, &tab, (20.0, 60.0), (width, 672.0));
            h.run_steps(3);
            shoot(&mut h, &dir, &format!("inventory-{size}-{name}"));
        }
    }
}

/// A creature's Appearance page with its Scale, placed, its axes uneven
/// (`scale-placed-*.png`), and what its blueprint's says in its place
/// (`scale-blueprint-*.png`): narrow and wide, at two interface sizes.
#[test]
#[ignore]
fn creature_scale() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = mg_module::new::new_module(&game, "Scale", &mut rng).unwrap();
    let spec = mg_module::new::AreaSpec {
        name: "Camp".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = mg_module::new::add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let key = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    let data = game.resman.get(&key).unwrap().into_owned();
    let mut bandit = mg_gff::Gff::read(&data).unwrap().root;
    m.set(key, data);
    let visual =
        mg_area::VisualTransform { scale: glam::Vec3::new(1.5, 1.5, 2.0), ..Default::default() };
    bandit.set("VisTransformList", mg_area::edit::visual_transform_list(visual));
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![bandit]));
    m.set_gff(git, &g).unwrap();
    let file = mg_testkit::scratch_dir("screens-creature-scale").join("scale.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(file.clone())).unwrap();
    let path = GffPath::root().item("Creature List", 0);
    for (name, tab, at) in [
        ("placed", mg_ui::Tab::Instance { area, path: path.clone() }, (git, path)),
        ("blueprint", mg_ui::Tab::Blueprint(key), (key, GffPath::root())),
    ] {
        for (zoom, shape, size) in [
            (100, "narrow", 480.0),
            (100, "wide", 1000.0),
            (200, "narrow", 480.0),
            (200, "wide", 1000.0),
        ] {
            let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
            app.open_module(&file);
            app.palette_dock = false;
            app.blueprint_pages.insert(at.clone(), "Appearance");
            app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
            let scale = f32::from(zoom) / 100.0;
            let mut h = Harness::builder()
                .with_size(egui::vec2(1100.0, 800.0) * scale)
                .wgpu()
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            h.state_mut().settings.ui_scale = Some(zoom);
            h.run_steps(20);
            place(&mut h, &tab, (20.0, 60.0), (size, 672.0));
            h.run_steps(20);
            shoot(&mut h, &dir, &format!("scale-{name}-{shape}-{zoom}"));
        }
    }
}

/// A placed placeable's Properties with its Scale: its three axes alike
/// (`scale-axes-locked-*.png`) and unequal (`scale-axes-unlocked-*.png`),
/// narrow and wide, at two interface sizes.
#[test]
#[ignore]
fn placeable_scale() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = mg_module::new::new_module(&game, "Scale", &mut rng).unwrap();
    let spec = mg_module::new::AreaSpec {
        name: "Camp".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = mg_module::new::add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let data = game.resman.get(&key).unwrap().into_owned();
    let mut chest = mg_gff::Gff::read(&data).unwrap().root;
    chest.set("Static", mg_gff::Value::Byte(0));
    let items = [glam::Vec3::splat(1.5), glam::Vec3::new(1.5, 1.0, 2.25)].map(|scale| {
        let visual = mg_area::VisualTransform { scale, ..Default::default() };
        let mut s = chest.clone();
        s.set("VisTransformList", mg_area::edit::visual_transform_list(visual));
        s
    });
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Placeable List", mg_gff::Value::List(items.into()));
    m.set_gff(git, &g).unwrap();
    let file = mg_testkit::scratch_dir("screens-placeable-scale").join("scale.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(file.clone())).unwrap();
    for (i, state) in ["locked", "unlocked"].into_iter().enumerate() {
        let path = GffPath::root().item("Placeable List", i);
        let tab = mg_ui::Tab::Instance { area, path: path.clone() };
        for (zoom, shape, size) in
            [(100, "narrow", 360.0), (100, "wide", 760.0), (200, "narrow", 360.0)]
        {
            let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
            app.open_module(&file);
            app.palette_dock = false;
            app.blueprint_pages.insert((git, path.clone()), "Basic");
            app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
            let scale = f32::from(zoom) / 100.0;
            let mut h = Harness::builder()
                .with_size(egui::vec2(820.0, 800.0) * scale)
                .wgpu()
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            h.state_mut().settings.ui_scale = Some(zoom);
            h.run_steps(20);
            place(&mut h, &tab, (20.0, 60.0), (size, 672.0));
            h.run_steps(20);
            shoot(&mut h, &dir, &format!("scale-axes-{state}-{shape}-{zoom}"));
        }
    }
}

/// A cleric's Classes page in windows narrow and wide: its two domain
/// pickers in reach, not at (or past) the window's edge.
#[test]
#[ignore]
fn classes_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse("nw_mumcleric", ResType::UTC).unwrap();
    let mut m = mg_module::Module::new();
    m.set(key, game.resman.get(&key).unwrap().into_owned());
    let path = mg_testkit::scratch_dir("screens-classes-narrow").join("classes.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    app.blueprint_pages.insert((key, GffPath::root()), "Classes");
    let tab = mg_ui::Tab::Blueprint(key);
    app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    for (size, width) in [("narrow", 480.0), ("middle", 620.0), ("wide", 900.0)] {
        place(&mut h, &tab, (20.0, 60.0), (width, 600.0));
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("classes-{size}"));
    }
}

/// The Appearance Gallery opened for a chest whose appearance is two
/// thirds down placeables.2da: scrolled to it, its picture at the top
/// (GitHub issue 32).
#[test]
#[ignore]
fn gallery_far_appearance() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let cols = mg_rules::ChoiceColumns { name: Some("StrRef"), label: Some("Label") };
    let all = game.choices("placeables", cols).unwrap();
    let far = all[all.len() * 2 / 3].clone();
    let mut g = mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap();
    g.root.set("Appearance", mg_gff::Value::Dword(far.row as u32));
    let mut m = mg_module::Module::new();
    m.set(key, g.to_bytes().unwrap());
    let path = mg_testkit::scratch_dir("screens-gallery-far").join("gallery.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Gallery…").click();
    for _ in 0..200 {
        if h.try_run().is_ok() {
            break;
        }
    }
    shoot(&mut h, &dir, "gallery-far-appearance");
}

/// The Appearance Gallery's Doors (the game's genericdoors.2da) with Hide
/// rows with no model on, as by default: the check box and the count of
/// those hidden in the header (`gallery-hide-no-model`), then off
/// (`gallery-show-no-model`).
#[test]
#[ignore]
fn gallery_hide_no_model() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let install = GameInstall::new(&root, None, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.palette_dock = false;
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    app.actions.push(mg_ui::Action::PlaceableGallery);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    let rest = |h: &mut Harness<'_, Moonglow>| {
        for _ in 0..400 {
            if h.try_run().is_ok() {
                break;
            }
        }
    };
    rest(&mut h);
    let g = h.state_mut().placeable_gallery.get_or_insert_with(Default::default);
    (g.kind, g.filter) = (mg_ui::appearance_gallery::Kind::Door, String::new());
    rest(&mut h);
    shoot(&mut h, &dir, "gallery-hide-no-model");
    h.state_mut().settings.show_rows_without_model = true;
    rest(&mut h);
    shoot(&mut h, &dir, "gallery-show-no-model");
}

/// A game blueprint viewed: its Tag field clicked and typed in (nothing
/// taken), and a store's inventory viewed, its Find typed in (taken).
#[test]
#[ignore]
fn viewed_blueprint_typing() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let path = mg_testkit::scratch_dir("screens-viewed").join("viewed.mod");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    for (name, t, page) in
        [("nw_waypoint001", ResType::UTW, "Basic"), ("nw_storebar01", ResType::UTM, "Inventory")]
    {
        let key = ResKey::parse(name, t).unwrap();
        {
            let app = h.state_mut();
            let data = app.game.as_ref().unwrap().resman.get(&key).unwrap().into_owned();
            app.ws.as_mut().unwrap().view(key, mg_gff::Gff::read(&data).unwrap());
            app.blueprint_pages.insert((key, GffPath::root()), page);
            app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        }
        h.run_steps(3);
        if t == ResType::UTW {
            h.get_all_by_value("NW_WAYPOINT001").next().unwrap().click();
        } else {
            let find =
                |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
            h.get_all(egui_kittest::kittest::by().predicate(find)).last().unwrap().click();
        }
        h.run_steps(2);
        h.event(egui::Event::Text("torch".into()));
        shoot(&mut h, &dir, &format!("viewed-{name}-typed"));
        let tab = h.state().dock.find_tab(&mg_ui::Tab::Blueprint(key)).unwrap();
        h.state_mut().dock.remove_tab(tab);
        h.run_steps(2);
    }
}

/// Blueprints edited together, "≠" before each field they differ in:
/// two chests (a name, an appearance, hit points, a conversation, No
/// Interrupt, a cursor) and two sounds (rows of choices from the page's
/// edge).
#[test]
#[ignore]
fn mixed_marks() {
    use mg_gff::Value;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    for (name, t, pages) in [
        ("plc_chest1", ResType::UTP, &["Basic", "Advanced", "Visuals"][..]),
        ("animalcriesday", ResType::UTS, &["Basic", "Positioning", "Advanced"][..]),
    ] {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        let game = app.game.as_deref().unwrap();
        let base = mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
        let mut other = base.clone();
        let text = mg_core::LocString::from_text(
            mg_core::Language::ENGLISH,
            mg_core::Gender::Male,
            "Another One",
        );
        for label in ["LocName", "LocalizedName"] {
            if other.root.get(label).is_some() {
                other.root.set(label, Value::LocString(text.clone()));
            }
        }
        if t == ResType::UTP {
            other.root.set("Appearance", Value::Dword(8));
            other.root.set("HP", Value::Short(99));
            other
                .root
                .set("Conversation", Value::resref(mg_core::ResRef::from_str("mg_talk").unwrap()));
            other.root.set("Interruptable", Value::Byte(1));
            let mut misc = mg_gff::Struct::new(8);
            misc.set("MouseCursor", Value::Int(25));
            other.root.set("MiscVisuals", Value::Struct(misc));
        } else {
            other.root.set("Times", Value::Byte(1));
            other
                .root
                .set("Random", Value::Byte(1 - base.root.integer("Random").unwrap_or(0) as u8));
            other.root.set(
                "Positional",
                Value::Byte(1 - base.root.integer("Positional").unwrap_or(0) as u8),
            );
        }
        let keys: Vec<ResKey> =
            ["mg_a", "mg_b"].iter().map(|n| ResKey::parse(n, t).unwrap()).collect();
        let mut m = mg_module::Module::new();
        m.set(keys[0], base.to_bytes().unwrap());
        m.set(keys[1], other.to_bytes().unwrap());
        let path = mg_testkit::scratch_dir("screens-mixed-marks").join(format!("{name}.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        app.palette_dock = false;
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprints(keys.clone())));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        for page in pages {
            h.state_mut().blueprint_pages.insert((keys[0], GffPath::root()), page);
            let page_name = page.to_lowercase();
            shoot(&mut h, &dir, &format!("mixed-{name}-{page_name}"));
        }
    }
}

/// A change made to three copies of a blueprint of the game's, the copy's
/// place given.
type Tweak = fn(usize, &mut mg_gff::Struct);

/// The list pages of three blueprints edited together
/// (`docs/lists-together-proposal.md`): entries some have marked "≠ n
/// of 3", values that differ marked ≠.
#[test]
#[ignore]
fn lists_together() {
    use mg_gff::{Struct, Value};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let feats: Tweak = |i, c| {
        let mut list = c.list("FeatList").unwrap_or(&[]).to_vec();
        match i {
            1 => {
                let mut f = Struct::new(1);
                f.set("Feat", Value::Word(0));
                list.push(f);
            }
            2 => {
                list.remove(0);
            }
            _ => {}
        }
        c.set("FeatList", Value::List(list));
    };
    let skills: Tweak = |i, c| {
        let mut list = c.list("SkillList").unwrap_or(&[]).to_vec();
        if i == 1 {
            list[5].set("Rank", Value::Byte(9));
        } else if i == 2 {
            list.truncate(2);
        }
        c.set("SkillList", Value::List(list));
    };
    let abilities: Tweak = |i, c| {
        let mut a = Struct::new(4);
        a.set("Spell", Value::Word(58));
        a.set("SpellCasterLevel", Value::Byte(5));
        a.set("SpellFlags", Value::Byte(1));
        let mut b = a.clone();
        b.set("Spell", Value::Word(25));
        let list = match i {
            0 => vec![a.clone(), a, b],
            1 => vec![a.clone(), a.clone(), a],
            _ => vec![b],
        };
        c.set("SpecAbilityList", Value::List(list));
    };
    let creatures: Tweak = |i, e| {
        let mut list = e.list("CreatureList").unwrap_or(&[]).to_vec();
        match i {
            1 => {
                let mut c = Struct::new(0);
                c.set("Appearance", Value::Int(4));
                c.set("CR", Value::Float(1.0));
                c.set("ResRef", Value::resref(mg_core::ResRef::from_str("nw_bandit001").unwrap()));
                c.set("SingleSpawn", Value::Byte(1));
                list.push(c);
            }
            2 => list.truncate(2),
            _ => {}
        }
        e.set("CreatureList", Value::List(list));
    };
    let restrictions: Tweak = |i, s| {
        let entry = |row: i32| {
            let mut e = Struct::new(97869);
            e.set("BaseItem", Value::Int(row));
            e
        };
        let (not, only) = match i {
            0 => (vec![entry(15), entry(16)], vec![]),
            1 => (vec![entry(15), entry(1)], vec![]),
            _ => (vec![], vec![entry(1)]),
        };
        s.set("WillNotBuy", Value::List(not));
        s.set("WillOnlyBuy", Value::List(only));
    };
    let classes: Tweak = |i, c| {
        let class = |row: i32, level: i16| {
            let mut e = Struct::new(2);
            e.set("Class", Value::Int(row));
            e.set("ClassLevel", Value::Short(level));
            e
        };
        let list = match i {
            0 => vec![class(4, 3), class(2, 2)],
            1 => vec![class(4, 5), class(8, 2)],
            _ => vec![class(8, 1), class(2, 2)],
        };
        c.set("ClassList", Value::List(list));
    };
    let spells: Tweak = |i, c| {
        let mut list = c.list("ClassList").unwrap().to_vec();
        let at = list.iter().position(|e| e.integer("Class") == Some(9)).unwrap();
        match i {
            1 => {
                let mut known = list[at].list("KnownList0").unwrap().to_vec();
                known.remove(0);
                list[at].set("KnownList0", Value::List(known));
            }
            2 => list[at].set("Class", Value::Int(4)),
            _ => {}
        }
        c.set("ClassList", Value::List(list));
    };
    let chest: Tweak = |i, p| {
        let held = |r: &str, x: u16| {
            let mut s = Struct::new(u32::from(x));
            s.set("InventoryRes", Value::resref(mg_core::ResRef::from_str(r).unwrap()));
            s.set("Repos_PosX", Value::Word(x));
            s.set("Repos_Posy", Value::Word(0));
            s
        };
        p.set("HasInventory", Value::Byte(1));
        let items = match i {
            0 => vec![held("nw_wswls001", 0), held("nw_it_gem001", 2)],
            1 => vec![held("nw_wswls001", 0), held("nw_wswls001", 2), held("nw_it_torch001", 4)],
            _ => vec![held("nw_it_gem001", 0)],
        };
        p.set("ItemList", Value::List(items));
    };
    let bandits: Tweak = |i, c| {
        if i == 2 {
            c.set("Equip_ItemList", Value::List(Vec::new()));
        }
    };
    let stores: Tweak = |i, s| {
        if i == 1 {
            s.set("StoreList", Value::List(Vec::new()));
        }
    };
    let cases: [(&str, ResType, &str, Tweak); 10] = [
        ("plc_chest1", ResType::UTP, "Inventory", chest),
        ("nw_bandit001", ResType::UTC, "Inventory", bandits),
        ("nw_storebar01", ResType::UTM, "Inventory", stores),
        ("nw_bandit001", ResType::UTC, "Skills", skills),
        ("nw_bandit001", ResType::UTC, "Feats", feats),
        ("nw_bandit001", ResType::UTC, "Special Abilities", abilities),
        ("nw_verminbeet", ResType::UTE, "Creature List", creatures),
        ("nw_storebar01", ResType::UTM, "Restrictions", restrictions),
        ("nw_bandit001", ResType::UTC, "Classes", classes),
        ("db_tanarukk_do", ResType::UTC, "Spells", spells),
    ];
    for (name, t, page, tweak) in cases {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        let game = app.game.as_deref().unwrap();
        let base = mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
        let keys: Vec<ResKey> =
            ["mg_a", "mg_b", "mg_c"].iter().map(|n| ResKey::parse(n, t).unwrap()).collect();
        let mut m = mg_module::Module::new();
        for (i, k) in keys.iter().enumerate() {
            let mut g = base.clone();
            tweak(i, &mut g.root);
            m.set(*k, g.to_bytes().unwrap());
        }
        let slug = format!("{}-{}", page.to_lowercase().replace(' ', "-"), t.extension().unwrap());
        let path = mg_testkit::scratch_dir("screens-lists-together").join(format!("{slug}.mod"));
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        app.open_module(&path);
        app.palette_dock = false;
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprints(keys.clone())));
        app.blueprint_pages.insert((keys[0], GffPath::root()), page);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 800.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        shoot(&mut h, &dir, &format!("together-{slug}"));
    }
}

#[test]
#[ignore]
fn store_chosen_item() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let (name, t) = ("nw_storebar01", ResType::UTM);
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named(name, t).unwrap().into_owned();
    // A magic armor: statistics and properties.
    let armor = game.resman.get_named("nw_maarcl002", ResType::UTI).unwrap();
    let armor = mg_gff::Gff::read(&armor).unwrap().root;
    let armor = game.locstring(armor.locstring("LocalizedName").unwrap()).unwrap();
    let mut m = mg_module::Module::new();
    m.set(ResKey::parse(name, t).unwrap(), data);
    let path = dir.join(format!("{name}-chosen.mod"));
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    let key = ResKey::parse(name, t).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Inventory");
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 60.0), (1150.0, 800.0));
    h.run_steps(3);
    let by_hint = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get(egui_kittest::kittest::by().predicate(by_hint)).click();
    h.run_steps(2);
    h.get(egui_kittest::kittest::by().predicate(by_hint)).type_text("nw_maarcl002");
    h.run_steps(3);
    let row = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::Button && n.label().as_deref() == Some(armor.as_str())
    };
    h.get(egui_kittest::kittest::by().predicate(row)).click();
    shoot(&mut h, &dir, "store-chosen-item");
    // Added, on the Armor page beside the bar's potions.
    h.get_by_label("Add Item").click();
    shoot(&mut h, &dir, "store-armor-added");
}

/// A store page of 300 of the game's items (every kind: tall, wide and
/// small icons), scrolled down a little at a time with the wheel, then
/// to its end (`store-scrolled-{top,middle,end}.png`).
#[test]
#[ignore]
fn store_scrolled() {
    use mg_gff::{Struct, Value};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let (name, t) = ("nw_storebar01", ResType::UTM);
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let mut store = mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
    let mut items = game.resman.list(ResType::UTI);
    items.sort();
    let entries: Vec<Struct> = (items.iter().step_by(items.len() / 300).take(300).enumerate())
        .map(|(i, r)| {
            let mut s = Struct::new(i as u32);
            s.set("InventoryRes", Value::resref(*r));
            s.set("Repos_PosX", Value::Word((i % 10) as u16));
            s.set("Repos_Posy", Value::Word((i / 10) as u16));
            s.set("Infinite", Value::Byte(0));
            s
        })
        .collect();
    let mut page = Struct::new(4);
    page.set("ItemList", Value::List(entries));
    store.root.set("StoreList", Value::List(vec![page]));
    let mut m = mg_module::Module::new();
    let key = ResKey::parse(name, t).unwrap();
    m.set_gff(key, &store).unwrap();
    let path = mg_testkit::scratch_dir("screens-store-scrolled").join("store.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Inventory");
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 60.0), (1150.0, 800.0));
    h.run_steps(3);
    shoot(&mut h, &dir, "store-scrolled-top");
    let at = h.get_all_by_label("Remove").next().unwrap().rect().center() - egui::vec2(200.0, 0.0);
    h.hover_at(at);
    let wheel = |h: &mut Harness<'_, Moonglow>, dy: f32| {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, dy),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(20);
    };
    for _ in 0..30 {
        wheel(&mut h, -400.0);
    }
    shoot(&mut h, &dir, "store-scrolled-middle");
    wheel(&mut h, -1_000_000.0);
    shoot(&mut h, &dir, "store-scrolled-end");
}

#[test]
#[ignore]
fn user_manual() {
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::{NodeT, Queryable};
    let dir = mg_testkit::scratch_dir("screens-manual");
    let app = Moonglow::new(None, Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Manual));
    shoot(&mut h, &dir, "manual-contents");
    let listed =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Button;
    h.get_all_by_label("Areas").find(|n| listed(n)).unwrap().click();
    shoot(&mut h, &dir, "manual-areas");
    // A table wider than the page, its cells wrapped.
    h.get_by_label("The camera").scroll_to_me();
    shoot(&mut h, &dir, "manual-areas-camera");
    h.get_all_by_label("Coming from Aurora").find(|n| listed(n)).unwrap().click();
    shoot(&mut h, &dir, "manual-coming-from-aurora");
    // A chapter's picture, built in as the chapters are.
    h.get_all_by_label("Modules").find(|n| listed(n)).unwrap().click();
    h.run();
    h.get_by_label("A table's description").scroll_to_me();
    shoot(&mut h, &dir, "manual-modules-picture");
    // A link to a heading of another chapter: the chapter, at the heading.
    h.get_all_by_label("The main window").rfind(|n| listed(n)).unwrap().click();
    h.run();
    h.get_by_label("whose each area is").scroll_to_me();
    h.run();
    h.get_by_label("whose each area is").click();
    // (Until it has scrolled there.)
    h.run();
    shoot(&mut h, &dir, "manual-link-to-a-heading");
    // (The menu bar has a Plugins too: the chapter is the later one.)
    for (chapter, shot) in [
        ("The main window", "manual-main-window"),
        ("Plugins", "manual-plugins"),
        ("Writing plugins", "manual-writing-plugins"),
        ("Plugin API reference", "manual-plugin-api"),
    ] {
        h.get_all_by_label(chapter).rfind(|n| listed(n)).unwrap().click();
        shoot(&mut h, &dir, shot);
    }
    h.state_mut().about = true;
    shoot(&mut h, &dir, "about");
}

/// The update notice under the toolbar, Help › Check for Updates… (newer,
/// and on a copy Scoop updates) and Options › Updates (on, and on a
/// Flatpak's copy). The answers are canned: no network.
#[test]
#[ignore]
fn update_notice_and_options() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let answer = |tag: &str| {
        format!(
            r#"{{"tag_name":"{tag}","html_url":"https://github.com/jadzziaa/moonglow-toolset/releases/tag/{tag}","draft":false,"prerelease":false}}"#
        )
    };
    let newer = answer("v2.5.0");
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.updates.http = Some(mg_update::http::from_fn(move |_| Ok(newer.clone().into_bytes())));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    shoot(&mut h, &dir, "update-notice");
    mg_ui::updates::check_now(h.state_mut());
    shoot(&mut h, &dir, "update-check-newer");
    h.state_mut().updates.kind = mg_update::Kind::Managed(mg_update::Installer::Scoop);
    h.get_by_label("Check Again").click();
    shoot(&mut h, &dir, "update-check-scoop");
    h.state_mut().updates.window = false;
    h.state_mut().settings.update_skipped = Some("2.4.9".into());
    h.state_mut().updates.kind = mg_update::Kind::Other;
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("Updates").click();
    shoot(&mut h, &dir, "options-updates");
    h.state_mut().updates.kind = mg_update::Kind::Managed(mg_update::Installer::Flatpak);
    shoot(&mut h, &dir, "options-updates-flatpak");
}

/// Installing an update from the app: the window with the release's notes,
/// opened by the check itself (a builder's ask), a download under way, the
/// restart asked once it is installed, a refusal (another key signed it)
/// and Options › Updates' switches. The release is served on 127.0.0.1 and
/// the AppImage replaced is a scratch copy: no network, nothing of the
/// owner's install.
#[test]
#[ignore]
fn update_install() {
    use mg_update::serve::{Published, Reply, Server, signed};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-update-install");
    let key = mg_testkit::signing::TestKey::new();
    let notes = "## What's new\n\n- **Updates install from the app**: Help › Check for Updates… \
                 downloads this system's package, verifies its checksum and signature, and \
                 installs it.\n- Options › Updates: *Install updates automatically* and \
                 *Include pre-releases*.\n\n## Fixes\n\n- A module's tabs open again where \
                 they were.";
    let name = format!("Moonglow-3.3.0-{}.AppImage", std::env::consts::ARCH);
    let body: Vec<u8> = (0..40_000_000u32).map(|i| (i % 251) as u8).collect();
    let serve = |signer: &mg_testkit::signing::TestKey| {
        let server = Server::start();
        let published = Published {
            tag: "v3.3.0".into(),
            prerelease: false,
            notes: notes.into(),
            files: signed(signer, "v3.3.0", &[(name.as_str(), &body)]),
        };
        published.put_files(&server);
        server.put("/latest", Reply::Body(published.json(&server).to_string().into_bytes()));
        server
    };
    let app_for = |server: &Server, key: Option<mg_update::PublicKey>| {
        let image = scratch.join("Moonglow-3.2.0-x86_64.AppImage");
        std::fs::write(&image, b"old").unwrap();
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.updates.http = Some(Arc::new(mg_update::http::Client::plain_http_for_tests()));
        app.updates.api = mg_update::Api::at(&server.base);
        app.updates.key = key;
        app.updates.kind = mg_update::Kind::AppImage { image, arch: std::env::consts::ARCH.into() };
        app.updates.cache = Some(scratch.join("cache"));
        Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app)
    };
    {
        let server = serve(&key);
        let mut h = app_for(&server, Some(key.public()));
        h.run();
        shoot(&mut h, &dir, "update-whats-new");
        // Half way (the server holds the rest back for a while).
        let stored = format!("/files/v3.3.0/{name}");
        server.put(
            &stored,
            Reply::Stall {
                body: body.clone(),
                sent: 17_000_000,
                wait: std::time::Duration::from_secs(3),
            },
        );
        h.state_mut().background_jobs = true;
        h.get_all_by_label("Install Now").last().unwrap().click();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while h.state().updates.getting.as_ref().is_none_or(|g| g.progress().0 < 17_000_000) {
            assert!(std::time::Instant::now() < deadline, "no progress");
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.run_steps(1);
        }
        shoot(&mut h, &dir, "update-downloading");
        while h.state().updates.getting.as_ref().is_some_and(|g| g.ready().is_none()) {
            assert!(std::time::Instant::now() < deadline, "not downloaded");
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.run_steps(1);
        }
        shoot(&mut h, &dir, "update-restart");
    }

    // Signed by another key: refused.
    let other = mg_testkit::signing::TestKey::new();
    let server = serve(&other);
    let mut h = app_for(&server, Some(key.public()));
    h.run_steps(2);
    h.get_all_by_label("Install Now").last().unwrap().click();
    shoot(&mut h, &dir, "update-refused");
    h.state_mut().updates.window = false;
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run();
    h.get_by_label("Updates").click();
    shoot(&mut h, &dir, "options-updates-install");
}

#[test]
#[ignore]
fn script_beside_the_palette_pane() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-narrow");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    m.set(ResKey::parse("hello", ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(800.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    show_palette(h.state_mut());
    h.run();
    for tab in
        [mg_ui::Tab::Manual, mg_ui::Tab::Script(ResKey::parse("hello", ResType::NSS).unwrap())]
    {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        h.run();
    }
    shoot(&mut h, &dir, "script-800");
}

#[test]
#[ignore]
fn script_editor() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    m.set(ResKey::parse("hello", ResType::NSS).unwrap(), b"void main()\n{\n\n}\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1700.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    let script = mg_ui::Tab::Script(ResKey::parse("hello", ResType::NSS).unwrap());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script));
    h.state_mut().script_tools.side = mg_ui::script_tools::SideTab::Constants;
    h.state_mut().script_tools.filter = "PROPERTY_".into();
    h.run();
    h.run();
    shoot(&mut h, &dir, "script-editor");
}

/// The script's Reference and Help where no board draws them (M4's U12):
/// As Tabs at 1280 (Reference on the right, Help switched on below the
/// text), at 2560 (the wide layout's two columns), and floating in a
/// window 600 wide (the pane at half the window).
#[test]
#[ignore]
fn script_reference_layouts() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-reference");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, b"void main()\n{\n    ActionMoveToObject(OBJECT_SELF);\n}\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let script = mg_ui::Tab::Script(key);
    for tabs in [true, false] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        if tabs {
            app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        }
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
        h.run_steps(5);
        let symbol = {
            let (_, symbols) = &h.state().script_tools.symbols[&key];
            symbols.iter().find(|s| s.name == "ActionMoveToObject").cloned()
        };
        h.state_mut().script_tools.help = symbol;
        h.run_steps(5);
        if tabs {
            shoot(&mut h, &dir, "script-reference-1280");
            h.get_by_label("Status Bar").get_by_label("Help").click();
            h.run_steps(5);
            shoot(&mut h, &dir, "script-help-1280");
            h.set_size(egui::vec2(2560.0, 1000.0));
            h.run_steps(8);
            shoot(&mut h, &dir, "script-reference-2560");
        } else {
            place(&mut h, &script, (100.0, 80.0), (600.0, 600.0));
            h.run_steps(8);
            shoot(&mut h, &dir, "script-reference-floating-600");
        }
    }
}

/// A builder's reports on 5.5.0: a script's window with its Reference
/// dragged to its least (the names cut short), its Replace Text window
/// after a search that found nothing (the footer's red note), the
/// header's Reference Pane switch at 600, and the pane hidden.
#[test]
#[ignore]
fn script_reports_5_5_0() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-5-5-0");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, b"void main()\n{\n    ActionMoveToObject(OBJECT_SELF);\n}\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let script = mg_ui::Tab::Script(key);
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    h.run_steps(5);
    place(&mut h, &script, (60.0, 60.0), (900.0, 600.0));
    h.run_steps(8);
    // (Reference's edge dragged far to the right: to its least.)
    let edge = {
        let body = h.get_by_label(mg_ui::SCRIPT_REFERENCE);
        body.get_by_role(egui::accesskit::Role::TextInput).rect().left() - 8.0
    };
    let from = egui::pos2(edge, 400.0);
    let to = from + egui::vec2(500.0, 0.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(egui::Event::PointerMoved(from));
    h.run();
    h.event(button(from, true));
    h.run();
    for i in 1..=10 {
        h.event(egui::Event::PointerMoved(from.lerp(to, i as f32 / 10.0)));
        h.run();
    }
    h.event(button(to, false));
    h.run_steps(5);
    shoot(&mut h, &dir, "script-reference-least");
    // Replace Text, a search of nothing.
    h.state_mut().script_tools.jump = Some((key, 0));
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::R);
    h.run_steps(3);
    h.state_mut().script_tools.search.find = "nowhere".into();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run_steps(5);
    shoot(&mut h, &dir, "script-replace-not-found");
    h.state_mut().script_tools.search.open = false;
    place(&mut h, &script, (60.0, 60.0), (600.0, 600.0));
    h.run_steps(8);
    shoot(&mut h, &dir, "script-header-600");
    h.state_mut().settings.hide_script_reference = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "script-reference-hidden");
}

/// M4's U12 review: the script's header with OK and Cancel at its end, As
/// Tabs at 1600 and at 420 (the header's least: Save, Compile, More, OK,
/// Cancel), and Help over the game's own functions whose documentation
/// has a list (SetCalendar), code (ActionSit) and wrapped sentences
/// (GetEnteringObject), at the Script board's 1600.
#[test]
#[ignore]
fn script_review_pictures() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-review");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, b"void main()\n{\n    ActionSit(OBJECT_SELF);\n}\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.run_steps(5);
    for name in ["SetCalendar", "ActionSit", "GetEnteringObject"] {
        let symbol = {
            let (_, symbols) = &h.state().script_tools.symbols[&key];
            symbols.iter().find(|s| s.name == name).cloned()
        };
        h.state_mut().script_tools.help = symbol;
        h.run_steps(5);
        shoot(&mut h, &dir, &format!("script-help-{name}"));
    }
    shoot(&mut h, &dir, "script-header-1600");
    h.set_size(egui::vec2(420.0, 700.0));
    h.run_steps(8);
    shoot(&mut h, &dir, "script-header-420");
}

/// The Edit menu opened from a script typed in, the module's last step
/// elsewhere: its Undo and Redo the script's, plain "Undo" and "Redo".
#[test]
#[ignore]
fn script_edit_menu_undo() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-undo");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, b"void main()\n{\n    int a;\n}\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    let other = ResKey::parse("mg_note", ResType::NSS).unwrap();
    let edit = mg_edit::Edit::SetResource { key: other, data: Some(b"void main() {}\n".to_vec()) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Earlier", vec![edit])));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.run();
    h.state_mut().script_tools.jump = Some((key, 25));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    top_menu(&h, "Edit").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "script-edit-menu-undo");
}

/// The script editor with no error and with one found as you type: the
/// error's line is there either way, so the text does not move (Jasperre's
/// report: it jumped down as an error came and went).
#[test]
#[ignore]
fn script_error_line() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-error");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let good = ResKey::parse("good", ResType::NSS).unwrap();
    let bad = ResKey::parse("bad", ResType::NSS).unwrap();
    m.set(good, b"void main()\r\n{\r\n    int n = 1;\r\n}\r\n".to_vec());
    let long = "x".repeat(300);
    let text = format!("void main()\r\n{{\r\n    int n = {long};\r\n}}\r\n");
    m.set(bad, text.into_bytes());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    for (key, name) in [(good, "script-error-none"), (bad, "script-error-shown")] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
        h.run();
        h.run();
        shoot(&mut h, &dir, name);
    }
    // A background of the builder's own (Options › Script Editor).
    h.state_mut().settings.script_style.background = Some([24, 32, 48]);
    shoot(&mut h, &dir, "script-background");
}

/// Help as `nwscript.nss` has it: the comment with its `//` and columns,
/// in the editor's colors and font, then the declaration; and the
/// Compiler tab's lines with their times.
#[test]
#[ignore]
fn script_help() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-help");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, b"void main()\r\n{\r\n    int n = ;\r\n}\r\n".to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.state_mut().script_tools.filter = "GetFirstObjectInShape".into();
    h.run();
    h.run();
    h.get_by_label("GetFirstObjectInShape").click();
    shoot(&mut h, &dir, "script-help");
    // Compile twice: two lines, each with its time.
    apart(&h, "Compile").click();
    h.run();
    shoot(&mut h, &dir, "script-compiler");
}

/// A script's Bottom Dock panels where no board draws them (M4's U13):
/// As Tabs at 1600, the check as you type's error (its wavy underline and
/// the Status Bar's message, the line and column beside it), Bookmarks
/// with a bookmark and a numbered one, Search Results after Find In
/// Currently Open Scripts; floating in a window 700 by 300 and 700 by
/// 640, its bottom pane at most a third of it (the known difference "In
/// small script windows the Compiler and Help strip crowds the code").
#[test]
#[ignore]
fn script_bottom_panels() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-bottom");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let text = "// The door's guard.\nvoid main()\n{\n    object oDoor = GetObjectByTag(\"door\");\n    \
                int nOpen = GetIsOpen(oDoor) +;\n    ActionOpenDoor(oDoor);\n}\n";
    m.set(key, text.as_bytes().to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    app.settings.hide_log = false;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    let script = mg_ui::Tab::Script(key);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    h.run();
    h.run();
    // The error found as you type (a moment after the script opens).
    std::thread::sleep(std::time::Duration::from_millis(700));
    let at = text.find("ActionOpenDoor").unwrap();
    h.state_mut().script_tools.jump = Some((key, at));
    h.run_steps(10);
    h.state_mut().scripts_mut_bookmark_for_test(key, text.find("object").unwrap());
    h.state_mut().scripts_mut_bookmark_for_test(key, at);
    // (The Bottom Dock open on Compiler, the script's first.)
    h.run_steps(10);
    shoot(&mut h, &dir, "script-live-error");
    h.get_by_label("Status Bar").get_by_label("Bookmarks").click();
    h.run_steps(10);
    shoot(&mut h, &dir, "script-bookmarks");
    let search = &mut h.state_mut().script_tools.search;
    (search.open, search.script, search.in_open) = (true, Some(key), true);
    search.find = "oDoor".into();
    h.run_steps(4);
    h.get_by_label("Find All").click();
    h.run_steps(4);
    h.state_mut().script_tools.search.open = false;
    h.run_steps(10);
    shoot(&mut h, &dir, "script-search-results");
    // Floating: the window's bottom pane in a short window and a taller.
    let path = h.state().dock.find_tab(&script).unwrap();
    let rect = egui::Rect::from_min_size(egui::pos2(200.0, 120.0), egui::vec2(700.0, 300.0));
    h.state_mut().dock.detach_tab(path, rect);
    h.run_steps(3);
    for (high, name) in [(300.0, "script-window-300"), (640.0, "script-window-640")] {
        place(&mut h, &script, (200.0, 120.0), (700.0, high));
        h.run_steps(10);
        shoot(&mut h, &dir, name);
    }
}

/// 5.2.0's W5 (the owner's rulings on Jasperre's report of the script
/// editor): Help under the text, a Bottom Dock tab (`w5-help-docked`) or
/// the floating script's window's bottom pane (`w5-help-floating`), the
/// comment and declaration verbatim in the editor's font; the live error
/// with all the Status Bar's room in a narrow window (`w5-error-bar`) and
/// Compiler's "Found as you type" row (`w5-found-*`); the completion
/// list's detail beside it (`w5-completion-*`, at the window's right edge
/// too) at 100% and 200%, and the tip over a name under the pointer
/// (`w5-tip-pointer`) and over the cursor moved there by the arrow keys
/// (`w5-tip-caret`).
#[test]
#[ignore]
fn w5_script_help_errors_and_completion() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let out = mg_testkit::output_dir("screens").join("w5");
    std::fs::create_dir_all(&out).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    // (The last line's Sqr far across: the completion list at the
    // window's right edge.)
    let text = format!(
        "// The door's guard.\nvoid main()\n{{\n    object oDoor = GetObjectByTag(\"door\");\n    \
         int nOpen = GetIsOpen(oDoor) +;\n    ActionOpenDoor(oDoor);\n    Sqr\n}}\n{}Sqr\n",
        " ".repeat(100)
    );
    let text = text.as_str();
    let window = |name: &str, tabs: bool, scale: Option<u16>, size: egui::Vec2| {
        let dir = mg_testkit::scratch_dir(&format!("screens-w5-{name}"));
        let mut m = mg_module::Module::new();
        let mut info = mg_gff::Gff::new(*b"IFO ");
        info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
        m.set_info(&info).unwrap();
        m.set(key, text.as_bytes().to_vec());
        let path = dir.join("s.mod");
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        if tabs {
            app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        }
        app.settings.hide_log = false;
        app.settings.ui_scale = scale;
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(size)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        let script = mg_ui::Tab::Script(key);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
        h.run_steps(8);
        if !tabs {
            place(&mut h, &script, (240.0, 90.0), (1100.0, 640.0));
            h.run_steps(8);
        }
        // (The error found as you type, a moment after the script opens.)
        std::thread::sleep(std::time::Duration::from_millis(700));
        h.run_steps(8);
        h
    };
    // Help, chosen in Reference: brought forward under the text.
    for (tabs, name) in [(true, "docked"), (false, "floating")] {
        let mut h = window(name, tabs, None, egui::vec2(1600.0, 900.0));
        h.state_mut().script_tools.filter = "GetObjectByTag".into();
        h.run_steps(4);
        h.get_by_label("GetObjectByTag").click();
        h.run_steps(10);
        shoot(&mut h, &out, &format!("w5-help-{name}"));
        if tabs {
            shoot_in(&mut h, &out, "w5-help-docked-light", true);
            shoot_in(&mut h, &out, "w5-help-docked-dark", false);
        }
        // Compiler: Found as you type over the compile's messages.
        apart(&h, "Compile").click();
        h.run_steps(10);
        shoot(&mut h, &out, &format!("w5-found-{name}"));
    }
    // The live error in a narrow window's Status Bar: all its room.
    let mut h = window("bar", true, None, egui::vec2(1100.0, 700.0));
    shoot(&mut h, &out, "w5-error-bar");
    // Completion: the detail beside the list, at 100% and 200%, docked in
    // the middle and floating at the window's right edge.
    // (At the editor's right edge, on the line far across, in a window
    // 1100 wide: the detail at the list's left; at 200%, under it.)
    for (tabs, scale, far, size, name) in [
        (true, None, false, (1600.0, 900.0), "docked-100"),
        (true, Some(200), false, (1600.0, 900.0), "docked-200"),
        (false, None, false, (1600.0, 900.0), "floating-100"),
        (true, None, true, (1100.0, 700.0), "edge-100"),
        (true, Some(200), true, (1100.0, 700.0), "edge-200"),
        (true, Some(300), true, (1260.0, 960.0), "edge-300"),
    ] {
        let size = egui::vec2(size.0, size.1);
        let mut h = window(&format!("c-{name}"), tabs, scale, size);
        let end = if far { text.rfind("Sqr") } else { text.find("Sqr") }.unwrap() + 3;
        h.state_mut().script_tools.jump = Some((key, end));
        h.run_steps(4);
        h.key_press(egui::Key::F2);
        h.run_steps(6);
        shoot(&mut h, &out, &format!("w5-completion-{name}"));
    }
    // The tips: over the name under the pointer, and over the cursor
    // moved onto one by the arrow keys.
    let mut h = window("tips", true, None, egui::vec2(1600.0, 900.0));
    let at = text.find("GetIsOpen").unwrap() + 2;
    h.state_mut().script_tools.jump = Some((key, at));
    h.run_steps(4);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(6);
    shoot(&mut h, &out, "w5-tip-caret");
    // (The pointer over ActionOpenDoor, line 6: the text's rows 18 apart
    // under the header.)
    let tab = h.state().tab_rect(&mg_ui::Tab::Script(key)).unwrap();
    eprintln!("the script's tab: {tab:?}");
    // (The text's sixth line 163 points under the tab's top, its fifth
    // column about 90 points left of the tab, as the docked pictures
    // have them.)
    let over = egui::pos2(tab.left() - 40.0, tab.top() + 163.0);
    h.hover_at(over);
    h.run_steps(60);
    shoot(&mut h, &out, "w5-tip-pointer");
    // The tip and the detail where the editor's ground is the theme's
    // opposite (review): a dark editor in the Light theme, a light one in
    // the Dark.
    for (light, ground, name) in
        [(true, [30, 30, 36], "light-dark"), (false, [250, 250, 245], "dark-light")]
    {
        let mut h = window(&format!("contrast-{name}"), true, None, egui::vec2(1600.0, 900.0));
        h.state_mut().settings.script_style.background = Some(ground);
        h.state_mut().settings.light_theme = light;
        h.run_steps(4);
        h.state_mut().script_tools.jump = Some((key, at));
        h.run_steps(4);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(6);
        shoot_in(&mut h, &out, &format!("w5-contrast-tip-{name}"), light);
        let end = text.find("Sqr").unwrap() + 3;
        h.state_mut().script_tools.jump = Some((key, end));
        h.run_steps(4);
        h.key_press(egui::Key::F2);
        h.run_steps(6);
        shoot_in(&mut h, &out, &format!("w5-contrast-detail-{name}"), light);
    }
    eprintln!("{}", out.display());
}

/// M5 W3's fix round: the check as you type's wave at Options › Script
/// Editor's sizes 8 and 9, where the board's 3 points under the baseline
/// would have run into the next line (the wave kept in its row), a
/// bookmark on the line under it.
#[test]
#[ignore]
fn script_live_error_small_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-wave");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let text = "// The door's guard.\nvoid main()\n{\n    object oDoor = GetObjectByTag(\"door\");\n    \
                int nOpen = GetIsOpen(oDoor) +;\n    ActionOpenDoor(oDoor);\n}\n";
    m.set(key, text.as_bytes().to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    for size in [6u8, 8, 9, 13] {
        let game = GameInstall::new(&root, None, "en");
        let mut app = Moonglow::new(Some(game), Box::new(NoDialogs::default()));
        app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        app.settings.script_style.font_size = size;
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
        h.run();
        h.run();
        std::thread::sleep(std::time::Duration::from_millis(700));
        let at = text.find("ActionOpenDoor").unwrap();
        h.state_mut().script_tools.jump = Some((key, at));
        h.run_steps(10);
        h.state_mut().scripts_mut_bookmark_for_test(key, at);
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("script-live-error-{size}"));
    }
}

/// U13's review: the Status Bar at 1600 and 1400 beside a script (the
/// switches' words kept, hints dropped first); a floating script with an
/// error at its end (the underline on the line above, the message at its
/// window's bottom pane's bar); an include's error under its `#include`.
#[test]
#[ignore]
fn script_review_cases() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-u13-review");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"Chapter1".to_vec()));
    m.set_info(&info).unwrap();
    let nss = |n: &str| ResKey::parse(n, ResType::NSS).unwrap();
    m.set(
        nss("m1q3_formosa_9"),
        b"void main()\n{\n    ActionMoveToObject(OBJECT_SELF);\n}\n".to_vec(),
    );
    m.set(nss("at_end"), b"// The door's guard.\nvoid main()\n{\n    int n = 1;\n\n\n".to_vec());
    m.set(nss("inc_bad"), b"// An include.\nint Broken() { return 1 +; }\n".to_vec());
    m.set(
        nss("uses"),
        b"// Uses it.\n#include \"inc_bad\"\nvoid main() { int n = Broken(); }\n".to_vec(),
    );
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    app.settings.hide_log = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    let open = |h: &mut Harness<'_, Moonglow>, n: &str| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(nss(n))));
        settle(h);
    };
    open(&mut h, "m1q3_formosa_9");
    h.state_mut().log.info("m1q3_formosa_9.nss: compiled");
    h.run_steps(10);
    for width in [1600.0, 1400.0] {
        h.set_size(egui::vec2(width, 900.0));
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("script-yields-{width}"));
    }
    h.set_size(egui::vec2(1600.0, 900.0));
    open(&mut h, "uses");
    shoot(&mut h, &dir, "script-include-error");
    open(&mut h, "at_end");
    let tab = mg_ui::Tab::Script(nss("at_end"));
    let path = h.state().dock.find_tab(&tab).unwrap();
    let rect = egui::Rect::from_min_size(egui::pos2(300.0, 140.0), egui::vec2(900.0, 560.0));
    h.state_mut().dock.detach_tab(path, rect);
    h.run_steps(10);
    shoot(&mut h, &dir, "script-floating-eof");
}

/// Help (go to definition) on a function whose comment follows a line of
/// code with a comment of its own (that one is the code's, not the
/// function's), and on a struct's member after `.` (its comment above it,
/// BioWare's `// *`).
#[test]
#[ignore]
fn script_help_member_and_trailing_comment() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-member-help");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let text = "struct Mark\n{\n    // * Where it is.\n    vector vPos;\n};\n\n\
                int nLast; // the last one\n// Returns the mark's place.\n\
                vector Place(struct Mark m) { return m.vPos; }\n\n\
                void main()\n{\n    struct Mark m;\n    vector v = Place(m) + m.vPos;\n}\n";
    m.set(key, text.as_bytes().to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.run();
    for (needle, name) in
        [("Place(m) +", "script-help-after-code"), ("vPos;\n}", "script-help-member")]
    {
        let at = text.find(needle).unwrap() + 1;
        let d = h.state_mut().declaration_at(key, at).expect("a declaration");
        h.state_mut().go_to_declaration(&d);
        h.run();
        shoot(&mut h, &dir, name);
    }
}

/// Jasperre's script editor notes: Help on a function a `/* … */` block
/// documents; the Compiler tab after File › Save with compiling on save
/// off, and the log's lines with their times; the editor's context menu
/// (Convert Indentation).
#[test]
#[ignore]
fn script_block_help_save_note_and_indentation() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-script-rest");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let text = "int Hidden(object oSelf);\r\n\r\n//::///////////////\r\n//:: Hidden\r\n\
                //::///////////////\r\n/*\r\n    Returns TRUE if oSelf is hidden either\r\n    \
                magically or via stealth\r\n*/\r\n//:: Created By: Brent\r\n\
                int Hidden(object oSelf)\r\n{\r\n  return FALSE;\r\n}\r\n\r\nvoid main()\r\n{\r\n  \
                Hidden(OBJECT_SELF);\r\n}\r\n";
    m.set(key, text.as_bytes().to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.state_mut().script_tools.filter = "Hidden".into();
    h.run();
    h.run();
    h.get_by_label("Hidden").click();
    shoot(&mut h, &dir, "script-block-help");
    // Typed, then the module saved.
    let at = text.replace("\r\n", "\n").find("void main").unwrap();
    h.state_mut().script_tools.jump = Some((key, at));
    h.run();
    h.event(egui::Event::Text("// x\n".into()));
    h.run();
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run();
    shoot(&mut h, &dir, "script-module-save-note");
    h.get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("int Hidden")))
        .expect("the script's text")
        .click_secondary();
    shoot(&mut h, &dir, "script-indent-menu");
}

/// A selection in the script editor: whole lines (to their line ends),
/// and part of one.
#[test]
#[ignore]
fn script_selection() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-script-selection");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let text = "void main()\n{\n    int nGold = 5;\n    string sName = \"x\";\n\n    return;\n}\n";
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, text.as_bytes().to_vec());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 420.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.run();
    // From the start of "int nGold" line to the start of the empty line:
    // two whole lines with their line ends.
    let from = text.find("    int").unwrap();
    let to = text.find("\n\n").unwrap() + 1;
    for (name, range) in [("lines", (from, to)), ("part", (from + 4, from + 13))] {
        let id = egui::Id::unique(("script", key));
        let mut state = egui::text_edit::TextEditState::load(&h.ctx, id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(range.0),
            egui::text::CCursor::new(range.1),
        )));
        state.store(&h.ctx, id);
        h.ctx.memory_mut(|m| m.request_focus(id));
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("script-selection-{name}"));
    }
}

/// The Open Script window with several scripts selected (a click, a
/// Shift+click and a Ctrl+click), to open together.
#[test]
#[ignore]
fn open_script_several() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-open-script");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, b"void main()\n{\n}\n".to_vec());
    for n in ["at_door", "at_gate", "at_inn", "inc_loot", "on_death", "on_enter", "on_spawn"] {
        m.set(ResKey::parse(n, ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    }
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 640.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.run();
    h.get_by_label("Open…").click();
    h.run_steps(3);
    h.get_by_label("at_gate").click();
    h.run_steps(2);
    h.get_by_label("inc_loot").click_modifiers(egui::Modifiers::SHIFT);
    h.run_steps(2);
    h.get_by_label("on_enter").click_modifiers(egui::Modifiers::COMMAND);
    h.run_steps(2);
    h.hover_at(egui::pos2(5.0, 5.0));
    h.run_steps(2);
    shoot(&mut h, &dir, "open-script-several");
}

#[test]
#[ignore]
fn script_page_down() {
    // The text follows the cursor a page at a time.
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-script-page");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let text: String = (0..200).map(|n| format!("// line {n}\n")).collect();
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, text.into_bytes());
    let path = dir.join("s.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 420.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    h.run();
    h.state_mut().script_tools.jump = Some((key, 0));
    h.run();
    shoot(&mut h, &dir, "script-page-0");
    for n in 1..=3 {
        h.key_press(egui::Key::PageDown);
        shoot(&mut h, &dir, &format!("script-page-{n}"));
    }
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageUp);
    shoot(&mut h, &dir, "script-page-shift-up");
}

#[test]
#[ignore]
fn creature_wizard() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-creature-wizard");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.actions.push(mg_ui::Action::NewModule("wiz".into()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    // (The new module's Area Wizard, as Aurora opens it, closed.)
    h.state_mut().wizard = None;
    h.state_mut().creature_wizard = Some(Default::default());
    h.run();
    for page in 0..8 {
        if page == 1 {
            h.get_by_label("Human").click();
            h.run();
        }
        if page == 3 {
            // As it opens: the first portrait chosen.
            shoot(&mut h, &dir, "page-3-opened");
            h.get_by_label("po_hu_m_01_").click();
            h.run();
        }
        if page == 6 {
            h.get_by_label("Tutorial").click();
            h.run();
        }
        shoot(&mut h, &dir, &format!("page-{page}"));
        h.get_by_label("Next >").click();
        h.run();
    }
}

/// The Item Wizard's Name page: Magical ticked, a level and quality
/// chosen (as Aurora's page).
#[test]
#[ignore]
fn item_wizard_magical() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.actions.push(mg_ui::Action::NewModule("wiz".into()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    // (The new module's Area Wizard, as Aurora opens it, closed.)
    h.state_mut().wizard = None;
    h.state_mut().blueprint_wizard = Some(mg_ui::blueprint_wizard::BlueprintWizard::new(
        mg_module::palette::BlueprintKind::Item,
    ));
    h.run();
    h.get_by_label("Longsword").scroll_to_me();
    h.run();
    h.get_by_label("Longsword").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    shoot(&mut h, &dir, "item-wizard-name");
    h.get_by_label("Magical").click();
    h.run();
    h.get_by_label("11-15").click();
    h.get_by_label("High").click();
    h.run();
    shoot(&mut h, &dir, "item-wizard-magical");
}

#[test]
#[ignore]
fn references() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-references");
    let path = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &path).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut()
        .actions
        .push(mg_ui::Action::FindReferences(ResKey::parse("pawn_b", ResType::UTC).unwrap()));
    h.run();
    shoot(&mut h, &dir, "references");
    h.state_mut()
        .actions
        .push(mg_ui::Action::RenameDialog(ResKey::parse("pawn_b", ResType::UTC).unwrap()));
    h.run();
    shoot(&mut h, &dir, "rename");
}

#[test]
#[ignore]
fn talk_table_and_2da_layers() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-talk");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    // A talk table with a feminine table, named by a copy of Chess.
    let mut t = mg_module::talk::Table::create(
        "chess_tlk",
        &user.join("tlk"),
        mg_core::Language::ENGLISH,
        true,
    );
    let lines = [
        ("Knight-Errant", "Knight-Errant", "vs_hello"),
        ("Welcome to the board, <FirstName>.", "Welcome to the board, my lady.", ""),
        ("The pawns advance at dawn.", "The pawns advance at dawn.", ""),
    ];
    for (text, f, sound) in lines {
        let line = mg_module::talk::Line {
            text: text.into(),
            feminine: Some(f.into()),
            sound: sound.into(),
            sound_length: if sound.is_empty() { 0.0 } else { 1.2 },
        };
        t.add_line(&line).unwrap();
    }
    t.save().unwrap();
    let path = dir.join("chess.mod");
    let mut m = mg_module::Module::open(&root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    let mut ifo = m.info().unwrap();
    ifo.root.set("Mod_CustomTlk", mg_gff::Value::String(b"chess_tlk".to_vec()));
    m.set_info(&ifo).unwrap();
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    // A 2DA in override over the game's: a row changed, one added.
    let game = mg_resman::ResMan::for_game(&GameInstall::new(&root, None, "en")).unwrap();
    let key = ResKey::parse("ambientmusic", ResType::TWODA).unwrap();
    let text = String::from_utf8(game.get(&key).unwrap().into_owned()).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let last = lines.iter().rposition(|l| !l.trim().is_empty()).unwrap();
    let n: usize = lines[last].split_whitespace().next().unwrap().parse().unwrap();
    let row1 = lines.iter().position(|l| l.split_whitespace().next() == Some("1")).unwrap();
    let mut cells: Vec<String> = lines[row1].split_whitespace().map(str::to_string).collect();
    cells[2] = "mus_mine".into();
    lines[row1] = cells.join(" ");
    cells[0] = (n + 1).to_string();
    cells[2] = "mus_new".into();
    lines.insert(last + 1, cells.join(" "));
    std::fs::write(user.join("override/ambientmusic.2da"), lines.join("\n")).unwrap();

    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::TalkTable));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().talk_view.selected = Some(1);
    h.run();
    shoot(&mut h, &dir, "talk-table");
    let tab = h.state().dock.find_tab(&mg_ui::Tab::TalkTable).unwrap();
    h.state_mut().dock.remove_tab(tab);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
    h.run();
    shoot(&mut h, &dir, "2da-layers");
}

#[test]
#[ignore]
fn hak_editor_and_attach() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-hak");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    // A shipped hak, opened in the editor, with a file added.
    let shipped = root.join("data/hk/id_resources.hak");
    let added = dir.join("mg_chair.mdl");
    std::fs::write(&added, b"model").unwrap();
    let path = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &path).unwrap();
    let tlk = dir.join("mg_text.tlk");
    std::fs::write(&tlk, mg_tlk::Tlk::new(mg_core::Language::ENGLISH).to_bytes().unwrap()).unwrap();
    let dialogs = NoDialogs {
        open: vec![shipped.clone()],
        open_many: vec![vec![shipped, tlk]],
        ..Default::default()
    };
    let mut app = Moonglow::new(Some(GameInstall::new(&root, Some(user), "en")), Box::new(dialogs));
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    settle(&mut h);
    mg_ui::hak_view::open_hak(h.state_mut());
    h.state_mut().haks[0].hak.add_files(&[added]);
    settle(&mut h);
    shoot(&mut h, &dir, "hak-editor");
    // Its resources viewed: a picture, a table (`hak-editor-view-*`).
    for t in [mg_core::ResType::TGA, mg_core::ResType::DDS, mg_core::ResType::TWODA] {
        let items = h.state().haks[0].hak.items().to_vec();
        let Some(item) = items.iter().find(|i| i.key.restype == t) else { continue };
        let name = item.key.to_string();
        h.state_mut().haks[0].filter = name.clone();
        settle(&mut h);
        h.get_by_label(&name).click_secondary();
        settle(&mut h);
        h.get_all_by_label("View").last().unwrap().click();
        settle(&mut h);
        shoot(&mut h, &dir, &format!("hak-editor-view-{t}"));
    }
    h.state_mut().haks[0].filter.clear();
    let tab = h.state().dock.find_tab(&mg_ui::Tab::Hak(h.state().haks[0].id)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    h.state_mut().haks.clear();
    // (Chess opens on its start area: Module Properties is opened.)
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::ModuleProperties));
    settle(&mut h);
    use egui_kittest::kittest::Queryable;
    h.get_by_label("Custom Content").click();
    settle(&mut h);
    h.get_by_label("Add Haks and Talk Table…").click();
    settle(&mut h);
    shoot(&mut h, &dir, "attach");
}

#[test]
#[ignore]
fn object_walkmeshes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-walkmesh");
    let path = dir.join("contest.mod");
    std::fs::copy(root.join("data/mod/Contest Of Champions 0492.mod"), &path).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    // The area with the most placeables and doors.
    let ws = app.ws.as_mut().unwrap();
    let areas = ws.module.areas().unwrap();
    let count = |ws: &mut mg_edit::Workspace, a: mg_core::ResRef| {
        let git = ws.doc(&ResKey::new(a, ResType::GIT)).unwrap();
        ["Placeable List", "Door List"]
            .iter()
            .map(|l| match git.root.get(l) {
                Some(mg_gff::Value::List(v)) => v.len(),
                _ => 0,
            })
            .sum::<usize>()
    };
    let area = *areas.iter().max_by_key(|a| count(ws, **a)).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.walkmesh = true;
    view.object_walkmesh = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "object-walkmeshes");
}

#[test]
#[ignore]
fn tileset_minimap_pictures() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-minimaps");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let install = GameInstall::new(&root, None, "en");
    let game = mg_resman::ResMan::for_game(&install).unwrap();
    // A copy of a game tileset, its pictures rendered beside it.
    let name = "tcn01";
    let set = game.get(&ResKey::parse(name, ResType::SET).unwrap()).unwrap().into_owned();
    let set_dir = dir.join("set");
    let _ = std::fs::remove_dir_all(&set_dir);
    std::fs::create_dir_all(&set_dir).unwrap();
    let path = set_dir.join(format!("{name}.set"));
    std::fs::write(&path, &set).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    mg_ui::tileset_view::open_path(h.state_mut(), path);
    h.run();
    h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
    h.state_mut().tilesets[0].tile = Some(3);
    h.run();
    shoot(&mut h, &dir, "tileset-editor");
    let mut doc = h.state_mut().tilesets.remove(0);
    let tiles = doc.tileset().unwrap().tiles.clone();
    mg_ui::tileset_view::render_minimaps(h.state_mut(), &mut doc);
    // A sheet: the game's picture beside Moonglow's, for the first tiles.
    let shown: Vec<_> = tiles.iter().filter(|t| t.image_map_2d.is_some()).take(12).collect();
    let mut sheet = mg_image::Rgba::new(32 * 2 + 8, 40 * shown.len() as u32);
    let mut lit = 0;
    for (row, t) in shown.iter().enumerate() {
        let pic = t.image_map_2d.clone().unwrap().to_lowercase();
        let ours = std::fs::read(set_dir.join(format!("{pic}.tga"))).unwrap();
        let ours = mg_image::read(ResType::TGA, &ours).unwrap().to_rgba();
        lit += usize::from(
            ours.data.as_chunks::<4>().0.iter().any(|p| p[0] > 20 || p[1] > 20 || p[2] > 20),
        );
        let theirs = game
            .texture(mg_core::ResRef::from_str(&pic).unwrap())
            .and_then(|(t, d)| mg_image::read(t, &d).ok())
            .map(|t| t.to_rgba());
        let y0 = sheet.height - 40 * (row as u32 + 1) + 4;
        for (x0, img) in [(0u32, theirs.as_ref()), (40, Some(&ours))] {
            let Some(img) = img else { continue };
            for y in 0..32 {
                for x in 0..32 {
                    let p = img.pixel(x * img.width / 32, y * img.height / 32);
                    let i = (((y0 + y) * sheet.width + x0 + x) * 4) as usize;
                    sheet.data[i..i + 4].copy_from_slice(&p);
                }
            }
        }
    }
    assert!(lit >= shown.len() - 1, "{lit} of {} pictures have anything in them", shown.len());
    // Laid out as the game's pictures: for each tile, Moonglow's picture
    // correlates best with the game's as it is, not flipped or turned.
    let lum = |img: &mg_image::Rgba, flip_x: bool, flip_y: bool| -> Vec<f32> {
        let mut v = Vec::with_capacity(256);
        for y in 0..16 {
            for x in 0..16 {
                let (sx, sy) = (if flip_x { 15 - x } else { x }, if flip_y { 15 - y } else { y });
                let p = img.pixel(sx * img.width / 16, sy * img.height / 16);
                v.push(0.3 * f32::from(p[0]) + 0.59 * f32::from(p[1]) + 0.11 * f32::from(p[2]));
            }
        }
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        let sd =
            (v.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / v.len() as f32).sqrt().max(1e-3);
        v.iter().map(|x| (x - mean) / sd).collect()
    };
    let corr =
        |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>() / a.len() as f32;
    let (mut best_as_is, mut judged) = (0, 0);
    for t in tiles.iter().filter(|t| t.image_map_2d.is_some()).take(60) {
        let pic = t.image_map_2d.clone().unwrap().to_lowercase();
        let Ok(ours) = std::fs::read(set_dir.join(format!("{pic}.tga"))) else { continue };
        let ours = mg_image::read(ResType::TGA, &ours).unwrap().to_rgba();
        let Some(theirs) = game
            .texture(mg_core::ResRef::from_str(&pic).unwrap())
            .and_then(|(t, d)| mg_image::read(t, &d).ok())
            .map(|t| t.to_rgba())
        else {
            continue;
        };
        let reference = lum(&theirs, false, false);
        let scores: Vec<f32> = [(false, false), (false, true), (true, false), (true, true)]
            .iter()
            .map(|&(fx, fy)| corr(&lum(&ours, fx, fy), &reference))
            .collect();
        // Symmetric pictures say nothing about the way up.
        if scores.iter().cloned().fold(f32::MIN, f32::max)
            - scores.iter().cloned().fold(f32::MAX, f32::min)
            < 0.2
        {
            continue;
        }
        judged += 1;
        best_as_is += usize::from(scores[1..].iter().all(|s| scores[0] >= *s));
    }
    println!("{best_as_is} of {judged} pictures match best as they are");
    assert!(judged >= 20 && best_as_is * 10 >= judged * 8, "{best_as_is} of {judged}");
    std::fs::write(dir.join("minimaps.png"), mg_module::minimap::png(&sheet).unwrap()).unwrap();
}

/// The tileset editor's painting rules and a tile's door hooks: a copy of
/// a game tileset (the city's, with both), its Rules page and a tile with
/// doors.
#[test]
#[ignore]
fn tileset_rules_and_doors() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-tileset-rules");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let install = GameInstall::new(&root, None, "en");
    let game = mg_resman::ResMan::for_game(&install).unwrap();
    let name = "tcn01";
    let set = game.get(&ResKey::parse(name, ResType::SET).unwrap()).unwrap().into_owned();
    let path = dir.join(format!("{name}.set"));
    std::fs::write(&path, &set).unwrap();
    let t = mg_set::Tileset::parse(&set, mg_core::Codepage::default()).unwrap();
    let door = t.tiles.iter().position(|t| t.doors.len() > 1).expect("a tile with doors");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    mg_ui::tileset_view::open_path(h.state_mut(), path);
    h.run();
    h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
    h.state_mut().tilesets[0].tile = Some(door);
    h.run();
    // (The tile's fields scrolled to its doors.)
    h.get_by_label("Remove Last Door").scroll_to_me();
    h.run();
    shoot(&mut h, &dir, "tileset-door-hooks");
    h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Rules;
    h.run();
    shoot(&mut h, &dir, "tileset-rules");
    // (Scrolled to their end: the secondary rules.)
    h.get_all_by_label("Remove Last Rule").last().unwrap().scroll_to_me();
    h.run();
    shoot(&mut h, &dir, "tileset-rules-end");
}

/// A conversation and the Factions in the light theme and the dark (a
/// senior builder's review: their colors were the dark theme's): the
/// Prelude's first conversation opened out, and its factions.
#[test]
#[ignore]
fn conversation_and_factions_in_both_themes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-themes");
    for light in [false, true] {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.set_render_state(rs.clone());
        app.settings.no_last_area = true;
        app.settings.light_theme = light;
        app.open_module(&root.join("data/nwm/Prelude.nwm"));
        app.palette_dock = false;
        let dlg = ResKey::parse("m0q01a02olge", ResType::DLG).unwrap();
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(dlg)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(5);
        let theme = if light { "light" } else { "dark" };
        shoot_in(&mut h, &dir, &format!("conversation-{theme}"), light);
        if !light {
            narrow(&mut h, &mg_ui::Tab::Dialog(dlg));
            shoot_in(&mut h, &dir, "conversation-narrow", light);
        }
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Factions));
        h.run_steps(5);
        h.get_by_label("Commoner").click();
        h.run_steps(3);
        shoot_in(&mut h, &dir, &format!("factions-{theme}"), light);
        // (Not one that fits its pane: it scrolls in Moonglow's own scroll
        // area, both ways, in a narrow window.)
        if !light {
            narrow(&mut h, &mg_ui::Tab::Factions);
            shoot_in(&mut h, &dir, "factions-narrow", light);
        }
    }
}

/// A tileset with holes in the tileset editor (a builder's big old
/// tileset, merged by hand): a copy of the rural tileset without its
/// `[TILE20]`, its tile 101 without `Model=` and without `[TERRAIN1]`,
/// on its Tiles page at each hole and at a whole tile, its Terrain page and
/// its Groups page at a group that uses a hole.
#[test]
#[ignore]
fn tileset_with_holes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-tileset-holes");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let install = GameInstall::new(&root, None, "en");
    let game = mg_resman::ResMan::for_game(&install).unwrap();
    let set = game.get(&ResKey::parse("ttr01", ResType::SET).unwrap()).unwrap().into_owned();
    let mut set = String::from_utf8_lossy(&set).into_owned();
    let cut = |set: &mut String, name: &str| {
        let header = format!("[{name}]\r\n");
        let at = set.find(&header).unwrap();
        let rest = at + header.len();
        let end = set[rest..].find("\r\n[").map_or(set.len(), |e| rest + e + 2);
        set.replace_range(at..end, "");
    };
    cut(&mut set, "TILE20");
    cut(&mut set, "TERRAIN1");
    set = set.replacen("Model=ttr01_k01_01\r\n", "", 1);
    let t = mg_set::Tileset::parse(set.as_bytes(), mg_core::Codepage::default()).unwrap();
    let group =
        t.groups.iter().position(|g| g.tiles.contains(&Some(20)) || g.tiles.contains(&Some(101)));
    let path = dir.join("mghole.set");
    std::fs::write(&path, &set).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    mg_ui::tileset_view::open_path(h.state_mut(), path);
    h.run();
    shoot(&mut h, &dir, "holes-general");
    h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
    for (tile, name) in [(20, "holes-tile20"), (101, "holes-tile101"), (19, "holes-tile19")] {
        h.state_mut().tilesets[0].tile = Some(tile);
        h.run();
        shoot(&mut h, &dir, name);
    }
    h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Terrain;
    h.run();
    shoot(&mut h, &dir, "holes-terrain");
    if let Some(g) = group {
        h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Groups;
        h.state_mut().tilesets[0].group = Some(g);
        h.run();
        shoot(&mut h, &dir, "holes-group");
    }
}

/// Candidate areas for the README: the first outdoor areas of a campaign
/// module, from a three-quarter view. `MG_README_MODULE` picks the module
/// (default Chapter 1).
#[test]
#[ignore]
fn readme_area_candidates() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("readme-candidates");
    let module = std::env::var("MG_README_MODULE").unwrap_or("Chapter1.nwm".into());
    let path = root.join("data/nwm").join(&module);
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    let areas: Vec<_> = {
        let ws = app.ws.as_mut().unwrap();
        let all = ws.module.areas().unwrap();
        all.into_iter()
            .filter(|a| {
                let are = ws.doc(&ResKey::new(*a, ResType::ARE)).unwrap();
                let interior = are.root.integer("Flags").unwrap_or(0) & 1 != 0;
                !interior
            })
            .take(10)
            .collect()
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 960.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    for area in areas {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        h.run_steps(5);
        if let Some(view) = h.state_mut().area_views.get_mut(&area)
            && let Some(o) = &mut view.orbit
        {
            o.pitch = 38f32.to_radians();
            o.yaw = -60f32.to_radians();
            o.distance *= 0.55;
        }
        h.run_steps(8);
        shoot(&mut h, &dir, &format!("{area}"));
    }
}

/// The tiles palette's Gallery with Exact tile on, and Tile Properties
/// with its Height, then with All tiles (#29), into
/// `target/test-output/screens/`.
#[test]
#[ignore]
fn exact_tiles_and_tile_height() {
    // The tiles palette's Gallery with its Exact tile switch on, and Tile
    // Properties with its Height, then with All tiles (#29).
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.palette_gallery = true;
    app.settings.exact_tiles = true;
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    show_palette(h.state_mut());
    h.run_steps(5);
    if let Some(row) = h.query_by_label("Palette types") {
        row.get_by_label("Tiles").click();
    }
    h.run_steps(30);
    shoot(&mut h, &dir, "tiles-palette-exact");
    // Tile Properties of a tile, from the tile menu in Select Tiles.
    h.state_mut().area_views.get_mut(&area).unwrap().tile_mode = true;
    h.run_steps(2);
    let open = |h: &mut Harness<'_, Moonglow>, at: glam::Vec3| {
        let pos = h.state().area_views[&area].screen_pos(at).unwrap();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Default::default(),
            });
        }
        h.run_steps(2);
        popup_item(h, "Tile Properties").click();
        h.run_steps(30);
    };
    // A tile of a building (a group) in the middle: its Height is locked.
    let middle = h.state().area_views[&area].orbit.unwrap().target;
    open(&mut h, glam::Vec3::new(middle.x, middle.y, 0.0));
    shoot(&mut h, &dir, "tile-properties-group");
    // A tile of open ground, nearer.
    let ground = {
        let view = &h.state().area_views[&area];
        let model = view.model.as_ref().unwrap();
        let (x, y) = (model.width / 2, model.height / 2 - 3);
        model.tiles[(y * model.width + x) as usize].position
    };
    open(&mut h, ground);
    h.get_by_label("Raise Height").click();
    h.run_steps(30);
    shoot(&mut h, &dir, "tile-properties-height");
    h.get_by_label(mg_ui::tile_select::ALL_TILES).click();
    h.run_steps(3);
    h.get_by_label("↺90°").click();
    h.run_steps(40);
    shoot(&mut h, &dir, "tile-properties-all-tiles");
}

#[test]
#[ignore]
fn area_grid() {
    // The tile grid among buildings and trees: hidden behind them.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.grid = true;
        if let Some(o) = &mut view.orbit {
            o.pitch = 30f32.to_radians();
            o.yaw = -55f32.to_radians();
            o.distance *= 0.3;
            o.target.x -= 8.0;
        }
    }
    h.run_steps(10);
    shoot(&mut h, &dir, "area-grid");
}

/// The area's header (M4's U3) at the widths of its forms, Main.png's,
/// Narrow.png's and WideArea.png's, each popover open (Lighting,
/// Overlays, Audio, More; the compact header's Show), and narrower still:
/// Snap and Turn without their values under an editor 550 wide, Together
/// and Onto Objects in More under 490.
#[test]
#[ignore]
fn area_header_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 700.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(15);
    // (A popover opened by its button, shot, and closed by it.)
    // (One unfolded into the row at this width has no button: its
    // picture is the compact header's.)
    let popover = |h: &mut Harness<'_, Moonglow>, button: &str, name: &str| {
        if h.get_by_label("Area header").query_by_label(button).is_none() {
            return;
        }
        h.get_by_label("Area header").get_by_label(button).click();
        h.run_steps(4);
        shoot(h, &dir, name);
        h.get_by_label("Area header").get_by_label(button).click();
        h.run_steps(4);
    };
    shoot(&mut h, &dir, "area-header-full");
    // An open combo box: `raised-hover` with its ring (`.combo.open`).
    h.get_by_label("Area header").get_by_label("Snap grid").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "area-header-snap-open");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    // Snap and Turn on: their buttons lit (`accent-fill`).
    for name in ["Snap", "Turn"] {
        h.get_by_label("Area header").get_by_label(name).click();
        h.run_steps(2);
    }
    h.run_steps(4);
    shoot(&mut h, &dir, "area-header-snap-on");
    for name in ["Snap", "Turn"] {
        h.get_by_label("Area header").get_by_label(name).click();
        h.run_steps(2);
    }
    popover(&mut h, "Lighting", "area-header-lighting");
    popover(&mut h, "Overlays", "area-header-overlays");
    popover(&mut h, "Audio", "area-header-audio");
    popover(&mut h, "More", "area-header-more");
    h.set_size(egui::vec2(1280.0, 700.0));
    h.run_steps(6);
    shoot(&mut h, &dir, "area-header-compact");
    popover(&mut h, "Show", "area-header-show");
    popover(&mut h, "Lighting", "area-header-compact-lighting");
    popover(&mut h, "Overlays", "area-header-compact-overlays");
    popover(&mut h, "Audio", "area-header-compact-audio");
    for width in [600.0, 520.0] {
        h.set_size(egui::vec2(width, 700.0));
        h.run_steps(6);
        shoot(&mut h, &dir, &format!("area-header-{width}"));
    }
    h.set_size(egui::vec2(3000.0, 700.0));
    h.run_steps(6);
    shoot(&mut h, &dir, "area-header-wide");
}

/// The unfolded header's held menus (WideArea: Shadows, Grid and
/// Walkmesh, each opened by a right click), cropped to the button and its
/// menu, in both themes, and the Grid menu with a radio's tooltip: their
/// rows 8 px in from the menu's edge, the menu as wide as its rows (the
/// owner's report on 5.19.0: the radios flush with the edge). In
/// `target/test-output/screens-held-menus/`.
#[test]
#[ignore]
fn area_header_held_menus() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-held-menus");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(3000.0, 700.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(15);
    // (The button and what opens under it, at twice the size to read.)
    let crop = |h: &mut Harness<'_, Moonglow>, at: egui::Rect, name: &str, light: bool| {
        h.state_mut().settings.light_theme = light;
        h.run_steps(3);
        let image = h.render().expect("render");
        let ppp = image.width() as f32 / 3000.0;
        let x = ((at.left() - 12.0) * ppp).max(0.0) as u32;
        let y = ((at.top() - 8.0) * ppp).max(0.0) as u32;
        let (w, hh) = ((300.0 * ppp) as u32, (240.0 * ppp) as u32);
        let part = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        let big = image::imageops::resize(&part, w * 2, hh * 2, image::imageops::Nearest);
        big.save(dir.join(format!("{name}.png"))).unwrap();
    };
    for (button, name) in [("Shadows", "shadows"), ("Grid", "grid"), ("Walkmesh", "walkmesh")] {
        let at = h.get_by_label("Area header").get_by_label(button).rect();
        h.get_by_label("Area header").get_by_label(button).click_secondary();
        h.run_steps(4);
        for light in [false, true] {
            let theme = if light { "light" } else { "dark" };
            crop(&mut h, at, &format!("{name}-{theme}"), light);
        }
        if button == "Grid" {
            h.get_by_label("5 m").hover();
            h.run_steps(30);
            crop(&mut h, at, "grid-tip-dark", false);
        }
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
    }
    // The Overlays group whole (its switch, arrow and six joined icons),
    // on and with the switch off (the six drawn disabled), both themes.
    let at = h.get_by_label("Area header").get_by_label("Show overlays").rect();
    h.event(egui::Event::PointerMoved(egui::pos2(20.0, 650.0)));
    for off in [false, true] {
        if off {
            h.get_by_label("Area header").get_by_label("Show overlays").click();
            h.event(egui::Event::PointerMoved(egui::pos2(20.0, 650.0)));
            h.run_steps(4);
        }
        for light in [false, true] {
            let theme = if light { "light" } else { "dark" };
            let state = if off { "off" } else { "on" };
            crop(&mut h, at, &format!("overlays-{state}-{theme}"), light);
        }
    }
    h.get_by_label("Area header").get_by_label("Show overlays").click();
    h.run_steps(4);
}

/// The area header's toolbar at common window widths, for the toolbar
/// proposal (`docs/area-toolbar-proposal.md`; the owner's request on
/// 5.19.0: Player's light into a Lighting dropdown, the overlays an icon
/// group). At each width, the docks as the window gives them (and at
/// 2560 and 3440 also with one object selected, the Right Dock in two
/// columns): the row's width, where each item went, each part's width,
/// and the room left between the groups, written to `widths.txt`; the
/// row cropped (the whole row, and the right group at twice the size,
/// split where it is long, to read on a phone), dark, and 3440 light.
/// In `target/test-output/screens-toolbar/`.
#[test]
#[ignore]
fn area_header_toolbar_widths() {
    use std::fmt::Write as _;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-toolbar");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut recorded = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1920.0, 1000.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(
            move |ui, app: &mut Moonglow| {
                if !recorded {
                    recorded = true;
                    mg_uikit::header::record_headers(ui.ctx());
                }
                app.ui(ui)
            },
            app,
        );
    themed(&mut h);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(15);
    let header = "Area header";
    let mut report = String::new();
    // (A part's rectangle on the row, by its name.)
    let rect_of = |h: &Harness<'_, Moonglow>, name: &str| -> Option<egui::Rect> {
        let node = h.get_by_label(header);
        node.query_all_by_label(name).next().map(|n| n.rect())
    };
    let cases: [(f32, bool); 9] = [
        (1280.0, false),
        (1600.0, false),
        (1920.0, false),
        (2560.0, false),
        (2560.0, true),
        (3000.0, false),
        (3440.0, false),
        (3440.0, true),
        (6000.0, false),
    ];
    for (width, selected) in cases {
        {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            view.selection =
                if selected { vec![(mg_area::ObjectKind::Placeable, 0)] } else { Vec::new() };
        }
        h.set_size(egui::vec2(width, 1000.0));
        h.run_steps(12);
        let record = mg_uikit::header::records(&h.ctx, header).into_iter().next().expect("drawn");
        let row = record.row;
        let mut parts: Vec<(String, mg_uikit::header::Place, Option<egui::Rect>)> = Vec::new();
        for (name, place) in &record.places {
            let on_row =
                !matches!(place, mg_uikit::header::Place::More | mg_uikit::header::Place::Cut);
            parts.push((name.clone(), *place, on_row.then(|| rect_of(&h, name)).flatten()));
        }
        // (The room between the groups: the widest gap between parts on
        // the row, less the header's gap.)
        // (Parts inside items, counted too: Day | Night is one item named
        // Night, Snap and Turn each a toggle and a combo box.)
        for name in ["Day", "Snap grid", "Turn angle"] {
            if let Some(r) = rect_of(&h, name) {
                parts.push((format!("({name})"), mg_uikit::header::Place::Row, Some(r)));
            }
        }
        let mut spans: Vec<egui::Rect> = parts.iter().filter_map(|p| p.2).collect();
        spans.sort_by(|a, b| a.left().total_cmp(&b.left()));
        let (mut gap, mut gap_at) = (0.0f32, row.left());
        for pair in spans.windows(2) {
            let g = pair[1].left() - pair[0].right();
            if g > gap {
                (gap, gap_at) = (g, pair[1].left());
            }
        }
        let more = record.more.map_or(0.0, |r| r.width());
        let sel = if selected { " (one selected)" } else { "" };
        writeln!(
            report,
            "== window {width}{sel}: row {:.0} wide, slack {:.0}, More {:.0}",
            row.width(),
            (gap - mg_uikit::header::HEADER_GAP).max(0.0),
            more
        )
        .unwrap();
        for (name, place, rect) in &parts {
            let w = rect.map_or(String::from("-"), |r| format!("{:.0}", r.width()));
            let x = rect.map_or(String::from("-"), |r| format!("{:.0}", r.left() - row.left()));
            writeln!(report, "  {name:<28} {place:<9?} w {w:>4} x {x:>5}").unwrap();
        }
        // Pictures (not of the measuring-only 6000).
        if width > 3500.0 {
            continue;
        }
        let tag = format!("{}{}", width as u32, if selected { "-selected" } else { "" });
        let shots: &[bool] = if width == 3440.0 && !selected { &[false, true] } else { &[false] };
        for &light in shots {
            h.state_mut().settings.light_theme = light;
            h.run_steps(3);
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / width;
            let theme = if light { "light" } else { "dark" };
            let y = ((row.top() - 2.0) * ppp).max(0.0) as u32;
            let hh = ((row.height() + 4.0) * ppp) as u32;
            let x0 = (row.left() * ppp).max(0.0) as u32;
            let full_w = ((row.width() * ppp) as u32).min(image.width() - x0);
            let whole = image::imageops::crop_imm(&image, x0, y, full_w, hh).to_image();
            whole.save(dir.join(format!("{tag}-row-{theme}.png"))).unwrap();
            // The right group, from the room between the groups to the
            // row's end, twice the size, in pieces of at most 560 points
            // stacked (a phone's width at twice the size).
            let from = ((gap_at - 4.0).max(row.left()) * ppp) as u32;
            let right_w = ((row.right() * ppp) as u32).min(image.width()).saturating_sub(from);
            let piece = (560.0 * ppp) as u32;
            let count = right_w.div_ceil(piece).max(1);
            let mut stacked =
                image::RgbaImage::new(piece.min(right_w), hh * count + 4 * (count - 1));
            for i in 0..count {
                let px = from + i * piece;
                let pw = piece.min(from + right_w - px);
                let part = image::imageops::crop_imm(&image, px, y, pw, hh).to_image();
                image::imageops::replace(&mut stacked, &part, 0, i64::from(i * (hh + 4)));
            }
            let big = image::imageops::resize(
                &stacked,
                stacked.width() * 2,
                stacked.height() * 2,
                image::imageops::Nearest,
            );
            big.save(dir.join(format!("{tag}-right-{theme}.png"))).unwrap();
        }
        h.state_mut().settings.light_theme = light();
    }
    // The least row on which each popover unfolds (the window widened
    // from 2560 in steps of 2): what the kit needs, measured.
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = Vec::new();
    }
    let mut seen: Vec<&str> = Vec::new();
    let mut width = 2560.0;
    while width <= 3000.0 && seen.len() < 3 {
        h.set_size(egui::vec2(width, 1000.0));
        h.run_steps(4);
        let record = mg_uikit::header::records(&h.ctx, header).into_iter().next().expect("drawn");
        for name in ["Lighting", "Overlays", "Audio"] {
            let unfolded = (record.places.iter())
                .any(|(n, p)| n == name && *p == mg_uikit::header::Place::Unfolded);
            if unfolded && !seen.contains(&name) {
                seen.push(name);
                writeln!(
                    report,
                    "== all up to {name} unfolded from window {width} (row {:.0})",
                    record.row.width()
                )
                .unwrap();
            }
        }
        width += 2.0;
    }
    std::fs::write(dir.join("widths.txt"), &report).unwrap();
    println!("{report}");
}

/// The wide row's two arrows open (the owner's ruling on the area
/// toolbar, 2026-12-06): Lighting's and Overlays' popovers of the rows
/// that the row does not show, each cropped with its arrow and the row
/// around it at twice the size, dark and light, in a window 3440 wide.
/// In `target/test-output/screens-arrows/`.
#[test]
#[ignore]
fn area_header_arrows() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-arrows");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut recorded = false;
    let width = 3440.0;
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 1000.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(
            move |ui, app: &mut Moonglow| {
                if !recorded {
                    recorded = true;
                    mg_uikit::header::record_headers(ui.ctx());
                }
                app.ui(ui)
            },
            app,
        );
    themed(&mut h);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(15);
    let header = "Area header";
    for (arrow, name) in [("Lighting", "lighting"), ("Overlays", "overlays")] {
        let at = h.get_by_label(header).get_by_label(arrow).rect();
        h.get_by_label(header).get_by_label(arrow).click();
        h.run_steps(3);
        // (The pointer off the arrow, so that it is not drawn over it.)
        h.event(egui::Event::PointerMoved(egui::pos2(20.0, 900.0)));
        h.run_steps(6);
        let record = mg_uikit::header::records(&h.ctx, header).into_iter().next().expect("drawn");
        let popover = record.popover.expect("the arrow's popover");
        // (From the switch before the arrow to the popover's far edge.)
        let around = popover.union(at).union(at.translate(egui::vec2(-120.0, 0.0)));
        for light in [false, true] {
            h.state_mut().settings.light_theme = light;
            h.run_steps(3);
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / width;
            let x = ((around.left() - 12.0) * ppp).max(0.0) as u32;
            let y = ((record.row.top() - 2.0) * ppp).max(0.0) as u32;
            let w = (((around.width() + 24.0) * ppp) as u32).min(image.width() - x);
            let hh = (((around.bottom() - record.row.top() + 12.0) * ppp) as u32)
                .min(image.height() - y);
            let part = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
            let big = image::imageops::resize(&part, w * 2, hh * 2, image::imageops::Nearest);
            let theme = if light { "light" } else { "dark" };
            big.save(dir.join(format!("{name}-arrow-{theme}.png"))).unwrap();
        }
        h.state_mut().settings.light_theme = light();
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
    }
}

/// The View menu: its panes ticked, the tick drawn in the room its row
/// leaves for it, and its submenus' chevrons.
#[test]
#[ignore]
fn view_menu() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let app = Moonglow::new(None, Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(700.0, 520.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    h.get_by_label("View").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "view-menu");
}

#[test]
#[ignore]
fn lighting_off_and_sound_ranges() {
    // The area with the most placed sounds, at night: with the area's
    // lighting, then without it and with the sounds' ranges, the camera
    // raised.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let ws = app.ws.as_mut().unwrap();
    let areas = ws.module.areas().unwrap();
    let sounds = |ws: &mut mg_edit::Workspace, a: mg_core::ResRef| {
        let git = ws.doc(&ResKey::new(a, ResType::GIT)).unwrap();
        git.root.list("SoundList").map_or(0, <[_]>::len)
    };
    let area = *areas.iter().max_by_key(|a| sounds(ws, **a)).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.night = true;
        if let Some(o) = &mut view.orbit {
            o.pitch = 50f32.to_radians();
            o.distance *= 0.6;
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "lighting-on");
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.lit = false;
        view.sound_ranges = true;
        if let Some(o) = &mut view.orbit {
            o.target.z += 5.0;
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "lighting-off-sound-ranges");
}

#[test]
#[ignore]
fn areas_by_name_and_area_properties() {
    // Options › General › Show areas by name: the tree and the tabs; and
    // Area Properties' Visual and Audio pages (headings, field labels).
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::Queryable;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.settings.area_names = true;
    app.settings.name_resrefs = true;
    app.settings.light_theme = light();
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AreaProperties(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    h.get_by_label("Visual").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "area-names-visual");
    // (Its page: "Audio" is also the area header's popover.)
    h.get_by_label("Area Properties pages").get_by_label("Audio").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "area-names-audio");
}

#[test]
#[ignore]
fn store_markers() {
    // A store among what stands around it: its arrow, or the game's
    // sign, is in the scene, hidden by what is in front of it.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let ws = app.ws.as_mut().unwrap();
    let areas = ws.module.areas().unwrap();
    let store = |ws: &mut mg_edit::Workspace, a: mg_core::ResRef| {
        let git = ws.doc(&ResKey::new(a, ResType::GIT)).unwrap();
        let s = git.root.list("StoreList")?.first()?;
        Some(glam::Vec3::new(s.float("XPosition")?, s.float("YPosition")?, s.float("ZPosition")?))
    };
    let (area, at) = areas.iter().find_map(|a| store(ws, *a).map(|p| (*a, p))).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.lit = false;
        if let Some(o) = &mut view.orbit {
            o.target = at;
            o.pitch = 50f32.to_radians();
            o.yaw = -2.2;
            o.distance = 6.0;
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "store-arrow");
    // Options › Area: the game's $ sign.
    h.state_mut().settings.merchant_signs = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "store-sign");
}

#[test]
#[ignore]
fn areas_edited_together() {
    // Edit › Edit Areas Together…: the chooser, every area ticked, and the
    // Area Properties of those ticked.
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::Queryable;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.settings.area_names = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    top_menu(&h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Edit Areas Together…").click();
    at_rest(&mut h, |h| h.get_by_label("Check Shown").rect());
    h.get_by_label("Check Shown").click();
    h.run_steps(2);
    shoot(&mut h, &dir, "areas-chooser");
    // (Since M4's U29 the shared pages are the Right Dock section's, beside
    // its Areas page on the rail.)
    let dock = h.state().right_dock_rect().expect("the Right Dock shown");
    (h.get_all_by_label("Audio").find(|n| dock.contains_rect(n.rect())))
        .expect("Audio on the section's rail")
        .click();
    h.run_steps(3);
    shoot(&mut h, &dir, "areas-together-audio");
}

#[test]
#[ignore]
fn raw_fields_with_row_names() {
    // Fields of an area's GIT: its music and sounds by name.
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::Queryable;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let git = ResKey::parse("map_m1q1a", ResType::GIT).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Gff(git)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    h.get_all_by_label_contains(" fields").next().unwrap().click();
    h.run_steps(4);
    shoot(&mut h, &dir, "raw-fields");
}

#[test]
#[ignore]
fn raw_fields_of_the_pc_faction() {
    // A creature blueprint of faction 0 in the raw fields view: the
    // warning beside its FactionID.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-raw-pc-faction");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let mut guard = mg_gff::Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(b"GUARD".to_vec()));
    guard.root.set("FactionID", mg_gff::Value::Word(0));
    guard.root.set("Appearance_Type", mg_gff::Value::Word(6));
    let key = ResKey::parse("guard", ResType::UTC).unwrap();
    m.set_gff(key, &guard).unwrap();
    let path = scratch.join("pcfac.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Gff(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 400.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    shoot(&mut h, &dir, "raw-fields-pc-faction");
}

/// Palette › Categories… with a category the module's blueprints are in
/// chosen, before and after Remove (`palette-categories`,
/// `palette-categories-remove`).
#[test]
#[ignore]
fn palette_categories_window() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-palette-categories");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let chest = game.resman.get_named("plc_chest1", ResType::UTP).unwrap().into_owned();
    let mut chest = mg_gff::Gff::read(&chest).unwrap();
    let id = chest.root.integer("PaletteID").unwrap();
    for name in ["mg_chest_a", "mg_chest_b"] {
        chest
            .root
            .set("TemplateResRef", mg_gff::Value::resref(mg_core::ResRef::from_str(name).unwrap()));
        m.set_gff(ResKey::parse(name, ResType::UTP).unwrap(), &chest).unwrap();
    }
    let path = scratch.join("palette.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.tiles = false;
    app.palette.custom = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.get_by_label("Categories…").click();
    h.run();
    // The chests' category chosen.
    {
        fn find(list: &[mg_gff::Struct], id: i64, at: &mut Vec<usize>) -> bool {
            for (i, n) in list.iter().enumerate() {
                at.push(i);
                if n.integer("ID") == Some(id) || n.list("LIST").is_some_and(|l| find(l, id, at)) {
                    return true;
                }
                at.pop();
            }
            false
        }
        let w = h.state_mut().palette_categories.as_mut().unwrap();
        let mut at = Vec::new();
        assert!(find(w.skeleton.root.list("MAIN").unwrap(), id, &mut at), "the chests' category");
        w.selected = Some(at);
    }
    shoot(&mut h, &dir, "palette-categories");
    h.get_by_label("Remove").click();
    shoot(&mut h, &dir, "palette-categories-remove");
}

/// Palette Categories' New Palette…: the window from nothing, from the
/// game's categories and from a skeleton file, each with what moves
/// (`palette-new-nothing`, `palette-new-game`, `palette-new-file`); and
/// the Custom palette after a palette from nothing is made
/// (`palette-new-made`).
#[test]
#[ignore]
fn palette_new_window() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-palette-new");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    for (name, from) in
        [("mg_chest_a", "plc_chest1"), ("mg_chest_b", "plc_chest1"), ("mg_barrel", "plc_barrel")]
    {
        let data = game.resman.get_named(from, ResType::UTP).unwrap().into_owned();
        let mut g = mg_gff::Gff::read(&data).unwrap();
        g.root
            .set("TemplateResRef", mg_gff::Value::resref(mg_core::ResRef::from_str(name).unwrap()));
        if name == "mg_barrel" {
            // (Military, which the file lacks.)
            g.root.set("PaletteID", mg_gff::Value::Byte(8));
        }
        m.set_gff(ResKey::parse(name, ResType::UTP).unwrap(), &g).unwrap();
    }
    let path = scratch.join("palette.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    // A skeleton file: the game's Containers & Switches (6) and one of its
    // own, first.
    let mut file = mg_gff::Gff::new(*b"ITP ");
    let category = |name: &str, id: u8| {
        let mut s = mg_gff::Struct::new(1);
        s.set("NAME", mg_gff::Value::String(name.as_bytes().to_vec()));
        s.set("ID", mg_gff::Value::Byte(id));
        s
    };
    let main = vec![category("Village Props", 40), category("Containers", 6)];
    file.root.set("MAIN", mg_gff::Value::List(main));
    file.root.set("RESTYPE", mg_gff::Value::Word(ResType::UTP.0));
    let itp = scratch.join("village.itp");
    std::fs::write(&itp, file.to_bytes().unwrap()).unwrap();
    let dialogs = NoDialogs { open: vec![itp], ..Default::default() };
    let mut app = Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(dialogs));
    app.open_module(&path);
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.tiles = false;
    app.palette.custom = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.get_by_label("Categories…").click();
    h.run();
    h.get_by_label("New Palette…").click();
    h.run();
    shoot(&mut h, &dir, "palette-new-nothing");
    h.get_by_label("The game's categories").click();
    h.run();
    shoot(&mut h, &dir, "palette-new-game");
    h.get_by_label("A skeleton file").click();
    h.run();
    h.get_by_label("Choose File…").click();
    h.run();
    shoot(&mut h, &dir, "palette-new-file");
    h.get_by_label("Nothing: one category to begin with").click();
    h.run();
    h.get_by_label("Make").click();
    h.run();
    h.state_mut().palette_categories = None;
    h.run();
    // (Its one category opened.)
    if let Some(n) = h.query_all_by_label_contains("Unsorted").last() {
        n.click();
    }
    h.run();
    shoot(&mut h, &dir, "palette-new-made");
}

#[test]
#[ignore]
fn raw_fields_of_item_properties() {
    // An item's properties in the raw fields view: each part named by
    // the table its other fields name (`raw-fields-item-properties`).
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::Queryable;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-raw-item-properties");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let mut ring = mg_gff::Gff::new(*b"UTI ");
    ring.root.set("BaseItem", mg_gff::Value::Int(52));
    let property = |name: u16, subtype: u16, cost: (u8, u16), param: (u8, u8)| {
        let mut p = mg_gff::Struct::new(0);
        p.set("PropertyName", mg_gff::Value::Word(name));
        p.set("Subtype", mg_gff::Value::Word(subtype));
        p.set("CostTable", mg_gff::Value::Byte(cost.0));
        p.set("CostValue", mg_gff::Value::Word(cost.1));
        p.set("Param1", mg_gff::Value::Byte(param.0));
        p.set("Param1Value", mg_gff::Value::Byte(param.1));
        p
    };
    let properties = vec![property(0, 0, (1, 2), (255, 0)), property(44, 0, (18, 2), (9, 3))];
    ring.root.set("PropertiesList", mg_gff::Value::List(properties));
    let key = ResKey::parse("ring", ResType::UTI).unwrap();
    m.set_gff(key, &ring).unwrap();
    let path = scratch.join("ring.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Gff(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 560.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    h.get_all_by_label_contains(" items").next().unwrap().click();
    h.run_steps(3);
    for i in 0..2 {
        h.get_all_by_label_contains(&format!("[{i}] struct")).next().unwrap().click();
        h.run_steps(3);
    }
    shoot(&mut h, &dir, "raw-fields-item-properties");
}

#[test]
#[ignore]
fn waypoint_with_no_flag() {
    // A waypoint blueprint whose Appearance is no waypoint.2da row: the
    // warning under its Appearance Type, as Verify words it.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-waypoint-flag");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let mut post = mg_gff::Gff::new(*b"UTW ");
    post.root.set("Tag", mg_gff::Value::String(b"WP_POST".to_vec()));
    post.root.set("Appearance", mg_gff::Value::Byte(7));
    let key = ResKey::parse("post", ResType::UTW).unwrap();
    m.set_gff(key, &post).unwrap();
    let path = scratch.join("flag.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 700.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(6);
    shoot(&mut h, &dir, "waypoint-no-flag");
}

#[test]
#[ignore]
fn spawn_point_markers() {
    // An encounter's spawn points: the game's marker, its post and the
    // arrow of its facing.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let ws = app.ws.as_mut().unwrap();
    let areas = ws.module.areas().unwrap();
    let spawn = |ws: &mut mg_edit::Workspace, a: mg_core::ResRef| {
        let git = ws.doc(&ResKey::new(a, ResType::GIT)).unwrap();
        let p = git
            .root
            .list("Encounter List")?
            .iter()
            .find_map(|e| e.list("SpawnPointList")?.first())?;
        Some(glam::Vec3::new(p.float("X")?, p.float("Y")?, p.float("Z")?))
    };
    let (area, at) = areas.iter().find_map(|a| spawn(ws, *a).map(|p| (*a, p))).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.lit = false;
        if let Some(o) = &mut view.orbit {
            o.target = at;
            o.pitch = 40f32.to_radians();
            o.distance = 8.0;
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "spawn-points");
}

#[test]
#[ignore]
fn creature_appearance_inline() {
    // A creature's Appearance page with its model in the page.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.palette_dock = false;
    let utc = ResKey::parse("m1q1faribeth", ResType::UTC).unwrap();
    app.blueprint_pages.insert((utc, mg_edit::GffPath::root()), "Appearance");
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(utc)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 1000.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    place(&mut h, &mg_ui::Tab::Blueprint(utc), (250.0, 60.0), (800.0, 900.0));
    h.run_steps(20);
    shoot(&mut h, &dir, "creature-appearance");
}

/// The tiles palette of a Medieval City area searched for a tile's model
/// that only a group has (Inn_2x3's `tcm02_s01_05`, #35): in the list,
/// then in the Gallery.
#[test]
#[ignore]
fn tiles_palette_group_search() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Group Search", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Street".into(),
        tileset: mg_core::ResRef::from_str("tcm02").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("group-search.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    // (The tiles palette: in a window under 1400 its types are a
    // dropdown, M3 T14.)
    h.state_mut().palette.tiles = true;
    h.run_steps(2);
    h.state_mut().palette.filter = "tcm02_s01_05".into();
    h.run_steps(5);
    shoot(&mut h, &dir, "tiles-palette-group-search-list");
    h.state_mut().settings.palette_gallery = true;
    h.run_steps(60);
    shoot(&mut h, &dir, "tiles-palette-group-search-gallery");
}

#[test]
#[ignore]
fn crosser_cursor() {
    // The Road brush's quarter under a pointer resting on the ground of a
    // rural area.
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Crossers", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("crossers.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    // (The tiles palette: in a window under 1400 its types are a
    // dropdown, M3 T14.)
    h.state_mut().palette.tiles = true;
    h.run_steps(2);
    // Corners (1, 1) and (1, 2) raised twice: tile (1, 1) slopes up to its
    // west.
    h.get_by_label("Raise/Lower").click();
    h.run_steps(2);
    for corner in [(10.0, 10.0), (10.0, 20.0)] {
        for _ in 0..2 {
            let at = h.state().area_views[&area]
                .screen_pos(glam::Vec3::new(corner.0, corner.1, 0.0))
                .unwrap();
            h.hover_at(at);
            for pressed in [true, false] {
                let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
                h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
            }
            h.run_steps(3);
        }
    }
    h.get_by_label("Road").click();
    h.run_steps(2);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        if let Some(o) = &mut view.orbit {
            o.pitch = 40f32.to_radians();
            o.yaw = -60f32.to_radians();
        }
    }
    h.run_steps(3);
    // The pointer over tile (1, 1), near its west edge: the triangle should
    // be under it.
    let at = h.state().area_views[&area].screen_pos(glam::Vec3::new(13.0, 15.0, 2.0)).unwrap();
    h.hover_at(at);
    h.run_steps(3);
    shoot(&mut h, &dir, "crosser-cursor");
}

#[test]
#[ignore]
fn area_fog() {
    // Medieval City 2's thick fog, from a toolset's usual distance.
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module, tilesets};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let city = tilesets(&game).into_iter().find(|t| t.name == "Medieval City 2").unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Fog", &mut rng).unwrap();
    let spec = AreaSpec { name: "City".into(), tileset: city.resref, width: 16, height: 16 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("fog.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.fog = true;
        if let Some(o) = &mut view.orbit {
            o.pitch = 25f32.to_radians();
            o.distance = 60.0;
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "area-fog");
}

#[test]
#[ignore]
fn city_tile_selection() {
    // Medieval City 2 builds its ground above its tiles' heights: the
    // selection lies on it, not under it.
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module, tilesets};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let city = tilesets(&game).into_iter().find(|t| t.name == "Medieval City 2").unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Tiles", &mut rng).unwrap();
    let spec = AreaSpec { name: "City".into(), tileset: city.resref, width: 8, height: 8 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("city-tiles.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.tile_mode = true;
        view.tile_selection = (1..7).flat_map(|x| [(x, 2), (x, 3)]).collect();
        if let Some(o) = &mut view.orbit {
            o.pitch = 12f32.to_radians();
            o.distance = 70.0;
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "city-tile-selection");
}

#[test]
#[ignore]
fn tile_preview() {
    // A barn under the pointer before it is placed.
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Preview", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 6,
        height: 6,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("preview.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        if let Some(o) = &mut view.orbit {
            o.pitch = 40f32.to_radians();
            o.yaw = -60f32.to_radians();
            o.distance = 55.0;
        }
    }
    h.get_by_label("Groups").click();
    h.run_steps(2);
    h.get_by_label("Barn 1 2x2").click();
    h.run_steps(2);
    let at = h.state().area_views[&area].screen_pos(glam::Vec3::new(25.0, 25.0, 0.0)).unwrap();
    h.hover_at(at);
    h.run_steps(5);
    shoot(&mut h, &dir, "tile-preview");
}

#[test]
#[ignore]
fn area_properties_advanced() {
    // The shader flags in rows of their own, clear of Variables.
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Props", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("props.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    let are = ResKey::new(area, ResType::ARE);
    app.blueprint_pages.insert((are, GffPath::root()), "Advanced");
    // (A loading screen with a picture, to see it under the choice.)
    let edit = mg_edit::Edit::SetField {
        key: are,
        path: GffPath::root(),
        label: "LoadScreenID".into(),
        value: Some(mg_gff::Value::Word(2)),
    };
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AreaProperties(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::AreaProperties(area), (260.0, 70.0), (780.0, 650.0));
    h.run_steps(3);
    shoot(&mut h, &dir, "area-properties-advanced");
}

#[test]
#[ignore]
fn area_properties_grass() {
    // The Grass page beside the area's view: the tileset's grass off, the
    // area's own on grass (red) and on stone.
    use mg_area::grass::{GrassLook, GrassOverride};
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Props", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("grass.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.palette_dock = false;
    let are = ResKey::new(area, ResType::ARE);
    app.blueprint_pages.insert((are, GffPath::root()), "Grass");
    let git = ResKey::new(area, ResType::GIT);
    let look = |texture: &str, color: [f32; 3]| GrassLook {
        texture: texture.into(),
        density: 6.0,
        height: 1.0,
        ambient: color,
        diffuse: color,
    };
    let red = GrassOverride { material: 3, look: look("grass", [0.8, 0.2, 0.1]) };
    let stone = GrassOverride { material: 4, look: look("ttz_grass", [0.4, 0.7, 0.3]) };
    let mut overrides = mg_gff::Struct::new(mg_area::grass::OVERRIDES_ID);
    overrides.set(mg_area::grass::LIST, mg_gff::Value::List(vec![red.item(), stone.item()]));
    let mut edits = mg_area::grass::edits(git, mg_area::grass::disabled_plan(None, true));
    edits.push(mg_edit::Edit::SetField {
        key: git,
        path: mg_area::grass::properties_path(),
        label: mg_area::grass::OVERRIDES.into(),
        value: Some(mg_gff::Value::Struct(overrides)),
    });
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AreaProperties(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.target = glam::Vec3::new(20.0, 20.0, 0.0);
        (o.pitch, o.yaw, o.distance) = (35f32.to_radians(), -60f32.to_radians(), 14.0);
    }
    place(&mut h, &mg_ui::Tab::AreaProperties(area), (800.0, 70.0), (580.0, 760.0));
    h.run_steps(3);
    shoot(&mut h, &dir, "area-properties-grass");
}

#[test]
#[ignore]
fn area_ghost() {
    // A placeable chosen in the palette: see-through under the pointer.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        if let Some(o) = &mut view.orbit {
            // Close, on open cobbles, the square behind it. (Under the
            // middle of the view the other area shots have, it stood
            // half in the tower's wall, before a banner, and hardly
            // showed.)
            o.pitch = 45f32.to_radians();
            o.yaw = 125f32.to_radians();
            o.distance = 16.0;
            o.target = glam::Vec3::new(50.3, 37.4, 4.0);
        }
    }
    h.state_mut().palette.selected = Some(ResKey::parse("plc_statue1", ResType::UTP).unwrap());
    h.run_steps(3);
    let rect = h.state().area_views[&area].rect;
    h.event(egui::Event::PointerMoved(rect.center()));
    h.run_steps(5);
    shoot(&mut h, &dir, "area-ghost");
}

#[test]
#[ignore]
fn area_box_select() {
    // A box dragged over objects in Select Objects, the button still
    // held: the accent's fill, faint, inside the accent's line.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        // (As `area_ghost`'s: open cobbles, the square behind.)
        o.pitch = 45f32.to_radians();
        o.yaw = 125f32.to_radians();
        o.distance = 16.0;
        o.target = glam::Vec3::new(50.3, 37.4, 4.0);
    }
    h.run_steps(3);
    let rect = h.state().area_views[&area].rect;
    let from = rect.center() + egui::vec2(-220.0, -160.0);
    let to = rect.center() + egui::vec2(200.0, 140.0);
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(1);
    let button = egui::PointerButton::Primary;
    let modifiers = egui::Modifiers::NONE;
    h.event(egui::Event::PointerButton { pos: from, button, pressed: true, modifiers });
    h.run_steps(1);
    for step in 1..=8 {
        h.event(egui::Event::PointerMoved(from + (to - from) * (step as f32 / 8.0)));
        h.run_steps(1);
    }
    h.run_steps(3);
    shoot(&mut h, &dir, "area-box-select");
}

#[test]
#[ignore]
fn area_items() {
    // Items lying in an area, selected: a cloak (the game's folded one, in
    // the cloak's colors), a healer's kit, a gem and a potion, each with
    // its box.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    let git = ResKey::new(area, ResType::GIT);
    let first = {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.list("List").map_or(0, <[_]>::len)
    };
    let mut edits = Vec::new();
    {
        let app = h.state();
        let game = app.game.as_deref().unwrap();
        let item =
            |r: mg_core::ResRef| mg_module::gff_root(None, game, &ResKey::new(r, ResType::UTI));
        let placing = mg_module::instances::Placing { game, item: &item };
        let blueprint = |name: &str| item(mg_core::ResRef::from_str(name).unwrap()).unwrap();
        let mut cloak = blueprint("nw_it_medkit001");
        cloak.set("BaseItem", mg_gff::Value::Int(80));
        cloak.set("ModelPart1", mg_gff::Value::Byte(1));
        // (Shiny colors: their palettes' alpha, about half, is how much
        // of the environment map shows, as the game draws them.)
        for (field, color) in
            [("Cloth1Color", 56), ("Cloth2Color", 57), ("Leather1Color", 58), ("Leather2Color", 59)]
        {
            cloak.set(field, mg_gff::Value::Byte(color));
        }
        let items = [
            cloak,
            blueprint("nw_it_medkit001"),
            blueprint("nw_it_gem001"),
            blueprint("nw_it_mpotion001"),
        ];
        for (i, uti) in items.iter().enumerate() {
            let at = mg_module::instances::Placement {
                position: [49.0 + i as f32 * 1.2, 37.4, 4.0],
                rotation: 0.0,
            };
            let mut s =
                mg_module::instances::instance(&placing, ResType::UTI, uti, at, &[]).unwrap();
            // (On the cobbles there.)
            s.set("ZPosition", mg_gff::Value::Float(4.0));
            edits.push(mg_edit::Edit::insert_item(git, GffPath::root(), "List", first + i, s));
        }
    }
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Items", edits)));
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        // (By their places in the area's list of items.)
        view.selection = (0..4).map(|i| (mg_area::ObjectKind::Item, first + i)).collect();
        if let Some(o) = &mut view.orbit {
            o.pitch = 40f32.to_radians();
            o.yaw = 125f32.to_radians();
            o.distance = 6.0;
            o.target = glam::Vec3::new(50.8, 37.4, 4.0);
        }
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "area-items");
}

#[test]
#[ignore]
fn area_dropped_cloaks() {
    // Aurora's probe of cloaks lying in an area (captures/items/, made for
    // a builder's report after 1.32.1): the game's cloak, colors 0, the
    // shiny 56 to 59, 61 (all environment map) and a potion, in a row
    // across the middle of a grass area, from above as Aurora's
    // `cloaks-top.png` shows them.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let module = mg_testkit::aurora_capture!("items/zz_cloaks.mod");
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&module);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("field").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    for (name, pitch, distance) in [("top", 89.0f32, 9.0), ("tilted", 55.0, 9.0)] {
        {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            if let Some(o) = &mut view.orbit {
                o.pitch = pitch.to_radians();
                o.yaw = -90f32.to_radians();
                o.distance = distance;
                o.target = glam::Vec3::new(20.5, 20.0, 0.0);
            }
        }
        h.run_steps(5);
        shoot(&mut h, &dir, &format!("area-dropped-cloaks-{name}"));
    }
}

/// The tiles palette of a tileset whose palette is the one Moonglow makes
/// of its `.set` (Tileset › Make Palette, `mg tileset-palette`), in the
/// module over the game's: as it was made before (flat) and now
/// (features and groups in a folder a terrain).
#[test]
#[ignore]
fn generated_tileset_palette() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let set_key = ResKey::parse("tcm02", ResType::SET).unwrap();
    let set = mg_set::Tileset::parse(&game.resman.get(&set_key).unwrap(), Default::default());
    let (palette, _) = mg_module::tileset::palette(&set.unwrap());
    // (As the generator made it before: every leaf in its category.)
    let mut flat = palette.clone();
    if let Some(mg_gff::Value::List(main)) = flat.root.get_mut("MAIN") {
        for category in main.iter_mut() {
            fn leaves(s: &mg_gff::Struct, out: &mut Vec<mg_gff::Struct>) {
                for i in s.list("LIST").unwrap_or(&[]) {
                    if i.get("LIST").is_some() { leaves(i, out) } else { out.push(i.clone()) }
                }
            }
            let mut out = Vec::new();
            leaves(category, &mut out);
            category.set("LIST", mg_gff::Value::List(out));
        }
    }
    for (name, itp) in [("flat", flat), ("folders", palette)] {
        let mut rng = fastrand::Rng::with_seed(7);
        let mut m = new_module(&game, "Palette", &mut rng).unwrap();
        let spec = AreaSpec {
            name: "Keep".into(),
            tileset: mg_core::ResRef::from_str("tcm02").unwrap(),
            width: 4,
            height: 4,
        };
        let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
        m.set_gff(ResKey::parse("tcm02palstd", ResType::ITP).unwrap(), &itp).unwrap();
        let path = mg_testkit::scratch_dir(&format!("screens-palette-{name}")).join("p.mod");
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.set_render_state(rs.clone());
        app.settings.game_shaders = Some(false);
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1200.0, 900.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        h.run_steps(5);
        h.state_mut().palette.tiles = true;
        for _ in 0..10 {
            h.run_steps(2);
        }
        shoot(&mut h, &dir, &format!("tileset-palette-{name}"));
        // Its first features folder opened.
        if name == "folders" {
            h.get_by_label("Features").click();
            h.run_steps(3);
            // (The folder, above the terrain brush of its name.)
            h.get_all_by_label("Cobble").next().unwrap().click();
            h.run_steps(3);
            shoot(&mut h, &dir, "tileset-palette-folders-open");
        }
    }
}

/// A tile's textures (Leoendethas' request): in Tile Properties, wide and
/// as narrow as it is beside the area, in a tile's view and in the
/// tileset editor; on the game's own `ttr01` and, where `MOONGLOW_HAKS`
/// has it, The Domains of Dread's (`tdod_t_dhd.hak`), whose tiles are
/// drawn with materials (`tile-textures-*.png`).
#[test]
#[ignore]
fn tile_textures() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let tdod =
        mg_testkit::builder_hak_dirs().into_iter().find(|d| d.join("tdod_t_dhd.hak").is_file());
    // (The game's ttr01 tile 10; tile 145 of TDoD's, its brick walls and
    // roofs drawn with materials.)
    let mut runs = vec![("base", None, 10)];
    if let Some(haks) = &tdod {
        runs.push(("tdod", Some(haks.join("tdod_t_dhd.hak")), 145));
    } else {
        eprintln!("no tdod_t_dhd.hak in MOONGLOW_HAKS: the game's tiles alone");
    }
    for (name, hak, tile) in runs {
        let user = mg_testkit::scratch_dir(&format!("screens-tile-textures-{name}"));
        std::fs::create_dir_all(user.join("hak")).unwrap();
        if let Some(hak) = &hak {
            mg_testkit::link_or_copy(hak, &user.join("hak/tdod_t_dhd.hak")).unwrap();
        }
        let install = GameInstall::new(&root, Some(user.clone()), "en");
        let game = mg_rules::GameData::open(&install).unwrap();
        let mut rng = fastrand::Rng::with_seed(7);
        let mut m = new_module(&game, "Textures", &mut rng).unwrap();
        let tileset = mg_core::ResRef::from_str("ttr01").unwrap();
        let spec = AreaSpec { name: "Field".into(), tileset, width: 4, height: 4 };
        let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.list_mut("Tile_List").unwrap()[5].set("Tile_ID", mg_gff::Value::Int(tile));
        m.set_gff(key, &are).unwrap();
        if hak.is_some() {
            let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
            let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
            let list = mg_module::attach::hak_list(&ifo.root, &["tdod_t_dhd".to_string()]);
            ifo.root.set("Mod_HakList", list);
            m.set_gff(ifo_key, &ifo).unwrap();
        }
        let path = user.join("textures.mod");
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
        app.set_render_state(rs.clone());
        app.open_module(&path);
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(5);
        // Tile Properties of tile (1, 1), from the tile menu, its
        // Textures opened.
        h.state_mut().area_views.get_mut(&area).unwrap().tile_mode = true;
        h.run_steps(2);
        let pos = h.state().area_views[&area].screen_pos(glam::Vec3::new(15.0, 15.0, 0.0)).unwrap();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Default::default(),
            });
        }
        h.run_steps(2);
        popup_item(&h, "Tile Properties").click();
        settle(&mut h);
        // (The Right Dock's Tile Properties panel, as wide as the dock.)
        h.get_by_label_contains("Textures of ").click();
        h.run_steps(20);
        shoot(&mut h, &dir, &format!("tile-textures-{name}-properties"));
        h.state_mut().area_views.get_mut(&area).unwrap().tile_mode = false;
        h.run_steps(2);
        // The tile's view.
        let view = mg_ui::Tab::Tile { tileset, tile: tile as u32 };
        h.state_mut().actions.push(mg_ui::Action::OpenTab(view.clone()));
        h.run_steps(5);
        place(&mut h, &view, (40.0, 40.0), (1300.0, 820.0));
        for _ in 0..10 {
            h.run_steps(2);
        }
        shoot(&mut h, &dir, &format!("tile-textures-{name}-tile-view"));
        h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![view]));
        h.run_steps(3);
        // The tileset editor, on a copy of the tileset the game reads.
        let set = h.state().game.as_ref().unwrap().resman.get(&ResKey::new(tileset, ResType::SET));
        let set = set.unwrap().into_owned();
        let set_path = user.join("ttr01.set");
        std::fs::write(&set_path, set).unwrap();
        mg_ui::tileset_view::open_path(h.state_mut(), set_path);
        h.run_steps(3);
        h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
        h.state_mut().tilesets[0].tile = Some(tile as usize);
        h.run_steps(3);
        let editor = mg_ui::Tab::Tileset(h.state().tilesets[0].id);
        place(&mut h, &editor, (40.0, 20.0), (900.0, 870.0));
        h.run_steps(20);
        shoot(&mut h, &dir, &format!("tile-textures-{name}-tileset-editor"));
        // Its textures: its window's Textures panel, under its Preview
        // (M4's U20; the tile's page listed them under its fields before).
        assert!(h.query_by_label(mg_ui::tileset_view::TEXTURE_ROWS).is_some(), "Textures");
        shoot(&mut h, &dir, &format!("tile-textures-{name}-tileset-editor-scrolled"));
        // (Narrow: the window's right pane gives way, the page its own.)
        place(&mut h, &editor, (40.0, 20.0), (420.0, 870.0));
        h.run_steps(20);
        shoot(&mut h, &dir, &format!("tile-textures-{name}-tileset-editor-narrow"));
    }
}

/// The tiles palette's Gallery with a feature chosen by a click on its
/// picture, then W held with the pointer over the area's view: the
/// camera moves (br88), and the grid's margins either side (br88).
#[test]
#[ignore]
fn tile_gallery_keys() {
    use egui::accesskit::Role;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.settings.palette_gallery = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    h.state_mut().palette.tiles = true;
    h.state_mut().palette.filter = "wall".into();
    for _ in 0..40 {
        h.run_steps(2);
    }
    let view = egui::pos2(500.0, 450.0);
    h.hover_at(view);
    h.run_steps(2);
    let count = h
        .query_all_by(|n| n.role() == Role::List && n.label().as_deref() == Some("Groups"))
        .next()
        .and_then(|g| g.accesskit_node().data().size_of_set())
        .expect("a grid of groups");
    h.get_by(|n| {
        n.role() != Role::List
            && n.data().size_of_set() == Some(count)
            && n.data().position_in_set() == Some(1)
    })
    .click();
    for _ in 0..20 {
        h.run_steps(2);
    }
    h.hover_at(view);
    h.run_steps(2);
    shoot(&mut h, &dir, "tile-gallery-keys-chosen");
    let event = |pressed| egui::Event::Key {
        key: egui::Key::W,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(event(true));
    h.run_steps(4);
    h.event(event(false));
    h.run_steps(2);
    shoot(&mut h, &dir, "tile-gallery-keys-after-w");
}

#[test]
#[ignore]
fn tile_gallery() {
    // The tiles palette's Gallery: each terrain's and crosser's tiles as
    // pictures under it; one chosen.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.settings.palette_gallery = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    h.state_mut().palette.tiles = true;
    for _ in 0..40 {
        h.run_steps(2);
    }
    shoot(&mut h, &dir, "tile-gallery");
    // Every heading opened: the tiles as pictures, as the blueprint
    // palettes' Gallery draws theirs.
    // (The palette's: the module tree's Expand All is another.)
    let palette = apart(&h, "Tiles").rect().right();
    let fold =
        h.get_all_by_label("Expand All").find(|n| n.rect().left() > palette - 300.0).unwrap();
    fold.click();
    // The features first: groups, as pictures of their tiles together.
    for _ in 0..60 {
        h.run_steps(2);
    }
    shoot(&mut h, &dir, "tile-gallery-groups");
    // A group of several tiles, each in its place.
    h.state_mut().palette.filter = "2x2".into();
    for _ in 0..60 {
        h.run_steps(2);
    }
    shoot(&mut h, &dir, "tile-gallery-2x2");
    h.state_mut().palette.filter.clear();
    h.run_steps(4);
    h.get_by_label("Bridge").scroll_to_me();
    for _ in 0..40 {
        h.run_steps(2);
    }
    shoot(&mut h, &dir, "tile-gallery-open");
    // A tile's view, as a double click on its picture opens it.
    let tileset = mg_core::ResRef::from_str("tcn01").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Tile { tileset, tile: 10 }));
    for _ in 0..10 {
        h.run_steps(2);
    }
    shoot(&mut h, &dir, "tile-view");
}

#[test]
#[ignore]
fn area_paint() {
    // The placeable brush: two placeables chosen, Paint on; its circle on
    // the ground and the dab a press would lay, see-through.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        if let Some(o) = &mut view.orbit {
            o.pitch = 35f32.to_radians();
            o.yaw = -55f32.to_radians();
            o.distance *= 0.25;
            o.target.x -= 8.0;
        }
    }
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(ResKey::parse("plc_tree", ResType::UTP).unwrap());
        app.palette.chosen = vec![ResKey::parse("plc_shrub", ResType::UTP).unwrap()];
        app.paint = true;
        app.settings.paint.radius_cm = 600;
        app.settings.paint.density = 3;
    }
    h.run_steps(3);
    // A stroke across the square, let go; then the pointer beside it.
    let rect = h.state().area_views[&area].rect;
    let (from, to) =
        (rect.center() + egui::vec2(-260.0, 40.0), rect.center() + egui::vec2(-60.0, 120.0));
    let button = |h: &mut Harness<'_, Moonglow>, pos, pressed| {
        let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
        h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
        h.run_steps(1);
    };
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(2);
    button(&mut h, from, true);
    for k in 1..=10 {
        h.event(egui::Event::PointerMoved(from + (to - from) * (k as f32 / 10.0)));
        h.run_steps(1);
    }
    button(&mut h, to, false);
    h.event(egui::Event::PointerMoved(rect.center() + egui::vec2(-120.0, -60.0)));
    h.run_steps(5);
    shoot(&mut h, &dir, "area-paint");
    // A row of benches dragged out.
    {
        let app = h.state_mut();
        app.palette.selected = Some(ResKey::parse("plc_bench", ResType::UTP).unwrap());
        app.palette.chosen.clear();
        app.settings.paint.row = true;
        app.settings.paint.gap_cm = 40;
    }
    let (from, to) =
        (rect.center() + egui::vec2(-160.0, 170.0), rect.center() + egui::vec2(100.0, 200.0));
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(2);
    button(&mut h, from, true);
    for k in 1..=10 {
        h.event(egui::Event::PointerMoved(from + (to - from) * (k as f32 / 10.0)));
        h.run_steps(1);
    }
    h.run_steps(3);
    // (The row is shot laid: see-through, it hardly shows here.)
    button(&mut h, to, false);
    h.event(egui::Event::PointerMoved(to + egui::vec2(40.0, -40.0)));
    h.run_steps(3);
    shoot(&mut h, &dir, "area-paint-row");
    // A fill of barrels and woodpiles being dragged out, its grid turned
    // 30° by E: its rectangle on the ground, the pieces see-through, each
    // by its own size.
    {
        let app = h.state_mut();
        app.palette.selected = Some(ResKey::parse("plc_barrel", ResType::UTP).unwrap());
        app.palette.chosen = vec![ResKey::parse("plc_woodpile", ResType::UTP).unwrap()];
        (app.settings.paint.row, app.settings.paint.fill) = (false, true);
        app.settings.paint.gap_cm = 20;
    }
    let (from, to) =
        (rect.center() + egui::vec2(-330.0, 60.0), rect.center() + egui::vec2(-170.0, 170.0));
    h.event(egui::Event::PointerMoved(from));
    h.run_steps(2);
    for _ in 0..2 {
        h.key_press(egui::Key::E);
        h.run_steps(1);
    }
    button(&mut h, from, true);
    for k in 1..=10 {
        h.event(egui::Event::PointerMoved(from + (to - from) * (k as f32 / 10.0)));
        h.run_steps(1);
    }
    h.run_steps(3);
    shoot(&mut h, &dir, "area-paint-fill");
    button(&mut h, to, false);
    h.run_steps(3);
}

/// The README's screenshots, of the original campaign's first chapter,
/// into `target/test-output/readme/`. They're cut above the Bottom Dock
/// (whose log shows the install's path) when copied to `docs/images`.
#[test]
#[ignore]
fn readme_screenshots() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("readme");
    let chapter = root.join("data/nwm/Chapter1.nwm");
    let harness = || {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.set_render_state(rs.clone());
        // (No area opens with the module: one behind the windows would
        // show at their edges.)
        app.settings.no_last_area = true;
        app.open_module(&chapter);
        // (The area's shot opens the palette beside it; the others are
        // windows alone.)
        app.palette_dock = false;
        let mut h = Harness::builder()
            // (The README's pictures are cut from (8, 8) to (1592, 808),
            // above the log, as JPEG at quality 88 or PNG of 256 colors:
            // 1022 high since the shell (M3), whose Bottom Dock begins 46
            // points higher, under the editor area, over the Status Bar.)
            .with_size(egui::vec2(1600.0, 1022.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        // (Module Properties, which the module opens in the editor area,
        // closed: its OK and Cancel showed under the floating windows.)
        h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::ModuleProperties));
        h.run_steps(3);
        assert!(h.state().dock.find_tab(&mg_ui::Tab::ModuleProperties).is_none());
        h
    };
    let key = |name: &str, t: ResType| ResKey::parse(name, t).unwrap();

    // The area view, with the palette beside it.
    {
        let mut h = harness();
        let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        h.run_steps(3);
        show_palette(h.state_mut());
        h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Placeable;
        h.state_mut().palette.tiles = false;
        h.run_steps(5);
        {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            for k in [
                mg_area::ObjectKind::Trigger,
                mg_area::ObjectKind::Encounter,
                mg_area::ObjectKind::Sound,
                mg_area::ObjectKind::Waypoint,
            ] {
                view.show[k.index()] = false;
            }
            view.show_start = false;
            view.grid = false;
            if let Some(o) = &mut view.orbit {
                o.pitch = 34f32.to_radians();
                o.yaw = -55f32.to_radians();
                o.distance *= 0.42;
                o.target.x -= 8.0;
            }
        }
        h.run_steps(10);
        shoot(&mut h, &dir, "area");
    }

    // Aribeth's conversation.
    {
        let mut h = harness();
        let dlg = mg_ui::Tab::Dialog(key("m1q1faribeth", ResType::DLG));
        h.state_mut().actions.push(mg_ui::Action::OpenTab(dlg.clone()));
        h.run_steps(3);
        place(&mut h, &dlg, (250.0, 70.0), (1320.0, 725.0));
        h.run_steps(5);
        shoot(&mut h, &dir, "conversation");
    }

    // Aribeth: her blueprint beside her model.
    {
        let mut h = harness();
        let utc = key("m1q1faribeth", ResType::UTC);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(utc)));
        h.run_steps(3);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(utc)));
        h.run_steps(3);
        // (Side by side, nothing of the editor's form under the model's
        // window, and no gap between them, where what is behind showed. Each
        // is put twice: egui holds a window inside the screen by the size it
        // had the frame before (its `Area`'s constrain), so the model's
        // window, opened wider than it is put, was pushed back to x 820; put
        // again once it is narrow, it stays. Moonglow re-puts so in its own
        // two cases (`lib.rs`'s `remember_window_sizes`, `track.aim`, and a
        // NUI design's window put back narrow).)
        let model = mg_ui::Tab::Model(utc);
        for (tab, x, w) in [(mg_ui::Tab::Blueprint(utc), 250.0, 760.0), (model, 1010.0, 580.0)] {
            for _ in 0..2 {
                place(&mut h, &tab, (x, 70.0), (w, 725.0));
                h.run_steps(5);
            }
        }
        h.run_steps(20);
        let shown =
            h.query_all_by_label("m1q1faribeth.utc").map(|n| n.rect().left()).fold(0.0, f32::max);
        assert!(shown > 1010.0, "the model's tab at its window's place, not at {shown}");
        shoot(&mut h, &dir, "creature");
    }

    // A script.
    let mut h = harness();
    let script = mg_ui::Tab::Script(key("m1q3_formosa_9", ResType::NSS));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    h.run_steps(3);
    place(&mut h, &script, (250.0, 70.0), (1320.0, 725.0));
    h.run_steps(5);
    let _ = h.query_all_by_label("Compile").next();
    shoot(&mut h, &dir, "script");
}

/// Moves and sizes a tab's window.
fn place(h: &mut Harness<'_, Moonglow>, tab: &mg_ui::Tab, at: (f32, f32), size: (f32, f32)) {
    let path = h.state().dock.find_tab(tab).unwrap();
    if let Some(w) = h.state_mut().dock.get_window_state_mut(path.surface) {
        w.set_position(egui::pos2(at.0, at.1)).set_size(egui::vec2(size.0, size.1));
    }
}

/// `tab` in a narrow window of its own (docked, it is taken out first): a
/// window that fits its pane scrolls and wraps in it (GitHub issue 38).
fn narrow(h: &mut Harness<'_, Moonglow>, tab: &mg_ui::Tab) {
    let path = h.state().dock.find_tab(tab).unwrap();
    if h.state_mut().dock.get_window_state_mut(path.surface).is_none() {
        let rect = egui::Rect::from_min_size(egui::pos2(150.0, 60.0), egui::vec2(420.0, 620.0));
        h.state_mut().dock.detach_tab(path, rect);
        h.run_steps(3);
    }
    place(h, tab, (150.0, 60.0), (420.0, 620.0));
    h.run_steps(4);
}

/// The Plugins tab with the plugin host's fixture plugins installed and
/// one enabled, the console open (`target/test-output/screens-plugins/`).
#[test]
#[ignore]
fn plugins_window() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-plugins");
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.plugin_dir =
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-plugin/tests/fixtures"));
    app.load_plugins();
    app.enable_plugin("example.tag-conventions", true);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    app.plugins.console = "return ctx.module:resources(\"utc\")".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("Console").click();
    h.run();
    shoot(&mut h, &dir, "plugins");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::Plugins]));
    h.run();
    // (The menu's, not the Welcome page's chapter link.)
    let link = egui::accesskit::Role::Link;
    h.get_all_by_label("Plugins").find(|n| n.accesskit_node().role() != link).unwrap().click();
    h.run();
    shoot(&mut h, &dir, "plugins-menu");
    h.key_press(egui::Key::Escape);
    h.run();

    // Install from File: what it said, and the question before it
    // replaces one installed (in a plugins folder of this test's own).
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../mg-plugin/tests/fixtures/tag-conventions");
    let plugin = mg_plugin::Plugin::load(&fixture).unwrap();
    let archive = dir.join("tag-conventions-1.0.0.zip");
    std::fs::write(&archive, mg_plugin::pack(&plugin).unwrap()).unwrap();
    h.state_mut().plugin_dir = Some(dir.join("plugins"));
    h.state_mut().load_plugins();
    h.state_mut().install_plugin_from(&archive);
    h.run();
    shoot(&mut h, &dir, "plugins-installed");
    h.state_mut().install_plugin_from(&archive);
    h.run();
    h.run();
    shoot(&mut h, &dir, "plugins-replace");
}

/// What API 0.6 added, with the examples enabled, in
/// `target/test-output/screens-plugin-kinds/`: File › Export with the
/// plugins' exporters (`plugin-export-menu`), a wizard's page saying what
/// its check objects to (`plugin-wizard-check`) and its next page
/// (`plugin-wizard-page`), the panel beside the window
/// (`plugin-panel`), and Manage Plugins listing what they add
/// (`plugin-kinds-window`).
#[test]
#[ignore]
fn plugin_kinds() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-plugin-kinds");
    let project = dir.join("module");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    for (name, tag) in [("guard", "gate_guard"), ("captain", "CAPTAIN")] {
        let mut g = mg_gff::Gff::new(*b"UTC ");
        g.root.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
        m.set_gff(ResKey::parse(name, ResType::UTC).unwrap(), &g).unwrap();
    }
    let mut are = mg_gff::Gff::new(*b"ARE ");
    are.root.set(
        "Name",
        mg_gff::Value::LocString(mg_core::LocString::from_text(
            mg_core::Language::ENGLISH,
            mg_core::Gender::Male,
            "The Tavern",
        )),
    );
    m.set_gff(ResKey::parse("tavern", ResType::ARE).unwrap(), &are).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.plugin_dir =
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples"));
    app.load_plugins();
    for id in ["example.creature-sheet", "example.store-wizard", "example.module-overview"] {
        app.enable_plugin(id, true);
    }
    app.open_module(&project);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("File").click();
    h.run();
    h.get_by_label("Export").hover();
    h.run();
    h.get_by_label("Export").click();
    h.run();
    shoot(&mut h, &dir, "plugin-export-menu");
    h.key_press(egui::Key::Escape);
    h.key_press(egui::Key::Escape);
    h.run();

    // The wizard, its pages in the job's window.
    h.state_mut().background_jobs = true;
    h.state_mut().actions.push(mg_ui::Action::RunPluginEntry {
        kind: mg_ui::plugin_kinds::Added::Wizard,
        plugin: "example.store-wizard".into(),
        id: "new-store".into(),
    });
    let shows = |h: &mut Harness<'_, Moonglow>, label: &str| {
        let started = std::time::Instant::now();
        while h.query_by_label(label).is_none() {
            assert!(started.elapsed().as_secs() < 60, "{label:?} never showed");
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.step();
        }
        h.step();
    };
    shows(&mut h, "Page 1 of 3");
    let field = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput
            && n.value().as_deref() == Some("General Store")
    };
    let name = h.get(egui_kittest::kittest::by().predicate(field));
    let id = name.accesskit_node().id();
    name.focus();
    h.step();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label("Next >").click();
    shows(&mut h, "A store needs a name.");
    shoot(&mut h, &dir, "plugin-wizard-check");
    h.get_by(move |n| n.id() == id).focus();
    h.step();
    h.event(egui::Event::Text("Iron Hand".into()));
    h.step();
    h.step();
    h.get_by_label("Next >").click();
    shows(&mut h, "Iron Hand's prices");
    shoot(&mut h, &dir, "plugin-wizard-page");
    h.get_by_label("Next >").click();
    for _ in 0..100 {
        if !h.state().busy() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    h.state_mut().background_jobs = false;

    // The panel, with the guard chosen in the palette.
    h.state_mut().palette.selected = Some(ResKey::parse("guard", ResType::UTC).unwrap());
    h.state_mut().actions.push(mg_ui::Action::RunPluginEntry {
        kind: mg_ui::plugin_kinds::Added::Panel,
        plugin: "example.module-overview".into(),
        id: "overview".into(),
    });
    h.run_steps(4);
    shoot(&mut h, &dir, "plugin-panel");

    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    h.run_steps(3);
    h.get_by_label("Panel: Module Overview").scroll_to_me();
    h.run_steps(3);
    shoot(&mut h, &dir, "plugin-kinds-window");
}

/// A project's plugins (the builder-tags example in a project's
/// `plugins/`): the question when it is opened (`project-plugins-ask`),
/// the Plugins tab with it allowed (`project-plugins-window`), and its
/// settings' form (`plugin-settings`), in
/// `target/test-output/screens-project-plugins/`.
#[test]
#[ignore]
fn project_plugins() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-project-plugins");
    let project = dir.join("project");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    std::fs::create_dir_all(&project).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[plugins.\"example.builder-tags\"]\nprefix = \"KRZ_\"\n",
    )
    .unwrap();
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/plugins/examples/builder-tags");
    let into = project.join("plugins/builder-tags");
    std::fs::create_dir_all(&into).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(example.join(file), into.join(file)).unwrap();
    }
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.plugin_dir =
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-plugin/tests/fixtures"));
    app.load_plugins();
    app.open_module(&project);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    shoot(&mut h, &dir, "project-plugins-ask");
    h.get_by_label("Allow").click();
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Plugins));
    // (Steps: the tab coming to the front changes the Status Bar's words,
    // which asks for a frame more.)
    h.run_steps(4);
    h.try_run().unwrap_or_else(|e| panic!("the Plugins tab at rest: {e}"));
    h.get_by_label("This Project's Plugins").scroll_to_me();
    h.run_steps(4);
    h.try_run().unwrap_or_else(|e| panic!("scrolled, at rest: {e}"));
    shoot(&mut h, &dir, "project-plugins-window");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::Plugins]));
    h.state_mut().open_plugin_settings("example.builder-tags");
    if let Some(form) = h.state_mut().plugins.settings_form.as_mut() {
        form.values.insert("code".into(), mg_plugin::SettingValue::Text("ab".into()));
    }
    h.run();
    shoot(&mut h, &dir, "plugin-settings");
    // The kinds API 0.5 added (`plugin-settings-kinds`), with a value of
    // the team's kept wrong, to tidy.
    let kinds = dir.join("installed/kinds");
    std::fs::create_dir_all(&kinds).unwrap();
    std::fs::write(
        kinds.join("plugin.cfg"),
        "[plugin]\nid = \"test.kinds\"\nname = \"Kinds\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \
         \"MIT\"\n\n[setting]\nid = \"scale\"\nlabel = \"Scale\"\ntype = \"float\"\nmin = 0\nmax = \
         4\ndefault = 1.5\n\n[setting]\nid = \"objects\"\nlabel = \"Objects\"\ntype = \"list\"\n\
         choices = \"creature, door, placeable, trigger\"\ndefault = \"door\"\n\n[setting]\nid = \
         \"words\"\nlabel = \"Words\"\ntype = \"list\"\ndefault = \"inn, tavern\"\n\n[setting]\nid \
         = \"tint\"\nlabel = \"Tint\"\ntype = \"color\"\ndefault = \"#336699\"\n\n[setting]\nid = \
         \"code\"\nlabel = \"Code\"\npattern = \"[a-z]{2}\"\ndefault = \"ab\"\n\n[setting]\nid = \
         \"out\"\nlabel = \"Output folder\"\ntype = \"path\"\npick = \"folder\"\n\n[setting]\nid = \
         \"most\"\nlabel = \"Most\"\ntype = \"int\"\nmax = 9\nscope = \"project\"\n",
    )
    .unwrap();
    std::fs::write(kinds.join("main.luau"), "local mg = require(\"@moonglow\")\n").unwrap();
    let team = project.join("moonglow.toml");
    let text = std::fs::read_to_string(&team).unwrap();
    std::fs::write(&team, format!("{text}\n[plugins.\"test.kinds\"]\nmost = 40\n")).unwrap();
    h.state_mut().plugins.settings_form = None;
    h.state_mut().plugin_dir = Some(dir.join("installed"));
    h.state_mut().open_module(&project);
    h.state_mut().load_plugins();
    h.state_mut().plugins.project_asking.clear();
    h.state_mut().open_plugin_settings("test.kinds");
    if let Some(form) = h.state_mut().plugins.settings_form.as_mut() {
        form.values.insert("code".into(), mg_plugin::SettingValue::Text("xyz".into()));
    }
    h.run();
    h.run();
    shoot(&mut h, &dir, "plugin-settings-kinds");
}

/// The application with `app`'s NUI window `key` open in a window of
/// `size`, at the top left of the room under the toolbar.
fn nui_harness(app: Moonglow, key: ResKey, size: (f32, f32)) -> Harness<'static, Moonglow> {
    let mut app = app;
    let tab = mg_ui::Tab::Nui(key);
    app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(size.0 + 40.0, size.1 + 110.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    place(&mut h, &tab, (20.0, 90.0), size);
    h.run_steps(3);
    h
}

/// The NUI designer's header's control `name` clicked (M4's U18), and the
/// frames run.
fn nui_click(h: &mut Harness<'_, Moonglow>, name: &str) {
    h.get_by_label(mg_ui::nui_names::NUI_HEADER).get_by_label(name).click();
    h.run();
}

/// The NUI designer's page `name` chosen in its header's switch.
fn nui_page(h: &mut Harness<'_, Moonglow>, name: &str) {
    let header = h.get_by_label(mg_ui::nui_names::NUI_HEADER);
    header.get_by_label(mg_ui::nui_names::PAGE).get_by_label(name).click();
    h.run();
}

/// In the NUI designer's View popover (opened, then closed with Escape):
/// `choice` chosen in the combo box `row`, or with no `choice` the check
/// row `row` clicked.
fn nui_view(h: &mut Harness<'_, Moonglow>, row: &str, choice: Option<&str>) {
    nui_click(h, mg_ui::nui_names::VIEW);
    match choice {
        Some(choice) => {
            let combo =
                egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox).label(row);
            h.get(combo).click();
            h.run();
            h.get_all_by_label(choice).last().unwrap().click();
        }
        None => h.get_all_by_label(row).last().unwrap().click(),
    }
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
}

/// The NUI Creator's list of problems (`nui-problems.png`): a window with
/// many findings, a few of them long and some with a fix beside them, a
/// line each; and a narrow one (`nui-problems-narrow.png`).
#[test]
#[ignore]
fn nui_problems() {
    use serde_json::json;
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let key = ResKey::parse("nui_test", ResType::JUI).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("nui_test".into()));
    let mut window = mg_nui::window();
    let mut controls = Vec::new();
    for i in 0..40 {
        controls.push(match i % 4 {
            0 => json!({"type": "textedit", "label": format!("Name {i}"), "max": 0}),
            1 => json!({"type": "button", "id": "same", "label": format!("Button {i}")}),
            2 => json!({"type": "label", "value": format!("Label {i}"), "width": 9000.0,
                "draw_list": [], "draw_list_scissor": true}),
            _ => json!({"type": "combo", "elements": "none", "value": {"bind": format!("b{i}")}}),
        });
    }
    window["root"]["children"] = controls.into();
    app.ws.as_mut().unwrap().module.set(key, serde_json::to_vec_pretty(&window).unwrap());
    let tab = mg_ui::Tab::Nui(key);
    let mut h = nui_harness(app, key, (1200.0, 700.0));
    h.run_steps(3);
    shoot(&mut h, &dir, "nui-problems");
    place(&mut h, &tab, (20.0, 90.0), (520.0, 700.0));
    shoot(&mut h, &dir, "nui-problems-narrow");
}

/// The NUI Creator's Import… asking about a window the module has
/// otherwise (`nui-import-ask.png`), in front of the Creator.
#[test]
#[ignore]
fn nui_import() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let files = mg_testkit::scratch_dir("screens-nui-import");
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-nui/tests/data");
    for file in ["crier.jui", "crier.txt"] {
        std::fs::copy(data.join(file), files.join(file)).unwrap();
    }
    let dialogs =
        NoDialogs { open_many: vec![vec![files.join("crier.jui")]], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    let mut m = mg_module::Module::new();
    m.set(
        ResKey::parse("crier", ResType::JUI).unwrap(),
        serde_json::to_vec(&mg_nui::window()).unwrap(),
    );
    app.ws = Some(mg_edit::Workspace::new(m));
    let key = ResKey::parse("crier", ResType::JUI).unwrap();
    let mut h = nui_harness(app, key, (900.0, 560.0));
    h.state_mut().actions.push(mg_ui::Action::ImportNui);
    h.run_steps(4);
    shoot(&mut h, &dir, "nui-import-ask");
}

/// The NUI Creator on a window of settings (`nui-editor.png`), the preview
/// in its Hover state at 150% (`nui-hover-150.png`), a list
/// (`nui-list.png`), Interact (`nui-interact.png`, `-narrow`), groups,
/// a chart and draw layers (`nui-controls.png`), Events & variants
/// (`nui-events.png`) and a narrow window (`nui-compact.png`). Pictures of
/// the editor to look at: what the game draws is the client's to say.
#[test]
#[ignore]
fn nui_creator() {
    use mg_nui::{Binding, Settings};
    use serde_json::json;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let key = ResKey::parse("nui_test", ResType::JUI).unwrap();
    let config_key = ResKey::parse("nui_test", ResType::TXT).unwrap();
    let new = |install: Option<GameInstall>| {
        let mut app = Moonglow::new(install, Box::new(NoDialogs::default()));
        app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
        app.run(mg_ui::Action::NewNui("nui_test".into()));
        app
    };
    let mut sample = new(Some(GameInstall::new(&root, None, "en")));
    let mut window = mg_nui::window();
    window["title"] = "Character settings".into();
    window["geometry"]["w"] = 460.0.into();
    window["geometry"]["h"] = 330.0.into();
    window["root"]["children"][0]["value"] = "Customize your interface".into();
    let mut input = mg_nui::template("textedit");
    input["value"] = json!({"bind":"player_name"});
    let mut check = mg_nui::template("check");
    check["label"] = "Show tooltips".into();
    check["value"] = json!({"bind":"show_tooltips"});
    let mut button = mg_nui::template("button");
    button["label"] = "Save settings".into();
    button["id"] = "save_settings".into();
    let mut combo = mg_nui::template("combo");
    combo["elements"] = json!([["Polski", 0], ["English", 1]]);
    let mut picture = mg_nui::template("image");
    picture["value"] = "nui_button_a".into();
    picture["height"] = 42.0.into();
    window["root"]["children"]
        .as_array_mut()
        .unwrap()
        .splice(1..2, [input, check, combo, mg_nui::template("progress"), picture, button]);
    let mut settings = Settings::default();
    settings.bindings.insert(
        "player_name".into(),
        Binding { value: "Łukasz — Żółw".into(), ..Default::default() },
    );
    settings
        .bindings
        .insert("show_tooltips".into(), Binding { value: true.into(), ..Default::default() });
    let set = |app: &mut Moonglow, window: &serde_json::Value, settings: &Settings| {
        let module = &mut app.ws.as_mut().unwrap().module;
        module.set(key, serde_json::to_vec_pretty(window).unwrap());
        module.set(config_key, settings.bytes());
    };
    set(&mut sample, &window, &settings);
    let tab = mg_ui::Tab::Nui(key);
    let mut h = nui_harness(sample, key, (1350.0, 960.0));
    place(&mut h, &tab, (20.0, 90.0), (1200.0, 850.0));
    h.run_steps(3);
    h.get_by_label("Canvas Button · Save settings").click();
    h.run();
    // Drawn with the game's skin, pictures and fonts, or the pictures are
    // not the editor's: Resources says where each came from, and what
    // was not found.
    assert!(h.query_by_label_contains("resource issue").is_none(), "the skin and fonts found");
    nui_view(&mut h, "Resources", None);
    for found in ["fnt_maintext.ttf —", "nui_button_a."] {
        assert!(h.query_all_by_label_contains(found).next().is_some(), "{found} found");
    }
    nui_view(&mut h, "Resources", None);
    shoot(&mut h, &dir, "nui-editor");
    nui_view(&mut h, "State", Some("Hover"));
    nui_view(&mut h, "UI scale", Some("150%"));
    nui_view(&mut h, "Clean view", None);
    shoot(&mut h, &dir, "nui-hover-150");

    // A list and controls that take input.
    let mut list = mg_nui::template("list");
    list["row_count"] = 5.into();
    list["row_height"] = 28.0.into();
    list["row_template"] = json!([
        [{"type":"label","value":{"bind":"items"},"text_halign":1},220.0,true],
        [{"type":"check","label":"Active","value":{"bind":"active"}},110.0,false]
    ]);
    window["geometry"]["h"] = 380.0.into();
    window["root"]["children"] = json!([
        {"type":"label","value":"Inventory settings","height":30.0},
        list,
        mg_nui::template("slider"),
        {"type":"button","label":"Apply","id":"apply","height":30.0}
    ]);
    settings.bindings.insert(
        "items".into(),
        Binding {
            value: json!(["Miecz", "Łuk", "Tarcza", "Zbroja", "Pierścień"]),
            ..Default::default()
        },
    );
    settings.bindings.insert(
        "active".into(),
        Binding { value: json!([true, false, false, true, false]), ..Default::default() },
    );
    set(h.state_mut(), &window, &settings);
    nui_view(&mut h, "UI scale", Some("100%"));
    nui_view(&mut h, "Clean view", None);
    h.get_by_label("Canvas List").click();
    h.run();
    h.get_by_label("Collapse List").click();
    h.run();
    shoot(&mut h, &dir, "nui-list");
    nui_click(&mut h, mg_ui::nui_names::INTERACT);
    h.get_by_label("Canvas Checkbox · Active · row 1").click();
    h.run();
    shoot(&mut h, &dir, "nui-interact");
    place(&mut h, &tab, (20.0, 90.0), (1100.0, 800.0));
    h.run_steps(3);
    h.get_by_label("Canvas window").click();
    h.run();
    shoot(&mut h, &dir, "nui-interact-narrow");

    // A group that shows a variant, a chart, a color picker and draw layers.
    window["title"] = json!("Views, charts and drawing");
    window["geometry"] = json!({"x":-1.0,"y":-1.0,"w":480.0,"h":450.0});
    window["root"]["children"] = json!([
        {"type":"group","id":"view_host","height":70.0,"children":[{"type":"label","value":"Main view · native group"}]},
        {"type":"row","children":[{"type":"button","id":"next","label":"Show details","height":32.0},{"type":"button","id":"mg_close","label":"Close","height":32.0}]},
        {"type":"chart","height":100.0,"value":[{"type":0,"legend":"XP","color":{"r":80,"g":180,"b":240,"a":255},"data":[0.0,2.0,1.0,4.0]}]},
        {"type":"color_picker","height":45.0,"value":{"r":80,"g":180,"b":240,"a":255}},
        {"type":"spacer","height":100.0,"draw_list_scissor":true,"draw_list":[
            {"type":7,"rect":{"x":8.0,"y":8.0,"w":160.0,"h":75.0},"color":{"r":173,"g":142,"b":96,"a":255},"line_thickness":2.0},
            {"type":4,"rect":{"x":18.0,"y":26.0,"w":145.0,"h":40.0},"text":"Draw layer","font":""},
            {"type":0,"points":[195.0,70.0,260.0,20.0,320.0,65.0,395.0,15.0],"color":{"r":80,"g":180,"b":240,"a":255},"line_thickness":3.0}
        ]}
    ]);
    settings.variants.insert("details".into(), json!({"type":"label","value":"Details view"}));
    settings.handlers = vec![mg_nui::Handler {
        event: "click".into(),
        element: "next".into(),
        action: mg_nui::Action::Variant { group: "view_host".into(), variant: "details".into() },
        extra: Default::default(),
    }];
    set(h.state_mut(), &window, &settings);
    place(&mut h, &tab, (20.0, 90.0), (1350.0, 960.0));
    h.run_steps(3);
    h.get_by_label("Canvas Button · Show details").click();
    h.run();
    shoot(&mut h, &dir, "nui-controls");
    nui_page(&mut h, "Events & Variants");
    shoot(&mut h, &dir, "nui-events");
    // Draw layers deep in the tree, in Layers' pane: their rows cut short
    // at the pane's edge, not past it.
    let mut deep = json!({"type":"spacer","id":"deep_drawing","height":40.0,"draw_list":[
        {"type":7,"rect":{"x":8.0,"y":8.0,"w":60.0,"h":20.0},"color":{"r":173,"g":142,"b":96,"a":255},"line_thickness":2.0},
        {"type":4,"rect":{"x":10.0,"y":10.0,"w":80.0,"h":20.0},"text":"Deep","font":""}
    ]});
    // (Nine lines first: the rectangle is the tenth, its row's name the
    // longest a draw layer has.)
    let line = json!({"type":6,"points":[0.0,0.0,10.0,10.0],"color":{"r":80,"g":180,"b":240,"a":255},"line_thickness":1.0});
    let list = deep["draw_list"].as_array_mut().unwrap();
    for _ in 0..9 {
        list.insert(0, line.clone());
    }
    for _ in 0..16 {
        deep = json!({"type":"col","children":[deep]});
    }
    window["root"]["children"] = json!([deep]);
    set(h.state_mut(), &window, &mg_nui::Settings::default());
    nui_page(&mut h, "Design");
    h.run_steps(3);
    h.get_by_label("Draw layer 11 · Text").scroll_to_me();
    h.run_steps(3);
    shoot(&mut h, &dir, "nui-draw-layers-narrow");

    // One GPU device at a time: this harness goes before the next is made.
    drop(h);
    // (Its Properties the window's right pane, a panel, not a menu: M4's
    // U18.)
    let mut compact = nui_harness(new(None), key, (640.0, 720.0));
    compact.run();
    shoot(&mut compact, &dir, "nui-compact");
}

/// The Creator's fields: an image without a picture and a dropdown's option
/// without a label, their fields' hints (`nui-hints-image.png`,
/// `nui-hints-options.png`), and Split source while a window is typed in
/// its source, the field not left (`nui-split-typing.png`): the canvas
/// shows what is typed.
#[test]
#[ignore]
fn nui_fields() {
    use serde_json::json;
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let key = ResKey::parse("fields", ResType::JUI).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("fields".into()));
    let mut window = mg_nui::window();
    window["root"]["children"] = json!([
        {"type":"image","value":"","height":40.0},
        {"type":"combo","id":"choice","value":0,"height":30.0,"elements":[["",0],["Second",1]]},
        {"type":"button","id":"mg_close","label":"Close","height":30.0}
    ]);
    app.ws.as_mut().unwrap().module.set(key, serde_json::to_vec_pretty(&window).unwrap());
    let mut h = nui_harness(app, key, (1200.0, 800.0));
    h.get_by_label_contains("Canvas Image").click();
    h.run();
    shoot(&mut h, &dir, "nui-hints-image");
    h.get_by_label_contains("Canvas Dropdown").click();
    h.run();
    shoot(&mut h, &dir, "nui-hints-options");
    nui_view(&mut h, "Layout", Some("Split source"));
    let typed = json!({"version":1,"title":"Typed, not yet left","geometry":{"x":-1.0,"y":-1.0,"w":360.0,"h":220.0},
        "root":{"type":"col","children":[{"type":"label","value":"Shown as it is typed","height":40.0},
        {"type":"button","id":"mg_close","label":"Close","height":30.0}]}});
    let field = h
        .get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.contains("\"version\"")))
        .expect("the source field");
    field.click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.event(egui::Event::Text(serde_json::to_string_pretty(&typed).unwrap()));
    h.run();
    shoot(&mut h, &dir, "nui-split-typing");
}

/// The module tree's Delete… with what names what it deletes: a script a
/// creature spawns with and another script runs (`delete-named-script.png`),
/// an area another area's door leads into (`delete-named-area.png`), and
/// three resources chosen, the start area among them
/// (`delete-several.png`; `DELETE_SHOTS_ONE=1` takes the first two
/// alone).
#[test]
#[ignore]
fn delete_says_what_names_it() {
    use mg_gff::{Gff, Struct, Value};
    use mg_schema::{StructExt, git, ifo};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-delete-named");
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    let rr = |name: &str| mg_core::ResRef::from_str(name).unwrap();
    let tag = |s: &str| Value::String(s.as_bytes().to_vec());
    let mut m = mg_module::Module::new();
    let mut info = Gff::new(*b"IFO ");
    for area in ["start", "yard"] {
        let mut listed = ifo::MOD_AREA_LIST.new_item();
        listed.write(&ifo::mod_area_list::AREA_NAME, rr(area));
        info.root.items_mut(&ifo::MOD_AREA_LIST).push(listed);
        m.set(key(area, ResType::ARE), Gff::new(*b"ARE ").to_bytes().unwrap());
    }
    info.root.write(&ifo::MOD_ENTRY_AREA, rr("start"));
    m.set_info(&info).unwrap();
    let mut start = Gff::new(*b"GIT ");
    for (i, t) in ["GREETER", "GREETER_2", "INNKEEPER"].iter().enumerate() {
        let mut c = git::CREATURE_LIST.new_item();
        c.write(&git::creature_list::SCRIPT_SPAWN, rr("hello"));
        c.set("Tag", tag(t));
        c.set("XPosition", Value::Float(i as f32));
        start.root.items_mut(&git::CREATURE_LIST).push(c);
    }
    let mut door = Struct::new(8);
    door.set("Tag", tag("TO_YARD"));
    door.set("LinkedTo", tag("YARD_GATE"));
    start.root.set("Door List", Value::List(vec![door]));
    m.set_gff(key("start", ResType::GIT), &start).unwrap();
    let mut yard = Gff::new(*b"GIT ");
    let mut gate = Struct::new(8);
    gate.set("Tag", tag("YARD_GATE"));
    gate.set("LinkedTo", tag("TO_YARD"));
    yard.root.set("Door List", Value::List(vec![gate]));
    m.set_gff(key("yard", ResType::GIT), &yard).unwrap();
    m.set(key("hello", ResType::NSS), b"void main() { }\n".to_vec());
    m.set(
        key("caller", ResType::NSS),
        b"void main() {\n  ExecuteScript(\"hello\", OBJECT_SELF);\n}\n".to_vec(),
    );
    let path = scratch.join("delete.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().run(mg_ui::Action::DeleteDialog(key("hello", ResType::NSS)));
    shoot(&mut h, &dir, "delete-named-script");
    h.state_mut().confirm_delete = None;
    h.state_mut().run(mg_ui::Action::DeleteDialog(key("yard", ResType::ARE)));
    shoot(&mut h, &dir, "delete-named-area");
    h.state_mut().confirm_delete = None;
    if std::env::var_os("DELETE_SHOTS_ONE").is_none() {
        let chosen =
            [key("start", ResType::ARE), key("yard", ResType::ARE), key("caller", ResType::NSS)];
        h.state_mut().run(mg_ui::Action::DeleteChosenDialog(chosen.to_vec()));
        shoot(&mut h, &dir, "delete-several");
    }
}

/// The palette's Delete of a blueprint placed in two areas
/// (`palette-delete-1.png`, `-2` at twice the pixels), and of an item
/// blueprint, one lying in an area, whose window says the items held stay
/// (`palette-delete-item-1.png`, `-2`).
#[test]
#[ignore]
fn palette_delete_with_instances() {
    use mg_gff::{Gff, Struct, Value};
    use mg_schema::{StructExt, ifo};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-palette-delete");
    let key = |name: &str, t| ResKey::parse(name, t).unwrap();
    let rr = |name: &str| mg_core::ResRef::from_str(name).unwrap();
    let mut m = mg_module::Module::new();
    let mut info = Gff::new(*b"IFO ");
    for area in ["market", "harbor"] {
        let mut listed = ifo::MOD_AREA_LIST.new_item();
        listed.write(&ifo::mod_area_list::AREA_NAME, rr(area));
        info.root.items_mut(&ifo::MOD_AREA_LIST).push(listed);
        m.set(key(area, ResType::ARE), Gff::new(*b"ARE ").to_bytes().unwrap());
    }
    m.set_info(&info).unwrap();
    let placed = |id: u32, template: &str, tag: &str| {
        let mut s = Struct::new(id);
        s.set("TemplateResRef", Value::resref(rr(template)));
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        s
    };
    for (bp, t) in [("mg_gate", ResType::UTW), ("mg_lantern", ResType::UTI)] {
        let mut g = Gff::new(*b"UTW ");
        g.root.set("TemplateResRef", Value::resref(rr(bp)));
        m.set_gff(key(bp, t), &g).unwrap();
    }
    for (area, gates, lying) in [("market", 2, 1), ("harbor", 1, 0)] {
        let mut git = Gff::new(*b"GIT ");
        let names = ["WP_GATE_NORTH", "WP_GATE_SOUTH"];
        let list = (0..gates).map(|i| placed(5, "mg_gate", names[i])).collect();
        git.root.set("WaypointList", Value::List(list));
        let items = (0..lying).map(|_| placed(0, "mg_lantern", "LANTERN")).collect();
        git.root.set("List", Value::List(items));
        m.set_gff(key(area, ResType::GIT), &git).unwrap();
    }
    m.set(key("notes", ResType::NSS), b"void main() { }\n".to_vec());
    let path = scratch.join("palette-delete.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    for scale in [1.0, 2.0] {
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.settings.no_last_area = true;
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 700.0))
            .with_pixels_per_point(scale)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        h.state_mut().delete_blueprints(vec![key("mg_gate", ResType::UTW)]);
        assert!(h.state().palette_delete.is_some());
        shoot(&mut h, &dir, &format!("palette-delete-{scale}"));
        h.state_mut().palette_delete = None;
        h.state_mut().delete_blueprints(vec![key("mg_lantern", ResType::UTI)]);
        assert!(h.state().palette_delete.is_some());
        shoot(&mut h, &dir, &format!("palette-delete-item-{scale}"));
        h.state_mut().palette_delete = None;
        // The module tree's Delete… of the gate's blueprint and a script
        // chosen together: the same choice, in its window.
        let chosen = vec![key("mg_gate", ResType::UTW), key("notes", ResType::NSS)];
        h.state_mut().run(mg_ui::Action::DeleteChosenDialog(chosen));
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label("Reading the module's references…").is_none() {
                break;
            }
        }
        assert!(h.query_by_label("Delete with 3 Instances").is_some());
        shoot(&mut h, &dir, &format!("tree-delete-instances-{scale}"));
        h.state_mut().confirm_delete = None;
    }
}

/// Delete… on a NUI window whose event script has unsaved text in its
/// editor (`nui-delete-unsaved.png`), and Rename… on that event script,
/// which renames the window (`nui-rename-script.png`).
#[test]
#[ignore]
fn nui_delete_and_rename() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let key = ResKey::parse("shop", ResType::JUI).unwrap();
    let script = ResKey::parse("shop_e", ResType::NSS).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("shop".into()));
    let mut h = nui_harness(app, key, (1100.0, 700.0));
    h.get_by_label("Canvas Button · Close").click();
    h.run();
    // (Under the properties pane's edge: brought in sight first.)
    h.get_by_label("Edit Code").scroll_to_me();
    h.run_steps(4);
    h.get_by_label("Edit Code").click();
    h.run();
    assert!(h.query_by_label("shop_e.nss").is_some(), "the event script opened");
    h.state_mut().script_tools.jump = Some((script, 0));
    h.run();
    h.event(egui::Event::Text("// typed\n".into()));
    h.run();
    h.state_mut().run(mg_ui::Action::DeleteDialog(key));
    shoot(&mut h, &dir, "nui-delete-unsaved");
    h.state_mut().confirm_delete = None;
    h.state_mut().rename_dialog(script);
    shoot(&mut h, &dir, "nui-rename-script");
}

/// Properties on a dropdown with a long option, in the Creator's window as
/// it opens and in a narrow one (`nui-inspector-options.png`, `-narrow`):
/// Properties stays beside the canvas, not under it.
#[test]
#[ignore]
fn nui_inspector_options() {
    use serde_json::json;
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let key = ResKey::parse("options", ResType::JUI).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("options".into()));
    let mut window = mg_nui::window();
    window["root"]["children"] = json!([{
        "type":"row","children":[{
            "type":"combo","id":"language","value":0,"height":30.0,
            "elements":[["First",0],["An intentionally long option label that must remain editable inside Properties",2147483647]]
        }]
    }]);
    app.ws.as_mut().unwrap().module.set(key, serde_json::to_vec_pretty(&window).unwrap());
    let mut h = nui_harness(app, key, (1130.0, 760.0));
    h.get_by_label_contains("Canvas Dropdown").click();
    h.run();
    shoot(&mut h, &dir, "nui-inspector-options");
    place(&mut h, &mg_ui::Tab::Nui(key), (20.0, 90.0), (800.0, 760.0));
    shoot(&mut h, &dir, "nui-inspector-options-narrow");
}

/// A module's NUI windows for [`nui_saved_window`] and [`nui_saved_windows`]:
/// the module at NUI_PREVIEW_MODULE, read and never written, and its file
/// as it was.
fn nui_saved_module() -> (std::path::PathBuf, Vec<u8>, Vec<ResKey>) {
    let path =
        std::path::PathBuf::from(std::env::var("NUI_PREVIEW_MODULE").expect("NUI_PREVIEW_MODULE"));
    let before = std::fs::read(&path).unwrap();
    let only = std::env::var("NUI_PREVIEW_RESREF").ok();
    let keys = mg_module::Module::open(&path)
        .unwrap()
        .keys()
        .filter(|k| k.restype == ResType::JUI)
        .filter(|k| only.as_ref().is_none_or(|n| k.resref.to_string() == *n))
        .copied()
        .collect();
    (path, before, keys)
}

/// An environment variable the NUI preview tools need; without it they are
/// skipped (a plain `--ignored` run of the suite), saying so.
fn nui_var(name: &str) -> Option<String> {
    let value = std::env::var(name).ok();
    if value.is_none() {
        eprintln!("skipped: {name} is not set");
    }
    value
}

/// The application on the module at `path`, held in memory.
fn nui_saved_app(root: &std::path::Path, path: &std::path::Path) -> Moonglow {
    let mut app =
        Moonglow::new(Some(GameInstall::new(root, None, "en")), Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::open(path).unwrap()));
    app
}

/// The Creator on a window of a module made with it, as it opens: the
/// window NUI_PREVIEW_RESREF of the module NUI_PREVIEW_MODULE, to the file
/// NUI_PREVIEW_PNG. The module is not written.
#[test]
#[ignore]
fn nui_saved_window() {
    let (Some(output), Some(_)) = (nui_var("NUI_PREVIEW_PNG"), nui_var("NUI_PREVIEW_MODULE"))
    else {
        return;
    };
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let (path, before, keys) = nui_saved_module();
    let [key] = keys[..] else { panic!("NUI_PREVIEW_RESREF names one window of the module") };
    let mut h = nui_harness(nui_saved_app(&root, &path), key, (1600.0, 1040.0));
    themed(&mut h);
    h.run_steps(3);
    h.render().expect("render").save(output).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before, "the module is not written");
}

/// Every window of a module (NUI_PREVIEW_MODULE; one with
/// NUI_PREVIEW_RESREF) as the clean preview alone, at 100%, a PNG each in
/// NUI_PREVIEW_DIR: what is put beside the game client's screenshots.
/// NUI_PREVIEW_CLICK="Canvas Dropdown#2" clicks the second such control in
/// Interact first.
#[test]
#[ignore]
fn nui_saved_windows() {
    let (Some(dir), Some(_)) = (nui_var("NUI_PREVIEW_DIR"), nui_var("NUI_PREVIEW_MODULE")) else {
        return;
    };
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (path, before, keys) = nui_saved_module();
    for key in keys {
        // (One GPU device at a time: a window's harness goes with its turn.)
        let mut h = nui_harness(nui_saved_app(&root, &path), key, (1300.0, 1150.0));
        h.get_by_value("Editor").click();
        h.run();
        h.get_by_label("Preview only").click();
        h.run();
        h.get_by_label("Clean view").click();
        h.run();
        h.get_by_label("100%").click();
        h.run_steps(3);
        if let Ok(click) = std::env::var("NUI_PREVIEW_CLICK") {
            let (label, nth) = click.split_once('#').unwrap_or((&click, "1"));
            h.get_by_label("Interact").click();
            h.run();
            h.get_all_by_label(label).nth(nth.parse::<usize>().unwrap() - 1).unwrap().click();
            h.run_steps(3);
        }
        shoot(&mut h, &dir, &key.resref.to_string());
    }
    assert_eq!(std::fs::read(&path).unwrap(), before, "the module is not written");
}

/// The Advanced Search tab on a copy of the Original Campaign's first
/// chapter: the items giving a bonus to Set Trap, then its fighters.
#[test]
#[ignore]
fn advanced_search() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-advanced-search");
    let path = scratch.join("chapter1.mod");
    std::fs::copy(root.join("data/nwm/Chapter1.nwm"), &path).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AdvancedSearch));
    h.run_steps(3);
    use mg_ui::search::{AdvancedSearch, Condition, Kind};
    let mut d = AdvancedSearch {
        first: Condition {
            kind: Kind::ItemProperty,
            row: Some(52),
            subtype: Some(15),
            ..Default::default()
        },
        ..Default::default()
    };
    h.state_mut().advanced_search(&mut d);
    h.state_mut().advanced_search = d;
    shoot(&mut h, &dir, "advanced-search-property");
    let mut d = AdvancedSearch {
        first: Condition { kind: Kind::Class, row: Some(4), ..Default::default() },
        placed: Some(true),
        ..Default::default()
    };
    h.state_mut().advanced_search(&mut d);
    h.state_mut().advanced_search = d;
    shoot(&mut h, &dir, "advanced-search-class");
    // Fighters of 4 to 10 levels with Alertness (feat 0), and the change
    // to make to them open.
    let mut d = AdvancedSearch {
        first: Condition { kind: Kind::Class, row: Some(4), levels: (4, 10), ..Default::default() },
        and: vec![Condition { kind: Kind::Feat, row: Some(0), ..Default::default() }],
        placed: Some(true),
        ..Default::default()
    };
    h.state_mut().advanced_search(&mut d);
    h.state_mut().advanced_search = d;
    settle(&mut h);
    h.query_by_label_contains("Change the ").expect("the change").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "advanced-search-and");
    // Fighters of 4 to 10 levels or rogues (class 8), any of them,
    // without Alertness.
    let mut d = AdvancedSearch {
        first: Condition { kind: Kind::Class, row: Some(4), levels: (4, 10), ..Default::default() },
        and: vec![
            Condition { kind: Kind::Class, row: Some(8), ..Default::default() },
            Condition { kind: Kind::Feat, row: Some(0), not: true, ..Default::default() },
        ],
        any: true,
        placed: Some(true),
        ..Default::default()
    };
    h.state_mut().advanced_search(&mut d);
    h.state_mut().advanced_search = d;
    settle(&mut h);
    shoot(&mut h, &dir, "advanced-search-or-not");
    // Every fighter placed, and what opens together: one button for the
    // fighters of every area; then the items with an enhancement bonus,
    // those the placed objects hold apart from the blueprints.
    let mut d = AdvancedSearch {
        first: Condition { kind: Kind::Class, row: Some(4), ..Default::default() },
        placed: Some(true),
        ..Default::default()
    };
    h.state_mut().advanced_search(&mut d);
    h.state_mut().advanced_search = d;
    settle(&mut h);
    h.query_by_label_contains("together").expect("Edit together").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "advanced-search-together");
    // Opened: one window for the fighters of every area.
    if let Some(b) = h.query_by_label_contains("areas Together") {
        b.click();
        settle(&mut h);
        shoot(&mut h, &dir, "advanced-search-together-window");
        let tab = h
            .state()
            .dock
            .iter_all_tabs()
            .find_map(|(_, t)| matches!(t, mg_ui::Tab::Instances { .. }).then(|| t.clone()));
        h.state_mut().actions.push(mg_ui::Action::CloseTab(tab.expect("the fighters' tab")));
        settle(&mut h);
    }
    let mut d = AdvancedSearch {
        first: Condition { kind: Kind::ItemProperty, row: Some(6), ..Default::default() },
        ..Default::default()
    };
    h.state_mut().advanced_search(&mut d);
    h.state_mut().advanced_search = d;
    settle(&mut h);
    shoot(&mut h, &dir, "advanced-search-together-items");
    // Set a field on them, with Add where missing.
    h.query_by_label_contains("together").expect("Edit together").click();
    {
        let a = &mut h.state_mut().advanced_search.act;
        a.act = mg_ui::search::Act::SetField;
        (a.name, a.value, a.add) = ("Stolen".into(), "1".into(), true);
    }
    // (The change's section open since the fighters' search.)
    h.run_steps(4);
    shoot(&mut h, &dir, "advanced-search-add-missing");
}

/// Edit › Find and Replace Text… over Chapter 1, the Bottom Dock's tab
/// (a window before M4's U28): "Aribeth" found, the tags ticked too.
#[test]
#[ignore]
fn find_and_replace_text() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-find-replace");
    let path = scratch.join("chapter1.mod");
    std::fs::copy(root.join("data/nwm/Chapter1.nwm"), &path).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::H);
    h.run_steps(2);
    {
        let d = h.state_mut().text_replace.as_mut().unwrap();
        d.find = "Aribeth".into();
        d.with = "Aribeth de Tylmarande".into();
    }
    h.run();
    if let Some(tags) = h.query_by_label("Tags") {
        tags.click_accesskit();
    }
    h.run();
    h.get_by_label("Find").click_accesskit();
    h.run_steps(3);
    shoot(&mut h, &dir, "find-and-replace");
}

/// Find References for a talk-table line a blueprint, a script and a
/// hak's 2DA name (the last two where the tab finds them).
#[test]
#[ignore]
fn references_of_a_talk_table_line() {
    use mg_schema::{StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-strref");
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    let classes = b"2DA V2.0\n\n   Label Name\n0  Kz 16777300\n".to_vec();
    hak.add(mg_core::ResRef::from_str("classes").unwrap(), ResType::TWODA, classes).unwrap();
    std::fs::write(user.join("hak/kz_classes.hak"), hak.to_bytes().unwrap()).unwrap();
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    let mut item = ifo::MOD_HAK_LIST.new_item();
    item.write(&ifo::mod_hak_list::MOD_HAK, mg_schema::ExoString::from("kz_classes"));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(item);
    m.set_info(&info).unwrap();
    let mut sword = mg_gff::Gff::new(*b"UTI ");
    let named = mg_core::LocString { strref: mg_core::StrRef(16_777_300), strings: Vec::new() };
    sword.root.set("LocalizedName", mg_gff::Value::LocString(named));
    m.set_gff(ResKey::parse("kz_sword", ResType::UTI).unwrap(), &sword).unwrap();
    let script = b"void main()\n{\n    SpeakStringByStrRef(16777300);\n}\n".to_vec();
    m.set(ResKey::parse("kz_speak", ResType::NSS).unwrap(), script);
    let path = scratch.join("strref.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::FindStrRef(16_777_300));
    h.run_steps(4);
    shoot(&mut h, &dir, "references-strref");
}

/// Edit › Edit Areas Together… over Chapter 1: the areas, then (where the
/// window has it) those holding a value of MusicDay.
#[test]
#[ignore]
fn edit_areas_together() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-areas-together");
    let path = scratch.join("chapter1.mod");
    std::fs::copy(root.join("data/nwm/Chapter1.nwm"), &path).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    top_menu(&h, "Edit").click();
    h.run();
    h.get_by_label("Edit Areas Together…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "edit-areas-together");
    if h.query_by_label("Holding").is_some() {
        h.get_by_value("Anything").click();
        h.run();
        h.get_all_by_label("A field's value").last().unwrap().click();
        h.run();
        for (hint, text) in [("MusicDay, Fog*, OnEnter", "MusicDay"), ("any", "3*")] {
            let by = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some(hint);
            h.get(egui_kittest::kittest::by().predicate(by)).click();
            h.run();
            h.get(egui_kittest::kittest::by().predicate(by)).type_text(text);
            h.run();
        }
        h.run_steps(3);
        shoot(&mut h, &dir, "edit-areas-together-holding");
    }
}

/// Right-click menus, Properties last in each (Aurora's order): a
/// placed waypoint's in the area view, and the area's row in the module
/// tree.
#[test]
#[ignore]
fn context_menus() {
    use mg_module::ModuleLocation;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Menus", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp = game.resman.get(&ResKey::parse("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let bp = mg_gff::Gff::read(&bp).unwrap();
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [20.0, 20.0, 0.0], rotation: 0.3 };
    let waypoint = instance(&placing, ResType::UTW, &bp.root, at, &[]).unwrap();
    git.root.set("WaypointList", mg_gff::Value::List(vec![waypoint]));
    m.set_gff(git_key, &git).unwrap();
    let path = dir.join("context-menus.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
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
    let on_it = h.state().area_views[&area].screen_pos(glam::Vec3::new(20.0, 20.0, 0.0));
    right_click(&mut h, on_it.expect("in view"));
    shoot(&mut h, &dir, "menu-area-object");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let row = h.get_all_by_label_contains(&area.to_string()).last().unwrap().rect().center();
    right_click(&mut h, row);
    shoot(&mut h, &dir, "menu-tree-area");
}

/// Setup Store's pages as Aurora has them and as a project's
/// moonglow.toml makes them (its script, its store tag), and the
/// Duplicate Tags window a paste opens.
#[test]
#[ignore]
fn store_wizard_by_the_project_and_duplicate_tags() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_module::{Module, ModuleLocation};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let dir = mg_testkit::output_dir("screens");
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m: Module = new_module(&game, "Shop", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Market".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp = game.resman.get(&ResKey::parse("nw_bandit001", ResType::UTC).unwrap()).unwrap();
    let bp = mg_gff::Gff::read(&bp).unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let keeper = instance(&placing, ResType::UTC, &bp.root, at, &[]).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![keeper]));
    m.set_gff(git, &g).unwrap();
    let scratch = mg_testkit::scratch_dir("screens-store-project");
    let plain = scratch.join("plain");
    let project = scratch.join("project");
    m.save_as(&ModuleLocation::Folder(plain.clone())).unwrap();
    m.save_as(&ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[store]\nopen_script = \"tdod_vendor_open\"\ntag = \"{area}_STORE_{n}\"\n\
         blueprint = \"nw_storethief001\"\nkeeper_variable = \"tdod_store\"\n",
    )
    .unwrap();
    for (name, folder) in [("aurora", &plain), ("project", &project)] {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.open_module(folder);
        app.palette_dock = false;
        mg_ui::store_wizard::open(&mut app, area, "Creature List", 0);
        if name == "aurora" {
            app.store_wizard.as_mut().unwrap().store =
                mg_core::ResRef::from_str("nw_storethief001").ok();
        }
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        shoot(&mut h, &dir, &format!("setup-store-{name}-conversation"));
        h.get_by_label("Next >").click();
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("setup-store-{name}-store"));
        h.get_by_label("Next >").click();
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("setup-store-{name}-finish"));
        if name == "project" {
            h.state_mut().store_wizard = None;
            // (Shown as the builder's option says: Don't warn again.)
            h.state_mut().settings.warn_duplicate_tags = true;
            let made = |i: usize| mg_ui::tag_clash::Made {
                key: git,
                path: GffPath::root().item("WaypointList", i),
            };
            let clash = |tag: &str, count, unique: Option<&str>| mg_module::tags::Clash {
                tag: tag.into(),
                raw: tag.as_bytes().to_vec(),
                count,
                unique: unique.map(str::to_string),
                area: None,
            };
            // (An area's copy: the tags only counted, Retag All for them;
            // a script that spells one.)
            h.state_mut().tag_clash = Some(mg_ui::tag_clash::TagClash {
                what: "The copy of market".into(),
                clashes: vec![
                    clash("TDOD_START_KREZK", 2, Some("TDOD_START_*")),
                    clash("KREZK_RENTAL_DOOR", 3, None),
                ],
                objects: vec![
                    (made(1), "TDOD_START_KREZK".into()),
                    (made(2), "KREZK_RENTAL_DOOR".into()),
                ],
                others: 2,
                more: vec![(made(3), "WP_MARKET".into()), (made(4), "WP_WELL".into())],
                made: (1..5).map(made).collect(),
                scripts: vec!["kz_rental.nss line 14".into()],
                from_option: true,
                revision: 0,
            });
            shoot(&mut h, &dir, "duplicate-tags");
        }
    }
}

/// Verify Module's report with a fix beside its findings: a plugin's
/// (the tag-conventions fixture's) and the doctor's (a unique tag on two
/// waypoints); then one made.
#[test]
#[ignore]
fn verify_fixes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let work = mg_testkit::scratch_dir("screens-verify-fixes").join("chess");
    let mut m = mg_module::Module::open(&root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    let area = ResKey::parse("chess", ResType::GIT).unwrap();
    let mut g = m.gff(&area).unwrap().unwrap();
    let mut w = mg_gff::Struct::new(5);
    w.set("Tag", mg_gff::Value::String(b"TDOD_START_KREZK".to_vec()));
    w.set("XPosition", mg_gff::Value::Float(1.0));
    w.set("YPosition", mg_gff::Value::Float(1.0));
    g.root.set("WaypointList", mg_gff::Value::List(vec![w.clone(), w]));
    m.set_gff(area, &g).unwrap();
    // (The chess pieces' tags upper case: one finding of the plugin's.)
    let pieces: Vec<ResKey> = m.keys().filter(|k| k.restype == ResType::UTC).copied().collect();
    for key in pieces {
        let mut piece = m.gff(&key).unwrap().unwrap();
        let tag = piece.root.string("Tag").unwrap_or_default().to_ascii_uppercase();
        piece.root.set("Tag", mg_gff::Value::String(tag));
        m.set_gff(key, &piece).unwrap();
    }
    let mut guard = mg_gff::Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(b"gate_guard".to_vec()));
    m.set_gff(ResKey::parse("guard", ResType::UTC).unwrap(), &guard).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(work.clone())).unwrap();
    std::fs::write(work.join("moonglow.toml"), "[tags]\nunique = [\"TDOD_START_*\"]\n").unwrap();

    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&work);
    app.plugin_dir =
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-plugin/tests/fixtures"));
    app.load_plugins();
    app.enable_plugin("example.tag-conventions", true);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().log.clear();
    h.state_mut().actions.push(mg_ui::Action::Verify);
    h.run();
    shoot(&mut h, &dir, "verify-fixes");
    h.get_all_by_label("Upper-case this tag").next().unwrap().click();
    h.run();
    shoot(&mut h, &dir, "verify-fixed");
}

/// The Variables window's Add Set menu (the saved sets, Add from File…,
/// Manage Sets…, Open Sets Folder; Save to File… beside Save Set…), and
/// the Variable Sets window with a set being renamed and one deleted.
#[test]
#[ignore]
fn variable_sets() {
    use mg_ui::widgets::{FieldTarget, VarRow, VarTableEdit};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-variable-sets");
    let sets = scratch.join("variable-sets");
    let row = |n: &str, k: u32, v: &str| VarRow::new(n, k, v);
    for (name, rows) in [
        ("Loot chest", vec![row("MG_LOOT", 1, "3"), row("MG_LOOT_TABLE", 3, "chest_low")]),
        ("Locked door", vec![row("MG_LOCK_DC", 1, "25")]),
        ("Merchant", vec![row("MG_MARKUP", 2, "1.25")]),
    ] {
        mg_ui::var_sets::save(&sets, name, &rows).unwrap();
    }
    // (A file edited by hand that isn't a set: said so.)
    std::fs::write(sets.join("Guards.vars.json"), "{ \"variables\": [").unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse("nw_waypoint001", ResType::UTW).unwrap();
    let data = game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap().into_owned();
    let mut m = mg_module::Module::new();
    m.set(key, data);
    let path = scratch.join("sets.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    app.var_set_dir = Some(sets.clone());
    let mut edit = VarTableEdit::new(FieldTarget::new(key, GffPath::root(), "VarTable"), &[]);
    edit.rows = vec![row("MG_LOOT", 1, "9"), row("MG_GREETING", 3, "Well met")];
    app.var_edit = Some(edit);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 640.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    // The row: Add, Add Set, Save Set…, Copy Set, Paste Set and Save to
    // File… (Paste Set's tip shown), and in a narrow window.
    h.get_by_label("Paste Set").hover();
    h.run_steps(3);
    shoot(&mut h, &dir, "variables-copy-paste");
    h.set_size(egui::vec2(640.0, 640.0));
    h.hover_at(egui::pos2(5.0, 635.0));
    h.run_steps(4);
    shoot(&mut h, &dir, "variables-copy-paste-narrow");
    h.set_size(egui::vec2(1000.0, 640.0));
    h.run_steps(4);
    h.get_by_label("Add Set").click();
    shoot(&mut h, &dir, "variables-add-set-menu");
    // What a set holds, as the pointer rests on it.
    h.get_by_label("Loot chest").hover();
    h.run_steps(3);
    shoot(&mut h, &dir, "variables-add-set-tip");
    h.get_by_label("Manage Sets…").click();
    h.run_steps(3);
    h.get_all_by_label("Delete").last().unwrap().click();
    h.run_steps(3);
    h.get_all_by_label("Rename…").next().unwrap().click();
    h.run_steps(3);
    {
        let w = h.state_mut().var_edit.as_mut().unwrap().sets.as_mut().unwrap();
        w.renaming = Some(("Locked door".into(), "loot chest".into()));
    }
    shoot(&mut h, &dir, "variables-sets-window");
}

/// The Variables window without described variables and with a
/// project's (`variables.toml`): the names offered as one is typed, a
/// value chosen from its values, what the description finds wrong; the
/// Builder Code window, and the Area Wizard's ResRef by the code.
#[test]
#[ignore]
fn described_variables_and_the_builder_code() {
    use mg_module::{Module, ModuleLocation};
    use mg_ui::widgets::{FieldTarget, VarRow, VarTableEdit};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let dir = mg_testkit::output_dir("screens");
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m: Module = mg_module::new::new_module(&game, "Krezk", &mut rng).unwrap();
    let spec = mg_module::new::AreaSpec {
        name: "Market".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = mg_module::new::add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Placeable List", mg_gff::Value::List(vec![mg_gff::Struct::new(9)]));
    m.set_gff(git, &g).unwrap();
    let scratch = mg_testkit::scratch_dir("screens-described-variables");
    let plain = scratch.join("plain");
    let project = scratch.join("project");
    m.save_as(&ModuleLocation::Folder(plain.clone())).unwrap();
    m.save_as(&ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("variables.toml"),
        "undescribed = [\"tdod_*\"]\n\n\
         [tdod_workbench]\ntype = \"string\"\non = [\"placeable\"]\n\
         values = { forge = \"Smithing\", tanner = \"Leatherworking\", loom = \"Tailoring\", \
         carpenter = \"Woodworking\", fire = \"a kitchen, for Cooking\" }\n\
         help = \"The craft the bench serves: a player works within 5 m of it\"\n\n\
         [tdod_harvest]\ntype = \"string\"\non = [\"placeable\"]\nvalues = [\"herb\", \"ore\", \"timber\"]\n\n\
         [tdod_harvest_dc]\ntype = \"int\"\non = [\"placeable\"]\nmin = 1\nmax = 60\n\n\
         [tdod_light]\ntype = \"int\"\nvalues = { 1 = \"lit\" }\nhelp = \"A natural light against delirium, within 3.33 m\"\n\n\
         [tdod_lit]\ntype = \"int\"\non = [\"placeable\"]\nvalues = { 1 = \"lit\" }\n\n\
         [tdod_banker]\ntype = \"int\"\non = [\"creature\", \"placeable\"]\nvalues = { 1 = \"a banker\" }\n\n\
         [\"tdod_rental_*\"]\ntype = \"int\"\non = [\"placeable\"]\nhelp = \"A room's rent\"\n",
    )
    .unwrap();
    let rows = || {
        vec![
            VarRow::new("tdod_harvest", 3, "Herb"),
            VarRow::new("tdod_lit", 3, "1"),
            VarRow::new("tdod_harvest_dc", 1, "75"),
            VarRow::new("tdod_", 1, "0"),
        ]
    };
    for (name, folder) in [("plain", &plain), ("described", &project)] {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.open_module(folder);
        app.palette_dock = false;
        let path = GffPath::root().item("Placeable List", 0);
        let mut edit = VarTableEdit::new(FieldTarget::new(git, path, "VarTable"), &[]);
        edit.rows = rows();
        app.var_edit = Some(edit);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 640.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        // The last row's name, being typed (scrolled to in the list).
        h.get_all_by_value("tdod_").next().unwrap().scroll_to_me();
        at_rest(&mut h, |h| h.get_all_by_value("tdod_").next().unwrap().rect());
        h.get_all_by_value("tdod_").next().unwrap().click();
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("variables-{name}-typed"));
        if name == "described" {
            // Down twice: the third offered, marked.
            h.key_press(egui::Key::ArrowDown);
            h.key_press(egui::Key::ArrowDown);
            h.run_steps(3);
            shoot(&mut h, &dir, "variables-described-offer-keys");
            h.get_all_by_value("tdod_").next().unwrap().type_text("w");
            h.run_steps(2);
            h.get_by_label("tdod_workbench").click();
            h.run_steps(3);
            h.get_by_value("(choose)").click();
            h.run_steps(3);
            shoot(&mut h, &dir, "variables-described-choice");
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            h.state_mut().var_edit = None;
            h.run_steps(2);
            h.state_mut().builder_code =
                Some(mg_ui::builder_code::Draft { code: "ab".into(), root: project.clone() });
            shoot(&mut h, &dir, "builder-code");
            h.get_all_by_label("OK").last().unwrap().click();
            h.run_steps(3);
            h.state_mut().actions.push(mg_ui::Action::AreaWizard);
            h.run_steps(3);
            shoot(&mut h, &dir, "area-wizard-builder-code");
        }
    }
}

/// The Domains of Dread's builder proposal, C6 to C8: an area another
/// builder claimed (its banner, the module tree's marks), a merged area's
/// Tag about to change, a save of an unclaimed area, File › Project, the
/// question before a project's command first runs, and the Claims Table,
/// the Bottom Dock's tab (a window before M4's U28).
#[test]
#[ignore]
fn claims_and_project_commands() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-claims");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Krezk", &mut rng).unwrap();
    let mut areas = Vec::new();
    for name in ["Krezk Square", "Abbey Gate", "Mill"] {
        let spec = AreaSpec {
            name: name.into(),
            tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        areas.push(add_area(&mut m, &game, &spec, &mut rng).unwrap());
    }
    let project = mg_testkit::scratch_dir("screens-claims").join("krezk");
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[claims]\nfile = \"builders/claims.2da\"\nothers = \"read-only\"\nunclaimed = \"warn\"\n\n\
         [commands]\nupdate = \"bin/update\"\nsubmit = { run = \"bin/submit\", label = \"Submit for Review\" }\n",
    )
    .unwrap();
    std::fs::create_dir_all(project.join("builders")).unwrap();
    std::fs::write(
        project.join("builders/claims.2da"),
        format!(
            "2DA V2.0\n\n    Area             Builder  Status   Date        Tag\n\
             0   {:<16} cd       claimed  2026-10-20  ****\n\
             1   {:<16} ab       merged   2026-10-01  ****\n",
            areas[0], areas[1]
        ),
    )
    .unwrap();
    mg_module::project_file::ProjectFile::set_builder_code(&project, Some("ab")).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(false);
    app.settings.no_last_area = true;
    app.open_module(&project);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(areas[0])));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 760.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(6);
    shoot(&mut h, &dir, "claims-area-read-only");
    // A merged area: its note, and its Tag about to change.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(areas[1])));
    h.run_steps(6);
    let key = ResKey::new(areas[1], ResType::ARE);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Tag",
        vec![mg_edit::Edit::SetField {
            key,
            path: GffPath::root(),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"ABBEY_GATE_2".to_vec())),
        }],
    )));
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-protected-tag");
    h.get_by_label("Change It Anyway").click();
    h.run_steps(3);
    // An unclaimed area changed, and saved.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(areas[2])));
    h.run_steps(6);
    let key = ResKey::new(areas[2], ResType::ARE);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Tag",
        vec![mg_edit::Edit::SetField {
            key,
            path: GffPath::root(),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"MILL_2".to_vec())),
        }],
    )));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-save-unclaimed");
    h.get_by_label("Save Anyway").click();
    h.run_steps(3);
    // File › Project, and the question before a command first runs.
    h.get_by_label("File").click();
    h.run_steps(2);
    h.get_by_label("Project").hover();
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-project-menu");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::ProjectCommand("update".into()));
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-command-trust");
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run_steps(3);
    // The Builder Code window: a free code, and one that holds claims.
    for (code, name) in [("ef", "claims-builder-code-free"), ("cd", "claims-builder-code-taken")] {
        h.state_mut().builder_code =
            Some(mg_ui::builder_code::Draft { code: code.into(), root: project.clone() });
        h.run_steps(3);
        shoot(&mut h, &dir, name);
    }
    h.state_mut().builder_code = None;
    // Edit › Claims Table…, in the Bottom Dock: the table whole, Take
    // Over… asked, Hand To….
    top_menu(&h, "Edit").click();
    h.run_steps(2);
    h.get_by_label("Claims Table…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-table");
    h.get_by_label("Take Over…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-table-take-over");
    h.get_by_label("Hand To…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "claims-table-hand-to");
}

/// What a plugin says before a save (plugin API 0.4, `resource-saving`):
/// the House rules example's warning with its fix, and its refusal
/// (`target/test-output/screens-plugin-save/`).
#[test]
#[ignore]
fn plugin_save_warning() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-plugin-save");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let area = |tag: &str| {
        let mut are = mg_gff::Gff::new(*b"ARE ");
        are.root.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
        are.to_bytes().unwrap()
    };
    m.set(ResKey::parse("tavern", ResType::ARE).unwrap(), area("TAVERN"));
    let path = dir.join("rules.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    app.plugin_dir =
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plugins/examples"));
    app.load_plugins();
    app.enable_plugin("example.house-rules", true);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    // A new area whose tag is not upper case: a warning, with its fix.
    let key = ResKey::parse("cellar", ResType::ARE).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A cellar",
        vec![mg_edit::Edit::SetResource { key, data: Some(area("Cellar")) }],
    )));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::Save);
    shoot(&mut h, &dir, "plugin-save-warning");
    h.get_by_label("Cancel").click();
    h.run_steps(2);
    // And the tavern's tag changed too: a refusal, first.
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Tag",
        vec![mg_edit::Edit::SetField {
            key: ResKey::parse("tavern", ResType::ARE).unwrap(),
            path: GffPath::root(),
            label: "Tag".into(),
            value: Some(mg_gff::Value::String(b"INN".to_vec())),
        }],
    )));
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::Save);
    shoot(&mut h, &dir, "plugin-save-refused");
}

/// An armor whose left bicep and forearm are 0 (a builder's report: 0
/// couldn't be chosen): its Appearance page, the bicep's list open, and
/// the armor in the model viewer, the body's bare arm where its parts are
/// 0. `MG_SHOT` names the pictures (`before`, `after`).
#[test]
#[ignore]
fn armor_part_none() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-armor-part-none");
    let shot = std::env::var("MG_SHOT").unwrap_or_else(|_| "after".into());
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    let game = app.game.as_deref().unwrap();
    let data = game.resman.get_named("nw_aarcl001", ResType::UTI).unwrap().into_owned();
    let mut armor = mg_gff::Gff::read(&data).unwrap();
    for label in ["ArmorPart_LBicep", "ArmorPart_LFArm"] {
        armor.root.set(label, mg_gff::Value::Byte(0));
        armor.root.set(&mg_rules::items::wide_label(label), mg_gff::Value::Word(0));
    }
    let key = ResKey::parse("mg_armor_none", ResType::UTI).unwrap();
    let mut m = mg_module::Module::new();
    m.set_gff(key, &armor).unwrap();
    let path = dir.join("armor.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    app.blueprint_pages.insert((key, GffPath::root()), "Appearance");
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    shoot(&mut h, &dir, &format!("{shot}-appearance"));
    // (The list is named by its label.)
    h.get_all_by_label("Left bicep")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::ComboBox)
        .expect("the left bicep's list")
        .click();
    h.run_steps(3);
    shoot(&mut h, &dir, &format!("{shot}-bicep-list"));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Model(key)));
    h.run_steps(6);
    shoot(&mut h, &dir, &format!("{shot}-model"));
}

/// A plain TGA of one color, `w` by `h`: a picture of our own.
fn plain_tga(w: u16, h: u16, rgb: [u8; 3]) -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    t.extend(w.to_le_bytes());
    t.extend(h.to_le_bytes());
    t.extend([32, 8]);
    for _ in 0..u32::from(w) * u32::from(h) {
        t.extend([rgb[2], rgb[1], rgb[0], 255]);
    }
    t
}

/// A creature's portrait and an item's icon that both the module (red) and
/// one of its haks (blue) have: the game reads the hak's, as its resource
/// manager puts haks over the module, so the pictures are blue
/// (`hak-over-module-portrait.png`, `-icon.png`). `MG_SHOT` names them
/// (`before`, `after`).
#[test]
#[ignore]
fn pictures_a_hak_and_the_module_both_have() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-hak-over-module");
    let out = mg_testkit::output_dir("screens-hak-over-module");
    let shot = std::env::var("MG_SHOT").unwrap_or_else(|_| "after".into());
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let base = game.table("portraits").unwrap().get(129, "BaseResRef").unwrap().to_lowercase();
    let names: Vec<String> =
        "hlmst".chars().map(|s| format!("po_{base}{s}")).chain(["iit_gem_099".into()]).collect();
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    for n in &names {
        let r = mg_core::ResRef::from_str(n).unwrap();
        hak.add(r, ResType::TGA, plain_tga(64, 128, [40, 80, 230])).unwrap();
    }
    std::fs::write(user.join("hak/mg_pics.hak"), hak.to_bytes().unwrap()).unwrap();
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_TAG, ExoString::from("PICS"));
    let mut s = ifo::MOD_HAK_LIST.new_item();
    s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("mg_pics"));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
    m.set_info(&info).unwrap();
    for n in &names {
        m.set(ResKey::parse(n, ResType::TGA).unwrap(), plain_tga(64, 128, [230, 40, 40]));
    }
    let utc = ResKey::parse("nw_bartender", ResType::UTC).unwrap();
    m.set(utc, game.resman.get(&utc).unwrap().into_owned());
    let uti = ResKey::parse("mg_gem", ResType::UTI).unwrap();
    let mut gem =
        mg_gff::Gff::read(&game.resman.get_named("nw_it_gem001", ResType::UTI).unwrap()).unwrap();
    gem.root.set("ModelPart1", mg_gff::Value::Byte(99));
    m.set(uti, gem.to_bytes().unwrap());
    let path = dir.join("pics.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    for (key, page, name) in [(utc, "Basic", "portrait"), (uti, "Appearance", "icon")] {
        h.state_mut().blueprint_pages.insert((key, GffPath::root()), page);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        h.run_steps(4);
        shoot(&mut h, &out, &format!("{shot}-{name}"));
        h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::Blueprint(key)));
        h.run_steps(2);
    }
}

/// The resource browser searching for portraits.2da, which two haks of
/// the module have, the first over the second (a builder's report: only
/// the higher one was listed); and the lower hak's copy opened from its
/// row. `MG_SHOT` names the pictures (`before`, `after`).
#[test]
#[ignore]
fn browser_overridden_copies() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-browser-copies");
    let out = mg_testkit::output_dir("screens-browser-copies-shots");
    let shot = std::env::var("MG_SHOT").unwrap_or_else(|_| "after".into());
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    for name in ["mg_top", "mg_low"] {
        let mut w = mg_erf::ErfWriter::new(*b"HAK ");
        let table = format!("2DA V2.0\n\n LABEL BaseResRef\n0 {name} po_{name}\n").into_bytes();
        w.add(mg_core::ResRef::from_str("portraits").unwrap(), ResType::TWODA, table).unwrap();
        std::fs::write(user.join(format!("hak/{name}.hak")), w.to_bytes().unwrap()).unwrap();
    }
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_TAG, ExoString::from("COPIES"));
    for h in ["mg_top", "mg_low"] {
        let mut s = ifo::MOD_HAK_LIST.new_item();
        s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(h));
        info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
    }
    m.set_info(&info).unwrap();
    let path = dir.join("copies.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Resources));
    app.browser.filter = "portraits".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 700.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    shoot(&mut h, &out, &format!("{shot}-search"));
    // The lower hak's row, where there is one, opened.
    let Some(row) = h.query_by_label_contains("hak:mg_low") else { return };
    let at = h
        .get_all_by_label("portraits.2da")
        .map(|n| n.rect())
        .find(|r| (r.center().y - row.rect().center().y).abs() < 6.0)
        .expect("its name");
    h.get_all_by_label("portraits.2da").find(|n| n.rect() == at).unwrap().click_secondary();
    h.run_steps(2);
    apart(&h, "Open").click();
    h.run_steps(4);
    shoot(&mut h, &out, &format!("{shot}-copy"));
}

#[test]
#[ignore]
fn panes_folded() {
    // GitHub issue 10: each dock and pane beside the area (the Left
    // Dock, the palettes, the Bottom Dock's log) shown and folded away
    // (View's keys: Ctrl+Alt+1, 2 and 3; 0 for all), in a wide window, a
    // narrow one and at a high-DPI scale.
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let keys = egui::Modifiers::COMMAND | egui::Modifiers::ALT;
    let shots = [
        ("", (1400.0, 860.0), 1.0),
        ("-narrow", (760.0, 520.0), 1.0),
        ("-hidpi", (1000.0, 700.0), 2.0),
    ];
    for (name, size, scale) in shots {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.set_render_state(rs.clone());
        app.open_module(&root.join("data/nwm/Chapter1.nwm"));
        let mut h = Harness::builder()
            .with_size(egui::vec2(size.0, size.1))
            .with_pixels_per_point(scale)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        // (The Left Dock unfolded by hand, as a builder looking at it in a
        // window under 1500 has it: M3 T14.)
        unfold_left_dock(&mut h);
        h.run_steps(3);
        let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("panes{name}-shown"));
        // (The Left Dock's fold button under the pointer, lit.)
        h.get_by_label("Fold the Left Dock").hover();
        h.run_steps(30);
        shoot(&mut h, &dir, &format!("panes{name}-hover"));
        for (key, pane) in
            [(egui::Key::Num1, "tree"), (egui::Key::Num2, "palettes"), (egui::Key::Num3, "log")]
        {
            h.key_press_modifiers(keys, key);
            h.run_steps(4);
            shoot(&mut h, &dir, &format!("panes{name}-{pane}-folded"));
            h.key_press_modifiers(keys, key);
            h.run_steps(4);
        }
        h.key_press_modifiers(keys, egui::Key::Num0);
        h.run_steps(4);
        shoot(&mut h, &dir, &format!("panes{name}-all-folded"));
        h.key_press_modifiers(keys, egui::Key::Num0);
        h.run_steps(4);
        // (The palettes split off the middle's left, the pictures
        // `panes-palettes-left-*` of before: the palettes are the Right
        // Dock's panel since M3 T5, fixed there by ruling R5.)
    }
}

/// The module tree with a script's tab chosen (one far down a long list
/// of scripts, opened as from a script field's Edit): its row marked,
/// the Scripts group opened and brought into view.
#[test]
#[ignore]
fn module_tree_follows_the_tab_chosen() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let mut m = mg_module::Module::new();
    for n in 0..40 {
        let key = ResKey::parse(&format!("script_{n:02}"), ResType::NSS).unwrap();
        m.set(key, b"void main()\n{\n}\n".to_vec());
    }
    let path = dir.join("tree-follows.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    // (Options › General's Show the Tab Chosen in the Module Tree off
    // first: the tree as it was before, and as Aurora's is.)
    for (stays, name) in [(true, "tree-follows-script-off"), (false, "tree-follows-script")] {
        h.state_mut().settings.tree_stays = stays;
        let key = ResKey::parse(&format!("script_{}", if stays { 32 } else { 33 }), ResType::NSS);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key.unwrap())));
        h.run_steps(12);
        shoot(&mut h, &dir, name);
    }
}

/// The module tree's menu of several conversations chosen with Ctrl and
/// Shift (El Grillo's report: Delete… for them all), its Export submenu
/// with Export as Ink…, Twine…, Text… and CSV… (dansen9191's request),
/// the question about files there already, and the menu of a
/// conversation and a script together (Delete… and Export, no stories).
#[test]
#[ignore]
fn module_tree_several_conversations() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let out = dir.join("tree-stories");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    for name in ["ferry_man", "gate_guard", "innkeeper", "old_woman", "well_spirit"] {
        let mut g = mg_module::dialog::new_dialog();
        mg_module::dialog::add_node(&mut g, mg_module::dialog::Parent::Root, "Hello.");
        m.set(ResKey::parse(name, ResType::DLG).unwrap(), g.to_bytes().unwrap());
    }
    m.set(ResKey::parse("on_enter", ResType::NSS).unwrap(), b"void main() {}\n".to_vec());
    let path = dir.join("tree-stories.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    std::fs::write(out.join("gate_guard.ink"), "").unwrap();
    std::fs::write(out.join("innkeeper.ink"), "").unwrap();
    let dialogs = NoDialogs { folders: vec![out.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 700.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    h.run_steps(3);
    let right_click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(label).hover();
        h.run_steps(1);
        h.get_by_label(label).click_secondary();
        h.run_steps(3);
    };
    let submenu = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("Export").hover();
        h.run_steps(1);
        h.get_by_label("Export").click();
        h.run_steps(3);
    };
    h.get_by_label_contains("Conversations (").click();
    h.run_steps(2);
    h.get_by_label_contains("Scripts (").click();
    h.run_steps(2);
    h.get_by_label("gate_guard").click();
    h.run_steps(2);
    h.get_by_label("old_woman").click_modifiers(egui::Modifiers::SHIFT);
    h.run_steps(2);
    h.get_by_label("ferry_man").click_modifiers(egui::Modifiers::COMMAND);
    h.run_steps(2);
    right_click(&mut h, "innkeeper");
    shoot(&mut h, &dir, "tree-several-conversations");
    submenu(&mut h);
    shoot(&mut h, &dir, "tree-several-conversations-export");
    h.get_by_label("Export as Ink…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "tree-several-conversations-overwrite");
    h.get_all_by_label("Cancel").last().unwrap().click();
    h.run_steps(3);
    h.get_by_label("on_enter").click_modifiers(egui::Modifiers::COMMAND);
    h.run_steps(2);
    right_click(&mut h, "on_enter");
    submenu(&mut h);
    shoot(&mut h, &dir, "tree-several-mixed-export");
    // A conversation's editor opened, two others chosen in the tree, then
    // the first click in the editor: the two stay chosen, and their menu
    // is the menu of several (it was the one's, the editor's row alone
    // chosen).
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let ferry = ResKey::parse("ferry_man", ResType::DLG).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenResource(ferry));
    h.run_steps(6);
    h.get_by_label("innkeeper").click();
    h.run_steps(2);
    h.get_by_label("well_spirit").click_modifiers(egui::Modifiers::COMMAND);
    h.run_steps(2);
    let tab = mg_ui::Tab::Dialog(ferry);
    let at = (h.state().dock.find_tab(&tab))
        .and_then(|p| h.state().dock.leaf(p.node_path()).ok().map(|l| l.rect.center()))
        .expect("the editor's pane");
    h.hover_at(at);
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        let modifiers = egui::Modifiers::NONE;
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run_steps(4);
    right_click(&mut h, "well_spirit");
    shoot(&mut h, &dir, "tree-several-after-an-editor-click");
}

/// The module tree with names longer than its pane (Chapter 1's areas by
/// name, their ResRefs beside them): a builder's report that only
/// widening the pane showed them whole. Then scrolled to their ends, and
/// gone to by typing a name.
#[test]
#[ignore]
fn module_tree_long_names() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.settings.area_names = true;
    app.settings.name_resrefs = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    h.run_steps(5);
    // (The Areas clicked, which gives the tree the keys, and opened.)
    h.get_by_label_contains("Areas (").click();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    shoot(&mut h, &dir, "tree-long-names");
    // Scrolled right, with the pointer over the tree.
    h.get_by_label_contains("Areas (").hover();
    h.run_steps(2);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(-400.0, 0.0),
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
    });
    h.run_steps(5);
    shoot(&mut h, &dir, "tree-long-names-scrolled");
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(400.0, 0.0),
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
    });
    h.run_steps(5);
    // A name typed: the row it begins.
    for c in "beggar's nest: t".chars() {
        h.event(egui::Event::Text(c.to_string()));
        h.run_steps(2);
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "tree-long-names-typed");
}

/// The Talk Table editor on a nasher project's table kept as JSON in two
/// languages: the languages' list beside its name, and opened.
#[test]
#[ignore]
fn talk_table_kept_in_a_project() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("talk-project");
    let _ = std::fs::remove_dir_all(&dir);
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_CustomTlk", mg_gff::Value::String(b"mg_proj".to_vec()));
    m.set_info(&info).unwrap();
    let project = dir.join("project");
    m.save_as(&mg_module::ModuleLocation::Project {
        root: project.clone(),
        target: "default".into(),
    })
    .unwrap();
    let mut cfg = std::fs::read_to_string(project.join("nasher.cfg")).unwrap();
    cfg.push_str(
        "\n[target]\nname = \"tlk\"\nfile = \"mg_proj.tlk\"\n  [target.sources]\n  \
         include = \"src/tlk/*.json\"\n\n[target]\nname = \"tlk_de\"\nfile = \"de/mg_proj.tlk\"\n  \
         [target.sources]\n  include = \"src/tlk/de/*.json\"\n",
    );
    std::fs::write(project.join("nasher.cfg"), cfg).unwrap();
    std::fs::create_dir_all(project.join("src/tlk/de")).unwrap();
    std::fs::write(
        project.join("src/tlk/mg_proj.tlk.json"),
        r#"{"language":0,"entries":[{"id":0,"text":"Hello"},{"id":1,"text":"The ferry leaves at dawn."},{"id":2,"text":"","sound":"vs_x"}]}"#,
    )
    .unwrap();
    std::fs::write(
        project.join("src/tlk/de/mg_proj.tlk.json"),
        r#"{"language":2,"entries":[{"id":0,"text":"Hallo"}]}"#,
    )
    .unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&project);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::TalkTable));
    h.run_steps(4);
    h.state_mut().talk_view.selected = Some(1);
    shoot(&mut h, &dir, "talk-table-project");
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let english = (h.query_all(combo))
        .find(|n| n.accesskit_node().value().is_some_and(|v| v == "English"))
        .map(|n| n.rect().center());
    if let Some(at) = english {
        h.hover_at(at);
        let button = egui::PointerButton::Primary;
        for pressed in [true, false] {
            let modifiers = egui::Modifiers::NONE;
            h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        }
        shoot(&mut h, &dir, "talk-table-project-languages");
    }
}

/// Area Properties › Audio with Ambient Sound, Day open, after a few
/// frames and after many (a builder's report: the open list grew to the
/// window's right edge over a few seconds).
#[test]
#[ignore]
fn area_properties_audio_dropdown() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Props", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("audio.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    let are = ResKey::new(area, ResType::ARE);
    app.blueprint_pages.insert((are, GffPath::root()), "Audio");
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AreaProperties(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 800.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::AreaProperties(area), (260.0, 70.0), (700.0, 600.0));
    h.run_steps(3);
    let line = h.get_by_label("Ambient Sound, Day").rect().center().y;
    let combo = egui::accesskit::Role::ComboBox;
    let at = h
        .get_all_by_role(combo)
        .find(|n| (n.rect().center().y - line).abs() < 6.0)
        .expect("the Ambient Sound, Day dropdown")
        .rect()
        .center();
    h.hover_at(at);
    let button = egui::PointerButton::Primary;
    let modifiers = egui::Modifiers::NONE;
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    let hint = list_filter;
    // The Filter field's width, and the widest row's under it.
    let widths = |h: &Harness<'_, Moonglow>| {
        let filter = h.get(egui_kittest::kittest::by().predicate(hint)).rect();
        let row = h
            .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::Button))
            .map(|n| n.rect())
            .filter(|r| r.top() > filter.bottom() && r.left() >= filter.left() - 20.0)
            .map(|r| r.width())
            .fold(0.0, f32::max);
        (filter.width(), row)
    };
    h.run_steps(3);
    eprintln!("after 3 frames: {:?}", widths(&h));
    shoot(&mut h, &dir, "area-audio-dropdown-early");
    for i in 0..500 {
        // (The pointer moves over the list, as a builder's does.)
        h.hover_at(egui::pos2(at.x + (i % 7) as f32, at.y + 60.0));
        h.step();
    }
    eprintln!("after 500 more: {:?}", widths(&h));
    shoot(&mut h, &dir, "area-audio-dropdown-late");
    // Another, lower in the window: Environmental Audio Effects (its
    // rows within its box from the first frame drawn).
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let line = h.get_by_label("Environmental Audio Effects").rect().center().y;
    let r#box = h
        .get_all_by_role(combo)
        .find(|n| (n.rect().center().y - line).abs() < 6.0)
        .expect("the Environmental Audio Effects dropdown")
        .rect();
    h.hover_at(r#box.center());
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: r#box.center(), button, pressed, modifiers });
    }
    for frame in 1..=4 {
        h.step();
        let rows = h
            .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::Button))
            .map(|n| n.rect())
            .filter(|r| r.top() > r#box.bottom() && (r.left() - r#box.left()).abs() < 20.0)
            .map(|r| (r.left(), r.right()))
            .fold((f32::MAX, 0.0f32), |(l, r), (a, b)| (l.min(a), r.max(b)));
        eprintln!("frame {frame}: the box {:?}, its rows {rows:?}", (r#box.left(), r#box.right()));
    }
    shoot(&mut h, &dir, "area-audio-dropdown-eax");
}

/// A placeable's Appearance list open (long, and wider than its box), on
/// the first frame it is drawn and 300 frames later: the same width.
#[test]
#[ignore]
fn appearance_dropdown_frames() {
    use mg_module::ModuleLocation;
    use mg_module::new::new_module;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Chest", &mut rng).unwrap();
    let path = dir.join("chest.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    let data = app.game.as_deref().unwrap().resman.get_named("plc_chest1", ResType::UTP).unwrap();
    let key = ResKey::parse("chest_width", ResType::UTP).unwrap();
    let edit = mg_edit::Edit::SetResource { key, data: Some(data.into_owned()) };
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(5);
    let at = h
        .get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("Chest")))
        .expect("the Appearance Type dropdown")
        .rect()
        .center();
    h.hover_at(at);
    let button = egui::PointerButton::Primary;
    let modifiers = egui::Modifiers::NONE;
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    let hint = list_filter;
    let filter =
        |h: &Harness<'_, Moonglow>| h.get(egui_kittest::kittest::by().predicate(hint)).rect();
    // (The click opens it in a pass that measures it, unseen.)
    h.step();
    h.step();
    eprintln!("the first frame drawn: the Filter field {:?}", filter(&h));
    let image = h.render().expect("render");
    let dir = picture_dir(&dir);
    image.save(dir.join("appearance-dropdown-first.png")).unwrap();
    h.run_steps(300);
    eprintln!("300 frames later: the Filter field {:?}", filter(&h));
    let image = h.render().expect("render");
    image.save(dir.join("appearance-dropdown-300.png")).unwrap();
}

/// The area header's Lighting popover with the shadows' kinds and quality
/// (Sun and moon shadows, Creature shadows, Light shadows, Fast | High),
/// with Creature shadows unticked (Light shadows grayed out, its tooltip
/// shown), and the wide row's Shadows toggle's menu, in
/// `target/test-output/screens-area/shadows-menu-*.png`.
#[test]
#[ignore]
fn area_shadows_menu() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-area");
    let scratch = mg_testkit::scratch_dir("screens-area-shadows");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Shadows", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = scratch.join("shadows.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    // The area header's Lighting popover (M4's U3): the shadows' kinds
    // and quality among its rows; then, Creature shadows unticked, Light
    // shadows grayed out, its tick kept, the tooltip saying why; and the
    // wide row's Shadows toggle, right-clicked, its menu.
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 700.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(5);
    h.get_by_label("Area header").get_by_label("Lighting").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "shadows-menu");
    h.get_by_label("Creature shadows").click();
    h.run_steps(3);
    h.get_by_label("Light shadows").hover();
    h.run_steps(60);
    shoot(&mut h, &dir, "shadows-menu-no-creatures");
    h.get_by_label("Creature shadows").click();
    h.get_by_label("Area header").get_by_label("Lighting").click();
    h.run_steps(3);
    h.set_size(egui::vec2(2800.0, 700.0));
    h.run_steps(6);
    h.get_by_label("Area header").get_by_label("Shadows").click_secondary();
    h.run_steps(4);
    shoot(&mut h, &dir, "shadows-menu-wide");
}

/// The main window's log and module tree as the deferred sprint's third
/// package left them (`w3-` pictures): the log's buttons on the Bottom
/// Dock's tab bar; the tree following a script far down the list
/// (brought up from below), Module Properties' tab, a tab of several
/// blueprints and a script the Filter hides; the Filter finding placed
/// objects in areas not opened out; rows chosen with Shift and Ctrl, and
/// their menu.
#[test]
#[ignore]
fn main_window_log_and_tree() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    // (The Right Dock beside the tree, as the palettes' pane was.)
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    for n in 0..30 {
        app.log.info(format!("Line {n} of what was said"));
    }
    app.log.warn("A warning, in its color");
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    h.run_steps(5);
    shoot(&mut h, &dir, "w3-log");
    // (Each window to the right, the tree in sight.)
    let open = |h: &mut Harness<'_, Moonglow>, tab: mg_ui::Tab| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        h.run_steps(2);
        if h.state().dock.find_tab(&tab).is_some_and(|p| !p.surface.is_main()) {
            place(h, &tab, (480.0, 60.0), (560.0, 460.0));
        }
        h.run_steps(14);
    };
    let script = |name: &str| mg_ui::Tab::Script(ResKey::parse(name, ResType::NSS).unwrap());
    h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::ModuleProperties));
    h.run_steps(3);
    open(&mut h, script("m1q5a09bertclg"));
    shoot(&mut h, &dir, "w3-tree-from-below");
    open(&mut h, mg_ui::Tab::ModuleProperties);
    shoot(&mut h, &dir, "w3-tree-module-properties");
    let utc = |name: &str| ResKey::parse(name, ResType::UTC).unwrap();
    open(&mut h, mg_ui::Tab::Blueprints(vec![utc("attendant"), utc("bertrand")]));
    // (The windows off the tree, its Filter and Clear Filter: at their
    // first widths, beside their page lists, they reached over them.)
    let windows: Vec<_> = (h.state().dock.iter_all_tabs())
        .filter(|(p, _)| !p.surface.is_main())
        .map(|(p, _)| p.surface)
        .collect();
    for surface in windows {
        if let Some(w) = h.state_mut().dock.get_window_state_mut(surface) {
            w.set_position(egui::pos2(300.0, 70.0));
        }
    }
    h.run_steps(3);
    shoot(&mut h, &dir, "w3-tree-several");
    // The Filter typed: placed objects found, then a script it hides
    // chosen.
    // (The tree's Filter is the first text field.)
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .click();
    h.run_steps(2);
    h.event(egui::Event::Text("gangleader".into()));
    h.run_steps(8);
    shoot(&mut h, &dir, "w3-tree-filter-objects");
    open(&mut h, script("m1s1gillclg09"));
    shoot(&mut h, &dir, "w3-tree-filtered-tab");
    // Rows chosen with Shift and Ctrl, and their menu.
    h.get_by_label("Clear Filter").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "w3-tree-filter-cleared");
    // (The tree stays at the tab chosen, a script far down the list:
    // the areas' rows are up out of sight, and the tree lays out the rows
    // in sight alone. Scrolled up to them by the wheel, as a builder
    // would; a wheel's turn a step.)
    let started = std::time::Instant::now();
    let over_tree = egui::pos2(120.0, 300.0);
    h.hover_at(over_tree);
    while h.query_by_label("estate").is_none() {
        assert!(started.elapsed().as_secs() < 30, "estate never came into sight");
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 200.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    let click = |h: &mut Harness<'_, Moonglow>, label: &str, m: egui::Modifiers| {
        let at = h.get_by_label(label).rect().center();
        h.hover_at(at);
        h.event(egui::Event::ModifiersChanged(m));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: m,
            });
        }
        h.run_steps(2);
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run_steps(20);
    };
    click(&mut h, "estate", egui::Modifiers::NONE);
    click(&mut h, "hodge_estate", egui::Modifiers::SHIFT);
    click(&mut h, "m1q3b", egui::Modifiers::COMMAND);
    shoot(&mut h, &dir, "w3-tree-several-chosen");
    h.get_by_label("m1q3b").click_secondary();
    h.run_steps(3);
    shoot(&mut h, &dir, "w3-tree-several-menu");
}

/// The names typed for new resources in a project with a builder code
/// (`ab`): New Script… as it opened before (empty) and as it opens now
/// (with the code), and the Store Wizard's Name page with a ResRef typed
/// without the code, and the button that puts it in.
#[test]
#[ignore]
fn names_with_the_builder_code() {
    use egui_kittest::kittest::Queryable;
    use mg_module::{Module, ModuleLocation};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let out = mg_testkit::output_dir("screens");
    let dir = mg_testkit::scratch_dir("screens-builder-code").join("project");
    let mut m = Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    mg_module::project_file::ProjectFile::set_builder_code(&dir, Some("ab")).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&dir);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.state_mut().new_script = Some(String::new());
    shoot(&mut h, &out, "new-script-name-before");
    h.state_mut().new_script = None;
    h.run();
    h.get_by_label("Tools").click();
    h.run();
    h.get_by_label_contains("New Script…").click();
    shoot(&mut h, &out, "new-script-name-builder-code");
    h.state_mut().new_script = None;
    h.state_mut().blueprint_wizard = Some(mg_ui::blueprint_wizard::BlueprintWizard::new(
        mg_module::palette::BlueprintKind::Store,
    ));
    h.run();
    h.get_by_label("Merchants").click();
    h.run();
    h.get_by_label("Next >").click();
    h.run();
    h.state_mut().blueprint_wizard.as_mut().unwrap().resref = "shop".into();
    shoot(&mut h, &out, "store-wizard-resref-without-code");
}

/// A copy of the game's appearance.2da in the 2DA editor: its rows 562 to
/// 568 keep the game's footstep 30 (of 18), not outlined; row 0 typed so,
/// outlined and said.
#[test]
#[ignore]
fn table_game_s_own_wrong_cells() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let out = mg_testkit::output_dir("screens");
    let dir = mg_testkit::scratch_dir("screens-table-game-s-own");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let key = ResKey::parse("appearance", ResType::TWODA).unwrap();
    let file = dir.join("appearance.2da");
    std::fs::write(&file, game.resman.get(&key).unwrap()).unwrap();
    let footsteps = game.table("appearance").unwrap().column("FOOTSTEPTYPE").unwrap();
    let app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = mg_ui::table_view::open_path(h.state_mut(), &file).unwrap();
    h.run_steps(4);
    let go = |h: &mut Harness<'_, Moonglow>, row: usize| {
        h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().go_to(row, footsteps);
    };
    go(&mut h, 562);
    shoot(&mut h, &out, "table-appearance-game-s-footsteps");
    {
        let d = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        d.edit.set(0, footsteps, Some("30".into())).unwrap();
    }
    h.get_by_label("Add Row").click();
    h.run_steps(3);
    go(&mut h, 0);
    shoot(&mut h, &out, "table-appearance-typed-footstep");
}

/// Open Script with scripts selected by Ctrl+A, and a script's right-click
/// menu (`open-script-selected`, `open-script-menu`).
#[test]
#[ignore]
fn open_script_menu() {
    mg_testkit::gpu::hold();
    let out = mg_testkit::output_dir("screens");
    let dir = mg_testkit::scratch_dir("screens-open-script-menu");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    for name in ["hello", "gate_open", "gate_close", "guard_spawn", "inc_guard"] {
        m.set(ResKey::parse(name, ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    }
    let path = dir.join("scripts.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.settings.tree_stays = true;
    app.open_module(&path);
    app.palette_dock = false;
    let hello = ResKey::parse("hello", ResType::NSS).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(hello)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Open…").click();
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    shoot(&mut h, &out, "open-script-selected");
    h.get_by_label("gate_open").click();
    h.run_steps(30);
    h.get_by_label("guard_spawn").click_modifiers(egui::Modifiers::COMMAND);
    h.run_steps(30);
    h.get_by_label("guard_spawn").click_secondary();
    shoot(&mut h, &out, "open-script-menu");
    eprintln!("{}", out.display());
}

/// A script's lines selected and the editor's right-click menu over them:
/// the selection kept for Convert Indentation of those lines
/// (`script-selection-menu`).
#[test]
#[ignore]
fn script_selection_menu() {
    mg_testkit::gpu::hold();
    let out = mg_testkit::output_dir("screens");
    let dir = mg_testkit::scratch_dir("screens-script-selection-menu");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let text = "void main()\n{\n  int n;\n  if (n)\n    n++;\n}\n";
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(key, text.as_bytes().to_vec());
    let path = dir.join("script.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.settings.tree_stays = true;
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 600.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = egui::Id::unique(("script", key));
    let mut state = egui::text_edit::TextEditState::load(&h.ctx, id).unwrap_or_default();
    let (from, to) = (text.find("  if").unwrap(), text.find("    n++").unwrap() + 2);
    let range =
        egui::text::CCursorRange::two(egui::text::CCursor::new(from), egui::text::CCursor::new(to));
    state.cursor.set_char_range(Some(range));
    state.store(&h.ctx, id);
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.run_steps(2);
    // (On "if", in the selection: a right click there keeps it.)
    let text_rect = h
        .get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("void main")))
        .expect("the script's text")
        .rect();
    let at = text_rect.left_top() + egui::vec2(24.0, 63.0);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(4);
    shoot(&mut h, &out, "script-selection-menu");
    eprintln!("{}", out.display());
}

/// The completion list (F2) after a list of one name and then a longer
/// one (a builder's report, 5.2: the second kept the first's width and
/// wrapped its names), As Tabs and in a floating editor near the window's
/// right edge (a long name cut there), at the usual Interface size and at
/// 150% (`script-completion-*`).
#[test]
#[ignore]
fn script_completion_width() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let out = mg_testkit::output_dir("screens");
    let text = "void main()\n{\n    Sqr\n    GetIsIn\n    int nNameLongEnoughToTakeTheRoomOfTheLine = \
                ActionCastFakeSpellAtL\n}\n";
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let script = mg_ui::Tab::Script(key);
    for (tabs, scale) in [(true, None), (true, Some(150)), (false, None), (false, Some(150))] {
        let name = format!(
            "{}-{}",
            if tabs { "tabs" } else { "floating" },
            scale.map_or("100".to_string(), |s: u16| s.to_string())
        );
        let dir = mg_testkit::scratch_dir(&format!("screens-completion-{name}"));
        let mut m = mg_module::Module::new();
        let mut info = mg_gff::Gff::new(*b"IFO ");
        info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
        m.set_info(&info).unwrap();
        m.set(key, text.as_bytes().to_vec());
        let path = dir.join("s.mod");
        m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        if tabs {
            app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        }
        app.settings.ui_scale = scale;
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
        h.run_steps(8);
        if !tabs {
            place(&mut h, &script, (1040.0, 80.0), (520.0, 500.0));
            h.run_steps(8);
        }
        let complete = |h: &mut Harness<'_, Moonglow>, word: &str| {
            let at = text.find(word).unwrap() + word.len();
            h.state_mut().script_tools.jump = Some((key, at));
            h.run_steps(3);
            h.key_press(egui::Key::F2);
            h.run_steps(4);
        };
        complete(&mut h, "Sqr");
        shoot(&mut h, &out, &format!("script-completion-{name}-one"));
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        complete(&mut h, "GetIsIn");
        shoot(&mut h, &out, &format!("script-completion-{name}-after-one"));
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        complete(&mut h, "ActionCastFakeSpellAtL");
        shoot(&mut h, &out, &format!("script-completion-{name}-long"));
        // Many names: the list scrolls, its widest name's room kept.
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        complete(&mut h, "GetIs");
        shoot(&mut h, &out, &format!("script-completion-{name}-many"));
        if tabs && scale.is_none() {
            // Near the window's right edge: the long names cut.
            h.key_press(egui::Key::Escape);
            h.set_size(egui::vec2(760.0, 600.0));
            h.run_steps(6);
            complete(&mut h, "ActionCastFakeSpellAtL");
            shoot(&mut h, &out, &format!("script-completion-{name}-narrow"));
        }
    }
    eprintln!("{}", out.display());
}

/// A text field's right-click menu (a builder's report, 5.2): Module
/// Properties' Tag, part of it selected, at 1280 by 800
/// (`text-field-menu`).
#[test]
#[ignore]
fn text_field_menu() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let out = mg_testkit::output_dir("screens");
    let dir = mg_testkit::scratch_dir("screens-text-field-menu");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_TAG, ExoString::from("MY_MODULE"));
    m.set_info(&info).unwrap();
    let path = dir.join("m.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    let field = h
        .get_all_by_value("MY_MODULE")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .expect("the tag's field")
        .rect();
    h.get_all_by_value("MY_MODULE")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .unwrap()
        .click();
    h.run_steps(2);
    h.key_press(egui::Key::Home);
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    }
    h.run_steps(2);
    let at = field.left_center() + egui::vec2(12.0, 0.0);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(4);
    shoot(&mut h, &out, "text-field-menu");
    eprintln!("{}", out.display());
}

/// The journal editor in an empty module (M4's U22: its fields are the
/// Right Dock's Entry and Category, no lower half): a category added and
/// chosen, at 1280, narrow, and in its own window with Root chosen.
#[test]
#[ignore]
fn journal_lower_half_kept() {
    mg_testkit::gpu::hold();
    let out = mg_testkit::output_dir("screens");
    let dir = mg_testkit::scratch_dir("screens-journal-lower-half");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let path = dir.join("j.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Journal));
    h.run_steps(4);
    h.get_by_label("Add").click();
    h.run_steps(4);
    shoot(&mut h, &out, "journal-category");
    narrow(&mut h, &mg_ui::Tab::Journal);
    shoot(&mut h, &out, "journal-narrow");
    place(&mut h, &mg_ui::Tab::Journal, (60.0, 60.0), (1000.0, 680.0));
    h.run_steps(4);
    h.get_by_label("Root").click();
    shoot(&mut h, &out, "journal-root-chosen");
}

/// Setup Store's Choose Store page in a project whose `[store]
/// blueprint` is the last store of the game's list: the list opens
/// scrolled to it.
#[test]
#[ignore]
fn setup_store_project_blueprint_far_down() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut stores: Vec<(String, mg_core::ResRef)> = game
        .resman
        .list(ResType::UTM)
        .into_iter()
        .map(|r| {
            let data = game.resman.get(&ResKey::new(r, ResType::UTM)).unwrap();
            let g = mg_gff::Gff::read(&data).unwrap();
            let name = g.root.locstring("LocName").and_then(|l| game.locstring(l));
            (name.unwrap_or_default(), r)
        })
        .collect();
    stores.sort();
    let last = stores.last().unwrap().1;
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Shop", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bandit = game.resman.get(&ResKey::parse("nw_bandit001", ResType::UTC).unwrap()).unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let bandit = mg_gff::Gff::read(&bandit).unwrap().root;
    let keeper = instance(&placing, ResType::UTC, &bandit, at, &[]);
    let key = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&key).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![keeper.unwrap()]));
    m.set_gff(key, &g).unwrap();
    let project = mg_testkit::scratch_dir("screens-setup-store").join("shop");
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(project.join("moonglow.toml"), format!("[store]\nblueprint = \"{last}\"\n"))
        .unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&project);
    app.palette_dock = false;
    mg_ui::store_wizard::open(&mut app, area, "Creature List", 0);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    h.get_by_label("Next >").click();
    // (The list's scroll is animated: run until it is done.)
    h.run();
    shoot(&mut h, &dir, "setup-store-project-blueprint");
}

/// Hak Pak Conflict Analysis on The Domains of Dread's module and haks
/// (`~/Projects/tdod-module/build`, where it is on this machine), the
/// Bottom Dock's tab (a window before M4's U28), then What the Module
/// Uses: each hak's resources by what the module reaches. Skipped where
/// `MG_TDOD` does not name that project.
#[test]
#[ignore]
fn hak_conflicts_and_what_the_module_uses() {
    let Some(project) = mg_testkit::builder_project() else { return };
    let build = project.join("build");
    if !build.join("tdod.mod").is_file() {
        eprintln!("skipped: MG_TDOD has no build/tdod.mod");
        return;
    }
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(build.clone()), "en")),
        Box::new(NoDialogs::default()),
    );
    app.settings.no_last_area = true;
    app.open_module(&build.join("tdod.mod"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1300.0, 800.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    h.state_mut().actions.push(mg_ui::Action::HakReport);
    h.run_steps(5);
    shoot(&mut h, &dir, "hak-conflicts");
    h.get_by_label("What the Module Uses").click();
    h.run_steps(5);
    shoot(&mut h, &dir, "hak-conflicts-usage");
}

/// The module tree with an area its module's area list leaves out (a copy
/// of Neverwinter Chess's board, `chess2`, never listed): marked "(not in
/// the area list)", and its right-click menu's Add to the Module's Area
/// List; then added, unmarked.
#[test]
#[ignore]
fn module_tree_unlisted_area() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let mut m = mg_module::Module::open(&root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    for t in [ResType::ARE, ResType::GIT] {
        let data = m.get(&ResKey::parse("chess", t).unwrap()).unwrap().to_vec();
        m.set(ResKey::parse("chess2", t).unwrap(), data);
    }
    let path = dir.join("tree-unlisted.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    h.run_steps(5);
    shoot(&mut h, &dir, "tree-unlisted-area");
    let row = h.get_all_by_label("chess2").last().unwrap().rect().center();
    h.hover_at(row);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    shoot(&mut h, &dir, "tree-unlisted-area-menu");
    h.get_by_label("Add to the Module's Area List").click();
    h.run_steps(5);
    shoot(&mut h, &dir, "tree-unlisted-area-added");
    let ws = h.state().ws.as_ref().unwrap();
    let info = ws.loaded(&mg_module::Module::info_key()).expect("Module Properties has it open");
    let listed = mg_module::areas_of(&info.root);
    assert!(listed.iter().any(|a| a.to_string() == "chess2"), "{listed:?}");
}

/// The dialogs, one at a time over the main window
/// (`target/test-output/screens-dialogs/`): About, New Script's name,
/// Add Faction, Levelup, Select Portrait, Setup Area Transition, the
/// export's question, String Edit and Add Haks and Talk Table. Each is
/// a `widgets::modal` (answered by its buttons) or a `widgets::dialog`
/// (closed by its close button too), placed in the middle of the window.
#[test]
#[ignore]
fn dialog_windows() {
    use egui_kittest::kittest::Queryable;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-dialogs");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Dialogs", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let door = ResKey::parse("nw_door_ttr_01", ResType::UTD).unwrap();
    let bandit = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    for key in [chest, door, bandit] {
        m.set(key, game.resman.get(&key).unwrap().to_vec());
    }
    let scratch = mg_testkit::scratch_dir("screens-dialogs");
    let folder = scratch.join("dialogs");
    m.save_as(&mg_module::ModuleLocation::Folder(folder.clone())).unwrap();
    // (A user folder: Add Haks and Talk Table needs one.)
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let install = GameInstall::new(&root, Some(user), "en");
    // (What Add Haks and Talk Table is given to add.)
    let tlk = scratch.join("mg_text.tlk");
    std::fs::write(&tlk, mg_tlk::Tlk::new(mg_core::Language::ENGLISH).to_bytes().unwrap()).unwrap();
    let dialogs = NoDialogs { open_many: vec![vec![tlk]], ..Default::default() };
    let mut app = Moonglow::new(Some(install), Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&folder);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    let open = |h: &mut Harness<'_, Moonglow>, tab: mg_ui::Tab| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        h.run_steps(4);
    };
    let close = |h: &mut Harness<'_, Moonglow>, tab: mg_ui::Tab| {
        h.state_mut().actions.push(mg_ui::Action::CloseTab(tab));
        h.run_steps(4);
    };
    close(&mut h, mg_ui::Tab::ModuleProperties);
    h.state_mut().about = true;
    shoot(&mut h, &dir, "about");
    h.state_mut().about = false;
    h.state_mut().new_script = Some(String::new());
    shoot(&mut h, &dir, "new-script");
    h.state_mut().new_script = None;
    open(&mut h, mg_ui::Tab::Factions);
    h.get_by_label("Add Faction…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "add-faction");
    h.state_mut().faction_view.adding = None;
    close(&mut h, mg_ui::Tab::Factions);
    let creature = mg_gff::Gff::read(&game.resman.get(&bandit).unwrap()).unwrap().root;
    h.state_mut().levelup =
        Some(mg_ui::levelup_view::LevelupWizard::new(bandit, GffPath::root(), &creature));
    shoot(&mut h, &dir, "levelup");
    h.state_mut().levelup = None;
    open(&mut h, mg_ui::Tab::Blueprint(chest));
    h.get_by_label("Advanced").click();
    h.run_steps(3);
    h.get_by_label("Portraits…").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "select-portrait");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    shoot(&mut h, &dir, "select-portrait-escaped");
    close(&mut h, mg_ui::Tab::Blueprint(chest));
    open(&mut h, mg_ui::Tab::Blueprint(door));
    h.get_by_label("Area Transition").click();
    h.run_steps(3);
    h.get_by_label("Setup Area Transition…").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "area-transition");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    close(&mut h, mg_ui::Tab::Blueprint(door));
    open(&mut h, mg_ui::Tab::ModuleProperties);
    h.get_all_by_label("…").next().unwrap().click();
    h.run_steps(4);
    shoot(&mut h, &dir, "string-edit");
    h.state_mut().loc_edit = None;
    h.run_steps(2);
    h.get_by_label("Custom Content").click();
    h.run_steps(3);
    h.get_by_label("Add Haks and Talk Table…").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "attach");
}

/// Module Properties' pages and the journal's category and entry, their
/// fields a blueprint's (`target/test-output/screens-module-form/`).
#[test]
#[ignore]
fn module_properties_and_journal_fields() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-module-form");
    let scratch = mg_testkit::scratch_dir("screens-module-form-module");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Tag", mg_gff::Value::String(b"MODULE".to_vec()));
    info.root.set("Mod_XPScale", mg_gff::Value::Byte(10));
    let name =
        mg_core::LocString::from_text(mg_core::Language::ENGLISH, mg_core::Gender::Male, "Forms");
    info.root.set("Mod_Name", mg_gff::Value::LocString(name));
    m.set_info(&info).unwrap();
    let path = scratch.join("f.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let install = GameInstall::new(&root, None, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    use mg_ui::module_props::Page;
    for (page, name) in [
        (Page::Basic, "basic"),
        (Page::Events, "events"),
        (Page::Advanced, "advanced"),
        (Page::Description, "description"),
    ] {
        h.state_mut().module_page = page;
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::ModuleProperties));
        shoot(&mut h, &dir, &format!("module-{name}"));
    }
    h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::ModuleProperties));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Journal));
    h.run_steps(4);
    h.get_by_label("Add").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "journal-category");
    h.get_by_label("Add").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "journal-entry");
}

/// The editors of files saved when asked, and the raw fields view, each
/// in its window (`target/test-output/screens-editors/`): OK and Cancel
/// at their foot, as the other editors have; Close for a talk table
/// found in a hak. A script with changes, Cancel pressed: the question.
#[test]
#[ignore]
fn editors_ok_and_cancel() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-editors");
    let scratch = mg_testkit::scratch_dir("screens-editors");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let script = ResKey::parse("hello", ResType::NSS).unwrap();
    m.set(script, b"void main()\n{\n\n}\n".to_vec());
    let install = GameInstall::new(&root, None, "en");
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let game = mg_rules::GameData::open(&install).unwrap();
    m.set(chest, game.resman.get(&chest).unwrap().to_vec());
    let path = scratch.join("e.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let set = scratch.join("zzz01.set");
    let dialogs = NoDialogs { save: vec![set], ..Default::default() };
    let mut app = Moonglow::new(Some(install), Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    let only = |h: &mut Harness<'_, Moonglow>, tab: mg_ui::Tab| {
        let open: Vec<mg_ui::Tab> =
            h.state().dock.iter_all_tabs().map(|(_, t)| t.clone()).collect();
        for t in open.into_iter().filter(|t| t.closeable()) {
            h.state_mut().actions.push(mg_ui::Action::CloseTab(t));
        }
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        h.run_steps(6);
    };
    only(&mut h, mg_ui::Tab::Script(script));
    shoot(&mut h, &dir, "script");
    let code = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
    h.get(code).click();
    h.run_steps(2);
    h.event(egui::Event::Text("// more\n".into()));
    h.run_steps(2);
    if let Some(cancel) = h.query_all_by_label("Cancel").last() {
        cancel.click();
        h.run_steps(3);
        shoot(&mut h, &dir, "script-cancel-asks");
        h.get_by_label("Don't Save").click();
        h.run_steps(3);
    }
    only(&mut h, mg_ui::Tab::Gff(chest));
    shoot(&mut h, &dir, "raw-fields");
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run_steps(4);
    let hak = mg_ui::Tab::Hak(h.state().haks[0].id);
    only(&mut h, hak);
    shoot(&mut h, &dir, "hak");
    mg_ui::tileset_view::new_tileset(h.state_mut());
    h.run_steps(4);
    let tileset = mg_ui::Tab::Tileset(h.state().tilesets[0].id);
    only(&mut h, tileset);
    shoot(&mut h, &dir, "tileset");
    let table =
        mg_module::talk::Table::create("words", &scratch, mg_core::Language::ENGLISH, false);
    h.state_mut().talk = Some(table);
    h.state_mut().talk_view.outside = true;
    only(&mut h, mg_ui::Tab::TalkTable);
    shoot(&mut h, &dir, "talk-table");
}

/// Area Properties in a window of its own at a display scale of 125%, at a
/// size where its foot went up and down every frame (GitHub issue 38):
/// two frames in a row, `properties-125-a` and `-b`, the same.
#[test]
#[ignore]
fn properties_window_at_125_percent() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Props", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let path = dir.join("props-125.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    let tab = mg_ui::Tab::AreaProperties(area);
    app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .with_pixels_per_point(1.25)
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(4);
    let found = h.state().dock.find_tab(&tab).unwrap();
    if h.state_mut().dock.get_window_state_mut(found.surface).is_none() {
        let rect = egui::Rect::from_min_size(egui::pos2(60.0, 40.0), egui::vec2(600.0, 500.0));
        h.state_mut().dock.detach_tab(found, rect);
        h.run_steps(4);
    }
    place(&mut h, &tab, (60.0, 40.0), (400.0, 434.8));
    h.run_steps(6);
    // (The theme from the frame after it is chosen.)
    themed(&mut h);
    h.step();
    for frame in ["a", "b"] {
        h.step();
        let image = h.render().expect("render");
        image.save(picture_dir(&dir).join(format!("properties-125-{frame}.png"))).unwrap();
    }
}

/// The right-click menus whose related commands are submenus (the
/// owner's ask after 3.1.4), each submenu opened: a waypoint's in the area
/// view (`menu-area-*`: Position, Reuse, Test), a blueprint's in the
/// palette (`menu-palette-*`: Replace Selected, Copy) and an area's in the
/// module tree (`menu-tree-*`: Placeables, Fields, Export).
#[test]
#[ignore]
fn grouped_context_menus() {
    use mg_module::ModuleLocation;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Menus", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp = game.resman.get(&ResKey::parse("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let bp = mg_gff::Gff::read(&bp).unwrap();
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [20.0, 20.0, 0.0], rotation: 0.3 };
    let waypoint = instance(&placing, ResType::UTW, &bp.root, at, &[]).unwrap();
    git.root.set("WaypointList", mg_gff::Value::List(vec![waypoint]));
    m.set_gff(git_key, &git).unwrap();
    let path = dir.join("menus.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let tavern = game.string(mg_core::StrRef(69068)).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(false);
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    app.palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter = "nw_wp_tavern".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1300.0, 820.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    h.run_steps(8);
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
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
    // (A submenu opens with the pointer on it, as a builder's.)
    let open = |h: &mut Harness<'_, Moonglow>, name: &str| {
        // (The menu's: the toolbars name some of the same words.)
        let at = popup_item(h, name).rect().center();
        h.hover_at(at);
        h.run_steps(4);
    };
    let close = |h: &mut Harness<'_, Moonglow>| {
        for _ in 0..2 {
            h.key_press(egui::Key::Escape);
            h.run_steps(2);
        }
    };
    let waypoint = |h: &Harness<'_, Moonglow>| {
        h.state().area_views[&area].screen_pos(glam::Vec3::new(20.0, 20.0, 0.0)).unwrap()
    };
    for name in ["Position", "Reuse", "Test"] {
        let at = waypoint(&h);
        right_click(&mut h, at);
        open(&mut h, name);
        shoot(&mut h, &dir, &format!("menu-area-{}", name.to_lowercase()));
        close(&mut h);
    }
    for (name, file) in [("Replace Selected", "replace"), ("Copy", "copy")] {
        let row = h.get_by_label(&tavern).rect().center();
        right_click(&mut h, row);
        open(&mut h, name);
        shoot(&mut h, &dir, &format!("menu-palette-{file}"));
        close(&mut h);
    }
    // (The Areas group's well at its top, its area's row in sight: the
    // waypoint selected above scrolled it to the waypoint's row, which a
    // well as short as the Module panel over the Outliner leaves it, M3
    // T13. Home with the pointer over the well.)
    let well = h.get_by_label_contains("Areas (").rect().center() + egui::vec2(0.0, 30.0);
    h.hover_at(well);
    h.key_press(egui::Key::Home);
    h.run_steps(4);
    let row = h
        .get_all_by_label(&area.to_string())
        .map(|n| n.rect())
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("the area's row in the module tree");
    for name in ["Placeables", "Fields", "Export"] {
        right_click(&mut h, row.center());
        open(&mut h, name);
        shoot(&mut h, &dir, &format!("menu-tree-{}", name.to_lowercase()));
        close(&mut h);
    }
}

/// Text typed into the talk table (`target/test-output/screens-typed-text/`):
/// Module Properties › Custom Content with the project's lines and a
/// builder's own part (`typed-text-module-properties`), Options ›
/// Language's Talk Table (`typed-text-options`), the question asked of a
/// text the table has (`typed-text-question`), and Options with the
/// project turning it on for everyone (`typed-text-options-project`).
#[test]
#[ignore]
fn typed_text_talk_table() {
    use mg_core::{Gender, Language, LocString};
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-typed-text");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("tlk")).unwrap();
    let project = dir.join("project");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_CUSTOM_TLK, ExoString::from("krezk"));
    info.root.write(&ifo::MOD_NAME, LocString::from_text(Language::ENGLISH, Gender::Male, "Krezk"));
    m.set_info(&info).unwrap();
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[talk]\nlines = \"100000-149999\"\n[talk.builders]\nab = \"100000-109999\"\n\
         cd = \"110000-119999\"\n",
    )
    .unwrap();
    mg_module::project_file::ProjectFile::set_builder_code(&project, Some("ab")).unwrap();
    let line = |text: &str| mg_module::talk::Line {
        text: text.into(),
        feminine: None,
        sound: String::new(),
        sound_length: 0.0,
    };
    let mut t =
        mg_module::talk::Table::create("krezk", &user.join("tlk"), Language::ENGLISH, false);
    t.add_line(&line("The Abbey of Saint Markovia")).unwrap();
    t.save().unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.settings.no_last_area = true;
    app.settings.talk_typed = true;
    app.open_module(&project);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    h.get_by_label("Custom Content").click();
    h.run_steps(3);
    shoot(&mut h, &dir, "typed-text-module-properties");
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run_steps(2);
    h.get_by_label("Language").click();
    h.run_steps(2);
    shoot(&mut h, &dir, "typed-text-options");
    h.state_mut().options = None;
    h.run_steps(2);
    let key = ResKey::parse("module", ResType::IFO).unwrap();
    let typed =
        LocString::from_text(Language::ENGLISH, Gender::Male, "The Abbey of Saint Markovia");
    h.state_mut().actions.push(mg_ui::Action::ApplyTyped(mg_edit::Command::new(
        "Module name",
        vec![mg_edit::Edit::SetField {
            key,
            path: GffPath::root(),
            label: "Mod_Name".into(),
            value: Some(mg_gff::Value::LocString(typed)),
        }],
    )));
    h.run_steps(3);
    shoot(&mut h, &dir, "typed-text-question");
    // The project turning it on for everyone: Options says so.
    h.state_mut().typed.ask = None;
    let toml = project.join("moonglow.toml");
    let text =
        std::fs::read_to_string(&toml).unwrap().replace("[talk]\n", "[talk]\ntyped = true\n");
    std::fs::write(&toml, text).unwrap();
    h.state_mut().ws.as_mut().unwrap().module.reread_project_file();
    h.state_mut().settings.talk_typed = false;
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run_steps(2);
    h.get_by_label("Language").click();
    h.run_steps(2);
    shoot(&mut h, &dir, "typed-text-options-project");
}

/// A script of 21,000 lines in its editor (`script-editor-top`,
/// `script-editor-middle`): its colors, a block comment and a raw string
/// over lines, the live check's underlined line (with the game),
/// bookmarks and a numbered one, and a selection over lines, at the top
/// and scrolled down to the middle.
#[test]
#[ignore]
fn script_editor_large() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-script-editor");
    let mut text = String::from(
        "/*\n * A block comment\n * over lines\n */\n#include \"x0_i0_position\"\n\n\
         const int LIMIT = 0x1F; // a hex number\nconst float SPEED = 1.5f;\n\
         string sRaw = r\"a raw string\nover two lines\";\n\nvoid main()\n{\n    \
         object oPC = OBJECT_SELF;\n    int n = nUndeclared;\n}\n",
    );
    for i in 0..3000 {
        text.push_str(&format!(
            "\nvoid Helper{i}(object oTarget, int nCount = {i})\n{{\n    // Step {i}.\n    \
             if (nCount > 2 && GetIsObjectValid(oTarget))\n        \
             SendMessageToPC(oTarget, \"Count \" + IntToString(nCount));\n}}\n"
        ));
    }
    let key = ResKey::parse("big_script", ResType::NSS).unwrap();
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.set(key, text.clone().into_bytes());
    let path = dir.join("script.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let install = mg_testkit::nwn_root().map(|root| GameInstall::new(&root, None, "en"));
    let mut app = Moonglow::new(install, Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let id = egui::Id::unique(("script", key));
    let select = |h: &mut Harness<'_, Moonglow>, from: usize, to: usize| {
        let mut state = egui::text_edit::TextEditState::load(&h.ctx, id).unwrap_or_default();
        let c = egui::text::CCursorRange::two(
            egui::text::CCursor::new(from),
            egui::text::CCursor::new(to),
        );
        state.cursor.set_char_range(Some(c));
        state.store(&h.ctx, id);
        h.ctx.memory_mut(|m| m.request_focus(id));
    };
    let line_start = mg_ui::script_tools::line_start;
    // Bookmarks on lines 3 and 7, number 2 on line 12.
    for line in [2, 6] {
        h.state_mut().script_tools.jump = Some((key, line_start(&text, line)));
        h.run_steps(2);
        h.key_press(egui::Key::F5);
        h.run_steps(2);
    }
    h.state_mut().script_tools.jump = Some((key, line_start(&text, 11)));
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Num2);
    h.run_steps(2);
    // Selected from the middle of line 13 to the middle of line 15.
    select(&mut h, line_start(&text, 12) + 6, line_start(&text, 14) + 9);
    // (Long enough for the live check's pause.)
    for _ in 0..10 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    shoot(&mut h, &dir, "script-editor-top");
    // Halfway down, a selection over lines there.
    let line = text.lines().count() / 2;
    let from = line_start(&text, line) + 4;
    h.state_mut().script_tools.jump = Some((key, from));
    h.run_steps(3);
    select(&mut h, from, line_start(&text, line + 3) + 2);
    shoot(&mut h, &dir, "script-editor-middle");
    eprintln!("{}", dir.display());
}

/// The placeables palette grouped by what each one is
/// (`target/test-output/screens-palette-groups/`): a grouping of the
/// project's (`[palette.kind]`, the groupings proposal's rules) on TDoD's
/// 14,665 placeables where `MOONGLOW_HAKS` has `tdod_blueprints.hak`, else
/// on the game's: Group by, the groups closed (`palette-grouped`), a
/// search within them, each group with its categories
/// (`palette-grouped-search`), and in a list, Then by Category off
/// (`palette-grouped-flat`).
#[test]
#[ignore]
fn palette_grouped_by_kind() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-palette-groups");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let tdod = (mg_testkit::builder_hak_dirs().into_iter())
        .map(|d| d.join("tdod_blueprints.hak"))
        .find(|h| h.is_file());
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    if let Some(hak) = &tdod {
        let to = user.join("hak/tdod_blueprints.hak");
        let _ = std::fs::remove_file(&to);
        mg_testkit::link_or_copy(hak, &to).unwrap();
        let mut item = ifo::MOD_HAK_LIST.new_item();
        item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("tdod_blueprints"));
        info.root.set(ifo::MOD_HAK_LIST.label, mg_gff::Value::List(vec![item]));
    }
    m.set_info(&info).unwrap();
    let path = dir.join("kinds.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    std::fs::write(
        dir.join("kinds.moonglow.toml"),
        r#"[palette.kind]
types = ["utp"]
words_of = '^.*?:\s*(.*?)\s*(?:,\s*after\b.*?)?\s*(?:\(|\[|$)'
[[palette.kind.group]]
name = "Plants"
names = ["plant", "bush", "fern", "flower", "flowers", "ivy", "tree", "grass", "shrub", "weed"]
[[palette.kind.group]]
name = "Containers"
names = ["chest", "barrel", "barrels", "crate", "crates", "box", "sack", "basket", "urn"]
[[palette.kind.group]]
name = "Food"
names = ["food", "bread", "cheese", "meat", "fish", "fruit", "apple", "ham", "pie"]
[[palette.kind.group]]
name = "Lights"
names = ["lamp", "lantern", "candle", "candles", "torch", "brazier", "chandelier"]
[[palette.kind.group]]
name = "Seats"
names = ["chair", "chairs", "stool", "bench", "throne"]
[[palette.kind.group]]
name = "Tables"
names = ["table", "tables", "desk", "counter"]
[[palette.kind.group]]
name = "Beds"
names = ["bed", "beds", "cot", "bedroll"]
"#,
    )
    .unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = true;
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter.clear();
    app.settings.palette_gallery = false;
    app.settings.palette_group_by.insert("utp".into(), "kind".into());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 1000.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(8);
    shoot(&mut h, &dir, "palette-grouped");
    h.state_mut().palette.filter = "table".into();
    h.run_steps(6);
    shoot(&mut h, &dir, "palette-grouped-search");
    h.state_mut().settings.palette_flat = vec!["utp".into()];
    h.run_steps(6);
    shoot(&mut h, &dir, "palette-grouped-flat");
    eprintln!("{} (TDoD's: {})", dir.display(), tdod.is_some());
}

/// The placeables palette by where each blueprint comes from
/// (`target/test-output/screens-palette-source/`), on a module of a few
/// placeables of its own and a hak of two more, made here from the game's
/// chest: the Custom palette with the Source filter on Module and Haks,
/// its popover open (`palette-source-filter`, `-open`), the Standard one
/// grouped by Source (`palette-source-grouped`); then the project's
/// `[palette] stock = "mark"`, the game's blueprints marked in the list
/// and the Gallery (`palette-stock-mark`, `-gallery`), and `"hide"`,
/// the Standard palette without them and the More menu open
/// (`palette-stock-hide`).
#[test]
#[ignore]
fn palette_by_source() {
    use mg_core::ResRef;
    use mg_gff::{Gff, Value};
    use mg_module::palette::BlueprintKind;
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-palette-source");
    let user = dir.join("user");
    let _ = std::fs::remove_dir_all(&user);
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user.clone()), "en")),
        Box::new(NoDialogs::default()),
    );
    let game = app.game.clone().unwrap();
    let chest = game.resman.get_named("plc_chest1", ResType::UTP).unwrap().to_vec();
    let named = |resref: &str, name: &str| {
        let mut g = Gff::read(&chest).unwrap();
        let text =
            mg_core::LocString::from_text(mg_core::Language::ENGLISH, mg_core::Gender::Male, name);
        g.root.set("LocName", Value::LocString(text));
        g.root.set("TemplateResRef", Value::resref(ResRef::from_str(resref).unwrap()));
        g.to_bytes().unwrap()
    };
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    for (r, n) in [("hk_crate", "Supply Crate"), ("hk_coffer", "Iron Coffer")] {
        hak.add(ResRef::from_str(r).unwrap(), ResType::UTP, named(r, n)).unwrap();
    }
    std::fs::write(user.join("hak/mg_props.hak"), hak.to_bytes().unwrap()).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = mg_module::new::new_module(&game, "Sources", &mut rng).unwrap();
    for (r, n) in [("my_chest", "Oak Chest"), ("my_strongbox", "Strongbox"), ("my_trunk", "Trunk")]
    {
        m.set(ResKey::parse(r, ResType::UTP).unwrap(), named(r, n));
    }
    // (No custom palette file: Moonglow makes it of the module's and its
    // hak's blueprints.)
    m.remove(&BlueprintKind::Placeable.custom_key());
    let mut info = m.info().unwrap();
    let mut item = ifo::MOD_HAK_LIST.new_item();
    item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("mg_props"));
    info.root.set(ifo::MOD_HAK_LIST.label, Value::List(vec![item]));
    m.set_info(&info).unwrap();
    let path = dir.join("sources.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    // (Let go of, so the window can put the module's hak over it.)
    drop(game);
    let toml = dir.join("sources.moonglow.toml");
    let _ = std::fs::remove_file(&toml);
    app.open_module(&path);
    app.palette_dock = true;
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, true);
    app.palette.filter.clear();
    app.settings.palette_gallery = false;
    app.settings.right_dock_width = Some(380);
    let chosen = |specs: &[&str]| specs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    app.settings.palette_filter.insert("utp".into(), chosen(&["source/Module", "source/Haks"]));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 1000.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    settle(&mut h);
    h.run_steps(8);
    shoot(&mut h, &dir, "palette-source-filter");
    if let Some(n) = h.query_by_label("Filter (2)") {
        n.click();
        h.run_steps(4);
        shoot(&mut h, &dir, "palette-source-filter-open");
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
    }
    h.state_mut().settings.palette_filter.clear();
    h.state_mut().palette.custom = false;
    h.state_mut().settings.palette_group_by.insert("utp".into(), "source".into());
    h.run_steps(8);
    shoot(&mut h, &dir, "palette-source-grouped");
    h.state_mut().settings.palette_group_by.clear();
    let stock = |h: &mut Harness<'_, Moonglow>, word: &str| {
        std::fs::write(&toml, format!("[palette]\nstock = \"{word}\"\n")).unwrap();
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.module.project_file.apply(
            "moonglow.toml",
            &format!("[palette]\nstock = \"{word}\"\n"),
            false,
        );
        h.run_steps(8);
    };
    stock(&mut h, "mark");
    // (A search opens the categories with a match.)
    h.state_mut().palette.filter = "chest".into();
    h.run_steps(8);
    shoot(&mut h, &dir, "palette-stock-mark");
    h.state_mut().settings.palette_gallery = true;
    // (Until the pictures are made.)
    for _ in 0..40 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    settle(&mut h);
    shoot(&mut h, &dir, "palette-stock-mark-gallery");
    h.state_mut().settings.palette_gallery = false;
    h.state_mut().palette.filter.clear();
    stock(&mut h, "hide");
    if let Some(n) = h.query_by_label("More") {
        n.click();
        h.run_steps(4);
    }
    shoot(&mut h, &dir, "palette-stock-hide");
    eprintln!("{}", dir.display());
}

/// The placeables palette's Filter (`target/test-output/screens-palette-filter/`):
/// `palette_grouped_by_kind`'s project with a second grouping
/// (`[palette.property]`, authored here). Kind: Tables and Property:
/// Large with Group by on Category, its popover open, in both themes; in
/// a pane under 300 points wide; Group by Kind with Property: Large
/// (`palette-filter-grouped`); and a group that is gone, which matches
/// nothing (`palette-filter-stale`).
#[test]
#[ignore]
fn palette_combined_filter() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-palette-filter");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let tdod = (mg_testkit::builder_hak_dirs().into_iter())
        .map(|d| d.join("tdod_blueprints.hak"))
        .find(|h| h.is_file());
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    if let Some(hak) = &tdod {
        let to = user.join("hak/tdod_blueprints.hak");
        let _ = std::fs::remove_file(&to);
        mg_testkit::link_or_copy(hak, &to).unwrap();
        let mut item = ifo::MOD_HAK_LIST.new_item();
        item.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("tdod_blueprints"));
        info.root.set(ifo::MOD_HAK_LIST.label, mg_gff::Value::List(vec![item]));
    }
    m.set_info(&info).unwrap();
    let path = dir.join("kinds.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    std::fs::write(
        dir.join("kinds.moonglow.toml"),
        r#"[palette.kind]
types = ["utp"]
words_of = '^.*?:\s*(.*?)\s*(?:,\s*after\b.*?)?\s*(?:\(|\[|$)'
[[palette.kind.group]]
name = "Plants"
names = ["plant", "bush", "fern", "flower", "flowers", "ivy", "tree", "grass", "shrub", "weed"]
[[palette.kind.group]]
name = "Containers"
names = ["chest", "barrel", "barrels", "crate", "crates", "box", "sack", "basket", "urn"]
[[palette.kind.group]]
name = "Food"
names = ["food", "bread", "cheese", "meat", "fish", "fruit", "apple", "ham", "pie"]
[[palette.kind.group]]
name = "Lights"
names = ["lamp", "lantern", "candle", "candles", "torch", "brazier", "chandelier"]
[[palette.kind.group]]
name = "Seats"
names = ["chair", "chairs", "stool", "bench", "throne"]
[[palette.kind.group]]
name = "Tables"
names = ["table", "tables", "desk", "counter"]
[[palette.kind.group]]
name = "Beds"
names = ["bed", "beds", "cot", "bedroll"]

[palette.property]
types = ["utp"]
words_of = '^.*?:\s*(.*?)\s*(?:,\s*after\b.*?)?\s*(?:\(|\[|$)'
[[palette.property.group]]
name = "Large"
names = ["large", "big", "huge", "long", "tall"]
[[palette.property.group]]
name = "Small"
names = ["small", "tiny", "short"]
[[palette.property.group]]
name = "Broken"
names = ["broken", "ruined", "damaged", "rotten"]
[[palette.property.group]]
name = "Lit"
names = ["lit", "burning", "fire", "glowing"]
[[palette.property.group]]
name = "Open"
names = ["open", "opened"]
"#,
    )
    .unwrap();
    let mut app = Moonglow::new(
        Some(GameInstall::new(&root, Some(user), "en")),
        Box::new(NoDialogs::default()),
    );
    app.open_module(&path);
    app.palette_dock = true;
    show_palette(&mut app);
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter.clear();
    app.settings.palette_gallery = false;
    let chosen = |specs: &[&str]| specs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    app.settings.palette_filter.insert("utp".into(), chosen(&["kind/Tables", "property/Large"]));
    let mut held = Some(app);
    for light in [false, true] {
        let theme = if light { "light" } else { "dark" };
        let mut app = held.take().expect("the window");
        app.settings.light_theme = light;
        app.settings.right_dock_width = Some(380);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1400.0, 1000.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(8);
        shoot_in(&mut h, &dir, &format!("palette-filter-{theme}"), light);
        h.get_by_label("Filter (2)").click();
        h.run_steps(4);
        shoot_in(&mut h, &dir, &format!("palette-filter-open-{theme}"), light);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        if light {
            // A pane under 300 points: the chips wrap under Filter.
            h.state_mut().settings.right_dock_width = Some(270);
            h.run_steps(8);
            shoot_in(&mut h, &dir, "palette-filter-narrow", light);
            h.state_mut().settings.right_dock_width = Some(380);
            // Group by Kind, Property: Large on top of it.
            let s = &mut h.state_mut().settings;
            s.palette_group_by.insert("utp".into(), "kind".into());
            s.palette_filter.insert("utp".into(), chosen(&["property/Large"]));
            h.run_steps(8);
            shoot_in(&mut h, &dir, "palette-filter-grouped", light);
            // A group renamed since: its chip grayed, nothing shown.
            let s = &mut h.state_mut().settings;
            s.palette_group_by.remove("utp");
            s.palette_filter.insert("utp".into(), chosen(&["property/Huge"]));
            h.run_steps(8);
            shoot_in(&mut h, &dir, "palette-filter-stale", light);
            h.state_mut()
                .settings
                .palette_filter
                .insert("utp".into(), chosen(&["kind/Tables", "property/Large"]));
        }
        held = Some(h.into_state());
    }
    eprintln!("{} (TDoD's: {})", dir.display(), tdod.is_some());
}

/// The theme's second round (`target/test-output/screens-theme-rows/`): a
/// game blueprint viewed (its check boxes read only, one under the
/// pointer), a script's editor with the keys (no frame around the code)
/// and a window with more scripts' tabs than its tab bar holds.
#[test]
#[ignore]
fn theme_read_only_focus_and_tabs() {
    use egui_kittest::kittest::Queryable;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-theme-rows");
    let scratch = mg_testkit::scratch_dir("screens-theme-rows");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let scripts: Vec<ResKey> = (0..14)
        .map(|i| ResKey::parse(&format!("script_number_{i:02}"), ResType::NSS).unwrap())
        .collect();
    for s in &scripts {
        m.set(*s, b"void main()\n{\n    int n = 1;\n}\n".to_vec());
    }
    let path = scratch.join("t.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let install = GameInstall::new(&root, None, "en");
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 760.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    settle(&mut h);
    // A game placeable viewed: its Basic page's check boxes.
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    {
        let app = h.state_mut();
        let data = app.game.as_ref().unwrap().resman.get(&chest).unwrap().into_owned();
        app.ws.as_mut().unwrap().view(chest, mg_gff::Gff::read(&data).unwrap());
        app.blueprint_pages.insert((chest, GffPath::root()), "Basic");
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(chest)));
    }
    settle(&mut h);
    let plot = h.query_all_by_label("Plot").last().map(|n| n.rect().center());
    if let Some(at) = plot {
        h.hover_at(at);
    }
    shoot(&mut h, &dir, "readonly");
    let tab = h.state().dock.find_tab(&mg_ui::Tab::Blueprint(chest)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    settle(&mut h);
    // A game sound viewed: its Volume slider, quiet, under the pointer.
    let sound = {
        let game = h.state().game.as_ref().unwrap();
        let name = game.resman.list(ResType::UTS).into_iter().next().expect("a game sound");
        ResKey::new(name, ResType::UTS)
    };
    {
        let app = h.state_mut();
        let data = app.game.as_ref().unwrap().resman.get(&sound).unwrap().into_owned();
        app.ws.as_mut().unwrap().view(sound, mg_gff::Gff::read(&data).unwrap());
        app.blueprint_pages.insert((sound, GffPath::root()), "Basic");
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(sound)));
    }
    settle(&mut h);
    if let Some(at) = h.query_all_by_role(egui::accesskit::Role::Slider).next().map(|n| n.rect()) {
        h.hover_at(at.center());
    }
    shoot(&mut h, &dir, "readonly-slider");
    let tab = h.state().dock.find_tab(&mg_ui::Tab::Blueprint(sound)).unwrap();
    h.state_mut().dock.remove_tab(tab);
    settle(&mut h);
    // A script with the keys.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(scripts[0])));
    settle(&mut h);
    let code = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
    h.get(code).click();
    h.run_steps(2);
    shoot(&mut h, &dir, "script-focus");
    // The rest of the scripts, gathered in its window.
    for s in &scripts[1..] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(*s)));
        h.run_steps(2);
    }
    settle(&mut h);
    shoot(&mut h, &dir, "many-tabs");
    // The tab bar scrolled along: the first tabs out of sight at its left.
    // (A tab's words are not its accessible name: the bar by its place,
    // the scripts' window's, over the main window's.)
    h.hover_at(egui::pos2(590.0, 110.0));
    for _ in 0..6 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -120.0),
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
        });
        h.run_steps(1);
    }
    settle(&mut h);
    shoot(&mut h, &dir, "many-tabs-scrolled");
}

/// Windows at the sizes they open at, on a screen with room for them
/// (`target/test-output/screens-theme-rows/`): a conversation, a script,
/// the Factions, a creature's blueprint and its raw fields, the Journal
/// and the manual, each alone, to see what each shows at
/// its height (`Tab::window_size`).
#[test]
#[ignore]
fn windows_at_their_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-theme-rows");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.no_last_area = true;
    app.open_module(&root.join("data/nwm/Prelude.nwm"));
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1700.0, 1300.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    settle(&mut h);
    let script = h.state().ws.as_ref().unwrap().module.keys_of(ResType::NSS).next().unwrap();
    let creature = h.state().ws.as_ref().unwrap().module.keys_of(ResType::UTC).next().unwrap();
    for (tab, name) in [
        (mg_ui::Tab::Dialog(ResKey::parse("m0q01a02olge", ResType::DLG).unwrap()), "conversation"),
        (mg_ui::Tab::Script(*script), "script"),
        (mg_ui::Tab::Factions, "factions"),
        (mg_ui::Tab::Blueprint(*creature), "creature"),
        (mg_ui::Tab::Journal, "journal"),
        (mg_ui::Tab::Gff(*creature), "gff"),
        (mg_ui::Tab::Manual, "manual"),
    ] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        settle(&mut h);
        shoot(&mut h, &dir, &format!("opened-{name}"));
        let at = h.state().dock.find_tab(&tab).unwrap();
        h.state_mut().dock.remove_tab(at);
        settle(&mut h);
    }
}

// The shell's pictures, re-rendered by each task of the redesign's shell
// milestone (M3, `docs/ui-redesign-proposal.md`) and compared with the
// mock's boards Main, Narrow, WideArea, Floating and Welcome. Run them by
// their prefix, in both themes:
// `cargo test -p mg-ui --test screens -- --ignored shell_`
// (`target/test-output/screens/shell/`, `screens-light/shell/`).

/// The main window at `size` for the shell's pictures: `Chapter1` open
/// with its area `map_m1q1a` in the middle, the module tree, the palettes
/// and the log shown. Settled, with the area's shaders made.
fn shell_window(root: &std::path::Path, size: egui::Vec2) -> Harness<'static, Moonglow> {
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.no_last_area = true;
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.log.info("Opened Chapter1.nwm");
    let mut h = Harness::builder()
        .with_size(size)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    h
}

/// [`shell_window`] with the area open and an object of it selected, as
/// the mock's Main board shows.
fn shell_with_area(root: &std::path::Path, size: egui::Vec2) -> Harness<'static, Moonglow> {
    // (The palette shown in a window that folds no dock, then the window
    // at its size: as a builder's window narrowed, the docks as its width
    // has them. Shown in a narrower window, Tools › Palettes would have
    // unfolded the Right Dock by hand there, M3 T14.)
    let mut h = shell_window(root, size.max(egui::vec2(1600.0, 0.0)));
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    show_palette(h.state_mut());
    h.run_steps(5);
    h.set_size(size);
    h.run_steps(5);
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(mg_area::ObjectKind::Creature, 0)];
    // (The game's programs are made on threads of their own while the
    // view is drawn: time for them.)
    for _ in 0..40 {
        h.step();
        if h.state()
            .viewport
            .as_ref()
            .is_some_and(|vp| vp.renderer.drawn.game > 0 && vp.renderer.drawn.game_pending == 0)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    h
}

/// A crowded document tab bar (M3 T15, for the owner's ruling on where
/// a cut title is cut): the Main board's window with Chapter1's twelve
/// `at_m1q4…` scripts docked beside the area, their titles cut alike
/// (`doc_tabs_crowded.png`).
#[test]
#[ignore]
fn doc_tabs_crowded() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().settings.window_places = vec![("script".into(), "middle".into())];
    let mut scripts: Vec<ResKey> = {
        let ws = h.state().ws.as_ref().unwrap();
        ws.module
            .keys_of(ResType::NSS)
            .filter(|k| k.resref.to_string().to_ascii_lowercase().starts_with("at_m1q4"))
            .copied()
            .collect()
    };
    scripts.sort_by_key(|k| k.resref.to_string().to_ascii_lowercase());
    for key in scripts.into_iter().take(12) {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
        h.run_steps(2);
    }
    h.run_steps(10);
    shoot(&mut h, &dir, "doc_tabs_crowded");
}

#[test]
#[ignore]
fn shell_main() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    shoot(&mut h, &dir, "shell_main");
}

/// Quick Open (M3's T8) opened by Ctrl+P and `typed` typed (nothing for
/// an empty one), settled.
fn quick_open_typed(h: &mut Harness<'_, Moonglow>, typed: &str) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::P);
    h.run_steps(3);
    if !typed.is_empty() {
        h.event(egui::Event::Text(typed.into()));
        h.run_steps(3);
    }
}

/// Quick Open in the main window (`Main.png`'s Top Bar, the field at
/// rest in `shell_main`): the areas opened lately with nothing typed;
/// what "start" finds (the module's resources, a command, the game's
/// resources); the commands after `>` with their key caps; the line of
/// how many more (`target/test-output/screens/shell/quick_open*.png`).
#[test]
#[ignore]
fn quick_open() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let module = h.state().module_path().unwrap();
    let areas: Vec<String> = (h.state().ws.as_ref().unwrap().module.keys_of(ResType::ARE))
        .take(3)
        .map(|k| k.resref.to_string())
        .collect();
    for area in &areas {
        h.state_mut().settings.remember_area(&module, area);
    }
    quick_open_typed(&mut h, "");
    shoot(&mut h, &dir, "quick_open_recent");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    quick_open_typed(&mut h, "start");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    shoot(&mut h, &dir, "quick_open");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::P);
    h.run_steps(3);
    shoot(&mut h, &dir, "quick_open_commands");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    quick_open_typed(&mut h, "m1q");
    shoot(&mut h, &dir, "quick_open_more");
}

/// Quick Open with no module open: the recent modules, then the commands
/// that work without one (`quick_open_no_module.png`).
#[test]
#[ignore]
fn quick_open_no_module() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    for name in ["Chapter1.nwm", "Prelude.nwm"] {
        app.settings.remember(&root.join("data/nwm").join(name));
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    quick_open_typed(&mut h, "");
    shoot(&mut h, &dir, "quick_open_no_module");
}

/// Quick Open as the window narrows: capped at 300 in a 1280 window (at
/// rest and open), its icon at 760 and 420 with the field over the Top
/// Bar and the popover inside the window, and the popover in a 3440 by
/// 1440 window (`quick_open_1280*.png`, `_760`, `_420`, `_3440`).
#[test]
#[ignore]
fn quick_open_widths() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    for (w, h_) in [(1280.0, 800.0), (760.0, 700.0), (420.0, 600.0), (3440.0, 1440.0)] {
        let mut h = shell_window(&root, egui::vec2(w, h_));
        h.run_steps(3);
        if w == 1280.0 || w == 760.0 {
            shoot(&mut h, &dir, &format!("quick_open_{w}_rest"));
        }
        quick_open_typed(&mut h, "formosa");
        shoot(&mut h, &dir, &format!("quick_open_{w}"));
    }
}

/// The area view's states, each as the Status Bar shows its hints (M3's
/// T12; before it, the line under the area's toolbar): nothing selected,
/// one selected, several, Shift held over one, a drag under way, a
/// blueprint, a light and the start location being placed, the placeable
/// brush, Select Tiles with tiles selected and a refusal's notice, and a
/// tile brush (`shell_area_<state>.png`, the Main board's size).
#[test]
#[ignore]
fn shell_area_states() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let rect = h.state().area_views[&area].rect;
    let over = rect.center() + egui::vec2(-120.0, 60.0);
    h.event(egui::Event::PointerMoved(over));
    let reset = |h: &mut Harness<'_, Moonglow>| {
        let app = h.state_mut();
        app.palette.selected = None;
        app.palette.chosen.clear();
        app.palette.placing_light = None;
        app.palette.placing_start = false;
        app.palette.tile_brush = None;
        app.paint = false;
        let view = app.area_views.get_mut(&area).unwrap();
        view.tile_mode = false;
        view.tile_selection.clear();
        view.selection.clear();
    };
    let creature = (mg_area::ObjectKind::Creature, 0);
    reset(&mut h);
    shoot(&mut h, &dir, "shell_area_idle");
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![creature];
    shoot(&mut h, &dir, "shell_area_one");
    let several = vec![creature, (mg_area::ObjectKind::Creature, 1)];
    h.state_mut().area_views.get_mut(&area).unwrap().selection = several;
    shoot(&mut h, &dir, "shell_area_several");
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![creature];
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    shoot(&mut h, &dir, "shell_area_shift");
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(2);
    // A drag of the creature under way.
    let at = {
        let view = &h.state().area_views[&area];
        let o = view.model.as_ref().unwrap().object(creature.0, creature.1).unwrap();
        view.screen_pos(o.position).unwrap()
    };
    let button = |h: &mut Harness<'_, Moonglow>, pos, pressed| {
        let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
        h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
        h.run_steps(1);
    };
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(2);
    button(&mut h, at, true);
    for k in 1..=6 {
        h.event(egui::Event::PointerMoved(at + egui::vec2(8.0 * k as f32, 4.0 * k as f32)));
        h.run_steps(1);
    }
    shoot(&mut h, &dir, "shell_area_drag");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    button(&mut h, at + egui::vec2(48.0, 24.0), false);
    h.event(egui::Event::PointerMoved(over));
    reset(&mut h);
    h.state_mut().palette.selected = Some(ResKey::parse("plc_statue1", ResType::UTP).unwrap());
    shoot(&mut h, &dir, "shell_area_placing");
    reset(&mut h);
    h.state_mut().palette.placing_light = Some(0);
    shoot(&mut h, &dir, "shell_area_light");
    reset(&mut h);
    h.state_mut().palette.placing_start = true;
    shoot(&mut h, &dir, "shell_area_start");
    reset(&mut h);
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(ResKey::parse("plc_tree", ResType::UTP).unwrap());
        app.palette.chosen = vec![ResKey::parse("plc_shrub", ResType::UTP).unwrap()];
        app.paint = true;
    }
    shoot(&mut h, &dir, "shell_area_paint");
    reset(&mut h);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.tile_mode = true;
        view.tile_selection = vec![(1, 1), (2, 1), (1, 2), (2, 2), (1, 3), (2, 3)];
    }
    shoot(&mut h, &dir, "shell_area_tiles");
    reset(&mut h);
    let tileset = h.state().area_views[&area].model.as_ref().unwrap().tileset.unwrap();
    h.state_mut().palette.tile_brush = Some(mg_ui::terrain_mode::TileBrush {
        tileset,
        label: "Raise/Lower".into(),
        brush: mg_area::terrain::Brush::RaiseLower,
        target: None,
        exact: false,
    });
    shoot(&mut h, &dir, "shell_area_brush");
}

/// The Status Bar with an area's hints and counts (an object selected,
/// the log closed, its last line said) in windows 420, 640, 1000 and 1600
/// points wide (`shell_status_hints_<width>.png`): the folder, then the
/// hints from the end, then the line, then the counts give way.
#[test]
#[ignore]
fn shell_status_hints() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    for width in [420.0, 640.0, 1000.0, 1600.0] {
        let mut h = shell_with_area(&root, egui::vec2(width, 600.0));
        h.state_mut().settings.hide_log = true;
        h.state_mut().log.info("Opened map_m1q1a, 192 objects");
        shoot(&mut h, &dir, &format!("shell_status_hints_{width}"));
    }
}

/// The Outliner (M3's T13) as the LightArea crop board has it: the
/// Main board's window with the Plague Victim Pyre selected (its kind
/// opened, its row marked and brought into sight), Encounters, Sounds,
/// Triggers and Waypoints hidden (their rows quiet, their eyes struck);
/// the whole window (`shell_outliner.png`) and the Left Dock's lower part
/// (`shell_outliner_crop.png`, beside `LightArea_crop_outl.png`).
#[test]
#[ignore]
fn shell_outliner() {
    use mg_area::ObjectKind;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    // (The board's: the pyre, else the first placeable.)
    let pyre = pyre_index(&mut h);
    {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        for kind in
            [ObjectKind::Encounter, ObjectKind::Sound, ObjectKind::Trigger, ObjectKind::Waypoint]
        {
            view.show[kind.index()] = false;
        }
        view.selection = vec![(ObjectKind::Placeable, pyre)];
    }
    // (Its kind opened and scrolled to over a few frames.)
    for _ in 0..30 {
        h.step();
    }
    shoot(&mut h, &dir, "shell_outliner");
    // The Left Dock's lower part: the seam, the Outliner.
    let crop = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let header = h.get_by_label(mg_ui::OUTLINER).get_by_label("Collapse All").rect();
        let image = h.render().expect("render");
        let ppp = image.width() as f32 / 1600.0;
        let (x, y) = (0, ((header.center().y - 13.0 - 22.0) * ppp) as u32);
        let (w, hh) = ((272.0 * ppp) as u32, image.height() - y - (24.0 * ppp) as u32);
        let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        crop.save(picture_dir(&dir).join(format!("{name}.png"))).unwrap();
    };
    crop(&mut h, "shell_outliner_crop");
    // Every kind closed (Collapse All): the kinds alone, the hidden ones
    // quiet with their eyes struck, those with nothing placed without an
    // arrow.
    h.get_by_label(mg_ui::OUTLINER).get_by_label("Collapse All").click();
    for _ in 0..20 {
        h.step();
    }
    shoot(&mut h, &dir, "shell_outliner_kinds");
    crop(&mut h, "shell_outliner_kinds_crop");
}

/// The Outliner's Start Location row (5.13.0), first above the kinds of
/// the area the module starts in: Chapter1's `map_m1q1a` made its start
/// area, at scales 1 and 2, the row not selected
/// (`shell_outliner_start_<scale>x.png`) and selected in the view, marked
/// (`shell_outliner_start_marked_<scale>x.png`); the Left Dock's lower part.
#[test]
#[ignore]
fn shell_outliner_start() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    for scale in [1.0_f32, 2.0] {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.set_render_state(rs.clone());
        app.settings.no_last_area = true;
        // (The game's module is changed in memory alone.)
        app.settings.no_autosave = true;
        app.open_module(&root.join("data/nwm/Chapter1.nwm"));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .with_pixels_per_point(scale)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        themed(&mut h);
        h.run_steps(3);
        let entry = mg_edit::Edit::SetField {
            key: ResKey::parse("module", ResType::IFO).unwrap(),
            path: GffPath::root(),
            label: "Mod_Entry_Area".into(),
            value: Some(mg_gff::Value::resref(area)),
        };
        h.state_mut()
            .actions
            .push(mg_ui::Action::Apply(mg_edit::Command::new("Start", vec![entry])));
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        h.run_steps(5);
        show_palette(h.state_mut());
        for _ in 0..20 {
            h.step();
        }
        let crop = |h: &mut Harness<'_, Moonglow>, name: &str| {
            let header = h.get_by_label(mg_ui::OUTLINER).get_by_label("Collapse All").rect();
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / 1600.0;
            let (x, y) = (0, ((header.center().y - 13.0 - 22.0) * ppp) as u32);
            let foot = (((header.center().y + 300.0) * ppp) as u32).min(image.height());
            let (w, hh) = ((272.0 * ppp) as u32, foot - y);
            let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
            crop.save(picture_dir(&dir).join(format!("{name}_{scale}x.png"))).unwrap();
        };
        h.get_by_label(mg_ui::OUTLINER).get_by_label("Start Location, where players start");
        crop(&mut h, "shell_outliner_start");
        {
            let view = h.state_mut().area_views.get_mut(&area).unwrap();
            view.selection.clear();
            view.start_selected = true;
        }
        for _ in 0..10 {
            h.step();
        }
        crop(&mut h, "shell_outliner_start_marked");
    }
}

#[test]
#[ignore]
fn shell_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1280.0, 800.0));
    shoot(&mut h, &dir, "shell_narrow");
}

/// The Main board's window (the area open, an object selected, the log
/// open) at each width the shell yields at, from the least window to the
/// widest board (M3's T14): `shell_width_<width>.png`, 800 points high
/// under 2560 and 1440 from 2560 (the wide boards').
#[test]
#[ignore]
fn shell_widths() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    for width in
        [420, 640, 760, 796, 962, 1000, 1280, 1399, 1400, 1499, 1500, 1600, 2559, 2560, 3440]
    {
        let high = if width >= 2560 { 1440.0 } else { 800.0 };
        let mut h = shell_with_area(&root, egui::vec2(width as f32, high));
        shoot(&mut h, &dir, &format!("shell_width_{width}"));
    }
}

/// A dock unfolded by hand where the window's width folds it (M3 T14):
/// at 1280 the Left Dock (`shell_by_hand_1280_left.png`); at 420 the
/// Right Dock (`shell_by_hand_420_right.png`), and the Left Dock after it,
/// which folds the Right Dock there (`shell_by_hand_420_left.png`).
#[test]
#[ignore]
fn shell_by_hand() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut h = shell_with_area(&root, egui::vec2(1280.0, 800.0));
        unfold_left_dock(&mut h);
        shoot(&mut h, &dir, "shell_by_hand_1280_left");
    }
    let mut h = shell_with_area(&root, egui::vec2(420.0, 800.0));
    h.step();
    h.get_by_label("Show the Right Dock").click();
    frames_until(&mut h, "the Right Dock", |h| h.query_by_label("Fold the Right Dock").is_some());
    shoot(&mut h, &dir, "shell_by_hand_420_right");
    unfold_left_dock(&mut h);
    shoot(&mut h, &dir, "shell_by_hand_420_left");
}

/// The Main board's window at the least window the shell takes
/// (`mg_ui::LEAST_WINDOW_SIZE`, 420 by 320), as it yields there
/// (`shell_least.png`), and with the Left Dock unfolded by hand
/// (`shell_least_left.png`), for the manual's chapter on the main window.
#[test]
#[ignore]
fn shell_least() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, mg_ui::LEAST_WINDOW_SIZE);
    shoot(&mut h, &dir, "shell_least");
    unfold_left_dock(&mut h);
    shoot(&mut h, &dir, "shell_least_left");
}

/// The Left Dock unfolded by hand where the window's width folds it (under
/// 1500 points, M3 T14): its strip's chevron clicked, as a builder looking
/// at the tree there does. Nothing where it is open or holds no panel.
fn unfold_left_dock(h: &mut Harness<'_, Moonglow>) {
    h.step();
    let Some(chevron) = h.query_by_label("Show the Left Dock") else { return };
    chevron.click();
    frames_until(h, "the Left Dock unfolded", |h| h.query_by_label("Fold the Left Dock").is_some());
}

/// Frames until `done` says so, for 30 seconds at most, failing with
/// `what` (an area's view asks for frames as it animates, so `settle`
/// never ends beside one).
fn frames_until(
    h: &mut Harness<'_, Moonglow>,
    what: &str,
    done: impl Fn(&Harness<'_, Moonglow>) -> bool,
) {
    let started = std::time::Instant::now();
    while !done(h) {
        assert!(started.elapsed().as_secs() < 30, "never: {what}");
        h.step();
    }
}

/// The WideArea board's tabs: Module Properties, the area (changed, its
/// modified dot), Faribeth's blueprint in the area's group, and the script
/// `m1q3_formosa_9` in a second group at its right (Split Editor), the
/// focus back in the area's group.
fn board_tabs(h: &mut Harness<'_, Moonglow>) {
    let script = mg_ui::Tab::Script(ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap());
    let utc = mg_ui::Tab::Blueprint(ResKey::parse("m1q1faribeth", ResType::UTC).unwrap());
    let area = mg_ui::Tab::Area(mg_core::ResRef::from_str("map_m1q1a").unwrap());
    h.state_mut().settings.window_places =
        ["script", "creature"].iter().map(|k| (k.to_string(), "middle".to_string())).collect();
    for tab in [utc, script] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        frames_until(h, "the tab drawn", |h| h.state().tab_rect(&tab).is_some());
    }
    h.state_mut().actions.push(mg_ui::Action::SplitEditor);
    frames_until(h, "two editor groups", |h| {
        h.state().dock.iter_leaves().filter(|(p, _)| p.surface.is_main()).count() == 2
    });
    // (The area changed: its tab's dot.)
    area_changed(h);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(area.clone()));
    frames_until(h, "the area's group focused", |h| h.state().active_editor() == Some(&area));
}

#[test]
#[ignore]
fn shell_wide() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(3440.0, 1440.0));
    board_tabs(&mut h);
    shoot(&mut h, &dir, "shell_wide");
}

/// The document tabs (M3's T9), at the Main board's size: the board's
/// tabs in two groups with the focus in each (`shell_groups_left`,
/// `_right`); a modified script beside the modified area
/// (`shell_tabs_modified`); an inactive tab hovered, its close button
/// shown (`shell_tabs_hover`); a tab being dragged (`shell_tab_dragged`);
/// and thirty tabs in an 800 point window (`shell_tabs_30`).
#[test]
#[ignore]
fn shell_doc_tabs() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
        board_tabs(&mut h);
        shoot(&mut h, &dir, "shell_groups_left");
        let script = mg_ui::Tab::Script(ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap());
        let tab_rect =
            |h: &Harness<'_, Moonglow>, tab: &mg_ui::Tab| h.state().tab_rect(tab).expect("drawn");
        let at = tab_rect(&h, &script).center();
        // (The press and the release in frames of their own, as a click.)
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.step();
        }
        frames_until(&mut h, "the script's group focused", |h| {
            h.state().active_editor() == Some(&script)
        });
        shoot(&mut h, &dir, "shell_groups_right");
        // The script typed in: its dot too.
        let key = ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap();
        h.state_mut().script_tools.jump = Some((key, 0));
        let editor = egui::Id::unique(("script", key));
        let started = std::time::Instant::now();
        while !h.ctx.memory(|m| m.has_focus(editor)) {
            assert!(started.elapsed().as_secs() < 10, "the script's editor never had the keys");
            h.step();
        }
        h.event(egui::Event::Text("// ".into()));
        frames_until(&mut h, "the script's dot", |h| {
            h.get_all_by_role(egui::accesskit::Role::Tab).any(|n| {
                let node = n.accesskit_node();
                node.label().as_deref() == Some("m1q3_formosa_9.nss")
                    && node.description().as_deref() == Some("Modified")
            })
        });
        shoot(&mut h, &dir, "shell_tabs_modified");
        // Module Properties under the pointer.
        let module = tab_rect(&h, &mg_ui::Tab::ModuleProperties);
        h.hover_at(module.center());
        frames_until(&mut h, "its close button", |h| {
            h.query_by_label("Close Module Properties").is_some()
        });
        shoot(&mut h, &dir, "shell_tabs_hover");
        // Faribeth's tab held and dragged down over the area's view.
        let utc = mg_ui::Tab::Blueprint(ResKey::parse("m1q1faribeth", ResType::UTC).unwrap());
        let from = tab_rect(&h, &utc).center();
        h.hover_at(from);
        h.step();
        // (A frame for each event of the drag: the press, then each move.)
        h.event(egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
        for i in 1..=12 {
            h.event(egui::Event::PointerMoved(from + egui::vec2(10.0 * i as f32, 20.0 * i as f32)));
            h.step();
        }
        shoot(&mut h, &dir, "shell_tab_dragged");
        h.event(egui::Event::PointerButton {
            pos: from + egui::vec2(120.0, 240.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        frames_until(&mut h, "the drag over", |h| h.ctx.dragged_id().is_none());
    }
    // Thirty tabs in 800 points.
    let mut h = shell_window(&root, egui::vec2(800.0, 600.0));
    h.state_mut().settings.window_places = vec![("script".into(), "middle".into())];
    let scripts: Vec<ResKey> =
        (h.state().ws.as_ref().unwrap().module.keys_of(ResType::NSS)).take(30).copied().collect();
    for key in scripts {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(key)));
    }
    settle(&mut h);
    shoot(&mut h, &dir, "shell_tabs_30");
}

#[test]
#[ignore]
fn shell_floating() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let script = mg_ui::Tab::Script(ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    h.run_steps(3);
    place(&mut h, &script, (420.0, 120.0), (820.0, 560.0));
    h.run_steps(10);
    shoot(&mut h, &dir, "shell_floating");
}

/// A script and a creature's Properties opened in each mode of Options ›
/// General › Open editors (M3's T10), against the Main board (As Tabs:
/// both tabs of the area's group, the Properties in front) and the
/// Floating board (As Floating Windows: windows over the area):
/// `shell_open_editors_tabs`, `shell_open_editors_floating`.
#[test]
#[ignore]
fn shell_open_editors() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    for (mode, name) in [
        (mg_ui::OpenEditors::Tabs, "shell_open_editors_tabs"),
        (mg_ui::OpenEditors::Floating, "shell_open_editors_floating"),
    ] {
        let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
        h.state_mut().settings.open_editors = mode;
        let script = mg_ui::Tab::Script(ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap());
        let faribeth = mg_ui::Tab::Blueprint(ResKey::parse("m1q1faribeth", ResType::UTC).unwrap());
        for tab in [&script, &faribeth] {
            h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
            frames_until(&mut h, "the tab drawn", |h| h.state().tab_rect(tab).is_some());
        }
        if mode == mg_ui::OpenEditors::Floating {
            place(&mut h, &script, (330.0, 120.0), (820.0, 520.0));
            place(&mut h, &faribeth, (760.0, 300.0), (700.0, 560.0));
            let at = |h: &Harness<'_, Moonglow>| h.state().tab_rect(&faribeth).map(|r| r.left());
            frames_until(&mut h, "the windows placed", |h| at(h).is_some_and(|x| x > 700.0));
        }
        // (The Properties' first page laid out, its portrait among it.)
        // (In Faribeth's window: the Properties panel shows the creature
        // selected in the area, its First name too.)
        let window = mg_ui::blueprint::WINDOW_GROUP;
        frames_until(&mut h, "the Properties drawn", |h| {
            h.query_all_by_label(window).any(|w| w.query_by_label("First name").is_some())
        });
        shoot(&mut h, &dir, name);
    }
}

/// The Left Dock folded to its strip (the chevron, the Module panel's
/// icon) at the narrow board's size.
#[test]
#[ignore]
fn shell_left_folded() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1280.0, 800.0));
    h.state_mut().settings.hide_tree = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_left_folded");
}

/// The palettes shown: the Right Dock unfolded on its Palette panel, as
/// Tools › Palettes shows it (at the next frame).
fn show_palette(app: &mut Moonglow) {
    app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
}

/// The Left Dock `width` wide (its outer width, as its edge is dragged to:
/// the width chosen, `Settings::left_dock_width`).
fn left_dock_width(h: &mut Harness<'_, Moonglow>, width: f32) {
    h.state_mut().settings.left_dock_width = Some(width.round() as u32);
}

/// The Left Dock on its Resources panel, as the board Resources.png has it:
/// "nw_c" typed in its Name, `nw_chicken.utc` open read-only in the editor
/// area and its row the keys', the palettes folded away; the dock `width`
/// wide where given (else its default, 260).
fn shell_resources_window(
    root: &std::path::Path,
    size: egui::Vec2,
    width: Option<f32>,
) -> Harness<'static, Moonglow> {
    let mut h = shell_with_area(root, size);
    resources_chicken(&mut h, size, width);
    h
}

/// The Resources panel shown in `h` (a window `size` big), as
/// [`shell_resources_window`] has it: the palettes folded away, "nw_c"
/// typed, `nw_chicken.utc` the list's keys' row and open read-only; the
/// Left Dock `width` wide where given.
fn resources_chicken(h: &mut Harness<'_, Moonglow>, size: egui::Vec2, width: Option<f32>) {
    h.state_mut().actions.push(mg_ui::Action::FoldPalettes);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Resources));
    h.state_mut().browser.filter = "nw_c".into();
    if let Some(width) = width {
        left_dock_width(h, width);
    }
    h.run_steps(5);
    // (Its row brought into sight by the wheel, and clicked: the keys'.
    // Over the list, above the Outliner, which is under it while the area
    // is in front, M3 T13.)
    let list = egui::pos2(60.0, (size.y * 0.6).min(300.0));
    for _ in 0..200 {
        if h.query_by_label("nw_chicken.utc").is_some() {
            break;
        }
        h.hover_at(list);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -300.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    // (The list at rest: the wheel's scroll goes on a while after it.)
    h.run_steps(30);
    h.get_by_label("nw_chicken.utc").click();
    h.run_steps(3);
    let key = ResKey::parse("nw_chicken", ResType::UTC).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Resource(key)));
    h.run_steps(5);
}

/// The Resources panel at the main board's size and the dock's default
/// width (Resources.png): Type, Name and Overridden copies on top, the
/// count, the list's rows with their kinds' icons and layers; Export and
/// Refresh in the header.
#[test]
#[ignore]
fn shell_resources() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_resources_window(&root, egui::vec2(1600.0, 900.0), None);
    shoot(&mut h, &dir, "shell_resources");
}

/// The Resources panel at the Left Dock's least width (190): the rows'
/// names and layers cut with an ellipsis, nothing past the dock's edge;
/// and at 500, wide enough for every name and layer whole. Overridden
/// copies listed (the copies of `nw_chicken` under the game's own). Then
/// the Module tab at the least width.
#[test]
#[ignore]
fn shell_resources_least() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_resources_window(&root, egui::vec2(1600.0, 900.0), Some(190.0));
    shoot(&mut h, &dir, "shell_resources_least");
    left_dock_width(&mut h, 500.0);
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_resources_500");
    // (The Module tab at the least width: its tab bar's room beside it.)
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Module));
    left_dock_width(&mut h, 190.0);
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_module_least");
}

/// The Left Dock folded on its Resources panel, at the narrow board's
/// size: the strip's chevron and the two panels' icons (Module, Resources).
#[test]
#[ignore]
fn shell_resources_folded() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_resources_window(&root, egui::vec2(1280.0, 800.0), None);
    h.state_mut().settings.hide_tree = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_resources_folded");
}

/// The Left Dock 220 points wide, on its Resources tab and on its Module
/// tab, at the narrow board's size: its tabs in the same form (words or
/// icons) and the same place whichever panel is in front.
#[test]
#[ignore]
fn shell_tabs_220() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_resources_window(&root, egui::vec2(1280.0, 800.0), Some(220.0));
    shoot(&mut h, &dir, "shell_tabs_220_resources");
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Module));
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_tabs_220_module");
}

/// The Left Dock's fold button at the dock's default width, beside the
/// scroll bar of the browser's list (`shell_fold_edge_resources`) and of
/// the module tree with every group open (`shell_fold_edge_module`), at
/// the narrow board's size; and folded, the control that unfolds it
/// (`shell_fold_edge_folded`).
#[test]
#[ignore]
fn shell_fold_edge() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_resources_window(&root, egui::vec2(1280.0, 800.0), None);
    shoot(&mut h, &dir, "shell_fold_edge_resources");
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Module));
    h.run_steps(5);
    h.get_by_label("Left Dock").get_by_label("Expand All").click();
    h.run_steps(10);
    shoot(&mut h, &dir, "shell_fold_edge_module");
    // (Folded by its button at the tab bar's end: the strip and its
    // chevron, M3 T14's review.)
    h.get_by_label("Fold the Left Dock").click();
    frames_until(&mut h, "the strip", |h| h.query_by_label("Show the Left Dock").is_some());
    shoot(&mut h, &dir, "shell_fold_edge_folded");
}

/// The Module panel with every group of the tree open (Expand All), at the
/// main board's size: each group's icon and count, the Areas group
/// scrolling in its own well over the groups below it.
#[test]
#[ignore]
fn shell_tree_groups() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    // (The Left Dock's: the palette has an Expand All of its own.)
    h.get_by_label("Left Dock").get_by_label("Expand All").click();
    h.run_steps(10);
    shoot(&mut h, &dir, "shell_tree_groups");
}

/// The Module panel of Chapter1 (113 areas) at the narrow board's size,
/// the Areas group's well at each height it can be given, in both
/// themes: fitted (`shell_tree_well_fit`), with the pointer over the
/// handle along its foot (`_hovered`), dragged taller and shorter
/// (`_taller`, `_shorter`) and opened out (`_open`, the tree scrolled
/// down to the last areas, the handle under them, the groups below).
#[test]
#[ignore]
fn shell_tree_well_heights() {
    use mg_ui::AreasHeight;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_window(&root, egui::vec2(1280.0, 800.0));
    unfold_left_dock(&mut h);
    frames_until(&mut h, "the Left Dock open", |h| h.query_by_label("Module Tree Rows").is_some());
    h.run_steps(10);
    let away = egui::pos2(700.0, 700.0);
    let shots = [
        ("fit", AreasHeight::Fit, false),
        ("hovered", AreasHeight::Fit, true),
        ("taller", AreasHeight::Rows(24), false),
        ("shorter", AreasHeight::Rows(6), false),
        ("open", AreasHeight::Open, false),
    ];
    for (name, height, hover) in shots {
        h.state_mut().settings.areas_height = height;
        h.hover_at(away);
        h.run_steps(5);
        if height == AreasHeight::Open {
            // (The tree wheeled down to the last areas.)
            // (Over the tree, half way down the Left Dock.)
            h.hover_at(egui::pos2(130.0, 400.0));
            for _ in 0..14 {
                h.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -200.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                });
                h.run_steps(2);
            }
            h.hover_at(away);
            h.run_steps(10);
        }
        if hover {
            let at = h.get_by_label("Resize the Areas Group").rect().center();
            h.hover_at(at);
            // (Its tip shows after a while.)
            for _ in 0..30 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        for light in [false, true] {
            let theme = if light { "light" } else { "dark" };
            shoot_in(&mut h, &dir, &format!("shell_tree_well_{name}_{theme}"), light);
        }
    }
}

/// The module tree's rows at the narrow board's size (1280 by 800): the
/// Scripts group open with one of its scripts chosen, an area in the
/// Areas group's well under the pointer (each row's fill across the whole
/// row, the names where the board has them), and the well's rows with a
/// group open under it.
#[test]
#[ignore]
fn shell_tree_rows() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1280.0, 800.0));
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    frames_until(&mut h, "the Left Dock open", |h| {
        h.query_by_label("Fold the Left Dock").is_some()
            && h.query_by_label("Module Tree Rows").is_some()
    });
    let group = |h: &Harness<'_, Moonglow>, name: &str| {
        let prefix = format!("{name} (");
        let rows = h.get_by_label("Module Tree Rows");
        let found = rows.query_all_by(move |n| n.label().is_some_and(|l| l.starts_with(&prefix)));
        found.min_by(|a, b| a.rect().left().total_cmp(&b.rect().left())).unwrap().rect()
    };
    let scripts = group(&h, "Scripts");
    h.get_by_label("Module Tree Rows")
        .query_all_by(|n| n.label().is_some_and(|l| l.starts_with("Scripts (")))
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .click();
    h.run_steps(10);
    // (A script a few rows down the group, chosen.)
    let below = scripts.bottom() + 2.0 * mg_uikit::metrics::ROW_HEIGHT;
    let rows = h.get_by_label("Module Tree Rows");
    let mut under: Vec<_> = rows
        .query_all_by(|n| n.label().is_some())
        .filter(|n| n.rect().top() >= below - 0.5 && n.rect().left() > scripts.left())
        .collect();
    under.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    under[0].click();
    h.run_steps(10);
    // (The well's first row under the pointer.)
    let areas = group(&h, "Areas");
    h.hover_at(egui::pos2(areas.left() + 80.0, areas.bottom() + 11.0));
    h.run_steps(4);
    shoot(&mut h, &dir, "shell_tree_rows");
}

/// The Left Dock widened by 300 points, then narrowed to its least width,
/// and the tree wheeled sideways over the Scripts group's row: with no
/// row wider than the dock, it does not scroll sideways (and has no bar
/// across its foot).
#[test]
#[ignore]
fn shell_tree_narrowed() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1280.0, 800.0));
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    frames_until(&mut h, "the Left Dock open", |h| {
        h.query_by_label("Fold the Left Dock").is_some()
            && h.query_by_label("Module Tree Rows").is_some()
    });
    let edge = |h: &Harness<'_, Moonglow>| h.state().left_dock_rect().unwrap().right() + 0.5;
    let drag = |h: &mut Harness<'_, Moonglow>, from: egui::Pos2, to: egui::Pos2| {
        h.hover_at(from);
        h.run_steps(2);
        h.drag_at(from);
        h.run_steps(1);
        for step in 1..=8 {
            h.hover_at(from + (to - from) * (step as f32 / 8.0));
            h.run_steps(1);
        }
        h.drop_at(to);
        h.run_steps(5);
    };
    // (Above the fold button, half way down the dock.)
    let y = 250.0;
    let w = edge(&h);
    drag(&mut h, egui::pos2(w, y), egui::pos2(w + 300.0, y));
    let w = edge(&h);
    drag(&mut h, egui::pos2(w, y), egui::pos2(w - 600.0, y));
    let rows = h.get_by_label("Module Tree Rows");
    let scripts = rows
        .query_all_by(|n| n.label().is_some_and(|l| l.starts_with("Scripts (")))
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .rect();
    h.hover_at(scripts.center());
    for _ in 0..8 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(-100.0, 0.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    h.run_steps(10);
    shoot(&mut h, &dir, "shell_tree_narrowed");
}

/// The Module panel with a word typed in its Filter ("m1q1"): the areas,
/// conversations and scripts it finds, the placed objects of the areas
/// opened out, and the Filter's clear button.
#[test]
#[ignore]
fn shell_tree_filter() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    h.get_by_label("Filter Module Tree").click();
    h.run_steps(2);
    h.get_by_label("Filter Module Tree").type_text("m1q1");
    for _ in 0..20 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    shoot(&mut h, &dir, "shell_tree_filter");
}

/// The Right Dock `width` wide (the width chosen,
/// `Settings::right_dock_width`), from the next frame.
fn right_dock_width(h: &mut Harness<'_, Moonglow>, width: f32) {
    h.state_mut().settings.right_dock_width = Some(width.round() as u32);
}

/// The Right Dock at its least width (280) on the tiles palette (the area
/// open), then on the standard placeables, every category open (the
/// list's toolbar and its rows inside the dock: the palettes' pane dragged
/// to about 135 px spilled the toolbar under its fold button), then in
/// the Gallery at the default 320 and wider (440, where three pictures go
/// a row); and folded to its strip, at the narrow board's size.
#[test]
#[ignore]
fn shell_right_dock() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    right_dock_width(&mut h, 280.0);
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_right_least_tiles");
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, mg_module::palette::BlueprintKind::Placeable, false);
    }
    h.run_steps(5);
    // (The palette's Expand All, not the Module panel's.)
    let dock = h.state().right_dock_rect().expect("the Right Dock");
    let expand = h.get_all_by_label("Expand All").find(|n| dock.contains(n.rect().center()));
    expand.expect("the palette's Expand All").click();
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_right_least_placeables");
    h.state_mut().settings.palette_gallery = true;
    h.state_mut().background_jobs = true;
    right_dock_width(&mut h, 320.0);
    for _ in 0..60 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    shoot(&mut h, &dir, "shell_right_gallery");
    right_dock_width(&mut h, 440.0);
    for _ in 0..30 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    shoot(&mut h, &dir, "shell_right_gallery_440");
    h.state_mut().settings.palette_gallery = false;
    h.set_size(egui::vec2(1280.0, 800.0));
    h.state_mut().settings.hide_palettes = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_right_folded");
}

/// The Right Dock in windows too narrow for its least width beside the
/// Left Dock (both unfolded): 420 (the least window, the dock 190 wide),
/// 460 and 500, on the standard placeables, every category open, and on
/// the tiles at 420 (`shell_right_narrow_420.png` and the others).
#[test]
#[ignore]
fn shell_right_dock_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 760.0));
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, mg_module::palette::BlueprintKind::Placeable, false);
    }
    h.run_steps(5);
    let dock = h.state().right_dock_rect().expect("the Right Dock");
    let expand = h.get_all_by_label("Expand All").find(|n| dock.contains(n.rect().center()));
    expand.expect("the palette's Expand All").click();
    h.run_steps(5);
    for width in [420.0, 460.0, 500.0] {
        h.set_size(egui::vec2(width, 760.0));
        h.run_steps(5);
        shoot(&mut h, &dir, &format!("shell_right_narrow_{width}"));
    }
    h.state_mut().palette.tiles = true;
    h.set_size(egui::vec2(420.0, 760.0));
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_right_narrow_tiles_420");
}

/// The Right Dock with no game data read: Tools › Palettes shows it, its
/// Palette panel saying so, beside a module opened without the game.
#[test]
#[ignore]
fn shell_right_dock_no_game() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = mg_testkit::scratch_dir("screens-right-dock-no-game");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let path = scratch.join("no_game.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    settle(&mut h);
    shoot(&mut h, &dir, "shell_right_no_game");
}

/// The Right Dock's Preview tab in front (M3 T6), the Palette's beside
/// it: a creature chosen in the palette at the dock's default 320 and
/// least 280 (`shell_preview_320`, `_280`) and in the least window, 420
/// wide, where the dock is 190 (`_420`); an item and a placeable at 320
/// (`_item`, `_placeable`); folded, its strip with both panels' buttons
/// (`_folded`); Module Properties in front, no Right Dock (`_no_dock`); and
/// Tools › Preview beside it (`_asked`).
#[test]
#[ignore]
fn shell_preview() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, mg_module::palette::BlueprintKind::Placeable, false);
        p.selected = ResKey::parse("nw_bandit001", ResType::UTC);
    }
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    // (The model's textures read, its view drawn.)
    let wait = |h: &mut Harness<'_, Moonglow>| {
        for _ in 0..20 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    wait(&mut h);
    let body = h.state().preview_panel_rect().expect("the Preview in front");
    eprintln!("the Preview's body at 320 in 1600 by 900: {body:?}");
    shoot(&mut h, &dir, "shell_preview_320");
    for (name, key) in
        [("item", ("nw_wswls001", ResType::UTI)), ("placeable", ("plc_chest1", ResType::UTP))]
    {
        h.state_mut().palette.selected = ResKey::parse(key.0, key.1);
        wait(&mut h);
        shoot(&mut h, &dir, &format!("shell_preview_{name}"));
    }
    h.state_mut().palette.selected = ResKey::parse("nw_bandit001", ResType::UTC);
    right_dock_width(&mut h, 280.0);
    wait(&mut h);
    shoot(&mut h, &dir, "shell_preview_280");
    h.set_size(egui::vec2(420.0, 760.0));
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_preview_420");
    right_dock_width(&mut h, 320.0);
    h.set_size(egui::vec2(1280.0, 800.0));
    h.state_mut().settings.hide_palettes = true;
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_preview_folded");
    h.state_mut().settings.hide_palettes = false;
    // (Module Properties docked as a tab in front of the area's.)
    let props = mg_ui::Tab::ModuleProperties;
    if let Some(at) = h.state().dock.find_tab(&props) {
        h.state_mut().dock.remove_tab(at);
    }
    h.state_mut().settings.window_places = vec![("module-properties".into(), "middle".into())];
    h.state_mut().actions.push(mg_ui::Action::OpenTab(props));
    h.run_steps(5);
    assert!(h.state().right_dock_rect().is_none(), "no Right Dock beside Module Properties");
    shoot(&mut h, &dir, "shell_preview_no_dock");
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    h.run_steps(5);
    assert!(h.state().preview_panel_rect().is_some(), "asked for, the Preview in front");
    shoot(&mut h, &dir, "shell_preview_asked");
}

/// The frame at 760 by 600 with a module and its area open: the Top Bar's
/// build actions icons alone, nothing overlapping.
#[test]
#[ignore]
fn shell_760() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(760.0, 600.0));
    shoot(&mut h, &dir, "shell_760");
}

/// The Status Bar with a long module name, modified, at 420, 600 and
/// 1000 px: the name cut short with an ellipsis before "(modified)",
/// clear of the Log switch and inside the window
/// (`shell_long_name_420.png` and the others); and at 420 with the note of
/// a look under way beside it, both cut short
/// (`shell_long_name_note_420.png`).
#[test]
#[ignore]
fn shell_long_name() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = mg_testkit::scratch_dir("screens-shell-long-name");
    let long = scratch.join("a_module_with_a_rather_long_file_name_for_the_status_bar_check.nwm");
    std::fs::copy(root.join("data/nwm/Chapter1.nwm"), &long).unwrap();
    let note = "Reading files changed outside Moonglow…";
    let cases = [(420.0, false), (600.0, false), (1000.0, false), (420.0, true)];
    for (width, with_note) in cases {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.settings.no_last_area = true;
        app.open_module(&long);
        app.show_looking_note(with_note.then_some(note));
        let key = ResKey::parse("mg_long_name", ResType::NSS).unwrap();
        let edit = mg_edit::Edit::SetResource { key, data: Some(b"void main() { }\n".to_vec()) };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Add", vec![edit])));
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 600.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        themed(&mut h);
        settle(&mut h);
        let note = if with_note { "_note" } else { "" };
        shoot(&mut h, &dir, &format!("shell_long_name{note}_{width}"));
    }
}

/// A job held on its thread for a picture (`start_job_for_tests`): it
/// says it is `done` of `total` (unknown where `total` is 0), and ends
/// when the sender returned is dropped or sent to.
fn held_job(
    h: &mut Harness<'_, Moonglow>,
    title: &str,
    done: usize,
    total: usize,
) -> std::sync::mpsc::Sender<()> {
    let (tell, told) = std::sync::mpsc::channel::<()>();
    h.state_mut().start_job_for_tests(title, move |p| {
        p.step(done, total);
        _ = told.recv();
    });
    // (Until the Status Bar shows it: the job's thread says how far.)
    let started = std::time::Instant::now();
    let wanted = if total > 0 { format!("{title}, {done} of {total}") } else { title.to_string() };
    let shown = |h: &Harness<'_, Moonglow>| {
        h.query_all_by(|n| n.role() == egui::accesskit::Role::ProgressIndicator)
            .any(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with(&wanted)))
    };
    while !shown(h) {
        assert!(started.elapsed().as_secs() < 30, "the job never showed");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    tell
}

/// The Status Bar completed (M3's T7), against the board's bottom row
/// (Main.png, Main-status.png): the area open with the log closed, its
/// last line beside the Log switch (`shell_status_last_line`), a warning
/// as the last line (`shell_status_warning`), a job running with its
/// progress (`shell_status_job`) and one whose progress is not known
/// (`shell_status_job_unknown`), its window over the window as it is
/// while a job runs.
#[test]
#[ignore]
fn shell_status() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().settings.hide_log = true;
    h.state_mut().log.info("Opened map_m1q1a, 192 objects");
    shoot(&mut h, &dir, "shell_status_last_line");
    h.state_mut().log.warn("m1q1a_guard.nss: 2 warnings (see the log)");
    shoot(&mut h, &dir, "shell_status_warning");
    let tell = held_job(&mut h, "Compile All Scripts", 40, 312);
    shoot(&mut h, &dir, "shell_status_job");
    tell.send(()).unwrap();
    while h.state().busy() {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    let tell = held_job(&mut h, "Build Module", 0, 0);
    shoot(&mut h, &dir, "shell_status_job_unknown");
    tell.send(()).unwrap();
    while h.state().busy() {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
}

/// The Status Bar at 420 and 640 points with long texts: a long module
/// name (modified), a long last line, a job running and a long game
/// folder (`shell_status_420.png`, `shell_status_640.png`): the folder
/// goes first, then the hints, then the last line, the counts, the job's
/// name is cut short, the module's name last (`shell::status_bar`).
#[cfg(unix)]
#[test]
#[ignore]
fn shell_status_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = mg_testkit::scratch_dir("screens-shell-status-narrow");
    let long = scratch.join("a_module_with_a_rather_long_file_name_for_the_status_bar_check.nwm");
    std::fs::copy(root.join("data/nwm/Chapter1.nwm"), &long).unwrap();
    // (The game read through a folder of a long name.)
    let game = scratch.join("Neverwinter Nights Enhanced Edition on the second drive");
    std::os::unix::fs::symlink(&root, &game).unwrap();
    for width in [420.0, 640.0, 1000.0] {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&game, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.settings.no_last_area = true;
        app.settings.hide_log = true;
        app.open_module(&long);
        let key = ResKey::parse("mg_long_name", ResType::NSS).unwrap();
        let edit = mg_edit::Edit::SetResource { key, data: Some(b"void main() { }\n".to_vec()) };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Add", vec![edit])));
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 600.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        themed(&mut h);
        settle(&mut h);
        h.state_mut().log.info(
            "Compiled 312 scripts of the module and its haks, with 4 warnings about functions \
             declared one way and defined another",
        );
        let tell = held_job(&mut h, "Compile All Scripts", 40, 312);
        shoot(&mut h, &dir, &format!("shell_status_{width}"));
        tell.send(()).unwrap();
        while h.state().busy() {
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.step();
        }
    }
}

/// The Bottom Dock open beside the area with both side docks, in windows
/// 420, 560 and 640 points wide (`shell_bottom_dock_420.png` and the
/// others): its tab its icon alone, its tools giving way from the end,
/// the bar empty where the dock is narrower than the tab's icon; the
/// tab and the tools never over each other.
#[test]
#[ignore]
fn shell_bottom_dock_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    for width in [420.0, 560.0, 640.0] {
        let mut h = shell_with_area(&root, egui::vec2(width, 760.0));
        h.state_mut().settings.hide_log = false;
        shoot(&mut h, &dir, &format!("shell_bottom_dock_{width}"));
    }
}

/// The Log with Compile All's line and its details under a fold, closed
/// and open (`log_details_closed.png`, `log_details_open.png`).
#[test]
#[ignore]
fn log_details_fold() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1000.0, 760.0));
    h.state_mut().settings.hide_log = false;
    h.state_mut().log.info("Opened map_m1q1a, 192 objects");
    h.state_mut().log.error("cg_bad.nss(1): UNDEFINED IDENTIFIER (Nope)");
    h.state_mut().log.info_with(
        "Compiled 4 scripts: 1 failed, 1 changed; 1823 as they were when last compiled, left alone",
        [
            "cg_cond: its compiled script wasn't Moonglow's (another tool made it); compiled again, the bytes differ",
            "cg_bad: it or something it includes changed; failed: cg_bad.nss(1): UNDEFINED IDENTIFIER (Nope)",
            "cg_new: it had no compiled script; compiled, a new compiled script",
            "cg_same: Moonglow hadn't compiled it before; compiled again, the same bytes",
        ]
        .map(String::from)
        .to_vec(),
    );
    h.state_mut().log.info("Saved the module");
    shoot(&mut h, &dir, "log_details_closed");
    h.query_all_by_label("Details").last().expect("Details").click();
    shoot(&mut h, &dir, "log_details_open");
}

/// A new installation's first window (no settings file:
/// `Settings::new_installation`): the Welcome page, the Bottom Dock
/// closed and the log's last line beside the Log switch.
#[test]
#[ignore]
fn shell_new_installation() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.hide_log = mg_ui::Settings::new_installation().hide_log;
    app.settings.recent = Vec::new();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_new_installation");
}

#[test]
#[ignore]
fn shell_welcome() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.recent = Vec::new();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(5);
    shoot(&mut h, &dir, "shell_welcome");
}

/// Wizards where they open (M3's T11, against the Welcome and Wizard
/// boards): the New Module wizard over the Welcome page, the subtitle in
/// sight (`shell_welcome_wizard`; the Area Wizard needs a module open,
/// and with one the Welcome page is gone); the Area Wizard over the area
/// with both docks open (`shell_area_wizard`); and the same in the least
/// window, 420 points wide, where the editor area is narrower than the
/// wizard (`shell_area_wizard_least`); each also on its Size and Finish pages
/// (`..._2`, `..._3`).
#[test]
#[ignore]
fn shell_wizards() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.settings.recent = Vec::new();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.state_mut().actions.push(mg_ui::Action::NewModuleDialog);
    frames_until(&mut h, "the wizard", |h| h.query_by_label("New Module").is_some());
    h.run_steps(3);
    shoot(&mut h, &dir, "shell_welcome_wizard");
    for (size, name) in [
        (egui::vec2(1600.0, 900.0), "shell_area_wizard"),
        (egui::vec2(420.0, 700.0), "shell_area_wizard_least"),
    ] {
        let mut h = shell_with_area(&root, size);
        h.state_mut().actions.push(mg_ui::Action::AreaWizard);
        frames_until(&mut h, "the wizard", |h| h.query_by_label("Area Wizard").is_some());
        h.run_steps(3);
        shoot(&mut h, &dir, name);
        // The wizard's other pages: Size, then Finish.
        for page in [1, 2] {
            if let Some(mg_ui::Wizard::NewArea(w)) = &mut h.state_mut().wizard {
                w.page = page;
            }
            h.run_steps(3);
            shoot(&mut h, &dir, &format!("{name}_{}", page + 1));
        }
    }
}

// The editors' pictures (M4's U0, `docs/ui-redesign-proposal.md`): one
// case a board of the mock that M4 builds (`target/ui-mock/shots/`), at
// the board's size, As Tabs (but the Floating board), on Chapter1 and the
// boards' resources, re-rendered by each task of M4 before and after its
// change. Run them by their prefix, in both themes:
// `cargo test -p mg-ui --test screens -- --ignored board_ --test-threads=1`
// (`target/test-output/screens/board/`, `screens-light/board/`). Where
// today's app cannot show a board's state, a case shows the nearest it has
// and says so. (`shell_main` stays as M3 left it, editors floating:
// `board_main` is the Main board As Tabs.)

/// The editors' pictures' folder.
fn board_dir() -> std::path::PathBuf {
    let dir = mg_testkit::output_dir("screens").join("board");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Index in `map_m1q1a`'s Placeable List of the Plague Victim Pyre (the
/// Main board's selection), else of its first placeable.
fn pyre_index(h: &mut Harness<'_, Moonglow>) -> usize {
    let git = ResKey::parse("map_m1q1a", ResType::GIT).unwrap();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let list = ws.doc(&git).unwrap().root.list("Placeable List").unwrap_or(&[]).to_vec();
    let tag = |s: &mg_gff::Struct| {
        String::from_utf8_lossy(s.string("Tag").unwrap_or_default()).to_string()
    };
    list.iter().position(|s| tag(s).to_lowercase().contains("pyre")).unwrap_or(0)
}

/// The area `map_m1q1a` changed (its tab's modified dot), as the boards
/// draw it: its Tag set.
fn area_changed(h: &mut Harness<'_, Moonglow>) {
    let are = ResKey::parse("map_m1q1a", ResType::ARE).unwrap();
    let edit = mg_edit::Edit::SetField {
        key: are,
        path: mg_edit::GffPath::root(),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String("MAP_M1Q1A_X".into())),
    };
    h.state_mut().ws.as_mut().unwrap().apply(mg_edit::Command::new("Tag", vec![edit])).unwrap();
}

/// `tab` opened (or brought to the front) and the active editor, a few
/// frames on.
fn board_front(h: &mut Harness<'_, Moonglow>, tab: &mg_ui::Tab) {
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    frames_until(h, "the tab in front", |h| h.state().active_editor() == Some(tab));
    h.run_steps(5);
}

/// The boards' window at `size`, As Tabs (Options › General › Open
/// editors): Chapter1 with the boards' tabs in one group, Module
/// Properties, the area `map_m1q1a` (changed), Faribeth's blueprint and
/// the script `m1q3_formosa_9`, the area in front with the Plague Victim
/// Pyre selected ([`board_area_state`]); the module tree and the palettes
/// shown, the log closed.
fn board_window(root: &std::path::Path, size: egui::Vec2) -> Harness<'static, Moonglow> {
    let mut h = shell_with_area(root, size);
    h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
    for tab in [board_utc_tab(), board_script_tab()] {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        frames_until(&mut h, "the tab drawn", |h| h.state().tab_rect(&tab).is_some());
    }
    area_changed(&mut h);
    board_front(&mut h, &board_area_tab());
    board_area_state(&mut h);
    h
}

/// The boards' area as they draw it: the Plague Victim Pyre selected, seen
/// from the boards' camera, the Right Dock on Placeables, the log closed.
fn board_area_state(h: &mut Harness<'_, Moonglow>) {
    let pyre = pyre_index(h);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    {
        let app = h.state_mut();
        // (The boards' Right Dock on Placeables, the log closed.)
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.settings.hide_log = true;
        let view = app.area_views.get_mut(&area).unwrap();
        let object = (mg_area::ObjectKind::Placeable, pyre);
        view.selection = vec![object];
        // (The boards' camera: looking north over the pyre at the tower.)
        let at = view.model.as_ref().unwrap().object(object.0, object.1).unwrap().position;
        if let Some(o) = &mut view.orbit {
            o.target = at + glam::Vec3::new(BOARD_CAMERA[0], BOARD_CAMERA[1], 0.0);
            o.yaw = BOARD_CAMERA[2].to_radians();
            o.pitch = BOARD_CAMERA[3].to_radians();
            o.distance = BOARD_CAMERA[4];
        }
    }
    pictures_shown(h);
}

/// The boards' camera, from the pyre: the target's offset east and north
/// (m), the yaw and pitch (degrees) and the distance (m).
const BOARD_CAMERA: [f32; 5] = [16.0, 4.0, -90.0, 45.0, 55.0];

/// The boards' area's tab.
fn board_area_tab() -> mg_ui::Tab {
    mg_ui::Tab::Area(mg_core::ResRef::from_str("map_m1q1a").unwrap())
}

/// The boards' creature's tab (Faribeth).
fn board_utc_tab() -> mg_ui::Tab {
    mg_ui::Tab::Blueprint(ResKey::parse("m1q1faribeth", ResType::UTC).unwrap())
}

/// The boards' script's tab.
fn board_script_tab() -> mg_ui::Tab {
    mg_ui::Tab::Script(ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap())
}

/// Frames while pictures are made (a picker's, a gallery's, a preview's):
/// until a run ends, then a second's frames more.
fn pictures_made(h: &mut Harness<'_, Moonglow>) {
    for _ in 0..200 {
        if h.try_run().is_ok() {
            break;
        }
    }
    h.run_steps(60);
}

/// The pointer off the window's contents (in the harness's margin), so
/// that nothing in a picture is lit by it.
fn rest_pointer(h: &mut Harness<'_, Moonglow>) {
    h.hover_at(egui::pos2(2.0, 2.0));
    h.run_steps(3);
}

/// The palette's Gallery on Placeables with its categories `open` opened
/// out (by their headings), its pictures made.
fn palette_gallery(h: &mut Harness<'_, Moonglow>, open: &[&str]) {
    palette_gallery_of(h, mg_module::palette::BlueprintKind::Placeable, open);
}

/// [`palette_gallery`] on the palette of `kind`.
fn palette_gallery_of(
    h: &mut Harness<'_, Moonglow>,
    kind: mg_module::palette::BlueprintKind,
    open: &[&str],
) {
    {
        let app = h.state_mut();
        app.settings.palette_gallery = true;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.palette.kind = kind;
    }
    h.run_steps(5);
    // (The palette's headings, in the Right Dock: not the module tree's.)
    let palette = h.ctx.content_rect().width() * 0.6;
    let dock = h.state().right_dock_rect();
    let in_dock = |r: egui::Rect| dock.map_or(r.left() > palette, |d| d.contains(r.center()));
    for heading in open {
        let found = h.query_all_by_label_contains(heading).find(|n| in_dock(n.rect()));
        if let Some(n) = found {
            n.click();
        }
        h.run_steps(3);
    }
    for _ in 0..600 {
        h.run_steps(1);
        if h.state().thumbnails.waiting() == 0 {
            break;
        }
    }
    h.run_steps(5);
}

/// Area editor in docked tabs: header row, tool shelf and compass, Right
/// Dock with Palette and Properties, and minimap at top right.
#[test]
#[ignore]
fn board_main() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    shoot(&mut h, &board_dir(), "board_main");
}

/// `board_main` with Edit Areas Together open (M4's U29): the Right Dock's
/// section with three of the chapter's areas ticked by its keys, then its
/// Visual page; the rest as the Main board.
#[test]
#[ignore]
fn board_main_areas_together() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    top_menu(&h, "Edit").click();
    h.run_steps(3);
    h.get_by_label("Edit Areas Together…").click();
    h.run_steps(5);
    for _ in 0..3 {
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        h.key_press(egui::Key::Space);
        h.run_steps(2);
    }
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_main_areas_together");
    let dock = h.state().right_dock_rect().expect("the Right Dock shown");
    (h.get_all_by_label("Visual").find(|n| dock.contains_rect(n.rect())))
        .expect("Visual on the section's rail")
        .click();
    h.run_steps(5);
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_main_areas_together_visual");
    // (M5's W2, ruling 66: an edit made on the page, then Cancel All where
    // there is one.)
    h.get_by_label("Always Dark").scroll_to_me();
    h.run_steps(3);
    h.get_by_label("Always Dark").click();
    h.run_steps(5);
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_main_areas_together_edited");
    if let Some(cancel) = h.query_by_label("Cancel All") {
        cancel.click();
        h.run_steps(5);
        rest_pointer(&mut h);
        shoot(&mut h, &board_dir(), "board_main_areas_together_cancelled");
    }
}

/// `board_main` with Custom Light open (M4's U29): the area view's menu's
/// Add Light Here › Custom Light… on the ground at the view's center, the
/// Right Dock's section beside it; the rest as the Main board. Then
/// `board_main_custom_light_flicker`: its Flicker a torch's, the note that
/// says it is placed dynamic under the settings.
#[test]
#[ignore]
fn board_main_custom_light() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().settings.generated_lights = true;
    h.run_steps(3);
    // (The ground near the pyre: the first of a few places whose menu is the
    // ground's, not an object's.)
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    let index = pyre_index(&mut h);
    let pyre = {
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        model.object(mg_area::ObjectKind::Placeable, index).unwrap().position
    };
    let mut found = false;
    for (x, y) in [(6.0, -6.0), (10.0, 0.0), (-8.0, 4.0), (4.0, 10.0), (12.0, 8.0)] {
        let Some(at) = h.state().area_views[&area].screen_pos(pyre + glam::Vec3::new(x, y, 0.0))
        else {
            continue;
        };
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
        if h.query_by_label_contains("Add Light Here").is_some() {
            found = true;
            break;
        }
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
    }
    assert!(found, "no place near the pyre whose menu has Add Light Here");
    h.get_by_label_contains("Add Light Here").hover();
    h.run_steps(3);
    // (The submenu open: each light's dot inside the menu's margin, as the
    // other menus' icons are.)
    shoot(&mut h, &board_dir(), "board_main_add_light_menu");
    h.get_by_label("Custom Light…").click();
    h.run_steps(5);
    assert_eq!(h.state().right_dock_shows(), Some(mg_ui::Panel::LightMaker));
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_main_custom_light");
    h.state_mut().light_draft.as_mut().unwrap().spec.flicker = mg_module::lights::Flicker::Torch;
    h.run_steps(5);
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_main_custom_light_flicker");
}

/// `board_main` with the palette's Lights chosen: each light's row a dot
/// of its color inside the row's padding, then its name (as the area
/// menu's Add Light Here draws them), White chosen.
#[test]
#[ignore]
fn board_main_palette_lights() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    h.run_steps(3);
    h.get_by_label("Palette types").get_by_label("Lights").click();
    h.run_steps(3);
    h.get_by_label("White").click();
    h.run_steps(3);
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_main_palette_lights");
}

/// `board_main` with Problems open (M4's U28): Build Module's findings of
/// the chapter's scripts in the Bottom Dock, an error first and one chosen,
/// the Status Bar counting them; the rest as the Main board.
#[test]
#[ignore]
fn board_main_problems() {
    use mg_module::doctor::Severity;
    use mg_ui::problems::{Go, Problem, Source};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let nss = |n: &str| ResKey::parse(n, ResType::NSS).unwrap();
    let p = |severity, n: &str, message: &str| {
        Problem::new(severity, format!("{n}.nss"), message.into(), Some(Go::Resource(nss(n))))
    };
    let found = vec![
        p(Severity::Error, "m1q3_formosa_9", "line 12: undefined identifier (GetFormosaState)"),
        p(Severity::Warning, "m1q1faribeth_d", "line 40: variable nTalked declared but not used"),
        p(Severity::Warning, "m1q3_end", "line 7: function GetQuestStep is never called"),
    ];
    let now = h.state().ws.as_ref().map(|ws| ws.revision());
    h.state_mut().problems.replace(Source::Build, found, now);
    h.state_mut().problems.select(Some((Source::Build, 0)));
    h.state_mut().settings.hide_log = false;
    h.state_mut().settings.bottom_dock_height = Some(200);
    // (The area's view asks for frames as it draws: steps, not a run.)
    h.run_steps(3);
    if h.state().bottom_dock_shows() != Some(mg_ui::Panel::Problems) {
        h.get_by_label("Status Bar").get_by_label("Problems").click();
    }
    h.run_steps(5);
    shoot(&mut h, &board_dir(), "board_main_problems");
}

/// `board_main` with Verify Module's findings in Problems (5.2's W4): a
/// finding's menu by a right click (Copy, Copy All), then its heading's
/// Problems Actions menu (Copy All, Save As…, Remove from Problems).
#[test]
#[ignore]
fn problems_copy_menus() {
    use mg_module::doctor::Severity;
    use mg_ui::problems::{Go, Problem, Source};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let utp = |n: &str| ResKey::parse(n, ResType::UTP).unwrap();
    let p = |severity, n: &str, message: &str| {
        Problem::new(severity, format!("{n}.utp"), message.into(), Some(Go::Resource(utp(n))))
    };
    let found = vec![
        p(
            Severity::Error,
            "chest_01",
            "Model › chest_01.utp › Appearance: names a model (plc_x99) that is in none of the \
             module's haks nor the game, so the game draws nothing where it stands, and its \
             walkmesh is missing too",
        ),
        p(Severity::Warning, "barrel_02", "Script › barrel_02.utp › OnUsed: mg_gone is missing"),
    ];
    let now = h.state().ws.as_ref().map(|ws| ws.revision());
    h.state_mut().problems.replace(Source::Verify, found.clone(), now);
    h.state_mut().settings.hide_log = false;
    h.state_mut().settings.bottom_dock_height = Some(200);
    h.run_steps(3);
    if h.state().bottom_dock_shows() != Some(mg_ui::Panel::Problems) {
        h.get_by_label("Status Bar").get_by_label("Problems").click();
    }
    h.run_steps(5);
    let row = h.get_by_label(&mg_ui::problems::row_name(&found[0])).rect();
    let at = egui::pos2(row.left() + 420.0, row.center().y);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(5);
    assert!(h.query_by_label(mg_ui::row_copy::COPY_ALL).is_some(), "the row's menu open");
    shoot(&mut h, &board_dir(), "problems_row_menu");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.get_by_label(mg_ui::problems::MORE).click();
    h.run_steps(5);
    assert!(h.query_by_label(mg_ui::problems::SAVE_AS).is_some(), "the heading's menu open");
    shoot(&mut h, &board_dir(), "problems_heading_menu");
}

/// `board_main` with Problems filtered (a builder's ask, BR57): Verify's
/// and Build's findings, the filter's box holding "missing" and Warnings
/// toggled off, the bar saying how many are shown of how many; at 1600 by
/// 900, and in a window 480 wide, where the toggles fold to their icons.
#[test]
#[ignore]
fn problems_filter() {
    use mg_module::doctor::Severity;
    use mg_ui::problems::{Go, Problem, Source};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    for (size, name) in [
        (egui::vec2(1600.0, 900.0), "problems_filter"),
        (egui::vec2(480.0, 760.0), "problems_filter_narrow"),
    ] {
        let mut h = board_window(&root, size);
        let utp = |n: &str| ResKey::parse(n, ResType::UTP).unwrap();
        let p = |severity, n: &str, message: &str, check: &str| {
            let go = Some(Go::Resource(utp(n)));
            let mut p = Problem::new(severity, format!("{n}.utp"), message.into(), go);
            p.check = check.into();
            p
        };
        let verify = vec![
            p(
                Severity::Error,
                "chest_01",
                "Model › chest_01.utp › Appearance: plc_x99 is missing",
                "set-model",
            ),
            p(
                Severity::Error,
                "barrel_02",
                "Script › barrel_02.utp › OnUsed: mg_gone is missing",
                "script",
            ),
            p(
                Severity::Warning,
                "door_03",
                "Portrait › door_03.utd: po_gone is missing",
                "portrait",
            ),
            p(
                Severity::Warning,
                "crate_04",
                "Tag › crate_04.utp: the tag is longer than 32",
                "tag",
            ),
        ];
        let build = vec![p(Severity::Error, "sign_05", "Unused (source and compiled)", "")];
        let now = h.state().ws.as_ref().map(|ws| ws.revision());
        h.state_mut().problems.replace(Source::Verify, verify, now);
        h.state_mut().problems.replace(Source::Build, build, now);
        h.state_mut().problems.filter.text = "missing".into();
        h.state_mut().problems.filter.hide_warnings = true;
        h.state_mut().settings.hide_log = false;
        h.state_mut().settings.bottom_dock_height = Some(220);
        h.run_steps(3);
        if h.state().bottom_dock_shows() != Some(mg_ui::Panel::Problems) {
            h.get_by_label("Status Bar").get_by_label("Problems").click();
        }
        h.run_steps(5);
        assert!(h.query_by_label("2 of 5 shown").is_some(), "the count");
        shoot(&mut h, &board_dir(), name);
    }
}

/// The area editor at 1280 by 800, in front of Module Properties, a
/// creature and a script: its header's toolbar narrowed to its boxes and
/// icons (the rest under `…`), the four tools in the strip at its left,
/// the Left Dock folded to its icon rail, and the Right Dock showing the
/// Palette (Placeables, Standard) with Properties and Preview behind it.
#[test]
#[ignore]
fn board_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1280.0, 800.0));
    shoot(&mut h, &board_dir(), "board_narrow");
}

/// Area editor alongside a split script editor at 3440 by 1440, focus back
/// on the area: area group sized like the wide layout with header popovers
/// unfolded into the header row.
#[test]
#[ignore]
fn board_wide() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(3440.0, 1440.0));
    board_front(&mut h, &board_script_tab());
    h.state_mut().actions.push(mg_ui::Action::SplitEditor);
    frames_until(&mut h, "two editor groups", |h| {
        h.state().dock.iter_leaves().filter(|(p, _)| p.surface.is_main()).count() == 2
    });
    // (The two groups as WideArea draws them: the area's 1729 points of
    // the 2370 the two take, the script's the rest; Split Editor halves
    // them.)
    for node in h.state_mut().dock.main_surface_mut().iter_mut() {
        if let egui_dock::Node::Horizontal(split) = node {
            split.fraction = 1729.0 / 2370.0;
        }
    }
    h.run_steps(4);
    board_front(&mut h, &board_area_tab());
    shoot(&mut h, &board_dir(), "board_wide");
}

/// `board_main` with the area header's Overlays open (M5's W2, ruling 11:
/// its rows without icons, as the Main board draws them).
#[test]
#[ignore]
fn board_main_overlays() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    h.get_by_label("Area header").get_by_label("Overlays").click();
    h.run_steps(4);
    shoot(&mut h, &board_dir(), "board_main_overlays");
}

/// The pyre's Properties at 3440 by 1440 with the Right Dock at its least
/// width, and at 1600 by 900 (M5's W2, ruling 12: every page on one scroll
/// in the wide layout alone, one page at a time narrower).
#[test]
#[ignore]
fn board_wide_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    {
        let mut h = board_window(&root, egui::vec2(3440.0, 1440.0));
        let least = mg_ui::RIGHT_DOCK_LEAST.round() as u32;
        h.state_mut().settings.right_dock_width = Some(least);
        h.state_mut().settings.right_dock_width_wide = Some(least);
        h.run_steps(6);
        shoot(&mut h, &board_dir(), "board_wide_least_dock");
    }
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    shoot(&mut h, &board_dir(), "board_wide_1600");
}

/// Floating.png: As Floating Windows (the board's mode, the default), the
/// script floating over the area where the board has it, the pyre
/// selected, `ActionMoveToObject` chosen in its Reference (M4's U12: its
/// header, and Reference over Help at its right); its Compiler,
/// Bookmarks and Search Results the window's bottom pane's tabs (M4's
/// U13). The board's second script tab in the window (`m1q3_formosa_d`)
/// is left out, a second script opening a window of its own.
#[test]
#[ignore]
fn board_floating() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    board_area_state(&mut h);
    let script = board_script_tab();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    frames_until(&mut h, "the script drawn", |h| h.state().tab_rect(&script).is_some());
    place(&mut h, &script, (328.0, 131.0), (1045.0, 637.0));
    h.run_steps(10);
    board_script_state(&mut h);
    shoot(&mut h, &board_dir(), "board_floating");
}

/// Area paint mode with two bushes chosen (`x3_plc_bush001`,
/// `x3_plc_bush002`), the brush popover open, and the brush circle on the
/// ground under the pointer.
#[test]
#[ignore]
fn board_area_paint() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    {
        let app = h.state_mut();
        app.palette.tiles = false;
        app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
        app.palette.selected = Some(ResKey::parse("x3_plc_bush001", ResType::UTP).unwrap());
        app.palette.chosen = vec![ResKey::parse("x3_plc_bush002", ResType::UTP).unwrap()];
        app.paint = true;
    }
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    let rect = h.state().area_views[&area].rect;
    h.event(egui::Event::PointerMoved(rect.center() + egui::vec2(140.0, 150.0)));
    h.run_steps(10);
    shoot(&mut h, &board_dir(), "board_area_paint");
}

/// Paint's Brush popover open in each mode, as the AreaPaint board draws
/// it in Scatter (its title's note the mode; Row and Fill with Gap,
/// Erase with Snap and Turn alone), the palette's Brush section under
/// the list (two chosen, then none); and the header narrowed until
/// Paint's options are in More, More open (`area-paint-*`).
#[test]
#[ignore]
fn area_paint_brush() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    {
        let app = h.state_mut();
        app.palette.selected = Some(ResKey::parse("x3_plc_bush001", ResType::UTP).unwrap());
        app.palette.chosen = vec![ResKey::parse("x3_plc_bush002", ResType::UTP).unwrap()];
        app.paint = true;
    }
    h.run_steps(6);
    let header = |h: &Harness<'_, Moonglow>, name: &str| {
        h.get_by_label("Area header").get_by_label(name).click();
    };
    for (mode, name) in [
        ("Scatter", "area-paint-brush-scatter"),
        ("Row", "area-paint-brush-row"),
        ("Erase", "area-paint-brush-erase"),
    ] {
        header(&h, mode);
        h.run_steps(3);
        header(&h, "Brush");
        h.run_steps(4);
        shoot(&mut h, &dir, name);
        header(&h, "Brush");
        h.run_steps(3);
    }
    header(&h, "Scatter");
    h.run_steps(3);
    // A Snap combo box open from inside the popover: the popover stays.
    header(&h, "Brush");
    h.run_steps(4);
    let pop = h.query_all_by_label("Brush").find(|n| n.query_by_label("Snap grid").is_some());
    pop.expect("the Brush popover").get_by_label("Snap grid").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "area-paint-brush-snap-open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    header(&h, "Brush");
    h.run_steps(3);
    // None chosen: the section says how to choose them.
    {
        let app = h.state_mut();
        app.palette.selected = None;
        app.palette.chosen.clear();
    }
    h.run_steps(4);
    shoot(&mut h, &dir, "area-paint-none-chosen");
    // Narrow: Paint's options in More.
    h.set_size(egui::vec2(900.0, 700.0));
    h.run_steps(8);
    header(&h, mg_uikit::header::MORE);
    h.run_steps(4);
    shoot(&mut h, &dir, "area-paint-narrow-more");
}

/// The compass at the view's top right with Reorient Camera and Go to
/// Start Location under it, the minimap at the bottom right: the boards'
/// camera, then turned a quarter and an eighth more, then reoriented
/// (north up again; `area-compass-*`).
#[test]
#[ignore]
fn area_compass() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().settings.area_minimap = true;
    h.state_mut().area_views.get_mut(&area).unwrap().minimap = true;
    h.run_steps(4);
    shoot(&mut h, &dir, "area-compass-board");
    if let Some(o) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
        o.yaw += std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
    }
    h.run_steps(4);
    shoot(&mut h, &dir, "area-compass-turned");
    h.get_by_label("Compass").get_by_label("Reorient Camera").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "area-compass-reoriented");
}

/// The coordinates' line at the view's bottom left beside the minimap at
/// its bottom right, in a view too narrow for both side by side (a window
/// of 1000 with the docks beside the area, a tile selected): the line cut
/// short before the
/// map (`area-minimap-narrow`; before U4's review the map covered it).
#[test]
#[ignore]
fn area_minimap_narrow() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let mut h = board_window(&root, egui::vec2(1000.0, 700.0));
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().settings.area_minimap = true;
    // (A tile selected too: the line names it after the one under the
    // pointer, its longest.)
    let v = h.state_mut().area_views.get_mut(&area).unwrap();
    v.minimap = true;
    v.tile_selection = vec![(3, 3)];
    h.run_steps(4);
    let rect = h.state().area_views[&area].rect;
    h.event(egui::Event::PointerMoved(rect.left_bottom() + egui::vec2(60.0, -60.0)));
    h.run_steps(6);
    shoot(&mut h, &dir, "area-minimap-narrow");
}

/// Tile Properties where the AreaTiles board has it: Select Tiles on, six
/// tiles (three by two) selected, the tiles palette shown: the header's
/// left group Select Tiles' commands, Tile Properties the Right Dock's
/// lower section (M4's U5).
#[test]
#[ignore]
fn board_area_tiles() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    tiles_selected(&mut h, &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]);
    shoot(&mut h, &board_dir(), "board_area_tiles");
}

/// Select Tiles on with tiles selected in `map_m1q1a`, nothing else: the
/// tile under the camera's target and those `tiles` steps from it (the
/// first under the target), the tiles palette shown: the Right Dock's
/// Tile Properties panel shows them under the palette (the AreaTiles and
/// GalleryTiles boards).
fn tiles_selected(h: &mut Harness<'_, Moonglow>, tiles: &[(i32, i32)]) {
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    {
        let app = h.state_mut();
        app.palette.tiles = true;
        let view = app.area_views.get_mut(&area).unwrap();
        let target = view.orbit.expect("drawn").target;
        let (x, y) = ((target.x / 10.0).floor() as i32, (target.y / 10.0).floor() as i32);
        let chosen: Vec<(u32, u32)> =
            tiles.iter().map(|(dx, dy)| ((x + dx).max(0) as u32, (y + dy).max(0) as u32)).collect();
        view.selection.clear();
        view.tile_mode = true;
        view.tile_selection = chosen;
    }
    frames_until(h, "Tile Properties", |h| h.state().tile_props.is_some());
    rest_pointer(h);
    h.run_steps(20);
}

/// GizmoStates.png's States row, on grass (`ttr01`) and snow (`tts01`),
/// as the board's scene has it (`target/ui-mock/GIZMOS.md` §5): the
/// chest `plc_chest1` at 30, 30, dynamic (a static one at 14, 30 for its
/// Shift state), seen from yaw 0.75, pitch 0.72 and 10 m, the view 1280 by
/// 800 or so. Each state a 480 by 400 picture about the chest, as the
/// board's cells are (`board_gizmo_states_<ground>_<state>`): selected,
/// the pointer on each handle, Shift on a static and a dynamic placeable,
/// each handle dragged (held, then dropped by Escape); and the encounter's
/// spawn point and the start location, selected and hovered. The grass
/// run also writes the whole window selected, with Shift and with the
/// red ring dragged (`board_gizmo_states_selected`, `_shift`, `_drag`).
#[test]
#[ignore]
fn board_gizmo_states() {
    for (ground, tileset) in [("grass", "ttr01"), ("snow", "tts01")] {
        gizmo_states_on(ground, tileset);
    }
}

/// [`board_gizmo_states`] on one ground.
fn gizmo_states_on(ground: &str, tileset: &str) {
    use glam::Vec3;
    use mg_area::ObjectKind;
    use mg_module::ModuleLocation;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let scratch = mg_testkit::scratch_dir(&format!("screens-gizmo-{ground}"));
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Gizmos", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str(tileset).unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let bp = |name: &str, t: ResType| {
        mg_gff::Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap().root
    };
    let chest = bp("plc_chest1", ResType::UTP);
    let place = |x: f32, y: f32, fixed: u8| {
        let at = Placement { position: [x, y, 0.0], rotation: 0.0 };
        let mut c = instance(&placing, ResType::UTP, &chest, at, &[]).unwrap();
        c.set("Static", mg_gff::Value::Byte(fixed));
        c
    };
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    git.root.set(
        "Placeable List",
        mg_gff::Value::List(vec![place(30.0, 30.0, 0), place(14.0, 30.0, 1)]),
    );
    git.root.set("WaypointList", mg_gff::Value::List(Vec::new()));
    let ute = bp("nw_giantevil", ResType::UTE);
    let outline = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]];
    let at = Placement { position: [10.0, 10.0, 0.0], rotation: 0.0 };
    let mut enc = instance(&placing, ResType::UTE, &ute, at, &outline).unwrap();
    let mut spawn = mg_gff::Struct::new(2);
    for (label, v) in [("X", 9.0), ("Y", 9.5), ("Z", 0.0), ("Orientation", 0.5)] {
        spawn.set(label, mg_gff::Value::Float(v));
    }
    enc.set("SpawnPointList", mg_gff::Value::List(vec![spawn]));
    git.root.set("Encounter List", mg_gff::Value::List(vec![enc]));
    m.set_gff(git_key, &git).unwrap();
    // (The start location in this area, at 30, 14, facing north.)
    let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
    ifo.root.set("Mod_Entry_Area", mg_gff::Value::ResRef(area.to_string().into_bytes()));
    for (label, v) in [
        ("Mod_Entry_X", 30.0),
        ("Mod_Entry_Y", 14.0),
        ("Mod_Entry_Z", 0.0),
        ("Mod_Entry_Dir_X", 0.0),
        ("Mod_Entry_Dir_Y", 1.0),
    ] {
        ifo.root.set(label, mg_gff::Value::Float(v));
    }
    m.set_gff(ifo_key, &ifo).unwrap();
    let path = scratch.join("gizmos.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.light_theme = light();
    app.settings.hide_log = true;
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1924.0, 942.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    // (The view's animations go on: its own work done, not the frames.)
    let ready = |h: &mut Harness<'_, Moonglow>| {
        let started = std::time::Instant::now();
        h.run_steps(3);
        while h.state().under_way().is_some() {
            assert!(started.elapsed().as_secs() < 60, "the window's work never ended");
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.run_steps(2);
    };
    ready(&mut h);
    let place_of = |h: &Harness<'_, Moonglow>, kind: ObjectKind, index: usize| {
        let m = h.state().area_views[&area].model.as_ref().unwrap();
        m.objects.iter().position(|o| o.kind == kind && o.index == index).unwrap()
    };
    let look = |h: &mut Harness<'_, Moonglow>, target: Vec3| {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        let o = view.orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) = (target, 0.75, 0.72, 10.0);
        h.run_steps(2);
    };
    let select = |h: &mut Harness<'_, Moonglow>, sel: Vec<(ObjectKind, usize)>, start: bool| {
        let view = h.state_mut().area_views.get_mut(&area).unwrap();
        view.selection = sel;
        view.start_selected = start;
        h.run_steps(2);
    };
    let shift = |h: &mut Harness<'_, Moonglow>, on: bool| {
        let m = if on { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        h.event(egui::Event::ModifiersChanged(m));
        h.run_steps(2);
    };
    let screen = |h: &Harness<'_, Moonglow>, p: Vec3| {
        h.state().area_views[&area].screen_pos(p).expect("in view")
    };
    // (A 480 by 400 picture about `origin`, the board's cell: its origin
    // 240 in and 215 down.)
    let shot = |h: &mut Harness<'_, Moonglow>, state: &str, origin: Vec3| {
        h.run_steps(3);
        let image = h.render().expect("render");
        let scale = image.width() as f32 / 1924.0;
        let at = screen(h, origin);
        let x = ((at.x - 240.0) * scale).round().max(0.0) as u32;
        let y = ((at.y - 215.0) * scale).round().max(0.0) as u32;
        let (w, hh) = ((480.0 * scale) as u32, (400.0 * scale) as u32);
        let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        let name = format!("board_gizmo_states_{ground}_{state}.png");
        crop.save(picture_dir(&dir).join(name)).unwrap();
    };
    let whole = |h: &mut Harness<'_, Moonglow>, name: &str| {
        if ground == "grass" {
            shoot(h, &dir, name);
        }
    };
    let gone = |h: &mut Harness<'_, Moonglow>| {
        h.event(egui::Event::PointerGone);
        h.run_steps(2);
    };
    let button = |h: &mut Harness<'_, Moonglow>, pos: egui::Pos2, pressed: bool, on: bool| {
        let modifiers = if on { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        let button = egui::PointerButton::Primary;
        h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
        h.run_steps(1);
    };
    // A drag along `path`, pictured held, then dropped by Escape (nothing
    // changed).
    let drag = |h: &mut Harness<'_, Moonglow>,
                state: &str,
                on: bool,
                path: &[egui::Pos2],
                origin| {
        shift(h, on);
        h.hover_at(path[0]);
        h.run_steps(1);
        button(h, path[0], true, on);
        for p in &path[1..] {
            h.hover_at(*p);
        }
        h.run_steps(2);
        shot(h, state, origin);
        if state == "drag_red_ring" {
            whole(h, "board_gizmo_states_drag");
        }
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        button(h, *path.last().unwrap(), false, on);
        shift(h, false);
        gone(h);
        assert!(!h.state().ws.as_ref().unwrap().is_modified(), "{state}: Escape changed nothing");
    };
    let hover = |h: &mut Harness<'_, Moonglow>, state: &str, on: bool, p: Vec3, origin| {
        shift(h, on);
        h.hover_at(screen(h, p));
        h.run_steps(2);
        shot(h, state, origin);
        gone(h);
        shift(h, false);
    };

    let ci = place_of(&h, ObjectKind::Placeable, 0);
    let (chest, pivot, middle) = {
        let view = &h.state().area_views[&area];
        let o = view.model.as_ref().unwrap().objects[ci].clone();
        let (min, max) = view.box_of(ci).unwrap();
        let middle = o.model_transform().transform_point3((min + max) / 2.0);
        (o.clone(), o.position, middle)
    };
    look(&mut h, middle);
    gone(&mut h);
    ready(&mut h);
    let radius = h.state().area_views[&area].handle_radius_at(pivot).unwrap();
    let cam = h.state().area_views[&area].camera().unwrap();
    let sel = vec![(ObjectKind::Placeable, 0)];
    select(&mut h, sel.clone(), false);
    ready(&mut h);
    shot(&mut h, "selected", pivot);
    whole(&mut h, "board_gizmo_states_selected");
    let ring = |a: f32| pivot + Vec3::new(a.cos(), a.sin(), 0.0) * radius;
    let a_turn = 0.75 + 0.9;
    hover(&mut h, "hover_ring", false, ring(a_turn), pivot);
    // The ring dragged 45 degrees in 15 degree steps.
    h.state_mut().settings.snapping.set_angle(Some(15));
    h.run_steps(2);
    let path: Vec<_> = (0..=6).map(|k| screen(&h, ring(a_turn + 0.785 * k as f32 / 6.0))).collect();
    drag(&mut h, "drag_ring", false, &path, pivot);
    h.state_mut().settings.snapping.set_angle(None);
    h.run_steps(2);
    shift(&mut h, true);
    shot(&mut h, "shift_dynamic", pivot);
    whole(&mut h, "board_gizmo_states_shift");
    shift(&mut h, false);
    for (axis, name) in [(0, "x"), (1, "y"), (2, "z")] {
        let head = pivot + Vec3::AXES[axis] * radius * 1.45;
        hover(&mut h, &format!("hover_arrow_{name}"), true, head, pivot);
    }
    let rz = glam::Quat::from_rotation_z(chest.rotation);
    let tilt = |axis: usize, a: f32| {
        let (n, w) = (rz * Vec3::AXES[axis], Vec3::Z);
        pivot + (w * a.cos() + n.cross(w) * a.sin()) * radius
    };
    hover(&mut h, "hover_red_ring", true, tilt(0, 1.1), pivot);
    hover(&mut h, "hover_green_ring", true, tilt(1, 1.1), pivot);
    let right = (cam.target - cam.eye).cross(Vec3::Z).normalize();
    let handle = pivot + (right + Vec3::Z).normalize() * radius * 1.25;
    hover(&mut h, "hover_scale", true, handle, pivot);
    for (axis, name, by) in [(0, "x", 1.0), (2, "z", -1.0)] {
        let head = pivot + Vec3::AXES[axis] * radius * 1.45;
        let path: Vec<_> =
            (0..=5).map(|k| screen(&h, head + Vec3::AXES[axis] * (by * k as f32 / 5.0))).collect();
        drag(&mut h, &format!("drag_arrow_{name}"), true, &path, pivot);
    }
    let path: Vec<_> = (0..=6)
        .map(|k| screen(&h, tilt(0, 1.1 + std::f32::consts::FRAC_PI_6 * k as f32 / 6.0)))
        .collect();
    drag(&mut h, "drag_red_ring", true, &path, pivot);
    let (foot, at) = (screen(&h, pivot), screen(&h, handle));
    let path: Vec<_> = (0..=5).map(|k| at + (at - foot) * (0.4 * k as f32 / 5.0)).collect();
    drag(&mut h, "drag_scale", true, &path, pivot);
    // The static chest with Shift: its arrows alone.
    let si = place_of(&h, ObjectKind::Placeable, 1);
    let still = h.state().area_views[&area].model.as_ref().unwrap().objects[si].position;
    look(&mut h, still + (middle - pivot));
    select(&mut h, vec![(ObjectKind::Placeable, 1)], false);
    shift(&mut h, true);
    shot(&mut h, "shift_static", still);
    shift(&mut h, false);
    // The encounter's spawn point, selected, and its arrow's tip hovered.
    let point = Vec3::new(9.0, 9.5, 0.0);
    look(&mut h, point + Vec3::Z * 0.5);
    select(&mut h, vec![(ObjectKind::Encounter, 0)], false);
    ready(&mut h);
    shot(&mut h, "spawn_selected", point);
    let tip = point + Vec3::Z * 0.1 + Vec3::new(0.5f32.cos(), 0.5f32.sin(), 0.0);
    hover(&mut h, "hover_spawn_arrow", false, tip, point);
    hover(&mut h, "hover_spawn_foot", false, point, point);
    // The start location, selected, and its arrow's tip hovered.
    let start = Vec3::new(30.0, 14.0, 0.0);
    look(&mut h, start + Vec3::Z * 0.5);
    select(&mut h, Vec::new(), true);
    ready(&mut h);
    shot(&mut h, "start_selected", start);
    hover(&mut h, "hover_start_tip", false, start + Vec3::new(0.0, 0.75, 0.05), start);
}

/// Creature.png: Faribeth's Properties As Tabs, on Basic: the header with
/// OK and Cancel at its right end, the page list at the left, the pages
/// on one scroll (M4's U9), Basic and Statistics in their sections in two
/// columns, the strref inside the first name's field (U10); the Preview
/// panel showing the open blueprint, its header row and the info line in
/// its header, the Status Bar's five hints (U11).
#[test]
#[ignore]
fn board_creature() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &board_utc_tab());
    pictures_shown(&mut h);
    shoot(&mut h, &board_dir(), "board_creature");
}

/// The module tree's rows at the Left Dock's least width (190), under
/// each combination of the options that shape them (M5's W1): Faribeth's
/// row among the creatures' (her tab in front), then the Plague Victim
/// Pyre's among the area's placed objects (the area in front, the tree
/// gone to, its area opened out); by ResRef (`_ref_`) and by name
/// (`_name_`), with ResRefs, tags and extensions shown (`_resrefs`,
/// `_tags`, `_ext`).
#[test]
#[ignore]
fn w1_tree_rows_least() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("w1");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    left_dock_width(&mut h, 190.0);
    h.state_mut().settings.tree_keeps_areas_closed = false;
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    for by_name in [false, true] {
        for resrefs in [false, true] {
            if resrefs && !by_name {
                continue;
            }
            for (tags, extensions) in [(false, false), (true, false), (false, true), (true, true)] {
                {
                    let s = &mut h.state_mut().settings;
                    (s.area_names, s.name_resrefs, s.tree_tags) = (by_name, resrefs, tags);
                    s.tree_extensions = extensions;
                }
                let name = format!(
                    "{}{}{}{}",
                    if by_name { "name" } else { "ref" },
                    if resrefs { "_resrefs" } else { "" },
                    if tags { "_tags" } else { "" },
                    if extensions { "_ext" } else { "" },
                );
                board_front(&mut h, &board_utc_tab());
                shoot(&mut h, &dir, &format!("w1_tree_{name}_creature"));
                board_front(&mut h, &board_area_tab());
                let pyre = pyre_index(&mut h);
                let view = h.state_mut().area_views.get_mut(&area).unwrap();
                view.selection = Vec::new();
                h.run_steps(3);
                let view = h.state_mut().area_views.get_mut(&area).unwrap();
                view.selection = vec![(mg_area::ObjectKind::Placeable, pyre)];
                // (Gone to in the tree, its area opened out: beside the
                // Outliner the tree follows no selection.)
                let app = h.state_mut();
                app.tree_object = Some((area, mg_area::ObjectKind::Placeable, pyre));
                app.tree_object_pending = true;
                app.tree_reveal = Some((ResKey::new(area, ResType::ARE), true));
                h.run_steps(12);
                shoot(&mut h, &dir, &format!("w1_tree_{name}_object"));
            }
        }
    }
    // The least window (420), the Left Dock unfolded by hand: by name,
    // ResRefs and tags shown, Faribeth's row.
    h.set_size(egui::vec2(420.0, 760.0));
    board_front(&mut h, &board_utc_tab());
    if let Some(show) = h.query_by_label("Show the Left Dock") {
        show.click();
    }
    h.run_steps(8);
    shoot(&mut h, &dir, "w1_tree_least_window");
}

/// A few seconds' frames for what is drawn on threads of its own (an
/// area's shaders, a preview's model): an area keeps the window
/// repainting, so not a settle.
/// The item `name` of the open right-click menu (the header's toggle of
/// the same name aside): the last of those in a menu.
fn popup_item<'t>(h: &'t Harness<'_, Moonglow>, name: &'t str) -> egui_kittest::Node<'t> {
    // (In a menu: egui 0.37 hangs a menu under the widget it opened from,
    // so not by its depth, and a toolbar names some of the same words.)
    let in_menu = |n: &egui_kittest::Node<'_>| {
        std::iter::successors(n.accesskit_node().parent(), |p| p.parent())
            .any(|p| p.role() == egui::accesskit::Role::Menu)
    };
    h.get_all_by_label(name).rfind(in_menu).unwrap_or_else(|| panic!("no menu item {name}"))
}

fn pictures_shown(h: &mut Harness<'_, Moonglow>) {
    for _ in 0..20 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// WideCreature.png at 3440 by 1440: Faribeth's Properties As Tabs, every
/// page in view side by side in columns of 480 or more beside their list
/// (M4's U10): five, the board's, beside the Preview panel's 549 (U11).
#[test]
#[ignore]
fn board_creature_wide() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(3440.0, 1440.0));
    board_front(&mut h, &board_utc_tab());
    pictures_shown(&mut h);
    shoot(&mut h, &board_dir(), "board_creature_wide");
}

/// Other forms docked across 3440 by 1440 (M4's U10): a placeable's,
/// a door's and a waypoint's blueprints, Module Properties and an area's
/// Area Properties, each with its pages side by side in columns, no more
/// columns than pages.
#[test]
#[ignore]
fn forms_wide() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(3440.0, 1440.0));
    let first = |h: &Harness<'_, Moonglow>, t: ResType| {
        let ws = h.state().ws.as_ref().unwrap();
        let mut keys: Vec<ResKey> = ws.module.keys_of(t).copied().collect();
        keys.sort_by_key(|k| k.resref.to_string());
        keys.first().copied()
    };
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    let mut tabs = vec![
        ("forms_wide_module_properties", mg_ui::Tab::ModuleProperties),
        ("forms_wide_area_properties", mg_ui::Tab::AreaProperties(area)),
    ];
    for (name, t) in [
        ("forms_wide_placeable", ResType::UTP),
        ("forms_wide_door", ResType::UTD),
        ("forms_wide_waypoint", ResType::UTW),
    ] {
        if let Some(key) = first(&h, t) {
            tabs.push((name, mg_ui::Tab::Blueprint(key)));
        }
    }
    for (name, tab) in tabs {
        board_front(&mut h, &tab);
        pictures_shown(&mut h);
        shoot(&mut h, &board_dir(), name);
    }
}

/// A placeable's and a door's blueprint floating at their first width
/// (M4's U11) in a screen of 1800 by 1000: the window's own right pane
/// with the Preview beside the form. (The window asks for 980 for the form
/// and the pane's 281; it is held to 85% of the main pane, about 1020
/// here, so the form has about 740.)
#[test]
#[ignore]
fn forms_floating_preview() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1800.0, 1000.0));
    h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
    for (name, t, kind) in [
        ("forms_floating_placeable", ResType::UTP, "placeable"),
        ("forms_floating_door", ResType::UTD, "door"),
    ] {
        let key = {
            let ws = h.state().ws.as_ref().unwrap();
            let mut keys: Vec<ResKey> = ws.module.keys_of(t).copied().collect();
            keys.sort_by_key(|k| k.resref.to_string());
            keys.first().copied()
        };
        let Some(key) = key else { continue };
        let tab = mg_ui::Tab::Blueprint(key);
        h.state_mut().settings.window_places = vec![(kind.to_string(), "window".to_string())];
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        frames_until(&mut h, "the window drawn", |h| h.state().tab_rect(&tab).is_some());
        pictures_shown(&mut h);
        shoot(&mut h, &board_dir(), name);
        let at = h.state().dock.find_tab(&tab).unwrap();
        h.state_mut().dock.remove_tab(at);
        h.run_steps(3);
    }
}

/// U11's review: Faribeth's blueprint floating, at its first width, in
/// screens 1280, 1920 and 2560 wide (`preview_floating_*`: the Preview's
/// pane only where the form keeps its 972 beside it, R1), and docked at
/// 1280, the Preview's one row at the narrow dock's 280
/// (`preview_docked_1280`).
#[test]
#[ignore]
fn preview_review() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let utc = board_utc_tab();
    for width in [1280.0, 1920.0, 2560.0] {
        let mut h = board_window(&root, egui::vec2(width, 1000.0));
        if let Some(at) = h.state().dock.find_tab(&utc) {
            h.state_mut().dock.remove_tab(at);
        }
        h.run_steps(3);
        {
            let s = &mut h.state_mut().settings;
            s.open_editors = mg_ui::OpenEditors::Floating;
            s.window_places = vec![("creature".to_string(), "window".to_string())];
            s.window_sizes.clear();
        }
        h.state_mut().actions.push(mg_ui::Action::OpenTab(utc.clone()));
        frames_until(&mut h, "the window drawn", |h| h.state().tab_rect(&utc).is_some());
        pictures_shown(&mut h);
        shoot(&mut h, &board_dir(), &format!("preview_floating_{width}"));
    }
    let mut h = board_window(&root, egui::vec2(1280.0, 800.0));
    board_front(&mut h, &utc);
    pictures_shown(&mut h);
    shoot(&mut h, &board_dir(), "preview_docked_1280");
}

/// Script.png: `m1q3_formosa_9` As Tabs, the caret on line 17 after
/// `void main()` (column 12), `ActionMoveToObject` chosen in Reference
/// (M4's U12: the header, and Reference over Help in the Right Dock),
/// compiled, the Bottom Dock open on Compiler with its switches in the
/// Status Bar and the line and column at its right (U13).
#[test]
#[ignore]
fn board_script() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &board_script_tab());
    board_script_state(&mut h);
    shoot(&mut h, &board_dir(), "board_script");
}

/// The boards' script as Script.png draws it: the caret at line 17,
/// column 12, `ActionMoveToObject` in Help, compiled, and (docked) the
/// Bottom Dock open on Compiler.
fn board_script_state(h: &mut Harness<'_, Moonglow>) {
    let key = ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap();
    let text = h.state().script_text(key).unwrap();
    let at = mg_ui::script_tools::line_start(&text, 16) + 11;
    h.state_mut().script_tools.jump = Some((key, at));
    h.run_steps(10);
    board_help(h, "ActionMoveToObject");
    h.get_by_label(mg_ui::SCRIPT_HEADER).get_by_label("Compile").click();
    h.run_steps(10);
    // (Docked, its switch: the boards' log is closed.)
    if h.state().active_editor() == Some(&board_script_tab()) {
        h.get_by_label("Status Bar").get_by_label("Compiler").click();
    }
    h.run_steps(10);
}

/// The boards' script's line pitch and gutter (M5's W3, ruling 21: the
/// board's 18 points, number 18 from the text) where Script.png does not
/// draw it: at the least window, in a group of its own beside the area
/// (Split Editor), with lines 18 to 20 selected, and at each interface
/// size (Options › General).
#[test]
#[ignore]
fn board_script_pitch() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    {
        let mut h = board_window(&root, mg_ui::LEAST_WINDOW_SIZE);
        board_front(&mut h, &board_script_tab());
        board_script_state(&mut h);
        shoot(&mut h, &dir, "board_script_least");
    }
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        board_front(&mut h, &board_script_tab());
        h.state_mut().actions.push(mg_ui::Action::SplitEditor);
        frames_until(&mut h, "two editor groups", |h| {
            h.state().dock.iter_leaves().filter(|(p, _)| p.surface.is_main()).count() == 2
        });
        board_script_state(&mut h);
        let key = ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap();
        let text = h.state().script_text(key).unwrap();
        let (from, to) = (
            mg_ui::script_tools::line_start(&text, 17),
            mg_ui::script_tools::line_start(&text, 20),
        );
        let id = egui::Id::unique(("script", key));
        let mut state = egui::text_edit::TextEditState::load(&h.ctx, id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(text[..from].chars().count()),
            egui::text::CCursor::new(text[..to].chars().count() + 6),
        )));
        state.store(&h.ctx, id);
        h.ctx.memory_mut(|m| m.request_focus(id));
        h.run_steps(5);
        shoot(&mut h, &dir, "board_script_split");
    }
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &board_script_tab());
    board_script_state(&mut h);
    for size in mg_ui::UI_SCALES {
        h.state_mut().settings.ui_scale = Some(size);
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("board_script_size_{size}"));
    }
}

/// The boards' script with `name` chosen in its Reference (shown in
/// Help), as a click on its row chooses it.
fn board_help(h: &mut Harness<'_, Moonglow>, name: &str) {
    let key = ResKey::parse("m1q3_formosa_9", ResType::NSS).unwrap();
    let symbol = {
        let (_, symbols) = &h.state().script_tools.symbols[&key];
        symbols.iter().find(|s| s.name == name).cloned()
    };
    h.state_mut().script_tools.help = symbol;
    h.run_steps(10);
}

/// Conversation.png: `m1q1faribeth.dlg` As Tabs, its second root line
/// selected (Aribeth's "Welcome, <FullName>…"), the board's five
/// bookmarks in the Outliner (M4's U15: with the indent guides, the
/// Status Bar's hints and the word count).
#[test]
#[ignore]
fn board_conversation() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let key = ResKey::parse("m1q1faribeth", ResType::DLG).unwrap();
    board_front(&mut h, &mg_ui::Tab::Dialog(key));
    frames_until(&mut h, "the conversation's view", |h| h.state().dialog_views.contains_key(&key));
    let row = mg_ui::dialog_view::Row { parent: mg_module::dialog::Parent::Root, pos: 1 };
    h.state_mut().dialog_views.get_mut(&key).unwrap().selected = Some(row);
    board_bookmarks(&mut h, key);
    h.run_steps(10);
    shoot(&mut h, &board_dir(), "board_conversation");
}

/// The Conversation board's bookmarks of `m1q1faribeth`, in its order:
/// Entry 40, Entry 51, Reply 192, Entry 17, Entry 0.
fn board_bookmarks(h: &mut Harness<'_, Moonglow>, key: ResKey) {
    use mg_module::dialog::Kind::{Entry, Reply};
    let marks = vec![(Entry, 40), (Entry, 51), (Reply, 192), (Entry, 17), (Entry, 0)];
    h.state_mut().dialog_views.get_mut(&key).unwrap().bookmarks = marks;
}

/// The conversation `m1q1faribeth` beside Conversation.png's state (its
/// second line chosen): As Tabs in a window 1280 wide (the header
/// yielding into More, the Right Dock in one tab bar), at 1600 with the
/// editor's larger text (Options › Conversation Editor, 18 points), and
/// floating in a window of its own 1100 by 700, its panels in the
/// window's right pane and its bookmarks in its Outliner at its left, and
/// in a kept window of 920 by 700, the Outliner folded to its strip and
/// unfolded (`conversation-*`).
#[test]
#[ignore]
fn conversation_panels() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let key = ResKey::parse("m1q1faribeth", ResType::DLG).unwrap();
    let tab = mg_ui::Tab::Dialog(key);
    let row = mg_ui::dialog_view::Row { parent: mg_module::dialog::Parent::Root, pos: 1 };
    let chosen = |h: &mut Harness<'_, Moonglow>| {
        frames_until(h, "the conversation's view", |h| h.state().dialog_views.contains_key(&key));
        h.state_mut().dialog_views.get_mut(&key).unwrap().selected = Some(row);
        board_bookmarks(h, key);
        h.run_steps(10);
    };
    for (name, size, larger) in
        [("conversation-1280", 1280.0, None), ("conversation-larger-text", 1600.0, Some(18))]
    {
        let mut h = board_window(&root, egui::vec2(size, 900.0));
        h.state_mut().settings.dialog_font_size = larger;
        board_front(&mut h, &tab);
        chosen(&mut h);
        shoot(&mut h, &dir, name);
    }
    {
        let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        frames_until(&mut h, "the conversation drawn", |h| h.state().tab_rect(&tab).is_some());
        place(&mut h, &tab, (250.0, 110.0), (1100.0, 700.0));
        chosen(&mut h);
        shoot(&mut h, &dir, "conversation-floating");
    }
    // A window the kind kept at 920 by 700, too narrow for its Outliner's
    // pane beside the tree's room: folded to its strip, then unfolded over
    // the tree.
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().settings.window_sizes = vec![("dialog".to_string(), [920, 700])];
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    frames_until(&mut h, "the conversation drawn", |h| h.state().tab_rect(&tab).is_some());
    chosen(&mut h);
    shoot(&mut h, &dir, "conversation-floating-strip");
    let strip = h.get_by_label(mg_ui::dialog_view::OUTLINER_STRIP);
    strip.get_by_label(mg_ui::OUTLINER).click();
    h.run_steps(10);
    shoot(&mut h, &dir, "conversation-floating-strip-open");
}

/// `m1q1faribeth`'s long lines at depth (M5's W4, the owner's ruling 29:
/// each line cut at the tree's right edge): its deepest line chosen and
/// brought into sight, As Tabs at 1600 by 900 (`conversation-long-1600`),
/// in the least window (`conversation-long-least`) and split beside the
/// area (`conversation-long-split`).
#[test]
#[ignore]
fn conversation_long_lines() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let key = ResKey::parse("m1q1faribeth", ResType::DLG).unwrap();
    let tab = mg_ui::Tab::Dialog(key);
    let deepest = |h: &mut Harness<'_, Moonglow>| {
        frames_until(h, "the conversation's view", |h| h.state().dialog_views.contains_key(&key));
        let g = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
        let rows = mg_ui::dialog_view::shown_rows(&g, &Default::default());
        let depth = |mut at: usize| {
            let mut n = 0;
            while let Some(up) = rows[at].up {
                (at, n) = (up, n + 1);
            }
            n
        };
        let at = (0..rows.len()).max_by_key(|&i| depth(i)).unwrap();
        let view = h.state_mut().dialog_views.get_mut(&key).unwrap();
        (view.selected, view.reveal) = (rows[at].row, true);
        h.run_steps(10);
    };
    for (name, size) in [
        ("conversation-long-1600", egui::vec2(1600.0, 900.0)),
        ("conversation-long-least", mg_ui::LEAST_WINDOW_SIZE),
    ] {
        let mut h = board_window(&root, size);
        board_front(&mut h, &tab);
        deepest(&mut h);
        shoot(&mut h, &dir, name);
    }
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &tab);
    h.state_mut().actions.push(mg_ui::Action::SplitEditor);
    frames_until(&mut h, "two editor groups", |h| {
        h.state().dock.iter_leaves().filter(|(p, _)| p.surface.is_main()).count() == 2
    });
    deepest(&mut h);
    shoot(&mut h, &dir, "conversation-long-split");
}

/// Table.png: the game's `spells.2da` put in the module (Chapter1 has
/// none of its own, its Name of row 30 made a string of the module's
/// talk table it has not: one cell wrong) in the 2DA editor As Tabs, the
/// tab modified, the six cells of MetaMagic
/// and TargetType of rows 7 to 9 chosen, Bull's Strength's TargetType the
/// cell with the keys; the Left Dock's Resources panel finding "spells".
/// Since M4's U16 the board's header, the Cell and References panels in the
/// Right Dock, the Outliner of columns and the Status Bar's counts and
/// hints.
#[test]
#[ignore]
fn board_table() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let id = board_spells(&mut h);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Resources));
    h.state_mut().browser.filter = "spells".into();
    frames_until(&mut h, "the table in front", |h| {
        h.state().active_editor() == Some(&mg_ui::Tab::Table(id))
    });
    h.run_steps(10);
    shoot(&mut h, &board_dir(), "board_table");
}

/// The board's table (`board_table`): the game's `spells.2da` put in the
/// module and opened, a cell made wrong, six cells chosen and the grid
/// given the keys; its id.
fn board_spells(h: &mut Harness<'_, Moonglow>) -> u32 {
    let (data, columns) = {
        let game = h.state().game.as_deref().unwrap();
        let mut t = (*game.table("spells").unwrap()).clone();
        let at = |c: &str| t.column(c).unwrap();
        let columns = [at("MetaMagic"), at("TargetType"), at("Name")];
        // (A string of the module's talk table it has not: wrong.)
        t.set(30, columns[2], Some("16777999".into())).unwrap();
        (t.to_bytes(game.codepage()).unwrap(), columns)
    };
    let key = ResKey::parse("spells", ResType::TWODA).unwrap();
    h.state_mut().ws.as_mut().unwrap().module.set(key, data);
    let id = mg_ui::table_view::open_in_module(h.state_mut(), key).unwrap();
    h.run_steps(3);
    let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
    // (Changed and not yet saved, as the board's tab says.)
    doc.edit.mark_unsaved();
    doc.selected = Some((7, columns[0]));
    doc.select_to((9, columns[1]));
    mg_ui::table_view::take_keys(&h.ctx, id);
    id
}

/// The 2DA editor beside the Table board (M4's U16, `table-*`): As Tabs at
/// 1280 (the Right Dock one tab bar of Cell and References, the header
/// yielding), floating in a window of the size it opens at (its Cell and
/// References its right pane, its columns its left) and in a kept window
/// of 1100 by 700 (the columns folded to a strip, then unfolded over the
/// grid), a table only looked at (the game's `spells.2da` in the
/// resource tab, docked: its counts and the hints of what it can do), a
/// table with no module open (`table-no-module`: its columns the Left
/// Dock's Outliner alone), a list of 300 values in Cell
/// (`table-long-list`), the read-only table's cursor
/// (`table-read-only-cursor`) and the wrong cell with the keys
/// (`table-wrong-cursor`).
#[test]
#[ignore]
fn table_panels() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    {
        let mut h = board_window(&root, egui::vec2(1280.0, 900.0));
        let id = board_spells(&mut h);
        let tab = mg_ui::Tab::Table(id);
        frames_until(&mut h, "the table in front", |h| h.state().active_editor() == Some(&tab));
        h.run_steps(10);
        shoot(&mut h, &dir, "table-1280");
    }
    // (A window kept wide enough for both panes beside the grid's room.)
    {
        let mut h = shell_with_area(&root, egui::vec2(1920.0, 1080.0));
        h.state_mut().settings.window_sizes = vec![("table".to_string(), [1640, 820])];
        let id = board_spells(&mut h);
        let tab = mg_ui::Tab::Table(id);
        frames_until(&mut h, "the table drawn", |h| h.state().tab_rect(&tab).is_some());
        h.run_steps(10);
        shoot(&mut h, &dir, "table-floating");
    }
    {
        let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
        h.state_mut().settings.window_sizes = vec![("table".to_string(), [1100, 700])];
        let id = board_spells(&mut h);
        let tab = mg_ui::Tab::Table(id);
        frames_until(&mut h, "the table drawn", |h| h.state().tab_rect(&tab).is_some());
        h.run_steps(10);
        shoot(&mut h, &dir, "table-floating-strip");
        let strip = h.get_by_label(mg_ui::dialog_view::OUTLINER_STRIP);
        strip.get_by_label(mg_ui::OUTLINER).click();
        h.run_steps(10);
        shoot(&mut h, &dir, "table-floating-strip-open");
    }
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        let key = ResKey::parse("spells", ResType::TWODA).unwrap();
        board_front(&mut h, &mg_ui::Tab::Resource(key));
        h.run_steps(10);
        shoot(&mut h, &dir, "table-read-only");
        // (Its cursor: a row of the game's later copy, given the keys.)
        h.get_by_label("Acid_Fog").click();
        h.run_steps(10);
        shoot(&mut h, &dir, "table-read-only-cursor");
    }
    // The wrong cell (a string the module's talk table has not) with the
    // keys: its red text and outline on the cursor's fill.
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        let id = board_spells(&mut h);
        let tab = mg_ui::Tab::Table(id);
        frames_until(&mut h, "the table in front", |h| h.state().active_editor() == Some(&tab));
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        let name = doc.edit.table().column("Name").unwrap();
        doc.go_to(30, name);
        mg_ui::table_view::take_keys(&h.ctx, id);
        h.run_steps(10);
        shoot(&mut h, &dir, "table-wrong-cursor");
    }
    // No module open: the game's spells.2da as a file, its columns the
    // Left Dock's Outliner alone, a STRING_REF cell chosen.
    let files = mg_testkit::scratch_dir("screens-table-no-module");
    {
        let mut h = no_module_window(&root, egui::vec2(1600.0, 900.0));
        let (data, name) = {
            let game = h.state().game.as_deref().unwrap();
            let t = game.table("spells").unwrap();
            (t.to_bytes(game.codepage()).unwrap(), t.column("Name").unwrap())
        };
        std::fs::write(files.join("spells.2da"), data).unwrap();
        let id = mg_ui::table_view::open_path(h.state_mut(), &files.join("spells.2da")).unwrap();
        h.run_steps(3);
        h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().selected = Some((9, name));
        mg_ui::table_view::take_keys(&h.ctx, id);
        let tab = mg_ui::Tab::Table(id);
        frames_until(&mut h, "the table in front", |h| h.state().active_editor() == Some(&tab));
        h.run_steps(10);
        shoot(&mut h, &dir, "table-no-module");
    }
    // A list of 300 values (a description of ours) in Cell: one list in a
    // frame a few rows high, its value chosen in sight.
    let files = mg_testkit::scratch_dir("screens-table-long-list");
    std::fs::write(files.join("nasher.cfg"), "").unwrap();
    std::fs::write(
        files.join("loot.2da"),
        "2DA V2.0\n\n   Label   Pick\n0  Torch   140\n1  Rope    7\n2  Gem     299\n",
    )
    .unwrap();
    let values: Vec<String> = (0..300).map(|n| format!("LOOT_ITEM_{n:03} = {n}")).collect();
    let toml = format!("[columns.Pick]\nkind = \"list\"\nvalues = {{ {} }}\n", values.join(", "));
    std::fs::write(files.join("loot.2da.toml"), toml).unwrap();
    let mut h = no_module_window(&root, egui::vec2(1600.0, 900.0));
    let id = mg_ui::table_view::open_path(h.state_mut(), &files.join("loot.2da")).unwrap();
    h.run_steps(3);
    h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().go_to(0, 1);
    mg_ui::table_view::take_keys(&h.ctx, id);
    let tab = mg_ui::Tab::Table(id);
    frames_until(&mut h, "the table in front", |h| h.state().active_editor() == Some(&tab));
    h.run_steps(10);
    shoot(&mut h, &dir, "table-long-list");
}

/// The main window with the game and no module open, As Tabs (the 2DA
/// editor's pictures without a module, M4's U16 review).
fn no_module_window(root: &std::path::Path, size: egui::Vec2) -> Harness<'static, Moonglow> {
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.no_last_area = true;
    app.settings.open_editors = mg_ui::OpenEditors::Tabs;
    let mut h = Harness::builder()
        .with_size(size)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    h
}

/// Talk.png: the game's `dialog.tlk` in the Talk Table tab (read-only, M4's
/// U17; the owner's ruling: the one tab), line 18608 chosen and in sight,
/// its References found (Faribeth's conversation names it).
#[test]
#[ignore]
fn board_talk() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_user_folder(&mut h);
    board_game_talk(&mut h);
    h.state_mut().game_talk.as_mut().unwrap().view.go_to_line(18608);
    mg_ui::talk_view::take_keys(&h.ctx, mg_ui::talk_view::Which::Game);
    h.run_steps(5);
    h.get_by_label(mg_ui::talk_view::FIND_REFERENCES).click();
    h.run_steps(2);
    frames_until(&mut h, "its references found", |h| h.state().under_way().is_none());
    h.run_steps(10);
    shoot(&mut h, &board_dir(), "board_talk");
}

/// The talk table's File at the Right Dock's least width, its file at a
/// builder's long paths: folders of everyday names, one folder's name wider
/// than the panel, and a file's. `talk-path-<n>`.
#[test]
#[ignore]
fn talk_long_path() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_own_talk(&mut h);
    board_front(&mut h, &mg_ui::Tab::TalkTable);
    right_dock_width(&mut h, 280.0);
    h.state_mut().talk_view.go_to_line(7);
    let paths = [
        "/home/builder/Documents/Neverwinter Nights/tlk/mg_mine.tlk",
        "/home/builder/Projects/persistent-world-development-2026-winter-branch/tlk/mg_mine.tlk",
        "/home/builder/tlk/the_grand_persistent_world_custom_talk_table.tlk",
    ];
    for (n, path) in paths.iter().enumerate() {
        let source = mg_module::talk::Source::File(path.into());
        h.state_mut().talk.as_mut().unwrap().source = source;
        h.run_steps(8);
        h.get_all_by_label("File").last().unwrap().scroll_to_me();
        h.run_steps(8);
        shoot(&mut h, &board_dir(), &format!("talk-path-{n}"));
    }
}

/// The game's `dialog.tlk` shown in the Talk Table tab, as the Resources
/// panel's row shows it, the tab in front.
fn board_game_talk(h: &mut Harness<'_, Moonglow>) {
    h.state_mut().actions.push(mg_ui::Action::ShowGameTalk);
    frames_until(h, "dialog.tlk shown", |h| {
        h.state().tab_rect(&mg_ui::Tab::TalkTable).is_some() && h.state().game_talk.is_some()
    });
    h.run_steps(5);
}

/// The Talk Table tab across the owner's ruling (one tab, M4's U17):
/// `talk-returned`, the module's own table back after `dialog.tlk` was shown
/// in its tab, a line typed and not saved (its tab's dot, the line in
/// String); `talk-game-floating-720`, the tab floating in a 1280 by 720
/// screen showing `dialog.tlk`.
#[test]
#[ignore]
fn talk_one_tab() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        board_own_talk(&mut h);
        board_front(&mut h, &mg_ui::Tab::TalkTable);
        h.state_mut().talk_view.go_to_line(7);
        h.run_steps(5);
        let mut line = h.state().talk.as_ref().unwrap().line(7);
        line.text.push_str(" Not saved yet.");
        h.state_mut().talk.as_mut().unwrap().set_line(7, &line, None).unwrap();
        board_game_talk(&mut h);
        h.state_mut().game_talk.as_mut().unwrap().view.go_to_line(18608);
        h.run_steps(5);
        // (More › Module's Table.)
        h.get_by_label(mg_ui::talk_view::TALK_HEADER).get_by_label("More").click();
        h.run_steps(3);
        h.get_by_label(mg_ui::talk_view::MODULE_S_TABLE).click();
        frames_until(&mut h, "the module's table back", |h| h.state().game_talk.is_none());
        h.run_steps(10);
        shoot(&mut h, &dir, "talk-returned");
    }
    let mut h = shell_with_area(&root, egui::vec2(1280.0, 720.0));
    board_game_talk(&mut h);
    h.state_mut().game_talk.as_mut().unwrap().view.go_to_line(18608);
    h.run_steps(10);
    shoot(&mut h, &dir, "talk-game-floating-720");
}

/// A user folder of the pictures' own (a scratch one: never the real
/// one), where Module's Table would make a talk table: its form drawn.
fn board_user_folder(h: &mut Harness<'_, Moonglow>) {
    let user = mg_testkit::scratch_dir("screens-talk-user");
    std::fs::create_dir_all(user.join("tlk")).unwrap();
    h.state_mut().install.as_mut().unwrap().user_dir = Some(user);
}

/// The module's own talk table for the pictures (M4's U17): `mg_board`, 40
/// lines of our own, some with a sound, two empty, saved in a scratch
/// folder and open in the editor as the table the module names (as one
/// found in the user folder's tlk is).
fn board_own_talk(h: &mut Harness<'_, Moonglow>) {
    use mg_module::talk::{Line, Table};
    let dir = mg_testkit::scratch_dir("screens-talk-own");
    let mut t = Table::create("mg_board", &dir, mg_core::Language::ENGLISH, false);
    for n in 0..40 {
        let (text, sound) = match n {
            12 | 13 => (String::new(), String::new()),
            n if n % 3 == 0 => {
                (format!("The watch asks for line {n}, <FirstName>."), format!("vs_watch_{n:03}"))
            }
            n => (
                format!("Line {n} of the harbor's talk: the gulls, the tide and the ropes."),
                String::new(),
            ),
        };
        let line = Line {
            text,
            feminine: None,
            sound_length: if sound.is_empty() { 0.0 } else { 2.5 },
            sound,
        };
        t.add_line(&line).unwrap();
    }
    let ws = h.state_mut().ws.as_mut().unwrap();
    let mut info = ws.module.info().unwrap();
    info.root.set("Mod_CustomTlk", mg_gff::Value::String(b"mg_board".to_vec()));
    ws.module.set_info(&info).unwrap();
    t.save().unwrap();
    h.state_mut().talk = Some(t);
}

/// The talk table editor beside the Talk board (M4's U17, `talk-*`): the
/// module's own table As Tabs at 1600 and at 1280, floating (a window in
/// a screen of 1920 by 1080, and in one of 1280 by 720), and a module with
/// no talk table of its own.
#[test]
#[ignore]
fn talk_panels() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let tab = mg_ui::Tab::TalkTable;
    for (name, size) in [("talk-own", 1600.0), ("talk-1280", 1280.0)] {
        let mut h = board_window(&root, egui::vec2(size, 900.0));
        board_own_talk(&mut h);
        board_front(&mut h, &tab);
        h.state_mut().talk_view.go_to_line(7);
        h.run_steps(10);
        shoot(&mut h, &dir, name);
    }
    let sizes = [
        ("talk-floating", egui::vec2(1920.0, 1080.0)),
        ("talk-floating-720", egui::vec2(1280.0, 720.0)),
    ];
    for (name, size) in sizes {
        let mut h = shell_with_area(&root, size);
        board_own_talk(&mut h);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        frames_until(&mut h, "the talk table drawn", |h| h.state().tab_rect(&tab).is_some());
        h.state_mut().talk_view.go_to_line(7);
        h.run_steps(10);
        shoot(&mut h, &dir, name);
    }
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_user_folder(&mut h);
    board_front(&mut h, &tab);
    h.run_steps(10);
    shoot(&mut h, &dir, "talk-no-table");
}

/// A floating editor of panes at its first size in a 1280 by 720 screen
/// (the coordinator's ruling at M4's U17 review: clipped to the main
/// window, not to the room between the docks): a 2DA's (spells.2da) and
/// a conversation's (Faribeth's) windows, `table-floating-720` and
/// `conversation-floating-720` (the talk table's is `talk_panels`').
#[test]
#[ignore]
fn floating_first_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    {
        let mut h = shell_with_area(&root, egui::vec2(1280.0, 720.0));
        let id = board_spells(&mut h);
        let tab = mg_ui::Tab::Table(id);
        frames_until(&mut h, "the table drawn", |h| h.state().tab_rect(&tab).is_some());
        h.run_steps(10);
        shoot(&mut h, &dir, "table-floating-720");
    }
    let mut h = shell_with_area(&root, egui::vec2(1280.0, 720.0));
    let key = ResKey::parse("m1q1faribeth", ResType::DLG).unwrap();
    let tab = mg_ui::Tab::Dialog(key);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    frames_until(&mut h, "the conversation drawn", |h| h.state().tab_rect(&tab).is_some());
    h.run_steps(10);
    shoot(&mut h, &dir, "conversation-floating-720");
}

/// Nui.png: the NUI designer As Tabs on `crier.jui` (mg-nui's test
/// window, put in the module: Chapter1 has none), as the board draws it
/// (M4's U19): the design beside its source group, Checks in the Bottom
/// Dock with its warning, Send's bound Enabled shown in Property Binding.
#[test]
#[ignore]
fn board_nui() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-nui/tests/data");
    let key = ResKey::parse("crier", ResType::JUI).unwrap();
    let jui = std::fs::read(data.join("crier.jui")).unwrap();
    h.state_mut().ws.as_mut().unwrap().module.set(key, jui);
    // (With its settings, the board's three binds: M4's U18.)
    let txt = std::fs::read(data.join("crier.txt")).unwrap();
    let settings = ResKey::parse("crier", ResType::TXT).unwrap();
    h.state_mut().ws.as_mut().unwrap().module.set(settings, txt);
    board_front(&mut h, &mg_ui::Tab::Nui(key));
    board_nui_as_drawn(&mut h, key);
    shoot(&mut h, &board_dir(), "board_nui");
}

/// The NUI board's state (M4's U19) of the crier open in its designer:
/// the board's third control, a text input whose value no bind keeps (the
/// checks' one warning), put in; the design group on the Design page in the
/// Editor view beside the source group (View › Layout › Split source) on
/// JUI Source; Button · Send chosen in Layers, its Behavior opened and its
/// Enabled's bind chip clicked (Property Binding on Enabled); Checks in
/// front in the Bottom Dock by its Status Bar switch.
fn board_nui_as_drawn(h: &mut Harness<'static, Moonglow>, key: ResKey) {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let mut window: serde_json::Value = mg_nui::parse(ws.module.get(&key).unwrap()).unwrap();
    let enter = serde_json::json!({"type": "textedit", "label": "Enter text", "value": "",
        "max": 100, "multiline": false, "height": 34.0});
    window["root"]["children"].as_array_mut().unwrap().insert(2, enter);
    ws.module.set(key, serde_json::to_vec_pretty(&window).unwrap());
    h.run_steps(3);
    if let Some(send) = h.query_all_by_label("Button · Send").next() {
        send.click();
    }
    h.run_steps(5);
    h.state_mut().actions.push(mg_ui::Action::NuiSource(key, true));
    h.run_steps(5);
    // (Its Event Script… opens crier_e.nss beside it in its group, the
    // board's strip; the source brought forward again.)
    if let Some(event) = h.query_all_by_label(mg_ui::nui_names::EVENT_SCRIPT).next() {
        event.click();
    }
    h.run_steps(5);
    h.state_mut().actions.push(mg_ui::Action::NuiSource(key, true));
    h.run_steps(5);
    for name in ["Behavior", "Bound to can_send", "Checks"] {
        if let Some(node) = h.query_all_by_label(name).next() {
            node.click();
        }
        h.run_steps(5);
    }
    // (Properties left at their top, as the chip's click leaves them:
    // Property Binding on Enabled and Content in sight, U30's #6. A scroll
    // to the chip had taken both out of sight.)
    // (A press on the design, Send's place: the design the editor in front,
    // its hints in the Status Bar as the board draws them.)
    if let Some(send) = h.query_all_by_label("Canvas Button · Send").next() {
        send.click();
    }
    h.run_steps(5);
}

/// The NUI designer's pages and panels (M4's U18; the NUI board): the
/// crier (`crates/mg-nui/tests/data`) As Tabs at 1600 on each page
/// (`nui-design`, `nui-bindings`, `nui-events`, `nui-images`), its View
/// popover open (`nui-view`), Preview only and Split source with the docks
/// (`nui-preview-only`, `nui-split`: the source group, M4's U19, and
/// `nui-split-settings` on Binding JSON), Clean view (`nui-clean`), the
/// Right Dock at its least (`nui-280`), at 1280 (`nui-1280`: the Right Dock's one
/// bar), in a window of 1000 whose editor is under 760 points
/// (`nui-narrow`: Properties a panel, not a menu), and floating in a
/// screen of 1600 by 900 and of 1280 by 720 (`nui-floating`,
/// `nui-floating-720`, and each with its source group, `-source`), Button
/// · Send chosen.
#[test]
#[ignore]
fn nui_panels() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mg-nui/tests/data");
    let key = ResKey::parse("crier", ResType::JUI).unwrap();
    let tab = mg_ui::Tab::Nui(key);
    let crier = |h: &mut Harness<'static, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.module.set(key, std::fs::read(data.join("crier.jui")).unwrap());
        let settings = ResKey::parse("crier", ResType::TXT).unwrap();
        ws.module.set(settings, std::fs::read(data.join("crier.txt")).unwrap());
    };
    // (Its row in Layers, or on the canvas where Layers are folded away.)
    let send = |h: &mut Harness<'static, Moonglow>| {
        h.run_steps(3);
        match h.query_all_by_label("Button · Send").next() {
            Some(row) => row.click(),
            None => h.get_by_label("Canvas Button · Send").click(),
        }
        h.run_steps(10);
    };
    let page = |h: &mut Harness<'static, Moonglow>, name: &str| {
        let header = h.get_by_label(mg_ui::nui_names::NUI_HEADER);
        header.get_by_label(mg_ui::nui_names::PAGE).get_by_label(name).click();
        h.run_steps(10);
    };
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    crier(&mut h);
    board_front(&mut h, &tab);
    send(&mut h);
    shoot(&mut h, &dir, "nui-design");
    for (name, shot) in [
        ("Bindings", "nui-bindings"),
        ("Events & Variants", "nui-events"),
        ("Images", "nui-images"),
    ] {
        page(&mut h, name);
        shoot(&mut h, &dir, shot);
    }
    page(&mut h, "Design");
    h.get_by_label(mg_ui::nui_names::NUI_HEADER).get_by_label(mg_ui::nui_names::VIEW).click();
    h.run_steps(10);
    shoot(&mut h, &dir, "nui-view");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // (Preview only and Split source, the docks kept: the fix round; Split
    // source the source group, on each of its switch's positions, M4's U19.)
    for (layout, shot) in [("Preview only", "nui-preview-only"), ("Split source", "nui-split")] {
        nui_view(&mut h, "Layout", Some(layout));
        h.run_steps(10);
        shoot(&mut h, &dir, shot);
    }
    let header = h.get_by_label(mg_ui::nui_names::SOURCE_HEADER);
    header.get_by_label(mg_ui::nui_names::BINDING_JSON).click();
    h.run_steps(10);
    shoot(&mut h, &dir, "nui-split-settings");
    nui_view(&mut h, "Layout", Some("Editor"));
    h.run_steps(3);
    // (Clean view: the window alone, the corners' words and zoom kept.)
    nui_view(&mut h, "Clean view", None);
    h.run_steps(10);
    shoot(&mut h, &dir, "nui-clean");
    nui_view(&mut h, "Clean view", None);
    h.run_steps(3);
    // (The Right Dock at its least, 280: every panel fits it.)
    h.state_mut().settings.right_dock_width = Some(280);
    h.run_steps(10);
    shoot(&mut h, &dir, "nui-280");
    for (name, width) in [("nui-1280", 1280.0), ("nui-narrow", 1000.0)] {
        let mut h = board_window(&root, egui::vec2(width, 900.0));
        crier(&mut h);
        board_front(&mut h, &tab);
        send(&mut h);
        // (Narrow: Properties chosen on the Right Dock's one bar.)
        let tab =
            |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Tab;
        let found = h.query_all_by_label("Properties").find(tab).is_some();
        if found {
            h.query_all_by_label("Properties").find(tab).unwrap().click();
            h.run_steps(10);
        }
        shoot(&mut h, &dir, name);
    }
    let sizes = [
        ("nui-floating", egui::vec2(1600.0, 900.0)),
        ("nui-floating-720", egui::vec2(1280.0, 720.0)),
    ];
    for (name, size) in sizes {
        let mut h = shell_with_area(&root, size);
        crier(&mut h);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        frames_until(&mut h, "the designer drawn", |h| h.state().tab_rect(&tab).is_some());
        send(&mut h);
        shoot(&mut h, &dir, name);
        // (Its source group beside it in its window, M4's U19: as View ›
        // Layout › Split source opens it; the area under it keeps drawing.)
        h.state_mut().actions.push(mg_ui::Action::NuiSource(key, true));
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("{name}-source"));
    }
}

/// Tileset editor in docked tabs on `tcn01.set`, Tiles page, tile 16
/// selected with Right Dock Preview/Textures and Left Dock Outliner.
#[test]
#[ignore]
fn board_tileset() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let scratch = mg_testkit::scratch_dir("screens-board-tileset");
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let set = {
        let game = h.state().game.as_deref().unwrap();
        game.resman.get_named("tcn01", ResType::SET).unwrap().into_owned()
    };
    let path = scratch.join("tcn01.set");
    std::fs::write(&path, set).unwrap();
    mg_ui::tileset_view::open_path(h.state_mut(), path);
    frames_until(&mut h, "the tileset open", |h| !h.state().tilesets.is_empty());
    h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
    h.state_mut().tilesets[0].tile = Some(16);
    // (Changed, as the board's "tcn01.set (modified)": a field off the
    // Tiles page.)
    h.state_mut().tilesets[0].change(|f| f.set("GENERAL", "SelectorHeight", "6"));
    h.run_steps(10);
    shoot(&mut h, &board_dir(), "board_tileset");
}

/// The tileset editor and Problems (M4's U20), beside `board_tileset`, in
/// the boards' window (a copy of the game's tcn01, tile 16 chosen): each
/// page (`tileset-general`, `tileset-terrain`, `tileset-rules`,
/// `tileset-groups`); Problems open with nothing in it
/// (`tileset-problems-empty`) and with Check's findings
/// (`tileset-problems`: tile 17's model renamed to one nowhere, group 0's
/// first tile -1); the window at 1280 (`tileset-1280`) and in the narrow
/// layout (`tileset-narrow`, 1000); floating at 1600 by 900 and 1280 by 720
/// (`tileset-floating`, `tileset-floating-720`); the game's tcn01.set only
/// looked at, in the resource view (`tileset-read-only`).
#[test]
#[ignore]
fn tileset_panels() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let scratch = mg_testkit::scratch_dir("screens-tileset-panels");
    let tcn = {
        let install = GameInstall::new(&root, None, "en");
        let game = mg_resman::ResMan::for_game(&install).unwrap();
        game.get(&ResKey::parse("tcn01", ResType::SET).unwrap()).unwrap().into_owned()
    };
    let open = |h: &mut Harness<'static, Moonglow>, text: &[u8], name: &str| {
        let path = scratch.join(name);
        std::fs::write(&path, text).unwrap();
        mg_ui::tileset_view::open_path(h.state_mut(), path);
        frames_until(h, "the tileset open", |h| !h.state().tilesets.is_empty());
        let id = h.state().tilesets[0].id;
        frames_until(h, "the tileset drawn", |h| {
            h.state().tab_rect(&mg_ui::Tab::Tileset(id)).is_some()
        });
        h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
        h.state_mut().tilesets[0].tile = Some(16);
        h.run_steps(10);
    };
    let page = |h: &mut Harness<'static, Moonglow>, page: mg_ui::tileset_view::Page| {
        h.state_mut().tilesets[0].page = page;
        h.run_steps(10);
    };
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        open(&mut h, &tcn, "tcn01.set");
        use mg_ui::tileset_view::Page;
        for (p, shot) in [
            (Page::General, "tileset-general"),
            (Page::Terrain, "tileset-terrain"),
            (Page::Rules, "tileset-rules"),
            (Page::Groups, "tileset-groups"),
        ] {
            page(&mut h, p);
            shoot(&mut h, &dir, shot);
        }
        page(&mut h, Page::Tiles);
        h.get_by_label("Status Bar").get_by_label("Problems").click();
        h.run_steps(10);
        shoot(&mut h, &dir, "tileset-problems-empty");
        // Check's findings: a model nowhere and a group's first tile -1.
        let mut text = String::from_utf8_lossy(&tcn).into_owned();
        let model = mg_set::Tileset::parse(&tcn, mg_core::Codepage::default()).unwrap().tiles[17]
            .model
            .clone();
        text = text.replacen(&format!("Model={model}"), "Model=tcn01_zz17", 1);
        let group = text.find("[GROUP0]").unwrap();
        let tile0 = group + text[group..].find("Tile0=").unwrap();
        let end = tile0 + text[tile0..].find("\r\n").unwrap();
        text.replace_range(tile0..end, "Tile0=-1");
        h.state_mut().tilesets[0].change(|f| *f = mg_set::edit::SetFile::parse(&text));
        h.run_steps(5);
        h.get_by_label(mg_ui::tileset_view::TILESET_HEADER)
            .get_by_label(mg_ui::tileset_view::CHECK)
            .click();
        h.run_steps(10);
        shoot(&mut h, &dir, "tileset-problems");
        // A stale set beside a current one (U20's review): a second copy
        // checked, the first changed since its Check.
        let first = h.state().tilesets[0].id;
        let two = scratch.join("tcn02.set");
        std::fs::write(&two, text.as_bytes()).unwrap();
        mg_ui::tileset_view::open_path(h.state_mut(), two);
        h.run_steps(10);
        h.get_by_label(mg_ui::tileset_view::TILESET_HEADER)
            .get_by_label(mg_ui::tileset_view::CHECK)
            .click();
        h.run_steps(10);
        if let Some(d) = h.state_mut().tilesets.iter_mut().find(|d| d.id == first) {
            d.change(|f| f.set("TILE16", "PathNode", "Q"));
        }
        h.run_steps(10);
        shoot(&mut h, &dir, "tileset-problems-stale");
    }
    // A hole chosen: tile 20 with no model.
    let mut hole = String::from_utf8_lossy(&tcn).into_owned();
    let model20 =
        mg_set::Tileset::parse(&tcn, mg_core::Codepage::default()).unwrap().tiles[20].model.clone();
    hole = hole.replacen(&format!("Model={model20}\r\n"), "", 1);
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        open(&mut h, hole.as_bytes(), "tcn01.set");
        h.state_mut().tilesets[0].tile = Some(20);
        h.run_steps(10);
        shoot(&mut h, &dir, "tileset-hole");
    }
    // The Preview's 3D view drawn, paused (a window tall enough for it
    // under the diagram).
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 1400.0));
        open(&mut h, &tcn, "tcn01.set");
        h.run_steps(20);
        shoot(&mut h, &dir, "tileset-3d-paused");
    }
    for (shot, width) in [("tileset-1280", 1280.0), ("tileset-narrow", 1000.0)] {
        let mut h = board_window(&root, egui::vec2(width, 900.0));
        open(&mut h, &tcn, "tcn01.set");
        shoot(&mut h, &dir, shot);
    }
    for (shot, size) in [
        ("tileset-floating", egui::vec2(1600.0, 900.0)),
        ("tileset-floating-720", egui::vec2(1280.0, 720.0)),
    ] {
        let mut h = board_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
        open(&mut h, &tcn, "tcn01.set");
        rest_pointer(&mut h);
        shoot(&mut h, &dir, shot);
    }
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let key = ResKey::parse("tcn01", ResType::SET).unwrap();
    board_front(&mut h, &mg_ui::Tab::Resource(key));
    shoot(&mut h, &dir, "tileset-read-only");
}

/// Hak editor in docked tabs on `id_resources.hak` filtered to `.mdl`,
/// with Left Dock Outliner by type and Right Dock Preview/Details panels.
#[test]
#[ignore]
fn board_hak() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    hak_as_the_board(&mut h, &root);
    shoot(&mut h, &board_dir(), "board_hak");
}

/// A double click on the row named `name` in the hak's list (the
/// editor's, a row's size, left of the Right Dock: not the module tree's
/// or a panel's).
fn hak_row_double_click(h: &mut Harness<'_, Moonglow>, name: &str) {
    let width = h.ctx.content_rect().width();
    let at = h
        .query_all_by_label(name)
        .map(|n| n.rect())
        .find(|r| r.width() >= 100.0 && r.height() <= 30.0 && r.center().x < width * 0.8)
        .unwrap_or_else(|| panic!("no row {name}"))
        .center();
    h.hover_at(at);
    h.run_steps(1);
    let now = h.ctx.input(|i| i.time);
    h.input_mut().time = Some(now + 1.0);
    h.run_steps(1);
    h.input_mut().time = None;
    let button = egui::PointerButton::Primary;
    for pressed in [true, false, true, false] {
        let modifiers = egui::Modifiers::NONE;
        h.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers,
        });
    }
    h.run_steps(2);
}

/// Hak.png's state: `id_resources.hak` opened (the game's: its notice),
/// a file added to it (the board's `mg_chair.mdl`, 5 bytes, its Source
/// filled, the tab's modified dot), its models found by ".mdl",
/// `c_masterius.mdl` viewed and three models selected. Its id.
fn hak_as_the_board(h: &mut Harness<'static, Moonglow>, root: &std::path::Path) -> u32 {
    let id = mg_ui::hak_view::open_at(h.state_mut(), &root.join("data/hk/id_resources.hak"))
        .expect("the game's hak");
    frames_until(h, "the hak drawn", |h| h.state().tab_rect(&mg_ui::Tab::Hak(id)).is_some());
    let scratch = mg_testkit::scratch_dir("screens-hak-work");
    let chair = scratch.join("mg_chair.mdl");
    std::fs::write(&chair, b"chair").unwrap();
    let key = |n: &str| ResKey::parse(n, ResType::MDL).unwrap();
    {
        let doc = h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap();
        doc.hak.add_files(&[chair]);
        doc.filter = "c_masterius".into();
    }
    h.run_steps(10);
    hak_row_double_click(h, "c_masterius.mdl");
    {
        let doc = h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap();
        doc.filter = ".mdl".into();
        doc.selected = [key("c_masterius"), key("c_mohrg125"), key("c_mum_125")].into();
    }
    h.run_steps(20);
    pictures_made(h);
    // (The pointer over the table, as the board's hints say.)
    let middle = h.ctx.content_rect().center();
    h.hover_at(middle);
    h.run_steps(5);
    id
}

/// The hak editor beside the boards (M4's U21): a texture viewed; the hak
/// at 1280 and in the narrow layout (1000); floating at 1600 by 900 and
/// 1280 by 720, each in Hak.png's state ([`hak_as_the_board`]).
#[test]
#[ignore]
fn hak_editor_boards() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-hak");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    let id = hak_as_the_board(&mut h, &root);
    h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap().filter = ".tga".into();
    h.run_steps(10);
    let first = (h.state().haks.iter().find(|d| d.id == id).unwrap().hak.items().iter())
        .map(|i| i.key)
        .filter(|k| k.restype == ResType::TGA)
        .min_by_key(|k| k.to_string())
        .expect("a texture in the hak");
    hak_row_double_click(&mut h, &first.to_string());
    h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap().selected = [first].into();
    h.run_steps(10);
    rest_pointer(&mut h);
    shoot(&mut h, &dir, "hak-texture");
    for (shot, width) in [("hak-1280", 1280.0), ("hak-narrow", 1000.0)] {
        let mut h = board_window(&root, egui::vec2(width, 900.0));
        hak_as_the_board(&mut h, &root);
        shoot(&mut h, &dir, shot);
    }
    for (shot, size) in [
        ("hak-floating", egui::vec2(1600.0, 900.0)),
        ("hak-floating-720", egui::vec2(1280.0, 720.0)),
    ] {
        let mut h = board_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
        hak_as_the_board(&mut h, &root);
        shoot(&mut h, &dir, shot);
    }
}

/// Resource viewer in docked tabs with `nw_chicken.utc` open read-only
/// and the Left Dock's Resources panel filtered to `nw_c`.
#[test]
#[ignore]
fn board_resource() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let size = egui::vec2(1600.0, 900.0);
    let mut h = board_window(&root, size);
    resources_chicken(&mut h, size, None);
    // (Scrolled to SkillList and its FeatList and ClassList open, as the
    // board's: M4's U23.)
    gff_scrolled_to(&mut h, "SkillList");
    chicken_lists_opened(&mut h);
    // (No log line, as the board's Status Bar: its hints whole, Ctrl + F
    // Find last.)
    h.state_mut().log.clear();
    resource_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_resource");
}

/// Journal.png: the module's journal As Tabs, its first category open
/// and its third entry chosen, and the fourth category open below it as
/// the board's second ("Aldo and Hector" in Chapter1), its Entry and
/// Category panels in the Right Dock (M4's U22).
#[test]
#[ignore]
fn board_journal() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &mg_ui::Tab::Journal);
    {
        let view = &mut h.state_mut().journal_view;
        view.open.insert(0);
        view.open.insert(3);
        view.selected = Some(mg_ui::journal_view::Node::Entry(0, 2));
    }
    h.run_steps(10);
    rest_over_the_tree(&mut h, 4);
    shoot(&mut h, &board_dir(), "board_journal");
}

/// Factions.png: the faction editor As Tabs, Advanced, Victim (Danger)
/// toward Hostile chosen, its Faction, Reaction and Reactions panels in
/// the Right Dock and its factions in the Outliner (M4's U22).
#[test]
#[ignore]
fn board_factions() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &mg_ui::Tab::Factions);
    choose_victim(&mut h, true);
    shoot(&mut h, &board_dir(), "board_factions");
}

/// The faction editor in front Advanced (or Basic), the cell of Victim
/// (Danger) toward Hostile chosen, as the board has it.
fn choose_victim(h: &mut Harness<'_, Moonglow>, advanced: bool) {
    let factions = mg_module::factions::Factions::of_module(&h.state().ws.as_ref().unwrap().module);
    let victim = factions.factions.iter().position(|f| f.name == "Victim (Danger)");
    let view = &mut h.state_mut().faction_view;
    view.advanced = advanced;
    view.selected = victim.map_or(1, |v| v as u32);
    view.target = 1;
    h.run_steps(5);
    // (Over a cell, as the board's Status Bar has a cell's hints (Click,
    // Drag, Double Click), at its left end, clear of its number, which is
    // at its right: Merchant's row, Aribeth's column, away from the cell
    // chosen. Basic: at rest, the board's Basic having no hints.)
    // (The harness keeps no AccessKit boxes here: placed in the pane, under
    // its tab bar (28) and the header (34), the matrix's margin (6) and
    // the column headers (22 and a gap of 4); the row headers 8 and 136
    // wide and a gap of 4; cells 56 by 22 with gaps of 4.)
    // (The Outliner scrolled as the board's: Fenthick its first row in
    // sight, Victim (Danger) chosen in its middle.)
    if let Some(list) = h.state().left_dock_rect() {
        h.hover_at(egui::pos2(list.center().x, list.bottom() - 60.0));
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -6.0 * 22.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(10);
    }
    // (No cell's tip over the matrix in the picture: the board shows none.)
    h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 1.0e6);
    match pane_of(h, &mg_ui::Tab::Factions).filter(|_| advanced) {
        Some(r) => {
            let cells = r.min + egui::vec2(8.0 + 136.0 + 4.0, 28.0 + 34.0 + 6.0 + 22.0 + 4.0);
            h.hover_at(cells + egui::vec2(5.0 * 60.0 + 4.0, 2.0 * 26.0 + 2.0));
        }
        None => no_pointer(h),
    }
    h.run_steps(3);
}

/// No pointer in the picture (it left the window): where the board shows
/// no hints of the pointer's, it draws over nothing.
fn no_pointer(h: &mut Harness<'_, Moonglow>) {
    h.event(egui::Event::PointerGone);
    h.run_steps(3);
}

/// The pointer resting in the journal's tree, over its chosen row `row`
/// (Root the 0th; lit already, so nothing else is): the board's Status Bar
/// has the tree's hints.
fn rest_over_the_tree(h: &mut Harness<'_, Moonglow>, row: usize) {
    // (Placed in the pane: under its tab bar (28) and the header (34), the
    // tree's margin (6) and rows of 22; where it draws over none of the
    // row's words: an entry's indent, left of its ID, or past a
    // category's words at the row's right end (its arrow, in its indent,
    // has a tip). No tip over the tree: the board shows none.)
    h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 1.0e6);
    let y = 28.0 + 34.0 + 6.0 + 22.0 * row as f32 + 2.0;
    let entry =
        matches!(h.state().journal_view.selected, Some(mg_ui::journal_view::Node::Entry(..)));
    match pane_of(h, &mg_ui::Tab::Journal) {
        Some(r) if entry => h.hover_at(egui::pos2(r.left() + 12.0, r.top() + y)),
        Some(r) => h.hover_at(egui::pos2(r.right() - 40.0, r.top() + y)),
        None => no_pointer(h),
    }
    h.run_steps(3);
}

/// The pane `tab` is drawn in (its tab bar and body).
fn pane_of(h: &Harness<'_, Moonglow>, tab: &mg_ui::Tab) -> Option<egui::Rect> {
    let app = h.state();
    app.dock.iter_leaves().find(|(_, leaf)| leaf.tabs.contains(tab)).map(|(_, leaf)| leaf.rect)
}

/// `tab` opened and drawn (docked, the active editor; or floating, in a
/// window of its own).
fn board_tab(h: &mut Harness<'_, Moonglow>, tab: &mg_ui::Tab) {
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    frames_until(h, "the tab drawn", |h| h.state().tab_rect(tab).is_some());
    h.run_steps(5);
}

/// Journal.png's state: the journal in front, its first category open and
/// its third entry chosen (`entry`), or the category itself.
fn journal_as_the_board(h: &mut Harness<'static, Moonglow>, entry: bool) {
    board_tab(h, &mg_ui::Tab::Journal);
    {
        let view = &mut h.state_mut().journal_view;
        view.open.insert(0);
        view.selected = Some(match entry {
            true => mg_ui::journal_view::Node::Entry(0, 2),
            false => mg_ui::journal_view::Node::Category(0),
        });
    }
    h.run_steps(10);
    rest_over_the_tree(h, if entry { 4 } else { 1 });
}

/// Factions.png's state: the faction editor in front, Advanced (or Basic),
/// Victim (Danger) chosen.
fn factions_as_the_board(h: &mut Harness<'static, Moonglow>, advanced: bool) {
    board_tab(h, &mg_ui::Tab::Factions);
    choose_victim(h, advanced);
}

/// The journal and the faction editor beside their boards (M4's U22): an
/// entry and a category chosen; Basic and Advanced; each at 1280 and in the
/// narrow layout (1000), and floating at 1600 by 900 and 1280 by 720.
#[test]
#[ignore]
fn journal_and_faction_boards() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-journal-factions");
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        journal_as_the_board(&mut h, false);
        shoot(&mut h, &dir, "journal-category");
    }
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        factions_as_the_board(&mut h, false);
        shoot(&mut h, &dir, "factions-basic");
    }
    for (shot, width) in [("1280", 1280.0), ("narrow", 1000.0)] {
        {
            let mut h = board_window(&root, egui::vec2(width, 900.0));
            journal_as_the_board(&mut h, true);
            shoot(&mut h, &dir, &format!("journal-{shot}"));
        }
        let mut h = board_window(&root, egui::vec2(width, 900.0));
        factions_as_the_board(&mut h, true);
        shoot(&mut h, &dir, &format!("factions-{shot}"));
    }
    for (shot, size) in
        [("floating", egui::vec2(1600.0, 900.0)), ("floating-720", egui::vec2(1280.0, 720.0))]
    {
        {
            let mut h = board_window(&root, size);
            h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
            journal_as_the_board(&mut h, true);
            shoot(&mut h, &dir, &format!("journal-{shot}"));
        }
        let mut h = board_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
        factions_as_the_board(&mut h, true);
        shoot(&mut h, &dir, &format!("factions-{shot}"));
    }
}

/// The faults U22's review found, where a picture shows them fixed: PC
/// chosen from the Outliner in Advanced (no cell ringed, the panels'
/// notes), and Basic's hint over a chart row's name (Click alone).
/// (Reactions reaching its foot, the board's panels and a floating window
/// clear of the strip are in `board_factions`, `board_journal` and
/// `journal_and_faction_boards`' `factions-floating-720`.)
#[test]
#[ignore]
fn faction_editor_review_fixes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens-journal-factions");
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        board_front(&mut h, &mg_ui::Tab::Factions);
        choose_victim(&mut h, true);
        h.state_mut().faction_view.selected = 0;
        h.state_mut().faction_view.full_detail = true;
        h.run_steps(5);
        no_pointer(&mut h);
        shoot(&mut h, &dir, "fix-pc-chosen");
    }
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &mg_ui::Tab::Factions);
    choose_victim(&mut h, false);
    // (Over Commoner's name in the chart, left of its slider: under the
    // tab bar (28), the header (34), the chart's heading and two rows.)
    if let Some(r) = pane_of(&h, &mg_ui::Tab::Factions) {
        h.hover_at(r.min + egui::vec2(60.0, 28.0 + 34.0 + 30.0 + 2.0 * 26.0 + 8.0));
    }
    h.run_steps(5);
    shoot(&mut h, &dir, "fix-basic-name-hint");
}

/// Options.png: Tools › Options As Tabs, on General: the page list with
/// icons, the General page in three columns, OK and Cancel at the
/// header's right end (M4's U23; before it one column with Toolbar
/// buttons among it and OK and Cancel at the foot).
#[test]
#[ignore]
fn board_options() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    // (The board's tabs: the area, a script and Options, no creature.)
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![board_utc_tab()]));
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    frames_until(&mut h, "Options in front", |h| {
        h.state().active_editor() == Some(&mg_ui::Tab::Options)
    });
    h.run_steps(3);
    apart(&h, "General").click();
    h.run_steps(5);
    // (The module tree from its top, as the board's; no log line. Scripts
    // stays open: the tree shows the script's tab, as Options › General
    // has it, which the board's leaves folded.)
    h.event(egui::Event::PointerMoved(egui::pos2(130.0, 300.0)));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Page,
        delta: egui::vec2(0.0, 20.0),
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
    });
    h.run_steps(10);
    h.state_mut().log.clear();
    options_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_options");
}

/// The pointer over Options, where nothing shows under it (the board's
/// hints need it there: Enter OK): in the page list's room under its rows.
fn options_pointer(h: &mut Harness<'_, Moonglow>) {
    // (Under the page list's last row, in the list's empty room.)
    let rows = h.query_all_by_label("Updates").map(|n| n.rect());
    let list = rows.max_by(|a, b| a.left().total_cmp(&b.left())).expect("the page list");
    h.hover_at(egui::pos2(list.center().x, list.bottom() + 120.0));
    h.run_steps(5);
}

/// Options' ten pages, each as it opens beside the boards' tabs As Tabs
/// (`options-<page>`), then General at 1280 and in the narrow layout
/// (1000), and floating at 1600 by 900 and 1280 by 720 (M4's U23).
#[test]
#[ignore]
fn options_pages() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("u23");
    std::fs::create_dir_all(&dir).unwrap();
    let open = |h: &mut Harness<'static, Moonglow>, page: &str| {
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        frames_until(h, "Options drawn", |h| h.state().tab_rect(&mg_ui::Tab::Options).is_some());
        h.run_steps(3);
        apart(h, page).click();
        h.run_steps(5);
        options_pointer(h);
    };
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    for page in [
        "Folders",
        "Area",
        "General",
        "Script Editor",
        "Conversation Editor",
        "Sounds",
        "Verify",
        "Language",
        "Keyboard",
        "Updates",
    ] {
        open(&mut h, page);
        shoot(&mut h, &dir, &format!("options-{}", page.to_lowercase().replace(' ', "-")));
    }
    for (shot, size, floating) in [
        ("options-1280", egui::vec2(1280.0, 900.0), false),
        ("options-narrow", egui::vec2(1000.0, 900.0), false),
        ("options-floating", egui::vec2(1600.0, 900.0), true),
        ("options-floating-720", egui::vec2(1280.0, 720.0), true),
    ] {
        let mut h = board_window(&root, size);
        if floating {
            h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
        }
        open(&mut h, "General");
        shoot(&mut h, &dir, shot);
    }
}

/// The read-only tab beside the Resources panel (M4's U23): the chicken's
/// GFF with FeatList and ClassList opened (`resource-gff`), a 2DA, a
/// script, a text and a picture of the game's; then the chicken at 1280,
/// in the narrow layout (1000, and 760 by 700), and floating at 1600 by 900 and 1280 by
/// 720. The pointer over the panel's count, as the board's hints need.
#[test]
#[ignore]
fn resource_kinds() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("u23");
    std::fs::create_dir_all(&dir).unwrap();
    let size = egui::vec2(1600.0, 900.0);
    let mut h = board_window(&root, size);
    resources_chicken(&mut h, size, None);
    chicken_lists_opened(&mut h);
    resource_pointer(&mut h);
    shoot(&mut h, &dir, "resource-gff");
    for (shot, name, t) in [
        ("resource-2da", "classes", ResType::TWODA),
        ("resource-script", "nw_c2_default1", ResType::NSS),
        ("resource-text", "tcn01", ResType::SET),
        ("resource-picture", "po_chicken_l", ResType::TGA),
    ] {
        let tab = mg_ui::Tab::Resource(ResKey::parse(name, t).unwrap());
        board_front(&mut h, &tab);
        resource_pointer(&mut h);
        shoot(&mut h, &dir, shot);
    }
    for (shot, size, floating) in [
        ("resource-1280", egui::vec2(1280.0, 900.0), false),
        ("resource-narrow", egui::vec2(1000.0, 900.0), false),
        ("resource-narrow-760", egui::vec2(760.0, 700.0), false),
        ("resource-floating", egui::vec2(1600.0, 900.0), true),
        ("resource-floating-720", egui::vec2(1280.0, 720.0), true),
    ] {
        let mut h = board_window(&root, size);
        if floating {
            h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
        }
        resources_chicken(&mut h, size, None);
        chicken_lists_opened(&mut h);
        resource_pointer(&mut h);
        shoot(&mut h, &dir, shot);
    }
}

/// The read-only GFF view scrolled by the wheel until its row `name` is
/// its top row.
fn gff_scrolled_to(h: &mut Harness<'_, Moonglow>, name: &str) {
    let view = h.state().editor_area_rect().expect("the editor area");
    let row = |h: &Harness<'_, Moonglow>, n: &str| {
        h.query_all_by_label(n).find(|r| view.contains(r.rect().center())).map(|r| r.rect())
    };
    let top = row(h, "Deity").expect("the chicken's first row").top();
    let to = row(h, name).expect("the row in sight").top();
    h.event(egui::Event::PointerMoved(view.center()));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, top - to),
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
    });
    h.run_steps(10);
    let now = row(h, name).expect("still in sight").top();
    assert!((now - top).abs() < 1.0, "{name} at the top: {now} for {top}");
}

/// The chicken's FeatList and ClassList opened, and each one's first
/// item, as the Resources board has them.
fn chicken_lists_opened(h: &mut Harness<'_, Moonglow>) {
    // (Those in sight: a floating window's list may end above ClassList.)
    for list in ["FeatList", "ClassList"] {
        let found = h.query_all_by_label(list).find(|n| n.rect().left() > 265.0);
        if let Some(row) = found {
            row.click();
            h.run_steps(3);
        }
    }
    assert!(h.query_all_by_label("[0]").count() > 0, "a list opened");
    // (Each list's first item opened too.)
    for _ in 0..2 {
        let item = (h.query_all_by_label("[0]"))
            .find(|n| n.accesskit_node().data().is_expanded() == Some(false));
        if let Some(item) = item {
            item.click();
            h.run_steps(3);
        }
    }
}

/// The pointer over the Resources panel just under its count, where
/// nothing shows under it (no tip, no row lit): the panel in use, its
/// hints the Status Bar's.
fn resource_pointer(h: &mut Harness<'_, Moonglow>) {
    let count = h.query_all_by_label_contains(" resources").find(|n| n.rect().left() < 300.0);
    let at = count.map_or(egui::pos2(60.0, 180.0), |n| {
        egui::pos2(n.rect().center().x, n.rect().bottom() + 4.0)
    });
    h.hover_at(at);
    h.run_steps(5);
}

/// Welcome.png: no module open, a module folder and the install's modules
/// in Recent Modules (the board's: `~/Projects/tdod-module`, a path
/// alone, never read), a newer release offered (the board's 4.1.0 against
/// 4.0.0: here the next minor version against this one), the pointer over
/// the first recent row.
#[test]
#[ignore]
fn board_welcome() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = welcome_window(&root, egui::vec2(1600.0, 900.0), "available");
    // (No log line, as the board's Status Bar.)
    h.state_mut().log.clear();
    welcome_pointer(&mut h);
    shoot(&mut h, &board_dir(), "board_welcome");
}

/// The board's recent modules: a module folder, then the install's
/// modules (those it has).
fn welcome_recent(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let modules = [
        "Chapter1",
        "Chapter2",
        "Prelude",
        "Chapter3",
        "Chapter4",
        "Chapter1E",
        "Chapter2E",
        "XP1-Chapter 1",
        "XP2_Chapter1",
    ]
    .iter()
    .map(|m| root.join(format!("data/nwm/{m}.nwm")))
    .filter(|p| p.exists());
    std::iter::once(home.join("Projects/tdod-module")).chain(modules).collect()
}

/// A newer release than this copy: the next minor version.
fn newer_release() -> mg_ui::updates::Release {
    let now = mg_ui::updates::Version::current();
    let version = mg_ui::updates::Version { minor: now.minor + 1, patch: 0, pre: None, ..now };
    mg_ui::updates::Release {
        tag: format!("v{version}"),
        page: format!("https://example.invalid/releases/v{version}"),
        version: version.clone(),
        notes: String::new(),
        // (This copy's package, so that Install Now and Later are offered:
        // never fetched, nothing is clicked.)
        assets: vec![mg_update::Asset {
            name: format!("Moonglow-{}-{}.AppImage", version.file_part(), std::env::consts::ARCH),
            url: "https://example.invalid/package".into(),
            size: Some(61_200_000),
        }],
    }
}

/// The Welcome page with no module, `size`, in the state `case` names:
/// `available` (the board's), `none` (no recent modules), `missing` (a
/// recent path that is no longer there, and one of every kind: a `.mod`,
/// a `.nwm`, a module folder, a nasher project, a long path), `no-game`
/// (no installation found), and the update's states `checking`,
/// `downloading`, `ready`, `failed` and `newest` (nothing to tell).
fn welcome_window(
    root: &std::path::Path,
    size: egui::Vec2,
    case: &str,
) -> Harness<'static, Moonglow> {
    use mg_ui::updates::{GetState, Getting};
    let game = (case != "no-game").then(|| GameInstall::new(root, None, "en"));
    let mut app = Moonglow::new(game, Box::new(NoDialogs::default()));
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    app.settings.recent = match case {
        "none" => Vec::new(),
        "missing" => vec![
            home.join("Projects/gone/castle.mod"),
            root.join("data/nwm/Chapter1.nwm"),
            home.join("Projects/tdod-module"),
            home.join("modules/castle"),
            home.join("modules/castle.mod"),
            home.join(
                "Projects/a very long folder name for a module kept far down/and further \
                 down still/with more folders under it/The Longest Module Name Of All.mod",
            ),
            std::path::PathBuf::from("/srv/nwn/modules/Server Module.MOD"),
        ],
        _ => welcome_recent(root),
    };
    app.settings.hide_log = true;
    // (A copy that installs its updates, as the board's: an AppImage in a
    // scratch folder, a key, and a client that is never asked.)
    let scratch = mg_testkit::scratch_dir("screens-welcome-update");
    let image = scratch.join("Moonglow.AppImage");
    app.updates.kind = mg_update::Kind::AppImage { image, arch: std::env::consts::ARCH.into() };
    app.updates.key = Some(mg_testkit::signing::TestKey::new().public());
    app.updates.http = Some(mg_update::http::from_fn(|_| Err("not asked".into())));
    app.updates.cache = Some(scratch.join("cache"));
    let release = newer_release();
    match case {
        "checking" => app.updates.check_never_answered(),
        "available" | "missing" | "none" | "no-game" => app.updates.notice = Some(release),
        "downloading" => {
            app.updates.notice = Some(release.clone());
            let got =
                Getting::shown(release, true, GetState::Downloading, 18_400_000, Some(61_200_000));
            app.updates.getting = Some(got);
        }
        "ready" => {
            app.updates.notice = Some(release.clone());
            let staged = mg_ui::updates::Staged {
                version: release.version.clone(),
                kind: mg_update::Kind::Other,
                ready: mg_update::Ready::Installed,
            };
            let got = Getting::shown(release, true, GetState::Ready(staged), 0, None);
            app.updates.getting = Some(got);
        }
        "failed" => {
            app.updates.notice = Some(release.clone());
            let why = GetState::Failed("the download stopped".into());
            app.updates.getting = Some(Getting::shown(release, true, why, 0, None));
        }
        _ => {}
    }
    let mut h = Harness::builder()
        .with_size(size)
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(5);
    h
}

/// The pointer over the first recent module's row, as the board has it.
fn welcome_pointer(h: &mut Harness<'_, Moonglow>) {
    let first = h.query_all_by_label_contains("tdod-module").next().map(|n| n.rect().center());
    if let Some(at) = first {
        h.hover_at(at);
    }
    // (The row's hover, without its tooltip over the next rows.)
    h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 3600.0);
    h.run_steps(2);
}

/// M4's U24 fix round: two hundred recent modules at 1280 by 700 with the
/// keys on the fortieth row (past the fold, brought into sight), and the
/// Manual floating over the page's update line at 1400 by 800 (the strip
/// tells it), as `welcome-focus-past-fold` and `welcome-floating-strip`;
/// Welcome split beside the Manual with a recent name holding a newline,
/// as `welcome-split-newline`; and the strip in each of the notice's
/// states, the Manual in front, as `strip-<case>`.
#[test]
#[ignore]
fn u24_fix_welcome() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("u24-fix");
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut h = welcome_window(&root, egui::vec2(1280.0, 700.0), "available");
        h.state_mut().settings.recent = (0..200)
            .map(|i| {
                std::path::PathBuf::from(format!("/srv/nwn/modules/set {i:03}/Module {i:03}.mod"))
            })
            .collect();
        h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 3600.0);
        h.run_steps(3);
        h.get_by_label("Module 000.mod in /srv/nwn/modules/set 000").focus();
        h.run_steps(2);
        for _ in 0..39 {
            h.key_press(egui::Key::Tab);
            h.run_steps(2);
        }
        h.run_steps(20);
        shoot(&mut h, &dir, "welcome-focus-past-fold");
    }
    {
        let mut h = welcome_window(&root, egui::vec2(1400.0, 800.0), "available");
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Floating;
        h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 3600.0);
        h.run_steps(3);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Manual));
        h.run_steps(8);
        shoot(&mut h, &dir, "welcome-floating-strip");
    }
    // The review's probes: Welcome in a split pane beside the manual (the
    // update told once, by the page), a recent module whose name has a
    // newline (cut at it with an ellipsis, one row high).
    {
        let mut h = welcome_window(&root, egui::vec2(1600.0, 900.0), "available");
        h.state_mut().settings.recent = vec![
            std::path::PathBuf::from("/srv/nwn/modules/two\nlines.mod"),
            std::path::PathBuf::from("/srv/nwn/modules/castle.mod"),
        ];
        h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 3600.0);
        h.run_steps(3);
        let path = h.state().dock.find_tab(&mg_ui::Tab::Welcome).expect("the Welcome tab");
        h.state_mut().dock.main_surface_mut().split_right(path.node, 0.5, vec![mg_ui::Tab::Manual]);
        h.run_steps(8);
        shoot(&mut h, &dir, "welcome-split-newline");
    }
    // The strip in each of the notice's states, drawn from `updates::line`
    // as the page's Status is: the Manual in front of Welcome.
    for case in ["available", "checking", "downloading", "ready", "failed"] {
        let mut h = welcome_window(&root, egui::vec2(1280.0, 800.0), case);
        h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 3600.0);
        h.run_steps(3);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Manual));
        h.run_steps(8);
        shoot(&mut h, &dir, &format!("strip-{case}"));
    }
}

/// M4's U24: the Welcome page in each of its states (`welcome_window`'s
/// cases) at 1600 by 900, 1280 by 800 and the narrow layout (1000 by 900,
/// and 760 by 700), and "No area open" in each of its cases (a module
/// with no areas, one with areas and none open), as
/// `welcome-<case>-<size>` and `no-area-<case>-<size>`.
#[test]
#[ignore]
fn u24_welcome() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("u24");
    std::fs::create_dir_all(&dir).unwrap();
    let sizes = [
        ("1600", egui::vec2(1600.0, 900.0)),
        ("1280", egui::vec2(1280.0, 800.0)),
        ("narrow", egui::vec2(1000.0, 900.0)),
        ("narrow-760", egui::vec2(760.0, 700.0)),
    ];
    let cases = [
        "available",
        "none",
        "missing",
        "no-game",
        "checking",
        "downloading",
        "ready",
        "failed",
        "newest",
    ];
    for (name, size) in sizes {
        for case in cases {
            let mut h = welcome_window(&root, size, case);
            welcome_pointer(&mut h);
            shoot(&mut h, &dir, &format!("welcome-{case}-{name}"));
        }
    }
    // "No area open": a module with no areas, and one with areas none of
    // which is open.
    let scratch = mg_testkit::scratch_dir("screens-u24");
    let bare = scratch.join("bare.mod");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.save_as(&mg_module::ModuleLocation::Archive(bare.clone())).unwrap();
    let with_areas = scratch.join("areas.mod");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    for area in ["harbor", "market", "temple"] {
        use mg_schema::{StructExt as _, ifo};
        let key = ResKey::parse(area, ResType::ARE).unwrap();
        m.set(key, mg_gff::Gff::new(*b"ARE ").to_bytes().unwrap());
        let mut a = ifo::MOD_AREA_LIST.new_item();
        a.write(&ifo::mod_area_list::AREA_NAME, mg_core::ResRef::from_str(area).unwrap());
        info.root.items_mut(&ifo::MOD_AREA_LIST).push(a);
    }
    m.set_info(&info).unwrap();
    m.save_as(&mg_module::ModuleLocation::Archive(with_areas.clone())).unwrap();
    for (case, path) in [("no-areas", bare), ("areas", with_areas)] {
        for (name, size) in sizes {
            let mut app = Moonglow::new(
                Some(GameInstall::new(&root, None, "en")),
                Box::new(NoDialogs::default()),
            );
            app.settings.no_last_area = true;
            app.settings.no_reopen_tabs = true;
            app.settings.hide_log = true;
            app.settings.open_editors = mg_ui::OpenEditors::Tabs;
            // (One opened lately: today's page listed it.)
            app.settings.recent_areas = vec![(path.clone(), vec!["market".into()])];
            app.open_module(&path);
            let mut h = Harness::builder()
                .with_size(size)
                .wgpu()
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            themed(&mut h);
            settle(&mut h);
            // (Module Properties opens with the module: closed, the middle
            // is left with nothing open.)
            h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::ModuleProperties));
            settle(&mut h);
            shoot(&mut h, &dir, &format!("no-area-{case}-{name}"));
        }
    }
}

/// The Dialogs sheet's windows, each over Chapter1 in a 1600 by 720
/// window (the size the sheet gives): Rename (`board_dialogs_rename`),
/// Delete from Module (`_delete`), Find and Replace Text (`_find_replace`),
/// Build Module (`_build`), the Area Wizard (`_area_wizard`) and the
/// Creature Wizard's third step (`_creature_wizard`), each with the
/// board's footer row (the kit's footer, M4's U27); Find and Replace Text
/// is Search Results' form since U28, not a window. Not shown: Unsaved
/// Changes, Duplicate Tags, Adjust Location, Resize Area and Recover
/// Unsaved Work, which need a closing, a paste, a placed object's menu or
/// a crash to open.
#[test]
#[ignore]
fn board_dialogs() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let size = egui::vec2(1600.0, 720.0);
    let dlg = ResKey::parse("m1q1faribeth", ResType::DLG).unwrap();
    let opened = |what: &str, open: &dyn Fn(&mut Harness<'_, Moonglow>), name: &str| {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
        h.state_mut().settings.hide_log = true;
        settle(&mut h);
        open(&mut h);
        h.run_steps(5);
        settle(&mut h);
        // (Build Module is its dialog's title and Problems' heading too.)
        assert!(h.query_all_by_label(what).next().is_some(), "{what} open");
        // (The pointer gone from the window: it hovers nothing.)
        h.event(egui::Event::PointerGone);
        settle(&mut h);
        shoot(&mut h, &dir, name);
    };
    opened(
        "Rename",
        &|h: &mut Harness<'_, Moonglow>| {
            h.state_mut().actions.push(mg_ui::Action::RenameDialog(dlg));
        },
        "board_dialogs_rename",
    );
    opened(
        "Delete",
        &|h: &mut Harness<'_, Moonglow>| {
            h.state_mut().actions.push(mg_ui::Action::DeleteDialog(dlg));
        },
        "board_dialogs_delete",
    );
    opened(
        "Replace with",
        &|h: &mut Harness<'_, Moonglow>| {
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::H);
            h.run_steps(2);
            use mg_module::text::TextKind;
            let d = h.state_mut().text_replace.as_mut().unwrap();
            d.find = "M1Q1FAribeth".into();
            d.with = "M1Q1FAribeth2".into();
            // (Tags and ResRefs ticked, as on the board.)
            for k in [TextKind::Tag, TextKind::ResRef] {
                if !d.kinds.contains(&k) {
                    d.kinds.push(k);
                }
            }
            settle(h);
            h.get_by_label("Find").click_accesskit();
            settle(h);
            // (The board's six, the waypoint's tag unticked: "6 strings, 5
            // times".)
            let d = h.state_mut().text_replace.as_mut().unwrap();
            assert_eq!(
                d.hits.len(),
                6,
                "the board's six: {:?}",
                d.hits.iter().map(|h| &h.0.place).collect::<Vec<_>>()
            );
            if let Some(hit) = d.hits.iter_mut().find(|h| h.0.place.contains("waypoint")) {
                hit.1 = false;
            }
            // (M4's U28: its form and strings are Search Results' in the
            // Bottom Dock, made taller there.)
            h.state_mut().settings.bottom_dock_height = Some(360);
            settle(h);
        },
        "board_dialogs_find_replace",
    );
    opened(
        "Build Module",
        &|h: &mut Harness<'_, Moonglow>| {
            // (Unused, Missing Resources, Compile and Advanced Controls
            // ticked, built (in the module's copy in memory: nothing is
            // saved), a result chosen, as on the board.)
            let mut w = mg_ui::build_view::BuildWindow::default();
            (w.unused, w.missing, w.compile, w.advanced) = (true, true, true, true);
            h.state_mut().build = Some(w);
            settle(h);
            h.get_all_by_label("Build").last().unwrap().click_accesskit();
            settle(h);
            // (M4's U28: the results are Problems' in the Bottom Dock; a
            // row of one line among the first chosen, an Unused one where
            // there is one.)
            use mg_ui::problems::Source;
            let set = h.state().problems.of(&Source::Build).expect("built");
            assert!(!set.problems.is_empty(), "built");
            let short = |p: &mg_ui::problems::Problem| p.message.len() < 70;
            let first = set.problems.iter().take(8);
            let at = (first.clone().position(|p| short(p) && p.unused.is_some()))
                .or_else(|| first.clone().position(short));
            h.state_mut().problems.select(Some((Source::Build, at.unwrap_or(0))));
            h.state_mut().settings.bottom_dock_height = Some(300);
            settle(h);
        },
        "board_dialogs_build",
    );
    opened(
        "Area Wizard",
        &|h: &mut Harness<'_, Moonglow>| h.state_mut().actions.push(mg_ui::Action::AreaWizard),
        "board_dialogs_area_wizard",
    );
    let wizard = |h: &mut Harness<'_, Moonglow>| {
        creature_wizard_at(h, 2);
        // (Cleric 2 and Fighter 4 added, Rogue chosen in the list: the
        // board's.)
        let w = h.state_mut().creature_wizard.as_mut().unwrap();
        (w.classes, w.chosen_class) = (vec![(2, 2), (4, 4)], Some(8));
        settle(h);
        assert!(
            h.query_by_label("Remove Cleric").is_some()
                && h.query_by_label("Remove Fighter").is_some()
        );
    };
    opened("Creature Wizard", &wizard, "board_dialogs_creature_wizard");
}

/// Dialogs without a footer before and after U26's change to
/// `Dialog::show`'s room (now `Dialog::show_foot`'s; the item spacing under the title row taken
/// off): About, Find Text with Find In Files (the scripts'), Build Module
/// and Rename, each over Chapter1 in a window
/// of 1600 by 720 and in short ones, 1280 by 360 and by 320 (the least), into
/// `screens/dialog-room/NAME-HEIGHT-SHOT.png` (`MG_SHOT`, default
/// `after`). Options is a tab since U23, Find and Replace Text a Bottom
/// Dock panel since U28: neither is a dialog.
#[test]
#[ignore]
fn u26_dialog_room() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("dialog-room");
    std::fs::create_dir_all(&dir).unwrap();
    let shot = std::env::var("MG_SHOT").unwrap_or_else(|_| "after".into());
    let dlg = ResKey::parse("m1q1faribeth", ResType::DLG).unwrap();
    type Open = fn(&mut Harness<'_, Moonglow>, ResKey);
    let cases: [(&str, &str, Open); 4] = [
        ("about", "About Moonglow Toolset", |h, _| h.state_mut().about = true),
        ("find-in-files", "Find Text", |h, _| {
            let s = &mut h.state_mut().script_tools.search;
            (s.open, s.in_files) = (true, true);
        }),
        ("build", "Build Module", |h, _| {
            h.state_mut().build = Some(mg_ui::build_view::BuildWindow::default());
        }),
        ("rename", "Rename", |h, dlg| h.state_mut().actions.push(mg_ui::Action::RenameDialog(dlg))),
    ];
    for size in [egui::vec2(1600.0, 720.0), egui::vec2(1280.0, 360.0), egui::vec2(1280.0, 320.0)] {
        for (name, title, open) in cases {
            let mut h = shell_window(&root, size);
            h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
            h.state_mut().settings.hide_log = true;
            settle(&mut h);
            open(&mut h, dlg);
            h.run_steps(5);
            settle(&mut h);
            assert!(h.query_all_by_label_contains(title).next().is_some(), "{title} open");
            rest_pointer(&mut h);
            shoot(&mut h, &dir, &format!("{name}-{}-{shot}", size.y));
        }
    }
}

/// The Creature Wizard open at its step `page` (0, Creature Wizard; 2,
/// Class and Level; 3, Appearance and Portrait), Human chosen on its
/// Monster Type step.
fn creature_wizard_at(h: &mut Harness<'_, Moonglow>, page: usize) {
    h.state_mut().creature_wizard = Some(Default::default());
    h.run_steps(3);
    for at in 0..page {
        if at == 1 {
            h.get_by_label("Human").click();
            h.run_steps(3);
        }
        h.get_by_label("Next >").click();
        h.run_steps(3);
    }
}

/// The Pickers sheet's windows in a 1600 by 720 window: Select Portrait
/// from Faribeth's Properties (`board_pickers_portrait`), Select Texture
/// from a placeable's Visuals (`_texture`), the armor part gallery of
/// an armor's Appearance (`_armor`, the game's `nw_aarcl001` in a module
/// of its own, its window floating, as `armor_part_pictures` has it) and
/// the Creature Wizard's Appearance and Portrait (`_creature_wizard`).
/// Each grid draws the shared Quiet Tiles cell, the dialogs' grids in an
/// inset well, and the two dialogs end in the kit's footer.
#[test]
#[ignore]
fn board_pickers() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let size = egui::vec2(1600.0, 720.0);
    // Select Portrait.
    {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
        h.state_mut().settings.hide_log = true;
        h.state_mut().actions.push(mg_ui::Action::OpenTab(board_utc_tab()));
        frames_until(&mut h, "the Properties", |h| h.query_by_label("Portraits…").is_some());
        h.get_by_label("Portraits…").click();
        pictures_made(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, "board_pickers_portrait");
    }
    // Select Texture, from the module's first placeable blueprint.
    {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
        h.state_mut().settings.hide_log = true;
        // (The size slider at the board's 80: eight to a row.)
        h.state_mut().settings.gallery_tile = Some(80);
        let utp = *h.state().ws.as_ref().unwrap().module.keys_of(ResType::UTP).next().unwrap();
        h.state_mut().blueprint_pages.insert((utp, GffPath::root()), "Visuals");
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(utp)));
        frames_until(&mut h, "the Visuals page", |h| {
            h.query_all_by_label("Select Texture…").next().is_some()
        });
        h.get_all_by_label("Select Texture…").next().unwrap().click();
        pictures_made(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, "board_pickers_texture");
        // (Another chosen, as the board has one: ringed, in the preview with
        // its name, OK enabled; `board_pickers_texture_chosen`.)
        let count = h
            .query_all_by(|n| {
                n.role() == egui::accesskit::Role::List && n.label().as_deref() == Some("Textures")
            })
            .next()
            .expect("the textures' grid")
            .accesskit_node()
            .data()
            .size_of_set();
        let screen = h.ctx.content_rect();
        let cell = h
            .query_all_by(|n| {
                n.role() != egui::accesskit::Role::List
                    && n.data().size_of_set() == count
                    && n.data().position_in_set().is_some()
            })
            .map(|n| n.rect())
            .filter(|r| screen.contains_rect(*r))
            .nth(10)
            .expect("a texture in sight");
        h.get_all_by(|n| n.data().size_of_set() == count && n.data().position_in_set().is_some())
            .find(|n| n.rect() == cell)
            .unwrap()
            .click();
        pictures_made(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, "board_pickers_texture_chosen");
    }
    // The armor part gallery.
    let scratch = mg_testkit::scratch_dir("screens-board-pickers");
    {
        let mut h =
            pictured_blueprint(&root, &scratch, ("nw_aarcl001", ResType::UTI), "Appearance", size);
        themed(&mut h);
        h.state_mut().settings.hide_log = true;
        pictures_made(&mut h);
        // (Its window, floating as this module opens it, made large, as
        // `armor_part_pictures` has it.)
        let key = ResKey::parse("nw_aarcl001", ResType::UTI).unwrap();
        place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 40.0), (1560.0, 640.0));
        pictures_made(&mut h);
        // (Scrolled so the part buttons are near the page's top, the two
        // rows of pictures under them, as the board has them.)
        let row = h.get_by_label("Pictures of").rect();
        h.hover_at(row.center());
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -(row.top() - 140.0)),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        pictures_made(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, "board_pickers_armor");
    }
    // The Creature Wizard's Appearance and Portrait.
    let mut h = shell_window(&root, size);
    h.state_mut().settings.hide_log = true;
    settle(&mut h);
    creature_wizard_at(&mut h, 3);
    pictures_made(&mut h);
    rest_pointer(&mut h);
    shoot(&mut h, &dir, "board_pickers_creature_wizard");
}

/// GalleryPalette.png: the palette's Gallery on Placeables beside the
/// area, in the board's 440 dock (its source's `.dock` width), three
/// pictures a row: Battlefield's last row at the top (the Plague Victim
/// Pyre's picture clicked: the Gallery with the keys), Building
/// Adornments (129) closed and Containers & Switches (88) open under it,
/// the pointer resting on the Barrel, its enlargement left of the dock.
/// The board's Status Bar is the Gallery's with nothing held to place
/// (Click Select, Drag Place) and the area's pyre selected (Turn): the
/// palette given the keys by a heading (Building Adornments clicked twice)
/// with no picture clicked (`board_gallery_palette`); and with the pyre's
/// picture clicked, held to place (placing's hints, the review's ruling:
/// `board_gallery_palette_held`).
#[test]
#[ignore]
fn board_gallery_palette() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    for held in [false, true] {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        h.state_mut().settings.right_dock_width = Some(GALLERY_BOARD_DOCK + GALLERY_BOARD_BAR);
        // (The board's palette section, 568 of the dock's height: its
        // share, in thousandths of an equal one, of the two sections'.)
        let layout = h.state_mut().settings.dock_layouts.entry("area".into()).or_default();
        layout.shares = vec![1360, 640];
        h.run_steps(5);
        gallery_as_the_board(&mut h, Some("Barrel"), held);
        let name = if held { "board_gallery_palette_held" } else { "board_gallery_palette" };
        shoot(&mut h, &board_dir(), name);
    }
}

/// Where the widget named `name` is in the Right Dock, if it is there.
fn in_right_dock(h: &Harness<'_, Moonglow>, name: &str) -> Option<egui::Rect> {
    let dock = h.state().right_dock_rect()?;
    let found = h.query_all_by_label(name).find(|n| dock.contains(n.rect().center()));
    found.map(|n| n.rect())
}

/// The GalleryPalette and GalleryTiles boards' Right Dock width (their
/// source's `.dock`).
const GALLERY_BOARD_DOCK: u32 = 440;

/// The points the palette's list takes beside its pictures over the
/// board's: its Scroll Bar and the keys' frame (the board's grid stands
/// 22 in from the dock's left and 14 from its right, ours 23 and 17), so
/// that the board's three 128 cells a row fit as they do there.
const GALLERY_BOARD_BAR: u32 = 4;

/// The palette's Gallery set up as GalleryPalette.png has it (Battlefield
/// and Containers & Switches open; the pyre's picture clicked, held to
/// place, where `held`, else the keys given by a heading), the pointer
/// resting on the picture named `hover` until its enlargement (its
/// ResRef) is up, else off the window.
fn gallery_as_the_board(h: &mut Harness<'_, Moonglow>, hover: Option<&str>, held: bool) {
    palette_gallery(h, &["Battlefield"]);
    let in_dock = |h: &Harness<'_, Moonglow>, name: &str| {
        let dock = h.state().right_dock_rect().expect("the Right Dock");
        let found = h.query_all_by_label(name).find(|n| dock.contains(n.rect().center()));
        found.map(|n| n.rect())
    };
    // (Battlefield's last row at the list's top, as the board has it: the
    // wheel turned over the palette until the pyre's picture is near the
    // search field.)
    let dock = h.state().right_dock_rect().expect("the Right Dock");
    let search = (h.query_all_by_role(egui::accesskit::Role::TextInput))
        .map(|n| n.rect())
        .find(|r| dock.contains(r.center()))
        .unwrap_or(dock.with_max_y(dock.top() + 110.0));
    let over = egui::pos2(dock.center().x, (search.bottom() + dock.bottom()) / 2.0);
    h.hover_at(over);
    for _ in 0..300 {
        let near =
            in_dock(h, "Plague Victim Pyre").is_some_and(|r| r.top() < search.bottom() + 90.0);
        if near {
            break;
        }
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -30.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    if let Some(pyre) = in_dock(h, "Plague Victim Pyre").filter(|_| held) {
        h.hover_at(pyre.center());
        h.run_steps(2);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: pyre.center(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
        }
    }
    if !held {
        // (Nothing held, the keys the palette's: the heading under
        // Battlefield clicked twice, closed again as the board has it, not
        // the pyre's picture.)
        for _ in 0..2 {
            let dock = h.state().right_dock_rect().expect("the Right Dock");
            let heading = (h.query_all_by_label_contains("Building Adornments"))
                .map(|n| n.rect())
                .find(|r| dock.contains(r.center()));
            if let Some(heading) = heading {
                h.hover_at(heading.center());
                h.run_steps(2);
                for pressed in [true, false] {
                    h.event(egui::Event::PointerButton {
                        pos: heading.center(),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                    h.run_steps(2);
                }
                // (The list laid out again under the pointer before the
                // second click finds the heading.)
                h.hover_at(egui::pos2(dock.center().x, dock.bottom() - 4.0));
                h.run_steps(10);
            }
        }
    }
    // (A picture asked for out of sight, as the board's Barrel is under
    // the corpus's longer Battlefield: the list turned on until Building
    // Adornments stands where the board has it, 231 under the search.)
    if hover.is_some_and(|name| in_dock(h, name).is_none()) {
        h.hover_at(over);
        for _ in 0..400 {
            let heading = (h.query_all_by_label_contains("Building Adornments"))
                .map(|n| n.rect())
                .find(|r| dock.contains(r.center()));
            if heading.is_some_and(|r| r.top() <= search.bottom() + 231.0) {
                break;
            }
            // (Containers & Switches opened by its row, once in sight: out
            // of sight under Battlefield, an AccessKit click opened nothing.)
            let shut = (h.query_all_by_label_contains("Containers & Switches").map(|n| n.rect()))
                .find(|r| dock.contains(r.center()) && r.bottom() < dock.top() + 540.0);
            if let Some(row) = shut.filter(|_| in_dock(h, "Barrel").is_none()) {
                h.hover_at(row.center());
                h.run_steps(2);
                for pressed in [true, false] {
                    h.event(egui::Event::PointerButton {
                        pos: row.center(),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                    h.run_steps(2);
                }
                h.hover_at(over);
                h.run_steps(10);
                continue;
            }
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -10.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
        }
    }
    pictures_made(h);
    match hover.and_then(|name| in_dock(h, name)) {
        Some(at) => {
            h.hover_at(at.center());
            // (Past the rest the enlargement waits for, and its picture.)
            for _ in 0..30 {
                h.step();
            }
            pictures_shown(h);
            pictures_shown(h);
        }
        None => {
            rest_pointer(h);
            pictures_shown(h);
        }
    }
}

/// The palette's Gallery (U25) as GalleryPalette.png has it, in other
/// windows and sizes, into `screens/gallery/`: at 1600 by 900 with the
/// pictures' slider at its least, its default and its greatest
/// (`gallery_slider_64`, `_128`, `_220`); at 1280 by 800 (the narrow
/// Right Dock, 280) and 1000 by 700 (the Left Dock folded), with the
/// pointer resting on the Plague Victim Pyre's picture (the one clicked,
/// in sight in every dock), its enlargement beside the dock
/// (`gallery_1280`, `gallery_1000`), and at 1280 at rest
/// (`gallery_1280_rest`); at 480 by 800, no room beside the dock
/// (`gallery_no_room`).
#[test]
#[ignore]
fn gallery_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("gallery");
    std::fs::create_dir_all(&dir).unwrap();
    for side in [64_u16, 128, 220] {
        let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
        h.state_mut().settings.gallery_tile = Some(side);
        gallery_as_the_board(&mut h, None, true);
        shoot(&mut h, &dir, &format!("gallery_slider_{side}"));
    }
    for (width, height) in [(1280.0, 800.0), (1000.0, 700.0)] {
        let mut h = board_window(&root, egui::vec2(width, height));
        gallery_as_the_board(&mut h, Some("Plague Victim Pyre"), true);
        shoot(&mut h, &dir, &format!("gallery_{width}"));
        if width == 1280.0 {
            rest_pointer(&mut h);
            pictures_shown(&mut h);
            shoot(&mut h, &dir, "gallery_1280_rest");
        }
    }
    // No room beside the dock (a 480 window, the dock at its least, 280,
    // the area's view narrower than the enlargement): the enlargement
    // above or below its cell, never over it.
    let mut h = board_window(&root, egui::vec2(480.0, 800.0));
    h.run_steps(5);
    if h.state().right_dock_rect().is_none() {
        h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
        h.run_steps(5);
    }
    gallery_as_the_board(&mut h, Some("Plague Victim Pyre"), true);
    shoot(&mut h, &dir, "gallery_no_room");
}

/// GalleryTiles.png: the tiles palette's Gallery in the board's 440 dock,
/// Select Tiles on with one tile chosen, its Tile Properties (its
/// variants) in the Right Dock's lower section; Terrain open with Cobble
/// and Dock open under it (their counts, their model-named cells), the
/// list scrolled to Terrain's sub-headings. Its variants are the kit's
/// small cells (M4's U25).
#[test]
#[ignore]
fn board_gallery_tiles() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().settings.palette_gallery = true;
    h.state_mut().settings.right_dock_width = Some(GALLERY_BOARD_DOCK);
    // (The board's palette section, two thirds of the dock's height.)
    let layout = h.state_mut().settings.dock_layouts.entry("area".into()).or_default();
    layout.shares = vec![1360, 640];
    // (The board's pictures, four a row in the 440 dock: the slider near
    // its least.)
    h.state_mut().settings.gallery_tile = Some(88);
    tiles_selected(&mut h, &[(0, 0)]);
    rest_pointer(&mut h);
    // (The board's headings open, by their arrows left of their names:
    // Terrain, then, Terrain's heading at the list's top as the board has
    // it, Cobble. The board shows one row of Cobble's 359 tiles and Dock
    // open under it; the list in full has Cobble's rows down past the dock's
    // foot, so Dock is left shut.)
    let open = |h: &mut Harness<'_, Moonglow>, heading: &str, inside: &str| {
        if in_right_dock(h, inside).is_some() {
            return;
        }
        let row = in_right_dock(h, heading).unwrap_or_else(|| panic!("no {heading}"));
        let arrow = egui::pos2(row.left() - 10.0, row.center().y);
        h.hover_at(arrow);
        h.run_steps(2);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: arrow,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
        }
        frames_until(h, inside, |h| in_right_dock(h, inside).is_some());
    };
    open(&mut h, "Terrain", "Bridge");
    let list = in_right_dock(&h, "Features").expect("Features");
    let over = egui::pos2(list.center().x, list.bottom() + 40.0);
    h.hover_at(over);
    for _ in 0..200 {
        let terrain = in_right_dock(&h, "Terrain").expect("Terrain");
        if terrain.top() <= list.top() + 56.0 {
            break;
        }
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -20.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    open(&mut h, "Cobble", "tcn01_a01_01");
    rest_pointer(&mut h);
    // (The panel scrolled to its variants, as the board shows them.)
    h.get_by_label_contains("fit here)").scroll_to_me();
    pictures_shown(&mut h);
    // (Until the variants' pictures are made, by a deadline.)
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while h.state().thumbnails.waiting() > 0 && std::time::Instant::now() < deadline {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    pictures_shown(&mut h);
    shoot(&mut h, &board_dir(), "board_gallery_tiles");
}

/// GalleryWide.png at 3440 by 1440: the palette's Gallery on Creatures
/// (Monsters, Animals, Canine, Undead and Wraith open, as the board has
/// them), the log shown, and the Placeable Gallery opened for the area's
/// selection (the pyre), moved to a second editor group beside the area
/// (the board has the script there too). The wide layout's second column
/// holds the Preview, not the Properties.
#[test]
#[ignore]
fn board_gallery_wide() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(3440.0, 1440.0));
    h.state_mut().settings.hide_log = false;
    let open = ["Monsters", "Animals", "Canine", "Undead", "Wraith"];
    palette_gallery_of(&mut h, mg_module::palette::BlueprintKind::Creature, &open);
    h.state_mut().actions.push(mg_ui::Action::PlaceableGallery);
    frames_until(&mut h, "the Placeable Gallery", |h| {
        h.state().active_editor() == Some(&mg_ui::Tab::PlaceableGallery)
    });
    // (In a second editor group, the area in front of the first.)
    h.state_mut().actions.push(mg_ui::Action::SplitEditor);
    frames_until(&mut h, "two editor groups", |h| {
        h.state().dock.iter_leaves().filter(|(p, _)| p.surface.is_main()).count() == 2
    });
    board_front(&mut h, &board_area_tab());
    pictures_shown(&mut h);
    rest_pointer(&mut h);
    pictures_shown(&mut h);
    shoot(&mut h, &board_dir(), "board_gallery_wide");
}

/// AppearanceGallery.png: the Appearance Gallery opened from Faribeth's
/// Properties (Gallery…), on Creatures, Faribeth's appearance chosen: a
/// tab As Tabs, as on the board, its header, hint strip and grid, the
/// Preview and Appearance panels in the Right Dock showing her
/// appearance, the Status Bar's hints and count.
#[test]
#[ignore]
fn board_appearance_gallery() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    board_front(&mut h, &board_utc_tab());
    frames_until(&mut h, "the Basic page", |h| h.query_by_label("Gallery…").is_some());
    h.get_by_label("Gallery…").click();
    pictures_shown(&mut h);
    rest_pointer(&mut h);
    pictures_shown(&mut h);
    shoot(&mut h, &board_dir(), "board_appearance_gallery");
}

/// The Appearance panel's Textures (RulesOfOverwatch's request): the
/// Appearance Gallery on Doors, found by "Wood Jail Door" and its picture
/// clicked, the panel scrolled to its Textures: each texture dwc_gen_02
/// draws, with what it is and where it loads from, those found nowhere in
/// the error color (`appearance_textures`, 1600 by 900).
#[test]
#[ignore]
fn appearance_textures() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().actions.push(mg_ui::Action::PlaceableGallery);
    frames_until(&mut h, "the Appearance Gallery", |h| {
        h.state().active_editor() == Some(&mg_ui::Tab::PlaceableGallery)
    });
    if let Some(g) = h.state_mut().placeable_gallery.as_mut() {
        g.kind = mg_ui::appearance_gallery::Kind::Door;
        g.filter = "Wood Jail Door".into();
    }
    frames_until(&mut h, "the door's picture", |h| {
        h.query_all_by_label("Wood Jail Door").any(|n| n.rect().height() > 60.0)
    });
    h.get_all_by_label("Wood Jail Door").find(|n| n.rect().height() > 60.0).unwrap().click();
    pictures_shown(&mut h);
    frames_until(&mut h, "the Textures", |h| {
        h.query_all_by(|n| n.value().is_some_and(|v| v.starts_with("Textures ("))).count() > 0
    });
    h.get_by(|n| n.value().as_deref() == Some("twc03_planks")).scroll_to_me();
    settle(&mut h);
    rest_pointer(&mut h);
    shoot(&mut h, &board_dir(), "appearance_textures");
}

/// The Appearance Gallery tab where a builder has it (M4's U26), each
/// opened on its own (Tools › Appearance Gallery, Placeables, a
/// picture clicked so its panels show it): split beside an area
/// (`u26_gallery_split`, 1600 by 900), floating in windows of 1600 by
/// 900 and 1280 by 720 (`u26_gallery_floating_1600`, `_1280`), docked at
/// 1280 by 800 (`u26_gallery_1280`) and in the narrow layout, 900 by 700
/// (`u26_gallery_narrow`). The wide board's size is
/// `board_gallery_wide`'s.
#[test]
#[ignore]
fn u26_gallery_views() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let open = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::PlaceableGallery);
        frames_until(h, "the Appearance Gallery", |h| {
            h.state().active_editor() == Some(&mg_ui::Tab::PlaceableGallery)
        });
        pictures_shown(h);
        // (A picture clicked: the Preview and Appearance panels show it.
        // Scrolled to it if it is not in sight.)
        let screen = h.ctx.content_rect().with_min_y(140.0);
        let in_sight = |h: &Harness<'_, Moonglow>| {
            let tile = |n: &egui_kittest::Node<'_>| {
                n.rect().height() > 60.0 && screen.contains_rect(n.rect())
            };
            h.query_all_by_label_contains("Barrel").find(tile).map(|n| n.rect())
        };
        let grid_top = |h: &Harness<'_, Moonglow>| {
            (h.query_all_by(|n| {
                n.role() == egui::accesskit::Role::List
                    && n.label().as_deref() == Some("Placeables")
            }))
            .next()
            .map(|n| n.rect().top())
        };
        let start = std::time::Instant::now();
        let down_now = std::cell::Cell::new(false);
        while in_sight(h).is_none() {
            assert!(
                start.elapsed().as_secs() < 30,
                "no barrel's picture in sight: {:?} {screen:?}, the grid {:?}, down {}",
                h.query_all_by_label_contains("Barrel").map(|n| n.rect()).collect::<Vec<_>>(),
                h.query_all_by(|n| n.role() == egui::accesskit::Role::List
                    && n.label().as_deref() == Some("Placeables"))
                    .map(|n| n.rect())
                    .collect::<Vec<_>>(),
                down_now.get()
            );
            let grid = h
                .query_all_by(|n| {
                    n.role() == egui::accesskit::Role::List
                        && n.label().as_deref() == Some("Placeables")
                })
                .next()
                .expect("the gallery's grid")
                .rect()
                .intersect(screen);
            h.hover_at(grid.center());
            // (Up to the first row, then down: it opens at the row of the
            // object selected, which may be past the barrels.)
            let top = h.query_by(|n| n.data().position_in_set() == Some(1)).is_some();
            let mut down = down_now.get();
            down |= top;
            down_now.set(down);
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, if down { -150.0 } else { 600.0 }),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            // (Until the grid has moved, not a count of frames: a fixed
            // wait each step once ran the walk past the deadline. At an
            // end it does not move: a second without it is that.)
            let was = grid_top(h);
            let moved = std::time::Instant::now();
            while grid_top(h) == was && moved.elapsed().as_secs() < 1 {
                h.step();
            }
            settle(h);
        }
        pictures_shown(h);
        // (The Preview shows it, another row than before the click: the
        // Appearance panel is the dock's other tab, behind.)
        let rows = |h: &Harness<'_, Moonglow>| -> std::collections::BTreeSet<u32> {
            (h.state().model_views.keys())
                .filter_map(|s| match s {
                    mg_ui::model_view::Source::Appearance { row, .. } => Some(*row),
                    _ => None,
                })
                .collect()
        };
        let before = rows(h);
        let cell = in_sight(h).unwrap();
        h.get_all_by_label_contains("Barrel").find(|n| n.rect() == cell).unwrap().click();
        pictures_shown(h);
        let after = rows(h);
        assert!(
            after.difference(&before).next().is_some(),
            "the barrel clicked: the Preview shows another row ({before:?}, then {after:?})"
        );
    };
    let dir = board_dir();
    // Split beside an area.
    let mut h = board_window(&root, egui::vec2(1600.0, 900.0));
    open(&mut h);
    h.state_mut().actions.push(mg_ui::Action::SplitEditor);
    frames_until(&mut h, "two editor groups", |h| {
        h.state().dock.iter_leaves().filter(|(p, _)| p.surface.is_main()).count() == 2
    });
    board_front(&mut h, &board_area_tab());
    pictures_shown(&mut h);
    rest_pointer(&mut h);
    shoot(&mut h, &dir, "u26_gallery_split");
    // Floating.
    for (size, at, name) in [
        ((1600.0, 900.0), ((80.0, 70.0), (1200.0, 740.0)), "u26_gallery_floating_1600"),
        ((1280.0, 720.0), ((40.0, 50.0), (1100.0, 620.0)), "u26_gallery_floating_1280"),
    ] {
        let mut h = board_window(&root, egui::vec2(size.0, size.1));
        open(&mut h);
        let tab = mg_ui::Tab::PlaceableGallery;
        let path = h.state().dock.find_tab(&tab).unwrap();
        let rect =
            egui::Rect::from_min_size(egui::pos2(at.0.0, at.0.1), egui::vec2(at.1.0, at.1.1));
        h.state_mut().dock.detach_tab(path, rect);
        h.run_steps(3);
        place(&mut h, &tab, at.0, at.1);
        pictures_shown(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, name);
        // (The pointer over its hint strip: the Status Bar says the
        // gallery's hints, `_hints`.)
        let strip = h
            .query_all_by(|n| n.value().is_some_and(|v| v.starts_with("A click takes")))
            .next()
            .expect("its hint strip")
            .rect();
        h.hover_at(strip.center());
        pictures_shown(&mut h);
        shoot(&mut h, &dir, &format!("{name}_hints"));
    }
    // Docked at 1280, and narrow.
    for (size, name) in
        [((1280.0, 800.0), "u26_gallery_1280"), ((900.0, 700.0), "u26_gallery_narrow")]
    {
        let mut h = board_window(&root, egui::vec2(size.0, size.1));
        open(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, name);
    }
}

/// Each picker at its least size (M4's U26): Select Portrait and Select
/// Texture (480 wide, their grids at their least) in a window of 600 by
/// 500, the Creature Wizard (560 by 440) in one of 800 by 600.
#[test]
#[ignore]
fn u26_pickers_least() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let size = egui::vec2(600.0, 500.0);
    {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
        h.state_mut().settings.hide_log = true;
        h.state_mut().actions.push(mg_ui::Action::OpenTab(board_utc_tab()));
        frames_until(&mut h, "the Properties", |h| h.query_by_label("Portraits…").is_some());
        // (Below the page's view at this size: brought into it first.)
        h.get_by_label("Portraits…").scroll_to_me();
        h.run_steps(10);
        h.get_by_label("Portraits…").click();
        pictures_made(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, "u26_pickers_least_portrait");
    }
    {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.open_editors = mg_ui::OpenEditors::Tabs;
        h.state_mut().settings.hide_log = true;
        let utp = *h.state().ws.as_ref().unwrap().module.keys_of(ResType::UTP).next().unwrap();
        h.state_mut().blueprint_pages.insert((utp, GffPath::root()), "Visuals");
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(utp)));
        frames_until(&mut h, "the Visuals page", |h| {
            h.query_all_by_label("Select Texture…").next().is_some()
        });
        h.get_all_by_label("Select Texture…").next().unwrap().click();
        pictures_made(&mut h);
        rest_pointer(&mut h);
        shoot(&mut h, &dir, "u26_pickers_least_texture");
    }
    let mut h = shell_window(&root, egui::vec2(800.0, 600.0));
    h.state_mut().settings.hide_log = true;
    settle(&mut h);
    creature_wizard_at(&mut h, 3);
    pictures_made(&mut h);
    rest_pointer(&mut h);
    shoot(&mut h, &dir, "u26_pickers_least_creature_wizard");
}

// Menus that hold more than rows (the shell milestone's T1, its fix
// round): headings, notes, check boxes, fields and separators in the
// application's own menus, each opened as a builder opens it, into
// `screens/menus/`. And a row's keys under the pointer (the NUI
// designer's Outliner Actions).

/// The pictures' folder of the menus' cases.
fn menus_dir() -> std::path::PathBuf {
    let dir = mg_testkit::output_dir("screens").join("menus");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A right-click at `at`.
fn right_click(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
}

/// A module of one 4 by 4 field (ttr01) with two waypoints, open in a
/// window of 1400 by 900 with a GPU, the lighting kept in `lighting`.
fn menus_area_harness(
    root: &std::path::Path,
    name: &str,
    lighting: &std::path::Path,
) -> (Harness<'static, Moonglow>, mg_core::ResRef) {
    use mg_module::ModuleLocation;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let install = GameInstall::new(root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Menus", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp = game.resman.get(&ResKey::parse("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
    let bp = mg_gff::Gff::read(&bp).unwrap();
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let waypoints = [20.0, 30.0]
        .map(|x| {
            let at = Placement { position: [x, 20.0, 0.0], rotation: 0.3 };
            instance(&placing, ResType::UTW, &bp.root, at, &[]).unwrap()
        })
        .to_vec();
    git.root.set("WaypointList", mg_gff::Value::List(waypoints));
    m.set_gff(git_key, &git).unwrap();
    let path = mg_testkit::scratch_dir(name).join("menus.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(false);
    app.lighting_dir = Some(lighting.to_path_buf());
    app.open_module(&path);
    app.palette_dock = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    (h, area)
}

/// The NUI designer wide, Outliner Actions (the Outliner's, M4's U18) open
/// with its first row under the pointer (a row's keys, lit), and narrower
/// than 760 px, its Properties its window's right pane (a menu that held
/// the whole inspector before U18).
#[test]
#[ignore]
fn menus_nui_properties_and_outliner_actions() {
    use serde_json::json;
    mg_testkit::gpu::hold();
    let dir = menus_dir();
    let key = ResKey::parse("menus", ResType::JUI).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("menus".into()));
    let mut window = mg_nui::window();
    window["root"]["children"] = json!([{
        "type":"row","children":[
            {"type":"label","id":"title","value":"Hello"},
            {"type":"button","id":"ok","label":"OK"}
        ]
    }]);
    app.ws.as_mut().unwrap().module.set(key, serde_json::to_vec_pretty(&window).unwrap());
    // (Wide enough for its Outliner, where Outliner Actions is.)
    let mut h = nui_harness(app, key, (1400.0, 760.0));
    themed(&mut h);
    h.get_by_label_contains("Canvas Button").click();
    h.run_steps(3);
    h.get_by_label("Outliner Actions").click();
    h.run_steps(3);
    h.get_by_label_contains("Move Up").hover();
    h.run_steps(3);
    shoot(&mut h, &dir, "menu-nui-outliner-actions");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // (Narrower than 760, its Properties are its window's right pane, a
    // panel, not a menu: M4's U18.)
    place(&mut h, &mg_ui::Tab::Nui(key), (20.0, 90.0), (700.0, 760.0));
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-nui-properties");
}

/// The NUI designer's View popover (M4's U18) with its Screen combo box
/// open: the sizes to choose from (the canvas's Screen menu before).
#[test]
#[ignore]
fn menus_nui_screen() {
    mg_testkit::gpu::hold();
    let dir = menus_dir();
    let key = ResKey::parse("screen", ResType::JUI).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("screen".into()));
    let mut h = nui_harness(app, key, (1130.0, 760.0));
    themed(&mut h);
    // (In the View popover since M4's U18: its Screen row's combo box.)
    nui_click(&mut h, mg_ui::nui_names::VIEW);
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox).label("Screen");
    h.get(combo).click();
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-nui-screen");
}

/// An area's Add Grass to… (headings, one that wraps, and a line between
/// the two groups), and Area Properties' Saved Lighting with nothing
/// saved (a note) and with a lighting saved (a check box and the rows).
#[test]
#[ignore]
fn menus_grass_and_saved_lighting() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = menus_dir();
    let lighting = mg_testkit::scratch_dir("screens-menus-lighting");
    let (mut h, area) = menus_area_harness(&root, "screens-menus-grass", &lighting);
    let are = ResKey::new(area, ResType::ARE);
    h.state_mut().blueprint_pages.insert((are, GffPath::root()), "Grass");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AreaProperties(area)));
    h.run_steps(5);
    place(&mut h, &mg_ui::Tab::AreaProperties(area), (700.0, 70.0), (620.0, 780.0));
    h.run_steps(3);
    h.get_by_label("Add Grass to…").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-add-grass");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.get_by_label("Visual").click();
    h.run_steps(3);
    h.get_by_label("Saved Lighting").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-saved-lighting-none");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let are_now = h.state_mut().ws.as_mut().unwrap().doc(&are).unwrap().root.clone();
    mg_ui::lighting::save(Some(&lighting), "Dusk", &are_now).unwrap();
    mg_ui::lighting::save(Some(&lighting), "Torchlit hall", &are_now).unwrap();
    h.get_by_label("Saved Lighting").click();
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-saved-lighting");
}

/// The module tree's menu on placed objects chosen together (a weak
/// line saying how many, and a line under it).
#[test]
#[ignore]
fn menus_tree_several_objects() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = menus_dir();
    let lighting = mg_testkit::scratch_dir("screens-menus-tree-lighting");
    let (mut h, area) = menus_area_harness(&root, "screens-menus-tree", &lighting);
    // (The Left Dock unfolded by hand, as a builder looking at it in a
    // window under 1500 has it: M3 T14.)
    unfold_left_dock(&mut h);
    // (The module tree as tall as the Outliner under it lets it be: its
    // Areas group's well with room for the area's objects, as before the
    // Outliner, M3 T13.)
    h.state_mut().settings.module_panel_height = Some(10_000);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    h.get_by_label_contains("Placed Objects in ").click();
    h.run_steps(30);
    let kind = h.query_all_by_label_contains("Waypoints (").find(|n| !in_toolbar(n));
    kind.expect("the tree's Waypoints").click();
    h.run_steps(30);
    let first = h.query_all_by_label("NW_WAYPOINT001").next().unwrap().rect().center();
    h.hover_at(first);
    h.run_steps(2);
    h.query_all_by_label("NW_WAYPOINT001").next().unwrap().click();
    h.run_steps(20);
    h.query_all_by_label("NW_WAYPOINT001")
        .nth(1)
        .unwrap()
        .click_modifiers(egui::Modifiers::COMMAND);
    h.run_steps(3);
    let second = h.query_all_by_label("NW_WAYPOINT001").nth(1).unwrap().rect().center();
    right_click(&mut h, second);
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-tree-several-objects");
}

/// A sets menu with no sets saved (a conversation's Add Set, its Text
/// Appears When…'s, the first: a note above its rows).
#[test]
#[ignore]
fn menus_sets_none() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    mg_testkit::gpu::hold();
    let dir = menus_dir();
    let scratch = mg_testkit::scratch_dir("screens-menus-sets");
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "You look strong. Lift this.");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"x".to_vec()));
    m.set_info(&info).unwrap();
    let key = ResKey::parse("strong", ResType::DLG).unwrap();
    m.set_gff(key, &g).unwrap();
    let path = scratch.join("d.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.param_set_dir = Some(scratch.join("parameter-sets"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(key)));
    h.run_steps(4);
    h.get_by_label_contains("You look strong.").click();
    h.run_steps(4);
    h.get_all_by_label("Add Set").next().unwrap().click();
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-sets-none");
}

/// The color picker (a menu holding a form) under a window's larger text,
/// as Options › Conversation Editor makes the editor's (20 px: the
/// context's style the window's while it is drawn): its controls as tall
/// as the window's, not a control's 22. (The NUI designer's Rename… and
/// How to open it… are never opened under it in the application: only
/// the conversation editor makes its text larger. The kit sheet shows a
/// form like theirs under it.)
#[test]
#[ignore]
fn menus_color_picker_at_a_larger_text() {
    mg_testkit::gpu::hold();
    let dir = menus_dir();
    let mut h = Harness::builder().with_size(egui::vec2(560.0, 620.0)).wgpu().build_ui_state(
        |ui, rgb: &mut [u8; 3]| {
            mg_uikit::apply(ui.ctx(), theme());
            let by = 20.0 / mg_uikit::metrics::BODY_SIZE;
            let mut style = (**ui.style()).clone();
            for font in style.text_styles.values_mut() {
                font.size *= by;
            }
            style.spacing.interact_size.y *= by;
            ui.set_style(style.clone());
            let usual = ui.ctx().global_style();
            ui.ctx().set_global_style(style);
            mg_ui::color_button::edit_srgb(ui, rgb).accessible_name("Color");
            ui.ctx().set_global_style(usual);
        },
        [158, 151, 211],
    );
    h.run();
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run_steps(3);
    let image = h.render().expect("render");
    image.save(picture_dir(&dir).join("menu-color-picker-font-20.png")).unwrap();
}

/// A tab held and dragged down over the area's view (Faribeth's blueprint
/// beside the area in one group), the drop's targets drawn: egui_dock's
/// overlay (`shell_tab_dragged_alone`).
#[test]
#[ignore]
fn shell_tab_dragged_alone() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("shell");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    h.state_mut().settings.window_places = vec![("creature".to_string(), "middle".to_string())];
    let utc = mg_ui::Tab::Blueprint(ResKey::parse("m1q1faribeth", ResType::UTC).unwrap());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(utc.clone()));
    frames_until(&mut h, "the tab drawn", |h| h.state().tab_rect(&utc).is_some());
    // (Where egui_dock put the tab: the third of the group's bar.)
    let leaf = h.state().dock.iter_leaves().find(|(_, l)| l.tabs.contains(&utc)).unwrap().1.rect;
    let index = (h.state().dock.iter_leaves().find(|(_, l)| l.tabs.contains(&utc)).unwrap().1)
        .tabs
        .iter()
        .position(|t| *t == utc)
        .unwrap();
    let mut x = leaf.left();
    let mut from = egui::pos2(x, leaf.top() + 14.0);
    h.ctx.viewport(|v| {
        let mut tabs: Vec<egui::Rect> = Vec::new();
        for (_, widgets) in v.prev_pass.widgets.layers() {
            for w in widgets.iter() {
                let r = w.interact_rect;
                if w.sense.senses_click()
                    && w.sense.senses_drag()
                    && (r.center().y - (leaf.top() + 14.0)).abs() < 3.0
                {
                    tabs.push(r);
                }
            }
        }
        tabs.sort_by(|a, b| a.left().total_cmp(&b.left()));
        if let Some(r) = tabs.get(index) {
            x = r.center().x;
            from = r.center();
        }
    });
    let _ = x;
    h.hover_at(from);
    h.step();
    // (A frame for each event of the drag: the press, then each move.)
    h.event(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
    for i in 1..=12 {
        h.event(egui::Event::PointerMoved(from + egui::vec2(10.0 * i as f32, 20.0 * i as f32)));
        h.step();
    }
    shoot(&mut h, &dir, "shell_tab_dragged_alone");
}

/// The Top Bar's menu `name` ("Edit"), not a control of the same name in a
/// form in view (a script field's Edit on Module Properties' Events page).
fn top_menu<'t>(h: &'t Harness<'_, Moonglow>, name: &'t str) -> egui_kittest::Node<'t> {
    h.get_all_by_label(name)
        .find(|n| n.rect().top() < mg_uikit::metrics::TOP_BAR)
        .unwrap_or_else(|| panic!("no menu {name} in the Top Bar"))
}

/// U9's review: the form windows at their first sizes beside the page list
/// (`Tab::window_size`, 980 for a blueprint's, 930 for Module and Area
/// Properties), or with `U9_OLD` set at the sizes before (820 and 760):
/// a placeable's Basic page (the model beside its fields), a creature's
/// Inventory, a store's Inventory, an encounter's Creature List, Module
/// Properties' Custom Content; and a long name in a header 440 wide.
#[test]
#[ignore]
fn form_windows_first_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let old = std::env::var_os("U9_OLD").is_some();
    let when = if old { "before" } else { "after" };
    let screen = egui::vec2(1600.0, 900.0);
    for (name, t, page) in [
        ("plc_chest1", ResType::UTP, "Basic"),
        ("nw_bandit001", ResType::UTC, "Inventory"),
        ("nw_storebar01", ResType::UTM, "Inventory"),
        ("nw_verminbeet", ResType::UTE, "Creature List"),
    ] {
        let mut h = pictured_blueprint(&root, &dir, (name, t), page, screen);
        h.run_steps(4);
        let key = ResKey::parse(name, t).unwrap();
        let tab = mg_ui::Tab::Blueprint(key);
        let w = if old { 820.0 } else { 980.0 };
        place(&mut h, &tab, (20.0, 40.0), (w, 760.0));
        h.run_steps(30);
        let page_name = page.to_lowercase().replace(' ', "-");
        shoot(&mut h, &dir, &format!("first-size-{when}-{name}-{page_name}"));
    }
    // Module Properties' Custom Content in a window of its own.
    let path = dir.join("first-size-module.mod");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.palette_dock = false;
    app.module_page = mg_ui::module_props::Page::CustomContent;
    {
        let mut h = Harness::builder()
            .with_size(screen)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        let tab = mg_ui::Tab::ModuleProperties;
        let at = h.state().dock.find_tab(&tab).unwrap();
        let rect = egui::Rect::from_min_size(egui::pos2(20.0, 40.0), egui::vec2(800.0, 600.0));
        h.state_mut().dock.detach_tab(at, rect);
        h.run_steps(3);
        let w = if old { 760.0 } else { 930.0 };
        place(&mut h, &tab, (20.0, 40.0), (w, 640.0));
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("first-size-{when}-module-properties"));
    }
    // A long name in a header 440 wide.
    let mut h = pictured_blueprint(&root, &dir, ("plc_chest1", ResType::UTP), "Basic", screen);
    h.run_steps(4);
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let name = "The Chest of the Seventh Sorrowful Bandit King of the Misty Moor";
    let title =
        mg_core::LocString::from_text(mg_core::Language::ENGLISH, mg_core::Gender::Male, name);
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "name",
        vec![mg_edit::Edit::SetField {
            key,
            path: GffPath::root(),
            label: "LocName".into(),
            value: Some(mg_gff::Value::LocString(title)),
        }],
    )));
    h.run_steps(3);
    place(&mut h, &mg_ui::Tab::Blueprint(key), (20.0, 40.0), (440.0, 600.0));
    h.run_steps(10);
    shoot(&mut h, &dir, &format!("first-size-{when}-long-name-440"));
}

/// Area Properties in a window of 800 by 600, each page: the pages' fields
/// stack only in a room this narrow (U29's `area_props::fields`), to set
/// beside the tip's (the review of U29).
#[test]
#[ignore]
fn area_properties_at_800_by_600() {
    mg_testkit::gpu::hold();
    use egui_kittest::kittest::Queryable;
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::AreaProperties(area)));
    let mut h = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(5);
    for page in ["Basic", "Visual", "Grass", "Audio", "Events", "Advanced", "Variables"] {
        let Some(b) = h.get_by_label("Area Properties pages").query_by_label(page) else {
            println!("no page {page}");
            continue;
        };
        b.click();
        h.run_steps(4);
        shoot(&mut h, &dir, &format!("ap800-{}", page.to_lowercase()));
    }
}

/// M5's W5, ruling 35 (in the boards' window, at 1600 by 900 and at the
/// least window): the module's own talk table with a line typed and not
/// saved, its tab's × pressed (`w5-talk-close`, `w5-talk-close-least`):
/// the question over the Talk Table tab.
#[test]
#[ignore]
fn w5_talk_close() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    for (size, shot) in [
        (egui::vec2(1600.0, 900.0), "w5-talk-close"),
        (mg_ui::LEAST_WINDOW_SIZE, "w5-talk-close-least"),
    ] {
        let mut h = board_window(&root, size);
        board_own_talk(&mut h);
        board_front(&mut h, &mg_ui::Tab::TalkTable);
        h.state_mut().talk_view.go_to_line(7);
        h.run_steps(5);
        let mut line = h.state().talk.as_ref().unwrap().line(7);
        line.text.push_str(" Not saved yet.");
        h.state_mut().talk.as_mut().unwrap().set_line(7, &line, None).unwrap();
        h.run_steps(5);
        h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::TalkTable]));
        h.run_steps(10);
        shoot(&mut h, &dir, shot);
    }
}

/// M5's W5, ruling 44 (in the boards' window, at 1600 by 900 and at the
/// least window): a copy of the game's tcn01 in the tileset editor, tile 16
/// chosen (`w5-tileset-before`); its file rewritten by another program,
/// tile 16's model renamed, without unsaved edits here
/// (`w5-tileset-after`: the editor shows the file's); then a field changed
/// here and the file rewritten again (`w5-tileset-conflict`: asked which
/// to keep). Each wait gives up after a few seconds, so that the tree
/// before W5 renders its pictures too.
#[test]
#[ignore]
fn w5_tileset_outside() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = board_dir();
    let scratch = mg_testkit::scratch_dir("screens-w5-tileset");
    let tcn = {
        let install = GameInstall::new(&root, None, "en");
        let game = mg_resman::ResMan::for_game(&install).unwrap();
        game.get(&ResKey::parse("tcn01", ResType::SET).unwrap()).unwrap().into_owned()
    };
    let text = String::from_utf8_lossy(&tcn).into_owned();
    let model =
        mg_set::Tileset::parse(&tcn, mg_core::Codepage::default()).unwrap().tiles[16].model.clone();
    let wait = |h: &mut Harness<'static, Moonglow>, done: &dyn Fn(&Moonglow) -> bool| {
        let started = std::time::Instant::now();
        while !done(h.state()) && started.elapsed().as_secs() < 8 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        h.run_steps(10);
    };
    for (size, tail) in [(egui::vec2(1600.0, 900.0), ""), (mg_ui::LEAST_WINDOW_SIZE, "-least")] {
        let mut h = board_window(&root, size);
        let path = scratch.join("tcn01.set");
        std::fs::write(&path, &tcn).unwrap();
        mg_ui::tileset_view::open_path(h.state_mut(), path.clone());
        frames_until(&mut h, "the tileset open", |h| !h.state().tilesets.is_empty());
        h.state_mut().tilesets[0].page = mg_ui::tileset_view::Page::Tiles;
        h.state_mut().tilesets[0].tile = Some(16);
        h.run_steps(10);
        // (The watch begins with the tileset open.)
        wait(&mut h, &|_| false);
        shoot(&mut h, &dir, &format!("w5-tileset-before{tail}"));
        let theirs = text.replacen(&format!("Model={model}"), "Model=tcn01_w5_16", 1);
        std::fs::write(&path, theirs.as_bytes()).unwrap();
        let model_is = |app: &Moonglow, m: &str| {
            app.tilesets[0].tileset().is_some_and(|t| t.tiles[16].model == m)
        };
        wait(&mut h, &|app| model_is(app, "tcn01_w5_16"));
        shoot(&mut h, &dir, &format!("w5-tileset-after{tail}"));
        h.state_mut().tilesets[0].change(|f| f.set("GENERAL", "SelectorHeight", "6"));
        h.run_steps(5);
        let again = theirs.replacen("Model=tcn01_w5_16", "Model=tcn01_w5_16b", 1);
        std::fs::write(&path, again.as_bytes()).unwrap();
        wait(&mut h, &|app| !app.outside_conflicts().is_empty());
        shoot(&mut h, &dir, &format!("w5-tileset-conflict{tail}"));
    }
}

/// M5's W6 (ruling 49): the read-only tab with a TGA, a DDS, a PLT, a
/// WAV and a type with no viewer (a compiled script), each the first of
/// its type in the game's data, at 1600 by 900 and the least window.
#[test]
#[ignore]
fn w6_resource_viewers() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("w6");
    std::fs::create_dir_all(&dir).unwrap();
    for (size, tail) in [(egui::vec2(1600.0, 900.0), ""), (mg_ui::LEAST_WINDOW_SIZE, "-least")] {
        let mut h = board_window(&root, size);
        let mut open: Option<mg_ui::Tab> = None;
        for t in [ResType::TGA, ResType::DDS, ResType::PLT, ResType::WAV, ResType::NCS] {
            let key = {
                let game = h.state().game.as_deref().unwrap();
                let mut all = game.resman.list(t);
                all.sort_by_key(|r| r.to_string());
                ResKey::new(*all.first().expect("one in the game's data"), t)
            };
            if let Some(tab) = open.take() {
                h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![tab]));
            }
            let tab = mg_ui::Tab::Resource(key);
            h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
            frames_until(&mut h, "the tab drawn", |h| h.state().tab_rect(&tab).is_some());
            settle(&mut h);
            let name = key.restype.extension().unwrap_or("x").to_string();
            shoot(&mut h, &dir, &format!("w6-resource-{name}{tail}"));
            open = Some(tab);
        }
    }
}

/// M5's W6 (ruling 19): the boards' creature floating with its own
/// Preview in its window's pane, at 2560 by 1000, the palette's Preview
/// beside the area showing the same blueprint (one picture, shown in
/// both), then another creature (two pictures).
#[test]
#[ignore]
fn w6_two_previews() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("w6");
    std::fs::create_dir_all(&dir).unwrap();
    let utc = board_utc_tab();
    let mg_ui::Tab::Blueprint(key) = utc.clone() else { panic!("a blueprint's tab") };
    let mut h = board_window(&root, egui::vec2(2560.0, 1000.0));
    if let Some(at) = h.state().dock.find_tab(&utc) {
        h.state_mut().dock.remove_tab(at);
    }
    h.run_steps(3);
    {
        let s = &mut h.state_mut().settings;
        s.open_editors = mg_ui::OpenEditors::Floating;
        s.window_places = vec![("creature".to_string(), "window".to_string())];
        s.window_sizes.clear();
    }
    h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Creature;
    h.state_mut().palette.selected = Some(key);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(utc.clone()));
    frames_until(&mut h, "the window drawn", |h| h.state().tab_rect(&utc).is_some());
    pictures_shown(&mut h);
    h.run_steps(10);
    shoot(&mut h, &dir, "w6-previews-same");
    let other = {
        let game = h.state().game.as_deref().unwrap();
        ResKey::parse("nw_bandit001", ResType::UTC).filter(|k| game.resman.contains(k))
    };
    if let Some(other) = other {
        h.state_mut().palette.selected = Some(other);
        h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
        h.run_steps(5);
        pictures_shown(&mut h);
        h.run_steps(10);
        shoot(&mut h, &dir, "w6-previews-differ");
    }
}

/// M5's W7, in the window's least size and at 1600 by 900: Options ›
/// Verify with `references:` words of where a resource is found left out
/// (`w7-verify`), the Conversation Test's footer (`w7-conversation-test`),
/// a swap layout in Layers and its variant edited (`w7-swap-layout`,
/// `w7-swap-variant`) and a placeable without an inventory
/// (`w7-placeable-no-inventory`).
#[test]
#[ignore]
fn w7_names() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    use serde_json::json;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("screens-w7");
    // A module with a conversation of a greeting and a reply.
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello there.");
    add_node(&mut g, Parent::Node(mg_module::dialog::Kind::Entry, hello), "Who are you?");
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.set("Mod_Name", mg_gff::Value::String(b"w7".to_vec()));
    m.set_info(&info).unwrap();
    let dlg = ResKey::parse("w7talk", ResType::DLG).unwrap();
    m.set_gff(dlg, &g).unwrap();
    // A window with a swap layout of two variants.
    let jui = ResKey::parse("w7swap", ResType::JUI).unwrap();
    let mut doc = mg_nui::window();
    doc["root"]["children"] = json!([
        {"type":"label","value":"Header","height":30.0},
        {"type":"group","id":"content","width":360.0,"height":100.0,
            "children":[{"type":"col","children":[{"type":"label","value":"Initial"}]}]}]);
    let mut s = mg_nui::Settings::default();
    s.variants.insert("details".into(), json!({"type":"label","value":"Details view"}));
    s.variant_targets.insert("details".into(), "content".into());
    m.set(jui, serde_json::to_vec(&doc).unwrap());
    m.set(ResKey::parse("w7swap", ResType::TXT).unwrap(), s.bytes());
    let path = dir.join("w7.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    for (w, hgt, at) in [(1600.0, 900.0, "1600"), (420.0, 320.0, "least")] {
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.settings.verify_skip =
            vec!["tilesets".into(), "references:override".into(), "my_tiles01.hak".into()];
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(w, hgt))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        h.run_steps(3);
        apart(&h, "Verify").click();
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("w7-verify-{at}"));
        h.state_mut().options = None;
        h.run_steps(2);
        // The Conversation Test, a turn taken: Back on.
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(dlg)));
        h.run_steps(4);
        h.state_mut().dialog_views.get_mut(&dlg).unwrap().test = Some(Vec::new());
        h.run_steps(3);
        if let Some(reply) = h.query_by_label("1. Who are you?") {
            reply.click();
        }
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("w7-conversation-test-{at}"));
        h.state_mut().dialog_views.get_mut(&dlg).unwrap().test = None;
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Nui(jui)));
        h.run_steps(5);
        if let Some(row) = h.query_by_label("Swap layout · content") {
            row.click();
        }
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("w7-swap-layout-{at}"));
        if let Some(row) = h.query_by_label("Variant · details") {
            row.click();
        }
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("w7-swap-variant-{at}"));
        drop(h);
        // A placeable with Has inventory off: its Inventory page.
        let mut h = pictured_blueprint(
            &root,
            &dir,
            ("plc_chest1", ResType::UTP),
            "Basic",
            egui::vec2(w, hgt),
        );
        h.run_steps(4);
        h.get_by_label("Has inventory").click();
        h.run_steps(2);
        apart(&h, "Inventory").click();
        h.run_steps(3);
        shoot(&mut h, &dir, &format!("w7-placeable-no-inventory-{at}"));
    }
}

/// M5's W8 (the owner's report: a wide placeable cut off at the sides in
/// the tall Preview): wide placeables of the game's chosen in the palette
/// with the Preview in front, at the dock's usual 320 and least 280 in
/// 1600 by 900, and in the wide layout (3440 by 1440), with an object of
/// the area selected (Properties under the Preview) and with none (the
/// Preview the dock's whole height, `-tall`): a long table
/// (`pwc_tabl_001`, 5 m), a wagon (`tnp_wagon_001`, 5.2 m) and the full
/// wagon (`plc_fullwagon`). Blueprints of the first two are made in the
/// module (`w8_table`, `w8_wagon`). Into `screens/w8/`.
#[test]
#[ignore]
fn w8_wide_previews() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("w8");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let wagon = ResKey::parse("plc_fullwagon", ResType::UTP).unwrap();
    let mut keys = vec![("fullwagon".to_string(), wagon)];
    {
        let game = h.state().game.as_deref().unwrap();
        let bytes = game.resman.get(&wagon).unwrap().into_owned();
        let ws = h.state_mut().ws.as_mut().unwrap();
        for (name, row) in [("w8_table", 732u32), ("w8_wagon", 636)] {
            let mut g = mg_gff::Gff::read(&bytes).unwrap();
            g.root.set("Appearance", mg_gff::Value::Dword(row));
            let key = ResKey::parse(name, ResType::UTP).unwrap();
            ws.module.set(key, g.to_bytes().unwrap());
            keys.push((name.to_string(), key));
        }
    }
    w8_shots(&mut h, &dir, &keys, true);
    // A blueprint's own Preview beside its tab docked (the dock's whole
    // height), at 320 and 280; then the table turned broadside by hand
    // (the camera kept where the turn left it), and its appearance changed
    // in its form to the wagon's (`-changed`).
    h.set_size(egui::vec2(1600.0, 900.0));
    h.state_mut().settings.window_places = vec![("placeable".to_string(), "middle".to_string())];
    for (name, key) in &keys {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(*key)));
        for width in [320.0, 280.0] {
            right_dock_width(&mut h, width);
            pictures_shown(&mut h);
            shoot(&mut h, &dir, &format!("w8-own-{name}-{width}"));
        }
    }
    let table = keys[1].1;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(table)));
    right_dock_width(&mut h, 320.0);
    pictures_shown(&mut h);
    let source = mg_ui::model_view::Source::Resource(table);
    h.state_mut().model_views.get_mut(&source).unwrap().orbit.yaw = 90f32.to_radians();
    pictures_shown(&mut h);
    shoot(&mut h, &dir, "w8-own-table-turned");
    h.state_mut().model_views.get_mut(&source).unwrap().orbit.yaw = 60f32.to_radians();
    h.state_mut().model_views.get_mut(&source).unwrap().frame();
    let chest = ResKey::parse("w8_chest", ResType::UTP).unwrap();
    {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let mut g = mg_gff::Gff::read(ws.module.get(&table).unwrap()).unwrap();
        g.root.set("Appearance", mg_gff::Value::Dword(42));
        ws.module.set(chest, g.to_bytes().unwrap());
    }
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(chest)));
    pictures_shown(&mut h);
    shoot(&mut h, &dir, "w8-own-changed-before");
    let edit = mg_edit::Edit::SetField {
        key: chest,
        path: mg_edit::GffPath::default(),
        label: "Appearance".into(),
        value: Some(mg_gff::Value::Dword(732)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Set", vec![edit])));
    pictures_shown(&mut h);
    shoot(&mut h, &dir, "w8-own-changed");
    // The Right Dock's edge beside the form, the pointer over it: lit.
    let dock = h.state().right_dock_rect().unwrap();
    h.hover_at(egui::pos2(dock.left() - 2.0, dock.center().y));
    h.run_steps(3);
    shoot(&mut h, &dir, "w8-edge-hover");
    // The least window, the Preview asked for.
    h.set_size(mg_ui::LEAST_WINDOW_SIZE);
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    pictures_shown(&mut h);
    shoot(&mut h, &dir, "w8-own-changed-least");
}

/// [`w8_wide_previews`] on a builder's own wide placeables: the blueprints
/// `MG_W8_PLACEABLES` names (ResRefs, separated as `PATH` is; skipped
/// without, before anything is opened), of the project `MG_TDOD` names,
/// its haks in `MOONGLOW_HAKS`, in its module's order, linked into a
/// scratch user folder (skipped without). Into `screens/w8-builder/` (a
/// builder's content: never committed).
#[test]
#[ignore]
fn w8_builder_previews() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    let named = std::env::var_os("MG_W8_PLACEABLES").unwrap_or_default();
    let names: Vec<String> = std::env::split_paths(&named)
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .collect();
    if names.is_empty() {
        eprintln!("skipped: no placeables named (MG_W8_PLACEABLES)");
        return;
    }
    let Some(project) = mg_testkit::builder_project() else { return };
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let Ok(ifo) = std::fs::read(project.join("src/module.ifo.json")) else {
        eprintln!("skipped: MG_TDOD has no src/module.ifo.json");
        return;
    };
    let ifo: serde_json::Value = serde_json::from_slice(&ifo).unwrap();
    let haks: Vec<String> = ifo["Mod_HakList"]["value"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["Mod_Hak"]["value"].as_str().unwrap().to_owned())
        .collect();
    let Some(haks_dir) = (mg_testkit::builder_hak_dirs().into_iter())
        .find(|d| haks.first().is_some_and(|h| d.join(format!("{h}.hak")).is_file()))
    else {
        eprintln!("skipped: the project's haks are not in MOONGLOW_HAKS");
        return;
    };
    let dir = mg_testkit::output_dir("screens").join("w8-builder");
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = mg_testkit::scratch_dir("screens-w8-builder");
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    for name in &haks {
        let file = format!("{name}.hak");
        let to = user.join("hak").join(&file);
        let _ = std::fs::remove_file(&to);
        mg_testkit::link_or_copy(&haks_dir.join(&file), &to).unwrap();
    }
    let install = GameInstall::new(&root, Some(user.clone()), "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Wide", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
    let list = mg_module::attach::hak_list(&ifo.root, &haks);
    ifo.root.set("Mod_HakList", list);
    m.set_gff(ifo_key, &ifo).unwrap();
    let path = scratch.join("wide.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.set_render_state(rs.clone());
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    show_palette(h.state_mut());
    pictures_shown(&mut h);
    let keys: Vec<(String, ResKey)> = (names.into_iter())
        .map(|n| {
            let key = ResKey::parse(&n, ResType::UTP).unwrap();
            (n, key)
        })
        .collect();
    w8_shots(&mut h, &dir, &keys, false);
}

/// Each of `keys` chosen in the placeables palette with the Preview in
/// front, at 320 and 280 in 1600 by 900 and in the wide layout, with and
/// (`selected`: its first creature) without an object of the area
/// selected ([`w8_wide_previews`]).
fn w8_shots(
    h: &mut Harness<'_, Moonglow>,
    dir: &std::path::Path,
    keys: &[(String, ResKey)],
    selected: bool,
) {
    h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Placeable;
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    for (width, size, at) in [
        (320.0, egui::vec2(1600.0, 900.0), "320"),
        (280.0, egui::vec2(1600.0, 900.0), "280"),
        (549.0, egui::vec2(3440.0, 1440.0), "wide"),
    ] {
        h.set_size(size);
        right_dock_width(h, width);
        for tall in [false, true].into_iter().filter(|t| *t || selected) {
            let selection = match tall {
                true => Vec::new(),
                false => vec![(mg_area::ObjectKind::Creature, 0)],
            };
            for view in h.state_mut().area_views.values_mut() {
                view.selection = selection.clone();
            }
            for (name, key) in keys {
                h.state_mut().palette.selected = Some(*key);
                pictures_shown(h);
                let tail = if tall { "-tall" } else { "" };
                shoot(h, dir, &format!("w8-{name}-{at}{tail}"));
            }
        }
    }
}

/// M5's W8 (the owner's rulings "preview turn: a" and "fit: b"): a
/// blueprint's own Preview beside its tab docked at 320 in 1600 by 900,
/// framed (`w8-fit-NAME`), and its model's tab in a window of its own,
/// its picture wide (`-wide`): the full wagon, the long table, the
/// obelisk (a tall model) and a commoner, to see the size the fit gives;
/// and in `fit-sizes.txt` the distances each rule needs, by an oracle
/// ([`w8_needed`]). Into `screens/w8-fit/` (`MG_W8_FIT_DIR` names
/// another folder).
#[test]
#[ignore]
fn w8_fit_sizes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let name = std::env::var("MG_W8_FIT_DIR").unwrap_or_else(|_| "w8-fit".to_string());
    let dir = mg_testkit::output_dir("screens").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let wagon = ResKey::parse("plc_fullwagon", ResType::UTP).unwrap();
    let mut keys = vec![("fullwagon".to_string(), wagon)];
    {
        let game = h.state().game.as_deref().unwrap();
        let bytes = game.resman.get(&wagon).unwrap().into_owned();
        let ws = h.state_mut().ws.as_mut().unwrap();
        for (name, row) in [("w8_table", 732u32), ("w8_obelisk", 236)] {
            let mut g = mg_gff::Gff::read(&bytes).unwrap();
            g.root.set("Appearance", mg_gff::Value::Dword(row));
            let key = ResKey::parse(name, ResType::UTP).unwrap();
            ws.module.set(key, g.to_bytes().unwrap());
            keys.push((name.to_string(), key));
        }
    }
    keys.push(("commoner".to_string(), ResKey::parse("nw_comfemale", ResType::UTC).unwrap()));
    h.state_mut().settings.window_places = vec![
        ("placeable".to_string(), "middle".to_string()),
        ("creature".to_string(), "middle".to_string()),
    ];
    right_dock_width(&mut h, 320.0);
    let mut table = String::from(
        "model, picture (aspect): the framed distance; the distance needed (of the target) for \
         the first view's angle alone (U11), every yaw at its pitch (W8, \"fit: b\"), every yaw \
         and pitch (review D's round, taken back); the size framed against each (their \
         distance over the framed)\n",
    );
    for (name, key) in &keys {
        let source = mg_ui::model_view::Source::Resource(*key);
        let blueprint = mg_ui::Tab::Blueprint(*key);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(blueprint.clone()));
        pictures_shown(&mut h);
        shoot(&mut h, &dir, &format!("w8-fit-{name}"));
        table.push_str(&w8_sizes(&h, &source, name, "tall Preview"));
        // (Its model's tab, the blueprint's closed: in a window of its own
        // whose picture is about review D's 906 by 631.)
        h.state_mut().actions.push(mg_ui::Action::CloseTab(blueprint));
        let model = mg_ui::Tab::Model(*key);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(model.clone()));
        pictures_shown(&mut h);
        {
            let dock = &mut h.state_mut().dock;
            let found = dock.find_tab(&model).unwrap();
            let tab = dock.remove_tab(found).unwrap();
            let surface = dock.add_window(vec![tab]);
            dock.get_window_state_mut(surface)
                .unwrap()
                .set_position(egui::pos2(100.0, 80.0))
                .set_size(egui::vec2(920.0, 700.0));
        }
        pictures_shown(&mut h);
        shoot(&mut h, &dir, &format!("w8-fit-{name}-wide"));
        table.push_str(&w8_sizes(&h, &source, name, "wide picture"));
        h.state_mut().actions.push(mg_ui::Action::CloseTab(model));
        pictures_shown(&mut h);
    }
    eprint!("{table}");
    std::fs::write(dir.join("fit-sizes.txt"), table).unwrap();
}

/// [`w8_fit_sizes`]'s line for `source`'s view as it is now (`picture`
/// names where it is shown).
fn w8_sizes(
    h: &Harness<'_, Moonglow>,
    source: &mg_ui::model_view::Source,
    name: &str,
    picture: &str,
) -> String {
    let view = &h.state().model_views[source];
    let (orbit, points) = (view.orbit, view.reached());
    let shown = view.shown_at().unwrap();
    let aspect = shown.width() / shown.height();
    let yaws: Vec<f32> = (0..72).map(|i| (i as f32 * 5.0).to_radians()).collect();
    let pitches: Vec<f32> = (0..30).map(|i| -1.45 + 2.9 * i as f32 / 29.0).collect();
    let first = w8_needed(orbit, &points, aspect, &[orbit.yaw], &[orbit.pitch]);
    let at_pitch = w8_needed(orbit, &points, aspect, &yaws, &[orbit.pitch]);
    let every = w8_needed(orbit, &points, aspect, &yaws, &pitches);
    let framed = orbit.distance;
    format!(
        "{name}, {picture} ({aspect:.3}): framed {framed:.3}; {first:.3}, {at_pitch:.3}, \
         {every:.3}; size {:.2} of U11's, {:.2} of \"fit: b\"'s, {:.2} of review D's round's\n",
        first / framed,
        at_pitch / framed,
        every / framed,
    )
}

/// The least distance from `orbit`'s target at which `points` show whole
/// in a picture `aspect` wide to its height, the fit's room (1.08) round
/// them, at every one of `yaws` and `pitches` ([`w8_fit_sizes`]'s
/// oracle: by the projection the views draw with, apart from the fit).
fn w8_needed(
    orbit: mg_ui::area_view::Orbit,
    points: &[glam::Vec3],
    aspect: f32,
    yaws: &[f32],
    pitches: &[f32],
) -> f32 {
    let whole = |distance: f32| {
        pitches.iter().all(|&pitch| {
            yaws.iter().all(|&yaw| {
                let o = mg_ui::area_view::Orbit { yaw, pitch, distance, ..orbit };
                let camera = o.camera();
                let vp = camera.projection(aspect) * camera.view();
                points.iter().all(|p| {
                    mg_area::pick::project_by(vp, camera.near, *p).is_some_and(|q| {
                        (2.0 * q.x - 1.0).abs() * 1.08 <= 1.0
                            && (2.0 * q.y - 1.0).abs() * 1.08 <= 1.0
                    })
                })
            })
        })
    };
    let (mut low, mut high) = (0.01f32, 1.0f32);
    while !whole(high) {
        high *= 2.0;
    }
    for _ in 0..24 {
        let mid = 0.5 * (low + high);
        if whole(mid) { high = mid } else { low = mid }
    }
    high
}

/// M5's W8, second fix round (review D: in Light the lit edge went dark
/// beside the Preview's dark picture): the Right Dock's edge beside a
/// placeable's tab docked, its own Preview showing the long table, the
/// pointer over the edge 2 points outside it, in Dark and in Light
/// (`w8-seam-hover-dark`, `-light`), and a crop of the edge 3 times as big
/// (`-near`). Into `screens/w8-seam/`.
#[test]
#[ignore]
fn w8_seam_hover() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("w8-seam");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = shell_with_area(&root, egui::vec2(1600.0, 900.0));
    let wagon = ResKey::parse("plc_fullwagon", ResType::UTP).unwrap();
    let table = ResKey::parse("w8_table", ResType::UTP).unwrap();
    {
        let game = h.state().game.as_deref().unwrap();
        let bytes = game.resman.get(&wagon).unwrap().into_owned();
        let mut g = mg_gff::Gff::read(&bytes).unwrap();
        g.root.set("Appearance", mg_gff::Value::Dword(732));
        h.state_mut().ws.as_mut().unwrap().module.set(table, g.to_bytes().unwrap());
    }
    h.state_mut().settings.window_places = vec![("placeable".to_string(), "middle".to_string())];
    right_dock_width(&mut h, 320.0);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(table)));
    for (light, name) in [(false, "dark"), (true, "light")] {
        h.state_mut().settings.light_theme = light;
        pictures_shown(&mut h);
        let dock = h.state().right_dock_rect().unwrap();
        h.hover_at(egui::pos2(dock.left() - 2.0, dock.center().y));
        h.run_steps(3);
        let image = h.render().expect("render");
        image.save(dir.join(format!("w8-seam-hover-{name}.png"))).unwrap();
        let ppp = h.ctx.pixels_per_point();
        let near = egui::Rect::from_center_size(dock.left_center(), egui::vec2(120.0, 160.0));
        let crop = image::imageops::crop_imm(
            &image,
            (near.left() * ppp) as u32,
            (near.top() * ppp) as u32,
            (near.width() * ppp) as u32,
            (near.height() * ppp) as u32,
        )
        .to_image();
        let (w, h3) = (crop.width() * 3, crop.height() * 3);
        let big = image::imageops::resize(&crop, w, h3, image::imageops::FilterType::Nearest);
        big.save(dir.join(format!("w8-seam-hover-{name}-near.png"))).unwrap();
        h.hover_at(egui::pos2(dock.left() - 300.0, dock.center().y));
        h.run_steps(2);
    }
}

/// Colored icons (5.2.0, W7: Options › General › Colored icons): a module
/// with a blueprint of every kind, a script and a conversation, its area
/// open with a creature, a store and a chest placed, the Module panel, the
/// Outliner and the Palette in sight (`colored-icons-{on,off}-{dark,light}`;
/// the Palette on Creatures, so that Placeables is not the chosen type).
#[test]
#[ignore]
fn colored_icons() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_module::palette::BlueprintKind;
    use mg_module::{Module, ModuleLocation};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let dir = mg_testkit::output_dir("screens");
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m: Module = new_module(&game, "Colored Icons", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Camp".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let read = |name: &str, t: ResType| {
        let data = game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap();
        mg_gff::Gff::read(&data).unwrap().root
    };
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let place = |name: &str, t| instance(&placing, t, &read(name, t), at, &[]).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![place("nw_bandit001", ResType::UTC)]));
    g.root.set("StoreList", mg_gff::Value::List(vec![place("nw_storebar01", ResType::UTM)]));
    g.root.set("Placeable List", mg_gff::Value::List(vec![place("plc_chest1", ResType::UTP)]));
    m.set_gff(git, &g).unwrap();
    for (name, t, sig) in [
        ("my_bandit", ResType::UTC, *b"UTC "),
        ("my_door", ResType::UTD, *b"UTD "),
        ("my_encounter", ResType::UTE, *b"UTE "),
        ("my_item", ResType::UTI, *b"UTI "),
        ("my_chest", ResType::UTP, *b"UTP "),
        ("my_sound", ResType::UTS, *b"UTS "),
        ("my_store", ResType::UTM, *b"UTM "),
        ("my_trigger", ResType::UTT, *b"UTT "),
        ("my_waypoint", ResType::UTW, *b"UTW "),
        ("my_talk", ResType::DLG, *b"DLG "),
    ] {
        m.set(ResKey::parse(name, t).unwrap(), mg_gff::Gff::new(sig).to_bytes().unwrap());
    }
    m.set(ResKey::parse("my_script", ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    let path = mg_testkit::scratch_dir("screens-colored-icons").join("colored.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    for on in [true, false] {
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.set_render_state(rs.clone());
        app.settings.colored_icons = on;
        app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        app.settings.game_shaders = Some(false);
        app.open_module(&path);
        show_palette(&mut app);
        app.palette.kind = BlueprintKind::Creature;
        (app.palette.tiles, app.palette.custom) = (false, false);
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(30);
        let themes: &[bool] = if on { &[false, true] } else { &[false] };
        for &light in themes {
            let name = format!(
                "colored-icons-{}-{}",
                if on { "on" } else { "off" },
                if light { "light" } else { "dark" }
            );
            shoot_in(&mut h, &dir, &name, light);
        }
    }
}

/// Colored icons in the Resources panel, Quick Open and the hak editor
/// (5.2.0, W7's second round, the owner's ruling): a module of one
/// blueprint of each kind, a script and a conversation; the Resources
/// panel filtered to `bandit` (blueprints, scripts, conversations, models);
/// Quick Open with `my_` typed; a hak of a script, a sound, a creature, a
/// placeable, a conversation and a picture open in its editor
/// (`colored-icons-{resources,quick-open,hak}-{dark,light}`).
#[test]
#[ignore]
fn colored_icons_more() {
    use mg_module::hak_edit::{Hak, Source};
    use mg_module::{Module, ModuleLocation};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-colored-icons-more");
    let mut m = Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let kinds = [
        ("my_bandit", ResType::UTC, *b"UTC "),
        ("my_door", ResType::UTD, *b"UTD "),
        ("my_encounter", ResType::UTE, *b"UTE "),
        ("my_item", ResType::UTI, *b"UTI "),
        ("my_chest", ResType::UTP, *b"UTP "),
        ("my_sound", ResType::UTS, *b"UTS "),
        ("my_store", ResType::UTM, *b"UTM "),
        ("my_trigger", ResType::UTT, *b"UTT "),
        ("my_waypoint", ResType::UTW, *b"UTW "),
        ("my_talk", ResType::DLG, *b"DLG "),
    ];
    for (name, t, sig) in kinds {
        m.set(ResKey::parse(name, t).unwrap(), mg_gff::Gff::new(sig).to_bytes().unwrap());
    }
    m.set(ResKey::parse("my_script", ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    let path = scratch.join("colored.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let hak_path = scratch.join("zz_colored.hak");
    let mut hak = Hak::new();
    let gff = |sig: [u8; 4]| Source::Bytes(mg_gff::Gff::new(sig).to_bytes().unwrap().into());
    let tga = {
        let mut img = mg_image::Rgba::new(2, 1);
        img.data.copy_from_slice(&[255, 0, 0, 255, 0, 0, 255, 255]);
        mg_image::write_tga(&img)
    };
    let key = |n: &str, t| ResKey::parse(n, t).unwrap();
    hak.add_sources(vec![
        (key("zz_script", ResType::NSS), Source::Bytes(b"void main() { }\n".to_vec().into())),
        (key("zz_bandit", ResType::UTC), gff(*b"UTC ")),
        (key("zz_chest", ResType::UTP), gff(*b"UTP ")),
        (key("zz_talk", ResType::DLG), gff(*b"DLG ")),
        (key("zz_door", ResType::UTD), gff(*b"UTD ")),
        (key("zz_tex", ResType::TGA), Source::Bytes(tga.into())),
    ])
    .unwrap();
    hak.save(Some(&hak_path)).unwrap();
    let window = |resources: bool| {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.settings.colored_icons = true;
        app.settings.open_editors = mg_ui::OpenEditors::Tabs;
        app.settings.no_last_area = true;
        app.open_module(&path);
        if resources {
            app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Resources));
            app.browser.filter = "bandit".into();
        }
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(10);
        h
    };
    for light in [false, true] {
        let theme = if light { "light" } else { "dark" };
        let mut h = window(true);
        shoot_in(&mut h, &dir, &format!("colored-icons-resources-{theme}"), light);
        let mut h = window(false);
        h.state_mut().settings.light_theme = light;
        quick_open_typed(&mut h, "my_");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        shoot_in(&mut h, &dir, &format!("colored-icons-quick-open-{theme}"), light);
        let mut h = window(false);
        mg_ui::hak_view::open_at(h.state_mut(), &hak_path).unwrap();
        h.run_steps(10);
        shoot_in(&mut h, &dir, &format!("colored-icons-hak-{theme}"), light);
    }
}

/// File › Export Changed Resources… (Twohand's ask): the Export window
/// with what changed since the module was opened ticked, its line saying
/// so, and the notes under it (an area's other files ticked with it,
/// module.ifo left unticked, a resource removed).
#[test]
#[ignore]
fn export_changed_resources() {
    use mg_edit::{Command, Edit};
    use mg_gff::{Gff, Value};
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let mut m = mg_module::Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let key = |n: &str, t: ResType| ResKey::parse(n, t).unwrap();
    for area in ["harbor", "market", "temple"] {
        m.set(key(area, ResType::ARE), Gff::new(*b"ARE ").to_bytes().unwrap());
        m.set(key(area, ResType::GIT), Gff::new(*b"GIT ").to_bytes().unwrap());
        m.set(key(area, ResType::GIC), Gff::new(*b"GIC ").to_bytes().unwrap());
    }
    for script in ["harbor_enter", "market_bell", "old_test"] {
        m.set(key(script, ResType::NSS), b"void main() {}\n".to_vec());
    }
    let path = dir.join("changed.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 680.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    settle(&mut h);
    let set = |k: ResKey, data: &[u8]| Edit::SetResource { key: k, data: Some(data.to_vec()) };
    let tag = |t: &str| Edit::SetField {
        key: key("harbor", ResType::GIT),
        path: GffPath::root(),
        label: "Tag".into(),
        value: Some(Value::String(t.as_bytes().to_vec())),
    };
    let xp = Edit::SetField {
        key: key("module", ResType::IFO),
        path: GffPath::root(),
        label: "Mod_XPScale".into(),
        value: Some(Value::Byte(50)),
    };
    let edits = vec![
        tag("HARBOR"),
        set(key("market_bell", ResType::NSS), b"void main() { /* rung */ }\n"),
        set(key("guard_post", ResType::NSS), b"void main() {}\n"),
        set(key("gate_guard", ResType::UTC), &Gff::new(*b"UTC ").to_bytes().unwrap()),
        xp,
        Edit::SetResource { key: key("old_test", ResType::NSS), data: None },
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(Command::new("Edits", edits)));
    h.state_mut().actions.push(mg_ui::Action::ExportChangedDialog);
    settle(&mut h);
    shoot(&mut h, &dir, "export-changed-resources");
}

/// Floating windows minimized to the Status Bar (docs/manual/02-main-window.md):
/// Chapter 1's `map_m1q1a` at 1600 by 900, a script and a creature's
/// Properties floating over it (`minimize-before`); both minimized, their
/// chips after the hints, before the counts (`minimize-after`); at 1000 wide the hints given way
/// (`minimize-1000`); at 560 the chips' icons alone (`minimize-560`).
#[test]
#[ignore]
fn minimized_windows() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let path = root.join("data/nwm/Chapter1.nwm");
    let module = mg_module::Module::open(&path).unwrap();
    let script = *module.keys_of(ResType::NSS).min().unwrap();
    let creature = *module.keys_of(ResType::UTC).min().unwrap();
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.hide_log = true;
    app.open_module(&path);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run_steps(3);
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(30);
    let tabs = [mg_ui::Tab::Script(script), mg_ui::Tab::Blueprint(creature)];
    for tab in &tabs {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        h.run_steps(20);
    }
    shoot(&mut h, &dir, "minimize-before");
    for tab in &tabs {
        h.state_mut().actions.push(mg_ui::Action::MinimizeWindow(tab.clone(), true));
        h.run_steps(10);
    }
    assert_eq!(h.state().minimized_windows().len(), 2);
    shoot(&mut h, &dir, "minimize-after");
    // (The hints give way first, then the chips' words.)
    h.set_size(egui::vec2(1000.0, 900.0));
    h.run_steps(20);
    shoot(&mut h, &dir, "minimize-1000");
    h.set_size(egui::vec2(560.0, 900.0));
    h.run_steps(20);
    shoot(&mut h, &dir, "minimize-560");
}

/// The Left Dock beside an area with the Outliner shown and folded to its
/// header by its chevron (Taro49's report, the owner's ruling of
/// 2026-11-28, option B), Chapter1's 113 areas in the tree: the window
/// whole (`window_<name>.png`) and the dock cropped (`dock_<name>.png`)
/// in `screens/outliner-fold/`.
#[test]
#[ignore]
fn shell_outliner_folded() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("outliner-fold");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let size = egui::vec2(1600.0, 1000.0);
    let mut h = shell_with_area(&root, size);
    unfold_left_dock(&mut h);
    for (name, chevron) in [("shown", None), ("folded", Some(mg_ui::FOLD_OUTLINER))] {
        if let Some(chevron) = chevron {
            h.get_by_label(mg_ui::OUTLINER).get_by_label(chevron).click();
            frames_until(&mut h, "the Outliner folded", |h| {
                h.query_by_label(mg_ui::UNFOLD_OUTLINER).is_some()
            });
        }
        h.hover_at(egui::pos2(800.0, 500.0));
        h.run_steps(10);
        shoot(&mut h, &dir, &format!("window_{name}"));
        let dock = h.state().left_dock_rect().expect("the Left Dock");
        let image = h.render().expect("render");
        let ppp = image.width() as f32 / size.x;
        let (x, y) = ((dock.left() * ppp) as u32, (dock.top() * ppp) as u32);
        let (w, hh) = ((dock.width() * ppp) as u32, (dock.height() * ppp) as u32);
        let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        crop.save(picture_dir(&dir).join(format!("dock_{name}.png"))).unwrap();
    }
}

/// The groups under the Areas group hidden by a double click on the grip
/// at the areas' foot (the owner's ruling on 5.7.0's fixes), with an
/// area open and the Outliner under the Module panel: before, hidden (the
/// grip a bar just over the Outliner), and shown again by a double click
/// there. The dock cropped in `screens/areas-alone/`.
#[test]
#[ignore]
fn areas_alone_by_double_click() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("areas-alone");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let size = egui::vec2(1600.0, 1000.0);
    let mut h = shell_with_area(&root, size);
    unfold_left_dock(&mut h);
    h.run_steps(10);
    let dock_shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let dock = h.state().left_dock_rect().expect("the Left Dock");
        let image = h.render().expect("render");
        let ppp = image.width() as f32 / size.x;
        let (x, y) = ((dock.left() * ppp) as u32, (dock.top() * ppp) as u32);
        let (w, hh) = ((dock.width() * ppp) as u32, (dock.height() * ppp) as u32);
        let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        crop.save(picture_dir(&dir).join(format!("{name}.png"))).unwrap();
    };
    let double_click = |h: &mut Harness<'_, Moonglow>| {
        let at = h.get_by_label("Resize the Areas Group").rect().center();
        h.hover_at(at);
        h.run_steps(1);
        let now = h.ctx.input(|i| i.time);
        h.input_mut().time = Some(now + 1.0);
        h.run_steps(1);
        h.input_mut().time = None;
        for pressed in [true, false, true, false] {
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(10);
    };
    dock_shot(&mut h, "01-shown");
    double_click(&mut h);
    assert!(h.state().settings.areas_alone, "hidden");
    dock_shot(&mut h, "02-hidden");
    double_click(&mut h);
    assert!(!h.state().settings.areas_alone, "shown");
    dock_shot(&mut h, "03-shown-again");
}

/// The Areas group opened out (the default) beside fitted, with a module
/// of 300 areas made here (`MG_AREAS`): the tree at its top and its end, the other
/// groups hidden, filtered, an area far down brought into view, with the
/// Outliner under the panel (an area open) and folded, the handle's tip
/// and its menu. The Left Dock cropped in `screens/areas-open/`.
#[test]
#[ignore]
fn areas_opened_out() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_ui::AreasHeight;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("areas-open");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Many Areas", &mut rng).unwrap();
    let mut areas = Vec::new();
    // (`MG_AREAS=2000`: so many instead.)
    let count = std::env::var("MG_AREAS").ok().and_then(|n| n.parse().ok()).unwrap_or(300);
    for i in 0..count {
        let spec = AreaSpec {
            name: format!("District {i:03}"),
            tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
            width: 2,
            height: 2,
        };
        areas.push(add_area(&mut m, &game, &spec, &mut rng).unwrap());
    }
    areas.sort();
    let path = mg_testkit::scratch_dir("areas-open-module").join("many.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let size = egui::vec2(1600.0, 900.0);
    let mut h = shell_window(&root, size);
    h.state_mut().open_module(&path);
    h.run_steps(10);
    let dock_shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let dock = h.state().left_dock_rect().expect("the Left Dock");
        let image = h.render().expect("render");
        let ppp = image.width() as f32 / size.x;
        let (x, y) = ((dock.left() * ppp) as u32, (dock.top() * ppp) as u32);
        // (As wide again beside the dock: a menu or a tip.)
        let (w, hh) = ((dock.width() * 2.0 * ppp) as u32, (dock.height() * ppp) as u32);
        let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        crop.save(picture_dir(&dir).join(format!("{name}.png"))).unwrap();
    };
    let tab = mg_ui::Tab::Area(areas[0]);
    for (height, what) in [(AreasHeight::Fit, "fit"), (AreasHeight::Open, "open")] {
        for outliner in [false, true] {
            if outliner {
                h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
            }
            for (alone, with) in [(false, ""), (true, "_alone")] {
                h.state_mut().settings.areas_height = height;
                h.state_mut().settings.areas_alone = alone;
                let pane = if outliner { "_outliner" } else { "" };
                let end = if height == AreasHeight::Fit { areas[0] } else { areas[count - 1] };
                for (to, place) in
                    [(areas[0], "_top"), (areas[count / 2], "_middle"), (end, "_end")]
                {
                    h.state_mut().tree_reveal =
                        Some((mg_resman::ResKey::new(to, mg_core::ResType::ARE), false));
                    h.run_steps(20);
                    h.hover_at(egui::pos2(900.0, 500.0));
                    h.run_steps(10);
                    dock_shot(&mut h, &format!("{what}{pane}{with}{place}"));
                }
            }
            h.state_mut().settings.areas_alone = false;
            let pane = if outliner { "_outliner" } else { "" };
            for (typed, found) in [("2", "_filter_many"), ("district17", "_filter_few")] {
                h.get_by_label("Filter Module Tree").click();
                h.run_steps(3);
                h.event(egui::Event::Text(typed.into()));
                h.run_steps(20);
                dock_shot(&mut h, &format!("{what}{pane}{found}"));
                h.get_by_label("Clear Filter").click();
                h.run_steps(20);
            }
            if outliner {
                let fold = h.get_by_label(mg_ui::OUTLINER).get_by_label(mg_ui::FOLD_OUTLINER);
                fold.click();
                h.run_steps(10);
                dock_shot(&mut h, &format!("{what}_outliner_folded"));
                let fold = h.get_by_label(mg_ui::UNFOLD_OUTLINER);
                fold.click();
                h.run_steps(10);
                h.state_mut().actions.push(mg_ui::Action::CloseTab(tab.clone()));
                h.run_steps(10);
            }
        }
    }
    // The handle's tip and its menu, fitted.
    h.state_mut().settings.areas_height = AreasHeight::Fit;
    h.run_steps(10);
    let at = h.get_by_label("Resize the Areas Group").rect().center();
    h.hover_at(at);
    for _ in 0..30 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    dock_shot(&mut h, "handle_tip");
    h.get_by_label("Resize the Areas Group").click_secondary();
    h.run_steps(10);
    dock_shot(&mut h, "handle_menu");
    h.key_press(egui::Key::Escape);
    h.run_steps(5);
    // A drag from opened out: the handle under the last area, taken up a
    // row, held and let go (nothing is dragged there); what its tip says
    // then, and its menu.
    h.state_mut().settings.areas_height = AreasHeight::Open;
    h.run_steps(10);
    let last = mg_resman::ResKey::new(areas[count - 1], mg_core::ResType::ARE);
    h.state_mut().tree_reveal = Some((last, false));
    h.run_steps(20);
    let over = h.get_by_label("Module Tree Rows").rect().center();
    h.hover_at(over);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.run_steps(20);
    dock_shot(&mut h, "drag_1_before");
    let at = h.get_by_label("Resize the Areas Group").rect().center();
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.hover_at(at);
    h.run_steps(2);
    h.event(button(at, true));
    h.run_steps(2);
    let to = at - egui::vec2(0.0, 22.0);
    for y in [8.0, 15.0, 22.0] {
        h.hover_at(at - egui::vec2(0.0, y));
        h.run_steps(2);
    }
    dock_shot(&mut h, "drag_2_held");
    h.event(button(to, false));
    h.run_steps(10);
    eprintln!("after the drag from Open Out: {:?}", h.state().settings.areas_height);
    h.hover_at(egui::pos2(900.0, 500.0));
    h.run_steps(5);
    dock_shot(&mut h, "drag_3_let_go");
    let grip = h.get_by_label("Resize the Areas Group").rect().center();
    h.hover_at(grip);
    for _ in 0..30 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    dock_shot(&mut h, "drag_4_tip");
    h.get_by_label("Resize the Areas Group").click_secondary();
    h.run_steps(10);
    dock_shot(&mut h, "drag_5_menu");
}

/// The owner's report on 5.7.0: the Areas group's grip in the Module
/// panel over the Outliner (Chapter1's 113 areas) dragged far down, held
/// and let go; the Outliner folded with that height kept and the tree
/// scrolled to its end over a group's row; the grip dragged with the
/// Outliner folded, and the Outliner unfolded again; and the seam between
/// the Module panel and the Outliner dragged far down and up. The dock
/// cropped in `screens/areas-grip/`.
#[test]
#[ignore]
fn areas_grip_dragged() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("areas-grip");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let size = egui::vec2(1600.0, 1000.0);
    let mut h = shell_with_area(&root, size);
    unfold_left_dock(&mut h);
    h.run_steps(10);
    let dock_shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let dock = h.state().left_dock_rect().expect("the Left Dock");
        let image = h.render().expect("render");
        let ppp = image.width() as f32 / size.x;
        let (x, y) = ((dock.left() * ppp) as u32, (dock.top() * ppp) as u32);
        let (w, hh) = ((dock.width() * ppp) as u32, (dock.height() * ppp) as u32);
        let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
        crop.save(picture_dir(&dir).join(format!("{name}.png"))).unwrap();
    };
    // (Pressed at `from`, moved `by` in 20-point steps, shot while held
    // as `held`, let go and shot as `gone`.)
    let drag =
        |h: &mut Harness<'_, Moonglow>, from: egui::Pos2, by: f32, held: &str, gone: &str| {
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            h.event(egui::Event::PointerMoved(from));
            h.run_steps(2);
            h.event(button(from, true));
            h.run_steps(2);
            let mut at = from;
            for _ in 0..(by.abs() / 20.0) as usize {
                at.y += 20.0 * by.signum();
                h.event(egui::Event::PointerMoved(at));
                h.run_steps(2);
            }
            dock_shot(h, held);
            h.event(button(at, false));
            h.run_steps(10);
            dock_shot(h, gone);
        };
    let grip = |h: &Harness<'_, Moonglow>| h.get_by_label("Resize the Areas Group").rect().center();
    dock_shot(&mut h, "01-start");
    let at = grip(&h);
    drag(&mut h, at, 1200.0, "02-held-1200-down", "03-let-go");
    eprintln!("areas height after the drag: {:?}", h.state().settings.areas_height);
    // The Outliner folded, the height kept; the tree scrolled to its end
    // over a group's row.
    h.get_by_label(mg_ui::OUTLINER).get_by_label(mg_ui::FOLD_OUTLINER).click();
    frames_until(&mut h, "the Outliner folded", |h| {
        h.query_by_label(mg_ui::UNFOLD_OUTLINER).is_some()
    });
    h.run_steps(5);
    dock_shot(&mut h, "04-folded");
    // (A group's row under the areas: a row under the grip, else near the
    // dock's foot, over the Outliner's header.)
    let over = match h.query_by_label("Resize the Areas Group") {
        Some(g) => g.rect().center() + egui::vec2(0.0, 30.0),
        None => h.get_by_label(mg_ui::OUTLINER).rect().left_top() + egui::vec2(60.0, -40.0),
    };
    h.hover_at(over);
    for _ in 0..40 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -200.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    h.run_steps(5);
    dock_shot(&mut h, "05-folded-tree-scrolled");
    // The grip dragged with the Outliner folded, then unfolded.
    if let Some(g) = h.query_by_label("Resize the Areas Group") {
        let at = g.rect().center();
        drag(&mut h, at, 1200.0, "06-folded-held", "07-folded-let-go");
    } else {
        eprintln!("no grip with the Outliner folded");
    }
    h.get_by_label(mg_ui::UNFOLD_OUTLINER).click();
    frames_until(&mut h, "the Outliner back", |h| h.query_by_label(mg_ui::FOLD_OUTLINER).is_some());
    h.run_steps(5);
    dock_shot(&mut h, "08-unfolded");
    // The seam between the Module panel and the Outliner (reading b).
    let seam = h.get_by_label(mg_ui::OUTLINER).rect().top() - 2.0;
    let x = h.state().left_dock_rect().unwrap().center().x;
    drag(&mut h, egui::pos2(x, seam), 1200.0, "09-seam-held-down", "10-seam-down");
    let seam = h.get_by_label(mg_ui::OUTLINER).rect().top() - 2.0;
    drag(&mut h, egui::pos2(x, seam), -1200.0, "11-seam-held-up", "12-seam-up");
}

/// The owner's report on 5.7.0: the Right Dock beside an area (the Palette
/// over Preview and Properties) as the selection changes: a creature, none,
/// a placeable, none again; cropped in `screens/palette-half/`.
#[test]
#[ignore]
fn palette_lower_half_selection() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("palette-half");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    for (wide, size) in [(false, egui::vec2(1600.0, 1000.0)), (true, egui::vec2(3440.0, 1440.0))] {
        let mut h = shell_with_area(&root, size);
        let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
        let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
            let name = format!("{}{name}", if wide { "wide-" } else { "" });
            let name = name.as_str();
            let dock = h.state().right_dock_rect().expect("the Right Dock");
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / size.x;
            let (x, y) = ((dock.left() * ppp) as u32, (dock.top() * ppp) as u32);
            let (w, hh) = ((dock.width() * ppp) as u32, (dock.height() * ppp) as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, hh).to_image();
            crop.save(picture_dir(&dir).join(format!("{name}.png"))).unwrap();
        };
        use mg_area::ObjectKind;
        // (A blueprint chosen in the Placeables palette, the gallery as the
        // owner has it, the Preview in front, then the area's selection.)
        h.state_mut().settings.palette_gallery = true;
        h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Placeable;
        h.run_steps(10);
        shot(&mut h, "0a-placeables");
        h.state_mut().palette.selected = Some(ResKey::parse("plc_bench", ResType::UTP).unwrap());
        h.run_steps(10);
        shot(&mut h, "0b-bench-chosen");
        h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
        h.run_steps(10);
        shot(&mut h, "0c-preview");
        h.state_mut().palette.selected = None;
        h.run_steps(10);
        shot(&mut h, "0d-bench-let-go");
        h.state_mut().palette.selected = Some(ResKey::parse("plc_bench", ResType::UTP).unwrap());
        h.run_steps(10);
        for (name, selection) in [
            ("1-creature", vec![(ObjectKind::Creature, 0)]),
            ("2-none", vec![]),
            ("3-placeable", vec![(ObjectKind::Placeable, 0)]),
            ("4-none", vec![]),
            ("5-placeable", vec![(ObjectKind::Placeable, 0)]),
        ] {
            h.state_mut().area_views.get_mut(&area).unwrap().selection = selection;
            h.run_steps(10);
            shot(&mut h, name);
        }
    }
}

/// The lists of an armor's colors opened, the armor's and a part's own,
/// with the game's palettes (176 rows) and with a `pal_cloth01` of 256,
/// of 128, of 40 and of 1 in the user folder's override; at 1 and 2 scales.
#[test]
#[ignore]
fn item_color_lists_by_the_palettes_rows() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-color-lists");
    for rows in [176u32, 256, 128, 40, 1] {
        let user = mg_testkit::scratch_dir(&format!("screens-color-lists-{rows}"));
        std::fs::create_dir_all(user.join("override")).unwrap();
        if rows != 176 {
            let mut pal = mg_image::Rgba::new(256, rows);
            for (i, p) in pal.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let (x, y) = (i as u32 % 256, i as u32 / 256);
                let [r, g, b] =
                    [y * 7, y * 13 + 80, y * 3 + 160].map(|c| (c % 256) * (x + 64) / 320);
                p.copy_from_slice(&[r as u8, g as u8, b as u8, 255]);
            }
            std::fs::write(user.join("override/pal_cloth01.tga"), mg_image::write_tga(&pal))
                .unwrap();
        }
        for (shown, what, scale) in
            [("200", "Cloth 1", 1.0), ("210", "Torso Cloth 1", 1.0), ("200", "Cloth 1", 2.0)]
        {
            let mut app = Moonglow::new(
                Some(GameInstall::new(&root, Some(user.clone()), "en")),
                Box::new(NoDialogs::default()),
            );
            let key = ResKey::parse("nw_aarcl001", ResType::UTI).unwrap();
            let data = app.game.as_deref().unwrap().resman.get(&key).unwrap();
            let mut gff = mg_gff::Gff::read(&data).unwrap();
            gff.root.set("Cloth1Color", mg_gff::Value::Byte(200));
            gff.root.set("APart_7_Col_2", mg_gff::Value::Byte(210));
            let mut m = mg_module::Module::new();
            m.set(key, gff.to_bytes().unwrap());
            let path = dir.join(format!("colors{rows}{what}{scale}.mod"));
            m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
            app.open_module(&path);
            app.blueprint_pages.insert((key, GffPath::root()), "Appearance");
            app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
            let mut h = Harness::builder()
                .with_size(egui::vec2(1000.0, 860.0))
                .with_pixels_per_point(scale)
                .wgpu()
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            settle(&mut h);
            let combo = egui::accesskit::Role::ComboBox;
            (h.get_all_by_value(shown).find(|n| n.accesskit_node().role() == combo))
                .unwrap()
                .click();
            settle(&mut h);
            let name = format!("{rows}-{what}-{scale}x");
            shoot(&mut h, &dir, &name);
            // The list's end.
            let of = format!("{what} ");
            h.query_all_by(|n| n.label().is_some_and(|l| l.starts_with(&of)))
                .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .rfind(|n| n.accesskit_node().label().unwrap()[of.len()..].parse::<u8>().is_ok())
                .unwrap()
                .scroll_to_me();
            settle(&mut h);
            shoot(&mut h, &dir, &format!("{name}-end"));
        }
    }
}

/// GitHub issue 57: the module tree's Left Dock with an area's tab open,
/// after it is closed, and after another area's row is clicked: one row
/// marked, then none, then the one clicked (two were, the report).
/// Scale 1 and 2, in `screens/tree-mark-57/`.
#[test]
#[ignore]
fn tree_mark_after_the_tab_closes() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("tree-mark-57");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    for scale in [1.0, 2.0] {
        let size = egui::vec2(1400.0, 860.0);
        let rs = egui_kittest::wgpu::create_render_state(
            mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.set_render_state(rs.clone());
        app.settings.no_last_area = true;
        app.open_module(&root.join("data/nwm/Chapter1.nwm"));
        let mut h = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(scale)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        themed(&mut h);
        unfold_left_dock(&mut h);
        h.run_steps(3);
        let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
            h.hover_at(egui::pos2(1000.0, 500.0));
            settle(h);
            let dock = h.state().left_dock_rect().expect("the Left Dock");
            let image = h.render().expect("render");
            let [x, y, w, t] = [dock.left(), dock.top(), dock.width(), dock.height() / 2.0]
                .map(|v| (v * scale) as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, t).to_image();
            crop.save(picture_dir(&dir).join(format!("{name}@{scale}x.png"))).unwrap();
        };
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
        h.run_steps(10);
        shot(&mut h, "1-open");
        h.state_mut().actions.push(mg_ui::Action::CloseTab(mg_ui::Tab::Area(area)));
        h.run_steps(6);
        shot(&mut h, "2-closed");
        // Another area's row clicked.
        h.get_by_label("Module Tree Rows").get_by_label("m1q3a").click();
        h.run_steps(4);
        shot(&mut h, "3-another-chosen");
    }
}

/// El Grillo's three reports on the Areas group's line (5.11.0), as he
/// did them, with 300 areas, fitted and opened out: the line dragged
/// down as far as it goes, the groups hidden and something typed in the
/// Filter, the line then dragged and double-clicked, and the Areas group
/// closed while they are hidden (and the Filter finding nothing). The
/// Left Dock cropped in `screens/areas-grillo/`.
#[test]
#[ignore]
fn areas_line_as_reported() {
    use mg_module::ModuleLocation;
    use mg_module::new::{AreaSpec, add_area, new_module};
    use mg_ui::AreasHeight;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("areas-grillo");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let game = mg_rules::GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Many Areas", &mut rng).unwrap();
    for i in 0..300 {
        let spec = AreaSpec {
            name: format!("House {i:03}"),
            tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
            width: 2,
            height: 2,
        };
        add_area(&mut m, &game, &spec, &mut rng).unwrap();
    }
    let path = mg_testkit::scratch_dir("areas-grillo-module").join("many.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let size = egui::vec2(1600.0, 900.0);
    for (height, what) in [(AreasHeight::Fit, "fit"), (AreasHeight::Open, "open")] {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.areas_height = height;
        h.state_mut().open_module(&path);
        h.run_steps(10);
        let line = |h: &Harness<'_, Moonglow>| {
            h.query_by_label("Resize the Areas Group").map(|n| n.rect().center())
        };
        let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
            h.hover_at(egui::pos2(1000.0, 500.0));
            h.run_steps(10);
            let dock = h.state().left_dock_rect().expect("the Left Dock");
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / size.x;
            let [x, y, w, t] =
                [dock.left(), dock.top(), dock.width(), dock.height()].map(|v| (v * ppp) as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, t).to_image();
            crop.save(picture_dir(&dir).join(format!("{what}_{name}.png"))).unwrap();
            let s = &h.state().settings;
            println!(
                "{what}_{name}: line {:?}, hidden {}, {:?}",
                line(h),
                s.areas_alone,
                s.areas_height
            );
        };
        let drag = |h: &mut Harness<'_, Moonglow>, by: f32| {
            let Some(at) = line(h) else { return };
            let to = egui::pos2(at.x, (at.y + by).min(size.y - 30.0));
            h.hover_at(at);
            h.run_steps(1);
            h.drag_at(at);
            for i in 1..=8 {
                h.hover_at(at.lerp(to, i as f32 / 8.0));
                h.run_steps(1);
            }
            h.drop_at(to);
            h.run_steps(10);
        };
        let double_click = |h: &mut Harness<'_, Moonglow>| {
            let Some(at) = line(h) else { return };
            h.hover_at(at);
            h.run_steps(1);
            let now = h.ctx.input(|i| i.time);
            h.input_mut().time = Some(now + 1.0);
            h.run_steps(1);
            h.input_mut().time = None;
            for pressed in [true, false, true, false] {
                h.input_mut().events.push(egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            h.run_steps(10);
        };
        let filter = |h: &mut Harness<'_, Moonglow>, typed: &str| {
            h.get_by_label("Filter Module Tree").click();
            h.run_steps(3);
            h.event(egui::Event::Text(typed.into()));
            h.run_steps(20);
        };
        shot(&mut h, "1a_first");
        drag(&mut h, 400.0);
        shot(&mut h, "1b_dragged_down");
        // (As he had it: put away before.)
        h.state_mut().settings.areas_alone = true;
        h.run_steps(10);
        shot(&mut h, "2a_hidden");
        filter(&mut h, "house");
        shot(&mut h, "2b_typed");
        drag(&mut h, 400.0);
        shot(&mut h, "2c_typed_dragged");
        double_click(&mut h);
        shot(&mut h, "2d_typed_double_click");
        h.get_by_label("Clear Filter").click();
        h.run_steps(20);
        shot(&mut h, "2e_cleared");
        h.state_mut().settings.areas_alone = true;
        filter(&mut h, "house01");
        shot(&mut h, "2f_typed_few");
        h.get_by_label("Clear Filter").click();
        h.run_steps(20);
        filter(&mut h, "zqxw");
        shot(&mut h, "2g_typed_none");
        h.get_by_label("Clear Filter").click();
        h.run_steps(20);
        let group = h.get_by_label("Module Tree Rows").get_by_label_contains("Areas (");
        group.click();
        h.run_steps(30);
        shot(&mut h, "3a_closed");
        double_click(&mut h);
        shot(&mut h, "3b_closed_double_click");
    }
    // The line dragged (the owner's ruling of 2026-12-01): at its middle,
    // at the foot and back up, the pointer down; with a filter; closed; the
    // groups wheeled to their end. In a tall, a short and the least window
    // and over a narrow dock.
    for (what, size) in [
        ("tall", egui::vec2(1600.0, 1300.0)),
        ("window", egui::vec2(1600.0, 900.0)),
        ("short", egui::vec2(1600.0, 560.0)),
        ("least", egui::vec2(800.0, 500.0)),
    ] {
        let mut h = shell_window(&root, size);
        h.state_mut().settings.areas_height = AreasHeight::Fit;
        h.state_mut().open_module(&path);
        h.run_steps(10);
        if h.state().left_dock_rect().is_none_or(|r| r.width() < 100.0) {
            unfold_left_dock(&mut h);
            h.run_steps(10);
        }
        let grip = |h: &Harness<'_, Moonglow>| {
            h.query_by_label("Resize the Areas Group").map(|n| n.rect().center())
        };
        let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
            h.run_steps(10);
            let dock = h.state().left_dock_rect().expect("the Left Dock");
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / size.x;
            let [x, y, w, t] =
                [dock.left(), dock.top(), dock.width(), dock.height()].map(|v| (v * ppp) as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, t).to_image();
            crop.save(picture_dir(&dir).join(format!("drag_{what}_{name}.png"))).unwrap();
            let s = &h.state().settings;
            let at = grip(h).map(|p| p.y);
            println!("drag_{what}_{name}: line {at:?}, {}, {:?}", s.areas_alone, s.areas_height);
        };
        shot(&mut h, "0_start");
        // (The bar's place, for the foot; then back as it was.)
        h.state_mut().settings.areas_alone = true;
        h.run_steps(10);
        let foot = grip(&h).expect("the bar").y;
        h.state_mut().settings.areas_alone = false;
        h.run_steps(10);
        let Some(at) = grip(&h) else {
            println!("drag_{what}: no line");
            continue;
        };
        let mid = (at.y + foot) / 2.0;
        h.hover_at(at);
        h.run_steps(2);
        h.drag_at(at);
        h.run_steps(2);
        for (name, y) in [
            ("1_middle", mid),
            ("2_over_the_snap", foot - mg_uikit::metrics::ROW_HEIGHT),
            ("3_at_the_foot", foot),
            ("4_back_up", mid),
        ] {
            h.hover_at(egui::pos2(at.x, y - 8.0));
            h.run_steps(2);
            h.hover_at(egui::pos2(at.x, y));
            shot(&mut h, name);
        }
        h.drop_at(egui::pos2(at.x, mid));
        h.hover_at(egui::pos2(size.x - 100.0, size.y / 2.0));
        shot(&mut h, "5_let_go");
        for (name, typed) in [("6_filter_much", "house"), ("7_filter_few", "house01")] {
            h.get_by_label("Filter Module Tree").click();
            h.run_steps(3);
            h.event(egui::Event::Text(typed.into()));
            h.run_steps(20);
            shot(&mut h, name);
            h.get_by_label("Clear Filter").click();
            h.run_steps(20);
        }
        let wheel = |h: &mut Harness<'_, Moonglow>, y: f32| {
            h.hover_at(egui::pos2(at.x, y));
            for _ in 0..20 {
                h.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -200.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                });
                h.run_steps(2);
            }
        };
        if let Some(line) = grip(&h) {
            wheel(&mut h, line.y + 14.0);
            h.hover_at(egui::pos2(size.x - 100.0, size.y / 2.0));
            shot(&mut h, "8_groups_wheeled_to_their_end");
        }
        h.get_by_label("Module Tree Rows").get_by_label_contains("Areas (").click();
        h.run_steps(30);
        shot(&mut h, "9_closed");
    }
    // Opened out, the default since the owner's ruling of 2026-12-01: the
    // bar at the foot, dragged up (held, let go), the Filter, the areas
    // closed, a double click; and a module of a few areas and of none,
    // first and with a script's name typed.
    let made = |name: &str, n: usize| {
        let mut rng = fastrand::Rng::with_seed(7);
        let mut m = new_module(&game, name, &mut rng).unwrap();
        for i in 0..n {
            let spec = AreaSpec {
                name: format!("House {i:03}"),
                tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
                width: 2,
                height: 2,
            };
            add_area(&mut m, &game, &spec, &mut rng).unwrap();
        }
        for script in ["on_enter", "on_leave", "house_door"] {
            let key = ResKey::parse(script, ResType::NSS).unwrap();
            m.set(key, b"void main() { }\n".to_vec());
        }
        let path = mg_testkit::scratch_dir(&format!("areas-grillo-{n}")).join("m.mod");
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        path
    };
    for (n, what) in [(300, "openout"), (3, "openout_three"), (0, "openout_none")] {
        let path = made("Opened Out", n);
        let mut h = shell_window(&root, size);
        h.state_mut().open_module(&path);
        h.run_steps(10);
        if h.state().left_dock_rect().is_none_or(|r| r.width() < 100.0) {
            unfold_left_dock(&mut h);
            h.run_steps(10);
        }
        let grip = |h: &Harness<'_, Moonglow>| {
            h.query_by_label("Resize the Areas Group").map(|n| n.rect().center())
        };
        let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
            h.run_steps(10);
            let dock = h.state().left_dock_rect().expect("the Left Dock");
            let image = h.render().expect("render");
            let ppp = image.width() as f32 / size.x;
            let [x, y, w, t] =
                [dock.left(), dock.top(), dock.width(), dock.height()].map(|v| (v * ppp) as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, t).to_image();
            crop.save(picture_dir(&dir).join(format!("{what}_{name}.png"))).unwrap();
            let s = &h.state().settings;
            let at = grip(h).map(|p| p.y);
            println!("{what}_{name}: line {at:?}, {}, {:?}", s.areas_hidden(), s.areas_height);
        };
        let filter = |h: &mut Harness<'_, Moonglow>, typed: &str| {
            h.get_by_label("Filter Module Tree").click();
            h.run_steps(3);
            h.event(egui::Event::Text(typed.into()));
            h.run_steps(20);
        };
        let clear = |h: &mut Harness<'_, Moonglow>| {
            h.get_by_label("Clear Filter").click();
            h.run_steps(20);
        };
        shot(&mut h, "1_first");
        filter(&mut h, "house_door");
        shot(&mut h, "2_script_typed");
        clear(&mut h);
        if n < 300 {
            continue;
        }
        filter(&mut h, "house01");
        shot(&mut h, "3_filter_few");
        clear(&mut h);
        h.get_by_label("Module Tree Rows").get_by_label_contains("Areas (").click();
        h.run_steps(30);
        shot(&mut h, "4_closed");
        h.get_by_label("Module Tree Rows").get_by_label_contains("Areas (").click();
        h.run_steps(30);
        let at = grip(&h).expect("the bar");
        h.hover_at(at);
        h.run_steps(2);
        h.drag_at(at);
        h.run_steps(2);
        let up = egui::pos2(at.x, at.y - 300.0);
        for i in 1..=8 {
            h.hover_at(at.lerp(up, i as f32 / 8.0));
            h.run_steps(2);
        }
        shot(&mut h, "5_dragged_up_held");
        h.drop_at(up);
        h.hover_at(egui::pos2(size.x - 100.0, size.y / 2.0));
        shot(&mut h, "6_dragged_up_let_go");
        filter(&mut h, "house");
        shot(&mut h, "7_dragged_up_filter");
        clear(&mut h);
        h.state_mut().settings.set_areas_hidden(true);
        h.state_mut().settings.areas_height = AreasHeight::Open;
        h.state_mut().settings.areas_alone = false;
        h.run_steps(10);
        let at = grip(&h).expect("the bar");
        h.hover_at(at);
        h.run_steps(1);
        let now = h.ctx.input(|i| i.time);
        h.input_mut().time = Some(now + 1.0);
        h.run_steps(1);
        h.input_mut().time = None;
        for pressed in [true, false, true, false] {
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(10);
        h.hover_at(egui::pos2(size.x - 100.0, size.y / 2.0));
        shot(&mut h, "8_double_click");
    }
}

/// Script fields as Aurora's (5.13.0), at scale 1 and 2: Module
/// Properties' Events with a field's drop list open (8 rows: the
/// module's and its hak's scripts), Select Resource on the module's
/// scripts, then All resources with the Name Filter open and its Module
/// chosen, an untitled script's Save asking its name (Save Resource),
/// and the warning before a game's script is edited. In
/// `screens/script-field/` (`screens-light/` with `MG_LIGHT`).
#[test]
#[ignore]
fn script_field_pictures() {
    use mg_schema::{ExoString, StructExt, ifo};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let scratch = mg_testkit::output_dir("screens-script-field");
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    for n in ["sf_hak_door", "sf_hak_trap"] {
        let name = mg_core::ResRef::from_str(n).unwrap();
        w.add(name, ResType::NSS, b"void main() { }\n".to_vec()).unwrap();
    }
    std::fs::write(user.join("hak/sf_hak.hak"), w.to_bytes().unwrap()).unwrap();
    let mut m = mg_module::Module::new();
    let mut info = mg_gff::Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_TAG, ExoString::from("SCRIPTS"));
    let mut hak = ifo::MOD_HAK_LIST.new_item();
    hak.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("sf_hak"));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(hak);
    m.set_info(&info).unwrap();
    for n in [
        "sf_enter",
        "sf_exit",
        "sf_heartbeat",
        "sf_load",
        "sf_rest",
        "sf_spawn",
        "sf_userdef",
        "sf_death",
    ] {
        m.set(ResKey::parse(n, ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    }
    let path = scratch.join("scripts.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let dir = mg_testkit::output_dir("screens").join("script-field");
    std::fs::create_dir_all(picture_dir(&dir)).unwrap();
    let settle = |h: &mut Harness<'_, Moonglow>| {
        h.run_steps(4);
        settle(h);
    };
    for scale in [1.0, 2.0] {
        let install = GameInstall::new(&root, Some(user.clone()), "en");
        let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
        app.settings.no_last_area = true;
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 680.0))
            .with_pixels_per_point(scale)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        themed(&mut h);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::ModuleProperties));
        settle(&mut h);
        h.get_by_label(mg_uikit::pages::PAGES).get_by_label("Events").click();
        settle(&mut h);
        let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
            shoot(h, &dir, &format!("{name}@{scale}x"));
        };
        // The row of OnHeartbeat (empty): its arrow, "…" and Edit.
        let y = h.get_all_by_label("OnHeartbeat").next().unwrap().rect().center().y;
        let near = |h: &Harness<'_, Moonglow>, name: &str| {
            let nodes = h.get_all_by_label(name).map(|n| n.rect()).collect::<Vec<_>>();
            let at = |r: &egui::Rect| (r.center().y - y).abs();
            nodes.into_iter().min_by(|a, b| at(a).total_cmp(&at(b))).unwrap().center()
        };
        let click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
            h.hover_at(at);
            h.step();
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            h.step();
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            settle(h);
        };
        let arrow = near(&h, mg_ui::script_field::SHOW_LIST);
        click(&mut h, arrow);
        shot(&mut h, "1-drop-list");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        let dots = near(&h, "…");
        click(&mut h, dots);
        shot(&mut h, "2-select-resource-module");
        h.get_by_label("All resources").click();
        settle(&mut h);
        // The Name filter's list open, then its Module chosen (below the
        // rows in sight: set as a click on it sets it, the name emptied).
        h.get_all_by_label("Name filter").last().unwrap().click();
        settle(&mut h);
        shot(&mut h, "3-name-filter-list");
        h.get_all_by_label("Name filter").last().unwrap().click();
        settle(&mut h);
        let p = h.state_mut().script_picker.as_mut().unwrap();
        p.filter = 1 + p.filters.iter().position(|(l, _)| l == "Module").expect("Module");
        p.name.clear();
        settle(&mut h);
        shot(&mut h, "4-select-resource-all-module-filter");
        h.get_all_by_label("Cancel").last().unwrap().click();
        settle(&mut h);
        // Edit with the field empty: an untitled script, typed in, saved.
        let edit = near(&h, "Edit");
        click(&mut h, edit);
        let untitled = ResKey::parse("untitled000", ResType::NSS).unwrap();
        h.state_mut().scripts_mut_for_test(untitled, "void main()\n{\n    // A new one.\n}\n");
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Script(untitled)));
        settle(&mut h);
        h.get_by_label(mg_ui::SCRIPT_HEADER).get_by_label("Save").click();
        settle(&mut h);
        h.state_mut().script_picker.as_mut().expect("Save Resource").name = "sf_new_one".into();
        settle(&mut h);
        shot(&mut h, "5-save-resource-untitled");
        h.get_all_by_label("Cancel").last().unwrap().click();
        settle(&mut h);
        // The untitled script let go (Don't Save), back on Module
        // Properties' Events.
        h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![mg_ui::Tab::Script(untitled)]));
        settle(&mut h);
        h.get_by_label("Don't Save").click();
        settle(&mut h);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::ModuleProperties));
        settle(&mut h);
        // A game script's name typed into OnHeartbeat, then its Edit:
        // the warning.
        let arrow = near(&h, mg_ui::script_field::SHOW_LIST);
        click(&mut h, arrow - egui::vec2(60.0, 0.0));
        h.event(egui::Event::Text("nw_c2_default1".into()));
        h.key_press(egui::Key::Enter);
        settle(&mut h);
        let edit = near(&h, "Edit");
        click(&mut h, edit);
        shot(&mut h, "6-game-script-warning");
    }
}

// The builders' requests of 2 December for the properties forms (the forms
// plan): today's state, before any change, at a common window (1280 by
// 800) and a small one (1000 by 600), into `screens/forms-plan/`. Run them
// by their prefix: `cargo test -p mg-ui --test screens -- --ignored
// forms_plan_ --test-threads=1 --nocapture` (they print what the pictures
// cannot show: where the page stood before and after the wheel, and where
// each Tab went).

/// The forms plan's pictures' folder.
fn forms_plan_dir() -> std::path::PathBuf {
    let dir = mg_testkit::output_dir("screens").join("forms-plan");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The forms plan's module: a bandit carrying 40 items, the game's bar
/// store, a chest holding 40 items, a blueprint of each other kind and an
/// area; with the keys of the blueprints and the area's name.
fn forms_plan_module(install: &GameInstall) -> (std::path::PathBuf, Vec<ResKey>, mg_core::ResRef) {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let game = mg_rules::GameData::open(install).unwrap();
    let mut rng = fastrand::Rng::with_seed(12);
    let mut m = new_module(&game, "Forms", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Camp".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let mut items = game.resman.list(ResType::UTI);
    items.sort();
    let carried: Vec<mg_gff::Struct> = (items.iter().step_by(items.len() / 40).take(40))
        .enumerate()
        .map(|(i, r)| {
            let mut s = mg_gff::Struct::new(i as u32);
            s.set("InventoryRes", mg_gff::Value::resref(*r));
            s.set("Repos_PosX", mg_gff::Value::Word((i % 10) as u16));
            s.set("Repos_Posy", mg_gff::Value::Word((i / 10) as u16));
            s
        })
        .collect();
    let read = |name: &str, t: ResType| {
        mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap()
    };
    let mut keys = Vec::new();
    for (name, t) in [
        ("nw_bandit001", ResType::UTC),
        ("nw_storebar01", ResType::UTM),
        ("plc_chest1", ResType::UTP),
        ("nw_wswmls010", ResType::UTI),
        ("nw_door_ttr_01", ResType::UTD),
        ("x0_trapavg_shuri", ResType::UTT),
        ("nw_verminbeet", ResType::UTE),
        ("animalcriesday", ResType::UTS),
        ("nw_waypoint001", ResType::UTW),
    ] {
        let mut g = read(name, t);
        if t == ResType::UTC || t == ResType::UTP {
            g.root.set("ItemList", mg_gff::Value::List(carried.clone()));
        }
        if t == ResType::UTP {
            g.root.set("HasInventory", mg_gff::Value::Byte(1));
        }
        if t == ResType::UTM {
            // (Its 40 on its five pages, Miscellaneous holding 13: the
            // tab a builder saw wrap to a second row.)
            let mut on = [8_usize, 8, 6, 5, 13].into_iter().zip([0_u32, 4, 2, 3, 1]);
            let mut pages = Vec::new();
            let mut from = 0;
            for (count, id) in on.by_ref() {
                let mut page = mg_gff::Struct::new(id);
                let mut held = carried[from..from + count].to_vec();
                for s in &mut held {
                    s.set("Infinite", mg_gff::Value::Byte(0));
                }
                from += count;
                page.set("ItemList", mg_gff::Value::List(held));
                pages.push(page);
            }
            g.root.set("StoreList", mg_gff::Value::List(pages));
        }
        let key = ResKey::parse(name, t).unwrap();
        m.set_gff(key, &g).unwrap();
        keys.push(key);
    }
    // (A bandit placed in the area: the Store Wizard's merchant.)
    let none = |_: mg_core::ResRef| None;
    let placing = mg_module::instances::Placing { game: &game, item: &none };
    let at = mg_module::instances::Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let bandit = mg_module::instances::instance(
        &placing,
        ResType::UTC,
        &read("nw_bandit001", ResType::UTC).root,
        at,
        &[],
    );
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![bandit.unwrap()]));
    m.set_gff(git, &g).unwrap();
    let path = mg_testkit::scratch_dir("screens-forms-plan").join("forms.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    (path, keys, area)
}

/// The app on the forms plan's module, `tab` open on `page` (where it is
/// a blueprint's), in a window `size` at `scale`: as tabs where `tabs`,
/// else in a window of its own at the size it opens at.
fn forms_plan_window(
    install: &GameInstall,
    path: &std::path::Path,
    tab: &mg_ui::Tab,
    page: Option<&'static str>,
    (size, scale, tabs): (egui::Vec2, f32, bool),
) -> Harness<'static, Moonglow> {
    let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
    app.settings.no_inventory_warning = true;
    app.settings.no_last_area = true;
    app.settings.open_editors =
        if tabs { mg_ui::OpenEditors::Tabs } else { mg_ui::OpenEditors::Floating };
    app.open_module(path);
    if let (mg_ui::Tab::Blueprint(key), Some(page)) = (tab, page) {
        app.blueprint_pages.insert((*key, GffPath::root()), page);
    }
    app.actions.push(mg_ui::Action::OpenTab(tab.clone()));
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    settle(&mut h);
    h.run_steps(4);
    h
}

/// The top of the first widget with placeholder `hint` (the palette's
/// Find), to tell whether the page under it moved.
fn forms_plan_find_top(h: &Harness<'_, Moonglow>) -> Option<f32> {
    let by_hint = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.query_all(egui_kittest::kittest::by().predicate(by_hint)).next().map(|n| n.rect().top())
}

/// The name and place of the widget with the keyboard.
fn forms_plan_focused(h: &Harness<'_, Moonglow>) -> String {
    let Some(id) = h.ctx.memory(|m| m.focused()) else { return "(nothing)".into() };
    let rect = h.ctx.read_response(id).map(|r| r.rect);
    let name = h
        .query_all(egui_kittest::kittest::by().predicate(|n| n.is_focused()))
        .next()
        .map(|n| n.accesskit_node().label().unwrap_or_default().to_string())
        .unwrap_or_default();
    format!("{name:?} at {rect:?}")
}

/// A: the Inventory pages with a palette and contents (a creature's, a
/// store's and a chest's blueprint) as tabs at 1280 by 800 and 1000 by 600
/// and in the window they open in at 1280 by 800, and 640 wide
/// (`inventory-{creature,store,chest}-{1280,1000,window,window-640}.png`),
/// each also with a palette category opened and closed (`-category`);
/// at 1280, widened to 2400 and back (`-widened-2400`, `-back`). B: the wheel over the
/// contents to their end and past it (`-wheel-end`, `-wheel-past`), the
/// palette's Find printed before and after, which moves where the page
/// scrolled with it. C: Tab from the palette's Find, each stop printed.
#[test]
#[ignore]
fn forms_plan_inventory() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let dir = forms_plan_dir();
    let (path, keys, area) = forms_plan_module(&install);
    let wheel = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2, dy: f32| {
        h.hover_at(at);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, dy),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(10);
    };
    for (name, key, page) in [
        ("creature", keys[0], "Inventory"),
        ("store", keys[1], "Inventory"),
        ("chest", keys[2], "Inventory"),
    ] {
        let tab = mg_ui::Tab::Blueprint(key);
        for (size_name, size, tabs) in [
            ("1280", egui::vec2(1280.0, 800.0), true),
            ("1000", egui::vec2(1000.0, 600.0), true),
            ("window", egui::vec2(1280.0, 800.0), false),
            ("window-640", egui::vec2(1280.0, 800.0), false),
            ("window-640-2x", egui::vec2(1280.0, 800.0), false),
        ] {
            let scale = if size_name.ends_with("2x") { 2.0 } else { 1.0 };
            let mut h = forms_plan_window(&install, &path, &tab, Some(page), (size, scale, tabs));
            if size_name.starts_with("window-640") {
                // (A window 640 wide: the contents' column as narrow as
                // side by side would leave it, the store's tabs wrapping.)
                place(&mut h, &tab, (20.0, 40.0), (640.0, 720.0));
                h.run_steps(6);
            }
            let shot = format!("inventory-{name}-{size_name}");
            shoot(&mut h, &dir, &shot);
            if size_name == "1280" {
                // (Does it ever stand side by side? Widened to 2400, then
                // back to 1280.)
                h.set_size(egui::vec2(2400.0, 1000.0));
                h.run_steps(8);
                shoot(&mut h, &dir, &format!("{shot}-widened-2400"));
                h.set_size(size);
                h.run_steps(8);
                shoot(&mut h, &dir, &format!("{shot}-back"));
            }
            // A palette category opened: the contents pushed down.
            let branch = h
                .query_all_by_label("Weapons")
                .find(|n| n.accesskit_node().role() != egui::accesskit::Role::Image)
                .map(|n| n.rect().center());
            match branch {
                Some(at) => {
                    h.hover_at(at);
                    for pressed in [true, false] {
                        h.event(egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    h.run_steps(6);
                    shoot(&mut h, &dir, &format!("{shot}-category"));
                    // (Closed again, as it was.)
                    h.hover_at(at);
                    for pressed in [true, false] {
                        h.event(egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    h.run_steps(6);
                }
                None => println!("{shot}: no Weapons category to open"),
            }
            if size_name != "1280" {
                continue;
            }
            // C: Tab from the palette's Find.
            let by_hint =
                |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
            let found =
                h.query_all(egui_kittest::kittest::by().predicate(by_hint)).next().map(|find| {
                    find.focus();
                });
            if found.is_some() {
                h.run_steps(2);
                println!("{shot}: Tab from Find:");
                for k in 1..=16 {
                    h.key_press(egui::Key::Tab);
                    h.run_steps(2);
                    println!("  {k:2}: {}", forms_plan_focused(&h));
                }
            }
            h.ctx.memory_mut(|m| {
                if let Some(f) = m.focused() {
                    m.surrender_focus(f);
                }
            });
            h.run_steps(2);
            // B: the wheel over the contents: left of the last Remove in
            // sight (a row of the list, not its button).
            // (Above the Bottom Dock, whose tabs start at its top.)
            let foot = (h.query_all_by_label("Problems").map(|n| n.rect().top()))
                .fold(size.y - 40.0, f32::min);
            let row = (h.get_all_by_role(egui::accesskit::Role::Button))
                .filter(|n| n.accesskit_node().label().is_some_and(|l| l == "Remove"))
                .map(|n| n.rect())
                .filter(|r| r.bottom() < foot - 4.0)
                .max_by(|a, b| a.top().total_cmp(&b.top()));
            let Some(row) = row else {
                println!("{shot}: no content row to wheel over");
                continue;
            };
            let at = row.center() - egui::vec2(200.0, 0.0);
            let before = forms_plan_find_top(&h);
            let mut moved_at = None;
            let names = |h: &Harness<'_, Moonglow>| -> Vec<String> {
                // (The contents' rows in sight, by name: which moved.)
                let mut rows: Vec<(f32, String)> = (h
                    .get_all_by_role(egui::accesskit::Role::Button))
                .filter(|n| n.rect().width() > 150.0 && n.rect().left() > at.x - 260.0)
                .map(|n| {
                    (n.rect().top(), n.accesskit_node().label().unwrap_or_default().to_string())
                })
                .collect();
                rows.sort_by(|a, b| a.0.total_cmp(&b.0));
                rows.into_iter().map(|(_, n)| n).take(3).collect()
            };
            for k in 0..60 {
                let was = forms_plan_find_top(&h);
                if k < 16 {
                    println!("  notch {k:2}: Find {was:?}, rows {:?}", names(&h));
                }
                wheel(&mut h, at, -120.0);
                if moved_at.is_none() && forms_plan_find_top(&h) != was {
                    moved_at = Some(k);
                    shoot(&mut h, &dir, &format!("{shot}-wheel-end"));
                }
            }
            println!(
                "{shot}: wheel over {at:?}: Find at {before:?} before, {:?} after 60 notches; \
                 the page first moved at notch {moved_at:?}",
                forms_plan_find_top(&h)
            );
            shoot(&mut h, &dir, &format!("{shot}-wheel-past"));
        }
    }
    // The siblings: an encounter's Creature List (its creature palette
    // beside its list, as an inventory's), and a placed creature's
    // Inventory in the Right Dock's Properties panel (stacked there).
    for (size_name, size) in
        [("1280", egui::vec2(1280.0, 800.0)), ("1000", egui::vec2(1000.0, 600.0))]
    {
        let tab = mg_ui::Tab::Blueprint(keys[6]);
        let mut h =
            forms_plan_window(&install, &path, &tab, Some("Creature List"), (size, 1.0, true));
        shoot(&mut h, &dir, &format!("inventory-encounter-{size_name}"));
        let tab = mg_ui::Tab::Area(area);
        let mut h = forms_plan_window(&install, &path, &tab, None, (size, 1.0, true));
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            vec![(mg_area::ObjectKind::Creature, 0)];
        h.run_steps(6);
        let dock = |h: &Harness<'_, Moonglow>, name: &str| {
            let dock = h.state().right_dock_rect().expect("the Right Dock shown");
            (h.query_all_by_label(name))
                .find(|n| {
                    n.accesskit_node().role() != egui::accesskit::Role::Image
                        && n.rect().center().x > dock.left()
                })
                .map(|n| n.rect().center())
        };
        for name in ["Properties", "Inventory"] {
            if let Some(at) = dock(&h, name) {
                h.hover_at(at);
                for pressed in [true, false] {
                    h.event(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                h.run_steps(6);
            } else {
                println!("placed creature at {size_name}: no {name} in the Right Dock");
            }
        }
        shoot(&mut h, &dir, &format!("inventory-placed-{size_name}"));
    }
}

/// C: the Area Wizard as a new module opens it, at 1280 by 800 and 1000
/// by 600, Tab pressed from its Name twelve times, each stop printed, the
/// window shot after one (`area-wizard-tab-{1280,1000}.png`) and where
/// Tab has gone round the wizard to where it began
/// (`area-wizard-tab-{1280,1000}-round.png`); the Creature Wizard's
/// Monster Type and Class and Level, the Item Wizard's list, the Store
/// Wizard's stores and the Script Wizard's skills (at both sizes), with
/// Tab and Shift+Tab, printed (`creature-wizard-*.png`,
/// `item-wizard-*.png`, `store-wizard-*.png`, `script-wizard-*.png`).
#[test]
#[ignore]
fn forms_plan_wizard_tab() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = forms_plan_dir();
    let install = GameInstall::new(&root, None, "en");
    let (path, _, area) = forms_plan_module(&install);
    let keys = |h: &mut Harness<'_, Moonglow>, what: &str, shot: &str, back: bool| {
        let from = forms_plan_focused(h);
        println!("{what}: from {from}");
        let m = if back { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        let mut round = false;
        for k in 1..=12 {
            h.key_press_modifiers(m, egui::Key::Tab);
            h.run_steps(2);
            let at = forms_plan_focused(h);
            println!("  {k:2}: {at}");
            if k == 1 {
                shoot(h, &dir, shot);
            }
            // (Back where it began: Tab went round the wizard.)
            if k > 1 && !round && at == from {
                round = true;
                println!("  round the wizard after {k}");
                shoot(h, &dir, &format!("{shot}-round"));
            }
        }
    };
    for (size_name, size) in
        [("1280", egui::vec2(1280.0, 800.0)), ("1000", egui::vec2(1000.0, 600.0))]
    {
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        app.actions.push(mg_ui::Action::NewModule("tabs".into()));
        let mut h = Harness::builder()
            .with_size(size)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        settle(&mut h);
        h.run_steps(4);
        let what = format!("Area Wizard at {size_name}, Tab");
        keys(&mut h, &what, &format!("area-wizard-tab-{size_name}"), false);
        h.state_mut().wizard = None;
        h.run_steps(3);
        // The Script Wizard's Skills page (a condition's), from its first
        // list: All Skills clicked.
        let game = h.state().game.clone().expect("the game");
        let lists = std::sync::Arc::new(Lists::load(&game));
        for back in [false, true] {
            let mut w = ScriptWizard::new(
                ResKey::parse("cstops", ResType::DLG).unwrap(),
                GffPath::root(),
                "Appears When",
                true,
                lists.clone(),
                "cstops".into(),
            );
            w.pages[6] = true;
            w.step = Step::Page(6);
            h.state_mut().script_wizard = Some(w);
            settle(&mut h);
            h.run_steps(3);
            if let Some(n) = h.query_all_by_label("Appraise").next() {
                n.click();
            }
            h.run_steps(3);
            let (what, shot) = match back {
                false => (format!("Script Wizard, skills at {size_name}, Tab"), "tab"),
                true => (format!("Script Wizard, skills at {size_name}, Shift+Tab"), "shift-tab"),
            };
            keys(&mut h, &what, &format!("script-wizard-{shot}-{size_name}"), back);
            h.state_mut().script_wizard = None;
            h.run_steps(3);
        }
        if size_name != "1280" {
            continue;
        }
        creature_wizard_at(&mut h, 1);
        h.run_steps(3);
        keys(&mut h, "Creature Wizard, Monster Type, Tab", "creature-wizard-tab", false);
        h.state_mut().creature_wizard = None;
        h.run_steps(3);
        creature_wizard_at(&mut h, 1);
        h.run_steps(3);
        let what = "Creature Wizard, Monster Type, Shift+Tab";
        keys(&mut h, what, "creature-wizard-shift-tab", true);
        h.state_mut().creature_wizard = None;
        h.run_steps(3);
        // Its Class and Level step: the classes list, from its first row.
        for back in [false, true] {
            creature_wizard_at(&mut h, 2);
            h.run_steps(3);
            // (A row of the classes list clicked, not the class chosen at
            // the right: the list has the keyboard.)
            if let Some(n) = h.query_all_by_label("Barbarian").next() {
                n.click();
            }
            h.run_steps(3);
            let (what, shot) = match back {
                false => ("Creature Wizard, Class and Level, Tab", "creature-wizard-classes-tab"),
                true => (
                    "Creature Wizard, Class and Level, Shift+Tab",
                    "creature-wizard-classes-shift-tab",
                ),
            };
            keys(&mut h, what, shot, back);
            h.state_mut().creature_wizard = None;
            h.run_steps(3);
        }
        for back in [false, true] {
            h.state_mut().blueprint_wizard = Some(mg_ui::blueprint_wizard::BlueprintWizard::new(
                mg_module::palette::BlueprintKind::Item,
            ));
            h.run_steps(4);
            // (A row clicked: the list has the keyboard.)
            h.get_by_label("Longsword").scroll_to_me();
            // (Settled: clicked while the list still scrolled, the row
            // was missed.)
            settle(&mut h);
            h.get_by_label("Longsword").click();
            h.run_steps(3);
            let next_on = |h: &Harness<'_, Moonglow>| {
                h.query_by_label("Next >").is_some_and(|n| !n.accesskit_node().is_disabled())
            };
            println!(
                "Item Wizard after the Longsword click: {}, Next > on: {}",
                forms_plan_focused(&h),
                next_on(&h)
            );
            let (what, shot) = match back {
                false => ("Item Wizard, Tab", "item-wizard-tab"),
                true => ("Item Wizard, Shift+Tab", "item-wizard-shift-tab"),
            };
            keys(&mut h, what, shot, back);
            println!("  Next > on after the keys: {}", next_on(&h));
            h.state_mut().blueprint_wizard = None;
            h.run_steps(3);
        }
    }
    // The Store Wizard (Setup Store on the placed bandit), on its store
    // list: Tab and Shift+Tab from a row clicked.
    for back in [false, true] {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.open_module(&path);
        mg_ui::store_wizard::open(&mut app, area, "Creature List", 0);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        settle(&mut h);
        h.get_by_label("Next >").click();
        h.run_steps(4);
        if let Some(n) = h.query_all_by_label("Tavern").next() {
            n.click();
        }
        h.run_steps(3);
        let (what, shot) = match back {
            false => ("Store Wizard, stores, Tab", "store-wizard-tab"),
            true => ("Store Wizard, stores, Shift+Tab", "store-wizard-shift-tab"),
        };
        keys(&mut h, what, shot, back);
    }
}

/// D: each properties form's section list, today's list of words at 1280
/// by 800 and 1000 by 600 (`sections-{kind}-{1280,1000}.png`), and its
/// rail of icons, the list a window too narrow for it shows, in a window
/// of its own 560 wide, at scales 1 and 2 (`sections-{kind}-rail-{1,2}.png`):
/// the creature, store, placeable, item, door, trigger, encounter, sound
/// and waypoint blueprints, Module Properties and Area Properties. Each
/// rail's pages are printed by name; Tab from a creature's Cancel is
/// printed; the creature in windows 980 and 1098 wide
/// (`sections-creature-window-{980,1098}.png`).
#[test]
#[ignore]
fn forms_plan_section_list() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let install = GameInstall::new(&root, None, "en");
    let dir = forms_plan_dir();
    let (path, keys, area) = forms_plan_module(&install);
    let kinds = [
        "creature",
        "store",
        "placeable",
        "item",
        "door",
        "trigger",
        "encounter",
        "sound",
        "waypoint",
    ];
    let mut tabs: Vec<(String, mg_ui::Tab)> = (kinds.iter().zip(&keys))
        .map(|(k, key)| (k.to_string(), mg_ui::Tab::Blueprint(*key)))
        .collect();
    tabs.push(("module".into(), mg_ui::Tab::ModuleProperties));
    tabs.push(("area".into(), mg_ui::Tab::AreaProperties(area)));
    for (name, tab) in &tabs {
        for (size_name, size) in
            [("1280", egui::vec2(1280.0, 800.0)), ("1000", egui::vec2(1000.0, 600.0))]
        {
            let mut h = forms_plan_window(&install, &path, tab, None, (size, 1.0, true));
            shoot(&mut h, &dir, &format!("sections-{name}-{size_name}"));
            if name == "creature" {
                // The rail's tip: the page's name over its icon.
                let classes = (h.get_all_by_label("Classes"))
                    .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                    .map(|n| n.rect());
                if let Some(r) = classes {
                    h.hover_at(r.center());
                    for _ in 0..40 {
                        h.run_steps(1);
                        std::thread::sleep(std::time::Duration::from_millis(25));
                    }
                    shoot(&mut h, &dir, &format!("sections-{name}-{size_name}-tip"));
                }
            }
            if name == "creature" && size_name == "1280" {
                // C on the section list: Tab from the header's Cancel.
                let cancel = (h.get_all_by_label("Cancel"))
                    .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
                    .map(|n| n.focus());
                if cancel.is_some() {
                    h.run_steps(2);
                    println!("creature at 1280: Tab from Cancel:");
                    for k in 1..=16 {
                        h.key_press(egui::Key::Tab);
                        h.run_steps(2);
                        println!("  {k:2}: {}", forms_plan_focused(&h));
                    }
                }
            }
        }
        if name == "creature" {
            // The window it opens in (980), and one 118 wider (1098): the
            // room beside the list that the rail of 32 would give the
            // 980 window, to see whether Basic's sections go to two
            // columns there.
            for width in [980.0, 1098.0] {
                let size = egui::vec2(1280.0, 800.0);
                let mut h = forms_plan_window(&install, &path, tab, None, (size, 1.0, false));
                place(&mut h, tab, (20.0, 40.0), (width, 720.0));
                h.run_steps(6);
                shoot(&mut h, &dir, &format!("sections-{name}-window-{width}"));
            }
        }
        for scale in [1.0, 2.0] {
            let size = egui::vec2(1000.0, 700.0);
            let mut h = forms_plan_window(&install, &path, tab, None, (size, scale, false));
            // (Module Properties stays docked as editors float: taken out.)
            let found = h.state().dock.find_tab(tab).unwrap();
            if h.state_mut().dock.get_window_state_mut(found.surface).is_none() {
                let rect =
                    egui::Rect::from_min_size(egui::pos2(20.0, 40.0), egui::vec2(560.0, 640.0));
                h.state_mut().dock.detach_tab(found, rect);
                h.run_steps(3);
            }
            place(&mut h, tab, (20.0, 40.0), (560.0, 640.0));
            h.run_steps(6);
            shoot(&mut h, &dir, &format!("sections-{name}-rail-{scale}"));
            if scale == 1.0 {
                let rail: Vec<String> = h
                    .get_all_by_role(egui::accesskit::Role::Button)
                    .filter(|n| n.rect().width() <= 25.0 && n.rect().left() < 80.0)
                    .map(|n| n.accesskit_node().label().unwrap_or_default().to_string())
                    .collect();
                println!("{name}: rail pages {rail:?}");
            }
        }
    }
}

/// The Creature's Classes icon redrawn (the owner's ruling, "classes
/// icon: new glyph"): Appearance and Classes as the rail draws them, at
/// rest, under the pointer and shown, at scale 1 and 2.
#[test]
#[ignore]
fn forms_classes_glyph() {
    mg_testkit::gpu::hold();
    let dir = forms_plan_dir();
    for scale in [1.0, 2.0] {
        let mut h = Harness::builder()
            .with_size(egui::vec2(260.0, 80.0))
            .with_pixels_per_point(scale)
            .wgpu()
            .build_ui(|ui| {
                mg_uikit::apply(ui.ctx(), theme());
                let at = ui.max_rect().min;
                ui.painter().rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
                // (The two as the rail draws them: Appearance shown, then
                // Classes shown.)
                for shown in [0, 1] {
                    let x = at.x + 8.0 + 40.0 * shown as f32;
                    let rect = egui::Rect::from_min_size(
                        egui::pos2(x, at.y + 8.0),
                        egui::vec2(32.0, 60.0),
                    );
                    let mut page = shown;
                    let mut rail_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                    let _ = mg_uikit::pages::PageRail::new(("glyph", shown))
                        .page(mg_uikit::Icon::Appearance, "Appearance")
                        .page(mg_uikit::Icon::Class, "Classes")
                        .show(&mut rail_ui, &mut page);
                }
                // (Large, beside their names.)
                for (row, (icon, name)) in
                    [(mg_uikit::Icon::Appearance, "Appearance"), (mg_uikit::Icon::Class, "Classes")]
                        .into_iter()
                        .enumerate()
                {
                    let y = at.y + 8.0 + 32.0 * row as f32;
                    let r = egui::Rect::from_min_size(
                        egui::pos2(at.x + 100.0, y),
                        egui::vec2(28.0, 28.0),
                    );
                    icon.paint(ui.painter(), r, ui.visuals().text_color());
                    ui.painter().text(
                        egui::pos2(r.right() + 8.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        name,
                        egui::FontId::proportional(13.0),
                        ui.visuals().text_color(),
                    );
                }
            });
        h.run_steps(3);
        let image = h.render().expect("render");
        image.save(picture_dir(&dir).join(format!("classes-glyph-{scale}.png"))).unwrap();
    }
}

/// A plugin's Status Bar line (`ctx.ui:status`, API 0.13) beside another,
/// long, cut to its first 60 characters (whole in its tip), in a window
/// 1000 wide (`target/test-output/screens/plugin-status-line.png`).
#[test]
#[ignore]
fn plugin_status_line() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::output_dir("screens");
    let scratch = mg_testkit::scratch_dir("screens-plugin-status");
    let plugins = scratch.join("plugins");
    for (id, name, line) in [
        ("short", "Sync Watch", "Synced 3 areas"),
        (
            "long",
            "Claims",
            "kz_square, kz_gate, kz_inn, kz_bridge and 14 other areas of world 2 are not merged",
        ),
    ] {
        let p = plugins.join(id);
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(
            p.join("plugin.cfg"),
            format!(
                "[plugin]\nid = \"test.{id}\"\nname = \"{name}\"\nversion = \"1\"\napi = \
                 \"0.13\"\nlicense = \"MIT\"\n[command]\nid = \"say\"\ntitle = \"Say\"\n"
            ),
        )
        .unwrap();
        std::fs::write(
            p.join("main.luau"),
            format!(
                "local mg = require(\"@moonglow\")\nmg.command(\"say\", function(ctx) \
                 ctx.ui:status({line:?}) end)\n"
            ),
        )
        .unwrap();
    }
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let path = scratch.join("status.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.open_module(&path);
    app.plugin_dir = Some(plugins);
    app.load_plugins();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 700.0))
        .wgpu()
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    for id in ["test.short", "test.long"] {
        h.state_mut().enable_plugin(id, true);
        h.state_mut().actions.push(mg_ui::Action::RunPluginCommand {
            plugin: id.into(),
            command: "say".into(),
            selected: Vec::new(),
            values: Default::default(),
            open: None,
        });
        settle(&mut h);
    }
    shoot(&mut h, &dir, "plugin-status-line");
}

/// A project's own names for a door's fields (`[fields.door]` in its
/// `moonglow.toml`): Fortitude and Reflex renamed, with a tip, Hardness and
/// Will hidden, and Open lock DC renamed on the Lock page; in a wide window
/// and in a narrow one (a long name wrapping there) (`project-fields-door-basic.png`,
/// `project-fields-door-lock.png`, `project-fields-door-narrow.png`).
#[test]
#[ignore]
fn project_fields_door() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let project = mg_testkit::scratch_dir("screens-project-fields").join("project");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse("nw_door_ttr_01", ResType::UTD).unwrap();
    let data = game.resman.get(&key).unwrap().into_owned();
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.set(key, data);
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    std::fs::write(
        project.join("moonglow.toml"),
        "[fields.door]\n\
         Fort = { label = \"Armor class\", tooltip = \"The door's armor class against attacks.\" }\n\
         Ref = { label = \"Damage class against piercing and slashing\" }\n\
         Hardness = { hidden = true }\n\
         Will = { hidden = true }\n\
         OpenLockDC = { label = \"Lock difficulty\" }\n",
    )
    .unwrap();
    app.settings.no_last_area = true;
    app.open_module(&project);
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
    for (width, pages, suffix) in
        [(1000.0, &["Basic", "Lock"][..], ""), (480.0, &["Basic"][..], "-narrow")]
    {
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 760.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        if !suffix.is_empty() {
            h.run();
            place(&mut h, &mg_ui::Tab::Blueprint(key), (10.0, 40.0), (width - 20.0, 680.0));
        }
        for page in pages {
            h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
            let name = match suffix {
                "" => format!("project-fields-door-{}", page.to_lowercase()),
                _ => format!("project-fields-door{suffix}"),
            };
            shoot(&mut h, &dir, &name);
        }
        app = h.into_state();
    }
}

/// Issue 63, part 3: a placeable's Project Variables page, its fields as
/// the project's `variables.toml` describes them: a check box (set), a
/// list of values (set), a number in its range (set), a tag picker and a
/// resource (not set, the default in gray). Before the page (no
/// `form = true`): the Variables page with the same variables
/// (`project-variables-before.png`, `project-variables.png`,
/// `project-variables-narrow.png`).
#[test]
#[ignore]
fn project_variables_placeable() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let project = mg_testkit::scratch_dir("screens-project-variables").join("project");
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    let game = app.game.as_deref().unwrap();
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let mut chest = mg_gff::Gff::read(&game.resman.get(&key).unwrap()).unwrap();
    let var = |name: &str, kind: u32, value: mg_gff::Value| {
        let mut s = mg_gff::Struct::new(0);
        s.set("Name", mg_gff::Value::String(name.as_bytes().to_vec()));
        s.set("Type", mg_gff::Value::Dword(kind));
        s.set("Value", value);
        s
    };
    chest.root.set(
        "VarTable",
        mg_gff::Value::List(vec![
            var("breakable", 1, mg_gff::Value::Int(1)),
            var("material", 3, mg_gff::Value::String(b"stone".to_vec())),
            var("respawn_minutes", 1, mg_gff::Value::Int(30)),
        ]),
    );
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    m.set(key, chest.to_bytes().unwrap());
    let mut git = mg_gff::Gff::new(*b"GIT ");
    let mut wp = mg_gff::Struct::new(5);
    wp.set("Tag", mg_gff::Value::String(b"WP_HOME".to_vec()));
    git.root.set("WaypointList", mg_gff::Value::List(vec![wp]));
    m.set(ResKey::parse("start", ResType::GIT).unwrap(), git.to_bytes().unwrap());
    m.set(
        ResKey::parse("start", ResType::ARE).unwrap(),
        mg_gff::Gff::new(*b"ARE ").to_bytes().unwrap(),
    );
    m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
    let described = "[breakable]\ntype = \"bool\"\non = [\"placeable\"]\nlabel = \"Breakable\"\n\
         help = \"Whether a blow breaks it\"\ndefault = 1\n\
         [material]\ntype = \"string\"\non = [\"placeable\"]\n\
         values = { wood = \"Wooden\", stone = \"Stone\", iron = \"Iron\" }\ndefault = \"wood\"\n\
         [respawn_minutes]\ntype = \"int\"\non = [\"placeable\"]\nmin = 1\nmax = 60\ndefault = 15\n\
         [return_point]\ntype = \"string\"\non = [\"placeable\"]\ntag = \"waypoint\"\n\
         [open_dialog]\ntype = \"string\"\non = [\"placeable\"]\nresref = \"dlg\"\n";
    let formed = described.replace("on = [\"placeable\"]\n", "on = [\"placeable\"]\nform = true\n");
    app.settings.no_last_area = true;
    for (text, page, name) in [
        (described.to_string(), "Variables", "project-variables-before"),
        (formed.clone(), "Project Variables", "project-variables"),
    ] {
        std::fs::write(project.join("variables.toml"), text).unwrap();
        app.open_module(&project);
        app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000.0, 760.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
        shoot(&mut h, &dir, name);
        if page != "Variables" {
            h.run();
            place(&mut h, &mg_ui::Tab::Blueprint(key), (10.0, 40.0), (460.0, 680.0));
            h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
            shoot(&mut h, &dir, "project-variables-narrow");
        }
        app = h.into_state();
    }
}

/// Go to Destination (the owner's request, FT-1): the area view's
/// right-click menu on a door whose destination tag two waypoints of
/// another area have, with its submenu open (the game's first, a count
/// above), and the door's Area Transition page with its Go To button,
/// into `screens/follow/`. Before the feature, the same menu and page
/// without them.
#[test]
#[ignore]
fn follow_transition() {
    use mg_module::ModuleLocation;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens").join("follow");
    std::fs::create_dir_all(&dir).unwrap();
    let install = GameInstall::new(&root, None, "en");
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Follow", &mut rng).unwrap();
    let mut areas = Vec::new();
    for name in ["Gatehouse", "Courtyard"] {
        let spec = AreaSpec {
            name: name.into(),
            tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
            width: 4,
            height: 4,
        };
        areas.push(add_area(&mut m, &game, &spec, &mut rng).unwrap());
    }
    let blueprint = |name: &str, restype| {
        let bytes = game.resman.get(&ResKey::parse(name, restype).unwrap()).unwrap();
        mg_gff::Gff::read(&bytes).unwrap().root
    };
    let none = |_: mg_core::ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let put = |m: &mut mg_module::Module, area, list: &str, mut objects: Vec<mg_gff::Struct>| {
        let key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&key).unwrap().unwrap();
        let mut all = git.root.list(list).unwrap_or(&[]).to_vec();
        all.append(&mut objects);
        git.root.set(list, mg_gff::Value::List(all));
        m.set_gff(key, &git).unwrap();
    };
    let tag = |s: &mut mg_gff::Struct, l: &str, t: &str| {
        s.set(l, mg_gff::Value::String(t.as_bytes().to_vec()));
    };
    let door_bp = blueprint("nw_door_ttr_01", ResType::UTD);
    let at = Placement { position: [20.0, 20.0, 0.0], rotation: 0.0 };
    let mut door = instance(&placing, ResType::UTD, &door_bp, at, &[]).unwrap();
    tag(&mut door, "Tag", "DOOR_GATE");
    tag(&mut door, "LinkedTo", "WP_ARRIVAL");
    door.set("LinkedToFlags", mg_gff::Value::Byte(2));
    put(&mut m, areas[0], "Door List", vec![door]);
    let wp_bp = blueprint("nw_waypoint001", ResType::UTW);
    let waypoints = [18.0, 26.0]
        .map(|x| {
            let at = Placement { position: [x, 20.0, 0.0], rotation: 0.0 };
            let mut w = instance(&placing, ResType::UTW, &wp_bp, at, &[]).unwrap();
            tag(&mut w, "Tag", "WP_ARRIVAL");
            w
        })
        .to_vec();
    put(&mut m, areas[1], "WaypointList", waypoints);
    let path = mg_testkit::scratch_dir("screens-follow").join("follow.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.game_shaders = Some(false);
    app.open_module(&path);
    app.palette_dock = false;
    app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(areas[0])));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1300.0, 820.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    let gatehouse = areas[0];
    frames_until(&mut h, "the area's view", |h| {
        h.state().area_views.get(&gatehouse).is_some_and(|v| {
            v.screen_pos(glam::Vec3::new(20.0, 20.0, 0.0)).is_some()
                && h.state().under_way().is_none()
        })
    });
    h.run_steps(8);
    let at = h.state().area_views[&gatehouse].screen_pos(glam::Vec3::new(20.0, 20.0, 1.0)).unwrap();
    right_click(&mut h, at);
    h.run_steps(4);
    shoot(&mut h, &dir, "menu-door");
    if h.query_by_label("Go to Destination").is_some() {
        let item = popup_item(&h, "Go to Destination").rect().center();
        h.hover_at(item);
        h.run_steps(4);
        shoot(&mut h, &dir, "menu-door-two-matches");
    }
    for _ in 0..2 {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
    let door_path = GffPath::root().item("Door List", 0);
    let page = (ResKey::new(gatehouse, ResType::GIT), door_path.clone());
    h.state_mut().blueprint_pages.insert(page, "Area Transition");
    h.state_mut()
        .actions
        .push(mg_ui::Action::OpenTab(mg_ui::Tab::Instance { area: gatehouse, path: door_path }));
    frames_until(&mut h, "the Area Transition page", |h| {
        h.query_by_label("Setup Area Transition…").is_some()
    });
    h.run_steps(4);
    shoot(&mut h, &dir, "area-transition-page");
    if h.query_by_label("Go To").is_some() {
        h.get_by_label("Go To").click();
        h.run_steps(4);
        shoot(&mut h, &dir, "area-transition-page-list");
    }
}

/// A project's names for nested fields, lists, and rows (`[fields.<type>]`
/// with paths and row names), before (no project file) and after: a
/// creature's Classes section renamed with its columns, Special Abilities
/// hidden (off the page list, said under the first page), and a
/// placeable's mouse cursor (in MiscVisuals) renamed on its Visuals page
/// (`project-fields-nested-{before,after}-{creature-basic,creature-classes,placeable-visuals}.png`).
#[test]
#[ignore]
fn project_fields_nested() {
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    for (when, fields) in [
        ("before", ""),
        (
            "after",
            "[fields.creature]\n\
             ClassList = { label = \"Paths\", tooltip = \"The paths the creature walks.\" }\n\
             \"ClassList/Class\" = { label = \"Path\" }\n\
             \"ClassList/ClassLevel\" = { label = \"Steps\" }\n\
             SpecAbilityList = { hidden = true }\n\
             [fields.placeable]\n\
             \"MiscVisuals/MouseCursor\" = { label = \"Pointer\", tooltip = \"The cursor over it.\" }\n",
        ),
    ] {
        let project = mg_testkit::scratch_dir(&format!("screens-project-nested-{when}")).join("p");
        let mut app = Moonglow::new(
            Some(GameInstall::new(&root, None, "en")),
            Box::new(NoDialogs::default()),
        );
        let game = app.game.as_deref().unwrap();
        let creature = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
        let placeable = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let mut m = mg_module::Module::new();
        m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
        for key in [creature, placeable] {
            m.set(key, game.resman.get(&key).unwrap().into_owned());
        }
        m.save_as(&mg_module::ModuleLocation::Folder(project.clone())).unwrap();
        std::fs::write(project.join("moonglow.toml"), fields).unwrap();
        app.settings.no_last_area = true;
        app.open_module(&project);
        for (key, pages) in [
            (creature, &[("Basic", "creature-basic"), ("Classes", "creature-classes")][..]),
            (placeable, &[("Visuals", "placeable-visuals")][..]),
        ] {
            app.actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Blueprint(key)));
            // (Tall: the note under Basic, and the Visuals page's last
            // rows, in sight.)
            let mut h = Harness::builder()
                .with_size(egui::vec2(1000.0, 1400.0))
                .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
            h.run();
            place(&mut h, &mg_ui::Tab::Blueprint(key), (10.0, 40.0), (980.0, 1340.0));
            for (page, name) in pages {
                h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), page);
                shoot(&mut h, &dir, &format!("project-fields-nested-{when}-{name}"));
            }
            app = h.into_state();
        }
    }
}

/// Issue 63, part 2: a plugin's panel as a page of Properties (the example
/// `lock-notes`, `place = "properties"`): a door blueprint's window before
/// the plugin is enabled (`plugin-page-before.png`), with its Lock Notes
/// page after Variables (`plugin-page.png`), the window narrow
/// (`plugin-page-narrow.png`) and wide, its pages in columns
/// (`plugin-page-wide.png`); a failing page's error in its place
/// (`plugin-page-error.png`); and a placed door's Properties in the Right
/// Dock, the page alone (`plugin-page-dock.png`) and on the wide layout's
/// one scroll (`plugin-page-dock-wide.png`).
#[test]
#[ignore]
fn plugin_page_door() {
    use mg_module::new::{AreaSpec, add_area, new_module};
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let install = GameInstall::new(&root, None, "en");
    let scratch = mg_testkit::scratch_dir("screens-plugin-page");
    // The module: a locked door blueprint of its own, and one placed.
    let game = mg_rules::GameData::open(&install).unwrap();
    let mut rng = fastrand::Rng::with_seed(63);
    let mut m = new_module(&game, "Cellar", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Cellar".into(),
        tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let mut door =
        mg_gff::Gff::read(&game.resman.get_named("nw_door_ttr_01", ResType::UTD).unwrap()).unwrap();
    door.root.set("Locked", mg_gff::Value::Byte(1));
    door.root.set("KeyRequired", mg_gff::Value::Byte(1));
    door.root.set("KeyName", mg_gff::Value::String(b"cellar_key".to_vec()));
    door.root.set("OpenLockDC", mg_gff::Value::Byte(25));
    door.root.set("CloseLockDC", mg_gff::Value::Byte(15));
    let mut note = mg_gff::Struct::new(0);
    note.set("Name", mg_gff::Value::String(b"lock_note".to_vec()));
    note.set("Type", mg_gff::Value::Dword(3));
    note.set("Value", mg_gff::Value::String(b"Only the innkeeper has the key".to_vec()));
    door.root.set("VarTable", mg_gff::Value::List(vec![note]));
    let key = ResKey::parse("nw_door_ttr_01", ResType::UTD).unwrap();
    m.set_gff(key, &door).unwrap();
    let none = |_: mg_core::ResRef| None;
    let placing = mg_module::instances::Placing { game: &game, item: &none };
    let at = mg_module::instances::Placement { position: [10.0, 10.0, 0.0], rotation: 0.0 };
    let placed =
        mg_module::instances::instance(&placing, ResType::UTD, &door.root, at, &[]).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Door List", mg_gff::Value::List(vec![placed]));
    m.set_gff(git, &g).unwrap();
    let path = scratch.join("cellar.mod");
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    // The plugins: a copy of the example, and a page whose code fails.
    let plugins = scratch.join("plugins");
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/plugins/examples/lock-notes");
    std::fs::create_dir_all(plugins.join("lock-notes")).unwrap();
    for file in ["plugin.cfg", "main.luau"] {
        std::fs::copy(example.join(file), plugins.join("lock-notes").join(file)).unwrap();
    }
    std::fs::create_dir_all(plugins.join("broken")).unwrap();
    std::fs::write(
        plugins.join("broken/plugin.cfg"),
        "[plugin]\nid = \"test.broken\"\nname = \"Broken lock\"\nversion = \"1\"\napi = \"0.15\"\n\
         license = \"MIT\"\ndescription = \"A page whose code fails\"\n\n[panel]\nid = \"broken\"\n\
         title = \"Broken\"\nplace = \"properties\"\nfor = \"door\"\n",
    )
    .unwrap();
    std::fs::write(
        plugins.join("broken/main.luau"),
        "local mg = require(\"@moonglow\")\nmg.panel(\"broken\", function(ctx)\n    \
         local lock = nil\n    return { lock.dc }\nend)\n",
    )
    .unwrap();
    let app_on = |tab: mg_ui::Tab, page: Option<&'static str>, enabled: &[&str], size| {
        let mut app = Moonglow::new(Some(install.clone()), Box::new(NoDialogs::default()));
        app.settings.no_last_area = true;
        app.settings.open_editors = mg_ui::OpenEditors::Floating;
        app.open_module(&path);
        app.plugin_dir = Some(plugins.clone());
        app.load_plugins();
        for id in ["example.lock-notes", "test.broken"] {
            app.enable_plugin(id, enabled.contains(&id));
        }
        if let Some(page) = page {
            app.blueprint_pages.insert((key, GffPath::root()), page);
        }
        app.actions.push(mg_ui::Action::OpenTab(tab));
        let mut h = Harness::builder()
            .with_size(size)
            .with_step_dt(1.0 / 60.0)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        settle(&mut h);
        h.run_steps(4);
        settle(&mut h);
        h
    };
    let tab = mg_ui::Tab::Blueprint(key);
    let size = egui::vec2(1000.0, 760.0);
    let mut h = app_on(tab.clone(), Some("Variables"), &[], size);
    shoot(&mut h, &dir, "plugin-page-before");
    let mut h = app_on(tab.clone(), Some("Lock Notes"), &["example.lock-notes"], size);
    shoot(&mut h, &dir, "plugin-page");
    place(&mut h, &tab, (10.0, 40.0), (460.0, 680.0));
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Lock Notes");
    settle(&mut h);
    shoot(&mut h, &dir, "plugin-page-narrow");
    let wide = egui::vec2(2400.0, 900.0);
    let mut h = app_on(tab.clone(), Some("Lock Notes"), &["example.lock-notes"], wide);
    place(&mut h, &tab, (10.0, 40.0), (2380.0, 840.0));
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Lock Notes");
    settle(&mut h);
    shoot(&mut h, &dir, "plugin-page-wide");
    let both = ["example.lock-notes", "test.broken"];
    let mut h = app_on(tab.clone(), Some("Broken"), &both, size);
    shoot(&mut h, &dir, "plugin-page-error");
    // The Right Dock's Properties of the placed door.
    for (size, name) in [
        (egui::vec2(1600.0, 900.0), "plugin-page-dock"),
        (egui::vec2(3440.0, 1440.0), "plugin-page-dock-wide"),
    ] {
        let mut h = app_on(mg_ui::Tab::Area(area), None, &["example.lock-notes"], size);
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            vec![(mg_area::ObjectKind::Door, 0)];
        settle(&mut h);
        h.run_steps(4);
        if let Some(button) = h.query_by_label("Pages").and_then(|p| p.query_by_label("Lock Notes"))
        {
            button.click();
        } else {
            println!("{name}: no Lock Notes on the Right Dock's rail");
        }
        settle(&mut h);
        h.run_steps(4);
        settle(&mut h);
        shoot(&mut h, &dir, name);
    }
}

/// Open in Moonglow Viewer on the right-click menus (the owner's ruling
/// T6): the Resources panel's model, the palette's placeable, and a
/// placeable placed in an area of Chapter 1 (the game's own). The Viewer
/// "found" is this test's own program, never started: no item is
/// clicked.
#[test]
#[ignore]
fn open_in_viewer_menus() {
    use mg_module::palette::BlueprintKind;
    mg_testkit::gpu::hold();
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::output_dir("screens");
    let rs = egui_kittest::wgpu::create_render_state(
        mg_ui::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let mut app =
        Moonglow::new(Some(GameInstall::new(&root, None, "en")), Box::new(NoDialogs::default()));
    app.set_render_state(rs.clone());
    app.settings.no_last_area = true;
    app.open_module(&root.join("data/nwm/Chapter1.nwm"));
    app.settings.moonglow_viewer = Some(std::env::current_exe().unwrap());
    app.find_viewer();
    assert!(app.viewer_found());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    themed(&mut h);
    h.run_steps(3);
    let right_click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        h.run_steps(1);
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
    let has_item = |h: &Harness<'_, Moonglow>| {
        assert!(h.query_by_label(mg_ui::open_in_viewer::LABEL).is_some(), "the item in the menu");
    };

    // An area's view, a placeable placed in it, and the palette.
    let area = mg_core::ResRef::from_str("map_m1q1a").unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Area(area)));
    h.run_steps(5);
    settle(&mut h);
    // (The first placeable the pointer picks over its middle, not a
    // trigger it stands in.)
    let candidates: Vec<(usize, glam::Vec3, String)> = {
        let model = h.state().area_views[&area].model.as_ref().unwrap();
        (model.objects.iter().enumerate())
            .filter(|(_, o)| o.kind == mg_area::ObjectKind::Placeable)
            .filter_map(|(i, o)| {
                let m = o.preview.as_ref()?.base.model.to_ascii_lowercase();
                Some((i, o.position, m))
            })
            .collect()
    };
    let mut chosen = None;
    for (i, p, m) in candidates {
        if let Some(orbit) = &mut h.state_mut().area_views.get_mut(&area).unwrap().orbit {
            orbit.target = p;
            orbit.distance = 9.0;
            orbit.pitch = 35f32.to_radians();
        }
        h.run_steps(4);
        let view = &h.state().area_views[&area];
        let at = view.screen_pos(p + glam::Vec3::Z * 0.4);
        if let Some(at) = at.filter(|at| view.pick(*at) == Some(i)) {
            chosen = Some((at, m));
            break;
        }
    }
    let (at, model) = chosen.expect("a placeable the pointer picks");
    h.run_steps(6);
    right_click(&mut h, at);
    shoot(&mut h, &dir, "open-in-viewer-area");
    has_item(&h);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);

    // Resources: a model.
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Resources));
    h.state_mut().browser.filter = model.clone();
    settle(&mut h);
    let at = h.get_by_label(&format!("{model}.mdl")).rect().center();
    right_click(&mut h, at);
    shoot(&mut h, &dir, "open-in-viewer-resources");
    has_item(&h);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);

    {
        let app = h.state_mut();
        app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
        app.palette.kind = BlueprintKind::Placeable;
        app.palette.tiles = false;
        app.palette.custom = false;
        app.palette.filter = "plc_chest1".into();
    }
    settle(&mut h);
    let game = h.state().game.clone().unwrap();
    let utp = game.resman.get(&ResKey::parse("plc_chest1", ResType::UTP).unwrap()).unwrap();
    let utp = mg_gff::Gff::read(&utp).unwrap();
    let name = game.locstring(utp.root.locstring("LocName").unwrap()).unwrap();
    let dock = h.state().right_dock_rect().expect("the Right Dock shown");
    let row = (h.query_all_by_label(&name).map(|n| n.rect()))
        .find(|r| dock.contains(r.center()))
        .expect("the palette's chest");
    right_click(&mut h, row.center());
    shoot(&mut h, &dir, "open-in-viewer-palette");
    has_item(&h);
}

/// The two sample user themes of the manual (`docs/themes`): Deep Sea on
/// the dark theme, Parchment on the light. In each, the main window with
/// a module's script and conversation open; Options › Appearance with the
/// Theme list open; and a theme file chosen whose weak text is under
/// 4.5:1, its warning under the list (a scratch file, not a sample).
#[test]
#[ignore]
fn user_themes() {
    mg_testkit::gpu::hold();
    let dir = mg_testkit::scratch_dir("screens-user-themes");
    let themes = dir.join("themes");
    std::fs::create_dir_all(&themes).unwrap();
    let samples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/themes");
    for file in ["deep-sea.toml", "parchment.toml"] {
        std::fs::copy(samples.join(file), themes.join(file)).unwrap();
    }
    std::fs::write(
        themes.join("faint.toml"),
        "name = \"Faint\"\nbase = \"dark\"\n[colors]\ntext-3 = \"#40464c\"\ntext-2 = \"#5a6068\"\n",
    )
    .unwrap();
    let path = dir.join("sample.mod");
    let mut m = mg_module::Module::new();
    m.set_info(&mg_gff::Gff::new(*b"IFO ")).unwrap();
    let script = ResKey::parse("greet_on_enter", ResType::NSS).unwrap();
    m.set(
        script,
        b"// Greet the first player who enters.\nvoid main()\n{\n    object oPC = GetEnteringObject();\n    if (!GetIsPC(oPC) || GetLocalInt(OBJECT_SELF, \"greeted\"))\n        return;\n    SetLocalInt(OBJECT_SELF, \"greeted\", 1);\n    SpeakString(\"Well met, traveler.\");\n    int nGold = 25;\n    GiveGoldToCreature(oPC, nGold);\n}\n"
            .to_vec(),
    );
    let talk = ResKey::parse("innkeeper", ResType::DLG).unwrap();
    {
        use mg_module::dialog::{Kind, Parent, add_node, new_dialog};
        let mut g = new_dialog();
        let hello =
            add_node(&mut g, Parent::Root, "Welcome to the Moonstone Mask. A room, or a drink?");
        add_node(&mut g, Parent::Node(Kind::Entry, hello), "A room for the night.");
        add_node(&mut g, Parent::Node(Kind::Entry, hello), "Only a drink, thank you.");
        m.set_gff(talk, &g).unwrap();
    }
    m.save_as(&mg_module::ModuleLocation::Archive(path.clone())).unwrap();
    for (file, name) in [("deep-sea.toml", "deep-sea"), ("parchment.toml", "parchment")] {
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        // (Editors as tabs, as a new installation's.)
        app.settings = mg_ui::Settings::new_installation();
        app.themes_dir = Some(themes.clone());
        app.settings.no_last_area = true;
        app.settings.dialog_no_backup = true;
        app.settings.theme_file = Some(file.into());
        app.open_module(&path);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .with_step_dt(1.0 / 60.0)
            .wgpu()
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(3);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(talk)));
        h.run_steps(5);
        h.state_mut().actions.push(mg_ui::Action::OpenResource(script));
        h.run_steps(5);
        settle(&mut h);
        shoot_main(&mut h, &dir, &format!("{name}-main"));
        h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(talk)));
        settle(&mut h);
        shoot_main(&mut h, &dir, &format!("{name}-conversation"));
        if name == "deep-sea" {
            // The file changed on disk, on the same base: loud bar, accent
            // and hovered row, taken within a second, with a row hovered.
            let file = themes.join(file);
            let loud = std::fs::read_to_string(&file)
                .unwrap()
                .replace("bar = \"#15262d\"", "bar = \"#ff00ff\"")
                .replace("hover-row = \"#183039\"", "hover-row = \"#ffaa00\"")
                .replace("accent = \"#4fd1c5\"", "accent = \"#00ff00\"");
            std::fs::write(&file, &loud).unwrap();
            let now = h.ctx.input(|i| i.time);
            for _ in 0..2 {
                h.input_mut().time = Some(now + 1.5);
                h.run_steps(1);
            }
            h.input_mut().time = None;
            settle(&mut h);
            h.hover_at(egui::pos2(200.0, 158.0));
            settle(&mut h);
            shoot_main(&mut h, &dir, "deep-sea-reloaded");
            std::fs::copy(samples.join("deep-sea.toml"), &file).unwrap();
            let now = h.ctx.input(|i| i.time);
            for _ in 0..2 {
                h.input_mut().time = Some(now + 1.5);
                h.run_steps(1);
            }
            h.input_mut().time = None;
            settle(&mut h);
        }
        // Options › Appearance: the Theme list open.
        h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
        settle(&mut h);
        h.get_by_label("General").click();
        settle(&mut h);
        let combo = egui::accesskit::Role::ComboBox;
        let is_list = |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == combo;
        h.query_all_by_label("Theme").find(is_list).unwrap().scroll_to_me();
        settle(&mut h);
        h.query_all_by_label("Theme").find(is_list).unwrap().click();
        settle(&mut h);
        shoot_main(&mut h, &dir, &format!("{name}-options-theme-list"));
        // A file whose weak text is under 4.5:1: the warning.
        h.query_all_by_label("Faint").last().unwrap().click();
        settle(&mut h);
        // (The pointer off the words.)
        h.hover_at(egui::pos2(400.0, 600.0));
        settle(&mut h);
        shoot_main(&mut h, &dir, &format!("{name}-options-contrast-warning"));
    }
    eprintln!("{}", dir.display());
}

/// [`shoot`] without setting the theme: the window's own theme file.
fn shoot_main(h: &mut Harness<'_, Moonglow>, dir: &std::path::Path, name: &str) {
    h.run_steps(3);
    let image = h.render().expect("render");
    image.save(dir.join(format!("{name}.png"))).unwrap();
}
