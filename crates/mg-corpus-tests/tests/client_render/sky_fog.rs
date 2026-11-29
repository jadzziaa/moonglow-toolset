//! The sky under a red fog beside the client (Moonglow Client's E10 fog
//! sessions, its `docs/research/area-messages-e10.md`, "The fog after a
//! later order": the sky band off by tints of 6 to 16 at pitch 65).
//!
//! A rural field (ttr01, 8 by 8, the Grass_Clear skybox) lit as The
//! Domains of Dread's `kz_bridge` is (sun ambient 0x5f5855, diffuse
//! 0xb2acaa, the fog clip at 300 m) under a red fog at amounts 0 and 80,
//! the player at the field's south (invisible), the camera
//! `SetCameraFacing(90, distance, 65)` given a second after entry, as
//! Moonglow Client's sessions gave it. `raised` is the same field with
//! every tile a level up (`Tile_Height` 1, 5 m), as the player stands 5 m
//! up in `kz_bridge`. With `MG_AREA_MODULE`, `MG_AREA`, `MG_AREA_PC` and
//! `MG_AREA_HAKS` (as `area_lighting_look` takes them) an area of a
//! module is pictured instead, with its fog made red.
//!
//! Compared: Moonglow Client's regions (`sky`, rows 10 to 300 of 768,
//! columns 0 to 800; `far`, 300 to 480; `near`, 480 to 600, columns 200
//! to 824), by each channel's mean and the tint (the largest channel's
//! mean difference less the smallest); the rows down the band printed.
//!
//! Needs the game and the off-screen display; run by hand:
//! `DISPLAY=$D cargo test -p mg-corpus-tests --release --test client_render sky_fog -- --ignored --nocapture --test-threads 1`.
//! `MG_SKY_CASES` picks cases by name (comma separated);
//! `MG_CLIENT_PICTURES` takes the client's pictures of an earlier run;
//! `MG_SKY_GROUND0` stands the sky at 0 as before 2026-11-28 and
//! `MG_SKY_FOCUS` turns the camera about another height, for comparisons.

use super::*;

/// The fog's red, 0x00BBGGRR.
const RED: u32 = 0x0000_00FF;
/// The camera's pitch, degrees from straight down.
const PITCH: f32 = 65.0;
/// The client's vertical field of view under a script's camera, degrees:
/// fitted with the distance and pitch free on the stock field (`a0_d20`,
/// `a0_d10`), which came out as the script's to a tenth.
const CLIENT_FOV: f32 = 45.0;
/// `kz_bridge`'s sun: ambient and diffuse (0x00BBGGRR).
const KZ_AMBIENT: u32 = 0x005f_5855;
const KZ_DIFFUSE: u32 = 0x00b2_acaa;

/// The largest mean difference allowed in a channel of a region, of 255.
const TOLERANCE: f32 = 2.0;

/// The cases: name, the fog's amount, the script's camera distance, the
/// field's tiles raised. Moonglow Client's valid steps (amount 0 at 20
/// and 10 m, amount 80 at 10 m), on the ground and raised.
const CASES: [(&str, u8, f32, bool); 5] = [
    ("a0_d20", 0, 20.0, false),
    ("a0_d10", 0, 10.0, false),
    ("a80_d10", 80, 10.0, false),
    ("raised_a0_d20", 0, 20.0, true),
    ("raised_a0_d10", 0, 10.0, true),
];

/// Moonglow Client's regions at 1024 by 768 (`area_live::REGIONS`), as
/// fractions: left, top, right, bottom.
pub(super) const REGIONS_E10: [(&str, [f32; 4]); 3] = [
    ("sky", [0.0, 10.0 / 768.0, 800.0 / 1024.0, 300.0 / 768.0]),
    ("far", [0.0, 300.0 / 768.0, 800.0 / 1024.0, 480.0 / 768.0]),
    ("near", [200.0 / 1024.0, 480.0 / 768.0, 824.0 / 1024.0, 600.0 / 768.0]),
];

/// The tint of `ours` against `theirs` over `r`: the largest of the three
/// channels' mean differences (ours less theirs) less the smallest; and
/// the differences.
pub(super) fn tint(theirs: &Rgba, ours: &Rgba, r: [f32; 4]) -> (f32, [f32; 3]) {
    let (a, b) = (mean(theirs, r), mean(ours, r));
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    (d.iter().fold(f32::MIN, |m, &v| m.max(v)) - d.iter().fold(f32::MAX, |m, &v| m.min(v)), d)
}

