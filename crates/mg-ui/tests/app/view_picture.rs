//! A project's command with `view_picture = true` (TDoD's ruling R1264):
//! before it runs, the area view shown last is written to a PNG as it
//! was drawn, named in `MOONGLOW_VIEW_PNG`; unset where no area view is
//! open, and for a command without the option.

use crate::common::*;

/// The command's script copies the picture it is given into `seen`, or
/// writes `unset` to `seen.txt` where it is given none.
fn script(seen: &std::path::Path) -> (String, String) {
    let png = seen.join("seen.png");
    let txt = seen.join("seen.txt");
    let unix = format!(
        "if [ -n \"${{MOONGLOW_VIEW_PNG+set}}\" ]; then cp \"$MOONGLOW_VIEW_PNG\" '{}' && echo \
         \"$MOONGLOW_VIEW_PNG\" > '{}'; else echo unset > '{}'; fi",
        png.display(),
        txt.display(),
        txt.display()
    );
    let windows = format!(
        "if defined MOONGLOW_VIEW_PNG (copy /Y \"%MOONGLOW_VIEW_PNG%\" \"{}\" >NUL && echo \
         %MOONGLOW_VIEW_PNG%> \"{}\") else (echo unset> \"{}\")",
        png.display(),
        txt.display(),
        txt.display()
    );
    (unix, windows)
}

