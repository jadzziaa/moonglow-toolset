//! The renderer on a GPU (skipped without one): the lighting formula
//! against a CPU evaluation of the same equations, and game models drawn
//! offscreen (written to `target/test-output/render/` to look at).

use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_mdl::{Face, Mesh, Model, Node, NodeKind};
use mg_render::{
    AreaLight, BoxCopy, BoxStroke, Camera, DEPTH_FORMAT, Fill, Gpu, GpuModel, Instance, LineCopy,
    LineShape, NoAssets, Outline, PointLight, Renderer, Scene, Targets,
};

#[path = "render/frame_data.rs"]
mod frame_data;
#[path = "render/scene_controls.rs"]
mod scene_controls;
#[path = "render/shared_textures.rs"]
mod shared_textures;

fn shared_gpu() -> Option<Gpu> {
    static BASE: std::sync::OnceLock<Option<Gpu>> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU adapter");
        }
        g
    });
    base.as_ref().map(Gpu::fresh)
}

fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    shared_gpu()
}

/// A device on the adapter asked for by name: the default choice is
/// [`mg_render::headless_adapter`]'s, the whole name of it names it, and a
/// name of none is an error that opens no device and says what there is.
#[test]
fn a_device_is_made_on_the_adapter_named() {
    use mg_render::backend::AdapterChoice;
    mg_testkit::gpu::hold();
    let Some(adapter) = mg_render::headless_adapter() else {
        eprintln!("skipped: no GPU adapter");
        return;
    };
    let info = adapter.get_info();
    let default = mg_render::headless_adapter_on(&AdapterChoice::default()).unwrap().get_info();
    assert_eq!(default, info);
    let named = AdapterChoice::named(info.name.to_uppercase());
    let on = mg_render::headless_adapter_on(&named).unwrap().get_info();
    assert_eq!(on, info);
    Gpu::headless_on(&named).expect("a device on it");
    let none = AdapterChoice::named("no adapter is called this");
    let e = Gpu::headless_on(&none).expect_err("no device");
    assert!(e.contains("no adapter is called this") && e.contains(&info.name), "{e}");
}

/// The samples a pixel the 3D views can be drawn with on the test's
/// device (Options › Area › Anti-aliasing): one, two and four where the
/// adapter takes them for every target.
fn sample_counts(gpu: &Gpu) -> Vec<u32> {
    let adapter = mg_render::headless_adapter().expect("the device's adapter");
    gpu.sample_counts(&adapter, wgpu::TextureFormat::Rgba8Unorm)
}

/// Of `pixels`, those whose four neighbours are among them too: a mesh's
/// pixels it covers whole, not those of its edge, which hold the picture
/// behind it in the share of their samples it leaves (8 samples catch an
/// edge in pixels 4 miss).
fn covered_whole(pixels: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let set: std::collections::HashSet<_> = pixels.iter().copied().collect();
    let has = |x: u32, y: u32, dx: i32, dy: i32| {
        set.contains(&(x.wrapping_add_signed(dx), y.wrapping_add_signed(dy)))
    };
    pixels
        .iter()
        .copied()
        .filter(|&(x, y)| {
            [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().all(|&(dx, dy)| has(x, y, dx, dy))
        })
        .collect()
}

struct Unfail;
impl Drop for Unfail {
    fn drop(&mut self) {
        mg_render::guard::fail_program(None);
        mg_render::guard::blank_draws(false);
    }
}

/// A 2×2 quad on the ground, facing up, untextured.
fn quad() -> Model {
    let mesh = Mesh {
        diffuse: [1.0; 3],
        ambient: [1.0; 3],
        render: true,
        vertices: vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        uvs: [vec![[0.0, 0.0]; 4], vec![], vec![], vec![]],
        faces: vec![
            Face { vertices: [0, 1, 2], material: 0 },
            Face { vertices: [0, 2, 3], material: 0 },
        ],
        source: vec![0, 1, 2, 3],
        ..Default::default()
    };
    let mut root = Node::new("quad", NodeKind::Dummy);
    root.children = vec![1];
    let mut m = Node::new("plane", NodeKind::Mesh(Box::new(mesh)));
    m.parent = Some(0);
    Model { name: "quad".into(), animation_scale: 1.0, nodes: vec![root, m], ..Default::default() }
}

/// The meshes' chunks grow as large as all before them together, but no
/// larger than half a million vertices (and their indices' chunks, eight
/// million indices): what lies unused in them stays under one chunk of
/// the largest of each (an area's last chunk held up to 184 MB of room).
/// And what a dropped model held is given back.
/// `Renderer::for_view` sets what the area view sets in the window (it
/// calls `set_for_view(background)`): the game's programs made in the
/// background, textures and volumes apart; a test's frames
/// (`set_for_view(false)`) the programs alone; `Renderer::new` none, and
/// the creatures uncapped by both.
#[test]
fn a_view_renderer_is_what_the_area_view_sets() {
    let Some(gpu) = gpu() else { return };
    let flags = |r: &Renderer| {
        (r.game_background, r.textures_apart, r.volumes_apart, r.cap_creature_light_shadows)
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    assert_eq!(flags(&Renderer::for_view(&gpu, format, 4)), (true, true, true, false));
    let mut r = Renderer::new(&gpu, format, 4);
    assert_eq!(flags(&r), (false, false, false, false));
    r.set_for_view(false);
    assert_eq!(flags(&r), (true, false, false, false));
    r.set_for_view(true);
    assert_eq!(flags(&r), (true, true, true, false));
}

#[test]
fn the_meshes_chunks_hold_little_room() {
    let Some(gpu) = gpu() else { return };
    let before = gpu.mesh_memory();
    let mesh = |n: usize| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.vertices = (0..n).map(|i| [i as f32 * 1e-3, 0.0, 0.0]).collect();
        mesh.normals = vec![[0.0, 0.0, 1.0]; n];
        mesh.uvs[0] = vec![[0.0, 0.0]; n];
        mesh.source = (0..n as u32).collect();
        mesh.faces = (0..n as u32 / 3)
            .map(|k| Face { vertices: [3 * k, 3 * k + 1, 3 * k + 2], material: 0 })
            .collect();
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    // Nine of 100,000 vertices: chunks of 100k, 100k, 200k and 400k hold
    // eight; the ninth's was 800k.
    let models: Vec<_> = (0..9).map(|_| mesh(99_999)).collect();
    let m = gpu.mesh_memory();
    let (held, used) = (m.held - before.held, m.used - before.used);
    // (A vertex, 76 bytes, and its index, 4; the largest chunks of
    // vertices and of indices, 38 and 32 MiB.)
    let (vertex, largest) = (76 + 4, (1u64 << 19) * 76 + (1u64 << 23) * 4);
    let room = held - 9 * 99_999 * vertex;
    assert!(room <= largest, "{m:?}: {} MiB of room", room >> 20);
    assert!(used >= 9 * 99_999 * 76, "{m:?}");
    drop(models);
    let after = gpu.mesh_memory();
    assert_eq!(after.used, before.used, "given back");
}

/// A model of one mesh of `n` vertices (`n / 3` triangles).
fn model_of(n: usize) -> Arc<Model> {
    let mut m = quad();
    let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
    mesh.vertices = (0..n).map(|i| [i as f32 * 1e-3, 0.0, 0.0]).collect();
    mesh.normals = vec![[0.0, 0.0, 1.0]; n];
    mesh.uvs[0] = vec![[0.0, 0.0]; n];
    mesh.source = (0..n as u32).collect();
    mesh.faces = (0..n as u32 / 3)
        .map(|k| Face { vertices: [3 * k, 3 * k + 1, 3 * k + 2], material: 0 })
        .collect();
    Arc::new(m)
}

/// An area's meshes, put together (`Gpu::meshes_together`), lie in a
/// chunk of about their size, not in the room a model put before left in
/// a small one: one chunk of vertices and one of indices more for nine
/// meshes of 30,000 vertices, the vertices' of 524,288.
#[test]
fn meshes_put_together_take_one_chunk_of_their_size() {
    let Some(gpu) = gpu() else { return };
    // (A model viewer's model first: small chunks, with room left.)
    let viewer = GpuModel::new(&gpu, model_of(3_000));
    let before = gpu.mesh_memory();
    let model = model_of(30_000);
    let (v, i) = mg_render::rigid_extent(&model);
    assert_eq!((v, i), (30_000, 30_000));
    let together = gpu.meshes_together((9 * v, 9 * i));
    let area: Vec<_> = (0..9).map(|_| GpuModel::new(&gpu, model.clone())).collect();
    drop(together);
    let after = gpu.mesh_memory();
    assert_eq!(after.chunks, before.chunks + 2, "{before:?} {after:?}");
    let vertices = (1u64 << 19) * 76;
    assert!(after.held - before.held >= vertices, "{before:?} {after:?}");
    drop((viewer, area));
}

/// A small area's meshes put together take a small chunk: what a scene
/// holds is about what it draws, not the largest chunk.
#[test]
fn a_small_lot_takes_a_small_chunk() {
    let Some(gpu) = gpu() else { return };
    let model = model_of(1_500);
    let (v, i) = mg_render::rigid_extent(&model);
    let together = gpu.meshes_together((4 * v, 4 * i));
    let area: Vec<_> = (0..4).map(|_| GpuModel::new(&gpu, model.clone())).collect();
    drop(together);
    let m = gpu.mesh_memory();
    // (The first chunk's sizes, 16,384 vertices and 65,536 indices.)
    assert_eq!((m.chunks, m.held), (2, (1 << 14) * 76 + (1 << 16) * 4), "{m:?}");
    drop(area);
}

/// The shader's equations for an untextured white surface, one area light
/// (softened, as at the "High Quality" setting) and a white environment map
/// (all vectors in view space).
fn expected(n: Vec3, v: Vec3, l: Vec3, ambient: Vec3, diffuse: Vec3) -> Vec3 {
    let fresnel = |s0: f32, c: f32| s0 + (1.0 - s0) * (1.0 - c).powi(5);
    let (spec0, rough) = (0.04f32, 0.55f32);
    let (r2, k) = (rough * rough, rough);
    let n_dot_v = n.dot(v);
    let n_dot_l = n.dot(l);
    let smoothstep = |x: f32| {
        let t = (x / 2.0).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let d = diffuse * 2.0 * smoothstep(n_dot_l * 0.8 + 0.2);
    let v_dot_h = (v.dot(l) * 0.5 + 0.5).sqrt();
    let n_dot_h = ((n_dot_l + n_dot_v) * 0.5 / v_dot_h).clamp(0.0, 1.0);
    let den = n_dot_h * n_dot_h * (r2 - 1.0) + 1.0;
    let g_l = 1.0 / (n_dot_l * (1.0 - k) + k);
    let mut specular = d * (1.0 / (den * den)) * g_l * fresnel(spec0, v_dot_h);
    specular *= r2 * 0.25 / (n_dot_v * (1.0 - k) + k);
    let env_spec = fresnel(spec0, n_dot_v) + (spec0 - fresnel(spec0, n_dot_v)) * rough.sqrt();
    specular += (ambient + d) * env_spec;
    let total = (1.0 - env_spec) * (ambient + d);
    (total + specular).powf(1.0 / 2.2).min(Vec3::ONE)
}

#[test]
fn lighting_matches_the_equations() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let area = AreaLight {
        ambient: Vec3::new(0.05, 0.04, 0.03),
        diffuse: Vec3::new(0.6, 0.5, 0.4),
        // Grazing (N·L ≈ 0.45), where softening shows.
        direction: Vec3::new(1.0, -0.6, 0.6).normalize(),
    };
    let scene =
        Scene { instances: vec![Instance::new(model, Mat4::IDENTITY)], area, ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, -2.0, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    let view = camera.view();
    let n = view.transform_vector3(Vec3::Z).normalize();
    let v = -view.transform_point3(Vec3::ZERO).normalize();
    let l = view.transform_vector3(area.direction).normalize();
    let want = expected(n, v, l, area.ambient, area.diffuse) * 255.0;
    // The image centre is the quad's centre.
    let px = img.pixel(32, 32);
    for c in 0..3 {
        assert!(
            (f32::from(px[c]) - want[c]).abs() <= 2.0,
            "channel {c}: got {px:?}, want {want:?}"
        );
    }
    // Outside the quad: the background.
    assert_eq!(img.pixel(0, 0), [0, 0, 0, 255]);
}

fn save(img: &mg_image::Rgba, path: &std::path::Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&img.data).unwrap();
}

/// A camera that frames a model's rest-pose meshes.
fn framing(model: &GpuModel) -> Camera {
    let pose = mg_render::rest_pose(&model.model);
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for m in &model.meshes {
        for p in mg_render::box_corners(m.min, m.max) {
            let w = pose[m.node].transform_point3(p);
            min = min.min(w);
            max = max.max(w);
        }
    }
    let centre = (min + max) * 0.5;
    let radius = ((max - min).length() * 0.5).max(0.1);
    let distance = radius / (20f32.to_radians()).sin() * 1.1;
    Camera::orbit(centre, distance, -60f32.to_radians(), 25f32.to_radians())
}

#[test]
fn game_models_render() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let dir = mg_testkit::output_dir("render");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    for name in [
        "plc_a01",
        "tcn01_a01_01",
        "t_door09",
        "c_golemerald",
        "wswls_b_061",
        "pmh0_head001",
        "c_wolf",
    ] {
        let data = rm.get_named(name, mg_core::ResType::MDL).unwrap();
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(Model::read(&data).unwrap())));
        let camera = framing(&model);
        let scene = Scene {
            instances: vec![Instance::new(model, Mat4::IDENTITY)],
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        let img = r.render_image(&gpu, &rm, &scene, &camera, 320, 320);
        save(&img, &dir.join(format!("{name}.png")));
        let bg = img.pixel(0, 0);
        let covered = img.data.as_chunks::<4>().0.iter().filter(|p| p[..3] != bg[..3]).count();
        let share = covered as f32 / (320.0 * 320.0);
        eprintln!("{name}: {:.0}% of the image", share * 100.0);
        assert!(share > 0.02 && share < 0.98, "{name}: {share}");
    }
}

/// The bind pose derived from the rest pose (a bone's model transform
/// inverted, times the skin's), which the renderer uses for ASCII models,
/// is the one compiled models store per node (`qbone_ref_inv`,
/// `tbone_ref_inv`) for 98% of the bones of every skin in the game; the
/// rest (a few oozes and dragon wings) were bound in another pose, and the
/// renderer uses the stored values for compiled models.
#[test]
fn skin_bind_poses_match_the_stored_ones() {
    let root = mg_testkit::corpus!();
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let (mut skins, mut bones, mut bad) = (0, 0, Vec::new());
    for resref in mg_testkit::sweep(rm.list(mg_core::ResType::MDL), 4) {
        let data = rm.get(&mg_resman::ResKey::new(resref, mg_core::ResType::MDL)).unwrap();
        if !mg_mdl::is_binary(&data) {
            continue;
        }
        let model = Model::read(&data).unwrap();
        let rest = mg_render::rest_pose(&model);
        for (i, n) in model.nodes.iter().enumerate() {
            let Some(mg_mdl::MeshExtra::Skin(s)) = n.mesh().map(|m| &m.extra) else { continue };
            if s.inverse_bind.len() != model.nodes.len() {
                continue;
            }
            skins += 1;
            for &b in &s.bones {
                bones += 1;
                let ours = rest[b].inverse() * rest[i];
                let (q, t) = s.inverse_bind[b];
                let stored = Mat4::from_rotation_translation(
                    glam::Quat::from_array(q).normalize(),
                    Vec3::from(t),
                );
                let close = ours
                    .to_cols_array()
                    .iter()
                    .zip(stored.to_cols_array())
                    .all(|(a, b)| (a - b).abs() < 2e-3 * a.abs().max(1.0));
                if !close {
                    // Scale anywhere on the path from the root.
                    let mut scaled = false;
                    let mut at = Some(b);
                    while let Some(k) = at {
                        scaled |= (model.nodes[k].scale - 1.0).abs() > 1e-4;
                        at = model.nodes[k].parent;
                    }
                    bad.push(format!(
                        "{}:{} bone {} (scaled path: {scaled})",
                        model.name, n.name, model.nodes[b].name
                    ));
                }
            }
        }
    }
    eprintln!("{skins} skins, {bones} bones, {} differ", bad.len());
    for b in bad.iter().take(10) {
        eprintln!("  {b}");
    }
    assert!(skins >= mg_testkit::at_least(300, 4), "{skins} skins");
    assert!(bad.len() * 50 < bones, "more than 2% of bind poses differ");
}

/// Animations, with supermodels and skins: a creature mid-walk and a
/// placeable opening look different from their rest poses.
#[test]
fn animated_models_render() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let load = |n: &str| {
        rm.get_named(n, mg_core::ResType::MDL).ok().and_then(|d| Model::read(&d).ok()).map(Arc::new)
    };
    let dir = mg_testkit::scratch_dir("render-anim");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    for (name, anim, t) in
        [("c_golemerald", "walk", 0.3), ("plc_a01", "open", 0.5), ("c_wolf", "cwalk", 0.3)]
    {
        let model = load(name).unwrap();
        let anims = mg_render::anim::animations(&model, &load);
        let (_, owner) =
            anims.iter().find(|(n, _)| n.eq_ignore_ascii_case(anim)).unwrap_or_else(|| {
                panic!("{name} has no {anim}: {:?}", anims.iter().map(|a| &a.0).collect::<Vec<_>>())
            });
        let pose = Arc::new(mg_render::anim::pose(&model, owner.animation(anim).unwrap(), t));
        let gm = Arc::new(GpuModel::new(&gpu, model));
        let camera = framing(&gm);
        let mut images = Vec::new();
        for p in [None, Some(pose.clone())] {
            let scene = Scene {
                instances: vec![Instance { pose: p, ..Instance::new(gm.clone(), Mat4::IDENTITY) }],
                area: AreaLight::default(),
                background: [0.2, 0.25, 0.3],
                ..Default::default()
            };
            images.push(r.render_image(&gpu, &rm, &scene, &camera, 320, 320));
        }
        save(&images[0], &dir.join(format!("{name}-rest.png")));
        save(&images[1], &dir.join(format!("{name}-{anim}.png")));
        let changed = images[0].data.iter().zip(&images[1].data).filter(|(a, b)| a != b).count();
        eprintln!("{name} {anim}: {changed} bytes differ");
        assert!(changed > 1000, "{name}: {anim} looks like the rest pose");
    }
}

/// Emitters: a brazier's fire and smoke, and a tile's lightning, after three
/// seconds of simulation.
#[test]
fn emitters_render() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let dir = mg_testkit::scratch_dir("render-particles");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    for (name, min_changed) in [("plc_i05", 500), ("tsw01_a03_01", 20)] {
        let Ok(data) = rm.get_named(name, mg_core::ResType::MDL) else { continue };
        let model = Arc::new(Model::read(&data).unwrap());
        let gm = Arc::new(GpuModel::new(&gpu, model.clone()));
        let camera = if name == "tsw01_a03_01" {
            // Face the bolts in the northeast recess. From across the tile
            // the pillar hides all but a few pixels at one sample per pixel.
            Camera::orbit(Vec3::new(3.3, 3.3, 1.1), 4.5, 30f32.to_radians(), 10f32.to_radians())
        } else {
            let mut camera = framing(&gm);
            camera.eye = camera.target + (camera.eye - camera.target) * 1.6;
            camera
        };
        let mut p = mg_render::particles::Particles::new(&model);
        for _ in 0..30 {
            p.update(&model, None, 0.0, 0.1, &gm.rest, Mat4::IDENTITY);
        }
        let batches = p.batches(&model, None, 0.0, &gm.rest, Mat4::IDENTITY, camera.view());
        let quads: usize = batches.iter().map(|b| b.vertices.len() / 6).sum();
        let scene = |particles| Scene {
            instances: vec![Instance::new(gm.clone(), Mat4::IDENTITY)],
            area: AreaLight::default(),
            background: [0.1, 0.1, 0.12],
            particles,
            ..Default::default()
        };
        let without = r.render_image(&gpu, &rm, &scene(Vec::new()), &camera, 320, 320);
        let with = r.render_image(&gpu, &rm, &scene(batches), &camera, 320, 320);
        save(&with, &dir.join(format!("{name}.png")));
        let changed = without.data.iter().zip(&with.data).filter(|(a, b)| a != b).count();
        eprintln!("{name}: {quads} particles, {changed} bytes changed");
        assert!(quads > 0 && changed > min_changed, "{name}: no visible particles");
    }
}

/// Mesh animations: a water tile's animated mesh (its vertex and UV sets
/// interpolated at the right times) and a placeable whose "on" animation
/// lights a mesh look different from their rest state.
#[test]
fn mesh_animations_render() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let load = |n: &str| {
        rm.get_named(n, mg_core::ResType::MDL).ok().and_then(|d| Model::read(&d).ok()).map(Arc::new)
    };
    let dir = mg_testkit::scratch_dir("render-mesh-anim");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    for (name, anim, t) in [("tno01_i69_01", "default", 3.0), ("plc_k01", "on", 0.5)] {
        let model = load(name).unwrap();
        let a = model.animation(anim).unwrap_or_else(|| panic!("{name}: no {anim}"));
        let gm = Arc::new(GpuModel::new(&gpu, model.clone()));
        let state = mg_render::anim::mesh_state(&gm, a, t);
        assert!(
            state.meshes.iter().any(|m| m.vertices.is_some() || m.selfillum.is_some()),
            "{name}: {anim} changes no mesh"
        );
        // Animated vertices: between two sets, halfway at 1.5 periods.
        for (i, m) in state.meshes.iter().enumerate() {
            let Some(v) = &m.vertices else { continue };
            let data = gm.mesh_data(i).unwrap();
            assert_eq!(v.len(), data.vertices.len());
            let node = &model.nodes[gm.meshes[i].node];
            let an = a.nodes.iter().find(|n| n.name.eq_ignore_ascii_case(&node.name)).unwrap();
            let sets = an.anim_mesh.as_ref().unwrap();
            let mid = mg_render::anim::mesh_state(&gm, a, sets.sample_period * 1.5);
            let mid = mid.meshes[i].vertices.as_ref().unwrap();
            let (s, u) = (data.source[0] as usize, data.source_uv[0] as usize);
            let want =
                (Vec3::from(sets.vertex_sets[1][s]) + Vec3::from(sets.vertex_sets[2][s])) / 2.0;
            assert!(Vec3::from(mid[0].pos).distance(want) < 1e-4, "{name}: vertex");
            let want_uv =
                (glam::Vec2::from(sets.uv_sets[1][u]) + glam::Vec2::from(sets.uv_sets[2][u])) / 2.0;
            assert!(glam::Vec2::from(mid[0].uv).distance(want_uv) < 1e-4, "{name}: UV");
        }
        let pose = Arc::new(mg_render::anim::pose(&model, a, t));
        let camera = framing(&gm);
        let mut images = Vec::new();
        for animated in [false, true] {
            let inst = if animated {
                Instance {
                    pose: Some(pose.clone()),
                    state: Some(Arc::new(state.clone())),
                    ..Instance::new(gm.clone(), Mat4::IDENTITY)
                }
            } else {
                Instance::new(gm.clone(), Mat4::IDENTITY)
            };
            let scene = Scene {
                instances: vec![inst],
                area: AreaLight::default(),
                background: [0.2, 0.25, 0.3],
                ..Default::default()
            };
            images.push(r.render_image(&gpu, &rm, &scene, &camera, 320, 320));
        }
        save(&images[1], &dir.join(format!("{name}-{anim}.png")));
        let changed = images[0].data.iter().zip(&images[1].data).filter(|(a, b)| a != b).count();
        eprintln!("{name} {anim}: {changed} bytes differ");
        assert!(changed > 500, "{name}: {anim} looks like the rest state");
    }
}

/// Dangly meshes: a creature's hair and coat lag when it moves, within
/// their limits, and draw bent.
#[test]
fn dangly_meshes_sway() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let model =
        Arc::new(Model::read(&rm.get_named("c_antoine", mg_core::ResType::MDL).unwrap()).unwrap());
    let gm = Arc::new(GpuModel::new(&gpu, model));
    let mut d = mg_render::dangly::Dangly::new(&gm);
    assert!(!d.is_empty());
    let at = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
    d.update(0.0, &gm.rest, at(0.0), Vec3::ZERO);
    // Walking pace, then a stop.
    for i in 1..=10 {
        d.update(1.0 / 30.0, &gm.rest, at(i as f32 * 0.05), Vec3::ZERO);
    }
    let offset = d.max_offset(&gm.rest, at(0.5));
    assert!(offset > 1e-3 && offset < 0.05, "offset {offset}");
    let mut state = mg_render::MeshState::new(&gm);
    d.apply(&mut state, &gm.rest, at(0.5));
    let bent = state.meshes.iter().filter(|m| m.vertices.is_some()).count();
    assert!(bent > 0);
    let mut camera = framing(&gm);
    camera.eye += Vec3::X * 0.5;
    camera.target += Vec3::X * 0.5;
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let render = |r: &mut Renderer, state: Option<mg_render::MeshState>| {
        let scene = Scene {
            instances: vec![Instance {
                state: state.map(Arc::new),
                ..Instance::new(gm.clone(), at(0.5))
            }],
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        r.render_image(&gpu, &rm, &scene, &camera, 320, 320)
    };
    let still = render(&mut r, None);
    let moving = render(&mut r, Some(state));
    let changed = still.data.iter().zip(&moving.data).filter(|(a, b)| a != b).count();
    eprintln!("{bent} dangly meshes bent by up to {offset:.4} m: {changed} bytes differ");
    assert!(changed > 50);
    // Standing still, they settle.
    for _ in 0..600 {
        d.update(1.0 / 30.0, &gm.rest, at(0.5), Vec3::ZERO);
    }
    assert!(!d.moving());
}

/// Textures and MTRs held in memory.
#[derive(Default)]
struct TestAssets {
    textures: std::collections::HashMap<String, mg_image::Texture>,
    materials: std::collections::HashMap<String, mg_image::mtr::Mtr>,
    txis: std::collections::HashMap<String, mg_image::txi::Txi>,
    shaders: std::collections::HashMap<String, String>,
    /// Which source they are (`None`: the one of all that give none).
    identity: Option<mg_resman::Identity>,
    /// How many textures have been read.
    reads: std::sync::atomic::AtomicUsize,
}

impl TestAssets {
    /// A 4×4 texture of one colour.
    fn solid(&mut self, name: &str, rgba: [u8; 4]) {
        let data = rgba.repeat(16);
        let t = mg_image::Rgba { width: 4, height: 4, data }.into_texture(true);
        self.textures.insert(name.into(), t);
    }
}

impl mg_render::Assets for TestAssets {
    fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
        self.reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // (A name of no texture of its own: its MTR's first, as the
        // game's assets read it.)
        let name = match self.materials.get(name).and_then(|m| m.textures[0].as_deref()) {
            Some(t) if !self.textures.contains_key(name) => t,
            _ => name,
        };
        Some(mg_render::LoadedTexture {
            texture: self.textures.get(name)?.clone(),
            txi: self.txis.get(name).cloned().unwrap_or_default(),
        })
    }

    fn material(&self, name: &str) -> Option<mg_image::mtr::Mtr> {
        self.materials.get(name).cloned()
    }

    fn txi(&self, name: &str) -> Option<mg_image::txi::Txi> {
        self.txis.get(name).cloned()
    }

    fn shader(&self, name: &str) -> Option<String> {
        self.shaders.get(name).cloned()
    }

    fn source(&self) -> Option<&mg_resman::Identity> {
        self.identity.as_ref()
    }
}

/// Two sources of textures (two load orders: the area's, and a hak's
/// whose model the model viewer draws through the window's one renderer)
/// with a texture of one name, and an MTR of one name naming a texture of
/// its own, drawn by one renderer in turn: each draw shows its own
/// source's, as a renderer of its own draws it, the same models drawn
/// from both. Read apart from one source, the other's are read in the
/// frame, and each source's go to its own. A source let go of is let go
/// of with its textures.
#[test]
fn each_source_draws_its_own_textures() {
    let Some(gpu) = gpu() else { return };
    let source = |stone: [u8; 4], paint: &str, painted: [u8; 4]| {
        let mut a = TestAssets { identity: Some(mg_resman::Identity::new()), ..Default::default() };
        a.solid("stone", stone);
        a.solid(paint, painted);
        let mtr = format!("texture0 {paint}\n");
        a.materials.insert("wall".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
        Arc::new(a)
    };
    let a = source([220, 30, 30, 255], "paint_a", [30, 200, 30, 255]);
    let b = source([30, 30, 220, 255], "paint_b", [220, 220, 30, 255]);
    let quad_with = |bitmap: &str, mtr: Option<&str>| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(bitmap.into());
        mesh.material = mtr.map(Into::into);
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    // (The wall's texture is its MTR's: `materialname wall`.)
    let (stone, wall) = (quad_with("stone", None), quad_with("plain", Some("wall")));
    let scene = Scene {
        instances: vec![
            Instance::new(stone, Mat4::from_translation(Vec3::new(-1.1, 0.0, 0.0))),
            Instance::new(wall, Mat4::from_translation(Vec3::new(1.1, 0.0, 0.0))),
        ],
        area: AreaLight { ambient: Vec3::splat(1.0), diffuse: Vec3::ZERO, ..Default::default() },
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 6.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let renderer = || Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let alone = |s: &TestAssets| renderer().render_image(&gpu, s, &scene, &camera, 64, 64);
    let (only_a, only_b) = (alone(&a), alone(&b));
    // (The two differ on both quads.)
    for x in [16, 48] {
        assert_ne!(only_a.pixel(x, 32), only_b.pixel(x, 32), "at {x}");
    }
    let mut r = renderer();
    for (s, only, what) in [(&a, &only_a, "a"), (&b, &only_b, "b"), (&a, &only_a, "a again")] {
        let img = r.render_image(&gpu, s.as_ref(), &scene, &camera, 64, 64);
        for x in [16, 48] {
            assert_eq!(img.pixel(x, 32), only.pixel(x, 32), "{what}, at {x}");
        }
    }
    // (Both sources' textures held, and counted; a read once, not again
    // after b's frame.)
    let held = r.texture_memory();
    assert_eq!(held.textures, 4, "{held:?}");
    let reads = |s: &TestAssets| s.reads.load(std::sync::atomic::Ordering::Relaxed);
    let (read_a, read_b) = (reads(&a), reads(&b));
    r.render_image(&gpu, b.as_ref(), &scene, &camera, 64, 64);
    r.render_image(&gpu, a.as_ref(), &scene, &camera, 64, 64);
    assert_eq!((reads(&a), reads(&b)), (read_a, read_b), "nothing read again");
    // The resources changed: every source's forgotten, and read again.
    r.clear_textures();
    let held = r.texture_memory();
    assert_eq!((held.textures, held.bytes), (0, 0), "{held:?}");
    for (s, only, what) in [(&b, &only_b, "b, cleared"), (&a, &only_a, "a, cleared")] {
        let img = r.render_image(&gpu, s.as_ref(), &scene, &camera, 64, 64);
        assert_eq!(img.data, only.data, "{what}");
    }
    assert!(reads(&a) > read_a, "a's read again");
    // Stale, and none kept: a's let go of while b is drawn, with their
    // materials, whose places b's take; a then drawn as before.
    r.set_stale_textures_kept(0);
    r.age_textures(std::time::Duration::from_secs(31));
    let mut b2 = TestAssets { identity: Some(mg_resman::Identity::new()), ..Default::default() };
    b2.solid("stone", [30, 220, 220, 255]);
    b2.solid("paint_c", [220, 30, 220, 255]);
    let mtr = mg_image::mtr::Mtr::parse(b"texture0 paint_c\n");
    b2.materials.insert("wall".into(), mtr);
    let only_b2 = alone(&b2);
    let img = r.render_image(&gpu, &b2, &scene, &camera, 64, 64);
    assert_eq!(img.data, only_b2.data, "a third source, after a's and b's went stale");
    assert!(r.texture_memory().let_go >= 4, "{:?}", r.texture_memory());
    let img = r.render_image(&gpu, a.as_ref(), &scene, &camera, 64, 64);
    assert_eq!(img.data, only_a.data, "a, read again after being let go of");
    r.set_stale_textures_kept(mg_render::STALE_TEXTURES_KEPT);
    // Read apart from a: b's read in the frame, a's apart, each its own.
    let mut r = renderer();
    let apart: Arc<dyn mg_render::Assets + Send + Sync> = a.clone();
    r.read_textures_apart(&gpu, Some(apart));
    r.textures_apart = true;
    let img = r.render_image(&gpu, b.as_ref(), &scene, &camera, 64, 64);
    assert_eq!(r.drawn.textures_pending, 0, "b's not asked of a's reader");
    assert_eq!(img.data, only_b.data, "b's, read in the frame");
    let started = std::time::Instant::now();
    let mut img = r.render_image(&gpu, a.as_ref(), &scene, &camera, 64, 64);
    while r.drawn.textures_pending > 0 {
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "never read");
        std::thread::sleep(std::time::Duration::from_millis(2));
        img = r.render_image(&gpu, a.as_ref(), &scene, &camera, 64, 64);
    }
    assert_eq!(img.data, only_a.data, "a's, read apart");
    let img = r.render_image(&gpu, b.as_ref(), &scene, &camera, 64, 64);
    assert_eq!(img.data, only_b.data, "b's again, as read in the frame");
    // b let go of: its textures with it, once the renderer looks again (a
    // second on).
    r.textures_apart = false;
    drop(b);
    r.age_textures(std::time::Duration::from_secs(2));
    r.render_image(&gpu, a.as_ref(), &scene, &camera, 64, 64);
    let held = r.texture_memory();
    assert_eq!(held.textures, 2, "a's alone: {held:?}");
}

/// Textures read apart (on threads of their own, as the area view reads a
/// large area's): a model whose texture is being read is left out of the
/// frame, the waker is called once it is read, and the frame after shows
/// the model as one drawn with its texture read in the frame.
#[test]
fn a_model_is_drawn_once_its_textures_are_read_apart() {
    let Some(gpu) = gpu() else { return };
    let assets = || {
        let mut a = TestAssets::default();
        let checker: Vec<u8> = (0..64u32)
            .flat_map(
                |i| if (i + i / 8) % 2 == 0 { [250, 40, 40, 255] } else { [20, 20, 200, 255] },
            )
            .collect();
        a.textures.insert(
            "checker".into(),
            mg_image::Rgba { width: 8, height: 8, data: checker }.into_texture(false),
        );
        a
    };
    let mut m = quad();
    let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
    mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    mesh.source_uv = vec![0, 1, 2, 3];
    mesh.textures[0] = Some("checker".into());
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
    let scene = Scene {
        instances: vec![Instance::new(model, Mat4::IDENTITY)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let here = r.render_image(&gpu, &assets(), &scene, &camera, 64, 64);

    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let w = woken.clone();
    r.set_game_waker(move || {
        w.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    let apart: Arc<dyn mg_render::Assets + Send + Sync> = Arc::new(assets());
    r.read_textures_apart(&gpu, Some(apart));
    r.textures_apart = true;
    let first = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    assert_eq!(r.drawn.textures_pending, 1, "left out while its texture is read");
    assert!(first.data.chunks(4).all(|p| p[..3] == [0, 0, 0]), "nothing drawn yet");
    assert_eq!(r.progress(), 0, "nothing finished yet (the area view's watch waits on it)");
    let started = std::time::Instant::now();
    while woken.load(std::sync::atomic::Ordering::Relaxed) == 0 {
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "never read");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    // (The assets the frame is given aren't read: the textures came apart,
    // the environment map's asked for once the texture's TXI said which.)
    let mut read = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    while r.drawn.textures_pending > 0 {
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "never read");
        std::thread::sleep(std::time::Duration::from_millis(2));
        read = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    }
    assert!(r.textures_read() >= 1);
    assert_eq!(r.progress(), r.textures_read(), "each texture read is progress");
    assert_eq!(read.data, here.data, "as read in the frame");
}

/// A model of several meshes, each with a texture of its own, read
/// apart: the first frame asks for every mesh's texture, and the frame
/// after they are read draws the model whole, every mesh in its colour.
/// (Asked for a mesh at a time, as they once were, the second frame
/// asked for the second mesh's and left the model out again: a tile of
/// the rural tileset with a rock on it stayed black for six rounds of
/// reads, and was in the lit check's picture.)
#[test]
fn a_model_s_meshes_ask_for_their_textures_together() {
    let Some(gpu) = gpu() else { return };
    let colors =
        [("red", [230, 20, 20, 255]), ("green", [20, 230, 20, 255]), ("blue", [20, 20, 230, 255])];
    let assets = || {
        let mut a = TestAssets::default();
        for (name, rgba) in colors {
            a.solid(name, rgba);
        }
        a
    };
    // Three quads side by side, each a mesh with its own texture.
    let one = quad();
    let mut m = one.clone();
    m.nodes.truncate(1);
    m.nodes[0].children.clear();
    for (i, (name, _)) in colors.iter().enumerate() {
        let mut node = one.nodes[1].clone();
        node.name = format!("plane{i}");
        let NodeKind::Mesh(mesh) = &mut node.kind else { unreachable!() };
        let x = (i as f32 - 1.0) * 2.2;
        for v in &mut mesh.vertices {
            v[0] += x;
        }
        mesh.textures[0] = Some((*name).into());
        let index = m.nodes.len();
        m.nodes[0].children.push(index);
        m.nodes.push(node);
    }
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
    let scene = Scene {
        instances: vec![Instance::new(model, Mat4::IDENTITY)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 9.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (w, h) = (96, 48);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let here = r.render_image(&gpu, &assets(), &scene, &camera, w, h);
    // Each mesh drawn in its colour, at its quad's middle.
    let at = |img: &mg_image::Rgba, x: u32| {
        let i = ((h / 2 * w + x) * 4) as usize;
        [img.data[i], img.data[i + 1], img.data[i + 2]]
    };
    let middles = [w / 2 - 14, w / 2, w / 2 + 14];
    for (x, (name, rgba)) in middles.iter().zip(colors) {
        let p = at(&here, *x);
        let strongest = (0..3).max_by_key(|&c| p[c]).unwrap();
        let wanted = (0..3).max_by_key(|&c| rgba[c]).unwrap();
        assert!(strongest == wanted && p[wanted] > 60, "the {name} mesh is {p:?}");
    }

    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let wk = woken.clone();
    r.set_game_waker(move || {
        wk.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    let apart: Arc<dyn mg_render::Assets + Send + Sync> = Arc::new(assets());
    r.read_textures_apart(&gpu, Some(apart));
    r.textures_apart = true;
    r.render_image(&gpu, &NoAssets, &scene, &camera, w, h);
    assert_eq!(r.drawn.textures_pending, 1, "left out while its textures are read");
    // The three textures and the environment map, all asked for in the
    // first frame.
    let started = std::time::Instant::now();
    while woken.load(std::sync::atomic::Ordering::Relaxed) < colors.len() + 1 {
        let read = woken.load(std::sync::atomic::Ordering::Relaxed);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "{read} read: the first frame asked for one mesh's texture alone"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let read = r.render_image(&gpu, &NoAssets, &scene, &camera, w, h);
    assert_eq!(r.drawn.textures_pending, 0, "drawn in the frame after they are read");
    assert_eq!(r.textures_read(), colors.len() as u64 + 1);
    assert_eq!(read.data, here.data, "every mesh as read in the frame");
}

/// Material maps, as the game's normal-mapped shaders read them: a flat
/// normal map changes nothing, a tilted one turns the surface towards or
/// away from the light along the texture's u axis; a specular map makes
/// the surface shinier; a self-illumination map lights it in the dark; a
/// height map shifts the texture; an MTR's slots and parameters apply.
#[test]
fn material_maps_shade() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("white", [200, 200, 200, 255]);
    assets.solid("flat_n", [128, 128, 255, 255]);
    // Normal (±0.5, 0, 0.87) in tangent space: towards +u or −u.
    assets.solid("plus_u_n", [191, 128, 255, 255]);
    assets.solid("minus_u_n", [64, 128, 255, 255]);
    // Towards +v (green up, as OpenGL normal maps).
    assets.solid("plus_v_n", [128, 191, 255, 255]);
    assets.solid("shiny_s", [255, 255, 255, 255]);
    assets.solid("dull_s", [10, 10, 10, 255]);
    assets.solid("glow_i", [255, 255, 255, 255]);
    // A checkerboard and a height map with a pit on one side.
    let checker: Vec<u8> = (0..64u32)
        .flat_map(|i| {
            if (i % 8 / 2 + i / 16) % 2 == 0 { [250, 250, 250, 255] } else { [20, 20, 20, 255] }
        })
        .collect();
    assets.textures.insert(
        "checker".into(),
        mg_image::Rgba { width: 8, height: 8, data: checker }.into_texture(false),
    );
    let height: Vec<u8> = (0..64u32)
        .flat_map(|i| if i % 8 < 4 { [255, 255, 255, 255] } else { [0, 0, 0, 255] })
        .collect();
    assets.textures.insert(
        "pits_h".into(),
        mg_image::Rgba { width: 8, height: 8, data: height }.into_texture(false),
    );
    let mut mtr = mg_image::mtr::Mtr::default();
    mtr.textures[1] = Some("plus_u_n".into());
    mtr.params.push(("Roughness".into(), mg_image::mtr::Param::Float(vec![0.9])));
    assets.materials.insert("tilted".into(), mtr);

    // The quad with u along +X, lit from +X and above, seen from above;
    // with tangents, when given. With maps or a material it has a render
    // hint: without one the game draws `fslit`, which reads no map.
    let tangents = std::cell::Cell::new(None::<[f32; 4]>);
    let hinted = std::cell::Cell::new(true);
    let model = |bitmap: &str, maps: [Option<&str>; 3], mtr: Option<&str>| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source_uv = vec![0, 1, 2, 3];
        if hinted.get() && (maps.iter().any(Option::is_some) || mtr.is_some()) {
            mesh.renderhint = Some("NormalAndSpecMapped".into());
        }
        if let Some(t) = tangents.get() {
            mesh.tangents = vec![t; 4];
        }
        mesh.textures[0] = Some(bitmap.into());
        for (i, t) in maps.iter().enumerate() {
            mesh.textures[i + 1] = t.map(String::from);
        }
        mesh.material = mtr.map(String::from);
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |m: Arc<GpuModel>, area: AreaLight| {
        let scene =
            Scene { instances: vec![Instance::new(m, Mat4::IDENTITY)], area, ..Default::default() };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64)
    };
    let lit = AreaLight {
        ambient: Vec3::splat(0.02),
        diffuse: Vec3::splat(0.8),
        direction: Vec3::new(1.0, 0.0, 1.0).normalize(),
    };
    let grey = |img: &mg_image::Rgba| {
        let p = img.pixel(32, 32);
        (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0
    };
    let plain = grey(&shot(model("white", [None; 3], None), lit));
    let flat = grey(&shot(model("white", [Some("flat_n"), None, None], None), lit));
    let towards = grey(&shot(model("white", [Some("plus_u_n"), None, None], None), lit));
    let away = grey(&shot(model("white", [Some("minus_u_n"), None, None], None), lit));
    eprintln!("plain {plain}, flat normal map {flat}, towards {towards}, away {away}");
    assert!((plain - flat).abs() <= 3.0);
    assert!(towards > flat + 10.0 && away < flat - 10.0);
    // Without a render hint, the maps aren't read (as the client draws
    // such a mesh: `fslit`).
    hinted.set(false);
    let unhinted = grey(&shot(model("white", [Some("plus_u_n"), None, None], None), lit));
    hinted.set(true);
    eprintln!("towards, without a render hint: {unhinted}");
    assert!((unhinted - plain).abs() <= 1.0);

    let shiny = grey(&shot(model("white", [None, Some("shiny_s"), None], None), lit));
    let dull = grey(&shot(model("white", [None, Some("dull_s"), None], None), lit));
    eprintln!("specular map: shiny {shiny}, dull {dull}");
    assert!((shiny - dull).abs() > 5.0);

    // +v is +Y on the quad: lit from +Y, a +v tilt brightens.
    let from_y = AreaLight { direction: Vec3::new(0.0, 1.0, 1.0).normalize(), ..lit };
    let plain_y = grey(&shot(model("white", [None; 3], None), from_y));
    let towards_v = grey(&shot(model("white", [Some("plus_v_n"), None, None], None), from_y));
    eprintln!("lit from +Y: plain {plain_y}, towards +v {towards_v}");
    assert!(towards_v > plain_y + 10.0);

    // The model's own tangents, as the stock shaders take them: along +u
    // they agree with the derivatives' frame; turned to +v, a +u tilt leans
    // towards +Y; a negative sign turns the bitangent to −v.
    tangents.set(Some([1.0, 0.0, 0.0, 1.0]));
    let towards_t = grey(&shot(model("white", [Some("plus_u_n"), None, None], None), lit));
    let towards_v_t = grey(&shot(model("white", [Some("plus_v_n"), None, None], None), from_y));
    tangents.set(Some([0.0, 1.0, 0.0, 1.0]));
    let turned = grey(&shot(model("white", [Some("plus_u_n"), None, None], None), from_y));
    tangents.set(Some([1.0, 0.0, 0.0, -1.0]));
    let mirrored = grey(&shot(model("white", [Some("plus_v_n"), None, None], None), from_y));
    tangents.set(None);
    eprintln!(
        "tangents along +u: {towards_t}, {towards_v_t}; along +v: {turned}; mirrored {mirrored}"
    );
    assert!((towards_t - towards).abs() <= 2.0 && (towards_v_t - towards_v).abs() <= 2.0);
    assert!(turned > plain_y + 10.0);
    assert!(mirrored < plain_y - 10.0);

    let dark = AreaLight { ambient: Vec3::ZERO, diffuse: Vec3::ZERO, direction: Vec3::Z };
    let unlit = grey(&shot(model("white", [None; 3], None), dark));
    assert!(unlit < 5.0, "unlit {unlit}");
    // Self-illumination comes through an MTR (slot 5).
    let mut glow = mg_image::mtr::Mtr::default();
    glow.textures[5] = Some("glow_i".into());
    assets.materials.insert("glow".into(), glow);
    let mut r2 = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let scene = Scene {
        instances: vec![Instance::new(model("white", [None; 3], Some("glow")), Mat4::IDENTITY)],
        area: dark,
        ..Default::default()
    };
    let glowing = grey(&r2.render_image(&gpu, &assets, &scene, &camera, 64, 64));
    eprintln!("self-illumination map in the dark: {glowing}");
    assert!(glowing > 240.0);

    // Height map: the checkerboard shifts and the pits darken; no NaNs
    // (black) on the lit quad.
    let mut pits = mg_image::mtr::Mtr::default();
    pits.textures[4] = Some("pits_h".into());
    assets.materials.insert("pits".into(), pits);
    let mut r3 = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot3 = |m: Arc<GpuModel>| {
        let scene = Scene {
            instances: vec![Instance::new(m, Mat4::IDENTITY)],
            area: lit,
            ..Default::default()
        };
        r3.render_image(&gpu, &assets, &scene, &camera, 64, 64)
    };
    let flat_checker = shot3(model("checker", [None; 3], None));
    let displaced = shot3(model("checker", [None; 3], Some("pits")));
    let changed = flat_checker.data.iter().zip(&displaced.data).filter(|(a, b)| a != b).count();
    let black = (16..48)
        .flat_map(|y| (16..48).map(move |x| (x, y)))
        .filter(|&(x, y)| displaced.pixel(x, y)[..3] == [0, 0, 0])
        .count();
    eprintln!("height map: {changed} bytes differ, {black} black pixels");
    assert!(changed > 100 && black == 0);

    // An MTR named by the model: its normal map and roughness apply.
    let tilted = grey(&shot3(model("white", [None; 3], Some("tilted"))));
    let plain_again = grey(&shot3(model("white", [None; 3], None)));
    eprintln!("MTR normal map: {tilted} (plain {plain_again})");
    assert!(tilted > plain_again + 10.0);
}

/// A mesh that names material maps without a render hint is drawn as the
/// same mesh with none (the client draws it with `fslit`, which reads no
/// map): the maps the mesh names and those its material names alike. With
/// the hint they are read and the picture differs. A material's parameters
/// (Roughness and the like) are not this test's subject: the material here
/// names maps only.
#[test]
fn a_mesh_without_a_render_hint_draws_without_its_maps() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("white", [200, 200, 200, 255]);
    assets.solid("plus_u_n", [191, 128, 255, 255]);
    assets.solid("shiny_s", [255, 255, 255, 255]);
    let mut mtr = mg_image::mtr::Mtr::default();
    mtr.textures[1] = Some("plus_u_n".into());
    mtr.textures[2] = Some("shiny_s".into());
    assets.materials.insert("maps".into(), mtr);

    // (maps on the mesh, material naming maps, render hint)
    let card = |on_mesh: bool, material: bool, hint: bool| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source_uv = vec![0, 1, 2, 3];
        mesh.textures[0] = Some("white".into());
        if on_mesh {
            mesh.textures[1] = Some("plus_u_n".into());
            mesh.textures[2] = Some("shiny_s".into());
        }
        if material {
            mesh.material = Some("maps".into());
        }
        if hint {
            mesh.renderhint = Some("NormalAndSpecMapped".into());
        }
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let lit = AreaLight {
        ambient: Vec3::splat(0.02),
        diffuse: Vec3::splat(0.8),
        direction: Vec3::new(1.0, 0.0, 1.0).normalize(),
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |m: Arc<GpuModel>| {
        let scene = Scene {
            instances: vec![Instance::new(m, Mat4::IDENTITY)],
            area: lit,
            ..Default::default()
        };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64)
    };
    let plain = shot(card(false, false, false));
    let differing = |a: &mg_image::Rgba, b: &mg_image::Rgba| {
        a.data.iter().zip(&b.data).filter(|(x, y)| x != y).count()
    };
    for (name, on_mesh, material) in [
        ("the mesh's maps", true, false),
        ("the material's maps", false, true),
        ("both", true, true),
    ] {
        let no_hint = shot(card(on_mesh, material, false));
        let hinted = shot(card(on_mesh, material, true));
        eprintln!(
            "{name}: bytes differing from the plain card: no hint {}, hint {}",
            differing(&plain, &no_hint),
            differing(&plain, &hinted)
        );
        assert_eq!(plain.data, no_hint.data, "{name}, no hint: not read");
        assert!(differing(&plain, &hinted) > 100, "{name}, with the hint: read");
    }
}

/// Environment maps: a cube map (TXI `cube 1`, faces `name0`…`name5`)
/// reflects its up face on a mirror-like floor; a texture that names no
/// environment map reflects the object's (its alpha the reflectivity)
/// instead of being cut out; the base game's cube maps load.
#[test]
fn environment_maps_reflect() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    // Faces +X, -X, +Y, -Y, +Z (up: red), -Z (down: blue).
    let colours =
        [[40, 40, 40], [40, 40, 40], [40, 40, 40], [40, 40, 40], [255, 0, 0], [0, 0, 255]];
    for (i, c) in colours.iter().enumerate() {
        assets.solid(&format!("sky{i}"), [c[0], c[1], c[2], 255]);
    }
    assets.txis.insert("sky".into(), txi("cube 1\nfilerange 6\n"));
    // A mirror: grey, alpha 0 (fully reflective under the legacy rule).
    assets.solid("mirror", [128, 128, 128, 0]);
    assets.txis.insert("mirror".into(), txi("envmaptexture sky\n"));
    assets.solid("plain_clear", [128, 128, 128, 0]);
    assets.shaders.insert("fslit_nm".into(), "#define ENVIRONMENT_MAP 0\n".into());
    assets.shaders.insert("fslit_sm".into(), "#define ENVIRONMENT_MAP 1\n".into());
    let mtr = |text: &str| mg_image::mtr::Mtr::parse(text.as_bytes());
    assets.materials.insert("hair".into(), mtr("customshaderFS fslit_nm\ntransparency 1\n"));
    assets.materials.insert("solid".into(), mtr("customshaderFS fslit_nm\n"));
    assets.materials.insert("shiny".into(), mtr("customshaderFS fslit_sm\ntransparency 1\n"));

    let camera = Camera {
        // Steep: the reflected view points mostly up (+Z).
        eye: Vec3::new(0.0, -0.8, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let quad_with = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let lit =
        AreaLight { ambient: Vec3::splat(0.05), diffuse: Vec3::splat(0.05), direction: Vec3::Z };
    let mut shot = |inst: Instance| {
        let scene = Scene {
            instances: vec![inst],
            area: lit,
            background: [0.0, 1.0, 0.0],
            ..Default::default()
        };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64).pixel(32, 32)
    };
    let mirror = shot(Instance::new(quad_with("mirror"), Mat4::IDENTITY));
    eprintln!("mirror floor under a red sky: {mirror:?}");
    // Fully reflective under the legacy rule means metal: the reflection
    // takes the grey albedo's brightness, tinted by the sky.
    assert!(mirror[0] > mirror[2] + 8 && mirror[0] > mirror[1] + 8, "{mirror:?}");

    // No TXI environment map: cut out by its alpha, unless the object has
    // an environment map.
    let clear = shot(Instance::new(quad_with("plain_clear"), Mat4::IDENTITY));
    let object_env = shot(Instance {
        env_map: Some("sky".into()),
        ..Instance::new(quad_with("plain_clear"), Mat4::IDENTITY)
    });
    eprintln!("alpha 0 texture: alone {clear:?}, with the object's environment map {object_env:?}");
    assert_eq!(clear[..3], [0, 255, 0]);
    assert!(object_env[0] > object_env[1] + 8, "{object_env:?}");

    // An MTR naming a shader with the environment map switched off (the
    // game's `fslit_nm`): nothing is reflected. With `transparency` the
    // alpha is see-through again; without, the mesh is solid, in the
    // texture's own color.
    let mut with = |material: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some("plain_clear".into());
        mesh.material = Some(material.into());
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
        shot(Instance { env_map: Some("sky".into()), ..Instance::new(model, Mat4::IDENTITY) })
    };
    let (hair, solid, shiny) = (with("hair"), with("solid"), with("shiny"));
    eprintln!("no environment map in the shader: hair {hair:?}, solid {solid:?}; with: {shiny:?}");
    assert_eq!(hair[..3], [0, 255, 0], "see-through");
    assert!(solid[1] < 200 && solid[0].abs_diff(solid[1]) < 8, "solid grey: {solid:?}");
    assert!(shiny[0] > shiny[1] + 8, "{shiny:?}");

    // The base game's cube maps: TXI and six faces.
    if let Some(root) = mg_testkit::nwn_root() {
        let rm =
            mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
        use mg_render::Assets;
        for name in ["ttr01__env", "tno01__env"] {
            assert!(rm.txi(name).is_some_and(|t| t.cube()), "{name}");
            for i in 0..6 {
                assert!(Assets::texture(&rm, &format!("{name}{i}")).is_some(), "{name}{i}");
            }
        }
    } else {
        assert!(
            !mg_testkit::corpus_required(),
            "MOONGLOW_REQUIRE_CORPUS is set but no game install was found"
        );
    }
}

/// An ambient-only light (a player's vision light, `fx_light_clr`'s
/// `Low_Light_Vision`: 0.3 0.3 0.4, radius 11, 2.65 m up) lights a mesh
/// that reflects wholly in a dark area (ambient 0x080808, no diffuse)
/// several times brighter, and as much from below as from above (no N·L),
/// where a light of the same color that isn't ambient only lights it from
/// above alone; Moonglow's shader as the game's (Shaders off and on). The
/// client draws such a box's top 23.7 25.9 37.2 with the player's light
/// and 4.0 4.0 4.3 without (`the_player_s_light_lights_a_dark_scene` in
/// `client_render`).
#[test]
fn an_ambient_only_light_lights_a_reflecting_mesh_from_either_side() {
    let Some(gpu) = gpu() else { return };
    let root = mg_testkit::nwn_root();
    if root.is_none() {
        assert!(
            !mg_testkit::corpus_required(),
            "MOONGLOW_REQUIRE_CORPUS is set but no game install was found"
        );
    }
    let game = root.map(|root| {
        mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap()
    });
    // White, alpha 0: reflects wholly. The map: `chrome1`'s blue gray.
    let own = || {
        let mut own = TestAssets::default();
        own.solid("mirror", [255, 255, 255, 0]);
        own.solid("envblue", [178, 195, 211, 255]);
        own
    };
    let alone = own();
    let with_game = game.as_ref().map(|game| WithGameShaders { own: own(), game });
    let mut m = quad();
    let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
    mesh.textures[0] = Some("mirror".into());
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
    let instance =
        Instance { env_map: Some("envblue".into()), ..Instance::new(model, Mat4::IDENTITY) };
    let camera = Camera {
        eye: Vec3::new(0.0, -2.0, 3.0),
        target: Vec3::ZERO,
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let dark = AreaLight {
        ambient: Vec3::splat((8.0f32 / 255.0).powf(2.2)),
        diffuse: Vec3::ZERO,
        direction: Vec3::Z,
    };
    let light = |z: f32, ambient_only: bool| {
        PointLight::new(Vec3::new(0.0, 0.64, z), Vec3::new(0.3, 0.3, 0.4), 11.0, ambient_only, 3)
    };
    let cases = [
        ("none", None),
        ("above", Some(light(2.65, true))),
        ("below", Some(light(-2.65, true))),
        ("lit above", Some(light(2.65, false))),
        ("lit below", Some(light(-2.65, false))),
    ];
    let mut shots = Vec::new();
    for game_shaders in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = game_shaders;
        if game_shaders && game.is_none() {
            break;
        }
        let mut row = Vec::new();
        for (name, l) in &cases {
            let scene = Scene {
                instances: vec![instance.clone()],
                lights: l.iter().copied().collect(),
                area: dark,
                ..Default::default()
            };
            let img = match &with_game {
                Some(assets) => r.render_image(&gpu, assets, &scene, &camera, 64, 64),
                None => r.render_image(&gpu, &alone, &scene, &camera, 64, 64),
            };
            if game_shaders {
                assert_eq!(r.game_shader_failures(), &[]);
            }
            let p = img.pixel(32, 32);
            eprintln!("Shaders {}: {name} {p:?}", if game_shaders { "on" } else { "off" });
            row.push(p);
        }
        let [none, above, below, lit_above, lit_below] = row[..] else { unreachable!() };
        assert!(above[2] >= none[2].max(1) * 4, "lit several times: {none:?} {above:?}");
        assert!(above[2] > above[0] + 4, "in the light's blue: {above:?}");
        for c in 0..3 {
            assert!(above[c].abs_diff(below[c]) <= 1, "either side: {above:?} {below:?}");
        }
        assert!(lit_above[2] > lit_below[2] + 8, "N·L: {lit_above:?} {lit_below:?}");
        shots.push(row);
    }
    if let [off, on] = &shots[..] {
        for (a, b) in off.iter().zip(on) {
            for c in 0..3 {
                assert!(a[c].abs_diff(b[c]) <= 2, "Shaders off {a:?}, on {b:?}");
            }
        }
    }
}

/// A texture's `envmaptexture default` reflects the object's map where the
/// object names one, else the area's: on a placeable whose `Reflection`
/// is `default` (its map `chrome1`, `Instance::env_map_default`), the
/// area's, as the client draws it (`program_choice_in_the_client` with
/// `MG_LYING_ENVD=1 MG_REFLECTION=default`); its other meshes reflect
/// `chrome1`.
#[test]
fn a_texture_s_default_map_is_the_area_s_unless_the_object_names_one() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    // Two cube maps, red and blue above (the reflected view points up).
    for (name, up) in [("area_env", [255, 0, 0]), ("chrome1", [0, 0, 255])] {
        for i in 0..6 {
            let c = if i == 4 { up } else { [40, 40, 40] };
            assets.solid(&format!("{name}{i}"), [c[0], c[1], c[2], 255]);
        }
        assets.txis.insert(name.into(), txi("cube 1\nfilerange 6\n"));
    }
    assets.solid("mirror_default", [128, 128, 128, 0]);
    assets.txis.insert("mirror_default".into(), txi("envmaptexture default\n"));
    assets.solid("plain_clear", [128, 128, 128, 0]);
    assets.solid("mirror_named", [128, 128, 128, 0]);
    assets.txis.insert("mirror_named".into(), txi("envmaptexture area_env\n"));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.8, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let quad_with = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let lit =
        AreaLight { ambient: Vec3::splat(0.05), diffuse: Vec3::splat(0.05), direction: Vec3::Z };
    let mut shot_of = |model: Arc<GpuModel>, env: Option<&str>, default: bool| {
        let inst = Instance {
            env_map: env.map(str::to_string),
            env_map_default: default,
            ..Instance::new(model, Mat4::IDENTITY)
        };
        let scene = Scene {
            instances: vec![inst],
            area: lit,
            background: [0.0, 1.0, 0.0],
            env_map: Some("area_env".into()),
            ..Default::default()
        };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64).pixel(32, 32)
    };
    let mut shot =
        |texture: &str, env: Option<&str>, default: bool| shot_of(quad_with(texture), env, default);
    let red = |p: [u8; 4]| p[0] > p[2] + 8;
    let blue = |p: [u8; 4]| p[2] > p[0] + 8;
    // A placeable's `default`: the texture's `default` is the area's, its
    // plain texture the placeable's `chrome1`.
    let placeable = shot("mirror_default", Some("chrome1"), true);
    let plain = shot("plain_clear", Some("chrome1"), true);
    // A map the object names (here also `chrome1`): the texture's
    // `default` is it.
    let named = shot("mirror_default", Some("chrome1"), false);
    // No map of the object's, or its `default` (a creature's): the area's.
    let none = shot("mirror_default", None, false);
    let creature = shot("mirror_default", Some("default"), false);
    eprintln!(
        "texture default on: a placeable's default {placeable:?} (its plain texture {plain:?}), \
         a named map {named:?}, none {none:?}, a creature's default {creature:?}"
    );
    assert!(red(placeable), "{placeable:?}");
    assert!(blue(plain), "{plain:?}");
    assert!(blue(named), "{named:?}");
    assert!(red(none), "{none:?}");
    assert!(red(creature), "{creature:?}");
    // A map the texture names: the placeable's `default` keeps its own
    // `chrome1` over it (the client, read with a TXI naming a gradient),
    // where another object's reflects the named one.
    let named_over_default = shot("mirror_named", Some("chrome1"), true);
    let named_over_object = shot("mirror_named", Some("chrome1"), false);
    assert!(blue(named_over_default), "{named_over_default:?}");
    assert!(red(named_over_object), "{named_over_object:?}");
    // Two placeables of one model, one whose `Reflection` is `default`
    // and one naming `chrome1`: each its own (the surfaces kept for a
    // model left the flag out, and both took the first drawn's).
    let model = quad_with("mirror_default");
    let first = shot_of(model.clone(), Some("chrome1"), true);
    let second = shot_of(model.clone(), Some("chrome1"), false);
    let again = shot_of(model, Some("chrome1"), true);
    assert!(red(first) && blue(second) && red(again), "{first:?} {second:?} {again:?}");
}

/// A texture that takes no colors (a plain DDS or TGA: a custom head) is
/// one texture however many differently colored instances wear it (it was
/// read and uploaded once for every set of colors that asked for it,
/// under a name with the colors in it); a PLT is one a set of colors.
#[test]
fn a_plain_texture_is_kept_once_for_every_set_of_colors() {
    let Some(gpu) = gpu() else { return };
    /// `plain` takes no colors; the others do, each set its own picture
    /// (asked for by the name with the colors in it).
    struct Parts(TestAssets);
    impl mg_render::Assets for Parts {
        fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
            let (base, colors) = mg_render::split_colors(name);
            // (As the load order's: a plain texture whatever colors are
            // asked for, a PLT in them.)
            match (base, colors) {
                ("plain", _) => self.0.texture("plain"),
                ("plt", Some(c)) => self.0.texture(if c[0] == 1 { "red" } else { "blue" }),
                _ => None,
            }
        }
        fn takes_colors(&self, name: &str) -> bool {
            name != "plain"
        }
    }
    let mut assets = TestAssets::default();
    assets.solid("plain", [0, 255, 0, 255]);
    assets.solid("red", [255, 0, 0, 255]);
    assets.solid("blue", [0, 0, 255, 255]);
    let assets = Parts(assets);
    let head = |texture: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(texture.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let lit = AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z };
    for (texture, textures, left, right) in [("plain", 1, 1, 1), ("plt", 2, 0, 2)] {
        let model = head(texture);
        let worn = |x: f32, color: u8| Instance {
            plt_colors: Some([color; 10]),
            ..Instance::new(model.clone(), Mat4::from_translation(Vec3::new(x, 0.0, 0.0)))
        };
        let scene =
            Scene { instances: vec![worn(-1.5, 1), worn(1.5, 2)], area: lit, ..Default::default() };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        let image = r.render_image(&gpu, &assets, &scene, &camera, 64, 32);
        assert_eq!(r.texture_memory().textures, textures, "{texture}");
        // (Each drawn in its own: channel `left` and `right` the brightest.)
        let brightest = |p: [u8; 4]| (0..3).max_by_key(|&c| p[c]).unwrap();
        let (l, rt) = (image.pixel(25, 16), image.pixel(39, 16));
        assert_eq!((brightest(l), brightest(rt)), (left, right), "{texture}: {l:?} {rt:?}");
    }
}

#[test]
fn the_sky_is_behind_everything_beyond_the_far_plane_and_unfogged() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    // A white plane 500 m below the camera (five times its far plane),
    // the sky; a quad at the origin in front of it; fog everything red past
    // a metre.
    let sky = Instance::new(
        model.clone(),
        Mat4::from_translation(Vec3::new(0.0, 0.0, -500.0)) * Mat4::from_scale(Vec3::splat(2000.0)),
    );
    let scene = Scene {
        instances: vec![Instance::new(model, Mat4::IDENTITY)],
        area: AreaLight { ambient: Vec3::splat(0.2), diffuse: Vec3::ZERO, direction: Vec3::Z },
        fog: Some(mg_render::Fog { start: 0.0, end: 1.0, color: Vec3::new(1.0, 0.0, 0.0) }),
        sky: Some(sky),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -2.0, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    // Around the quad: the sky, white (unlit, not fogged).
    assert_eq!(img.pixel(0, 0), [255, 255, 255, 255]);
    // The quad, in front of it: fogged red.
    let px = img.pixel(32, 32);
    assert!(px[0] > 200 && px[1] < 60 && px[2] < 60, "{px:?}");
}

/// The horizon's fade is its colour times its texture, laid over the sky by
/// the texture's alpha, as the client's `fst` draws `skyfade1` (the
/// deferred sprint's fifth client batch, `reading_sky_fade`: the band of
/// `skyblurpoly` it shows is white, its alpha falling off; taken by its
/// red, the band was solid).
#[test]
fn the_sky_fade_is_laid_over_the_sky_by_its_alpha() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    // White, a quarter opaque.
    assets.solid("fade", [255, 255, 255, 64]);
    let quad_with = |bitmap: Option<&str>| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = bitmap.map(Into::into);
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    // A white sky far below the camera, the fade in front of it.
    let far = |z: f32| {
        Mat4::from_translation(Vec3::new(0.0, 0.0, z)) * Mat4::from_scale(Vec3::splat(2000.0))
    };
    let scene = Scene {
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        sky: Some(Instance::new(quad_with(None), far(-500.0))),
        sky_fade: Some((Instance::new(quad_with(Some("fade")), far(-400.0)), Vec3::X)),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let px = r.render_image(&gpu, &assets, &scene, &camera, 64, 64).pixel(32, 32);
    // Red over white by a quarter: (255, 191, 191).
    assert!(px[0] > 245 && (180..205).contains(&px[1]) && (180..205).contains(&px[2]), "{px:?}");
}

/// Moonglow's own shader leaves the picture's alpha as the scene cleared
/// it where it draws solid, as the game's programs' passes do: a layer
/// drawn by the `vertexalpha` effect without `transparency`, its vertex
/// alpha a half, and a sky whose texture has alpha (wrote theirs, and the
/// panel showed through the picture there, as through `mgv render`'s
/// PNG); and the sky is not cut where its texture's alpha is low (the
/// game's sky program is made with `NO_DISCARD`).
#[test]
fn a_solid_draw_leaves_the_picture_s_alpha() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.opaque("layer", [255, 0, 0]);
    let named = "customshadervs vertexalpha_vs\ncustomshaderfs vertexalpha_fs\n";
    assets.materials.insert("layer".into(), mg_image::mtr::Mtr::parse(named.as_bytes()));
    // (A sky a tenth opaque: below the cut.)
    assets.solid("thin", [0, 0, 255, 25]);
    let quad_with = |bitmap: &str, alpha: u8| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(bitmap.into());
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.colors = vec![[255, 255, 255, alpha]; 4];
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let far =
        Mat4::from_translation(Vec3::new(0.0, 0.0, -500.0)) * Mat4::from_scale(Vec3::splat(2000.0));
    let scene = Scene {
        instances: vec![Instance::new(quad_with("layer", 128), Mat4::IDENTITY)],
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        sky: Some(Instance::new(quad_with("thin", 255), far)),
        background: [0.0, 1.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 6.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    for samples in [1, 4] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        let image = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.drawn.game, 0, "Moonglow's own shader");
        // The layer, in the middle: red, the picture opaque there.
        let layer = image.pixel(32, 32);
        assert!(layer[0] > layer[1] + 100, "{samples} samples: the layer {layer:?}");
        // The sky, in a corner: its texture's blue, not the background
        // (green) it was cut to.
        let sky = image.pixel(3, 3);
        assert!(sky[2] > 200 && sky[1] < 60, "{samples} samples: the sky {sky:?}");
        let see_through = image.data.as_chunks::<4>().0.iter().filter(|p| p[3] != 255).count();
        assert_eq!(see_through, 0, "{samples} samples: pixels whose alpha is not the clear's");
    }
}

/// Anti-aliasing's counts: one always, four on every backend but OpenGL,
/// two, eight and sixteen where the adapter takes them for each target
/// (with its own format features, which the device asks for:
/// `OPTIONAL_FEATURES`).
#[test]
fn the_sample_counts_offered_are_the_adapter_s() {
    let Some(gpu) = gpu() else { return };
    let counts = sample_counts(&gpu);
    let _ = std::io::Write::write_fmt(
        &mut std::io::stdout(),
        format_args!("sample counts: {counts:?}\n"),
    );
    assert_eq!(counts.first(), Some(&1));
    let backend = gpu.device.adapter_info().backend;
    assert_eq!(counts.contains(&4), backend != wgpu::Backend::Gl, "{backend:?}: {counts:?}");
    let adapter = mg_render::headless_adapter().unwrap();
    let takes = |n: u32| {
        [wgpu::TextureFormat::Rgba8Unorm, mg_render::DEPTH_FORMAT, wgpu::TextureFormat::R8Unorm]
            .iter()
            .all(|f| adapter.get_texture_format_features(*f).flags.sample_count_supported(n))
    };
    let two = takes(2);
    let specific =
        gpu.device.features().contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    assert_eq!(
        specific,
        adapter.features().contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES),
        "asked for"
    );
    if !two || !specific || backend == wgpu::Backend::Gl {
        assert!(!counts.contains(&2), "{counts:?}");
    }
    for n in [8, 16] {
        if !takes(n) || !specific || backend == wgpu::Backend::Gl {
            assert!(!counts.contains(&n), "{n}: {counts:?}");
        }
    }
}

/// The scene's depths stay in the depth buffer: what a caller draws after
/// it, tested against them, is hidden where the scene is nearer.
#[test]
fn depth_is_kept_for_drawing_after_the_scene() {
    let Some(gpu) = gpu() else { return };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    // (The caller's own pipeline below draws into the targets with the
    // samples the device gives them: one on OpenGL, `Gpu::samples`.)
    let (size, samples) = (64, gpu.samples(4));
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let scene =
        Scene { instances: vec![Instance::new(model, Mat4::IDENTITY)], ..Default::default() };
    // From above: the quad fills the middle, at a depth of about 0.99.
    let camera = Camera::orbit(Vec3::ZERO, 4.0, 0.0, 1.5);
    let mut renderer = Renderer::new(&gpu, format, samples);
    let targets = Targets::new(&gpu, format, samples, size, size);
    renderer.render(
        &gpu,
        &NoAssets,
        &scene,
        &camera,
        targets.render_view(),
        targets.resolve_view(),
        &targets.depth,
        (size, size),
    );
    // Red over everything at depth 0.9999: behind the quad, before the
    // cleared background.
    let shader = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("after"),
        source: wgpu::ShaderSource::Wgsl(
            "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
                let p = array(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
                return vec4(p[i], 0.9999, 1.0);
            }
            @fragment fn fs() -> @location(0) vec4<f32> { return vec4(1.0, 0.0, 0.0, 1.0); }"
                .into(),
        ),
    });
    let pipeline = gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("after"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: samples, ..Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("after"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: targets.render_view(),
                resolve_target: targets.resolve_view(),
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
    }
    gpu.queue.submit([encoder.finish()]);
    let img = gpu.read_rgba(&targets.color);
    let px = |x: u32, y: u32| {
        let i = ((y * size + x) * 4) as usize;
        [img.data[i], img.data[i + 1], img.data[i + 2]]
    };
    let red = [255, 0, 0];
    assert_ne!(px(size / 2, size / 2), red, "the quad hides what is behind it");
    assert_eq!(px(1, 1), red, "the background does not");
}

#[test]
fn lines_hide_behind_meshes_but_not_under_the_ground_they_lie_on() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    // The ground, 6 m across, and a 2 m board 1 m above its middle.
    let ground = Instance::new(model.clone(), Mat4::from_scale(Vec3::new(3.0, 3.0, 1.0)));
    let board = Instance::new(model, Mat4::from_translation(Vec3::Z));
    let area = AreaLight { ambient: Vec3::splat(0.3), ..Default::default() };
    // A red line along the ground, under the board.
    let line = mg_render::Line {
        from: Vec3::new(-2.5, 0.0, 0.0),
        to: Vec3::new(2.5, 0.0, 0.0),
        color: [1.0, 0.0, 0.0, 1.0],
    };
    let scene =
        Scene { instances: vec![ground, board], area, lines: vec![line], ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, -4.0, 6.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (w, h) = (128, 128);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, w, h);
    save(&img, &mg_testkit::output_dir("render").join("lines.png"));
    let clip = camera.projection(1.0) * camera.view();
    let red_near = |p: Vec3| {
        let ndc = clip.project_point3(p);
        let x = ((ndc.x + 1.0) / 2.0 * w as f32) as i32;
        let y = ((1.0 - ndc.y) / 2.0 * h as f32) as i32;
        (-2..=2).any(|dy| {
            (-2..=2).any(|dx| {
                let [r, g, _, _] = img.pixel((x + dx) as u32, (y + dy) as u32);
                r > g.saturating_add(100)
            })
        })
    };
    // On the open ground: shown.
    assert!(red_near(Vec3::new(-2.0, 0.0, 0.0)));
    assert!(red_near(Vec3::new(2.0, 0.0, 0.0)));
    // Under the board: hidden.
    assert!(!red_near(Vec3::new(0.0, 0.0, 0.0)));
}

/// A line shape's copies (`Scene::line_shapes`, Sound Ranges' spheres)
/// draw what their lines would, moved and scaled, given one by one; the
/// shape's lines kept on the GPU from frame to frame, and another shape
/// in their place drawn as it is.
#[test]
fn a_line_shape_s_copies_draw_what_their_lines_would() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let ground = Instance::new(model, Mat4::from_scale(Vec3::new(4.0, 4.0, 1.0)));
    let area = AreaLight { ambient: Vec3::splat(0.3), ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, -5.0, 6.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // (Halves, quarters and whole metres: the ends where they are drawn
    // are the same numbers either way.)
    let star: Arc<[[Vec3; 2]]> = Arc::new([
        [Vec3::new(-0.5, 0.0, 0.0), Vec3::new(0.5, 0.0, 0.0)],
        [Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.5, 0.0)],
        [Vec3::new(-0.25, -0.25, 0.5), Vec3::new(0.25, 0.25, 0.5)],
    ]);
    let square: Arc<[[Vec3; 2]]> = Arc::new([
        [Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, -0.5, 0.0)],
        [Vec3::new(0.5, -0.5, 0.0), Vec3::new(0.5, 0.5, 0.0)],
        [Vec3::new(0.5, 0.5, 0.0), Vec3::new(-0.5, 0.5, 0.0)],
        [Vec3::new(-0.5, 0.5, 0.0), Vec3::new(-0.5, -0.5, 0.0)],
    ]);
    let copies = vec![
        LineCopy { offset: Vec3::new(-2.0, 0.0, 0.0), scale: 2.0, color: [1.0, 0.0, 0.0, 1.0] },
        LineCopy { offset: Vec3::new(1.0, 1.0, 0.0), scale: 1.0, color: [0.0, 1.0, 0.0, 1.0] },
        LineCopy { offset: Vec3::new(1.5, -1.5, 0.25), scale: 0.5, color: [1.0, 1.0, 0.0, 0.5] },
    ];
    let given = |shape: &Arc<[[Vec3; 2]]>| -> Vec<mg_render::Line> {
        copies
            .iter()
            .flat_map(|c| {
                shape.iter().map(|[a, b]| mg_render::Line {
                    from: c.offset + *a * c.scale,
                    to: c.offset + *b * c.scale,
                    color: c.color,
                })
            })
            .collect()
    };
    let (w, h) = (160, 128);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let base = Scene { instances: vec![ground], area, ..Default::default() };
    let mut shot = |scene: &Scene| r.render_image(&gpu, &NoAssets, scene, &camera, w, h);
    let bare = shot(&base);
    for shape in [&star, &square] {
        let lines = shot(&Scene { lines: given(shape), ..base.clone() });
        let shapes = Scene {
            line_shapes: vec![LineShape { lines: shape.clone(), copies: copies.clone() }],
            ..base.clone()
        };
        let (first, again) = (shot(&shapes), shot(&shapes));
        assert!(lines.data != bare.data, "the lines are drawn");
        assert!(first.data == lines.data, "copies of a shape draw its lines");
        assert!(again.data == lines.data, "and again, its lines kept");
    }
    // Drawn no more: nothing of it.
    assert!(shot(&base).data == bare.data);
}

/// What the fill tests draw on: a 6 m ground, a camera looking down at it,
/// and where a world point lands in the picture.
struct FillRig {
    gpu: Gpu,
    model: Arc<GpuModel>,
    camera: Camera,
}

const FILL_SIZE: (u32, u32) = (128, 128);

impl FillRig {
    fn new() -> Option<FillRig> {
        let gpu = gpu()?;
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
        let camera = Camera {
            eye: Vec3::new(0.0, -4.0, 6.0),
            target: Vec3::ZERO,
            fov_y: 0.8,
            near: 0.1,
            far: 100.0,
        };
        Some(FillRig { gpu, model, camera })
    }

    /// The ground; and with `board`, a 2 m board a metre above its middle.
    fn scene(&self, board: bool) -> Scene {
        let mut instances =
            vec![Instance::new(self.model.clone(), Mat4::from_scale(Vec3::new(3.0, 3.0, 1.0)))];
        if board {
            instances.push(Instance::new(self.model.clone(), Mat4::from_translation(Vec3::Z)));
        }
        let area = AreaLight { ambient: Vec3::splat(0.3), ..Default::default() };
        Scene { instances, area, ..Default::default() }
    }

    fn pixel_of(&self, img: &mg_image::Rgba, p: Vec3) -> [u8; 4] {
        let ndc = (self.camera.projection(1.0) * self.camera.view()).project_point3(p);
        let x = ((ndc.x + 1.0) / 2.0 * img.width as f32) as u32;
        let y = ((1.0 - ndc.y) / 2.0 * img.height as f32) as u32;
        img.pixel(x, y)
    }

    /// Of 1, 4 and 8 samples, those the device has (a Mac's has no 8).
    fn samples(&self) -> Vec<u32> {
        let counts = sample_counts(&self.gpu);
        [1, 4, 8].into_iter().filter(|n| counts.contains(n)).collect()
    }

    fn shot(&self, samples: u32, scene: &Scene) -> mg_image::Rgba {
        let mut r = Renderer::new(&self.gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        r.render_image(&self.gpu, &NoAssets, scene, &self.camera, FILL_SIZE.0, FILL_SIZE.1)
    }
}

/// A square of side `2 * half` about `(x, y, z)`.
fn square_at(x: f32, y: f32, z: f32, half: f32) -> Arc<[[Vec3; 3]]> {
    Fill::fan(&[
        Vec3::new(x - half, y - half, z),
        Vec3::new(x + half, y - half, z),
        Vec3::new(x + half, y + half, z),
        Vec3::new(x - half, y + half, z),
    ])
}

/// Retail's transition floor, about (4, 7, 230) at 0.28 (in 0..255).
const RETAIL_FILL: [f32; 4] = [4.0 / 255.0, 7.0 / 255.0, 230.0 / 255.0, 0.28];

/// A fill over a plain floor reads the floor blended with the fill's
/// color at its alpha, at 1, 4 and 8 samples (those the device has); the picture of it before and
/// after goes to the test output.
#[test]
fn a_fill_over_the_floor_reads_the_blended_color() {
    let Some(rig) = FillRig::new() else { return };
    let base = rig.scene(false);
    let triangles = square_at(0.0, 0.0, 0.0, 1.5);
    let filled = Scene { fills: vec![Fill { triangles, color: RETAIL_FILL }], ..base.clone() };
    for samples in rig.samples() {
        let bare = rig.shot(samples, &base);
        let img = rig.shot(samples, &filled);
        let (before, after) = (
            rig.pixel_of(&bare, Vec3::new(0.2, 0.3, 0.0)),
            rig.pixel_of(&img, Vec3::new(0.2, 0.3, 0.0)),
        );
        let a = RETAIL_FILL[3];
        for c in 0..3 {
            let want = f32::from(before[c]) * (1.0 - a) + RETAIL_FILL[c] * 255.0 * a;
            assert!(
                (f32::from(after[c]) - want).abs() <= 2.0,
                "{samples}x channel {c}: {after:?} from {before:?}, wanted {want}"
            );
        }
        // Outside the square: the floor as it was.
        let out = Vec3::new(2.4, 2.4, 0.0);
        assert_eq!(rig.pixel_of(&bare, out), rig.pixel_of(&img, out), "{samples}x");
        if samples == 4 {
            let dir = mg_testkit::output_dir("render");
            save(&bare, &dir.join("fill-before.png"));
            save(&img, &dir.join("fill-after.png"));
        }
    }
}

/// Behind a nearer opaque mesh, a fill is hidden (the depth test).
#[test]
fn a_fill_is_hidden_behind_a_nearer_mesh() {
    let Some(rig) = FillRig::new() else { return };
    let base = rig.scene(true);
    let filled = Scene {
        fills: vec![Fill { triangles: square_at(0.0, 0.0, 0.0, 2.5), color: RETAIL_FILL }],
        ..base.clone()
    };
    for samples in rig.samples() {
        let (bare, img) = (rig.shot(samples, &base), rig.shot(samples, &filled));
        let under = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(rig.pixel_of(&bare, under), rig.pixel_of(&img, under), "{samples}x hidden");
        let open = Vec3::new(2.0, 2.0, 0.0);
        assert_ne!(rig.pixel_of(&bare, open), rig.pixel_of(&img, open), "{samples}x shown");
    }
}

/// A fill writes no depth: a line drawn after it, behind it, still shows.
#[test]
fn a_fill_does_not_hide_what_is_drawn_behind_it_later() {
    let Some(rig) = FillRig::new() else { return };
    let base = rig.scene(false);
    // The fill a metre above the ground, a red line along the ground
    // under it.
    let fills = vec![Fill { triangles: square_at(0.0, 0.0, 1.0, 1.5), color: RETAIL_FILL }];
    let line = mg_render::Line {
        from: Vec3::new(-1.0, 0.0, 0.0),
        to: Vec3::new(1.0, 0.0, 0.0),
        color: [1.0, 0.0, 0.0, 1.0],
    };
    let filled = Scene { fills: fills.clone(), ..base.clone() };
    let both = Scene { fills, lines: vec![line], ..base };
    for samples in rig.samples() {
        let (a, b) = (rig.shot(samples, &filled), rig.shot(samples, &both));
        let ndc = (rig.camera.projection(1.0) * rig.camera.view()).project_point3(Vec3::ZERO);
        let x = ((ndc.x + 1.0) / 2.0 * b.width as f32) as i32;
        let y = ((1.0 - ndc.y) / 2.0 * b.height as f32) as i32;
        let red = |img: &mg_image::Rgba| {
            (-2..=2).any(|dy| {
                (-2..=2).any(|dx| {
                    let [r, g, _, _] = img.pixel((x + dx) as u32, (y + dy) as u32);
                    r > g.saturating_add(100)
                })
            })
        };
        assert!(red(&b), "{samples}x the line shows");
        assert!(!red(&a), "{samples}x and is the line's");
    }
}

/// No fills, or a fill of no triangles, draw nothing; a still fill's
/// triangles are sent once, and sent again for another `Arc`.
#[test]
fn an_empty_fill_list_draws_nothing_and_a_still_fill_is_sent_once() {
    let Some(rig) = FillRig::new() else { return };
    let base = rig.scene(false);
    let bare = rig.shot(4, &base);
    let empty: Arc<[[Vec3; 3]]> = Arc::from(Vec::new());
    let nothing =
        Scene { fills: vec![Fill { triangles: empty, color: RETAIL_FILL }], ..base.clone() };
    assert!(rig.shot(4, &nothing).data == bare.data);
    assert!(rig.shot(4, &Scene { fills: Vec::new(), ..base.clone() }).data == bare.data);
    assert!(Fill::fan(&[Vec3::X, Vec3::Y]).is_empty());

    let mut r = Renderer::new(&rig.gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let (w, h) = FILL_SIZE;
    // (A view's targets: what a view keeps is kept for them.)
    let targets = Targets::new(&rig.gpu, wgpu::TextureFormat::Rgba8Unorm, 4, w, h);
    let render = |r: &mut Renderer, scene: &Scene| {
        r.render_targets(&rig.gpu, &NoAssets, scene, &rig.camera, &targets);
        rig.gpu.read_rgba(&targets.color)
    };
    let triangles = square_at(0.0, 0.0, 0.0, 1.5);
    let scene = Scene {
        fills: vec![Fill { triangles: triangles.clone(), color: RETAIL_FILL }],
        ..base.clone()
    };
    let mut sent = Vec::new();
    let mut shots = Vec::new();
    for _ in 0..2 {
        shots.push(render(&mut r, &scene));
        sent.push((r.drawn.fills, r.drawn.fills_sent));
    }
    assert_eq!(sent, [(1, 1), (1, 0)], "sent once, then kept");
    assert!(shots[0].data == shots[1].data);
    // Another color on the same triangles: no new triangles.
    let recolored =
        Scene { fills: vec![Fill { triangles, color: [1.0, 0.0, 0.0, 0.5] }], ..base.clone() };
    let img = render(&mut r, &recolored);
    assert_eq!(r.drawn.fills_sent, 0);
    assert!(img.data != shots[0].data);
    // The same numbers in another `Arc`: sent again; none: let go.
    let again = Scene {
        fills: vec![Fill { triangles: square_at(0.0, 0.0, 0.0, 1.5), color: RETAIL_FILL }],
        ..base.clone()
    };
    render(&mut r, &again);
    assert_eq!(r.drawn.fills_sent, 1);
    render(&mut r, &base);
    assert_eq!((r.drawn.fills, r.drawn.fills_sent), (0, 0));
}

/// A box from `min` to `max` (the unit cube put there: [`BoxCopy`]'s
/// transform), a line alone.
fn plain_box(min: Vec3, max: Vec3, width: f32, color: [f32; 4]) -> BoxCopy {
    BoxCopy {
        transform: Mat4::from_translation(min) * Mat4::from_scale(max - min),
        line: BoxStroke { width, color },
        edge: None,
    }
}

/// [`plain_box`] with a line `line` wide over an edge `edge` wide.
fn edged_box(min: Vec3, max: Vec3, line: BoxStroke, edge: BoxStroke) -> BoxCopy {
    BoxCopy { edge: Some(edge), line, ..plain_box(min, max, 0.0, [0.0; 4]) }
}

/// Where `p` is in a picture `w` by `h` from `camera`: pixels from its
/// upper left.
fn on_picture(camera: &Camera, w: u32, h: u32, p: Vec3) -> glam::Vec2 {
    let ndc = (camera.projection(w as f32 / h as f32) * camera.view()).project_point3(p);
    glam::Vec2::new((ndc.x + 1.0) / 2.0 * w as f32, (1.0 - ndc.y) / 2.0 * h as f32)
}

/// Boxes (`Scene::boxes`) lie over the whole picture, a mesh in front of
/// them too (no depth test), whether the meshes are drawn by Moonglow's
/// own shaders or the game's, into a picture of one sample or into a
/// view's targets of each count Anti-aliasing offers (with their
/// framebuffer copies).
#[test]
fn a_box_is_drawn_over_the_mesh_in_front_of_it() {
    let Some(gpu) = gpu() else { return };
    let assets = clip_space_assets();
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // A red board 6 m across standing 3 m in front of a 2 m box.
    let board = standing_quad(&gpu, "red", Vec3::new(0.0, -3.0, 1.0), 3.0);
    let green = [0.0, 1.0, 0.0, 1.0];
    let boxed = plain_box(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 2.0), 3.0, green);
    let base = Scene { instances: vec![board], ..Default::default() };
    let scene = Scene { boxes: vec![boxed], ..base.clone() };
    let size = 96;
    // The box's front face's left edge, halfway up, and its middle.
    let edge = on_picture(&camera, size, size, Vec3::new(-1.0, 0.0, 1.0));
    let (ex, ey) = (edge.x.round() as u32, edge.y.round() as u32);
    let runs: Vec<(bool, u32)> = std::iter::once((false, 1))
        .chain(sample_counts(&gpu).into_iter().map(|n| (true, n)))
        .collect();
    for game_shaders in [false, true] {
        for &(into_targets, samples) in &runs {
            let format = wgpu::TextureFormat::Rgba8Unorm;
            let mut r = Renderer::new(&gpu, format, samples);
            r.game_shaders = game_shaders;
            let shot = |r: &mut Renderer, scene: &Scene| {
                if !into_targets {
                    return r.render_image(&gpu, &assets, scene, &camera, size, size);
                }
                let targets = Targets::new(&gpu, format, samples, size, size);
                r.render_targets(&gpu, &assets, scene, &camera, &targets);
                gpu.read_rgba(&targets.color)
            };
            let bare = shot(&mut r, &base);
            let img = shot(&mut r, &scene);
            let name = format!("boxes_over_a_mesh_{game_shaders}_{into_targets}_{samples}.png");
            save(&img, &mg_testkit::output_dir("render").join(name));
            let what =
                format!("game shaders {game_shaders}, targets {into_targets}, {samples} samples");
            assert_eq!(r.drawn.game > 0, game_shaders, "{what}: {:?}", r.drawn);
            assert_eq!((r.drawn.boxes, r.drawn.box_draws), (1, 1), "{what}");
            // (The board as either shader lights it: red.)
            let red = |[r, g, b, _]: [u8; 4]| r > g.saturating_add(40) && r > b.saturating_add(40);
            assert!(red(bare.pixel(ex, ey)), "{what}: the board is there");
            assert_eq!(img.pixel(ex, ey), [0, 255, 0, 255], "{what}: the box over it");
            assert!(red(img.pixel(size / 2, size / 2)), "{what}: inside the box, the board");
            assert_eq!(img.pixel(size / 2, size / 2), bare.pixel(size / 2, size / 2), "{what}");
        }
    }
}

/// An outline (`Scene::outlines`) is drawn as a box's lines are: over the
/// mesh in front of it, each line as wide as asked; the box's twelve edges
/// as an outline draw the box's very picture, and again with its lines
/// kept on the GPU; drawn no more, nothing of it.
#[test]
fn an_outline_is_drawn_as_a_box_s_lines() {
    let Some(gpu) = gpu() else { return };
    let assets = clip_space_assets();
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let board = standing_quad(&gpu, "red", Vec3::new(0.0, -3.0, 1.0), 3.0);
    let green = [0.0, 1.0, 0.0, 1.0];
    let (min, max) = (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 2.0));
    let base = Scene { instances: vec![board], ..Default::default() };
    let boxed = Scene { boxes: vec![plain_box(min, max, 3.0, green)], ..base.clone() };
    let corner = |i: usize| {
        let pick = |bit: usize, axis: usize| if i & bit == 0 { min[axis] } else { max[axis] };
        Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2))
    };
    let edges = [(0, 1), (1, 3), (3, 2), (2, 0), (4, 5), (5, 7), (7, 6), (6, 4), (0, 4), (1, 5)];
    let edges = edges.into_iter().chain([(2, 6), (3, 7)]);
    let lines: Arc<[[Vec3; 2]]> = edges.map(|(a, b)| [corner(a), corner(b)]).collect();
    let line = mg_render::BoxStroke { width: 3.0, color: green };
    let outlined = Scene { outlines: vec![Outline { lines, line }], ..base.clone() };
    let size = 96;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(&gpu, format, 1);
    let mut shot = |scene: &Scene| {
        let targets = Targets::new(&gpu, format, 1, size, size);
        r.render_targets(&gpu, &assets, scene, &camera, &targets);
        (gpu.read_rgba(&targets.color), r.drawn.outlines)
    };
    let (bare, _) = shot(&base);
    let (as_box, _) = shot(&boxed);
    let (first, drawn) = shot(&outlined);
    let (again, _) = shot(&outlined);
    save(&first, &mg_testkit::output_dir("render").join("outline_over_a_mesh.png"));
    assert_eq!(drawn, 1, "one outline, one draw");
    assert!(first.data != bare.data, "the outline is drawn");
    assert!(first.data == as_box.data, "as the box's lines");
    assert!(again.data == first.data, "and again, its lines kept");
    let edge = on_picture(&camera, size, size, Vec3::new(-1.0, 0.0, 1.0));
    let (ex, ey) = (edge.x.round() as u32, edge.y.round() as u32);
    assert_eq!(first.pixel(ex, ey), [0, 255, 0, 255], "over the board in front of it");
    let (gone, drawn) = shot(&base);
    assert!(gone.data == bare.data && drawn == 0, "drawn no more: nothing of it");
}

/// How much of each pixel of row `y` from `x0` to `x1` a channel holds
/// (0 to 1).
fn row_of(img: &mg_image::Rgba, y: u32, x0: u32, x1: u32, channel: usize) -> Vec<f32> {
    (x0..x1).map(|x| img.pixel(x, y)[channel] as f32 / 255.0).collect()
}

/// A box's line and its edge are as wide as they are asked to be, in the
/// picture's pixels (each pixel's share of them, summed across a row:
/// their soft edges counted for what they cover), the line in the edge's
/// middle with as much of the edge to either side; and a line alone too.
#[test]
fn a_box_s_line_and_its_edge_are_as_wide_as_asked() {
    let Some(gpu) = gpu() else { return };
    // Face on, the front face's left edge upright, its back face well in
    // from it.
    let camera = Camera {
        eye: Vec3::new(0.0, -5.0, 0.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (min, max) = (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 10.0, 1.0));
    let size = 128;
    let left = on_picture(&camera, size, size, Vec3::new(-1.0, 0.0, 0.0)).x;
    let back = on_picture(&camera, size, size, Vec3::new(-1.0, 10.0, 0.0)).x;
    assert!(back - left > 15.0, "{left} {back}");
    let (x0, x1) = ((left - 8.0) as u32, (left + 8.0) as u32);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    // (Black: the line green, the edge red, at half its strength.)
    let line = |width| BoxStroke { width, color: [0.0, 1.0, 0.0, 1.0] };
    let edge = |width| BoxStroke { width, color: [0.5, 0.0, 0.0, 1.0] };
    let near = |a: f32, b: f32, what: &str| assert!((a - b).abs() < 0.08, "{what}: {a} for {b}");
    for (l, e) in [(1.0, 3.0), (2.0, 4.0), (1.5, 5.5)] {
        let scene =
            Scene { boxes: vec![edged_box(min, max, line(l), edge(e))], ..Default::default() };
        let img = r.render_image(&gpu, &NoAssets, &scene, &camera, size, size);
        save(&img, &mg_testkit::output_dir("render").join(format!("box_widths_{l}_{e}.png")));
        assert_eq!(r.drawn.box_draws, 2);
        for y in [size / 2 - 10, size / 2, size / 2 + 10] {
            let green = row_of(&img, y, x0, x1, 1);
            let red: Vec<f32> = row_of(&img, y, x0, x1, 0).iter().map(|v| v / 0.5).collect();
            near(green.iter().sum(), l, "the line's width");
            let all: f32 = green.iter().zip(&red).map(|(g, r)| g + r).sum();
            near(all, e, "the edge's width");
            // The line's middle, and the edge seen to either side of it.
            let middle = left - x0 as f32;
            let side = |range: std::ops::Range<usize>| -> f32 { red[range].iter().sum() };
            let at = middle.round() as usize;
            let (before, after) = (side(0..at), side(at..red.len()));
            near(before, (e - l) / 2.0, "the edge before the line");
            near(after, (e - l) / 2.0, "the edge after the line");
        }
    }
    // A plain box's line: 1.5 pixels, no edge.
    let plain = plain_box(min, max, 1.5, [0.0, 1.0, 0.0, 1.0]);
    let img = r.render_image(
        &gpu,
        &NoAssets,
        &Scene { boxes: vec![plain], ..Default::default() },
        &camera,
        size,
        size,
    );
    assert_eq!(r.drawn.box_draws, 1, "no edges, no draw of them");
    let green = row_of(&img, size / 2, x0, x1, 1);
    near(green.iter().sum(), 1.5, "a plain box's line");
    assert!(row_of(&img, size / 2, x0, x1, 0).iter().all(|v| *v == 0.0));
}

/// Every copy's edge lies under every copy's line, not each copy's edge
/// under its own line alone: a later copy's wide edge over the same box
/// leaves an earlier copy's line whole on it. And a copy without an edge
/// draws none when others in the frame have one.
#[test]
fn every_box_s_edge_lies_under_every_box_s_line() {
    let Some(gpu) = gpu() else { return };
    let camera = Camera {
        eye: Vec3::new(0.0, -5.0, 0.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let size = 128;
    let (min, max) = (Vec3::new(-1.8, 0.0, -1.0), Vec3::new(-0.6, 10.0, 1.0));
    let green = BoxStroke { width: 3.0, color: [0.0, 1.0, 0.0, 1.0] };
    let first = edged_box(min, max, green, BoxStroke { width: 5.0, color: [1.0, 0.0, 0.0, 1.0] });
    // (The same box after it, its blue edge wide enough to cover the first's
    // line, and its own line narrow.)
    let wide = BoxStroke { width: 9.0, color: [0.0, 0.0, 1.0, 1.0] };
    let second = edged_box(min, max, BoxStroke { width: 1.0, ..green }, wide);
    // (A plain box to the right, after both.)
    let (pmin, pmax) = (Vec3::new(0.6, 0.0, -1.0), Vec3::new(1.8, 10.0, 1.0));
    let plain = plain_box(pmin, pmax, 1.5, [1.0, 1.0, 0.0, 1.0]);
    let scene = Scene { boxes: vec![first, second, plain], ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, size, size);
    save(&img, &mg_testkit::output_dir("render").join("boxes_paint_order.png"));
    assert_eq!((r.drawn.boxes, r.drawn.box_draws), (3, 2));
    let y = size / 2;
    // The first box's left edge: its line whole, over the second's edge.
    let left = on_picture(&camera, size, size, Vec3::new(min.x, 0.0, 0.0));
    assert_eq!(img.pixel(left.x as u32, y), [0, 255, 0, 255], "the line under an edge");
    assert!(img.pixel(left.x as u32 - 4, y)[2] > 200, "the second's edge beside it");
    // The plain box's left edge: its line, no edge's red or blue about it.
    let at = on_picture(&camera, size, size, Vec3::new(pmin.x, 0.0, 0.0)).x as u32;
    let row: Vec<[u8; 4]> = (at - 4..at + 5).map(|x| img.pixel(x, y)).collect();
    assert!(row.iter().any(|p| p[0] > 200 && p[1] > 200), "the plain line: {row:?}");
    assert!(row.iter().all(|p| p[0] == p[1] && p[2] == 0), "nothing but yellow: {row:?}");
}

/// The distance from `p` to the segment `a` to `b`.
fn to_segment(p: glam::Vec2, a: glam::Vec2, b: glam::Vec2) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

/// A box the eye stands in: the edges that pass behind it are cut at the
/// near plane, drawn only in front of it (every pixel of the box's color
/// near an edge as cut on the CPU, no streak across the picture), and a
/// box wholly behind the eye draws nothing.
#[test]
fn a_box_across_the_near_plane_draws_only_its_part_in_front() {
    let Some(gpu) = gpu() else { return };
    let camera = Camera {
        eye: Vec3::new(0.3, -5.0, 0.2),
        target: Vec3::new(0.0, 0.0, 0.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (w, h) = (160, 120);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let green = [0.0, 1.0, 0.0, 1.0];
    let (min, max) = (Vec3::new(-1.0, -10.0, -1.0), Vec3::new(1.0, 10.0, 1.0));
    let scene = Scene { boxes: vec![plain_box(min, max, 2.0, green)], ..Default::default() };
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, w, h);
    save(&img, &mg_testkit::output_dir("render").join("box_across_the_near_plane.png"));
    // The edges as the renderer should cut them, on the picture.
    let clip = camera.projection(w as f32 / h as f32) * camera.view();
    let corners = mg_render::box_corners(min, max).map(|p| clip * p.extend(1.0));
    let mut segments = Vec::new();
    for (a, b) in [
        (0, 1),
        (1, 3),
        (3, 2),
        (2, 0),
        (4, 5),
        (5, 7),
        (7, 6),
        (6, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ] {
        let (mut a, mut b) = (corners[a], corners[b]);
        if a.z < 0.0 && b.z < 0.0 {
            continue;
        }
        if a.z < 0.0 {
            a = a.lerp(b, a.z / (a.z - b.z));
        } else if b.z < 0.0 {
            b = b.lerp(a, b.z / (b.z - a.z));
        }
        let px = |c: glam::Vec4| {
            glam::Vec2::new((c.x / c.w + 1.0) / 2.0 * w as f32, (1.0 - c.y / c.w) / 2.0 * h as f32)
        };
        segments.push((px(a), px(b)));
    }
    let mut drawn = 0;
    for y in 0..h {
        for x in 0..w {
            if img.pixel(x, y)[1] == 0 {
                continue;
            }
            drawn += 1;
            let p = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let nearest =
                segments.iter().map(|(a, b)| to_segment(p, *a, *b)).fold(f32::MAX, f32::min);
            assert!(nearest < 2.0, "a pixel of the box at ({x}, {y}), {nearest} from its edges");
        }
    }
    // The four long edges come in from beyond the picture's corners to the
    // far face, which is whole.
    assert!(drawn > 300, "{drawn} pixels drawn");
    let far = on_picture(&camera, w, h, Vec3::new(-1.0, 10.0, 0.0));
    assert!(img.pixel(far.x as u32, far.y as u32)[1] > 100, "the far face's left edge");
    // Wholly behind the eye: nothing.
    let behind = Scene {
        boxes: vec![plain_box(Vec3::new(-1.0, -9.0, -1.0), Vec3::new(1.0, -7.0, 1.0), 2.0, green)],
        ..Default::default()
    };
    let bare = r.render_image(&gpu, &NoAssets, &Scene::default(), &camera, w, h);
    assert!(r.render_image(&gpu, &NoAssets, &behind, &camera, w, h).data == bare.data);
}

/// Thousands of boxes are drawn by two draws, their edges' and their
/// lines', whatever their number; and a scene without boxes is drawn to
/// the bit as before, by none, after a frame with them too.
#[test]
fn thousands_of_boxes_are_two_draws_and_none_are_none() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let ground = Instance::new(model, Mat4::from_scale(Vec3::new(30.0, 30.0, 1.0)));
    let area = AreaLight { ambient: Vec3::splat(0.4), ..Default::default() };
    let base = Scene { instances: vec![ground], area, ..Default::default() };
    let camera = Camera::orbit(Vec3::ZERO, 50.0, -0.6, 0.9);
    let line = BoxStroke { width: 1.0, color: [0.4, 0.7, 1.0, 0.9] };
    let edge = BoxStroke { width: 3.0, color: [0.0, 0.0, 0.0, 0.6] };
    let boxes: Vec<BoxCopy> = (0..3000)
        .map(|i| {
            let at = Vec3::new((i % 60) as f32 - 30.0, (i / 60) as f32 - 25.0, 0.0);
            let (min, max) = (at, at + Vec3::new(0.6, 0.6, 0.8));
            // (Every third plain: the edges' draw leaves them out.)
            if i % 3 == 0 {
                plain_box(min, max, 1.5, [1.0, 0.8, 0.3, 1.0])
            } else {
                edged_box(min, max, line, edge)
            }
        })
        .collect();
    let (w, h) = (256, 192);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let bare = r.render_image(&gpu, &NoAssets, &base, &camera, w, h);
    assert_eq!((r.drawn.boxes, r.drawn.box_draws), (0, 0));
    let scene = Scene { boxes: boxes.clone(), ..base.clone() };
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, w, h);
    save(&img, &mg_testkit::output_dir("render").join("boxes_thousands.png"));
    assert_eq!((r.drawn.boxes, r.drawn.box_draws), (3000, 2));
    assert!(img.data != bare.data);
    let plain: Vec<BoxCopy> = boxes.iter().filter(|b| b.edge.is_none()).copied().collect();
    r.render_image(&gpu, &NoAssets, &Scene { boxes: plain, ..base.clone() }, &camera, w, h);
    assert_eq!((r.drawn.boxes, r.drawn.box_draws), (1000, 1));
    let after = r.render_image(&gpu, &NoAssets, &base, &camera, w, h);
    assert_eq!((r.drawn.boxes, r.drawn.box_draws), (0, 0));
    assert!(after.data == bare.data, "no boxes: the picture as without them");
}

/// Plain boxes (1.5 pixels in their kinds' colors) and selected ones (a
/// pixel's line in the selection's color over a dark edge three wide, as
/// `handles::box_lines` draws them) side by side over a lit ground and
/// a few boards, to compare with the egui boxes: written whole and four
/// times larger to `target/test-output/render/boxes_plain_and_selected*.png`.
#[test]
fn plain_and_selected_boxes_side_by_side() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let ground = Instance::new(model, Mat4::from_scale(Vec3::new(8.0, 8.0, 1.0)));
    let gray = colored_quad(&gpu, [0.6, 0.6, 0.6]);
    let boards: Vec<Instance> = (0..4)
        .map(|i| {
            let at = Vec3::new(i as f32 * 2.0 - 3.0, 0.0, 0.7);
            let t = Mat4::from_translation(at)
                * Mat4::from_rotation_x(90f32.to_radians())
                * Mat4::from_scale(Vec3::splat(0.6));
            Instance::new(gray.clone(), t)
        })
        .collect();
    let area = AreaLight {
        ambient: Vec3::splat(0.15),
        diffuse: Vec3::splat(0.3),
        direction: Vec3::new(0.3, -0.5, 1.0).normalize(),
    };
    let mut instances = vec![ground];
    instances.extend(boards);
    // (The first two plain, in two kinds' colors; the others selected.)
    let kinds = [[1.0, 0.75, 0.3, 1.0], [0.45, 0.85, 0.45, 1.0]];
    let mut boxes = Vec::new();
    for i in 0..4 {
        let (min, max) =
            (Vec3::new(i as f32 * 2.0 - 3.7, -0.4, 0.0), Vec3::new(i as f32 * 2.0 - 2.3, 0.4, 1.4));
        if let Some(color) = kinds.get(i) {
            boxes.push(plain_box(min, max, 1.5, *color));
        } else {
            let line = BoxStroke { width: 1.0, color: [0.45, 0.75, 1.0, 0.9] };
            let edge = BoxStroke { width: 3.0, color: [0.05, 0.06, 0.08, 0.8] };
            boxes.push(edged_box(min, max, line, edge));
        }
    }
    let scene = Scene { instances, area, boxes, ..Default::default() };
    let camera = Camera::orbit(Vec3::new(0.0, 0.0, 0.6), 9.0, -1.35, 0.45);
    let (w, h) = (480, 270);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, w, h);
    let dir = mg_testkit::output_dir("render");
    save(&img, &dir.join("boxes_plain_and_selected.png"));
    let zoom = 4;
    let mut big = mg_image::Rgba { width: w * zoom, height: h * zoom, data: Vec::new() };
    for y in 0..h * zoom {
        for x in 0..w * zoom {
            big.data.extend(img.pixel(x / zoom, y / zoom));
        }
    }
    save(&big, &dir.join("boxes_plain_and_selected_x4.png"));
    assert_eq!((r.drawn.boxes, r.drawn.box_draws), (4, 2));
}

/// What 5,000 boxes (as a drag of 5,000 selected objects has) add to a
/// frame's encoding on the CPU (the render call, without waiting for the
/// GPU) and to the whole frame, against none, at the development
/// machine's screen (3440×1440, 4× MSAA): printed. Run by hand:
/// `cargo test --release -p mg-render --test render boxes_cost -- --ignored --nocapture`.
#[test]
#[ignore]
fn boxes_cost() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let ground = Instance::new(model, Mat4::from_scale(Vec3::splat(60.0)));
    let area = AreaLight { ambient: Vec3::splat(0.4), ..Default::default() };
    let line = BoxStroke { width: 1.0, color: [0.4, 0.7, 1.0, 0.9] };
    let edge = BoxStroke { width: 3.0, color: [0.0, 0.0, 0.0, 0.6] };
    let boxes: Vec<BoxCopy> = (0..5000)
        .map(|i| {
            let at = Vec3::new((i % 100) as f32 - 50.0, (i / 100) as f32 - 25.0, 0.0);
            edged_box(at, at + Vec3::new(0.6, 0.6, 0.8), line, edge)
        })
        .collect();
    let camera = Camera::orbit(Vec3::ZERO, 60.0, -0.6, 0.9);
    let (w, h) = (3440, 1440);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let targets = Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4, w, h);
    let wait = || {
        let _ = gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
    };
    for n in [0, 5000, 0, 5000] {
        let s = Scene {
            instances: vec![ground.clone()],
            area,
            boxes: boxes[..n].to_vec(),
            ..Default::default()
        };
        let (mut encode, mut frame) = (Vec::new(), Vec::new());
        for _ in 0..40 {
            wait();
            let t = std::time::Instant::now();
            r.render_targets(&gpu, &NoAssets, &s, &camera, &targets);
            encode.push(t.elapsed().as_secs_f64() * 1000.0);
            wait();
            frame.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        encode.sort_by(f64::total_cmp);
        frame.sort_by(f64::total_cmp);
        eprintln!(
            "{n} boxes ({} draws): encode {:.3} ms (median), {:.3} (quickest tenth); frame {:.2} ms (median)",
            r.drawn.box_draws, encode[20], encode[4], frame[20]
        );
    }
}

/// The grid (`Scene::lines`) fades with the fog as the ground does, down
/// to [`mg_render::GRID_LEAST_IN_FOG`] of itself past the fog's end (M5
/// V3: its far lines stood bright out of the fog, as if hung in the sky);
/// without fog it is drawn whole, and Sound Ranges' spheres (copies of a
/// shape's lines) are drawn whole in the fog too.
#[test]
fn the_grid_fades_in_the_fog_down_to_its_least() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let ground = Instance::new(model, Mat4::from_scale(Vec3::new(300.0, 300.0, 1.0)));
    let area = AreaLight { ambient: Vec3::splat(0.1), ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, 0.0, 3.0),
        target: Vec3::new(0.0, 40.0, 0.0),
        fov_y: 0.8,
        near: 0.1,
        far: 1000.0,
    };
    let fog = mg_render::Fog { start: 10.0, end: 30.0, color: Vec3::new(0.2, 0.3, 0.6) };
    // White lines across the view on the ground: before the fog (8 m),
    // in it (20 m) and past its end (80 m).
    let along = [8.0f32, 20.0, 80.0];
    let across = |y: f32| [Vec3::new(-4.0, y, 0.0), Vec3::new(4.0, y, 0.0)];
    let lines: Vec<mg_render::Line> = (along.iter())
        .map(|&y| {
            let [from, to] = across(y);
            mg_render::Line { from, to, color: [1.0; 4] }
        })
        .collect();
    let sphere = LineShape {
        lines: Arc::new([[Vec3::new(-4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0)]]),
        copies: vec![LineCopy { offset: Vec3::new(0.0, 80.0, 0.0), scale: 1.0, color: [1.0; 4] }],
    };
    let (w, h) = (96, 256);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let clip = camera.projection(w as f32 / h as f32) * camera.view();
    // How much of a white line at `p` is drawn over what is there without
    // it (its opacity, the line covering whole pixels): the most found
    // near where `p` falls, of the red channel (the fog's darkest).
    let opacity = |with: &mg_image::Rgba, bare: &mg_image::Rgba, p: Vec3| {
        let ndc = clip.project_point3(p);
        let x = ((ndc.x + 1.0) / 2.0 * w as f32) as u32;
        let y = ((1.0 - ndc.y) / 2.0 * h as f32) as i32;
        (-2..=2)
            .filter_map(|dy| {
                let y = u32::try_from(y + dy).ok().filter(|y| *y < h)?;
                let (a, b) = (f32::from(with.pixel(x, y)[0]), f32::from(bare.pixel(x, y)[0]));
                if b >= 235.0 {
                    return None;
                }
                Some((a - b) / (255.0 - b))
            })
            .fold(0.0f32, f32::max)
    };
    let least = mg_render::GRID_LEAST_IN_FOG;
    for fogged in [true, false] {
        let base = Scene {
            instances: vec![ground.clone()],
            area,
            fog: fogged.then_some(fog),
            ..Default::default()
        };
        let bare = r.render_image(&gpu, &NoAssets, &base, &camera, w, h);
        let grid = Scene { lines: lines.clone(), ..base.clone() };
        let with = r.render_image(&gpu, &NoAssets, &grid, &camera, w, h);
        let name = if fogged { "grid-in-fog.png" } else { "grid-without-fog.png" };
        save(&with, &mg_testkit::output_dir("render").join(name));
        let seen: Vec<f32> = along.iter().map(|&y| opacity(&with, &bare, Vec3::Y * y)).collect();
        eprintln!("fog {fogged}: {seen:?}");
        if fogged {
            assert!(seen[0] > 0.95, "before the fog, whole: {seen:?}");
            assert!(seen[1] > least + 0.1 && seen[1] < 0.9, "in the fog, fading: {seen:?}");
            assert!((seen[2] - least).abs() < 0.06, "past its end, its least: {seen:?}");
        } else {
            assert!(seen.iter().all(|&a| a > 0.95), "without fog, whole: {seen:?}");
        }
        // The spheres' line past the fog's end: whole.
        let shapes = Scene { line_shapes: vec![sphere.clone()], ..base.clone() };
        let with = r.render_image(&gpu, &NoAssets, &shapes, &camera, w, h);
        let far = opacity(&with, &bare, Vec3::Y * 80.0);
        assert!(far > 0.95, "a sphere's line, whole (fog {fogged}): {far}");
    }
}

#[test]
fn opacity_makes_an_instance_see_through() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let area = AreaLight { ambient: Vec3::splat(0.5), ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |opacity: f32| {
        let instance = Instance { opacity, ..Instance::new(model.clone(), Mat4::IDENTITY) };
        let scene = Scene { instances: vec![instance], area, ..Default::default() };
        r.render_image(&gpu, &NoAssets, &scene, &camera, 32, 32).pixel(16, 16)
    };
    let (whole, half) = (shot(1.0), shot(0.5));
    // Over the black background: about half as bright.
    for c in 0..3 {
        let ratio = f32::from(half[c]) / f32::from(whole[c]).max(1.0);
        assert!((ratio - 0.5).abs() < 0.08, "channel {c}: {whole:?} then {half:?}");
    }
}

/// An unlit instance (an editor's marker) shows its material's colour
/// whatever the light: in the dark too, where a lit one is black.
#[test]
fn unlit_instances_keep_their_colour_in_the_dark() {
    let Some(gpu) = gpu() else { return };
    let mut yellow = quad();
    if let NodeKind::Mesh(m) = &mut yellow.nodes[1].kind {
        m.diffuse = [240.0 / 255.0, 210.0 / 255.0, 40.0 / 255.0];
        m.ambient = m.diffuse;
    }
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(yellow)));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let dark = AreaLight { ambient: Vec3::ZERO, diffuse: Vec3::ZERO, ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |unlit: bool| {
        let instance = Instance { unlit, ..Instance::new(model.clone(), Mat4::IDENTITY) };
        let scene = Scene { instances: vec![instance], area: dark, ..Default::default() };
        r.render_image(&gpu, &NoAssets, &scene, &camera, 32, 32).pixel(16, 16)
    };
    let (lit, unlit) = (shot(false), shot(true));
    assert!(lit[..3].iter().all(|&c| c < 8), "lit, in the dark: {lit:?}");
    for (c, want) in [240i32, 210, 40].into_iter().enumerate() {
        assert!((i32::from(unlit[c]) - want).abs() <= 3, "channel {c} of {unlit:?}");
    }
}

/// A see-through mesh never hides what is behind its see-through parts,
/// whatever order the meshes are drawn in: a plant's soft edge over ground
/// whose own texture has an alpha channel, with water under the ground.
/// (Drawn in order of their middles, the plant came first here, and
/// through its edge the water showed instead of the ground: blue-white
/// patches round plants and along shores, at a slant.)
#[test]
fn a_see_through_edge_does_not_hide_the_ground_behind_it() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let solid = |assets: &mut TestAssets, name: &str, rgba: [u8; 4], alpha: bool| {
        let t = mg_image::Rgba { width: 4, height: 4, data: rgba.repeat(16) }.into_texture(alpha);
        assets.textures.insert(name.into(), t);
    };
    solid(&mut assets, "water", [0, 0, 255, 255], false);
    // (Opaque where the plant is, but with an alpha channel and a texel
    // below opaque in a corner: drawn with the see-through, as the game
    // takes it; all opaque, it would be solid.)
    let mut ground = [200u8, 0, 0, 255].repeat(16);
    ground[3] = 128;
    let t = mg_image::Rgba { width: 4, height: 4, data: ground }.into_texture(true);
    assets.textures.insert("ground".into(), t);
    solid(&mut assets, "plant", [0, 200, 0, 128], true);
    let model = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source_uv = vec![0, 1, 2, 3];
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let at = |p: Vec3, scale: f32| Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(scale));
    // Seen at a slant: the ground's middle is nearer than the plant on it.
    let plant = Vec3::new(0.0, 0.0, 0.6);
    let camera =
        Camera { eye: Vec3::new(0.0, -8.0, 3.0), target: plant, fov_y: 0.6, near: 0.1, far: 100.0 };
    solid(&mut assets, "lava", [255, 255, 0, 255], false);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |under: &str| {
        let scene = Scene {
            instances: vec![
                Instance::new(model(under), at(Vec3::ZERO, 20.0)),
                Instance::new(model("ground"), at(Vec3::new(0.0, -5.5, 0.5), 6.0)),
                Instance::new(model("plant"), at(plant, 0.5)),
            ],
            area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
            ..Default::default()
        };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64)
    };
    // What is under the ground makes no difference to the plant on it...
    let (over_water, over_lava) = (shot("water"), shot("lava"));
    assert_eq!(over_water.pixel(32, 32), over_lava.pixel(32, 32), "through the plant");
    // ...though it shows beyond the ground (the test sees it).
    assert!(
        (0..64).any(|y| over_water.pixel(32, y) != over_lava.pixel(32, y)),
        "beyond the ground's far edge"
    );
}

/// What is drawn see-through (a tile about to be placed) shows its nearer
/// surfaces over its farther ones, whatever order its meshes are drawn
/// in: a bridge over water, the bridge's middle farther from the eye than
/// the water's (a builder's report: the water was drawn over the bridge).
#[test]
fn a_see_through_instance_s_near_surfaces_hide_its_far_ones() {
    let Some(gpu) = gpu() else { return };
    let (bridge, water) =
        (colored_quad(&gpu, [1.0, 0.0, 0.0]), colored_quad(&gpu, [0.0, 0.0, 1.0]));
    let camera = Camera {
        eye: Vec3::new(0.0, -1.0, 10.0),
        target: Vec3::ZERO,
        fov_y: 1.4,
        near: 0.1,
        far: 100.0,
    };
    let at = |p: Vec3, scale: f32| Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(scale));
    let ghost = |model: &Arc<GpuModel>, place: Mat4| Instance {
        opacity: 0.6,
        ..Instance::new(model.clone(), place)
    };
    let scene = Scene {
        instances: vec![
            ghost(&bridge, at(Vec3::new(6.0, 0.0, 1.0), 0.5)),
            ghost(&water, at(Vec3::ZERO, 10.0)),
        ],
        area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    let pixels: Vec<[u8; 4]> =
        (0..64).flat_map(|y| (0..64).map(move |x| (x, y))).map(|(x, y)| img.pixel(x, y)).collect();
    let over = |p: &[u8; 4], a: usize, b: usize| u16::from(p[a]) > 3 * u16::from(p[b]);
    let (blue, red) = (|p: &[u8; 4]| over(p, 2, 0), |p: &[u8; 4]| over(p, 0, 2));
    assert!(pixels.iter().any(|p| p[2] > 60 && blue(p)), "the water");
    assert!(pixels.iter().any(|p| p[0] > 60 && red(p)), "the bridge, the water not over it");
}

/// A standing card of [`cards`]: its texture, its mesh's `alpha`, its
/// middle's foot and its turn about Z (radians; 0 faces −Y, the
/// camera's side).
struct Card {
    bitmap: &'static str,
    alpha: f32,
    at: Vec3,
    turn: f32,
}

/// A model of standing cards, 1.6 m wide and high, in the order given
/// (the model's): each a mesh of its own, facing −Y unless turned.
fn cards(list: &[Card]) -> Model {
    let mut nodes = vec![Node::new("cards", NodeKind::Dummy)];
    for (i, c) in list.iter().enumerate() {
        let (s, k) = c.turn.sin_cos();
        let corner = |u: f32, h: f32| (c.at + Vec3::new(u * k, u * s, h)).to_array();
        let mesh = Mesh {
            diffuse: [1.0; 3],
            ambient: [1.0; 3],
            render: true,
            vertices: vec![
                corner(-0.8, 0.0),
                corner(0.8, 0.0),
                corner(0.8, 1.6),
                corner(-0.8, 1.6),
            ],
            normals: vec![[s, -k, 0.0]; 4],
            uvs: [vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], vec![], vec![], vec![]],
            faces: vec![
                Face { vertices: [0, 1, 2], material: 0 },
                Face { vertices: [0, 2, 3], material: 0 },
            ],
            source: vec![0, 1, 2, 3],
            source_uv: vec![0, 1, 2, 3],
            textures: [Some(c.bitmap.into()), None, None, None],
            ..Default::default()
        };
        let mut node = Node::new(&format!("card{i}"), NodeKind::Mesh(Box::new(mesh)));
        node.parent = Some(0);
        node.controllers.push(mg_mdl::Controller::constant("alpha", &[c.alpha]));
        nodes[0].children.push(i + 1);
        nodes.push(node);
    }
    Model { name: "cards".into(), animation_scale: 1.0, nodes, ..Default::default() }
}

/// Static geometry is drawn in buckets, as the client's (`docs/findings.md`,
/// "Static geometry is drawn in buckets"): in a tile or a static placeable
/// (an instance that receives the sun's shadows), the meshes naming the
/// same textures take the first one's alpha (in the model's order): a
/// red card of `alpha 0.5` first, the opaque one after it is drawn half
/// see-through over the blue behind; the opaque one first, the `alpha
/// 0.5` one after it is drawn solid. A dynamic placeable's cards are
/// each their own; and a card of another texture is its own in a bucket.
#[test]
fn static_geometry_s_meshes_of_one_texture_take_the_first_one_s_alpha() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("red", [255, 0, 0, 255]);
    assets.solid("green", [0, 255, 0, 255]);
    let blue = colored_quad(&gpu, [0.0, 0.0, 1.0]);
    let camera = Camera {
        eye: Vec3::new(0.0, -6.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let card = |bitmap, alpha, x| Card { bitmap, alpha, at: Vec3::new(x, 0.0, 0.0), turn: 0.0 };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    // (The picture's pixel at the middle of each of three cards, at x −2,
    // 0 and 2.)
    let mut shot = |list: &[Card], fixed: bool| {
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(cards(list))));
        let behind = Mat4::from_translation(Vec3::new(0.0, 2.0, 0.8))
            * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
            * Mat4::from_scale(Vec3::splat(6.0));
        let scene = Scene {
            instances: vec![
                Instance::new(blue.clone(), behind),
                Instance { receives_shadows: fixed, ..Instance::new(model, Mat4::IDENTITY) },
            ],
            area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
            ..Default::default()
        };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 96, 64);
        [20, 48, 76].map(|x| img.pixel(x, 30))
    };
    let solid = |p: [u8; 4]| p[0] > 200 && p[2] < 100;
    let half = |p: [u8; 4]| p[0] > 60 && p[0] < 200 && p[2] > 100;
    let see_through_first =
        [card("red", 0.5, -2.0), card("red", 1.0, 0.0), card("green", 1.0, 2.0)];
    let [a, b, c] = shot(&see_through_first, true);
    assert!(half(a) && half(b), "the opaque card after it see-through: {a:?} {b:?}");
    assert!(c[1] > 200 && c[2] < 100, "another texture its own: {c:?}");
    let [a, b, _] = shot(&see_through_first, false);
    assert!(half(a) && solid(b), "a dynamic placeable's each its own: {a:?} {b:?}");
    let opaque_first = [card("red", 1.0, -2.0), card("red", 0.5, 0.0), card("green", 0.5, 2.0)];
    let [a, b, c] = shot(&opaque_first, true);
    assert!(solid(a) && solid(b), "the alpha 0.5 card after it solid: {a:?} {b:?}");
    assert!(c[1] > 60 && c[1] < 200 && c[2] > 100, "another texture its own: {c:?}");
    let [a, b, _] = shot(&opaque_first, false);
    assert!(solid(a) && half(b), "a dynamic placeable's each its own: {a:?} {b:?}");
}

/// Meshes of mesh `alpha` under 1 are drawn in their model's order, each
/// writing its depth, as the client draws them (`reading_see_through_crossing`
/// in `client_render.rs`'s fifth batch): of a red card of `alpha 0.5` a
/// metre before a blue one, the near one listed first hides the far one
/// where they overlap (the overlap red over the gray wall alone); the far
/// one listed first, the near one is laid over it, both showing (blue over
/// red). Two crossing cards: the one listed second shows only where it
/// is in front of the first. And a see-through texture's soft edge on a
/// mesh of `alpha` 1 still hides nothing behind it (drawn in two parts).
/// With Moonglow's shader and (with the game installed) the game's
/// programs; pictures in `render/see_through_order_*.png`.
#[test]
fn meshes_of_alpha_under_one_are_drawn_in_model_order_writing_depth() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::output_dir("render");
    let own = || {
        let mut assets = TestAssets::default();
        assets.solid("red", [255, 0, 0, 255]);
        assets.solid("blue", [0, 0, 255, 255]);
        assets
    };
    let game = mg_testkit::nwn_root().and_then(|root| {
        mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).ok()
    });
    if game.is_none() {
        assert!(
            !mg_testkit::corpus_required(),
            "MOONGLOW_REQUIRE_CORPUS is set but no game install was found"
        );
    }
    let wall = colored_quad(&gpu, [0.5, 0.5, 0.5]);
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.9,
        near: 0.1,
        far: 100.0,
    };
    let card = |bitmap, x: f32, y: f32, turn: f32| Card {
        bitmap,
        alpha: 0.5,
        at: Vec3::new(x, y, 0.0),
        turn,
    };
    let list = [
        // (West: the near red first, then the far blue, 0.6 m east.)
        card("red", -3.0, -0.5, 0.0),
        card("blue", -2.4, 0.5, 0.0),
        // (The far red first, then the near blue, 0.6 m east.)
        card("red", 0.0, 0.5, 0.0),
        card("blue", 0.6, -0.5, 0.0),
        // (East: crossing at their middles.)
        card("red", 3.0, 0.0, 0.6),
        card("blue", 3.0, 0.0, -0.6),
    ];
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(cards(&list))));
    let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(8.0));
    let scene = Scene {
        instances: vec![Instance::new(wall, behind), Instance::new(model, Mat4::IDENTITY)],
        area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
        ..Default::default()
    };
    let (w, h) = (192u32, 96u32);
    let to_pixel = |p: Vec3| {
        let c = (camera.projection(w as f32 / h as f32) * camera.view()).project_point3(p);
        (((c.x + 1.0) * 0.5 * w as f32) as u32, ((1.0 - c.y) * 0.5 * h as f32) as u32)
    };
    for shaders in [false, true] {
        let assets: Box<dyn mg_render::Assets> = match (&game, shaders) {
            (Some(game), true) => Box::new(WithGameShaders { own: own(), game }),
            (None, true) => continue,
            _ => Box::new(own()),
        };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        let img = r.render_image(&gpu, assets.as_ref(), &scene, &camera, w, h);
        save(&img, &dir.join(format!("see_through_order_{shaders}.png")));
        assert_eq!(r.drawn.game > 0, shaders, "game shaders {shaders}");
        let at = |p: Vec3| {
            let (x, y) = to_pixel(p);
            img.pixel(x, y)
        };
        let context = format!("game shaders {shaders}");
        let near = |a: [u8; 4], b: [u8; 4]| (0..3).all(|i| a[i].abs_diff(b[i]) <= 6);
        // (Each card alone over the wall.)
        let red_alone = at(Vec3::new(-3.6, -0.5, 0.9));
        let blue_alone = at(Vec3::new(1.2, -0.5, 0.9));
        assert!(red_alone[0] > red_alone[2] + 50, "{context}: {red_alone:?}");
        assert!(blue_alone[2] > blue_alone[0] + 50, "{context}: {blue_alone:?}");
        // (Where each pair overlaps, a little above the middle: the near
        // red first, the red alone; the far red first, the blue over it,
        // redder than the blue alone.)
        let first = at(Vec3::new(-2.7, -0.5, 0.9));
        assert!(near(first, red_alone), "{context}: near first: {first:?} {red_alone:?}");
        let second = at(Vec3::new(0.3, -0.5, 0.9));
        assert!(second[0] > blue_alone[0] + 20, "{context}: far first: {second:?}");
        // (The crossing: west of its middle the red card is nearer, the
        // blue listed after it hidden behind it; east of it the blue is
        // nearer, laid over the red.)
        let west = at(Vec3::new(2.67, -0.23, 1.2));
        let east = at(Vec3::new(3.33, -0.23, 1.2));
        assert!(near(west, red_alone), "{context}: crossing, west: {west:?}");
        assert!(east[0] > blue_alone[0] + 20, "{context}: crossing, east: {east:?}");
    }
}

/// Two models' meshes of mesh `alpha` under 1 are put in order by their
/// instances' origins, not by where the meshes stand, as the client orders
/// two dynamic placeables' (`batch9_see_through_statics` in
/// `client_render.rs`, its `do` pairs): a red card 0.6 m west of a blue
/// one and a metre nearer the eye, whose model's origin is 2 m behind its
/// mesh (behind the blue card's origin), is drawn first, hiding the blue
/// one where they overlap; its origin at its mesh, the blue is drawn
/// first and the red laid over it.
#[test]
fn two_models_see_through_meshes_go_by_their_instances_origins() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("red", [255, 0, 0, 255]);
    assets.solid("blue", [0, 0, 255, 255]);
    let wall = colored_quad(&gpu, [0.5, 0.5, 0.5]);
    let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(8.0));
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.9,
        near: 0.1,
        far: 100.0,
    };
    let card = |bitmap, y: f32| {
        let list = [Card { bitmap, alpha: 0.5, at: Vec3::new(0.0, y, 0.0), turn: 0.0 }];
        Arc::new(GpuModel::new(&gpu, Arc::new(cards(&list))))
    };
    let (w, h) = (96u32, 96u32);
    let dir = mg_testkit::output_dir("render");
    for (offset, red_first) in [(2.0f32, true), (0.0, false)] {
        // (The red card's mesh at y -0.5 whatever its origin; the blue's at
        // 0.5, 0.6 m east.)
        let red = Instance::new(
            card("red", -offset),
            Mat4::from_translation(Vec3::new(-0.3, offset - 0.5, 0.0)),
        );
        let blue =
            Instance::new(card("blue", 0.0), Mat4::from_translation(Vec3::new(0.3, 0.5, 0.0)));
        let scene = Scene {
            instances: vec![Instance::new(wall.clone(), behind), blue, red],
            area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
            ..Default::default()
        };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        let img = r.render_image(&gpu, &assets, &scene, &camera, w, h);
        save(&img, &dir.join(format!("see_through_origins_{offset}.png")));
        let at = |p: Vec3| {
            let c = (camera.projection(w as f32 / h as f32) * camera.view()).project_point3(p);
            img.pixel(((c.x + 1.0) * 0.5 * w as f32) as u32, ((1.0 - c.y) * 0.5 * h as f32) as u32)
        };
        // (Where they overlap, on the red card's plane; the red alone west.)
        let overlap = at(Vec3::new(0.0, -0.5, 1.0));
        let red_alone = at(Vec3::new(-0.9, -0.5, 1.0));
        let same = (0..3).all(|i| overlap[i].abs_diff(red_alone[i]) <= 6);
        assert_eq!(
            same, red_first,
            "origin {offset} m behind: overlap {overlap:?}, the red alone {red_alone:?}"
        );
    }
}

/// [`TestAssets`] as the game's assets read a name: an MTR's `texture0`
/// over a texture of the MTR's own name, and [`mg_render::plain_name`]'s
/// without the MTR.
struct ByMtr(TestAssets);

impl mg_render::Assets for ByMtr {
    fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
        let (name, plain) = mg_image::plt::split_plain(name);
        let skin = self.0.materials.get(name).and_then(|m| m.textures[0].as_deref());
        let name = skin.filter(|_| !plain).unwrap_or(name);
        Some(mg_render::LoadedTexture {
            texture: self.0.textures.get(name)?.clone(),
            txi: self.0.txis.get(name).cloned().unwrap_or_default(),
        })
    }

    fn material(&self, name: &str) -> Option<mg_image::mtr::Mtr> {
        self.0.material(name)
    }
}

/// A static mesh whose bitmap names an MTR goes by the mean of the image
/// of the bitmap's own name, where there is one: not by its `texture0`'s,
/// where that is another's (`see_through_fresh` in `client_render`), and
/// also where the MTR names its own image or none, with the MTR's
/// `transparency` or the mesh's hint (`see_through_mtr`, 2026-12-01). It
/// goes by 1 where there is no such image (`batch10_static_against_soft`).
/// (The client's images were DDS with the header's mean, on static cards;
/// here the means are TXIs', and tiles' and dynamic cards are ours.) The
/// red card's bitmap is the MTR `m`, the blue's a plain texture.
#[test]
fn a_static_mesh_whose_bitmap_names_an_mtr_goes_by_that_name_s_image() {
    let Some(gpu) = gpu() else { return };
    let card = |bitmap, hint: bool| {
        let alpha = if hint { 1.0 } else { 0.5 };
        let mut model = cards(&[Card { bitmap, alpha, at: Vec3::ZERO, turn: 0.0 }]);
        if let NodeKind::Mesh(mesh) = &mut model.nodes[1].kind {
            mesh.transparency_hint = u32::from(hint);
        }
        Arc::new(GpuModel::new(&gpu, Arc::new(model)))
    };
    let (red, hinted, blue) = (card("m", false), card("m", true), card("blue", false));
    let wall = colored_quad(&gpu, [0.5, 0.5, 0.5]);
    let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(8.0));
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.9,
        near: 0.1,
        far: 100.0,
    };
    // (The MTR, its own name's image's mean, `skin`'s, the blue's, and
    // which is drawn first: no such image where `None`, and in the
    // last none at all: the card is white.)
    let (other, itself, none) = ("texture0 skin\n", "texture0 m\n", "");
    let (itself_soft, none_soft) = ("texture0 m\ntransparency 1\n", "transparency 1\n");
    let cases = [
        (other, Some(0.3), Some(0.9), 0.6, 'B'),
        (other, Some(0.3), Some(0.9), 0.95, 'B'),
        (other, Some(0.9), Some(0.3), 0.6, 'R'),
        (itself, Some(0.7), None, 0.6, 'R'),
        (itself, Some(0.7), None, 0.8, 'B'),
        (itself_soft, Some(0.7), None, 0.6, 'R'),
        (itself_soft, Some(0.7), None, 0.8, 'B'),
        (none, Some(0.3), None, 0.6, 'B'),
        (none, Some(0.9), None, 0.6, 'R'),
        (none_soft, Some(0.7), None, 0.6, 'R'),
        (none_soft, Some(0.7), None, 0.8, 'B'),
        (other, None, Some(0.3), 0.6, 'R'),
        (other, None, Some(0.3), 0.99, 'R'),
        (other, None, None, 0.6, 'R'),
    ];
    let holders = [("placeable", true), ("tile", true), ("dynamic", false)];
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    for ((holder, static_), hint) in
        holders.into_iter().flat_map(|holder| [(holder, false), (holder, true)])
    {
        let (red, texels) = if hint { (&hinted, 128) } else { (&red, 255) };
        for (i, (text, own, skin, blue_mean, first)) in cases.into_iter().enumerate() {
            if hint && own.is_none() && skin.is_none() {
                // (Without a texture and of `alpha` 1, it is not see-through.)
                continue;
            }
            for red_near in [true, false] {
                let mut assets = TestAssets::default();
                let mean = |m: f32| mg_image::txi::Txi::parse(format!("alphamean {m}").as_bytes());
                assets.solid("blue", [0, 0, 255, 255]);
                assets.txis.insert("blue".into(), mean(blue_mean));
                for (name, m) in [("m", own), ("skin", skin)] {
                    if let Some(m) = m {
                        assets.solid(name, [255, 0, 0, texels]);
                        assets.txis.insert(name.into(), mean(m));
                    }
                }
                assets.materials.insert("m".into(), mg_image::mtr::Mtr::parse(text.as_bytes()));
                let place = |model: &Arc<GpuModel>, nearer: bool| {
                    let (x, y) = if nearer { (-0.3, -0.5) } else { (0.3, 0.5) };
                    Instance {
                        receives_shadows: static_,
                        tile: holder == "tile",
                        ..Instance::new(model.clone(), Mat4::from_translation(Vec3::new(x, y, 0.0)))
                    }
                };
                let scene = Scene {
                    instances: vec![
                        Instance::new(wall.clone(), behind),
                        place(red, red_near),
                        place(&blue, !red_near),
                    ],
                    area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
                    ..Default::default()
                };
                r.clear_textures();
                let img = r.render_image(&gpu, &ByMtr(assets), &scene, &camera, 96, 96);
                let at = |p: Vec3| {
                    let c = (camera.projection(1.0) * camera.view()).project_point3(p);
                    img.pixel(((c.x + 1.0) * 48.0) as u32, ((1.0 - c.y) * 48.0) as u32)
                };
                let overlap = at(Vec3::new(0.0, -0.5, 1.0));
                let alone = at(Vec3::new(-0.9, -0.5, 1.0));
                let nearer_first = (0..3).all(|k| overlap[k].abs_diff(alone[k]) <= 6);
                // (Dynamic: the farther first, whatever the means.)
                let want = static_ && (first == 'R') == red_near;
                let case = format!("{holder} {i}, hint {hint}, red near {red_near}");
                // (Red alone, blue alone: both cards are drawn.)
                assert!(alone[if red_near { 0 } else { 2 }] > 140, "{case}: {alone:?}");
                assert_eq!(nearer_first, want, "{case}: {overlap:?} over {alone:?}");
            }
        }
    }
}

/// Static placeables' and tiles' see-through meshes (mesh `alpha` under 1)
/// go by their textures' alpha means, the highest first, before the
/// dynamic ones', whichever is nearer, as the client draws them
/// (`batch9_static_alpha_mean` and `batch9_static_tile_alpha_mean` in
/// `client_render.rs`); dynamic ones by
/// their origins, the farther first. Two cards, red and blue, one 1 m
/// nearer the eye than the other and 0.6 m west: where the nearer is
/// drawn first, it hides the farther where they overlap; drawn second, it
/// is laid over it.
#[test]
fn static_see_through_meshes_go_by_their_textures_alpha_means() {
    let Some(gpu) = gpu() else { return };
    let wall = colored_quad(&gpu, [0.5, 0.5, 0.5]);
    let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(8.0));
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.9,
        near: 0.1,
        far: 100.0,
    };
    let card = |bitmap| {
        let list = [Card { bitmap, alpha: 0.5, at: Vec3::ZERO, turn: 0.0 }];
        Arc::new(GpuModel::new(&gpu, Arc::new(cards(&list))))
    };
    let (red, blue) = (card("red"), card("blue"));
    // (One model of both cards, the red listed first, at the nearer
    // card's place and the farther's.)
    let both = |red_near: bool| {
        let (r, b) = if red_near {
            (Vec3::new(-0.3, -0.5, 0.0), Vec3::new(0.3, 0.5, 0.0))
        } else {
            (Vec3::new(0.3, 0.5, 0.0), Vec3::new(-0.3, -0.5, 0.0))
        };
        let list = [
            Card { bitmap: "red", alpha: 0.5, at: r, turn: 0.0 },
            Card { bitmap: "blue", alpha: 0.5, at: b, turn: 0.0 },
        ];
        Arc::new(GpuModel::new(&gpu, Arc::new(cards(&list))))
    };
    let (w, h) = (96u32, 96u32);
    let dir = mg_testkit::output_dir("render");
    let assets = |red_mean: f32, blue_mean: f32, blue_soft: bool| {
        let mut assets = TestAssets::default();
        assets.solid("red", [255, 0, 0, 255]);
        assets.solid("blue", [0, 0, 255, 255]);
        if blue_soft {
            // (Opaque west, where the cards overlap, soft east: both its
            // parts drawn.)
            let data = (0..16).flat_map(|i| [0, 0, 255, if i % 4 < 2 { 255 } else { 128 }]);
            let t = mg_image::Rgba { width: 4, height: 4, data: data.collect() };
            assets.textures.insert("blue".into(), t.into_texture(true));
        }
        for (name, mean) in [("red", red_mean), ("blue", blue_mean)] {
            let txi = mg_image::txi::Txi::parse(format!("alphamean {mean}").as_bytes());
            assets.txis.insert(name.to_string(), txi);
        }
        assets
    };
    // (Held by a tile ('T'), a static placeable ('S') or a dynamic one
    // ('D').)
    let place = |model: &Arc<GpuModel>, nearer: bool, holder: char| {
        let at = if nearer { Vec3::new(-0.3, -0.5, 0.0) } else { Vec3::new(0.3, 0.5, 0.0) };
        Instance {
            receives_shadows: holder != 'D',
            tile: holder == 'T',
            ..Instance::new(model.clone(), Mat4::from_translation(at))
        }
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut render = |instances: Vec<Instance>, assets: &TestAssets, shadows: bool| {
        let scene = Scene {
            instances: std::iter::once(Instance::new(wall.clone(), behind))
                .chain(instances)
                .collect(),
            area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
            shadows: shadows.then_some(mg_render::SunShadows { opacity: 1.0, fade_limit: 45.0 }),
            ..Default::default()
        };
        r.clear_textures();
        r.render_image(&gpu, assets, &scene, &camera, w, h)
    };
    // (Whether the nearer card was drawn first: then the overlap, on its
    // plane, is its color alone, as it is alone west.)
    let nearer_first = |img: &mg_image::Rgba| {
        let at = |p: Vec3| {
            let c = (camera.projection(w as f32 / h as f32) * camera.view()).project_point3(p);
            img.pixel(((c.x + 1.0) * 0.5 * w as f32) as u32, ((1.0 - c.y) * 0.5 * h as f32) as u32)
        };
        let overlap = at(Vec3::new(0.0, -0.5, 1.0));
        let nearer_alone = at(Vec3::new(-0.9, -0.5, 1.0));
        ((0..3).all(|k| overlap[k].abs_diff(nearer_alone[k]) <= 6), overlap, nearer_alone)
    };
    // (The red texture's alpha mean (a TXI's `alphamean`) and the blue's,
    // what holds each (`None`: both in one static model), the nearer
    // color, and the color drawn first.)
    let cases = [
        (0.9, 0.6, Some(('S', 'S')), 'R', 'R'),
        (0.9, 0.6, Some(('S', 'S')), 'B', 'R'),
        (0.6, 0.9, Some(('S', 'S')), 'R', 'B'),
        (0.6, 0.9, Some(('S', 'S')), 'B', 'B'),
        // (Dynamic: the farther first, whatever the means.)
        (0.9, 0.6, Some(('D', 'D')), 'R', 'B'),
        (0.9, 0.6, Some(('D', 'D')), 'B', 'R'),
        // (Static before dynamic, whatever the means.)
        (0.6, 0.9, Some(('S', 'D')), 'B', 'R'),
        (0.6, 0.9, Some(('D', 'S')), 'R', 'B'),
        // (One static model's meshes: by the means too, not the model's
        // order, the red listed first.)
        (0.3, 0.9, None, 'R', 'B'),
        (0.9, 0.3, None, 'B', 'R'),
        // (Tiles' meshes are in the static order too
        // (`batch9_static_tile_alpha_mean`): against another tile's and a
        // static placeable's by the means, before a dynamic one's.)
        (0.9, 0.6, Some(('T', 'T')), 'B', 'R'),
        (0.6, 0.9, Some(('T', 'T')), 'R', 'B'),
        (0.9, 0.6, Some(('T', 'S')), 'B', 'R'),
        (0.6, 0.9, Some(('S', 'T')), 'R', 'B'),
        (0.9, 0.6, Some(('S', 'T')), 'B', 'R'),
        (0.6, 0.9, Some(('T', 'D')), 'B', 'R'),
        (0.9, 0.6, Some(('D', 'T')), 'R', 'B'),
        // (Of one mean, the farther first, as the origins put them.)
        (0.7, 0.7, Some(('T', 'T')), 'R', 'B'),
        (0.7, 0.7, Some(('T', 'S')), 'B', 'R'),
    ];
    for shadows in [false, true] {
        for (i, (red_mean, blue_mean, apart, near, first)) in cases.into_iter().enumerate() {
            let instances = match apart {
                Some((red_holder, blue_holder)) => vec![
                    place(&red, near == 'R', red_holder),
                    place(&blue, near == 'B', blue_holder),
                ],
                None => vec![Instance {
                    receives_shadows: true,
                    ..Instance::new(both(near == 'R'), Mat4::IDENTITY)
                }],
            };
            let img = render(instances, &assets(red_mean, blue_mean, false), shadows);
            save(&img, &dir.join(format!("static_see_through_{i}_{shadows}.png")));
            let (nearer, overlap, alone) = nearer_first(&img);
            assert_eq!(
                nearer,
                first == near,
                "case {i}, shadows {shadows}: overlap {overlap:?}, the nearer alone {alone:?}"
            );
        }
    }
    // Against a see-through mesh that is not of `alpha` under 1 (a blue
    // card of `alpha` 1, its texture opaque west and soft east, a dynamic
    // one's), a static card is drawn first, as against a dynamic card of
    // `alpha` under 1, and a dynamic one by the origins, the farther
    // first: the soft parts are in the same list
    // (`batch10_static_against_soft`).
    for red_near in [true, false] {
        let mut soft = |red_holder| {
            let instances = vec![
                place(&red, red_near, red_holder),
                place(&card_alpha_one(&gpu), !red_near, 'D'),
            ];
            render(instances, &assets(0.9, 0.3, true), false)
        };
        let (fixed, tile, moving) = (soft('S'), soft('T'), soft('D'));
        save(&fixed, &dir.join(format!("static_see_through_soft_{red_near}.png")));
        assert!(tile.data == fixed.data, "red nearer {red_near}: tile and static differ");
        // (Farther, the red is drawn first whatever holds it; nearer, the
        // static one first, the dynamic one after the blue.)
        assert_eq!(
            fixed.data == moving.data,
            !red_near,
            "red nearer {red_near}: static and dynamic alike"
        );
    }
}

/// The soft parts of see-through meshes (a texture's alpha below opaque)
/// and the meshes of mesh `alpha` under 1 are drawn in one list, as the
/// client draws them (`batch10_soft_kinds_in_a_model` and
/// `batch10_static_against_soft` in `client_render.rs`): a dynamic
/// object's in its model's order whichever is nearer, those with
/// `transparencyhint` after the others; dynamic objects by their origins,
/// the farther first, whatever kind each is; static ones before, by their
/// textures' alpha means, whatever kind. Two cards, red and blue, as in
/// [`static_see_through_meshes_go_by_their_textures_alpha_means`].
#[test]
fn see_through_kinds_are_drawn_in_one_list() {
    let Some(gpu) = gpu() else { return };
    let wall = colored_quad(&gpu, [0.5, 0.5, 0.5]);
    let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(8.0));
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.9,
        near: 0.1,
        far: 100.0,
    };
    let (near_at, far_at) = (Vec3::new(-0.3, -0.5, 0.0), Vec3::new(0.3, 0.5, 0.0));
    // (A card's kind: 'S' soft, its texture half see-through, 'H' the same
    // with `transparencyhint 1`, 'A' of mesh `alpha` 0.5, its texture
    // opaque, 'M' soft, its bitmap an MTR's name, the MTR's texture the
    // soft one.)
    let model = |list: &[(&'static str, char, Vec3)]| {
        let made: Vec<Card> = list
            .iter()
            .map(|&(color, kind, at)| Card {
                bitmap: match (kind, color) {
                    ('A', "red") => "red_a",
                    ('A', _) => "blue_a",
                    ('M', "red") => "red_m",
                    ('M', _) => "blue_m",
                    _ => color,
                },
                alpha: if kind == 'A' { 0.5 } else { 1.0 },
                at,
                turn: 0.0,
            })
            .collect();
        let mut m = cards(&made);
        for (node, &(_, kind, _)) in m.nodes[1..].iter_mut().zip(list) {
            if let NodeKind::Mesh(mesh) = &mut node.kind {
                mesh.transparency_hint = u32::from(kind == 'H');
            }
        }
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let (w, h) = (96u32, 96u32);
    let dir = mg_testkit::output_dir("render");
    let assets = |red_mean: f32, blue_mean: f32| {
        let mut assets = TestAssets::default();
        assets.solid("red", [255, 0, 0, 128]);
        assets.solid("blue", [0, 0, 255, 128]);
        assets.solid("red_a", [255, 0, 0, 255]);
        assets.solid("blue_a", [0, 0, 255, 255]);
        for (names, mean) in [(["red", "red_a"], red_mean), (["blue", "blue_a"], blue_mean)] {
            for name in names {
                let txi = mg_image::txi::Txi::parse(format!("alphamean {mean}").as_bytes());
                assets.txis.insert(name.to_string(), txi);
            }
            let mtr = format!("texture0 {}\n", names[0]);
            let mtr = mg_image::mtr::Mtr::parse(mtr.as_bytes());
            assets.materials.insert(format!("{}_m", names[0]), mtr);
        }
        assets
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut render = |instances: Vec<Instance>, assets: &TestAssets| {
        let scene = Scene {
            instances: std::iter::once(Instance::new(wall.clone(), behind))
                .chain(instances)
                .collect(),
            area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
            ..Default::default()
        };
        r.clear_textures();
        r.render_image(&gpu, assets, &scene, &camera, w, h)
    };
    let nearer_first = |img: &mg_image::Rgba| {
        let at = |p: Vec3| {
            let c = (camera.projection(w as f32 / h as f32) * camera.view()).project_point3(p);
            img.pixel(((c.x + 1.0) * 0.5 * w as f32) as u32, ((1.0 - c.y) * 0.5 * h as f32) as u32)
        };
        let overlap = at(Vec3::new(0.0, -0.5, 1.0));
        let nearer_alone = at(Vec3::new(-0.9, -0.5, 1.0));
        ((0..3).all(|k| overlap[k].abs_diff(nearer_alone[k]) <= 6), overlap, nearer_alone)
    };
    // One dynamic model, the red card listed first: (the red's kind, the
    // blue's, the nearer, the color drawn first).
    let in_a_model = [
        ('S', 'S', 'R', 'R'),
        ('S', 'S', 'B', 'R'),
        ('H', 'H', 'B', 'R'),
        ('A', 'A', 'B', 'R'),
        ('S', 'A', 'B', 'R'),
        ('A', 'S', 'R', 'R'),
        // (The hint's after the others, whichever is listed first.)
        ('H', 'S', 'R', 'B'),
        ('H', 'A', 'R', 'B'),
        ('S', 'H', 'B', 'R'),
    ];
    for (i, (red, blue, near, first)) in in_a_model.into_iter().enumerate() {
        let (r, b) = if near == 'R' { (near_at, far_at) } else { (far_at, near_at) };
        let m = model(&[("red", red, r), ("blue", blue, b)]);
        let img = render(vec![Instance::new(m, Mat4::IDENTITY)], &assets(0.5, 0.5));
        save(&img, &dir.join(format!("see_through_kinds_model_{i}.png")));
        let (nearer, overlap, alone) = nearer_first(&img);
        assert_eq!(
            nearer,
            first == near,
            "in a model, case {i}: overlap {overlap:?}, the nearer alone {alone:?}"
        );
    }
    // One dynamic model of 20 cards of one kind, the nearer red the
    // `at`th (from 0), the farther blue the next, the others behind the
    // wall: those with the hint in the client's `std::sort` order
    // (`batch10_see_through_confirmed`), the others in the model's.
    for (kind, at, first) in [
        ('H', 0, 'R'),
        ('H', 1, 'B'),
        ('H', 10, 'R'),
        ('H', 18, 'B'),
        ('S', 1, 'R'),
        ('S', 18, 'R'),
    ] {
        let mut list = vec![("red", kind, Vec3::new(0.0, 10.0, 0.0)); 20];
        list[at] = ("red", kind, near_at);
        list[at + 1] = ("blue", kind, far_at);
        let img = render(vec![Instance::new(model(&list), Mat4::IDENTITY)], &assets(0.5, 0.5));
        save(&img, &dir.join(format!("see_through_kinds_twenty_{kind}{at}.png")));
        let (nearer, overlap, alone) = nearer_first(&img);
        assert_eq!(
            nearer,
            first == 'R',
            "20 of {kind}, the nearer the {at}th: overlap {overlap:?}, the nearer alone {alone:?}"
        );
    }
    // Two objects: (the red's kind and holder ('D' dynamic, 'S' static),
    // the blue's, the means, the nearer, the color drawn first).
    let apart = [
        // (Dynamic: the farther first, whatever the kinds.)
        (('A', 'D'), ('H', 'D'), (0.5, 0.5), 'R', 'B'),
        (('A', 'D'), ('S', 'D'), (0.5, 0.5), 'R', 'B'),
        (('H', 'D'), ('A', 'D'), (0.5, 0.5), 'R', 'B'),
        // (Static before dynamic, whatever the kinds.)
        (('H', 'S'), ('A', 'D'), (0.5, 0.5), 'B', 'R'),
        (('S', 'D'), ('A', 'S'), (0.5, 0.5), 'R', 'B'),
        // (Static: by the means, whatever the kinds.)
        (('H', 'S'), ('A', 'S'), (0.9, 0.6), 'B', 'R'),
        (('H', 'S'), ('A', 'S'), (0.6, 0.9), 'R', 'B'),
        (('S', 'S'), ('A', 'S'), (0.9, 0.6), 'B', 'R'),
        (('A', 'S'), ('H', 'S'), (0.6, 0.9), 'R', 'B'),
        // (A bitmap that names an MTR: of mean 1, whatever its texture's.)
        (('M', 'S'), ('A', 'S'), (0.3, 0.9), 'B', 'R'),
        (('A', 'S'), ('M', 'S'), (0.9, 0.3), 'R', 'B'),
    ];
    for (i, ((red, red_holder), (blue, blue_holder), (red_mean, blue_mean), near, first)) in
        apart.into_iter().enumerate()
    {
        let place = |color: &'static str, kind: char, holder: char, nearer: bool| Instance {
            receives_shadows: holder == 'S',
            ..Instance::new(
                model(&[(color, kind, Vec3::ZERO)]),
                Mat4::from_translation(if nearer { near_at } else { far_at }),
            )
        };
        let instances = vec![
            place("red", red, red_holder, near == 'R'),
            place("blue", blue, blue_holder, near == 'B'),
        ];
        let img = render(instances, &assets(red_mean, blue_mean));
        save(&img, &dir.join(format!("see_through_kinds_apart_{i}.png")));
        let (nearer, overlap, alone) = nearer_first(&img);
        assert_eq!(
            nearer,
            first == near,
            "apart, case {i}: overlap {overlap:?}, the nearer alone {alone:?}"
        );
    }
}

/// A blue card of `alpha` 1 ([`Card`]), at the origin.
fn card_alpha_one(gpu: &Gpu) -> Arc<GpuModel> {
    let list = [Card { bitmap: "blue", alpha: 1.0, at: Vec3::ZERO, turn: 0.0 }];
    Arc::new(GpuModel::new(gpu, Arc::new(cards(&list))))
}

/// The pipelines of the game's programs a renderer made, kept as lines
/// (`Renderer::game_pipelines_made`), are made by another before it draws
/// (`Renderer::prepare_game_pipelines`, as a module opens with what its
/// areas drew with in the last session): its first frame drawn without
/// waiting (as the area view draws) is drawn by the game's programs,
/// where a renderer that wasn't given them draws its first with
/// Moonglow's own while they are made. A line that is no pipeline's and
/// a pair whose programs the game hasn't are passed over, reporting
/// nothing.
#[test]
fn the_game_s_pipelines_made_before_are_made_before_the_first_frame() {
    let Some(gpu) = gpu() else { return };
    let root = mg_testkit::corpus!();
    let game = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let mut own = TestAssets::default();
    own.solid("red", [255, 0, 0, 255]);
    let assets = WithGameShaders { own, game: &game };
    let card = |alpha, x| Card { bitmap: "red", alpha, at: Vec3::new(x, 0.0, 0.0), turn: 0.0 };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(cards(&[card(1.0, -1.0), card(0.5, 1.0)]))));
    let scene =
        Scene { instances: vec![Instance::new(model, Mat4::IDENTITY)], ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, -6.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let renderer = || {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.game_shaders = true;
        r.game_background = true;
        r
    };
    // (The last session: its pipelines made, as they are drawn.)
    let mut before = renderer();
    before.game_background = false;
    before.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    let mut lines = before.game_pipelines_made();
    assert!(lines.len() >= 2, "{lines:?}");
    // (A mark holds across the resources changing, which forgets the
    // pipelines: those made after it are the ones made again, though
    // the list starts anew and the count made goes on.)
    let mark = before.game_pipelines_mark();
    assert!(before.game_pipelines_made_after(mark).is_empty());
    before.clear_textures();
    assert!(before.game_pipelines_made().is_empty());
    before.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(before.game_pipelines_made_after(mark), lines);
    assert_eq!(before.game_pipelines_made(), lines);
    assert!(before.game_shader_stats().pipelines > lines.len(), "the count is of the whole run");
    assert!(before.game_pipelines_made_after(before.game_pipelines_mark()).is_empty());
    // (A fresh one, as without the list: its first frame Moonglow's own.)
    let mut fresh = renderer();
    fresh.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert!(fresh.drawn.game_pending > 0 && fresh.drawn.game == 0, "{:?}", fresh.drawn);
    fresh.wait_for_game_programs();
    // (With the list, and two lines that make nothing.)
    let made = lines.len();
    lines.push("nonsense".into());
    lines.push("vs_mg_missing fs_mg_missing opaque 1000".into());
    let mut next = renderer();
    // Preparing the ordinary view must not inherit the previous view's
    // legacy programs or its three-light limit.
    let prior = Scene {
        lighting: Some(mg_render::Lighting::new(&gpu, false, 3, 2., 1.5, 0.2).unwrap()),
        ..scene.clone()
    };
    next.render_image(&gpu, &assets, &prior, &camera, 64, 64);
    next.wait_for_game_programs();
    assert_eq!(next.prepare_game_pipelines(&gpu, &assets, &lines), made);
    next.wait_for_game_programs();
    next.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert!(next.drawn.game_pending == 0 && next.drawn.game >= 2, "{:?}", next.drawn);
    assert!(next.game_shader_failures().is_empty(), "{:?}", next.game_shader_failures());
    assert_eq!(next.prepare_game_pipelines(&gpu, &assets, &lines), 0, "made already");
    // (Nothing asked for with the switch off.)
    let mut off = renderer();
    off.game_shaders = false;
    assert_eq!(off.prepare_game_pipelines(&gpu, &assets, &lines), 0);
}

/// A particle behind a mesh of mesh `alpha` under 1 of another model is
/// hidden by it, as the client hides a ribbon behind a card of `alpha 0.5`
/// (`batch6_ribbon_sizes` in `client_render.rs`): the card's red over the
/// wall where it lies before the white particle; beside it, the particle.
#[test]
fn a_mesh_of_alpha_under_one_hides_a_particle_behind_it() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("red", [255, 0, 0, 255]);
    let wall = colored_quad(&gpu, [0.0, 0.0, 1.0]);
    let camera = Camera {
        eye: Vec3::new(0.0, -6.0, 0.8),
        target: Vec3::new(0.0, 0.0, 0.8),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let model = Arc::new(GpuModel::new(
        &gpu,
        Arc::new(cards(&[Card { bitmap: "red", alpha: 0.5, at: Vec3::ZERO, turn: 0.0 }])),
    ));
    let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(8.0));
    // (A white square 2.4 m wide, a metre behind the card, its middle at
    // the card's.)
    let v = |x: f32, z: f32| mg_render::particles::ParticleVertex {
        pos: [x, 1.0, z],
        uv: [0.0, 0.0],
        color: [1.0, 1.0, 1.0, 1.0],
        softness: 0.0,
    };
    let batch = mg_render::particles::ParticleBatch {
        texture: None,
        blend: mg_render::particles::ParticleBlend::Normal,
        render_order: 0,
        vertices: vec![
            v(-1.6, -0.2),
            v(1.6, -0.2),
            v(1.6, 2.0),
            v(-1.6, -0.2),
            v(1.6, 2.0),
            v(-1.6, 2.0),
        ],
        tint: None,
        softness: 0.0,
    };
    let scene = Scene {
        instances: vec![Instance::new(wall, behind), Instance::new(model, Mat4::IDENTITY)],
        particles: vec![batch],
        area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    save(&img, &mg_testkit::output_dir("render").join("see_through_hides_particle.png"));
    let (card, beside) = (img.pixel(32, 32), img.pixel(17, 32));
    assert!(card[0] > 100 && card[1] < 60 && card[2] > 60, "red over the blue wall: {card:?}");
    assert!(beside[1] > 200, "the particle beside the card: {beside:?}");
}

/// A [`quad`] of a colour.
fn colored_quad(gpu: &Gpu, color: [f32; 3]) -> Arc<GpuModel> {
    let mut model = quad();
    if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
        (m.diffuse, m.ambient) = (color, color);
    }
    Arc::new(GpuModel::new(gpu, Arc::new(model)))
}

/// What the camera can't see isn't drawn, and what it sees a part of is:
/// a quad across the picture's edge shows there, while those far to the
/// side, below the picture and behind the camera are left out.
#[test]
fn meshes_out_of_the_camera_s_sight_are_left_out() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    // From above: the ground from -3.4 to 3.4 each way is in the picture.
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let at = |x: f32, y: f32, z: f32| {
        Instance::new(model.clone(), Mat4::from_translation(Vec3::new(x, y, z)))
    };
    let scene = Scene {
        instances: vec![
            at(0.0, 0.0, 0.0),
            at(3.9, 0.0, 0.0),
            at(20.0, 0.0, 0.0),
            at(0.0, -30.0, 0.0),
            at(0.0, 0.0, 30.0),
        ],
        area: AreaLight { ambient: Vec3::splat(0.5), ..Default::default() },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let image = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    assert_eq!((r.drawn.meshes, r.drawn.hidden), (2, 3), "{:?}", r.drawn);
    let lit = |x: u32| image.pixel(x, 32)[0] > 40;
    assert!(lit(32), "the quad in the middle: {:?}", image.pixel(32, 32));
    assert!(!lit(50), "between the two: {:?}", image.pixel(50, 32));
    assert!(lit(62), "the quad across the edge: {:?}", image.pixel(62, 32));
}

/// A 2×2 quad on the ground at `x`, skinned to its one bone (node 1).
fn skinned_quad(x: f32) -> Model {
    let mut model = quad();
    let mut bone = Node::new("bone", NodeKind::Dummy);
    bone.parent = Some(0);
    model.nodes[0].children = vec![1, 2];
    let mut skin = model.nodes.remove(1);
    if let NodeKind::Mesh(m) = &mut skin.kind {
        for v in &mut m.vertices {
            v[0] += x;
        }
        m.extra = mg_mdl::MeshExtra::Skin(mg_mdl::Skin {
            bones: vec![1],
            weights: vec![[(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; 4],
            inverse_bind: Vec::new(),
            named: None,
        });
    }
    model.nodes.insert(1, bone);
    model.nodes.push(skin);
    model
}

/// A skin's face with a vertex no valid bone weighs is not drawn, as the
/// game's programs collapse such a vertex (MDL-SKIN-030) and the client
/// shows nothing of its faces; a skin none of whose bones is a node draws
/// nothing (the stock `c_wings2`'s right wing, `reading_wings_without_bones`
/// in `client_render.rs`). The quad's two faces: one with a vertex
/// unweighed, then a skin of no bones.
#[test]
fn a_skin_s_faces_with_a_vertex_no_bone_weighs_are_not_drawn() {
    let Some(gpu) = gpu() else { return };
    let mut model = skinned_quad(0.0);
    let NodeKind::Mesh(m) = &mut model.nodes[2].kind else { unreachable!() };
    let mg_mdl::MeshExtra::Skin(skin) = &mut m.extra else { unreachable!() };
    // (Faces 0 1 2 and 0 2 3: vertex 3 is the second's alone.)
    skin.weights[3] = [(0, 0.0); 4];
    let one = GpuModel::new(&gpu, Arc::new(model.clone()));
    assert_eq!(one.meshes[0].index_count, 3, "the face of the weighed vertices alone");
    let NodeKind::Mesh(m) = &mut model.nodes[2].kind else { unreachable!() };
    m.extra = mg_mdl::MeshExtra::Skin(mg_mdl::Skin {
        bones: Vec::new(),
        weights: vec![[(0, 0.0); 4]; 4],
        inverse_bind: Vec::new(),
        named: None,
    });
    let none = GpuModel::new(&gpu, Arc::new(model));
    assert_eq!(none.meshes[0].index_count, 0, "no bones: nothing drawn");
}

/// A skinned mesh, and one whose vertices an animation replaces, are left
/// out where the camera can't see them as they are now, not as they were
/// bound: one bound in sight, carried out of it by its bone (or its
/// vertices), is left out; one bound out of sight, carried into it, is
/// drawn where it is carried to. (They were never left out: an off-screen
/// creature was posed and drawn.)
#[test]
fn skinned_and_animated_meshes_out_of_sight_are_left_out() {
    let Some(gpu) = gpu() else { return };
    // From above: the ground from -3.4 to 3.4 each way is in the picture.
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |instance: Instance| {
        let scene = Scene {
            instances: vec![instance],
            area: AreaLight { ambient: Vec3::splat(0.5), ..Default::default() },
            ..Default::default()
        };
        let image = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
        (r.drawn, image.pixel(32, 32)[0] > 40)
    };
    // Skinned: bound at x, its bone carried by `by` along x.
    let posed = |x: f32, by: f32| {
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(skinned_quad(x))));
        assert!(model.meshes[0].skin.is_some());
        let pose = vec![Mat4::IDENTITY, Mat4::from_translation(Vec3::X * by), Mat4::IDENTITY];
        Instance { pose: Some(Arc::new(pose)), ..Instance::new(model, Mat4::IDENTITY) }
    };
    let (drawn, lit) = shot(posed(0.0, 0.0));
    assert_eq!((drawn.meshes, drawn.hidden, lit), (1, 0, true), "bound and posed in sight");
    let (drawn, lit) = shot(posed(0.0, 20.0));
    assert_eq!((drawn.meshes, drawn.hidden, lit), (0, 1, false), "carried out of sight");
    let (drawn, lit) = shot(posed(20.0, -20.0));
    assert_eq!((drawn.meshes, drawn.hidden, lit), (1, 0, true), "carried into sight");
    // Animated: the quad's vertices moved by `by` along x.
    let plain = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let moved = |model: &Arc<GpuModel>, by: f32| {
        let mut state = mg_render::MeshState::new(model);
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let vertices = corners
            .iter()
            .map(|[x, y]| mg_render::model::Vertex {
                pos: [x + by, *y, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0; 2],
                tangent: [0.0; 4],
                color: [255; 4],
                uv1: [0.0; 2],
                uv2: [0.0; 2],
                uv3: [0.0; 2],
            })
            .collect();
        state.meshes[0].vertices = Some(vertices);
        Instance { state: Some(Arc::new(state)), ..Instance::new(model.clone(), Mat4::IDENTITY) }
    };
    let (drawn, lit) = shot(moved(&plain, 20.0));
    assert_eq!((drawn.meshes, drawn.hidden, lit), (0, 1, false), "moved out of sight");
    let far = Arc::new(GpuModel::new(&gpu, Arc::new(skinless_at(20.0))));
    let (drawn, lit) = shot(moved(&far, 0.0));
    assert_eq!((drawn.meshes, drawn.hidden, lit), (1, 0, true), "moved into sight");
}

/// A [`quad`] at `x`.
fn skinless_at(x: f32) -> Model {
    let mut model = quad();
    if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
        for v in &mut m.vertices {
            v[0] += x;
        }
    }
    model
}

/// Each draw takes its own values (they lie in one list, a draw's found by
/// its number): quads of three colours show each in its own, one of them
/// see-through (three draws, each with values of its own: its depth, and
/// its two parts) between the others.
#[test]
fn every_draw_takes_its_own_values() {
    let Some(gpu) = gpu() else { return };
    let colors = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let instances = colors
        .iter()
        .zip([-2.2, 0.0, 2.2])
        .map(|(color, x)| Instance {
            opacity: if x == 0.0 { 0.5 } else { 1.0 },
            ..Instance::new(colored_quad(&gpu, *color), Mat4::from_translation(Vec3::X * x))
        })
        .collect();
    let scene = Scene {
        instances,
        area: AreaLight { ambient: Vec3::splat(0.8), ..Default::default() },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let image = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    assert_eq!(r.drawn.meshes, 5, "{:?}", r.drawn);
    // (Where each quad is in the picture.)
    for (channel, x) in [11, 32, 53].into_iter().enumerate() {
        let pixel = image.pixel(x, 32);
        let others = (0..3).filter(|c| *c != channel).map(|c| pixel[c]).max().unwrap();
        // (Its own channel, well over the others: those have the shine.)
        assert!(pixel[channel] > 60 && others < pixel[channel] / 3, "the quad at {x}: {pixel:?}");
    }
    // The see-through one is the fainter.
    assert!(image.pixel(32, 32)[1] < image.pixel(11, 32)[0], "{:?}", image.pixel(32, 32));
}

/// A model in several places is one draw of as many instances, each with
/// its own values: of three quads of one model, the middle one lit (black,
/// in the dark) and the others not.
#[test]
fn a_model_in_several_places_is_one_draw() {
    let Some(gpu) = gpu() else { return };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let instances = [-2.2, 0.0, 2.2]
        .into_iter()
        .map(|x| Instance {
            unlit: x != 0.0,
            ..Instance::new(model.clone(), Mat4::from_translation(Vec3::X * x))
        })
        .collect();
    let dark = AreaLight { ambient: Vec3::ZERO, diffuse: Vec3::ZERO, ..Default::default() };
    let scene = Scene { instances, area: dark, ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let image = r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
    assert_eq!((r.drawn.meshes, r.drawn.batches), (3, 1), "{:?}", r.drawn);
    let bright = |x: u32| image.pixel(x, 32)[0] > 100;
    assert!(
        bright(11) && !bright(32) && bright(53),
        "{:?}",
        [11, 32, 53].map(|x| image.pixel(x, 32))
    );
}

/// Drawn as instances, a scene looks as it does with a draw for each mesh:
/// a mesh is not drawn before one it lies on or is seen through, though
/// the draws of its model before that one are.
#[test]
fn instances_are_drawn_in_the_order_of_the_meshes_they_meet() {
    let Some(gpu) = gpu() else { return };
    let [white, red, green] =
        [[1.0, 1.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].map(|c| colored_quad(&gpu, c));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let at = |model: &Arc<GpuModel>, x: f32, y: f32, z: f32, opacity: f32| Instance {
        unlit: true,
        opacity,
        ..Instance::new(model.clone(), Mat4::from_translation(Vec3::new(x, y, z)))
    };
    let scene = Scene {
        instances: vec![
            // On the ground, each lying half on the one before: white, red
            // on it, white on the red; and a white one by itself.
            at(&white, -1.6, 2.0, 0.0, 1.0),
            at(&red, -0.6, 2.0, 0.0, 1.0),
            at(&white, 0.4, 2.0, 0.0, 1.0),
            at(&white, 2.3, -2.3, 0.0, 1.0),
            // See-through, each over half of the one before: green, red,
            // green; and a green one by itself.
            at(&green, -1.6, -0.3, 0.3, 0.5),
            at(&red, -0.6, -0.3, 0.6, 0.5),
            at(&green, 0.4, -0.3, 0.9, 0.5),
            at(&green, -2.3, -2.4, 0.3, 0.5),
        ],
        area: AreaLight { ambient: Vec3::splat(0.5), ..Default::default() },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let instanced = r.render_image(&gpu, &NoAssets, &scene, &camera, 96, 96);
    let drawn = r.drawn;
    r.instancing = false;
    let one_by_one = r.render_image(&gpu, &NoAssets, &scene, &camera, 96, 96);
    assert_eq!(r.drawn.batches, r.drawn.meshes, "{:?}", r.drawn);
    // Solid: the first white, the red, and the two other whites together.
    // See-through (their fringes: nothing of them is solid): the same of
    // the greens, after their depths. Sixteen meshes (the
    // see-through ones in three parts: the depth and two), the depths by
    // a pipeline of their own (`DEPTH_FIRST_BIAS`), apart from the parts
    // of the same mesh drawn after them.
    assert_eq!((drawn.meshes, drawn.batches), (16, 12), "{drawn:?}");
    assert!(instanced.data == one_by_one.data, "the same picture");
    // (And the see-through green over the red is what is seen: more green
    // than red there, as it would not be with the red drawn last.)
    let over = instanced.pixel(48, 52);
    assert!(over[1] > over[0], "green over red: {over:?}");
}

/// A face is seen from its front only, unless its material (MTR) says
/// `twosided 1`: then from behind too, lit as its front is. A cut-out
/// texture (`blending punchthrough`) or `decal 1` does not show a face's
/// back (all as the client draws them: `cutouts_look` in
/// `mg-corpus-tests/tests/client_render.rs`).
#[test]
fn only_a_twosided_material_shows_a_face_from_behind() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("cloth", [200, 200, 200, 255]);
    assets.solid("leaf", [200, 200, 200, 255]);
    assets.solid("glow", [200, 200, 200, 255]);
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    assets.txis.insert("leaf".into(), txi("blending punchthrough\n"));
    assets.txis.insert("glow".into(), txi("blending punchthrough\ndecal 1\n"));
    let mtr = |text: &str| mg_image::mtr::Mtr::parse(text.as_bytes());
    assets.materials.insert("sided".into(), mtr("texture0 cloth\ntwosided 1\n"));
    assets.materials.insert("plain".into(), mtr("texture0 cloth\n"));
    let area = AreaLight { ambient: Vec3::splat(0.5), diffuse: Vec3::ZERO, ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    // (The quad faces up: from above its front, from below its back.)
    let mut shot = |texture: &str, material: Option<&str>, eye_z: f32| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(texture.into());
        mesh.material = material.map(str::to_owned);
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
        let camera = Camera {
            eye: Vec3::new(0.0, -0.5, eye_z),
            target: Vec3::ZERO,
            fov_y: 0.8,
            near: 0.1,
            far: 100.0,
        };
        let scene = Scene {
            instances: vec![Instance::new(model, Mat4::IDENTITY)],
            area,
            ..Default::default()
        };
        r.render_image(&gpu, &assets, &scene, &camera, 32, 32).pixel(16, 16)
    };
    let background = shot("cloth", None, -4.0);
    for (texture, material) in
        [("cloth", None), ("leaf", None), ("glow", None), ("cloth", Some("plain"))]
    {
        let front = shot(texture, material, 4.0);
        assert_ne!(front, background, "{texture} {material:?} from the front");
        assert_eq!(shot(texture, material, -4.0), background, "{texture} {material:?} from behind");
    }
    let (front, back) = (shot("cloth", Some("sided"), 4.0), shot("cloth", Some("sided"), -4.0));
    assert_ne!(front, background);
    assert_eq!(front, back, "two-sided: the same from both sides");
}

/// A cut-out texture (`blending punchthrough`) is cut where its alpha is
/// 0.2 or less, as any texture is, and solid above: the client's
/// `fAlphaDiscardValue` (`cutouts_look` with `MG_DISCARD=1`). It was cut
/// at 0.5, which thinned leaves' and fences' edges.
#[test]
fn a_cut_out_is_cut_at_the_client_s_alpha() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    for (name, alpha) in [("kept", 77), ("cut", 46), ("solid", 255)] {
        assets.solid(name, [200, 200, 200, alpha]);
        let txi = mg_image::txi::Txi::parse(b"blending punchthrough\n");
        assets.txis.insert(name.into(), txi);
    }
    let area = AreaLight { ambient: Vec3::splat(0.5), diffuse: Vec3::ZERO, ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut shot = |texture: Option<&str>| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = texture.map(str::to_owned);
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
        let camera = Camera {
            eye: Vec3::new(0.0, -0.5, 4.0),
            target: Vec3::ZERO,
            fov_y: 0.8,
            near: 0.1,
            far: 100.0,
        };
        let instances = texture.map(|_| Instance::new(model, Mat4::IDENTITY)).into_iter().collect();
        let scene = Scene { instances, area, ..Default::default() };
        r.render_image(&gpu, &assets, &scene, &camera, 32, 32).pixel(16, 16)
    };
    let background = shot(None);
    let solid = shot(Some("solid"));
    assert_ne!(solid, background);
    // (Alpha 0.3: kept, and drawn solid; 0.18: cut.)
    assert_eq!(shot(Some("kept")), solid, "alpha 0.3 is kept, and solid");
    assert_eq!(shot(Some("cut")), background, "alpha 0.18 is cut");
}

/// What is kept of a cut-out (`blending punchthrough`) is solid in the
/// picture, its alpha 1, whichever shader draws it: the game's programs
/// write the texture's alpha out (`fslit`: `gl_FragColor =
/// FragmentColor`), and where it was below 1 the picture was see-through
/// there. The Domains of Dread's fur cards had a white line along every
/// cut edge in the model and area views and in `mgv render` (the window or
/// the image viewer showing what is behind through it); the client shows
/// none (`creatures_look` in `client_render.rs`).
#[test]
fn a_cut_out_is_solid_in_the_picture_by_the_game_s_programs_too() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    for (name, alpha) in [("kept", 77), ("cut", 46)] {
        assets.solid(name, [200, 200, 200, alpha]);
        let txi = mg_image::txi::Txi::parse(b"blending punchthrough\n");
        assets.txis.insert(name.into(), txi);
    }
    // `vslit` and an `fslit` that passes the texture's alpha out and cuts
    // as the game's does.
    authored_lit_pair(&mut assets);
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform float fAlphaDiscardValue;
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    vec4 c = texture2D(texUnit0, vUv) * vec4(vWhite + vBlack, 1.0);
    if (fAlphaDiscardValue >= 0.0 && c.a <= fAlphaDiscardValue)
    {
        discard;
    }
    gl_FragColor = c;
}
"#;
    assets.shaders.insert("fslit".into(), fs.into());
    let area = AreaLight { ambient: Vec3::splat(0.5), diffuse: Vec3::ZERO, ..Default::default() };
    for game in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = game;
        let mut shot = |texture: Option<&str>| {
            let mut m = quad();
            let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
            mesh.textures[0] = texture.map(str::to_owned);
            let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
            let camera = Camera {
                eye: Vec3::new(0.0, -0.5, 4.0),
                target: Vec3::ZERO,
                fov_y: 0.8,
                near: 0.1,
                far: 100.0,
            };
            let instances =
                texture.map(|_| Instance::new(model, Mat4::IDENTITY)).into_iter().collect();
            let scene = Scene { instances, area, ..Default::default() };
            let px = r.render_image(&gpu, &assets, &scene, &camera, 32, 32).pixel(16, 16);
            (px, r.drawn.game)
        };
        let (background, _) = shot(None);
        let (kept, drawn) = shot(Some("kept"));
        let (cut, _) = shot(Some("cut"));
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(drawn, usize::from(game), "drawn by the game's programs: {game}");
        assert_ne!(kept, background, "alpha 0.3 is kept (game's programs: {game})");
        assert_eq!(kept[3], 255, "and solid in the picture (game's programs: {game}): {kept:?}");
        assert_eq!(cut, background, "alpha 0.18 is cut (game's programs: {game})");
    }
}

/// Where a program of the game's discards, it writes no depth: a cut-out
/// drawn before a farther mesh (the scene's order) shows that mesh through
/// its cut half, by the program's own `discard` as by Moonglow's shader.
/// (On Metal a discarded fragment that runs on writes its depth: Moonglow's
/// own shader returns at each discard for it; naga writes the game's
/// `discard` as Metal's `discard_fragment()`, which the CI's Mac runs.)
#[test]
fn where_a_game_program_discards_it_hides_nothing_behind() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    // Its west half cut (alpha 0), its east half kept.
    let mut half = Vec::new();
    for _ in 0..4 {
        for x in 0..4 {
            half.extend_from_slice(&[0, 200, 0, if x < 2 { 0 } else { 255 }]);
        }
    }
    let t = mg_image::Rgba { width: 4, height: 4, data: half }.into_texture(true);
    assets.textures.insert("half".into(), t);
    assets.txis.insert("half".into(), mg_image::txi::Txi::parse(b"blending punchthrough\n"));
    assets.opaque("blue", [0, 0, 255]);
    authored_lit_pair(&mut assets);
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    vec4 c = texture2D(texUnit0, vUv) * vec4(vWhite + vBlack, 1.0);
    if (c.a < 0.5)
    {
        discard;
    }
    gl_FragColor = c;
}
"#;
    assets.shaders.insert("fslit".into(), fs.into());
    let model = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source_uv = vec![0, 1, 2, 3];
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let standing = |y: f32, size: f32| {
        Mat4::from_translation(Vec3::new(0.0, y, 1.0))
            * Mat4::from_rotation_x(90f32.to_radians())
            * Mat4::from_scale(Vec3::splat(size))
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let area = AreaLight { ambient: Vec3::splat(1.0), diffuse: Vec3::ZERO, ..Default::default() };
    let mut seen = Vec::new();
    // (Each order of the two in the scene, each in a renderer of its own:
    // its pipelines and materials are numbered as they come, so in one the
    // cut-out is drawn first.)
    for (game, cut_out_first) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = game;
        let mut instances = vec![
            Instance::new(model("half"), standing(-2.0, 1.0)),
            Instance::new(model("blue"), standing(2.0, 4.0)),
        ];
        if !cut_out_first {
            instances.reverse();
        }
        let scene = Scene { instances, background: [0.0, 0.0, 0.0], area, ..Default::default() };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, if game { 2 } else { 0 }, "{:?}", r.drawn);
        // West of the middle, the cut half: the blue behind; east, green.
        seen.push((game, cut_out_first, img.pixel(26, 32), img.pixel(38, 32)));
    }
    for &(game, _, cut, kept) in &seen {
        assert!(
            cut[2] > 200 && cut[0] < 100 && cut[1] < 100,
            "the cut half (game's programs: {game}): {seen:?}"
        );
        assert!(
            kept[1] > 150 && kept[0] < 100 && kept[2] < 100,
            "the kept half (game's programs: {game}): {seen:?}"
        );
    }
}

/// A `Punch-Through` particle is cut where its texture's alpha is 0.2 or
/// less and solid above, as the client draws it (`particles_look` with
/// `MG_PARTICLES=punch` in `client_render.rs`): of a texture whose alpha
/// rises evenly across it, four fifths show. It was cut at 0.5.
#[test]
fn a_punch_through_particle_is_cut_at_the_client_s_alpha() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let ramp: Vec<u8> =
        (0..64 * 64).flat_map(|i| [255, 255, 255, ((i % 64) * 255 / 63) as u8]).collect();
    let ramp = mg_image::Rgba { width: 64, height: 64, data: ramp }.into_texture(true);
    assets.textures.insert("ramp".into(), ramp);
    assets.solid("solid", [255, 255, 255, 255]);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    // One particle, still, a metre across.
    let mut lit = |texture: &str| -> (usize, [u8; 4]) {
        let text = format!(
            "newmodel fx\nsetsupermodel fx NULL\nbeginmodelgeom fx\nnode dummy fx\n  parent NULL\n\
             endnode\nnode emitter one\n  parent fx\n  position 0 0 1\n  update Fountain\n  \
             render Normal\n  blend Punch-Through\n  texture {texture}\n  loop 1\n  xgrid 1\n  \
             ygrid 1\n  spawntype 0\n  birthrate 1\n  lifeExp 100\n  velocity 0\n  randvel 0\n  \
             spread 0\n  mass 0\n  particleRot 0\n  sizeStart 1\n  sizeEnd 1\n  xsize 0\n  ysize 0\n  alphaStart 1\n  \
             alphaEnd 1\n  colorStart 1 1 1\n  colorEnd 1 1 1\nendnode\nendmodelgeom fx\ndonemodel fx\n"
        );
        let model = Arc::new(Model::read(text.as_bytes()).unwrap());
        let gm = Arc::new(GpuModel::new(&gpu, model.clone()));
        let camera = Camera {
            eye: Vec3::new(0.0, -4.0, 1.0),
            target: Vec3::new(0.0, 0.0, 1.0),
            fov_y: 0.8,
            near: 0.1,
            far: 100.0,
        };
        // (Stepped until the first particle is born: one, not turned.)
        let mut p = mg_render::particles::Particles::new(&model);
        let mut particles = Vec::new();
        for _ in 0..200 {
            p.update(&model, None, 0.0, 0.02, &gm.rest, Mat4::IDENTITY);
            particles = p.batches(&model, None, 0.0, &gm.rest, Mat4::IDENTITY, camera.view());
            if particles.iter().any(|b| !b.vertices.is_empty()) {
                break;
            }
        }
        assert_eq!(particles.iter().map(|b| b.vertices.len()).sum::<usize>(), 6, "one particle");
        let scene = Scene {
            instances: vec![Instance::new(gm, Mat4::IDENTITY)],
            background: [0.0, 0.0, 0.0],
            particles,
            ..Default::default()
        };
        let image = r.render_image(&gpu, &assets, &scene, &camera, 256, 256);
        let row: Vec<[u8; 4]> = (0..256).map(|x| image.pixel(x, 128)).collect();
        let shown = row.iter().filter(|p| p[0] > 8).count();
        (shown, *row.iter().max_by_key(|p| p[0]).unwrap())
    };
    let (whole, white) = lit("solid");
    let (cut, kept) = lit("ramp");
    assert!(whole > 60, "the particle shows: {whole} pixels across");
    let share = cut as f32 / whole as f32;
    assert!((share - 0.8).abs() < 0.04, "{cut} of {whole} pixels: {share}");
    assert_eq!(kept, white, "what is kept is solid, not blended");
}

/// A pair standing in for the game's `vslit`/`fslit` (authored here: the
/// game's own are compared in `the_game_s_lit_shaders_match_moonglow_s`):
/// OpenGL's matrices as the engine uploads them, the texture by its
/// engine name, and two varyings of one type that the fragment program
/// uses in the other order (glslang numbers each stage's as they are first
/// used: unmatched, white and black swap, which wgpu can't see).
fn authored_lit_pair(assets: &mut TestAssets) {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform mat4 m_texture;
attribute vec4 vPos;
attribute vec3 vNormal;
attribute vec2 vTcIn;
varying vec3 vWhite;
varying vec3 vBlack;
varying vec2 vUv;
void main ()
{
    vUv = mat2(m_texture) * vTcIn;
    vWhite = vec3(1.0) + vNormal * 0.0;
    vBlack = vec3(0.0);
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform int texture0Bound;
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    vec3 t = texture2D(texUnit0, vUv).rgb;
    vec3 c = vBlack;
    c += t * vWhite * float(texture0Bound);
    gl_FragColor = vec4(c, 1.0);
}
"#;
    assets.shaders.insert("vslit".into(), vs.into());
    assets.shaders.insert("fslit".into(), fs.into());
}

/// A quad of `size` standing up at `at`, facing -Y (the camera), with
/// texture `texture`.
fn standing_quad(gpu: &Gpu, texture: &str, at: Vec3, size: f32) -> Instance {
    standing_quad_with_material(gpu, texture, None, at, size)
}

fn standing_quad_with_material(
    gpu: &Gpu,
    texture: &str,
    material: Option<&str>,
    at: Vec3,
    size: f32,
) -> Instance {
    let mut model = quad();
    let NodeKind::Mesh(mesh) = &mut model.nodes[1].kind else { unreachable!() };
    mesh.textures[0] = Some(texture.into());
    mesh.material = material.map(String::from);
    let model = Arc::new(GpuModel::new(gpu, Arc::new(model)));
    let t = Mat4::from_translation(at)
        * Mat4::from_rotation_x(90f32.to_radians())
        * Mat4::from_scale(Vec3::splat(size));
    Instance::new(model, t)
}

/// The scene for the game path's clip space: from the camera, looking
/// north, a large red quad; nearer, a small blue one before its middle; and
/// a green one just beyond the near plane at the upper left (where OpenGL's
/// depth is -0.9: not taken to wgpu's range, it would be clipped).
fn clip_space_scene(gpu: &Gpu) -> (Scene, Camera) {
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // At 0.105 m the picture is 2 × 0.0444 m high.
    let near = 0.105;
    let scene = Scene {
        instances: vec![
            standing_quad(gpu, "blue", Vec3::new(0.0, -3.0, 1.0), 0.5),
            standing_quad(gpu, "red", Vec3::new(0.0, 0.0, 1.0), 3.0),
            standing_quad(gpu, "green", Vec3::new(-0.025, -10.0 + near, 1.025), 0.01),
        ],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    (scene, camera)
}

impl TestAssets {
    /// A 4×4 texture of one colour, without an alpha channel.
    fn opaque(&mut self, name: &str, rgb: [u8; 3]) {
        let data = [rgb[0], rgb[1], rgb[2], 255].repeat(16);
        let t = mg_image::Rgba { width: 4, height: 4, data }.into_texture(false);
        self.textures.insert(name.into(), t);
    }
}

fn clip_space_assets() -> TestAssets {
    let mut assets = TestAssets::default();
    assets.opaque("red", [255, 0, 0]);
    assets.opaque("blue", [0, 0, 255]);
    assets.opaque("green", [0, 255, 0]);
    authored_lit_pair(&mut assets);
    assets
}

/// The game path draws OpenGL's clip space the right way up and at the
/// right depths: what is high in the scene is at the top of the picture, a
/// mesh at the near plane's side of OpenGL's depth range is drawn, the
/// nearer of two meshes hides the farther (drawn first, it is not drawn
/// over), the varyings arrive under their names and the texture under
/// `texUnit0`, bound. The meshes cover what Moonglow's own shader covers.
#[test]
fn the_game_path_draws_opengl_s_clip_space_right() {
    let Some(gpu) = gpu() else { return };
    let assets = clip_space_assets();
    let (scene, camera) = clip_space_scene(&gpu);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 3, "{:?}", r.drawn);
    save(&img, &mg_testkit::output_dir("render").join("game_clip_space.png"));
    let px = |x, y| img.pixel(x, y);
    // The middle: the blue quad, in front of the red one.
    assert_eq!(px(32, 32), [0, 0, 255, 255]);
    // Around it, the red one.
    assert_eq!(px(32, 12), [255, 0, 0, 255]);
    // Upper left: the green one at the near plane; not at the lower left.
    assert_eq!(px(14, 14), [0, 255, 0, 255]);
    assert_eq!(px(14, 50), [255, 0, 0, 255]);

    // Moonglow's own shader covers the same pixels with each.
    let mut own = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let theirs = own.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    let which = |p: [u8; 4]| (p[0] > p[1] && p[0] > p[2], p[1] > p[0], p[2] > p[0]);
    let mut differ = 0;
    for y in 0..64 {
        for x in 0..64 {
            if which(img.pixel(x, y)) != which(theirs.pixel(x, y)) {
                differ += 1;
            }
        }
    }
    assert!(differ <= 8, "{differ} pixels differ in what they show");
}

/// An object's material values reach its materials' programs in place of
/// their MTRs' parameters, as `SetMaterialShaderUniformVec4` sets them on
/// one object (The Domains of Dread's tint, `mg_rules::tint`): three
/// copies of one model, untinted (the MTR's strength 0), tinted blue as an
/// object (every MTR declaring the parameter) and red by its MTR's name,
/// set after the object's green: a later value wins. And `scriptableVec1` is the
/// scene's (`SetShaderUniformVec`, the wallpaper's tint): a fourth quad's
/// program draws it.
#[test]
fn an_object_s_material_values_and_the_scene_s_scriptable_vector_reach_the_programs() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255, 255, 255]);
    let tint = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform vec4 tdodTint;
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    vec3 t = texture2D(texUnit0, vUv).rgb * vWhite + vBlack;
    gl_FragColor = vec4(mix(t, tdodTint.rgb, tdodTint.a), 1.0);
}
"#;
    let wall = r#"
#define SHADER_TYPE 2
uniform vec4 scriptableVec1;
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    gl_FragColor = vec4(mix(vWhite + vBlack, scriptableVec1.rgb, scriptableVec1.a), 1.0);
}
"#;
    assets.shaders.insert("fstint".into(), tint.into());
    assets.shaders.insert("fswall".into(), wall.into());
    let mtr = |text: &str| mg_image::mtr::Mtr::parse(text.as_bytes());
    assets.materials.insert(
        "rug".into(),
        mtr("customshaderVS vslit\ncustomshaderFS fstint\ntexture0 white\n\
             parameter float tdodTint 1.0 1.0 1.0 0.0\n"),
    );
    assets.materials.insert(
        "wall".into(),
        mtr("customshaderVS vslit\ncustomshaderFS fswall\ntexture0 white\n"),
    );
    let (_, camera) = clip_space_scene(&gpu);
    let rug = standing_quad(&gpu, "rug", Vec3::ZERO, 0.75);
    let at = |inst: &Instance, x: f32, z: f32| Instance {
        transform: Mat4::from_translation(Vec3::new(x, 0.0, z)) * inst.transform,
        ..inst.clone()
    };
    let value = |material: Option<&str>, value: [f32; 4]| mg_render::MaterialValue {
        material: material.map(str::to_string),
        name: "TDODTINT".into(),
        value: mg_image::mtr::Param::Float(value.to_vec()),
    };
    let blue = Arc::from(vec![value(None, [0.0, 0.0, 1.0, 1.0])]);
    let red = Arc::from(vec![
        value(None, [0.0, 1.0, 0.0, 1.0]),
        value(Some("RUG"), [1.0, 0.0, 0.0, 1.0]),
    ]);
    let mut scene = Scene {
        instances: vec![
            at(&rug, -2.5, 1.0),
            Instance { material_values: Some(blue), ..at(&rug, 0.0, 1.0) },
            Instance { material_values: Some(red), ..at(&rug, 2.5, 1.0) },
            standing_quad(&gpu, "wall", Vec3::new(0.0, 0.0, 3.5), 0.75),
        ],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    scene.environment.script.set_vec(0, [0.0, 1.0, 0.0, 1.0]);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    save(&img, &mg_testkit::output_dir("render").join("material_values.png"));
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 4, "{:?}", r.drawn);
    assert_eq!(img.pixel(13, 32), [255, 255, 255, 255], "untinted");
    assert_eq!(img.pixel(32, 32), [0, 0, 255, 255], "the object's tint");
    assert_eq!(img.pixel(51, 32), [255, 0, 0, 255], "the MTR's own");
    assert_eq!(img.pixel(32, 13), [0, 255, 0, 255], "scriptableVec1");
}

/// Two instances share a model and a third shows the material's original
/// values. A named row can add a parameter. A later, unqualified row can
/// only change a parameter declared in the original MTR.
#[test]
fn material_edits_stay_with_their_instance_and_can_be_withdrawn() {
    use mg_image::mtr::{MaterialValue, Mtr, Param};
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255; 3]);
    let fs = r#"
#define SHADER_TYPE 2
uniform vec4 hue;
uniform float level;
uniform int channel = 1;
void main() {
    gl_FragColor = vec4(hue.r * hue.a, level, float(channel) / 255.0, 1.0);
}
"#;
    assets.shaders.insert("fsedit".into(), fs.into());
    let mtr = Mtr::parse(
        b"customshaderVS vslit\ncustomshaderFS fsedit\ntexture0 white\n\
          parameter float hue 1 0 0 1\nparameter float level 0\n",
    );
    assets.materials.insert("panel".into(), mtr);
    let (_, camera) = clip_space_scene(&gpu);
    let model = standing_quad_with_material(&gpu, "white", Some("panel"), Vec3::Z, 0.9);
    let mut scene = Scene { instances: vec![model; 3], ..Default::default() };
    scene.instances[0].transform.w_axis.x = -2.5;
    scene.instances[2].transform.w_axis.x = 2.5;
    let row = |material: Option<&str>, name: &str, value| MaterialValue {
        material: material.map(str::to_owned),
        name: name.into(),
        value,
    };
    let named = Some("PaNeL");
    let edit = |channel| -> Arc<[MaterialValue]> {
        vec![
            row(named, "HUE", Param::Float(vec![1.0; 4])),
            row(None, "Hue", Param::Float(vec![1.0, 0.0, 0.0, 0.0])),
            row(None, "level", Param::Float(vec![0.0; 4])),
            row(named, "LeVeL", Param::Float(vec![1.0, 0.0, 0.0, 0.0])),
            row(named, "Channel", Param::Int(channel)),
            row(None, "channel", Param::Int(0)),
            row(Some("other"), "channel", Param::Int(0)),
        ]
        .into()
    };
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    renderer.game_shaders = true;
    let targets = Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1, 192, 192);
    let draw = |r: &mut Renderer, scene: &Scene, name: &str| {
        r.render_targets(&gpu, &assets, scene, &camera, &targets);
        let img = gpu.read_rgba(&targets.color);
        if !name.is_empty() {
            save(&img, &mg_testkit::output_dir("render").join(format!("values-{name}.png")));
        }
        [39, 96, 153].map(|x| img.pixel(x, 96))
    };
    let original = [255, 0, 1, 255];
    assert_eq!(draw(&mut renderer, &scene, "ordinary"), [original; 3]);
    scene.instances[2].material_values = Some(edit(255));
    let mut old = Vec::new();
    for i in 0..96 {
        let changed = edit(i);
        old.push(Arc::downgrade(&changed));
        scene.instances[1].material_values = Some(changed);
        let pixels = draw(&mut renderer, &scene, if i == 0 { "edited" } else { "" });
        assert_eq!(pixels, [original, [0, 255, i as u8, 255], [0, 255, 255, 255]]);
        assert_eq!(renderer.drawn.game, 3);
    }
    assert!(renderer.game_shader_failures().is_empty());
    scene.instances[1].material_values = None;
    scene.instances[2].material_values = None;
    assert_eq!(draw(&mut renderer, &scene, "withdrawn"), [original; 3]);
    let held = old.iter().filter(|v| v.strong_count() != 0).count();
    assert!(held < old.len() / 2, "{held} edits still kept");
    // Once the recent edits age out, even the last one is released.
    for _ in 0..32 {
        assert_eq!(draw(&mut renderer, &scene, ""), [original; 3]);
    }
    assert!(old.iter().all(|v| v.strong_count() == 0));

    // With Shaders off or a missing program, the overrides have no effect.
    renderer.game_shaders = false;
    let off = draw(&mut renderer, &scene, "off");
    scene.instances[1].material_values = Some(edit(128));
    assert_eq!(draw(&mut renderer, &scene, "off-edited"), off);
    assert_eq!(renderer.drawn.game, 0);
    assets.shaders.remove("fsedit");
    let mut fallback = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    fallback.game_shaders = true;
    let img = fallback.render_image(&gpu, &assets, &scene, &camera, 192, 192);
    save(&img, &mg_testkit::output_dir("render").join("values-fallback.png"));
    assert_eq!([39, 96, 153].map(|x| img.pixel(x, 96)), off);
    assert_eq!(fallback.drawn.game, 0);
    assert!(!fallback.game_shader_failures().is_empty());
}

/// Empty parameter slices have the same address. The two named materials
/// share their program and texture, but only one takes the named value.
#[test]
fn named_overrides_distinguish_materials_without_parameters() {
    use mg_image::mtr::{MaterialValue, Mtr, Param};
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255; 3]);
    let fs = r#"
#define SHADER_TYPE 2
uniform vec4 dye = vec4(0.0, 0.0, 1.0, 1.0);
void main() { gl_FragColor = dye; }
"#;
    assets.shaders.insert("fsdye".into(), fs.into());
    for name in ["wool", "linen"] {
        let mtr = Mtr::parse(b"customshaderVS vslit\ncustomshaderFS fsdye\ntexture0 white\n");
        assets.materials.insert(name.into(), mtr);
    }
    let (_, camera) = clip_space_scene(&gpu);
    let values: Arc<[_]> = Arc::from([MaterialValue {
        material: Some("WOOL".into()),
        name: "dye".into(),
        value: Param::Float(vec![1.0, 0.0, 0.0, 1.0]),
    }]);
    let mut scene = Scene::default();
    for (x, bitmap, material) in
        [(-2.5, "white", Some("linen")), (0.0, "white", Some("wool")), (2.5, "wool", None)]
    {
        let mut panel =
            standing_quad_with_material(&gpu, bitmap, material, Vec3::new(x, 0.0, 1.0), 0.9);
        panel.material_values = Some(values.clone());
        scene.instances.push(panel);
    }
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.drawn.game, 3);
    let red = [255, 0, 0, 255];
    assert_eq!([13, 32, 51].map(|x| img.pixel(x, 32)), [[0, 0, 255, 255], red, red]);
}

/// Two programs have identical text and sample the same texture. A
/// sibling MTR sets the uniform on just one pair. Only this pair loses
/// its blue initializer where no color was set, even in the next frame.
#[test]
fn shared_textures_keep_their_material_parameters_across_draws_and_frames() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255; 3]);
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform vec4 MgDye = vec4(0.0, 0.0, 1.0, 1.0);
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    vec3 t = texture2D(texUnit0, vUv).rgb * vWhite + vBlack;
    gl_FragColor = vec4(t * MgDye.rgb, 1.0);
}
"#;
    assets.shaders.insert("fsswatch".into(), fs.into());
    for (name, dye) in [
        ("plain", ""),
        ("scarlet", "parameter float MgDye 1.0 0.0 0.0 1.0\n"),
        ("grass", "parameter float MgDye 0.0 1.0 0.0 1.0\n"),
    ] {
        let text = format!("customshaderVS vslit\ncustomshaderFS fsswatch\ntexture0 white\n{dye}");
        assets.materials.insert(name.into(), mg_image::mtr::Mtr::parse(text.as_bytes()));
    }
    assets.shaders.insert("fsother".into(), fs.into());
    let other = b"customshaderVS vslit\ncustomshaderFS fsother\ntexture0 white\n";
    assets.materials.insert("other".into(), mg_image::mtr::Mtr::parse(other));
    let (_, camera) = clip_space_scene(&gpu);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let mut draw = |names: [&str; 3]| {
        let instances = names
            .into_iter()
            .zip([-2.5, 0.0, 2.5])
            .map(|(name, x)| {
                standing_quad_with_material(&gpu, "white", Some(name), Vec3::new(x, 0.0, 1.0), 0.75)
            })
            .collect();
        let scene = Scene { instances, background: [0.5; 3], ..Default::default() };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, 3);
        [13, 32, 51].map(|x| img.pixel(x, 32))
    };
    let red = [255, 0, 0, 255];
    let green = [0, 255, 0, 255];
    let black = [0, 0, 0, 255];
    let blue = [0, 0, 255, 255];
    assert_eq!(draw(["plain"; 3]), [blue; 3]);
    assert_eq!(draw(["scarlet", "grass", "scarlet"]), [red, green, red]);
    assert_eq!(draw(["grass", "scarlet", "grass"]), [green, red, green]);
    assert_eq!(draw(["plain"; 3]), [black; 3]);
    assert_eq!(draw(["other", "plain", "other"]), [blue, black, blue]);
    assert_eq!(draw(["plain", "other", "plain"]), [black, blue, black]);
}

/// The script uniforms a player's scripts set (`SetShaderUniformFloat`,
/// `Int` and `Vec`: [`mg_render::ScriptUniforms`]) reach the programs that
/// declare them under the game's names (`inc_scriptable`'s, declared here
/// by hand), in both stages, and a change shows in the next picture of the
/// same renderer: four quads, before any is set (black, each zero) and
/// after: `scriptableFloat1` and `scriptableFloat16` as red and green, the
/// ints 1 and 16 as red and green of 255, `scriptableVec16`'s color, and
/// `scriptableVec2` read by the vertex program. Moonglow's own shader
/// draws the same either way.
#[test]
fn script_uniforms_reach_the_programs_and_a_change_shows() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255, 255, 255]);
    let fs = |name: &str, color: &str, declared: &str| {
        let text = format!(
            "#define SHADER_TYPE 2\n{declared}\nvarying vec3 vBlack;\nvarying vec3 vWhite;\nvoid main ()\n{{\n    gl_FragColor = vec4({color} + vBlack \
             * vWhite.r, 1.0);\n}}\n"
        );
        (name.to_string(), text)
    };
    for (name, text) in [
        fs(
            "fsfloats",
            "vec3(scriptableFloat1, scriptableFloat16, 0.0)",
            "uniform float scriptableFloat1;\nuniform float scriptableFloat16;",
        ),
        fs(
            "fsints",
            "vec3(float(scriptableInt1), float(scriptableInt16), 0.0) / 255.0",
            "uniform int scriptableInt1;\nuniform int scriptableInt16;",
        ),
        fs("fsvec", "scriptableVec16.rgb", "uniform vec4 scriptableVec16;"),
        fs("fsvarying", "vScript", "varying vec3 vScript;"),
    ] {
        assets.shaders.insert(name, text);
    }
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform vec4 scriptableVec2;
attribute vec4 vPos;
varying vec3 vWhite;
varying vec3 vBlack;
varying vec3 vScript;
void main ()
{
    vWhite = vec3(1.0);
    vBlack = vec3(0.0);
    vScript = scriptableVec2.rgb;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    assets.shaders.insert("vsscript".into(), vs.into());
    let mtr = |vs: &str, fs: &str| {
        let text = format!("customshaderVS {vs}\ncustomshaderFS {fs}\ntexture0 white\n");
        mg_image::mtr::Mtr::parse(text.as_bytes())
    };
    for (material, vs, fs) in [
        ("floats", "vslit", "fsfloats"),
        ("ints", "vslit", "fsints"),
        ("vec", "vslit", "fsvec"),
        ("varying", "vsscript", "fsvarying"),
    ] {
        assets.materials.insert(material.into(), mtr(vs, fs));
    }
    let (_, camera) = clip_space_scene(&gpu);
    let mut scene = Scene {
        instances: vec![
            standing_quad(&gpu, "floats", Vec3::new(-2.5, 0.0, 1.0), 0.75),
            standing_quad(&gpu, "ints", Vec3::new(0.0, 0.0, 1.0), 0.75),
            standing_quad(&gpu, "vec", Vec3::new(2.5, 0.0, 1.0), 0.75),
            standing_quad(&gpu, "varying", Vec3::new(0.0, 0.0, 3.5), 0.75),
        ],
        background: [1.0, 1.0, 1.0],
        ..Default::default()
    };
    let at = [(13, 32), (32, 32), (51, 32), (32, 13)];
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let before = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    save(&before, &mg_testkit::output_dir("render").join("script_uniforms_unset.png"));
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 4, "{:?}", r.drawn);
    for (x, y) in at {
        assert_eq!(before.pixel(x, y), [0, 0, 0, 255], "({x}, {y}) unset: zero");
    }
    let u = &mut scene.environment.script;
    u.set_float(0, 0.2);
    u.set_float(15, 1.0);
    u.set_int(0, 200);
    u.set_int(15, 40);
    u.set_vec(15, [0.0, 0.6, 1.0, 1.0]);
    u.set_vec(1, [1.0, 0.0, 1.0, 1.0]);
    let after = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    save(&after, &mg_testkit::output_dir("render").join("script_uniforms_set.png"));
    assert_eq!(r.game_shader_failures(), &[]);
    let near = |got: [u8; 4], want: [u8; 3]| (0..3).all(|i| got[i].abs_diff(want[i]) <= 1);
    for ((x, y), want) in
        at.into_iter().zip([[51, 255, 0], [200, 40, 0], [0, 153, 255], [255, 0, 255]])
    {
        assert!(near(after.pixel(x, y), want), "({x}, {y}): {:?}, not {want:?}", after.pixel(x, y));
    }

    // Moonglow's own shader reads none of them.
    let mut own = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let set = own.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    scene.environment.script = mg_render::ScriptUniforms::default();
    let unset = own.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert!(set.data == unset.data, "Moonglow's own shader is the same either way");
}

/// Two sources (the area's load order and a hak's) each with its own copy
/// of one program, `fswall`, drawing another color, drawn by one renderer
/// in turn: each draw is its own source's program, and switching back
/// compiles nothing again. A third source whose program is the same text
/// as the first's draws with the first's pipeline, made once. A source let
/// go of is let go of with what was kept of its programs.
#[test]
fn each_source_draws_its_own_programs() {
    let Some(gpu) = gpu() else { return };
    let source = |rgb: &str| {
        let mut a = clip_space_assets();
        a.identity = Some(mg_resman::Identity::new());
        a.opaque("white", [255, 255, 255]);
        let wall = format!(
            "#define SHADER_TYPE 2\nvarying vec2 vUv;\nvoid main ()\n{{\n    \
             gl_FragColor = vec4({rgb}, 1.0);\n}}\n"
        );
        a.shaders.insert("fswall".into(), wall);
        let mtr = "customshaderVS vslit\ncustomshaderFS fswall\ntexture0 white\n";
        a.materials.insert("wall".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
        a
    };
    let (a, b, c) = (source("1.0, 0.0, 0.0"), source("0.0, 0.0, 1.0"), source("1.0, 0.0, 0.0"));
    let (_, camera) = clip_space_scene(&gpu);
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "wall", Vec3::new(0.0, 0.0, 1.0), 0.75)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let draw = |r: &mut Renderer, s: &TestAssets| {
        let img = r.render_image(&gpu, s, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, 1, "{:?}", r.drawn);
        img.pixel(32, 32)
    };
    let red = [255, 0, 0, 255];
    let blue = [0, 0, 255, 255];
    assert_eq!(draw(&mut r, &a), red, "a's");
    assert_eq!(draw(&mut r, &b), blue, "b's");
    let made = r.game_shader_stats();
    assert_eq!(draw(&mut r, &a), red, "a's again");
    assert_eq!(draw(&mut r, &b), blue, "b's again");
    let again = r.game_shader_stats();
    assert_eq!((again.pipelines, again.compiled), (made.pipelines, made.compiled), "made once");
    assert_eq!(draw(&mut r, &c), red, "c's, a's text");
    let shared = r.game_shader_stats();
    assert_eq!(shared.pipelines, made.pipelines, "c's is a's pipeline");
    // b let go of (a second on): its programs with it, and a, c as before.
    drop(b);
    r.age_textures(std::time::Duration::from_secs(2));
    assert_eq!(draw(&mut r, &a), red, "a's, b gone");
    assert_eq!(draw(&mut r, &c), red, "c's, b gone");
    let after = r.game_shader_stats();
    assert_eq!(after.pipelines, made.pipelines, "a's and c's kept, made once");
}

/// Two meshes of one pipeline and material lying in one plane are drawn
/// by the game's programs in the order of the scene's instances, whatever
/// their meshes' addresses: one wins where they meet the same each run
/// (ordered by address, 8 of Tyrants of the Moonsea's 140 areas differed
/// from run to run by a few pixels). Two quads standing in the same place,
/// one texture (red on its left, blue on its right) each showing one half.
#[test]
fn coplanar_meshes_of_one_material_keep_the_scene_s_order() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let mut halves = Vec::new();
    for _ in 0..4 {
        for x in 0..4 {
            halves.extend(if x < 2 { [255, 0, 0, 255] } else { [0, 0, 255, 255] });
        }
    }
    let t = mg_image::Rgba { width: 4, height: 4, data: halves }.into_texture(false);
    assets.textures.insert("halves".into(), t);
    let (_, camera) = clip_space_scene(&gpu);
    let half = |u: f32| {
        let mut model = quad();
        if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
            m.textures[0] = Some("halves".into());
            m.uvs[0] = vec![[u, 0.5]; 4];
        }
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
        let t = Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0))
            * Mat4::from_rotation_x(90f32.to_radians())
            * Mat4::from_scale(Vec3::splat(3.0));
        Instance::new(model, t)
    };
    // (Texel centres: the second, red, and the third, blue.)
    let (red, blue) = (half(0.375), half(0.625));
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let mut shot = |instances: Vec<Instance>| {
        let scene = Scene { instances, background: [0.0, 0.0, 0.0], ..Default::default() };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64).pixel(32, 32)
    };
    let red_first = shot(vec![red.clone(), blue.clone()]);
    let blue_first = shot(vec![blue, red]);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 2, "{:?}", r.drawn);
    eprintln!("red first {red_first:?}, blue first {blue_first:?}");
    assert_ne!(red_first, blue_first, "the order of the scene's instances decides");
    assert!(
        (red_first, blue_first) == ([255, 0, 0, 255], [0, 0, 255, 255])
            || (red_first, blue_first) == ([0, 0, 255, 255], [255, 0, 0, 255]),
        "{red_first:?} {blue_first:?}"
    );
}

/// What a renderer drew before, and so in which places it keeps its materials
/// and pipelines, does not decide which of two coplanar meshes of different
/// materials wins: two renderers that made them in opposite orders draw the
/// same picture, whichever comes first in the scene, and bind the same
/// number of times.
#[test]
fn coplanar_meshes_of_two_materials_are_drawn_alike_by_every_renderer() {
    let Some(gpu) = gpu() else { return };
    let assets = clip_space_assets();
    let (_, camera) = clip_space_scene(&gpu);
    let mesh = |t: &str| standing_quad(&gpu, t, Vec3::new(0.0, 0.0, 1.0), 0.75);
    let (red, blue, green) = (mesh("red"), mesh("blue"), mesh("green"));
    let all = [&red, &blue, &green];
    let shot = |r: &mut Renderer, instances: Vec<&Instance>| {
        let instances: Vec<Instance> = instances.into_iter().cloned().collect();
        let n = instances.len();
        let scene = Scene { instances, background: [0.0, 0.0, 0.0], ..Default::default() };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, n, "{:?}", r.drawn);
        (img.data, r.drawn.materials, r.drawn.pipelines)
    };
    // Each pair, and all three, in both orders of the scene; by renderers
    // that made the materials in each order.
    let pictures = |made: [&Instance; 3]| {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        for m in made {
            shot(&mut r, vec![m]);
        }
        let mut out = Vec::new();
        for i in 0..3 {
            let (a, b) = (all[i], all[(i + 1) % 3]);
            out.push(shot(&mut r, vec![a, b]));
            out.push(shot(&mut r, vec![b, a]));
        }
        out.push(shot(&mut r, vec![&red, &blue, &green]));
        out.push(shot(&mut r, vec![&green, &blue, &red]));
        out
    };
    let first = pictures([&red, &blue, &green]);
    for (what, made) in [
        ("made the other way round", [&green, &blue, &red]),
        ("made with blue first", [&blue, &red, &green]),
    ] {
        for (i, (a, b)) in first.iter().zip(pictures(made)).enumerate() {
            assert!(a.0 == b.0, "picture {i}: {what}");
            assert_eq!((a.1, a.2), (b.1, b.2), "picture {i}: what is bound, {what}");
        }
    }
}

/// The same for two coplanar meshes of two program pairs, the pipelines
/// made in opposite orders.
#[test]
fn coplanar_meshes_of_two_programs_are_drawn_alike_by_every_renderer() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255, 255, 255]);
    for (name, rgb) in [("wall", "1.0, 0.0, 0.0"), ("rug", "0.0, 0.0, 1.0")] {
        let program = format!(
            "#define SHADER_TYPE 2\nvarying vec2 vUv;\nvoid main ()\n{{\n    \
             gl_FragColor = vec4({rgb}, 1.0);\n}}\n"
        );
        assets.shaders.insert(format!("fs{name}"), program);
        let mtr = format!("customshaderVS vslit\ncustomshaderFS fs{name}\ntexture0 white\n");
        assets.materials.insert(name.into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    }
    let (_, camera) = clip_space_scene(&gpu);
    let mesh = |t: &str| standing_quad(&gpu, t, Vec3::new(0.0, 0.0, 1.0), 0.75);
    let (wall, rug) = (mesh("wall"), mesh("rug"));
    let shot = |r: &mut Renderer, instances: Vec<Instance>| {
        let n = instances.len();
        let scene = Scene { instances, background: [0.0, 0.0, 0.0], ..Default::default() };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, n, "{:?}", r.drawn);
        img.pixel(32, 32)
    };
    let pictures = |made: [&Instance; 2]| {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        for m in made {
            shot(&mut r, vec![m.clone()]);
        }
        [
            shot(&mut r, vec![wall.clone(), rug.clone()]),
            shot(&mut r, vec![rug.clone(), wall.clone()]),
        ]
    };
    assert_eq!(pictures([&wall, &rug]), pictures([&rug, &wall]));
}

/// A source let go of frees its materials' places, in no order of their
/// own: the ones made in them later draw as a renderer that had none drawn
/// before does. (Eight renderers: each frees the places in an order of its
/// own.)
#[test]
fn coplanar_meshes_are_drawn_alike_after_a_source_is_let_go() {
    let Some(gpu) = gpu() else { return };
    let source = || {
        let mut a = clip_space_assets();
        a.identity = Some(mg_resman::Identity::new());
        a
    };
    let (_, camera) = clip_space_scene(&gpu);
    let names = ["red", "blue", "green"];
    let scene = || Scene {
        instances: (names.iter())
            .map(|t| standing_quad(&gpu, t, Vec3::new(0.0, 0.0, 1.0), 0.75))
            .collect(),
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let after = source();
    let scene = scene();
    let picture = |r: &mut Renderer, a: &TestAssets| {
        let img = r.render_image(&gpu, a, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, 3, "{:?}", r.drawn);
        img.data
    };
    let renderer = || {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        r
    };
    let fresh = picture(&mut renderer(), &after);
    for i in 0..8 {
        let mut r = renderer();
        let before = source();
        picture(&mut r, &before);
        drop(before);
        r.age_textures(std::time::Duration::from_secs(2));
        assert!(picture(&mut r, &after) == fresh, "renderer {i}");
    }
}

/// The authored include and pair of
/// [`an_authored_glsl_pair_draws_on_this_platform_s_gpu`], written as the
/// engine's shaders are.
const PLATFORM_INC: &str = r#"
#ifndef INC_PLATFORM
#define INC_PLATFORM
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform mat4 m_texture;
uniform vec4 screenParams;
uniform vec4 materialFrontDiffuse;
uniform int texture0Bound;
uniform int numLights;
uniform vec4 lightColor[MAX_NUM_LIGHTS];
varying vec2 vUv;
varying vec4 vTint;
#endif
"#;
const PLATFORM_VS: &str = r#"
#define SHADER_TYPE 1
#include "inc_platform"
attribute vec4 vPos;
attribute vec2 vTcIn;
// (The engine's baked light: Moonglow has none, its zeros.)
attribute vec4 vColor;
void main ()
{
    vUv = mat2(m_texture) * vTcIn;
    vTint = materialFrontDiffuse + vColor;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
const PLATFORM_FS: &str = r#"
#define SHADER_TYPE 2
#include "inc_platform"
uniform sampler2D texUnit0;
vec3 Sample(sampler2D tex, vec2 uv)
{
    return texture2D(tex, uv).rgb * float(texture0Bound);
}
void main ()
{
    vec3 c = Sample(texUnit0, vUv) * vTint.rgb;
    for (int i = 0; i < numLights; i++)
        c += lightColor[i].rgb;
    // (The frame's block: the picture's width, 64 pixels.)
    c.b += screenParams.x / 64.0;
    gl_FragColor = vec4(c, 1.0);
}
"#;

/// The game path on whatever GPU the platform has (CI's Windows runner
/// draws it with Direct3D 12, its macOS one with Metal, as no game install
/// is there for the stock programs): an authored pair written as the
/// engine's shaders are (loose uniforms, a `sampler2D` passed to a
/// function, varyings, an include), compiled by mg-shader, its uniforms in
/// the draw's block (`texture0Bound`, `materialFrontDiffuse`), the frame's
/// (`screenParams`, `m_proj`) and the lights' arrays, drawn and its pixels
/// read back. Prints the adapter it ran on to the test's output whether or
/// not output is captured, and fails rather than skip where an adapter is
/// there but the path doesn't draw.
#[test]
fn an_authored_glsl_pair_draws_on_this_platform_s_gpu() {
    use std::io::Write;
    let Some(gpu) = gpu() else {
        let _ = writeln!(std::io::stdout(), "game path: skipped, no GPU adapter");
        return;
    };
    let info = gpu.device.adapter_info();
    let mut assets = TestAssets::default();
    assets.opaque("red", [255, 0, 0]);
    let (inc, vs, fs) = (PLATFORM_INC, PLATFORM_VS, PLATFORM_FS);
    assets.shaders.insert("inc_platform".into(), inc.into());
    assets.shaders.insert("vslit".into(), vs.into());
    assets.shaders.insert("fslit".into(), fs.into());
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // One quad, and the same mesh twice more to its sides: three
    // instances of one draw, each in its own place.
    let quad = standing_quad(&gpu, "red", Vec3::new(0.0, 0.0, 1.0), 1.0);
    let beside = |x: f32| crate::Instance {
        transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)) * quad.transform,
        ..quad.clone()
    };
    // Lights that reach the quad on the left (one) and the one on the
    // right (two), each its own green: the program reads each instance's
    // lights through its places in the frame's (`mg_shader::LIGHT_TABLE`).
    let light = |x: f32, green: f32| mg_render::PointLight {
        position: Vec3::new(x, -1.0, 1.0),
        color: Vec3::new(0.0, green, 0.0),
        cutoff: 1.0,
        ambient_only: false,
        priority: 1,
        casts_shadows: false,
        shadow_lift: 0.0,
        shadow_radius: 10.0,
        object: None,
    };
    let scene = Scene {
        instances: vec![beside(-3.0), quad.clone(), beside(3.0)],
        lights: vec![light(3.0, 0.5), light(-3.0, 0.25), light(3.0, 0.25)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    let _ = writeln!(
        std::io::stdout(),
        "game path: {} ({:?}, {:?}): {} of the game's draws, failures {:?}, middle pixel {:?}",
        info.name,
        info.backend,
        info.device_type,
        r.drawn.game,
        r.game_shader_failures(),
        img.pixel(32, 32),
    );
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!((r.drawn.game, r.drawn.batches), (3, 1), "{:?}", r.drawn);
    save(&img, &mg_testkit::scratch_dir("render-platform").join("game_platform.png"));
    // The texture's red (bound, through the function), the material's
    // white, the lights' green (none in the middle), and the frame's width
    // as blue: in the middle and in each instance beside it.
    for (x, green) in [(32, 0), (9, 64), (55, 191)] {
        let p = img.pixel(x, 32);
        assert_eq!([p[0], p[2], p[3]], [255, 255, 255], "{x}: {p:?}");
        assert!(p[1].abs_diff(green) <= 1, "{x}: {p:?}, green {green}");
    }
    // Between and around the quads, the background.
    for (x, y) in [(1, 1), (20, 32), (44, 32)] {
        assert_eq!(img.pixel(x, y), [0, 0, 0, 255], "{x}, {y}");
    }
}

/// A program that doesn't compile is drawn with Moonglow's own shader
/// (the picture is the same as without the game's shaders) and reported
/// once, however many frames.
#[test]
fn a_program_that_does_not_compile_falls_back() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets
        .shaders
        .insert("fslit".into(), "#define SHADER_TYPE 2\nvoid main() { gl_FragColor = ; }\n".into());
    let (scene, camera) = clip_space_scene(&gpu);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    let again = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.drawn.game, 0);
    let failures = r.game_shader_failures();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].0, "vslit/fslit");
    assert!(failures[0].1.contains("fslit"), "{failures:?}");
    let mut own = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let theirs = own.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert!(img.data == theirs.data && again.data == theirs.data);
}

/// A UV sphere of radius 1 (`rings` × `segments`), textured `texture`.
fn sphere(texture: &str, rings: u32, segments: u32) -> Model {
    let (mut vertices, mut normals, mut uvs, mut faces) = (vec![], vec![], vec![], vec![]);
    for r in 0..=rings {
        let theta = std::f32::consts::PI * r as f32 / rings as f32;
        for s in 0..=segments {
            let phi = std::f32::consts::TAU * s as f32 / segments as f32;
            let n = [theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos()];
            vertices.push(n);
            normals.push(n);
            uvs.push([s as f32 / segments as f32 * 2.0, r as f32 / rings as f32]);
        }
    }
    let at = |r: u32, s: u32| r * (segments + 1) + s;
    for r in 0..rings {
        for s in 0..segments {
            let (a, b, c, d) = (at(r, s), at(r + 1, s), at(r + 1, s + 1), at(r, s + 1));
            // Counter-clockwise seen from outside.
            faces.push(Face { vertices: [a, b, c], material: 0 });
            faces.push(Face { vertices: [a, c, d], material: 0 });
        }
    }
    let n = vertices.len() as u32;
    let mesh = Mesh {
        diffuse: [0.9, 0.85, 0.8],
        ambient: [1.0; 3],
        render: true,
        textures: [Some(texture.into()), None, None, None],
        vertices,
        normals,
        uvs: [uvs, vec![], vec![], vec![]],
        faces,
        source: (0..n).collect(),
        ..Default::default()
    };
    let mut root = Node::new("sphere", NodeKind::Dummy);
    root.children = vec![1];
    let mut m = Node::new("ball", NodeKind::Mesh(Box::new(mesh)));
    m.parent = Some(0);
    Model {
        name: "sphere".into(),
        animation_scale: 1.0,
        nodes: vec![root, m],
        ..Default::default()
    }
}

/// The authored textures, the install's shaders.
struct WithGameShaders<'a> {
    own: TestAssets,
    game: &'a mg_resman::ResMan,
}

impl mg_render::Assets for WithGameShaders<'_> {
    fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
        self.own.texture(name).or_else(|| mg_render::Assets::texture(self.game, name))
    }

    fn material(&self, name: &str) -> Option<mg_image::mtr::Mtr> {
        self.own.material(name).or_else(|| mg_render::Assets::material(self.game, name))
    }

    fn txi(&self, name: &str) -> Option<mg_image::txi::Txi> {
        self.own.txi(name).or_else(|| mg_render::Assets::txi(self.game, name))
    }

    fn shader(&self, name: &str) -> Option<String> {
        self.own.shader(name).or_else(|| mg_render::Assets::shader(self.game, name))
    }
}

/// How two pictures differ where either shows something other than the
/// background: per channel (0–255), the mean, the 99th percentile and the
/// largest difference, and over how many pixels; pixels where either has
/// a channel at 255 (what the game's post pass, which neither runs, would
/// tone down: Moonglow's shader clamps them as it does) are left out and
/// counted.
struct Difference {
    pixels: usize,
    saturated: usize,
    mean: f32,
    p99: u8,
    max: u8,
}

fn difference(
    a: &mg_image::Rgba,
    b: &mg_image::Rgba,
    background: [u8; 4],
) -> (Difference, mg_image::Rgba) {
    let mut diffs = Vec::new();
    let mut saturated = 0;
    let mut picture =
        mg_image::Rgba { width: a.width, height: a.height, data: vec![0; a.data.len()] };
    for (i, (p, q)) in a.data.as_chunks::<4>().0.iter().zip(b.data.as_chunks::<4>().0).enumerate() {
        if *p == background && *q == background {
            continue;
        }
        if p[..3].contains(&255) || q[..3].contains(&255) {
            saturated += 1;
            continue;
        }
        let d: [u8; 3] = std::array::from_fn(|c| p[c].abs_diff(q[c]));
        diffs.extend_from_slice(&d);
        for (c, d) in d.iter().enumerate() {
            picture.data[i * 4 + c] = d.saturating_mul(16);
        }
        picture.data[i * 4 + 3] = 255;
    }
    let mut sorted = diffs.clone();
    sorted.sort_unstable();
    let pct = |q: f32| {
        sorted
            .get(((sorted.len() as f32 * q) as usize).min(sorted.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0)
    };
    let mean = diffs.iter().map(|&d| f32::from(d)).sum::<f32>() / diffs.len().max(1) as f32;
    (
        Difference {
            pixels: diffs.len() / 3,
            saturated,
            mean,
            p99: pct(0.99),
            max: sorted.last().copied().unwrap_or(0),
        },
        picture,
    )
}

/// The WGSL port's oracle: the game's own `vslit`/`fslit` (and `_nm`,
/// `_sm`, `_sm_nm` where a game model asks for them), compiled from the
/// install, against Moonglow's WGSL shader, on the same scenes: a textured
/// sphere on a textured ground in an area light, a point light and fog;
/// then a tile, a placeable and a skinned creature of the game's. Pictures
/// of both and of their difference (×16) are written to
/// `target/test-output/render/game_*.png`.
#[test]
fn the_game_s_lit_shaders_match_moonglow_s() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let dir = mg_testkit::output_dir("render");
    let mut own = TestAssets::default();
    // A checker of two colours with a gradient across it, no alpha.
    let (w, h) = (64u32, 64u32);
    let mut data = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let check = ((x / 8) + (y / 8)) % 2 == 0;
            let g = (y * 255 / h) as u8;
            data.extend_from_slice(&if check { [200, 120, g / 2, 255] } else { [60, g, 170, 255] });
        }
    }
    own.textures.insert(
        "mgchecker".into(),
        mg_image::Rgba { width: w, height: h, data: data.clone() }.into_texture(false),
    );
    // The same, its alpha the environment map's share (1 - reflectivity)
    // in every other check.
    let mut reflective = data;
    for (i, p) in reflective.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as u32 % w, i as u32 / w);
        p[3] = if ((x / 8) + (y / 8)) % 2 == 0 { 255 } else { 90 };
    }
    own.textures.insert(
        "mgshiny".into(),
        mg_image::Rgba { width: w, height: h, data: reflective }.into_texture(true),
    );
    // An environment map: a sky over a dark ground.
    let env: Vec<u8> = (0..32 * 32)
        .flat_map(|i| if i / 32 < 16 { [90, 140, 220, 255] } else { [70, 50, 30, 255] })
        .collect();
    own.textures.insert(
        "mgenv".into(),
        mg_image::Rgba { width: 32, height: 32, data: env }.into_texture(false),
    );
    // A cube map: six faces of 64 texels, each a checker of its own
    // colours (so that the level it is read at shows).
    own.txis.insert("mgcube".into(), mg_image::txi::Txi::parse(b"cube 1\nfilerange 6\n"));
    for face in 0..6u8 {
        let face_data: Vec<u8> = (0..64 * 64u32)
            .flat_map(|i| {
                let check = ((i % 64) / 4 + (i / 64) / 4) % 2 == 0;
                let c = 40 + face * 35;
                if check { [c, 255 - c, 120, 255] } else { [220, c / 2, 255 - c, 255] }
            })
            .collect();
        own.textures.insert(
            format!("mgcube{face}"),
            mg_image::Rgba { width: 64, height: 64, data: face_data }.into_texture(false),
        );
    }
    // A normal map of ridges along u, and a specular map of stripes.
    let normal: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let x = (i % w) as f32 / w as f32 * std::f32::consts::TAU * 4.0;
            [((0.3 * x.sin() + 0.5) * 255.0) as u8, 128, 255, 255]
        })
        .collect();
    own.textures.insert(
        "mgnormal".into(),
        mg_image::Rgba { width: w, height: h, data: normal }.into_texture(false),
    );
    let spec: Vec<u8> = (0..w * h)
        .flat_map(|i| if (i / w) % 16 < 8 { [200, 200, 200, 255] } else { [20, 20, 20, 255] })
        .collect();
    own.textures.insert(
        "mgspec".into(),
        mg_image::Rgba { width: w, height: h, data: spec }.into_texture(false),
    );
    // A decal: the checker, its TXI `decal 1`.
    own.textures.insert("mgdecal".into(), own.textures["mgchecker"].clone());
    own.txis.insert("mgdecal".into(), mg_image::txi::Txi::parse(b"decal 1\n"));
    // A tile's ground turned a quarter with its texture, normal- and
    // height-mapped (`fslit_nm`) with tangents of its own: the parallax's
    // direction turned as the texture is (`inc_displacement`'s
    // `mat2(m_texture)`). Its height map rises and falls along u alone.
    let ridges: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let x = (i % w) as f32 / w as f32 * std::f32::consts::TAU * 3.0;
            let v = ((0.5 + 0.5 * x.sin()) * 255.0) as u8;
            [v, v, v, 255]
        })
        .collect();
    let flat: Vec<u8> = [128u8, 128, 255, 255].repeat((w * h) as usize);
    own.textures.insert(
        "mgheight".into(),
        mg_image::Rgba { width: w, height: h, data: ridges }.into_texture(false),
    );
    own.textures.insert(
        "mgflat".into(),
        mg_image::Rgba { width: w, height: h, data: flat }.into_texture(false),
    );
    let mtr = "renderhint NormalAndSpecMapped\ntexture0 mgchecker\ntexture1 mgflat\n\
        texture4 mgheight\n";
    own.materials.insert("mgturnedh".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    own.textures.insert("mgturnedh".into(), own.textures["mgchecker"].clone());
    let assets = WithGameShaders { own, game: &rm };

    let ball = Arc::new(GpuModel::new(&gpu, Arc::new(sphere("mgchecker", 24, 48))));
    let mut ground = quad();
    if let NodeKind::Mesh(m) = &mut ground.nodes[1].kind {
        m.textures[0] = Some("mgchecker".into());
        m.uvs[0] = vec![[0.0, 0.0], [3.0, 0.0], [3.0, 3.0], [0.0, 3.0]];
        m.diffuse = [0.8; 3];
    }
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(ground)));
    let area = AreaLight {
        ambient: Vec3::new(0.08, 0.08, 0.1),
        diffuse: Vec3::new(0.45, 0.42, 0.38),
        direction: Vec3::new(0.4, -0.5, 0.75).normalize(),
    };
    let light = mg_render::PointLight::new(
        Vec3::new(-1.8, -1.6, 1.2),
        Vec3::new(1.0, 0.75, 0.5),
        6.0,
        false,
        2,
    );
    let fog = mg_render::Fog { start: 6.0, end: 16.0, color: Vec3::new(0.45, 0.5, 0.55) };
    let base = Scene {
        area,
        lights: vec![light],
        fog: Some(fog),
        // (Magenta: what is left of it is the background.)
        background: [1.0, 0.0, 1.0],
        ..Default::default()
    };
    let sphere_scene = Scene {
        instances: vec![
            Instance::new(ball, Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0))),
            Instance::new(ground, Mat4::from_scale(Vec3::new(5.0, 5.0, 1.0))),
        ],
        ..base.clone()
    };
    let camera =
        Camera::orbit(Vec3::new(0.0, 0.0, 0.8), 7.0, -70f32.to_radians(), 28f32.to_radians());
    // A sphere that reflects (`_sm`), and one normal- and specular-mapped
    // with tangents (`_nm`), in the same light.
    let close =
        Camera::orbit(Vec3::new(0.0, 0.0, 1.0), 3.5, -70f32.to_radians(), 20f32.to_radians());
    let mut shiny = Instance::new(
        Arc::new(GpuModel::new(&gpu, Arc::new(sphere("mgshiny", 24, 48)))),
        Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    );
    shiny.env_map = Some("mgenv".into());
    // (The same reflecting a cube map: its level worked out in Moonglow's
    // shader, as Metal can't be given a cube's gradients; cube maps are
    // uploaded with their smaller levels, which both read.)
    let shiny_cube = Instance { env_map: Some("mgcube".into()), ..shiny.clone() };
    let mut bumpy = sphere("mgchecker", 24, 48);
    if let NodeKind::Mesh(m) = &mut bumpy.nodes[1].kind {
        m.textures[1] = Some("mgnormal".into());
        m.textures[2] = Some("mgspec".into());
        // (Its maps read with a render hint, as the game reads them.)
        m.renderhint = Some("normalandspecmapped".into());
        // Along +u, around the axis.
        m.tangents = m
            .vertices
            .iter()
            .map(|v| {
                let t = Vec3::new(-v[1], v[0], 0.0).normalize_or(Vec3::X);
                [t.x, t.y, t.z, 1.0]
            })
            .collect();
    }
    let bumpy = Instance::new(
        Arc::new(GpuModel::new(&gpu, Arc::new(bumpy))),
        Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    );
    // M4: a decal (`vsvt`/`fst`, unlit); a sphere without texture
    // coordinates (`vslitnotex`); a tile's ground turned a quarter with
    // its texture (`rotatetexture`: `m_texture`, and Moonglow's turn).
    let mut decal = quad();
    let mut bare = sphere("mgchecker", 24, 48);
    let mut turned = quad();
    for (m, texture) in
        [(&mut decal, "mgdecal"), (&mut bare, "mgchecker"), (&mut turned, "mgchecker")]
    {
        if let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind {
            mesh.textures[0] = Some(texture.into());
            if texture == "mgdecal" || mesh.vertices.len() == 4 {
                mesh.uvs[0] = vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
            } else {
                mesh.uvs[0].clear();
            }
            mesh.rotate_texture = true;
        }
    }
    let decal = Instance::new(
        Arc::new(GpuModel::new(&gpu, Arc::new(decal))),
        Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    );
    let bare = Instance::new(
        Arc::new(GpuModel::new(&gpu, Arc::new(bare))),
        Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    );
    let turned = Instance {
        tile: true,
        ..Instance::new(
            Arc::new(GpuModel::new(&gpu, Arc::new(turned))),
            Mat4::from_rotation_translation(
                glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vec3::new(0.0, 0.0, 1.0),
            ),
        )
    };
    let mut raised = quad();
    if let NodeKind::Mesh(mesh) = &mut raised.nodes[1].kind {
        mesh.textures[0] = Some("mgturnedh".into());
        mesh.uvs[0] = vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        mesh.rotate_texture = true;
        mesh.tangents = vec![[1.0, 0.0, 0.0, 1.0]; 4];
    }
    let raised = Instance {
        tile: true,
        ..Instance::new(
            Arc::new(GpuModel::new(&gpu, Arc::new(raised))),
            Mat4::from_rotation_translation(
                glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vec3::new(0.0, 0.0, 1.0),
            ),
        )
    };
    let slant =
        Camera::orbit(Vec3::new(0.0, 0.0, 1.0), 2.5, -40f32.to_radians(), 35f32.to_radians());
    let mut scenes = vec![
        ("sphere", sphere_scene, camera),
        ("reflecting", Scene { instances: vec![shiny], ..base.clone() }, close),
        ("reflecting_cube", Scene { instances: vec![shiny_cube], ..base.clone() }, close),
        ("normal_mapped", Scene { instances: vec![bumpy], ..base.clone() }, close),
        ("decal", Scene { instances: vec![decal], ..base.clone() }, close),
        ("no_uvs", Scene { instances: vec![bare], ..base.clone() }, close),
        ("tile_turned", Scene { instances: vec![turned], ..base.clone() }, close),
        ("tile_turned_height_mapped", Scene { instances: vec![raised], ..base.clone() }, slant),
    ];
    for name in ["tcn01_a01_01", "plc_a01", "c_wolf"] {
        let data = rm.get_named(name, mg_core::ResType::MDL).unwrap();
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(Model::read(&data).unwrap())));
        let camera = framing(&model);
        let mut scene = base.clone();
        // The point light by the model, at its size.
        let c = camera.target;
        let r = (camera.eye - c).length() * 0.3;
        scene.lights = vec![mg_render::PointLight::new(
            c + Vec3::new(-r, -r, r),
            Vec3::new(1.0, 0.75, 0.5),
            r * 2.0,
            false,
            2,
        )];
        scene.fog = Some(mg_render::Fog {
            start: (camera.eye - c).length() * 0.8,
            end: (camera.eye - c).length() * 2.5,
            ..fog
        });
        scene.instances = vec![Instance::new(model, Mat4::IDENTITY)];
        scenes.push((name, scene, camera));
    }

    // The tile's texture is turned: its picture is not the one it has
    // unturned (a mutation check of the scene that follows).
    {
        let (_, scene, camera) = scenes.iter().find(|(n, ..)| *n == "tile_turned").unwrap();
        let mut unturned = scene.clone();
        unturned.instances[0].tile = false;
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        let a = r.render_image(&gpu, &assets, scene, camera, 320, 320);
        let b = r.render_image(&gpu, &assets, &unturned, camera, 320, 320);
        let differ = a.data.chunks(4).zip(b.data.chunks(4)).filter(|(p, q)| p != q).count();
        assert!(differ > 5000, "the turned texture: {differ} pixels differ");
    }
    let mut failures = Vec::new();
    for (name, scene, camera) in &scenes {
        // (Renderers of the scene's own: a failure, and what is kept from
        // a frame, are of this scene alone.)
        let mut theirs = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        theirs.game_shaders = true;
        let mut ours = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        let game = theirs.render_image(&gpu, &assets, scene, camera, 320, 320);
        let drawn = theirs.drawn;
        assert_eq!(theirs.game_shader_failures(), &[], "{name}");
        let wgsl = ours.render_image(&gpu, &assets, scene, camera, 320, 320);
        let bg = [255, 0, 255, 255];
        let (d, picture) = difference(&game, &wgsl, bg);
        save(&game, &dir.join(format!("game_{name}_stock.png")));
        save(&wgsl, &dir.join(format!("game_{name}_wgsl.png")));
        save(&picture, &dir.join(format!("game_{name}_diff.png")));
        eprintln!(
            "{name}: {} of {} meshes by the game's shaders; {} pixels compared ({} saturated left out): \
             mean {:.2}, 99% within {}, at most {} (of 255)",
            drawn.game, drawn.meshes, d.pixels, d.saturated, d.mean, d.p99, d.max
        );
        if drawn.game == 0 || d.pixels < 1000 {
            failures.push(format!("{name}: nothing compared ({drawn:?})"));
        }
        // The tolerance: the same equations, in another language; 1 in
        // 255 for rounding. The environment map is sampled as the game's
        // `texture2D(texUnitEnv, uv, bias)` samples it, the roughness a
        // bias over the level the derivatives give (M4: before, at the
        // roughness's level outright, `_sm` differed by 0.73 / 99% 15 and
        // `_nm` by 1.11 / 11 of 255; after, 0.00 / 0 and 0.08 / 2; with the
        // derivatives taken from the normal after the parallax and the bend
        // of a normal facing away, as the game's are, 0.04 / 1). The
        // parallax (`displace`) differs by 0.26 / 3 on a tile's ground
        // unturned; turned with its texture, by 17.84 / 90 before its
        // direction was turned as `inc_displacement` turns it, 0.33 / 4
        // after.
        let (mean, p99) = if name.contains("height") { (0.6, 4) } else { (0.5, 1) };
        if d.mean > mean || d.p99 > p99 {
            failures.push(format!("{name}: mean {:.2}, 99% {}, max {}", d.mean, d.p99, d.max));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A material's custom pair is lit, by Moonglow's own shader, as its
/// fragment program lights it: the game's `fslit_nm` under another name
/// (as Heed's `fhss_skintile` is) without a render hint, as the normal-
/// mapped programs light (no light softened past the terminator), and the
/// game's `fslit` so named as the stock one does (softened); the game's
/// programs draw the two apart. Before, Moonglow's own shader lit both as
/// `fslit`.
#[test]
fn a_custom_pair_is_lit_as_its_fragment_program_lights() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let dir = mg_testkit::output_dir("render");
    let source = |name: &str| mg_render::Assets::shader(&rm, name).unwrap();
    let mut own = TestAssets::default();
    own.solid("mgplain", [180, 160, 140, 255]);
    // (The pairs under names of their own: custom, not the stock choice.)
    own.shaders.insert("vsmgnm".into(), source("vslit_nm"));
    own.shaders.insert("fsmgnm".into(), source("fslit_nm").replace("KEYHOLING 1", "KEYHOLING 0"));
    own.shaders.insert("vsmglit".into(), source("vslit"));
    own.shaders.insert("fsmglit".into(), source("fslit"));
    let mtr = |text: &str| mg_image::mtr::Mtr::parse(text.as_bytes());
    own.materials.insert("mgnm".into(), mtr("customshadervs vsmgnm\ncustomshaderfs fsmgnm\n"));
    own.materials.insert("mglit".into(), mtr("customshadervs vsmglit\ncustomshaderfs fsmglit\n"));
    let assets = WithGameShaders { own, game: &rm };
    let ball = |material: &str| {
        let mut m = sphere("mgplain", 32, 64);
        if let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind {
            mesh.material = Some(material.into());
        }
        Instance::new(
            Arc::new(GpuModel::new(&gpu, Arc::new(m))),
            Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0)),
        )
    };
    // Lit from the side, by the area and a point light, the terminator in
    // sight; a dark ambient, as Heed's.
    let scene = |material: &str| Scene {
        instances: vec![ball(material)],
        area: AreaLight {
            ambient: Vec3::splat(0.04),
            diffuse: Vec3::splat(0.4),
            direction: Vec3::new(1.0, 0.2, 0.3).normalize(),
        },
        lights: vec![mg_render::PointLight::new(
            Vec3::new(-2.5, -0.5, 1.5),
            Vec3::new(1.0, 0.8, 0.6),
            4.0,
            false,
            2,
        )],
        background: [1.0, 0.0, 1.0],
        ..Default::default()
    };
    let camera =
        Camera::orbit(Vec3::new(0.0, 0.0, 1.0), 3.5, -90f32.to_radians(), 5f32.to_radians());
    let bg = [255, 0, 255, 255];
    let mut pictures = Vec::new();
    for material in ["mgnm", "mglit"] {
        let scene = scene(material);
        let mut theirs = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        theirs.game_shaders = true;
        let game = theirs.render_image(&gpu, &assets, &scene, &camera, 320, 320);
        assert_eq!(theirs.game_shader_failures(), &[], "{material}");
        assert_eq!(theirs.drawn.game, 1, "{material}: drawn by its pair");
        let mut ours = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        let wgsl = ours.render_image(&gpu, &assets, &scene, &camera, 320, 320);
        let (d, picture) = difference(&game, &wgsl, bg);
        save(&game, &dir.join(format!("custom_{material}_game.png")));
        save(&wgsl, &dir.join(format!("custom_{material}_wgsl.png")));
        save(&picture, &dir.join(format!("custom_{material}_diff.png")));
        eprintln!(
            "{material}: {} pixels: mean {:.2}, 99% within {}, at most {}",
            d.pixels, d.mean, d.p99, d.max
        );
        assert!(d.pixels > 10_000, "{material}: the sphere is seen");
        assert!(d.mean <= 0.5 && d.p99 <= 2, "{material}: mean {:.2}, 99% {}", d.mean, d.p99);
        pictures.push(game);
    }
    // (The two programs light the sphere apart: what is compared shows.)
    let (d, _) = difference(&pictures[0], &pictures[1], bg);
    eprintln!("fslit_nm and fslit apart: mean {:.2}, at most {}", d.mean, d.max);
    assert!(d.max >= 8, "the two light alike: {}", d.max);
}

// Materials' own programs (`docs/shaders-proposal.md`, M2): authored
// stand-ins for a custom shader pair (the game's and The Domains of Dread's
// are read only from an install and its haks, in `mg-corpus-tests`).

/// A vertex program that sways a mesh along x by the clock and an MTR
/// parameter, and a fragment program that draws the texture, or an MTR's
/// color where an int parameter says so, with the texture's alpha.
fn authored_custom_pair(assets: &mut TestAssets) {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform mat4 m_m;
uniform int worldtimerTimeOfDay;
uniform float fSwayStrength;
attribute vec4 vPos;
attribute vec2 vTcIn;
varying vec2 vUv;
void main ()
{
    vUv = vTcIn;
    vec4 p = vPos;
    p.x += sin(float(worldtimerTimeOfDay) * 0.001) * fSwayStrength;
    gl_Position = m_proj * (m_mv * p) + vec4(0.0 * (m_m * vPos).y);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform vec4 vOverrideColor;
uniform int iForceOverrideColor;
varying vec2 vUv;
void main ()
{
    vec4 t = texture2D(texUnit0, vUv);
    vec3 c = iForceOverrideColor == 1 ? vOverrideColor.rgb : t.rgb;
    gl_FragColor = vec4(c, t.a);
}
"#;
    assets.shaders.insert("vs_sway".into(), vs.into());
    assets.shaders.insert("fs_tint".into(), fs.into());
}

/// A material that names a program pair is drawn with it, its parameters
/// filled by name (a float, a vector, an int), and moves with the clock:
/// two times, two pictures. With the game's shaders off, Moonglow's own
/// draws it, and it stands still.
#[test]
fn a_material_s_own_programs_draw_it_and_move_with_the_clock() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    assets.opaque("swaying", [255, 0, 0]);
    let mtr = "customshadervs vs_sway\ncustomshaderfs fs_tint\n\
        parameter float fSwayStrength 0.5\nparameter float vOverrideColor 0.0 1.0 0.0 1.0\n\
        parameter int iForceOverrideColor 1\n";
    assets.materials.insert("swaying".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let shot = |r: &mut Renderer, time: f32| {
        let scene = Scene {
            instances: vec![standing_quad(&gpu, "swaying", Vec3::new(0.0, 0.0, 1.0), 1.0)],
            background: [0.0, 0.0, 0.0],
            time,
            ..Default::default()
        };
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64)
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let still = shot(&mut r, 0.0);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!((r.drawn.game, r.drawn.timed), (1, 1), "{:?}", r.drawn);
    // The MTR's color, by its int parameter.
    assert_eq!(still.pixel(32, 32), [0, 255, 0, 255]);
    // At 1.5 s it has swayed by half its width (sin 1.5 · 0.5 of its 2 m).
    let swayed = shot(&mut r, 1.5);
    save(&still, &mg_testkit::output_dir("render").join("game_custom_still.png"));
    save(&swayed, &mg_testkit::output_dir("render").join("game_custom_swayed.png"));
    let green = |img: &mg_image::Rgba| {
        (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| img.pixel(x, y)[1] > 128)
            .map(|(x, _)| x as f32)
            .sum::<f32>()
    };
    assert_ne!(still.data, swayed.data);
    assert!(green(&swayed) > green(&still), "it moved towards +x");

    // Off: Moonglow's own shader, the texture's red, still.
    let mut own = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let (a, b) = (shot(&mut own, 0.0), shot(&mut own, 1.5));
    assert_eq!((own.drawn.game, own.drawn.timed), (0, 0));
    let p = a.pixel(32, 32);
    assert!(p[0] > 60 && p[1] < 40, "{p:?}");
    assert_eq!(a.data, b.data);
}

/// A program with an array of samplers is drawn (its elements split as
/// single samplers are), not refused: the elements, which the engine binds
/// no texture of its own to, read white, and the material's texture shows.
/// A uniform that is a struct (or an array of them), which no MTR fills,
/// is zero.
#[test]
fn a_program_with_an_array_of_samplers_or_a_struct_draws() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    let fs = "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\nuniform sampler2D extra[2];\n\
        struct Glow { vec4 color; float strength; };\nuniform Glow glow;\nuniform Glow glows[2];\n\
        varying vec2 vUv;\nvoid main ()\n{\n    gl_FragColor = texture2D(texUnit0, vUv)\n\
        * texture2D(extra[1], vUv) * texture2D(extra[0], vUv)\n\
        + glow.color * glow.strength + glows[1].color;\n}\n";
    assets.shaders.insert("fs_arrays".into(), fs.into());
    assets.opaque("arrays", [255, 0, 0]);
    let mtr = "customshadervs vs_sway\ncustomshaderfs fs_arrays\ntexture0 arrays\n";
    assets.materials.insert("arrays".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "arrays", Vec3::new(0.0, 0.0, 1.0), 1.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 1, "{:?}", r.drawn);
    assert_eq!(img.pixel(32, 32), [255, 0, 0, 255]);
}

/// A program that works in the screen's pixels and reads no framebuffer
/// copy counts `gl_FragCoord.y` from the bottom, as OpenGL does: painting
/// its height in the picture, it is bright at the top and dark at the
/// bottom, its height `screenParams'` (read by the program or not). One
/// with no height to count from (neither a copy nor `screenParams`) falls
/// back to Moonglow's own shader, said.
#[test]
fn a_program_in_the_screen_s_pixels_counts_from_the_bottom() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    let programs = [
        ("fs_screen", "uniform vec2 screenParams;\n", "gl_FragCoord.y / screenParams.y"),
        ("fs_unread", "uniform vec2 screenParams;\n", "gl_FragCoord.y / 64.0"),
        ("fs_heightless", "", "gl_FragCoord.y / 64.0"),
    ];
    for (name, declared, red) in programs {
        let fs = format!(
            "#define SHADER_TYPE 2\n{declared}void main ()\n{{\n    \
             gl_FragColor = vec4({red}, 0.0, 0.0, 1.0);\n}}\n"
        );
        assets.shaders.insert(name.into(), fs);
        assets.opaque(name, [0, 0, 255]);
        let mtr = format!("customshadervs vs_sway\ncustomshaderfs {name}\n");
        assets.materials.insert(name.into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    }
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    for (name, _, _) in programs {
        let scene = Scene {
            // (Larger than the view: every pixel of it.)
            instances: vec![standing_quad(&gpu, name, Vec3::new(0.0, 0.0, 1.0), 20.0)],
            background: [0.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        let (top, bottom) = (img.pixel(32, 0), img.pixel(32, 63));
        if name == "fs_heightless" {
            assert_eq!(r.drawn.game, 0, "{name}");
            let failures = r.game_shader_failures();
            assert!(
                failures
                    .iter()
                    .any(|(what, why)| what.ends_with(name) && why.contains("screenParams")),
                "{failures:?}"
            );
            continue;
        }
        assert_eq!(r.game_shader_failures(), &[], "{name}");
        assert_eq!(r.drawn.game, 1, "{name}");
        assert!(top[0] >= 250 && bottom[0] <= 5, "{name}: top {top:?}, bottom {bottom:?}");
    }
}

/// A program that names a uniform block of its own beside its loose
/// uniforms (`uniform Tint { … };`) is drawn by its programs, the block's
/// members filled by name as the loose ones are (an MTR's parameter), where
/// it fell back to Moonglow's own shader (its uniforms not split).
#[test]
fn a_program_with_a_named_uniform_block_draws() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    let fs = "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\nuniform float fScale;\n\
        uniform Tint { vec4 vTint; };\nvarying vec2 vUv;\nvoid main ()\n{\n    \
        gl_FragColor = vec4(vTint.rgb * fScale, 1.0) + texture2D(texUnit0, vUv) * 0.0;\n}\n";
    assets.shaders.insert("fs_named".into(), fs.into());
    assets.opaque("named", [255, 0, 0]);
    let mtr = "customshadervs vs_sway\ncustomshaderfs fs_named\n\
        parameter float vTint 0.0 1.0 0.0 1.0\nparameter float fScale 1.0\n";
    assets.materials.insert("named".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "named", Vec3::new(0.0, 0.0, 1.0), 1.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 1, "{:?}", r.drawn);
    assert_eq!(img.pixel(32, 32), [0, 255, 0, 255], "the block's member, the MTR's green");
}

/// A see-through mesh whose vertex program lifts it by an MTR's offset
/// (`…Offset…`, meters: The Domains of Dread's grass by
/// `fTilesetMeshOffsetZ`) is blended in its place among the others where
/// it is drawn, not where its box is: lifted in front of another
/// see-through mesh, it is blended over that one, though a mesh of its
/// material that comes before both would take it into its draw (its box
/// grown by the offset meets the other's); and lifted into the view from
/// below it, it is drawn (its box was out of the camera's sight).
#[test]
fn a_mesh_lifted_by_its_mtr_s_offset_is_blended_where_it_is_drawn() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let vs = |offset: bool| {
        format!(
            "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\n{}\
             attribute vec4 vPos;\nattribute vec2 vTcIn;\nvarying vec2 vUv;\nvoid main ()\n{{\n    \
             vUv = vTcIn;\n    vec4 p = vPos;\n    {}\n    gl_Position = m_proj * (m_mv * p);\n}}\n",
            if offset { "uniform float fTestOffsetZ;\n" } else { "" },
            if offset { "p.y += fTestOffsetZ;" } else { "" },
        )
    };
    let fs = "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\nvarying vec2 vUv;\n\
        void main ()\n{\n    gl_FragColor = texture2D(texUnit0, vUv);\n}\n";
    assets.shaders.insert("vs_lifted".into(), vs(true));
    assets.shaders.insert("vs_still".into(), vs(false));
    assets.shaders.insert("fs_plain".into(), fs.into());
    assets.solid("lifted", [255, 0, 0, 128]);
    assets.solid("still", [0, 0, 255, 128]);
    // (A quad a meter a side, of 2 at 0.5: 10 of its y is 5 m up.)
    let lifted = "customshadervs vs_lifted\ncustomshaderfs fs_plain\n\
        parameter float fTestOffsetZ 10.0\n";
    let still = "customshadervs vs_still\ncustomshaderfs fs_plain\n";
    assets.materials.insert("lifted".into(), mg_image::mtr::Mtr::parse(lifted.as_bytes()));
    assets.materials.insert("still".into(), mg_image::mtr::Mtr::parse(still.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 5.0),
        target: Vec3::new(0.0, 0.0, 5.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // Back to front: one of the lifted material far off to the side, the
    // still one 5 m up, the other lifted one nearer, lifted in front of
    // the still one (a sway's meter round its box would not reach it).
    let scene = Scene {
        instances: vec![
            standing_quad(&gpu, "lifted", Vec3::new(3.0, 2.0, 0.0), 0.5),
            standing_quad(&gpu, "still", Vec3::new(0.0, 0.0, 5.0), 0.5),
            standing_quad(&gpu, "lifted", Vec3::new(0.0, -1.0, 0.0), 0.5),
        ],
        background: [0.0, 0.0, 0.0],
        area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    save(&img, &mg_testkit::output_dir("render").join("game_lifted_order.png"));
    assert_eq!(r.game_shader_failures(), &[]);
    assert!(r.drawn.game >= 3, "{:?}", r.drawn);
    // Where the two overlap, the nearer lifted one is over the still one.
    let p = img.pixel(32, 32);
    assert!(p[0] > p[2], "the lifted mesh blended over the other: {p:?}");
}

/// Made while the frames go on (`game_background`, the area view's): the
/// first frame draws the mesh with Moonglow's own shader and says a
/// pipeline is being made; the window is woken when it is; then the
/// material's programs draw it. A cache folder keeps the programs: a
/// renderer of its own reads them back instead of compiling them.
#[test]
fn the_game_s_programs_are_made_while_frames_go_on() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    assets.opaque("swaying", [255, 0, 0]);
    let mtr = "customshadervs vs_sway\ncustomshaderfs fs_tint\n\
        parameter float vOverrideColor 0.0 1.0 0.0 1.0\nparameter int iForceOverrideColor 1\n";
    assets.materials.insert("swaying".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "swaying", Vec3::new(0.0, 0.0, 1.0), 1.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let cache = mg_testkit::scratch_dir("render-shader-cache");
    let woken = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    r.game_background = true;
    r.set_shader_cache(Some(cache.clone()));
    let w = woken.clone();
    r.set_game_waker(move || {
        w.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });
    let first = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    // (Moonglow's own: the texture's red.)
    assert_eq!((r.drawn.game, r.drawn.game_pending), (0, 1), "{:?}", r.drawn);
    let p = first.pixel(32, 32);
    assert!(p[0] > 60 && p[1] < 40, "{p:?}");
    let start = std::time::Instant::now();
    while woken.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        assert!(start.elapsed().as_secs() < 60, "never made");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let then = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!((r.drawn.game, r.drawn.game_pending), (1, 0), "{:?}", r.drawn);
    assert_eq!(then.pixel(32, 32), [0, 255, 0, 255]);
    assert_eq!(r.game_shader_failures(), &[]);
    let stats = r.game_shader_stats();
    assert_eq!((stats.compiled, stats.cached, stats.pipelines), (2, 0, 1), "{stats:?}");
    // Another renderer, the same cache: read, not compiled; drawn alike.
    let mut again = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    again.game_shaders = true;
    again.set_shader_cache(Some(cache));
    let img = again.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    let stats = again.game_shader_stats();
    assert_eq!((stats.compiled, stats.cached), (0, 2), "{stats:?}");
    assert_eq!(img.data, then.data);
}

/// What `log` is told in this test binary, kept ([`logged`]).
struct Kept(std::sync::Mutex<Vec<String>>);

impl log::Log for Kept {
    fn enabled(&self, m: &log::Metadata<'_>) -> bool {
        m.level() <= log::Level::Warn
    }
    fn log(&self, r: &log::Record<'_>) {
        if self.enabled(r.metadata())
            && let Ok(mut kept) = self.0.lock()
        {
            kept.push(r.args().to_string());
        }
    }
    fn flush(&self) {}
}

static KEPT: Kept = Kept(std::sync::Mutex::new(Vec::new()));

/// The warnings logged so far in this test binary.
fn logged() -> Vec<String> {
    let _ = log::set_logger(&KEPT).map(|()| log::set_max_level(log::LevelFilter::Warn));
    KEPT.0.lock().map(|k| k.clone()).unwrap_or_default()
}

/// A pipeline of the game's programs that the backend refuses (made to
/// fail as wgpu fails it, as Direct3D 12 fails one FXC can't compile):
/// the mesh is drawn with Moonglow's own shader instead, made while the
/// frames go on (the area view's) or waited for (a picture drawn once),
/// the failure told once, by `game_shader_failures` and in the log (the
/// debug log, in the window).
#[test]
fn a_game_pipeline_the_backend_refuses_falls_back_to_moonglow_s_own() {
    mg_testkit::gpu::alone();
    let Some(gpu) = Gpu::headless() else { return };
    logged();
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    // (A program of its own: no other test's pipeline is made to fail.)
    let fs = assets.shaders["fs_tint"].clone();
    assets.shaders.insert("fs_refused".into(), fs);
    assets.opaque("refused", [255, 0, 0]);
    let mtr = "customshadervs vs_sway\ncustomshaderfs fs_refused\n\
        parameter float vOverrideColor 0.0 1.0 0.0 1.0\nparameter int iForceOverrideColor 1\n";
    assets.materials.insert("refused".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "refused", Vec3::new(0.0, 0.0, 1.0), 1.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let _unfail = Unfail;
    mg_render::guard::fail_program(Some("fs_refused"));
    // While the frames go on.
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    r.game_background = true;
    let first = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!((r.drawn.game, r.drawn.game_pending), (0, 1), "{:?}", r.drawn);
    let start = std::time::Instant::now();
    while r.game_shader_failures().is_empty() {
        assert!(start.elapsed().as_secs() < 60, "never made");
        std::thread::sleep(std::time::Duration::from_millis(5));
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    }
    let then = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!((r.drawn.game, r.drawn.game_pending), (0, 0), "{:?}", r.drawn);
    // (Moonglow's own: the texture's red, not the programs' green.)
    let p = then.pixel(32, 32);
    assert!(p[0] > 60 && p[1] < 40, "{p:?}");
    assert_eq!(then.data, first.data);
    let failures = r.game_shader_failures().to_vec();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].0, "vs_sway/fs_refused");
    assert!(failures[0].1.contains("made_to_fail"), "{failures:?}");
    let stats = r.game_shader_stats();
    assert_eq!((stats.pipelines, stats.failed), (0, 1), "{stats:?}");
    assert_eq!(r.progress(), 1, "a pipeline that can't be made is progress all the same");
    // Told once, however many frames draw it.
    let told = |log: &[String]| {
        log.iter()
            .filter(|l| l.contains("vs_sway/fs_refused") && l.contains("made_to_fail"))
            .count()
    };
    r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(told(&logged()), 1, "{:?}", logged());
    // Waited for: the same, at once.
    let mut once = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    once.game_shaders = true;
    let img = once.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!((once.drawn.game, once.drawn.game_pending), (0, 0));
    assert_eq!(img.data, first.data);
    assert_eq!(once.game_shader_failures().len(), 1);
    assert_eq!(told(&logged()), 2, "each renderer tells its own");
}

/// A material that names one program alone is drawn with the stock pair
/// (the engine takes a pair or neither); one whose program is of the other
/// stage (`customshaderVS fslit`) falls back to Moonglow's own shader and is
/// reported once, never drawn magenta.
#[test]
fn a_material_s_pair_needs_both_programs_of_their_stages() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    authored_custom_pair(&mut assets);
    let (scene, camera) = clip_space_scene(&gpu);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    // One alone: the stock pair (authored `vslit`/`fslit`), all three drawn.
    let alone = "customshadervs vs_sway\n";
    assets.materials.insert("red".into(), mg_image::mtr::Mtr::parse(alone.as_bytes()));
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!((r.drawn.game, r.drawn.timed), (3, 0), "{:?}", r.drawn);
    assert_eq!(img.pixel(32, 12), [255, 0, 0, 255]);

    // Of the wrong stage: the red quad is Moonglow's, reported once.
    let wrong = "customshadervs fslit\ncustomshaderfs fs_tint\n";
    assets.materials.insert("red".into(), mg_image::mtr::Mtr::parse(wrong.as_bytes()));
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.drawn.game, 2, "{:?}", r.drawn);
    let failures = r.game_shader_failures();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].1.contains("fragment program"), "{failures:?}");
    let p = img.pixel(32, 12);
    assert!(p[0] > 60 && p[1] < 40, "{p:?}");
}

/// A known custom shader (`vertexalpha`) is drawn by its hand port without
/// its source, unreported, and by its own programs where its source is
/// there.
#[test]
fn a_known_custom_shader_is_its_programs_where_they_are_there() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let named = "customshadervs vertexalpha_vs\ncustomshaderfs vertexalpha_fs\n";
    assets.materials.insert("red".into(), mg_image::mtr::Mtr::parse(named.as_bytes()));
    let (scene, camera) = clip_space_scene(&gpu);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 2, "the hand port draws the red quad: {:?}", r.drawn);

    authored_custom_pair(&mut assets);
    let vs = assets.shaders["vs_sway"].clone();
    let fs = assets.shaders["fs_tint"].clone();
    assets.shaders.insert("vertexalpha_vs".into(), vs);
    assets.shaders.insert("vertexalpha_fs".into(), fs);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!((r.drawn.game, r.drawn.timed), (3, 1), "{:?}", r.drawn);
}

/// A see-through mesh drawn by the game's programs is drawn in Moonglow's
/// two parts, among the other see-through meshes: its soft edge doesn't
/// hide the ground behind it (as `a_see_through_edge_does_not_hide_the_
/// ground_behind_it` holds Moonglow's own shader to), and what is solid of
/// it hides what is behind.
#[test]
fn a_see_through_mesh_is_drawn_in_two_parts_by_its_programs() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_custom_pair(&mut assets);
    authored_lit_pair(&mut assets);
    let solid = |assets: &mut TestAssets, name: &str, rgba: [u8; 4], alpha: bool| {
        let t = mg_image::Rgba { width: 4, height: 4, data: rgba.repeat(16) }.into_texture(alpha);
        assets.textures.insert(name.into(), t);
    };
    solid(&mut assets, "water", [0, 0, 255, 255], false);
    solid(&mut assets, "lava", [255, 255, 0, 255], false);
    // (An alpha channel with a texel below opaque in it: see-through, as
    // the game takes it; all opaque, it would be solid.)
    solid(&mut assets, "ground", [200, 0, 0, 250], true);
    // Its edge half see-through, its middle solid.
    let mut plant = Vec::new();
    for y in 0..4 {
        for x in 0..4 {
            let edge = x == 0 || x == 3 || y == 0 || y == 3;
            plant.extend_from_slice(&[0, 200, 0, if edge { 128 } else { 255 }]);
        }
    }
    let t = mg_image::Rgba { width: 4, height: 4, data: plant }.into_texture(true);
    assets.textures.insert("plant".into(), t);
    let pair = "customshadervs vs_sway\ncustomshaderfs fs_tint\n";
    assets.materials.insert("plant".into(), mg_image::mtr::Mtr::parse(pair.as_bytes()));
    let model = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source_uv = vec![0, 1, 2, 3];
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let at = |p: Vec3, scale: f32| Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(scale));
    let plant_at = Vec3::new(0.0, 0.0, 0.6);
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 3.0),
        target: plant_at,
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let mut shot = |under: &str, plant: bool| {
        let mut instances = vec![
            Instance::new(model(under), at(Vec3::ZERO, 20.0)),
            Instance::new(model("ground"), at(Vec3::new(0.0, -5.5, 0.5), 6.0)),
        ];
        if plant {
            // Keep the center sample inside the opaque texels even with
            // anisotropic filtering at this angle.
            instances.push(Instance::new(model("plant"), at(plant_at, 1.0)));
        }
        let scene = Scene {
            instances,
            area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
            ..Default::default()
        };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        (img, r.drawn)
    };
    let (over_water, drawn) = shot("water", true);
    let (over_lava, _) = shot("lava", true);
    let (bare, _) = shot("water", false);
    let (bare_lava, _) = shot("lava", false);
    save(&over_water, &mg_testkit::output_dir("render").join("game_see_through.png"));
    assert_eq!(r.game_shader_failures(), &[]);
    // Water, ground (see-through: two parts each), plant (two parts).
    assert_eq!(drawn.game, 2 + 2 + 1, "{drawn:?}");
    let plant_px: Vec<(u32, u32)> = (0..64)
        .flat_map(|y| (0..64).map(move |x| (x, y)))
        .filter(|&(x, y)| over_water.pixel(x, y) != bare.pixel(x, y))
        .collect();
    assert!(plant_px.len() > 20, "the plant is drawn: {}", plant_px.len());
    // What is under the ground makes no difference through the plant,
    // where the ground is behind it.
    for &(x, y) in plant_px.iter().filter(|&&(x, y)| bare.pixel(x, y) == bare_lava.pixel(x, y)) {
        // (The solid part, from 0.95 opaque, blends with what was drawn
        // before it: at most a twentieth of the water or the lava.)
        let (a, b) = (over_water.pixel(x, y), over_lava.pixel(x, y));
        let most = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
        assert!(most <= 13, "through the plant at {x},{y}: {a:?} {b:?}");
    }
    // Its solid middle is its own green; its edge the ground's red and its
    // green blended.
    let middle = over_water.pixel(32, 32);
    assert!(middle[1] >= 190 && middle[0] < 15 && middle[2] < 15, "{middle:?}");
    assert!(
        plant_px.iter().any(|&(x, y)| {
            let p = over_water.pixel(x, y);
            p[0] > 60 && p[1] > 60
        }),
        "a blended edge"
    );
}

/// A custom pair that draws its texture by the texture coordinate set an
/// MTR int names (`nUvmap`: `vTcIn`, `vTcIn1`, `vTcIn2`, `vTcIn3`, the
/// mesh's `tverts`…`tverts3`), or (`nShow` 1) the mesh's tangent.
fn authored_uv_set_pair(assets: &mut TestAssets) {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform int nUvmap;
attribute vec4 vPos;
attribute vec2 vTcIn;
attribute vec2 vTcIn1;
attribute vec2 vTcIn2;
attribute vec2 vTcIn3;
attribute vec3 vTangent;
attribute vec3 vNormal;
varying vec2 vUv;
varying vec3 vT;
varying vec3 vN;
void main ()
{
    vUv = nUvmap == 1 ? vTcIn1 : nUvmap == 2 ? vTcIn2 : nUvmap == 3 ? vTcIn3 : vTcIn;
    vT = vTangent;
    vN = vNormal;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform int nShow;
varying vec2 vUv;
varying vec3 vT;
varying vec3 vN;
void main ()
{
    vec3 c = texture2D(texUnit0, vUv).rgb;
    if (nShow >= 2)
    {
        // (As the stock include lights a normal map's nearly flat texel:
        // the tangent normalized as it comes, the basis made of it; the
        // light clamped by max() with 2, not with 3.)
        vec3 t = normalize(vT);
        vec3 n = normalize(vN);
        mat3 basis = mat3(t, cross(n, t), n);
        vec3 lit = normalize(basis * vec3(c.rg * 0.01, 1.0));
        float d = dot(lit, n);
        c *= vec3(0.25) + vec3(0.75) * (nShow == 2 ? max(d, 0.0) : d);
    }
    gl_FragColor = nShow == 1 ? vec4(abs(vT), 1.0) : nShow == 4 ? vec4(vT * 0.5 + 0.5, 1.0) : vec4(c, 1.0);
}
"#;
    assets.shaders.insert("vs_uvset".into(), vs.into());
    assets.shaders.insert("fs_uvset".into(), fs.into());
}

/// The tangents the renderer makes are sharp across a mirrored seam, as
/// the client's (`reading_tangents` in `client_render.rs`): a card whose
/// texture runs u 0 to 1 to its middle and back, drawn by a custom pair
/// (its MTR's render hint asking for tangents) painting the tangent's x,
/// is +x (bright) on the west half and −x (dark) on the east to the
/// middle's pixel. Summed across the seam, the middle's vertices had a
/// tangent of neither, and the halves ran into each other over a quarter
/// of the card.
#[test]
fn made_tangents_are_sharp_across_a_mirrored_seam() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_uv_set_pair(&mut assets);
    assets.opaque("seam", [255, 255, 255]);
    let mtr = "customshadervs vs_uvset\ncustomshaderfs fs_uvset\nparameter int nShow 4\n\
        renderhint NormalAndSpecMapped\n";
    assets.materials.insert("seam".into(), mg_image::mtr::Mtr::parse(mtr.as_bytes()));
    let mut card = quad();
    if let NodeKind::Mesh(mesh) = &mut card.nodes[1].kind {
        // (Standing, facing −y: x across, z up; its middle shared.)
        mesh.vertices = vec![
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 2.0],
            [0.0, 0.0, 2.0],
            [1.0, 0.0, 2.0],
        ];
        mesh.normals = vec![[0.0, -1.0, 0.0]; 6];
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source = (0..6).collect();
        mesh.faces = [[0, 1, 4], [0, 4, 3], [1, 2, 5], [1, 5, 4]]
            .map(|vertices| Face { vertices, material: 0 })
            .to_vec();
        mesh.textures[0] = Some("seam".into());
    }
    let card = Instance::new(Arc::new(GpuModel::new(&gpu, Arc::new(card))), Mat4::IDENTITY);
    let camera = Camera {
        eye: Vec3::new(0.0, -6.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.6,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene { instances: vec![card], background: [0.0, 0.0, 0.0], ..Default::default() };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    save(&img, &mg_testkit::output_dir("render").join("made_tangents_seam.png"));
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, 1);
    // A row across the card's middle: bright to the middle, dark after.
    let row: Vec<u8> = (0..64).map(|x| img.pixel(x, 32)[0]).collect();
    let card_px: Vec<usize> = (0..64usize).filter(|&x| img.pixel(x as u32, 32)[1] > 0).collect();
    let (first, last) = (card_px[0], *card_px.last().unwrap());
    let middle = (first + last) / 2;
    assert!(last - first > 30, "{row:?}");
    for x in first..=last {
        if x + 1 < middle {
            assert!(row[x] >= 250, "west of the seam at {x}: {row:?}");
        } else if x > middle + 1 {
            assert!(row[x] <= 5, "east of the seam at {x}: {row:?}");
        }
    }
}

/// A custom shader reads every texture coordinate set of the mesh by the
/// set an MTR int picks (a builder's walls of `tverts2` drew one flat
/// color: the third and fourth sets were zero for every mesh); a set the
/// mesh doesn't have is zeros, as the client feeds it. And a mesh with no
/// tangents of its own has them only with a render hint, as in the client
/// (`custom_shader_uvs_look` in `mg-corpus-tests`' `client_render.rs`);
/// without them, lit through a normal map as the stock include lights one,
/// the zero tangent normalized is not a number: written to the picture,
/// black (as the client draws such a mesh on Linux), and `max()` with
/// zero takes the zero, on every backend (Vulkan here, Direct3D 12 and
/// Metal on CI).
#[test]
fn a_custom_shader_reads_the_texture_coordinate_set_its_mtr_picks() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_uv_set_pair(&mut assets);
    // Four columns: red, green, blue, white.
    let colors = [[255u8, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255]];
    let mut stripes = Vec::new();
    for _ in 0..4 {
        for c in colors {
            stripes.extend([c[0], c[1], c[2], 255]);
        }
    }
    let stripes = mg_image::Rgba { width: 4, height: 4, data: stripes }.into_texture(false);
    // Set k of the mesh: column k's middle at every corner.
    let middle = |k: usize| [k as f32 * 0.25 + 0.125, 0.5];
    let square = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let model = |bitmap: &str, sets: usize, uv0: Option<Vec<[f32; 2]>>| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        for (k, set) in mesh.uvs.iter_mut().enumerate().take(sets) {
            *set = vec![middle(k); 4];
        }
        if let Some(uv0) = uv0 {
            mesh.uvs[0] = uv0;
        }
        mesh.source_uv = vec![0, 1, 2, 3];
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let standing = Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0))
        * Mat4::from_rotation_x(90f32.to_radians());
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let mut draw = |name: &str, mtr: &str, model: Arc<GpuModel>| {
        assets.textures.insert(name.into(), stripes.clone());
        let pair = format!("customshadervs vs_uvset\ncustomshaderfs fs_uvset\n{mtr}");
        assets.materials.insert(name.into(), mg_image::mtr::Mtr::parse(pair.as_bytes()));
        let scene = Scene {
            instances: vec![Instance::new(model, standing)],
            background: [0.0, 0.0, 0.0],
            ..Default::default()
        };
        let img = r.render_image(&gpu, &assets, &scene, &camera, 32, 32);
        assert_eq!(r.game_shader_failures(), &[], "{name}");
        assert_eq!(r.drawn.game, 1, "{name}");
        img
    };
    for (k, color) in colors.iter().enumerate() {
        let name = format!("uvset{k}");
        let img = draw(&name, &format!("parameter int nUvmap {k}\n"), model(&name, 4, None));
        let p = img.pixel(16, 16);
        assert_eq!([p[0], p[1], p[2]], *color, "set {k}");
    }
    // A mesh of two sets, set 2 asked for: what (0, 0) samples.
    let missing = draw("uvmissing", "parameter int nUvmap 2\n", model("uvmissing", 2, None));
    let zero =
        draw("uvzero", "parameter int nUvmap 0\n", model("uvzero", 1, Some(vec![[0.0; 2]; 4])));
    assert_eq!(missing.pixel(16, 16), zero.pixel(16, 16));
    assert_ne!(missing.pixel(16, 16), [0, 0, 255, 255], "not set 2's blue");

    // Tangents: none of the mesh's own and no render hint, zeros; with the
    // MTR's render hint, made along +u (the quad's x).
    let mut tangent = |name: &str, hint: &str| {
        let img = draw(
            name,
            &format!("parameter int nShow 1\n{hint}"),
            model(name, 1, Some(square.clone())),
        );
        img.pixel(16, 16)
    };
    assert_eq!(tangent("untangent", ""), [0, 0, 0, 255]);
    let made = tangent("tangent", "renderhint NormalAndSpecMapped\n");
    assert!(made[0] > 250 && made[1] < 5 && made[2] < 5, "{made:?}");
    let mut lit = |name: &str, show: i32, hint: &str| {
        let mtr = format!("parameter int nShow {show}\nparameter int nUvmap 0\n{hint}");
        draw(name, &mtr, model(name, 1, Some(vec![middle(3); 4]))).pixel(16, 16)
    };
    let hint = "renderhint NormalAndSpecMapped\n";
    let seen = [
        lit("litnan", 3, ""),
        lit("litclamped", 2, ""),
        lit("litwhite", 3, hint),
        lit("litclampedwhite", 2, hint),
    ];
    let expected = [[0, 0, 0, 255], [64, 64, 64, 255], [255, 255, 255, 255], [255, 255, 255, 255]];
    assert_eq!(seen, expected, "lit through a normal map without tangents, then with them");
}

// The special surfaces through the game's programs (`docs/shaders-proposal.md`,
// M5): authored stand-ins under the stock names the engine draws them with
// (read from the client: `surfaces_in_the_client` in `mg-corpus-tests`).

/// `vsvt`/`fst` standing in for the game's: the mesh in `globalColor`
/// (white, its alpha the mesh's), times magenta, so the program shows.
fn authored_unlit_pair(assets: &mut TestAssets) {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
void main ()
{
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform vec4 globalColor;
void main ()
{
    gl_FragColor = vec4(globalColor.rgb * vec3(1.0, 0.0, 1.0), 1.0);
}
"#;
    assets.shaders.insert("vsvt".into(), vs.into());
    assets.shaders.insert("fst".into(), fs.into());
}

/// The skybox is drawn with the game's `vsvt`/`fst`, at the far plane: a
/// sky five times as far as the far plane is not cut off by it, and what
/// is in front hides it.
#[test]
fn the_game_s_programs_draw_the_sky_at_the_far_plane() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_unlit_pair(&mut assets);
    authored_lit_pair(&mut assets);
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let sky = Instance::new(
        model.clone(),
        Mat4::from_translation(Vec3::new(0.0, 0.0, -500.0)) * Mat4::from_scale(Vec3::splat(2000.0)),
    );
    let scene = Scene {
        instances: vec![Instance::new(model, Mat4::IDENTITY)],
        area: AreaLight { ambient: Vec3::splat(0.2), diffuse: Vec3::ZERO, direction: Vec3::Z },
        sky: Some(sky),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -2.0, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    r.game_programs = Some(Vec::new());
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    let programs = r.game_programs.take().unwrap();
    assert!(programs.iter().any(|p| p.vs == "vsvt" && p.fs == "fst" && p.no_discard));
    // Around the quad: the sky, by `fst` (magenta).
    assert_eq!(img.pixel(0, 0), [255, 0, 255, 255]);
    // The quad, in front of it, by the authored `fslit` (black: it has no
    // texture).
    assert_eq!(img.pixel(32, 32), [0, 0, 0, 255]);
}

/// An additive mesh (TXI `blending additive`) is drawn by the game's
/// programs, added to what is behind it, as Moonglow's own shader adds it.
#[test]
fn the_game_s_programs_draw_an_additive_mesh_added() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    assets.opaque("red", [255, 0, 0]);
    assets.opaque("glow", [0, 128, 0]);
    assets.txis.insert("glow".into(), mg_image::txi::Txi::parse(b"blending additive\n"));
    let scene = Scene {
        instances: vec![
            standing_quad(&gpu, "red", Vec3::new(0.0, 0.0, 1.0), 3.0),
            standing_quad(&gpu, "glow", Vec3::new(0.0, -2.0, 1.0), 1.0),
        ],
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut pictures = Vec::new();
    for on in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = on;
        r.game_programs = Some(Vec::new());
        pictures.push(r.render_image(&gpu, &assets, &scene, &camera, 64, 64));
        if on {
            assert_eq!(r.game_shader_failures(), &[]);
            assert_eq!(r.drawn.game, 2, "both by the game's programs: {:?}", r.drawn);
        }
    }
    let on = pictures[1].pixel(32, 32);
    // (The authored `fslit` draws the texture unlit: red and green, added.)
    assert_eq!(on, [255, 128, 0, 255], "added: {on:?}");
    // (Around it, the red quad alone; and with the switch off, the same.)
    assert!(pictures[1].data.chunks(4).any(|p| p == [255, 0, 0, 255]));
    // (Moonglow's own lights it, the authored `fslit` doesn't: added too.)
    let off = pictures[0].pixel(32, 32);
    assert!(off[0] == 255 && off[1] > 100, "Moonglow's own: {off:?}");
}

/// An additive mesh is added as much as its texture's alpha (source alpha
/// and one), whole where its texture has none, with either shader: the
/// client's card of an alpha rising from 0 to 1 adds 0 to 24 of 255 and
/// its opaque card 24 (`reading_additive_blending` in `client_render.rs`;
/// Moonglow added the ramp 36 to 26). A glow of alpha a half over red,
/// beside the same glow opaque.
#[test]
fn an_additive_mesh_is_added_by_its_alpha() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    // (The authored `fslit` giving its texture's alpha, as the game's do.)
    let fs = assets.shaders["fslit"].replace("vec4(c, 1.0)", "vec4(c, texture2D(texUnit0, vUv).a)");
    assets.shaders.insert("fslit".into(), fs);
    assets.opaque("red", [255, 0, 0]);
    assets.opaque("glow", [0, 80, 0]);
    assets.solid("half_glow", [0, 80, 0, 128]);
    for glow in ["glow", "half_glow"] {
        assets.txis.insert(glow.into(), mg_image::txi::Txi::parse(b"blending additive\n"));
    }
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    for on in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = on;
        let mut green = |glow: &str| {
            let scene = Scene {
                instances: vec![
                    standing_quad(&gpu, "red", Vec3::new(0.0, 0.0, 1.0), 3.0),
                    standing_quad(&gpu, glow, Vec3::new(0.0, -2.0, 1.0), 1.0),
                ],
                area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
                background: [0.0, 0.0, 0.0],
                ..Default::default()
            };
            f32::from(r.render_image(&gpu, &assets, &scene, &camera, 64, 64).pixel(32, 32)[1])
        };
        let (whole, half) = (green("glow"), green("half_glow"));
        eprintln!("the game's programs {on}: opaque adds {whole}, alpha a half {half}");
        assert!(whole > 40.0 && whole < 250.0, "{whole}");
        if on {
            assert!((half / whole - 0.5).abs() < 0.06, "{half} of {whole}");
        } else {
            // (Moonglow's own keeps a see-through surface's specular light
            // whole, as its blending would: its texture's color by half.)
            assert!(half / whole > 0.4 && half / whole < 0.8, "{half} of {whole}");
        }
    }
}

/// An additive mesh lying on another (a glow on a body) adds to all of it
/// when the body is drawn by the game's programs and the glow by Moonglow's
/// shader (it ripples: `proceduretype arturo`), seen from afar. Their
/// depths, reckoned apart, differed by the last bits and the glow showed
/// in patches that changed from frame to frame (the Domains of Dread's
/// `dd_ce3_zombieash`, two skins of the same vertices; the client draws
/// both with one program).
#[test]
fn a_glow_on_a_mesh_drawn_by_the_other_shader_covers_it() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    assets.opaque("body", [96, 0, 0]);
    assets.opaque("glow", [0, 0, 96]);
    let txi = b"blending additive\nproceduretype arturo\ndistort 1\narturowidth 32\n\
                distortionamplitude 6\nspeed 20\n";
    assets.txis.insert("glow".into(), mg_image::txi::Txi::parse(txi));
    // A quad seen aslant from 60 m, as an area's view is.
    let at = Vec3::new(0.0, 0.0, 1.0);
    let quad_at = |texture: &str| {
        let mut q = standing_quad(&gpu, texture, at, 3.0);
        q.transform = Mat4::from_rotation_z(0.9) * q.transform;
        q
    };
    let camera = Camera {
        eye: at + Vec3::new(-20.0, -55.0, 15.0),
        target: at,
        fov_y: 0.06,
        near: 0.6,
        far: 640.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let mut shot = |glow: bool| {
        let mut instances = vec![quad_at("body")];
        if glow {
            instances.push(quad_at("glow"));
        }
        let scene = Scene {
            instances,
            area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
            background: [0.0, 0.0, 0.0],
            ..Default::default()
        };
        (r.render_image(&gpu, &assets, &scene, &camera, 128, 128), r.drawn.game)
    };
    let (body, _) = shot(false);
    let (both, game) = shot(true);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(game, 1, "the body by the game's programs, the glow by Moonglow's shader");
    let mut covered = 0;
    let mut missed = Vec::new();
    for (k, (a, b)) in body.data.chunks(4).zip(both.data.chunks(4)).enumerate() {
        if a[0] == 96 {
            covered += 1;
            if b[2] < 40 {
                missed.push((k % 128, k / 128));
            }
        }
    }
    assert!(covered > 2000, "the body is drawn: {covered} pixels");
    assert!(
        missed.is_empty(),
        "the glow misses {} of {covered}: {:?}…",
        missed.len(),
        &missed[..missed.len().min(8)]
    );
}

/// A texture the GPU won't take (of no pixels) is drawn as one that is
/// missing, and said once, read in the frame or apart: wgpu's error ended
/// the program (a test's device keeps wgpu's panic, so one that came
/// through would end this test). One wider than the device holds is drawn
/// from a smaller level, not refused (BR95).
#[test]
fn a_texture_the_gpu_refuses_is_left_out_and_said() {
    // (Alone: what the GPU refused is the process's list, which the next
    // test takes from too.)
    mg_testkit::gpu::alone();
    let Some(gpu) = Gpu::headless() else { return };
    let wide = gpu.device.limits().max_texture_dimension_2d + 1;
    let assets = || {
        let mut assets = TestAssets::default();
        let data = [255, 0, 0, 255].repeat(wide as usize);
        let t = mg_image::Rgba { width: wide, height: 1, data }.into_texture(false);
        assets.textures.insert("c_too_wide".into(), t);
        let empty = mg_image::Rgba { width: 0, height: 0, data: Vec::new() }.into_texture(false);
        assets.textures.insert("c_no_pixels".into(), empty);
        assets.opaque("missing_not", [0, 0, 255]);
        assets
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![
            standing_quad(&gpu, "c_too_wide", Vec3::new(-2.0, 0.0, 1.0), 0.8),
            standing_quad(&gpu, "c_no_pixels", Vec3::new(0.0, 0.0, 1.0), 0.8),
            standing_quad(&gpu, "missing_not", Vec3::new(2.0, 0.0, 1.0), 0.8),
        ],
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let refused = |said: &[String]| {
        ["c_too_wide", "c_no_pixels"]
            .map(|t| said.iter().filter(|e| e.starts_with(&format!("the texture {t}: "))).count())
    };
    // In the frame.
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let image = r.render_image(&gpu, &assets(), &scene, &camera, 96, 64);
    save(&image, &mg_testkit::output_dir("render").join("texture_refused.png"));
    let said = mg_render::guard::take_gpu_errors();
    assert_eq!(refused(&said), [0, 1], "{said:?}");
    assert!(said.iter().any(|e| e.contains("0 by 0 pixels")), "{said:?}");
    // (The wide one smaller, red; no pixels: untextured, white; the
    // texture it takes, blue.)
    let at = |x: f32| image.pixel((48.0 + x * 48.0 / 6.0) as u32, 32);
    assert!(at(-2.0)[0] > 200 && at(-2.0)[2] < 100, "smaller: {:?}", at(-2.0));
    assert!(at(0.0)[..3].iter().all(|c| *c > 200), "untextured: {:?}", at(0.0));
    assert!(at(2.0)[2] > 200 && at(2.0)[0] < 100, "its texture: {:?}", at(2.0));
    // Apart: the same, said again by a renderer of its own.
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let apart: Arc<dyn mg_render::Assets + Send + Sync> = Arc::new(assets());
    r.read_textures_apart(&gpu, Some(apart));
    r.textures_apart = true;
    let started = std::time::Instant::now();
    let mut read = r.render_image(&gpu, &NoAssets, &scene, &camera, 96, 64);
    while r.drawn.textures_pending > 0 {
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "never read");
        std::thread::sleep(std::time::Duration::from_millis(2));
        read = r.render_image(&gpu, &NoAssets, &scene, &camera, 96, 64);
    }
    assert_eq!(read.data, image.data, "as read in the frame");
    assert_eq!(refused(&mg_render::guard::take_gpu_errors()), [0, 0], "said once");
}

/// On a device whose errors are noted (the application's), what the GPU
/// refuses outside the renderer's own checks is said, and the program goes
/// on: wgpu's default ends it.
#[test]
fn the_application_s_device_notes_what_the_gpu_refuses() {
    mg_testkit::gpu::alone();
    let Some(gpu) = Gpu::headless() else { return };
    mg_render::guard::note_gpu_errors(&gpu.device);
    let _refused = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("c_refused_texture"),
        size: wgpu::Extent3d { width: 0, height: 4, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let said = mg_render::guard::take_gpu_errors();
    let ours: Vec<&String> = said.iter().filter(|e| e.contains("c_refused_texture")).collect();
    assert_eq!(ours.len(), 1, "{said:?}");
    assert!(ours[0].starts_with("drawing: ") && !ours[0].contains('\n'), "{ours:?}");
}

/// `vsgrass`/`fsgrass` standing in for the game's: cyan.
fn authored_grass_pair(assets: &mut TestAssets) {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
void main ()
{
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = "#define SHADER_TYPE 2\nvoid main () { gl_FragColor = vec4(0.0, 1.0, 1.0, 1.0); }\n";
    assets.shaders.insert("vsgrass".into(), vs.into());
    assets.shaders.insert("fsgrass".into(), fs.into());
}

/// An area's grass (an instance marked so) is drawn with the game's
/// `vsgrass`/`fsgrass`; the same mesh not grass, with `vslit`/`fslit`.
#[test]
fn the_game_s_programs_draw_the_grass() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    authored_grass_pair(&mut assets);
    assets.opaque("red", [255, 0, 0]);
    let grass =
        Instance { grass: true, ..standing_quad(&gpu, "red", Vec3::new(-1.0, 0.0, 1.0), 1.5) };
    let plain = standing_quad(&gpu, "red", Vec3::new(1.0, 0.0, 1.0), 1.5);
    let scene =
        Scene { instances: vec![grass, plain], background: [0.0, 0.0, 0.0], ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, -8.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    r.game_programs = Some(Vec::new());
    let img = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
    assert_eq!(r.game_shader_failures(), &[]);
    let programs = r.game_programs.take().unwrap();
    assert_eq!(programs.iter().filter(|p| p.vs == "vsgrass" && p.fs == "fsgrass").count(), 1);
    assert_eq!(img.pixel(20, 32), [0, 255, 255, 255], "the grass");
    assert_eq!(img.pixel(44, 32), [255, 0, 0, 255], "the rest");
}

/// `vsparticle`/`fsparticle` standing in for the game's: the particle's
/// color (`vColor`) times its texture, its `blendMode` choosing the channel
/// it is drawn in (red normal, green additive, blue punch-through).
fn authored_particle_pair(assets: &mut TestAssets) {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
attribute vec2 vTcIn;
attribute vec4 vColor;
varying vec2 vUv;
varying vec4 vTint;
void main ()
{
    vUv = vTcIn;
    vTint = vColor;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform int blendMode;
varying vec2 vUv;
varying vec4 vTint;
void main ()
{
    vec4 c = vTint * texture2D(texUnit0, vUv);
    vec3 channel = blendMode == 1 ? vec3(0.0, 1.0, 0.0)
        : (blendMode == 2 ? vec3(0.0, 0.0, 1.0) : vec3(1.0, 0.0, 0.0));
    gl_FragColor = vec4(c.rgb * channel, c.a);
}
"#;
    assets.shaders.insert("vsparticle".into(), vs.into());
    assets.shaders.insert("fsparticle".into(), fs.into());
}

/// Particles are drawn by the game's `vsparticle`/`fsparticle`, each
/// emitter's in its blend (its `blendMode`); with the switch off, by
/// Moonglow's own (white).
#[test]
fn the_game_s_programs_draw_particles_in_their_blends() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_particle_pair(&mut assets);
    assets.solid("white", [255, 255, 255, 255]);
    let emitter = |name: &str, x: f32, blend: &str| {
        format!(
            "node emitter {name}\n  parent fx\n  position {x} 0 1\n  update Fountain\n  \
             render Normal\n  blend {blend}\n  texture white\n  loop 1\n  xgrid 1\n  ygrid 1\n  \
             spawntype 0\n  birthrate 1\n  lifeExp 100\n  velocity 0\n  randvel 0\n  spread 0\n  \
             mass 0\n  particleRot 0\n  sizeStart 0.8\n  sizeEnd 0.8\n  xsize 0\n  ysize 0\n  \
             alphaStart 1\n  alphaEnd 1\n  colorStart 1 1 1\n  colorEnd 1 1 1\nendnode\n"
        )
    };
    let text = format!(
        "newmodel fx\nsetsupermodel fx NULL\nbeginmodelgeom fx\nnode dummy fx\n  parent NULL\n\
         endnode\n{}{}{}endmodelgeom fx\ndonemodel fx\n",
        emitter("normal", -1.2, "Normal"),
        emitter("lighten", 0.0, "Lighten"),
        emitter("punch", 1.2, "Punch-Through"),
    );
    let model = Arc::new(Model::read(text.as_bytes()).unwrap());
    let gm = Arc::new(GpuModel::new(&gpu, model.clone()));
    let camera = Camera {
        eye: Vec3::new(0.0, -4.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut p = mg_render::particles::Particles::new(&model);
    let mut particles = Vec::new();
    for _ in 0..200 {
        p.update(&model, None, 0.0, 0.02, &gm.rest, Mat4::IDENTITY);
        particles = p.batches(&model, None, 0.0, &gm.rest, Mat4::IDENTITY, camera.view());
        if particles.iter().filter(|b| !b.vertices.is_empty()).count() == 3 {
            break;
        }
    }
    let scene = Scene {
        instances: vec![Instance::new(gm, Mat4::IDENTITY)],
        background: [0.0, 0.0, 0.0],
        particles,
        ..Default::default()
    };
    let (w, h) = (192, 64);
    // (Where each emitter's particle is on the picture.)
    let at = |x: f32| {
        let c = camera.projection(w as f32 / h as f32)
            * camera.view()
            * Vec3::new(x, 0.0, 1.0).extend(1.0);
        (((c.x / c.w) * 0.5 + 0.5) * w as f32) as u32
    };
    for on in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = on;
        r.game_programs = Some(Vec::new());
        let img = r.render_image(&gpu, &assets, &scene, &camera, w, h);
        let seen: Vec<[u8; 4]> = [-1.2, 0.0, 1.2].iter().map(|&x| img.pixel(at(x), 32)).collect();
        if !on {
            assert!(seen.iter().all(|p| p[..3] == [255, 255, 255]), "Moonglow's own: {seen:?}");
            continue;
        }
        assert_eq!(r.game_shader_failures(), &[]);
        let programs = r.game_programs.take().unwrap();
        let nd: Vec<(String, bool)> = programs
            .iter()
            .filter(|p| p.fs == "fsparticle")
            .map(|p| (p.node.clone(), p.no_discard))
            .collect();
        assert_eq!(nd.len(), 3, "{programs:?}");
        assert!(
            nd.contains(&("PunchThrough".into(), false)) && nd.contains(&("Normal".into(), true))
        );
        assert_eq!(seen[0][..3], [255, 0, 0], "normal: {seen:?}");
        assert_eq!(seen[1][..3], [0, 255, 0], "additive: {seen:?}");
        assert_eq!(seen[2][..3], [0, 0, 255], "punch-through: {seen:?}");
    }
}

/// The camera looks between two rows of white particles. Left to right,
/// a pair each of World Z and Local Z (flat) and Aligned to World Z
/// (upright). Swap the flags in each pair, leaving the camera and the
/// particles in place. Only the two-sided flat ones show from below.
#[test]
fn twosidedtex_shows_the_backs_of_flat_particles() {
    let Some(gpu) = gpu() else { return };
    let mut own = TestAssets::default();
    own.solid("white", [255; 4]);
    let game = mg_testkit::nwn_root().map(|root| {
        mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap()
    });
    let assets: Box<dyn mg_render::Assets> = if let Some(game) = &game {
        Box::new(WithGameShaders { own, game })
    } else {
        assert!(!mg_testkit::corpus_required(), "no game install found");
        authored_particle_pair(&mut own);
        Box::new(own)
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -6.0, 2.75),
        target: Vec3::new(0.0, 0.0, 2.75),
        fov_y: 0.9,
        near: 0.1,
        far: 20.0,
    };
    let (w, h) = (640, 320);
    let vp = camera.projection(w as f32 / h as f32) * camera.view();
    let dir = mg_testkit::scratch_dir("render-z-sides");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut mismatches = Vec::new();
    for reversed in [false, true] {
        let mut text = String::from(
            "newmodel fx\nsetsupermodel fx NULL\nbeginmodelgeom fx\nnode dummy fx\n  parent NULL\nendnode\n",
        );
        let mut samples = Vec::new();
        let modes = ["Billboard_to_World_Z", "Billboard_to_Local_Z", "Aligned_to_World_Z"];
        for z in [1.0, 4.5] {
            for (i, x) in [-4.5, -2.7, -0.9, 0.9, 2.7, 4.5].into_iter().enumerate() {
                let mode = modes[i / 2];
                let two = (i % 2 == 1) ^ reversed;
                let flag = u8::from(two);
                text += &format!(
                    "node emitter p{}\n  parent fx\n  position {x} 0 {z}\n  update Single\n  \
                     render {mode}\n  blend Normal\n  texture white\n  loop 1\n  twosidedtex {flag}\n  \
                     sizeStart 1.1\n  sizeEnd 1.1\nendnode\n",
                    samples.len(),
                );
                let c = vp.project_point3(Vec3::new(x, 0.0, z));
                let px = ((c.x + 1.0) * 0.5 * w as f32) as u32;
                let py = ((1.0 - c.y) * 0.5 * h as f32) as u32;
                let visible = z < camera.eye.z || two || mode == "Aligned_to_World_Z";
                samples.push((px, py, visible, format!("{mode} at {x}, {z} flag {flag}")));
            }
        }
        text += "endmodelgeom fx\ndonemodel fx\n";
        let model = Model::read(text.as_bytes()).unwrap();
        let pose = mg_render::rest_pose(&model);
        let mut p = mg_render::particles::Particles::new(&model);
        p.update(&model, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        let scene = Scene {
            particles: p.batches(&model, None, 0.0, &pose, Mat4::IDENTITY, camera.view()),
            background: [0.0; 3],
            ..Default::default()
        };
        for shaders in [false, true] {
            r.game_shaders = shaders;
            r.game_programs = Some(Vec::new());
            let img = r.render_image(&gpu, assets.as_ref(), &scene, &camera, w, h);
            save(&img, &dir.join(format!("shaders_{shaders}_reversed_{reversed}.png")));
            assert_eq!(r.game_shader_failures(), &[]);
            let programs = r.game_programs.take().unwrap();
            assert_eq!(programs.iter().any(|p| p.fs == "fsparticle"), shaders);
            for &(x, y, visible, ref label) in &samples {
                let pixel = img.pixel(x, y);
                if pixel[0].abs_diff(if visible { 255 } else { 0 }) > 4 {
                    mismatches.push(format!("{label}, shaders {shaders}, saw {pixel:?}"));
                }
            }
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

/// The zeros a program reads for the inputs a mesh lacks are bound once a
/// pass, not at every pipeline, and again after a skinned mesh's bones and
/// weights took their slot: three see-through quads over one another, the
/// middle one skinned (its skin at the slot the others' zeros are at), the
/// nearest drawn last, look as they do with the middle one not skinned.
/// (Read from the skin, the nearest quad's second zero input would be the
/// skin's weights, red.)
#[test]
fn the_zeros_are_bound_again_after_a_skin_took_their_slot() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
attribute vec2 vTcIn;
// (Inputs Moonglow has none of: the zeros, 16 bytes apart.)
attribute vec4 vColor;
attribute vec4 vStaticLightDir;
varying vec2 vUv;
varying vec3 vZero;
void main ()
{
    vUv = vTcIn;
    vZero = vColor.rgb + vStaticLightDir.rgb;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform vec4 materialFrontDiffuse;
varying vec2 vUv;
varying vec3 vZero;
void main ()
{
    vec4 t = texture2D(texUnit0, vUv);
    gl_FragColor = vec4(t.rgb * materialFrontDiffuse.rgb + vZero, t.a);
}
"#;
    assets.shaders.insert("vslit".into(), vs.into());
    assets.shaders.insert("fslit".into(), fs.into());
    let data = [255, 255, 255, 128].repeat(16);
    assets
        .textures
        .insert("veil".into(), mg_image::Rgba { width: 4, height: 4, data }.into_texture(true));
    let veiled = |mut model: Model, rgb: [f32; 3]| {
        for node in &mut model.nodes {
            if let NodeKind::Mesh(m) = &mut node.kind {
                m.textures[0] = Some("veil".into());
                m.diffuse = rgb;
            }
        }
        Arc::new(GpuModel::new(&gpu, Arc::new(model)))
    };
    let blue = veiled(quad(), [0.0, 0.0, 1.0]);
    let at = |z: f32| Mat4::from_translation(Vec3::new(0.0, 0.0, z));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut seen = Vec::new();
    for middle in [veiled(skinned_quad(0.0), [0.0, 1.0, 0.0]), veiled(quad(), [0.0, 1.0, 0.0])] {
        let scene = Scene {
            instances: vec![
                Instance::new(blue.clone(), at(0.0)),
                Instance::new(middle, at(0.5)),
                Instance::new(blue.clone(), at(1.0)),
            ],
            background: [0.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        let image = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, 6, "{:?}", r.drawn);
        seen.push(image.pixel(32, 32));
    }
    assert_eq!(seen[0], seen[1], "the middle quad skinned or not");
    let [red, green, blue, _] = seen[0];
    assert!(red < 10 && green > 20 && blue > 100, "blue over green over blue: {seen:?}");
}

/// The game's programs of [`two_bone_programs`]: a vertex program whose
/// `m_bones` holds 64 bones (4 KiB, as the game's `MAX_NUM_BONES`), each
/// vertex carried by its first bone, and a fragment program of the
/// material's diffuse.
fn two_bone_programs() -> TestAssets {
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform mat4 m_bones[64];
uniform int skinmesh;
attribute vec4 vPos;
attribute vec4 vIndex;
attribute vec4 vWeight;
void main ()
{
    vec4 p = vPos;
    if (skinmesh != 0) p = m_bones[int(vIndex.x)] * vPos * vWeight.x;
    gl_Position = m_proj * (m_mv * p);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform vec4 materialFrontDiffuse;
void main ()
{
    gl_FragColor = vec4(materialFrontDiffuse.rgb, 1.0);
}
"#;
    let mut assets = TestAssets::default();
    assets.shaders.insert("vslit".into(), vs.into());
    assets.shaders.insert("fslit".into(), fs.into());
    assets
}

/// A 2×2 quad skinned to the second of its two bones (nodes 1 and 2; the
/// skin node 3), of the color `rgb`: posed, it lies where that bone is.
fn two_bone_quad(rgb: [f32; 3]) -> Model {
    let mut model = quad();
    let mut skin = model.nodes.remove(1);
    let bones = [Node::new("bone_a", NodeKind::Dummy), Node::new("bone_b", NodeKind::Dummy)];
    for mut bone in bones {
        bone.parent = Some(0);
        model.nodes.push(bone);
    }
    if let NodeKind::Mesh(m) = &mut skin.kind {
        m.diffuse = rgb;
        m.extra = mg_mdl::MeshExtra::Skin(mg_mdl::Skin {
            bones: vec![1, 2],
            weights: vec![[(1, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; 4],
            inverse_bind: Vec::new(),
            named: None,
        });
    }
    model.nodes.push(skin);
    model.nodes[0].children = vec![1, 2, 3];
    model
}

/// A pose of [`two_bone_quad`]: its second bone at `at`, its first far off
/// (where a draw that read the first would put the quad).
fn two_bone_pose(at: Vec3) -> Vec<Mat4> {
    let far = Mat4::from_translation(Vec3::new(0.0, 0.0, -1000.0));
    vec![Mat4::IDENTITY, far, Mat4::from_translation(at), Mat4::IDENTITY]
}

/// A skinned draw by the game's programs writes its mesh's bones alone,
/// not the 4 KiB its program's `m_bones` holds (the grass field wrote
/// about 7 MB of zeros a frame), and draws where its bones put it: a grid
/// of two-bone quads, each posed to a cell of its own, red and green in
/// turn, each where its second bone is (a slice read from the wrong place
/// or cut short puts it elsewhere, or nowhere). As many quads as end their
/// slices where the bones buffer as first made ends (64 KiB): the last
/// slice's binding, as long as the program's block, reaches past what is
/// written, and the buffer is made to reach as far (without, wgpu refuses
/// the last draw's offset).
#[test]
fn a_skinned_draw_by_the_game_s_programs_writes_its_mesh_s_bones_alone() {
    let Some(gpu) = gpu() else { return };
    let assets = two_bone_programs();
    let red = Arc::new(GpuModel::new(&gpu, Arc::new(two_bone_quad([1.0, 0.0, 0.0]))));
    let green = Arc::new(GpuModel::new(&gpu, Arc::new(two_bone_quad([0.0, 1.0, 0.0]))));
    // (A slice: two bones, at the device's alignment; the zeros, 4 KiB, first.)
    let align = gpu.device.limits().min_uniform_buffer_offset_alignment.max(16) as usize;
    let slice = 128usize.div_ceil(align) * align;
    let count = ((1 << 16) - 4096) / slice;
    let columns = 32;
    let cell = |i: usize| {
        Vec3::new((i % columns) as f32 * 4.0 - 62.0, (i / columns) as f32 * 4.0 - 62.0, 0.0)
    };
    let instances = (0..count)
        .map(|i| {
            let model = if i % 2 == 0 { red.clone() } else { green.clone() };
            let pose = Some(Arc::new(two_bone_pose(cell(i))));
            Instance { pose, ..Instance::new(model, Mat4::IDENTITY) }
        })
        .collect();
    let scene = Scene { instances, background: [0.0, 0.0, 0.0], ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 160.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 1.0,
        far: 1000.0,
    };
    let size = 256;
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    // (The second frame: the zeros' room is made once the programs are.)
    r.render_image(&gpu, &assets, &scene, &camera, size, size);
    let image = r.render_image(&gpu, &assets, &scene, &camera, size, size);
    assert_eq!(r.game_shader_failures(), &[]);
    assert_eq!(r.drawn.game, count, "{:?}", r.drawn);
    assert_eq!(r.drawn.game_bone_slices, count);
    assert_eq!(r.drawn.game_bone_bytes, 4096 + (count - 1) * slice + 128, "two bones a draw");
    let to_screen = camera.projection(1.0) * camera.view();
    let pixel = |at: Vec3| {
        let ndc = to_screen.project_point3(at);
        let (x, y) = ((ndc.x + 1.0) / 2.0 * size as f32, (1.0 - ndc.y) / 2.0 * size as f32);
        image.pixel(x as u32, y as u32)
    };
    for i in 0..count {
        let want = if i % 2 == 0 { [255, 0, 0, 255] } else { [0, 255, 0, 255] };
        assert_eq!(pixel(cell(i)), want, "quad {i} where its bone is");
        let between = cell(i) + Vec3::new(2.0, 2.0, 0.0);
        assert_eq!(pixel(between)[..3], [0, 0, 0], "nothing between quads ({i})");
    }
}

/// Draws by the game's programs of one pose (one `Arc`) and one mesh share
/// one slice of bones, as a grass tile's tufts turned alike, or a crowd
/// posed alike, do; they draw as they do with poses of their own: six
/// quads in a row posed by one pose, then by six equal poses.
#[test]
fn draws_of_one_pose_and_mesh_share_their_bones() {
    let Some(gpu) = gpu() else { return };
    let assets = two_bone_programs();
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(two_bone_quad([0.0, 0.0, 1.0]))));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 16.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let pose = Arc::new(two_bone_pose(Vec3::new(0.5, 0.0, 0.0)));
    let align = gpu.device.limits().min_uniform_buffer_offset_alignment.max(16) as usize;
    let slice = 128usize.div_ceil(align) * align;
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;
    let mut shot = |shared: bool| {
        let instances = (0..6)
            .map(|i| {
                let pose = if shared { pose.clone() } else { Arc::new(pose.to_vec()) };
                let at = Mat4::from_translation(Vec3::new(i as f32 * 2.5 - 6.25, 0.0, 0.0));
                Instance { pose: Some(pose), ..Instance::new(model.clone(), at) }
            })
            .collect();
        let scene = Scene { instances, background: [0.0, 0.0, 0.0], ..Default::default() };
        // (The second frame: the zeros' room is made once the programs are.)
        r.render_image(&gpu, &assets, &scene, &camera, 96, 32);
        let image = r.render_image(&gpu, &assets, &scene, &camera, 96, 32);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, 6);
        (image, r.drawn.game_bone_slices, r.drawn.game_bone_bytes)
    };
    let (one, slices, bytes) = shot(true);
    assert_eq!((slices, bytes), (1, 4096 + 128), "one slice of the pose's bones");
    let (own, slices, bytes) = shot(false);
    assert_eq!((slices, bytes), (6, 4096 + 5 * slice + 128), "a slice each");
    assert!(one.data == own.data, "the same picture");
    let blue = (0..96).filter(|&x| one.pixel(x, 16)[2] > 200).count();
    assert!(blue > 24, "the quads drawn: {blue} pixels of them");
}

/// See-through meshes the game's programs draw are instances of one draw
/// where they don't meet on the screen, as Moonglow's own are (M5: a field
/// of fires and grass was a draw for each part of each mesh), each with its
/// own values: three see-through quads in a row, red, green and blue by
/// their material colors, in two draws (each part one).
#[test]
fn see_through_meshes_by_the_game_s_programs_are_instances_of_one_draw() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    // (`fslit` standing in: the texture times the material's diffuse.)
    authored_lit_pair(&mut assets);
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform vec4 materialFrontDiffuse;
varying vec2 vUv;
varying vec3 vBlack;
varying vec3 vWhite;
void main ()
{
    vec4 t = texture2D(texUnit0, vUv);
    gl_FragColor = vec4(t.rgb * materialFrontDiffuse.rgb * vWhite + vBlack, t.a);
}
"#;
    assets.shaders.insert("fslit".into(), fs.into());
    // (Opaque in the middle, half see-through around it.)
    let data: Vec<u8> = (0..16 * 16)
        .flat_map(|i| {
            let (x, y) = (i % 16, i / 16);
            let a = if (4..12).contains(&x) && (4..12).contains(&y) { 255 } else { 128 };
            [255, 255, 255, a]
        })
        .collect();
    let veil = mg_image::Rgba { width: 16, height: 16, data }.into_texture(true);
    assets.textures.insert("veil".into(), veil);
    let colored = |rgb: [f32; 3]| {
        let mut model = quad();
        if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
            m.textures[0] = Some("veil".into());
            m.diffuse = rgb;
        }
        Arc::new(GpuModel::new(&gpu, Arc::new(model)))
    };
    // (One model, three places; its color by the instance's model.)
    let red = colored([1.0, 0.0, 0.0]);
    let instances: Vec<Instance> = [-2.2, 0.0, 2.2]
        .into_iter()
        .map(|x| Instance::new(red.clone(), Mat4::from_translation(Vec3::new(x - 0.5, -0.5, 0.0))))
        .collect();
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 8.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene { instances, background: [0.0, 0.0, 0.0], ..Default::default() };
    let mut seen = Vec::new();
    for instancing in [true, false] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        r.instancing = instancing;
        let image = r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game, 6, "{:?}", r.drawn);
        seen.push((r.drawn.batches, [11, 32, 53].map(|x| image.pixel(x, 32))));
    }
    let ((batched, a), (each, b)) = (seen[0], seen[1]);
    assert_eq!((batched, each), (2, 6), "a draw for each part, or a draw for each mesh's");
    assert_eq!(a, b, "the same picture either way");
    assert!(a.iter().all(|p| p[0] > 100 && p[1] < 30), "each quad red where it is: {a:?}");
}

/// The framebuffer's copies as the game's programs read them
/// (`docs/framebuffer-proposal.md`): shiny water drawn by an authored
/// `vswater`/`fswater` that shows what lies behind it, read from
/// `texFBColor` at its own `gl_FragCoord` and, in a second program, at its
/// projected position, finds the picture drawn without the water at both:
/// `gl_FragCoord.y` and the copy's rows count from the bottom together,
/// as in OpenGL, whichever way a program finds its pixel. A third reads
/// `texFBDepth` as `fswater`'s `GetDepth` does: the distance behind the
/// water in metres. With 4x MSAA and without; without the targets'
/// copies (`Renderer::render`), the water is Moonglow's own.
#[test]
fn the_framebuffer_s_copies_are_read_as_opengl_reads_them() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    assets.opaque("pool", [0, 0, 255]);
    assets.txis.insert("pool".into(), txi("bumpmaptexture shinywater\n"));
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
varying vec4 vView;
void main ()
{
    vView = m_mv * vPos;
    gl_Position = m_proj * vView;
}
"#;
    let fs = |read: &str| {
        format!(
            r#"
#define SHADER_TYPE 2
uniform mat4 m_proj;
uniform vec3 pixelParams;
uniform vec3 clipParams;
uniform sampler2D texFBColor;
uniform sampler2D texFBDepth;
varying vec4 vView;
void main ()
{{
    vec2 own = gl_FragCoord.xy * pixelParams.xy;
    vec4 clip = m_proj * vView;
    vec2 projected = 0.5 * clip.xy / clip.w + 0.5;
    {read}
}}
"#
        )
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // Behind, red above the middle and green below it, 10 m away; the
    // water in front, across the middle.
    let wall = [
        standing_quad(&gpu, "red", Vec3::new(0.0, 0.0, 3.0), 2.0),
        standing_quad(&gpu, "green", Vec3::new(0.0, 0.0, -1.0), 2.0),
    ];
    let water = standing_quad(&gpu, "pool", Vec3::new(0.0, -5.0, 1.0), 0.6);
    let scene = |with_water: bool| Scene {
        instances: wall.iter().cloned().chain(with_water.then(|| water.clone())).collect(),
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let dir = mg_testkit::scratch_dir("render-framebuffer");
    for samples in sample_counts(&gpu) {
        let mut plain = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        plain.game_shaders = true;
        let behind = plain.render_image(&gpu, &assets, &scene(false), &camera, 64, 64);
        // (The water's pixels: where Moonglow's own draws it.)
        plain.game_water = false;
        let owned = plain.render_image(&gpu, &assets, &scene(true), &camera, 64, 64);
        save(&owned, &dir.join(format!("water_moonglow_{samples}x.png")));
        let pool: Vec<(u32, u32)> = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| owned.pixel(x, y) != behind.pixel(x, y))
            .collect();
        assert!(pool.len() > 200, "{} pixels of water", pool.len());
        let top = pool.iter().filter(|&&(x, y)| behind.pixel(x, y)[0] > 200).count();
        assert!(top > 50 && pool.len() - top > 50, "the water crosses the middle: {top}");
        let bgra = wgpu::TextureFormat::Bgra8Unorm;
        let mut r_rgba = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        r_rgba.game_shaders = true;
        r_rgba.game_water = true;
        let mut r_bgra = Renderer::new(&gpu, bgra, samples);
        r_bgra.game_shaders = true;
        r_bgra.game_water = true;
        let targets_bgra = Targets::new(&gpu, bgra, samples, 64, 64);
        for (name, read) in [
            ("own", "gl_FragColor = vec4(texture2D(texFBColor, own).rgb, 1.0);"),
            ("projected", "gl_FragColor = vec4(texture2D(texFBColor, projected).rgb, 1.0);"),
            (
                "depth",
                "float d = clipParams.x / (1.0 - texture2D(texFBDepth, own).x * clipParams.z);\n    \
                 gl_FragColor = vec4(d / 20.0, 0.0, 0.0, 1.0);",
            ),
        ] {
            assets.shaders.insert("vswater".into(), vs.into());
            assets.shaders.insert("fswater".into(), fs(read));
            r_rgba.clear_textures();
            let img = r_rgba.render_image(&gpu, &assets, &scene(true), &camera, 64, 64);
            save(&img, &dir.join(format!("water_{name}_{samples}x.png")));
            assert_eq!(r_rgba.game_shader_failures(), &[], "{name}");
            assert_eq!(r_rgba.drawn.game, 3, "{name}: {:?}", r_rgba.drawn);
            let far = |&&(x, y): &&(u32, u32)| {
                let (a, b) = (img.pixel(x, y), behind.pixel(x, y));
                if name == "depth" {
                    // 10 m: 0.5 of 255.
                    a[0].abs_diff(128) > 3
                } else {
                    (0..3).any(|i| a[i].abs_diff(b[i]) > 8)
                }
            };
            let wrong = covered_whole(&pool).iter().filter(far).count();
            assert!(wrong <= 4, "{name}, {samples}x: {wrong} of {} water pixels", pool.len());
            // The same into BGRA targets (a window's,
            // `present::targets_format`), their copies BGRA too.
            r_bgra.clear_textures();
            r_bgra.render_targets(&gpu, &assets, &scene(true), &camera, &targets_bgra);
            assert_eq!(r_bgra.drawn.game, 3, "{name}, BGRA: {:?}", r_bgra.drawn);
            let mut data = gpu.read_rgba(&targets_bgra.color).data;
            data.as_chunks_mut::<4>().0.iter_mut().for_each(|t| t.swap(0, 2));
            let apart = (data.as_chunks::<4>().0.iter().zip(img.data.as_chunks::<4>().0))
                .filter(|(a, b)| (0..4).any(|i| a[i].abs_diff(b[i]) > 1))
                .count();
            assert_eq!(apart, 0, "{name}, {samples}x: BGRA's pixels apart from RGBA's");
        }
        // Without the targets' copies: Moonglow's own water.
        let targets =
            mg_render::Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples, 64, 64);
        r_rgba.render(
            &gpu,
            &assets,
            &scene(true),
            &camera,
            targets.render_view(),
            targets.resolve_view(),
            &targets.depth,
            (64, 64),
        );
        assert_eq!(r_rgba.drawn.game, 2, "{:?}", r_rgba.drawn);
    }
}

/// The water's copy holds the see-through meshes behind it, as the
/// client's does (`reading_copy_order` in `mg-corpus-tests`' `client_render`:
/// a card of alpha texels, a standard DXT5, `transparencyhint 1` and an
/// MTR's `transparency 1` through a pool all show in the copy `fswater`
/// reads; The Domains of Dread's fountain, a standard DXT5 and so drawn
/// see-through, showed its basin's floor through the water only so): a
/// wall of a texture with a transparent texel (see-through, drawn in two
/// parts) behind an authored `fswater` painting the copy at its own pixel
/// is found there, not the background, with 4x MSAA and without. And a
/// see-through mesh that reads the copy itself (shiny water with
/// `transparencyhint`) is drawn after it, as the solid water is. A wall
/// of soft texels alone (its soft part, drawn after the shadows where it
/// takes them) is in the copy too, and the water is drawn over it, not
/// it over the water.
#[test]
fn the_water_s_copy_holds_the_see_through_meshes_behind_it() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    // (Red, one texel of 64 transparent: see-through, its solid part red.)
    let mut data = [255u8, 0, 0, 255].repeat(64);
    data[3] = 0;
    assets
        .textures
        .insert("glass".into(), mg_image::Rgba { width: 8, height: 8, data }.into_texture(true));
    // (Red, every texel half there: its soft part alone.)
    let data = [255u8, 0, 0, 128].repeat(64);
    assets
        .textures
        .insert("soft".into(), mg_image::Rgba { width: 8, height: 8, data }.into_texture(true));
    // (The walls' program gives their texture's alpha, as the game's do.)
    assets.shaders.insert(
        "fslit".into(),
        "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\nvarying vec2 vUv;\n\
         void main ()\n{\n    gl_FragColor = texture2D(texUnit0, vUv);\n}\n"
            .into(),
    );
    assets.opaque("pool", [0, 0, 255]);
    assets.txis.insert("pool".into(), txi("bumpmaptexture shinywater\n"));
    assets.shaders.insert(
        "vswater".into(),
        "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\nattribute vec4 vPos;\n\
         void main ()\n{\n    gl_Position = m_proj * (m_mv * vPos);\n}\n"
            .into(),
    );
    assets.shaders.insert(
        "fswater".into(),
        "#define SHADER_TYPE 2\nuniform vec3 pixelParams;\nuniform sampler2D texFBColor;\n\
         void main ()\n{\n    vec3 c = texture2D(texFBColor, gl_FragCoord.xy * pixelParams.xy).rgb;\n    \
         gl_FragColor = vec4(c.r, 0.5, c.b, 1.0);\n}\n"
            .into(),
    );
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let walls = [
        ("", standing_quad(&gpu, "glass", Vec3::new(0.0, 0.0, 1.0), 2.0)),
        ("_soft", standing_quad(&gpu, "soft", Vec3::new(0.0, 0.0, 1.0), 2.0)),
        // (A soft wall the shadows fall on, as a tile's decal: its soft
        // part drawn after the shadows are laid.)
        (
            "_soft_receiving",
            Instance {
                receives_shadows: true,
                ..standing_quad(&gpu, "soft", Vec3::new(0.0, 0.0, 1.0), 2.0)
            },
        ),
    ];
    let water = standing_quad(&gpu, "pool", Vec3::new(0.0, -5.0, 1.0), 0.6);
    // (The same with `transparencyhint 1`, as ttr01's water tiles.)
    let hinted = {
        let mut model = quad();
        if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
            m.textures[0] = Some("pool".into());
            m.transparency_hint = 1;
        }
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
        let t = Mat4::from_translation(Vec3::new(0.0, -5.0, 1.0))
            * Mat4::from_rotation_x(90f32.to_radians())
            * Mat4::from_scale(Vec3::splat(0.6));
        Instance::new(model, t)
    };
    let dir = mg_testkit::scratch_dir("render-water-copy-see-through");
    for samples in sample_counts(&gpu) {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        r.game_shaders = true;
        for ((kind, wall), (water_kind, water)) in walls.iter().flat_map(|wall| {
            [("solid", water.clone()), ("hinted", hinted.clone())].map(|w| (wall, w))
        }) {
            let name = format!("{water_kind}{kind}");
            let scene = |with_water: bool| Scene {
                instances: std::iter::once(wall.clone())
                    .chain(with_water.then(|| water.clone()))
                    .collect(),
                background: [0.0, 0.0, 0.0],
                // (Shadows, cast by nothing, so that a wall takes them.)
                shadows: Some(mg_render::SunShadows { opacity: 1.0, fade_limit: 45.0 }),
                ..Default::default()
            };
            r.game_water = true;
            let behind = r.render_image(&gpu, &assets, &scene(false), &camera, 64, 64);
            r.game_water = false;
            let owned = r.render_image(&gpu, &assets, &scene(true), &camera, 64, 64);
            r.game_water = true;
            let img = r.render_image(&gpu, &assets, &scene(true), &camera, 64, 64);
            save(&img, &dir.join(format!("water_{name}_{samples}x.png")));
            assert_eq!(r.game_shader_failures(), &[], "{name}");
            let pool: Vec<(u32, u32)> = (0..64)
                .flat_map(|y| (0..64).map(move |x| (x, y)))
                .filter(|&(x, y)| owned.pixel(x, y) != behind.pixel(x, y))
                .collect();
            let red = pool.iter().filter(|&&(x, y)| behind.pixel(x, y)[0] > 100).count();
            assert!(red > 100, "{name}: {red} of {} water pixels before the red wall", pool.len());
            let wrong = covered_whole(&pool)
                .iter()
                .filter(|&&(x, y)| {
                    // (The copy's red and blue, and the water's own green
                    // on top: no soft part drawn over it after.)
                    let (a, b) = (img.pixel(x, y), behind.pixel(x, y));
                    a[0].abs_diff(b[0]) > 8 || a[2].abs_diff(b[2]) > 8 || a[1].abs_diff(128) > 8
                })
                .count();
            assert!(wrong <= 4, "{name}, {samples}x: {wrong} of {} water pixels", pool.len());
        }
    }
}

/// A blueprint about to be placed (an instance drawn see-through, a
/// ghost) whose model has shiny water over a floor of its own, as The
/// Domains of Dread's fountain has, draws its water as the placed object
/// does: the copy `fswater` reads holds the ghost's floor under the water,
/// not the ground behind the ghost. (The water's depth was laid with the
/// ghost's solid meshes', before the floor was drawn, and hid it from the
/// copy: the ghost's basin showed the ground through, no water, no floor.)
/// A solid mesh of the ghost before the water still hides it. And water
/// of `alpha` under 1 (drawn in one part), placed, reads the copy made
/// before it, as the solid water does.
#[test]
fn a_ghost_s_shiny_water_shows_its_own_floor() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("pool", [0, 0, 255]);
    assets.txis.insert("pool".into(), mg_image::txi::Txi::parse(b"bumpmaptexture shinywater\n"));
    assets.shaders.insert(
        "vswater".into(),
        "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\nattribute vec4 vPos;\n\
         void main ()\n{\n    gl_Position = m_proj * (m_mv * vPos);\n}\n"
            .into(),
    );
    // (The water paints the copy at its pixel: red where the floor is in
    // it, its own green on top.)
    assets.shaders.insert(
        "fswater".into(),
        "#define SHADER_TYPE 2\nuniform vec3 pixelParams;\nuniform sampler2D texFBColor;\n\
         void main ()\n{\n    vec3 c = texture2D(texFBColor, gl_FragCoord.xy * pixelParams.xy).rgb;\n    \
         gl_FragColor = vec4(c.r, 0.5, c.b, 1.0);\n}\n"
            .into(),
    );
    // One model: a red floor, and the water before it, nearer the eye.
    let mut model = quad();
    if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
        m.textures[0] = Some("red".into());
    }
    let mut water = model.nodes[1].clone();
    water.name = "water".into();
    if let NodeKind::Mesh(m) = &mut water.kind {
        m.textures[0] = Some("pool".into());
        m.vertices = m.vertices.iter().map(|v| [v[0] * 0.4, v[1] * 0.4, 0.5]).collect();
    }
    // (And a blue bar before the water, a bridge over it: the water,
    // drawn after the copy, is not drawn over it.)
    let mut bridge = model.nodes[1].clone();
    bridge.name = "bridge".into();
    if let NodeKind::Mesh(m) = &mut bridge.kind {
        m.textures[0] = Some("blue".into());
        let (x, y) = ([-0.35, -0.15], [-0.15, 0.15]);
        m.vertices =
            vec![[x[0], y[0], 1.0], [x[1], y[0], 1.0], [x[1], y[1], 1.0], [x[0], y[1], 1.0]];
    }
    model.nodes[0].children.extend([2, 3]);
    model.nodes.extend([water, bridge]);
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
    let t = Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0))
        * Mat4::from_rotation_x(90f32.to_radians())
        * Mat4::from_scale(Vec3::splat(2.5));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // (Its water of `alpha` 0.8, drawn in one part in its model's order.)
    let mut clear = mg_render::MeshState::new(&model);
    for (mesh, o) in model.meshes.iter().zip(&mut clear.meshes) {
        if mesh.material.texture.as_deref() == Some("pool") {
            o.alpha = Some(0.8);
        }
    }
    let clear = Arc::new(clear);
    let scene = |opacity: f32, state: Option<Arc<mg_render::MeshState>>| Scene {
        instances: vec![Instance { opacity, state, ..Instance::new(model.clone(), t) }],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let dir = mg_testkit::scratch_dir("render-ghost-water-floor");
    for samples in sample_counts(&gpu) {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        r.game_shaders = true;
        let placed = r.render_image(&gpu, &assets, &scene(1.0, None), &camera, 64, 64);
        let ghost = r.render_image(&gpu, &assets, &scene(0.8, None), &camera, 64, 64);
        let one_part =
            r.render_image(&gpu, &assets, &scene(1.0, Some(clear.clone())), &camera, 64, 64);
        save(&placed, &dir.join(format!("placed_{samples}x.png")));
        save(&ghost, &dir.join(format!("ghost_{samples}x.png")));
        save(&one_part, &dir.join(format!("one_part_{samples}x.png")));
        assert_eq!(r.game_shader_failures(), &[]);
        // (The middle: the water; a corner of the floor beside it.)
        let (water, floor) = ((32, 32), (32, 20));
        assert_eq!(&placed.pixel(water.0, water.1)[..3], &[255, 128, 0], "{samples}x");
        let w = ghost.pixel(water.0, water.1);
        let f = ghost.pixel(floor.0, floor.1);
        // (The authored floor's program gives its texture's alpha, not
        // the ghost's: red whole.)
        assert!(f[0] > 200 && f[1] < 8, "{samples}x: the ghost's floor {f:?}");
        assert!(w[0].abs_diff(f[0]) <= 4, "{samples}x: the ghost's water {w:?}, floor {f:?}");
        assert!(w[1] > 80, "{samples}x: the ghost's water {w:?}");
        // The bridge, in the ghost as in the placed picture.
        let bridge = |img: &mg_image::Rgba| {
            let blue = |x| {
                let p = img.pixel(x, 32);
                p[2] > 200 && p[0] < 8 && p[1] < 8
            };
            (0..64).filter(|&x| blue(x)).count()
        };
        let (in_placed, in_ghost) = (bridge(&placed), bridge(&ghost));
        assert!(in_placed >= 3, "{samples}x: the bridge, {in_placed} pixels");
        assert!(in_ghost.abs_diff(in_placed) <= 1, "{samples}x: {in_ghost} of {in_placed}");
        // Water of `alpha` under 1, drawn in one part, reads the copy
        // after it is made, the floor in it (it read a copy not yet made:
        // black, the Shrine of Umberlee's pool dark).
        let o = one_part.pixel(water.0, water.1);
        assert!(o[0] > 200 && o[1].abs_diff(128) <= 8, "{samples}x: one part {o:?}");
    }
}

/// A see-through mesh's soft texels lay their depth, as the client's do
/// (`soft::reading_soft_depth` in `mg-corpus-tests`' `client_render`):
/// shiny water behind a card of alpha 0.5, drawn by the game's `fswater`
/// after the copy, is not drawn where the card is, and the picture there
/// is the card's over what lies behind the water. (Moonglow's own water,
/// the Shaders switch off: `moonglow_s_own_water_is_hidden_behind_a_soft_card`.)
#[test]
fn soft_texels_hide_the_water_behind_them() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    let data = [255u8, 0, 0, 128].repeat(64);
    assets
        .textures
        .insert("soft".into(), mg_image::Rgba { width: 8, height: 8, data }.into_texture(true));
    assets.shaders.insert(
        "fslit".into(),
        "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\nvarying vec2 vUv;\n\
         void main ()\n{\n    gl_FragColor = texture2D(texUnit0, vUv);\n}\n"
            .into(),
    );
    assets.opaque("pool", [0, 255, 0]);
    assets.txis.insert("pool".into(), txi("bumpmaptexture shinywater\n"));
    assets.shaders.insert(
        "vswater".into(),
        "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\nattribute vec4 vPos;\n\
         void main ()\n{\n    gl_Position = m_proj * (m_mv * vPos);\n}\n"
            .into(),
    );
    assets.shaders.insert(
        "fswater".into(),
        // (Green, reading the copy as the game's does: drawn after it.)
        "#define SHADER_TYPE 2\nuniform sampler2D texFBColor;\n\
         void main ()\n{\n    float c = texture2D(texFBColor, vec2(0.5)).r;\n    \
         gl_FragColor = vec4(c * 0.0, 1.0, 0.0, 1.0);\n}\n"
            .into(),
    );
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let card = standing_quad(&gpu, "soft", Vec3::new(0.0, -7.0, 1.0), 0.4);
    let water = standing_quad(&gpu, "pool", Vec3::new(0.0, -5.0, 1.0), 2.0);
    let dir = mg_testkit::scratch_dir("render-soft-hides-water");
    for samples in sample_counts(&gpu) {
        let scene = |with_water: bool| Scene {
            instances: std::iter::once(card.clone())
                .chain(with_water.then(|| water.clone()))
                .collect(),
            background: [0.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        r.game_shaders = true;
        let alone = r.render_image(&gpu, &assets, &scene(false), &camera, 64, 64);
        let img = r.render_image(&gpu, &assets, &scene(true), &camera, 64, 64);
        save(&img, &dir.join(format!("soft_{samples}x.png")));
        assert_eq!(r.game_shader_failures(), &[]);
        let card_px: Vec<(u32, u32)> = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| alone.pixel(x, y)[0] > 60)
            .collect();
        assert!(card_px.len() > 20, "the card: {} pixels", card_px.len());
        let water_px = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| alone.pixel(x, y)[0] <= 60 && img.pixel(x, y)[1] > 60)
            .count();
        assert!(water_px > 100, "the water around it: {water_px} pixels");
        let wrong = card_px
            .iter()
            .filter(|&&(x, y)| {
                let (a, b) = (img.pixel(x, y), alone.pixel(x, y));
                (0..3).any(|i| a[i].abs_diff(b[i]) > 8)
            })
            .count();
        assert!(wrong <= 4, "{samples}x: {wrong} of {} card pixels show the water", card_px.len());
    }
}

/// Moonglow's own shiny water (the Shaders switch off, or the game's
/// water off) is drawn after the see-through meshes' soft parts, as the
/// client draws its water: behind a card of alpha 0.5 it is not drawn
/// where the card is, and the picture there is the card's over what lies
/// behind the water. (It was drawn with the solid meshes, before the
/// card, which was laid over it.)
#[test]
fn moonglow_s_own_water_is_hidden_behind_a_soft_card() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    let data = [255u8, 0, 0, 128].repeat(64);
    assets
        .textures
        .insert("soft".into(), mg_image::Rgba { width: 8, height: 8, data }.into_texture(true));
    assets.opaque("pool", [0, 255, 0]);
    assets.txis.insert("pool".into(), txi("bumpmaptexture shinywater\n"));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let card = standing_quad(&gpu, "soft", Vec3::new(0.0, -7.0, 1.0), 0.4);
    let water = standing_quad(&gpu, "pool", Vec3::new(0.0, -5.0, 1.0), 2.0);
    let dir = mg_testkit::scratch_dir("render-soft-hides-own-water");
    for samples in sample_counts(&gpu) {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        // (Moonglow's shader, and the game's with their water off.)
        for (shaders, game_water) in [(false, true), (true, false)] {
            let scene = |with_water: bool| Scene {
                instances: std::iter::once(card.clone())
                    .chain(with_water.then(|| water.clone()))
                    .collect(),
                background: [0.0, 0.0, 0.0],
                ..Default::default()
            };
            (r.game_shaders, r.game_water) = (shaders, game_water);
            let alone = r.render_image(&gpu, &assets, &scene(false), &camera, 64, 64);
            let img = r.render_image(&gpu, &assets, &scene(true), &camera, 64, 64);
            save(&img, &dir.join(format!("own_water_{samples}x_{shaders}.png")));
            assert_eq!(r.game_shader_failures(), &[]);
            let card_px: Vec<(u32, u32)> = (0..64)
                .flat_map(|y| (0..64).map(move |x| (x, y)))
                .filter(|&(x, y)| alone.pixel(x, y)[0] > 60)
                .collect();
            assert!(card_px.len() > 20, "the card: {} pixels", card_px.len());
            let water_px = (0..64)
                .flat_map(|y| (0..64).map(move |x| (x, y)))
                .filter(|&(x, y)| alone.pixel(x, y)[0] <= 60 && img.pixel(x, y)[1] > 60)
                .count();
            assert!(water_px > 100, "the water around it: {water_px} pixels");
            let wrong = card_px
                .iter()
                .filter(|&&(x, y)| {
                    let (a, b) = (img.pixel(x, y), alone.pixel(x, y));
                    (0..3).any(|i| a[i].abs_diff(b[i]) > 8)
                })
                .count();
            assert!(
                wrong <= 4,
                "{samples}x, shaders {shaders}: {wrong} of {} card pixels show the water",
                card_px.len()
            );
        }
    }
}

/// A card ([`cards`]) of `card` (its texture, its mesh's alpha) and one of
/// shiny water (its texture, its `alpha` and `transparencyhint`), the card
/// 1 m before the water or behind it and 0.6 m beside it, held by static
/// placeables or dynamic ones, drawn by Moonglow's own water (the Shaders
/// switch off, or on with the game's water off): the colors where the two
/// overlap, with both, with the card alone and with the water alone.
struct OwnWaterPair {
    card: (&'static str, f32),
    water: (&'static str, f32, u32),
    card_near: bool,
    statics: bool,
    shaders: bool,
    /// The water's instance's.
    opacity: f32,
    samples: u32,
}

/// Assets, background wall, and per-sample-count renderer reused across
/// [`OwnWaterPair`] iterations so the same textures, wall geometry, and
/// compiled GLSL/WGSL pipelines are built once per sample count.
struct OwnWaterRig {
    assets: TestAssets,
    wall: Instance,
    camera: Camera,
    renderer: Renderer,
}

impl OwnWaterRig {
    fn new(gpu: &Gpu, samples: u32) -> OwnWaterRig {
        let mut assets = clip_space_assets();
        let water = "bumpmaptexture shinywater\n";
        let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
        assets.solid("soft", [255, 0, 0, 128]);
        assets.solid("plain", [255, 0, 0, 255]);
        assets.opaque("pool", [0, 255, 0]);
        assets.txis.insert("pool".into(), txi(water));
        // (A DDS with the rippling procedure: Moonglow's water draws it gray.)
        let blue = mg_image::Rgba { width: 8, height: 8, data: [0, 0, 255, 200].repeat(64) };
        let dds = mg_image::encode::compress(&blue, mg_image::Format::Bc3, true, false);
        // A reflective surface without a hint, and an opaque mean
        // in the DDS header. Its coarsest mip still admits the card.
        let mut reflective = dds.clone();
        reflective.alpha_mean = Some(1.0);
        assets.textures.insert("reflective".into(), reflective);
        assets.txis.insert(
            "reflective".into(),
            txi(&format!("{water}proceduretype arturo\ndistort 1\nbumpyshinytexture chrome1\n")),
        );
        assets.textures.insert("rippled".into(), dds);
        assets
            .txis
            .insert("rippled".into(), txi(&format!("{water}proceduretype arturo\ndistort 1\n")));
        let behind = Mat4::from_translation(Vec3::new(0.0, 3.0, 0.8))
            * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
            * Mat4::from_scale(Vec3::splat(8.0));
        let wall = Instance::new(colored_quad(gpu, [0.5, 0.5, 0.5]), behind);
        let camera = Camera {
            eye: Vec3::new(0.0, -8.0, 0.8),
            target: Vec3::new(0.0, 0.0, 0.8),
            fov_y: 0.9,
            near: 0.1,
            far: 100.0,
        };
        let renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        OwnWaterRig { assets, wall, camera, renderer }
    }
}

impl OwnWaterPair {
    /// [`OwnWaterPair::drawn`]'s with both, the card, and the water alone.
    fn overlap(&self, gpu: &Gpu, rig: &mut OwnWaterRig) -> [[u8; 4]; 3] {
        let [both, card, water, _] = self.drawn(gpu, rig);
        [both, card, water]
    }

    fn drawn(&self, gpu: &Gpu, rig: &mut OwnWaterRig) -> [[u8; 4]; 4] {
        let (near, far) = (Vec3::new(-0.3, -0.5, 0.0), Vec3::new(0.3, 0.5, 0.0));
        let instance = |bitmap, alpha, hint, nearer: bool, opacity| {
            let mut m = cards(&[Card { bitmap, alpha, at: Vec3::ZERO, turn: 0.0 }]);
            let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
            mesh.transparency_hint = hint;
            let at = Mat4::from_translation(if nearer { near } else { far });
            let model = Arc::new(GpuModel::new(gpu, Arc::new(m)));
            Instance { receives_shadows: self.statics, opacity, ..Instance::new(model, at) }
        };
        let card = instance(self.card.0, self.card.1, 0, self.card_near, 1.0);
        let (bitmap, alpha, hint) = self.water;
        let water = instance(bitmap, alpha, hint, !self.card_near, self.opacity);
        (rig.renderer.game_shaders, rig.renderer.game_water) = (self.shaders, false);
        let mut of = |with: &[&Instance]| {
            let scene = Scene {
                instances: std::iter::once(&rig.wall)
                    .chain(with.iter().copied())
                    .cloned()
                    .collect(),
                area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
                ..Default::default()
            };
            let img = rig.renderer.render_image(gpu, &rig.assets, &scene, &rig.camera, 96, 96);
            assert_eq!(rig.renderer.game_shader_failures(), &[]);
            let c = (rig.camera.projection(1.0) * rig.camera.view())
                .project_point3(Vec3::new(0.0, -0.5, 1.0));
            img.pixel(((c.x + 1.0) * 48.0) as u32, ((1.0 - c.y) * 48.0) as u32)
        };
        // (The near one placed first, as a module's might be.)
        let both = if self.card_near { [&card, &water] } else { [&water, &card] };
        [of(&both), of(&[&card]), of(&[&water]), of(&[])]
    }

    /// What it is, for a message.
    fn context(&self) -> String {
        format!(
            "{}x, shaders {}, static {}: card {:?} {} water {:?}",
            self.samples,
            self.shaders,
            self.statics,
            self.card,
            if self.card_near { "before" } else { "behind" },
            self.water
        )
    }
}

/// Whether two colors are the same, as near as two paths draw them.
fn same_color(a: [u8; 4], b: [u8; 4]) -> bool {
    (0..3).all(|k| a[k].abs_diff(b[k]) <= 6)
}

/// Moonglow's own shiny water with `transparencyhint` (most of the stock
/// tiles' water) is drawn after the see-through meshes, as its water
/// without the hint: a card before it hides it, and one behind it is not
/// drawn over it. (It was drawn with the see-through meshes' solid parts,
/// before every card, which was laid over it: `batch10_static_against_soft`,
/// pair 16.) A blueprint about to be placed keeps its plain water among
/// the others. A rippling DDS needs the floor first, tested below.
#[test]
fn moonglow_s_own_water_with_the_hint_is_hidden_behind_a_see_through_card() {
    let Some(gpu) = gpu() else { return };
    for samples in sample_counts(&gpu) {
        let mut rig = OwnWaterRig::new(&gpu, samples);
        for shaders in [false, true] {
            for card in [("plain", 0.5), ("soft", 1.0)] {
                for (bitmap, hint) in [("pool", 1), ("rippled", 1), ("reflective", 0)] {
                    for statics in [true, false] {
                        for card_near in [true, false] {
                            let p = OwnWaterPair {
                                card,
                                water: (bitmap, 1.0, hint),
                                card_near,
                                statics,
                                shaders,
                                opacity: 1.0,
                                samples,
                            };
                            let [both, card, water] = p.overlap(&gpu, &mut rig);
                            assert!(!same_color(card, water), "{}", p.context());
                            if !card_near && bitmap != "pool" {
                                // The water takes its alpha from the coarsest mip.
                                // Its gray must still show, with the red behind it.
                                assert!(
                                    both[0] > water[0] + 8 && both[0] < card[0] - 8,
                                    "{}: {both:?}, card {card:?}, water {water:?}",
                                    p.context()
                                );
                                continue;
                            }
                            let expected = if card_near { card } else { water };
                            assert!(
                                same_color(both, expected),
                                "{}: {both:?}, the card alone {card:?}, the water alone {water:?}",
                                p.context()
                            );
                        }
                    }
                }
            }
        }
        let p = OwnWaterPair {
            card: ("soft", 1.0),
            water: ("pool", 1.0, 1),
            card_near: true,
            statics: false,
            shaders: false,
            opacity: 0.5,
            samples,
        };
        let [both, card, _] = p.overlap(&gpu, &mut rig);
        assert!(!same_color(both, card), "a ghost's water is under the card: {}", p.context());
    }
}

/// Moonglow's own shiny water of mesh `alpha` under 1 (ttu01's) is drawn
/// after the see-through meshes as that of alpha 1, keeping its blending:
/// a soft card before it hides it, and one behind it is seen through it.
/// (Static, it went among them by its texture's mean, before a soft card's
/// lower one: the card was laid over it, and one under it was hidden.)
/// See `client_render`'s `material_means` for the client control with water
/// of mesh alpha 0.7.
#[test]
fn moonglow_s_own_water_of_alpha_under_1_is_drawn_after_the_see_through_meshes() {
    let Some(gpu) = gpu() else { return };
    for samples in sample_counts(&gpu) {
        let mut rig = OwnWaterRig::new(&gpu, samples);
        for shaders in [false, true] {
            for bitmap in ["pool", "rippled"] {
                for statics in [true, false] {
                    let pair = |card_near| OwnWaterPair {
                        card: ("soft", 1.0),
                        water: (bitmap, 0.7, 0),
                        card_near,
                        statics,
                        shaders,
                        opacity: 1.0,
                        samples,
                    };
                    let p = pair(true);
                    let [both, card, water] = p.overlap(&gpu, &mut rig);
                    assert!(!same_color(card, water), "{}", p.context());
                    assert!(
                        same_color(both, card),
                        "{}: {both:?}, the card alone {card:?}, the water alone {water:?}",
                        p.context()
                    );
                    let p = pair(false);
                    let [both, card, water, wall] = p.drawn(&gpu, &mut rig);
                    // (The water blended over the card: the water over the
                    // wall, and what the card changes of the wall by what
                    // the water leaves of it.)
                    let alpha = if bitmap == "rippled" { 200.0 / 255.0 } else { 1.0 };
                    let through = 1.0 - alpha * p.water.1;
                    let over: [u8; 4] = std::array::from_fn(|k| {
                        let changed = f32::from(card[k]) - f32::from(wall[k]);
                        (f32::from(water[k]) + through * changed).round().clamp(0.0, 255.0) as u8
                    });
                    assert!(!same_color(over, water), "{}: {over:?}", p.context());
                    assert!(
                        same_color(both, over),
                        "{}: {both:?}, expected {over:?} (the card alone {card:?}, the water alone \
                         {water:?})",
                        p.context()
                    );
                }
            }
        }
    }
}

/// Moonglow's own shiny water on a tile that receives the sun's shadows
/// takes none, as the client's deep water takes none (`shadows_on_see_through`
/// in `client_render`: 0.002 where its ground darkens by 0.37), drawn
/// after the shadows are laid; the ground beside it is darkened.
#[test]
fn moonglow_s_own_water_takes_no_shadow() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::output_dir("render");
    let mut assets = TestAssets::default();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    assets.opaque("gray", [200, 200, 200]);
    assets.opaque("pool", [0, 200, 0]);
    assets.txis.insert("pool".into(), txi("bumpmaptexture shinywater\n"));
    let model = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let (ground, pool) = (model("gray"), model("pool"));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |shadows: Option<f32>| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            // (The water, a strip 5 cm over the ground, from the shadow
            // into the sun, a tile's.)
            Instance {
                receives_shadows: true,
                tile: true,
                ..Instance::new(
                    pool.clone(),
                    Mat4::from_translation(Vec3::new(0.0, -1.9, 0.05))
                        * Mat4::from_scale(Vec3::new(4.0, 0.5, 1.0)),
                )
            },
            Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(
                    Vec3::new(1.25, 1.25, 1.0),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.0, -1.25, 1.0),
                ),
            ),
        ],
        area: AreaLight { ambient: Vec3::splat(1.0), diffuse: Vec3::ZERO, direction: Vec3::Z },
        shadows: shadows.map(|opacity| mg_render::SunShadows { opacity, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let (water_y, ground_y) = (44, 36);
    let (shade_x, sun_x) = (32, 52);
    for samples in sample_counts(&gpu) {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        for volumes in [false, true] {
            (r.game_shaders, r.shadow_volumes) = (false, volumes);
            let bare = r.render_image(&gpu, &assets, &scene(None), &camera, 64, 64);
            let half = r.render_image(&gpu, &assets, &scene(Some(0.5)), &camera, 64, 64);
            save(&half, &dir.join(format!("own_water_shadow_{samples}_{volumes}.png")));
            let context = format!("{samples} samples, volumes {volumes}");
            let ground = (grey(bare.pixel(shade_x, ground_y)), grey(half.pixel(shade_x, ground_y)));
            assert!(
                ground.0 > 40.0 && (ground.1 - ground.0 * 0.5).abs() <= 3.0,
                "{context}: {ground:?}"
            );
            let water = grey(bare.pixel(shade_x, water_y));
            assert!(half.pixel(shade_x, water_y)[1] > 60, "{context}: the water is drawn");
            for x in [shade_x, sun_x] {
                let shaded = grey(half.pixel(x, water_y));
                assert!(
                    (shaded - grey(bare.pixel(x, water_y))).abs() <= 1.5,
                    "{context}: the water at {x} takes no shadow: {shaded} of {water}"
                );
            }
        }
    }
}

/// Shiny water whose texture is a DDS with the rippling procedure: the
/// game's `fswater` reads its picture whole (its alpha the water's
/// clarity), where Moonglow's own water (the Shaders switch off, or the
/// game's water off) draws it in the procedure's flat gray, as it did
/// before `fswater` was given the picture: the same pixels as a texture
/// that is that gray.
#[test]
fn moonglow_s_own_water_draws_a_lost_ripple_in_its_gray() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let txi = |text: &str| mg_image::txi::Txi::parse(text.as_bytes());
    let water = "bumpmaptexture shinywater\nproceduretype arturo\ndistort 1\n";
    // (A blue DDS, and the procedure's gray as a texture of its own.)
    let blue = mg_image::Rgba { width: 8, height: 8, data: [0, 0, 255, 200].repeat(64) };
    let mut dds = mg_image::encode::compress(&blue, mg_image::Format::Bc3, true, false);
    // Only the coarsest mip carries the intended opacity. Sampling any
    // finer level would completely hide the background.
    assert!(dds.mips.len() > 1);
    let coarsest = dds.mips.len() - 1;
    for mip in &mut dds.mips[..coarsest] {
        for block in mip.as_chunks_mut::<16>().0 {
            block[..2].fill(255);
            block[2..8].fill(0);
        }
    }
    assets.textures.insert("pool".into(), dds);
    assets.txis.insert("pool".into(), txi(water));
    let g = 72u8;
    let gray = mg_image::Rgba { width: 4, height: 4, data: [g, g, g, 200].repeat(16) };
    assets.textures.insert("grayp".into(), gray.into_texture(true));
    assets.txis.insert("grayp".into(), txi(water));
    // (`fswater` paints its texture's picture.)
    assets.shaders.insert(
        "vswater".into(),
        "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\nattribute vec4 vPos;\n\
         void main ()\n{\n    gl_Position = m_proj * (m_mv * vPos);\n}\n"
            .into(),
    );
    assets.shaders.insert(
        "fswater".into(),
        "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\n\
         void main ()\n{\n    gl_FragColor = vec4(texture2D(texUnit0, vec2(0.5)).rgb, 1.0);\n}\n"
            .into(),
    );
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = |texture: &str| Scene {
        instances: vec![standing_quad(&gpu, texture, Vec3::new(0.0, 0.0, 1.0), 3.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let dir = mg_testkit::scratch_dir("render-water-lost-ripple");
    let draw = |shaders: bool, game_water: bool, texture: &str| {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        r.game_water = game_water;
        let img = r.render_image(&gpu, &assets, &scene(texture), &camera, 64, 64);
        assert_eq!(r.game_shader_failures(), &[], "{texture}");
        let name = format!("{texture}_{}_{}.png", u8::from(shaders), u8::from(game_water));
        save(&img, &dir.join(name));
        img
    };
    for (shaders, game_water) in [(false, true), (true, false)] {
        let (pool, gray) = (draw(shaders, game_water, "pool"), draw(shaders, game_water, "grayp"));
        let differ = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| (0..3).any(|i| pool.pixel(x, y)[i].abs_diff(gray.pixel(x, y)[i]) > 2))
            .count();
        assert_eq!(differ, 0, "Shaders {shaders}, game water {game_water}: drawn not as the gray");
    }
    // The game's `fswater` reads the picture: blue in the middle.
    let game = draw(true, true, "pool");
    let p = game.pixel(32, 32);
    assert!(p[2] > 150 && p[0] < 40, "fswater's picture: {p:?}");
}

/// A reflective DDS can say its water is opaque while the smallest mip
/// lets the floor show through. The preview needs both meshes in either
/// model order. A bridge nearer the eye still hides both.
#[test]
fn a_ghost_s_reflective_ripple_keeps_its_floor_and_bridge() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("render-ghost-ripple");
    for samples in sample_counts(&gpu) {
        let OwnWaterRig { assets, camera, mut renderer, .. } = OwnWaterRig::new(&gpu, samples);
        renderer.game_water = false;
        for shaders in [false, true] {
            renderer.game_shaders = shaders;
            let mut middle = |name: &str, parts: &[Card]| {
                let model = Arc::new(GpuModel::new(&gpu, Arc::new(cards(parts))));
                let scene = Scene {
                    instances: vec![Instance {
                        opacity: 0.8,
                        ..Instance::new(model, Mat4::IDENTITY)
                    }],
                    background: [0.0; 3],
                    area: AreaLight { ambient: Vec3::ONE, ..Default::default() },
                    ..Default::default()
                };
                let img = renderer.render_image(&gpu, &assets, &scene, &camera, 96, 96);
                assert_eq!(renderer.game_shader_failures(), &[]);
                save(&img, &dir.join(format!("{name}_{shaders}_{samples}.png")));
                img.pixel(48, 48)
            };
            let card = |bitmap, y| Card { bitmap, alpha: 1.0, at: Vec3::Y * y, turn: 0.0 };
            let red = || card("red", 0.0);
            let ripple = || card("reflective", -0.5);
            let blue = || card("blue", -1.0);
            let floor = middle("floor", &[red()]);
            let water = middle("water", &[ripple()]);
            let front = middle("front", &[blue()]);
            let bridge = middle("bridge", &[ripple(), blue(), red()]);
            let over = middle("over", &[red(), ripple()]);
            let before = middle("before", &[ripple(), red()]);
            let case = format!("{samples}x, shaders {shaders}");
            assert!(
                floor[0] > 150 && front[2] > 150 && water[1] > 8,
                "{case}: {floor:?} {front:?} {water:?}"
            );
            assert!(same_color(bridge, front), "{case}: bridge {bridge:?}, alone {front:?}");
            // Both colors are over black. Add the share of the floor
            // left by the water's smallest mip and the preview opacity.
            let left = 1.0 - 0.8 * 200.0 / 255.0;
            let expected = std::array::from_fn(|i| {
                (f32::from(water[i]) + left * f32::from(floor[i])).round() as u8
            });
            for pixel in [over, before] {
                assert!(
                    same_color(pixel, expected),
                    "{case}: {pixel:?}, want {expected:?} from {floor:?} and {water:?}"
                );
            }
        }
    }
}

/// A red pool lies between two instances of one reflective ripple.
/// The meshes are at different depths, but their centers coincide
/// in the picture. The coarsest mip of the DDS lets
/// the pool show through even though the header says the water is solid.
#[test]
fn the_nearer_ripple_stays_in_front_of_a_pool_between_two_instances() {
    let Some(gpu) = gpu() else { return };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.6, 1.0),
        target: Vec3::Z,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let far = standing_quad(&gpu, "reflective", Vec3::new(0.0, 0.12, 1.0), 0.1);
    let near = Instance::new(
        far.model.clone(),
        Mat4::from_translation(Vec3::new(0.0, -0.24, 0.0)) * far.transform,
    );
    let pool = standing_quad(&gpu, "soft", Vec3::Z, 0.11);
    let scene = Scene {
        instances: vec![far, pool, near],
        area: AreaLight { ambient: Vec3::ONE, ..Default::default() },
        background: [0.0; 3],
        ..Default::default()
    };
    for samples in [1, 4] {
        let OwnWaterRig { mut assets, mut renderer, .. } = OwnWaterRig::new(&gpu, samples);
        assets
            .txis
            .insert("soft".into(), mg_image::txi::Txi::parse(b"bumpmaptexture shinywater\n"));
        renderer.game_water = false;
        for shaders in [false, true] {
            renderer.game_shaders = shaders;
            renderer.instancing = false;
            let separate = renderer.render_image(&gpu, &assets, &scene, &camera, 128, 128);
            let [red, green, blue, _] = separate.pixel(64, 64);
            renderer.instancing = true;
            let batched = renderer.render_image(&gpu, &assets, &scene, &camera, 128, 128);
            assert!(red > green && red > blue, "red pool behind the ripple");
            assert_eq!(renderer.drawn.game, 0);
            assert_eq!(renderer.drawn.meshes, 6);
            assert!(separate.data == batched.data, "{samples} samples, shaders {shaders}");
        }
    }
}

/// Even when the fallback draws gray, the water needs the texture's
/// opacity. Keep the texture in memory while the water is on screen.
#[test]
fn moonglow_s_own_water_keeps_its_texture_while_drawn() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    let water = "bumpmaptexture shinywater\nproceduretype arturo\ndistort 1\n";
    let blue = mg_image::Rgba { width: 8, height: 8, data: [0, 0, 255, 200].repeat(64) };
    let dds = mg_image::encode::compress(&blue, mg_image::Format::Bc3, true, false);
    assets.textures.insert("pool".into(), dds);
    assets.txis.insert("pool".into(), mg_image::txi::Txi::parse(water.as_bytes()));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "pool", Vec3::new(0.0, 0.0, 1.0), 3.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = false;
    r.set_stale_textures_kept(0);
    let first = r.render_image(&gpu, &assets, &scene, &camera, 32, 32);
    // Frames of the water for 40 s of the clock, one every 10 s.
    for _ in 0..4 {
        r.age_textures(std::time::Duration::from_secs(10));
        let img = r.render_image(&gpu, &assets, &scene, &camera, 32, 32);
        assert_eq!(img.data, first.data, "drawn as at first");
    }
    let memory = r.texture_memory();
    assert_eq!((memory.let_go, memory.stale), (0, 0), "the water's texture is drawn: {memory:?}");
}

/// An authored `vsparticle` and `fsparticle` that show the game's soft
/// particles' fade (`sqr(clamp((sceneDepth − its depth) · particleSoftness,
/// 0, 1))`, the scene's depth from `texFBDepth`): the particle's color
/// times the fade, opaque.
const SOFT_VS: &str = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
attribute vec2 vTcIn;
attribute vec4 vColor;
varying vec4 vTint;
void main ()
{
    vTint = vColor + vec4(vTcIn, 0.0, 0.0) * 0.0;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
const SOFT_FS: &str = r#"
#define SHADER_TYPE 2
uniform float particleSoftness;
uniform vec3 pixelParams;
uniform vec3 clipParams;
uniform sampler2D texFBDepth;
varying vec4 vTint;
void main ()
{
    float scene = clipParams.x / (1.0 - texture2D(texFBDepth, gl_FragCoord.xy * pixelParams.xy).x * clipParams.z);
    float own = clipParams.x / (1.0 - gl_FragCoord.z * clipParams.z);
    float fade = clamp((scene - own) * particleSoftness, 0.0, 1.0);
    fade *= fade;
    gl_FragColor = vec4(vec3(particleSoftness > 0.0 ? fade : 1.0) * vTint.rgb, 1.0);
}
"#;

/// Soft particles (`docs/framebuffer-proposal.md`, step 4): a particle
/// standing half under the floor, drawn by an authored `fsparticle` that
/// shows the game's fade (`sqr(clamp((sceneDepth − its depth) ·
/// particleSoftness, 0, 1))`, the scene's depth from `texFBDepth`), is dark
/// where it meets the floor and white higher up: the frame makes the
/// framebuffer's copy for the particle alone (no water), and gives it the
/// batch's softness. Off (`soft_particles`), or without the targets'
/// copies, it fades nowhere.
#[test]
fn particles_fade_where_they_meet_the_floor() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.shaders.insert("vsparticle".into(), SOFT_VS.into());
    assets.shaders.insert("fsparticle".into(), SOFT_FS.into());
    let (mut scene, mut camera) = soft_foot_scene(&gpu, false);
    scene.area = AreaLight::default();
    scene.particles[0].softness = mg_render::particles::softness(2.0, 2.0, "Normal");
    camera.eye.z = 1.5;
    let dir = mg_testkit::scratch_dir("render-soft-particles");
    // The particle's middle column, from where it meets the (blue) floor
    // up: its grey pixels.
    let column = |img: &mg_image::Rgba| -> Vec<u8> {
        (0..64)
            .rev()
            .map(|y| img.pixel(32, y))
            .skip_while(|p| p[2] > p[0])
            .take_while(|p| p[0] == p[2])
            .map(|p| p[0])
            .collect()
    };
    for (soft, copies) in [(true, true), (false, true), (true, false)] {
        let img = soft_shot(&gpu, &assets, &scene, &camera, true, soft, copies);
        save(&img, &dir.join(format!("soft_{soft}_copies_{copies}.png")));
        let c = column(&img);
        let foot = c.first().copied().unwrap_or(255);
        let top = c.iter().copied().max().unwrap_or(0);
        eprintln!("soft {soft}, copies {copies}: foot {foot}, column {c:?}");
        assert_eq!(top, 255, "white high up: {c:?}");
        if soft && copies {
            assert!(foot < 128, "dark where it meets the floor: {foot}, {c:?}");
        } else {
            // (Its foot white; above it, the background's black.)
            assert!(foot == 255 && c.iter().all(|&r| r == 255 || r == 0), "no fade: {c:?}");
        }
    }
}

/// Moonglow's own particle shader (the Shaders switch off) fades a soft
/// particle where it meets what is behind it, as the game's does: the
/// white particle standing half under the blue floor shows the floor
/// through its foot, and is as it was higher up; with `soft_particles`
/// off, or without the targets' copies, it is solid to its foot.
#[test]
fn moonglow_s_own_particles_fade_where_they_meet_the_floor() {
    let Some(gpu) = gpu() else { return };
    let assets = clip_space_assets();
    let (mut scene, mut camera) = soft_foot_scene(&gpu, false);
    scene.particles[0].softness = mg_render::particles::softness(2.0, 2.0, "Normal");
    camera.eye.z = 1.5;
    let dir = mg_testkit::scratch_dir("render-own-soft-particles");
    let shot = |soft: bool, copies: bool| {
        let img = soft_shot(&gpu, &assets, &scene, &camera, false, soft, copies);
        save(&img, &dir.join(format!("soft_{soft}_copies_{copies}.png")));
        // The particle's middle column's red, bottom to top.
        (0..64).rev().map(|y| img.pixel(32, y)[0]).collect::<Vec<u8>>()
    };
    let (hard, soft) = (shot(false, true), shot(true, true));
    assert_eq!(shot(true, false), hard, "no copies: no fade");
    // Where it is white unfaded, faded it shows the floor's blue at its
    // foot (its red down by more than half), and is white higher up.
    let white: Vec<usize> = (0..64).filter(|&y| hard[y] == 255).collect();
    assert!(white.len() > 10, "{hard:?}");
    let foot = white[0];
    assert!(soft[foot] < 128, "faded at its foot: {soft:?} against {hard:?}");
    assert_eq!(soft[*white.last().unwrap()], 255, "white higher up: {soft:?}");
    assert!((0..64).all(|y| soft[y] <= hard[y]), "{soft:?} against {hard:?}");
}

fn soft_shot(
    gpu: &Gpu,
    assets: &TestAssets,
    scene: &Scene,
    camera: &Camera,
    game: bool,
    soft: bool,
    copies: bool,
) -> mg_image::Rgba {
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = game;
    r.soft_particles = soft;
    let img = if copies {
        r.render_image(gpu, assets, scene, camera, 64, 64)
    } else {
        let targets = mg_render::Targets::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1, 64, 64);
        r.render(
            gpu,
            assets,
            scene,
            camera,
            targets.render_view(),
            targets.resolve_view(),
            &targets.depth,
            (64, 64),
        );
        gpu.read_rgba(&targets.color)
    };
    assert_eq!(r.game_shader_failures(), &[]);
    if !game {
        assert_eq!(r.drawn.game, 0);
    }
    img
}

/// The soft particles' scene of
/// [`a_soft_particle_s_foot_reads_the_depth_where_the_client_does`]: a
/// particle, 2 m square, standing half under a floor seen aslant, white,
/// its fade 2 m deep (`particleSoftness` 0.5) so that it spans rows; and,
/// with `card`, a red card standing behind it turned 30 degrees about the
/// vertical, so that the depth behind it changes along a row too.
fn soft_foot_scene(gpu: &Gpu, card: bool) -> (Scene, Camera) {
    let camera = Camera {
        eye: Vec3::new(0.0, -6.0, 2.5),
        target: Vec3::new(0.0, 0.0, 0.3),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let floor = {
        let mut model = quad();
        if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
            m.textures[0] = Some("blue".into());
        }
        let model = Arc::new(GpuModel::new(gpu, Arc::new(model)));
        Instance::new(model, Mat4::from_scale(Vec3::new(10.0, 10.0, 1.0)))
    };
    let mut instances = vec![floor];
    if card {
        let mut c = standing_quad(gpu, "red", Vec3::ZERO, 1.5);
        c.transform = Mat4::from_translation(Vec3::new(0.0, 1.5, 0.3))
            * Mat4::from_rotation_z(30f32.to_radians())
            * c.transform;
        instances.push(c);
    }
    let v = |(x, z): (f32, f32)| mg_render::particles::ParticleVertex {
        pos: [x, 0.0, z],
        uv: [0.0, 0.0],
        color: [1.0, 1.0, 1.0, 1.0],
        softness: 0.0,
    };
    let scene = Scene {
        instances,
        particles: vec![mg_render::particles::ParticleBatch {
            texture: None,
            blend: mg_render::particles::ParticleBlend::Normal,
            render_order: 0,
            vertices: [
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (-1.0, -1.0),
                (1.0, 1.0),
                (-1.0, 1.0),
            ]
            .map(v)
            .to_vec(),
            tint: None,
            softness: mg_render::particles::softness(20.0, 20.0, "Normal"),
        }],
        background: [0.0, 0.0, 0.0],
        area: AreaLight { ambient: Vec3::splat(1.0), ..Default::default() },
        ..Default::default()
    };
    (scene, camera)
}

/// An authored `fsparticle` painting the depth behind a particle as
/// `texFBDepth` holds it, from 0.9 to 1, in 16 bits: red the high byte,
/// green the low, blue 1.
const DEPTH_FS: &str = r#"
#define SHADER_TYPE 2
uniform vec3 pixelParams;
uniform sampler2D texFBDepth;
varying vec4 vTint;
void main ()
{
    float d = texture2D(texFBDepth, gl_FragCoord.xy * pixelParams.xy).x;
    float q = floor(clamp((d - 0.9) * 10.0, 0.0, 1.0) * 65535.0 + 0.5) + vTint.r * 0.0;
    float hi = floor(q / 256.0);
    gl_FragColor = vec4(hi / 255.0, (q - hi * 256.0) / 255.0, 1.0, 1.0);
}
"#;

/// The soft particles read the depth behind them where the game client
/// does with as many samples a pixel (`framebuffer::client_depth_read`,
/// `docs/findings.md`, "A soft particle's foot"): with one sample, the
/// pixel's middle (the client's default, no anti-aliasing); with two,
/// four, eight and sixteen, the place of one of the client's samples, a
/// quarter, three-eighths and five-sixteenths of a row down (the client's
/// 16 reads as its 8). With the game's shaders, an authored
/// `fsparticle` paints the depth it reads over the floor and a card at a
/// slant ([`DEPTH_FS`]): each count's depths against one sample's, by
/// those depths' gradients, give where in the pixel they were read. With
/// Moonglow's own particles (the Shaders switch off), the fade at the
/// foot's middle column is one sample's moved down that much. Until
/// 2026-11-28 the copy took the first sample, three eighths of a row up;
/// then, for a day, the samples' mean, the middle.
#[test]
fn a_soft_particle_s_foot_reads_the_depth_where_the_client_does() {
    let Some(gpu) = gpu() else { return };
    let counts = sample_counts(&gpu);
    let mut assets = clip_space_assets();
    assets.shaders.insert("vsparticle".into(), SOFT_VS.into());
    assets.shaders.insert("fsparticle".into(), DEPTH_FS.into());
    let dir = mg_testkit::scratch_dir("render-soft-foot-read");
    const SIZE: u32 = 128;
    let draw = |scene: &Scene, camera: &Camera, samples: u32, game: bool, name: &str| {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        r.game_shaders = game;
        r.soft_particles = true;
        let img = r.render_image(&gpu, &assets, scene, camera, SIZE, SIZE);
        assert_eq!(r.game_shader_failures(), &[]);
        assert_eq!(r.drawn.game > 0, game, "{:?}", r.drawn);
        save(&img, &dir.join(format!("{name}_{samples}x.png")));
        img
    };
    // The game's shaders: where the depths were read.
    let (scene, camera) = soft_foot_scene(&gpu, true);
    let depths = |img: &mg_image::Rgba| -> std::collections::HashMap<(i32, i32), f64> {
        let mut out = std::collections::HashMap::new();
        for y in 0..SIZE {
            for x in 0..SIZE {
                let p = img.pixel(x, y);
                if p[2] == 255 {
                    let q = f64::from(p[0]) * 256.0 + f64::from(p[1]);
                    out.insert((x as i32, y as i32), q);
                }
            }
        }
        out
    };
    let middle = depths(&draw(&scene, &camera, 1, true, "depth"));
    assert!(middle.len() > 500, "{} pixels of the particle", middle.len());
    for &samples in counts.iter().filter(|&&n| n > 1) {
        let read = depths(&draw(&scene, &camera, samples, true, "depth"));
        // (Each pixel's difference by the one-sample picture's gradients
        // there, over pixels of one plane: least squares.)
        let (mut a, mut b, mut c, mut p, mut q, mut n) = (0f64, 0f64, 0f64, 0f64, 0f64, 0);
        for (&(x, y), &d0) in &middle {
            let at = |dx: i32, dy: i32| middle.get(&(x + dx, y + dy)).copied();
            let (Some(l), Some(r), Some(u), Some(w), Some(&d)) =
                (at(-1, 0), at(1, 0), at(0, -1), at(0, 1), read.get(&(x, y)))
            else {
                continue;
            };
            if ((r - d0) - (d0 - l)).abs() > 20.0 || ((w - d0) - (d0 - u)).abs() > 20.0 {
                continue;
            }
            let (gx, gy, v) = ((r - l) / 2.0, (w - u) / 2.0, d - d0);
            (a, b, c, p, q, n) =
                (a + gx * gx, b + gx * gy, c + gy * gy, p + gx * v, q + gy * v, n + 1);
        }
        assert!(n > 300, "{samples}x: {n} pixels of one plane");
        let det = a * c - b * b;
        let (dx, dy) = ((c * p - b * q) / det, (a * q - b * p) / det);
        let [ex, ey] = mg_render::framebuffer::client_depth_read(samples);
        eprintln!("{samples}x: read {dx:+.3} right, {dy:+.3} down; the client {ex:+.3}, {ey:+.3}");
        assert!(
            (dx - f64::from(ex)).abs() < 0.03 && (dy - f64::from(ey)).abs() < 0.03,
            "{samples}x: read at ({dx:.3}, {dy:.3}), the client's ({ex}, {ey})"
        );
    }
    // Moonglow's own particles: the fade's middle column, bottom to top,
    // over the floor beside it.
    let (scene, camera) = soft_foot_scene(&gpu, false);
    let column = |img: &mg_image::Rgba, x: u32| -> Vec<f32> {
        (0..SIZE).rev().map(|y| f32::from(img.pixel(x, y)[0])).collect()
    };
    let one = draw(&scene, &camera, 1, false, "own");
    let (mid, floor) = (column(&one, SIZE / 2), column(&one, 8));
    let foot = (0..SIZE as usize).find(|&y| mid[y] > floor[y] + 4.0).expect("the particle");
    let top = (foot..SIZE as usize).find(|&y| mid[y] >= 254.0).expect("the fade's end");
    assert!(top - foot >= 8, "the fade spans rows: {foot} to {top}");
    for &samples in counts.iter().filter(|&&n| n > 1) {
        let [_, down] = mg_render::framebuffer::client_depth_read(samples);
        let more = column(&draw(&scene, &camera, samples, false, "own"), SIZE / 2);
        // (Read lower: each row as the one-sample picture's `down` rows
        // lower, between two rows; the column runs bottom to top.)
        let moved = |k: usize| mid[k - 1] * down + mid[k] * (1.0 - down);
        let apart = (foot + 2..top - 1).map(|k| (more[k] - moved(k)).abs()).fold(0f32, f32::max);
        let still = (foot + 2..top - 1).map(|k| (more[k] - mid[k]).abs()).fold(0f32, f32::max);
        eprintln!("own, {samples}x: {apart:.1} of 255 from one sample's moved, {still:.1} unmoved");
        assert!(apart <= 4.0 && still > apart, "{samples}x: {apart} from moved, {still} unmoved");
    }
}

/// [`quad`] as a mesh that only casts shadows (`render 0`, `shadow 1`).
fn shadow_plate() -> Model {
    let mut m = quad();
    if let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind {
        mesh.render = false;
        mesh.shadow = true;
    }
    m
}

/// The sun's shadows: a plate that only casts (`render 0`, `shadow 1`)
/// a metre over a ground that receives, the sun straight above, seen
/// from straight above (where the game's shadow plane fades nothing): the
/// ground under the plate darkened by the opacity (black laid over it so
/// opaque), the ground beside it not; none without shadows, nor on a
/// ground that doesn't receive them; with one sample a pixel and four,
/// Moonglow's shader and (with the game installed) the game's.
#[test]
fn shadows_darken_what_receives_them_by_the_opacity() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::output_dir("render");
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    assert!(plate.meshes.is_empty() && plate.shadow_only.len() == 1);
    let scene = |receives: bool, shadows: Option<f32>| Scene {
        instances: vec![
            Instance {
                receives_shadows: receives,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.5),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.0, 0.0, 1.0),
                ),
            ),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: shadows.map(|opacity| mg_render::SunShadows { opacity, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let game = mg_testkit::nwn_root().and_then(|root| {
        mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).ok()
    });
    if game.is_none() {
        assert!(
            !mg_testkit::corpus_required(),
            "MOONGLOW_REQUIRE_CORPUS is set but no game install was found"
        );
    }
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    // (Fast, the shadow map, and High, the stencil volumes, alike.)
    for (samples, volumes) in [(1, false), (4, false), (1, true), (4, true)] {
        for shaders in [false, true] {
            let assets: &dyn mg_render::Assets = match (&game, shaders) {
                (Some(rm), true) => rm,
                (None, true) => continue,
                _ => &NoAssets,
            };
            let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
            r.game_shaders = shaders;
            r.shadow_volumes = volumes;
            let mut draw = |s: &Scene| r.render_image(&gpu, assets, s, &camera, 64, 64);
            let bare = draw(&scene(true, None));
            let half = draw(&scene(true, Some(0.5)));
            let whole = draw(&scene(true, Some(1.0)));
            let elsewhere = draw(&scene(false, Some(0.5)));
            // (With the switch on, the ground by the game's programs.)
            assert_eq!(r.drawn.game > 0, shaders, "{samples} samples");
            save(&half, &dir.join(format!("shadows_{samples}_{shaders}_{volumes}.png")));
            // (The plate's shadow is the middle of the picture; the ground
            // reaches past it.)
            let (under, beside) = ((32, 32), (32, 6));
            let lit = grey(bare.pixel(under.0, under.1));
            assert!(lit > 40.0, "the ground is lit: {lit}");
            let at = |img: &mg_image::Rgba, (x, y): (u32, u32)| grey(img.pixel(x, y));
            let context = format!("{samples} samples, game shaders {shaders}, volumes {volumes}");
            assert!(
                (at(&half, under) - lit * 0.5).abs() <= 2.0,
                "{context}: {} of {lit}",
                at(&half, under)
            );
            assert!(at(&whole, under) <= 1.0, "{context}: {}", at(&whole, under));
            assert!((at(&half, beside) - at(&bare, beside)).abs() <= 1.0, "{context}: beside");
            assert!((at(&elsewhere, under) - lit).abs() <= 1.0, "{context}: not received");
        }
    }
}

/// Grass and a see-through receiver (a tile's leaves, its decals) are
/// darkened by the sun's shadows as the client darkens them: their solid
/// part, drawn before the shadows are laid, and their soft part, drawn
/// after them and darkened by their mask, alike by the opacity. Under the
/// plate of [`shadows_darken_what_receives_them_by_the_opacity`] lie a
/// black ground that receives, a strip of solid texels (alpha 250) and a
/// strip of soft ones (alpha 128), each reaching from the shadow into the
/// sun (the plate south of the middle, so that no mirror of the picture
/// keeps them in the shadow); for grass and for a receiver, Fast and High, Moonglow's shader
/// and the game's programs (authored: they write the texture's alpha).
/// Before, the strips were as bright in the shadow as in the sun.
#[test]
fn grass_and_see_through_receivers_are_darkened_in_the_shadow() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::output_dir("render");
    let mut assets = TestAssets::default();
    let solid = |assets: &mut TestAssets, name: &str, rgba: [u8; 4], alpha: bool| {
        let t = mg_image::Rgba { width: 4, height: 4, data: rgba.repeat(16) }.into_texture(alpha);
        assets.textures.insert(name.into(), t);
    };
    solid(&mut assets, "black", [0, 0, 0, 255], false);
    solid(&mut assets, "firm", [200, 200, 200, 250], true);
    solid(&mut assets, "soft", [200, 200, 200, 128], true);
    // (The stock pairs, writing the texture's alpha: the grass's and a
    // mesh's.)
    let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_proj;
attribute vec4 vPos;
attribute vec2 vTcIn;
varying vec2 vUv;
void main ()
{
    vUv = vTcIn;
    gl_Position = m_proj * (m_mv * vPos);
}
"#;
    let fs = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
varying vec2 vUv;
void main ()
{
    gl_FragColor = texture2D(texUnit0, vUv);
}
"#;
    for (v, f) in [("vslit", "fslit"), ("vsgrass", "fsgrass")] {
        assets.shaders.insert(v.into(), vs.into());
        assets.shaders.insert(f.into(), fs.into());
    }
    let model = |bitmap: &str| {
        let mut m = quad();
        let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
        mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        mesh.source_uv = vec![0, 1, 2, 3];
        mesh.textures[0] = Some(bitmap.into());
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let (ground, firm, soft) = (model("black"), model("firm"), model("soft"));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    // A strip 8 m by 1 m along x, 5 cm over the ground, its middle at `y`.
    let strip = |y: f32| {
        Mat4::from_translation(Vec3::new(0.0, y, 0.05)) * Mat4::from_scale(Vec3::new(4.0, 0.5, 1.0))
    };
    let scene = |grass: bool, shadows: Option<f32>| {
        let receiver = |model: &Arc<GpuModel>, y: f32| Instance {
            grass,
            receives_shadows: !grass,
            ..Instance::new(model.clone(), strip(y))
        };
        Scene {
            instances: vec![
                Instance {
                    receives_shadows: true,
                    ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
                },
                receiver(&firm, -1.9),
                receiver(&soft, -0.6),
                Instance::new(
                    plate.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::new(1.25, 1.25, 1.0),
                        glam::Quat::IDENTITY,
                        Vec3::new(0.0, -1.25, 1.0),
                    ),
                ),
            ],
            area: AreaLight { ambient: Vec3::splat(1.0), diffuse: Vec3::ZERO, direction: Vec3::Z },
            shadows: shadows.map(|opacity| mg_render::SunShadows { opacity, fade_limit: 45.0 }),
            ..Default::default()
        }
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // (About 6.3 pixels a meter: the plate's shadow from the middle row
    // down 16 rows, 8 columns each way; the strips 4 and 12 rows below the
    // middle, both in it, the rows that mirror them in the sun: a mask
    // read with its rows from the bottom would leave them lit.)
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let (firm_px, soft_px) = (44, 36);
    let (shade_x, sun_x) = (32, 52);
    // (Each count Anti-aliasing offers: with one, no resolve.)
    for samples in sample_counts(&gpu) {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        assert_eq!(r.sample_count(), samples);
        for grass in [false, true] {
            for volumes in [false, true] {
                for shaders in [false, true] {
                    (r.game_shaders, r.shadow_volumes) = (shaders, volumes);
                    let bare = r.render_image(&gpu, &assets, &scene(grass, None), &camera, 64, 64);
                    let half =
                        r.render_image(&gpu, &assets, &scene(grass, Some(0.5)), &camera, 64, 64);
                    assert_eq!(r.game_shader_failures(), &[]);
                    assert_eq!(r.drawn.game > 0, shaders, "{:?}", r.drawn);
                    let context = format!(
                        "grass {grass}, {samples} samples, volumes {volumes}, shaders {shaders}"
                    );
                    let name =
                        format!("see_through_shadows_{grass}_{samples}_{volumes}_{shaders}.png");
                    save(&half, &dir.join(name));
                    for (what, y) in [("solid", firm_px), ("soft", soft_px)] {
                        let lit = grey(bare.pixel(shade_x, y));
                        let (shaded, sunny) =
                            (grey(half.pixel(shade_x, y)), grey(half.pixel(sun_x, y)));
                        assert!(lit > 40.0, "{context}: the {what} strip is drawn: {lit}");
                        assert!(
                            (sunny - grey(bare.pixel(sun_x, y))).abs() <= 1.0,
                            "{context}: {what}"
                        );
                        assert!(
                            (shaded - lit * 0.5).abs() <= 3.0,
                            "{context}: the {what} strip in the shadow: {shaded} of {lit} ({sunny} in the sun)"
                        );
                    }
                }
            }
        }
    }
}

/// A scene of many instances (its sun's shadows planned on a thread of
/// their own, beside its draws): a ground of 8 by 8 tiles under the plate
/// of [`shadows_darken_what_receives_them_by_the_opacity`] is darkened under
/// it by the opacity, and beside it not; where nothing casts them (no
/// shadows after all, what would receive them drawn among the rest) the
/// picture is the one without shadows, to the bit.
#[test]
fn the_shadows_of_a_scene_of_many_instances_are_planned_beside_its_draws() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |casts: bool, shadows: Option<f32>| {
        let mut instances: Vec<Instance> = (0..64)
            .map(|i| {
                let at =
                    Vec3::new((i % 8) as f32 * 1.25 - 4.375, (i / 8) as f32 * 1.25 - 4.375, 0.0);
                let tile = Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.625),
                    glam::Quat::IDENTITY,
                    at,
                );
                Instance { receives_shadows: true, ..Instance::new(ground.clone(), tile) }
            })
            .collect();
        if casts {
            instances.push(Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.5),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.0, 0.0, 1.0),
                ),
            ));
        }
        Scene {
            instances,
            area: AreaLight {
                ambient: Vec3::splat(0.2),
                diffuse: Vec3::splat(0.6),
                direction: Vec3::Z,
            },
            shadows: shadows.map(|opacity| mg_render::SunShadows { opacity, fade_limit: 45.0 }),
            ..Default::default()
        }
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut draw = |s: &Scene| r.render_image(&gpu, &NoAssets, s, &camera, 64, 64);
    let bare = draw(&scene(true, None));
    let half = draw(&scene(true, Some(0.5)));
    let (under, beside) = ((32, 32), (32, 6));
    let lit = grey(bare.pixel(under.0, under.1));
    assert!(lit > 40.0, "the ground is lit: {lit}");
    let shadowed = grey(half.pixel(under.0, under.1));
    assert!((shadowed - lit * 0.5).abs() <= 2.0, "{shadowed} of {lit}");
    assert!(
        (grey(half.pixel(beside.0, beside.1)) - grey(bare.pixel(beside.0, beside.1))).abs() <= 1.0
    );
    let uncast = draw(&scene(false, Some(0.5)));
    assert_eq!(uncast.data, draw(&scene(false, None)).data, "no shadows after all");
}

/// A face casts the sun's shadow from its front only, as the client's
/// (`docs/findings.md`, "A face casts the sun's shadow from its front
/// only": a single wall with its back to a low sun casts nothing): the
/// plate of [`shadows_darken_what_receives_them_by_the_opacity`] a metre
/// over the ground, its front up to the sun, darkens the ground under it;
/// turned over, its back to the sun, it darkens nothing; Fast (the
/// shadow map) and High (the volumes) alike.
#[test]
fn a_face_casts_the_sun_s_shadow_from_its_front_only() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |turned: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.5),
                    if turned {
                        glam::Quat::from_rotation_x(std::f32::consts::PI)
                    } else {
                        glam::Quat::IDENTITY
                    },
                    Vec3::new(0.0, 0.0, 1.0),
                ),
            ),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::new(0.1, 0.05, 1.0).normalize(),
        },
        shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.shadow_volumes = volumes;
        let mut draw = |s: &Scene| r.render_image(&gpu, &NoAssets, s, &camera, 64, 64);
        let (front, back) = (draw(&scene(false)), draw(&scene(true)));
        let (under, beside) = ((32, 32), (32, 6));
        let lit = grey(front.pixel(beside.0, beside.1));
        let (f, b) = (grey(front.pixel(under.0, under.1)), grey(back.pixel(under.0, under.1)));
        assert!((f - lit * 0.5).abs() <= 2.0, "volumes {volumes}: its front: {f} of {lit}");
        assert!((b - lit).abs() <= 1.0, "volumes {volumes}: its back: {b} of {lit}");
    }
}

/// A mesh left out of the picture (a tile's roof with Fade Geometry on:
/// [`mg_render::scene::MeshOverride::hidden`]) still casts its shadow, as
/// the game's faded roofs do: a red roof a metre over the ground, hidden,
/// isn't drawn, and its shadow darkens the ground under it as a roof that
/// is drawn darkens what is beside it.
#[test]
fn a_mesh_left_out_by_fade_geometry_still_casts_its_shadow() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let mut roof = quad();
    if let NodeKind::Mesh(mesh) = &mut roof.nodes[1].kind {
        mesh.shadow = true;
        mesh.diffuse = [1.0, 0.0, 0.0];
        mesh.ambient = [1.0, 0.0, 0.0];
    }
    let roof = Arc::new(GpuModel::new(&gpu, Arc::new(roof)));
    let mut hidden = mg_render::scene::MeshState::new(&roof);
    hidden.meshes[0].hidden = true;
    let hidden = Arc::new(hidden);
    let scene = |state: Option<Arc<mg_render::scene::MeshState>>, shadows: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance {
                state,
                ..Instance::new(
                    roof.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(0.5),
                        glam::Quat::IDENTITY,
                        Vec3::new(0.0, 0.0, 1.0),
                    ),
                )
            },
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: shadows.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.shadow_volumes = volumes;
        let mut draw = |s: &Scene| r.render_image(&gpu, &NoAssets, s, &camera, 64, 64);
        let (shown, faded) = (draw(&scene(None, true)), draw(&scene(Some(hidden.clone()), true)));
        let bare = draw(&scene(Some(hidden.clone()), false));
        let under = (32, 32);
        let p = shown.pixel(under.0, under.1);
        assert!(p[0] > 2 * p[1].max(1), "the roof drawn, red: {p:?}");
        let (lit, dark) = (grey(bare.pixel(under.0, under.1)), faded.pixel(under.0, under.1));
        assert!(lit > 40.0, "{lit}");
        assert!(dark[0] < dark[1] + 10, "volumes {volumes}: the roof not drawn: {dark:?}");
        assert!(
            (grey(dark) - lit * 0.5).abs() <= 2.0,
            "volumes {volumes}: its shadow: {dark:?} of {lit}"
        );
    }
}

/// A material that samples the framebuffer (its MTR's `sample_framebuffer
/// 2`, as The Domains of Dread's flow materials, whose programs read
/// nothing of it) is drawn late, after the framebuffer's copy and after
/// the shadows, as the engine draws it: [`shadows_darken_what_receives_them_by_the_opacity`]'s
/// ground of such a material is not darkened under the plate, with the
/// game's shaders and the targets' copies; drawn without the copies
/// (`Renderer::render`), or by Moonglow's own shader, as before. The
/// pictures: `target/test-output/render/late_*.png`.
#[test]
fn a_material_that_samples_the_framebuffer_is_drawn_after_the_shadows() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let game = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let dir = mg_testkit::output_dir("render");
    let mut assets = WithGameShaders { own: TestAssets::default(), game: &game };
    assets.own.solid("mgflat", [200, 200, 200, 255]);
    let mtr = |s: &str| mg_image::mtr::Mtr::parse(s.as_bytes());
    assets.own.materials.insert("mgflow".into(), mtr("texture0 mgflat\nsample_framebuffer 2\n"));
    assets.own.materials.insert("mgplain".into(), mtr("texture0 mgflat\n"));
    let ground = |material: &str| {
        let mut m = quad();
        if let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind {
            mesh.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            mesh.material = Some(material.into());
        }
        Arc::new(GpuModel::new(&gpu, Arc::new(m)))
    };
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |ground: &Arc<GpuModel>| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.5),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.0, 0.0, 1.0),
                ),
            ),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 1.0, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let (under, beside) = ((32, 32), (32, 6));
    for samples in [1, 4] {
        for (shaders, copies) in [(true, true), (true, false), (false, true)] {
            for material in ["mgflow", "mgplain"] {
                // (A renderer of the case's own: a failure, and what is
                // kept from a frame, are of this case alone.)
                let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
                r.game_shaders = shaders;
                let targets =
                    mg_render::Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples, 64, 64);
                let s = scene(&ground(material));
                if copies {
                    r.render_targets(&gpu, &assets, &s, &camera, &targets);
                } else {
                    let (view, resolve) = (targets.render_view(), targets.resolve_view());
                    r.render(&gpu, &assets, &s, &camera, view, resolve, &targets.depth, (64, 64));
                }
                let img = gpu.read_rgba(&targets.color);
                assert_eq!(r.game_shader_failures(), &[]);
                assert_eq!(r.drawn.game > 0, shaders, "{:?}", r.drawn);
                let name = format!("late_{material}_{samples}_{shaders}_{copies}.png");
                save(&img, &dir.join(name));
                let (lit, shaded) =
                    (grey(img.pixel(beside.0, beside.1)), grey(img.pixel(under.0, under.1)));
                let context =
                    format!("{material}, {samples} samples, shaders {shaders}, copies {copies}");
                assert!(lit > 40.0, "{context}: the ground is lit: {lit}");
                if material == "mgflow" && shaders && copies {
                    assert!((shaded - lit).abs() <= 2.0, "{context}: no shadow: {shaded} of {lit}");
                } else {
                    assert!(shaded <= 1.0, "{context}: in the shadow: {shaded}");
                }
            }
        }
    }
}

/// A square carried by a single moving bone, visible or casting only.
fn skinned_plate(gpu: &Gpu, shadow_only: bool) -> Arc<GpuModel> {
    let mesh = Mesh {
        diffuse: [1.0; 3],
        ambient: [1.0; 3],
        render: !shadow_only,
        shadow: shadow_only,
        vertices: vec![[-0.5, -0.5, 1.0], [0.5, -0.5, 1.0], [0.5, 0.5, 1.0], [-0.5, 0.5, 1.0]],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        uvs: [vec![[0.0, 0.0]; 4], vec![], vec![], vec![]],
        faces: vec![
            Face { vertices: [0, 1, 2], material: 0 },
            Face { vertices: [0, 2, 3], material: 0 },
        ],
        source: vec![0, 1, 2, 3],
        extra: mg_mdl::MeshExtra::Skin(mg_mdl::Skin {
            bones: vec![1],
            weights: vec![[(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; 4],
            inverse_bind: Vec::new(),
            named: None,
        }),
        ..Default::default()
    };
    let mut root = Node::new("plate", NodeKind::Dummy);
    root.children = vec![1, 2];
    let mut bone = Node::new("bone", NodeKind::Dummy);
    bone.parent = Some(0);
    let mut skin = Node::new("skin", NodeKind::Mesh(Box::new(mesh)));
    skin.parent = Some(0);
    let model = Model {
        name: "plate".into(),
        animation_scale: 1.0,
        nodes: vec![root, bone, skin],
        ..Default::default()
    };
    Arc::new(GpuModel::new(gpu, Arc::new(model)))
}

/// An idle creature's lights are chosen once: a skinned mesh whose bone
/// sways a little from frame to frame takes the lights chosen for it in
/// the first (its posed box's own ball, of its box every frame, had them
/// chosen anew every frame), and one taken far off has them chosen anew.
#[test]
fn a_mesh_a_skin_sways_takes_its_lights_as_chosen() {
    let Some(gpu) = gpu() else { return };
    let plate = skinned_plate(&gpu, false);
    assert!(plate.meshes.first().is_some_and(|m| m.skin.is_some()));
    let scene = |bone: Mat4| Scene {
        instances: vec![Instance {
            pose: Some(Arc::new(vec![Mat4::IDENTITY, bone, Mat4::IDENTITY])),
            ..Instance::new(plate.clone(), Mat4::IDENTITY)
        }],
        lights: vec![mg_render::PointLight {
            position: Vec3::new(0.0, 0.0, 3.0),
            color: Vec3::ONE,
            cutoff: 10.0,
            ambient_only: false,
            priority: 1,
            casts_shadows: false,
            shadow_lift: 0.0,
            shadow_radius: 10.0,
            object: None,
        }],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(&gpu, format, 1);
    let targets = mg_render::Targets::new(&gpu, format, 1, 32, 32);
    let mut chosen = Vec::new();
    for frame in 0..8 {
        // (A sway: a degree about the plate's middle and a centimeter
        // over.)
        let sway = frame as f32 / 8.0;
        let bone = Mat4::from_translation(Vec3::new(0.01 * sway, 0.0, 1.0))
            * Mat4::from_rotation_y(sway.to_radians())
            * Mat4::from_translation(Vec3::new(0.0, 0.0, -1.0));
        r.render_targets(&gpu, &NoAssets, &scene(bone), &camera, &targets);
        assert_eq!(r.drawn.meshes, 1);
        chosen.push(r.drawn.lights_chosen);
    }
    assert_eq!(chosen, [1, 0, 0, 0, 0, 0, 0, 0], "chosen once");
    let away = scene(Mat4::from_translation(Vec3::X * 3.0));
    r.render_targets(&gpu, &NoAssets, &away, &camera, &targets);
    assert_eq!(r.drawn.lights_chosen, 1, "carried 3 m away: chosen anew");
}

/// A mesh its node carries about (a creature's part hung from a node of
/// its body, an idle swaying it) takes its lights as chosen once it has
/// moved, as a skinned one does: its own ball, of a new place every
/// frame, had them chosen anew every frame (nearly every mesh of 300
/// creatures, the animated objects proposal's M3), whether a pose moves it
/// or its instance's place does (a part hung from a node). One that stands
/// still keeps its own ball, and a tile its node carries is chosen for as
/// before; and the picture after the frames is the picture a renderer
/// draws of the last one at once.
#[test]
fn a_mesh_its_node_carries_takes_its_lights_as_chosen() {
    let Some(gpu) = gpu() else { return };
    let plate = {
        let mut root = Node::new("plate", NodeKind::Dummy);
        root.children = vec![1];
        let mesh = Mesh {
            diffuse: [1.0; 3],
            ambient: [1.0; 3],
            render: true,
            vertices: vec![[-0.5, -0.5, 1.0], [0.5, -0.5, 1.0], [0.5, 0.5, 1.0], [-0.5, 0.5, 1.0]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: [vec![[0.0, 0.0]; 4], vec![], vec![], vec![]],
            faces: vec![
                Face { vertices: [0, 1, 2], material: 0 },
                Face { vertices: [0, 2, 3], material: 0 },
            ],
            source: vec![0, 1, 2, 3],
            ..Default::default()
        };
        let mut part = Node::new("part", NodeKind::Mesh(Box::new(mesh)));
        part.parent = Some(0);
        let model = Model {
            name: "plate".into(),
            animation_scale: 1.0,
            nodes: vec![root, part],
            ..Default::default()
        };
        Arc::new(GpuModel::new(&gpu, Arc::new(model)))
    };
    let light = |z: f32, priority: u32| mg_render::PointLight {
        position: Vec3::new(0.0, 0.0, z),
        color: Vec3::ONE,
        cutoff: 20.0,
        ambient_only: false,
        priority,
        casts_shadows: false,
        shadow_lift: 0.0,
        shadow_radius: 10.0,
        object: None,
    };
    let scene = |part: Mat4, tile: bool| Scene {
        instances: vec![Instance {
            pose: Some(Arc::new(vec![Mat4::IDENTITY, part])),
            tile,
            ..Instance::new(plate.clone(), Mat4::IDENTITY)
        }],
        lights: vec![light(3.0, 1), light(7.0, 2)],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let targets = mg_render::Targets::new(&gpu, format, 1, 32, 32);
    // (A sway: a centimeter over and a degree about the plate's middle.)
    let sway = |frame: usize| {
        let f = frame as f32 / 8.0;
        Mat4::from_translation(Vec3::new(0.01 * f, 0.0, 0.0))
            * Mat4::from_rotation_y(f.to_radians())
    };
    let frames = |r: &mut Renderer, still: bool, tile: bool| -> Vec<usize> {
        (0..8)
            .map(|frame| {
                let part = if still { Mat4::IDENTITY } else { sway(frame) };
                r.render_targets(&gpu, &NoAssets, &scene(part, tile), &camera, &targets);
                assert_eq!(r.drawn.meshes, 1);
                r.drawn.lights_chosen
            })
            .collect()
    };
    let mut r = Renderer::new(&gpu, format, 1);
    let carried = frames(&mut r, false, false);
    assert_eq!(carried, [1, 1, 0, 0, 0, 0, 0, 0], "once at first, once by its coarse ball");
    let after = gpu.read_rgba(&targets.color);
    let mut fresh = Renderer::new(&gpu, format, 1);
    fresh.render_targets(&gpu, &NoAssets, &scene(sway(7), false), &camera, &targets);
    let at_once = gpu.read_rgba(&targets.color);
    assert!(after.data.iter().any(|&b| b > 0), "something drawn");
    assert!(after.data == at_once.data, "the picture after the frames is drawn at once");
    let mut r = Renderer::new(&gpu, format, 1);
    assert_eq!(frames(&mut r, true, false), [1, 0, 0, 0, 0, 0, 0, 0], "still: its own ball");
    let mut r = Renderer::new(&gpu, format, 1);
    assert_eq!(frames(&mut r, false, true), [1; 8], "a tile: chosen for its own ball");
    // A part hung from a node of a body: no pose of its own, carried by
    // its instance's place.
    let mut r = Renderer::new(&gpu, format, 1);
    let hung = (0..8).map(|frame| {
        let s = Scene {
            instances: vec![Instance::new(plate.clone(), sway(frame))],
            ..scene(Mat4::IDENTITY, false)
        };
        r.render_targets(&gpu, &NoAssets, &s, &camera, &targets);
        r.drawn.lights_chosen
    });
    assert_eq!(hung.collect::<Vec<_>>(), [1, 1, 0, 0, 0, 0, 0, 0], "carried by its place");
    // An object put in ahead of a still one: the meshes' places shift, and
    // the one that comes to a place another had is taken for moving for a
    // frame (its coarse ball's choice, made for its own ball), then known
    // by its own; the picture is a fresh renderer's.
    let mut r = Renderer::new(&gpu, format, 1);
    let still = scene(Mat4::IDENTITY, false);
    let two = Scene {
        instances: [Instance::new(plate.clone(), Mat4::from_translation(Vec3::X * 0.3))]
            .into_iter()
            .chain(still.instances.iter().cloned())
            .collect(),
        ..scene(Mat4::IDENTITY, false)
    };
    let shifted: Vec<usize> = [&still, &still, &two, &two, &two]
        .iter()
        .map(|s| {
            r.render_targets(&gpu, &NoAssets, s, &camera, &targets);
            r.drawn.lights_chosen
        })
        .collect();
    assert_eq!(shifted, [1, 0, 1, 1, 0], "the new one by its coarse ball once, then its own");
    let after = gpu.read_rgba(&targets.color);
    let mut fresh = Renderer::new(&gpu, format, 1);
    fresh.render_targets(&gpu, &NoAssets, &two, &camera, &targets);
    assert!(after.data == gpu.read_rgba(&targets.color).data, "the picture as drawn at once");
}

/// Creature shadows: a skinned plate that only casts, a metre over a
/// ground that receives, its one bone posed 3 m east: its shadow falls
/// where the bone has taken it (as it is drawn), not where it was bound;
/// and none where the instance doesn't cast.
#[test]
fn a_skinned_mesh_casts_as_its_bones_pose_it() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = skinned_plate(&gpu, true);
    assert!(plate.shadow_only.first().is_some_and(|m| m.skin.is_some()));
    let pose = Arc::new(vec![
        Mat4::IDENTITY,
        Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)),
        Mat4::IDENTITY,
    ]);
    let scene = |casts: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
            },
            Instance {
                pose: Some(pose.clone()),
                casts_shadows: casts,
                ..Instance::new(plate.clone(), Mat4::IDENTITY)
            },
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 1.0, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let cast = r.render_image(&gpu, &NoAssets, &scene(true), &camera, 64, 64);
    let none = r.render_image(&gpu, &NoAssets, &scene(false), &camera, 64, 64);
    save(&cast, &mg_testkit::output_dir("render").join("shadows_skinned.png"));
    // (3 m east: 19 pixels right of the middle, 12 m up seeing 10 m across.)
    let (posed, bound) = ((51, 32), (32, 32));
    let lit = grey(none.pixel(posed.0, posed.1));
    assert!(lit > 40.0, "{lit}");
    assert!(grey(cast.pixel(posed.0, posed.1)) <= 1.0, "{:?}", cast.pixel(posed.0, posed.1));
    assert!((grey(cast.pixel(bound.0, bound.1)) - grey(none.pixel(bound.0, bound.1))).abs() <= 1.0);
}

/// A lamp's shadow between two corners of the client's fan (bearing 180 from
/// the lamp) ends 12.53 m out for the placeable light (shadow radius 15,
/// cast from 6.87 m up), in the shader's own copy of the fall: a plate 1 m
/// up throws its shadow over 10.9 to 13.3 m, nothing at 12.6 m, under 0.02
/// at 12.3 m and 0.073 at 11.5 m, where the straight distance gives 0.049,
/// 0.069 and 0.122. (Numbers of the client's plane, not of
/// `mg_render::light_shadow_fall`, whose own test is
/// `a_light_s_shadow_ends_sooner_between_the_fan_s_corners`.)
#[test]
fn a_lamp_s_shadow_ends_between_the_fan_s_corners() {
    let Some(gpu) = gpu() else {
        eprintln!("skipped: no adapter");
        return;
    };
    let adapter = mg_render::headless_adapter().expect("the device's adapter").get_info();
    eprintln!("adapter: {} ({:?}, {:?})", adapter.name, adapter.backend, adapter.device_type);
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    // (The lamp 12 m east of the middle, its shadow's far end about it.)
    let scene = |shadows: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
            },
            Instance {
                casts_light_shadows: true,
                ..Instance::new(plate.clone(), Mat4::from_translation(Vec3::new(1.66, 0.0, 1.0)))
            },
        ],
        lights: vec![
            mg_render::PointLight::new(Vec3::new(12.0, 0.0, 3.87), Vec3::ONE, 10.0, false, 4)
                .casting(true, 10.0, 3.0, 15.0),
        ],
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        light_shadows: shadows.then_some(mg_render::SunShadows { opacity: 1.0, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(-0.3, -0.01, 8.0),
        target: Vec3::new(-0.3, 0.0, 0.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let size = 256;
    let to_screen = camera.projection(1.0) * camera.view();
    let pixel = |d: f32| {
        let c = to_screen * Vec3::new(12.0 - d, 0.0, 0.0).extend(1.0);
        let at = |v: f32| ((v + 1.0) * 0.5 * size as f32) as u32;
        (at(c.x / c.w), at(-c.y / c.w))
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let mut failed = Vec::new();
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.shadow_volumes = volumes;
        let mut draw = |s: &Scene| r.render_image(&gpu, &NoAssets, s, &camera, size, size);
        let (cast, off) = (draw(&scene(true)), draw(&scene(false)));
        let name = format!("shadows_light_far_end{}.png", if volumes { "_high" } else { "" });
        save(&cast, &mg_testkit::output_dir("render").join(name));
        let dark = |d: f32| {
            let (x, y) = pixel(d);
            let lit = grey(off.pixel(x, y));
            assert!(lit > 180.0, "{d} m: {lit}, too dark to read by");
            1.0 - grey(cast.pixel(x, y)) / lit
        };
        let [near, last, past] = [11.5, 12.3, 12.6].map(dark);
        let context = format!(
            "volumes {volumes}: {near:.4} at 11.5 m, {last:.4} at 12.3 m, {past:.4} at 12.6 m"
        );
        eprintln!("{context}");
        if (near - 0.073).abs() >= 0.015 || last >= 0.02 || past != 0.0 {
            failed.push(context);
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("; "));
}

/// Light shadows: a plate that casts (as a creature does) a metre over a
/// ground that receives, a lamp that casts shadows 3 m to its west and 2 m
/// up (lifted 2 m more, shadow radius 10): the plate's shadow falls east
/// of it, away from the lamp, as dark as the opacity times the lamp's fall
/// there (`mg_render::light_shadow_fall`), as dark under a bright sun as
/// in the dark, as the client's (`batch6_lamp_shadow_levels`); none
/// without the lights' shadows, nor from a light that casts none.
#[test]
fn a_creature_s_shadow_falls_away_from_its_light() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let lamp = |casts: bool| {
        mg_render::PointLight::new(Vec3::new(-3.0, 0.0, 2.0), Vec3::ONE, 10.0, false, 4)
            .casting(casts, 10.0, 2.0, 10.0)
    };
    let scene = |shadows: bool, casts: bool, sun: f32| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
            },
            Instance {
                casts_light_shadows: true,
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(0.5),
                        glam::Quat::IDENTITY,
                        Vec3::new(0.0, 0.0, 1.0),
                    ),
                )
            },
        ],
        lights: vec![lamp(casts)],
        area: AreaLight {
            ambient: Vec3::splat(0.2 * sun),
            diffuse: Vec3::splat(0.6 * sun),
            direction: Vec3::Z,
        },
        light_shadows: shadows.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    // (Fast, the lights' maps, and High, their stencil volumes, alike.)
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.shadow_volumes = volumes;
        let mut draw = |s: &Scene| r.render_image(&gpu, &NoAssets, s, &camera, 64, 64);
        let (cast, off, unflagged) = (
            draw(&scene(true, true, 0.02)),
            draw(&scene(false, true, 0.02)),
            draw(&scene(true, false, 0.02)),
        );
        let (sunlit, sunlit_off) = (draw(&scene(true, true, 1.0)), draw(&scene(false, true, 1.0)));
        let name = format!("shadows_light{}.png", if volumes { "_high" } else { "" });
        save(&cast, &mg_testkit::output_dir("render").join(name));
        // From 4 m up and 3 m west, the plate (a metre across, 1 m up)
        // throws its shadow from 0.33 m to 1.67 m east of its middle; at
        // 6.3 pixels a meter, the pixel 3 east of the middle is in it, the
        // one 3 west lit.
        let (east, west) = ((35, 32), (29, 32));
        let lit = grey(off.pixel(east.0, east.1));
        assert!(lit > 40.0, "{lit}");
        let at = |img: &mg_image::Rgba, (x, y): (u32, u32)| grey(img.pixel(x, y));
        let context = format!("volumes {volumes}");
        // (The pixel 3 east of the middle is 0.48 m east of it: 3.48 m
        // from the lamp along the ground, under its source 4 m up.)
        let fall = mg_render::light_shadow_fall(
            Vec3::new(-3.0, 0.0, 4.0),
            10.0,
            Vec3::new(3.0 / 6.3, 0.0, 0.0),
        );
        assert!((fall - 0.569).abs() < 0.01, "{fall}");
        let dark = 1.0 - at(&cast, east) / lit;
        assert!((dark - 0.5 * fall).abs() <= 0.03, "{context}: darker by {dark}");
        assert!((at(&cast, west) - at(&off, west)).abs() <= 1.0, "{context}: west");
        assert!((at(&unflagged, east) - lit).abs() <= 1.0, "{context}: a light that casts none");
        // (Under a bright sun the shadow is as dark.)
        let sunlit_dark = 1.0 - at(&sunlit, east) / at(&sunlit_off, east);
        eprintln!("{context}: the shadow darkens by {dark:.3}, in the sun {sunlit_dark:.3}");
        assert!((sunlit_dark - dark).abs() <= 0.02, "{context}: {sunlit_dark} against {dark}");
        // A caster of the lights' shadows alone (`casts_shadows` off) casts
        // its shadow from the lamp all the same: whether it does is the
        // scene's maker's (`mg_area::View::light_shadows_cast`, the
        // review's R4), not a second rule here.
        let mut alone = scene(true, true, 0.02);
        alone.instances[1].casts_shadows = false;
        let alone = draw(&alone);
        assert!((at(&alone, east) - at(&cast, east)).abs() <= 1.0, "{context}: lights' alone");
    }
}

/// Four lamps about a plate, 2, 2.5, 3 and 3.5 m from it, every one
/// reaching it: the three nearest the camera's target cast its shadow (the
/// client's `max-casting-lights`, about its player: `batch10_casting_lights`),
/// the fourth none; the target moved by the farthest, it casts and the
/// one then farthest from the target doesn't. By day only the nearest
/// casts (the client's). Fast and High alike.
#[test]
fn the_three_lamps_nearest_the_target_cast() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let lamp = |x: f32, y: f32| {
        mg_render::PointLight::new(Vec3::new(x, y, 2.0), Vec3::ONE, 10.0, false, 4)
            .casting(true, 10.0, 2.0, 15.0)
    };
    let scene = |shadows: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(8.0)))
            },
            Instance {
                casts_light_shadows: true,
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(0.4),
                        glam::Quat::IDENTITY,
                        Vec3::new(0.0, 0.0, 1.0),
                    ),
                )
            },
        ],
        lights: vec![lamp(2.0, 0.0), lamp(0.0, 2.5), lamp(-3.0, 0.0), lamp(0.0, -3.5)],
        area: AreaLight {
            ambient: Vec3::splat(0.004),
            diffuse: Vec3::splat(0.012),
            direction: Vec3::Z,
        },
        light_shadows: shadows.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = |target: Vec3| Camera {
        eye: Vec3::new(0.0, -0.01, 14.0),
        target,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let size = 96;
    // (How much darker a place on the ground is with the shadows.)
    let darker = |cast: &mg_image::Rgba, off: &mg_image::Rgba, c: &Camera, at: Vec3| {
        let clip = c.projection(1.0) * c.view() * at.extend(1.0);
        let (x, y) = (clip.x / clip.w, clip.y / clip.w);
        let px = (((x + 1.0) * 0.5 * size as f32) as u32, ((1.0 - y) * 0.5 * size as f32) as u32);
        1.0 - grey(cast.pixel(px.0, px.1)) / grey(off.pixel(px.0, px.1)).max(1.0)
    };
    // (Each lamp lifted 2 m, at 4 m: a shadow a third of its way beyond.)
    let south = Vec3::new(0.0, -2.5 / 3.0, 0.0);
    let north = Vec3::new(0.0, 3.5 / 3.0, 0.0);
    for volumes in [false, true] {
        for (target, north_cast, south_cast) in
            [(Vec3::ZERO, false, true), (Vec3::new(0.0, -4.5, 0.0), true, false)]
        {
            let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
            r.shadow_volumes = volumes;
            let c = camera(target);
            let cast = r.render_image(&gpu, &NoAssets, &scene(true), &c, size, size);
            if !volumes {
                assert_eq!(r.drawn.light_shadows, 3, "a map for each of the three");
            }
            let off = r.render_image(&gpu, &NoAssets, &scene(false), &c, size, size);
            let name = format!(
                "three_lamps_{}{}.png",
                if target == Vec3::ZERO { "middle" } else { "south" },
                if volumes { "_high" } else { "" }
            );
            save(&cast, &mg_testkit::output_dir("render").join(name));
            let (n, s) = (darker(&cast, &off, &c, north), darker(&cast, &off, &c, south));
            eprintln!("volumes {volumes}, target {target}: north {n:.3}, south {s:.3}");
            assert_eq!(n > 0.1, north_cast, "north of the plate: {n}");
            assert_eq!(s > 0.1, south_cast, "south of the plate: {s}");
        }
        // (By day, the east lamp alone, 2 m off: neither.)
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.shadow_volumes = volumes;
        let c = camera(Vec3::ZERO);
        let day = |shadows: bool| Scene { light_shadows_by_day: true, ..scene(shadows) };
        let cast = r.render_image(&gpu, &NoAssets, &day(true), &c, size, size);
        if !volumes {
            assert_eq!(r.drawn.light_shadows, 1, "by day, one map");
        }
        let off = r.render_image(&gpu, &NoAssets, &day(false), &c, size, size);
        let (n, s) = (darker(&cast, &off, &c, north), darker(&cast, &off, &c, south));
        let west = darker(&cast, &off, &c, Vec3::new(-2.0 / 3.0, 0.0, 0.0));
        eprintln!("volumes {volumes}, by day: north {n:.3}, south {s:.3}, west {west:.3}");
        assert!(n < 0.1 && s < 0.1 && west > 0.1, "by day: {n}, {s}, {west}");
    }
}

/// Two lamps 1 m apart west of a plate cast its shadow twice, east of it,
/// the two over each other in the middle: there the darker of the two
/// falls, as the client's (`batch10_casting_lights`' `overlap`: the darker
/// within 0.003, the two laid one over the other 0.23 darker), not one
/// laid over the other; Fast and High alike (High had laid them).
#[test]
fn two_lamps_shadows_over_each_other_take_the_darker() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let lamp = |y: f32, shadow_radius: f32| {
        mg_render::PointLight::new(Vec3::new(-2.0, y, 2.0), Vec3::ONE, 10.0, false, 4).casting(
            true,
            10.0,
            2.0,
            shadow_radius,
        )
    };
    let scene = |shadows: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
            },
            Instance {
                casts_light_shadows: true,
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(0.5),
                        glam::Quat::IDENTITY,
                        Vec3::new(0.0, 0.0, 1.0),
                    ),
                )
            },
        ],
        lights: vec![lamp(-0.5, 10.0), lamp(0.5, 20.0)],
        area: AreaLight {
            ambient: Vec3::splat(0.004),
            diffuse: Vec3::splat(0.012),
            direction: Vec3::Z,
        },
        light_shadows: shadows.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    // (Both shadows, lifted 2 m to 4 m, a third of the way beyond: about
    // (0.67, 0), each 0.67 across.)
    let at = Vec3::new(0.67, 0.0, 0.0);
    let falls = [(-0.5, 10.0), (0.5, 20.0)]
        .map(|(y, r)| 0.5 * mg_render::light_shadow_fall(Vec3::new(-2.0, y, 4.0), r, at));
    let darker = falls[0].max(falls[1]);
    let laid = 1.0 - (1.0 - falls[0]) * (1.0 - falls[1]);
    assert!(laid - darker > 0.1, "{falls:?}");
    let size = 64;
    let clip = camera.projection(1.0) * camera.view() * at.extend(1.0);
    let px = (
        ((clip.x / clip.w + 1.0) * 0.5 * size as f32) as u32,
        ((1.0 - clip.y / clip.w) * 0.5 * size as f32) as u32,
    );
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.shadow_volumes = volumes;
        let cast = r.render_image(&gpu, &NoAssets, &scene(true), &camera, size, size);
        let off = r.render_image(&gpu, &NoAssets, &scene(false), &camera, size, size);
        let name = format!("shadows_overlap{}.png", if volumes { "_high" } else { "" });
        save(&cast, &mg_testkit::output_dir("render").join(name));
        let dark = 1.0 - grey(cast.pixel(px.0, px.1)) / grey(off.pixel(px.0, px.1)).max(1.0);
        eprintln!("volumes {volumes}: {dark:.3}, the darker {darker:.3}, laid {laid:.3}");
        assert!((dark - darker).abs() <= 0.03, "volumes {volumes}: {dark}, not {darker}");
    }
}

/// Two lamps that cast, 3 m west (shadow radius 10) and 1.5 m east of the
/// middle (shadow radius 20), both 2 m up and lifted 2 m: a plate a metre
/// up 1 m west of the middle, the west lamp's (the nearer), throws its
/// shadow over the middle, where the east lamp's fall is the darker (and
/// another, 3 m east, the east lamp's, throws its own east of it). The
/// shadow takes its own light's fall, High (the stencil volumes, counted
/// light by light) as Fast (the maps): the client's, where a lamp's shadow
/// lies in another's reach (`batch10_two_lamps`). High took the darkest
/// of the casting lights' falls.
#[test]
fn a_shadow_in_two_lamps_reach_takes_its_own_lamp_s_fall() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let lamp = |x: f32, shadow_radius: f32| {
        mg_render::PointLight::new(Vec3::new(x, 0.0, 2.0), Vec3::ONE, 10.0, false, 4).casting(
            true,
            10.0,
            2.0,
            shadow_radius,
        )
    };
    let scene = |shadows: bool| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
            },
            Instance {
                casts_light_shadows: true,
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(0.5),
                        glam::Quat::IDENTITY,
                        Vec3::new(-1.0, 0.0, 1.0),
                    ),
                )
            },
            // (The east lamp's: it casts too, its shadow east of it.)
            Instance {
                casts_light_shadows: true,
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(0.5),
                        glam::Quat::IDENTITY,
                        Vec3::new(3.0, 0.0, 1.0),
                    ),
                )
            },
        ],
        lights: vec![lamp(-3.0, 10.0), lamp(1.5, 20.0)],
        area: AreaLight {
            ambient: Vec3::splat(0.004),
            diffuse: Vec3::splat(0.012),
            direction: Vec3::Z,
        },
        light_shadows: shadows.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let middle = Vec3::ZERO;
    let west = mg_render::light_shadow_fall(Vec3::new(-3.0, 0.0, 4.0), 10.0, middle);
    let east = mg_render::light_shadow_fall(Vec3::new(1.5, 0.0, 4.0), 20.0, middle);
    assert!(east - west > 0.2, "west {west}, east {east}");
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.shadow_volumes = volumes;
        let cast = r.render_image(&gpu, &NoAssets, &scene(true), &camera, 64, 64);
        let off = r.render_image(&gpu, &NoAssets, &scene(false), &camera, 64, 64);
        let name = format!("shadows_two_lamps{}.png", if volumes { "_high" } else { "" });
        save(&cast, &mg_testkit::output_dir("render").join(name));
        let lit = grey(off.pixel(32, 32));
        assert!(lit > 40.0, "{lit}");
        let dark = 1.0 - grey(cast.pixel(32, 32)) / lit;
        eprintln!("volumes {volumes}: darker by {dark:.3}, west's {west:.3}, east's {east:.3}");
        assert!(
            (dark - 0.5 * west).abs() <= 0.03,
            "volumes {volumes}: darker by {dark}, not by the west lamp's {}",
            0.5 * west
        );
    }
}

/// `n` plates that cast (as creatures do) in a ring 4 m round a lamp that
/// casts, a metre up (`phase` turns the ring by that many plates' steps),
/// over a ground that receives: each plate's shadow falls outward, about
/// 5.3 m from the lamp. The scene, and where each shadow falls.
fn ring_of_casters(
    ground: &Arc<GpuModel>,
    plate: &Arc<GpuModel>,
    n: usize,
    phase: f32,
    shadows: bool,
) -> (Scene, Vec<Vec3>) {
    let turn = |i: usize| (i as f32 + phase) / n as f32 * std::f32::consts::TAU;
    let at = |i: usize, r: f32| Vec3::new(r * turn(i).cos(), r * turn(i).sin(), 0.0);
    let mut instances = vec![Instance {
        receives_shadows: true,
        ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(8.0)))
    }];
    instances.extend((0..n).map(|i| Instance {
        casts_light_shadows: true,
        object: Some(i as u32 + 1),
        ..Instance::new(
            plate.clone(),
            Mat4::from_scale_rotation_translation(
                Vec3::splat(0.2),
                glam::Quat::IDENTITY,
                at(i, 4.0) + Vec3::Z,
            ),
        )
    }));
    let scene = Scene {
        instances,
        lights: vec![
            // (Its shadows reaching 20 m: as dark as 0.36 where they fall.)
            mg_render::PointLight::new(Vec3::new(0.0, 0.0, 2.0), Vec3::ONE, 10.0, false, 4)
                .casting(true, 10.0, 2.0, 20.0),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.004),
            diffuse: Vec3::splat(0.012),
            direction: Vec3::Z,
        },
        light_shadows: shadows.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    (scene, (0..n).map(|i| at(i, 5.33)).collect())
}

/// Every creature in a lamp's reach casts its shadow (how many the
/// client casts is not settled): 16, 17 (one past
/// what Moonglow cast until 2026-11-26), 24, 64 and 65 (one past the
/// maps of 512 texels, the atlas's tiles 256 then) plates in a ring, with
/// the lights' maps and with their stencil volumes; each a pixel of
/// shadow where it falls, the ground beside lit.
#[test]
fn every_creature_in_a_lamp_s_reach_casts() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 18.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let size = 192;
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let aspect = 1.0;
    let to_screen = camera.projection(aspect) * camera.view();
    let pixel = |p: Vec3| {
        let c = to_screen * p.extend(1.0);
        let x = ((c.x / c.w + 1.0) * 0.5 * size as f32) as u32;
        let y = ((1.0 - c.y / c.w) * 0.5 * size as f32) as u32;
        (x, y)
    };
    for volumes in [false, true] {
        for n in [16, 17, 24, 64, 65] {
            let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
            r.shadow_volumes = volumes;
            let (with, falls) = ring_of_casters(&ground, &plate, n, 0.0, true);
            let (without, _) = ring_of_casters(&ground, &plate, n, 0.0, false);
            let cast = r.render_image(&gpu, &NoAssets, &with, &camera, size, size);
            assert_eq!(r.drawn.light_shadows, n);
            let off = r.render_image(&gpu, &NoAssets, &without, &camera, size, size);
            let name = format!("shadows_light_ring_{n}{}.png", if volumes { "_high" } else { "" });
            save(&cast, &mg_testkit::output_dir("render").join(name));
            let casting: Vec<usize> = (0..n)
                .filter(|&i| {
                    let (x, y) = pixel(falls[i]);
                    grey(cast.pixel(x, y)) < 0.8 * grey(off.pixel(x, y))
                })
                .collect();
            assert_eq!(casting.len(), n, "volumes {volumes}, {n} plates: casting {casting:?}");
            // (Between two shadows, a little nearer the lamp: lit.)
            let between = Vec3::new(4.6, 0.0, 0.0);
            let between = glam::Quat::from_rotation_z(std::f32::consts::PI / n as f32) * between;
            let (x, y) = pixel(between);
            assert!(
                (grey(cast.pixel(x, y)) - grey(off.pixel(x, y))).abs() <= 2.0,
                "volumes {volumes}, {n}: between"
            );
        }
    }
}

/// The lights' maps are kept from frame to frame, each drawn again only
/// when what it holds changes, and their atlas grows as more creatures
/// cast: a frame of 24 plates, the same again (no map drawn), one plate
/// moved (its map alone), 8 other plates, the 24 again (every one of them
/// casting: the atlas cleared for the 8 must not be taken to hold the
/// rest), and two views of two scenes drawn by turns through one renderer.
#[test]
fn the_lights_maps_are_kept_and_drawn_again_when_they_change() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 18.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let size = 192;
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let to_screen = camera.projection(1.0) * camera.view();
    let pixel = |p: Vec3| {
        let c = to_screen * p.extend(1.0);
        let x = ((c.x / c.w + 1.0) * 0.5 * size as f32) as u32;
        let y = ((1.0 - c.y / c.w) * 0.5 * size as f32) as u32;
        (x, y)
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(&gpu, format, 4);
    let (a, b) = (
        mg_render::Targets::new(&gpu, format, 4, size, size),
        mg_render::Targets::new(&gpu, format, 4, size, size),
    );
    let mut lit = Renderer::new(&gpu, format, 4);
    // (Each shadow where it falls, against the same scene without them.)
    let mut check =
        |r: &mut Renderer, targets: &mg_render::Targets, n: usize, phase: f32, what: &str| {
            let (with, falls) = ring_of_casters(&ground, &plate, n, phase, true);
            r.render_targets(&gpu, &NoAssets, &with, &camera, targets);
            let drawn = r.drawn.light_maps_drawn;
            let cast = gpu.read_rgba(&targets.color);
            let (without, _) = ring_of_casters(&ground, &plate, n, phase, false);
            let off = lit.render_image(&gpu, &NoAssets, &without, &camera, size, size);
            let missing: Vec<usize> = (0..n)
                .filter(|&i| {
                    let (x, y) = pixel(falls[i]);
                    grey(cast.pixel(x, y)) >= 0.8 * grey(off.pixel(x, y))
                })
                .collect();
            assert!(missing.is_empty(), "{what}: no shadow of {missing:?}");
            drawn
        };
    assert_eq!(check(&mut r, &a, 24, 0.0, "24"), 24);
    assert_eq!(check(&mut r, &a, 24, 0.0, "24 again"), 0, "held: none drawn again");
    // (One plate moved: its map alone.)
    let (mut moved, _) = ring_of_casters(&ground, &plate, 24, 0.0, true);
    moved.instances[3].transform *= Mat4::from_translation(Vec3::new(0.0, 0.0, -0.5));
    r.render_targets(&gpu, &NoAssets, &moved, &camera, &a);
    assert_eq!(r.drawn.light_maps_drawn, 1);
    assert_eq!(check(&mut r, &a, 8, 0.5, "8 others"), 8);
    assert_eq!(check(&mut r, &a, 24, 0.0, "the 24 after the 8"), 24);
    // Two views by turns: each frame right, whatever the other drew.
    for round in 0..2 {
        check(&mut r, &a, 24, 0.0, &format!("view a, round {round}"));
        check(&mut r, &b, 20, 0.5, &format!("view b, round {round}"));
    }
}

/// The sun's map is drawn again when another model stands where one
/// stood: it went by where a caster's mesh lies in memory, so a model
/// dropped and another built at the same address, at the same place in
/// the world, was taken as drawn already and kept the first one's shadow.
/// (Here the second model's mesh and number are put where the first's
/// were, which is what the allocator does when it gives the address
/// again.)
#[test]
fn the_sun_s_map_is_drawn_again_for_another_model_where_one_was() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let mut plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |plate: &Arc<GpuModel>| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(plate.clone(), Mat4::from_translation(Vec3::Z)),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(&gpu, format, 4);
    let targets = mg_render::Targets::new(&gpu, format, 4, 64, 64);
    let mut drawn = Vec::new();
    for _ in 0..2 {
        r.render_targets(&gpu, &NoAssets, &scene(&plate), &camera, &targets);
        assert_eq!(r.drawn.sun_casters, 1);
        drawn.push(r.drawn.sun_map_drawn);
    }
    assert_eq!(drawn, [true, false], "the same model: the map holds it");
    let mut other = GpuModel::new(&gpu, Arc::new(shadow_plate()));
    {
        let was = Arc::get_mut(&mut plate).expect("no scene has it now");
        let mesh = std::ptr::from_ref(&was.shadow_only[0]);
        std::mem::swap(&mut was.shadow_only[0], &mut other.shadow_only[0]);
        std::mem::swap(&mut was.id, &mut other.id);
        assert_eq!(
            std::ptr::from_ref(&was.shadow_only[0]),
            mesh,
            "another mesh, where the first was"
        );
    }
    r.render_targets(&gpu, &NoAssets, &scene(&plate), &camera, &targets);
    assert_eq!(r.drawn.sun_casters, 1);
    assert!(r.drawn.sun_map_drawn, "another model's shadow is drawn");
    r.render_targets(&gpu, &NoAssets, &scene(&plate), &camera, &targets);
    assert!(!r.drawn.sun_map_drawn, "and then held");
}

/// The sun's map drawn into a caller's encoder that is then dropped
/// unsubmitted never reached the GPU: with `encoder_dropped` (and in a
/// release build, where the next scene finds nothing submitted since)
/// the next scene draws it again, and its picture is a fresh renderer's.
/// Kept as drawn, the map was empty and the shadow gone.
#[test]
fn a_sun_map_drawn_into_a_dropped_encoder_is_drawn_again() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground, Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(plate, Mat4::from_translation(Vec3::Z)),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let targets = mg_render::Targets::new(&gpu, format, 1, 64, 64);
    let mut fresh = Renderer::new(&gpu, format, 1);
    fresh.render_targets(&gpu, &NoAssets, &scene, &camera, &targets);
    let shadowed = gpu.read_rgba(&targets.color).data;
    let mut r = Renderer::new(&gpu, format, 1);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    r.render_targets_encoded(&gpu, &NoAssets, &scene, &camera, &targets, &mut encoder);
    assert!(r.drawn.sun_map_drawn, "the map drawn into the encoder");
    drop(encoder);
    r.encoder_dropped();
    r.render_targets(&gpu, &NoAssets, &scene, &camera, &targets);
    assert!(r.drawn.sun_map_drawn, "drawn again, its encoder dropped");
    assert!(gpu.read_rgba(&targets.color).data == shadowed, "a fresh renderer's picture");
    // (A release build: the next scene finds no submission since, and
    // draws the map again by itself.)
    if !cfg!(debug_assertions) {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        r.render_targets_encoded(&gpu, &NoAssets, &scene, &camera, &targets, &mut encoder);
        assert!(!r.drawn.sun_map_drawn, "held");
        drop(encoder);
        r.render_targets(&gpu, &NoAssets, &scene, &camera, &targets);
        assert!(r.drawn.sun_map_drawn, "drawn again, nothing submitted since");
    }
}

/// What a view keeps from frame to frame is its own: an area's view (its
/// sun's shadow map) drawn, another view drawn through the same renderer,
/// then the area's again draws the map once in all, and each view's
/// stencil target is of its own size (the one renderer kept one map and
/// one target, which the second view's frame took: the area's next frame
/// drew its map again, and two views of two sizes made the target anew
/// twice a frame). A view drawn without High lets go of its stencil
/// target, and one whose targets are let go of leaves nothing.
#[test]
fn a_view_keeps_its_own_from_frame_to_frame() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |plate_at: f32| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(plate.clone(), Mat4::from_translation(Vec3::new(plate_at, 0.0, 1.0))),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        // (A soft particle: the frame reads the targets' depth copy.)
        particles: vec![mg_render::particles::ParticleBatch {
            texture: None,
            blend: mg_render::particles::ParticleBlend::Normal,
            render_order: 0,
            vertices: [(-1.0, 0.0), (1.0, 0.0), (1.0, 2.0)]
                .map(|(x, z)| mg_render::particles::ParticleVertex {
                    pos: [x, 3.0, z],
                    uv: [0.0, 0.0],
                    color: [1.0; 4],
                    softness: 0.0,
                })
                .to_vec(),
            tint: None,
            softness: 5.0,
        }],
        line_shapes: vec![mg_render::LineShape {
            lines: Arc::from(vec![[Vec3::ZERO, Vec3::X]]),
            copies: vec![mg_render::LineCopy {
                offset: Vec3::new(plate_at, 0.0, 0.5),
                scale: 1.0,
                color: [1.0; 4],
            }],
        }],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(&gpu, format, 4);
    let (area, other) = (scene(0.0), scene(2.0));
    let area_targets = mg_render::Targets::new(&gpu, format, 4, 96, 64);
    let other_targets = mg_render::Targets::new(&gpu, format, 4, 48, 48);
    assert_eq!(r.kept_for(&area_targets), None);
    // Fast: the sun's map.
    let mut casts = Vec::new();
    for (s, t) in [
        (&area, &area_targets),
        (&other, &other_targets),
        (&area, &area_targets),
        (&other, &other_targets),
    ] {
        r.render_targets(&gpu, &NoAssets, s, &camera, t);
        assert_eq!(r.drawn.sun_casters, 1);
        casts.push(r.drawn.sun_map_drawn);
    }
    assert_eq!(casts, [true, true, false, false], "each view's map drawn once");
    let kept = r.kept_for(&area_targets).expect("the area's");
    assert!(kept.sun_map && kept.stencil_target.is_none() && kept.line_shapes == 1, "{kept:?}");
    // (And a bind group on each view's own depth copy: one for the
    // renderer, two views with soft particles made it again each frame.)
    let other_kept = r.kept_for(&other_targets).expect("the other's");
    assert!(kept.copies && other_kept.copies, "{kept:?} {other_kept:?}");
    // High: a stencil target each, of its own size, kept across the other's
    // frame.
    r.shadow_volumes = true;
    for _ in 0..2 {
        r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
        r.render_targets(&gpu, &NoAssets, &other, &camera, &other_targets);
    }
    assert_eq!(r.kept_for(&area_targets).unwrap().stencil_target, Some((96, 64)));
    assert_eq!(r.kept_for(&other_targets).unwrap().stencil_target, Some((48, 48)));
    // Back to Fast in one view: its target is let go of, the other's kept.
    r.shadow_volumes = false;
    r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
    assert!(!r.drawn.sun_map_drawn, "the map still holds the area's casters");
    assert_eq!(r.kept_for(&area_targets).unwrap().stencil_target, None);
    assert_eq!(r.kept_for(&other_targets).unwrap().stencil_target, Some((48, 48)));
    // A view lets go of its targets: nothing of it is kept.
    assert!(r.kept_for(&area_targets).unwrap().copies, "the last drawn: its depth copy bound");
    r.let_go_of(&area_targets);
    assert_eq!(r.kept_for(&area_targets), None);
    assert!(r.kept_for(&other_targets).is_some());
    // Targets dropped (a view made again at another size): what was kept
    // for them goes at the next frame drawn.
    r.shadow_volumes = true;
    let resized = mg_render::Targets::new(&gpu, format, 4, 80, 80);
    r.render_targets(&gpu, &NoAssets, &area, &camera, &resized);
    assert_eq!(r.kept_for(&resized).unwrap().stencil_target, Some((80, 80)));
    assert_eq!(r.views_kept(), 2);
    drop(resized);
    r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
    assert_eq!(r.views_kept(), 2, "the other's and the area's");
    r.shadow_volumes = false;
    // And the pictures are as a renderer of its own draws them.
    let mut fresh = Renderer::new(&gpu, format, 4);
    fresh.render_targets(&gpu, &NoAssets, &other, &camera, &other_targets);
    let alone = gpu.read_rgba(&other_targets.color);
    r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
    r.render_targets(&gpu, &NoAssets, &other, &camera, &other_targets);
    assert_eq!(gpu.read_rgba(&other_targets.color).data, alone.data);
}

/// Each view keeps its own frame group (the bind group of the frame's
/// uniforms, lights, draws and the view's shadows' mask): two views drawn
/// in turn through one renderer make theirs once each, not at every
/// frame (one for the renderer was made again whenever the other view
/// had drawn between, R9 of the review of November 2026). A frame whose
/// draws outgrow the buffers has every view's made again on the new
/// ones, and each view's picture is what a renderer of its own draws.
#[test]
fn two_views_in_turn_keep_their_frame_groups() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let tile = colored_quad(&gpu, [0.8, 0.3, 0.2]);
    // (`tiles` small colored squares over the ground: the draws' uniforms
    // grow with them.)
    let scene = |plate_at: f32, tiles: usize| Scene {
        instances: [
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(plate.clone(), Mat4::from_translation(Vec3::new(plate_at, 0.0, 1.0))),
        ]
        .into_iter()
        .chain((0..tiles).map(|i| {
            let (x, y) = ((i % 64) as f32 / 16.0 - 2.0, (i / 64) as f32 / 16.0 - 2.0);
            Instance::new(
                tile.clone(),
                Mat4::from_translation(Vec3::new(x, y, 0.01 + i as f32 * 1e-5))
                    * Mat4::from_scale(Vec3::splat(0.02)),
            )
        }))
        .collect(),
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (area, other, larger) = (scene(0.0, 4), scene(2.0, 1), scene(-1.0, 4096));
    let area_targets = Targets::new(&gpu, format, 4, 96, 64);
    let other_targets = Targets::new(&gpu, format, 4, 48, 48);
    // (Each view's picture through a renderer of its own.)
    let alone = |s: &Scene, t: &Targets| {
        let mut r = Renderer::new(&gpu, format, 4);
        r.render_targets(&gpu, &NoAssets, s, &camera, t);
        gpu.read_rgba(&t.color).data
    };
    let (area_alone, other_alone) = (alone(&area, &area_targets), alone(&other, &other_targets));
    let larger_alone = alone(&larger, &other_targets);
    let mut r = Renderer::new(&gpu, format, 4);
    let mut made = Vec::new();
    for _ in 0..3 {
        for (s, t, want) in
            [(&area, &area_targets, &area_alone), (&other, &other_targets, &other_alone)]
        {
            r.render_targets(&gpu, &NoAssets, s, &camera, t);
            made.push(r.drawn.frame_group_made);
            assert!(gpu.read_rgba(&t.color).data == *want, "as a renderer of its own draws it");
        }
    }
    assert_eq!(made, [true, true, false, false, false, false], "each view's made once");
    // The other view's draws outgrow the buffers: its group and the
    // area's are made again on the new ones (a group kept on the old
    // would draw the area with what they held).
    r.render_targets(&gpu, &NoAssets, &larger, &camera, &other_targets);
    assert!(r.drawn.frame_group_made, "made on the larger buffers");
    assert!(gpu.read_rgba(&other_targets.color).data == larger_alone, "the larger as alone");
    r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
    assert!(r.drawn.frame_group_made, "the area's made again on them");
    assert!(gpu.read_rgba(&area_targets.color).data == area_alone, "the area as alone");
    r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
    assert!(!r.drawn.frame_group_made, "and then kept");
    // A view whose shadows go: its mask goes, and its group is made with
    // white.
    let unshadowed = Scene { shadows: None, ..scene(0.0, 4) };
    r.render_targets(&gpu, &NoAssets, &unshadowed, &camera, &area_targets);
    assert!(r.drawn.frame_group_made, "made again without the mask");
    assert!(
        gpu.read_rgba(&area_targets.color).data == alone(&unshadowed, &area_targets),
        "the unshadowed area as alone"
    );
    // A picture drawn without the targets' copies (`Renderer::render`):
    // a view of its own too, its group kept from its frame before.
    let plain = Targets::new(&gpu, format, 4, 64, 64);
    let mut plain_made = Vec::new();
    for s in [&area, &other, &area] {
        let (view, resolve) = (plain.render_view(), plain.resolve_view());
        r.render(&gpu, &NoAssets, s, &camera, view, resolve, &plain.depth, (64, 64));
        plain_made.push(r.drawn.frame_group_made);
        r.render_targets(&gpu, &NoAssets, &area, &camera, &area_targets);
    }
    assert_eq!(plain_made, [true, false, false], "made once without copies");
}

/// A fifth view takes over the state of the view drawn longest ago, and
/// draws as a renderer of its own draws it: the bind groups kept on the
/// first view's targets (its depth, which the shadows' darkening reads)
/// are not the fifth's (they went with the state, and the fifth view's
/// shadows were laid by the first view's depth: a roof over everything in
/// the first four, so the fifth's ground under its plate was not
/// darkened), with the sun's map (Fast) and with the stencil volumes
/// (High).
#[test]
fn a_fifth_view_binds_its_own_targets() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let scene = |plate_at: f32, roofed: bool| Scene {
        instances: [
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(5.0)))
            },
            Instance::new(plate.clone(), Mat4::from_translation(Vec3::new(plate_at, 0.0, 1.0))),
        ]
        .into_iter()
        .chain(roofed.then(|| {
            let roof = Mat4::from_translation(Vec3::Z * 3.0) * Mat4::from_scale(Vec3::splat(5.0));
            Instance::new(ground.clone(), roof)
        }))
        .collect(),
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let fifth_scene = scene(0.0, false);
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, format, 4);
        r.shadow_volumes = volumes;
        let targets: Vec<_> =
            (0..5).map(|_| mg_render::Targets::new(&gpu, format, 4, 64, 64)).collect();
        for (i, t) in targets[..4].iter().enumerate() {
            r.render_targets(&gpu, &NoAssets, &scene(i as f32 * 0.25, true), &camera, t);
        }
        assert_eq!(r.views_kept(), 4);
        r.render_targets(&gpu, &NoAssets, &fifth_scene, &camera, &targets[4]);
        assert!(r.kept_for(&targets[0]).is_none(), "the first view's state is the fifth's");
        let drawn = gpu.read_rgba(&targets[4].color);
        let name = format!("fifth_view_{}.png", if volumes { "volumes" } else { "map" });
        save(&drawn, &mg_testkit::output_dir("render").join(name));
        let mut fresh = Renderer::new(&gpu, format, 4);
        fresh.shadow_volumes = volumes;
        let alone = mg_render::Targets::new(&gpu, format, 4, 64, 64);
        fresh.render_targets(&gpu, &NoAssets, &fifth_scene, &camera, &alone);
        let expected = gpu.read_rgba(&alone.color);
        let mut unshadowed = Renderer::new(&gpu, format, 4);
        let bare = Scene { shadows: None, ..scene(0.0, false) };
        unshadowed.render_targets(&gpu, &NoAssets, &bare, &camera, &alone);
        assert!(gpu.read_rgba(&alone.color).data != expected.data, "a shadow to lay");
        assert!(drawn.data == expected.data, "the fifth view's picture (volumes: {volumes})");
    }
}

/// A creature made of parts is one object to the lights' shadows: two of
/// 20 part instances each under one lamp cast every part's shadow, from
/// two maps. (A map was planned for each instance: while the maps were
/// 16 at most, the 16 parts nearest the camera's target cast and the
/// other 24 cast nothing; apart, each now casts from 40 maps.)
#[test]
fn a_creature_of_parts_casts_one_shadow_from_a_light() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    // Each creature's parts: plates 30 cm across, 40 cm apart, a meter up.
    let part = |creature: usize, i: usize| {
        let base = if creature == 0 { -2.0 } else { 2.0 };
        Vec3::new(base + ((i % 5) as f32 - 2.0) * 0.4, ((i / 5) as f32 - 1.5) * 0.4, 1.0)
    };
    let scene = |shadows: bool, together: bool| {
        let mut instances = vec![Instance {
            receives_shadows: true,
            ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
        }];
        for creature in 0..2 {
            instances.extend((0..20).map(|i| Instance {
                casts_light_shadows: true,
                object: together.then_some(creature as u32),
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_translation(part(creature, i)) * Mat4::from_scale(Vec3::splat(0.15)),
                )
            }));
        }
        Scene {
            instances,
            lights: vec![
                mg_render::PointLight::new(Vec3::new(0.0, 0.0, 2.0), Vec3::ONE, 10.0, false, 4)
                    .casting(true, 10.0, 2.0, 10.0),
            ],
            area: AreaLight {
                ambient: Vec3::splat(0.004),
                diffuse: Vec3::splat(0.012),
                direction: Vec3::Z,
            },
            light_shadows: shadows
                .then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
            ..Default::default()
        }
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    // (From 4 m up, a part a meter up throws its shadow 4/3 as far from
    // under the lamp as it is; 128 pixels are 12 tan 0.4 meters.)
    let pixel = |p: Vec3| {
        let scale = 128.0 / (12.0 * 0.4f32.tan());
        let at = |v: f32| (128.0 + v * 4.0 / 3.0 * scale).round() as u32;
        (at(p.x), at(-p.y))
    };
    for volumes in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.shadow_volumes = volumes;
        let mut draw = |s: &Scene| {
            let img = r.render_image(&gpu, &NoAssets, s, &camera, 256, 256);
            (img, r.drawn.light_maps_drawn)
        };
        let (cast, maps) = draw(&scene(true, true));
        let (off, _) = draw(&scene(false, true));
        let (apart, maps_apart) = draw(&scene(true, false));
        if !volumes {
            assert_eq!((maps, maps_apart), (2, 40), "a map for each creature");
        }
        let name = format!("shadows_light_parts{}.png", if volumes { "_high" } else { "" });
        save(&cast, &mg_testkit::output_dir("render").join(name));
        let dark = |img: &mg_image::Rgba| {
            (0..40)
                .filter(|n| {
                    let (x, y) = pixel(part(n / 20, n % 20));
                    let lit = grey(off.pixel(x, y));
                    assert!(lit > 20.0, "part {n}: the ground is lit {lit}");
                    grey(img.pixel(x, y)) < lit * 0.75
                })
                .count()
        };
        assert_eq!(dark(&cast), 40, "volumes {volumes}: every part of both");
        // (Each instance an object by itself: each casts, from a map of its own.)
        assert_eq!(dark(&apart), 40, "volumes {volumes}: parts as creatures");
        // Between the two, no shadow.
        let between = (128, 40);
        let (a, b) = (grey(cast.pixel(between.0, between.1)), grey(off.pixel(128, 40)));
        assert!((a - b).abs() <= 1.0, "volumes {volumes}: {a} {b}");
    }
}

/// The lights' shadows of a small scene are drawn by a renderer that drew
/// one of more than 64 maps before as by a fresh one. (The atlas grew to
/// tiles of 256 texels for the many and kept them: every area drawn after
/// had coarser light shadows than a fresh renderer's. It is laid out
/// afresh in a frame whose tiles are all drawn anew, as another scene's
/// are.)
#[test]
fn light_shadows_after_a_scene_of_many_are_drawn_as_fresh() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    // Plates `from` to `to`, each an object of its own (a map each), 40 cm
    // apart in rows of 10, a meter up under one lamp.
    let scene = |from: usize, to: usize| {
        let mut instances = vec![Instance {
            receives_shadows: true,
            ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(6.0)))
        }];
        instances.extend((from..to).map(|i| {
            let at = Vec3::new(((i % 10) as f32 - 4.5) * 0.4, ((i / 10) as f32 - 3.0) * 0.4, 1.0);
            Instance {
                casts_light_shadows: true,
                ..Instance::new(
                    plate.clone(),
                    Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(0.15)),
                )
            }
        }));
        Scene {
            instances,
            lights: vec![
                mg_render::PointLight::new(Vec3::new(0.0, 0.0, 2.0), Vec3::ONE, 10.0, false, 4)
                    .casting(true, 10.0, 2.0, 10.0),
            ],
            area: AreaLight {
                ambient: Vec3::splat(0.004),
                diffuse: Vec3::splat(0.012),
                direction: Vec3::Z,
            },
            light_shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
            ..Default::default()
        }
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // (The few not the many's first two: their tiles would be kept.)
    let (many, few) = (scene(0, 70), scene(33, 35));
    let mut used = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    used.render_image(&gpu, &NoAssets, &many, &camera, 256, 256);
    assert_eq!(used.drawn.light_maps_drawn, 70, "a map for each plate");
    let after = used.render_image(&gpu, &NoAssets, &few, &camera, 256, 256);
    assert_eq!(used.drawn.light_maps_drawn, 2);
    let mut fresh = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let expected = fresh.render_image(&gpu, &NoAssets, &few, &camera, 256, 256);
    let differ = (0..256u32)
        .flat_map(|y| (0..256u32).map(move |x| (x, y)))
        .filter(|&(x, y)| after.pixel(x, y) != expected.pixel(x, y))
        .count();
    save(&after, &mg_testkit::output_dir("render").join("light_shadows_after_many.png"));
    save(&expected, &mg_testkit::output_dir("render").join("light_shadows_fresh.png"));
    assert_eq!(differ, 0, "pixels that differ from a fresh renderer's");
    // Drawn again, nothing is drawn into the atlas: it is kept as it is.
    used.render_image(&gpu, &NoAssets, &few, &camera, 256, 256);
    assert_eq!(used.drawn.light_maps_drawn, 0);
}

/// A unit cube from 0 to 1, each face's vertices its own (as a model's
/// are where its texture coordinates part), wound outwards.
fn cube() -> Model {
    let faces: [([[f32; 3]; 4], [f32; 3]); 6] = [
        ([[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]], [0., 0., 1.]),
        ([[0., 0., 0.], [0., 1., 0.], [1., 1., 0.], [1., 0., 0.]], [0., 0., -1.]),
        ([[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]], [0., -1., 0.]),
        ([[1., 1., 0.], [0., 1., 0.], [0., 1., 1.], [1., 1., 1.]], [0., 1., 0.]),
        ([[0., 1., 0.], [0., 0., 0.], [0., 0., 1.], [0., 1., 1.]], [-1., 0., 0.]),
        ([[1., 0., 0.], [1., 1., 0.], [1., 1., 1.], [1., 0., 1.]], [1., 0., 0.]),
    ];
    let mut mesh = Mesh {
        diffuse: [1.0; 3],
        ambient: [1.0; 3],
        render: true,
        shadow: true,
        ..Default::default()
    };
    for (corners, normal) in faces {
        let n = mesh.vertices.len() as u32;
        mesh.vertices.extend(corners);
        mesh.normals.extend([normal; 4]);
        mesh.uvs[0].extend([[0.0, 0.0]; 4]);
        mesh.faces.extend([
            Face { vertices: [n, n + 1, n + 2], material: 0 },
            Face { vertices: [n, n + 2, n + 3], material: 0 },
        ]);
    }
    mesh.source = (0..mesh.vertices.len() as u32).collect();
    let mut root = Node::new("cube", NodeKind::Dummy);
    root.children = vec![1];
    let mut m = Node::new("box", NodeKind::Mesh(Box::new(mesh)));
    m.parent = Some(0);
    Model { name: "cube".into(), animation_scale: 1.0, nodes: vec![root, m], ..Default::default() }
}

/// Shadows of High quality (`Renderer::shadow_volumes`: the game's
/// stencil volumes): a cube a metre over a ground, both receiving (as a
/// static placeable on a tile), the sun from the north-east and high, seen
/// from straight above (where the shadow plane fades nothing). Every
/// pixel of the ground in the cube's shadow (found by a ray from the
/// ground to the sun through the cube) is darkened by the opacity, every
/// other one not at all, but at the shadow's edges (a pixel whose corners
/// disagree); the cube's top, lit, not at all; with one sample a pixel
/// and four (the stencil counted per sample: the edges' pixels partly
/// darkened, smooth, where with one they are in or out).
#[test]
fn high_shadows_darken_exactly_the_volume_s_footprint() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let cube = Arc::new(GpuModel::new(&gpu, Arc::new(cube())));
    let sun = Vec3::new(0.8, 0.6, 1.0).normalize();
    let (low, high) = (Vec3::new(-0.5, -0.5, 1.0), Vec3::new(0.5, 0.5, 2.0));
    let scene = |opacity: Option<f32>| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(8.0)))
            },
            Instance {
                receives_shadows: true,
                ..Instance::new(cube.clone(), Mat4::from_translation(low))
            },
        ],
        area: AreaLight { ambient: Vec3::splat(0.2), diffuse: Vec3::splat(0.6), direction: sun },
        shadows: opacity.map(|opacity| mg_render::SunShadows { opacity, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (w, h) = (96u32, 96u32);
    let inverse = (camera.projection(w as f32 / h as f32) * camera.view()).inverse();
    // (Where a ray meets the box, if it does: the distance along it.)
    let hits = |from: Vec3, ray: Vec3| {
        let (mut near, mut far) = (0.0f32, f32::MAX);
        for k in 0..3 {
            if ray[k].abs() < 1e-9 {
                if from[k] < low[k] || from[k] > high[k] {
                    return None;
                }
                continue;
            }
            let (a, b) = ((low[k] - from[k]) / ray[k], (high[k] - from[k]) / ray[k]);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        (near <= far).then_some(near)
    };
    // What a point of the picture (in pixels) sees: the cube's top, or
    // the ground in shadow or lit.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Seen {
        Top,
        Shadowed,
        Lit,
    }
    let seen = |x: f32, y: f32| {
        let ndc = Vec3::new(x / w as f32 * 2.0 - 1.0, 1.0 - y / h as f32 * 2.0, 0.0);
        let near = inverse.project_point3(ndc);
        let ray = (inverse.project_point3(ndc.with_z(0.5)) - near).normalize();
        if hits(near, ray).is_some() {
            return Seen::Top;
        }
        let on = near + ray * (-near.z / ray.z);
        if hits(on, sun).is_some() { Seen::Shadowed } else { Seen::Lit }
    };
    let grey = |p: [u8; 4]| (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0;
    let dir = mg_testkit::output_dir("render");
    // (Four where the device gives them: one on OpenGL, `Gpu::samples`.)
    let mut counts = vec![1, gpu.samples(4)];
    counts.dedup();
    for samples in counts {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        let bare = r.render_image(&gpu, &NoAssets, &scene(None), &camera, w, h);
        r.shadow_volumes = true;
        let high = r.render_image(&gpu, &NoAssets, &scene(Some(0.5)), &camera, w, h);
        save(&high, &dir.join(format!("shadows_high_{samples}.png")));
        let (mut shadowed, mut lit, mut top, mut wrong) = (0, 0, 0, Vec::new());
        // (The ground's pixels at the shadow's edge, partly darkened: with
        // a stencil of four samples a pixel, some; with one, none.)
        let (mut edges, mut partly) = (0, 0);
        for y in 0..h {
            for x in 0..w {
                let (fx, fy) = (x as f32, y as f32);
                let corners = [(fx, fy), (fx + 1.0, fy), (fx, fy + 1.0), (fx + 1.0, fy + 1.0)];
                let kinds = corners.map(|(a, b)| seen(a, b));
                let (was, now) = (grey(bare.pixel(x, y)), grey(high.pixel(x, y)));
                if kinds.iter().any(|k| *k != kinds[0]) {
                    if !kinds.contains(&Seen::Top) {
                        edges += 1;
                        partly += usize::from(now > was * 0.5 + 4.0 && now < was - 4.0);
                    }
                    continue;
                }
                let right = match kinds[0] {
                    Seen::Shadowed => {
                        shadowed += 1;
                        (now - was * 0.5).abs() <= 2.0
                    }
                    Seen::Lit => {
                        lit += 1;
                        (now - was).abs() <= 1.0
                    }
                    Seen::Top => {
                        top += 1;
                        (now - was).abs() <= 1.0
                    }
                };
                if !right {
                    wrong.push((x, y, kinds[0], was, now));
                }
            }
        }
        assert!(shadowed > 100 && lit > 1000 && top > 50, "{shadowed} {lit} {top}");
        if samples == 1 {
            assert_eq!(partly, 0, "one sample: an edge pixel is in or out");
        } else {
            assert!(partly * 3 > edges, "four samples: smooth edges, {partly} of {edges}");
        }
        assert!(
            wrong.is_empty(),
            "{samples} samples: {} wrong, {:?}",
            wrong.len(),
            &wrong[..wrong.len().min(12)]
        );
    }
}

/// High's stencil volumes made apart (`Renderer::volumes_apart`, as the
/// area view has them): a frame never makes a mesh's volume itself. While
/// the making is held, every frame draws the cube without its shadow, its
/// caster counted as waiting, and no volume is kept; let go, the frames
/// after show the shadow as a frame that makes them draws it, to the bit.
/// The renderer keeps the volumes (not the meshes): they are let go of
/// with their model, whichever way they were made.
#[test]
fn high_shadows_volumes_are_made_apart_and_let_go_with_their_model() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let cube = Arc::new(GpuModel::new(&gpu, Arc::new(cube())));
    let scene = move |opacity: Option<f32>| Scene {
        instances: vec![
            Instance {
                receives_shadows: true,
                ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(8.0)))
            },
            Instance {
                receives_shadows: true,
                ..Instance::new(cube.clone(), Mat4::from_translation(Vec3::new(-0.5, -0.5, 1.0)))
            },
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::new(0.8, 0.6, 1.0).normalize(),
        },
        shadows: opacity.map(|opacity| mg_render::SunShadows { opacity, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 12.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (w, h) = (96u32, 96u32);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let samples = gpu.samples(4);
    let bare = Renderer::new(&gpu, format, samples).render_image(
        &gpu,
        &NoAssets,
        &scene(None),
        &camera,
        w,
        h,
    );
    let shadowed = scene(Some(0.5));
    // In the frame (a picture drawn once): the volumes made by it.
    let mut once = Renderer::new(&gpu, format, samples);
    once.shadow_volumes = true;
    let made_in_frame = once.render_image(&gpu, &NoAssets, &shadowed, &camera, w, h);
    assert_eq!(once.drawn.volumes_pending, 0);
    let kept = once.shadow_volumes_kept();
    assert!(kept >= 1, "the cube's volume kept: {kept}");
    assert_ne!(made_in_frame.data, bare.data, "the cube's shadow drawn");
    // Apart, held: no frame makes one.
    let mut r = Renderer::new(&gpu, format, samples);
    r.shadow_volumes = true;
    r.volumes_apart = true;
    r.hold_volumes(true);
    for frame in 0..3 {
        let picture = r.render_image(&gpu, &NoAssets, &shadowed, &camera, w, h);
        assert!(r.drawn.volumes_pending >= 1, "frame {frame}: {:?}", r.drawn);
        assert_eq!(r.shadow_volumes_kept(), 0, "frame {frame}: none made by the frame");
        assert_eq!(picture.data, bare.data, "frame {frame}: drawn without the shadow");
    }
    // Asked apart and still held, then needed by a frame drawn once (apart
    // off): that frame makes them itself, and the late ones are dropped.
    let mut late = Renderer::new(&gpu, format, samples);
    late.shadow_volumes = true;
    late.volumes_apart = true;
    late.hold_volumes(true);
    late.render_image(&gpu, &NoAssets, &shadowed, &camera, w, h);
    assert!(late.drawn.volumes_pending >= 1);
    late.volumes_apart = false;
    let picture = late.render_image(&gpu, &NoAssets, &shadowed, &camera, w, h);
    assert_eq!(late.drawn.volumes_pending, 0);
    assert_eq!(picture.data, made_in_frame.data, "made in the frame though asked apart");
    late.hold_volumes(false);
    late.volumes_apart = true;
    std::thread::sleep(std::time::Duration::from_millis(100));
    for _ in 0..3 {
        let picture = late.render_image(&gpu, &NoAssets, &shadowed, &camera, w, h);
        assert_eq!((late.drawn.volumes_pending, late.shadow_volumes_kept()), (0, kept));
        assert_eq!(picture.data, made_in_frame.data, "the late ones dropped");
    }
    drop(late);
    // Let go: shown in a frame after they are made.
    r.hold_volumes(false);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let picture = loop {
        let picture = r.render_image(&gpu, &NoAssets, &shadowed, &camera, w, h);
        if r.drawn.volumes_pending == 0 {
            break picture;
        }
        assert!(std::time::Instant::now() < deadline, "the volumes never came");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert_eq!(r.shadow_volumes_kept(), kept);
    assert_eq!(picture.data, made_in_frame.data, "as a frame that makes them draws it");
    // The models gone: their volumes let go of at the next frame.
    drop((shadowed, scene));
    for renderer in [&mut r, &mut once] {
        renderer.render_image(&gpu, &NoAssets, &Scene::default(), &camera, w, h);
        assert_eq!(renderer.shadow_volumes_kept(), 0, "let go with their model");
    }
}

/// What the lights' shadows cost at their most: as many creatures as cast
/// them at once ([`mg_render`]'s 16), each with a light, over a ground
/// that receives, at the development machine's screen (3440×1440, 4×
/// MSAA): the frame's time with them and without, printed (`MG_VOLUMES`:
/// at High, the stencil volumes, each light's counted and laid apart).
/// Run by hand:
/// `cargo test --release -p mg-render --test render light_shadows_cost -- --ignored --nocapture`.
#[test]
#[ignore]
fn light_shadows_cost() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let mut instances = vec![Instance {
        receives_shadows: true,
        ..Instance::new(ground.clone(), Mat4::from_scale(Vec3::splat(20.0)))
    }];
    let mut lights = Vec::new();
    for k in 0..16 {
        let at = Vec3::new((k % 4) as f32 * 8.0 - 12.0, (k / 4) as f32 * 8.0 - 12.0, 1.0);
        instances.push(Instance {
            casts_light_shadows: true,
            ..Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(Vec3::splat(0.5), glam::Quat::IDENTITY, at),
            )
        });
        lights.push(
            mg_render::PointLight::new(at + Vec3::new(-3.0, 0.0, 1.0), Vec3::ONE, 10.0, false, 4)
                .casting(true, 10.0, 3.0, 10.0),
        );
    }
    let scene = |on: bool| Scene {
        instances: instances.clone(),
        lights: lights.clone(),
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        light_shadows: on.then_some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera::orbit(Vec3::ZERO, 45.0, -1.2, 0.9);
    let (w, h) = (3440, 1440);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    r.shadow_volumes = std::env::var_os("MG_VOLUMES").is_some();
    let targets = Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4, w, h);
    let wait = || {
        let _ = gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
    };
    for on in [false, true, false, true] {
        let s = scene(on);
        let mut times = Vec::new();
        for _ in 0..40 {
            wait();
            let t = std::time::Instant::now();
            r.render_targets(&gpu, &NoAssets, &s, &camera, &targets);
            wait();
            times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        eprintln!(
            "lights' shadows {on}: {} creatures, frame {:.2} ms (median), {:.2} (quickest tenth)",
            r.drawn.light_shadows, times[20], times[4]
        );
    }
}

/// `Renderer::cap_creature_light_shadows` (Moonglow Client's): off (the
/// toolset's), every creature round a lamp casts its shadow at High; on,
/// the six nearest it; at Fast every one either way.
#[test]
fn a_renderer_caps_the_creatures_at_high_where_asked() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let mut instances = vec![Instance {
        receives_shadows: true,
        ..Instance::new(ground, Mat4::from_scale(Vec3::splat(20.0)))
    }];
    let crowd = mg_render::MAX_CAPPED_LIGHT_SHADOWS + 4;
    for k in 0..crowd {
        // (Round the lamp, each a little farther than the one before.)
        let a = k as f32 * std::f32::consts::TAU / crowd as f32;
        let at = Vec3::new(a.cos(), a.sin(), 0.0) * (2.0 + 0.2 * k as f32) + Vec3::Z;
        instances.push(Instance {
            casts_light_shadows: true,
            object: Some(k as u32),
            ..Instance::new(
                plate.clone(),
                Mat4::from_scale_rotation_translation(Vec3::splat(0.5), glam::Quat::IDENTITY, at),
            )
        });
    }
    let scene = Scene {
        instances,
        lights: vec![
            mg_render::PointLight::new(Vec3::new(0.0, 0.0, 4.0), Vec3::ONE, 10.0, false, 4)
                .casting(true, 10.0, 3.0, 10.0),
        ],
        area: AreaLight {
            ambient: Vec3::splat(0.2),
            diffuse: Vec3::splat(0.6),
            direction: Vec3::Z,
        },
        light_shadows: Some(mg_render::SunShadows { opacity: 0.5, fade_limit: 45.0 }),
        ..Default::default()
    };
    let camera = Camera::orbit(Vec3::ZERO, 20.0, -1.2, 0.9);
    let mut cast = Vec::new();
    for (volumes, cap) in [(true, false), (true, true), (false, false), (false, true)] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.shadow_volumes = volumes;
        r.cap_creature_light_shadows = cap;
        r.render_image(&gpu, &NoAssets, &scene, &camera, 64, 64);
        cast.push(r.drawn.light_shadows);
    }
    let six = mg_render::MAX_CAPPED_LIGHT_SHADOWS;
    assert_eq!(cast, [crowd, six, crowd, crowd], "High, High capped, Fast, Fast capped");
}

/// Puts the draws back as they were when a test that blanked them ends,
/// even by a panic.
struct Unblank;

impl Drop for Unblank {
    fn drop(&mut self) {
        mg_render::guard::blank_draws(false);
    }
}

/// The startup check on whatever GPU the platform has (CI's Windows runner
/// checks Direct3D 12 through Microsoft's Basic Render Driver, its macOS
/// one Metal on Apple's Paravirtual device): it passes, and fails where
/// the draws are made to draw nothing (as Heed's Radeon drew through
/// Direct3D 12), saying what was drawn wrong. Prints its verdicts and
/// times to the test's output whether or not output is captured. A device
/// is opened on the adapter after (the window's, after the check's).
#[test]
fn the_startup_check_passes_and_fails_where_nothing_is_drawn() {
    use std::io::Write;
    // (Blanking every draw: no other test renders meanwhile.)
    mg_testkit::gpu::alone();
    let Some(adapter) = mg_render::headless_adapter() else {
        let _ = writeln!(std::io::stdout(), "startup check: skipped, no GPU adapter");
        return;
    };
    let first = mg_render::probe::probe(&adapter);
    let again = mg_render::probe::probe(&adapter);
    let _ = writeln!(std::io::stdout(), "startup check: {first}");
    let _ = writeln!(std::io::stdout(), "startup check (again): {again}");
    assert!(first.passed(), "{first}");
    assert!(again.passed(), "{again}");
    assert!(!first.blames_backend);
    let blanked = {
        let _unblank = Unblank;
        mg_render::guard::blank_draws(true);
        mg_render::probe::probe(&adapter)
    };
    let _ = writeln!(std::io::stdout(), "startup check (draws blanked): {blanked}");
    assert!(!blanked.passed(), "{blanked}");
    // (A picture compared and found wrong: the backend's doing, recorded.)
    assert!(blanked.blames_backend);
    let why = blanked.outcome.clone().unwrap_err();
    assert!(why.contains("the solid mesh is") && why.contains("the skinned mesh"), "{why}");
    assert!(!why.contains("the background"), "the background is drawn right: {why}");
    // The window's device, on the adapter checked.
    let features = adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC;
    let opened = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: features,
        required_limits: adapter.limits(),
        ..Default::default()
    }));
    assert!(opened.is_ok(), "{:?}", opened.err());
}

/// The watch tells the last depth before the far plane from the plane
/// itself, including on GL where it copies the four floats as bits.
#[test]
fn the_watch_distinguishes_the_last_depth_before_the_far_plane() {
    use mg_render::watch::{COLUMNS, Expected, ROWS, Sampler};
    let Some(gpu) = gpu() else { return };
    let targets = mg_render::Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1, COLUMNS, ROWS);
    let mut sampler = Sampler::new(&gpu, 1);
    for depth in [1.0_f32, 0.0, 1.0_f32.next_down(), 1.0] {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("watch at a known depth"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: 1.0, g: 0.0, b: 1.0, a: 1.0 }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(depth),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        }));
        gpu.submit([encoder.finish()]);
        let n = (COLUMNS * ROWS) as usize;
        sampler.look(&gpu, &targets, Expected(vec![true; n]), 0.0);
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let read = sampler.take(&gpu).unwrap();
        assert_eq!(read.counted(), (n, if depth < 1.0 { n } else { 0 }), "{depth}");
        assert_eq!(read.colors, vec![[1.0, 0.0, 1.0]; n]);
    }
}

/// The watch's look at a target's depth (four samples a pixel, as the area
/// view's): the points of a ground seen are drawn, the sky's are not, and
/// the expectation of the same camera says the same points; with the
/// draws blanked, none is drawn. Prints what a look costs.
#[test]
fn the_watch_reads_what_the_gpu_drew_where_it_was_expected() {
    use mg_render::watch::{self, COLUMNS, ROWS, Sampler};
    use std::io::Write;
    mg_testkit::gpu::alone();
    let Some(gpu) = shared_gpu() else { return };
    // A 40 m ground, as four 10 m tiles a side, seen from its south edge,
    // low: the sky above.
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let tiles: Vec<Vec3> = (0..16)
        .map(|i| Vec3::new((i % 4) as f32 * 10.0 + 5.0, (i / 4) as f32 * 10.0 + 5.0, 0.0))
        .collect();
    let tile = |t: &Vec3| {
        let to = Mat4::from_scale_rotation_translation(
            Vec3::new(5.0, 5.0, 1.0),
            glam::Quat::IDENTITY,
            *t,
        );
        Instance::new(ground.clone(), to)
    };
    let scene = Scene { instances: tiles.iter().map(tile).collect(), ..Default::default() };
    let camera = Camera {
        eye: Vec3::new(20.0, -8.0, 6.0),
        target: Vec3::new(20.0, 20.0, 2.0),
        fov_y: 40f32.to_radians(),
        near: 0.1,
        far: 500.0,
    };
    let (w, h) = (640, 360);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let targets = Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4, w, h);
    let mut sampler = Sampler::new(&gpu, 4);
    let mut look = |sampler: &mut Sampler| {
        r.render_targets(&gpu, &NoAssets, &scene, &camera, &targets);
        let started = std::time::Instant::now();
        let expected = watch::expected(&tiles, &camera, w as f32 / h as f32);
        let expecting = started.elapsed();
        sampler.look(&gpu, &targets, expected, 0.0);
        let looking = started.elapsed() - expecting;
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let taking = std::time::Instant::now();
        let got = sampler.take(&gpu).expect("the look, once the GPU is done");
        (got, [expecting, looking, taking.elapsed()])
    };
    // (What a look costs the frame that takes it, and the one that reads
    // it: the medians of 21.)
    let mut times: Vec<[std::time::Duration; 3]> = Vec::new();
    let mut last = None;
    for _ in 0..21 {
        let (got, t) = look(&mut sampler);
        times.push(t);
        last = Some(got);
    }
    let seen = last.unwrap();
    let (expected, drawn) = (seen.expected.clone(), seen.drawn.clone());
    let median = |k: usize| {
        let mut each: Vec<f64> = times.iter().map(|t| t[k].as_secs_f64() * 1000.0).collect();
        each.sort_by(f64::total_cmp);
        each[each.len() / 2]
    };
    let picture = mg_testkit::output_dir("render").join("watch_ground.png");
    save(&gpu.read_rgba(&targets.color), &picture);
    let (count, of) = watch::counted(&expected, &drawn);
    let _ = writeln!(
        std::io::stdout(),
        "watch: {of} of {count} expected points drawn (of {}); expectation {:.3} ms, look {:.3} \
         ms, read {:.3} ms (medians; the first look {:.3} ms)",
        COLUMNS * ROWS,
        median(0),
        median(1),
        median(2),
        times[0][1].as_secs_f64() * 1000.0,
    );
    let grid = (COLUMNS * ROWS) as usize;
    assert!(count > grid / 4 && count < grid, "{count}");
    assert!(of as f32 >= 0.97 * count as f32, "{of} of {count}");
    // (The sky: the top row neither expected nor drawn.)
    assert!(drawn[..COLUMNS as usize].iter().all(|d| !d));
    assert!(expected.0[..COLUMNS as usize].iter().all(|e| !e));
    let blanked = {
        let _unblank = Unblank;
        mg_render::guard::blank_draws(true);
        look(&mut sampler).0
    };
    let (count, of) = blanked.counted();
    assert_eq!((of, count > 0), (0, true), "nothing drawn where the draws are blanked");
    // The picture's colour at the points: the ground's (white, lit) where
    // it is drawn, the background's (black) elsewhere.
    let colored = seen.colored(scene.background);
    assert!(colored as f32 >= 0.97 * of as f32, "{colored} of {of} drawn points colored");
    assert_eq!(seen.colors[0], [0.0; 3], "the sky's corner: the background");
    assert_eq!(blanked.colored(scene.background), 0);
    // A look the GPU has done is not given up, however long ago it was
    // taken (a view whose next frame comes later than that, its tab
    // behind another: it was dropped unread as lost, and the log said the
    // GPU hadn't given it back): it is there to take.
    sampler.look(&gpu, &targets, seen.expected.clone(), 100.0);
    assert!(sampler.busy());
    assert!(!sampler.give_up(&gpu, 100.0 + watch::LOST - 0.5), "not yet, done or not");
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    assert!(!sampler.give_up(&gpu, 100.0 + watch::LOST + 1.0));
    assert!(sampler.busy());
    let late = sampler.take(&gpu).expect("the look, read late");
    assert_eq!(late.counted(), blanked.counted(), "of the targets as last drawn");
    assert!(!sampler.busy() && !sampler.give_up(&gpu, 1e6), "none under way");
}

/// Write every entry point as Direct3D 12 does, including a vertex stage
/// with each fragment stage it can be paired with. Check both FXC's 5.1
/// and the shader models wgpu can give DXC. When the compilers are at
/// hand, also compile the result under Wine, checking the signatures on
/// the DXC objects as we do for the game's shaders.
#[test]
fn moonglow_s_own_shaders_are_written_in_hlsl_as_direct3d_12_writes_them() {
    use mg_testkit::hlsl;
    use naga::back::hlsl::ShaderModel;

    let mut models = vec![ShaderModel::V5_1];
    models.extend_from_slice(hlsl::DXC_SHADER_MODELS);
    for model in models {
        let fxc = model == ShaderModel::V5_1;
        let name = if fxc { "FXC" } else { "DXC" };
        let version = model.to_str();
        let root = if fxc { "hlsl/own".into() } else { format!("hlsl/own/dxc-{version}") };
        let dir = mg_testkit::output_dir(&root);
        let written = own_hlsl(&dir, model);
        let compiler = if fxc { hlsl::d3dcompiler() } else { hlsl::dxc_dir() };
        let Some(compiler) = compiler else {
            eprintln!("{name} unavailable, {version} written only");
            continue;
        };
        let compiled = if fxc {
            hlsl::fxc(&compiler, &dir, &written)
        } else {
            hlsl::dxc(&compiler, &dir, &written)
        }
        .unwrap();
        assert_eq!(compiled.len(), written.len());
        let failed: Vec<String> = compiled
            .iter()
            .filter(|c| !c.ok)
            .map(|c| format!("{}: {}", c.file.display(), c.message))
            .collect();
        assert!(failed.is_empty(), "{name} at {version} failed: {failed:#?}");
        eprintln!("{name} at {version}: {} of {} compiled", compiled.len(), written.len());
    }
}

fn own_hlsl(
    dir: &std::path::Path,
    model: naga::back::hlsl::ShaderModel,
) -> Vec<(std::path::PathBuf, String, String)> {
    use mg_testkit::hlsl;
    use naga::ShaderStage;
    let mut failures = Vec::new();
    let mut written = Vec::new();
    for (name, source) in mg_render::wgsl_sources() {
        let module =
            naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
        let options = hlsl::options_at(&hlsl::groups_of(&module), model);
        let entries: Vec<(ShaderStage, String)> =
            module.entry_points.iter().map(|e| (e.stage, e.name.clone())).collect();
        let fragments: Vec<&String> =
            entries.iter().filter(|(s, _)| *s == ShaderStage::Fragment).map(|(_, n)| n).collect();
        for (stage, entry) in &entries {
            // (A vertex stage with each fragment stage it may be paired with.)
            let with: Vec<Option<&String>> = match stage {
                ShaderStage::Vertex if !fragments.is_empty() => {
                    fragments.iter().map(|f| Some(*f)).collect()
                }
                _ => vec![None],
            };
            for fs in with {
                let label = match fs {
                    Some(f) => format!("{name}.{entry}.{f}"),
                    None => format!("{name}.{entry}"),
                };
                let fragment = fs.map(|f| (&module, f.as_str()));
                match hlsl::write(&module, *stage, entry, fragment, &options) {
                    Ok((text, ep)) => {
                        let file = dir.join(format!("{label}.hlsl"));
                        std::fs::write(&file, text).unwrap();
                        written.push((file, ep, hlsl::profile_at(*stage, model)));
                    }
                    Err(e) => failures.push(format!("{label}: {e}")),
                }
            }
        }
    }
    assert!(failures.is_empty(), "not written in HLSL: {failures:#?}");
    assert!(written.len() >= 20, "{} written", written.len());
    eprintln!("{} stages written in HLSL, in {}", written.len(), dir.display());
    written
}

/// Moonglow's own shaders (each WGSL source the renderer makes, at one
/// sample a pixel and four) written in GLSL as wgpu's OpenGL back end has
/// naga write them (GLSL 4.30, its flags, a binding for each resource),
/// every entry point: what naga can't write, OpenGL can't draw, and this
/// shows without OpenGL. (A depth texture read with `textureLoad` was one:
/// naga makes it a shadow sampler, which GLSL can't fetch a texel from;
/// `framebuffer::DEPTH_READ`.) In `target/test-output/glsl/own/`.
#[test]
fn moonglow_s_own_shaders_are_written_in_glsl_as_opengl_writes_them() {
    use naga::back::glsl;
    let dir = mg_testkit::output_dir("glsl/own");
    let (mut failures, mut written) = (Vec::new(), 0);
    for (name, source) in mg_render::wgsl_sources() {
        let module =
            naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut binding_map = glsl::BindingMap::default();
        for (k, b) in module.global_variables.iter().filter_map(|(_, g)| g.binding).enumerate() {
            binding_map.insert(b, k as u8);
        }
        let options = glsl::Options {
            version: glsl::Version::Desktop(430),
            writer_flags: glsl::WriterFlags::ADJUST_COORDINATE_SPACE
                | glsl::WriterFlags::FORCE_POINT_SIZE,
            binding_map,
            ..Default::default()
        };
        for ep in &module.entry_points {
            let pipeline = glsl::PipelineOptions {
                shader_stage: ep.stage,
                entry_point: ep.name.clone(),
                multiview: None,
            };
            let mut text = String::new();
            let label = format!("{name}.{}", ep.name);
            match glsl::Writer::new(
                &mut text,
                &module,
                &info,
                &options,
                &pipeline,
                Default::default(),
            )
            .and_then(|mut w| w.write())
            {
                Ok(_) => {
                    std::fs::write(dir.join(format!("{label}.glsl")), text).unwrap();
                    written += 1;
                }
                Err(e) => failures.push(format!("{label}: {e}")),
            }
        }
    }
    assert!(failures.is_empty(), "not written in GLSL: {failures:#?}");
    assert!(written >= 20, "{written} written");
    eprintln!("{written} stages written in GLSL, in {}", dir.display());
}

/// The lit check (a lit, textured quad as a tile is drawn, by Moonglow's
/// own shader and by the game's `vslit`/`fslit`: here the ones this test
/// writes): it passes; a game's program that draws nothing (black) fails
/// the game's part alone; one whose pipeline the backend refuses falls
/// back, said as such; and with every draw blanked, Moonglow's own part
/// fails. Prints its verdicts and times.
#[test]
fn the_lit_check_draws_a_lit_mesh_both_ways() {
    use std::io::Write;

    // (Programs made to fail, draws blanked: no other test renders.)
    mg_testkit::gpu::alone();
    let Some(gpu) = shared_gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    let lit = mg_render::probe::probe_lit(&gpu, &assets, None);
    let _ = writeln!(std::io::stdout(), "lit check: {lit}");
    assert_eq!(lit.own, Ok(()), "{lit}");
    assert_eq!(lit.game, Some(Ok(())), "{lit}");
    assert!(!lit.game_fails());
    assert!(lit.own_color.is_some() && lit.game_color.is_some(), "{lit}");
    assert!(lit.overridden.is_empty(), "{lit}");
    // The game's program drawing black: the game's part fails.
    let mut black = TestAssets::default();
    authored_lit_pair(&mut black);
    let fs =
        "#define SHADER_TYPE 2\nvoid main ()\n{\n    gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0);\n}\n";
    black.shaders.insert("fslit".into(), fs.into());
    let wrong = mg_render::probe::probe_lit(&gpu, &black, None);
    let _ = writeln!(std::io::stdout(), "lit check (the game's drawing black): {wrong}");
    assert_eq!(wrong.own, Ok(()));
    assert!(matches!(&wrong.game, Some(Err(e)) if e.contains("not red")), "{wrong}");
    assert!(wrong.game_fails());
    assert!(mg_render::probe::Lit::drew_nothing(wrong.game_color), "{wrong}");
    assert!(!mg_render::probe::Lit::drew_nothing(wrong.own_color), "{wrong}");
    let _unfail = Unfail;
    // Its pipeline refused: Moonglow's own draws the mesh.
    mg_render::guard::fail_program(Some("fslit"));
    let refused = mg_render::probe::probe_lit(&gpu, &assets, None);
    let _ = writeln!(std::io::stdout(), "lit check (the game's refused): {refused}");
    assert_eq!((&refused.own, &refused.game), (&Ok(()), &None));
    assert!(refused.fell_back.as_ref().is_some_and(|w| w.contains("made_to_fail")), "{refused}");
    assert!(!refused.game_fails());
    mg_render::guard::fail_program(None);
    // Nothing drawn at all.
    mg_render::guard::blank_draws(true);
    let blanked = mg_render::probe::probe_lit(&gpu, &assets, None);
    let _ = writeln!(std::io::stdout(), "lit check (draws blanked): {blanked}");
    assert!(blanked.own.as_ref().is_err_and(|e| e.contains("not red")), "{blanked}");
    assert!(!blanked.game_fails(), "Moonglow's own fails too: not the game's to blame");
    assert!(!blanked.panicked && !lit.panicked);
    mg_render::guard::blank_draws(false);
    // The game's draw panicking, after Moonglow's own drew right: the
    // game's part fails (it was put on Moonglow's own shader, the notice
    // said that drew the mesh in the wrong colors, and the game's shaders
    // stayed on for the area view to panic in).
    struct Panicking(TestAssets);
    impl mg_render::Assets for Panicking {
        fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
            self.0.texture(name)
        }
        fn game_shader(&self, _: &str) -> Option<String> {
            assert!(mg_render::guard::checking(), "a check's panic, told apart from a crash");
            panic!("made to panic")
        }
    }
    let mut pair = TestAssets::default();
    authored_lit_pair(&mut pair);
    let panicked = mg_render::probe::probe_lit(&gpu, &Panicking(pair), None);
    let _ = writeln!(std::io::stdout(), "lit check (the game's draw panicking): {panicked}");
    assert_eq!(panicked.own, Ok(()), "{panicked}");
    assert!(panicked.game_fails() && panicked.panicked, "{panicked}");
    assert_eq!(panicked.game, Some(Err("it panicked: made to panic".into())));
    assert!(!mg_render::guard::checking());
}

/// A device lost (the driver reset or updated, the GPU removed) is told:
/// wgpu takes every call after in silence, and tells no error handler.
/// Here the device is closed, which loses it as the driver would.
#[test]
fn a_lost_device_is_told_once() {
    // (The loss is the process's to take: no other test's device is the
    // application's meanwhile.)
    mg_testkit::gpu::alone();
    let Some(gpu) = Gpu::headless() else { return };
    mg_render::guard::note_gpu_errors(&gpu.device);
    assert_eq!(mg_render::guard::take_device_loss(), None);
    gpu.device.destroy();
    let _ = gpu.device.poll(wgpu::PollType::Poll);
    let lost = mg_render::guard::take_device_loss();
    assert_eq!(lost.as_deref(), Some("it was closed"));
    let _ = gpu.device.poll(wgpu::PollType::Poll);
    assert_eq!(mg_render::guard::take_device_loss(), None, "told once");
}

/// A texture read with derivatives (`textureSample`) in a loop whose count
/// varies from pixel to pixel: the construct of the game's `fslit_nm` and
/// `fslit_sm_nm`, which read their height map step by step, as many steps
/// as the view's angle and distance ask (`inc_displacement`'s
/// `fIterations`). FXC must unroll such a loop and can't (X3570, then
/// X3511); DXC compiles it. (A count that is a uniform alone FXC compiles:
/// tried, 2026-10-28.) The count is a uniform (4) times the texture
/// coordinate across the target: 2 in the middle, where two reads of a
/// texture of one color, added and quartered, give half the color.
const DERIVATIVE_LOOP: &str = r#"
struct Steps { count: u32, step: f32, unused: vec2<u32> }
@group(0) @binding(0) var<uniform> steps: Steps;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;

struct Out { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    let xy = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var out: Out;
    out.position = vec4<f32>(xy * 2.0 - 1.0, 0.0, 1.0);
    out.uv = xy;
    return out;
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    var sum = vec4<f32>(0.0);
    var uv = in.uv;
    let count = u32(in.uv.x * f32(steps.count));
    for (var i = 0u; i < count; i++) {
        sum += textureSample(image, linear, uv);
        uv += vec2<f32>(steps.step, 0.0);
    }
    return sum * 0.25;
}
"#;

/// The texture's one color, and what [`DERIVATIVE_LOOP`] draws of it (two
/// reads, quartered).
const LOOP_TEXEL: [u8; 4] = [204, 102, 254, 254];
const LOOP_DRAWN: [u8; 4] = [102, 51, 127, 127];

/// [`DERIVATIVE_LOOP`] made into a pipeline and drawn on `gpu`: the color
/// in the middle of what was drawn, or what the backend said making the
/// pipeline (Direct3D 12 with FXC: an internal error, X3511).
fn derivative_loop_drawn(gpu: &Gpu) -> Result<[u8; 4], String> {
    let device = &gpu.device;
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("derivative_loop"),
        source: wgpu::ShaderSource::Wgsl(DERIVATIVE_LOOP.into()),
    });
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("derivative_loop"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let said: Vec<String> = [internal, validation]
        .into_iter()
        .filter_map(|scope| pollster::block_on(scope.pop()))
        .map(|e| e.to_string())
        .collect();
    if !said.is_empty() {
        return Err(said.join("; "));
    }
    let size = |side| wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 };
    let image = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("derivative_loop image"),
        size: size(4),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        image.as_image_copy(),
        &LOOP_TEXEL.repeat(16),
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(16), rows_per_image: None },
        size(4),
    );
    let mut steps = [0u8; 16];
    steps[..4].copy_from_slice(&4u32.to_le_bytes());
    steps[4..8].copy_from_slice(&0.05f32.to_le_bytes());
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("derivative_loop steps"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&uniform, 0, &steps);
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let image_view = image.create_view(&Default::default());
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("derivative_loop"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&image_view),
            },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
        ],
    });
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("derivative_loop target"),
        size: size(8),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("derivative_loop"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    gpu.queue.submit([encoder.finish()]);
    let read = gpu.try_read_rgba(&target)?;
    let at = (4 * 8 + 4) * 4;
    Ok(read.data[at..at + 4].try_into().unwrap())
}

/// The construct FXC can't compile ([`DERIVATIVE_LOOP`]) on whatever GPU
/// the platform has: where Direct3D 12 compiles with DXC (the
/// `dxcompiler.dll` beside the program: on CI's Windows runner, the
/// pinned release put beside the test binaries, `MOONGLOW_REQUIRE_DXC=1`),
/// and on Vulkan and Metal, it compiles and draws right; where Direct3D 12
/// compiles with FXC (no `dxcompiler.dll`), its pipeline is refused with
/// X3511. Which compiler and what came of it is printed to the test's
/// output whether or not output is captured.
#[test]
fn a_texture_read_in_a_loop_of_a_varying_count_compiles_and_draws() {
    use std::io::Write;
    mg_testkit::gpu::hold();
    let compiler = mg_render::dx12::compiler();
    let require_dxc = std::env::var_os("MOONGLOW_REQUIRE_DXC").is_some_and(|v| v == "1");
    let Some(adapter) = mg_render::headless_adapter() else {
        let _ = writeln!(std::io::stdout(), "compiler check: skipped, no GPU adapter");
        assert!(!require_dxc, "MOONGLOW_REQUIRE_DXC=1 but no GPU adapter ({compiler})");
        return;
    };
    let info = adapter.get_info();
    let backend = mg_render::backend::backend_name(info.backend);
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
        .expect("a device on the headless adapter");
    let gpu = Gpu::new(device, queue);
    let drawn = derivative_loop_drawn(&gpu);
    let what = match &drawn {
        Ok(c) => format!("compiled and drawn {c:?} (right: {LOOP_DRAWN:?})"),
        Err(e) => format!("refused: {e}"),
    };
    let _ = writeln!(
        std::io::stdout(),
        "compiler check: {backend} on {}; {compiler}; {what}",
        info.name
    );
    if require_dxc {
        assert_eq!(info.backend, wgpu::Backend::Dx12, "MOONGLOW_REQUIRE_DXC=1: {backend}");
        assert!(compiler.is_dxc(), "MOONGLOW_REQUIRE_DXC=1: {compiler}");
    }
    let fxc = info.backend == wgpu::Backend::Dx12
        && matches!(compiler, mg_render::dx12::ShaderCompiler::Fxc(_))
        || matches!(compiler, mg_render::dx12::ShaderCompiler::Environment(v)
            if v.eq_ignore_ascii_case("fxc"));
    if fxc && info.backend == wgpu::Backend::Dx12 {
        let why = drawn.expect_err("FXC compiled the loop");
        assert!(why.contains("X3511"), "{why}");
        return;
    }
    let color = drawn.unwrap_or_else(|e| panic!("{backend}, {compiler}: {e}"));
    for (got, want) in color.iter().zip(LOOP_DRAWN) {
        assert!(got.abs_diff(want) <= 2, "drawn {color:?}, not {LOOP_DRAWN:?}");
    }
}

/// [`DERIVATIVE_LOOP`] written in HLSL as Direct3D 12 writes it: at shader
/// model 5.1, where `MOONGLOW_D3DCOMPILER` names Microsoft's
/// `d3dcompiler_47.dll`, FXC refuses its fragment stage (X3511); at 6.0
/// and the later models DXC is given, where `MOONGLOW_DXC` names a DXC
/// release's `bin/x64`, `dxcompiler.dll` alone (no `dxil.dll`) compiles
/// and signs both stages. Both under Wine (`tools/dx12`). In
/// `target/test-output/hlsl/loop/`.
#[test]
fn fxc_refuses_the_loop_and_dxc_compiles_it() {
    use mg_testkit::hlsl;
    use naga::ShaderStage;
    let dir = mg_testkit::output_dir("hlsl/loop");
    let module = naga::front::wgsl::parse_str(DERIVATIVE_LOOP).unwrap();
    let groups = hlsl::groups_of(&module);
    let write = |model: naga::back::hlsl::ShaderModel| {
        let options = hlsl::options_at(&groups, model);
        let mut written = Vec::new();
        for (stage, entry, fragment) in [
            (ShaderStage::Vertex, "vs", Some((&module, "fs"))),
            (ShaderStage::Fragment, "fs", None),
        ] {
            let (text, ep) = hlsl::write(&module, stage, entry, fragment, &options).unwrap();
            let file = dir.join(format!("{entry}.{}.hlsl", model.to_str()));
            std::fs::write(&file, text).unwrap();
            written.push((file, ep, hlsl::profile_at(stage, model)));
        }
        written
    };
    let fxc_written = write(naga::back::hlsl::ShaderModel::V5_1);
    let dxc_written: Vec<_> = hlsl::DXC_SHADER_MODELS.iter().flat_map(|&m| write(m)).collect();
    match hlsl::d3dcompiler() {
        Some(dll) => {
            let compiled = hlsl::fxc(&dll, &dir, &fxc_written).unwrap();
            for c in &compiled {
                eprintln!(
                    "FXC {} {}: {}",
                    if c.ok { "OK  " } else { "FAIL" },
                    c.file.display(),
                    c.message
                );
            }
            assert!(compiled[0].ok, "FXC: the vertex stage: {}", compiled[0].message);
            assert!(!compiled[1].ok, "FXC compiled the loop");
            assert!(compiled[1].message.contains("X3511"), "{}", compiled[1].message);
        }
        None => eprintln!("FXC not run: MOONGLOW_D3DCOMPILER names no d3dcompiler_47.dll"),
    }
    match hlsl::dxc_dir() {
        Some(dxc) => {
            let compiled = hlsl::dxc(&dxc, &dir, &dxc_written).unwrap();
            for c in &compiled {
                eprintln!(
                    "DXC {} {}: {}",
                    if c.ok { "OK  " } else { "FAIL" },
                    c.file.display(),
                    c.message
                );
            }
            let failed: Vec<_> = compiled.iter().filter(|c| !c.ok).collect();
            assert!(failed.is_empty(), "DXC: {failed:#?}");
        }
        None => {
            eprintln!("DXC not run: MOONGLOW_DXC names no folder of dxc.exe and dxcompiler.dll")
        }
    }
}

/// A material naming a geometry program alone (`customshaderGS`, no
/// `customshaderVS` and `FS`) is drawn as if it named none, by the stock
/// pair, as the client draws it (`program_choice_in_the_client`'s "mtr gs
/// alone", 2026-10-29); beside a pair the client runs it (one that emits
/// nothing hid its card there), which wgpu has no stage for: reported, and
/// drawn with Moonglow's own shader.
#[test]
fn a_geometry_program_named_alone_is_ignored_as_the_client_ignores_it() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.opaque("red", [255, 0, 0]);
    assets.shaders.insert("inc_platform".into(), PLATFORM_INC.into());
    for name in ["vslit", "vsmine"] {
        assets.shaders.insert(name.into(), PLATFORM_VS.into());
    }
    for name in ["fslit", "fsmine"] {
        assets.shaders.insert(name.into(), PLATFORM_FS.into());
    }
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "red", Vec3::new(0.0, 0.0, 1.0), 1.0)],
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut draw = |mtr_text: &str| {
        assets.materials.insert("red".into(), mg_image::mtr::Mtr::parse(mtr_text.as_bytes()));
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        r.render_image(&gpu, &assets, &scene, &camera, 64, 64);
        (r.drawn.game, r.game_shader_failures().to_vec())
    };
    let (game, failures) = draw("texture0 red\ncustomshaderGS gsnothing\n");
    assert_eq!((game, failures), (1, vec![]), "alone: the stock pair");
    let (game, failures) = draw(
        "texture0 red\ncustomshaderVS vsmine\ncustomshaderFS fsmine\ncustomshaderGS gsnothing\n",
    );
    assert_eq!(game, 0, "beside a pair: Moonglow's own shader");
    assert!(failures.iter().any(|(what, _)| what == "gsnothing"), "{failures:?}");
}

/// A cut-out (`blending punchthrough`) whose mesh's alpha is under 1 is
/// drawn solid and cut, not blended, as the client draws one
/// (`client_render.rs`'s `reading_see_through_cut_out`: a disc of `alpha
/// 0.5` opaque, the floor not showing through), whichever shader draws
/// it; an instance drawn see-through still is.
#[test]
fn a_cut_out_s_mesh_alpha_does_not_blend_it() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("cut", [200, 200, 200, 255]);
    assets.txis.insert("cut".into(), mg_image::txi::Txi::parse(b"blending punchthrough\n"));
    let area = AreaLight { ambient: Vec3::splat(0.5), diffuse: Vec3::ZERO, ..Default::default() };
    for game in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = game;
        let mut shot = |alpha: f32, opacity: f32| {
            let mut m = quad();
            let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
            mesh.textures[0] = Some("cut".into());
            m.nodes[1].controllers.push(mg_mdl::Controller::constant("alpha", &[alpha]));
            let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
            let camera = Camera {
                eye: Vec3::new(0.0, -0.5, 4.0),
                target: Vec3::ZERO,
                fov_y: 0.8,
                near: 0.1,
                far: 100.0,
            };
            let instance = Instance { opacity, ..Instance::new(model, Mat4::IDENTITY) };
            let scene = Scene {
                instances: vec![instance],
                area,
                background: [1.0, 0.0, 0.0],
                ..Default::default()
            };
            r.render_image(&gpu, &assets, &scene, &camera, 32, 32).pixel(16, 16)
        };
        let solid = shot(1.0, 1.0);
        assert_eq!(shot(0.5, 1.0), solid, "mesh alpha 0.5: solid (game's programs: {game})");
        assert_ne!(shot(1.0, 0.5), solid, "an instance at half opacity is blended ({game})");
    }
}

/// A cut-out texture (`blending punchthrough`) on a mesh of
/// `transparencyhint 1` is drawn solid, as without the hint: the client
/// draws its texels of alpha 0.2 to 1 opaque, hiding what is behind
/// (`client_render`'s `soft::reading_punch_cut`, 2026-11-27). Bound
/// through an MTR it is a cut-out by the MTR's TXI (of its name), not
/// its texture's: blended by its alpha without one, the MTR's
/// `transparency 1` or not. Whichever shader draws it.
#[test]
fn a_cut_out_with_a_transparency_hint_is_solid() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    // (The game's path: a program giving the texture's alpha, which the
    // test pair's `fslit` leaves at 1.)
    assets.shaders.insert(
        "fslit".into(),
        "#define SHADER_TYPE 2\nuniform sampler2D texUnit0;\nvarying vec2 vUv;\n\
         void main ()\n{\n    gl_FragColor = texture2D(texUnit0, vUv);\n}\n"
            .into(),
    );
    let punch = mg_image::txi::Txi::parse(b"blending punchthrough\n");
    for name in ["punch", "plain"] {
        assets.solid(name, [200, 200, 200, 128]);
    }
    for name in ["punch", "punchg", "punchi"] {
        assets.txis.insert(name.into(), punch.clone());
    }
    // (Of the TXI's texture, of a texture of none.)
    let mtrs = [
        ("punchm", "punch", "transparency 1\n"),
        ("punche", "punch", ""),
        ("punchg", "plain", ""),
        ("punchi", "plain", "transparency 1\n"),
    ];
    for (mtr, texture, lines) in mtrs {
        let text = format!("texture0 {texture}\n{lines}");
        assets.materials.insert(mtr.into(), mg_image::mtr::Mtr::parse(text.as_bytes()));
    }
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    // (bitmap, hint, drawn solid)
    let kinds = [
        ("punch", 0, true),
        ("punch", 1, true),
        ("plain", 1, false),
        ("punchm", 0, false),
        ("punchm", 1, false),
        ("punche", 0, false),
        ("punchg", 0, true),
        ("punchi", 1, true),
    ];
    for game in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = game;
        for (bitmap, hint, solid) in kinds {
            let mut m = quad();
            let NodeKind::Mesh(mesh) = &mut m.nodes[1].kind else { unreachable!() };
            mesh.textures[0] = Some(bitmap.into());
            mesh.transparency_hint = hint;
            let model = Arc::new(GpuModel::new(&gpu, Arc::new(m)));
            let mut shot = |background: [f32; 3]| {
                let instances = vec![Instance::new(model.clone(), Mat4::IDENTITY)];
                let scene = Scene { instances, background, ..Default::default() };
                r.render_image(&gpu, &assets, &scene, &camera, 32, 32).pixel(16, 16)
            };
            let (on_red, on_blue) = (shot([1.0, 0.0, 0.0]), shot([0.0, 0.0, 1.0]));
            let what =
                format!("{bitmap}, hint {hint}, game's programs {game}: {on_red:?} {on_blue:?}");
            assert_eq!(on_red == on_blue, solid, "{what}");
        }
        assert_eq!(r.game_shader_failures(), &[]);
    }
}

/// Textures no frame has drawn for a while are let go of once there is
/// more of them than is kept (`Renderer::set_stale_textures_kept`), the
/// longest unused first, with what binds them; one drawn again is read
/// again and drawn as before, and what a frame draws is never let go of.
#[test]
fn textures_not_drawn_lately_are_let_go_of_past_what_is_kept() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    assets.solid("red", [230, 30, 30, 255]);
    assets.solid("blue", [30, 30, 230, 255]);
    let scene = |textures: &[&str]| Scene {
        instances: (textures.iter().enumerate())
            .map(|(i, t)| standing_quad(&gpu, t, Vec3::new(i as f32 * 1.2 - 0.6, 0.0, 0.0), 1.0))
            .collect(),
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -4.0, 0.5),
        target: Vec3::new(0.0, 0.0, 0.5),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let (red, blue) = (scene(&["red"]), scene(&["blue"]));
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let red_first = r.render_image(&gpu, &assets, &red, &camera, 32, 32);
    r.render_image(&gpu, &assets, &blue, &camera, 32, 32);
    let both = r.texture_memory();
    assert!(both.textures >= 2 && both.bytes > 0, "{both:?}");
    // Frames of `scene` for 40 s of the clock, one every 10 s.
    let frames = |r: &mut Renderer, scene: &Scene| {
        for _ in 0..4 {
            r.age_textures(std::time::Duration::from_secs(10));
            r.render_image(&gpu, &assets, scene, &camera, 32, 32);
        }
    };
    // Kept as long as no more is stale than is kept (by default, a GB).
    frames(&mut r, &blue);
    assert_eq!(r.texture_memory().let_go, 0, "within what is kept");
    // None kept stale: red goes, blue (drawn) stays.
    r.set_stale_textures_kept(0);
    frames(&mut r, &blue);
    let after = r.texture_memory();
    assert_eq!(after.let_go, 1, "red let go of: {after:?}");
    assert_eq!(after.textures, both.textures - 1);
    assert_eq!(after.stale, 0);
    // Red drawn again: read again, the picture as before.
    let red_again = r.render_image(&gpu, &assets, &red, &camera, 32, 32);
    assert_eq!(red_again.data, red_first.data, "drawn as before");
    assert_eq!(r.texture_memory().textures, both.textures);
    // Both drawn in every frame: neither goes, however long.
    let together = scene(&["red", "blue"]);
    frames(&mut r, &together);
    assert_eq!(r.texture_memory().let_go, 1, "what is drawn is kept");
}

/// A texture limit (`Gpu::set_texture_limit`) uploads a texture at most
/// so large a side: an RGBA8 one made smaller with its smaller levels
/// below, a BC one from the first of its own levels within the limit; a
/// BC one without its smaller levels as it is; none larger than it is.
#[test]
fn a_texture_limit_leaves_out_the_levels_over_it() {
    let Some(gpu) = gpu() else { return };
    let gpu = Gpu::new(gpu.device.clone(), gpu.queue.clone());
    let rgba = mg_image::Rgba { width: 64, height: 32, data: vec![200; 64 * 32 * 4] };
    let rgba = rgba.into_texture(false);
    let bc = |levels: usize| mg_image::Texture {
        width: 64,
        height: 64,
        format: mg_image::Format::Bc1,
        mips: (0..levels).map(|i| vec![0u8; ((64 >> i) / 4usize).max(1).pow(2) * 8]).collect(),
        has_alpha: false,
        alpha_mean: None,
    };
    let up = |t: &mg_image::Texture, mipmaps| {
        let g = mg_render::texture::GpuTexture::upload(&gpu, "limited", t, mipmaps);
        (g.texture.width(), g.texture.height(), g.texture.mip_level_count(), g.bytes())
    };
    let whole = up(&rgba, true);
    assert_eq!((whole.0, whole.1, whole.2), (64, 32, 7));
    gpu.set_texture_limit(Some(16));
    assert_eq!(gpu.texture_limit(), Some(16));
    let small = up(&rgba, true);
    assert_eq!((small.0, small.1, small.2), (16, 8, 5), "64 and 32 left out");
    assert!(small.3 * 15 < whole.3, "a sixteenth of the memory: {small:?} of {whole:?}");
    let one = up(&rgba, false);
    assert_eq!((one.0, one.1, one.2), (16, 8, 1), "one level, within the limit");
    if gpu.bc_textures() {
        // (Levels of 64, 32, 16, 8, 4: from 16.)
        let b = up(&bc(5), true);
        assert_eq!((b.0, b.1, b.2), (16, 16, 3));
        let b = up(&bc(1), true);
        assert_eq!((b.0, b.1, b.2), (64, 64, 1), "no smaller level: as it is");
    }
    gpu.set_texture_limit(Some(4096));
    assert_eq!(up(&rgba, true), whole, "within the limit: as it is");
    gpu.set_texture_limit(None);
    assert_eq!(up(&rgba, true), whole);
}

/// A texture `side` texels square whose red is its u and green its v (the
/// texel a pixel samples, read back from its colour).
fn uv_texture(side: u32) -> mg_image::Texture {
    let level = |i: u32| ((i as f32 + 0.5) / side as f32 * 255.0).round() as u8;
    let mut data = Vec::new();
    for y in 0..side {
        for x in 0..side {
            data.extend([level(x), level(y), 0, 255]);
        }
    }
    mg_image::Rgba { width: side, height: side, data }.into_texture(false)
}

/// How far a rippling card's picture is pushed about (texels: the RMS and
/// 95th percentile of each pixel's push less its mean over the pictures)
/// and how fast it changes (texels a second, between pictures 0.2 s
/// apart), as `ripple2.py` reads the client's pictures in `batch6_ripple`:
/// Moonglow's own shader, a texture `side` texels square with TXI `txi`
/// (unlit, `decal 1`), over 20 s.
fn ripple_measured(gpu: &Gpu, side: u32, txi: &str) -> (f32, f32, f32) {
    const PX: u32 = 192;
    let mut assets = TestAssets::default();
    assets.textures.insert("card".into(), uv_texture(side));
    assets.textures.insert("still".into(), uv_texture(side));
    let parse = |t: &str| mg_image::txi::Txi::parse(t.as_bytes());
    assets.txis.insert("card".into(), parse(&format!("decal 1\n{txi}")));
    assets.txis.insert("still".into(), parse("decal 1\n"));
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let card = |texture: &str| {
        let mut model = quad();
        let NodeKind::Mesh(m) = &mut model.nodes[1].kind else { unreachable!() };
        m.textures[0] = Some(texture.into());
        m.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let model = Arc::new(GpuModel::new(gpu, Arc::new(model)));
        // (Standing, facing the camera to the south.)
        Instance::new(model, Mat4::from_rotation_x(90f32.to_radians()))
    };
    // (Seen square on from far off: the card fills the picture, the
    // texture magnified.)
    let camera = Camera {
        eye: Vec3::new(0.0, -20.0, 0.0),
        target: Vec3::ZERO,
        fov_y: 2.0 * (0.9f32 / 20.0).atan(),
        near: 1.0,
        far: 100.0,
    };
    let targets = Targets::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1, PX, PX);
    let mut shot = |scene: &Scene| {
        r.render_targets(gpu, &assets, scene, &camera, &targets);
        let img = gpu.read_rgba(&targets.color);
        let sampled: Vec<[f32; 2]> = (0..PX * PX)
            .map(|i| {
                let p = img.pixel(i % PX, i / PX);
                [f32::from(p[0]) / 255.0 * side as f32, f32::from(p[1]) / 255.0 * side as f32]
            })
            .collect();
        (img, sampled)
    };
    let mut scene = Scene { instances: vec![card("still")], ..Default::default() };
    let (_, still) = shot(&scene);
    scene.instances[0] = card("card");
    let wrap = |d: f32| (d + side as f32 / 2.0).rem_euclid(side as f32) - side as f32 / 2.0;
    let mut pushes: Vec<Vec<[f32; 2]>> = Vec::new();
    // (0.2 s apart, as the client's pictures were read: the change a
    // second is the distance between two pictures over their interval,
    // and the client's figures are of 0.2 s.)
    let dt = 0.2_f32;
    for k in 0..100 {
        scene.time = k as f32 * dt;
        let (img, sampled) = shot(&scene);
        if k == 0 {
            save(
                &img,
                &mg_testkit::output_dir("render").join(format!("ripple_{side}_{}.png", txi.len())),
            );
        }
        pushes.push(
            sampled
                .iter()
                .zip(&still)
                .map(|(s, o)| [wrap(s[0] - o[0]), wrap(s[1] - o[1])])
                .collect(),
        );
    }
    let n = pushes.len() as f32;
    let mean: Vec<[f32; 2]> = (0..pushes[0].len())
        .map(|i| {
            let s = pushes.iter().fold([0.0, 0.0], |a, p| [a[0] + p[i][0], a[1] + p[i][1]]);
            [s[0] / n, s[1] / n]
        })
        .collect();
    let mut off: Vec<f32> = pushes
        .iter()
        .flat_map(|p| p.iter().zip(&mean).map(|(a, m)| (a[0] - m[0]).hypot(a[1] - m[1])))
        .collect();
    // Only the percentile needs ordering. Sum the squared distances in
    // double precision so the order of millions of samples doesn't skew it.
    let sum = off.iter().map(|&d| f64::from(d).powi(2)).sum::<f64>();
    let rms = (sum / off.len() as f64).sqrt() as f32;
    let rank = (off.len() - 1) * 95 / 100;
    let p95 = *off.select_nth_unstable_by(rank, f32::total_cmp).1;
    let change: f32 = pushes
        .windows(2)
        .map(|w| {
            let moved: f32 =
                w[0].iter().zip(&w[1]).map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1])).sum();
            moved / w[0].len() as f32 / dt
        })
        .sum::<f32>()
        / (pushes.len() - 1) as f32;
    (rms, p95, change)
}

/// A rippling texture (TXI `proceduretype arturo`, `distort 1`) is pushed
/// about as far and as fast as the client pushes it (`batch6_ripple`; the
/// findings, "How far and how fast a texture ripples"): by 0.82 ×
/// `distortionamplitude` texels of the texture itself (RMS; its 95th
/// percentile 1.25 ×), at 64 and 128 texels alike, `defaultwidth`
/// changing nothing; changing by about 12 texels a second at `speed` 16
/// and 4.5 at 4 (at the zombie's amplitude, 10).
#[test]
fn a_texture_ripples_as_far_and_as_fast_as_the_client_s() {
    let Some(gpu) = gpu() else { return };
    let zombie = "proceduretype arturo\ndistort 1\narturowidth 32\narturoheight 32\n\
                  distortionamplitude 10\nspeed 16\n";
    let near = |got: f32, want: f32, within: f32| (got - want).abs() <= want * within;
    for (side, txi, (amplitude, change)) in [
        (128, zombie.to_owned(), (10.0, 12.0)),
        (64, zombie.to_owned(), (10.0, 12.0)),
        (128, format!("{zombie}defaultwidth 16\n"), (10.0, 12.0)),
        (128, zombie.replace("speed 16", "speed 4"), (10.0, 4.5)),
        (128, zombie.replace("amplitude 10", "amplitude 20"), (20.0, 24.0)),
    ] {
        let (rms, p95, rate) = ripple_measured(&gpu, side, &txi);
        eprintln!(
            "{side} texels, {:?}: RMS {rms:.2}, 95th {p95:.2}, change {rate:.2} a second",
            txi.lines()
                .filter(|l| l.contains("speed") || l.contains("width 16"))
                .collect::<Vec<_>>()
        );
        assert!(near(rms, 0.82 * amplitude, 0.15), "RMS {rms} for {amplitude}");
        assert!(near(p95, 1.25 * amplitude, 0.2), "95th {p95} for {amplitude}");
        assert!(near(rate, change, 0.2), "{rate} a second, the client's {change}");
    }
}

/// Custom fragment shaders referencing `m_bones` (alone or alongside the
/// vertex stage) bind group 3 with matching dynamic offsets without panicking.
#[test]
fn fragment_bones_uniform_binds_matching_dynamic_offsets() {
    let Some(gpu) = gpu() else { return };
    let vs_plain = "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\n\
        attribute vec4 vPos;\nattribute vec2 vTcIn;\nvarying vec2 vUv;\nvoid main ()\n{\n    \
        vUv = vTcIn;\n    gl_Position = m_proj * (m_mv * vPos);\n}\n";
    let vs_bones = "#define SHADER_TYPE 1\nuniform mat4 m_mv;\nuniform mat4 m_proj;\n\
        uniform mat4 m_bones[4];\nuniform int iSkinmesh;\n\
        attribute vec4 vPos;\nattribute vec2 vTcIn;\nattribute vec4 vIndex;\nattribute vec4 vWeight;\n\
        varying vec2 vUv;\nvoid main ()\n{\n    vUv = vTcIn;\n    vec4 p = vPos;\n    \
        if (iSkinmesh != 0) { p = m_bones[int(vIndex.x)] * p * vWeight.x + p * (1.0 - vWeight.x); }\n    \
        gl_Position = m_proj * (m_mv * p);\n}\n";
    let fs_bones = "#define SHADER_TYPE 2\nuniform mat4 m_bones[4];\nuniform sampler2D texUnit0;\n\
        varying vec2 vUv;\nvoid main ()\n{\n    float k = abs(m_bones[0][0][0]) * 0.0;\n    \
        gl_FragColor = vec4(texture2D(texUnit0, vUv).rgb + k, 1.0);\n}\n";

    let mut assets = TestAssets::default();
    assets.shaders.insert("vs_plain_b".into(), vs_plain.into());
    assets.shaders.insert("vs_both_b".into(), vs_bones.into());
    assets.shaders.insert("fs_bones".into(), fs_bones.into());
    assets.opaque("fs_only_b", [0, 220, 0]);
    assets.opaque("vs_fs_b", [0, 0, 220]);
    assets.materials.insert(
        "fs_only_b".into(),
        mg_image::mtr::Mtr::parse(b"customshadervs vs_plain_b\ncustomshaderfs fs_bones\n"),
    );
    assets.materials.insert(
        "vs_fs_b".into(),
        mg_image::mtr::Mtr::parse(b"customshadervs vs_both_b\ncustomshaderfs fs_bones\n"),
    );

    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 4.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = true;

    // 1. FS alone uses m_bones on an unskinned mesh (0 offsets previously panicked).
    let mut pm = quad();
    if let NodeKind::Mesh(m) = &mut pm.nodes[1].kind {
        m.textures[0] = Some("fs_only_b".into());
    }
    let plain = Arc::new(GpuModel::new(&gpu, Arc::new(pm)));
    let s1 = Scene {
        instances: vec![Instance::new(plain, Mat4::IDENTITY)],
        area: AreaLight { ambient: Vec3::ONE, ..Default::default() },
        ..Default::default()
    };
    let i1 = r.render_image(&gpu, &assets, &s1, &camera, 32, 32);
    assert_eq!(r.game_shader_failures(), &[]);
    assert!(i1.pixel(16, 16)[1] > 150, "{:?}", i1.pixel(16, 16));

    // 2. Both VS and FS use m_bones on a skinned mesh (1 offset instead of 2 previously panicked).
    let mut sm = skinned_quad(0.0);
    if let NodeKind::Mesh(m) = &mut sm.nodes[2].kind {
        m.textures[0] = Some("vs_fs_b".into());
    }
    let skin = Arc::new(GpuModel::new(&gpu, Arc::new(sm)));
    let pose = Arc::new(vec![Mat4::IDENTITY, Mat4::IDENTITY, Mat4::IDENTITY]);
    let s2 = Scene {
        instances: vec![Instance { pose: Some(pose), ..Instance::new(skin, Mat4::IDENTITY) }],
        area: AreaLight { ambient: Vec3::ONE, ..Default::default() },
        ..Default::default()
    };
    let i2 = r.render_image(&gpu, &assets, &s2, &camera, 32, 32);
    assert_eq!(r.game_shader_failures(), &[]);
    assert!(i2.pixel(16, 16)[2] > 150, "{:?}", i2.pixel(16, 16));
}

/// A skinned mesh whose bone carries it from outside a point light's range
/// into the light's radius receives illumination at its posed position.
#[test]
fn skinned_mesh_queries_point_lights_at_its_posed_position() {
    let Some(gpu) = gpu() else { return };
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 6.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(skinned_quad(20.0))));
    let pose =
        Arc::new(vec![Mat4::IDENTITY, Mat4::from_translation(Vec3::X * -20.0), Mat4::IDENTITY]);
    let scene = Scene {
        instances: vec![Instance { pose: Some(pose), ..Instance::new(model, Mat4::IDENTITY) }],
        lights: vec![mg_render::PointLight::new(
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::ONE,
            8.0,
            false,
            4,
        )],
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let img = r.render_image(&gpu, &NoAssets, &scene, &camera, 32, 32);
    assert!(img.pixel(16, 16)[0] > 40, "expected posed mesh to be lit: {:?}", img.pixel(16, 16));
}

/// A standing quad of `size` (half its side) at `at` whose texture spans
/// it once (`quad`'s texture coordinates are all 0).
fn textured_quad(gpu: &Gpu, texture: &str, at: Vec3, size: f32) -> Instance {
    let mut model = quad();
    if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
        m.textures[0] = Some(texture.into());
        m.uvs[0] = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    }
    let model = Arc::new(GpuModel::new(gpu, Arc::new(model)));
    let t = Mat4::from_translation(at)
        * Mat4::from_rotation_x(90f32.to_radians())
        * Mat4::from_scale(Vec3::splat(size));
    Instance::new(model, t)
}

/// A texture read uncompressed (a TGA) whose transparent texels have a
/// color of their own shows it from afar, as the game client draws it
/// (`batch9_soft_edge_levels` in `mg-corpus-tests`' `client_render`): its
/// smaller levels are plain means. A field of opaque white and
/// transparent green texels in turn, seen small over black, is light green
/// of alpha a half (where levels weighted by alpha made it gray), by both
/// paths: 32 texels a side (levels made of RGBA) and 256 (compressed as it
/// is read, where the device compresses). And a hard edge of opaque white
/// beside transparent green, off the levels' boundaries, seen small: the
/// level's texel across it is faint green, where it was gray.
#[test]
fn a_far_soft_edge_shows_its_transparent_texels_colors() {
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    let field = |side: u32| {
        let data = (0..side * side)
            .flat_map(|i| match (i % side + i / side) % 2 {
                0 => [255, 255, 255, 255],
                _ => [0, 255, 0, 0],
            })
            .collect();
        mg_image::Rgba { width: side, height: side, data }.into_texture(true)
    };
    assets.textures.insert("field32".into(), field(32));
    assets.textures.insert("field256".into(), field(256));
    // (A hard edge off the levels' boundaries: opaque white to texel 102
    // of 256, transparent green after it.)
    let edge = (0..256 * 256u32)
        .flat_map(|i| if i % 256 < 102 { [255, 255, 255, 255] } else { [0, 255, 0, 0] })
        .collect();
    let edge = mg_image::Rgba { width: 256, height: 256, data: edge };
    assets.textures.insert("edge256".into(), edge.into_texture(true));
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 1.0),
        target: Vec3::new(0.0, 0.0, 1.0),
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = Scene {
        instances: vec![
            textured_quad(&gpu, "field32", Vec3::new(-1.0, 0.0, 1.0), 0.25),
            textured_quad(&gpu, "field256", Vec3::new(1.0, 0.0, 1.0), 0.25),
            textured_quad(&gpu, "edge256", Vec3::new(0.0, 0.0, 0.3), 0.25),
        ],
        area: mg_render::AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let dir = mg_testkit::scratch_dir("render-far-soft-edge");
    for shaders in [false, true] {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        let img = r.render_image(&gpu, &assets, &scene, &camera, 128, 128);
        save(&img, &dir.join(format!("fields_{}.png", u8::from(shaders))));
        // (Each quad half a metre, 7 pixels: the mean of its middle 3 × 3.)
        for (name, cx) in [("field32", 49), ("field256", 79)] {
            let mut sum = [0u32; 3];
            for y in 63..66 {
                for x in cx - 1..=cx + 1 {
                    let p = img.pixel(x, y);
                    for k in 0..3 {
                        sum[k] += u32::from(p[k]);
                    }
                }
            }
            let [r, g, b] = sum.map(|v| v / 9);
            assert!(
                g > 60 && g > r + 30 && g > b + 30,
                "{name}, Shaders {shaders}: light green over black, not gray: {:?}",
                [r, g, b]
            );
        }
        // (The edge, rows 72 to 79, from the quad's middle east: its
        // level's texel across the edge is the green of the texels beyond
        // it, faint, (27, 54, 27) over black, where weighted by alpha it was
        // gray, (54, 54, 54); the green the most of any pixel's. West of the
        // middle the texture's wrap brings the far side's green into the
        // first column either way.)
        let green = (72..80)
            .flat_map(|y| (62..72).map(move |x| (x, y)))
            .map(|(x, y)| {
                let [r, g, b, _] = img.pixel(x, y).map(i32::from);
                g - r.max(b)
            })
            .max()
            .unwrap();
        eprintln!("edge, Shaders {shaders}: green {green}");
        assert!(green > 15, "the edge, Shaders {shaders}: its green beside it {green}");
    }
}

/// A texture is sampled by its image's TXI, as the game client samples it
/// (`client_render`'s `filter_run`, 2026-12-01), by both paths, a mesh's
/// and a particle's alike: `filter 0` the nearest texel near and far (far
/// of one level, its levels kept), `mipmap 0` alone linear near and the
/// nearest texel far, of the first level; with both, nearest in both and
/// the first level. An MTR's own TXI says nothing of it, its image's does.
#[test]
fn a_texture_is_sampled_by_its_image_s_txi() {
    let Some(gpu) = gpu() else { return };
    // Near: 16 texels, dark left and light right. Far: a checker, with
    // smaller levels of a color each (DXT1, as a DDS stores them).
    let half = mg_image::Rgba {
        width: 16,
        height: 16,
        data: (0..256).flat_map(|i| if i % 16 < 8 { [0, 0, 0, 255] } else { [255; 4] }).collect(),
    };
    let block = |c: u16| [c.to_le_bytes(), c.to_le_bytes(), [0; 2], [0; 2]].concat();
    let (red, green, blue, black, white) = (0xF800, 0x07E0, 0x001F, 0, 0xFFFF);
    let levels = mg_image::Texture {
        width: 16,
        height: 16,
        format: mg_image::Format::Bc1,
        mips: vec![
            (0..16).flat_map(|b| block(if (b + b / 4) % 2 == 0 { black } else { white })).collect(),
            block(red).repeat(4),
            block(green),
            block(blue),
            block(blue),
        ],
        has_alpha: false,
        alpha_mean: None,
    };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    authored_particle_pair(&mut assets);
    let kinds = ["", "filter 0\n", "filter 0\nmipmap 0\n", "filter 1\nmipmap 0\n", "mipmap 0\n"];
    let txi = |t: &str| mg_image::txi::Txi::parse(t.as_bytes());
    for (k, t) in kinds.iter().enumerate() {
        assets.textures.insert(format!("near{k}"), half.clone().into_texture(false));
        assets.txis.insert(format!("near{k}"), txi(t));
        assets.textures.insert(format!("far{k}"), levels.clone());
        assets.txis.insert(format!("far{k}"), txi(t));
    }
    // (5: an image with `filter 0` behind an MTR; 6: the MTR's TXI alone.)
    for (k, of_image) in [(5, true), (6, false)] {
        let image = format!("image{k}");
        assets.textures.insert(image.clone(), half.clone().into_texture(false));
        let name = if of_image { image.clone() } else { format!("near{k}") };
        assets.txis.insert(name, txi("filter 0\n"));
        let mtr = mg_image::mtr::Mtr::parse(format!("texture0 {image}\n").as_bytes());
        assets.materials.insert(format!("near{k}"), mtr);
    }
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 0.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let scene = |instances, particles| Scene {
        instances,
        particles,
        area: mg_render::AreaLight {
            ambient: Vec3::splat(0.5),
            diffuse: Vec3::ZERO,
            direction: Vec3::Z,
        },
        background: [0.3, 0.3, 0.3],
        ..Default::default()
    };
    // How many pixels of the middle row lie between dark and light.
    let (side, gray) = (256, |p: [u8; 4]| p[..3].iter().copied().max().unwrap());
    let between = |img: &mg_image::Rgba| {
        let row: Vec<u8> = (72..184).map(|x| gray(img.pixel(x, 128))).collect();
        let (dark, light) = (row[0], row[row.len() - 1]);
        assert!(light.abs_diff(dark) > 100, "{row:?}");
        row.iter().filter(|v| v.abs_diff(dark) > 16 && v.abs_diff(light) > 16).count()
    };
    let shot = |shaders: bool, s: &Scene| {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        let img = r.render_image(&gpu, &assets, s, &camera, side, side);
        assert_eq!(r.game_shader_failures(), &[]);
        img
    };
    // One renderer for pictures of either: each keeps its own sampler.
    let mut one = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    for (k, nearest) in [(0, false), (1, true), (0, false), (3, false), (2, true)] {
        let quad = textured_quad(&gpu, &format!("near{k}"), Vec3::ZERO, 2.0);
        let img =
            one.render_image(&gpu, &assets, &scene(vec![quad], Vec::new()), &camera, side, side);
        assert_eq!(between(&img) <= 1, nearest, "near{k} in turn");
    }
    for shaders in [false, true] {
        for (k, nearest) in [false, true, true, false, false, true, false].into_iter().enumerate() {
            let quad = textured_quad(&gpu, &format!("near{k}"), Vec3::ZERO, 2.0);
            let n = between(&shot(shaders, &scene(vec![quad], Vec::new())));
            assert_eq!(n <= 1, nearest, "near{k}, Shaders {shaders}: {n}");
            assert!(n <= 1 || n >= 4, "near{k}, Shaders {shaders}: {n}");
        }
        for (k, _) in kinds.iter().enumerate() {
            // (As many texels a pixel as lie between two levels.)
            let mut model = quad();
            if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
                m.textures[0] = Some(format!("far{k}"));
                m.uvs[0] = vec![[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
            }
            let model = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
            let t = Mat4::from_rotation_x(90f32.to_radians()) * Mat4::from_scale(Vec3::splat(0.38));
            let img = shot(shaders, &scene(vec![Instance::new(model, t)], Vec::new()));
            let seen: Vec<[u8; 4]> = (0..49).map(|i| img.pixel(125 + i % 7, 125 + i / 7)).collect();
            let what = format!("far{k}, Shaders {shaders}: {:?}", &seen[..3]);
            match k {
                // Two levels at once.
                0 => assert!(seen.iter().all(|p| p[1] > p[0] + 24 && p[2] > p[0] + 24), "{what}"),
                // One level alone.
                1 => assert!(
                    seen.iter().all(|p| p[1] > p[0] + 100 && p[2].abs_diff(p[0]) <= 8),
                    "{what}"
                ),
                // The first level's texels, black or white and nothing between.
                _ => {
                    let (lo, hi) =
                        (seen.iter().map(|p| gray(*p)).min(), seen.iter().map(|p| gray(*p)).max());
                    let (lo, hi) = (lo.unwrap(), hi.unwrap());
                    assert!(hi - lo > 100, "{what}");
                    assert!(
                        seen.iter().all(|p| gray(*p) - lo <= 8 || hi - gray(*p) <= 8),
                        "{what}"
                    );
                }
            }
        }
        for (k, nearest) in [(0, false), (1, true), (2, true), (4, false)] {
            let text = format!(
                "newmodel fx\nsetsupermodel fx NULL\nclassification Effect\n\
                 setanimationscale 1\nbeginmodelgeom fx\nnode dummy fx\n  parent NULL\nendnode\n\
                 node emitter e\n  parent fx\n  position 0 0 0\n  update Fountain\n  render Normal\n  \
                 blend Normal\n  texture near{k}\n  loop 1\n  xgrid 1\n  ygrid 1\n  spawntype 0\n  \
                 birthrate 1\n  lifeExp 100\n  velocity 0\n  randvel 0\n  spread 0\n  mass 0\n  \
                 particleRot 0\n  sizeStart 4\n  sizeEnd 4\n  xsize 0\n  ysize 0\n  alphaStart 1\n  \
                 alphaEnd 1\n  colorStart 1 1 1\n  colorEnd 1 1 1\nendnode\nendmodelgeom fx\n\
                 donemodel fx\n"
            );
            let model = Arc::new(Model::read(text.as_bytes()).unwrap());
            let gm = Arc::new(GpuModel::new(&gpu, model.clone()));
            let mut p = mg_render::particles::Particles::new(&model);
            let mut particles = Vec::new();
            for _ in 0..200 {
                p.update(&model, None, 0.0, 0.02, &gm.rest, Mat4::IDENTITY);
                particles = p.batches(&model, None, 0.0, &gm.rest, Mat4::IDENTITY, camera.view());
                if particles.iter().any(|b| !b.vertices.is_empty()) {
                    break;
                }
            }
            let n = between(&shot(shaders, &scene(Vec::new(), particles)));
            assert_eq!(n <= 1, nearest, "particle {k}, Shaders {shaders}: {n}");
            assert!(n <= 1 || n >= 4, "particle {k}, Shaders {shaders}: {n}");
        }
    }
}

/// A checker of 4-texel squares, 64 texels a side, on a plane 40 m square
/// lying flat (its texture 16 times each way), seen at a grazing angle:
/// far off, many texels a pixel along the view and few across it, where
/// anisotropic filtering shows. Lit by an ambient of white alone.
fn slanted_checker(gpu: &Gpu, assets: &mut TestAssets) -> (Scene, Camera) {
    let side = 64u32;
    let data = (0..side * side)
        .flat_map(|i| {
            if (i % side / 4 + i / side / 4).is_multiple_of(2) { [0, 0, 0, 255] } else { [255; 4] }
        })
        .collect();
    let checker = mg_image::Rgba { width: side, height: side, data };
    assets.textures.insert("aniso_checker".into(), checker.into_texture(false));
    let mut model = quad();
    if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
        m.textures[0] = Some("aniso_checker".into());
        m.uvs[0] = vec![[0.0, 0.0], [16.0, 0.0], [16.0, 16.0], [0.0, 16.0]];
    }
    let model = Arc::new(GpuModel::new(gpu, Arc::new(model)));
    let scene = Scene {
        instances: vec![Instance::new(model, Mat4::from_scale(Vec3::splat(20.0)))],
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        background: [0.5, 0.5, 0.5],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -19.0, 1.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    (scene, camera)
}

/// The side of [`anisotropy_shot`]'s pictures, and the rows of them where
/// the plane of [`slanted_checker`] lies far off (just under its horizon).
const ANISOTROPY_SIDE: u32 = 256;
const ANISOTROPY_FAR_ROWS: std::ops::Range<u32> = 130..170;

/// [`slanted_checker`]'s picture from a renderer of its own, by Moonglow's
/// shader or the game's (`shaders`, the authored pair), at `anisotropy`
/// (`None`: left unset).
fn anisotropy_shot(
    gpu: &Gpu,
    assets: &TestAssets,
    (scene, camera): &(Scene, Camera),
    shaders: bool,
    anisotropy: Option<mg_render::Anisotropy>,
) -> mg_image::Rgba {
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = shaders;
    if let Some(a) = anisotropy {
        r.set_anisotropy(a);
    }
    let img = r.render_image(gpu, assets, scene, camera, ANISOTROPY_SIDE, ANISOTROPY_SIDE);
    assert_eq!(r.game_shader_failures(), &[]);
    img
}

/// The mean step in gray from a pixel to the next across `rows` (the
/// grain Moonglow Client measures on a slanted deck).
fn grain(img: &mg_image::Rgba, rows: std::ops::Range<u32>) -> f64 {
    let gray =
        |x: u32, y: u32| img.pixel(x, y)[..3].iter().map(|&c| f64::from(c)).sum::<f64>() / 3.0;
    let (mut sum, mut n) = (0.0, 0u32);
    for y in rows {
        for x in 16..img.width - 17 {
            sum += (gray(x + 1, y) - gray(x, y)).abs();
            n += 1;
        }
    }
    sum / f64::from(n.max(1))
}

/// Whether the adapter the tests draw with filters anisotropically (wgpu
/// draws every anisotropy as one sample where it doesn't).
fn draws_anisotropy() -> bool {
    mg_render::headless_adapter().is_some_and(|a| {
        (a.get_downlevel_capabilities().flags).contains(wgpu::DownlevelFlags::ANISOTROPIC_FILTERING)
    })
}

/// The anisotropy left unset draws today's picture, 8× set draws the same
/// bytes, and a change reaches the next frame by both paths (Moonglow's
/// shader and the game's): a renderer that drew at 8× and then at 16×,
/// 1× and 8× again draws each as a renderer made with it does, the
/// textures and pipelines kept between.
#[test]
fn an_unset_anisotropy_draws_at_8_and_a_change_reaches_the_next_frame() {
    use mg_render::Anisotropy;
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    let view = slanted_checker(&gpu, &mut assets);
    let (scene, camera) = &view;
    for shaders in [false, true] {
        let fresh = |a| anisotropy_shot(&gpu, &assets, &view, shaders, a).data;
        let today = fresh(None);
        assert!(fresh(Some(Anisotropy::X8)) == today, "Shaders {shaders}: 8× set is today's");
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        assert_eq!(r.anisotropy(), Anisotropy::X8);
        for a in [Anisotropy::X8, Anisotropy::X16, Anisotropy::X1, Anisotropy::X8] {
            r.set_anisotropy(a);
            assert_eq!(r.anisotropy(), a);
            let side = ANISOTROPY_SIDE;
            let img = r.render_image(&gpu, &assets, scene, camera, side, side);
            assert_eq!(r.game_shader_failures(), &[]);
            assert!(img.data == fresh(Some(a)), "Shaders {shaders}: {a:?} after a change");
        }
        let one = fresh(Some(Anisotropy::X1));
        assert_eq!(one != today, draws_anisotropy(), "Shaders {shaders}: 1× against 8×");
    }
}

/// At 16× the far part of a checker seen at a grazing angle keeps more of
/// its squares than at 1× (one sample, the game's default mode), which
/// takes a level small enough for the view's longest step and blurs it
/// gray, by both paths. Where the adapter has no anisotropic filtering,
/// the two are alike.
#[test]
fn a_slanted_checker_is_sharper_at_16_than_at_1() {
    use mg_render::Anisotropy;
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    let view = slanted_checker(&gpu, &mut assets);
    let filters = draws_anisotropy();
    if !filters {
        eprintln!("the adapter has no anisotropic filtering: 1× and 16× alike");
    }
    for shaders in [false, true] {
        let one = anisotropy_shot(&gpu, &assets, &view, shaders, Some(Anisotropy::X1));
        let sixteen = anisotropy_shot(&gpu, &assets, &view, shaders, Some(Anisotropy::X16));
        let (g1, g16) = (grain(&one, ANISOTROPY_FAR_ROWS), grain(&sixteen, ANISOTROPY_FAR_ROWS));
        eprintln!("Shaders {shaders}: grain at 1× {g1:.3}, at 16× {g16:.3}, {:.3} apart", g16 - g1);
        if filters {
            // (Measured on the development machine, 2026-12-02, its default
            // headless adapter: 7.943 against 18.792 by Moonglow's shader, 10.849
            // apart, and 8.114 against 19.262 by the game's, 11.148. The bar,
            // 5.0, is under half the smaller gap: another driver's footprint
            // may take less, while a setting that doesn't reach the sampler
            // (0 apart, as with no anisotropic filtering) fails.)
            assert!(g16 > g1 + 5.0, "Shaders {shaders}: grain at 1× {g1:.2}, at 16× {g16:.2}");
        } else {
            assert!(one.data == sixteen.data, "Shaders {shaders}: {g1:.2} against {g16:.2}");
        }
    }
}

/// The renderer's public ways of drawing a frame (each reaches the
/// anisotropy's change before it binds a material).
#[derive(Debug, Clone, Copy)]
enum Entry {
    /// `Renderer::render`: the caller's target and depth, no copies.
    Render,
    /// `Renderer::render_with_copies`: a gallery's picture.
    RenderWithCopies,
    /// `Renderer::render_targets`: a view's, and `render_image`'s.
    RenderTargets,
}

/// [`slanted_checker`] drawn by `r` through `entry`, read back.
fn draw_through(
    r: &mut Renderer,
    gpu: &Gpu,
    assets: &TestAssets,
    (scene, camera): &(Scene, Camera),
    entry: Entry,
) -> Vec<u8> {
    let side = ANISOTROPY_SIDE;
    let targets = mg_render::Targets::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1, side, side);
    let (view, resolve, depth) = (targets.render_view(), targets.resolve_view(), &targets.depth);
    match entry {
        Entry::Render => r.render(gpu, assets, scene, camera, view, resolve, depth, (side, side)),
        Entry::RenderWithCopies => {
            let (size, copies) = ((side, side), &targets.copies);
            r.render_with_copies(gpu, assets, scene, camera, view, resolve, depth, size, copies)
        }
        Entry::RenderTargets => r.render_targets(gpu, assets, scene, camera, &targets),
    }
    let img = gpu.read_rgba(&targets.color);
    r.let_go_of(&targets);
    assert_eq!(r.game_shader_failures(), &[]);
    img.data
}

/// The first frame drawn after the anisotropy changes already draws with
/// it, through each of the renderer's ways of drawing a frame (not only
/// `render_image`'s), by both paths: a renderer that drew at 8× and is
/// set to 1× draws its next frame as a renderer made at 1× does.
#[test]
fn the_first_frame_after_an_anisotropy_change_draws_with_it_by_every_entry() {
    use mg_render::Anisotropy;
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    let view = slanted_checker(&gpu, &mut assets);
    let new = |shaders: bool| {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        r
    };
    for shaders in [false, true] {
        for entry in [Entry::Render, Entry::RenderWithCopies, Entry::RenderTargets] {
            let made = |a| {
                let mut r = new(shaders);
                r.set_anisotropy(a);
                draw_through(&mut r, &gpu, &assets, &view, entry)
            };
            let (at_8, at_1) = (made(Anisotropy::X8), made(Anisotropy::X1));
            let what = format!("{entry:?}, Shaders {shaders}");
            assert_eq!(at_1 != at_8, draws_anisotropy(), "{what}: 1× against 8×");
            let mut r = new(shaders);
            assert!(draw_through(&mut r, &gpu, &assets, &view, entry) == at_8, "{what}: at 8×");
            r.set_anisotropy(Anisotropy::X1);
            let next = draw_through(&mut r, &gpu, &assets, &view, entry);
            assert!(next == at_1, "{what}: the first frame after the change");
        }
    }
}

/// A change of shader quality redraws the game's programs with it from
/// the next frame: a renderer that drew at High (today's, and the same
/// bytes as High set) and is set to Minimal or Performance draws its next
/// frame unlike High and as a renderer made at that quality does. The
/// tests' own `fslit` writes the preamble's `SHADER_QUALITY_MODE` (a
/// quarter of it), so no install is needed.
#[test]
fn a_change_of_shader_quality_redraws_the_game_s_programs_with_it() {
    use mg_render::ShaderQuality;
    let Some(gpu) = gpu() else { return };
    let mut assets = TestAssets::default();
    authored_lit_pair(&mut assets);
    let fs = "#define SHADER_TYPE 2\n\
              varying vec2 vUv;\n\
              varying vec3 vBlack;\n\
              varying vec3 vWhite;\n\
              void main ()\n\
              {\n    \
                  vec3 c = vec3(float(SHADER_QUALITY_MODE) / 4.0);\n    \
                  gl_FragColor = vec4(c + vBlack + 0.0 * (vWhite + vec3(vUv, 0.0)), 1.0);\n\
              }\n";
    assets.shaders.insert("fslit".into(), fs.into());
    assets.opaque("plain", [128, 128, 128]);
    let scene = Scene {
        instances: vec![standing_quad(&gpu, "plain", Vec3::ZERO, 2.0)],
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, direction: Vec3::Z },
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let camera = Camera {
        eye: Vec3::new(0.0, -10.0, 0.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    let side = 64;
    let shot = |r: &mut Renderer| {
        let img = r.render_image(&gpu, &assets, &scene, &camera, side, side);
        assert_eq!(r.game_shader_failures(), &[]);
        assert!(r.drawn.game > 0, "{:?}", r.drawn);
        img
    };
    let new = || {
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = true;
        r
    };
    let fresh = |q: ShaderQuality| {
        let mut r = new();
        r.set_shader_quality(q);
        shot(&mut r)
    };
    let middle = |img: &mg_image::Rgba| img.pixel(side / 2, side / 2)[0];
    let high = shot(&mut new());
    assert!(fresh(ShaderQuality::High).data == high.data, "High set is today's");
    for q in ShaderQuality::ALL {
        let made = fresh(q);
        let mode = u32::from(q.mode()) * 255 / 4;
        assert!(u32::from(middle(&made)).abs_diff(mode) <= 2, "{q:?}: {}", middle(&made));
        let mut r = new();
        assert_eq!(r.shader_quality(), ShaderQuality::High);
        assert!(shot(&mut r).data == high.data);
        r.set_shader_quality(q);
        assert_eq!(r.shader_quality(), q);
        let next = shot(&mut r);
        assert_eq!(next.data != high.data, q != ShaderQuality::High, "{q:?}");
        assert!(next.data == made.data, "{q:?}: the next frame as a renderer made at it");
    }
}

/// The red decal lies on the skin. At this zoom even a strip
/// 1.6 mm wide covers more than a pixel. Try both orders of drawing.
#[test]
fn a_solid_skin_stays_in_order_with_a_narrow_decal() {
    let Some(gpu) = gpu() else { return };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.game_shaders = false;
    let camera = Camera {
        eye: Vec3::new(0.0, -0.001, 0.4),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.01,
        far: 100.0,
    };
    let skin = Arc::new(GpuModel::new(&gpu, Arc::new(skinned_quad(10.0))));
    let mut model = quad();
    if let NodeKind::Mesh(m) = &mut model.nodes[1].kind {
        m.diffuse = [1.0, 0.0, 0.0];
        m.ambient = m.diffuse;
    }
    let red = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
    let at = |x: f32| Instance {
        pose: Some(Arc::new(vec![
            Mat4::IDENTITY,
            Mat4::from_translation(Vec3::X * (x - 10.0)),
            Mat4::IDENTITY,
        ])),
        unlit: true,
        ..Instance::new(skin.clone(), Mat4::from_scale(Vec3::splat(0.05)))
    };
    for width in [0.0008, 0.0011] {
        let decal = || Instance {
            unlit: true,
            ..Instance::new(red.clone(), Mat4::from_scale(Vec3::new(width, 0.07, 1.0)))
        };
        for instances in [vec![at(-2.2), decal(), at(0.0)], vec![decal(), at(0.0), decal()]] {
            let scene = Scene { instances, ..Default::default() };
            r.instancing = false;
            let separate = r.render_image(&gpu, &NoAssets, &scene, &camera, 512, 512);
            r.instancing = true;
            let batched = r.render_image(&gpu, &NoAssets, &scene, &camera, 512, 512);
            assert!(separate.pixel(256, 160)[1] < 20);
            assert!(separate.data == batched.data, "decal {} m wide", width * 2.0);
        }
    }
}
