//! The deferred list's last client readings of the renderer (the tenth
//! client batch, 2026-11-28): how the client orders see-through meshes by
//! their kind (two of one model; a static one against soft parts and
//! water), where its shadow plane lays a light's shadow (the plane's own
//! world position painted beside its alpha), which light's fall a shadow
//! takes with two lamps, and where it draws a body part's skin weighted to
//! a node of its own. Each test writes the client's picture (and
//! Moonglow's beside it) to its scratch directory and prints what it
//! measured; the predictions, written before the run, and what was seen
//! are in its comment.
//!
//! Needs the game and the off-screen display; run by hand, one client at a
//! time:
//! `DISPLAY=$D cargo test -p mg-corpus-tests --release --test client_render batch10 -- --ignored --nocapture --test-threads 1`.

use super::batch5::{base_game, patched, program};
use super::batch8d::{as_refs, project, reference_camera};
use super::readings::{INVISIBLE, Reading, enter, placeables_with, print_log};
use super::*;

// ---------------------------------------------------------------------------
// See-through meshes by their kind.

/// How a card is made see-through.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// A DXT5 of alpha 128 and `transparencyhint 1` (ttr01's grass and
    /// decals).
    Hint,
    /// The same texture named by an MTR of `transparency 1`.
    Mtr,
    /// The same texture alone.
    Dxt5,
    /// An opaque texture on a mesh of `alpha 0.5`.
    Alpha,
    /// Shiny water (`ttr01_water01` with `transparencyhint 1`, as ttr01's
    /// water tiles'), `fswater` patched to lay half green over the
    /// framebuffer's copy ([`water_fs`]).
    Water,
}

/// The red, the blue and the water's green.
fn rgb(color: char) -> [u8; 3] {
    match color {
        'R' => [255, 0, 0],
        'B' => [0, 0, 255],
        _ => [0, 255, 0],
    }
}

/// A card: its kind, color, its texture's alpha mean (a BioWare DDS's
/// header), and whether its texture is shared with its pair's other card
/// (one texture, red left and blue right, each card its half).
#[derive(Clone, Copy, Debug)]
struct Card {
    kind: Kind,
    color: char,
    mean: f32,
    shared: bool,
}

/// A card's texture's name, unique to its pair (`pair`) and color.
fn texture_name(pair: &str, c: &Card) -> String {
    if c.shared {
        format!("mgx{pair}s")
    } else {
        format!("mgx{pair}{}", c.color.to_ascii_lowercase())
    }
}

/// The files of a card's texture (and its MTR): a BioWare DXT5 of header
/// `mean`, texels of alpha 128 (255 for [`Kind::Alpha`]), red or blue, or
/// both halves where shared; the name the mesh binds.
fn card_files(pair: &str, c: &Card, files: &mut Vec<(String, Vec<u8>)>) -> String {
    if c.kind == Kind::Water {
        return "ttr01_water01".into();
    }
    let name = texture_name(pair, c);
    let a = if c.kind == Kind::Alpha { 255 } else { 128 };
    let texel = |x: u32| {
        let color = if !c.shared {
            c.color
        } else if x < 8 {
            'R'
        } else {
            'B'
        };
        let [r, g, b] = rgb(color);
        [r, g, b, a]
    };
    let w = if c.shared { 16 } else { 8 };
    let data = (0..8u32).flat_map(|_| (0..w).flat_map(texel)).collect();
    let picture = Rgba { width: w, height: 8, data };
    let mut t = mg_image::encode::compress(&picture, mg_image::Format::Bc3, true, false);
    t.alpha_mean = Some(c.mean);
    if !files.iter().any(|(f, _)| *f == format!("{name}.dds")) {
        files.push((format!("{name}.dds"), mg_image::dds::write_bioware(&t).unwrap()));
    }
    if c.kind == Kind::Mtr {
        let m = format!("{name}{}", c.color.to_ascii_lowercase());
        files.push((format!("{m}.mtr"), format!("texture0 {name}\ntransparency 1\n").into_bytes()));
        m
    } else {
        name
    }
}

/// A standing card node, 1 m square facing −Y, its node at `at`, its
/// texture's columns `u` (a shared texture's half).
fn card_node(name: &str, parent: &str, at: [f32; 3], bitmap: &str, c: &Card) -> String {
    let extra = match c.kind {
        Kind::Hint | Kind::Water => "  transparencyhint 1\n",
        Kind::Alpha => "  alpha 0.5\n",
        _ => "",
    };
    let (u0, u1) = match (c.shared, c.color) {
        (false, _) => (0.0, 1.0),
        (true, 'R') => (0.05, 0.45),
        (true, _) => (0.55, 0.95),
    };
    format!(
        "node trimesh {name}\n  parent {parent}\n  position {} {} {}\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {bitmap}\n\
         {extra}  render 1\n  shadow 0\n  verts 4\n    -0.5 0 0\n    0.5 0 0\n    0.5 0 1\n    \
         -0.5 0 1\n  tverts 4\n    {u0} 0 0\n    {u1} 0 0\n    {u1} 1 0\n    {u0} 1 0\n  \
         faces 2\n    0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\nendnode\n",
        at[0], at[1], at[2]
    )
}

/// A model of `cards` (name, place, card), in that order.
fn cards_model(name: &str, cards: &[(String, [f32; 3], String, Card)]) -> String {
    let mut s = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n"
    );
    for (node, at, bitmap, c) in cards {
        s += &card_node(node, name, *at, bitmap, c);
    }
    s + &format!("endmodelgeom {name}\ndonemodel {name}\n")
}

/// `fswater` laying half green over the framebuffer's copy, opaque: a
/// card's color behind the water shows through it where the card was drawn
/// before the water.
pub(super) fn water_fs(base: &GameData) -> String {
    patched(
        &program(base, "fswater"),
        "\tgl_FragColor = FragmentColor;\n}",
        "\tvec3 copy = texture2D(texFBColor, vScreenCoords).rgb;\n\
         \tgl_FragColor = vec4(mix(copy, vec3(0.0, 1.0, 0.0), 0.5), 1.0);\n}",
    )
}

/// The slots of the pairs, the nearer card's place: eight columns 2 m
/// apart, three rows 4 m apart (the farther card 0.5 m east and north of
/// it), as `batch9`'s.
pub(super) fn slot(i: usize) -> [f32; 2] {
    [13.0 + 2.0 * (i % 8) as f32, 23.0 + 4.0 * (i / 8) as f32]
}

/// Where a pair's farther card stands from its nearer.
pub(super) const FAR: [f32; 2] = [0.5, 0.5];

/// The pixels where `a` and `b` (colors) are both seen, over `rect` (the
/// pair's box on the screen) and `margin` pixels about it: the farther
/// drawn first, the nearer laid over it (where the nearer is drawn first,
/// its soft texels' depth hides the farther). (Red and blue as `batch9`
/// counts them; red and the water's green further apart, half the card's
/// color under half green.)
fn mixed(img: &Rgba, rect: [f32; 4], margin: f32, a: char, b: char) -> usize {
    let channel = |c: char| match c {
        'R' => 0,
        'B' => 2,
        _ => 1,
    };
    let (i, j) = (channel(a), channel(b));
    let k = 3 - i - j;
    let apart = if a == 'G' || b == 'G' { 100 } else { 45 };
    let (x0, y0) = ((rect[0] - margin).max(0.0) as u32, (rect[1] - margin).max(0.0) as u32);
    let x1 = ((rect[2] + margin) as u32).min(img.width - 1);
    let y1 = ((rect[3] + margin) as u32).min(img.height - 1);
    (y0..=y1)
        .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = img.pixel(x, y).map(i32::from);
            p[i] - p[k] > 25 && p[j] - p[k] > 25 && (p[i] - p[j]).abs() < apart
        })
        .count()
}

/// Which of a pair standing at `near` (the nearer card's place) and
/// `near + FAR` was drawn first in `img`: the count of mixed pixels and
/// the nearer's color or the farther's.
fn first_drawn(img: &Rgba, near: [f32; 2], colors: (char, char)) -> (usize, char) {
    let count = mixed_from(&reference_camera(), img, near, colors);
    (count, if count > 100 { colors.1 } else { colors.0 })
}

/// The mixed pixels ([`mixed`]) of a pair whose nearer card stands at `near`,
/// in a picture from `camera`.
pub(super) fn mixed_from(
    camera: &Camera,
    img: &Rgba,
    near: [f32; 2],
    colors: (char, char),
) -> usize {
    let rect = |at: [f32; 2]| {
        let pts = [(-0.5, 0.0), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)]
            .map(|(dx, z)| project(camera, Vec3::new(at[0] + dx, at[1], z), img.width, img.height));
        let xs = pts.map(|p| p.0);
        let ys = pts.map(|p| p.1);
        [
            xs.iter().copied().fold(f32::MAX, f32::min),
            ys.iter().copied().fold(f32::MAX, f32::min),
            xs.iter().copied().fold(f32::MIN, f32::max),
            ys.iter().copied().fold(f32::MIN, f32::max),
        ]
    };
    let (n, f) = (rect(near), rect([near[0] + FAR[0], near[1] + FAR[1]]));
    let both = [n[0].min(f[0]), n[1].min(f[1]), n[2].max(f[2]), n[3].max(f[3])];
    mixed(img, both, 6.0, colors.0, colors.1)
}

/// How many pixels of a card's own color, at least, show it drawn: the
/// part of it the other card does not reach. (Chosen, not read: between
/// the 0 of the cards not seen in their color, Moonglow's water with the
/// Shaders off in `static` 16 (read by the red) and 17, and the fewest of all the others, 42,
/// the client's `mixed` 23.)
pub(super) const DRAWN: usize = 20;

/// How many pixels of `color` alone (over both other channels by more than
/// 25, a margin chosen, not read) there are in `rect`.
fn alone(img: &Rgba, rect: [f32; 4], color: char) -> usize {
    let i = match color {
        'R' => 0,
        'B' => 2,
        _ => 1,
    };
    let (x0, y0) = (rect[0].max(0.0) as u32, rect[1].max(0.0) as u32);
    let (x1, y1) = ((rect[2] as u32).min(img.width - 1), (rect[3] as u32).min(img.height - 1));
    (y0..=y1)
        .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = img.pixel(x, y).map(i32::from);
            (0..3).all(|k| k == i || p[i] - p[k] > 25)
        })
        .count()
}

/// Whether each card of a pair (the nearer's place, the farther's, their
/// colors) is in `img` at all: its color alone in its half of the pair's
/// box, where the other card does not stand (the cards are 0.5 m apart, 1 m
/// wide). Where the nearer is drawn first no pixel is mixed, and where one
/// card was not drawn there is none either: this tells the two apart.
pub(super) fn drawn(
    img: &Rgba,
    near: [f32; 2],
    far: [f32; 2],
    colors: (char, char),
) -> (usize, usize) {
    drawn_from(&reference_camera(), img, near, far, colors)
}

/// [`drawn`] in a picture from `camera`.
pub(super) fn drawn_from(
    camera: &Camera,
    img: &Rgba,
    near: [f32; 2],
    far: [f32; 2],
    colors: (char, char),
) -> (usize, usize) {
    let west = near[0] < far[0];
    let half = |at: [f32; 2], west: bool| {
        let (x0, x1) = if west { (-0.5, 0.0) } else { (0.0, 0.5) };
        let pts = [(x0, 0.0), (x1, 1.0)]
            .map(|(dx, z)| project(camera, Vec3::new(at[0] + dx, at[1], z), img.width, img.height));
        [pts[0].0, pts[1].1, pts[1].0, pts[0].1]
    };
    (alone(img, half(near, west), colors.0), alone(img, half(far, !west), colors.1))
}

/// Which of a red card of mesh alpha and the water behind it (0.5 m east and
/// north) was drawn first in `img`, Moonglow's own water not being green (it
/// never runs the patched `fswater`): by the red. Where the red was drawn
/// first its depth hides the water, and the overlap is the red over the
/// ground, as in the red's other half; where the water was, the overlap is
/// the red over the water's dark gray, darker (103 of 255 against 117, the
/// replay of 2026-11-30 with the fix taken out). `?` where the red or the water is not in the
/// picture ([`alone`]; the water's pixels gray and as one, 41 of 255 there),
/// or the difference tells neither.
fn over_the_water(img: &Rgba, near: [f32; 2]) -> char {
    let camera = reference_camera();
    let at = |dx: f32, dy: f32, z: f32| {
        project(&camera, Vec3::new(near[0] + dx, near[1] + dy, z), img.width, img.height)
    };
    let mean = |x: (f32, f32), y: (f32, f32)| {
        let pixels: Vec<[i32; 3]> = (y.0 as u32..y.1 as u32)
            .flat_map(|py| (x.0 as u32..x.1 as u32).map(move |px| (px, py)))
            .map(|(px, py)| {
                let p = img.pixel(px, py).map(i32::from);
                [p[0], p[1], p[2]]
            })
            .collect();
        let n = pixels.len().max(1) as f32;
        let mean = [0, 1, 2].map(|k| pixels.iter().map(|p| p[k] as f32).sum::<f32>() / n);
        let apart = pixels.iter().map(|p| (p[0] - mean[0] as i32).abs()).max().unwrap_or(99);
        (pixels.len(), mean, apart)
    };
    // (The rows the farther card reaches down to on the nearer, inside both.)
    let rows = (at(0.0, 0.0, 1.0).1 + 2.0, at(0.0, FAR[1], 0.0).1 - 2.0);
    let columns = |a: f32, b: f32| (at(a, 0.0, 0.5).0 + 1.0, at(b, 0.0, 0.5).0 - 1.0);
    let (n, red, _) = mean(columns(-0.45, -0.05), rows);
    let (m, overlap, _) = mean(columns(0.1, 0.4), rows);
    let (k, water, apart) = mean((at(0.6, FAR[1], 0.5).0, at(0.9, FAR[1], 0.5).0), rows);
    let gray = (0..3).all(|i| (water[i] - water[0]).abs() <= 3.0) && apart <= 4;
    let seen = n >= DRAWN && m >= DRAWN && k >= DRAWN && gray;
    let darker = red[0] - overlap[0];
    eprintln!("    the red {red:.0?}, over the water {overlap:.0?}, the water {water:.0?}");
    match () {
        () if !seen || red[0] - red[1] < 25.0 => '?',
        () if darker.abs() <= 5.0 => 'R',
        () if darker >= 10.0 => 'G',
        () => '?',
    }
}

