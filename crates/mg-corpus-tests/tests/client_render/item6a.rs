//! Item 6, paper A (12 December 2026): a stock tile's buckets at night,
//! as the owner approved it. By day the meshes of one texture in a tile
//! model share a bucket at the first mesh's alpha (A1, read on 2
//! December). At night a tile's animation keys a mesh's alpha: does the
//! keyed mesh keep its bucket (B1, Moonglow's drawing), take its own
//! animated alpha (B0), or does the bucket take the file's alpha (B2)? B3,
//! the animation not played, voids the start.
//!
//! The night run's scene (branch tile-order-run, `tile_bucket.rs`): tcm02
//! at night, its stock tiles where they stood, the two telling tiles
//! (`tcm02_c04_21` at Tile_List place 0, `tcm02_f07_04` at 6) now seen
//! close, each from a script's camera over its keyed window
//! ([`VIEWS`]: the player moved to the view's feet, `SetCameraFacing` a
//! second later, drawn as given since item 5), two pictures each, then
//! our control tile's C4 card, which only B3 shows. Moonglow draws each
//! hypothesis with the renderer's [`TileBucket`] switch.
//!
//! The cameras: the paper's 8 m at 30 degrees sees no pixel of either
//! tile's keyed windows (they stand on walls); `item6a_cameras` searched
//! feet, facing, distance and pitch for the most pixels in each tile's
//! least pair, with every stock tile standing, the eye inside the area.
//!
//! - `item6a_self_test`, `item6a_register`: no client, no GPU.
//! - `item6a_module`: builds the module and checks it, no client.
//! - `item6a_moonglow` (ignored: the paper stopped at it, W's B0 failing):
//!   the gate ([`gate`], a GPU): Moonglow's pictures,
//!   each telling pair's pixels and the doctored control, in
//!   `target/test-output/client_reading_item6a_moonglow/`.
//! - `item6a_batch` (ignored): the client's start, only with
//!   `MG_ITEM6A_GO` ([`GO`]) and `MOONGLOW_TEST_OUTPUT`.
//! - `item6a_judge` (ignored): a kept start judged again
//!   (`MG_ITEM6A_KEPT`, the start's folder).
//! - `item6a_cameras` (ignored, a GPU): the camera search, and each view's
//!   markers laid out.

use super::batch8d::{as_refs, solid};
use super::camera_refs::{
    GUI, LAID, LIMIT, MARGIN, Marker, Rect, SHIFTS, SIZE, STEADY, Tri, far, inside, model_name,
    overlap, rgb_of, round_to, settings_alike, shifted, square_model, square_tris,
};
use super::item6::{
    Layout, MARKERS_LAID, MARKERS_LEAST, Verdict, View, ViewLayout, alone, bounds, find_markers,
    hex, markers_check, middle, noise, paint_markers, put, render, run_views, script_of, words,
};
use super::part_textures::flat_tga;
use super::programs::{Quad, model, standing};
use super::readings::{Reading, placeables_with};
use super::*;
use mg_render::TileBucket;
use std::fmt::Write as _;

/// The word that allows the client's start.
const GO: &str = "item-6-paper-a";

// ---------------------------------------------------------------------------
// The area.

const TILESET: &str = "tcm02";
/// tcm02's tiles stand on ground 5 m up (their flat walkmeshes' height).
const GROUND: f32 = 5.0;
/// The stock tiles and their Tile_List places: the two telling tiles
/// first (the night run's), then the third.
const STOCK: [(&str, usize); 3] = [("tcm02_c04_21", 0), ("tcm02_f07_04", 6), ("tcm02_c02_28", 4)];
const TELLING: [usize; 2] = [0, 6];
/// Our control tile's place.
const CONTROL_AT: usize = 15;
const FOG_CLIP: f32 = 50.0;

fn lighting() -> Lighting {
    Lighting { ambient: 0x808080, diffuse: 0x808080, main_light: 0, only_tile: None }
}

/// A hypothesis: its name, the renderer's switch, and whether the control
/// tile's night animation is left out (B3).
#[derive(Clone)]
struct Hypothesis {
    name: &'static str,
    bucket: TileBucket,
    unplayed: bool,
}

fn hypotheses() -> [Hypothesis; 4] {
    let h = |name, bucket| Hypothesis { name, bucket, unplayed: false };
    [
        h("B1", TileBucket::Today),
        h("B0", TileBucket::OwnAnimated),
        h("B2", TileBucket::File),
        Hypothesis { name: "B3", bucket: TileBucket::File, unplayed: true },
    ]
}

/// The pairs each telling tile tells.
const PAIRS: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];

// ---------------------------------------------------------------------------
// The control tile.

const CTL: f32 = 1.3;
const CTL_GAP: f32 = 0.15;

/// The control cards: name, color, keyed to alpha 0 by which animation.
const CONTROLS: [(&str, [u8; 3], Option<&str>); 2] =
    [("c2", [40, 200, 40], None), ("c4", [220, 40, 220], Some("night"))];

fn ctl_at(k: usize) -> [f32; 3] {
    [-1.5 + k as f32 * (CTL + CTL_GAP), 2.0, GROUND]
}

fn control_model(name: &str, unplayed: bool) -> String {
    let mut quads: Vec<Quad> = CONTROLS
        .iter()
        .enumerate()
        .map(|(k, (c, _, _))| Quad {
            name: format!("ctl{k}"),
            at: ctl_at(k),
            corners: standing(CTL),
            bitmap: format!("mgi6a_{c}").into(),
            extra: "",
            tverts: true,
            colors: false,
        })
        .collect();
    quads.push(Quad {
        name: "floor".into(),
        at: [-5.0, -5.0, GROUND],
        corners: [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0], [0.0, 10.0, 0.0]],
        bitmap: "mgi6a_floor".into(),
        extra: "",
        tverts: true,
        colors: false,
    });
    let geometry = model(name, &quads);
    if unplayed {
        return geometry;
    }
    let anim = |which: &str| {
        let keyed: String = (CONTROLS.iter().enumerate())
            .filter(|(_, c)| c.2 == Some(which))
            .map(|(k, _)| {
                format!(
                    "  node dummy ctl{k}\n    parent {name}\n    alphakey 1\n      0 0\n  endnode\n"
                )
            })
            .collect();
        format!(
            "newanim {which} {name}\n  length 1\n  transtime 0\n  animroot {name}\n  \
             node dummy {name}\n    parent NULL\n  endnode\n{keyed}doneanim {which} {name}\n"
        )
    };
    let done = format!("donemodel {name}");
    geometry.replace(&done, &format!("{}{}{done}", anim("day"), anim("night")))
}

// ---------------------------------------------------------------------------
// The module.

struct Built {
    r: Reading,
    /// The tiles placed (Tile_List index, model), ours last.
    tiles: Vec<(usize, String)>,
    control: String,
    plain: i32,
}

fn walkmesh(game: &GameData, name: &str) -> Option<mg_mdl::walkmesh::Walkmesh> {
    let wok = game.resman.get_named(name, ResType::WOK).ok()?;
    mg_mdl::walkmesh::Walkmesh::read(&wok, mg_mdl::walkmesh::WalkmeshKind::Tile).ok()
}

/// Where a tile's walkmesh lets one stand at (x, y) in the tile's model
/// (its middle the origin): the height of the walked face turned up there.
fn walk_z(game: &GameData, name: &str, x: f32, y: f32) -> Option<f32> {
    let w = walkmesh(game, name)?;
    let m = &w.model;
    let walk = game.table("surfacemat").ok()?;
    let mut best: Option<f32> = None;
    for (k, n) in m.nodes.iter().enumerate() {
        let Some(mesh) = n.mesh() else { continue };
        let (mut off, mut at) = (Vec3::ZERO, Some(k));
        while let Some(i) = at {
            off += Vec3::from(m.nodes[i].position);
            at = m.nodes[i].parent;
        }
        for f in &mesh.faces {
            if walk.get_int(f.material as usize, "Walk") != Some(1) {
                continue;
            }
            let [a, b, c] = f.vertices.map(|v| Vec3::from(mesh.vertices[v as usize]) + off);
            let n = (b - a).cross(c - a);
            if n.length() <= 0.0 || n.z.abs() / n.length() < 25f32.to_radians().cos() {
                continue;
            }
            let d = |p: Vec3, q: Vec3| (q.x - p.x) * (y - p.y) - (q.y - p.y) * (x - p.x);
            let (d1, d2, d3) = (d(a, b), d(b, c), d(c, a));
            let inside =
                (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0);
            if !inside {
                continue;
            }
            let z = a.z - (n.x * (x - a.x) + n.y * (y - a.y)) / n.z;
            best = Some(best.map_or(z, |b: f32| b.max(z)));
        }
    }
    best
}

/// Whether a triangle faces up within 25° (the walkmesh's own limit).
fn upward([a, b, c]: [Vec3; 3]) -> bool {
    let n = (b - a).cross(c - a);
    n.length() > 0.0 && n.z / n.length() >= 25f32.to_radians().cos()
}

/// The ray's first hit on the drawn tiles: its distance along `dir` and
/// the triangle (Möller-Trumbore, both faces).
fn first_hit(tris: &[Tri], from: Vec3, dir: Vec3) -> Option<(f32, Tri)> {
    let mut best: Option<(f32, Tri)> = None;
    for t in tris {
        let [a, b, c] = t.v;
        let (e1, e2) = (b - a, c - a);
        let p = dir.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-9 {
            continue;
        }
        let s = from - a;
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = dir.dot(q) / det;
        let d = e2.dot(q) / det;
        if u < 0.0 || v < 0.0 || u + v > 1.0 || d <= 1e-4 || best.is_some_and(|(b, _)| b <= d) {
            continue;
        }
        best = Some((d, *t));
    }
    best
}

/// The drawn floor's height at world (x, y) under height `over`: what a
/// ray straight down meets first, if it faces up.
fn floor_at(tris: &[Tri], x: f32, y: f32, over: f32) -> Option<f32> {
    let (d, t) = first_hit(tris, Vec3::new(x, y, over), Vec3::NEG_Z)?;
    upward(t.v).then_some(over - d)
}

