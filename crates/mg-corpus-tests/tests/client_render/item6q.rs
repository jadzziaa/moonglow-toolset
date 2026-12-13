//! Item 6, paper D's second question (12 December 2026): what does a custom
//! program's uniform read in the client where the source declares it with
//! an initializer and the MTR leaves it unset? Paper D's U0 drew black (the
//! uniform read 0) where Moonglow keeps the initializer, but U0 shared its
//! program with U1, whose MTR set the uniform: "reads 0" may as well be
//! "reads what a sibling material set", or the client may zero only some.
//!
//! One start of the client, two views in it ([`script`]):
//!
//! 1. The cards ([`camera`], paper D's view): six mirror pairs as paper D's
//!    ([`PAIRS`]), every card drawn by a custom pair, the game's `vslit_sm`
//!    and a copy of `fslit_sm` whose output is multiplied by a uniform
//!    declared with an initializer [`INIT`] ([`PROGRAMS`]): a lone program
//!    for each of the unset cards LF0 and LV0, a shared one for SF0 and SV0
//!    (whose siblings SF1 and SV1 set [`SIBLING`]), and a reference one
//!    whose cards set [`INIT`]. A pair is read as the ratio of the west
//!    card's brightness to its mirror image's ([`QRead`]); the two pairs of
//!    a sibling against its reference are the positive controls.
//! 2. The builder's bodies ([`bodies_view`]): the two commoners of
//!    `custom_body.rs` (appearances 15100 and 15101, the builder's files in
//!    the override), whose programs declare uniforms with initializers their
//!    MTRs leave unset. Read against Moonglow's two pictures, the
//!    initializers held and zeroed ([`judge_bodies`]): corroboration only,
//!    the cards decide.
//!
//! The programs are read from the install as the test runs and written to
//! the scratch override under our names: never committed. The builder's
//! files are read where they are on this machine
//! (`mg_testkit::builder_files`), hard-linked, never written.
//!
//! - `item6q_self_test`, `item6q_register`: no client, no GPU.
//! - `item6q_module`: builds the module and checks it, no client.
//! - `item6q_moonglow`: Moonglow's pictures (a GPU), as built and zeroed,
//!   checked as built against the client's readings ([`AS_CLIENT`]; the
//!   start's registered gate was [`AS_BUILT`]) and zeroed against
//!   [`ZEROED`]: `target/test-output/client_reading_item6q_moonglow/`.
//! - `item6q_batch` (ignored): the client's start, only with
//!   `MG_ITEM6Q_GO` ([`GO`]) and `MOONGLOW_TEST_OUTPUT`.
//! - `item6q_judge` (ignored): a kept start judged again
//!   (`MG_ITEM6Q_KEPT`, the start's folder).

use super::batch2::put as put_object;
use super::batch8d::as_refs;
use super::camera_refs::{GUI, SHIFTS, SIZE, TRY_EVERY, inside, model_name, overlap, rgb_of};
use super::camera_refs::{settings_alike, shifted, square_model};
use super::item6::{
    Card, D_AHEAD, D_GAP, D_LAMP, D_LIGHT_AT, D_LIGHT_RADIUS, D_SIDE, ERODE, GROUND_Z, HOLD,
    Layout, MARKERS_LAID, PLAIN, PLAIN_FROM, TILESET, TRY_FOR, VIEWS, Verdict, View, bounds,
    card_pixels, hex, lamp_model, layout_of, lighting, markers_check, no_grass, noise,
    paint_markers, put, px, quad_node_uv, render, run_views, scene_tris, steady, view, words,
};
use super::part_textures::flat_tga;
use super::readings::{INVISIBLE, Reading, moonglow_at, placeables_with};
use super::*;
use std::fmt::Write as _;

/// The word that allows the client's start.
const GO: &str = "item-6-paper-d-q2-2";

/// The uniform's initializer in every program, and what the siblings set:
/// a sibling's card is twice its reference's, well under the picture's
/// white ([`HEADROOM`]).
const INIT: f32 = 0.4;
const SIBLING: f32 = 0.8;

/// The pairs, each (west card, east card), laid as paper D's: the west
/// card asked about, the east a reference card (mirrored). Pairs 0 and 5
/// ([`CONTROLS`]) are the positive controls.
const PAIRS: [(&str, &str); 6] = [
    ("SF1", "RFA"),
    ("LF0", "RFB"),
    ("LV0", "RVA"),
    ("SF0", "RFC"),
    ("SV0", "RVB"),
    ("SV1", "RVC"),
];
const CONTROLS: [usize; 2] = [0, 5];

/// The ratio's limits (the west card's mean of the largest channel over
/// its mirror image's): under [`ZERO_UNDER`] "zero", within [`INIT_BAND`]
/// (both ends in) "initializer", [`SIBLING_FROM`] or more "sibling's
/// value", else "can't tell"; a mirror image darker than [`DARK`] on
/// average can't tell.
const ZERO_UNDER: f32 = 0.2;
const INIT_BAND: (f32, f32) = (0.8, 1.25);
const SIBLING_FROM: f32 = 1.6;
const DARK: f64 = 4.0;

/// The controls' west pixels on Moonglow's side: at most this share at
/// [`WHITE_LEVEL`] or more (a control clipped at white would read under
/// 2).
const HEADROOM: f32 = 0.01;
const WHITE_LEVEL: u8 = 250;

/// The custom programs: one vertex program, six fragment programs (the
/// `v` ones a `vec4`, the others a `float`): `l` lone, `s` shared, `r`
/// reference.
const VS: &str = "mgq_vs";
const PROGRAMS: [&str; 6] = ["mgq_lf", "mgq_lv", "mgq_sf", "mgq_sv", "mgq_rf", "mgq_rv"];
/// fslit_sm's output line.
const OUT: &str = "gl_FragColor = FragmentColor;";

/// The cards' model and texture (the game's, no MTR of its own).
const CARDS_MODEL: &str = "mgq_cards";
const TEXTURE: &str = "tic01_floor01";

/// What Moonglow's side reads, as registered: the controls a sibling's
/// value, the unset cards the initializer (as built) or zero (the zeroed
/// override, each unset card's MTR spelling out 0).
const AS_BUILT: [QRead; 6] = [
    QRead::Sibling,
    QRead::Initializer,
    QRead::Initializer,
    QRead::Initializer,
    QRead::Initializer,
    QRead::Sibling,
];
const ZEROED: [QRead; 6] =
    [QRead::Sibling, QRead::Zero, QRead::Zero, QRead::Zero, QRead::Zero, QRead::Sibling];
/// What the client read at start 2 (12 December 2026), which Moonglow
/// draws as built since: the lone cards the initializer, the shared ones
/// zero. The start's own gate stays [`AS_BUILT`], as registered, so a
/// further start needs a paper of its own.
const AS_CLIENT: [QRead; 6] = [
    QRead::Sibling,
    QRead::Initializer,
    QRead::Initializer,
    QRead::Zero,
    QRead::Zero,
    QRead::Sibling,
];

// View 2.
/// The builder's files, the bodies (appearance, west or east of the view's
/// feet), their tags, how far ahead of the feet they stand.
const BUILDER: &str = "dafena-males/x";
const BODIES: [(u16, f32); 2] = [(15100, -1.0), (15101, 1.0)];
const BODY_TAGS: [&str; 2] = ["mgq_body0", "mgq_body1"];
const BODY_AHEAD: f32 = 1.5;
/// The bodies' stand-ins in the layout (never in the module): two upright
/// quads a body, so far west and east of its middle, before and behind
/// it, so high: markers are kept off them.
const STAND_IN: (f32, f32, f32) = (0.7, 0.45, 2.4);
/// The mask: pixels where Moonglow's held and zeroed pictures are
/// [`LEVELS`] apart or more (the largest channel), eroded [`ERODE`], off
/// the interface; view 2 can't decide under [`MASK_LEAST`] px, nor a body
/// with fewer than [`REGION_LEAST`] of them.
const LEVELS: u8 = 12;
const MASK_LEAST: usize = 2000;
const REGION_LEAST: usize = 500;

// The entry script's timeline (s after the player enters): the camera
// parked on the bodies (no `MG_VIEW` line), `MG_READY`, the cards' view,
// the bodies' view, `MG_DONE`. `MG_VIEW` comes [`SAID`] after its view.
const PARK: f32 = 0.5;
const READY: f32 = 4.0;
const CARDS_AT: f32 = 25.0;
const BODIES_AT: f32 = 50.0;
const DONE: f32 = 75.0;
const SAID: f32 = 2.5;
/// The timeline checked as it compiles: run_views waits HOLD + 20 s for
/// each MG_VIEW line (the first from MG_READY, the next from the last
/// view's tries' end, at least its MG_VIEW) and tries for TRY_FOR; the
/// bodies are parked 20 s or more before the cards' view.
const _: () = {
    let wait = HOLD + 20.0;
    let tries = TRY_FOR.as_secs_f32();
    assert!(CARDS_AT + SAID - READY < wait - 1.0, "the cards' MG_VIEW too late");
    assert!(BODIES_AT > CARDS_AT + SAID + tries + 1.0, "the bodies' jump in the cards' tries");
    assert!(BODIES_AT - CARDS_AT < wait - 1.0, "the bodies' MG_VIEW too late");
    assert!(DONE >= BODIES_AT + SAID + tries, "MG_DONE in the bodies' tries");
    assert!(CARDS_AT - PARK >= 20.0 && PARK + 1.0 < READY, "the bodies parked too short");
};

/// View 1: paper D's.
fn camera() -> View {
    *view('D')
}

/// View 2: north over the plaza's plain cobbles, west of the cards and
/// outside their view (as they are outside its).
fn bodies_view() -> View {
    View { paper: 'Q', feet: Vec3::new(14.0, 14.0, 0.0), facing: 90.0, distance: 3.5, pitch: 75.0 }
}

/// Where body `k` stands.
fn body_at(k: usize) -> Vec3 {
    let v = bodies_view();
    Vec3::new(v.feet.x + BODIES[k].1, v.feet.y + BODY_AHEAD, 0.0)
}

