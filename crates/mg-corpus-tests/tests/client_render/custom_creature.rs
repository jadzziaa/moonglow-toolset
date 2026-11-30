//! Custom creatures' rules (the deferred list's "Custom creatures from the
//! Vault and CEP") in one run of the client: a supermodel's position keys
//! scaled, a body part whose node the base lacks, a `bitmap` of more than
//! 16 characters, blank lines among a text skin's `weights`, faces of a
//! vertex no bone weighs, and the game's `c_quiver` (a stray `node` line
//! inside its nodes). Cards of one color north of the player ([`CARDS`]),
//! each judged by its pixels ([`judge`]) against what each rule draws.
//!
//! - `custom_creature_judge`, `_models` and `_module` are checks of
//!   this file itself: no client, no GPU.
//! - [`custom_creature_rules_moonglow`] draws Moonglow's side (a GPU, no
//!   client, no display): `moonglow*.png` and `verdicts.txt` in
//!   `target/test-output/client_reading_custom_creature_moonglow/`. With
//!   `MG_CLIENT_PICTURES` (a kept run's `test-output`), it judges that
//!   run's pictures too, with the same functions.
//! - [`custom_creature_rules`] is the client's run, one start, only with
//!   `MG_CUSTOM_CREATURE_GO` ([`GO`]) and without `MG_CLIENT_PICTURES`.

use super::batch8d::{as_refs, project, reference_camera};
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
    card("S1", 2, Placeable("mgc_mag"), [13.0, 27.0]),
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

/// What Moonglow is to draw of each card, written before it was drawn.
const MOONGLOW: [(&str, &str); 27] = [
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
    ("MX", "M"),
    ("PM", "R0"),
    ("PH", "R0"),
    ("S1", "seen"),
    ("S2", "seen"),
    ("S3", "seen"),
    ("S4", "seen"),
    ("QE", "in place"),
    ("QF", "gone"),
];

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

fn dummy(node: &str, parent: &str, at: [f32; 3]) -> String {
    let [x, y, z] = at;
    format!("node dummy {node}\n  parent {parent}\n  position {x} {y} {z}\nendnode\n")
}

