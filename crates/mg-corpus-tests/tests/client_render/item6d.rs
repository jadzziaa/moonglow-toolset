//! Item 6, paper D (12 December 2026): does the client take an MTR's
//! parameters at all, and in which form? The owner approved it as written,
//! with the Engine pipeline's rulings on it: S1 and S0 render-hinted, N3
//! `Roughness 0.1` alone, mirror pairs with a sameness control, and the
//! tint's uniform declared white.
//!
//! One start of the client, one view: start 3's D view ([`view`]`('D')`:
//! the plaza, the point light, the script's camera 5 m away at 55
//! degrees), cards of start 3's size and texture. Each question is a pair
//! of cards side by side, mirrored about the camera's middle line (the
//! light on it, the east card's texture mirrored too), whose MTRs differ
//! in one thing ([`PAIRS`]); a pixel of the west card is read against its
//! mirror image on the east card ([`pair_count`]), so nothing but the
//! client's own picture decides. A pair of two baseline cards is the
//! sameness control.
//!
//! U1 and U0 draw with a custom pair: the game's own `vslit_sm` and
//! `fslit_sm`, read from the install as the test runs and written to the
//! scratch override under our names, the fragment program's output times a
//! uniform `MgTint` declared white ([`shaders`]): never committed.
//!
//! - `item6d_self_test`, `item6d_register`: no client, no GPU.
//! - `item6d_module`: builds the module and checks it, no client.
//! - `item6d_moonglow`: Moonglow's pictures (a GPU), checked: each pair
//!   reads as the client's start did ([`AS_CLIENT`]), and every pair given
//!   equal MTRs is the same:
//!   `target/test-output/client_reading_item6d_moonglow/`.
//! - `item6d_batch` (ignored): the client's start, only with
//!   `MG_ITEM6D_GO` ([`GO`]) and `MOONGLOW_TEST_OUTPUT`.
//! - `item6d_judge` (ignored): a kept start judged again
//!   (`MG_ITEM6D_KEPT`, the start's folder).

use super::batch8d::as_refs;
use super::camera_refs::{GUI, SHIFTS, SIZE, inside, model_name, overlap, rgb_of, settings_alike};
use super::camera_refs::{shifted, square_model};
use super::item6::{
    Card, D_AHEAD, D_GAP, D_LAMP, D_LIGHT_AT, D_LIGHT_RADIUS, D_SIDE, D_TEXTURE, ERODE, GROUND_Z,
    Layout, MARKERS_LAID, PLAIN, PLAIN_FROM, TILESET, VIEWS, Verdict, View, bounds, card_pixels,
    hex, lamp_model, layout_of, lighting, markers_check, no_grass, noise, paint_markers, put, px,
    quad_node_uv, render, run_views, scene_tris, script_of, steady, view, words,
};
use super::part_textures::flat_tga;
use super::readings::{Reading, moonglow_at, placeables_with};
use super::*;
use std::collections::HashSet;
use std::fmt::Write as _;

/// The word that allows the client's start.
const GO: &str = "item-6-paper-d";

/// The pairs, each (west card, east card): the west the card asked about,
/// the east its pair (mirrored). The first is the sameness control (two
/// baselines). Laid two pairs a row, the first of a row the inner one.
const PAIRS: [(&str, &str); 6] =
    [("N0w", "N0e"), ("N1", "N0a"), ("N2", "N0b"), ("N3", "N0c"), ("S1", "S0"), ("U1", "U0")];

/// The pairs' limits: a pair "differs" where 400 pixels or more of the
/// west card's (eroded) are 12 levels or more (the largest channel) from
/// their mirror image on the east card, in both pictures; "same" under 40;
/// else "can't tell".
const LEVELS: u8 = 12;
const DIFFERS: usize = 400;
const SAME: usize = 40;

/// What Moonglow's side was to read before the start, as registered: every
/// test pair differing. Since the start's findings (Moonglow drops the
/// stock programs' Specularity and Roughness) it reads [`AS_CLIENT`], so a
/// second start would need a paper of its own.
const AS_REGISTERED: [PRead; 6] =
    [PRead::Same, PRead::Differs, PRead::Differs, PRead::Differs, PRead::Differs, PRead::Differs];
/// What the client read at the start (12 December 2026), which Moonglow
/// now matches: N1 to N3 the same as their baselines, S1 and U1 differing.
const AS_CLIENT: [PRead; 6] =
    [PRead::Same, PRead::Same, PRead::Same, PRead::Same, PRead::Differs, PRead::Differs];