/// The mean of a row band `[top, top + 6)`, columns 0 to 800 of 1024.
fn row_mean(img: &Rgba, top: usize) -> [f32; 3] {
    let h = img.height as f32;
    mean(img, [0.0, top as f32 / h, 800.0 / 1024.0, (top + 6) as f32 / h])
}

/// A field of `tileset` `w` by `h` tiles, its ARE and GIT, from a new
/// module.
fn field(game: &GameData, tileset: &str, w: u32, h: u32) -> (Gff, Gff) {
    let mut rng = fastrand::Rng::with_seed(11);
    let mut m = new_module(game, "MgField", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: ResRef::from_str(tileset).unwrap(),
        width: w,
        height: h,
    };
    let area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    (are, git)
}

/// The game's camera over `pc` looking north that matches `client`'s
/// picture best on the ground alone, its distance in `distances`, pitch
/// in `pitches` and field of view in `fovs`: a search half a unit apart,
/// then a tenth about the best. The ground is the client's pixels that
/// are neither the red fog's band nor the sky over it (green over 25, red
/// under 150), from the top to 70% down, columns 10 to 90% across, every
/// other pixel: so the far edge of the ground counts, which pins the
/// field of view. Gives the error (gray levels of 255) and the camera's
/// distance, pitch and field of view.
#[allow(clippy::too_many_arguments)]
pub(super) fn fit_on_the_ground(
    gpu: &Gpu,
    game: &GameData,
    scene: &Scene,
    client: &Rgba,
    pc: Vec3,
    distances: (f32, f32),
    pitches: (f32, f32),
    fovs: (f32, f32),
) -> (f32, [f32; 3]) {
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let (w, h) = (client.width as usize, client.height as usize);
    let gray = |img: &Rgba, i: usize| {
        (f32::from(img.data[i]) + f32::from(img.data[i + 1]) + f32::from(img.data[i + 2])) / 3.0
    };
    let ground: Vec<usize> = (0..h * 70 / 100)
        .step_by(2)
        .flat_map(|y| (w / 10..w * 9 / 10).step_by(2).map(move |x| (y * w + x) * 4))
        .filter(|&i| client.data[i + 1] > 25 && client.data[i] < 150)
        .collect();
    let mut error = |p: [f32; 3]| {
        let cam = camera_facing(pc, FACING, p[2], FIT_FOCUS, p[0], p[1]);
        let img = r.render_image(gpu, &game.resman, scene, &cam, client.width, client.height);
        ground.iter().map(|&i| (gray(&img, i) - gray(client, i)).abs()).sum::<f32>()
            / ground.len().max(1) as f32
    };
    let steps = |(low, high): (f32, f32), step: f32| {
        (0..).map(move |k| low + k as f32 * step).take_while(move |&v| v <= high + 1e-3)
    };
    let mut best = (f32::MAX, [0.0; 3]);
    for fov in steps(fovs, 0.5) {
        for pitch in steps(pitches, 0.5) {
            for distance in steps(distances, 0.5) {
                let e = error([distance, pitch, fov]);
                if e < best.0 {
                    best = (e, [distance, pitch, fov]);
                }
            }
        }
    }
    let around = |v: f32| (v - 0.5, v + 0.5);
    let coarse = best.1;
    for fov in steps(around(coarse[2]), 0.1) {
        for pitch in steps(around(coarse[1]), 0.1) {
            for distance in steps(around(coarse[0]), 0.1) {
                let e = error([distance, pitch, fov]);
                if e < best.0 {
                    best = (e, [distance, pitch, fov]);
                }
            }
        }
    }
    best
}

/// What a case pictures: the game (with the area's haks), the area, its
/// haks, where the player is put.
struct Source {
    game: GameData,
    are: Gff,
    git: Gff,
    haks: Vec<String>,
    pc: glam::Vec2,
}

