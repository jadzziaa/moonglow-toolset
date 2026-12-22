//! Shared fixtures for the two transparency experiments. Keep each set
//! of predictions and its verdicts separate. Both draw the same control
//! cards and must reject the same invalid camera or player position.

use super::batch5::base_game;
use super::batch8d::{as_refs, project};
use super::batch10::{CLIENT_GAP, DRAWN, FAR, MOONGLOW_GAP, drawn_from, mixed_from, reading, slot};
use super::readings::{INVISIBLE, Reading, enter, logged};
use super::*;

/// Camera facing, distance, and pitch one second after entry.
pub(super) const ORDER: (f32, f32, f32) = (90.0, 16.0, 52.0);
/// The client's vertical field of view under a script's camera.
pub(super) const CLIENT_FOV: f32 = 45.0;
/// Where the player stands.
pub(super) const PLAYER: Vec3 = Vec3::new(20.0, 20.0, 0.0);
/// The size of the client's window.
pub(super) const SIZE: (u32, u32) = (1024, 768);
/// The area: `tcn01`'s plain cobbles everywhere ([`check_tiles`]), so many
/// tiles a side. (The tileset's own mixture hid the pairs at y 39 behind
/// buildings and those at x 27 behind a tree.)
const TILE: usize = 44;
const SIDE: i32 = 6;
/// Samples per pixel in the reference pictures.
pub(super) const SAMPLES: u32 = 1;
/// Separation between the test cards, in meters.
const NEARER_FAR: [f32; 2] = [0.3, 0.3];
/// The mixed pixels of a farther card drawn first, at least, in Moonglow's
/// pictures: well over the client's 254.
pub(super) const MARGIN: usize = 350;
/// How far inside the picture each card is, at least.
const INSIDE: f32 = 8.0;
/// How far a reference may be from its place, pixels.
pub(super) const LIMIT: f32 = 2.0;
/// The client's interface (seen in its pictures): the portrait and its
/// buttons, the chat, the compass, the quickbar; pixels, left, top, right,
/// bottom.
const INTERFACE: [[f32; 4]; 4] = [
    [940.0, 0.0, 1024.0, 190.0],
    [0.0, 625.0, 725.0, 768.0],
    [940.0, 630.0, 1024.0, 768.0],
    [0.0, 705.0, 1024.0, 768.0],
];

/// The controls, after the pairs: C1 and C2, two dynamic placeables, the
/// nearer placed first and last (the farther drawn first); C3, opaque (the
/// nearer alone seen where both are); C4 and its twin, one mesh's faces
/// listed the nearer first and the farther first.
pub(super) const CONTROLS: [(&str, Order); 5] = [
    ("C1", Order::Far),
    ("C2", Order::Far),
    ("C3", Order::Near),
    ("C4", Order::Near),
    ("C4's twin", Order::Far),
];
/// The reference cards: opaque, each of its own color, none near a pair.
pub(super) const REFERENCES: [(&str, char, [f32; 2]); 4] = [
    ("yellow", 'Y', [15.0, 19.0]),
    ("cyan", 'C', [25.0, 19.0]),
    ("magenta", 'M', [7.0, 38.5]),
    ("green", 'G', [32.6, 38.5]),
];
/// A reference card's foot (off the ground), and its backing card's: black,
/// 5 cm behind it, [`BACKING`] m beyond it on every side, so that what is
/// about each of the reference's edges is known.
const FOOT: f32 = 0.4;
const BACKING: f32 = 0.3;
/// How near a pixel by a reference's edge must be to the card's color or the
/// backing's, in each channel, of 255; and how far from the edge such a
/// pixel is looked for. (Chosen before the counting run: a pixel of one
/// sample in four is 40 of about 160 from either.)
const EITHER: i32 = 12;
const EDGE: f32 = 2.5;
/// About a reference's place, where its color is looked for.
const WINDOW: f32 = 20.0;

/// The camera the client draws, `focus` over the player's feet.
pub(super) fn camera(focus: f32) -> Camera {
    Camera::game(PLAYER, ORDER.0, ORDER.1, ORDER.2, focus, CLIENT_FOV)
}

/// The player's appearance row (`+TestNewModule`'s elf) and its `HEIGHT`,
/// from the game's tables.
pub(super) fn player_height(game: &GameData) -> (u32, f32) {
    let races = game.table("racialtypes").unwrap();
    assert_eq!(races.get(1, "Label"), Some("Elf"));
    let row: u32 = races.get(1, "Appearance").unwrap().parse().unwrap();
    let table = game.table("appearance").unwrap();
    (row, table.get(row as usize, "HEIGHT").unwrap().parse().unwrap())
}

/// The height the camera turns about: top-down's rule, `HEIGHT` less 0.5.
pub(super) fn focus_of(height: f32) -> f32 {
    height - 0.5
}

pub(super) fn rgb(color: char) -> [u8; 3] {
    match color {
        'R' => [255, 0, 0],
        'B' => [0, 0, 255],
        'G' => [0, 255, 0],
        'Y' => [255, 255, 0],
        'C' => [0, 255, 255],
        'K' => [0, 0, 0],
        _ => [255, 0, 255],
    }
}

/// Which card of a pair was drawn first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Order {
    /// The nearer: no mixed pixel.
    Near,
    /// The farther: at least 254 of them (the client's pictures).
    Far,
}

impl Order {
    pub(super) fn number(self) -> &'static str {
        match self {
            Order::Near => "0",
            Order::Far => "254+",
        }
    }
}

pub(super) fn a_near(k: usize) -> bool {
    k.is_multiple_of(2)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Side {
    Client,
    Moonglow,
}

/// Whether a control's reading holds against an order.
pub(super) fn holds(read: &Result<Order, String>, order: Order) -> bool {
    *read == Ok(order)
}

/// How a card's bitmap names its texture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Named {
    /// The texture itself, no MTR.
    Plain,
    /// S: an MTR of the texture's own name, whose `texture0` is that name.
    Itself,
    /// N: an MTR of the texture's own name with no `texture0`.
    NoTexture,
    /// H: as S, without `transparency` (the mesh has the hint).
    Hint,
    /// The first run's: an MTR of another name, an image of that name of
    /// mean 0.3 beside it.
    Other,
    /// The MTR points at another texture and has no image of its own.
    Redirect,
    /// The installed water texture, drawn with the fixture's shader.
    Water,
}

