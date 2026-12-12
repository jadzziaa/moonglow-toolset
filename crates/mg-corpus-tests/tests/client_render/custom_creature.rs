//! Custom creatures' rules (the deferred list's "Custom creatures from the
//! Vault and CEP") in one run of the client: a supermodel's position keys
//! scaled, a body part whose node the base lacks, a `bitmap` of more than
//! 16 characters, blank lines among a text skin's `weights`, faces of a
//! vertex no bone weighs, and the game's `c_quiver` (a stray `node` line
//! inside its nodes). Cards of one color north of the player ([`CARDS`]),
//! each judged by its pixels ([`judge`]) against what each rule draws.
//!
//! - `custom_creature_judge`, `_models`, `_module`, `_camera`, `_gate`,
//!   `_stages`, `_kept`, `_settings` and `_replay_refused` are checks of
//!   this file itself: no client, no GPU.
//! - [`custom_creature_rules_moonglow`] draws Moonglow's side (a GPU, no
//!   client, no display), each stage: `moonglow_*.png`, `looks*.png`
//!   ([`looks`]) and `verdicts.txt` in
//!   `target/test-output/client_reading_custom_creature_moonglow/`. With
//!   `MG_CLIENT_PICTURES` (a kept run's folder) it replays that run
//!   ([`replay`]): the second run's pictures are judged with the same
//!   functions, any other's are read with wrong cameras only.
//! - [`custom_creature_rules`] is the client's run, one start, only with
//!   `MG_CUSTOM_CREATURE_GO` ([`GO`]) and without `MG_CLIENT_PICTURES`.
//!   It draws the client's own entry view ([`ENTRY`]); settings whose camera
//!   part is not run 1's ([`CAMERA_SETTINGS`]) void it before a card is read.

use super::batch8d::{as_refs, project};
use super::part_textures::{box_node, flat_tga};
use super::readings::{INVISIBLE, Reading, enter, logged, moonglow_at, placeables_with};
use super::*;
use mg_gff::Struct;
use mg_module::instances::{Placement, Placing, instance};
use std::collections::BTreeSet;

/// The word that allows the client's run.
const GO: &str = "start-the-client-once";
/// The client run's scratch folder (its pictures are kept from being
/// overwritten: [`refuse`]).
const RUN: &str = "custom_creature_rules";
/// The pictures' size; every rectangle is of it.
const SIZE: (u32, u32) = (1024, 768);
/// The client's pictures, 3 s apart.
const SHOTS: usize = 52;
/// Where the player stands.
const PLAYER: Vec3 = Vec3::new(20.0, 20.0, 0.0);
/// The module's camera line (yaw, distance, pitch), as run 1's: given at
/// once, which the client does not take. So run 2 draws the client's own
/// entry view, as run 1 did; this is not the judge's camera ([`VIEW`]).
const ENTRY: (f32, f32, f32) = (90.0, 12.0, 45.0);
/// The judge's and Moonglow's camera: yaw, distance, pitch.
const VIEW: (f32, f32, f32) = (90.0, 20.0, 50.0);

/// The judge's and Moonglow's camera, at 45 degrees and 1.25 m up: it fits the
/// client's entry view in run 1. Nothing in the module asks for it; that run 2
/// draws the entry view alike is what [`gate`] tests.
fn camera() -> Camera {
    Camera::game(PLAYER, VIEW.0, VIEW.1, VIEW.2, 1.25, 45.0)
}

/// The `[camera]` part of the settings file as run 1's client left it.
const CAMERA_SETTINGS: [&str; 11] = [
    "[camera]",
    "\tdialog-zoom = true",
    "\tedge-turning = true",
    "\tmode = 1",
    "\tturn-speed-multiplier = 1.0000000000000000",
    "\tzoom-speed-multiplier = 3.0000000000000000",
    "\t[camera.limits]",
    "\t\tmax-dist = 25.000000000000000",
    "\t\tmax-pitch = 89.000000000000000",
    "\t\tmin-dist = 1.0000000000000000",
    "\t\tmin-pitch = 1.0000000000000000",
];

// FIGURES-6: the numbers measured off the projection, by calculation and from
// no picture: row 31's 188 (Lens::ground); MOVED; the quivers' boxes (shapes,
// made_up) and their counts (custom_creature_module); the three rectangles at
// the end of custom_creature_models; S1's place.

// ---------------------------------------------------------------------------
// The cards.

/// What a card is made of.
#[derive(Clone, Copy)]
enum Kind {
    /// A creature of one model.
    Whole(&'static str),
    /// A creature of parts: its race's letter, and whether it wears a
    /// pelvis, a chest and a head.
    Parts(&'static str, [bool; 3]),
    /// A placeable of a model.
    Placeable(&'static str),
}

struct Card {
    name: &'static str,
    /// The stage it is made in (5: the stock quivers).
    stage: usize,
    kind: Kind,
    at: [f32; 2],
}

const fn card(name: &'static str, stage: usize, kind: Kind, at: [f32; 2]) -> Card {
    Card { name, stage, kind, at }
}

use Kind::{Parts, Placeable, Whole};

/// Every card, in the order made: a stage's sentinel (magenta) last.
static CARDS: [Card; 25] = [
    card("C0", 1, Whole("mgc_s0"), [13.0, 23.0]),
    card("A1", 1, Whole("mgc_s2"), [15.0, 23.0]),
    card("P6", 1, Placeable("mgc_p2"), [17.0, 23.0]),
    card("A2", 1, Parts("X", [false, true, false]), [19.0, 23.0]),
    card("T16", 1, Placeable("mgc_t16"), [21.0, 23.0]),
    card("T17", 1, Placeable("mgc_t17"), [23.0, 23.0]),
    card("T20", 1, Placeable("mgc_t20"), [25.0, 23.0]),
    card("TN", 1, Placeable("mgc_tn"), [27.0, 23.0]),
    card("PC", 1, Parts("Q", [true; 3]), [15.0, 27.0]),
    card("BC", 1, Whole("mgc_k0"), [13.0, 31.0]),
    card("SP", 2, Whole("mgc_k1"), [15.0, 31.0]),
    card("EM", 2, Whole("mgc_k2"), [17.0, 31.0]),
    card("WS", 2, Whole("mgc_k3"), [19.0, 31.0]),
    card("WE", 2, Whole("mgc_k4"), [21.0, 31.0]),
    card("LS", 2, Whole("mgc_k5"), [23.0, 31.0]),
    card("LE", 2, Whole("mgc_k6"), [25.0, 31.0]),
    card("MX", 2, Whole("mgc_k7"), [11.0, 31.0]),
    card("S1", 2, Placeable("mgc_mag"), [12.9, 27.0]),
    card("PM", 3, Parts("W", [true; 3]), [19.0, 27.0]),
    card("S2", 3, Placeable("mgc_mag"), [17.0, 27.0]),
    card("PH", 4, Parts("Y", [true; 3]), [17.5, 19.0]),
    card("S3", 4, Placeable("mgc_mag"), [21.0, 27.0]),
    card("QE", 5, Placeable("c_quiver_empty"), [13.0, 19.0]),
    card("QF", 5, Placeable("c_quiver"), [15.0, 19.0]),
    card("S4", 5, Placeable("mgc_mag"), [20.0, 19.0]),
];

fn find(name: &str) -> &'static Card {
    CARDS.iter().find(|c| c.name == name).unwrap()
}

impl Card {
    /// The card's blueprint's name and its tag.
    fn resref(&self) -> String {
        format!("mgc_u_{}", self.name.to_ascii_lowercase())
    }

    /// Where it stands, and its scale: the quivers 0.6 m up, twice as big.
    fn stands(&self) -> ([f32; 3], f32) {
        let quiver = self.name.starts_with('Q');
        let [x, y] = self.at;
        ([x, y, if quiver { 0.6 } else { 0.0 }], if quiver { 2.0 } else { 1.0 })
    }
}

/// What Moonglow is to draw of each card, written before it was drawn. (MX
/// is made, and not judged in run 2: rule 4c stays open.)
const MOONGLOW: [(&str, &str); 26] = [
    ("C0", "in place"),
    ("C0 base", "seen"),
    ("A1 base", "seen"),
    ("A1", "R0"),
    ("A2", "R0"),
    ("P6", "in place"),
    ("T16", "green"),
    ("T17", "green"),
    ("T20", "green"),
    ("TN", "as TN"),
    ("PC", "in place"),
    ("BC", "low HIGH low"),
    ("SP", "low gone HIGH"),
    ("EM", "low gone HIGH"),
    ("WS", "low HIGH low"),
    ("WE", "low HIGH low"),
    ("LS", "HIGH low low"),
    ("LE", "HIGH low low"),
    ("PM", "R0"),
    ("PH", "R0"),
    ("S1", "seen"),
    ("S2", "seen"),
    ("S3", "seen"),
    ("S4", "seen"),
    ("QE", "in place"),
    ("QF", "gone"),
];

/// What Moonglow draws since 2026-12-01, where it is not [`MOONGLOW`]'s:
/// rule E among a skin's weights and the quiver's meshes (the owner's
/// rulings for 5.12.0, after the client's run). The table above stays as it
/// was written before it was drawn.
const MOONGLOW_SINCE_2026_12_01: [(&str, &str); 4] =
    [("EM", "low HIGH low"), ("WS", "low gone HIGH"), ("LS", "gone HIGH low"), ("QF", "E")];

/// What Moonglow is to draw of a line now: [`MOONGLOW_SINCE_2026_12_01`]'s,
/// [`MOONGLOW`]'s where that has none.
fn expected_now(line: &str, then: &'static str) -> &'static str {
    let since = MOONGLOW_SINCE_2026_12_01.iter().find(|(l, _)| *l == line);
    since.map_or(then, |(_, v)| v)
}

/// The skins' cards, and what each rule draws of them (red, green and blue
/// quads): Moonglow's, the specification's E28, every blank line spacing,
/// every blank line a vertex.
const RULES: [char; 4] = ['M', 'E', 'K', 'V'];
const SKINS: [(&str, [&str; 4]); 6] = [
    ("SP", ["low gone HIGH", "low gone HIGH", "low HIGH low", "low gone HIGH"]),
    ("EM", ["low gone HIGH", "low HIGH low", "low HIGH low", "low gone HIGH"]),
    ("WS", ["low HIGH low", "low gone HIGH", "low HIGH low", "low gone HIGH"]),
    ("WE", ["low HIGH low", "low HIGH low", "low HIGH low", "low gone HIGH"]),
    ("LS", ["HIGH low low", "gone HIGH low", "HIGH low low", "gone HIGH low"]),
    ("LE", ["HIGH low low", "HIGH low low", "HIGH low low", "gone HIGH low"]),
];

/// Where each rule of the position keys puts `mover`'s foot (x, z):
/// Moonglow's first.
const FEET: [(&str, [f32; 2]); 8] = [
    ("R0", [0.75, 1.8]),
    ("D", [1.35, 0.8]),
    ("D'", [0.80, 0.7]),
    ("Z", [0.25, 1.8]),
    ("own link", [0.50, 1.2]),
    ("owner too", [0.15, 0.36]),
    ("without own", [0.375, 0.9]),
    ("none", [0.25, 0.6]),
];

/// The part skeletons' nodes (x, z).
const PELVIS: [f32; 2] = [0.5, 1.0];
const CHEST: [f32; 2] = [-0.5, 1.2];
const HEAD: [f32; 2] = [-0.5, 1.8];
const ROOTS: [(&str, [f32; 2]); 3] =
    [("root", [0.0, 0.0]), ("rootdummy", [0.0, 0.6]), ("torso_g", CHEST)];

// ---------------------------------------------------------------------------
// The models (text: the client reads it itself).

/// A card `w` × `h` with its west foot at `at`, its faces both ways.
fn quad(node: &str, parent: &str, at: [f32; 3], (w, h): (f32, f32), bitmap: &str) -> String {
    let [x, y, z] = at;
    format!(
        "node trimesh {node}\n  parent {parent}\n  position {x} {y} {z}\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {bitmap}\n  \
         render 1\n  shadow 0\n  verts 4\n    0 0 0\n    {w} 0 0\n    0 0 {h}\n    {w} 0 {h}\n  \
         tverts 4\n    0 0 0\n    1 0 0\n    0 1 0\n    1 1 0\n  faces 4\n    0 1 3 1 0 1 3 0\n    \
         0 3 2 1 0 3 2 0\n    0 3 1 1 0 3 1 0\n    0 2 3 1 0 2 3 0\nendnode\n"
    )
}

pub(super) fn dummy(node: &str, parent: &str, at: [f32; 3]) -> String {
    let [x, y, z] = at;
    format!("node dummy {node}\n  parent {parent}\n  position {x} {y} {z}\nendnode\n")
}

/// An animation holding its nodes still: each (type, name, parent, the
/// place it is keyed at both ends).
pub(super) fn held(
    anim: &str,
    root: &str,
    nodes: &[(&str, &str, &str, Option<[f32; 3]>)],
) -> String {
    let mut s = format!(
        "newanim {anim} {root}\n  length 1\n  transtime 0\n  animroot {root}\n\
         node dummy {root}\n  parent NULL\nendnode\n"
    );
    for (kind, node, parent, key) in nodes {
        s += &format!("node {kind} {node}\n  parent {parent}\n");
        if let Some([x, y, z]) = key {
            s += &format!("  positionkey 2\n    0 {x} {y} {z}\n    1 {x} {y} {z}\n");
        }
        s += "endnode\n";
    }
    s + &format!("doneanim {anim} {root}\n")
}

/// A model on `sup` (`NULL`: none).
pub(super) fn model(
    name: &str,
    sup: &str,
    scale: f32,
    nodes: &[String],
    anims: &[String],
) -> String {
    super::part_emitters::model_with(name, nodes, anims)
        .replace(&format!("setsupermodel {name} NULL"), &format!("setsupermodel {name} {sup}"))
        .replace("setanimationscale 1", &format!("setanimationscale {scale}"))
}

/// The idles: what a creature of one model and one of parts stand in.
pub(super) const IDLES: [&str; 2] = ["cpause1", "pause1"];

/// The blue card beside a chain's `mover`: its west foot and its height
/// (the placeables' where batch 6's stood, which is out of A1's search box).
type Base = (f32, f32);
const BASE: Base = (-0.6, 0.2);
const PLACEABLE_BASE: Base = (-0.25, 0.3);

/// A link of a chain of cards: `base` and `mover` (`at` and, where the link
/// owns the animations `anims`, held at `key`).
fn cards_link(
    (name, sup, scale): (&str, &str, f32),
    (bitmap, base): (&str, Base),
    (at, key): ([f32; 3], [f32; 3]),
    anims: &[&str],
) -> String {
    let nodes = [
        quad("base", name, [base.0, 0.0, 0.0], (0.2, base.1), "mgc_blue"),
        quad("mover", name, at, (0.3, 0.3), bitmap),
    ];
    let keyed = [("trimesh", "base", name, None), ("trimesh", "mover", name, Some(key))];
    let anims: Vec<String> = anims.iter().map(|a| held(a, name, &keyed)).collect();
    model(name, sup, scale, &nodes, &anims)
}

/// A skeleton of dummies (node, parent, place), held at `keys` by its own
/// idles where it has any.
fn skeleton(
    (name, sup, scale): (&str, &str, f32),
    nodes: &[(&str, &str, [f32; 3])],
    keys: Option<&[[f32; 3]]>,
) -> String {
    let bodies: Vec<String> = nodes.iter().map(|(n, p, at)| dummy(n, p, *at)).collect();
    let anims: Vec<String> = keys.map_or(Vec::new(), |keys| {
        let keyed: Vec<_> =
            nodes.iter().zip(keys).map(|((n, p, _), k)| ("dummy", *n, *p, Some(*k))).collect();
        IDLES.iter().map(|a| held(a, name, &keyed)).collect()
    });
    model(name, sup, scale, &bodies, &anims)
}

/// The `weights` rows of a skin's card, a letter four lines (`A`: bone
/// `ba`, `B`: bone `bb`, `S`: spaces, `E`: nothing).
fn rows(letters: &str) -> Vec<&'static str> {
    let line = |c| match c {
        'A' => "    ba 1",
        'B' => "    bb 1",
        'S' => "    ",
        _ => "",
    };
    letters.chars().flat_map(|c| [line(c); 4]).collect()
}

/// The skins' rows, `mgc_k0` to `mgc_k6` (`mgc_k7`, MX: [`skin_model`]).
const ROWS: [&str; 7] = ["ABAA", "ASBA", "AEBA", "ASBAA", "AEBAA", "SBAA", "EBAA"];

/// A creature of a skin of its own bones `ba` and `bb`, `bb` raised 0.6 m
/// by its idles. The `weights` are the node's last list; the lines after
/// them name a property both readers know.
fn skin_model(name: &str, k: usize) -> String {
    let mut verts: Vec<String> = Vec::new();
    let mut faces: Vec<String> = Vec::new();
    let (quads, mixed) = if k == 7 { (1, true) } else { (3, false) };
    for q in 0..4usize {
        let x = -0.7 + 0.5 * q as f32;
        let (x0, x1, z0, z1) = if mixed { (-0.4, 0.4, 0.2, 1.0) } else { (x, x + 0.4, 0.2, 0.6) };
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
            verts.push(format!("    {x:.1} 0 {z:.1}"));
        }
        if q < quads {
            for t in [[0, 1, 3], [0, 3, 2], [0, 3, 1], [0, 2, 3]] {
                let [a, b, c] = t.map(|v| q * 4 + v);
                faces.push(format!("    {a} {b} {c} 1 {a} {b} {c} 0"));
            }
        }
    }
    let tverts: Vec<String> =
        (0..16).map(|v| format!("    {} 0.5 0", ((v / 4) as f32 + 0.5) / 4.0)).collect();
    let weights = if mixed {
        let mut w = vec!["    ba 1"; 16];
        w[1] = "    ";
        w
    } else {
        rows(ROWS[k])
    };
    let hide = format!(
        "node skin hide\n  parent {name}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap mgc_rgb\n  \
         render 1\n  shadow 0\n  verts 16\n{}\n  tverts 16\n{}\n  faces {}\n{}\n  weights 16\n\
         {}\n{}endnode\n",
        verts.join("\n"),
        tverts.join("\n"),
        faces.len(),
        faces.join("\n"),
        weights.join("\n"),
        "  shininess 1\n".repeat(4)
    );
    let nodes = [dummy("ba", name, [0.0; 3]), dummy("bb", name, [0.0; 3]), hide];
    let keyed = [
        ("dummy", "ba", name, Some([0.0; 3])),
        ("dummy", "bb", name, Some([0.0, 0.0, 0.6])),
        ("dummy", "hide", name, None),
    ];
    model(name, "NULL", 1.0, &nodes, &IDLES.map(|a| held(a, name, &keyed)))
}

/// The override's models and textures.
fn authored() -> Vec<(String, Vec<u8>)> {
    let mut models: Vec<(String, String)> = Vec::new();
    let mut add = |name: &str, text: String| models.push((name.to_string(), text));
    // Rule 1: the chains of cards, and a skeleton's.
    let (at, key) = ([-0.3, 0.0, 0.5], [0.25, 0.0, 0.6]);
    add("mgc_s0", cards_link(("mgc_s0", "NULL", 0.2), ("mgc_green", BASE), (at, key), &IDLES));
    add("mgc_s1", cards_link(("mgc_s1", "mgc_s0", 1.5), ("mgc_green", BASE), (at, key), &[]));
    add("mgc_s2", cards_link(("mgc_s2", "mgc_s1", 2.0), ("mgc_green", BASE), (at, key), &[]));
    let (at, key) = ([0.0; 3], [0.0, 0.0, 0.3]);
    add(
        "mgc_p0",
        cards_link(("mgc_p0", "NULL", 1.0), ("mgc_red", PLACEABLE_BASE), (at, key), &["default"]),
    );
    add(
        "mgc_p1",
        cards_link(("mgc_p1", "mgc_p0", 3.0), ("mgc_red", PLACEABLE_BASE), (at, key), &[]),
    );
    add(
        "mgc_p2",
        cards_link(("mgc_p2", "mgc_p1", 2.0), ("mgc_red", PLACEABLE_BASE), (at, key), &[]),
    );
    for (name, sup, scale, owns) in [
        ("mgc_x0", "NULL", 0.2, true),
        ("mgc_x1", "mgc_x0", 1.5, false),
        ("pmx0", "mgc_x1", 2.0, false),
    ] {
        let nodes = [("rootdummy", name, [0.0; 3]), ("torso_g", "rootdummy", [-0.3, 0.0, 0.5])];
        let keys = [[0.0; 3], [0.25, 0.0, 0.6]];
        add(name, skeleton((name, sup, scale), &nodes, owns.then_some(&keys[..])));
    }
    let chest = "pmx0_chest231";
    let square = quad(&format!("{chest}_g"), chest, [0.0; 3], (0.3, 0.3), "mgc_green");
    add(chest, model(chest, "NULL", 1.0, &[square], &[]));
    // Rule 2: skeletons that lack a node.
    for (name, lacks) in [("pmq0", ""), ("pmw0", "pelvis_g"), ("pmy0", "head_g")] {
        let nodes: Vec<_> = [
            ("rootdummy", name, [0.0, 0.0, 0.6]),
            ("torso_g", "rootdummy", [-0.5, 0.0, 0.6]),
            ("pelvis_g", "rootdummy", [0.5, 0.0, 0.4]),
            ("head_g", "torso_g", [0.0, 0.0, 0.6]),
        ]
        .into_iter()
        .filter(|(n, ..)| *n != lacks)
        .collect();
        let keys: Vec<[f32; 3]> = nodes.iter().map(|n| n.2).collect();
        add(name, skeleton((name, "NULL", 1.0), &nodes, Some(&keys)));
        // (The part that may lack its node is red, and the biggest.)
        let (pelvis, head) =
            if name == "pmy0" { ("mgc_green", "mgc_red") } else { ("mgc_red", "mgc_green") };
        let big = |bitmap| if bitmap == "mgc_red" { 0.17 } else { 0.12 };
        for (part, bitmap, h) in
            [("chest", "mgc_blue", 0.12), ("pelvis", pelvis, 0.17), ("head", head, big(head))]
        {
            let part = format!("{name}_{part}231");
            let cube = box_node(&part, &format!("{part}_g"), bitmap, [-h; 3], [h; 3]);
            add(&part, model(&part, "NULL", 1.0, &[cube], &[]));
        }
    }
    // Rule 3: bitmaps of 16, 17 and 20 characters, and one that is missing.
    for (name, bitmap) in [
        ("mgc_t16", "mgcutabcdefghijk"),
        ("mgc_t17", "mgcutabcdefghijkw"),
        ("mgc_t20", "mgcutabcdefghijkwxyz"),
        ("mgc_tn", "mgc_absent"),
        ("mgc_mag", "mgc_mag"),
    ] {
        let one = quad("card", name, [-0.3, 0.0, 0.0], (0.6, 0.6), bitmap);
        add(name, model(name, "NULL", 1.0, &[one], &[]));
    }
    // Rule 4: the skins.
    for k in 0..8 {
        let name = format!("mgc_k{k}");
        add(&name, skin_model(&name, k));
    }
    let mut files: Vec<(String, Vec<u8>)> =
        models.into_iter().map(|(n, t)| (format!("{n}.mdl"), t.into_bytes())).collect();
    for (name, rgb) in [
        ("mgc_red", [255, 0, 0]),
        ("mgc_green", [0, 255, 0]),
        ("mgc_blue", [0, 0, 255]),
        ("mgc_mag", [255, 0, 255]),
        ("mgcutabcdefghijk", [0, 255, 0]),
        ("mgcutabcdefghij", [255, 0, 0]),
        ("gcutabcdefghijkw", [0, 0, 255]),
        ("tabcdefghijkwxyz", [0, 0, 255]),
        // (Ours in the place of the stock texture, so that the quivers are
        // told from the ground; their models are the install's.)
        ("c_quiver", [0, 255, 0]),
    ] {
        files.push((format!("{name}.tga"), flat_tga(8, 8, rgb)));
    }
    // (Four columns of 16: red, green, blue, white.)
    let mut columns = flat_tga(64, 16, [255; 3]);
    for (i, p) in columns[18..].chunks_mut(3).enumerate() {
        p.copy_from_slice(&[[0, 0, 255], [0, 255, 0], [255, 0, 0], [255; 3]][i % 64 / 16]);
    }
    files.push(("mgc_rgb.tga".into(), columns));
    files
}

// ---------------------------------------------------------------------------
// The module.

/// The module with stage 1 in its area, every card's blueprint in it, and
/// the area's GITs for Moonglow: each stage's, all before it in it.
struct Built {
    r: Reading,
    stages: [Gff; 5],
    /// The area with none of our objects.
    bare: Gff,
}

fn build(name: &str) -> Built {
    let root = mg_testkit::nwn_root().expect("the game (NWN_ROOT)");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut files = authored();
    // The rows of appearance.2da (the badger's and the human's copied) and
    // of placeables.2da.
    let (mut looks, mut models) = (Vec::new(), Vec::new());
    for c in &CARDS {
        match c.kind {
            Whole(m) => looks.push((8, m)),
            Parts(race, _) => looks.push((6, race)),
            Placeable(m) if !models.contains(&(m, 0u8)) => models.push((m, 0)),
            Placeable(_) => {}
        }
    }
    let changes: Vec<_> =
        looks.iter().map(|(_, m)| [("RACE", *m), ("HEAD_NAME", "****")]).collect();
    let new_rows: Vec<_> = looks.iter().zip(&changes).map(|((r, _), c)| (*r, &c[..])).collect();
    let (appearance, first_look) = super::part_emitters::appearance_with(&base, &new_rows);
    let (placeables, first_model) = placeables_with(&base, &models);
    files.push(("appearance.2da".into(), appearance.into_bytes()));
    files.push(("placeables.2da".into(), placeables.into_bytes()));
    let light = Lighting { ambient: 0xFFFFFF, diffuse: 0, main_light: 0, only_tile: None };
    let mut r = Reading::new(name, "tcn01", light, &as_refs(&files));
    for f in std::fs::read_dir(r.dir.join("user/override")).unwrap() {
        let f = f.unwrap().file_name().to_string_lossy().to_ascii_lowercase();
        assert!(!(f.starts_with("c_quiver") && f.ends_with(".mdl")), "a copy of the stock model");
    }
    let bare = r.git.clone();
    let mut stages = [1, 2, 3, 4, 5].map(|_| bare.clone());
    for c in &CARDS {
        let (mut bp, restype) = match c.kind {
            Placeable(m) => {
                let row = first_model + models.iter().position(|(n, _)| *n == m).unwrap() as u32;
                (placeable(&r.game, row), ResType::UTP)
            }
            Whole(m) | Parts(m, _) => {
                let row = first_look + looks.iter().position(|(_, n)| *n == m).unwrap() as u32;
                let worn = if let Parts(_, worn) = c.kind { worn } else { [false; 3] };
                (creature(&r.game, row, worn), ResType::UTC)
            }
        };
        let resref = ResRef::from_str(&c.resref()).unwrap();
        bp.root.set("Tag", Value::String(c.resref().into_bytes()));
        bp.root.set("TemplateResRef", Value::resref(resref));
        r.m.set_gff(ResKey::new(resref, restype), &bp).unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game: &r.game, item: &none };
        let (position, scale) = c.stands();
        // (Not turned: a creature facing north.)
        let at = Placement { position, rotation: 0.0 };
        let mut s = instance(&placing, restype, &bp.root, at, &[]).unwrap();
        if scale != 1.0 {
            let e = super::batch2::transform_entry(0, scale, 0.0);
            s.set("VisTransformList", Value::List(vec![e]));
        }
        let list = if restype == ResType::UTP { "Placeable List" } else { "Creature List" };
        let push = |git: &mut Gff| {
            let mut l = git.root.list(list).map(<[_]>::to_vec).unwrap_or_default();
            l.push(s.clone());
            git.root.set(list, Value::List(l));
        };
        stages[c.stage - 1..].iter_mut().for_each(push);
        if c.stage == 1 {
            push(&mut r.git);
        }
    }
    Built { r, stages, bare }
}