/// The area of the module named by `MG_AREA_MODULE` (with `MG_AREA` and
/// `MG_AREA_PC`), else the stock field; with the haks `MG_AREA_HAKS`
/// names either way (from the folders of `MOONGLOW_HAKS`).
fn source(root: &Path, dir: &Path, raised: bool) -> Source {
    std::fs::create_dir_all(dir.join("user/hak")).unwrap();
    let install = GameInstall::new(root, Some(dir.join("user")), "en");
    let haks: Vec<String> = std::env::var("MG_AREA_HAKS")
        .map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    for name in &haks {
        let file = format!("{name}.hak");
        let from = mg_testkit::builder_hak_dirs()
            .into_iter()
            .map(|d| d.join(&file))
            .find(|p| p.is_file())
            .unwrap_or_else(|| panic!("{file} is in no folder of MOONGLOW_HAKS"));
        let to = dir.join("user/hak").join(&file);
        if !to.exists() {
            mg_testkit::link_or_copy(&from, &to).unwrap();
        }
    }
    let game = {
        let mut g = GameData::open(&install).unwrap();
        g.resman.add_haks(&install, &haks).unwrap();
        g
    };
    let Some(module) = std::env::var_os("MG_AREA_MODULE") else {
        let (mut are, mut git) = field(&game, "ttr01", 8, 8);
        for (label, v) in [
            ("SunAmbientColor", KZ_AMBIENT),
            ("MoonAmbientColor", KZ_AMBIENT),
            ("SunDiffuseColor", KZ_DIFFUSE),
            ("MoonDiffuseColor", KZ_DIFFUSE),
        ] {
            are.root.set(label, Value::Dword(v));
        }
        for (label, v) in [
            ("SunShadows", 0u8),
            ("MoonShadows", 0),
            ("IsNight", 0),
            ("DayNightCycle", 0),
            ("SkyBox", 1),
        ] {
            are.root.set(label, Value::Byte(v));
        }
        are.root.set("FogClipDist", Value::Float(300.0));
        for t in are.root.list_mut("Tile_List").unwrap() {
            for label in ["Tile_MainLight1", "Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2"]
            {
                t.set(label, Value::Byte(0));
            }
            t.set("Tile_Height", Value::Int(i32::from(raised)));
        }
        git.root.set("Creature List", Value::List(Vec::new()));
        return Source { game, are, git, haks, pc: glam::Vec2::new(40.0, 20.0) };
    };
    let from = mg_module::Module::open(Path::new(&module)).unwrap();
    let area = ResRef::from_str(&std::env::var("MG_AREA").expect("MG_AREA")).unwrap();
    let read = |t| from.gff(&ResKey::new(area, t)).unwrap().unwrap();
    let (are, mut git) = (read(ResType::ARE), read(ResType::GIT));
    git.root.set("Creature List", Value::List(Vec::new()));
    let pc = env_pc().unwrap_or_else(|| area_middle(&are));
    Source { game, are, git, haks, pc }
}

