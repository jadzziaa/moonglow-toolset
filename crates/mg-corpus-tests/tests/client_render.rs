//! L5 image check: the game client draws reference scenes and Moonglow's
//! renderer draws the same scenes; they must look alike.
//!
//! Each scene is a 4×4 interior area (tic01) with an armoire in front of the
//! player, the player invisible and the camera fixed by script, and no fog,
//! shadows or post effects that Moonglow does not draw (bloom, contrast,
//! sharpen, SSAO, vibrance):
//!
//! - `sun`: lit by the area's sun alone (tile lights off);
//! - `tile lights`: the sun black, every tile's main light 1 white
//!   (lightcolor.2da row 2): the point-light falloff and colours.
//!
//! The client runs sandboxed (`tools/nwclient/run-client.sh`: no Steam, no
//! network, no sound, a scratch user directory) on the off-screen display
//! (`tools/aurora/headless.sh start`). In the two reference scenes,
//! `SetCameraFacing(90, 12, 45)` runs before the entry camera takes
//! effect. The client shows its entry view. `MG_FIT=1` also searches for
//! a fit to the picture, independently of the measured view.
//!
//! Compared: mean colours of floor, wall and armoire regions away from the
//! game's GUI, Moonglow drawing with the Shaders switch off (its own
//! shader) and on (the game's).
//!
//! `light_uniforms_match_the_client` reads the client's lighting uniforms
//! back instead: a debug copy of the game's own `inc_standard.shd` (patched
//! at run time, in the scratch user directory's `override`) paints them into
//! the image, and they are compared with what Moonglow uploads.
//!
//! Needs the game, a GPU and the off-screen display; run by hand:
//! `DISPLAY=$D cargo test -p mg-corpus-tests --test client_render -- --ignored --nocapture`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Quat, Vec3};
use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Value};
use mg_image::Rgba;
use mg_mdl::Model;
use mg_module::ModuleLocation;
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_render::{AreaLight, Camera, Gpu, GpuModel, Instance, Renderer, Scene};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_schema::{StructExt, ifo};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

mod common;
use common::{SETTINGS, client_capture, client_screenshot, compile, save_png};

#[path = "client_render/animated_objects.rs"]
mod animated_objects;
#[path = "client_render/armourer.rs"]
mod armourer;
#[path = "client_render/batch10.rs"]
mod batch10;
#[path = "client_render/batch2.rs"]
mod batch2;
#[path = "client_render/batch3.rs"]
mod batch3;
#[path = "client_render/batch4.rs"]
mod batch4;
#[path = "client_render/batch5.rs"]
mod batch5;
#[path = "client_render/batch6.rs"]
mod batch6;
#[path = "client_render/batch7.rs"]
mod batch7;
#[path = "client_render/batch8d.rs"]
mod batch8d;
#[path = "client_render/batch9.rs"]
mod batch9;
#[path = "client_render/camera_refs.rs"]
mod camera_refs;
#[path = "client_render/chrome_reflection.rs"]
mod chrome_reflection;
#[path = "client_render/copies.rs"]
mod copies;
#[path = "client_render/custom_body.rs"]
mod custom_body;
#[path = "client_render/custom_creature.rs"]
mod custom_creature;
#[path = "client_render/dangly.rs"]
mod dangly;
#[path = "client_render/ee_visuals.rs"]
mod ee_visuals;
#[path = "client_render/filter_run.rs"]
mod filter_run;
#[path = "client_render/heads.rs"]
mod heads;
#[path = "client_render/heed.rs"]
mod heed;
#[path = "client_render/held_items.rs"]
mod held_items;
#[path = "client_render/icons.rs"]
mod icons;
#[path = "client_render/item6.rs"]
mod item6;
#[path = "client_render/item6a.rs"]
mod item6a;
#[path = "client_render/item6d.rs"]
mod item6d;
#[path = "client_render/item6q.rs"]
mod item6q;
#[path = "client_render/joined.rs"]
mod joined;
#[path = "client_render/local_z.rs"]
mod local_z;
#[path = "client_render/night_fog.rs"]
mod night_fog;
#[path = "client_render/nui.rs"]
mod nui;
#[path = "client_render/part_emitters.rs"]
mod part_emitters;
#[path = "client_render/part_textures.rs"]
mod part_textures;
#[path = "client_render/programs.rs"]
mod programs;
#[path = "client_render/readings.rs"]
mod readings;
#[path = "client_render/script_uniforms.rs"]
mod script_uniforms;
#[path = "client_render/see_through.rs"]
mod see_through;
#[path = "client_render/see_through_fresh.rs"]
mod see_through_fresh;
#[path = "client_render/see_through_mtr.rs"]
mod see_through_mtr;
#[path = "client_render/shadows.rs"]
mod shadows;
#[path = "client_render/shift_height.rs"]
mod shift_height;
#[path = "client_render/sky_fog.rs"]
mod sky_fog;
#[path = "client_render/slant_run.rs"]
mod slant_run;
#[path = "client_render/soft.rs"]
mod soft;
#[path = "client_render/soft_particles.rs"]
mod soft_particles;
#[path = "client_render/torch_arm.rs"]
mod torch_arm;
#[path = "client_render/transition_outlines.rs"]
mod transition_outlines;
#[path = "client_render/upright.rs"]
mod upright;
#[path = "client_render/uv_sets.rs"]
mod uv_sets;

/// The scripted camera: facing (degrees anticlockwise from east).
const FACING: f32 = 90.0;
/// The armoire, metres north of the player.
const AHEAD: f32 = 3.0;
/// Retain the original fit as a control for the field-of-view comparisons
/// and the optional camera search. The reference pictures use the measured
/// constants in [`Camera`].
const FITTED_48_FOV: f32 = 48.0;
const FITTED_48_ENTRY: (f32, f32) = (19.0, 50.0);
const FIT_FOV: f32 = FITTED_48_FOV;
const FIT_FOCUS: f32 = Camera::GAME_FOCUS;
const FIT_DISTANCE: f32 = FITTED_48_ENTRY.0;
const FIT_PITCH: f32 = FITTED_48_ENTRY.1;

const ENTER: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }
void main()
{
    object pc = GetEnteringObject();
    if (!GetIsPC(pc)) return;
    // The player is not in the area yet: use the start location.
    location start = GetStartingLocation();
    vector p = GetPositionFromLocation(start);
    CreateObject(OBJECT_TYPE_PLACEABLE, "plc_armoire", Location(GetAreaFromLocation(start), Vector(p.x, p.y + 3.0, p.z), 270.0));
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(VFX_DUR_CUTSCENE_INVISIBILITY), pc);
    AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));
    LockCameraDirection(pc, TRUE);
    LockCameraPitch(pc, TRUE);
    LockCameraDistance(pc, TRUE);
    DelayCommand(4.0, Log("MG_READY"));
}
"#;

/// [`ENTER`] with the camera `SetCameraFacing(90, distance, pitch)` given a
/// second after the player enters. The client takes a delayed command.
/// An immediate command leaves the entry view in place (see
/// [findings](../../../docs/findings.md), "The client's camera, read").
fn enter_with_camera(distance: &str, pitch: &str) -> String {
    let at_once =
        "AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));";
    assert!(ENTER.contains(at_once));
    ENTER.replace(
        at_once,
        &format!(
            "DelayCommand(1.0, AssignCommand(pc, SetCameraFacing(90.0, {distance}, {pitch}, \
             CAMERA_TRANSITION_TYPE_SNAP)));"
        ),
    )
}

/// Regions compared (fractions of the image, top-left origin), clear of the
/// game's GUI, with the largest mean difference allowed per channel.
/// The far floor borders a dark wall, so even a small change in which
/// edge pixels it includes can shift its mean.
const REGIONS: [(&str, [f32; 4], f32); 6] = [
    ("centre floor", [0.40, 0.47, 0.60, 0.56], 3.0),
    ("left floor", [0.18, 0.45, 0.35, 0.60], 3.0),
    ("right floor", [0.65, 0.45, 0.82, 0.60], 3.0),
    ("far floor", [0.35, 0.28, 0.65, 0.34], 6.0),
    ("armoire", [0.48, 0.39, 0.52, 0.44], 3.0),
    ("left wall", [0.05, 0.30, 0.12, 0.40], 3.0),
];

/// A scene's lighting.
#[derive(Clone, Copy)]
struct Lighting {
    ambient: u32,
    diffuse: u32,
    /// lightcolor.2da row for every tile's main light 1 (0: off).
    main_light: u8,
    /// Only this tile's main light (index in Tile_List), if given.
    only_tile: Option<usize>,
}

/// The mean colour of a rectangle (fractions of the image, top-left origin).
fn mean(img: &Rgba, r: [f32; 4]) -> [f32; 3] {
    let (w, h) = (img.width as f32, img.height as f32);
    let mut sum = [0f64; 3];
    let mut n = 0f64;
    for y in (r[1] * h) as u32..(r[3] * h) as u32 {
        for x in (r[0] * w) as u32..(r[2] * w) as u32 {
            let i = (y as usize * img.width as usize + x as usize) * 4;
            for (c, s) in sum.iter_mut().enumerate() {
                *s += f64::from(img.data[i + c]);
            }
            n += 1.0;
        }
    }
    sum.map(|s| (s / n.max(1.0)) as f32)
}

/// The module: one area, lit as asked, the entry script.
fn build_module(game: &GameData, dir: &Path, light: Lighting) -> (mg_module::Module, Gff) {
    build_module_on(game, dir, light, "tic01", 0)
}

/// [`build_module`] on another tileset, with a skybox (skyboxes.2da row).
fn build_module_on(
    game: &GameData,
    dir: &Path,
    light: Lighting,
    tileset: &str,
    sky_box: u8,
) -> (mg_module::Module, Gff) {
    let mut rng = fastrand::Rng::with_seed(11);
    let mut m = new_module(game, "MgScene", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Scene".into(),
        tileset: ResRef::from_str(tileset).unwrap(),
        width: 4,
        height: 4,
    };
    let area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    let are_key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&are_key).unwrap().unwrap();
    for (label, v) in [
        ("SunAmbientColor", light.ambient),
        ("MoonAmbientColor", light.ambient),
        ("SunDiffuseColor", light.diffuse),
        ("MoonDiffuseColor", light.diffuse),
    ] {
        are.root.set(label, Value::Dword(v));
    }
    for (label, v) in [
        ("SunFogAmount", 0u8),
        ("MoonFogAmount", 0),
        ("SunShadows", 0),
        ("MoonShadows", 0),
        ("IsNight", 0),
        ("DayNightCycle", 0),
        ("SkyBox", sky_box),
    ] {
        are.root.set(label, Value::Byte(v));
    }
    for (i, t) in are.root.list_mut("Tile_List").unwrap().iter_mut().enumerate() {
        let on = light.only_tile.is_none_or(|only| only == i);
        t.set("Tile_MainLight1", Value::Byte(if on { light.main_light } else { 0 }));
        for label in ["Tile_MainLight2", "Tile_SrcLight1", "Tile_SrcLight2"] {
            t.set(label, Value::Byte(0));
        }
    }
    m.set_gff(are_key, &are).unwrap();
    let enter = compile(dir, "mg_enter", ENTER);
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), enter);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_CLIENT_ENTR, ResRef::from_str("mg_enter").unwrap());
    m.set_info(&info).unwrap();
    (m, are)
}

/// The armoire the entry script creates has no instance in the GIT.
fn entry_armoire(gpu: &Gpu, game: &GameData, pc: Vec3) -> Instance {
    let mdl = game.resman.get_named("plc_a01", ResType::MDL).unwrap();
    let armoire = Arc::new(GpuModel::new(gpu, Arc::new(Model::read(&mdl).unwrap())));
    Instance::new(
        armoire,
        Mat4::from_rotation_translation(
            // The game turns a model by its facing − 90°: the model's +Y
            // points along the facing (matched against the client).
            Quat::from_rotation_z((270f32 - 90.0).to_radians()),
            pc + Vec3::new(0.0, AHEAD, 0.0),
        ),
    )
}

/// The same scene for Moonglow: the tiles (with their lights), the
/// armoire, the camera.
fn moonglow_scene(gpu: &Gpu, game: &GameData, are: &Gff, light: Lighting) -> (Scene, Camera) {
    let rm = &game.resman;
    let load = |name: &str| {
        rm.get_named(name, ResType::MDL).ok().and_then(|d| Model::read(&d).ok()).map(Arc::new)
    };
    let set = mg_set::Tileset::parse(
        &rm.get_named("tic01", ResType::SET).unwrap(),
        game.language.codepage(),
    )
    .unwrap();
    let colors = game.table("lightcolor").unwrap();
    let color = |row: u8| -> Option<Vec3> {
        let c = |col| colors.get(row as usize, col).and_then(|v| v.parse::<f32>().ok());
        Some(Vec3::new(c("RED")?, c("GREEN")?, c("BLUE")?))
    };
    let width = are.root.int("Width").unwrap_or(4) as usize;
    let mut instances = Vec::new();
    let mut lights = Vec::new();
    let mut cache: HashMap<String, Option<Arc<GpuModel>>> = HashMap::new();
    for (i, t) in are.root.list("Tile_List").unwrap().iter().enumerate() {
        let id = t.int("Tile_ID").unwrap_or(0) as usize;
        let Some(tile) = set.tiles.get(id) else { continue };
        let name = tile.model.to_ascii_lowercase();
        let model = cache
            .entry(name.clone())
            .or_insert_with(|| load(&name).map(|m| Arc::new(GpuModel::new(gpu, m))))
            .clone();
        let Some(model) = model else { continue };
        let (x, y) = ((i % width) as f32 * 10.0 + 5.0, (i / width) as f32 * 10.0 + 5.0);
        let z = t.int("Tile_Height").unwrap_or(0) as f32 * set.general.transition;
        let turns = t.int("Tile_Orientation").unwrap_or(0) as f32;
        let transform = Mat4::from_rotation_translation(
            Quat::from_rotation_z(turns * std::f32::consts::FRAC_PI_2),
            Vec3::new(x, y, z),
        );
        let on = light.only_tile.is_none_or(|only| only == i);
        let (ml1, ml2) = (if on { light.main_light } else { 0 }, 0u8);
        lights.extend(mg_render::anim::lights(
            &model.model,
            None,
            0.0,
            &model.rest,
            transform,
            &|slot| color(if slot == 0 { ml1 } else { ml2 }),
        ));
        instances.push(Instance::new(model, transform));
    }
    let pc = Vec3::new(20.0, 20.0, 0.0);
    instances.push(entry_armoire(gpu, game, pc));
    let scene = Scene {
        instances,
        lights,
        area: AreaLight::from_are(
            light.ambient,
            light.diffuse,
            Vec3::new(4000.0, 4500.0, 7000.0).normalize(),
        ),
        ..Default::default()
    };
    (scene, entry_camera(pc))
}

fn fitted_camera(pc: Vec3, fov: f32, focus: f32, distance: f32, pitch: f32) -> Camera {
    camera_facing(pc, FACING, fov, focus, distance, pitch)
}

fn camera_numbers<const N: usize>(fields: &str) -> Option<[f32; N]> {
    let value = std::env::var("MG_CAMERA").ok()?;
    let bad = || panic!("MG_CAMERA is {fields}, got {value:?}");
    let numbers: [f32; N] = value
        .split(',')
        .map(|s| s.trim().parse().unwrap_or_else(|_| bad()))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap_or_else(|_| panic!("MG_CAMERA is {fields}, got {value:?}"));
    assert!(numbers.iter().all(|v| v.is_finite()), "non-finite MG_CAMERA");
    eprintln!("MG_CAMERA ({fields}) = {value}");
    Some(numbers)
}

fn camera_override() -> Option<[f32; 3]> {
    camera_numbers("facing,distance,pitch")
}

/// An explicit camera for examining a picture at a different position.
/// `MG_CAMERA` is distance, pitch, focus height and field of view.
fn entry_or_override(pc: Vec3) -> Camera {
    view_or_override(pc, ENTRY_COMMAND)
}

fn view_or_override(pc: Vec3, view: (f32, f32, f32)) -> Camera {
    let Some([distance, pitch, focus, fov]) = camera_numbers("distance,pitch,focus,fov") else {
        return scripted_camera(pc, view);
    };
    camera_facing(pc, view.0, fov, focus, distance, pitch)
}

/// The game's camera at a given facing (degrees counterclockwise from east).
fn camera_facing(pc: Vec3, facing: f32, fov: f32, focus: f32, distance: f32, pitch: f32) -> Camera {
    Camera::game(pc, facing, distance, pitch, focus, fov)
}

/// The test character's camera at the requested distance. The sky test
/// also draws from 150 m, well beyond the reach of a script command.
fn client_view(pc: Vec3, facing: f32, (distance, pitch): (f32, f32)) -> Camera {
    Camera::game(pc, facing, distance, pitch, Camera::GAME_FOCUS, Camera::GAME_FOV)
}

fn entry_camera(pc: Vec3) -> Camera {
    client_view(pc, FACING, Camera::GAME_ENTRY)
}

/// How far a picture of Moonglow's is from the client's: the mean
/// difference per channel (of 255) over the picture away from the game's
/// GUI (its middle, from a tenth in at each side to seven tenths down).
fn picture_difference(client: &Rgba, ours: &Rgba) -> f64 {
    let (mut sum, mut n) = (0f64, 0f64);
    let (w, h) = (client.width as usize, client.height as usize);
    for y in h / 10..h * 7 / 10 {
        for x in w / 10..w * 9 / 10 {
            let i = (y * w + x) * 4;
            sum += (0..3)
                .map(|c| f64::from(client.data[i + c].abs_diff(ours.data[i + c])))
                .sum::<f64>()
                / 3.0;
            n += 1.0;
        }
    }
    sum / n.max(1.0)
}

/// The mean colour and the mean saturation (HSV, 0 to 1) of a rectangle
/// (fractions of the image, top-left origin).
fn mean_and_saturation(img: &Rgba, r: [f32; 4]) -> ([f32; 3], f32) {
    let (w, h) = (img.width as f32, img.height as f32);
    let (mut sum, mut sat, mut n) = ([0f64; 3], 0f64, 0f64);
    for y in (r[1] * h) as u32..(r[3] * h) as u32 {
        for x in (r[0] * w) as u32..(r[2] * w) as u32 {
            let i = (y as usize * img.width as usize + x as usize) * 4;
            let p = &img.data[i..i + 3];
            for (c, s) in sum.iter_mut().enumerate() {
                *s += f64::from(p[c]);
            }
            let (max, min) =
                (p.iter().max().copied().unwrap_or(0), p.iter().min().copied().unwrap_or(0));
            if max > 0 {
                sat += f64::from(max - min) / f64::from(max);
            }
            n += 1.0;
        }
    }
    let n = n.max(1.0);
    (sum.map(|s| (s / n) as f32), (sat / n) as f32)
}

/// The pictures' mean colours and saturations, over the picture clear of
/// the game's GUI and over each of a 3×3 grid of it, printed one line a
/// region: the client's beside each of Moonglow's.
fn region_report(what: &str, pictures: &[(&str, &Rgba)]) {
    let mut regions = vec![("whole".to_string(), [0.1, 0.1, 0.9, 0.7])];
    for row in 0..3 {
        for column in 0..3 {
            let (x, y) = (0.1 + column as f32 * 0.8 / 3.0, 0.1 + row as f32 * 0.6 / 3.0);
            regions.push((format!("r{row}{column}"), [x, y, x + 0.8 / 3.0, y + 0.2]));
        }
    }
    for (region, rect) in regions {
        let mut line = format!("{what} {region:5}");
        for (name, img) in pictures {
            let (m, s) = mean_and_saturation(img, rect);
            line += &format!(" | {name} ({:5.1}, {:5.1}, {:5.1}) S {s:.3}", m[0], m[1], m[2]);
        }
        eprintln!("{line}");
    }
}

/// Moonglow's pictures of a scene with the Shaders switch off (its own
/// shader: `{name}.png`) and on (the game's: `{name}_on.png`), and how far
/// each is from the client's ([`picture_difference`]), printed; the two
/// pictures returned (off, on).
#[allow(clippy::too_many_arguments)]
fn off_and_on(
    gpu: &Gpu,
    game: &GameData,
    scene: &Scene,
    camera: &Camera,
    (w, h): (u32, u32),
    client: Option<&Rgba>,
    dir: &Path,
    name: &str,
) -> (Rgba, Rgba) {
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let off = r.render_image(gpu, &game.resman, scene, camera, w, h);
    r.game_shaders = true;
    let on = r.render_image(gpu, &game.resman, scene, camera, w, h);
    eprintln!(
        "{name}: Shaders on drew {} of {} meshes with the game's programs",
        r.drawn.game, r.drawn.meshes
    );
    save_png(&off, &dir.join(format!("{name}.png")));
    save_png(&on, &dir.join(format!("{name}_on.png")));
    if let Some(c) = client {
        eprintln!(
            "{}/{name}: from the client's picture, Shaders off {:.2}, on {:.2} of 255 \
             (failures {:?})",
            dir.display(),
            picture_difference(c, &off),
            picture_difference(c, &on),
            r.game_shader_failures()
        );
        if std::env::var_os("MG_REGIONS").is_some() {
            region_report(name, &[("client", c), ("off", &off), ("on", &on)]);
        }
    }
    (off, on)
}

/// The immediate command shared by the entry script and the comparison.
const ENTRY_COMMAND: (f32, f32, f32) = (FACING, 12.0, 45.0);

/// [`readings::enter`] gives the reference command immediately, when the
/// client keeps its entry camera. It delays all other views until the
/// client can take the position from the script, up to 25 m away. In
/// the torch scene, the client's 19 markers landed on the same pixels
/// at 25 and 30 m. At 24 m they moved by an average of six pixels.
fn scripted_camera(pc: Vec3, view: (f32, f32, f32)) -> Camera {
    scripted_camera_with_limit(pc, view, 25.0)
}

fn scripted_camera_with_limit(pc: Vec3, view: (f32, f32, f32), limit: f32) -> Camera {
    let (facing, distance, pitch) = view;
    if view == ENTRY_COMMAND {
        entry_camera(pc)
    } else {
        client_view(pc, facing, (distance.min(limit), pitch))
    }
}