/// The cards' placeable's model, a white specular map, the custom pair's
/// names.
const CARDS_MODEL: &str = "mgi6d_cards";
const WHITE: &str = "mgi6d_white";
const VS: &str = "mgi6_vs";
const FS: &str = "mgi6_fs";
/// The tint's declaration, white where no MTR sets it: OpenGL keeps a
/// uniform's initializer until the program is given another value.
const TINT: &str = "uniform vec4 MgTint = vec4(1.0, 1.0, 1.0, 1.0);";

/// The view: start 3's D view.
fn camera() -> View {
    *view('D')
}

/// Each MTR's text, by card ([`PAIRS`]).
fn mtr(card: &str) -> String {
    let base = format!("texture0 {D_TEXTURE}\n");
    let hint = "renderhint NormalAndSpecMapped\n";
    let pair = format!("customshadervs {VS}\ncustomshaderfs {FS}\n");
    match card {
        "N0w" | "N0e" | "N0a" | "N0b" | "N0c" => base,
        "N1" => format!("{base}parameter float Specularity 1.0\nparameter float Roughness 0.1\n"),
        "N2" => format!("{base}parameter float Specularity 1\nparameter float Roughness 0.1\n"),
        "N3" => format!("{base}parameter float Roughness 0.1\n"),
        "S0" => format!("{hint}{base}"),
        "S1" => format!("{hint}{base}texture2 {WHITE}\n"),
        "U0" => format!("{pair}{base}"),
        "U1" => format!("{pair}{base}parameter float MgTint 1.0 0.0 0.0 1.0\n"),
        _ => unreachable!("{card}"),
    }
}

/// What each pair asks.
fn asks(west: &str) -> &'static str {
    match west {
        "N0w" => "sameness control: both texture0 alone (must read same)",
        "N1" => "the wiki's decimal form",
        "N2" => "start 2's form, repeated",
        "N3" => "one parameter, decimal (Roughness 0.1 alone)",
        "S1" => "control: is the specular map drawn (render hint on both; must read differs)",
        "U1" => {
            "positive control: are an MTR's parameter lines read (custom pair; must read differs)"
        }
        _ => unreachable!(),
    }
}

/// A card's bitmap (its MTR's name).
fn bitmap(card: &str) -> String {
    format!("mgi6d_{}", card.to_ascii_lowercase())
}

/// The cards: pair `k` in row `k / 2` (rows [`D_SIDE`] + [`D_GAP`] apart
/// from start 3's near row), its west card's middle 0.7 m (inner) or 2.1
/// m (outer) west of the view's feet, the east card its mirror image. In
/// [`PAIRS`]' order, west then east.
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

/// The east cards' texture coordinates: the west's mirrored (corner `a`,
/// at the west corner of the east card, has the west card's east corner's).
const MIRRORED: [[f32; 2]; 4] = [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
const PLAIN_UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

fn layout() -> Layout {
    layout_of(cards(), &[camera()])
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

/// How many of `pixels` (the west card's) are [`LEVELS`] or more from
/// their mirror image in `img`.
fn pair_count(img: &Rgba, pixels: &[usize]) -> usize {
    pixels
        .iter()
        .filter(|&&i| {
            let (a, b) = (px(img, i), px(img, mirror(i)));
            (0..3).any(|c| a[c].abs_diff(b[c]) >= LEVELS)
        })
        .count()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum PRead {
    Differs,
    Same,
    CantTell,
}

impl PRead {
    fn of(count: usize) -> PRead {
        if count >= DIFFERS {
            PRead::Differs
        } else if count < SAME {
            PRead::Same
        } else {
            PRead::CantTell
        }
    }

    fn word(self) -> &'static str {
        match self {
            PRead::Differs => "differs",
            PRead::Same => "same",
            PRead::CantTell => "can't tell",
        }
    }
}

/// A start's two pictures read: the camera of each, then every pair on
/// both (read where both agree, else "unsteady"); void unless U1 differs
/// from U0, S1 from S0, and the sameness control reads same.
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
        let (c1, c2) = (pair_count(&pics[0], &pixels), pair_count(&pics[1], &pixels));
        let (r1, r2) = (PRead::of(c1), PRead::of(c2));
        let read = (r1 == r2).then_some(r1);
        let word = read.map_or("unsteady", PRead::word);
        lines.push(format!(
            "D {west}/{east}: {word} ({} px compared; differing {c1}, {c2})",
            pixels.len()
        ));
        let want = match *west {
            "N0w" => Some(PRead::Same),
            "S1" | "U1" => Some(PRead::Differs),
            _ => None,
        };
        if let Some(want) = want
            && read != Some(want)
        {
            void.push(format!("{west}/{east} is not {}", want.word()));
        }
    }
    if void.is_empty() { (Verdict::Judged, lines) } else { (Verdict::Void(void.join("; ")), lines) }
}