/// The sky under a red fog, the client beside Moonglow (the module's
/// description): on the stock field every region's mean within
/// [`TOLERANCE`] of the client's in each channel, with both Shaders
/// switches, and the raised field's client picture the field's (each
/// `raised_` case's beside the case it raises, run before it). A module's area (`MG_AREA_MODULE`) is
/// printed, not held.
///
/// Seen 2026-11-28 (89.8193.37): the client's camera is the script's
/// distance and pitch as they are with a field of view of 45 degrees
/// (`CLIENT_FOV`); the raised field's client picture is the field's to
/// the pixel (0.006 of 255), sky and all, where Moonglow's sky stood at 0
/// and its fade's band showed 5 m too low (the sky region 2.4 to 4.9 off a
/// channel). With the sky on the ground where the camera looks
/// (`View::ground`) every region is within 1 of the client's.
#[test]
#[ignore]
fn sky_under_fog_matches_the_client() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let picked = std::env::var("MG_SKY_CASES").ok();
    let mut failures = Vec::new();
    // The field's client pictures at amount 0, by the camera's distance.
    let mut unraised: Vec<(f32, Rgba)> = Vec::new();
    let module = std::env::var_os("MG_AREA_MODULE").is_some();
    for (case, amount, distance, raised) in CASES {
        if picked.as_ref().is_some_and(|p| !p.split(',').any(|c| c.trim() == case)) {
            continue;
        }
        // (A module's area stands where it stands: no raised case.)
        if module && raised {
            continue;
        }
        let dir = scratch_dir(&format!("client_sky_fog_{case}"));
        let Source { game, mut are, git, haks, pc } = source(&root, &dir, raised);
        for (label, v) in [("SunFogColor", RED), ("MoonFogColor", RED)] {
            are.root.set(label, Value::Dword(v));
        }
        for label in ["SunFogAmount", "MoonFogAmount"] {
            are.root.set(label, Value::Byte(amount));
        }
        std::fs::write(dir.join("user/settings.tml"), batch5::with_skybox(SETTINGS)).unwrap();
        save_area_module_camera(
            &game,
            &dir,
            &mut are,
            &git,
            pc,
            &haks,
            FACING,
            Some((distance, PITCH)),
        );
        let Some(client) = client_screenshot(&dir, "MgScene") else {
            panic!("{case}: the client did not reach the scene (see {})", dir.display());
        };
        save_png(&client, &dir.join("client.png"));
        let tileset = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).ok();
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
        let stood = player_stood(&dir, &game, &model, pc);
        let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
        // The sky on the ground where the camera looks (the player's feet);
        // `MG_SKY_GROUND0=1`: at 0, as before 2026-11-28.
        let ground = if std::env::var_os("MG_SKY_GROUND0").is_some() { 0.0 } else { stood.z };
        let view =
            mg_area::View { fog: true, camera: distance, ground, ..mg_area::View::of(&model) };
        let scene = area_scene.scene(&model, &view);
        // The client's camera: the script's distance and pitch as they
        // are, a field of view of 45 degrees (fitted on the stock field to
        // a ground error of 0.2 to 0.3 of 255). `MG_SKY_FIT=d0,d1,p0,p1,f0,f1`
        // fits it again over those ranges.
        let ranges: Vec<f32> = std::env::var("MG_SKY_FIT")
            .map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect())
            .unwrap_or_default();
        let [d, p, fov] = match ranges[..] {
            [d0, d1, p0, p1, f0, f1] => {
                let (err, best) = fit_on_the_ground(
                    &gpu,
                    &game,
                    &scene,
                    &client,
                    stood,
                    (d0, d1),
                    (p0, p1),
                    (f0, f1),
                );
                eprintln!("{case}: fitted {best:?} (ground error {err:.2})");
                best
            }
            _ => [distance, PITCH, CLIENT_FOV],
        };
        eprintln!(
            "{case}: the player at {stood:.2?}; Moonglow's camera at {d} m, pitch {p}, fov {fov}"
        );
        // `MG_SKY_FOCUS`: another height of the point the camera turns about.
        let focus = std::env::var("MG_SKY_FOCUS").ok().and_then(|v| v.parse().ok());
        let camera = camera_facing(stood, FACING, fov, focus.unwrap_or(FIT_FOCUS), d, p);
        let size = (client.width, client.height);
        let (off, on) = off_and_on(&gpu, &game, &scene, &camera, size, Some(&client), &dir, "mg");
        if let Some((_, earlier)) = unraised.iter().find(|(d, _)| *d == distance)
            && raised
        {
            // The client's picture of the raised field is the field's.
            let moved = picture_difference(earlier, &client);
            eprintln!("{case}: the client's picture {moved:.2} from the field's on the ground");
            if moved > 0.5 {
                failures.push(format!("{case}: the client's picture moved {moved:.2}"));
            }
        }
        if !raised && amount == 0 {
            unraised.push((distance, client.clone()));
        }
        for (region, r) in REGIONS_E10 {
            for (switch, ours) in [("off", &off), ("on", &on)] {
                let (t, d) = tint(&client, ours, r);
                if !module && d.iter().any(|v| v.abs() > TOLERANCE) {
                    failures.push(format!("{case}: {region} ({switch}) differs by {d:.2?}"));
                }
                eprintln!(
                    "{case}: {region:4} ({switch}): client {:5.1?} moonglow {:5.1?} tint {t:5.2} \
                     ({d:5.2?})",
                    mean(&client, r),
                    mean(ours, r)
                );
            }
        }
        for top in (0..160).step_by(8) {
            eprintln!(
                "{case}: row {top:3}: client {:5.1?} off {:5.1?} on {:5.1?}",
                row_mean(&client, top),
                row_mean(&off, top),
                row_mean(&on, top)
            );
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
