//! Helpers shared by the engine tests.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use mg_image::Rgba;

use mg_core::{ResRef, ResType};
use mg_erf::{Erf, ErfWriter};
use mg_gff::{Gff, Struct, Value};
use mg_resman::ResKey;

/// The local NWNX build (`MOONGLOW_NWNX_HOME`, else
/// `~/.local/opt/nwnx/current`), or none: the test skips, or fails where
/// the corpus is required (`MOONGLOW_REQUIRE_CORPUS`).
#[allow(dead_code)]
pub(crate) fn nwnx_home() -> Option<PathBuf> {
    let home = std::env::var_os("MOONGLOW_NWNX_HOME").map(PathBuf::from).or_else(|| {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/opt/nwnx/current"))
    });
    let home = home.filter(|h| h.join("Binaries/NWNX_Core.so").is_file());
    if home.is_none() {
        assert!(!mg_testkit::corpus_required(), "MOONGLOW_REQUIRE_CORPUS: no NWNX build");
        eprintln!("skipped: no NWNX build (MOONGLOW_NWNX_HOME)");
    }
    home
}

/// Builds `<dir>/modules/<name>.mod` from a shipped module with `script`
/// (NWScript source) as OnModuleLoad, the given haks attached and `extra`
/// resources added.
#[allow(dead_code)]
pub(crate) fn probe_module(
    root: &Path,
    dir: &Path,
    name: &str,
    script: &str,
    haks: &[&str],
    extra: &[(ResKey, Vec<u8>)],
) {
    let compiler = mg_testkit::nwn_tool("nwn_script_comp").expect("nwn_script_comp");
    std::fs::create_dir_all(dir.join("modules")).unwrap();
    let nss = dir.join(format!("{name}.nss"));
    let ncs = dir.join(format!("{name}.ncs"));
    std::fs::write(&nss, script).unwrap();
    let out = Command::new(&compiler)
        .args(["-o", ncs.to_str().unwrap(), nss.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "compile failed: {}", String::from_utf8_lossy(&out.stderr));

    let data = std::fs::read(root.join("data/mod/Neverwinter Chess.mod")).unwrap();
    let erf = Erf::read(&data).unwrap();
    let mut w = ErfWriter::new(*b"MOD ");
    for e in &erf.entries {
        let mut bytes = erf.data(e).unwrap().into_owned();
        if e.restype == ResType::IFO {
            let mut ifo = Gff::read(&bytes).unwrap();
            ifo.root.set("Mod_OnModLoad", Value::ResRef(name.as_bytes().to_vec()));
            let list = haks
                .iter()
                .map(|h| {
                    let mut s = Struct::new(8);
                    s.set("Mod_Hak", Value::String(h.as_bytes().to_vec()));
                    s
                })
                .collect();
            ifo.root.set("Mod_HakList", Value::List(list));
            bytes = ifo.to_bytes().unwrap();
        }
        w.add(e.resref, e.restype, bytes).unwrap();
    }
    for (k, data) in extra {
        w.add(k.resref, k.restype, data.clone()).unwrap();
    }
    w.add(ResRef::from_str(name).unwrap(), ResType::NCS, std::fs::read(&ncs).unwrap()).unwrap();
    std::fs::write(dir.join(format!("modules/{name}.mod")), w.to_bytes().unwrap()).unwrap();
}

/// Rewrites every GFF in the module with Moonglow's writer, as a module
/// whose every resource was edited would be saved.
#[allow(dead_code)] // not every test binary uses every helper
pub(crate) fn rewrite_all_gffs(m: &mut mg_module::Module) {
    let keys: Vec<ResKey> = m.keys().copied().filter(|k| k.restype.is_gff()).collect();
    for k in keys {
        let gff = m.gff(&k).unwrap().unwrap();
        m.set_gff(k, &gff).unwrap();
    }
}

/// Compiles NWScript source with the official compiler (`nwn_script_comp`).
#[allow(dead_code)]
pub(crate) fn compile(dir: &Path, name: &str, source: &str) -> Vec<u8> {
    let compiler = mg_testkit::nwn_tool("nwn_script_comp").expect("nwn_script_comp");
    let nss = dir.join(format!("{name}.nss"));
    let ncs = dir.join(format!("{name}.ncs"));
    std::fs::write(&nss, source).unwrap();
    let out = Command::new(&compiler)
        .args(["-o", ncs.to_str().unwrap(), nss.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "compile failed: {}", String::from_utf8_lossy(&out.stderr));
    std::fs::read(&ncs).unwrap()
}

/// Walks every area and object during module load, before any heartbeat or
/// AI has run, yielding with `DelayCommand` only when the instruction budget
/// runs low (then resuming at the same area and object). Ends with the done
/// marker and padding that makes the server flush its buffered log.
#[allow(dead_code)]
pub(crate) const PROBE: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }

void Finish()
{
    Log("MG_DONE");
    int i;
    for (i = 0; i < 2000; i++)
        Log("MG_PAD ................................................................");
}

void ProbeFrom(int nArea, int nObj)
{
    int a = 0;
    object oArea = GetFirstArea();
    while (GetIsObjectValid(oArea) && a < nArea) { oArea = GetNextArea(); a++; }
    while (GetIsObjectValid(oArea))
    {
        string sArea = GetResRef(oArea);
        if (nObj == 0)
            Log("MG_AREA " + sArea + "|" + GetTag(oArea) + "|" + GetName(oArea));
        int i = 0;
        object o = GetFirstObjectInArea(oArea);
        while (GetIsObjectValid(o))
        {
            if (i >= nObj)
            {
                if (GetScriptInstructionsRemaining() < 20000)
                {
                    DelayCommand(0.0, ProbeFrom(a, i));
                    return;
                }
                vector v = GetPosition(o);
                Log("MG_OBJ " + sArea + "|" + IntToString(GetObjectType(o)) + "|" + GetTag(o)
                    + "|" + GetResRef(o) + "|" + FloatToString(v.x, 0, 2) + "," + FloatToString(v.y, 0, 2)
                    + "," + FloatToString(v.z, 0, 2) + "|" + FloatToString(GetFacing(o), 0, 1));
            }
            i++;
            o = GetNextObjectInArea(oArea);
        }
        nObj = 0;
        a++;
        oArea = GetNextArea();
    }
    DelayCommand(0.0, Finish());
}

void main()
{
    Log("MG_MODULE " + GetName(GetModule()) + "|" + GetTag(GetModule()));
    ProbeFrom(0, 0);
}
"#;

/// What [`PROBE`] sees of a shipped module as it is (the module with the
/// probe as its OnModuleLoad, nothing else touched): its [`world`], or
/// `None` if the server did not finish. Run once per module for all the
/// tests of the binary that compare a changed module with it.
#[allow(dead_code)]
pub(crate) fn original_world(root: &Path, module: &Path) -> Option<Vec<String>> {
    use mg_schema::StructExt;
    use std::sync::OnceLock;
    static WORLDS: mg_testkit::Shared<PathBuf, Option<Vec<String>>> = mg_testkit::Shared::new();
    static SCRATCH: OnceLock<(PathBuf, Vec<u8>)> = OnceLock::new();
    WORLDS.get(&module.to_path_buf(), || {
        let (dir, probe) = SCRATCH.get_or_init(|| {
            let dir = mg_testkit::scratch_dir("engine_original");
            let probe = compile(&dir, "mg_probe", PROBE);
            (dir, probe)
        });
        let mut m = mg_module::Module::open(module).unwrap();
        let mut info = m.info().unwrap();
        info.root.write(&mg_schema::ifo::MOD_ON_MOD_LOAD, ResRef::from_str("mg_probe").unwrap());
        m.set_info(&info).unwrap();
        m.set(ResKey::new(ResRef::from_str("mg_probe").unwrap(), ResType::NCS), probe.clone());
        let stem: String = module
            .file_name()
            .unwrap()
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let user = dir.join(&stem);
        m.save_as(&mg_module::ModuleLocation::Archive(user.join("modules/original.mod"))).unwrap();
        let run = mg_testkit::engine::run_server(
            root,
            &user,
            "original",
            "MG_DONE",
            Duration::from_secs(300),
        )
        .unwrap();
        run.finished.then(|| world(&run))
    })
}

/// The probe's view of the world, sorted. Creatures keep only their area,
/// type, tag and blueprint: their AI may move them between probe chunks.
#[allow(dead_code)]
pub(crate) fn world(run: &mg_testkit::engine::ServerRun) -> Vec<String> {
    let mut lines: Vec<String> = ["MG_MODULE", "MG_AREA", "MG_OBJ"]
        .iter()
        .flat_map(|tag| run.values(tag).into_iter().map(move |v| format!("{tag} {v}")))
        .map(|l| match l.strip_prefix("MG_OBJ ") {
            Some(obj) if obj.split('|').nth(1) == Some("1") => {
                let identity: Vec<&str> = obj.split('|').take(4).collect();
                format!("MG_OBJ {} (creature)", identity.join("|"))
            }
            _ => l,
        })
        .collect();
    lines.sort();
    lines
}

/// The game client's settings for tests, for a controlled comparison
/// (merged into the client's defaults): no splash, movies or effects that
/// Moonglow doesn't draw, and Moonglow's texture filtering (8× anisotropic).
#[allow(dead_code)]
pub(crate) const SETTINGS: &str = r#"[graphics]
	[graphics.fbo]
		[graphics.fbo.hdr-bloom]
			enabled = false
		[graphics.fbo.high-contrast]
			enabled = false
		[graphics.fbo.sharpen]
			enabled = false
		[graphics.fbo.ssao]
			enabled = false
		[graphics.fbo.vibrance]
			enabled = false
	[graphics.general]
		shader-quality = "High Quality"
	[graphics.grass]
		mode = 0
	[graphics.hilite]
		enabled = false
	[graphics.intro]
		[graphics.intro.splash]
			enabled = false
	[graphics.keyholing]
		enabled = false
	[graphics.lod]
		enabled = false
	[graphics.movies]
		enabled = false
		[graphics.movies.intro]
			enabled = false
	[graphics.shadows]
		[graphics.shadows.creatures]
			mode = 0
		[graphics.shadows.environment]
			enabled = false
	[graphics.skyboxes]
		enabled = false
	[graphics.tile-borders]
		enabled = false
	[graphics.video]
		[graphics.video.anisotropic-filtering]
			mode = 8
"#;

/// The game client's settings as a player has them: its defaults (bloom,
/// high contrast, sharpen, ambient occlusion and vibrance on; "Performance"
/// shaders) with no splash or movies, and with `quality` as the shader
/// quality, `max_lights` and the anisotropic filtering of the project's
/// owner when `owner` (2026-10: "High Quality", 64 lights, 16×). Keyholing,
/// highlights and tile borders are off in both, so that the pictures
/// compare.
#[allow(dead_code)]
pub(crate) fn player_settings(owner: bool) -> String {
    let (quality, lights, aniso) =
        if owner { ("High Quality", 64, 16) } else { ("Performance", 32, 1) };
    format!(
        "[graphics]\n\
         \t[graphics.general]\n\t\tshader-quality = \"{quality}\"\n\
         \t[graphics.hilite]\n\t\tenabled = false\n\
         \t[graphics.intro]\n\t\t[graphics.intro.splash]\n\t\t\tenabled = false\n\
         \t[graphics.keyholing]\n\t\tenabled = false\n\
         \t[graphics.lighting]\n\t\tmax-lights = {lights}\n\
         \t[graphics.movies]\n\t\tenabled = false\n\
         \t\t[graphics.movies.intro]\n\t\t\tenabled = false\n\
         \t[graphics.tile-borders]\n\t\tenabled = false\n\
         \t[graphics.video]\n\t\t[graphics.video.anisotropic-filtering]\n\t\t\tmode = {aniso}\n"
    )
}

#[allow(dead_code)]
pub(crate) fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One client at a time in this process, and the machine's display lock
/// (`mg_testkit::display`, taken once and kept to the end of the run: a batch
/// reads `DISPLAY` once). Every run of the client takes it first, before its
/// readiness clock starts; `run-client.sh` is told it is held
/// ([`client_script`]).
#[allow(dead_code)]
pub(crate) fn client_lock() -> std::sync::MutexGuard<'static, ()> {
    static ONE_CLIENT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let only = ONE_CLIENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    mg_testkit::display::hold();
    only
}