// ---------------------------------------------------------------------------
// The module.

/// The custom pair: the game's `vslit_sm` and `fslit_sm` under our names,
/// the fragment program's output times [`TINT`]'s uniform (declared before
/// its `main`). `None` without them.
fn shaders(game: &GameData) -> Option<[(String, Vec<u8>); 2]> {
    let read = |name: &str| {
        let src = game.resman.get_named(name, ResType::SHD).ok()?;
        Some(String::from_utf8_lossy(&src).replace("\r\n", "\n"))
    };
    let vs = read("vslit_sm")?;
    let mut fs = read("fslit_sm")?;
    let out = "gl_FragColor = FragmentColor;";
    assert_eq!(fs.matches(out).count(), 1, "fslit_sm's output line");
    fs = fs.replace(out, "gl_FragColor = FragmentColor * MgTint;");
    let main = "void main";
    assert_eq!(fs.matches(main).count(), 1, "fslit_sm's main");
    fs = fs.replace(main, &format!("{TINT}\n\n{main}"));
    Some([(format!("{VS}.shd"), vs.into_bytes()), (format!("{FS}.shd"), fs.into_bytes())])
}

/// The scratch override's files: the markers', the cards' model and their
/// MTRs (`equal`: each west card given its pair's, but the control's),
/// the white map, the lamp, the custom pair.
fn override_files(game: &GameData, l: &Layout, equal: bool) -> Vec<(String, Vec<u8>)> {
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
    files.push((format!("{WHITE}.tga"), flat_tga(8, 8, [255, 255, 255])));
    let v = camera();
    let at = Vec3::new(v.feet.x, v.feet.y, 0.0);
    let mut nodes = Vec::new();
    for (k, card) in l.cards.iter().enumerate() {
        let uvs = if k % 2 == 1 { MIRRORED } else { PLAIN_UV };
        let local = card.quad.map(|p| p - at);
        let b = bitmap(&card.name);
        nodes.push(quad_node_uv(&b, CARDS_MODEL, local, &b, false, uvs));
        let text = if equal && k % 2 == 0 { mtr(&l.cards[k + 1].name) } else { mtr(&card.name) };
        files.push((format!("{b}.mtr"), text.into_bytes()));
    }
    files.push((
        format!("{CARDS_MODEL}.mdl"),
        super::batch4::probe_model(CARDS_MODEL, &nodes).into_bytes(),
    ));
    files.push((format!("{D_LAMP}.mdl"), lamp_model().into_bytes()));
    files.extend(shaders(game).expect("vslit_sm and fslit_sm"));
    files
}

/// The start's module, built in the scratch folder `client_reading_item6d_{tag}`.
struct Built {
    r: Reading,
    /// placeables.2da's row of the cards' placeable.
    cards_row: u32,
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
    let mut r = Reading::new(&format!("item6d_{tag}"), TILESET, lighting(), &as_refs(&files));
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
    r.save(&script_of(&[camera()], &[]), SETTINGS);
    Built { r, cards_row: row(CARDS_MODEL) }
}

// ---------------------------------------------------------------------------
// Moonglow's side.

/// Moonglow's pictures, with the game's shaders: the view as built, with
/// equal MTRs (from an override of their own), and without the cards.
struct Moonglow {
    whole: Rgba,
    equal: Rgba,
    bare: Rgba,
}