/// The counts of mixed pixels from which a pair can't be told: between
/// those of the nearer first and those of the farther first, which leave a
/// gap. The client's are 0 or at least 254 (`see_through_client.txt`'s
/// fourth column, its line `tiles 7`: `the_record_leaves_a_gap`),
/// Moonglow's at most 29 (`mixed` 11) or at least 228 (`tiles` 0), by both
/// shader paths (its replays of the same pictures, 2026-11-29). Before the
/// rule, Moonglow's `tiles` 12 had 30 mixed pixels (run1.log, line 261),
/// just inside its gap: such a picture would read "can't tell" now.
pub(super) const CLIENT_GAP: std::ops::RangeInclusive<usize> = 1..=253;
pub(super) const MOONGLOW_GAP: std::ops::RangeInclusive<usize> = 30..=227;

/// A pair's reading in `side`'s picture: which card was drawn first by the
/// count of mixed pixels; `?`, can't tell, where a card is not in the
/// picture in its color ([`drawn`]) or the count is in the side's gap.
pub(super) fn reading(
    side: &str,
    mixed: usize,
    (near, far): (char, char),
    each: (usize, usize),
) -> char {
    let gap = if side == "client" { CLIENT_GAP } else { MOONGLOW_GAP };
    if each.0 < DRAWN || each.1 < DRAWN || gap.contains(&mixed) {
        '?'
    } else if mixed > *gap.end() {
        far
    } else {
        near
    }
}

/// The record's counts leave [`CLIENT_GAP`].
#[test]
fn the_record_leaves_a_gap() {
    let rows = include_str!("see_through_client.txt").lines().filter(|l| !l.starts_with('#'));
    let counts: Vec<usize> = rows.map(|l| l.split('\t').nth(3).unwrap().parse().unwrap()).collect();
    assert!(counts.contains(&0) && counts.contains(&254));
    assert!(!counts.iter().any(|c| CLIENT_GAP.contains(c)), "{counts:?}");
}

/// A pair in which Moonglow is known to differ from the client: the
/// picture's shader path, the pair's number and what Moonglow reads. A
/// change that makes it read otherwise fails the test, which says so.
pub(super) struct Known {
    pub(super) side: &'static str,
    pub(super) pair: usize,
    pub(super) reads: char,
}

/// What is wrong with `side`'s reading of pair `i`, if anything, against
/// the client's `recorded` one.
pub(super) fn against_record(
    side: &str,
    i: usize,
    read: char,
    recorded: char,
    known: &[Known],
) -> Option<String> {
    match known.iter().find(|k| k.side == side && k.pair == i) {
        Some(k) if read == recorded => Some(format!(
            "{side} {i}: as the client now: take it off the known differences ({})",
            k.reads
        )),
        Some(k) if read == k.reads => None,
        _ if read == recorded => None,
        _ => Some(format!("{side} {i}: reads {read}, the client's record {recorded}")),
    }
}

/// Where a pair's two cards are: one model (`listed`: the nearer's node
/// first or not) of a placeable static or not, or a placeable each
/// (static or not, the nearer placed first or not).
#[derive(Clone, Copy, Debug)]
enum Holder {
    OneModel {
        statics: bool,
        near_first: bool,
    },
    TwoPlaceables {
        near_static: bool,
        far_static: bool,
        near_first: bool,
    },
    /// One dynamic model of `meshes` cards of the nearer's kind, the
    /// nearer the `at`th (from 0) and the farther the next, the others
    /// 3 m under the ground.
    Crowded {
        meshes: usize,
        at: usize,
    },
}

/// A pair of a reading: its label, the nearer card, the farther, where
/// they are, and the color predicted to be drawn first.
struct Pair {
    label: String,
    near: Card,
    far: Card,
    holder: Holder,
    predicted: char,
}

/// The client's order of a set's pairs (each the card drawn first and the
/// pair's label), from `see_through_client.txt`, which
/// `tools/nwclient/see_through_table.py` makes from the client runs' logs:
/// our own reading of test cards we author, not a prediction. The rule
/// Moonglow draws by was made from `same`, `mixed` and `static`, and altered
/// after `confirm`.
pub(super) fn recorded(set: &str) -> Vec<(char, String)> {
    let rows = include_str!("see_through_client.txt").lines().filter(|l| !l.starts_with('#'));
    rows.map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c[0] == set)
        .map(|c| {
            assert!(["R", "B", "G"].contains(&c[2]), "a record that can't tell: {c:?}");
            (c[2].parse().unwrap(), c[4].to_string())
        })
        .collect()
}

/// Makes `pairs` (in [`slot`]s, in order) in a tcn01 reading named
/// `name` (lit as `batch9`'s), shoots the client from the reference
/// camera and Moonglow beside it, and prints each pair's reading beside
/// the client's recorded order (`set`'s of [`recorded`]) and the
/// prediction made before the first run, a record only (`same`'s was wrong
/// in 12 of 24, `mixed`'s in 14, `static`'s in 2, `confirm`'s in 2 of 13).
/// Panics where Moonglow, by either shader path, or the client's picture
/// differs from the record ([`against_record`]).
///
/// A card not drawn would read as the other's "drawn first" (no mixed
/// pixels): [`drawn`] tells them apart by each card's own color where the
/// other does not stand. The controls are read the same way, of known order:
/// two dynamic cards (`same` 22 and 23, `static` 22 and 23) and two static
/// cards of mesh alpha (`static` 20 and 21).
fn shoot_kind_pairs(name: &str, pairs: &[Pair], set: &str, known: &[Known]) {
    let recorded = recorded(set);
    assert_eq!(recorded.len(), pairs.len(), "a recorded order a pair");
    let _ = oracle_tool!("nwn_script_comp");
    let base = base_game();
    let mut files: Vec<(String, Vec<u8>)> = vec![("fswater.shd".into(), water_fs(&base).into())];
    // (Each pair's models and their placements: the models' rows, then
    // where each goes and whether static.)
    let mut models: Vec<(String, u8)> = Vec::new();
    let mut placed: Vec<(usize, [f32; 2], bool)> = Vec::new();
    for (i, p) in pairs.iter().enumerate() {
        let code = format!("{name_code}{i:02}", name_code = &name[name.len() - 1..]);
        let near_bitmap = card_files(&code, &p.near, &mut files);
        let far_bitmap = card_files(&code, &p.far, &mut files);
        let at = slot(i);
        let near = ("near".to_string(), [0.0, 0.0, 0.0], near_bitmap, p.near);
        let far = ("far".to_string(), [FAR[0], FAR[1], 0.0], far_bitmap, p.far);
        match p.holder {
            Holder::Crowded { meshes, at: k } => {
                let mut cards: Vec<_> = (0..meshes)
                    .map(|n| (format!("under{n}"), [0.0, 0.0, -3.0], near.2.clone(), p.near))
                    .collect();
                cards[k] = near;
                cards[k + 1] = far;
                let m = format!("mgx{code}");
                files.push((format!("{m}.mdl"), cards_model(&m, &cards).into_bytes()));
                placed.push((models.len(), at, false));
                models.push((m, 0));
            }
            Holder::OneModel { statics, near_first } => {
                let cards = if near_first { [near, far] } else { [far, near] };
                let m = format!("mgx{code}");
                files.push((format!("{m}.mdl"), cards_model(&m, &cards).into_bytes()));
                placed.push((models.len(), at, statics));
                models.push((m, u8::from(statics)));
            }
            Holder::TwoPlaceables { near_static, far_static, near_first } => {
                let mut each = Vec::new();
                for (suffix, card, statics, place) in [
                    ("n", near, near_static, at),
                    ("f", far, far_static, [at[0] + FAR[0], at[1] + FAR[1]]),
                ] {
                    let m = format!("mgx{code}{suffix}");
                    let card = (card.0, [0.0, 0.0, 0.0], card.2, card.3);
                    files.push((format!("{m}.mdl"), cards_model(&m, &[card]).into_bytes()));
                    each.push((models.len(), place, statics));
                    models.push((m, u8::from(statics)));
                }
                if !near_first {
                    each.reverse();
                }
                placed.extend(each);
            }
        }
    }
    let list: Vec<(&str, u8)> = models.iter().map(|(m, s)| (m.as_str(), *s)).collect();
    let (table, first) = placeables_with(&base, &list);
    files.push(("placeables.2da".into(), table.into_bytes()));
    let light = Lighting { ambient: 0xA0A0A0, diffuse: 0x606060, main_light: 0, only_tile: None };
    let mut r = Reading::new(name, "tcn01", light, &as_refs(&files));
    for (row, [x, y], statics) in placed {
        r.place(
            first + row as u32,
            [x, y, 0.0],
            0.0,
            &[("Static", Value::Byte(u8::from(statics)))],
        );
    }
    let dir = r.dir.clone();
    let (_, client) = r.shoot_beside(INVISIBLE, SETTINGS, &|_| {});
    save_png(&client, &dir.join("client_picture.png"));
    let pictures = [
        ("client", client),
        ("moonglow (own shader)", common::read_png(&dir.join("moonglow.png"))),
        ("moonglow (game's)", common::read_png(&dir.join("moonglow_on.png"))),
    ];
    let mut failed = Vec::new();
    let mut agree = [0usize; 3];
    for (i, p) in pairs.iter().enumerate() {
        let (recorded, label) = (recorded[i].0, &recorded[i].1);
        assert_eq!(p.label.trim(), label, "the record's pair {i}");
        for (k, (side, img)) in pictures.iter().enumerate() {
            let colors = (p.near.color, p.far.color);
            let (count, _) = first_drawn(img, slot(i), colors);
            let at = slot(i);
            let each = drawn(img, at, [at[0] + FAR[0], at[1] + FAR[1]], colors);
            let read = if *side == "moonglow (own shader)" && by_the_red(p) {
                over_the_water(img, at)
            } else {
                reading(side, count, colors, each)
            };
            let verdict = if read == p.predicted { "as predicted" } else { "NOT as predicted" };
            eprintln!(
                "{side:22} {i:2} {:44} {count:4} mixed, alone {each:?}, {read} first, client's record {} ({verdict}: {})",
                p.label, recorded, p.predicted
            );
            failed.extend(against_record(side, i, read, recorded, known));
            agree[k] += usize::from(read == recorded);
        }
    }
    eprintln!(
        "{}: as the client's record: Moonglow {} (own shader) and {} (game's) of {} pairs",
        dir.display(),
        agree[1],
        agree[2],
        pairs.len()
    );
    assert!(failed.is_empty(), "differs from the client's recorded order: {failed:?}");
}

/// Whether a pair is the red card before the water, which Moonglow's own
/// water is read by ([`over_the_water`]).
fn by_the_red(p: &Pair) -> bool {
    p.near.kind == Kind::Alpha && p.near.color == 'R' && p.far.kind == Kind::Water
}

/// A card of `kind`, `color`, mean `mean`, its own texture.
const fn card(kind: Kind, color: char, mean: f32) -> Card {
    Card { kind, color, mean, shared: false }
}

/// The order predicted for two cards of one dynamic model, before the
/// run: the hint's (and the plain DXT5's) meshes put before the model's
/// others in the reverse of their order (as `soft::reading_soft_depth`'s
/// pairs of one texture went), the others in the model's order; so a
/// hint mesh first against any other kind, and of two of the same group
/// the one listed last (the hint's) or first (the others').
fn predicted_in_a_model(near: &Card, far: &Card, near_first: bool) -> char {
    let reversed = |k: Kind| matches!(k, Kind::Hint | Kind::Dxt5);
    match (reversed(near.kind), reversed(far.kind)) {
        (true, false) => near.color,
        (false, true) => far.color,
        (true, true) => {
            if near_first {
                far.color
            } else {
                near.color
            }
        }
        (false, false) => {
            if near_first {
                near.color
            } else {
                far.color
            }
        }
    }
}

/// The pairs of [`batch10_soft_kinds_in_a_model`]'s `same` run: two cards
/// of one kind in one dynamic model, for each of the hint, the MTR, the
/// plain DXT5 (one texture shared, red left and blue right; textures of
/// their own, the nearer's mean 0.9 and the farther's 0.3; and the other
/// way) and mesh alpha (shared; their own), each listed the nearer first
/// and the farther first; and two controls of known order, two dynamic
/// placeables of mesh alpha (drawn by their origins, the farther first).
fn same_kind_pairs() -> Vec<Pair> {
    let mut pairs = Vec::new();
    let textures: [(&str, bool, f32, f32); 3] = [
        ("shared", true, 0.5, 0.5),
        ("own 0.9/0.3", false, 0.9, 0.3),
        ("own 0.3/0.9", false, 0.3, 0.9),
    ];
    for kind in [Kind::Hint, Kind::Mtr, Kind::Dxt5, Kind::Alpha] {
        for (texture, shared, near_mean, far_mean) in textures {
            if kind == Kind::Alpha && near_mean < far_mean {
                continue;
            }
            for near_first in [true, false] {
                let near = Card { shared, ..card(kind, 'R', near_mean) };
                let far = Card { shared, ..card(kind, 'B', far_mean) };
                pairs.push(Pair {
                    label: format!(
                        "{kind:?}/{kind:?} {texture}, {} listed first",
                        if near_first { "nearer" } else { "farther" }
                    ),
                    predicted: predicted_in_a_model(&near, &far, near_first),
                    near,
                    far,
                    holder: Holder::OneModel { statics: false, near_first },
                });
            }
        }
    }
    for near_first in [true, false] {
        pairs.push(Pair {
            label: format!("control: two dynamic, near placed first {near_first}"),
            near: card(Kind::Alpha, 'R', 1.0),
            far: card(Kind::Alpha, 'B', 1.0),
            holder: Holder::TwoPlaceables { near_static: false, far_static: false, near_first },
            predicted: 'B',
        });
    }
    pairs
}

