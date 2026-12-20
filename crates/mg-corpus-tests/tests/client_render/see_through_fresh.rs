//! Fresh pairs for the see-through order (`see_through_order`,
//! `in_client_hint_order` and `std_sort_order` in mg-render): 40 pairs the
//! rule was not made from, in ten tests of four (near and far exchanged, and
//! the two colors), each against the rivals that say otherwise
//! (`see_through_fresh_table.txt`, written by hand before any client run),
//! and five controls. Two see-through cards a pair, read as `batch10`'s.
//!
//! - `see_through_fresh_table`, `_layout`, `_scene`, `_judge_words` run
//!   with no game (the layout's focus height is given).
//! - `see_through_fresh_moonglow` (by hand, the game and a GPU, no display
//!   and no client) writes the module and its override, draws them by both
//!   shader paths from the client's camera and puts the pictures, and those
//!   that must fail, through the judge.
//! - `see_through_fresh_judge` (by hand, after the client's run) reads the
//!   client's pictures: `MG_SF_SHEET`, `MG_SF_LOG`, `MG_SF_PICTURES`
//!   (separated as `PATH` is). For the fog comparison, make two copies of
//!   the prepared user directory before running the client. In one copy
//!   put the supplied `inc_fog.shd` into the override. Set `MG_SF_FOG` to
//!   `on` (stock) or `off` (override) to check the corresponding verdict.
//!
//! The camera is the script's order itself ([`ORDER`]), given a second
//! after entry, drawn with 45 degrees about the player's `HEIGHT` less 0.5
//! (the findings' "The skybox's height and a script's camera"); it is not
//! the toolset's fitted one, and the judge reads nothing of a picture whose
//! four reference cards are not where that camera puts them.

use super::batch5::{base_game, patched, program};
use super::batch8d::{as_refs, project};
use super::batch10::{
    CLIENT_GAP, DRAWN, FAR, MOONGLOW_GAP, drawn_from, mixed_from, reading, slot, water_fs,
};
use super::readings::{INVISIBLE, Reading, enter, logged, placeables_with};
use super::*;
use std::collections::BTreeMap;

/// The order a script gives the camera a second after entry: facing,
/// distance, pitch (from straight down).
const ORDER: (f32, f32, f32) = (90.0, 16.0, 52.0);
/// The client's vertical field of view under a script's camera.
const CLIENT_FOV: f32 = 45.0;
/// Where the player stands.
const PLAYER: Vec3 = Vec3::new(20.0, 20.0, 0.0);
/// The size of the client's window.
const SIZE: (u32, u32) = (1024, 768);
/// The area: `tcn01`'s plain cobbles everywhere ([`tile_faults`]), so many
/// tiles a side. (The tileset's own mixture hid the pairs at y 39 behind
/// buildings and those at x 27 behind a tree.)
const TILE: usize = 44;
const SIDE: i32 = 6;
/// The samples a pixel of Moonglow's pictures.
const SAMPLES: u32 = 1;
/// [`apart_by`]'s.
const NEARER_FAR: [f32; 2] = [0.3, 0.3];
/// The mixed pixels of a farther card drawn first, at least, in Moonglow's
/// pictures: well over the client's 254.
const MARGIN: usize = 350;
/// The pairs of test 11.
const ROW_11: std::ops::Range<usize> = 36..40;
/// How far inside the picture each card is, at least.
const INSIDE: f32 = 8.0;
/// How far a reference may be from its place, pixels.
const LIMIT: f32 = 2.0;
/// The client's interface (seen in its pictures): the portrait and its
/// buttons, the chat, the compass, the quickbar; pixels, left, top, right,
/// bottom.
const INTERFACE: [[f32; 4]; 4] = [
    [940.0, 0.0, 1024.0, 190.0],
    [0.0, 625.0, 725.0, 768.0],
    [940.0, 630.0, 1024.0, 768.0],
    [0.0, 705.0, 1024.0, 768.0],
];

const TABLE: &str = include_str!("see_through_fresh_table.txt");
/// The tests, in their slots' order (there is no 9).
const TESTS: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11];
const PAIRS: usize = 40;
/// The controls, after the pairs: C1 and C2, two dynamic placeables, the
/// nearer placed first and last (the farther drawn first); C3, opaque (the
/// nearer alone seen where both are); C4 and its twin, one mesh's faces
/// listed the nearer first and the farther first.
const CONTROLS: [(&str, Order); 5] = [
    ("C1", Order::Far),
    ("C2", Order::Far),
    ("C3", Order::Near),
    ("C4", Order::Near),
    ("C4's twin", Order::Far),
];
/// The reference cards: opaque, each of its own color, none near a pair.
const REFERENCES: [(&str, char, [f32; 2]); 4] = [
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
fn camera(focus: f32) -> Camera {
    Camera::game(PLAYER, ORDER.0, ORDER.1, ORDER.2, focus, CLIENT_FOV)
}

/// The player's appearance row (`+TestNewModule`'s elf) and its `HEIGHT`,
/// from the game's tables.
fn player_height(game: &GameData) -> (u32, f32) {
    let races = game.table("racialtypes").unwrap();
    assert_eq!(races.get(1, "Label"), Some("Elf"));
    let row: u32 = races.get(1, "Appearance").unwrap().parse().unwrap();
    let height = game.table("appearance").unwrap().get(row as usize, "HEIGHT").unwrap().to_owned();
    (row, height.parse().unwrap())
}

/// The height the camera turns about: top-down's rule, `HEIGHT` less 0.5.
fn focus_of(height: f32) -> f32 {
    height - 0.5
}

fn rgb(color: char) -> [u8; 3] {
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

// ---------------------------------------------------------------------------
// The table.

/// Which card of a pair was drawn first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Order {
    /// The nearer: no mixed pixel.
    Near,
    /// The farther: at least 254 of them (the client's pictures).
    Far,
}

impl Order {
    fn number(self) -> &'static str {
        match self {
            Order::Near => "0",
            Order::Far => "254+",
        }
    }
}

/// A rule's line of a test: the color first and the number, pair by pair.
#[derive(Clone, PartialEq, Debug)]
struct Line {
    rule: String,
    cells: [(char, Order); 4],
    as_r0: bool,
}

type Table = BTreeMap<u32, Vec<Line>>;

fn table(text: &str) -> Table {
    let mut out = Table::new();
    for l in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (head, cells) = l.split_once(':').unwrap();
        let (test, rule) = head.trim().split_once(' ').unwrap();
        let (cells, as_r0) = match cells.split_once('=') {
            Some((c, r)) => {
                assert_eq!(r.trim(), "R0", "{l}");
                (c, true)
            }
            None => (cells, false),
        };
        let cells: Vec<(char, Order)> = cells
            .split('|')
            .map(|c| {
                let (color, n) = c.trim().split_once(' ').unwrap();
                let order = match n {
                    "0" => Order::Near,
                    "254+" => Order::Far,
                    _ => panic!("{l}"),
                };
                (color.parse().unwrap(), order)
            })
            .collect();
        let line = Line { rule: rule.into(), cells: cells.try_into().unwrap(), as_r0 };
        out.entry(test.parse().unwrap()).or_default().push(line);
    }
    out
}

/// The colors of pair `k` (of a test's four) of `test`: the nearer's and
/// the farther's.
fn colors(test: u32, k: usize) -> (char, char) {
    let (red, other) = ('R', if test == 11 { 'G' } else { 'B' });
    let (a, b) = if k < 2 { (red, other) } else { (other, red) };
    if a_near(k) { (a, b) } else { (b, a) }
}

fn a_near(k: usize) -> bool {
    k.is_multiple_of(2)
}