/// A card's program and what its MTR sets the uniform to (`None`: unset).
fn card(name: &str) -> (&'static str, Option<f32>) {
    match name {
        "SF1" => ("mgq_sf", Some(SIBLING)),
        "SF0" => ("mgq_sf", None),
        "SV1" => ("mgq_sv", Some(SIBLING)),
        "SV0" => ("mgq_sv", None),
        "LF0" => ("mgq_lf", None),
        "LV0" => ("mgq_lv", None),
        "RFA" | "RFB" | "RFC" => ("mgq_rf", Some(INIT)),
        "RVA" | "RVB" | "RVC" => ("mgq_rv", Some(INIT)),
        _ => unreachable!("{name}"),
    }
}

fn is_vec4(program: &str) -> bool {
    program.ends_with('v')
}

/// A program's uniform: a name of its role's own (`L` lone, `S` shared,
/// `R` reference), so no card's MTR sets a name another role's program
/// declares, and a value kept by name could leak only from a sibling's
/// MTR onto the shared cards.
fn uniform(program: &str) -> &'static str {
    match program {
        "mgq_lf" => "MgGainL",
        "mgq_lv" => "MgTintL",
        "mgq_sf" => "MgGainS",
        "mgq_sv" => "MgTintS",
        "mgq_rf" => "MgGainR",
        "mgq_rv" => "MgTintR",
        _ => unreachable!("{program}"),
    }
}

/// A program's declaration of its uniform, with the initializer.
fn declaration(program: &str) -> String {
    let u = uniform(program);
    if is_vec4(program) {
        format!("uniform vec4 {u} = vec4({INIT:?}, {INIT:?}, {INIT:?}, 1.0);")
    } else {
        format!("uniform float {u} = {INIT:?};")
    }
}

/// A program's output line, in place of [`OUT`].
fn factor(program: &str) -> String {
    let u = uniform(program);
    if is_vec4(program) {
        format!("gl_FragColor = FragmentColor * {u};")
    } else {
        format!("gl_FragColor = FragmentColor * vec4(vec3({u}), 1.0);")
    }
}

/// The MTR's line setting a program's uniform to `v` (the vec4's alpha 1,
/// or 0 where `v` is 0: all four spelled out as zero).
fn param_line(program: &str, v: f32) -> String {
    let u = uniform(program);
    match (is_vec4(program), v == 0.0) {
        (true, true) => format!("parameter float {u} 0 0 0 0\n"),
        (true, false) => format!("parameter float {u} {v} {v} {v} 1.0\n"),
        (false, true) => format!("parameter float {u} 0\n"),
        (false, false) => format!("parameter float {u} {v}\n"),
    }
}

/// A card's MTR: as built, or `zeroed` (an unset card's uniform spelled
/// out as 0).
fn mtr(name: &str, zeroed: bool) -> String {
    let (program, value) = card(name);
    let mut s = format!("customshadervs {VS}\ncustomshaderfs {program}\ntexture0 {TEXTURE}\n");
    match (value, zeroed) {
        (Some(v), _) => s += &param_line(program, v),
        (None, true) => s += &param_line(program, 0.0),
        (None, false) => {}
    }
    s
}

/// What each pair asks.
fn asks(west: &str) -> &'static str {
    match west {
        "SF1" => "positive control, float: a sibling's set value against the reference (ratio 2)",
        "LF0" => "a lone float program's uniform, unset",
        "LV0" => "a lone vec4 program's uniform, unset",
        "SF0" => "a shared float program's uniform, unset (its sibling SF1 sets it)",
        "SV0" => "a shared vec4 program's uniform, unset (its sibling SV1 sets it)",
        "SV1" => "positive control, vec4: a sibling's set value against the reference (ratio 2)",
        _ => unreachable!(),
    }
}

/// A card's bitmap (its MTR's name, its node's).
fn bitmap(name: &str) -> String {
    format!("mgq_{}", name.to_ascii_lowercase())
}

/// The cards as paper D's ([`super::item6d`]): pair `k` in row `k / 2`,
/// the inner or outer place, west then east.
fn cards() -> Vec<Card> {
    let v = camera();
    let step = D_SIDE + D_GAP;
    let mut out = Vec::new();
    for (k, (west, east)) in PAIRS.iter().enumerate() {
        let (row, outer) = ((k / 2) as f32, k % 2 == 1);
        let mid = if outer { 1.5 * step } else { 0.5 * step };
        let y0 = v.feet.y + D_AHEAD + row * step;
        let p = |x: f32, y: f32| Vec3::new(v.feet.x + x, y, GROUND_Z);
        let (x0, x1) = (-mid - D_SIDE / 2.0, -mid + D_SIDE / 2.0);
        for (name, (a, b)) in [(west, (x0, x1)), (east, (-x1, -x0))] {
            out.push(Card {
                name: (*name).into(),
                paper: 'D',
                quad: [p(a, y0), p(b, y0), p(b, y0 + D_SIDE), p(a, y0 + D_SIDE)],
                read: true,
            });
        }
    }
    out
}

/// The bodies' stand-ins ([`STAND_IN`]), after the cards: scenery of view
/// 2, never read, never built.
fn stand_ins() -> Vec<Card> {
    let (half, depth, high) = STAND_IN;
    let mut out = Vec::new();
    for k in 0..BODIES.len() {
        let at = body_at(k);
        for (n, dy) in [-depth, depth].iter().enumerate() {
            let p = |x: f32, z: f32| Vec3::new(at.x + x, at.y + dy, z);
            out.push(Card {
                name: format!("body{k}{n}"),
                paper: 'Q',
                quad: [p(-half, 0.0), p(half, 0.0), p(half, high), p(-half, high)],
                read: false,
            });
        }
    }
    out
}

