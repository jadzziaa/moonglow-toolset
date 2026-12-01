//! What TXI `filter` and `mipmap` do to a world mesh's and an emitter's
//! texture, and whether a texel of alpha 51 of 255 is cut: sixteen cards and
//! a white one before a board, square to the camera. Run in the game client
//! once (2026-12-01, 89.8193.37; findings, "Texture filtering by TXI"):
//! its picture is kept as `captures/client/filter_run.png` in the oracle's
//! folder (game data: not committed), and Moonglow's is held to it here.

use super::readings::{INVISIBLE, Reading, enter, logged};
use super::*;

const FEET: Vec3 = Vec3::new(20.0, 23.0, 0.0);
const W: u32 = 1024;
const H: u32 = 768;
const FOV: f32 = 45.0;
/// `SetCameraFacing(90, 10, 65)` a second after entry: drawn from exactly
/// these, a vertical field of view of 45 degrees, about 1.25 m over the
/// feet (docs/findings.md, the sky under fog; the player an elf).
const CAMERA: (f32, f32, f32) = (90.0, 10.0, 65.0);
/// The cards' plane, metres from the eye, square to the view.
const DEPTH: f32 = 6.0;
/// Pixels a texel, near; texels a pixel, far.
const NEAR: f32 = 8.3;
const FAR: f32 = 5.6;
const RED: [u8; 3] = [255, 0, 0];
const YELLOW: [u8; 3] = [255, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const WHITE: [u8; 3] = [255; 3];
const BLACK: [u8; 3] = [0; 3];
const BOARD: [u8; 3] = [96, 32, 96];
const GREEN: [u8; 3] = [0, 255, 0];
const MAGENTA: [u8; 3] = [255, 0, 255];
/// The smaller levels' colors (1 to 4) of F, G and H: levels 2 and 3, which
/// a far quad lies between, are a pair of each card's own.
fn levels(card: &str) -> [[u8; 3]; 4] {
    match card {
        "f" => [RED, GREEN, BLUE, MAGENTA],
        "g" => [GREEN, BLUE, RED, MAGENTA],
        _ => [BLUE, RED, GREEN, MAGENTA],
    }
}

/// What a card is: an image of stripes, a DDS, an emitter's particle, or
/// patches of alpha.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tga,
    Dds,
    Mtr,
    Particle,
    Alpha { dds: bool },
}
use Kind::*;

struct Card {
    name: &'static str,
    kind: Kind,
    /// The stripes, or the patches' color alone.
    colors: Vec<[u8; 3]>,
    /// The far checker's other color than black.
    tint: [u8; 3],
    txi: &'static str,
    /// Where the TXI goes: the image's name, or the MTR's.
    mtr_txi: bool,
}

/// The cards: the stripes' order says which card's texture is drawn.
fn cards() -> Vec<Card> {
    let (r, y, b, w, k) = (RED, YELLOW, BLUE, WHITE, BLACK);
    let c = |name, kind, colors: &[[u8; 3]], tint, txi| Card {
        name,
        kind,
        colors: colors.to_vec(),
        tint,
        txi,
        mtr_txi: name == "j",
    };
    vec![
        c("a", Tga, &[r, y, b, w], [255, 255, 255], ""),
        c("b", Tga, &[r, b, y, w], [239, 255, 255], "filter 0\n"),
        c("c", Tga, &[r, y, w, b], [255, 239, 255], "filter 0\nmipmap 0\n"),
        c("d", Tga, &[r, w, y, b], [255, 255, 239], "filter 1\nmipmap 0\n"),
        c("e", Tga, &[r, b, w, y], [239, 239, 255], "mipmap 0\n"),
        c("f", Dds, &[w, k, w, k], w, ""),
        c("g", Dds, &[k, w, k, w], w, "filter 0\n"),
        c("h", Dds, &[w, k, k, w], w, "filter 0\nmipmap 0\n"),
        c("i", Mtr, &[y, r, b, w], w, "filter 0\n"),
        c("j", Mtr, &[y, r, w, b], w, "filter 0\n"),
        c("k", Particle, &[b, r, y, w], w, ""),
        c("l", Particle, &[b, w, y, r], w, "filter 0\n"),
        c("m1", Alpha { dds: false }, &[[255, 255, 255]], w, ""),
        c("m2", Alpha { dds: true }, &[[0, 255, 255]], w, ""),
        c("n1", Alpha { dds: false }, &[[255, 255, 0]], w, "decal 1\n"),
        c("n2", Alpha { dds: true }, &[[0, 255, 0]], w, "decal 1\n"),
    ]
}