/// A card's mesh.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Card {
    pub(super) color: char,
    /// The texture's texels' alpha and its mean (a BioWare DDS's header).
    pub(super) texel: u8,
    pub(super) mean: f32,
    /// The mesh's `alpha` and `transparencyhint`.
    pub(super) alpha: f32,
    pub(super) hint: u32,
    pub(super) named: Named,
}

pub(super) fn card(color: char, texel: u8, mean: f32, alpha: f32, hint: u32) -> Card {
    Card { color, texel, mean, alpha, hint, named: Named::Plain }
}

pub(super) fn alpha_card(color: char, mean: f32) -> Card {
    card(color, 255, mean, 0.5, 0)
}

pub(super) fn dds(color: impl Fn(u32) -> char, texel: u8, mean: f32) -> Vec<u8> {
    let data = (0..8u32)
        .flat_map(|_| 0..16u32)
        .flat_map(|x| {
            let [r, g, b] = rgb(color(x));
            [r, g, b, texel]
        })
        .collect();
    let picture = Rgba { width: 16, height: 8, data };
    let mut t = mg_image::encode::compress(&picture, mg_image::Format::Bc3, true, false);
    t.alpha_mean = Some(mean);
    mg_image::dds::write_bioware(&t).unwrap()
}

/// A model's mesh: its node's name, its place, its bitmap, its card.
pub(super) type Node = (String, [f32; 3], String, Card);

/// A placeable's model, where it stands and whether static.
pub(super) struct CardModel {
    pub(super) name: String,
    pub(super) text: String,
    pub(super) at: [f32; 2],
    pub(super) statics: bool,
}

pub(super) fn node_text(model: &str, (name, at, bitmap, c): &Node) -> String {
    quads(model, name, *at, bitmap, c, &[([0.0, 0.0], 0.0, 1.0)])
}

/// A mesh of standing cards 1 m square facing −Y: each its place and its
/// texture's columns, its faces in the cards' order.
fn quads(
    model: &str,
    name: &str,
    at: [f32; 3],
    bitmap: &str,
    c: &Card,
    cards: &[([f32; 2], f32, f32)],
) -> String {
    let (mut verts, mut tverts, mut faces) = (String::new(), String::new(), String::new());
    for (i, ([x, y], u0, u1)) in cards.iter().enumerate() {
        for (dx, z, u) in [(-0.5, 0, u0), (0.5, 0, u1), (0.5, 1, u1), (-0.5, 1, u0)] {
            verts += &format!("    {} {y} {z}\n", x + dx);
            tverts += &format!("    {u} {z} 0\n");
        }
        let o = 4 * i;
        for (a, b, d) in [(o, o + 1, o + 2), (o, o + 2, o + 3)] {
            faces += &format!("    {a} {b} {d} 1 {a} {b} {d} 0\n");
        }
    }
    let hint = match c.hint {
        0 => String::new(),
        n => format!("  transparencyhint {n}\n"),
    };
    let alpha = if c.alpha < 1.0 { format!("  alpha {}\n", c.alpha) } else { String::new() };
    format!(
        "node trimesh {name}\n  parent {model}\n  position {} {} {}\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {bitmap}\n\
         {hint}{alpha}  render 1\n  shadow 0\n  verts {}\n{verts}  tverts {}\n{tverts}  \
         faces {}\n{faces}endnode\n",
        at[0],
        at[1],
        at[2],
        4 * cards.len(),
        4 * cards.len(),
        2 * cards.len(),
    )
}

/// A card's text with its top at `height`.
fn tall(text: &str, height: f32) -> String {
    let (head, rest) = text.split_once("  verts 4\n").unwrap();
    let (verts, tail) = rest.split_once("  tverts").unwrap();
    let verts: String = verts
        .lines()
        .map(|l| match l.strip_suffix(" 1") {
            Some(v) => format!("{v} {height}\n"),
            None => format!("{l}\n"),
        })
        .collect();
    format!("{head}  verts 4\n{verts}  tverts{tail}")
}

pub(super) fn model_text(name: &str, meshes: &str) -> String {
    format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
         {meshes}endmodelgeom {name}\ndonemodel {name}\n"
    )
}

/// The files and models in one test scene.
#[derive(Default)]
pub(super) struct CardScene {
    pub(super) files: Vec<(String, Vec<u8>)>,
    pub(super) models: Vec<CardModel>,
}

impl CardScene {
    /// A card's texture (and MTR) among the files, and the bitmap it names.
    pub(super) fn texture(&mut self, name: &str, c: &Card) -> String {
        if c.named != Named::Water {
            self.files.push((format!("{name}.dds"), dds(|_| c.color, c.texel, c.mean)));
        }
        let mut mtr = |m: &str, text: String| {
            self.files.push((format!("{m}.mtr"), text.into_bytes()));
        };
        match c.named {
            Named::Plain => {}
            Named::Itself => mtr(name, format!("texture0 {name}\ntransparency 1\n")),
            Named::NoTexture => mtr(name, "transparency 1\n".into()),
            Named::Hint => mtr(name, format!("texture0 {name}\n")),
            Named::Water => return "ttr01_water01".into(),
            Named::Other | Named::Redirect => {
                let m = format!("{name}m");
                mtr(&m, format!("texture0 {name}\ntransparency 1\n"));
                if c.named == Named::Other {
                    self.files.push((format!("{m}.dds"), dds(|_| c.color, c.texel, 0.3)));
                }
                return m;
            }
        }
        name.into()
    }

    pub(super) fn model(&mut self, name: String, nodes: &[Node], at: [f32; 2], statics: bool) {
        let text = nodes.iter().map(|n| node_text(&name, n)).collect::<String>();
        self.models.push(CardModel { text: model_text(&name, &text), name, at, statics });
    }
}

// ---------------------------------------------------------------------------
// Where things are in the picture.