/// Steps until the job running is over, within a minute.
fn until_idle(h: &mut Harness<'_, Moonglow>) {
    let started = std::time::Instant::now();
    while h.state().busy() {
        assert!(started.elapsed().as_secs() < 60, "the command never ended");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    h.run_steps(2);
}

/// Runs the project's command `name` (allowed before) to its end; what
/// its script wrote to `seen.txt`.
fn run(h: &mut Harness<'_, Moonglow>, name: &str, seen: &std::path::Path) -> String {
    let _ = std::fs::remove_file(seen.join("seen.txt"));
    let _ = std::fs::remove_file(seen.join("seen.png"));
    h.state_mut().actions.push(mg_ui::Action::ProjectCommand(name.into()));
    h.run_steps(2);
    until_idle(h);
    let said = std::fs::read_to_string(seen.join("seen.txt"));
    let said = said.unwrap_or_else(|e| panic!("{name} wrote nothing ({e}): {:?}", h.state().log));
    said.trim().to_string()
}

/// With the area's view open and drawn, the command is given its
/// picture: the view's own size (under 1920 wide here), the area drawn
/// in it; with no view open, and for a command without the option, the
/// variable is unset.
#[test]
fn a_command_is_given_the_area_view_as_drawn() {
    let Some((app, rs, area)) = area_app("view-picture", "ttr01", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    // The same module as a project folder with two commands.
    let mut m = app.ws.as_ref().unwrap().module.clone();
    let dir = mg_testkit::scratch_dir("ui-view-picture-project");
    let seen = mg_testkit::scratch_dir("ui-view-picture-seen");
    m.save_as(&mg_module::ModuleLocation::Folder(dir.clone())).unwrap();
    let (unix, windows) = script(&seen);
    // (Rust's escapes of these are TOML's.)
    let rules = format!(
        "[commands]\nsubmit = {{ unix = {unix:?}, windows = {windows:?}, writes = false, \
         view_picture = true }}\nplain = {{ unix = {unix:?}, windows = {windows:?}, writes = \
         false }}\n"
    );
    std::fs::write(dir.join("moonglow.toml"), rules).unwrap();
    let mut app = app;
    let project = std::fs::canonicalize(&dir).unwrap().display().to_string();
    let text = if cfg!(windows) { windows } else { unix };
    for name in ["submit", "plain"] {
        app.settings.allowed_commands.push((project.clone(), name.into(), text.clone()));
    }
    // (Its area's tab not asked for, nor opened as the one shown last.)
    app.actions.clear();
    app.settings.no_last_area = true;
    app.open_module(&dir);
    let mut h = area_gpu_harness(app, rs, AREA_HARNESS_WIDTH, 800.0);
    h.run_steps(3);
    assert!(h.state().ws.as_ref().unwrap().module.project_file.warnings.is_empty());

    // No area view open: no picture.
    assert!(h.state().area_views.is_empty());
    assert_eq!(run(&mut h, "submit", &seen), "unset");
    assert!(!seen.join("seen.png").exists());

    // The area's view open and drawn.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    settle(&mut h);
    let size = h.state().area_views[&area].picture_size().expect("drawn");
    let named = run(&mut h, "submit", &seen);
    assert!(named.ends_with("view.png"), "{named}");
    let png = std::fs::read(seen.join("seen.png")).unwrap();
    let picture = mg_image::png::read_picture(&png, 1 << 26).unwrap();
    assert!(size.0 <= 1920, "{size:?}");
    assert_eq!((picture.width, picture.height), size);
    // The area drawn: many colors, not the background alone, opaque.
    let colors: std::collections::HashSet<[u8; 3]> =
        picture.data.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect();
    assert!(colors.len() > 500, "{} colors", colors.len());
    assert!(picture.data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    let kept = mg_testkit::test_output().join("view-picture");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::write(kept.join("submit-view.png"), &png).unwrap();

    // A command without the option is given none, the view open.
    assert_eq!(run(&mut h, "plain", &seen), "unset");
}

/// A project folder of a builder's haks (`MG_TDOD`'s hak list, found in
/// `MOONGLOW_HAKS`), linked into a scratch user folder, with one area of
/// 4 by 4 tiles on the tileset of the project's first area file (from a
/// hak), and `rules` as its moonglow.toml; the app on it, its area's tab
/// asked for, and the area. None, said, without the project or its haks.
#[cfg(unix)]
fn builder_haks_project(
    name: &str,
    rules: &str,
) -> Option<(Moonglow, egui_wgpu::RenderState, ResRef, std::path::PathBuf)> {
    use mg_module::new::{AreaSpec, add_area, new_module};
    let project = mg_testkit::builder_project()?;
    let root = mg_testkit::nwn_root()?;
    let ifo = std::fs::read(project.join("src/module.ifo.json")).ok()?;
    let ifo: serde_json::Value = serde_json::from_slice(&ifo).unwrap();
    let haks: Vec<String> = (ifo["Mod_HakList"]["value"].as_array()?.iter())
        .filter_map(|h| h["Mod_Hak"]["value"].as_str().map(str::to_owned))
        .collect();
    let Some(haks_dir) = (mg_testkit::builder_hak_dirs().into_iter())
        .find(|d| haks.first().is_some_and(|h| d.join(format!("{h}.hak")).is_file()))
    else {
        eprintln!("skipped: the project's haks are not in MOONGLOW_HAKS");
        return None;
    };
    let mut areas: Vec<_> = std::fs::read_dir(project.join("src"))
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with(".are.json"))
        .collect();
    areas.sort();
    let rs = gpu()?;
    let scratch = mg_testkit::scratch_dir(&format!("ui-{name}"));
    let user = scratch.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    for hak in &haks {
        let file = format!("{hak}.hak");
        let to = user.join("hak").join(&file);
        let _ = std::fs::remove_file(&to);
        if haks_dir.join(&file).is_file() {
            mg_testkit::link_or_copy(&haks_dir.join(&file), &to).unwrap();
        }
    }
    let install = mg_resman::GameInstall::new(&root, Some(user.clone()), "en");
    let mut game = mg_rules::GameData::open(&install).unwrap();
    // (The first area's tileset that a hak gives: none of the game's.)
    let tileset = areas.iter().find_map(|p| {
        let are: serde_json::Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
        let tileset = ResRef::from_str(are["Tileset"]["value"].as_str()?).ok()?;
        let key = ResKey::new(tileset, ResType::SET);
        (!game.resman.contains(&key)).then_some(tileset)
    });
    let Some(tileset) = tileset else {
        eprintln!("skipped: no area of the project is on a hak's tileset");
        return None;
    };
    game.resman.add_haks(&install, &haks).unwrap();
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Haks", &mut rng).unwrap();
    let spec = AreaSpec { name: "Field".into(), tileset, width: 4, height: 4 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let ifo_key = ResKey::parse("module", ResType::IFO).unwrap();
    let mut ifo = m.gff(&ifo_key).unwrap().unwrap();
    ifo.root.set("Mod_HakList", mg_module::attach::hak_list(&ifo.root, &haks));
    m.set_gff(ifo_key, &ifo).unwrap();
    let dir = scratch.join("project");
    let _ = std::fs::remove_dir_all(&dir);
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    std::fs::write(dir.join("moonglow.toml"), rules).unwrap();
    let mut app = Moonglow::new(Some(install), Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.settings.game_shaders = Some(chosen_game_shaders());
    app.set_render_state(rs.clone());
    app.open_module(&dir);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    Some((app, rs, area, dir))
}

/// While a command that may write the module's files runs (its haks
/// closed, as TDoD's Submit has them, waiting for its line of input),
/// the area view keeps the picture it had: it does not draw the area
/// again without the haks' tiles. Its picture is taken before the haks
/// close. Needs `MG_TDOD` and its haks in `MOONGLOW_HAKS`.
#[cfg(unix)]
#[test]
fn a_command_s_closed_haks_leave_the_view_as_it_was() {
    for on in [false, true] {
        with_game_shaders(on, || closed_haks_leave_the_view(on));
    }
}

/// [`a_command_s_closed_haks_leave_the_view_as_it_was`] with the game's
/// shaders (`on`) or Moonglow's.
#[cfg(unix)]
fn closed_haks_leave_the_view(on: bool) {
    let text = hold_text(true);
    let rules = format!("[commands]\nhold = {{ run = {text:?}, view_picture = true }}\n");
    let Some((mut app, rs, area, dir)) =
        builder_haks_project(&format!("view-picture-haks-{on}"), &rules)
    else {
        return;
    };
    let project = std::fs::canonicalize(&dir).unwrap().display().to_string();
    app.settings.allowed_commands.push((project, "hold".into(), text));
    // (Each run of the command killed, its group, if the test fails while
    // it waits.)
    let mut held = Held::default();
    // (The command waits for the test: run beside the window, as it is.)
    app.background_jobs = true;
    let mut h = area_gpu_harness(app, rs, AREA_HARNESS_WIDTH, 800.0);
    settle(&mut h);
    let out = mg_testkit::test_output().join(format!("view-picture-{on}"));
    std::fs::create_dir_all(&out).unwrap();
    let before = h.render().expect("render");
    before.save(out.join("haks-before.png")).unwrap();
    h.state_mut().actions.push(mg_ui::Action::ProjectCommand("hold".into()));
    held.take(&mut h, &dir);
    assert!(h.state().busy(), "{:?}", h.state().log.entries);
    // (Time for the view to draw again, were it to.)
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(2) {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.step();
    }
    let during = h.render().expect("render");
    during.save(out.join("haks-during.png")).unwrap();
    // The view as it was: the same color where the area is drawn above
    // the view's middle, clear of the job's window and the view's own
    // buttons at its right (the area's tiles, not the black behind the
    // grid, wherever the hak's tileset puts them), and no tileset read
    // again.
    let rect = h.state().area_views[&area].rect;
    let mean_at = |img: &image::RgbaImage, (x0, y0): (u32, u32)| {
        let mut sum = [0u64; 3];
        for y in y0..y0 + 80 {
            for x in x0..x0 + 80 {
                let p = img.get_pixel(x, y);
                (0..3).for_each(|c| sum[c] += u64::from(p[c]));
            }
        }
        sum.map(|s| s / 6400)
    };
    // (The brightest of the squares of that band, in the picture before.)
    let (left, right) = (rect.left() as u32 + 40, rect.right() as u32 - 200);
    let (top, foot) = (rect.top() as u32 + 20, rect.center().y as u32 - 120);
    let corner = (top..=foot)
        .step_by(20)
        .flat_map(|y| (left..=right).step_by(20).map(move |x| (x, y)))
        .max_by_key(|&at| mean_at(&before, at).iter().sum::<u64>())
        .expect("a square above the view's middle");
    let middle = |img: &image::RgbaImage| mean_at(img, corner);
    let (was, now) = (middle(&before), middle(&during));
    assert!(was.iter().sum::<u64>() > 60, "the area drawn before: {was:?}");
    // (Dimmed under the job's window, as the whole window is, to about
    // three fifths; drawn without the haks, the grid alone, it was black.)
    let sum = |c: &[u64; 3]| c.iter().sum::<u64>();
    assert!(sum(&now) * 3 > sum(&was), "{was:?} then {now:?}");
    assert!(
        !h.state().log.entries.iter().any(|(_, m)| m.contains("not found")),
        "{:?}",
        h.state().log.entries
    );
    std::fs::write(dir.join("go"), "").unwrap();
    until_idle(&mut h);
    settle(&mut h);
    let after = h.render().expect("render");
    after.save(out.join("haks-after.png")).unwrap();
    // Read again with the haks open again: drawn as before.
    assert!(!h.state().areas_held_for_tests());
    let again = middle(&after);
    let same = |a: &[u64; 3], b: &[u64; 3], by| a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= by);
    assert!(again.iter().sum::<u64>() > 60, "{again:?}");
    assert!(same(&was, &again, 3), "{was:?} then {again:?}");
    // A second command at once, the views read again since: it is given
    // the area as before (waited for if need be), not its grid alone.
    let first = mg_image::png::read_picture(&std::fs::read(dir.join("seen.png")).unwrap(), 1 << 26);
    let first = first.unwrap();
    std::fs::remove_file(dir.join("seen.png")).unwrap();
    h.state_mut().actions.push(mg_ui::Action::ProjectCommand("hold".into()));
    held.take(&mut h, &dir);
    let started = std::time::Instant::now();
    while !dir.join("seen.png").exists() {
        assert!(started.elapsed().as_secs() < 60, "{:?}", h.state().log.entries);
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
    std::fs::write(dir.join("go"), "").unwrap();
    until_idle(&mut h);
    let second =
        mg_image::png::read_picture(&std::fs::read(dir.join("seen.png")).unwrap(), 1 << 26);
    // (Red and green, over the brightest 80-pixel square of the first
    // picture, where the area is drawn whatever the tileset, and over the
    // whole picture.)
    let mean_in = |p: &mg_image::Rgba, (x0, y0): (u32, u32), (w, h): (u32, u32)| {
        let mut sum = 0u64;
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = (y * p.width + x) as usize * 4;
                sum += u64::from(p.data[i]) + u64::from(p.data[i + 1]);
            }
        }
        sum / u64::from(w * h)
    };
    let mean = |p: &mg_image::Rgba| mean_in(p, (0, 0), (p.width, p.height));
    let second = second.unwrap();
    assert_eq!((first.width, first.height), (second.width, second.height));
    let square = (0..first.height - 80)
        .step_by(20)
        .flat_map(|y| (0..first.width - 80).step_by(20).map(move |x| (x, y)))
        .max_by_key(|&at| mean_in(&first, at, (80, 80)))
        .expect("a square");
    let (was, now) = (mean_in(&first, square, (80, 80)), mean_in(&second, square, (80, 80)));
    assert!(was > 40, "the area in the first picture: {was}");
    // (Given the grid alone, it was black there.)
    assert!(now * 2 > was, "{was} then {now}");
    assert!(
        on || mean(&first).abs_diff(mean(&second)) <= 4,
        "{} then {}",
        mean(&first),
        mean(&second)
    );
    let seen = std::fs::read(dir.join("seen.png")).expect("the command was given a picture");
    std::fs::write(out.join("haks-seen.png"), seen).unwrap();
}

/// The command that holds while the test looks (`hold`): it writes its
/// shell's id, the leader of its process group as the app starts it, to
/// `hold.pid`; copies the picture it is given where `copy`; and waits for
/// the test's `go`, for a minute at most.
#[cfg(unix)]
fn hold_text(copy: bool) -> String {
    let copy = if copy { "cp \"$MOONGLOW_VIEW_PNG\" seen.png; " } else { "" };
    format!(
        "echo $$ > hold.pid; {copy}n=0; while [ ! -f go ]; do sleep 0.05; n=$((n+1)); \
         [ $n -lt 1200 ] || exit 1; done; rm go"
    )
}

/// The process groups of the `hold` commands a test started, killed
/// when it is dropped: a test that fails while one waits leaves none
/// behind (one held the machine's quiet lock for four hours).
#[cfg(unix)]
#[derive(Default)]
struct Held(Vec<i32>);

#[cfg(unix)]
impl Held {
    /// The `hold` command just asked for in `dir`, kept once it has
    /// started (within a minute).
    fn take(&mut self, h: &mut Harness<'_, Moonglow>, dir: &std::path::Path) {
        let file = dir.join("hold.pid");
        let started = std::time::Instant::now();
        loop {
            let pid = std::fs::read_to_string(&file).ok().and_then(|s| s.trim().parse().ok());
            if let Some(pid) = pid {
                std::fs::remove_file(&file).unwrap();
                self.0.push(pid);
                return;
            }
            assert!(started.elapsed().as_secs() < 60, "{:?}", h.state().log.entries);
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.step();
        }
    }
}

#[cfg(unix)]
impl Drop for Held {
    fn drop(&mut self) {
        for pid in &self.0 {
            let group = format!("-{pid}");
            let _ = std::process::Command::new("kill").args(["-KILL", "--", &group]).status();
        }
    }
}

/// Whether process group `pid` has a process left.
#[cfg(unix)]
fn group_alive(pid: i32) -> bool {
    let group = format!("-{pid}");
    let quiet = std::process::Stdio::null();
    let kill = std::process::Command::new("kill").args(["-0", "--", &group]).stderr(quiet).status();
    kill.is_ok_and(|s| s.success())
}

/// A test that fails while its `hold` command waits leaves no command
/// behind: [`Held`] kills its group as the test unwinds, and the
/// window's job ends.
#[cfg(unix)]
#[test]
fn a_failing_test_leaves_no_command_waiting() {
    let Some((app, rs, _)) = area_app("view-picture-held", "ttr01", None, 4, None, &|_, _, _| {})
    else {
        return;
    };
    let mut m = app.ws.as_ref().unwrap().module.clone();
    let dir = mg_testkit::scratch_dir("ui-view-picture-held-project");
    m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
    let text = hold_text(false);
    std::fs::write(dir.join("moonglow.toml"), format!("[commands]\nhold = {{ run = {text:?} }}\n"))
        .unwrap();
    let mut app = app;
    let project = std::fs::canonicalize(&dir).unwrap().display().to_string();
    app.settings.allowed_commands.push((project, "hold".into(), text));
    app.actions.clear();
    app.settings.no_last_area = true;
    app.background_jobs = true;
    app.open_module(&dir);
    let mut h = area_gpu_harness(app, rs, AREA_HARNESS_WIDTH, 800.0);
    h.run_steps(2);
    let mut pid = None;
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut held = Held::default();
        h.state_mut().actions.push(mg_ui::Action::ProjectCommand("hold".into()));
        held.take(&mut h, &dir);
        pid = held.0.first().copied();
        assert!(group_alive(pid.unwrap()), "the command waits");
        panic!("failing on purpose, the command waiting");
    }));
    assert!(failed.is_err());
    let pid = pid.expect("the command started");
    let started = std::time::Instant::now();
    while group_alive(pid) || h.state().busy() {
        assert!(started.elapsed().as_secs() < 30, "the command outlived the test");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.step();
    }
}