fn moonglow(l: &Layout, built: &Built, tag: &str, to: &Path) -> Option<Moonglow> {
    let root = mg_testkit::nwn_root().unwrap();
    let r = &built.r;
    let game = GameData::open(&GameInstall::new(&root, Some(r.dir.join("user")), "en")).unwrap();
    let equal_dir = scratch_dir(&format!("client_reading_item6d_{tag}_equal"));
    let over = equal_dir.join("user/override");
    std::fs::create_dir_all(&over).unwrap();
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    for (name, data) in override_files(&base, l, true) {
        std::fs::write(over.join(name), data).unwrap();
    }
    std::fs::copy(r.dir.join("user/override/placeables.2da"), over.join("placeables.2da")).unwrap();
    let equal =
        GameData::open(&GameInstall::new(&root, Some(equal_dir.join("user")), "en")).unwrap();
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
    let v = camera();
    let draw = |game: &GameData, git: &Gff, name: &str| -> Option<Rgba> {
        Some(moonglow_at(to, game, &r.are, git, &|_| v.camera(), SIZE, None, &no_grass, name)?.1)
    };
    Some(Moonglow {
        whole: draw(&game, &r.git, "moonglow_d")?,
        equal: draw(&equal, &r.git, "moonglow_d_equal")?,
        bare: draw(&game, &bare_git, "moonglow_d_bare")?,
    })
}

/// Moonglow's pictures checked: the markers, nothing drawn off the cards,
/// each pair as built read as `want` says, every pair the same with equal
/// MTRs. The lines of what was found.
fn check_moonglow(l: &Layout, m: &Moonglow, want: &[PRead; 6]) -> (bool, Vec<String>) {
    let vl = &l.views[0];
    let mut ok = true;
    let mut lines = Vec::new();
    for (what, img) in [("as built", &m.whole), ("equal", &m.equal)] {
        match markers_check(img, vl) {
            Ok(line) => lines.push(format!("{what}: {line}")),
            Err(line) => {
                lines.push(format!("{what}: {line}"));
                ok = false;
            }
        }
    }
    let ids = render(&scene_tris(&l.cards, &l.all_markers()), &camera().vp());
    let cards = l.cards.len() as u16;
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
            !near_card[i] && (0..3).any(|c| px(&m.whole, i)[c].abs_diff(px(&m.bare, i)[c]) > 6)
        })
        .count();
    lines.push(format!("{off} px drawn off the cards' pixels"));
    ok &= off <= 200;
    for (k, (west, east)) in PAIRS.iter().enumerate() {
        let pixels = compared(l, k);
        let (built, equal) = (pair_count(&m.whole, &pixels), pair_count(&m.equal, &pixels));
        lines.push(format!(
            "{west}/{east} ({} px compared): as built {built} differing ({}), equal {equal} ({})",
            pixels.len(),
            PRead::of(built).word(),
            PRead::of(equal).word()
        ));
        ok &= PRead::of(built) == want[k] && PRead::of(equal) == PRead::Same;
    }
    (ok, lines)
}

// ---------------------------------------------------------------------------
// The register.