const MIRRORED: [[f32; 2]; 4] = [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
const PLAIN_UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// The layout at both cameras: the cards (indices 0 to 11), then the
/// stand-ins.
fn layout() -> Layout {
    let mut all = cards();
    all.extend(stand_ins());
    layout_of(all, &[camera(), bodies_view()])
}

/// A pixel's mirror image about the picture's middle column.
fn mirror(i: usize) -> usize {
    let w = SIZE.0 as usize;
    let (x, y) = (i % w, i / w);
    y * w + (w - 1 - x)
}

/// The pixels compared for pair `k`: each of the west card's (eroded)
/// whose mirror image is the east card's (eroded).
fn compared(l: &Layout, k: usize) -> Vec<usize> {
    let vl = &l.views[0];
    let (w, e) = (&vl.masks[2 * k], &vl.masks[2 * k + 1]);
    w.iter().copied().filter(|&i| e.binary_search(&mirror(i)).is_ok()).collect()
}

fn largest(p: [u8; 3]) -> u8 {
    p[0].max(p[1]).max(p[2])
}

/// The ratio of `pixels`' mean largest channel to their mirror images';
/// NaN where the mirror images are darker than [`DARK`] on average.
fn ratio(img: &Rgba, pixels: &[usize]) -> f32 {
    let (mut w, mut e) = (0f64, 0f64);
    for &i in pixels {
        w += largest(px(img, i)) as f64;
        e += largest(px(img, mirror(i))) as f64;
    }
    if pixels.is_empty() || e < DARK * pixels.len() as f64 { f32::NAN } else { (w / e) as f32 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum QRead {
    Zero,
    Initializer,
    Sibling,
    CantTell,
}

impl QRead {
    fn of(r: f32) -> QRead {
        if r.is_nan() {
            QRead::CantTell
        } else if r < ZERO_UNDER {
            QRead::Zero
        } else if (INIT_BAND.0..=INIT_BAND.1).contains(&r) {
            QRead::Initializer
        } else if r >= SIBLING_FROM {
            QRead::Sibling
        } else {
            QRead::CantTell
        }
    }

    fn word(self) -> &'static str {
        match self {
            QRead::Zero => "zero",
            QRead::Initializer => "initializer",
            QRead::Sibling => "sibling's value",
            QRead::CantTell => "can't tell",
        }
    }
}

/// The cards' two pictures read: the camera of each, then every pair on
/// both (read where both agree, else "unsteady"); void unless both
/// controls read a sibling's value.
fn judge(l: &Layout, pics: &[Rgba; 2]) -> (Verdict, Vec<String>) {
    let vl = &l.views[0];
    let mut lines = Vec::new();
    for (j, img) in pics.iter().enumerate() {
        match markers_check(img, vl) {
            Ok(line) => lines.push(format!("D picture {}: {line}", j + 1)),
            Err(line) => {
                lines.push(format!("D picture {}: {line}: NOT the view's camera", j + 1));
                return (Verdict::Void("D's camera".into()), lines);
            }
        }
    }
    let mut void = Vec::new();
    for (k, (west, east)) in PAIRS.iter().enumerate() {
        let pixels = compared(l, k);
        let (r1, r2) = (ratio(&pics[0], &pixels), ratio(&pics[1], &pixels));
        let read = (QRead::of(r1) == QRead::of(r2)).then_some(QRead::of(r1));
        let word = read.map_or("unsteady", QRead::word);
        lines.push(format!(
            "D {west}/{east}: {word} (ratios {r1:.3}, {r2:.3}; {} px compared)",
            pixels.len()
        ));
        if CONTROLS.contains(&k) && read != Some(QRead::Sibling) {
            void.push(format!("the control {west}/{east} is not a sibling's value"));
        }
    }
    if void.is_empty() { (Verdict::Judged, lines) } else { (Verdict::Void(void.join("; ")), lines) }
}

// ---------------------------------------------------------------------------
// View 2's reading.

fn in_gui(i: usize) -> bool {
    let (x, y) = ((i % SIZE.0 as usize) as i32, (i / SIZE.0 as usize) as i32);
    GUI.iter().any(|g| x >= g[0] && x < g[2] && y >= g[1] && y < g[3])
}

/// The mask ([`LEVELS`], [`ERODE`], off the interface), sorted.
fn bodies_mask(held: &Rgba, zeroed: &Rgba) -> Vec<usize> {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let mut on: Vec<bool> = (0..w * h)
        .map(|i| {
            let (a, b) = (px(held, i), px(zeroed, i));
            !in_gui(i) && (0..3).any(|c| a[c].abs_diff(b[c]) >= LEVELS)
        })
        .collect();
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

/// The bodies' regions: the picture's west and east halves.
const REGIONS: [&str; 2] = ["Q west (15100)", "Q east (15101)"];

fn region_of(i: usize) -> usize {
    usize::from(i % SIZE.0 as usize >= SIZE.0 as usize / 2)
}

fn mean(img: &Rgba, pixels: &[usize]) -> [f32; 3] {
    let mut s = [0f64; 3];
    for &i in pixels {
        let p = px(img, i);
        for c in 0..3 {
            s[c] += p[c] as f64;
        }
    }
    let n = pixels.len().max(1) as f64;
    s.map(|v| (v / n) as f32)
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f32>().sqrt()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BodyRead {
    Held,
    Zeroed,
    CantTell,
}

impl BodyRead {
    /// Nearer one by half the distance to the other.
    fn of(client: [f32; 3], held: [f32; 3], zeroed: [f32; 3]) -> BodyRead {
        let (dh, dz) = (dist(client, held), dist(client, zeroed));
        if dh < dz / 2.0 {
            BodyRead::Held
        } else if dz < dh / 2.0 {
            BodyRead::Zeroed
        } else {
            BodyRead::CantTell
        }
    }

    fn word(self) -> &'static str {
        match self {
            BodyRead::Held => "nearer held",
            BodyRead::Zeroed => "nearer zeroed",
            BodyRead::CantTell => "can't tell",
        }
    }
}

/// View 2's lines: the camera of each picture, the mask, each body's
/// reading on both pictures (unsteady where they disagree). Never voids
/// the start.
fn judge_bodies(l: &Layout, pics: &[Rgba; 2], held: &Rgba, zeroed: &Rgba) -> Vec<String> {
    let vl = &l.views[1];
    let mut lines = Vec::new();
    for (j, img) in pics.iter().enumerate() {
        match markers_check(img, vl) {
            Ok(line) => lines.push(format!("Q picture {}: {line}", j + 1)),
            Err(line) => {
                lines.push(format!("Q picture {}: {line}: NOT the view's camera", j + 1));
                lines.push("Q: not read (its camera)".into());
                return lines;
            }
        }
    }
    let mask = bodies_mask(held, zeroed);
    if mask.len() < MASK_LEAST {
        lines.push(format!("Q: can't decide ({} mask px, under {MASK_LEAST})", mask.len()));
        return lines;
    }
    lines.push(format!("Q mask: {} px", mask.len()));
    for (k, name) in REGIONS.iter().enumerate() {
        let px: Vec<usize> = mask.iter().copied().filter(|&i| region_of(i) == k).collect();
        if px.len() < REGION_LEAST {
            lines
                .push(format!("{name}: can't decide ({} mask px, under {REGION_LEAST})", px.len()));
            continue;
        }
        let (h, z) = (mean(held, &px), mean(zeroed, &px));
        let c = [mean(&pics[0], &px), mean(&pics[1], &px)];
        let r = c.map(|c| BodyRead::of(c, h, z));
        let word = if r[0] == r[1] { r[0].word() } else { "unsteady" };
        let f = |v: [f32; 3]| format!("({:.1}, {:.1}, {:.1})", v[0], v[1], v[2]);
        lines.push(format!(
            "{name}: {word} ({} px; client {} then {}, held {}, zeroed {})",
            px.len(),
            f(c[0]),
            f(c[1]),
            f(h),
            f(z)
        ));
    }
    lines
}

// ---------------------------------------------------------------------------
// The module.

/// The custom programs: the game's `vslit_sm` as [`VS`], and each of
/// [`PROGRAMS`] the game's `fslit_sm` with its uniform's declaration
/// before its `main` and [`factor`] for [`OUT`]. `None` without them.
fn shaders(game: &GameData) -> Option<Vec<(String, Vec<u8>)>> {
    let read = |name: &str| {
        let src = game.resman.get_named(name, ResType::SHD).ok()?;
        Some(String::from_utf8_lossy(&src).replace("\r\n", "\n"))
    };
    let vs = read("vslit_sm")?;
    let fs = read("fslit_sm")?;
    assert_eq!(fs.matches(OUT).count(), 1, "fslit_sm's output line");
    let main = "void main";
    assert_eq!(fs.matches(main).count(), 1, "fslit_sm's main");
    let mut out = vec![(format!("{VS}.shd"), vs.into_bytes())];
    for p in PROGRAMS {
        let text =
            fs.replace(OUT, &factor(p)).replace(main, &format!("{}\n\n{main}", declaration(p)));
        out.push((format!("{p}.shd"), text.into_bytes()));
    }
    Some(out)
}

/// The scratch override's own files (none the builder's): the markers',
/// the cards' model and MTRs (`zeroed` or as built), the lamp, the
/// programs.
fn override_files(game: &GameData, l: &Layout, zeroed: bool) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for c in ['G', 'Y', 'C'] {
        files.push((
            format!("mgcr_{}.tga", c.to_ascii_lowercase()),
            flat_tga(8, 8, rgb_of(c).unwrap()),
        ));
    }
    let mut names = Vec::new();
    for m in l.all_markers() {
        let name = model_name(&m);
        if !names.contains(&name) {
            files.push((format!("{name}.mdl"), square_model(&m).into_bytes()));
            names.push(name);
        }
    }
    let v = camera();
    let at = Vec3::new(v.feet.x, v.feet.y, 0.0);
    let mut nodes = Vec::new();
    for (k, c) in l.cards.iter().filter(|c| c.paper == 'D').enumerate() {
        let uvs = if k % 2 == 1 { MIRRORED } else { PLAIN_UV };
        let b = bitmap(&c.name);
        nodes.push(quad_node_uv(&b, CARDS_MODEL, c.quad.map(|p| p - at), &b, false, uvs));
        files.push((format!("{b}.mtr"), mtr(&c.name, zeroed).into_bytes()));
    }
    files.push((
        format!("{CARDS_MODEL}.mdl"),
        super::batch4::probe_model(CARDS_MODEL, &nodes).into_bytes(),
    ));
    files.push((format!("{D_LAMP}.mdl"), lamp_model().into_bytes()));
    files.extend(shaders(game).expect("vslit_sm and fslit_sm"));
    files
}

/// The builder's own programs' names (its `.shd` files).
fn builder_programs(files: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(files)
        .unwrap()
        .flatten()
        .filter_map(|f| {
            let name = f.file_name().to_string_lossy().to_ascii_lowercase();
            name.strip_suffix(".shd").map(str::to_string)
        })
        .collect();
    out.sort();
    out
}

/// A builder's MTR zeroed: its file name, the lines added.
#[derive(Clone, Debug)]
struct ZeroedMtr {
    file: String,
    lines: Vec<String>,
}

/// Each of the builder's MTRs that names one of its own programs, with a
/// `parameter` line of zeros for every uniform its programs (assembled
/// through `game`'s load order, includes resolved) declare with an
/// initializer, in the builder's own `.shd` files, and the MTR doesn't
/// set (names compared as Moonglow and the MTR reader compare them,
/// case ignored). Sorted by file.
fn zeroed_builder(game: &GameData, files: &Path) -> Vec<ZeroedMtr> {
    let own = builder_programs(files);
    // (The names the builder's files themselves declare with a value.)
    let mut declared: Vec<String> = Vec::new();
    for p in &own {
        let text = std::fs::read(files.join(format!("{p}.shd"))).unwrap();
        for (name, _) in mg_shader::uniform_defaults(&String::from_utf8_lossy(&text)) {
            if !declared.contains(&name) {
                declared.push(name);
            }
        }
    }
    let pre = mg_shader::Preamble::default();
    let mut cache: HashMap<String, Vec<(String, mg_shader::UniformDefault)>> = HashMap::new();
    let mut out = Vec::new();
    let mut mtrs: Vec<PathBuf> = std::fs::read_dir(files)
        .unwrap()
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mtr")))
        .collect();
    mtrs.sort();
    for path in mtrs {
        let m = mg_image::mtr::Mtr::parse(&std::fs::read(&path).unwrap());
        let stages =
            [(&m.shader_vs, mg_shader::Stage::Vertex), (&m.shader_fs, mg_shader::Stage::Fragment)];
        let mut lines = Vec::new();
        let mut any = false;
        for (name, stage) in stages {
            let Some(name) = name.as_deref().filter(|n| own.iter().any(|o| o == n)) else {
                continue;
            };
            any = true;
            let defaults = cache.entry(name.to_string()).or_insert_with(|| {
                let a = mg_shader::assemble(name, stage, &pre, &game.resman)
                    .unwrap_or_else(|e| panic!("{name}: {e:?}"));
                mg_shader::uniform_defaults(&a.text)
            });
            for (u, d) in defaults.iter() {
                let set = m.params.iter().any(|(n, _)| n.eq_ignore_ascii_case(u));
                if set || !declared.contains(u) {
                    continue;
                }
                let line = match d {
                    mg_shader::UniformDefault::Float(v) => {
                        format!("parameter float {u} {}", vec!["0"; v.len()].join(" "))
                    }
                    mg_shader::UniformDefault::Int(_) => format!("parameter int {u} 0"),
                };
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
        }
        if any {
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push(ZeroedMtr { file, lines });
        }
    }
    out
}

/// A builder's MTR's text with its zero lines added (in its own line
/// endings).
fn zeroed_text(original: &[u8], lines: &[String]) -> Vec<u8> {
    let text = String::from_utf8_lossy(original);
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut s = text.trim_end().to_string();
    for l in lines {
        s += nl;
        s += l;
    }
    s += nl;
    s.into_bytes()
}

/// Links `from` at `to` (a copy where no link can be made). Never written
/// through afterwards.
fn link(from: &Path, to: &Path) {
    if std::fs::hard_link(from, to).is_err() {
        std::fs::copy(from, to).unwrap();
    }
}

/// The builder's appearance.2da with rows 1 and 6 the game's own, column
/// by column (the player, the client's default elf, is row 1: the
/// builder's row gives it race V's model, which the files lack, and a
/// HEIGHT of 2 against the game's 1.75, which moves the client's camera;
/// the first start was void by it).
pub(super) fn appearance_table(files: &Path) -> Vec<u8> {
    let root = mg_testkit::nwn_root().unwrap();
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let stock = game.resman.get_named("appearance", ResType::TWODA).unwrap();
    let stock = String::from_utf8_lossy(&stock).replace("\r\n", "\n");
    let table = std::fs::read_to_string(files.join("appearance.2da")).unwrap();
    let cells = |l: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = l.trim_start();
        while !rest.is_empty() {
            let end = if let Some(r) = rest.strip_prefix('"') {
                r.find('"').map_or(rest.len(), |i| i + 2)
            } else {
                rest.find(char::is_whitespace).unwrap_or(rest.len())
            };
            out.push(rest[..end].to_string());
            rest = rest[end..].trim_start();
        }
        out
    };
    let header = |t: &str| -> Vec<String> {
        t.lines().filter(|l| !l.trim().is_empty()).nth(1).map(cells).unwrap_or_default()
    };
    let (theirs, ours) = (header(&table), header(&stock));
    let stock_row = |n: &str| -> Vec<String> {
        stock.lines().map(cells).find(|c| c.first().map(String::as_str) == Some(n)).unwrap()
    };
    let rows: Vec<String> = table
        .lines()
        .map(|l| {
            let c = cells(l);
            match c.first().map(String::as_str) {
                Some(n @ ("1" | "6")) if c.len() == theirs.len() + 1 => {
                    let st = stock_row(n);
                    let mut out = vec![n.to_string()];
                    for (k, col) in theirs.iter().enumerate() {
                        let v = ours.iter().position(|o| o.eq_ignore_ascii_case(col));
                        out.push(v.map_or_else(|| c[k + 1].clone(), |i| st[i + 1].clone()));
                    }
                    out.join(" ")
                }
                _ => l.to_string(),
            }
        })
        .collect();
    (rows.join("\r\n") + "\r\n").into_bytes()
}

/// The start's module, built in the scratch folder `client_reading_item6q_{tag}`.
struct Built {
    r: Reading,
    /// placeables.2da's row of the cards' placeable.
    cards_row: u32,
    /// The builder's files (view 2 is built only with them), and its
    /// zeroed MTRs.
    builder: Option<PathBuf>,
    zeroed: Vec<ZeroedMtr>,
}

fn build(l: &Layout, tag: &str) -> Built {
    let root = mg_testkit::nwn_root().expect("the game (NWN_ROOT)");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut files = override_files(&base, l, false);
    let mut models: Vec<String> = vec![CARDS_MODEL.into(), D_LAMP.into()];
    for m in l.all_markers() {
        let name = model_name(&m);
        if !models.contains(&name) {
            models.push(name);
        }
    }
    let rows: Vec<(&str, u8)> = models.iter().map(|m| (m.as_str(), 0)).collect();
    let (placeables, first) = placeables_with(&base, &rows);
    files.push(("placeables.2da".into(), placeables.into_bytes()));
    let mut r = Reading::new(&format!("item6q_{tag}"), TILESET, lighting(), &as_refs(&files));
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
    let v = camera();
    r.place(row(CARDS_MODEL), [v.feet.x, v.feet.y, 0.0], 0.0, &fixed);
    r.place(row(D_LAMP), [v.feet.x, v.feet.y, 0.0], 0.0, &fixed);
    for m in l.all_markers() {
        r.place(row(&model_name(&m)), [m.at.x, m.at.y, 0.0], 0.0, &fixed);
    }
    let builder = mg_testkit::builder_files(BUILDER);
    let mut zeroed = Vec::new();
    if let Some(dir) = &builder {
        let over = r.dir.join("user/override");
        for f in std::fs::read_dir(dir).unwrap().flatten() {
            let to = over.join(f.file_name());
            assert!(!to.exists(), "{}: the builder's file and ours", to.display());
            if f.file_name() != "appearance.2da" {
                link(&f.path(), &to);
            }
        }
        // (A file of its own: the builder's is left as it is.)
        std::fs::write(over.join("appearance.2da"), appearance_table(dir)).unwrap();
        r.game = GameData::open(&GameInstall::new(&root, Some(r.dir.join("user")), "en")).unwrap();
        for (k, (appearance, _)) in BODIES.iter().enumerate() {
            let at = body_at(k);
            put_object(
                &mut r,
                ResType::UTC,
                "nw_commale",
                "Creature List",
                [at.x, at.y, 0.0],
                // (A placement's rotation is the facing less 90 degrees: facing 270.)
                180.0,
                &[
                    ("Appearance_Type", Value::Word(*appearance)),
                    ("Phenotype", Value::Int(0)),
                    ("Gender", Value::Byte(0)),
                    ("Tag", Value::String(BODY_TAGS[k].as_bytes().to_vec())),
                ],
            );
        }
        if let Some(list) = r.git.root.list_mut("Creature List") {
            for c in list.iter_mut() {
                // (As custom_body.rs: a bare body's parts, no equipment,
                // no scripts.)
                let row = c.integer("Appearance_Type").unwrap_or(6) as u16;
                for f in mg_preview::CreatureLook::new(row).to_utc().fields {
                    c.set(&f.label.to_string_lossy(), f.value);
                }
                c.set("Equip_ItemList", Value::List(Vec::new()));
                let scripts: Vec<String> = c
                    .fields
                    .iter()
                    .map(|f| f.label.to_string_lossy())
                    .filter(|l| l.starts_with("Script"))
                    .collect();
                for label in scripts {
                    c.set(&label, Value::resref(ResRef::EMPTY));
                }
            }
        }
        zeroed = zeroed_builder(&r.game, dir);
    }
    r.save(&script(builder.is_some()), SETTINGS);
    Built { r, cards_row: row(CARDS_MODEL), builder, zeroed }
}

/// The entry script: the player invisible, the camera locked, parked on
/// the bodies at [`PARK`] (their textures read while nothing is taken),
/// `MG_READY` at [`READY`], the cards' view at [`CARDS_AT`], the bodies'
/// at [`BODIES_AT`] (the player moved to the view's feet, the camera a
/// second later, `MG_VIEW` [`SAID`] after), the bodies' places, the
/// client's version.
fn script(bodies: bool) -> String {
    let objs: String = if bodies {
        BODY_TAGS.iter().map(|t| format!("    DelayCommand(3.5, Obj(\"{t}\"));\n")).collect()
    } else {
        String::new()
    };
    let call = |at: f32, v: &View, name: char, say: bool| {
        format!(
            "    DelayCommand({at:.1}, View(\"{name}\", {:.2}, {:.2}, {:.1}, {:.1}, {:.1}, {}));\n",
            v.feet.x,
            v.feet.y,
            v.facing,
            v.distance,
            v.pitch,
            if say { "TRUE" } else { "FALSE" }
        )
    };
    let (d, q) = (camera(), bodies_view());
    let views = call(PARK, &q, 'P', false)
        + &call(CARDS_AT, &d, 'D', true)
        + &call(BODIES_AT, &q, 'Q', true);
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
void View(string name, float x, float y, float facing, float distance, float pitch, int say)
{{
    object pc = GetFirstPC();
    AssignCommand(pc, ClearAllActions());
    AssignCommand(pc, JumpToLocation(Location(GetArea(pc), Vector(x, y, 0.0), facing)));
    DelayCommand(1.0, AssignCommand(pc, SetCameraFacing(facing, distance, pitch, CAMERA_TRANSITION_TYPE_SNAP)));
    if (say) DelayCommand({SAID:.1}, Say(name));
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
{objs}    DelayCommand({READY:.1}, Log("MG_READY"));
{views}    DelayCommand({DONE:.1}, Log("MG_DONE"));
}}
"#
    )
}

// ---------------------------------------------------------------------------
// Moonglow's side.

/// Moonglow's pictures, with the game's shaders: the cards' view as built,
/// zeroed and without the cards; the bodies' view held and zeroed (with
/// the builder's files).
struct Moonglow {
    d: Rgba,
    d_zeroed: Rgba,
    d_bare: Rgba,
    q: Option<[Rgba; 2]>,
}

/// The pictures view 2 is judged with, in a start's folder.
const Q_HELD: &str = "moonglow_q_held_on.png";
const Q_ZEROED: &str = "moonglow_q_zeroed_on.png";

/// The zeroed override, a scratch folder of its own: every file of the
/// built one linked, but the cards' MTRs zeroed and the builder's
/// [`zeroed_builder`] ones, written as files of their own.
fn zeroed_game(l: &Layout, built: &Built, tag: &str) -> GameData {
    let root = mg_testkit::nwn_root().unwrap();
    let dir = scratch_dir(&format!("client_reading_item6q_{tag}_zeroed"));
    let over = dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut own: Vec<(String, Vec<u8>)> =
        override_files(&base, l, true).into_iter().filter(|(n, _)| n.ends_with(".mtr")).collect();
    if let Some(files) = &built.builder {
        for z in &built.zeroed {
            own.push((
                z.file.clone(),
                zeroed_text(&std::fs::read(files.join(&z.file)).unwrap(), &z.lines),
            ));
        }
    }
    let from = built.r.dir.join("user/override");
    for f in std::fs::read_dir(&from).unwrap().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if !own.iter().any(|(n, _)| *n == name) {
            link(&f.path(), &over.join(&name));
        }
    }
    for (name, data) in &own {
        std::fs::write(over.join(name), data).unwrap();
    }
    GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap()
}