/// What is wrong with a table, by the design's rules: each color agrees with
/// its number (the nearer's 0, the farther's 254+), the color twins read the
/// same place with the colors exchanged, the near and far twins the other
/// number (the same card) but where the rule goes by place (test 10), and
/// R0 is told from each rival in some pair unless the line says it is not.
fn table_faults(t: &Table) -> Vec<String> {
    let mut out = Vec::new();
    if t.keys().copied().collect::<Vec<_>>() != TESTS {
        out.push(format!("the tests {:?}", t.keys()));
    }
    for (&test, lines) in t {
        let Some(r0) = lines.iter().find(|l| l.rule == "R0") else {
            out.push(format!("{test}: no R0"));
            continue;
        };
        if lines.len() < 2 || lines.iter().filter(|l| l.rule == "R0").count() != 1 {
            out.push(format!("{test}: no rival, or two R0"));
        }
        let mut told = false;
        for l in lines {
            let name = format!("{test} {}", l.rule);
            for (k, &(first, order)) in l.cells.iter().enumerate() {
                let (near, far) = colors(test, k);
                if first != if order == Order::Near { near } else { far } {
                    out.push(format!("{name}: pair {k}: {first} is not {}", order.number()));
                }
            }
            for k in 0..2 {
                let (x, y) = (l.cells[k], l.cells[k + 2]);
                if x.1 != y.1 || x.0 == y.0 {
                    out.push(format!("{name}: the color twins of {k}"));
                }
            }
            for k in [0, 2] {
                let (x, y) = (l.cells[k], l.cells[k + 1]);
                let place = test == 10 && l.rule == "R0" && x.1 == Order::Near && y.1 == x.1;
                let mover = test == 10 && l.rule == "O1" && x.1 == Order::Far && x.0 == y.0;
                if !(place || mover || (test != 10 && x.0 == y.0 && x.1 != y.1)) {
                    out.push(format!("{name}: the near and far twins of {k}"));
                }
            }
            let same = l.cells == r0.cells;
            if l.rule != "R0" && same != l.as_r0 {
                out.push(format!("{name}: the same as R0 {same}, said {}", l.as_r0));
            }
            told |= l.rule != "R0" && !same;
        }
        if !told {
            out.push(format!("{test}: tells R0 from nothing"));
        }
    }
    out
}

#[test]
fn see_through_fresh_table() {
    let t = table(TABLE);
    assert_eq!(table_faults(&t), Vec::<String>::new());
    // (A table that breaks each rule is refused.)
    let broken = |from: &str, to: &str, word: &str| {
        assert!(TABLE.contains(from), "{from}");
        let f = table_faults(&table(&TABLE.replacen(from, to, 1)));
        assert!(f.iter().any(|f| f.contains(word)), "{from} as {to}: {f:?}");
    };
    broken("3 R0 : B 254+", "3 R0 : B 0", "is not 0");
    broken("6 R0 : B 254+ | B 0 ", "6 R0 : B 254+ | R 254+ ", "near and far twins");
    broken("8 R0 : R 0 | R 254+ | B 0 ", "8 R0 : R 0 | R 254+ | R 254+ ", "color twins");
    broken("7 T2 : B 254+ | B 0 | R 254+ | R 0", "7 T2 : R 0 | R 254+ | B 0 | B 254+", "said");
    broken("7 T2 : B 254+ | B 0 | R 254+ | R 0", "7 T2 : R 0 | R 254+ | B 0 | B 254+", "nothing");
    broken("10 R0 : R 0 | B 0", "10 R0 : R 0 | R 254+", "near and far twins");
}

// ---------------------------------------------------------------------------
// The scene.

/// A card's mesh.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Card {
    color: char,
    /// The texture's texels' alpha and its mean (a BioWare DDS's header).
    texel: u8,
    mean: f32,
    /// The mesh's `alpha` and `transparencyhint`.
    alpha: f32,
    hint: u32,
    /// Its bitmap is an MTR (`transparency 1`) with the texture as
    /// `texture0`, and whether a texture of the MTR's own name, of mean 0.3,
    /// stands beside it.
    mtr: Option<bool>,
    water: bool,
}

fn card(color: char, texel: u8, mean: f32, alpha: f32, hint: u32) -> Card {
    Card { color, texel, mean, alpha, hint, mtr: None, water: false }
}

fn alpha_card(color: char, mean: f32) -> Card {
    card(color, 255, mean, 0.5, 0)
}

fn hint_card(color: char, hint: u32) -> Card {
    card(color, 128, 0.5, 1.0, hint)
}

fn dds(color: impl Fn(u32) -> char, texel: u8, mean: f32) -> Vec<u8> {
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
type Node = (String, [f32; 3], String, Card);

/// A placeable's model, where it stands and whether static.
struct Model_ {
    name: String,
    text: String,
    at: [f32; 2],
    statics: bool,
}

fn node_text(model: &str, (name, at, bitmap, c): &Node) -> String {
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

fn model_text(name: &str, meshes: &str) -> String {
    format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
         {meshes}endmodelgeom {name}\ndonemodel {name}\n"
    )
}

/// A change made of the scene to show a judgment failing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Change {
    No,
    /// The farther card of this pair (two placeables) is left out.
    Without(usize),
    /// C4's faces as its twin's, and its twin's as C4's.
    C4Exchanged,
    /// The game's own `fswater`, which reads the time.
    StockWater,
}

/// The scene's files and models.
struct Scene_ {
    files: Vec<(String, Vec<u8>)>,
    models: Vec<Model_>,
}

impl Scene_ {
    /// A card's texture (and MTR) among the files, and the bitmap it names.
    fn texture(&mut self, name: &str, c: &Card) -> String {
        if c.water {
            return "ttr01_water01".into();
        }
        self.files.push((format!("{name}.dds"), dds(|_| c.color, c.texel, c.mean)));
        let Some(beside) = c.mtr else { return name.into() };
        let m = format!("{name}m");
        self.files
            .push((format!("{m}.mtr"), format!("texture0 {name}\ntransparency 1\n").into_bytes()));
        if beside {
            self.files.push((format!("{m}.dds"), dds(|_| c.color, c.texel, 0.3)));
        }
        m
    }

    fn model(&mut self, name: String, nodes: &[Node], at: [f32; 2], statics: bool) {
        let text = nodes.iter().map(|n| node_text(&name, n)).collect::<String>();
        self.models.push(Model_ { text: model_text(&name, &text), name, at, statics });
    }
}

/// A pair's place: the nearer card's (the farther's is [`FAR`] from it); the
/// controls in a column of their own, west of the slots'.
fn place(i: usize) -> [f32; 2] {
    if i < PAIRS { slot(i) } else { [11.0, 23.0 + 4.0 * (i - PAIRS) as f32] }
}

/// Where a pair's farther card stands from its nearer: 0.3 m, for an overlap
/// of at least [`MARGIN`] pixels in the farthest row; C3's half a card to the
/// side, as `batch10`'s.
fn apart_by(i: usize) -> [f32; 2] {
    if i == PAIRS + 2 { FAR } else { NEARER_FAR }
}

/// Where a pair's farther card stands.
fn far_place(i: usize) -> [f32; 2] {
    let (at, by) = (place(i), apart_by(i));
    [at[0] + by[0], at[1] + by[1]]
}

/// The colors of pair `i` (the controls too): the nearer's, the farther's.
fn pair_colors(i: usize) -> (char, char) {
    if i < PAIRS { colors(TESTS[i / 4], i % 4) } else { ('R', 'B') }
}