/// A standing card's four corners on the screen, from the south-west foot.
pub(super) fn corners(camera: &Camera, at: [f32; 2]) -> [(f32, f32); 4] {
    [(-0.5, 0.0), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)]
        .map(|(dx, z)| project(camera, Vec3::new(at[0] + dx, at[1], z), SIZE.0, SIZE.1))
}

/// A reference card's four corners, and its backing's.
pub(super) fn reference(camera: &Camera, at: [f32; 2]) -> [[(f32, f32); 4]; 2] {
    let quad = |half: f32, foot: f32, top: f32, y: f32| {
        [(-half, foot), (half, foot), (half, top), (-half, top)]
            .map(|(dx, z)| project(camera, Vec3::new(at[0] + dx, at[1] + y, z), SIZE.0, SIZE.1))
    };
    [
        quad(0.5, FOOT, FOOT + 1.0, 0.0),
        quad(0.5 + BACKING, FOOT - BACKING, FOOT + 1.0 + BACKING, 0.05),
    ]
}

/// How far `p` is from a quad's nearest edge.
fn from_edge(q: &[(f32, f32); 4], p: (f32, f32)) -> f32 {
    (0..4)
        .map(|n| {
            let (a, b) = (q[n], q[(n + 1) % 4]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
            let t = t.clamp(0.0, 1.0);
            (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
        })
        .fold(f32::MAX, f32::min)
}

/// The pixels along a reference's edges that are neither its color nor its
/// backing's ([`EITHER`]), and how many there are of each of the two.
pub(super) fn edge_pixels(img: &Rgba, camera: &Camera, at: [f32; 2]) -> (usize, usize, usize) {
    let [q, _] = reference(camera, at);
    let b = bounds(&q);
    let at = |x: f32, y: f32| img.pixel(x as u32, y as u32);
    let (middle, _) = centroid(&q);
    let card = at(middle.0, middle.1);
    // (Beside the west edge, inside the backing, 9 px beyond it at least.)
    let west = ((q[0].0 + q[3].0) / 2.0, (q[0].1 + q[3].1) / 2.0);
    let back = at(west.0 - 6.0, west.1);
    let like = |p: [u8; 4], c: [u8; 4]| {
        (0..3).all(|k| (i32::from(p[k]) - i32::from(c[k])).abs() <= EITHER)
    };
    let (mut mixed, mut own, mut other) = (0, 0, 0);
    for y in (b[1] - EDGE).floor() as u32..=(b[3] + EDGE) as u32 {
        for x in (b[0] - EDGE).floor() as u32..=(b[2] + EDGE) as u32 {
            if from_edge(&q, (x as f32 + 0.5, y as f32 + 0.5)) > EDGE {
                continue;
            }
            let p = img.pixel(x, y);
            match (like(p, card), like(p, back)) {
                (true, _) => own += 1,
                (_, true) => other += 1,
                _ => mixed += 1,
            }
        }
    }
    (mixed, own, other)
}

pub(super) fn bounds(points: &[(f32, f32)]) -> [f32; 4] {
    points.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
    })
}

/// The middle and the area of a card on the screen.
pub(super) fn centroid(q: &[(f32, f32); 4]) -> ((f32, f32), f32) {
    let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
    for n in 0..4 {
        let (p, r) = (q[n], q[(n + 1) % 4]);
        let cross = p.0 * r.1 - r.0 * p.1;
        a += cross;
        x += (p.0 + r.0) * cross;
        y += (p.1 + r.1) * cross;
    }
    ((x / (3.0 * a), y / (3.0 * a)), (a / 2.0).abs())
}

fn apart(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1]
}

/// Where a reference's color is looked for.
pub(super) fn window(camera: &Camera, at: [f32; 2]) -> [f32; 4] {
    let b = bounds(&reference(camera, at)[0]);
    [b[0] - WINDOW, b[1] - WINDOW, b[2] + WINDOW, b[3] + WINDOW]
}

/// Where a reference card is in the picture: its color's pixels' middle and
/// number in its window.
pub(super) fn reference_seen(
    img: &Rgba,
    camera: &Camera,
    color: char,
    at: [f32; 2],
) -> ((f32, f32), usize) {
    let on = rgb(color).map(|c| c > 0);
    let w = window(camera, at);
    let (x0, y0) = (w[0].max(0.0) as u32, w[1].max(0.0) as u32);
    let (x1, y1) = (w[2].clamp(0.0, 1023.0) as u32, w[3].clamp(0.0, 767.0) as u32);
    let (mut n, mut x, mut y) = (0usize, 0f32, 0f32);
    for py in y0..=y1 {
        for px in x0..=x1 {
            let p = img.pixel(px, py);
            let low = (0..3).filter(|&k| on[k]).map(|k| i32::from(p[k])).min().unwrap();
            let high = (0..3).filter(|&k| !on[k]).map(|k| i32::from(p[k])).max().unwrap();
            if low - high > 60 {
                n += 1;
                x += px as f32 + 0.5;
                y += py as f32 + 0.5;
            }
        }
    }
    let d = n.max(1) as f32;
    ((x / d, y / d), n)
}

pub(super) const PATHS: [&str; 2] = ["own shaders", "the game's"];

/// `img` with `f` run on the pixels of `rect`.
pub(super) fn doctored(img: &Rgba, r: [f32; 4], mut f: impl FnMut(u32, u32, &mut [u8])) -> Rgba {
    let mut out = img.clone();
    for y in r[1].max(0.0) as u32..=(r[3] as u32).min(SIZE.1 - 1) {
        for x in r[0].max(0.0) as u32..=(r[2] as u32).min(SIZE.0 - 1) {
            let k = ((y * SIZE.0 + x) * 4) as usize;
            f(x, y, &mut out.data[k..k + 4]);
        }
    }
    out
}

/// The five controls follow the last test pair in a separate column.
#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub(super) pairs: usize,
}

impl Grid {
    /// A pair's place: the nearer card's (the farther's is [`FAR`] from it); the
    /// controls in a column of their own, west of the slots'.
    pub(super) fn place(self, i: usize) -> [f32; 2] {
        if i < self.pairs { slot(i) } else { [11.0, 23.0 + 4.0 * (i - self.pairs) as f32] }
    }