#[test]
fn the_reference_view_follows_the_script_s_timing_and_distance_limit() {
    let pc = Vec3::new(13.0, 15.0, 2.0);
    assert_eq!(
        scripted_camera_with_limit(pc, (FACING, 40.0, 70.0), 200.0).eye,
        Camera::game(pc, FACING, 40.0, 70.0, 1.25, 45.0).eye
    );
    assert_eq!(
        client_view(pc, FACING, (150.0, 60.0)).eye,
        Camera::game(pc, FACING, 150.0, 60.0, 1.25, 45.0).eye
    );
    for (view, distance, pitch, delayed) in [
        ((90.0, 12.0, 45.0), 20.0, 50.0, false),
        ((75.0, 12.0, 45.0), 12.0, 45.0, true),
        ((90.0, 24.0, 45.0), 24.0, 45.0, true),
        ((90.0, 30.0, 45.0), 25.0, 45.0, true),
    ] {
        let entry = readings::enter("", view);
        assert_eq!(entry.matches("AssignCommand(pc, SetCameraFacing(").count(), 1);
        assert_eq!(entry.contains("DelayCommand(1.0, AssignCommand(pc, SetCameraFacing("), delayed);
        let camera = scripted_camera(pc, view);
        let expected = Camera::game(pc, view.0, distance, pitch, 1.25, 45.0);
        assert_eq!(camera.eye, expected.eye);
        assert_eq!(camera.target, expected.target);
        assert_eq!(camera.fov_y, expected.fov_y);
        assert_eq!(batch4::close_camera(pc, view).eye, expected.eye);
    }
    let slow = readings::enter_after("", (90.0, 4.0, 78.0), 20.0, 25.0);
    assert!(slow.contains("DelayCommand(20.0, AssignCommand(pc, SetCameraFacing(90.0, 4.0, 78.0,"));
    assert!(slow.contains(r#"DelayCommand(25.0, Log("MG_READY"))"#));
}

/// When cargo starts the test directly, only the parent knows it holds
/// the display. The launcher would otherwise wait on its own parent.
#[test]
fn the_client_launcher_inherits_the_display_and_quiet_locks() {
    let command = common::client_script();
    let held = command
        .get_envs()
        .find(|(name, _)| *name == "MOONGLOW_LOCKS_HELD")
        .and_then(|(_, value)| value)
        .expect("locks passed to run-client.sh")
        .to_string_lossy();
    for name in ["quiet", "display"] {
        assert!(held.split(',').any(|lock| lock == name), "missing {name} in {held}");
    }
}

#[test]
fn two_camera_views_keep_their_own_pictures_and_logs_on_replay() {
    let dir = scratch_dir("client_render_two_views");
    let saved = dir.join("saved");
    let out = dir.join("replayed");
    let log = "user/logs/nwclientLog1.txt";
    std::fs::create_dir_all(saved.join("user/logs")).unwrap();
    let replay = |name| common::replay_still(&saved, &out, name);
    std::fs::write(saved.join(log), "stopped before entry").unwrap();
    assert!(replay("client").is_none());
    std::fs::write(saved.join(log), "entry MG_READY").unwrap();
    assert!(std::panic::catch_unwind(|| replay("client")).is_err());
    for (name, red) in [("client_near", 11), ("client", 20)] {
        let rgba = Rgba { width: 1, height: 1, data: vec![red, 0, 0, 255] };
        save_png(&rgba, &saved.join(format!("{name}.png")));
    }
    assert!(std::panic::catch_unwind(|| replay("client_near")).is_err());
    std::fs::write(saved.join("client_near.log"), "close MG_READY").unwrap();
    assert_eq!(replay("client_near").unwrap().data[0], 11);
    assert_eq!(std::fs::read_to_string(out.join(log)).unwrap(), "close MG_READY");
    assert_eq!(replay("client").unwrap().data[0], 20);
    assert_eq!(std::fs::read_to_string(out.join(log)).unwrap(), "entry MG_READY");
    for file in ["client.png", "client_near.png", "client_near.log", log] {
        assert_eq!(
            std::fs::read(saved.join(file)).unwrap(),
            std::fs::read(out.join(file)).unwrap()
        );
    }
    // A second launch for a timed sequence leaves the game's own log
    // beside the frames. Replaying the still must use its original log.
    std::fs::write(out.join("client.frames"), "0\n").unwrap();
    std::fs::write(out.join(log), "frames MG_READY").unwrap();
    let again = dir.join("again");
    assert_eq!(common::replay_still(&out, &again, "client").unwrap().data[0], 20);
    assert_eq!(std::fs::read_to_string(again.join(log)).unwrap(), "entry MG_READY");
    std::fs::remove_file(out.join("client.log")).unwrap();
    assert!(std::panic::catch_unwind(|| common::replay_still(&out, &again, "client")).is_err());
    // Older sequences kept the numbered pictures without the times.
    std::fs::remove_file(out.join("client.frames")).unwrap();
    std::fs::copy(out.join("client.png"), out.join("client_0.png")).unwrap();
    assert!(std::panic::catch_unwind(|| common::replay_still(&out, &again, "client")).is_err());
}

#[test]
fn a_failed_retry_cannot_replay_the_previous_attempt() {
    let dir = scratch_dir("client_render_retry");
    let log = dir.join("user/logs/nwclientLog1.txt");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    for name in ["client", "client_near"] {
        let rgba = Rgba { width: 1, height: 1, data: vec![10, 0, 0, 255] };
        save_png(&rgba, &dir.join(format!("{name}.png")));
        std::fs::write(dir.join(format!("{name}.log")), "was MG_READY").unwrap();
    }
    std::fs::write(&log, "was MG_READY").unwrap();
    std::fs::write(dir.join("client.frames"), "0\n").unwrap();
    common::begin_capture(&dir, None);
    assert!(!log.exists() && !dir.join("client.frames").exists());
    assert!(dir.join("client.png").exists() && dir.join("client.log").exists());
    std::fs::write(&log, "sequence MG_READY").unwrap();
    common::begin_capture(&dir, Some("client"));
    assert!(!log.exists());
    assert!(!dir.join("client.png").exists() && !dir.join("client.log").exists());
    std::fs::write(&log, "ended before the entry script").unwrap();
    let out = dir.join("out");
    assert!(common::replay_still(&dir, &out, "client").is_none());
    assert_eq!(common::replay_still(&dir, &out, "client_near").unwrap().data[0], 10);
}

#[test]
fn a_recording_keeps_the_actual_frame_times_and_the_log() {
    let dir = scratch_dir("client_render_frame_times");
    let saved = dir.join("earlier");
    let out = dir.join("replayed");
    let log = "user/logs/nwclientLog1.txt";
    std::fs::create_dir_all(saved.join("user/logs")).unwrap();
    std::fs::write(saved.join(log), "MG_READY").unwrap();
    for i in 0..2 {
        let rgba = Rgba { width: 1, height: 1, data: vec![31, i, 0, 255] };
        save_png(&rgba, &saved.join(format!("client_{i}.png")));
    }
    let times = saved.join("client.frames");
    for bad in ["", "0", "1\n2", "0\n0", "0\nNaN", "0\ninf", "0\n1\n2"] {
        std::fs::write(&times, bad).unwrap();
        assert!(std::panic::catch_unwind(|| common::replay_frames(&saved, &out, 2)).is_err());
    }
    let t = 0.703_428_977_f64;
    std::fs::write(&times, format!("0\n{t}\n")).unwrap();
    let shots = common::replay_frames(&saved, &out, 2);
    assert_eq!(shots[0].0, 0.0);
    assert_eq!(shots[1].0.to_bits(), t.to_bits());
    assert_eq!(shots[0].1.data[1], 0);
    assert_eq!(shots[1].1.data[1], 1);
    assert_eq!(std::fs::read_to_string(out.join(log)).unwrap(), "MG_READY");
    assert_eq!(std::fs::read(out.join("client.frames")).unwrap(), std::fs::read(times).unwrap());
}

/// How far the client's camera of [`save_area_module_facing`] stands from
/// the player, as the client keeps it (what its fog's start follows:
/// `mg_area::View::camera`): its own as the player enters (20 m) looking
/// north, the script's 12 m else.
fn scripted_camera_distance(facing: f32) -> f32 {
    if facing == FACING { mg_area::GAME_CAMERA } else { 12.0 }
}

/// Exploration (`MG_FIT=1`): the distance, pitch and focus of the camera
/// over `pc` looking along `facing` that match the client's picture best
/// (gray levels, outside the GUI), printed.
fn fit_turned_camera(
    gpu: &Gpu,
    game: &GameData,
    scene: &Scene,
    client: &Rgba,
    pc: Vec3,
    facing: f32,
) {
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let grey = |img: &Rgba| -> Vec<f32> {
        img.data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0)
            .collect()
    };
    let cg = grey(client);
    let (w, h) = (client.width as usize, client.height as usize);
    let mut best = (f32::MAX, [0.0; 3]);
    for pitch in (36..=64).step_by(2) {
        for focus in [0.75f32, 1.0, 1.25, 1.5] {
            for distance in (16..=40).map(|d| d as f32 / 2.0) {
                let cam = camera_facing(pc, facing, FIT_FOV, focus, distance, pitch as f32);
                let img =
                    r.render_image(gpu, &game.resman, scene, &cam, client.width, client.height);
                let g = grey(&img);
                let (mut err, mut n) = (0.0, 0.0);
                for y in (h / 10..h * 7 / 10).step_by(4) {
                    for x in (w / 10..w * 8 / 10).step_by(4) {
                        err += (g[y * w + x] - cg[y * w + x]).abs();
                        n += 1.0;
                    }
                }
                if err / n < best.0 {
                    best = (err / n, [distance, pitch as f32, focus]);
                }
            }
        }
    }
    eprintln!("best fit: error {:.1}: distance, pitch, focus {:?}", best.0, best.1);
}

/// Exploration (`MG_FIT=1`): the camera that matches the client's image best
/// (grey levels, outside the GUI).
fn fit_camera(r: &mut Renderer, gpu: &Gpu, game: &GameData, scene: &Scene, client: &Rgba) {
    let grey = |img: &Rgba| -> Vec<f32> {
        img.data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0)
            .collect()
    };
    let cg = grey(client);
    let (w, h) = (client.width as usize, client.height as usize);
    let pc = Vec3::new(20.0, 20.0, 0.0);
    let mut best = (f32::MAX, [0.0; 4]);
    for pitch in (40..=56).step_by(2) {
        for fov in (36..=64).step_by(4) {
            for focus in [0.75f32, 1.0, 1.25, 1.5] {
                for distance in 12..=26 {
                    let p = [fov as f32, focus, distance as f32, pitch as f32];
                    let cam = fitted_camera(pc, p[0], p[1], p[2], p[3]);
                    let img =
                        r.render_image(gpu, &game.resman, scene, &cam, client.width, client.height);
                    let g = grey(&img);
                    let (mut err, mut n) = (0.0, 0.0);
                    for y in (h / 10..h * 7 / 10).step_by(4) {
                        for x in (w / 10..w * 8 / 10).step_by(4) {
                            err += (g[y * w + x] - cg[y * w + x]).abs();
                            n += 1.0;
                        }
                    }
                    if err / n < best.0 {
                        best = (err / n, p);
                    }
                }
            }
        }
    }
    eprintln!("best fit: error {:.1}: fov, focus, distance, pitch {:?}", best.0, best.1);
}

