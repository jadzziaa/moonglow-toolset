//! Item 6's start 1 (12 December 2026): papers B, C and D of "Item 6: four
//! open renderer questions that only the game client can settle", as the
//! owner approved them. One module, one start of the client, three views
//! a script gives in turn, one paper each:
//!
//! - **B**, the lava's DDS alone with its rippling TXI: standing 1 m cards
//!   in a row ([`b_cards`]), each the game's lava or floor DDS beside the
//!   lava's TXI less a group of lines, read as "absent", "gray", "veil"
//!   or "picture" against Moonglow's ground drawn without them, a
//!   two-tone backdrop ([`read_b`], [`veil_fit`]).
//! - **C**, a skin's vertex that no bone weighs: a 2 m square of two
//!   triangles, MX's rule scaled up, beside a control square with every
//!   vertex weighted ([`skin_square`]); read by the share of the square's
//!   predicted pixels drawn in its color ([`read_c`]).
//! - **D**, an MTR's parameters without a render hint: flat cards of one
//!   texture under one point light ([`D_CARDS`]), each read against
//!   Moonglow's two predictions, the parameters kept and dropped
//!   ([`read_d`]), on the pixels where those differ ([`decidable`]).
//!
//! Each view is the player moved to its spot (a jump) and a script's
//! camera (`SetCameraFacing`, drawn as given since item 5: 45 degrees, the
//! focus 1.25 m over the feet). Squares of one color on the ground
//! ([`Marker`], as item 5's) are each view's camera check: a picture whose
//! markers are not where the registered camera puts them, within
//! [`LIMIT`], is void ([`markers_check`]); two tries in a row whose markers
//! agree within [`STEADY`] are the view's two pictures.
//!
//! Every card's pixels are predicted by rasterizing the scene's own quads
//! at the registered cameras ([`Layout`]), as `camera_refs.rs` does.
//! Moonglow's pictures (its ground for B, its two predictions for D) are
//! drawn with the game's shaders before the client runs, and their hashes
//! written to the register.
//!
//! - `item6_self_test`, `item6_register`: no client, no GPU.
//! - `item6_module`: builds the module and checks it, no client.
//! - `item6_moonglow`: Moonglow's pictures (a GPU), checked against the
//!   layout: `target/test-output/client_reading_item6_moonglow/`.
//! - `item6_batch` (ignored): the client's start, only with
//!   `MG_ITEM6_GO` ([`GO`]) and `MOONGLOW_TEST_OUTPUT`.
//! - `item6_judge` (ignored): a kept start judged again
//!   (`MG_ITEM6_KEPT`, the start's folder).

use super::batch8d::as_refs;
use super::camera_refs::{
    CAMERA_SETTINGS, ENOUGH, GUI, LAID, LIMIT, MARGIN, Marker, NOT_A_MARKER, Rect, SHIFTS, SIZE,
    STEADY, TRY_EVERY, Tri, alive, clients, cover, far, inside, is, model_name, on_screen, overlap,
    patch, rgb_of, round_to, settings_alike, shifted, square_model, square_tris,
};
use super::custom_creature::{IDLES, creature, dummy, held, model};
use super::part_textures::flat_tga;
use super::readings::{INVISIBLE, Reading, moonglow_at, placeables_with};
use super::*;
use mg_module::instances::{Placement, Placing, instance};
use std::fmt::Write as _;
use std::process::{Command, Stdio};
use std::time::Instant;

/// The word that allows the client's start.
const GO: &str = "item-6-start-3";
/// Whether D is judged. Start 3 (the owner's "Item 6 start 2: Q1 A")
/// judges B and C alone: D's cards stay in the scene and its view is still
/// drawn, so B's and C's are as registered at 5fa146c82, but neither D's
/// readings nor its gate (P5 "kept") nor its camera count. D's question has
/// a paper of its own.
const D_JUDGED: bool = false;
/// The area: item 5's city tileset, lit as item 5 lit it (white ambient
/// light, no sun, no tile lights).
pub(super) const TILESET: &str = "tcn01";
pub(super) fn lighting() -> Lighting {
    Lighting { ambient: 0xFFFFFF, diffuse: 0, main_light: 0, only_tile: None }
}
/// The client's camera: field of view and focus height (item 5).
const FOV: f32 = 45.0;
const FOCUS: f32 = 1.25;
/// How long each view is held (s), and when the first is given after the
/// player enters.
pub(super) const HOLD: f32 = 25.0;
pub(super) const FIRST: f32 = 5.0;
/// Tries of a view: from its `MG_VIEW` line, every [`TRY_EVERY`], for at
/// most so long.
pub(super) const TRY_FOR: Duration = Duration::from_secs(19);
/// The least markers found ([`ENOUGH`] px) for a view's camera to be
/// judged; every one found must be within [`LIMIT`].
pub(super) const MARKERS_LEAST: usize = 6;
/// The markers laid out in a view: at least, at most.
pub(super) const MARKERS_LAID: usize = 8;
const MARKERS_MOST: usize = 12;
/// The markers' height over the ground (m), as item 5's.
pub(super) const GROUND_Z: f32 = 0.05;
/// Markers lie on the plaza's light cobbles, inside its curb (x and y
/// from, to: m); off them the ground is not at their height.
pub(super) const MARKERS_IN: [f32; 4] = [9.0, 7.0, 31.0, 31.0];
/// A marker is laid out only with this many pixels or more.
const MARKER_PX: usize = 150;
/// A card's predicted pixels lose their edge: a pixel counts where it and
/// its four neighbors are the card's (edges are blended).
pub(super) const ERODE: usize = 1;

// Paper B's limits.
/// Two pixels are within so many levels where each channel is.
const B_LEVELS: u8 = 6;
/// The share of a card's pixels within [`B_LEVELS`] for "absent" (of the
/// ground) or for the veil fit to hold ([`veil_fit`]).
const B_SHARE: f32 = 0.9;
/// The fit's ratio `a`: "veil" strictly between these, "gray" (opaque) at
/// the upper or more.
const B_VEIL: (f32, f32) = (0.05, 0.95);
/// K3's `a` (gray at alpha 128 over the backdrop), both ends included.
const B_K3_A: (f32, f32) = (0.4, 0.6);

// Paper C's bands: the share of the square's predicted pixels drawn in
// its color.
const C_NONE: (f32, f32) = (0.0, 0.10);
const C_HALF: (f32, f32) = (0.35, 0.65);
const C_WHOLE: f32 = 0.90;

// Paper D's limits.
/// A pixel is decidable where the two predictions differ by this many
/// levels or more (the largest channel's difference).
const D_LEVELS: u8 = 12;
/// A card is read only with this many decidable pixels.
const D_LEAST: usize = 400;
/// The nearer prediction wins by this ratio of mean absolute differences.
const D_RATIO: f32 = 2.0;

// ---------------------------------------------------------------------------
// The views.

/// A paper's view: where the player stands, and the script's camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    pub(super) paper: char,
    pub(super) feet: Vec3,
    pub(super) facing: f32,
    pub(super) distance: f32,
    pub(super) pitch: f32,
}

impl View {
    pub(super) fn camera(&self) -> Camera {
        Camera::game(self.feet, self.facing, self.distance, self.pitch, FOCUS, FOV)
    }

    pub(super) fn vp(&self) -> Mat4 {
        let c = self.camera();
        c.projection(SIZE.0 as f32 / SIZE.1 as f32) * c.view()
    }
}

/// All three look north over the plaza's plain middle ([`PLAIN`]): B from
/// its middle, C and D from the south west and south east, outside B's
/// view (and B's cards behind theirs).
pub(super) const VIEWS: [View; 3] = [
    View {
        paper: 'B',
        feet: Vec3::new(20.0, 20.0, 0.0),
        facing: 90.0,
        distance: 14.0,
        pitch: 75.0,
    },
    View { paper: 'C', feet: Vec3::new(12.0, 12.0, 0.0), facing: 90.0, distance: 6.0, pitch: 60.0 },
    View { paper: 'D', feet: Vec3::new(28.0, 12.0, 0.0), facing: 90.0, distance: 5.0, pitch: 55.0 },
];

/// The area's tiles (x, y) given the plain cobbles of tile (1, 1) (its
/// tile and orientation): the plaza's middle, whose (2, 1) and (2, 2) are
/// lawns with a tree, made plain.
pub(super) const PLAIN_FROM: (usize, usize) = (1, 1);
pub(super) const PLAIN: [(usize, usize); 3] = [(2, 1), (1, 2), (2, 2)];

pub(super) fn view(paper: char) -> &'static View {
    VIEWS.iter().find(|v| v.paper == paper).unwrap()
}

// ---------------------------------------------------------------------------
// The cards.

/// A quad of the scene in the world: its corners a, b, c, d (two
/// triangles, a b c and a c d) and its paper.
#[derive(Clone, Debug)]
pub(super) struct Card {
    pub(super) name: String,
    pub(super) paper: char,
    pub(super) quad: [Vec3; 4],
    /// Read (a card of its paper), or scenery (B's backdrop).
    pub(super) read: bool,
}

impl Card {
    pub(super) fn tris(&self, id: u16) -> [Tri; 2] {
        let [a, b, c, d] = self.quad;
        [Tri { v: [a, b, c], id, color: ' ' }, Tri { v: [a, c, d], id, color: ' ' }]
    }
}

/// B's cards, west to east, and their image and TXI: the first
/// [`B_ROW`] in the row, K3 above it (the upper tier).
const B_CARDS: [(&str, &str); 15] = [
    ("L0", "the lava DDS, the lava's whole TXI"),
    ("L1", "the lava DDS, the TXI less channelscale"),
    ("L2", "the lava DDS, the TXI less channeltranslate"),
    ("L3", "the lava DDS, the TXI less distort"),
    ("L4", "the lava DDS, the TXI less arturowidth and arturoheight"),
    ("L5", "the lava DDS, the TXI less distortionamplitude and speed"),
    ("L6", "the lava DDS, the TXI less defaultwidth and defaultheight"),
    ("L7", "the lava DDS, the TXI less waterwidth, waterheight, downsamplemin and downsamplemax"),
    ("L8", "the lava DDS, the TXI less alphamean"),
    ("L9", "the lava DDS, proceduretype arturo alone"),
    ("F0", "the floor DDS (tic01_floor01), the lava's whole TXI"),
    ("F1", "the floor DDS, proceduretype arturo alone"),
    ("K1", "the stock tde01_lava01 (control: picture)"),
    ("K2", "the lava TGA alone, the lava's whole TXI (control: picture)"),
    (
        "K3",
        "our TGA, flat gray (128, 128, 128) at alpha 128, no TXI (control: veil, a 0.4 to 0.6), \
         in the upper tier",
    ),
];
const B_ROW: usize = 14;
/// The lines each of L1 to L8 takes out of the lava's TXI (by their first
/// word; channelscale and channeltranslate with their 4 value lines), and
/// how many lines that is.
const B_GROUPS: [(&[&str], usize); 8] = [
    (&["channelscale"], 5),
    (&["channeltranslate"], 5),
    (&["distort"], 1),
    (&["arturowidth", "arturoheight"], 2),
    (&["distortionamplitude", "speed"], 2),
    (&["defaultwidth", "defaultheight"], 2),
    (&["waterwidth", "waterheight", "downsamplemin", "downsamplemax"], 4),
    (&["alphamean"], 1),
];
/// The row: cards 1 m square on 1.1 m, their feet 0.05 m up, so far north
/// of B's feet; the upper tier's feet [`B_UPPER`] higher. The backdrop
/// (2.5 m high) so far behind them, near enough that every pixel of a
/// card sees it (not the cobbles), in bands ([`B_BANDS`], over the
/// ground) of two saturated tones in turn, blue at the foot: each tier's
/// cards see both, so the veil fit has contrast behind every card (over
/// one flat color, any ratio fits: start 1's L0 fitted from a 0.24 to
/// 0.95).
const B_AHEAD: f32 = 2.6;
const B_PITCH: f32 = 1.1;
const B_UPPER: f32 = 1.15;
const B_BACK: f32 = 0.1;
const B_BANDS: [f32; 5] = [0.0, 0.55, 1.125, 1.7, 2.5];
const B_TONES: [[u8; 3]; 2] = [[0, 0, 255], [255, 255, 0]];

/// The model the B cards' placeable holds, and the backdrop's.
const B_MODEL: &str = "mgi6_bcards";
const B_BACK_MODEL: &str = "mgi6_bback";

fn b_row_west() -> f32 {
    view('B').feet.x - (B_PITCH * (B_ROW - 1) as f32 + 1.0) / 2.0
}

fn b_cards() -> Vec<Card> {
    let v = view('B');
    let (y, west) = (v.feet.y + B_AHEAD, b_row_west());
    let mut out: Vec<Card> = B_CARDS
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let (x, foot) = match i < B_ROW {
                true => (west + B_PITCH * i as f32, GROUND_Z),
                false => (v.feet.x - 0.5 + B_PITCH * (i - B_ROW) as f32, GROUND_Z + B_UPPER),
            };
            let p = |dx: f32, z: f32| Vec3::new(x + dx, y, foot + z);
            Card {
                name: (*name).into(),
                paper: 'B',
                quad: [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)],
                read: true,
            }
        })
        .collect();
    let (w0, w1) = (west - 0.5, west + B_PITCH * (B_ROW - 1) as f32 + 1.5);
    let p = |x: f32, z: f32| Vec3::new(x, y + B_BACK, z);
    for (k, z) in B_BANDS.windows(2).enumerate() {
        out.push(Card {
            name: format!("backdrop{k}"),
            paper: 'B',
            quad: [p(w0, z[0]), p(w1, z[0]), p(w1, z[1]), p(w0, z[1])],
            read: false,
        });
    }
    out
}

/// C's squares: the one with a vertex no bone weighs (west) and the
/// control (east), so far each side of C's feet and so far north; the
/// square 2 m, its foot 0.2 m up (MX's 0.8 m square, from 0.2 m up,
/// scaled).
const C_AHEAD: f32 = 1.0;
const C_SIDE: f32 = 1.5;
const C_SQUARE: f32 = 2.0;
const C_FOOT: f32 = 0.2;
/// The creatures' tags (and models): the square of the vertex no bone
/// weighs, the control.
const C_TEST: &str = "mgi6_cx";
const C_CONTROL: &str = "mgi6_cc";

fn c_at(name: &str) -> Vec3 {
    let v = view('C');
    let dx = if name == C_TEST { -C_SIDE } else { C_SIDE };
    Vec3::new(v.feet.x + dx, v.feet.y + C_AHEAD, 0.0)
}