/// The pairs of [`batch10_soft_kinds_in_a_model`]'s `mixed` run: two cards
/// of different kinds in one dynamic model, every texture's mean 0.5: each
/// two of the hint, the MTR, mesh alpha and the plain DXT5, either nearer,
/// each listed the nearer first and the farther first.
fn mixed_kind_pairs() -> Vec<Pair> {
    let kinds = [Kind::Hint, Kind::Mtr, Kind::Alpha, Kind::Dxt5];
    let mut pairs = Vec::new();
    for (a, &ka) in kinds.iter().enumerate() {
        for &kb in &kinds[a + 1..] {
            for (kn, kf) in [(ka, kb), (kb, ka)] {
                for near_first in [true, false] {
                    let near = card(kn, 'R', 0.5);
                    let far = card(kf, 'B', 0.5);
                    pairs.push(Pair {
                        label: format!(
                            "{kn:?} nearer, {kf:?} farther, {} listed first",
                            if near_first { "nearer" } else { "farther" }
                        ),
                        predicted: predicted_in_a_model(&near, &far, near_first),
                        near,
                        far,
                        holder: Holder::OneModel { statics: false, near_first },
                    });
                }
            }
        }
    }
    pairs
}

/// Two see-through meshes of one model, one behind the other, by their
/// kinds (the deferred list's "Two soft meshes of one model"): in tcn01,
/// cards 1 m square, red the nearer and blue 0.5 m farther east and north,
/// a dynamic placeable each pair, read as `batch9`'s pairs (the overlap's
/// mixed pixels: the farther drawn first). `MG_B10_SET`: `same`
/// ([`same_kind_pairs`]) or `mixed` ([`mixed_kind_pairs`]); the kinds are
/// [`Kind`]'s.
///
/// Predicted before the run ([`predicted_in_a_model`]): the hint's and the
/// plain DXT5's meshes before the others, in the reverse of the model's
/// order; the MTR's and mesh alpha's in the model's order; the textures'
/// means and a shared texture changing nothing; the controls the farther
/// first.
///
/// Seen (2026-11-28, 89.8193.37): not as predicted. Of one kind, every
/// pair in the model's order (the one listed first drawn first), for the
/// hint, the MTR, the DXT5 and mesh alpha alike, whatever the means or a
/// shared texture; the controls the farther first. Of two kinds, a hint
/// mesh after the other kinds' whichever is listed first or nearer, the
/// others in the model's order (`soft::reading_soft_depth`'s hint pairs,
/// reversed, were of a model of more than 16 hint meshes:
/// [`batch10_see_through_confirmed`]). Moonglow, which had put an
/// object's soft parts by their meshes' depth, agreed in 15 and 18 of 24;
/// since `see_through_order` (the same pictures, drawn again: the ones the
/// rule was made from) in all of them.
#[test]
#[ignore]
fn batch10_soft_kinds_in_a_model() {
    let set = std::env::var("MG_B10_SET").unwrap_or_else(|_| "same".into());
    let pairs = match set.as_str() {
        "mixed" => mixed_kind_pairs(),
        _ => same_kind_pairs(),
    };
    shoot_kind_pairs(&format!("batch10_kinds_{set}"), &pairs, &set, &[]);
}

/// The pairs of [`batch10_static_against_soft`]: a static card of mesh
/// alpha (opaque texture) against
///
/// - a dynamic hint card, either nearer, either placed first (static
///   first: the static parts go into the draw buckets before the dynamic
///   objects');
/// - a static hint, MTR or plain DXT5 card, the means 0.9 and 0.3 either
///   way, either nearer (by the means, the higher first, if the client's
///   texture order holds across kinds);
/// - shiny water of a static placeable, either nearer (the card first:
///   the water is drawn after the framebuffer's copy);
/// - a hint card in the same static model, the means either way (by the
///   means);
/// - controls: two static alpha cards of means 0.9 and 0.3 (by the
///   means, read in `batch9_static_alpha_mean`), and a dynamic hint card
///   against a dynamic alpha card (two placeables, by their origins: the
///   farther first).
fn static_pairs() -> Vec<Pair> {
    let mut pairs = Vec::new();
    let two = |near_static, far_static, near_first| Holder::TwoPlaceables {
        near_static,
        far_static,
        near_first,
    };
    // (The dynamic hint card.)
    for static_near in [true, false] {
        for near_first in [true, false] {
            let s = card(Kind::Alpha, 'R', 1.0);
            let h = card(Kind::Hint, 'B', 0.5);
            let (near, far) = if static_near { (s, h) } else { (h, s) };
            pairs.push(Pair {
                label: format!(
                    "static alpha {} dynamic hint, near first {near_first}",
                    if static_near { "before" } else { "behind" }
                ),
                near,
                far,
                holder: two(static_near, !static_near, near_first),
                predicted: 'R',
            });
        }
    }
    // (Static cards of the soft kinds, by the means.)
    for kind in [Kind::Hint, Kind::Mtr, Kind::Dxt5] {
        for (static_mean, other_mean) in [(0.9, 0.3), (0.3, 0.9)] {
            for static_near in [true, false] {
                let s = card(Kind::Alpha, 'R', static_mean);
                let o = card(kind, 'B', other_mean);
                let (near, far) = if static_near { (s, o) } else { (o, s) };
                pairs.push(Pair {
                    label: format!(
                        "static alpha {static_mean} {} static {kind:?} {other_mean}",
                        if static_near { "before" } else { "behind" }
                    ),
                    near,
                    far,
                    holder: two(true, true, true),
                    predicted: if static_mean > other_mean { 'R' } else { 'B' },
                });
            }
        }
    }
    // (Water: the card's color through it where the card is drawn first.)
    for static_near in [true, false] {
        let s = card(Kind::Alpha, 'R', 1.0);
        let w = card(Kind::Water, 'G', 1.0);
        let (near, far) = if static_near { (s, w) } else { (w, s) };
        pairs.push(Pair {
            label: format!(
                "static alpha {} static water",
                if static_near { "before" } else { "behind" }
            ),
            near,
            far,
            holder: two(true, true, true),
            predicted: 'R',
        });
    }
    // (One static model.)
    for (alpha_mean, hint_mean) in [(0.9, 0.3), (0.3, 0.9)] {
        let near = card(Kind::Alpha, 'R', alpha_mean);
        let far = card(Kind::Hint, 'B', hint_mean);
        pairs.push(Pair {
            label: format!("one static model: alpha {alpha_mean} before hint {hint_mean}"),
            near,
            far,
            holder: Holder::OneModel { statics: true, near_first: true },
            predicted: if alpha_mean > hint_mean { 'R' } else { 'B' },
        });
    }
    // (Controls.)
    for (near_mean, far_mean) in [(0.9, 0.3), (0.3, 0.9)] {
        pairs.push(Pair {
            label: format!("control: static alpha {near_mean} before static alpha {far_mean}"),
            near: card(Kind::Alpha, 'R', near_mean),
            far: card(Kind::Alpha, 'B', far_mean),
            holder: two(true, true, true),
            predicted: if near_mean > far_mean { 'R' } else { 'B' },
        });
    }
    for hint_near in [true, false] {
        let h = card(Kind::Hint, 'R', 0.5);
        let a = card(Kind::Alpha, 'B', 1.0);
        let (near, far) =
            if hint_near { (h, a) } else { (Card { color: 'R', ..a }, Card { color: 'B', ..h }) };
        pairs.push(Pair {
            label: format!("control: dynamic {:?} before dynamic {:?}", near.kind, far.kind),
            near,
            far,
            holder: two(false, false, true),
            predicted: 'B',
        });
    }
    pairs
}

/// A static see-through mesh against the other see-through meshes (the
/// deferred list's "See-through meshes": a static one was drawn by depth
/// against a soft texture's parts and water, the client's order there not
/// read): [`static_pairs`], in tcn01, read as
/// [`batch10_soft_kinds_in_a_model`]'s.
///
/// Predicted before the run: each pair's in [`static_pairs`]: the static
/// geometry's meshes before the dynamic objects', and among them by their
/// textures' alpha means whatever their kind; water after the card.
///
/// Seen (2026-11-28): as predicted but where a static MTR card was the
/// other: drawn first in all four pairs, whatever the means (its bitmap,
/// the MTR's name, has no texture of its own: taken as of mean 1,
/// confirmed in [`batch10_see_through_confirmed`]); and the dynamic alpha
/// card nearer than a dynamic hint card drawn after it, by the origins.
/// Moonglow agreed before in 13 of 24 (Shaders off) and 14 (on) (as then
/// read, whether or not both cards were in the picture; run1-static.log,
/// line 82). Since: with the Shaders on in all; with them
/// off in all that can be read: 16 by the red (drawn first since the water
/// with the hint goes after, 2026-11-30), 17 not readable, the water being
/// opaque. The rule was made from these pictures too.
#[test]
#[ignore]
fn batch10_static_against_soft() {
    // (Pair 17, a static card behind static water, Shaders off: not readable,
    // Moonglow's own water being opaque and not green; the deferred list's
    // "Static water and a static card". Pair 16, the card before it, is read
    // by the red.)
    let side = "moonglow (own shader)";
    let known = [Known { side, pair: 17, reads: '?' }];
    shoot_kind_pairs("batch10_static_s", &static_pairs(), "static", &known);
}

/// The pairs of [`batch10_see_through_confirmed`], each predicted by the
/// rule the first two runs gave (`see_through_order` in mg-render):
///
/// - one dynamic model of 20 cards of one kind (the hint's, the MTR's),
///   the nearer the 1st, 2nd, 11th or 19th and the farther the next, the
///   others under the ground: the client's `std::sort` of an object's
///   see-through meshes by the hint (libstdc++'s introsort, whose
///   partitions move meshes of one key past each other once there are more
///   than 16; 16 or fewer it leaves in the model's order, as the first
///   runs' two did). Its order for 20 of one key, simulated: the 11th,
///   then the 20th to the 12th, then the 1st, then the 10th to the 2nd; so
///   the 1st before the 2nd, the 2nd after the 3rd, the 11th before the
///   12th, the 19th after the 20th;
/// - a static MTR card (its texture's mean 0.9) against a static alpha
///   card of mean 0.95, either nearer: the MTR's first (its bitmap's mean
///   1, the bitmap no texture of its own);
/// - two dynamic placeables, a plain DXT5 card and a hint card, either
///   nearer, and an MTR card nearer than an alpha card: the farther
///   first, whatever the kinds.
fn confirmed_pairs() -> Vec<Pair> {
    let mut pairs = Vec::new();
    for kind in [Kind::Hint, Kind::Mtr] {
        for (at, predicted) in [(0, 'R'), (1, 'B'), (10, 'R'), (18, 'B')] {
            pairs.push(Pair {
                label: format!("{kind:?}: 20 meshes, the nearer the {}th", at + 1),
                near: card(kind, 'R', 0.5),
                far: card(kind, 'B', 0.5),
                holder: Holder::Crowded { meshes: 20, at },
                predicted,
            });
        }
    }
    let two = |near_static, far_static| Holder::TwoPlaceables {
        near_static,
        far_static,
        near_first: true,
    };
    for mtr_near in [true, false] {
        let m = card(Kind::Mtr, 'R', 0.9);
        let a = card(Kind::Alpha, 'B', 0.95);
        let (near, far) =
            if mtr_near { (m, a) } else { (Card { color: 'R', ..a }, Card { color: 'B', ..m }) };
        pairs.push(Pair {
            label: format!("static {:?} before static {:?}", near.kind, far.kind),
            near,
            far,
            holder: two(true, true),
            predicted: if mtr_near { 'R' } else { 'B' },
        });
    }
    for (near_kind, far_kind) in
        [(Kind::Dxt5, Kind::Hint), (Kind::Hint, Kind::Dxt5), (Kind::Mtr, Kind::Alpha)]
    {
        pairs.push(Pair {
            label: format!("dynamic {near_kind:?} before dynamic {far_kind:?}"),
            near: card(near_kind, 'R', 0.5),
            far: card(far_kind, 'B', 0.5),
            holder: two(false, false),
            predicted: 'B',
        });
    }
    pairs
}

/// The first two runs' rule held to new pairs ([`confirmed_pairs`]), in
/// tcn01, read as [`batch10_soft_kinds_in_a_model`]'s.
///
/// Predicted before the run: each pair's in [`confirmed_pairs`].
///
/// Seen (2026-11-28): as predicted but for the MTR's 20 meshes, which kept
/// the model's order (the 2nd before the 3rd, the 19th before the 20th):
/// only the hint's meshes are sorted (as `soft::reading_soft_depth`'s
/// hint pairs went and its MTR pairs did not). The hint's four, the static
/// MTR's two and the dynamic three as predicted. Moonglow, the same
/// pictures drawn again with the hint's meshes put in `std::sort`'s order
/// (`std_sort_order` in mg-render), is as the client's record. The rule
/// was made from the 72 pairs before these (computed: 24 + 24 + 24); of
/// these 13, 11 were as predicted, and it was then changed for the MTR's
/// two (pairs 5 and 7), so the rule as it stood had no fresh test
/// (`see_through_fresh` since).
#[test]
#[ignore]
fn batch10_see_through_confirmed() {
    shoot_kind_pairs("batch10_confirm_c", &confirmed_pairs(), "confirm", &[]);
}

// ---------------------------------------------------------------------------
// The shadow plane's own world position beside its alpha.

/// The lamp post's light offset (placeables.2da row 73's `LightOffsetX`
/// and `Y`; its `Z`, 3.87363, and `fx_placeable01`'s lift, 3).
const LAMP_LIGHT: [f32; 2] = [0.003989, 0.010826];