#[test]
#[ignore]
fn reference_scenes_match_the_client() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let scenes = [
        ("sun", Lighting { ambient: 0x404040, diffuse: 0xB0B0B0, main_light: 0, only_tile: None }),
        ("tile lights", Lighting { ambient: 0, diffuse: 0, main_light: 2, only_tile: None }),
    ];
    let mut failures = Vec::new();
    for (name, light) in scenes {
        let dir = scratch_dir(&format!("client_render_{}", name.replace(' ', "_")));
        let (mut m, are) = build_module(&game, &dir, light);
        std::fs::create_dir_all(dir.join("user")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let Some(client) = client_screenshot(&dir, "MgScene") else {
            panic!("{name}: the client did not reach the scene (see {})", dir.display());
        };
        let (scene, camera) = moonglow_scene(&gpu, &game, &are, light);
        if std::env::var_os("MG_FIT").is_some() {
            fit_camera(&mut r, &gpu, &game, &scene, &client);
        }
        // Moonglow's own shader (the Shaders switch off) and the game's
        // (on), each against the client.
        for on in [false, true] {
            r.game_shaders = on;
            let ours =
                r.render_image(&gpu, &game.resman, &scene, &camera, client.width, client.height);
            assert_eq!(r.game_shader_failures(), &[], "{name}");
            let switch = if on { "on" } else { "off" };
            save_png(&ours, &dir.join(format!("moonglow_{switch}.png")));
            let mut worst = 0f32;
            for (region, rect, tolerance) in REGIONS {
                let (a, b) = (mean(&client, rect), mean(&ours, rect));
                let diff: Vec<f32> = (0..3).map(|c| b[c] - a[c]).collect();
                worst = diff.iter().fold(worst, |w, d| w.max(d.abs()));
                eprintln!(
                    "{name} ({switch}): {region:12} client {a:5.1?} moonglow {b:5.1?} diff {diff:5.1?}"
                );
                if diff.iter().any(|d| d.abs() > tolerance) {
                    failures.push(format!("{name} ({switch}): {region} differs by {diff:?}"));
                }
            }
            // The flat patches above can match even when a wall is several
            // pixels out of place. The whole view must distinguish the
            // measured camera from the earlier fit.
            let error = picture_difference(&client, &ours);
            let old = fitted_camera(
                Vec3::new(20.0, 20.0, 0.0),
                FITTED_48_FOV,
                Camera::GAME_FOCUS,
                FITTED_48_ENTRY.0,
                FITTED_48_ENTRY.1,
            );
            let control =
                r.render_image(&gpu, &game.resman, &scene, &old, client.width, client.height);
            let wrong = picture_difference(&client, &control);
            eprintln!(
                "{name} ({switch}): regions within {worst:.1} of 255; the picture {error:.2} \
                 of 255 on average (earlier fit {wrong:.2})"
            );
            if error >= wrong {
                failures.push(format!(
                    "{name} ({switch}): camera error {error:.2}, earlier fit {wrong:.2}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Fragment code added to the game's own `inc_standard.shd` (patched at test
/// time, in the scratch user directory's `override`): lit fragments in a
/// band of 32×32 blocks (rows 6–9 from the bottom of the screen) show one
/// uniform each, as `floor(x·255)/255` in red and the remainder in green.
const DEBUG_FUNCTIONS: &str = r#"
#if SHADER_TYPE == 2 && LIGHTING == 1 && GAMMA_CORRECTION == 1 && (FRAGMENT_LIGHTING == 1 || FRAGMENT_NORMAL == 1)
float MgValue(int k)
{
    if (k == 0) return 0.5;
    if (k == 1) return float(numLights) / 64.0;
    if (k == 2) return lightMaxIntensityInv / 4.0;
    if (k == 3) return lightFalloffFactor / 4096.0;
    if (k >= 4 && k < 7) return lightAreaAmbient[k - 4] / 4.0;
    if (k >= 7 && k < 10) return lightAreaDiffuse[k - 7] / 4.0;
#if FOG == 1
    if (k == 10) return fogParams.x;
    if (k == 11) return fogParams.y / 1024.0;
    if (k == 12) return fogParams.z / 1024.0;
    if (k == 13) return fogParams.w;
    if (k >= 14 && k < 17) return fogColor[k - 14];
#endif
    // The time uniforms' bytes, and the module's clock.
    if (k >= 17 && k < 21) return (float((worldtimerTimeOfDay >> (8 * (k - 17))) & 255) + 0.5) / 256.0;
    if (k >= 21 && k < 25) return (float((sceneCurrentFrame >> (8 * (k - 21))) & 255) + 0.5) / 256.0;
    if (k == 25) return (float(moduleHour) + 0.5) / 256.0;
    if (k == 26) return (float(moduleMinutesPerHour) + 0.5) / 256.0;
    if (k == 27) return (float(moduleDawnHour) + 0.5) / 256.0;
    if (k == 28) return (float(moduleDuskHour) + 0.5) / 256.0;
    if (k == 29) return (float(moduleDay) + 0.5) / 256.0;
    if (k == 30) return (float(moduleMonth) + 0.5) / 256.0;
    // How many of the draw's lights have no green (which of several were
    // kept).
    if (k == 31)
    {
        int n = 0;
        for (int i = 0; i < numLights; i++) if (lightColor[i].g < 0.001) n++;
        return float(n) / 64.0;
    }
    if (k >= 32 && k < 32 + 8 * 8)
    {
        int i = (k - 32) / 8;
        int j = k - 32 - i * 8;
        if (i >= numLights) return 0.0;
        vec4 c = lightColor[i];
        if (j < 3) return c[j] / 8.0;
        if (j == 3) return sqrt(abs(c.a)) / 256.0;
        if (j == 4) return c.a < 0.0 ? 1.0 : 0.0;
        return 0.0;
    }
    // The direction towards the sun or moon (view space), from −1 to 1.
    if (k >= 96 && k < 99) return lightAreaDiffuseDirection[k - 96] * 0.5 + 0.5;
    return 0.0;
}
void MgDebug(inout vec4 c)
{
    int row = int(gl_FragCoord.y / 32.0) - 6;
    if (row < 0 || row >= 4) return;
    float x = clamp(MgValue(row * 32 + int(gl_FragCoord.x / 32.0)), 0.0, 0.99999);
    float hi = floor(x * 255.0);
    c = vec4(hi / 255.0, fract(x * 255.0), 0.0, 1.0);
}
#endif
"#;

/// The game's `inc_standard.shd` with [`DEBUG_FUNCTIONS`] applied after
/// everything else.
fn debug_shader(game: &GameData) -> String {
    let src = game.resman.get_named("inc_standard", ResType::SHD).expect("inc_standard.shd");
    let mut src = String::from_utf8_lossy(&src).replace("\r\n", "\n");
    // The fragment shader's ApplyStandardShader is the last one.
    let at = src.rfind("void ApplyStandardShader()").expect("ApplyStandardShader");
    src.insert_str(at, &format!("{DEBUG_FUNCTIONS}\n"));
    let end = "\tApplyDebugModeOutput(FragmentColor);\n}";
    let at = src.rfind(end).expect("ApplyDebugModeOutput");
    src.insert_str(
        at + end.len() - 1,
        "#if SHADER_TYPE == 2 && LIGHTING == 1 && GAMMA_CORRECTION == 1 && \
         (FRAGMENT_LIGHTING == 1 || FRAGMENT_NORMAL == 1)\n\tMgDebug(FragmentColor);\n#endif\n",
    );
    src
}

/// Uniform `k` shown by [`DEBUG_FUNCTIONS`], unscaled by `scale`.
fn debug_value(img: &Rgba, k: usize, scale: f32) -> f32 {
    let (row, col) = (k / 32, k % 32);
    let y = img.height as usize - 1 - ((row + 6) * 32 + 16);
    let i = (y * img.width as usize + col * 32 + 16) * 4;
    (img.data[i] as f32 / 255.0 + img.data[i + 1] as f32 / 65025.0) * scale
}

/// An int the debug shader shows in four blocks from `k`, a byte each.
fn debug_int(img: &Rgba, k: usize) -> i64 {
    let byte = |j: usize| (debug_value(img, k + j, 256.0) - 0.5).round() as i64;
    let v = byte(0) | byte(1) << 8 | byte(2) << 16 | byte(3) << 24;
    // (Two's complement.)
    if v >= 1 << 31 { v - (1 << 32) } else { v }
}

/// A byte the debug shader shows in block `k`.
fn debug_byte(img: &Rgba, k: usize) -> i64 {
    (debug_value(img, k, 256.0) - 0.5).round() as i64
}

/// The entry script with the module's clock written to the log at the
/// start and every five seconds after.
const TIME_ENTER: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }
void Tick()
{
    Log("MG_TIME " + IntToString(GetTimeHour()) + ":" + IntToString(GetTimeMinute()) + ":"
        + IntToString(GetTimeSecond()) + "." + IntToString(GetTimeMillisecond()));
    DelayCommand(5.0, Tick());
}
void main()
{
    object pc = GetEnteringObject();
    if (!GetIsPC(pc)) return;
    location start = GetStartingLocation();
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(VFX_DUR_CUTSCENE_INVISIBILITY), pc);
    AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));
    LockCameraDirection(pc, TRUE);
    LockCameraPitch(pc, TRUE);
    LockCameraDistance(pc, TRUE);
    Tick();
    DelayCommand(4.0, Log("MG_READY"));
}
"#;

/// The time uniforms' units (`docs/research/notes_shaders.md` §B.4):
/// `worldtimerTimeOfDay` and `sceneCurrentFrame` read back through the
/// debug shader in eight screenshots 2 seconds apart (each screenshot's
/// time measured), beside the module's clock, which the entry script logs,
/// in modules starting at other hours and days and with other minutes an
/// hour. Seen on 2026-10-21 (89.8193.37-17): the timer counts real
/// milliseconds (999-1000 a second, at 2 and at 10 minutes an hour), the
/// frame counter the client's frames (54-55 a second here, about 370 some
/// 7 seconds after entering the area). The timer's value follows neither
/// the module's hour nor its day nor its dawn: it is a count taken within
/// the module's day (24 of its hours in real milliseconds), which the
/// first shot is held to. On 2026-10-29 until after 12:09 (local time)
/// the count was about 17,697,400 as the player entered the area, in 16
/// runs (seven seconds in: 424,400 at 1, 2, 3, 4 and 6 minutes an hour,
/// 3,304,400 at 5 and 10, 6,184,400 at 8, the count itself from 15 up;
/// the same at 2 and 10 as on 2026-10-21), and by 13:11 two hours more
/// (24,897,600): what moves it was not found. Eight shots, so that three
/// distinct frames are left where the window shows a frame again (with
/// five it failed now and then).
/// `MG_TIME_CASES` gives other cases (`hour:minutes:day:dawn`, comma
/// separated). Needs the game, a GPU and the off-screen display;
/// run by hand (`--ignored`).
#[test]
#[ignore]
fn time_uniforms_in_the_client() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let shader = debug_shader(&game);
    // (Modules starting at other hours and days, with another number of
    // minutes an hour: what the timer depends on.) (start hour, minutes an
    // hour, start day)
    let mut cases = vec![
        (13u8, 2u8, 1u8, 6u8),
        (6, 2, 1, 6),
        (13, 10, 1, 6),
        (13, 2, 15, 6),
        (13, 2, 1, 8),
        (13, 8, 1, 6),
        (13, 30, 1, 6),
    ];
    if let Ok(v) = std::env::var("MG_TIME_CASES") {
        cases = v
            .split(',')
            .map(|c| {
                let n: Vec<u8> = c.split(':').map(|x| x.parse().unwrap()).collect();
                (n[0], n[1], n[2], n[3])
            })
            .collect();
    }
    for (hour, minutes, day, dawn) in cases {
        let dir = scratch_dir(&format!("client_time_{hour}_{minutes}_{day}"));
        let light =
            Lighting { ambient: 0x404040, diffuse: 0x808080, main_light: 0, only_tile: None };
        let (mut m, _) = build_module(&game, &dir, light);
        m.set(
            ResKey::parse("mg_enter", ResType::NCS).unwrap(),
            compile(&dir, "mg_enter", TIME_ENTER),
        );
        let mut info = m.info().unwrap();
        info.root.write(&ifo::MOD_START_HOUR, hour);
        info.root.write(&ifo::MOD_MIN_PER_HOUR, minutes);
        info.root.write(&ifo::MOD_START_DAY, day);
        info.root.write(&ifo::MOD_DAWN_HOUR, dawn);
        info.root.write(&ifo::MOD_DUSK_HOUR, dawn.max(12) + 6);
        m.set_info(&info).unwrap();
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        std::fs::write(dir.join("user/override/inc_standard.shd"), &shader).unwrap();
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let shots = common::client_screenshots(&dir, "MgScene", 8, Duration::from_secs(2))
            .unwrap_or_else(|| {
                panic!("the client did not reach the scene (see {})", dir.display())
            });
        let log =
            std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
        for line in log.lines().filter(|l| l.contains("MG_TIME")) {
            eprintln!("{hour}h {minutes}min/h day {day}: {line}");
        }
        let mut rows: Vec<(f64, i64, i64)> = Vec::new();
        for (i, (at, img)) in shots.iter().enumerate() {
            save_png(img, &dir.join(format!("shot_{i}.png")));
            let (timer, frame) = (debug_int(img, 17), debug_int(img, 21));
            eprintln!(
                "{hour}h {minutes}min/h day {day}, shot {i} at {at:6.3} s: worldtimerTimeOfDay {timer}, \
                 sceneCurrentFrame {frame}, moduleHour {}, moduleMinutesPerHour {}, dawn {}, \
                 dusk {}, day {}, month {}",
                debug_byte(img, 25),
                debug_byte(img, 26),
                debug_byte(img, 27),
                debug_byte(img, 28),
                debug_byte(img, 29),
                debug_byte(img, 30),
            );
            // (A screenshot of a window the client hadn't drawn anew since
            // the last is the last one again: left out.)
            if rows.last().is_none_or(|r| r.2 != frame) {
                rows.push((*at, timer, frame));
            }
        }
        let (first, last) = (rows[0], rows[rows.len() - 1]);
        let dt = last.0 - first.0;
        let (timer_rate, frame_rate) =
            ((last.1 - first.1) as f64 / dt, (last.2 - first.2) as f64 / dt);
        eprintln!(
            "{hour}h {minutes}min/h day {day}: over {dt:.3} s worldtimerTimeOfDay {timer_rate:.1} a second, \
             sceneCurrentFrame {frame_rate:.1} a second ({} shots)",
            rows.len()
        );
        assert!(rows.len() >= 3 && dt > 5.0, "{rows:?}");
        // Milliseconds of real time, whatever the module's minutes per hour.
        assert!((timer_rate - 1000.0).abs() < 50.0, "{timer_rate}");
        // A frame count (as fast as the client draws).
        assert!(frame_rate > 10.0, "{frame_rate}");
        // Within the module's day (24 of its hours, in real
        // milliseconds), whatever its origin.
        let day_length = 24 * 60_000 * i64::from(minutes);
        assert!((0..day_length).contains(&first.1), "{} past a day of {day_length}", first.1);
    }
}

/// L5: the client's light uniforms (read back through a debug shader) match
/// what Moonglow uploads: the area's sun colours, the attenuation constants,
/// and a tile light's colour and cutoff, from lightcolor.2da through the
/// tile model's main light nodes (whose radius the engine replaces) or a
/// source light (fx_flame01, coloured by its animation).
#[test]
#[ignore]
fn light_uniforms_match_the_client() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rm = &game.resman;
    let shader = debug_shader(&game);
    let load =
        |name: &str| rm.get_named(name, ResType::MDL).ok().and_then(|d| Model::read(&d).ok());
    let colors = game.table("lightcolor").unwrap();
    let color = |row: u8| -> Option<Vec3> {
        let c = |col| colors.get(row as usize, col).and_then(|v| v.parse::<f32>().ok());
        Some(Vec3::new(c("RED")?, c("GREEN")?, c("BLUE")?))
    };
    // Tile (2, 1) of the scene; its model has both main lights and source
    // lights.
    let tile = 6;
    let flame = Arc::new(load("fx_flame01").unwrap());
    // (name, sun ambient and diffuse, main light 1, main light 2, source
    // light 1)
    let cases = [
        ("sun", (0x203040, 0xB0A090), 0u8, 0u8, 0u8),
        ("white", (0, 0), 2, 0, 0),
        ("yellow", (0, 0), 7, 0, 0),
        ("dim white", (0, 0), 1, 0, 0),
        ("main light 2", (0, 0), 0, 2, 0),
        ("source light", (0, 0), 0, 0, 1),
        ("blue source light", (0, 0), 0, 0, 8),
    ];
    let mut failures = Vec::new();
    for (name, (ambient, diffuse), ml1, ml2, sl1) in cases {
        let dir = scratch_dir(&format!("client_uniforms_{}", name.replace(' ', "_")));
        let light = Lighting { ambient, diffuse, main_light: 0, only_tile: Some(tile) };
        let (mut m, mut are) = build_module(&game, &dir, light);
        let t = &mut are.root.list_mut("Tile_List").unwrap()[tile];
        t.set("Tile_MainLight1", Value::Byte(ml1));
        t.set("Tile_MainLight2", Value::Byte(ml2));
        t.set("Tile_SrcLight1", Value::Byte(sl1));
        let model_name = {
            let set = mg_set::Tileset::parse(
                &rm.get_named("tic01", ResType::SET).unwrap(),
                game.language.codepage(),
            )
            .unwrap();
            set.tiles[t.int("Tile_ID").unwrap() as usize].model.to_ascii_lowercase()
        };
        let area =
            m.info().unwrap().root.list("Mod_Area_list").unwrap()[0].resref("Area_Name").unwrap();
        m.set_gff(ResKey::new(area, ResType::ARE), &are).unwrap();
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        std::fs::write(dir.join("user/override/inc_standard.shd"), &shader).unwrap();
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let Some(client) = client_screenshot(&dir, "MgScene") else {
            panic!("{name}: the client did not reach the scene (see {})", dir.display());
        };
        // Moonglow's lights for the same settings.
        let sun = AreaLight::from_are(ambient, diffuse, Vec3::Z);
        let ours = if ml1 == 0 && ml2 == 0 && sl1 == 0 {
            Vec::new()
        } else if sl1 == 0 {
            let model = load(&model_name).unwrap();
            let pose = mg_render::rest_pose(&model);
            mg_render::anim::lights(&model, None, 0.0, &pose, Mat4::IDENTITY, &|slot| {
                color(if slot == 0 { ml1 } else { ml2 })
            })
        } else {
            let anim = flame.animations.iter().find(|a| a.name == sl1.to_string()).unwrap();
            let pose = mg_render::anim::pose(&flame, anim, 0.0);
            mg_render::anim::lights(&flame, Some(anim), 0.0, &pose, Mat4::IDENTITY, &|_| None)
        };
        let (max_inv, falloff) = mg_render::attenuation_params();
        let mut checks = vec![
            ("light count", debug_value(&client, 1, 64.0), ours.len() as f32, 0.01),
            ("1 / max intensity", debug_value(&client, 2, 4.0), max_inv, 0.002),
            ("falloff factor", debug_value(&client, 3, 4096.0), falloff, 0.2),
        ];
        for (c, what) in ["ambient red", "ambient green", "ambient blue"].into_iter().enumerate() {
            checks.push((what, debug_value(&client, 4 + c, 4.0), sun.ambient[c], 0.002));
        }
        for (c, what) in ["diffuse red", "diffuse green", "diffuse blue"].into_iter().enumerate() {
            checks.push((what, debug_value(&client, 7 + c, 4.0), sun.diffuse[c], 0.002));
        }
        if let Some(l) = ours.first() {
            checks.extend([
                ("red", debug_value(&client, 32, 8.0), l.color.x, 0.002),
                ("green", debug_value(&client, 33, 8.0), l.color.y, 0.002),
                ("blue", debug_value(&client, 34, 8.0), l.color.z, 0.002),
                ("cutoff", debug_value(&client, 35, 256.0), l.cutoff, 0.02),
                ("ambient only", debug_value(&client, 36, 1.0), l.ambient_only as u8 as f32, 0.01),
            ]);
        }
        for (what, client, moonglow, tolerance) in checks {
            eprintln!("{name}: {what:18} client {client:9.4} moonglow {moonglow:9.4}");
            if (client - moonglow).abs() > tolerance {
                failures.push(format!("{name}: {what}: client {client}, moonglow {moonglow}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The light a placeable's appearance carries (placeables.2da's
/// `LightColor`), as the client hands it to its shader in a dark area, is
/// the light Moonglow makes of that color with a radius of 10: one light,
/// the color linearised, ending 20 m out (further for a color brighter
/// than 1), whether the placeable is static or not and at any height:
/// for the game's invisible "Light, White" static and not, raised and on
/// the ground, a colored one and a Shaft of Light. `MG_LIGHT_ROWS` gives
/// other rows (comma-separated).
#[test]
#[ignore]
fn placeable_light_uniforms() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let shader = debug_shader(&game);
    let colors = game.table("lightcolor").unwrap();
    let table = game.table("placeables").unwrap();
    // (row, static, height)
    let mut cases: Vec<(usize, bool, f32)> = vec![
        (15112, true, 1.5),
        (15112, false, 1.5),
        (15112, true, 0.0),
        (15111, true, 1.5),
        (166, true, 0.0),
    ];
    if let Ok(rows) = std::env::var("MG_LIGHT_ROWS") {
        cases = rows.split(',').map(|r| (r.trim().parse().unwrap(), true, 1.5)).collect();
    }
    for (row, is_static, height) in cases {
        let dir = scratch_dir(&format!("client_plc_light_{row}_{}_{height}", u8::from(is_static)));
        let light = Lighting { ambient: 0, diffuse: 0, main_light: 0, only_tile: None };
        let (mut m, _are) = build_module(&game, &dir, light);
        let enter: String =
            ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
        m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
        let git_key = *m.keys_of(ResType::GIT).next().unwrap();
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let mut bp = mg_module::blueprints::placeable(ResRef::EMPTY, "Light", 0);
        bp.root.set("Appearance", Value::Dword(row as u32));
        bp.root.set("Static", Value::Byte(u8::from(is_static)));
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        // (Just north of the player, over the floor the camera looks at.)
        let at = Placement { position: [20.0, 21.0, height], rotation: 0.0 };
        let placed = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        git.root.set("Placeable List", Value::List(vec![placed]));
        m.set_gff(git_key, &git).unwrap();
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        std::fs::write(dir.join("user/override/inc_standard.shd"), &shader).unwrap();
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let Some(client) = client_screenshot(&dir, "MgScene") else {
            eprintln!("row {row}: the client did not reach the scene");
            continue;
        };
        let label = table.get(row, "Label").unwrap_or("?");
        let c = table.get_int(row, "LightColor").unwrap_or(0) as usize;
        let of = |col: &str| colors.get_float(c, col).unwrap_or(0.0);
        eprintln!(
            "row {row} {label} static {is_static} height {height}: lightcolor row {c} \
             ({:.2}, {:.2}, {:.2}); client: lights {:.0}, color ({:.3}, {:.3}, {:.3}), \
             cutoff {:.2}, ambient only {:.0}; second light color ({:.3}, {:.3}, {:.3}) \
             cutoff {:.2}",
            of("RED"),
            of("GREEN"),
            of("BLUE"),
            debug_value(&client, 1, 64.0),
            debug_value(&client, 32, 8.0),
            debug_value(&client, 33, 8.0),
            debug_value(&client, 34, 8.0),
            debug_value(&client, 35, 256.0),
            debug_value(&client, 36, 1.0),
            debug_value(&client, 40, 8.0),
            debug_value(&client, 41, 8.0),
            debug_value(&client, 42, 8.0),
            debug_value(&client, 43, 256.0),
        );
        // As Moonglow makes a light of that color with a radius of 10.
        let ours = mg_render::PointLight::new(
            Vec3::ZERO,
            Vec3::new(of("RED"), of("GREEN"), of("BLUE")),
            10.0,
            false,
            4,
        );
        let what = format!("row {row} static {is_static} height {height}");
        assert!((debug_value(&client, 1, 64.0) - 1.0).abs() < 0.01, "{what}: one light");
        assert!((debug_value(&client, 35, 256.0) - ours.cutoff).abs() < 0.05, "{what}: cutoff");
        for (k, channel) in ours.color.to_array().into_iter().enumerate() {
            let theirs = debug_value(&client, 32 + k, 8.0);
            assert!((theirs - channel).abs() < 0.005, "{what}: color {k}: {theirs} {channel}");
        }
    }
}

/// L5: the client's fog uniforms (read back through the debug shader) are
/// Moonglow's fog. At the entry camera distance (20 m), fog starts at
/// 30 m minus the fog amount, capped at the fog clip distance minus 1 m.
/// See `night_fog::fog_start_follows_the_camera` for other distances.
/// The end stays at the fog clip distance, with or without a
/// skybox, by day (the sun's fog) and at night (the moon's), outdoors and
/// in. `MG_FOG_CASES=amount:clip[:flags],...` measures others, the flags
/// `n` for night and `i` for an interior (as `12:22:ni`, the Shard of
/// The Domains of Dread).
#[test]
#[ignore]
fn fog_uniforms_match_the_client() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let shader = debug_shader(&game);
    // (amount, clip, skybox, night, interior)
    let cases: Vec<(u8, f32, u8, bool, bool)> = std::env::var("MG_FOG_CASES")
        .ok()
        .map(|v| {
            v.split(',')
                .map(|c| {
                    let mut parts = c.split(':');
                    let a = parts.next().unwrap().parse().unwrap();
                    let d = parts.next().unwrap().parse().unwrap();
                    let flags = parts.next().unwrap_or("");
                    (a, d, 0, flags.contains('n'), flags.contains('i'))
                })
                .collect()
        })
        .unwrap_or_else(|| {
            vec![
                (0, 45.0, 0, false, false),
                (10, 45.0, 0, false, false),
                (50, 100.0, 1, false, false),
                (0, 25.0, 0, false, false),
                (12, 22.0, 0, true, true),
                (12, 22.0, 0, false, false),
            ]
        });
    let mut failures = Vec::new();
    for (amount, clip, sky, night, interior) in cases {
        let what = format!(
            "fog {amount} clip {clip} sky {sky}{}{}",
            if night { " night" } else { "" },
            if interior { " interior" } else { "" }
        );
        let dir = scratch_dir(&format!(
            "client_fog_{amount}_{clip}{}{}",
            if night { "_n" } else { "" },
            if interior { "_i" } else { "" }
        ));
        let light =
            Lighting { ambient: 0x404040, diffuse: 0xB0B0B0, main_light: 0, only_tile: None };
        let (mut m, mut are) = build_module(&game, &dir, light);
        // (The other one's fog another amount and colour, to tell which
        // the client takes.)
        let (this, other) = if night { ("Moon", "Sun") } else { ("Sun", "Moon") };
        are.root.set(&format!("{this}FogAmount"), Value::Byte(amount));
        are.root.set(&format!("{this}FogColor"), Value::Dword(0x806040));
        are.root.set(&format!("{other}FogAmount"), Value::Byte(amount.wrapping_add(7)));
        are.root.set(&format!("{other}FogColor"), Value::Dword(0x204080));
        are.root.set("IsNight", Value::Byte(u8::from(night)));
        are.root.set("FogClipDist", Value::Float(clip));
        are.root.set("SkyBox", Value::Byte(sky));
        if interior {
            let flags = are.root.integer("Flags").unwrap_or(0) | 1;
            are.root.set("Flags", Value::Dword(u32::try_from(flags).unwrap_or(1)));
        }
        let area =
            m.info().unwrap().root.list("Mod_Area_list").unwrap()[0].resref("Area_Name").unwrap();
        m.set_gff(ResKey::new(area, ResType::ARE), &are).unwrap();
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        std::fs::write(dir.join("user/override/inc_standard.shd"), &shader).unwrap();
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let Some(client) = client_screenshot(&dir, "MgScene") else {
            panic!("{what}: the client did not reach the scene (see {})", dir.display());
        };
        // The start from 1 / (end - start): the read-back clamps below 0.
        let end = debug_value(&client, 12, 1024.0);
        let start = end - 1.0 / debug_value(&client, 13, 1.0);
        let color = [14, 15, 16].map(|k| debug_value(&client, k, 1.0));
        let lighting = mg_area::Lighting::read(&are.root, None);
        let ours = mg_area::fog(&lighting, night);
        eprintln!(
            "{what}: client {start:.2}..{end:.2} colour {color:.3?}, \
             moonglow {:.2}..{:.2} colour {:.3}",
            ours.start, ours.end, ours.color
        );
        let close = |a: f32, b: f32, tolerance: f32| (a - b).abs() <= tolerance;
        if debug_value(&client, 10, 1.0) < 0.5 {
            failures.push(format!("{what}: the client has fog off"));
        }
        if !close(start, ours.start, 0.3) || !close(end, ours.end, 0.1) {
            failures.push(format!(
                "{what}: client {start}..{end}, moonglow {}..{}",
                ours.start, ours.end
            ));
        }
        if (0..3).any(|c| !close(color[c], ours.color[c], 0.003)) {
            failures.push(format!("{what}: colour {color:?} vs {}", ours.color));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A rural field (ttr01) with its grass and the Grass_Clear skybox, as the
/// client and Moonglow draw it, side by side for a look (written to the
/// scratch directory: `client.png`, `moonglow.png`); no comparison.
#[test]
#[ignore]
fn grass_and_sky_look() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let light = Lighting { ambient: 0x404040, diffuse: 0xB0B0B0, main_light: 0, only_tile: None };
    let dir = scratch_dir("client_render_grass");
    let (mut m, are) = build_module_on(&game, &dir, light, "ttr01", 1);
    std::fs::create_dir_all(dir.join("user")).unwrap();
    let settings = SETTINGS
        .replace("[graphics.grass]\n\t\tmode = 0", "[graphics.grass]\n\t\tmode = 2")
        .replace(
            "[graphics.skyboxes]\n\t\tenabled = false",
            "[graphics.skyboxes]\n\t\tenabled = true",
        );
    assert!(settings.contains("mode = 2") && settings.contains("enabled = true"));
    std::fs::write(dir.join("user/settings.tml"), settings).unwrap();
    // MG_CLOSE=1: the camera low and close, to see the client's grass
    // (given a second after entry: the fifth client batch).
    let close = std::env::var_os("MG_CLOSE").is_some();
    if close {
        let enter = enter_with_camera("3.0", "80.0");
        let ncs = compile(&dir, "mg_enter", &enter);
        m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), ncs);
    }
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let git = m.gff(&git_key).unwrap().unwrap();
    let tileset = mg_area::tileset(&game, ResRef::from_str("ttr01").unwrap()).ok();
    let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let pc = Vec3::new(20.0, 20.0, 0.0);
    let camera = client_view(pc, FACING, if close { (3.0, 80.0) } else { Camera::GAME_ENTRY });
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    let sight = mg_area::Sight::of(&camera, w as f32 / h as f32);
    let view = mg_area::View { fog: false, grass: Some(sight), ..mg_area::View::of(&model) };
    let mut scene = area_scene.scene(&model, &view);
    assert!(scene.instances.iter().any(|i| i.grass), "the rural field has no grass");
    scene.instances.push(entry_armoire(&gpu, &game, pc));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// The sky under the game's farthest camera (`SetCameraFacing`'s distance
/// 25, its most) and under Moonglow's far beyond it, for a look (M3 T15's
/// review): a rural field (ttr01, 4 by 4) with the Grass_Clear skybox and
/// a magenta fog color (the horizon fade is drawn in it), the player at
/// the field's west edge, the client's camera looking north straight down
/// (`top`: pitch 1, the field's west edge at the picture's left) and 30°
/// down from the horizon (`low`: pitch 60, the land past the field's west
/// and north edges and the fade over it). Use the distance and pitch
/// from the script and compare the sky beside the field ([`sky_difference`]).
/// Then draw it from 150 m at the same pitch (`far`, and `far_wide`
/// 2559 by 800), where
/// no game camera goes. Pictures in `target/test-output/client_render_sky/`,
/// Moonglow's named by `MG_SKY_LABEL` (default `now`); `MG_SKY_TOP` or
/// `MG_SKY_LOW` ("distance,pitch") override Moonglow's camera.
/// `MG_NO_CLIENT=1` draws Moonglow's alone.
#[test]
#[ignore]
fn sky_under_the_game_s_farthest_camera_look() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let light = Lighting { ambient: 0x404040, diffuse: 0xB0B0B0, main_light: 0, only_tile: None };
    let label = std::env::var("MG_SKY_LABEL").unwrap_or_else(|_| "now".into());
    let skip_client = std::env::var_os("MG_NO_CLIENT").is_some();
    let entry = glam::Vec2::new(3.0, 20.0);
    let out = scratch_dir("client_render_sky");
    // Pitches in degrees from straight down, as sent to SetCameraFacing.
    for (case, pitch) in [("top", 1.0), ("low", 60.0)] {
        let dir = scratch_dir(&format!("client_render_sky_{case}"));
        let (mut m, mut are) = build_module_on(&game, &dir, light, "ttr01", 1);
        let are_key = *m.keys_of(ResType::ARE).next().unwrap();
        are.root.set("SunFogColor", Value::Dword(0x00C0_20C0));
        m.set_gff(are_key, &are).unwrap();
        // (Where the player stands, to the log: [`player_stood`].)
        let ready = "DelayCommand(4.0, Log(\"MG_READY\"));";
        let stood = "DelayCommand(3.5, Log(\"MG_PC \" + FloatToString(GetPosition(pc).x, 0, 3) \
                     + \" \" + FloatToString(GetPosition(pc).y, 0, 3) + \" \" \
                     + FloatToString(GetPosition(pc).z, 0, 3)));";
        let enter = enter_with_camera("25.0", &format!("{pitch:.1}"))
            .replace("CreateObject(", "if (FALSE) CreateObject(")
            .replace(ready, &format!("{stood}\n    {ready}"));
        assert!(enter.contains("MG_PC"));
        let ncs = compile(&dir, "mg_enter", &enter);
        m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), ncs);
        let mut info = m.info().unwrap();
        info.root.write(&ifo::MOD_ENTRY_X, entry.x);
        info.root.write(&ifo::MOD_ENTRY_Y, entry.y);
        m.set_info(&info).unwrap();
        std::fs::create_dir_all(dir.join("user")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), batch5::with_skybox(SETTINGS)).unwrap();
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let client = if skip_client { None } else { client_screenshot(&dir, "MgScene") };
        let git_key = *m.keys_of(ResType::GIT).next().unwrap();
        let git = m.gff(&git_key).unwrap().unwrap();
        let tileset = mg_area::tileset(&game, ResRef::from_str("ttr01").unwrap()).ok();
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
        let pc = player_stood(&dir, &game, &model, entry);
        let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
        let scene =
            area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
        let (w, h) = client.as_ref().map_or((1024, 768), |c| (c.width, c.height));
        let camera = |distance: f32, pitch: f32| client_view(pc, FACING, (distance, pitch));
        if let Some(c) = &client {
            save_png(c, &out.join(format!("{case}_client.png")));
        }
        let given = std::env::var(format!("MG_SKY_{}", case.to_uppercase())).ok().and_then(|v| {
            let (d, p) = v.split_once(',')?;
            Some((d.trim().parse().ok()?, p.trim().parse().ok()?))
        });
        let (distance, pitch) = given.unwrap_or((25.0, pitch));
        eprintln!("{case}: Moonglow's camera at distance {distance}, pitch {pitch}");
        let near = camera(distance, pitch);
        let (off, on) = off_and_on(&gpu, &game, &scene, &near, (w, h), client.as_ref(), &dir, "mg");
        save_png(&off, &out.join(format!("{case}_moonglow_{label}.png")));
        save_png(&on, &out.join(format!("{case}_moonglow_shaders_{label}.png")));
        if let Some(c) = &client {
            let (sky, n) = sky_difference(c, &off);
            let (sky_on, _) = sky_difference(c, &on);
            eprintln!(
                "{case}: the sky beside the field ({n} pixels) {sky:.2} from the client's of 255, \
                 the game's shaders {sky_on:.2}"
            );
        }
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        let far = camera(150.0, pitch);
        let far_img = r.render_image(&gpu, &game.resman, &scene, &far, w, h);
        save_png(&far_img, &out.join(format!("{case}_far_{label}.png")));
        let wide = r.render_image(&gpu, &game.resman, &scene, &far, 2559, 800);
        save_png(&wide, &out.join(format!("{case}_far_wide_{label}.png")));
    }
    eprintln!("pictures in {}", out.display());
}

/// Whether a pixel of the client's picture shows the ground (grass,
/// dirt, rock), not the sky's fade in [`sky_under_the_game_s_farthest_camera_look`]'s
/// magenta fog, nor black.
fn ground_pixel(p: &[u8]) -> bool {
    let (r, g, b) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2]));
    r + g + b > 30 && 2 * g > r.min(b)
}

/// The rows and columns of a picture compared, clear of the game's GUI.
fn clear_of_the_gui(w: usize, h: usize) -> impl Iterator<Item = (usize, usize)> {
    (h / 10..h * 7 / 10).flat_map(move |y| (w / 10..w * 9 / 10).map(move |x| (x, y)))
}

/// How far the sky in Moonglow's picture is from the client's: the mean
/// difference per channel (of 255) over what is not the ground in the
/// client's ([`ground_pixel`]), clear of its GUI; and how many pixels.
fn sky_difference(client: &Rgba, ours: &Rgba) -> (f64, usize) {
    let (w, h) = (client.width as usize, client.height as usize);
    let (mut sum, mut n) = (0f64, 0usize);
    for (x, y) in clear_of_the_gui(w, h) {
        let i = (y * w + x) * 4;
        if ground_pixel(&client.data[i..i + 3]) {
            continue;
        }
        sum +=
            (0..3).map(|c| f64::from(client.data[i + c].abs_diff(ours.data[i + c]))).sum::<f64>()
                / 3.0;
        n += 1;
    }
    (sum / n.max(1) as f64, n)
}

/// One grass override for [`grass_overrides_look`], as Moonglow writes it.
fn grass_override(
    material: u32,
    texture: &str,
    density: f32,
    height: f32,
    color: [f32; 3],
) -> mg_gff::Struct {
    let look = mg_area::grass::GrassLook {
        texture: texture.into(),
        density,
        height,
        ambient: color,
        diffuse: color,
    };
    mg_area::grass::GrassOverride { material, look }.item()
}