fn c_cards() -> Vec<Card> {
    [C_TEST, C_CONTROL]
        .iter()
        .map(|name| {
            let at = c_at(name);
            let h = C_SQUARE / 2.0;
            let p = |x: f32, z: f32| at + Vec3::new(x, 0.0, z);
            Card {
                name: (*name).into(),
                paper: 'C',
                // (Vertices 0, 1, 3, 2 of the skin: its faces are 0 1 3,
                // which holds vertex 1, and 0 3 2.)
                quad: [
                    p(-h, C_FOOT),
                    p(h, C_FOOT),
                    p(h, C_FOOT + C_SQUARE),
                    p(-h, C_FOOT + C_SQUARE),
                ],
                read: true,
            }
        })
        .collect()
}

/// D's cards, P0 to P6, flat on the ground (1.2 m, 0.2 m apart; P0 to P2
/// the near row), and their MTRs ([`d_mtr`]).
const D_CARDS: [&str; 7] = ["P0", "P1", "P2", "P3", "P4", "P5", "P6"];
pub(super) const D_SIDE: f32 = 1.2;
pub(super) const D_GAP: f32 = 0.2;
/// The near row's south edge, north of D's feet.
pub(super) const D_AHEAD: f32 = 0.6;
/// The cards' texture: the game's (it has no MTR of its own).
pub(super) const D_TEXTURE: &str = "tic01_floor01";
const D_MODEL: &str = "mgi6_dcards";
/// The point light: where, of what radius (white, multiplier 1).
pub(super) const D_LIGHT_AT: [f32; 3] = [0.0, 3.4, 1.6];
pub(super) const D_LIGHT_RADIUS: f32 = 6.0;
pub(super) const D_LAMP: &str = "mgi6_lamp";
/// P5's and P6's own maps (our TGAs): `texture1` a flat normal map,
/// `texture2` a black specular map (the stock slots' order: diffuse,
/// normal, specular, roughness, height, self-illumination). Black, not
/// white: with no Specularity parameter, `inc_material` reads specularity
/// from the map's red channel (and roughness from it), so a white map
/// would give the dropped card what the parameters give and hide whether
/// they were dropped (Moonglow's two predictions 0 px apart, against all
/// of P5's with black).
const D_NORMAL: (&str, [u8; 3]) = ("mgi6_nrm", [128, 128, 255]);
const D_SPECULAR: (&str, [u8; 3]) = ("mgi6_spec", [0, 0, 0]);

pub(super) fn d_card_at(i: usize) -> (f32, f32) {
    let v = view('D');
    // (P6 alone in a third row, in the middle.)
    let (col, row) = if i == 6 { (1.0, 2.0) } else { ((i % 3) as f32, (i / 3) as f32) };
    let x = v.feet.x - 1.5 * D_SIDE - D_GAP + col * (D_SIDE + D_GAP);
    let y = v.feet.y + D_AHEAD + row * (D_SIDE + D_GAP);
    (x, y)
}

fn d_cards() -> Vec<Card> {
    D_CARDS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let (x, y) = d_card_at(i);
            let p = |dx: f32, dy: f32| Vec3::new(x + dx, y + dy, GROUND_Z);
            Card {
                name: (*name).into(),
                paper: 'D',
                quad: [p(0.0, 0.0), p(D_SIDE, 0.0), p(D_SIDE, D_SIDE), p(0.0, D_SIDE)],
                read: true,
            }
        })
        .collect()
}

/// A D card's MTR (None: P0, no MTR), with its parameters kept or dropped.
/// P5 (the positive control) is P2's with `renderhint NormalAndSpecMapped`
/// and its own maps; P6 the same maps without the hint.
fn d_mtr(card: &str, kept: bool) -> Option<String> {
    let mut base = format!("texture0 {D_TEXTURE}\n");
    if matches!(card, "P5" | "P6") {
        base += &format!("texture1 {}\ntexture2 {}\n", D_NORMAL.0, D_SPECULAR.0);
    }
    let shiny = "parameter float Specularity 1\nparameter float Roughness 0.1\n";
    let params = match card {
        "P0" => return None,
        "P1" => String::new(),
        "P2" | "P5" | "P6" => shiny.into(),
        "P3" => format!("{shiny}parameter float Metallicness 1\n"),
        "P4" => format!("{shiny}parameter float CustomSpecularColor 1 0 1 1\n"),
        _ => unreachable!(),
    };
    let hint = if card == "P5" { "renderhint NormalAndSpecMapped\n" } else { "" };
    Some(if kept { format!("{hint}{base}{params}") } else { format!("{hint}{base}") })
}

/// A D card's bitmap: P0 the texture itself, the rest an MTR's name.
fn d_bitmap(card: &str) -> String {
    if card == "P0" { D_TEXTURE.into() } else { format!("mgi6_{}", card.to_ascii_lowercase()) }
}

fn all_cards() -> Vec<Card> {
    let mut c = b_cards();
    c.extend(c_cards());
    c.extend(d_cards());
    c
}

// ---------------------------------------------------------------------------
// The layout: the markers and every card's predicted pixels.

/// Each pixel's nearest quad (an index into the scene's ids, or
/// [`NOT_A_MARKER`]).
pub(super) fn render(tris: &[Tri], vp: &Mat4) -> Vec<u16> {
    let n = (SIZE.0 * SIZE.1) as usize;
    let (mut ids, mut depth) = (vec![NOT_A_MARKER; n], vec![f32::MAX; n]);
    for t in tris {
        if let Some(s) = on_screen(vp, t) {
            cover(s, |i, z| {
                if z < depth[i] {
                    depth[i] = z;
                    ids[i] = t.id;
                }
            });
        }
    }
    ids
}

/// The pixels some triangles cover alone (nothing else in front).
pub(super) fn alone(tris: &[Tri], vp: &Mat4) -> Vec<usize> {
    let ids = render(tris, vp);
    (0..ids.len()).filter(|&i| ids[i] != NOT_A_MARKER).collect()
}

pub(super) fn bounds(px: &[usize]) -> Rect {
    let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for &i in px {
        let (x, y) = ((i % SIZE.0 as usize) as i32, (i / SIZE.0 as usize) as i32);
        b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
    }
    b
}

pub(super) fn middle(px: &[usize]) -> [f32; 2] {
    let mut s = [0f64; 2];
    for &i in px {
        s[0] += (i % SIZE.0 as usize) as f64 + 0.5;
        s[1] += (i / SIZE.0 as usize) as f64 + 0.5;
    }
    let n = px.len().max(1) as f64;
    [(s[0] / n) as f32, (s[1] / n) as f32]
}

fn grown(r: Rect, by: i32) -> Rect {
    [r[0] - by, r[1] - by, r[2] + by, r[3] + by]
}

/// The pixels of `id` in `ids` whose four neighbors are `id` too, `ERODE`
/// times over.
fn eroded(ids: &[u16], id: u16) -> Vec<usize> {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let mut on: Vec<bool> = ids.iter().map(|&i| i == id).collect();
    for _ in 0..ERODE {
        let was = on.clone();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let inner = x > 0 && x + 1 < w && y > 0 && y + 1 < h;
                if was[i] && !(inner && was[i - 1] && was[i + 1] && was[i - w] && was[i + w]) {
                    on[i] = false;
                }
            }
        }
    }
    (0..on.len()).filter(|&i| on[i]).collect()
}

/// A view's laid-out scene.
#[derive(Clone, Debug)]
pub(super) struct ViewLayout {
    pub(super) markers: Vec<Marker>,
    /// Each marker's search box, and where the camera puts its middle (and
    /// how many pixels).
    pub(super) boxes: Vec<Rect>,
    pub(super) expect: Vec<(usize, [f32; 2])>,
    /// The paper's read cards (indices into [`Layout::cards`]), each with
    /// its predicted pixels (eroded) and their count unpainted.
    pub(super) own: Vec<usize>,
    pub(super) masks: Vec<Vec<usize>>,
    pub(super) whole: Vec<usize>,
    /// C's test square's triangle holding the vertex no bone weighs (its
    /// pixels, not eroded), for the self-test.
    pub(super) c_half: Vec<usize>,
    pub(super) dropped: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct Layout {
    pub(super) cards: Vec<Card>,
    pub(super) views: Vec<ViewLayout>,
}

impl Layout {
    fn of(&self, paper: char) -> &ViewLayout {
        &self.views[VIEWS.iter().position(|v| v.paper == paper).unwrap()]
    }

    /// Every marker of every view.
    pub(super) fn all_markers(&self) -> Vec<Marker> {
        self.views.iter().flat_map(|v| v.markers.iter().copied()).collect()
    }
}

/// The scene's triangles: the cards (ids 0..), then `markers` (ids after).
pub(super) fn scene_tris(cards: &[Card], markers: &[Marker]) -> Vec<Tri> {
    let mut t: Vec<Tri> = cards.iter().enumerate().flat_map(|(i, c)| c.tris(i as u16)).collect();
    for (j, m) in markers.iter().enumerate() {
        t.extend(square_tris(m, (cards.len() + j) as u16));
    }
    t
}

/// The point at height `z` a pixel sees.
fn unproject(vp: &Mat4, sx: f32, sy: f32, z: f32) -> Option<Vec3> {
    let inv = vp.inverse();
    let (nx, ny) = (sx / SIZE.0 as f32 * 2.0 - 1.0, 1.0 - sy / SIZE.1 as f32 * 2.0);
    let a = inv.project_point3(Vec3::new(nx, ny, 0.0));
    let b = inv.project_point3(Vec3::new(nx, ny, 1.0));
    let t = (z - a.z) / (b.z - a.z);
    (t > 0.0 && t.is_finite()).then(|| a + (b - a) * t)
}

/// Whether a marker's square (grown by 0.2 m) meets a card's foot print.
fn on_a_card(m: &Marker, cards: &[Card]) -> bool {
    let h = m.side / 2.0 + 0.2;
    cards.iter().any(|c| {
        let (x0, x1) =
            c.quad.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.x), a.1.max(p.x)));
        let (y0, y1) =
            c.quad.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
        m.at.x + h > x0 && m.at.x - h < x1 && m.at.y + h > y0 && m.at.y - h < y1
    })
}

const MARKER_COLORS: [char; 3] = ['G', 'Y', 'C'];

/// The layout: each view's markers (on the ground where the picture is
/// free of cards and of the client's interface, seen whole, no box over
/// another), then every card's pixels in its paper's view with all the
/// markers in the scene.
fn layout() -> Layout {
    layout_of(all_cards(), &VIEWS)
}

/// The layout of `cards` at `views`' cameras (as [`layout`]).
pub(super) fn layout_of(cards: Vec<Card>, cameras: &[View]) -> Layout {
    let mut markers: Vec<Vec<Marker>> = Vec::new();
    let mut dropped: Vec<Vec<String>> = Vec::new();
    for v in cameras {
        let vp = v.vp();
        let ids = render(&scene_tris(&cards, &[]), &vp);
        // The boxes of the cards this view sees.
        let mut busy: Vec<Rect> = Vec::new();
        for i in 0..cards.len() {
            let px: Vec<usize> = (0..ids.len()).filter(|&k| ids[k] == i as u16).collect();
            if !px.is_empty() {
                busy.push(grown(bounds(&px), MARGIN));
            }
        }
        // Every place free for one, then the ones farthest apart.
        let (mut free, mut why) = (Vec::<(Marker, Rect, [f32; 2])>::new(), Vec::new());
        let eye = v.camera().eye;
        for fy in (0..16).map(|k| 0.04 + 0.05 * k as f32) {
            for fx in (0..10).map(|k| 0.05 + 0.1 * k as f32) {
                let Some(p) = unproject(&vp, fx * SIZE.0 as f32, fy * SIZE.1 as f32, GROUND_Z)
                else {
                    continue;
                };
                let at = Vec3::new(round_to(p.x, 0.05), round_to(p.y, 0.05), GROUND_Z);
                if !(MARKERS_IN[0]..=MARKERS_IN[2]).contains(&at.x)
                    || !(MARKERS_IN[1]..=MARKERS_IN[3]).contains(&at.y)
                {
                    continue;
                }
                // The smallest side (5 cm steps, 0.3 to 1.0 m) of enough pixels.
                let base = round_to((0.03 * eye.distance(at)).clamp(0.3, 1.0), 0.05);
                let mut m = None;
                for k in 0..=14 {
                    let side = round_to(base + 0.05 * k as f32, 0.05);
                    if side > 1.0 + 1e-4 {
                        break;
                    }
                    let c = Marker { at, side, color: ' ' };
                    let px = alone(&square_tris(&c, 0), &vp);
                    if px.len() >= MARKER_PX.max(LAID) {
                        m = Some((c, px));
                        break;
                    }
                }
                let Some((c, px)) = m else {
                    why.push(format!("({:.2}, {:.2}): too few pixels", at.x, at.y));
                    continue;
                };
                let r = bounds(&px);
                let b = grown(r, MARGIN);
                let reason = if !inside(r, 4) {
                    Some("at the picture's edge")
                } else if GUI.iter().any(|g| overlap(*g, b)) {
                    Some("under the interface")
                } else if busy.iter().any(|k| overlap(*k, b)) || on_a_card(&c, &cards) {
                    Some("by a card")
                } else {
                    None
                };
                match reason {
                    Some(reason) => {
                        why.push(format!("({:.2}, {:.2}) side {:.2}: {reason}", at.x, at.y, c.side))
                    }
                    None => free.push((c, b, middle(&px))),
                }
            }
        }
        // The first the farthest from the picture's middle, then each the
        // farthest from those laid, its box over none of theirs.
        let (mut laid, mut boxes, mut at): (Vec<Marker>, Vec<Rect>, Vec<[f32; 2]>) =
            (Vec::new(), Vec::new(), Vec::new());
        let center = [SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0];
        while laid.len() < MARKERS_MOST {
            let score = |m: &[f32; 2]| {
                if at.is_empty() {
                    far(*m, center)
                } else {
                    at.iter().map(|a| far(*a, *m)).fold(f32::MAX, f32::min)
                }
            };
            let best = free
                .iter()
                .filter(|(_, b, _)| !boxes.iter().any(|k| overlap(*k, *b)))
                .max_by(|a, b| score(&a.2).total_cmp(&score(&b.2)));
            let Some((m, b, mid)) = best.copied() else { break };
            laid.push(Marker { color: MARKER_COLORS[laid.len() % MARKER_COLORS.len()], ..m });
            boxes.push(b);
            at.push(mid);
        }
        markers.push(laid);
        dropped.push(why);
    }
    let every: Vec<Marker> = markers.iter().flatten().copied().collect();
    let tris = scene_tris(&cards, &every);
    let mut views = Vec::new();
    let mut first_marker = cards.len();
    for (k, v) in cameras.iter().enumerate() {
        let vp = v.vp();
        let ids = render(&tris, &vp);
        let mut expect = Vec::new();
        let mut boxes = Vec::new();
        let mut why = std::mem::take(&mut dropped[k]);
        let mut kept = Vec::new();
        for (j, m) in markers[k].iter().enumerate() {
            let id = (first_marker + j) as u16;
            let px = alone(&square_tris(m, 0), &vp);
            let seen = ids.iter().filter(|&&i| i == id).count();
            if seen != px.len() {
                why.push(format!(
                    "({:.2}, {:.2}): covered ({seen} of {})",
                    m.at.x,
                    m.at.y,
                    px.len()
                ));
                continue;
            }
            expect.push((px.len(), middle(&px)));
            boxes.push(grown(bounds(&px), MARGIN));
            kept.push(*m);
        }
        first_marker += markers[k].len();
        let own: Vec<usize> =
            (0..cards.len()).filter(|&i| cards[i].paper == v.paper && cards[i].read).collect();
        let masks: Vec<Vec<usize>> = own.iter().map(|&i| eroded(&ids, i as u16)).collect();
        let whole: Vec<usize> =
            own.iter().map(|&i| ids.iter().filter(|&&d| d == i as u16).count()).collect();
        let c_half = if v.paper == 'C' {
            let test = cards.iter().position(|c| c.name == C_TEST).unwrap();
            let [a, b, c, _] = cards[test].quad;
            let half = [Tri { v: [a, b, c], id: 0, color: ' ' }];
            alone(&half, &vp)
        } else {
            Vec::new()
        };
        views.push(ViewLayout {
            markers: kept,
            boxes,
            expect,
            own,
            masks,
            whole,
            c_half,
            dropped: why,
        });
    }
    Layout { cards, views }
}