/// What a painted run of the plane paints beside its vertex alpha (red):
/// the world's x, y or z of the fragment (from `vPosView` and
/// `m_view_inv`), its fraction in green and its whole metres in blue as
/// `8 k + 4` (k from x − 6, y − 6 or z + 4: 0 to 31), so that the plane's
/// pixels are told apart from the ground's (every value exact: the
/// client's pictures hold what is painted, `batch6_lamp_shadow_levels`'
/// 128 and 64 read back as such).
fn plane_paint(base: &GameData, axis: char) -> String {
    if axis == 'g' {
        // (The alpha's change across the screen: a pixel right in green, a
        // pixel up in blue, 0.5 none, by 40 times.)
        return patched(
            &program(base, "fs_shadowplane"),
            "gl_FragColor = FragmentColor;",
            "float mgA = VertexColor.a;\n\
             \tgl_FragColor = vec4(mgA, 0.5 + 40.0 * dFdx(mgA), 0.5 + 40.0 * dFdy(mgA), 1.0);",
        );
    }
    let v = match axis {
        'x' => "mgW.x - 6.0",
        'y' => "mgW.y - 6.0",
        _ => "mgW.z + 4.0",
    };
    patched(
        &program(base, "fs_shadowplane"),
        "gl_FragColor = FragmentColor;",
        &format!(
            "vec3 mgW = (m_view_inv * vec4(vPosView, 1.0)).xyz;\n\
             \tfloat mgV = clamp({v}, 0.0, 31.99);\n\
             \tgl_FragColor = vec4(VertexColor.a, fract(mgV), (8.0 * floor(mgV) + 4.0) / 255.0, 1.0);"
        ),
    )
}

/// A painted run's value at pixel `i` of `img` (the alpha and the axis'
/// metres), where the plane is: the pixel differs from the run without
/// creatures' shadows (`off`) and its blue is `8 k + 4`.
fn painted(img: &Rgba, off: &Rgba, i: usize, axis: char) -> Option<(f32, f32)> {
    let p = &img.data[i..i + 3];
    let o = &off.data[i..i + 3];
    if p.iter().zip(o).all(|(a, b)| a.abs_diff(*b) <= 2) || p[2] % 8 != 4 {
        return None;
    }
    let base = match axis {
        'x' | 'y' => 6.0,
        _ => -4.0,
    };
    let whole = f32::from(p[2] / 8);
    Some((f32::from(p[0]) / 255.0, base + whole + f32::from(p[1]) / 255.0))
}

/// A scene of [`plane_runs`]: lamp posts (their places and whether low,
/// `LightOffsetZ` 1.5), commoners (their places and the lamp each faces
/// away from), the player's place being the area's start (20, 20).
struct LampScene {
    name: &'static str,
    /// The area's tileset (`ttr01` by night, or `tic01`'s room).
    tileset: &'static str,
    lamps: Vec<([f32; 2], bool)>,
    /// The lamps' facing (degrees).
    facing: f32,
    casters: Vec<[f32; 2]>,
    /// Other objects placed (`dynamic` and `static` armoires, a `door`),
    /// each where and facing which way (degrees).
    others: Vec<(&'static str, [f32; 2], f32)>,
}

/// A run's picture and its reading's area, kept for Moonglow's side.
struct Shot {
    img: Rgba,
    dir: PathBuf,
    are: Gff,
    git: Gff,
}

/// Shoots `scene` once per run of `runs`: `x`, `y` and `z` with the
/// plane painted ([`plane_paint`]), `off` without creatures' shadows,
/// each from nearly overhead (`SetCameraFacing(90, 25, 10)`, the plane's
/// fade 1), in ttr01 by night, ambient and diffuse 0x303030, no sun or
/// moon shadows, ShadowOpacity 100.
fn plane_runs(scene: &LampScene, runs: &[char]) -> HashMap<char, Shot> {
    let base = base_game();
    let lamp_row: Vec<String> = {
        let t = base.resman.get_named("placeables", ResType::TWODA).unwrap();
        let t = String::from_utf8_lossy(&t).into_owned();
        t.lines()
            .find(|l| l.split_whitespace().next() == Some("73"))
            .unwrap()
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut low_row = 73;
    if scene.lamps.iter().any(|l| l.1) {
        let (mut t, first) = placeables_with(&base, &[]);
        let mut r = lamp_row.clone();
        r[0] = first.to_string();
        r[7] = "1.5".into();
        t += &(r.join(" ") + "\n");
        files.push(("placeables.2da".into(), t.into_bytes()));
        low_row = first;
    }
    // (`MG_B10_SR`: the lamps' light given that `shadowradius`.)
    if let Some(radius) = shadow_radius_set() {
        files.push(("fx_placeable01.mdl".into(), lamp_light(radius).into_bytes()));
    }
    let light = Lighting { ambient: 0x303030, diffuse: 0x303030, main_light: 0, only_tile: None };
    let mut shots = HashMap::new();
    for &run in runs {
        let mut overrides = files.clone();
        if run != 'o' {
            overrides.push(("fs_shadowplane.shd".into(), plane_paint(&base, run).into_bytes()));
        }
        let mut r = Reading::new(
            &format!("{}_{run}", scene.name),
            scene.tileset,
            light,
            &as_refs(&overrides),
        );
        for (label, v) in
            [("SunShadows", 0u8), ("MoonShadows", 0), ("ShadowOpacity", 100), ("IsNight", 1)]
        {
            r.are.root.set(label, Value::Byte(v));
        }
        // (`MG_B10_DAY`: the area by day.)
        if std::env::var_os("MG_B10_DAY").is_some() {
            r.are.root.set("IsNight", Value::Byte(0));
        }
        for &at in &scene.casters {
            let at = Vec3::new(at[0], at[1], 0.0);
            let lamp = scene
                .lamps
                .iter()
                .map(|l| Vec3::new(l.0[0], l.0[1], 0.0))
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
                .unwrap();
            let facing = (at - lamp).y.atan2((at - lamp).x).to_degrees();
            // (`MG_B10_CREATURE`: another creature in the commoners' places.)
            let creature = std::env::var("MG_B10_CREATURE").unwrap_or_else(|_| "nw_commale".into());
            super::batch3::put_creature(&mut r, &creature, at.to_array(), facing);
        }
        for &(at, low) in &scene.lamps {
            let row = if low { low_row } else { 73 };
            r.place(row, [at[0], at[1], 0.0], scene.facing, &[("Static", Value::Byte(0))]);
        }
        for &(kind, at, facing) in &scene.others {
            let at = [at[0], at[1], 0.0];
            let put = super::batch2::put;
            match kind {
                "door" => put(&mut r, ResType::UTD, "nw_door_ttr_01", "Door List", at, facing, &[]),
                _ => {
                    let fixed = Value::Byte(u8::from(kind == "static"));
                    let list = "Placeable List";
                    put(
                        &mut r,
                        ResType::UTP,
                        "plc_armoire",
                        list,
                        at,
                        facing,
                        &[("Static", fixed)],
                    );
                }
            }
        }
        let (are, git) = (r.are.clone(), r.git.clone());
        let body = format!("{INVISIBLE}\n{}", super::batch3::WHERE);
        let mode = if run == 'o' { 0 } else { 2 };
        // (`MG_B10_CAMERA`: another facing for the camera.)
        let facing = std::env::var("MG_B10_CAMERA").ok().and_then(|f| f.parse().ok());
        // (`MG_CASTING_LIGHTS`: the client's `max-casting-lights`.)
        let mut settings = super::batch3::shadow_settings(mode);
        if let Ok(n) = std::env::var("MG_CASTING_LIGHTS") {
            settings = settings.replace(
                "\t[graphics.shadows]\n",
                &format!("\t[graphics.shadows]\n\t\tmax-casting-lights = {n}\n"),
            );
        }
        let (dir, img) = r.shoot(
            &enter(&super::readings::logged(&body), (facing.unwrap_or(90.0), 25.0, 10.0)),
            &settings,
        );
        print_log(&dir);
        shots.insert(run, Shot { img, dir, are, git });
    }
    shots
}

/// `MG_B10_SR`: a `shadowradius` the lamps' light is given in place of
/// `fx_placeable01`'s 15.
fn shadow_radius_set() -> Option<f32> {
    std::env::var("MG_B10_SR").ok().and_then(|v| v.parse().ok())
}

/// `fx_placeable01` as the game ships it (radius 10, lifted 3) with
/// `shadow_radius`.
fn lamp_light(shadow_radius: f32) -> String {
    format!(
        "newmodel fx_placeable01\nsetsupermodel fx_placeable01 NULL\nclassification effect\n\
         setanimationscale 1\nbeginmodelgeom fx_placeable01\nnode dummy fx_placeable01\n  \
         parent NULL\n  position 0 0 0\n  orientation 0 0 0 0\nendnode\n\
         node light AuroraLight01\n  parent fx_placeable01\n  ambientonly 0\n  shadow 1\n  \
         isdynamic 0\n  affectdynamic 1\n  lightpriority 4\n  fadingLight 1\n  \
         position 0 0 0\n  orientation 0 0 0 0\n  radius 10\n  color 0 0 0\n  \
         shadowradius {shadow_radius}\n  verticaldisplacement 3\nendnode\nendmodelgeom fx_placeable01\n\
         donemodel fx_placeable01\n"
    )
}

/// A pixel of the plane read in every painted run: where it is on the
/// screen, its world place (x, y and, where read, z) and its alpha.
struct PlanePixel {
    px: [usize; 2],
    at: Vec3,
    z_read: bool,
    alpha: f32,
}

/// The plane's pixels of `shots` (an `x` and a `y` run, `z` if there, and
/// `off`), each read in all of them, the alpha of the `x` run's.
fn plane_pixels(shots: &HashMap<char, Shot>) -> Vec<PlanePixel> {
    let off = &shots[&'o'].img;
    let (w, h) = (off.width as usize, off.height as usize);
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let read = |c: char| shots.get(&c).and_then(|s| painted(&s.img, off, i, c));
            let (Some((alpha, wx)), Some((_, wy))) = (read('x'), read('y')) else { continue };
            let z = read('z');
            out.push(PlanePixel {
                px: [x, y],
                at: Vec3::new(wx, wy, z.map_or(0.0, |z| z.1)),
                z_read: z.is_some(),
                alpha,
            });
        }
    }
    out
}

/// The client's camera for `SetCameraFacing(90, 25, 10)` about the player
/// as `batch6_lamp_shadow_levels` fits it, and where a world point is on
/// its screen (fractions).
fn overhead_camera(pc: Vec3) -> Camera {
    super::batch4::close_camera(pc, (90.0, 25.0, 10.0))
}

/// The player's place, as the reading's log has it (`MG_PC`).
fn logged_pc(dir: &Path) -> Vec3 {
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    log.lines()
        .find_map(|l| {
            let p: Vec<f32> = l
                .split("MG_PC ")
                .nth(1)?
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .collect();
            (p.len() == 3).then(|| Vec3::new(p[0], p[1], p[2]))
        })
        .unwrap_or(Vec3::new(20.0, 20.0, 0.0))
}

/// Where the commoners stand, as the reading's log has them (`MG_AT`),
/// each placed one's nearest.
fn logged_casters(dir: &Path, placed: &[[f32; 2]]) -> Vec<Vec3> {
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let at: Vec<Vec3> = log
        .lines()
        .filter_map(|l| {
            let p: Vec<f32> = l
                .split("MG_AT ")
                .nth(1)?
                .split_whitespace()
                .skip(1)
                .filter_map(|v| v.parse().ok())
                .collect();
            (p.len() == 3).then(|| Vec3::new(p[0], p[1], p[2]))
        })
        .collect();
    placed
        .iter()
        .map(|&[x, y]| {
            let p = Vec3::new(x, y, 0.0);
            at.iter()
                .copied()
                .filter(|a| (*a - p).truncate().length() < 1.5)
                .min_by(|a, b| (*a - p).length().total_cmp(&(*b - p).length()))
                .unwrap_or(p)
        })
        .collect()
}

/// The median of `v` (sorted in place); NaN where empty.
fn median(v: &mut [f32]) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

/// How dark Moonglow's picture `on` is against `off` at world point `at`
/// seen by `camera` (1 less the ratio of their brightness), where lit.
fn moonglow_dark(on: &Rgba, off: &Rgba, camera: &Camera, at: Vec3) -> Option<f32> {
    let (x, y) = project(camera, at, on.width, on.height);
    if x < 0.0 || y < 0.0 || x >= on.width as f32 || y >= on.height as f32 {
        return None;
    }
    let i = (y as usize * on.width as usize + x as usize) * 4;
    let lum = |img: &Rgba| img.data[i..i + 3].iter().map(|&c| f32::from(c)).sum::<f32>();
    (lum(off) >= 6.0).then(|| 1.0 - lum(on) / lum(off))
}