    /// Where a pair's farther card stands from its nearer: 0.3 m, for an overlap
    /// of at least [`MARGIN`] pixels in the farthest row; C3's half a card to the
    /// side, as `batch10`'s.
    pub(super) fn apart_by(self, i: usize) -> [f32; 2] {
        if i == self.pairs + 2 { FAR } else { NEARER_FAR }
    }

    /// Where a pair's farther card stands.
    pub(super) fn far_place(self, i: usize) -> [f32; 2] {
        let (at, by) = (self.place(i), self.apart_by(i));
        [at[0] + by[0], at[1] + by[1]]
    }

    pub(super) fn add_controls(self, s: &mut CardScene, exchange: bool) {
        for i in self.pairs..self.pairs + 2 {
            let near = s.texture(&format!("mgf{i}n"), &alpha_card('R', 1.0));
            let far = s.texture(&format!("mgf{i}f"), &alpha_card('B', 1.0));
            let at = self.place(i);
            let mut two = vec![
                (format!("mgf{i}n"), near, 'R', at),
                (format!("mgf{i}f"), far, 'B', self.far_place(i)),
            ];
            if i > self.pairs {
                two.reverse();
            }
            for (name, bitmap, color, at) in two {
                let node = ("card".to_string(), [0.0; 3], bitmap, alpha_card(color, 1.0));
                s.model(name, &[node], at, false);
            }
        }
        let i = self.pairs + 2;
        for (suffix, color, off) in [("n", 'R', [0.0, 0.0]), ("f", 'B', FAR)] {
            let c = card(color, 255, 1.0, 1.0, 0);
            let bitmap = s.texture(&format!("mgf{i}{suffix}"), &c);
            let at = [self.place(i)[0] + off[0], self.place(i)[1] + off[1]];
            let node = ("card".to_string(), [0.0; 3], bitmap, c);
            s.model(format!("mgf{i}{suffix}"), &[node], at, false);
        }
        for i in [self.pairs + 3, self.pairs + 4] {
            let name = format!("mgf{i}");
            s.files.push((format!("{name}.dds"), dds(|x| if x < 8 { 'R' } else { 'B' }, 255, 1.0)));
            let (near, far) = (([0.0, 0.0], 0.05, 0.45), (self.apart_by(i), 0.55, 0.95));
            let near_first = (i == self.pairs + 3) != exchange;
            let cards = if near_first { [near, far] } else { [far, near] };
            let mesh = quads(&name, "both", [0.0; 3], &name, &alpha_card('R', 1.0), &cards);
            s.models.push(CardModel {
                text: model_text(&name, &mesh),
                name,
                at: self.place(i),
                statics: false,
            });
        }
        for (name, color, at) in REFERENCES {
            let c = card(color, 255, 1.0, 1.0, 0);
            let model = format!("mgfr_{name}");
            let bitmap = s.texture(&model, &c);
            let k = card('K', 255, 1.0, 1.0, 0);
            let back = s.texture(&format!("{model}k"), &k);
            let wide = 1.0 + 2.0 * BACKING;
            let quad = |name: &str, y: f32, foot: f32, side: f32, bitmap: &str, c: &Card| {
                quads(&model, name, [0.0, y, foot], bitmap, c, &[([0.0, 0.0], 0.0, 1.0)])
                    .replace("    -0.5 0 ", &format!("    {} 0 ", -side / 2.0))
                    .replace("    0.5 0 ", &format!("    {} 0 ", side / 2.0))
            };
            let mesh = quad("card", 0.0, FOOT, 1.0, &bitmap, &c);
            let backing = tall(&quad("backing", 0.05, FOOT - BACKING, wide, &back, &k), wide);
            s.models.push(CardModel {
                text: model_text(&model, &(mesh + &backing)),
                name: model,
                at,
                statics: true,
            });
        }
    }

    /// A pair's box on the screen (both its cards).
    pub(super) fn pair_box(self, camera: &Camera, i: usize) -> [f32; 4] {
        let at = self.place(i);
        let far = self.far_place(i);
        bounds([corners(camera, at), corners(camera, far)].as_flattened())
    }

    /// What is wrong with the layout under `camera`: a card under [`INSIDE`]
    /// pixels from an edge or under the interface, or a reference's window (of
    /// [`WINDOW`] and a card about its place) that meets a pair's box.
    pub(super) fn layout_faults(self, camera: &Camera) -> Vec<String> {
        let mut out = Vec::new();
        let mut boxes: Vec<(String, [f32; 4])> = (0..self.pairs + CONTROLS.len())
            .map(|i| (format!("pair {i}"), self.pair_box(camera, i)))
            .collect();
        for (name, _, at) in REFERENCES {
            boxes.push((name.into(), bounds(&reference(camera, at)[1])));
        }
        for (name, b) in &boxes {
            let edge = b[0].min(b[1]).min(SIZE.0 as f32 - b[2]).min(SIZE.1 as f32 - b[3]);
            if edge < INSIDE {
                out.push(format!("{name}: {edge:.1} px inside"));
            }
            if INTERFACE.iter().any(|i| !apart(i, b)) {
                out.push(format!("{name}: under the interface"));
            }
        }
        for (name, _, at) in REFERENCES {
            let w = window(camera, at);
            if INTERFACE.iter().any(|i| !apart(i, &w)) {
                out.push(format!("{name}: the interface in its window"));
            }
            for (other, b) in &boxes {
                if other != name && !apart(&w, &[b[0] - 6.0, b[1] - 6.0, b[2] + 6.0, b[3] + 6.0]) {
                    out.push(format!("{name}: {other} in its window"));
                }
            }
        }
        out
    }

    /// The pairs whose boxes' bytes differ between two pictures.
    pub(super) fn changed(self, camera: &Camera, a: &Rgba, b: &Rgba) -> Vec<usize> {
        (0..self.pairs + CONTROLS.len())
            .filter(|&i| {
                let r = self.pair_box(camera, i);
                (r[1] as u32 - 6..=r[3] as u32 + 6)
                    .flat_map(|y| (r[0] as u32 - 6..=r[2] as u32 + 6).map(move |x| (x, y)))
                    .any(|(x, y)| a.pixel(x, y) != b.pixel(x, y))
            })
            .collect()
    }