// ---------------------------------------------------------------------------
// The readings.

pub(super) fn px(img: &Rgba, i: usize) -> [u8; 3] {
    let d = &img.data[i * 4..i * 4 + 3];
    [d[0], d[1], d[2]]
}

/// Within `levels` on every channel.
fn near(a: [u8; 3], b: [u8; 3], levels: u8) -> bool {
    (0..3).all(|k| a[k].abs_diff(b[k]) <= levels)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BRead {
    Absent,
    Gray,
    Veil,
    Picture,
}

impl BRead {
    fn word(self) -> &'static str {
        match self {
            BRead::Absent => "absent",
            BRead::Gray => "gray",
            BRead::Veil => "veil",
            BRead::Picture => "picture",
        }
    }
}

/// A card's pixels `p` fitted as one flat color `c` over the ground `g` at
/// one ratio `a`, `p = a c + (1 - a) g`, by least squares over the pixels
/// and channels (one `a`, `c` channel by channel): the ground's slope `1 -
/// a` is pooled over the channels' deviations from their means. Over a
/// flat ground the slope is 0 (`a` 1). With the share of the pixels
/// within [`B_LEVELS`] of the fit (every channel).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fit {
    a: f32,
    c: [f32; 3],
    share: f32,
}

fn veil_fit(img: &Rgba, ground: &Rgba, mask: &[usize]) -> Fit {
    let n = mask.len().max(1) as f32;
    let mut mean = [[0f32; 3]; 2];
    for &i in mask {
        let (p, g) = (px(img, i), px(ground, i));
        for k in 0..3 {
            mean[0][k] += p[k] as f32 / n;
            mean[1][k] += g[k] as f32 / n;
        }
    }
    let (mut num, mut den) = (0f32, 0f32);
    for &i in mask {
        let (p, g) = (px(img, i), px(ground, i));
        for k in 0..3 {
            let dg = g[k] as f32 - mean[1][k];
            num += (p[k] as f32 - mean[0][k]) * dg;
            den += dg * dg;
        }
    }
    let slope = if den > 1e-3 { num / den } else { 0.0 };
    let a = 1.0 - slope;
    let u: [f32; 3] = std::array::from_fn(|k| mean[0][k] - slope * mean[1][k]);
    let held = mask
        .iter()
        .filter(|&&i| {
            let (p, g) = (px(img, i), px(ground, i));
            (0..3).all(|k| (p[k] as f32 - u[k] - slope * g[k] as f32).abs() <= B_LEVELS as f32)
        })
        .count();
    let c = if a.abs() > 1e-3 { u.map(|v| v / a) } else { [0.0; 3] };
    Fit { a, c, share: held as f32 / n }
}

/// Paper B's reading of a card's pixels in `img` against `ground`:
/// "absent" where [`B_SHARE`] of them are within [`B_LEVELS`] of the
/// ground; else, where the veil fit ([`veil_fit`]) holds for [`B_SHARE`]
/// of them, "gray" (opaque) at `a` [`B_VEIL`]'s upper or more and "veil"
/// strictly within [`B_VEIL`]; else "picture". With the fit and the
/// figures: the share near the ground, the fit's `a`, `c` and share.
fn read_b(img: &Rgba, ground: &Rgba, mask: &[usize]) -> (BRead, Fit, String) {
    let n = mask.len().max(1) as f32;
    let absent = mask.iter().filter(|&&i| near(px(img, i), px(ground, i), B_LEVELS)).count();
    let near_ground = absent as f32 / n;
    let fit = veil_fit(img, ground, mask);
    let read = if near_ground >= B_SHARE {
        BRead::Absent
    } else if fit.share >= B_SHARE && fit.a >= B_VEIL.1 {
        BRead::Gray
    } else if fit.share >= B_SHARE && fit.a > B_VEIL.0 {
        BRead::Veil
    } else {
        BRead::Picture
    };
    let c = fit.c.map(|v| v.round() as i32);
    (
        read,
        fit,
        format!(
            "near the ground {near_ground:.3}, a {:.3}, c {c:?}, near the fit {:.3}",
            fit.a, fit.share
        ),
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CRead {
    /// (a): the triangle with the vertex is not drawn, the other is.
    A,
    /// (b): both drawn.
    B,
    /// (c): neither.
    C,
    CantTell,
}

impl CRead {
    fn word(self) -> &'static str {
        match self {
            CRead::A => "(a) that triangle not drawn",
            CRead::B => "(b) both drawn",
            CRead::C => "(c) neither drawn",
            CRead::CantTell => "can't tell",
        }
    }
}

/// Paper C's reading: the share of the square's predicted pixels (`mask`)
/// drawn red (`is`'s red: 150 or more, the others 90 or less).
fn read_c(img: &Rgba, mask: &[usize]) -> (CRead, f32) {
    let red = mask
        .iter()
        .filter(|&&i| {
            let [r, g, b] = px(img, i);
            is([r, g, b, 255], 'R')
        })
        .count();
    let s = red as f32 / mask.len().max(1) as f32;
    let read = if s >= C_NONE.0 && s <= C_NONE.1 {
        CRead::C
    } else if s >= C_HALF.0 && s <= C_HALF.1 {
        CRead::A
    } else if s >= C_WHOLE {
        CRead::B
    } else {
        CRead::CantTell
    };
    (read, s)
}

/// The pixels of `mask` where the two predictions differ by [`D_LEVELS`]
/// or more (on the largest channel).
fn decidable(kept: &Rgba, dropped: &Rgba, mask: &[usize]) -> Vec<usize> {
    mask.iter().copied().filter(|&i| !near(px(kept, i), px(dropped, i), D_LEVELS - 1)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum DRead {
    Kept,
    Dropped,
    CantTell,
    /// Fewer than [`D_LEAST`] decidable pixels: not read.
    NoDifference,
}

impl DRead {
    fn word(self) -> &'static str {
        match self {
            DRead::Kept => "kept",
            DRead::Dropped => "dropped",
            DRead::CantTell => "can't tell",
            DRead::NoDifference => "Moonglow draws no difference",
        }
    }
}

/// The mean absolute difference (over pixels and channels).
fn mad(a: &Rgba, b: &Rgba, pixels: &[usize]) -> f32 {
    let s: u64 = pixels
        .iter()
        .map(|&i| {
            let (p, q) = (px(a, i), px(b, i));
            (0..3).map(|k| p[k].abs_diff(q[k]) as u64).sum::<u64>()
        })
        .sum();
    s as f32 / (3 * pixels.len().max(1)) as f32
}

/// Paper D's reading of a card: the prediction nearer the client on the
/// decidable pixels, by [`D_RATIO`]; with the two differences.
fn read_d(img: &Rgba, kept: &Rgba, dropped: &Rgba, mask: &[usize]) -> (DRead, usize, f32, f32) {
    let pixels = decidable(kept, dropped, mask);
    if pixels.len() < D_LEAST {
        return (DRead::NoDifference, pixels.len(), 0.0, 0.0);
    }
    let (k, d) = (mad(img, kept, &pixels), mad(img, dropped, &pixels));
    let read = if d >= D_RATIO * k && d > k {
        DRead::Kept
    } else if k >= D_RATIO * d && k > d {
        DRead::Dropped
    } else {
        DRead::CantTell
    };
    (read, pixels.len(), k, d)
}

// ---------------------------------------------------------------------------
// A view's camera check.

/// Each marker's middle where found ([`ENOUGH`] px of its color in its box).
pub(super) fn find_markers(img: &Rgba, v: &ViewLayout) -> Vec<Option<[f32; 2]>> {
    v.markers
        .iter()
        .zip(&v.boxes)
        .map(|(m, b)| {
            let (n, at) = patch(img, *b, m.color);
            (n >= ENOUGH).then_some(at)
        })
        .collect()
}

/// Whether a picture is the view's camera: [`MARKERS_LEAST`] markers
/// found, each within [`LIMIT`] of where the camera puts it. The line that
/// says so, or why not.
pub(super) fn markers_check(img: &Rgba, v: &ViewLayout) -> Result<String, String> {
    let found = find_markers(img, v);
    let d: Vec<f32> =
        found.iter().zip(&v.expect).filter_map(|(f, e)| f.map(|f| far(f, e.1))).collect();
    let worst = d.iter().copied().fold(0.0, f32::max);
    let mean = d.iter().sum::<f32>() / d.len().max(1) as f32;
    let missing: Vec<String> = found
        .iter()
        .zip(&v.markers)
        .zip(&v.boxes)
        .filter(|((f, _), _)| f.is_none())
        .map(|((_, m), b)| {
            format!("{} ({:.2}, {:.2}) {} px", m.color, m.at.x, m.at.y, patch(img, *b, m.color).0)
        })
        .collect();
    let line = format!(
        "markers found {} of {}, worst {worst:.2} px, mean {mean:.2} px{}",
        d.len(),
        v.markers.len(),
        if missing.is_empty() {
            String::new()
        } else {
            format!("; not found: {}", missing.join(", "))
        }
    );
    if d.len() >= MARKERS_LEAST && worst <= LIMIT { Ok(line) } else { Err(line) }
}

/// Two tries of a view alike: the same markers found, each within
/// [`STEADY`], and the camera checked.
pub(super) fn steady(a: &Rgba, b: &Rgba, v: &ViewLayout) -> bool {
    let (fa, fb) = (find_markers(a, v), find_markers(b, v));
    markers_check(b, v).is_ok()
        && fa.iter().zip(&fb).all(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => far(*a, *b) <= STEADY,
            (None, None) => true,
            _ => false,
        })
}

// ---------------------------------------------------------------------------
// The judge.

/// Moonglow's pictures a start is judged with: B's ground, D's two
/// predictions.
struct Predictions {
    b_ground: Rgba,
    d_kept: Rgba,
    d_dropped: Rgba,
}

const PREDICTIONS: [&str; 3] =
    ["moonglow_b_ground.png", "moonglow_d_kept.png", "moonglow_d_dropped.png"];

impl Predictions {
    fn read(dir: &Path) -> Option<Predictions> {
        let p = |n: &str| dir.join(n).is_file().then(|| common::read_png(&dir.join(n)));
        Some(Predictions {
            b_ground: p(PREDICTIONS[0])?,
            d_kept: p(PREDICTIONS[1])?,
            d_dropped: p(PREDICTIONS[2])?,
        })
    }
}

/// The pictures of a start: each view's two (B, C, D).
type Pictures = [[Rgba; 2]; 3];

/// A start's verdict: void (why), or judged; and the lines that show it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Verdict {
    Judged,
    Void(String),
}