fn tga(w: u32, h: u32, alpha: bool, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut p = Rgba::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            p.data[i..i + 4].copy_from_slice(&f(x, y));
        }
    }
    mg_image::tga::write(&p, alpha)
}

fn opaque([r, g, b]: [u8; 3]) -> [u8; 4] {
    [r, g, b, 255]
}

/// Stripes two texels wide, left; a checker of one texel, right.
fn stripes(colors: &[[u8; 3]]) -> Vec<u8> {
    tga(16, 16, false, |x, y| {
        opaque(match x {
            0..8 => colors[x as usize / 2],
            _ => [BLACK, WHITE][((x + y) % 2) as usize],
        })
    })
}

fn checker(tint: [u8; 3]) -> Vec<u8> {
    tga(16, 16, false, |x, y| opaque([BLACK, tint][((x + y) % 2) as usize]))
}

fn rgb565([r, g, b]: [u8; 3]) -> [u8; 2] {
    let v = u16::from(r >> 3) << 11 | u16::from(g >> 2) << 5 | u16::from(b >> 3);
    v.to_le_bytes()
}

/// A block of one color: both ends and every index the first end's.
fn block(c: [u8; 3]) -> Vec<u8> {
    let mut b = rgb565(c).to_vec();
    b.extend(rgb565(c));
    b.extend([0; 4]);
    b
}

fn bioware(w: u32, h: u32, channels: u32, top: usize, mean: f32, data: Vec<u8>) -> Vec<u8> {
    let mut d = Vec::new();
    for v in [w, h, channels, top as u32] {
        d.extend(v.to_le_bytes());
    }
    d.extend(mean.to_le_bytes());
    d.extend(data);
    d
}

/// DXT1, 16x16: stripes of a block, and each smaller level of one color.
fn dds_stripes(colors: &[[u8; 3]], levels: [[u8; 3]; 4]) -> Vec<u8> {
    let mut d = Vec::new();
    for _ in 0..4 {
        colors.iter().for_each(|c| d.extend(block(*c)));
    }
    for (level, blocks) in [4, 1, 1, 1].into_iter().enumerate() {
        (0..blocks).for_each(|_| d.extend(block(levels[level])));
    }
    bioware(16, 16, 3, 128, 1.0, d)
}

const ALPHAS: [u8; 3] = [50, 51, 52];

/// DXT5, 48x16: three patches, and stored copies of them in each level.
fn dds_alpha(color: [u8; 3]) -> Vec<u8> {
    let (mut d, mut top) = (Vec::new(), 0);
    for level in 0..6 {
        let (bw, bh) = ((48u32 >> level).max(1).div_ceil(4), (16u32 >> level).max(1).div_ceil(4));
        for _ in 0..bh {
            for x in 0..bw {
                let a = ALPHAS[((x * 3) / bw).min(2) as usize];
                d.extend([a, 0, 0, 0, 0, 0, 0, 0]);
                d.extend(block(color));
            }
        }
        if level == 0 {
            top = d.len();
        }
    }
    bioware(48, 16, 4, top, 0.2, d)
}

/// The files of `cards` (textures, TXIs, MTRs), by name.
fn textures(cards: &[Card]) -> Vec<(String, Vec<u8>)> {
    let mut f: Vec<(String, Vec<u8>)> = vec![
        ("mgf_board.tga".into(), tga(8, 8, false, |_, _| opaque(BOARD))),
        ("mgf_black.tga".into(), tga(8, 8, false, |_, _| opaque(BLACK))),
    ];
    for c in cards {
        let n = format!("mgf_{}", c.name);
        let txi = |f: &mut Vec<_>, n: &str| {
            if !c.txi.is_empty() {
                f.push((format!("{n}.txi"), c.txi.as_bytes().to_vec()));
            }
        };
        match c.kind {
            Tga => {
                f.push((format!("{n}.tga"), stripes(&c.colors)));
                f.push((format!("{n}2.tga"), checker(c.tint)));
                txi(&mut f, &format!("{n}2"));
            }
            Dds => f.push((format!("{n}.dds"), dds_stripes(&c.colors, levels(c.name)))),
            Mtr => {
                f.push((format!("{n}.tga"), stripes(&c.colors)));
                f.push((format!("{n}m.mtr"), format!("texture0 {n}\n").into_bytes()));
            }
            Particle => f.push((format!("{n}.tga"), stripes(&c.colors))),
            Alpha { dds: false } => f.push((
                format!("{n}.tga"),
                tga(48, 16, true, |x, _| {
                    let [r, g, b] = c.colors[0];
                    [r, g, b, ALPHAS[x as usize / 16]]
                }),
            )),
            Alpha { dds: true } => f.push((format!("{n}.dds"), dds_alpha(c.colors[0]))),
        }
        txi(&mut f, &if c.mtr_txi { format!("{n}m") } else { n.clone() });
    }
    f
}