    pub(super) fn save_sheet(self, r: &Reading, camera: &Camera, row: u32, height: f32) {
        let mut sheet = format!(
            "order\tSetCameraFacing({}, {}, {}) snapped, 1.0 s after entry\nfov\t{CLIENT_FOV}\n\
         appearance\t{row}\nheight\t{height}\nfocus\t{}\neye\t{:?}\n",
            ORDER.0,
            ORDER.1,
            ORDER.2,
            focus_of(height),
            camera.eye
        );
        for (name, _, at) in REFERENCES {
            let ((x, y), area) = centroid(&reference(camera, at)[0]);
            sheet += &format!("reference\t{name}\tat {at:?}\t{x:.2} {y:.2}\t{area:.0} px\n");
        }
        for i in 0..self.pairs + CONTROLS.len() {
            sheet +=
                &format!("pair\t{i}\tat {:?}\t{:.1?}\n", self.place(i), self.pair_box(camera, i));
        }
        std::fs::write(r.dir.join("sheet.txt"), &sheet).unwrap();
        eprintln!("{sheet}");
    }
}

/// The settings the client is run with, this test's own: the tests'
/// ([`SETTINGS`], which don't say the antialiasing) and none of it, as
/// Moonglow's pictures are drawn ([`SAMPLES`]).
fn settings() -> String {
    format!("{SETTINGS}\t\t[graphics.video.anti-aliasing]\n\t\t\tmode = 0\n")
}

/// Flat ground under the cards, clear of walls and trees.
pub(super) fn cobbles(name: &str, files: &[(String, Vec<u8>)]) -> Reading {
    let light = Lighting { ambient: 0xA0A0A0, diffuse: 0x606060, main_light: 0, only_tile: None };
    let mut r = Reading::new(name, "tcn01", light, &as_refs(files));
    let tiles = r.are.root.list("Tile_List").unwrap();
    let mut plain = tiles[0].clone();
    for (label, v) in [("Tile_ID", TILE as i32), ("Tile_Orientation", 0), ("Tile_Height", 0)] {
        plain.set(label, Value::Int(v));
    }
    for label in ["Tile_AnimLoop1", "Tile_AnimLoop2", "Tile_AnimLoop3"] {
        plain.set(label, Value::Byte(0));
    }
    r.are.root.set("Tile_List", Value::List(vec![plain; (SIDE * SIDE) as usize]));
    r.are.root.set("Width", Value::Int(SIDE));
    r.are.root.set("Height", Value::Int(SIDE));
    r
}

pub(super) fn save_cards(r: &mut Reading, script: &str) {
    let body = format!(
        "{INVISIBLE}\n    {script}Log(\"MG_PLAYER \" + IntToString(GetAppearanceType(pc)));"
    );
    let enter = enter(&logged(&body), ORDER);
    assert!(enter.contains("DelayCommand(1.0, AssignCommand(pc, SetCameraFacing(90.0, 16.0, 52.0"));
    r.save(&enter, &settings());
    std::fs::write(r.dir.join("mg_enter.nss"), enter).unwrap();
}

/// What is wrong with a settings text: the antialiasing's table, once, and
/// its mode 0 the line after.
fn settings_faults(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let at: Vec<usize> =
        (0..lines.len()).filter(|&i| lines[i] == "[graphics.video.anti-aliasing]").collect();
    match at[..] {
        [i] if lines.get(i + 1) == Some(&"mode = 0") => None,
        [i] => Some(format!("{:?}", lines.get(i + 1))),
        _ => Some(format!("{} tables", at.len())),
    }
}

#[test]
fn see_through_fresh_settings() {
    assert_eq!(settings_faults(&settings()), None);
    assert!(settings().starts_with(SETTINGS) && SAMPLES == 1);
    assert_eq!(settings_faults(SETTINGS).unwrap(), "0 tables");
    assert!(settings_faults(&settings().replace("mode = 0\n", "mode = 4\n")).is_some());
    let shared = settings();
    assert!(settings_faults(&shared.replace("\t\t[graphics.video.anti-aliasing]\n", "")).is_some());
}

/// Check the cobblestones against this scene once, then use the other
/// tiles as negative controls. Only flat, opaque ground can sit under the cards.
pub(super) fn check_tiles(s: &CardScene) {
    let game = base_game();
    let rm = &game.resman;
    let set = rm.get_named("tcn01", ResType::SET).unwrap();
    let set = mg_set::Tileset::parse(&set, game.language.codepage()).unwrap();
    let tile_faults = |id: usize| {
        let Some(tile) = set.tiles.get(id) else { return Vec::new() };
        let Ok(data) = rm.get_named(&tile.model, ResType::MDL) else { return Vec::new() };
        let model = Model::read(&data).unwrap();
        let mut out: Vec<String> =
            model.animations.iter().map(|a| format!("animation {}", a.name)).collect();
        let mut drawn = 0;
        for n in &model.nodes {
            let mesh = match &n.kind {
                mg_mdl::NodeKind::Mesh(m) => m,
                mg_mdl::NodeKind::Dummy | mg_mdl::NodeKind::Light(_) => continue,
                _ => {
                    out.push(format!("{} is no plain mesh", n.name));
                    continue;
                }
            };
            // (The walkmesh is not drawn.)
            if !mesh.render || matches!(mesh.extra, mg_mdl::MeshExtra::Aabb(_)) {
                continue;
            }
            drawn += 1;
            let mut at = Some(n);
            let mut up = 0.0;
            while let Some(x) = at {
                up += x.position[2];
                if (x.orientation[3].abs() - 1.0).abs() > 1e-3 {
                    out.push(format!("{} is turned", x.name));
                }
                at = x.parent.map(|p| &model.nodes[p]);
            }
            let texture = mesh.textures[0].clone().unwrap_or_default().to_ascii_lowercase();
            let flat = mesh.vertices.iter().all(|v| (v[2] + up).abs() < 0.02);
            let alpha = n.value("alpha").map_or(1.0, |v| v[0]);
            for (bad, why) in [
                (!flat, "not flat at 0"),
                (alpha < 1.0 || mesh.transparency_hint > 0, "see-through"),
                (mesh.material.is_some() || mesh.renderhint.is_some(), "of a material"),
                (s.files.iter().any(|(f, _)| f.starts_with(&format!("{texture}."))), "of a card's"),
                (rm.get_named(&texture, ResType::MTR).is_ok(), "of an MTR"),
                // (A BioWare DDS of three channels: no alpha.)
                (
                    !rm.get_named(&texture, ResType::DDS)
                        .is_ok_and(|d| d.get(8..12) == Some(&[3, 0, 0, 0])),
                    "of a texture that may be see-through",
                ),
                (
                    rm.get_named(&texture, ResType::TXI).is_ok_and(|t| {
                        let t = String::from_utf8_lossy(&t).to_ascii_lowercase();
                        t.contains("proceduretype") || t.contains("blending")
                    }),
                    "of a texture that moves or blends",
                ),
            ] {
                if bad {
                    out.push(format!("{} ({texture}): {why}", n.name));
                }
            }
        }
        if drawn == 0 {
            out.push("nothing drawn".into());
        }
        out
    };
    assert_eq!(tile_faults(TILE), Vec::<String>::new());
    let house = tile_faults(54);
    assert!(house.iter().any(|f| f.contains("not flat")), "{house:?}");
    let all: Vec<String> = (0..120).flat_map(tile_faults).collect();
    for why in ["not flat", "see-through", "no plain mesh", "may be see-through"] {
        let n = all.iter().filter(|f| f.contains(why)).count();
        eprintln!("{why}: {n} faults of tcn01's tiles 0 to 119");
        assert!(n > 0 || why == "no plain mesh", "{why}");
    }
}