/// The area's module as a project folder with `submit` (allowed, with
/// `view_picture`), jobs and reading beside the window as the
/// application has them, its area's tab just opened (the view being
/// drawn) and `submit` asked for: it waits. The harness, the area and
/// the folder its script writes to.
fn waiting_harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef, std::path::PathBuf)> {
    let (app, rs, area) = area_app(name, "ttr01", None, 4, None, &|_, _, _| {})?;
    let mut m = app.ws.as_ref().unwrap().module.clone();
    let dir = mg_testkit::scratch_dir(&format!("ui-{name}-project"));
    let seen = mg_testkit::scratch_dir(&format!("ui-{name}-seen"));
    m.save_as(&mg_module::ModuleLocation::Folder(dir.clone())).unwrap();
    let (unix, windows) = script(&seen);
    std::fs::write(
        dir.join("moonglow.toml"),
        format!(
            "[commands]\nsubmit = {{ unix = {unix:?}, windows = {windows:?}, writes = false, \
             view_picture = true }}\n"
        ),
    )
    .unwrap();
    let mut app = app;
    let project = std::fs::canonicalize(&dir).unwrap().display().to_string();
    let text = if cfg!(windows) { windows } else { unix };
    app.settings.allowed_commands.push((project, "submit".into(), text));
    app.actions.clear();
    app.settings.no_last_area = true;
    app.background_jobs = true;
    app.open_module(&dir);
    let mut h = area_gpu_harness(app, rs, AREA_HARNESS_WIDTH, 800.0);
    h.run_steps(2);
    let _ = std::fs::remove_file(seen.join("seen.txt"));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    h.step();
    h.step();
    assert!(h.state().area_views.contains_key(&area));
    h.state_mut().actions.push(mg_ui::Action::ProjectCommand("submit".into()));
    h.step();
    assert!(h.state().command_waits_for_view(), "{:?}", h.state().log.entries);
    Some((h, area, seen))
}

