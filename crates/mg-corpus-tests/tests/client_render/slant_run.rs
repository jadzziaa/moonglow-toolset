//! What the client's anisotropic filtering does to a texture whose TXI has
//! `filter 0` or `mipmap 0`, at a slant: the scene of one client run
//! (slant-client-run-paper.md), and Moonglow's pictures of it. It starts no
//! client: `slant_run_build` writes to `MG_SLANT_OUT` (by hand, once a folder).

use super::readings::{INVISIBLE, Reading, enter, logged};
use super::*;
use serde_json::{Value as Json, json};

const FEET: Vec3 = Vec3::new(20.0, 23.0, 0.0);
const W: u32 = 1024;
const H: u32 = 768;
const FOV: f32 = 45.0;
/// `SetCameraFacing(90, 10, 65)` a second after entry: drawn from exactly
/// these, a vertical field of view of 45 degrees, about 1.25 m over the
/// feet (docs/findings.md, the sky under fog; the player an elf).
const CAMERA: (f32, f32, f32) = (90.0, 10.0, 65.0);
/// The quads' middles, metres from the eye, and the board's plane behind them.
const DEPTH: f32 = 6.0;
const BOARD_DEPTH: f32 = 8.0;
/// A texture's side, texels.
const SIDE: u32 = 32;
const BLACK: [u8; 3] = [0; 3];
const WHITE: [u8; 3] = [255; 3];
const BOARD: [u8; 3] = [96, 32, 96];
/// F's smaller levels, 1 to 5, each of one color.
const LEVELS: [[u8; 3]; 5] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 0, 255], [255, 0, 255]];

struct Card {
    name: &'static str,
    /// The noise's other color than black.
    tint: [u8; 3],
    txi: &'static str,
}

const CARDS: [Card; 5] = [
    Card { name: "a", tint: WHITE, txi: "" },
    Card { name: "c", tint: [255, 239, 255], txi: "filter 0\nmipmap 0\n" },
    Card { name: "d", tint: [255, 255, 239], txi: "filter 1\nmipmap 0\n" },
    Card { name: "e", tint: [239, 239, 255], txi: "mipmap 0\n" },
    Card { name: "f", tint: WHITE, txi: "" },
];

/// A card's quads: the texels a pixel along and across the slant at its
/// middle, and whether it is tipped about its upright middle (else it
/// faces the camera, with its texture stretched).
struct Quad {
    name: &'static str,
    along: f32,
    across: f32,
    tipped: bool,
}

/// 1 / cos of 60 and of 75 degrees.
const TWO: f32 = 2.0;
const FOUR: f32 = 3.8637;
const FAR: f32 = 1.7;
const NEAR: f32 = 0.5;
const QUADS: [Quad; 6] = [
    Quad { name: "S0", along: FAR, across: FAR, tipped: false },
    Quad { name: "S60", along: FAR * TWO, across: FAR, tipped: true },
    Quad { name: "S75", along: FAR * FOUR, across: FAR, tipped: true },
    Quad { name: "X75", along: NEAR * FOUR, across: NEAR, tipped: true },
    Quad { name: "U75", along: FAR * FOUR, across: FAR, tipped: false },
    Quad { name: "UX", along: NEAR * FOUR, across: NEAR, tipped: false },
];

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

/// Whether a texel (or F's block) of the noise is of the card's color.
fn noise(card: usize, x: u32, y: u32) -> bool {
    let mut h = ((card as u32 + 1).wrapping_mul(0x9e37_79b1))
        ^ x.wrapping_mul(0x85eb_ca77)
        ^ y.wrapping_mul(0xc2b2_ae3d);
    for _ in 0..2 {
        h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
        h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    }
    (h ^ h >> 15) & 1 == 1
}

fn noise_tga(card: usize) -> Vec<u8> {
    let tint = CARDS[card].tint;
    tga(SIDE, SIDE, false, |x, y| opaque(if noise(card, x, y) { tint } else { BLACK }))
}

/// DXT1: noise of whole blocks, and each smaller level of one color.
fn noise_dds(card: usize) -> Vec<u8> {
    let mut d = Vec::new();
    for y in 0..SIDE / 4 {
        (0..SIDE / 4).for_each(|x| d.extend(block(if noise(card, x, y) { WHITE } else { BLACK })));
    }
    let top = d.len();
    for (level, color) in LEVELS.iter().enumerate() {
        let side = (SIDE >> (level + 1)).div_ceil(4);
        (0..side * side).for_each(|_| d.extend(block(*color)));
    }
    bioware(SIDE, SIDE, 3, top, 1.0, d)
}