fn scene(change: Change) -> Scene_ {
    let mut s = Scene_ { files: Vec::new(), models: Vec::new() };
    for i in 0..PAIRS {
        pair(&mut s, i);
        if change == Change::Without(i) {
            // (The farther is placed last: `pair`.)
            s.models.pop();
        }
    }
    add_controls(&mut s, change);
    s
}

fn add_controls(s: &mut Scene_, change: Change) {
    for i in PAIRS..PAIRS + 2 {
        let near = s.texture(&format!("mgf{i}n"), &alpha_card('R', 1.0));
        let far = s.texture(&format!("mgf{i}f"), &alpha_card('B', 1.0));
        let at = place(i);
        let mut two =
            vec![(format!("mgf{i}n"), near, 'R', at), (format!("mgf{i}f"), far, 'B', far_place(i))];
        if i > PAIRS {
            two.reverse();
        }
        for (name, bitmap, color, at) in two {
            let node = ("card".to_string(), [0.0; 3], bitmap, alpha_card(color, 1.0));
            s.model(name, &[node], at, false);
        }
    }
    let i = PAIRS + 2;
    for (suffix, color, off) in [("n", 'R', [0.0, 0.0]), ("f", 'B', FAR)] {
        let c = card(color, 255, 1.0, 1.0, 0);
        let bitmap = s.texture(&format!("mgf{i}{suffix}"), &c);
        let at = [place(i)[0] + off[0], place(i)[1] + off[1]];
        let node = ("card".to_string(), [0.0; 3], bitmap, c);
        s.model(format!("mgf{i}{suffix}"), &[node], at, false);
    }
    for i in [PAIRS + 3, PAIRS + 4] {
        let name = format!("mgf{i}");
        s.files.push((format!("{name}.dds"), dds(|x| if x < 8 { 'R' } else { 'B' }, 255, 1.0)));
        let (near, far) = (([0.0, 0.0], 0.05, 0.45), (apart_by(i), 0.55, 0.95));
        let near_first = (i == PAIRS + 3) != (change == Change::C4Exchanged);
        let cards = if near_first { [near, far] } else { [far, near] };
        let mesh = quads(&name, "both", [0.0; 3], &name, &alpha_card('R', 1.0), &cards);
        s.models.push(Model_ {
            text: model_text(&name, &mesh),
            name,
            at: place(i),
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
        s.models.push(Model_ {
            text: model_text(&model, &(mesh + &backing)),
            name: model,
            at,
            statics: true,
        });
    }
}

/// Pair `i`'s models (of the placeables, the nearer placed first).
fn pair(s: &mut Scene_, i: usize) {
    let (test, k) = (TESTS[i / 4], i % 4);
    let (near, far) = colors(test, k);
    let (ca, cb) = if a_near(k) { (near, far) } else { (far, near) };
    let (a, b) = match test {
        1 | 2 => (
            Card { mtr: Some(true), ..card(ca, 128, 0.9, 1.0, 0) },
            alpha_card(cb, if test == 1 { 0.6 } else { 0.95 }),
        ),
        3 => (
            Card { mtr: Some(false), ..hint_card(ca, 1) },
            Card { mtr: Some(false), ..hint_card(cb, 1) },
        ),
        4 | 5 => (hint_card(ca, 2), hint_card(cb, 1)),
        10 => (hint_card(ca, 1), alpha_card(cb, 1.0)),
        11 => (alpha_card(ca, 1.0), Card { water: true, ..hint_card(cb, 1) }),
        _ => (hint_card(ca, 1), hint_card(cb, 1)),
    };
    let name = format!("mgf{i:02}");
    let bitmap_a = s.texture(&format!("{name}a"), &a);
    let bitmap_b = s.texture(&format!("{name}b"), &b);
    let off = |near: bool| if near { [0.0, 0.0] } else { apart_by(i) };
    let (off_a, off_b) = (off(a_near(k)), off(!a_near(k)));
    let at = place(i);
    let node_a = ("a".to_string(), [off_a[0], off_a[1], 0.0], bitmap_a.clone(), a);
    let node_b = ("b".to_string(), [off_b[0], off_b[1], 0.0], bitmap_b.clone(), b);
    // (A model of many: its meshes, and A's place, B's the next. The others
    // are A's, 3 m under the ground.)
    let crowd = match test {
        3 => Some((20, 1)),
        6 => Some((17, 1)),
        7 => Some((16, 1)),
        8 => Some((33, 18)),
        _ => None,
    };
    if let Some((meshes, first)) = crowd {
        let mut nodes: Vec<Node> = (0..meshes)
            .map(|n| (format!("under{n}"), [0.0, 0.0, -3.0], bitmap_a.clone(), a))
            .collect();
        nodes[first] = node_a;
        nodes[first + 1] = node_b;
        s.model(name, &nodes, at, false);
        return;
    }
    if test == 4 || test == 5 {
        let nodes = if test == 4 { [node_a, node_b] } else { [node_b, node_a] };
        s.model(name, &nodes, at, false);
        return;
    }
    let statics = match test {
        1 | 2 => (true, true),
        10 => (false, false),
        _ => (false, true),
    };
    let mut two = [
        (format!("{name}a"), off_a, bitmap_a, a, statics.0),
        (format!("{name}b"), off_b, bitmap_b, b, statics.1),
    ];
    if !a_near(k) {
        two.reverse();
    }
    for (n, (name, off, bitmap, c, statics)) in two.into_iter().enumerate() {
        // (Test 10: the nearer's mesh 2 m before its model's origin.)
        let before = if test == 10 && n == 0 { 2.0 } else { 0.0 };
        let node = ("card".to_string(), [0.0, -before, 0.0], bitmap, c);
        s.model(name, &[node], [at[0] + off[0], at[1] + off[1] + before], statics);
    }
}

/// `fswater` writing half of its pair's color (green for the pairs whose A
/// is red, the western two, red for the others) over the framebuffer's copy,
/// and nothing else: its `main` is this alone, which reads no time, wave or
/// texture.
fn still_water_fs(base: &GameData) -> String {
    let src = program(base, "fswater");
    let (before, _) = src.split_once("void main ()").expect("fswater's main");
    let middle = place(37)[0] + 1.25;
    format!(
        "{before}void main ()\n{{\n\
         \tvec3 copy = texture2D(texFBColor, vec2(float(gl_FragCoord.x) * invScreenWidth, \
         float(gl_FragCoord.y) * invScreenHeight)).rgb;\n\
         \tvec3 own = vPosWorld.x < {middle:.2} ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0);\n\
         \tgl_FragColor = vec4(mix(copy, own, 0.5), 1.0);\n}}\n"
    )
}

/// Whether a fragment program's `main` reads what changes with time: it
/// names the time, a wave or wind, the noise, or calls any function of the
/// program's own.
fn reads_time(source: &str) -> Vec<String> {
    let main = source.rsplit_once("void main ()").map_or(source, |(_, m)| m);
    let known = [
        "main",
        "vec2",
        "vec3",
        "vec4",
        "float",
        "texture2D",
        "mix",
        "invScreenWidth",
        "invScreenHeight",
        "gl_FragCoord",
        "gl_FragColor",
        "vPosWorld",
        "texFBColor",
        "copy",
        "own",
        "x",
        "y",
        "rgb",
    ];
    main.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.starts_with(|c: char| c.is_alphabetic() || c == '_'))
        .filter(|w| !known.contains(w))
        .map(str::to_owned)
        .collect()
}

/// The meshes of one model that share a texture (an MTR's `texture0`) and
/// differ in mesh alpha: none, or the client's buckets would put them
/// otherwise than the rules say.
fn shared_with_other_alpha(text: &str, files: &[(String, Vec<u8>)]) -> Vec<String> {
    let mut seen: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut out = Vec::new();
    for mesh in text.split("node trimesh ").skip(1) {
        let mesh = mesh.split("endnode").next().unwrap();
        let name = mesh.split_whitespace().next().unwrap().to_owned();
        let field = |key: &str| {
            mesh.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix(' ')).map(str::trim)
        };
        let alpha = field("alpha").unwrap_or("1").to_owned();
        let bitmap = field("bitmap").unwrap().to_owned();
        let mtr = files.iter().find(|(f, _)| *f == format!("{bitmap}.mtr"));
        let texture = mtr.map_or(bitmap, |(_, d)| {
            let text = String::from_utf8_lossy(d).into_owned();
            text.lines().find_map(|l| l.strip_prefix("texture0 ")).unwrap().to_owned()
        });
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
/// TXI, an MTR's parameter). The water's stock texture is procedural; what
/// is drawn of it is [`still_water_fs`], which reads none of it.
fn moving(text: &str, files: &[(String, Vec<u8>)]) -> Vec<String> {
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
            let of = |ext: &str| files.iter().find(|(f, _)| *f == format!("{bitmap}.{ext}"));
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
                if files.iter().any(|(f, _)| *f == format!("{inner}.txi")) {
                    out.push(format!("{inner}.txi"));
                }
            }
            if of("dds").is_none() && of("mtr").is_none() && bitmap != "ttr01_water01" {
                out.push(format!("{bitmap} is no texture of ours"));
            }
        }
    }
    out
}