/// The readings of a start's pictures: each paper's cards on both
/// pictures (a card is read where both agree, else "unsteady"), then the
/// gates: B's K1 and K2 "picture", K3 "veil" at an `a` within
/// [`B_K3_A`] and L0 "veil", C's control (b), D's P5
/// "kept"; each view's camera first.
fn judge(l: &Layout, pics: &Pictures, pred: &Predictions) -> (Verdict, Vec<String>) {
    let mut lines = Vec::new();
    let mut void: Vec<String> = Vec::new();
    for (k, v) in VIEWS.iter().enumerate().filter(|(_, v)| D_JUDGED || v.paper != 'D') {
        let vl = &l.views[k];
        for (j, img) in pics[k].iter().enumerate() {
            match markers_check(img, vl) {
                Ok(line) => lines.push(format!("{} picture {}: {line}", v.paper, j + 1)),
                Err(line) => {
                    lines.push(format!(
                        "{} picture {}: {line}: NOT the view's camera",
                        v.paper,
                        j + 1
                    ));
                    void.push(format!("{}'s camera", v.paper));
                }
            }
        }
    }
    if !void.is_empty() {
        void.dedup();
        return (Verdict::Void(void.join(", ")), lines);
    }
    // B.
    let vl = l.of('B');
    let b = &pics[0];
    let mut b_reads = Vec::new();
    let mut k3_a = Vec::new();
    for (n, &c) in vl.own.iter().enumerate() {
        let (r1, fit1, f1) = read_b(&b[0], &pred.b_ground, &vl.masks[n]);
        let (r2, fit2, f2) = read_b(&b[1], &pred.b_ground, &vl.masks[n]);
        if l.cards[c].name == "K3" {
            k3_a = vec![fit1.a, fit2.a];
        }
        let word = if r1 == r2 { r1.word() } else { "unsteady" };
        lines.push(format!(
            "B {}: {word} ({} px; 1: {f1}; 2: {f2})",
            l.cards[c].name,
            vl.masks[n].len()
        ));
        b_reads.push((l.cards[c].name.clone(), (r1 == r2).then_some(r1)));
    }
    let b_of = |name: &str| b_reads.iter().find(|(n, _)| n == name).and_then(|(_, r)| *r);
    let gates =
        [("K1", BRead::Picture), ("K2", BRead::Picture), ("K3", BRead::Veil), ("L0", BRead::Veil)];
    for (card, want) in gates {
        if b_of(card) != Some(want) {
            void.push(format!("B's {card} is not {}", want.word()));
        }
    }
    if k3_a.is_empty() || !k3_a.iter().all(|a| (B_K3_A.0..=B_K3_A.1).contains(a)) {
        void.push(format!("B's K3 a {k3_a:?} is not within {B_K3_A:?}"));
    }
    // C.
    let vl = l.of('C');
    let c = &pics[1];
    let mut control = None;
    for (n, &card) in vl.own.iter().enumerate() {
        let (r1, s1) = read_c(&c[0], &vl.masks[n]);
        let (r2, s2) = read_c(&c[1], &vl.masks[n]);
        let name = &l.cards[card].name;
        let word = if r1 == r2 { r1.word() } else { "unsteady" };
        lines.push(format!("C {name}: {word} ({} px; drawn {s1:.3}, {s2:.3})", vl.masks[n].len()));
        if name == C_CONTROL {
            control = (r1 == r2).then_some(r1);
        }
    }
    if control != Some(CRead::B) {
        void.push("C's control is not (b)".into());
    }
    // D.
    if !D_JUDGED {
        lines.push("D: not judged in this start".into());
        return if void.is_empty() {
            (Verdict::Judged, lines)
        } else {
            (Verdict::Void(void.join("; ")), lines)
        };
    }
    let vl = l.of('D');
    let d = &pics[2];
    let mut p5 = None;
    for (n, &card) in vl.own.iter().enumerate() {
        let (r1, count, k1, d1) = read_d(&d[0], &pred.d_kept, &pred.d_dropped, &vl.masks[n]);
        let (r2, _, k2, d2) = read_d(&d[1], &pred.d_kept, &pred.d_dropped, &vl.masks[n]);
        let name = &l.cards[card].name;
        let word = if r1 == r2 { r1.word() } else { "unsteady" };
        lines.push(format!(
            "D {name}: {word} ({count} decidable px; from kept, dropped: {k1:.2}, {d1:.2}; {k2:.2}, {d2:.2})"
        ));
        if name == "P5" {
            p5 = (r1 == r2).then_some(r1);
        }
    }
    if p5 != Some(DRead::Kept) {
        void.push("D's P5 is not kept".into());
    }
    if void.is_empty() { (Verdict::Judged, lines) } else { (Verdict::Void(void.join("; ")), lines) }
}

// ---------------------------------------------------------------------------
// The module.

/// The lines of a text (its line ends kept).
fn lines_of(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// The lava's TXI less the lines of `group` (by first word; a
/// `channelscale` or `channeltranslate` line with the 4 lines after it),
/// and the lines taken out.
fn txi_less(txi: &str, group: &[&str]) -> (String, Vec<String>) {
    let lines = lines_of(txi);
    let mut out = String::new();
    let mut taken = Vec::new();
    let mut skip = 0;
    for line in lines {
        let first = line.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
        if skip > 0 {
            skip -= 1;
            taken.push(line.to_string());
        } else if group.contains(&first.as_str()) {
            taken.push(line.to_string());
            if first == "channelscale" || first == "channeltranslate" {
                skip = 4;
            }
        } else {
            out += line;
        }
    }
    (out, taken)
}

/// The game's files B is made of: the lava's DDS, TGA and TXI, the
/// floor's DDS.
struct Lava {
    dds: Vec<u8>,
    tga: Vec<u8>,
    txi: String,
    floor: Vec<u8>,
}

impl Lava {
    fn read(game: &GameData) -> Lava {
        let get = |n: &str, t: ResType| game.resman.get_named(n, t).unwrap().to_vec();
        Lava {
            dds: get("tde01_lava01", ResType::DDS),
            tga: get("tde01_lava01", ResType::TGA),
            txi: String::from_utf8(get("tde01_lava01", ResType::TXI)).unwrap(),
            floor: get(D_TEXTURE, ResType::DDS),
        }
    }

    /// A card's bitmap and its override files.
    fn card(&self, name: &str) -> (String, Vec<(String, Vec<u8>)>) {
        let bitmap = format!("mgi6_{}", name.to_ascii_lowercase());
        let arturo = {
            let first = lines_of(&self.txi)[0];
            assert_eq!(first.trim(), "proceduretype arturo");
            first.to_string()
        };
        let files = match name {
            "L0" => vec![("dds", self.dds.clone()), ("txi", self.txi.clone().into_bytes())],
            "L9" => vec![("dds", self.dds.clone()), ("txi", arturo.into_bytes())],
            "F0" => vec![("dds", self.floor.clone()), ("txi", self.txi.clone().into_bytes())],
            "F1" => vec![("dds", self.floor.clone()), ("txi", arturo.into_bytes())],
            "K1" => return ("tde01_lava01".into(), Vec::new()),
            "K2" => vec![("tga", self.tga.clone()), ("txi", self.txi.clone().into_bytes())],
            "K3" => vec![("tga", k3_tga())],
            _ => {
                let k: usize = name[1..].parse().unwrap();
                let (txi, _) = txi_less(&self.txi, B_GROUPS[k - 1].0);
                vec![("dds", self.dds.clone()), ("txi", txi.into_bytes())]
            }
        };
        let files = files.into_iter().map(|(ext, d)| (format!("{bitmap}.{ext}"), d)).collect();
        (bitmap, files)
    }
}

/// K3's TGA: 8 by 8, 32 bits, every pixel gray (128, 128, 128) at alpha
/// 128.
fn k3_tga() -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 8, 0, 32, 8];
    t.extend([128u8; 4].repeat(64));
    t
}

/// A trimesh node of one quad, `local` corners a b c d (faces a b c and a
/// c d, both ways where `both`), its texture whole over it (a at u 0 v 0,
/// b u 1, d v 1).
fn quad_node(node: &str, parent: &str, local: [Vec3; 4], bitmap: &str, both: bool) -> String {
    quad_node_uv(
        node,
        parent,
        local,
        bitmap,
        both,
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    )
}

/// [`quad_node`] with the corners' texture coordinates given.
pub(super) fn quad_node_uv(
    node: &str,
    parent: &str,
    local: [Vec3; 4],
    bitmap: &str,
    both: bool,
    uvs: [[f32; 2]; 4],
) -> String {
    let mut verts = String::new();
    for p in local {
        verts += &format!("    {} {} {}\n", p.x, p.y, p.z);
    }
    let mut faces = vec![[0, 1, 2], [0, 2, 3]];
    if both {
        faces.extend([[0, 2, 1], [0, 3, 2]]);
    }
    let faces: String =
        faces.iter().map(|[a, b, c]| format!("    {a} {b} {c} 1 {a} {b} {c} 0\n")).collect();
    let tverts: String = uvs.iter().map(|[u, v]| format!("    {u} {v} 0\n")).collect();
    format!(
        "node trimesh {node}\n  parent {parent}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {bitmap}\n  \
         render 1\n  shadow 0\n  verts 4\n{verts}  tverts 4\n{tverts}  faces {}\n{faces}endnode\n",
        if both { 4 } else { 2 }
    )
}

/// A placeable's model of quads (world corners, made local to `at`).
fn quads_model(name: &str, at: Vec3, quads: &[(String, [Vec3; 4], String)]) -> String {
    let nodes: Vec<String> = quads
        .iter()
        .map(|(node, q, bitmap)| quad_node(node, name, q.map(|p| p - at), bitmap, false))
        .collect();
    super::batch4::probe_model(name, &nodes)
}

/// A light alone (white, radius [`D_LIGHT_RADIUS`]) at `D_LIGHT_AT` over
/// its placeable.
pub(super) fn lamp_model() -> String {
    let [x, y, z] = D_LIGHT_AT;
    format!(
        "newmodel {D_LAMP}\nsetsupermodel {D_LAMP} NULL\nclassification tile\nsetanimationscale 1\n\
         beginmodelgeom {D_LAMP}\nnode dummy {D_LAMP}\n  parent NULL\nendnode\n\
         node light mgi6_light\n  parent {D_LAMP}\n  position {x} {y} {z}\n  orientation 0 0 0 0\n  \
         radius {D_LIGHT_RADIUS}\n  multiplier 1\n  color 1 1 1\n  ambientonly 0\n  isdynamic 1\n  \
         affectdynamic 1\n  shadow 0\n  lightpriority 1\n  fadingLight 1\n  flareradius 0\nendnode\n\
         endmodelgeom {D_LAMP}\ndonemodel {D_LAMP}\n"
    )
}