/// What the client's log must say: ready, the player's appearance, and
/// where the player stands.
pub(super) fn log_says(log: &str, appearance: u32) -> Result<(), String> {
    let after = |key: &str| log.lines().find_map(|l| l.split_once(key)).map(|(_, r)| r.trim());
    if after("MG_READY").is_none() {
        return Err("the log: not ready".into());
    }
    if after("MG_PLAYER ").and_then(|p| p.parse().ok()) != Some(appearance) {
        return Err(format!("the log: the player's appearance {:?}", after("MG_PLAYER ")));
    }
    let coords = after("MG_PC ").unwrap_or("");
    let mut fields = coords.split_whitespace().map(str::parse);
    match (fields.next(), fields.next(), fields.next(), fields.next()) {
        (Some(Ok(x)), Some(Ok(y)), Some(Ok(z)), None)
            if Vec3::new(x, y, z).distance(PLAYER) <= 0.01 =>
        {
            Ok(())
        }
        _ => Err(format!("the log: the player at {coords:?}")),
    }
}

#[test]
fn player_log_matches_the_scene() {
    let log = "[x] MG_PLAYER 1\n[x] MG_PC 20.000 20.000 0.000\n[x] MG_READY\n";
    assert_eq!(log_says(log, 1), Ok(()));
    for (from, to, why) in [
        ("MG_READY", "", "ready"),
        ("MG_PLAYER 1", "MG_PLAYER 6", "appearance"),
        ("MG_PLAYER 1", "", "appearance"),
        ("20.000 0.000", "20.050 0.000", "the player at"),
        ("20.000 20.000", "NaN 20.000", "the player at"),
        ("20.000 20.000", "20.000 20.000 wrong", "the player at"),
        ("MG_PC 20.000 20.000 0.000", "", "the player at"),
    ] {
        let e = log_says(&log.replace(from, to), 1).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
}

/// The meshes of one model that share a texture (an MTR's `texture0`) and
/// differ in mesh alpha: none, or the client's buckets would put them
/// otherwise than the rules say.
fn shared_with_other_alpha(text: &str, files: &[(String, Vec<u8>)]) -> Vec<String> {
    let mut seen = std::collections::BTreeMap::new();
    let mut out = Vec::new();
    for mesh in text.split("node trimesh ").skip(1) {
        let mesh = mesh.split("endnode").next().unwrap();
        let name = mesh.split_whitespace().next().unwrap();
        let field = |key: &str| {
            mesh.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix(' ')).map(str::trim)
        };
        let alpha = field("alpha").unwrap_or("1");
        let bitmap = field("bitmap").unwrap();
        let texture = files
            .iter()
            .find(|(f, _)| f.strip_suffix(".mtr") == Some(bitmap))
            .and_then(|(_, d)| {
                std::str::from_utf8(d).unwrap().lines().find_map(|l| l.strip_prefix("texture0 "))
            })
            .unwrap_or(bitmap);
        match seen.get(&texture) {
            Some((other, a)) if *a != alpha => {
                out.push(format!("{other} and {name} share {texture}, alpha {a} and {alpha}"));
            }
            _ => {
                seen.insert(texture, (name, alpha));
            }
        }
    }
    out
}

/// What of a pair's model moves: an animation, a node that is no plain
/// mesh, a controller's keys, or a texture that is animated or scrolls (a
/// TXI, an MTR's parameter).
fn moving(text: &str, files: &[(String, Vec<u8>)], water: bool) -> Vec<String> {
    let mut out = Vec::new();
    for l in text.lines().map(str::trim) {
        let word = l.split_whitespace().next().unwrap_or("");
        let node = l.strip_prefix("node ").and_then(|r| r.split_whitespace().next());
        if ["newanim", "doneanim", "animtree"].contains(&word)
            || word.ends_with("key")
            || ["animateuv", "uvdirectionx", "uvdirectiony", "uvjitter", "rotatetexture"]
                .contains(&word)
            || node.is_some_and(|n| !["dummy", "trimesh"].contains(&n))
        {
            out.push(l.to_owned());
        }
        if let Some(bitmap) = l.strip_prefix("bitmap ") {
            let of =
                |ext: &str| files.iter().find(|(f, _)| f.rsplit_once('.') == Some((bitmap, ext)));
            if of("txi").is_some() {
                out.push(format!("{bitmap}.txi"));
            }
            if let Some((_, mtr)) = of("mtr") {
                let mtr = String::from_utf8_lossy(mtr);
                for l in mtr.lines() {
                    if !(l.starts_with("texture0 ") || l == "transparency 1") {
                        out.push(format!("{bitmap}.mtr: {l}"));
                    }
                }
                let inner = mtr.lines().find_map(|l| l.strip_prefix("texture0 ")).unwrap_or("");
                if files.iter().any(|(f, _)| f.strip_suffix(".txi") == Some(inner)) {
                    out.push(format!("{inner}.txi"));
                }
            }
            if of("dds").is_none() && of("mtr").is_none() && !(water && bitmap == "ttr01_water01") {
                out.push(format!("{bitmap} is no texture of ours"));
            }
        }
    }
    out
}