/// A command run while the area view is still being drawn (its tab just
/// opened, its models and textures read beside the window) waits until
/// the view is drawn whole, then runs with a picture of it: never one of
/// a view half drawn. With Moonglow's shaders and the game's.
#[test]
fn a_command_waits_for_the_view_to_be_drawn_whole() {
    for on in [false, true] {
        with_game_shaders(on, || {
            let name = format!("view-picture-wait-{on}");
            let Some((mut h, area, seen)) = waiting_harness(&name) else { return };
            let started = std::time::Instant::now();
            while !seen.join("seen.txt").exists() || h.state().busy() {
                assert!(started.elapsed().as_secs() < 60, "{:?}", h.state().log.entries);
                std::thread::sleep(std::time::Duration::from_millis(10));
                h.step();
            }
            assert!(!h.state().command_waits_for_view());
            let named = std::fs::read_to_string(seen.join("seen.txt")).unwrap();
            assert!(named.trim().ends_with("view.png"), "{named}: {:?}", h.state().log.entries);
            let png = std::fs::read(seen.join("seen.png")).unwrap();
            let picture = mg_image::png::read_picture(&png, 1 << 26).unwrap();
            let size = h.state().area_views[&area].picture_size();
            assert_eq!(Some((picture.width, picture.height)), size);
            let colors: std::collections::HashSet<[u8; 3]> =
                picture.data.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect();
            assert!(colors.len() > 500, "{} colors", colors.len());
        });
    }
}

/// A command waiting for the view when its module closes is forgotten
/// with it: it never runs in the next one.
#[test]
fn a_waiting_command_goes_with_its_module() {
    let Some((mut h, _, seen)) = waiting_harness("view-picture-closed") else { return };
    h.state_mut().close();
    assert!(!h.state().command_waits_for_view());
    h.run_steps(5);
    assert!(!seen.join("seen.txt").exists(), "{:?}", h.state().log.entries);
}
