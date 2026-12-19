//! An image several names read (MTRs of one `texture0`) on a GPU (skipped
//! without one): read and uploaded once, counted once, let go of with the
//! last name drawn, and never shared past what makes it the same image.
//! The files are authored here, read through a real [`ResMan`] whose one
//! layer counts what is read of it.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3};
use mg_core::{ResRef, ResType};
use mg_mdl::{Face, Mesh, Model, Node, NodeKind};
use mg_render::{AreaLight, Assets, Camera, Gpu, GpuModel, Instance, Renderer, Scene};
use mg_resman::{Container, LayerClass, ResError, ResKey, ResMan, priority};

const RED: [u8; 4] = [220, 30, 30, 255];
const GREEN: [u8; 4] = [30, 200, 30, 255];
const BLUE: [u8; 4] = [30, 30, 220, 255];

fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    let gpu = Gpu::headless();
    if gpu.is_none() {
        eprintln!("skipped: no GPU adapter");
    }
    gpu
}

fn key(name: &str, t: ResType) -> ResKey {
    ResKey::new(ResRef::from_str(name).unwrap(), t)
}

/// Files in memory that may be changed under the load order that has them,
/// and how many times each was read.
#[derive(Debug, Clone, Default)]
struct Files(Arc<Mutex<Held>>);

#[derive(Debug, Default)]
struct Held {
    files: HashMap<ResKey, Vec<u8>>,
    reads: HashMap<ResKey, usize>,
}

impl Files {
    /// An image of one color, 64 pixels a side (large enough to be
    /// compressed as a picture).
    fn image(&self, name: &str, color: [u8; 4]) {
        let image = mg_image::Rgba { width: 64, height: 64, data: color.repeat(64 * 64) };
        let tga = mg_image::write_tga(&image);
        self.0.lock().unwrap().files.insert(key(name, ResType::TGA), tga);
    }

    fn mtr(&self, name: &str, text: &str) {
        self.0.lock().unwrap().files.insert(key(name, ResType::MTR), text.into());
    }

    /// How many times the image `name` has been read.
    fn reads(&self, name: &str) -> usize {
        self.0.lock().unwrap().reads.get(&key(name, ResType::TGA)).copied().unwrap_or(0)
    }

    fn load_order(&self) -> Arc<ResMan> {
        let mut rm = ResMan::new();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, self.clone());
        Arc::new(rm)
    }
}

impl Container for Files {
    fn contains(&self, key: &ResKey) -> bool {
        self.0.lock().unwrap().files.contains_key(key)
    }

    fn read(&self, key: &ResKey) -> Result<Cow<'_, [u8]>, ResError> {
        let mut held = self.0.lock().unwrap();
        let data = held.files.get(key).cloned().ok_or(ResError::NotFound(*key))?;
        *held.reads.entry(*key).or_default() += 1;
        Ok(Cow::Owned(data))
    }

    fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
        let keys: Vec<ResKey> = self.0.lock().unwrap().files.keys().copied().collect();
        Box::new(keys.into_iter())
    }

    fn len(&self) -> usize {
        self.0.lock().unwrap().files.len()
    }
}

/// A load order as a window's wrapper gives it to the threads that read
/// textures apart: one that does not say what images its names read
/// ([`Assets::image_name`]).
struct Wrapped(Arc<ResMan>);

impl Assets for Wrapped {
    fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
        Assets::texture(self.0.as_ref(), name)
    }

    fn material(&self, name: &str) -> Option<mg_image::mtr::Mtr> {
        Assets::material(self.0.as_ref(), name)
    }

    fn txi(&self, name: &str) -> Option<mg_image::txi::Txi> {
        Assets::txi(self.0.as_ref(), name)
    }

    fn source(&self) -> Option<&mg_resman::Identity> {
        Assets::source(self.0.as_ref())
    }
}

/// A card facing up whose bitmap is `bitmap`.
fn card(gpu: &Gpu, bitmap: &str) -> Arc<GpuModel> {
    painted_card(gpu, bitmap, None, 1.0)
}