fn moonglow(l: &Layout, built: &Built, tag: &str, to: &Path) -> Option<Moonglow> {
    let root = mg_testkit::nwn_root().unwrap();
    let r = &built.r;
    let game = GameData::open(&GameInstall::new(&root, Some(r.dir.join("user")), "en")).unwrap();
    let zeroed = zeroed_game(l, built, tag);
    let mut bare_git = r.git.clone();
    let list: Vec<_> = bare_git
        .root
        .list("Placeable List")
        .unwrap_or_default()
        .iter()
        .filter(|p| !matches!(p.get("Appearance"), Some(Value::Dword(a)) if *a == built.cards_row))
        .cloned()
        .collect();
    bare_git.root.set("Placeable List", Value::List(list));
    let draw = |game: &GameData, git: &Gff, v: View, name: &str| -> Option<Rgba> {
        Some(moonglow_at(to, game, &r.are, git, &|_| v.camera(), SIZE, None, &no_grass, name)?.1)
    };
    let (d, q) = (camera(), bodies_view());
    let q = match built.builder {
        Some(_) => Some([
            draw(&game, &r.git, q, "moonglow_q_held")?,
            draw(&zeroed, &r.git, q, "moonglow_q_zeroed")?,
        ]),
        None => None,
    };
    Some(Moonglow {
        d: draw(&game, &r.git, d, "moonglow_d")?,
        d_zeroed: draw(&zeroed, &r.git, d, "moonglow_d_zeroed")?,
        d_bare: draw(&game, &bare_git, d, "moonglow_d_bare")?,
        q,
    })
}