/// The plane read by its own world position (the deferred list's
/// "Shadows" (c): the lamp-shadow rule, alpha = (√(r² − h²) − d) / r, ran
/// about 0.02 dark against the client, with `d` the distance the fitted
/// camera put each pixel at): `batch6_lamp_shadow_levels`' scene (ttr01
/// by night, a lamp post at (22, 22), eight commoners about it), the plane
/// painted with its alpha and the world's x, y and z of each of its
/// pixels ([`plane_paint`]), so that no camera is fitted. `MG_B10_RING`:
/// `a`, [`super::batch6::LAMP_RING`]'s commoners (2 to 12 m out at
/// bearings 0 to 315); `b`, the same distances turned three places on
/// (each bearing another distance); `a90` and `a180`, ring `a` with the
/// lamp post turned 90 and 180 degrees; `ag`, ring `a` with a run more,
/// the plane painted with its alpha's change across the screen
/// ([`plane_paint`]'s `g`); `ac`, ring `a` from the camera
/// `MG_B10_CAMERA` gives the facing of. Prints, per commoner, the median of
/// the client's alpha less the rule's at the painted place (its own z
/// and the lamp's light at its row's offset), the fitted camera's error
/// (its ground point against the painted one), and Moonglow's Fast and
/// High at the painted place; every pixel to `plane_world_<ring>.csv`.
///
/// Predicted before the run: the painted places are the ground's (z within
/// 0.05 of the commoners' feet) and the fitted camera is off by up to
/// half a metre, more toward the picture's edges; by the painted places
/// the alpha is the rule's within 0.01 at every commoner and bearing, the
/// 0.02 of the fitted camera's readings its error.
///
/// Predicted before the turned runs (`a90`, `a180`), from `a` and `b`
/// (which put the alpha as from a source 0.18 to 0.26 m east and 0.06 to
/// 0.08 m north of the lamp's light, a radius of about 14.5): where that
/// offset is the lamp's model's, it turns with the lamp (`a90` about 0.07
/// m west and 0.25 north, `a180` 0.25 west and 0.07 south); where it is
/// not, it stays.
///
/// Predicted before `ag` and `ac`: where the plane's alpha is the rule's
/// from a point source, its change across the screen points, at every
/// pixel, away from that source (0.2 to 0.26 m east of the lamp's light),
/// and is 1 over about 14.5 a metre; where the client interpolates a
/// vertex alpha over the plane's triangles, it is the same over each
/// triangle and turns only at their edges. From the camera turned to
/// face east (`ac`, `MG_B10_CAMERA=0`): the offset stays 0.2 to 0.26 m
/// east where it is the world's, turns to about 0.25 m north (the
/// screen's right) where it is the view's.
///
/// Seen (2026-11-28): the painted places are the ground's (z the feet's
/// exactly) and the fitted camera was off by 0.05 to 0.12 m, so it was not
/// the 0.02. The client's alpha runs under the rule's by an amount of its
/// own for each shadow, the same along it: ring `a` east (9 m) −0.003,
/// northeast −0.014, north −0.015, northwest −0.024, southwest −0.044,
/// south −0.011, southeast −0.019; ring `b` (other distances at the same
/// bearings) east −0.004 to southwest −0.042. Every pixel of each ring is
/// fitted (to 0.004 to 0.006, against 0.022 and 0.034 by the rule) by the
/// rule from a source 0.18 to 0.26 m east and 0.06 to 0.08 m north of the
/// lamp's light, of radius 14.4 to 14.7. Turned 90 and 180 degrees, the
/// lamp changed nothing (the same offset, 0.24 to 0.26 east, and each
/// shadow's amount within 0.002): not its model's.
///
/// Seen in `ag` and `ac` (2026-11-28): with the camera turned to face
/// east the offset stayed east (0.15 m east, 0.01 north, radius 14.5,
/// each shadow's amount within 0.001 of `ag`'s): the world's, not the
/// view's, as predicted for a world offset. The gradient run settled
/// nothing: at 40 times, its steps (1/255) hold the alpha's change to
/// 0.0001 a pixel, about the spread a point source gives over one
/// shadow, so the per-pixel and the per-triangle readings look alike
/// (one to four levels for each shadow either way); its means run 0.0002
/// to 0.0003 a pixel over the radial fit's for four shadows of six.
///
/// Settled from the same pictures (2026-11-28): over each shadow the
/// alpha is flat in the world (an affine fit to 0.0011, the pictures'
/// own steps, where the radial one is 0.0013 to 0.0022), its gradient
/// 1/14.2 a metre and turned from the lamp's direction by up to 16
/// degrees, toward the middles of 40-degree sectors: the client's plane
/// is a fan of nine triangles about the lamp's light, corners east and
/// every 40 degrees on, its alpha the rule's at the corners and blended
/// between (every pixel of every ring to 0.0016 to 0.0020, where the
/// rule's straight distance was 0.016 to 0.019; nine and east the best
/// of 5 to 16 and every degree, in all five rings). Moonglow takes the
/// distance over that fan since (`mg_render::fan_distance`), and drawn
/// again beside these pictures each shadow is within 0.003 of the
/// client's (ring `a`) where it was 0.003 to 0.044 under.
///
/// Predicted before ring `a` with a `shadowradius` of 25 (`MG_B10_SR=25`,
/// the replays' south-west commoner 10.5 m out darker than the fan by
/// 0.05): the alpha follows the fan out to a rim about 13 to 15 m from
/// the light, every shadow nearer than that within 0.003, and the
/// south-west one darker than the fan only past that rim. Seen
/// (2026-11-28): no rim. Every shadow but the south-west one within 0.001
/// of the rule; that one lies on ground 1.78 m below the commoner's feet
/// (the painted heights), 21 m from the lifted light along it, and at
/// the feet's height the rule is within 0.03 of the client, Moonglow
/// within 0.0045 (Fast) and 0.0039 (High) of the client there. The
/// replays' 0.05 came from a place the camera's fit put 5.9 m off on that
/// lower ground: not the client's.
#[test]
#[ignore]
fn batch10_plane_world() {
    let _ = oracle_tool!("nwn_script_comp");
    let ring_name = std::env::var("MG_B10_RING").unwrap_or_else(|_| "a".into());
    let lamp = super::batch6::LAMP_AT;
    let turn = if ring_name == "b" { 3 } else { 0 };
    let facing = match ring_name.as_str() {
        "a90" => 90.0,
        "a180" => 180.0,
        _ => 0.0,
    };
    let ring = super::batch6::LAMP_RING;
    let casters: Vec<[f32; 2]> = (0..ring.len())
        .map(|k| {
            let bearing = ring[k].0.to_radians();
            let d = ring[(k + turn) % ring.len()].1;
            [lamp[0] + bearing.cos() * d, lamp[1] + bearing.sin() * d]
        })
        .collect();
    let scene = LampScene {
        name: match ring_name.as_str() {
            "b" => "batch10_plane_b",
            "a90" => "batch10_plane_a90",
            "a180" => "batch10_plane_a180",
            "ag" => "batch10_plane_ag",
            "ac" => "batch10_plane_ac",
            _ if shadow_radius_set().is_some() => "batch10_plane_a_sr",
            _ => "batch10_plane_a",
        },
        tileset: "ttr01",
        lamps: vec![(lamp, false)],
        facing,
        casters: casters.clone(),
        others: Vec::new(),
    };
    let runs: &[char] = match ring_name.as_str() {
        "a" => &['x', 'y', 'z', 'o'],
        "ag" => &['x', 'y', 'g', 'o'],
        _ => &['x', 'y', 'o'],
    };
    let shots = plane_runs(&scene, runs);
    let dir = shots[&'o'].dir.clone();
    let pixels = plane_pixels(&shots);
    let stood = logged_casters(&shots[&'x'].dir, &casters);
    let pc = logged_pc(&shots[&'x'].dir);
    let (w, h) = (shots[&'o'].img.width, shots[&'o'].img.height);
    let camera = overhead_camera(pc);
    let x_shot = &shots[&'x'];
    let moonglow =
        super::batch6::moonglow_lamp_pictures(&dir, &x_shot.are, &x_shot.git, &camera, (w, h));
    let light = Vec3::new(lamp[0] + LAMP_LIGHT[0], lamp[1] + LAMP_LIGHT[1], 3.87363 + 3.0);
    let ground = |px: [usize; 2]| {
        let from = (camera.projection(w as f32 / h as f32) * camera.view()).inverse();
        let ndc = [
            (px[0] as f32 + 0.5) / w as f32 * 2.0 - 1.0,
            1.0 - (px[1] as f32 + 0.5) / h as f32 * 2.0,
        ];
        let at = |z: f32| {
            let p = from * glam::Vec4::new(ndc[0], ndc[1], z, 1.0);
            p.truncate() / p.w
        };
        let (a, b) = (at(0.2), at(0.8));
        a + (b - a) * (a.z / (a.z - b.z))
    };
    let mut csv = String::from("caster,px,py,x,y,z,z_read,d,alpha,rule,camera_d,fast,high\n");
    let mut per: Vec<[Vec<f32>; 6]> = vec![Default::default(); stood.len()];
    for p in &pixels {
        // (The commoner whose shadow it is: the nearest in bearing from
        // the lamp; not on the commoner itself.)
        let rel = (p.at - light).truncate();
        let k = (0..stood.len())
            .min_by(|&a, &b| {
                let ang = |c: Vec3| {
                    let r = (c - light).truncate();
                    r.angle_to(rel).abs()
                };
                ang(stood[a]).total_cmp(&ang(stood[b]))
            })
            .unwrap();
        if (p.at - stood[k]).truncate().length() < 0.5 || p.alpha <= 0.0 {
            continue;
        }
        let z = if p.z_read { p.at.z } else { stood[k].z };
        let at = p.at.with_z(z);
        let rule = mg_render::light_shadow_fall(light, shadow_radius_set().unwrap_or(15.0), at);
        let d = rel.length();
        let camera_d = (ground(p.px).truncate() - light.truncate()).length();
        let (fast, high) = moonglow.as_ref().map_or((None, None), |m| {
            (moonglow_dark(&m.1, &m.0, &camera, at), moonglow_dark(&m.2, &m.0, &camera, at))
        });
        let shown = |v: Option<f32>| v.map_or(String::new(), |v| format!("{v:.4}"));
        csv += &format!(
            "{k},{},{},{:.3},{:.3},{:.3},{},{d:.3},{:.4},{rule:.4},{camera_d:.3},{},{}\n",
            p.px[0],
            p.px[1],
            p.at.x,
            p.at.y,
            z,
            p.z_read,
            p.alpha,
            shown(fast),
            shown(high)
        );
        let v = &mut per[k];
        v[0].push(p.alpha - rule);
        v[1].push(camera_d - d);
        v[2].push(d);
        v[3].push(z - stood[k].z);
        if let Some(f) = fast {
            v[4].push(f - p.alpha);
        }
        if let Some(f) = high {
            v[5].push(f - p.alpha);
        }
    }
    std::fs::write(mg_testkit::test_output().join(format!("plane_world_{ring_name}.csv")), csv)
        .unwrap();
    eprintln!("{} plane pixels read by place", pixels.len());
    for (k, v) in per.iter_mut().enumerate() {
        let n = v[0].len();
        let [a, b, c, d, e, f] = v;
        eprintln!(
            "commoner {k} at {:.2} m, bearing {:.0}: {n:5} pixels, d {:.2}, client − rule {:+.4}, \
             camera's d − painted {:+.3} m, z − feet {:+.3}, Moonglow − client: Fast {:+.4}, High {:+.4}",
            (stood[k] - light).truncate().length(),
            (stood[k] - light).y.atan2((stood[k] - light).x).to_degrees(),
            median(c),
            median(a),
            median(b),
            median(d),
            median(e),
            median(f)
        );
    }
    eprintln!("{}", dir.display());
}

/// Which lamp's fall a shadow takes where two lamps light it (the
/// deferred list's "Shadows" (b): at High with several casting lights a
/// shadowed pixel took the darkest of their falls): ttr01 by night, two
/// low lamp posts (`LightOffsetZ` 1.5: long shadows) at (17, 22) and
/// (27, 22), the player at (20, 20) (nearer the west one, which the
/// client casts from); a commoner 4.5 m east of the west lamp, its shadow
/// running toward the east lamp, a commoner 4.5 m west of it, and one 2.5 m
/// east of the east lamp (so that Moonglow, whose creatures then cast
/// from their own nearest lamp, had the east lamp cast too). The plane painted
/// with its alpha and the world's x and y; per commoner, the client's
/// alpha against each lamp's fall at the painted place, and Moonglow's
/// Fast and High there.
///
/// Predicted before the run: the client's alpha is the west lamp's fall
/// (within the rule's own error) over the whole of the first commoner's
/// shadow, up to 0.3 lighter than the east lamp's near its end; Moonglow's
/// Fast as the client, its High (before) the east lamp's there.
///
/// Seen (2026-11-28): as predicted. Over the first commoner's shadow east
/// of it (1 to 3 m from the east lamp) the client's alpha 0.58, 0.52 and
/// 0.46 against the west lamp's fall 0.59, 0.52 and 0.46 and the east
/// one's 0.65, 0.72 and 0.78; Moonglow's High 0.62, 0.68 and 0.70 (the
/// darkest light's), Fast 0.55, 0.49 and 0.40; since the volumes are
/// counted light by light, High as Fast. The client cast from both lamps,
/// each commoner in its reach and the other lamp's post too (not the
/// one light of `batch6_light_shadow_ring`'s six lamp posts).
#[test]
#[ignore]
fn batch10_two_lamps() {
    let _ = oracle_tool!("nwn_script_comp");
    let west = [17.0, 22.0];
    let east = [27.0, 22.0];
    let casters = vec![[21.5, 22.0], [12.5, 22.0], [29.5, 22.0]];
    let scene = LampScene {
        name: "batch10_two_lamps",
        tileset: "ttr01",
        lamps: vec![(west, true), (east, true)],
        facing: 0.0,
        casters: casters.clone(),
        others: Vec::new(),
    };
    let shots = plane_runs(&scene, &['x', 'y', 'o']);
    let dir = shots[&'o'].dir.clone();
    let pixels = plane_pixels(&shots);
    let stood = logged_casters(&shots[&'x'].dir, &casters);
    let pc = logged_pc(&shots[&'x'].dir);
    let (w, h) = (shots[&'o'].img.width, shots[&'o'].img.height);
    let camera = overhead_camera(pc);
    let x_shot = &shots[&'x'];
    let moonglow =
        super::batch6::moonglow_lamp_pictures(&dir, &x_shot.are, &x_shot.git, &camera, (w, h));
    let source = |l: [f32; 2]| Vec3::new(l[0] + LAMP_LIGHT[0], l[1] + LAMP_LIGHT[1], 1.5 + 3.0);
    let (a, b) = (source(west), source(east));
    let mut csv = String::from("caster,x,y,alpha,west,east,fast,high\n");
    let mut per: Vec<[Vec<f32>; 4]> = vec![Default::default(); stood.len()];
    for p in &pixels {
        let k = (0..stood.len())
            .min_by(|&i, &j| {
                let d = |c: Vec3| (c - p.at).truncate().length();
                d(stood[i]).total_cmp(&d(stood[j]))
            })
            .unwrap();
        if (p.at - stood[k]).truncate().length() < 0.5 || p.alpha <= 0.0 {
            continue;
        }
        let at = p.at.with_z(stood[k].z);
        let (fa, fb) =
            (mg_render::light_shadow_fall(a, 15.0, at), mg_render::light_shadow_fall(b, 15.0, at));
        let (fast, high) = moonglow.as_ref().map_or((None, None), |m| {
            (moonglow_dark(&m.1, &m.0, &camera, at), moonglow_dark(&m.2, &m.0, &camera, at))
        });
        let shown = |v: Option<f32>| v.map_or(String::new(), |v| format!("{v:.4}"));
        csv += &format!(
            "{k},{:.3},{:.3},{:.4},{fa:.4},{fb:.4},{},{}\n",
            p.at.x,
            p.at.y,
            p.alpha,
            shown(fast),
            shown(high)
        );
        let v = &mut per[k];
        v[0].push(p.alpha - fa);
        v[1].push(p.alpha - fb);
        if let Some(f) = fast {
            v[2].push(f - fa);
        }
        if let Some(f) = high {
            v[3].push(f - fa);
        }
    }
    std::fs::write(mg_testkit::test_output().join("two_lamps.csv"), csv).unwrap();
    for (k, v) in per.iter_mut().enumerate() {
        let n = v[0].len();
        let [c, d, e, f] = v;
        eprintln!(
            "commoner {k} at ({:.2}, {:.2}): {n:5} pixels, client − west's fall {:+.4}, client − east's {:+.4}, \
             Moonglow − west's: Fast {:+.4}, High {:+.4}",
            stood[k].x,
            stood[k].y,
            median(c),
            median(d),
            median(e),
            median(f)
        );
    }
    eprintln!("{}", dir.display());
}