/// A placeable's blueprint: the armoire's, of another appearance.
fn placeable(game: &GameData, row: u32) -> Gff {
    let mut bp = Gff::read(&game.resman.get_named("plc_armoire", ResType::UTP).unwrap()).unwrap();
    bp.root.set("Appearance", Value::Dword(row));
    bp.root.set("Static", Value::Byte(0));
    bp
}

/// A creature's blueprint: the commoner's without scripts, items or parts
/// but those `worn` (the pelvis, the chest and the head, each number 231).
pub(super) fn creature(game: &GameData, row: u32, worn: [bool; 3]) -> Gff {
    let mut bp = Gff::read(&game.resman.get_named("nw_commale", ResType::UTC).unwrap()).unwrap();
    let look =
        mg_preview::CreatureLook { head: 0, body: 0, ..mg_preview::CreatureLook::new(row as u16) };
    let parts = ["BodyPart_Pelvis", "BodyPart_Torso", "Appearance_Head"];
    for f in look.to_utc().fields {
        let label = f.label.to_string_lossy();
        bp.root.set(&label, f.value);
        if label.contains("Part_") || label == "Appearance_Head" {
            let worn = parts.iter().position(|p| *p == label).is_some_and(|i| worn[i]);
            let n = if worn { 231 } else { 0 };
            bp.root.set(&label, Value::Byte(n));
            bp.root.set(&mg_rules::items::wide_label(&label), Value::Word(n.into()));
        }
    }
    assert!(parts.iter().all(|p| bp.root.contains(p)), "the parts' fields");
    bp.root.set("Race", Value::Byte(6));
    bp.root.set("Equip_ItemList", Value::List(Vec::new()));
    bp.root.set("ItemList", Value::List(Vec::new()));
    let scripts: Vec<String> = (bp.root.fields.iter().map(|f| f.label.to_string_lossy()))
        .filter(|l| l.starts_with("Script"))
        .collect();
    for label in scripts {
        bp.root.set(&label, Value::resref(ResRef::EMPTY));
    }
    bp
}

/// The entry script: each stage's objects made, the most harmless first,
/// its sentinel six seconds after; what is made said in the log, with where
/// it stands.
fn script() -> String {
    let mut functions = String::from(
        "void Say(string tag)\n{\n    object o = GetObjectByTag(tag);\n    \
         vector v = GetPosition(o);\n    WriteTimestampedLogEntry(\"MG_OBJ \" + tag + \" \" + \
         IntToString(GetIsObjectValid(o)) + \" \" + FloatToString(v.x, 0, 3) + \" \" + \
         FloatToString(v.y, 0, 3) + \" \" + FloatToString(v.z, 0, 3));\n}\n\
         void Make(int type, string res, float x, float y, float z, float scale)\n{\n    \
         object o = CreateObject(type, res, Location(GetFirstArea(), Vector(x, y, z), 90.0), \
         FALSE, res);\n    if (scale != 1.0) SetObjectVisualTransform(o, \
         OBJECT_VISUAL_TRANSFORM_SCALE, scale);\n    DelayCommand(3.0, Say(res));\n}\n",
    );
    let is_sentinel = |c: &Card| c.name.starts_with('S') && c.name != "SP";
    let mut body = String::from(INVISIBLE);
    let mut stage = |name: &str, at: f32, cards: &[&Card]| {
        functions += &format!(
            "void Stage{name}()\n{{\n    WriteTimestampedLogEntry(\"MG_STAGE {name}\");\n"
        );
        for c in cards {
            let kind = if matches!(c.kind, Placeable(_)) { "PLACEABLE" } else { "CREATURE" };
            let ([x, y, z], scale) = c.stands();
            functions += &format!(
                "    Make(OBJECT_TYPE_{kind}, \"{}\", {x:.1}, {y:.1}, {z:.1}, {scale:.1});\n",
                c.resref()
            );
        }
        functions += "}\n";
        body += &format!("\n    DelayCommand({at:.1}, Stage{name}());");
    };
    let of = |n: usize, sentinel: bool| -> Vec<&Card> {
        CARDS.iter().filter(|c| c.stage == n && is_sentinel(c) == sentinel).collect()
    };
    for (n, at) in [(2, 35.0), (3, 65.0), (4, 95.0)] {
        stage(&n.to_string(), at, &of(n, false));
        stage(&format!("{n}s"), at + 6.0, &of(n, true));
    }
    // (The stock quivers, the well-formed one first: should the other end
    // the client, all else is in the pictures.)
    stage("5a", 125.0, &[find("QE")]);
    stage("5b", 135.0, &[find("QF")]);
    stage("5s", 141.0, &[find("S4")]);
    for c in CARDS.iter().filter(|c| c.stage == 1) {
        body += &format!("\n    DelayCommand(3.5, Say(\"{}\"));", c.resref());
    }
    body += "\n    DelayCommand(3.5, WriteTimestampedLogEntry(\"MG_VERSION \" + \
             IntToString(GetPlayerBuildVersionMajor(pc)) + \".\" + \
             IntToString(GetPlayerBuildVersionMinor(pc)) + \"-\" + \
             IntToString(GetPlayerBuildVersionPostfix(pc))));";
    format!("{functions}{}", enter(&logged(&body), ENTRY))
}

/// Whether the settings file a run's client left has run 1's camera part
/// ([`CAMERA_SETTINGS`]), to the letter: from the line `[camera]` up to the
/// next table of the first level, and no second one.
fn settings_alike(dir: &Path) -> bool {
    let text = std::fs::read_to_string(dir.join("user/settings.tml")).unwrap_or_default();
    let lines: Vec<&str> = text.split_terminator('\n').collect();
    let starts: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == "[camera]").collect();
    let [start] = starts[..] else { return false };
    let more = lines[start + 1..].iter().take_while(|l| !l.starts_with('[')).count();
    lines[start..=start + more] == CAMERA_SETTINGS
}

// ---------------------------------------------------------------------------
// The judge: where things stand in a picture, and what is there.

/// Pixels, left and top inclusive, right and bottom not.
type Rect = [i32; 4];

/// A camera, and its picture moved by some pixels. Only the gate takes one
/// as an argument; whatever reads a card has [`camera`].
struct Lens {
    camera: Camera,
    shift: [f32; 2],
}

impl Lens {
    fn ours() -> Lens {
        Lens { camera: camera(), shift: [0.0; 2] }
    }

    fn screen(&self, x: f32, y: f32, z: f32) -> [f32; 2] {
        let (px, py) = project(&self.camera, Vec3::new(x, y, z), SIZE.0, SIZE.1);
        [px + self.shift[0], py + self.shift[1]]
    }

    fn rect(&self, at: [f32; 2], x: [f32; 2], z: [f32; 2]) -> Rect {
        let a = self.screen(at[0] + x[0], at[1], z[1]);
        let b = self.screen(at[0] + x[1], at[1], z[0]);
        [a[0], a[1], b[0], b[1]].map(|v| v.round() as i32)
    }

    /// [`ground`], seen by this camera.
    fn ground(&self, at: [f32; 2], east: f32) -> Rect {
        let top = match at[1] as i32 {
            23 => 2.2,
            27 => 2.05,
            _ if at == find("PH").at => 2.05,
            _ => 1.4,
        };
        let [l, _, r, _] = self.rect(at, [-1.0, east], [0.0, 0.0]);
        let row = |z| self.screen(at[0], at[1], z)[1].round() as i32;
        [l, row(top), r, if at[1] == 31.0 { 188 } else { row(-0.2) }]
    }
}