/// Moonglow's pictures checked: the markers of every picture, nothing
/// drawn off the cards, the controls' headroom, each pair as built read
/// as `as_built` says and zeroed as [`ZEROED`]; view 2's mask and readings
/// reported. The lines of what was found.
fn check_moonglow(l: &Layout, m: &Moonglow, as_built: &[QRead; 6]) -> (bool, Vec<String>) {
    let mut ok = true;
    let mut lines = Vec::new();
    let mut pics = vec![("D as built", &m.d, 0), ("D zeroed", &m.d_zeroed, 0)];
    if let Some([h, z]) = &m.q {
        pics.extend([("Q held", h, 1), ("Q zeroed", z, 1)]);
    }
    for (what, img, k) in pics {
        match markers_check(img, &l.views[k]) {
            Ok(line) => lines.push(format!("{what}: {line}")),
            Err(line) => {
                lines.push(format!("{what}: {line}: FAILS"));
                ok = false;
            }
        }
    }
    let ids = render(&scene_tris(&l.cards, &l.all_markers()), &camera().vp());
    let cards = cards().len() as u16;
    let near_card: Vec<bool> = (0..ids.len())
        .map(|i| {
            let (x, y) = ((i % SIZE.0 as usize) as i64, (i / SIZE.0 as usize) as i64);
            (-2i64..=2).any(|dy| {
                (-2i64..=2).any(|dx| {
                    let (nx, ny) = (x + dx, y + dy);
                    (0..SIZE.0 as i64).contains(&nx)
                        && (0..SIZE.1 as i64).contains(&ny)
                        && ids[(ny * SIZE.0 as i64 + nx) as usize] < cards
                })
            })
        })
        .collect();
    let off = (0..ids.len())
        .filter(|&i| {
            !near_card[i] && (0..3).any(|c| px(&m.d, i)[c].abs_diff(px(&m.d_bare, i)[c]) > 6)
        })
        .count();
    lines.push(format!("D: {off} px drawn off the cards' pixels"));
    ok &= off <= 200;
    for k in CONTROLS {
        let pixels = compared(l, k);
        let levels: Vec<u8> = pixels.iter().map(|&i| largest(px(&m.d, i))).collect();
        let white = levels.iter().filter(|&&v| v >= WHITE_LEVEL).count();
        let top = levels.iter().copied().max().unwrap_or(0);
        let mean = levels.iter().map(|&v| v as f64).sum::<f64>() / levels.len().max(1) as f64;
        lines.push(format!(
            "D {} (control, west): largest channel mean {mean:.1}, most {top}, {white} of {} at {WHITE_LEVEL} or more",
            PAIRS[k].0,
            levels.len()
        ));
        ok &= (white as f32) <= HEADROOM * levels.len() as f32;
    }
    for (k, (west, east)) in PAIRS.iter().enumerate() {
        let pixels = compared(l, k);
        let (b, z) = (ratio(&m.d, &pixels), ratio(&m.d_zeroed, &pixels));
        lines.push(format!(
            "D {west}/{east} ({} px compared): as built {b:.3} ({}), zeroed {z:.3} ({})",
            pixels.len(),
            QRead::of(b).word(),
            QRead::of(z).word()
        ));
        ok &= QRead::of(b) == as_built[k] && QRead::of(z) == ZEROED[k];
    }
    match &m.q {
        None => lines.push("Q: skipped (the builder's files are not on this machine)".into()),
        Some([h, z]) => {
            // (Each read as the client: held reads held, zeroed zeroed.)
            for (what, img) in [("held", h), ("zeroed", z)] {
                let pair = [img.clone(), img.clone()];
                for line in judge_bodies(l, &pair, h, z).into_iter().skip(2) {
                    lines.push(format!("Moonglow {what} as the client: {line}"));
                }
            }
        }
    }
    (ok, lines)
}

// ---------------------------------------------------------------------------
// The register.

fn register(l: &Layout, game: Option<&GameData>, zeroed: Option<&[ZeroedMtr]>) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# Item 6, paper D, Q2: what does an unset uniform with an initializer read? (the GO word {GO})\n"
    );
    let _ = writeln!(s, "picture {}x{}; one start, two views:", SIZE.0, SIZE.1);
    for (k, v) in [camera(), bodies_view()].iter().enumerate() {
        let _ = writeln!(
            s,
            "view {} ({}): feet ({:.2}, {:.2}), facing {}, distance {}, pitch {}; eye {:.3?}; {} markers",
            v.paper,
            if k == 0 { "the cards, paper D's view" } else { "the builder's bodies" },
            v.feet.x,
            v.feet.y,
            v.facing,
            v.distance,
            v.pitch,
            v.camera().eye.to_array(),
            l.views[k].markers.len()
        );
    }
    let _ = writeln!(
        s,
        "area: paper D's ({TILESET} 4x4, white ambient, no sun, tiles {PLAIN:?} given tile {PLAIN_FROM:?}'s, \
         Moonglow's grass off); placeables: the cards, the lamp (light radius {D_LIGHT_RADIUS} at {D_LIGHT_AT:?} \
         over D's feet) and the markers; creatures: the two bodies (view 2)"
    );
    let _ = writeln!(
        s,
        "timeline (s after entry): the camera parked on view Q's at {PARK} (no MG_VIEW line), MG_READY at \
         {READY}, view D at {CARDS_AT}, view Q at {BODIES_AT} (each: the player jumped, the camera a second \
         later, MG_VIEW {SAID} s after), MG_DONE at {DONE}; tries every {TRY_EVERY:?} from MG_VIEW for at most \
         {TRY_FOR:?}, two in a row whose markers agree are the view's pictures 1 and 2"
    );
    let _ = writeln!(
        s,
        "camera check as item 6's: at least {} markers found, each within 2 px",
        super::item6::MARKERS_LEAST
    );
    let _ = writeln!(s, "\n## View D: the cards");
    let _ = writeln!(
        s,
        "pairs as paper D's: two cards {D_SIDE} m square, mirrored about the camera's middle line, the east \
         card's texture coordinates mirrored; texture {TEXTURE}; a west pixel (eroded {ERODE} px) read against \
         its mirror image (column 1023 - x) where that is the east card's (eroded) too"
    );
    let _ = writeln!(
        s,
        "reading: r = the west pixels' mean largest channel / their mirror images' (can't tell where the \
         mirror images' mean is under {DARK}); r < {ZERO_UNDER} zero, {} <= r <= {} initializer, r >= \
         {SIBLING_FROM} sibling's value, else can't tell; in each of the two pictures, read where both agree, \
         else unsteady. Void unless both controls ({}/{} and {}/{}) read sibling's value and the markers pass. \
         A void is reported, never retried without a new word.",
        INIT_BAND.0, INIT_BAND.1, PAIRS[0].0, PAIRS[0].1, PAIRS[5].0, PAIRS[5].1
    );
    let _ = writeln!(
        s,
        "what each unset card's reading means: zero, the client gives the uniform 0 where the MTR doesn't set \
         it; initializer, it keeps the source's {INIT}; sibling's value, a shared program keeps the {SIBLING} a \
         sibling's MTR set (SF0 and SV0 only; a lone card can't read it)"
    );
    let _ = writeln!(
        s,
        "uniform names by role, so a value kept by name can't pass between roles: the lone programs declare \
         MgGainL / MgTintL, which no card's MTR sets; the shared ones MgGainS / MgTintS, which only SF1 and SV1 \
         set ({SIBLING}); the reference ones MgGainR / MgTintR, set to {INIT}. The only value that could leak by \
         name is the siblings' {SIBLING} onto SF0 and SV0, which reads sibling's value, never initializer"
    );
    let _ = writeln!(
        s,
        "Moonglow's side, registered: as built {:?}; zeroed (each unset card's MTR spelling out 0, an override \
         of its own) {:?}; the controls' west pixels at most {HEADROOM} at {WHITE_LEVEL} or more; no start \
         where it fails",
        AS_BUILT.map(QRead::word),
        ZEROED.map(QRead::word)
    );
    for (k, (west, east)) in PAIRS.iter().enumerate() {
        let _ = writeln!(s, "{west}/{east}: {} ({} px compared)", asks(west), compared(l, k).len());
        for c in [west, east] {
            let (p, v) = card(c);
            let _ = writeln!(
                s,
                "  {c} ({}.mtr, program {p}, {}): {:?}; zeroed {:?}",
                bitmap(c),
                v.map_or("unset".to_string(), |v| format!("sets {v}")),
                mtr(c, false),
                mtr(c, true)
            );
        }
    }
    let vl = &l.views[0];
    for (n, c) in l.cards.iter().filter(|c| c.paper == 'D').enumerate() {
        let q = c.quad.map(|p| format!("({:.3}, {:.3}, {:.3})", p.x, p.y, p.z));
        let _ = writeln!(
            s,
            "card {} {}: {} px ({} eroded), box {:?}{}",
            c.name,
            q.join(" "),
            vl.whole[n],
            vl.masks[n].len(),
            bounds(&vl.masks[n]),
            if n % 2 == 1 { ", texture mirrored" } else { "" }
        );
    }
    for m in &vl.markers {
        let _ =
            writeln!(s, "marker {} at ({:.2}, {:.2}) side {:.2}", m.color, m.at.x, m.at.y, m.side);
    }
    let _ = writeln!(s, "\n## The programs");
    let _ = writeln!(
        s,
        "{VS}.shd: the game's vslit_sm as it is; each fragment program the game's fslit_sm with its \
         declaration before `void main` and `{OUT}` replaced:"
    );
    for p in PROGRAMS {
        let _ = writeln!(s, "  {p}.shd: `{}`, `{}`", declaration(p), factor(p));
    }
    if let Some(game) = game
        && let Some(sh) = shaders(game)
    {
        for (name, data) in &sh {
            let _ = writeln!(s, "  {name} {}", hex(data));
        }
    }
    let q = bodies_view();
    let _ = writeln!(s, "\n## View Q: the builder's bodies (corroboration only)");
    for (k, (appearance, dx)) in BODIES.iter().enumerate() {
        let at = body_at(k);
        let _ = writeln!(
            s,
            "body {} ({}): appearance {appearance}, a commoner (nw_commale) male, phenotype 0, a bare \
             body's parts (CreatureLook), no equipment, no scripts, at ({:.2}, {:.2}) ({dx} m east of Q's feet, \
             {BODY_AHEAD} m north), facing 270",
            k, BODY_TAGS[k], at.x, at.y
        );
    }
    let _ = writeln!(
        s,
        "the builder's files ({BUILDER}) linked into the scratch override; its appearance.2da a file of our own \
         with rows 1 and 6 the game's own, column by column (the builder's row 1, the player's, moved the camera: \
         HEIGHT 2 against 1.75); stand-ins for the layout {STAND_IN:?} \
         (half width, before and behind, height) keep markers off the bodies; Q's feet ({:.2}, {:.2})",
        q.feet.x, q.feet.y
    );
    let _ = writeln!(
        s,
        "Moonglow's two pictures: held (as built, initializers kept) and zeroed (each of the builder's MTRs that \
         names one of its own programs given `parameter` lines of zeros for every uniform its programs declare \
         with an initializer in the builder's .shd files and the MTR doesn't set: below)"
    );
    let _ = writeln!(
        s,
        "reading: the mask, pixels where held and zeroed are {LEVELS} levels or more apart (the largest \
         channel), eroded {ERODE} px, off the interface {GUI:?}; under {MASK_LEAST} px view Q can't decide. \
         Each body (the picture's west and east halves) with {REGION_LEAST} mask px or more: the client's mean \
         color in it against held's and zeroed's (distance of the mean colors), nearer held where \
         |client - held| < |client - zeroed| / 2, nearer zeroed the reverse, else can't tell; in both pictures, \
         else unsteady. View Q never voids the start; its camera failing leaves it unread."
    );
    match zeroed {
        Some(z) => {
            for m in z {
                let _ = writeln!(s, "zeroed {}: {}", m.file, m.lines.join("; "));
            }
        }
        None => {
            let _ = writeln!(s, "(the zeroed MTRs are listed in the start's own register)");
        }
    }
    let _ = writeln!(s, "\n## The entry script\n{}", script(zeroed.is_some()));
    s
}