/// The files of the cards (textures, TXIs), by name.
fn textures() -> Vec<(String, Vec<u8>)> {
    let mut f: Vec<(String, Vec<u8>)> =
        vec![("mgs_board.tga".into(), tga(8, 8, false, |_, _| opaque(BOARD)))];
    for (i, c) in CARDS.iter().enumerate() {
        let n = format!("mgs_{}", c.name);
        f.push(match c.name {
            "f" => (format!("{n}.dds"), noise_dds(i)),
            _ => (format!("{n}.tga"), noise_tga(i)),
        });
        if !c.txi.is_empty() {
            f.push((format!("{n}.txi"), c.txi.as_bytes().to_vec()));
        }
    }
    f
}

/// A rectangle of the picture: left, top, right, bottom (pixels).
type Rect = [f32; 4];

/// Where a card's quad is: two columns and three rows of them a card.
fn rect(card: usize, quad: usize) -> Rect {
    let x = 18.0 + (card * 2 + quad % 2) as f32 * 86.0;
    let y = 22.0 + (quad / 2) as f32 * 166.0;
    [x, y, x + 60.0, y + 140.0]
}

const W_RECT: Rect = [890.0, 400.0, 930.0, 490.0];

/// The eye's axes: a point of the picture at a depth, in the world.
struct Eye {
    camera: Camera,
}

/// Pixels a metre, a metre from the eye.
fn focal() -> f32 {
    H as f32 / 2.0 / (FOV / 2.0).to_radians().tan()
}

/// How fast a tipped quad's depth goes with the picture's x, about its
/// middle (1 / depth is `(1 + slope * (x - middle)) / DEPTH`), so that a
/// pixel along it covers `ratio` times what one across it does.
fn slope(q: &Quad, r: Rect) -> f32 {
    if !q.tipped {
        return 0.0;
    }
    let k = ((r[0] + r[2]) / 2.0 - W as f32 / 2.0) / focal();
    let a = 1.0 + k * k;
    let ratio = q.along / q.across;
    (k + (k * k + a * (ratio * ratio - 1.0)).sqrt()) / a / focal()
}

impl Eye {
    fn at(&self, x: f32, y: f32, depth: f32) -> Vec3 {
        let m = self.camera.view().inverse();
        let s = H as f32 / 2.0 / (FOV / 2.0).to_radians().tan() / depth;
        let (u, v) = ((x - W as f32 / 2.0) / s, (H as f32 / 2.0 - y) / s);
        m.transform_point3(Vec3::new(u, v, -depth))
    }

    /// A quad at `depth` (its middle's) over `r`, its depth and its texture
    /// (`along`, `across`: texels a pixel) as [`slope`] has them: a plane,
    /// and the texture's coordinates flat on it.
    fn quad(&self, name: &str, bitmap: &str, r: Rect, depth: f32, q: &Quad) -> String {
        let h = slope(q, r);
        let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        let (mut verts, mut tverts) = (String::new(), String::new());
        for (x, y) in [(r[0], r[3]), (r[2], r[3]), (r[2], r[1]), (r[0], r[1])] {
            let w = 1.0 + h * (x - cx);
            let p = self.at(x, y, depth / w) - FEET;
            verts += &format!("    {} {} {}\n", p.x, p.y, p.z);
            let (u, v) = (q.along * (x - cx) / w + 0.37, q.across * (cy - y) / w + 0.21);
            tverts += &format!("    {} {} 0\n", u / SIDE as f32, v / SIDE as f32);
        }
        format!(
            "node trimesh {name}\n  parent mgs_cards\n  position 0 0 0\n  orientation 0 0 0 0\n  \
             ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  \
             selfillumcolor 1 1 1\n  alpha 1\n  bitmap {bitmap}\n  render 1\n  shadow 0\n  \
             verts 4\n{verts}  tverts 4\n{tverts}  \
             faces 2\n    0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\nendnode\n"
        )
    }
}

/// The model, with card `i`'s texture that of card `drawn[i]`.
fn model(eye: &Eye, drawn: &[usize]) -> String {
    let flat = &QUADS[0];
    let board = [-40.0, -40.0, 1064.0, 808.0];
    let mut nodes = eye.quad("board", "mgs_board", board, BOARD_DEPTH, flat);
    nodes += &eye.quad("white", "NULL", W_RECT, DEPTH, flat);
    for (i, c) in CARDS.iter().enumerate() {
        for (j, q) in QUADS.iter().enumerate() {
            let n = format!("mgs_{}", CARDS[drawn[i]].name);
            nodes += &eye.quad(&format!("{}_{}", c.name, q.name), &n, rect(i, j), DEPTH, q);
        }
    }
    format!(
        "newmodel mgs_cards\nsetsupermodel mgs_cards NULL\nclassification Character\n\
         setanimationscale 1\nbeginmodelgeom mgs_cards\nnode dummy mgs_cards\n  parent NULL\n\
         endnode\n{nodes}endmodelgeom mgs_cards\ndonemodel mgs_cards\n"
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
    row[model_col] = "mgs_cards".into();
    if !table.ends_with('\n') {
        table.push('\n');
    }
    (n as u32, format!("{table}{}\n", row.join(" ")).into_bytes())
}

/// The picture of the scene as Moonglow's area view has it.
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
    let s = scene.scene(&model, &v);
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
    renderer.game_shaders = on;
    renderer.render_image(gpu, &game.resman, &s, camera, W, H)
}