fn screen(x: f32, y: f32, z: f32) -> [f32; 2] {
    Lens::ours().screen(x, y, z)
}

/// The rectangle of an upright card: `x` and `z` from the card's place.
fn rect(at: [f32; 2], x: [f32; 2], z: [f32; 2]) -> Rect {
    Lens::ours().rect(at, x, z)
}

fn grown([l, t, r, b]: Rect, by: i32) -> Rect {
    [l - by, t - by, r + by, b + by]
}

/// A card's own ground: its row's band, from 1 m west of it to `east` m
/// east. (Row 31's ends above the head of row 27's creature.)
fn ground(at: [f32; 2], east: f32) -> Rect {
    Lens::ours().ground(at, east)
}

/// How far east of its place a rule 1 card is looked for: to the east edge
/// of `D`'s square. (The design's 1 m leaves `D` outside its own card's
/// column; T16, the next green thing, begins at 1.7 m.)
const EAST: f32 = 1.65;

/// Whether a pixel is of a color: the only channel above both others by
/// more than 25; magenta, red and blue each 25 over green.
fn is(p: [u8; 4], color: char) -> bool {
    let [r, g, b] = [p[0], p[1], p[2]].map(i32::from);
    match color {
        'R' => r - g > 25 && r - b > 25,
        'G' => g - r > 25 && g - b > 25,
        'B' => b - r > 25 && b - g > 25,
        _ => r - g > 25 && b - g > 25,
    }
}

fn pixels([l, t, r, b]: Rect) -> impl Iterator<Item = (u32, u32)> {
    let (x0, y0) = (l.max(0) as u32, t.max(0) as u32);
    let (x1, y1) = (r.clamp(0, SIZE.0 as i32) as u32, b.clamp(0, SIZE.1 as i32) as u32);
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x, y)))
}

fn count(img: &Rgba, rect: Rect, color: char) -> usize {
    pixels(rect).filter(|&(x, y)| is(img.pixel(x, y), color)).count()
}

/// The part of a rectangle, shrunk 2 px a side, that is of a color.
fn part(img: &Rgba, rect: Rect, color: char) -> f32 {
    let inner = grown(rect, -2);
    count(img, inner, color) as f32 / pixels(inner).count().max(1) as f32
}

const SEEN: f32 = 0.6;
const GONE: f32 = 0.05;

/// Seen, gone, or (between) neither.
fn presence(part: f32) -> Option<bool> {
    if part >= SEEN {
        Some(true)
    } else if part <= GONE {
        Some(false)
    } else {
        None
    }
}

/// A color's pixels in `rect`, how many and their middle.
fn middle(img: &Rgba, rect: Rect, color: char) -> (usize, [f32; 2]) {
    middle_of(pixels(rect).filter(|&(x, y)| is(img.pixel(x, y), color)))
}