/// A start's folder judged: the register's hashes, the settings' camera
/// part, the log (the views' feet, the bodies' places), then [`judge`]
/// and [`judge_bodies`].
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
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    let value = |key: &str| log.lines().find_map(|l| l.split(key).nth(1)).map(str::trim);
    let numbers =
        |s: &str| s.split_whitespace().filter_map(|v| v.parse().ok()).collect::<Vec<f32>>();
    let at_feet = |v: &View| {
        let at = value(&format!("MG_VIEW {} ", v.paper)).map(numbers).unwrap_or_default();
        let want = [v.feet.x, v.feet.y, v.feet.z];
        (at.len() == 3 && at.iter().zip(want).all(|(a, b)| (a - b).abs() <= 0.01))
            .then_some(())
            .ok_or(at)
    };
    if let Err(at) = at_feet(&camera()) {
        return void(&format!("the player is not at D's feet ({at:?})"));
    }
    let two = |p: char| -> Result<[Rgba; 2], String> {
        let mut two = Vec::new();
        for n in [1, 2] {
            let f = dir.join(format!("{p}_{n}.png"));
            if !f.is_file() {
                return Err(format!("no picture {p}_{n}"));
            }
            let img = common::read_png(&f);
            if (img.width, img.height) != SIZE {
                return Err(format!("{p}_{n}'s size"));
            }
            two.push(img);
        }
        Ok(two.try_into().unwrap())
    };
    let d = match two('d') {
        Ok(d) => d,
        Err(why) => return void(&why),
    };
    let (v, mut lines) = judge(l, &d);
    lines.insert(0, format!("version {}", value("MG_VERSION ").unwrap_or("?")));
    // View 2: read only where everything it needs is there.
    let mut why = Vec::new();
    if let Err(at) = at_feet(&bodies_view()) {
        why.push(format!("the player is not at Q's feet ({at:?})"));
    }
    for (k, tag) in BODY_TAGS.iter().enumerate() {
        let o = value(&format!("MG_OBJ {tag} ")).map(numbers).unwrap_or_default();
        let at = body_at(k);
        if o.len() != 5 || o[0] != 1.0 || (o[1] - at.x).abs() > 0.05 || (o[2] - at.y).abs() > 0.05 {
            why.push(format!("{tag} is not where it was put ({o:?})"));
        }
    }
    let q = two('q').map_err(|w| why.push(w)).ok();
    let held = dir.join(Q_HELD).is_file().then(|| common::read_png(&dir.join(Q_HELD)));
    let zeroed = dir.join(Q_ZEROED).is_file().then(|| common::read_png(&dir.join(Q_ZEROED)));
    match (q, held, zeroed) {
        (Some(q), Some(h), Some(z)) if why.is_empty() => lines.extend(judge_bodies(l, &q, &h, &z)),
        (_, h, z) => {
            if h.is_none() || z.is_none() {
                why.push("Moonglow's pictures of view Q".into());
            }
            lines.push(format!("Q: not read ({})", why.join("; ")));
        }
    }
    (v, lines)
}

// ---------------------------------------------------------------------------
// The tests.

/// The self-test's cards picture: noise, each pair's east card a dark
/// pattern the same at mirrored places (give or take a level), its west
/// card the pattern times `ratio(k)`, the markers seen from `from`'s
/// camera.
fn doctored(l: &Layout, ratio_of: &dyn Fn(usize) -> f32, from: &View, seed: u64) -> Rgba {
    let mut img = noise(seed);
    let mut rng = fastrand::Rng::with_seed(seed + 100);
    let v = camera();
    let w = SIZE.0 as usize;
    for k in 0..PAIRS.len() {
        let pattern = |i: usize| {
            let (x, y) = (i % w, i / w);
            let d = x.min(w - 1 - x);
            let t = ((d / 7 + y / 5) % 6) as f32;
            [40.0 + t * 8.0, 35.0 + t * 6.0, 30.0 + t * 5.0]
        };
        for &i in &card_pixels(l, &v, 2 * k) {
            put(&mut img, i, pattern(i).map(|c| (c * ratio_of(k)).round().min(255.0) as u8));
        }
        for &i in &card_pixels(l, &v, 2 * k + 1) {
            let j = rng.f32() * 2.0 - 1.0;
            put(&mut img, i, pattern(i).map(|c| (c + j).round() as u8));
        }
    }
    paint_markers(&mut img, from, &l.views[0]);
    img
}

/// The ratio painted for a reading.
fn painted(r: QRead) -> f32 {
    match r {
        QRead::Zero => 0.05,
        QRead::Initializer => 1.0,
        QRead::Sibling => 2.0,
        QRead::CantTell => 0.5,
    }
}

/// The self-test's bodies pictures: held noise, zeroed 60 levels lighter
/// on the stand-ins' pixels (`small`: on a 30 px square alone), and the
/// client's (with Q's markers) as `read(k)` paints each half: held's,
/// zeroed's, or between.
fn doctored_bodies(
    l: &Layout,
    small: bool,
    read: &dyn Fn(usize) -> BodyRead,
    seed: u64,
) -> (Rgba, Rgba, Rgba) {
    let q = bodies_view();
    let held = noise(seed);
    let mut zeroed = held.clone();
    let first = cards().len();
    let ids = render(&scene_tris(&l.cards, &[]), &q.vp());
    let body: Vec<usize> = (0..ids.len())
        .filter(|&i| ids[i] != super::camera_refs::NOT_A_MARKER && ids[i] as usize >= first)
        .collect();
    let b = bounds(&body);
    let body: Vec<usize> = if small {
        let (x0, y0) = (b[0] as usize + 20, b[1] as usize + 20);
        (0..30).flat_map(|y| (0..30).map(move |x| (y0 + y) * SIZE.0 as usize + x0 + x)).collect()
    } else {
        body
    };
    for &i in &body {
        put(&mut zeroed, i, px(&held, i).map(|c| c.saturating_add(60)));
    }
    let mut client = held.clone();
    for i in 0..ids.len() {
        let (h, z) = (px(&held, i), px(&zeroed, i));
        let p = match read(region_of(i)) {
            BodyRead::Held => h,
            BodyRead::Zeroed => z,
            BodyRead::CantTell => [0, 1, 2].map(|c| ((h[c] as u16 + z[c] as u16) / 2) as u8),
        };
        put(&mut client, i, p);
    }
    paint_markers(&mut client, &q, &l.views[1]);
    (held, zeroed, client)
}