fn painted_card(gpu: &Gpu, bitmap: &str, material: Option<&str>, alpha: f32) -> Arc<GpuModel> {
    let mut mesh = Mesh {
        diffuse: [1.0; 3],
        ambient: [1.0; 3],
        render: true,
        vertices: vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        uvs: [vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], vec![], vec![], vec![]],
        faces: vec![
            Face { vertices: [0, 1, 2], material: 0 },
            Face { vertices: [0, 2, 3], material: 0 },
        ],
        source: vec![0, 1, 2, 3],
        ..Default::default()
    };
    mesh.textures[0] = Some(bitmap.into());
    mesh.material = material.map(str::to_owned);
    let mut root = Node::new("card", NodeKind::Dummy);
    root.children = vec![1];
    let mut plane = Node::new("plane", NodeKind::Mesh(Box::new(mesh)));
    plane.parent = Some(0);
    plane.controllers.push(mg_mdl::Controller::constant("alpha", &[alpha]));
    let nodes = vec![root, plane];
    let model = Model { name: "card".into(), animation_scale: 1.0, nodes, ..Default::default() };
    Arc::new(GpuModel::new(gpu, Arc::new(model)))
}

/// Dressed in red by its material, the near card still sorts by the
/// original bitmap. Changing only that bitmap's mean changes whether the
/// blue card behind can be seen. Neither the green image nor the image
/// beside the material should ever be uploaded.
#[test]
fn the_bitmap_a_material_hides_supplies_only_its_mean() {
    let Some(gpu) = gpu() else { return };
    let mut scene = row(&gpu, &[]);
    for (name, mtr, z) in [("old", Some("paint"), 0.5), ("blue", None, 0.0)] {
        let model = painted_card(&gpu, name, mtr, 0.5);
        let mut placed = Instance::new(model, Mat4::from_translation(Vec3::Z * z));
        placed.receives_shadows = true;
        scene.instances.push(placed);
    }
    for apart in [false, true] {
        let files = Files::default();
        files.mtr("paint", "texture0 red\n");
        files.mtr("old", "texture0 wrong\n");
        for (name, color) in
            [("red", RED), ("blue", BLUE), ("old", GREEN), ("wrong", GREEN), ("paint", GREEN)]
        {
            files.image(name, color);
        }
        let txi = |name, mean| {
            files
                .0
                .lock()
                .unwrap()
                .files
                .insert(key(name, ResType::TXI), format!("alphamean {mean}\n").into_bytes());
        };
        txi("blue", 0.6);
        let rm = files.load_order();
        let mut r = renderer(&gpu);
        if apart {
            r.read_textures_apart(&gpu, Some(Arc::new(Wrapped(rm.clone()))));
            r.textures_apart = true;
        }
        let mut sample = |mean| {
            txi("old", mean);
            r.clear_textures();
            let pixels = draw_to_its_end(&mut r, &gpu, rm.as_ref(), &scene);
            assert_eq!(r.texture_memory().textures, 2);
            assert_eq!(pixels, draw_to_its_end(&mut r, &gpu, rm.as_ref(), &scene));
            let p = 4 * (64 * 128 + 64);
            <[u8; 3]>::try_from(&pixels[p..p + 3]).unwrap()
        };
        let behind = sample(0.3);
        let hidden = sample(0.9);
        assert!(behind[2] > hidden[2] + 50, "apart {apart}: {behind:?} {hidden:?}");
        assert!(behind[0] > 80 && hidden[0] > 80);
        assert_eq!(files.reads("old"), 2);
        assert_eq!((files.reads("paint"), files.reads("wrong")), (0, 0));
    }
}