/// Grass overrides as the client and Moonglow draw them, on a rural field
/// (ttr01), side by side under the same camera.
/// `MG_GRASS` names the variants (comma-separated): `default`, `off` (the
/// tileset's grass disabled), `dense` and `sparse` (density 20 and 1 on
/// grass, material 3), `tall` (height 3), `red` (colors 1, 0, 0), `dirt`
/// (grass on dirt too, material 1). Each one's pictures:
/// `target/test-output/client_grass_<variant>/` `client.png` and
/// `moonglow.png`. `MG_DISTANCE` and `MG_PITCH` move both cameras.
#[test]
#[ignore]
fn grass_overrides_look() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let light = Lighting { ambient: 0x404040, diffuse: 0xB0B0B0, main_light: 0, only_tile: None };
    let variants = std::env::var("MG_GRASS").unwrap_or_else(|_| "default".into());
    let pitch = std::env::var("MG_PITCH").unwrap_or_else(|_| "45.0".into());
    let distance = std::env::var("MG_DISTANCE").unwrap_or_else(|_| "12.0".into());
    let skip_client = std::env::var_os("MG_NO_CLIENT").is_some();
    for variant in variants.split(',') {
        let dir = scratch_dir(&format!("client_grass_{variant}"));
        let (mut m, are) = build_module_on(&game, &dir, light, "ttr01", 0);
        let git_key = *m.keys_of(ResType::GIT).next().unwrap();
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let green = [0.5, 0.6, 0.3];
        let list = match variant {
            "dense" => vec![grass_override(3, "grass", 20.0, 1.2, green)],
            "sparse" => vec![grass_override(3, "grass", 1.0, 1.2, green)],
            "tall" => vec![grass_override(3, "grass", 5.0, 3.0, green)],
            "red" => vec![grass_override(3, "grass", 5.0, 1.2, [1.0, 0.0, 0.0])],
            "dirt" => vec![grass_override(1, "grass", 5.0, 1.2, [0.2, 0.2, 1.0])],
            _ => Vec::new(),
        };
        let Some(Value::Struct(props)) = git.root.get_mut("AreaProperties") else { panic!() };
        if variant == "off" {
            props.set("GrassDefDisabled", Value::Byte(1));
        }
        if !list.is_empty() {
            let mut ovr = mg_gff::Struct::new(101);
            ovr.set("GrassOvrList", Value::List(list));
            props.set("GrassOverrides", Value::Struct(ovr));
        }
        m.set_gff(git_key, &git).unwrap();
        std::fs::create_dir_all(dir.join("user")).unwrap();
        let settings =
            SETTINGS.replace("[graphics.grass]\n\t\tmode = 0", "[graphics.grass]\n\t\tmode = 2");
        std::fs::write(dir.join("user/settings.tml"), settings).unwrap();
        // (Another camera than the reference's is given a second after
        // entry, which the client takes: the fifth client batch.)
        let entry = (distance.as_str(), pitch.as_str()) == ("12.0", "45.0");
        let enter = if entry { ENTER.to_string() } else { enter_with_camera(&distance, &pitch) };
        let enter = enter.replace("CreateObject(", "if (FALSE) CreateObject(");
        let ncs = compile(&dir, "mg_enter", &enter);
        m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), ncs);
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let client = if skip_client { None } else { client_screenshot(&dir, "MgScene") };
        let tileset = mg_area::tileset(&game, ResRef::from_str("ttr01").unwrap()).ok();
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
        let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
        let position = if entry {
            Camera::GAME_ENTRY
        } else {
            (distance.parse().unwrap(), pitch.parse().unwrap())
        };
        let camera = client_view(Vec3::new(20.0, 20.0, 0.0), FACING, position);
        let (w, h) = client.as_ref().map_or((1024, 768), |c| (c.width, c.height));
        let sight = mg_area::Sight::of(&camera, w as f32 / h as f32);
        let view = mg_area::View { fog: false, grass: Some(sight), ..mg_area::View::of(&model) };
        let scene = area_scene.scene(&model, &view);
        off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
        eprintln!("{variant}: {} (client {})", dir.display(), client.is_some());
    }
}

/// An emitter for [`particles_look`]: at (x, y, z) of the probe model, its
/// particles 12 cm white squares rising 1 m/s for 3 s unless `extra` says
/// otherwise (later keywords win).
fn probe_emitter(name: &str, at: [f32; 3], extra: &str) -> String {
    format!(
        "node emitter {name}\n  parent plc_a01\n  position {} {} {}\n  orientation 0 0 0 0\n\
         update Fountain\n  render Normal\n  blend Normal\n  texture mgwhite\n  loop 1\n\
         xgrid 1\n  ygrid 1\n  spawntype 0\n  birthrate 40\n  lifeExp 3\n  velocity 1\n\
         randvel 0\n  spread 0\n  mass 0\n  particleRot 0\n  sizeStart 0.12\n  sizeEnd 0.12\n\
         xsize 0\n  ysize 0\n  alphaStart 1\n  alphaEnd 1\n  colorStart 1 1 1\n  colorEnd 1 1 1\n\
         {extra}\nendnode\n",
        at[0], at[1], at[2]
    )
}

/// A white 8×8 texture.
fn white_tga() -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 8, 0, 32, 8];
    t.extend([255u8; 8 * 8 * 4]);
    t
}

/// A white 64×64 texture whose alpha rises evenly from 0 at its left edge
/// to 1 at its right.
fn ramp_tga() -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 64, 0, 64, 0, 32, 8];
    for _ in 0..64 {
        for x in 0..64u32 {
            t.extend([255, 255, 255, (x * 255 / 63) as u8]);
        }
    }
    t
}

/// Exploration: particles in the client. The armoire's model (`plc_a01`,
/// overridden in the scratch user directory) holds probe emitters, under a
/// red sun and green ambient light; the client's view is written to
/// `target/test-output/client_particles_<set>/client.png`. `MG_PARTICLES`
/// picks the set: `stops` (default: colour, alpha and size stops, tinting),
/// `motion` (bounce, wind), `inherit` (weight on particles an emitter keeps)
/// and the others below.
#[test]
#[ignore]
fn particles_look() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let set = std::env::var("MG_PARTICLES").unwrap_or_else(|_| "stops".into());
    let light = match set.as_str() {
        "stops2" => {
            Lighting { ambient: 0x404040, diffuse: 0x808080, main_light: 0, only_tile: None }
        }
        "tilelights" => Lighting { ambient: 0, diffuse: 0, main_light: 2, only_tile: None },
        _ => Lighting { ambient: 0x004000, diffuse: 0x0000C0, main_light: 0, only_tile: None },
    };
    let dir = scratch_dir(&format!("client_particles_{set}"));
    let (mut m, _) = build_module(&game, &dir, light);
    let column = |i: usize| -2.4 + 0.6 * i as f32;
    let emitters: Vec<String> = match set.as_str() {
        "motion" => vec![
            // Thrown sideways from 1.5 m: a trajectory per emitter.
            probe_emitter(
                "bounce",
                [-2.0, 0.0, 1.5],
                "orientation 0 1 0 1.5707964\n  mass 1\n  lifeExp 4\n  bounce 1\n  bounce_co 0.5",
            ),
            probe_emitter(
                "nobounce",
                [-2.0, 1.0, 1.5],
                "orientation 0 1 0 1.5707964\n  mass 1\n  lifeExp 4\n  bounce_co 0.5",
            ),
            probe_emitter("wind", [1.5, 0.0, 0.0], "affectedByWind 1"),
            probe_emitter("calm", [2.1, 0.0, 0.0], ""),
        ],
        "physics" | "bounce" => {
            // Green dots marking the plane of the throws (model x, z).
            let mut v: Vec<String> = [
                (0.0, 0.0),
                (-1.0, 0.0),
                (-2.0, 0.0),
                (-3.0, 0.0),
                (0.0, 1.5),
                (-1.0, 1.5),
                (-2.0, 1.5),
                (-3.0, 3.0),
                (0.0, 3.0),
            ]
            .iter()
            .enumerate()
            .map(|(i, (x, z))| {
                probe_emitter(
                    &format!("dot{i}"),
                    [*x, 0.0, *z],
                    "velocity 0\n  birthrate 4\n  lifeExp 2\n  sizeStart 0.08\n  sizeEnd 0.08\n  \
                         colorStart 0 1 0\n  colorEnd 0 1 0",
                )
            })
            .collect();
            let throw =
                "orientation 0 1 0 -1.5707964\n  lifeExp 4\n  sizeStart 0.06\n  sizeEnd 0.06";
            if set == "physics" {
                v.push(probe_emitter(
                    "mass1",
                    [0.0, 0.0, 1.5],
                    &format!("{throw}\n  mass 1\n  colorStart 1 0 0\n  colorEnd 1 0 0"),
                ));
                v.push(probe_emitter(
                    "mass05",
                    [0.0, 0.0, 3.0],
                    &format!("{throw}\n  mass 0.5\n  colorStart 0 0 1\n  colorEnd 0 0 1"),
                ));
            } else {
                v.push(probe_emitter("co05", [0.0, 0.0, 1.5], &format!("{throw}\n  mass 1\n  bounce 1\n  bounce_co 0.5\n  colorStart 1 0 0\n  colorEnd 1 0 0")));
                v.push(probe_emitter("co1", [0.0, 0.0, 3.0], &format!("{throw}\n  mass 1\n  bounce 1\n  bounce_co 1\n  colorStart 0 0 1\n  colorEnd 0 0 1")));
            }
            v
        }
        "inherit" => {
            // Thrown sideways with weight, 1.5 m apart in height: the red
            // one keeps its particles in its own space (`inherit`), the
            // blue one does not. Both fall the same way: down is the
            // world's, not the emitter's axis. Green dots mark the plane.
            let mut v: Vec<String> = [(0.0, 0.0), (-1.0, 0.0), (-2.0, 0.0), (0.0, 1.5), (0.0, 3.0)]
                .iter()
                .enumerate()
                .map(|(i, (x, z))| {
                    probe_emitter(
                        &format!("dot{i}"),
                        [*x, 0.0, *z],
                        "velocity 0\n  birthrate 4\n  lifeExp 2\n  sizeStart 0.08\n  \
                         sizeEnd 0.08\n  colorStart 0 1 0\n  colorEnd 0 1 0",
                    )
                })
                .collect();
            let throw = "orientation 0 1 0 -1.5707964\n  lifeExp 4\n  sizeStart 0.06\n  \
                         sizeEnd 0.06\n  mass 0.5";
            v.push(probe_emitter(
                "kept",
                [0.0, 0.0, 3.0],
                &format!("{throw}\n  inherit 1\n  colorStart 1 0 0\n  colorEnd 1 0 0"),
            ));
            v.push(probe_emitter(
                "free",
                [0.0, 0.0, 1.5],
                &format!("{throw}\n  colorStart 0 0 1\n  colorEnd 0 0 1"),
            ));
            v
        }
        "punch" => {
            // One large particle each, still, showing a white texture
            // whose alpha rises from nothing at its left to solid at its
            // right: `Punch-Through` on the left, `Normal` on the right.
            // How much of the left one's width is there is where it is cut.
            let one = "birthrate 1\n  lifeExp 30\n  velocity 0\n  sizeStart 1\n  sizeEnd 1\n  \
                       texture mgramp";
            vec![
                probe_emitter(
                    "punch",
                    [column(2), 0.0, 1.5],
                    &format!("{one}\n  blend Punch-Through"),
                ),
                probe_emitter("normal", [column(6), 0.0, 1.5], one),
            ]
        }
        "linked" => {
            // A few large particles born still, anywhere in a 1.5 m
            // square: red `Linked`, blue `Normal`. What joins the red ones
            // (and how wide) is what `Linked` draws.
            let few = "xsize 150\n  ysize 150\n  birthrate 2\n  lifeExp 3\n  velocity 0\n  \
                       sizeStart 0.3\n  sizeEnd 0.3";
            vec![
                probe_emitter(
                    "linked",
                    [column(1), 0.0, 1.0],
                    &format!("{few}\n  render Linked\n  colorStart 1 0 0\n  colorEnd 1 0 0"),
                ),
                probe_emitter(
                    "normal",
                    [column(6), 0.0, 1.0],
                    &format!("{few}\n  colorStart 0 0 1\n  colorEnd 0 0 1"),
                ),
            ]
        }
        "linked2" => {
            // As `linked`, fading out over their lives and showing a
            // texture of four colors (red and green on its first row,
            // blue and white on its last): how a ribbon's pieces fade, and
            // what of the texture each shows.
            let few = "xsize 200\n  ysize 200\n  birthrate 3\n  lifeExp 4\n  velocity 0\n  \
                       sizeStart 0.6\n  sizeEnd 0.6\n  alphaStart 1\n  alphaEnd 0\n  \
                       texture mgquad";
            // (`MG_GRID`: the texture as a flip-book of its four colors,
            // one a second.)
            let grid = std::env::var_os("MG_GRID")
                .map_or("", |_| "\n  xgrid 2\n  ygrid 2\n  frameStart 0\n  frameEnd 3\n  fps 1");
            let few = format!("{few}{grid}");
            vec![
                probe_emitter("linked", [column(1), 0.0, 1.0], &format!("{few}\n  render Linked")),
                probe_emitter("normal", [column(6), 0.0, 1.0], &few),
            ]
        }
        "linked4" => {
            // A column of particles rising half a metre apart, each 0.6 m
            // and showing the four-color texture: what joins them when
            // they are `Linked` (left of the plain ones).
            let column_of = "birthrate 2\n  sizeStart 0.6\n  sizeEnd 0.6\n  texture mgquad";
            vec![
                probe_emitter(
                    "linked",
                    [column(1), 0.0, 0.0],
                    &format!("{column_of}\n  render Linked"),
                ),
                probe_emitter("normal", [column(6), 0.0, 0.0], column_of),
            ]
        }
        "worldz-sides" | "worldz-sides-reversed" => {
            // The camera is between the two heights. Both lower particles
            // show their fronts. Only the two-sided one shows overhead.
            let reversed = set == "worldz-sides-reversed";
            let flat = "update Single\n  render Billboard_to_World_Z\n  sizeStart 1\n  \
                        sizeEnd 1\n  velocity 0";
            let particle = |name, i, z, two| {
                let flag = u8::from(two ^ reversed);
                probe_emitter(name, [column(i), 0.0, z], &format!("{flat}\n  twosidedtex {flag}"))
            };
            vec![
                particle("low_a", 1, 1.0, false),
                particle("low_b", 3, 1.0, true),
                particle("high_a", 5, 4.5, false),
                particle("high_b", 7, 4.5, true),
            ]
        }
        "sides" => {
            // These stay upright and turn to the camera. Even seen from
            // below they show their fronts, whatever the flag.
            let upright = "render Aligned_to_World_Z\n  sizeStart 0.3\n  sizeEnd 0.3\n  birthrate 4\n  \
                        velocity 0.5\n  lifeExp 2";
            vec![
                probe_emitter(
                    "low_one",
                    [column(1), 0.0, 0.0],
                    &format!("{upright}\n  colorStart 1 0 0\n  colorEnd 1 0 0"),
                ),
                probe_emitter(
                    "low_two",
                    [column(3), 0.0, 0.0],
                    &format!("{upright}\n  twosidedtex 1\n  colorStart 0 0 1\n  colorEnd 0 0 1"),
                ),
                probe_emitter(
                    "high_one",
                    [column(5), 0.0, 4.0],
                    &format!("{upright}\n  colorStart 1 0 0\n  colorEnd 1 0 0"),
                ),
                probe_emitter(
                    "high_two",
                    [column(7), 0.0, 4.0],
                    &format!("{upright}\n  twosidedtex 1\n  colorStart 0 0 1\n  colorEnd 0 0 1"),
                ),
            ]
        }
        "worldz" => {
            // One still quad each, just above the floor (an upright one is
            // half sunk in it): red `Aligned_to_World_Z`, blue
            // `Billboard_to_World_Z`. The red one is cut in half: it stands,
            // and the blue one lies flat.
            let still = "sizeStart 1\n  sizeEnd 1\n  birthrate 1\n  velocity 0\n  lifeExp 2";
            vec![
                probe_emitter(
                    "aligned",
                    [column(1), 0.0, 0.1],
                    &format!(
                        "{still}\n  render Aligned_to_World_Z\n  colorStart 1 0 0\n  colorEnd 1 0 0"
                    ),
                ),
                probe_emitter(
                    "billboard",
                    [column(6), 0.0, 0.1],
                    &format!(
                        "{still}\n  render Billboard_to_World_Z\n  colorStart 0 0 1\n  colorEnd 0 0 1"
                    ),
                ),
            ]
        }
        "tilelights" => vec![
            probe_emitter("tinted0", [column(0), 0.0, 0.0], "m_isTinted 1"),
            probe_emitter("tinted3", [column(3), 0.0, 0.0], "m_isTinted 1"),
            probe_emitter("tinted6", [column(6), 0.0, 0.0], "m_isTinted 1"),
            probe_emitter("plain", [column(7), 0.0, 0.0], ""),
        ],
        "stops2" => {
            let mid = "colorStart 1 0 0\n  colorMid 0 1 0\n  colorEnd 0 0 1\n  ";
            vec![
                probe_emitter(
                    "p100",
                    [column(0), 0.0, 0.0],
                    &format!("{mid}percentStart 0\n  percentMid 50\n  percentEnd 100"),
                ),
                probe_emitter(
                    "p1",
                    [column(1), 0.0, 0.0],
                    &format!("{mid}percentStart 0\n  percentMid 0.5\n  percentEnd 1"),
                ),
                probe_emitter(
                    "p255",
                    [column(2), 0.0, 0.0],
                    &format!("{mid}percentStart 0\n  percentMid 128\n  percentEnd 255"),
                ),
                probe_emitter(
                    "keyed",
                    [column(3), 0.0, 0.0],
                    &format!("{mid}percentStart 10\n  percentMid 50\n  percentEnd 90"),
                ),
                probe_emitter(
                    "grey_tinted",
                    [column(5), 0.0, 0.0],
                    "m_isTinted 1\n  colorStart 0.5 0.5 0.5\n  colorEnd 0.5 0.5 0.5",
                ),
                probe_emitter("white_tinted", [column(6), 0.0, 0.0], "m_isTinted 1"),
                probe_emitter(
                    "grey",
                    [column(7), 0.0, 0.0],
                    "colorStart 0.5 0.5 0.5\n  colorEnd 0.5 0.5 0.5",
                ),
            ]
        }
        _ => vec![
            probe_emitter("base", [column(0), 0.0, 0.0], "colorStart 1 0 0\n  colorEnd 0 0 1"),
            probe_emitter(
                "mid",
                [column(1), 0.0, 0.0],
                "colorStart 1 0 0\n  colorMid 0 1 0\n  colorEnd 0 0 1\n  percentMid 0.5",
            ),
            probe_emitter(
                "mid50",
                [column(2), 0.0, 0.0],
                "colorStart 1 0 0\n  colorMid 0 1 0\n  colorEnd 0 0 1\n  percentMid 50",
            ),
            probe_emitter(
                "stops",
                [column(3), 0.0, 0.0],
                "colorStart 1 0 0\n  colorMid 0 1 0\n  colorEnd 0 0 1\n  percentStart 0.2\n  \
                 percentMid 0.5\n  percentEnd 0.8",
            ),
            probe_emitter(
                "alpha",
                [column(4), 0.0, 0.0],
                "alphaStart 1\n  alphaMid 0\n  alphaEnd 1\n  percentMid 0.5",
            ),
            probe_emitter(
                "size",
                [column(5), 0.0, 0.0],
                "sizeStart 0.04\n  sizeMid 0.3\n  sizeEnd 0.04\n  percentMid 0.5",
            ),
            probe_emitter("tinted", [column(6), 0.0, 0.0], "m_isTinted 1"),
            probe_emitter("plain", [column(7), 0.0, 0.0], ""),
        ],
    };
    let mut model = format!(
        "newmodel plc_a01\nsetsupermodel plc_a01 NULL\nclassification Character\n\
         setanimationscale 1\nbeginmodelgeom plc_a01\nnode dummy plc_a01\n  parent NULL\n\
         endnode\n{}endmodelgeom plc_a01\ndonemodel plc_a01\n",
        emitters.concat()
    );
    // `MG_MODEL`: a model's ASCII file to look at in the armoire's place
    // (a builder's placeable), with the files beside it (its textures).
    let beside = std::env::var_os("MG_MODEL").map(std::path::PathBuf::from);
    if let Some(path) = &beside {
        let text = std::fs::read_to_string(path).unwrap();
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        model = text.replace(&name, "plc_a01");
    }
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("override")).unwrap();
    std::fs::write(user.join("override/plc_a01.mdl"), &model).unwrap();
    std::fs::write(user.join("override/mgwhite.tga"), white_tga()).unwrap();
    std::fs::write(user.join("override/mgquad.tga"), quadrant_tga(0)).unwrap();
    std::fs::write(user.join("override/mgramp.tga"), ramp_tga()).unwrap();
    if let Some(dir) = beside.as_deref().and_then(|p| p.parent()) {
        for file in std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
            if file.is_file() && file.extension().is_some_and(|e| e != "mdl") {
                std::fs::copy(&file, user.join("override").join(file.file_name().unwrap()))
                    .unwrap();
            }
        }
    }
    std::fs::write(user.join("settings.tml"), SETTINGS).unwrap();
    // From the side, closer and lower than the reference scenes (given a
    // second after entry: the fifth client batch).
    let enter = enter_with_camera("9.0", "80.0");
    let ncs = compile(&dir, "mg_enter", &enter);
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), ncs);
    m.save_as(&ModuleLocation::Archive(user.join("modules/MgScene.mod"))).unwrap();
    if std::env::var_os("MG_PREDICT").is_some() {
        crate::common::gpu_after_display();
        let gpu = Gpu::headless().unwrap();
        let (_, are) = build_module(&game, &dir, light);
        let (scene, _) = moonglow_scene(&gpu, &game, &are, light);
        for i in [0, 3, 6] {
            let at = Vec3::new(20.0 - column(i), 23.0, 0.0);
            eprintln!("tint at column {i}: {:?}", mg_render::tint_light(&scene, at) * 255.0);
        }
        return;
    }
    let client = client_screenshot(&dir, "MgScene");
    if let Some(c) = &client {
        save_png(c, &dir.join("client.png"));
    }
    eprintln!("{}: client {}", dir.display(), client.is_some());
    assert!(client.is_some());
}

/// A 64×64 TGA in four colors (as its file's rows and columns go: first
/// row red then green, last row blue then white), its descriptor as given.
fn quadrant_tga(descriptor: u8) -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 64, 0, 64, 0, 32, descriptor];
    for y in 0..64 {
        for x in 0..64 {
            // (BGRA.)
            t.extend(match (y < 32, x < 32) {
                (true, true) => [0, 0, 255, 255],
                (true, false) => [0, 255, 0, 255],
                (false, true) => [255, 0, 0, 255],
                (false, false) => [255, 255, 255, 255],
            });
        }
    }
    t
}

