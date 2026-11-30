//! A fill ([`mg_render::Scene::fills`]) over the stock game's areas, with
//! the game's shaders on and off, at 1, 4 and 8 samples, on a Unorm and an
//! sRGB target: at the fill's pixels the picture is the picture without it
//! blended with the fill's color at its alpha, and everywhere the fill
//! does not touch it is the picture without it.
//!
//! The scenes: Prelude's first area (ground, a hall's meshes, particles
//! that fade where they meet them) and Chapter 1's peninsula and its far
//! quarry (outdoor ground with shiny water, particles), each as the area
//! editor first shows it: by day and by night, fog on and off. The fill is
//! drawn over the whole area and over its middle half, retail's blue at
//! its alpha.
//!
//! Three pictures are drawn for each setting: the area without the fill,
//! with it, and with a fill of the same shape in opaque magenta, which
//! tells where the fill's pixels are (those it covers wholly, and those at
//! its edges or lying under a nearer mesh's edge, which a multisampled
//! picture mixes: there the result lies between the two). The area without
//! the fill is drawn twice, and pixels that differ between the two draws
//! are left out and counted. Stock install only (no haks).
//!
//! An sRGB target blends in linear light, with the fill's color taken as
//! linear (the hardware decodes the picture, blends, and encodes): the fill
//! is checked against that blend there, against the plain one on a Unorm
//! target, which is what the area view and every picture use (the app's
//! targets are never sRGB: `present.rs`).
//!
//! A report goes to stderr (`--nocapture`) and the pictures of one setting
//! to `target/test-output/fills_game_shaders/`.

use std::sync::Arc;

use glam::Vec3;
use mg_area::{AreaModel, AreaScene, View, overview};
use mg_core::{ResRef, ResType};
use mg_gff::Gff;
use mg_image::Rgba;
use mg_module::Module;
use mg_render::{Camera, Fill, Gpu, Renderer, Scene, Targets};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_testkit::corpus;

/// Retail's transition floor: about (4, 7, 230) at 0.28.
const COLOR: [f32; 3] = [4.0 / 255.0, 7.0 / 255.0, 230.0 / 255.0];
/// The alpha the scene's fill is drawn with, and the alpha the picture is
/// checked against.
const DRAWN_ALPHA: f32 = 0.28;
const EXPECTED_ALPHA: f32 = 0.28;
/// The opaque fill that finds the fill's pixels.
const PROBE: [u8; 3] = [255, 0, 255];
/// What a blended channel may be from the formula's, in steps of 255
/// (8-bit blends round, and a multisampled picture is a mean of them).
const TOLERANCE: f32 = 2.0;
const SIZE: (u32, u32) = (480, 300);

struct Case {
    name: &'static str,
    module: &'static str,
    area: &'static str,
    night: bool,
    fog: bool,
}

const CASES: [Case; 6] = [
    Case { name: "hall, day", module: "Prelude.nwm", area: "m0q1a", night: false, fog: false },
    Case { name: "hall, night, fog", module: "Prelude.nwm", area: "m0q1a", night: true, fog: true },
    Case {
        name: "peninsula, day",
        module: "Chapter1.nwm",
        area: "thepeninsula",
        night: false,
        fog: false,
    },
    Case {
        name: "peninsula, night, fog",
        module: "Chapter1.nwm",
        area: "thepeninsula",
        night: true,
        fog: true,
    },
    Case {
        name: "quarry, day, fog",
        module: "Chapter1.nwm",
        area: "map_m1q4e",
        night: false,
        fog: true,
    },
    Case {
        name: "quarry, night",
        module: "Chapter1.nwm",
        area: "map_m1q4e",
        night: true,
        fog: false,
    },
];

/// A stock area loaded, its scene made, and the camera that looks at it.
struct Loaded {
    case: &'static Case,
    scene: Scene,
    camera: Camera,
    /// The area's size in metres.
    size: (f32, f32),
}

fn load(gpu: &Gpu, root: &std::path::Path, case: &'static Case) -> Option<Loaded> {
    let path = root.join("data/nwm").join(case.module);
    if !path.is_file() {
        eprintln!("skipped {}: no {}", case.name, path.display());
        return None;
    }
    let install = GameInstall::new(root, None, "en");
    let m = Module::open(&path).unwrap();
    let mut game = GameData::open(&install).unwrap();
    let (missing, wrong) = m.stack_onto(&mut game.resman, &install);
    assert!(missing.is_empty() && wrong.is_none(), "{missing:?} {wrong:?}");
    let area = ResRef::from_str(case.area).unwrap();
    let gff = |t| Gff::read(&game.resman.get(&ResKey::new(area, t)).unwrap()).unwrap();
    let (are, git) = (gff(ResType::ARE), gff(ResType::GIT));
    let tileset = are.root.resref("Tileset").and_then(|r| mg_area::tileset(&game, r).ok());
    let model = AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
    let loaded = AreaScene::new(gpu, &game, &model);
    let view = View { fog: case.fog, night: case.night, ..View::of(&model) };
    let camera = overview(&model);
    let mut scene = loaded.scene(&model, &view);
    // (The particles, 30 frames from their start.)
    let mut sims = std::collections::HashMap::new();
    for _ in 0..30 {
        scene.particles = loaded.particles(&model, &view, &mut sims, 1.0 / 30.0, camera.view());
    }
    Some(Loaded { case, scene, camera, size: model.size() })
}