/// A roughness of zero and a normal bent toward the eye used to
/// give zero times infinity. The ambient red must survive even where
/// the normal was facing away.
#[test]
fn a_zero_roughness_map_leaves_the_ambient_light() {
    let Some(gpu) = gpu() else { return };
    for normal in [[255, 0, 0, 255], [0, 255, 0, 255]] {
        let files = Files::default();
        files.image("red", RED);
        files.image("zero", [0, 0, 0, 255]);
        files.image("normal", normal);
        files.mtr("flat", "renderhint NormalAndSpecMapped\ntexture0 red\ntexture1 normal\ntexture2 zero\ntexture3 zero\n");
        let mut scene = row(&gpu, &["flat"]);
        scene.area.ambient = Vec3::X;
        let image = draw(&mut renderer(&gpu), &gpu, files.load_order().as_ref(), &scene);
        let p = 4 * (64 * 128 + 64);
        assert!(
            image[p] > 150 && image[p] > image[p + 1].saturating_add(100),
            "{normal:?} gave {:?}",
            &image[p..p + 4]
        );
    }
}

/// A row of cards, a bitmap each.
fn row(gpu: &Gpu, bitmaps: &[&str]) -> Scene {
    let at = |i: usize| Vec3::new(i as f32 - (bitmaps.len() as f32 - 1.0) / 2.0, 0.0, 0.0);
    Scene {
        instances: (bitmaps.iter().enumerate())
            .map(|(i, b)| {
                let placed = Mat4::from_translation(at(i)) * Mat4::from_scale(Vec3::splat(0.4));
                Instance::new(card(gpu, b), placed)
            })
            .collect(),
        area: AreaLight { ambient: Vec3::ONE, diffuse: Vec3::ZERO, ..Default::default() },
        background: [0.0; 3],
        ..Default::default()
    }
}

fn renderer(gpu: &Gpu) -> Renderer {
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 1)
}