/// A rectangle of the picture: left, top, right, bottom (pixels).
type Rect = [f32; 4];

/// Where each card's near and far quads are (a far quad over its near one).
fn layout() -> Vec<(Rect, Option<Rect>)> {
    let side = 16.0 * NEAR;
    let far = 128.0 / FAR;
    let mut out = Vec::new();
    for i in 0..12 {
        let x = 16.0 + (i % 6) as f32 * (side + 18.0);
        let y = 20.0 + (i / 6) as f32 * (far + side + 24.0);
        let has = [true, true, true, true, true, true, true, true, false, false, false, false][i];
        let f = [x, y, x + far, y + far];
        out.push(([x, y + far + 10.0, x + side, y + far + 10.0 + side], has.then_some(f)));
    }
    for i in 0..4 {
        let (w, h) = (48.0 * NEAR, 8.0 * NEAR);
        let x = 24.0 + (i % 2) as f32 * (w + 30.0);
        let y = 388.0 + (i / 2) as f32 * (h + 34.0);
        out.push(([x, y, x + w, y + h], None));
    }
    out
}

const W_RECT: Rect = [870.0, 400.0, 920.0, 540.0];

/// The eye's axes: a point of the picture at a depth, in the world.
struct Eye {
    camera: Camera,
}

impl Eye {
    fn at(&self, x: f32, y: f32, depth: f32) -> Vec3 {
        let m = self.camera.view().inverse();
        let s = H as f32 / 2.0 / (FOV / 2.0).to_radians().tan() / depth;
        let (u, v) = ((x - W as f32 / 2.0) / s, (H as f32 / 2.0 - y) / s);
        m.transform_point3(Vec3::new(u, v, -depth))
    }

    /// A quad at `depth` over `r`, with the texture `u` by `v` times.
    fn quad(&self, name: &str, bitmap: &str, r: Rect, depth: f32, [u, v]: [f32; 2]) -> String {
        let verts: String = [(r[0], r[3]), (r[2], r[3]), (r[2], r[1]), (r[0], r[1])]
            .map(|(x, y)| {
                let p = self.at(x, y, depth) - FEET;
                format!("    {} {} {}\n", p.x, p.y, p.z)
            })
            .concat();
        format!(
            "node trimesh {name}\n  parent mgf_cards\n  position 0 0 0\n  orientation 0 0 0 0\n  \
             ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  \
             selfillumcolor 1 1 1\n  alpha 1\n  bitmap {bitmap}\n  render 1\n  shadow 0\n  \
             verts 4\n{verts}  tverts 4\n    0 0 0\n    {u} 0 0\n    {u} {v} 0\n    0 {v} 0\n  \
             faces 2\n    0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\nendnode\n"
        )
    }