fn register(l: &Layout, game: Option<&GameData>) -> String {
    let v = camera();
    let vl = &l.views[0];
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# Item 6, paper D: does the client take an MTR's parameters? (the GO word {GO})\n"
    );
    let _ = writeln!(
        s,
        "picture {}x{}; one view, start 3's D: feet ({:.2}, {:.2}), facing {}, distance {}, pitch {}; eye {:.3?}",
        SIZE.0,
        SIZE.1,
        v.feet.x,
        v.feet.y,
        v.facing,
        v.distance,
        v.pitch,
        v.camera().eye.to_array()
    );
    let _ = writeln!(
        s,
        "area: start 3's ({TILESET} 4x4, white ambient, no sun, tiles {PLAIN:?} given tile {PLAIN_FROM:?}'s, \
         Moonglow's grass off); only paper D's placeables: the cards, the lamp (light radius {D_LIGHT_RADIUS} at \
         {D_LIGHT_AT:?} over the feet, on the camera's middle line) and the markers"
    );
    let _ = writeln!(
        s,
        "camera check as item 6's: at least {} markers found, each within 2 px; two pictures whose markers agree \
         within 0.5 px",
        super::item6::MARKERS_LEAST
    );
    let _ = writeln!(
        s,
        "pairs: two cards {D_SIDE} m square side by side, mirrored about the camera's middle line (x = {:.2}), the \
         east card's texture coordinates mirrored; a west pixel (eroded {ERODE} px) read against its mirror image \
         (column 1023 - x) where that is the east card's (eroded) too",
        v.feet.x
    );
    let _ = writeln!(
        s,
        "reading: the pixels {LEVELS} levels or more apart (the largest channel), in each of the two pictures: \
         {DIFFERS} or more differs, under {SAME} same, else can't tell; read where both pictures agree, else \
         unsteady. Void unless U1/U0 differs, S1/S0 differs and N0w/N0e (the sameness control) is the same. \
         A void is reported, never retried without a new word."
    );
    let _ = writeln!(
        s,
        "U0 is expected white by the source: {FS} declares `{TINT}`, and OpenGL keeps a uniform's initializer \
         until the program sets another (the game's own fsfb* programs rely on theirs; Moonglow reads them, \
         mg_shader::uniform_defaults). Without an initializer a uniform reads 0. U0 drawn black would be a \
         finding, not a void: the void is only U1 not differing from U0."
    );
    let _ = writeln!(s, "\n## Pairs (west, east: MTR)");
    for (k, (west, east)) in PAIRS.iter().enumerate() {
        let _ = writeln!(s, "{west}/{east}: {} ({} px compared)", asks(west), compared(l, k).len());
        for card in [west, east] {
            let _ = writeln!(s, "  {card} ({}.mtr): {:?}", bitmap(card), mtr(card));
        }
    }
    let _ = writeln!(s, "\n## Cards");
    for (n, card) in l.cards.iter().enumerate() {
        let q = card.quad.map(|p| format!("({:.3}, {:.3}, {:.3})", p.x, p.y, p.z));
        let _ = writeln!(
            s,
            "card {} {}: {} px ({} eroded), box {:?}{}",
            card.name,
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
    let _ = writeln!(s, "\n## Files");
    let _ = writeln!(s, "{WHITE}.tga: flat white, 8 by 8");
    if let Some(game) = game
        && let Some(sh) = shaders(game)
    {
        for ((name, data), stock) in sh.iter().zip(["vslit_sm", "fslit_sm"]) {
            let _ = writeln!(s, "{name}: {} (the game's {stock}, renamed)", hex(data));
        }
        let _ = writeln!(
            s,
            "{FS}.shd is fslit_sm with `{TINT}` before its main and `gl_FragColor = FragmentColor * MgTint;` \
             for `gl_FragColor = FragmentColor;`; {VS}.shd is vslit_sm as it is"
        );
    }
    let _ = writeln!(s, "\n## The entry script\n{}", script_of(&[camera()], &[]));
    s
}

/// A start's folder judged: the register's hashes, the settings' camera
/// part, the log (the view's feet), then [`judge`].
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
    let v = camera();
    let at: Vec<f32> = value("MG_VIEW D ")
        .map(|s| s.split_whitespace().filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_default();
    let want = [v.feet.x, v.feet.y, v.feet.z];
    if at.len() != 3 || at.iter().zip(want).any(|(a, b)| (a - b).abs() > 0.01) {
        return void(&format!("the player is not at D's feet ({at:?})"));
    }
    let mut two = Vec::new();
    for n in [1, 2] {
        let f = dir.join(format!("d_{n}.png"));
        if !f.is_file() {
            return void(&format!("no picture d_{n}"));
        }
        let img = common::read_png(&f);
        if (img.width, img.height) != SIZE {
            return void(&format!("d_{n}'s size"));
        }
        two.push(img);
    }
    let pics: [Rgba; 2] = two.try_into().unwrap();
    let (v, mut lines) = judge(l, &pics);
    lines.insert(0, format!("version {}", value("MG_VERSION ").unwrap_or("?")));
    (v, lines)
}

// ---------------------------------------------------------------------------
// The tests.

/// The self-test's picture: noise, each pair's west card a pattern the
/// same at mirrored places, painted as `read` says on the east card (its
/// mirror image, give or take 3 levels; or 40 levels lighter on all its
/// pixels, or on the mirror images of 100 compared ones), the markers
/// seen from `from`'s camera.
fn doctored(l: &Layout, read: &dyn Fn(usize) -> PRead, from: &View, seed: u64) -> Rgba {
    let mut img = noise(seed);
    let mut rng = fastrand::Rng::with_seed(seed + 100);
    let v = camera();
    let w = SIZE.0 as usize;
    for k in 0..PAIRS.len() {
        let west = card_pixels(l, &v, 2 * k);
        let east = card_pixels(l, &v, 2 * k + 1);
        let pattern = |i: usize| {
            let (x, y) = (i % w, i / w);
            let d = x.min(w - 1 - x);
            let t = ((d / 7 + y / 5) % 6) as u8;
            [90 + t * 15, 80 + t * 12, 70 + t * 9]
        };
        for &i in west.iter().chain(&east) {
            put(&mut img, i, pattern(i));
        }
        let lighter: HashSet<usize> = match read(k) {
            PRead::Same => HashSet::new(),
            PRead::Differs => east.iter().copied().collect(),
            PRead::CantTell => compared(l, k).iter().take(100).map(|&i| mirror(i)).collect(),
        };
        for &i in &east {
            let p = pattern(i);
            let p = if lighter.contains(&i) { p.map(|c| c.saturating_add(40)) } else { p };
            let j = rng.u8(0..=3);
            put(&mut img, i, p.map(|c| c.saturating_add(j).saturating_sub(1)));
        }
    }
    paint_markers(&mut img, from, &l.views[0]);
    img
}

/// The pairs as the self-test paints them by default, the gates kept:
/// the control the same, N2's pair too, the rest differing.
fn good(k: usize) -> PRead {
    match k {
        0 | 2 => PRead::Same,
        _ => PRead::Differs,
    }
}

/// The doctored pictures read as painted: every reading, the voids, an
/// unsteady pair, and shifted pictures and another view's refused.
#[test]
fn item6d_self_test() {
    let l = layout();
    let v = camera();
    let vl = &l.views[0];
    assert!(vl.markers.len() >= MARKERS_LAID, "{} markers {:?}", vl.markers.len(), vl.dropped);
    for (n, card) in l.cards.iter().enumerate() {
        let ids = render(&card.tris(0), &v.vp());
        let alone = ids.iter().filter(|&&i| i == 0).count();
        assert_eq!(vl.whole[n], alone, "{}: covered", card.name);
        let b = bounds(&vl.masks[n]);
        assert!(inside(b, 4), "{}: off the picture {b:?}", card.name);
        assert!(!GUI.iter().any(|g| overlap(*g, b)), "{}: under the interface", card.name);
    }
    // Each pair's cards mirror images of each other, nearly pixel for pixel.
    for k in 0..PAIRS.len() {
        let pixels = compared(&l, k);
        let (w, e) = (vl.masks[2 * k].len(), vl.masks[2 * k + 1].len());
        assert!(pixels.len() * 100 >= w.max(e) * 99, "pair {k}: {} of {w}, {e}", pixels.len());
        assert!(pixels.len() >= 2000, "pair {k}: {} px", pixels.len());
    }
    let mut failures = Vec::new();
    let pics =
        |read: &dyn Fn(usize) -> PRead| [doctored(&l, read, &v, 1), doctored(&l, read, &v, 2)];
    // Every reading.
    for cant in [false, true] {
        let read = |k: usize| if cant && k == 3 { PRead::CantTell } else { good(k) };
        let (verdict, lines) = judge(&l, &pics(&read));
        let w = words(&lines);
        if verdict != Verdict::Judged {
            failures.push(format!("{verdict:?} {lines:#?}"));
        }
        for (k, (west, east)) in PAIRS.iter().enumerate() {
            let got = w.get(&format!("D {west}/{east}")).map(String::as_str);
            if got != Some(read(k).word()) {
                failures.push(format!("{west}/{east}: {got:?}, painted {:?}", read(k)));
            }
        }
    }
    // The voids: each alone.
    for (what, k, read) in [
        ("control differs", 0, PRead::Differs),
        ("control can't tell", 0, PRead::CantTell),
        ("S1 same", 4, PRead::Same),
        ("U1 same", 5, PRead::Same),
        ("U1 can't tell", 5, PRead::CantTell),
    ] {
        let paint = |j: usize| if j == k { read } else { good(j) };
        if !matches!(judge(&l, &pics(&paint)).0, Verdict::Void(_)) {
            failures.push(format!("{what}: not void"));
        }
    }
    // A pair read differently in its two pictures is unsteady (and the
    // control so voids).
    let differs = |k: usize| if k == 0 { PRead::Differs } else { good(k) };
    let p = [doctored(&l, &good, &v, 1), doctored(&l, &differs, &v, 2)];
    let (verdict, lines) = judge(&l, &p);
    if !matches!(verdict, Verdict::Void(_))
        || words(&lines).get("D N0w/N0e").map(String::as_str) != Some("unsteady")
    {
        failures.push(format!("control unsteady: {verdict:?}"));
    }
    // Shifted pictures, and the scene from another view's camera, are refused.
    let ok = pics(&good);
    assert!(steady(&ok[0], &ok[1], vl), "not steady");
    for s in SHIFTS {
        let p = [ok[0].clone(), shifted(&ok[1], s)];
        if judge(&l, &p).0 == Verdict::Judged {
            failures.push(format!("shifted {s:?}: judged"));
        }
        if steady(&ok[0], &p[1], vl) {
            failures.push(format!("shifted {s:?}: steady"));
        }
    }
    for other in VIEWS.iter().filter(|o| o.paper != 'D') {
        let p = [doctored(&l, &good, other, 1), doctored(&l, &good, other, 2)];
        if judge(&l, &p).0 == Verdict::Judged {
            failures.push(format!("{}'s camera: judged", other.paper));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The register, written to `item6d_register.txt` in the tests' output
/// folder (the custom pair's hashes with the game, when there is one).
#[test]
fn item6d_register() {
    let l = layout();
    let game = mg_testkit::nwn_root()
        .map(|root| GameData::open(&GameInstall::new(&root, None, "en")).unwrap());
    let text = register(&l, game.as_ref());
    let to = mg_testkit::test_output().join("item6d_register.txt");
    std::fs::write(&to, &text).unwrap();
    assert!(text.contains(GO) && text.contains("N0w/N0e"));
}

/// The module built and its files checked: the models, every MTR as the
/// pairs say, the custom pair (the game's own, two lines changed), the
/// placeables.
#[test]
fn item6d_module() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    let l = layout();
    let built = build(&l, "module");
    let over = built.r.dir.join("user/override");
    let file = |n: &str| std::fs::read(over.join(n)).unwrap_or_else(|_| panic!("{n}"));
    for f in std::fs::read_dir(&over).unwrap() {
        let name = f.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix(".mdl") {
            let m = Model::read(&file(&name)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_eq!(m.name.to_ascii_lowercase(), stem);
            assert!(stem.len() <= 16, "{stem}");
        }
    }
    // Each pair's MTRs differ in the one thing the pair asks about.
    let parsed = |card: &str| mg_image::mtr::Mtr::parse(&file(&format!("{}.mtr", bitmap(card))));
    for (west, east) in PAIRS {
        let (w, e) = (parsed(west), parsed(east));
        assert_eq!(w.textures[0].as_deref(), Some(D_TEXTURE), "{west}");
        assert_eq!(e.textures[0].as_deref(), Some(D_TEXTURE), "{east}");
        let f = |m: &mg_image::mtr::Mtr, p: &str| m.float(p).map(<[f32]>::to_vec);
        match west {
            "N0w" => assert_eq!(file("mgi6d_n0w.mtr"), file("mgi6d_n0e.mtr")),
            "N1" | "N2" => {
                assert_eq!(f(&w, "Specularity"), Some(vec![1.0]));
                assert_eq!(f(&w, "Roughness"), Some(vec![0.1]));
            }
            "N3" => {
                assert_eq!(f(&w, "Roughness"), Some(vec![0.1]));
                assert_eq!(f(&w, "Specularity"), None);
            }
            "S1" => {
                assert_eq!(w.renderhint, mg_image::mtr::RenderHint::NormalAndSpecMapped);
                assert_eq!(e.renderhint, w.renderhint);
                assert_eq!(w.textures[2].as_deref(), Some(WHITE));
                assert_eq!(e.textures[2], None);
            }
            "U1" => {
                assert_eq!(f(&w, "MgTint"), Some(vec![1.0, 0.0, 0.0, 1.0]));
                assert_eq!(f(&e, "MgTint"), None);
                for m in [&w, &e] {
                    assert_eq!(m.shader_vs.as_deref(), Some(VS));
                    assert_eq!(m.shader_fs.as_deref(), Some(FS));
                }
            }
            _ => unreachable!(),
        }
        if west != "S1" && west != "U1" {
            assert!(e.params.is_empty() && e.renderhint == mg_image::mtr::RenderHint::None);
        }
    }
    let text = String::from_utf8(file(&format!("{}.mtr", bitmap("N1")))).unwrap();
    assert!(text.contains("Specularity 1.0\n"), "N1's decimal form: {text}");
    let text = String::from_utf8(file(&format!("{}.mtr", bitmap("N2")))).unwrap();
    assert!(text.contains("Specularity 1\n"), "N2's form: {text}");
    // The custom pair: the game's, but for the tint's two lines.
    let root = mg_testkit::nwn_root().unwrap();
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let stock = |n: &str| {
        String::from_utf8_lossy(&game.resman.get_named(n, ResType::SHD).unwrap())
            .replace("\r\n", "\n")
    };
    assert_eq!(String::from_utf8(file(&format!("{VS}.shd"))).unwrap(), stock("vslit_sm"));
    let fs = String::from_utf8(file(&format!("{FS}.shd"))).unwrap();
    let back =
        fs.replace(&format!("{TINT}\n\n"), "").replace("FragmentColor * MgTint;", "FragmentColor;");
    assert_eq!(back, stock("fslit_sm"));
    assert!(fs.contains(TINT) && fs.contains("gl_FragColor = FragmentColor * MgTint;"));
    // The cards' model: the east cards' texture mirrored.
    let model = String::from_utf8(file(&format!("{CARDS_MODEL}.mdl"))).unwrap();
    assert_eq!(model.matches("tverts 4\n    1 0 0\n    0 0 0\n    0 1 0\n    1 1 0\n").count(), 6);
    assert_eq!(model.matches("tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n").count(), 6);
    let placed = built.r.git.root.list("Placeable List").map_or(0, <[_]>::len);
    assert_eq!(placed, 2 + l.all_markers().len());
    assert_eq!(built.r.git.root.list("Creature List").map_or(0, <[_]>::len), 0);
}

/// Moonglow's pictures (a GPU), checked ([`check_moonglow`]).
#[test]
fn item6d_moonglow() {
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
    let (ok, lines) = check_moonglow(&l, &m, &AS_CLIENT);
    let text = lines.join("\n");
    std::fs::write(to.join("moonglow.txt"), &text).unwrap();
    eprintln!("{text}\n{}", to.display());
    assert!(ok, "{text}");
}

/// The client's start (see the module's header).
#[test]
#[ignore]
fn item6d_batch() {
    let go = std::env::var("MG_ITEM6D_GO");
    assert_eq!(go.as_deref(), Ok(GO), "refused, no client: MG_ITEM6D_GO");
    let out = std::env::var_os("MOONGLOW_TEST_OUTPUT").map(PathBuf::from);
    assert!(
        out.as_ref().is_some_and(|o| o.is_absolute() && o.is_dir()),
        "refused: MOONGLOW_TEST_OUTPUT"
    );
    let done = mg_testkit::test_output().join("item6d_start.txt");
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
    std::fs::write(dir.join("register.txt"), register(&l, Some(&game))).unwrap();
    let m = moonglow(&l, &built, "start", &dir).expect("a GPU");
    let (ok, lines) = check_moonglow(&l, &m, &AS_REGISTERED);
    std::fs::write(dir.join("moonglow.txt"), lines.join("\n")).unwrap();
    assert!(ok, "Moonglow's side fails: no start\n{}", lines.join("\n"));
    let mut sums = String::new();
    // (And every file of the scratch override, the client's input.)
    let mut over: Vec<String> = std::fs::read_dir(dir.join("user/override"))
        .unwrap()
        .map(|f| format!("user/override/{}", f.unwrap().file_name().to_string_lossy()))
        .collect();
    over.sort();
    for name in ["register.txt".to_string(), "moonglow.txt".to_string()].iter().chain(&over) {
        let _ = writeln!(sums, "{name} {}", hex(&std::fs::read(dir.join(name)).unwrap()));
    }
    std::fs::write(dir.join("register_files.txt"), &sums).unwrap();
    eprintln!("registered:\n{sums}");
    drop(built);
    run_views(&dir, &l, &[camera()]);
    let (v, lines) = judge_start(&l, &dir);
    let mut text = format!("paper D ({}): {v:?}\n", dir.display());
    for line in &lines {
        let _ = writeln!(text, "  {line}");
    }
    std::fs::write(dir.join("verdict.txt"), &text).unwrap();
    std::fs::write(&done, &text).unwrap();
    eprint!("{text}");
}

/// A kept start judged again (`MG_ITEM6D_KEPT`: the start's folder), no
/// client.
#[test]
#[ignore]
fn item6d_judge() {
    let Some(kept) = std::env::var_os("MG_ITEM6D_KEPT").map(PathBuf::from) else {
        panic!("MG_ITEM6D_KEPT names the start's folder");
    };
    let (v, lines) = judge_start(&layout(), &kept);
    eprintln!("{v:?}");
    for line in lines {
        eprintln!("  {line}");
    }
}