/// A client test's start: the display lock, then the GPU (the machine's
/// order: a test holding the GPU never waits for the display), unless the
/// test only replays pictures of an earlier run (`MG_CLIENT_PICTURES`),
/// which never runs the client. (`MG_CLIENT_CAPTURED` still takes it: a
/// picture not kept yet is taken with the client.)
#[allow(dead_code)]
pub(crate) fn gpu_after_display() {
    if std::env::var_os("MG_CLIENT_PICTURES").is_none() {
        mg_testkit::display::hold();
    }
    mg_testkit::gpu::hold();
}

/// Stops a client started with `run-client.sh`: a SIGTERM to the launcher,
/// which stops the client (kill -9) and writes the display history's end
/// line (`docs/locks.md`), then a kill -9 of the launcher if it has not
/// ended in 10 seconds.
#[allow(dead_code)]
pub(crate) fn stop_client(child: &mut std::process::Child) {
    let _ = Command::new("kill").args(["-TERM", &child.id().to_string()]).status();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        if child.try_wait().is_ok_and(|s| s.is_some()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// The client's launcher, told that the display is held (by
/// [`client_lock`]), so that it takes nothing of its own.
#[allow(dead_code)]
pub(crate) fn client_script() -> Command {
    let mut command = Command::new(repo().join("tools/nwclient/run-client.sh"));
    mg_testkit::display::held_by_us(&mut command);
    command
}

/// Runs the client until the scene is ready and screenshots its window.
/// One client at a time: the screenshot finds the window by its title.
///
/// With `MG_CLIENT_PICTURES` set to the `test-output` folder of an earlier
/// run, the client isn't run: its picture and log are taken from that
/// run's folder of the same name, so that a reading's Moonglow side is
/// drawn again (after a change to the renderer) beside the client's
/// picture without the client or the off-screen display.
pub(crate) fn client_screenshot(dir: &Path, module: &str) -> Option<Rgba> {
    if let Some(earlier) = std::env::var_os("MG_CLIENT_PICTURES") {
        let from = Path::new(&earlier).join(dir.file_name()?);
        let log = "user/logs/nwclientLog1.txt";
        std::fs::create_dir_all(dir.join("user/logs")).ok()?;
        std::fs::copy(from.join(log), dir.join(log)).ok()?;
        std::fs::copy(from.join("client.png"), dir.join("client.png")).ok()?;
        eprintln!("the client's picture of {}", from.display());
        return Some(read_png(&dir.join("client.png")));
    }
    let _only = client_lock();
    // In single player the game's server logs to the client's log.
    let log = dir.join("user/logs/nwclientLog1.txt");
    let _ = std::fs::remove_file(&log);
    let mut child = client_script()
        .arg(dir)
        .args(["+TestNewModule", module])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    let mut ready = false;
    while start.elapsed() < Duration::from_secs(180) {
        if std::fs::read_to_string(&log).is_ok_and(|l| l.contains("MG_READY")) {
            ready = true;
            break;
        }
        // (A client that ended, crashed on the module, won't get there.)
        if child.try_wait().is_ok_and(|s| s.is_some()) {
            eprintln!("the client ended before the scene was ready (see {})", dir.display());
            return None;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    std::thread::sleep(Duration::from_secs(3));
    let shot = dir.join("client.png");
    let ok = ready
        && Command::new("python3")
            .arg(repo().join("tools/aurora/xdrive.py"))
            .args(["winshot", "Neverwinter Nights: Enhanced Edition"])
            .arg(&shot)
            .status()
            .is_ok_and(|s| s.success());
    stop_client(&mut child);
    ok.then(|| read_png(&shot))
}

#[allow(dead_code)]
/// [`client_screenshot`], kept as `captures/client/<name>.png` in the
/// oracle's folder (`mg_testkit::aurora_capture`'s); with
/// `MG_CLIENT_CAPTURED=1` the picture kept is read instead of running the
/// client again (Moonglow's side of a comparison changed, the scene not).
pub(crate) fn client_capture(dir: &Path, module: &str, name: &str) -> Option<Rgba> {
    let kept = format!("client/{name}.png");
    if std::env::var_os("MG_CLIENT_CAPTURED").is_some()
        && let Some(p) = mg_testkit::aurora_capture(&kept)
    {
        eprintln!("the client's picture as captured: {}", p.display());
        return Some(read_png(&p));
    }
    let shot = client_screenshot(dir, module)?;
    let base = std::env::var_os("MOONGLOW_ORACLE").map(PathBuf::from).or_else(|| {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/moonglow-oracle"))
    });
    if let Some(base) = base {
        let to = base.join("captures").join(&kept);
        if let Some(parent) = to.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        save_png(&shot, &to);
    }
    Some(shot)
}

#[allow(dead_code)]
/// Runs the client until the scene is ready and screenshots its window
/// `shots` times, `gap` apart: each picture with the seconds since the
/// first was taken (the middle of each screenshot's own time, which is
/// measured, not assumed).
pub(crate) fn client_screenshots(
    dir: &Path,
    module: &str,
    shots: usize,
    gap: Duration,
) -> Option<Vec<(f64, Rgba)>> {
    client_screenshots_with(dir, module, shots, gap, &[])
}

#[allow(dead_code)]
/// [`client_screenshots`] with `env` in run-client.sh's environment (as
/// `MG_CLIENT_PRELOAD`, which it hands the client alone).
pub(crate) fn client_screenshots_with(
    dir: &Path,
    module: &str,
    shots: usize,
    gap: Duration,
    env: &[(&str, &str)],
) -> Option<Vec<(f64, Rgba)>> {
    let _only = client_lock();
    let log = dir.join("user/logs/nwclientLog1.txt");
    let _ = std::fs::remove_file(&log);
    let mut child = client_script()
        .arg(dir)
        .args(["+TestNewModule", module])
        .envs(env.iter().copied())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    let mut ready = false;
    while start.elapsed() < Duration::from_secs(180) {
        if std::fs::read_to_string(&log).is_ok_and(|l| l.contains("MG_READY")) {
            ready = true;
            break;
        }
        if child.try_wait().is_ok_and(|s| s.is_some()) {
            eprintln!("the client ended before the scene was ready (see {})", dir.display());
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    std::thread::sleep(Duration::from_secs(3));
    let mut out = Vec::new();
    let mut first = None;
    for i in 0..shots {
        if !ready {
            break;
        }
        if i > 0 {
            std::thread::sleep(gap);
        }
        let shot = dir.join(format!("client_{i}.png"));
        let before = Instant::now();
        let ok = Command::new("python3")
            .arg(repo().join("tools/aurora/xdrive.py"))
            .args(["winshot", "Neverwinter Nights: Enhanced Edition"])
            .arg(&shot)
            .status()
            .is_ok_and(|s| s.success());
        let after = Instant::now();
        if !ok {
            break;
        }
        let at = before + (after - before) / 2;
        let first = *first.get_or_insert(at);
        out.push(((at - first).as_secs_f64(), read_png(&shot)));
    }
    stop_client(&mut child);
    (out.len() == shots).then_some(out)
}

#[allow(dead_code)]
pub(crate) fn read_png(path: &Path) -> Rgba {
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let data = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgb => {
            data.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect()
        }
        _ => data.to_vec(),
    };
    Rgba { width: info.width, height: info.height, data: rgba }
}

#[allow(dead_code)]
pub(crate) fn save_png(img: &Rgba, path: &Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header().unwrap().write_image_data(&img.data).unwrap();
}