/// Exploration: placed placeables in the client beside Moonglow's drawing
/// of the same area. Three armoires north of the player: the west one
/// tilted (a visual transform turned about all three axes), the middle one
/// plain, the east one tilted and static. `MG_TGA` (a number) gives the
/// armoire's texture as a four-color TGA with that image descriptor (16:
/// right to left; 32: top first); `MG_OVERRIDE` a folder of files for the
/// scratch override (another armoire model). Both views go to
/// `target/test-output/client_placeables/`.
#[test]
#[ignore]
fn placeables_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_placeables");
    std::fs::create_dir_all(dir.join("user/override")).unwrap();
    // `MG_OVERRIDE`: a folder of files for the scratch user folder's
    // override (the armoire's model, `plc_a01.mdl`, made another).
    if let Some(from) = std::env::var_os("MG_OVERRIDE") {
        for f in std::fs::read_dir(from).unwrap().flatten() {
            std::fs::copy(f.path(), dir.join("user/override").join(f.file_name())).unwrap();
        }
    }
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    if let Some(d) = std::env::var("MG_TGA").ok().and_then(|d| d.parse::<u8>().ok()) {
        let model = base.resman.get_named("plc_a01", ResType::MDL).unwrap();
        let model = Model::read(&model).unwrap();
        let texture = model
            .nodes
            .iter()
            .find_map(|n| match &n.kind {
                mg_mdl::NodeKind::Mesh(m) => m.textures[0].clone(),
                _ => None,
            })
            .unwrap();
        eprintln!("texture {texture}");
        std::fs::write(dir.join(format!("user/override/{texture}.tga")), quadrant_tga(d)).unwrap();
    }
    let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let bp = game.resman.get_named("plc_armoire", ResType::UTP).unwrap();
    let bp = Gff::read(&bp).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let axis = |v: f32| {
        let mut s = mg_gff::Struct::new(0);
        s.set("LerpType", Value::Int(0));
        s.set("ValueTo", Value::Float(v));
        Value::Struct(s)
    };
    let tilt = || {
        let mut e = mg_gff::Struct::new(6);
        e.set("Scope", Value::Int(0));
        e.set("AnimationSpeed", axis(1.0));
        for (prefix, v) in
            [("Scale", [1.0; 3]), ("Rotate", [30.0, 20.0, 45.0]), ("Translate", [0.0; 3])]
        {
            for (i, a) in ["X", "Y", "Z"].iter().enumerate() {
                e.set(&format!("{prefix}{a}"), axis(v[i]));
            }
        }
        Value::List(vec![e])
    };
    let mut placed = Vec::new();
    for (x, y, tilted, is_static) in
        [(17.5, 21.0, true, false), (20.0, 23.0, false, false), (22.5, 21.0, true, true)]
    {
        let at = Placement { position: [x, y, 0.0], rotation: 0.0 };
        let mut p = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        if tilted {
            p.set("VisTransformList", tilt());
        }
        p.set("Static", Value::Byte(u8::from(is_static)));
        placed.push(p);
    }
    git.root.set("Placeable List", Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");

    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let scene =
        area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
    let camera = entry_camera(Vec3::new(20.0, 20.0, 0.0));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// Exploration: the Shrine of Umberlee (placeables.2da 392, `plc_shrine`:
/// a pool of `ttr01_water01`'s shiny water, its mesh's `alpha` 0.8) north
/// of the player in the client, beside Moonglow's drawing: whether the
/// pool shows its floor through the water (Moonglow's game water, drawn
/// after the framebuffer's copy) or is dark; its spray, its emitters run
/// for three seconds. Both views go to `target/test-output/client_shrine/`.
#[test]
#[ignore]
fn shrine_pool_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_shrine");
    std::fs::create_dir_all(dir.join("user/override")).unwrap();
    let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let bp = game.resman.get_named("plc_armoire", ResType::UTP).unwrap();
    let mut bp = Gff::read(&bp).unwrap();
    bp.root.set("Appearance", Value::Dword(392));
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [20.0, 21.5, 0.0], rotation: 0.0 };
    let shrine = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
    git.root.set("Placeable List", Value::List(vec![shrine]));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");
    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let view = mg_area::View { fog: false, ..mg_area::View::of(&model) };
    let mut scene = area_scene.scene(&model, &view);
    let camera = entry_camera(Vec3::new(20.0, 20.0, 0.0));
    // Its spray: its emitters run for three seconds, as the client's had
    // run by its picture.
    let mut sims = std::collections::HashMap::new();
    for _ in 0..30 {
        scene.particles = area_scene.particles(&model, &view, &mut sims, 0.1, camera.view());
    }
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// Exploration: a builder's mirror given a visual transform by Adjust
/// Location (Scale 0.46, X Rotation -50.8: `mg_area::edit`'s edits), in
/// the client beside Moonglow's drawing. Five mirrors (placeables.2da
/// `MG_APPEARANCE`, default 447, Mirror) north of the player, west to
/// east: transformed and dynamic, not Useable; transformed, dynamic and
/// Useable; transformed and static; plain; and dynamic with the scale in
/// `ScaleX` alone, as the engine's own save writes `SetObjectVisualTransform`'s
/// scale. `MG_BEARING` turns them all (degrees; the builder's was 89.63).
/// `MG_ROTATIONS` places others instead, dynamic, each given as `rx,ry,rz`
/// and optionally `,sx,sy,sz,tx,ty,tz` (`;` between them): with
/// `MG_APPEARANCE=179` (a chair, whose back shows which way it turns),
/// `0,0,0;45,0,0;0,45,0;0,0,45;90,45,0`, then
/// `0,45,45;90,0,45;90,45,45;60,30,70;-40,60,20` and translations and
/// scales one axis at a time settled `VisualTransform::matrix`. Both
/// views go to `target/test-output/client_visual_transforms/`.
#[test]
#[ignore]
fn visual_transforms_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_visual_transforms");
    std::fs::create_dir_all(dir.join("user")).unwrap();
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let mut bp = Gff::read(&game.resman.get_named("plc_barrel", ResType::UTP).unwrap()).unwrap();
    let appearance =
        std::env::var("MG_APPEARANCE").ok().and_then(|a| a.parse().ok()).unwrap_or(447u32);
    bp.root.set("Appearance", Value::Dword(appearance));
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let mirror = mg_area::VisualTransform {
        scale: Vec3::splat(0.46),
        rotate: Vec3::new(-50.8, 0.0, 0.0),
        translate: Vec3::ZERO,
    };
    let x_only = mg_area::VisualTransform { scale: Vec3::new(0.46, 1.0, 1.0), ..mirror };
    // `MG_BEARING`: each one's Bearing, degrees (the builder's was 89.63).
    let bearing = std::env::var("MG_BEARING")
        .ok()
        .and_then(|b| b.parse::<f32>().ok())
        .unwrap_or(0.0)
        .to_radians();
    // `MG_ROTATIONS`: other mirrors instead, dynamic, each turned by its
    // `x,y,z` (degrees; `;` between mirrors), to tell the axes apart.
    let mirrors: Vec<(Option<mg_area::VisualTransform>, u8, u8)> =
        match std::env::var("MG_ROTATIONS") {
            Ok(list) => list
                .split(';')
                .map(|r| {
                    let r: Vec<f32> = r.split(',').map(|v| v.trim().parse().unwrap()).collect();
                    let at = |i: usize, or: f32| {
                        Vec3::from_array(std::array::from_fn(|k| {
                            r.get(i + k).copied().unwrap_or(or)
                        }))
                    };
                    let v = mg_area::VisualTransform {
                        rotate: at(0, 0.0),
                        scale: at(3, 1.0),
                        translate: at(6, 0.0),
                    };
                    (Some(v), 0, 0)
                })
                .collect(),
            Err(_) => vec![
                (Some(mirror), 0, 0),
                (Some(mirror), 0, 1),
                (Some(mirror), 1, 0),
                (None, 0, 0),
                (Some(x_only), 0, 0),
            ],
        };
    let mut placed = Vec::new();
    for (i, (visual, is_static, useable)) in mirrors.into_iter().enumerate() {
        let at = Placement { position: [17.2 + 1.4 * i as f32, 23.0, 0.0], rotation: bearing };
        let mut p = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        p.set("Static", Value::Byte(is_static));
        p.set("Useable", Value::Byte(useable));
        if let Some(v) = visual {
            p.set("VisTransformList", mg_area::edit::visual_transform_list(v));
        }
        placed.push(p);
    }
    git.root.set("Placeable List", Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");

    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let scene =
        area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
    let camera = entry_camera(Vec3::new(20.0, 20.0, 0.0));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// Exploration: items lying in an area, in the client beside Moonglow's
/// drawing: a shield, a potion, a sword and armor of each weight, north
/// of the player. `MG_ITEMS` gives other blueprints (comma-separated),
/// `MG_CLIENT_CAMERA` the client's camera as nwscript and `MG_CAMERA`
/// Moonglow's (`distance,pitch,focus,fov`). Both views go to
/// `target/test-output/client_items/`.
#[test]
#[ignore]
fn items_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_items");
    std::fs::create_dir_all(dir.join("user")).unwrap();
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let light = Lighting { ambient: 0x909090, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    let enter = match std::env::var("MG_CLIENT_CAMERA") {
        Ok(code) => enter.replace(
            "AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));",
            &code,
        ),
        Err(_) => enter,
    };
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let names = std::env::var("MG_ITEMS").unwrap_or_else(|_| {
        "nw_ashsw001,nw_it_mpotion001,nw_wswss001,nw_cloth001,nw_aarcl001,nw_aarcl004,nw_aarcl007"
            .into()
    });
    let names: Vec<&str> = names.split(',').map(str::trim).collect();
    let mut placed = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let bp = game.resman.get_named(name, ResType::UTI).unwrap();
        let bp = Gff::read(&bp).unwrap();
        let x = 20.0 + (i as f32 - (names.len() - 1) as f32 / 2.0) * 1.2;
        let at = Placement { position: [x, 22.0, 0.0], rotation: 0.0 };
        placed.push(instance(&placing, ResType::UTI, &bp.root, at, &[]).unwrap());
    }
    git.root.set(mg_area::ObjectKind::Item.list(), Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");

    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    for o in &model.objects {
        eprintln!("object {:?} laid {} problem {:?}", o.kind, o.laid, o.problem);
    }
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let scene =
        area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
    let camera = entry_or_override(Vec3::new(20.0, 20.0, 0.0));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// Exploration: creatures in the client beside Moonglow's drawing. A human
/// (west) and an elf (east), each in an armor whose torso has colors of
/// its own (the rest of the armor another) and a cloak, standing north of
/// the player and facing it. Both views go to
/// `target/test-output/client_creatures/`. `MG_CAMERA` gives Moonglow's
/// camera as `distance,pitch,focus,fov`. It defaults to the entry view.
#[test]
#[ignore]
fn creatures_look() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_rules::items::{ArmorChannel, set_armor_part_color};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_creatures");
    std::fs::create_dir_all(dir.join("user/override")).unwrap();
    // `MG_OVERRIDE`: a folder of files for the scratch user folder's
    // override (a custom creature's model, textures and appearance.2da),
    // with `MG_APPEARANCES=west,east` for the two creatures' rows.
    let custom = std::env::var_os("MG_OVERRIDE").map(std::path::PathBuf::from);
    if let Some(from) = &custom {
        for f in std::fs::read_dir(from).unwrap().flatten() {
            std::fs::copy(f.path(), dir.join("user/override").join(f.file_name())).unwrap();
        }
    }
    // (At the settings Moonglow's programs are made for, High Quality: at
    // the game's default, Performance, a cut-out's edges are not lit
    // through from behind.)
    std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
    let user = custom.as_ref().map(|_| dir.join("user"));
    let game = GameData::open(&GameInstall::new(&root, user, "en")).unwrap();
    // `MG_LIGHT`: the area's ambient and diffuse colors (0xBBGGRR, as an
    // ARE has them), as `ambient,diffuse` in hexadecimal.
    let colors: Vec<u32> = std::env::var("MG_LIGHT")
        .ok()
        .map(|l| l.split(',').map(|v| u32::from_str_radix(v.trim(), 16).unwrap()).collect())
        .unwrap_or_else(|| vec![0x808080, 0xC0C0C0]);
    let light = Lighting { ambient: colors[0], diffuse: colors[1], main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    // `MG_CLIENT_CAMERA`: the client's camera instead, as nwscript
    // (`SetCameraMode(pc, CAMERA_MODE_CHASE_CAMERA); AssignCommand(pc, SetCameraFacing(90.0, 5.0, 70.0, CAMERA_TRANSITION_TYPE_SNAP));`).
    // What each creature wears, as the game has it, goes to the log.
    let enter = enter.replace(
        "    LockCameraDirection(pc, TRUE);",
        "    object o = GetFirstObjectInArea(GetAreaFromLocation(start));\n    while (GetIsObjectValid(o)) {\n        if (GetObjectType(o) == OBJECT_TYPE_CREATURE) {\n            if (!GetIsObjectValid(GetItemInSlot(INVENTORY_SLOT_CLOAK, o))) { object k = CreateItemOnObject(\"mg_cloak\", o); AssignCommand(o, ActionEquipItem(k, INVENTORY_SLOT_CLOAK)); Log(\"MG_GIVEN \" + IntToString(GetIsObjectValid(k))); }\n            Log(\"MG_WORN cloak [\" + GetTag(GetItemInSlot(INVENTORY_SLOT_CLOAK, o)) + \"] chest [\" + GetTag(GetItemInSlot(INVENTORY_SLOT_CHEST, o)) + \"] wings \" + IntToString(GetCreatureWingType(o)));\n            DelayCommand(3.0, Log(\"MG_LATER cloak [\" + GetTag(GetItemInSlot(INVENTORY_SLOT_CLOAK, o)) + \"]\"));\n        }\n        o = GetNextObjectInArea(GetAreaFromLocation(start));\n    }\n    LockCameraDirection(pc, TRUE);",
    );
    let enter = match std::env::var("MG_CLIENT_CAMERA") {
        Ok(code) => enter.replace(
            "AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));",
            &code,
        ),
        Err(_) => enter,
    };
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));

    // The first of the game's blueprints that fits.
    let first = |restype: ResType, fits: &dyn Fn(&mg_gff::Struct) -> bool| -> Gff {
        let mut keys: Vec<ResKey> = game
            .resman
            .entries()
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| k.restype == restype)
            .collect();
        keys.sort_by_key(|k| k.to_string());
        keys.iter()
            .filter_map(|k| Gff::read(&game.resman.get(k).ok()?).ok())
            .find(|g| fits(&g.root))
            .expect("a blueprint that fits")
    };
    let mut armor = first(ResType::UTI, &|s| {
        s.integer("BaseItem") == Some(16)
            && s.integer("ArmorPart_Torso").is_some_and(|t| t > 3)
            && s.integer("ArmorPart_Robe").unwrap_or(0) == 0
    });
    for channel in [
        "Cloth1Color",
        "Cloth2Color",
        "Leather1Color",
        "Leather2Color",
        "Metal1Color",
        "Metal2Color",
    ] {
        armor.root.set(channel, Value::Byte(20));
    }
    for channel in [
        ArmorChannel::Cloth1,
        ArmorChannel::Cloth2,
        ArmorChannel::Leather1,
        ArmorChannel::Leather2,
        ArmorChannel::Metal1,
        ArmorChannel::Metal2,
    ] {
        // (Part 7: the torso.)
        set_armor_part_color(&mut armor.root, 7, channel, Some(88));
    }
    // `MG_PARTS`: armor part numbers, as `Torso=32,LThigh=3,RThigh=3`
    // (`Robe=3` too: no robe unless named).
    if let Ok(parts) = std::env::var("MG_PARTS") {
        armor.root.set("ArmorPart_Robe", Value::Byte(0));
        for (part, n) in parts.split(',').filter_map(|p| p.split_once('=')) {
            let n: u8 = n.trim().parse().unwrap();
            let label = format!("ArmorPart_{}", part.trim());
            armor.root.set(&label, Value::Byte(n));
            let wide = mg_rules::items::wide_label(&label);
            if armor.root.get(&wide).is_some() {
                armor.root.set(&wide, Value::Word(u16::from(n)));
            }
        }
    }
    let mut cloak = first(ResType::UTI, &|s| s.integer("BaseItem") == Some(80));
    // (Nothing that could keep a creature from wearing it.)
    cloak.root.set("PropertiesList", Value::List(Vec::new()));
    // `MG_CLOAK`: the cloak's six colors, all the same.
    if let Some(c) = std::env::var("MG_CLOAK").ok().and_then(|c| c.parse::<u8>().ok()) {
        for channel in [
            "Cloth1Color",
            "Cloth2Color",
            "Leather1Color",
            "Leather2Color",
            "Metal1Color",
            "Metal2Color",
        ] {
            cloak.root.set(channel, Value::Byte(c));
        }
    }
    eprintln!(
        "armor {:?} torso {:?}, cloak {:?}",
        armor.root.resref("TemplateResRef"),
        armor.root.integer("ArmorPart_Torso"),
        cloak.root.resref("TemplateResRef")
    );
    for f in &cloak.root.fields {
        let label = f.label.to_string_lossy();
        if label.contains("Color") || label.contains("Model") || label.contains("Col_") {
            eprintln!("cloak {label} = {:?}", f.value);
        }
    }
    let human = first(ResType::UTC, &|s| {
        s.integer("Appearance_Type") == Some(6) && s.integer("Gender") == Some(0)
    });
    let equip = |resref: &str, slot: u32| {
        let mut e = mg_gff::Struct::new(slot);
        e.set("EquippedRes", Value::resref(ResRef::from_str(resref).unwrap()));
        e
    };
    // `MG_HELD`: one of the game's item blueprints for the left hand
    // (a shield, a torch), as `nw_ashsw001`.
    let held = std::env::var("MG_HELD").ok().map(|name| {
        let key = ResKey::new(ResRef::from_str(&name).unwrap(), ResType::UTI);
        Gff::read(&game.resman.get(&key).expect("the held item's blueprint")).unwrap()
    });
    let mut made = vec![("mg_armor", &armor), ("mg_cloak", &cloak)];
    made.extend(held.as_ref().map(|h| ("mg_held", h)));
    let items: HashMap<ResRef, mg_gff::Struct> = made
        .into_iter()
        .map(|(name, g)| {
            let r = ResRef::from_str(name).unwrap();
            let mut g = g.clone();
            g.root.set("TemplateResRef", Value::resref(r));
            m.set_gff(ResKey::new(r, ResType::UTI), &g).unwrap();
            (r, g.root)
        })
        .collect();
    let item = |r: ResRef| items.get(&r).cloned();
    let placing = Placing { game: &game, item: &item };
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let mut placed = Vec::new();
    let rows: Vec<u16> = std::env::var("MG_APPEARANCES")
        .map(|r| r.split(',').map(|v| v.trim().parse().unwrap()).collect())
        .unwrap_or_else(|_| vec![6, 1]);
    for (x, appearance, race) in [(19.0, rows[0], 6), (21.0, rows[1], 1)] {
        let mut c = human.root.clone();
        c.set("Appearance_Type", Value::Word(appearance));
        c.set("Race", Value::Byte(race));
        // (Standing still: no scripts, nothing to say.)
        let scripts: Vec<String> = c
            .fields
            .iter()
            .map(|f| f.label.to_string_lossy())
            .filter(|l| l.starts_with("Script"))
            .collect();
        for label in scripts {
            c.set(&label, Value::resref(ResRef::EMPTY));
        }
        // `MG_NO_BODY`: the west creature without its body part fields,
        // as a creature made with a single model has none.
        if std::env::var_os("MG_NO_BODY").is_some() && x < 20.0 {
            c.fields.retain(|f| {
                let l = f.label.to_string_lossy();
                !(l.contains("BodyPart_") || l.contains("ArmorPart_RFoot"))
            });
        }
        let mut worn = vec![equip("mg_armor", 0x2), equip("mg_cloak", 0x40)];
        // `MG_WORN`: only the armor (1) or only the cloak (2).
        match std::env::var("MG_WORN").as_deref() {
            Ok("0") => worn.clear(),
            Ok("1") => worn.truncate(1),
            Ok("2") => drop(worn.remove(0)),
            _ => {}
        }
        if held.is_some() {
            worn.push(equip("mg_held", 0x20));
        }
        c.set("Equip_ItemList", Value::List(worn));
        // `MG_Y`: how far north they stand (the player is at 20).
        let y = std::env::var("MG_Y").ok().and_then(|y| y.parse().ok()).unwrap_or(22.5);
        let at = Placement { position: [x, y, 0.0], rotation: std::f32::consts::PI };
        placed.push(instance(&placing, ResType::UTC, &c, at, &[]).unwrap());
    }
    git.root.set("Creature List", Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");

    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    for o in &model.objects {
        eprintln!("object {:?} problem {:?}", o.kind, o.problem);
    }
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let scene =
        area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
    let camera = entry_or_override(Vec3::new(20.0, 20.0, 0.0));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// A 64×64 TGA with an alpha channel: an orange disc, opaque to 26 texels
/// from the middle, its alpha falling to nothing by 30 over blue (which
/// shows where the alpha is blended and not cut).
fn disc_tga() -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 64, 0, 64, 0, 32, 8];
    for y in 0..64 {
        for x in 0..64 {
            let d = ((x as f32 - 31.5).powi(2) + (y as f32 - 31.5).powi(2)).sqrt();
            let a = ((30.0 - d) / 4.0).clamp(0.0, 1.0);
            // (BGRA.)
            t.extend(if d < 26.0 { [60, 160, 255, 255] } else { [255, 0, 0, (a * 255.0) as u8] });
        }
    }
    t
}

/// The cut-out variants of [`cutouts_look`], west to east: the texture's
/// name, its TXI, and its MTR (the mesh then names the material).
const CUTOUTS: [(&str, &str, Option<&str>); 6] = [
    ("mg_cut_p", "blending punchthrough\n", None),
    ("mg_cut_d", "blending punchthrough\ndecal 1\n", None),
    ("mg_cut_o", "decal 1\n", None),
    ("mg_cut_t", "blending punchthrough\n", Some("texture0 mg_cut_t\ntwosided 1\n")),
    ("mg_cut_n", "", None),
    ("mg_cut_k", "blending punchthrough\n", Some("texture0 mg_cut_k\n")),
];

/// The cards' model: for each variant a 1 m square standing on the ground
/// that faces the model's −Y (south, as placed) and above it one that faces
/// +Y, each a single face seen from one side.
fn cards_mdl() -> String {
    let mut s = String::from(
        "newmodel mg_cards\nsetsupermodel mg_cards NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom mg_cards\nnode dummy mg_cards\n  parent NULL\nendnode\n",
    );
    for (i, (texture, _, mtr)) in CUTOUTS.iter().enumerate() {
        for (row, faces) in
            [("0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0", "0 2 1 1 0 2 1 0\n    0 3 2 1 0 3 2 0")]
                .iter()
                .flat_map(|(f, b)| [(0, *f), (1, *b)])
        {
            let x = i as f32 * 1.2 - 3.5;
            let z = row as f32 * 1.2 + 0.1;
            let material = mtr.map_or(String::new(), |_| format!("  materialname {texture}\n"));
            s += &format!(
                "node trimesh c{i}_{row}\n  parent mg_cards\n  position {x} 0 {z}\n  \
                 orientation 0 0 0 0\n  ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  \
                 shininess 1\n  bitmap {texture}\n{material}  render 1\n  shadow 0\n  verts 4\n    \
                 0 0 0\n    1 0 0\n    1 0 1\n    0 0 1\n  tverts 4\n    0 0 0\n    1 0 0\n    \
                 1 1 0\n    0 1 0\n  faces 2\n    {faces}\nendnode\n"
            );
        }
    }
    s + "endmodelgeom mg_cards\ndonemodel mg_cards\n"
}