/// Only the fresh scene includes stock water, drawn with a shader that
/// ignores time. Only the material scene tests implicit texture names.
pub(super) fn check_scene(s: &CardScene, water: bool) {
    for m in &s.models {
        let name = &m.name;
        assert_eq!(shared_with_other_alpha(&m.text, &s.files), Vec::<String>::new(), "{name}");
        assert_eq!(moving(&m.text, &s.files, water), Vec::<String>::new(), "{name}");
    }
    let mut names = std::collections::BTreeSet::new();
    for (f, data) in &s.files {
        assert!(f.len() <= 20 && names.insert(f), "long or repeated name {f}");
        if water && f.ends_with(".mtr") {
            assert!(
                std::str::from_utf8(data).unwrap().lines().any(|l| l.starts_with("texture0 ")),
                "{f}"
            );
        }
    }
}

#[test]
fn reject_moving_cards_and_conflicting_alphas() {
    // Two meshes of one texture, their alphas apart: by a bitmap, by an MTR.
    let made = |bitmaps: [&str; 2], alphas: [f32; 2]| {
        let nodes: String = (0..2)
            .map(|n| {
                let c = Card { alpha: alphas[n], ..card('R', 128, 0.5, 1.0, 1) };
                node_text("m", &(format!("n{n}"), [0.0; 3], bitmaps[n].into(), c))
            })
            .collect();
        model_text("m", &nodes)
    };
    let files = vec![
        ("t.dds".to_string(), dds(|_| 'R', 128, 0.5)),
        ("u.dds".to_string(), dds(|_| 'R', 128, 0.5)),
        ("tm.mtr".to_string(), b"texture0 t\ntransparency 1\n".to_vec()),
    ];
    assert!(shared_with_other_alpha(&made(["t", "t"], [0.5, 0.5]), &files).is_empty());
    assert!(shared_with_other_alpha(&made(["t", "u"], [0.5, 1.0]), &files).is_empty());
    assert_eq!(shared_with_other_alpha(&made(["t", "t"], [0.5, 1.0]), &files).len(), 1);
    assert_eq!(shared_with_other_alpha(&made(["tm", "t"], [1.0, 0.5]), &files).len(), 1);
    // What moves: an animation, a key, an emitter, a TXI, an MTR's parameter.
    let still = made(["t", "u"], [1.0, 1.0]);
    assert!(moving(&still, &files, false).is_empty());
    let anim = "newanim default m\n  length 1\ndoneanim default m\ndonemodel m";
    let broken = [
        (still.replace("donemodel m", anim), files.clone()),
        (
            still.replace("  render 1\n", "  render 1\n  alphakey 2\n    0 1\n    1 0\n"),
            files.clone(),
        ),
        (still.replace("  render 1\n", "  render 1\n  animateuv 1\n"), files.clone()),
        (still.replace("node trimesh n0", "node danglymesh n0"), files.clone()),
        (still.clone(), [files.clone(), vec![("t.txi".into(), Vec::new())]].concat()),
        (
            made(["tm", "u"], [1.0, 1.0]),
            [files.clone(), vec![("t.txi".into(), Vec::new())]].concat(),
        ),
        (still.replace("bitmap t\n", "bitmap ttr01_tree01\n"), files.clone()),
        (
            made(["tm", "u"], [1.0, 1.0]),
            vec![
                files[0].clone(),
                files[1].clone(),
                ("tm.mtr".into(), b"texture0 t\nparameter float fScroll 1\n".to_vec()),
            ],
        ),
    ];
    let water = still.replace("bitmap t\n", "bitmap ttr01_water01\n");
    assert!(!moving(&water, &files, false).is_empty());
    assert!(moving(&water, &files, true).is_empty());
    for (n, (text, files)) in broken.iter().enumerate() {
        assert!(!moving(text, files, false).is_empty(), "case {n}");
    }
}

/// A picture's words: why it is void, its readings, its tests.
type Words<'a> = (Option<&'a str>, Vec<Option<Order>>, &'a [(u32, String)], &'a [String]);

/// What a picture says: why it is void, its lines, and each pair's reading
/// (the controls after the pairs; `Err` why it can't be told).
#[derive(Default)]
pub(super) struct Judged {
    pub(super) void: Option<String>,
    lines: Vec<String>,
    pub(super) pairs: Vec<Result<Order, String>>,
    /// The material scene also groups tests by surface kind.
    pub(super) tests: Vec<(u32, String)>,
    pub(super) kinds: Vec<String>,
}

impl Judged {
    /// All that is said but the counts, for comparing two pictures.
    pub(super) fn words(&self) -> Words<'_> {
        let reads = self.pairs.iter().map(|p| p.as_ref().ok().copied()).collect();
        (self.void.as_deref(), reads, &self.tests, &self.kinds)
    }

    pub(super) fn verdict(&self) -> String {
        match &self.void {
            Some(v) => format!("VERDICT VOID: {v}"),
            None => format!(
                "VERDICT {}",
                self.tests
                    .iter()
                    .map(|(t, s)| format!("{t} {s}"))
                    .chain(self.kinds.iter().cloned())
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        }
    }

    pub(super) fn said(&self) -> String {
        format!("{}\n{}", self.lines.join("\n"), self.verdict())
    }
}

pub(super) type PairReading = (Result<Order, String>, usize, (usize, usize));