/// No model of the scene shares a texture between meshes of different
/// alphas, and none of it moves; models made to break each are refused.
#[test]
fn see_through_fresh_scene() {
    let s = scene(Change::No);
    assert_eq!(s.models.len(), 6 * 4 + 4 * 4 * 2 + 3 * 2 + 2 + REFERENCES.len());
    for m in &s.models {
        let name = &m.name;
        assert_eq!(shared_with_other_alpha(&m.text, &s.files), Vec::<String>::new(), "{name}");
        assert_eq!(moving(&m.text, &s.files), Vec::<String>::new(), "{name}");
    }
    for (f, _) in &s.files {
        assert!(f.len() <= 20, "{f}");
        assert_eq!(s.files.iter().filter(|(g, _)| g == f).count(), 1, "{f} twice");
    }
    // Two meshes of one texture, their alphas apart: by a bitmap, by an MTR.
    let made = |bitmaps: [&str; 2], alphas: [f32; 2]| {
        let nodes: String = (0..2)
            .map(|n| {
                let c = Card { alpha: alphas[n], ..hint_card('R', 1) };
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
    assert!(moving(&still, &files).is_empty());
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
    for (n, (text, files)) in broken.iter().enumerate() {
        assert!(!moving(text, files).is_empty(), "case {n}");
    }
}

/// Row 11's water reads no time; the game's own and `batch10`'s patch do.
#[test]
fn see_through_fresh_water() {
    let _ = corpus!();
    let base = base_game();
    assert_eq!(reads_time(&still_water_fs(&base)), Vec::<String>::new());
    for (what, text) in [("stock", program(&base, "fswater")), ("batch10's", water_fs(&base))] {
        let found = reads_time(&text);
        eprintln!("{what}: {} words, {:?}", found.len(), found.iter().take(6).collect::<Vec<_>>());
        assert!(found.iter().any(|w| w == "fTick" || w.contains("Wave")), "{what}");
    }
    let ticked = patched(&still_water_fs(&base), "mix(copy, own, 0.5)", "mix(copy, own, fTick)");
    assert_eq!(reads_time(&ticked), ["fTick"]);
}

// ---------------------------------------------------------------------------
// Where things are in the picture.

/// A standing card's four corners on the screen, from the south-west foot.
fn corners(camera: &Camera, at: [f32; 2]) -> [(f32, f32); 4] {
    [(-0.5, 0.0), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)]
        .map(|(dx, z)| project(camera, Vec3::new(at[0] + dx, at[1], z), SIZE.0, SIZE.1))
}

/// A reference card's four corners, and its backing's.
fn reference(camera: &Camera, at: [f32; 2]) -> [[(f32, f32); 4]; 2] {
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
fn edge_pixels(img: &Rgba, camera: &Camera, at: [f32; 2]) -> (usize, usize, usize) {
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

fn bounds(points: &[(f32, f32)]) -> [f32; 4] {
    points.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
    })
}

/// A pair's box on the screen (both its cards).
fn pair_box(camera: &Camera, i: usize) -> [f32; 4] {
    let at = place(i);
    let far = far_place(i);
    bounds(&[corners(camera, at), corners(camera, far)].concat())
}

/// The middle and the area of a card on the screen.
fn centroid(q: &[(f32, f32); 4]) -> ((f32, f32), f32) {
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

/// What is wrong with the layout under `camera`: a card under [`INSIDE`]
/// pixels from an edge or under the interface, or a reference's window (of
/// [`WINDOW`] and a card about its place) that meets a pair's box.
fn layout_faults(camera: &Camera) -> Vec<String> {
    let mut out = Vec::new();
    let mut boxes: Vec<(String, [f32; 4])> =
        (0..PAIRS + CONTROLS.len()).map(|i| (format!("pair {i}"), pair_box(camera, i))).collect();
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

/// Where a reference's color is looked for.
fn window(camera: &Camera, at: [f32; 2]) -> [f32; 4] {
    let b = bounds(&reference(camera, at)[0]);
    [b[0] - WINDOW, b[1] - WINDOW, b[2] + WINDOW, b[3] + WINDOW]
}

/// Every card is well inside the picture, off the interface, and each
/// reference off the pairs; from the toolset's scripted camera they are not.
#[test]
fn see_through_fresh_layout() {
    // (The height the game's table gives: the sheet's is computed from it.)
    let c = camera(1.25);
    for i in (0..PAIRS + CONTROLS.len()).filter(|i| *i >= 32) {
        eprintln!("pair {i}: {:.0?}", pair_box(&c, i));
    }
    assert_eq!(layout_faults(&c), Vec::<String>::new());
    let near = Camera::game(PLAYER, 90.0, 11.0, 44.0, 1.25, FITTED_48_FOV);
    assert!(layout_faults(&near).iter().any(|f| f.contains("px inside")));
}

// ---------------------------------------------------------------------------
// The judge.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Client,
    Moonglow,
}

/// A picture's words: why it is void, its readings, its tests.
type Words<'a> = (Option<&'a str>, Vec<Option<Order>>, &'a [(u32, String)]);

/// What a picture says: why it is void, its lines, and each pair's reading
/// (the controls after the pairs; `Err` why it can't be told).
struct Judged {
    void: Option<String>,
    lines: Vec<String>,
    pairs: Vec<Result<Order, String>>,
    /// Each test's answer, in words.
    tests: Vec<(u32, String)>,
}

impl Judged {
    /// All that is said but the counts, for comparing two pictures.
    fn words(&self) -> Words<'_> {
        let reads = self.pairs.iter().map(|p| p.as_ref().ok().copied()).collect();
        (self.void.as_deref(), reads, &self.tests)
    }

    fn verdict(&self) -> String {
        match &self.void {
            Some(v) => format!("VERDICT VOID: {v}"),
            None => format!(
                "VERDICT {}",
                self.tests.iter().map(|(t, s)| format!("{t} {s}")).collect::<Vec<_>>().join("; ")
            ),
        }
    }

    fn said(&self) -> String {
        format!("{}\n{}", self.lines.join("\n"), self.verdict())
    }
}

/// Where a reference card is in the picture: its color's pixels' middle and
/// number in its window.
fn reference_seen(img: &Rgba, camera: &Camera, color: char, at: [f32; 2]) -> ((f32, f32), usize) {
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

/// One pair's reading by its own cards: both are seen first (`drawn`), then
/// the mixed pixels.
fn read_pair(
    side: Side,
    img: &Rgba,
    camera: &Camera,
    i: usize,
) -> (Result<Order, String>, usize, (usize, usize)) {
    let at = place(i);
    let colors = pair_colors(i);
    let far = far_place(i);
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

/// Whether a control's reading holds against an order.
fn holds(read: &Result<Order, String>, order: Order) -> bool {
    *read == Ok(order)
}

/// The judge: a picture against the table, from the client's camera.
fn judge(side: Side, img: &Rgba, camera: &Camera) -> Judged {
    let mut j = Judged { void: None, lines: Vec::new(), pairs: Vec::new(), tests: Vec::new() };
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
    for i in 0..PAIRS + CONTROLS.len() {
        let (read, mixed, each) = read_pair(side, img, camera, i);
        let what = if i < PAIRS {
            let (test, k) = (TESTS[i / 4], i % 4);
            let a = if a_near(k) { "A near" } else { "A far" };
            format!("pair {i:2}, test {test:2}, {a}, {:?}", colors(test, k))
        } else {
            CONTROLS[i - PAIRS].0.to_string()
        };
        let said = match &read {
            Ok(Order::Near) => "the nearer first".to_string(),
            Ok(Order::Far) => "the farther first".to_string(),
            Err(e) => e.clone(),
        };
        j.lines.push(format!("{what}: {mixed} mixed, alone {each:?}: {said}"));
        j.pairs.push(read);
    }
    // 3. The controls.
    let mut wrong = Vec::new();
    for (n, (name, order)) in CONTROLS.iter().enumerate() {
        match &j.pairs[PAIRS + n] {
            Err(e) => wrong.push(format!("control {name}: {e}")),
            Ok(o) if o != order => wrong.push(format!("control {name}: the {o:?} card first")),
            Ok(_) => {}
        }
    }
    // (C4 and its twin against the orders they can't be: these must fail.)
    for (n, other) in [(3, Order::Far), (4, Order::Near)] {
        if holds(&j.pairs[PAIRS + n], other) {
            wrong.push(format!("{} holds against the other order", CONTROLS[n].0));
        } else {
            j.lines.push(format!("{} against {other:?} first: fails, as it must", CONTROLS[n].0));
        }
    }
    if !wrong.is_empty() {
        j.void = Some(wrong.join(", "));
        return j;
    }
    // 4. The tests.
    let t = table(TABLE);
    for (n, &test) in TESTS.iter().enumerate() {
        let four = &j.pairs[4 * n..4 * n + 4];
        let bad: Vec<String> = (0..4)
            .filter_map(|k| four[k].as_ref().err().map(|e| format!("pair {}: {e}", 4 * n + k)))
            .collect();
        let word = if !bad.is_empty() {
            format!("void ({})", bad.join(", "))
        } else {
            let reads: Vec<Order> = four.iter().map(|r| *r.as_ref().unwrap()).collect();
            let as_: Vec<&str> = t[&test]
                .iter()
                .filter(|l| (0..4).all(|k| l.cells[k].1 == reads[k]))
                .map(|l| l.rule.as_str())
                .collect();
            if !as_.is_empty() {
                format!("as {}", as_.join(", "))
            } else if reads[0] != reads[2] || reads[1] != reads[3] {
                "neither: the color twins differ".into()
            } else if reads[0] == reads[1] {
                "neither: not by kind".into()
            } else {
                "no rule of the table".into()
            }
        };
        j.tests.push((test, word));
    }
    j
}

/// The judge's words on pictures of no scene: another size, an empty one.
#[test]
fn see_through_fresh_judge_words() {
    let gray = |w: u32, h: u32| Rgba { width: w, height: h, data: vec![90; (w * h * 4) as usize] };
    let j = judge(Side::Client, &gray(640, 480), &camera(1.25));
    assert!(j.verdict().contains("VOID: the picture's size"), "{}", j.said());
    let j = judge(Side::Client, &gray(1024, 768), &camera(1.25));
    assert!(j.verdict().contains("VOID: the camera"), "{}", j.said());
    assert!(j.pairs.is_empty(), "no pair is read of a picture whose camera is not the order's");
}

// ---------------------------------------------------------------------------
// The scene's module, and Moonglow's pictures of it.

/// The settings the client is run with, this test's own: the tests'
/// ([`SETTINGS`], which don't say the antialiasing) and none of it, as
/// Moonglow's pictures are drawn ([`SAMPLES`]).
fn settings() -> String {
    format!("{SETTINGS}\t\t[graphics.video.anti-aliasing]\n\t\t\tmode = 0\n")
}

/// Flat ground under the cards, clear of walls and trees.
fn cobbles(name: &str, files: &[(String, Vec<u8>)]) -> Reading {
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

fn save_cards(r: &mut Reading, script: &str) {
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

fn built(name: &str, change: Change) -> Reading {
    placed(name, scene(change), change, |_| None)
}

fn placed(name: &str, s: Scene_, change: Change, field: impl Fn(&str) -> Option<Value>) -> Reading {
    let base = base_game();
    let mut files = s.files;
    for m in &s.models {
        files.push((format!("{}.mdl", m.name), m.text.clone().into_bytes()));
    }
    if change != Change::StockWater {
        files.push(("fswater.shd".into(), still_water_fs(&base).into_bytes()));
    }
    let list: Vec<(&str, u8)> =
        s.models.iter().map(|m| (m.name.as_str(), u8::from(m.statics))).collect();
    let (rows, first) = placeables_with(&base, &list);
    files.push(("placeables.2da".into(), rows.into_bytes()));
    let mut r = cobbles(name, &files);
    for (n, m) in s.models.iter().enumerate() {
        let mut fields = vec![("Static", Value::Byte(u8::from(m.statics)))];
        if let Some(value) = field(&m.name) {
            fields.push(("TextureReplace", value));
        }
        r.place(first + n as u32, [m.at[0], m.at[1], 0.0], 0.0, &fields);
    }
    save_cards(&mut r, "");
    r
}

/// What of a tile of `tcn01` could stand in the pairs' way or among their
/// draws: anything drawn but flat opaque ground at height 0 (over it,
/// see-through, of a texture that is see-through, shared with a card,
/// animated or of an MTR), an emitter, an animation.
fn tile_faults(game: &GameData, id: usize) -> Vec<String> {
    let rm = &game.resman;
    let set = rm.get_named("tcn01", ResType::SET).unwrap();
    let set = mg_set::Tileset::parse(&set, game.language.codepage()).unwrap();
    let Some(tile) = set.tiles.get(id) else { return Vec::new() };
    let Ok(data) = rm.get_named(&tile.model, ResType::MDL) else { return Vec::new() };
    let model = Model::read(&data).unwrap();
    let mut out: Vec<String> =
        model.animations.iter().map(|a| format!("animation {}", a.name)).collect();
    let (s, mut drawn) = (scene(Change::No), 0);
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
                !rm.get_named(&texture, ResType::DDS).is_ok_and(|d| d[8..12] == [3, 0, 0, 0]),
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
}

/// The area's tile is plain; the house's (54) and others of the tileset are
/// not, by each of the reasons they have.
#[test]
fn see_through_fresh_tile() {
    let _ = corpus!();
    let game = base_game();
    assert_eq!(tile_faults(&game, TILE), Vec::<String>::new());
    let house = tile_faults(&game, 54);
    assert!(house.iter().any(|f| f.contains("not flat")), "{house:?}");
    let all: Vec<String> = (0..120).flat_map(|id| tile_faults(&game, id)).collect();
    for why in ["not flat", "see-through", "no plain mesh", "may be see-through"] {
        let n = all.iter().filter(|f| f.contains(why)).count();
        eprintln!("{why}: {n} faults of tcn01's tiles 0 to 119");
        assert!(n > 0 || why == "no plain mesh", "{why}");
    }
}

/// Moonglow's pictures (its own shaders', the game's) from `camera` at
/// `time` seconds, kept as `name`'s.
fn draw(gpu: &Gpu, r: &Reading, camera: &Camera, time: f32, name: &str) -> [Rgba; 2] {
    draw_with(gpu, r, camera, time, name, SAMPLES)
}

/// [`draw`] with so many samples a pixel.
fn draw_with(
    gpu: &Gpu,
    r: &Reading,
    camera: &Camera,
    time: f32,
    name: &str,
    samples: u32,
) -> [Rgba; 2] {
    let game = &r.game;
    let tileset = mg_area::tileset(game, r.are.root.resref("Tileset").unwrap()).ok();
    let model = mg_area::AreaModel::read(game, &r.are.root, &r.git.root, tileset.as_ref());
    let area = mg_area::AreaScene::new(gpu, game, &model);
    let view = mg_area::View { fog: false, time, ..mg_area::View::of(&model) };
    let mut scene = area.scene(&model, &view);
    scene.time = time;
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
    assert_eq!(renderer.sample_count(), samples);
    [false, true].map(|on| {
        renderer.game_shaders = on;
        let img = renderer.render_image(gpu, &game.resman, &scene, camera, SIZE.0, SIZE.1);
        let (drawn, all) = (renderer.drawn.game, renderer.drawn.meshes);
        eprintln!("{name}: {drawn} of {all} meshes with the game's programs");
        save_png(&img, &r.dir.join(format!("{name}{}.png", if on { "_on" } else { "" })));
        img
    })
}

const PATHS: [&str; 2] = ["own shaders", "the game's"];

/// The pairs whose boxes' bytes differ between two pictures.
fn changed(camera: &Camera, a: &Rgba, b: &Rgba) -> Vec<usize> {
    (0..PAIRS + CONTROLS.len())
        .filter(|&i| {
            let r = pair_box(camera, i);
            (r[1] as u32 - 6..=r[3] as u32 + 6)
                .flat_map(|y| (r[0] as u32 - 6..=r[2] as u32 + 6).map(move |x| (x, y)))
                .any(|(x, y)| a.pixel(x, y) != b.pixel(x, y))
        })
        .collect()
}

/// `img` with `f` run on the pixels of `rect`.
fn doctored(img: &Rgba, r: [f32; 4], mut f: impl FnMut(u32, u32, &mut [u8])) -> Rgba {
    let mut out = img.clone();
    for y in r[1].max(0.0) as u32..=(r[3] as u32).min(SIZE.1 - 1) {
        for x in r[0].max(0.0) as u32..=(r[2] as u32).min(SIZE.0 - 1) {
            let k = ((y * SIZE.0 + x) * 4) as usize;
            f(x, y, &mut out.data[k..k + 4]);
        }
    }
    out
}

/// Whether nothing is claimed of a pair by a shader path: test 11's with the
/// Shaders off. Moonglow's own water there is gray, opaque and moves (it
/// never runs the patched `fswater`), so neither the order of those pairs
/// nor their stillness can be read.
fn no_claim(path: usize, i: usize) -> bool {
    path == 0 && ROW_11.contains(&i)
}

/// What was shown of the judge, and what was to be and was not.
#[derive(Default)]
struct Proofs {
    text: String,
    failed: Vec<String>,
}

impl Proofs {
    /// That a judgment's verdict has `words` (the camera's: with no pair read).
    fn proof(&mut self, what: &str, j: &Judged, words: &str) {
        let line = format!("{what}: {}\n", j.verdict());
        eprint!("{line}");
        self.text += &line;
        if !j.verdict().contains(words) {
            self.failed.push(format!("not shown ({words}): {line}"));
        }
        if ["the camera is not", "the antialiasing is not"].contains(&words) && !j.pairs.is_empty()
        {
            self.failed.push(format!("{what}: pairs were read"));
        }
    }
}

/// Which column of the original table the client runs bore out. The
/// first two rows put a static mesh by the mean of its own image, even
/// when its bitmap names an MTR. Keep the predictions and judge intact.
fn observed(test: u32) -> &'static str {
    if matches!(test, 1 | 2) { "M1" } else { "R0" }
}

/// Moonglow's pictures of the scene by both shader paths, read by the
/// judge against the client, with negative controls. Writes the module, its
/// override, the sheet and the pictures to its scratch directory.
#[test]
#[ignore]
fn see_through_fresh_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    mg_testkit::gpu::hold();
    let gpu = &Gpu::headless().expect("a GPU");
    let label = |what: &str| format!("see_through_fresh{what}");
    let r = built(&label(""), Change::No);
    // Fog is always on in the game, even at amount zero. The second
    // run changes only this function in the scratch user directory.
    let fog = r.game.resman.get_named("inc_fog", ResType::SHD).unwrap();
    let fog = String::from_utf8_lossy(&fog);
    let from = "return (fogEnabled == 0.0) ? 0.0 : (fDistance - fogStart) * fogInvEndMinusStart;";
    assert_eq!(fog.matches(from).count(), 1);
    std::fs::write(r.dir.join("inc_fog.shd"), fog.replace(from, "return 0.0;")).unwrap();
    let (row, height) = player_height(&r.game);
    let camera = camera(focus_of(height));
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
        let ((x, y), area) = centroid(&reference(&camera, at)[0]);
        sheet += &format!("reference\t{name}\tat {at:?}\t{x:.2} {y:.2}\t{area:.0} px\n");
    }
    for i in 0..PAIRS + CONTROLS.len() {
        sheet += &format!("pair\t{i}\tat {:?}\t{:.1?}\n", place(i), pair_box(&camera, i));
    }
    std::fs::write(r.dir.join("sheet.txt"), &sheet).unwrap();
    eprintln!("{sheet}");
    let mut failed: Vec<String> = layout_faults(&camera);
    let pictures = draw(gpu, &r, &camera, 0.0, "moonglow");
    let t = table(TABLE);
    for (p, img) in pictures.iter().enumerate() {
        let j = judge(Side::Moonglow, img, &camera);
        eprintln!("== {}\n{}", PATHS[p], j.said());
        std::fs::write(r.dir.join(format!("judged_{p}.txt")), j.said()).unwrap();
        if let Some(v) = &j.void {
            failed.push(format!("{}: {v}", PATHS[p]));
            continue;
        }
        for (n, &test) in TESTS.iter().enumerate() {
            let rule = observed(test);
            let expected = t[&test].iter().find(|l| l.rule == rule).unwrap();
            for (k, &(_, want)) in expected.cells.iter().enumerate() {
                let i = 4 * n + k;
                if no_claim(p, i) {
                    eprintln!("{} pair {i}: no claim", PATHS[p]);
                } else if j.pairs[i] != Ok(want) {
                    failed.push(format!(
                        "{} pair {i} (test {test}): {:?}, {rule} {want:?}",
                        PATHS[p], j.pairs[i]
                    ));
                }
            }
        }
        let as_client = judge(Side::Client, img, &camera);
        eprintln!("{}, by the client's numbers: {}", PATHS[p], as_client.verdict());
        for (what, j) in [("by Moonglow's", &j), ("by the client's", &as_client)] {
            for (test, word) in &j.tests {
                if !(p == 0 && *test == 11) && !word.starts_with(&format!("as {}", observed(*test)))
                {
                    failed.push(format!("{} {what} numbers: {test} {word}", PATHS[p]));
                }
            }
            if let Some(v) = &j.void {
                failed.push(format!("{} {what} numbers: {v}", PATHS[p]));
            }
        }
        // The margins: none near the client's 1 to 253.
        for i in (0..PAIRS + CONTROLS.len()).filter(|&i| !no_claim(p, i)) {
            let (read, n, _) = read_pair(Side::Moonglow, img, &camera, i);
            let want = if i < PAIRS {
                let test = TESTS[i / 4];
                t[&test].iter().find(|l| l.rule == observed(test)).unwrap().cells[i % 4].1
            } else {
                CONTROLS[i - PAIRS].1
            };
            let enough = if want == Order::Near { n == 0 } else { n >= MARGIN };
            if !enough {
                failed.push(format!("{} margin of {i}: {n} mixed, {read:?}", PATHS[p]));
            }
        }
        // C4 and its twin against the orders they can't be.
        for (n, other) in [(3, Order::Far), (4, Order::Near)] {
            assert!(
                !holds(&j.pairs[PAIRS + n], other),
                "{} holds against {other:?}",
                CONTROLS[n].0
            );
        }
    }
    let mut out = Proofs::default();
    let passed = "VERDICT 1 as M1";
    // The camera: the right one passes, each other is refused, no pair read.
    let others = [
        ("the toolset's fitted (19 m, 50) at its 48 degrees", {
            let (d, p) = FITTED_48_ENTRY;
            Camera::game(PLAYER, 90.0, d, p, Camera::GAME_FOCUS, FITTED_48_FOV)
        }),
        ("the focus 0.25 m higher", self::camera(focus_of(height) + 0.25)),
        ("the order's distance and pitch at 48 degrees", {
            Camera::game(PLAYER, ORDER.0, ORDER.1, ORDER.2, focus_of(height), FITTED_48_FOV)
        }),
        ("the client's entry view (20 m, 50, 45)", {
            Camera::game(PLAYER, 90.0, 20.0, 50.0, focus_of(height), CLIENT_FOV)
        }),
    ];
    for (n, (what, other)) in others.iter().enumerate() {
        let wrong = draw(gpu, &r, other, 0.0, &format!("wrong_{n}"));
        for p in 0..2 {
            let j = judge(Side::Moonglow, &wrong[p], &camera);
            out.proof(&format!("{}, {what}", PATHS[p]), &j, "the camera is not");
            let j = judge(Side::Client, &wrong[p], &camera);
            out.proof(&format!("{}, as the client's, {what}", PATHS[p]), &j, "the camera is not");
        }
    }
    for p in 0..2 {
        let j = judge(Side::Moonglow, &pictures[p], &camera);
        out.proof(&format!("{}, the right camera", PATHS[p]), &j, passed);
    }
    let img = &pictures[1];
    // A reference painted out, and one moved.
    let (_, _, at) = REFERENCES[2];
    let gone = doctored(img, window(&camera, at), |_, _, p| p[..3].fill(60));
    out.proof("a reference painted out", &judge(Side::Moonglow, &gone, &camera), "not seen whole");
    for (by, words) in [(4u32, "the camera is not"), (1, passed)] {
        let moved = doctored(img, window(&camera, at), |x, y, p| {
            p.copy_from_slice(&img.pixel(x - by, y));
        });
        let j = judge(Side::Moonglow, &moved, &camera);
        out.proof(&format!("a reference moved {by} px"), &j, words);
    }
    // The antialiasing: four samples, and one pixel of neither color.
    for (p, img) in draw_with(gpu, &r, &camera, 0.0, "samples_4", 4).iter().enumerate() {
        for side in [Side::Client, Side::Moonglow] {
            let what = format!("{}, {side:?}'s numbers, 4 samples a pixel", PATHS[p]);
            out.proof(&what, &judge(side, img, &camera), "the antialiasing is not");
        }
    }
    let [q, _] = reference(&camera, REFERENCES[0].2);
    let on = (q[0].0 as u32, ((q[0].1 + q[3].1) / 2.0) as u32);
    let on = ((on.0 + q[3].0 as u32) / 2, on.1);
    let spot = [on.0 as f32, on.1 as f32, on.0 as f32, on.1 as f32];
    let half = doctored(img, spot, |_, _, p| p[..3].copy_from_slice(&[80, 80, 0]));
    let j = judge(Side::Client, &half, &camera);
    out.proof("one pixel of neither color by an edge", &j, "the antialiasing is not");
    // A control's cards exchanged (by their colors), and by its faces.
    let swapped = doctored(img, pair_box(&camera, PAIRS), |_, _, p| p.swap(0, 2));
    out.proof("C1's cards exchanged", &judge(Side::Moonglow, &swapped, &camera), "control C1: ?");
    let e = built(&label("_c4"), Change::C4Exchanged);
    for (p, img) in draw(gpu, &e, &camera, 0.0, "c4_exchanged").iter().enumerate() {
        let j = judge(Side::Moonglow, img, &camera);
        let what = format!("{}, C4 drawn farther first, its twin nearer first", PATHS[p]);
        out.proof(&what, &j, "control C4: the Far card first");
        out.proof(&what, &j, "control C4's twin: the Near card first");
        out.proof(&what, &j, "C4 holds against the other order");
        out.proof(&what, &j, "C4's twin holds against the other order");
    }
    // A card removed: of test 10's first pair, and of test 11's.
    for (n, name) in [(32, "without_32"), (36, "without_36")] {
        let e = built(&label(&format!("_{name}")), Change::Without(n));
        for (p, img) in draw(gpu, &e, &camera, 0.0, name).iter().enumerate() {
            if no_claim(p, n) {
                continue;
            }
            let j = judge(Side::Moonglow, img, &camera);
            let what = format!("{}, pair {n}'s farther card left out", PATHS[p]);
            out.proof(&what, &j, &format!("void (pair {n}: ?, a card is not drawn"));
        }
    }
    let east = |i: usize| {
        let b = pair_box(&camera, i);
        [b[0] + 0.5 * (b[2] - b[0]), b[1], b[2], b[3]]
    };
    let gone = doctored(img, east(PAIRS + 2), |_, _, p| p[..3].fill(60));
    out.proof(
        "C3's farther card painted out",
        &judge(Side::Moonglow, &gone, &camera),
        "control C3: ?",
    );
    // Every pair's presence: a card painted out of each makes it `?`.
    for i in 0..PAIRS + CONTROLS.len() {
        let gone = doctored(img, east(i), |_, _, p| p[..3].fill(60));
        let (read, ..) = read_pair(Side::Moonglow, &gone, &camera, i);
        if !read.as_ref().is_err_and(|e| e.contains("not drawn")) {
            failed.push(format!("pair {i}'s farther card painted out: {read:?}"));
        }
    }
    out.text += "each of the 45 pairs with its farther card painted out: ?, a card is not drawn\n";
    // Mixed pixels in the gap: in a pair of 0, some painted, and by a control.
    for (side, n) in
        [(Side::Client, 1), (Side::Client, 100), (Side::Client, 253), (Side::Moonglow, 100)]
    {
        for (what, i, words) in [
            ("pair 24", 24, "void (pair 24: can't tell"),
            ("C3", PAIRS + 2, "control C3: can't tell"),
        ] {
            let (_, was, _) = read_pair(side, img, &camera, i);
            assert_eq!(was, 0, "{what} must start with no mixed pixels");
            let mut left = n;
            let b = pair_box(&camera, i);
            // (Where both cards stand: `drawn` reads the rest.)
            let third = (b[2] - b[0]) / 3.0;
            let both = [b[0] + third + 1.0, b[1] - 4.0, b[2] - third - 2.0, b[3] + 4.0];
            let painted = doctored(img, both, |_, _, p| {
                if left > 0 && !(p[0].abs_diff(p[2]) < 45 && p[0] > p[1].saturating_add(25)) {
                    p[..3].copy_from_slice(&[150, 40, 150]);
                    left -= 1;
                }
            });
            let j = judge(side, &painted, &camera);
            out.proof(&format!("{what}, {n} mixed pixels painted, {side:?}"), &j, words);
        }
    }
    // Nothing moves: two pictures at two times, the same bytes in the boxes.
    let later = draw(gpu, &r, &camera, 7.3, "moonglow_later");
    for p in 0..2 {
        let mut d = changed(&camera, &pictures[p], &later[p]);
        d.retain(|&i| !no_claim(p, i));
        let line = format!("{}, 0 s and 7.3 s: pairs whose boxes differ: {d:?}\n", PATHS[p]);
        eprint!("{line}");
        out.text += &line;
        if !d.is_empty() {
            failed.push(line);
        }
    }
    let e = built(&label("_stock_water"), Change::StockWater);
    let a = draw(gpu, &e, &camera, 0.0, "stock_0");
    let b = draw(gpu, &e, &camera, 7.3, "stock_7");
    for p in 0..2 {
        let d = changed(&camera, &a[p], &b[p]);
        let line = format!("{}, the game's own fswater: boxes that differ: {d:?}\n", PATHS[p]);
        eprint!("{line}");
        out.text += &line;
        let water = p == 1;
        if water && (d.is_empty() || d.iter().any(|i| !(36..40).contains(i))) {
            failed.push(format!("the moving water is not told: {line}"));
        }
    }
    std::fs::write(r.dir.join("proofs.txt"), &out.text).unwrap();
    eprintln!("{}", r.dir.display());
    failed.extend(out.failed);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Row 11. With fog, the mixed-color test misses both overlaps. Without
/// fog, all four pairs tell the order. In both cases the other rows must
/// still give their original readings.
fn check_fog(j: &Judged, fog: bool) {
    assert!(j.void.is_none(), "{}", j.said());
    let t = table(TABLE);
    for (row, &test) in TESTS.iter().enumerate() {
        let line = t[&test].iter().find(|l| l.rule == observed(test)).unwrap();
        for (k, &(_, want)) in line.cells.iter().enumerate() {
            let i = 4 * row + k;
            let expected = if fog && ROW_11.contains(&i) { Order::Near } else { want };
            assert_eq!(j.pairs[i], Ok(expected), "fog {fog}, pair {i}: {}", j.said());
        }
    }
}

/// Moonglow's picture, with and without the area's fog, under both
/// judges. Only the game's shader draws the green water control.
#[test]
#[ignore]
fn see_through_fresh_fog() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    mg_testkit::gpu::hold();
    let gpu = &Gpu::headless().expect("a GPU");
    let r = built("see_through_fresh_fog", Change::No);
    let camera = camera(focus_of(player_height(&r.game).1));
    let tileset = mg_area::tileset(&r.game, r.are.root.resref("Tileset").unwrap()).ok();
    let model = mg_area::AreaModel::read(&r.game, &r.are.root, &r.git.root, tileset.as_ref());
    let area = mg_area::AreaScene::new(gpu, &r.game, &model);
    let pictures = [false, true].map(|fog| {
        // (The fog's start goes by the distance the client is told.)
        let view = mg_area::View { fog, camera: ORDER.1, ..mg_area::View::of(&model) };
        let scene = area.scene(&model, &view);
        eprintln!("fog {fog}: {:?}", scene.fog);
        [false, true].map(|on| {
            let mut r2 = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, SAMPLES);
            r2.game_shaders = on;
            let img = r2.render_image(gpu, &r.game.resman, &scene, &camera, SIZE.0, SIZE.1);
            save_png(&img, &r.dir.join(format!("fog_{fog}_{on}.png")));
            for side in [Side::Moonglow, Side::Client] {
                let j = judge(side, &img, &camera);
                eprintln!("== fog {fog}, the game's shaders {on}\n{}", j.said());
                if on {
                    check_fog(&j, fog);
                }
            }
            img
        })
    });
    assert!((0..2).all(|p| pictures[0][p].data != pictures[1][p].data));
}

/// The client's pictures (or the stand-ins', `MG_SF_SIDE=moonglow`), read
/// with the sheet's camera. Fails where the run is void.
#[test]
#[ignore]
fn see_through_fresh_judge() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name}"));
    let sheet = std::fs::read_to_string(var("MG_SF_SHEET")).unwrap();
    let log = std::fs::read_to_string(var("MG_SF_LOG")).unwrap();
    let said = |key: &str| -> f32 {
        let l = sheet.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('\t')).unwrap();
        l.parse().unwrap()
    };
    let side = if std::env::var("MG_SF_SIDE").is_ok_and(|s| s == "moonglow") {
        Side::Moonglow
    } else {
        Side::Client
    };
    let camera = camera(said("focus"));
    if let Err(void) = log_says(&log, said("appearance") as u32) {
        panic!("VERDICT VOID: {void}");
    }
    let pictures = var("MG_SF_PICTURES");
    let all: Vec<Judged> = std::env::split_paths(&pictures)
        .map(|p| {
            let j = judge(side, &common::read_png(&p), &camera);
            eprintln!("== {}\n{}", p.display(), j.said());
            j
        })
        .collect();
    assert!(all.len() == 3, "VERDICT VOID: {} pictures", all.len());
    if let Some(v) = all.iter().find_map(|j| j.void.as_ref()) {
        panic!("VERDICT VOID: {v}");
    }
    if all.iter().any(|j| j.words() != all[0].words()) {
        panic!("VERDICT VOID: the pictures don't say the same");
    }
    eprintln!("{side:?}, the run's {}", all[0].verdict());
    if let Ok(mode) = std::env::var("MG_SF_FOG") {
        assert!(matches!(mode.as_str(), "on" | "off"));
        for j in &all {
            check_fog(j, mode == "on");
        }
    }
}