/// Exploration: what the client does with cut-out textures and with
/// placeables' shadows, beside Moonglow's drawing of the same area. North
/// of the player stand the cards of [`cards_mdl`] (each variant of
/// [`CUTOUTS`] seen from the front, below, and from behind, above), and
/// behind them placeables in pairs, the east one of each static: armoires,
/// and with `MG_HAK` (a hak) and `MG_MODEL` (a placeable model in it) that
/// model, its files copied to the scratch `override`. `MG_STRIP_DECAL=1`
/// drops `decal` from that model's TXIs. `MG_LIGHT`: `day` (the default),
/// `night` (ambient and diffuse 0x101010) or `shadow` (day, with the area's
/// and the client's shadows on); `MG_MAINLIGHT` a lightcolor.2da row for
/// the tiles' main lights; `MG_TILESET` another tileset;
/// `MG_TURN=1` turns the cards about (their fronts north, away from the
/// camera); `MG_DISCARD=1` paints every surface with the alpha the client
/// cuts it at;
/// `MG_CLIENT_CAMERA` the client's camera as nwscript. Both views go to
/// `target/test-output/client_cutouts/`.
#[test]
#[ignore]
fn cutouts_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_cutouts");
    let over = dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();

    std::fs::write(over.join("mg_cards.mdl"), cards_mdl()).unwrap();
    // `MG_DISCARD=1`: every surface painted with the alpha it is cut at
    // (red: `fAlphaDiscardValue`; green: it is below 0, nothing is cut).
    if std::env::var_os("MG_DISCARD").is_some() {
        let src = base.resman.get_named("inc_standard", ResType::SHD).unwrap();
        let mut src = String::from_utf8_lossy(&src).replace("\r\n", "\n");
        let end = "\tApplyDebugModeOutput(FragmentColor);\n}";
        let at = src.rfind(end).expect("ApplyDebugModeOutput");
        src.insert_str(
            at + end.len() - 1,
            "#if SHADER_TYPE == 2 && NO_DISCARD != 1\n\tFragmentColor = \
             vec4(clamp(ALPHA_DISCARD_VALUE, 0.0, 1.0), ALPHA_DISCARD_VALUE < 0.0 ? 1.0 : 0.0, \
             0.25, 1.0);\n#endif\n",
        );
        std::fs::write(over.join("inc_standard.shd"), src).unwrap();
    }
    for (texture, txi, mtr) in CUTOUTS {
        std::fs::write(over.join(format!("{texture}.tga")), disc_tga()).unwrap();
        if !txi.is_empty() {
            std::fs::write(over.join(format!("{texture}.txi")), txi).unwrap();
        }
        if let Some(mtr) = mtr {
            std::fs::write(over.join(format!("{texture}.mtr")), mtr).unwrap();
        }
    }
    // A hak's model, as loose files.
    let extra = std::env::var("MG_MODEL").ok();
    if let (Some(model), Ok(hak)) = (&extra, std::env::var("MG_HAK")) {
        let data = std::fs::read(hak).unwrap();
        let erf = mg_erf::Erf::read(&data).unwrap();
        for e in &erf.entries {
            let name = e.resref.to_string().to_ascii_lowercase();
            let Some(ext) = e.restype.extension() else { continue };
            if !name.starts_with(model.as_str()) {
                continue;
            }
            let mut bytes = erf.data(e).unwrap().into_owned();
            if ext == "txi" && std::env::var_os("MG_STRIP_DECAL").is_some() {
                let text = String::from_utf8_lossy(&bytes);
                bytes = text
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("decal"))
                    .flat_map(|l| [l, "\n"])
                    .collect::<String>()
                    .into_bytes();
            }
            std::fs::write(over.join(format!("{name}.{ext}")), bytes).unwrap();
        }
    }
    // placeables.2da with rows for the models: the armoire's row (it casts
    // a shadow: ShadowSize 1), not static and static.
    let table = base.resman.get_named("placeables", ResType::TWODA).unwrap();
    let mut table = String::from_utf8_lossy(&table).into_owned();
    let header: Vec<&str> = table.lines().nth(2).unwrap().split_whitespace().collect();
    let column = |name: &str| header.iter().position(|c| *c == name).unwrap() + 1;
    let (model_col, static_col) = (column("ModelName"), column("Static"));
    let first = table.lines().count() - 3;
    let armoire: Vec<String> =
        table.lines().nth(3).unwrap().split_whitespace().map(str::to_owned).collect();
    let mut models = vec!["mg_cards", "plc_a01"];
    models.extend(extra.as_deref());
    let mut rows = Vec::new();
    for model in &models {
        for is_static in [0, 1] {
            let mut row = armoire.clone();
            row[0] = (first + rows.len()).to_string();
            row[model_col] = (*model).to_owned();
            row[static_col] = is_static.to_string();
            rows.push(row.join(" "));
        }
    }
    if !table.ends_with('\n') {
        table.push('\n');
    }
    table += &(rows.join("\n") + "\n");
    std::fs::write(over.join("placeables.2da"), table).unwrap();

    let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    let mode = std::env::var("MG_LIGHT").unwrap_or_else(|_| "day".into());
    let main_light = std::env::var("MG_MAINLIGHT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let light = match mode.as_str() {
        "night" => Lighting { ambient: 0x101010, diffuse: 0x101010, main_light, only_tile: None },
        _ => Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light, only_tile: None },
    };
    let tileset = std::env::var("MG_TILESET").unwrap_or_else(|_| "tic01".into());
    let (mut m, mut are) = build_module_on(&game, &dir, light, &tileset, 0);
    let mut settings = SETTINGS.to_owned();
    if mode == "shadow" {
        settings = settings
            .replace(
                "[graphics.shadows.creatures]\n\t\t\tmode = 0",
                "[graphics.shadows.creatures]\n\t\t\tmode = 2",
            )
            .replace(
                "[graphics.shadows.environment]\n\t\t\tenabled = false",
                "[graphics.shadows.environment]\n\t\t\tenabled = true",
            );
        assert!(
            settings.contains("mode = 2")
                && !settings.contains("enabled = false\n\t[graphics.skyboxes]")
        );
        let are_key = *m.keys_of(ResType::ARE).next().unwrap();
        for label in ["SunShadows", "MoonShadows"] {
            are.root.set(label, Value::Byte(1));
        }
        are.root.set("ShadowOpacity", Value::Byte(100));
        m.set_gff(are_key, &are).unwrap();
    }
    std::fs::write(dir.join("user/settings.tml"), settings).unwrap();
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    let enter = match std::env::var("MG_CLIENT_CAMERA") {
        Ok(code) => enter.replace(
            "AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));",
            &code,
        ),
        Err(_) => enter,
    };
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let bp = Gff::read(&game.resman.get_named("plc_armoire", ResType::UTP).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let mut placed = Vec::new();
    // (Row of `rows`, where.)
    let mut spots = vec![(0, [20.0, 22.5]), (2, [13.0, 23.0]), (3, [27.0, 23.0])];
    if extra.is_some() {
        spots.extend([(4, [16.5, 28.0]), (5, [23.5, 28.0])]);
    }
    let turned = std::env::var_os("MG_TURN").is_some();
    for (row, [x, y]) in spots {
        let rotation = if row == 0 && turned { std::f32::consts::PI } else { 0.0 };
        let at = Placement { position: [x, y, 0.0], rotation };
        let mut p = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        p.set("Appearance", Value::Dword((first + row) as u32));
        p.set("Static", Value::Byte((row % 2) as u8));
        placed.push(p);
    }
    git.root.set("Placeable List", Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");
    if let Some(c) = &client {
        save_png(c, &dir.join(format!("client_{mode}.png")));
    }

    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str(&tileset).unwrap()).ok().as_ref(),
    );
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let scene =
        area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
    let camera = entry_camera(Vec3::new(20.0, 20.0, 0.0));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(
        &gpu,
        &game,
        &scene,
        &camera,
        (w, h),
        client.as_ref(),
        &dir,
        &format!("moonglow_{mode}"),
    );
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// The Domains of Dread's fountain scene ([`tdod_custom_shaders_look`]),
/// saved in the scratch directory `name` with `overrides` in its user
/// directory's `override`: the game with the haks, the area's ARE, its GIT
/// with the fountain and without. `None` (said) without the haks.
struct TdodFountain {
    dir: PathBuf,
    game: GameData,
    are: Gff,
    git: Gff,
    empty: Gff,
}

fn tdod_fountain(name: &str, overrides: &[(&str, Vec<u8>)]) -> Option<TdodFountain> {
    use mg_module::instances::{Placement, Placing, instance};
    let (Some(root), Some(_)) = (mg_testkit::nwn_root(), mg_testkit::nwn_tool("nwn_script_comp"))
    else {
        eprintln!("skipped: no game (NWN_ROOT) or no nwn_script_comp (NWN_TOOLS_BIN)");
        return None;
    };
    let Some(haks) = mg_testkit::builder_hak_dirs()
        .into_iter()
        .find(|d| d.join("tdod_p_tap.hak").is_file() && d.join("tdod_top.hak").is_file())
    else {
        eprintln!("skipped: no tdod_p_tap.hak in MOONGLOW_HAKS");
        return None;
    };
    let dir = scratch_dir(name);
    std::fs::create_dir_all(dir.join("user/hak")).unwrap();
    std::fs::create_dir_all(dir.join("user/override")).unwrap();
    std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
    // (`MG_FOUNTAIN_OVERRIDE=<folder>`: its files in the `override` for
    // the client and Moonglow alike, a patched `fswater.shd` painting what
    // it computes; the client's picture kept under the folder's name.)
    if let Some(extra) = std::env::var_os("MG_FOUNTAIN_OVERRIDE") {
        for e in std::fs::read_dir(extra).expect("the override folder").flatten() {
            std::fs::copy(e.path(), dir.join("user/override").join(e.file_name())).unwrap();
        }
    }
    // (Highest priority first, as the module lists them.)
    let names = ["tdod_shaders", "tdod_p_tap", "tdod_top"];
    for name in names {
        let file = format!("{name}.hak");
        mg_testkit::link_or_copy(&haks.join(&file), &dir.join("user/hak").join(&file)).unwrap();
    }
    let mut game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    for name in names.iter().rev() {
        let c = mg_resman::ErfContainer::open(&haks.join(format!("{name}.hak"))).unwrap();
        game.resman.add(
            mg_resman::priority::HAK_USER,
            format!("hak:{name}"),
            mg_resman::LayerClass::Erf,
            c,
        );
    }
    game.invalidate();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let mut info = m.info().unwrap();
    let list = mg_module::attach::hak_list(&info.root, &names.map(String::from));
    info.root.set("Mod_HakList", list);
    m.set_info(&info).unwrap();
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let bp = game.resman.get_named("plc_armoire", ResType::UTP).unwrap();
    let mut bp = Gff::read(&bp).unwrap();
    bp.root.set("Appearance", Value::Dword(63754));
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [20.0, 20.0 + AHEAD + 2.0, 0.0], rotation: 0.0 };
    let fountain = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
    let mut empty = git.clone();
    git.root.set("Placeable List", Value::List(vec![fountain]));
    empty.root.set("Placeable List", Value::List(Vec::new()));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    // (The overrides for the client alone: the game read for Moonglow was
    // opened without them.)
    for (file, data) in overrides {
        std::fs::write(dir.join("user/override").join(file), data).unwrap();
    }
    Some(TdodFountain { dir, game, are, git, empty })
}

/// The Domains of Dread's custom shaders in the client beside Moonglow's
/// drawing (`docs/shaders-proposal.md`, M2): its fountain
/// (`dd_tap_stron1030`, placeables.2da row 63754 of `tdod_top`; the
/// falling water by `dd_tap_flow_vs`/`_fs`) north of the player in the
/// reference room, with its haks (`MOONGLOW_HAKS`, linked into the scratch
/// user folder's `hak`; `tdod_shaders`' `inc_lighting` with them). Moonglow
/// draws it with the Shaders switch off and on; each is compared with the
/// client over the fountain's pixels (where Moonglow's drawing with it
/// differs from one without it) and over the floor regions: the mean
/// difference per channel. Pictures in `target/test-output/client_tdod_shaders/`.
/// `MG_FOUNTAIN_OVERRIDE=<folder>` puts its files in the `override` of
/// both (a patched `fswater.shd` painting what it computes; the pictures in
/// `client_tdod_shaders_<folder>/`, the client's kept as
/// `tdod_fountain_<folder>.png`), and `MG_FOUNTAIN_HIDE=<texture>,...`
/// leaves the meshes of those textures out of Moonglow's pictures.
///
/// Read (2026-11-26) with a painting `fswater`: the client's basin water
/// reads the texture's alpha at its smallest level as 0.73 and the basin's
/// floor 0.2 to 0.5 m under it, its copy holding the floor and the
/// column's foot. Moonglow's read alpha 1 (the rippling procedure's gray,
/// fixed) and, its copy made before the fountain's body (a standard DXT5,
/// see-through to both), the room's floor 0.9 m down (fixed: the copy is
/// made after the see-through meshes' solid parts).
#[test]
#[ignore]
fn tdod_custom_shaders_look() {
    // (With `MG_FOUNTAIN_OVERRIDE`, the scratch folder and the client's
    // kept picture are named by the override's folder.)
    let patch = std::env::var_os("MG_FOUNTAIN_OVERRIDE")
        .map(|d| format!("_{}", Path::new(&d).file_name().unwrap_or_default().to_string_lossy()));
    let patch = patch.unwrap_or_default();
    let Some(TdodFountain { dir, game, are, git, empty }) =
        tdod_fountain(&format!("client_tdod_shaders{patch}"), &[])
    else {
        return;
    };
    let kept = format!("tdod_fountain{patch}");
    let client = client_capture(&dir, "MgScene", &kept);
    if let Some(c) = &client {
        save_png(c, &dir.join("client.png"));
    }

    let tileset = mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok();
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let camera = entry_camera(Vec3::new(20.0, 20.0, 0.0));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    let draw_fogged = |git: &Gff, on: bool, water: bool, fog: bool| {
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
        let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
        let view = mg_area::View { fog, time: 4.0, ..mg_area::View::of(&model) };
        let mut scene = area_scene.scene(&model, &view);
        // (`MG_FOUNTAIN_HIDE=<texture>,...`: meshes of those textures left
        // out of Moonglow's pictures, to see what lies under them.)
        if let Ok(hide) = std::env::var("MG_FOUNTAIN_HIDE") {
            let hide: Vec<&str> = hide.split(',').collect();
            for inst in &mut scene.instances {
                let mut state = inst
                    .state
                    .as_deref()
                    .cloned()
                    .unwrap_or_else(|| mg_render::scene::MeshState::new(&inst.model));
                for (m, o) in inst.model.meshes.iter().zip(&mut state.meshes) {
                    if m.material.texture.as_deref().is_some_and(|t| hide.contains(&t)) {
                        o.hidden = true;
                    }
                }
                inst.state = Some(std::sync::Arc::new(state));
            }
        }
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.game_shaders = on;
        r.game_water = water;
        let img = r.render_image(&gpu, &game.resman, &scene, &camera, w, h);
        (img, r.drawn, r.game_shader_failures().to_vec())
    };
    let draw = |git: &Gff, on: bool, water: bool| draw_fogged(git, on, water, false);
    let (bare, _, _) = draw(&empty, false, false);
    let (off, _, _) = draw(&git, false, false);
    // (The basin's water by `fswater` with the framebuffer's copies, as the
    // client draws it, while `GAME_WATER`; and by Moonglow's own water.)
    let (on, drawn, failures) = draw(&git, true, mg_render::GAME_WATER);
    let (water, _, _) = draw(&git, true, false);
    // (And with the area's fog, which the client lays over the far floor
    // and water at a fog amount of 0 too: `reading_far_water_by_part`.)
    let (fogged, _, _) = draw_fogged(&git, true, mg_render::GAME_WATER, true);
    let (fogged_off, _, _) = draw_fogged(&git, false, false, true);
    save_png(&fogged, &dir.join("moonglow_on_fog.png"));
    save_png(&fogged_off, &dir.join("moonglow_off_fog.png"));
    save_png(&off, &dir.join("moonglow_off.png"));
    save_png(&on, &dir.join("moonglow_on.png"));
    save_png(&water, &dir.join("moonglow_ownwater.png"));
    eprintln!("switch on: {drawn:?}, failures {failures:?}");
    let Some(client) = client else {
        eprintln!("{}: no client picture", dir.display());
        return;
    };
    // The fountain's pixels: where it changes Moonglow's picture.
    let mask: Vec<bool> = (bare.data.chunks(4).zip(off.data.chunks(4)))
        .map(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 6))
        .collect();
    let over = |img: &Rgba| {
        let (mut sum, mut n) = (0.0f64, 0.0f64);
        for (k, (a, b)) in img.data.chunks(4).zip(client.data.chunks(4)).enumerate() {
            if mask[k] {
                sum += (0..3).map(|i| f64::from(a[i].abs_diff(b[i]))).sum::<f64>() / 3.0;
                n += 1.0;
            }
        }
        (sum / n.max(1.0), n as usize)
    };
    let (d_off, n) = over(&off);
    let (d_on, _) = over(&on);
    let (d_water, _) = over(&water);
    let (d_fog, _) = over(&fogged);
    let (d_fog_off, _) = over(&fogged_off);
    eprintln!(
        "fountain ({n} pixels): Moonglow's own shader differs from the client by {d_off:.1} of 255 \
         on average, the game's shaders by {d_on:.1}, and with Moonglow's water by {d_water:.1}; \
         with the fog, the game's shaders by {d_fog:.1} and Moonglow's own by {d_fog_off:.1}"
    );
    for (name, r, _) in REGIONS.iter().filter(|(n, ..)| n.contains("floor")) {
        let c = mean(&client, *r);
        let (a, b) = (mean(&off, *r), mean(&on, *r));
        eprintln!("{name}: client {c:.1?}, own {a:.1?}, game's {b:.1?}");
    }
    // `MG_FIT_WALL=1`: the camera fitted to the far wall and floor (rows a
    // quarter to two fifths down, the dark wall's edge across them) a
    // tenth of a degree and centimetres about the fitted one, and the far
    // floor measured again from it (the fifth client batch).
    if std::env::var_os("MG_FIT_WALL").is_some() {
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
        let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
        let view = mg_area::View { fog: false, time: 4.0, ..mg_area::View::of(&model) };
        let scene = area_scene.scene(&model, &view);
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        let grey = |img: &Rgba, x: usize, y: usize| {
            let i = (y * img.width as usize + x) * 4;
            (img.data[i] as f32 + img.data[i + 1] as f32 + img.data[i + 2] as f32) / 3.0
        };
        let (wu, hu) = (w as usize, h as usize);
        let error = |img: &Rgba| {
            let (mut e, mut n) = (0.0f32, 0.0f32);
            for y in (hu / 4..hu * 2 / 5).step_by(2) {
                for x in (wu * 3 / 10..wu * 7 / 10).step_by(2) {
                    e += (grey(img, x, y) - grey(&client, x, y)).abs();
                    n += 1.0;
                }
            }
            e / n
        };
        let pc = Vec3::new(20.0, 20.0, 0.0);
        let mut best = (f32::MAX, [FIT_FOV, FIT_FOCUS, FIT_DISTANCE, FIT_PITCH]);
        for dp in -3..=3 {
            for dd in -4..=4 {
                for df in -1..=1 {
                    for dv in -1..=1 {
                        let p = [
                            FIT_FOV + dv as f32 * 0.3,
                            FIT_FOCUS + df as f32 * 0.03,
                            FIT_DISTANCE + dd as f32 * 0.1,
                            FIT_PITCH + dp as f32 * 0.2,
                        ];
                        let cam = fitted_camera(pc, p[0], p[1], p[2], p[3]);
                        let e = error(&r.render_image(&gpu, &game.resman, &scene, &cam, w, h));
                        if e < best.0 {
                            best = (e, p);
                        }
                    }
                }
            }
        }
        let fitted = fitted_camera(pc, FIT_FOV, FIT_FOCUS, FIT_DISTANCE, FIT_PITCH);
        let before = error(&r.render_image(&gpu, &game.resman, &scene, &fitted, w, h));
        let cam = fitted_camera(pc, best.1[0], best.1[1], best.1[2], best.1[3]);
        let off = r.render_image(&gpu, &game.resman, &scene, &cam, w, h);
        r.game_shaders = true;
        let on = r.render_image(&gpu, &game.resman, &scene, &cam, w, h);
        save_png(&off, &dir.join("moonglow_off_wall.png"));
        save_png(&on, &dir.join("moonglow_on_wall.png"));
        eprintln!(
            "fitted to the wall: fov, focus, distance, pitch {:?}, error {:.2} (the reference \
             camera's {before:.2})",
            best.1, best.0
        );
        for (name, r, _) in REGIONS.iter().filter(|(n, ..)| n.contains("floor")) {
            let c = mean(&client, *r);
            let (a, b) = (mean(&off, *r), mean(&on, *r));
            eprintln!("{name} (wall's camera): client {c:.1?}, own {a:.1?}, game's {b:.1?}");
        }
    }
}

/// An area of a module (by default the Chapter 1 smithy, `pensmithy1` of
/// `Chapter1.nwm`: an interior at night lit by its tiles' lights) as the
/// client draws it and as Moonglow's area view draws it, lit and with the
/// Lighting switch off, from the scripted camera over the player (at
/// `MG_AREA_PC=x,y`, the area's middle by default). `MG_AREA_MODULE` and
/// `MG_AREA` give another; `MG_AREA_HAKS` the haks it needs (names, from
/// the folders of `MOONGLOW_HAKS`, highest first). The area's creatures
/// are left out (they walk), its placeables, doors and sounds kept. The
/// pictures go to `target/test-output/client_area_lighting/`, with the
/// mean difference from the client's printed; `MG_REGIONS` prints the
/// mean colours and saturations of a 3×3 grid of regions besides.
/// `MG_CLIENT_SETTINGS=owner` runs the client as the project's owner
/// plays (its post effects on, High Quality, 64 lights) and `default` at
/// its defaults (Performance), instead of the tests' settings.
/// `MG_MUTATE` paints Moonglow's game-shader picture magenta (the
/// override's `inc_standard`, after the client ran): that the game's
/// programs draw it.
///
/// Seen on 2026-10-25 (Heed's report that the game's shaders drew an
/// interior darker, grayer and colder than Moonglow's own): in seven
/// stock interiors (the Chapter 1 and XP1 smithies, the Crack'd Anvil,
/// the Yawning Portal, the prison's main floor, a `tdc01` crypt and a
/// `tdm01` mine, from 2 to 111 lights) Moonglow's two shaders drew the
/// same picture (130 pixels of 786,432 apart in the XP1 smithy, by at most
/// 4 of 255), within 2.5 to 15 of 255 of the client's, at the tests'
/// settings, the owner's and the defaults alike (the post effects make
/// the client's picture a little more saturated: 0.02 to 0.07). Where the
/// difference is large the client leaves out rooms it can't see from the
/// player's tile (the tileset's visibility), which Moonglow draws, as
/// Aurora does. With The Domains of Dread's `inc_lighting` (a diffuse
/// wrap) in a hak, the game's shaders draw a tenth darker, as the client
/// does, and Moonglow's own as before.
#[test]
#[ignore]
fn area_lighting_look() {
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let source = std::env::var_os("MG_AREA_MODULE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| root.join("data/nwm/Chapter1.nwm"));
    let area_name = std::env::var("MG_AREA").unwrap_or_else(|_| "pensmithy1".into());
    let dir = scratch_dir("client_area_lighting");
    std::fs::create_dir_all(dir.join("user/hak")).unwrap();
    // `MG_CLIENT_SETTINGS`: `owner` (as the project's owner plays) or
    // `default` (the client's defaults) instead of the tests' settings
    // (the post effects Moonglow doesn't draw off); `shadows`: the tests'
    // with the shadows on.
    // (The tests' settings have no shadows: nor has Moonglow's view then.)
    let shadows = std::env::var_os("MG_CLIENT_SETTINGS").is_some();
    let settings = match std::env::var("MG_CLIENT_SETTINGS").as_deref() {
        Ok("owner") => common::player_settings(true),
        Ok("default") => common::player_settings(false),
        Ok("shadows") => shadows::settings(),
        _ => SETTINGS.to_string(),
    };
    std::fs::write(dir.join("user/settings.tml"), settings).unwrap();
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
        mg_testkit::link_or_copy(&from, &dir.join("user/hak").join(&file)).unwrap();
    }
    let install = GameInstall::new(&root, Some(dir.join("user")), "en");
    let mut game = GameData::open(&install).unwrap();
    game.resman.add_haks(&install, &haks).unwrap();
    let from = mg_module::Module::open(&source).unwrap();
    let area = ResRef::from_str(&area_name).unwrap();
    let read = |t| from.gff(&ResKey::new(area, t)).unwrap().unwrap();
    let (mut are, mut git) = (read(ResType::ARE), read(ResType::GIT));
    git.root.set("Creature List", Value::List(Vec::new()));
    // `MG_AREA_PLACE=row@x,y[@z][;...]`: placeables of those appearances
    // added (a builder's lamps), Illuminated as their blueprints are.
    if let Ok(places) = std::env::var("MG_AREA_PLACE") {
        use mg_module::instances::{Placement, Placing, instance};
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let mut list = git.root.list("Placeable List").map(<[_]>::to_vec).unwrap_or_default();
        for place in places.split(';').filter(|p| !p.trim().is_empty()) {
            let mut it = place.split('@');
            let row: u32 = it.next().unwrap().trim().parse().unwrap();
            let p: Vec<f32> =
                it.next().unwrap().split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let mut bp = mg_module::blueprints::placeable(ResRef::EMPTY, "Placed", 0);
            bp.root.set("Appearance", Value::Dword(row));
            bp.root.set("Static", Value::Byte(1));
            let at = Placement {
                position: [p[0], p[1], p.get(2).copied().unwrap_or(0.0)],
                rotation: 0.0,
            };
            list.push(instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap());
        }
        git.root.set("Placeable List", Value::List(list));
    }
    let pc = env_pc().unwrap_or_else(|| area_middle(&are));
    save_area_module(&game, &dir, &mut are, &git, pc, &haks);
    let client = client_screenshot(&dir, "MgScene");
    if let Some(c) = &client {
        save_png(c, &dir.join("client.png"));
    }
    // Moonglow's area view of the same area.
    if std::env::var_os("MG_MUTATE").is_some() {
        let src = game.resman.get_named("inc_standard", ResType::SHD).unwrap();
        let src = String::from_utf8_lossy(&src).replace(
            "\tApplyDebugModeOutput(FragmentColor);\n}",
            "\tApplyDebugModeOutput(FragmentColor);\n\tFragmentColor = vec4(1.0, 0.0, 1.0, 1.0);\n}",
        );
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        std::fs::write(dir.join("user/override/inc_standard.shd"), src).unwrap();
        game = GameData::open(&install).unwrap();
        game.resman.add_haks(&install, &haks).unwrap();
    }
    let tileset = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).ok();
    let model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let pc = player_stood(&dir, &game, &model, pc);
    let camera = entry_camera(pc);
    let size = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    for (name, lit, fog) in
        [("lit", true, true), ("lit_nofog", true, false), ("unlit", false, false)]
    {
        let view = mg_area::View {
            lit,
            fog,
            shadows,
            creature_shadows: shadows,
            light_shadows: shadows,
            ..mg_area::View::of(&model)
        };
        let scene = area_scene.scene(&model, &view);
        eprintln!("{name}: {} lights, area light {:?}", scene.lights.len(), scene.area);
        off_and_on(&gpu, &game, &scene, &camera, size, client.as_ref(), &dir, name);
    }
    eprintln!("{}: client {}", dir.display(), client.is_some());
}