impl Grid {
    /// Check both grid sizes with the two camera positions. Reject a
    /// wrong-sized or blank picture before reading any pair.
    pub(super) fn check_view(self, judge: fn(Side, &Rgba, &Camera) -> Judged) {
        let c = camera(1.25);
        assert_eq!(self.layout_faults(&c), Vec::<String>::new());
        let near = Camera::game(PLAYER, 90.0, 11.0, 44.0, 1.25, FITTED_48_FOV);
        assert!(self.layout_faults(&near).iter().any(|f| f.contains("px inside")));
        for ((width, height), reason) in [((640, 480), "the picture's size"), (SIZE, "the camera")]
        {
            let img = Rgba { width, height, data: vec![90; (width * height * 4) as usize] };
            let j = judge(Side::Client, &img, &c);
            assert!(j.verdict().contains(&format!("VOID: {reason}")), "{}", j.said());
            assert!(j.pairs.is_empty(), "{reason}");
        }
    }

    pub(super) fn read_pair(
        self,
        side: Side,
        img: &Rgba,
        camera: &Camera,
        i: usize,
        colors: (char, char),
    ) -> PairReading {
        let at = self.place(i);
        let far = self.far_place(i);
        let each = drawn_from(camera, img, at, far, colors);
        let mixed = mixed_from(camera, img, at, colors);
        if each.0 < DRAWN || each.1 < DRAWN {
            return (Err("?, a card is not drawn".into()), mixed, each);
        }
        let name = if side == Side::Client { "client" } else { "moonglow" };
        let gap = if side == Side::Client { CLIENT_GAP } else { MOONGLOW_GAP };
        let read = match reading(name, mixed, colors, each) {
            '?' => Err(format!("can't tell ({mixed} mixed, in {gap:?})")),
            c if c == colors.0 => Ok(Order::Near),
            _ => Ok(Order::Far),
        };
        (read, mixed, each)
    }

    /// Validate the camera and antialiasing before reading a pair. Both
    /// experiments require the same controls before applying their tables.
    pub(super) fn inspect(
        self,
        img: &Rgba,
        camera: &Camera,
        tests: &[u32],
        colors: fn(usize) -> (char, char),
        read_pair: impl Fn(usize) -> (PairReading, String),
    ) -> Judged {
        let mut j = Judged::default();
        assert_eq!(tests.len() * 4, self.pairs);
        if (img.width, img.height) != SIZE {
            j.void = Some(format!("the picture's size {} by {}", img.width, img.height));
            return j;
        }
        // 1. The references, before any pair is read.
        let mut off = Vec::new();
        for (name, color, at) in REFERENCES {
            let (want, area) = centroid(&reference(camera, at)[0]);
            let (seen, n) = reference_seen(img, camera, color, at);
            let d = (seen.0 - want.0).hypot(seen.1 - want.1);
            let there = n as f32 >= 0.6 * area && n as f32 <= 1.5 * area;
            let line = if !there {
                format!("reference {name}: not seen whole ({n} of {area:.0} pixels)")
            } else {
                format!("reference {name}: {d:.2} px from ({:.1}, {:.1})", want.0, want.1)
            };
            if !there || d > LIMIT {
                off.push(line.clone());
            }
            j.lines.push(line);
        }
        if !off.is_empty() {
            j.void = Some(format!("the camera is not the order's: {}", off.join(", ")));
            return j;
        }
        // (Antialiasing off, as the module's settings have it: before any pair.)
        let mut soft = Vec::new();
        for (name, _, at) in REFERENCES {
            let (mixed, own, other) = edge_pixels(img, camera, at);
            j.lines.push(format!(
                "edges of {name}: {own} and {other} of the two colors, {mixed} of neither"
            ));
            if mixed > 0 {
                soft.push(format!("{name} {mixed}"));
            } else if own < DRAWN || other < DRAWN {
                soft.push(format!("{name} not told ({own}, {other})"));
            }
        }
        if !soft.is_empty() {
            j.void = Some(format!(
                "the antialiasing is not off, pixels of neither color along the references' edges: {}",
                soft.join(", ")
            ));
            return j;
        }
        // 2. Every pair, the controls too.
        for i in 0..self.pairs + CONTROLS.len() {
            let ((read, mixed, each), extra) = read_pair(i);
            let what = if i < self.pairs {
                let (test, k) = (tests[i / 4], i % 4);
                let a = if a_near(k) { "A near" } else { "A far" };
                format!("pair {i:2}, test {test:2}, {a}, {:?}", colors(i))
            } else {
                CONTROLS[i - self.pairs].0.to_string()
            };
            let said = match &read {
                Ok(Order::Near) => "the nearer first".to_string(),
                Ok(Order::Far) => "the farther first".to_string(),
                Err(e) => e.clone(),
            };
            j.lines.push(format!("{what}: {mixed} mixed, alone {each:?}{extra}: {said}"));
            j.pairs.push(read);
        }
        // 3. The controls.
        let mut wrong = Vec::new();
        for (n, (name, order)) in CONTROLS.iter().enumerate() {
            match &j.pairs[self.pairs + n] {
                Err(e) => wrong.push(format!("control {name}: {e}")),
                Ok(o) if o != order => wrong.push(format!("control {name}: the {o:?} card first")),
                Ok(_) => {}
            }
        }
        // (C4 and its twin against the orders they can't be: these must fail.)
        for (n, other) in [(3, Order::Far), (4, Order::Near)] {
            if holds(&j.pairs[self.pairs + n], other) {
                wrong.push(format!("{} holds against the other order", CONTROLS[n].0));
            } else {
                j.lines
                    .push(format!("{} against {other:?} first: fails, as it must", CONTROLS[n].0));
            }
        }
        if !wrong.is_empty() {
            j.void = Some(wrong.join(", "));
        }
        j
    }
}

/// What was shown of the judge, and what was to be and was not.
#[derive(Default)]
pub(super) struct Proofs {
    pub(super) text: String,
    pub(super) failed: Vec<String>,
}

impl Proofs {
    /// That a judgment's verdict has `words` (the camera's: with no pair read).
    pub(super) fn proof(&mut self, what: &str, j: &Judged, words: &str) {
        let verdict = j.verdict();
        let line = format!("{what}: {verdict}\n");
        eprint!("{line}");
        self.text += &line;
        if !verdict.contains(words) {
            self.failed.push(format!("not shown ({words}): {line}"));
        }
        if ["the camera is not", "the antialiasing is not"].contains(&words) && !j.pairs.is_empty()
        {
            self.failed.push(format!("{what}: pairs were read"));
        }
    }
}