fn draw(r: &mut Renderer, gpu: &Gpu, assets: &dyn Assets, scene: &Scene) -> Vec<u8> {
    let camera = Camera {
        eye: Vec3::new(0.0, -0.5, 14.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    r.render_image(gpu, assets, scene, &camera, 128, 128).data
}

/// [`draw`] again and again until its textures, read apart, have come.
fn draw_to_its_end(r: &mut Renderer, gpu: &Gpu, assets: &dyn Assets, scene: &Scene) -> Vec<u8> {
    let started = Instant::now();
    loop {
        let picture = draw(r, gpu, assets, scene);
        if r.drawn.textures_pending == 0 {
            return picture;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "never read");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Ten MTRs of one `texture0`, and the image's own name.
const NAMES: [&str; 11] = ["m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9", "skin"];

/// The MTRs of [`NAMES`], all of them of one image.
fn ten_of_one(color: [u8; 4]) -> Files {
    let files = Files::default();
    files.image("skin", color);
    for m in &NAMES[..10] {
        files.mtr(m, "texture0 skin\n");
    }
    files
}

/// The image is read and uploaded once for the ten MTRs and its own name,
/// and counted once; drawn as with an image (of the same texels) for each,
/// which are read, uploaded and counted one by one.
#[test]
fn an_image_several_materials_name_is_read_and_held_once() {
    let Some(gpu) = gpu() else { return };
    let shared = ten_of_one(RED);
    let apart = Files::default();
    apart.image("skin", RED);
    for m in &NAMES[..10] {
        apart.image(&format!("{m}_skin"), RED);
        apart.mtr(m, &format!("texture0 {m}_skin\n"));
    }
    let scene = row(&gpu, &NAMES);
    let (mut one, mut each) = (renderer(&gpu), renderer(&gpu));
    let one_drawn = draw(&mut one, &gpu, shared.load_order().as_ref(), &scene);
    let each_drawn = draw(&mut each, &gpu, apart.load_order().as_ref(), &scene);
    assert!(one_drawn.as_chunks::<4>().0.iter().any(|p| p[0] > 100), "the cards are drawn");
    assert_eq!(one_drawn, each_drawn, "one image or one for each: the same picture");
    let (one, each) = (one.texture_memory(), each.texture_memory());
    let reads: usize = NAMES[..10].iter().map(|m| apart.reads(&format!("{m}_skin"))).sum();
    assert_eq!((reads + apart.reads("skin"), each.textures), (11, 11), "{each:?}");
    assert_eq!((shared.reads("skin"), one.textures), (1, 1), "{one:?}");
    assert_eq!(one.bytes * 11, each.bytes);
    assert_eq!(one.uncompressed * 11, each.uncompressed);
}

/// A newly requested alias must use the current upload settings. A
/// return to an earlier setting can reuse the original GPU image.
#[test]
fn aliases_only_share_the_same_upload_settings() {
    let Some(gpu) = gpu() else { return };
    let files = ten_of_one(RED);
    let assets = files.load_order();
    let mut r = renderer(&gpu);
    let mut check = |name, count| {
        draw(&mut r, &gpu, assets.as_ref(), &row(&gpu, &[name]));
        assert_eq!((files.reads("skin"), r.texture_memory().textures), (count, count));
        r.texture_memory().bytes
    };
    gpu.set_texture_limit(None);
    gpu.set_compress_read_textures(false);
    let full = check("m0", 1);
    gpu.set_texture_limit(Some(32));
    let both = check("m1", 2);
    assert!(full < both && both < 2 * full);
    assert_eq!(check("m2", 2), both);
    gpu.set_texture_limit(None);
    assert_eq!(check("m3", 2), both);
    if gpu.bc_textures() {
        gpu.set_compress_read_textures(true);
        let compressed = check("m4", 3);
        assert!(both < compressed && compressed < both + full);
        assert_eq!(check("m5", 3), compressed);
        gpu.set_compress_read_textures(false);
        assert_eq!(check("m6", 3), compressed);
    }
}

/// What one name draws as its picture and another as a map is two images:
/// a picture may be compressed, a map is kept as stored.
#[test]
fn a_picture_and_a_map_of_one_image_are_two() {
    let Some(gpu) = gpu() else { return };
    let files = Files::default();
    files.image("skin", RED);
    // Stock programs use only slot zero unless the material asks
    // for the normal-mapped variant.
    files.mtr("bumpy", "renderhint normalandspecmapped\ntexture0 skin\ntexture1 skin\n");
    let mut r = renderer(&gpu);
    draw(&mut r, &gpu, files.load_order().as_ref(), &row(&gpu, &["bumpy"]));
    assert_eq!((files.reads("skin"), r.texture_memory().textures), (2, 2));
}

/// An image stays while one of its names is drawn, whole and never read
/// again; none drawn for long, it goes once, its bytes with it; and its
/// names drawn again read it once.
#[test]
fn a_shared_image_is_let_go_of_with_the_last_name_drawn() {
    let Some(gpu) = gpu() else { return };
    let files = ten_of_one(RED);
    files.image("blue", BLUE);
    let rm = files.load_order();
    let all = row(&gpu, &["m0", "m1", "blue"]);
    let (some, none) = (row(&gpu, &["m1", "blue"]), row(&gpu, &["blue"]));
    let mut r = renderer(&gpu);
    let first = draw(&mut r, &gpu, rm.as_ref(), &all);
    let held = r.texture_memory();
    assert_eq!((held.textures, files.reads("skin")), (2, 1), "{held:?}");
    r.set_stale_textures_kept(0);
    // Frames of `scene` for 40 s of the clock, one every 10 s.
    let frames = |r: &mut Renderer, scene: &Scene| {
        for _ in 0..4 {
            r.age_textures(Duration::from_secs(10));
            draw(r, &gpu, rm.as_ref(), scene);
        }
    };
    frames(&mut r, &some);
    assert_eq!(r.texture_memory(), held, "m1 is drawn: m0's image is not stale");
    assert_eq!(files.reads("skin"), 1);
    frames(&mut r, &none);
    let after = r.texture_memory();
    let mut alone = renderer(&gpu);
    draw(&mut alone, &gpu, rm.as_ref(), &none);
    assert_eq!((after.let_go, after.stale), (1, 0), "one image of two names: {after:?}");
    assert_eq!((after.textures, after.bytes), (1, alone.texture_memory().bytes));
    let again = draw(&mut r, &gpu, rm.as_ref(), &all);
    assert_eq!(again, first, "drawn as before");
    assert_eq!(files.reads("skin"), 2, "read once for both names");
    let back = r.texture_memory();
    assert_eq!((back.textures, back.bytes, back.let_go), (held.textures, held.bytes, 1));
}

/// The files changed and the textures forgotten: every name draws the new
/// image, read once. And another load order's image of the same names is
/// its own.
#[test]
fn a_changed_image_and_another_source_s_are_not_the_one_held() {
    let Some(gpu) = gpu() else { return };
    let scene = row(&gpu, &NAMES);
    let fresh =
        |color| draw(&mut renderer(&gpu), &gpu, ten_of_one(color).load_order().as_ref(), &scene);
    let (red, green, blue) = (fresh(RED), fresh(GREEN), fresh(BLUE));
    assert!(red != green && green != blue);
    let (files, other) = (ten_of_one(RED), ten_of_one(BLUE));
    let (rm, other_rm) = (files.load_order(), other.load_order());
    let mut r = renderer(&gpu);
    assert_eq!(draw(&mut r, &gpu, rm.as_ref(), &scene), red);
    assert_eq!(draw(&mut r, &gpu, other_rm.as_ref(), &scene), blue, "the other's own");
    assert_eq!(draw(&mut r, &gpu, rm.as_ref(), &scene), red, "the first's again");
    assert_eq!((files.reads("skin"), other.reads("skin")), (1, 1));
    assert_eq!(r.texture_memory().textures, 2, "one each");
    files.image("skin", GREEN);
    r.clear_textures();
    assert_eq!(draw(&mut r, &gpu, rm.as_ref(), &scene), green, "the image changed");
    assert_eq!((files.reads("skin"), r.texture_memory().textures), (2, 1));
}

/// Read apart, on several threads at once: still once for all the names a
/// frame asks for, and for one asked for later whose image a frame had
/// read; and the textures forgotten while they are being read leave no
/// name with the image of before.
#[test]
fn a_shared_image_read_apart_is_read_once() {
    let Some(gpu) = gpu() else { return };
    let scene = row(&gpu, &NAMES);
    let fresh =
        |color| draw(&mut renderer(&gpu), &gpu, ten_of_one(color).load_order().as_ref(), &scene);
    let (red, green) = (fresh(RED), fresh(GREEN));
    let from = |rm: &Arc<ResMan>| {
        let mut r = renderer(&gpu);
        r.read_textures_apart(&gpu, Some(Arc::new(Wrapped(rm.clone()))));
        r.textures_apart = true;
        r
    };
    let files = ten_of_one(RED);
    let rm = files.load_order();
    let mut r = from(&rm);
    assert_eq!(draw_to_its_end(&mut r, &gpu, rm.as_ref(), &scene), red);
    assert_eq!(r.textures_read(), NAMES.len() as u64 + 1, "each name, and the area's reflection");
    assert_eq!((files.reads("skin"), r.texture_memory().textures), (1, 1));
    // One name read in the frame, the others apart.
    let files = ten_of_one(RED);
    let rm = files.load_order();
    let mut r = from(&rm);
    r.textures_apart = false;
    draw(&mut r, &gpu, rm.as_ref(), &row(&gpu, &["m3"]));
    r.textures_apart = true;
    assert_eq!(draw_to_its_end(&mut r, &gpu, rm.as_ref(), &scene), red);
    assert_eq!((files.reads("skin"), r.texture_memory().textures), (1, 1));
    // Forgotten with the names asked for, and some being read: a few times,
    // as where the threads are then is theirs.
    for _ in 0..8 {
        let files = ten_of_one(RED);
        let rm = files.load_order();
        let mut r = from(&rm);
        draw(&mut r, &gpu, rm.as_ref(), &scene);
        files.image("skin", GREEN);
        r.clear_textures();
        assert_eq!(draw_to_its_end(&mut r, &gpu, rm.as_ref(), &scene), green);
        assert_eq!(r.texture_memory().textures, 1);
    }
}
