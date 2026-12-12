//! The client's camera, read (item 5's batch, 12 December 2026): the entry
//! view, a script's 12 m / 45 camera, close and steep script cameras, and
//! the height the camera looks at for a player of another appearance. The
//! plan is item 5's paper ("Moonglow item 5: the client camera references,
//! a plan"); its cards, candidates and limits are [`CARDS`] and the
//! constants below, registered (written and hashed) before the client ran.
//!
//! - Each card is one start of the client on a flat city area: the player
//!   invisible at (20, 20), squares of single colors ([`Marker`]) on the
//!   ground and 2 m up, two rulers beside the player ([`ruler_tris`]), and
//!   magenta squares laid out for the entry view ([`void_markers`]), by
//!   which a start whose camera order was not taken is told.
//! - Registered again after the first C0 start (the owner's "Item 5 rerun:
//!   A"): a marker counts only found whole ([`WHOLE`]), as the area's trees
//!   and buildings covered some, and none lies under the client's
//!   interface ([`GUI`]).
//! - The judge is arithmetic: each marker's middle in the client's picture
//!   (the largest patch of its color in its search box) against where each
//!   candidate camera puts it. Where a candidate puts it is painted by
//!   [`render`], a rasterizer of the scene's own triangles (with their
//!   depth), not a projected center; the self-tests paint their pictures
//!   with it too.
//! - `camera_refs_self_test` and `camera_refs_register` run without the
//!   client or a GPU. `camera_refs_batch` is the client's batch, only with
//!   `MG_CAMERA_REFS_GO` ([`GO`]); `camera_refs_judge` judges a kept batch
//!   again (`MG_CAMERA_REFS_KEPT`, the batch's output folder).

use super::batch8d::{as_refs, project};
use super::part_textures::flat_tga;
use super::readings::{INVISIBLE, Reading, enter, logged, placeables_with};
use super::*;
use std::fmt::Write as _;
use std::process::{Command, Stdio};
use std::time::Instant;

/// The word that allows the client's batch.
const GO: &str = "item-5-camera-batch";
/// The pictures' size.
pub(super) const SIZE: (u32, u32) = (1024, 768);
/// Where the player stands.
const PLAYER: Vec3 = Vec3::new(20.0, 20.0, 0.0);
/// A candidate passes where every judged marker is this near (px).
pub(super) const LIMIT: f32 = 2.0;
/// A marker is judged where the card's candidates put it this far apart (px).
const SEPARATION: f32 = 4.0;
/// The least pixels of a marker's color that make it found.
pub(super) const ENOUGH: usize = 40;
/// The least pixels a marker must have under every candidate to be laid out.
pub(super) const LAID: usize = 80;
/// The least markers found for a card to be judged.
const JUDGED_LEAST: usize = 8;
/// Two tries in a row agree within this (px): the picture is taken.
pub(super) const STEADY: f32 = 0.5;
/// A try every so often after `MG_READY`, for at most so long.
pub(super) const TRY_EVERY: Duration = Duration::from_millis(500);
const TRY_FOR: Duration = Duration::from_secs(60);
/// A search box's margin around where the candidates put a marker (px).
pub(super) const MARGIN: i32 = 6;
/// The squares' heights: on the ground (above the tiles) and up.
const GROUND_Z: f32 = 0.05;
const HEAD_Z: f32 = 2.0;
/// The rulers: 1 m west and east of the player, bands of 0.1 m from 0.5 m
/// to 3.0 m, red and blue in turn (the top one red), 0.2 m wide.
const RULERS: [[f32; 2]; 2] = [[19.0, 20.0], [21.0, 20.0]];
const RULER_BOTTOM: f32 = 0.5;
const RULER_BANDS: usize = 25;
const BAND: f32 = 0.1;
/// The focus heights the C3 and C4 cards look over, and the fit's step.
const FOCUS_FROM: f32 = 0.9;
const FOCUS_TO: f32 = 2.4;
const FOCUS_STEP: f32 = 0.01;
/// The ruler and the fit must agree within this (m).
const FOCUS_AGREE: f32 = 0.05;
/// A found marker counts for a candidate only with this part of the pixels
/// the candidate puts whole (a focus card's: the least over its focus
/// heights); less, it is covered (by the area's trees or buildings, read in
/// the first C0 start) and left out. A candidate needs [`JUDGED_LEAST`]
/// markers whole to pass.
const WHOLE: f32 = 0.9;
/// The client's interface over the picture (read in the first C0 start,
/// with some margin): the portrait and its buttons, the chat panel, the
/// compass and the quickbar. No marker's box may touch them.
pub(super) const GUI: [Rect; 4] =
    [[935, 0, 1024, 200], [0, 625, 730, 768], [0, 720, 1024, 768], [930, 625, 1024, 768]];
/// The colors of the card's markers; rulers are red and blue, the entry
/// view's markers magenta.
const COLORS: [char; 3] = ['G', 'Y', 'C'];

// ---------------------------------------------------------------------------
// The cards.

/// A camera as a script gives it, with the field of view and focus height
/// Moonglow draws it with.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cam {
    name: &'static str,
    facing: f32,
    distance: f32,
    pitch: f32,
    fov: f32,
    focus: f32,
}

const fn cam(
    name: &'static str,
    facing: f32,
    distance: f32,
    pitch: f32,
    fov: f32,
    focus: f32,
) -> Cam {
    Cam { name, facing, distance, pitch, fov, focus }
}

impl Cam {
    fn camera(&self) -> Camera {
        Camera::game(PLAYER, self.facing, self.distance, self.pitch, self.focus, self.fov)
    }

    fn at_focus(self, focus: f32) -> Cam {
        Cam { focus, ..self }
    }
}

/// The entry view as run 1 read it (2026-11-30): the rule 9 camera.
const E45: Cam = cam("E45", 90.0, 20.0, 50.0, 45.0, 1.25);

/// What a card's player looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    /// The character's own (an elf, appearance 1): no call.
    Own,
    /// `SetCreatureAppearanceType(pc, n)`.
    Row(u32),
    /// A copy of the elf's row with `HEIGHT` 2.75 (in the scratch override).
    Tall,
}

/// Where a card's markers are laid out, as fractions of the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grid {
    /// The outer ring on the ground and four 2 m up.
    Wide,
    /// A tighter grid on the ground in the lower part (close cameras).
    Feet,
}

/// How a card is judged.
#[derive(Clone, Debug, PartialEq)]
enum How {
    /// The one candidate whose every judged marker is within [`LIMIT`].
    Cameras(Vec<Cam>),
    /// The focus height fitted with the rest of the camera `at`'s, and read
    /// on the rulers; the bands it is judged by: K and the card's "follows".
    Focus { at: Cam, follows: Option<(f32, f32)> },
}

#[derive(Clone, Debug)]
struct Card {
    name: &'static str,
    /// The script's camera (facing, distance, pitch); (90, 12, 45) is given
    /// at once, any other a second after entry ([`enter`]).
    order: (f32, f32, f32),
    look: Look,
    grid: Grid,
    how: How,
}

/// Band K: the focus unchanged (m).
const K: (f32, f32) = (1.20, 1.30);

fn cards() -> Vec<Card> {
    let x = |d: f32, p: f32| cam("X", 90.0, d, p, 45.0, 1.25);
    let r = |d: f32, p: f32| cam("R", 90.0, 0.92 * d, p - 1.0, 48.0, 1.25);
    let focus = |name, look, follows| Card {
        name,
        order: (90.0, 6.0, 60.0),
        look,
        grid: Grid::Wide,
        how: How::Focus { at: x(6.0, 60.0), follows },
    };
    vec![
        Card {
            name: "c0",
            order: (90.0, 12.0, 45.0),
            look: Look::Own,
            grid: Grid::Wide,
            how: How::Cameras(vec![
                E45,
                cam("E48", 90.0, 19.0, 50.0, 48.0, 1.25),
                cam("T", 90.0, 12.0, 45.0, 45.0, 1.25),
            ]),
        },
        Card {
            name: "c1",
            order: (0.0, 12.0, 45.0),
            look: Look::Own,
            grid: Grid::Wide,
            how: How::Cameras(vec![
                cam("X", 0.0, 12.0, 45.0, 45.0, 1.25),
                cam("F", 0.0, 11.0, 44.0, 48.0, 1.25),
            ]),
        },
        Card {
            name: "c2a",
            order: (90.0, 3.0, 80.0),
            look: Look::Own,
            grid: Grid::Feet,
            how: How::Cameras(vec![
                x(3.0, 80.0),
                r(3.0, 80.0),
                cam("H", 90.0, 2.6, 82.0, 48.0, 1.4),
            ]),
        },
        Card {
            name: "c2b",
            order: (90.0, 5.5, 84.0),
            look: Look::Own,
            grid: Grid::Feet,
            how: How::Cameras(vec![x(5.5, 84.0), r(5.5, 84.0)]),
        },
        Card {
            name: "c2c",
            order: (90.0, 25.0, 10.0),
            look: Look::Own,
            grid: Grid::Wide,
            how: How::Cameras(vec![x(25.0, 10.0), r(25.0, 10.0)]),
        },
        focus("c3e", Look::Own, None),
        focus("c3h", Look::Row(6), Some((1.40, 1.55))),
        focus("c3d", Look::Row(0), Some((0.95, 1.05))),
        focus("c3o", Look::Row(5), Some((1.65, 1.80))),
        focus("c4", Look::Tall, Some((2.20, 2.30))),
    ]
}