/// C's skin: MX's (`custom_creature.rs`'s `skin_model`, `k == 7`) scaled
/// to [`C_SQUARE`]: one square of a skin of the bones `ba` and `bb`, its
/// vertices 0 to 3 at (west, foot), (east, foot), (west, top), (east,
/// top), its faces 0 1 3 and 0 3 2 both ways; every vertex `ba 1`, but
/// vertex 1, a line of spaces, where `unweighted` (MX's rule). `ba` held at
/// rest by the idles, `bb` raised 0.6 m (MX's).
fn skin_square(name: &str, unweighted: bool) -> String {
    let h = C_SQUARE / 2.0;
    let (z0, z1) = (C_FOOT, C_FOOT + C_SQUARE);
    let verts: Vec<String> = [(-h, z0), (h, z0), (-h, z1), (h, z1)]
        .iter()
        .map(|(x, z)| format!("    {x:.2} 0 {z:.2}"))
        .collect();
    let faces: Vec<String> = [[0, 1, 3], [0, 3, 2], [0, 3, 1], [0, 2, 3]]
        .iter()
        .map(|[a, b, c]| format!("    {a} {b} {c} 1 {a} {b} {c} 0"))
        .collect();
    let mut weights = ["    ba 1"; 4];
    if unweighted {
        weights[1] = "    ";
    }
    let hide = format!(
        "node skin hide\n  parent {name}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap mgi6_red\n  \
         render 1\n  shadow 0\n  verts 4\n{}\n  tverts 4\n    0 0 0\n    1 0 0\n    0 1 0\n    1 1 0\n  \
         faces 4\n{}\n  weights 4\n{}\n{}endnode\n",
        verts.join("\n"),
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

/// Every file of the scratch override: D's MTRs kept or dropped.
fn override_files(lava: &Lava, l: &Layout, kept: bool) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for c in ['G', 'Y', 'C'] {
        files.push((
            format!("mgcr_{}.tga", c.to_ascii_lowercase()),
            flat_tga(8, 8, rgb_of(c).unwrap()),
        ));
    }
    files.push(("mgi6_red.tga".into(), flat_tga(8, 8, [255, 0, 0])));
    for (name, rgb) in [D_NORMAL, D_SPECULAR] {
        files.push((format!("{name}.tga"), flat_tga(8, 8, rgb)));
    }
    for (k, rgb) in B_TONES.iter().enumerate() {
        files.push((format!("mgi6_back{k}.tga"), flat_tga(8, 8, *rgb)));
    }
    // B.
    let b = view('B');
    let at = Vec3::new(b.feet.x, b.feet.y + B_AHEAD, 0.0);
    let mut quads = Vec::new();
    for card in l.cards.iter().filter(|c| c.paper == 'B' && c.read) {
        let (bitmap, f) = lava.card(&card.name);
        files.extend(f);
        quads.push((format!("mgi6_{}", card.name.to_ascii_lowercase()), card.quad, bitmap));
    }
    files.push((format!("{B_MODEL}.mdl"), quads_model(B_MODEL, at, &quads).into_bytes()));
    let back: Vec<_> = l
        .cards
        .iter()
        .filter(|c| c.name.starts_with("backdrop"))
        .enumerate()
        .map(|(k, c)| (c.name.clone(), c.quad, format!("mgi6_back{}", k % 2)))
        .collect();
    files.push((format!("{B_BACK_MODEL}.mdl"), quads_model(B_BACK_MODEL, at, &back).into_bytes()));
    // C.
    files.push((format!("{C_TEST}.mdl"), skin_square(C_TEST, true).into_bytes()));
    files.push((format!("{C_CONTROL}.mdl"), skin_square(C_CONTROL, false).into_bytes()));
    // D.
    let d = view('D');
    let at = Vec3::new(d.feet.x, d.feet.y, 0.0);
    let quads: Vec<_> = l
        .cards
        .iter()
        .filter(|c| c.paper == 'D')
        .map(|c| (format!("mgi6_{}", c.name.to_ascii_lowercase()), c.quad, d_bitmap(&c.name)))
        .collect();
    files.push((format!("{D_MODEL}.mdl"), quads_model(D_MODEL, at, &quads).into_bytes()));
    for card in D_CARDS {
        if let Some(text) = d_mtr(card, kept) {
            files.push((format!("{}.mtr", d_bitmap(card)), text.into_bytes()));
        }
    }
    files.push((format!("{D_LAMP}.mdl"), lamp_model().into_bytes()));
    // The markers.
    let mut names = Vec::new();
    for m in l.all_markers() {
        let name = model_name(&m);
        if !names.contains(&name) {
            files.push((format!("{name}.mdl"), square_model(&m).into_bytes()));
            names.push(name);
        }
    }
    files
}

/// The placeables' models, in placeables.2da's new rows' order.
fn placeable_models(l: &Layout) -> Vec<String> {
    let mut models: Vec<String> =
        [B_MODEL, B_BACK_MODEL, D_MODEL, D_LAMP].iter().map(|s| s.to_string()).collect();
    for m in l.all_markers() {
        let name = model_name(&m);
        if !models.contains(&name) {
            models.push(name);
        }
    }
    models
}

/// The start's module, built in the scratch folder `client_reading_item6_{tag}`.
struct Built {
    r: Reading,
    /// placeables.2da's rows of B's and D's cards (their placeables are
    /// left out of Moonglow's grounds).
    b_row: u32,
    d_row: u32,
    /// The creatures' facings (degrees, as their GIT says).
    facings: [f32; 2],
}

fn build(l: &Layout, tag: &str) -> Built {
    let root = mg_testkit::nwn_root().expect("the game (NWN_ROOT)");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let lava = Lava::read(&base);
    let mut files = override_files(&lava, l, true);
    let models = placeable_models(l);
    let rows: Vec<(&str, u8)> = models.iter().map(|m| (m.as_str(), 0)).collect();
    let (placeables, first) = placeables_with(&base, &rows);
    files.push(("placeables.2da".into(), placeables.into_bytes()));
    let looks = [
        (8, [("RACE", C_TEST), ("HEAD_NAME", "****")]),
        (8, [("RACE", C_CONTROL), ("HEAD_NAME", "****")]),
    ];
    let new_rows: Vec<(u32, &[(&str, &str)])> = looks.iter().map(|(r, c)| (*r, &c[..])).collect();
    let (appearance, first_look) = super::part_emitters::appearance_with(&base, &new_rows);
    files.push(("appearance.2da".into(), appearance.into_bytes()));
    let mut r = Reading::new(&format!("item6_{tag}"), TILESET, lighting(), &as_refs(&files));
    let tiles = r.are.root.list_mut("Tile_List").unwrap();
    let from = tiles[PLAIN_FROM.1 * 4 + PLAIN_FROM.0].clone();
    for (x, y) in PLAIN {
        let t = &mut tiles[y * 4 + x];
        for label in ["Tile_ID", "Tile_Orientation"] {
            t.set(label, from.get(label).unwrap().clone());
        }
    }
    let row = |name: &str| first + models.iter().position(|m| m == name).unwrap() as u32;
    let fixed = [("Static", Value::Byte(0))];
    let b = view('B');
    r.place(row(B_MODEL), [b.feet.x, b.feet.y + B_AHEAD, 0.0], 0.0, &fixed);
    r.place(row(B_BACK_MODEL), [b.feet.x, b.feet.y + B_AHEAD, 0.0], 0.0, &fixed);
    let d = view('D');
    r.place(row(D_MODEL), [d.feet.x, d.feet.y, 0.0], 0.0, &fixed);
    r.place(row(D_LAMP), [d.feet.x, d.feet.y, 0.0], 0.0, &fixed);
    for m in l.all_markers() {
        r.place(row(&model_name(&m)), [m.at.x, m.at.y, 0.0], 0.0, &fixed);
    }
    let mut facings = [0.0; 2];
    for (k, name) in [C_TEST, C_CONTROL].iter().enumerate() {
        let mut bp = creature(&r.game, first_look + k as u32, [false; 3]);
        let resref = ResRef::from_str(name).unwrap();
        bp.root.set("Tag", Value::String(name.as_bytes().to_vec()));
        bp.root.set("TemplateResRef", Value::resref(resref));
        let none = |_: ResRef| None;
        let placing = Placing { game: &r.game, item: &none };
        let at = c_at(name);
        let s = instance(
            &placing,
            ResType::UTC,
            &bp.root,
            Placement { position: at.into(), rotation: 0.0 },
            &[],
        )
        .unwrap();
        let f = |l: &str| match s.get(l) {
            Some(&Value::Float(v)) => v,
            _ => 0.0,
        };
        facings[k] = f("YOrientation").atan2(f("XOrientation")).to_degrees().rem_euclid(360.0);
        let mut list = r.git.root.list("Creature List").map(<[_]>::to_vec).unwrap_or_default();
        list.push(s);
        r.git.root.set("Creature List", Value::List(list));
    }
    r.save(&script(), SETTINGS);
    Built { r, b_row: row(B_MODEL), d_row: row(D_MODEL), facings }
}

/// The entry script: the player invisible, the camera locked, then each
/// view in turn [`HOLD`] s apart (the player moved to its feet, the
/// script's camera a second later, `MG_VIEW` with where the player stands
/// 2.5 s after), the creatures' places, the client's version.
fn script() -> String {
    script_of(&VIEWS, &[C_TEST, C_CONTROL])
}

/// [`script`] for `views`, with the places of the objects tagged `objs`.
pub(super) fn script_of(views_of: &[View], objs: &[&str]) -> String {
    let objs: String =
        objs.iter().map(|t| format!("    DelayCommand(3.5, Obj(\"{t}\"));\n")).collect();
    let mut views = String::new();
    for (k, v) in views_of.iter().enumerate() {
        let _ = writeln!(
            views,
            "    DelayCommand({:.1}, View(\"{}\", {:.2}, {:.2}, {:.1}, {:.1}, {:.1}));",
            FIRST + HOLD * k as f32,
            v.paper,
            v.feet.x,
            v.feet.y,
            v.facing,
            v.distance,
            v.pitch
        );
    }
    format!(
        r#"
void Log(string s) {{ WriteTimestampedLogEntry(s); }}
string Place(object o)
{{
    vector v = GetPosition(o);
    return FloatToString(v.x, 0, 3) + " " + FloatToString(v.y, 0, 3) + " " + FloatToString(v.z, 0, 3);
}}
void Say(string name) {{ Log("MG_VIEW " + name + " " + Place(GetFirstPC())); }}
void Obj(string tag)
{{
    object o = GetObjectByTag(tag);
    Log("MG_OBJ " + tag + " " + IntToString(GetIsObjectValid(o)) + " " + Place(o) + " " + FloatToString(GetFacing(o), 0, 2));
}}
void View(string name, float x, float y, float facing, float distance, float pitch)
{{
    object pc = GetFirstPC();
    AssignCommand(pc, ClearAllActions());
    AssignCommand(pc, JumpToLocation(Location(GetArea(pc), Vector(x, y, 0.0), facing)));
    DelayCommand(1.0, AssignCommand(pc, SetCameraFacing(facing, distance, pitch, CAMERA_TRANSITION_TYPE_SNAP)));
    DelayCommand(2.5, Say(name));
}}
void main()
{{
    object pc = GetEnteringObject();
    if (!GetIsPC(pc)) return;
    {INVISIBLE}
    LockCameraDirection(pc, TRUE);
    LockCameraPitch(pc, TRUE);
    LockCameraDistance(pc, TRUE);
    DelayCommand(3.5, Log("MG_VERSION " + IntToString(GetPlayerBuildVersionMajor(pc)) + "." + IntToString(GetPlayerBuildVersionMinor(pc)) + "-" + IntToString(GetPlayerBuildVersionPostfix(pc))));
{objs}    DelayCommand(4.0, Log("MG_READY"));
{views}    DelayCommand({:.1}, Log("MG_DONE"));
}}
"#,
        FIRST + HOLD * views_of.len() as f32
    )
}

// ---------------------------------------------------------------------------
// Moonglow's side.

/// The client's settings have its grass off (`mode = 0`): Moonglow's too.
pub(super) fn no_grass(v: &mut mg_area::View) {
    v.grass = None;
}

/// Moonglow's pictures of the views, with the game's shaders: each view
/// whole, B's ground (its cards' placeable left out), D's with the
/// parameters dropped (the MTRs written without them, read from an
/// override of their own) and D's without its cards. `None` without a GPU.
struct Moonglow {
    whole: [Rgba; 3],
    pred: Predictions,
    d_bare: Rgba,
}

fn moonglow(l: &Layout, built: &Built, tag: &str, to: &Path) -> Option<Moonglow> {
    let root = mg_testkit::nwn_root().unwrap();
    let r = &built.r;
    let game = GameData::open(&GameInstall::new(&root, Some(r.dir.join("user")), "en")).unwrap();
    // The dropped MTRs, in an override of their own.
    let dropped_dir = scratch_dir(&format!("client_reading_item6_{tag}_dropped"));
    let over = dropped_dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    for f in std::fs::read_dir(r.dir.join("user/override")).unwrap() {
        let f = f.unwrap();
        std::fs::copy(f.path(), over.join(f.file_name())).unwrap();
    }
    for card in D_CARDS {
        if let Some(text) = d_mtr(card, false) {
            std::fs::write(over.join(format!("{}.mtr", d_bitmap(card))), text).unwrap();
        }
    }
    let dropped =
        GameData::open(&GameInstall::new(&root, Some(dropped_dir.join("user")), "en")).unwrap();
    let without = |rows: &[u32]| {
        let mut git = r.git.clone();
        let list: Vec<_> = git
            .root
            .list("Placeable List")
            .unwrap_or_default()
            .iter()
            .filter(|p| !matches!(p.get("Appearance"), Some(Value::Dword(a)) if rows.contains(a)))
            .cloned()
            .collect();
        git.root.set("Placeable List", Value::List(list));
        git
    };
    let draw = |game: &GameData, git: &Gff, paper: char, name: &str| -> Option<Rgba> {
        let v = *view(paper);
        let pic =
            moonglow_at(to, game, &r.are, git, &|_| v.camera(), SIZE, None, &no_grass, name)?.1;
        Some(pic)
    };
    let whole = [
        draw(&game, &r.git, 'B', "moonglow_b")?,
        draw(&game, &r.git, 'C', "moonglow_c")?,
        draw(&game, &r.git, 'D', "moonglow_d")?,
    ];
    let b_ground = draw(&game, &without(&[built.b_row]), 'B', "moonglow_b_ground_both")?;
    let d_dropped = draw(&dropped, &r.git, 'D', "moonglow_d_dropped_both")?;
    let d_bare = draw(&game, &without(&[built.d_row]), 'D', "moonglow_d_bare")?;
    let pred = Predictions { b_ground, d_kept: whole[2].clone(), d_dropped };
    common::save_png(&pred.b_ground, &to.join(PREDICTIONS[0]));
    common::save_png(&pred.d_kept, &to.join(PREDICTIONS[1]));
    common::save_png(&pred.d_dropped, &to.join(PREDICTIONS[2]));
    let _ = l;
    Some(Moonglow { whole, pred, d_bare })
}

/// Moonglow's pictures checked against the layout; the lines of what was
/// found. Fails (the lines say why) where the layout does not hold:
/// markers not where the camera puts them, a card drawn off its
/// predicted pixels, B's controls not "picture", C's control not (b),
/// P5's decidable pixels under [`D_LEAST`].
fn check_moonglow(l: &Layout, m: &Moonglow) -> (bool, Vec<String>) {
    let mut ok = true;
    let mut lines = Vec::new();
    for (k, v) in VIEWS.iter().enumerate() {
        match markers_check(&m.whole[k], &l.views[k]) {
            Ok(line) => lines.push(format!("{}: {line}", v.paper)),
            Err(line) => {
                ok = false;
                lines.push(format!("{}: {line}: FAILS", v.paper));
            }
        }
    }
    // Off the predicted pixels: where the picture and the one without the
    // cards differ by more than B_LEVELS outside every card's pixels
    // (grown by 2 px).
    let off = |with: &Rgba, without: &Rgba, vl: &ViewLayout| {
        let mut near_card = vec![false; (SIZE.0 * SIZE.1) as usize];
        for mask in &vl.masks {
            for &i in mask {
                let (x, y) = ((i % SIZE.0 as usize) as i32, (i / SIZE.0 as usize) as i32);
                for dy in -(ERODE as i32 + 2)..=(ERODE as i32 + 2) {
                    for dx in -(ERODE as i32 + 2)..=(ERODE as i32 + 2) {
                        let (a, b) = (x + dx, y + dy);
                        if a >= 0 && b >= 0 && a < SIZE.0 as i32 && b < SIZE.1 as i32 {
                            near_card[b as usize * SIZE.0 as usize + a as usize] = true;
                        }
                    }
                }
            }
        }
        (0..near_card.len())
            .filter(|&i| !near_card[i] && !near(px(with, i), px(without, i), B_LEVELS))
            .count()
    };
    let b = l.of('B');
    let b_off = off(&m.whole[0], &m.pred.b_ground, b);
    let d_off = off(&m.whole[2], &m.d_bare, l.of('D'));
    lines.push(format!("B: {b_off} px drawn off the cards' pixels; D: {d_off}"));
    ok &= b_off <= 200 && d_off <= 200;
    for (n, &c) in b.own.iter().enumerate() {
        let (r, _, f) = read_b(&m.whole[0], &m.pred.b_ground, &b.masks[n]);
        let name = &l.cards[c].name;
        lines.push(format!(
            "B {name} ({} px): Moonglow draws {} ({f})",
            b.masks[n].len(),
            r.word()
        ));
        if (name == "K1" || name == "K2") && r != BRead::Picture {
            ok = false;
        }
        ok &= r != BRead::Absent || name == "L0";
    }
    let c = l.of('C');
    for (n, &card) in c.own.iter().enumerate() {
        let (r, s) = read_c(&m.whole[1], &c.masks[n]);
        let name = &l.cards[card].name;
        lines.push(format!(
            "C {name} ({} px): Moonglow draws {} ({s:.3})",
            c.masks[n].len(),
            r.word()
        ));
        if name == C_CONTROL && r != CRead::B {
            ok = false;
        }
    }
    // (Red off the squares' pixels.)
    let red_off = (0..(SIZE.0 * SIZE.1) as usize)
        .filter(|i| !c.masks.iter().any(|m| m.binary_search(i).is_ok()))
        .filter(|&i| {
            let [r, g, b] = px(&m.whole[1], i);
            is([r, g, b, 255], 'R')
        })
        .count();
    let edges: usize = c.whole.iter().zip(&c.masks).map(|(w, m)| w - m.len()).sum();
    lines.push(format!("C: {red_off} red px off the squares' eroded pixels (their edges {edges})"));
    ok &= red_off <= edges + 200;
    let d = l.of('D');
    for (n, &card) in d.own.iter().enumerate() {
        let count = decidable(&m.pred.d_kept, &m.pred.d_dropped, &d.masks[n]).len();
        let name = &l.cards[card].name;
        lines.push(format!("D {name} ({} px): {count} decidable px", d.masks[n].len()));
        if D_JUDGED && name == "P5" && count < D_LEAST {
            ok = false;
        }
    }
    (ok, lines)
}

// ---------------------------------------------------------------------------
// The register.

pub(super) fn hex(d: &[u8]) -> String {
    mg_core::sha256::sha256(d).iter().map(|b| format!("{b:02x}")).collect()
}

/// Everything fixed before the client runs: the limits, views, cards,
/// markers and every card's predicted pixels; with the game, B's files and
/// D's MTRs.
fn register(l: &Layout, game: Option<&GameData>) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# Item 6, start 1: papers B, C and D (the GO word {GO})\n");
    if !D_JUDGED {
        let _ = writeln!(
            s,
            "start 3: B and C judged alone; D's cards and view stay as registered, \
             its readings, gate and camera not judged\n"
        );
    }
    let _ = writeln!(
        s,
        "picture {}x{}, camera Camera::game(feet, facing, distance, pitch, focus {FOCUS}, fov {FOV})",
        SIZE.0, SIZE.1
    );
    let _ = writeln!(
        s,
        "area: {TILESET} 4x4, ambient {:06X}, diffuse {:06X}, no tile lights; tiles {PLAIN:?} given tile \
         {PLAIN_FROM:?}'s tile and orientation; Moonglow's grass off (the client's settings: mode 0)",
        lighting().ambient,
        lighting().diffuse
    );
    let _ = writeln!(
        s,
        "timeline: view k at {FIRST} + {HOLD} k s after entry (jump, camera 1 s later, MG_VIEW 2.5 s later); \
         tries every {TRY_EVERY:?} from MG_VIEW for at most {TRY_FOR:?}, two in a row whose markers agree within \
         {STEADY} px are the view's pictures 1 and 2"
    );
    let _ = writeln!(
        s,
        "camera check: markers found with {ENOUGH} px or more of their color in their box (margin {MARGIN} px); \
         at least {MARKERS_LEAST} found and every found one within {LIMIT} px, or the view (and the start) is void"
    );
    let _ = writeln!(
        s,
        "markers: on the ground {GROUND_Z} m up, inside x, y {MARKERS_IN:?}, {MARKER_PX} px or more, {MARKERS_LAID} to \
         {MARKERS_MOST} a view, the farthest apart first; colors G, Y, C (R 150+ etc., as item 5's)"
    );
    let _ = writeln!(s, "GUI (no marker box, no card) {GUI:?}");
    let _ = writeln!(
        s,
        "card pixels: the scene's quads rasterized at the camera, the nearest kept, eroded {ERODE} px"
    );
    let _ = writeln!(
        s,
        "B: absent where {B_SHARE} of the card's pixels are within {B_LEVELS} levels (every channel) of Moonglow's \
         ground g (its cards' placeable left out: the two-tone backdrop); else the card fitted as one flat color c \
         over g at one ratio a, p = a c + (1 - a) g, by least squares (one a, c channel by channel), and where \
         {B_SHARE} of the pixels are within {B_LEVELS} of the fit: gray (opaque) at a {} or more, veil at a strictly \
         within {B_VEIL:?} (a and c recorded); else picture. Void unless K1 and K2 read picture, K3 veil with a \
         within {B_K3_A:?} (both ends in) and L0 veil.",
        B_VEIL.1
    );
    let _ = writeln!(
        s,
        "C: the share of the square's pixels red (R 150 or more, G and B 90 or less): (c) {C_NONE:?}, (a) {C_HALF:?}, \
         (b) {C_WHOLE} or more, else can't tell. Void unless the control reads (b)."
    );
    let _ = writeln!(
        s,
        "D: decidable pixels where Moonglow's two predictions (parameters kept, dropped) differ by {D_LEVELS} levels \
         or more (the largest channel); a card with fewer than {D_LEAST} is not read (Moonglow draws no difference); \
         else the prediction nearer the client by mean absolute difference (pixels and channels), by {D_RATIO}:1 or \
         more, else can't tell. Void unless P5 reads kept."
    );
    let _ = writeln!(
        s,
        "both pictures: a card is read where its two pictures agree, else unsteady (a gate card unsteady voids). \
         Any void voids the start; its readings are printed, not decided."
    );
    for (k, v) in VIEWS.iter().enumerate() {
        let vl = &l.views[k];
        let c = v.camera();
        let _ = writeln!(
            s,
            "\n## {}: feet ({:.2}, {:.2}), facing {}, distance {}, pitch {}; eye ({:.3}, {:.3}, {:.3})",
            v.paper, v.feet.x, v.feet.y, v.facing, v.distance, v.pitch, c.eye.x, c.eye.y, c.eye.z
        );
        for (n, &i) in vl.own.iter().enumerate() {
            let card = &l.cards[i];
            let q: Vec<String> =
                card.quad.iter().map(|p| format!("({:.3}, {:.3}, {:.3})", p.x, p.y, p.z)).collect();
            let _ = writeln!(
                s,
                "card {} {}: {} px ({} eroded), box {:?}",
                card.name,
                q.join(" "),
                vl.whole[n],
                vl.masks[n].len(),
                bounds(&vl.masks[n])
            );
        }
        for (m, (b, e)) in vl.markers.iter().zip(vl.boxes.iter().zip(&vl.expect)) {
            let _ = writeln!(
                s,
                "marker {} at ({:.2}, {:.2}) side {:.2}: {} px, middle ({:.2}, {:.2}), box {b:?}",
                m.color, m.at.x, m.at.y, m.side, e.0, e.1[0], e.1[1]
            );
        }
        for d in &vl.dropped {
            let _ = writeln!(s, "not laid: {d}");
        }
    }
    let _ = writeln!(s, "\n## Files");
    for (name, what) in B_CARDS {
        let _ = writeln!(s, "B {name}: {what}");
    }
    let _ = writeln!(
        s,
        "B backdrop: {B_BACK} m behind the row, bands over the ground {B_BANDS:?} of {B_TONES:?} in turn \
         (mgi6_back0, mgi6_back1); the row's feet {GROUND_Z} m up, K3's {B_UPPER} m higher, centered on B's feet"
    );
    if let Some(game) = game {
        let lava = Lava::read(game);
        for (k, (group, n)) in B_GROUPS.iter().enumerate() {
            let (_, taken) = txi_less(&lava.txi, group);
            let _ = writeln!(s, "L{} takes out {n} lines: {:?}", k + 1, taken.concat());
        }
        for (name, _) in B_CARDS {
            let (bitmap, files) = lava.card(name);
            let f: Vec<String> = files.iter().map(|(n, d)| format!("{n} {}", hex(d))).collect();
            let _ = writeln!(s, "{name} bitmap {bitmap}: {}", f.join(", "));
        }
    }
    let _ = writeln!(
        s,
        "C: squares {C_SQUARE} m from {C_FOOT} m up, {C_TEST} (vertex 1 a line of spaces) {C_SIDE} m west of C's \
         feet, {C_CONTROL} (every vertex ba 1) east, {C_AHEAD} m north; red (mgi6_red)"
    );
    let _ = writeln!(s, "{}", skin_square(C_TEST, true));
    let _ = writeln!(
        s,
        "D: cards {D_SIDE} m, texture {D_TEXTURE}; light radius {D_LIGHT_RADIUS} at {D_LIGHT_AT:?} over D's feet"
    );
    let _ = writeln!(
        s,
        "P5 and P6 maps (our TGAs): {} {:?}, {} {:?} (black: with no Specularity parameter, inc_material reads \
         specularity from the map's red channel, so a white map would hide a dropped parameter)",
        D_NORMAL.0, D_NORMAL.1, D_SPECULAR.0, D_SPECULAR.1
    );
    for card in D_CARDS {
        let _ = writeln!(
            s,
            "{card} bitmap {}: kept {:?}, dropped {:?}",
            d_bitmap(card),
            d_mtr(card, true),
            d_mtr(card, false)
        );
    }
    let _ = writeln!(s, "\n## The entry script\n{}", script());
    s
}