/// What the client's log must say: ready, the player's appearance, and
/// where the player stands.
fn log_says(log: &str, appearance: u32) -> Result<(), String> {
    let after = |key: &str| log.lines().find_map(|l| l.split_once(key)).map(|(_, r)| r.trim());
    if after("MG_READY").is_none() {
        return Err("the log: not ready".into());
    }
    if after("MG_PLAYER ").and_then(|p| p.parse().ok()) != Some(appearance) {
        return Err(format!("the log: the player's appearance {:?}", after("MG_PLAYER ")));
    }
    let pc: Vec<f32> =
        after("MG_PC ").unwrap_or("").split_whitespace().filter_map(|v| v.parse().ok()).collect();
    if pc.len() != 3 || Vec3::new(pc[0], pc[1], pc[2]).distance(PLAYER) > 0.01 {
        return Err(format!("the log: the player at {pc:?}"));
    }
    Ok(())
}

#[test]
fn see_through_fresh_log() {
    let log = "[x] MG_PLAYER 1\n[x] MG_PC 20.000 20.000 0.000\n[x] MG_READY\n";
    assert_eq!(log_says(log, 1), Ok(()));
    for (from, to, why) in [
        ("MG_READY", "", "ready"),
        ("MG_PLAYER 1", "MG_PLAYER 6", "appearance"),
        ("MG_PLAYER 1", "", "appearance"),
        ("20.000 0.000", "20.050 0.000", "the player at"),
        ("MG_PC 20.000 20.000 0.000", "", "the player at"),
    ] {
        let e = log_says(&log.replace(from, to), 1).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
}

#[path = "replaced_materials.rs"]
mod replaced_materials;

#[path = "material_means.rs"]
mod material_means;