/// What the stock game's files are, for the renderer's assets.
fn resman(root: &std::path::Path) -> mg_resman::ResMan {
    mg_testkit::shared_resman(&GameInstall::new(root, None, "en")).unwrap()
}

#[derive(Default, Debug)]
struct Stats {
    /// Pixels the fill covers wholly, and the largest channel error from
    /// the blend's formula.
    interior: usize,
    interior_error: f32,
    /// The same against the blend made in linear light (what an sRGB
    /// target does in hardware).
    interior_linear_error: f32,
    /// Pixels at the fill's edges, and those that moved by more than the
    /// alpha of the range.
    edge: usize,
    edge_outside: usize,
    /// Pixels the fill does not touch, those of them that differ from the
    /// picture without it, and the pixels left out as unstable.
    outside: usize,
    outside_changed: usize,
    unstable: usize,
    /// Of the interior, the pixels on shiny water (where the game's water
    /// and Moonglow's own differ), and the largest error among them.
    water: usize,
    water_error: f32,
}

fn decode(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn encode(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    255.0 * if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// Compares the pictures: `bare` and `bare_again` (no fill), `with` (the
/// fill), `probe` (the opaque one), `dry` (the game's water off, to find
/// the water; `None` where the shaders are off).
fn compare(
    bare: &Rgba,
    bare_again: &Rgba,
    with: &Rgba,
    probe: &Rgba,
    dry: Option<&Rgba>,
    srgb: bool,
) -> Stats {
    let mut s = Stats::default();
    // (Edge pixels: a channel moves by no more than the alpha of the range,
    // in linear light on an sRGB target, whose encoding steepens it.)
    let reach = if srgb { encode(EXPECTED_ALPHA) } else { EXPECTED_ALPHA * 255.0 };
    for i in 0..bare.data.len() / 4 {
        fn at(img: &Rgba, i: usize) -> &[u8] {
            &img.data[i * 4..i * 4 + 3]
        }
        let (b, w, p) = (at(bare, i), at(with, i), at(probe, i));
        if b != at(bare_again, i) {
            s.unstable += 1;
            continue;
        }
        if p == b {
            s.outside += 1;
            if w != b {
                s.outside_changed += 1;
            }
        } else if p == PROBE {
            s.interior += 1;
            let mut err = 0f32;
            let mut linear = 0f32;
            for c in 0..3 {
                let want =
                    f32::from(b[c]) * (1.0 - EXPECTED_ALPHA) + COLOR[c] * 255.0 * EXPECTED_ALPHA;
                err = err.max((f32::from(w[c]) - want).abs());
                let lin = decode(b[c]) * (1.0 - EXPECTED_ALPHA) + COLOR[c] * EXPECTED_ALPHA;
                linear = linear.max((f32::from(w[c]) - encode(lin)).abs());
            }
            s.interior_error = s.interior_error.max(err);
            s.interior_linear_error = s.interior_linear_error.max(linear);
            if dry.is_some_and(|d| at(d, i) != b) {
                s.water += 1;
                s.water_error = s.water_error.max(if srgb { linear } else { err });
            }
        } else {
            s.edge += 1;
            // However the samples at an edge mix, the fill moves no channel
            // by more than its alpha of the whole range.
            let outside =
                (0..3).any(|c| (f32::from(w[c]) - f32::from(b[c])).abs() > reach + TOLERANCE);
            if outside {
                s.edge_outside += 1;
            }
        }
    }
    s
}

fn fill_square(loaded: &Loaded, whole: bool) -> Arc<[[Vec3; 3]]> {
    let (w, h) = loaded.size;
    let (x, y) = if whole { (0.0, 0.0) } else { (w / 4.0, h / 4.0) };
    let (x1, y1) = (w - x, h - y);
    Fill::fan(&[
        Vec3::new(x, y, 0.0),
        Vec3::new(x1, y, 0.0),
        Vec3::new(x1, y1, 0.0),
        Vec3::new(x, y1, 0.0),
    ])
}

fn png(img: &Rgba, path: &std::path::Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header().unwrap().write_image_data(&img.data).unwrap();
}

#[test]
fn a_fill_over_the_stock_areas_is_the_blend_with_the_game_shaders_on_and_off() {
    let root = corpus!();
    let Some(gpu) = mg_testkit::gpu::open(Gpu::headless) else { return };
    let adapter = mg_render::headless_adapter().expect("the device's adapter");
    let info = gpu.device.adapter_info();
    eprintln!("adapter: {} ({:?}, {:?})", info.name, info.backend, info.device_type);
    let loaded: Vec<Loaded> = CASES.iter().filter_map(|case| load(&gpu, &root, case)).collect();
    if loaded.is_empty() {
        eprintln!("skipped: none of the stock modules is in the install");
        return;
    }
    let assets = resman(&root);
    let out = mg_testkit::output_dir("fills_game_shaders");
    let mut report = String::new();
    let mut failures = Vec::new();
    let mut counts = (0usize, 0usize, 0usize);
    let mut late_copies = (0usize, 0usize);
    let mut water_seen = 0usize;
    for srgb in [false, true] {
        let format = if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        for shaders in [false, true] {
            let offered = gpu.sample_counts(&adapter, format);
            for samples in [1u32, 4, 8].into_iter().filter(|n| offered.contains(n)) {
                let mut r = Renderer::new(&gpu, format, samples);
                r.game_shaders = shaders;
                let shoot = |r: &mut Renderer, scene: &Scene, camera: &Camera| {
                    let targets = Targets::new(&gpu, format, samples, SIZE.0, SIZE.1);
                    r.render_targets(&gpu, &assets, scene, camera, &targets);
                    let copied = r.kept_for(&targets).is_some_and(|k| k.copies);
                    r.let_go_of(&targets);
                    (gpu.read_rgba(&targets.color), copied)
                };
                for l in &loaded {
                    let (bare, copied) = shoot(&mut r, &l.scene, &l.camera);
                    let (bare_again, _) = shoot(&mut r, &l.scene, &l.camera);
                    assert!(r.game_shader_failures().is_empty(), "{:?}", r.game_shader_failures());
                    let dry = shaders.then(|| {
                        r.game_water = false;
                        let (dry, _) = shoot(&mut r, &l.scene, &l.camera);
                        r.game_water = true;
                        dry
                    });
                    for whole in [true, false] {
                        let triangles = fill_square(l, whole);
                        let scene = |color: [f32; 4]| Scene {
                            fills: vec![Fill { triangles: triangles.clone(), color }],
                            ..l.scene.clone()
                        };
                        let c = COLOR;
                        let (with, _) =
                            shoot(&mut r, &scene([c[0], c[1], c[2], DRAWN_ALPHA]), &l.camera);
                        let probe_color =
                            [f32::from(PROBE[0]) / 255.0, 0.0, f32::from(PROBE[2]) / 255.0, 1.0];
                        let (probe, _) = shoot(&mut r, &scene(probe_color), &l.camera);
                        let s = compare(&bare, &bare_again, &with, &probe, dry.as_ref(), srgb);
                        let what = format!(
                            "{} fill, {}, shaders {}, {samples}x, {}",
                            if whole { "whole" } else { "middle" },
                            l.case.name,
                            if shaders { "on" } else { "off" },
                            if srgb { "sRGB" } else { "Unorm" },
                        );
                        report += &format!(
                            "{what}: interior {} px (max error {:.2}{}), edge {} px ({} moved by more \
                             than the alpha), outside {} px ({} changed), unstable {} px, on water {} \
                             px (max error {:.2}), late pass copied {}\n",
                            s.interior,
                            s.interior_error,
                            if srgb {
                                format!("; against the linear blend {:.2}", s.interior_linear_error)
                            } else {
                                String::new()
                            },
                            s.edge,
                            s.edge_outside,
                            s.outside,
                            s.outside_changed,
                            s.unstable,
                            s.water,
                            s.water_error,
                            copied,
                        );
                        counts.0 += s.interior;
                        counts.1 += s.edge;
                        counts.2 += s.outside;
                        water_seen += s.water;
                        if shaders {
                            late_copies.0 += 1;
                            late_copies.1 += usize::from(copied);
                        }
                        // The formula's: gamma-space blend on a Unorm target,
                        // linear on an sRGB one (the hardware's).
                        let error = if srgb { s.interior_linear_error } else { s.interior_error };
                        if s.interior < 100 {
                            failures.push(format!("{what}: only {} interior pixels", s.interior));
                        }
                        if error > TOLERANCE {
                            failures.push(format!("{what}: interior error {error:.2}"));
                        }
                        if s.edge_outside > 0 {
                            failures.push(format!(
                                "{what}: {} edge pixels moved by more than the alpha",
                                s.edge_outside
                            ));
                        }
                        if s.outside_changed > 0 {
                            failures.push(format!("{what}: {} outside changed", s.outside_changed));
                        }
                        if whole && samples == 4 && !srgb {
                            let stem = format!(
                                "{}_{}_{}",
                                l.case.area,
                                if shaders { "on" } else { "off" },
                                if l.case.night { "night" } else { "day" }
                            );
                            png(&bare, &out.join(format!("{stem}_bare.png")));
                            png(&with, &out.join(format!("{stem}_fill.png")));
                        }
                    }
                }
            }
        }
    }
    eprintln!("{report}");
    eprintln!(
        "checked: {} interior, {} edge and {} outside pixels; fill pixels on water {}; of {} \
         game-shader settings, {} had the framebuffer copy a late pass reads",
        counts.0, counts.1, counts.2, water_seen, late_copies.0, late_copies.1
    );
    assert!(failures.is_empty(), "{} settings failed:\n{}", failures.len(), failures.join("\n"));
}