/// The layout, the timeline and the doctored pictures read as painted:
/// every reading of the cards and the bodies, the voids, unsteady pairs
/// and bodies, and shifted pictures and other cameras refused.
#[test]
fn item6q_self_test() {
    let l = layout();
    let (d, q) = (camera(), bodies_view());
    let mut failures = Vec::new();
    // The script's calls at the timeline's times (checked as it compiles).
    let text = script(true);
    for (at, name) in [(PARK, "P"), (CARDS_AT, "D"), (BODIES_AT, "Q")] {
        assert!(text.contains(&format!("DelayCommand({at:.1}, View(\"{name}\"")), "{name}'s call");
    }
    assert!(text.contains("View(\"P\"") && text.matches(", TRUE));").count() == 2);
    // The cards as paper D's, the stand-ins in view Q alone, each view
    // seeing nothing of the other's.
    let (vd, vq) = (&l.views[0], &l.views[1]);
    for (v, vl) in [(&d, vd), (&q, vq)] {
        assert!(
            vl.markers.len() >= MARKERS_LAID,
            "{}: {} markers {:?}",
            v.paper,
            vl.markers.len(),
            vl.dropped
        );
    }
    assert_eq!(vd.own.len(), 12);
    assert!(vq.own.is_empty());
    for (n, c) in l.cards.iter().enumerate() {
        let (own, other) = if c.paper == 'D' { (&d, &q) } else { (&q, &d) };
        let seen = render(&c.tris(0), &own.vp()).iter().filter(|&&i| i == 0).count();
        let elsewhere = render(&c.tris(0), &other.vp()).iter().filter(|&&i| i == 0).count();
        assert!(
            seen > 0 && elsewhere == 0,
            "{}: {seen} px in its view, {elsewhere} in the other",
            c.name
        );
        if c.paper == 'D' {
            assert_eq!(vd.whole[n], seen, "{}: covered", c.name);
            let b = bounds(&vd.masks[n]);
            assert!(inside(b, 4), "{}: off the picture {b:?}", c.name);
            assert!(!GUI.iter().any(|g| overlap(*g, b)), "{}: under the interface", c.name);
        } else {
            let px: Vec<usize> = render(&c.tris(0), &q.vp())
                .iter()
                .enumerate()
                .filter(|(_, i)| **i == 0)
                .map(|(k, _)| k)
                .collect();
            let b = bounds(&px);
            assert!(inside(b, 4), "{}: off the picture {b:?}", c.name);
            assert!(!GUI.iter().any(|g| overlap(*g, b)), "{}: under the interface {b:?}", c.name);
        }
    }
    for k in 0..PAIRS.len() {
        let pixels = compared(&l, k);
        let (w, e) = (vd.masks[2 * k].len(), vd.masks[2 * k + 1].len());
        assert!(pixels.len() * 100 >= w.max(e) * 99, "pair {k}: {} of {w}, {e}", pixels.len());
        assert!(pixels.len() >= 2000, "pair {k}: {} px", pixels.len());
    }
    // The limits' edges.
    for (r, want) in [
        (0.0, QRead::Zero),
        (0.19, QRead::Zero),
        (0.21, QRead::CantTell),
        (0.79, QRead::CantTell),
        (0.8, QRead::Initializer),
        (1.25, QRead::Initializer),
        (1.3, QRead::CantTell),
        (1.59, QRead::CantTell),
        (1.6, QRead::Sibling),
        (3.0, QRead::Sibling),
        (f32::NAN, QRead::CantTell),
    ] {
        if QRead::of(r) != want {
            failures.push(format!("ratio {r}: {:?}, not {want:?}", QRead::of(r)));
        }
    }
    let pics = |r: &dyn Fn(usize) -> f32| [doctored(&l, r, &d, 1), doctored(&l, r, &d, 2)];
    let controls = |k: usize| CONTROLS.contains(&k);
    // Every reading of every unset pair, the controls kept.
    for read in [QRead::Zero, QRead::Initializer, QRead::Sibling, QRead::CantTell] {
        let r = |k: usize| if controls(k) { 2.0 } else { painted(read) };
        let (verdict, lines) = judge(&l, &pics(&r));
        if verdict != Verdict::Judged {
            failures.push(format!("{read:?}: {verdict:?} {lines:#?}"));
        }
        let w = words(&lines);
        for (k, (west, east)) in PAIRS.iter().enumerate() {
            let want = if controls(k) { QRead::Sibling } else { read };
            let got = w.get(&format!("D {west}/{east}")).map(String::as_str);
            if got != Some(want.word()) {
                failures.push(format!("{west}/{east}: {got:?}, painted {want:?}"));
            }
        }
    }
    // The voids: each control not a sibling's value.
    for k in CONTROLS {
        for read in [QRead::Zero, QRead::Initializer, QRead::CantTell] {
            let r = |j: usize| if j == k { painted(read) } else { 2.0 };
            if !matches!(judge(&l, &pics(&r)).0, Verdict::Void(_)) {
                failures.push(format!("control {k} {read:?}: not void"));
            }
        }
    }
    // Unsteady: an unset pair read differently (judged), a control (void).
    let good = |k: usize| if controls(k) { 2.0 } else { 1.0 };
    for (k, void) in [(1, false), (0, true)] {
        let other = |j: usize| if j == k { 0.05 } else { good(j) };
        let p = [doctored(&l, &good, &d, 1), doctored(&l, &other, &d, 2)];
        let (verdict, lines) = judge(&l, &p);
        let head = format!("D {}/{}", PAIRS[k].0, PAIRS[k].1);
        if words(&lines).get(&head).map(String::as_str) != Some("unsteady")
            || matches!(verdict, Verdict::Void(_)) != void
        {
            failures.push(format!("{head} unsteady: {verdict:?} {lines:#?}"));
        }
    }
    // Shifted pictures, and the cards from other cameras, are refused.
    let ok = pics(&good);
    assert!(steady(&ok[0], &ok[1], vd), "not steady");
    for s in SHIFTS {
        let p = [ok[0].clone(), shifted(&ok[1], s)];
        if judge(&l, &p).0 == Verdict::Judged {
            failures.push(format!("shifted {s:?}: judged"));
        }
    }
    for other in VIEWS.iter().filter(|o| o.paper != 'D').chain([&q]) {
        let p = [doctored(&l, &good, other, 1), doctored(&l, &good, other, 2)];
        if judge(&l, &p).0 == Verdict::Judged {
            failures.push(format!("{}'s camera: judged", other.paper));
        }
    }
    // View 2: every reading, unsteady, a small mask, another camera.
    for (wr, er) in [
        (BodyRead::Held, BodyRead::Zeroed),
        (BodyRead::Zeroed, BodyRead::Held),
        (BodyRead::CantTell, BodyRead::Held),
    ] {
        let read = |k: usize| if k == 0 { wr } else { er };
        let (h, z, c) = doctored_bodies(&l, false, &read, 5);
        let lines = judge_bodies(&l, &[c.clone(), c], &h, &z);
        let w = words(&lines);
        for (k, name) in REGIONS.iter().enumerate() {
            if w.get(*name).map(String::as_str) != Some(read(k).word()) {
                failures.push(format!(
                    "{name}: {:?}, painted {:?}: {lines:#?}",
                    w.get(*name),
                    read(k)
                ));
            }
        }
    }
    let (h, z, c1) = doctored_bodies(&l, false, &|_| BodyRead::Held, 6);
    let (_, _, c2) = doctored_bodies(&l, false, &|_| BodyRead::Zeroed, 6);
    let lines = judge_bodies(&l, &[c1.clone(), c2], &h, &z);
    if words(&lines).get(REGIONS[0]).map(String::as_str) != Some("unsteady") {
        failures.push(format!("bodies unsteady: {lines:#?}"));
    }
    let (h, z, c) = doctored_bodies(&l, true, &|_| BodyRead::Zeroed, 7);
    let lines = judge_bodies(&l, &[c.clone(), c], &h, &z);
    if !lines.iter().any(|l| l.starts_with("Q: can't decide")) {
        failures.push(format!("a small mask: {lines:#?}"));
    }
    let p = [doctored(&l, &good, &d, 1), doctored(&l, &good, &d, 2)];
    let lines = judge_bodies(&l, &p, &h, &z);
    if !lines.iter().any(|l| l == "Q: not read (its camera)") {
        failures.push(format!("view Q from D's camera: {lines:#?}"));
    }
    // Each role's own uniform name: an MTR (as built or zeroed) names only
    // its program's, and the lone ones are set by no card as built.
    for (west, east) in PAIRS {
        for c in [west, east] {
            let (p, _) = card(c);
            for zeroed in [false, true] {
                let m = mg_image::mtr::Mtr::parse(mtr(c, zeroed).as_bytes());
                assert!(m.params.iter().all(|(n, _)| n == uniform(p)), "{c}");
                if p.starts_with("mgq_l") && !zeroed {
                    assert!(m.params.is_empty(), "{c}");
                }
            }
        }
        assert!(declaration(card(west).0).contains(uniform(card(west).0)));
    }
    // The zero lines' text.
    let t = zeroed_text(b"a\r\nb\r\n", &["parameter int x 0".into()]);
    assert_eq!(t, b"a\r\nb\r\nparameter int x 0\r\n");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The register, written to `item6q_register.txt` in the tests' output
/// folder (the programs' hashes with the game, when there is one).
#[test]
fn item6q_register() {
    let l = layout();
    let game = mg_testkit::nwn_root()
        .map(|root| GameData::open(&GameInstall::new(&root, None, "en")).unwrap());
    let text = register(&l, game.as_ref(), None);
    std::fs::create_dir_all(mg_testkit::test_output()).unwrap();
    let to = mg_testkit::test_output().join("item6q_register.txt");
    std::fs::write(&to, &text).unwrap();
    assert!(
        text.contains(GO)
            && text.contains("SF1/RFA")
            && text.contains("MgTintS")
            && text.contains("MgGainL")
    );
}

/// The builder's files' hashes (their MTRs, programs and appearance.2da).
fn builder_hashes(dir: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter_map(|f| {
            let name = f.file_name().to_string_lossy().into_owned();
            let l = name.to_ascii_lowercase();
            (l.ends_with(".mtr") || l.ends_with(".shd") || l == "appearance.2da")
                .then(|| (name, hex(&std::fs::read(f.path()).unwrap())))
        })
        .collect();
    out.sort();
    out
}

/// The module built and its files checked: the models, every card's MTR,
/// the programs (the game's, two lines changed), the placeables; with the
/// builder's files the bodies, our own appearance.2da, the zero lines and
/// the builder's files unchanged.
#[test]
fn item6q_module() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let l = layout();
    let before = mg_testkit::builder_files(BUILDER).map(|d| builder_hashes(&d));
    let built = build(&l, "module");
    let over = built.r.dir.join("user/override");
    let file = |n: &str| std::fs::read(over.join(n)).unwrap_or_else(|_| panic!("{n}"));
    let base =
        GameData::open(&GameInstall::new(mg_testkit::nwn_root().unwrap(), None, "en")).unwrap();
    let ours = override_files(&base, &l, false);
    for (name, _) in &ours {
        if let Some(stem) = name.strip_suffix(".mdl") {
            let m = Model::read(&file(name)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_eq!(m.name.to_ascii_lowercase(), stem);
            assert!(stem.len() <= 16, "{stem}");
        }
        let stem = name.rsplit_once('.').unwrap().0;
        assert!(stem.len() <= 16, "{name}");
    }
    // Each card's MTR: its program, its value or none.
    for c in l.cards.iter().filter(|c| c.paper == 'D') {
        let m = mg_image::mtr::Mtr::parse(&file(&format!("{}.mtr", bitmap(&c.name))));
        let (p, v) = card(&c.name);
        assert_eq!(m.textures[0].as_deref(), Some(TEXTURE), "{}", c.name);
        assert_eq!(m.shader_vs.as_deref(), Some(VS));
        assert_eq!(m.shader_fs.as_deref(), Some(p));
        let want = v.map(|v| if is_vec4(p) { vec![v, v, v, 1.0] } else { vec![v] });
        assert_eq!(m.float(uniform(p)).map(<[f32]>::to_vec), want, "{}", c.name);
        assert_eq!(m.params.len(), usize::from(v.is_some()), "{}", c.name);
        let z = mg_image::mtr::Mtr::parse(mtr(&c.name, true).as_bytes());
        let want = match v {
            Some(v) if is_vec4(p) => vec![v, v, v, 1.0],
            Some(v) => vec![v],
            None if is_vec4(p) => vec![0.0; 4],
            None => vec![0.0],
        };
        assert_eq!(z.float(uniform(p)).map(<[f32]>::to_vec), Some(want), "{} zeroed", c.name);
    }
    // The names by role: the lone ones set by no card, the shared ones by
    // SF1 and SV1 alone, the reference ones by the reference cards alone.
    let mut names: Vec<&str> = PROGRAMS.iter().map(|p| uniform(p)).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), PROGRAMS.len());
    for c in l.cards.iter().filter(|c| c.paper == 'D') {
        let m = mg_image::mtr::Mtr::parse(&file(&format!("{}.mtr", bitmap(&c.name))));
        let set: Vec<&str> = m.params.iter().map(|(n, _)| n.as_str()).collect();
        let want: Vec<&str> = match c.name.as_str() {
            "SF1" => vec!["MgGainS"],
            "SV1" => vec!["MgTintS"],
            "RFA" | "RFB" | "RFC" => vec!["MgGainR"],
            "RVA" | "RVB" | "RVC" => vec!["MgTintR"],
            _ => vec![],
        };
        assert_eq!(set, want, "{}", c.name);
    }
    // The programs: the game's, but for the declaration and the output.
    let stock = |n: &str| {
        String::from_utf8_lossy(&base.resman.get_named(n, ResType::SHD).unwrap())
            .replace("\r\n", "\n")
    };
    assert_eq!(String::from_utf8(file(&format!("{VS}.shd"))).unwrap(), stock("vslit_sm"));
    for p in PROGRAMS {
        let fs = String::from_utf8(file(&format!("{p}.shd"))).unwrap();
        assert!(fs.contains(&declaration(p)) && fs.contains(&factor(p)), "{p}");
        let back = fs.replace(&format!("{}\n\n", declaration(p)), "").replace(&factor(p), OUT);
        assert_eq!(back, stock("fslit_sm"), "{p}");
        let defaults = mg_shader::uniform_defaults(&fs);
        let want = if is_vec4(p) { vec![INIT, INIT, INIT, 1.0] } else { vec![INIT] };
        assert!(
            defaults
                .iter()
                .any(|(n, d)| n == uniform(p)
                    && *d == mg_shader::UniformDefault::Float(want.clone())),
            "{p}: {defaults:?}"
        );
    }
    let model = String::from_utf8(file(&format!("{CARDS_MODEL}.mdl"))).unwrap();
    assert_eq!(model.matches("tverts 4\n    1 0 0\n    0 0 0\n    0 1 0\n    1 1 0\n").count(), 6);
    assert_eq!(model.matches("tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n").count(), 6);
    let placed = built.r.git.root.list("Placeable List").map_or(0, <[_]>::len);
    assert_eq!(placed, 2 + l.all_markers().len());
    let creatures = built.r.git.root.list("Creature List").map(<[_]>::to_vec).unwrap_or_default();
    let Some(dir) = built.builder.clone() else {
        assert!(creatures.is_empty());
        eprintln!("view Q skipped: the builder's files are not on this machine");
        return;
    };
    let dir = dir.as_path();
    // The bodies.
    assert_eq!(creatures.len(), 2);
    for (k, c) in creatures.iter().enumerate() {
        assert_eq!(c.integer("Appearance_Type"), Some(BODIES[k].0 as i64));
        assert_eq!(c.get("Tag"), Some(&Value::String(BODY_TAGS[k].as_bytes().to_vec())));
        assert_eq!(c.list("Equip_ItemList").map_or(0, <[_]>::len), 0);
        // (Facing south, towards the camera.)
        let f = |l: &str| match c.get(l) {
            Some(&Value::Float(v)) => v,
            _ => f32::NAN,
        };
        let (x, y) = (f("XOrientation"), f("YOrientation"));
        assert!(x.abs() < 1e-3 && (y + 1.0).abs() < 1e-3, "{k}: orientation ({x}, {y})");
    }
    // Our appearance.2da, not the builder's file.
    let table = String::from_utf8(file("appearance.2da")).unwrap();
    assert_eq!(table.as_bytes(), appearance_table(dir).as_slice());
    assert_ne!(table.as_bytes(), std::fs::read(dir.join("appearance.2da")).unwrap().as_slice());
    // The player's row (1) and row 6 the game's: HEIGHT 1.75 and head_g,
    // as the stock table has them.
    for n in ["1", "6"] {
        let row = table.lines().find(|l| l.split_whitespace().next() == Some(n)).unwrap();
        assert!(row.contains(" head_g "), "row {n}: {row}");
        assert!(!row.contains(" j_kao "), "row {n}: {row}");
    }
    let row1 = table.lines().find(|l| l.split_whitespace().next() == Some("1")).unwrap();
    assert!(row1.contains(" 1.75 ") && !row1.contains("Character_model           V"), "{row1}");
    // The zero lines: some MTRs, each line a uniform the builder declares
    // with a value and the MTR doesn't set.
    let programs = builder_programs(dir);
    assert!(!built.zeroed.is_empty());
    let lines: usize = built.zeroed.iter().map(|z| z.lines.len()).sum();
    assert!(lines > 0, "no zero lines");
    for z in &built.zeroed {
        let m = mg_image::mtr::Mtr::parse(&std::fs::read(dir.join(&z.file)).unwrap());
        assert!(
            [&m.shader_vs, &m.shader_fs]
                .iter()
                .any(|s| s.as_ref().is_some_and(|s| programs.contains(s))),
            "{}",
            z.file
        );
        for line in &z.lines {
            let name = line.split_whitespace().nth(2).unwrap();
            assert!(
                !m.params.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)),
                "{}: {line}",
                z.file
            );
            assert!(line.split_whitespace().skip(3).all(|v| v == "0"), "{line}");
        }
        let text = zeroed_text(&std::fs::read(dir.join(&z.file)).unwrap(), &z.lines);
        let back = mg_image::mtr::Mtr::parse(&text);
        assert_eq!(back.params.len(), m.params.len() + z.lines.len(), "{}", z.file);
    }
    let names: Vec<String> = built.zeroed.iter().flat_map(|z| z.lines.clone()).collect();
    eprintln!(
        "{} zeroed MTRs, {lines} lines; e.g. {:?}",
        built.zeroed.len(),
        names.iter().take(6).collect::<Vec<_>>()
    );
    drop(built);
    assert_eq!(before, Some(builder_hashes(dir)), "the builder's files changed");
}