/// `MG_AREA_PC=x,y`: where the player is put, if given.
fn env_pc() -> Option<glam::Vec2> {
    let v = std::env::var("MG_AREA_PC").ok()?;
    let p: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    (p.len() == 2).then(|| glam::Vec2::new(p[0], p[1]))
}

/// The middle of an area (its ARE), metres.
fn area_middle(are: &Gff) -> glam::Vec2 {
    let side = |label| are.root.int(label).unwrap_or(1) as f32 * 10.0;
    glam::Vec2::new(side("Width") / 2.0, side("Height") / 2.0)
}

/// Saves `<dir>/user/modules/MgScene.mod`: a new module with an area of
/// `are`'s tileset and size, made `are` and `git` (under the new area's
/// name, which `are` takes; the area's scripts left out), the player
/// entering at `pc` with the scripted camera ([`ENTER`]) and `haks`.
fn save_area_module(
    game: &GameData,
    dir: &Path,
    are: &mut Gff,
    git: &Gff,
    pc: glam::Vec2,
    haks: &[String],
) {
    save_area_module_facing(game, dir, are, git, pc, haks, FACING);
}

/// [`save_area_module`] with the scripted camera looking along `facing`
/// (degrees anticlockwise from east, as [`camera_facing`] takes it).
fn save_area_module_facing(
    game: &GameData,
    dir: &Path,
    are: &mut Gff,
    git: &Gff,
    pc: glam::Vec2,
    haks: &[String],
    facing: f32,
) {
    save_area_module_camera(game, dir, are, git, pc, haks, facing, None);
}

/// [`save_area_module_facing`] with the camera `SetCameraFacing(facing,
/// distance, pitch)` given a second after the player enters, when
/// `camera` gives the distance and pitch.
#[allow(clippy::too_many_arguments)]
fn save_area_module_camera(
    game: &GameData,
    dir: &Path,
    are: &mut Gff,
    git: &Gff,
    pc: glam::Vec2,
    haks: &[String],
    facing: f32,
    camera: Option<(f32, f32)>,
) {
    let mut rng = fastrand::Rng::with_seed(11);
    let mut m = new_module(game, "MgScene", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Scene".into(),
        tileset: are.root.resref("Tileset").unwrap(),
        width: are.root.int("Width").unwrap() as u32,
        height: are.root.int("Height").unwrap() as u32,
    };
    let new_area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    are.root.set("ResRef", Value::resref(new_area));
    for label in ["OnEnter", "OnExit", "OnHeartbeat", "OnUserDefined"] {
        are.root.set(label, Value::resref(ResRef::EMPTY));
    }
    m.set_gff(ResKey::new(new_area, ResType::ARE), are).unwrap();
    m.set_gff(ResKey::new(new_area, ResType::GIT), git).unwrap();
    // (Where the player stands, written to the log: the engine puts it
    // on the walkmesh nearest the entry point.) Looking another way than
    // north, the camera is turned a second after the player enters (at
    // once, the client keeps its own, which looks north whichever way the
    // player faces). The delayed command sets distance and pitch.
    let turn = |l: &str| {
        let at_once =
            "AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));";
        if (facing == FACING && camera.is_none()) || !l.contains(at_once) {
            return l.to_string();
        }
        let (distance, pitch) = camera.unwrap_or((12.0, 45.0));
        l.replace(
            at_once,
            &format!(
                "DelayCommand(1.0, AssignCommand(pc, SetCameraFacing({facing:.1}, {distance:.1}, \
                 {pitch:.1}, CAMERA_TRANSITION_TYPE_SNAP)));"
            ),
        )
    };
    let enter: String = ENTER
        .lines()
        .filter(|l| !l.contains("CreateObject"))
        .map(turn)
        .map(|l| {
            if l.contains("MG_READY") {
                "    DelayCommand(3.5, Log(\"MG_PC \" + FloatToString(GetPosition(pc).x, 0, 3) + \" \" \
                 + FloatToString(GetPosition(pc).y, 0, 3) + \" \" + FloatToString(GetPosition(pc).z, 0, 3)));\n"
                    .to_string()
                    + &l
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(dir, "mg_enter", &enter));
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ENTRY_X, pc.x);
    info.root.write(&ifo::MOD_ENTRY_Y, pc.y);
    info.root.write(&ifo::MOD_ENTRY_Z, 0.0);
    // (The player facing the way the camera looks: its back to it.)
    if facing != FACING {
        let (s, c) = facing.to_radians().sin_cos();
        info.root.write(&ifo::MOD_ENTRY_DIR_X, c);
        info.root.write(&ifo::MOD_ENTRY_DIR_Y, s);
    }
    info.root.write(&ifo::MOD_ON_CLIENT_ENTR, ResRef::from_str("mg_enter").unwrap());
    if !haks.is_empty() {
        let list = mg_module::attach::hak_list(&info.root, haks);
        info.root.set("Mod_HakList", list);
    }
    m.set_info(&info).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
}

/// Where the player of [`save_area_module`]'s module stood in the client
/// (its log), else `pc` on the area's ground.
fn player_stood(dir: &Path, game: &GameData, model: &mg_area::AreaModel, pc: glam::Vec2) -> Vec3 {
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let stood = log.lines().find_map(|l| {
        let p: Vec<f32> =
            l.split("MG_PC ").nth(1)?.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        (p.len() == 3).then(|| Vec3::new(p[0], p[1], p[2]))
    });
    let pc = stood.unwrap_or_else(|| {
        pc.extend(mg_area::walk::Ground::new(game, model).height(pc, 100.0).unwrap_or(0.0))
    });
    // (A log made by hand for a replay whose own was not kept says so in its
    // line: `[rebuilt ...`.)
    let source = match stood {
        None => "the area's ground: no place in the log",
        Some(_) if log.lines().any(|l| l.contains("MG_PC ") && l.contains("[rebuilt")) => {
            "a rebuilt log, not the client's"
        }
        Some(_) => "the client's log",
    };
    eprintln!("the player stands at {pc:?} (from {source})");
    pc
}

/// A light node of an authored placeable model (ASCII, put in the scratch
/// user folder's override as the armoire's `plc_a01`).
#[derive(Debug, Clone, Copy)]
struct NodeLight {
    radius: f32,
    multiplier: f32,
    color: [f32; 3],
    priority: u32,
    ambient_only: bool,
    /// Where it is in the model, metres.
    at: [f32; 3],
}

impl NodeLight {
    fn white(radius: f32) -> NodeLight {
        NodeLight {
            radius,
            multiplier: 1.0,
            color: [1.0; 3],
            priority: 2,
            ambient_only: false,
            at: [0.0, 0.0, 1.5],
        }
    }
}

/// An ASCII placeable model named `name` of a small box (drawn) and
/// `lights` under it.
fn light_model(name: &str, lights: &[NodeLight]) -> String {
    let mut s = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification tile\nsetanimationscale 1\n\
         beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
         node trimesh box\n  parent {name}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap NULL\n  \
         render 1\n  shadow 0\n  verts 4\n    -0.2 -0.2 0.01\n    0.2 -0.2 0.01\n    \
         0.2 0.2 0.01\n    -0.2 0.2 0.01\n  faces 2\n    0 1 2 1 0 0 0 0\n    0 2 3 1 0 0 0 0\n\
         endnode\n"
    );
    for (i, l) in lights.iter().enumerate() {
        let [r, g, b] = l.color;
        let [x, y, z] = l.at;
        s += &format!(
            "node light mglight{i}\n  parent {name}\n  position {x} {y} {z}\n  \
             orientation 0 0 0 0\n  radius {}\n  multiplier {}\n  color {r} {g} {b}\n  \
             ambientonly {}\n  isdynamic 1\n  affectdynamic 1\n  shadow 0\n  lightpriority {}\n  \
             fadingLight 1\n  flareradius 0\nendnode\n",
            l.radius,
            l.multiplier,
            u8::from(l.ambient_only),
            l.priority
        );
    }
    s + &format!("endmodelgeom {name}\ndonemodel {name}\n")
}

/// L5: the lights of a placeable's own model (`light` nodes: a builder's
/// lamps, the Txpple pack's light nodes), as the client hands them to its
/// shader in a dark area, read back through the debug shader: whether
/// they are lights at all, what the node's `multiplier` does, which a draw
/// keeps past the light limit by `lightpriority`, and what **Illuminated**
/// (`LightState` 0) turns off, a model's lights or only the light of
/// placeables.2da's `LightColor`. Each case is printed beside the light
/// Moonglow makes of it (`mg_render::anim::Lamp::placed`).
/// `MG_LIGHT_CASES` runs only the cases whose names contain it.
#[test]
#[ignore]
fn model_light_uniforms() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let shader = debug_shader(&game);
    let white = NodeLight::white(5.0);
    let green = NodeLight { color: [0.0, 1.0, 0.0], ..NodeLight::white(15.0) };
    // A ring of 36 lights around the placeable, 2 of them red of priority
    // 1 and furthest out, the others green of priority 5.
    let crowd: Vec<NodeLight> = (0..36)
        .map(|i| {
            let turn = i as f32 / 36.0 * std::f32::consts::TAU;
            let (far, red) = if i < 2 { (3.0, true) } else { (1.0 + i as f32 * 0.02, false) };
            NodeLight {
                color: if red { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] },
                priority: if red { 1 } else { 5 },
                at: [far * turn.cos(), far * turn.sin(), 1.0],
                ..NodeLight::white(5.0)
            }
        })
        .collect();
    // (name, the model's lights (none: the stock "Light, White" placeable),
    // LightState (None: absent), static)
    type Case<'a> = (&'a str, Option<Vec<NodeLight>>, Option<u8>, bool);
    let cases: Vec<Case> = vec![
        ("white 5", Some(vec![white]), None, false),
        ("green 15", Some(vec![green]), None, false),
        (
            "green 15 multiplier 10",
            Some(vec![NodeLight { multiplier: 10.0, ..green }]),
            None,
            false,
        ),
        ("white 5 multiplier 2", Some(vec![NodeLight { multiplier: 2.0, ..white }]), None, false),
        (
            "dim 5 multiplier 2",
            Some(vec![NodeLight { multiplier: 2.0, color: [0.3; 3], ..white }]),
            None,
            false,
        ),
        ("white 5 multiplier 0.5", Some(vec![NodeLight { multiplier: 0.5, ..white }]), None, false),
        (
            "orange 5 multiplier 3",
            Some(vec![NodeLight { multiplier: 3.0, color: [1.0, 0.5, 0.0], ..white }]),
            None,
            false,
        ),
        (
            "bright 5 multiplier 2",
            Some(vec![NodeLight { multiplier: 2.0, color: [2.0, 1.0, 1.0], ..white }]),
            None,
            false,
        ),
        (
            "white 1 multiplier 6",
            Some(vec![NodeLight { multiplier: 6.0, at: [0.0, 0.0, 0.3], ..NodeLight::white(1.0) }]),
            None,
            false,
        ),
        ("bright 5", Some(vec![NodeLight { color: [2.0; 3], ..white }]), None, false),
        ("ambient only", Some(vec![NodeLight { ambient_only: true, ..white }]), None, false),
        ("white 5 static", Some(vec![white]), None, true),
        ("white 5 off", Some(vec![white]), Some(0), false),
        ("white 5 off static", Some(vec![white]), Some(0), true),
        ("row light", None, None, true),
        ("row light off", None, Some(0), true),
        ("row light off dynamic", None, Some(0), false),
        ("crowd", Some(crowd), None, false),
    ];
    let only = std::env::var("MG_LIGHT_CASES").ok();
    for (name, lights, light_state, is_static) in cases {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let dir = scratch_dir(&format!("client_model_light_{}", name.replace(' ', "_")));
        let light = Lighting { ambient: 0, diffuse: 0, main_light: 0, only_tile: None };
        let (mut m, are) = build_module(&game, &dir, light);
        let enter: String =
            ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
        m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
        let git_key = *m.keys_of(ResType::GIT).next().unwrap();
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let mut bp = mg_module::blueprints::placeable(ResRef::EMPTY, "Light", 0);
        // The armoire's appearance (its model replaced) or "Light, White".
        let row = if lights.is_some() { 0 } else { 15112 };
        bp.root.set("Appearance", Value::Dword(row));
        bp.root.set("Static", Value::Byte(u8::from(is_static)));
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let at = Placement { position: [20.0, 21.0, 0.0], rotation: 0.0 };
        let mut placed = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        match light_state {
            Some(v) => placed.set("LightState", Value::Byte(v)),
            None => {
                placed.remove("LightState");
            }
        }
        git.root.set("Placeable List", Value::List(vec![placed.clone()]));
        m.set_gff(git_key, &git).unwrap();
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        std::fs::write(dir.join("user/override/inc_standard.shd"), &shader).unwrap();
        let model_name = game
            .table("placeables")
            .unwrap()
            .get(row as usize, "ModelName")
            .map(str::to_ascii_lowercase);
        if let (Some(lights), Some(model_name)) = (&lights, &model_name) {
            std::fs::write(
                dir.join(format!("user/override/{model_name}.mdl")),
                light_model(model_name, lights),
            )
            .unwrap();
        }
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let Some(client) = client_screenshot(&dir, "MgScene") else {
            eprintln!("{name}: the client did not reach the scene");
            continue;
        };
        save_png(&client, &dir.join("client.png"));
        let count = debug_value(&client, 1, 64.0);
        let mut seen = format!(
            "{name}: client: {count:.0} lights ({:.0} without green)",
            debug_value(&client, 31, 64.0)
        );
        for i in 0..(count.round() as usize).min(2) {
            seen += &format!(
                "; light {i}: color ({:.3}, {:.3}, {:.3}) cutoff {:.2} ambient only {:.0}",
                debug_value(&client, 32 + 8 * i, 8.0),
                debug_value(&client, 33 + 8 * i, 8.0),
                debug_value(&client, 34 + 8 * i, 8.0),
                debug_value(&client, 35 + 8 * i, 256.0),
                debug_value(&client, 36 + 8 * i, 1.0),
            );
        }
        eprintln!("{seen}");
        // Moonglow's lights of the same area, as the area view makes them.
        let ours_game =
            GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
        let tileset = mg_area::tileset(&ours_game, ResRef::from_str("tic01").unwrap()).ok();
        let model = mg_area::AreaModel::read(&ours_game, &are.root, &git.root, tileset.as_ref());
        let area_scene = mg_area::AreaScene::new(&gpu, &ours_game, &model);
        let mut ours = area_scene.scene(&model, &mg_area::View::of(&model)).lights;
        // (A draw keeps the 32 most important: by priority, then nearness.)
        ours.sort_by_key(|l| l.priority);
        eprintln!("{name}: Moonglow: {} lights, the first {:?}", ours.len(), ours.first());
        if name == "crowd" {
            assert_eq!((count.round(), debug_value(&client, 31, 64.0).round()), (32.0, 2.0));
            assert_eq!(ours.len(), 36);
            assert_eq!(ours.iter().take(2).filter(|l| l.color.y == 0.0).count(), 2, "{name}");
            continue;
        }
        assert_eq!(count.round() as usize, ours.len(), "{name}: the lights");
        if let Some(l) = ours.first() {
            for (k, channel) in l.color.to_array().into_iter().enumerate() {
                let theirs = debug_value(&client, 32 + k, 8.0);
                assert!((theirs - channel).abs() < 0.005, "{name}: color {k}: {theirs} {channel}");
            }
            // (The read-back ends at 256 m.)
            let theirs = debug_value(&client, 35, 256.0);
            let cutoff_matches =
                if l.cutoff < 250.0 { (theirs - l.cutoff).abs() < 0.05 } else { theirs > 255.0 };
            assert!(cutoff_matches, "{name}: cutoff {theirs} {}", l.cutoff);
            let ambient = debug_value(&client, 36, 1.0).round() == 1.0;
            assert_eq!(ambient, l.ambient_only, "{name}: ambient only");
        }
    }
}

/// Exploration: placeables whose appearance reflects an environment map
/// (placeables.2da `Reflection` `default` or named) and one whose texture
/// does (TXI `envmaptexture default`), static and not, in a lit interior
/// of each tileset of `MG_ENV_TILESETS` (by default `tin01`, whose map is
/// a copper brown, and `tic01`, a gray one), in the client beside
/// Moonglow's area view (the tileset's map the area's) and beside the
/// same scene with no area map (`chrome1` for every `default`). The
/// pictures go to `target/test-output/client_env_<tileset>/`.
/// `MG_ENV_ROWS` gives other appearances (comma-separated);
/// `MG_ENV_SHAPE=sphere` makes the models spheres (a reflection shows all
/// of its map); `MG_ENV_PAINT` paints every environment-mapped mesh with
/// the map bound to it, in the client and Moonglow's game path alike;
/// `MG_ENV_CREATURE=row` adds a creature of that appearance, a sphere.
///
/// Seen on 2026-10-25, the spheres painted: a placeable that isn't static
/// and whose `Reflection` is `default` is bound `chrome1` (silver) in
/// `tin01` and `tic01` alike; a texture's `envmaptexture default` (the
/// armoire's) and a creature's `ENVMAP` `default` (the bone golem's) the
/// tileset's map (copper in `tin01`). Flat cards facing the camera, as at
/// first, reflect one dark spot of either.
#[test]
#[ignore]
fn area_env_map_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    // Appearances whose models are made cards 2.2 m square facing the
    // camera, of gray textures whose alpha is their reflectivity where they
    // reflect (0 wholly, 128 half, 255 not at all): the environment map
    // they reflect, plain to see. (appearance, the texture's alpha, a TXI
    // `envmaptexture default`): the big mirror, a mirror and the dwarven
    // mirror (`Reflection` `default`), the armoire (none) with the TXI,
    // and the large treasure (`Reflection` `PLC_G_ENV`). `MG_ENV_ROWS`
    // gives other appearances, drawn as they are.
    let cards: Vec<(u32, u8, bool)> = vec![
        (428, 0, false),
        (447, 128, false),
        (15038, 255, false),
        (0, 0, true),
        (191, 0, false),
    ];
    let table = game.table("placeables").unwrap();
    let model_of = |row: u32| table.get(row as usize, "ModelName").unwrap().to_ascii_lowercase();
    let rows: Vec<u32> = std::env::var("MG_ENV_ROWS")
        .map(|v| v.split(',').filter_map(|r| r.trim().parse().ok()).collect())
        .unwrap_or_else(|_| cards.iter().map(|c| c.0).collect());
    let card = |name: &str, texture: &str| {
        format!(
            "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
             setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
             node trimesh card\n  parent {name}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
             ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {texture}\n  \
             render 1\n  shadow 0\n  verts 4\n    -1.1 0 0.1\n    1.1 0 0.1\n    1.1 0 2.3\n    \
             -1.1 0 2.3\n  tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n  faces 4\n    \
             0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\n    0 2 1 1 0 2 1 0\n    0 3 2 1 0 3 2 0\n\
             endnode\nendmodelgeom {name}\ndonemodel {name}\n"
        )
    };
    // `MG_ENV_SHAPE=sphere`: spheres a metre across instead of cards, so
    // that a reflection shows all of its map, as on a curved piece of
    // armor, not one spot of it.
    let sphere = |name: &str, texture: &str| {
        let (rings, segments) = (16usize, 24usize);
        let (mut verts, mut tverts, mut faces) = (String::new(), String::new(), String::new());
        for i in 0..=rings {
            let v = i as f32 / rings as f32;
            let theta = v * std::f32::consts::PI;
            for j in 0..=segments {
                let u = j as f32 / segments as f32;
                let phi = u * std::f32::consts::TAU;
                let (x, y, z) = (theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos());
                verts += &format!("    {} {} {}\n", x * 0.5, y * 0.5, 1.2 + z * 0.5);
                tverts += &format!("    {u} {} 0\n", 1.0 - v);
            }
        }
        let mut n = 0;
        for i in 0..rings {
            for j in 0..segments {
                let a = i * (segments + 1) + j;
                let (b, c, d) = (a + segments + 1, a + segments + 2, a + 1);
                faces +=
                    &format!("    {a} {b} {c} 1 {a} {b} {c} 0\n    {a} {c} {d} 1 {a} {c} {d} 0\n");
                n += 2;
            }
        }
        let count = (rings + 1) * (segments + 1);
        format!(
            "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
             setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
             node trimesh ball\n  parent {name}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
             ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {texture}\n  \
             render 1\n  shadow 0\n  verts {count}\n{verts}  tverts {count}\n{tverts}  faces {n}\n{faces}\
             endnode\nendmodelgeom {name}\ndonemodel {name}\n"
        )
    };
    let spheres = std::env::var("MG_ENV_SHAPE").is_ok_and(|s| s == "sphere");
    let gray = |alpha: u8| {
        let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 16, 0, 32, 8];
        t.extend(std::iter::repeat_n([160u8, 160, 160, alpha], 256).flatten());
        t
    };
    let tilesets = std::env::var("MG_ENV_TILESETS").unwrap_or_else(|_| "tin01,tic01".into());
    for tileset in tilesets.split(',') {
        let dir = scratch_dir(&format!("client_env_{tileset}"));
        let light =
            Lighting { ambient: 0x808080, diffuse: 0xFFFFFF, main_light: 0, only_tile: None };
        let (mut m, are) = build_module_on(&game, &dir, light, tileset, 0);
        let enter: String =
            ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
        m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
        let git_key = *m.keys_of(ResType::GIT).next().unwrap();
        let mut git = m.gff(&git_key).unwrap().unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game: &game, item: &none };
        let mut placed = Vec::new();
        // (Each twice: static at the back, not static in front.)
        for (is_static, y) in [(true, 23.0), (false, 19.5)] {
            for (i, &row) in rows.iter().enumerate() {
                let mut bp = mg_module::blueprints::placeable(ResRef::EMPTY, "Shiny", 0);
                bp.root.set("Appearance", Value::Dword(row));
                bp.root.set("Static", Value::Byte(u8::from(is_static)));
                let x = 20.0 + (i as f32 - (rows.len() as f32 - 1.0) / 2.0) * 2.4;
                let at = Placement { position: [x, y, 0.0], rotation: 0.0 };
                placed.push(instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap());
            }
        }
        git.root.set("Placeable List", Value::List(placed));
        std::fs::create_dir_all(dir.join("user/override")).unwrap();
        // `MG_ENV_CREATURE=row`: a creature of that appearance (appearance.2da
        // `ENVMAP`), its model made a sphere of the fully reflecting gray,
        // just west of the player.
        let creature_row =
            std::env::var("MG_ENV_CREATURE").ok().and_then(|r| r.parse::<u32>().ok());
        if let Some(row) = creature_row {
            let utc = ResKey::parse("nw_bat", ResType::UTC).unwrap();
            let mut c = Gff::read(&game.resman.get(&utc).unwrap()).unwrap().root;
            c.set("Appearance_Type", Value::Word(row as u16));
            let scripts: Vec<String> = c
                .fields
                .iter()
                .map(|f| f.label.to_string_lossy())
                .filter(|l| l.starts_with("Script"))
                .collect();
            for label in scripts {
                c.set(&label, Value::resref(ResRef::EMPTY));
            }
            let at = Placement { position: [17.0, 21.5, 0.0], rotation: 0.0 };
            git.root.set(
                "Creature List",
                Value::List(vec![instance(&placing, ResType::UTC, &c, at, &[]).unwrap()]),
            );
            let appearance = game.table("appearance").unwrap();
            let model = appearance.get(row as usize, "RACE").unwrap().to_ascii_lowercase();
            std::fs::write(
                dir.join(format!("user/override/{model}.mdl")),
                sphere(&model, "mgshinyc"),
            )
            .unwrap();
            std::fs::write(dir.join("user/override/mgshinyc.tga"), gray(0)).unwrap();
        }
        m.set_gff(git_key, &git).unwrap();
        std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
        // `MG_ENV_PAINT`: every environment-mapped mesh painted with the map
        // bound to it, laid out by its texture coordinates (the client and
        // Moonglow's game path both read this `inc_standard`): which map it
        // is, plain to see.
        if std::env::var_os("MG_ENV_PAINT").is_some() {
            let src = game.resman.get_named("inc_standard", ResType::SHD).unwrap();
            let src = String::from_utf8_lossy(&src).replace("\r\n", "\n").replace(
                "\tApplyDebugModeOutput(FragmentColor);\n}",
                "\tApplyDebugModeOutput(FragmentColor);\n#if SHADER_TYPE == 2 && ENVIRONMENT_MAP == 1\n\
                 \tFragmentColor = vec4(texture(texUnitEnv, vTexCoords.xy).rgb, 1.0);\n#endif\n}",
            );
            std::fs::write(dir.join("user/override/inc_standard.shd"), src).unwrap();
        }
        for &(row, alpha, txi) in &cards {
            if rows.contains(&row) {
                let model = model_of(row);
                let texture = format!("mgshiny{row}");
                let shape = if spheres { sphere(&model, &texture) } else { card(&model, &texture) };
                std::fs::write(dir.join(format!("user/override/{model}.mdl")), shape).unwrap();
                std::fs::write(dir.join(format!("user/override/{texture}.tga")), gray(alpha))
                    .unwrap();
                if txi {
                    std::fs::write(
                        dir.join(format!("user/override/{texture}.txi")),
                        "envmaptexture default\n",
                    )
                    .unwrap();
                }
            }
        }
        m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
        let client = client_screenshot(&dir, "MgScene");
        if let Some(c) = &client {
            save_png(c, &dir.join("client.png"));
        }
        let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
        let set = mg_area::tileset(&game, ResRef::from_str(tileset).unwrap()).ok();
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, set.as_ref());
        let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
        let mut scene =
            area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
        let camera = entry_camera(Vec3::new(20.0, 20.0, 0.0));
        let size = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
        eprintln!("{tileset}: the area's environment map {:?}", scene.env_map);
        off_and_on(&gpu, &game, &scene, &camera, size, client.as_ref(), &dir, "area_view");
        scene.env_map = None;
        off_and_on(&gpu, &game, &scene, &camera, size, client.as_ref(), &dir, "no_area_map");
    }
}