// ---------------------------------------------------------------------------
// The client's start.

/// Runs the client on the built start: the ps check, the launcher's and
/// the client's PIDs written to `run.txt`, then for each view, from its
/// `MG_VIEW` line, a try every [`TRY_EVERY`] (kept as `{p}_try_NNN.png`)
/// until two in a row are steady, copied to `{p}_1.png` and `{p}_2.png`.
/// Never panics on the client.
fn run(dir: &Path, l: &Layout) -> bool {
    run_views(dir, l, &VIEWS)
}

/// [`run`] for `views`, `l` laid out at them.
pub(super) fn run_views(dir: &Path, l: &Layout, views: &[View]) -> bool {
    let mut note = String::new();
    let before = clients();
    let _ = writeln!(note, "clients before: {before:?}");
    if !before.is_empty() {
        let _ = writeln!(note, "REFUSED: a game client is running");
        std::fs::write(dir.join("run.txt"), &note).unwrap();
        panic!("a game client is running ({before:?}): no start");
    }
    let _only = common::client_lock();
    let log = dir.join("user/logs/nwclientLog1.txt");
    let _ = std::fs::remove_file(&log);
    let Ok(mut child) = common::client_script()
        .arg(dir)
        .args(["+TestNewModule", "MgScene"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        std::fs::write(dir.join("run.txt"), note + "the launcher did not start\n").unwrap();
        return false;
    };
    let _ = writeln!(note, "launcher PID {}", child.id());
    let start = Instant::now();
    let said = |what: &str| std::fs::read_to_string(&log).is_ok_and(|l| l.contains(what));
    let mut ready = false;
    while start.elapsed() < Duration::from_secs(180) {
        if said("MG_READY") {
            ready = true;
            break;
        }
        if child.try_wait().is_ok_and(|s| s.is_some()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    // (None ran before the start: a test client now running is this one.)
    let ours: Vec<(u32, String)> =
        clients().into_iter().filter(|(_, a)| a.contains("-userdirectory")).collect();
    let _ = writeln!(
        note,
        "ready {ready} after {:.1} s; clients (PID, arguments) {ours:?}",
        start.elapsed().as_secs_f32()
    );
    let mut all = ready;
    for (k, v) in views.iter().enumerate().filter(|_| ready) {
        let p = v.paper.to_ascii_lowercase();
        let waited = Instant::now();
        let key = format!("MG_VIEW {}", v.paper);
        while !said(&key) && waited.elapsed() < Duration::from_secs_f32(HOLD + 20.0) {
            std::thread::sleep(Duration::from_millis(100));
        }
        if !said(&key) {
            let _ = writeln!(note, "{}: no {key} line", v.paper);
            all = false;
            break;
        }
        let begun = Instant::now();
        let mut last: Option<(usize, Rgba)> = None;
        let mut taken: Option<(usize, usize)> = None;
        let mut i = 0;
        while begun.elapsed() < TRY_FOR {
            let shot = dir.join(format!("{p}_try_{i:03}.png"));
            let ok = Command::new("python3")
                .arg(common::repo().join("tools/aurora/xdrive.py"))
                .args(["winshot", "Neverwinter Nights: Enhanced Edition"])
                .arg(&shot)
                .status()
                .is_ok_and(|s| s.success());
            if ok {
                let img = common::read_png(&shot);
                if (img.width, img.height) == SIZE {
                    let check = markers_check(&img, &l.views[k]);
                    let _ = writeln!(
                        note,
                        "{} try {i} at {:.1} s: {check:?}",
                        v.paper,
                        begun.elapsed().as_secs_f32()
                    );
                    if let Some((j, prev)) = &last
                        && steady(prev, &img, &l.views[k])
                    {
                        taken = Some((*j, i));
                        break;
                    }
                    last = Some((i, img));
                } else {
                    let _ =
                        writeln!(note, "{} try {i}: size {}x{}", v.paper, img.width, img.height);
                }
            }
            i += 1;
            std::thread::sleep(TRY_EVERY);
        }
        let _ = writeln!(note, "{}: taken {taken:?}", v.paper);
        match taken {
            Some((a, b)) => {
                for (n, t) in [(1, a), (2, b)] {
                    let from = dir.join(format!("{p}_try_{t:03}.png"));
                    std::fs::copy(from, dir.join(format!("{p}_{n}.png"))).unwrap();
                }
            }
            None => all = false,
        }
    }
    common::stop_client(&mut child);
    for (pid, _) in &ours {
        let t = Instant::now();
        while alive(*pid) && t.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(100));
        }
        if alive(*pid) {
            // Ours (a test client, started after none ran): -9, as the
            // launcher would have.
            let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
            std::thread::sleep(Duration::from_secs(1));
        }
        let _ = writeln!(note, "client PID {pid} gone: {}", !alive(*pid));
    }
    let _ = writeln!(note, "launcher gone: {}", child.try_wait().is_ok_and(|s| s.is_some()));
    std::fs::write(dir.join("run.txt"), note).unwrap();
    all
}

/// A start's folder judged: the register's hashes, the settings' camera
/// part, the log (each view's feet, the creatures' places), then
/// [`judge`].
fn judge_start(l: &Layout, dir: &Path, facings: [f32; 2]) -> (Verdict, Vec<String>) {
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
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let value = |key: &str| log.lines().find_map(|l| l.split(key).nth(1)).map(str::trim);
    let numbers =
        |s: &str| s.split_whitespace().filter_map(|v| v.parse().ok()).collect::<Vec<f32>>();
    for v in &VIEWS {
        let at = value(&format!("MG_VIEW {} ", v.paper)).map(numbers).unwrap_or_default();
        let want = [v.feet.x, v.feet.y, v.feet.z];
        if at.len() != 3 || at.iter().zip(want).any(|(a, b)| (a - b).abs() > 0.01) {
            return void(&format!("the player is not at {}'s feet ({at:?})", v.paper));
        }
    }
    for (k, tag) in [C_TEST, C_CONTROL].iter().enumerate() {
        let o = value(&format!("MG_OBJ {tag} ")).map(numbers).unwrap_or_default();
        let at = c_at(tag);
        let turned =
            |f: f32| ((f - facings[k]).rem_euclid(360.0)).min((facings[k] - f).rem_euclid(360.0));
        if o.len() != 5
            || o[0] != 1.0
            || (o[1] - at.x).abs() > 0.01
            || (o[2] - at.y).abs() > 0.01
            || turned(o[4]) > 0.5
        {
            return void(&format!("{tag} is not where it was put ({o:?})"));
        }
    }
    let mut pics = Vec::new();
    for v in &VIEWS {
        let p = v.paper.to_ascii_lowercase();
        let mut two = Vec::new();
        for n in [1, 2] {
            let f = dir.join(format!("{p}_{n}.png"));
            if !f.is_file() {
                return void(&format!("no picture {p}_{n}"));
            }
            let img = common::read_png(&f);
            if (img.width, img.height) != SIZE {
                return void(&format!("{p}_{n}'s size"));
            }
            two.push(img);
        }
        let [a, b]: [Rgba; 2] = two.try_into().unwrap();
        pics.push([a, b]);
    }
    let Some(pred) = Predictions::read(dir) else { return void("Moonglow's predictions") };
    let pics: Pictures = pics.try_into().unwrap();
    let (v, mut lines) = judge(l, &pics, &pred);
    lines.insert(0, format!("version {}", value("MG_VERSION ").unwrap_or("?")));
    (v, lines)
}

// ---------------------------------------------------------------------------
// The tests.

/// A picture of noise (deterministic), for the self-test's grounds.
pub(super) fn noise(seed: u64) -> Rgba {
    let mut rng = fastrand::Rng::with_seed(seed);
    let mut img = Rgba::new(SIZE.0, SIZE.1);
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let base = 90 + ((x / 16 + y / 16) % 5) as u8 * 15;
            let i = ((y * SIZE.0 + x) * 4) as usize;
            for k in 0..3 {
                img.data[i + k] = base.saturating_add(rng.u8(0..30)).saturating_sub(k as u8 * 10);
            }
            img.data[i + 3] = 255;
        }
    }
    img
}

pub(super) fn put(img: &mut Rgba, i: usize, rgb: [u8; 3]) {
    img.data[i * 4..i * 4 + 3].copy_from_slice(&rgb);
}