/// The walkable ground's height at world (x, y), by the walkmesh of the
/// tile there (`tiles`: the stock tiles' models; our control tile and every
/// other the plain tile's).
fn ground_at(game: &GameData, tiles: &[(usize, String)], x: f32, y: f32) -> Option<f32> {
    if !(0.0..40.0).contains(&x) || !(0.0..40.0).contains(&y) {
        return None;
    }
    let k = (y / 10.0) as usize * 4 + (x / 10.0) as usize;
    let model = (tiles.iter())
        .find(|p| p.0 == k && p.0 != CONTROL_AT)
        .map_or("tcm02_a01_01", |p| p.1.as_str());
    walk_z(game, model, x - (k % 4) as f32 * 10.0 - 5.0, y - (k / 4) as f32 * 10.0 - 5.0)
}

fn build(l: &Layout, tag: &str) -> Built {
    let base = super::batch5::base_game();
    let mut models: Vec<(String, String)> = Vec::new();
    for m in l.all_markers() {
        let (name, text) = marker_model(&m);
        if !models.iter().any(|(n, _)| *n == name) {
            models.push((name, text));
        }
    }
    let rows: Vec<(&str, u8)> = models.iter().map(|(n, _)| (n.as_str(), 0)).collect();
    let (table, first) = placeables_with(&base, &rows);
    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("placeables.2da".into(), table.into_bytes()),
        ("mgi6a_floor.tga".into(), solid([110, 110, 110, 255])),
    ];
    for (c, [r, g, b], _) in CONTROLS {
        files.push((format!("mgi6a_{c}.tga"), solid([r, g, b, 255])));
    }
    for c in ['G', 'Y', 'C'] {
        files.push((
            format!("mgcr_{}.tga", c.to_ascii_lowercase()),
            flat_tga(8, 8, rgb_of(c).unwrap()),
        ));
    }
    for (name, text) in &models {
        files.push((format!("{name}.mdl"), text.clone().into_bytes()));
    }
    let mut r = Reading::new(&format!("item6a_{tag}"), TILESET, lighting(), &as_refs(&files));
    let set = r.game.resman.get_named(TILESET, ResType::SET).unwrap();
    let set = mg_set::Tileset::parse(&set, r.game.language.codepage()).unwrap();
    let id_of =
        |model: &str| set.tiles.iter().position(|t| t.model.eq_ignore_ascii_case(model)).unwrap();
    // The plain tile: the night run's (tcm02_a01_01).
    let plain = id_of("tcm02_a01_01");
    let tiles = r.are.root.list_mut("Tile_List").unwrap();
    for t in tiles.iter_mut() {
        t.set("Tile_ID", Value::Int(plain as i32));
        t.set("Tile_Orientation", Value::Int(0));
        t.set("Tile_Height", Value::Int(0));
    }
    let mut placed = Vec::new();
    for (model, at) in STOCK {
        tiles[at].set("Tile_ID", Value::Int(id_of(model) as i32));
        placed.push((at, model.to_string()));
    }
    let used: Vec<&str> = STOCK.iter().map(|s| s.0).chain(["tcm02_a01_01"]).collect();
    let control_id = (0..set.tiles.len())
        .find(|&i| {
            let m = &set.tiles[i].model;
            !m.is_empty() && !used.iter().any(|u| u.eq_ignore_ascii_case(m))
        })
        .unwrap();
    let control = set.tiles[control_id].model.to_ascii_lowercase();
    tiles[CONTROL_AT].set("Tile_ID", Value::Int(control_id as i32));
    placed.push((CONTROL_AT, control.clone()));
    let wok = r.game.resman.get_named("tcm02_a01_01", ResType::WOK).unwrap();
    let over = r.dir.join("user/override");
    std::fs::write(over.join(format!("{control}.mdl")), control_model(&control, false)).unwrap();
    std::fs::write(over.join(format!("{control}.wok")), &wok).unwrap();
    r.are.root.set("IsNight", Value::Byte(1));
    r.are.root.set("DayNightCycle", Value::Byte(0));
    r.are.root.set("SunFogAmount", Value::Byte(0));
    r.are.root.set("MoonFogAmount", Value::Byte(0));
    r.are.root.set("FogClipDist", Value::Float(FOG_CLIP));
    let fixed = [("Static", Value::Byte(0))];
    for m in l.all_markers() {
        let name = marker_model(&m).0;
        let row = first + models.iter().position(|(n, _)| *n == name).unwrap() as u32;
        r.place(row, [m.at.x, m.at.y, m.at.z - MARKER_Z], 0.0, &fixed);
    }
    r.save(&script_of(&VIEWS, &[]), SETTINGS);
    Built { r, tiles: placed, control, plain: plain as i32 }
}

/// The game as Moonglow reads it for `h`: for B3, the control tile without
/// its animations, in an override of its own.
fn game_for(b: &Built, h: &Hypothesis) -> GameData {
    let root = mg_testkit::nwn_root().unwrap();
    if !h.unplayed {
        return GameData::open(&GameInstall::new(&root, Some(b.r.dir.join("user")), "en")).unwrap();
    }
    let own = b.r.dir.join("moonglow_b3/user");
    let over = own.join("override");
    std::fs::create_dir_all(&over).unwrap();
    for entry in std::fs::read_dir(b.r.dir.join("user/override")).unwrap() {
        let e = entry.unwrap();
        std::fs::copy(e.path(), over.join(e.file_name())).unwrap();
    }
    let name = &b.control;
    std::fs::write(over.join(format!("{name}.mdl")), control_model(name, true)).unwrap();
    GameData::open(&GameInstall::new(&root, Some(own), "en")).unwrap()
}

// ---------------------------------------------------------------------------
// Moonglow's pictures.

/// An area drawn by one hypothesis: its scene built once.
struct Drawer<'a> {
    gpu: &'a Gpu,
    game: &'a GameData,
    model: mg_area::AreaModel,
    scene: mg_area::AreaScene,
    renderer: Renderer,
}

impl<'a> Drawer<'a> {
    fn new(
        gpu: &'a Gpu,
        game: &'a GameData,
        are: &Gff,
        git: &Gff,
        h: &Hypothesis,
        on: bool,
    ) -> Self {
        let tileset = mg_area::tileset(game, are.root.resref("Tileset").unwrap()).ok();
        let model = mg_area::AreaModel::read(game, &are.root, &git.root, tileset.as_ref());
        let scene = mg_area::AreaScene::new(gpu, game, &model);
        let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        renderer.game_shaders = on;
        renderer.tile_bucket = h.bucket.clone();
        Drawer { gpu, game, model, scene, renderer }
    }

    fn draw(&mut self, v: &View, fog: bool) -> Rgba {
        let view = mg_area::View {
            fog,
            grass: None,
            camera: v.distance,
            ..mg_area::View::of(&self.model)
        };
        let scene = self.scene.scene(&self.model, &view);
        self.renderer.render_image(self.gpu, &self.game.resman, &scene, &v.camera(), SIZE.0, SIZE.1)
    }
}

/// The area with tile `t` made plain.
fn without(b: &Built, t: usize) -> Gff {
    let mut are = b.r.are.clone();
    are.root.list_mut("Tile_List").unwrap()[t].set("Tile_ID", Value::Int(b.plain));
    are
}

fn clear_of_gui(i: usize) -> bool {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let (x, y) = (i % w, i / w);
    x >= w / 10 && x < w * 9 / 10 && y >= h / 10 && y < h * 7 / 10
}

/// Where two pictures differ by more than 2 in a channel.
fn silhouette(a: &Rgba, b: &Rgba) -> Vec<bool> {
    a.data
        .chunks(4)
        .zip(b.data.chunks(4))
        .map(|(p, q)| (0..3).any(|c| p[c].abs_diff(q[c]) > 2))
        .collect()
}

const DIFFER: i32 = 8;