fn middle_of(points: impl Iterator<Item = (u32, u32)>) -> (usize, [f32; 2]) {
    let (mut n, mut sum) = (0usize, [0f32; 2]);
    for (x, y) in points {
        n += 1;
        sum = [sum[0] + x as f32 + 0.5, sum[1] + y as f32 + 0.5];
    }
    (n, sum.map(|s| s / n.max(1) as f32))
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The least pixels of a color whose middle is a place.
const ENOUGH: usize = 40;

type Said = (String, String);

fn said(verdict: &str, numbers: String) -> Said {
    (verdict.into(), numbers)
}

/// The middle of `mover`'s square on screen, its foot at `foot`.
fn square([x, z]: [f32; 2], at: [f32; 2]) -> [f32; 2] {
    screen(at[0] + x + 0.15, at[1], z + 0.15)
}

/// Rule 1's card: the one rule whose place the green square is at. A rival
/// is read by its own 6 px only, and a place within 6 px of two of them is
/// neither's (`owner too` and `none` are 8.4 px apart in A1, 8.8 in A2;
/// figures-6, section 10).
fn chain(img: &Rgba, at: [f32; 2]) -> Said {
    let (n, m) = middle(img, ground(at, EAST), 'G');
    let off: Vec<f32> = FEET.iter().map(|(_, f)| far(m, square(*f, at))).collect();
    let near: Vec<usize> = (1..FEET.len()).filter(|&i| off[i] <= 6.0).collect();
    let verdict = if n < ENOUGH {
        "?"
    } else if off[0] <= 6.0 {
        FEET[0].0
    } else if off[0] > 10.0 && near.len() == 1 {
        FEET[near[0]].0
    } else {
        "?"
    };
    said(verdict, format!("{n} green px at ({:.1}, {:.1}), {:.1} px from R0's", m[0], m[1], off[0]))
}

/// A ruler: the square of `color` at `foot`, within 4 px.
fn ruler(img: &Rgba, at: [f32; 2], foot: [f32; 2], color: char) -> Said {
    let r = rect(at, [foot[0], foot[0] + 0.3], [foot[1], foot[1] + 0.3]);
    let (n, m) = middle(img, ground(at, 1.0), color);
    let (off, p) = (far(m, square(foot, at)), part(img, r, color));
    let ok = n >= ENOUGH && off <= 4.0 && p >= SEEN;
    said(
        if ok { "in place" } else { "?" },
        format!(
            "{n} px at ({:.1}, {:.1}), {off:.1} px off, {:.0}% of its place",
            m[0],
            m[1],
            p * 100.0
        ),
    )
}

/// Whether a rectangle is seen in a color.
fn there(img: &Rgba, r: Rect, color: char) -> Said {
    let p = part(img, r, color);
    let verdict = match presence(p) {
        Some(true) => "seen",
        Some(false) => "gone",
        None => "?",
    };
    said(verdict, format!("{:.0}%", p * 100.0))
}

fn base_rect(at: [f32; 2]) -> Rect {
    rect(at, [-0.6, -0.4], [0.0, 0.2])
}

fn card_rect(at: [f32; 2]) -> Rect {
    rect(at, [-0.3, 0.3], [0.0, 0.6])
}

/// What a card that would read `as TN` reads where TN is no other than the
/// ground beside it: a picture without TN's card says nothing of another's.
const NOT_TOLD: &str = "?: TN not told from the ground";

/// Whether TN's card is told from the ground beside it, in the ring 4 to
/// 8 px round it: more than 25 apart in some channel of the two means.
fn tn_told(img: &Rgba) -> bool {
    let card = card_rect(find("TN").at);
    let [l, t, r, b] = grown(card, 4);
    let ring = pixels(grown(card, 8))
        .filter(|&(x, y)| !((l..r).contains(&(x as i32)) && (t..b).contains(&(y as i32))));
    let (own, beside) = (middle_color(img, card), mean_color(img, ring.collect()));
    (0..3).any(|c| (own[c] - beside[c]).abs() > 25.0)
}

/// A bitmap's card: its color, `as TN` (the card whose texture is
/// missing; where TN is told from the ground), or `?`.
fn bitmap(img: &Rgba, at: [f32; 2]) -> Said {
    let parts = ['R', 'G', 'B'].map(|c| part(img, card_rect(at), c));
    let missing = middle_color(img, card_rect(find("TN").at));
    let inner = grown(card_rect(at), -2);
    let alike = pixels(inner)
        .filter(|&(x, y)| {
            (0..3).all(|c| (f32::from(img.pixel(x, y)[c]) - missing[c]).abs() <= 25.0)
        })
        .count() as f32
        / pixels(inner).count().max(1) as f32;
    let verdict = match parts.iter().position(|p| *p >= SEEN) {
        Some(i) => ["red", "green", "blue"][i],
        None if alike >= SEEN && tn_told(img) => "as TN",
        None if alike >= SEEN => NOT_TOLD,
        None => "?",
    };
    let [r, g, b] = parts.map(|p| p * 100.0);
    let own = middle_color(img, card_rect(at));
    said(
        verdict,
        format!("R {r:.0}% G {g:.0}% B {b:.0}%, mean {own:.0?}, {:.0}% as TN", alike * 100.0),
    )
}

/// The mean color of a rectangle, shrunk 2 px a side.
fn middle_color(img: &Rgba, rect: Rect) -> [f32; 3] {
    mean_color(img, pixels(grown(rect, -2)).collect())
}

fn mean_color(img: &Rgba, inner: Vec<(u32, u32)>) -> [f32; 3] {
    [0, 1, 2].map(|c| {
        inner.iter().map(|&(x, y)| f32::from(img.pixel(x, y)[c])).sum::<f32>()
            / inner.len().max(1) as f32
    })
}

/// A part's color at its node, within 4 px: how far, where it is there.
fn part_at(img: &Rgba, at: [f32; 2], color: char, [x, z]: [f32; 2]) -> Option<f32> {
    let (n, m) = middle(img, ground(at, 1.0), color);
    (n >= ENOUGH).then(|| far(m, screen(at[0] + x, at[1], z)))
}

/// A red part neither absent nor drawn: 1 to 59 pixels of it.
const FEW_RED: &str = "CAN'T TELL: 1 to 59 red px";

/// Rule 2's card: the two parts it must have (`others`, colors and nodes),
/// and whether the red one, whose node the base lacks, is drawn anywhere.
fn parts(img: &Rgba, at: [f32; 2], others: [(char, [f32; 2]); 2]) -> Said {
    let places = others.map(|(c, node)| part_at(img, at, c, node));
    let red = count(img, ground(at, 1.0), 'R');
    let near: Vec<usize> = ROOTS
        .iter()
        .map(|(_, [x, z])| {
            count(img, grown(rect(at, [x - 0.17, x + 0.17], [z - 0.17, z + 0.17]), 6), 'R')
        })
        .collect();
    let most = (0..3).max_by_key(|&i| near[i]).unwrap();
    let stands = places.iter().all(|p| p.is_some_and(|d| d <= 4.0));
    let verdict = match red {
        0 if stands => "R0".to_string(),
        0 if places == [None, None] => "whole creature gone".to_string(),
        0 if places[0].is_none() => "stops there".to_string(),
        1..60 => FEW_RED.to_string(),
        _ if near[most] >= 60 => format!("red at {}", ROOTS[most].0),
        _ => "?".to_string(),
    };
    (
        verdict,
        format!("{red} red px ({near:?} at root, rootdummy, torso_g), the others off {places:.1?}"),
    )
}

/// The places of a skin card's quad `q`: low and raised.
fn quads(at: [f32; 2], q: usize) -> [Rect; 2] {
    let x = -0.7 + 0.5 * q as f32;
    [[0.2, 0.6], [0.8, 1.2]].map(|z| rect(at, [x, x + 0.4], z))
}

/// Rule 4's card: each quad low, raised (`HIGH`), gone, or (`?`) neither,
/// both, or out of its two places.
fn skin(img: &Rgba, at: [f32; 2]) -> Said {
    let mut numbers = Vec::new();
    let state = [0, 1, 2].map(|q| {
        let color = ['R', 'G', 'B'][q];
        let places = quads(at, q);
        let each = places.map(|r| part(img, r, color));
        let around = |x, y| {
            places.iter().any(|r| {
                let [l, t, r, b] = grown(*r, 2);
                (l..r).contains(&x) && (t..b).contains(&y)
            })
        };
        let astray = pixels(ground(at, 1.0))
            .filter(|&(x, y)| is(img.pixel(x, y), color) && !around(x as i32, y as i32))
            .count();
        numbers.push(format!(
            "{color} low {:.0}% HIGH {:.0}% astray {astray}",
            each[0] * 100.0,
            each[1] * 100.0
        ));
        match each.map(presence) {
            _ if astray >= ENOUGH => "?",
            [Some(true), Some(false)] => "low",
            [Some(false), Some(true)] => "HIGH",
            [Some(false), Some(false)] => "gone",
            _ => "?",
        }
    });
    (state.join(" "), numbers.join(", "))
}

/// What the summary says of rule 4c's card, whatever is drawn of it: at run
/// 2's camera its limits do not hold (calculated: figures-6), and none is
/// made in their place.
const MX: &str = "MX: not judged in run 2";

/// MX's two numbers, the red in its square and out of it, for a run's log
/// alone (no limit, no verdict).
fn mx_numbers(img: &Rgba) -> String {
    let at = find("MX").at;
    let r = rect(at, [-0.4, 0.4], [0.2, 1.0]);
    let inside = count(img, r, 'R');
    let outside = count(img, ground(at, 1.0), 'R').saturating_sub(count(img, grown(r, 2), 'R'));
    format!("MX, not judged: {inside} red px, {outside} outside")
}

type Mask = BTreeSet<(i32, i32)>;

/// The quivers' shapes on screen, where QE and QF stand: the body, and the
/// arrows outside it.
struct Quiver {
    body: [Mask; 2],
    arrows: [Mask; 2],
}

impl Quiver {
    /// From the install's `c_quiver`, its stray `node` lines left out.
    fn of(game: &GameData) -> Quiver {
        let text = game.resman.get_named("c_quiver", ResType::MDL).unwrap();
        let text = String::from_utf8_lossy(&text).into_owned();
        let stray = |l: &&str| l.trim_start().starts_with("node pos=[");
        assert_eq!(text.lines().filter(stray).count(), 15, "the stray lines");
        let whole: Vec<&str> = text.lines().filter(|l| !stray(l)).collect();
        let m = Model::read(whole.join("\n").as_bytes()).unwrap();
        let meshes = m.nodes.iter().filter(|n| n.mesh().is_some_and(|m| !m.vertices.is_empty()));
        assert_eq!(meshes.count(), 15, "the meshes");
        let [body, shafts] = [true, false].map(|body| {
            ["QE", "QF"].map(|n| {
                silhouette(&m, &|node| node.eq_ignore_ascii_case("quiverbody") == body, find(n))
            })
        });
        let arrows = [0, 1].map(|i| &shafts[i] - &body[i]);
        Quiver { body, arrows }
    }
}

/// The pixels the meshes `of` a model cover, where a card stands.
fn silhouette(m: &Model, of: &dyn Fn(&str) -> bool, card: &Card) -> Mask {
    let (at, scale) = card.stands();
    let mut out = Mask::new();
    for n in m.nodes.iter().filter(|n| of(&n.name)) {
        let Some(mesh) = n.mesh() else { continue };
        let mut world = Mat4::IDENTITY;
        let mut up = Some(n);
        while let Some(n) = up {
            world =
                mg_render::anim::Local::new(n.position, n.orientation, n.scale).matrix() * world;
            up = n.parent.map(|p| &m.nodes[p]);
        }
        let points: Vec<[f32; 2]> = (mesh.vertices.iter())
            .map(|v| Vec3::from(at) + scale * world.transform_point3(Vec3::from(*v)))
            .map(|p| screen(p.x, p.y, p.z))
            .collect();
        for t in &mesh.faces {
            let [a, b, c] = t.vertices.map(|i| points[i as usize]);
            let side = |p: [f32; 2], q: [f32; 2], o: [f32; 2]| {
                (q[0] - p[0]) * (o[1] - p[1]) - (q[1] - p[1]) * (o[0] - p[0])
            };
            let area = side(a, b, c);
            if area.abs() < 1e-9 {
                continue;
            }
            let span = |k: usize| {
                let (lo, hi) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
                lo as i32..=hi as i32
            };
            for y in span(1) {
                for x in span(0) {
                    let o = [x as f32 + 0.5, y as f32 + 0.5];
                    if [(a, b), (b, c), (c, a)].iter().all(|&(p, q)| side(p, q, o) * area >= 0.0) {
                        out.insert((x, y));
                    }
                }
            }
        }
    }
    out
}

/// A shape 2 px in from its edge.
fn eroded(m: &Mask) -> Mask {
    let inside = |&&(x, y): &&(i32, i32)| {
        (-2..=2).all(|dy| (-2..=2).all(|dx| m.contains(&(x + dx, y + dy))))
    };
    m.iter().filter(inside).copied().collect()
}

fn bounds(m: &Mask) -> Rect {
    let x = || m.iter().map(|p| p.0);
    let y = || m.iter().map(|p| p.1);
    [x().min().unwrap(), y().min().unwrap(), x().max().unwrap() + 1, y().max().unwrap() + 1]
}

/// How far QF's body is from QE's on screen (figures-6, section 4).
const MOVED: [f32; 2] = [95.20, -0.02];

/// What is green at `(x, y)` (100 levels over both others) and was not the
/// same in the picture `before`.
fn new_green(img: &Rgba, before: &Rgba, x: u32, y: u32) -> bool {
    let p = img.pixel(x, y);
    let over = |q: u8| i32::from(p[1]) - i32::from(q) >= 100;
    over(p[0]) && over(p[2]) && p != before.pixel(x, y)
}

/// The quivers' cards: the control's verdict, then the one with the stray
/// lines'.
fn quivers(img: &Rgba, before: &Rgba, q: &Quiver) -> [Said; 2] {
    let at = |m: &Mask| {
        let n = m.iter().filter(|p| new_green(img, before, p.0 as u32, p.1 as u32)).count();
        n as f32 / m.len().max(1) as f32
    };
    // The body's middle (and that of its shape), by the green of its box
    // without the arrows' place.
    let measure = |i: usize| {
        let arrows: Mask = (q.arrows[i].iter())
            .flat_map(|&(x, y)| {
                (-2..=2).flat_map(move |dy| (-2..=2).map(move |dx| (x + dx, y + dy)))
            })
            .collect();
        let clear = |&(x, y): &(u32, u32)| !arrows.contains(&(x as i32, y as i32));
        let green = pixels(grown(bounds(&q.body[i]), 4))
            .filter(clear)
            .filter(|&(x, y)| new_green(img, before, x, y));
        let shape = q.body[i].iter().map(|&(x, y)| (x as u32, y as u32)).filter(clear);
        (middle_of(green), middle_of(shape).1)
    };
    let [((n0, control), shape), ((n1, card), _)] = [measure(0), measure(1)];
    let off = [control[0] - shape[0], control[1] - shape[1]];
    let there = at(&eroded(&q.body[0]));
    let clean = [0, 1].iter().all(|&i| {
        pixels(grown(bounds(&q.body[i]), 4)).all(|(x, y)| {
            let [r, g, b, _] = before.pixel(x, y).map(i32::from);
            g - r < 100 || g - b < 100
        })
    });
    let held = clean && there >= SEEN && off.iter().all(|o| o.abs() <= 2.0);
    let first = said(
        if held { "in place" } else { "?" },
        format!(
            "{n0} green px, {:.0}% of the body, off ({:.1}, {:.1}); no green before: {clean}",
            there * 100.0,
            off[0],
            off[1]
        ),
    );
    let (body, arrows) = (at(&eroded(&q.body[1])), at(&q.arrows[1]));
    let moved = [card[0] - control[0] - MOVED[0], card[1] - control[1] - MOVED[1]];
    let near = moved[0].hypot(moved[1]) <= 1.5;
    let verdict = match (presence(body), presence(arrows)) {
        _ if !held => "VOID: the control is not in place",
        (Some(false), Some(false)) => "gone",
        (Some(true), Some(true)) if near => "E",
        (Some(true), Some(false)) if near => "body only",
        (Some(true), Some(false)) if moved[1] <= -1.5 => "lines after the stray one lost",
        (Some(true), None) if near => "body, arrows can't tell",
        _ => "?",
    };
    let second = said(
        verdict,
        format!(
            "{n1} green px, {:.0}% of the body, {:.0}% of the arrows, off ({:.1}, {:.1})",
            body * 100.0,
            arrows * 100.0,
            moved[0],
            moved[1]
        ),
    );
    [first, second]
}

/// The gate's seven places (card, color, x and z of the middle): no rule
/// under test moves them.
const PLACES: [(&str, char, [f32; 2]); 7] = [
    ("C0", 'G', [0.4, 0.75]),
    ("P6", 'R', [0.15, 1.95]),
    ("T16", 'G', [0.0, 0.3]),
    ("T20", 'G', [0.0, 0.3]),
    ("PC", 'R', PELVIS),
    ("PC", 'B', CHEST),
    ("PC", 'G', HEAD),
];

/// The camera's gate: whether a picture's seven places are where a camera
/// puts them. What comes out of it holds no card's verdict, and the judge
/// takes only [`Passed`], which only [`camera`] can give.
mod gate {
    use super::{ENOUGH, Lens, PLACES, Path, Rect, Rgba, SIZE, common, far, find, middle};

    /// How far the worst of the places is, `None` with one of under 40 px.
    pub(super) struct Gate(Option<f32>);

    /// That the judge's camera passed (made here only).
    pub(super) struct Passed(());

    /// The judge's own shrink of what must be seen: a card up to 2 px off
    /// loses nothing by it. (A camera wrong by less at all seven is let
    /// through.)
    const LIMIT: f32 = 2.0;

    impl Gate {
        pub(super) fn void(&self) -> bool {
            !self.within(LIMIT)
        }

        pub(super) fn within(&self, px: f32) -> bool {
            self.0.is_some_and(|w| w <= px)
        }

        /// The worst distance, and nothing else.
        pub(super) fn said(&self) -> String {
            match self.0 {
                Some(w) => format!("the worst distance {w:.2} px"),
                None => "the worst distance none: a place has under 40 px".into(),
            }
        }
    }

    /// A card's search box: its column. (A bitmap's card is read by its own
    /// rectangle and has no column of its own; with its row's band A2's
    /// squares of R0 and D would be in T16's, so it ends at 0.7 m, under
    /// them.)
    pub(super) fn search(lens: &Lens, card: &str) -> Rect {
        let at = find(card).at;
        if card.starts_with('T') {
            lens.rect(at, [-1.0, 1.0], [-0.2, 0.7])
        } else {
            lens.ground(at, 1.0)
        }
    }

    pub(super) fn place(lens: &Lens, i: usize) -> [f32; 2] {
        let (card, _, [x, z]) = PLACES[i];
        let at = find(card).at;
        lens.screen(at[0] + x, at[1], z)
    }

    pub(super) fn read(img: &Rgba, lens: &Lens) -> Gate {
        let mut worst = 0f32;
        for (i, (card, color, _)) in PLACES.into_iter().enumerate() {
            let (n, m) = middle(img, search(lens, card), color);
            if n < ENOUGH {
                return Gate(None);
            }
            worst = worst.max(far(m, place(lens, i)));
        }
        Gate(Some(worst))
    }

    /// A picture of a run that is kept. Its pixels are this module's own:
    /// [`Kept::blind`] is all that can be read of it.
    pub(super) struct Kept(Rgba);

    /// Whether a camera is refused. It holds no distance to print.
    pub(super) struct Blind(bool);

    impl Kept {
        /// The picture, its size the judge's.
        pub(super) fn open(path: &Path) -> Result<Kept, String> {
            let img = path.is_file().then(|| common::read_png(path)).ok_or("no early picture")?;
            if (img.width, img.height) == SIZE { Ok(Kept(img)) } else { Err("its size".into()) }
        }

        pub(super) fn blind(&self, lens: &Lens) -> Blind {
            Blind(read(&self.0, lens).void())
        }
    }

    /// What a wrong camera's line says.
    pub(super) trait Told {
        fn refused(&self) -> bool;
        fn line(&self) -> String;
    }

    impl Told for Gate {
        fn refused(&self) -> bool {
            self.void()
        }

        fn line(&self) -> String {
            format!("{}, {}", Blind(self.void()).line(), self.said())
        }
    }

    impl Told for Blind {
        fn refused(&self) -> bool {
            self.0
        }

        fn line(&self) -> String {
            if self.0 { "VOID" } else { "NOT VOID" }.into()
        }
    }

    /// The gate with the judge's own camera.
    pub(super) fn pass(img: &Rgba) -> Result<Passed, Gate> {
        let g = read(img, &Lens::ours());
        if g.void() { Err(g) } else { Ok(Passed(())) }
    }
}

use gate::{Passed, Told};

/// A camera the gate must refuse.
struct Wrong {
    name: String,
    lens: Lens,
    /// Whether it must (the last three are only printed: the gate's reach).
    must: bool,
}

// WRONG CAMERAS: BEGIN
/// The wrong cameras: run 1's first.
fn wrong_cameras() -> Vec<Wrong> {
    let of = |yaw, distance, pitch, fov| Lens {
        camera: Camera::game(PLAYER, yaw, distance, pitch, 1.25, fov),
        shift: [0.0; 2],
    };
    let wrong = |name: &str, lens, must| Wrong { name: name.into(), lens, must };
    let mut out = vec![wrong("48 degrees, 19 m", of(90.0, 19.0, 50.0, 48.0), true)];
    // (A diagonal of 3 px is 3 px long.)
    let d = 3.0 * std::f32::consts::FRAC_1_SQRT_2;
    for shift in [[3.0, 0.0], [-3.0, 0.0], [0.0, 3.0], [0.0, -3.0]]
        .into_iter()
        .chain([[5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0]])
        .chain([[d, d], [d, -d], [-d, d], [-d, -d]])
    {
        let name = format!("shifted ({:.1}, {:.1}) px", shift[0], shift[1]);
        out.push(Wrong { name, lens: Lens { shift, ..Lens::ours() }, must: true });
    }
    out.push(wrong("yaw 0.5 off", of(90.5, 20.0, 50.0, 45.0), false));
    out.push(wrong("19.5 m", of(90.0, 19.5, 50.0, 45.0), false));
    out.push(wrong("pitch 48", of(90.0, 20.0, 48.0, 45.0), false));
    out
}
// WRONG CAMERAS: END

/// Each wrong camera's line, and those that had to be refused and were not.
fn read_wrongly<T: Told>(read: impl Fn(&Lens) -> Result<T, String>) -> (String, Vec<String>) {
    let (mut out, mut passed) = (String::new(), Vec::new());
    for w in wrong_cameras() {
        match read(&w.lens) {
            Ok(g) => {
                out += &format!("{}: {}\n", w.name, g.line());
                if w.must && !g.refused() {
                    passed.push(w.name);
                }
            }
            Err(why) => {
                out += &format!("{}: not read: {why}\n", w.name);
                passed.push(format!("{} (not read)", w.name));
            }
        }
    }
    (out, passed)
}

/// The cards' verdicts and numbers.
type Verdicts = Vec<(&'static str, Said)>;

/// Each card's verdict and numbers in the picture of its stage (stage 1's
/// first), the camera's gate passed; `before`: the last picture without the
/// quivers.
fn judge(_: &Passed, stages: [Option<&Rgba>; 5], before: Option<&Rgba>, q: &Quiver) -> Verdicts {
    MOONGLOW
        .iter()
        .map(|&(line, _)| {
            let name = line.split(' ').next().unwrap();
            let card = find(name);
            let at = card.at;
            let Some(img) = stages[card.stage - 1] else {
                return (line, said("VOID: no picture of its stage", String::new()));
            };
            let verdict = match line {
                "C0 base" | "A1 base" => there(img, base_rect(at), 'B'),
                "C0" => ruler(img, at, [0.25, 0.6], 'G'),
                "P6" => ruler(img, at, [0.0, 1.8], 'R'),
                "A1" | "A2" => chain(img, at),
                "PC" => {
                    let off = [('R', PELVIS), ('B', CHEST), ('G', HEAD)]
                        .map(|(c, node)| part_at(img, at, c, node));
                    let ok = off.iter().all(|o| o.is_some_and(|d| d <= 4.0));
                    said(if ok { "in place" } else { "?" }, format!("off {off:.1?} px"))
                }
                "PM" => parts(img, at, [('B', CHEST), ('G', HEAD)]),
                "PH" => parts(img, at, [('B', CHEST), ('G', PELVIS)]),
                "QE" | "QF" => match before {
                    Some(b) => quivers(img, b, q)[usize::from(line == "QF")].clone(),
                    None => said("VOID: no picture before it", String::new()),
                },
                "S1" | "S2" | "S3" | "S4" => there(img, card_rect(at), 'M'),
                _ if name.starts_with('T') => bitmap(img, at),
                _ => skin(img, at),
            };
            (line, verdict)
        })
        .collect()
}

/// What each line reads where nothing of ours is placed: no line names an
/// answer. (T17, T20 and TN read `as TN` of the grass since design-3, until
/// [`tn_told`].)
const BARE: [(&str, &str); 26] = [
    ("C0", "?"),
    ("C0 base", "gone"),
    ("A1 base", "gone"),
    ("A1", "?"),
    ("A2", "?"),
    ("P6", "?"),
    ("T16", "?"),
    ("T17", NOT_TOLD),
    ("T20", NOT_TOLD),
    ("TN", NOT_TOLD),
    ("PC", "?"),
    ("BC", "gone gone gone"),
    ("SP", "gone gone gone"),
    ("EM", "gone gone gone"),
    ("WS", "gone gone gone"),
    ("WE", "gone gone gone"),
    ("LS", "gone gone gone"),
    ("LE", "gone gone gone"),
    ("PM", "whole creature gone"),
    ("PH", "whole creature gone"),
    ("S1", "gone"),
    ("S2", "gone"),
    ("S3", "gone"),
    ("S4", "gone"),
    ("QE", "?"),
    ("QF", "VOID: the control is not in place"),
];

/// The lines that read otherwise than [`BARE`] on a picture with nothing
/// placed, by the camera of one that passed the gate, and what all read.
fn bare_faults(passed: &Passed, bare: &Rgba, q: &Quiver) -> (String, Vec<String>) {
    let (mut out, mut faults) = (String::new(), Vec::new());
    let verdicts = judge(passed, [Some(bare); 5], Some(bare), q);
    for ((line, (verdict, numbers)), (of, expected)) in verdicts.iter().zip(BARE) {
        assert_eq!(*line, of);
        out += &format!("bare\t{line}\t{verdict}\t{numbers}\n");
        if *verdict != expected {
            faults.push(format!("bare: {line}: {verdict}, not {expected}"));
        }
    }
    (out, faults)
}

/// What the cards say together: the controls (those that must hold, those
/// that must fail), and which rule's column the skins are.
fn summary(v: &[(&'static str, Said)]) -> Vec<String> {
    let of = |name: &str| v.iter().find(|(n, _)| *n == name).map_or("", |(_, s)| s.0.as_str());
    let mut out = Vec::new();
    let held = ["C0", "C0 base", "A1 base", "P6", "T16", "T20", "PC"];
    let wrong: Vec<&str> =
        held.into_iter().filter(|c| !["in place", "seen", "green"].contains(&of(c))).collect();
    out.push(if wrong.is_empty() {
        "the controls of stage 1 hold".to_string()
    } else {
        format!("WHOLE RUN VOID: the controls {wrong:?}")
    });
    // What must fail: TN as green, BC as SP's column. (That R0 and keys times
    // 1 are told apart is painted, custom_creature_judge: a run that draws A1
    // so has answered, and is not void for it.)
    let blind = [of("TN") == "green", of("BC") == SKINS[0].1[1]];
    out.push(format!(
        "must fail (TN green, BC as SP): {}",
        if blind.contains(&true) {
            format!("WHOLE RUN VOID: passed {blind:?}")
        } else {
            "all fail".into()
        }
    ));
    out.push(MX.into());
    // (A skin bound in the posed tree: every quad low, and heights say
    // nothing.)
    let heights = of("BC") != "low low low";
    let plain = |s: &str| if heights { s.to_string() } else { s.replace("HIGH", "low") };
    let void: Vec<&str> = SKINS.iter().map(|s| s.0).filter(|s| of(s).starts_with("VOID")).collect();
    if !bone_control(of("BC")) {
        out.push("row 31 VOID: BC".into());
        return out;
    }
    if !void.is_empty() {
        out.push(format!("the skins' rule: VOID, the cards {void:?}"));
        return out;
    }
    let mut columns = RULES.to_vec();
    for (name, triples) in SKINS {
        let like: Vec<char> = (RULES.iter().zip(triples))
            .filter(|(_, t)| plain(t) == of(name))
            .map(|(r, _)| *r)
            .collect();
        columns.retain(|r| like.contains(r));
        out.push(format!("{name}: {} is of {like:?}", of(name)));
    }
    out.push(match columns[..] {
        [] => "the skins' rule: none of the four".to_string(),
        _ => format!("the skins' rule: {columns:?} (heights told: {heights})"),
    });
    out
}

/// Whether BC is as row 31 needs it: bound as its file has it, its quad
/// raised by its bone, or (in the posed tree) every quad low.
fn bone_control(bc: &str) -> bool {
    ["low HIGH low", "low low low"].contains(&bc)
}

/// The cards whose control does not hold, VOID.
fn dependents(v: &mut [(&'static str, Said)]) {
    let in_place = |s: &str| s == "in place";
    type Control<'a> = (&'a str, &'a dyn Fn(&str) -> bool, &'a [&'a str]);
    let controls: [Control; 3] = [
        ("PC", &in_place, &["PM", "PH"]),
        ("BC", &bone_control, &["SP", "EM", "WS", "WE", "LS", "LE"]),
        ("QE", &in_place, &["QF"]),
    ];
    for (control, holds, cards) in controls {
        if v.iter().any(|(line, s)| *line == control && holds(&s.0)) {
            continue;
        }
        for (line, s) in v.iter_mut() {
            if cards.contains(line) && !s.0.starts_with("VOID") {
                s.0 = format!("VOID: {control}");
            }
        }
    }
}

/// A run judged: the verdicts (the cards `bad` of its log and those whose
/// control does not hold VOID) and what they say; or why the whole run is
/// void, and no verdict.
fn judged(
    passed: &Passed,
    stages: [Option<&Rgba>; 5],
    q: &Quiver,
    bad: &[String],
) -> Result<(Verdicts, Vec<String>), Vec<String>> {
    let mut v = judge(passed, stages, stages[3], q);
    for (line, s) in &mut v {
        if bad.iter().any(|b| line.split(' ').next() == Some(b.as_str())) {
            s.0 = format!("VOID: the log's object (read: {})", s.0);
        }
    }
    dependents(&mut v);
    let says = summary(&v);
    let void: Vec<String> = says.iter().filter(|s| s.contains("WHOLE RUN VOID")).cloned().collect();
    if void.is_empty() { Ok((v, says)) } else { Err(void) }
}

/// Whether two pictures are alike, byte for byte, in a stage's rectangles.
/// (Not in MX's: it is not judged, and may be drawn unsteadily.)
fn alike(a: &Rgba, b: &Rgba, stage: usize) -> bool {
    CARDS.iter().filter(|c| c.stage == stage && c.name != "MX").all(|c| {
        let r = match c.name {
            "S4" => card_rect(c.at),
            "A1" | "A2" => ground(c.at, EAST),
            _ => ground(c.at, 1.0),
        };
        pixels(r).all(|(x, y)| a.pixel(x, y) == b.pixel(x, y))
    })
}

/// The most pixels of one color in a card's ground. A sentinel's is searched
/// for magenta alone: nothing else of ours stands there, and the bed's brick
/// edging, which runs through S3's, is red by a little.
fn colored(img: &Rgba, c: &Card) -> usize {
    let colors: &[char] = match c.name {
        "S1" | "S2" | "S3" | "S4" => &['M'],
        _ => &['R', 'G', 'B', 'M'],
    };
    colors.iter().map(|k| count(img, ground(c.at, 1.0), *k)).max().unwrap()
}

/// The colored pixels in the ground of each card of a later stage than a
/// picture's.
fn later_colors(img: &Rgba, stage: usize) -> Vec<(&'static str, usize)> {
    CARDS.iter().filter(|c| c.stage > stage).map(|c| (c.name, colored(img, c))).collect()
}

/// Which picture each stage is read from: one that has the stage's own
/// sentinel (stage 1 has none), no later stage's, and no color where a later
/// stage's cards will stand (the quivers: no green); the last such, with
/// another such alike in the stage's rectangles. A sentinel seen says that
/// its stage's objects were asked for 6 s before, and nothing of another
/// stage: one late or missing voids its own stage only.
fn choose(pictures: &[Rgba], q: &Quiver) -> [Option<usize>; 5] {
    let sentinels = ["S1", "S2", "S3", "S4"].map(|s| card_rect(find(s).at));
    let has = |img: &Rgba, i: usize| part(img, sentinels[i], 'M') >= SEEN;
    let black = Rgba::new(SIZE.0, SIZE.1);
    let green = |img: &Rgba| {
        (q.body.iter().flatten()).any(|p| new_green(img, &black, p.0 as u32, p.1 as u32))
    };
    [1, 2, 3, 4, 5].map(|stage: usize| {
        let of: Vec<usize> = (0..pictures.len())
            .filter(|&i| {
                let p = &pictures[i];
                let own = stage == 1 || has(p, stage - 2);
                let later = |c: &&Card| c.stage > stage && !c.name.starts_with('Q');
                own && !(stage - 1..4).any(|s| has(p, s))
                    && !CARDS.iter().filter(later).any(|c| colored(p, c) >= ENOUGH)
                    && (stage == 5 || !green(p))
            })
            .collect();
        let last = *of.last()?;
        of[..of.len() - 1]
            .iter()
            .any(|&i| alike(&pictures[i], &pictures[last], stage))
            .then_some(last)
    })
}

/// The log's objects that are not valid, or not where they were put.
fn misplaced(log: &str) -> Vec<String> {
    CARDS
        .iter()
        .filter_map(|c| {
            let line = log.lines().find_map(|l| l.split(&format!("MG_OBJ {} ", c.resref())).nth(1));
            let v: Vec<f32> = line?.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            let off = |i: usize| (v[i + 1] - c.stands().0[i]).abs() > 0.02;
            let bad = v.len() < 4 || v[0] != 1.0 || (0..3).any(off);
            bad.then(|| c.name.to_string())
        })
        .chain(
            CARDS
                .iter()
                .filter(|c| !log.contains(&format!("MG_OBJ {} ", c.resref())))
                .map(|c| c.name.to_string()),
        )
        .collect()
}

/// A run's pictures (`client_<i>.png`) and log, judged. A run that is void
/// says why, and nothing else: no card is read before the gate, and no
/// verdict of a void run is printed.
fn judge_run(dir: &Path, q: &Quiver) -> String {
    let void = |why: &str| format!("WHOLE RUN VOID: {why}\n");
    // Before a picture is opened, and before any verdict or gate.
    if !settings_alike(dir) {
        return void("the settings' camera part");
    }
    let pictures: Vec<Rgba> = (0..SHOTS)
        .map(|i| dir.join(format!("client_{i}.png")))
        .filter(|p| p.is_file())
        .map(|p| common::read_png(&p))
        .collect();
    if pictures.iter().any(|p| (p.width, p.height) != SIZE) {
        return void("a picture's size");
    }
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let stood = log.lines().find_map(|l| l.split("MG_PC ").nth(1)).map(|l| {
        let p: Vec<f32> = l.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        p.len() == 3 && p.iter().zip([20.0, 20.0, 0.0]).all(|(a, b)| (a - b).abs() <= 0.01)
    });
    if stood != Some(true) {
        return void("the player is not at (20, 20, 0)");
    }
    let chosen = choose(&pictures, q);
    let stages = chosen.map(|i| i.map(|i| &pictures[i]));
    let Some(first) = stages[0] else {
        return void("no picture of stage 1");
    };
    let passed = match gate::pass(first) {
        Ok(passed) => passed,
        Err(g) => return void(&format!("the camera ({})", g.said())),
    };
    let (verdicts, says) = match judged(&passed, stages, q, &misplaced(&log)) {
        Ok(judged) => judged,
        Err(void) => return void.join("\n") + "\n",
    };
    let mut out = format!("{}: {} pictures\n", dir.display(), pictures.len());
    for line in log.lines().filter(|l| l.contains("MG_")) {
        out += &format!("{line}\n");
    }
    out += &format!("each stage's picture: {chosen:?}\n");
    for (line, (verdict, numbers)) in &verdicts {
        out += &format!("{line}: {verdict} ({numbers})\n");
    }
    out += &(says.join("\n") + "\n");
    if let Some(img) = stages[1] {
        out += &(mx_numbers(img) + "\n");
    }
    out
}

/// Whether a folder is the second client run's kept one (`client-2/kept`).
fn second_run(dir: &Path) -> bool {
    let names: Vec<_> = dir.iter().rev().take(3).collect();
    let run = format!("client_reading_{RUN}");
    names == [std::ffi::OsStr::new(&run), "kept".as_ref(), "client-2".as_ref()]
}

/// Whether a kept run may be read with a camera: the right one (all seven
/// places within 1 px of its own) only on the second run's folder.
fn may_read(dir: &Path, lens: &Lens) -> Result<(), String> {
    let ours = Lens::ours();
    let right = (0..PLACES.len()).all(|i| far(gate::place(lens, i), gate::place(&ours, i)) <= 1.0);
    if right && !second_run(dir) {
        return Err("refused: the right camera, on a folder that is not client-2's".into());
    }
    Ok(())
}

/// The picture a kept run is read in with a wrong camera: some 30 s at most
/// after entry, so stage 1's (stage 2 is made at 35 s). It is named, not
/// chosen: [`choose`] reads with the right camera.
const EARLY: usize = 3;

/// A kept run, read again. The second run's is judged; any other's is read
/// with the wrong cameras only, and what is read so is the gate's: no card's
/// verdict can come out of it (the lines, and the cameras that had to be
/// refused and were not): VOID or NOT VOID, and no distance.
///
/// NOT said: that the gate passes run 1's right camera; that would be a reading, and it is not made.
fn replay(kept: &Path, q: &Quiver) -> (String, Vec<String>) {
    let dir = match kept.join(format!("client_reading_{RUN}")).canonicalize() {
        Ok(dir) => dir,
        Err(e) => return (format!("refused: {e}\n"), vec!["the kept run's folder".into()]),
    };
    match may_read(&dir, &Lens::ours()) {
        Ok(()) => (judge_run(&dir, q), Vec::new()),
        Err(why) => {
            let img = gate::Kept::open(&dir.join(format!("client_{EARLY}.png")));
            let (lines, passed) = read_wrongly(|lens| {
                may_read(&dir, lens)?;
                Ok(img.as_ref().map_err(String::clone)?.blind(lens))
            });
            (format!("{why}\n{lines}"), passed)
        }
    }
}

// ---------------------------------------------------------------------------
// The tests.

/// What the client's run was asked with: [`refuse`] gathers it, [`allowed`]
/// decides.
#[derive(Clone, Debug)]
struct Asked {
    /// `MG_CUSTOM_CREATURE_GO`.
    go: Option<String>,
    /// `MG_CUSTOM_CREATURE_SCRATCH`: the tests' output folder, said again.
    scratch: Option<PathBuf>,
    /// `MOONGLOW_TEST_OUTPUT`, and whether that folder is there.
    output: Option<PathBuf>,
    exists: bool,
    /// The output folder this process writes to (`mg_testkit::test_output`).
    writes: PathBuf,
    /// `MG_CLIENT_PICTURES` is set.
    replay: bool,
    /// The run's folder holds something, or can't be told empty.
    kept: bool,
}

/// Whether the client may be started, or why not.
fn allowed(a: &Asked) -> Result<(), &'static str> {
    if a.go.as_deref() != Some(GO) {
        return Err("MG_CUSTOM_CREATURE_GO is not the word");
    }
    if a.replay {
        return Err("MG_CLIENT_PICTURES is set");
    }
    let Some(output) = a.output.as_ref().filter(|o| o.is_absolute() && a.exists) else {
        return Err("MOONGLOW_TEST_OUTPUT is not an absolute path of a folder that is there");
    };
    if *output != a.writes {
        return Err("the tests' output folder is not MOONGLOW_TEST_OUTPUT");
    }
    match a.scratch.as_ref().filter(|s| s.is_absolute()) {
        None => Err("MG_CUSTOM_CREATURE_SCRATCH is not an absolute path"),
        Some(s) if *s != a.writes => {
            Err("MG_CUSTOM_CREATURE_SCRATCH is not the tests' output folder")
        }
        Some(_) if a.kept => Err("the run's folder holds an earlier run"),
        Some(_) => Ok(()),
    }
}

/// Panics unless the client may be started ([`allowed`]): the first
/// statement of the client's run.
fn refuse() {
    let path = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let output = path("MOONGLOW_TEST_OUTPUT");
    let writes = mg_testkit::test_output();
    let kept = match std::fs::read_dir(writes.join(format!("client_reading_{RUN}"))) {
        Ok(mut d) => d.next().is_some(),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    };
    let asked = Asked {
        go: std::env::var("MG_CUSTOM_CREATURE_GO").ok(),
        scratch: path("MG_CUSTOM_CREATURE_SCRATCH"),
        exists: output.as_ref().is_some_and(|o| o.is_dir()),
        output,
        writes,
        replay: std::env::var_os("MG_CLIENT_PICTURES").is_some(),
        kept,
    };
    if let Err(why) = allowed(&asked) {
        panic!("refused, no client: {why} ({asked:?})");
    }
}

/// The client's run is refused for every way of asking but one.
#[test]
fn custom_creature_refusals() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path = |p: &Path| Some(p.to_path_buf());
    let (other, relative) = (here.join("other"), Path::new("out"));
    let paths = [None, path(Path::new("")), path(relative), path(&other), path(&here)];
    let words = [None, Some(""), Some("1"), Some("start-the-client"), Some(GO)];
    let (mut asked, mut passed) = (0, Vec::new());
    for go in words {
        for scratch in &paths {
            for output in &paths {
                for writes in [&here, &other, &relative.to_path_buf()] {
                    for flags in 0..8 {
                        let a = Asked {
                            go: go.map(str::to_string),
                            scratch: scratch.clone(),
                            output: output.clone(),
                            exists: flags & 1 != 0,
                            writes: writes.clone(),
                            replay: flags & 2 != 0,
                            kept: flags & 4 != 0,
                        };
                        asked += 1;
                        let right = go == Some(GO)
                            && flags == 1
                            && writes.is_absolute()
                            && *scratch == Some(writes.clone())
                            && *output == Some(writes.clone());
                        assert_eq!(allowed(&a).is_ok(), right, "{a:?}");
                        if right {
                            passed.push(a);
                        }
                    }
                }
            }
        }
    }
    // (Either folder, `here` or `other`, named alike in all three places.)
    assert_eq!((asked, passed.len()), (5 * 5 * 5 * 3 * 8, 2));
    for a in passed {
        for (what, refused) in [
            ("no word", Asked { go: None, ..a.clone() }),
            ("no scratch", Asked { scratch: None, ..a.clone() }),
            ("no output", Asked { output: None, ..a.clone() }),
            ("no such folder", Asked { exists: false, ..a.clone() }),
            ("a replay", Asked { replay: true, ..a.clone() }),
            ("an earlier run", Asked { kept: true, ..a.clone() }),
            ("elsewhere", Asked { writes: here.join("elsewhere"), ..a.clone() }),
        ] {
            assert!(allowed(&refused).is_err(), "{what}");
        }
    }
}

/// The client's run (see the module's header).
#[test]
#[ignore]
fn custom_creature_rules() {
    refuse();
    // (Before the display's lock: without a game there is nothing to hold it
    // for.)
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    common::gpu_after_display();
    let Built { mut r, .. } = build(RUN);
    let q = Quiver::of(&r.game);
    r.save(&script(), SETTINGS);
    let got = common::client_screenshots(&r.dir, "MgScene", SHOTS, Duration::from_secs(3));
    eprintln!("all {SHOTS} pictures: {}", got.is_some());
    let verdicts = judge_run(&r.dir, &q);
    std::fs::write(r.dir.join("verdicts.txt"), &verdicts).unwrap();
    eprintln!("{verdicts}");
}

/// Moonglow's side, each card against [`MOONGLOW`] (see the module's
/// header): pictures and verdicts are written before anything is asserted.
#[test]
#[ignore]
fn custom_creature_rules_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    assert!(std::env::var_os("MG_MAGENTA").is_none(), "the sentinels are magenta");
    mg_testkit::gpu::hold();
    let Built { r, stages, bare } = build("custom_creature_moonglow");
    let q = Quiver::of(&r.game);
    let draw = |git: &Gff, camera: &dyn Fn() -> Camera, name: &str| {
        // (No grass: the client's settings have none.)
        let view = |v: &mut mg_area::View| {
            v.animate = true;
            v.time = 0.5;
            v.grass = None;
        };
        moonglow_at(&r.dir, &r.game, &r.are, git, &|_| camera(), SIZE, None, &view, name)
            .expect("a GPU")
    };
    let (mut off, mut on) = (Vec::new(), Vec::new());
    for (i, git) in stages.iter().enumerate() {
        let drawn = draw(git, &camera, &format!("moonglow_{}", i + 1));
        off.push(drawn.0);
        on.push(drawn.1);
    }
    // (The camera run 1 was judged with, drawn: read with ours it is to be refused.)
    let run_1 = || wrong_cameras().remove(0).lens.camera;
    let (off_wrong, on_wrong) = draw(&stages[0], &run_1, "moonglow_wrong");
    let mut out = String::new();
    let mut differ = Vec::new();
    // (What the ground itself has of our colors, to 40, with nothing placed.)
    let (off_bare, on_bare) = draw(&bare, &camera, "moonglow_bare");
    for (path, img) in [("off", &off_bare), ("on", &on_bare)] {
        for c in &CARDS {
            let n = ['R', 'G', 'B', 'M'].map(|k| count(img, ground(c.at, 1.0), k));
            out += &format!(
                "{path}\tbare ground\t{}\tR G B M {n:?}\tthe rule's {}\n",
                c.name,
                colored(img, c)
            );
        }
    }
    for (path, pictures, drawn_wrong) in [("off", &off, &off_wrong), ("on", &on, &on_wrong)] {
        let pictures: &[Rgba; 5] = pictures[..].try_into().unwrap();
        let own = gate::read(&pictures[0], &Lens::ours());
        out += &format!("{path}\tthe camera's gate: {}\n", own.said());
        if !own.within(1.0) {
            differ.push(format!("{path}: a place is over 1 px off: {}", own.said()));
        }
        let wrong = gate::read(drawn_wrong, &Lens::ours());
        out += &format!("{path}\tdrawn with the camera run 1 was judged with: {}\n", wrong.said());
        if !wrong.void() {
            differ.push(format!("{path}: the camera run 1 was judged with passes"));
        }
        let (lines, passed) = read_wrongly(|lens| Ok(gate::read(&pictures[0], lens)));
        out += &lines;
        differ.extend(passed.into_iter().map(|p| format!("{path}: the gate passes {p}")));
        differ.extend(stage_faults(pictures, &q).into_iter().map(|f| format!("{path}: {f}")));
        // (No color of the ground's own, or of an earlier card's, where a
        // later stage's will stand.)
        for (i, img) in pictures.iter().enumerate() {
            let colors = later_colors(img, i + 1);
            out += &format!("{path}\tstage {}: colored px in later grounds: {colors:?}\n", i + 1);
            for (card, n) in colors.into_iter().filter(|c| c.1 > 0) {
                differ.push(format!("{path} stage {}: {n} colored px in {card}'s ground", i + 1));
            }
        }
        let Ok(passed) = gate::pass(&pictures[0]) else {
            differ.push(format!("{path}: the gate refuses the right camera: no card read"));
            continue;
        };
        let (lines, faults) =
            bare_faults(&passed, if path == "off" { &off_bare } else { &on_bare }, &q);
        out += &lines.replace("bare\t", &format!("{path}\tbare\t"));
        differ.extend(faults.into_iter().map(|f| format!("{path}: {f}")));
        let mut verdicts = judge(&passed, pictures.each_ref().map(Some), Some(&pictures[3]), &q);
        dependents(&mut verdicts);
        for ((line, (verdict, numbers)), (_, then)) in verdicts.iter().zip(MOONGLOW) {
            let expected = expected_now(line, then);
            let agrees = *verdict == expected;
            out += &format!(
                "{path}\t{line}\texpected {expected}\tdrawn {verdict}\t{numbers}\t{}\n",
                if agrees { "agrees" } else { "DIFFERS" }
            );
            if !agrees {
                differ.push(format!("{path} {line}: {verdict}, not {expected}"));
            }
        }
        for line in summary(&verdicts) {
            out += &format!("{path}\t{line}\n");
        }
    }
    for (name, img) in looks(&on[4], &q) {
        common::save_png(&img, &r.dir.join(format!("{name}.png")));
    }
    if let Some(kept) = std::env::var_os("MG_CLIENT_PICTURES") {
        let (lines, passed) = replay(Path::new(&kept), &q);
        out += &lines;
        differ.extend(passed.into_iter().map(|p| format!("the kept run: the gate passes {p}")));
    }
    std::fs::write(r.dir.join("verdicts.txt"), &out).unwrap();
    eprintln!("{out}{}", r.dir.display());
    assert!(differ.is_empty(), "{differ:#?}");
}

// ---------------------------------------------------------------------------
// Where the judge looks, drawn for a reader.

const WHITE: [u8; 3] = [255; 3];
const GREEN: [u8; 3] = [0, 255, 0];
const RED: [u8; 3] = [255, 0, 0];
const YELLOW: [u8; 3] = [255, 255, 0];
const CYAN: [u8; 3] = [0, 255, 255];
/// How many times bigger a card is drawn.
const ZOOM: i32 = 4;

/// What is marked of a card: rectangles (a color, a name or none) and shapes.
struct Marks {
    boxes: Vec<(Rect, [u8; 3], String)>,
    shapes: Vec<(Mask, [u8; 3])>,
}

fn marks(c: &Card, q: &Quiver) -> Marks {
    let at = c.at;
    let mut m = Marks { boxes: Vec::new(), shapes: Vec::new() };
    let mut mark = |r: Rect, color: [u8; 3], name: &str| m.boxes.push((r, color, name.into()));
    // (What must be seen or gone, as `part` reads it.)
    let inner = |r: Rect| grown(r, -2);
    match c.name {
        "T16" | "T20" => mark(gate::search(&Lens::ours(), c.name), WHITE, ""),
        "T17" | "TN" | "S1" | "S2" | "S3" | "S4" => mark(card_rect(at), WHITE, ""),
        "QE" | "QF" => {
            let i = usize::from(c.name == "QF");
            mark(grown(bounds(&q.body[i]), 4), WHITE, "");
        }
        "A1" | "A2" => mark(ground(at, EAST), WHITE, ""),
        _ => mark(ground(at, 1.0), WHITE, ""),
    }
    match c.name {
        "C0" | "P6" => {
            let foot = if c.name == "C0" { [0.25, 0.6] } else { [0.0, 1.8] };
            mark(foot_rect(at, foot), GREEN, "");
            mark(inner(foot_rect(at, foot)), YELLOW, "");
        }
        "A1" | "A2" => {
            for (i, (rule, foot)) in FEET.into_iter().enumerate() {
                mark(foot_rect(at, foot), if i == 0 { GREEN } else { RED }, rule);
            }
        }
        "PC" | "PM" | "PH" => {
            let needed = [("PC", [PELVIS, CHEST, HEAD]), ("PM", [CHEST, HEAD, HEAD])];
            let needed =
                needed.iter().find(|n| n.0 == c.name).map_or([CHEST, PELVIS, PELVIS], |n| n.1);
            needed.into_iter().for_each(|n| mark(cube(n, at, 0.12), GREEN, ""));
            if c.name != "PC" {
                for (root, node) in ROOTS {
                    mark(grown(cube(node, at, 0.17), 6), RED, root);
                }
            }
        }
        // (MX is not judged.)
        "MX" | "QE" | "QF" => {}
        _ if c.name.starts_with('T') || matches!(c.kind, Placeable(_)) => {
            mark(card_rect(at), if c.name == "TN" { RED } else { GREEN }, "");
            mark(inner(card_rect(at)), YELLOW, "");
        }
        _ => {
            // BC's column is every rule's; its rival is SP's.
            let columns = (SKINS.iter().find(|s| s.0 == c.name).map(|s| s.1)).unwrap_or([
                "low HIGH low",
                SKINS[0].1[1],
                "low HIGH low",
                "low HIGH low",
            ]);
            for quad in 0..3 {
                for (r, state) in quads(at, quad).into_iter().zip(["low", "HIGH"]) {
                    let has = |k: usize| columns[k].split(' ').nth(quad) == Some(state);
                    let rivals: String = (1..4).filter(|&k| has(k)).map(|k| RULES[k]).collect();
                    if has(0) {
                        mark(r, GREEN, "");
                    } else if !rivals.is_empty() {
                        mark(r, RED, &rivals);
                    }
                    mark(inner(r), YELLOW, "");
                }
            }
        }
    }
    if ["C0", "A1"].contains(&c.name) {
        mark(inner(base_rect(at)), YELLOW, "");
    }
    if c.name.starts_with('Q') {
        let (i, color) = if c.name == "QE" { (0, GREEN) } else { (1, RED) };
        m.shapes = vec![(q.body[i].clone(), color), (q.arrows[i].clone(), YELLOW)];
    }
    m
}

/// A picture with the judge's places over it: every card 4 times as big
/// (`looks-<card>`; white its search box, green what Moonglow's verdict
/// needs, red a rival's place, yellow what must be seen or gone, cyan the
/// gate's places and their 2 px), and all of them on one sheet (`looks`).
/// Everything is taken from the functions the judge reads with.
fn looks(img: &Rgba, q: &Quiver) -> Vec<(String, Rgba)> {
    let mut out: Vec<(String, Rgba)> = CARDS
        .iter()
        .map(|c| (format!("looks-{}", c.name.to_ascii_lowercase()), look(img, c, q)))
        .collect();
    let w = out.iter().map(|t| t.1.width).max().unwrap() + 8;
    let h = out.iter().map(|t| t.1.height).max().unwrap() + 8;
    let mut sheet = Rgba::new(w * 5, h * out.len().div_ceil(5) as u32);
    for (i, (_, tile)) in out.iter().enumerate() {
        let (x0, y0) = (i as u32 % 5 * w, i as u32 / 5 * h);
        for y in 0..tile.height {
            for x in 0..tile.width {
                let p = tile.pixel(x, y);
                dot(&mut sheet, (x0 + x) as i32, (y0 + y) as i32, [p[0], p[1], p[2]]);
            }
        }
    }
    for p in sheet.data.chunks_mut(4) {
        p[3] = 255;
    }
    out.push(("looks".into(), sheet));
    out
}

fn look(img: &Rgba, c: &Card, q: &Quiver) -> Rgba {
    let m = marks(c, q);
    let edge = |k: usize, most: bool| {
        let of = m.boxes.iter().map(|b| b.0[k]);
        if most { of.max().unwrap() + 12 } else { of.min().unwrap() - 12 }
    };
    let [l, t, r, b] = [edge(0, false), edge(1, false), edge(2, true), edge(3, true)];
    let mut out = Rgba::new(((r - l) * ZOOM) as u32, ((b - t) * ZOOM) as u32);
    for y in 0..out.height as i32 {
        for x in 0..out.width as i32 {
            let (sx, sy) = (l + x / ZOOM, t + y / ZOOM);
            let inside = (0..SIZE.0 as i32).contains(&sx) && (0..SIZE.1 as i32).contains(&sy);
            let p = if inside { img.pixel(sx as u32, sy as u32) } else { [0; 4] };
            dot(&mut out, x, y, [p[0], p[1], p[2]]);
        }
    }
    // (A shape: a dot in each of its pixels.)
    for (shape, color) in &m.shapes {
        for (x, y) in shape {
            dot(&mut out, (x - l) * ZOOM + 2, (y - t) * ZOOM + 2, *color);
        }
    }
    for (i, (rect, color, name)) in m.boxes.iter().enumerate() {
        let [x0, y0, x1, y1] =
            [rect[0] - l, rect[1] - t, rect[2] - l, rect[3] - t].map(|v| v * ZOOM);
        for x in x0..x1 {
            dot(&mut out, x, y0, *color);
            dot(&mut out, x, y1 - 1, *color);
        }
        for y in y0..y1 {
            dot(&mut out, x0, y, *color);
            dot(&mut out, x1 - 1, y, *color);
        }
        // (Two names of one place, one over the other.)
        let under = m.boxes[..i].iter().filter(|o| o.0 == *rect && !o.2.is_empty()).count() as i32;
        write(&mut out, [x0 + 3, y0 + 3 + 14 * under], name, *color);
    }
    for (i, _) in PLACES.iter().enumerate().filter(|(_, p)| p.0 == c.name) {
        let [x, y] = gate::place(&Lens::ours(), i);
        let (x, y) = ((x - l as f32) * ZOOM as f32, (y - t as f32) * ZOOM as f32);
        for step in 0..120 {
            let (sin, cos) = (step as f32 / 120.0 * std::f32::consts::TAU).sin_cos();
            let radius = 2.0 * ZOOM as f32;
            dot(&mut out, (x + radius * cos) as i32, (y + radius * sin) as i32, CYAN);
        }
        dot(&mut out, x as i32, y as i32, CYAN);
    }
    write(&mut out, [4, 4], c.name, WHITE);
    out
}

fn dot(img: &mut Rgba, x: i32, y: i32, rgb: [u8; 3]) {
    if (0..img.width as i32).contains(&x) && (0..img.height as i32).contains(&y) {
        let i = (y as usize * img.width as usize + x as usize) * 4;
        img.data[i..i + 3].copy_from_slice(&rgb);
        img.data[i + 3] = 255;
    }
}

/// Letters three pixels by five, each twice as big.
fn write(img: &mut Rgba, at: [i32; 2], text: &str, rgb: [u8; 3]) {
    const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'_";
    // (A row a digit, the top one first; its bits from the left.)
    const ROWS: [u16; 38] = [
        0o25755, 0o65656, 0o34443, 0o65556, 0o74647, 0o74644, 0o34553, 0o55755, 0o72227, 0o11152,
        0o55655, 0o44447, 0o57755, 0o65555, 0o25552, 0o65644, 0o25563, 0o65655, 0o34216, 0o72222,
        0o55557, 0o55552, 0o55775, 0o55255, 0o55222, 0o71247, 0o75557, 0o26227, 0o61247, 0o61216,
        0o55711, 0o74616, 0o34652, 0o71222, 0o25252, 0o25316, 0o22000, 0o00007,
    ];
    for (i, letter) in text.to_ascii_uppercase().chars().enumerate() {
        let Some(k) = LETTERS.find(letter) else { continue };
        for bit in (0..15).filter(|bit| (ROWS[k] >> (14 - bit)) & 1 == 1) {
            let (x, y) = (at[0] + i as i32 * 8 + bit % 3 * 2, at[1] + bit / 3 * 2);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                dot(img, x + dx, y + dy, rgb);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The checks of this file itself.

/// The models' text is what the cards mean, and Moonglow reads it.
#[test]
fn custom_creature_models() {
    let files = authored();
    for (name, data) in files.iter().filter(|(n, _)| n.ends_with(".mdl")) {
        let m = Model::read(data).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(name.len() <= 20 && format!("{}.mdl", m.name.to_ascii_lowercase()) == *name);
    }
    let text = |k: usize| {
        let name = format!("mgc_k{k}.mdl");
        files.iter().find(|(n, _)| *n == name).unwrap().1.clone()
    };
    for (k, letters) in ROWS.iter().enumerate() {
        let t = text(k);
        let at = t.windows(11).position(|w| w == b"weights 16\n").unwrap() + 10;
        // (Each letter four lines, each line's end included.)
        let mut expected = vec![b'\n'];
        for c in letters.chars() {
            let line: &[u8] = match c {
                'A' => b"    ba 1\n",
                'B' => b"    bb 1\n",
                'S' => b"\x20\x20\x20\x20\n",
                _ => b"\n",
            };
            expected.extend(line.repeat(4));
        }
        expected.extend(b"  shininess 1\n".repeat(4));
        expected.extend(b"endnode\n");
        assert!(t[at..].starts_with(&expected), "{letters}");
        let has = |w: &[u8]| t.windows(w.len()).any(|x| x == w);
        assert_eq!(has(b"\n\x20\x20\x20\x20\n"), letters.contains('S'));
        assert_eq!(has(b"\n\n"), letters.contains('E'));
        assert!(!t.contains(&b'\r'));
    }
    let mixed = String::from_utf8(text(7)).unwrap();
    assert!(mixed.contains("weights 16\n    ba 1\n    \n    ba 1\n    ba 1\n"));
    // Every rectangle is in the picture.
    for c in &CARDS {
        let [l, t, r, b] = grown(card_rect(c.at), 6);
        assert!(l > 0 && t > 0 && r < SIZE.0 as i32 && b < SIZE.1 as i32, "{}", c.name);
    }
    // Nothing of another card, wherever a rule may put it, is in a rule 1
    // card's search box (a pixel round it added).
    for name in ["A1", "A2"] {
        let [l, t, r, b] = ground(find(name).at, EAST);
        for c in CARDS.iter().filter(|c| c.name != name) {
            for shape in shapes(c) {
                let [l1, t1, r1, b1] = grown(shape, 1);
                let apart = r1 <= l || l1 >= r || b1 <= t || t1 >= b;
                assert!(apart, "{}'s {shape:?} in {name}'s [{l}, {t}, {r}, {b}]", c.name);
            }
        }
    }
    // The design's own figures of the places (figures-6, section 3).
    assert_eq!(quads([13.0, 31.0], 0)[0], [265, 173, 279, 184]);
    assert_eq!(card_rect([21.0, 23.0]), [541, 326, 564, 345]);
    assert_eq!(card_rect(find("S4").at), [498, 438, 526, 458]);
}

/// Every rectangle a card's pixels may be in.
fn shapes(c: &Card) -> Vec<Rect> {
    match c.kind {
        Placeable("mgc_p2") => {
            vec![rect(c.at, [-0.25, -0.05], [0.0, 0.3]), rect(c.at, [0.0, 0.3], [0.0, 2.1])]
        }
        // (The stock quivers: figures-6's boxes, section 4.)
        Placeable("c_quiver_empty") => vec![[162, 416, 204, 464]],
        Placeable("c_quiver") => vec![[256, 416, 300, 464]],
        Placeable(_) => vec![card_rect(c.at)],
        Whole("mgc_s0") => vec![base_rect(c.at), foot_rect(c.at, [0.25, 0.6])],
        Whole("mgc_s2") => FEET.iter().map(|(_, f)| foot_rect(c.at, *f)).collect(),
        Whole("mgc_k7") => vec![rect(c.at, [-0.4, 0.4], [0.0, 1.0])],
        Whole(_) => (0..3).flat_map(|q| quads(c.at, q)).collect(),
        Parts("X", _) => FEET.iter().map(|(_, f)| foot_rect(c.at, *f)).collect(),
        Parts(..) => [PELVIS, HEAD]
            .into_iter()
            .chain(ROOTS.map(|(_, at)| at))
            .map(|at| cube(at, c.at, 0.17))
            .collect(),
    }
}

/// The module builds with the install's tables, its script compiles, and the
/// stock quiver's shape is as the design has it (figures-6, section 4).
#[test]
fn custom_creature_module() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let Built { mut r, stages, .. } = build("custom_creature_module");
    r.save(&script(), SETTINGS);
    let kept = |g: &Gff, list: &str| g.root.list(list).map_or(0, <[Struct]>::len);
    let lists = ["Creature List", "Placeable List"];
    assert_eq!(lists.map(|l| kept(&r.git, l)), [5, 5]);
    assert_eq!(lists.map(|l| kept(&stages[4], l)), [14, 11]);
    for (n, git) in stages.iter().enumerate() {
        let made = CARDS.iter().filter(|c| c.stage <= n + 1).count();
        assert_eq!(lists.map(|l| kept(git, l)).iter().sum::<usize>(), made, "stage {}", n + 1);
    }
    let q = Quiver::of(&r.game);
    let near = |m: &Mask, n: usize| assert!(m.len().abs_diff(n) <= 4, "{} px, not {n}", m.len());
    near(&q.body[0], 718);
    near(&q.body[1], 712);
    near(&q.arrows[0], 116);
    near(&q.arrows[1], 116);
}

/// A picture that nothing is drawn on.
fn blank() -> Rgba {
    Rgba { width: SIZE.0, height: SIZE.1, data: vec![90; (SIZE.0 * SIZE.1 * 4) as usize] }
}

fn paint(img: &mut Rgba, r: Rect, color: char) {
    let rgb = match color {
        'R' => [255, 0, 0],
        'G' => [0, 255, 0],
        'B' => [0, 0, 255],
        'M' => [255, 0, 255],
        'W' => [255; 3],
        _ => [90; 3],
    };
    for (x, y) in pixels(r) {
        let i = ((y * SIZE.0 + x) * 4) as usize;
        img.data[i..i + 3].copy_from_slice(&rgb);
    }
}

/// The square of a chain's card, its foot at `foot`.
fn foot_rect(at: [f32; 2], [x, z]: [f32; 2]) -> Rect {
    rect(at, [x, x + 0.3], [z, z + 0.3])
}

fn cube([x, z]: [f32; 2], at: [f32; 2], h: f32) -> Rect {
    rect(at, [x - h, x + h], [z - h, z + h])
}

fn paint_skin(img: &mut Rgba, at: [f32; 2], triple: &str) {
    for (q, state) in triple.split(' ').enumerate() {
        match state {
            "low" => paint(img, quads(at, q)[0], ['R', 'G', 'B'][q]),
            "HIGH" => paint(img, quads(at, q)[1], ['R', 'G', 'B'][q]),
            _ => {}
        }
    }
}

/// Quivers' shapes made up: boxes where the design has the stock one's.
fn made_up() -> Quiver {
    let fill = |r: Rect| pixels(r).map(|(x, y)| (x as i32, y as i32)).collect::<Mask>();
    let of = |x: i32| (fill([x, 423, x + 29, 464]), fill([x + 29, 416, x + 42, 429]));
    let ((b0, a0), (b1, a1)) = (of(162), of(257));
    Quiver { body: [b0, b1], arrows: [a0, a1] }
}

/// Moonglow's own column painted: every stage's card.
fn painted_moonglow(q: &Quiver) -> Rgba {
    painted_stage(q, 5)
}

/// Moonglow's own column painted: the cards of the stages up to `stage`.
fn painted_stage(q: &Quiver, stage: usize) -> Rgba {
    let mut img = blank();
    for c in CARDS.iter().filter(|c| c.stage <= stage) {
        let at = c.at;
        match c.name {
            "C0" => {
                paint(&mut img, base_rect(at), 'B');
                paint(&mut img, foot_rect(at, [0.25, 0.6]), 'G');
            }
            "A1" => {
                paint(&mut img, base_rect(at), 'B');
                paint(&mut img, foot_rect(at, FEET[0].1), 'G');
            }
            "A2" => paint(&mut img, foot_rect(at, FEET[0].1), 'G'),
            "P6" => paint(&mut img, foot_rect(at, [0.0, 1.8]), 'R'),
            "T16" | "T17" | "T20" => paint(&mut img, card_rect(at), 'G'),
            "TN" => paint(&mut img, card_rect(at), 'W'),
            "S1" | "S2" | "S3" | "S4" => paint(&mut img, card_rect(at), 'M'),
            "BC" => paint_skin(&mut img, at, "low HIGH low"),
            // (Its whole square: not judged, and there for the chooser.)
            "MX" => paint(&mut img, rect(at, [-0.4, 0.4], [0.2, 1.0]), 'R'),
            "QE" => {
                for &(x, y) in q.body[0].iter().chain(&q.arrows[0]) {
                    paint(&mut img, [x, y, x + 1, y + 1], 'G');
                }
            }
            "PC" | "PM" | "PH" => {
                let worn = match c.name {
                    "PC" => &[('R', PELVIS, 0.17), ('B', CHEST, 0.12), ('G', HEAD, 0.12)][..],
                    "PM" => &[('B', CHEST, 0.12), ('G', HEAD, 0.12)],
                    _ => &[('B', CHEST, 0.12), ('G', PELVIS, 0.17)],
                };
                for (color, node, h) in worn {
                    paint(&mut img, cube(*node, at, *h), *color);
                }
            }
            name => {
                if let Some((_, triples)) = SKINS.iter().find(|s| s.0 == name) {
                    paint_skin(&mut img, at, triples[0]);
                }
            }
        }
    }
    img
}

/// A run's pictures, each the stage it is drawn of and the sentinels left
/// out of it.
type Sequence = Vec<(usize, &'static [&'static str])>;

/// What the stage chooser must choose of sequences made up of the five
/// stages' pictures.
fn sequences() -> Vec<(&'static str, Sequence, [Option<usize>; 5])> {
    let run = |without: &'static [&'static str]| -> Sequence {
        (1..=5).flat_map(|n| [(n, without); 2]).collect()
    };
    let full = || run(&[]);
    let with = |at: usize, more: &[(usize, &'static [&'static str])]| -> Sequence {
        let mut s = full();
        drop(s.splice(at..at, more.iter().copied()));
        s
    };
    let none: &'static [&'static str] = &[];
    let all = [Some(1), Some(3), Some(5), Some(7), Some(9)];
    let but = |stages: &[usize]| {
        let mut out = all;
        stages.iter().for_each(|s| out[s - 1] = None);
        out
    };
    let mut once = full();
    once.remove(2);
    vec![
        ("as they are", full(), all),
        ("S1 missing, row 31 drawn", run(&["S1"]), but(&[2])),
        ("S2 missing", run(&["S2"]), but(&[3])),
        ("S3 missing", run(&["S3"]), but(&[4])),
        ("S4 missing", run(&["S4"]), but(&[5])),
        ("S1 and S3 missing", run(&["S1", "S3"]), but(&[2, 4])),
        ("S2 and S3 missing", run(&["S2", "S3"]), but(&[3, 4])),
        ("all four missing", run(&["S1", "S2", "S3", "S4"]), but(&[2, 3, 4, 5])),
        ("S1 late", with(2, &[(2, &["S1"][..]); 2]), [1, 5, 7, 9, 11].map(Some)),
        ("S2 late", with(4, &[(3, &["S2"][..]); 2]), [1, 3, 7, 9, 11].map(Some)),
        ("S4 late", with(8, &[(5, &["S4"][..]); 2]), [1, 3, 5, 7, 11].map(Some)),
        ("a stale picture of stage 3", with(8, &[(3, none)]), [1, 3, 8, 7, 10].map(Some)),
        ("a stale picture of stage 1", with(8, &[(1, none)]), [8, 3, 5, 7, 10].map(Some)),
        ("stage 2 in one picture", once, [Some(1), None, Some(4), Some(6), Some(8)]),
        ("no picture changed", vec![(1, none); 3], [Some(2), None, None, None, None]),
        ("no picture", Vec::new(), [None; 5]),
    ]
}

/// The sequences of which the stage chooser does not choose what it must.
fn stage_faults(stages: &[Rgba; 5], q: &Quiver) -> Vec<String> {
    let mut out = Vec::new();
    for (name, of, expected) in sequences() {
        let pictures: Vec<Rgba> = (of.iter())
            .map(|&(stage, without)| {
                let mut img = stages[stage - 1].clone();
                for s in without {
                    paint(&mut img, grown(card_rect(find(s).at), 3), ' ');
                }
                img
            })
            .collect();
        let chosen = choose(&pictures, q);
        if chosen != expected {
            out.push(format!("{name}: {chosen:?}, not {expected:?}"));
        }
    }
    out
}

/// The judge on pictures painted as each rule draws its cards, on those it
/// must not pass, and on a run where no picture changed.
#[test]
fn custom_creature_judge() {
    let q = made_up();
    let empty = blank();
    let img = painted_moonglow(&q);
    let Ok(ok) = gate::pass(&img) else { panic!("the gate refuses Moonglow's column") };
    let verdicts = judge(&ok, [Some(&img); 5], Some(&empty), &q);
    for ((line, (verdict, numbers)), (_, expected)) in verdicts.iter().zip(MOONGLOW) {
        assert_eq!(verdict, expected, "{line}: {numbers}");
    }
    let says = summary(&verdicts);
    assert_eq!(says[0], "the controls of stage 1 hold");
    assert!(says[1].ends_with("all fail"), "{says:?}");
    assert!(says.contains(&"the skins' rule: ['M'] (heights told: true)".to_string()), "{says:?}");
    // A picture with nothing painted has no card in place.
    for (line, (verdict, _)) in judge(&ok, [Some(&empty); 5], Some(&empty), &q) {
        let told = ["in place", "seen", "green", "R0", "M"].contains(&verdict.as_str());
        assert!(!told, "{line}: {verdict}");
    }
    // Rule 1, in both cards; a place between two rules is neither's.
    // No answer of it voids anything: the run is judged, the card's own line
    // says the rule, every other line is as it was.
    let four = painted_stage(&q, 4);
    let answered = |drawn: &Rgba, name: &str, verdict: &str| {
        let stages = [Some(drawn), Some(drawn), Some(drawn), Some(&four), Some(drawn)];
        let Ok((v, says)) = judged(&ok, stages, &q, &[]) else {
            panic!("{name}, {verdict}: the run is void")
        };
        assert!(says.iter().all(|s| !s.contains("VOID")), "{name}, {verdict}: {says:?}");
        for ((line, s), (_, expected)) in v.iter().zip(MOONGLOW) {
            let expected = if *line == name { verdict } else { expected };
            assert_eq!(s.0, expected, "{line}, with {name} at {verdict}");
        }
    };
    for name in ["A1", "A2"] {
        let at = find(name).at;
        for (rule, foot) in FEET {
            let mut img = img.clone();
            paint(&mut img, foot_rect(at, FEET[0].1), ' ');
            paint(&mut img, foot_rect(at, foot), 'G');
            assert_eq!(chain(&img, at).0, rule, "{name}");
            answered(&img, name, rule);
            // (The judge is not blind: keys scaled, and keys times 1, are
            // not taken for one another.)
            let blind = match rule {
                "R0" => chain(&img, at).0 == "none",
                "none" => chain(&img, at).0 == "R0",
                _ => false,
            };
            assert!(!blind, "{name}");
        }
        let mut far_off = blank();
        paint(&mut far_off, foot_rect(at, [0.0, 1.9]), 'G');
        assert_eq!(chain(&far_off, at).0, "?");
        // (Halfway between `owner too` and `none`: within 6 px of both.)
        let rivals = ["owner too", "none"].map(|r| FEET.iter().find(|f| f.0 == r).unwrap().1);
        let [[x0, z0], [x1, z1]] = rivals;
        let mut between = img.clone();
        paint(&mut between, foot_rect(at, FEET[0].1), ' ');
        paint(&mut between, foot_rect(at, [(x0 + x1) / 2.0, (z0 + z1) / 2.0]), 'G');
        let (_, m) = middle(&between, ground(at, EAST), 'G');
        assert!(rivals.iter().all(|f| far(m, square(*f, at)) <= 6.0), "{name}: {m:?}");
        assert_eq!(chain(&between, at).0, "?", "{name}");
        answered(&between, name, "?");
    }
    // Rule 2.
    for (name, others) in
        [("PM", [('B', CHEST), ('G', HEAD)]), ("PH", [('B', CHEST), ('G', PELVIS)])]
    {
        let at = find(name).at;
        for (place, node) in ROOTS {
            let mut img = img.clone();
            paint(&mut img, cube(node, at, 0.17), 'R');
            assert_eq!(parts(&img, at, others).0, format!("red at {place}"), "{name}");
        }
        let mut few = img.clone();
        let [x, y] = screen(at[0], at[1], 0.0).map(|v| v as i32);
        paint(&mut few, [x, y - 12, x + 5, y - 8], 'R');
        assert_eq!(parts(&few, at, others).0, FEW_RED);
        // (60 and more, none of them by a root.)
        paint(&mut few, [x + 20, y - 22, x + 30, y - 8], 'R');
        paint(&mut few, rect(at, [0.83, 1.0], [0.3, 1.7]), 'R');
        let apart = parts(&few, at, others).0;
        assert_eq!(apart, "?");
        let mut none = img.clone();
        paint(&mut none, ground(at, 1.0), ' ');
        assert_eq!(parts(&none, at, others).0, "whole creature gone");
        paint(&mut none, cube(others[1].1, at, 0.12), others[1].0);
        assert_eq!(parts(&none, at, others).0, "stops there");
    }
    // Rule 3.
    for (color, verdict) in
        [('R', "red"), ('G', "green"), ('B', "blue"), ('W', "as TN"), (' ', "?")]
    {
        let mut img = img.clone();
        paint(&mut img, card_rect(find("T17").at), color);
        assert_eq!(bitmap(&img, find("T17").at).0, verdict);
    }
    // (TN not drawn: nothing is as TN, the colors are as they were. TN in a
    // color 25 off the ground's is not told, 26 off it is.)
    for (tn, told) in [(90u8, false), (115, false), (116, true), (65, false), (64, true)] {
        let mut img = img.clone();
        for name in ["TN", "T17"] {
            for (x, y) in pixels(card_rect(find(name).at)) {
                let at = ((y * SIZE.0 + x) * 4) as usize;
                img.data[at..at + 3].copy_from_slice(&[tn; 3]);
            }
        }
        for name in ["TN", "T17"] {
            let expected = if told { "as TN" } else { NOT_TOLD };
            assert_eq!(bitmap(&img, find(name).at).0, expected, "{name} at {tn}");
        }
        assert_eq!(bitmap(&img, find("T16").at).0, "green");
        paint(&mut img, card_rect(find("T17").at), 'G');
        assert_eq!(bitmap(&img, find("T17").at).0, "green");
    }
    // Rules 4a and 4b: each rule's column, with the heights and without.
    for (i, rule) in RULES.iter().enumerate() {
        for heights in [true, false] {
            let plain = |s: &str| if heights { s.to_string() } else { s.replace("HIGH", "low") };
            let mut img = img.clone();
            for (name, triples) in SKINS.into_iter().chain([("BC", ["low HIGH low"; 4])]) {
                paint(&mut img, ground(find(name).at, 1.0), ' ');
                paint_skin(&mut img, find(name).at, &plain(triples[i]));
            }
            let verdicts = judge(&ok, [Some(&img); 5], Some(&empty), &q);
            let says = summary(&verdicts);
            let line = format!("the skins' rule: [{rule:?}] (heights told: {heights})");
            assert!(says.contains(&line), "{rule} {heights}: {says:?}");
        }
    }
    // Rule 4c: whatever is drawn of MX, every number of columns of its square
    // and then beside it, no verdict of it, and nothing else changes.
    let [l, t, r, b] = rect(find("MX").at, [-0.4, 0.4], [0.2, 1.0]);
    let without = says.iter().filter(|s| **s != MX).all(|s| !s.contains("MX"));
    assert!(without && says.iter().filter(|s| **s == MX).count() == 1, "{says:?}");
    for drawn in (0..=r - l).map(|w| [l, t, l + w, b]).chain([[l - 10, t, r + 10, b]]) {
        let mut mx = img.clone();
        paint(&mut mx, ground(find("MX").at, 1.0), ' ');
        paint(&mut mx, drawn, 'R');
        let v = judge(&ok, [Some(&mx); 5], Some(&empty), &q);
        assert!(v.iter().all(|(line, _)| *line != "MX"), "{drawn:?}");
        assert_eq!(v, verdicts, "{drawn:?}");
        assert_eq!(summary(&v), says, "{drawn:?}");
    }
    // The quivers: gone above; drawn whole, by its body, by its body 3 px up.
    let shapes =
        [(0, true, "E"), (0, false, "body only"), (3, false, "lines after the stray one lost")];
    for (up, arrows, verdict) in shapes {
        let mut img = img.clone();
        let none = Mask::new();
        for &(x, y) in q.body[1].iter().chain(if arrows { &q.arrows[1] } else { &none }) {
            paint(&mut img, [x, y - up, x + 1, y - up + 1], 'G');
        }
        assert_eq!(quivers(&img, &empty, &q)[1].0, verdict);
    }
    assert!(quivers(&empty, &empty, &q)[1].0.starts_with("VOID"));
    // What must fail, passed: the judge says so.
    let mut blind = img.clone();
    paint(&mut blind, card_rect(find("TN").at), 'G');
    let mut sp = img.clone();
    paint(&mut sp, ground(find("BC").at, 1.0), ' ');
    paint_skin(&mut sp, find("BC").at, SKINS[0].1[1]);
    for (i, img) in [blind, sp].iter().enumerate() {
        let says = summary(&judge(&ok, [Some(img); 5], Some(&empty), &q));
        let passed = [0, 1].map(|k| k == i);
        assert!(says[1].ends_with(&format!("WHOLE RUN VOID: passed {passed:?}")), "{says:?}");
    }
    // A control that does not hold voids what rests on it, and no more.
    let voided = |verdicts: &Verdicts| -> Vec<&'static str> {
        verdicts.iter().filter(|(_, s)| s.0.starts_with("VOID")).map(|(line, _)| *line).collect()
    };
    let row = ["SP", "EM", "WS", "WE", "LS", "LE"];
    for (control, cards) in [("PC", &["PM", "PH"][..]), ("BC", &row), ("QE", &["QF"])] {
        let mut v = verdicts.clone();
        v.iter_mut().find(|(line, _)| *line == control).unwrap().1.0 = "?".into();
        dependents(&mut v);
        let mut said = voided(&v);
        said.sort();
        let mut cards = cards.to_vec();
        cards.sort();
        assert_eq!(said, cards, "{control}");
    }
    let mut v = verdicts.clone();
    dependents(&mut v);
    assert!(voided(&v).is_empty() && v == verdicts);
    // A stage of no picture: its own cards; with stage 2, row 31; with stage
    // 4, the quivers, which have nothing to be compared with.
    for (gone, cards) in [
        (2, &["EM", "LE", "LS", "S1", "SP", "WE", "WS"][..]),
        (3, &["PM", "S2"]),
        (4, &["PH", "QE", "QF", "S3"]),
        (5, &["QE", "QF", "S4"]),
    ] {
        let mut stages = [Some(&img), Some(&img), Some(&img), Some(&empty), Some(&img)];
        // (Stage 4's picture: no quiver yet.)
        let four = painted_stage(&q, 4);
        stages[3] = Some(&four);
        stages[gone - 1] = None;
        let Ok((v, says)) = judged(&ok, stages, &q, &[]) else { panic!("stage {gone}") };
        let mut said = voided(&v);
        said.sort();
        assert_eq!(said, cards, "stage {gone}");
        assert_eq!(says.iter().any(|s| s.contains("skins' rule: VOID")), gone == 2, "{says:?}");
    }
    // A void run has no verdict.
    let Err(why) = judged(&ok, [Some(&empty); 5], &q, &[]) else { panic!("an empty run") };
    assert!(why.iter().all(|w| w.contains("WHOLE RUN VOID")), "{why:?}");
}

/// What is wrong with the camera of a source text: a name of the fitted
/// camera, its figures out of the wrong cameras' table and the cards' places,
/// a camera made elsewhere, or the module's order and its log line come back.
fn camera_faults(source: &str) -> Vec<String> {
    let names = [
        ["FIT", "_"],
        ["reference_", "camera"],
        ["fitted_", "camera"],
        ["GAME", "_"],
        ["MG_", "CAM"],
        ["order", "ed"],
    ]
    .map(|n| n.concat());
    let figures = [["4", "8"], ["1", "9"]].map(|n| n.concat());
    // (A number is a word of its own: with a point and zeros, or `f32`, too.)
    let figure = |line: &str| {
        line.split(|c: char| !(c.is_ascii_alphanumeric() || "._".contains(c))).any(|word| {
            let word = word.trim_end_matches("f32").trim_end_matches('_');
            let (whole, rest) = word.split_once('.').unwrap_or((word, ""));
            figures.iter().any(|f| whole == f) && rest.chars().all(|c| c == '0')
        })
    };
    let (mut out, mut table) = (Vec::new(), false);
    for (i, line) in source.lines().enumerate() {
        match line.trim() {
            "// WRONG CAMERAS: BEGIN" => table = true,
            "// WRONG CAMERAS: END" => table = false,
            _ => {}
        }
        for name in names.iter().filter(|n| line.contains(n.as_str())) {
            out.push(format!("{}: {name}", i + 1));
        }
        let place = line.trim_start().starts_with("card(\"");
        let makes = line.contains(&["Camera::", "game("].concat());
        let wrong = figure(line) && !place || makes && !line.contains("VIEW.0, VIEW.1, VIEW.2");
        if wrong && !table {
            out.push(format!("{}: {}", i + 1, line.trim()));
        }
    }
    out
}

/// The judge's camera is design 6's, in one place. The module's is a constant
/// of its own, run 1's, given at once: no order of it and no line of the log's
/// (run 2 draws the client's own entry view).
#[test]
fn custom_creature_camera() {
    let source = include_str!("custom_creature.rs");
    assert_eq!(camera_faults(source), [""; 0]);
    assert_eq!(source.matches(&["fn came", "ra()"].concat()).count(), 1);
    for line in [
        ["let c = reference_", "camera();"],
        ["let c = fitted_", "camera(p, f, h, d, t);"],
        ["const FOV: f32 = FIT", "_FOV;"],
        ["const FOV: f32 = Camera::GAME", "_FOV;"],
        ["Camera::", "game(PLAYER, 90.0, 20.0, 50.0, 1.25, 45.0)"],
        ["enter(&body, (90.0, 1", "9.0, 50.0))"],
        ["const FOV: f32 = 4", "8f32;"],
        ["let (fov, distance) = (4", "8., 20.0);"],
        ["    body += \"LogLine(\\\"MG_", "CAM 90.0 20.0 50.0\\\");\";"],
        ["if !order", "ed(&log) {"],
        ["fn order", "ed_as() -> String {"],
    ] {
        assert_eq!(camera_faults(&line.concat()).len(), 1, "{line:?}");
    }
    let c = camera();
    let target = Vec3::new(20.0, 20.0, 1.25);
    let (sin, cos) = 40f32.to_radians().sin_cos();
    assert!((c.target - target).length() < 1e-4, "the focus: {}", c.target);
    let eye = target + 20.0 * Vec3::new(0.0, -cos, sin);
    assert!((c.eye - eye).length() < 1e-4, "yaw, distance, pitch: {}", c.eye);
    assert!((c.fov_y - 45f32.to_radians()).abs() < 1e-6, "the field of view");
    assert_eq!((VIEW, PLAYER), ((90.0, 20.0, 50.0), Vec3::new(20.0, 20.0, 0.0)));
    assert_eq!(ENTRY, (90.0, 12.0, 45.0));
    assert_eq!(source.matches(&["const ENT", "RY:"].concat()).count(), 1);
    assert_eq!(source.matches(&["enter", "(&logged(&body), ENTRY)"].concat()).count(), 1);
    assert_eq!(source.matches(&["enter", "(&"].concat()).count(), 2, "that and the list's above");
    let script = script();
    assert_eq!(script.matches("SetCameraFacing(").count(), 1);
    let line = "SetCameraFacing(90.0, 12.0, 45.0, CAMERA_TRANSITION_TYPE_SNAP)";
    let at = script.lines().find(|l| l.contains("SetCameraFacing(")).unwrap();
    assert!(at.contains(line) && !at.contains("DelayCommand("), "{at}");
    for gone in [["MG_", "CAM"], ["order", "ed"]] {
        assert!(!script.contains(&gone.concat()), "{gone:?}");
    }
}

/// The rectangle painted for the gate's place `i`.
fn place_rect(i: usize) -> Rect {
    let (card, color, [x, z]) = PLACES[i];
    let at = find(card).at;
    match card {
        "T16" | "T20" => card_rect(at),
        "PC" => cube([x, z], at, if color == 'R' { 0.17 } else { 0.12 }),
        _ => foot_rect(at, [x - 0.15, z - 0.15]),
    }
}

/// A picture moved by whole pixels.
fn moved(img: &Rgba, [dx, dy]: [i32; 2]) -> Rgba {
    let mut out = blank();
    for (x, y) in pixels([0, 0, SIZE.0 as i32, SIZE.1 as i32]) {
        let p = img.pixel(x, y);
        dot(&mut out, x as i32 + dx, y as i32 + dy, [p[0], p[1], p[2]]);
    }
    out
}

/// The camera's gate on painted pictures: each place alone moved 3 px is
/// refused, moved 1 px is let through, missing is refused; and each wrong
/// camera.
#[test]
fn custom_creature_gate() {
    let img = painted_stage(&made_up(), 1);
    assert!(gate::read(&img, &Lens::ours()).within(1.0));
    let sides = [[1, 0], [-1, 0], [0, 1], [0, -1]];
    for (i, (card, color, _)) in PLACES.into_iter().enumerate() {
        let mut without = img.clone();
        paint(&mut without, place_rect(i), ' ');
        let g = gate::read(&without, &Lens::ours());
        assert!(g.void() && g.said().contains("none"), "{card} {color} missing");
        for [x, y] in sides {
            for (by, void) in [(1, false), (3, true)] {
                let [l, t, r, b] = place_rect(i);
                let (dx, dy) = (x * by, y * by);
                let mut img = without.clone();
                paint(&mut img, [l + dx, t + dy, r + dx, b + dy], color);
                let g = gate::read(&img, &Lens::ours());
                assert_eq!(g.void(), void, "{card} {color} ({dx}, {dy}): {}", g.said());
                assert_eq!(gate::pass(&img).is_err(), void);
            }
        }
    }
    let (lines, passed) = read_wrongly(|lens| Ok(gate::read(&img, lens)));
    assert!(passed.is_empty(), "{lines}");
    assert_eq!(lines.lines().count(), 16);
    // (A2's square, wherever a rule puts it, is not taken for T16.)
    for (rule, foot) in FEET {
        let mut img = img.clone();
        paint(&mut img, foot_rect(find("A2").at, FEET[0].1), ' ');
        paint(&mut img, foot_rect(find("A2").at, foot), 'G');
        let g = gate::read(&img, &Lens::ours());
        assert!(g.within(1.0), "{rule}: {}", g.said());
    }
    // (And the picture moved whole.)
    assert!(gate::pass(&moved(&img, [3, 0])).is_err());
    assert!(gate::pass(&moved(&img, [0, -1])).is_ok());
}

/// The stage chooser on painted stages.
#[test]
fn custom_creature_stages() {
    let q = made_up();
    let stages = [1, 2, 3, 4, 5].map(|n| painted_stage(&q, n));
    let faults = stage_faults(&stages, &q);
    assert!(faults.is_empty(), "{faults:#?}");
    // (The control made, its sentinel not yet: not the picture before.)
    let mut early = stages[3].clone();
    let [x0, y0, x1, y1] = bounds(&q.body[0]);
    paint(&mut early, [x0, y0, x1, y1], 'G');
    let run = [&stages[3], &stages[3], &early, &early].map(Rgba::clone);
    assert_eq!(choose(&run, &q)[3], Some(1));
    // (Fewer than 40 px of a later stage's color are let through, 40 not.)
    let ([l, ..], [_, t, ..]) = (ground(find("SP").at, 1.0), card_rect(find("SP").at));
    let l = l + 2;
    for (more, chosen) in [(39, Some(1)), (40, None)] {
        let mut img = stages[0].clone();
        paint(&mut img, [l, t, l + more, t + 1], 'G');
        assert_eq!(choose(&[img.clone(), img], &q)[0], chosen, "{more} px");
    }
    // (MX drawn differently in every picture of stage 2 does not void it; any
    // other card of the stage changed by a pixel does.)
    let two = |c: &str| {
        let mut other = stages[1].clone();
        let [l, t, r, b] = ground(find(c).at, 1.0);
        match c {
            "MX" => paint(&mut other, [l, t, r, b], 'R'),
            _ => paint(&mut other, [l, t, l + 1, t + 1], 'B'),
        }
        let run = [&stages[0], &stages[0], &stages[1], &other].map(Rgba::clone);
        choose(&run, &q)[1]
    };
    for c in CARDS.iter().filter(|c| c.stage == 2) {
        assert_eq!(two(c.name), if c.name == "MX" { Some(3) } else { None }, "{}", c.name);
    }
    // (MX's color in a later card's ground is refused as any card's is, and
    // so is a color in its own before its stage.)
    for (stage, c) in [(1, "MX"), (2, "PM")] {
        let mut img = stages[stage - 1].clone();
        paint(&mut img, ground(find(c).at, 1.0), 'R');
        assert_eq!(choose(&[img.clone(), img], &q)[stage - 1], None, "{c}");
    }
    // (A sentinel's ground is searched for magenta alone: 40 px of it off the
    // card's own place are refused; the bed's brick there is not, the whole
    // ground of it, and no more is another card's red.)
    for s in ["S1", "S2", "S3", "S4"] {
        let c = find(s);
        let ([l, t, ..], card) = (ground(c.at, 1.0), card_rect(c.at));
        assert!(t + 2 < card[1]);
        let drawn = |draw: &dyn Fn(&mut Rgba)| {
            let mut img = stages[0].clone();
            draw(&mut img);
            choose(&[img.clone(), img], &q)[0]
        };
        assert_eq!(drawn(&|i| paint(i, [l, t, l + 40, t + 1], 'M')), None, "{s}");
        assert_eq!(drawn(&|i| paint(i, ground(c.at, 1.0), 'R')), Some(1), "{s}");
        let brick = |i: &mut Rgba| {
            for (x, y) in pixels(ground(c.at, 1.0)) {
                let at = ((y * SIZE.0 + x) * 4) as usize;
                i.data[at..at + 3].copy_from_slice(&[127, 100, 78]);
            }
        };
        assert_eq!(drawn(&brick), Some(1), "{s}");
    }
    // (Two pictures that differ only where D's square may be are no twins.
    // This does not depend on A1's and A2's being compared to 1.65 m: P6's and
    // T16's grounds cover that strip, and it would pass without.)
    for name in ["A1", "A2"] {
        let at = find(name).at;
        let [_, t, r, _] = ground(at, EAST);
        let mut other = stages[0].clone();
        paint(&mut other, [r - 1, t, r, t + 1], 'B');
        assert!(r > ground(at, 1.0)[2]);
        assert!(!alike(&stages[0], &other, 1), "{name}");
    }
}

/// A run's folder made up: its pictures (two of each stage), its log and its
/// settings.
fn made_run(dir: &Path, pictures: &[Rgba; 5]) {
    std::fs::create_dir_all(dir.join("user/logs")).unwrap();
    for (i, img) in pictures.iter().flat_map(|p| [p; 2]).enumerate() {
        common::save_png(img, &dir.join(format!("client_{i}.png")));
    }
    let mut log = "[x] MG_PC 20.000 20.000 0.000\n".to_string();
    for c in &CARDS {
        let ([x, y, z], _) = c.stands();
        log += &format!("[x] MG_OBJ {} 1 {x:.3} {y:.3} {z:.3}\n", c.resref());
    }
    std::fs::write(dir.join("user/logs/nwclientLog1.txt"), log).unwrap();
    write_settings(dir, Some(&settings_with(&CAMERA_SETTINGS)));
}

/// The settings with a camera part, between two other tables.
fn settings_with(part: &[&str]) -> String {
    format!("[a]\n\tx = 1\n{}\n[z]\n\ty = 2\n", part.join("\n"))
}

/// A run's settings written, or none.
fn write_settings(dir: &Path, text: Option<&str>) {
    let path = dir.join("user/settings.tml");
    match text {
        Some(text) => std::fs::write(path, text).unwrap(),
        None => std::fs::remove_file(path).unwrap(),
    }
}

/// The settings' camera part, before anything else of a run: run 1's passes
/// whatever stands around it; each line changed, gone or doubled, one more,
/// the part or the file missing is void, and nothing else is said.
#[test]
fn custom_creature_settings() {
    let q = made_up();
    let stages = [1, 2, 3, 4, 5].map(|n| painted_stage(&q, n));
    let dir = scratch_dir("custom_creature_settings");
    made_run(&dir, &stages);
    let judged = |text: Option<&str>| {
        write_settings(&dir, text);
        judge_run(&dir, &q)
    };
    let verdicts = |said: &str| MOONGLOW.iter().all(|(l, _)| said.contains(&format!("\n{l}: ")));
    // (The constant itself, its numbers written again.)
    let numbers: Vec<&str> =
        CAMERA_SETTINGS.iter().filter_map(|l| l.split_once(" = ").map(|(_, v)| v)).collect();
    let zeros = |n: &str, digits: usize| format!("{n}.{}", "0".repeat(digits));
    let expected = [
        "true".into(),
        "true".into(),
        "1".into(),
        zeros("1", 16),
        zeros("3", 16),
        zeros("25", 15),
        zeros("89", 15),
        zeros("1", 16),
        zeros("1", 16),
    ];
    assert_eq!(numbers, expected);
    let whole = settings_with(&CAMERA_SETTINGS);
    let last = format!("[a]\n{}", CAMERA_SETTINGS.join("\n"));
    let first = format!("{}\n", CAMERA_SETTINGS.join("\n"));
    let other = whole.replace("x = 1", "x = 2").replace("y = 2", "y = 3");
    for text in [&whole, &last, &first, &other] {
        let said = judged(Some(text));
        assert!(verdicts(&said) && !said.contains("VOID"), "{text}: {said}");
    }
    let mut wrong = Vec::new();
    for i in 0..CAMERA_SETTINGS.len() {
        let line = CAMERA_SETTINGS[i];
        // (To the letter: a figure, a letter, a space more.)
        for changed in [format!("{line} "), line.to_lowercase() + "1", line[1..].to_string()] {
            let mut part = CAMERA_SETTINGS.map(str::to_string);
            part[i] = changed;
            wrong.push(settings_with(&part.each_ref().map(String::as_str)));
        }
        let mut part = CAMERA_SETTINGS.to_vec();
        part.remove(i);
        wrong.push(settings_with(&part));
        let mut part = CAMERA_SETTINGS.to_vec();
        part.insert(i, line);
        wrong.push(settings_with(&part));
        wrong.push(settings_with(&CAMERA_SETTINGS[..i]));
    }
    let more: Vec<&str> = CAMERA_SETTINGS.into_iter().chain(["\tmore = 1"]).collect();
    wrong.push(settings_with(&more));
    wrong.push(String::new());
    wrong.push(whole.replace('\n', "\r\n"));
    let void = "WHOLE RUN VOID: the settings' camera part\n";
    for text in &wrong {
        assert_eq!(judged(Some(text)), void, "{text}");
    }
    assert_eq!(judged(None), void);
    // (Before any gate: of a run the gate refuses, and of one with no picture
    // and no log, that is what is said.)
    made_run(&dir, &[(); 5].map(|_| blank()));
    assert_eq!(judged(None), void);
    assert!(judged(Some(&whole)).contains("the camera (the worst"));
    let bare = scratch_dir("custom_creature_settings_bare");
    assert_eq!(judge_run(&bare, &q), void);
}

/// A whole run judged: read where it is as it must be, and of a void one only
/// why it is.
#[test]
fn custom_creature_kept() {
    let q = made_up();
    let stages = [1, 2, 3, 4, 5].map(|n| painted_stage(&q, n));
    let dir = scratch_dir("custom_creature_kept");
    let judged = |name: &str, pictures: &[Rgba; 5]| {
        made_run(&dir.join(name), pictures);
        judge_run(&dir.join(name), &q)
    };
    let good = judged("good", &stages);
    for (line, expected) in MOONGLOW {
        assert!(good.contains(&format!("\n{line}: {expected} (")), "{line}: {good}");
    }
    assert!(!good.contains("WHOLE RUN VOID"), "{good}");
    let shifted = stages.each_ref().map(|s| moved(s, [3, 0]));
    let void = judged("shifted", &shifted);
    assert!(
        void.starts_with("WHOLE RUN VOID: the camera (the worst distance ")
            && void.ends_with(" px)\n")
            && void.lines().count() == 1,
        "{void}"
    );
    let empty = [(); 5].map(|_| blank());
    let void = judged("empty", &empty);
    assert_eq!(
        void,
        "WHOLE RUN VOID: the camera (the worst distance none: a place has under 40 px)\n"
    );
    // (A control of stage 1 gone, not one of the gate's.)
    let base = stages.each_ref().map(|s| {
        let mut img = s.clone();
        paint(&mut img, base_rect(find("A1").at), ' ');
        img
    });
    let void = judged("base", &base);
    assert_eq!(void, "WHOLE RUN VOID: the controls [\"A1 base\"]\n");
}

/// A kept run that is not the second client run's is never read with the
/// right camera, and nothing of its cards comes out of a replay.
#[test]
fn custom_creature_replay_refused() {
    let run = format!("client_reading_{RUN}");
    let nudged = |shift| Lens { shift, ..Lens::ours() };
    let right = [Lens::ours(), nudged([0.5, 0.0]), nudged([0.0, -0.9])];
    for folder in [
        "client-1/kept",
        "client-2",
        "client-2/kept/more",
        "client-2/other",
        "client-22/kept",
        "kept/client-2",
        "kept",
        "",
    ] {
        let dir = Path::new("at").join(folder).join(&run);
        for lens in &right {
            assert!(may_read(&dir, lens).is_err(), "{folder}");
        }
        for w in wrong_cameras() {
            assert!(may_read(&dir, &w.lens).is_ok(), "{folder}: {}", w.name);
        }
    }
    let second = Path::new("at/client-2/kept");
    assert!(may_read(&second.join(&run), &Lens::ours()).is_ok());
    assert!(may_read(&second.join("another"), &Lens::ours()).is_err());
    // A run that would pass whole, in run 1's folder and in the second's.
    let q = made_up();
    let stages = [1, 2, 3, 4, 5].map(|n| painted_stage(&q, n));
    let dir = scratch_dir("custom_creature_replay_refused");
    for name in ["client-1", "client-2"] {
        let kept = dir.join(name).join("kept");
        made_run(&kept.join(&run), &stages);
        let (said, passed) = replay(&kept, &q);
        assert!(passed.is_empty(), "{passed:?}");
        if name == "client-2" {
            assert!(said.contains("\nS4: seen (") && said.contains(MX), "{said}");
            continue;
        }
        let lines: Vec<&str> = said.lines().collect();
        assert!(lines[0].starts_with("refused: the right camera"), "{said}");
        let names: Vec<String> = wrong_cameras().into_iter().map(|w| w.name).collect();
        assert_eq!(lines.len(), 1 + names.len(), "{said}");
        for (line, name) in lines[1..].iter().zip(names) {
            let rest = line.strip_prefix(&format!("{name}: ")).unwrap();
            assert!(["VOID", "NOT VOID"].contains(&rest), "{line}");
        }
    }
    assert!(!replay(&dir.join("none"), &q).1.is_empty());
}