// ---------------------------------------------------------------------------
// Which lights cast the creatures' shadows where there are several.

/// A case of [`batch10_casting_lights`]: its tileset, its lamp posts (each
/// its place and whether low) and its commoners.
type CastingCase = (&'static str, Vec<([f32; 2], bool)>, Vec<[f32; 2]>);

/// The objects besides commoners and lamp posts of [`casting_case`]
/// `case`: in `kinds`, a dynamic armoire, a static one and a door, each
/// within both lamps' reach, their shadows apart.
fn casting_others(case: &str) -> Vec<(&'static str, [f32; 2], f32)> {
    match case {
        "kinds" => vec![
            ("dynamic", [21.5, 25.0], 270.0),
            ("static", [24.5, 25.5], 90.0),
            ("door", [21.5, 18.5], 0.0),
        ],
        // (Twelve dynamic armoires 4 m round one lamp post, each facing
        // it: whether the client casts every one, or caps them.)
        "ring" => (0..12)
            .map(|i| {
                let a = (i as f32 * 30.0).to_radians();
                ("dynamic", [22.0 + 4.0 * a.cos(), 22.0 + 4.0 * a.sin()], i as f32 * 30.0 + 180.0)
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The [`CastingCase`] named `case`.
fn casting_case(case: &str) -> CastingCase {
    // (Six lamp posts, as `batch6_light_shadow_ring`'s `lamps`; two, as
    // [`batch10_two_lamps`]'s.)
    let six: Vec<[f32; 2]> =
        [26.0, 14.0].iter().flat_map(|&y| [14.0, 20.0, 26.0].map(|x| [x, y])).collect();
    let toward_middle = |l: &[f32; 2]| [l[0], l[1] + if l[1] > 20.0 { -2.5 } else { 2.5 }];
    let two = [[17.0, 22.0], [27.0, 22.0]];
    let beside_two = vec![[21.5, 22.0], [12.5, 22.0], [29.5, 22.0]];
    match case {
        "six_ttr" => (
            "ttr01",
            six.iter().map(|&l| (l, false)).collect(),
            six.iter().map(toward_middle).collect(),
        ),
        "six_low" => (
            "ttr01",
            six.iter().map(|&l| (l, true)).collect(),
            six.iter().map(toward_middle).collect(),
        ),
        "six_tic" => (
            "tic01",
            six.iter().map(|&l| (l, false)).collect(),
            six.iter().map(toward_middle).collect(),
        ),
        "two_tic" => ("tic01", two.iter().map(|&l| (l, true)).collect(), beside_two),
        "two_high" => ("ttr01", two.iter().map(|&l| (l, false)).collect(), beside_two),
        // (The two lamp posts of `two_tic`, at their own height, a commoner
        // between them and the other kinds beside it: [`casting_others`].)
        "kinds" => ("tic01", two.iter().map(|&l| (l, false)).collect(), vec![[21.5, 22.0]]),
        // (Two lamp posts 1 m apart west of a commoner, its two shadows
        // falling east over each other.)
        "overlap" => (
            "tic01",
            [[17.0, 21.5], [17.0, 22.5]].iter().map(|&l| (l, false)).collect(),
            vec![[19.5, 22.0]],
        ),
        // (One lamp post, twelve armoires round it ([`casting_others`]),
        // a commoner 6.5 m out between two of them.)
        "ring" => {
            ("tic01", vec![([22.0, 22.0], false)], vec![[22.0 + 6.5 * 0.966, 22.0 + 6.5 * 0.259]])
        }
        // (One lamp post, twelve commoners 4 m round it: whether the
        // client casts every creature in one light's reach, or caps them.)
        "creature_ring" => (
            "tic01",
            vec![([22.0, 22.0], false)],
            (0..12)
                .map(|i| {
                    let a = (i as f32 * 30.0).to_radians();
                    [22.0 + 4.0 * a.cos(), 22.0 + 4.0 * a.sin()]
                })
                .collect(),
        ),
        // (`reading_light_shadows`' `equal_we`: two lamp posts 2.5 m west
        // and east of one creature.)
        "equal_we" => (
            "tic01",
            [[17.5, 22.0], [22.5, 22.0]].iter().map(|&l| (l, false)).collect(),
            vec![[20.0, 22.0]],
        ),
        other => panic!("no case {other}"),
    }
}

/// Which lights cast the creatures' shadows where several could (the
/// owner's ruling of 2026-11-28, "several lamps: read and match":
/// `batch6_light_shadow_ring`'s six lamp posts in tic01, one casting, the
/// one nearest the player; [`batch10_two_lamps`]' two low ones in ttr01,
/// both): [`plane_runs`]' readings of `MG_B10_CASE` ([`casting_case`]:
/// `six_ttr`, batch6's six lamp posts in ttr01 by night; `six_low`, the
/// same low; `two_tic`, batch10's two low lamp posts in tic01's room;
/// `two_high`, the two at the lamp post's own height in ttr01; `equal_we`), the player
/// at (20, 20). Each pixel of the plane is given to the commoner nearest
/// it and to the lamp it lies beyond that commoner from (within 30
/// degrees) whose fall ([`mg_render::light_shadow_fall`]) is nearest its
/// alpha; per commoner and lamp, the pixels and the median of the
/// client's alpha less that fall, and Moonglow's Fast and High there.
///
/// Predicted before the runs, by the two readings that differ: where the
/// interior room (tic01, its walls' flames) is what keeps the client to
/// one light, `six_ttr` has every lamp post cast (each commoner's own
/// lamp, the nearer ones' too), `two_tic` only the west one and
/// `two_high` both; where it is the lamps' height (low ones cast where
/// high ones don't), `six_ttr` one lamp (the nearest the player, as in
/// tic01), `two_tic` both and `two_high` the west one.
///
/// Seen (2026-11-28): neither. Both lamps cast in `two_tic` and in
/// `two_high`; in `six_ttr` three of the six, the two 6 m from the player
/// and (14, 14), the nearest of the four 8.5 m away once the lamp's light
/// offset (0.004, 0.011) is counted; the other three nothing, every pixel
/// of each shadow within 0.0025 of its lamp's fall. In `six_tic`
/// (batch6's room, its lamp posts high, commoners) the same three, and
/// with batch6's ogres (`MG_B10_CREATURE=nw_ogre01`) the same three.
/// (`batch6_light_shadow_ring`'s one lamp was by day: see below.)
///
/// Predicted before the runs with `max-casting-lights` set
/// (`MG_CASTING_LIGHTS`, `six_tic`): the lights nearest the player, as
/// many as it says: 1, only (20, 14); 2, (20, 14) and (20, 26). Seen:
/// so, each within 0.0025 of its fall.
///
/// Predicted before the run of `equal_we` (`reading_light_shadows`' two
/// lamp posts 2.5 m west and east of an ogre in tic01, where the client
/// was read to cast the west one's alone, by which half of the middle of
/// the picture was darker): by the three nearest the player, both lamps
/// cast the ogre, east and west of it, each by its own fall. Seen: so,
/// within 0.002, Moonglow too.
///
/// Predicted before the runs with the lamp posts read as casters of their
/// own and Moonglow casting from the three lights nearest its camera's
/// target (`six_tic`, `equal_we`): Moonglow's Fast and High within 0.01 of
/// the client on each commoner's shadows from (20, 14), (20, 26) and
/// (14, 14), and nothing from the other three; the posts cast from the
/// other chosen lamps in the client, and nothing in Moonglow, whose
/// placeables cast no light's shadow. And `reading_light_shadows`'
/// `equal_we` read again: both halves of the middle darker, the record's
/// "west lamp's alone" the larger of the two. Seen: Moonglow's Fast and
/// High within 0.0025 of the client on every commoner's shadow from the
/// three, by night (the reading's figures above, before the posts were
/// read apart, mixed the posts' shadows into the commoners'); the posts
/// cast from the other chosen lamps in the client, within 0.0015 of the
/// fall, and nothing in Moonglow (the deferred list's "Shadows"). But
/// `reading_light_shadows` saw the west lamp alone again: it is by day.
///
/// Predicted before `equal_we` by day (`MG_B10_DAY`, the ogre), since
/// `reading_light_shadows` (by day) still saw the west lamp alone from
/// three cameras: one lamp casts by day, the west one. Seen: so (the
/// west lamp's shadow alone, each pixel within 0.0025 of its fall), and
/// `reading_light_shadows` by night (`MG_B3_NIGHT`) both. Predicted
/// before `six_tic` by day (`MG_B10_DAY`) and by day with
/// `max-casting-lights` 2: one lamp, (20, 14), casts every commoner in
/// its reach, the setting changing nothing (as `batch6_light_shadow_ring`
/// by day, 1 and 3 alike). Seen: so, the commoners read from (20, 14) alone,
/// within 0.0025 of its fall, with 3 and with 2. By day one light casts,
/// the nearest the player; by night `max-casting-lights` of them, 3 as it
/// comes: Moonglow since, by its view's day or night
/// (`mg_render::Scene::light_shadows_by_day`).
///
/// Predicted before `six_tic` and `equal_we` by day run again with that
/// (the figures above were Moonglow casting three by day too, read only
/// where the client's plane lay), counting what Moonglow darkens where
/// the client lays no plane: under a twentieth of its darkened pixels,
/// the shadows' edges, at Fast and at High. Seen: more, but edges. By
/// day 553 of 4,498 (`six_tic`) and 93 of 502 (`equal_we`), by night
/// 1,490 of 11,168, Fast and High alike: every one a pixel's rim along a
/// shadow the client's plane has too (pictured), none a shadow from a lamp
/// the client does not cast from; the commoners' shadows from the chosen
/// lamps each within 0.0025 of the client's again, by day and by night.
/// (Lamp post (14, 14)'s row against lamp (20, 26), 0.24 over that fall,
/// is the far end of the post's own long shadow from (20, 14), there by
/// day too: the reading's split of it, not a shadow from (20, 26).)
///
/// Predicted before `kinds` and `overlap` by night (the owner's ruling of
/// 2026-11-28, "placeable lamp shadows: match"; Moonglow's dynamic
/// placeables and doors given the lights' shadows as its creatures have
/// them, its static placeables not): in `kinds` the dynamic armoire and
/// the door cast from both lamps, each shadow within 0.003 of its lamp's
/// fall, and the static armoire from neither (it casts the sun's alone);
/// each lamp post from the other lamp and none from its own; Moonglow's
/// Fast and High within 0.003 of the client on each. In `overlap`, where
/// the commoner's two shadows lie over each other, the client's alpha the
/// two laid one over the other (1 − (1 − a)(1 − b): two passes of its
/// plane), High's the same, Fast's the darker of the two.
///
/// Seen (2026-11-28): the dynamic armoire from both lamps, within 0.0014
/// of each fall, Moonglow's within 0.001; the static armoire nothing, in
/// the client and in Moonglow; each post from the other lamp (0.0005),
/// none from its own; the door from both (0.0007), Moonglow 0.06 darker
/// there, but the door stood at the room's north edge and its shadow lay
/// on the raised stone behind it, where the reading takes Moonglow's
/// pixel at the floor's height, not the client's: moved onto the floor.
/// And in `overlap` the client's alpha the darker fall (−0.003; the two
/// laid one over the other 0.23 darker), not as predicted: Fast's the
/// same (−0.0003), High's the two laid (+0.22 over the darker). High
/// takes the darker since (its lights laid in a mask of their own, the
/// least kept). Predicted before the runs again: the door on the floor
/// within 0.003 at Fast and High; High in `overlap` within 0.003 of the
/// darker.
/// Seen: so. The door on the floor from both lamps within 0.0011 of each
/// fall, Moonglow within 0.001 (Fast) and 0.0016 (High) of the client;
/// the dynamic armoire, the posts and the commoner within 0.0017 at both;
/// the static armoire casts nothing in either (what lies nearest it is the
/// dynamic armoire's shadow, Moonglow there as the client); High in
/// `overlap` +0.0000 from the darker, Fast −0.0003.
///
/// A post's shadow from its own lamp the rows cannot tell (the lamp a
/// centimeter from the post: no way "beyond" it), so it is read in the
/// picture: no plane at the posts' feet in the client's, and nothing drawn
/// there by Moonglow, which had planned a map for it (the lamp 2.1 m from
/// the post's middle, outside its 1.8 m ball) that drew nothing seen.
/// Since, a light knows its object (`PointLight::object`), which casts
/// none of its shadow. Predicted before the runs again: every row as
/// before, and Moonglow's pixels darkened where the client's plane is not
/// the same count. Seen: so (`kinds` 2,107 and 2,100 against 2,106 and
/// 2,099; each row within 0.0017 of the client's at Fast and High;
/// `overlap` High +0.0000 from the darker).
///
/// Predicted before `ring` (the owner's ruling of 2026-11-28, "high cost
/// for placeables: cap", to be followed by the client's rule where it has
/// one): one lamp post, twelve dynamic armoires 4 m round it, every one
/// casting within 0.003 of the lamp's fall, as every creature in reach
/// does (no cap in the client). Seen (2026-11-28): the armoires'
/// shadows read were within 0.002 of the fall, but the second had under
/// 20 pixels and the commoner's was not read, over the client's own plane
/// alone: that every one casts is unsupported, and whether the client caps
/// them is not settled. Moonglow's cap of six at High
/// (`mg_render::MAX_CAPPED_LIGHT_SHADOWS`) is the owner's ruling.
///
/// Predicted before `creature_ring` (whether Moonglow Client's creature
/// cap at High, `mg_render::Renderer::cap_creature_light_shadows`, has a
/// rule of the client's to follow): twelve commoners 4 m round one lamp
/// post, every one casting, as the armoires do. Seen (2026-11-29, twice):
/// ten commoners' shadows within 0.002 of the fall, read clean; two
/// unread: the one at (18.54, 20) lies under something darker (+0.16 to
/// +0.20; presumed the player's shadow, 1.5 m off), and the one at
/// (24, 25.46) has no pixel of the client's plane. (Moonglow's counts are
/// taken over the client's pixels alone, so its 0 there says nothing.) No
/// cap under ten, then; a client limit of ten or eleven is not excluded.
/// The cap is Moonglow Client's own, by the owner's ruling.
#[test]
#[ignore]
fn batch10_casting_lights() {
    let _ = oracle_tool!("nwn_script_comp");
    let case = std::env::var("MG_B10_CASE").unwrap_or_else(|_| "six_ttr".into());
    let (tileset, lamps, casters) = casting_case(&case);
    let name: &'static str = Box::leak(
        format!(
            "batch10_casting_{case}{}{}{}",
            std::env::var("MG_B10_CREATURE").map_or(String::new(), |c| format!("_{c}")),
            std::env::var("MG_CASTING_LIGHTS").map_or(String::new(), |n| format!("_cast{n}")),
            if std::env::var_os("MG_B10_DAY").is_some() { "_day" } else { "" }
        )
        .into_boxed_str(),
    );
    let others = casting_others(&case);
    let scene = LampScene {
        name,
        tileset,
        lamps: lamps.clone(),
        facing: 0.0,
        casters: casters.clone(),
        others: others.clone(),
    };
    let shots = plane_runs(&scene, &['x', 'y', 'o']);
    let dir = shots[&'o'].dir.clone();
    let pixels = plane_pixels(&shots);
    let stood = logged_casters(&shots[&'x'].dir, &casters);
    let pc = logged_pc(&shots[&'x'].dir);
    let (w, h) = (shots[&'o'].img.width, shots[&'o'].img.height);
    let camera = overhead_camera(pc);
    let x_shot = &shots[&'x'];
    let moonglow =
        super::batch6::moonglow_lamp_pictures(&dir, &x_shot.are, &x_shot.git, &camera, (w, h));
    let sources: Vec<Vec3> = lamps
        .iter()
        .map(|&(l, low)| {
            let up = if low { 1.5 } else { 3.87363 };
            Vec3::new(l[0] + LAMP_LIGHT[0], l[1] + LAMP_LIGHT[1], up + 3.0)
        })
        .collect();
    // (The lamp posts cast too, from the other lamps: casters of their own,
    // after the commoners, so that their shadows are not counted as a
    // commoner's.)
    let ground = stood.first().map_or(0.0, |s| s.z);
    let posts = lamps.iter().map(|&(l, _)| Vec3::new(l[0], l[1], ground));
    let placed = others.iter().map(|&(_, at, _)| Vec3::new(at[0], at[1], ground));
    let stood: Vec<Vec3> = stood.iter().copied().chain(posts).chain(placed).collect();
    // (Per caster and lamp: the client less the fall, Moonglow's Fast and
    // High less it.)
    let mut per: Vec<Vec<[Vec<f32>; 3]>> = vec![vec![Default::default(); lamps.len()]; stood.len()];
    for p in &pixels {
        let k = (0..stood.len())
            .min_by(|&i, &j| {
                let d = |c: Vec3| (c - p.at).truncate().length();
                d(stood[i]).total_cmp(&d(stood[j]))
            })
            .unwrap();
        let out = (p.at - stood[k]).truncate();
        if out.length() < 0.5 || p.alpha <= 0.0 {
            continue;
        }
        let at = p.at.with_z(stood[k].z);
        let beyond = |s: Vec3| {
            let from = (stood[k] - s).truncate();
            from.length() > 0.1 && out.normalize().dot(from.normalize()) > 30f32.to_radians().cos()
        };
        let Some(l) = (0..sources.len()).filter(|&l| beyond(sources[l])).min_by(|&a, &b| {
            let off =
                |l: usize| (mg_render::light_shadow_fall(sources[l], 15.0, at) - p.alpha).abs();
            off(a).total_cmp(&off(b))
        }) else {
            continue;
        };
        let fall = mg_render::light_shadow_fall(sources[l], 15.0, at);
        let v = &mut per[k][l];
        v[0].push(p.alpha - fall);
        if let Some(m) = &moonglow {
            if let Some(d) = moonglow_dark(&m.1, &m.0, &camera, at) {
                v[1].push(d - fall);
            }
            if let Some(d) = moonglow_dark(&m.2, &m.0, &camera, at) {
                v[2].push(d - fall);
            }
        }
    }
    eprintln!("{case}: the player at ({:.2}, {:.2})", pc.x, pc.y);
    for (k, row) in per.iter_mut().enumerate() {
        for (l, v) in row.iter_mut().enumerate() {
            let n = v[0].len();
            if n < 20 {
                // (A commoner whose shadow is hidden or not cast: said, of
                // one lamp's.)
                if k < casters.len() && lamps.len() == 1 {
                    let (fast, high) = (v[1].len(), v[2].len());
                    eprintln!(
                        "{case}: commoner {k} at ({:5.2}, {:5.2}): {n} pixels, too few to read \
                         (Moonglow: Fast {fast}, High {high})",
                        stood[k].x, stood[k].y
                    );
                }
                continue;
            }
            let [c, fast, high] = v;
            let (what, i) = if k < casters.len() {
                ("commoner", k)
            } else if k < casters.len() + lamps.len() {
                ("lamp post", k - casters.len())
            } else {
                (others[k - casters.len() - lamps.len()].0, k - casters.len() - lamps.len())
            };
            eprintln!(
                "{case}: {what} {i} at ({:5.2}, {:5.2}), lamp {l} at ({:.0}, {:.0}) ({:.1} m from the player): \
                 {n:5} pixels, client − fall {:+.4}, Moonglow − fall: Fast {:+.4} ({}), High {:+.4} ({})",
                stood[k].x,
                stood[k].y,
                lamps[l].0[0],
                lamps[l].0[1],
                (sources[l] - pc).truncate().length(),
                median(c),
                median(fast),
                fast.len(),
                median(high),
                high.len()
            );
        }
    }
    // (Where a commoner's shadows from two lamps lie over each other: the
    // alpha against the darker fall and against the two laid one over the
    // other, the client's and Moonglow's.)
    if lamps.len() == 2 {
        let mut over: [Vec<f32>; 6] = Default::default();
        for p in &pixels {
            let k = (0..stood.len())
                .min_by(|&i, &j| {
                    let d = |c: Vec3| (c - p.at).truncate().length();
                    d(stood[i]).total_cmp(&d(stood[j]))
                })
                .unwrap();
            let out = (p.at - stood[k]).truncate();
            if k >= casters.len() || out.length() < 0.5 || p.alpha <= 0.0 {
                continue;
            }
            let beyond = |s: Vec3| {
                let from = (stood[k] - s).truncate();
                out.normalize().dot(from.normalize()) > 15f32.to_radians().cos()
            };
            if !(beyond(sources[0]) && beyond(sources[1])) {
                continue;
            }
            let at = p.at.with_z(stood[k].z);
            let [a, b] = [0, 1].map(|l| mg_render::light_shadow_fall(sources[l], 15.0, at));
            let (darker, laid) = (a.max(b), 1.0 - (1.0 - a) * (1.0 - b));
            let mut seen = vec![p.alpha];
            if let Some(m) = &moonglow {
                seen.extend(moonglow_dark(&m.1, &m.0, &camera, at));
                seen.extend(moonglow_dark(&m.2, &m.0, &camera, at));
            }
            for (i, v) in seen.into_iter().enumerate() {
                over[2 * i].push(v - darker);
                over[2 * i + 1].push(v - laid);
            }
        }
        let n = over[0].len();
        let [c0, c1, f0, f1, h0, h1] = &mut over;
        eprintln!(
            "{case}: {n} pixels beyond both lamps: less the darker fall, less the two laid: \
             client {:+.4} {:+.4}, Fast {:+.4} {:+.4}, High {:+.4} {:+.4}",
            median(c0),
            median(c1),
            median(f0),
            median(f1),
            median(h0),
            median(h1)
        );
    }
    // (What Moonglow darkens where the client lays no plane: a shadow from
    // a light the client does not cast from.)
    if let Some(m) = &moonglow {
        let (client, off) = (&shots[&'x'].img, &shots[&'o'].img);
        let sum =
            |img: &Rgba, i: usize| -> i32 { (0..3).map(|c| i32::from(img.data[i + c])).sum() };
        for (what, img) in [("Fast", &m.1), ("High", &m.2)] {
            let (mut dark, mut outside) = (0, 0);
            for i in (0..img.data.len()).step_by(4) {
                if sum(&m.0, i) - sum(img, i) > 12 {
                    dark += 1;
                    if (sum(client, i) - sum(off, i)).abs() <= 6 {
                        outside += 1;
                    }
                }
            }
            eprintln!(
                "{case}: Moonglow's {what} darkens {dark} pixels, {outside} where the client's plane is not"
            );
        }
    }
    eprintln!("{}", dir.display());
}

// ---------------------------------------------------------------------------
// A body part's skin weighted to a node of its own.

/// Where [`batch10_own_part_skin`]'s bone stands in its part (from the
/// part's origin, the chest's hanging point) and how it is turned (90
/// degrees about z).
const BONE_AT: [f32; 3] = [0.25, 0.0, 0.3];

/// A bar of the tripod: a box from `lo` to `hi` (the bone's space) as a
/// node `node` of `parent`, a skin weighted wholly to `bone` or a plain
/// mesh, its vertices moved by `place` (the bone's place in the part, for
/// a skin hung from the root).
fn bar(
    parent: &str,
    node: &str,
    bitmap: &str,
    (lo, hi): ([f32; 3], [f32; 3]),
    skin: Option<&str>,
    place: &dyn Fn([f32; 3]) -> [f32; 3],
) -> String {
    let v: Vec<[f32; 3]> = (0..8)
        .map(|i| {
            place([
                if i & 1 == 0 { lo[0] } else { hi[0] },
                if i & 2 == 0 { lo[1] } else { hi[1] },
                if i & 4 == 0 { lo[2] } else { hi[2] },
            ])
        })
        .collect();
    let quads =
        [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    let mut faces = Vec::new();
    for q in quads {
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            faces.push(format!("    {} {} {} 1 0 0 0 0", t[0], t[1], t[2]));
            faces.push(format!("    {} {} {} 1 0 0 0 0", t[0], t[2], t[1]));
        }
    }
    let verts: Vec<String> = v.iter().map(|p| format!("    {} {} {}", p[0], p[1], p[2])).collect();
    let (kind, weights) = match skin {
        Some(bone) => ("skin", format!("  weights 8\n{}", format!("    {bone} 1\n").repeat(8))),
        None => ("trimesh", String::new()),
    };
    format!(
        "node {kind} {node}\n  parent {parent}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {bitmap}\n  \
         render 1\n  shadow 0\n  verts 8\n{}\n  tverts 1\n    0.5 0.5 0\n{weights}  faces {}\n{}\nendnode\n",
        verts.join("\n"),
        faces.len(),
        faces.join("\n")
    )
}

/// How a variant of [`batch10_own_part_skin`] is made: a plain tripod
/// under the bone (the control), or a skin of the root weighted to the
/// bone or to the part's root dummy; text or compiled by Moonglow.
#[derive(Clone, Copy, Debug)]
enum SkinVariant {
    Plain,
    SkinToBone { compiled: bool },
    SkinToRoot { compiled: bool },
}

/// A chest part `pmh0_chest<n>` of a tripod of bars (red along x, green
/// along y, blue along z, 0.5 m from the bone's origin, a white cube at
/// it) as `variant` makes it: the bone a dummy at [`BONE_AT`] turned 90
/// degrees about z, the skins' vertices where the plain tripod's are
/// (the bone's place applied), so that a skin posed by its bind pose
/// stands where the control does.
fn tripod_part(n: u16, variant: SkinVariant) -> Vec<u8> {
    let name = format!("pmh0_chest{n}");
    let bone = format!("{name}_b");
    let [bx, by, bz] = BONE_AT;
    // (Turned 90 degrees about z: x to y, y to −x.)
    let at_bone = move |p: [f32; 3]| [bx - p[1], by + p[0], bz + p[2]];
    let as_is = |p: [f32; 3]| p;
    let bars = [
        ("x", "mg_red", ([0.0, -0.03, -0.03], [0.5, 0.03, 0.03])),
        ("y", "mg_green", ([-0.03, 0.0, -0.03], [0.03, 0.5, 0.03])),
        ("z", "mg_blue", ([-0.03, -0.03, 0.0], [0.03, 0.03, 0.5])),
        ("o", "mg_white", ([-0.06, -0.06, -0.06], [0.06, 0.06, 0.06])),
    ];
    let mut s = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
         node dummy {bone}\n  parent {name}\n  position {bx} {by} {bz}\n  \
         orientation 0 0 1 1.5707964\nendnode\n"
    );
    let compiled = match variant {
        SkinVariant::Plain => {
            for (axis, bitmap, b) in bars {
                s += &bar(&bone, &format!("{name}_{axis}"), bitmap, b, None, &as_is);
            }
            false
        }
        SkinVariant::SkinToBone { compiled } | SkinVariant::SkinToRoot { compiled } => {
            let to = if matches!(variant, SkinVariant::SkinToBone { .. }) { &bone } else { &name };
            for (axis, bitmap, b) in bars {
                s += &bar(&name, &format!("{name}_{axis}"), bitmap, b, Some(to), &at_bone);
            }
            compiled
        }
    };
    s += &format!("endmodelgeom {name}\ndonemodel {name}\n");
    if compiled {
        mg_mdl::compile::compile(s.as_bytes(), &Default::default()).unwrap().binary
    } else {
        s.into_bytes()
    }
}

/// [`batch10_own_part_skin`]'s creatures, west to east: their chest's
/// number and how its tripod is made.
const SKIN_PARTS: [(u16, SkinVariant); 5] = [
    (231, SkinVariant::Plain),
    (232, SkinVariant::SkinToBone { compiled: false }),
    (233, SkinVariant::SkinToBone { compiled: true }),
    (234, SkinVariant::SkinToRoot { compiled: false }),
    (235, SkinVariant::SkinToRoot { compiled: true }),
];

/// A body part's skin weighted to a node of its own part (the deferred
/// list's "Builders' reports after 1.21.0": the client draws it out of
/// place, compiled "at the creature's feet", text "out of shape, above its
/// place", and Moonglow drew none): five human men of
/// [`SKIN_PARTS`]' chests (`pmh0_chest231` to `235`, their other parts the
/// game's), 1.6 m apart at y 23, each turned 30 degrees from facing the
/// camera, in a bright tic01 room, from the reference camera beside
/// Moonglow's (`MG_B10_SIDE=1`: from the west instead, `SetCameraFacing(0,
/// 7, 80)`).
///
/// Predicted before the run: the control's tripod at the chest, its red
/// bar pointing along the creature's left; a skin weighted to the bone,
/// compiled, drawn as if its part hung at the creature's root (the tripod
/// about 0.3 m over the feet, its shape kept), and as text drawn with the
/// bone's transform taken twice (its place and turn applied again: the
/// tripod turned 180 degrees and further out, higher); a skin weighted to
/// the part's root drawn where the control is (text) and at the feet
/// (compiled).
///
/// Seen (2026-11-28): the text skins drawn nowhere, either camera (the
/// findings' earlier "out of shape, above its place" not seen); the
/// compiled skin weighted to the part's root at the feet, its shape and
/// turn kept, as predicted; the one weighted to the bone at about the
/// waist, its bone's turn undone (red along the part's x, where the
/// control's points along its y), not as predicted: each bone's number
/// is taken for the skeleton's node of that number (`pmh0`'s 0 the root,
/// 1 `rootdummy`) through the part's own bind pose, as a skin compiled
/// against the skeleton is drawn. Moonglow, which drew neither, draws
/// both so since (`bound_to_skeleton` in mg-preview), the text ones not.
///
/// Predicted before the wide run (`MG_B10_SKIN_CAMERA=90,14,70`, from
/// the south, farther and lower, the room's height in view): the text
/// skins drawn nowhere in it either.
///
/// Seen (2026-11-28): as predicted. The whole room in view, the walls and
/// the vault too, the two compiled skins where they were, the text ones
/// nowhere.
#[test]
#[ignore]
fn batch10_own_part_skin() {
    let _ = oracle_tool!("nwn_script_comp");
    let side = std::env::var_os("MG_B10_SIDE").is_some();
    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("mg_red.tga".into(), super::part_textures::flat_tga(8, 8, [255, 0, 0])),
        ("mg_green.tga".into(), super::part_textures::flat_tga(8, 8, [0, 255, 0])),
        ("mg_blue.tga".into(), super::part_textures::flat_tga(8, 8, [0, 0, 255])),
        ("mg_white.tga".into(), super::part_textures::flat_tga(8, 8, [255, 255, 255])),
    ];
    for (n, variant) in SKIN_PARTS {
        files.push((format!("pmh0_chest{n}.mdl"), tripod_part(n, variant)));
    }
    let light = Lighting { ambient: 0x909090, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    // (`MG_B10_SKIN_CAMERA`: `facing,distance,pitch` of a camera of its
    // own, a wide one to look for a skin drawn far from its place.)
    let wide: Option<(f32, f32, f32)> = std::env::var("MG_B10_SKIN_CAMERA").ok().and_then(|v| {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (n.len() == 3).then(|| (n[0], n[1], n[2]))
    });
    let name = match (wide, side) {
        (Some(_), _) => "batch10_own_skin_wide",
        (None, true) => "batch10_own_skin_side",
        (None, false) => "batch10_own_skin",
    };
    let mut r = Reading::new(name, "tic01", light, &as_refs(&files));
    let bp = Gff::read(&r.game.resman.get_named("nw_commale", ResType::UTC).unwrap()).unwrap();
    for (i, (n, _)) in SKIN_PARTS.iter().enumerate() {
        use mg_module::instances::{Placement, Placing, instance};
        let mut c = bp.root.clone();
        let look = mg_preview::CreatureLook {
            phenotype: 0,
            gender: 0,
            ..mg_preview::CreatureLook::new(6)
        };
        for f in look.to_utc().fields {
            c.set(&f.label.to_string_lossy(), f.value);
        }
        c.set("Race", Value::Byte(6));
        c.set("BodyPart_Torso", Value::Byte(*n as u8));
        c.set(&mg_rules::items::wide_label("BodyPart_Torso"), Value::Word(*n));
        c.set("Equip_ItemList", Value::List(Vec::new()));
        c.set("ItemList", Value::List(Vec::new()));
        let scripts: Vec<String> = c
            .fields
            .iter()
            .map(|f| f.label.to_string_lossy())
            .filter(|l| l.starts_with("Script"))
            .collect();
        for label in scripts {
            c.set(&label, Value::resref(ResRef::EMPTY));
        }
        let none = |_: ResRef| None;
        let placing = Placing { game: &r.game, item: &none };
        let x = 16.8 + 1.6 * i as f32;
        let at = Placement { position: [x, 23.0, 0.0], rotation: 240f32.to_radians() };
        let placed = instance(&placing, ResType::UTC, &c, at, &[]).unwrap();
        let mut list = r.git.root.list("Creature List").map(<[_]>::to_vec).unwrap_or_default();
        list.push(placed);
        r.git.root.set("Creature List", Value::List(list));
    }
    let dir = r.dir.clone();
    if let Some(camera) = wide {
        let (dir, _) = r.shoot(&enter(&super::readings::logged(INVISIBLE), camera), SETTINGS);
        print_log(&dir);
    } else if side {
        let (dir, _) =
            r.shoot(&enter(&super::readings::logged(INVISIBLE), (0.0, 7.0, 80.0)), SETTINGS);
        print_log(&dir);
    } else {
        let _ = r.shoot_beside(INVISIBLE, SETTINGS, &|_| {});
    }
    eprintln!("{}", dir.display());
}

// ---------------------------------------------------------------------------
// A held item's skin weighted to its own nodes.

/// [`batch10_held_skin`]'s creatures, west to east: the item's base item
/// (8 the longbow, 111 the whip) and its three parts (the bottom, middle
/// and top models' numbers).
const HELD_SKINS: [(&str, i32, [u8; 3]); 4] = [
    ("mg_bow_text", 8, [11, 11, 11]),
    ("mg_bow_comp", 8, [12, 12, 12]),
    ("mg_whip_text", 111, [11, 11, 11]),
    ("mg_whip_comp", 111, [11, 211, 11]),
];

/// [`batch10_held_skin`]'s creatures with `MG_B10_HELD_SET=ranged`: which
/// hand the client holds a ranged weapon in, held in the right hand's
/// slot (a longbow, a heavy crossbow, a sling).
const HELD_RANGED: [(&str, i32, [u8; 3]); 3] =
    [("mg_bow_text", 8, [11, 11, 11]), ("mg_xbow", 6, [11, 11, 11]), ("mg_sling", 61, [11, 0, 0])];

/// A held item's skin weighted to the item's own nodes (Moonglow
/// Viewer's report: through `mg_preview::compose` a bow's string,
/// `wbwln_m_*`'s `BowString` weighted to `BowDummyT`, `DrawDummy` and
/// `BowDummyB`, and a whip's lash, `wwhip_m_011`'s `g_WWhip_m_011`
/// weighted to its `whipbone*` nodes, were not drawn): four human men
/// holding [`HELD_SKINS`]' items in the right hand, 1 m apart, facing the
/// camera, in a bright tic01 room, from 4 m (`MG_B10_HELD_CAMERA`:
/// `facing,distance,pitch` of another camera). The game's longbow 11 is
/// text and 12 compiled (BioWare's); the whip 11 is text, and 211 its
/// middle compiled by Moonglow (`mg_mdl::compile`), the others the game's.
/// The game's whip has its own animations of the creature's names
/// (`1hreadyr`, `1hslashl`... and `default`); the text longbow its
/// `bowshot`.
///
/// Predicted before the run: every bow's string and every whip's lash
/// drawn, text and compiled alike, where the item's own nodes put them at
/// rest: the string straight from tip to tip along the bow, the lash
/// hanging as `wwhip_m_011`'s geometry has it (the creatures idle, no
/// animation of the item's of their idle's name: the whip as its rest
/// pose, unless the client takes its `default`).
///
/// Seen (2026-11-28): as predicted, every string and lash drawn, text and
/// compiled alike, the lash coiled as its rest pose and `default` (the
/// same) have it; Moonglow drew none of them (`without_skins`), and draws
/// them since, posed by the item's own nodes. Not predicted: the client
/// holds both longbows in the creature's left hand (`lhand`), though
/// equipped in the right hand's slot, where Moonglow held them in the
/// right.
///
/// Predicted before the `ranged` run (`MG_B10_HELD_SET=ranged`: a
/// longbow, a heavy crossbow and a sling, each in the right hand's slot):
/// the longbow in the left hand again, the crossbow and the sling in the
/// right.
///
/// Seen (2026-11-28): the bow in the left hand and the sling in the
/// right, as predicted; not predicted, the crossbow raised in the right
/// hand, its arm bent up by the skeleton's `xbowr` (over `pause1`, as
/// `torchl` raises a torch-bearer's left), and the sling's cords gathered
/// in the hand by its own `default`, where Moonglow's hung to the knee at
/// rest. Moonglow alike since, both runs again: the bows in the left
/// hand, the crossbow raised, the sling's cords and the whips' lashes as
/// their `default` has them.
#[test]
#[ignore]
fn batch10_held_skin() {
    use mg_module::instances::{Placement, Placing, instance};
    let _ = oracle_tool!("nwn_script_comp");
    let base = base_game();
    let text = base.resman.get_named("wwhip_m_011", ResType::MDL).expect("the game's whip");
    let text = String::from_utf8_lossy(&text).replace("WWhip_m_011", "WWhip_m_211");
    let compiled = mg_mdl::compile::compile(text.as_bytes(), &Default::default()).unwrap().binary;
    let files = vec![("wwhip_m_211.mdl".to_string(), compiled)];
    let light = Lighting { ambient: 0x909090, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let camera: (f32, f32, f32) = std::env::var("MG_B10_HELD_CAMERA")
        .ok()
        .and_then(|v| {
            let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (n.len() == 3).then(|| (n[0], n[1], n[2]))
        })
        .unwrap_or((90.0, 4.0, 50.0));
    let ranged = std::env::var("MG_B10_HELD_SET").is_ok_and(|s| s == "ranged");
    let held: &[(&str, i32, [u8; 3])] = if ranged { &HELD_RANGED } else { &HELD_SKINS };
    let name = match (ranged, std::env::var_os("MG_B10_HELD_CAMERA").is_some()) {
        (true, _) => "batch10_held_ranged",
        (false, true) => "batch10_held_skin_cam",
        (false, false) => "batch10_held_skin",
    };
    let mut r = Reading::new(name, "tic01", light, &as_refs(&files));
    let blueprint =
        Gff::read(&r.game.resman.get_named("nw_wbwln001", ResType::UTI).unwrap()).unwrap();
    let mut items = HashMap::new();
    for &(name, base_item, parts) in held {
        let mut g = blueprint.clone();
        g.root.set("BaseItem", Value::Int(base_item));
        for (k, part) in parts.iter().enumerate() {
            g.root.set(&format!("ModelPart{}", k + 1), Value::Byte(*part));
        }
        g.root.set("PropertiesList", Value::List(Vec::new()));
        g.root.set("TemplateResRef", Value::resref(ResRef::from_str(name).unwrap()));
        let key = ResKey::new(ResRef::from_str(name).unwrap(), ResType::UTI);
        r.m.set_gff(key, &g).unwrap();
        items.insert(name.to_string(), g);
    }
    let bp = Gff::read(&r.game.resman.get_named("nw_commale", ResType::UTC).unwrap()).unwrap();
    let item = |r: ResRef| items.get(r.as_str()?).map(|g| g.root.clone());
    let placing = Placing { game: &r.game, item: &item };
    let mut list = Vec::new();
    for (n, (name, ..)) in held.iter().enumerate() {
        let mut c = bp.root.clone();
        for f in mg_preview::CreatureLook::new(6).to_utc().fields {
            c.set(&f.label.to_string_lossy(), f.value);
        }
        c.set("Race", Value::Byte(6));
        let mut e = mg_gff::Struct::new(0x10);
        e.set("EquippedRes", Value::resref(ResRef::from_str(name).unwrap()));
        c.set("Equip_ItemList", Value::List(vec![e]));
        // (The weapon proficiencies, or the game takes the item off.)
        let feats = [32u16, 44, 45, 46]
            .map(|f| {
                let mut e = mg_gff::Struct::new(1);
                e.set("Feat", Value::Word(f));
                e
            })
            .to_vec();
        c.set("FeatList", Value::List(feats));
        c.set("ItemList", Value::List(Vec::new()));
        let scripts: Vec<String> = c
            .fields
            .iter()
            .map(|f| f.label.to_string_lossy())
            .filter(|l| l.starts_with("Script"))
            .collect();
        for label in scripts {
            c.set(&label, Value::resref(ResRef::EMPTY));
        }
        let x = 20.0 + (n as f32 - (held.len() as f32 - 1.0) / 2.0);
        let at = Placement { position: [x, 22.2, 0.0], rotation: std::f32::consts::PI };
        list.push(instance(&placing, ResType::UTC, &c, at, &[]).unwrap());
        eprintln!("creature {n}: holds {name} (x {x:.2})");
    }
    r.git.root.set("Creature List", Value::List(list));
    let kept = mg_testkit::test_output().join(name);
    std::fs::create_dir_all(&kept).unwrap();
    let (are, git) = (r.are.clone(), r.git.clone());
    let (dir, client) = r.shoot(&enter(&super::readings::logged(INVISIBLE), camera), SETTINGS);
    print_log(&dir);
    save_png(&client, &kept.join("client.png"));
    super::part_textures::moonglow(
        &dir,
        &are,
        &git,
        &[],
        "held",
        "moonglow",
        &kept,
        &client,
        "3.68,49,1.0,48",
    );
    eprintln!("{}", kept.display());
}