/// Moonglow's pictures (a GPU), checked ([`check_moonglow`]).
#[test]
fn item6q_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let _gpu = mg_testkit::gpu::hold();
    let l = layout();
    let built = build(&l, "moonglow");
    let to = built.r.dir.clone();
    let before = built.builder.as_deref().map(builder_hashes);
    let m = moonglow(&l, &built, "moonglow", &to);
    // (The zeroed override writes copies of the builder's MTRs: never
    // through a link.)
    assert_eq!(before, built.builder.as_deref().map(builder_hashes), "the builder's files changed");
    let Some(m) = m else {
        eprintln!("skipped: no GPU");
        return;
    };
    let (ok, lines) = check_moonglow(&l, &m, &AS_CLIENT);
    let text = lines.join("\n");
    std::fs::write(to.join("moonglow.txt"), &text).unwrap();
    eprintln!("{text}\n{}", to.display());
    assert!(ok, "{text}");
}

/// The client's start (see the module's header).
#[test]
#[ignore]
fn item6q_batch() {
    let go = std::env::var("MG_ITEM6Q_GO");
    assert_eq!(go.as_deref(), Ok(GO), "refused, no client: MG_ITEM6Q_GO");
    let out = std::env::var_os("MOONGLOW_TEST_OUTPUT").map(PathBuf::from);
    assert!(
        out.as_ref().is_some_and(|o| o.is_absolute() && o.is_dir()),
        "refused: MOONGLOW_TEST_OUTPUT"
    );
    assert!(
        mg_testkit::builder_files(BUILDER).is_some(),
        "refused: the builder's files ({BUILDER})"
    );
    let done = mg_testkit::test_output().join("item6q_start.txt");
    assert!(!done.exists(), "refused: an earlier start is in this folder");
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    common::gpu_after_display();
    let l = layout();
    let built = build(&l, "start");
    let dir = built.r.dir.clone();
    // The register and Moonglow's pictures, hashed, before any picture.
    let game =
        GameData::open(&GameInstall::new(mg_testkit::nwn_root().unwrap(), None, "en")).unwrap();
    std::fs::write(dir.join("register.txt"), register(&l, Some(&game), Some(&built.zeroed)))
        .unwrap();
    let m = moonglow(&l, &built, "start", &dir).expect("a GPU");
    let (ok, lines) = check_moonglow(&l, &m, &AS_BUILT);
    std::fs::write(dir.join("moonglow.txt"), lines.join("\n")).unwrap();
    assert!(ok, "Moonglow's side fails: no start\n{}", lines.join("\n"));
    let mut sums = String::new();
    // (And every file of the scratch override, the client's input.)
    let mut over: Vec<String> = std::fs::read_dir(dir.join("user/override"))
        .unwrap()
        .map(|f| format!("user/override/{}", f.unwrap().file_name().to_string_lossy()))
        .collect();
    over.sort();
    let named = [
        "register.txt",
        "moonglow.txt",
        Q_HELD,
        Q_ZEROED,
        "moonglow_d_on.png",
        "moonglow_d_zeroed_on.png",
    ];
    for name in named.iter().map(|s| s.to_string()).chain(over) {
        let _ = writeln!(sums, "{name} {}", hex(&std::fs::read(dir.join(&name)).unwrap()));
    }
    std::fs::write(dir.join("register_files.txt"), &sums).unwrap();
    eprintln!("registered {} files", sums.lines().count());
    drop(built);
    run_views(&dir, &l, &[camera(), bodies_view()]);
    let (v, lines) = judge_start(&l, &dir);
    let mut text = format!("paper D, Q2 ({}): {v:?}\n", dir.display());
    for line in &lines {
        let _ = writeln!(text, "  {line}");
    }
    std::fs::write(dir.join("verdict.txt"), &text).unwrap();
    std::fs::write(&done, &text).unwrap();
    eprint!("{text}");
}

/// A kept start judged again (`MG_ITEM6Q_KEPT`: the start's folder), no
/// client.
#[test]
#[ignore]
fn item6q_judge() {
    let Some(kept) = std::env::var_os("MG_ITEM6Q_KEPT").map(PathBuf::from) else {
        panic!("MG_ITEM6Q_KEPT names the start's folder");
    };
    let (v, lines) = judge_start(&layout(), &kept);
    eprintln!("{v:?}");
    for line in lines {
        eprintln!("  {line}");
    }
}