    /// One particle, still: 16 texels a side, at the cards' depth.
    fn emitter(&self, name: &str, texture: &str, r: Rect) -> String {
        let p = self.at((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0, DEPTH) - FEET;
        let size = (self.at(r[2], r[1], DEPTH) - self.at(r[0], r[1], DEPTH)).length();
        format!(
            "node emitter {name}\n  parent mgf_cards\n  position {} {} {}\n  orientation 0 0 0 0\n  \
             update Fountain\n  render Normal\n  blend Normal\n  texture {texture}\n  loop 1\n  \
             xgrid 1\n  ygrid 1\n  spawntype 0\n  birthrate 1\n  lifeExp 120\n  velocity 0\n  \
             randvel 0\n  spread 0\n  mass 0\n  particleRot 0\n  sizeStart {size}\n  \
             sizeEnd {size}\n  xsize 0\n  ysize 0\n  alphaStart 1\n  alphaEnd 1\n  \
             colorStart 1 1 1\n  colorEnd 1 1 1\n  twosidedtex 1\nendnode\n",
            p.x, p.y, p.z
        )
    }
}

/// The model of the cards.
fn model(eye: &Eye, cards: &[Card]) -> String {
    let mut nodes =
        eye.quad("board", "mgf_board", [-40.0, -40.0, 1064.0, 808.0], DEPTH + 0.05, [1.0, 1.0]);
    nodes += &eye.quad("white", "NULL", W_RECT, DEPTH, [1.0, 1.0]);
    for (i, (near, far)) in layout().into_iter().enumerate() {
        let (c, node) = (&cards[i], cards[i].name);
        let n = format!("mgf_{}", c.name);
        match c.kind {
            Particle => nodes += &eye.emitter(&format!("{node}_e"), &n, near),
            Alpha { .. } => {
                let b = [near[0] - 10.0, near[1] - 10.0, near[2] + 10.0, near[3] + 10.0];
                nodes += &eye.quad(&format!("{node}_b"), "mgf_black", b, DEPTH + 0.02, [1.0, 1.0]);
                nodes += &eye.quad(&format!("{node}_n"), &n, near, DEPTH, [1.0, 0.5]);
            }
            kind => {
                let bitmap = if kind == Mtr { format!("{n}m") } else { n.clone() };
                nodes += &eye.quad(&format!("{node}_n"), &bitmap, near, DEPTH, [1.0, 1.0]);
                if let Some(far) = far {
                    let t = if kind == Tga { format!("{n}2") } else { n };
                    nodes += &eye.quad(&format!("{node}_f"), &t, far, DEPTH, [8.0, 8.0]);
                }
            }
        }
    }
    format!(
        "newmodel mgf_cards\nsetsupermodel mgf_cards NULL\nclassification Character\n\
         setanimationscale 1\nbeginmodelgeom mgf_cards\nnode dummy mgf_cards\n  parent NULL\n\
         endnode\n{nodes}endmodelgeom mgf_cards\ndonemodel mgf_cards\n"
    )
}

/// placeables.2da with a row for the model, and its number.
fn placeables(stock: &GameData) -> (u32, Vec<u8>) {
    let table = stock.resman.get_named("placeables", ResType::TWODA).unwrap();
    let mut table = String::from_utf8_lossy(&table).into_owned();
    let header: Vec<&str> = table.lines().nth(2).unwrap().split_whitespace().collect();
    let model_col = header.iter().position(|c| *c == "ModelName").unwrap() + 1;
    let mut row: Vec<String> =
        table.lines().nth(3).unwrap().split_whitespace().map(str::to_owned).collect();
    let n = table.lines().skip(3).filter(|l| !l.trim().is_empty()).count();
    row[0] = n.to_string();
    row[model_col] = "mgf_cards".into();
    if !table.ends_with('\n') {
        table.push('\n');
    }
    (n as u32, format!("{table}{}\n", row.join(" ")).into_bytes())
}

/// The picture of the scene as Moonglow's area view has it, its emitters
/// run ahead.
fn picture(gpu: &Gpu, r: &Reading, user: &Path, camera: &Camera, on: bool, samples: u32) -> Rgba {
    let root = mg_testkit::nwn_root().unwrap();
    let game = GameData::open(&GameInstall::new(&root, Some(user.to_path_buf()), "en")).unwrap();
    let set = mg_area::tileset(&game, ResRef::from_str("tic01").unwrap()).ok();
    let mut model = mg_area::AreaModel::read(&game, &r.are.root, &r.git.root, set.as_ref());
    model.objects.retain(|o| o.kind == mg_area::ObjectKind::Placeable);
    assert_eq!(model.objects.len(), 1);
    assert!(model.objects[0].problem.is_none(), "{:?}", model.objects[0].problem);
    let scene = mg_area::AreaScene::new(gpu, &game, &model);
    let v = mg_area::View { fog: false, animate: true, ..mg_area::View::of(&model) };
    let mut s = scene.scene(&model, &v);
    let mut sims = HashMap::new();
    let (particles, chunks) =
        scene.particles_and_chunks(&model, &v, &mut sims, 1.0 / 60.0, camera.view());
    s.particles = particles;
    s.instances.extend(chunks);
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
    renderer.game_shaders = on;
    renderer.render_image(gpu, &game.resman, &s, camera, W, H)
}

/// The scene's module: its scratch folder, the game with its override, the
/// area, and the camera.
fn scene() -> (Reading, Eye) {
    let root = mg_testkit::nwn_root().expect("the game");
    let stock = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let (facing, distance, pitch) = CAMERA;
    let eye = Eye { camera: Camera::game(FEET, facing, distance, pitch, 1.25, FOV) };
    let cards = cards();
    let mut files = textures(&cards);
    files.push(("mgf_cards.mdl".into(), model(&eye, &cards).into()));
    let (row, table) = placeables(&stock);
    files.push(("placeables.2da".into(), table));
    let light = Lighting { ambient: 0, diffuse: 0, main_light: 0, only_tile: None };
    let refs: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let mut r = Reading::new("filter_run", "tic01", light, &refs);
    r.place(row, FEET.into(), 0.0, &[("Static", Value::Byte(0))]);
    let mut info = r.m.info().unwrap();
    info.root.set("Mod_Entry_X", Value::Float(FEET.x));
    info.root.set("Mod_Entry_Y", Value::Float(FEET.y));
    r.m.set_info(&info).unwrap();
    r.save(&enter(&logged(INVISIBLE), CAMERA), SETTINGS);
    (r, eye)
}

/// The client's picture of the scene, kept.
#[test]
#[ignore]
fn filter_run_in_the_client() {
    let (r, _) = scene();
    client_capture(&r.dir, "MgScene", "filter_run").expect("the client reached the scene");
}

/// Moonglow's picture of the scene is the client's, by both paths: near,
/// far, the particles and the cut. (Texel edges that fall on pixels'
/// middles may fall either way: one column of a card's hundred. A far quad
/// of the first level, whose texels are smaller than a pixel, is held to
/// having its two colors alone: that its 160 differing pixels are edges too
/// is inferred.)
#[test]
fn filter_run_as_the_client_drew_it() {
    mg_testkit::corpus!();
    let Some(kept) = mg_testkit::aurora_capture("client/filter_run.png") else {
        eprintln!("skipped: no client's picture is kept");
        return;
    };
    let client = common::read_png(&kept);
    assert_eq!((client.width, client.height), (W, H));
    mg_testkit::gpu::hold();
    let Some(gpu) = Gpu::headless() else { return };
    let (r, eye) = scene();
    let user = r.dir.join("user");
    for on in [false, true] {
        let ours = picture(&gpu, &r, &user, &eye.camera, on, 1);
        save_png(&ours, &r.dir.join(format!("moonglow_{}.png", if on { "on" } else { "off" })));
        for (c, (near, far)) in cards().iter().zip(layout()) {
            for (part, rect) in [("near", Some(near)), ("far", far)] {
                let Some([x0, y0, x1, y1]) = rect else { continue };
                let at: Vec<(u32, u32)> = (y0 as u32 + 2..y1 as u32 - 1)
                    .flat_map(|y| (x0 as u32 + 2..x1 as u32 - 1).map(move |x| (x, y)))
                    .collect();
                let off = |a: [u8; 4], b: [u8; 4]| (0..3).any(|k| a[k].abs_diff(b[k]) > 8);
                let what = format!("{} {part}, Shaders {on}", c.name);
                if part == "far" && c.txi.contains("mipmap 0") && c.kind == Tga {
                    let two = |p: &Rgba| {
                        at.iter()
                            .filter(|(x, y)| {
                                let p = p.pixel(*x, *y);
                                off(p, opaque(BLACK)) && off(p, opaque(c.tint))
                            })
                            .count()
                    };
                    assert_eq!((two(&client), two(&ours)), (0, 0), "{what}: another color");
                    continue;
                }
                let n = at
                    .iter()
                    .filter(|(x, y)| off(client.pixel(*x, *y), ours.pixel(*x, *y)))
                    .count();
                assert!(n * 100 <= at.len(), "{what}: {n} of {} pixels", at.len());
            }
        }
    }
}