/// A view's markers painted in their colors.
pub(super) fn paint_markers(img: &mut Rgba, v: &View, vl: &ViewLayout) {
    for m in &vl.markers {
        for i in alone(&square_tris(m, 0), &v.vp()) {
            put(img, i, rgb_of(m.color).unwrap());
        }
    }
}

/// A card's pixels (not eroded) in a view.
pub(super) fn card_pixels(l: &Layout, v: &View, card: usize) -> Vec<usize> {
    let ids = render(&scene_tris(&l.cards, &l.all_markers()), &v.vp());
    (0..ids.len()).filter(|&i| ids[i] == card as u16).collect()
}

/// The self-test's predictions: B's ground noise, two tones behind each
/// card (the backdrop's, as drawn: its upper half yellow, its lower
/// blue), D's kept a +40 patch over most of every card's pixels (only 300
/// of P1's), dropped noise.
fn doctored_predictions(l: &Layout) -> Predictions {
    let mut b_ground = noise(1);
    let v = view('B');
    for &c in &l.of('B').own {
        let all = card_pixels(l, v, c);
        let mid = middle(&all)[1];
        for i in all {
            let up = ((i as u32 / SIZE.0) as f32) < mid;
            put(&mut b_ground, i, if up { [230, 226, 28] } else { [28, 27, 251] });
        }
    }
    let d_dropped = noise(2);
    let mut d_kept = d_dropped.clone();
    let d = l.of('D');
    for (n, &c) in d.own.iter().enumerate() {
        let take = if l.cards[c].name == "P1" { 300 } else { usize::MAX };
        for &i in d.masks[n].iter().take(take) {
            let p = px(&d_kept, i);
            put(&mut d_kept, i, p.map(|v| v.saturating_add(40)));
        }
    }
    Predictions { b_ground, d_kept, d_dropped }
}

/// What the self-test paints on a B card: the ground, an opaque gray, a
/// veil (gray or `c`) at a ratio, a picture, or a veil with a picture in
/// it (a picture, refused as a veil).
#[derive(Clone, Copy, Debug)]
enum BPaint {
    Absent,
    Gray,
    Veil(f32, [u8; 3]),
    Picture,
    VeiledPicture,
}

impl BPaint {
    fn read(self) -> BRead {
        match self {
            BPaint::Absent => BRead::Absent,
            BPaint::Gray => BRead::Gray,
            BPaint::Veil(..) => BRead::Veil,
            BPaint::Picture | BPaint::VeiledPicture => BRead::Picture,
        }
    }
}

/// A veil: `c` over `g` at `a`.
fn veiled(a: f32, c: [u8; 3], g: [u8; 3]) -> [u8; 3] {
    [0, 1, 2].map(|k| (a * c[k] as f32 + (1.0 - a) * g[k] as f32).round() as u8)
}

/// The readings the self-test paints: B by card name, C's test square, D
/// by card (P1 is never decidable).
struct Doctor<'a> {
    b: &'a dyn Fn(&str) -> BPaint,
    c: CRead,
    c_control: CRead,
    d: &'a dyn Fn(&str) -> DRead,
}

/// The start's pictures painted as `doc` says (each view's pair alike but
/// for a pixel of noise).
fn doctored(l: &Layout, pred: &Predictions, doc: &Doctor) -> Pictures {
    let mut rng = fastrand::Rng::with_seed(7);
    let mut jitter =
        |p: [u8; 3], by: u8| p.map(|v| v.saturating_add(rng.u8(0..=by)).saturating_sub(by / 2));
    // B: the ground, its cards painted.
    let v = view('B');
    let vl = l.of('B');
    let mut b = pred.b_ground.clone();
    for &c in &vl.own {
        let name = &l.cards[c].name;
        for (k, i) in card_pixels(l, v, c).into_iter().enumerate() {
            let g = px(&pred.b_ground, i);
            let p = match (doc.b)(name) {
                BPaint::Absent => jitter(g, 4),
                BPaint::Gray => jitter([89, 82, 78], 3),
                BPaint::Veil(a, c) => jitter(veiled(a, c, g), 3),
                BPaint::Picture => {
                    let t = ((k / 7) % 9) as u8;
                    [200 - t * 15, 60 + t * 12, 20 + t * 5]
                }
                BPaint::VeiledPicture => {
                    let by = [0u8, 25, 50][(k / 5) % 3];
                    veiled(0.5, [128; 3], g).map(|v| v.saturating_add(by).saturating_sub(25))
                }
            };
            put(&mut b, i, p);
        }
    }
    paint_markers(&mut b, v, vl);
    // C: the ground, the squares painted red where drawn.
    let v = view('C');
    let vl = l.of('C');
    let mut c = noise(3);
    for &card in &vl.own {
        let read = if l.cards[card].name == C_TEST { doc.c } else { doc.c_control };
        let all = card_pixels(l, v, card);
        let drawn: Vec<usize> = match read {
            CRead::B => all,
            CRead::C => Vec::new(),
            // (The triangle of the vertex not drawn: the other is.)
            CRead::A => {
                let half = &vl.c_half;
                let other: Vec<usize> = if l.cards[card].name == C_TEST {
                    all.iter().copied().filter(|i| half.binary_search(i).is_err()).collect()
                } else {
                    all.iter().copied().take(all.len() / 2).collect()
                };
                other
            }
            CRead::CantTell => all.iter().copied().take(all.len() / 4).collect(),
        };
        for i in drawn {
            put(&mut c, i, [230, 20, 15]);
        }
    }
    paint_markers(&mut c, v, vl);
    // D: the kept or dropped prediction (or between), painted.
    let v = view('D');
    let vl = l.of('D');
    let mut d = pred.d_dropped.clone();
    for (n, &card) in vl.own.iter().enumerate() {
        for &i in &vl.masks[n] {
            let (k, o) = (px(&pred.d_kept, i), px(&pred.d_dropped, i));
            let p = match (doc.d)(&l.cards[card].name) {
                DRead::Kept | DRead::NoDifference => k,
                DRead::Dropped => o,
                DRead::CantTell => [0, 1, 2].map(|j| ((k[j] as u16 + o[j] as u16) / 2) as u8),
            };
            put(&mut d, i, jitter(p, 2));
        }
    }
    paint_markers(&mut d, v, vl);
    let two = |img: Rgba| {
        let mut other = img.clone();
        other.data[0] = other.data[0].wrapping_add(1);
        [img, other]
    };
    [two(b), two(c), two(d)]
}

/// The readings of a start's judge lines, by their card: `paper name` →
/// its word.
pub(super) fn words(lines: &[String]) -> HashMap<String, String> {
    lines
        .iter()
        .filter_map(|l| {
            let (head, rest) = l.split_once(": ")?;
            let word = rest.split(" (").next()?;
            Some((head.to_string(), word.to_string()))
        })
        .collect()
}