/// An animation holding its nodes still: each (type, name, parent, the
/// place it is keyed at both ends).
fn held(anim: &str, root: &str, nodes: &[(&str, &str, &str, Option<[f32; 3]>)]) -> String {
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
fn model(name: &str, sup: &str, scale: f32, nodes: &[String], anims: &[String]) -> String {
    super::part_emitters::model_with(name, nodes, anims)
        .replace(&format!("setsupermodel {name} NULL"), &format!("setsupermodel {name} {sup}"))
        .replace("setanimationscale 1", &format!("setanimationscale {scale}"))
}

/// The idles: what a creature of one model and one of parts stand in.
const IDLES: [&str; 2] = ["cpause1", "pause1"];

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
/// the area's GITs for Moonglow: all stages, and all but the quivers.
struct Built {
    r: Reading,
    all: Gff,
    before: Gff,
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
    let (mut all, mut before) = (r.git.clone(), r.git.clone());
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
        push(&mut all);
        if !c.name.starts_with('Q') {
            push(&mut before);
        }
        if c.stage == 1 {
            push(&mut r.git);
        }
    }
    Built { r, all, before }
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
fn creature(game: &GameData, row: u32, worn: [bool; 3]) -> Gff {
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
    format!("{functions}{}", enter(&logged(&body), (90.0, 12.0, 45.0)))
}

// ---------------------------------------------------------------------------
// The judge: where things stand in a picture, and what is there.

/// Pixels, left and top inclusive, right and bottom not.
type Rect = [i32; 4];

fn screen(x: f32, y: f32, z: f32) -> [f32; 2] {
    let (px, py) = project(&reference_camera(), Vec3::new(x, y, z), SIZE.0, SIZE.1);
    [px, py]
}

/// The rectangle of an upright card: `x` and `z` from the card's place.
fn rect(at: [f32; 2], x: [f32; 2], z: [f32; 2]) -> Rect {
    let (a, b) = (screen(at[0] + x[0], at[1], z[1]), screen(at[0] + x[1], at[1], z[0]));
    [a[0], a[1], b[0], b[1]].map(|v| v.round() as i32)
}

fn grown([l, t, r, b]: Rect, by: i32) -> Rect {
    [l - by, t - by, r + by, b + by]
}

/// A card's own ground: its row's band, from 1 m west of it to `east` m
/// east. (Row 31's ends above the head of row 27's creature.)
fn ground(at: [f32; 2], east: f32) -> Rect {
    let top = match at[1] as i32 {
        23 => 2.2,
        27 => 2.05,
        _ if at == find("PH").at => 2.05,
        _ => 1.4,
    };
    let [l, _, r, _] = rect(at, [-1.0, east], [0.0, 0.0]);
    let row = |z| screen(at[0], at[1], z)[1].round() as i32;
    [l, row(top), r, if at[1] == 31.0 { 197 } else { row(-0.2) }]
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

/// Rule 1's card: the one rule whose place the green square is at.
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

/// A bitmap's card: its color, `as TN` (the card whose texture is
/// missing), or `?`.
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
        None if alike >= SEEN => "as TN",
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
    let inner: Vec<(u32, u32)> = pixels(grown(rect, -2)).collect();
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

/// Vertex 1 drawn after all: kept at rest, or at the model's origin, which
/// leaves too little red out of the square to be told from it (one verdict
/// for both, made after the figures were seen, before any client picture).
/// The numbers tell them apart to a reader: about 570 and 456 px inside.
const NOT_M: &str = "not M: rest place or origin";

/// Rule 4c's card: how much red is in its square and out of it.
fn mixed(img: &Rgba, at: [f32; 2]) -> Said {
    let r = rect(at, [-0.4, 0.4], [0.2, 1.0]);
    let inside = count(img, r, 'R');
    let outside = count(img, ground(at, 1.0), 'R').saturating_sub(count(img, grown(r, 2), 'R'));
    let verdict = match inside {
        _ if outside >= 40 => "out of its square",
        180..=300 => "M",
        420.. => NOT_M,
        0..=25 => "whole mesh gone",
        _ => "?",
    };
    said(verdict, format!("{inside} red px, {outside} outside"))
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

/// How far QF's body is from QE's on screen (figures-5.out).
const MOVED: [f32; 2] = [93.29, 0.05];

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

/// Each card's verdict and numbers in the picture of its stage (stage 1's
/// first); `before`: the last picture without the quivers.
fn judge(
    stages: [Option<&Rgba>; 5],
    before: Option<&Rgba>,
    q: &Quiver,
) -> Vec<(&'static str, Said)> {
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
                "MX" => mixed(img, at),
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

/// What the cards say together: the controls (those that must hold, those
/// that must fail), and which rule's column the skins are.
fn summary(v: &[(&'static str, Said)], stage1: Option<&Rgba>) -> Vec<String> {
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
    // What must fail: TN as green, BC as SP's column, A1 as keys times 1.
    let blind = [
        of("TN") == "green",
        of("BC") == SKINS[0].1[1],
        stage1.is_some_and(|img| as_none(img, find("A1").at)),
    ];
    out.push(format!(
        "must fail (TN green, BC as SP, A1 as none): {}",
        if blind.contains(&true) {
            format!("WHOLE RUN VOID: passed {blind:?}")
        } else {
            "all fail".into()
        }
    ));
    // (A skin bound in the posed tree: every quad low, and heights say
    // nothing.)
    let heights = of("BC") != "low low low";
    let plain = |s: &str| if heights { s.to_string() } else { s.replace("HIGH", "low") };
    if of("BC").contains("gone") || of("BC").contains('?') || of("BC").contains("VOID") {
        out.push("row 31 VOID: BC".into());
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
    if of("SP").split(' ').nth(1) != Some("gone") {
        out.push("MX says nothing: SP's second quad is not gone".into());
    }
    out
}

/// Whether A1's square would pass for keys times 1.
fn as_none(img: &Rgba, at: [f32; 2]) -> bool {
    let (n, m) = middle(img, ground(at, EAST), 'G');
    n >= ENOUGH && far(m, square(FEET[7].1, at)) <= 6.0
}

/// Whether two pictures are alike, byte for byte, in a stage's rectangles.
fn alike(a: &Rgba, b: &Rgba, stage: usize) -> bool {
    CARDS.iter().filter(|c| c.stage == stage).all(|c| {
        let r = if c.name == "S4" { card_rect(c.at) } else { ground(c.at, 1.0) };
        pixels(r).all(|(x, y)| a.pixel(x, y) == b.pixel(x, y))
    })
}

/// Which picture each stage is read from, and the one before the quivers:
/// a stage's has its sentinel and not the next one's, is the last such, and
/// has another such alike in the stage's rectangles. (Stage 4's, the one
/// before the quivers, is the last with no green where they will stand.)
fn choose(pictures: &[Rgba], q: &Quiver) -> [Option<usize>; 5] {
    let sentinels = ["S1", "S2", "S3", "S4"].map(|s| card_rect(find(s).at));
    let has = |img: &Rgba, i: usize| part(img, sentinels[i], 'M') >= SEEN;
    let green = |img: &Rgba| {
        let anywhere = [0, 1].map(|i| {
            let black = Rgba { data: vec![0; img.data.len()], ..*img };
            (q.body[i].iter()).any(|p| new_green(img, &black, p.0 as u32, p.1 as u32))
        });
        anywhere.contains(&true)
    };
    [1, 2, 3, 4, 5].map(|stage: usize| {
        let of: Vec<usize> = (0..pictures.len())
            .filter(|&i| {
                let p = &pictures[i];
                (0..4).all(|s| has(p, s) == (s + 2 <= stage)) && (stage != 4 || !green(p))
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

/// A kept run's pictures (`client_<i>.png`) and log, judged.
fn judge_kept(dir: &Path, q: &Quiver) -> String {
    let pictures: Vec<Rgba> = (0..SHOTS)
        .map(|i| dir.join(format!("client_{i}.png")))
        .filter(|p| p.is_file())
        .map(|p| common::read_png(&p))
        .collect();
    let mut out = format!("{}: {} pictures\n", dir.display(), pictures.len());
    if pictures.iter().any(|p| (p.width, p.height) != SIZE) {
        return out + "WHOLE RUN VOID: a picture's size\n";
    }
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    for line in log.lines().filter(|l| l.contains("MG_")) {
        out += &format!("{line}\n");
    }
    let stood = log.lines().find_map(|l| l.split("MG_PC ").nth(1)).map(|l| {
        let p: Vec<f32> = l.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        p.len() == 3 && p.iter().zip([20.0, 20.0, 0.0]).all(|(a, b)| (a - b).abs() <= 0.01)
    });
    if stood != Some(true) {
        out += "WHOLE RUN VOID: the player is not at (20, 20, 0)\n";
    }
    let chosen = choose(&pictures, q);
    out += &format!("each stage's picture: {chosen:?}\n");
    let stages = chosen.map(|i| i.map(|i| &pictures[i]));
    let mut verdicts = judge(stages, stages[3], q);
    let bad = misplaced(&log);
    for (line, v) in &mut verdicts {
        if bad.iter().any(|b| line.split(' ').next() == Some(b.as_str())) {
            v.0 = format!("VOID: the log's object (read: {})", v.0);
        }
    }
    for (line, (verdict, numbers)) in &verdicts {
        out += &format!("{line}: {verdict} ({numbers})\n");
    }
    out + &summary(&verdicts, stages[0]).join("\n") + "\n"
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

/// The client's run (see the module's header). Not run yet.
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
    let verdicts = judge_kept(&r.dir, &q);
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
    let Built { r, all, before } = build("custom_creature_moonglow");
    let q = Quiver::of(&r.game);
    let pc = Vec3::new(20.0, 20.0, 0.0);
    let draw = |git: &Gff, name: &str| {
        // (No grass: the client's settings have none.)
        let view = |v: &mut mg_area::View| {
            v.animate = true;
            v.time = 0.5;
            v.grass = None;
        };
        moonglow_at(&r.dir, &r.game, &r.are, git, &|_| pc, SIZE, None, &view, name).expect("a GPU")
    };
    let (off, on) = draw(&all, "moonglow");
    let (off_before, on_before) = draw(&before, "moonglow_before");
    let mut out = String::new();
    let mut differ = Vec::new();
    for (path, img, before) in [("off", &off, &off_before), ("on", &on, &on_before)] {
        let verdicts = judge([Some(img); 5], Some(before), &q);
        for ((line, (verdict, numbers)), (_, expected)) in verdicts.iter().zip(MOONGLOW) {
            let agrees = *verdict == expected;
            out += &format!(
                "{path}\t{line}\texpected {expected}\tdrawn {verdict}\t{numbers}\t{}\n",
                if agrees { "agrees" } else { "DIFFERS" }
            );
            if !agrees {
                differ.push(format!("{path} {line}: {verdict}, not {expected}"));
            }
        }
        for line in summary(&verdicts, Some(img)) {
            out += &format!("{path}\t{line}\n");
        }
    }
    if let Some(kept) = std::env::var_os("MG_CLIENT_PICTURES") {
        out += &judge_kept(&Path::new(&kept).join(format!("client_reading_{RUN}")), &q);
    }
    std::fs::write(r.dir.join("verdicts.txt"), &out).unwrap();
    eprintln!("{out}{}", r.dir.display());
    assert!(differ.is_empty(), "{differ:#?}");
}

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
    // The design's own figures of the places (figures.out).
    assert_eq!(quads([13.0, 31.0], 0)[0], [273, 180, 288, 192]);
    assert_eq!(card_rect([21.0, 23.0]), [540, 327, 563, 346]);
    assert_eq!(card_rect([20.0, 19.0]), [498, 437, 526, 457]);
}

/// Every rectangle a card's pixels may be in.
fn shapes(c: &Card) -> Vec<Rect> {
    match c.kind {
        Placeable("mgc_p2") => {
            vec![rect(c.at, [-0.25, -0.05], [0.0, 0.3]), rect(c.at, [0.0, 0.3], [0.0, 2.1])]
        }
        // (The stock quivers: figures-5.out's boxes.)
        Placeable("c_quiver_empty") => vec![[169, 415, 210, 462]],
        Placeable("c_quiver") => vec![[261, 416, 305, 462]],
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
/// stock quiver's shape is as the design has it (figures-5.out).
#[test]
fn custom_creature_module() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let Built { mut r, all, .. } = build("custom_creature_module");
    r.save(&script(), SETTINGS);
    let kept = |g: &Gff, list: &str| g.root.list(list).map_or(0, <[Struct]>::len);
    let lists = ["Creature List", "Placeable List"];
    assert_eq!(lists.map(|l| kept(&r.git, l)), [5, 5]);
    assert_eq!(lists.map(|l| kept(&all, l)), [14, 11]);
    let q = Quiver::of(&r.game);
    let near = |m: &Mask, n: usize| assert!(m.len().abs_diff(n) <= 4, "{} px, not {n}", m.len());
    near(&q.body[0], 686);
    near(&q.body[1], 685);
    near(&q.arrows[0], 112);
    near(&q.arrows[1], 113);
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
    let of = |x: i32| (fill([x, 422, x + 29, 462]), fill([x + 29, 416, x + 42, 428]));
    let ((b0, a0), (b1, a1)) = (of(169), of(262));
    Quiver { body: [b0, b1], arrows: [a0, a1] }
}

/// Moonglow's own column painted: every stage's card.
fn painted_moonglow(q: &Quiver) -> Rgba {
    let mut img = blank();
    for name in ["C0", "A1"] {
        paint(&mut img, base_rect(find(name).at), 'B');
    }
    paint(&mut img, foot_rect(find("C0").at, [0.25, 0.6]), 'G');
    for name in ["A1", "A2"] {
        paint(&mut img, foot_rect(find(name).at, FEET[0].1), 'G');
    }
    paint(&mut img, foot_rect(find("P6").at, [0.0, 1.8]), 'R');
    for name in ["T16", "T17", "T20"] {
        paint(&mut img, card_rect(find(name).at), 'G');
    }
    for (name, worn) in [
        ("PC", &[('R', PELVIS, 0.17), ('B', CHEST, 0.12), ('G', HEAD, 0.12)][..]),
        ("PM", &[('B', CHEST, 0.12), ('G', HEAD, 0.12)]),
        ("PH", &[('B', CHEST, 0.12), ('G', PELVIS, 0.17)]),
    ] {
        for (color, node, h) in worn {
            paint(&mut img, cube(*node, find(name).at, *h), *color);
        }
    }
    paint_skin(&mut img, find("BC").at, "low HIGH low");
    for (name, triples) in SKINS {
        paint_skin(&mut img, find(name).at, triples[0]);
    }
    // (As much of MX's square as half of it, slanted, covers.)
    let [l, t, _, b] = rect(find("MX").at, [-0.4, 0.4], [0.2, 1.0]);
    paint(&mut img, [l, t, l + 12, b], 'R');
    for s in ["S1", "S2", "S3", "S4"] {
        paint(&mut img, card_rect(find(s).at), 'M');
    }
    for &(x, y) in q.body[0].iter().chain(&q.arrows[0]) {
        paint(&mut img, [x, y, x + 1, y + 1], 'G');
    }
    img
}

/// The judge on pictures painted as each rule draws its cards, on those it
/// must not pass, and on a run where no picture changed.
#[test]
fn custom_creature_judge() {
    let q = made_up();
    let empty = blank();
    let img = painted_moonglow(&q);
    let verdicts = judge([Some(&img); 5], Some(&empty), &q);
    for ((line, (verdict, numbers)), (_, expected)) in verdicts.iter().zip(MOONGLOW) {
        assert_eq!(verdict, expected, "{line}: {numbers}");
    }
    let says = summary(&verdicts, Some(&img));
    assert_eq!(says[0], "the controls of stage 1 hold");
    assert!(says[1].ends_with("all fail"), "{says:?}");
    assert!(says.contains(&"the skins' rule: ['M'] (heights told: true)".to_string()), "{says:?}");
    // A picture with nothing painted has no card in place.
    for (line, (verdict, _)) in judge([Some(&empty); 5], Some(&empty), &q) {
        let told = ["in place", "seen", "green", "R0", "M"].contains(&verdict.as_str());
        assert!(!told, "{line}: {verdict}");
    }
    // Rule 1, in both cards; a place between two rules is neither's.
    for name in ["A1", "A2"] {
        let at = find(name).at;
        for (rule, foot) in FEET {
            let mut img = img.clone();
            paint(&mut img, foot_rect(at, FEET[0].1), ' ');
            paint(&mut img, foot_rect(at, foot), 'G');
            assert_eq!(chain(&img, at).0, rule, "{name}");
        }
        let mut far_off = blank();
        paint(&mut far_off, foot_rect(at, [0.0, 1.9]), 'G');
        assert_eq!(chain(&far_off, at).0, "?");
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
    for (color, verdict) in [('R', "red"), ('G', "green"), ('B', "blue"), (' ', "as TN")] {
        let mut img = img.clone();
        paint(&mut img, card_rect(find("T17").at), color);
        assert_eq!(bitmap(&img, find("T17").at).0, verdict);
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
            let verdicts = judge([Some(&img); 5], Some(&empty), &q);
            let says = summary(&verdicts, Some(&img));
            let line = format!("the skins' rule: [{rule:?}] (heights told: {heights})");
            assert!(says.contains(&line), "{rule} {heights}: {says:?}");
        }
    }
    // Rule 4c.
    let at = find("MX").at;
    let whole = rect(at, [-0.4, 0.4], [0.2, 1.0]);
    let mut mx = img.clone();
    paint(&mut mx, whole, 'R');
    assert_eq!(mixed(&mx, at).0, NOT_M);
    // (The columns of 23 px: the origin's 456, then between the limits.)
    for (columns, verdict) in [(20, NOT_M), (15, "?")] {
        let [l, t, _, b] = whole;
        paint(&mut mx, whole, ' ');
        paint(&mut mx, [l, t, l + columns, b], 'R');
        assert_eq!(mixed(&mx, at).0, verdict);
    }
    paint(&mut mx, whole, ' ');
    assert_eq!(mixed(&mx, at).0, "whole mesh gone");
    let [l, t, _, b] = whole;
    paint(&mut mx, [l - 14, t, l - 4, b], 'R');
    assert_eq!(mixed(&mx, at).0, "out of its square");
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
    let mut none = img.clone();
    paint(&mut none, foot_rect(find("A1").at, FEET[0].1), ' ');
    paint(&mut none, foot_rect(find("A1").at, FEET[7].1), 'G');
    for (i, img) in [blind, sp, none].iter().enumerate() {
        let says = summary(&judge([Some(img); 5], Some(&empty), &q), Some(img));
        let passed = [0, 1, 2].map(|k| k == i);
        assert!(says[1].ends_with(&format!("WHOLE RUN VOID: passed {passed:?}")), "{says:?}");
    }
    // The stages' pictures: two of each, then a run where none changed.
    let mut run = Vec::new();
    let mut img = blank();
    for stage in 1..=5usize {
        if stage > 1 {
            paint(&mut img, card_rect(find(["S1", "S2", "S3", "S4"][stage - 2]).at), 'M');
        }
        if stage == 5 {
            for &(x, y) in &q.body[0] {
                paint(&mut img, [x, y, x + 1, y + 1], 'G');
            }
        }
        run.extend([img.clone(), img.clone()]);
    }
    assert_eq!(choose(&run, &q), [Some(1), Some(3), Some(5), Some(7), Some(9)]);
    // (The control made, its sentinel not yet: not the picture before.)
    let mut early = run[7].clone();
    let [x0, y0, x1, y1] = bounds(&q.body[0]);
    paint(&mut early, [x0, y0, x1, y1], 'G');
    run.insert(8, early);
    assert_eq!(choose(&run, &q)[3], Some(7));
    let still = vec![blank(), blank(), blank()];
    assert_eq!(choose(&still, &q), [Some(2), None, None, None, None]);
    // (A stage of one picture is not read.)
    assert_eq!(choose(&run[..3], &q), [Some(1), None, None, None, None]);
}