impl Card {
    /// The cameras the layout must suit: the candidates, or the focus
    /// heights looked over.
    fn layout_cams(&self) -> Vec<Cam> {
        match &self.how {
            How::Cameras(c) => c.clone(),
            How::Focus { at, .. } => focus_steps(0.05).map(|f| at.at_focus(f)).collect(),
        }
    }

    /// Whether rule 9's void markers are in its scene.
    fn voidable(&self) -> bool {
        self.name != "c0"
    }
}

fn focus_steps(step: f32) -> impl Iterator<Item = f32> {
    let n = ((FOCUS_TO - FOCUS_FROM) / step).round() as usize;
    (0..=n).map(move |i| FOCUS_FROM + i as f32 * step)
}

// ---------------------------------------------------------------------------
// The scene's geometry and the rasterizer.

/// A horizontal square of one color, double-sided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Marker {
    pub(super) at: Vec3,
    pub(super) side: f32,
    pub(super) color: char,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Tri {
    pub(super) v: [Vec3; 3],
    /// The marker's index, or [`NOT_A_MARKER`].
    pub(super) id: u16,
    pub(super) color: char,
}

pub(super) const NOT_A_MARKER: u16 = u16::MAX;

pub(super) fn square_tris(m: &Marker, id: u16) -> [Tri; 2] {
    let h = m.side / 2.0;
    let c = |dx: f32, dy: f32| m.at + Vec3::new(dx, dy, 0.0);
    let [a, b, d, e] = [c(-h, -h), c(h, -h), c(h, h), c(-h, h)];
    [Tri { v: [a, b, d], id, color: m.color }, Tri { v: [a, d, e], id, color: m.color }]
}

fn band_color(k: usize) -> char {
    if k.is_multiple_of(2) { 'R' } else { 'B' }
}

/// The rulers' triangles: each band two upright strips crossed (so that a
/// turned placeable shows one face on).
fn ruler_tris() -> Vec<Tri> {
    let mut out = Vec::new();
    for [x, y] in RULERS {
        for k in 0..RULER_BANDS {
            let (z0, z1) = (RULER_BOTTOM + k as f32 * BAND, RULER_BOTTOM + (k + 1) as f32 * BAND);
            let color = band_color(k);
            for (dx, dy) in [(0.1, 0.0), (0.0, 0.1)] {
                let p = |s: f32, z: f32| Vec3::new(x + s * dx, y + s * dy, z);
                let [a, b, c, d] = [p(-1.0, z0), p(1.0, z0), p(1.0, z1), p(-1.0, z1)];
                out.push(Tri { v: [a, b, c], id: NOT_A_MARKER, color });
                out.push(Tri { v: [a, c, d], id: NOT_A_MARKER, color });
            }
        }
    }
    out
}

/// What a camera sees of some triangles: each pixel's marker and color.
struct Frame {
    ids: Vec<u16>,
    colors: Vec<char>,
}

/// A triangle on the screen: its corners (px) and depths, or `None` where a
/// corner is behind the eye.
pub(super) fn on_screen(vp: &Mat4, t: &Tri) -> Option<[[f32; 3]; 3]> {
    let mut out = [[0.0; 3]; 3];
    for (o, v) in out.iter_mut().zip(t.v) {
        let c = *vp * v.extend(1.0);
        if c.w < 0.1 {
            return None;
        }
        let n = c.truncate() / c.w;
        *o = [(n.x * 0.5 + 0.5) * SIZE.0 as f32, (0.5 - n.y * 0.5) * SIZE.1 as f32, n.z];
    }
    Some(out)
}

/// Each pixel (by its center) a triangle covers, with its depth.
pub(super) fn cover(s: [[f32; 3]; 3], mut each: impl FnMut(usize, f32)) {
    let edge = |a: [f32; 3], b: [f32; 3], x: f32, y: f32| {
        (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
    };
    let area = edge(s[0], s[1], s[2][0], s[2][1]);
    if area.abs() < 1e-6 {
        return;
    }
    let lo = |i: usize, n: u32| {
        s.iter().map(|p| p[i]).fold(f32::MAX, f32::min).floor().clamp(0.0, n as f32) as u32
    };
    let hi = |i: usize, n: u32| {
        s.iter().map(|p| p[i]).fold(f32::MIN, f32::max).ceil().clamp(0.0, n as f32) as u32
    };
    for y in lo(1, SIZE.1)..hi(1, SIZE.1) {
        for x in lo(0, SIZE.0)..hi(0, SIZE.0) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = edge(s[1], s[2], px, py) / area;
            let w1 = edge(s[2], s[0], px, py) / area;
            let w2 = edge(s[0], s[1], px, py) / area;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                let z = w0 * s[0][2] + w1 * s[1][2] + w2 * s[2][2];
                each(y as usize * SIZE.0 as usize + x as usize, z);
            }
        }
    }
}

fn view_projection(c: &Cam) -> Mat4 {
    let camera = c.camera();
    camera.projection(SIZE.0 as f32 / SIZE.1 as f32) * camera.view()
}

/// The scene's triangles seen by a camera, the nearest kept.
fn render(tris: &[Tri], c: &Cam) -> Frame {
    let vp = view_projection(c);
    let n = (SIZE.0 * SIZE.1) as usize;
    let (mut ids, mut colors, mut depth) = (vec![NOT_A_MARKER; n], vec![' '; n], vec![f32::MAX; n]);
    for t in tris {
        if let Some(s) = on_screen(&vp, t) {
            cover(s, |i, z| {
                if z < depth[i] {
                    depth[i] = z;
                    ids[i] = t.id;
                    colors[i] = t.color;
                }
            });
        }
    }
    Frame { ids, colors }
}

/// A marker's pixels alone (nothing in front of it): how many, and their
/// box.
fn alone(m: &Marker, c: &Cam) -> (usize, Rect) {
    let (n, b, _) = alone_middle(m, c);
    (n, b)
}

/// [`alone`], with the pixels' middle.
fn alone_middle(m: &Marker, c: &Cam) -> (usize, Rect, [f32; 2]) {
    let vp = view_projection(c);
    let (mut n, mut b, mut sum) = (0, [i32::MAX, i32::MAX, i32::MIN, i32::MIN], [0f64; 2]);
    for t in square_tris(m, 0) {
        if let Some(s) = on_screen(&vp, &t) {
            cover(s, |i, _| {
                n += 1;
                let (x, y) = ((i % SIZE.0 as usize) as i32, (i / SIZE.0 as usize) as i32);
                b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
                sum = [sum[0] + x as f64 + 0.5, sum[1] + y as f64 + 0.5];
            });
        }
    }
    let k = n.max(1) as f64;
    (n, b, [(sum[0] / k) as f32, (sum[1] / k) as f32])
}

/// Each marker's pixels in a frame: how many and their middle.
fn middles(f: &Frame, markers: usize) -> Vec<(usize, [f32; 2])> {
    let mut acc = vec![(0usize, [0f64; 2]); markers];
    for (i, &id) in f.ids.iter().enumerate() {
        if let Some(a) = acc.get_mut(id as usize) {
            a.0 += 1;
            a.1[0] += (i % SIZE.0 as usize) as f64 + 0.5;
            a.1[1] += (i / SIZE.0 as usize) as f64 + 0.5;
        }
    }
    acc.into_iter()
        .map(|(n, s)| (n, [(s[0] / n.max(1) as f64) as f32, (s[1] / n.max(1) as f64) as f32]))
        .collect()
}