/// The doctored pictures read as painted: every reading of B, C and D, the
/// gates' voids, and shifted or wrong pictures refused.
#[test]
fn item6_self_test() {
    let l = layout();
    for (k, v) in VIEWS.iter().enumerate() {
        let vl = &l.views[k];
        assert!(
            vl.markers.len() >= MARKERS_LAID,
            "{}: {} markers {:?}",
            v.paper,
            vl.markers.len(),
            vl.dropped
        );
        for (n, &c) in vl.own.iter().enumerate() {
            let card = &l.cards[c];
            // Seen whole (nothing in front of it) and clear of the interface.
            let ids = render(&card.tris(0), &v.vp());
            let alone = ids.iter().filter(|&&i| i == 0).count();
            assert_eq!(vl.whole[n], alone, "{} {}: covered", v.paper, card.name);
            let b = bounds(&vl.masks[n]);
            assert!(inside(b, 4), "{} {}: off the picture {b:?}", v.paper, card.name);
            assert!(
                !GUI.iter().any(|g| overlap(*g, b)),
                "{} {}: under the interface",
                v.paper,
                card.name
            );
        }
        for m in &vl.markers {
            assert!(model_name(m).len() <= 16, "{}", model_name(m));
        }
    }
    // Behind every pixel of B's cards, the backdrop, both its tones behind
    // each card (a quarter of its pixels or more each).
    let b = view('B');
    let bands: Vec<u16> = (0..l.cards.len())
        .filter(|&c| l.cards[c].name.starts_with("backdrop"))
        .map(|c| c as u16)
        .collect();
    let behind: Vec<Card> = l
        .cards
        .iter()
        .map(|c| {
            if c.paper == 'B' && c.read {
                Card { quad: [Vec3::ZERO; 4], ..c.clone() }
            } else {
                c.clone()
            }
        })
        .collect();
    let ids = render(&scene_tris(&behind, &l.all_markers()), &b.vp());
    for (n, mask) in l.of('B').masks.iter().enumerate() {
        let other = mask.iter().filter(|&&i| !bands.contains(&ids[i])).count();
        assert_eq!(other, 0, "B card {n}: {other} px see past the backdrop");
        for tone in 0..2 {
            let seen = mask
                .iter()
                .filter(|&&i| {
                    bands.iter().position(|&b| b == ids[i]).is_some_and(|k| k % 2 == tone)
                })
                .count();
            assert!(seen * 4 >= mask.len(), "B card {n}: tone {tone} behind {seen} px");
        }
    }
    let pred = doctored_predictions(&l);
    let judged = |doc: &Doctor| judge(&l, &doctored(&l, &pred, doc), &pred);
    let mut failures = Vec::new();
    // Every reading, each on some card: B's four (veils at a 0.3 and 0.6
    // over both tones, gray and colored, and a veil with a picture in it
    // refused), C's (a), D's three and its "no difference" (P1, 300 px).
    let b_way = |n: &str| match n {
        "L3" => BPaint::Absent,
        "L4" | "F0" | "L9" => BPaint::Gray,
        "L0" | "K3" => BPaint::Veil(0.5, [128; 3]),
        "L1" => BPaint::Veil(0.3, [128; 3]),
        "L2" => BPaint::Veil(0.6, [200, 40, 40]),
        "L5" => BPaint::VeiledPicture,
        _ => BPaint::Picture,
    };
    let d_way = |n: &str| match n {
        "P2" => DRead::Dropped,
        "P3" => DRead::CantTell,
        _ => DRead::Kept,
    };
    for c in [CRead::A, CRead::B, CRead::C, CRead::CantTell] {
        let doc = Doctor { b: &b_way, c, c_control: CRead::B, d: &d_way };
        let (v, lines) = judged(&doc);
        let w = words(&lines);
        if v != Verdict::Judged {
            failures.push(format!("{c:?}: {v:?} {lines:#?}"));
            continue;
        }
        for (name, _) in B_CARDS {
            if w.get(&format!("B {name}")).map(String::as_str) != Some(b_way(name).read().word()) {
                failures.push(format!("B {name}: {:?}", w.get(&format!("B {name}"))));
            }
        }
        if w.get(&format!("C {C_TEST}")).map(String::as_str) != Some(c.word()) {
            failures.push(format!("C {c:?}: {:?}", w.get(&format!("C {C_TEST}"))));
        }
        for name in D_CARDS.iter().copied().filter(|_| D_JUDGED) {
            let want = if name == "P1" { DRead::NoDifference } else { d_way(name) };
            if w.get(&format!("D {name}")).map(String::as_str) != Some(want.word()) {
                failures.push(format!("D {name}: {:?}", w.get(&format!("D {name}"))));
            }
        }
    }
    // The veils' ratios and colors, as painted.
    {
        let doc = Doctor { b: &b_way, c: CRead::A, c_control: CRead::B, d: &d_way };
        let pics = doctored(&l, &pred, &doc);
        let vl = l.of('B');
        for (n, &c) in vl.own.iter().enumerate() {
            let BPaint::Veil(a, col) = b_way(&l.cards[c].name) else { continue };
            let (_, fit, f) = read_b(&pics[0][0], &pred.b_ground, &vl.masks[n]);
            let off = (0..3).map(|k| (fit.c[k] - col[k] as f32).abs()).fold(0f32, f32::max);
            if (fit.a - a).abs() > 0.03 || off > 8.0 {
                failures
                    .push(format!("B {}: painted a {a} c {col:?}, fitted {f}", l.cards[c].name));
            }
        }
    }
    // The gates: each failing alone voids the start.
    let gates: [(&str, Doctor); 8] = [
        (
            "K1 gray",
            Doctor {
                b: &|n| if n == "K1" { BPaint::Gray } else { b_way(n) },
                c: CRead::A,
                c_control: CRead::B,
                d: &d_way,
            },
        ),
        (
            "K2 absent",
            Doctor {
                b: &|n| if n == "K2" { BPaint::Absent } else { b_way(n) },
                c: CRead::A,
                c_control: CRead::B,
                d: &d_way,
            },
        ),
        (
            "L0 gray",
            Doctor {
                b: &|n| if n == "L0" { BPaint::Gray } else { b_way(n) },
                c: CRead::A,
                c_control: CRead::B,
                d: &d_way,
            },
        ),
        (
            "K3 gray",
            Doctor {
                b: &|n| if n == "K3" { BPaint::Gray } else { b_way(n) },
                c: CRead::A,
                c_control: CRead::B,
                d: &d_way,
            },
        ),
        (
            "K3 a 0.8",
            Doctor {
                b: &|n| if n == "K3" { BPaint::Veil(0.8, [128; 3]) } else { b_way(n) },
                c: CRead::A,
                c_control: CRead::B,
                d: &d_way,
            },
        ),
        (
            "K3 a 0.3",
            Doctor {
                b: &|n| if n == "K3" { BPaint::Veil(0.3, [128; 3]) } else { b_way(n) },
                c: CRead::A,
                c_control: CRead::B,
                d: &d_way,
            },
        ),
        ("control (a)", Doctor { b: &b_way, c: CRead::B, c_control: CRead::A, d: &d_way }),
        (
            "P5 dropped",
            Doctor {
                b: &b_way,
                c: CRead::B,
                c_control: CRead::B,
                d: &|n| if n == "P5" { DRead::Dropped } else { d_way(n) },
            },
        ),
    ];
    for (what, doc) in gates.iter().filter(|(w, _)| D_JUDGED || *w != "P5 dropped") {
        if !matches!(judged(doc).0, Verdict::Void(_)) {
            failures.push(format!("{what}: not void"));
        }
    }
    // Shifted pictures, and another view's picture, are refused.
    let good = Doctor { b: &b_way, c: CRead::A, c_control: CRead::B, d: &d_way };
    let pics = doctored(&l, &pred, &good);
    for k in 0..if D_JUDGED { 3 } else { 2 } {
        for s in SHIFTS {
            let mut p = pics.clone();
            p[k][1] = shifted(&p[k][1], s);
            if judge(&l, &p, &pred).0 == Verdict::Judged {
                failures.push(format!("view {k} shifted {s:?}: judged"));
            }
            if steady(&pics[k][0], &p[k][1], &l.views[k]) {
                failures.push(format!("view {k} shifted {s:?}: steady"));
            }
        }
        let mut p = pics.clone();
        p[k] = pics[(k + 1) % 3].clone();
        if judge(&l, &p, &pred).0 == Verdict::Judged {
            failures.push(format!("view {k} given view {}'s picture: judged", (k + 1) % 3));
        }
        assert!(steady(&pics[k][0], &pics[k][1], &l.views[k]), "view {k}: not steady");
    }
    // A card that reads differently in its two pictures is unsteady, and a
    // gate card so voids.
    let mut p = pics.clone();
    let b = l.of('B');
    let k1 = b.own.iter().position(|&c| l.cards[c].name == "K1").unwrap();
    for &i in &b.masks[k1] {
        put(&mut p[0][1], i, px(&pred.b_ground, i));
    }
    let (v, lines) = judge(&l, &p, &pred);
    if !matches!(v, Verdict::Void(_))
        || words(&lines).get("B K1").map(String::as_str) != Some("unsteady")
    {
        failures.push(format!("K1 unsteady: {v:?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The register, written to `item6_register.txt` in the tests' output
/// folder (B's files and D's MTRs with the game, when there is one).
#[test]
fn item6_register() {
    let l = layout();
    let game = mg_testkit::nwn_root()
        .map(|root| GameData::open(&GameInstall::new(&root, None, "en")).unwrap());
    let text = register(&l, game.as_ref());
    let to = mg_testkit::test_output().join("item6_register.txt");
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(&to, &text).unwrap();
    eprintln!("{} (sha256 {})", to.display(), hex(text.as_bytes()));
}

/// The module built and checked, no client: every model read back, the
/// TXIs and MTRs as registered, every placeable placed, the creatures'
/// models where the layout puts them; and a start's folder judged as the
/// batch judges it (doctored pictures read; a wrong place in the log, or
/// no camera part in the settings, voids it).
#[test]
fn item6_module() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let l = layout();
    let built = build(&l, "module");
    let dir = built.r.dir.clone();
    let over = dir.join("user/override");
    let file = |n: &str| std::fs::read(over.join(n)).unwrap_or_else(|_| panic!("{n}"));
    for f in std::fs::read_dir(&over).unwrap() {
        let name = f.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix(".mdl") {
            let m = Model::read(&file(&name)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_eq!(m.name.to_ascii_lowercase(), stem);
            assert!(stem.len() <= 16, "{stem}");
        }
        // (No TGA beside a DDS of ours, and nothing of the stock lava's
        // name: K1 is the game's.)
        if let Some(stem) = name.strip_suffix(".dds") {
            assert!(!over.join(format!("{stem}.tga")).exists(), "{stem}: a TGA beside its DDS");
        }
        assert!(!name.starts_with("tde01_lava01"), "{name}");
    }
    let lava = Lava::read(&built.r.game);
    for (k, (group, n)) in B_GROUPS.iter().enumerate() {
        let (rest, taken) = txi_less(&lava.txi, group);
        assert_eq!(taken.len(), *n, "L{}: {taken:?}", k + 1);
        let mut words: Vec<String> = taken
            .iter()
            .filter_map(|t| t.split_whitespace().next())
            .filter(|w| w.parse::<f32>().is_err())
            .map(str::to_ascii_lowercase)
            .collect();
        let mut want: Vec<String> = group.iter().map(|g| g.to_string()).collect();
        words.sort();
        want.sort();
        assert_eq!(words, want, "L{}", k + 1);
        assert_eq!(lines_of(&rest).len() + n, lines_of(&lava.txi).len());
        assert_eq!(file(&format!("mgi6_l{}.txi", k + 1)), rest.into_bytes());
        assert!(lava.txi.contains("\r\n"), "the TXI's line ends kept");
    }
    assert_eq!(file("mgi6_l9.txi"), b"proceduretype arturo\r\n");
    assert_eq!(file("mgi6_l0.txi"), lava.txi.as_bytes());
    assert_eq!(file("mgi6_f0.dds"), lava.floor);
    assert_eq!(file("mgi6_k2.tga"), lava.tga);
    let k3 = mg_image::read(ResType::TGA, &file("mgi6_k3.tga")).unwrap();
    let k3 = &k3.mips[0];
    assert!(k3.as_chunks::<4>().0.iter().all(|p| *p == [128; 4]), "K3: gray at alpha 128");
    assert!(!over.join("mgi6_k3.txi").exists());
    for card in D_CARDS {
        let Some(_) = d_mtr(card, true) else {
            assert!(!over.join(format!("{}.mtr", d_bitmap(card))).exists());
            continue;
        };
        let m = mg_image::mtr::Mtr::parse(&file(&format!("{}.mtr", d_bitmap(card))));
        assert_eq!(m.textures[0].as_deref(), Some(D_TEXTURE), "{card}");
        let f = |p: &str| m.float(p).map(<[f32]>::to_vec);
        let shiny = card != "P1";
        assert_eq!(f("Specularity"), shiny.then(|| vec![1.0]), "{card}");
        assert_eq!(f("Roughness"), shiny.then(|| vec![0.1]), "{card}");
        assert_eq!(f("Metallicness"), (card == "P3").then(|| vec![1.0]), "{card}");
        assert_eq!(
            f("CustomSpecularColor"),
            (card == "P4").then(|| vec![1.0, 0.0, 1.0, 1.0]),
            "{card}"
        );
        let hinted = m.renderhint == mg_image::mtr::RenderHint::NormalAndSpecMapped;
        assert_eq!(hinted, card == "P5", "{card}");
        let mapped = matches!(card, "P5" | "P6");
        assert_eq!(m.textures[1].as_deref(), mapped.then_some(D_NORMAL.0), "{card}");
        assert_eq!(m.textures[2].as_deref(), mapped.then_some(D_SPECULAR.0), "{card}");
        let dropped = mg_image::mtr::Mtr::parse(d_mtr(card, false).unwrap().as_bytes());
        assert!(dropped.params.is_empty() && dropped.renderhint == m.renderhint, "{card}");
    }
    let placed = built.r.git.root.list("Placeable List").map_or(0, <[_]>::len);
    assert_eq!(placed, 4 + l.all_markers().len());
    let creatures = built.r.git.root.list("Creature List").map_or(0, <[_]>::len);
    assert_eq!(creatures, 2);
    // The skins' weights: vertex 1 of the test square a line of spaces
    // (MX's), every vertex of the control `ba 1`.
    for (name, second) in [(C_TEST, "    "), (C_CONTROL, "    ba 1")] {
        let text = String::from_utf8(file(&format!("{name}.mdl"))).unwrap();
        let want = format!("  weights 4\n    ba 1\n{second}\n    ba 1\n    ba 1\n");
        assert!(text.contains(&want), "{name}: {text}");
    }
    // A start's folder, doctored, judged as the batch judges it.
    let pred = doctored_predictions(&l);
    let b_way = |n: &str| match n {
        "L0" | "K3" => BPaint::Veil(0.5, [128; 3]),
        "K1" | "K2" => BPaint::Picture,
        _ => BPaint::Gray,
    };
    let doc = Doctor { b: &b_way, c: CRead::A, c_control: CRead::B, d: &|_| DRead::Kept };
    let pics = doctored(&l, &pred, &doc);
    for (k, v) in VIEWS.iter().enumerate() {
        for (n, img) in pics[k].iter().enumerate() {
            common::save_png(
                img,
                &dir.join(format!("{}_{}.png", v.paper.to_ascii_lowercase(), n + 1)),
            );
        }
    }
    let mut sums = String::new();
    for (name, img) in PREDICTIONS.iter().zip([&pred.b_ground, &pred.d_kept, &pred.d_dropped]) {
        common::save_png(img, &dir.join(name));
        let _ = writeln!(sums, "{name} {}", hex(&std::fs::read(dir.join(name)).unwrap()));
    }
    std::fs::write(dir.join("register_files.txt"), &sums).unwrap();
    std::fs::create_dir_all(dir.join("user/logs")).unwrap();
    let log = |bx: f32| {
        let mut text = String::from("[x] MG_VERSION 89.8193-37\n[x] MG_READY\n");
        for (k, tag) in [C_TEST, C_CONTROL].iter().enumerate() {
            let at = c_at(tag);
            let _ = writeln!(
                text,
                "[x] MG_OBJ {tag} 1 {:.3} {:.3} 0.000 {:.2}",
                at.x, at.y, built.facings[k]
            );
        }
        for v in &VIEWS {
            let x = if v.paper == 'B' { bx } else { v.feet.x };
            let _ = writeln!(text, "[x] MG_VIEW {} {x:.3} {:.3} 0.000", v.paper, v.feet.y);
        }
        std::fs::write(dir.join("user/logs/nwclientLog1.txt"), text).unwrap();
    };
    let settings = format!("[graphics]\n{}\n[game]\n", CAMERA_SETTINGS.join("\n"));
    std::fs::write(dir.join("user/settings.tml"), &settings).unwrap();
    log(view('B').feet.x);
    let (v, lines) = judge_start(&l, &dir, built.facings);
    assert_eq!(v, Verdict::Judged, "{lines:#?}");
    assert_eq!(
        words(&lines).get(&format!("C {C_TEST}")).map(String::as_str),
        Some(CRead::A.word())
    );
    log(view('B').feet.x + 0.5);
    assert!(
        matches!(judge_start(&l, &dir, built.facings).0, Verdict::Void(_)),
        "the player elsewhere"
    );
    log(view('B').feet.x);
    std::fs::write(dir.join("user/settings.tml"), "[graphics]\n").unwrap();
    assert!(matches!(judge_start(&l, &dir, built.facings).0, Verdict::Void(_)), "the settings");
    std::fs::write(dir.join("user/settings.tml"), &settings).unwrap();
    std::fs::write(dir.join(PREDICTIONS[1]), b"changed").unwrap();
    assert!(
        matches!(judge_start(&l, &dir, built.facings).0, Verdict::Void(_)),
        "a prediction changed"
    );
}

/// Moonglow's pictures (the game's shaders, a GPU), checked against the
/// layout ([`check_moonglow`]): the views whole, B's ground, D's
/// predictions; D's decidable pixels and B's and C's predicted pixels
/// printed.
#[test]
fn item6_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let _gpu = mg_testkit::gpu::hold();
    let l = layout();
    let built = build(&l, "moonglow");
    let to = built.r.dir.clone();
    let Some(m) = moonglow(&l, &built, "moonglow", &to) else {
        eprintln!("skipped: no GPU");
        return;
    };
    let (ok, lines) = check_moonglow(&l, &m);
    let text = lines.join("\n");
    std::fs::write(to.join("moonglow.txt"), &text).unwrap();
    eprintln!("{text}\n{}", to.display());
    assert!(ok, "{text}");
}

/// The client's start (see the module's header).
#[test]
#[ignore]
fn item6_batch() {
    assert_eq!(std::env::var("MG_ITEM6_GO").as_deref(), Ok(GO), "refused, no client: MG_ITEM6_GO");
    let out = std::env::var_os("MOONGLOW_TEST_OUTPUT").map(PathBuf::from);
    assert!(
        out.as_ref().is_some_and(|o| o.is_absolute() && o.is_dir()),
        "refused: MOONGLOW_TEST_OUTPUT"
    );
    let done = mg_testkit::test_output().join("item6_start1.txt");
    assert!(!done.exists(), "refused: an earlier start is in this folder");
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    common::gpu_after_display();
    let l = layout();
    let built = build(&l, "start1");
    let dir = built.r.dir.clone();
    // The register and Moonglow's predictions, hashed, before any picture.
    let game =
        GameData::open(&GameInstall::new(mg_testkit::nwn_root().unwrap(), None, "en")).unwrap();
    std::fs::write(dir.join("register.txt"), register(&l, Some(&game))).unwrap();
    let m = moonglow(&l, &built, "start1", &dir).expect("a GPU");
    let (ok, lines) = check_moonglow(&l, &m);
    std::fs::write(dir.join("moonglow.txt"), lines.join("\n")).unwrap();
    assert!(ok, "Moonglow's side fails: no start\n{}", lines.join("\n"));
    let mut sums = String::new();
    for name in ["register.txt", "moonglow.txt"].iter().chain(&PREDICTIONS) {
        let _ = writeln!(sums, "{name} {}", hex(&std::fs::read(dir.join(name)).unwrap()));
    }
    std::fs::write(dir.join("register_files.txt"), &sums).unwrap();
    eprintln!("registered:\n{sums}");
    let r = built.r;
    let facings = built.facings;
    drop(r);
    run(&dir, &l);
    let (v, lines) = judge_start(&l, &dir, facings);
    let mut text = format!("start 1 ({}): {v:?}\n", dir.display());
    for line in &lines {
        let _ = writeln!(text, "  {line}");
    }
    std::fs::write(dir.join("verdict.txt"), &text).unwrap();
    std::fs::write(&done, &text).unwrap();
    eprint!("{text}");
}

/// A kept start judged again (`MG_ITEM6_KEPT`: the start's folder), no
/// client.
#[test]
#[ignore]
fn item6_judge() {
    let Some(kept) = std::env::var_os("MG_ITEM6_KEPT").map(PathBuf::from) else {
        panic!("MG_ITEM6_KEPT names the start's folder");
    };
    let l = layout();
    let facings = facings_of(&kept).expect("the start's module and its creatures");
    let (v, lines) = judge_start(&l, &kept, facings);
    eprintln!("{v:?}");
    for line in lines {
        eprintln!("  {line}");
    }
}

/// The creatures' facings in a kept start's module.
fn facings_of(dir: &Path) -> Option<[f32; 2]> {
    let m = mg_module::Module::open(&dir.join("user/modules/MgScene.mod")).ok()?;
    let key = *m.keys_of(ResType::GIT).next()?;
    let git = m.gff(&key)?.ok()?;
    let list = git.root.list("Creature List")?;
    let mut out = [0.0; 2];
    for (k, tag) in [C_TEST, C_CONTROL].iter().enumerate() {
        let c = list
            .iter()
            .find(|c| matches!(c.get("Tag"), Some(Value::String(s)) if s == tag.as_bytes()))?;
        let f = |l: &str| match c.get(l) {
            Some(&Value::Float(v)) => v,
            _ => 0.0,
        };
        out[k] = f("YOrientation").atan2(f("XOrientation")).to_degrees().rem_euclid(360.0);
    }
    Some(out)
}