/// The pixels where `a` and `b` differ by more than [`DIFFER`] in a
/// channel, eroded by one pixel, clear of the GUI.
fn differ(a: &Rgba, b: &Rgba) -> Vec<usize> {
    let w = SIZE.0 as usize;
    let n = w * SIZE.1 as usize;
    let d: Vec<bool> = (0..n)
        .map(|i| {
            (0..3).any(|c| {
                (i32::from(a.data[i * 4 + c]) - i32::from(b.data[i * 4 + c])).abs() > DIFFER
            })
        })
        .collect();
    (0..n)
        .filter(|&i| {
            let (x, y) = (i % w, i / w);
            x > 0
                && y > 0
                && x + 1 < w
                && y + 1 < SIZE.1 as usize
                && [i, i - 1, i + 1, i - w, i + w].iter().all(|&j| d[j])
                && clear_of_gui(i)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The views and their markers.

/// The views, in the script's order: W over tcm02_c04_21 (tile 0), H over
/// tcm02_f07_04 (tile 6), each where its pairs keep the most pixels with
/// every stock tile standing (`item6a_cameras`); K over our control
/// tile's cards (C4).
const VIEWS: [View; 3] = [
    View {
        paper: 'W',
        feet: Vec3::new(8.8, 4.6, GROUND),
        facing: 210.0,
        distance: 13.75,
        pitch: 40.0,
    },
    View {
        paper: 'H',
        feet: Vec3::new(19.5, 12.8, GROUND),
        facing: 70.0,
        distance: 3.75,
        pitch: 88.0,
    },
    View {
        paper: 'K',
        feet: Vec3::new(34.9, 33.0, GROUND),
        facing: 90.0,
        distance: 6.0,
        pitch: 70.0,
    },
];
/// The tile each view reads (Tile_List places).
const READS: [usize; 3] = [TELLING[0], TELLING[1], CONTROL_AT];

/// Each view's markers (x, y, the ground's height there, side in m,
/// color), each on flat walkable ground, whole in the view with every tile
/// standing ([`lay_markers`], `item6a_cameras`).
type MarkerAt = (f32, f32, f32, f32, char);
const MARKERS: [&[MarkerAt]; 3] = [
    // W
    &[
        (10.95, 10.35, 10.000, 0.30, 'G'),
        (10.45, 0.50, 10.000, 0.35, 'Y'),
        (10.75, 6.30, 10.000, 0.30, 'C'),
        (11.10, 8.55, 10.000, 0.30, 'G'),
        (10.35, 3.50, 10.000, 0.30, 'Y'),
        (3.90, 10.65, 5.000, 0.50, 'C'),
        (4.95, 7.40, 5.200, 0.50, 'G'),
        (11.75, 4.55, 10.000, 0.30, 'Y'),
        (10.30, 4.85, 10.000, 0.30, 'C'),
        (11.75, 9.70, 10.000, 0.30, 'G'),
        (10.70, 7.40, 10.000, 0.30, 'Y'),
        (10.40, 2.05, 10.000, 0.35, 'C'),
    ],
    // H
    &[
        (17.55, 14.80, 5.000, 0.30, 'G'),
        (19.65, 14.05, 5.000, 0.30, 'Y'),
        (18.95, 18.70, 5.000, 0.35, 'C'),
        (18.10, 15.55, 5.000, 0.30, 'G'),
        (17.05, 19.40, 5.000, 0.35, 'Y'),
        (19.55, 16.40, 5.000, 0.30, 'C'),
        (18.60, 14.45, 5.000, 0.30, 'G'),
        (18.00, 19.05, 5.000, 0.35, 'Y'),
        (19.15, 14.25, 5.000, 0.30, 'C'),
        (17.45, 15.80, 5.000, 0.30, 'G'),
        (18.10, 14.60, 5.000, 0.30, 'Y'),
        (18.80, 16.65, 5.000, 0.30, 'C'),
    ],
    // K
    &[
        (37.80, 32.35, 5.000, 0.30, 'G'),
        (29.35, 38.05, 5.000, 0.35, 'Y'),
        (34.60, 32.35, 5.000, 0.30, 'C'),
        (38.00, 38.05, 5.000, 0.35, 'G'),
        (33.05, 38.05, 5.000, 0.35, 'Y'),
        (32.65, 32.35, 5.000, 0.30, 'C'),
        (35.40, 35.60, 5.000, 0.30, 'G'),
        (36.60, 32.80, 5.000, 0.30, 'Y'),
        (39.30, 35.60, 5.000, 0.30, 'C'),
        (32.90, 33.95, 5.000, 0.30, 'G'),
        (31.25, 33.95, 5.000, 0.30, 'Y'),
        (31.50, 35.60, 5.000, 0.30, 'C'),
    ],
];
/// A marker's height over the ground.
const MARKER_Z: f32 = 0.05;

fn markers(k: usize) -> Vec<Marker> {
    (MARKERS[k].iter())
        .map(|&(x, y, z, side, color)| Marker { at: Vec3::new(x, y, z + MARKER_Z), side, color })
        .collect()
}

/// A marker's placeable model (its name and text): the square [`MARKER_Z`]
/// over the placeable's feet, which stand on the ground, self-lit.
fn marker_model(m: &Marker) -> (String, String) {
    let local = Marker { at: Vec3::new(0.0, 0.0, MARKER_Z), ..*m };
    // (Self-lit: at night the area's light alone leaves them too dim for
    // the camera check's colors, and a doctored picture dimmer still.)
    let text = square_model(&local).replacen(
        "  shininess 1\n",
        "  shininess 1\n  selfillumcolor 1 1 1\n",
        1,
    );
    (model_name(&local), text)
}

/// Each view's markers laid out as item 6's: their search boxes and where
/// the camera puts their middles.
fn layout() -> Layout {
    let views = (VIEWS.iter().enumerate())
        .map(|(k, v)| {
            let vp = v.vp();
            let ms = markers(k);
            let (mut boxes, mut expect) = (Vec::new(), Vec::new());
            for m in &ms {
                let px = alone(&square_tris(m, 0), &vp);
                let r = bounds(&px);
                boxes.push([r[0] - MARGIN, r[1] - MARGIN, r[2] + MARGIN, r[3] + MARGIN]);
                expect.push((px.len(), middle(&px)));
            }
            ViewLayout {
                markers: ms,
                boxes,
                expect,
                own: Vec::new(),
                masks: Vec::new(),
                whole: Vec::new(),
                c_half: Vec::new(),
                dropped: Vec::new(),
            }
        })
        .collect();
    Layout { cards: Vec::new(), views }
}

// ---------------------------------------------------------------------------
// Moonglow's sides.

/// Moonglow's side of a view: each hypothesis's picture (B1,
/// B0, B2, B3), the read tile's pixels (where the area with that tile made
/// plain differs, in any hypothesis's picture, Shaders off: every other
/// tile standing), and the pixels the fog leaves alone in every picture.
#[derive(Clone)]
struct Side {
    pics: Vec<Rgba>,
    owner: Vec<bool>,
    unfogged: Vec<bool>,
}

fn pic_name(k: usize, h: &str) -> String {
    format!("moonglow_{}_{h}.png", VIEWS[k].paper.to_ascii_lowercase())
}

/// Moonglow's sides by view, drawn with the game's shaders (Moonglow's
/// default, and the client's programs), saved in `to`; `None` without a
/// GPU.
fn moonglow(b: &Built, to: &Path) -> Option<Vec<Side>> {
    let Some(gpu) = Gpu::headless() else {
        eprintln!("Moonglow's side skipped: no GPU");
        return None;
    };
    let n = (SIZE.0 * SIZE.1) as usize;
    let hs = hypotheses();
    let games: Vec<GameData> = hs.iter().map(|h| game_for(b, h)).collect();
    let (are, git) = (&b.r.are, &b.r.git);
    let mut owners = Vec::new();
    for (k, v) in VIEWS.iter().enumerate() {
        let minus = without(b, READS[k]);
        let mut owner = vec![false; n];
        for (h, g) in hs.iter().zip(&games) {
            let full = Drawer::new(&gpu, g, are, git, h, false).draw(v, true);
            let less = Drawer::new(&gpu, g, &minus, git, h, false).draw(v, true);
            for (o, s) in owner.iter_mut().zip(silhouette(&full, &less)) {
                *o |= s;
            }
        }
        std::fs::write(to.join(format!("owner_{}.pbm", v.paper.to_ascii_lowercase())), pbm(&owner))
            .unwrap();
        owners.push(owner);
    }
    let mut drawers: Vec<Drawer> =
        hs.iter().zip(&games).map(|(h, g)| Drawer::new(&gpu, g, are, git, h, true)).collect();
    let mut sides = Vec::new();
    {
        for (k, v) in VIEWS.iter().enumerate() {
            let pics: Vec<Rgba> = drawers.iter_mut().map(|d| d.draw(v, true)).collect();
            let bare: Vec<Rgba> = drawers.iter_mut().map(|d| d.draw(v, false)).collect();
            let unfogged: Vec<bool> = (0..n)
                .map(|i| {
                    pics.iter()
                        .zip(&bare)
                        .all(|(a, b)| a.data[i * 4..i * 4 + 3] == b.data[i * 4..i * 4 + 3])
                })
                .collect();
            for (h, p) in hs.iter().zip(&pics) {
                common::save_png(p, &to.join(pic_name(k, h.name)));
            }
            let file = format!("unfogged_{}.pbm", v.paper.to_ascii_lowercase());
            std::fs::write(to.join(file), pbm(&unfogged)).unwrap();
            sides.push(Side { pics, owner: owners[k].clone(), unfogged });
        }
    }
    Some(sides)
}

/// Moonglow's sides read back from a start's folder ([`moonglow`]'s files).
fn sides_in(dir: &Path) -> Option<Vec<Side>> {
    let pbm_of = |name: String| std::fs::read(dir.join(name)).ok().and_then(|d| read_pbm(&d));
    let mut sides = Vec::new();
    for (k, v) in VIEWS.iter().enumerate() {
        let p = v.paper.to_ascii_lowercase();
        let mut pics = Vec::new();
        for h in hypotheses() {
            let f = dir.join(pic_name(k, h.name));
            if !f.is_file() {
                return None;
            }
            pics.push(common::read_png(&f));
        }
        let owner = pbm_of(format!("owner_{p}.pbm"))?;
        let unfogged = pbm_of(format!("unfogged_{p}.pbm"))?;
        sides.push(Side { pics, owner, unfogged });
    }
    Some(sides)
}

/// A mask as a PBM (one bit a pixel).
fn pbm(mask: &[bool]) -> Vec<u8> {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let row = w.div_ceil(8);
    let mut out = format!("P4\n{w} {h}\n").into_bytes();
    let mut bits = vec![0u8; row * h];
    for i in (0..mask.len()).filter(|&i| mask[i]) {
        bits[(i / w) * row + (i % w) / 8] |= 0x80 >> (i % 8);
    }
    out.extend(bits);
    out
}

fn read_pbm(data: &[u8]) -> Option<Vec<bool>> {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let header = format!("P4\n{w} {h}\n").into_bytes();
    let bits = data.strip_prefix(header.as_slice())?;
    let row = w.div_ceil(8);
    if bits.len() != row * h {
        return None;
    }
    Some((0..w * h).map(|i| bits[(i / w) * row + (i % w) / 8] & (0x80 >> (i % 8)) != 0).collect())
}

// ---------------------------------------------------------------------------
// The judge (the night run's, tile_bucket.rs on branch tile-order-run: its
// fit, its shift and its pixel rule, every limit as it was).

const AGREE_WITHIN: i32 = 2;
const AGREE_CLEAR: i32 = 3;
const GAIN: (f32, f32) = (0.25, 4.0);
const AGREE_LEAST: usize = 2000;
const RESIDUAL: f32 = 12.0;
const SHIFT: i32 = 6;
/// A pair is decided on this many pixels or more where its two
/// hypotheses' pictures differ.
const PAIR_LEAST: usize = 400;
const T_LOW: f32 = 0.25;
const T_HIGH: f32 = 0.75;
const NEAR_FACTOR: f32 = 0.5;
const NEAR_EXTRA: f32 = 8.0;
/// A hypothesis is like the picture where at most this share of its
/// pixels are unlike it (the night run's 10%, unchanged).
const UNLIKE_MOST: f32 = 0.1;
/// The gate: Moonglow's doctored pictures at most this share unlike.
const GATE: f32 = 0.05;
/// The doctor: gain, offset, noise, blur (px), as the night run's.
const DOCTOR: (f32, f32, f32, f32) = (0.8, 10.0, 4.0, 0.7);

fn fpx(img: &Rgba, i: usize) -> [f32; 3] {
    [0, 1, 2].map(|c| f32::from(img.data[i * 4 + c]))
}

/// The AGREE pixels of a view: the read tile's (fog-free, clear of the
/// GUI) where every hypothesis's picture is within [`AGREE_WITHIN`], at
/// least [`AGREE_CLEAR`] px from any that aren't.
fn agree(s: &Side) -> Vec<usize> {
    let w = SIZE.0 as usize;
    let n = w * SIZE.1 as usize;
    let first = &s.pics[0];
    let same: Vec<bool> = (0..n)
        .map(|i| {
            s.pics[1..].iter().all(|p| {
                (0..3).all(|c| {
                    (i32::from(p.data[i * 4 + c]) - i32::from(first.data[i * 4 + c])).abs()
                        <= AGREE_WITHIN
                })
            })
        })
        .collect();
    let k = AGREE_CLEAR as isize;
    (0..n)
        .filter(|&i| clear_of_gui(i) && s.owner[i] && s.unfogged[i])
        .filter(|&i| {
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            (-k..=k).all(|dy| {
                (-k..=k).all(|dx| {
                    let (xx, yy) = (x + dx, y + dy);
                    xx < 0
                        || yy < 0
                        || xx >= w as isize
                        || yy >= SIZE.1 as isize
                        || same[yy as usize * w + xx as usize]
                })
            })
        })
        .collect()
}

/// A picture moved by (dx, dy), the edge repeated.
fn moved(img: &Rgba, (dx, dy): (i32, i32)) -> Rgba {
    let (w, h) = (img.width as i32, img.height as i32);
    let mut out = img.clone();
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = ((x - dx).clamp(0, w - 1), (y - dy).clamp(0, h - 1));
            let (s, d) = (((sy * w + sx) * 4) as usize, ((y * w + x) * 4) as usize);
            out.data[d..d + 4].copy_from_slice(&img.data[s..s + 4]);
        }
    }
    out
}

/// A gain and offset per channel, client = gain × ours + offset, fitted by
/// least squares over `at`, then again without the worst tenth; and the
/// residual, the mean absolute difference taken back to ours.
type Fit = ([f32; 3], [f32; 3], f32);

fn fit(client: &Rgba, ours: &Rgba, at: &[usize]) -> Option<Fit> {
    let at: Vec<usize> = at
        .iter()
        .copied()
        .filter(|&i| client.data[i * 4..i * 4 + 3].iter().all(|&v| v < 255))
        .collect();
    if at.is_empty() {
        return None;
    }
    let solve = |at: &[usize]| {
        let mut g = [1.0; 3];
        let mut o = [0.0; 3];
        for c in 0..3 {
            let n = at.len() as f32;
            let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
            for &i in at {
                let (x, y) = (fpx(ours, i)[c], fpx(client, i)[c]);
                (sx, sy, sxx, sxy) = (sx + x, sy + y, sxx + x * x, sxy + x * y);
            }
            let den = n * sxx - sx * sx;
            if den.abs() > 1e-3 {
                g[c] = (n * sxy - sx * sy) / den;
                o[c] = (sy - g[c] * sx) / n;
            } else {
                o[c] = (sy - sx) / n;
            }
        }
        (g, o)
    };
    let err = |g: &[f32; 3], o: &[f32; 3], i: usize| {
        let (a, b) = (fpx(ours, i), fpx(client, i));
        (0..3).map(|c| (g[c] * a[c] + o[c] - b[c]).abs()).sum::<f32>() / 3.0
    };
    let (g, o) = solve(&at);
    let mut by: Vec<(f32, usize)> = at.iter().map(|&i| (err(&g, &o, i), i)).collect();
    by.sort_by(|a, b| a.0.total_cmp(&b.0));
    let kept: Vec<usize> = by[..by.len() - by.len() / 10].iter().map(|p| p.1).collect();
    let (g, o) = solve(&kept);
    if g.iter().any(|g| *g <= 0.0) {
        return Some((g, o, f32::INFINITY));
    }
    let back = |i: usize| {
        let (a, b) = (fpx(ours, i), fpx(client, i));
        (0..3).map(|c| ((b[c] - o[c]) / g[c] - a[c]).abs()).sum::<f32>() / 3.0
    };
    let residual = kept.iter().map(|&i| back(i)).sum::<f32>() / kept.len() as f32;
    Some((g, o, residual))
}

/// How many of `mask`'s pixels are unlike `truth`: the client (fitted back
/// to ours) off it by more than half the nearest of `others` there, and
/// more than the fit's residual and [`NEAR_EXTRA`].
fn unlike(
    client: &Rgba,
    (g, o, residual): Fit,
    truth: &Rgba,
    others: &[&Rgba],
    mask: &[usize],
) -> usize {
    let dist = |p: [f32; 3], q: [f32; 3]| (0..3).map(|k| (p[k] - q[k]).abs()).sum::<f32>() / 3.0;
    mask.iter()
        .filter(|&&i| {
            let c = fpx(client, i);
            let back = [0, 1, 2].map(|k| (c[k] - o[k]) / g[k]);
            let w = fpx(truth, i);
            let near = others.iter().map(|p| dist(fpx(p, i), w)).fold(f32::MAX, f32::min);
            dist(back, w) > (NEAR_FACTOR * near).max(residual + NEAR_EXTRA)
        })
        .count()
}

/// What one picture of a view reads.
#[derive(Clone, Debug, PartialEq)]
enum Read {
    /// A telling tile: each pair's pixels; per pair the share of them
    /// unlike its first and its second hypothesis; per hypothesis (B1, B0,
    /// B2) the share of the decided pairs' pixels unlike it.
    Tile {
        pairs: [usize; 3],
        pair_shares: [[f32; 2]; 3],
        shares: [f32; 3],
    },
    /// The control: C4 "hidden" (the night animation played), "shown" (not
    /// played: B3) or "neither".
    C4(&'static str),
    CantTell(String),
}

/// One picture of view `k` read against Moonglow's side; `Err` voids it
/// (the camera, or a shift over 1 px).
fn read_view(client: &Rgba, s: &Side, vl: &ViewLayout, k: usize) -> Result<Read, String> {
    if (client.width, client.height) != SIZE {
        return Err(format!("the picture is {}x{}", client.width, client.height));
    }
    markers_check(client, vl).map_err(|line| format!("not the camera: {line}"))?;
    let agreeing = agree(s);
    let mut best = (f32::MAX, (0, 0));
    for dy in -SHIFT..=SHIFT {
        for dx in -SHIFT..=SHIFT {
            if let Some((_, _, r)) = fit(&moved(client, (dx, dy)), &s.pics[0], &agreeing)
                && r < best.0
            {
                best = (r, (dx, dy));
            }
        }
    }
    let (sx, sy) = best.1;
    if sx.abs() > 1 || sy.abs() > 1 {
        return Err(format!("the picture is shifted by {:?}", best.1));
    }
    let fitted = match fit(client, &s.pics[0], &agreeing) {
        Some(f)
            if agreeing.len() >= AGREE_LEAST
                && (0..3).all(|c| f.0[c] >= GAIN.0 && f.0[c] <= GAIN.1)
                && f.2 <= RESIDUAL =>
        {
            f
        }
        f => return Ok(Read::CantTell(format!("{} AGREE px, fit {f:?}", agreeing.len()))),
    };
    // A pair's pixels: where its pictures differ, on the read tile, the fog
    // free, held to the shift found.
    let w = SIZE.0 as usize;
    let mask = |a: usize, b: usize| -> Vec<usize> {
        differ(&s.pics[a], &s.pics[b])
            .into_iter()
            .filter(|&i| s.owner[i] && s.unfogged[i])
            .filter(|&i| {
                let (x, y) = ((i % w) as isize + sx as isize, (i / w) as isize + sy as isize);
                x >= 0
                    && y >= 0
                    && x < w as isize
                    && y < SIZE.1 as isize
                    && s.owner[y as usize * w + x as usize]
            })
            .collect()
    };
    let share = |n: usize, of: usize| n as f32 / of.max(1) as f32;
    if k == 2 {
        // C4: B2's picture (hidden) against B3's (shown).
        let m = mask(2, 3);
        if m.len() < PAIR_LEAST {
            return Ok(Read::CantTell(format!("C4: {} px", m.len())));
        }
        let (a, b) = (&s.pics[2], &s.pics[3]);
        let (g, o, _) = fitted;
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for &i in &m {
            let (c, pa, pb) = (fpx(client, i), fpx(a, i), fpx(b, i));
            for q in 0..3 {
                let c = (c[q] - o[q]) / g[q];
                num += f64::from((c - pa[q]) * (pb[q] - pa[q]));
                den += f64::from((pb[q] - pa[q]).powi(2));
            }
        }
        let t = (num / den.max(1.0)) as f32;
        let word = if t <= T_LOW
            && share(unlike(client, fitted, a, &[b], &m), m.len()) <= UNLIKE_MOST
        {
            "hidden"
        } else if t >= T_HIGH && share(unlike(client, fitted, b, &[a], &m), m.len()) <= UNLIKE_MOST
        {
            "shown"
        } else {
            "neither"
        };
        return Ok(Read::C4(word));
    }
    let masks = PAIRS.map(|(a, b)| mask(a, b));
    let pairs = masks.clone().map(|m| m.len());
    let pair_shares = std::array::from_fn(|p| {
        let (a, b) = PAIRS[p];
        let m = &masks[p];
        [
            share(unlike(client, fitted, &s.pics[a], &[&s.pics[b]], m), m.len()),
            share(unlike(client, fitted, &s.pics[b], &[&s.pics[a]], m), m.len()),
        ]
    });
    let mut union: Vec<usize> =
        masks.iter().filter(|m| m.len() >= PAIR_LEAST).flatten().copied().collect();
    union.sort_unstable();
    union.dedup();
    if union.is_empty() {
        return Ok(Read::CantTell(format!("no pair decided: {pairs:?} px")));
    }
    let shares = std::array::from_fn(|h| {
        let others: Vec<&Rgba> = (0..3).filter(|&o| o != h).map(|o| &s.pics[o]).collect();
        share(unlike(client, fitted, &s.pics[h], &others, &union), union.len())
    });
    Ok(Read::Tile { pairs, pair_shares, shares })
}

const NAMES: [&str; 4] = ["B1", "B0", "B2", "B3"];

/// A start's six pictures (two a view) judged: void where a picture is
/// (the camera, a shift) or C4 is shown (B3); else the hypothesis within
/// [`UNLIKE_MOST`] on both telling tiles, in both of their pictures, every
/// rival beyond it; else "can't tell". B2 needs C4 hidden in both pictures
/// of K (B3 draws as B2 on the stock tiles). The last line is
/// `A: <B1|B0|B2|can't tell>`.
fn judge(l: &Layout, sides: &[Side], pics: &[[Rgba; 2]; 3]) -> (Verdict, Vec<String>) {
    let mut lines = Vec::new();
    // Per telling tile and hypothesis, the larger share of its two
    // pictures; `None` where a picture can't tell.
    let mut worst: [Option<[f32; 3]>; 2] = [Some([0.0; 3]); 2];
    let mut c4_hidden = true;
    for k in 0..3 {
        for (n, pic) in pics[k].iter().enumerate() {
            let r = match read_view(pic, &sides[k], &l.views[k], k) {
                Ok(r) => r,
                Err(why) => {
                    lines.push(format!("{} {}: void, {why}", VIEWS[k].paper, n + 1));
                    return (Verdict::Void(why), lines);
                }
            };
            lines.push(format!("{} {}: {r:?}", VIEWS[k].paper, n + 1));
            match r {
                Read::Tile { shares, .. } => {
                    if let Some(w) = &mut worst[k] {
                        for h in 0..3 {
                            w[h] = w[h].max(shares[h]);
                        }
                    }
                }
                Read::C4("shown") => {
                    let why = "C4 shown: the control tile's night animation is not played (B3)";
                    return (Verdict::Void(why.into()), lines);
                }
                Read::C4(word) => c4_hidden &= word == "hidden",
                Read::CantTell(_) if k < 2 => worst[k] = None,
                Read::CantTell(_) => c4_hidden = false,
            }
        }
    }
    let like = |h: usize| worst.iter().all(|w| w.is_some_and(|w| w[h] <= UNLIKE_MOST));
    let liked: Vec<usize> = (0..3).filter(|&h| like(h)).collect();
    let names: Vec<&str> = liked.iter().map(|&h| NAMES[h]).collect();
    lines.push(format!(
        "within {:.0}% on both tiles: {names:?} (each tile's worst shares, B1 B0 B2: {worst:?})",
        UNLIKE_MOST * 100.0
    ));
    let answer = match liked[..] {
        [h] if NAMES[h] != "B2" || c4_hidden => NAMES[h].to_string(),
        [_] => "can't tell (B2 or B3: C4 not read hidden in both pictures)".into(),
        _ => format!("can't tell ({names:?} within)"),
    };
    lines.push(format!("A: {answer}"));
    (Verdict::Judged, lines)
}

/// A picture with gain, offset, noise (a seed of its own) and a blur (the
/// night run's doctor).
fn doctored(img: &Rgba, (gain, offset, noise, blur): (f32, f32, f32, f32), seed: u64) -> Rgba {
    let mut rng = fastrand::Rng::with_seed(seed);
    let (w, h) = (img.width as usize, img.height as usize);
    let mut out = img.clone();
    // (A 3 × 3 blur weighted so its spread is about `blur` px.)
    let k = (-(1.0 / (2.0 * blur * blur))).exp();
    for y in 0..h {
        for x in 0..w {
            for c in 0..3 {
                let (mut s, mut n) = (0.0, 0.0);
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let (xx, yy) = (
                            (x as i32 + dx).clamp(0, w as i32 - 1),
                            (y as i32 + dy).clamp(0, h as i32 - 1),
                        );
                        let wgt = k.powi(dx.abs() + dy.abs());
                        s += wgt * f32::from(img.data[(yy as usize * w + xx as usize) * 4 + c]);
                        n += wgt;
                    }
                }
                let v = gain * s / n + offset + (rng.f32() * 2.0 - 1.0) * noise;
                out.data[(y * w + x) * 4 + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// The gate on Moonglow's side: its markers found where the layout puts
/// them in every view; each telling tile's pairs decided ([`PAIR_LEAST`]);
/// each hypothesis's doctored picture ([`DOCTOR`]) at most [`GATE`] unlike
/// it in every pair it is in; and each doctored set judged
/// as its hypothesis (B3 void by C4). The lines of what was found.
fn gate(l: &Layout, sides: &[Side]) -> (bool, Vec<String>) {
    let mut ok = true;
    let mut lines = Vec::new();
    for (k, v) in VIEWS.iter().enumerate() {
        let img = &sides[k].pics[0];
        let pass = check_ok(img, &l.views[k]);
        ok &= pass;
        let line = markers_check(img, &l.views[k]).unwrap_or_else(|e| e);
        lines.push(format!("{}: {line}{}", v.paper, if pass { "" } else { ": FAILS" }));
    }
    for k in 0..2 {
        let (v, s) = (&VIEWS[k], &sides[k]);
        for h in 0..3 {
            let d = doctored(&s.pics[h], DOCTOR, 10 * k as u64 + h as u64);
            let r = read_view(&d, s, &l.views[k], k);
            let Ok(Read::Tile { pairs, pair_shares, shares }) = r else {
                lines.push(format!("{} {}'s doctored picture: {r:?}: FAILS", v.paper, NAMES[h]));
                ok = false;
                continue;
            };
            for (p, (a, b)) in PAIRS.iter().enumerate() {
                let side = if *a == h {
                    0
                } else if *b == h {
                    1
                } else {
                    continue;
                };
                let pass = pairs[p] >= PAIR_LEAST && pair_shares[p][side] <= GATE;
                ok &= pass;
                lines.push(format!(
                    "gate {} {}/{} ({} px): {}'s doctored picture {:.2}% unlike it{}",
                    v.paper,
                    NAMES[*a],
                    NAMES[*b],
                    pairs[p],
                    NAMES[h],
                    pair_shares[p][side] * 100.0,
                    if pass { "" } else { ": FAILS" }
                ));
            }
            lines.push(format!(
                "{} {}'s doctored picture: unlike B1 {:.2}%, B0 {:.2}%, B2 {:.2}%",
                v.paper,
                NAMES[h],
                shares[0] * 100.0,
                shares[1] * 100.0,
                shares[2] * 100.0
            ));
        }
    }
    // Each hypothesis's doctored set judged (both telling views and K).
    for h in 0..4 {
        let pics: [[Rgba; 2]; 3] = std::array::from_fn(|k| {
            std::array::from_fn(|n| {
                doctored(&sides[k].pics[h], DOCTOR, 100 + 10 * k as u64 + n as u64)
            })
        });
        let (verdict, judged) = judge(l, sides, &pics);
        let named = words(&judged).get("A").cloned();
        let pass = if NAMES[h] == "B3" {
            matches!(&verdict, Verdict::Void(why) if why.starts_with("C4 shown"))
        } else {
            verdict == Verdict::Judged && named.as_deref() == Some(NAMES[h])
        };
        ok &= pass;
        lines.push(format!(
            "{}'s doctored set: {verdict:?}, A {named:?}{}",
            NAMES[h],
            if pass { "" } else { ": FAILS" }
        ));
    }
    (ok, lines)
}

/// Every marker of a view found, each within [`LIMIT`].
fn check_ok(img: &Rgba, vl: &ViewLayout) -> bool {
    markers_check(img, vl).is_ok() && find_markers(img, vl).iter().all(Option::is_some)
}

// ---------------------------------------------------------------------------
// The markers' layout (`item6a_cameras`).

/// The world's triangles of every tile's drawn meshes (each tile's model
/// in its rest pose), as occluders (id 0).
fn tile_tris(game: &GameData, b: &Built) -> Vec<Tri> {
    let mut out = Vec::new();
    for t in 0..16 {
        let name =
            (b.tiles.iter()).find(|p| p.0 == t).map_or("tcm02_a01_01".to_string(), |p| p.1.clone());
        let data = game.resman.get_named(&name, ResType::MDL).unwrap();
        let m = Model::read(&data).unwrap();
        let pose = mg_render::rest_pose(&m);
        let at = Vec3::new((t % 4) as f32 * 10.0 + 5.0, (t / 4) as f32 * 10.0 + 5.0, 0.0);
        for (k, node) in m.nodes.iter().enumerate() {
            let Some(mesh) = node.mesh().filter(|mesh| mesh.render) else { continue };
            for f in &mesh.faces {
                let v = f
                    .vertices
                    .map(|i| at + pose[k].transform_point3(mesh.vertices[i as usize].into()));
                out.push(Tri { v, id: 0, color: ' ' });
            }
        }
    }
    out
}

/// The markers of a view: on the drawn floor its pixels see first (any
/// tile's, flat under the whole square), nearer than the fog, each seen
/// whole with every tile standing ([`tile_tris`]),
/// of enough pixels, inside the picture and clear of the interface; then
/// up to 12, the first the farthest from the picture's middle, each next
/// the farthest from those laid, no two boxes overlapping (item 6's rule).
fn lay_markers(occluders: &[Tri], v: &View) -> Vec<Marker> {
    let vp = v.vp();
    let inv = vp.inverse();
    let mut free: Vec<(Marker, Rect, [f32; 2])> = Vec::new();
    for fy in (0..16).map(|k| 0.04 + 0.05 * k as f32) {
        for fx in (0..10).map(|k| 0.05 + 0.1 * k as f32) {
            let (nx, ny) = (fx * 2.0 - 1.0, 1.0 - fy * 2.0);
            let (a, b) = (
                inv.project_point3(Vec3::new(nx, ny, 0.0)),
                inv.project_point3(Vec3::new(nx, ny, 1.0)),
            );
            // The floor the pixel sees: the drawn tiles' first upward face
            // on its ray (a walkway may stand above its walkmesh).
            let dir = (b - a).normalize();
            let Some((d, _)) = first_hit(occluders, a, dir).filter(|(_, t)| upward(t.v)) else {
                continue;
            };
            let p = a + dir * d;
            let (x, y) = (round_to(p.x, 0.05), round_to(p.y, 0.05));
            if !(0.5..39.5).contains(&x) || !(0.5..39.5).contains(&y) {
                continue;
            }
            let Some(z) = floor_at(occluders, x, y, p.z + 0.3) else { continue };
            let at = Vec3::new(x, y, z + MARKER_Z);
            // (Nearer than the fog's start: the client's, 30 m less 20 plus
            // the script's distance at fog amount 0, mg_area::fog_from.)
            if v.camera().eye.distance(at) > v.distance + 10.0 - 1.0 {
                continue;
            }
            let base = round_to((0.03 * v.camera().eye.distance(at)).clamp(0.3, 1.0), 0.05);
            let Some((m, px)) = (0..=14)
                .map(|k| round_to(base + 0.05 * k as f32, 0.05))
                .filter(|side| *side <= 1.0 + 1e-4)
                .map(|side| {
                    let m = Marker { at, side, color: ' ' };
                    (m, alone(&square_tris(&m, 0), &vp))
                })
                .find(|(_, px)| px.len() >= 150.max(LAID))
            else {
                continue;
            };
            // (On a flat floor: the drawn floor under its corners at its
            // middle's height.)
            let h = m.side / 2.0;
            let flat = [(-h, -h), (h, -h), (h, h), (-h, h)].iter().all(|(dx, dy)| {
                floor_at(occluders, x + dx, y + dy, z + 0.3).is_some_and(|g| (g - z).abs() <= 0.01)
            });
            if !flat {
                continue;
            }
            let mut tris = occluders.to_vec();
            tris.extend(square_tris(&m, 1));
            let seen = render(&tris, &vp).iter().filter(|&&i| i == 1).count();
            let r = bounds(&px);
            let b = [r[0] - MARGIN, r[1] - MARGIN, r[2] + MARGIN, r[3] + MARGIN];
            if seen == px.len() && inside(r, 4) && !GUI.iter().any(|g| overlap(*g, b)) {
                free.push((m, b, middle(&px)));
            }
        }
    }
    let (mut laid, mut boxes, mut at): (Vec<Marker>, Vec<Rect>, Vec<[f32; 2]>) =
        (Vec::new(), Vec::new(), Vec::new());
    let center = [SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0];
    while laid.len() < 12 {
        let score = |m: &[f32; 2]| {
            if at.is_empty() {
                far(*m, center)
            } else {
                at.iter().map(|a| far(*a, *m)).fold(f32::MAX, f32::min)
            }
        };
        let Some((m, b, mid)) = free
            .iter()
            .filter(|(_, b, _)| !boxes.iter().any(|k| overlap(*k, *b)))
            .max_by(|a, b| score(&a.2).total_cmp(&score(&b.2)))
            .copied()
        else {
            break;
        };
        laid.push(Marker { color: ['G', 'Y', 'C'][laid.len() % 3], ..m });
        boxes.push(b);
        at.push(mid);
    }
    laid
}

// ---------------------------------------------------------------------------
// The register.

fn register(l: &Layout) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# Item 6, paper A: a stock tile's buckets at night (the GO word {GO})\n");
    let _ = writeln!(
        s,
        "area: {TILESET} 4x4 at night (IsNight 1, no day/night cycle), ambient and diffuse {:06X}, \
         fog amount 0, FogClipDist {FOG_CLIP}; every tile the plain tcm02_a01_01 (ground {GROUND} m) but the \
         stock tiles {STOCK:?} (model, Tile_List place) and our control tile at {CONTROL_AT} (a gray floor, \
         cards {CONTROLS:?}, {CTL} m standing, C4 keyed to alpha 0 by its night animation; the plain tile's \
         walkmesh). The player invisible; Moonglow's grass off.",
        lighting().ambient
    );
    let _ = writeln!(
        s,
        "hypotheses: B1 a keyed mesh keeps its bucket (Moonglow, TileBucket::Today); B0 it takes its own \
         animated alpha (OwnAnimated); B2 the bucket takes the file's alpha (File); B3 the animation not played \
         (File, our tile's night animation left out): told by C4 alone, and it voids the start."
    );
    let _ = writeln!(
        s,
        "\n## Views (picture {}x{}, a script's SetCameraFacing: 45 degrees, focus 1.25 m)",
        SIZE.0, SIZE.1
    );
    for (k, v) in VIEWS.iter().enumerate() {
        let _ = writeln!(
            s,
            "{}: reads tile {} ; feet ({:.2}, {:.2}, {:.2}), facing {}, distance {}, pitch {}; eye {:.3?}",
            v.paper,
            READS[k],
            v.feet.x,
            v.feet.y,
            v.feet.z,
            v.facing,
            v.distance,
            v.pitch,
            v.camera().eye.to_array()
        );
        for m in &l.views[k].markers {
            let _ = writeln!(
                s,
                "  marker {} at ({:.2}, {:.2}) side {:.2}",
                m.color, m.at.x, m.at.y, m.side
            );
        }
    }
    let _ = writeln!(
        s,
        "\n## The camera check\nitem 6's: at least {MARKERS_LEAST} markers found, each within {LIMIT} px of where \
         the camera puts it; two pictures a view whose markers agree within {STEADY} px. A picture shifted by \
         over 1 px against Moonglow's (the night run's search, +-{SHIFT} px) is void."
    );
    let _ = writeln!(
        s,
        "\n## The judge (the night run's fit and pixel rule, every limit unchanged)\n\
         Moonglow's pictures drawn with the game's shaders (Moonglow's default). A view's tile: where the area \
         with that tile made plain differs (over 2 levels), in any hypothesis's picture, Shaders off, every other \
         tile standing; only pixels the fog leaves alone and clear of the interface are read. The fit: gain and \
         offset per channel over the tile's AGREE pixels (every hypothesis within {AGREE_WITHIN} levels, \
         {AGREE_CLEAR} px clear), least squares, the worst tenth dropped; can't tell under {AGREE_LEAST} AGREE \
         px, a gain outside {GAIN:?} or a residual over {RESIDUAL}. A pair's pixels: where its two pictures differ \
         by over 8 levels (eroded 1 px) on the tile; decided on {PAIR_LEAST} px or more. A pixel is unlike a \
         hypothesis where the client, fitted back, is off it by more than {NEAR_FACTOR} of the nearest rival's \
         distance there and more than the residual + {NEAR_EXTRA}."
    );
    let _ = writeln!(
        s,
        "decision: a hypothesis (B1, B0, B2) wins when at most {:.0}% of its decided pairs' pixels are unlike it \
         on both telling tiles, in both pictures of each, and every rival is beyond that on one; else can't tell. \
         C4 (K's view) is read B2 against B3 over the pixels where they differ: t (the client's projection) \
         {T_LOW} or less and within {:.0}% hidden (played), {T_HIGH} or more and within it shown (B3: the start \
         is void), else neither; B2 wins only with C4 hidden in both of K's pictures. No retry without a new \
         paper.",
        UNLIKE_MOST * 100.0,
        UNLIKE_MOST * 100.0
    );
    let _ = writeln!(
        s,
        "gate (Moonglow's side, before any start): every marker found in Moonglow's pictures; each telling \
         pair decided; each hypothesis's picture doctored (gain {}, offset {}, noise {}, blur {} px) at most \
         {:.0}% unlike it in every pair it is in; each doctored set judged as its hypothesis (B3: void by C4).",
        DOCTOR.0,
        DOCTOR.1,
        DOCTOR.2,
        DOCTOR.3,
        GATE * 100.0
    );
    let _ = writeln!(s, "\n## The control tile's model\n{}", control_model("CONTROL", false));
    let _ = writeln!(s, "\n## The entry script\n{}", script_of(&VIEWS, &[]));
    s
}

// ---------------------------------------------------------------------------
// The start.

/// A start's folder judged: the register's hashes, the settings' camera
/// part, the log (each view's feet), then [`judge`].
fn judge_start(l: &Layout, dir: &Path) -> (Verdict, Vec<String>) {
    let void = |why: &str| (Verdict::Void(why.into()), Vec::new());
    let Ok(hashes) = std::fs::read_to_string(dir.join("register_files.txt")) else {
        return void("no register_files.txt");
    };
    for line in hashes.lines() {
        let Some((name, sum)) = line.split_once(' ') else { continue };
        let now = std::fs::read(dir.join(name)).map(|d| hex(&d)).unwrap_or_default();
        if now != sum {
            return void(&format!("{name} is not the registered one"));
        }
    }
    if !settings_alike(dir) {
        return void("the settings' camera part");
    }
    let Some(sides) = sides_in(dir) else {
        return void("Moonglow's pictures are not in the folder");
    };
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let value = |key: &str| log.lines().find_map(|l| l.split(key).nth(1)).map(str::trim);
    let mut pics = Vec::new();
    for v in &VIEWS {
        let at: Vec<f32> = value(&format!("MG_VIEW {} ", v.paper))
            .map(|s| s.split_whitespace().filter_map(|x| x.parse().ok()).collect())
            .unwrap_or_default();
        let want = v.feet.to_array();
        if at.len() != 3 || at.iter().zip(want).any(|(a, b)| (a - b).abs() > 0.05) {
            return void(&format!("the player is not at {}'s feet ({at:?})", v.paper));
        }
        let p = v.paper.to_ascii_lowercase();
        let mut two = Vec::new();
        for n in [1, 2] {
            let f = dir.join(format!("{p}_{n}.png"));
            if !f.is_file() {
                return void(&format!("no picture {p}_{n}"));
            }
            two.push(common::read_png(&f));
        }
        pics.push(<[Rgba; 2]>::try_from(two).unwrap());
    }
    let pics: [[Rgba; 2]; 3] = pics.try_into().unwrap();
    let (v, mut lines) = judge(l, &sides, &pics);
    lines.insert(0, format!("version {}", value("MG_VERSION ").unwrap_or("?")));
    (v, lines)
}

// ---------------------------------------------------------------------------
// The tests.

/// The self-test's side of view `k`: noise, the read tile a textured box,
/// on a telling view a window where B1, B0 and B2 differ (B3 as B2), on K
/// a card B3 alone shows; the markers painted.
fn synthetic(l: &Layout, k: usize) -> Side {
    let (w, n) = (SIZE.0 as usize, (SIZE.0 * SIZE.1) as usize);
    let rect = |x0: usize, y0: usize, x1: usize, y1: usize| {
        (y0..y1).flat_map(move |y| (x0..x1).map(move |x| y * w + x))
    };
    let mut owner = vec![false; n];
    let mut base = noise(k as u64 + 1);
    for i in rect(200, 120, 820, 500) {
        owner[i] = true;
        let (x, y) = (i % w, i / w);
        let t = ((x / 9 + y / 7) % 7) as u8;
        put(&mut base, i, [60 + t * 18, 50 + t * 15, 40 + t * 12]);
    }
    let mut pics = vec![base; 4];
    let colors: [[u8; 3]; 4] = if k < 2 {
        [[40, 45, 50], [210, 195, 170], [120, 110, 100], [120, 110, 100]]
    } else {
        [[110, 110, 110], [110, 110, 110], [110, 110, 110], [220, 40, 220]]
    };
    for (p, c) in pics.iter_mut().zip(colors) {
        for i in rect(420, 220, 560, 330) {
            put(p, i, c);
        }
        paint_markers(p, &VIEWS[k], &l.views[k]);
    }
    Side { pics, owner, unfogged: vec![true; n] }
}

/// The judge on synthetic pictures: each hypothesis named from its own
/// doctored pictures, B3 void by C4, the rest "can't tell" or void as
/// painted; and the gate passes them.
#[test]
fn item6a_self_test() {
    let l = layout();
    for (k, vl) in l.views.iter().enumerate() {
        assert!(
            vl.markers.len() >= MARKERS_LAID,
            "{}: {} markers",
            VIEWS[k].paper,
            vl.markers.len()
        );
    }
    let sides: Vec<Side> = (0..3).map(|k| synthetic(&l, k)).collect();
    let set = |h: [usize; 3], seed: u64| -> [[Rgba; 2]; 3] {
        std::array::from_fn(|k| {
            std::array::from_fn(|n| {
                doctored(&sides[k].pics[h[k]], DOCTOR, seed + 10 * k as u64 + n as u64)
            })
        })
    };
    let answer = |pics: &[[Rgba; 2]; 3]| {
        let (v, lines) = judge(&l, &sides, pics);
        (v, words(&lines).get("A").cloned().unwrap_or_default(), lines)
    };
    let mut failures = Vec::new();
    for (h, name) in NAMES.iter().enumerate().take(3) {
        let (v, a, lines) = answer(&set([h, h, h], 1));
        if v != Verdict::Judged || a != *name {
            failures.push(format!("{name}: {v:?} {a} {lines:#?}"));
        }
    }
    // B3: C4 shown voids.
    if !matches!(answer(&set([3, 3, 3], 1)).0, Verdict::Void(why) if why.starts_with("C4 shown")) {
        failures.push("B3: not void".into());
    }
    // The tiles disagreeing, one tile's window half one hypothesis's and half
    // another's, a dark client (gain 0.2), C4 neither: can't tell.
    let mut half = set([0, 0, 0], 1);
    // (Half: the left half of the pixels where W's B1 and B0 differ.)
    let (b1, b0) = (&sides[0].pics[0], &sides[0].pics[1]);
    let mut telling: Vec<usize> = (0..b1.data.len() / 4)
        .filter(|i| (0..3).any(|c| b1.data[i * 4 + c].abs_diff(b0.data[i * 4 + c]) > 8))
        .collect();
    telling.sort_by_key(|i| i % SIZE.0 as usize);
    telling.truncate(telling.len() / 2);
    for (n, pic) in half[0].iter_mut().enumerate() {
        let other = doctored(b0, DOCTOR, 50 + n as u64);
        for &i in &telling {
            pic.data[i * 4..i * 4 + 4].copy_from_slice(&other.data[i * 4..i * 4 + 4]);
        }
    }
    // (The markers kept as drawn: self-lit, they stay bright in a dark
    // client's picture; a picture dark with them is void, not judged.)
    let mut dark = set([0, 0, 0], 1);
    dark[1] = std::array::from_fn(|n| {
        let mut pic = doctored(&sides[1].pics[0], (0.2, 0.0, 1.0, 0.5), 60 + n as u64);
        for r in &l.views[1].boxes {
            let [x0, y0, x1, y1] = r.map(|v| v.max(0) as usize);
            for y in y0..y1.min(SIZE.1 as usize) {
                for x in x0..x1.min(SIZE.0 as usize) {
                    let i = (y * SIZE.0 as usize + x) * 4;
                    pic.data[i..i + 4].copy_from_slice(&sides[1].pics[0].data[i..i + 4]);
                }
            }
        }
        pic
    });
    let all_dark: [[[Rgba; 2]; 3]; 2] = std::array::from_fn(|n| {
        let mut pics = set([0, 0, 0], 1);
        pics[1][n] = doctored(&sides[1].pics[0], (0.2, 0.0, 1.0, 0.5), 80 + n as u64);
        pics
    });
    for (n, pics) in all_dark.iter().enumerate() {
        if !matches!(answer(pics).0, Verdict::Void(ref why) if why.starts_with("not the camera")) {
            failures.push(format!("dark with its markers, picture {n}: not void"));
        }
    }
    let mut neither = set([2, 2, 2], 1);
    neither[2] =
        std::array::from_fn(|n| doctored(&sides[2].pics[0], (1.0, 0.0, 30.0, 0.5), 70 + n as u64));
    for (what, pics, want) in [
        ("tiles disagree", set([0, 1, 0], 1), "can't tell"),
        ("half window", half, "can't tell"),
        ("dark", dark, "can't tell"),
        ("C4 neither", neither, "can't tell"),
    ] {
        let (v, a, lines) = answer(&pics);
        if v != Verdict::Judged || !a.starts_with(want) {
            failures.push(format!("{what}: {v:?} {a} {lines:#?}"));
        }
    }
    // Shifted pictures and another view's camera: void.
    for s in SHIFTS {
        let mut pics = set([0, 0, 0], 1);
        pics[0][1] = shifted(&pics[0][1], s);
        if !matches!(answer(&pics).0, Verdict::Void(_)) {
            failures.push(format!("shifted {s:?}: not void"));
        }
    }
    let mut swapped = set([0, 0, 0], 1);
    swapped[0] = swapped[1].clone();
    if !matches!(answer(&swapped).0, Verdict::Void(_)) {
        failures.push("H's pictures as W's: not void".into());
    }
    let (ok, lines) = gate(&l, &sides);
    if !ok {
        failures.push(format!("the gate on the synthetic sides: {lines:#?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The register, written to `item6a_register.txt` in the tests' output.
#[test]
fn item6a_register() {
    let text = register(&layout());
    std::fs::write(mg_testkit::test_output().join("item6a_register.txt"), &text).unwrap();
    assert!(text.contains(GO) && text.contains("B3"));
}

/// The module built and checked: the tiles in their places, our control
/// tile's model and walkmesh, each view's feet on flat walkable ground,
/// the markers placed.
#[test]
fn item6a_module() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let l = layout();
    let b = build(&l, "module");
    let tiles = b.r.are.root.list("Tile_List").unwrap();
    let set = b.r.game.resman.get_named(TILESET, ResType::SET).unwrap();
    let set = mg_set::Tileset::parse(&set, b.r.game.language.codepage()).unwrap();
    for (model, at) in STOCK {
        let id = tiles[at].int("Tile_ID").unwrap() as usize;
        assert!(set.tiles[id].model.eq_ignore_ascii_case(model), "{model} at {at}");
    }
    for k in 0..16 {
        let model = &set.tiles[tiles[k].int("Tile_ID").unwrap() as usize].model;
        if !STOCK.iter().any(|s| s.1 == k) && k != CONTROL_AT {
            assert!(model.eq_ignore_ascii_case("tcm02_a01_01"), "tile {k}: {model}");
        }
    }
    let over = b.r.dir.join("user/override");
    let control = std::fs::read(over.join(format!("{}.mdl", b.control))).unwrap();
    let m = Model::read(&control).unwrap();
    let night = m.animations.iter().find(|a| a.name == "night").expect("a night animation");
    assert!(
        night
            .nodes
            .iter()
            .any(|n| n.name == "ctl1" && n.controllers.iter().any(|c| c.name == "alpha"))
    );
    assert!(over.join(format!("{}.wok", b.control)).is_file());
    for v in &VIEWS {
        let (x, y) = (v.feet.x, v.feet.y);
        let t = (y / 10.0) as usize * 4 + (x / 10.0) as usize;
        let model = if t == CONTROL_AT {
            "tcm02_a01_01".to_string()
        } else {
            set.tiles[tiles[t].int("Tile_ID").unwrap() as usize].model.clone()
        };
        let z = walk_z(
            &b.r.game,
            &model,
            x - (t % 4) as f32 * 10.0 - 5.0,
            y - (t / 4) as f32 * 10.0 - 5.0,
        );
        assert!(z.is_some_and(|z| (z - v.feet.z).abs() < 0.01), "{}: walkmesh {z:?}", v.paper);
    }
    let placed = b.r.git.root.list("Placeable List").map_or(0, <[_]>::len);
    assert_eq!(placed, l.all_markers().len());
}

/// The gate (a GPU): Moonglow's pictures at the registered cameras, the
/// pairs' pixels and the doctored control, in
/// `target/test-output/client_reading_item6a_moonglow/`. Ignored: the
/// paper stopped at this gate (12 December 2026: W's doctored B0 11.20%
/// and 5.04% unlike itself against the 5% gate, as the owner ruled a
/// failed gate stops it); run by hand to see it fail.
#[test]
#[ignore = "paper A stopped at its Moonglow gate (W's B0)"]
fn item6a_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let _gpu = mg_testkit::gpu::hold();
    let l = layout();
    let b = build(&l, "moonglow");
    let to = b.r.dir.clone();
    let Some(sides) = moonglow(&b, &to) else { return };
    let (ok, lines) = gate(&l, &sides);
    let text = lines.join("\n");
    std::fs::write(to.join("moonglow.txt"), &text).unwrap();
    eprintln!("{text}\n{}", to.display());
    assert!(ok, "{text}");
}

/// The client's start, only with `MG_ITEM6A_GO` ([`GO`]) and
/// `MOONGLOW_TEST_OUTPUT`.
#[test]
#[ignore]
fn item6a_batch() {
    let go = std::env::var("MG_ITEM6A_GO");
    assert_eq!(go.as_deref(), Ok(GO), "refused, no client: MG_ITEM6A_GO");
    let out = std::env::var_os("MOONGLOW_TEST_OUTPUT").map(PathBuf::from);
    assert!(
        out.as_ref().is_some_and(|o| o.is_absolute() && o.is_dir()),
        "refused: MOONGLOW_TEST_OUTPUT"
    );
    let done = mg_testkit::test_output().join("item6a_start.txt");
    assert!(!done.exists(), "refused: an earlier start is in this folder");
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    common::gpu_after_display();
    let l = layout();
    let b = build(&l, "start");
    let dir = b.r.dir.clone();
    // The register and Moonglow's side, hashed, the gate passed, before any
    // picture.
    std::fs::write(dir.join("register.txt"), register(&l)).unwrap();
    let sides = moonglow(&b, &dir).expect("a GPU");
    let (ok, lines) = gate(&l, &sides);
    std::fs::write(dir.join("moonglow.txt"), lines.join("\n")).unwrap();
    assert!(ok, "the gate fails: no start\n{}", lines.join("\n"));
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("moonglow") || n.ends_with(".pbm") || n == "register.txt")
        .collect();
    names.extend(
        std::fs::read_dir(dir.join("user/override"))
            .unwrap()
            .map(|f| format!("user/override/{}", f.unwrap().file_name().to_string_lossy())),
    );
    names.sort();
    let mut sums = String::new();
    for name in &names {
        let _ = writeln!(sums, "{name} {}", hex(&std::fs::read(dir.join(name)).unwrap()));
    }
    std::fs::write(dir.join("register_files.txt"), &sums).unwrap();
    eprintln!("registered:\n{sums}");
    drop(b);
    run_views(&dir, &l, &VIEWS);
    let (v, lines) = judge_start(&l, &dir);
    let mut text = format!("paper A ({}): {v:?}\n", dir.display());
    for line in &lines {
        let _ = writeln!(text, "  {line}");
    }
    std::fs::write(dir.join("verdict.txt"), &text).unwrap();
    std::fs::write(&done, &text).unwrap();
    eprint!("{text}");
}

/// A kept start judged again (`MG_ITEM6A_KEPT`: the start's folder), no
/// client.
#[test]
#[ignore]
fn item6a_judge() {
    let Some(kept) = std::env::var_os("MG_ITEM6A_KEPT").map(PathBuf::from) else {
        panic!("MG_ITEM6A_KEPT names the start's folder");
    };
    let (v, lines) = judge_start(&layout(), &kept);
    eprintln!("{v:?}");
    for line in lines {
        eprintln!("  {line}");
    }
}

// ---------------------------------------------------------------------------
// The camera search (Moonglow only): each telling tile's views ranked by
// the pixels of their least pair, with every stock tile standing; then
// each view's markers laid out ([`lay_markers`]). `MG_ITEM6A_TILE=<place>`
// searches one tile, `=none` lays the markers alone.

#[test]
#[ignore]
fn item6a_cameras() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let _gpu = mg_testkit::gpu::hold();
    let l = layout();
    let b = build(&l, "cameras");
    let gpu = Gpu::headless().expect("a GPU");
    let hs = hypotheses();
    let game = game_for(&b, &hs[0]);
    let git = b.r.git.clone();
    let full_are = b.r.are.clone();
    let target = |t: usize| -> Vec<Vec3> {
        match t {
            0 => vec![Vec3::new(3.3, 3.13, 12.0), Vec3::new(6.5, 6.4, 12.1)],
            _ => vec![Vec3::new(21.0, 14.25, 7.6)],
        }
    };
    let only = std::env::var("MG_ITEM6A_TILE").ok();
    for t in TELLING.into_iter().filter(|t| only.as_ref().is_none_or(|o| *o == t.to_string())) {
        let started = std::time::Instant::now();
        let minus = without(&b, t);
        let mut full: Vec<Drawer> =
            hs[..3].iter().map(|h| Drawer::new(&gpu, &game, &full_are, &git, h, false)).collect();
        let mut less: Vec<Drawer> =
            hs[..3].iter().map(|h| Drawer::new(&gpu, &game, &minus, &git, h, false)).collect();
        let feet_at = |x: f32, y: f32| -> Option<Vec3> {
            let z = ground_at(&game, &b.tiles, x, y)
                .filter(|_| (0.5..39.5).contains(&x) && (0.5..39.5).contains(&y))?;
            ((z - GROUND).abs() <= 0.05).then_some(Vec3::new(x, y, z))
        };
        let mut score = |v: View| -> (usize, [usize; 3], usize, View) {
            // (The eye inside the area, over the ground.)
            let eye = v.camera().eye;
            if !(0.5..39.5).contains(&eye.x)
                || !(0.5..39.5).contains(&eye.y)
                || eye.z < GROUND + 0.5
            {
                return (0, [0; 3], 0, v);
            }
            let pics: Vec<Rgba> = full.iter_mut().map(|d| d.draw(&v, false)).collect();
            let mut owner = vec![false; (SIZE.0 * SIZE.1) as usize];
            for (d, p) in less.iter_mut().zip(&pics) {
                for (o, s) in owner.iter_mut().zip(silhouette(p, &d.draw(&v, false))) {
                    *o |= s;
                }
            }
            let region = owner.iter().filter(|o| **o).count();
            let counts = PAIRS
                .map(|(a, c)| differ(&pics[a], &pics[c]).into_iter().filter(|&i| owner[i]).count());
            (*counts.iter().min().unwrap(), counts, region, v)
        };
        let mut results: Vec<(usize, [usize; 3], usize, View)> = Vec::new();
        for aim in target(t) {
            for fx in (-12..=12).step_by(3) {
                for fy in (-12..=12).step_by(3) {
                    let Some(feet) = feet_at(aim.x + fx as f32, aim.y + fy as f32) else {
                        continue;
                    };
                    let to = aim - feet;
                    let base = to.y.atan2(to.x).to_degrees();
                    for df in [-15.0f32, 0.0, 15.0] {
                        let facing = (((base + df) / 5.0).round() * 5.0).rem_euclid(360.0);
                        for distance in [5.0f32, 6.0, 8.0, 11.0] {
                            for pitch in [30.0f32, 50.0, 60.0, 70.0, 80.0] {
                                results.push(score(View {
                                    paper: 'A',
                                    feet,
                                    facing,
                                    distance,
                                    pitch,
                                }));
                            }
                        }
                    }
                }
            }
        }
        results.sort_by_key(|r| std::cmp::Reverse(r.0));
        let near: Vec<_> = results
            .iter()
            .filter(|r| r.3.pitch == 30.0 && r.3.distance == 8.0)
            .take(3)
            .cloned()
            .collect();
        for (least, counts, region, v) in near {
            eprintln!(
                "TILE {t} at 8 m, 30: least {least} pairs {counts:?} region {region}: feet ({:.1}, {:.1}) facing {}",
                v.feet.x, v.feet.y, v.facing
            );
        }
        // The finer search about the two best feet.
        let mut seeds: Vec<View> = Vec::new();
        for r in &results {
            if seeds.len() < 2 && !seeds.iter().any(|s| s.feet.distance(r.3.feet) < 2.0) {
                seeds.push(r.3);
            }
        }
        // (And the best at the paper's pitch, 30 degrees.)
        if let Some(r) = results.iter().find(|r| r.3.pitch == 30.0 && r.0 > 0) {
            seeds.push(r.3);
        }
        for s in seeds {
            for dx in -3..=3 {
                for dy in -3..=3 {
                    let Some(feet) =
                        feet_at(s.feet.x + dx as f32 * 0.5, s.feet.y + dy as f32 * 0.5)
                    else {
                        continue;
                    };
                    for df in [-10.0f32, -5.0, 0.0, 5.0, 10.0] {
                        let facing = (s.facing + df).rem_euclid(360.0);
                        for distance in [0.75f32, 0.875, 1.0, 1.125, 1.25].map(|f| s.distance * f) {
                            for pitch in
                                [-10.0f32, -5.0, 0.0, 5.0, 10.0].map(|d| (s.pitch + d).min(88.0))
                            {
                                results.push(score(View {
                                    paper: 'A',
                                    feet,
                                    facing,
                                    distance,
                                    pitch,
                                }));
                            }
                        }
                    }
                }
            }
        }
        results.sort_by_key(|r| std::cmp::Reverse(r.0));
        for (least, counts, region, v) in results.iter().take(25) {
            eprintln!(
                "TILE {t} least {least} pairs {counts:?} region {region}: feet ({:.1}, {:.1}, {:.2}) facing {} distance {} pitch {}",
                v.feet.x, v.feet.y, v.feet.z, v.facing, v.distance, v.pitch
            );
        }
        eprintln!("TILE {t}: {} cameras, {:.0} s", results.len(), started.elapsed().as_secs_f32());
    }
    let occluders = tile_tris(&game, &b);
    for v in &VIEWS {
        let laid = lay_markers(&occluders, v);
        let text: Vec<String> = (laid.iter())
            .map(|m| {
                format!(
                    "({:.2}, {:.2}, {:.3}, {:.2}, '{}')",
                    m.at.x,
                    m.at.y,
                    m.at.z - MARKER_Z,
                    m.side,
                    m.color
                )
            })
            .collect();
        eprintln!("MARKERS {}: &[{}],", v.paper, text.join(", "));
    }
}