/// placeables.2da with a row added (the armoire's, not static) for
/// `model`, written to `over`; its number.
fn placeable_row(base: &GameData, over: &Path, model: &str) -> usize {
    let table = base.resman.get_named("placeables", ResType::TWODA).unwrap();
    let mut table = String::from_utf8_lossy(&table).into_owned();
    let header: Vec<&str> = table.lines().nth(2).unwrap().split_whitespace().collect();
    let column = |name: &str| header.iter().position(|c| *c == name).unwrap() + 1;
    let row_number = table.lines().count() - 3;
    let mut row: Vec<String> =
        table.lines().nth(3).unwrap().split_whitespace().map(str::to_owned).collect();
    row[0] = row_number.to_string();
    row[column("ModelName")] = model.into();
    row[column("Static")] = "0".into();
    if !table.ends_with('\n') {
        table.push('\n');
    }
    table += &(row.join(" ") + "\n");
    std::fs::write(over.join("placeables.2da"), table).unwrap();
    row_number
}

/// The cases of [`orientation_look`]: each cube's Bearing and visual
/// rotation (degrees: Bearing, RotateX, RotateY, RotateZ).
const ORIENTATIONS: [[f32; 4]; 10] = [
    [90.0, 0.0, 90.0, 0.0],
    [270.0, 0.0, 90.0, 0.0],
    [0.0, 0.0, 90.0, 90.0],
    [90.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [180.0, 0.0, 0.0, 0.0],
    [270.0, 0.0, 0.0, 0.0],
    [45.0, 0.0, 0.0, 0.0],
    [30.0, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 0.0],
];

/// A 2 m cube about its middle, 1 m over the ground, every face both ways
/// and every texture coordinate in 100..101 (which no game model has), so
/// [`ORIENTATION_SHADER`] knows it.
fn orientation_cube_mdl() -> String {
    let corners =
        |i: usize| Vec3::new([-1.0, 1.0][i & 1], [-1.0, 1.0][i >> 1 & 1], [0.0, 2.0][i >> 2]);
    // Each face's corners, in order round it.
    let faces =
        [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    let mut verts = String::new();
    let mut tris = String::new();
    for (f, face) in faces.iter().enumerate() {
        for &c in face {
            let p = corners(c);
            verts += &format!("    {} {} {}\n", p.x, p.y, p.z);
        }
        let b = f * 4;
        for [a, c, d] in [[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]] {
            tris += &format!("    {} {} {} 1 {a} {c} {d} 0\n", b + a, b + c, b + d);
        }
    }
    format!(
        "newmodel mg_cube\nsetsupermodel mg_cube NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom mg_cube\nnode dummy mg_cube\n  parent NULL\nendnode\n\
         node trimesh cube\n  parent mg_cube\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap mg_cube\n  \
         render 1\n  shadow 0\n  verts 24\n{verts}  tverts 4\n    100 100 0\n    101 100 0\n    \
         101 101 0\n    100 101 0\n  faces 24\n{tris}endnode\nendmodelgeom mg_cube\ndonemodel mg_cube\n"
    )
}

/// What `inc_standard.shd` gains for [`orientation_look`]: the model's
/// world matrix (`m_view_inv * m_mv`), handed from the vertex shader to
/// the fragment shader, which paints a fragment of the cube (texture
/// coordinates over 99) with one of its entries: the face's 4×4 cells, a
/// value each, red and green its 16 bits ([`debug_value`]'s), blue the
/// cell's number.
const ORIENTATION_SHADER: &str = r#"
varying highp vec4 vMgW0;
varying highp vec4 vMgW1;
varying highp vec4 vMgW2;
varying highp vec4 vMgW3;
"#;

/// The vertex shader's part of [`ORIENTATION_SHADER`].
const ORIENTATION_VERTEX: &str = r#"
	#if POSITION_VIEW == 1
		highp mat4 MgW = m_view_inv * m_mv;
		vMgW0 = MgW[0]; vMgW1 = MgW[1]; vMgW2 = MgW[2]; vMgW3 = MgW[3];
	#endif
"#;

/// The fragment shader's part of [`ORIENTATION_SHADER`]: cell `k`'s value,
/// in 0..1.
const ORIENTATION_FRAGMENT: &str = r#"
#if SHADER_TYPE == 2 && NO_TEXTURE_COORDS != 1 && NO_TEXTURE != 1
	if (vTexCoords.x > 99.0)
	{
		int k = int(clamp(fract(vTexCoords.x) * 4.0, 0.0, 3.0)) + 4 * int(clamp(fract(vTexCoords.y) * 4.0, 0.0, 3.0));
		float x = 0.0;
		if (k < 3) x = vMgW0[k] * 0.5 + 0.5;
		else if (k < 6) x = vMgW1[k - 3] * 0.5 + 0.5;
		else if (k < 9) x = vMgW2[k - 6] * 0.5 + 0.5;
		else if (k < 12) x = vMgW3[k - 9] / 64.0;
		else if (k == 12) x = atan(vMgW0.y, vMgW0.x) / 6.2831853 + 0.5;
		else if (k == 13) x = fract(degrees(atan(vMgW0.y, vMgW0.x)) + 360.0);
		else if (k == 14) x = length(vMgW0.xyz) / 4.0;
		else x = fract(degrees(atan(-vMgW1.x, vMgW1.y)) + 360.0);
		x = clamp(x, 0.0, 0.99999);
		FragmentColor = vec4(floor(x * 255.0) / 255.0, fract(x * 255.0), (float(k) + 0.5) / 32.0 + 0.5, 1.0);
	}
#endif
"#;

/// The game's `inc_standard.shd` with [`ORIENTATION_SHADER`] in it.
fn orientation_shader(game: &GameData) -> String {
    let src = game.resman.get_named("inc_standard", ResType::SHD).expect("inc_standard.shd");
    let mut src = String::from_utf8_lossy(&src).replace("\r\n", "\n");
    let vertex_end = "\t#if FOG == 1\n\t\tSetupFog();\n\t#endif\n}";
    let at = src.find(vertex_end).expect("the vertex shader's end");
    src.insert_str(at + vertex_end.len() - 1, ORIENTATION_VERTEX);
    let end = "\tApplyDebugModeOutput(FragmentColor);\n}";
    let at = src.rfind(end).expect("ApplyDebugModeOutput");
    src.insert_str(at + end.len() - 1, ORIENTATION_FRAGMENT);
    let first = src.find("#if SHADER_TYPE == 1").expect("the vertex shader");
    src.insert_str(first, ORIENTATION_SHADER);
    src
}

/// One cube's values, read from the client's picture: the 3×4 world
/// matrix (columns, as GLSL's), its local X's heading (degrees) and that
/// heading's turn off the nearest quarter (degrees), and its length.
#[derive(Debug, Default)]
struct ReadMatrix {
    cols: [[f32; 3]; 4],
    heading: f32,
    scale: f32,
    /// The heading of its local Y less 90°.
    heading_y: f32,
}

/// The cubes [`ORIENTATION_FRAGMENT`] painted in `img`, each as many of its
/// cells' values as it shows (the median of each cell's pixels).
fn read_matrices(img: &Rgba) -> Vec<ReadMatrix> {
    let (w, h) = (img.width as usize, img.height as usize);
    let cell = |i: usize| -> Option<usize> {
        let b = img.data[i * 4 + 2] as f32 / 255.0;
        let k = ((b - 0.5) * 32.0 - 0.5).round();
        (b >= 0.49 && (0.0..16.0).contains(&k) && ((k + 0.5) / 32.0 + 0.5 - b).abs() < 0.003)
            .then_some(k as usize)
    };
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for start in 0..w * h {
        if seen[start] || cell(start).is_none() {
            continue;
        }
        // The cube's pixels: those of cells joined to it.
        let mut values: Vec<Vec<f32>> = vec![Vec::new(); 16];
        let mut todo = vec![start];
        seen[start] = true;
        while let Some(i) = todo.pop() {
            let k = cell(i).unwrap();
            values[k].push(img.data[i * 4] as f32 / 255.0 + img.data[i * 4 + 1] as f32 / 65025.0);
            let (x, y) = (i % w, i / w);
            for (dx, dy) in
                [(-2i64, 0i64), (2, 0), (0, -2), (0, 2), (-1, 0), (1, 0), (0, -1), (0, 1)]
            {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                    continue;
                }
                let j = ny as usize * w + nx as usize;
                if !seen[j] && cell(j).is_some() {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
        if values.iter().map(Vec::len).sum::<usize>() < 50 {
            continue;
        }
        let median = |k: usize| {
            let mut v = values[k].clone();
            v.sort_by(f32::total_cmp);
            v.get(v.len() / 2).copied().unwrap_or(f32::NAN)
        };
        let mut m = ReadMatrix::default();
        for (c, col) in m.cols.iter_mut().take(3).enumerate() {
            *col = std::array::from_fn(|r| median(c * 3 + r) * 2.0 - 1.0);
        }
        m.cols[3] = std::array::from_fn(|c| median(9 + c) * 64.0);
        // The heading's whole degrees from cell 12, its fraction from 13.
        let fine = |coarse: f32, fraction: f32| {
            let whole = (coarse - fraction).round();
            (whole + fraction + 180.0).rem_euclid(360.0) - 180.0
        };
        let coarse = (median(12) - 0.5) * 360.0;
        m.heading = fine(coarse, median(13));
        m.heading_y = fine(coarse, median(15));
        m.scale = median(14) * 4.0;
        out.push(m);
    }
    out
}

/// Exploration (issue 65): how the client turns a placeable by its
/// Bearing and its visual transform, read from its world matrix. A cube
/// of [`orientation_cube_mdl`] (placeables.2da row added, not static) for
/// each case of [`ORIENTATIONS`] (`MG_ORIENTATIONS`: others, `b,x,y,z`
/// with `;` between; up to 20), 3.5 m apart about the player, seen from above; the client draws
/// each with [`ORIENTATION_SHADER`] and the values read back from its
/// picture are printed beside Moonglow's matrix (`model_transform`) and
/// the server's `GetFacing`. Pictures and logs go to
/// `target/test-output/client_orientation/`.
#[test]
#[ignore]
fn orientation_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("client_orientation");
    let over = dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    std::fs::write(over.join("mg_cube.mdl"), orientation_cube_mdl()).unwrap();
    // (Opaque white: nothing of it is cut.)
    let mut tga = vec![0u8, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0, 32, 8];
    tga.extend([255u8; 64]);
    std::fs::write(over.join("mg_cube.tga"), tga).unwrap();
    std::fs::write(over.join("inc_standard.shd"), orientation_shader(&base)).unwrap();
    let row_number = placeable_row(&base, &over, "mg_cube");
    // `MG_KIND=door`: generic doors of the cube instead (a genericdoors.2da
    // row added).
    let doors = std::env::var("MG_KIND").is_ok_and(|k| k == "door");
    let table = base.resman.get_named("genericdoors", ResType::TWODA).unwrap();
    let mut table = String::from_utf8_lossy(&table).into_owned();
    let header: Vec<&str> = table.lines().nth(2).unwrap().split_whitespace().collect();
    let model_col = header.iter().position(|c| *c == "ModelName").unwrap() + 1;
    let door_row = table.lines().count() - 3;
    let mut row: Vec<String> =
        table.lines().nth(3).unwrap().split_whitespace().map(str::to_owned).collect();
    row[0] = door_row.to_string();
    row[model_col] = "mg_door".into();
    if !table.ends_with('\n') {
        table.push('\n');
    }
    table += &(row.join(" ") + "\n");
    std::fs::write(over.join("genericdoors.2da"), table).unwrap();
    // The game's first generic door (`t_door01`, with its animations and
    // walkmesh hooks, which a door needs to be drawn) as `mg_door`, its
    // texture coordinates moved by 100 so that the shader knows it.
    if doors {
        let mdl = base.resman.get_named("t_door01", ResType::MDL).unwrap();
        let text = mg_mdl::decompile(&mdl).unwrap();
        let mut out = String::new();
        let mut tverts = 0usize;
        for line in text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if tverts > 0 && words.len() >= 2 {
                let u: f32 = words[0].parse().unwrap();
                let v: f32 = words[1].parse().unwrap();
                out += &format!("    {} {} 0\n", u + 100.0, v + 100.0);
                tverts -= 1;
                continue;
            }
            if words.first() == Some(&"tverts") {
                tverts = words[1].parse().unwrap();
            }
            out += line;
            out.push('\n');
        }
        let out = out.replace("T_Door01", "mg_door").replace("t_door01", "mg_door");
        std::fs::write(over.join("mg_door.mdl"), out).unwrap();
    }

    let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    // (`MG_BRIGHT=1`: lit, to see what is drawn besides the cubes.)
    let lit = if std::env::var_os("MG_BRIGHT").is_some() { 0x808080 } else { 0 };
    let light = Lighting { ambient: lit, diffuse: lit, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
    let enter = enter_with_camera("22.0", "1.0");
    let enter: String =
        enter.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    let facings = r#"
    object o = GetFirstObjectInArea(GetAreaFromLocation(start));
    while (GetIsObjectValid(o))
    {
        if (GetStringLeft(GetTag(o), 4) == "MG_C")
        {
            vector q = GetPosition(o);
            Log("MG_FACING " + GetTag(o) + " " + FloatToString(GetFacing(o), 0, 9) + " at "
                + FloatToString(q.x, 0, 4) + " " + FloatToString(q.y, 0, 4));
        }
        o = GetNextObjectInArea(GetAreaFromLocation(start));
    }
"#;
    let enter =
        enter.replacen("    DelayCommand(4.0", &format!("{facings}    DelayCommand(4.0"), 1);
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let cases: Vec<[f32; 4]> = match std::env::var("MG_ORIENTATIONS") {
        Ok(list) => list
            .split(';')
            .map(|c| {
                let v: Vec<f32> = c.split(',').map(|v| v.trim().parse().unwrap()).collect();
                std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
            })
            .collect(),
        Err(_) => ORIENTATIONS.to_vec(),
    };
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    // (`MG_KIND=creature` or `item`: a badger or a longsword, for the
    // angle shim alone: they are not cubes.)
    let other = std::env::var("MG_KIND").ok().filter(|k| k == "creature" || k == "item");
    let (kind, blueprint, list) = match other.as_deref() {
        Some("creature") => (ResType::UTC, "nw_badger", "Creature List"),
        Some(_) => (ResType::UTI, "nw_wswls001", "List"),
        None if doors => (ResType::UTD, "nw_door_ttr_01", "Door List"),
        None => (ResType::UTP, "plc_armoire", "Placeable List"),
    };
    let bp = Gff::read(&game.resman.get_named(blueprint, kind).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let mut placed = Vec::new();
    for (i, [bearing, rx, ry, rz]) in cases.iter().copied().enumerate() {
        let position = [13.0 + 3.5 * (i % 5) as f32, 15.5 + 3.5 * (i / 5) as f32, 0.0];
        let at = Placement { position, rotation: bearing.to_radians() };
        let mut p = instance(&placing, kind, &bp.root, at, &[]).unwrap();
        if other.is_some() {
        } else if doors {
            p.set("Appearance", Value::Dword(0));
            p.set("GenericType", Value::Byte(door_row as u8));
        } else {
            p.set("Appearance", Value::Dword(row_number as u32));
            p.set("Static", Value::Byte(0));
        }
        p.set("Tag", Value::String(format!("MG_C{i}").into()));
        let v = mg_area::VisualTransform { rotate: Vec3::new(rx, ry, rz), ..Default::default() };
        if !v.is_identity() {
            p.set("VisTransformList", mg_area::edit::visual_transform_list(v));
        }
        placed.push(p);
    }
    git.root.set(list, Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let Some(client) = client_screenshot(&dir, "MgScene") else {
        panic!("the client did not reach the scene (see {})", dir.display());
    };
    save_png(&client, &dir.join("client.png"));
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    for line in log.lines().filter(|l| l.contains("MG_FACING")) {
        eprintln!("server: {line}");
    }
    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    let read = read_matrices(&client);
    for (i, case) in cases.iter().enumerate() {
        let ours = model
            .objects
            .iter()
            .find(|o| o.index == i && o.kind.list() == list)
            .map_or(Mat4::IDENTITY, |o| o.model_transform());
        let at = ours.w_axis.truncate();
        // (The nearest: a door's meshes stand off its middle.)
        let found = read
            .iter()
            .filter(|r| Vec3::from(r.cols[3]).truncate().distance(at.truncate()) < 1.7)
            .min_by(|a, b| {
                let d = |r: &&ReadMatrix| Vec3::from(r.cols[3]).distance(at);
                d(a).total_cmp(&d(b))
            });
        eprintln!("case {i} {case:?}: moonglow {:?}", ours.to_cols_array_2d());
        match found {
            Some(r) => {
                let x = Vec3::from(r.cols[0]);
                let off = x.angle_between(ours.x_axis.truncate()).to_degrees();
                let bearing = (case[0] + 180.0).rem_euclid(360.0) - 180.0;
                eprintln!(
                    "  client {:?}\n  heading {:.5}° (Y {:.5}°), bearing less it {:.5}°, scale {:.4}; local X {off:.5}° from ours",
                    r.cols,
                    r.heading,
                    r.heading_y,
                    bearing - r.heading,
                    r.scale
                );
            }
            None => eprintln!("  client: not read"),
        }
    }
    eprintln!("{} cubes read; {}", read.len(), dir.display());
}

/// Issue 65's panel: a 5 m square lying flat (`x`, `y` from −2.5 to
/// 2.5, 1 cm up), seen from both sides, textured `mg_panel`.
fn panel_mdl() -> String {
    "newmodel mg_panel\nsetsupermodel mg_panel NULL\nclassification character\n\
     setanimationscale 1\nbeginmodelgeom mg_panel\nnode dummy mg_panel\n  parent NULL\nendnode\n\
     node trimesh panel\n  parent mg_panel\n  position 0 0 0\n  orientation 0 0 0 0\n  \
     ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap mg_panel\n  \
     render 1\n  shadow 0\n  verts 4\n    -2.5 -2.5 0.01\n    2.5 -2.5 0.01\n    \
     2.5 2.5 0.01\n    -2.5 2.5 0.01\n  tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    \
     0 1 0\n  faces 4\n    0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\n    0 2 1 1 0 2 1 0\n    \
     0 3 2 1 0 3 2 0\nendnode\nendmodelgeom mg_panel\ndonemodel mg_panel\n"
        .into()
}

/// Exploration (issue 65): two of [`panel_mdl`]'s panels stood up as a
/// wall by their visual transform (Y Rotation 90°, Translate Z 2) and
/// placed end to end along Y, their seam where the player stands, in the
/// client and in Moonglow's area view (Shaders off and on), a bright
/// area behind dark panels. `MG_PANELS`: their Bearing and rotations
/// (`b,x,y,z`; the issue's first case, `90,0,90,0`, by default; its
/// second is `0,0,90,90`). `MG_CLIENT_CAMERA` the client's camera as
/// nwscript, `MG_CAMERA` Moonglow's (`facing,distance,pitch`). The
/// pictures go to `target/test-output/client_panels/`.
#[test]
#[ignore]
fn panels_look() {
    use mg_module::instances::{Placement, Placing, instance};
    let root = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("skipped: no GPU");
        return;
    };
    let dir = scratch_dir("client_panels");
    let over = dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    std::fs::write(over.join("mg_panel.mdl"), panel_mdl()).unwrap();
    // (Dark gray, opaque.)
    let mut tga = vec![0u8, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0, 32, 8];
    tga.extend([40u8, 40, 40, 255].repeat(16));
    std::fs::write(over.join("mg_panel.tga"), tga).unwrap();
    let row_number = placeable_row(&base, &over, "mg_panel");
    let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    let light = Lighting { ambient: 0xFFFFFF, diffuse: 0xFFFFFF, main_light: 0, only_tile: None };
    let (mut m, are) = build_module(&game, &dir, light);
    std::fs::write(dir.join("user/settings.tml"), SETTINGS).unwrap();
    let enter: String =
        ENTER.lines().filter(|l| !l.contains("CreateObject")).collect::<Vec<_>>().join("\n");
    let client_camera = std::env::var("MG_CLIENT_CAMERA").unwrap_or_else(|_| {
        "DelayCommand(1.0, AssignCommand(pc, SetCameraFacing(30.0, 3.0, 80.0, \
         CAMERA_TRANSITION_TYPE_SNAP)));"
            .into()
    });
    let enter = enter.replace(
        "AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP));",
        &client_camera,
    );
    m.set(ResKey::parse("mg_enter", ResType::NCS).unwrap(), compile(&dir, "mg_enter", &enter));
    let case: Vec<f32> = std::env::var("MG_PANELS")
        .unwrap_or_else(|_| "90,0,90,0".into())
        .split(',')
        .map(|v| v.trim().parse().unwrap())
        .collect();
    let git_key = *m.keys_of(ResType::GIT).next().unwrap();
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let bp = Gff::read(&game.resman.get_named("plc_armoire", ResType::UTP).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let mut placed = Vec::new();
    for y in [17.5f32, 22.5] {
        let at = Placement { position: [20.0, y, 0.0], rotation: case[0].to_radians() };
        let mut p = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
        p.set("Appearance", Value::Dword(row_number as u32));
        p.set("Static", Value::Byte(0));
        let v = mg_area::VisualTransform {
            rotate: Vec3::new(case[1], case[2], case[3]),
            translate: Vec3::new(0.0, 0.0, 2.0),
            ..Default::default()
        };
        p.set("VisTransformList", mg_area::edit::visual_transform_list(v));
        placed.push(p);
    }
    git.root.set("Placeable List", Value::List(placed));
    m.set_gff(git_key, &git).unwrap();
    m.save_as(&ModuleLocation::Archive(dir.join("user/modules/MgScene.mod"))).unwrap();
    let client = client_screenshot(&dir, "MgScene");
    if let Some(c) = &client {
        save_png(c, &dir.join("client.png"));
    }
    let model = mg_area::AreaModel::read(
        &game,
        &are.root,
        &git.root,
        mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok().as_ref(),
    );
    let area_scene = mg_area::AreaScene::new(&gpu, &game, &model);
    let scene =
        area_scene.scene(&model, &mg_area::View { fog: false, ..mg_area::View::of(&model) });
    let [facing, distance, pitch] = camera_override().unwrap_or([30.0, 3.0, 80.0]);
    let camera = client_view(Vec3::new(20.0, 20.0, 0.0), facing, (distance, pitch));
    let (w, h) = client.as_ref().map_or((1280, 800), |c| (c.width, c.height));
    off_and_on(&gpu, &game, &scene, &camera, (w, h), client.as_ref(), &dir, "moonglow");
    eprintln!("{}: client {}", dir.display(), client.is_some());
}