#[test]
#[ignore]
fn slant_run_build() {
    mg_testkit::gpu::hold();
    let out = PathBuf::from(std::env::var_os("MG_SLANT_OUT").expect("MG_SLANT_OUT"));
    assert!(!out.exists(), "{} exists: never written over", out.display());
    std::fs::create_dir_all(&out).unwrap();
    let gpu = Gpu::headless().expect("a GPU");
    let root = mg_testkit::nwn_root().expect("the game");
    let stock = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let (facing, distance, pitch) = CAMERA;
    let eye = Eye { camera: Camera::game(FEET, facing, distance, pitch, 1.25, FOV) };
    let in_place: Vec<usize> = (0..CARDS.len()).collect();
    let mut files = textures();
    files.push(("mgs_cards.mdl".into(), model(&eye, &in_place).into()));
    for (name, _) in &files {
        let (stem, _) = name.split_once('.').unwrap();
        assert!(stem.len() <= 16, "{stem}");
        for t in [ResType::TGA, ResType::DDS, ResType::MDL, ResType::MTR, ResType::TXI] {
            assert!(stock.resman.get_named(stem, t).is_err(), "the game has {stem}.{t:?}");
        }
    }
    // Every file the cards have, for the client's log: its name and type.
    let alias: Vec<(String, String)> = files
        .iter()
        .filter_map(|(n, _)| n.split_once('.'))
        .map(|(stem, ext)| (stem.to_owned(), ext.to_owned()))
        .collect();
    let (row, table) = placeables(&stock);
    files.push(("placeables.2da".into(), table));
    let light = Lighting { ambient: 0, diffuse: 0, main_light: 0, only_tile: None };
    let refs: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let mut r = Reading::new("slant_run", "tic01", light, &refs);
    r.place(
        row,
        FEET.into(),
        0.0,
        &[("Static", Value::Byte(0)), ("Tag", Value::String(b"MG_CARDS".to_vec()))],
    );
    let mut info = r.m.info().unwrap();
    info.root.set("Mod_Entry_X", Value::Float(FEET.x));
    info.root.set("Mod_Entry_Y", Value::Float(FEET.y));
    r.m.set_info(&info).unwrap();
    let logs: String = alias
        .iter()
        .map(|(stem, ext)| {
            format!(
                "    Log(\"MG_ALIAS {stem}.{ext} \" + ResManGetAliasFor(\"{stem}\", RESTYPE_{}));\n",
                ext.to_uppercase()
            )
        })
        .collect();
    let body = format!(
        "{INVISIBLE}\n    Log(\"MG_PLAYER \" + IntToString(GetAppearanceType(pc)));\n    \
         Log(\"MG_CARDS \" + IntToString(GetIsObjectValid(GetObjectByTag(\"MG_CARDS\"))) + \" \" \
         + IntToString(GetAppearanceType(GetObjectByTag(\"MG_CARDS\"))));\n{logs}"
    );
    r.save(&enter(&logged(&body), CAMERA), SETTINGS);

    // The files read back as they lie in the override.
    let mut sheet = format!(
        "camera: SetCameraFacing{CAMERA:?} a second after entry; vertical fov {FOV}, focus 1.25; \
         middles {DEPTH} m from the eye; appearance row {row}; picture {W}x{H}\n"
    );
    let over = r.dir.join("user/override");
    for (name, _) in &files {
        let data = std::fs::read(over.join(name)).unwrap();
        if name.ends_with(".txi") {
            sheet += &format!("{name}: {:?} bytes {data:02x?}\n", String::from_utf8_lossy(&data));
        }
        if name.ends_with(".tga") {
            let p = mg_image::tga::read(&data).unwrap().to_rgba();
            let light = p.data.as_chunks::<4>().0.iter().filter(|p| p[..3] != BLACK).count();
            let texels = p.data.len() / 4;
            sheet += &format!("{name}: {}x{}, {light} of {texels} light\n", p.width, p.height);
        }
        if name.ends_with(".dds") {
            let t = mg_image::dds::read(&data).unwrap();
            assert_eq!(20 + t.mips.iter().map(Vec::len).sum::<usize>(), data.len(), "{name}");
            assert_eq!(t.mips.len(), 6);
            for l in 0..t.mips.len() {
                let p = mg_image::Texture {
                    width: t.width >> l,
                    height: t.height >> l,
                    mips: vec![t.mips[l].clone()],
                    ..t.clone()
                }
                .to_rgba();
                let seen: std::collections::BTreeSet<[u8; 4]> =
                    p.data.as_chunks::<4>().0.iter().copied().collect();
                sheet += &format!("{name}: level {l} {}x{}: {seen:?}\n", p.width, p.height);
                let want = if l == 0 {
                    vec![opaque(BLACK), opaque(WHITE)]
                } else {
                    vec![opaque(LEVELS[l - 1])]
                };
                assert_eq!(Vec::from_iter(seen), want, "{name} level {l}");
            }
        }
    }
    let mut quads = Vec::new();
    for (i, c) in CARDS.iter().enumerate() {
        for (j, q) in QUADS.iter().enumerate() {
            let r = rect(i, j);
            // The middle's band alone of a tipped one: its texels a pixel
            // change over it.
            let m = (r[0] + r[2]) / 2.0;
            let band = if q.tipped {
                [m - 12.0, r[1] + 10.0, m + 12.0, r[3] - 10.0]
            } else {
                [r[0] + 5.0, r[1] + 5.0, r[2] - 5.0, r[3] - 5.0]
            };
            quads.push(json!({
                "card": c.name.to_uppercase(), "quad": q.name, "rect": r, "band": band,
                "along": q.along, "across": q.across, "slope": slope(q, r),
            }));
        }
    }
    let spec = json!({
        "size": [W, H], "board": BOARD, "player_row": 1, "row": row, "side": SIDE,
        "player_at": [FEET.x, FEET.y, FEET.z], "white": W_RECT, "quads": quads,
        "files": alias.iter().map(|(s, e)| format!("{s}.{e}")).collect::<Vec<_>>(),
        "cards": CARDS.iter().enumerate().map(|(i, c)| json!({
            "name": c.name.to_uppercase(), "tint": c.tint, "txi": c.txi,
            "noise": (0..SIDE)
                .map(|y| (0..SIDE).map(|x| u8::from(noise(i, x, y))).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
        })).collect::<Vec<Json>>(),
    });
    std::fs::write(out.join("spec.json"), serde_json::to_vec(&spec).unwrap()).unwrap();

    let user = r.dir.join("user");
    for (on, what) in [(false, "off"), (true, "on")] {
        for samples in [1, 4] {
            let p = picture(&gpu, &r, &user, &eye.camera, on, samples);
            save_png(&p, &out.join(format!("moonglow_{what}_{samples}.png")));
        }
    }
    // By other cameras: each 1 unit or more off, and Moonglow's own older
    // figures for a script's camera.
    for (name, d, p, focus, fov) in [
        ("distance_10_5", 10.5, pitch, 1.25, FOV),
        ("distance_10_1", 10.1, pitch, 1.25, FOV),
        ("pitch_64", distance, 64.0, 1.25, FOV),
        ("focus_1_35", distance, pitch, 1.35, FOV),
        ("fov_48", distance, pitch, 1.25, 48.0),
        ("facing_91", distance, pitch, 1.25, FOV),
        ("fov_46", distance, pitch, 1.25, 46.0),
        ("entry", Camera::GAME_ENTRY.0, Camera::GAME_ENTRY.1, 1.25, Camera::GAME_FOV),
    ] {
        let facing = if name == "facing_91" { 91.0 } else { facing };
        let c = Camera::game(FEET, facing, d, p, focus, fov);
        let p = picture(&gpu, &r, &user, &c, true, 4);
        save_png(&p, &out.join(format!("camera_{name}.png")));
    }
    // With the cards exchanged: a model of them in a folder of its own.
    for (what, pairs) in
        [("ac_de", &[(0, 1), (2, 3)][..]), ("ce", &[(1, 3)]), ("af", &[(0, 4)]), ("cd", &[(1, 2)])]
    {
        let mut drawn = in_place.clone();
        pairs.iter().for_each(|&(a, b)| drawn.swap(a, b));
        let user = out.join(format!("variant_{what}"));
        std::fs::create_dir_all(user.join("override")).unwrap();
        for (f, d) in &files {
            std::fs::write(user.join("override").join(f), d).unwrap();
        }
        std::fs::write(user.join("override/mgs_cards.mdl"), model(&eye, &drawn)).unwrap();
        let p = picture(&gpu, &r, &user, &eye.camera, true, 4);
        save_png(&p, &out.join(format!("exchanged_{what}.png")));
    }
    std::fs::write(out.join("sheet.txt"), &sheet).unwrap();
    eprintln!("{sheet}scratch: {}\nout: {}", r.dir.display(), out.display());
}