/// The picture a frame paints: its colors on gray.
fn paint(f: &Frame) -> Rgba {
    let mut img = Rgba::new(SIZE.0, SIZE.1);
    for (i, c) in f.colors.iter().enumerate() {
        let rgb = rgb_of(*c).unwrap_or([110, 110, 110]);
        img.data[i * 4..i * 4 + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }
    img
}

pub(super) fn rgb_of(c: char) -> Option<[u8; 3]> {
    Some(match c {
        'R' => [255, 0, 0],
        'G' => [0, 255, 0],
        'B' => [0, 0, 255],
        'Y' => [255, 255, 0],
        'C' => [0, 255, 255],
        'M' => [255, 0, 255],
        _ => return None,
    })
}

/// Whether a pixel is of a color: its high channels 150 or more, its low
/// ones 90 or less.
pub(super) fn is(p: [u8; 4], color: char) -> bool {
    let Some(want) = rgb_of(color) else { return false };
    (0..3).all(|i| if want[i] == 255 { p[i] >= 150 } else { p[i] <= 90 })
}

// ---------------------------------------------------------------------------
// The layout.

/// Pixels, left and top inclusive, right and bottom not.
pub(super) type Rect = [i32; 4];

pub(super) fn overlap(a: Rect, b: Rect) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

fn union(a: Rect, b: Rect) -> Rect {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

pub(super) fn inside(r: Rect, by: i32) -> bool {
    r[0] >= by && r[1] >= by && r[2] <= SIZE.0 as i32 - by && r[3] <= SIZE.1 as i32 - by
}

/// The point at height `z` a pixel of the camera's picture sees.
fn unproject(c: &Cam, sx: f32, sy: f32, z: f32) -> Option<Vec3> {
    let inv = view_projection(c).inverse();
    let (nx, ny) = (sx / SIZE.0 as f32 * 2.0 - 1.0, 1.0 - sy / SIZE.1 as f32 * 2.0);
    let a = inv.project_point3(Vec3::new(nx, ny, 0.0));
    let b = inv.project_point3(Vec3::new(nx, ny, 1.0));
    let t = (z - a.z) / (b.z - a.z);
    (t > 0.0 && t.is_finite()).then(|| a + (b - a) * t)
}

pub(super) fn round_to(v: f32, step: f32) -> f32 {
    (v / step).round() * step
}

/// Squares where a camera's picture puts them: at each fraction of the
/// picture, on the plane `z`, rounded to 5 cm, in the area (2 to 38 m), a
/// side growing with the distance.
fn squares(c: &Cam, at: &[[f32; 2]], z: f32, color: char) -> Vec<Marker> {
    let eye = c.camera().eye;
    at.iter()
        .filter_map(|[fx, fy]| unproject(c, fx * SIZE.0 as f32, fy * SIZE.1 as f32, z))
        .map(|p| Vec3::new(round_to(p.x, 0.05), round_to(p.y, 0.05), z))
        .filter(|p| (2.0..=38.0).contains(&p.x) && (2.0..=38.0).contains(&p.y))
        .map(|p| Marker {
            at: p,
            side: round_to((0.03 * eye.distance(p)).clamp(0.25, 1.2), 0.05),
            color,
        })
        .collect()
}

/// The ground's grid: 7 columns of 6 rows, but the middle (the rulers').
fn wide_ground() -> Vec<[f32; 2]> {
    let mut v = Vec::new();
    for fy in [0.08, 0.24, 0.4, 0.6, 0.76, 0.92] {
        for fx in [0.06, 0.2, 0.35, 0.5, 0.65, 0.8, 0.94] {
            if !((0.35..=0.65).contains(&fx) && (0.3..=0.7).contains(&fy)) {
                v.push([fx, fy]);
            }
        }
    }
    v
}

/// The grid 2 m up.
fn wide_up() -> Vec<[f32; 2]> {
    let mut v = Vec::new();
    for fy in [0.14, 0.34, 0.54] {
        for fx in [0.12, 0.28, 0.72, 0.88] {
            v.push([fx, fy]);
        }
    }
    v
}

fn feet_ground() -> Vec<[f32; 2]> {
    let mut v = Vec::new();
    for fy in [0.6, 0.7, 0.8, 0.9] {
        for fx in [0.08, 0.22, 0.36, 0.5, 0.64, 0.78, 0.92] {
            v.push([fx, fy]);
        }
    }
    v
}

/// The entry view's markers (rule 9): magenta, on the ground of the entry
/// view's outer ring.
fn void_markers() -> Vec<Marker> {
    squares(&E45, &wide_ground(), GROUND_Z, 'M')
}

/// A card's scene: its markers (judged), the void markers kept (those the
/// entry view sees whole), the search boxes of both, and every triangle.
#[derive(Clone, Debug)]
struct Layout {
    markers: Vec<Marker>,
    boxes: Vec<Rect>,
    voids: Vec<Marker>,
    void_boxes: Vec<Rect>,
    /// Each marker's least pixels whole ([`WHOLE`]) under the layout's cameras.
    least: Vec<usize>,
    /// What was dropped and why, for the register.
    dropped: Vec<String>,
}

impl Layout {
    /// All the scene's triangles: the markers first (ids 0..), then the
    /// void markers (ids after), then the rulers.
    fn tris(&self) -> Vec<Tri> {
        let all = self.markers.iter().chain(&self.voids);
        let mut t: Vec<Tri> = all.enumerate().flat_map(|(i, m)| square_tris(m, i as u16)).collect();
        t.extend(ruler_tris());
        t
    }

    fn count(&self) -> usize {
        self.markers.len() + self.voids.len()
    }

    /// What a camera sees of each marker and void marker in the whole
    /// scene (each covered by what is in front of it).
    fn rendered(&self, c: &Cam) -> Vec<(usize, [f32; 2])> {
        middles(&render(&self.tris(), c), self.count())
    }

    /// Where a camera puts each marker and void marker (their middles):
    /// each alone, as the layout keeps only markers nothing covers under
    /// its cameras.
    fn expect(&self, c: &Cam) -> Vec<(usize, [f32; 2])> {
        self.markers
            .iter()
            .chain(&self.voids)
            .map(|m| {
                let (n, _, at) = alone_middle(m, c);
                (n, at)
            })
            .collect()
    }
}

/// A card's layout: candidates' markers in the card's grid, those each
/// camera sees whole and well, apart by [`SEPARATION`] between candidates,
/// colored so that boxes of one color do not overlap.
fn layout(card: &Card) -> Layout {
    let cams = card.layout_cams();
    // Laid out from each candidate's picture (a focus card's from its
    // camera at 1.25 m), the ones within 0.3 m of one laid before left out.
    let from = match &card.how {
        How::Cameras(c) => c.clone(),
        How::Focus { at, .. } => vec![*at],
    };
    let mut wanted: Vec<Marker> = Vec::new();
    for c in &from {
        let mut m = match card.grid {
            Grid::Wide => {
                let mut m = squares(c, &wide_ground(), GROUND_Z, ' ');
                m.extend(squares(c, &wide_up(), HEAD_Z, ' '));
                m
            }
            Grid::Feet => squares(c, &feet_ground(), GROUND_Z, ' '),
        };
        m.retain(|n| wanted.iter().all(|w| w.at.distance(n.at) > 0.3));
        wanted.extend(m);
    }
    let first = from[0];
    let must_see = |c: &Cam| matches!(card.how, How::Focus { .. }) || *c == first;
    let voids = if card.voidable() { void_markers() } else { Vec::new() };
    let mut dropped = Vec::new();
    // Every triangle, the wanted markers' among them (their ids first).
    let scene = Layout {
        markers: wanted.clone(),
        boxes: Vec::new(),
        voids: voids.clone(),
        void_boxes: Vec::new(),
        least: Vec::new(),
        dropped: Vec::new(),
    };
    let frames: Vec<Vec<(usize, [f32; 2])>> = cams.iter().map(|c| scene.rendered(c)).collect();
    let mut keep = Vec::new();
    let mut boxes: Vec<Rect> = Vec::new();
    let mut least = Vec::new();
    for (i, m) in wanted.iter_mut().enumerate() {
        let mut b: Option<Rect> = None;
        let mut why = None;
        // Each camera sees it whole and well, or (a candidate but the
        // first) not at all.
        let mut sees = Vec::new();
        let mut fewest = usize::MAX;
        for (c, f) in cams.iter().zip(&frames) {
            let (n, r) = alone(m, c);
            sees.push(n > 0);
            if n == 0 && !must_see(c) {
                continue;
            }
            fewest = fewest.min(n);
            if n < LAID || !inside(r, 4) {
                why = Some(format!("{} px under {} {:.2}", n, c.name, c.focus));
            } else if f[i].0 != n {
                why = Some(format!("covered under {} {:.2}", c.name, c.focus));
            }
            b = Some(b.map_or(r, |b| union(b, r)));
        }
        if let (None, How::Cameras(_)) = (&why, &card.how) {
            for (a, fa) in frames.iter().enumerate() {
                for (fb, sb) in frames[a + 1..].iter().zip(&sees[a + 1..]) {
                    if !(sees[a] && *sb) {
                        continue;
                    }
                    let d = far(fa[i].1, fb[i].1);
                    if d < SEPARATION {
                        why = Some(format!("candidates {d:.1} px apart"));
                    }
                }
            }
        }
        if let Some(why) = why {
            dropped.push(format!("({:.2}, {:.2}, {:.2}): {why}", m.at.x, m.at.y, m.at.z));
            continue;
        }
        let [l, t, r, bt] = b.unwrap();
        let b = [l - MARGIN, t - MARGIN, r + MARGIN, bt + MARGIN];
        if GUI.iter().any(|g| overlap(*g, b)) {
            dropped.push(format!("({:.2}, {:.2}): under the interface", m.at.x, m.at.y));
            continue;
        }
        let free = COLORS.iter().find(|&&c| {
            keep.iter()
                .zip(&boxes)
                .all(|(k, kb): (&Marker, &Rect)| k.color != c || !overlap(*kb, b))
        });
        match free {
            Some(&c) => {
                m.color = c;
                keep.push(*m);
                boxes.push(b);
                least.push(fewest);
            }
            None => dropped.push(format!("({:.2}, {:.2}): no color free", m.at.x, m.at.y)),
        }
    }
    // The void markers the entry view sees whole in this scene, and their
    // boxes (the entry view's alone).
    let mut kept_voids = Vec::new();
    let mut void_boxes = Vec::new();
    if card.voidable() {
        let with = Layout {
            markers: keep.clone(),
            boxes: Vec::new(),
            voids: voids.clone(),
            void_boxes: Vec::new(),
            least: Vec::new(),
            dropped: Vec::new(),
        };
        let seen = with.rendered(&E45);
        for (j, v) in voids.iter().enumerate() {
            let (n, r) = alone(v, &E45);
            let b = [r[0] - MARGIN, r[1] - MARGIN, r[2] + MARGIN, r[3] + MARGIN];
            let free = !GUI.iter().any(|g| overlap(*g, b));
            if n >= LAID && inside(r, 4) && seen[keep.len() + j].0 == n && free {
                kept_voids.push(*v);
                void_boxes.push(b);
            } else {
                dropped.push(format!(
                    "void ({:.2}, {:.2}): not whole in the entry view, or under the interface",
                    v.at.x, v.at.y
                ));
            }
        }
    }
    Layout { markers: keep, boxes, voids: kept_voids, void_boxes, least, dropped }
}

// ---------------------------------------------------------------------------
// The judge.

pub(super) fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The largest patch (8-connected) of a color in a box: how many pixels and
/// their middle.
pub(super) fn patch(img: &Rgba, b: Rect, color: char) -> (usize, [f32; 2]) {
    let [l, t, r, bt] =
        [b[0].max(0), b[1].max(0), b[2].min(SIZE.0 as i32), b[3].min(SIZE.1 as i32)];
    if l >= r || t >= bt {
        return (0, [0.0; 2]);
    }
    let (w, h) = ((r - l) as usize, (bt - t) as usize);
    let of = |x: usize, y: usize| is(img.pixel(l as u32 + x as u32, t as u32 + y as u32), color);
    let mut seen = vec![false; w * h];
    let mut best = (0usize, [0f64; 2]);
    for start in 0..w * h {
        if seen[start] || !of(start % w, start / w) {
            continue;
        }
        seen[start] = true;
        let (mut stack, mut n, mut sum) = (vec![start], 0usize, [0f64; 2]);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            n += 1;
            sum[0] += (l as usize + x) as f64 + 0.5;
            sum[1] += (t as usize + y) as f64 + 0.5;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let j = ny as usize * w + nx as usize;
                    if !seen[j] && of(nx as usize, ny as usize) {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        if n > best.0 {
            best = (n, sum);
        }
    }
    let n = best.0.max(1) as f64;
    (best.0, [(best.1[0] / n) as f32, (best.1[1] / n) as f32])
}

/// Each marker's (and void marker's) middle in a picture, where found.
#[derive(Clone, Debug, PartialEq)]
struct Found {
    markers: Vec<Option<[f32; 2]>>,
    voids: Vec<Option<[f32; 2]>>,
    /// The pixels of each (0 where not found).
    counts: Vec<usize>,
    void_counts: Vec<usize>,
}

/// Each marker's middle where found ([`ENOUGH`]), and its pixels.
fn find_in(img: &Rgba, l: &Layout) -> Found {
    let one = |m: &Marker, b: &Rect| {
        let (n, at) = patch(img, *b, m.color);
        if n >= ENOUGH { (Some(at), n) } else { (None, 0) }
    };
    let (markers, counts) = l.markers.iter().zip(&l.boxes).map(|(m, b)| one(m, b)).unzip();
    let (voids, void_counts) = l.voids.iter().zip(&l.void_boxes).map(|(m, b)| one(m, b)).unzip();
    Found { markers, voids, counts, void_counts }
}

/// The found ones whole by a camera's count ([`WHOLE`] of `expect`'s; one the
/// camera puts none of stays, infinitely far), and the covered ones' lines.
fn whole(
    found: &[Option<[f32; 2]>],
    counts: &[usize],
    expect: &[(usize, [f32; 2])],
) -> (Vec<Option<[f32; 2]>>, Vec<String>) {
    let mut covered = Vec::new();
    let kept = found
        .iter()
        .zip(counts)
        .zip(expect)
        .enumerate()
        .map(|(i, ((f, n), e))| {
            let f = (*f)?;
            if e.0 > 0 && (*n as f32) < WHOLE * e.0 as f32 {
                covered.push(format!("{i}: {n} of {} px", e.0));
                return None;
            }
            Some(f)
        })
        .collect();
    (kept, covered)
}

impl Found {
    /// The markers whole by the least any of the layout's cameras puts
    /// whole (a focus card's: over its focus heights).
    fn whole_least(&self, l: &Layout) -> (Found, Vec<String>) {
        let least: Vec<(usize, [f32; 2])> = l.least.iter().map(|&n| (n, [0.0; 2])).collect();
        let (markers, covered) = whole(&self.markers, &self.counts, &least);
        (Found { markers, ..self.clone() }, covered)
    }
}

impl Found {
    fn found(&self) -> usize {
        self.markers.iter().chain(&self.voids).flatten().count()
    }

    /// Two tries alike: the same markers found, each within [`STEADY`].
    fn steady_with(&self, other: &Found) -> bool {
        let same = |a: &[Option<[f32; 2]>], b: &[Option<[f32; 2]>]| {
            a.iter().zip(b).all(|(a, b)| match (a, b) {
                (Some(a), Some(b)) => far(*a, *b) <= STEADY,
                (None, None) => true,
                _ => false,
            })
        };
        self.found() >= JUDGED_LEAST
            && same(&self.markers, &other.markers)
            && same(&self.voids, &other.voids)
    }
}

/// The worst and mean distance of the found markers from a camera's
/// middles, and how many were compared.
/// A marker found where the camera puts none is infinitely far.
fn misfit(found: &[Option<[f32; 2]>], expect: &[(usize, [f32; 2])]) -> (f32, f32, usize) {
    let d: Vec<f32> = found
        .iter()
        .zip(expect)
        .filter_map(|(f, e)| f.map(|f| if e.0 == 0 { f32::INFINITY } else { far(f, e.1) }))
        .collect();
    let worst = d.iter().copied().fold(0.0, f32::max);
    (worst, d.iter().sum::<f32>() / d.len().max(1) as f32, d.len())
}

/// A card's verdict.
#[derive(Clone, Debug, PartialEq)]
enum Verdict {
    /// Exactly one candidate passed, or the focus is in one band.
    Decided(String),
    Undecided(String),
    Void(String),
}

impl Verdict {
    fn word(&self) -> String {
        match self {
            Verdict::Decided(w) => w.clone(),
            Verdict::Undecided(_) => "UNDECIDED".into(),
            Verdict::Void(_) => "VOID".into(),
        }
    }
}

/// Whether the picture is the entry view's (rule 9): enough void markers
/// found, all within [`LIMIT`] of where the entry view puts them.
fn entry_view(found: &Found, l: &Layout) -> Option<String> {
    let expect = l.expect(&E45);
    let expect = &expect[l.markers.len()..];
    let (voids, _) = whole(&found.voids, &found.void_counts, expect);
    let (worst, mean, n) = misfit(&voids, expect);
    (n >= JUDGED_LEAST && worst <= LIMIT).then(|| {
        format!("the entry view's camera: {n} void markers, worst {worst:.2}, mean {mean:.2} px")
    })
}

/// The ruler's reading of the focus: the height at the picture's middle row
/// on each ruler (m), where read.
fn rulers(img: &Rgba, at: &Cam) -> Vec<Option<f32>> {
    RULERS.iter().map(|&[x, y]| ruler(img, at, x, y)).collect()
}

fn ruler(img: &Rgba, at: &Cam, x: f32, y: f32) -> Option<f32> {
    let (cx, _) = project(&at.camera(), Vec3::new(x, y, 1.5), SIZE.0, SIZE.1);
    let cx = cx.round() as i32;
    let class = |row: i32| {
        // The ruler's pixels in the row, but its middle 7 (where the
        // crossed strip seen edge on is).
        let xs: Vec<(i32, [u8; 4])> = (cx - 30..=cx + 30)
            .filter(|&x| x >= 0 && x < SIZE.0 as i32)
            .map(|x| (x, img.pixel(x as u32, row as u32)))
            .filter(|(_, p)| is(*p, 'R') || is(*p, 'B'))
            .collect();
        let (Some(lo), Some(hi)) = (xs.first(), xs.last()) else { return None };
        let middle = (lo.0 + hi.0) / 2;
        let (mut r, mut b) = (0, 0);
        for (x, p) in &xs {
            if (x - middle).abs() > 3 {
                r += usize::from(is(*p, 'R'));
                b += usize::from(is(*p, 'B'));
            }
        }
        if r >= 4 && r > b {
            Some('R')
        } else if b >= 4 && b > r {
            Some('B')
        } else {
            None
        }
    };
    let rows: Vec<Option<char>> = (0..SIZE.1 as i32).map(class).collect();
    let mid = SIZE.1 as usize / 2;
    rows[mid]?;
    // The ruler's run of rows through the middle (gaps of up to 2 rows
    // bridged), and its band edges from the top.
    let bridged = |i: usize, step: i32| {
        (1..=3).any(|k| rows.get((i as i32 + step * k) as usize).is_some_and(Option::is_some))
    };
    let mut top = mid;
    while top > 0 && (rows[top - 1].is_some() || bridged(top - 1, -1)) {
        top -= 1;
    }
    while rows[top].is_none() {
        top += 1;
    }
    let mut bottom = mid;
    while bottom + 1 < rows.len() && (rows[bottom + 1].is_some() || bridged(bottom + 1, 1)) {
        bottom += 1;
    }
    while rows[bottom].is_none() {
        bottom -= 1;
    }
    let mut edges = vec![top as f32];
    let mut colors = vec![rows[top].unwrap()];
    for (i, row) in rows.iter().enumerate().take(bottom + 1).skip(top + 1) {
        if let Some(c) = *row
            && c != *colors.last().unwrap()
        {
            edges.push(i as f32);
            colors.push(c);
        }
    }
    edges.push(bottom as f32 + 1.0);
    // The whole ruler, its top band red.
    if colors.len() != RULER_BANDS || colors[0] != band_color(RULER_BANDS - 1) {
        return None;
    }
    let row = mid as f32;
    let k = edges.windows(2).position(|w| w[0] <= row && row < w[1])?;
    let frac = (row - edges[k]) / (edges[k + 1] - edges[k]);
    Some(RULER_BOTTOM + RULER_BANDS as f32 * BAND - BAND * (k as f32 + frac))
}

/// The focus height whose camera puts the found markers nearest (least
/// squares), over [`FOCUS_FROM`] to [`FOCUS_TO`] by [`FOCUS_STEP`]: the
/// height, the worst and mean distance there.
fn fit_focus(found: &Found, l: &Layout, at: &Cam) -> (f32, f32, f32) {
    let score = |f: f32| {
        let e = l.expect(&at.at_focus(f));
        let d: Vec<f32> =
            found.markers.iter().zip(&e).filter_map(|(m, e)| m.map(|m| far(m, e.1))).collect();
        (
            d.iter().map(|d| d * d).sum::<f32>(),
            d.iter().copied().fold(0.0, f32::max),
            d.iter().sum::<f32>() / d.len().max(1) as f32,
        )
    };
    // Coarse, then fine around the best.
    let coarse =
        focus_steps(0.05).map(|f| (f, score(f).0)).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    let n = (0.1 / FOCUS_STEP).round() as i32;
    let best = (-n..=n)
        .map(|i| coarse + i as f32 * FOCUS_STEP)
        .filter(|f| (FOCUS_FROM - 1e-4..=FOCUS_TO + 1e-4).contains(f))
        .map(|f| (f, score(f)))
        .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
        .unwrap();
    (round_to(best.0, FOCUS_STEP), best.1.1, best.1.2)
}

fn band_of(f: f32, follows: Option<(f32, f32)>) -> Option<&'static str> {
    let within = |(lo, hi): (f32, f32)| f >= lo - 1e-4 && f <= hi + 1e-4;
    if within(K) {
        Some("K")
    } else if follows.is_some_and(within) {
        Some("FOLLOWS")
    } else {
        None
    }
}

/// A picture judged by a card: the verdict and the lines that show it.
fn judge(card: &Card, l: &Layout, img: &Rgba) -> (Verdict, Vec<String>) {
    let found = find_in(img, l);
    let mut lines = vec![format!(
        "markers found {} of {}, void markers {} of {}",
        found.markers.iter().flatten().count(),
        l.markers.len(),
        found.voids.iter().flatten().count(),
        l.voids.len()
    )];
    if card.voidable()
        && let Some(why) = entry_view(&found, l)
    {
        return (Verdict::Void(why), lines);
    }
    let n = found.markers.iter().flatten().count();
    if n < JUDGED_LEAST {
        return (Verdict::Void(format!("{n} markers found, under {JUDGED_LEAST}")), lines);
    }
    match &card.how {
        How::Cameras(cams) => {
            let mut passed = Vec::new();
            for c in cams {
                let e = l.expect(c);
                let (kept, covered) = whole(&found.markers, &found.counts, &e);
                let (worst, mean, n) = misfit(&kept, &e);
                let pass = n >= JUDGED_LEAST && worst <= LIMIT;
                lines.push(format!(
                    "{}: worst {worst:.2} px, mean {mean:.2} px over {n}: {}{}",
                    c.name,
                    if pass { "PASSES" } else { "fails" },
                    if covered.is_empty() {
                        String::new()
                    } else {
                        format!(" (covered by its count, left out: {})", covered.join(", "))
                    }
                ));
                if pass {
                    passed.push(c.name);
                }
            }
            match passed[..] {
                [one] => (Verdict::Decided(one.into()), lines),
                [] => (Verdict::Undecided("none passes".into()), lines),
                _ => (
                    Verdict::Undecided(format!("{} pass (a design fault)", passed.join(", "))),
                    lines,
                ),
            }
        }
        How::Focus { at, follows } => {
            let (found, covered) = found.whole_least(l);
            if !covered.is_empty() {
                lines.push(format!("covered, left out: {}", covered.join(", ")));
            }
            if found.markers.iter().flatten().count() < JUDGED_LEAST {
                return (Verdict::Void("under 8 markers whole".into()), lines);
            }
            let (f, worst, mean) = fit_focus(&found, l, at);
            let read = rulers(img, at);
            lines.push(format!("fit: focus {f:.2} m, worst {worst:.2} px, mean {mean:.2} px"));
            lines.push(format!(
                "rulers (west, east): {}",
                read.iter()
                    .map(|r| r.map_or("unread".into(), |r| format!("{r:.3} m")))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            let read: Vec<f32> = read.into_iter().flatten().collect();
            if read.is_empty() {
                return (Verdict::Undecided("no ruler read".into()), lines);
            }
            let ruler = read.iter().sum::<f32>() / read.len() as f32;
            let (bf, br) = (band_of(f, *follows), band_of(ruler, *follows));
            lines.push(format!("bands: fit {bf:?}, rulers {br:?} ({ruler:.3} m)"));
            if worst > LIMIT {
                return (Verdict::Undecided(format!("the fit's worst {worst:.2} px")), lines);
            }
            if (f - ruler).abs() > FOCUS_AGREE {
                return (
                    Verdict::Undecided(format!("fit {f:.2} and rulers {ruler:.3} disagree")),
                    lines,
                );
            }
            match (bf, br) {
                (Some(a), Some(b)) if a == b => (Verdict::Decided(a.into()), lines),
                _ => (Verdict::Undecided(format!("fit {f:.2} m, rulers {ruler:.3} m")), lines),
            }
        }
    }
}

/// Rule 7's lead for an undecided card: the camera, from each candidate,
/// moved a step at a time (distance 0.05 m, pitch 0.1, field of view 0.1,
/// focus 0.02 m) while the found markers come nearer. Printed only.
fn free_fit(found: &Found, l: &Layout, from: &Cam) -> String {
    let rms = |c: &Cam| {
        let e = l.expect(c);
        let d: Vec<f32> =
            found.markers.iter().zip(&e).filter_map(|(m, e)| m.map(|m| far(m, e.1))).collect();
        (
            (d.iter().map(|d| d * d).sum::<f32>() / d.len().max(1) as f32).sqrt(),
            d.iter().copied().fold(0.0, f32::max),
        )
    };
    let mut c = *from;
    let mut best = rms(&c);
    for _ in 0..200 {
        let mut moved = false;
        for (i, step) in [0.05f32, 0.1, 0.1, 0.02].into_iter().enumerate() {
            for s in [step, -step] {
                let mut t = c;
                match i {
                    0 => t.distance += s,
                    1 => t.pitch += s,
                    2 => t.fov += s,
                    _ => t.focus += s,
                }
                let r = rms(&t);
                if r.0 < best.0 - 1e-4 {
                    (c, best, moved) = (t, r, true);
                }
            }
        }
        if !moved {
            break;
        }
    }
    format!(
        "free fit from {}: distance {:.2}, pitch {:.1}, fov {:.1}, focus {:.2}: rms {:.2} px, worst {:.2} px (a lead only)",
        from.name, c.distance, c.pitch, c.fov, c.focus, best.0, best.1
    )
}

// ---------------------------------------------------------------------------
// The module.

/// A marker's model name: kind, color and side in cm.
pub(super) fn model_name(m: &Marker) -> String {
    let kind = if m.at.z > 1.0 { 'h' } else { 'g' };
    format!("mgcr_{kind}{}{:03}", m.color.to_ascii_lowercase(), (m.side * 100.0).round() as u32)
}

fn mesh(name: &str, node: &str, bitmap: &str, quads: &[[[f32; 3]; 4]]) -> String {
    let mut verts = String::new();
    let mut faces = String::new();
    for (k, q) in quads.iter().enumerate() {
        for [x, y, z] in q {
            verts += &format!("    {x} {y} {z}\n");
        }
        let b = k * 4;
        for [a, c, d] in
            [[b, b + 1, b + 2], [b, b + 2, b + 3], [b, b + 2, b + 1], [b, b + 3, b + 2]]
        {
            faces += &format!("    {a} {c} {d} 1 0 0 0 0\n");
        }
    }
    format!(
        "node trimesh {node}\n  parent {name}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {bitmap}\n  \
         render 1\n  shadow 0\n  verts {}\n{verts}  tverts 1\n    0.5 0.5 0\n  faces {}\n{faces}endnode\n",
        quads.len() * 4,
        quads.len() * 4
    )
}

pub(super) fn square_model(m: &Marker) -> String {
    let name = model_name(m);
    let (h, z) = (m.side / 2.0, m.at.z);
    let q = [[-h, -h, z], [h, -h, z], [h, h, z], [-h, h, z]];
    super::part_emitters::model_with(
        &name,
        &[mesh(
            &name,
            &format!("{name}_q"),
            &format!("mgcr_{}", m.color.to_ascii_lowercase()),
            &[q],
        )],
        &[],
    )
}

fn ruler_model() -> String {
    let name = "mgcr_ruler";
    let mut nodes = Vec::new();
    for color in ['R', 'B'] {
        let mut quads = Vec::new();
        for k in (0..RULER_BANDS).filter(|&k| band_color(k) == color) {
            let (z0, z1) = (RULER_BOTTOM + k as f32 * BAND, RULER_BOTTOM + (k + 1) as f32 * BAND);
            quads.push([[-0.1, 0.0, z0], [0.1, 0.0, z0], [0.1, 0.0, z1], [-0.1, 0.0, z1]]);
            quads.push([[0.0, -0.1, z0], [0.0, 0.1, z0], [0.0, 0.1, z1], [0.0, -0.1, z1]]);
        }
        let c = color.to_ascii_lowercase();
        nodes.push(mesh(name, &format!("{name}_{c}"), &format!("mgcr_{c}"), &quads));
    }
    super::part_emitters::model_with(name, &nodes, &[])
}

/// The card's start: its module saved in a scratch folder named `tag`.
fn build(card: &Card, l: &Layout, tag: &str) -> Reading {
    let root = mg_testkit::nwn_root().expect("the game (NWN_ROOT)");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for c in ['R', 'G', 'B', 'Y', 'C', 'M'] {
        files.push((
            format!("mgcr_{}.tga", c.to_ascii_lowercase()),
            flat_tga(8, 8, rgb_of(c).unwrap()),
        ));
    }
    let all: Vec<Marker> = l.markers.iter().chain(&l.voids).copied().collect();
    let mut models: Vec<String> = all.iter().map(model_name).collect();
    models.sort();
    models.dedup();
    for m in &all {
        let name = model_name(m);
        if !files.iter().any(|(f, _)| *f == format!("{name}.mdl")) {
            files.push((format!("{name}.mdl"), square_model(m).into_bytes()));
        }
    }
    files.push(("mgcr_ruler.mdl".into(), ruler_model().into_bytes()));
    models.push("mgcr_ruler".into());
    let rows: Vec<(&str, u8)> = models.iter().map(|m| (m.as_str(), 0)).collect();
    let (placeables, first) = placeables_with(&base, &rows);
    files.push(("placeables.2da".into(), placeables.into_bytes()));
    let mut tall = None;
    if card.look == Look::Tall {
        let (table, row) =
            super::part_emitters::appearance_with(&base, &[(1, &[("HEIGHT", "2.75")])]);
        files.push(("appearance.2da".into(), table.into_bytes()));
        tall = Some(row);
    }
    let light = Lighting { ambient: 0xFFFFFF, diffuse: 0, main_light: 0, only_tile: None };
    let mut r = Reading::new(&format!("camera_refs_{tag}"), "tcn01", light, &as_refs(&files));
    let row = |name: &str| first + models.iter().position(|m| m == name).unwrap() as u32;
    let fixed = [("Static", Value::Byte(0))];
    for m in &all {
        r.place(row(&model_name(m)), [m.at.x, m.at.y, 0.0], 0.0, &fixed);
    }
    for [x, y] in RULERS {
        r.place(row("mgcr_ruler"), [x, y, 0.0], 0.0, &fixed);
    }
    let look = match (card.look, tall) {
        (Look::Own, _) => String::new(),
        (Look::Row(n), _) | (Look::Tall, Some(n)) => format!("SetCreatureAppearanceType(pc, {n});"),
        (Look::Tall, None) => unreachable!(),
    };
    let body = format!(
        "{INVISIBLE}\n    {look}\n    DelayCommand(3.5, Log(\"MG_APPEARANCE \" + IntToString(GetAppearanceType(pc))));\n    \
         DelayCommand(3.5, Log(\"MG_VERSION \" + IntToString(GetPlayerBuildVersionMajor(pc)) + \".\" + \
         IntToString(GetPlayerBuildVersionMinor(pc)) + \"-\" + IntToString(GetPlayerBuildVersionPostfix(pc))));"
    );
    r.save(&enter(&logged(&body), card.order), SETTINGS);
    std::fs::write(r.dir.join("expect.txt"), expected_look(card, tall)).unwrap();
    r
}

/// The appearance the log must say (`MG_APPEARANCE`).
fn expected_look(card: &Card, tall: Option<u32>) -> String {
    match (card.look, tall) {
        (Look::Own, _) => "1".into(),
        (Look::Row(n), _) | (Look::Tall, Some(n)) => n.to_string(),
        (Look::Tall, None) => unreachable!(),
    }
}

/// The `[camera]` part of the settings as run 1's client left it (as
/// `custom_creature.rs` checks it).
pub(super) const CAMERA_SETTINGS: [&str; 11] = [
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

pub(super) fn settings_alike(dir: &Path) -> bool {
    let text = std::fs::read_to_string(dir.join("user/settings.tml")).unwrap_or_default();
    let lines: Vec<&str> = text.split_terminator('\n').collect();
    let starts: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == "[camera]").collect();
    let [start] = starts[..] else { return false };
    let more = lines[start + 1..].iter().take_while(|l| !l.starts_with('[')).count();
    lines[start..=start + more] == CAMERA_SETTINGS
}

// ---------------------------------------------------------------------------
// The client's start.

/// The game clients running: (PID, arguments).
pub(super) fn clients() -> Vec<(u32, String)> {
    let out = Command::new("ps").args(["-o", "pid=,args=", "-C", "nwmain-linux"]).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let (pid, args) = l.split_once(' ')?;
            Some((pid.parse().ok()?, args.to_string()))
        })
        .collect()
}

pub(super) fn alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// Runs the client on a built start: the ps check, the launcher's and the
/// client's PIDs written to `run.txt`, a try every [`TRY_EVERY`] from
/// `MG_READY` (each kept as `try_NNN.png`) until two in a row agree, the
/// steady one copied to `picture.png`. Never panics on the client.
fn run(dir: &Path, l: &Layout) -> bool {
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
    let mut ready = false;
    while start.elapsed() < Duration::from_secs(180) {
        if std::fs::read_to_string(&log).is_ok_and(|l| l.contains("MG_READY")) {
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
    let mut taken = None;
    if ready {
        let (begun, mut last): (Instant, Option<Found>) = (Instant::now(), None);
        let mut i = 0;
        while begun.elapsed() < TRY_FOR {
            let shot = dir.join(format!("try_{i:03}.png"));
            let ok = Command::new("python3")
                .arg(common::repo().join("tools/aurora/xdrive.py"))
                .args(["winshot", "Neverwinter Nights: Enhanced Edition"])
                .arg(&shot)
                .status()
                .is_ok_and(|s| s.success());
            if ok {
                let img = common::read_png(&shot);
                if (img.width, img.height) == SIZE {
                    let f = find_in(&img, l);
                    let _ = writeln!(
                        note,
                        "try {i} at {:.1} s: {} found",
                        begun.elapsed().as_secs_f32(),
                        f.found()
                    );
                    if last.as_ref().is_some_and(|p| f.steady_with(p)) {
                        taken = Some(i);
                        break;
                    }
                    last = Some(f);
                } else {
                    let _ = writeln!(note, "try {i}: size {}x{}", img.width, img.height);
                }
            }
            i += 1;
            std::thread::sleep(TRY_EVERY);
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
    let _ = writeln!(note, "taken: {taken:?}");
    if let Some(i) = taken {
        std::fs::copy(dir.join(format!("try_{i:03}.png")), dir.join("picture.png")).unwrap();
    }
    std::fs::write(dir.join("run.txt"), note).unwrap();
    taken.is_some()
}

/// A start's folder judged: rule 9's and the log's checks first, then the
/// card's verdict. Its lines.
fn judge_start(card: &Card, l: &Layout, dir: &Path) -> (Verdict, Vec<String>) {
    let void = |why: &str| (Verdict::Void(why.into()), Vec::new());
    if !settings_alike(dir) {
        return void("the settings' camera part");
    }
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let value = |key: &str| log.lines().find_map(|l| l.split(key).nth(1)).map(str::trim);
    let stood = value("MG_PC ").is_some_and(|l| {
        let p: Vec<f32> = l.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        p.len() == 3 && p.iter().zip([20.0, 20.0, 0.0]).all(|(a, b)| (a - b).abs() <= 0.01)
    });
    if !stood {
        return void("the player is not at (20, 20, 0)");
    }
    let want = std::fs::read_to_string(dir.join("expect.txt")).unwrap_or_default();
    if value("MG_APPEARANCE ") != Some(want.trim()) {
        return void(&format!(
            "the appearance is {:?}, not {}",
            value("MG_APPEARANCE "),
            want.trim()
        ));
    }
    let picture = dir.join("picture.png");
    if !picture.is_file() {
        return void("no steady picture");
    }
    let img = common::read_png(&picture);
    if (img.width, img.height) != SIZE {
        return void("the picture's size");
    }
    let (v, mut lines) = judge(card, l, &img);
    lines.insert(0, format!("version {}", value("MG_VERSION ").unwrap_or("?")));
    if let Verdict::Undecided(_) = v
        && let How::Cameras(cams) = &card.how
    {
        let found = find_in(&img, l).whole_least(l).0;
        lines.extend(cams.iter().map(|c| free_fit(&found, l, c)));
    }
    annotate(card, l, &img, &dir.join("judged.png"));
    (v, lines)
}

/// The picture with what was judged drawn on it: each search box in white,
/// each found middle a white cross, each candidate's middle a dot (the
/// first candidate black, the second orange, the third purple; for a focus
/// card, focus 1.25 black and the fit's orange).
fn annotate(card: &Card, l: &Layout, img: &Rgba, to: &Path) {
    let mut out = img.clone();
    let mut put = |x: i32, y: i32, rgb: [u8; 3]| {
        if x >= 0 && y >= 0 && x < SIZE.0 as i32 && y < SIZE.1 as i32 {
            let i = (y as usize * SIZE.0 as usize + x as usize) * 4;
            out.data[i..i + 3].copy_from_slice(&rgb);
        }
    };
    for b in l.boxes.iter().chain(&l.void_boxes) {
        for x in b[0]..b[2] {
            put(x, b[1], [255; 3]);
            put(x, b[3] - 1, [255; 3]);
        }
        for y in b[1]..b[3] {
            put(b[0], y, [255; 3]);
            put(b[2] - 1, y, [255; 3]);
        }
    }
    let found = find_in(img, l);
    let cams: Vec<Cam> = match &card.how {
        How::Cameras(c) => c.clone(),
        How::Focus { at, .. } => {
            vec![*at, at.at_focus(fit_focus(&found.whole_least(l).0, l, at).0)]
        }
    };
    let shades = [[0, 0, 0], [255, 140, 0], [150, 0, 200]];
    for (c, rgb) in cams.iter().zip(shades) {
        for (_, [x, y]) in l.expect(c).into_iter().take(l.markers.len()) {
            for d in -1..=1 {
                for e in -1..=1 {
                    put(x as i32 + d, y as i32 + e, rgb);
                }
            }
        }
    }
    for [x, y] in found.markers.iter().chain(&found.voids).flatten() {
        for d in -4..=4 {
            put(*x as i32 + d, *y as i32, [255; 3]);
            put(*x as i32, *y as i32 + d, [255; 3]);
        }
    }
    common::save_png(&out, to);
}

// ---------------------------------------------------------------------------
// The register.

/// Everything fixed before the client ran: the cards, their candidates,
/// markers, boxes, the candidates' middles and the limits.
fn register() -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "LIMIT {LIMIT} px, SEPARATION {SEPARATION} px, ENOUGH {ENOUGH} px, LAID {LAID} px, \
         JUDGED_LEAST {JUDGED_LEAST}, STEADY {STEADY} px, tries every {TRY_EVERY:?} for {TRY_FOR:?}, \
         MARGIN {MARGIN} px, WHOLE {WHOLE}, GUI {GUI:?}, K {K:?}, focus {FOCUS_FROM}..{FOCUS_TO} by {FOCUS_STEP}, agree {FOCUS_AGREE} m"
    );
    let _ = writeln!(
        s,
        "rulers at {RULERS:?}, bands of {BAND} m from {RULER_BOTTOM} m, {RULER_BANDS} of them, the top one {}",
        band_color(RULER_BANDS - 1)
    );
    for card in cards() {
        let l = layout(&card);
        let _ = writeln!(
            s,
            "\n## {} order {:?} look {:?} grid {:?}\n{:?}",
            card.name, card.order, card.look, card.grid, card.how
        );
        for (m, b) in l.markers.iter().zip(&l.boxes) {
            let _ = writeln!(
                s,
                "marker {} at ({:.2}, {:.2}, {:.2}) side {:.2} box {b:?}",
                m.color, m.at.x, m.at.y, m.at.z, m.side
            );
        }
        for (m, b) in l.voids.iter().zip(&l.void_boxes) {
            let _ =
                writeln!(s, "void at ({:.2}, {:.2}) side {:.2} box {b:?}", m.at.x, m.at.y, m.side);
        }
        for d in &l.dropped {
            let _ = writeln!(s, "dropped {d}");
        }
        let cams = match &card.how {
            How::Cameras(c) => c.clone(),
            How::Focus { at, .. } => [1.0, 1.25, 1.5, 1.75, 2.25].map(|f| at.at_focus(f)).to_vec(),
        };
        for c in &cams {
            let e = l.expect(c);
            let line: Vec<String> = e[..l.markers.len()]
                .iter()
                .map(|(n, [x, y])| format!("({x:.2}, {y:.2}; {n})"))
                .collect();
            let _ = writeln!(s, "{} focus {:.2}: {}", c.name, c.focus, line.join(" "));
        }
        if let How::Cameras(c) = &card.how {
            let e: Vec<_> = c.iter().map(|c| l.expect(c)).collect();
            for a in 0..c.len() {
                for b in a + 1..c.len() {
                    let d: Vec<f32> = (0..l.markers.len())
                        .filter(|&i| e[a][i].0 > 0 && e[b][i].0 > 0)
                        .map(|i| far(e[a][i].1, e[b][i].1))
                        .collect();
                    let min = d.iter().copied().fold(f32::MAX, f32::min);
                    let max = d.iter().copied().fold(0.0, f32::max);
                    let _ = writeln!(
                        s,
                        "{} against {}: {:.1} to {:.1} px apart",
                        c[a].name, c[b].name, min, max
                    );
                }
            }
        }
    }
    s
}

// ---------------------------------------------------------------------------
// The tests.

/// The picture shifted by whole pixels (the rest gray).
pub(super) fn shifted(img: &Rgba, [dx, dy]: [i32; 2]) -> Rgba {
    let mut out = Rgba::new(SIZE.0, SIZE.1);
    for y in 0..SIZE.1 as i32 {
        for x in 0..SIZE.0 as i32 {
            let (sx, sy) = (x - dx, y - dy);
            let p = if sx >= 0 && sy >= 0 && sx < SIZE.0 as i32 && sy < SIZE.1 as i32 {
                img.pixel(sx as u32, sy as u32)
            } else {
                [110, 110, 110, 255]
            };
            let i = (y as usize * SIZE.0 as usize + x as usize) * 4;
            out.data[i..i + 4].copy_from_slice(&p);
        }
    }
    out
}

pub(super) const SHIFTS: [[i32; 2]; 12] = [
    [3, 0],
    [-3, 0],
    [0, 3],
    [0, -3],
    [5, 0],
    [-5, 0],
    [0, 5],
    [0, -5],
    [2, 2],
    [2, -2],
    [-2, 2],
    [-2, -2],
];

/// Rule 2: for each card, the judge picks each candidate from a picture
/// painted with it, refuses it shifted by 3 and 5 px (and 2.8 px along a
/// diagonal), and voids the entry view's picture; a focus card reads the
/// focus a picture was painted with, in its band, by the fit and the
/// rulers alike.
#[test]
fn camera_refs_self_test() {
    let mut failures = Vec::new();
    for card in cards() {
        let l = layout(&card);
        assert!(l.markers.len() >= JUDGED_LEAST + 2, "{}: {} markers", card.name, l.markers.len());
        if card.voidable() {
            assert!(l.voids.len() >= JUDGED_LEAST, "{}: {} void markers", card.name, l.voids.len());
        }
        for (i, (a, ba)) in l.markers.iter().zip(&l.boxes).enumerate() {
            for (b, bb) in l.markers.iter().zip(&l.boxes).skip(i + 1) {
                assert!(
                    a.color != b.color || !overlap(*ba, *bb),
                    "{}: boxes of one color overlap",
                    card.name
                );
            }
        }
        for m in l.markers.iter().chain(&l.voids) {
            assert!(model_name(m).len() <= 16, "{}", model_name(m));
        }
        let tris = l.tris();
        let painted = |c: &Cam| paint(&render(&tris, c));
        match &card.how {
            How::Cameras(cams) => {
                for c in cams {
                    let img = painted(c);
                    let (v, lines) = judge(&card, &l, &img);
                    if v != Verdict::Decided(c.name.into()) {
                        failures.push(format!(
                            "{} painted with {}: {v:?} {lines:?}",
                            card.name, c.name
                        ));
                    }
                    // A marker half covered (its left half gray) is left
                    // out by the candidate's count, and the verdict stands.
                    let e = l.expect(c);
                    let i = e.iter().position(|e| e.0 > 0).unwrap();
                    let [x0, y0, x1, y1] = l.boxes[i];
                    let mid = e[i].1[0] as i32;
                    let mut half = img.clone();
                    for y in y0.max(0)..y1.min(SIZE.1 as i32) {
                        for x in x0.max(0)..mid.min(x1) {
                            let k = (y as usize * SIZE.0 as usize + x as usize) * 4;
                            if is(img.pixel(x as u32, y as u32), l.markers[i].color) {
                                half.data[k..k + 4].copy_from_slice(&[110, 110, 110, 255]);
                            }
                        }
                    }
                    let found = find_in(&half, &l);
                    let (kept, _) = whole(&found.markers, &found.counts, &e);
                    let (v, lines) = judge(&card, &l, &half);
                    if kept[i].is_some() || v != Verdict::Decided(c.name.into()) {
                        failures.push(format!(
                            "{} with {}, marker {i} half covered: {v:?} {lines:?}",
                            card.name, c.name
                        ));
                    }
                    for s in SHIFTS {
                        let (v, _) = judge(&card, &l, &shifted(&img, s));
                        if let Verdict::Decided(w) = &v {
                            failures
                                .push(format!("{} with {} shifted {s:?}: {w}", card.name, c.name));
                        }
                    }
                }
            }
            How::Focus { at, follows } => {
                let mut heights = vec![1.25, 1.0, 1.5, 1.75, 2.25];
                heights.extend(follows.map(|(lo, hi)| (lo + hi) / 2.0));
                for f in heights {
                    let img = painted(&at.at_focus(f));
                    let found = find_in(&img, &l);
                    let (fit, worst, _) = fit_focus(&found, &l, at);
                    let read = rulers(&img, at);
                    if (fit - f).abs() > 0.011 || worst > 1.5 {
                        failures.push(format!("{} at {f}: fit {fit} worst {worst}", card.name));
                    }
                    if read.iter().any(|r| r.is_none_or(|r| (r - f).abs() > 0.02)) {
                        failures.push(format!("{} at {f}: rulers {read:?}", card.name));
                    }
                    let (v, lines) = judge(&card, &l, &img);
                    let want = band_of(f, *follows);
                    let right = match want {
                        Some(b) => v == Verdict::Decided(b.into()),
                        None => matches!(v, Verdict::Undecided(_)),
                    };
                    if !right {
                        failures.push(format!("{} at {f}: {v:?} {lines:?}", card.name));
                    }
                    // Sideways the picture is refused; up or down it is a
                    // focus some 0.02 m off (3 px at 6 m and 60 degrees),
                    // which may decide only the band painted.
                    for s in SHIFTS {
                        let (v, _) = judge(&card, &l, &shifted(&img, s));
                        if let Verdict::Decided(w) = &v
                            && (s[0] != 0 || Some(w.as_str()) != want)
                        {
                            failures.push(format!("{} at {f} shifted {s:?}: {w}", card.name));
                        }
                    }
                }
            }
        }
        if card.voidable() {
            let (v, _) = judge(&card, &l, &painted(&E45));
            if !matches!(v, Verdict::Void(_)) {
                failures.push(format!("{}: the entry view's picture not void: {v:?}", card.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The register, written to `camera_refs_register.txt` in the tests'
/// output folder (to be hashed before the client runs).
#[test]
fn camera_refs_register() {
    let text = register();
    let to = mg_testkit::test_output().join("camera_refs_register.txt");
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(&to, &text).unwrap();
    eprintln!("{}", to.display());
}

/// Every card's models read back; two cards' modules (one with the copied
/// appearance row) built as the batch builds them, and a start's folder of
/// each judged as the batch judges it: a picture painted with the first
/// candidate (or the focus band's middle) decides it, a wrong appearance in
/// the log or no camera part in the settings voids it.
#[test]
fn camera_refs_module() {
    for card in cards() {
        let l = layout(&card);
        for m in l.markers.iter().chain(&l.voids) {
            let text = square_model(m);
            let read = Model::read(text.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(read.name.to_ascii_lowercase(), model_name(m));
        }
    }
    let read = Model::read(ruler_model().as_bytes()).unwrap();
    assert_eq!(read.name, "mgcr_ruler");
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    for name in ["c1", "c4"] {
        let card = cards().into_iter().find(|c| c.name == name).unwrap();
        let l = layout(&card);
        let r = build(&card, &l, &format!("check_{name}"));
        let placed = r.git.root.list("Placeable List").map_or(0, <[_]>::len);
        assert_eq!(placed, l.markers.len() + l.voids.len() + RULERS.len(), "{name}");
        let want = std::fs::read_to_string(r.dir.join("expect.txt")).unwrap();
        let img = match &card.how {
            How::Cameras(c) => paint(&render(&l.tris(), &c[0])),
            How::Focus { at, follows } => {
                let (lo, hi) = follows.unwrap();
                paint(&render(&l.tris(), &at.at_focus((lo + hi) / 2.0)))
            }
        };
        let dir = r.dir.clone();
        common::save_png(&img, &dir.join("picture.png"));
        std::fs::create_dir_all(dir.join("user/logs")).unwrap();
        let log = |look: &str| {
            let text = format!(
                "[x] MG_PC 20.000 20.000 0.000\n[x] MG_APPEARANCE {look}\n[x] MG_VERSION 89.8193-37\n[x] MG_READY\n"
            );
            std::fs::write(dir.join("user/logs/nwclientLog1.txt"), text).unwrap();
        };
        let settings = format!("[graphics]\n{}\n[game]\n", CAMERA_SETTINGS.join("\n"));
        std::fs::write(dir.join("user/settings.tml"), &settings).unwrap();
        log(want.trim());
        let (v, lines) = judge_start(&card, &l, &dir);
        let right = if name == "c1" { "X" } else { "FOLLOWS" };
        assert_eq!(v, Verdict::Decided(right.into()), "{name}: {lines:?}");
        assert!(dir.join("judged.png").is_file());
        log("1234");
        assert!(matches!(judge_start(&card, &l, &dir).0, Verdict::Void(_)), "{name}: appearance");
        log(want.trim());
        std::fs::write(dir.join("user/settings.tml"), "[graphics]\n").unwrap();
        assert!(matches!(judge_start(&card, &l, &dir).0, Verdict::Void(_)), "{name}: settings");
    }
}

/// The batch's order and stop rules: what runs next after each verdict.
fn starts(card: &Card, l: &Layout, tag: &str) -> (Verdict, Vec<String>) {
    let r = build(card, l, tag);
    let dir = r.dir.clone();
    drop(r);
    run(&dir, l);
    let (v, lines) = judge_start(card, l, &dir);
    let mut text = format!("{} ({}): {}\n", card.name, dir.display(), v.word());
    let _ = writeln!(text, "{v:?}");
    for line in &lines {
        let _ = writeln!(text, "  {line}");
    }
    std::fs::write(dir.join("verdict.txt"), &text).unwrap();
    eprint!("{text}");
    (v, lines)
}

/// A card's start, and one more where it is void (rule 9).
fn card_with_retry(card: &Card, l: &Layout, summary: &mut String) -> Verdict {
    let (mut v, _) = starts(card, l, card.name);
    let _ = writeln!(summary, "{}: {}", card.name, v.word());
    if let Verdict::Void(_) = v {
        (v, _) = starts(card, l, &format!("{}_retry", card.name));
        let _ = writeln!(summary, "{} retry: {}", card.name, v.word());
    }
    v
}

/// The client's batch (see the module's header).
#[test]
#[ignore]
fn camera_refs_batch() {
    assert_eq!(
        std::env::var("MG_CAMERA_REFS_GO").as_deref(),
        Ok(GO),
        "refused, no client: MG_CAMERA_REFS_GO"
    );
    let out = std::env::var_os("MOONGLOW_TEST_OUTPUT").map(PathBuf::from);
    assert!(
        out.as_ref().is_some_and(|o| o.is_absolute() && o.is_dir()),
        "refused: MOONGLOW_TEST_OUTPUT"
    );
    let done = mg_testkit::test_output().join("camera_refs_batch.txt");
    assert!(!done.exists(), "refused: an earlier batch is in this folder");
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    common::gpu_after_display();
    let all = cards();
    let find = |n: &str| all.iter().find(|c| c.name == n).unwrap();
    let mut summary = String::new();
    let c0 = find("c0");
    let l0 = layout(c0);
    let first = card_with_retry(c0, &l0, &mut summary);
    let run_rest = first == Verdict::Decided("E45".into());
    if run_rest {
        for name in ["c1", "c2a", "c2b", "c2c"] {
            let c = find(name);
            card_with_retry(c, &layout(c), &mut summary);
        }
        let c3e = find("c3e");
        if card_with_retry(c3e, &layout(c3e), &mut summary) == Verdict::Decided("K".into()) {
            let mut follows = false;
            for name in ["c3h", "c3d", "c3o"] {
                let c = find(name);
                follows |= card_with_retry(c, &layout(c), &mut summary)
                    == Verdict::Decided("FOLLOWS".into());
            }
            if follows {
                let c4 = find("c4");
                card_with_retry(c4, &layout(c4), &mut summary);
            } else {
                summary += "c4: not run (no C3 card follows)\n";
            }
        } else {
            summary += "c3h, c3d, c3o, c4: not run (C3e is not K)\n";
        }
        let (last, _) = starts(c0, &l0, "c0_last");
        let _ = writeln!(summary, "c0 last: {}", last.word());
        summary += &drift(&l0);
    } else {
        summary += "the rest not run: C0 is not E45\n";
    }
    std::fs::write(&done, &summary).unwrap();
    eprintln!("{summary}");
}

/// Rule 10: C0's last start against its first, marker by marker.
fn drift(l0: &Layout) -> String {
    let dir =
        |tag: &str| mg_testkit::test_output().join(format!("client_reading_camera_refs_{tag}"));
    let read = |tag: &str| {
        let p = dir(tag).join("picture.png");
        p.is_file().then(|| find_in(&common::read_png(&p), l0))
    };
    let first = if dir("c0_retry").is_dir() { read("c0_retry") } else { read("c0") };
    match (first, read("c0_last")) {
        (Some(a), Some(b)) => {
            let d: Vec<f32> = a
                .markers
                .iter()
                .zip(&b.markers)
                .filter_map(|(a, b)| Some(far((*a)?, (*b)?)))
                .collect();
            let worst = d.iter().copied().fold(0.0, f32::max);
            format!(
                "drift: {} markers, worst {worst:.2} px: {}\n",
                d.len(),
                if worst <= STEADY { "AGREES" } else { "DRIFTING" }
            )
        }
        _ => "drift: not read (a picture is missing)\n".into(),
    }
}

/// A kept batch judged again (`MG_CAMERA_REFS_KEPT`: its output folder):
/// each start's folder there, no client.
#[test]
#[ignore]
fn camera_refs_judge() {
    let Some(kept) = std::env::var_os("MG_CAMERA_REFS_KEPT").map(PathBuf::from) else {
        panic!("MG_CAMERA_REFS_KEPT names the batch's output folder");
    };
    for card in cards() {
        let l = layout(&card);
        for tag in
            [card.name.to_string(), format!("{}_retry", card.name), format!("{}_last", card.name)]
        {
            let dir = kept.join(format!("client_reading_camera_refs_{tag}"));
            if dir.is_dir() {
                let (v, lines) = judge_start(&card, &l, &dir);
                eprintln!("{tag}: {} {v:?}", v.word());
                for line in lines {
                    eprintln!("  {line}");
                }
            }
        }
    }
}
